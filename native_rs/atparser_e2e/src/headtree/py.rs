// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use super::*;
use pyo3::prelude::*;
use pyo3::types::{PyBool, PyDict, PyFloat, PyInt, PyList, PyString, PyTuple};
use std::cell::RefCell;

thread_local! {
    static TKEY: RefCell<Option<Py<PyAny>>> = RefCell::new(None);
    static KEYP: RefCell<HashMap<usize, (&'static str, Py<PyAny>)>> = RefCell::new(HashMap::default());
    static TIMES: RefCell<[u128; 4]> = RefCell::new([0; 4]);
    static WHY: RefCell<String> = RefCell::new(String::new());
    static FIRELOG: RefCell<Vec<(String, String)>> = RefCell::new(vec![]);
    static KEYS: RefCell<HashMap<String, &'static str>> = RefCell::new(HashMap::default());
}
fn intern(k: &str) -> &'static str {
    KEYS.with(|m| {
        let mut m = m.borrow_mut();
        if let Some(x) = m.get(k) {
            return *x;
        }
        let l: &'static str = Box::leak(k.to_string().into_boxed_str());
        m.insert(k.to_string(), l);
        l
    })
}
enum Snap {
    Dict(Vec<(&'static str, V)>),
    List(Vec<V>),
}
struct Conv<'py> {
    py: Python<'py>,
    memo: HashMap<usize, V>,
    seed: std::collections::HashMap<usize, Py<PyAny>>,
    tracked: Vec<(V, Snap, Bound<'py, PyAny>)>,
}
const STUB_KEYS: &[&str] = &["t", "kids", "blocks", "cells"];
const OPAQUE: &[&str] = &["links", "rsegs", "color", "italic", "nchars", "outline_style", "fill", "shade", "bv", "bbox", "geom"];
fn key_of(k: &Bound<'_, PyAny>) -> Option<&'static str> {
    let ptr = k.as_ptr() as usize;
    if let Some(r) = KEYP.with(|m| m.borrow().get(&ptr).map(|e| e.0)) {
        return Some(r);
    }
    if !k.is_exact_instance_of::<PyString>() {
        return None;
    }
    let ks = k.extract::<String>().ok()?;
    let r = intern(&ks);
    KEYP.with(|m| {
        let mut m = m.borrow_mut();
        if m.len() > 8192 {
            m.clear();
        }
        m.insert(ptr, (r, k.clone().unbind()));
    });
    Some(r)
}
impl<'py> Conv<'py> {
    fn new(py: Python<'py>) -> Self {
        Conv { py, memo: HashMap::default(), seed: Default::default(), tracked: vec![] }
    }
    fn conv(&mut self, o: &Bound<'py, PyAny>) -> Option<V> {
        if o.is_none() {
            return Some(V::None);
        }
        if o.is_exact_instance_of::<PyBool>() {
            return Some(V::Bool(o.is_truthy().ok()?));
        }
        if o.is_exact_instance_of::<PyInt>() {
            return o.extract::<i64>().ok().map(V::Int);
        }
        if o.is_exact_instance_of::<PyFloat>() {
            return o.extract::<f64>().ok().map(V::Float);
        }
        if o.is_exact_instance_of::<PyString>() {
            let s_ = o.cast::<PyString>().ok()?;
            return Some(V::Str(Rc::from(s_.to_cow().ok()?.as_ref())));
        }
        let key = o.as_ptr() as usize;
        if let Some(v) = self.memo.get(&key) {
            return Some(v.clone());
        }
        if o.is_exact_instance_of::<PyList>() {
            let l = o.cast::<PyList>().ok()?;
            let v = list(vec![]);
            self.memo.insert(key, v.clone());
            self.seed.insert(id(&v), o.clone().unbind());
            let mut items = vec![];
            for x in l.iter() {
                items.push(self.conv(&x)?);
            }
            if let V::List(rc) = &v {
                *rc.borrow_mut() = items.clone();
            }
            self.tracked.push((v.clone(), Snap::List(items), o.clone()));
            return Some(v);
        }
        if o.is_exact_instance_of::<PyDict>() {
            let d = o.cast::<PyDict>().ok()?;
            let tk = TKEY.with(|t| t.borrow().as_ref().map(|x| x.clone_ref(self.py)));
            let tk = match tk {
                Some(t) => t.into_bound(self.py),
                None => {
                    let t = PyString::new(self.py, "t").into_any();
                    TKEY.with(|c| *c.borrow_mut() = Some(t.clone().unbind()));
                    t
                }
            };
            let stub = match d.get_item(&tk).ok()? {
                Some(t) if t.is_exact_instance_of::<PyString>() => {
                    let t = t.extract::<String>().ok()?;
                    t != "p" && t != "box"
                }
                _ => false,
            };
            let v = dict(vec![]);
            self.memo.insert(key, v.clone());
            self.seed.insert(id(&v), o.clone().unbind());
            let mut items: Vec<(&'static str, V)> = vec![];
            for (k, x) in d.iter() {
                let ks = key_of(&k)?;
                if stub && !STUB_KEYS.contains(&ks) {
                    continue;
                }
                if OPAQUE.contains(&ks) {
                    items.push((ks, V::Py(Rc::new(x.unbind()))));
                    continue;
                }
                items.push((ks, self.conv(&x)?));
            }
            if let V::Dict(rc) = &v {
                *rc.borrow_mut() = items.clone();
            }
            if !stub {
                self.tracked.push((v.clone(), Snap::Dict(items), o.clone()));
            }
            return Some(v);
        }
        if o.is_exact_instance_of::<PyTuple>() {
            let t = o.cast::<PyTuple>().ok()?;
            let mut items = vec![];
            for x in t.iter() {
                items.push(self.conv(&x)?);
            }
            let v = tuple(items);
            self.memo.insert(key, v.clone());
            self.seed.insert(id(&v), o.clone().unbind());
            return Some(v);
        }
        WHY.with(|w| *w.borrow_mut() = format!("conv: {}", o.get_type().name().map(|n| n.to_string()).unwrap_or_default()));
        None
    }
    fn stub_rows(&mut self, stub: &V) -> Option<V> {
        let o = self.seed.get(&id(stub))?.bind(self.py).clone();
        let d = o.cast::<PyDict>().ok()?;
        let r = d.get_item("rows").ok()??;
        self.conv(&r)
    }
    fn to_py(&mut self, v: &V) -> PyResult<Bound<'py, PyAny>> {
        crate::to_py(self.py, v, &mut self.seed)
    }
    fn writeback(&mut self) -> PyResult<()> {
        let tracked = std::mem::take(&mut self.tracked);
        for (v, snap, obj) in tracked.iter() {
            match (v, snap) {
                (V::Dict(rc), Snap::Dict(old)) => {
                    let new: Vec<(&'static str, V)> = rc.borrow().clone();
                    let unchanged = new.len() == old.len() && new.iter().zip(old.iter()).all(|(a, b)| a.0 == b.0 && v_same(&a.1, &b.1));
                    if unchanged {
                        continue;
                    }
                    let d = obj.cast::<PyDict>()?;
                    let prefix = new.len() >= old.len() && old.iter().zip(new.iter()).all(|(a, b)| a.0 == b.0);
                    if prefix {
                        for (i, (k, nv)) in new.iter().enumerate() {
                            if i < old.len() && v_same(&old[i].1, nv) {
                                continue;
                            }
                            let pv = self.to_py(nv)?;
                            d.set_item(*k, pv)?;
                        }
                    } else {
                        let mut vals = vec![];
                        for (k, nv) in new.iter() {
                            vals.push((*k, self.to_py(nv)?));
                        }
                        d.clear();
                        for (k, pv) in vals {
                            d.set_item(k, pv)?;
                        }
                    }
                }
                (V::List(rc), Snap::List(old)) => {
                    let new: Vec<V> = rc.borrow().clone();
                    if new.len() == old.len() && new.iter().zip(old.iter()).all(|(a, b)| v_same(a, b)) {
                        continue;
                    }
                    let l = obj.cast::<PyList>()?;
                    let mut vals = vec![];
                    for nv in new.iter() {
                        vals.push(self.to_py(nv)?);
                    }
                    let nl = PyList::new(self.py, vals)?;
                    l.set_slice(0, l.len(), &nl)?;
                }
                _ => {}
            }
        }
        Ok(())
    }
}
fn v_same(a: &V, b: &V) -> bool {
    match (a, b) {
        (V::None, V::None) => true,
        (V::Bool(x), V::Bool(y)) => x == y,
        (V::Int(x), V::Int(y)) => x == y,
        (V::Float(x), V::Float(y)) => x.to_bits() == y.to_bits(),
        (V::Str(x), V::Str(y)) => Rc::ptr_eq(x, y) || x == y,
        (V::List(x), V::List(y)) => Rc::ptr_eq(x, y),
        (V::Dict(x), V::Dict(y)) => Rc::ptr_eq(x, y),
        (V::Tuple(x), V::Tuple(y)) => Rc::ptr_eq(x, y),
        (V::Py(x), V::Py(y)) => Rc::ptr_eq(x, y),
        _ => false,
    }
}

fn build_cfg<'py>(cv: &mut Conv<'py>, cfg: &Bound<'py, PyAny>, opts: &Bound<'py, PyDict>) -> Option<V> {
    let out = dict(vec![]);
    if let Ok(d) = cfg.cast::<PyDict>() {
        if !cfg.is_exact_instance_of::<PyDict>() {
            return None;
        }
        for k in ["_fmt", "slides", "toc", "toc_demote", "no_heading_cleanup", "small_heads"] {
            if let Some(x) = d.get_item(k).ok()? {
                out.set(intern(k), cv.conv(&x)?);
            }
        }
    } else if !cfg.is_none() {
        return None;
    }
    for k in ["heading_rules", "_gapmode"] {
        if let Some(x) = opts.get_item(k).ok()? {
            out.set(intern(k), cv.conv(&x)?);
        }
    }
    Some(out)
}

fn run_inner<'py>(py: Python<'py>, op: &str, a: &Bound<'py, PyAny>, cfg: &Bound<'py, PyAny>, extra: &Bound<'py, PyAny>, hconv: &Bound<'py, PyAny>, fmt_global: Option<String>, opts: &Bound<'py, PyDict>) -> Option<Py<PyAny>> {
    let t0 = std::time::Instant::now();
    let hcn = std::rc::Rc::new(std::cell::Cell::new(0u128));
    let cvc = RefCell::new(Conv::new(py));
    let cfgv = build_cfg(&mut cvc.borrow_mut(), cfg, opts)?;
    let av = cvc.borrow_mut().conv(a)?;
    let cfgo = cfg.clone();
    let hc = hconv.clone();
    let hcn2 = hcn.clone();
    let hcl = move |with_cfg: bool, name: &str| -> bool {
        let t = std::time::Instant::now();
        let c = if with_cfg { cfgo.clone() } else { py.None().into_bound(py) };
        let r = hc.call1((c, name)).unwrap().is_truthy().unwrap();
        hcn2.set(hcn2.get() + t.elapsed().as_nanos());
        r
    };
    let t1 = std::time::Instant::now();
    let mut c = Ctx::new(Box::new(hcl), fmt_global);
    c.lazy_rows = Some(Box::new(|stub: &V| cvc.borrow_mut().stub_rows(stub)));
    if opts.get_item("_fires").ok().flatten().map_or(false, |x| x.is_truthy().unwrap_or(false)) {
        c.fires = Some(vec![]);
    }
    let cf = Cfg { d: cfgv };
    let t2 = std::time::Instant::now();
    let mut ret: Py<PyAny> = true.into_pyobject(py).ok()?.to_owned().into_any().unbind();
    match op {
        "cleanup" => {
            c::cleanup(&mut c, &av, &cf);
        }
        "parpeer" => b::rule_parpeer(&mut c, &lst(&av), &cf),
        "authored" => {
            let ft = if extra.is_none() { None } else { Some(cvc.borrow_mut().conv(extra)?) };
            c::rule_authored(&mut c, &lst(&av), &cf, ft.as_ref());
        }
        "dxfield" => c::rule_dxfield(&mut c, &lst(&av)),
        "dxlabel" => c::rule_dxlabel(&mut c, &lst(&av)),
        "dxchrome" => c::rule_dxchrome(&mut c, &lst(&av)),
        "hcompact" => c::rule_hcompact(&mut c, &lst(&av)),
        "dxrun" | "dxtitle" => {
            let t = extra.cast::<PyTuple>().ok()?;
            let sz: f64 = t.get_item(0).ok()?.extract().ok()?;
            let bd: bool = t.get_item(1).ok()?.is_truthy().ok()?;
            let r = if op == "dxrun" { crate::dxrecall::run(&av, sz, bd, false) } else { crate::dxrecall::title_lead(&av, sz, bd) };
            ret = r.into_pyobject(py).ok()?.into_any().unbind();
        }
        "dxpeers" => {
            let mr: usize = extra.extract().ok()?;
            let r = crate::dxrecall::peer_runs(&av, mr);
            ret = r.into_pyobject(py).ok()?.into_any().unbind();
        }
        "ladder" => {
            let t = extra.cast::<PyTuple>().ok()?;
            let flat: bool = t.get_item(0).ok()?.is_truthy().ok()?;
            let r = crate::ladder::ladder_depth(&mut c, &av, flat);
            ret = r.into_pyobject(py).ok()?.into_any().unbind();
        }
        _ => return None,
    }
    if op == "cleanup" {
        ret = PyTuple::new(py, [c.att_bare, c.flags_set, c.puanum, c.hwpfam]).ok()?.into_any().unbind();
    }
    let t3 = std::time::Instant::now();
    c.lazy_rows = None;
    cvc.borrow_mut().writeback().ok()?;
    TIMES.with(|t| { let mut t = t.borrow_mut(); t[0] += (t1 - t0).as_nanos(); t[1] += (t3 - t2).as_nanos(); t[2] += t3.elapsed().as_nanos(); t[3] += hcn.get(); });
    if let Some(f) = c.fires.take() {
        FIRELOG.with(|l| *l.borrow_mut() = f);
    }
    Some(ret)
}

#[pyfunction]
#[pyo3(signature = (op, a, cfg, extra, hconv, fmt_global, opts))]
fn ht_run<'py>(py: Python<'py>, op: &str, a: &Bound<'py, PyAny>, cfg: &Bound<'py, PyAny>, extra: &Bound<'py, PyAny>, hconv: &Bound<'py, PyAny>, fmt_global: Option<String>, opts: &Bound<'py, PyDict>) -> PyResult<Option<Py<PyAny>>> {
    WHY.with(|w| w.borrow_mut().clear());
    let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| run_inner(py, op, a, cfg, extra, hconv, fmt_global, opts)));
    match r {
        Ok(x) => Ok(x),
        Err(e) => {
            let m = if let Some(x) = e.downcast_ref::<&str>() { x.to_string() } else if let Some(x) = e.downcast_ref::<String>() { x.clone() } else { "panic".to_string() };
            WHY.with(|w| *w.borrow_mut() = format!("panic: {}", m));
            if PyErr::occurred(py) {
                let _ = PyErr::fetch(py);
            }
            Ok(None)
        }
    }
}

#[pyfunction]
fn ht_rx_probe(table: &str, n: u32, op: &str, s_: &str) -> PyResult<Option<Vec<Option<(usize, usize)>>>> {
    let r = std::panic::catch_unwind(|| {
        let rx = match table {
            "HT" => ht(n),
            "DX" => dx(n),
            "LD" => ld(n),
            _ => st(n),
        };
        let cp = |b: usize| s_[..b].chars().count();
        let conv = |c: Option<crate::rxe::Caps>| -> Option<Vec<Option<(usize, usize)>>> { c.map(|c| c.iter().map(|x| x.map(|(a, b)| (cp(a), cp(b)))).collect()) };
        match op {
            "match" => Some(conv(rx.match_(s_))),
            "search" => Some(conv(rx.search(s_))),
            "fullmatch" => Some(conv(rx.fullmatch(s_))),
            _ => None,
        }
    });
    match r {
        Ok(Some(x)) => Ok(x),
        _ => Err(pyo3::exceptions::PyValueError::new_err("rx probe")),
    }
}
#[pyfunction]
fn ht_rx_sub(table: &str, n: u32, repl: &str, s_: &str, maxn: usize) -> PyResult<String> {
    let r = std::panic::catch_unwind(|| {
        let rx = match table {
            "HT" => ht(n),
            "DX" => dx(n),
            "LD" => ld(n),
            _ => st(n),
        };
        rx.sub_n(repl, s_, maxn)
    });
    r.map_err(|_| pyo3::exceptions::PyValueError::new_err("rx sub"))
}
#[pyfunction]
fn ht_rx_findall(table: &str, n: u32, s_: &str) -> PyResult<Vec<String>> {
    let r = std::panic::catch_unwind(|| {
        let rx = match table {
            "HT" => ht(n),
            "DX" => dx(n),
            "LD" => ld(n),
            _ => st(n),
        };
        rx.find_all(s_).into_iter().map(|x| x.to_string()).collect::<Vec<_>>()
    });
    r.map_err(|_| pyo3::exceptions::PyValueError::new_err("rx findall"))
}
#[pyfunction]
fn ht_times() -> Vec<u64> {
    TIMES.with(|t| { let mut t = t.borrow_mut(); let r = t.iter().map(|x| *x as u64).collect(); *t = [0; 4]; r })
}
#[pyfunction]
fn ht_rule_times(on: bool) -> Vec<(String, u64)> {
    c::RT_ON.store(on, std::sync::atomic::Ordering::Relaxed);
    c::RT.with(|r| { let v = r.borrow().iter().map(|x| (x.0.to_string(), x.1 as u64)).collect(); r.borrow_mut().clear(); v })
}
#[pyfunction]
fn ht_why() -> String {
    WHY.with(|w| std::mem::take(&mut *w.borrow_mut()))
}
#[pyfunction]
fn ht_fires() -> Vec<(String, String)> {
    FIRELOG.with(|l| l.borrow().clone())
}
pub fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(ht_fires, m)?)?;
    m.add_function(wrap_pyfunction!(ht_why, m)?)?;
    m.add_function(wrap_pyfunction!(ht_rule_times, m)?)?;
    m.add_function(wrap_pyfunction!(ht_times, m)?)?;
    m.add_function(wrap_pyfunction!(ht_run, m)?)?;
    m.add_function(wrap_pyfunction!(ht_rx_probe, m)?)?;
    m.add_function(wrap_pyfunction!(ht_rx_sub, m)?)?;
    m.add_function(wrap_pyfunction!(ht_rx_findall, m)?)?;
    Ok(())
}

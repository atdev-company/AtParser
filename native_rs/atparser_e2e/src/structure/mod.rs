// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
pub mod gen;
pub mod pylower;
pub mod re;
pub mod rt;
pub mod rtm;
pub mod rtre;
pub mod rtx;
pub mod tables;

use pyo3::prelude::*;
use pyo3::types::{PyBool, PyDict, PyFloat, PyInt, PyList, PySet, PyString, PyTuple, PyFrozenSet};
use rt::*;
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

type FwdMemo = HashMap<usize, (P, Py<PyAny>)>;

pub struct Conv {
    pub fwd: FwdMemo,
    pub rev: HashMap<usize, P>,
    strs: HashMap<usize, Py<PyAny>>,
}
impl Conv {
    pub fn new() -> Conv {
        Conv { fwd: HashMap::new(), rev: HashMap::new(), strs: HashMap::new() }
    }
}

fn bail(m: &str) -> PyErr {
    pyo3::exceptions::PyValueError::new_err(m.to_string())
}

pub fn from_py(o: &Bound<'_, PyAny>, cv: &mut Conv) -> PyResult<P> {
    if o.is_none() {
        return Ok(P::None);
    }
    if let Ok(b) = o.cast::<PyBool>() {
        return Ok(P::Bool(b.is_true()));
    }
    if o.is_exact_instance_of::<PyInt>() {
        return match o.extract::<i64>() {
            Ok(i) => Ok(P::Int(i)),
            Err(_) => Err(bail("big int")),
        };
    }
    if o.is_exact_instance_of::<PyFloat>() {
        return Ok(P::Float(o.extract::<f64>()?));
    }
    if o.is_exact_instance_of::<PyString>() {
        let s: String = o.extract()?;
        return Ok(P::Str(Rc::from(s)));
    }
    let key = o.as_ptr() as usize;
    if o.is_exact_instance_of::<PyList>() || o.is_exact_instance_of::<PyDict>() || o.is_exact_instance_of::<PyTuple>() || o.is_exact_instance_of::<PySet>() || o.is_exact_instance_of::<PyFrozenSet>() {
        if let Some(p) = cv.rev.get(&key) {
            return Ok(p.clone());
        }
    }
    if let Ok(l) = o.cast_exact::<PyList>() {
        let out = Rc::new(RefCell::new(Vec::with_capacity(l.len())));
        let p = P::List(out.clone());
        cv.rev.insert(key, p.clone());
        cv.fwd.insert(Rc::as_ptr(&out) as *const u8 as usize, (p.clone(), o.clone().unbind()));
        for x in l.iter() {
            let v = from_py(&x, cv)?;
            out.borrow_mut().push(v);
        }
        return Ok(p);
    }
    if let Ok(d) = o.cast_exact::<PyDict>() {
        let out = Rc::new(RefCell::new(PD::new()));
        let p = P::Dict(out.clone());
        cv.rev.insert(key, p.clone());
        cv.fwd.insert(Rc::as_ptr(&out) as *const u8 as usize, (p.clone(), o.clone().unbind()));
        for (k, v) in d.iter() {
            let kp = from_py(&k, cv)?;
            let vp = from_py(&v, cv)?;
            out.borrow_mut().set(kp, vp).map_err(|e| bail(&e.0))?;
        }
        return Ok(p);
    }
    if let Ok(t) = o.cast_exact::<PyTuple>() {
        let mut v = Vec::with_capacity(t.len());
        for x in t.iter() {
            v.push(from_py(&x, cv)?);
        }
        let p = P::Tuple(Rc::new(v));
        cv.rev.insert(key, p.clone());
        return Ok(p);
    }
    if o.is_exact_instance_of::<PySet>() || o.is_exact_instance_of::<PyFrozenSet>() {
        let frozen = o.is_exact_instance_of::<PyFrozenSet>();
        let mut v = vec![];
        for x in o.try_iter()? {
            v.push(from_py(&x?, cv)?);
        }
        let p = if frozen { fset_from(v) } else { set_from(v) }.map_err(|e| bail(&e.0))?;
        cv.rev.insert(key, p.clone());
        return Ok(p);
    }
    Ok(P::Py(Rc::new(o.clone().unbind())))
}

pub fn to_py<'py>(py: Python<'py>, p: &P, cv: &mut Conv) -> PyResult<Bound<'py, PyAny>> {
    Ok(match p {
        P::None => py.None().into_bound(py),
        P::Bool(b) => PyBool::new(py, *b).to_owned().into_any(),
        P::Int(i) => i.into_pyobject(py)?.into_any(),
        P::Float(f) => f.into_pyobject(py)?.into_any(),
        P::Str(s) => {
            let key = Rc::as_ptr(s) as *const u8 as usize;
            if let Some(o) = cv.strs.get(&key) {
                return Ok(o.bind(py).clone());
            }
            let o = PyString::new(py, s).into_any();
            cv.strs.insert(key, o.clone().unbind());
            o
        }
        P::List(l) => {
            let key = Rc::as_ptr(l) as *const u8 as usize;
            if let Some((_, o)) = cv.fwd.get(&key) {
                return Ok(o.bind(py).clone());
            }
            let out = PyList::empty(py);
            cv.fwd.insert(key, (p.clone(), out.clone().into_any().unbind()));
            let src = l.borrow().clone();
            for x in src.iter() {
                out.append(to_py(py, x, cv)?)?;
            }
            out.into_any()
        }
        P::Dict(d) => {
            let key = Rc::as_ptr(d) as *const u8 as usize;
            if let Some((_, o)) = cv.fwd.get(&key) {
                return Ok(o.bind(py).clone());
            }
            if d.borrow().kind != DK::Plain {
                return Err(bail("special dict to py"));
            }
            let out = PyDict::new(py);
            cv.fwd.insert(key, (p.clone(), out.clone().into_any().unbind()));
            let src = d.borrow().e.clone();
            for (k, v) in src.iter() {
                out.set_item(to_py(py, k, cv)?, to_py(py, v, cv)?)?;
            }
            out.into_any()
        }
        P::Tuple(t) => {
            let key = Rc::as_ptr(t) as *const u8 as usize;
            if let Some((_, o)) = cv.fwd.get(&key) {
                return Ok(o.bind(py).clone());
            }
            let mut items = Vec::with_capacity(t.len());
            for x in t.iter() {
                items.push(to_py(py, x, cv)?);
            }
            let o = PyTuple::new(py, items)?.into_any();
            cv.fwd.insert(key, (p.clone(), o.clone().unbind()));
            o
        }
        P::Set(d) => {
            let key = Rc::as_ptr(d) as *const u8 as usize;
            if let Some((_, o)) = cv.fwd.get(&key) {
                return Ok(o.bind(py).clone());
            }
            let src: Vec<P> = d.borrow().e.iter().map(|e| e.0.clone()).collect();
            let mut items = vec![];
            for x in src.iter() {
                items.push(to_py(py, x, cv)?);
            }
            let o = if d.borrow().kind == DK::Frozen { PyFrozenSet::new(py, items)?.into_any() } else { PySet::new(py, items)?.into_any() };
            cv.fwd.insert(key, (p.clone(), o.clone().unbind()));
            o
        }
        P::Py(o) => o.bind(py).clone(),
        _ => return Err(bail("cannot convert to python")),
    })
}

pub fn resync(py: Python<'_>, cv: &mut Conv) -> PyResult<()> {
    let ents: Vec<(P, Py<PyAny>)> = cv.fwd.values().map(|(p, o)| (p.clone(), o.clone_ref(py))).collect();
    for (p, o) in ents.iter() {
        cv.rev.insert(o.as_ptr() as usize, p.clone());
    }
    for (p, o) in ents.iter() {
        let ob = o.bind(py);
        match p {
            P::List(l) => {
                let mut v = vec![];
                for x in ob.cast::<PyList>()?.iter() {
                    v.push(from_py(&x, cv)?);
                }
                *l.borrow_mut() = v;
            }
            P::Dict(d) => {
                let mut nd = PD::new();
                for (kk, vv) in ob.cast::<PyDict>()?.iter() {
                    nd.set(from_py(&kk, cv)?, from_py(&vv, cv)?).map_err(|e| bail(&e.0))?;
                }
                let kind = d.borrow().kind;
                nd.kind = kind;
                *d.borrow_mut() = nd;
            }
            P::Set(d) => {
                let mut nd = PD::new();
                for x in ob.try_iter()? {
                    nd.set(from_py(&x?, cv)?, P::None).map_err(|e| bail(&e.0))?;
                }
                nd.kind = d.borrow().kind;
                *d.borrow_mut() = nd;
            }
            _ => {}
        }
    }
    Ok(())
}

const SYNC_FLAGS: &[(&str, usize)] = &[("_FMT", gen::G__FMT), ("_TS24", gen::G__TS24), ("_ODTSEP", gen::G__ODTSEP), ("_TS", gen::G__TS), ("_HM2", gen::G__HM2), ("_CO", gen::G__CO), ("_FAQ", gen::G__FAQ)];

fn sync_flags_out(py: Python<'_>, g: &Bound<'_, PyDict>) -> PyResult<()> {
    for (nm, idx) in SYNC_FLAGS {
        let lst = g.get_item(*nm)?.ok_or_else(|| bail("flag global"))?;
        let v = rtx::gl(*idx);
        let mut cv = Conv::new();
        let first = match &v {
            P::List(l) => l.borrow().get(0).cloned().unwrap_or(P::None),
            _ => return Err(bail("flag shape")),
        };
        lst.set_item(0, to_py(py, &first, &mut cv)?)?;
    }
    Ok(())
}

fn do_extern(g: &Py<PyDict>, module: &str, name: &str, a: &[P], kw: &[(String, P)]) -> R<P> {
    let _t = rtx::tag(8);
    let t0 = std::time::Instant::now();
    let r = do_extern2(g, module, name, a, kw);
    tadd(&format!("ns_ext_{}", name), t0);
    r
}
fn do_extern2(g: &Py<PyDict>, module: &str, name: &str, a: &[P], kw: &[(String, P)]) -> R<P> {
    Python::attach(|py| -> PyResult<P> {
        let gb = g.bind(py);
        sync_flags_out(py, gb)?;
        let pkg: String = gb.get_item("__package__")?.ok_or_else(|| bail("pkg"))?.extract()?;
        let m = py.import(format!("{}.{}", pkg, module))?;
        let f = m.getattr(name)?;
        let mut cv = Conv::new();
        let mut args = vec![];
        for x in a {
            args.push(to_py(py, x, &mut cv)?);
        }
        let kws = PyDict::new(py);
        for (k, v) in kw {
            kws.set_item(k, to_py(py, v, &mut cv)?)?;
        }
        let r = f.call(PyTuple::new(py, args)?, Some(&kws))?;
        resync(py, &mut cv)?;
        let rp = from_py(&r, &mut cv)?;
        Ok(rp)
    })
    .map_err(|e| crate::util::Bail(format!("extern {}.{}: {}", module, name, e)))
}

thread_local! {
    pub static STATS: RefCell<HashMap<String, u64>> = RefCell::new(HashMap::new());
}
fn tadd(k: &str, t: std::time::Instant) {
    let ns = t.elapsed().as_nanos() as u64;
    STATS.with(|s| *s.borrow_mut().entry(k.to_string()).or_insert(0) += ns);
}
fn stat(k: &str) {
    STATS.with(|s| *s.borrow_mut().entry(k.to_string()).or_insert(0) += 1);
}

#[pyclass(unsendable)]
pub struct StructInfer {
    orig: Py<PyAny>,
    g: Py<PyDict>,
}
#[pymethods]
impl StructInfer {
    #[pyo3(signature = (blocks, cfg=None))]
    fn __call__(&self, py: Python<'_>, blocks: &Bound<'_, PyAny>, cfg: Option<&Bound<'_, PyAny>>) -> PyResult<Py<PyAny>> {
        let res = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| self.run(py, blocks, cfg)));
        match res {
            Ok(Ok(Some(o))) => {
                stat("ok");
                return Ok(o);
            }
            Ok(Ok(None)) => stat("bail"),
            Ok(Err(_)) => stat("pyerr"),
            Err(e) => {
                let m = if let Some(x) = e.downcast_ref::<&str>() { x.to_string() } else if let Some(x) = e.downcast_ref::<String>() { x.clone() } else { "?".into() };
                stat(&format!("panic:{}", m.chars().take(100).collect::<String>()))
            }
        }
        match cfg {
            Some(c) => self.orig.bind(py).call1((blocks, c)).map(|x| x.unbind()),
            None => self.orig.bind(py).call1((blocks,)).map(|x| x.unbind()),
        }
    }
}
impl StructInfer {
    fn run(&self, py: Python<'_>, blocks: &Bound<'_, PyAny>, cfg: Option<&Bound<'_, PyAny>>) -> PyResult<Option<Py<PyAny>>> {
        let gb = self.g.bind(py);
        let trace = py.import(format!("{}.trace", gb.get_item("__package__")?.ok_or_else(|| bail("pkg"))?.extract::<String>()?))?;
        if trace.getattr("ON")?.is_truthy()? {
            return Ok(None);
        }
        if !rtx::initialised() {
            rtx::init_tables(gen::const_pool(), gen::NGLOBALS);
            gen::init_globals().map_err(|e| bail(&e.0))?;
        }
        let env = std::env::var_os("ATPARSER_HCONV").map(|v| v.to_string_lossy().to_string()).unwrap_or_default();
        rtx::ENVTOK.with(|e| *e.borrow_mut() = env.split(',').map(|t| t.trim_matches(|c: char| crate::util::is_space(c)).to_string()).collect());
        rtx::FIRE.with(|f| *f.borrow_mut() = Some(P::Py(Rc::new(trace.getattr("fire").unwrap().unbind()))));
        let gd = self.g.clone_ref(py);
        rtx::EXTERN.with(|e| *e.borrow_mut() = Some(Rc::new(move |m: &str, n: &str, a: &[P], kw: &[(String, P)]| do_extern(&gd, m, n, a, kw))));
        let mut cv = Conv::new();
        let rf = gb.get_item("_RFMT")?.ok_or_else(|| bail("_RFMT"))?;
        let rfp = from_py(&rf, &mut Conv::new())?;
        if let P::List(l) = rtx::gl(gen::G__RFMT) {
            if let P::List(src) = rfp {
                *l.borrow_mut() = src.borrow().clone();
            }
        }
        let t_in = std::time::Instant::now();
        let bp = from_py(blocks, &mut cv)?;
        let cp = match cfg {
            Some(c) => from_py(c, &mut cv)?,
            None => P::None,
        };
        tadd("ns_in", t_in);
        let t_run = std::time::Instant::now();
        let r = match gen::f_infer(bp, cp) {
            Ok(r) => r,
            Err(e) => {
                if std::env::var_os("ATPARSER_RS_STRUCT_DEBUG").is_some() {
                    eprintln!("structure.infer rust bail: {}", e.0);
                }
                STATS.with(|s| *s.borrow_mut().entry(format!("err:{}", e.0.chars().take(60).collect::<String>())).or_insert(0) += 1);
                return Ok(None);
            }
        };
        tadd("ns_run", t_run);
        let t_out = std::time::Instant::now();
        sync_flags_out(py, gb)?;
        let mut cv2 = Conv::new();
        let out = to_py(py, &r, &mut cv2)?;
        tadd("ns_out", t_out);
        Ok(Some(out.unbind()))
    }
}

#[pyfunction]
pub fn struct_wrap(py: Python<'_>, orig: Py<PyAny>, g: Py<PyDict>) -> PyResult<StructInfer> {
    let _ = py;
    if std::env::var_os("ATPARSER_RS_STRUCT_SAMPLE").is_some() {
        rtx::start_sampler();
    }
    if std::env::var_os("ATPARSER_RS_STRUCT_DEBUG").is_some() {
        std::panic::set_hook(Box::new(|info| {
            let loc = info.location().map(|l| format!("{}:{}", l.file(), l.line())).unwrap_or_default();
            eprintln!("rust panic at {}", loc);
        }));
    }
    Ok(StructInfer { orig, g })
}
#[pyfunction]
#[pyo3(signature = (name, args, g=None))]
pub fn struct_call(py: Python<'_>, name: &str, args: &Bound<'_, PyTuple>, g: Option<&Bound<'_, PyDict>>) -> PyResult<Py<PyAny>> {
    if !rtx::initialised() {
        rtx::init_tables(gen::const_pool(), gen::NGLOBALS);
        gen::init_globals().map_err(|e| bail(&e.0))?;
    }
    if let Some(gd) = g {
        for (nm, idx) in SYNC_FLAGS.iter().chain([("_RFMT", gen::G__RFMT)].iter()) {
            let lst = gd.get_item(*nm)?.ok_or_else(|| bail("flag global"))?;
            let p = from_py(&lst, &mut Conv::new())?;
            if let (P::List(dst), P::List(src)) = (rtx::gl(*idx), p) {
                *dst.borrow_mut() = src.borrow().clone();
            }
        }
        let env = std::env::var_os("ATPARSER_HCONV").map(|v| v.to_string_lossy().to_string()).unwrap_or_default();
        rtx::ENVTOK.with(|e| *e.borrow_mut() = env.split(',').map(|t| t.trim_matches(|c: char| crate::util::is_space(c)).to_string()).collect());
    }
    let mut cv = Conv::new();
    let mut a = vec![];
    for x in args.iter() {
        a.push(from_py(&x, &mut cv)?);
    }
    let r = match gen::call_by_name(name, &a) {
        Some(Ok(r)) => r,
        Some(Err(e)) => return Err(bail(&format!("rust err: {}", e.0))),
        None => return Err(bail("no such function")),
    };
    let mut cv2 = Conv::new();
    let ro = to_py(py, &r, &mut cv2)?;
    let mut ao = vec![];
    for x in a.iter() {
        ao.push(to_py(py, x, &mut cv2)?);
    }
    Ok(PyTuple::new(py, [ro, PyList::new(py, ao)?.into_any()])?.into_any().unbind())
}
#[pyfunction]
#[pyo3(signature = (cfg, name, g))]
pub fn struct_hconv(cfg: &Bound<'_, PyAny>, name: &str, g: &Bound<'_, PyDict>) -> PyResult<bool> {
    if !rtx::initialised() {
        rtx::init_tables(gen::const_pool(), gen::NGLOBALS);
        gen::init_globals().map_err(|e| bail(&e.0))?;
    }
    for (nm, idx) in SYNC_FLAGS.iter().chain([("_RFMT", gen::G__RFMT)].iter()) {
        let lst = g.get_item(*nm)?.ok_or_else(|| bail("flag global"))?;
        let p = from_py(&lst, &mut Conv::new())?;
        if let (P::List(dst), P::List(src)) = (rtx::gl(*idx), p) {
            *dst.borrow_mut() = src.borrow().clone();
        }
    }
    let env = std::env::var_os("ATPARSER_HCONV").map(|v| v.to_string_lossy().to_string()).unwrap_or_default();
    rtx::ENVTOK.with(|e| *e.borrow_mut() = env.split(',').map(|t| t.trim_matches(|c: char| crate::util::is_space(c)).to_string()).collect());
    let c = from_py(cfg, &mut Conv::new())?;
    rtx::hconv(&c, name).map_err(|e| bail(&e.0))
}
#[pyfunction]
pub fn struct_stats(py: Python<'_>) -> PyResult<Py<PyAny>> {
    let d = PyDict::new(py);
    STATS.with(|s| {
        for (k, v) in s.borrow().iter() {
            let _ = d.set_item(k, v);
        }
    });
    for (i, a) in rtx::SAMPLES.iter().enumerate() {
        let v = a.load(std::sync::atomic::Ordering::Relaxed);
        if v > 0 {
            let _ = d.set_item(format!("smp:{}", i), v);
        }
    }
    rtx::PROF.with(|p| {
        for (i, e) in p.borrow().0.iter().enumerate() {
            if e[2] > 0 {
                let _ = d.set_item(format!("pf:{}", gen::FN_NAMES[i]), (e[0], e[1], e[2]));
            }
        }
    });
    Ok(d.into_any().unbind())
}
#[pyfunction]
pub fn struct_re_test(pat: &str, flags: u32, subj: &str, mode: &str) -> PyResult<Option<Vec<i64>>> {
    let rx = re::Regex::compile(pat, flags).map_err(|e| bail(&e))?;
    let cs: Vec<char> = subj.chars().collect();
    let m = match mode {
        "match" => re::Mode::Match,
        "fullmatch" => re::Mode::Full,
        _ => re::Mode::Search,
    };
    match rx.exec(&cs, 0, m, false) {
        Ok(c) => Ok(c),
        Err(_) => Err(bail("abort")),
    }
}
#[pyfunction]
pub fn rx_selfcheck(texts: Vec<String>, per: usize, seed: u64) -> PyResult<(usize, u64, Vec<String>)> {
    let seen: Vec<(String, u32)> = re::SEEN.lock().unwrap_or_else(|e| e.into_inner()).iter().cloned().collect();
    let common: Vec<char> = " \t\n0123456789abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ.,:;!?()[]{}<>-_=+*/\\|'\"#%&@~^$`\u{a0}\u{3000}\u{b7}\u{2022}\u{25cb}\u{25a1}\u{25a0}\u{203b}\u{2014}\u{2013}\u{2019}\u{201c}\u{201d}\u{3008}\u{3009}\u{300c}\u{3010}\u{ff1a}\u{ff08}\u{ac00}\u{b098}\u{b2e4}\u{c81c}\u{c7a5}\u{c808}\u{c870}\u{d45c}\u{b144}\u{c6d4}\u{c77c}\u{2160}\u{2460}\u{4e00}\u{131}\u{17f}\u{212a}\u{e000}\u{fffd}\u{fff9}\u{fffa}\u{fffb}\u{662}".chars().collect();
    let mut x = seed | 1;
    let mut rnd = move |n: usize| {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        (x % n.max(1) as u64) as usize
    };
    let (mut n, mut pats, mut bad) = (0u64, 0usize, vec![]);
    for (pat, fl) in &seen {
        let (Ok(a), Ok(b)) = (re::Regex::build(pat, *fl, false), re::Regex::build(pat, *fl, true)) else { continue };
        pats += 1;
        let own: Vec<char> = pat.chars().collect();
        let words: Vec<&str> = pat.split(|c: char| "|()[]{}?*+\\^$.:".contains(c)).filter(|w| !w.is_empty()).collect();
        'pat: for k in 0..2 * per {
            let s: Vec<char> = if k < per && !texts.is_empty() {
                let t: Vec<char> = texts[rnd(texts.len())].chars().collect();
                let from = if rnd(3) == 0 { rnd(t.len()) } else { 0 };
                t[from..(from + 300).min(t.len())].to_vec()
            } else {
                let mut s = vec![];
                for _ in 0..rnd(14) {
                    match rnd(6) {
                        0 | 1 if !words.is_empty() => s.extend(words[rnd(words.len())].chars()),
                        2 if !own.is_empty() => s.push(own[rnd(own.len())]),
                        3 => s.push(' '),
                        _ => s.push(common[rnd(common.len())]),
                    }
                }
                s
            };
            let st: String = s.iter().collect();
            for mode in [re::Mode::Match, re::Mode::Full, re::Mode::Search] {
                let search = matches!(mode, re::Mode::Search);
                let full = matches!(mode, re::Mode::Full);
                let md = || if search { re::Mode::Search } else if full { re::Mode::Full } else { re::Mode::Match };
                let ra = a.exec(&s, 0, md(), false).ok();
                let rb = b.exec(&s, 0, mode, false).ok();
                n += 1;
                let class = if search { b.search_class(&st) } else { None };
                let class_bad = matches!((&ra, class), (Some(m), Some(f)) if m.is_some() != f);
                let diff = match (&ra, &rb) {
                    (Some(p), Some(q)) => p != q,
                    (None, _) => false,
                    (Some(_), None) => true,
                };
                if diff || class_bad || (b.misses_start(&st, &md()) && matches!(&ra, Some(Some(_)))) {
                    bad.push(format!("{} /{}/ on {:?}", fl, pat, st));
                    break 'pat;
                }
            }
        }
    }
    Ok((pats, n, bad))
}
pub fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(rx_selfcheck, m)?)?;
    m.add_class::<StructInfer>()?;
    m.add_function(wrap_pyfunction!(struct_wrap, m)?)?;
    m.add_function(wrap_pyfunction!(struct_stats, m)?)?;
    m.add_function(wrap_pyfunction!(struct_call, m)?)?;
    m.add_function(wrap_pyfunction!(struct_hconv, m)?)?;
    m.add_function(wrap_pyfunction!(struct_re_test, m)?)?;
    Ok(())
}

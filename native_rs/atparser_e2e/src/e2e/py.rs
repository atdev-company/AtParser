// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use super::pipeline::*;
use super::read::*;
use crate::tir::conv::Conv;
use crate::tir::hc::Hc;
use crate::tir::ir::*;
use pyo3::prelude::*;
use pyo3::types::{PyBool, PyBytes, PyDict, PyFloat, PyInt, PyList, PyString, PyTuple};
use std::collections::HashMap;

fn user_cfg(cfg: Option<&Bound<'_, PyAny>>) -> Option<UserCfg> {
    let mut u = UserCfg::default();
    let c = match cfg {
        None => return Some(u),
        Some(c) if c.is_none() => return Some(u),
        Some(c) => c,
    };
    let d = c.cast_exact::<PyDict>().ok()?;
    for (k, v) in d.iter() {
        let k: String = k.cast_exact::<PyString>().ok()?.extract().ok()?;
        let cv = if v.is_none() {
            CfgVal::None
        } else if let Ok(b) = v.cast_exact::<PyBool>() {
            CfgVal::Bool(b.is_true())
        } else if v.is_exact_instance_of::<PyInt>() {
            CfgVal::Int(v.extract::<i64>().ok()?)
        } else if v.is_exact_instance_of::<PyFloat>() {
            CfgVal::Float(v.extract::<f64>().ok()?)
        } else if let Ok(s) = v.cast_exact::<PyString>() {
            CfgVal::Str(s.extract().ok()?)
        } else {
            return None;
        };
        u.items.push((k, cv));
    }
    Some(u)
}

fn out_tuple(py: Python<'_>, o: E2eOut) -> PyResult<Py<PyAny>> {
    let info = PyDict::new(py);
    if let Some(document) = o.document {
        info.set_item("document", document)?;
    }
    let hs = PyDict::new(py);
    hs.set_item("path", &o.heading_stage.path)?;
    hs.set_item("reason", &o.heading_stage.reason)?;
    if let Some(l) = &o.heading_stage.lang {
        hs.set_item("lang", l)?;
    }
    info.set_item("heading_stage", hs)?;
    info.set_item("warnings", PyList::new(py, &o.warnings)?)?;
    if let Some(f) = &o.flags {
        let t = (f.fmt.clone(), f.ts24, f.odtsep, f.ts, f.hm2, f.co, f.faq, f.att_bare, f.puanum_hwpfam);
        info.set_item("flags", t)?;
    }
    if let Some(pg) = &o.pages {
        info.set_item("pages", PyList::new(py, pg.iter().map(|(p, m)| (*p, m.as_str())))?)?;
    }
    let json = match &o.json {
        Some(b) => Some(PyBytes::new(py, b)),
        None => None,
    };
    Ok((o.md, json, o.page_md, o.fmt, o.n_pages, info).into_pyobject(py)?.into_any().unbind())
}

#[pyfunction]
#[pyo3(name = "e2e_convert", signature = (path, fmt=None, cfg=None, want_json=false, want_page_md=false, use_vlm=None, prev_fmt=None))]
pub fn e2e_convert_py(py: Python<'_>, path: &str, fmt: Option<&str>, cfg: Option<&Bound<'_, PyAny>>, want_json: bool, want_page_md: bool, use_vlm: Option<bool>, prev_fmt: Option<String>) -> PyResult<Option<Py<PyAny>>> {
    let u = match user_cfg(cfg) {
        Some(u) => u,
        None => {
            WHY.with(|w| *w.borrow_mut() = "cfg type".into());
            return Ok(None);
        }
    };
    let opts = E2eOpts { want_json, want_page_md, cfg_user: u, use_vlm, prev_fmt };
    let r = py.detach(|| super::pipeline::e2e_convert(path, fmt, &opts));
    match r {
        E2e::Done(o) if o.md.chars().any(super::mail::common::newer_case) => {
            WHY.with(|w| *w.borrow_mut() = "newer case letter".into());
            Ok(None)
        }
        E2e::Done(o) => Ok(Some(out_tuple(py, o)?)),
        E2e::Bail(m) => {
            WHY.with(|w| *w.borrow_mut() = m);
            Ok(None)
        }
    }
}
thread_local! {
    static WHY: std::cell::RefCell<String> = std::cell::RefCell::new(String::new());
}
#[pyfunction]
pub fn e2e_why() -> String {
    WHY.with(|w| w.borrow().clone())
}
#[pyfunction]
pub fn e2e_set_tables(hconv: &Bound<'_, PyDict>, off: &Bound<'_, PyDict>) -> PyResult<()> {
    let mut tab = HashMap::new();
    for (k, v) in hconv.iter() {
        tab.insert(k.extract::<String>()?, v.is_truthy()?);
    }
    let mut o = HashMap::new();
    for (k, v) in off.iter() {
        let l: Vec<String> = v.try_iter()?.map(|x| x.and_then(|y| y.extract::<String>())).collect::<PyResult<_>>()?;
        o.insert(k.extract::<String>()?, l);
    }
    set_tables(tab, o);
    Ok(())
}

#[pyfunction]
pub fn e2e_set_form(on: bool) {
    crate::emit::sheet::FORM.with(|v| v.set(on));
}

#[pyfunction]
#[pyo3(signature = (fmt, name))]
pub fn e2e_hc_on(fmt: Option<String>, name: &str) -> PyResult<(bool, bool)> {
    let err = |e: crate::util::Bail| pyo3::exceptions::PyRuntimeError::new_err(e.0);
    let mut hc = crate::tir::hc::Hc::native(super::pipeline::nat().map_err(err)?, fmt);
    Ok((hc.on(name).map_err(err)?, hc.on_cfg(name).map_err(err)?))
}

#[pyfunction]
pub fn e2e_set_toc(words: &Bound<'_, PyAny>) -> PyResult<()> {
    let mut h = std::collections::HashSet::new();
    for w in words.try_iter()? {
        h.insert(w?.extract::<String>()?.replace(' ', ""));
    }
    super::docmeta_e2e::set_toc(h);
    Ok(())
}
pub fn read_out_from_r(r: &Bound<'_, PyDict>) -> crate::util::R<ReadOut> {
    use crate::util::Bail;
    let mut ir = Ir::new();
    let mut ro = {
        let mut cv = Conv::new(&mut ir);
        let bl = match r.get_item("blocks").map_err(|_| Bail("blocks".into()))? {
            Some(b) => match cv.val(&b)? {
                Val::List(l) => l,
                _ => return Err(Bail("blocks type".into())),
            },
            None => return Err(Bail("no blocks".into())),
        };
        let mut rc: Vec<(String, Val)> = vec![];
        if let Some(c) = r.get_item("cfg").map_err(|_| Bail("cfg".into()))? {
            if !c.is_none() {
                let d = c.cast_exact::<PyDict>().map_err(|_| Bail("r.cfg type".into()))?;
                for (k, v) in d.iter() {
                    let k: String = k.extract().map_err(|_| Bail("cfg key".into()))?;
                    rc.push((k, cv.val(&v)?));
                }
            }
        }
        let mut ro = ReadOut::new(Ir::new(), bl);
        ro.cfg = rc;
        if let Ok(Some(m)) = r.get_item("meta") {
            if let Ok(d) = m.cast_exact::<PyDict>() {
                for (k, v) in d.iter() {
                    let k: String = k.extract().map_err(|_| Bail("meta key".into()))?;
                    ro.meta.push((k, cv.val(&v)?));
                }
            }
        }
        if let Ok(Some(c)) = r.get_item("comments") {
            if let Ok(l) = c.cast_exact::<PyList>() {
                for x in l.iter() {
                    ro.comments.push(cv.val(&x)?);
                }
            }
        }
        for (key, slot) in [("notes", 0), ("toc", 1)] {
            if let Ok(Some(c)) = r.get_item(key) {
                if !c.is_none() {
                    let v = cv.val(&c)?;
                    if slot == 0 {
                        ro.notes = Some(v)
                    } else {
                        ro.toc = Some(v)
                    }
                }
            }
        }
        ro
    };
    if let Ok(Some(n)) = r.get_item("n_pages") {
        if !n.is_none() {
            ro.n_pages = Some(n.extract::<i64>().map_err(|_| Bail("n_pages".into()))?);
        }
    }
    if let Ok(Some(w)) = r.get_item("page_wh") {
        if !w.is_none() {
            let t: (f64, f64) = w.extract().map_err(|_| Bail("page_wh".into()))?;
            ro.page_wh = Some(t);
        }
    }
    if let Ok(Some(w)) = r.get_item("md_override") {
        if !w.is_none() {
            ro.md_override = Some(w.extract::<String>().map_err(|_| Bail("md_override".into()))?);
        }
    }
    if let Ok(Some(w)) = r.get_item("warnings") {
        if !w.is_none() {
            ro.warnings = w.extract::<Vec<String>>().map_err(|_| Bail("warnings".into()))?;
        }
    }
    if let Ok(Some(pt)) = r.get_item("passthrough") {
        if !pt.is_none() {
            let d = pt.cast_exact::<PyDict>().map_err(|_| Bail("pt type".into()))?;
            let g = |k: &str| -> crate::util::R<Bound<'_, PyAny>> { d.get_item(k).ok().flatten().ok_or_else(|| Bail("pt key".into())) };
            let md: String = g("md")?.extract().map_err(|_| Bail("pt md".into()))?;
            let page_md: String = g("page_md")?.extract().map_err(|_| Bail("pt page_md".into()))?;
            let json = crate::emit::from_py_pub(&g("json")?)?;
            ro.passthrough = Some(Passthrough { md, page_md, json, info: crate::val::V::None, route: String::new() });
        }
    }
    if let Ok(Some(c)) = r.get_item("_chrome") {
        ro.chrome = c.extract::<Vec<(String, String)>>().map_err(|_| Bail("_chrome".into()))?;
    }
    if let Ok(Some(z)) = r.get_item("_zev") {
        if let Ok(n) = z.extract::<usize>() {
            ro.zip_events = n;
        }
    }
    ro.ir = ir;
    Ok(ro)
}
#[pyfunction]
#[pyo3(signature = (path, fmt, r, cfg=None, prev_fmt=None, want_json=false, want_page_md=false))]
pub fn e2e_from_r(py: Python<'_>, path: &str, fmt: &str, r: &Bound<'_, PyDict>, cfg: Option<&Bound<'_, PyAny>>, prev_fmt: Option<String>, want_json: bool, want_page_md: bool) -> PyResult<Option<Py<PyAny>>> {
    let u = match user_cfg(cfg) {
        Some(u) => u,
        None => return Ok(None),
    };
    let res = read_out_from_r(r);
    let mut ro = match res {
        Ok(x) => x,
        Err(e) => {
            WHY.with(|w| *w.borrow_mut() = e.0);
            return Ok(None);
        }
    };
    let opts = E2eOpts { want_json, want_page_md, cfg_user: u.clone(), use_vlm: None, prev_fmt };
    let mut items: Vec<(String, Option<bool>)> = vec![];
    for (k, v) in &u.items {
        items.push((k.clone(), if matches!(v, CfgVal::None) { None } else { Some(u.truthy(k)) }));
    }
    let over: HashMap<String, bool> = items.iter().filter_map(|(k, v)| k.strip_prefix("hc_").and_then(|n| v.map(|b| (n.to_string(), b)))).collect();
    let nat = match super::pipeline::nat_pub() {
        Ok(n) => n,
        Err(e) => {
            WHY.with(|w| *w.borrow_mut() = e.0);
            return Ok(None);
        }
    };
    let rr = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| super::pipeline::finish(ro, path, fmt, &opts, &over, nat)));
    match rr {
        Ok(Ok(o)) if o.md.chars().any(super::mail::common::newer_case) => {
            WHY.with(|w| *w.borrow_mut() = "newer case letter".into());
            Ok(None)
        }
        Ok(Ok(o)) => Ok(Some(out_tuple(py, o)?)),
        Ok(Err(e)) => {
            WHY.with(|w| *w.borrow_mut() = e.0);
            Ok(None)
        }
        Err(_) => {
            WHY.with(|w| *w.borrow_mut() = "panic".into());
            Ok(None)
        }
    }
}
thread_local! {
    static PYREAD: std::cell::RefCell<Option<Py<PyAny>>> = std::cell::RefCell::new(None);
}
#[pyfunction]
pub fn e2e_set_pyreader(f: Option<Py<PyAny>>) {
    PYREAD.with(|p| *p.borrow_mut() = f);
}
pub fn pyread(path: &str, fmt: &str, cfg: &UserCfg) -> crate::util::R<ReadOut> {
    let f = PYREAD.with(|p| p.borrow().as_ref().map(|x| Python::attach(|py| x.clone_ref(py)))).ok_or_else(|| crate::util::Bail("no pyreader".into()))?;
    Python::attach(|py| -> crate::util::R<ReadOut> {
        let d = PyDict::new(py);
        for (k, v) in &cfg.items {
            let _ = match v {
                CfgVal::None => d.set_item(k, py.None()),
                CfgVal::Bool(b) => d.set_item(k, *b),
                CfgVal::Int(i) => d.set_item(k, *i),
                CfgVal::Float(x) => d.set_item(k, *x),
                CfgVal::Str(s) => d.set_item(k, s),
            };
        }
        let r = f.call1(py, (path, fmt, d)).map_err(|_| crate::util::Bail("python reader raised".into()))?;
        let r = r.bind(py);
        let rd = r.cast_exact::<PyDict>().map_err(|_| crate::util::Bail("r type".into()))?;
        read_out_from_r(rd)
    })
}
#[pyfunction]
pub fn e2e_times(reset: bool) -> Vec<f64> {
    super::pipeline::TIMES.with(|t| {
        let v = t.borrow().to_vec();
        if reset {
            *t.borrow_mut() = [0.0; 40];
        }
        v
    })
}
#[pyfunction]
pub fn e2e_read(py: Python<'_>, path: &str, fmt: &str) -> PyResult<Py<PyAny>> {
    let nat = super::pipeline::nat_pub().map_err(|e| pyo3::exceptions::PyValueError::new_err(e.0))?;
    let mut hc = crate::tir::hc::Hc::native(nat, None);
    if std::env::var("E2E_PANIC").is_ok() {
        std::panic::set_hook(Box::new(|i| eprintln!("panic: {}", i)));
    }
    let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| super::xls::read_v(&mut hc, path, fmt, false)));
    super::detect::clear_cache();
    match r {
        Ok(Ok(v)) => Ok(crate::to_py(py, &v, &mut HashMap::new())?.unbind()),
        Ok(Err(e)) => Err(pyo3::exceptions::PyValueError::new_err(e.0)),
        Err(_) => Err(pyo3::exceptions::PyValueError::new_err("panic")),
    }
}
#[pyfunction]
#[pyo3(signature = (path, prev_fmt=None))]
pub fn e2e_detect(path: &str, prev_fmt: Option<String>) -> Option<String> {
    let nat = super::pipeline::nat_pub().ok()?;
    let mut hc = crate::tir::hc::Hc::native(nat, prev_fmt);
    let detected = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| super::detect::detect(path, &mut hc)));
    super::detect::clear_cache();
    detected.ok().and_then(|r| r.ok())
}
#[pyfunction]
pub fn e2e_prewarm() {
    crate::tir::rx::prewarm();
    crate::tir::fam_f4::prewarm();
    super::mail::pyre::prewarm();
    super::md::prewarm();
    super::web::rxs::prewarm();
    super::msg::rxl::prewarm();
}
pub fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(e2e_convert_py, m)?)?;
    m.add_function(wrap_pyfunction!(e2e_why, m)?)?;
    m.add_function(wrap_pyfunction!(e2e_html_ent, m)?)?;
    m.add_function(wrap_pyfunction!(e2e_prewarm, m)?)?;
    m.add_function(wrap_pyfunction!(e2e_detect, m)?)?;
    m.add_function(wrap_pyfunction!(e2e_read, m)?)?;
    m.add_function(wrap_pyfunction!(e2e_times, m)?)?;
    m.add_function(wrap_pyfunction!(super::compact::e2e_compact, m)?)?;
    m.add_function(wrap_pyfunction!(super::compact::e2e_covered, m)?)?;
    m.add_function(wrap_pyfunction!(super::compact::e2e_nest, m)?)?;
    m.add_function(wrap_pyfunction!(e2e_set_pyreader, m)?)?;
    m.add_function(wrap_pyfunction!(e2e_set_toc, m)?)?;
    m.add_function(wrap_pyfunction!(e2e_hc_on, m)?)?;
    m.add_function(wrap_pyfunction!(e2e_set_form, m)?)?;
    m.add_function(wrap_pyfunction!(e2e_set_tables, m)?)?;
    m.add_function(wrap_pyfunction!(e2e_from_r, m)?)?;
    m.add_function(wrap_pyfunction!(e2e_read_dump, m)?)?;
    m.add_function(wrap_pyfunction!(super::marks::e2e_sheet_marks, m)?)?;
    Ok(())
}
#[allow(dead_code)]
fn _u(_: &PyTuple) {}

#[pyfunction]
pub fn e2e_html_ent(s: &str, attr: bool) -> Option<String> {
    crate::docmeta2::html::entities(s, attr).ok()
}

#[pyfunction]
pub fn e2e_read_dump(path: &str, fmt: &str) -> String {
    let go = || -> crate::util::R<String> {
        crate::GLOBAL.begin_conversion(1536 * 1024);
        super::detect::clear_cache();
        let nat = super::pipeline::nat_pub()?;
        let rd = super::readers::reader(fmt).ok_or_else(|| crate::util::Bail("no reader".into()))?;
        let mut hcr = Hc::native(nat, Some(fmt.to_string()));
        let user = UserCfg::default();
        let mut ctx = ReadCtx { path, fmt, bytes: super::detect::cached(path), cfg_user: &user, hc: &mut hcr, want_blocks: true, prev_fmt: None };
        let ro = rd(&mut ctx)?;
        let mut s = String::from("{\"blocks\":");
        dump(&ro.ir, &Val::List(ro.blocks), &mut s);
        s.push_str(",\"meta\":{");
        for (i, (k, v)) in ro.meta.iter().enumerate() {
            if i > 0 {
                s.push(',');
            }
            jstr(k, &mut s);
            s.push(':');
            dump(&ro.ir, v, &mut s);
        }
        s.push_str("},\"comments\":[");
        for (i, v) in ro.comments.iter().enumerate() {
            if i > 0 {
                s.push(',');
            }
            dump(&ro.ir, v, &mut s);
        }
        s.push_str("],\"n_pages\":");
        match ro.n_pages {
            Some(n) => s.push_str(&n.to_string()),
            None => s.push_str("null"),
        }
        s.push_str(",\"page_wh\":");
        match ro.page_wh {
            Some((a, b)) => s.push_str(&format!("[{},{}]", a, b)),
            None => s.push_str("null"),
        }
        s.push_str(",\"warnings\":[");
        for (i, v) in ro.warnings.iter().enumerate() {
            if i > 0 {
                s.push(',');
            }
            jstr(v, &mut s);
        }
        s.push_str("],\"chrome\":[");
        for (i, (a, b)) in ro.chrome.iter().enumerate() {
            if i > 0 {
                s.push(',');
            }
            s.push('[');
            jstr(a, &mut s);
            s.push(',');
            jstr(b, &mut s);
            s.push(']');
        }
        s.push_str("]}");
        super::detect::clear_cache();
        Ok(s)
    };
    match std::panic::catch_unwind(std::panic::AssertUnwindSafe(go)) {
        Ok(Ok(s)) => s,
        Ok(Err(e)) => format!("!{}", e.0),
        Err(_) => "!panic".into(),
    }
}
fn jstr(x: &str, s: &mut String) {
    s.push('"');
    for c in x.chars() {
        match c {
            '"' => s.push_str("\\\""),
            '\\' => s.push_str("\\\\"),
            c if (c as u32) < 32 => s.push_str(&format!("\\u{:04x}", c as u32)),
            c => s.push(c),
        }
    }
    s.push('"');
}
fn dump(ir: &Ir, v: &Val, s: &mut String) {
    match v {
        Val::None => s.push_str("null"),
        Val::Bool(b) => s.push_str(if *b { "true" } else { "false" }),
        Val::Int(i) => s.push_str(&i.to_string()),
        Val::Float(f) => s.push_str(&format!("{:?}", f)),
        Val::Str(x) => jstr(x, s),
        Val::Tuple(t) => {
            s.push('[');
            for (i, x) in t.iter().enumerate() {
                if i > 0 {
                    s.push(',');
                }
                dump(ir, x, s);
            }
            s.push(']');
        }
        Val::List(l) => {
            s.push('[');
            for (i, x) in ir.list(*l).iter().enumerate() {
                if i > 0 {
                    s.push(',');
                }
                dump(ir, x, s);
            }
            s.push(']');
        }
        Val::Node(n) => {
            s.push('{');
            for (i, (k, x)) in ir.nodes[*n as usize].items.iter().enumerate() {
                if i > 0 {
                    s.push(',');
                }
                jstr(&crate::tir::sym::name(*k), s);
                s.push(':');
                dump(ir, x, s);
            }
            s.push('}');
        }
    }
}

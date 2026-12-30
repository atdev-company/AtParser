// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
mod docmeta;
mod xlsx;
mod omml_tab;
mod emit;
mod docmeta2;
mod dxrecall;
mod headtree;
mod htpats;
mod htuni;
mod ladder;
mod rxe;
mod e2e;
mod e2e_ppt;
mod doclegacy;
mod docbuild;
mod pptbuild;
mod pptcfb;
mod xls;
mod xtab;
mod omml;
mod pdf;
mod pdf2;
mod pdf4;
mod pptx;
mod unitab2;
mod zipx;
mod docx;
mod infer;
mod structure;
mod tir;
mod rx;
mod styles;
mod unitab;
mod pyuni;
#[cfg(test)]
mod pyuni_test;
mod util;
mod val;
mod xmlt;
mod zipr;

#[global_allocator]
static GLOBAL: e2e::docx::alloc::Fast = e2e::docx::alloc::Fast::new();

use pyo3::prelude::*;
use pyo3::types::{PyDict, PyList, PyTuple};
use std::cell::RefCell;
use std::collections::HashMap;
use val::V;

type Stash = Option<(String, std::rc::Rc<Vec<u8>>, Option<std::rc::Rc<zipr::Zip>>)>;
thread_local! {
    static STYLES_LANG: RefCell<(String, Option<Option<String>>)> = RefCell::new((String::new(), None));
}
thread_local! {
    static KEYS: RefCell<HashMap<&'static str, Py<PyAny>>> = RefCell::new(HashMap::new());
}
thread_local! {
    static LAST: RefCell<String> = RefCell::new(String::new());
    static STASH: RefCell<Stash> = RefCell::new(None);
}

pub(crate) fn to_py<'py>(py: Python<'py>, v: &V, memo: &mut HashMap<usize, Py<PyAny>>) -> PyResult<Bound<'py, PyAny>> {
    Ok(match v {
        V::None => py.None().into_bound(py),
        V::Bool(b) => pyo3::types::PyBool::new(py, *b).to_owned().into_any(),
        V::Int(i) => i.into_pyobject(py)?.into_any(),
        V::Float(f) => f.into_pyobject(py)?.into_any(),
        V::Str(s) => {
            if s.len() >= 1024 {
                let key = std::rc::Rc::as_ptr(s) as *const u8 as usize;
                if let Some(o) = memo.get(&key) {
                    return Ok(o.bind(py).clone());
                }
                let o = s.as_ref().into_pyobject(py)?.into_any();
                memo.insert(key, o.clone().unbind());
                o
            } else {
                s.as_ref().into_pyobject(py)?.into_any()
            }
        }
        V::List(l) => {
            let key = std::rc::Rc::as_ptr(l) as usize;
            if let Some(o) = memo.get(&key) {
                return Ok(o.bind(py).clone());
            }
            let out = PyList::empty(py);
            memo.insert(key, out.clone().into_any().unbind());
            for x in l.borrow().iter() {
                out.append(to_py(py, x, memo)?)?;
            }
            out.into_any()
        }
        V::Dict(d) => {
            let key = std::rc::Rc::as_ptr(d) as usize;
            if let Some(o) = memo.get(&key) {
                return Ok(o.bind(py).clone());
            }
            let out = PyDict::new(py);
            memo.insert(key, out.clone().into_any().unbind());
            for (k, x) in d.borrow().iter() {
                let ko = KEYS.with(|m| m.borrow_mut().entry(*k).or_insert_with(|| pyo3::types::PyString::new(py, k).into_any().unbind()).clone_ref(py));
                out.set_item(ko.bind(py), to_py(py, x, memo)?)?;
            }
            out.into_any()
        }
        V::Py(o) => o.bind(py).clone(),
        V::Tuple(t) => {
            let key = std::rc::Rc::as_ptr(t) as usize;
            if let Some(o) = memo.get(&key) {
                return Ok(o.bind(py).clone());
            }
            let items: Vec<Bound<'py, PyAny>> = t.iter().map(|x| to_py(py, x, memo)).collect::<PyResult<_>>()?;
            let out = PyTuple::new(py, items)?.into_any();
            memo.insert(key, out.clone().unbind());
            out
        }
    })
}

pub(crate) fn flags_from(t: &Bound<'_, PyTuple>) -> PyResult<docx::Flags> {
    let g = |i: usize| -> bool { t.get_item(i).and_then(|x| x.is_truthy()).unwrap_or(false) };
    Ok(docx::Flags {
        anchorabove: g(0),
        caps: g(1),
        charttl: g(2),
        dochf: g(3),
        dochfend: g(4),
        docxfloat: g(5),
        docxscaps: g(6),
        docxtoclist: g(7),
        dxemptycol: g(8),
        dxtail: g(9),
        fhdr: g(10),
        lnsplitx: g(11),
        pgcut25: g(12),
        pseudofn: g(13),
        pseudoraise: g(14),
        sliver24: g(15),
        sliver3: g(16),
        smallcaps: g(17),
        tabhdr24: g(18),
        tabsep24: g(19),
        pgmerge: g(20),
        legacy: false,
        omml: false,
        mathparen: false,
        mathfn: false,
    })
}

pub(crate) fn stash_set(path: &str, data: std::rc::Rc<Vec<u8>>, z: std::rc::Rc<zipr::Zip>, lang: Option<Option<String>>) {
    STASH.with(|s| *s.borrow_mut() = Some((path.to_string(), data, Some(z))));
    STYLES_LANG.with(|x| *x.borrow_mut() = (path.to_string(), lang));
}

fn set_last(s: &str) {
    LAST.with(|l| *l.borrow_mut() = s.to_string());
}

#[pyfunction]
fn t_norm_date(s: &str) -> (&'static str, Option<String>) {
    match docmeta2::dm::norm_date_str(s) {
        Ok(v) => ("ok", v),
        Err(e) => ("bail", Some(e.0)),
    }
}

#[pyfunction]
fn read_docx<'py>(py: Python<'py>, path: &str, flags: &Bound<'py, PyTuple>) -> PyResult<Option<Bound<'py, PyAny>>> {
    let mut tm = std::time::Instant::now();
    let fl = flags_from(flags)?;
    STASH.with(|s| *s.borrow_mut() = None);
    STYLES_LANG.with(|x| *x.borrow_mut() = (String::new(), None));
    let data = match std::fs::read(path) {
        Ok(d) => std::rc::Rc::new(d),
        Err(_) => {
            set_last("io");
            return Ok(None);
        }
    };
    docx::TIMES.with(|x| x.borrow_mut().clear());
    let t_fs = tm.elapsed().as_secs_f64() * 1000.0;
    tm = std::time::Instant::now();
    let data2 = data.clone();
    let res = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| docx::read_docx(data, fl)));
    let r = match res {
        Ok(Ok(r)) => r,
        Ok(Err(b)) => {
            set_last(&b.0);
            return Ok(None);
        }
        Err(_) => {
            set_last("panic");
            return Ok(None);
        }
    };
    let t_rd = tm.elapsed().as_secs_f64() * 1000.0;
    STYLES_LANG.with(|x| *x.borrow_mut() = (path.to_string(), r.styles_lang.clone()));
    tm = std::time::Instant::now();
    let mut memo: HashMap<usize, Py<PyAny>> = HashMap::new();
    let out = PyDict::new(py);
    let blocks = V::List(std::rc::Rc::new(RefCell::new(r.blocks)));
    out.set_item("blocks", to_py(py, &blocks, &mut memo)?)?;
    out.set_item("meta", to_py(py, &r.meta, &mut memo)?)?;
    out.set_item("n_pages", r.n_pages)?;
    match r.page_wh {
        Some((w, h)) => out.set_item("page_wh", (w, h))?,
        None => out.set_item("page_wh", py.None())?,
    }
    let comments = V::List(std::rc::Rc::new(RefCell::new(r.comments)));
    out.set_item("comments", to_py(py, &comments, &mut memo)?)?;
    out.set_item("warnings", PyList::empty(py))?;
    let t_py = tm.elapsed().as_secs_f64() * 1000.0;
    tm = std::time::Instant::now();
    drop(blocks);
    drop(r.meta);
    let t_drop = tm.elapsed().as_secs_f64() * 1000.0;
    docx::TIMES.with(|x| { let mut m = x.borrow_mut(); m.push(("W fs_read+flags", t_fs)); m.push(("W read_docx", t_rd)); m.push(("W to_py", t_py)); m.push(("W drop", t_drop)); });
    set_last("");
    STASH.with(|s| *s.borrow_mut() = Some((path.to_string(), data2, None)));
    Ok(Some(out.into_any()))
}

#[pyfunction]
fn read_docx_mem<'py>(py: Python<'py>, data: &[u8], flags: &Bound<'py, PyTuple>, legacy: bool) -> PyResult<Option<Bound<'py, PyAny>>> {
    let mut fl = flags_from(flags)?;
    fl.legacy = legacy;
    read_docx_mem_impl(py, data, fl)
}
pub(crate) fn read_docx_mem_impl<'py>(py: Python<'py>, data: &[u8], fl: docx::Flags) -> PyResult<Option<Bound<'py, PyAny>>> {
    STASH.with(|s| *s.borrow_mut() = None);
    STYLES_LANG.with(|x| *x.borrow_mut() = (String::new(), None));
    docx::TIMES.with(|x| x.borrow_mut().clear());
    let d = std::rc::Rc::new(data.to_vec());
    let res = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| docx::read_docx(d, fl)));
    let r = match res {
        Ok(Ok(r)) => r,
        Ok(Err(b)) => {
            set_last(&b.0);
            return Ok(None);
        }
        Err(_) => {
            set_last("panic");
            return Ok(None);
        }
    };
    let mut memo: HashMap<usize, Py<PyAny>> = HashMap::new();
    let out = PyDict::new(py);
    let blocks = V::List(std::rc::Rc::new(RefCell::new(r.blocks)));
    out.set_item("blocks", to_py(py, &blocks, &mut memo)?)?;
    out.set_item("meta", to_py(py, &r.meta, &mut memo)?)?;
    out.set_item("n_pages", r.n_pages)?;
    match r.page_wh {
        Some((w, h)) => out.set_item("page_wh", (w, h))?,
        None => out.set_item("page_wh", py.None())?,
    }
    let comments = V::List(std::rc::Rc::new(RefCell::new(r.comments)));
    out.set_item("comments", to_py(py, &comments, &mut memo)?)?;
    out.set_item("warnings", PyList::empty(py))?;
    set_last("");
    Ok(Some(out.into_any()))
}

fn dm_zip(path: &str) -> Result<std::rc::Rc<zipr::Zip>, util::Bail> {
    let got = STASH.with(|s| {
        let mut b = s.borrow_mut();
        match b.as_mut() {
            Some((p, d, z)) if p == path => {
                if z.is_none() {
                    match zipr::Zip::open(d.clone()) {
                        Ok(zz) => *z = Some(std::rc::Rc::new(zz)),
                        Err(e) => return Some(Err(e)),
                    }
                }
                Some(Ok(z.as_ref().unwrap().clone()))
            }
            _ => None,
        }
    });
    if let Some(r) = got {
        return r;
    }
    let d = match std::fs::read(path) {
        Ok(d) => std::rc::Rc::new(d),
        Err(_) => return Err(util::Bail("io".into())),
    };
    let z = std::rc::Rc::new(zipr::Zip::open(d.clone())?);
    STASH.with(|s| *s.borrow_mut() = Some((path.to_string(), d, Some(z.clone()))));
    Ok(z)
}

fn pv_to_py<'py>(py: Python<'py>, v: &docmeta::PV) -> PyResult<Bound<'py, PyAny>> {
    Ok(match v {
        docmeta::PV::S(s) => s.as_str().into_pyobject(py)?.into_any(),
        docmeta::PV::I(i) => i.into_pyobject(py)?.into_any(),
        docmeta::PV::F(f) => f.into_pyobject(py)?.into_any(),
        docmeta::PV::B(b) => pyo3::types::PyBool::new(py, *b).to_owned().into_any(),
    })
}

fn meta_to_py<'py>(py: Python<'py>, m: &docmeta::Meta) -> PyResult<Bound<'py, PyDict>> {
    let d = PyDict::new(py);
    for (k, v) in m.strs.iter().chain(m.dates.iter()) {
        match v {
            Some(s) => d.set_item(*k, s.as_str())?,
            None => d.set_item(*k, py.None())?,
        }
    }
    d.set_item("authors", PyList::new(py, m.authors.iter().map(|s| s.as_str()))?)?;
    d.set_item("keywords", PyList::new(py, m.keywords.iter().map(|s| s.as_str()))?)?;
    match m.page_count {
        Some(v) => d.set_item("page_count", v)?,
        None => d.set_item("page_count", py.None())?,
    }
    d.set_item("slide_count", py.None())?;
    d.set_item("sheet_count", py.None())?;
    d.set_item("sheet_names", py.None())?;
    let st = PyDict::new(py);
    for (k, v) in m.stated.iter() {
        st.set_item(*k, *v)?;
    }
    d.set_item("stated", st)?;
    let cu = PyDict::new(py);
    for (k, v) in m.custom.iter() {
        cu.set_item(k.as_str(), pv_to_py(py, v)?)?;
    }
    d.set_item("custom", cu)?;
    let raw = PyDict::new(py);
    for (std, kv) in m.raw.iter() {
        let sub = PyDict::new(py);
        for (k, v) in kv.iter() {
            sub.set_item(k.as_str(), pv_to_py(py, v)?)?;
        }
        raw.set_item(*std, sub)?;
    }
    d.set_item("raw", raw)?;
    d.set_item("standards", PyList::new(py, m.standards.iter().copied())?)?;
    d.set_item("errors", PyList::empty(py))?;
    d.set_item("email", py.None())?;
    d.set_item("image", py.None())?;
    d.set_item("text", py.None())?;
    Ok(d)
}

#[pyfunction]
fn docmeta_ooxml<'py>(py: Python<'py>, path: &str, fmt: &str) -> PyResult<Option<Bound<'py, PyDict>>> {
    if fmt != "docx" {
        return Ok(None);
    }
    let res = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| -> Result<docmeta::Meta, util::Bail> {
        let z = dm_zip(path)?;
        docmeta::ooxml_docx(&z, fmt)
    }));
    match res {
        Ok(Ok(m)) => Ok(Some(meta_to_py(py, &m)?)),
        Ok(Err(b)) => {
            set_last(&b.0);
            Ok(None)
        }
        Err(_) => {
            set_last("panic");
            Ok(None)
        }
    }
}

#[pyfunction]
fn docmeta_lang(path: &str, fmt: &str) -> Option<String> {
    if fmt != "docx" {
        return None;
    }
    let res = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| -> Result<Option<String>, util::Bail> {
        let z = dm_zip(path)?;
        let pre = STYLES_LANG.with(|x| { let b = x.borrow(); if b.0 == path { b.1.clone() } else { None } });
        docmeta::lang_docx(&z, pre)
    }));
    match res {
        Ok(Ok(v)) => Some(v.unwrap_or_default()),
        Ok(Err(b)) => {
            set_last(&b.0);
            None
        }
        Err(_) => None,
    }
}

#[pyfunction]
fn release() {
    STASH.with(|s| *s.borrow_mut() = None);
    STYLES_LANG.with(|x| *x.borrow_mut() = (String::new(), None));
}

#[pyfunction]
fn last_times() -> Vec<(String, f64)> {
    docx::TIMES.with(|x| x.borrow().iter().map(|(a, b)| (a.to_string(), *b)).collect())
}

#[pyfunction]
pub(crate) fn last_bail() -> String {
    LAST.with(|l| l.borrow().clone())
}

#[pyfunction]
fn version() -> &'static str {
    "0.1.0"
}

#[pymodule]
fn atparser_e2e(m: &Bound<'_, PyModule>) -> PyResult<()> {
    std::panic::set_hook(Box::new(|_| {}));
    m.add_function(wrap_pyfunction!(t_norm_date, m)?)?;
    m.add_function(wrap_pyfunction!(read_docx, m)?)?;
    m.add_function(wrap_pyfunction!(read_docx_mem, m)?)?;
    m.add_function(wrap_pyfunction!(docmeta_ooxml, m)?)?;
    m.add_function(wrap_pyfunction!(docmeta_lang, m)?)?;
    m.add_function(wrap_pyfunction!(release, m)?)?;
    m.add_function(wrap_pyfunction!(last_bail, m)?)?;
    m.add_function(wrap_pyfunction!(last_times, m)?)?;
    m.add_function(wrap_pyfunction!(version, m)?)?;
    m.add_class::<pptx::SlideWrap>()?;
    m.add_class::<pptx::BoundSlide>()?;
    m.add_class::<pptx::Holder>()?;
    m.add_function(wrap_pyfunction!(pptx::pptx_install, m)?)?;
    m.add_function(wrap_pyfunction!(pptx::pptx_last, m)?)?;
    m.add_function(wrap_pyfunction!(pptx::pptx_stats, m)?)?;
    m.add_function(wrap_pyfunction!(pptx::pptx_stats_reset, m)?)?;
    m.add_function(wrap_pyfunction!(pptx::pptx_times, m)?)?;
    m.add_function(wrap_pyfunction!(pptx::pptx_times_reset, m)?)?;
    m.add_class::<xlsx::py::XlsxRead>()?;
    m.add_function(wrap_pyfunction!(xlsx::py::xlsx_install, m)?)?;
    m.add_function(wrap_pyfunction!(xlsx::py::xlsx_last, m)?)?;
    m.add_function(wrap_pyfunction!(xlsx::py::xlsx_stats, m)?)?;
    m.add_function(wrap_pyfunction!(xlsx::py::xlsx_stats_reset, m)?)?;
    m.add_class::<xls::py::XlsRead>()?;
    m.add_function(wrap_pyfunction!(xls::py::xls_install, m)?)?;
    m.add_function(wrap_pyfunction!(xls::py::xls_last, m)?)?;
    m.add_function(wrap_pyfunction!(xls::py::xls_stats, m)?)?;
    m.add_class::<doclegacy::DocxLegacyRead>()?;
    m.add_function(wrap_pyfunction!(doclegacy::docx_legacy_install, m)?)?;
    m.add_function(wrap_pyfunction!(docbuild::py::doc_build_parts, m)?)?;
    m.add_function(wrap_pyfunction!(docbuild::py::doc_build_err, m)?)?;
    m.add_function(wrap_pyfunction!(docbuild::py::doc_native_install, m)?)?;
    m.add_function(wrap_pyfunction!(docbuild::py::zl_test, m)?)?;
    m.add_function(wrap_pyfunction!(docbuild::py::mtef_test, m)?)?;
    m.add_function(wrap_pyfunction!(docbuild::py::doc_last, m)?)?;
    m.add_function(wrap_pyfunction!(pptbuild::py::ppt_build_parts, m)?)?;
    m.add_function(wrap_pyfunction!(pptbuild::py::ppt_native_install, m)?)?;
    m.add_function(wrap_pyfunction!(pptbuild::py::ppt_last, m)?)?;
    m.add_function(wrap_pyfunction!(pptbuild::sniff::detect_install, m)?)?;
    m.add_class::<pptbuild::sniff::RsOle>()?;
    m.add_function(wrap_pyfunction!(pptbuild::py::ole_probe, m)?)?;
    m.add_function(wrap_pyfunction!(pptbuild::py::odf_probe, m)?)?;
    m.add_class::<pptcfb::PptCfb>()?;
    m.add_function(wrap_pyfunction!(pptcfb::ppt_cfb_install, m)?)?;
    pdf::register(m)?;
    pdf2::register(m)?;
    pdf4::register(m)?;
    infer::register(m)?;
    structure::register(m)?;
    tir::register(m)?;
    emit::register(m)?;
    docmeta2::register(m)?;
    headtree::py::register(m)?;
    e2e::register(m)?;
    e2e_ppt::register(m)?;
    Ok(())
}

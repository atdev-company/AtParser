// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use pyo3::prelude::*;
use pyo3::types::{PyBytes, PyDict, PyList, PyTuple};

#[pyfunction]
pub fn doc_build_parts<'py>(py: Python<'py>, path: &str) -> PyResult<Option<Bound<'py, PyAny>>> {
    let raw = match std::fs::read(path) {
        Ok(r) => r,
        Err(_) => return Ok(None),
    };
    let res = std::panic::catch_unwind(|| super::build::doc_to_parts(&raw));
    match res {
        Ok(Ok(parts)) => {
            let l = PyList::empty(py);
            for (n, b) in parts {
                l.append((n, PyBytes::new(py, &b)))?;
            }
            Ok(Some(l.into_any()))
        }
        _ => Ok(None),
    }
}
#[pyfunction]
pub fn doc_build_err(path: &str) -> String {
    super::LASTERR.with(|l| l.borrow_mut().clear());
    let raw = match std::fs::read(path) {
        Ok(r) => r,
        Err(_) => return "io".into(),
    };
    let r = std::panic::catch_unwind(|| super::build::doc_to_parts(&raw));
    match r {
        Ok(Ok(_)) => String::new(),
        Ok(Err(e)) => format!("{:?} {}", e, super::LASTERR.with(|l| l.borrow().clone())),
        Err(_) => "panic".into(),
    }
}
#[allow(dead_code)]
fn _unused(_: &Bound<'_, PyDict>, _: &Bound<'_, PyTuple>) {}

#[pyfunction]
pub fn zl_test<'py>(py: Python<'py>, raw: &[u8]) -> Option<Bound<'py, PyBytes>> {
    match super::escher::zdecompress(raw) {
        Ok(Some(v)) => Some(PyBytes::new(py, &v)),
        _ => None,
    }
}

#[pyclass(name = "DocNativeRead", module = "atparser_rs")]
pub struct DocNativeRead {
    orig: Py<PyAny>,
    hooks: Py<PyTuple>,
}
#[pymethods]
impl DocNativeRead {
    #[pyo3(signature = (*args, **kwargs))]
    fn __call__(&self, py: Python<'_>, args: &Bound<'_, PyTuple>, kwargs: Option<&Bound<'_, PyDict>>) -> PyResult<Py<PyAny>> {
        if args.len() == 1 && kwargs.map_or(true, |k| k.is_empty()) {
            let a = args.get_item(0)?;
            match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| try_fast(py, self, &a))) {
                Ok(Ok(Some(r))) => return Ok(r),
                _ => {}
            }
        }
        self.orig.call(py, args, kwargs)
    }
}
fn env_set(k: &str) -> bool {
    std::env::var_os(k).map_or(false, |v| !v.is_empty())
}
thread_local! {
    static DOCLAST: std::cell::RefCell<String> = std::cell::RefCell::new(String::new());
}
fn set_doclast(s: &str) {
    DOCLAST.with(|l| *l.borrow_mut() = s.to_string());
}
#[pyfunction]
pub fn doc_last() -> String {
    DOCLAST.with(|l| l.borrow().clone())
}
fn try_fast(py: Python<'_>, w: &DocNativeRead, a: &Bound<'_, PyAny>) -> PyResult<Option<Py<PyAny>>> {
    set_doclast("pre");
    let hooks = w.hooks.bind(py);
    let hconv = hooks.get_item(0)?;
    let names = hooks.get_item(1)?;
    let trace = hooks.get_item(2)?;
    if trace.getattr("ON")?.is_truthy()? || env_set("ATPARSER_FIGVLM") || env_set("ATPARSER_DOC_DEVIGN") {
        return Ok(None);
    }
    let path: String = match a.extract() {
        Ok(p) => p,
        Err(_) => return Ok(None),
    };
    let raw = match std::fs::read(&path) {
        Ok(r) => r,
        Err(_) => return Ok(None),
    };
    super::LASTERR.with(|l| l.borrow_mut().clear());
    let parts = match super::build::doc_to_parts(&raw) {
        Ok(p) => p,
        Err(e) => {
            set_doclast(&format!("build {:?} {}", e, super::LASTERR.with(|l| l.borrow().clone())));
            return Ok(None);
        }
    };
    let zip = super::build::zip_image(&parts);
    let mut hv: Vec<bool> = Vec::new();
    for n in names.try_iter()? {
        hv.push(hconv.call1((py.None(), n?))?.is_truthy()?);
    }
    let t = PyTuple::new(py, hv)?;
    let mut fl = crate::flags_from(&t)?;
    fl.legacy = true;
    fl.omml = true;
    fl.mathparen = hconv.call1((py.None(), "mathparen"))?.is_truthy()?;
    fl.mathfn = hconv.call1((py.None(), "mathfn"))?.is_truthy()?;
    match crate::read_docx_mem_impl(py, &zip, fl)? {
        Some(o) => {
            let wl = o.get_item("warnings")?;
            wl.call_method1("append", ("native Word reader (doc)",))?;
            set_doclast("ok");
            Ok(Some(o.unbind()))
        }
        None => {
            set_doclast(&format!("docx {}", crate::last_bail()));
            Ok(None)
        }
    }
}
#[pyfunction]
pub fn doc_native_install(py: Python<'_>, orig: &Bound<'_, PyAny>, hooks: &Bound<'_, PyTuple>) -> PyResult<Py<PyAny>> {
    Ok(Py::new(py, DocNativeRead { orig: orig.clone().unbind(), hooks: hooks.clone().unbind() })?.into_any())
}

#[pyfunction]
pub fn mtef_test(raw: &[u8]) -> Option<String> {
    super::LASTERR.with(|l| l.borrow_mut().clear());
    match super::mtef::to_omml(raw) {
        Ok(s) => Some(s),
        Err(e) => {
            if std::env::var_os("MTEF_DBG").is_some() {
                eprintln!("mtef err {:?} {}", e, super::LASTERR.with(|l| l.borrow().clone()));
            }
            None
        }
    }
}

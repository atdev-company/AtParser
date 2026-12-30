// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use pyo3::prelude::*;
use pyo3::types::{PyBytes, PyDict, PyList, PyTuple};

thread_local! {
    static LAST: std::cell::RefCell<String> = std::cell::RefCell::new(String::new());
}
fn set_last(s: &str) {
    LAST.with(|l| *l.borrow_mut() = s.to_string());
}
#[pyfunction]
pub fn ppt_last() -> String {
    LAST.with(|l| l.borrow().clone())
}

#[pyfunction]
pub fn ppt_build_parts<'py>(py: Python<'py>, path: &str) -> PyResult<Option<Bound<'py, PyAny>>> {
    let raw = match std::fs::read(path) {
        Ok(r) => r,
        Err(_) => return Ok(None),
    };
    crate::docbuild::LASTERR.with(|l| l.borrow_mut().clear());
    let emb_fn = py.import("atparser.formats.ppt_native")?.getattr("_embedded_readable")?;
    let emb = make_emb(py, emb_fn);
    let res = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| super::build::ppt_to_parts(&raw, &emb)));
    match res {
        Ok(Ok(parts)) => {
            let l = PyList::empty(py);
            for (n, b) in parts {
                l.append((n, PyBytes::new(py, &b)))?;
            }
            Ok(Some(l.into_any()))
        }
        Ok(Err(e)) => {
            set_last(&format!("{:?} {}", e, crate::docbuild::LASTERR.with(|l| l.borrow().clone())));
            Ok(None)
        }
        Err(_) => {
            set_last("panic");
            Ok(None)
        }
    }
}

#[pyclass(name = "PptNativeRead", module = "atparser_rs")]
pub struct PptNativeRead {
    orig: Py<PyAny>,
    hooks: Py<PyTuple>,
}
fn make_emb<'py>(py: Python<'py>, f: Bound<'py, PyAny>) -> impl Fn(&str, &[u8]) -> crate::docbuild::R<()> + 'py {
    move |prog: &str, raw: &[u8]| match f.call1((prog, PyBytes::new(py, raw))) {
        Ok(_) => Ok(()),
        Err(e) => {
            if e.get_type(py).name().map_or(false, |n| n.to_string() == "Unsupported") {
                Err(crate::docbuild::er(crate::docbuild::Er::U, file!(), line!()))
            } else {
                Err(crate::docbuild::er(crate::docbuild::Er::B, file!(), line!()))
            }
        }
    }
}
fn env_set(k: &str) -> bool {
    std::env::var_os(k).map_or(false, |v| !v.is_empty())
}
#[pymethods]
impl PptNativeRead {
    #[pyo3(signature = (*args, **kwargs))]
    fn __call__(&self, py: Python<'_>, args: &Bound<'_, PyTuple>, kwargs: Option<&Bound<'_, PyDict>>) -> PyResult<Py<PyAny>> {
        if args.len() == 1 && kwargs.map_or(true, |k| k.is_empty()) {
            let a = args.get_item(0)?;
            match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| try_fast(py, self, &a))) {
                Ok(Ok(Some(r))) => return Ok(r),
                Ok(Err(_)) => {
                    set_last("pyerr");
                }
                _ => {}
            }
        }
        self.orig.call(py, args, kwargs)
    }
}
fn try_fast(py: Python<'_>, w: &PptNativeRead, a: &Bound<'_, PyAny>) -> PyResult<Option<Py<PyAny>>> {
    set_last("pre");
    let hooks = w.hooks.bind(py);
    let finish = hooks.get_item(0)?;
    let trace = hooks.get_item(1)?;
    if trace.getattr("ON")?.is_truthy()? || env_set("ATPARSER_PPT_EMB") || env_set("ATPARSER_PPT_AF_TOL") {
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
    crate::docbuild::LASTERR.with(|l| l.borrow_mut().clear());
    let emb_fn = hooks.get_item(2)?;
    let emb = make_emb(py, emb_fn);
    let parts = match super::build::ppt_to_parts(&raw, &emb) {
        Ok(p) => p,
        Err(e) => {
            set_last(&format!("build {:?} {}", e, crate::docbuild::LASTERR.with(|l| l.borrow().clone())));
            return Ok(None);
        }
    };
    let dict = PyDict::new(py);
    for (n, b) in parts {
        dict.set_item(n, PyBytes::new(py, &b))?;
    }
    match finish.call1((dict,)) {
        Ok(r) => {
            set_last("ok");
            Ok(Some(r.unbind()))
        }
        Err(e) => {
            set_last(&format!("finish {}", e.get_type(py).name().map(|n| n.to_string()).unwrap_or_default()));
            Ok(None)
        }
    }
}
#[pyfunction]
pub fn ppt_native_install(py: Python<'_>, orig: &Bound<'_, PyAny>, hooks: &Bound<'_, PyTuple>) -> PyResult<Py<PyAny>> {
    Ok(Py::new(py, PptNativeRead { orig: orig.clone().unbind(), hooks: hooks.clone().unbind() })?.into_any())
}

#[pyfunction]
pub fn ole_probe<'py>(py: Python<'py>, raw: &[u8]) -> PyResult<Option<Bound<'py, PyAny>>> {
    let r = std::panic::catch_unwind(|| super::ole::ole_probe(raw));
    match r {
        Ok(Some((kids, c8))) => {
            let l = PyList::empty(py);
            for (ty, name, data) in kids {
                l.append((ty, name, data.map(|d| PyBytes::new(py, &d))))?;
            }
            Ok(Some((l, c8).into_pyobject(py)?.into_any()))
        }
        _ => Ok(None),
    }
}
#[pyfunction]
pub fn odf_probe<'py>(py: Python<'py>, raw: &[u8]) -> PyResult<Option<(u8, Bound<'py, PyBytes>)>> {
    let r = std::panic::catch_unwind(|| super::ole::odf_probe(raw));
    match r {
        Ok(Some((k, v))) => Ok(Some((k, PyBytes::new(py, &v)))),
        _ => Ok(None),
    }
}

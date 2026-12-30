// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use crate::util::Bail;
use crate::val::V;
use crate::xlsx::{flag_names, Flags};
use pyo3::prelude::*;
use pyo3::types::{PyDict, PyTuple};
use std::cell::RefCell;
use std::collections::HashMap;

thread_local! {
    pub static LAST: RefCell<String> = RefCell::new(String::new());
    pub static STATS: RefCell<HashMap<String, u64>> = RefCell::new(HashMap::new());
}
fn note(s: &str) {
    LAST.with(|l| *l.borrow_mut() = s.to_string());
    STATS.with(|m| *m.borrow_mut().entry(s.to_string()).or_insert(0) += 1);
}
#[pyclass(name = "XlsRead", module = "atparser_rs")]
pub struct XlsRead {
    orig: Py<PyAny>,
    hooks: Py<PyTuple>,
}
#[pymethods]
impl XlsRead {
    #[pyo3(signature = (*args, **kwargs))]
    fn __call__(&self, py: Python<'_>, args: &Bound<'_, PyTuple>, kwargs: Option<&Bound<'_, PyDict>>) -> PyResult<Py<PyAny>> {
        if args.len() == 1 && kwargs.map_or(true, |k| k.is_empty()) {
            let path = args.get_item(0)?;
            match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| try_fast(py, self, &path))) {
                Ok(Ok(Some(r))) => return Ok(r),
                Ok(Ok(None)) => {}
                _ => note("panic-or-error"),
            }
        }
        self.orig.call(py, args, kwargs)
    }
}
fn try_fast(py: Python<'_>, w: &XlsRead, path: &Bound<'_, PyAny>) -> PyResult<Option<Py<PyAny>>> {
    let hooks = w.hooks.bind(py);
    let hconv = hooks.get_item(0)?;
    let trace = hooks.get_item(1)?;
    let emb = hooks.get_item(2)?;
    if trace.getattr("ON")?.is_truthy()? {
        note("py-state");
        return Ok(None);
    }
    for k in ["grid", "disp", "nosheetname"] {
        if emb.get_item(k)?.is_truthy()? {
            note("emb");
            return Ok(None);
        }
    }
    let path: String = match path.extract() {
        Ok(p) => p,
        Err(_) => return Ok(None),
    };
    let raw = match std::fs::read(&path) {
        Ok(r) => r,
        Err(_) => return Ok(None),
    };
    let names = flag_names();
    let mut hv = Vec::with_capacity(names.len());
    for n in &names {
        hv.push(hconv.call1((py.None(), *n))?.is_truthy()?);
    }
    let fl = Flags::from_slice(&hv);
    let v: V = match super::native::read_xls(&raw, &fl, false) {
        Ok(v) => v,
        Err(Bail(b)) => {
            note(&b);
            return Ok(None);
        }
    };
    let mut memo: HashMap<usize, Py<PyAny>> = HashMap::new();
    let out = crate::to_py(py, &v, &mut memo)?;
    note("ok");
    Ok(Some(out.unbind()))
}
#[pyfunction]
pub fn xls_install(py: Python<'_>, orig: &Bound<'_, PyAny>, hooks: &Bound<'_, PyTuple>) -> PyResult<Py<PyAny>> {
    Ok(Py::new(py, XlsRead { orig: orig.clone().unbind(), hooks: hooks.clone().unbind() })?.into_any())
}
#[pyfunction]
pub fn xls_last() -> String {
    LAST.with(|l| l.borrow().clone())
}
#[pyfunction]
pub fn xls_stats() -> Vec<(String, u64)> {
    STATS.with(|m| {
        let mut v: Vec<(String, u64)> = m.borrow().iter().map(|(k, v)| (k.clone(), *v)).collect();
        v.sort();
        v
    })
}

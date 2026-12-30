// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use super::*;
use pyo3::exceptions::PyException;
use pyo3::prelude::*;
use pyo3::types::{PyBytes, PyDict, PyTuple};
use std::cell::RefCell;

thread_local! {
    pub static LAST: RefCell<String> = RefCell::new(String::new());
    pub static STATS: RefCell<HashMap<String, u64>> = RefCell::new(HashMap::new());
}
fn note(s: &str) {
    LAST.with(|l| *l.borrow_mut() = s.to_string());
    STATS.with(|m| *m.borrow_mut().entry(s.to_string()).or_insert(0) += 1);
}

struct PyHooks<'py> {
    py: Python<'py>,
    modname: String,
    module: RefCell<Option<Bound<'py, PyAny>>>,
}
fn bl(s: &str) -> Bail {
    Bail(s.to_string())
}
impl<'py> Hooks for PyHooks<'py> {
    fn chart_table(&self, bytes: &[u8]) -> R<(Option<V>, String)> {
        let py = self.py;
        if self.module.borrow().is_none() {
            let m = py.import(self.modname.as_str()).map_err(|_| bl("chart-import"))?;
            *self.module.borrow_mut() = Some(m.into_any());
        }
        let m = self.module.borrow().as_ref().unwrap().clone();
        let f = m.getattr("chart_xml_to_table").map_err(|_| bl("chart-attr"))?;
        let kw = PyDict::new(py);
        kw.set_item("display", false).map_err(|_| bl("chart-kw"))?;
        match f.call((PyBytes::new(py, bytes),), Some(&kw)) {
            Ok(r) => {
                let t = r.cast::<PyTuple>().map_err(|_| bl("chart-ret"))?;
                if t.len() != 2 {
                    return Err(bl("chart-ret"));
                }
                let tab = t.get_item(0).map_err(|_| bl("chart-ret"))?;
                let title = t.get_item(1).map_err(|_| bl("chart-ret"))?;
                if !tab.is_truthy().map_err(|_| bl("chart-truthy"))? {
                    return Ok((None, String::new()));
                }
                let title: String = title.extract().map_err(|_| bl("chart-title"))?;
                Ok((Some(V::Py(Rc::new(tab.unbind()))), title))
            }
            Err(e) => {
                if e.is_instance_of::<PyException>(py) {
                    Ok((None, String::new()))
                } else {
                    Err(bl("chart-baseexc"))
                }
            }
        }
    }
}

#[pyclass(name = "XlsxRead", module = "atparser_rs")]
pub struct XlsxRead {
    orig: Py<PyAny>,
    hooks: Py<PyTuple>,
}

#[pymethods]
impl XlsxRead {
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

fn try_fast(py: Python<'_>, w: &XlsxRead, path: &Bound<'_, PyAny>) -> PyResult<Option<Py<PyAny>>> {
    let hooks = w.hooks.bind(py);
    let hconv = hooks.get_item(0)?;
    let trace = hooks.get_item(1)?;
    let emb = hooks.get_item(2)?;
    let modname: String = hooks.get_item(3)?.extract()?;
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
    {
        let p = std::path::Path::new(&path);
        let abs = std::fs::canonicalize(p).ok();
        let from_xls = abs.as_ref().map_or(true, |a| {
            let d = a.parent().and_then(|x| x.file_name()).map(|x| x.to_string_lossy().to_string()).unwrap_or_default();
            let f = a.file_name().map(|x| x.to_string_lossy().to_string()).unwrap_or_default();
            d.starts_with("atparser_lo_") && f.starts_with("in.")
        });
        if from_xls {
            note("from-xls");
            return Ok(None);
        }
    }
    let zip = match std::fs::read(&path).map_err(|_| Bail("io".into())).and_then(|d| crate::zipr::Zip::open(Rc::new(d))) {
        Ok(z) => z,
        Err(b) => {
            note(&b.0);
            return Ok(None);
        }
    };
    let names = flag_names();
    let mut hv = Vec::with_capacity(names.len());
    for n in &names {
        hv.push(hconv.call1((py.None(), *n))?.is_truthy()?);
    }
    let fl = Flags::from_slice(&hv);
    let ph = PyHooks { py, modname, module: RefCell::new(None) };
    let res = read_xlsx(&zip, &fl, &ph);
    let v = match res {
        Ok(v) => v,
        Err(b) => {
            note(&b.0);
            return Ok(None);
        }
    };
    let mut memo: HashMap<usize, Py<PyAny>> = HashMap::new();
    let out = crate::to_py(py, &v, &mut memo)?;
    note("ok");
    Ok(Some(out.unbind()))
}

#[pyfunction]
pub fn xlsx_install(py: Python<'_>, orig: &Bound<'_, PyAny>, hooks: &Bound<'_, PyTuple>) -> PyResult<Py<PyAny>> {
    Ok(Py::new(py, XlsxRead { orig: orig.clone().unbind(), hooks: hooks.clone().unbind() })?.into_any())
}
#[pyfunction]
pub fn xlsx_last() -> String {
    LAST.with(|l| l.borrow().clone())
}
#[pyfunction]
pub fn xlsx_stats() -> Vec<(String, u64)> {
    STATS.with(|m| {
        let mut v: Vec<(String, u64)> = m.borrow().iter().map(|(k, v)| (k.clone(), *v)).collect();
        v.sort();
        v
    })
}
#[pyfunction]
pub fn xlsx_stats_reset() {
    STATS.with(|m| m.borrow_mut().clear());
}

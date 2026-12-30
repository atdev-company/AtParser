// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use super::ole::{Node, Ole};
use pyo3::exceptions::PyOSError;
use pyo3::prelude::*;
use pyo3::types::{PyBytes, PyDict, PyList, PyTuple};
use std::cell::RefCell;

#[pyclass(unsendable, name = "RsOle", module = "atparser_rs")]
pub struct RsOle {
    ole: RefCell<Ole>,
    path: String,
    fallback: RefCell<Option<Py<PyAny>>>,
}
impl RsOle {
    fn real(&self, py: Python<'_>) -> PyResult<Py<PyAny>> {
        if let Some(f) = self.fallback.borrow().as_ref() {
            return Ok(f.clone_ref(py));
        }
        let o = py.import("olefile")?.getattr("OleFileIO")?.call1((self.path.as_str(),))?.unbind();
        *self.fallback.borrow_mut() = Some(o.clone_ref(py));
        Ok(o)
    }
}
fn walk(nodes: &[Node], prefix: &mut Vec<String>, out: &mut Vec<Vec<String>>, streams: bool, storages: bool) {
    for n in nodes {
        if n.ty == 1 {
            if storages {
                let mut p = prefix.clone();
                p.push(n.name.clone());
                out.push(p);
            }
            prefix.push(n.name.clone());
            walk(&n.kids, prefix, out, streams, storages);
            prefix.pop();
        } else if n.ty == 2 && streams {
            let mut p = prefix.clone();
            p.push(n.name.clone());
            out.push(p);
        }
    }
}
fn name_eq(a: &str, b: &str) -> bool {
    a == b || (a.is_ascii() && b.is_ascii() && a.eq_ignore_ascii_case(b))
}
#[pymethods]
impl RsOle {
    #[pyo3(signature = (streams=true, storages=false))]
    fn listdir(&self, streams: bool, storages: bool) -> Vec<Vec<String>> {
        let mut out = Vec::new();
        walk(&self.ole.borrow().tree, &mut Vec::new(), &mut out, streams, storages);
        out
    }
    fn openstream(&self, py: Python<'_>, filename: &Bound<'_, PyAny>) -> PyResult<Py<PyAny>> {
        let path: Option<Vec<String>> = if let Ok(s) = filename.extract::<String>() {
            Some(s.split('/').map(|x| x.to_string()).collect())
        } else if let Ok(v) = filename.extract::<Vec<String>>() {
            Some(v)
        } else {
            None
        };
        if let Some(path) = path {
            let mut hit: Option<(u8, u32, u64)> = None;
            let mut exotic = false;
            {
                let o = self.ole.borrow();
                let mut nodes: &[Node] = &o.tree;
                let mut ok = true;
                for name in &path {
                    match nodes.iter().find(|k| name_eq(&k.name, name)) {
                        Some(k) => {
                            hit = Some((k.ty, k.start, k.size));
                            nodes = &k.kids;
                        }
                        None => {
                            ok = false;
                            exotic |= !name.is_ascii();
                            break;
                        }
                    }
                }
                if !ok {
                    hit = None;
                }
            }
            if !exotic {
                match hit {
                    None => return Err(PyOSError::new_err("file not found")),
                    Some((ty, _, _)) if ty != 2 => return Err(PyOSError::new_err("this file is not a stream")),
                    Some((_, st, sz)) => {
                        let r = self.ole.borrow_mut().read_stream(st, sz);
                        if let Ok(data) = r {
                            return Ok(py.import("io")?.getattr("BytesIO")?.call1((PyBytes::new(py, &data),))?.unbind());
                        }
                    }
                }
            }
        }
        let real = self.real(py)?;
        Ok(real.call_method1(py, "openstream", (filename,))?)
    }
    fn close(&self, py: Python<'_>) -> PyResult<()> {
        let f = self.fallback.borrow_mut().take();
        if let Some(f) = f {
            f.call_method0(py, "close")?;
        }
        Ok(())
    }
    fn __getattr__(&self, py: Python<'_>, name: &str) -> PyResult<Py<PyAny>> {
        let real = self.real(py)?;
        Ok(real.getattr(py, name)?)
    }
}

#[pyclass(name = "OleDetect", module = "atparser_rs")]
pub struct OleDetect {
    orig: Py<PyAny>,
    hooks: Py<PyTuple>,
}
#[pymethods]
impl OleDetect {
    #[pyo3(signature = (*args, **kwargs))]
    fn __call__(&self, py: Python<'_>, args: &Bound<'_, PyTuple>, kwargs: Option<&Bound<'_, PyDict>>) -> PyResult<Py<PyAny>> {
        if args.len() == 1 && kwargs.map_or(true, |k| k.is_empty()) {
            let a = args.get_item(0)?;
            if let Ok(path) = a.extract::<String>() {
                match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| try_fast(py, self, &path))) {
                    Ok(Ok(Some(r))) => return Ok(r),
                    _ => {}
                }
            }
        }
        self.orig.call(py, args, kwargs)
    }
}
fn try_fast(py: Python<'_>, w: &OleDetect, path: &str) -> PyResult<Option<Py<PyAny>>> {
    let hooks = w.hooks.bind(py);
    let head = hooks.get_item(0)?.call1((path, 4096))?;
    let head = match head.cast::<PyBytes>() {
        Ok(h) => h,
        Err(_) => return Ok(None),
    };
    if !head.as_bytes().starts_with(&[0xd0, 0xcf, 0x11, 0xe0, 0xa1, 0xb1, 0x1a, 0xe1]) {
        return Ok(None);
    }
    let data = match std::fs::read(path) {
        Ok(d) => d,
        Err(_) => return Ok(None),
    };
    let ole = match Ole::parse(data) {
        Ok(o) => o,
        Err(_) => return Ok(None),
    };
    let mut paths: Vec<Vec<String>> = Vec::new();
    walk(&ole.tree, &mut Vec::new(), &mut paths, true, false);
    let ents: Vec<String> = paths.iter().map(|p| p.join("/")).collect();
    let has = |n: &str| ents.iter().any(|e| e == n);
    let kind = if has("FileHeader") {
        "hwp"
    } else if has("WordDocument") {
        "doc"
    } else if has("PowerPoint Document") {
        "ppt"
    } else if has("Workbook") || has("Book") {
        "xls"
    } else if ents.iter().any(|e| e.starts_with("__substg1.0_")) {
        "msg"
    } else {
        return Ok(None);
    };
    let shim = Py::new(py, RsOle { ole: RefCell::new(ole), path: path.to_string(), fallback: RefCell::new(None) })?;
    hooks.get_item(1)?.call1((path, shim))?;
    Ok(Some(pyo3::types::PyString::new(py, kind).into_any().unbind()))
}
#[pyfunction]
pub fn detect_install(py: Python<'_>, orig: &Bound<'_, PyAny>, hooks: &Bound<'_, PyTuple>) -> PyResult<Py<PyAny>> {
    Ok(Py::new(py, OleDetect { orig: orig.clone().unbind(), hooks: hooks.clone().unbind() })?.into_any())
}
#[allow(dead_code)]
fn _u(_: &Bound<'_, PyList>) {}

// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-FileCopyrightText: Copyright (c) 2004-2016 Yusuke Shinyama
// SPDX-FileCopyrightText: Copyright (c) 2015 Jeremy Singer-Vine
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0 AND MIT
// Contains parts derived from pdfplumber (MIT, (c) Jeremy Singer-Vine) and pdfminer.six (MIT, (c) Yusuke Shinyama). See THIRD_PARTY_NOTICES.
use pyo3::prelude::*;
use pyo3::types::{PyDict, PyList, PyString, PyType};

#[pyfunction]
pub fn pdf_parse_objects<'py>(py: Python<'py>, objs: &Bound<'py, PyAny>, nchar: &Bound<'py, PyAny>, fallback: &Bound<'py, PyAny>) -> PyResult<Option<Bound<'py, PyDict>>> {
    let objs = match objs.cast::<PyList>() {
        Ok(l) => l,
        Err(_) => return Ok(None),
    };
    let nchar = match nchar.cast::<PyType>() {
        Ok(t) => t,
        Err(_) => return Ok(None),
    };
    let out = PyDict::new(py);
    let anno = PyString::new(py, "anno");
    let key = PyString::new(py, "object_type");
    let mut add = |d: &Bound<'py, PyAny>| -> PyResult<bool> {
        let dd = match d.cast::<PyDict>() {
            Ok(x) => x,
            Err(_) => return Ok(false),
        };
        let kind = match dd.get_item(&key)? {
            Some(k) => k,
            None => return Ok(false),
        };
        if !kind.is_exact_instance_of::<PyString>() {
            return Ok(false);
        }
        if kind.eq(&anno)? {
            return Ok(true);
        }
        match out.get_item(&kind)? {
            Some(l) => {
                l.cast::<PyList>()?.append(dd)?;
            }
            None => {
                let l = PyList::empty(py);
                l.append(dd)?;
                out.set_item(&kind, l)?;
            }
        }
        Ok(true)
    };
    for it in objs.iter() {
        if it.get_type().is(nchar) {
            let a = it.getattr("attr")?;
            if !add(&a)? {
                return Ok(None);
            }
        } else {
            let r = fallback.call1((&it,))?;
            let l = match r.cast::<PyList>() {
                Ok(l) => l.clone(),
                Err(_) => return Ok(None),
            };
            for d in l.iter() {
                if !add(&d)? {
                    return Ok(None);
                }
            }
        }
    }
    Ok(Some(out))
}

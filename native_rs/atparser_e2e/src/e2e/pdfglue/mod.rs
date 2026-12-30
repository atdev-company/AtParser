// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
pub mod forms;
pub mod rows;

use crate::pdf2::xm::{Ch, Col};
use crate::val::V;
use pyo3::prelude::*;
use pyo3::types::{PyBool, PyDict, PyFloat, PyInt, PyList, PyString, PyTuple};

fn from_py(o: &Bound<'_, PyAny>) -> PyResult<V> {
    Ok(if o.is_none() {
        V::None
    } else if o.is_instance_of::<PyBool>() {
        V::Bool(o.extract()?)
    } else if o.is_instance_of::<PyInt>() {
        V::Int(o.extract()?)
    } else if o.is_instance_of::<PyFloat>() {
        V::Float(o.extract()?)
    } else if o.is_instance_of::<PyString>() {
        crate::val::s(&o.extract::<String>()?)
    } else if let Ok(d) = o.downcast::<PyDict>() {
        let mut m = vec![];
        for (k, v) in d.iter() {
            m.push((crate::pdf2::h::key(&k.extract::<String>()?), from_py(&v)?));
        }
        crate::val::dict(m)
    } else if let Ok(l) = o.downcast::<PyList>() {
        crate::val::list(l.iter().map(|x| from_py(&x)).collect::<PyResult<_>>()?)
    } else if let Ok(t) = o.downcast::<PyTuple>() {
        crate::val::tuple(t.iter().map(|x| from_py(&x)).collect::<PyResult<_>>()?)
    } else {
        return Err(pyo3::exceptions::PyTypeError::new_err("value type"));
    })
}

#[pyfunction]
fn e2e_pdfglue_rows<'py>(py: Python<'py>, page: &Bound<'py, PyAny>) -> PyResult<Option<Bound<'py, PyAny>>> {
    let d = from_py(page)?;
    if std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| rows::read_rows(&d))).is_err() {
        return Ok(None);
    }
    Ok(Some(crate::to_py(py, &d, &mut Default::default())?))
}

#[pyfunction]
#[allow(clippy::too_many_arguments)]
fn e2e_pdfglue_typeset<'py>(py: Python<'py>, page: &Bound<'py, PyAny>, chars: Vec<Bound<'py, PyDict>>, smallcaps: bool, markgap: bool, scriptface: bool, bullet: String, jamo: bool, list_pat: &str) -> PyResult<Option<(Bound<'py, PyAny>, bool)>> {
    let d = from_py(page)?;
    let mut cs = vec![];
    for c in &chars {
        let g = |k: &str| c.get_item(k).map(|v| v.expect("char key"));
        let m = g("matrix")?;
        cs.push(Ch {
            x0: g("x0")?.extract()?,
            x1: g("x1")?.extract()?,
            top: g("top")?.extract()?,
            bottom: g("bottom")?.extract()?,
            size: g("size")?.extract()?,
            text: g("text")?.extract::<String>()?.into(),
            font: g("fontname")?.extract::<String>()?.into(),
            upright: g("upright")?.is_truthy()?,
            matrix: if m.is_none() {
                None
            } else {
                let t: (f64, f64, f64, f64, f64, f64) = m.extract()?;
                Some([t.0, t.1, t.2, t.3, t.4, t.5])
            },
            render: None,
            col: Col::None,
            weight: None,
        });
    }
    crate::pdf2::geom::set_cfg(Default::default(), Default::default(), bullet, jamo, list_pat);
    let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| -> Result<bool, ()> {
        let plan = crate::pdf2::typeset::plan(&d, smallcaps, markgap, scriptface).map_err(|_| ())?;
        let asked = !plan.is_empty();
        plan.apply(&cs).map_err(|_| ())?;
        Ok(asked)
    }));
    match r {
        Ok(Ok(asked)) => Ok(Some((crate::to_py(py, &d, &mut Default::default())?, asked))),
        _ => Ok(None),
    }
}

pub fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(e2e_pdfglue_rows, m)?)?;
    m.add_function(wrap_pyfunction!(e2e_pdfglue_typeset, m)?)?;
    Ok(())
}

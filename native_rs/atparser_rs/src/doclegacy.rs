// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use pyo3::prelude::*;
use pyo3::types::{PyDict, PyTuple};

#[pyclass(name = "DocxLegacyRead", module = "atparser_rs")]
pub struct DocxLegacyRead {
    orig: Py<PyAny>,
    hooks: Py<PyTuple>,
}
#[pymethods]
impl DocxLegacyRead {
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
fn try_fast(py: Python<'_>, w: &DocxLegacyRead, a: &Bound<'_, PyAny>) -> PyResult<Option<Py<PyAny>>> {
    let hooks = w.hooks.bind(py);
    let hconv = hooks.get_item(0)?;
    let names = hooks.get_item(1)?;
    let legacy = hooks.get_item(2)?;
    let trace = hooks.get_item(3)?;
    if a.get_type().name()?.to_string() != "BytesIO" || !legacy.get_item(0)?.is_truthy()? || trace.getattr("ON")?.is_truthy()? {
        return Ok(None);
    }
    let data: Vec<u8> = a.call_method0("getvalue")?.extract()?;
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
    Ok(crate::read_docx_mem_impl(py, &data, fl)?.map(|o| o.unbind()))
}
#[pyfunction]
pub fn docx_legacy_install(py: Python<'_>, orig: &Bound<'_, PyAny>, hooks: &Bound<'_, PyTuple>) -> PyResult<Py<PyAny>> {
    Ok(Py::new(py, DocxLegacyRead { orig: orig.clone().unbind(), hooks: hooks.clone().unbind() })?.into_any())
}

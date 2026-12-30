// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use super::*;
use crate::tir::conv::Conv;
use pyo3::prelude::*;
use pyo3::types::{PyBytes, PyList};

fn e(b: Bail) -> PyErr {
    pyo3::exceptions::PyValueError::new_err(format!("BAIL {}", b.0))
}
#[pyfunction]
fn msg_text_body<'py>(py: Python<'py>, text: &str) -> PyResult<Bound<'py, PyAny>> {
    let mut ir = Ir::new();
    let v = body::text_blocks(&mut ir, text, false).map_err(e)?;
    let l = PyList::empty(py);
    for x in &v {
        l.append(ir.to_py(py, x)?)?;
    }
    Ok(l.into_any())
}
#[pyfunction]
fn msg_html_post<'py>(py: Python<'py>, blocks: &Bound<'py, PyAny>) -> PyResult<Bound<'py, PyAny>> {
    let mut ir = Ir::new();
    let mut ns = vec![];
    {
        let mut cv = Conv::new(&mut ir);
        for b in blocks.try_iter()? {
            match cv.val(&b?).map_err(e)? {
                Val::Node(n) => ns.push(n),
                _ => return Err(pyo3::exceptions::PyValueError::new_err("BAIL type")),
            }
        }
    }
    let v = body::html_post(&mut ir, ns).map_err(e)?;
    ir.flush(py)?;
    let l = PyList::empty(py);
    for x in &v {
        l.append(ir.to_py(py, x)?)?;
    }
    Ok(l.into_any())
}
#[pyfunction]
fn msg_rtf_html(rtf: &[u8]) -> PyResult<Option<String>> {
    rtf::to_html(rtf).map_err(e)
}
#[pyfunction]
fn msg_rtf_decompress<'py>(py: Python<'py>, data: &[u8]) -> Option<Bound<'py, PyBytes>> {
    rtf::decompress(data).map(|v| PyBytes::new(py, &v))
}
#[pyfunction]
fn msg_decode(data: &[u8], encfix: bool, enccp1252: bool) -> PyResult<String> {
    dec::decode(data, None, &dec::DecFlags { encfix, enccp1252, enccompare: false }).map_err(e)
}
#[pyfunction]
fn msg_norm_cid(s: &str) -> String {
    crate::e2e::mail::common::norm_cid(s).unwrap_or_default()
}
#[pyfunction]
fn msg_codec_probe(name: &str, b: &[u8]) -> PyResult<Option<String>> {
    match super::codec::get(name).map_err(e)? {
        super::codec::C::Mb(enc) => Ok(enc.decode_without_bom_handling_and_without_replacement(b).map(|c| c.into_owned())),
        _ => super::codec::strict(name, b).map_err(e),
    }
}
#[pyfunction]
fn msg_codec_lookup(label: &str) -> PyResult<Option<String>> {
    super::codec::lookup(label).map(|o| o.map(|x| x.to_string())).map_err(e)
}
#[pyfunction]
fn msg_cfb_open(path: &str) -> String {
    match std::fs::read(path).map_err(|_| Bail("io".into())).and_then(Cfb::open) {
        Ok(_) => "ok".into(),
        Err(b) => b.0,
    }
}
pub fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(msg_text_body, m)?)?;
    m.add_function(wrap_pyfunction!(msg_cfb_open, m)?)?;
    m.add_function(wrap_pyfunction!(msg_codec_probe, m)?)?;
    m.add_function(wrap_pyfunction!(msg_codec_lookup, m)?)?;
    m.add_function(wrap_pyfunction!(msg_html_post, m)?)?;
    m.add_function(wrap_pyfunction!(msg_rtf_html, m)?)?;
    m.add_function(wrap_pyfunction!(msg_rtf_decompress, m)?)?;
    m.add_function(wrap_pyfunction!(msg_decode, m)?)?;
    m.add_function(wrap_pyfunction!(msg_norm_cid, m)?)?;
    Ok(())
}

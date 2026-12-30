// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use pyo3::prelude::*;
use pyo3::types::PyBytes;

#[pyfunction]
fn mailtest_qp<'py>(py: Python<'py>, b: &[u8]) -> Bound<'py, PyBytes> {
    PyBytes::new(py, &super::cs::a2b_qp(b))
}
#[pyfunction]
fn mailtest_b64<'py>(py: Python<'py>, b: &[u8], strict: bool) -> Option<Bound<'py, PyBytes>> {
    super::cs::a2b_base64(b, strict).map(|v| PyBytes::new(py, &v))
}
#[pyfunction]
fn mailtest_decode_b<'py>(py: Python<'py>, b: &[u8]) -> Bound<'py, PyBytes> {
    PyBytes::new(py, &super::cs::decode_b(b))
}
#[pyfunction]
fn mailtest_dec(name: &str, b: &[u8], mode: &str) -> Option<String> {
    let c = super::cs::lookup(name)?;
    if mode == "strict" { super::cs::decode_strict(c, b) } else { super::cs::decode_replace(c, b).ok() }
}
#[pyfunction]
fn mailtest_lookup(name: &str) -> bool {
    super::cs::lookup(name).is_some()
}
#[pyfunction]
fn mailtest_hdr(kind: &str, b: &[u8]) -> (bool, String) {
    use super::hdrval::*;
    let r = std::panic::catch_unwind(|| -> crate::util::R<String> {
        match kind {
            "unstructured" => Ok(sanitize(&unstructured(&unfold(b))?)),
            "address" => address_list(&unfold(b)),
            "date" => {
                let u = unfold(b);
                if !u.is_ascii() {
                    crate::bail!("nonascii");
                }
                date_header(std::str::from_utf8(&u).unwrap())
            }
            "ct" => {
                let ct = parse_ct(&unfold(b), false).or_else(|_| parse_ct(&unfold(b), true))?;
                let mut s = ct.main.to_ascii_lowercase();
                for (k, v) in &ct.params {
                    s.push_str(&format!("|{}={}", k, unquote(v)));
                }
                Ok(s)
            }
            _ => crate::bail!("kind"),
        }
    });
    match r {
        Ok(Ok(s)) => (true, s),
        Ok(Err(e)) => (false, e.0),
        Err(_) => (false, "panic".to_string()),
    }
}
#[pyfunction]
fn mailtest_txt(t: &str) -> (bool, String) {
    let r = std::panic::catch_unwind(|| super::txtstruct::txt_to_md(t));
    match r {
        Ok(Ok(Some(s))) => (true, s),
        Ok(Ok(None)) => (false, "markdown".into()),
        Ok(Err(e)) => (false, e.0),
        Err(_) => (false, "panic".into()),
    }
}
pub fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(mailtest_qp, m)?)?;
    m.add_function(wrap_pyfunction!(mailtest_b64, m)?)?;
    m.add_function(wrap_pyfunction!(mailtest_decode_b, m)?)?;
    m.add_function(wrap_pyfunction!(mailtest_dec, m)?)?;
    m.add_function(wrap_pyfunction!(mailtest_lookup, m)?)?;
    m.add_function(wrap_pyfunction!(mailtest_hdr, m)?)?;
    m.add_function(wrap_pyfunction!(mailtest_txt, m)?)?;
    Ok(())
}

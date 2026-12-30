// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use super::dom::*;
use pyo3::prelude::*;

fn js(s: &str, out: &mut String) {
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '\u{8}' => out.push_str("\\b"),
            '\u{c}' => out.push_str("\\f"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
}
pub fn dump(d: &Dom, i: Id, depth: usize, out: &mut String) {
    for _ in 0..depth {
        out.push(' ');
    }
    if !d.is_el(i) {
        out.push_str("#c ");
        js(d.text(i), out);
    } else {
        out.push_str("<");
        out.push_str(d.tag_str(i));
        out.push_str("> [");
        for (k, v) in &d.n[i as usize].attrs {
            js(k, out);
            out.push(':');
            js(v, out);
            out.push(',');
        }
        out.push_str("] text=");
        js(d.text(i), out);
    }
    out.push('\n');
    if d.is_el(i) {
        for c in d.kids(i) {
            dump(d, c, depth + 1, out);
        }
    }
    if !d.tail(i).is_empty() {
        for _ in 0..depth {
            out.push(' ');
        }
        out.push_str(" tail=");
        js(d.tail(i), out);
        out.push('\n');
    }
}
#[pyfunction]
fn web_tree_dump(s: &str) -> String {
    match super::parse::parse_document(s) {
        Ok(p) => {
            let mut o = String::new();
            dump(&p.dom, p.root, 0, &mut o);
            o
        }
        Err(e) => format!("BAIL {}", e.0),
    }
}
pub fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(web_times, m)?)?;
    m.add_function(wrap_pyfunction!(web_tree_dump, m)?)?;
    m.add_function(wrap_pyfunction!(web_read_py, m)?)?;
    m.add_function(wrap_pyfunction!(web_read_extra_py, m)?)?;
    m.add_function(wrap_pyfunction!(web_decode, m)?)?;
    m.add_function(wrap_pyfunction!(web_urljoin, m)?)?;
    m.add_function(wrap_pyfunction!(web_html_text, m)?)?;
    Ok(())
}

#[pyfunction]
#[pyo3(signature = (path, fmt="html"))]
fn web_read_py(py: Python<'_>, path: &str, fmt: &str) -> PyResult<Py<PyAny>> {
    use crate::e2e::pipeline::nat_pub;
    use crate::e2e::read::*;
    use crate::tir::hc::Hc;
    let nat = nat_pub().map_err(|e| pyo3::exceptions::PyValueError::new_err(e.0))?;
    let mut hc = Hc::native(nat, Some(fmt.to_string()));
    let uc = UserCfg::default();
    let mut cx = ReadCtx { path, fmt, bytes: None, cfg_user: &uc, hc: &mut hc, want_blocks: true, prev_fmt: None };
    let reader = crate::e2e::readers::reader(fmt).ok_or_else(|| pyo3::exceptions::PyValueError::new_err("no reader"))?;
    let res = reader(&mut cx);
    crate::e2e::detect::clear_cache();
    match res {
        Ok(mut ro) => {
            let b = ro.ir.to_py(py, &crate::tir::ir::Val::List(ro.blocks))?;
            let d = pyo3::types::PyDict::new(py);
            for (k, v) in ro.meta.iter() {
                d.set_item(k, ro.ir.to_py(py, v)?)?;
            }
            Ok((b, d).into_pyobject(py)?.into_any().unbind())
        }
        Err(e) => Err(pyo3::exceptions::PyValueError::new_err(e.0)),
    }
}

#[pyfunction]
fn web_read_extra_py(py: Python<'_>, path: &str, fmt: &str) -> PyResult<Py<PyAny>> {
    use crate::e2e::pipeline::nat_pub;
    use crate::e2e::read::*;
    use crate::tir::hc::Hc;
    let nat = nat_pub().map_err(|e| pyo3::exceptions::PyValueError::new_err(e.0))?;
    let mut hc = Hc::native(nat, Some(fmt.to_string()));
    let uc = UserCfg::default();
    let mut cx = ReadCtx { path, fmt, bytes: None, cfg_user: &uc, hc: &mut hc, want_blocks: true, prev_fmt: None };
    let reader = crate::e2e::readers::reader(fmt).ok_or_else(|| pyo3::exceptions::PyValueError::new_err("no reader"))?;
    let res = reader(&mut cx);
    crate::e2e::detect::clear_cache();
    match res {
        Ok(mut ro) => {
            let cfg = pyo3::types::PyDict::new(py);
            for (k, v) in ro.cfg.iter() {
                cfg.set_item(k, ro.ir.to_py(py, v)?)?;
            }
            let toc = match &ro.toc {
                Some(v) => ro.ir.to_py(py, v)?.unbind(),
                None => py.None(),
            };
            let w = ro.warnings.clone();
            Ok((cfg, toc, w, ro.n_pages).into_pyobject(py)?.into_any().unbind())
        }
        Err(e) => Err(pyo3::exceptions::PyValueError::new_err(e.0)),
    }
}

#[pyfunction]
fn web_html_text(py: Python<'_>, text: &str, select_main: bool, flat: bool, widen: bool, fmt: &str) -> PyResult<Py<PyAny>> {
    use crate::e2e::pipeline::nat_pub;
    use crate::tir::hc::Hc;
    let nat = nat_pub().map_err(|e| pyo3::exceptions::PyValueError::new_err(e.0))?;
    let mut hc = Hc::native(nat, Some(fmt.to_string()));
    match super::read::read_html_text_arena(text, select_main, flat, widen, &mut hc) {
        Ok((mut ir, bl)) => {
            let l = ir.new_list(bl.iter().map(|&n| crate::tir::ir::Val::Node(n)).collect());
            Ok(ir.to_py(py, &crate::tir::ir::Val::List(l))?.unbind())
        }
        Err(e) => Err(pyo3::exceptions::PyValueError::new_err(e.0)),
    }
}

#[pyfunction]
fn web_decode(data: &[u8], cp1252: bool) -> PyResult<String> {
    super::read::decode(data, cp1252).map_err(|e| pyo3::exceptions::PyValueError::new_err(e.0))
}

#[pyfunction]
fn web_urljoin(b: &str, u: &str) -> Option<String> {
    super::urljoin::urljoin(b, u)
}

#[pyfunction]
fn web_times(reset: bool) -> Vec<f64> {
    super::read::WT.with(|t| {
        let v = t.borrow().to_vec();
        if reset {
            *t.borrow_mut() = [0.0; 24];
        }
        v
    })
}

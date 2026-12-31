// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use crate::tir::hc::Hc;
use crate::tir::ir::{Ir, LId, Val};
use crate::util::{Bail, R};
use crate::val::V;
use pyo3::prelude::*;
use std::collections::HashMap;

pub const FMTS: [&str; 14] = ["docx", "doc", "odt", "rtf", "hwp", "hwpx", "pdf", "html", "htm", "xhtml", "epub", "md", "eml", "msg"];

pub fn mode(hc: &mut Hc, user: Option<&V>) -> R<Option<&'static str>> {
    Ok(match user {
        Some(v) => {
            if !v.truthy() {
                None
            } else {
                match v {
                    V::Str(s) if &**s == "off" => None,
                    V::Str(s) if &**s == "title" => Some("title"),
                    _ => Some("cover"),
                }
            }
        }
        None => {
            if hc.on("context_marks")? {
                Some("cover")
            } else {
                None
            }
        }
    })
}

pub struct Marked {
    pub pages: Vec<(i64, String)>,
    pub md_override: Option<String>,
}

pub fn apply(hc: &mut Hc, path: &str, fmt: &str, blocks: &V, meta: &V, mode: &str, pages: &[(i64, String)], md_override: Option<&str>) -> R<Option<Marked>> {
    if fmt != "pdf" {
        let mut source = None;
        if fmt == "md" {
            let cached = crate::e2e::detect::cached(path);
            let data = match &cached {
                Some(b) => std::borrow::Cow::Borrowed(&b[..]),
                None => std::borrow::Cow::Owned(std::fs::read(path).map_err(|e| Bail(format!("docmark: {}", e)))?),
            };
            let head = std::str::from_utf8(&data).ok().map(|t| t.trim_start_matches(|c: char| c == '\u{feff}' || crate::util::is_space(c)));
            if head.is_none_or(|t| t.starts_with("---") || t.starts_with("+++")) {
                source = Some(py_decode(&data, None)?);
            }
        }
        let parts = super::docmark::of(fmt, blocks, meta, mode, source.as_deref(), &mut || hc.on("bookname"))?;
        if parts.is_empty() {
            return Ok(None);
        }
        let md_override = match md_override {
            Some(m) => Some(super::docmark::put(&[(1, m.to_string())], &parts)?.map(|mut x| x.remove(0).1).unwrap_or_else(|| m.to_string())),
            None => None,
        };
        let pages = super::docmark::put(pages, &parts)?.unwrap_or_else(|| pages.to_vec());
        return Ok(Some(Marked { pages, md_override }));
    }
    Python::attach(|py| -> PyResult<Option<Marked>> {
        let f = py.import("atparser.rse2e")?.getattr("mark_pages")?;
        let mut memo = HashMap::new();
        let b = crate::to_py(py, blocks, &mut memo)?;
        let m = crate::to_py(py, meta, &mut memo)?;
        let pg: Vec<(i64, &str)> = pages.iter().map(|(p, s)| (*p, s.as_str())).collect();
        let r = f.call1((path, fmt, b, m, mode, pg, md_override))?;
        if r.is_none() {
            return Ok(None);
        }
        let (pages, md_override): (Vec<(i64, String)>, Option<String>) = r.extract()?;
        Ok(Some(Marked { pages, md_override }))
    })
    .map_err(|e| Bail(format!("context mark: {}", e).chars().take(60).collect()))
}

pub fn mark_csv(path: &str, blocks: &V, mode: &str, in_long: bool) -> R<Vec<(usize, String, String)>> {
    Python::attach(|py| -> PyResult<Vec<(usize, String, String)>> {
        let f = py.import("atparser.rse2e")?.getattr("mark_csv")?;
        let mut memo = HashMap::new();
        let b = crate::to_py(py, blocks, &mut memo)?;
        f.call1((path, b, mode, in_long))?.extract()
    })
    .map_err(|e| Bail(format!("context mark: {}", e).chars().take(60).collect()))
}

pub fn textenc_case(data: &[u8]) -> bool {
    matches!(data.last(), Some(0 | 0x1a)) || data.contains(&0) || memchr::memmem::find(data, b"\x1b$").is_some() || std::str::from_utf8(data).is_err()
}

pub fn py_decode(data: &[u8], hint: Option<&str>) -> R<String> {
    Python::attach(|py| -> PyResult<String> { py.import("atparser.formats.html")?.getattr("decode")?.call1((pyo3::types::PyBytes::new(py, data), hint))?.extract() })
        .map_err(|e| Bail(format!("decode: {}", e).chars().take(60).collect()))
}
pub fn py_head(raw: &[u8], trunc: bool) -> R<Option<String>> {
    let body = raw.strip_prefix(&[0xef, 0xbb, 0xbf][..]).unwrap_or(raw);
    if raw.starts_with(&[0xff, 0xfe]) || raw.starts_with(&[0xfe, 0xff]) {
        return Ok(None);
    }
    if !trunc && std::str::from_utf8(body).is_ok_and(|s| !s.chars().any(|c| matches!(c as u32, 0..=8 | 0x0e..=0x1f | 0x7f..=0x84 | 0x86..=0x9f))) {
        return Ok(None);
    }
    Python::attach(|py| -> PyResult<Option<String>> { py.import("atparser.textenc")?.getattr("head")?.call1((pyo3::types::PyBytes::new(py, body), trunc))?.extract() })
        .map_err(|e| Bail(format!("textenc: {}", e).chars().take(60).collect()))
}
pub fn py_text_decode(data: &[u8]) -> R<(String, String, bool)> {
    Python::attach(|py| -> PyResult<(String, String, bool)> { py.import("atparser.docmeta")?.getattr("_text_decode")?.call1((pyo3::types::PyBytes::new(py, data),))?.extract() })
        .map_err(|e| Bail(format!("decode: {}", e).chars().take(60).collect()))
}

fn title_property(path: &str, fmt: &str) -> R<String> {
    if let Ok(t) = super::docmeta_e2e::title(path, fmt) {
        return Ok(t.unwrap_or_default());
    }
    Python::attach(|py| -> PyResult<String> {
        let t = py.import("atparser.convert")?.getattr("_title_property")?.call1((path, fmt))?;
        if t.is_truthy()? {
            t.str()?.extract()
        } else {
            Ok(String::new())
        }
    })
    .map_err(|e| Bail(format!("sheet mark: {}", e).chars().take(60).collect()))
}

fn sheet_opts(hc: &mut Hc, mode: &str) -> R<crate::xlsx::mark::Opts> {
    Ok(crate::xlsx::mark::Opts {
        title_only: mode == "title",
        in_long: hc.on("sheetmarklong")?,
        issuer: hc.on("sheetissuer")?,
        single: hc.on("sheetsingle")?,
        line: hc.on("sheetorgline")?,
    })
}

pub fn sheet(hc: &mut Hc, path: &str, fmt: &str, blocks: &V, mode: &str) -> R<Vec<(usize, &'static str, V)>> {
    let opts = sheet_opts(hc, mode)?;
    let native = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| sheet_native(blocks, &opts, &mut || title_property(path, fmt))));
    match native {
        Ok(Ok(m)) => Ok(m),
        _ => sheet_python(path, fmt, blocks, mode),
    }
}

/// `sheet` on the tree itself: the whole-document copy is made only when the direct reading does not succeed.
pub fn sheet_tree(hc: &mut Hc, path: &str, fmt: &str, ir: &Ir, blocks: LId, mode: &str) -> R<Vec<(usize, &'static str, V)>> {
    let opts = sheet_opts(hc, mode)?;
    let direct = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let mut tv = super::tail::ToV::new(ir);
        let typed = crate::xlsx::mkutil::blocks_ir(ir, blocks, |x| tv.val(x, 0))?;
        mark_typed(&typed, &opts, &mut || title_property(path, fmt))
    }));
    match direct {
        Ok(Ok(m)) => Ok(m),
        _ => {
            let bv = super::tail::ToV::new(ir).val(&Val::List(blocks), 0)?;
            sheet(hc, path, fmt, &bv, mode)
        }
    }
}

pub fn sheet_native(blocks: &V, opts: &crate::xlsx::mark::Opts, prop: &mut crate::xlsx::mark::Prop) -> R<Vec<(usize, &'static str, V)>> {
    mark_typed(&crate::xlsx::mkutil::blocks(blocks)?, opts, prop)
}

fn mark_typed(typed: &[crate::xlsx::mkutil::Blk], opts: &crate::xlsx::mark::Opts, prop: &mut crate::xlsx::mark::Prop) -> R<Vec<(usize, &'static str, V)>> {
    let mut memo: Option<String> = None;
    let mut cached = || -> R<String> {
        if memo.is_none() {
            memo = Some(prop()?);
        }
        Ok(memo.clone().unwrap_or_default())
    };
    Ok(crate::xlsx::mark::mark(typed, &mut cached, opts)?.out)
}

fn sheet_python(path: &str, fmt: &str, blocks: &V, mode: &str) -> R<Vec<(usize, &'static str, V)>> {
    Python::attach(|py| -> PyResult<_> {
        let f = py.import("atparser.rse2e")?.getattr("sheet_marks")?;
        let mut memo = HashMap::new();
        let b = crate::to_py(py, blocks, &mut memo)?;
        let mut out: Vec<(usize, &'static str, V)> = Vec::new();
        for x in f.call1((path, fmt, b, mode))?.try_iter()? {
            let (i, k, v): (usize, String, Bound<PyAny>) = x?.extract()?;
            let key: &'static str = match k.as_str() {
                "ctx_mark" => "ctx_mark",
                "ctx_cap" => "ctx_cap",
                "ctx_before" => "ctx_before",
                _ => "ctx_glue",
            };
            let v = match v.extract::<bool>() {
                Ok(b) => V::Bool(b),
                Err(_) => V::Str(v.extract::<String>()?.into()),
            };
            out.push((i, key, v));
        }
        Ok(out)
    })
    .map_err(|e| Bail(format!("sheet mark: {}", e).chars().take(60).collect()))
}

#[pyfunction]
#[pyo3(signature = (blocks, prop, kind, in_long, issuer, single, line))]
#[allow(clippy::too_many_arguments)]
pub fn e2e_sheet_marks<'py>(py: Python<'py>, blocks: &Bound<'py, PyAny>, prop: &Bound<'py, PyAny>, kind: &str, in_long: bool, issuer: bool, single: bool, line: bool) -> PyResult<Vec<(usize, &'static str, Py<PyAny>)>> {
    let err = |e: String| pyo3::exceptions::PyValueError::new_err(e);
    let v = crate::emit::from_py_pub(blocks).map_err(|e| err(e.0))?;
    let opts = crate::xlsx::mark::Opts { title_only: kind == "title", in_long, issuer, single, line };
    let mut call = || -> R<String> {
        let t = prop.call0().and_then(|t| if t.is_truthy()? { t.str()?.extract() } else { Ok(String::new()) });
        t.map_err(|e: PyErr| Bail(e.to_string()))
    };
    let got = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| sheet_native(&v, &opts, &mut call))).map_err(|p| err(format!("panic: {}", p.downcast_ref::<String>().map(|x| x.as_str()).or_else(|| p.downcast_ref::<&str>().copied()).unwrap_or(""))))?.map_err(|e| err(e.0))?;
    let mut memo = HashMap::new();
    got.into_iter().map(|(i, k, v)| Ok((i, k, crate::to_py(py, &v, &mut memo)?.unbind()))).collect()
}

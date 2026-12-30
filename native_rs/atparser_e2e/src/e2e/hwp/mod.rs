// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
// “본 제품은 한글과컴퓨터의 ᄒᆞᆫ글 문서 파일(.hwp) 공개 문서를 참고하여 개발하였습니다.”
pub mod aes;
pub mod blocks;
pub mod cellgap;
pub mod look;
pub mod cfb;
pub mod common;
pub mod eqn;
pub mod hwp5;
pub mod hwpx;
pub mod pre;

use crate::bail;
use crate::e2e::read::*;
use crate::tir::api::Cx;
use crate::tir::hc::{Hc, HcNat};
use crate::tir::ir::*;
use crate::tir::sym::sym;
use crate::util::R;
use pyo3::prelude::*;
use std::rc::Rc;

fn mv(x: &Option<String>) -> Val {
    match x {
        Some(s) => vstr(s),
        None => Val::None,
    }
}

pub fn read(ctx: &mut ReadCtx) -> R<ReadOut> {
    let fmt = ctx.fmt;
    if fmt != "hwp" && fmt != "hwpx" {
        bail!("e2e_hwp: format");
    }
    let mut ir = Ir::new();
    let hc = &mut *ctx.hc;
    let hf = blocks::Hf::from(&mut |n: &str| hc.on(n).unwrap_or(false));
    let (blist, meta, n_pages, page_wh, comments, warnings) = if fmt == "hwp" {
        let o = hwp5::read(&mut ir, ctx.path, ctx.bytes.clone(), &hf)?;
        (o.blocks, [None, None, None, None], o.n_pages, o.page_wh, o.comments, o.warnings)
    } else {
        let o = hwpx::read(&mut ir, ctx.path, ctx.bytes.clone(), &hf)?;
        (o.blocks, o.meta, o.n_pages, o.page_wh, o.comments, o.warnings)
    };
    let blocks = ir.node_list(&blist);
    let mut ro = ReadOut::new(ir, blocks);
    ro.meta = vec![
        ("title".to_string(), mv(&meta[0])),
        ("author".to_string(), mv(&meta[1])),
        ("creation date".to_string(), mv(&meta[2])),
        ("modification date".to_string(), mv(&meta[3])),
    ];
    ro.n_pages = Some(n_pages);
    ro.page_wh = page_wh;
    ro.comments = comments.into_iter().map(Val::Node).collect();
    ro.warnings = warnings;
    Ok(ro)
}

pub struct PreOut {
    pub cx: Cx,
    pub blocks: LId,
    pub cfg: NId,
    pub fmt: &'static str,
    pub meta: [Option<String>; 4],
    pub n_pages: i64,
    pub page_wh: Option<(f64, f64)>,
    pub comments: Vec<NId>,
    pub warnings: Vec<String>,
}

pub fn pre(path: &str, fmt: &str, nat: Rc<HcNat>, no_headtree: bool, gate: &mut dyn FnMut() -> R<()>) -> R<PreOut> {
    let fmt_s: &'static str = match fmt {
        "hwp" => "hwp",
        "hwpx" => "hwpx",
        _ => bail!("e2e_hwp: format"),
    };
    let mut cx = Cx { ir: Ir::new(), hc: Hc::native(nat, Some(fmt.to_string())) };
    let hf = {
        let hc = &mut cx.hc;
        blocks::Hf::from(&mut |n: &str| hc.on(n).unwrap_or(false))
    };
    let (blist, meta, n_pages, page_wh, comments, warnings) = if fmt == "hwp" {
        let o = hwp5::read(&mut cx.ir, path, None, &hf)?;
        (o.blocks, [None, None, None, None], o.n_pages, o.page_wh, o.comments, o.warnings)
    } else {
        let o = hwpx::read(&mut cx.ir, path, None, &hf)?;
        (o.blocks, o.meta, o.n_pages, o.page_wh, o.comments, o.warnings)
    };
    let blocks = cx.ir.node_list(&blist);
    if cx.hc.on("fmtretry")? && !pre::has_text(&cx.ir, &Val::List(blocks)) {
        bail!("e2e_hwp: empty read (fmtretry)");
    }
    if hf.pseudofn {
        pre::resolve_pseudofn(&mut cx, blocks)?;
    }
    let blocks = pre::expand_captions(&mut cx.ir, blocks)?;
    pre::propagate_page(&mut cx.ir, blocks, 1)?;
    let mut items = vec![(sym("slides"), Val::Bool(false)), (sym("_fmt"), vstr(fmt))];
    if no_headtree {
        items.push((sym("no_heading_cleanup"), Val::Bool(true)));
    }
    let cfg = cx.ir.new_node(items);
    if !no_headtree {
        gate()?;
    }
    Ok(PreOut { cx, blocks, cfg, fmt: fmt_s, meta, n_pages, page_wh, comments, warnings })
}

#[pyfunction]
#[pyo3(signature = (path, fmt, no_headtree=false))]
pub fn e2e_hwp_pre(py: Python<'_>, path: &str, fmt: &str, no_headtree: bool) -> PyResult<Py<PyAny>> {
    let nat = crate::e2e::pipeline::nat_pub().map_err(|e| pyo3::exceptions::PyRuntimeError::new_err(e.0))?;
    let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| pre(path, fmt, nat, no_headtree, &mut || Ok(()))));
    let mut po = match r {
        Ok(Ok(p)) => p,
        Ok(Err(e)) => return Ok(pyo3::types::PyString::new(py, &e.0).into_any().unbind()),
        Err(_) => return Ok(pyo3::types::PyString::new(py, "panic").into_any().unbind()),
    };
    let b = po.cx.ir.to_py(py, &Val::List(po.blocks))?;
    let c = po.cx.ir.to_py(py, &Val::Node(po.cfg))?;
    let mut cm = vec![];
    for n in po.comments.clone() {
        cm.push(po.cx.ir.to_py(py, &Val::Node(n))?);
    }
    let meta: Vec<Option<String>> = po.meta.to_vec();
    Ok((b, c, meta, po.n_pages, po.page_wh, cm, po.warnings).into_pyobject(py)?.into_any().unbind())
}

#[pyfunction]
pub fn e2e_prewarm() {
    crate::tir::rx::prewarm();
    crate::tir::fam_f4::prewarm();
    pre::prewarm();
    common::prewarm();
}
#[pyfunction]
pub fn e2e_hwp_prof() -> Vec<(String, f64)> {
    common::PROF.with(|p| std::mem::take(&mut *p.borrow_mut())).into_iter().map(|e| (e.0.to_string(), e.1)).collect()
}
#[pyfunction]
pub fn e2e_hwp_time(path: &str, fmt: &str, n: usize) -> PyResult<Option<(f64, f64)>> {
    let nat = crate::e2e::pipeline::nat_pub().map_err(|e| pyo3::exceptions::PyRuntimeError::new_err(e.0))?;
    let uc = UserCfg::default();
    let (mut a, mut b) = (f64::MAX, f64::MAX);
    for _ in 0..n {
        let t0 = common::cpu_now();
        let mut hc = Hc::native(nat.clone(), Some(fmt.to_string()));
        let mut ctx = ReadCtx { path, fmt, bytes: None, cfg_user: &uc, hc: &mut hc, want_blocks: true, prev_fmt: None };
        if read(&mut ctx).is_err() {
            return Ok(None);
        }
        a = a.min(common::cpu_now() - t0);
    }
    for _ in 0..n {
        let t0 = common::cpu_now();
        if pre(path, fmt, nat.clone(), false, &mut || Ok(())).is_err() {
            return Ok(None);
        }
        b = b.min(common::cpu_now() - t0);
    }
    Ok(Some((a, b)))
}

pub fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(e2e_prewarm, m)?)?;
    m.add_function(wrap_pyfunction!(e2e_hwp_time, m)?)?;
    m.add_function(wrap_pyfunction!(e2e_hwp_prof, m)?)?;
    m.add_function(wrap_pyfunction!(e2e_hwp_pre, m)?)?;
    Ok(())
}

// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use super::vconv::VConv;
use super::*;
use crate::e2e::read::*;
use crate::tir::ir::Ir;

pub fn read(ctx: &mut ReadCtx) -> R<ReadOut> {
    let mut fl = [false; 26];
    for i in (0..N_READER_FLAGS).chain(24..26) {
        fl[i] = ctx.hc.on(PreFlags::NAMES[i])?;
    }
    let pf = PreFlags::from_bools(&fl);
    let mut reader = pf.reader;
    reader.hfpage = ctx.hc.on("hfpage")?;
    reader.hiderow = ctx.hc.on("hiderow")?;
    reader.fldbutton = ctx.hc.on("fldbutton")?;
    let data = crate::e2e::detect::file_bytes(ctx.path)?;
    let z = crate::e2e::detect::zip(ctx.path)?;
    if !is_docx(&data, &z) {
        return bail_s("not a plain docx");
    }
    let mut hf = super::chart::HookFlags::default();
    hf.chartfmt = ctx.hc.on("chartfmt")?;
    hf.chartraw = ctx.hc.on("chartraw")?;
    hf.chartcat = ctx.hc.on("chartcat")?;
    hf.robust97 = ctx.hc.on("robust97")?;
    hf.fmtsect = ctx.hc.on("fmtsect")?;
    hf.fmtzero = ctx.hc.on("fmtzero")?;
    hf.fmtesc = ctx.hc.on("fmtesc")?;
    crate::e2e::doc::fx::docx_fx::CHART_HOOKS.with(|h| *h.borrow_mut() = Some(Rc::new(super::chart::RsHooks::new(hf))));
    let res = docx::read_docx_z(&z, reader);
    crate::e2e::doc::fx::docx_fx::CHART_HOOKS.with(|h| *h.borrow_mut() = None);
    let res = res?;
    crate::e2e::docmeta_e2e::set_styles_lang(Some((ctx.path.to_string(), res.styles_lang.clone())));
    let mut ir = Ir::new();
    let (blocks, comments) = {
        let mut cv = VConv::new(&mut ir);
        let mut bs = Vec::with_capacity(res.blocks.len());
        for b in res.blocks.iter() {
            bs.push(cv.val(b)?);
        }
        let blocks = cv.ir.new_list(bs);
        let mut cs = Vec::with_capacity(res.comments.len());
        for c in res.comments.iter() {
            cs.push(cv.val(c)?);
        }
        (blocks, cs)
    };
    let mut out = ReadOut::new(ir, blocks);
    if let crate::val::V::Dict(d) = &res.meta {
        for (k, v) in d.borrow().iter() {
            out.meta.push((k.to_string(), match v {
                crate::val::V::None => Val::None,
                crate::val::V::Str(s) => Val::Str(s.clone()),
                _ => return bail_s("meta value"),
            }));
        }
    } else {
        return bail_s("meta");
    }
    out.no_retry_alt = no_retry_alt(ctx.path);
    out.n_pages = Some(res.n_pages);
    out.page_wh = res.page_wh;
    out.comments = comments;
    Ok(out)
}

fn no_retry_alt(path: &str) -> bool {
    let base = path.rsplit('/').next().unwrap_or(path);
    let stripped = base.trim_start_matches('.');
    let ext = match stripped.rfind('.') {
        Some(i) => stripped[i..].trim_start_matches('.').to_lowercase(),
        None => String::new(),
    };
    let ext = match ext.as_str() {
        "xlsm" => "xlsx".to_string(),
        _ => ext,
    };
    !matches!(ext.as_str(), "pptx" | "xlsx" | "odt" | "ods" | "odp" | "ott" | "ots" | "otp" | "epub" | "hwpx")
}

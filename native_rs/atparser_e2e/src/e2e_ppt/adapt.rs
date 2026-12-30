// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use super::entry::*;
use super::rd::Hc as HcT;
use crate::e2e::read::*;
use crate::tir::hc::Hc;
use crate::tir::ir::*;
use crate::tir::sym::sym;
use crate::util::R;

struct Flags<'a>(&'a Hc);
impl HcT for Flags<'_> {
    fn on(&self, name: &str) -> bool {
        self.0.native_flag(name)
    }
}
fn to_readout(o: PptOut) -> ReadOut {
    let mut ro = ReadOut::new(o.ir, o.blocks);
    ro.meta = o.meta.into_iter().map(|(k, v)| (k, match v { Some(s) => vstr(&s), None => Val::None })).collect();
    ro.n_pages = Some(o.n_pages);
    ro.page_wh = Some(o.page_wh);
    ro.warnings = o.warnings;
    ro.notes = Some(Val::List(o.notes));
    ro.cfg = vec![("implicit_headings".to_string(), Val::Bool(false)), ("slides".to_string(), Val::Bool(o.cfg_slides))];
    ro.chrome = o.chrome;
    let _ = sym;
    ro
}
pub fn read_pptx(ctx: &mut ReadCtx) -> R<ReadOut> {
    let hc = Flags(ctx.hc);
    let z = crate::e2e::detect::cached_zip(ctx.path);
    Ok(to_readout(read_pptx_z(ctx.path, z, &hc)?))
}
pub fn read_odp(ctx: &mut ReadCtx) -> R<ReadOut> {
    let hc = Flags(ctx.hc);
    let o = super::odf::read_odp(ctx.path, &hc)?;
    let mut ro = ReadOut::new(o.ir, o.blocks);
    ro.meta = o.meta.into_iter().map(|(k, v)| (k, match v { Some(s) => vstr(&s), None => Val::None })).collect();
    ro.n_pages = Some(o.n_pages);
    ro.page_wh = None;
    ro.warnings = o.warnings;
    let mut cm = vec![];
    for (t, pg) in &o.comments {
        let n = ro.ir.new_node(vec![(sym("text"), vstr(t)), (sym("page"), Val::Int(*pg))]);
        cm.push(Val::Node(n));
    }
    ro.comments = cm;
    ro.cfg = vec![("implicit_headings".to_string(), Val::Bool(false))];
    ro.chrome = o.chrome;
    Ok(ro)
}
pub fn read_ppt(ctx: &mut ReadCtx) -> R<ReadOut> {
    let hc = Flags(ctx.hc);
    let bytes = ctx.bytes.take();
    Ok(to_readout(read_ppt_b(ctx.path, bytes, &hc, ctx.want_blocks)?))
}
impl HcT for HcMap {
    fn on(&self, name: &str) -> bool {
        self.0.get(name).copied().unwrap_or(false)
    }
}

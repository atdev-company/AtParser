// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use super::api::*;
use super::fam_f5a as a;
use super::fam_f5b as b;
use super::fam_f5b_b as bb;
use super::ir::*;
use crate::util::R;

pub const NAMES: &[&str] = &[
    "rule_toc", "rule_hfake", "rule_anchor", "rule_fieldtitle", "rule_masthead", "rule_titlelead", "rule_titlemerge", "rule_leadtitle", "rule_titleshift", "rule_front",
    "rule_onetitle", "rule_tocleaf", "rule_scriptmirror", "rule_nnfam", "rule_dotfam", "rule_sib", "rule_bigsec", "rule_famfill", "rule_famgap", "rule_solohead", "rule_hfix",
    "rule_sizestack", "rule_lblsib", "rule_tiergap", "rule_bandsib", "rule_optnest", "rule_capstier", "rule_encl", "rule_sibx", "rule_numpeer",
];
fn c(cfg: NId) -> a::Cfg {
    a::Cfg(Some(cfg))
}
pub fn rule_toc(cx: &mut Cx, paras: &[NId], cfg: NId) -> R<()> {
    a::rule_toc(cx, paras, c(cfg))
}
pub fn rule_hfake(cx: &mut Cx, paras: &[NId], heads: &[NId], cfg: NId) -> R<()> {
    a::rule_hfake(cx, paras, heads, c(cfg))
}
pub fn rule_anchor(cx: &mut Cx, heads: &[NId], cfg: NId) -> R<()> {
    a::rule_anchor(cx, heads, c(cfg))
}
pub fn rule_fieldtitle(cx: &mut Cx, paras: &[NId], cfg: NId, _blocks: LId) -> R<()> {
    a::rule_fieldtitle(cx, paras, c(cfg))
}
pub fn rule_masthead(cx: &mut Cx, paras: &[NId], heads: &[NId], cfg: NId) -> R<()> {
    a::rule_masthead(cx, paras, heads, c(cfg))
}
pub fn rule_titlelead(cx: &mut Cx, heads: &[NId], cfg: NId) -> R<()> {
    a::rule_titlelead(cx, heads, c(cfg))
}
pub fn rule_titlemerge(cx: &mut Cx, heads: &[NId], paras: &[NId], cfg: NId) -> R<()> {
    a::rule_titlemerge(cx, heads, paras, c(cfg))
}
pub fn rule_leadtitle(cx: &mut Cx, heads: &[NId], paras: &[NId], cfg: NId) -> R<()> {
    a::rule_leadtitle(cx, heads, paras, c(cfg))
}
pub fn rule_titleshift(cx: &mut Cx, heads: &[NId], cfg: NId, paras: &[NId]) -> R<()> {
    a::rule_titleshift(cx, heads, c(cfg), Some(paras))
}
pub fn rule_front(cx: &mut Cx, heads: &[NId], cfg: NId) -> R<()> {
    a::rule_front(cx, heads, c(cfg))
}
pub fn rule_onetitle(cx: &mut Cx, heads: &[NId], cfg: NId) -> R<()> {
    a::rule_onetitle(cx, heads, c(cfg))
}
pub fn rule_tocleaf(cx: &mut Cx, heads: &[NId], cfg: NId) -> R<()> {
    a::rule_tocleaf(cx, heads, c(cfg))
}
pub fn rule_scriptmirror(cx: &mut Cx, heads: &[NId], cfg: NId, paras: &[NId]) -> R<()> {
    a::rule_scriptmirror(cx, heads, c(cfg), Some(paras))
}
pub fn rule_nnfam(cx: &mut Cx, paras: &[NId]) -> R<()> {
    b::rule_nnfam(cx, paras, false)
}
pub fn rule_dotfam(cx: &mut Cx, paras: &[NId]) -> R<()> {
    b::rule_dotfam(cx, paras)
}
pub fn rule_sib(cx: &mut Cx, heads: &[NId], post: bool) -> R<()> {
    b::rule_sib(cx, heads, if post { "s-sibpost" } else { "s-sib" })
}
pub fn rule_bigsec(cx: &mut Cx, paras: &[NId], allb: &[NId]) -> R<()> {
    bb::rule_bigsec(cx, paras, allb)
}
pub fn rule_famfill(cx: &mut Cx, paras: &[NId], famlong: bool) -> R<()> {
    bb::rule_famfill(cx, paras, famlong)
}
pub fn rule_famgap(cx: &mut Cx, paras: &[NId]) -> R<()> {
    bb::rule_famgap(cx, paras)
}
pub fn rule_solohead(cx: &mut Cx, paras: &[NId], cfg: NId, _blocks: LId) -> R<()> {
    bb::rule_solohead(cx, paras, Some(cfg))
}
pub fn rule_hfix(cx: &mut Cx, heads: &[NId], paras: &[NId], cfg: NId) -> R<()> {
    bb::rule_hfix(cx, heads, Some(paras), Some(cfg))
}
pub fn rule_sizestack(cx: &mut Cx, heads: &[NId], cfg: NId) -> R<()> {
    bb::rule_sizestack(cx, heads, Some(cfg))
}
pub fn rule_capstier(cx: &mut Cx, heads: &[NId], cfg: NId) -> R<()> {
    b::rule_capstier(cx, heads, Some(cfg))
}
#[allow(clippy::too_many_arguments)]
pub fn rule_encl(cx: &mut Cx, paras: &[NId], bullets: bool, circ: bool, bul: bool, samesib: bool, bul2: bool, bul3: bool) -> R<()> {
    bb::rule_encl(cx, paras, bullets, circ, bul, samesib, bul2, bul3)
}
pub fn rule_lblsib(cx: &mut Cx, heads: &[NId], cfg: NId) -> R<()> {
    b::rule_lblsib(cx, heads, Some(cfg))
}
pub fn rule_tiergap(cx: &mut Cx, heads: &[NId], cfg: NId) -> R<()> {
    b::rule_tiergap(cx, heads, Some(cfg))
}
pub fn rule_optnest(cx: &mut Cx, heads: &[NId]) -> R<()> {
    b::rule_optnest(cx, heads)
}
pub fn rule_bandsib(cx: &mut Cx, heads: &[NId], cfg: NId) -> R<()> {
    b::rule_bandsib(cx, heads, Some(cfg))
}
pub fn rule_sibx(cx: &mut Cx, heads: &[NId], _cfg: NId) -> R<()> {
    b::rule_sibx(cx, heads)
}
pub fn rule_numpeer(cx: &mut Cx, heads: &[NId], _cfg: NId) -> R<()> {
    b::rule_numpeer(cx, heads)
}

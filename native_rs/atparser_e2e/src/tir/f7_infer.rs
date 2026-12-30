// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use super::api::*;
use super::f5c_base;
use super::f5c_cleanup;
use super::fam_f2a::{self, CandCfg};
use super::fam_f2b::cand_loop_mod::{cand_loop, Pre};
use super::fam_f3::{self, LevIn};
use super::fam_f4;
use super::fam_f6;
use super::fam_tables::infer_pre;
use super::ir::*;
use super::sym::*;
use crate::util::R;
use std::collections::HashMap;

pub struct Flags {
    pub ts24: bool,
    pub odtsep: bool,
    pub ts: bool,
    pub hm2: bool,
    pub co: bool,
    pub faq: bool,
    pub att_bare: bool,
    pub puanum_hwpfam: Option<(bool, bool)>,
}

fn cfg_get(ir: &Ir, cfg: NId, k: &str) -> Option<Val> {
    ir.get(cfg, sym(k)).cloned()
}
fn cfg_truthy(ir: &Ir, cfg: NId, k: &str) -> bool {
    ir.gtruthy(cfg, sym(k))
}

fn has_csrun(ir: &Ir, blocks: LId, k_cs: Sym) -> R<bool> {
    for v in ir.list(blocks) {
        let b = node(v)?;
        match ir.get(b, T) {
            Some(Val::Str(t)) if &**t == "box" => {
                match ir.get(b, KIDS) {
                    Some(Val::List(l)) => {
                        if has_csrun(ir, *l, k_cs)? {
                            return Ok(true);
                        }
                    }
                    None => {}
                    Some(_) => return bail("box kids type"),
                }
            }
            Some(_) => {
                if ir.gtruthy(b, k_cs) {
                    return Ok(true);
                }
            }
            None => return bail("KeyError t"),
        }
    }
    Ok(false)
}

thread_local! {
    pub static STG: std::cell::RefCell<Vec<(&'static str, f64)>> = std::cell::RefCell::new(Vec::new());
}
fn tm<T>(name: &'static str, f: impl FnOnce() -> R<T>) -> R<T> {
    let t0 = std::time::Instant::now();
    let r = f();
    let dt = t0.elapsed().as_secs_f64();
    STG.with(|s| {
        let mut s = s.borrow_mut();
        match s.iter_mut().find(|e| e.0 == name) {
            Some(e) => e.1 += dt,
            None => s.push((name, dt)),
        }
    });
    r
}

pub fn infer(cx: &mut Cx, blocks: LId, cfg: NId) -> R<(LId, Flags)> {
    crate::tir::rxdata::structure::set_capwide(cx.hc.on("capforms")?);
    crate::tir::rxdata::structure::set_boxcue(cx.hc.on("boxcue")?);
    let k_cs = sym("_csrun");
    let slides = cfg_truthy(&cx.ir, cfg, "slides");
    let no_degen = cfg_truthy(&cx.ir, cfg, "no_degen");
    let pre = tm("pre", || infer_pre(cx, blocks, no_degen, slides))?;
    let (blocks, body_sz, body_bold, body_font) = match &pre {
        Val::Tuple(t) => {
            let b = match &t[0] {
                Val::List(l) => *l,
                _ => return bail("pre blocks"),
            };
            let sz = match &t[1] {
                Val::Float(f) => *f,
                _ => return bail("pre sz"),
            };
            let bb = matches!(&t[2], Val::Bool(true));
            (b, sz, bb, t[3].clone())
        }
        _ => return bail("pre"),
    };
    let size_ratio = match cfg_get(&cx.ir, cfg, "size_ratio") {
        None => 1.15,
        Some(v) => numf(&v)?,
    };
    let implicit_false = matches!(cfg_get(&cx.ir, cfg, "implicit_headings"), Some(Val::Bool(false)));
    let cc = CandCfg { slides: cfg_truthy(&cx.ir, cfg, "slides"), semantic_outline: cfg_truthy(&cx.ir, cfg, "semantic_outline"), size_ratio };
    let ic = tm("f2a", || fam_f2a::infer_cands_pre(cx, blocks, body_sz, body_bold, body_font.clone(), cc))?;
    let mut lh_n = Vec::with_capacity(ic.lh_n.len());
    for (s, b, c) in ic.lh_n.iter() {
        let sz = match s {
            Val::None => None,
            v => Some(numf(v)?),
        };
        lh_n.push((sz, *b, *c));
    }
    let mut branks: HashMap<String, i64> = HashMap::new();
    for (m, r) in ic.branks.iter() {
        branks.insert(m.clone(), *r as i64);
    }
    let p = Pre {
        seq: ic.seq.clone(),
        paras: ic.paras.clone(),
        branks,
        body_sz,
        body_bold,
        body_font: body_font.clone(),
        sz_ratio: size_ratio,
        implicit_false,
        explicit: ic.explicit.clone(),
        expl_ok: ic.expl_ok,
        eauth: ic.eauth,
        hauth: ic.hauth,
        tph: ic.tph,
        lh_n,
        title_p: ic.title_p,
        hc_boxtitle: ic.hc_boxtitle,
        hc_boxhead: ic.hc_boxhead,
        hnum_fams: ic.hnum_fams.iter().map(|s| s.to_string()).collect(),
        box_of: ic.box_of.clone(),
        faq_ids: ic.faq_ids.clone(),
        epauth: ic.epauth,
        epfirst: ic.epfirst,
    };
    let cands = tm("f2b", || cand_loop(cx, &p))?;
    let li = LevIn { paras: &ic.paras, box_of: &ic.box_of, blocks, seq: &ic.seq, numsib: &ic.numsib, numhead: &ic.numhead, inhhead: &ic.inhhead, branks: &ic.branks, claus: &ic.claus, body_sz, body_bold, faq: ic.faq };
    let listed: std::collections::HashSet<NId> = if cx.hc.fmt_is("html") && cx.hc.on_cfg("headkids")? { cands.iter().chain(ic.seq.iter()).copied().filter(|&b| cx.ir.gtruthy(b, LIST)).collect() } else { Default::default() };
    let (cands, _mast) = tm("f3pre", || fam_f3::levels_pre(cx, &li, cands))?;
    let was_item: Vec<NId> = cands.iter().copied().filter(|b| listed.contains(b)).collect();
    tm("cleanup", || f5c_cleanup::cleanup(cx, blocks, &Val::Node(cfg)).map(|_| ()))?;
    let nhc = cfg_truthy(&cx.ir, cfg, "no_heading_cleanup");
    let (att_bare, pf) = f5c_base::HT.with(|h| {
        let h = h.borrow();
        (h.att_bare, (h.puanum, h.hwpfam))
    });
    if cx.hc.fmt_in(&["html", "epub", "eml"]) && cx.hc.on_cfg("weblevels")? {
        web_levels(cx, &cands)?;
    }
    if !was_item.is_empty() {
        head_kids(cx, blocks, &was_item)?;
    }
    let flat = if cx.hc.fmt_is("rtf") && cx.hc.on_cfg("rtfauth")? { Some(f5c_base::flat(cx, blocks)?) } else { None };
    tm("f3post", || fam_f3::levels_post(cx, &cands, flat.as_deref()))?;
    if cx.hc.fmt_is("epub") {
        if let Some(Val::Node(book)) = cx.ir.get(cfg, sym("_book")) {
            let book = *book;
            let (nest, title) = (cx.hc.on_cfg("booknest")?, cx.hc.on_cfg("booktitle")?);
            crate::e2e::booktree_run::run(&mut cx.ir, blocks, book, nest, title)?;
        }
    }
    tm("lists", || fam_f4::lists(cx, blocks))?;
    if cx.hc.on_cfg("ladderdepth")? && cx.hc.fmt_in(&["hwp", "hwpx", "docx", "doc", "odt", "rtf"]) {
        let lf = cx.hc.on_cfg("ladderflat")?;
        tm("ladder", || fam_f6::ladder_depth(cx, blocks, false, lf).map(|_| ()))?;
    }
    if cx.hc.on_cfg("circsent")? && cx.hc.fmt_in(&["hwp", "hwpx"]) {
        super::e2e_circsent::circsent_depth(cx, blocks)?;
        if cx.hc.on("r151Akid")? {
            super::e2e_circsent::r151_kid(cx, blocks)?;
        }
    }
    if cx.hc.on_cfg("listladder")? && cx.hc.fmt_in(&["hwp", "hwpx"]) {
        let unit = if cx.hc.fmt_is("hwp") { 0.5 } else { 1.0 };
        super::p1_misc::relevel(cx, blocks, unit)?;
    }
    tm("arrows_captions", || {
        fam_f4::lone_arrows(cx, blocks)?;
        fam_f4::captions(cx, blocks)
    })?;
    let fl = Flags {
        ts24: cx.hc.ts24,
        odtsep: cx.hc.odtsep,
        ts: cx.hc.ts,
        hm2: cx.hc.hm2,
        co: cx.hc.co,
        faq: ic.faq,
        att_bare,
        puanum_hwpfam: if nhc { None } else { Some(pf) },
    };
    Ok((blocks, fl))
}

fn web_levels(cx: &mut Cx, cands: &[NId]) -> R<()> {
    let heading = |ir: &Ir, c: NId| matches!(ir.get(c, ROLE), Some(Val::Str(s)) if &**s == "heading") && ir.get(c, LEVEL).map_or(false, |v| ir.truthy(v));
    let level = |ir: &Ir, c: NId| -> R<i64> {
        match ir.get(c, LEVEL) {
            Some(Val::Int(v)) => Ok(*v),
            _ => bail("weblevels: level"),
        }
    };
    let authored = |ir: &Ir, c: NId| -> R<Option<i64>> {
        let src = match ir.get(c, sym("hinfo")) {
            Some(Val::Node(h)) => matches!(ir.get(*h, sym("src")), Some(Val::Str(s)) if &**s == "outline"),
            _ => return bail("weblevels: hinfo"),
        };
        match ir.get(c, OUTLINE) {
            Some(Val::Int(v)) if src && *v != 0 => Ok(Some(*v)),
            _ => Ok(None),
        }
    };
    let mut was: Vec<(NId, i64)> = vec![];
    for &c in cands {
        if heading(&cx.ir, c) {
            was.push((c, level(&cx.ir, c)?));
        }
    }
    for &c in cands {
        if heading(&cx.ir, c) {
            if let Some(o) = authored(&cx.ir, c)? {
                cx.ir.set(c, LEVEL, Val::Int(o.min(6)));
            }
        }
    }
    if cx.hc.on_cfg("webguess")? {
        for i in 0..was.len() {
            let (c, lv) = was[i];
            if authored(&cx.ir, c)?.is_some() {
                continue;
            }
            let mut a = None;
            for &(x, l0) in was[..i].iter().rev() {
                if authored(&cx.ir, x)?.is_some() && l0 <= lv {
                    a = Some((x, l0));
                    break;
                }
            }
            if let Some((x, l0)) = a {
                let new = (level(&cx.ir, x)? + lv - l0).min(6);
                if level(&cx.ir, c)? != new {
                    cx.ir.set(c, LEVEL, Val::Int(new));
                }
            }
        }
    }
    Ok(())
}

fn head_kids(cx: &mut Cx, blocks: LId, was: &[NId]) -> R<()> {
    let bl = cx.ir.nodes_of(blocks)?;
    let level = sym("level");
    for (i, b) in bl.iter().enumerate() {
        if !was.contains(b) {
            continue;
        }
        let mut run = vec![];
        for &x in &bl[i + 1..] {
            if !matches!(cx.ir.get(x, T), Some(Val::Str(s)) if &**s == "p") || !cx.ir.gtruthy(x, LIST) || matches!(cx.ir.get(x, ROLE), Some(Val::Str(r)) if &**r == "heading") {
                break;
            }
            match cx.ir.get(x, LIST) {
                Some(Val::Node(l)) => run.push(*l),
                _ => return bail("headkids: list"),
            }
        }
        let mut lv = vec![];
        for &l in &run {
            lv.push(match cx.ir.get(l, level) {
                None => 0,
                Some(Val::Int(v)) => *v,
                _ => return bail("headkids: level"),
            });
        }
        let up = lv.iter().copied().min().unwrap_or(0);
        if up > 0 {
            for (&l, v) in run.iter().zip(lv) {
                cx.ir.set(l, level, Val::Int(v - up));
            }
        }
    }
    Ok(())
}

// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use crate::bail;
use crate::dxrecall;
use crate::emit;
use crate::headtree::{self, bodystyle, Cfg, Ctx};
use crate::tir::hc::Hc;
use crate::tir::ir::*;
use crate::tir::sym::name;
use crate::util::R;
use crate::val::{dict, list, s as vs, tuple, V};
use std::cell::RefCell;
use std::rc::Rc;

pub struct ToV<'a> {
    ir: &'a Ir,
    nm: Vec<Option<V>>,
    lm: Vec<Option<V>>,
    keys: Vec<Option<&'static str>>,
}
impl<'a> ToV<'a> {
    pub fn new(ir: &'a Ir) -> ToV<'a> {
        ToV { ir, nm: vec![None; ir.nodes.len()], lm: vec![None; ir.lists.len()], keys: vec![] }
    }
    fn key(&mut self, s: u32) -> &'static str {
        let i = s as usize;
        if let Some(&key) = crate::tir::sym::SEED.get(i) { return key; }
        if i >= self.keys.len() {
            self.keys.resize(i + 1, None);
        }
        if let Some(k) = self.keys[i] {
            return k;
        }
        let k = emit::intern_pub(&name(s));
        self.keys[i] = Some(k);
        k
    }
    pub fn val(&mut self, v: &Val, depth: u32) -> R<V> {
        if depth > 300 {
            bail!("deep");
        }
        Ok(match v {
            Val::None => V::None,
            Val::Bool(b) => V::Bool(*b),
            Val::Int(i) => V::Int(*i),
            Val::Float(f) => V::Float(*f),
            Val::Str(s) => V::Str(s.clone()),
            Val::Tuple(t) => {
                let mut o = Vec::with_capacity(t.len());
                for x in t.iter() {
                    o.push(self.val(x, depth + 1)?);
                }
                tuple(o)
            }
            Val::List(l) => {
                if let Some(x) = &self.lm[*l as usize] {
                    return Ok(x.clone());
                }
                let src = self.ir.list(*l);
                let mut o = Vec::with_capacity(src.len());
                for x in src {
                    o.push(self.val(x, depth + 1)?);
                }
                let r = list(o);
                self.lm[*l as usize] = Some(r.clone());
                r
            }
            Val::Node(n) => {
                if let Some(x) = &self.nm[*n as usize] {
                    return Ok(x.clone());
                }
                let nd = &self.ir.nodes[*n as usize];
                let mut o: Vec<(&'static str, V)> = Vec::with_capacity(nd.items.len());
                for (k, x) in &nd.items {
                    let ks = self.key(*k);
                    o.push((ks, self.val(x, depth + 1)?));
                }
                let r = dict(o);
                self.nm[*n as usize] = Some(r.clone());
                r
            }
        })
    }
}

pub struct TailIn<'a> {
    pub fmt: &'a str,
    pub slides: bool,
    pub path: &'a str,
    pub cfg: V,
}

fn skip_ok(f: impl FnOnce()) -> R<()> {
    match std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)) {
        Ok(()) => Ok(()),
        Err(p) => {
            let m = if let Some(x) = p.downcast_ref::<&str>() { x.to_string() } else if let Some(x) = p.downcast_ref::<String>() { x.clone() } else { String::new() };
            if m.starts_with("IndexError") {
                Ok(())
            } else {
                bail!(format!("panic: {}", m))
            }
        }
    }
}
fn is_heading(b: &V) -> bool {
    matches!(b.get("t"), Some(V::Str(t)) if &*t == "p") && matches!(b.get("role"), Some(V::Str(r)) if &*r == "heading") && b.get("level").map_or(false, |l| l.truthy())
}
fn heads(blocks: &V) -> Vec<V> {
    dxrecall::odt_walk(blocks).into_iter().filter(is_heading).collect()
}
fn txt(b: &V) -> String {
    match b.get("text") {
        Some(V::Str(s)) => s.to_string(),
        _ => String::new(),
    }
}
fn role_in(b: &V, ok: &[&str]) -> bool {
    match b.get("role") {
        None => ok.contains(&"paragraph"),
        Some(V::Str(r)) => ok.contains(&&*r),
        _ => false,
    }
}

pub fn post_infer(hc: &Rc<RefCell<Hc>>, tin: &TailIn, blocks: V) -> R<V> {
    let hcc = hc.clone();
    let mut c = Ctx::new(
        Box::new(move |with_cfg: bool, nm: &str| {
            let mut h = hcc.borrow_mut();
            (if with_cfg { h.on_cfg(nm) } else { h.on(nm) }).unwrap_or(false)
        }),
        Some(tin.fmt.to_string()),
    );
    let cfg = Cfg { d: tin.cfg.clone() };
    let fmt = tin.fmt;
    let on = |n: &str| -> bool { hc.borrow_mut().on_cfg(n).unwrap_or(false) };
    let mut blocks = blocks;
    let mut tm = std::time::Instant::now();
    if fmt == "odt" {
        blocks = super::odt_glue::stage1(&mut c, blocks, &cfg, hc)?;
    }
    super::pipeline::tick(&mut tm, 8);
    if (fmt == "odt" || fmt == "docx") && on("parpeer") {
        let hs = heads(&blocks);
        headtree::b::rule_parpeer(&mut c, &hs, &cfg);
    }
    super::pipeline::tick(&mut tm, 9);
    if ((fmt == "odt" && on("odtauth")) || ((fmt == "docx" || fmt == "doc") && on("dxauth"))) && !tin.slides {
        let walk = dxrecall::odt_walk(&blocks);
        let ft = walk.iter().find(|b| matches!(b.get("t"), Some(V::Str(t)) if &*t == "p") && !crate::util::strip(&txt(b)).is_empty() && role_in(b, &["paragraph", "heading", "title"])).cloned();
        let allp: Vec<V> = walk.iter().filter(|b| matches!(b.get("t"), Some(V::Str(t)) if &*t == "p")).cloned().collect();
        if on(if fmt == "odt" { "odtauthkeep" } else { "dxauthkeep" }) {
            for b in &allp {
                if role_in(b, &["paragraph"])
                    && b.get("role").map_or(true, |r| matches!(r, V::Str(_)))
                    && b.get("_authlv").map_or(false, |x| x.truthy())
                    && b.get("hinfo").map_or(false, |x| x.truthy())
                    && !b.get("_parenp").map_or(false, |x| x.truthy())
                    && !b.get("in_cell").map_or(false, |x| x.truthy())
                    && !b.get("list").map_or(false, |x| x.truthy())
                {
                    let t = txt(b);
                    let st = crate::util::strip(&t);
                    let n = st.chars().count();
                    if 0 < n && n <= 150 && !st.contains('\n') {
                        if let Some(V::Str(_)) | None = b.get("text") {
                        } else {
                            bail!("text type");
                        }
                        let lv = b.get("_authlv").unwrap();
                        b.set("role", vs("heading"));
                        b.set("level", lv);
                    }
                }
            }
        }
        let hs: Vec<V> = allp.iter().filter(|b| is_heading(b)).cloned().collect();
        headtree::c::rule_authored(&mut c, &hs, &cfg, ft.as_ref());
    }
    super::pipeline::tick(&mut tm, 10);
    if fmt == "odt" {
        blocks = super::odt_glue::stage3(&mut c, blocks, &cfg, hc, tin.slides)?;
    }
    super::pipeline::tick(&mut tm, 11);
    if (fmt == "docx" || fmt == "doc") && !tin.slides {
        if on("dxrecall") {
            let (bs, bb) = bodystyle::body_style(&mut c, &blocks);
            super::pipeline::tick(&mut tm, 12);
            skip_ok(|| {
                dxrecall::run(&blocks, bs, bb, on("numrolelist"));
            })?;
            super::pipeline::tick(&mut tm, 13);
        }
        if on("dxtitle") {
            let (bs, bb) = bodystyle::body_style(&mut c, &blocks);
            skip_ok(|| {
                dxrecall::title_lead(&blocks, bs, bb);
            })?;
        }
        if on("dxpeers") {
            dxrecall::peer_runs(&blocks, 3);
        }
        if on("dxchrome") {
            if on("dxfield") {
                let hs = heads(&blocks);
                headtree::c::rule_dxfield(&mut c, &hs);
            }
            if on("dxlabel") {
                let hs = heads(&blocks);
                headtree::c::rule_dxlabel(&mut c, &hs);
            }
            let hs = heads(&blocks);
            headtree::c::rule_dxchrome(&mut c, &hs);
        }
        super::pipeline::tick(&mut tm, 14);
        if on("dxcompact") {
            let hs = heads(&blocks);
            headtree::c::rule_hcompact(&mut c, &hs);
        }
    }
    if (on("decl") || on("decllit")) && !tin.slides {
        let paras: Vec<V> = dxrecall::odt_walk(&blocks).into_iter().filter(|b| matches!(b.get("t"), Some(V::Str(t)) if &*t == "p")).collect();
        super::p1_declv::rule_declared(&mut c, &paras, fmt)?;
    }
    Ok(blocks)
}

pub fn post_heading(hc: &Rc<RefCell<Hc>>, tin: &TailIn, blocks: &V) -> R<()> {
    let hcc = hc.clone();
    let mut c = Ctx::new(
        Box::new(move |with_cfg: bool, nm: &str| {
            let mut h = hcc.borrow_mut();
            (if with_cfg { h.on_cfg(nm) } else { h.on(nm) }).unwrap_or(false)
        }),
        Some(tin.fmt.to_string()),
    );
    let fmt = tin.fmt;
    let on = |n: &str| -> bool { hc.borrow_mut().on_cfg(n).unwrap_or(false) };
    let flow = matches!(fmt, "docx" | "doc" | "rtf" | "odt");
    let word = flow || matches!(fmt, "hwp" | "hwpx");
    let walk = || dxrecall::odt_walk(blocks);
    let paras = || -> Vec<V> { walk().into_iter().filter(|b| matches!(b.get("t"), Some(V::Str(t)) if &*t == "p")).collect() };
    if flow && on("coverlines") && !tin.slides {
        super::p1_late::dates(&mut c, &blocks.items())?;
        let hs: Vec<V> = paras().into_iter().filter(|b| matches!(b.get("role"), Some(V::Str(r)) if &*r == "heading")).collect();
        super::p1_late::fields(&mut c, &hs)?;
    }
    let declared = crate::tir::p1_decl::DECL.with(|d| d.get());
    if ((fmt == "odt" && on("looklevels")) || (fmt == "rtf" && on("looklevrtf")) || (matches!(fmt, "docx" | "doc" | "rtf") && on("looklevword"))) && !declared {
        let ps = paras();
        let body = bodystyle::body_style(&mut c, blocks).0;
        super::p1_look::run(&mut c, &ps, fmt, body)?;
    }
    if word && on("tocline") {
        super::p1_late::tocline(&mut c, &paras());
    }
    if word && on("serieshead") {
        super::p1_late::series(&mut c, &paras())?;
    }
    if word && on("sibhead") {
        let (body, bold) = bodystyle::body_style(&mut c, blocks);
        super::p1_late::siblings(&mut c, &paras(), body, bold)?;
    }
    if word && on("lookhead") && !tin.slides {
        let (body, bold) = bodystyle::body_style(&mut c, blocks);
        super::p1_late::owned(&mut c, &walk(), body, bold, blocks)?;
    }
    if word && on("smallstart") && !tin.slides {
        let (body, bold) = bodystyle::body_style(&mut c, blocks);
        super::p1_late::continued(&mut c, &walk(), body, bold)?;
    }
    if matches!(fmt, "docx" | "doc") && on("lookword") && !tin.slides && !declared {
        let w = walk();
        let body = bodystyle::body_style(&mut c, blocks).0;
        super::p1_look::run_word(&mut c, &w, fmt, body, tin.path)?;
    }
    if flow && !tin.slides && (on("titledeep") || on("numpeers")) {
        super::p1_late::repair(&mut c, &paras())?;
    }
    if flow && on("itemnest") && !tin.slides {
        super::p1_late::nest(&mut c, blocks)?;
    }
    Ok(())
}

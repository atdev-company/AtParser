// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
pub mod fx;
pub mod pre;
pub mod reader;
pub mod v2ir;

use crate::docx;
use crate::tir::ir::*;
use crate::tir::sym::*;
use crate::util::{Bail, R};
use crate::val::V;

#[derive(Clone, Copy, Debug, Default)]
pub struct DocFlags {
    pub dx: docx::Flags,
    pub pseudofn: bool,
    pub tabfn: bool,
    pub odtalpha: bool,
    pub fmtretry: bool,
    pub no_headtree: bool,
}

pub struct DocPre {
    pub ir: Ir,
    pub blocks: LId,
    pub cfg: NId,
    pub meta: V,
    pub n_pages: i64,
    pub page_wh: Option<(f64, f64)>,
    pub comments: Vec<V>,
    pub styles_lang: Option<Option<String>>,
    pub aliased: bool,
}

fn has_text(ir: &Ir, v: &Val) -> bool {
    match v {
        Val::Node(n) => {
            for (k, x) in ir.nodes[*n as usize].items.iter() {
                if *k == TEXT {
                    if let Val::Str(s) = x {
                        if s.chars().any(|c| !crate::util::is_space(c)) {
                            return true;
                        }
                        continue;
                    }
                }
                if matches!(x, Val::Node(_) | Val::List(_)) && has_text(ir, x) {
                    return true;
                }
            }
            false
        }
        Val::List(l) => ir.list(*l).iter().any(|x| has_text(ir, x)),
        _ => false,
    }
}

pub fn doc_pre(raw: &[u8], fl: &DocFlags) -> R<DocPre> {
    crate::docbuild::LASTERR.with(|l| l.borrow_mut().clear());
    let parts = match crate::docbuild::build::doc_to_parts(raw) {
        Ok(p) => p,
        Err(e) => return Err(Bail(format!("build {:?} {}", e, crate::docbuild::LASTERR.with(|l| l.borrow().clone())))),
    };
    let mut dx = fl.dx;
    dx.legacy = true;
    dx.omml = true;
    let r = docx::read_docx_z(crate::zipr::Zip::from_parts(parts), dx, std::time::Instant::now())?;
    let mut ir = Ir::new();
    let mut cv = v2ir::V2I::new();
    let bl = cv.go(&mut ir, &V::List(std::rc::Rc::new(std::cell::RefCell::new(r.blocks))))?;
    let blocks = match bl {
        Val::List(l) => l,
        _ => return Err(Bail("blocks".into())),
    };
    if fl.fmtretry && !has_text(&ir, &Val::List(blocks)) {
        return Err(Bail("fmtretry: no text".into()));
    }
    if fl.pseudofn {
        pre::pseudofn_noop(&ir, blocks, cv.aliased, fl.tabfn)?;
    }
    let blocks = pre::expand_captions(&mut ir, blocks)?;
    if fl.odtalpha {
        pre::alpha_list(&mut ir, blocks)?;
    }
    pre::propagate_page(&mut ir, blocks, Val::Int(1))?;
    let mut items = vec![(SLIDES, Val::Bool(false)), (_FMT, vstr("doc"))];
    if fl.no_headtree {
        items.push((NO_HEADING_CLEANUP, Val::Bool(true)));
    }
    let cfg = ir.new_node(items);
    Ok(DocPre { ir, blocks, cfg, meta: r.meta, n_pages: r.n_pages, page_wh: r.page_wh, comments: r.comments, styles_lang: r.styles_lang, aliased: cv.aliased })
}

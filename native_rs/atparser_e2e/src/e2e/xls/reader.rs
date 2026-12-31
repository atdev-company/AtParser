// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use super::vconv::VConv;
use crate::e2e::read::*;
use crate::tir::ir::*;
use crate::tir::sym::sym;
use crate::util::{Bail, R};
use crate::val::V;

pub fn read(ctx: &mut ReadCtx) -> R<ReadOut> {
    let v = super::read_v(ctx.hc, ctx.path, ctx.fmt, !ctx.want_blocks)?;
    let mut ir = Ir::new();
    let (blocks, comments, cfg, meta) = {
        let mut cv = VConv::new(&mut ir);
        let blocks = match v.get("blocks") {
            Some(b) => match cv.val(&b)? {
                Val::List(l) => l,
                _ => return Err(Bail("e2e_xls: blocks".into())),
            },
            None => return Err(Bail("e2e_xls: no blocks".into())),
        };
        let mut comments = Vec::new();
        if let Some(c) = v.get("comments") {
            if let V::List(l) = &c {
                for x in l.borrow().iter() {
                    comments.push(cv.val(x)?);
                }
            }
        }
        let mut cfg = Vec::new();
        if let Some(V::Dict(d)) = v.get("cfg") {
            for (k, x) in d.borrow().iter() {
                cfg.push((k.to_string(), cv.val(x)?));
            }
        }
        let mut meta = Vec::new();
        if let Some(V::Dict(d)) = v.get("meta") {
            for (k, x) in d.borrow().iter() {
                meta.push((k.to_string(), cv.val(x)?));
            }
        }
        (blocks, comments, cfg, meta)
    };
    let mut out = ReadOut::new(ir, blocks);
    out.meta = meta;
    out.n_pages = match v.get("n_pages") {
        Some(V::Int(i)) => Some(i),
        _ => None,
    };
    if let Some(V::List(l)) = v.get("warnings") {
        for w in l.borrow().iter() {
            match w {
                V::Str(s) => out.warnings.push(s.to_string()),
                _ => return Err(Bail("e2e_xls: warning".into())),
            }
        }
    }
    out.comments = comments;
    out.cfg = cfg;
    out.keep_sup = matches!(v.get("keep_sup"), Some(V::Bool(true)));
    let _ = sym;
    Ok(out)
}

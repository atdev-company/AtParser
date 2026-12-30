// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use super::{emit_pages_inner, md_text, Ctx, KEEP_PUB};
use crate::bail;
use crate::tir::hc::Hc;
use crate::tir::ir::{Ir, LId, Val};
use crate::tir::sym::name;
use crate::util::{Bail, R};
use crate::val::{dict, list, s as vs, tuple, V};

fn conv(ir: &Ir, v: &Val, full: bool, depth: u32) -> R<V> {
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
                o.push(conv(ir, x, full, depth + 1)?);
            }
            tuple(o)
        }
        Val::List(l) => {
            let src = ir.list(*l);
            let mut o = Vec::with_capacity(src.len());
            for x in src {
                o.push(conv(ir, x, full, depth + 1)?);
            }
            list(o)
        }
        Val::Node(n) => {
            let nd = &ir.nodes[*n as usize];
            let mut o: Vec<(&'static str, V)> = Vec::with_capacity(nd.items.len());
            for (k, x) in &nd.items {
                let ks = name(*k);
                let key: &'static str = if full {
                    super::intern_pub(&ks)
                } else {
                    match KEEP_PUB.iter().find(|a| **a == &*ks) {
                        Some(a) => a,
                        None => continue,
                    }
                };
                o.push((key, conv(ir, x, full, depth + 1)?));
            }
            if !full && o.is_empty() && !nd.items.is_empty() {
                o.push(("\u{0}x", V::Bool(true)));
            }
            dict(o)
        }
    })
}
pub fn blocks_v(ir: &Ir, blocks: LId, full: bool) -> R<V> {
    conv(ir, &Val::List(blocks), full, 0)
}
pub fn emit_pages_tir(ir: &Ir, blocks: LId, cx: &Ctx, do_pua: bool, n_pages: Option<i64>) -> R<(i64, Vec<(i64, String)>)> {
    let v = blocks_v(ir, blocks, false)?;
    emit_pages_inner(&v, cx, do_pua, n_pages)
}
pub fn emit_md_tir(ir: &Ir, blocks: LId, cx: &Ctx, do_pua: bool, n_pages: Option<i64>) -> R<String> {
    let (_n, pm) = emit_pages_tir(ir, blocks, cx, do_pua, n_pages)?;
    Ok(md_text(&pm))
}
pub fn json_kids_tir(ir: &Ir, blocks: LId, do_pua: bool, next_id: i64) -> R<(V, i64)> {
    let mut v = blocks_v(ir, blocks, true)?;
    if do_pua {
        v = super::pua_pub(&v);
    }
    super::json::json_kids(&v, next_id)
}
pub fn ctx_from_hc(hc: &mut Hc, page_size: std::collections::HashMap<i64, (f64, f64)>, lettered: bool) -> R<Ctx> {
    let mut vals = Vec::with_capacity(super::FLAG_NAMES.len());
    for n in super::FLAG_NAMES {
        vals.push(hc.on(n)?);
    }
    Ok(Ctx { fl: super::Flags::from_vals(&vals), fmt: hc.fmt.as_ref().map(|s| s.to_string()), page_size, lettered, tform: false })
}
#[allow(dead_code)]
fn _u(_: Bail) {
    let _ = vs;
}

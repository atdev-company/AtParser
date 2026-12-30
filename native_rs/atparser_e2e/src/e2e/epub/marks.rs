// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use super::pkg::{Entry, Package};
use super::tree::*;
use crate::e2e::web::dom::*;
use crate::tir::ir::*;
use crate::tir::sym::*;
use crate::util::R;
use std::collections::{HashMap, HashSet};

const MARK: &str = r#"\[\^\w+\]"#;
fn bkey(t: &str) -> R<String> {
    key(&sub(MARK, 0, "", t)?)
}
fn text_of<'a>(ir: &'a Ir, b: NId) -> &'a str {
    match ir.get(b, TEXT) {
        Some(Val::Str(s)) => s,
        _ => "",
    }
}
fn flag(ir: &Ir, b: NId, k: Sym) -> bool {
    ir.get(b, k).map_or(false, |v| ir.truthy(v))
}
pub fn lines(ir: &Ir, blocks: &[NId], out: &mut Vec<NId>) -> R<()> {
    for &b in blocks {
        if matches!(ir.get(b, T), Some(Val::Str(s)) if &**s == "p") {
            out.push(b);
        }
        let nodes = |v: &Val| -> Vec<NId> {
            match v {
                Val::List(l) => ir.list(*l).iter().filter_map(|x| if let Val::Node(n) = x { Some(*n) } else { None }).collect(),
                _ => vec![],
            }
        };
        if let Some(v) = ir.get(b, KIDS) {
            lines(ir, &nodes(v), out)?;
        }
        if let Some(Val::List(rows)) = ir.get(b, ROWS) {
            for r in ir.list(*rows) {
                for c in nodes(r) {
                    if let Some(v) = ir.get(c, KIDS) {
                        lines(ir, &nodes(v), out)?;
                    }
                }
            }
        }
    }
    Ok(())
}
fn links_of(ir: &Ir, b: NId) -> Vec<(String, String)> {
    let mut out = vec![];
    if let Some(Val::List(l)) = ir.get(b, LINKS) {
        for k in ir.list(*l) {
            if let Val::Tuple(t) = k {
                if let (Some(Val::Str(a)), Some(Val::Str(u))) = (t.first(), t.get(1)) {
                    if !a.is_empty() && !u.is_empty() {
                        out.push((a.to_string(), u.to_string()));
                    }
                }
            }
        }
    }
    out
}
pub type Entries = HashMap<String, Vec<usize>>;
pub fn pointers(ir: &mut Ir, blocks: &[NId], own: &str, entries: &Entries, toc: &[Entry], book: &Package) -> R<()> {
    let mut ps = vec![];
    lines(ir, blocks, &mut ps)?;
    let tocl = sym("_tocl");
    for b in ps {
        let links = links_of(ir, b);
        let q = if links.is_empty() { String::new() } else { bkey(text_of(ir, b))? };
        if q.is_empty() {
            continue;
        }
        let mut total = 0;
        for k in &links {
            total += len(&bkey(&k.0)?);
        }
        if (total as f64) < 0.8 * len(&q) as f64 {
            continue;
        }
        let mut all = true;
        for k in &links {
            if book.place(&k.1, own)?.0.map_or(true, |n| n.is_empty()) {
                all = false;
                break;
            }
        }
        if flag(ir, b, OUTLINE) {
            if all {
                ir.set(b, LINKS, Val::None);
            }
            continue;
        }
        if flag(ir, b, LIST) && all {
            ir.set(b, tocl, Val::Bool(true));
        }
        'urls: for k in &links {
            let (name, anchor) = book.place(&k.1, own)?;
            if let Some(name) = name {
                for &i in entries.get(&name).map(|v| v.as_slice()).unwrap_or(&[]) {
                    let e = &toc[i];
                    if name != own || e.anchor == anchor {
                        let t = bkey(&e.label)?;
                        if !t.is_empty() && (q.contains(&t) || t.contains(&q)) {
                            ir.set(b, tocl, Val::Bool(true));
                            break 'urls;
                        }
                    }
                }
            }
        }
    }
    Ok(())
}
pub fn locate(ir: &mut Ir, entries: &[usize], toc: &[Entry], heads: &[(Id, NId)], d: &Dom, root: Id) -> R<()> {
    let tk = sym("_toc");
    let mut left = vec![];
    let mut taken: HashSet<NId> = HashSet::new();
    for &k in entries {
        let q = bkey(&toc[k].label)?;
        let mut got = None;
        if !q.is_empty() {
            for &(_, b) in heads {
                if !taken.contains(&b) && bkey(text_of(ir, b))? == q {
                    got = Some(b);
                    break;
                }
            }
        }
        match got {
            None => left.push(k),
            Some(b) => {
                taken.insert(b);
                ir.set(b, tk, Val::Int(k as i64));
            }
        }
    }
    if left.is_empty() || taken.len() == heads.len() {
        return Ok(());
    }
    let mut place: HashMap<Id, usize> = HashMap::new();
    let mut ids: HashMap<String, Id> = HashMap::new();
    for (n, x) in d.iter(root).enumerate() {
        place.insert(x, n);
        if d.is_el(x) {
            for key in [d.attr(x, "id"), if tag(d, x) == "a" { d.attr(x, "name") } else { None }].into_iter().flatten() {
                if !key.is_empty() {
                    ids.entry(key.to_string()).or_insert(x);
                }
            }
        }
    }
    for k in left {
        let at = if toc[k].anchor.is_empty() { Some(root) } else { ids.get(&toc[k].anchor).copied() };
        let at = match at {
            Some(a) => a,
            None => continue,
        };
        let b = heads.iter().find(|(h, _)| place.get(h).map_or(false, |&p| p >= place[&at]) || d.iter(*h).any(|x| x == at)).map(|x| x.1);
        let q = bkey(&toc[k].label)?;
        let t = match b {
            Some(b) => bkey(text_of(ir, b))?,
            None => String::new(),
        };
        if let Some(b) = b {
            if !t.is_empty() && !taken.contains(&b) && (q.contains(&t) || t.contains(&q)) {
                taken.insert(b);
                ir.set(b, tk, Val::Int(k as i64));
            }
        }
    }
    Ok(())
}
pub fn sections(ir: &mut Ir, blocks: &[NId], heads: &[(Id, usize, i64)], base: usize, d: &Dom) {
    let mut of: HashMap<Id, Vec<(i64, i64)>> = HashMap::new();
    for &(h, n, rank) in heads {
        let around: Vec<Id> = d.ancestors(h).filter(|&a| matches!(tag(d, a), "section" | "article" | "aside")).collect();
        let no = (base + n) as i64;
        ir.set(blocks[n], sym("_no"), Val::Int(no));
        if around.is_empty() {
            continue;
        }
        let by = of.get(&around[0]).and_then(|v| v.iter().rev().find(|x| x.0 <= rank)).map(|x| x.1);
        let up = around[1..].iter().find_map(|s| of.get(s));
        if let Some(by) = by {
            ir.set(blocks[n], sym("_by"), Val::Int(by));
        } else if let Some(up) = up {
            let mut best: Option<(i64, i64)> = None;
            for &x in up.iter().rev() {
                if best.map_or(true, |b| x.0 < b.0) {
                    best = Some(x);
                }
            }
            if let Some((r, i)) = best {
                ir.set(blocks[n], sym("_in"), Val::Int(i));
                ir.set(blocks[n], sym("_sub"), Val::Bool(r == rank && rank == 1));
            }
        }
        of.entry(around[0]).or_default().push((rank, no));
    }
}

// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use crate::tir::api::*;
use crate::tir::ir::*;
use crate::tir::sym::*;
use crate::util::{is_space, strip, R};

pub fn has_sup(s: &str) -> bool {
    let b = s.as_bytes();
    let n = b.len();
    let mut i = 0;
    while i < n {
        let c = b[i];
        if c < 0x80 {
            i += 1;
            continue;
        }
        if c == 0xC2 && i + 1 < n && matches!(b[i + 1], 0xB2 | 0xB3 | 0xB9) {
            return true;
        }
        if c == 0xE2 && i + 2 < n && b[i + 1] == 0x81 && matches!(b[i + 2], 0xB0 | 0xB4..=0xB9) {
            return true;
        }
        if c == 0xEF && i + 2 < n && b[i + 1] == 0xBF && b[i + 2] == 0xB9 {
            return true;
        }
        i += 1;
    }
    false
}
fn any_sup_val(ir: &Ir, v: &Val, seen: &mut std::collections::HashSet<(bool, u32)>) -> bool {
    match v {
        Val::Str(s) => has_sup(s),
        Val::Tuple(t) => t.iter().any(|x| any_sup_val(ir, x, seen)),
        Val::List(l) => {
            if !seen.insert((true, *l)) {
                return false;
            }
            ir.list(*l).iter().any(|x| any_sup_val(ir, x, seen))
        }
        Val::Node(n) => {
            if !seen.insert((false, *n)) {
                return false;
            }
            ir.nodes[*n as usize].items.iter().any(|(_, x)| any_sup_val(ir, x, seen))
        }
        _ => false,
    }
}
pub fn pseudofn_noop(ir: &Ir, blocks: LId, aliased: bool, tabfn: bool) -> R<()> {
    let mut seen = Default::default();
    if any_sup_val(ir, &Val::List(blocks), &mut seen) {
        return bail("pseudofn: superscript markers");
    }
    if tabfn && aliased {
        return bail("pseudofn: aliased kids lists");
    }
    Ok(())
}

pub fn expand_captions(ir: &mut Ir, blocks: LId) -> R<LId> {
    let src: Vec<Val> = ir.list(blocks).clone();
    let mut out: Vec<Val> = Vec::with_capacity(src.len());
    let k_side = sym("side");
    for bv in src.iter() {
        let b = node(bv)?;
        let t: Option<std::rc::Rc<str>> = match ir.get(b, T) {
            Some(Val::Str(s)) => Some(s.clone()),
            Some(_) => None,
            None => return bail("expand_captions: KeyError t"),
        };
        let ts = t.as_deref().unwrap_or("");
        let capt = matches!(ts, "table" | "figure" | "box");
        let cap = if capt { ir.pop(b, CAPTION) } else { None };
        if ts == "table" {
            let rows = ir.req_list(b, ROWS)?;
            for r in ir.list(rows).clone() {
                let rl = list_id(&r)?;
                for c in ir.list(rl).clone() {
                    let c = node(&c)?;
                    let kids = ir.req_list(c, KIDS)?;
                    let nk = expand_captions(ir, kids)?;
                    ir.set(c, KIDS, Val::List(nk));
                }
            }
        } else if ts == "box" {
            let kids = ir.req_list(b, KIDS)?;
            let nk = expand_captions(ir, kids)?;
            ir.set(b, KIDS, Val::List(nk));
        }
        match cap {
            Some(cv) if ir.truthy(&cv) => {
                let (text, top) = match &cv {
                    Val::Node(cn) => {
                        let tx = ir.req(*cn, TEXT)?.clone();
                        let top = matches!(ir.get(*cn, k_side), Some(Val::Str(s)) if &**s == "TOP");
                        (tx, top)
                    }
                    other => (other.clone(), false),
                };
                let page = ir.get(b, PAGE).cloned().unwrap_or(Val::None);
                let st = ir.new_node(vec![]);
                let cb = ir.new_node(vec![(T, vstr("p")), (TEXT, text), (ROLE, vstr("caption")), (STYLE, Val::Node(st)), (PAGE, page)]);
                if top {
                    out.push(Val::Node(cb));
                    out.push(bv.clone());
                } else {
                    out.push(bv.clone());
                    out.push(Val::Node(cb));
                }
            }
            _ => out.push(bv.clone()),
        }
    }
    Ok(ir.new_list(out))
}

pub fn propagate_page(ir: &mut Ir, blocks: LId, mut page: Val) -> R<()> {
    for bv in ir.list(blocks).clone() {
        let b = node(&bv)?;
        if matches!(ir.get(b, PAGE), None | Some(Val::None)) {
            ir.set(b, PAGE, page.clone());
        }
        page = ir.get(b, PAGE).cloned().unwrap_or(Val::None);
        let t = match ir.get(b, T) {
            Some(Val::Str(s)) => s.clone(),
            Some(_) => std::rc::Rc::from(""),
            None => return bail("propagate_page: KeyError t"),
        };
        if &*t == "table" {
            let rows = ir.req_list(b, ROWS)?;
            for r in ir.list(rows).clone() {
                let rl = list_id(&r)?;
                for c in ir.list(rl).clone() {
                    let c = node(&c)?;
                    let kids = ir.req_list(c, KIDS)?;
                    propagate_page(ir, kids, page.clone())?;
                }
            }
        } else if &*t == "box" {
            let kids = ir.req_list(b, KIDS)?;
            propagate_page(ir, kids, page.clone())?;
        }
    }
    Ok(())
}

fn alpha_match(t: &str) -> Option<char> {
    let mut it = t.chars().peekable();
    while let Some(&c) = it.peek() {
        if is_space(c) {
            it.next();
        } else {
            break;
        }
    }
    if it.peek() == Some(&'(') {
        it.next();
    }
    let l = it.next()?;
    if !l.is_ascii_lowercase() {
        return None;
    }
    let mut n = 0;
    while matches!(it.peek(), Some('.') | Some(')')) {
        it.next();
        n += 1;
    }
    if n == 0 {
        return None;
    }
    let mut w = 0;
    while let Some(&c) = it.peek() {
        if is_space(c) || c == '\u{a0}' {
            it.next();
            w += 1;
        } else {
            break;
        }
    }
    if w == 0 {
        return None;
    }
    match it.next() {
        Some(c) if !is_space(c) => Some(l),
        _ => None,
    }
}
fn and_or(t: &str) -> bool {
    let l = t.to_ascii_lowercase();
    if !t.is_ascii() {
        return false;
    }
    let b = l.strip_suffix('.').or_else(|| l.strip_suffix(';')).unwrap_or(&l);
    let b2 = &l[..];
    matches!(b, "and" | "or" | "and/or") || matches!(b2, "and" | "or" | "and/or")
}
fn num_lead(t: &str, need_ws: bool) -> bool {
    let mut it = t.chars().peekable();
    while let Some(&c) = it.peek() {
        if is_space(c) {
            it.next();
        } else {
            break;
        }
    }
    if it.peek() == Some(&'(') {
        it.next();
    }
    let mut n = 0;
    while let Some(&c) = it.peek() {
        if c.is_ascii_digit() || crate::unitab::is_nd(c) {
            it.next();
            n += 1;
        } else {
            break;
        }
    }
    if n == 0 {
        return false;
    }
    match it.next() {
        Some('.') | Some(')') => {}
        _ => return false,
    }
    if need_ws {
        matches!(it.next(), Some(c) if is_space(c))
    } else {
        true
    }
}
fn text_of<'a>(ir: &'a Ir, b: NId) -> R<&'a str> {
    match ir.get(b, TEXT) {
        None | Some(Val::None) => Ok(""),
        Some(Val::Str(s)) => Ok(s),
        Some(Val::Bool(false)) => Ok(""),
        _ => bail("alpha: text type"),
    }
}
fn role_is_par(ir: &Ir, b: NId) -> R<bool> {
    match ir.get(b, ROLE) {
        None => Ok(true),
        Some(Val::Str(s)) => Ok(&**s == "paragraph"),
        Some(_) => Ok(false),
    }
}
fn t_is(ir: &Ir, b: NId, s: &str) -> bool {
    matches!(ir.get(b, T), Some(Val::Str(x)) if &**x == s)
}
fn plain(ir: &Ir, b: NId) -> R<bool> {
    Ok(t_is(ir, b, "p") && role_is_par(ir, b)? && !ir.gtruthy(b, LIST) && !strip(text_of(ir, b)?).is_empty())
}
pub fn alpha_list(ir: &mut Ir, blocks: LId) -> R<()> {
    let n = ir.list(blocks).len();
    let nodes_at = |ir: &Ir, i: usize| -> R<NId> { node(&ir.list(blocks)[i]) };
    let mut i = 0;
    while i < n {
        let b = nodes_at(ir, i)?;
        let m = if plain(ir, b)? { alpha_match(text_of(ir, b)?) } else { None };
        if m != Some('a') {
            i += 1;
            continue;
        }
        let mut run: Vec<Option<usize>> = vec![Some(i)];
        let mut j = i + 1;
        let mut want = 'b';
        while j < n {
            let c = nodes_at(ir, j)?;
            if t_is(ir, c, "break") {
                j += 1;
                continue;
            }
            let pl = plain(ir, c)?;
            if pl && and_or(strip(text_of(ir, c)?)) && j + 1 < n {
                j += 1;
                continue;
            }
            let mm = if pl { alpha_match(text_of(ir, c)?) } else { None };
            if mm == Some(want) {
                run.push(Some(j));
                want = (want as u8 + 1) as char;
                j += 1;
                continue;
            }
            break;
        }
        let mut k = i as isize - 1;
        while k >= 0 && t_is(ir, nodes_at(ir, k as usize)?, "break") {
            k -= 1;
        }
        let mut lead: Option<i64> = None;
        if k >= 0 {
            let pv = nodes_at(ir, k as usize)?;
            if t_is(ir, pv, "p") {
                let pt = strip(text_of(ir, pv)?);
                if ir.gtruthy(pv, LIST) {
                    let l = ir.req_node(pv, LIST)?;
                    lead = Some(ir.int_or(l, LEVEL, 0)? + 1);
                } else if role_is_par(ir, pv)? && (pt.ends_with(':') || pt.ends_with(',') || num_lead(pt, true)) {
                    lead = Some(if num_lead(pt, false) { 1 } else { 0 });
                }
            }
        }
        if run.len() == 1 {
            let mut k2 = j;
            while k2 < n && t_is(ir, nodes_at(ir, k2)?, "break") {
                k2 += 1;
            }
            if k2 < n {
                let nb = nodes_at(ir, k2)?;
                if t_is(ir, nb, "p") && ir.gtruthy(nb, LIST) && alpha_match(text_of(ir, nb)?) == Some('b') {
                    let l = ir.req_node(nb, LIST)?;
                    lead = Some(ir.int_or(l, LEVEL, 0)?);
                    run.push(None);
                }
            }
        }
        if run.len() >= 2 && lead.is_some() {
            let lv = lead.unwrap();
            for x in run.into_iter().flatten() {
                let old = nodes_at(ir, x)?;
                let nn = ir.dict_copy(old);
                let ln = ir.new_node(vec![(LEVEL, Val::Int(lv)), (ORDERED, Val::Bool(false)), (MARKER, vstr("-"))]);
                ir.set(nn, LIST, Val::Node(ln));
                ir.list_set(blocks, x, Val::Node(nn));
            }
        }
        i = j.max(i + 1);
    }
    Ok(())
}

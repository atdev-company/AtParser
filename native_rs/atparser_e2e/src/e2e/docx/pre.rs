// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use super::rxp;
use crate::structure::re::Mode;
use crate::tir::api::{list_id, node};
use crate::tir::fam_tables::body_style;
use crate::tir::ir::*;
use crate::tir::sym::*;
use super::bail_s;
use crate::util::{is_space, strip, R};
use crate::tir::api::Cx;
use std::rc::Rc;

pub fn text_of(ir: &Ir, n: NId) -> R<Rc<str>> {
    match ir.get(n, TEXT) {
        None | Some(Val::None) => Ok(Rc::from("")),
        Some(Val::Str(s)) => Ok(s.clone()),
        Some(v) => {
            if ir.truthy(v) {
                bail_s("text not str")
            } else {
                Ok(Rc::from(""))
            }
        }
    }
}
fn t_is(ir: &Ir, n: NId, s: &str) -> R<bool> {
    match ir.get(n, T) {
        Some(Val::Str(x)) => Ok(&**x == s),
        Some(Val::None) | None => bail_s("t missing"),
        Some(_) => bail_s("t type"),
    }
}
fn t_get_is(ir: &Ir, n: NId, s: &str) -> R<bool> {
    match ir.get(n, T) {
        Some(Val::Str(x)) => Ok(&**x == s),
        None | Some(Val::None) => Ok(false),
        Some(_) => bail_s("t type"),
    }
}
fn replace_list(ir: &mut Ir, l: LId, v: Vec<Val>) {
    ir.touch_list(l);
    ir.lists[l as usize].v = v;
}

pub fn expand_captions(ir: &mut Ir, bl: LId) -> R<LId> {
    let items = ir.list(bl).clone();
    let mut out: Vec<Val> = Vec::with_capacity(items.len());
    for v in items.iter() {
        let b = node(v)?;
        let is_cap_t = {
            let t = match ir.get(b, T) {
                Some(Val::Str(x)) => x.clone(),
                _ => return bail_s("expand t"),
            };
            &*t == "table" || &*t == "figure" || &*t == "box"
        };
        let cap = if is_cap_t { ir.pop(b, CAPTION) } else { None };
        if t_is(ir, b, "table")? {
            let rows = ir.req_list(b, ROWS)?;
            for row in ir.list(rows).clone() {
                let rl = list_id(&row)?;
                for c in ir.list(rl).clone() {
                    let cn = node(&c)?;
                    let kids = ir.req_list(cn, KIDS)?;
                    let nk = expand_captions(ir, kids)?;
                    ir.set(cn, KIDS, Val::List(nk));
                }
            }
        } else if t_is(ir, b, "box")? {
            let kids = ir.req_list(b, KIDS)?;
            let nk = expand_captions(ir, kids)?;
            ir.set(b, KIDS, Val::List(nk));
        }
        let cap = match cap {
            None => None,
            Some(c) => {
                if ir.truthy(&c) {
                    Some(c)
                } else {
                    None
                }
            }
        };
        match cap {
            Some(c) => {
                let (text, top) = match &c {
                    Val::Node(cn) => {
                        let tx = match ir.get(*cn, TEXT) {
                            Some(x) => x.clone(),
                            None => return bail_s("cap text"),
                        };
                        let top = matches!(ir.get(*cn, sym("side")), Some(Val::Str(s)) if &**s == "TOP");
                        (tx, top)
                    }
                    Val::Str(_) => (c.clone(), false),
                    _ => return bail_s("cap type"),
                };
                let page = ir.get(b, PAGE).cloned().unwrap_or(Val::None);
                let style = ir.new_node(vec![]);
                let cb = ir.new_node(vec![(T, vstr("p")), (TEXT, text), (ROLE, vstr("caption")), (STYLE, Val::Node(style)), (PAGE, page)]);
                if top {
                    out.push(Val::Node(cb));
                    out.push(v.clone());
                } else {
                    out.push(v.clone());
                    out.push(Val::Node(cb));
                }
            }
            None => out.push(v.clone()),
        }
    }
    Ok(ir.new_list(out))
}

pub fn propagate_page(ir: &mut Ir, bl: LId, page: Val) -> R<()> {
    let mut page = page;
    for v in ir.list(bl).clone() {
        let b = node(&v)?;
        match ir.get(b, PAGE) {
            Some(Val::None) | None => ir.set(b, PAGE, page.clone()),
            _ => {}
        }
        page = ir.get(b, PAGE).cloned().unwrap_or(Val::None);
        if t_is(ir, b, "table")? {
            let rows = ir.req_list(b, ROWS)?;
            for row in ir.list(rows).clone() {
                let rl = list_id(&row)?;
                for c in ir.list(rl).clone() {
                    let cn = node(&c)?;
                    let kids = ir.req_list(cn, KIDS)?;
                    propagate_page(ir, kids, page.clone())?;
                }
            }
        } else if t_is(ir, b, "box")? {
            let kids = ir.req_list(b, KIDS)?;
            propagate_page(ir, kids, page.clone())?;
        }
    }
    Ok(())
}

fn plain_p(ir: &Ir, b: NId) -> R<bool> {
    if !t_get_is(ir, b, "p")? {
        return Ok(false);
    }
    match ir.get(b, ROLE) {
        None => {}
        Some(Val::Str(r)) if &**r == "paragraph" => {}
        Some(Val::Str(_)) => return Ok(false),
        Some(_) => return bail_s("role type"),
    }
    if ir.gtruthy(b, LIST) {
        return Ok(false);
    }
    Ok(!strip(&text_of(ir, b)?).is_empty())
}
fn alpha_match(ir: &Ir, b: NId) -> R<Option<char>> {
    let t = text_of(ir, b)?;
    let chars: Vec<char> = t.chars().collect();
    let re = rxp::get(rxp::ALPHA)?;
    match rxp::exec(&re, &chars, 0, Mode::Match)? {
        Some(c) => Ok(rxp::grp(&chars, &c, 1).and_then(|s| s.chars().next())),
        None => Ok(None),
    }
}
fn is_match(pat: usize, s: &str, mode: Mode) -> R<bool> {
    let chars: Vec<char> = s.chars().collect();
    let re = rxp::get(pat)?;
    Ok(rxp::exec(&re, &chars, 0, mode)?.is_some())
}
pub fn alpha_list(ir: &mut Ir, bl: LId) -> R<()> {
    let n = ir.list(bl).len();
    let get = |ir: &Ir, i: usize| -> R<NId> { node(&ir.list(bl)[i]) };
    let mut i = 0usize;
    while i < n {
        let b = get(ir, i)?;
        let m = if plain_p(ir, b)? { alpha_match(ir, b)? } else { None };
        if m != Some('a') {
            i += 1;
            continue;
        }
        let mut run: Vec<Option<usize>> = vec![Some(i)];
        let mut j = i + 1;
        let mut want = 'b';
        while j < n {
            let c = get(ir, j)?;
            if t_get_is(ir, c, "break")? {
                j += 1;
                continue;
            }
            let pc = plain_p(ir, c)?;
            if pc && j + 1 < n && is_match(rxp::AND_OR, strip(&text_of(ir, c)?), Mode::Full)? {
                j += 1;
                continue;
            }
            let mm = if pc { alpha_match(ir, c)? } else { None };
            if mm == Some(want) {
                run.push(Some(j));
                want = char::from_u32(want as u32 + 1).ok_or_else(|| crate::util::Bail("chr".into()))?;
                j += 1;
                continue;
            }
            break;
        }
        let mut k = i as i64 - 1;
        while k >= 0 && t_get_is(ir, get(ir, k as usize)?, "break")? {
            k -= 1;
        }
        let mut lead: Option<i64> = None;
        if k >= 0 {
            let pv = get(ir, k as usize)?;
            if t_get_is(ir, pv, "p")? {
                let pt = strip(&text_of(ir, pv)?).to_string();
                if ir.gtruthy(pv, LIST) {
                    let l = match ir.get(pv, LIST) {
                        Some(Val::Node(l)) => *l,
                        _ => return bail_s("list type"),
                    };
                    lead = Some(ir.int_or(l, LEVEL, 0)? + 1);
                } else {
                    let role_par = match ir.get(pv, ROLE) {
                        None => true,
                        Some(Val::Str(r)) => &**r == "paragraph",
                        Some(_) => return bail_s("role type"),
                    };
                    if role_par && (is_match(rxp::LEADIN, &pt, Mode::Search)? || is_match(rxp::NUMLEAD, &pt, Mode::Match)?) {
                        lead = Some(if is_match(rxp::NUMLEAD2, &pt, Mode::Match)? { 1 } else { 0 });
                    }
                }
            }
        }
        if run.len() == 1 {
            let mut k2 = j;
            while k2 < n && t_get_is(ir, get(ir, k2)?, "break")? {
                k2 += 1;
            }
            if k2 < n {
                let nb = get(ir, k2)?;
                if t_get_is(ir, nb, "p")? && ir.gtruthy(nb, LIST) && alpha_match(ir, nb)? == Some('b') {
                    let l = match ir.get(nb, LIST) {
                        Some(Val::Node(l)) => *l,
                        _ => return bail_s("list type"),
                    };
                    lead = Some(ir.int_or(l, LEVEL, 0)?);
                    run.push(None);
                }
            }
        }
        if run.len() >= 2 && lead.is_some() {
            let lead = lead.unwrap();
            for x in run.iter().flatten() {
                let old = get(ir, *x)?;
                let nn = ir.dict_copy(old);
                let ln = ir.new_node(vec![(LEVEL, Val::Int(lead)), (ORDERED, Val::Bool(false)), (MARKER, vstr("-"))]);
                ir.set(nn, LIST, Val::Node(ln));
                ir.list_set(bl, *x, Val::Node(nn));
            }
        }
        i = std::cmp::max(j, i + 1);
    }
    Ok(())
}

const SUP_A: char = '\u{fff9}';
const USUP: &str = "\u{2070}\u{b9}\u{b2}\u{b3}\u{2074}\u{2075}\u{2076}\u{2077}\u{2078}\u{2079}";
fn usup_val(c: char) -> Option<u32> {
    USUP.chars().position(|x| x == c).map(|p| p as u32)
}
fn is_usup(c: char) -> bool {
    usup_val(c).is_some()
}
fn int_of(s: &str) -> R<i64> {
    if s.is_empty() || !s.chars().all(|c| c.is_ascii_digit()) {
        return bail_s("non-ascii digits");
    }
    s.parse::<i64>().map_err(|_| crate::util::Bail("int".into()))
}
fn int_usup(s: &str) -> R<i64> {
    let mut n = 0i64;
    for c in s.chars() {
        n = n * 10 + usup_val(c).ok_or_else(|| crate::util::Bail("usup".into()))? as i64;
    }
    Ok(n)
}
fn unit_sup(t: &[char], pos: usize, g: &str) -> bool {
    pos > 0 && (t[pos - 1] == 'm' || t[pos - 1] == 'M') && (g == "\u{b2}" || g == "\u{b3}" || g == "\u{b2}\u{b3}")
}

fn paras_in_order(ir: &Ir, bl: LId, in_tab: bool, out: &mut Vec<(NId, bool)>) -> R<()> {
    for v in ir.list(bl) {
        let b = node(v)?;
        if t_get_is(ir, b, "p")? {
            out.push((b, in_tab));
        } else if t_get_is(ir, b, "box")? {
            if let Some(k) = kids_of(ir, b)? {
                paras_in_order(ir, k, in_tab, out)?;
            }
        } else if t_get_is(ir, b, "table")? {
            match ir.get(b, ROWS) {
                None => {}
                Some(Val::List(rows)) => {
                    for row in ir.list(*rows) {
                        let rl = list_id(row)?;
                        for c in ir.list(rl) {
                            let cn = node(c)?;
                            if let Some(k) = kids_of(ir, cn)? {
                                paras_in_order(ir, k, true, out)?;
                            }
                        }
                    }
                }
                Some(_) => return bail_s("rows type"),
            }
        }
    }
    Ok(())
}
fn kids_of(ir: &Ir, n: NId) -> R<Option<LId>> {
    match ir.get(n, KIDS) {
        None => Ok(None),
        Some(Val::List(l)) => Ok(Some(*l)),
        Some(_) => bail_s("kids type"),
    }
}

fn has_char_val(ir: &Ir, v: &Val, ch: char, depth: usize) -> R<bool> {
    if depth > 200 {
        return bail_s("depth");
    }
    Ok(match v {
        Val::Str(s) => s.contains(ch),
        Val::Tuple(t) => {
            for x in t.iter() {
                if has_char_val(ir, x, ch, depth + 1)? {
                    return Ok(true);
                }
            }
            false
        }
        Val::List(l) => {
            for x in ir.list(*l) {
                if has_char_val(ir, x, ch, depth + 1)? {
                    return Ok(true);
                }
            }
            false
        }
        Val::Node(n) => {
            for (_, x) in &ir.nodes[*n as usize].items {
                if has_char_val(ir, x, ch, depth + 1)? {
                    return Ok(true);
                }
            }
            false
        }
        _ => false,
    })
}
fn plain_str(s: &str) -> R<String> {
    if !s.contains(SUP_A) {
        return Ok(s.to_string());
    }
    let chars: Vec<char> = s.chars().collect();
    let re = rxp::get(rxp::SUP)?;
    let ms = rxp::finditer(&re, &chars)?;
    let mut out = String::new();
    let mut last = 0usize;
    for c in ms {
        out.extend(&chars[last..c[0] as usize]);
        out.push_str(&rxp::grp(&chars, &c, 1).unwrap_or_default());
        out.push_str(&rxp::grp(&chars, &c, 2).unwrap_or_default());
        last = c[1] as usize;
    }
    out.extend(&chars[last..]);
    Ok(out)
}
fn walk_strings(ir: &mut Ir, v: &Val, depth: usize) -> R<()> {
    if depth > 200 {
        return bail_s("depth");
    }
    match v {
        Val::Node(n) => {
            let items = ir.nodes[*n as usize].items.clone();
            for (k, x) in items {
                match &x {
                    Val::Str(s) => {
                        if s.contains(SUP_A) {
                            let p = plain_str(s)?;
                            ir.set(*n, k, vstr(&p));
                        }
                    }
                    Val::Node(_) | Val::List(_) => walk_strings(ir, &x, depth + 1)?,
                    Val::Tuple(t) => {
                        if has_char_val(ir, &x, SUP_A, 0)? {
                            let nt = walk_tuple(ir, t)?;
                            ir.set(*n, k, nt);
                        }
                    }
                    _ => {}
                }
            }
        }
        Val::List(l) => {
            let items = ir.list(*l).clone();
            for (i, x) in items.iter().enumerate() {
                match x {
                    Val::Str(s) => {
                        if s.contains(SUP_A) {
                            let p = plain_str(s)?;
                            ir.list_set(*l, i, vstr(&p));
                        }
                    }
                    Val::Node(_) | Val::List(_) => walk_strings(ir, x, depth + 1)?,
                    Val::Tuple(t) => {
                        if has_char_val(ir, x, SUP_A, 0)? {
                            let nt = walk_tuple(ir, t)?;
                            ir.list_set(*l, i, nt);
                        }
                    }
                    _ => {}
                }
            }
        }
        _ => {}
    }
    Ok(())
}
fn walk_tuple(ir: &mut Ir, t: &Rc<Vec<Val>>) -> R<Val> {
    let mut o = Vec::with_capacity(t.len());
    for x in t.iter() {
        o.push(match x {
            Val::Str(s) => vstr(&plain_str(s)?),
            Val::Tuple(tt) => walk_tuple(ir, tt)?,
            Val::Node(_) | Val::List(_) => {
                walk_strings(ir, x, 1)?;
                x.clone()
            }
            _ => x.clone(),
        });
    }
    Ok(Val::Tuple(Rc::new(o)))
}

fn lift_table_notes(ir: &mut Ir, bl: LId) -> R<Vec<Val>> {
    let items = ir.list(bl).clone();
    let mut out: Vec<Val> = Vec::with_capacity(items.len());
    for v in items.iter() {
        let b = node(v)?;
        out.push(v.clone());
        if t_get_is(ir, b, "box")? {
            let k = match ir.get(b, KIDS) {
                None => ir.new_list(vec![]),
                Some(Val::List(l)) => *l,
                Some(_) => return bail_s("kids type"),
            };
            let nk = lift_table_notes(ir, k)?;
            let nl = ir.new_list(nk);
            ir.set(b, KIDS, Val::List(nl));
            continue;
        }
        if !t_get_is(ir, b, "table")? {
            continue;
        }
        let rows = match ir.get(b, ROWS) {
            None => ir.new_list(vec![]),
            Some(Val::List(l)) => *l,
            Some(_) => return bail_s("rows type"),
        };
        if ir.list(rows).len() < 2 {
            continue;
        }
        for row in ir.list(rows).clone() {
            let rl = list_id(&row)?;
            for c in ir.list(rl).clone() {
                let cn = node(&c)?;
                let k = match ir.get(cn, KIDS) {
                    None => ir.new_list(vec![]),
                    Some(Val::List(l)) => *l,
                    Some(_) => return bail_s("kids type"),
                };
                let nk = lift_table_notes(ir, k)?;
                let nl = ir.new_list(nk);
                ir.set(cn, KIDS, Val::List(nl));
            }
        }
        let rows_v = ir.list(rows).clone();
        let last = list_id(rows_v.last().unwrap())?;
        if ir.list(last).len() != 1 {
            continue;
        }
        let c = node(&ir.list(last)[0].clone())?;
        let nc: i64 = match ir.get(b, NCOLS) {
            Some(Val::Int(i)) if *i != 0 => *i,
            None | Some(Val::None) | Some(Val::Int(_)) => {
                let mut m: Option<i64> = None;
                for row in rows_v.iter() {
                    let rl = list_id(row)?;
                    for x in ir.list(rl) {
                        let xn = node(x)?;
                        let v = ir.req_int(xn, C)? + ir.int_or(xn, CS, 1)?;
                        m = Some(m.map_or(v, |o| o.max(v)));
                    }
                }
                m.unwrap_or(1)
            }
            Some(_) => return bail_s("ncols type"),
        };
        let lr = ir.int_or(c, R, rows_v.len() as i64 - 1)?;
        let ckids = match ir.get(c, KIDS) {
            Some(Val::List(l)) => Some(*l),
            None | Some(Val::None) => None,
            Some(_) => return bail_s("kids type"),
        };
        if ir.int_or(c, CS, 1)? < nc {
            continue;
        }
        let ckids = match ckids {
            Some(k) if !ir.list(k).is_empty() => k,
            _ => continue,
        };
        let mut notp = false;
        for k in ir.list(ckids) {
            if !t_get_is(ir, node(k)?, "p")? {
                notp = true;
            }
        }
        if notp {
            continue;
        }
        let mut cross = false;
        for row in rows_v[..rows_v.len() - 1].iter() {
            let rl = list_id(row)?;
            for x in ir.list(rl) {
                let xn = node(x)?;
                if ir.int_or(xn, R, 0)? + ir.int_or(xn, RS, 1)? > lr {
                    cross = true;
                }
            }
        }
        if cross {
            continue;
        }
        let mut refs: Vec<i64> = vec![];
        let re = rxp::get(rxp::SUP)?;
        for row in rows_v[..rows_v.len() - 1].iter() {
            let rl = list_id(row)?;
            for x in ir.list(rl).clone() {
                let xn = node(&x)?;
                let mut ps = vec![];
                if let Some(k) = kids_of(ir, xn)? {
                    paras_in_order(ir, k, false, &mut ps)?;
                }
                for (k, _) in ps {
                    let t = text_of(ir, k)?;
                    let chars: Vec<char> = t.chars().collect();
                    for m in rxp::finditer(&re, &chars)? {
                        let s = m[0] as usize;
                        if s > 0 && !is_space(chars[s - 1]) {
                            refs.push(int_of(&rxp::grp(&chars, &m, 1).unwrap())?);
                        }
                    }
                }
            }
        }
        let note = rxp::get(rxp::NOTE)?;
        let mut nhits = 0usize;
        for k in ir.list(ckids) {
            let kn = node(k)?;
            let t = text_of(ir, kn)?;
            let chars: Vec<char> = t.chars().collect();
            if let Some(m) = rxp::exec(&note, &chars, 0, Mode::Match)? {
                if rxp::grp(&chars, &m, 2).is_none() {
                    let mut val = None;
                    for g in [1usize, 3, 4, 5, 6] {
                        if let Some(s) = rxp::grp(&chars, &m, g) {
                            if !s.is_empty() {
                                val = Some(int_of(&s)?);
                                break;
                            }
                        }
                    }
                    match val {
                        Some(n) => {
                            if refs.contains(&n) {
                                nhits += 1;
                            }
                        }
                        None => return bail_s("note groups"),
                    }
                }
            }
        }
        if nhits == 0 {
            continue;
        }
        let nrows: Vec<Val> = rows_v[..rows_v.len() - 1].to_vec();
        let nr = ir.new_list(nrows);
        ir.set(b, ROWS, Val::List(nr));
        let page = ir.get(b, PAGE).cloned().unwrap_or(Val::None);
        for k in ir.list(ckids).clone() {
            let kn = node(&k)?;
            let nk = ir.dict_copy(kn);
            ir.set(nk, sym("_tabnote"), Val::Bool(true));
            if !page.is_none() {
                ir.setdefault(nk, PAGE, page.clone());
            }
            out.push(Val::Node(nk));
        }
    }
    Ok(out)
}

fn size_of(ir: &Ir, b: NId, dflt: f64) -> R<f64> {
    match ir.get(b, STYLE) {
        None | Some(Val::None) => Ok(dflt),
        Some(Val::Node(s)) => match ir.get(*s, SIZE) {
            None => Ok(dflt),
            Some(Val::Int(i)) => Ok(*i as f64),
            Some(Val::Float(f)) if !f.is_nan() => Ok(*f),
            Some(_) => bail_s("size type"),
        },
        Some(v) => {
            if ir.truthy(v) {
                bail_s("style type")
            } else {
                Ok(dflt)
            }
        }
    }
}

pub fn resolve_pseudofn(cx: &mut Cx, bl: LId, tabfn: bool) -> R<()> {
    if tabfn {
        let nv = lift_table_notes(&mut cx.ir, bl)?;
        replace_list(&mut cx.ir, bl, nv);
    }
    let mut seq: Vec<(NId, bool)> = vec![];
    paras_in_order(&cx.ir, bl, false, &mut seq)?;
    let mut any = false;
    for (b, _) in &seq {
        let t = text_of(&cx.ir, *b)?;
        if t.contains(SUP_A) || t.chars().any(is_usup) {
            any = true;
            break;
        }
    }
    if !any {
        if has_char_val(&cx.ir, &Val::List(bl), SUP_A, 0)? {
            walk_strings(&mut cx.ir, &Val::List(bl), 0)?;
        }
        return Ok(());
    }
    let body_sz = body_style(cx, bl)?.0;
    let ir = &mut cx.ir;
    let sup_re = rxp::get(rxp::SUP)?;
    let uref_re = rxp::get(rxp::UREF)?;
    let note_re = rxp::get(rxp::NOTE)?;
    let mut texts: Vec<Vec<char>> = Vec::with_capacity(seq.len());
    for (b, _) in &seq {
        texts.push(text_of(ir, *b)?.chars().collect());
    }
    let mut refs: std::collections::HashMap<i64, Vec<(usize, String)>> = Default::default();
    for (k, t) in texts.iter().enumerate() {
        for m in rxp::finditer(&sup_re, t)? {
            let s = m[0] as usize;
            if s > 0 && !is_space(t[s - 1]) {
                refs.entry(int_of(&rxp::grp(t, &m, 1).unwrap())?).or_default().push((k, rxp::grp(t, &m, 2).unwrap_or_default()));
            }
        }
        for m in rxp::finditer(&uref_re, t)? {
            let g1 = rxp::grp(t, &m, 1).unwrap();
            if !unit_sup(t, m[0] as usize, &g1) {
                refs.entry(int_usup(&g1)?).or_default().push((k, String::new()));
            }
        }
    }
    let mut cand: Vec<(NId, i64, String, char, bool)> = vec![];
    let mut used_refs: std::collections::HashSet<(usize, i64)> = Default::default();
    for (k, (b, in_tab)) in seq.iter().enumerate() {
        if *in_tab {
            continue;
        }
        match ir.get(*b, ROLE) {
            None => {}
            Some(Val::Str(r)) if &**r == "paragraph" => {}
            Some(Val::Str(_)) => continue,
            Some(_) => return bail_s("role type"),
        }
        if ir.gtruthy(*b, OUTLINE) {
            continue;
        }
        let t = &texts[k];
        let m = match rxp::exec(&note_re, t, 0, Mode::Match)? {
            Some(m) => m,
            None => continue,
        };
        let gu = rxp::grp(t, &m, 2);
        let gs = rxp::grp(t, &m, 1);
        let sup = gs.is_some() && !gs.as_ref().unwrap().is_empty() || gu.is_some() && !gu.as_ref().unwrap().is_empty();
        let gname: char;
        let n: i64;
        if gu.as_ref().map_or(false, |s| !s.is_empty()) {
            gname = 'u';
            n = int_usup(gu.as_ref().unwrap())?;
        } else {
            let mut found = None;
            for (ch, gi) in [('s', 1usize), ('p', 3), ('b', 4), ('r', 5), ('d', 6)] {
                if let Some(s) = rxp::grp(t, &m, gi) {
                    if !s.is_empty() {
                        found = Some((ch, s));
                        break;
                    }
                }
            }
            match found {
                Some((ch, s)) => {
                    gname = ch;
                    n = int_of(&s)?;
                }
                None => return bail_s("note group"),
            }
        }
        let suf = if gname == 'r' { ")" } else { "" };
        let mut rf: Option<(usize, String)> = None;
        if let Some(lst) = refs.get(&n) {
            for r in lst {
                if r.0 < k && !used_refs.contains(&(r.0, n)) && (sup || r.1 == suf) {
                    rf = Some(r.clone());
                    break;
                }
            }
        }
        let rf = match rf {
            Some(r) => r,
            None => continue,
        };
        let sz = size_of(ir, *b, body_sz)?;
        let rsz = size_of(ir, seq[rf.0].0, body_sz)?;
        if !sup && sz > rsz + 0.01 {
            continue;
        }
        let tabnote = ir.gtruthy(*b, sym("_tabnote"));
        let strong = sup || sz < body_sz - 0.25 || sz < rsz - 0.25 || tabnote;
        if tabnote && sz > rsz + 0.01 {
            continue;
        }
        used_refs.insert((rf.0, n));
        let rest = rxp::grp(t, &m, 7).unwrap_or_default();
        cand.push((*b, n, rest, if sup { 's' } else { gname }, strong));
    }
    let kinds: std::collections::HashSet<char> = cand.iter().filter(|c| c.4).map(|c| c.3).collect();
    let mut notes: std::collections::HashMap<NId, (i64, String)> = Default::default();
    for (bid, n, rest, kind, strong) in cand.iter() {
        if *strong || kinds.contains(kind) {
            notes.insert(*bid, (*n, rest.clone()));
        }
    }
    let used: std::collections::HashSet<i64> = notes.values().map(|x| x.0).collect();
    for (b, _) in &seq {
        if let Some((n, rest)) = notes.get(b) {
            let txt = format!("[^{}]: {}", n, rest);
            ir.set(*b, TEXT, vstr(&txt));
            ir.set(*b, ROLE, vstr("footnote"));
            ir.pop(*b, LIST);
            ir.pop(*b, COLS);
        }
    }
    if !used.is_empty() {
        let sub_re = rxp::get(rxp::SUP_LB)?;
        for (b, _) in &seq {
            if notes.contains_key(b) {
                continue;
            }
            let t0 = text_of(ir, *b)?;
            let chars: Vec<char> = t0.chars().collect();
            let mut s1 = String::new();
            let mut last = 0usize;
            for m in rxp::finditer(&sub_re, &chars)? {
                s1.extend(&chars[last..m[0] as usize]);
                let g1 = rxp::grp(&chars, &m, 1).unwrap();
                let n = int_of(&g1)?;
                if used.contains(&n) {
                    s1.push_str(&format!("[^{}]", g1));
                } else {
                    s1.push_str(&g1);
                    s1.push_str(&rxp::grp(&chars, &m, 2).unwrap_or_default());
                }
                last = m[1] as usize;
            }
            s1.extend(&chars[last..]);
            let c2: Vec<char> = s1.chars().collect();
            let mut s2 = String::new();
            let mut last = 0usize;
            for m in rxp::finditer(&uref_re, &c2)? {
                s2.extend(&c2[last..m[0] as usize]);
                let g1 = rxp::grp(&c2, &m, 1).unwrap();
                let n = int_usup(&g1)?;
                if used.contains(&n) && !unit_sup(&c2, m[0] as usize, &g1) {
                    s2.push_str(&format!("[^{}]", n));
                } else {
                    s2.push_str(&g1);
                }
                last = m[1] as usize;
            }
            s2.extend(&c2[last..]);
            ir.set(*b, TEXT, vstr(&s2));
        }
    }
    if has_char_val(ir, &Val::List(bl), SUP_A, 0)? {
        walk_strings(ir, &Val::List(bl), 0)?;
    }
    Ok(())
}

// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use super::pats;
use crate::bail;
use crate::tir::api::node;
use crate::util::strip;
use crate::tir::ir::*;
use crate::tir::rx;
use crate::tir::sym::*;
use crate::util::{is_space, R};

fn tstr<'a>(ir: &'a Ir, b: NId) -> R<&'a str> {
    match ir.get(b, T) {
        Some(Val::Str(s)) => Ok(s),
        Some(_) => bail!("t type"),
        None => bail!("KeyError t"),
    }
}
fn text_or_empty<'a>(ir: &'a Ir, b: NId, k: Sym) -> R<&'a str> {
    match ir.get(b, k) {
        None | Some(Val::None) => Ok(""),
        Some(Val::Str(s)) => Ok(s),
        Some(v) if !ir.truthy(v) => Ok(""),
        Some(_) => bail!("text type"),
    }
}

pub fn expand_captions(ir: &mut Ir, bl: LId) -> R<LId> {
    let items: Vec<Val> = ir.list(bl).clone();
    let mut out: Vec<Val> = Vec::with_capacity(items.len());
    for v in items {
        let b = node(&v)?;
        let t = tstr(ir, b)?.to_string();
        let cap = if matches!(t.as_str(), "table" | "figure" | "box") { ir.pop(b, CAPTION).unwrap_or(Val::None) } else { Val::None };
        if t == "table" {
            let rows = ir.req_list(b, ROWS)?;
            for rv in ir.list(rows).clone() {
                let row = match rv {
                    Val::List(l) => l,
                    _ => bail!("row type"),
                };
                for cv in ir.list(row).clone() {
                    let c = node(&cv)?;
                    let k = ir.req_list(c, KIDS)?;
                    let nk = expand_captions(ir, k)?;
                    ir.set(c, KIDS, Val::List(nk));
                }
            }
        } else if t == "box" {
            let k = ir.req_list(b, KIDS)?;
            let nk = expand_captions(ir, k)?;
            ir.set(b, KIDS, Val::List(nk));
        }
        if ir.truthy(&cap) {
            let (text, side_top) = match &cap {
                Val::Node(cn) => (ir.req(*cn, TEXT)?.clone(), matches!(ir.get(*cn, sym("side")), Some(Val::Str(s)) if &**s == "TOP")),
                Val::Str(_) => (cap.clone(), false),
                _ => bail!("caption type"),
            };
            let style = ir.new_node(vec![]);
            let page = ir.get(b, PAGE).cloned().unwrap_or(Val::None);
            let cb = ir.new_node(vec![(T, vstr("p")), (TEXT, text), (ROLE, vstr("caption")), (STYLE, Val::Node(style)), (PAGE, page)]);
            if side_top {
                out.push(Val::Node(cb));
                out.push(v);
            } else {
                out.push(v);
                out.push(Val::Node(cb));
            }
        } else {
            out.push(v);
        }
    }
    Ok(ir.new_list(out))
}

pub fn propagate_page(ir: &mut Ir, bl: LId, mut page: Val) -> R<()> {
    for v in ir.list(bl).clone() {
        let b = node(&v)?;
        if matches!(ir.get(b, PAGE), None | Some(Val::None)) {
            ir.set(b, PAGE, page.clone());
        }
        page = ir.req(b, PAGE)?.clone();
        let t = tstr(ir, b)?.to_string();
        if t == "table" {
            let rows = ir.req_list(b, ROWS)?;
            for rv in ir.list(rows).clone() {
                let row = match rv {
                    Val::List(l) => l,
                    _ => bail!("row type"),
                };
                for cv in ir.list(row).clone() {
                    let c = node(&cv)?;
                    let k = ir.req_list(c, KIDS)?;
                    propagate_page(ir, k, page.clone())?;
                }
            }
        } else if t == "box" {
            let k = ir.req_list(b, KIDS)?;
            propagate_page(ir, k, page.clone())?;
        }
    }
    Ok(())
}

fn role_is_para(ir: &Ir, b: NId) -> bool {
    matches!(ir.get(b, ROLE), None) || matches!(ir.get(b, ROLE), Some(Val::Str(s)) if &**s == "paragraph")
}
fn plain(ir: &Ir, v: &Val) -> R<bool> {
    let b = node(v)?;
    if tstr(ir, b)? != "p" {
        return Ok(false);
    }
    Ok(role_is_para(ir, b) && !ir.gtruthy(b, LIST) && !strip(text_or_empty(ir, b, TEXT)?).is_empty())
}
fn alpha_letter(s: &str) -> R<Option<char>> {
    match rx::search(pats::ALPHA, s)? {
        Some(m) if m.start(0) == 0 => Ok(m.group(1).and_then(|g| g.chars().next())),
        _ => Ok(None),
    }
}
fn list_level(ir: &Ir, b: NId) -> R<i64> {
    let l = ir.req_node(b, LIST)?;
    match ir.get(l, LEVEL) {
        None => Ok(0),
        Some(Val::Int(i)) => Ok(*i),
        _ => bail!("level type"),
    }
}

pub fn alpha_list(ir: &mut Ir, bl: LId) -> R<()> {
    let n = ir.list(bl).len();
    let mut i = 0usize;
    while i < n {
        let bv = ir.list(bl)[i].clone();
        let b = node(&bv)?;
        let m = if plain(ir, &bv)? { alpha_letter(text_or_empty(ir, b, TEXT)?)? } else { None };
        if m != Some('a') {
            i += 1;
            continue;
        }
        let mut run: Vec<Option<usize>> = vec![Some(i)];
        let mut j = i + 1;
        let mut want = 'b';
        while j < n {
            let cv = ir.list(bl)[j].clone();
            let c = node(&cv)?;
            if tstr(ir, c)? == "break" {
                j += 1;
                continue;
            }
            let pl = plain(ir, &cv)?;
            if pl && rx::is_full(pats::AND_OR, strip(ir.req_str(c, TEXT)?))? && j + 1 < n {
                j += 1;
                continue;
            }
            let mm = if pl { alpha_letter(text_or_empty(ir, c, TEXT)?)? } else { None };
            if mm == Some(want) {
                run.push(Some(j));
                want = char::from_u32(want as u32 + 1).unwrap();
                j += 1;
                continue;
            }
            break;
        }
        let mut k: i64 = i as i64 - 1;
        while k >= 0 && tstr(ir, node(&ir.list(bl)[k as usize].clone())?)? == "break" {
            k -= 1;
        }
        let mut lead: Option<i64> = None;
        if k >= 0 {
            let pv = ir.list(bl)[k as usize].clone();
            let p = node(&pv)?;
            if tstr(ir, p)? == "p" {
                let pt = strip(text_or_empty(ir, p, TEXT)?).to_string();
                if ir.gtruthy(p, LIST) {
                    lead = Some(list_level(ir, p)? + 1);
                } else if role_is_para(ir, p) && (rx::is_search(pats::LEADIN1, &pt)? || rx::is_match(pats::LEADIN2, &pt)?) {
                    lead = Some(if rx::is_match(pats::LEADIN3, &pt)? { 1 } else { 0 });
                }
            }
        }
        if run.len() == 1 {
            let mut k2 = j;
            while k2 < n && tstr(ir, node(&ir.list(bl)[k2].clone())?)? == "break" {
                k2 += 1;
            }
            if k2 < n {
                let nb = node(&ir.list(bl)[k2].clone())?;
                if tstr(ir, nb)? == "p" && ir.gtruthy(nb, LIST) && alpha_letter(text_or_empty(ir, nb, TEXT)?)?.is_some() && alpha_letter(ir.req_str(nb, TEXT)?)? == Some('b') {
                    lead = Some(list_level(ir, nb)?);
                    run.push(None);
                }
            }
        }
        if run.len() >= 2 {
            if let Some(ld) = lead {
                for x in run.iter().flatten() {
                    let old = node(&ir.list(bl)[*x].clone())?;
                    let nn = ir.dict_copy(old);
                    let lst = ir.new_node(vec![(LEVEL, Val::Int(ld)), (ORDERED, Val::Bool(false)), (MARKER, vstr("-"))]);
                    ir.set(nn, LIST, Val::Node(lst));
                    ir.list_set(bl, *x, Val::Node(nn));
                }
            }
        }
        i = std::cmp::max(j, i + 1);
    }
    Ok(())
}

const SUP_A: char = '\u{fff9}';
fn has_char(ir: &Ir, v: &Val, ch: char, depth: u32) -> R<bool> {
    if depth > 300 {
        bail!("deep");
    }
    Ok(match v {
        Val::Str(s) => s.contains(ch),
        Val::Tuple(t) => {
            for x in t.iter() {
                if has_char(ir, x, ch, depth + 1)? {
                    return Ok(true);
                }
            }
            false
        }
        Val::List(l) => {
            for x in ir.list(*l) {
                if has_char(ir, x, ch, depth + 1)? {
                    return Ok(true);
                }
            }
            false
        }
        Val::Node(n) => {
            for (_, x) in &ir.nodes[*n as usize].items {
                if has_char(ir, x, ch, depth + 1)? {
                    return Ok(true);
                }
            }
            false
        }
        _ => false,
    })
}
const USUP: &[char] = &['\u{2070}', '\u{b9}', '\u{b2}', '\u{b3}', '\u{2074}', '\u{2075}', '\u{2076}', '\u{2077}', '\u{2078}', '\u{2079}'];
fn usup_in_paras(ir: &Ir, bl: LId, depth: u32) -> R<bool> {
    if depth > 300 {
        bail!("deep");
    }
    for v in ir.list(bl) {
        let b = node(v)?;
        match tstr(ir, b)? {
            "p" => {
                if text_or_empty(ir, b, TEXT)?.contains(USUP) {
                    return Ok(true);
                }
            }
            "box" => {
                if let Some(Val::List(k)) = ir.get(b, KIDS) {
                    if usup_in_paras(ir, *k, depth + 1)? {
                        return Ok(true);
                    }
                }
            }
            "table" => {
                if let Some(Val::List(rows)) = ir.get(b, ROWS) {
                    for rv in ir.list(*rows) {
                        if let Val::List(row) = rv {
                            for cv in ir.list(*row) {
                                let c = node(cv)?;
                                if let Some(Val::List(k)) = ir.get(c, KIDS) {
                                    if usup_in_paras(ir, *k, depth + 1)? {
                                        return Ok(true);
                                    }
                                }
                            }
                        }
                    }
                }
            }
            _ => {}
        }
    }
    Ok(false)
}
pub fn footnote_noop_proof(ir: &Ir, bl: LId, pseudofn: bool, markfn: bool) -> R<()> {
    if (pseudofn || markfn) && has_char(ir, &Val::List(bl), SUP_A, 0)? {
        bail!("footnote wrapper present");
    }
    if pseudofn && usup_in_paras(ir, bl, 0)? {
        bail!("superscript note digits present");
    }
    Ok(())
}

pub fn hangul_share(ir: &Ir, bl: LId) -> R<f64> {
    let (mut n, mut h) = (0i64, 0i64);
    let _ = h;
    fn is_h(c: char) -> bool {
        ('\u{ac00}'..='\u{d7a3}').contains(&c) || ('\u{3131}'..='\u{318e}').contains(&c)
    }
    fn walk(ir: &Ir, bl: LId, n: &mut i64, h: &mut i64, depth: u32) -> R<()> {
        if depth > 300 {
            bail!("deep");
        }
        for v in ir.list(bl) {
            let b = node(v)?;
            let t = ir.get(b, T);
            match t {
                Some(Val::Str(s)) if &**s == "box" => {
                    let k = match ir.get(b, KIDS) {
                        Some(Val::List(l)) => *l,
                        None => {
                            continue_after(ir, b, n, h)?;
                            if *n > 20000 {
                                return Ok(());
                            }
                            continue;
                        }
                        _ => bail!("box kids type"),
                    };
                    walk(ir, k, n, h, depth + 1)?;
                }
                Some(Val::Str(s)) if &**s == "table" => {
                    match ir.get(b, ROWS) {
                        None | Some(Val::None) => {}
                        Some(Val::List(rows)) => {
                            for rv in ir.list(*rows) {
                                let row = match rv {
                                    Val::List(l) => *l,
                                    _ => bail!("row type"),
                                };
                                for cv in ir.list(row) {
                                    if let Val::Node(c) = cv {
                                        let kids = ir.get(*c, KIDS);
                                        match kids {
                                            Some(Val::List(k)) if !ir.list(*k).is_empty() => walk(ir, *k, n, h, depth + 1)?,
                                            Some(v) if ir.truthy(v) => bail!("cell kids type"),
                                            _ => {
                                                let tx = match ir.get(*c, TEXT) {
                                                    None => "",
                                                    Some(Val::Str(s)) => s,
                                                    _ => bail!("cell text type"),
                                                };
                                                count_text(tx, n, h, is_h);
                                            }
                                        }
                                    }
                                }
                            }
                        }
                        Some(v) if !ir.truthy(v) => {}
                        _ => bail!("rows type"),
                    }
                }
                _ => {}
            }
            continue_after(ir, b, n, h)?;
            if *n > 20000 {
                return Ok(());
            }
        }
        Ok(())
    }
    fn count_text(t: &str, n: &mut i64, h: &mut i64, is_h: fn(char) -> bool) {
        for c in t.chars() {
            if c.is_ascii() {
                if c.is_ascii_alphabetic() {
                    *n += 1;
                }
                continue;
            }
            if crate::infer::is_alpha(c) {
                *n += 1;
            }
            if is_h(c) {
                *h += 1;
            }
        }
    }
    fn continue_after(ir: &Ir, b: NId, n: &mut i64, h: &mut i64) -> R<()> {
        let t = match ir.get(b, TEXT) {
            None | Some(Val::None) => return Ok(()),
            Some(Val::Str(s)) => s,
            Some(v) if !ir.truthy(v) => return Ok(()),
            _ => bail!("text type"),
        };
        for c in t.chars() {
            if c.is_ascii() {
                if c.is_ascii_alphabetic() {
                    *n += 1;
                }
                continue;
            }
            if crate::infer::is_alpha(c) {
                *n += 1;
            }
            if ('\u{ac00}'..='\u{d7a3}').contains(&c) || ('\u{3131}'..='\u{318e}').contains(&c) {
                *h += 1;
            }
        }
        Ok(())
    }
    walk(ir, bl, &mut n, &mut h, 0)?;
    Ok(if n != 0 { h as f64 / n as f64 } else { 0.0 })
}
#[allow(dead_code)]
fn _u() {
    let _ = is_space;
}

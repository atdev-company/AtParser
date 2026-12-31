// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use super::api::*;
use super::fam_f2b::is_heading_text;
use super::ir::*;
use super::p1_guess::{align, bold, is_p, page_eq, px, size, sub, text};
use super::p1_pats as P;
use super::rx::{self, Rx};
use super::rxdata::structure as S;
use super::sym::*;
use crate::util::{is_space, strip, Bail, R};
use std::cell::Cell;
use std::collections::{HashMap, HashSet};

thread_local! {
    pub static DECL: Cell<bool> = Cell::new(false);
}

fn m(i: usize, t: &str) -> R<bool> {
    rx::is_match(px(i), t)
}
fn f(i: usize, t: &str) -> R<bool> {
    rx::is_full(px(i), t)
}
fn se(i: usize, t: &str) -> R<bool> {
    rx::is_search(px(i), t)
}
pub fn sent_end(t: &str) -> R<bool> {
    rx::is_search(Rx(S::PATS, S::SENT_END), t)
}
fn sb(i: usize, t: &str, repl: &str) -> R<String> {
    super::ext_f2b::sub_const(px(i), t, repl)
}
fn lower(t: &str) -> R<String> {
    super::ext_f2b::py_lower(t)
}
fn role_of<'a>(ir: &'a Ir, b: NId) -> Option<&'a str> {
    match ir.get(b, ROLE) {
        None => Some("paragraph"),
        Some(Val::Str(s)) => Some(s),
        _ => None,
    }
}
fn t_of<'a>(ir: &'a Ir, b: NId) -> R<&'a str> {
    match ir.get(b, T) {
        Some(Val::Str(s)) => Ok(s),
        _ => bail("t type"),
    }
}
fn kids(ir: &Ir, b: NId, k: Sym) -> Option<LId> {
    match ir.get(b, k) {
        Some(Val::List(l)) => Some(*l),
        _ => None,
    }
}
fn nodes(ir: &Ir, l: LId) -> R<Vec<NId>> {
    ir.list(l).iter().map(node).collect()
}
fn authlv(ir: &Ir, b: NId) -> R<i64> {
    match ir.get(b, _AUTHLV) {
        Some(Val::Int(i)) => Ok(*i),
        _ => bail("_authlv type"),
    }
}
fn letters2(t: &str) -> R<bool> {
    se(P::TWOLET, t)
}

pub fn iter_paras(ir: &Ir, l: LId, out: &mut Vec<NId>) -> R<()> {
    for v in ir.list(l) {
        let b = node(v)?;
        match t_of(ir, b)? {
            "p" => out.push(b),
            "box" => iter_paras(ir, kids(ir, b, KIDS).ok_or_else(|| Bail("box kids".into()))?, out)?,
            "table" => {
                let Some(rows) = kids(ir, b, ROWS) else { return bail("table rows") };
                for r in ir.list(rows) {
                    let Val::List(r) = r else { return bail("row type") };
                    for c in ir.list(*r) {
                        iter_paras(ir, kids(ir, node(c)?, KIDS).ok_or_else(|| Bail("cell kids".into()))?, out)?;
                    }
                }
            }
            _ => {}
        }
    }
    Ok(())
}
pub fn declared_shaped(cx: &mut Cx, b: NId) -> R<bool> {
    let ir = &cx.ir;
    if !(is_p(ir, b)? && ir.gtruthy(b, _AUTHLV) && !ir.gtruthy(b, IN_CELL) && !ir.gtruthy(b, LIST) && !strip(text(ir, b)?).is_empty()) {
        return Ok(false);
    }
    let t = sb(P::LNWS, text(ir, b)?, " ")?;
    is_heading_text(cx, &t, 150, false)
}
fn decl_line(ir: &Ir, b: NId) -> R<bool> {
    let t = strip(text(ir, b)?);
    Ok(is_p(ir, b)? && ir.gtruthy(b, _AUTHLV) && role_of(ir, b) == Some("paragraph") && !ir.gtruthy(b, IN_CELL) && !ir.gtruthy(b, LIST)
        && !t.contains('\n') && t.chars().any(|c| c != '_' && crate::unitab2::is_w(c)) && !t.is_empty() && clen(t) <= if sent_end(t)? { 150 } else { 300 })
}
pub fn count_decl(cx: &mut Cx, blocks: LId, slides: bool) -> R<()> {
    let mut decl = false;
    if cx.hc.on_cfg("decl")? && !slides {
        let mut ps = vec![];
        iter_paras(&cx.ir, blocks, &mut ps)?;
        let mut n = 0;
        for &b in &ps {
            if declared_shaped(cx, b)? {
                n += 1;
                if n >= 2 {
                    break;
                }
            }
        }
        decl = n >= 2;
    }
    DECL.with(|d| d.set(decl));
    Ok(())
}
pub fn mark_decl(cx: &mut Cx, blocks: LId) -> R<()> {
    if DECL.with(|d| d.get()) {
        let mut ps = vec![];
        iter_paras(&cx.ir, blocks, &mut ps)?;
        for &b in &ps {
            if cx.ir.gtruthy(b, _AUTHLV) {
                cx.ir.set(b, sym("_decl"), Val::Bool(true));
            }
        }
    }
    Ok(())
}

type Family = Option<(&'static str, String)>;
thread_local! {
    static FAMILY: std::cell::RefCell<super::rx::FxMap<String, Family>> = Default::default();
}
/// Several passes ask about the same lines: each line of a document is worked out once.
pub fn family(t: &str) -> R<Family> {
    if let Some(x) = FAMILY.with(|c| c.borrow().get(t).cloned()) {
        return Ok(x);
    }
    let x = family_new(t)?;
    FAMILY.with(|c| c.borrow_mut().insert(t.to_string(), x.clone()));
    Ok(x)
}
pub fn forget_family() {
    FAMILY.with(|c| *c.borrow_mut() = Default::default());
}
fn family_new(t: &str) -> R<Family> {
    let t = sb(P::LR_REF, t, "")?;
    let t = strip(&t);
    if m(P::LR_ANNEX, t)? {
        return Ok(Some(("annex", "0".into())));
    }
    let sp = format!("{} ", t);
    if let Some(g) = rx::match_at_start(px(P::LR_DEC), &sp)? {
        if !m(P::YEAR, t)? && !m(P::ORD, t)? {
            let parts: Vec<String> = g.group(2).unwrap_or_default().split('.').filter(|x| !x.is_empty()).map(|x| x.to_string()).collect();
            let d = if parts.len() == 1 && parts[0] == "0" { 0 } else { parts.len() };
            return Ok(Some(("dec", d.to_string())));
        }
    }
    if let Some(g) = rx::match_at_start(px(P::LR_WORD), t)? {
        return Ok(Some(("w", lower(&g.group(1).unwrap_or_default())?)));
    }
    const NAMES: [&str; 7] = ["par", "rpar", "rom", "alpha", "low", "ko", "circ"];
    for (k, n) in NAMES.iter().enumerate() {
        if m(P::LR_FAM0 + k, t)? {
            return Ok(Some((n, "0".into())));
        }
    }
    if let Some(g) = rx::match_at_start(px(P::LR_GLYPH), t)? {
        let x = g.group(1).unwrap_or_default();
        let v = match x.as_str() {
            "<" | "\u{3008}" | "\u{300a}" | "\u{2329}" => "<".to_string(),
            "[" | "\u{3010}" => "[".to_string(),
            _ => x,
        };
        return Ok(Some(("g", v)));
    }
    Ok(None)
}
type Look = (i64, bool, bool, bool);
fn look_of(ir: &Ir, b: NId, body: f64, ul: bool) -> R<Look> {
    let st = sub(ir, b, STYLE)?;
    let mut sz = size(ir, b, body)?;
    if sz == 0.0 {
        sz = body;
    }
    let flag = |k: &str| st.map_or(false, |n| ir.gtruthy(n, sym(k)));
    let bold = flag("bold") && !(ul && flag("ulbold"));
    Ok(((sz * 2.0).round_ties_even() as i64, bold, flag("italic"), flag("underline")))
}
fn look(ir: &Ir, b: NId, body: f64) -> R<Look> {
    look_of(ir, b, body, false)
}
fn lrlook(ir: &Ir, b: NId, body: f64) -> R<Look> {
    look_of(ir, b, body, true)
}
fn lsz(l: Look) -> f64 {
    l.0 as f64 / 2.0
}
fn cols(t: &str) -> R<usize> {
    Ok(clen(t) + rx::findall_count(px(P::LR_WIDE), t)?)
}
pub fn prose(t: &str) -> R<bool> {
    let t = strip(t);
    let c = cols(t)?;
    Ok(c >= 150 || (c >= 60 && sent_end(t)?))
}
pub fn title_words(t: &str, strict: bool) -> R<bool> {
    let t = sb(P::LR_REF, t, "")?;
    let t = strip(&t);
    let n = clen(t);
    if !(2..=150).contains(&n) || t.contains('\n') || t.ends_with([':', '\u{ff1a}', ',', ';']) || sent_end(t)? || se(P::LR_ADDR, t)? || se(if strict { P::LR_LABELLED } else { P::LR_VALUE }, t)? {
        return Ok(false);
    }
    let alpha = t.chars().filter(|c| crate::pyuni::isalpha(c)).count();
    let digit = t.chars().filter(|c| crate::pyuni::isdigit(c)).count();
    let ends: String = t.chars().take(1).chain(t.chars().last()).collect();
    if !letters2(t)? || alpha <= digit || ((ends == "()" || ends == "[]") && !se(P::CLOSEBR, t)?) {
        return Ok(false);
    }
    let lowfirst = t.chars().next().map_or(false, |c| crate::pyuni::islower(c));
    if lowfirst && !m(P::LR_MARK, t)? {
        return Ok(false);
    }
    if !t.contains(' ') {
        let cut = match rx::search(px(P::LR_MARK), t)? {
            Some(x) => x.chars[..x.start(0) as usize].iter().chain(x.chars[x.end(0) as usize..].iter()).collect::<String>(),
            None => t.to_string(),
        };
        if se(P::LR_CODE, &cut)? {
            return Ok(false);
        }
    }
    Ok(!se(P::HYPH4, t)?)
}
pub fn title_block(cx: &mut Cx, cands: &[NId], seq: &[NId], body: f64) -> R<Vec<NId>> {
    let ir = &cx.ir;
    let is_title = sym("is_title");
    let decl: Vec<NId> = cands.iter().copied().filter(|&c| ir.gtruthy(c, _AUTHLV)).collect();
    if decl.is_empty() || cands.iter().any(|&c| ir.gtruthy(c, is_title)) {
        return Ok(vec![]);
    }
    let sz = |c: NId| -> R<f64> { size(ir, c, 0.0) };
    let mut lines = vec![];
    for &b in seq {
        if t_of(ir, b)? == "table" || (is_p(ir, b)? && !strip(text(ir, b)?).is_empty() && !matches!(role_of(ir, b), Some("header" | "footer" | "footnote"))) {
            lines.push(b);
        }
    }
    let pos: HashMap<NId, usize> = lines.iter().enumerate().map(|(n, &b)| (b, n)).collect();
    let mut start = lines.len();
    for (n, &b) in lines.iter().enumerate() {
        if t_of(ir, b)? == "table" || prose(text(ir, b)?)? {
            start = n;
            break;
        }
    }
    let mut lvmin = i64::MAX;
    for &c in &decl {
        lvmin = lvmin.min(authlv(ir, c)?);
    }
    let mut low = vec![];
    for &c in &decl {
        if authlv(ir, c)? == lvmin {
            low.push(c);
        }
    }
    if low.len() == 1 && low[0] == decl[0] && pos.get(&low[0]).copied().unwrap_or(0) <= start {
        return Ok(vec![]);
    }
    let mut free = vec![];
    for &c in cands {
        if !ir.gtruthy(c, _AUTHLV) && !ir.gtruthy(c, LIST) && !ir.gtruthy(c, IN_CELL) && pos.contains_key(&c) && sz(c)? >= 1.15 * body && !m(P::LR_CONTENTS, strip(text(ir, c)?))? {
            free.push(c);
        }
    }
    if free.is_empty() {
        return Ok(vec![]);
    }
    let mut big = f64::MIN;
    for &c in &free {
        big = big.max(sz(c)?);
    }
    let mut top = f64::MIN;
    for &c in &decl {
        top = top.max(sz(c)?);
    }
    let mut keep = vec![];
    for &c in &free {
        if sz(c)? >= big - 0.3 {
            keep.push(c);
        }
    }
    let mut free = keep;
    let n = pos[&free[0]];
    let k = lrlook(ir, free[0], body)?;
    while pos.get(free.last().ok_or_else(|| Bail("title_block empty".into()))?).copied() != Some(n + free.len() - 1) && !title_words(text(ir, *free.last().unwrap())?, false)? {
        free.pop();
    }
    if n >= start {
        return Ok(vec![]);
    }
    for (i, &c) in free.iter().enumerate() {
        if pos[&c] != n + i || lrlook(ir, c, body)? != k {
            return Ok(vec![]);
        }
    }
    let mut parts = vec![];
    for &c in &free {
        parts.push(strip(text(ir, c)?));
    }
    let t = parts.join(" ");
    if !(big >= 1.15 * top && big >= 1.3 * body) {
        let nx = lines.get(n + free.len()).copied();
        let mut declk = false;
        for &c in &decl {
            if lrlook(ir, c, body)? == k {
                declk = true;
                break;
            }
        }
        if n != 0 || declk || !title_words(&t, false)? {
            return Ok(vec![]);
        }
        let Some(nx) = nx else { return Ok(vec![]) };
        if ir.gtruthy(nx, _AUTHLV) && sz(nx)? - big >= 0.6 && family(text(ir, nx)?)?.is_none() {
            return Ok(vec![]);
        }
        for &b in &lines[free.len()..] {
            if is_p(ir, b)? && !ir.gtruthy(b, _AUTHLV) && text(ir, b)?.contains(t.as_str()) && clen(text(ir, b)?) >= clen(&t) + 10 {
                return Ok(vec![]);
            }
        }
    }
    Ok(if clen(&t) <= 150 && !sent_end(&t)? && letters2(&t)? { free } else { vec![] })
}
fn containers(ir: &Ir, l: LId, out: &mut Vec<LId>) -> R<()> {
    out.push(l);
    for v in ir.list(l) {
        let b = node(v)?;
        for k in [KIDS, sym("items")] {
            if let Some(x) = kids(ir, b, k) {
                containers(ir, x, out)?;
            }
        }
        if let Some(rows) = kids(ir, b, ROWS) {
            for r in ir.list(rows) {
                let Val::List(r) = r else { return bail("row type") };
                for c in ir.list(*r) {
                    if let Val::Node(c) = c {
                        if let Some(x) = kids(ir, *c, KIDS) {
                            containers(ir, x, out)?;
                        }
                    }
                }
            }
        }
    }
    Ok(())
}
enum Row {
    One(NId),
    Shape(Vec<NId>),
}
fn rows_of(ir: &Ir, l: LId) -> R<Vec<Row>> {
    let full = |b: NId| -> R<bool> { Ok(t_of(ir, b)? != "break" && (t_of(ir, b)? != "p" || !strip(text(ir, b)?).is_empty())) };
    let shp = |b: NId| ir.get(b, sym("_shp")).filter(|v| ir.truthy(v)).cloned();
    let mut out: Vec<Row> = vec![];
    for b in nodes(ir, l)? {
        if !full(b)? {
            continue;
        }
        if t_of(ir, b)? == "box" && ir.gtruthy(b, sym("shape")) {
            let mut r = vec![];
            for k in nodes(ir, kids(ir, b, KIDS).ok_or_else(|| Bail("box kids".into()))?)? {
                if full(k)? {
                    r.push(k);
                }
            }
            out.push(Row::Shape(r));
            continue;
        }
        match shp(b) {
            Some(s) => match out.last_mut() {
                Some(Row::Shape(r)) if r.last().map_or(false, |&x| shp(x).map_or(false, |y| ir.eq(&y, &s))) => r.push(b),
                _ => out.push(Row::Shape(vec![b])),
            },
            None => out.push(Row::One(b)),
        }
    }
    out.retain(|r| !matches!(r, Row::Shape(v) if v.is_empty()));
    Ok(out)
}
pub fn drawing_labels(cx: &mut Cx, blocks: LId, body: f64) -> R<Vec<NId>> {
    let ir = &cx.ir;
    let mut cs = vec![];
    containers(ir, blocks, &mut cs)?;
    let mut own: HashSet<(i64, bool)> = HashSet::new();
    for &l in &cs {
        for b in nodes(ir, l)? {
            if t_of(ir, b)? == "p" && ir.gtruthy(b, _AUTHLV) {
                let k = lrlook(ir, b, body)?;
                own.insert((k.0, k.1));
            }
        }
    }
    let lone = |r: &Row| -> R<bool> {
        Ok(match r {
            Row::Shape(v) if v.len() == 1 => t_of(ir, v[0])? == "p" && clen(strip(text(ir, v[0])?)) <= 60 && !ir.gtruthy(v[0], _AUTHLV),
            _ => false,
        })
    };
    let (mut found, mut begun, mut inside, mut outside) = (vec![], false, 0usize, 0usize);
    for &l in &cs {
        let rows = rows_of(ir, l)?;
        for (n, r) in rows.iter().enumerate() {
            match r {
                Row::Shape(v) => {
                    for &k in v {
                        inside += clen(text(ir, k)?);
                    }
                    if begun && lone(r)? {
                        let mut near = false;
                        if n > 0 && lone(&rows[n - 1])? {
                            near = true;
                        }
                        if n + 1 < rows.len() && lone(&rows[n + 1])? {
                            near = true;
                        }
                        if near {
                            let k = lrlook(ir, v[0], body)?;
                            if !(family(text(ir, v[0])?)?.is_some() && own.contains(&(k.0, k.1))) {
                                found.push(v[0]);
                            }
                        }
                    }
                }
                Row::One(b) => {
                    if t_of(ir, *b)? == "p" && l == blocks {
                        outside += clen(text(ir, *b)?);
                        begun = begun || ir.gtruthy(*b, _AUTHLV) || prose(text(ir, *b)?)?;
                    }
                }
            }
        }
    }
    Ok(if inside < outside { found } else { vec![] })
}

fn seq_of(ir: &Ir, l: LId, out: &mut Vec<NId>) -> R<()> {
    for b in nodes(ir, l)? {
        if t_of(ir, b)? == "box" {
            seq_of(ir, kids(ir, b, KIDS).ok_or_else(|| Bail("box kids".into()))?, out)?;
        } else {
            out.push(b);
        }
    }
    Ok(())
}
fn in_shape(ir: &Ir, b: NId) -> R<Option<Vec<NId>>> {
    if t_of(ir, b)? == "box" {
        let mut all = vec![];
        seq_of(ir, kids(ir, b, KIDS).ok_or_else(|| Bail("box kids".into()))?, &mut all)?;
        let mut out = vec![];
        for k in all {
            if t_of(ir, k)? != "figure" && (t_of(ir, k)? != "p" || !strip(text(ir, k)?).is_empty()) {
                out.push(k);
            }
        }
        return Ok(Some(out));
    }
    Ok(if t_of(ir, b)? == "p" && ir.gtruthy(b, sym("_shp")) { Some(vec![b]) } else { None })
}
fn box_ends(ir: &Ir, blocks: LId) -> R<HashSet<NId>> {
    let mut ks = vec![];
    for b in nodes(ir, blocks)? {
        if let Some(k) = in_shape(ir, b)? {
            if !k.is_empty() {
                ks.push(k);
            }
        }
    }
    let k_shp = sym("_shp");
    let mut out = HashSet::new();
    for (n, k) in ks.iter().enumerate() {
        let last = k[k.len() - 1];
        if t_of(ir, last)? != "p" {
            continue;
        }
        let same = ir.gtruthy(last, k_shp) && n + 1 < ks.len() && ir.get(ks[n + 1][0], k_shp).map_or(false, |v| ir.eq(v, ir.get(last, k_shp).unwrap()));
        if !same {
            out.insert(last);
        }
    }
    Ok(out)
}
fn drawing_ids(ir: &Ir, blocks: LId) -> R<HashSet<NId>> {
    let long = |k: NId| -> R<bool> { Ok(t_of(ir, k)? == "p" && clen(text(ir, k)?) >= 60) };
    let mut parts: Vec<(NId, Option<Vec<NId>>)> = vec![];
    for b in nodes(ir, blocks)? {
        if t_of(ir, b)? == "figure" || (t_of(ir, b)? == "p" && !(!strip(text(ir, b)?).is_empty() && matches!(role_of(ir, b), Some("paragraph" | "heading")))) {
            continue;
        }
        parts.push((b, in_shape(ir, b)?));
    }
    let (mut a, mut z) = (0, 0);
    for (b, ks) in &parts {
        match ks {
            Some(ks) => {
                for &k in ks {
                    a += long(k)? as i32;
                }
            }
            None => z += long(*b)? as i32,
        }
    }
    if a > z {
        return Ok(HashSet::new());
    }
    let mut out = HashSet::new();
    let mut run: Vec<(String, NId)> = vec![];
    let mut cover = 2i64;
    let close = |run: &mut Vec<(String, NId)>, out: &mut HashSet<NId>| {
        let keys: HashSet<&str> = run.iter().map(|x| x.0.as_str()).collect();
        if keys.len() >= 2 {
            out.extend(run.iter().map(|x| x.1));
        }
        run.clear();
    };
    for (n, (b, ks)) in parts.iter().enumerate() {
        let mut bad = ks.is_none();
        if let Some(ks) = ks {
            for &k in ks {
                if t_of(ir, k)? != "p" || long(k)? {
                    bad = true;
                    break;
                }
            }
        }
        if bad {
            close(&mut run, &mut out);
            if ks.is_none() {
                cover = if long(*b)? { 0 } else { (cover - ir.gtruthy(*b, _AUTHLV) as i64).max(0) };
            }
        } else if cover == 0 {
            let key = match ir.get(*b, sym("_shp")).filter(|v| ir.truthy(v)) {
                Some(Val::Int(i)) => format!("i{}", i),
                Some(Val::Str(s)) => format!("s{}", s),
                Some(_) => return bail("_shp type"),
                None => format!("n{}", n),
            };
            run.extend(ks.as_ref().unwrap().iter().map(|&k| (key.clone(), k)));
        }
    }
    close(&mut run, &mut out);
    Ok(out)
}

fn titleform(t: &str) -> R<bool> {
    let t = strip(t);
    let core = sb(P::DP_MARK, t, "")?;
    let n = rx::findall_count(px(P::NOTNUMALPHA), &core)?;
    let nonspace = core.chars().filter(|&c| !is_space(c)).count();
    if n < (if se(P::DP_CJK, &core)? { 2 } else { 3 }) || !letters2(&core)? || 2 * n < nonspace || t.contains('=') || t.contains('\t') || se(P::DP_CONTACT, t)? || f(P::DP_DATE, t)? {
        return Ok(false);
    }
    let low = core.chars().next().map_or(false, |c| crate::pyuni::islower(c));
    Ok(!(low || t.ends_with([',', ';', ':', '\u{ff1a}']) || f(P::DP_WRAPPED, t)?))
}
fn norm(t: &str) -> R<String> {
    let u = sb(P::DP_MARK, strip(t), "")?;
    lower(&u.chars().filter(|&c| crate::unitab2::is_w(c)).collect::<String>())
}
fn number(t: &str) -> R<Option<Vec<i64>>> {
    let t = strip(t);
    let Some(g) = rx::match_at_start(px(P::DP_NUM), t)? else { return Ok(None) };
    let mut out = vec![];
    for x in g.group(1).unwrap_or_default().split('.') {
        out.push(x.parse::<i64>().map_err(|_| Bail("number int".into()))?);
    }
    Ok(Some(out))
}
pub fn count_label(t: &str) -> R<bool> {
    m(P::TK_LABEL, t)
}
fn counted(t: &str) -> R<Option<String>> {
    match rx::match_at_start(px(P::TK_COUNTED), strip(t))? {
        Some(g) => Ok(Some(lower(&g.group(1).unwrap_or_default())?)),
        None => Ok(None),
    }
}
fn caps(t: &str) -> R<bool> {
    Ok(t.to_uppercase() == t && rx::findall_count(px(P::NOTNUMALPHA), t)? >= 4 && !se(P::DP_CJK, t)?)
}
fn dalign(ir: &Ir, b: NId) -> R<char> {
    let Some(p) = sub(ir, b, PINFO)? else { return Ok('L') };
    Ok(match ir.get(p, ALIGN) {
        Some(Val::Str(s)) => match &**s {
            "CENTER" => 'C',
            "RIGHT" | "END" => 'R',
            _ => 'L',
        },
        _ => 'L',
    })
}
pub fn sort_peers(cx: &mut Cx, cands: &[NId], seq: &[NId], body: f64, title: Option<NId>, heavy: bool, drawn: &HashSet<NId>, ends: &HashSet<NId>) -> R<HashSet<NId>> {
    let ir = &cx.ir;
    let is_title = sym("is_title");
    let tocl = sym("_tocl");
    let order: HashSet<NId> = seq.iter().copied().collect();
    let free: Vec<NId> = cands.iter().copied().filter(|&c| !ir.gtruthy(c, _AUTHLV) && !ir.gtruthy(c, is_title) && Some(c) != title && order.contains(&c)).collect();
    if free.is_empty() || !cands.iter().any(|&c| ir.gtruthy(c, _AUTHLV)) {
        return Ok(HashSet::new());
    }
    let blank = |b: NId| -> R<bool> { Ok(is_p(ir, b)? && strip(text(ir, b)?).is_empty()) };
    let mut full = vec![];
    for &b in seq {
        if !blank(b)? && role_of(ir, b) == Some("paragraph") && !ir.gtruthy(b, tocl) {
            full.push(b);
        }
    }
    let at: HashMap<NId, usize> = full.iter().enumerate().map(|(i, &b)| (b, i)).collect();
    let mut names: HashSet<String> = HashSet::new();
    for &c in cands {
        names.insert(norm(text(ir, c)?)?);
    }
    let mut first = None;
    for &b in &full {
        if t_of(ir, b)? == "p" {
            first = Some(b);
            break;
        }
    }
    let ids: HashSet<NId> = cands.iter().copied().collect();
    let mut front = 0;
    for (i, &b) in full.iter().enumerate() {
        if (t_of(ir, b)? != "p" && t_of(ir, b)? != "figure") || (ir.gtruthy(b, _AUTHLV) && ids.contains(&b)) || clen(text(ir, b)?) >= 150 {
            front = i;
            break;
        }
    }
    let mut biggest = 0.0f64;
    for &c in cands {
        biggest = biggest.max(lsz(look(ir, c, body)?));
    }
    let line = |b: NId| -> R<bool> {
        Ok(t_of(ir, b)? == "p" && !ir.gtruthy(b, _AUTHLV) && !ir.gtruthy(b, LIST) && clen(text(ir, b)?) <= 100 && titleform(text(ir, b)?)? && !se(P::DP_SENT, text(ir, b)?)?)
    };
    let like = |a: NId, c: NId| -> R<bool> { Ok(line(a)? && look(ir, a, body)? == look(ir, c, body)? && dalign(ir, a)? == dalign(ir, c)? && page_eq(ir, a, c)) };
    let (mut below, mut above): (HashMap<NId, Option<NId>>, HashMap<NId, Option<NId>>) = (HashMap::new(), HashMap::new());
    let mut last = None;
    for &b in seq.iter().rev() {
        below.insert(b, last);
        if !blank(b)? {
            last = Some(b);
        }
    }
    last = None;
    for &b in seq {
        above.insert(b, last);
        if !blank(b)? {
            last = Some(b);
        }
    }
    let paged = |c: NId| -> R<bool> {
        let mut no = vec![];
        for b in [above[&c], below[&c]] {
            let g = match b {
                Some(b) if t_of(ir, b)? == "p" && page_eq(ir, b, c) => {
                    let u = sb(P::DP_MARK, strip(text(ir, b)?), "")?;
                    rx::fullmatch(px(P::DP_PAGE_END), &u)?
                }
                _ => None,
            };
            let Some(g) = g else { return Ok(false) };
            no.push(g.group(2).unwrap_or_default().parse::<i64>().map_err(|_| Bail("page int".into()))?);
        }
        Ok(no[0] <= no[1])
    };
    let opens = |c: NId, n: Option<NId>| -> R<bool> {
        Ok(match n {
            Some(n) => page_eq(ir, n, c) && (!matches!(t_of(ir, n)?, "p" | "figure") || ir.gtruthy(n, LIST) || ir.gtruthy(n, tocl) || ir.gtruthy(n, _AUTHLV) || clen(text(ir, n)?) >= 60),
            None => false,
        })
    };
    let mut parts = HashSet::new();
    for &c in cands {
        if count_label(text(ir, c)?)? && !drawn.contains(&c) {
            parts.insert(counted(text(ir, c)?)?.ok_or_else(|| Bail("counted None".into()))?);
        }
    }
    let mut stay = vec![];
    for &c in &free {
        let t = strip(text(ir, c)?);
        let why = 'w: {
            if !at.contains_key(&c) || !titleform(t)? {
                break 'w true;
            }
            let i = at[&c];
            let (mut a, mut z) = (i, i);
            while a > 0 && like(full[a - 1], c)? {
                a -= 1;
            }
            while z + 1 < full.len() && like(full[z + 1], c)? {
                z += 1;
            }
            let pv = if a > 0 { Some(full[a - 1]) } else { None };
            let nx = full.get(i + 1).copied();
            let core = sb(P::DP_MARK, t, "")?;
            let g = rx::fullmatch(px(P::DP_PAGE_END), &core)?;
            if rx::is_match(Rx(S::PATS, S::caption()), t)? {
                break 'w true;
            }
            if drawn.contains(&c) && !(count_label(t)? && counted(t)?.map_or(false, |x| parts.contains(&x))) {
                break 'w true;
            }
            if let Some(g) = &g {
                if names.contains(&norm(&g.group(1).unwrap_or_default())?) {
                    break 'w true;
                }
            }
            if paged(c)? {
                break 'w true;
            }
            if let Some(nx) = nx {
                if t_of(ir, nx)? == "p" {
                    if let (Some(x), Some(y)) = (number(t)?, number(text(ir, nx)?)?) {
                        let mut e = x.clone();
                        *e.last_mut().unwrap() += 1;
                        if y == e {
                            break 'w true;
                        }
                    }
                }
            }
            let Some(nx) = nx else { break 'w true };
            if z - a >= 2 {
                break 'w true;
            }
            if t_of(ir, nx)? == "p" && look(ir, nx, body)? == look(ir, c, body)? && (se(P::DP_CONTACT, text(ir, nx)?)? || f(P::DP_DATE, strip(text(ir, nx)?))?) {
                break 'w true;
            }
            if i < front && Some(c) != first && lsz(look(ir, c, body)?) < biggest - 0.3 && !opens(c, below[&c])? {
                break 'w true;
            }
            if let Some(pv) = pv {
                if i == a && ir.gtruthy(pv, _AUTHLV) && look(ir, pv, body)? == look(ir, c, body)? && f(P::DP_FIELD, t)? {
                    break 'w true;
                }
            }
            if ir.gtruthy(nx, _AUTHLV) && look(ir, nx, body)? == look(ir, c, body)? && Some(c) != first && !below[&c].map_or(false, |x| ir.gtruthy(x, tocl)) {
                break 'w true;
            }
            false
        };
        if !why {
            stay.push(c);
        }
    }
    let face = |c: NId| -> R<(Look, char)> { Ok((look(ir, c, body)?, dalign(ir, c)?)) };
    let mut pairs: HashSet<((Look, char), String)> = HashSet::new();
    for &c in &stay {
        pairs.insert((face(c)?, norm(text(ir, c)?)?));
    }
    let mut often: HashMap<(Look, char), usize> = HashMap::new();
    for (fc, _) in &pairs {
        *often.entry(*fc).or_insert(0) += 1;
    }
    let mut known = HashSet::new();
    let mut decl = vec![];
    for &c in cands {
        if ir.gtruthy(c, _AUTHLV) {
            known.insert(face(c)?);
            decl.push(c);
        }
    }
    let mut nums: HashSet<Option<Vec<i64>>> = HashSet::new();
    for &c in stay.iter().chain(decl.iter()) {
        nums.insert(number(text(ir, c)?)?);
    }
    let series = |c: NId| -> R<bool> {
        let Some(k) = number(text(ir, c)?)? else { return Ok(false) };
        Ok([-1i64, 1].iter().any(|d| {
            let mut e = k.clone();
            *e.last_mut().unwrap() += d;
            nums.contains(&Some(e))
        }))
    };
    let stands = |c: NId| -> R<bool> {
        let i = at[&c];
        let nx = *full.get(i + 1).ok_or_else(|| Bail("IndexError stands".into()))?;
        Ok(lsz(look(ir, c, body)?) >= 1.12 * body && i > 0
            && (ir.gtruthy(c, sym("pbrk")) || !page_eq(ir, full[i - 1], c) || (i > front && !ends.contains(&c) && t_of(ir, nx)? == "p" && !ir.gtruthy(nx, _AUTHLV) && clen(text(ir, nx)?) >= 100)))
    };
    let marked = |c: NId| -> R<bool> {
        let k = look(ir, c, body)?;
        Ok(lsz(k) >= 1.05 * body || (k.1 && !heavy) || k.2 || k.3 || caps(text(ir, c)?)?)
    };
    let mut nm = 0;
    for &c in &decl {
        nm += marked(c)? as usize;
    }
    let plain = 2 * nm < decl.len();
    let mut out = HashSet::new();
    for &c in &stay {
        let t = strip(text(ir, c)?);
        let k = look(ir, c, body)?;
        if m(P::TCL_HEAD, t)? && below[&c].map_or(false, |x| ir.gtruthy(x, tocl)) {
            out.insert(c);
        } else if !marked(c)? || (plain && lsz(k) < 1.12 * body) {
        } else if !known.contains(&face(c)?) {
            if often.get(&face(c)?).copied() == Some(1) && !series(c)? && !(at[&c] <= front && lsz(k) >= biggest - 0.3) && !stands(c)? {
            } else if f(P::DP_FIELD, t)? && lsz(k) < 1.12 * body {
            } else {
                out.insert(c);
            }
        } else {
            out.insert(c);
        }
    }
    Ok(out)
}

fn declared_all(cx: &mut Cx, cands: Vec<NId>, seq: &[NId], body_sz: f64, body_bold: bool) -> R<Vec<NId>> {
    let have: HashSet<NId> = cands.iter().copied().collect();
    let cued = |ir: &Ir, b: NId| -> R<bool> { Ok(size(ir, b, body_sz)? >= body_sz * 1.05 || (bold(ir, b)? && !body_bold)) };
    let mut decl = vec![];
    for (i, &b) in seq.iter().enumerate() {
        if decl_line(&cx.ir, b)? {
            let t = strip(text(&cx.ir, b)?);
            let whole_br = t.len() >= 2 && t.starts_with('[') && t.ends_with(']') && !t[1..t.len() - 1].contains(['[', ']']);
            if !rx::is_match(Rx(S::PATS, S::caption()), t)? && !whole_br {
                decl.push((i, b));
            }
        }
    }
    let mut anycue = false;
    for &(_, b) in &decl {
        if declared_shaped(cx, b)? && cued(&cx.ir, b)? {
            anycue = true;
            break;
        }
    }
    let mut add = vec![];
    for &(i, b) in &decl {
        if have.contains(&b) || (anycue && !cued(&cx.ir, b)?) {
            continue;
        }
        if !declared_shaped(cx, b)? {
            let t = strip(text(&cx.ir, b)?);
            if clen(t) > 30 && (sent_end(t)? || rx::is_search(Rx(S::PATS, S::NOMINAL_STMT), t)?) {
                continue;
            }
            match super::fam_f2b::next_content(&cx.ir, seq, i)? {
                Some(nx) if !cx.ir.gtruthy(nx, _AUTHLV) => {}
                _ => continue,
            }
        }
        let t = sb(P::LNWS, text(&cx.ir, b)?, " ")?;
        let lv = cx.ir.get(b, _AUTHLV).cloned().unwrap_or(Val::None);
        cx.ir.set(b, TEXT, vstr(&t));
        cx.ir.set(b, OUTLINE, lv.clone());
        let h = cx.ir.new_node(vec![(SRC, vstr("outline")), (LEVEL, lv)]);
        cx.ir.set(b, HINFO, Val::Node(h));
        add.push(b);
    }
    if add.is_empty() {
        return Ok(cands);
    }
    let order: HashMap<NId, usize> = seq.iter().enumerate().map(|(n, &x)| (x, n)).collect();
    let mut all = cands;
    all.extend(add);
    all.sort_by_key(|c| order.get(c).copied().unwrap_or(0));
    Ok(all)
}
fn drop_blocks(cx: &mut Cx, l: LId, ids: &HashSet<NId>) -> R<()> {
    let ns = nodes(&cx.ir, l)?;
    let kept: Vec<NId> = ns.iter().copied().filter(|b| !ids.contains(b)).collect();
    if kept.len() != ns.len() {
        cx.ir.touch_list(l);
        cx.ir.lists[l as usize].v = kept.iter().map(|&b| Val::Node(b)).collect();
    }
    for b in kept {
        if t_of(&cx.ir, b)? == "box" {
            let k = kids(&cx.ir, b, KIDS).ok_or_else(|| Bail("box kids".into()))?;
            drop_blocks(cx, k, ids)?;
        }
    }
    Ok(())
}
pub fn declared_cands(cx: &mut Cx, mut cands: Vec<NId>, seq: &[NId], blocks: LId, body_sz: f64, body_bold: bool, raw: (i64, i64)) -> R<Vec<NId>> {
    if !DECL.with(|d| d.get()) {
        return Ok(cands);
    }
    let word = cx.hc.fmt_in(&["docx", "doc", "rtf", "odt", "hwp", "hwpx"]);
    let (nd, nu) = raw;
    let titleon = word && cx.hc.on("decltitle")?;
    if titleon && !cx.hc.on("titleblock")? {
        return bail("decltitle without titleblock");
    }
    let mut title = if titleon { title_block(cx, &cands, seq, body_sz)? } else { vec![] };
    let peer = word && cx.hc.on("declpeer")?;
    let sort = |cx: &mut Cx, cands: &[NId], title: &[NId]| -> R<HashSet<NId>> {
        let rest: HashSet<NId> = title.iter().skip(1).copied().collect();
        let c2: Vec<NId> = cands.iter().copied().filter(|c| !rest.contains(c)).collect();
        let (mut drawn, mut ends) = (HashSet::new(), HashSet::new());
        if word && cx.hc.on("drawtext")? {
            drawn = drawing_ids(&cx.ir, blocks)?;
            ends = box_ends(&cx.ir, blocks)?;
        }
        sort_peers(cx, &c2, seq, body_sz, title.first().copied(), body_bold, &drawn, &ends)
    };
    if cx.hc.on_cfg("declcover")? {
        let vote = if word && cx.hc.on("declvote")? { title.len() as i64 } else { 0 };
        if nu - vote > nd && !(peer && word && cx.hc.on("peervote")? && sort(cx, &cands, &title)?.len() as i64 <= nd) {
            DECL.with(|d| d.set(false));
            let mut ps = vec![];
            iter_paras(&cx.ir, blocks, &mut ps)?;
            for b in ps {
                cx.ir.pop(b, sym("_decl"));
            }
            return Ok(cands);
        }
    }
    if cx.hc.on_cfg("declall")? {
        cands = declared_all(cx, cands, seq, body_sz, body_bold)?;
        title = if titleon { title_block(cx, &cands, seq, body_sz)? } else { vec![] };
    }
    if word && cx.hc.on("declshow")? {
        return bail("declshow");
    }
    if title.len() > 1 {
        let mut ws = vec![];
        for &c in &title {
            ws.push(strip(text(&cx.ir, c)?).to_string());
        }
        let n = title.len() as i64;
        cx.ir.set(title[0], TEXT, vstr(&ws.join(" ")));
        cx.ir.set(title[0], sym("merged_lines"), Val::Int(n));
        for &c in &title[1..] {
            cx.ir.set(c, TEXT, vstr(""));
        }
        let ids: HashSet<NId> = title[1..].iter().copied().collect();
        drop_blocks(cx, blocks, &ids)?;
        let mut keep = vec![];
        for &c in &cands {
            if !text(&cx.ir, c)?.is_empty() {
                keep.push(c);
            }
        }
        cands = keep;
    }
    let mut peers = HashSet::new();
    if peer {
        peers = sort(cx, &cands, &title)?;
        for &c in &cands {
            if peers.contains(&c) {
                cx.ir.set(c, sym("_peer"), Val::Bool(true));
            }
        }
    }
    let is_title = sym("is_title");
    let mut keep = vec![];
    for &c in &cands {
        if title.first() == Some(&c) {
            cx.ir.set(c, is_title, Val::Bool(true));
            cx.ir.set(c, sym("_decltitle"), Val::Bool(true));
        }
        if cx.ir.gtruthy(c, _AUTHLV) || cx.ir.gtruthy(c, is_title) || peers.contains(&c) {
            keep.push(c);
        }
    }
    Ok(keep)
}

fn outline_of(ir: &Ir, b: NId) -> R<i64> {
    for k in [OUTLINE, _AUTHLV, sym("_hbody")] {
        match ir.get(b, k) {
            Some(Val::Int(i)) if *i != 0 => return Ok(*i),
            Some(v) if ir.truthy(v) => return bail("outline type"),
            _ => {}
        }
    }
    Ok(0)
}
fn join_ws(t: &str) -> String {
    t.split(crate::util::is_space).filter(|x| !x.is_empty()).collect::<Vec<_>>().join(" ")
}
fn blank_b(ir: &Ir, b: NId) -> R<bool> {
    Ok(is_p(ir, b)? && strip(text(ir, b)?).is_empty())
}
fn numbered_groups(cx: &mut Cx, declared: &[NId], seq: &[NId], want: &dyn Fn(&Ir, NId) -> R<bool>) -> R<Vec<Vec<(NId, Vec<i64>, bool)>>> {
    let own: HashSet<NId> = declared.iter().copied().collect();
    let mut groups: Vec<((i64, usize), Vec<(NId, Vec<i64>, bool)>)> = vec![];
    for &b in seq {
        if !is_p(&cx.ir, b)? {
            continue;
        }
        let no = number(text(&cx.ir, b)?)?;
        let lv = outline_of(&cx.ir, b)?;
        let Some(no) = no else { continue };
        if lv == 0 || !want(&cx.ir, b)? {
            continue;
        }
        let t = join_ws(text(&cx.ir, b)?);
        let ok = own.contains(&b) && titleform(&t)? && super::fam_f2b::is_heading_text(cx, &t, 120, false)?;
        let key = (lv, no.len());
        match groups.iter_mut().find(|g| g.0 == key) {
            Some(g) => g.1.push((b, no, ok)),
            None => groups.push((key, vec![(b, no, ok)])),
        }
    }
    Ok(groups.into_iter().map(|g| g.1).collect())
}
pub fn clauses(cx: &mut Cx, declared: &[NId], seq: &[NId]) -> R<HashSet<NId>> {
    let mut out = HashSet::new();
    for ms in numbered_groups(cx, declared, seq, &|_, _| Ok(true))? {
        if ms.len() >= 3 && 2 * ms.iter().filter(|m| m.2).count() < ms.len() {
            out.extend(ms.iter().map(|m| m.0));
        }
    }
    Ok(out)
}
pub fn numbered_titles(cx: &mut Cx, declared: &[NId], seq: &[NId], cued: &dyn Fn(&Ir, NId) -> R<bool>) -> R<HashSet<NId>> {
    let at: HashMap<NId, usize> = seq.iter().enumerate().map(|(n, &b)| (b, n)).collect();
    let mut out = HashSet::new();
    for ms in numbered_groups(cx, declared, seq, &|ir, b| Ok(!cued(ir, b)?))? {
        if ms.len() < 3 || (ms.iter().filter(|m| m.2).count() as f64) < 0.8 * ms.len() as f64 {
            continue;
        }
        for (b, no, ok) in &ms {
            if !*ok || !at.contains_key(b) {
                continue;
            }
            let mut nx = None;
            for &x in &seq[at[b] + 1..] {
                if !blank_b(&cx.ir, x)? {
                    nx = Some(x);
                    break;
                }
            }
            let Some(nx) = nx else { continue };
            let mut next = no.clone();
            *next.last_mut().unwrap() += 1;
            if !(is_p(&cx.ir, nx)? && number(text(&cx.ir, nx)?)? == Some(next)) {
                out.insert(*b);
            }
        }
    }
    Ok(out)
}
pub fn standing_titles(cx: &mut Cx, declared: &[NId], seq: &[NId], cued: &dyn Fn(&Ir, NId) -> R<bool>) -> R<HashSet<NId>> {
    let dec: HashSet<NId> = declared.iter().copied().collect();
    let at: HashMap<NId, usize> = seq.iter().enumerate().map(|(n, &b)| (b, n)).collect();
    let mut out: HashSet<NId> = HashSet::new();
    for &b in declared.iter().rev() {
        let t = join_ws(text(&cx.ir, b)?);
        let core = sb(P::DP_MARK, &t, "")?;
        let head = core.chars().next();
        if cued(&cx.ir, b)? || !at.contains_key(&b) || cx.ir.gtruthy(b, LIST) || cx.ir.gtruthy(b, IN_CELL) || !t.chars().next().map_or(false, |c| crate::pyuni::isalnum(c)) {
            continue;
        }
        let cjk_start = rx::is_match(px(P::DP_CJK), &core)?;
        if !(head.map_or(false, |c| crate::pyuni::isupper(c)) || cjk_start || head.map_or(false, |c| "\u{2018}\u{201c}\"'".contains(c))) {
            continue;
        }
        if !titleform(&t)? || !super::fam_f2b::is_heading_text(cx, &t, 120, false)? || se(P::DP_INNER, &core)? || f(P::DP_FIELD, &t)? || head.map_or(false, |c| "[(".contains(c)) {
            continue;
        }
        let ir = &cx.ir;
        let n = at[&b];
        let mut nx = None;
        for &x in &seq[n + 1..] {
            if !blank_b(ir, x)? {
                nx = Some(x);
                break;
            }
        }
        let mut pv = None;
        for &x in seq[..n].iter().rev() {
            if !blank_b(ir, x)? {
                pv = Some(x);
                break;
            }
        }
        let Some(nx) = nx else { continue };
        if !is_p(ir, nx)? {
            continue;
        }
        let ol = |x: NId| -> Option<Val> { ir.get(x, OUTLINE).cloned() };
        let oln = |x: NId| -> i64 {
            match ir.get(x, OUTLINE) {
                Some(Val::Int(i)) => *i,
                _ => 0,
            }
        };
        if let Some(pv) = pv {
            let same = match (ol(pv), ol(b)) {
                (Some(Val::Int(a)), Some(Val::Int(c))) => a == c,
                (None | Some(Val::None), None | Some(Val::None)) => true,
                _ => false,
            };
            if dec.contains(&pv) && !cued(ir, pv)? && same {
                continue;
            }
        }
        let title = dec.contains(&nx) && (cued(ir, nx)? || out.contains(&nx));
        if (!dec.contains(&nx) || oln(nx) > oln(b)) && (title || !ir.gtruthy(nx, LIST) && clen(strip(text(ir, nx)?)) > 60.max(clen(&t))) {
            out.insert(b);
        }
    }
    Ok(out)
}
pub fn listed_titles(cx: &Cx, seq: &[NId], declared: &[NId], cued: &dyn Fn(&Ir, NId) -> R<bool>, body: f64) -> R<Vec<NId>> {
    let ir = &cx.ir;
    let face = |b: NId| -> R<(Option<String>, i64, bool)> {
        let sn = match sub(ir, b, PINFO)? {
            Some(n) => match ir.get(n, sym("style_name")) {
                Some(Val::Str(s)) => Some(s.to_string()),
                _ => None,
            },
            None => None,
        };
        let l = look(ir, b, body)?;
        Ok((sn, l.0, l.1))
    };
    let mut have: HashMap<(Option<String>, i64, bool), usize> = HashMap::new();
    for &b in declared {
        *have.entry(face(b)?).or_insert(0) += 1;
    }
    let mut more: Vec<((Option<String>, i64, bool), Vec<(NId, bool)>)> = vec![];
    for &b in seq {
        let ordered = match ir.get(b, LIST) {
            Some(Val::Node(n)) => ir.gtruthy(*n, sym("ordered")),
            _ => false,
        };
        if is_p(ir, b)? && ordered && ir.gtruthy(b, _AUTHLV) && !ir.gtruthy(b, OUTLINE) && !ir.gtruthy(b, IN_CELL) && cued(ir, b)? {
            let t = strip(text(ir, b)?);
            let k = face(b)?;
            if k.0.as_ref().map_or(false, |x| !x.is_empty()) && !t.contains('\n') {
                let short = clen(t) <= if lsz(look(ir, b, body)?) >= 1.1 * body { 400 } else { 120 };
                match more.iter_mut().find(|e| e.0 == k) {
                    Some(e) => e.1.push((b, short)),
                    None => more.push((k, vec![(b, short)])),
                }
            }
        }
    }
    let mut out = vec![];
    for (k, bs) in &more {
        if have.get(k).copied().unwrap_or(0) >= 2.max(bs.len()) {
            out.extend(bs.iter().filter(|x| x.1).map(|x| x.0));
        }
    }
    Ok(out)
}

fn kfree(ir: &Ir, b: NId) -> R<bool> {
    Ok(is_p(ir, b)? && !strip(text(ir, b)?).is_empty() && !ir.gtruthy(b, IN_CELL) && !ir.gtruthy(b, sym("_tocl")))
}
fn kitem(ir: &Ir, b: NId) -> R<bool> {
    if !ir.gtruthy(b, LIST) {
        return Ok(false);
    }
    let Some(Val::Node(l)) = ir.get(b, LIST) else { return Ok(false) };
    Ok(counted(&ir.str_or(*l, sym("marker"), "")?.replace('\u{a0}', " "))?.is_none())
}
fn klook(ir: &Ir, b: NId, body: f64) -> R<Look> {
    look_of(ir, b, body, false)
}
fn values(marks: &[String]) -> Vec<i64> {
    const R: [&str; 20] = ["i", "ii", "iii", "iv", "v", "vi", "vii", "viii", "ix", "x", "xi", "xii", "xiii", "xiv", "xv", "xvi", "xvii", "xviii", "xix", "xx"];
    let low: Vec<String> = marks.iter().map(|m| m.to_lowercase()).collect();
    let digit = |m: &str| !m.is_empty() && m.chars().all(crate::pyuni::isdigit::<char>);
    if marks.iter().any(|m| m.chars().count() > 1 && !digit(m)) || low[0] == "i" {
        low.iter().map(|m| R.iter().position(|r| r == m).map_or(-9, |i| i as i64 + 1)).collect()
    } else {
        marks.iter().zip(&low).map(|(m, l)| if digit(m) { m.parse().unwrap_or(-9) } else { l.chars().next().map_or(-9, |c| c as i64 - 96) }).collect()
    }
}
fn rising(v: &[i64], names: &[String]) -> Vec<usize> {
    let mut out = HashSet::new();
    let mut run: Vec<usize> = vec![];
    let close = |run: &Vec<usize>, out: &mut HashSet<usize>| {
        if run.iter().map(|&n| v[n]).collect::<HashSet<i64>>().len() >= 3 && v[run[0]] == 1 {
            out.extend(run.iter().copied());
        }
    };
    for n in 0..v.len() {
        if let Some(&l) = run.last() {
            if !(v[n] == v[l] + 1 || v[n] == v[l] && names[n] == names[l]) {
                close(&run, &mut out);
                run.clear();
            }
        }
        run.push(n);
    }
    if !run.is_empty() {
        close(&run, &mut out);
    }
    let mut o: Vec<usize> = out.into_iter().collect();
    o.sort();
    o
}
fn kword(t: &str) -> R<Option<(String, String)>> {
    match rx::match_at_start(px(P::TK_COUNTED), strip(t))? {
        Some(g) => Ok(Some((lower(&g.group(1).unwrap_or_default())?, g.group(2).unwrap_or_default()))),
        None => Ok(None),
    }
}
fn kalign(ir: &Ir, b: NId) -> R<bool> {
    Ok(match sub(ir, b, PINFO)? {
        Some(p) => matches!(ir.get(p, ALIGN), Some(Val::Str(s)) if &**s == "CENTER"),
        None => false,
    })
}
fn kadd(cx: &mut Cx, b: NId, body: f64, have: &mut HashSet<NId>, new: &mut Vec<NId>) -> R<()> {
    cx.ir.pop(b, LIST);
    let t = join_ws(text(&cx.ir, b)?);
    cx.ir.set(b, TEXT, vstr(&t));
    let big = lsz(klook(&cx.ir, b, body)?) >= body * 1.1;
    let fam = super::fam_f2b::num_family_name(&t)?;
    let h = cx.ir.new_node(vec![(SRC, vstr(if big { "style" } else { "bold" })), (sym("fam"), fam.map_or(Val::None, vstr))]);
    cx.ir.set(b, HINFO, Val::Node(h));
    have.insert(b);
    new.push(b);
    Ok(())
}
#[allow(clippy::too_many_arguments)]
pub fn titlekin_add(cx: &mut Cx, cands: Vec<NId>, seq: &[NId], body: f64, bold: bool, long: bool, series: bool, kin: bool, no: &HashSet<NId>) -> R<Vec<NId>> {
    let mut have: HashSet<NId> = cands.iter().copied().collect();
    let order: HashMap<NId, usize> = seq.iter().enumerate().map(|(n, &b)| (b, n)).collect();
    let mut new: Vec<NId> = vec![];
    let mut texts = vec![];
    for &b in seq {
        if kfree(&cx.ir, b)? {
            texts.push(b);
        }
    }
    if long {
        let mut looks: Vec<(Look, Vec<NId>)> = vec![];
        for &b in &texts {
            let k = klook(&cx.ir, b, body)?;
            match looks.iter_mut().find(|e| e.0 == k) {
                Some(e) => e.1.push(b),
                None => looks.push((k, vec![b])),
            }
        }
        let mut out = vec![];
        for (k, bs) in &looks {
            if lsz(*k) < body * 1.1 {
                continue;
            }
            let rest: Vec<NId> = bs.iter().copied().filter(|b| !have.contains(b)).collect();
            let mut more = vec![];
            for &b in &rest {
                let t = strip(text(&cx.ir, b)?).to_string();
                let n = clen(&t);
                if 80 < n && n <= 200 && !t.contains('\n') && !kitem(&cx.ir, b)? && !se(P::DP_CJK, &t)? && !rx::is_match(Rx(S::PATS, S::BULLET_RE), &t)? && super::fam_f2b::is_heading_text(cx, &join_ws(&t), 200, false)? {
                    more.push(b);
                }
            }
            let own = bs.len() - rest.len();
            if own >= 3 && own >= 4 * (rest.len() - more.len()) {
                out.extend(more);
            }
        }
        for b in out {
            kadd(cx, b, body, &mut have, &mut new)?;
        }
    }
    if series {
        let mut fams: Vec<((String, Look, bool), Vec<(NId, String)>)> = vec![];
        for &b in &texts {
            let t = strip(text(&cx.ir, b)?).to_string();
            let k = klook(&cx.ir, b, body)?;
            let para = match cx.ir.get(b, ROLE) {
                None => true,
                Some(Val::Str(r)) => &**r == "paragraph",
                _ => false,
            };
            let w = if clen(&t) <= 200 && !t.contains('\n') && para { kword(&t)? } else { None };
            let Some(w) = w else { continue };
            if !kitem(&cx.ir, b)? && !rx::is_match(Rx(S::PATS, S::CAPTION_RE), &t)? && (lsz(k) >= body * 1.1 || k.1 && !bold) {
                let key = (w.0, k, kalign(&cx.ir, b)?);
                match fams.iter_mut().find(|e| e.0 == key) {
                    Some(e) => e.1.push((b, w.1)),
                    None => fams.push((key, vec![(b, w.1)])),
                }
            }
        }
        let mut out = vec![];
        for (_, ms) in &fams {
            let found = ms.iter().filter(|m| have.contains(&m.0)).count();
            if ms.len() < 3 || !(0 < found && found < ms.len()) {
                continue;
            }
            let marks: Vec<String> = ms.iter().map(|m| m.1.clone()).collect();
            let mut names = vec![];
            for m in ms {
                names.push(lower(strip(text(&cx.ir, m.0)?))?);
            }
            let good = rising(&values(&marks), &names);
            let at: Vec<usize> = ms.iter().map(|m| order[&m.0]).collect();
            let mut apart = 0;
            for &n in &good {
                if n == 0 {
                    continue;
                }
                let mut any = false;
                for &x in seq.get(at[n - 1] + 1..at[n]).unwrap_or(&[]) {
                    if !is_p(&cx.ir, x)? || !strip(text(&cx.ir, x)?).is_empty() {
                        any = true;
                        break;
                    }
                }
                apart += any as usize;
            }
            if 2 * apart >= good.iter().filter(|&&n| n != 0).count() {
                for &n in &good {
                    if !have.contains(&ms[n].0) && super::fam_f2b::is_heading_text(cx, &join_ws(text(&cx.ir, ms[n].0)?), 200, false)? {
                        out.push(ms[n].0);
                    }
                }
            }
        }
        for b in out {
            kadd(cx, b, body, &mut have, &mut new)?;
        }
    }
    if kin {
        type Key = (Look, bool, char);
        let mut looks: Vec<(Key, Vec<NId>)> = vec![];
        for &b in &texts {
            let para = match cx.ir.get(b, ROLE) {
                None => true,
                Some(Val::Str(r)) => &**r == "paragraph",
                _ => false,
            };
            if para {
                let k = (klook(&cx.ir, b, body)?, caps(text(&cx.ir, b)?)?, dalign(&cx.ir, b)?);
                match looks.iter_mut().find(|e| e.0 == k) {
                    Some(e) => e.1.push(b),
                    None => looks.push((k, vec![b])),
                }
            }
        }
        let mut full = vec![];
        for &b in seq {
            if !is_p(&cx.ir, b)? || !strip(text(&cx.ir, b)?).is_empty() {
                full.push(b);
            }
        }
        let at: HashMap<NId, usize> = full.iter().enumerate().map(|(n, &b)| (b, n)).collect();
        let mut out = vec![];
        for ((k, _, _), bs) in &looks {
            if !(lsz(*k) >= body * 1.1 || k.1 && !bold) {
                continue;
            }
            let own: Vec<NId> = bs.iter().copied().filter(|b| have.contains(b)).collect();
            if !(own.len() >= 5 && own.len() >= 5 * (bs.len() - own.len()) && bs.len() > own.len()) {
                continue;
            }
            let mut items = 0;
            for &b in &own {
                items += kitem(&cx.ir, b)? as usize;
            }
            let first = order[&own[0]];
            let group: HashSet<NId> = bs.iter().copied().collect();
            for &b in bs {
                if have.contains(&b) || order[&b] <= first {
                    continue;
                }
                let raw = strip(text(&cx.ir, b)?).to_string();
                let t = join_ws(&raw);
                let core = sb(P::DP_MARK, &t, "")?;
                let q = rx::match_at_start(px(P::TK_QA), &t)?;
                let cols = match cx.ir.get(b, COLS) {
                    Some(Val::List(l)) => cx.ir.list(*l).len(),
                    Some(Val::Tuple(t)) => t.len(),
                    _ => 0,
                };
                if no.contains(&b) || raw.contains('\n') || kitem(&cx.ir, b)? && 2 * items < bs.len() || cols >= 2 && !m(P::DP_MARK, &t)? || f(P::DP_FIELD, &t)? && q.is_none() {
                    continue;
                }
                if rx::is_match(Rx(S::PATS, S::CAPTION_RE), &t)? || m(P::TK_REMARK, &t)? || m(P::TK_REMARK, &core)? || f(P::TK_ROMANPAGE, &t)? || !titleform(&t)? {
                    continue;
                }
                let mut ht = super::fam_f2b::is_heading_text(cx, &t, 120, false)?;
                if !ht {
                    if let Some(q) = &q {
                        let tail: String = t.chars().skip(q.end(0) as usize).collect();
                        ht = super::fam_f2b::is_heading_text(cx, &tail, 120, false)?;
                    }
                }
                if !ht {
                    continue;
                }
                let n = at[&b];
                if n + 1 >= full.len() {
                    continue;
                }
                let near_bad = full[n.saturating_sub(1)..(n + 2).min(full.len())].iter().any(|&x| x != b && group.contains(&x) && !have.contains(&x) && is_p(&cx.ir, x).unwrap_or(false));
                if !near_bad {
                    out.push(b);
                }
            }
        }
        for b in out {
            kadd(cx, b, body, &mut have, &mut new)?;
        }
    }
    if new.is_empty() {
        return Ok(cands);
    }
    let mut all = cands;
    all.extend(new);
    all.sort_by_key(|c| order.get(c).copied().unwrap_or(0));
    Ok(all)
}

fn stands_out(ir: &Ir, b: NId, body: f64, heavy: bool) -> R<bool> {
    let l = look(ir, b, body)?;
    Ok(lsz(l) >= 1.05 * body || l.1 && !heavy)
}
fn cover_line(ir: &Ir, b: NId) -> R<bool> {
    let t = strip(text(ir, b)?);
    Ok(!ir.gtruthy(b, LIST) && !t.contains('\t') && !t.contains('\n') && clen(t) <= 100 && !se(P::DP_CONTACT, t)? && !f(P::DP_DATE, t)? && !se(P::DP_SENT, t)?
        && t.chars().filter(|&c| crate::xtab::isalpha(c)).count() >= 3)
}
fn plain_name(ir: &Ir, b: NId) -> R<String> {
    let mut t: &str = if t_of(ir, b)? == "p" { text(ir, b)? } else { "" };
    let e = t.trim_end_matches(is_space);
    let h = e.trim_end_matches(|c: char| c.is_ascii_digit() || crate::unitab::is_nd(c));
    if h.len() < e.len() && h.ends_with(is_space) {
        t = h.trim_end_matches(is_space);
    }
    lower(&t.chars().filter(|&c| c != '_' && crate::unitab2::isalnum(c)).collect::<String>())
}
pub fn cover_join(cx: &mut Cx, blocks: LId, body: f64, heavy: bool) -> R<LId> {
    let bl = cx.ir.nodes_of(blocks)?;
    let ir = &cx.ir;
    let gap = sym("gap");
    if !bl.iter().take(40).any(|&b| ir.has(b, gap)) {
        return Ok(blocks);
    }
    let mut front: Vec<(usize, NId)> = vec![];
    for (i, &b) in bl.iter().enumerate() {
        let t = if t_of(ir, b)? == "p" { strip(text(ir, b)?) } else { "" };
        if t.is_empty() {
            continue;
        }
        if clen(t) >= 150 || clen(t) >= 60 && se(P::DP_SENT, t)? && !stands_out(ir, b, body, heavy)? || m(P::TCL_HEAD, t)? {
            break;
        }
        front.push((i, b));
    }
    let mut kept = vec![];
    for (i, b) in front {
        if stands_out(ir, b, body, heavy)? {
            kept.push((i, b));
        }
    }
    let front = kept;
    if front.is_empty() {
        return Ok(blocks);
    }
    let two = |b: NId| -> R<(i64, bool)> {
        let l = look(ir, b, body)?;
        Ok((l.0, l.1))
    };
    let mut most = two(front[0].1)?;
    for &(_, b) in &front {
        most = most.max(two(b)?);
    }
    let larger = most.0 as f64 / 2.0 >= 1.12 * body;
    let face = |b: NId| -> R<(Look, char, bool)> {
        let l = look(ir, b, body)?;
        Ok(if larger { (l, ' ', false) } else { (l, dalign(ir, b)?, caps(text(ir, b)?)?) })
    };
    let at: std::collections::HashMap<usize, NId> = front.iter().copied().collect();
    for &(i, b) in &front {
        if two(b)? != most {
            continue;
        }
        if i > 0 && !ir.gtruthy(b, gap) {
            if let Some(&p) = at.get(&(i - 1)) {
                if face(p)? == face(b)? {
                    continue;
                }
            }
        }
        let mut j = i;
        while let Some(&n) = at.get(&(j + 1)) {
            if ir.gtruthy(n, gap) || face(n)? != face(b)? {
                break;
            }
            j += 1;
        }
        let lines = &bl[i..j + 1];
        if lines.len() < 2 {
            continue;
        }
        let nx = bl.get(j + 1).copied();
        if lines.len() > 4 {
            return Ok(blocks);
        }
        for &x in lines {
            if !cover_line(ir, x)? {
                return Ok(blocks);
            }
        }
        for &x in &lines[1..] {
            if m(P::DP_MARK, text(ir, x)?)? || family(text(ir, x)?)?.is_some() {
                return Ok(blocks);
            }
        }
        let last = text(ir, lines[lines.len() - 1])?.trim_end_matches(is_space).chars().last();
        let mut total = 0;
        for &x in lines {
            total += clen(text(ir, x)?);
        }
        if matches!(last, Some(':' | '\u{ff1a}' | ',' | ';')) || total > 200 {
            return Ok(blocks);
        }
        let ol = |x: NId| ir.get(x, OUTLINE).cloned().unwrap_or(Val::None);
        if lines.iter().any(|&x| !ir.eq(&ol(x), &ol(lines[0]))) {
            return Ok(blocks);
        }
        if let Some(n) = nx {
            if t_of(ir, n)? == "p" && !ir.gtruthy(n, gap) && !ir.gtruthy(n, sym("pbrk")) {
                return Ok(blocks);
            }
        }
        let mut names = vec![];
        for &x in &bl {
            names.push(plain_name(ir, x)?);
        }
        for k in i..j + 1 {
            let mate = if k < j { &names[k + 1] } else { &names[k - 1] };
            for n in j + 1..bl.len() {
                if names[n] == names[k] && !names[n.saturating_sub(1)..(n + 2).min(names.len())].contains(mate) {
                    return Ok(blocks);
                }
            }
        }
        if lines.len() == 2 && !ir.gtruthy(lines[0], OUTLINE) && cx.hc.fmt_is("odt") && cx.hc.on("title2p")? && super::fam_f3::t2p_ok(text(&cx.ir, lines[0])?, text(&cx.ir, lines[1])?)? {
            return Ok(blocks);
        }
        let ir = &cx.ir;
        let mut parts = vec![];
        let mut links = vec![];
        for &x in lines {
            parts.push(strip(&super::ext_f2b::sub_ws(text(ir, x)?)).to_string());
            match ir.get(x, sym("links")) {
                Some(Val::List(l)) => links.extend(ir.list(*l).iter().cloned()),
                Some(v) if ir.truthy(v) => return bail("cover_join: links"),
                _ => {}
            }
        }
        let n_lines = lines.len() as i64;
        let has_outline = ir.gtruthy(b, OUTLINE);
        let first = cx.ir.dict_copy(b);
        cx.ir.set(first, TEXT, vstr(&parts.join(" ")));
        cx.ir.set(first, sym("merged_lines"), Val::Int(n_lines));
        if !has_outline {
            cx.ir.set(first, OUTLINE, Val::Int(1));
            cx.ir.set(first, sym("is_title"), Val::Bool(true));
        }
        let lv = if links.is_empty() { Val::None } else { Val::List(cx.ir.new_list(links)) };
        cx.ir.set(first, sym("links"), lv);
        let mut out = bl[..i].to_vec();
        out.push(first);
        out.extend_from_slice(&bl[j + 1..]);
        return Ok(cx.ir.node_list(&out));
    }
    Ok(blocks)
}

fn mid_title(cx: &mut Cx, cands: &[NId], seq: &[NId], body: f64, body_bold: bool) -> R<Vec<NId>> {
    let ir = &cx.ir;
    let mut secs = vec![];
    for &c in cands {
        let t = strip(text(ir, c)?);
        let boxed = t.chars().count() >= 2 && t.starts_with(['[', '(', '<']) && t.ends_with([']', ')', '>']) && !t.contains('\n');
        if !boxed {
            secs.push(c);
        }
    }
    if body_bold || secs.len() < 3 || cands.iter().any(|&c| ir.gtruthy(c, sym("is_title"))) {
        return Ok(vec![]);
    }
    let first = lrlook(ir, secs[0], body)?;
    let mut alike = 0;
    for &c in &secs {
        if lrlook(ir, c, body)? == first {
            alike += 1;
        }
    }
    if alike < 3 {
        return Ok(vec![]);
    }
    let mut rows = vec![];
    for &b in seq {
        let t = ir.str_or(b, T, "")?;
        if t == "table" || t == "figure" || t == "p" && !strip(ir.str_or(b, TEXT, "")?).is_empty() && !matches!(role_of(ir, b), Some("header" | "footer" | "footnote" | "endnote")) {
            rows.push(b);
        }
    }
    let toc = super::p1_guess::contents_ids(ir, &rows, cx.hc.on("tocline")?)?;
    let most = if cands.iter().any(|&c| ir.gtruthy(c, _AUTHLV)) { 1.15 * body } else { 1000.0 };
    let mut runs: Vec<Vec<NId>> = vec![];
    let mut near: Option<(usize, Look)> = None;
    let mut done = false;
    for (n, &b) in rows.iter().enumerate() {
        let kind = ir.str_or(b, T, "")?;
        let t = sb(P::LR_REF, ir.str_or(b, TEXT, "")?, "")?;
        let t = strip(&t);
        let mid = dalign(ir, b)? == 'C' && sub(ir, b, PINFO)?.map_or(false, |p| matches!(ir.get(p, ALIGN), Some(Val::Str(s)) if &**s == "CENTER"));
        if b == secs[0] || kind == "table" || ir.gtruthy(b, sym("in_cell")) || toc.contains(&b) || kind == "p" && cols(t)? >= 80 && !mid {
            done = true;
            break;
        }
        let k = lrlook(ir, b, body)?;
        if kind == "p" && mid && k.1 && body - 0.6 <= lsz(k) && lsz(k) < most && !ir.gtruthy(b, LIST) && family(t)?.is_none() && !t.contains("__") && title_words(t, true)? && !m(P::DATE_LINE, t)? && !m(P::MT_WHEN, t)? && !m(P::LR_CONTENTS, t)? {
            if n > 0 && near == Some((n - 1, k)) {
                runs.last_mut().unwrap().push(b);
            } else {
                runs.push(vec![b]);
            }
            near = Some((n, k));
        }
    }
    if !done {
        return Ok(vec![]);
    }
    let pos: HashMap<NId, usize> = rows.iter().enumerate().map(|(n, &b)| (b, n)).collect();
    for r in runs {
        let mut words = vec![];
        for &b in &r {
            words.push(strip(ir.str_or(b, TEXT, "")?).to_string());
        }
        let t = words.join(" ");
        let next = *rows.get(pos[&r[r.len() - 1]] + 1).ok_or_else(|| Bail("mid_title: IndexError".into()))?;
        if m(P::MT_AND, ir.str_or(next, TEXT, "")?)? || !t.contains(' ') || t.chars().count() > 150 {
            continue;
        }
        let low = lower(&t)?;
        let mut again = false;
        for &b in &rows {
            if ir.str_or(b, T, "")? == "p" && ir.str_or(b, TEXT, "")?.chars().count() >= t.chars().count() + 10 && lower(ir.str_or(b, TEXT, "")?)?.contains(&low) {
                again = true;
                break;
            }
        }
        if !again {
            return Ok(r);
        }
    }
    Ok(vec![])
}
pub fn mid_title_cands(cx: &mut Cx, mut cands: Vec<NId>, seq: &[NId], blocks: LId, body: f64, body_bold: bool) -> R<Vec<NId>> {
    if !cx.hc.on("midtitle")? {
        return Ok(cands);
    }
    let mt = mid_title(cx, &cands, seq, body, body_bold)?;
    if mt.is_empty() {
        return Ok(cands);
    }
    if mt.len() > 1 {
        let mut ws = vec![];
        for &c in &mt {
            ws.push(strip(text(&cx.ir, c)?).to_string());
        }
        let n = mt.len() as i64;
        cx.ir.set(mt[0], TEXT, vstr(&ws.join(" ")));
        cx.ir.set(mt[0], sym("merged_lines"), Val::Int(n));
        for &c in &mt[1..] {
            cx.ir.set(c, TEXT, vstr(""));
        }
        let ids: HashSet<NId> = mt[1..].iter().copied().collect();
        drop_blocks(cx, blocks, &ids)?;
    }
    let first = mt[0];
    cx.ir.set(first, sym("is_title"), Val::Bool(true));
    cx.ir.set(first, sym("_alone"), Val::Bool(true));
    let h = cx.ir.new_node(vec![(SRC, vstr("style")), (sym("fam"), Val::None)]);
    cx.ir.set(first, HINFO, Val::Node(h));
    if DECL.with(|d| d.get()) {
        cx.ir.set(first, sym("_decltitle"), Val::Bool(true));
    }
    let at: HashMap<NId, usize> = seq.iter().enumerate().map(|(n, &b)| (b, n)).collect();
    let start = *at.get(&first).ok_or_else(|| Bail("mid_title: not in seq".into()))?;
    cands.retain(|c| at.get(c).map_or(seq.len(), |&n| n) > start);
    cands.insert(0, first);
    Ok(cands)
}

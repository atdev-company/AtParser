// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use super::api::*;
use super::fam_f2b::{count_norm, num_family_name};
use super::ir::*;
use super::p1_pats as P;
use super::rx::{self, Rx};
use super::rxdata::structure as S;
use super::sym::*;
use crate::util::{is_space, split_ws_count, strip, Bail, R};
use std::collections::{HashMap, HashSet};

pub fn px(i: usize) -> Rx {
    Rx(P::PATS, i)
}
fn sx(i: usize) -> Rx {
    Rx(S::PATS, i)
}
pub fn is_p(ir: &Ir, b: NId) -> R<bool> {
    match ir.get(b, T) {
        Some(Val::Str(x)) => Ok(&**x == "p"),
        Some(_) => Ok(false),
        None => bail("KeyError t"),
    }
}
fn t_is(ir: &Ir, b: NId, s: &str) -> R<bool> {
    match ir.get(b, T) {
        Some(Val::Str(x)) => Ok(&**x == s),
        Some(_) => Ok(false),
        None => bail("KeyError t"),
    }
}
pub fn text(ir: &Ir, b: NId) -> R<&str> {
    match ir.get(b, TEXT) {
        None | Some(Val::None) => Ok(""),
        Some(Val::Str(s)) => Ok(s),
        _ => bail("text type"),
    }
}
pub fn blank_p(ir: &Ir, b: NId) -> R<bool> {
    Ok(is_p(ir, b)? && strip(text(ir, b)?).is_empty())
}
pub fn sub(ir: &Ir, c: NId, k: Sym) -> R<Option<NId>> {
    match ir.get(c, k) {
        None => Ok(None),
        Some(Val::Node(n)) => Ok(Some(*n)),
        Some(v) if !ir.truthy(v) => Ok(None),
        Some(_) => bail("sub-dict type"),
    }
}
pub fn size(ir: &Ir, c: NId, dflt: f64) -> R<f64> {
    match sub(ir, c, STYLE)? {
        None => Ok(dflt),
        Some(n) => match ir.get(n, SIZE) {
            None => Ok(dflt),
            Some(v) => numf(v),
        },
    }
}
pub fn bold(ir: &Ir, c: NId) -> R<bool> {
    Ok(match sub(ir, c, STYLE)? {
        None => false,
        Some(n) => ir.gtruthy(n, BOLD),
    })
}
pub fn align(ir: &Ir, c: NId) -> R<String> {
    Ok(match sub(ir, c, PINFO)? {
        None => String::new(),
        Some(n) => match ir.get(n, ALIGN) {
            Some(Val::Str(s)) => s.to_uppercase(),
            Some(v) if ir.truthy(v) => return bail("align type"),
            _ => String::new(),
        },
    })
}
pub fn page_eq(ir: &Ir, a: NId, b: NId) -> bool {
    match (ir.get(a, PAGE), ir.get(b, PAGE)) {
        (None, None) => true,
        (None, Some(Val::None)) | (Some(Val::None), None) => true,
        (Some(x), Some(y)) => ir.eq(x, y),
        _ => false,
    }
}

fn subx(i: usize, s: &str, repl: &str) -> R<String> {
    super::ext_f2b::sub_const(px(i), s, repl)
}
fn lower(s: &str) -> R<String> {
    super::ext_f2b::py_lower(s)
}
thread_local! {
    static TOC_ENTRY: std::cell::RefCell<super::rx::FxMap<String, (String, String)>> = Default::default();
}
/// The contents-list passes ask about the same lines again: each line of a document is worked out once.
pub fn toc_entry(t: &str) -> R<(String, String)> {
    if let Some(x) = TOC_ENTRY.with(|c| c.borrow().get(t).cloned()) {
        return Ok(x);
    }
    let x = toc_entry_new(t)?;
    TOC_ENTRY.with(|c| c.borrow_mut().insert(t.to_string(), x.clone()));
    Ok(x)
}
pub fn forget_toc_entries() {
    TOC_ENTRY.with(|c| *c.borrow_mut() = Default::default());
}
fn toc_entry_new(t: &str) -> R<(String, String)> {
    let t = subx(P::TCL_TAIL, strip(t), "")?;
    let m = rx::match_at_start(px(P::TCL_LABEL), &t)?;
    let (lab, rest) = match &m {
        Some(m) => {
            let g = m.group(1).unwrap_or_default();
            (lower(&g.chars().filter(|&c| !is_space(c)).collect::<String>())?, m.chars[m.end(0) as usize..].iter().collect::<String>())
        }
        None => (String::new(), t.clone()),
    };
    let words: String = rest.chars().filter(|&c| c != '_' && crate::unitab2::is_w(c)).collect();
    Ok((lab, lower(&words)?))
}
fn py_isdigit(c: char) -> R<bool> {
    if c.is_ascii_digit() || matches!(c, '\u{2460}'..='\u{249b}' | '\u{b2}' | '\u{b3}' | '\u{b9}') {
        return Ok(true);
    }
    if c.is_numeric() && !matches!(c, '\u{2160}'..='\u{2188}' | '\u{bc}'..='\u{be}' | '\u{3220}'..='\u{33ff}') {
        return Err(Bail("toc label digit".into()));
    }
    Ok(false)
}
fn ints(s: &str) -> R<Vec<i64>> {
    let mut out = vec![];
    let mut cur = String::new();
    for c in s.chars().chain(std::iter::once(' ')) {
        if c.is_ascii_digit() {
            cur.push(c);
        } else {
            if c.is_numeric() && py_isdigit(c).is_err() {
                return bail("toc label digit");
            }
            if !cur.is_empty() {
                out.push(cur.parse::<i64>().map_err(|_| Bail("big int".into()))?);
                cur.clear();
            }
        }
    }
    Ok(out)
}
fn label_before(a: &str, b: &str) -> R<bool> {
    let (Some(x), Some(y)) = (a.chars().next(), b.chars().next()) else { return Ok(false) };
    if py_isdigit(x)? && py_isdigit(y)? {
        return Ok(ints(a)? < ints(b)?);
    }
    let alpha = |c: char| crate::pyuni::isalpha(c) && !matches!(c, '\u{2160}'..='\u{2188}');
    Ok(a.chars().count() == 1 && b.chars().count() == 1 && alpha(x) && alpha(y) && a < b)
}
#[derive(Default)]
struct TocLines {
    key: HashMap<String, HashSet<String>>,
    lab: HashMap<String, Vec<String>>,
}
impl TocLines {
    fn add(&mut self, e: &(String, String)) {
        if !e.1.is_empty() {
            self.key.entry(e.1.clone()).or_default().insert(e.0.clone());
            self.lab.entry(e.0.clone()).or_default().push(e.1.clone());
        }
    }
    fn has(&self, e: &(String, String)) -> bool {
        let (n, t) = e;
        if t.is_empty() {
            return false;
        }
        if let Some(labs) = self.key.get(t) {
            if !labs.is_empty() && (n.is_empty() || labs.contains(n) || labs.contains("")) {
                return true;
            }
        }
        !n.is_empty() && clen(t) >= 5 && self.lab.get(n).map_or(false, |l| l.iter().any(|x| clen(x) >= 5 && (x.starts_with(t.as_str()) || t.starts_with(x.as_str()))))
    }
}
pub fn contents_ids(ir: &Ir, seq: &[NId], tocline: bool) -> R<HashSet<NId>> {
    let mut items = vec![];
    for &b in seq {
        let t = if is_p(ir, b)? { Some(strip(text(ir, b)?)) } else { None };
        items.push((b, t, t_is(ir, b, "break")?));
    }
    contents_core(&items, tocline)
}
pub fn contents_core<K: Copy + std::hash::Hash + Eq>(seq: &[(K, Option<&str>, bool)], tocline: bool) -> R<HashSet<K>> {
    let mut out = HashSet::new();
    let mut run: Vec<(K, &str)> = vec![];
    let close = |run: &mut Vec<(K, &str)>, out: &mut HashSet<K>| -> R<()> {
        if run.len() >= 4 && tocline {
            let mut seen = TocLines::default();
            for k in 0..run.len() {
                let t = run[k].1;
                let e = toc_entry(t)?;
                if !rx::is_search(px(P::PGNUM_END), t)? && seen.has(&e) {
                    run.truncate(k);
                    break;
                }
                seen.add(&e);
            }
        }
        if run.len() >= 4 {
            let mut pg: Vec<(usize, i64)> = vec![];
            for (k, &(_, tx_)) in run.iter().enumerate() {
                if let Some(m) = rx::search(px(P::PGNUM_END), tx_)? {
                    let n = ints(&m.group(1).unwrap_or_default())?;
                    pg.push((k, *n.first().ok_or_else(|| Bail("page number".into()))?));
                }
            }
            let distinct: HashSet<i64> = pg.iter().map(|x| x.1).collect();
            if pg.len() >= 3 && pg.len() * 2 >= run.len() && distinct.len() >= 2 && pg.windows(2).all(|w| w[1].1 >= w[0].1) {
                let mut ents = HashSet::new();
                for &(k, _) in &pg {
                    ents.insert(toc_entry(run[k].1)?);
                }
                if ents.len() * 2 > pg.len() {
                    let mut a = pg[0].0;
                    while a > 0 && num_family_name(run[a - 1].1)?.is_some() {
                        a -= 1;
                    }
                    out.extend(run[a..=pg[pg.len() - 1].0].iter().map(|x| x.0));
                }
            }
        }
        run.clear();
        Ok(())
    };
    for &(b, t, brk) in seq {
        if brk || t == Some("") {
            continue;
        }
        match t {
            Some(t) if clen(t) <= 100 && !t.contains('\n') => run.push((b, t)),
            _ => close(&mut run, &mut out)?,
        }
    }
    close(&mut run, &mut out)?;
    Ok(out)
}
struct Line {
    n: usize,
    b: NId,
    e: (String, String),
    head: bool,
}
pub fn contents_again(ir: &Ir, seq: &[NId], cands: &[NId], known: &HashSet<NId>) -> R<HashSet<NId>> {
    let cand: HashSet<NId> = cands.iter().copied().collect();
    let mut out = HashSet::new();
    let mut runs: Vec<Vec<Line>> = vec![];
    let mut head_seen = false;
    for &b in seq {
        if is_p(ir, b)? && clen(text(ir, b)?) <= 200 && rx::is_match(px(P::TCL_HEAD), strip(text(ir, b)?))? {
            head_seen = true;
            break;
        }
    }
    if !head_seen {
        let mut n = 0;
        for &b in seq {
            if !is_p(ir, b)? {
                continue;
            }
            let t = text(ir, b)?;
            let l = clen(t);
            if 0 < l && l <= 200 {
                let u = subx(P::TCL_TAIL, strip(t), "")?;
                if rx::is_match(px(P::TCL_LABEL), &u)? {
                    n += 1;
                    if n == 3 {
                        break;
                    }
                }
            }
        }
        if n < 3 {
            return Ok(out);
        }
    }
    let mut run: Vec<Line> = vec![];
    for (n, &b) in seq.iter().enumerate() {
        let t = if is_p(ir, b)? { Some(strip(text(ir, b)?)) } else { None };
        if t_is(ir, b, "break")? || t == Some("") {
            continue;
        }
        match t {
            Some(t) if clen(t) <= 120 && !t.contains('\n') => run.push(Line { n, b, e: toc_entry(t)?, head: rx::is_match(px(P::TCL_HEAD), t)? }),
            _ => {
                if run.len() >= 4 {
                    runs.push(std::mem::take(&mut run));
                } else {
                    run.clear();
                }
            }
        }
    }
    if run.len() >= 4 {
        runs.push(run);
    }
    if runs.is_empty() {
        return Ok(out);
    }
    let mut short: Option<Vec<(usize, bool, (String, String))>> = None;
    let mut old = TocLines::default();
    for run in &runs {
        let k = run.iter().position(|x| x.head);
        let mut ent: Vec<&Line> = vec![];
        let mut seen = TocLines::default();
        for x in &run[k.map_or(0, |k| k + 1)..] {
            if !known.contains(&x.b) && (seen.has(&x.e) || old.has(&x.e)) {
                break;
            }
            ent.push(x);
            seen.add(&x.e);
        }
        for x in run {
            if known.contains(&x.b) {
                old.add(&x.e);
            }
        }
        if ent.len() < 3 {
            continue;
        }
        let labelled = ent.iter().filter(|x| !x.e.0.is_empty()).count();
        if k.is_none() && labelled < 3 {
            continue;
        }
        let after = ent[ent.len() - 1].n;
        let mut later = TocLines::default();
        if short.is_none() {
            let mut v = vec![];
            for (n, &b) in seq.iter().enumerate() {
                if !is_p(ir, b)? {
                    continue;
                }
                let l = clen(strip(text(ir, b)?));
                if 0 < l && l <= 150 {
                    v.push((n, cand.contains(&b), toc_entry(text(ir, b)?)?));
                }
            }
            short = Some(v);
        }
        for (n, c, e) in short.as_ref().unwrap() {
            if *n > after && (k.is_some() || *c) {
                later.add(e);
            }
        }
        let mut hit: Vec<usize> = (0..ent.len()).filter(|&i| later.has(&ent[i].e)).collect();
        if ent.iter().filter(|x| cand.contains(&x.b)).count() * 2 <= ent.len() {
            while let Some(&h) = hit.last() {
                if cand.contains(&ent[h].b) && !known.contains(&ent[h].b) {
                    hit.pop();
                } else {
                    break;
                }
            }
        }
        if hit.len() < 3 {
            continue;
        }
        let (mut a, mut z) = (hit[0], hit[hit.len() - 1]);
        if 2 * hit.len() < z - a + 1 || (k.is_none() && (hit.len() < 4 || 10 * hit.len() < 7 * (z - a + 1) || hit.iter().filter(|&&i| !ent[i].e.0.is_empty()).count() < 3)) {
            continue;
        }
        while a > 0 && label_before(&ent[a - 1].e.0, &ent[a].e.0)? {
            a -= 1;
        }
        while z + 1 < ent.len() && label_before(&ent[z].e.0, &ent[z + 1].e.0)? {
            z += 1;
        }
        for x in &ent[a..=z] {
            out.insert(x.b);
            old.add(&x.e);
        }
    }
    Ok(out)
}
fn toc_styled(ir: &Ir, b: NId) -> R<bool> {
    let Some(p) = sub(ir, b, PINFO)? else { return Ok(false) };
    for k in [STYLE_NAME, sym("pstyle")] {
        let s = match ir.get(p, k) {
            None => continue,
            Some(Val::Str(s)) => s,
            Some(v) if !ir.truthy(v) => continue,
            Some(_) => return bail("style name type"),
        };
        if rx::is_match(px(P::TOC_STYLE), strip(s))? {
            return Ok(true);
        }
    }
    Ok(false)
}
pub fn contents_styled(ir: &Ir, seq: &[NId]) -> R<HashSet<NId>> {
    let mut out = HashSet::new();
    let mut run: Vec<NId> = vec![];
    let end = |ir: &Ir, run: &mut Vec<NId>, out: &mut HashSet<NId>| -> R<()> {
        if run.len() >= 3 {
            let mut n = 0;
            for &x in run.iter() {
                if rx::is_search(px(P::ENDNUM), text(ir, x)?)? {
                    n += 1;
                }
            }
            if 2 * n >= run.len() {
                out.extend(run.iter().copied());
            }
        }
        run.clear();
        Ok(())
    };
    for &b in seq {
        let p = is_p(ir, b)?;
        if (p || t_is(ir, b, "break")?) && strip(text(ir, b)?).is_empty() {
            continue;
        }
        if p && toc_styled(ir, b)? {
            run.push(b);
            continue;
        }
        end(ir, &mut run, &mut out)?;
    }
    end(ir, &mut run, &mut out)?;
    Ok(out)
}

pub fn is_question(t: &str) -> R<bool> {
    let t = strip(t);
    if rx::is_search(px(P::QMARK), t)? {
        return Ok(true);
    }
    Ok((num_family_name(t)?.is_some() || rx::is_match(px(P::QPREFIX), t)?) && rx::is_search(px(P::QUESTION), t)?)
}
pub fn annex(ir: &Ir, c: NId) -> R<bool> {
    let t = strip(text(ir, c)?);
    Ok(rx::is_match(px(P::ANNEX_ID), t)? || rx::is_match(px(P::ANNEX_WIDE), t)? || rx::is_match(px(P::ANNEX_OWN), t)?)
}
fn isupper_str(t: &str) -> bool {
    t.chars().any(|c| crate::pyuni::isupper(c)) && !t.chars().any(|c| crate::pyuni::islower(c))
}
pub fn guess_filter(cx: &mut Cx, cands: Vec<NId>, seq: &[NId], body_sz: f64) -> R<Vec<NId>> {
    let tocline = cx.hc.on("tocline")?;
    let addrline = cx.hc.on("addrline")?;
    let twoparts = cx.hc.on("twoparts")?;
    let is_title_k = sym("is_title");
    let ir = &cx.ir;
    let order: HashMap<NId, usize> = seq.iter().enumerate().map(|(n, &x)| (x, n)).collect();
    let free = |c: NId| !ir.gtruthy(c, _AUTHLV) && !ir.gtruthy(c, OUTLINE) && !ir.gtruthy(c, is_title_k) && !ir.gtruthy(c, _BANNER) && order.contains_key(&c);
    let look = |c: NId| -> R<(bool, String)> {
        let a = align(ir, c)?;
        Ok((bold(ir, c)?, if a == "CENTER" || a == "RIGHT" || a == "END" { a } else { String::new() }))
    };
    let mut drop: HashSet<NId> = HashSet::new();
    let toc: HashSet<NId> = if tocline { seq.iter().copied().filter(|&b| ir.gtruthy(b, sym("_tocl"))).collect() } else { contents_ids(ir, seq, false)? };
    let mut first = true;
    for &c in &cands {
        let t = strip(text(ir, c)?);
        if free(c) && rx::is_match(sx(S::caption()), t)? {
            drop.insert(c);
        } else if free(c) && toc.contains(&c) {
            drop.insert(c);
        } else if free(c) && t.starts_with('\u{a9}') {
            drop.insert(c);
        } else if free(c) && rx::is_search(px(P::ADDRESS), t)? && addrline {
            drop.insert(c);
        } else if free(c) && matches!(align(ir, c)?.as_str(), "RIGHT" | "END") && num_family_name(t)?.is_none() && !annex(ir, c)? && !first && size(ir, c, body_sz)? < 1.3 * body_sz {
            drop.insert(c);
        } else {
            first = false;
        }
    }
    let ids: HashSet<NId> = cands.iter().copied().collect();
    if cands.len() as i64 - drop.len() as i64 >= 2 {
        let nod = |c: NId| -> R<String> {
            let t: String = text(ir, c)?.chars().filter(|&ch| !is_space(ch)).collect();
            subx(P::NUMS, &t, "#")
        };
        for idx in (0..seq.len()).rev() {
            let x = seq[idx];
            let xp = is_p(ir, x)?;
            if xp && (strip(text(ir, x)?).is_empty() || matches!(ir.get(x, ROLE), Some(Val::Str(r)) if matches!(&**r, "header" | "footer" | "footnote"))) {
                continue;
            }
            if xp && ids.contains(&x) && (drop.contains(&x) || (free(x) && !annex(ir, x)?)) {
                if !drop.contains(&x) {
                    let nx = nod(x)?;
                    let mut twins = vec![];
                    for &c in &cands {
                        if c != x && free(c) && nod(c)? == nx {
                            twins.push(c);
                        }
                    }
                    let mut up = None;
                    for &y in seq[..order[&x]].iter().rev() {
                        if !blank_p(ir, y)? {
                            up = Some(y);
                            break;
                        }
                    }
                    let signed = match up {
                        Some(u) if is_p(ir, u)? => rx::is_match(px(P::DATE_LINE), strip(text(ir, u)?))?,
                        _ => false,
                    };
                    let xt = strip(text(ir, x)?);
                    if !(rx::is_search(px(P::CLOSING), xt)? || rx::is_match(px(P::CONTACT_RE), xt)? || signed) {
                        let mut heading_like = twins.is_empty() && (size(ir, x, body_sz)? >= body_sz + 1.0 || num_family_name(text(ir, x)?)?.is_some());
                        if !heading_like {
                            let (lx, sxz) = (look(x)?, size(ir, x, body_sz)?);
                            for &c in &cands {
                                if c != x && !drop.contains(&c) && !twins.contains(&c) && look(c)? == lx && (size(ir, c, body_sz)? - sxz).abs() < 0.3 {
                                    heading_like = true;
                                    break;
                                }
                            }
                        }
                        if heading_like {
                            break;
                        }
                    }
                    if !twins.is_empty() {
                        let pic = |c: NId| -> R<bool> {
                            let k = order[&c];
                            let mut before = None;
                            for &z in seq[..k].iter().rev() {
                                if !blank_p(ir, z)? {
                                    before = Some(z);
                                    break;
                                }
                            }
                            let after = super::fam_f2b::next_content(ir, seq, k)?;
                            for y in [before, after].into_iter().flatten() {
                                if t_is(ir, y, "figure")? {
                                    return Ok(true);
                                }
                            }
                            Ok(false)
                        };
                        let mut all = true;
                        for &c in &twins {
                            if !pic(c)? {
                                all = false;
                                break;
                            }
                        }
                        if !all {
                            break;
                        }
                        drop.extend(twins.iter().copied());
                    }
                    drop.insert(x);
                }
                continue;
            }
            if xp && matches!(align(ir, x)?.as_str(), "RIGHT" | "END") && !ir.gtruthy(x, LIST) {
                continue;
            }
            break;
        }
    }
    let left: Vec<NId> = cands.iter().copied().filter(|c| !drop.contains(c)).collect();
    if left.len() >= 4 && free(left[1]) && align(ir, left[1])? == "CENTER" && num_family_name(text(ir, left[1])?)?.is_none() && !annex(ir, left[1])?
        && !rx::is_match(px(P::ANNEX_WORD), strip(text(ir, left[0])?))? && page_eq(ir, left[0], left[1])
    {
        let c = left[1];
        let i1 = order[&c];
        if let Some(&i0) = order.get(&left[0]) {
            let mut between = false;
            for &x in seq.iter().take(i1).skip(i0 + 1) {
                if !blank_p(ir, x)? {
                    between = true;
                    break;
                }
            }
            let mut nx = None;
            for &x in &seq[i1 + 1..] {
                if !blank_p(ir, x)? {
                    nx = Some(x);
                    break;
                }
            }
            if !between && nx.map_or(false, |x| ids.contains(&x)) {
                let sc = size(ir, c, body_sz)?;
                let mut all = true;
                for &x in &left[2..] {
                    if !(size(ir, x, body_sz)? < sc) {
                        all = false;
                        break;
                    }
                }
                if all && size(ir, left[0], body_sz)? > sc {
                    drop.insert(c);
                }
            }
        }
    }
    let left: Vec<NId> = cands.iter().copied().filter(|c| !drop.contains(c)).collect();
    let mut lone = vec![];
    for &c in &left {
        if !(free(c) && !annex(ir, c)? && size(ir, c, body_sz)? < body_sz + 0.75 && num_family_name(text(ir, c)?)?.is_none() && !ir.gtruthy(c, BANNER)) {
            continue;
        }
        let src = match ir.get(c, HINFO) {
            None => None,
            Some(Val::Node(n)) => match ir.get(*n, SRC) {
                Some(Val::Str(s)) => Some(s.clone()),
                _ => None,
            },
            Some(_) => return bail("hinfo type"),
        };
        let ok = match src.as_deref() {
            Some("bold") => true,
            Some("attach") => !rx::is_search(px(P::NOBR), text(ir, c)?)?,
            _ => false,
        };
        if ok {
            lone.push(c);
        }
    }
    let mut strong = 0;
    for &c in &left {
        if size(ir, c, body_sz)? >= body_sz + 1.0 || num_family_name(text(ir, c)?)?.is_some() || ir.gtruthy(c, _AUTHLV) {
            strong += 1;
        }
    }
    if (1..=2).contains(&lone.len()) && strong >= 3 {
        let at: Vec<usize> = left.iter().enumerate().filter(|(_, c)| lone.contains(c)).map(|(n, _)| n).collect();
        let parts = twoparts && lone.len() == 2 && at.len() > 1 && at[1] == at[0] + 1 && look(lone[0])? == look(lone[1])? && (size(ir, lone[0], body_sz)? - size(ir, lone[1], body_sz)?).abs() < 0.3;
        for &c in &lone {
            let k = *order.get(&c).ok_or_else(|| Bail("KeyError order".into()))?;
            let Some(nx) = super::fam_f2b::next_content(ir, seq, k)? else { continue };
            if !is_p(ir, nx)? || ids.contains(&nx) || bold(ir, nx)? {
                continue;
            }
            let t = strip(text(ir, c)?);
            let key = lower(&t.chars().filter(|&ch| crate::unitab2::is_w(ch)).collect::<String>())?;
            if count_norm(ir, seq, &key, 2)? >= 2 {
                continue;
            }
            let mut pv = None;
            for &x in seq[..k].iter().rev() {
                if !blank_p(ir, x)? {
                    pv = Some(x);
                    break;
                }
            }
            let first_ch = t.chars().next();
            if rx::is_match(sx(S::BRACKET_RE), t)? || first_ch.map_or(true, |ch| "<\u{3008}[\u{3010}".contains(ch)) || align(ir, c)? == "CENTER" {
                continue;
            }
            let hd = left.iter().rev().copied().find(|h| order.get(h).copied().unwrap_or(k) < k && !lone.contains(h));
            let mut peers = 0;
            if let Some(hd) = hd {
                let (hf, hs) = (num_family_name(text(ir, hd)?)?, size(ir, hd, body_sz)?);
                for &h in &left {
                    if h == hd || lone.contains(&h) {
                        continue;
                    }
                    let f = num_family_name(text(ir, h)?)?;
                    if (f.is_some() && f == hf) || (size(ir, h, body_sz)? - hs).abs() < 0.3 {
                        peers += 1;
                    }
                }
            }
            let mut inside = false;
            if let Some(hd) = hd {
                if peers > 0 {
                    let numbered = num_family_name(text(ir, hd)?)?.is_some();
                    inside = (size(ir, hd, body_sz)? >= size(ir, c, body_sz)? + 1.0 || numbered) && (hd != left[0] || numbered || peers >= 2);
                }
            }
            let hangul = rx::is_search(px(P::HANGUL), t)?;
            let short = clen(t) <= if hangul { 12 } else { 24 } && split_ws_count(t) <= 4 && !(isupper_str(t) && rx::findall_count(px(P::UPPERAZ), t)? >= 4) && !rx::is_search(px(P::DIGIT), t)?;
            if is_question(t)? {
                continue;
            }
            let ordered = |x: Option<NId>| -> R<bool> {
                Ok(match x {
                    Some(x) if is_p(ir, x)? => match sub(ir, x, LIST)? {
                        Some(n) => ir.gtruthy(n, ORDERED),
                        None => false,
                    },
                    _ => false,
                })
            };
            let (lp, ln) = (ordered(pv)?, ordered(Some(nx))?);
            let (lc, sc) = (look(c)?, size(ir, c, body_sz)?);
            let mut twin = false;
            for &h in &left {
                if !lone.contains(&h) && look(h)? == lc && (size(ir, h, body_sz)? - sc).abs() < 0.3 {
                    twin = true;
                    break;
                }
            }
            let letters = rx::findall_count(px(P::NOTNUMALPHA), t)?;
            let nonspace = t.chars().filter(|&ch| !is_space(ch)).count();
            let mut out = (clen(t) >= 15 && rx::is_search(sx(S::SENT_END), t)?) || t.ends_with(':') || t.ends_with('\u{ff1a}') || rx::is_match(sx(S::KV_RE), t)? || rx::is_match(px(P::CONTACT_RE), t)? || 3 * letters < nonspace;
            if !out && !twin && lp && ln {
                let (a, b) = (toc_entry(text(ir, pv.unwrap())?)?.0, toc_entry(text(ir, nx)?)?.0);
                out = label_before(&a, &b)?;
            }
            if out || (!twin && inside && short && !parts) {
                drop.insert(c);
            }
        }
    }
    Ok(if drop.is_empty() { cands } else { cands.into_iter().filter(|c| !drop.contains(c)).collect() })
}

pub fn word_filters(cx: &mut Cx, seq: &[NId], blocks: LId, mut cands: Vec<NId>, body_sz: f64, body_bold: bool) -> R<Vec<NId>> {
    let word = cx.hc.fmt_in(&["docx", "doc", "rtf", "odt", "hwp", "hwpx"]);
    if cx.hc.fmt_in(&["docx", "doc", "odt", "rtf"]) && cx.hc.on("drawlabel")? && !cands.is_empty() {
        let labels = super::p1_decl::drawing_labels(cx, blocks, body_sz)?;
        for &b in &labels {
            cx.ir.set(b, sym("_drawn"), Val::Bool(true));
        }
        cands.retain(|&c| !cx.ir.gtruthy(c, sym("_drawn")));
    }
    let guessed_all: Vec<NId> = cands.clone();
    let raw = (
        cands.iter().filter(|&&c| cx.ir.gtruthy(c, _AUTHLV)).count() as i64,
        cands.iter().filter(|&&c| !cx.ir.gtruthy(c, _AUTHLV) && !cx.ir.gtruthy(c, sym("is_title"))).count() as i64,
    );
    if !word {
        return super::p1_decl::declared_cands(cx, cands, seq, blocks, body_sz, body_bold, raw);
    }
    if cx.hc.on_cfg("tocline")? {
        let tocline = cx.hc.on("tocline")?;
        let mut tl = contents_ids(&cx.ir, seq, tocline)?;
        let again = contents_again(&cx.ir, seq, &cands, &tl)?;
        tl.extend(again);
        if cx.hc.on_cfg("tocstyle")? {
            tl.extend(contents_styled(&cx.ir, seq)?);
        }
        for &b in seq {
            if tl.contains(&b) && !rx::is_match(px(P::TCL_HEAD), strip(text(&cx.ir, b)?))? {
                cx.ir.set(b, sym("_tocl"), Val::Bool(true));
                cx.ir.set(b, _TOCNEST, Val::Bool(true));
            }
        }
        cands.retain(|&c| !cx.ir.gtruthy(c, sym("_tocl")));
    }
    if cx.hc.on_cfg("guessnot")? {
        cands = guess_filter(cx, cands, seq, body_sz)?;
    }
    if cx.hc.on("numrow")? {
        let mut nr = vec![];
        for &c in &cands {
            if !cx.ir.gtruthy(c, _AUTHLV) && rx::is_match(px(P::NUMROW), strip(text(&cx.ir, c)?))? {
                nr.push(c);
            }
        }
        for &c in &nr {
            cx.ir.pop(c, HINFO);
        }
        cands.retain(|c| !nr.contains(c));
    }
    if cx.hc.on("remarkline")? {
        let mut rl = vec![];
        for &c in &cands {
            if !cx.ir.gtruthy(c, sym("is_title")) && rx::is_match(px(P::REMARK_LINE), strip(text(&cx.ir, c)?))? {
                rl.push(c);
            }
        }
        for &c in &rl {
            cx.ir.pop(c, HINFO);
        }
        cands.retain(|c| !rl.contains(c));
    }
    if !cands.is_empty() {
        let (long, series, kin) = (cx.hc.on("farline")?, cx.hc.on("wordseries")?, cx.hc.on("lookkin")?);
        if long || series || kin {
            let kept: HashSet<NId> = cands.iter().copied().collect();
            let refused: HashSet<NId> = guessed_all.iter().copied().filter(|c| !kept.contains(c)).collect();
            cands = super::p1_decl::titlekin_add(cx, cands, seq, body_sz, body_bold, long, series, kin, &refused)?;
        }
    }
    let cands = super::p1_decl::declared_cands(cx, cands, seq, blocks, body_sz, body_bold, raw)?;
    super::p1_decl::mid_title_cands(cx, cands, seq, blocks, body_sz, body_bold)
}

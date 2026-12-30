// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use super::api::*;
use super::f5c_base::{is_head, HT};
use super::fam_tables as T;
use super::ir::*;
use super::p1_guess::px;
use super::p1_pats as P;
use super::rx::{self, Rx};
use super::rxdata::structure as S;
use super::sym::*;
use crate::util::{strip, R};
use std::collections::{HashMap, HashSet};

fn srx(i: usize) -> Rx {
    Rx(S::PATS, i)
}
fn size(ir: &Ir, b: NId) -> R<f64> {
    T::style_f(ir, b, SIZE, 0.0)
}
fn bold(ir: &Ir, b: NId) -> R<bool> {
    Ok(match T::style_get(ir, b, BOLD)? {
        Some(v) => ir.truthy(&v),
        None => false,
    })
}
fn text<'a>(ir: &'a Ir, b: NId) -> R<&'a str> {
    ir.str_or(b, TEXT, "")
}
fn pget(ir: &Ir, b: NId, k: Sym) -> R<Option<Val>> {
    Ok(match ir.get(b, PINFO) {
        Some(Val::Node(n)) => ir.get(*n, k).cloned(),
        _ => None,
    })
}
fn pstr(ir: &Ir, b: NId, k: Sym) -> R<Option<String>> {
    Ok(match pget(ir, b, k)? {
        Some(Val::Str(s)) => Some(s.to_string()),
        _ => None,
    })
}
fn font(ir: &Ir, b: NId) -> R<Option<String>> {
    Ok(match T::style_get(ir, b, FONT)? {
        Some(Val::Str(s)) => Some(s.to_string()),
        _ => None,
    })
}
pub fn title_pair(ir: &Ir, a: NId, b: NId) -> R<bool> {
    let (x, y) = (pstr(ir, a, sym("style_name"))?, pstr(ir, b, sym("style_name"))?);
    let (at, bt) = (text(ir, a)?, text(ir, b)?);
    Ok(rx::is_match(px(P::ST_TITLE_STYLE), x.as_deref().unwrap_or(""))?
        && x == y
        && T::style_get(ir, a, SIZE)?.map(|v| numf(&v)).transpose()? == T::style_get(ir, b, SIZE)?.map(|v| numf(&v)).transpose()?
        && bold(ir, a)? == bold(ir, b)?
        && !ir.gtruthy(a, LIST)
        && !ir.gtruthy(b, LIST)
        && !strip(at).is_empty()
        && !strip(bt).is_empty()
        && !rx::is_search(srx(S::SENT_END), at)?
        && !at.trim_end_matches(crate::util::is_space).ends_with(|c| c == ':' || c == '\u{ff1a}')
        && clen(at) + clen(bt) <= 100
        && !ir.gtruthy(b, sym("gap")))
}
pub fn title_run(ir: &Ir, a: NId, b: NId, body: f64) -> R<bool> {
    let runs: Vec<Val> = match pget(ir, a, sym("rsegs"))? {
        Some(Val::List(l)) => ir.list(l).clone(),
        Some(Val::Tuple(t)) => t.to_vec(),
        _ => vec![],
    };
    if !(pstr(ir, a, ALIGN)?.as_deref() == Some("CENTER") && pstr(ir, b, ALIGN)?.as_deref() == Some("CENTER") && runs.len() > 1) {
        return Ok(false);
    }
    let last = match &runs[runs.len() - 1] {
        Val::Tuple(t) => t.get(1).cloned(),
        Val::List(l) => ir.list(*l).get(1).cloned(),
        _ => None,
    };
    let Some(last) = last else { return bail("rsegs") };
    let (sa, sb) = (size(ir, a)?, size(ir, b)?);
    Ok((numf(&last)? - sb).abs() < 0.3
        && 0.3 <= sa - sb
        && sa - sb <= 1.5
        && sb >= 1.3 * body
        && font(ir, a)? == font(ir, b)?
        && bold(ir, a)? == bold(ir, b)?
        && !ir.gtruthy(a, LIST)
        && !ir.gtruthy(b, LIST)
        && !rx::is_match(srx(S::BULLET_RE), text(ir, b)?)?
        && !rx::is_search(srx(S::SENT_END), text(ir, a)?)?
        && clen(text(ir, a)?) + clen(text(ir, b)?) <= 100)
}
pub fn contents_title(t: &str) -> R<bool> {
    rx::is_match(px(P::LR_CONTENTSTITLE), strip(t))
}
fn role_para_default(ir: &Ir, b: NId) -> bool {
    match ir.get(b, ROLE) {
        None => true,
        Some(Val::Str(r)) => &**r == "paragraph",
        _ => false,
    }
}
fn isp(ir: &Ir, b: NId) -> bool {
    matches!(ir.get(b, T), Some(Val::Str(s)) if &**s == "p")
}
pub fn join_dash_wrap(cx: &mut Cx, bl: LId) -> R<LId> {
    let src = cx.ir.list(bl).clone();
    let mut out: Vec<Val> = vec![];
    for bv in &src {
        let Val::Node(b) = bv else { return bail("block type") };
        let b = *b;
        match cx.ir.get(b, T) {
            Some(Val::Str(t)) if &**t == "box" => {
                let kl = cx.ir.req_list(b, KIDS)?;
                let nk = join_dash_wrap(cx, kl)?;
                cx.ir.set(b, KIDS, Val::List(nk));
            }
            Some(Val::Str(t)) if &**t == "table" => {
                let rows = T::rows_lists(&cx.ir, b)?;
                for c in T::rows_nodes(&cx.ir, &rows)?.into_iter().flatten() {
                    let kl = cx.ir.req_list(c, KIDS)?;
                    let nk = join_dash_wrap(cx, kl)?;
                    cx.ir.set(c, KIDS, Val::List(nk));
                }
            }
            _ => {}
        }
        if let Some(Val::Node(a)) = out.last().cloned() {
            if dash_pair(&cx.ir, a, b)? {
                let tb = strip(text(&cx.ir, b)?).to_string();
                let nt = format!("{} {}", text(&cx.ir, a)?.trim_end_matches(crate::util::is_space), tb);
                cx.ir.set(a, TEXT, vstr(&nt));
                continue;
            }
        }
        out.push(bv.clone());
    }
    if cx.hc.on("dashframe")? {
        for bv in out.clone() {
            let Val::Node(b) = bv else { continue };
            let Some(Val::Node(ls)) = cx.ir.get(b, LIST).cloned() else { continue };
            if !cx.ir.gtruthy(b, LIST) || cx.ir.gtruthy(ls, sym("ordered")) {
                continue;
            }
            let t = strip(text(&cx.ir, b)?).to_string();
            let mark = strip(cx.ir.str_or(ls, sym("marker"), "")?).to_string();
            if !matches!(mark.as_str(), "-" | "\u{2013}" | "\u{2014}") || clen(&t) > 200 || t.contains('\n') {
                continue;
            }
            let cs: Vec<char> = t.chars().collect();
            let n = cs.len();
            let m = mark.chars().next().unwrap_or('-');
            if !(n >= 3 && cs[n - 1] == m && crate::util::is_space(cs[n - 2]) && cs[..n - 1].iter().any(|&c| !crate::util::is_space(c))) {
                continue;
            }
            let head = &cs[..n.saturating_sub(2)];
            if head.windows(3).any(|w| crate::util::is_space(w[0]) && w[1] == m && crate::util::is_space(w[2])) {
                continue;
            }
            cx.ir.set(b, TEXT, vstr(&format!("{mark} {t}")));
            cx.ir.pop(b, LIST);
        }
    }
    Ok(cx.ir.new_list(out))
}
fn dash_pair(ir: &Ir, a: NId, b: NId) -> R<bool> {
    if !(isp(ir, a) && isp(ir, b) && role_para_default(ir, a) && role_para_default(ir, b)) || ir.gtruthy(b, LIST) {
        return Ok(false);
    }
    let al = match ir.get(a, LIST) {
        Some(Val::Node(n)) if ir.gtruthy(a, LIST) => Some(*n),
        _ => None,
    };
    if al.map_or(false, |n| ir.gtruthy(n, sym("ordered"))) {
        return Ok(false);
    }
    let (ta, tb) = (strip(text(ir, a)?), strip(text(ir, b)?));
    let mark = match al {
        Some(n) => ir.str_or(n, sym("marker"), "")?.chars().next(),
        None => ta.chars().next(),
    };
    let (sa, sb) = (size(ir, a)?, size(ir, b)?);
    Ok(matches!(mark, Some('-' | '\u{2013}' | '\u{2014}'))
        && rx::is_search(px(P::ST_DASH_CLOSE), tb)?
        && !rx::is_search(px(P::ST_DASH_CLOSE), ta)?
        && (al.is_some() || rx::is_match(px(P::ST_DASH_OPEN), ta)?)
        && clen(ta) + clen(tb) <= 200
        && !rx::is_match(srx(S::BULLET_RE), tb)?
        && !rx::is_match(px(P::DW_NUM), tb)?
        && !rx::is_match(srx(S::NOTE_RE), tb)?
        && !rx::is_search(srx(S::SENT_END), ta)?
        && !ta.contains('\t')
        && !tb.contains('\t')
        && 0.7 * sa <= sb
        && sb < sa + 0.3
        && bold(ir, a)? == bold(ir, b)?)
}
fn off_frame(ir: &Ir, rows: &[Vec<NId>], ri: usize) -> R<bool> {
    let mut v = vec![];
    for r in rows {
        let mut row = vec![];
        for &c in r {
            row.push(match T::bv_of(ir, c)? {
                None => None,
                Some(x) => Some(x.iter().take(3).any(|y| ir.truthy(y))),
            });
        }
        v.push(row);
    }
    let cut = (ri + 1).min(v.len());
    Ok(v[..cut].iter().flatten().all(|x| *x == Some(false)) && v[cut..].iter().flatten().any(|x| *x == Some(true)))
}
pub fn keep_row(ir: &Ir, b: NId, rows: &[Vec<NId>], ps: &[Val], ri: usize) -> R<bool> {
    let inbody = ir.gtruthy(b, sym("_inbody"));
    if inbody && off_frame(ir, rows, ri)? {
        return Ok(false);
    }
    if matches!(ir.get(b, sym("_inbody")), Some(Val::Str(s)) if &**s == "middle") {
        for part in [&rows[..ri.min(rows.len())], &rows[(ri + 1).min(rows.len())..]] {
            let mut any = false;
            for &c in part.iter().flatten() {
                if T::has_content(ir, c)? {
                    any = true;
                    break;
                }
            }
            if !any {
                return Ok(false);
            }
        }
    }
    let mut keep = vec![];
    for k in ps {
        let Val::Node(n) = k else { return bail("block type") };
        if !isp(ir, *n) || !strip(text(ir, *n)?).is_empty() {
            keep.push(*n);
        }
    }
    if !inbody || keep.len() != 1 || !isp(ir, keep[0]) || ir.gtruthy(keep[0], OUTLINE) {
        return Ok(false);
    }
    let t = strip(text(ir, keep[0])?);
    Ok(clen(t) <= 60 && !t.contains('\n') && !rx::is_search(srx(S::SENT_END), t)? && !rx::is_match(srx(S::NOTE_RE), t)?)
}
pub fn short_sublist_run(cx: &Cx, run: &[(NId, usize)], allb: &[NId], sibs: &HashSet<NId>) -> R<bool> {
    let ir = &cx.ir;
    let look = |b: NId| -> R<(f64, bool)> { Ok((size(ir, b)?, bold(ir, b)?)) };
    let mut sz = f64::MIN;
    for x in run {
        sz = sz.max(look(x.0)?.0);
    }
    for x in run {
        if look(x.0)?.1 || clen(strip(text(ir, x.0)?)) > 60 {
            return Ok(false);
        }
    }
    if title_like_run(cx, run, allb)? {
        return Ok(false);
    }
    let mut n = 0;
    for &x in allb {
        if isp(ir, x) && is_head(ir, x) && !sibs.contains(&x) && (ir.gtruthy(x, _AUTHLV) || look(x)?.1 || look(x)?.0 >= sz + 1.0) {
            n += 1;
        }
    }
    if n < 2 {
        return Ok(false);
    }
    for (k, &(_, i)) in run.iter().enumerate() {
        for &x in &allb[i + 1..] {
            if sibs.contains(&x) {
                break;
            }
            let p = isp(ir, x);
            let t = if p { strip(text(ir, x)?) } else { "" };
            if matches!(ir.get(x, T), Some(Val::Str(s)) if &**s == "break") || (p && t.is_empty()) {
                continue;
            }
            let ok = p && !is_head(ir, x) && clen(t) <= 60 && !rx::is_search(ht_sent(), t)? && (ir.gtruthy(x, LIST) || rx::is_match(px(P::HT_MARKED), t)?);
            if !ok {
                if k == run.len() - 1 {
                    break;
                }
                return Ok(false);
            }
        }
    }
    Ok(true)
}
fn title_like_run(cx: &Cx, run: &[(NId, usize)], allb: &[NId]) -> R<bool> {
    let ir = &cx.ir;
    if run.iter().all(|x| ir.gtruthy(x.0, sym("_tocl"))) {
        return Ok(false);
    }
    let mut q = 0;
    for x in run {
        q += super::p1_guess::is_question(text(ir, x.0)?)? as usize;
    }
    let boxed = HT.with(|h| {
        let h = h.borrow();
        run.iter().filter(|x| h.container.get(&x.0).map_or(false, |&v| v != 0)).count()
    });
    if q >= 2 || boxed * 2 > run.len() {
        return Ok(true);
    }
    let ids: HashSet<NId> = run.iter().map(|x| x.0).collect();
    let mut order: Vec<u64> = vec![];
    let mut count: HashMap<u64, usize> = HashMap::new();
    for &x in allb {
        if isp(ir, x) && !ids.contains(&x) && !is_head(ir, x) && !strip(text(ir, x)?).is_empty() {
            let s = size(ir, x)?;
            if s != 0.0 {
                let k = s.to_bits();
                if !count.contains_key(&k) {
                    order.push(k);
                }
                *count.entry(k).or_insert(0) += 1;
            }
        }
    }
    let mut best: Option<(u64, usize)> = None;
    for k in order {
        if best.map_or(true, |b| count[&k] > b.1) {
            best = Some((k, count[&k]));
        }
    }
    let Some((under, _)) = best else { return Ok(false) };
    let mut mn = f64::MAX;
    for x in run {
        mn = mn.min(size(ir, x.0)?);
    }
    Ok(mn >= f64::from_bits(under) + 1.0)
}

fn is_auth(ir: &Ir, b: NId) -> R<bool> {
    if !isp(ir, b) || ir.gtruthy(b, IN_CELL) || ir.gtruthy(b, LIST) || strip(text(ir, b)?).is_empty() {
        return Ok(false);
    }
    Ok(ir.gtruthy(b, OUTLINE) || rx::is_search(srx(S::HEADSTYLE_RE), pstr(ir, b, sym("style_name"))?.as_deref().unwrap_or(""))?)
}
pub fn frame_lead(cx: &mut Cx, mut cands: Vec<NId>, blocks: LId, seq: &[NId], body: f64) -> R<Vec<NId>> {
    if cands.is_empty() {
        return Ok(cands);
    }
    let mut first = None;
    for (i, &b) in seq.iter().enumerate() {
        if is_auth(&cx.ir, b)? {
            first = Some(i);
            break;
        }
    }
    let Some(first) = first else { return Ok(cands) };
    if cx.hc.on_cfg("lethead")? {
        let ir = &cx.ir;
        let fsz = size(ir, seq[first])?;
        let pos: HashMap<NId, usize> = seq.iter().enumerate().map(|(i, &b)| (b, i)).collect();
        let mut keep = vec![];
        for &c in &cands {
            let style_src = matches!(ir.get(c, HINFO), Some(Val::Node(h)) if matches!(ir.get(*h, SRC), Some(Val::Str(v)) if &**v == "style"));
            if pos.get(&c).map_or(false, |&p| p < first) && style_src && !is_auth(ir, c)? && !ir.gtruthy(c, LIST) && size(ir, c)? < fsz - 0.5 {
                continue;
            }
            keep.push(c);
        }
        cands = keep;
    }
    if !cx.hc.on_cfg("framelead")? {
        return Ok(cands);
    }
    fn walk(ir: &Ir, bl: LId, one: Option<NId>, lead: &mut HashMap<NId, NId>) -> R<()> {
        for x in ir.list(bl) {
            let Val::Node(x) = x else { return bail("block type") };
            let x = *x;
            match ir.get(x, T) {
                Some(Val::Str(t)) if &**t == "box" => {
                    let b = if matches!(ir.get(x, sym("from")), Some(Val::Str(f)) if &**f == "table1x1") { Some(x) } else { None };
                    if let Some(Val::List(k)) = ir.get(x, KIDS) {
                        walk(ir, *k, b, lead)?;
                    }
                }
                Some(Val::Str(t)) if &**t == "p" => {
                    if let Some(o) = one {
                        lead.insert(x, o);
                    }
                }
                _ => {}
            }
        }
        Ok(())
    }
    let ir = &cx.ir;
    let mut lead = HashMap::new();
    walk(ir, blocks, None, &mut lead)?;
    let mut keep = vec![];
    for &c in &cands {
        if let Some(&bx) = lead.get(&c) {
            let bold_src = matches!(ir.get(c, HINFO), Some(Val::Node(h)) if matches!(ir.get(*h, SRC), Some(Val::Str(v)) if &**v == "bold"));
            let sz = match T::style_get(ir, c, SIZE)? {
                Some(v) => numf(&v)?,
                None => body,
            };
            if bold_src && sz <= body + 0.25 {
                let Some(Val::List(k)) = ir.get(bx, KIDS) else { return bail("box kids") };
                let mut kids = vec![];
                for x in ir.list(*k) {
                    let Val::Node(x) = x else { return bail("block type") };
                    if !isp(ir, *x) || !strip(text(ir, *x)?).is_empty() {
                        kids.push(*x);
                    }
                }
                if kids.len() >= 2 && kids[0] == c {
                    continue;
                }
            }
        }
        keep.push(c);
    }
    Ok(keep)
}

pub fn plain_list_circ(cx: &Cx, cands: &[NId], allb: &[NId]) -> R<HashSet<NId>> {
    let ir = &cx.ir;
    let pos: HashMap<NId, usize> = allb.iter().enumerate().map(|(i, &b)| (b, i)).collect();
    let ids: HashSet<NId> = cands.iter().copied().collect();
    let fam = |b: NId| -> R<Option<i64>> { Ok(super::f5c_base::circ_fam(text(ir, b)?)) };
    let mut runs: Vec<Vec<NId>> = vec![];
    for &b in cands {
        let i = pos[&b];
        let mut join = false;
        if let Some(run) = runs.last() {
            let last = run[run.len() - 1];
            if fam(last)? == fam(b)? {
                join = true;
                for &x in allb.get(pos[&last] + 1..i).unwrap_or(&[]) {
                    if matches!(ir.get(x, T), Some(Val::Str(s)) if &**s == "break") {
                        continue;
                    }
                    let ok = isp(ir, x)
                        && !is_head(ir, x)
                        && (ids.contains(&x) || strip(text(ir, x)?).is_empty() || {
                            let t = strip(text(ir, x)?);
                            clen(t) <= 60 && !rx::is_search(ht_sent(), t)? && (ir.gtruthy(x, LIST) || rx::is_match(px(P::HT_MARKED), text(ir, x)?)?)
                        });
                    if !ok {
                        join = false;
                        break;
                    }
                }
            }
        }
        match runs.last_mut() {
            Some(r) if join => r.push(b),
            _ => runs.push(vec![b]),
        }
    }
    let mut out = HashSet::new();
    for run in &runs {
        let mut sz = f64::MIN;
        for &b in run {
            sz = sz.max(size(ir, b)?);
        }
        let mut skip = run.len() < 2;
        for &b in run {
            skip = skip || bold(ir, b)? || clen(strip(text(ir, b)?)) > 60;
        }
        if skip {
            continue;
        }
        let pairs: Vec<(NId, usize)> = run.iter().map(|&b| (b, pos[&b])).collect();
        if title_like_run(cx, &pairs, allb)? {
            continue;
        }
        let mut n = 0;
        for &x in allb {
            if isp(ir, x) && is_head(ir, x) && !ids.contains(&x) && (bold(ir, x)? || size(ir, x)? >= sz + 1.0) {
                n += 1;
            }
        }
        if n >= 2 {
            out.extend(run.iter().copied());
        }
    }
    Ok(out)
}

fn ht_sent() -> super::rx::Rx {
    super::rx::Rx(super::rxdata::headtree::PATS, super::rxdata::headtree::SENT_END)
}

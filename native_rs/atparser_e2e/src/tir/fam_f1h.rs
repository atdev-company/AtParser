// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use super::api::*;
use super::fam_f6::{align_center, dict_or_none, isalnum_c, ws_words};
use super::fam_tables as T;
use super::ir::*;
use super::rx::{self, Rx};
use super::rxdata::structure as S;
use super::sym::*;
use super::F;
use crate::util::{is_space, strip, R};
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

fn srx(i: usize) -> Rx {
    Rx(S::PATS, i)
}
fn ws_sub_strip(s: &str) -> String {
    strip(&T::ws_collapse(s)).to_string()
}
fn nows(s: &str) -> String {
    s.chars().filter(|c| !is_space(*c)).collect()
}
fn nowslen(s: &str) -> usize {
    s.chars().filter(|c| !is_space(*c)).count()
}
fn text_of<'a>(ir: &'a Ir, n: NId) -> R<&'a str> {
    ir.str_or(n, TEXT, "")
}
fn is_p(ir: &Ir, v: &Val) -> R<bool> {
    t_eq(ir, v, "p")
}
fn szf(ir: &Ir, k: NId) -> R<f64> {
    let st = dict_or_none(ir, k, STYLE)?;
    match st.and_then(|s| ir.get(s, SIZE)) {
        None | Some(Val::None) => Ok(0.0),
        Some(v) => {
            if !ir.truthy(v) {
                Ok(0.0)
            } else {
                numf(v)
            }
        }
    }
}
fn len_chars(s: &str) -> usize {
    clen(s)
}
fn rows_or_empty(ir: &Ir, b: NId) -> R<Vec<Val>> {
    match ir.get(b, ROWS) {
        None | Some(Val::None) => Ok(vec![]),
        Some(Val::List(l)) => Ok(ir.list(*l).clone()),
        Some(v) => {
            if ir.truthy(v) {
                bail("rows type")
            } else {
                Ok(vec![])
            }
        }
    }
}
fn row_cells(ir: &Ir, r: &Val) -> R<Vec<NId>> {
    ir.nodes_of(list_id(r)?)
}
fn cs1(ir: &Ir, c: NId) -> R<i64> {
    ir.int_or(c, CS, 1)
}
fn rs1(ir: &Ir, c: NId) -> R<i64> {
    ir.int_or(c, RS, 1)
}
fn new_rows(cx: &mut Cx, rows: Vec<Vec<NId>>) -> LId {
    let rl: Vec<Val> = rows.iter().map(|r| Val::List(cx.ir.node_list(r))).collect();
    cx.ir.new_list(rl)
}
fn rows_val_list(cx: &mut Cx, rows: &[Val]) -> LId {
    cx.ir.new_list(rows.to_vec())
}
fn kids_vals(ir: &Ir, c: NId) -> R<Vec<NId>> {
    ir.nodes_of(ir.req_list(c, KIDS)?)
}
fn kids_nonblank_or_nonp(ir: &Ir, c: NId) -> R<Vec<NId>> {
    let mut out = vec![];
    for k in kids_vals(ir, c)? {
        let kv = Val::Node(k);
        if !is_p(ir, &kv)? || !strip(text_of(ir, k)?).is_empty() {
            out.push(k);
        }
    }
    Ok(out)
}

pub fn hwp_onepage_hf(cx: &mut Cx, blocks: LId) -> R<LId> {
    let bl = cx.ir.list(blocks).clone();
    let mut maxp: Option<i64> = None;
    let mut hf: Vec<NId> = vec![];
    let mut any_break = false;
    for bv in &bl {
        let b = node(bv)?;
        if t_eq(&cx.ir, bv, "p")? {
            let pg = match cx.ir.get(b, PAGE) {
                None => 1,
                Some(Val::Int(i)) => *i,
                _ => return bail("page type"),
            };
            maxp = Some(maxp.map_or(pg, |m| m.max(pg)));
            if matches!(cx.ir.get(b, ROLE), Some(Val::Str(r)) if &**r == "header" || &**r == "footer") {
                hf.push(b);
            }
        }
    }
    if hf.iter().any(|&b| cx.ir.gtruthy(b, sym("_nolayout"))) && cx.hc.on("hwonepagelay")? {
        return Ok(blocks);
    }
    for bv in &bl {
        if t_eq(&cx.ir, bv, "break")? {
            any_break = true;
            break;
        }
    }
    if hf.iter().any(|&b| cx.ir.gtruthy(b, sym("_nolayout"))) && cx.hc.on("hwonepagelay")? {
        return Ok(blocks);
    }
    if hf.is_empty() || maxp.unwrap_or(1) > 1 || any_break {
        return Ok(blocks);
    }
    let mut tot = 0usize;
    for bv in &bl {
        let b = node(bv)?;
        if t_eq(&cx.ir, bv, "p")? && !matches!(cx.ir.get(b, ROLE), Some(Val::Str(r)) if &**r == "header" || &**r == "footer") {
            tot += clen(text_of(&cx.ir, b)?);
        }
    }
    if tot > 3500 {
        return Ok(blocks);
    }
    let (mut keep, mut tail): (Vec<Val>, Vec<Val>) = (vec![], vec![]);
    for bv in &bl {
        let b = node(bv)?;
        if hf.contains(&b) {
            let tx = ws_sub_strip(text_of(&cx.ir, b)?);
            let n = clen(&tx);
            if n < 3 || n > 160 || rx::is_full(srx(181), &tx)? || rx::is_search(srx(180), &tx)? {
                keep.push(bv.clone());
                continue;
            }
            let nb = cx.ir.dict_copy(b);
            cx.ir.set(nb, ROLE, vstr("paragraph"));
            cx.ir.set(nb, TEXT, vstr(&tx));
            let is_footer = matches!(cx.ir.get(b, ROLE), Some(Val::Str(r)) if &**r == "footer");
            if is_footer {
                tail.push(Val::Node(nb));
            } else {
                keep.push(Val::Node(nb));
            }
        } else {
            keep.push(bv.clone());
        }
    }
    keep.extend(tail);
    Ok(cx.ir.new_list(keep))
}

pub fn hwp_titlecell(cx: &mut Cx, blocks: LId) -> R<LId> {
    let bl = cx.ir.list(blocks).clone();
    let mut out: Vec<Val> = vec![];
    for (bi, bv) in bl.iter().enumerate() {
        let b = node(bv)?;
        if !t_eq(&cx.ir, bv, "table")? || bi > 5 {
            out.push(bv.clone());
            continue;
        }
        let mut long = false;
        for x in &bl[..bi] {
            if t_eq(&cx.ir, x, "p")? && clen(strip(text_of(&cx.ir, node(x)?)?)) > 60 {
                long = true;
                break;
            }
        }
        if long {
            out.push(bv.clone());
            continue;
        }
        let rows = rows_or_empty(&cx.ir, b)?;
        let mut cells: Vec<Vec<NId>> = vec![];
        for r in &rows {
            cells.push(row_cells(&cx.ir, r)?);
        }
        let mut ncol: i64 = i64::MIN;
        for row in &cells {
            for &c in row {
                ncol = ncol.max(cx.ir.req_int(c, C)? + cs1(&cx.ir, c)?);
            }
        }
        if ncol == i64::MIN {
            ncol = 1;
        }
        let n = rows.len();
        let mut cov: HashSet<i64> = HashSet::new();
        for (i, row) in cells.iter().enumerate() {
            for &c in row {
                let rs = rs1(&cx.ir, c)?;
                let mut k = i as i64 + 1;
                while k < i as i64 + rs {
                    cov.insert(k);
                    k += 1;
                }
            }
        }
        let mut cuts: Vec<usize> = vec![];
        for (i, row) in cells.iter().enumerate() {
            if 0 < i && i + 1 < n && !cov.contains(&(i as i64)) {
                let mut all = true;
                for &c in row {
                    if !(rs1(&cx.ir, c)? == 1 && !T::has_content(&cx.ir, c)?) {
                        all = false;
                        break;
                    }
                }
                if all {
                    cuts.push(i);
                }
            }
        }
        if ncol < 2 || cuts.is_empty() || *cuts.last().unwrap() < 2 {
            out.push(bv.clone());
            continue;
        }
        let cut = *cuts.last().unwrap();
        let head: Vec<Val> = rows[..cut].to_vec();
        let tail: Vec<Val> = rows[cut + 1..].to_vec();
        let tail_cells: Vec<Vec<NId>> = cells[cut + 1..].to_vec();
        let one_full = |cx: &Cx, r: &Vec<NId>| -> R<bool> { Ok(r.len() == 1 && cs1(&cx.ir, r[0])? >= ncol && rs1(&cx.ir, r[0])? == 1) };
        if cx.hc.on("tabnote")? && tail.len() == 3 {
            let mut all = true;
            for r in &tail_cells {
                if !one_full(cx, r)? {
                    all = false;
                    break;
                }
            }
            if all {
                let p0 = kids_nonblank_or_nonp(&cx.ir, tail_cells[0][0])?;
                let p1 = kids_nonblank_or_nonp(&cx.ir, tail_cells[1][0])?;
                if p0.len() == 1 && p1.len() == 1 && is_p(&cx.ir, &Val::Node(p0[0]))? && is_p(&cx.ir, &Val::Node(p1[0]))? && rx::is_full(srx(75), text_of(&cx.ir, p0[0])?)? && {
                    let pi = dict_or_none(&cx.ir, p1[0], PINFO)?;
                    matches!(pi.and_then(|p| cx.ir.get(p, ALIGN)), Some(Val::Str(a)) if &**a == "CENTER")
                } && szf(&cx.ir, p1[0])? > szf(&cx.ir, p0[0])?
                    && szf(&cx.ir, p1[0])? >= 14.0
                {
                    let h = cx.ir.dict_copy(b);
                    let hl = rows_val_list(cx, &head);
                    cx.ir.set(h, ROWS, Val::List(hl));
                    out.push(Val::Node(h));
                    for part in [&tail_cells[..2], &tail_cells[2..]] {
                        let t = tab_part(cx, b, part)?;
                        out.push(Val::Node(t));
                    }
                    continue;
                }
            }
        }
        let mut ok = (1..=2).contains(&tail.len());
        if ok {
            for r in &tail_cells {
                if !one_full(cx, r)? {
                    ok = false;
                    break;
                }
            }
        }
        let mut ps: Vec<NId> = vec![];
        if ok {
            for r in &tail_cells {
                ps.extend(kids_nonblank_or_nonp(&cx.ir, r[0])?);
            }
            if cx.hc.on("titlepic")? {
                let mut kept = vec![];
                for &k in &ps {
                    if !t_eq(&cx.ir, &Val::Node(k), "figure")? {
                        kept.push(k);
                    }
                }
                ps = kept;
            }
            ok = !ps.is_empty();
            if ok {
                for &k in &ps {
                    if !(is_p(&cx.ir, &Val::Node(k))? && !cx.ir.gtruthy(k, LIST)) {
                        ok = false;
                        break;
                    }
                }
            }
        }
        if ok {
            let mut kp = ps[0];
            let mut best = szf(&cx.ir, kp)?;
            for &k in &ps[1..] {
                let s = szf(&cx.ir, k)?;
                if s > best {
                    best = s;
                    kp = k;
                }
            }
            let tx = strip(match cx.ir.get(kp, TEXT) {
                None | Some(Val::None) => "",
                Some(Val::Str(s)) => s,
                Some(v) => {
                    if cx.ir.truthy(v) {
                        return bail("text type");
                    }
                    ""
                }
            })
            .to_string();
            let pi = dict_or_none(&cx.ir, kp, PINFO)?;
            let center = matches!(pi.and_then(|p| cx.ir.get(p, ALIGN)), Some(Val::Str(a)) if &**a == "CENTER");
            ok = center && (8..=200).contains(&clen(&tx)) && !tx.starts_with('<') && !tx.contains("http");
            if ok {
                for &k in &ps {
                    if k != kp && !(best > szf(&cx.ir, k)?) {
                        ok = false;
                        break;
                    }
                }
            }
        }
        if !ok {
            out.push(bv.clone());
            continue;
        }
        let h = cx.ir.dict_copy(b);
        let hl = rows_val_list(cx, &head);
        cx.ir.set(h, ROWS, Val::List(hl));
        out.push(Val::Node(h));
        let t = tab_part(cx, b, &tail_cells)?;
        out.push(Val::Node(t));
    }
    Ok(cx.ir.new_list(out))
}
fn tab_part(cx: &mut Cx, b: NId, part: &[Vec<NId>]) -> R<NId> {
    let mut nrows: Vec<Vec<NId>> = vec![];
    for (ri, r) in part.iter().enumerate() {
        let mut nr = vec![];
        for &c in r {
            let n = cx.ir.dict_copy(c);
            cx.ir.set(n, R, Val::Int(ri as i64));
            cx.ir.set(n, C, Val::Int(0));
            cx.ir.set(n, CS, Val::Int(1));
            nr.push(n);
        }
        nrows.push(nr);
    }
    let nt = cx.ir.dict_copy(b);
    let rl = new_rows(cx, nrows);
    cx.ir.set(nt, ROWS, Val::List(rl));
    cx.ir.set(nt, NCOLS, Val::Int(1));
    Ok(nt)
}

pub fn hwp_titletab(cx: &mut Cx, blocks: LId) -> R<LId> {
    let bl = cx.ir.list(blocks).clone();
    let mut out: Vec<Val> = vec![];
    let mut done = false;
    for (bi, bv) in bl.iter().enumerate() {
        if done || !t_eq(&cx.ir, bv, "table")? || bi > 5 {
            out.push(bv.clone());
            continue;
        }
        let b = node(bv)?;
        let mut long = false;
        for x in &bl[..bi] {
            if t_eq(&cx.ir, x, "p")? && clen(strip(text_of(&cx.ir, node(x)?)?)) > 60 {
                long = true;
                break;
            }
        }
        if long {
            out.push(bv.clone());
            continue;
        }
        let rows = rows_or_empty(&cx.ir, b)?;
        let mut cells: Vec<Vec<NId>> = vec![];
        for r in &rows {
            cells.push(row_cells(&cx.ir, r)?);
        }
        let mut ncol = 1i64;
        let mut any = false;
        for row in &cells {
            for &c in row {
                let v = cx.ir.req_int(c, C)? + cs1(&cx.ir, c)?;
                ncol = if any { ncol.max(v) } else { v };
                any = true;
            }
        }
        let mut bad = ncol != 1 || !(1..=2).contains(&rows.len());
        if !bad {
            for r in &cells {
                if r.len() != 1 || rs1(&cx.ir, r[0])? != 1 {
                    bad = true;
                    break;
                }
            }
        }
        if bad {
            out.push(bv.clone());
            continue;
        }
        let mut kids: Vec<NId> = vec![];
        for r in &cells {
            kids.extend(kids_vals(&cx.ir, r[0])?);
        }
        let mut not_pf = false;
        for &k in &kids {
            if !(t_eq(&cx.ir, &Val::Node(k), "p")? || t_eq(&cx.ir, &Val::Node(k), "figure")?) {
                not_pf = true;
                break;
            }
        }
        if not_pf {
            out.push(bv.clone());
            continue;
        }
        let mut ps: Vec<NId> = vec![];
        for &k in &kids {
            if is_p(&cx.ir, &Val::Node(k))? && !strip(text_of(&cx.ir, k)?).is_empty() {
                ps.push(k);
            }
        }
        if ps.is_empty() || ps.len() > 2 && !(cx.hc.on("titlebox")? && ps.len() == 3 && rx::is_full(srx(75), text_of(&cx.ir, ps[0])?)?) {
            out.push(bv.clone());
            continue;
        }
        let mut kp = ps[0];
        if cx.hc.on("tabnote")? && ps.len() >= 2 && rx::is_full(srx(75), text_of(&cx.ir, ps[0])?)? {
            kp = ps[1];
        }
        let tx = ws_sub_strip(text_of(&cx.ir, kp)?);
        let flat = nows(&tx);
        let center = align_center(&cx.ir, kp)?;
        let skp = szf(&cx.ir, kp)?;
        let mut ok = center && skp >= 14.0;
        if ok {
            for &k in &ps {
                if !(skp >= szf(&cx.ir, k)?) {
                    ok = false;
                    break;
                }
            }
        }
        ok = ok
            && 9 <= clen(&flat)
            && clen(&tx) <= 200
            && !(tx.starts_with('<') || tx.starts_with('-') || tx.starts_with('(') || tx.starts_with('['))
            && !tx.contains("http")
            && !cx.ir.gtruthy(kp, LIST)
            && !rx::is_full(srx(79), &tx)?;
        if ok {
            for x in &bl[..bi] {
                let xn = node(x)?;
                if t_eq(&cx.ir, x, "p")? && !strip(text_of(&cx.ir, xn)?).is_empty() && !cx.ir.gtruthy(xn, sym("_mast")) && !(szf(&cx.ir, xn)? < skp) {
                    ok = false;
                    break;
                }
            }
        }
        if !ok {
            out.push(bv.clone());
            continue;
        }
        cx.ir.set(kp, sym("_tabtitle"), Val::Bool(true));
        if kp != ps[0] {
            cx.ir.set(kp, sym("_tsz"), Val::Bool(true));
        }
        out.push(bv.clone());
        done = true;
    }
    Ok(cx.ir.new_list(out))
}

fn rstrip_close(s: &str) -> &str {
    strip_end_ws(s.trim_end_matches(|c| c == ']' || c == '>' || c == '》' || c == '】'))
}
fn strip_end_ws(s: &str) -> &str {
    s.trim_end_matches(is_space)
}
pub fn hwp_brktab(cx: &mut Cx, blocks: LId) -> R<LId> {
    let bl = cx.ir.list(blocks).clone();
    let mut out: Vec<Val> = vec![];
    for (bi, bv) in bl.iter().enumerate() {
        let b = node(bv)?;
        if !t_eq(&cx.ir, bv, "table")? {
            out.push(bv.clone());
            continue;
        }
        let rows_l = match cx.ir.get(b, ROWS) {
            None | Some(Val::None) => vec![],
            Some(Val::List(l)) => cx.ir.list(*l).clone(),
            Some(v) => {
                if cx.ir.truthy(v) {
                    return bail("rows type");
                }
                vec![]
            }
        };
        if rows_l.is_empty() {
            out.push(bv.clone());
            continue;
        }
        let mut rows: Vec<Vec<NId>> = vec![];
        for r in &rows_l {
            rows.push(row_cells(&cx.ir, r)?);
        }
        let r0 = rows[0].clone();
        if cx.hc.on("brktab1")? && rows.len() == 1 && r0.len() == 1 && cs1(&cx.ir, r0[0])? <= 1 && bi + 1 < bl.len() && t_in(&cx.ir, &bl[bi + 1], &["table", "p"])? {
            let ks1 = kids_nonblank_or_nonp(&cx.ir, r0[0])?;
            let pv = out.last().cloned();
            let pfig = match &pv {
                None => false,
                Some(p) => {
                    if t_eq(&cx.ir, p, "figure")? {
                        true
                    } else if t_eq(&cx.ir, p, "table")? {
                        let pn = node(p)?;
                        let mut f = false;
                        'o: for r in T::rows_lists(&cx.ir, pn)? {
                            for c in cx.ir.nodes_of(r)? {
                                for k in kids_vals(&cx.ir, c)? {
                                    if t_eq(&cx.ir, &Val::Node(k), "figure")? {
                                        f = true;
                                        break 'o;
                                    }
                                }
                            }
                        }
                        f
                    } else {
                        false
                    }
                }
            };
            let tx1 = if ks1.len() == 1 && is_p(&cx.ir, &Val::Node(ks1[0]))? && !cx.ir.gtruthy(ks1[0], LIST) { ws_sub_strip(text_of(&cx.ir, ks1[0])?) } else { String::new() };
            if !tx1.is_empty() && !pfig && rx::is_match(srx(100), &tx1)? && !tx1.contains("http") && !rx::is_search(srx(101), &tx1)? && !{
                let t = rstrip_close(&tx1);
                t.ends_with('.') || t.ends_with('다')
            } {
                let kp = cx.ir.dict_copy(ks1[0]);
                cx.ir.pop(kp, IN_CELL);
                out.push(Val::Node(kp));
                continue;
            }
        }
        let mut mx: Option<i64> = None;
        for r in &rows {
            for &c in r {
                let v = cx.ir.req_int(c, C)? + cs1(&cx.ir, c)?;
                mx = Some(mx.map_or(v, |m| m.max(v)));
            }
        }
        if mx.unwrap_or(1) < 2 {
            out.push(bv.clone());
            continue;
        }
        let mut ne: Vec<NId> = vec![];
        for &c in &r0 {
            if T::has_content(&cx.ir, c)? {
                ne.push(c);
            }
        }
        let nsp = if ne.len() == 1 { rs1(&cx.ir, ne[0])? } else { 1 };
        let mut bad = ne.len() != 1;
        if !bad {
            for &c in &r0 {
                if c != ne[0] && rs1(&cx.ir, c)? != 1 {
                    bad = true;
                    break;
                }
            }
        }
        if !bad && (nsp > 2 || nsp > rows.len() as i64) {
            bad = true;
        }
        if !bad {
            let hi = (nsp.max(0) as usize).min(rows.len());
            'o2: for r in &rows[1.min(hi)..hi] {
                for &c in r {
                    if T::has_content(&cx.ir, c)? || rs1(&cx.ir, c)? != 1 {
                        bad = true;
                        break 'o2;
                    }
                }
            }
        }
        if bad {
            out.push(bv.clone());
            continue;
        }
        let ks = kids_nonblank_or_nonp(&cx.ir, ne[0])?;
        if ks.len() != 1 || !is_p(&cx.ir, &Val::Node(ks[0]))? || cx.ir.gtruthy(ks[0], LIST) {
            out.push(bv.clone());
            continue;
        }
        let tx = ws_sub_strip(text_of(&cx.ir, ks[0])?);
        let endd = {
            let t = rstrip_close(&tx);
            t.ends_with('.') || t.ends_with('다')
        };
        if !rx::is_match(srx(100), &tx)? || tx.contains("http") || rx::is_search(srx(101), &tx)? || endd {
            out.push(bv.clone());
            continue;
        }
        if nsp < 1 {
            return bail("nsp");
        }
        let lo = (nsp as usize).min(rows.len());
        let mut rest: Vec<Vec<NId>> = vec![];
        for r in &rows[lo..] {
            let mut nr = vec![];
            for &c in r {
                let n = cx.ir.dict_copy(c);
                let v = cx.ir.req_int(c, R)? - nsp;
                cx.ir.set(n, R, Val::Int(v));
                nr.push(n);
            }
            rest.push(nr);
        }
        let mut anyc = false;
        for r in &rest {
            if T::has_content_row(&cx.ir, r)? {
                anyc = true;
                break;
            }
        }
        if rest.is_empty() || !anyc {
            out.push(bv.clone());
            continue;
        }
        let (rest2, nc2) = T::compact_cols(cx, rest, false)?;
        if nc2 < 2 {
            out.push(bv.clone());
            continue;
        }
        let kp = cx.ir.dict_copy(ks[0]);
        cx.ir.pop(kp, IN_CELL);
        out.push(Val::Node(kp));
        let nt = cx.ir.dict_copy(b);
        let rl = new_rows(cx, rest2);
        cx.ir.set(nt, ROWS, Val::List(rl));
        cx.ir.set(nt, NCOLS, Val::Int(nc2));
        out.push(Val::Node(nt));
    }
    Ok(cx.ir.new_list(out))
}

fn paras_of(cx: &Cx, blocks: LId) -> R<Vec<(NId, bool)>> {
    let mut v = vec![];
    T::iter_paras(&cx.ir, blocks, true, &mut v)?;
    Ok(v)
}
pub fn hwp_mastlabel(cx: &mut Cx, blocks: LId) -> R<LId> {
    let mut n = 0;
    for (b, _top) in paras_of(cx, blocks)? {
        let t = strip(text_of(&cx.ir, b)?).to_string();
        if t.is_empty() {
            continue;
        }
        n += 1;
        if n > 6 {
            break;
        }
        if clen(&t) <= 12 && (rx::is_full(srx(79), &T::ws_collapse(&t))? || (cx.hc.on("hwpmast2")? && rx::is_full(srx(80), &T::ws_collapse(&t))?)) && !cx.ir.gtruthy(b, LIST) {
            cx.ir.set(b, sym("_mast"), Val::Bool(true));
        }
    }
    Ok(blocks)
}
pub fn hwp_embargo(cx: &mut Cx, blocks: LId) -> R<LId> {
    let mut n = 0;
    for (b, _top) in paras_of(cx, blocks)? {
        let t = ws_sub_strip(text_of(&cx.ir, b)?);
        if t.is_empty() {
            continue;
        }
        n += 1;
        if n > 8 {
            break;
        }
        if clen(&t) <= 80 && rx::is_search(srx(81), &t)? && !cx.ir.gtruthy(b, LIST) {
            cx.ir.set(b, sym("_mast"), Val::Bool(true));
        }
    }
    Ok(blocks)
}

fn despace(t: &str) -> String {
    let tk = ws_words(t);
    if tk.len() >= 3 && (tk.iter().filter(|x| clen(x) == 1).count() as f64) >= 0.7 * tk.len() as f64 {
        return tk.concat();
    }
    t.to_string()
}
pub fn hwp_closers(cx: &mut Cx, blocks: LId, sig: bool) -> R<LId> {
    let paras = paras_of(cx, blocks)?;
    let mut nonblank_top: Vec<NId> = vec![];
    for &(y, tp) in &paras {
        if tp && !strip(text_of(&cx.ir, y)?).is_empty() {
            nonblank_top.push(y);
        }
    }
    let tail_ids: HashSet<NId> = nonblank_top[nonblank_top.len().saturating_sub(8)..].iter().copied().collect();
    for &(b, top) in &paras {
        if !top || cx.ir.gtruthy(b, LIST) || cx.ir.gtruthy(b, sym("_mast")) {
            continue;
        }
        let t = ws_sub_strip(text_of(&cx.ir, b)?);
        if t.is_empty() || clen(&t) > 70 || strip(text_of(&cx.ir, b)?).contains('\n') {
            continue;
        }
        let mut k: Option<&str> = None;
        let date_arg: String = if sig {
            match rx::search(srx(91), &t)? {
                Some(m) => t.chars().take(m.start(0) as usize).collect(),
                None => t.clone(),
            }
        } else {
            t.clone()
        };
        if rx::is_match(srx(82), &date_arg)? && rx::is_search(srx(92), &t)? && !rx::is_match(srx(83), &t)? {
            k = Some("date");
        } else if rx::is_match(srx(83), &t)? && tail_ids.contains(&b) {
            k = Some("date");
        } else if rx::is_search(srx(84), &t)? && clen(&t) <= 50 {
            k = Some("sign");
        } else if rx::is_match(srx(85), &t)? || (sig && rx::is_match(srx(85), &despace(&t))?) {
            k = Some("to");
        } else if rx::is_match(srx(86), &t)? {
            k = Some("tag");
        } else if rx::is_match(srx(88), &t)? {
            k = Some("unit");
        } else if (rx::findall_count(srx(93), &t)? >= 2 || rx::is_search(srx(94), &t)?) && clen(&t) <= 70 {
            k = Some("chk");
        } else if rx::is_match(srx(87), &t)? && !cx.ir.gtruthy(b, OUTLINE) && clen(&t) <= 70 {
            k = Some("sent");
        }
        if let Some(k) = k {
            cx.ir.set(b, sym("_mast"), Val::Bool(true));
            cx.ir.set(b, sym("_closer"), vstr(k));
            if k == "tag" {
                cx.ir.set(b, sym("_formtag"), Val::Bool(true));
            }
        }
    }
    if sig {
        let paras2 = paras_of(cx, blocks)?;
        let mut txt: Vec<NId> = vec![];
        for &(x, tp) in &paras2 {
            if tp && !strip(text_of(&cx.ir, x)?).is_empty() {
                txt.push(x);
            }
        }
        let closer_is = |cx: &Cx, m: usize, v: &str| -> bool { matches!(cx.ir.get(txt[m], sym("_closer")), Some(Val::Str(s)) if &**s == v) };
        for n in 0..txt.len() {
            let x = txt[n];
            let t0 = ws_sub_strip(text_of(&cx.ir, x)?);
            if cx.ir.gtruthy(x, sym("_mast")) || cx.ir.gtruthy(x, LIST) || cx.ir.gtruthy(x, OUTLINE) || clen(&t0) > 32 || strip(text_of(&cx.ir, x)?).contains('\n') || rx::is_match(srx(S::BULLET_RE), &t0)? || rx::is_match(srx(95), &t0)? {
                continue;
            }
            let mut near_date = false;
            for m in [n as i64 - 1, n as i64 + 1] {
                if 0 <= m && (m as usize) < txt.len() && closer_is(cx, m as usize, "date") {
                    near_date = true;
                }
            }
            if !near_date && n >= 1 && closer_is(cx, n - 1, "sig") && n - 1 < n {
                near_date = true;
            }
            let tail = n + 4 >= txt.len();
            let t = despace(&t0);
            let prev_closer = |cx: &Cx| -> bool { n > 0 && (closer_is(cx, n - 1, "date") || closer_is(cx, n - 1, "sig")) };
            if rx::is_match(srx(89), &t)? && (near_date || tail) {
            } else if rx::is_match(srx(90), &t)? && near_date && n > 0 && prev_closer(cx) && (tail || n <= 3) {
            } else if tail && n > 0 && prev_closer(cx) && rx::is_full(srx(96), &t)? {
            } else {
                continue;
            }
            cx.ir.set(x, sym("_mast"), Val::Bool(true));
            cx.ir.set(x, sym("_closer"), vstr("sig"));
        }
    }
    let seqp: Vec<NId> = paras_of(cx, blocks)?.into_iter().filter(|x| x.1).map(|x| x.0).collect();
    let mut run: Vec<NId> = vec![];
    for xi in 0..=seqp.len() {
        let x = seqp.get(xi).copied();
        let t = match x {
            Some(x) => ws_sub_strip(text_of(&cx.ir, x)?),
            None => String::new(),
        };
        if let Some(xx) = x {
            if t.is_empty() {
                let _ = cx.ir.gtruthy(xx, sym("_mast"));
                continue;
            }
            if rx::is_match(srx(97), &t)? && !cx.ir.gtruthy(xx, LIST) && !cx.ir.gtruthy(xx, OUTLINE) && nowslen(&t) <= 13 {
                run.push(xx);
                continue;
            }
        }
        if run.len() >= 2 {
            for &y in &run {
                cx.ir.set(y, sym("_mast"), Val::Bool(true));
            }
        }
        run.clear();
    }
    let mut flat: Vec<NId> = vec![];
    fn fl(ir: &Ir, bl: &[Val], out: &mut Vec<NId>) -> R<()> {
        for x in bl {
            let xn = node(x)?;
            if t_eq(ir, x, "box")? {
                match ir.get(xn, KIDS) {
                    None => {}
                    Some(Val::List(l)) => fl(ir, &ir.list(*l).clone(), out)?,
                    _ => return bail("kids type"),
                }
            } else {
                out.push(xn);
            }
        }
        Ok(())
    }
    fl(&cx.ir, &cx.ir.list(blocks).clone(), &mut flat)?;
    let mut pend = false;
    for x in flat {
        if !t_eq(&cx.ir, &Val::Node(x), "p")? {
            pend = false;
            continue;
        }
        let t = ws_sub_strip(text_of(&cx.ir, x)?);
        if cx.ir.gtruthy(x, sym("_formtag")) {
            pend = true;
            continue;
        }
        if t.is_empty() {
            continue;
        }
        if pend && rx::is_match(srx(98), &t)? {
            continue;
        }
        if pend && (2..=50).contains(&clen(&t)) && !cx.ir.gtruthy(x, LIST) && !cx.ir.gtruthy(x, sym("_mast")) && !strip(text_of(&cx.ir, x)?).contains('\n') && !rx::is_search(srx(99), &t)? && !rx::is_match(srx(S::BULLET_RE), &t)? {
            cx.ir.set(x, sym("_formtitle"), Val::Bool(true));
        }
        pend = false;
    }
    Ok(blocks)
}

fn rsegs_of(cx: &Cx, b: NId) -> R<Vec<(String, Val, Val)>> {
    let pi = dict_or_none(&cx.ir, b, PINFO)?;
    let v = match pi.and_then(|p| cx.ir.get(p, sym("rsegs"))) {
        None | Some(Val::None) => return Ok(vec![]),
        Some(v) => v.clone(),
    };
    let items: Vec<Val> = match &v {
        Val::List(l) => cx.ir.list(*l).clone(),
        Val::Tuple(t) => t.to_vec(),
        x => {
            if cx.ir.truthy(x) {
                return bail("rsegs type");
            }
            return Ok(vec![]);
        }
    };
    let mut out = vec![];
    for it in items {
        let parts: Vec<Val> = match &it {
            Val::Tuple(t) => t.to_vec(),
            Val::List(l) => cx.ir.list(*l).clone(),
            _ => return bail("rseg type"),
        };
        if parts.len() != 3 {
            return bail("rseg len");
        }
        let t = match &parts[0] {
            Val::Str(s) => s.to_string(),
            _ => return bail("rseg text"),
        };
        out.push((t, parts[1].clone(), parts[2].clone()));
    }
    Ok(out)
}
fn val_num(v: &Val) -> R<f64> {
    numf(v)
}
fn sz_or0(cx: &Cx, v: &Val) -> R<f64> {
    if cx.ir.truthy(v) {
        val_num(v)
    } else {
        Ok(0.0)
    }
}
pub fn hwp_titlesplit(cx: &mut Cx, blocks: LId, body_sz: f64, st: &mut bool, top: LId) -> R<LId> {
    let bl = cx.ir.list(blocks).clone();
    let mut out: Vec<Val> = vec![];
    for bv in &bl {
        let b = node(bv)?;
        if t_eq(&cx.ir, bv, "box")? && !*st {
            let kl = cx.ir.req_list(b, KIDS)?;
            let nk = hwp_titlesplit(cx, kl, body_sz, st, top)?;
            cx.ir.set(b, KIDS, Val::List(nk));
            out.push(bv.clone());
            continue;
        }
        if *st || !is_p(&cx.ir, bv)? || strip(text_of(&cx.ir, b)?).is_empty() {
            out.push(bv.clone());
            continue;
        }
        *st = true;
        let mut rs: Vec<(String, f64, Val)> = vec![];
        let mut rs_v: Vec<Val> = vec![];
        for (t, sz, bd) in rsegs_of(cx, b)? {
            if !strip(&t).is_empty() && cx.ir.truthy(&sz) {
                rs.push((t, val_num(&sz)?, bd));
                rs_v.push(sz);
            }
        }
        let role_ok = matches!(cx.ir.get(b, ROLE), None) || matches!(cx.ir.get(b, ROLE), Some(Val::Str(r)) if &**r == "paragraph");
        let mut early = cx.ir.gtruthy(b, LIST) || !role_ok || rs.len() < 2;
        if !early {
            let topv = cx.ir.list(top).clone();
            let mut pos = 0usize;
            for (i, x) in topv.iter().enumerate() {
                if cx.ir.eq(x, bv) {
                    pos = i;
                    break;
                }
            }
            for x in &topv[..pos] {
                if t_eq(&cx.ir, x, "p")? && clen(strip(text_of(&cx.ir, node(x)?)?)) > 60 {
                    early = true;
                    break;
                }
            }
        }
        if early {
            out.push(bv.clone());
            continue;
        }
        let s1 = rs[0].1;
        let mut k = 0usize;
        while k < rs.len() && (rs[k].1 - s1).abs() < 0.5 {
            k += 1;
        }
        let tail: Vec<&(String, f64, Val)> = rs[k..].iter().collect();
        let head_n: usize = rs[..k].iter().map(|x| nowslen(&x.0)).sum();
        let tail_n: usize = tail.iter().map(|x| nowslen(&x.0)).sum();
        let tmax = tail.iter().map(|x| x.1).fold(f64::NEG_INFINITY, f64::max);
        if tail.is_empty() || s1 < 1.1 * body_sz || head_n < 6 || tail_n < 4 || tmax > s1 - 2.0 {
            out.push(bv.clone());
            continue;
        }
        let mut blocked = false;
        for (x, tp) in paras_of_top(cx, top)? {
            if tp && !strip(text_of(&cx.ir, x)?).is_empty() && x != b {
                let stx = dict_or_none(&cx.ir, x, STYLE)?;
                let sz = match stx.and_then(|s| cx.ir.get(s, SIZE)) {
                    None => 0.0,
                    Some(v) => numf(v)?,
                };
                if sz > s1 - 2.0 {
                    blocked = true;
                    break;
                }
            }
        }
        if blocked {
            out.push(bv.clone());
            continue;
        }
        let txt = text_of(&cx.ir, b)?.to_string();
        let tc: Vec<char> = txt.chars().collect();
        let (mut cnt, mut pos) = (0usize, 0usize);
        while pos < tc.len() && cnt < head_n {
            if !is_space(tc[pos]) {
                cnt += 1;
            }
            pos += 1;
        }
        let h: String = strip(&tc[..pos].iter().collect::<String>()).to_string();
        let t: String = strip(&tc[pos..].iter().collect::<String>()).to_string();
        if h.is_empty() || t.is_empty() || cnt != head_n || (rx::is_match(srx(77), &t)? && rx::is_search(srx(78), &t)?) {
            out.push(bv.clone());
            continue;
        }
        let items: Vec<(Sym, Val)> = cx.ir.nodes[b as usize].items.iter().filter(|(k, _)| ![TEXT, COLS, LINKS, sym("rsegs")].contains(k)).cloned().collect();
        let a = cx.ir.new_node(items.clone());
        cx.ir.set(a, TEXT, vstr(&h));
        let sty = dict_or_none(&cx.ir, b, STYLE)?;
        let ns = match sty {
            Some(s) => cx.ir.dict_copy(s),
            None => cx.ir.new_node(vec![]),
        };
        cx.ir.set(ns, SIZE, rs_v[0].clone());
        cx.ir.set(a, STYLE, Val::Node(ns));
        out.push(Val::Node(a));
        let c = cx.ir.new_node(items);
        cx.ir.set(c, TEXT, vstr(&t));
        cx.ir.set(c, sym("_mast"), Val::Bool(true));
        cx.ir.set(c, sym("_nomerge"), Val::Bool(true));
        out.push(Val::Node(c));
    }
    Ok(cx.ir.new_list(out))
}
fn paras_of_top(cx: &Cx, top: LId) -> R<Vec<(NId, bool)>> {
    paras_of(cx, top)
}

fn art_undo(cx: &mut Cx, blocks: LId) -> R<LId> {
    let bl = cx.ir.list(blocks).clone();
    let mut out: Vec<Val> = vec![];
    let mut i = 0;
    while i < bl.len() {
        let b = node(&bl[i])?;
        if matches!(cx.ir.get(b, T), Some(Val::Str(s)) if &**s == "box") {
            let kl = cx.ir.req_list(b, KIDS)?;
            let nk = art_undo(cx, kl)?;
            cx.ir.set(b, KIDS, Val::List(nk));
        }
        let isp = |ir: &Ir, n: NId| matches!(ir.get(n, T), Some(Val::Str(s)) if &**s == "p");
        if isp(&cx.ir, b) && cx.ir.gtruthy(b, sym("_art")) && i + 1 < bl.len() {
            let nx = node(&bl[i + 1])?;
            if isp(&cx.ir, nx) && cx.ir.gtruthy(nx, sym("_nomerge")) && cx.ir.gtruthy(nx, TEXT) {
                let nb = cx.ir.dict_copy(b);
                let a = cx.ir.req_str(b, TEXT)?.to_string();
                let c = cx.ir.req_str(nx, TEXT)?.to_string();
                cx.ir.set(nb, TEXT, vstr(&format!("{} {}", a, c)));
                cx.ir.pop(nb, sym("_art"));
                out.push(Val::Node(nb));
                i += 2;
                continue;
            }
        }
        if isp(&cx.ir, b) {
            cx.ir.pop(b, sym("_art"));
        }
        out.push(bl[i].clone());
        i += 1;
    }
    Ok(cx.ir.new_list(out))
}
fn art_rec(cx: &mut Cx, blocks: LId, st: &mut Vec<NId>) -> R<LId> {
    let bl = cx.ir.list(blocks).clone();
    let mut out: Vec<Val> = vec![];
    for bv in &bl {
        let b = node(bv)?;
        if t_eq(&cx.ir, bv, "box")? {
            let kl = cx.ir.req_list(b, KIDS)?;
            let nk = art_rec(cx, kl, st)?;
            cx.ir.set(b, KIDS, Val::List(nk));
            out.push(bv.clone());
            continue;
        }
        let role_par = match cx.ir.get(b, ROLE) {
            None => true,
            Some(Val::Str(r)) => &**r == "paragraph",
            _ => false,
        };
        if !is_p(&cx.ir, bv)? || cx.ir.gtruthy(b, LIST) || cx.ir.gtruthy(b, IN_CELL) || !role_par {
            out.push(bv.clone());
            continue;
        }
        let text = text_of(&cx.ir, b)?.to_string();
        let m = super::fam_f6::rmatch(srx(76), text.chars().collect())?;
        let rs: Vec<(String, Val, Val)> = rsegs_of(cx, b)?.into_iter().filter(|x| !x.0.is_empty()).collect();
        let Some(m) = m else {
            out.push(bv.clone());
            continue;
        };
        if rs.is_empty() {
            out.push(bv.clone());
            continue;
        }
        let n_head = m.end(0) as usize;
        let tc: Vec<char> = text.chars().collect();
        let (mut acc, mut ok) = (0usize, true);
        let mut hsz = Val::Int(0);
        let head_txt = strip(&tc[..n_head.min(tc.len())].iter().collect::<String>()).to_string();
        let mut k = 0usize;
        for (t, sz, bd) in &rs {
            if acc >= n_head {
                break;
            }
            if !strip(t).is_empty() && !cx.ir.truthy(bd) {
                ok = false;
            }
            if !strip(t).is_empty() {
                let cand = if cx.ir.truthy(sz) { sz.clone() } else { Val::Int(0) };
                if val_num(&cand)? > val_num(&hsz)? {
                    hsz = cand;
                }
            }
            acc += clen(t);
            k += 1;
        }
        let rest_segs: Vec<&(String, Val, Val)> = rs[k..].iter().filter(|x| !strip(&x.0).is_empty()).collect();
        let tail_txt = strip(&tc[n_head.min(tc.len())..].iter().collect::<String>()).to_string();
        let first_bold = rest_segs.first().map_or(false, |x| cx.ir.truthy(&x.2));
        if !ok || rest_segs.is_empty() || tail_txt.is_empty() || first_bold {
            if ok && tail_txt.is_empty() && k > 0 {
                st.push(b);
                cx.ir.set(b, sym("_art"), Val::Bool(true));
            }
            out.push(bv.clone());
            continue;
        }
        st.push(b);
        let items: Vec<(Sym, Val)> = cx.ir.nodes[b as usize].items.iter().filter(|(k, _)| ![TEXT, COLS, LINKS, sym("rsegs")].contains(k)).cloned().collect();
        let hb = cx.ir.new_node(items.clone());
        cx.ir.set(hb, TEXT, vstr(&head_txt));
        cx.ir.set(hb, sym("_art"), Val::Bool(true));
        let sty = dict_or_none(&cx.ir, b, STYLE)?;
        let ns = match sty {
            Some(s) => cx.ir.dict_copy(s),
            None => cx.ir.new_node(vec![]),
        };
        cx.ir.set(ns, BOLD, Val::Bool(true));
        if cx.ir.truthy(&hsz) {
            cx.ir.set(ns, SIZE, hsz.clone());
        }
        cx.ir.set(hb, STYLE, Val::Node(ns));
        out.push(Val::Node(hb));
        let tb = cx.ir.new_node(items);
        cx.ir.set(tb, TEXT, vstr(&tail_txt));
        cx.ir.set(tb, sym("_nomerge"), Val::Bool(true));
        out.push(Val::Node(tb));
        cx.ir.set(b, sym("_artsrc"), Val::Bool(true));
    }
    Ok(cx.ir.new_list(out))
}
pub fn hwp_artsplit(cx: &mut Cx, blocks: LId) -> R<LId> {
    let mut st: Vec<NId> = vec![];
    let out = art_rec(cx, blocks, &mut st)?;
    if st.len() < 12 {
        return art_undo(cx, out);
    }
    Ok(out)
}

fn key61(s: &str) -> R<String> {
    let o: String = s.chars().filter(|&c| crate::unitab2::is_w(c)).collect();
    Ok(crate::structure::pylower::lower_full(&o))
}
fn sub58(s: &str) -> String {
    let cs: Vec<char> = s.chars().collect();
    let mut out = String::new();
    let mut i = 0;
    while i < cs.len() {
        if is_space(cs[i]) {
            let mut j = i;
            let mut nl = false;
            while j < cs.len() && is_space(cs[j]) {
                nl |= cs[j] == '\n';
                j += 1;
            }
            if nl {
                out.push(' ');
            } else {
                out.extend(&cs[i..j]);
            }
            i = j;
        } else {
            out.push(cs[i]);
            i += 1;
        }
    }
    out
}
fn split58(s: &str) -> Vec<String> {
    let cs: Vec<char> = s.chars().collect();
    let mut parts = vec![];
    let mut cur = String::new();
    let mut i = 0;
    while i < cs.len() {
        if is_space(cs[i]) {
            let mut j = i;
            let mut nl = false;
            while j < cs.len() && is_space(cs[j]) {
                nl |= cs[j] == '\n';
                j += 1;
            }
            if nl {
                parts.push(std::mem::take(&mut cur));
            } else {
                cur.extend(&cs[i..j]);
            }
            i = j;
        } else {
            cur.push(cs[i]);
            i += 1;
        }
    }
    parts.push(cur);
    parts
}
pub fn tocref_ids(cx: &mut Cx, seq: LId) -> R<HashSet<NId>> {
    let flat: Vec<NId> = paras_of(cx, seq)?.into_iter().map(|x| x.0).collect();
    let mut lines: Vec<(String, NId)> = vec![];
    for &b in &flat {
        lines.push((strip(&sub58(text_of(&cx.ir, b)?)).to_string(), b));
    }
    let mut hit: Vec<Option<(String, i64)>> = vec![];
    for (t, b) in &lines {
        if !t.is_empty() && !cx.ir.gtruthy(*b, LIST) {
            match super::fam_f6::rmatch(srx(60), t.chars().collect())? {
                Some(m) => hit.push(Some((m.group(1).unwrap(), super::fam_f6::pyint(&m.group(2).unwrap())?))),
                None => hit.push(None),
            }
        } else {
            hit.push(None);
        }
    }
    let mut toc: HashMap<usize, String> = HashMap::new();
    let mut i = 0;
    while i < lines.len() {
        if hit[i].is_some() {
            let mut j = i;
            while j < lines.len() && hit[j].is_some() {
                j += 1;
            }
            if j - i >= 4 {
                let ns: HashSet<i64> = hit[i..j].iter().map(|h| h.as_ref().unwrap().1).collect();
                if ns.len() >= 3 {
                    for k in i..j {
                        toc.insert(k, key61(&hit[k].as_ref().unwrap().0)?);
                    }
                }
            }
            i = j;
        } else {
            i += 1;
        }
    }
    if toc.is_empty() {
        return Ok(HashSet::new());
    }
    let mut keys: Vec<String> = vec![];
    for v in toc.values() {
        if clen(v) >= 4 && !keys.contains(v) {
            keys.push(v.clone());
        }
    }
    let min_toc = *toc.keys().min().unwrap();
    let mut out: HashSet<NId> = HashSet::new();
    for (k, (t, b)) in lines.iter().enumerate() {
        if toc.contains_key(&k) || t.is_empty() || clen(t) > 150 || cx.ir.gtruthy(*b, LIST) {
            continue;
        }
        let kk = match super::fam_f6::rmatch(srx(60), t.chars().collect())? {
            Some(m) => key61(&m.group(1).unwrap())?,
            None => key61(t)?,
        };
        if clen(&kk) >= 4 && min_toc < k {
            let mut hitk = keys.contains(&kk);
            if !hitk {
                let kk3: String = kk.chars().take(3).collect();
                let kk24: String = kk.chars().take(24).collect();
                for q in &keys {
                    let q3: String = q.chars().take(3).collect();
                    if q3 == kk3 {
                        let q24: String = q.chars().take(24).collect();
                        if crate::structure::rtm::seqmatch_ratio(&q24, &kk24)? >= 0.85 {
                            hitk = true;
                            break;
                        }
                    }
                }
            }
            if hitk {
                out.insert(*b);
            }
        }
    }
    Ok(out)
}
pub fn tocref_stage(cx: &mut Cx, blocks: LId, listmode: bool) -> R<()> {
    let ids = tocref_ids(cx, blocks)?;
    for (b, _) in paras_of(cx, blocks)? {
        if ids.contains(&b) {
            if listmode {
                if cx.ir.gtruthy(b, LIST) {
                    continue;
                }
                if !rx::is_match(srx(182), text_of(&cx.ir, b)?)? {
                    continue;
                }
            }
            cx.ir.set(b, sym("_tocref"), Val::Bool(true));
        }
    }
    Ok(())
}

fn rulea_titleok(brk: bool, t: &str) -> R<bool> {
    let t = strip(t);
    if brk && (rx::is_search(srx(S::SENT_END), t)? || rx::is_match(crate::tir::p1_guess::px(crate::tir::p1_pats::HB_UNITROW), t)?) {
        return Ok(false);
    }
    Ok(rx::findall_count(srx(166), t)? >= 2 && !rx::is_match(srx(S::_RA_DATE), t)?)
}
fn peel_tight(cx: &mut Cx, ps: Vec<NId>) -> R<Vec<NId>> {
    let mut out: Vec<NId> = vec![];
    for q in ps {
        if let Some(&last) = out.last() {
            if !cx.ir.gtruthy(last, sym("_rulea_h")) && rx::is_match(srx(55), text_of(&cx.ir, q)?)? && rx::is_match(srx(55), text_of(&cx.ir, last)?)? {
                let n = cx.ir.dict_copy(q);
                cx.ir.set(n, sym("_tight"), Val::Bool(true));
                out.push(n);
                continue;
            }
        }
        out.push(q);
    }
    Ok(out)
}

fn first_char(s: &str) -> Option<char> {
    s.chars().next()
}
pub fn hwx_bandlabel(txt: &str) -> R<bool> {
    let t = ws_sub_strip(txt);
    let core = ws_sub_strip(&super::fam_f6::rsub(srx(31), &t, " ")?);
    let flat = core.replace(' ', "");
    if !flat.is_empty() && first_char(&t) == Some('※') && nowslen(&t) <= 40 && !rx::is_search(srx(S::SENT_END), &t)? {
        return Ok(true);
    }
    if flat.is_empty() || rx::is_search(srx(33), &t)? || rx::is_search(srx(S::SENT_END), &core)? || "※*＊○●-·".contains(first_char(&core).unwrap()) {
        return Ok(false);
    }
    if rx::is_full(srx(34), &core)? && clen(&flat) >= 3 {
        return Ok(true);
    }
    Ok(clen(&flat) <= 8)
}
pub fn hwx_catrow(txt: &str) -> R<bool> {
    let t = ws_sub_strip(txt);
    if t.is_empty() || clen(&t) > 120 || !rx::is_match(srx(35), &t)? || rx::is_search(srx(36), &t)? {
        return Ok(false);
    }
    let core = ws_sub_strip(&super::fam_f6::rsub(srx(31), &t, " ")?);
    Ok(!(rx::is_search(srx(S::SENT_END), &t)? || rx::is_search(srx(S::SENT_END), &core)? || rx::is_search(srx(37), &t)?))
}
pub fn hwx_firsttitle(brk: bool, txt: &str) -> R<bool> {
    let t = ws_sub_strip(txt);
    if !((2..=50).contains(&clen(&t)) && rulea_titleok(brk, &t)? && !rx::is_search(srx(S::SENT_END), &t)? && !"※*＊-·".contains(first_char(&t).unwrap())) {
        return Ok(false);
    }
    let flat = nows(&super::fam_f6::rsub(srx(38), &t, " ")?);
    Ok(rx::is_search(srx(39), &flat)? || rx::is_search(srx(40), &flat)?)
}

struct HfRow {
    t: String,
    n: i64,
    ok: bool,
    first: Option<NId>,
    c0t: String,
}
fn headmarked(ir: &Ir, k: NId) -> R<bool> {
    Ok(ir.gtruthy(k, OUTLINE) || ir.gtruthy(k, sym("_tocref")) || T::headstyle(ir, k)?)
}
fn hf_row(ir: &Ir, row: &[NId]) -> R<HfRow> {
    let mut ts: Vec<String> = vec![];
    let mut first: Option<NId> = None;
    let mut n = 0i64;
    let mut c0t = String::new();
    for &c in row {
        if !T::has_content(ir, c)? {
            continue;
        }
        n += 1;
        if n == 1 {
            let mut parts = vec![];
            for k in T::kid_vals(ir, c)? {
                if t_eq(ir, &k, "p")? {
                    parts.push(ws_sub_strip(text_of(ir, node(&k)?)?));
                }
            }
            c0t = strip(&parts.join(" ")).to_string();
        }
        for k in T::kid_vals(ir, c)? {
            let kn = node(&k)?;
            if !t_eq(ir, &k, "p")? || headmarked(ir, kn)? {
                return Ok(HfRow { t: String::new(), n, ok: false, first: None, c0t: String::new() });
            }
            let t = ws_sub_strip(text_of(ir, kn)?);
            if !t.is_empty() {
                ts.push(t);
                if first.is_none() {
                    first = Some(kn);
                }
            }
        }
    }
    Ok(HfRow { t: ts.join(" "), n, ok: true, first, c0t })
}
fn hf_fieldrow(ir: &Ir, row: &[NId]) -> R<bool> {
    let mut n = 0;
    for &c in row {
        if T::has_content(ir, c)? {
            n += 1;
        }
    }
    if n < 2 {
        return Ok(false);
    }
    for &c in row {
        if !T::has_content(ir, c)? {
            return Ok(true);
        }
    }
    for &c in row {
        if ir.req_int(c, RS)? > 1 {
            return Ok(true);
        }
    }
    Ok(false)
}
fn peel_line(cx: &mut Cx, k: NId, ln: &str, pop_outline: bool) -> R<NId> {
    let q = cx.ir.dict_copy(k);
    cx.ir.set(q, TEXT, vstr(strip(ln)));
    cx.ir.set(q, IN_CELL, Val::Bool(false));
    cx.ir.set(q, sym("_fwrow"), Val::Bool(true));
    cx.ir.set(q, sym("mail_nolist"), Val::Bool(true));
    if let Some(l) = cx.ir.get(q, LIST).cloned() {
        if !l.is_none() {
            let mk: String = match &l {
                Val::Node(ln_) => match cx.ir.get(*ln_, MARKER) {
                    None | Some(Val::None) => String::new(),
                    Some(Val::Str(s)) => s.to_string(),
                    Some(v) => {
                        if cx.ir.truthy(v) {
                            return bail("marker type");
                        }
                        String::new()
                    }
                },
                v => {
                    if cx.ir.truthy(v) {
                        return bail("list type");
                    }
                    String::new()
                }
            };
            let tx = cx.ir.req_str(q, TEXT)?.to_string();
            if !mk.is_empty() && !tx.starts_with(&mk) {
                cx.ir.set(q, TEXT, vstr(&format!("{} {}", mk, tx)));
            }
            cx.ir.pop(q, LIST);
        }
    }
    if pop_outline {
        cx.ir.pop(q, OUTLINE);
    }
    Ok(q)
}
fn peel_lines(cx: &mut Cx, k: NId) -> R<Vec<String>> {
    let tx = text_of(&cx.ir, k)?.to_string();
    let mut out = vec![];
    for ln in split58(&tx) {
        if strip(&ln).is_empty() {
            continue;
        }
        if cx.hc.on("hwxdash")? && rx::is_full(srx(59), strip(&ln))? {
            continue;
        }
        out.push(ln);
    }
    Ok(out)
}
pub fn hf_runs(cx: &mut Cx, rows: &[Vec<NId>], nc: i64) -> R<HashMap<usize, NId>> {
    let n = rows.len();
    let mut res: HashMap<usize, NId> = HashMap::new();
    if n < 2 || nc < 2 {
        return Ok(res);
    }
    let mut cell_geo: Vec<(i64, i64)> = vec![];
    for r2 in rows {
        for &c in r2 {
            cell_geo.push((cx.ir.req_int(c, R)?, cx.ir.req_int(c, RS)?));
        }
    }
    let spans = |ri: i64| cell_geo.iter().any(|&(r, rs)| r < ri && ri < r + rs);
    let covered = |ri: i64| cell_geo.iter().any(|&(r, rs)| r <= ri && ri < r + rs && r != ri);
    struct Info {
        t: String,
        k: i64,
        good: bool,
        fp: Option<NId>,
        c0t: String,
    }
    let mut info: Vec<Info> = vec![];
    for (ri, row) in rows.iter().enumerate() {
        let h = hf_row(&cx.ir, row)?;
        let mut good = h.ok && (1..=2).contains(&h.n);
        if good {
            good = nc >= 3 || (h.n == 1 && {
                let mut c0 = None;
                for &c in row {
                    if T::has_content(&cx.ir, c)? {
                        c0 = Some(c);
                        break;
                    }
                }
                cx.ir.req_int(c0.unwrap(), CS)? >= nc
            });
        }
        if good {
            good = h.first.is_some();
        }
        if good {
            for &c in row {
                if cx.ir.req_int(c, RS)? != 1 {
                    good = false;
                    break;
                }
            }
        }
        if good {
            good = !spans(ri as i64) && !covered(ri as i64);
        }
        info.push(Info { t: h.t, k: h.n, good, fp: h.first, c0t: h.c0t });
    }
    let mut lead: Vec<&'static str> = vec![];
    let mut i = 0usize;
    let mut title_done = false;
    while i < n {
        if !info[i].good {
            break;
        }
        let (t, k) = (info[i].t.clone(), info[i].k);
        let mut c: Option<&'static str> = if rx::is_match(srx(51), &t)? {
            Some("formid")
        } else if rx::is_match(srx(52), &t)? {
            Some("note")
        } else {
            None
        };
        if c.is_none() && !title_done && lead.iter().all(|x| *x == "formid" || *x == "note") {
            let full = k == 1 && rows[i].len() == 1 && {
                let mut f = None;
                for &x in &rows[i] {
                    if T::has_content(&cx.ir, x)? {
                        f = Some(x);
                        break;
                    }
                }
                cx.ir.req_int(f.unwrap(), CS)? >= nc
            };
            if full && nc >= 3 && clen(&t) <= 60 && !rx::is_match(srx(54), &t)? && !rx::is_match(srx(56), &t)? && !rx::is_search(srx(53), &t)? && !(t.ends_with(':') || t.ends_with('：')) && n >= 3 && i + 1 < n && info[i + 1].k >= 2 && !hf_fieldrow(&cx.ir, &rows[i + 1])? {
                c = Some("title");
            }
        }
        let Some(c) = c else { break };
        if c == "title" {
            title_done = true;
        }
        lead.push(c);
        i += 1;
    }
    let mut j = n as i64 - 1;
    let mut tail: Vec<usize> = vec![];
    while j >= i as i64 {
        let x = &info[j as usize];
        if !x.good {
            break;
        }
        let t = x.t.clone();
        let c: Option<&str> = if rx::is_match(srx(52), &t)? {
            Some("note")
        } else if rx::is_match(srx(57), &t)? {
            None
        } else if rx::is_search(srx(50), &t)? {
            Some("paper")
        } else if rx::is_search(srx(49), &t)? {
            Some("sig")
        } else if rx::is_search(srx(48), &t)? && (x.k == 1 || (nc >= 3 && rx::is_search(srx(48), &x.c0t)?)) {
            Some("date")
        } else if x.k == 1 && rx::is_search(srx(53), &t)? && clen(&t) > 12 {
            Some("statement")
        } else {
            None
        };
        if c.is_none() {
            break;
        }
        tail.push(j as usize);
        j -= 1;
    }
    let mut fl: Vec<usize> = vec![];
    if cx.hc.on("hwxtailfw")? {
        while j >= i as i64 {
            let x = &info[j as usize];
            let full1 = x.good && x.k == 1 && rows[j as usize].len() == 1 && {
                let mut f = None;
                for &c in &rows[j as usize] {
                    if T::has_content(&cx.ir, c)? {
                        f = Some(c);
                        break;
                    }
                }
                cx.ir.req_int(f.unwrap(), CS)? >= nc
            };
            if full1 && !rx::is_match(srx(57), &x.t)? {
                tail.push(j as usize);
                fl.push(j as usize);
                j -= 1;
            } else {
                break;
            }
        }
    }
    let mut idx: Vec<usize> = (0..lead.len()).collect();
    idx.extend(tail.iter().copied());
    if idx.len() >= n {
        return Ok(res);
    }
    for &x in &idx {
        let fp = info[x].fp.unwrap();
        let d = cx.ir.dict_copy(fp);
        cx.ir.set(d, TEXT, vstr(&info[x].t));
        cx.ir.set(d, sym("_fwrow"), Val::Bool(true));
        res.insert(x, d);
    }
    for &x in &fl {
        let mut ps: Vec<NId> = vec![];
        for &c in &rows[x] {
            for k in T::kid_vals(&cx.ir, c)? {
                if !t_eq(&cx.ir, &k, "p")? {
                    continue;
                }
                let kn = node(&k)?;
                for ln in peel_lines(cx, kn)? {
                    let q = peel_line(cx, kn, &ln, true)?;
                    ps.push(q);
                }
            }
        }
        if !ps.is_empty() {
            let pt = peel_tight(cx, ps)?;
            let l = cx.ir.node_list(&pt);
            cx.ir.set(res[&x], sym("_ps"), Val::List(l));
        }
    }
    Ok(res)
}

fn rulea_paras(cx: &mut Cx, row: &[NId]) -> R<Vec<NId>> {
    let mut first = None;
    for &c in row {
        if T::has_content(&cx.ir, c)? {
            first = Some(c);
            break;
        }
    }
    let Some(c0) = first else { return bail("index(True)") };
    let ks = T::row_flat_cell(&cx.ir, c0)?.unwrap_or_default();
    let mut res = vec![];
    for k in ks {
        for ln in peel_lines(cx, k)? {
            let x = peel_line(cx, k, &ln, false)?;
            res.push(x);
        }
    }
    Ok(res)
}
pub fn rulea_peel(cx: &mut Cx, blocks: LId) -> R<LId> {
    let bl = cx.ir.list(blocks).clone();
    let mut out: Vec<Val> = vec![];
    for bv in &bl {
        let b = node(bv)?;
        if t_eq(&cx.ir, bv, "box")? {
            let kl = cx.ir.req_list(b, KIDS)?;
            let nk = rulea_peel(cx, kl)?;
            cx.ir.set(b, KIDS, Val::List(nk));
        }
        if !t_eq(&cx.ir, bv, "table")? || cx.ir.list(cx.ir.req_list(b, ROWS)?).len() < 2 {
            out.push(bv.clone());
            continue;
        }
        let rows_l = T::rows_lists(&cx.ir, b)?;
        let rows = T::rows_nodes(&cx.ir, &rows_l)?;
        let all_cells: Vec<NId> = rows.iter().flatten().copied().collect();
        let nc = T::ncols_or(&cx.ir, b, &all_cells, false)?;
        let mut bad = nc < 2;
        if !bad {
            for &c in &all_cells {
                if cx.ir.req_int(c, RS)? != 1 {
                    bad = true;
                    break;
                }
            }
        }
        if bad {
            out.push(bv.clone());
            continue;
        }
        let mut kind: Vec<char> = vec![];
        for r in &rows {
            let mut fc: Vec<NId> = vec![];
            for &c in r {
                if T::has_content(&cx.ir, c)? {
                    fc.push(c);
                }
            }
            if fc.is_empty() {
                kind.push('e');
            } else if fc.len() == 1 && cx.ir.req_int(fc[0], CS)? >= nc && { let ps = T::kid_vals(&cx.ir, fc[0])?; super::p1_title::keep_row(&cx.ir, b, &rows, &ps, kind.len())? } {
                kind.push('o');
            } else if fc.len() == 1 && cx.ir.req_int(fc[0], CS)? >= nc && {
                let mut all = true;
                for k in T::kid_vals(&cx.ir, fc[0])? {
                    let kn = node(&k)?;
                    if t_eq(&cx.ir, &k, "p")? && strip(text_of(&cx.ir, kn)?).is_empty() {
                        continue;
                    }
                    let ok = t_eq(&cx.ir, &k, "p")? || (t_eq(&cx.ir, &k, "box")? && match T::row_flat_cell(&cx.ir, kn)? {
                        None => false,
                        Some(fl) => {
                            let mut a = true;
                            for x in fl {
                                if !t_eq(&cx.ir, &Val::Node(x), "p")? {
                                    a = false;
                                    break;
                                }
                            }
                            a
                        }
                    });
                    if !ok {
                        all = false;
                        break;
                    }
                }
                all
            } {
                kind.push('f');
            } else {
                kind.push('o');
            }
        }
        if !kind.contains(&'o') {
            out.push(bv.clone());
            continue;
        }
        let i0 = kind.iter().position(|c| *c == 'o').unwrap();
        let i1 = kind.len() - 1 - kind.iter().rev().position(|c| *c == 'o').unwrap();
        let head: Vec<usize> = (0..i0).filter(|&i| kind[i] == 'f').collect();
        let foot: Vec<usize> = (i1 + 1..kind.len()).filter(|&i| kind[i] == 'f').collect();
        if head.is_empty() && foot.is_empty() {
            out.push(bv.clone());
            continue;
        }
        let mut hp: Vec<NId> = vec![];
        for (n, &ri) in head.iter().enumerate() {
            let ps = rulea_paras(cx, &rows[ri])?;
            if n == 0 && ps.len() == 1 {
                let tx = cx.ir.req_str(ps[0], TEXT)?.to_string();
                if (2..=50).contains(&clen(&tx)) && !tx.contains('\n') && (rulea_titleok(cx.hc.on("brksent")?, &tx)? || !cx.hc.on("hwxdate")?) {
                    cx.ir.set(ps[0], sym("_rulea_h"), Val::Bool(true));
                }
            }
            hp.extend(ps);
        }
        let mut fp: Vec<NId> = vec![];
        for &ri in &foot {
            fp.extend(rulea_paras(cx, &rows[ri])?);
        }
        if cx.hc.on("hwxtailfw")? {
            hp = peel_tight(cx, hp)?;
            fp = peel_tight(cx, fp)?;
        }
        let mut rest_ix: Vec<usize> = (0..rows.len()).filter(|i| !head.contains(i) && !foot.contains(i)).collect();
        while !rest_ix.is_empty() && kind[rest_ix[0]] == 'e' {
            rest_ix.remove(0);
        }
        while !rest_ix.is_empty() && kind[*rest_ix.last().unwrap()] == 'e' {
            rest_ix.pop();
        }
        let mut rest: Vec<Vec<NId>> = vec![];
        for (i, &ri) in rest_ix.iter().enumerate() {
            let mut nr = vec![];
            for &c in &rows[ri] {
                let n = cx.ir.dict_copy(c);
                cx.ir.set(n, R, Val::Int(i as i64));
                nr.push(n);
            }
            rest.push(nr);
        }
        if hp.is_empty() && fp.is_empty() {
            return bail("IndexError (hp or fp)[0]");
        }
        let f0 = if !hp.is_empty() { hp[0] } else { fp[0] };
        cx.ir.req_str(f0, TEXT)?;
        out.extend(hp.iter().map(|x| Val::Node(*x)));
        let nt = cx.ir.dict_copy(b);
        let rl = new_rows(cx, rest);
        cx.ir.set(nt, ROWS, Val::List(rl));
        out.push(Val::Node(nt));
        out.extend(fp.iter().map(|x| Val::Node(*x)));
    }
    Ok(cx.ir.new_list(out))
}

pub(super) fn lh_hf_cut(cx: &mut Cx, rows: &[Vec<NId>], ri: usize, hk0: NId, nc: i64, cuts: &mut Vec<(usize, T::Cut)>, frc: &mut Vec<bool>) -> R<bool> {
    let row = &rows[ri];
    let mut content: Vec<NId> = vec![];
    for &c in row {
        if T::has_content(&cx.ir, c)? {
            content.push(c);
        }
    }
    let mut keep = true;
    if content.len() == 1 {
        let c0 = content[0];
        let mut p0: Vec<NId> = vec![];
        for k in T::kid_vals(&cx.ir, c0)? {
            if t_eq(&cx.ir, &k, "p")? && !strip(text_of(&cx.ir, node(&k)?)?).is_empty() {
                p0.push(node(&k)?);
            }
        }
        if p0.len() == 1 && ((cx.hc.on("tabshade")? && T::shade_banner(cx, rows, ri, c0, p0[0], nc)?) || (cx.hc.on("tabboldband")? && T::bold_band(cx, rows, ri, c0, p0[0], nc)?)) {
            keep = false;
        }
    }
    if keep && ri == 0 && cx.hc.on("tabbox0")? {
        let tx = text_of(&cx.ir, hk0)?.to_string();
        if rx::is_match(srx(S::TABBOX0_RE), &tx)? && clen(&tx) <= 80 && !rx::is_search(srx(S::SENT_END), &tx)? {
            keep = false;
        }
    }
    if !keep {
        return Ok(false);
    }
    let hk = cx.ir.dict_copy(hk0);
    cx.ir.pop(hk, LIST);
    cx.ir.pop(hk, OUTLINE);
    frc[ri] = true;
    let hps = cx.ir.pop(hk, sym("_ps"));
    let lst: Vec<Val> = match hps {
        Some(Val::List(l)) if !cx.ir.list(l).is_empty() => cx.ir.list(l).clone(),
        Some(v) if cx.ir.truthy(&v) => return bail("_ps type"),
        _ => vec![Val::Node(hk)],
    };
    cx.ir.req_str(hk, TEXT)?;
    cuts.push((ri, T::Cut::Many(lst)));
    Ok(true)
}
fn all_kids_cells(ir: &Ir, rows: &[Vec<NId>], from: usize) -> R<Vec<NId>> {
    let mut v = vec![];
    for r2 in &rows[from.min(rows.len())..] {
        for &c in r2 {
            v.extend(kids_vals(ir, c)?);
        }
    }
    Ok(v)
}
fn nonblank_p_kids(ir: &Ir, c: NId) -> R<Vec<NId>> {
    T::nonblank_kids(ir, c)
}
pub(super) fn lh_hwp_branches(cx: &mut Cx, b: NId, rows: &[Vec<NId>], ri: usize, row: &[NId], full: &[NId], nc: i64, spn: &[bool], fwrun: &[i64], cuts: &mut Vec<(usize, T::Cut)>, frc: &mut Vec<bool>) -> R<bool> {
    let hwx = cx.hc.fmt_in(&["hwp", "hwpx"]);
    if cx.hc.on("tabbox0")? && ri == 0 && full.len() == 1 && hwx && cx.ir.req_int(full[0], RS)? == 1 && {
        let mut a = true;
        for &c in row {
            if cx.ir.req_int(c, RS)? != 1 {
                a = false;
                break;
            }
        }
        a
    } {
        let ks0 = nonblank_p_kids(&cx.ir, full[0])?;
        if ks0.len() == 1 && t_eq(&cx.ir, &Val::Node(ks0[0]), "p")? && !cx.ir.gtruthy(ks0[0], LIST) && !cx.ir.gtruthy(ks0[0], OUTLINE) {
            let t0 = ws_sub_strip(text_of(&cx.ir, ks0[0])?);
            let mut figtab = true;
            let mut anyfig = false;
            let mut np = 0usize;
            for k in all_kids_cells(&cx.ir, rows, 1)? {
                let kv = Val::Node(k);
                let isfig = t_eq(&cx.ir, &kv, "figure")?;
                if !(isfig || (t_eq(&cx.ir, &kv, "p")? && clen(strip(text_of(&cx.ir, k)?)) <= 12 && !rx::is_search(srx(150), text_of(&cx.ir, k)?)?)) {
                    figtab = false;
                }
                if isfig {
                    anyfig = true;
                }
                if t_eq(&cx.ir, &kv, "p")? && !strip(text_of(&cx.ir, k)?).is_empty() {
                    np += 1;
                }
            }
            let figtab = figtab && anyfig && np <= 2;
            if rx::is_match(srx(S::TABBOX0_RE), &t0)? {
                let c0 = t0.chars().next();
                let Some(c0) = c0 else { return bail("empty t0") };
                let lim = if !"□❑■❏◆◇▣".contains(c0) { 80 } else { 45 };
                if clen(&t0) <= lim && !rx::is_search(srx(S::SENT_END), &t0)? && !figtab && !"■❏◆◇▣".contains(c0) && !rx::is_search(srx(168), &t0)? && !rx::is_search(srx(169), &t0)? && !spn[ri] {
                    let k0 = cx.ir.dict_copy(ks0[0]);
                    cx.ir.set(k0, TEXT, vstr(&t0));
                    cuts.push((ri, T::Cut::One(k0)));
                    return Ok(true);
                }
            }
        }
    }
    if cx.hc.on("hwp3p")? && cx.hc.fmt_is("hwp") && nc >= 2 && full.len() == 1 && cx.ir.req_int(full[0], CS)? >= nc && cx.ir.req_int(full[0], RS)? == 1 && fwrun[ri] < 4 && !spn[ri] && {
        let mut anyfig = false;
        for k in all_kids_cells(&cx.ir, rows, 0)? {
            if t_eq(&cx.ir, &Val::Node(k), "figure")? {
                anyfig = true;
                break;
            }
        }
        !anyfig
    } {
        let f3 = T::row_flat_cell(&cx.ir, full[0])?;
        if let Some(f3) = f3 {
            if f3.len() >= 3 {
                let mut allp = true;
                for &k in &f3 {
                    if !t_eq(&cx.ir, &Val::Node(k), "p")? {
                        allp = false;
                        break;
                    }
                }
                if allp {
                    let mut marked = false;
                    for &k in &f3 {
                        if cx.ir.gtruthy(k, OUTLINE) || cx.ir.gtruthy(k, sym("_tocref")) {
                            marked = true;
                            break;
                        }
                    }
                    let mut tot = 0usize;
                    for &k in &f3 {
                        tot += nowslen(text_of(&cx.ir, k)?);
                    }
                    let first_list = cx.ir.gtruthy(f3[0], LIST);
                    let t_first = match cx.ir.get(f3[0], TEXT) {
                        None | Some(Val::None) => String::new(),
                        Some(Val::Str(s)) => s.to_string(),
                        _ => return bail("text type"),
                    };
                    if !marked && tot >= 80 && !first_list && !rx::is_search(srx(170), strip(&t_first))? {
                        frc[ri] = true;
                        let mut lst = vec![];
                        for &k in &f3 {
                            let d = cx.ir.dict_copy(k);
                            cx.ir.set(d, sym("_fwrow"), Val::Bool(true));
                            lst.push(Val::Node(d));
                        }
                        cx.ir.str_or(f3[0], TEXT, "")?;
                        cuts.push((ri, T::Cut::Many(lst)));
                        return Ok(true);
                    }
                }
            }
        }
    }
    if cx.hc.on("mastband")? && {
        let mut a = true;
        for r2 in &rows[..ri] {
            if T::has_content_row(&cx.ir, r2)? {
                a = false;
                break;
            }
        }
        a
    } && full.len() == 1 && hwx && cx.ir.req_int(full[0], CS)? >= nc && cx.ir.req_int(full[0], RS)? == 1 && rows.len() >= 3 && !spn[ri] {
        let fl = T::row_flat_cell(&cx.ir, full[0])?;
        if let Some(fl) = fl {
            if !fl.is_empty() {
                let mut nfig = 0;
                let mut np = 0;
                for &k in &fl {
                    if t_eq(&cx.ir, &Val::Node(k), "figure")? {
                        nfig += 1;
                    }
                    if t_eq(&cx.ir, &Val::Node(k), "p")? {
                        np += 1;
                    }
                }
                if nfig >= 1 && np == 1 && fl.len() == nfig + np {
                    let mut pk = fl[0];
                    for &k in &fl {
                        if t_eq(&cx.ir, &Val::Node(k), "p")? {
                            pk = k;
                            break;
                        }
                    }
                    let pt = ws_sub_strip(text_of(&cx.ir, pk)?);
                    let flat_pt = nows(&pt);
                    if (2..=12).contains(&clen(&flat_pt)) && !rx::is_search(srx(S::SENT_END), &pt)? && !cx.ir.gtruthy(pk, LIST) && !rx::is_search(srx(171), &pt)? && {
                        let arg = if rx::is_search(srx(172), &pt)? { flat_pt.clone() } else { pt.clone() };
                        rx::is_search(srx(173), &arg)?
                    } {
                        let mut lst = vec![];
                        for &k in &fl {
                            if k == pk {
                                let d = cx.ir.dict_copy(k);
                                cx.ir.set(d, TEXT, vstr(&pt));
                                cx.ir.set(d, sym("_mast"), Val::Bool(true));
                                lst.push(Val::Node(d));
                            } else {
                                lst.push(Val::Node(k));
                            }
                        }
                        cuts.push((ri, T::Cut::Many(lst)));
                        return Ok(true);
                    }
                }
            }
        }
    }
    if cx.hc.on("hwfullrow")? && (cx.hc.fmt_is("hwp") || (cx.hc.fmt_is("hwpx") && cx.hc.on("hwxfullrow")?)) && nc >= 2 && full.len() == 1 && cx.ir.req_int(full[0], CS)? >= nc && cx.ir.req_int(full[0], RS)? == 1 && fwrun[ri] < 4 && ri + 1 < rows.len() && !spn[ri] {
        let fk = nonblank_p_kids(&cx.ir, full[0])?;
        let fkv: Vec<Val> = fk.iter().map(|k| Val::Node(*k)).collect();
        if super::p1_title::keep_row(&cx.ir, b, rows, &fkv, ri)? {
            return Ok(true);
        }
        if fk.len() == 1 && t_eq(&cx.ir, &Val::Node(fk[0]), "p")? && !cx.ir.gtruthy(fk[0], LIST) && !headmarked(&cx.ir, fk[0])? && nowslen(text_of(&cx.ir, fk[0])?) >= 4 && {
            let t = text_of(&cx.ir, fk[0])?;
            !rx::is_match(srx(174), t)? || (cx.hc.fmt_is("hwp") && cx.hc.on("hwfwlongnum")? && nowslen(t) >= 60 && rx::is_search(srx(S::SENT_END), strip(t))?)
        } && !rx::is_match(srx(175), text_of(&cx.ir, fk[0])?)?
        {
            let ft0 = text_of(&cx.ir, fk[0])?.to_string();
            let hwpx = cx.hc.fmt_is("hwpx");
            let cnt_content = |cx: &Cx, r2: &[NId]| -> R<usize> {
                let mut n = 0;
                for &c in r2 {
                    if T::has_content(&cx.ir, c)? {
                        n += 1;
                    }
                }
                Ok(n)
            };
            let mut ftitle = hwpx && cx.hc.on("hwxfwtitle")? && ri > 0;
            if ftitle {
                let mut x_all = true;
                for r2 in &rows[..ri] {
                    let n = cnt_content(cx, r2)?;
                    let ok = n == 0 || (n == 1 && {
                        let mut a = false;
                        for &c in r2 {
                            if cx.ir.req_int(c, CS)? >= nc && T::has_content(&cx.ir, c)? {
                                a = true;
                                break;
                            }
                        }
                        !a
                    });
                    if !ok {
                        x_all = false;
                        break;
                    }
                }
                let cond = if x_all {
                    true
                } else {
                    let prev_empty = !T::has_content_row(&cx.ir, &rows[ri - 1])?;
                    let mut any2 = false;
                    if prev_empty {
                        for r2 in &rows[..ri] {
                            if cnt_content(cx, r2)? >= 2 {
                                any2 = true;
                                break;
                            }
                        }
                    }
                    prev_empty && any2
                };
                ftitle = cond;
            }
            if ftitle {
                let mut any_after = false;
                for r2 in &rows[ri + 1..] {
                    if T::has_content_row(&cx.ir, r2)? {
                        any_after = true;
                        break;
                    }
                }
                ftitle = any_after && hwx_firsttitle(cx.hc.on("brksent")?, &ft0)? && !(cx.hc.on("tabshade")? && T::shade_banner(cx, rows, ri, full[0], fk[0], nc)?) && !(cx.hc.on("tabboldband")? && T::bold_band(cx, rows, ri, full[0], fk[0], nc)?);
            }
            if hwpx && cx.hc.on("hwxfwcat")? && ri > 0 && hwx_catrow(&ft0)? {
                let mut pr: Vec<&Vec<NId>> = vec![];
                for r2 in &rows[..ri] {
                    if T::has_content_row(&cx.ir, r2)? {
                        pr.push(r2);
                    }
                }
                let mut nx: Vec<&Vec<NId>> = vec![];
                for r2 in &rows[ri + 1..] {
                    if T::has_content_row(&cx.ir, r2)? {
                        nx.push(r2);
                    }
                }
                let dat = |cx: &Cx, r2: &Vec<NId>| -> R<bool> {
                    if r2.len() < 2 {
                        return Ok(false);
                    }
                    for &c in r2.iter() {
                        if cx.ir.req_int(c, CS)? >= nc {
                            return Ok(false);
                        }
                    }
                    Ok(true)
                };
                if !pr.is_empty() && !nx.is_empty() && dat(cx, pr[pr.len() - 1])? && dat(cx, nx[0])? {
                    let geo = |cx: &Cx, r2: &Vec<NId>| -> R<Vec<(i64, i64)>> {
                        let mut v = vec![];
                        for &c in r2.iter() {
                            v.push((cx.ir.req_int(c, C)?, cx.ir.req_int(c, CS)?));
                        }
                        Ok(v)
                    };
                    if geo(cx, pr[pr.len() - 1])? == geo(cx, nx[0])? {
                        return Ok(true);
                    }
                }
            }
            if ftitle {
                hwx_bandlabel(&ft0)?;
            } else if hwpx && cx.hc.on("hwxfwband")? && ri > 0 && hwx_bandlabel(&ft0)? {
                return Ok(true);
            }
            frc[ri] = true;
            let mut lst = vec![];
            for &k in &fk {
                let d = cx.ir.dict_copy(k);
                cx.ir.set(d, sym("_fwrow"), Val::Bool(true));
                lst.push(Val::Node(d));
            }
            cuts.push((ri, T::Cut::Many(lst)));
            return Ok(true);
        }
    }
    Ok(false)
}

fn arg<'a>(a: &'a [Val], i: usize) -> R<&'a Val> {
    a.get(i).ok_or_else(|| crate::util::Bail("missing arg".into()))
}
fn f_onepage(cx: &mut Cx, a: &[Val]) -> R<Val> {
    Ok(Val::List(hwp_onepage_hf(cx, list_id(arg(a, 0)?)?)?))
}
fn f_titlecell(cx: &mut Cx, a: &[Val]) -> R<Val> {
    Ok(Val::List(hwp_titlecell(cx, list_id(arg(a, 0)?)?)?))
}
fn f_titletab(cx: &mut Cx, a: &[Val]) -> R<Val> {
    Ok(Val::List(hwp_titletab(cx, list_id(arg(a, 0)?)?)?))
}
fn f_brktab(cx: &mut Cx, a: &[Val]) -> R<Val> {
    Ok(Val::List(hwp_brktab(cx, list_id(arg(a, 0)?)?)?))
}
fn f_mastlabel(cx: &mut Cx, a: &[Val]) -> R<Val> {
    Ok(Val::List(hwp_mastlabel(cx, list_id(arg(a, 0)?)?)?))
}
fn f_embargo(cx: &mut Cx, a: &[Val]) -> R<Val> {
    Ok(Val::List(hwp_embargo(cx, list_id(arg(a, 0)?)?)?))
}
fn f_closers(cx: &mut Cx, a: &[Val]) -> R<Val> {
    let sig = match a.get(1) {
        None => false,
        Some(v) => cx.ir.truthy(v),
    };
    Ok(Val::List(hwp_closers(cx, list_id(arg(a, 0)?)?, sig)?))
}
fn f_titlesplit(cx: &mut Cx, a: &[Val]) -> R<Val> {
    if a.len() > 2 {
        return bail("nested call");
    }
    let l = list_id(arg(a, 0)?)?;
    let mut st = false;
    Ok(Val::List(hwp_titlesplit(cx, l, numf(arg(a, 1)?)?, &mut st, l)?))
}
fn f_artsplit(cx: &mut Cx, a: &[Val]) -> R<Val> {
    if a.len() > 1 {
        return bail("nested call");
    }
    Ok(Val::List(hwp_artsplit(cx, list_id(arg(a, 0)?)?)?))
}
fn f_rulea_peel(cx: &mut Cx, a: &[Val]) -> R<Val> {
    Ok(Val::List(rulea_peel(cx, list_id(arg(a, 0)?)?)?))
}
fn str_arg(v: &Val) -> R<String> {
    match v {
        Val::Str(s) => Ok(s.to_string()),
        Val::None => Ok(String::new()),
        _ => bail("str arg"),
    }
}
fn f_bandlabel(_cx: &mut Cx, a: &[Val]) -> R<Val> {
    Ok(Val::Bool(hwx_bandlabel(&str_arg(arg(a, 0)?)?)?))
}
fn f_catrow(_cx: &mut Cx, a: &[Val]) -> R<Val> {
    Ok(Val::Bool(hwx_catrow(&str_arg(arg(a, 0)?)?)?))
}
fn f_firsttitle(_cx: &mut Cx, a: &[Val]) -> R<Val> {
    Ok(Val::Bool(hwx_firsttitle(false, &str_arg(arg(a, 0)?)?)?))
}
pub const FNS: &[(&str, F)] = &[
    ("_hwp_onepage_hf", f_onepage),
    ("_hwp_titlecell", f_titlecell),
    ("_hwp_titletab", f_titletab),
    ("_hwp_brktab", f_brktab),
    ("_hwp_mastlabel", f_mastlabel),
    ("_hwp_embargo", f_embargo),
    ("_hwp_closers", f_closers),
    ("_hwp_titlesplit", f_titlesplit),
    ("_hwp_artsplit", f_artsplit),
    ("_rulea_peel", f_rulea_peel),
    ("_hwx_bandlabel", f_bandlabel),
    ("_hwx_catrow", f_catrow),
    ("_hwx_firsttitle", f_firsttitle),
];

// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use super::api::*;
use super::fam_tables as T;
use super::ir::*;
use super::p1_decl::{declared_shaped, sent_end};
use super::p1_guess::px;
use super::p1_pats as P;
use super::rx::{self, Rx};
use super::rxdata::structure as S;
use super::sym::*;
use crate::util::{strip, R};
use std::collections::HashSet;

fn srx(i: usize) -> Rx {
    Rx(S::PATS, i)
}
fn is_p(ir: &Ir, k: NId) -> bool {
    matches!(ir.get(k, super::sym::T), Some(Val::Str(s)) if &**s == "p")
}
fn is_t(ir: &Ir, k: NId, t: &str) -> bool {
    matches!(ir.get(k, super::sym::T), Some(Val::Str(s)) if &**s == t)
}
fn text<'a>(ir: &'a Ir, k: NId) -> R<&'a str> {
    ir.str_or(k, TEXT, "")
}
fn kids(ir: &Ir, c: NId) -> R<Vec<NId>> {
    ir.nodes_of(ir.req_list(c, KIDS)?)
}
fn content(ir: &Ir, c: NId) -> R<Vec<NId>> {
    let mut out = vec![];
    if !ir.gtruthy(c, KIDS) {
        return Ok(out);
    }
    for k in kids(ir, c)? {
        if !is_p(ir, k) || !strip(text(ir, k)?).is_empty() {
            out.push(k);
        }
    }
    Ok(out)
}
fn all_kids(ir: &Ir, c: NId) -> R<Vec<NId>> {
    if ir.gtruthy(c, KIDS) {
        kids(ir, c)
    } else {
        Ok(vec![])
    }
}
fn bar_pic(ir: &Ir, k: NId) -> R<bool> {
    if ir.gtruthy(k, sym("_bar")) {
        return Ok(true);
    }
    let Some(Val::Node(g)) = ir.get(k, GEOM) else {
        if ir.gtruthy(k, GEOM) {
            return bail("geom type");
        }
        return Ok(false);
    };
    let num = |key: &str| -> R<f64> {
        Ok(match ir.get(*g, sym(key)) {
            Some(Val::Int(i)) => *i as f64,
            Some(Val::Float(f)) => *f,
            Some(Val::Bool(b)) => (*b as i64) as f64,
            None | Some(Val::None) => 0.0,
            Some(v) if !ir.truthy(v) => 0.0,
            _ => return bail("geom value"),
        })
    };
    let (w, h) = (num("w_pt")?, num("h_pt")?);
    Ok(w > 0.0 && h > 0.0 && w >= 10.0 * h)
}
fn caption_match(t: &str) -> R<bool> {
    rx::is_match(srx(S::caption()), t)
}
fn pic_row(ir: &Ir, row: &[NId]) -> R<bool> {
    let mut bars = true;
    'f: for &c in row {
        for k in all_kids(ir, c)? {
            if is_t(ir, k, "figure") && !bar_pic(ir, k)? {
                bars = false;
                break 'f;
            }
        }
    }
    if bars {
        return Ok(false);
    }
    let mut n = 0;
    for &c in row {
        let ks = content(ir, c)?;
        if ks.is_empty() {
            continue;
        }
        if ks.iter().filter(|&&k| is_t(ir, k, "figure")).count() != 1 || ks.iter().any(|&k| !is_t(ir, k, "figure") && !is_p(ir, k)) {
            return Ok(false);
        }
        for &k in &ks {
            if is_p(ir, k) && !caption_match(ir.req_str(k, TEXT)?)? {
                return Ok(false);
            }
        }
        n += 1;
    }
    Ok(n > 0)
}
fn cap_row(ir: &Ir, row: &[NId], above: &[NId], body: f64) -> R<bool> {
    let mut pics: HashSet<i64> = HashSet::new();
    for &c in above {
        if all_kids(ir, c)?.iter().any(|&k| is_t(ir, k, "figure")) {
            let (a, n) = (ir.req_int(c, C)?, ir.req_int(c, CS)?);
            if n > 4096 {
                return bail("cell span");
            }
            pics.extend(a..a + n);
        }
    }
    let mut n = 0;
    for &c in row {
        let ks = content(ir, c)?;
        if ks.is_empty() {
            continue;
        }
        if ks.len() != 1 || !is_p(ir, ks[0]) || clen(strip(ir.req_str(ks[0], TEXT)?)) > 100 || !pics.contains(&ir.req_int(c, C)?) {
            return Ok(false);
        }
        if T::style_f(ir, ks[0], SIZE, 0.0)? >= body + 2.0 && !caption_match(strip(ir.req_str(ks[0], TEXT)?))? {
            return Ok(false);
        }
        n += 1;
    }
    Ok(n > 0)
}
fn drawn(ir: &Ir, row: &[NId]) -> R<Option<bool>> {
    let (mut yes, mut no, mut unknown) = (false, false, false);
    for &c in row {
        match T::bv_of(ir, c)? {
            None => unknown = true,
            Some(bv) => {
                if bv.iter().any(|v| ir.truthy(v)) {
                    yes = true
                } else {
                    no = true
                }
            }
        }
    }
    Ok(if yes != no && !unknown { Some(yes) } else { None })
}
fn undrawn(ir: &Ir, rows: &[Vec<NId>], k: usize) -> R<bool> {
    if let Some(d) = drawn(ir, &rows[k])? {
        return Ok(!d);
    }
    for &c in &rows[k] {
        if T::bv_of(ir, c)?.is_some() {
            return Ok(false);
        }
    }
    let mut ps = vec![];
    for r in &rows[k.saturating_sub(1)..(k + 2).min(rows.len())] {
        let mut ok = !r.is_empty();
        for &c in r {
            ok = ok && T::bv_of(ir, c)?.is_none();
        }
        if !ok {
            continue;
        }
        for &c in r {
            for q in all_kids(ir, c)? {
                if is_p(ir, q) && !strip(text(ir, q)?).is_empty() {
                    ps.push(q);
                }
            }
        }
    }
    if ps.is_empty() {
        return Ok(false);
    }
    for q in ps {
        if !caption_match(ir.req_str(q, TEXT)?)? {
            return Ok(false);
        }
    }
    Ok(true)
}
fn rs1(ir: &Ir, row: &[NId]) -> R<bool> {
    for &c in row {
        if ir.req_int(c, RS)? != 1 {
            return Ok(false);
        }
    }
    Ok(true)
}
pub fn pic_layout(cx: &mut Cx, blocks: LId, body: Option<f64>) -> R<LId> {
    let body = match body {
        Some(b) => b,
        None => {
            let b = T::body_style(cx, blocks)?.0;
            if b != 0.0 {
                b
            } else {
                10.0
            }
        }
    };
    let src = cx.ir.list(blocks).clone();
    let mut out: Vec<Val> = vec![];
    for bv in &src {
        let b = node(bv)?;
        if t_eq(&cx.ir, bv, "box")? {
            let kl = T::kids_list(&cx.ir, b)?;
            let nk = pic_layout(cx, kl, Some(body))?;
            cx.ir.set(b, KIDS, Val::List(nk));
        }
        if !t_eq(&cx.ir, bv, "table")? {
            out.push(bv.clone());
            continue;
        }
        let rows = T::rows_nodes(&cx.ir, &T::rows_lists(&cx.ir, b)?)?;
        if rows.is_empty() || rows[0].is_empty() || !pic_row(&cx.ir, &rows[0])? || !undrawn(&cx.ir, &rows, 0)? {
            out.push(bv.clone());
            continue;
        }
        let mut k = 0;
        while k < rows.len()
            && !rows[k].is_empty()
            && undrawn(&cx.ir, &rows, k)?
            && rs1(&cx.ir, &rows[k])?
            && (pic_row(&cx.ir, &rows[k])? || (k > 0 && pic_row(&cx.ir, &rows[k - 1])? && cap_row(&cx.ir, &rows[k], &rows[k - 1], body)?))
        {
            k += 1;
        }
        if k == 0 || (k < rows.len() && (!cx.hc.fmt_in(&["doc", "rtf"]) || drawn(&cx.ir, &rows[k])? != Some(true))) {
            out.push(bv.clone());
            continue;
        }
        let page = cx.ir.get(b, PAGE).cloned().unwrap_or(Val::Int(1));
        let mut r = 0;
        while r < k {
            let cap: Vec<NId> = if r + 1 < k && !pic_row(&cx.ir, &rows[r + 1])? { rows[r + 1].clone() } else { vec![] };
            let has_cap = !cap.is_empty();
            for &c in &rows[r] {
                cx.ir.req_list(c, KIDS)?;
                let mut ks = content(&cx.ir, c)?;
                for &d in &cap {
                    let (dc, ds) = (cx.ir.req_int(d, C)?, cx.ir.req_int(d, CS)?);
                    let mut under = vec![];
                    for &q in &rows[r] {
                        let qc = cx.ir.req_int(q, C)?;
                        if dc <= qc && qc < dc + ds {
                            under.push(q);
                        }
                    }
                    if under.is_empty() {
                        for &q in &rows[r] {
                            let (qc, qs) = (cx.ir.req_int(q, C)?, cx.ir.req_int(q, CS)?);
                            if qc <= dc && dc < qc + qs {
                                under.push(q);
                            }
                        }
                    }
                    if under.last() == Some(&c) {
                        cx.ir.req_list(d, KIDS)?;
                        ks.extend(content(&cx.ir, d)?);
                    }
                }
                for x in ks {
                    if is_p(&cx.ir, x) && cx.ir.get(x, ROLE).map_or(true, |v| matches!(v, Val::Str(s) if &**s == "paragraph")) {
                        cx.ir.set(x, ROLE, vstr("caption"));
                    }
                    cx.ir.pop(x, IN_CELL);
                    cx.ir.setdefault(x, PAGE, page.clone());
                    out.push(Val::Node(x));
                }
            }
            r += if has_cap { 2 } else { 1 };
        }
        if k < rows.len() {
            let mut moved = vec![];
            for row in &rows[k..] {
                let mut new = vec![];
                for &c in row {
                    let n = cx.ir.dict_copy(c);
                    let nr = cx.ir.req_int(c, super::sym::R)? - k as i64;
                    cx.ir.set(n, super::sym::R, Val::Int(nr));
                    new.push(n);
                }
                moved.push(new);
            }
            let (seg, nc2) = T::compact_cols(cx, moved, false)?;
            let lists: Vec<Val> = seg.iter().map(|r| Val::List(cx.ir.node_list(r))).collect();
            let nl = cx.ir.new_list(lists);
            let n = cx.ir.dict_copy(b);
            cx.ir.set(n, ROWS, Val::List(nl));
            cx.ir.set(n, NCOLS, Val::Int(nc2));
            out.push(Val::Node(n));
        }
    }
    Ok(cx.ir.new_list(out))
}

pub fn mark_body_tables(cx: &mut Cx, blocks: LId) -> R<()> {
    if cx.hc.on("mastkeep")? {
        mark_head_table(cx, blocks)?;
    }
    let src = cx.ir.list(blocks).clone();
    let mut top = vec![];
    for bv in &src {
        let b = node(bv)?;
        if is_p(&cx.ir, b)
            && !strip(text(&cx.ir, b)?).is_empty()
            && cx.ir.get(b, ROLE).map_or(true, |v| matches!(v, Val::Str(s) if &**s == "paragraph"))
            && !cx.ir.gtruthy(b, LIST)
        {
            top.push(b);
        }
    }
    let mut decl: HashSet<NId> = HashSet::new();
    for &b in &top {
        if declared_shaped(cx, b)? {
            decl.insert(b);
        }
    }
    let declared = decl.len() >= 2;
    if !declared {
        let body = T::body_style(cx, blocks)?.0;
        decl = HashSet::new();
        for &b in &top {
            if T::style_f(&cx.ir, b, SIZE, 0.0)? >= body + 1.0 {
                let t = super::ext_f2b::sub_const(px(P::LNWS), cx.ir.req_str(b, TEXT)?, " ")?;
                if super::fam_f2b::is_heading_text(cx, &t, 80, false)? {
                    decl.insert(b);
                }
            }
        }
        if decl.len() < 2 {
            return Ok(());
        }
    }
    let (mut seen, mut running) = (false, declared || decl.len() >= 3);
    for bv in &src {
        let b = node(bv)?;
        if decl.contains(&b) {
            seen = true;
            continue;
        }
        if seen && is_p(&cx.ir, b) {
            let t = strip(text(&cx.ir, b)?);
            if clen(t) >= 30 && sent_end(t)? {
                running = true;
                continue;
            }
        }
        if seen && running && is_t(&cx.ir, b, "table") {
            cx.ir.set(b, sym("_inbody"), Val::Bool(true));
        }
    }
    Ok(())
}
fn mark_head_table(cx: &mut Cx, blocks: LId) -> R<()> {
    let src = cx.ir.list(blocks).clone();
    let mut head = None;
    for bv in &src {
        let b = node(bv)?;
        if !is_t(&cx.ir, b, "figure") && !(is_p(&cx.ir, b) && strip(text(&cx.ir, b)?).is_empty()) {
            head = Some(b);
            break;
        }
    }
    let Some(head) = head else { return Ok(()) };
    if !is_t(&cx.ir, head, "table") {
        return Ok(());
    }
    let rows = T::rows_nodes(&cx.ir, &T::rows_lists(&cx.ir, head)?)?;
    if rows.len() < 3 {
        return Ok(());
    }
    let mut whole = 0usize;
    for bv in &src {
        let b = node(bv)?;
        if is_p(&cx.ir, b) {
            whole += clen(text(&cx.ir, b)?);
        }
    }
    let mut inside = 0usize;
    for &c in rows.iter().flatten() {
        for k in kids(&cx.ir, c)? {
            if is_p(&cx.ir, k) {
                inside += clen(text(&cx.ir, k)?);
            }
        }
    }
    if whole <= inside {
        return Ok(());
    }
    let mut n = 0;
    for bv in &src {
        let b = node(bv)?;
        if is_p(&cx.ir, b) && sent_end(strip(text(&cx.ir, b)?))? {
            n += 1;
        }
    }
    if n >= 3 {
        cx.ir.set(head, sym("_inbody"), vstr("middle"));
    }
    Ok(())
}

fn second_copies(keys: &[(Val, String)]) -> usize {
    let same = |a: &(Val, String), b: &(Val, String)| a.1 == b.1 && val_eq(&a.0, &b.0);
    let (mut n, mut cut) = (keys.len(), usize::MAX);
    while cut != n {
        cut = n;
        for p in 2..=cut / 2 {
            let mut i = cut - p;
            while i > 0 && same(&keys[i - 1], &keys[i - 1 + p]) {
                i -= 1;
            }
            if cut - i >= 2 * p {
                n = n.min(i + p);
            }
        }
    }
    n
}
pub fn box_repeats(cx: &mut Cx, blocks: LId) -> R<()> {
    let src = cx.ir.list(blocks).clone();
    for bv in &src {
        let b = node(bv)?;
        if !t_eq(&cx.ir, bv, "box")? {
            continue;
        }
        let mut list = T::kids_list(&cx.ir, b)?;
        if cx.hc.on("boxcopies")? {
            let ks = cx.ir.nodes_of(list)?;
            if ks.len() > 2000 {
                return bail("box too long");
            }
            let mut run: Vec<NId> = vec![];
            let mut drop: HashSet<NId> = HashSet::new();
            for k in ks.iter().map(|k| Some(*k)).chain(std::iter::once(None)) {
                if let Some(k) = k {
                    if is_p(&cx.ir, k) && cx.ir.gtruthy(k, _AUTHLV) && !strip(text(&cx.ir, k)?).is_empty() {
                        run.push(k);
                        continue;
                    }
                    if is_p(&cx.ir, k) && strip(text(&cx.ir, k)?).is_empty() {
                        continue;
                    }
                }
                let mut keys = vec![];
                for &x in &run {
                    keys.push((cx.ir.get(x, _AUTHLV).cloned().unwrap_or(Val::None), strip(text(&cx.ir, x)?).to_string()));
                }
                let from = second_copies(&keys);
                drop.extend(run[from..].iter().copied());
                run.clear();
            }
            if !drop.is_empty() {
                let kept: Vec<NId> = ks.iter().copied().filter(|k| !drop.contains(k)).collect();
                list = cx.ir.node_list(&kept);
                cx.ir.set(b, KIDS, Val::List(list));
            }
        }
        let ks = cx.ir.nodes_of(list)?;
        let mut kept: Vec<NId> = vec![];
        for &k in &ks {
            if let Some(&p) = kept.last() {
                if is_p(&cx.ir, k) && is_p(&cx.ir, p) && cx.ir.gtruthy(k, _AUTHLV) {
                    let lv = |n: NId| cx.ir.get(n, _AUTHLV).cloned().unwrap_or(Val::None);
                    let (a, z) = (lv(k), lv(p));
                    let t = text(&cx.ir, k)?;
                    if val_eq(&a, &z) && t.chars().any(|c| c != '_' && crate::unitab2::is_w(c) && !is_digit(c)) && strip(t) == strip(text(&cx.ir, p)?) {
                        continue;
                    }
                }
            }
            kept.push(k);
        }
        let nl = cx.ir.node_list(&kept);
        cx.ir.set(b, KIDS, Val::List(nl));
        box_repeats(cx, nl)?;
    }
    Ok(())
}
fn is_digit(c: char) -> bool {
    c.is_ascii_digit() || (!c.is_ascii() && crate::unitab::is_digit_char(c))
}
fn val_eq(a: &Val, b: &Val) -> bool {
    match (a, b) {
        (Val::Int(x), Val::Int(y)) => x == y,
        (Val::Str(x), Val::Str(y)) => x == y,
        (Val::Bool(x), Val::Bool(y)) => x == y,
        (Val::Int(x), Val::Bool(y)) | (Val::Bool(y), Val::Int(x)) => *x == *y as i64,
        _ => false,
    }
}

fn wide_block(ir: &Ir, rows: &[Vec<NId>]) -> R<bool> {
    for r in rows {
        if r.len() < 2 {
            return Ok(false);
        }
        for &c in r {
            if ir.req_int(c, CS)? < 2 {
                return Ok(false);
            }
        }
    }
    Ok(true)
}
fn head_look(ir: &Ir, row: &[NId]) -> R<bool> {
    let dt = |n: NId, k: &str, f: Sym| match ir.get(n, sym(k)) {
        Some(Val::Node(d)) => ir.gtruthy(*d, f),
        _ => false,
    };
    for &c in row {
        let ks = match ir.get(c, KIDS) {
            Some(Val::List(l)) => ir.nodes_of(*l)?,
            _ => vec![],
        };
        let mut ps = vec![];
        for k in ks {
            if !is_p(ir, k) || !strip(text(ir, k)?).is_empty() {
                ps.push(k);
            }
        }
        if ps.len() != 1 || !is_p(ir, ps[0]) || ir.gtruthy(ps[0], LIST) {
            return Ok(false);
        }
        let Some(Val::Str(t)) = ir.get(ps[0], TEXT) else { return bail("head_look: text") };
        if strip(t).chars().count() > 40 {
            return Ok(false);
        }
        let centred = match ir.get(ps[0], sym("pinfo")) {
            Some(Val::Node(d)) => match ir.get(*d, sym("align")) {
                Some(Val::Str(a)) => a.to_uppercase() == "CENTER",
                Some(v) if ir.truthy(v) => return bail("head_look: align"),
                _ => false,
            },
            _ => false,
        };
        if !(dt(ps[0], "style", BOLD) || centred || ir.gtruthy(c, SHADE) || ir.gtruthy(c, FILL)) {
            return Ok(false);
        }
    }
    Ok(!row.is_empty())
}
pub fn grid_cut(cx: &mut Cx, blocks: LId) -> R<LId> {
    let mut out: Vec<NId> = vec![];
    let bl = cx.ir.nodes_of(blocks)?;
    for b in bl {
        if is_t(&cx.ir, b, "box") {
            let kl = cx.ir.req_list(b, KIDS)?;
            let nk = grid_cut(cx, kl)?;
            cx.ir.set(b, KIDS, Val::List(nk));
        }
        grid_cut_one(cx, b, &mut out)?;
    }
    Ok(cx.ir.node_list(&out))
}
fn grid_cut_one(cx: &mut Cx, b: NId, out: &mut Vec<NId>) -> R<()> {
    if !is_t(&cx.ir, b, "table") {
        out.push(b);
        return Ok(());
    }
    let rows = T::rows_nodes(&cx.ir, &T::rows_lists(&cx.ir, b)?)?;
    let n = rows.len();
    if n < 4 {
        out.push(b);
        return Ok(());
    }
    let cells: Vec<NId> = rows.iter().flatten().copied().collect();
    let nc = T::ncols_or(&cx.ir, b, &cells, false)?;
    let mut edges: Vec<HashSet<i64>> = vec![HashSet::new(); n];
    let mut cross = HashSet::new();
    for r in &rows {
        for &c in r {
            let (cr, rs, cc, cs) = (cx.ir.req_int(c, super::sym::R)?, cx.ir.req_int(c, RS)?, cx.ir.req_int(c, C)?, cx.ir.req_int(c, CS)?);
            if cr < 0 {
                return bail("grid_cut: row index");
            }
            for k in cr..(n as i64).min(cr + rs) {
                edges[k as usize].insert(cc);
                edges[k as usize].insert(cc + cs);
                if k > cr {
                    cross.insert(k as usize);
                }
            }
        }
    }
    for e in edges.iter_mut() {
        e.remove(&0);
        e.remove(&nc);
    }
    let key = |ir: &Ir, r: &[NId]| -> R<Vec<(i64, i64, String)>> {
        let mut k = vec![];
        for &c in r {
            k.push((ir.req_int(c, C)?, ir.req_int(c, CS)?, T::cell_key(ir, c)?));
        }
        Ok(k)
    };
    let nums = |s: &str| rx::is_full(srx(110), s);
    let mut cut = None;
    'rows: for ri in 2..n - 1 {
        if cross.contains(&ri) || rows[ri].is_empty() {
            continue;
        }
        let kr = key(&cx.ir, &rows[ri])?;
        if kr.len() >= 2 && kr == key(&cx.ir, &rows[0])? && kr.iter().all(|k| !k.2.is_empty()) {
            let mut all_num = true;
            for k in &kr {
                if !nums(&k.2)? {
                    all_num = false;
                    break;
                }
            }
            let mut single = true;
            for &c in &rows[ri] {
                if cx.ir.req_int(c, RS)? != 1 {
                    single = false;
                    break;
                }
            }
            if !all_num && single {
                cut = Some(ri);
                break;
            }
        }
        let up: HashSet<i64> = edges[..ri].iter().flatten().copied().collect();
        let dn = edges[ri].clone();
        if up.is_empty() || dn.is_empty() || edges[ri + 1] != dn || edges[ri - 1] != up || edges[ri - 2] != up {
            continue;
        }
        for &c in &rows[ri] {
            if !T::has_content(&cx.ir, c)? {
                continue 'rows;
            }
        }
        if up.is_disjoint(&dn) {
            if (up.len() >= 2 && dn.len() >= 2) || (up.len() + dn.len() >= 3 && head_look(&cx.ir, &rows[ri])? && !head_look(&cx.ir, &rows[ri + 1])?) {
                cut = Some(ri);
                break;
            }
            continue;
        }
        if ri < 3 || ri + 2 >= n || edges[ri - 3] != up || edges[ri + 2] != dn {
            continue;
        }
        for &c in &rows[ri] {
            if nums(&T::cell_key(&cx.ir, c)?)? {
                continue 'rows;
            }
        }
        if (up.difference(&dn).count() >= 2 && dn.difference(&up).count() >= 2) || (edges[ri..].iter().all(|e| *e == dn) && wide_block(&cx.ir, &rows[ri..])? != wide_block(&cx.ir, &rows[..ri])?) {
            cut = Some(ri);
            break;
        }
    }
    let Some(cut) = cut else {
        out.push(b);
        return Ok(());
    };
    let mut parts = vec![];
    for (x, y) in [(0, cut), (cut, n)] {
        let mut shifted = vec![];
        for r in &rows[x..y] {
            let mut row = vec![];
            for &c in r {
                let v = cx.ir.req_int(c, super::sym::R)? - x as i64;
                let m = cx.ir.dict_copy(c);
                cx.ir.set(m, super::sym::R, Val::Int(v));
                row.push(m);
            }
            shifted.push(row);
        }
        let (mut seg, mut nc2) = T::compact_cols(cx, shifted, false)?;
        if nc2 > 1 {
            let mut empty_edge = true;
            'seg: for r in &seg {
                for &c in r {
                    if cx.ir.req_int(c, C)? + cx.ir.req_int(c, CS)? == nc2 && (T::has_content(&cx.ir, c)? || cx.ir.req_int(c, CS)? != 1) {
                        empty_edge = false;
                        break 'seg;
                    }
                }
            }
            if empty_edge {
                let mut s2 = vec![];
                for r in &seg {
                    let mut row = vec![];
                    for &c in r {
                        if cx.ir.req_int(c, C)? + cx.ir.req_int(c, CS)? != nc2 {
                            row.push(c);
                        }
                    }
                    s2.push(row);
                }
                seg = s2;
                nc2 -= 1;
            }
        }
        let rl: Vec<Val> = seg.iter().map(|r| Val::List(cx.ir.node_list(r))).collect();
        let rows_l = cx.ir.new_list(rl);
        let d = cx.ir.dict_copy(b);
        cx.ir.set(d, ROWS, Val::List(rows_l));
        cx.ir.set(d, NCOLS, Val::Int(nc2));
        cx.ir.set(d, sym("_gapafter"), Val::Int(1));
        parts.push(d);
    }
    out.push(parts[0]);
    grid_cut_one(cx, parts[1], out)
}

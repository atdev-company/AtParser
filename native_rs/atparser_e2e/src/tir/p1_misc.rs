// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use super::api::*;
use super::fam_tables as T;
use super::ir::*;
use super::sym::*;
use crate::e2e_ppt::px::{clen, Rx};
use crate::structure::re::Mode;
use crate::tir::rx::to_chars;
use crate::util::{is_space, strip, R};
use std::collections::{HashMap, HashSet};

macro_rules! rx {
    ($p:expr) => {
        crate::rxp!($p, 0)
    };
}
fn kids(ir: &Ir, c: NId) -> R<Vec<NId>> {
    ir.nodes_of(ir.req_list(c, KIDS)?)
}
fn is_t(ir: &Ir, k: NId, t: &str) -> bool {
    matches!(ir.get(k, T), Some(Val::Str(s)) if &**s == t)
}
fn text(ir: &Ir, k: NId) -> R<&str> {
    ir.str_or(k, TEXT, "")
}
fn size_of(ir: &Ir, k: NId) -> R<f64> {
    T::style_f(ir, k, SIZE, 0.0)
}
fn bold(ir: &Ir, k: NId) -> bool {
    matches!(ir.get(k, STYLE), Some(Val::Node(s)) if ir.gtruthy(*s, BOLD))
}
pub fn lineless(cx: &mut Cx, t: NId) -> R<bool> {
    if !cx.hc.on("undrawn")? {
        return Ok(false);
    }
    let doc = cx.hc.fmt_in(&["docx", "doc"]);
    let ir = &cx.ir;
    let cells: Vec<NId> = T::rows_nodes(ir, &T::rows_lists(ir, t)?)?.into_iter().flatten().collect();
    for &c in &cells {
        let lines = T::bv_of(ir, c)?.map_or(false, |v| v.iter().any(|x| ir.truthy(x)));
        if lines || ir.gtruthy(c, FILL) || ir.gtruthy(c, SHADE) {
            return Ok(false);
        }
    }
    if doc {
        return Ok(true);
    }
    for &c in &cells {
        if T::bv_of(ir, c)?.is_none() {
            return Ok(false);
        }
    }
    Ok(true)
}
pub fn ruled_list(ir: &Ir, t: NId) -> R<bool> {
    let rows = T::rows_nodes(ir, &T::rows_lists(ir, t)?)?;
    let cells: Vec<NId> = rows.iter().flatten().copied().collect();
    if rows.len() < 4 || cells.len() != rows.len() {
        return Ok(false);
    }
    let mut bvs = vec![];
    for &c in &cells {
        match T::bv_of(ir, c)? {
            Some(v) if !v.is_empty() => {
                if v.len() < 4 {
                    return bail("bv index");
                }
                if !ir.truthy(&v[0]) || !ir.truthy(&v[1]) {
                    return Ok(false);
                }
                bvs.push(v);
            }
            _ => return Ok(false),
        }
    }
    if !ir.truthy(&bvs[0][2]) || !ir.truthy(&bvs[bvs.len() - 1][3]) || !bvs.windows(2).all(|w| ir.truthy(&w[0][3]) || ir.truthy(&w[1][2])) {
        return Ok(false);
    }
    let mut ks: Vec<Vec<NId>> = vec![];
    for &c in &cells {
        let mut v = vec![];
        for k in kids(ir, c)? {
            if !is_t(ir, k, "p") || !strip(text(ir, k)?).is_empty() {
                v.push(k);
            }
        }
        ks.push(v);
    }
    if ks.iter().flatten().any(|&k| !is_t(ir, k, "p")) || ks[0].len() != 1 || !(ks[1..].iter().all(|x| x.is_empty()) || ks[1..].iter().all(|x| x.len() == 1)) {
        return Ok(false);
    }
    let look = |i: usize| (ir.get(cells[i], FILL).cloned().unwrap_or(Val::None), ir.gtruthy(cells[i], SHADE), ks[i].first().map_or(false, |&k| bold(ir, k)));
    let first = look(1);
    for i in 2..cells.len() {
        let x = look(i);
        if !ir.eq(&x.0, &first.0) || x.1 != first.1 || x.2 != first.2 {
            return Ok(false);
        }
    }
    Ok(true)
}

fn field_row(ir: &Ir, t: NId) -> R<bool> {
    let rows = T::rows_nodes(ir, &T::rows_lists(ir, t)?)?;
    let total: usize = rows.iter().map(|r| r.len()).sum();
    let mut cells = vec![];
    for &c in rows.iter().flatten() {
        if T::has_content(ir, c)? {
            cells.push((ir.req_int(c, R)?, ir.req_int(c, C)?, c));
        }
    }
    cells.sort_by_key(|x| (x.0, x.1));
    if cells.len() < 2 || cells.len() % 2 != 0 || cells.len() != total || cells.iter().any(|x| x.0 != cells[0].0) {
        return Ok(false);
    }
    for x in &cells {
        if !T::bv_of(ir, x.2)?.map_or(false, |v| v.iter().any(|y| ir.truthy(y))) {
            return Ok(false);
        }
    }
    let look = |c: NId| -> R<(Vec<NId>, bool, f64)> {
        let mut ps = vec![];
        for k in kids(ir, c)? {
            if is_t(ir, k, "p") && !strip(text(ir, k)?).is_empty() {
                ps.push(k);
            }
        }
        let b = !ps.is_empty() && ps.iter().all(|&k| bold(ir, k));
        let mut size: Option<f64> = None;
        for &k in &ps {
            let s = size_of(ir, k)?;
            if size.map_or(true, |m| s > m) {
                size = Some(s);
            }
        }
        Ok((ps, b, size.unwrap_or(0.0)))
    };
    for pair in cells.chunks(2) {
        let (lab, val) = (pair[0].2, pair[1].2);
        let (ps, b, size) = look(lab)?;
        let mut content = 0;
        for k in kids(ir, lab)? {
            if !is_t(ir, k, "p") || !strip(text(ir, k)?).is_empty() {
                content += 1;
            }
        }
        if ps.len() != 1 || content != 1 {
            return Ok(false);
        }
        let t = text(ir, ps[0])?;
        let word: String = t.chars().filter(|c| !is_space(*c)).collect();
        let digit = |c: char| c.is_ascii_digit() || (!c.is_ascii() && crate::unitab::is_digit_char(c));
        if strip(t).contains('\n') || clen(&word) > 15 || word.chars().any(digit) || !word.chars().any(crate::xtab::isalpha)
            || rx!(r"\s*(?:[0-9]{1,3}|[IVXivx]{1,5}|[\u2160-\u216b\u2460-\u2473\u3260-\u326d\u3131-\u314e])\s*[.)]?\s*").full(&word)?
        {
            return Ok(false);
        }
        let (_, vbold, vsize) = look(val)?;
        let tint = ir.get(lab, sym("tint")).cloned().unwrap_or(Val::None);
        let vtint = ir.get(val, sym("tint")).cloned().unwrap_or(Val::None);
        if !(b || ir.truthy(&tint)) || vsize > size + 0.3 || (ir.eq(&vtint, &tint) && (vbold || !b)) {
            return Ok(false);
        }
    }
    Ok(true)
}
fn walk_fields(ir: &Ir, l: &[NId], found: &mut Vec<NId>, depth: usize) -> R<()> {
    if depth > 100 {
        return bail("tables too deep");
    }
    for &b in l {
        if is_t(ir, b, "table") {
            if field_row(ir, b)? {
                found.push(b);
            }
            for c in T::rows_nodes(ir, &T::rows_lists(ir, b)?)?.into_iter().flatten() {
                if ir.gtruthy(c, KIDS) {
                    walk_fields(ir, &kids(ir, c)?, found, depth + 1)?;
                }
            }
        } else if is_t(ir, b, "box") && ir.gtruthy(b, KIDS) {
            walk_fields(ir, &kids(ir, b)?, found, depth + 1)?;
        }
    }
    Ok(())
}
pub fn mark_field_rows(cx: &mut Cx, blocks: LId) -> R<()> {
    let mut found = vec![];
    walk_fields(&cx.ir, &cx.ir.nodes_of(blocks)?, &mut found, 0)?;
    let ir = &cx.ir;
    let boxed = |b: NId| -> R<bool> {
        let mut vals = vec![];
        for c in T::rows_nodes(ir, &T::rows_lists(ir, b)?)?.into_iter().flatten() {
            if T::has_content(ir, c)? {
                vals.push(c);
            }
        }
        let Some(&last) = vals.last() else { return bail("field row without content") };
        let mut ps = vec![];
        for k in kids(ir, last)? {
            if is_t(ir, k, "p") && !strip(text(ir, k)?).is_empty() {
                ps.push(k);
            }
        }
        let mut sizes: Vec<f64> = vec![];
        let mut chars = 0;
        for &k in &ps {
            let s = size_of(ir, k)?;
            if !sizes.contains(&s) {
                sizes.push(s);
            }
            chars += clen(strip(text(ir, k)?));
        }
        Ok(vals.len() == 2 && ps.len() >= 2 && sizes.len() == 1 && chars >= 30)
    };
    let mark = found.len() >= 2 || !found.is_empty() && boxed(found[0])?;
    if mark {
        for b in found {
            cx.ir.set(b, sym("_field"), Val::Bool(true));
        }
    }
    Ok(())
}

pub fn with_note(ir: &mut Ir, label: &[NId], title: &[NId]) -> R<Option<(Vec<NId>, NId, Vec<NId>)>> {
    if label.len() != 1 || !(2..=3).contains(&title.len()) || label.iter().chain(title.iter()).any(|&k| !is_t(ir, k, "p")) {
        return Ok(None);
    }
    let head = strip(ir.req_str(label[0], TEXT)?).to_string();
    let chars = to_chars(&head);
    let annex = rx!(r"[<\u3008\u300a\[\u3010(]?\s*(?:\ubd99\s?\uc784|\ubcc4\s?\ucca8|\ubcc4\s?\uc9c0|\ucc38\s?\uace0|\ucca8\s?\ubd80|\ubd80\s?\ub85d|\ubcc4\s?\ud45c)\s*(?:\uc790\ub8cc)?\s*(\d{0,2})(?=[\s\]>\u3011:.)-]|$)").ex(&chars, 0, Mode::Match)?;
    let is_annex = annex.map_or(false, |m| chars[m[1] as usize..].iter().all(|c| " \t.)]>".contains(*c)));
    let ord = rx!(r"\W?\s*(?:\uc81c\s*)?(?:\d{1,2}|[\uac00-\ud558]|[\u2160-\u216b]|[IVX]{1,4}|[\u2460-\u2473]|[\u2776-\u2793]|[\U000f02b1-\U000f02c4]|[A-Z])\s*[.)]?\s*\W?|[^\W\d]{1,8}\s?\d{1,2}\s*[.)]?");
    if !(is_annex || ord.full(&head)?) {
        return Ok(None);
    }
    let mut size = vec![];
    for &k in title {
        size.push(size_of(ir, k)?);
    }
    let max = size.iter().copied().fold(f64::MIN, f64::max);
    let big: Vec<usize> = (0..size.len()).filter(|&i| size[i] > max - 1.0).collect();
    let (Some(&b0), Some(&b1)) = (big.first(), big.last()) else { return bail("band sizes") };
    if big.len() != b1 - b0 + 1 {
        return Ok(None);
    }
    for &k in &title[b0..=b1] {
        if ir.gtruthy(k, LIST) || strip(ir.req_str(k, TEXT)?).contains('\n') {
            return Ok(None);
        }
    }
    let mut words = vec![];
    for &i in &big {
        words.push(strip(ir.req_str(title[i], TEXT)?).to_string());
    }
    let words = words.join(" ");
    let cs = to_chars(&words);
    let aside = rx!(r"[(\uff08][^()\uff08\uff09]*[)\uff09]");
    let (mut pos, mut outside) = (0usize, 0usize);
    while pos < cs.len() {
        let Some(m) = aside.ex(&cs, pos, Mode::Search)? else { break };
        let (a, z) = (m[0] as usize, m[1] as usize);
        outside += a - pos;
        pos = z;
    }
    outside += cs.len() - pos;
    if outside > 60 {
        return Ok(None);
    }
    let t = ir.dict_copy(title[b0]);
    ir.set(t, TEXT, vstr(&words));
    Ok(Some((title[..b0].to_vec(), t, title[b1 + 1..].to_vec())))
}

fn mark_class(ir: &Ir, b: NId) -> R<Option<f64>> {
    let Some(c) = text(ir, b)?.trim_start_matches(is_space).chars().next() else { return Ok(None) };
    let sets = ["\u{25a1}\u{25a0}\u{25c6}\u{25c7}\u{25a3}\u{274f}\u{2751}\u{25fc}\u{25fb}\u{25a2}\u{25c8}", "\u{25cb}\u{25cf}\u{25ce}\u{3147}\u{25e6}\u{274d}\u{26ac}\u{110b}\u{25ef}\u{ffee}", "-\u{2013}\u{2014}\u{2015}\u{2212}\u{2010}", "*\u{203b}"];
    Ok(sets.iter().position(|s| s.contains(c)).map(|i| i as f64))
}
fn mark_x(ir: &Ir, b: NId, unit: f64) -> R<Option<f64>> {
    let Some(Val::Node(pi)) = ir.get(b, sym("pinfo")) else { return Ok(None) };
    let pi = *pi;
    if matches!(ir.get(pi, sym("align")), Some(Val::Str(s)) if &**s == "CENTER" || &**s == "RIGHT") {
        return Ok(None);
    }
    let num = |v: &Val| -> R<f64> {
        Ok(match v {
            Val::Int(i) => *i as f64,
            Val::Float(f) => *f,
            _ => return bail("position type"),
        })
    };
    let Some(left) = ir.get(pi, sym("left")) else { return Ok(None) };
    let left = num(left)?;
    let seq = |v: &Val| -> R<Vec<Val>> {
        Ok(match v {
            Val::List(l) => ir.list(*l).clone(),
            Val::Tuple(t) => t.as_ref().clone(),
            _ => return bail("sequence type"),
        })
    };
    let mut blank = 0.0;
    if let Some(v) = ir.get(pi, sym("rsegs")) {
        if ir.truthy(v) {
            for sv in seq(v)? {
                let s = seq(&sv)?;
                let Some(Val::Str(t)) = s.first() else { return bail("segment") };
                let n = t.chars().take_while(|c| matches!(c, ' ' | '\u{a0}' | '\u{3000}')).count();
                let w: f64 = t.chars().take(n).map(|c| if c == '\u{3000}' { 1.0 } else { 0.5 }).sum();
                let size = match s.get(1) {
                    Some(v) if ir.truthy(v) => num(v)?,
                    Some(_) => 10.0,
                    None => return bail("segment"),
                };
                blank += w * size;
                if n < clen(t) {
                    break;
                }
            }
        }
    }
    let indent = match ir.get(pi, sym("indent")) {
        Some(v) if ir.truthy(v) => num(v)?.max(0.0),
        _ => 0.0,
    };
    Ok(Some((left + indent) * unit / 100.0 + blank))
}
fn list_runs(ir: &Ir, blocks: &[NId], out: &mut Vec<Vec<NId>>, depth: usize) -> R<()> {
    if depth > 100 {
        return bail("boxes too deep");
    }
    let mut run = vec![];
    for &b in blocks {
        let para = ir.get(b, ROLE).map_or(true, |v| matches!(v, Val::Str(s) if &**s == "paragraph"));
        let p = is_t(ir, b, "p");
        if p && ir.gtruthy(b, LIST) && para {
            let Some(Val::Node(l)) = ir.get(b, LIST) else { return bail("list type") };
            if !ir.gtruthy(*l, sym("explicit")) {
                run.push(b);
                continue;
            }
        }
        if p && (strip(text(ir, b)?).is_empty()
            || matches!(ir.get(b, ROLE), Some(Val::Str(s)) if &**s == "comment" || &**s == "header" || &**s == "footer")
            || para && mark_class(ir, b)? == Some(3.0))
        {
            continue;
        }
        if !run.is_empty() {
            out.push(std::mem::take(&mut run));
        }
        if is_t(ir, b, "box") && ir.gtruthy(b, KIDS) {
            list_runs(ir, &kids(ir, b)?, out, depth + 1)?;
        }
    }
    if !run.is_empty() {
        out.push(run);
    }
    Ok(())
}
pub fn relevel(cx: &mut Cx, blocks: LId, unit: f64) -> R<()> {
    let mut runs = vec![];
    list_runs(&cx.ir, &cx.ir.nodes_of(blocks)?, &mut runs, 0)?;
    let below = |c: f64, x: Option<f64>, d: f64, y: Option<f64>| c > d || (c < d && d <= c + 1.5 && matches!((x, y), (Some(x), Some(y)) if x > y + 3.0));
    for run in runs {
        if run.len() > 3000 {
            return bail("list run too long");
        }
        let (mut cls, mut xs, mut lv, mut ln) = (vec![], vec![], vec![], vec![]);
        for &b in &run {
            cls.push(mark_class(&cx.ir, b)?);
            xs.push(mark_x(&cx.ir, b, unit)?);
            let Some(Val::Node(l)) = cx.ir.get(b, LIST) else { return bail("list type") };
            let l = *l;
            ln.push(l);
            lv.push(match cx.ir.get(l, LEVEL) {
                None => 0i64,
                Some(Val::Int(i)) => *i,
                _ => return bail("list level"),
            });
        }
        let Some(c0) = cls[0] else { continue };
        let mut upside = false;
        if (lv[0] as f64) <= c0 {
            for i in 1..run.len() {
                let j = (0..i).rev().find(|&j| lv[j] < lv[i] && cls[j].is_some());
                if let (Some(j), Some(ci)) = (j, cls[i]) {
                    let cj = cls[j].unwrap_or(0.0);
                    if ci < cj && !below(ci, xs[i], cj, xs[j]) {
                        upside = true;
                        break;
                    }
                }
            }
            if !upside {
                continue;
            }
        }
        let mut stack: Vec<(f64, Option<f64>)> = vec![];
        if lv[0] != 0 {
            if lv[0] < 0 {
                return bail("list level");
            }
            let all = c0 as i64;
            stack = ((all - lv[0]).max(0)..all).map(|c| (c as f64, None)).collect();
        }
        for i in 0..run.len() {
            let mine = match cls[i] {
                None => {
                    let mut same = None;
                    let n = 1 + lv[i - 1] - lv[i];
                    for _ in 0..n.min(100) {
                        same = stack.pop();
                    }
                    match same {
                        Some(s) if lv[i] == lv[i - 1] => s,
                        _ => (stack.last().map_or(-1.0, |s| s.0) + 0.5, xs[i]),
                    }
                }
                Some(c) => {
                    while let Some(&(d, y)) = stack.last() {
                        if below(c, xs[i], d, y) {
                            break;
                        }
                        stack.pop();
                    }
                    (c, xs[i])
                }
            };
            let new = stack.len().min(5) as i64;
            stack.push(mine);
            if new != lv[i] {
                cx.ir.set(ln[i], LEVEL, Val::Int(new));
            }
        }
    }
    Ok(())
}

pub fn own_rows(ir: &Ir, t: NId, ncols: i64) -> R<HashMap<i64, i64>> {
    let rows = T::rows_nodes(ir, &T::rows_lists(ir, t)?)?;
    let mut occ: HashMap<(i64, i64), NId> = HashMap::new();
    let mut area = 0i64;
    for &c in rows.iter().flatten() {
        let (r, col, rs, cs) = (ir.req_int(c, R)?, ir.req_int(c, C)?, ir.req_int(c, RS)?, ir.req_int(c, CS)?);
        area = area.saturating_add(rs.max(0).saturating_mul(cs.max(0)));
        if area > 200_000 {
            return bail("table too large");
        }
        for a in 0..rs {
            for b in 0..cs {
                occ.insert((r + a, col + b), c);
            }
        }
    }
    if ncols > 4096 || (rows.len() as i64).saturating_mul(ncols) > 400_000 {
        return bail("table too large");
    }
    let tx = |c: NId| -> R<String> {
        let mut v = vec![];
        for k in kids(ir, c)? {
            v.push(strip(text(ir, k)?).to_string());
        }
        Ok(strip(&v.join(" ")).to_string())
    };
    let amount = rx!(r"[△▲▽▼+\-−–]?\s*\d[\d,.]*\s*(?:%p?|p)?");
    let bracketed = rx!(r"\(.*\)|\[.*\]|[-−–―]");
    let item = rx!(r#"[\u2460-\u24ff\u2776-\u2793]|[^\w\s(\[<{〈《「『【'"‘“△▲▽▼+\-−–]|\(?[0-9가-하a-z][.)]\s"#);
    let mut res = HashMap::new();
    for r in 1..rows.len() as i64 {
        let mut pairs: Vec<(String, String, i64, bool)> = vec![];
        let (mut left, mut right) = (0usize, 0usize);
        let mut seen: HashSet<(NId, NId)> = HashSet::new();
        let mut broke = false;
        for j in 0..ncols {
            let (Some(&u), Some(&d)) = (occ.get(&(r - 1, j)), occ.get(&(r, j))) else { continue };
            if !seen.insert((u, d)) {
                continue;
            }
            if u == d {
                left += pairs.is_empty() as usize;
                right += !pairs.is_empty() as usize;
                continue;
            }
            let (a, b) = (T::need_bv(ir, u)?, T::need_bv(ir, d)?);
            if a.len() < 4 || b.len() < 4 {
                return bail("bv index");
            }
            if ir.truthy(&a[3]) || ir.truthy(&b[2]) {
                broke = true;
                break;
            }
            let framed = ir.truthy(&a[0]) && ir.truthy(&a[1]) && ir.truthy(&b[0]) && ir.truthy(&b[1]);
            pairs.push((tx(u)?, tx(d)?, j, framed));
        }
        if broke {
            continue;
        }
        let both: Vec<&(String, String, i64, bool)> = pairs.iter().filter(|p| !p.0.is_empty() && !p.1.is_empty()).collect();
        let low: Vec<&(String, String, i64, bool)> = pairs.iter().filter(|p| !p.1.is_empty()).collect();
        if both.len() < 2 || right >= pairs.len() {
            continue;
        }
        let mut all_br = true;
        for p in &low {
            all_br = all_br && bracketed.full(&p.1)?;
        }
        let mut all_item = true;
        for p in &low {
            all_item = all_item && item.is_match(&p.1)?;
        }
        if all_br || all_item {
            continue;
        }
        let mut amounts = false;
        for p in &both {
            amounts = amounts || amount.full(&p.0)? && amount.full(&p.1)?;
        }
        if (left > 0 && amount.full(&low[0].1)? || pairs[0].1.is_empty() && !amounts) && both.iter().all(|p| p.3) {
            continue;
        }
        res.insert(r, low[0].2);
    }
    Ok(res)
}

fn light_fill(v: &str) -> R<Option<bool>> {
    let v = v.trim_start_matches('#').to_lowercase();
    if v.chars().count() != 6 || v == "ffffff" {
        return Ok(None);
    }
    if !v.bytes().all(|b| b.is_ascii_hexdigit()) {
        return crate::tir::ir::bail("light_fill: odd colour");
    }
    let h = |i: usize| u8::from_str_radix(&v[i..i + 2], 16).map(f64::from).unwrap_or(0.0);
    Ok(Some(0.299 * h(0) + 0.587 * h(2) + 0.114 * h(4) > 150.0))
}
pub fn box_with_heads(ir: &Ir, t: NId) -> R<bool> {
    let rows = T::rows_nodes(ir, &T::rows_lists(ir, t)?)?;
    let cells: Vec<NId> = rows.iter().flatten().copied().collect();
    if cells.len() != rows.len() || cells.is_empty() {
        return Ok(false);
    }
    for &c in &cells {
        match T::bv_of(ir, c)? {
            Some(v) if !v.is_empty() && v.iter().all(|x| ir.truthy(x)) => {}
            _ => return Ok(false),
        }
    }
    let mut fills = vec![];
    for &c in &cells {
        let v = match ir.get(c, FILL) {
            Some(v) if ir.truthy(v) => Some(v),
            _ => ir.get(c, SHADE).filter(|v| ir.truthy(v)),
        };
        fills.push(match v {
            None => None,
            Some(Val::Str(s)) => light_fill(s)?,
            Some(_) => return crate::tir::ir::bail("fill type"),
        });
    }
    if fills[0] != Some(true) || fills.contains(&Some(false)) {
        return Ok(false);
    }
    for (&c, f) in cells.iter().zip(&fills) {
        if f.is_some() {
            let mut n = 0;
            for k in ir.nodes_of(ir.req_list(c, KIDS)?)? {
                if !matches!(ir.get(k, crate::tir::sym::T), Some(Val::Str(s)) if &**s == "p") || !strip(ir.str_or(k, TEXT, "")?).is_empty() {
                    n += 1;
                }
            }
            if n != 1 || strip(&T::cell_text(ir, c)?).chars().count() > 150 {
                return Ok(false);
            }
        }
    }
    for (&c, f) in cells.iter().zip(&fills) {
        if f.is_none() && T::has_content(ir, c)? {
            return Ok(true);
        }
    }
    Ok(false)
}

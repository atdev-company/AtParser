// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use super::geom::*;
use super::h::*;
use super::pyre;
use super::st::*;
use std::collections::{BTreeMap, HashMap, HashSet};

const R168_G: &str = "\u{274d}\u{274f}\u{2750}\u{2752}\u{25a3}\u{25fd}\u{25fe}";
pub fn lmarker(text: &str) -> Option<String> {
    let mk = list_marker(text);
    if mk.is_none() {
        let t = lstrip(text);
        let c0 = t.chars().next();
        let in_g = match c0 {
            None => true,
            Some(c) => R168_G.contains(c),
        };
        if in_g && !strip(&csl(t, 1, None)).is_empty() && hc163("pdflistglyph2") {
            return Some(c0.unwrap().to_string());
        }
    }
    mk
}
fn kind(u: &V) -> String {
    match u.get("kind") {
        Some(V::Str(s)) => s.to_string(),
        _ => String::new(),
    }
}
fn usize_f(u: &V) -> f64 {
    match u.get("size") {
        Some(v) => num(&v),
        None => 10.0,
    }
}
fn bbox(u: &V) -> Bb {
    u.bx("bbox")
}
fn sort_by_top(v: &mut Vec<V>) {
    v.sort_by(|a, b| bbox(a)[1].partial_cmp(&bbox(b)[1]).unwrap());
}
fn sort_by_top_x(v: &mut Vec<V>) {
    v.sort_by(|a, b| (bbox(a)[1], bbox(a)[0]).partial_cmp(&(bbox(b)[1], bbox(b)[0])).unwrap());
}
fn ubb(vs: &[V]) -> Bb {
    union_all(&vs.iter().map(bbox).collect::<Vec<_>>()).unwrap()
}

fn vgaps(units: &[V], x0: f64, x1: f64) -> Vec<(f64, f64)> {
    let mut ivs: Vec<(f64, f64)> = units.iter().map(|u| (bbox(u)[0], bbox(u)[2])).collect();
    ivs.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let mut gaps = vec![];
    let mut cur = x0;
    for (a, b) in ivs {
        if a > cur {
            gaps.push((cur, a));
        }
        cur = pmax(cur, b);
    }
    gaps.into_iter().filter(|g| g.0 > x0 && g.1 < x1).collect()
}
fn bare_num(t: &str) -> bool {
    pyre::is_match(r"^\d{1,4}$", t)
}
fn stack_blocks(units: &[V]) -> Option<Vec<V>> {
    let segs: Vec<V> = units.iter().filter(|u| kind(u) == "seg").cloned().collect();
    if segs.len() < 4 {
        return None;
    }
    let idx: HashMap<usize, usize> = segs.iter().enumerate().map(|(i, s)| (pid(s), i)).collect();
    let mut parent: Vec<usize> = (0..segs.len()).collect();
    fn find(p: &mut Vec<usize>, mut a: usize) -> usize {
        while p[a] != a {
            p[a] = p[p[a]];
            a = p[a];
        }
        a
    }
    let mut srt = segs.clone();
    sort_by_top(&mut srt);
    for i in 0..srt.len() {
        let a = &srt[i];
        let ab = bbox(a);
        for b in &srt[i + 1..] {
            let bb = bbox(b);
            if bb[1] - ab[3] > 2.0 * (ab[3] - ab[1]) {
                break;
            }
            let h = pmax(1.0, pmin(ab[3] - ab[1], bb[3] - bb[1]));
            let gap = bb[1] - ab[3];
            if lmarker(&b.st("text")).is_some() && gap > 0.0 {
                continue;
            }
            if -0.3 * h <= gap && gap <= 0.8 * h && h_overlap(&ab, &bb) > 0.3 * pmin(ab[2] - ab[0], bb[2] - bb[0]) {
                let ra = find(&mut parent, idx[&pid(a)]);
                let rb = find(&mut parent, idx[&pid(b)]);
                parent[ra] = rb;
            }
        }
    }
    let mut groups: Vec<(usize, Vec<V>)> = vec![];
    for s in &segs {
        let r = find(&mut parent, idx[&pid(s)]);
        match groups.iter_mut().find(|g| g.0 == r) {
            Some(g) => g.1.push(s.clone()),
            None => groups.push((r, vec![s.clone()])),
        }
    }
    if groups.iter().all(|g| g.1.len() == 1) {
        return None;
    }
    let mut out: Vec<V> = units.iter().filter(|u| kind(u) != "seg").cloned().collect();
    for (_, mut g) in groups {
        g.sort_by(|a, b| (bbox(a)[1], bbox(a)[0]).partial_cmp(&(bbox(b)[1], bbox(b)[0])).unwrap());
        let sz = g[0].get("size").unwrap_or(it(10));
        let bb = ubb(&g);
        out.push(dd(vec![("kind", st("blk")), ("bbox", bbt(bb)), ("members", lst(g)), ("size", sz)]));
    }
    Some(out)
}
fn number_column(units: &[V]) -> bool {
    let nums: Vec<&V> = units.iter().filter(|u| kind(u) == "seg" && bare_num(strip(&u.st("text")))).collect();
    if nums.len() < 2 {
        return false;
    }
    let bb = ubb(units);
    let nb = union_all(&nums.iter().map(|u| bbox(u)).collect::<Vec<_>>()).unwrap();
    if nb[2] - nb[0] >= 0.2 * (bb[2] - bb[0]) || nb[0] < bb[0] + 0.6 * (bb[2] - bb[0]) {
        return false;
    }
    let paired = nums.iter().filter(|u| units.iter().any(|o| !o.ptr_eq(u) && bbox(o)[2] < nb[0] && v_overlap(&bbox(o), &bbox(u)) > 0.5 * (bbox(u)[3] - bbox(u)[1]))).count();
    paired as f64 >= 0.9 * nums.len() as f64
}
fn r174_wrap_keep(us: Vec<V>, mh: f64) -> Vec<V> {
    let segs: Vec<V> = us.iter().filter(|u| kind(u) == "seg").cloned().collect();
    if segs.is_empty() || segs.len() == us.len() {
        return us;
    }
    let mut szs: Vec<f64> = segs.iter().map(usize_f).collect();
    szs.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let body = szs[szs.len() / 2];
    let mut adj: HashMap<usize, V> = HashMap::new();
    for a in &segs {
        if usize_f(a) < 1.3 * body || lmarker(&a.st("text")).is_some() {
            continue;
        }
        let ab = bbox(a);
        for b in &segs {
            let bb = bbox(b);
            if b.ptr_eq(a) || (usize_f(b) - usize_f(a)).abs() > 0.8 || bb[1] <= ab[1] {
                continue;
            }
            let h = pmax(1.0, pmin(ab[3] - ab[1], bb[3] - bb[1]));
            let gap = bb[1] - ab[3];
            if -0.3 * h <= gap && gap <= 0.8 * h && h_overlap(&ab, &bb) > 0.3 * pmin(ab[2] - ab[0], bb[2] - bb[0]) && lmarker(&b.st("text")).is_none() {
                adj.insert(pid(a), b.clone());
            }
        }
    }
    if adj.is_empty() {
        return us;
    }
    let mut key: HashMap<usize, f64> = HashMap::new();
    for t in &us {
        let tb = bbox(t);
        let th = tb[3] - tb[1];
        if !["box", "figure", "table"].contains(&kind(t).as_str()) || th <= 2.2 * mh {
            continue;
        }
        let ty_ = tb[1];
        for a in &segs {
            let Some(b) = adj.get(&pid(a)) else { continue };
            if !(bbox(a)[1] <= ty_ && ty_ < bbox(b)[1]) {
                continue;
            }
            if h_overlap(&tb, &bbox(a)) > 0.0 || h_overlap(&tb, &bbox(b)) > 0.0 {
                continue;
            }
            key.insert(pid(t), bbox(b)[1] + 0.01);
        }
    }
    if key.is_empty() {
        return us;
    }
    let mut v = us;
    v.sort_by(|a, b| {
        let ka = (*key.get(&pid(a)).unwrap_or(&bbox(a)[1]), bbox(a)[0]);
        let kb = (*key.get(&pid(b)).unwrap_or(&bbox(b)[1]), bbox(b)[0]);
        ka.partial_cmp(&kb).unwrap()
    });
    v
}
fn runs_on(a: &V, b: &V, right: f64) -> bool {
    let (ab, bb) = (bbox(a), bbox(b));
    let h = pmax(1.0, pmin(ab[3] - ab[1], bb[3] - bb[1]));
    let (asz, gap) = (a.f("size"), bb[1] - ab[3]);
    if (asz - b.f("size")).abs() > 0.5 || (wt(a) - wt(b)).abs() >= 150.0 || !(-0.5 * h <= gap && gap <= 1.2 * h) {
        return false;
    }
    let (at, ma, mb) = (a.st("text"), lmarker(&a.st("text")), lmarker(&b.st("text")));
    if mb.is_some() {
        return ma.is_some() && (ab[0] - bb[0]).abs() <= 2.0;
    }
    let ends = pyre::is_search(r"[.。?!:]\s*$", &at) && ab[2] < right - 1.5 * asz;
    let d = bb[0] - ab[0];
    gap <= 0.5 * h && !ends && (d.abs() <= 2.0 || (ma.is_some() && 0.0 < d && d <= 4.0 * asz))
}
fn side_figures(us: Vec<V>, mh: f64) -> Vec<V> {
    let segs: Vec<V> = us.iter().filter(|u| kind(u) == "seg").cloned().collect();
    if segs.len() < 3 || segs.len() == us.len() {
        return us;
    }
    let mut key: HashMap<usize, f64> = HashMap::new();
    for t in &us {
        let tb = bbox(t);
        let k = kind(t);
        if !(k == "figure" || k == "table") || tb[3] - tb[1] <= 2.2 * mh {
            continue;
        }
        for left in [true, false] {
            let col: Vec<&V> = segs.iter().filter(|s| { let b = bbox(s); v_overlap(&b, &tb) > 0.5 * (b[3] - b[1]) && (if left { b[2] <= tb[0] + 1.0 } else { b[0] >= tb[2] - 1.0 }) }).collect();
            if col.len() < 3 {
                continue;
            }
            let mut xs: Vec<f64> = col.iter().map(|s| bbox(s)[0]).collect();
            xs.sort_by(|a, b| a.partial_cmp(b).unwrap());
            let x0 = xs[col.len() / 2];
            if col.iter().filter(|s| (bbox(s)[0] - x0).abs() <= 2.5 * usize_f(s)).count() < 3 {
                continue;
            }
            let mut y = if left { col.iter().map(|s| bbox(s)[1]).fold(f64::NEG_INFINITY, pmax) + 0.01 } else { col.iter().map(|s| bbox(s)[1]).fold(f64::INFINITY, pmin) - 0.02 };
            if left {
                let mut last = col[0].clone();
                for s in &col {
                    if bbox(s)[1] > bbox(&last)[1] {
                        last = (*s).clone();
                    }
                }
                let mut right = col.iter().map(|s| bbox(s)[2]).fold(f64::NEG_INFINITY, pmax);
                let lb = bbox(&last);
                let mut rest: Vec<V> = segs.iter().filter(|s| bbox(s)[1] > lb[1] && h_overlap(&bbox(s), &lb) > 0.0).cloned().collect();
                sort_by_top(&mut rest);
                for s in rest {
                    let sb = bbox(&s);
                    if sb[1] < bbox(&last)[1] + 0.5 * mh {
                        continue;
                    }
                    if !runs_on(&last, &s, right) {
                        break;
                    }
                    right = pmax(right, sb[2]);
                    y = pmax(y, sb[1] + 0.01);
                    last = s;
                }
            }
            key.insert(pid(t), y);
            for s in &segs {
                let b = bbox(s);
                let d = b[1] - tb[3];
                if is_caption_text(&s.st("text")) && b[0] >= tb[0] - 6.0 && b[2] <= tb[2] + 6.0 && -2.0 <= d && d <= 2.5 * (b[3] - b[1]) {
                    if left {
                        for c in &segs {
                            let cb = bbox(c);
                            if cb[2] <= tb[0] + 1.0 && (cb[0] - x0).abs() <= 2.5 * usize_f(c) && v_overlap(&cb, &b) > 0.0 {
                                y = pmax(y, cb[1] + 0.01);
                            }
                        }
                        key.insert(pid(t), y);
                    }
                    key.insert(pid(s), y + 0.005);
                }
            }
            break;
        }
    }
    if key.is_empty() {
        return us;
    }
    let mut us = us;
    us.sort_by(|a, b| {
        let k = |u: &V| (key.get(&pid(u)).copied().unwrap_or(bbox(u)[1]), bbox(u)[0]);
        k(a).partial_cmp(&k(b)).unwrap()
    });
    us
}
fn rows_order(units: &[V], blk: bool) -> Vec<V> {
    if blk && !number_column(units) {
        if let Some(blks) = stack_blocks(units) {
            let cond = blks.iter().any(|b| {
                kind(b) == "blk" && blks.iter().any(|o| !o.ptr_eq(b) && kind(o) == "blk" && v_overlap(&bbox(o), &bbox(b)) > 0.0 && h_overlap(&bbox(o), &bbox(b)) <= 0.0)
            });
            if cond {
                let mut res = vec![];
                for u in rows_order(&blks, false) {
                    if kind(&u) == "blk" {
                        res.extend(u.gl("members"));
                    } else {
                        res.push(u);
                    }
                }
                return res;
            }
        }
    }
    let hs: Vec<f64> = units.iter().map(|u| bbox(u)[3] - bbox(u)[1]).collect();
    let mh = median(&hs.iter().copied().filter(|h| *h > 0.0).collect::<Vec<_>>(), 10.0);
    let mut us: Vec<V> = units.to_vec();
    sort_by_top_x(&mut us);
    if hc163("pdfwrapstack") {
        us = r174_wrap_keep(us, mh);
    }
    struct Row {
        units: Vec<V>,
        tall: bool,
    }
    if hc163("pdfsidefig") {
        us = side_figures(us, mh);
    }
    let mut rows: Vec<Row> = vec![];
    for u in &us {
        let ub = bbox(u);
        let h = ub[3] - ub[1];
        let tall = h > 2.2 * mh;
        if !rows.is_empty() && !tall && !rows.last().unwrap().tall {
            let r = rows.last_mut().unwrap();
            let rf = bbox(r.units.last().unwrap());
            let hh = pmin(h, rf[3] - rf[1]);
            if v_overlap(&rf, &ub) > 0.5 * hh && r.units.iter().all(|x| h_overlap(&bbox(x), &ub) <= 0.0) {
                r.units.push(u.clone());
                continue;
            }
        }
        if !rows.is_empty() && !tall && rows.last().unwrap().tall {
            let r = rows.last().unwrap();
            let f0 = bbox(&r.units[0]);
            if kind(u) == "figure" || (kind(u) == "seg" && r.units.iter().all(|x| kind(x) == "box") && (ub[2] - ub[0]) <= 0.5 * (f0[2] - f0[0])) {
                let tb = ubb(&r.units);
                if ub[1] >= tb[1] - 0.5 && ub[3] <= tb[3] + 0.5 * h && ub[2] <= tb[0] + 0.1 && r.units.iter().all(|x| h_overlap(&bbox(x), &ub) <= 0.0) {
                    rows.last_mut().unwrap().units.push(u.clone());
                    continue;
                }
            }
        }
        if !rows.is_empty() && tall && ["figure", "table", "box"].contains(&kind(u).as_str()) {
            let r = rows.last().unwrap();
            if r.tall {
                let rf = bbox(r.units.last().unwrap());
                let hh = pmin(h, rf[3] - rf[1]);
                if v_overlap(&rf, &ub) > 0.8 * hh && r.units.iter().all(|x| h_overlap(&bbox(x), &ub) <= 0.0) {
                    rows.last_mut().unwrap().units.push(u.clone());
                    continue;
                }
            } else if kind(u) == "figure" && r.units.iter().all(|x| kind(x) == "box" && v_overlap(&bbox(x), &ub) > 0.6 * (bbox(x)[3] - bbox(x)[1]) && h_overlap(&bbox(x), &ub) <= 0.0) {
                rows.last_mut().unwrap().units.push(u.clone());
                continue;
            }
        }
        rows.push(Row { units: vec![u.clone()], tall });
    }
    let mut out = vec![];
    for r in rows {
        let mut v = r.units;
        v.sort_by(|a, b| bbox(a)[0].partial_cmp(&bbox(b)[0]).unwrap());
        out.extend(v);
    }
    out
}
fn tall_box_side(left: &[V], right: &[V], bb: &Bb) -> bool {
    let h = bb[3] - bb[1];
    for (one, oth) in [(left, right), (right, left)] {
        if one.len() == 1 && oth.len() >= 2 && kind(&one[0]) == "box" && (bbox(&one[0])[3] - bbox(&one[0])[1]) >= pmax(0.6 * h, 120.0) {
            return true;
        }
    }
    false
}
fn col_split(units: &[V], bb: &Bb, w: f64, sz: f64) -> Option<(Vec<V>, Vec<V>)> {
    let mut gaps: Vec<(f64, f64)> = vgaps(units, bb[0], bb[2]).into_iter().filter(|g| g.1 - g.0 >= pmax(6.0, 0.7 * sz)).collect();
    gaps.sort_by(|a, b| (-(a.1 - a.0)).partial_cmp(&(-(b.1 - b.0))).unwrap());
    for g in gaps {
        let left: Vec<V> = units.iter().filter(|u| bbox(u)[2] <= g.0 + 0.1).cloned().collect();
        let right: Vec<V> = units.iter().filter(|u| bbox(u)[0] >= g.1 - 0.1).cloned().collect();
        if left.len() < 2 || right.len() < 2 {
            if !(hc163("pdfboxcol") && tall_box_side(&left, &right, bb)) {
                continue;
            }
        }
        let lb = ubb(&left);
        let rb = ubb(&right);
        let lw = lb[2] - lb[0];
        if hc163("pdfcolover") && v_overlap(&lb, &rb) < 0.3 * pmin(lb[3] - lb[1], rb[3] - rb[1]) {
            continue;
        }
        let h = bb[3] - bb[1];
        let short_side = (lb[3] - lb[1]) < 0.25 * h || (rb[3] - rb[1]) < 0.25 * h;
        if short_side && !(std::cmp::min(left.len(), right.len()) >= 3 && g.1 - g.0 >= 1.2 * sz) {
            continue;
        }
        let marked = |side: &[V]| side.iter().filter(|u| kind(u) == "seg" && lmarker(&u.st("text")).is_some()).count() >= 2;
        if lw < 0.35 * w && !(hc163("pdfcollist") && marked(&left) && marked(&right)) {
            let aligned = left.iter().filter(|u| right.iter().any(|r| v_overlap(&bbox(u), &bbox(r)) > 0.5 * (bbox(u)[3] - bbox(u)[1]))).count();
            if aligned as f64 >= 0.7 * left.len() as f64 && left.len() >= 2 && left.iter().all(|u| kind(u) != "table") {
                continue;
            }
        }
        let nums: Vec<&V> = right.iter().filter(|u| kind(u) == "seg" && bare_num(strip(&u.st("text")))).collect();
        if nums.len() >= 2 && nums.len() as f64 >= 0.8 * right.len() as f64 {
            let nb = union_all(&nums.iter().map(|u| bbox(u)).collect::<Vec<_>>()).unwrap();
            let paired = nums.iter().filter(|u| left.iter().any(|l| v_overlap(&bbox(u), &bbox(l)) > 0.5 * (bbox(u)[3] - bbox(u)[1]))).count();
            if nb[2] - nb[0] < 0.2 * w && paired as f64 >= 0.9 * nums.len() as f64 {
                continue;
            }
        }
        return Some((left, right));
    }
    None
}
fn text_column(side: &[V], pw: f64) -> bool {
    let segs: Vec<&V> = side.iter().filter(|u| kind(u) == "seg").collect();
    if segs.len() < 8 {
        return false;
    }
    let sb = ubb(side);
    if sb[2] - sb[0] < 0.25 * pw {
        return false;
    }
    let mut ws: Vec<f64> = segs.iter().map(|u| bbox(u)[2] - bbox(u)[0]).collect();
    ws.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let med = ws[ws.len() / 2] / pw;
    let dense = segs.iter().map(|u| bbox(u)[3] - bbox(u)[1]).sum::<f64>() >= 0.6 * (sb[3] - sb[1]);
    med >= 0.25 || (med >= 0.18 && dense)
}
fn hsplit(units: &[V], sz: f64) -> Option<(Vec<V>, Vec<V>)> {
    if units.len() < 6 {
        return None;
    }
    let mut ys: Vec<f64> = units.iter().map(|u| roundn(bbox(u)[3], 1)).collect();
    ys.sort_by(|a, b| a.partial_cmp(b).unwrap());
    ys.dedup();
    let mut best: Option<(Vec<V>, Vec<V>, usize)> = None;
    for y in ys {
        let top: Vec<V> = units.iter().filter(|u| bbox(u)[3] <= y + 0.1).cloned().collect();
        let bot: Vec<V> = units.iter().filter(|u| bbox(u)[3] > y + 0.1).cloned().collect();
        if top.is_empty() || bot.is_empty() || bot.iter().any(|u| bbox(u)[1] < y - 0.1) {
            continue;
        }
        for part in [&top, &bot] {
            if (part.len() as f64) < 0.6 * units.len() as f64 || best.as_ref().map_or(false, |b| part.len() <= b.2) {
                continue;
            }
            let pb = ubb(part);
            let pw = pb[2] - pb[0];
            let cs = if pw > 0.0 { col_split(part, &pb, pw, sz) } else { None };
            if let Some((l, r)) = cs {
                if text_column(&l, pw) && text_column(&r, pw) {
                    best = Some((top.clone(), bot.clone(), part.len()));
                }
            }
        }
    }
    best.map(|b| (b.0, b.1))
}
fn fallback(units: &[V], sz: f64, depth: usize) -> Vec<V> {
    if hc163("pdfhsplit") {
        if let Some((a, b)) = hsplit(units, sz) {
            let mut o = order_units(&a, depth + 1);
            o.extend(order_units(&b, depth + 1));
            return o;
        }
    }
    rows_order(units, true)
}
pub fn order_units(units: &[V], depth: usize) -> Vec<V> {
    if units.len() <= 1 || depth > 40 {
        return units.to_vec();
    }
    let bb = ubb(units);
    let w = bb[2] - bb[0];
    if w <= 0.0 {
        return rows_order(units, true);
    }
    let szs: Vec<f64> = units.iter().filter(|u| u.tr("size")).map(usize_f).collect();
    let sz = median(&szs, 10.0);
    if let Some((l, r)) = col_split(units, &bb, w, sz) {
        let mut o = order_units(&l, depth + 1);
        o.extend(order_units(&r, depth + 1));
        return o;
    }
    let span: Vec<V> = units.iter().filter(|u| bbox(u)[2] - bbox(u)[0] >= 0.55 * w).cloned().collect();
    if !span.is_empty() && span.len() < units.len() {
        let sid0: HashSet<usize> = span.iter().map(pid).collect();
        for u in units {
            if sid0.contains(&pid(u)) {
                continue;
            }
            let ub = bbox(u);
            if span.iter().any(|s| v_overlap(&ub, &bbox(s)) > 0.3 * pmin(ub[3] - ub[1], bbox(s)[3] - bbox(s)[1])) {
                return fallback(units, sz, depth);
            }
        }
        let mut us = units.to_vec();
        sort_by_top(&mut us);
        let mut spans_sorted = span.clone();
        sort_by_top(&mut spans_sorted);
        let sid: HashSet<usize> = span.iter().map(pid).collect();
        let cuts: Vec<f64> = spans_sorted.iter().map(|u| bbox(u)[1]).collect();
        let mut buckets: BTreeMap<usize, Vec<V>> = BTreeMap::new();
        for u in &us {
            if sid.contains(&pid(u)) {
                continue;
            }
            let ub = bbox(u);
            let cy = (ub[1] + ub[3]) / 2.0;
            let k = cuts.iter().filter(|&&c| c <= cy).count();
            buckets.entry(k).or_default().push(u.clone());
        }
        let mut out = vec![];
        for k in 0..=spans_sorted.len() {
            if let Some(grp) = buckets.get(&k) {
                if !grp.is_empty() {
                    if grp.len() == units.len() {
                        return fallback(units, sz, depth);
                    }
                    out.extend(order_units(grp, depth + 1));
                }
            }
            if k < spans_sorted.len() {
                out.push(spans_sorted[k].clone());
            }
        }
        return out;
    }
    fallback(units, sz, depth)
}

const SEQ: &str = "가나다라마바사아자차카타파하";
fn seq_item(mk: Option<&str>, hist: &[V], x0: f64) -> bool {
    let Some(mk) = mk else { return false };
    if clen(mk) != 2 {
        return false;
    }
    let m0 = mk.chars().next().unwrap();
    let m1 = mk.chars().nth(1).unwrap();
    let low0 = lower(&m0.to_string());
    let order: &str = if SEQ.contains(m0) { SEQ } else if "abcdefghijklmnopqrstuvwxyz".contains(low0.as_str()) { "abcdefghijklmnopqrstuvwxyz" } else { "" };
    if order.is_empty() {
        return false;
    }
    let ord: Vec<char> = order.chars().collect();
    let find = |c: &str| -> i64 { ord.iter().position(|x| c.chars().next() == Some(*x) && clen(c) == 1).map_or(-1, |p| p as i64) };
    let k = find(&if ord[0] == 'a' { low0.clone() } else { m0.to_string() });
    if k <= 0 {
        return false;
    }
    for t in hist.iter().rev() {
        let m2 = lmarker(&t.st("text"));
        if let Some(m2) = m2 {
            if clen(&m2) == 2 {
                let a = m2.chars().next().unwrap();
                let b = m2.chars().nth(1).unwrap();
                if (b == '.' || b == ')') && !isdecimal_c(a) {
                    let c = if ord[0] == 'a' { lower(&a.to_string()) } else { a.to_string() };
                    return b == m1 && find(&c) == k - 1 && (t.bx("bbox")[0] - x0).abs() < 0.5 * t.f("size");
                }
            }
        }
    }
    false
}
const KV_LINE_RE: &str = r"^\s*[^\W\d_][^\s:：\d.]{0,14}(?: [^\s:：\d.]{1,14}){0,2} ?[:：] +\S";
fn wt(s: &V) -> f64 {
    s.fo("weight", 400.0)
}
fn low_word(b: &str) -> bool {
    let c: Vec<char> = b.chars().collect();
    let low = |c: char| c.is_ascii_lowercase() || ('\u{df}'..='\u{f6}').contains(&c) || ('\u{f8}'..='\u{ff}').contains(&c);
    let mut i = 0;
    while i < c.len() && low(c[i]) {
        i += 1;
    }
    if i == 0 {
        return false;
    }
    while i + 1 < c.len() && matches!(c[i], '\'' | '\u{2019}' | '-') && c[i + 1].is_ascii_lowercase() {
        i += 1;
        while i < c.len() && c[i].is_ascii_lowercase() {
            i += 1;
        }
    }
    i == c.len() || " ,.;:)!?".contains(c[i])
}
fn reads_on(prev: &V, s: &V, right: f64, bfirst: Option<&V>) -> bool {
    let (pt, tx) = (prev.st("text"), s.st("text"));
    let (a, b) = (rstrip(&pt), lstrip(&tx));
    let (Some(la), Some(fb)) = (a.chars().last(), b.chars().next()) else { return false };
    if !(isalpha(la) || ",&)".contains(la) || ("-\u{ad}".contains(la) && a.chars().rev().nth(1).map_or(false, isalpha))) {
        return false;
    }
    let (pb, sb) = (prev.bx("bbox"), s.bx("bbox"));
    let (psz, ssz) = (prev.f("size"), s.f("size"));
    let size = pmax(psz, ssz);
    let (dsz, dw) = ((psz - ssz).abs(), (wt(prev) - wt(s)).abs());
    if (sb[0] - pb[0]).abs() > 4.0 * size {
        return false;
    }
    let wide = pb[2] - pb[0];
    let quote = (fb == '\u{2018}' || fb == '\u{201c}') && b.chars().nth(1).map_or(false, isalpha) && islower_c(la);
    if quote || low_word(b) {
        if pyre::findall(r"[^\W\d_]{2,}", a).len() < 4 || dsz > 0.8 || wide < 0.55 * (right - pb[0]) {
            return false;
        }
        let cw = (sb[2] - sb[0]) / std::cmp::max(1, clen(&tx)) as f64;
        return (dsz <= 0.5 && dw < 150.0 && !quote) || pb[2] + clen(split_ws(b)[0]) as f64 * cw + 0.3 * size >= right;
    }
    let ko = |c: char| ('\u{ac00}'..='\u{d7a3}').contains(&c);
    if ko(fb) && la != ')' && (ko(la) || la == ',') && pb[2] >= right - 0.6 * size && wide >= 15.0 * size {
        let item = bfirst.map_or(false, |f| lmarker(&f.st("text")).is_some());
        let first = bfirst.map_or(false, |f| f.ptr_eq(prev));
        return dsz <= 0.8 || (dsz <= 2.5 && item && (if first { sb[0] > pb[0] + 0.5 * size } else { (sb[0] - pb[0]).abs() <= 0.3 * size }));
    }
    false
}
fn left_of_item(s: &V, bfirst: Option<&V>, hist: &[V], size: f64) -> bool {
    let Some(f) = bfirst else { return false };
    let x = f.bx("bbox")[0];
    if lmarker(&f.st("text")).is_none() || s.bx("bbox")[0] >= x - 0.5 * size {
        return false;
    }
    let mut seen = false;
    for w in hist.windows(2) {
        let (ab, bb) = (w[0].bx("bbox"), w[1].bx("bbox"));
        let d = bb[1] - ab[1];
        if lmarker(&w[0].st("text")).is_some() && (ab[0] - x).abs() <= 1.5 && lmarker(&w[1].st("text")).is_none() && 0.0 < d && d <= 2.2 * size {
            if bb[0] < x - 0.5 * size && low_word(lstrip(&w[1].st("text"))) {
                return false;
            }
            seen = seen || (x + 0.5 * size < bb[0] && bb[0] <= x + 4.0 * size);
        }
    }
    seen
}
const ROMAN_SEQ: [&str; 10] = ["(i)", "(ii)", "(iii)", "(iv)", "(v)", "(vi)", "(vii)", "(viii)", "(ix)", "(x)"];
fn over_column(prev: &V, s: &V, right: f64, hist: &[V], bfirst: Option<&V>) -> bool {
    let (pb, sb) = (bbox(prev), bbox(s));
    let (psz, ssz) = (prev.f("size"), s.f("size"));
    let size = pmax(psz, ssz);
    let (pt, tt) = (prev.st("text"), s.st("text"));
    let (a, b) = (rstrip(&pt), lstrip(&tt));
    if a.is_empty() || b.is_empty() || sb[0] < pb[2] - 1.0 || sb[1] > pb[1] - 1.5 * size || (psz - ssz).abs() > 0.3 || (wt(prev) - wt(s)).abs() >= 150.0
        || prev.tr("rotated") || s.tr("rotated") || prev.has("note") || s.has("note") {
        return false;
    }
    let (al, b0) = (a.chars().last().unwrap(), b.chars().next().unwrap());
    if pyre::is_search("[.。!?！？:：;…][)\\]\"”’»」』\\]]*$", a) || a.chars().filter(|c| *c != ' ').count() < (if (al as u32) < 0x1100 { 25 } else { 12 }) || pb[2] < right - pmax(1.5 * size, 0.12 * (right - pb[0])) {
        return false;
    }
    if lmarker(b).is_some() || matches!(numbering_kind(b), Some("part" | "chapter" | "section" | "subsec" | "article")) || is_caption_text(a) || is_caption_text(b) || bfirst.map_or(false, |f| is_caption_text(&f.st("text"))) {
        return false;
    }
    let alone = bfirst.map_or(true, |f| f.ptr_eq(prev));
    if alone {
        let w: Vec<&str> = split_ws(a).into_iter().filter(|x| x.chars().next().map_or(false, isalpha) && clen(x) >= 4).collect();
        if lmarker(a).is_some() || numbering_kind(a).is_some() || !w.is_empty() && w.iter().filter(|x| isupper_c(x.chars().next().unwrap())).count() as f64 >= 0.7 * w.len() as f64 {
            return false;
        }
    }
    if islower_c(b0) || ",-\u{2010}\u{ff0c}\u{3001}".contains(al) {
        return true;
    }
    hist.len() >= 2 && !alone && (isalnum(b0) || b0 as u32 >= 0x1100)
}
fn new_block(prev: &V, s: &V, right: f64, gap_med: Option<f64>, hist: &[V], bfirst: Option<&V>) -> bool {
    let (pb, sb) = (prev.bx("bbox"), s.bx("bbox"));
    let h = pmax(1.0, pmin(pb[3] - pb[1], sb[3] - sb[1]));
    let (psz, ssz) = (prev.f("size"), s.f("size"));
    let size = pmax(psz, ssz);
    if v_overlap(&pb, &sb) > 0.5 * h {
        return sb[0] < pb[0] || sb[0] - pb[2] > 3.0 * size;
    }
    if prev.tr("_row") || s.tr("_row") {
        return true;
    }
    if sb[1] < pb[1] {
        return !(hc163("pdfcoljoin") && over_column(prev, s, right, hist, bfirst));
    }
    let gap = sb[1] - pb[3];
    if gap <= 0.9 * size && (psz - ssz).abs() <= 0.5 && hc163("pdftitlenum") {
        let (pt, tt) = (prev.st("text"), s.st("text"));
        let n = strip(&tt);
        if clen(n) == 4 && s_isdigit(n) && (wt(prev) - wt(s)).abs() < 150.0 && pb[2] - pb[0] >= pmax(6.0 * size, 0.8 * (right - pb[0])) && ((sb[0] - pb[0]).abs() <= 3.0 || (sb[0] + sb[2] - pb[0] - pb[2]).abs() <= 6.0)
            && !rstrip(&pt).chars().last().map_or(true, |c| ".!?:;".contains(c)) && pt.chars().any(isalpha) {
            return false;
        }
    }
    match gap_med {
        Some(gm) => {
            if gap > gm + pmax(1.5, 0.2 * h) || gap > 2.5 * h {
                return true;
            }
        }
        None => {
            if gap > pmax(0.9 * h, 0.7 * size) {
                return true;
            }
        }
    }
    if h_overlap(&pb, &sb) <= 0.0 {
        return true;
    }
    let (ptxt, stxt) = (prev.st("text"), s.st("text"));
    let mut mk = lmarker(&stxt);
    if mk.is_some() && lstrip(&stxt).chars().next().map_or(false, |c| DOTS.contains(c)) {
        let w0 = split_ws(&stxt).first().map_or(0, |t| clen(t)) as f64;
        if pb[2] + pmin(4.5, 0.6 * w0) * size >= right && dot_wrap(&bfirst.unwrap_or(prev).st("text"), &ptxt, &stxt, hc("pdfdotwrap")) {
            mk = None;
        }
    }
    if let Some(c) = mk.as_ref().and_then(|m| m.chars().next()) {
        if ('\u{2461}'..='\u{2473}').contains(&c) && pb[2] + pmin(4.5, 0.9 * split_ws(&stxt).first().map_or(0, |t| clen(t)) as f64) * size >= right && hc("pdfinlinenum") {
            let before = char::from_u32(c as u32 - 1).unwrap();
            if strip(&ptxt).chars().skip(1).any(|x| x == before) {
                mk = None;
            }
        }
    }
    if let Some(q) = mk.as_ref().and_then(|m| ROMAN_SEQ[1..].iter().position(|x| x == m)) {
        if pb[2] + pmin(4.5, 0.6 * split_ws(&stxt).first().map_or(0, |t| clen(t)) as f64) * size >= right && hc("pdfromanpar") {
            let want = ROMAN_SEQ[q];
            for o in hist.iter().rev() {
                let t = o.st("text");
                if t.contains(want) {
                    if !lstrip(&t).starts_with(want) {
                        mk = None;
                    }
                    break;
                }
                if bfirst.map_or(false, |f| f.ptr_eq(o)) {
                    break;
                }
            }
        }
    }
    if let Some(mk) = &mk {
        let mc: Vec<char> = mk.chars().collect();
        let letter = mc.len() == 2 && (mc[1] == '.' || mc[1] == ')') && !isdecimal_c(mc[0]);
        let pt = rstrip(&ptxt);
        let outdent = hc163("pdfroman") && sb[0] < pb[0] - 0.5 * size;
        let subitem = letter && hc163("pdfletterinit") && "가a".contains(mc[0]) && sb[0] > pb[0] + 0.5 * size;
        if outdent || subitem || !(letter && pb[2] >= right - 1.5 * size && !pt.is_empty() && isalpha(pt.chars().last().unwrap()) && !seq_item(Some(mk), hist, sb[0])) {
            return true;
        }
    }
    if hc163("pdfkvline") && pyre::is_match(KV_LINE_RE, &stxt) && pyre::is_match(KV_LINE_RE, &bfirst.unwrap_or(prev).st("text")) {
        let t0 = split_ws(&stxt)[0];
        let room = pb[2] + clen(t0) as f64 * (sb[2] - sb[0]) / std::cmp::max(1, clen(&stxt)) as f64 + 0.3 * size < right;
        if room || (pyre::is_match(KV_LINE_RE, &ptxt) && !t0.chars().next().map_or(false, islower_c)) || (pyre::is_search(r"[.。?!:]\s*$", &ptxt) && sb[0] > pb[0] + 0.5 * size) {
            return true;
        }
    }
    if pyre::is_match(r"^\s*\[[^\]\s]{1,10}\]", &stxt) && pb[2] < right - 1.5 * size {
        return true;
    }
    if pyre::is_match(r"^\s*[\[<【〈《].{1,80}[\]>】〉》]\s*$", &ptxt) {
        return true;
    }
    let sk = |t: &str| matches!(numbering_kind(t), Some("part") | Some("chapter") | Some("section") | Some("subsec") | Some("article"));
    if sk(&stxt) {
        return true;
    }
    if hc163("pdfreadon") {
        if reads_on(prev, s, right, bfirst) {
            return false;
        }
        if left_of_item(s, bfirst, hist, size) {
            return true;
        }
    }
    let dsz = (psz - ssz).abs();
    if dsz > 0.8 {
        let jitter = dsz <= 0.12 * size && (wt(prev) - wt(s)).abs() < 150.0 && pmax(prev.fo("size_mix", 0.0), s.fo("size_mix", 0.0)) >= 0.1 && !sk(&ptxt);
        if !jitter {
            return true;
        }
    }
    let (pw, sw) = (wt(prev), wt(s));
    if (pw - sw).abs() >= 150.0 && (pw > sw || clen(&ptxt) < 40) {
        let bf_is_prev = bfirst.map_or(false, |b| b.ptr_eq(prev));
        if !(hc163("pdflistwrap") && bf_is_prev && lmarker(&ptxt).is_some() && sb[0] - pb[0] > 0.5 * size && sb[0] - pb[0] < 4.0 * size && (psz - ssz).abs() <= 0.8 && pb[2] >= right - 1.5 * size && lmarker(&stxt).is_none()) {
            return true;
        }
    }
    if pb[2] < right - 1.5 * size && !(ptxt.ends_with('-') || ptxt.ends_with(',')) {
        let toks = split_ws(&stxt);
        let cw = (sb[2] - sb[0]) / (std::cmp::max(1, clen(&stxt)) as f64);
        let need = (if toks.is_empty() { 1 } else { clen(toks[0]) }) as f64 * cw + 0.3 * size;
        let mut hang = match bfirst {
            Some(bf) if !bf.ptr_eq(prev) => {
                let bb = bf.bx("bbox");
                lmarker(&bf.st("text")).is_some() && 0.5 * size < pb[0] - bb[0] && pb[0] - bb[0] < 4.0 * size && (sb[0] - pb[0]).abs() < 0.15 * size && !pyre::is_match(r"^\s*([<\[【〈《「『]|\S{1,3}\))", &stxt)
            }
            _ => false,
        };
        if !hang
            && bfirst.map_or(false, |b| b.ptr_eq(prev))
            && hc163("pdfhangwrap")
            && lmarker(&ptxt).is_some()
            && lmarker(&stxt).is_none()
            && 0.6 * size < sb[0] - pb[0]
            && sb[0] - pb[0] < 3.5 * size
            && pb[2] - pb[0] >= 15.0 * size
            && right - pb[2] - need <= 0.15 * size
            && (pw - sw).abs() < 150.0
            && !pyre::is_search(r"[.。?!:]\s*$", &ptxt)
        {
            hang = true;
        }
        let pr = rstrip(&ptxt);
        if hang && (pr.ends_with('.') || pr.ends_with('。') || pr.ends_with('?') || pr.ends_with('!')) && right - pb[2] > 0.3 * (right - pb[0]) {
            hang = false;
        }
        if pb[2] + need < right && !hang {
            return true;
        }
        if sb[1] - pb[1] > 2.0 * size && pb[2] < right - 0.1 * (right - pb[0]) {
            return true;
        }
    }
    if is_caption_text(&stxt) {
        return true;
    }
    false
}
pub fn group_text(segs: &[V]) -> Vec<Vec<V>> {
    let mut blocks: Vec<Vec<V>> = vec![];
    if segs.is_empty() {
        return blocks;
    }
    let n = segs.len();
    let mut gaps: Vec<f64> = vec![];
    for w in segs.windows(2) {
        let (a, b) = (w[0].bx("bbox"), w[1].bx("bbox"));
        let g = b[1] - a[3];
        if -0.5 <= g && g < 2.0 * pmax(1.0, a[3] - a[1]) && h_overlap(&a, &b) > 0.0 {
            gaps.push(pmax(0.0, g));
        }
    }
    let mut gap_med: Option<f64> = None;
    if gaps.len() >= 3 {
        let mut gs = gaps.clone();
        gs.sort_by(|a, b| a.partial_cmp(b).unwrap());
        gap_med = Some(gs[gs.len() / 3]);
    }
    let sb: Vec<Bb> = segs.iter().map(|s| s.bx("bbox")).collect();
    let ssz: Vec<f64> = segs.iter().map(|s| s.f("size")).collect();
    let mut local_right = vec![];
    for i in 0..n {
        let mut r = sb[i][2];
        for j in (if i >= 4 { i - 4 } else { 0 })..std::cmp::min(n, i + 5) {
            if h_overlap(&sb[j], &sb[i]) > 0.0 && (sb[j][0] - sb[i][0]).abs() < 4.0 * ssz[i] && (ssz[j] - ssz[i]).abs() <= 0.8 {
                r = pmax(r, sb[j][2]);
            }
        }
        if let Some(lim) = segs[i].get("_rl") {
            let lim = num(&lim);
            if r > lim + 1.0 {
                let mut r2 = f64::NEG_INFINITY;
                for j in (if i >= 4 { i - 4 } else { 0 })..std::cmp::min(n, i + 5) {
                    if h_overlap(&sb[j], &sb[i]) > 0.0 && (sb[j][0] - sb[i][0]).abs() < 4.0 * ssz[i] && (ssz[j] - ssz[i]).abs() <= 0.8 && sb[j][2] <= lim + 1.0 {
                        r2 = pmax(r2, sb[j][2]);
                    }
                }
                if r2 - sb[i][0] >= 12.0 * ssz[i] {
                    r = r2;
                }
            }
        }
        local_right.push(r);
    }
    let mut wrap_gap: Vec<Option<f64>> = vec![None; n];
    for i in 1..n {
        let ha = pmax(1.0, sb[i - 1][3] - sb[i - 1][1]);
        let g = sb[i][1] - sb[i - 1][3];
        if -0.5 <= g && g < 1.5 * ha && (ssz[i - 1] - ssz[i]).abs() <= 0.5 && h_overlap(&sb[i - 1], &sb[i]) > 0.0 && sb[i - 1][2] >= local_right[i - 1] - 1.5 * ssz[i - 1] && clen(&segs[i - 1].st("text")) >= 20 {
            wrap_gap[i] = Some(pmax(0.0, g));
        }
    }
    let local_gap = |i: usize| -> Option<f64> {
        let mut gs: Vec<f64> = (std::cmp::max(1, if i >= 8 { i - 8 } else { 0 })..std::cmp::min(n, i + 9)).filter_map(|j| if wrap_gap[j].is_some() && (ssz[j] - ssz[i]).abs() <= 0.5 { wrap_gap[j] } else { None }).collect();
        gs.sort_by(|a, b| a.partial_cmp(b).unwrap());
        if gs.len() >= 2 { Some(gs[gs.len() / 2]) } else { None }
    };
    for (i, s) in segs.iter().enumerate() {
        if !blocks.is_empty() {
            let prev = &segs[i - 1];
            let bfirst = blocks.last().unwrap()[0].clone();
            let hist = &segs[if i >= 12 { i - 12 } else { 0 }..i];
            let mut gm = gap_med;
            let lg = local_gap(i);
            if let Some(l) = lg {
                if gm.is_none() || l > gm.unwrap() {
                    gm = Some(l);
                }
            }
            if !new_block(prev, s, local_right[i - 1], gm, hist, Some(&bfirst)) {
                blocks.last_mut().unwrap().push(s.clone());
                continue;
            }
        }
        blocks.push(vec![s.clone()]);
    }
    blocks
}

fn dec_lone(t: &str) -> bool {
    pyre::is_match(r"^\d{1,2}\.\d{1,2}(?:\.\d{1,2})?\.?$", t)
}
fn attach_lone_markers(segs: &[V], tables: &[V], gut: Option<(f64, f64, f64)>) -> Vec<V> {
    let mut lone: Vec<V> = vec![];
    for s in segs {
        let t = strip(&s.st("text")).to_string();
        if t.is_empty() || (clen(&t) > 4 && !(ROMAN_SEQ.contains(&t.as_str()) && hc163("pdfgutter"))) {
            continue;
        }
        let mk = lmarker(&format!("{} x", t));
        if mk.is_none() || pyre::sub(r"\s+", "", mk.as_ref().unwrap()) != pyre::sub(r"\s+", "", &t) {
            if dec_lone(&t) && hc163("pdfdecattach") && !tables.iter().any(|tb| contains(&tb.bx("bbox"), &s.bx("bbox"), 1.0) || frac_inside(&s.bx("bbox"), &tb.bx("bbox")) > 0.5) {
                lone.push(s.clone());
            }
            continue;
        }
        lone.push(s.clone());
    }
    if lone.is_empty() {
        return segs.to_vec();
    }
    let mut drop: HashSet<usize> = HashSet::new();
    for m in &lone {
        let mb = m.bx("bbox");
        let mh = pmax(1.0, mb[3] - mb[1]);
        let mut best: Option<V> = None;
        let mut bd: Option<f64> = None;
        let gx = gut.filter(|g| { let y = (mb[1] + mb[3]) / 2.0; g.1 - mh <= y && y <= g.2 + mh }).map(|g| g.0);
        if let Some(gx) = gx {
            if strip(&m.st("text")).starts_with('(')
                && segs.iter().any(|o| {
                    let ob = o.bx("bbox");
                    !o.ptr_eq(m) && ob[2] <= mb[0] + 1.0 && (ob[0] >= gx - 1.0) == (mb[0] >= gx - 1.0) && v_overlap(&mb, &ob) >= 0.4 * pmin(mh, pmax(1.0, ob[3] - ob[1]))
                })
            {
                continue;
            }
        }
        for o in segs {
            if o.ptr_eq(m) || drop.contains(&pid(o)) || lone.iter().any(|l| veq(o, l)) {
                continue;
            }
            let ob = o.bx("bbox");
            let oh = pmax(1.0, ob[3] - ob[1]);
            if v_overlap(&mb, &ob) < 0.4 * pmin(mh, oh) {
                continue;
            }
            let d = ob[0] - mb[2];
            if d < -0.5 || d > 4.0 * pmax(m.f("size"), o.f("size")) {
                continue;
            }
            if gx.map_or(false, |gx| mb[2] <= gx + 1.0 && ob[0] >= gx - 1.0) {
                continue;
            }
            if lmarker(&o.st("text")).is_some() {
                continue;
            }
            let mt = strip(&m.st("text")).to_string();
            if !mt.is_empty() && dec_lone(&mt) && !pyre::is_match(r"^[A-Za-z]", lstrip(&o.st("text"))) {
                continue;
            }
            if bd.is_none() || d < bd.unwrap() {
                best = Some(o.clone());
                bd = Some(d);
            }
        }
        let Some(best) = best else { continue };
        let mt = strip(&m.st("text")).to_string();
        best.setk("text", st(&format!("{} {}", mt, best.st("text"))));
        let bb = best.bx("bbox");
        let x0 = if dec_lone(&mt) { bb[0] } else { pmin(mb[0], bb[0]) };
        best.setk("bbox", tuple(vec![fl(x0), fl(pmin(mb[1], bb[1])), fl(pmax(mb[2], bb[2])), fl(pmax(mb[3], bb[3]))]));
        let nc = match best.get("nchar") { Some(V::Int(i)) => i, _ => 0 } + match m.get("nchar") { Some(V::Int(i)) => i, _ => 1 };
        best.setk("nchar", it(nc));
        drop.insert(pid(m));
    }
    segs.iter().filter(|s| !drop.contains(&pid(s))).cloned().collect()
}

fn attach_captions(node: &V, containers: &[V]) {
    let items = node.gl("items");
    let figs: Vec<V> = items.iter().filter(|u| kind(u) == "figure").cloned().collect();
    if figs.is_empty() {
        return;
    }
    let segs: Vec<V> = items.iter().filter(|u| kind(u) == "seg").cloned().collect();
    let mut taken: HashSet<usize> = HashSet::new();
    let all_figs: Vec<V> = containers.iter().filter(|c| kind(c) == "figure").cloned().collect();
    let row_group = |f: &V| -> Bb {
        let fb0 = bbox(f);
        let mut grp = vec![f.clone()];
        for o in &all_figs {
            if o.ptr_eq(f) {
                continue;
            }
            let ob = bbox(o);
            let vo = pmin(fb0[3], ob[3]) - pmax(fb0[1], ob[1]);
            let gap = pmax(ob[0] - fb0[2], fb0[0] - ob[2]);
            if vo > 0.5 * pmin(fb0[3] - fb0[1], ob[3] - ob[1]) && gap <= 0.15 * pmax(fb0[2] - fb0[0], ob[2] - ob[0]) {
                grp.push(o.clone());
            }
        }
        if grp.len() == 1 {
            return fb0;
        }
        let mut anchor = &grp[0];
        let key = |g: &V| (round0(bbox(g)[3]) as f64, -bbox(g)[0]);
        for g in &grp[1..] {
            if key(g) > key(anchor) {
                anchor = g;
            }
        }
        if anchor.ptr_eq(f) { union_all(&grp.iter().map(bbox).collect::<Vec<_>>()).unwrap() } else { fb0 }
    };
    for f in &figs {
        let fb = bbox(f);
        let gb = row_group(f);
        let mut caps: Vec<V> = vec![];
        let mut edge = fb[3];
        let mut ss = segs.clone();
        sort_by_top(&mut ss);
        for s in &ss {
            if taken.contains(&pid(s)) {
                continue;
            }
            let sb = bbox(s);
            let h = sb[3] - sb[1];
            let tol = pmax(6.0, 0.05 * (fb[2] - fb[0]));
            let inside_x = sb[0] >= gb[0] - tol && sb[2] <= gb[2] + tol;
            let t = s.st("text");
            let numbered = numbering_kind(&t).is_some() && !is_caption_text(&t);
            let start_ok = fb[3] - 1.0 <= sb[1] || !caps.is_empty() || (is_caption_text(&t) && sb[1] >= fb[3] - 2.5 * h);
            if inside_x && start_ok && sb[1] <= edge + 1.2 * h && caps.len() < 12 && !numbered {
                caps.push(s.clone());
                edge = sb[3];
            }
        }
        let above: Vec<V> = segs
            .iter()
            .filter(|s| {
                let sb = bbox(s);
                !taken.contains(&pid(s)) && sb[3] <= fb[1] + 1.0 && fb[1] - sb[3] <= 1.2 * (sb[3] - sb[1]) && sb[0] >= gb[0] - 6.0 && sb[2] <= gb[2] + 6.0 && is_caption_text(&s.st("text"))
            })
            .cloned()
            .collect();
        let capish = |c: &V| is_caption_text(&c.st("text")) || caption_mark_match(&c.st("text"));
        if caps.len() >= 2 && !capish(&caps[0]) {
            caps.clear();
        }
        if caps.len() == 1 && !capish(&caps[0]) {
            let cb = bbox(&caps[0]);
            let ch = cb[3] - cb[1];
            let fw = gb[2] - gb[0];
            let cc = (cb[0] + cb[2]) / 2.0 - (gb[0] + gb[2]) / 2.0;
            let flush = pmin((cb[0] - gb[0]).abs(), (cb[2] - gb[2]).abs()) <= pmax(6.0, 0.03 * fw);
            let alt: Vec<V> = f.g("fig").get("alt").map_or(vec![], |a| if a.truthy() { a.seq() } else { vec![] });
            if !((cc.abs() <= 0.12 * fw || flush) && fw >= 1.5 * (cb[2] - cb[0])) {
                caps.clear();
            } else if segs.iter().any(|o| !o.ptr_eq(&caps[0]) && !taken.contains(&pid(o)) && bbox(o)[1] >= cb[3] - 1.0 && bbox(o)[1] - cb[3] <= 1.0 * ch && h_overlap(&bbox(o), &[gb[0] - 6.0, 0.0, gb[2] + 6.0, 0.0]) > 0.0) {
                caps.clear();
            } else if alt.iter().any(|o| {
                let ob = o.bx("bbox");
                ob[3] <= cb[1] + 1.0 && cb[1] - ob[3] <= 1.0 * ch && ob[1] >= fb[1] && h_overlap(&ob, &cb) > 0.0
            }) {
                caps.clear();
            }
        }
        let mut nc: Vec<V> = above.iter().take(1).cloned().collect();
        nc.extend(caps);
        let caps = nc;
        let capids: HashSet<usize> = caps.iter().map(pid).collect();
        if !caps.is_empty()
            && caps.iter().all(|s| {
                segs.iter().filter(|o| !taken.contains(&pid(o)) && !capids.contains(&pid(o)) && v_overlap(&bbox(o), &bbox(s)) > 0.0 && h_overlap(&bbox(o), &[gb[0] - 6.0, 0.0, gb[2] + 6.0, 0.0]) > 0.0).count() == 0
            })
        {
            for s in &caps {
                taken.insert(pid(s));
            }
            let mut bbs = vec![fb];
            bbs.extend(caps.iter().map(bbox));
            f.setk("caps", lst(caps.clone()));
            f.setk("bbox", bbt(union_all(&bbs).unwrap()));
        }
    }
    let ni: Vec<V> = items.into_iter().filter(|u| !taken.contains(&pid(u))).collect();
    node.setk("items", lst(ni));
}
fn block_box(blk: &[V]) -> Bb {
    let k = if blk.len() > 1 && hc163("pdfcoljoin") {
        (1..blk.len()).find(|&k| { let (p, q) = (bbox(&blk[k - 1]), bbox(&blk[k])); q[1] < p[1] - 1.5 * blk[k].f("size") && q[0] >= p[2] - 1.0 }).unwrap_or(blk.len())
    } else {
        blk.len()
    };
    ubb(&blk[..k])
}
fn table_lines(units: &[V], cross: &[V]) -> Vec<V> {
    let wide: Vec<Bb> = cross.iter().filter(|u| { let k = kind(u); k == "table" || k == "figure" }).map(bbox).collect();
    if wide.is_empty() {
        return vec![];
    }
    let cid: HashSet<usize> = cross.iter().map(pid).collect();
    let is_cap = |t: &str| is_caption_text(t) || super::xq::cap_match(t);
    units
        .iter()
        .filter(|u| {
            if kind(u) != "seg" || cid.contains(&pid(u)) {
                return false;
            }
            let (b, sz, t) = (bbox(u), u.f("size"), u.st("text"));
            wide.iter().any(|q| {
                let (up, dn) = (q[1] - b[3], b[1] - q[3]);
                0.0 <= up && up <= 2.0 * sz && is_cap(&t)
                    || 0.0 <= dn && dn <= 2.0 * sz && (is_cap(&t) || pyre::is_match_i("^\\s*(?:source|note|notes|\u{c790}\u{b8cc}|\u{cd9c}\u{cc98}|\u{c8fc}|\u{6ce8}|\u{8cc7}\u{6599}|\u{51fa}\u{5178}|\u{6765}\u{6e90}|\u{8d44}\u{6599})\\s*[:\u{ff1a}.)]", &t))
            })
        })
        .cloned()
        .collect()
}
fn cols_order(units: &[V], cols: &[(f64, f64)]) -> Vec<V> {
    let gl: Vec<(f64, f64)> = cols.windows(2).map(|p| (p[0].1, p[1].0)).collect();
    let mut cross: Vec<V> = units.iter().filter(|u| { let b = bbox(u); gl.iter().any(|(a, c)| b[0] < a - 3.0 && b[2] > c + 3.0) }).cloned().collect();
    let more = table_lines(units, &cross);
    cross.extend(more);
    sort_by_top(&mut cross);
    let cid: HashSet<usize> = cross.iter().map(pid).collect();
    let mid = |u: &V| (bbox(u)[1] + bbox(u)[3]) / 2.0;
    let cuts: Vec<f64> = cross.iter().map(mid).collect();
    let mut bands: Vec<Vec<V>> = vec![vec![]; cross.len() + 1];
    for u in units.iter().filter(|u| !cid.contains(&pid(u))) {
        let y = mid(u);
        bands[cuts.iter().filter(|c| **c <= y).count()].push(u.clone());
    }
    let mut out = vec![];
    for (i, bd) in bands.iter().enumerate() {
        if i > 0 {
            out.push(cross[i - 1].clone());
        }
        let mut side: Vec<Vec<V>> = vec![vec![]; cols.len()];
        for u in bd {
            let b = bbox(u);
            side[gl.iter().filter(|(a, c)| (b[0] + b[2]) / 2.0 > (a + c) / 2.0).count()].push(u.clone());
        }
        for v in side.iter().filter(|v| !v.is_empty()) {
            for u in order_units(&line_units(v), 0) {
                match u.get("_m") {
                    Some(m) => out.extend(m.seq()),
                    None => out.push(u),
                }
            }
        }
    }
    out
}
enum Way {
    Free,
    Gutter(f64, f64, Option<(f64, f64)>),
    Cols(Vec<(f64, f64)>),
}
fn build_node(node: &V, containers: &[V], gut: &Way, root: Option<f64>) -> Vec<V> {
    attach_captions(node, containers);
    let mut items = node.gl("items");
    let mut stamp: Vec<V> = vec![];
    if let (Some(h), true) = (root, hc163("pdfstamp")) {
        let up: Vec<Bb> = items.iter().filter(|u| (kind(u) == "seg" || kind(u) == "table") && !u.tr("rotated")).map(bbox).collect();
        if !up.is_empty() {
            let (x0, x1) = (up.iter().map(|b| b[0]).fold(f64::INFINITY, f64::min) - 2.0, up.iter().map(|b| b[2]).fold(f64::NEG_INFINITY, f64::max) + 2.0);
            let (a, b): (Vec<V>, Vec<V>) = items.into_iter().partition(|u| kind(u) == "seg" && u.tr("rotated") && bbox(u)[3] - bbox(u)[1] >= 0.2 * h && (bbox(u)[2] <= x0 || bbox(u)[0] >= x1));
            (stamp, items) = (a, b);
        }
    }
    let mut ordered = match gut {
        Way::Gutter(gx, r0, tb) => gutter_order(&items, *gx, *r0, *tb),
        Way::Cols(c) => cols_order(&items, c),
        Way::Free => order_units(&items, 0),
    };
    let last: HashSet<usize> = stamp.iter().map(pid).collect();
    ordered.extend(order_units(&stamp, 0));
    let mut out: Vec<V> = vec![];
    let mut run: Vec<V> = vec![];
    fn flush(run: &mut Vec<V>, out: &mut Vec<V>) {
        for blk in group_text(run) {
            let bb = block_box(&blk);
            out.push(dd(vec![("type", st("text")), ("lines", lst(blk)), ("bbox", bbt(bb))]));
        }
        run.clear();
    }
    for u in &ordered {
        if last.contains(&pid(u)) {
            flush(&mut run, &mut out);
        }
        if kind(u) == "seg" {
            run.push(u.clone());
            continue;
        }
        flush(&mut run, &mut out);
        let k = kind(u);
        if k == "box" {
            let kids = build_node(u, containers, &Way::Free, None);
            if !kids.is_empty() {
                out.push(dd(vec![("type", st("box")), ("bbox", u.g("bbox")), ("kids", lst(kids))]));
            }
        } else if k == "table" && u.g("table").tr("eq") {
            out.push(dd(vec![("type", st("text")), ("bbox", u.g("bbox")), ("lines", u.g("table").g("eq")), ("eq", V::Bool(true))]));
        } else if k == "table" {
            out.push(dd(vec![("type", st("table")), ("bbox", u.g("bbox")), ("table", u.g("table"))]));
        } else if k == "figure" {
            let caps: Vec<V> = u.get("caps").map_or(vec![], |c| c.seq());
            let fig = u.g("fig");
            let fy = fig.bx("bbox")[1];
            let above: Vec<V> = caps.iter().filter(|s| bbox(s)[3] <= fy + 1.0).cloned().collect();
            let below: Vec<V> = caps.iter().filter(|s| !above.iter().any(|a| veq(a, s))).cloned().collect();
            if !above.is_empty() {
                let bb = ubb(&above);
                out.push(dd(vec![("type", st("text")), ("lines", lst(above)), ("bbox", bbt(bb)), ("role", st("caption"))]));
            }
            out.push(dd(vec![("type", st("figure")), ("bbox", fig.g("bbox")), ("fig", fig.clone())]));
            if !below.is_empty() {
                let bb = ubb(&below);
                out.push(dd(vec![("type", st("text")), ("lines", lst(below)), ("bbox", bbt(bb)), ("role", st("caption"))]));
            }
        }
    }
    flush(&mut run, &mut out);
    out
}
fn line_units(side: &[V]) -> Vec<V> {
    let x0 = side.iter().map(|u| bbox(u)[0]).fold(f64::INFINITY, pmin);
    let x1 = side.iter().map(|u| bbox(u)[2]).fold(f64::NEG_INFINITY, pmax);
    let mut segs: Vec<V> = side.iter().filter(|u| kind(u) == "seg" && !u.tr("rotated") && bbox(u)[3] - bbox(u)[1] <= 2.5 * u.f("size")).cloned().collect();
    segs.sort_by(|a, b| (bbox(a)[0], bbox(a)[1]).partial_cmp(&(bbox(b)[0], bbox(b)[1])).unwrap());
    let bx: Vec<Bb> = segs.iter().map(bbox).collect();
    let sz: Vec<f64> = segs.iter().map(|s| s.f("size")).collect();
    let mut used: HashSet<usize> = HashSet::new();
    let mut out: Vec<V> = vec![];
    for i in 0..segs.len() {
        if used.contains(&i) {
            continue;
        }
        let mut row = vec![i];
        for j in 0..segs.len() {
            let l = *row.last().unwrap();
            let (p, q) = (&bx[l], &bx[j]);
            let d = q[0] - p[2];
            if !used.contains(&j) && j != i && -0.5 <= d && d <= 3.0 * pmax(sz[l], sz[j]) && v_overlap(p, q) > 0.6 * pmin(p[3] - p[1], q[3] - q[1]) {
                row.push(j);
            }
        }
        let bb = union_all(&row.iter().map(|&k| bx[k]).collect::<Vec<_>>()).unwrap();
        if row.len() > 1 && bb[2] - bb[0] >= 0.6 * (x1 - x0) {
            used.extend(row.iter().copied());
            let mut m = row[0];
            for &k in &row {
                if clen(&segs[k].st("text")) > clen(&segs[m].st("text")) {
                    m = k;
                }
            }
            let u = segs[m].copy();
            u.setk("bbox", bbt(bb));
            u.setk("text", st(&row.iter().map(|&k| segs[k].st("text").to_string()).collect::<Vec<_>>().join(" ")));
            u.setk("_m", lst(row.iter().map(|&k| segs[k].clone()).collect()));
            out.push(u);
        }
    }
    if out.is_empty() {
        return side.to_vec();
    }
    let gone: HashSet<usize> = used.iter().map(|&k| pid(&segs[k])).collect();
    side.iter().filter(|u| !gone.contains(&pid(u))).cloned().chain(out).collect()
}
fn author_order(units: &[V]) -> Vec<V> {
    let mut rows = units.to_vec();
    rows.sort_by(|a, b| (bbox(a)[1], bbox(a)[0]).partial_cmp(&(bbox(b)[1], bbox(b)[0])).unwrap());
    let mut stacks: Vec<(f64, f64, Vec<V>)> = vec![];
    let mut k = rows.len();
    for (i, u) in rows.iter().enumerate() {
        let b = bbox(u);
        let hit: Vec<usize> = (0..stacks.len()).filter(|&s| stacks[s].0 < b[2] && b[0] < stacks[s].1).collect();
        if hit.len() >= 2 {
            k = i;
            break;
        }
        match hit.first() {
            Some(&s) => {
                stacks[s].0 = pmin(stacks[s].0, b[0]);
                stacks[s].1 = pmax(stacks[s].1, b[2]);
                stacks[s].2.push(u.clone());
            }
            None => stacks.push((b[0], b[2], vec![u.clone()])),
        }
    }
    if stacks.len() >= 2 && stacks.iter().all(|s| s.2.len() >= 2) {
        stacks.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());
        let mut out: Vec<V> = stacks.into_iter().flat_map(|s| s.2).collect();
        if k < rows.len() {
            out.extend(order_units(&rows[k..], 0));
        }
        return out;
    }
    order_units(units, 0)
}
fn gutter_order(units: &[V], gx: f64, r0: f64, tblock: Option<(f64, f64)>) -> Vec<V> {
    if let Some((t0, t1)) = tblock {
        let mut parts: [Vec<V>; 4] = Default::default();
        let xs: Vec<f64> = units.iter().filter(|u| !u.tr("rotated")).map(|u| bbox(u)[0]).collect();
        let x0 = if xs.is_empty() { 0.0 } else { xs.into_iter().fold(f64::INFINITY, pmin) };
        for u in units {
            let b = bbox(u);
            let y = (b[1] + b[3]) / 2.0;
            let k = if u.tr("rotated") && b[2] <= x0 + 8.0 { 3 } else if y >= t1 { 2 } else if y > t0 { 1 } else { 0 };
            parts[k].push(u.clone());
        }
        let mut out = gutter_order(&parts[0], gx, r0, None);
        if !parts[1].is_empty() {
            out.extend(author_order(&parts[1]));
        }
        out.extend(gutter_order(&parts[2], gx, r0, None));
        out.extend(parts[3].iter().cloned());
        return out;
    }
    let mut cross: Vec<V> = units.iter().filter(|u| bbox(u)[0] < pmin(gx, r0) - 3.0 && bbox(u)[2] > gx + 3.0).cloned().collect();
    if hc163("pdftextgrid") {
        let more = table_lines(units, &cross);
        cross.extend(more);
    }
    sort_by_top(&mut cross);
    let cid: HashSet<usize> = cross.iter().map(pid).collect();
    let mid = |u: &V| (bbox(u)[1] + bbox(u)[3]) / 2.0;
    let cuts: Vec<f64> = cross.iter().map(mid).collect();
    let mut bands: Vec<Vec<V>> = vec![vec![]; cross.len() + 1];
    for u in units {
        if !cid.contains(&pid(u)) {
            let cy = mid(u);
            bands[cuts.iter().filter(|&&c| c <= cy).count()].push(u.clone());
        }
    }
    let mut out = vec![];
    for (i, bd) in bands.iter().enumerate() {
        if i > 0 {
            out.push(cross[i - 1].clone());
        }
        let l: Vec<V> = bd.iter().filter(|u| bbox(u)[2] <= gx + 3.0).cloned().collect();
        let r: Vec<V> = bd.iter().filter(|u| bbox(u)[2] > gx + 3.0).cloned().collect();
        for side in [l, r] {
            if !side.is_empty() {
                for u in order_units(&line_units(&side), 0) {
                    match u.get("_m") {
                        Some(m) => out.extend(m.seq()),
                        None => out.push(u),
                    }
                }
            }
        }
    }
    out
}
fn note_blocks(segs: &[V]) -> Vec<Vec<V>> {
    let mut rest: Vec<V> = segs.iter().filter(|s| !s.tr("rotated")).cloned().collect();
    sort_by_top(&mut rest);
    let mut starts: Vec<V> = segs.iter().filter(|s| s.get("note").is_some()).cloned().collect();
    starts.sort_by(|a, b| a.f("note").partial_cmp(&b.f("note")).unwrap());
    let mut used: HashSet<usize> = HashSet::new();
    let mut out = vec![];
    for n in &starts {
        let nb = bbox(n);
        let nsz = n.f("size");
        let mut blk = vec![n.clone()];
        for s in &rest {
            let p = blk.last().unwrap();
            let (pb, psz) = (bbox(p), p.f("size"));
            let sb = bbox(s);
            if s.get("note").is_some() || used.contains(&pid(s)) || sb[1] < pb[1] + 0.5 * psz {
                continue;
            }
            if sb[1] - pb[3] > 0.8 * psz {
                break;
            }
            if (s.f("size") - nsz).abs() <= 0.5 && h_overlap(&sb, &nb) > 0.0 && sb[0] >= nb[0] - 2.5 * nsz && sb[0] <= nb[0] + 1.5 * nsz {
                used.insert(pid(s));
                blk.push(s.clone());
            }
        }
        out.push(blk);
    }
    out
}
pub fn layout_page(page: &V, chrome_ids: &std::collections::BTreeSet<usize>) -> (V, V) {
    let segs = page.gl("segs");
    for (i, s) in segs.iter().enumerate() {
        s.setk("kind", st("seg"));
        s.setk("_i", it(i as i64));
    }
    let chrome: Vec<V> = segs.iter().enumerate().filter(|(i, _)| chrome_ids.contains(i)).map(|(_, s)| s.clone()).collect();
    let body_in: Vec<V> = segs.iter().enumerate().filter(|(i, _)| !chrome_ids.contains(i)).map(|(_, s)| s.clone()).collect();
    let notes = if segs.iter().any(|s| s.get("note").is_some()) { note_blocks(&body_in) } else { vec![] };
    let nids: HashSet<usize> = notes.iter().flatten().map(pid).collect();
    let body_in: Vec<V> = body_in.into_iter().filter(|s| !nids.contains(&pid(s))).collect();
    let ggut = match page.get("gutter") {
        Some(g) if hc163("pdfgutter") && g.truthy() => Some((num(&g.seq()[0]), num(&g.seq()[1]), num(&g.seq()[2]))),
        _ => None,
    };
    let body = attach_lone_markers(&body_in, &page.gl("tables"), ggut);
    if hc163("pdfcolright") {
        let mut rgt: Vec<(f64, f64, f64)> = body.iter().map(|u| { let b = bbox(u); (b[0], b[1], b[3]) }).collect();
        rgt.extend(page.gl("tables").iter().map(|u| { let b = bbox(u); (b[0], b[1], b[3]) }));
        rgt.extend(page.gl("figures").iter().filter(|f| !f.tr("background")).map(|u| { let b = bbox(u); (b[0], b[1], b[3]) }));
        rgt.sort_by(|a, b| a.partial_cmp(b).unwrap());
        for s in &body {
            let b = bbox(s);
            let st0 = rgt.partition_point(|r| r.0 < b[2] - 1.0);
            for &(x, y0, y1) in &rgt[st0..] {
                if pmin(y1, b[3]) - pmax(y0, b[1]) > 0.5 * pmin(y1 - y0, b[3] - b[1]) {
                    s.setk("_rl", fl(x));
                    break;
                }
            }
        }
    }
    let mut containers: Vec<V> = vec![];
    for b in page.gl("boxes") {
        containers.push(dd(vec![("kind", st("box")), ("bbox", b.g("bbox")), ("items", lst(vec![]))]));
    }
    for t in page.gl("tables") {
        containers.push(dd(vec![("kind", st("table")), ("bbox", t.g("bbox")), ("table", t.clone())]));
    }
    for f in page.gl("figures") {
        if f.tr("background") {
            continue;
        }
        containers.push(dd(vec![("kind", st("figure")), ("bbox", f.g("bbox")), ("fig", f.clone())]));
    }
    let mut boxes: Vec<V> = containers.iter().filter(|c| kind(c) == "box").cloned().collect();
    boxes.sort_by(|a, b| area(&bbox(a)).partial_cmp(&area(&bbox(b))).unwrap());
    let root = dd(vec![("kind", st("root")), ("items", lst(vec![]))]);
    let mut sc = containers.clone();
    sc.sort_by(|a, b| area(&bbox(a)).partial_cmp(&area(&bbox(b))).unwrap());
    for c in &sc {
        let mut par: Option<V> = None;
        let cb = bbox(c);
        for b in &boxes {
            if b.ptr_eq(c) || area(&bbox(b)) <= area(&cb) {
                continue;
            }
            if contains(&bbox(b), &cb, 2.0) || ((kind(c) == "figure" || kind(c) == "table") && frac_inside(&cb, &bbox(b)) >= 0.9) {
                par = Some(b.clone());
                break;
            }
        }
        par.as_ref().unwrap_or(&root).g("items").push(c.clone());
    }
    for s in &body {
        let mut par: Option<V> = None;
        for b in &boxes {
            if frac_inside(&bbox(s), &bbox(b)) >= 0.85 {
                par = Some(b.clone());
                break;
            }
        }
        par.as_ref().unwrap_or(&root).g("items").push(s.clone());
    }
    let gut = match page.get("gutter") {
        Some(g) if hc163("pdfgutter") && g.truthy() => Way::Gutter(num(&g.seq()[0]), num(&g.seq()[3]), page.get("titleblock").filter(|t| t.truthy()).map(|t| (num(&t.seq()[0]), num(&t.seq()[1])))),
        _ => match page.get("textcols") {
            Some(c) if c.truthy() && hc163("pdftextgrid") => Way::Cols(c.seq().iter().map(|x| (num(&x.seq()[0]), num(&x.seq()[1]))).collect()),
            _ => Way::Free,
        },
    };
    let mut elems = build_node(&root, &containers, &gut, Some(page.f("h")));
    for blk in notes {
        let bb = ubb(&blk);
        elems.push(dd(vec![("type", st("text")), ("lines", lst(blk)), ("bbox", bbt(bb)), ("fnote", V::Bool(true))]));
    }
    let h = page.f("h");
    let mut ch = chrome.clone();
    ch.sort_by(|a, b| (bbox(a)[1], bbox(a)[0]).partial_cmp(&(bbox(b)[1], bbox(b)[0])).unwrap());
    let mut chrome_el = vec![];
    for s in ch {
        let b = bbox(&s);
        chrome_el.push(dd(vec![("type", st(if (b[1] + b[3]) / 2.0 < h / 2.0 { "header" } else { "footer" })), ("lines", lst(vec![s.clone()])), ("bbox", s.g("bbox"))]));
    }
    (lst(elems), lst(chrome_el))
}

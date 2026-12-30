// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use super::geom::*;
use super::h::*;
use super::pyre;
use super::st::pid;
use super::xg::*;
use super::xg2::*;
use super::xm::*;
use super::xt::*;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

fn sb(s: &V) -> Bb {
    s.bx("bbox")
}
fn mid(b: &Bb) -> f64 {
    (b[1] + b[3]) / 2.0
}
fn wgt(s: &V) -> f64 {
    s.fo("weight", 400.0)
}
fn med_f(v: &[f64], d: f64) -> f64 {
    median(v, d)
}
fn open_re(t: &str) -> bool {
    pyre::is_search(r"[-~–,]\s*$", t)
}
const BULLETS: &str = "\u{2022}\u{b7}\u{2219}\u{25cf}\u{25cb}\u{25e6}\u{25aa}\u{25ab}\u{25a0}\u{25a1}\u{25c6}\u{25c7}\u{25b6}\u{25b7}\u{2023}\u{2756}\u{27a2}\u{2713}\u{2714}";
pub fn no_table(rows: &[SRow], bounds: &[(f64, f64)], nhead: usize) -> bool {
    let toc = rows
        .iter()
        .filter(|r| r.segs.iter().any(|s| { let t = s.st("text"); clen(&t) > 8 && pyre::is_search_i(r"(?:\s*[.…·]){5,}\s*(?:\d{1,4}|[ivxlc]{1,6})?\s*$", &t) }))
        .count();
    if toc >= 3 && toc as f64 >= rows.len() as f64 / 3.0 {
        return true;
    }
    let mut cols: BTreeMap<usize, Vec<String>> = BTreeMap::new();
    let title = |r: &SRow| r.segs.len() == 1 && strip(&r.segs[0].st("text")).chars().next().map_or(false, |c| !BULLETS.contains(c));
    for r in rows.iter().skip(nhead).skip_while(|r| title(r)) {
        for s in &r.segs {
            cols.entry(col_of(bounds, sb(s)[0] + 0.5)).or_default().push(strip(&s.st("text")).to_string());
        }
    }
    if cols.is_empty() {
        return false;
    }
    cols.get(&0).map_or(false, |v| v.iter().all(|t| BULLETS.contains(t.as_str()))) || cols.values().flatten().all(|t| t.chars().next().map_or(true, |c| BULLETS.contains(c)))
}
pub fn equation(t: &V) -> bool {
    let mut tx: BTreeMap<(i64, i64), String> = BTreeMap::new();
    for c in t.gl("cells") {
        let ls: Vec<String> = c.get("paras").map_or(vec![], |p| p.seq().iter().flat_map(|x| x.seq()).map(|l| l.st("text").to_string()).collect());
        let x = strip(&ls.join(" ")).to_string();
        if !x.is_empty() {
            tx.insert((gi(&c, "r"), gi(&c, "c")), x);
        }
    }
    if tx.is_empty() {
        return false;
    }
    let (mut num, mut rest): (usize, Vec<((i64, i64), String)>) = (0, vec![]);
    for (k, x) in tx {
        if pyre::is_match(r"^\(\s*[A-Z]?\.?\d{1,3}(?:\.\d{1,3})*\s?[a-z]?\s*\)$", &x) {
            num += 1;
        } else {
            rest.push((k, x));
        }
    }
    let nr = gi(t, "nrows");
    if num > 0 && rest.iter().map(|e| e.0 .1).collect::<BTreeSet<_>>().len() <= 1 && num as i64 <= std::cmp::max(1, nr / 2) {
        return true;
    }
    if num == 0 && rest.iter().any(|e| pyre::is_search(r"[^\W\d_]{4,}", &e.1)) {
        return false;
    }
    let math = |x: &str| x.chars().any(|c| "=\u{2202}\u{222b}\u{222e}\u{2211}\u{220f}\u{221a}\u{2207}\u{2264}\u{2265}\u{221e}\u{2208}\u{2192}\u{27e8}\u{27e9}\u{fe00}\u{fe01}".contains(c) || ('\u{239b}'..='\u{23b3}').contains(&c) || ('\u{1d400}'..='\u{1d7ff}').contains(&c));
    let nm = rest.iter().filter(|e| math(&e.1)).count();
    let one = |x: &str| x.chars().count() == 1 && x.chars().all(isdecimal_c);
    let plain = rest.iter().filter(|e| numtxt(&e.1) && !one(&e.1)).count();
    let n = rest.len() as f64;
    !rest.is_empty() && nm as f64 >= 0.5 * n && plain as f64 <= 0.2 * n && (nr <= 3 || num > 0 || rest.iter().any(|e| e.0 .0 == 0 && math(&e.1)))
}
pub fn eq_lines(cx: &Ctx, rows: &[SRow]) -> V {
    let mut out: Vec<V> = vec![];
    for r in rows {
        let mut ss = r.segs.clone();
        ss.sort_by(|a, b| sb(a)[0].partial_cmp(&sb(b)[0]).unwrap());
        let ch: Vec<Vec<usize>> = ss.iter().map(seg_chars).collect();
        if r.segs.len() == 1 || ch.iter().any(|c| c.is_empty()) {
            out.extend(r.segs.iter().cloned());
        } else {
            match make_seg(cx, &ch.concat()) {
                Some(m) => out.push(m),
                None => out.extend(r.segs.iter().cloned()),
            }
        }
    }
    lst(out.iter().map(line_nc).collect())
}
fn first_figures(rows: &[SRow], nhead: usize) -> usize {
    for r in 1..std::cmp::min(nhead, rows.len()) {
        let tx: Vec<String> = rows[r].segs.iter().map(|s| s.st("text").to_string()).collect();
        let tail: &[String] = if numtxt(&tx[0]) { &tx } else { &tx[1..] };
        if tx.len() >= 2 && !tail.is_empty() && tail.iter().all(|t| numtxt(t)) && !tail.iter().all(|t| pyre::is_match(r"^\s*(?:19|20)\d\d(?:\s*[/–-]\s*\d{2,4})?\s*$", t))
            && !tail.iter().any(|t| strip(t).chars().next().map_or(true, |c| c == '(' || c == '<')) {
            return r;
        }
    }
    nhead
}
pub fn goes_on(a: &str, b: &str) -> bool {
    let (t, p) = (strip(b), strip(a));
    t.chars().next().map_or(true, |c| islower_c(c) || c == '(' || c == '[' || c as u32 >= 0x1100)
        || p.chars().last().map_or(true, |c| "-\u{2010}\u{2013}/,&(".contains(c))
        || pyre::is_search(r"\b(?:of|the|and|or|for|in|to|by|with|per|a|an)$", p)
}
type Bounds = Vec<(f64, f64)>;

fn col_of(bounds: &[(f64, f64)], x: f64) -> usize {
    for (i, (_, b)) in bounds.iter().enumerate() {
        if x <= *b {
            return i;
        }
    }
    bounds.len() - 1
}
fn span_of(bounds: &[(f64, f64)], s: &V) -> (usize, usize) {
    let b = sb(s);
    let w = b[2] - b[0];
    let d = pmin(0.5 + 0.05 * w, 0.5 * w);
    let c0 = col_of(bounds, b[0] + d);
    (c0, std::cmp::max(c0, col_of(bounds, b[2] - d)))
}
pub fn merge_split_cols(rows: &[SRow], bounds: &[(f64, f64)]) -> Bounds {
    let mut bounds = bounds.to_vec();
    let mut i = 0;
    while i + 1 < bounds.len() && bounds.len() > 2 {
        let mut fa: BTreeSet<usize> = BTreeSet::new();
        let mut fb: BTreeSet<usize> = BTreeSet::new();
        for (r, row) in rows.iter().enumerate() {
            for s in &row.segs {
                let (c0, c1) = span_of(&bounds, s);
                if c0 <= i && i <= c1 {
                    fa.insert(r);
                }
                if c0 <= i + 1 && i + 1 <= c1 {
                    fb.insert(r);
                }
            }
        }
        if !fa.is_empty() && !fb.is_empty() && fa.intersection(&fb).next().is_none() {
            let (ma, mb) = (*fa.iter().next_back().unwrap(), *fb.iter().next_back().unwrap());
            let (na, nb) = (*fa.iter().next().unwrap(), *fb.iter().next().unwrap());
            let up = if ma < nb { Some((&fa, &fb)) } else if mb < na { Some((&fb, &fa)) } else { None };
            if let Some((u, l)) = up {
                if u.len() <= 2 && *u.iter().next_back().unwrap() <= 2 && l.len() >= 2 {
                    let m = (bounds[i].0, bounds[i + 1].1);
                    bounds[i] = m;
                    bounds.remove(i + 1);
                    continue;
                }
            }
        }
        i += 1;
    }
    bounds
}
fn cut_seg(cx: &Ctx, s: &V, at: &dyn Fn(&Ch, &Ch) -> bool) -> Option<Vec<V>> {
    let mut groups: Vec<Vec<usize>> = vec![vec![]];
    let mut prev: Option<usize> = None;
    for c in seg_chars(s) {
        let ch = cx.c(c);
        if ch.solid() {
            if let Some(p) = prev {
                if at(cx.c(p), ch) {
                    groups.push(vec![]);
                }
            }
            prev = Some(c);
        }
        groups.last_mut().unwrap().push(c);
    }
    if groups.len() > 1 {
        Some(groups.iter().filter_map(|g| make_seg(cx, g)).collect())
    } else {
        None
    }
}
fn merge_loose_cols(rows: &[SRow], nhead: usize, bounds: Bounds, sz: f64) -> Bounds {
    let mut bounds = bounds;
    for i in (1..bounds.len()).rev() {
        if rows[..std::cmp::min(nhead, rows.len())].iter().any(|r| r.segs.iter().any(|s| { let (a, b) = span_of(&bounds, s); a <= i && i <= b })) {
            continue;
        }
        let mut ent: Vec<(f64, Option<V>, String)> = vec![];
        for r in rows.iter().skip(nhead) {
            let mut ss = r.segs.clone();
            ss.sort_by(|a, b| sb(a)[0].partial_cmp(&sb(b)[0]).unwrap());
            if let Some(k) = ss.iter().position(|s| span_of(&bounds, s).0 == i) {
                let tx: Vec<String> = ss[k..].iter().filter(|s| span_of(&bounds, s).0 == i).map(|s| s.st("text").to_string()).collect();
                ent.push((sb(&ss[k])[0], if k > 0 { Some(ss[k - 1].clone()) } else { None }, tx.join(" ")));
            }
        }
        if ent.len() < 3 || ent.iter().any(|e| e.1.as_ref().map_or(true, |p| span_of(&bounds, p).0 != i - 1)) || ent.iter().filter(|e| numtxt(&e.2)).count() as f64 > 0.4 * ent.len() as f64 {
            continue;
        }
        let gap = ent.iter().map(|e| e.0 - sb(e.1.as_ref().unwrap())[2]).fold(f64::NEG_INFINITY, pmax);
        let same = ent.iter().map(|e| ent.iter().filter(|o| (o.0 - e.0).abs() <= 1.5).count()).max().unwrap();
        if gap <= sz || (gap <= 2.5 * sz && same as f64 <= 0.5 * ent.len() as f64) {
            bounds[i - 1] = (bounds[i - 1].0, bounds[i].1);
            bounds.remove(i);
        }
    }
    bounds
}
pub fn order_cols(rows: &[SRow], nhead: usize, x0: f64, x1: f64) -> Option<Bounds> {
    if !(0 < nhead && nhead < rows.len()) {
        return None;
    }
    let k = rows[nhead - 1].segs.len();
    let multi: Vec<&SRow> = rows[nhead..].iter().filter(|r| r.segs.len() >= 2).collect();
    let mut full: Vec<&SRow> = multi.iter().filter(|r| r.segs.len() == k).copied().collect();
    if k < 3 || full.is_empty() || (full.len() < 2 && multi.len() > 1) || multi.iter().any(|r| r.segs.len() > k) {
        return None;
    }
    full.push(&rows[nhead - 1]);
    let lo: Vec<f64> = (0..k).map(|i| full.iter().map(|r| sb(&r.segs[i])[0]).fold(f64::INFINITY, pmin)).collect();
    let hi: Vec<f64> = (0..k).map(|i| full.iter().map(|r| sb(&r.segs[i])[2]).fold(f64::NEG_INFINITY, pmax)).collect();
    if (0..k - 1).any(|i| hi[i] >= lo[i + 1]) {
        return None;
    }
    let rest: Vec<Bb> = rows[nhead..].iter().filter(|r| r.segs.len() != k).flat_map(|r| r.segs.iter().map(sb)).collect();
    let over = rest.iter().filter(|b| (0..k - 1).any(|i| { let c = (hi[i] + lo[i + 1]) / 2.0; b[0] + 1.0 < c && c < b[2] - 1.0 })).count();
    if over as f64 > 0.1 * rest.len() as f64 {
        return None;
    }
    let mut out = vec![];
    let mut a = x0;
    for i in 0..k {
        let c = if i + 1 < k { (hi[i] + lo[i + 1]) / 2.0 } else { x1 };
        out.push((a, c));
        a = c;
    }
    Some(out)
}
pub fn lone_first(rows: &[SRow]) -> bool {
    if rows.len() < 2 || rows[0].segs.len() != 1 || rows[1].segs.len() < 2 {
        return false;
    }
    let x0 = fmin(rows.iter().flat_map(|r| r.segs.iter()).map(|s| sb(s)[0]));
    let x1 = fmax(rows.iter().flat_map(|r| r.segs.iter()).map(|s| sb(s)[2]));
    let b = sb(&rows[0].segs[0]);
    b[0] - x0 <= 0.05 * (x1 - x0) || ((b[0] + b[2]) - (x0 + x1)).abs() <= 0.2 * (x1 - x0)
}
pub fn split_aligned(cx: &Ctx, rows: &[SRow]) -> Vec<SRow> {
    let edges: Vec<Vec<f64>> = rows.iter().map(|r| r.segs.iter().map(|s| sb(s)[0]).collect()).collect();
    rows.iter()
        .enumerate()
        .map(|(i, r)| {
            let mut segs = vec![];
            for s in &r.segs {
                let at = |p: &Ch, c: &Ch| -> bool {
                    c.x0 - p.x1 >= 0.6 * pmax(3.0, pmin(p.size, c.size)) && edges.iter().enumerate().filter(|(k, e)| *k != i && e.iter().any(|x| (x - c.x0).abs() <= 1.5)).count() >= 2
                };
                match cut_seg(cx, s, &at) {
                    Some(p) => segs.extend(p),
                    None => segs.push(s.clone()),
                }
            }
            SRow { bbox: r.bbox, segs }
        })
        .collect()
}
fn split_at_bounds(cx: &Ctx, rows: &[SRow], bounds: &[(f64, f64)]) -> Vec<SRow> {
    let xs: Vec<f64> = bounds[..bounds.len() - 1].iter().map(|b| b.1).collect();
    rows.iter()
        .map(|r| {
            let mut segs = vec![];
            for s in &r.segs {
                let b = sb(s);
                if !xs.iter().any(|&x| b[0] < x && x < b[2]) {
                    segs.push(s.clone());
                    continue;
                }
                let vis: Vec<usize> = seg_chars(s).into_iter().filter(|&c| cx.c(c).solid()).collect();
                let mut gaps: Vec<f64> = vis.windows(2).map(|w| (cx.c(w[0]), cx.c(w[1]))).filter(|(a, b)| b.x0 - a.x1 >= 0.15 * pmax(3.0, pmin(a.size, b.size))).map(|(a, b)| b.x0 - a.x1).collect();
                gaps.sort_by(|a, b| a.partial_cmp(b).unwrap());
                let least = if gaps.len() >= 4 { 1.3 * gaps[gaps.len() / 2] } else { 0.0 };
                let at = |p: &Ch, c: &Ch| -> bool {
                    c.x0 - p.x1 >= pmax(least, 0.36 * pmax(3.0, pmin(p.size, c.size)))
                        && xs.iter().any(|&x| (p.x1 - 0.5 < x && x < c.x0 + 0.5) || (p.x0 + 0.5 * (p.x1 - p.x0) < x && x < c.x0 + 0.5 * (c.x1 - c.x0)))
                };
                match cut_seg(cx, s, &at) {
                    Some(p) => segs.extend(p),
                    None => segs.push(s.clone()),
                }
            }
            SRow { bbox: r.bbox, segs }
        })
        .collect()
}
pub fn wraps(a: &V, b: &V, right: f64, sz: f64) -> bool {
    let bt = b.st("text");
    let t = split_ws(&bt);
    if t.is_empty() {
        return false;
    }
    let bb = sb(b);
    let cw = (bb[2] - bb[0]) / pmax(1.0, letters(strip(&bt)));
    sb(a)[2] + (letters(t[0]) + 0.5) * cw >= right - 0.4 * sz
}
fn letters(t: &str) -> f64 {
    let mut n = 0.0;
    for c in t.chars() {
        n += if "mwMW".contains(c) { 1.5 } else if "iljtfrI .,:;'|()".contains(c) { 0.55 } else if c as u32 >= 0x1100 { 1.8 } else { 1.0 };
    }
    n
}
pub fn join_wrapped(t: &V, sz: f64) {
    let gi = |c: &V, k: &str| -> i64 { match c.get(k) { Some(V::Int(i)) => i, _ => 0 } };
    let all = t.gl("cells");
    let cells: Vec<V> = all.iter().filter(|c| c.tr("paras")).cloned().collect();
    if cells.iter().any(|c| gi(c, "rs") > 1 || gi(c, "cs") > 1) {
        return;
    }
    let mut byrow: HashMap<i64, Vec<V>> = HashMap::new();
    let mut right: HashMap<i64, f64> = HashMap::new();
    for c in &cells {
        byrow.entry(gi(c, "r")).or_default().push(c.clone());
        let e = right.entry(gi(c, "c")).or_insert(0.0);
        *e = pmax(*e, sb(c)[2]);
    }
    let nr = gi(t, "nrows");
    let mut gone: Vec<i64> = vec![];
    for r in 2..nr {
        let cs = byrow.get(&r).cloned().unwrap_or_default();
        let upr = byrow.get(&(r - 1)).cloned().unwrap_or_default();
        if cs.len() != 1 || upr.len() < 2 {
            continue;
        }
        let c = &cs[0];
        let Some(u) = upr.iter().find(|x| gi(x, "c") == gi(c, "c")) else { continue };
        let (up, cp) = (u.gl("paras"), c.gl("paras"));
        let a = up[up.len() - 1].seq().last().unwrap().clone();
        let b = cp[0].seq()[0].clone();
        let (at, bt) = (a.st("text"), b.st("text"));
        let (ab, bb) = (sb(&a), sb(&b));
        if strip(&bt).chars().next().map_or(false, |x| super::h::islower_c(x)) && !strip(&at).ends_with(['.', ':', ';', '!', '?']) && !numtxt(&at) && (ab[0] - bb[0]).abs() <= 2.0
            && bb[1] - ab[1] <= 1.75 * sz && wraps(&a, &b, right[&gi(c, "c")], sz) {
            let mut ls = up[up.len() - 1].seq();
            for p in &cp {
                ls.extend(p.seq());
            }
            let mut np = up.clone();
            let k = np.len() - 1;
            np[k] = lst(ls);
            let (x, y) = (sb(u), sb(c));
            u.setk("paras", lst(np));
            u.setk("bbox", lst(vec![fl(pmin(x[0], y[0])), fl(pmin(x[1], y[1])), fl(pmax(x[2], y[2])), fl(pmax(x[3], y[3]))]));
            byrow.insert(r, upr);
            gone.push(r);
        }
    }
    if !gone.is_empty() {
        let keep: Vec<V> = all.into_iter().filter(|c| !gone.contains(&gi(c, "r"))).collect();
        for c in &keep {
            let r = gi(c, "r");
            c.setk("r", V::Int(r - gone.iter().filter(|g| **g < r).count() as i64));
        }
        t.setk("cells", lst(keep));
        t.setk("nrows", V::Int(nr - gone.len() as i64));
    }
}
fn centred_row(l: &[Line], nc: usize, sz: f64, right: &[f64]) -> bool {
    let mut cols: Vec<(usize, Vec<V>)> = vec![];
    for d in l {
        for (c, e) in d.iter() {
            if e.0 != *c {
                return false;
            }
            match cols.iter_mut().find(|x| x.0 == *c) {
                Some(x) => x.1.extend(e.1.iter().cloned()),
                None => cols.push((*c, e.1.clone())),
            }
        }
    }
    let rm: HashMap<usize, f64> = right.iter().cloned().enumerate().collect();
    if cols.len() != nc || !one_row(&cols, &rm, sz) {
        return false;
    }
    let ones: Vec<f64> = cols.iter().filter(|x| x.1.len() == 1).map(|x| mid(&sb(&x.1[0]))).collect();
    cols.iter().filter(|x| x.1.len() > 1 && x.1.len() % 2 == 0).any(|x| {
        let mut v: Vec<f64> = x.1.iter().map(|s| mid(&sb(s))).collect();
        v.sort_by(|a, b| a.partial_cmp(b).unwrap());
        ones.iter().any(|y| ((v[0] + v[v.len() - 1]) / 2.0 - y).abs() <= 0.25 * sz)
    })
}
pub fn one_row(cols: &[(usize, Vec<V>)], right: &HashMap<usize, f64>, sz: f64) -> bool {
    let mut many = false;
    for (c, v) in cols {
        let mut v = v.clone();
        v.sort_by(|a, b| sb(a)[1].partial_cmp(&sb(b)[1]).unwrap());
        for w in v.windows(2) {
            let (a, b) = (&w[0], &w[1]);
            many = true;
            if (numtxt(&a.st("text")) || numtxt(&b.st("text"))) && !open_re(&a.st("text")) {
                return false;
            }
            if sb(b)[1] - sb(a)[1] > 1.75 * sz || !wraps(a, b, right.get(c).copied().unwrap_or(sb(a)[2]), sz) {
                return false;
            }
        }
    }
    many
}

struct Head {
    r: i64,
    c: usize,
    rs: i64,
    cs: usize,
    segs: Vec<V>,
}
type Line = Vec<(usize, (usize, Vec<V>))>;
fn line_get<'a>(l: &'a Line, c: usize) -> Option<&'a (usize, Vec<V>)> {
    l.iter().find(|e| e.0 == c).map(|e| &e.1)
}
fn line_add(l: &mut Line, c: usize, c1: usize, segs: Vec<V>) {
    match l.iter_mut().find(|e| e.0 == c) {
        Some(e) => {
            e.1 .0 = std::cmp::max(e.1 .0, c1);
            e.1 .1.extend(segs);
        }
        None => l.push((c, (std::cmp::max(c, c1), segs))),
    }
}
fn clip_line(l: &mut Line) {
    let mut ks: Vec<usize> = l.iter().map(|e| e.0).collect();
    ks.sort();
    for w in ks.windows(2) {
        let e = l.iter_mut().find(|e| e.0 == w[0]).unwrap();
        e.1 .0 = std::cmp::min(e.1 .0, w[1] - 1);
    }
}
fn cx_of(s: &V) -> f64 {
    let b = sb(s);
    (b[0] + b[2]) / 2.0
}
fn head_rows(rows: &[SRow], nhead: usize, nc: usize, bounds: &[(f64, f64)]) -> Option<(Vec<Head>, i64)> {
    if nhead >= 2 && rows[0].segs.len() == 1 {
        let b = sb(&rows[0].segs[0]);
        let (l, r) = (bounds[0].0, bounds[bounds.len() - 1].1);
        if ((b[0] + b[2]) - (l + r)).abs() <= 0.12 * (r - l) && rows[1..nhead].iter().any(|q| q.segs.len() >= 2) {
            let (rest, k) = head_rows(&rows[1..], nhead - 1, nc, bounds)?;
            let mut out = vec![Head { r: 0, c: 0, rs: 1, cs: nc, segs: vec![rows[0].segs[0].clone()] }];
            out.extend(rest.into_iter().map(|h| Head { r: h.r + 1, ..h }));
            return Some((out, k + 1));
        }
    }
    let mut lines: Vec<Line> = vec![];
    let mut ext: Vec<Option<(f64, f64)>> = vec![None; nc];
    for r in &rows[nhead..] {
        for s in &r.segs {
            let (c0, c1) = span_of(bounds, s);
            if c0 == c1 {
                let b = sb(s);
                ext[c0] = Some(match ext[c0] {
                    Some(e) => (pmin(e.0, b[0]), pmax(e.1, b[2])),
                    None => (b[0], b[2]),
                });
            }
        }
    }
    for r in &rows[..nhead] {
        let mut d: Line = vec![];
        if r.segs.len() == nc
            && !r.segs.iter().enumerate().any(|(i, s)| {
                let b = sb(s);
                (0..nc).any(|c| i != c && ext[c].map_or(false, |e| pmin(e.1, b[2]) - pmax(e.0, b[0]) > 0.0))
            })
        {
            for (i, s) in r.segs.iter().enumerate() {
                d.push((i, (i, vec![s.clone()])));
            }
            lines.push(d);
            continue;
        }
        for s in &r.segs {
            let (c0, mut c1) = span_of(bounds, s);
            while c1 > c0 && ext[c0].map_or(false, |e| (e.0 - sb(s)[0]).abs() <= 2.0) && ext[c1].map_or(false, |e| sb(s)[2] < e.0) {
                c1 -= 1;
            }
            line_add(&mut d, c0, c1, vec![s.clone()]);
        }
        clip_line(&mut d);
        lines.push(d);
    }
    if nhead == 0 {
        return Some((vec![], 0));
    }
    if nhead == 1 || rows[..nhead].iter().all(|r| r.segs.is_empty()) {
        let mut out = vec![];
        for d in &lines {
            for (c, v) in d {
                out.push(Head { r: 0, c: *c, rs: 1, cs: v.0 - c + 1, segs: v.1.clone() });
            }
        }
        return Some((out, 1));
    }
    let txt = |v: &(usize, Vec<V>)| -> String { v.1.iter().map(|s| s.st("text").to_string()).collect::<Vec<_>>().join(" ") };
    let run_on = |a: &Line, b: &Line| -> bool {
        let ks: Vec<usize> = b.iter().map(|e| e.0).filter(|c| line_get(a, *c).is_some()).collect();
        2 * ks.iter().filter(|&&c| goes_on(&txt(line_get(a, c).unwrap()), &txt(line_get(b, c).unwrap()))).count() >= std::cmp::max(1, ks.len())
    };
    if nc >= 3 && lines.iter().filter(|d| d.len() == nc).count() >= 2 && !lines.windows(2).any(|w| run_on(&w[0], &w[1])) {
        let mut out = vec![];
        for (r, d) in lines.iter().enumerate() {
            for (c, v) in d {
                out.push(Head { r: r as i64, c: *c, rs: 1, cs: v.0 - c + 1, segs: v.1.clone() });
            }
        }
        return Some((out, nhead as i64));
    }
    let last = lines.last().unwrap();
    let single = lines.iter().all(|d| d.iter().all(|(c, v)| v.0 == *c));
    let above: BTreeSet<usize> = lines[..lines.len() - 1].iter().flatten().map(|e| e.0).collect();
    if single && last.iter().all(|e| above.contains(&e.0)) {
        let mut cells: Line = vec![];
        for d in &lines {
            for (c, v) in d {
                line_add(&mut cells, *c, *c, v.1.clone());
            }
        }
        return Some((cells.into_iter().map(|(c, v)| Head { r: 0, c, rs: 1, cs: 1, segs: v.1 }).collect(), 1));
    }
    let allc: BTreeSet<usize> = lines.iter().flatten().map(|e| e.0).collect();
    if (allc.len() as i64) < nc as i64 - 1 && nhead > 3 {
        return None;
    }
    let low: Line = last.iter().filter(|(c, v)| v.0 == *c).cloned().collect();
    if low.len() != last.len() || low.len() < 2 {
        return None;
    }
    let (mut up, mut solo): (Line, Line) = (vec![], vec![]);
    for d in &lines[..lines.len() - 1] {
        for (c, v) in d {
            let t = if (*c..=v.0).any(|k| line_get(&low, k).is_some()) { &mut up } else { &mut solo };
            match t.iter_mut().find(|e| e.0 == *c) {
                Some(e) => e.1 .1.extend(v.1.iter().cloned()),
                None => t.push((*c, (*c, v.1.clone()))),
            }
            if v.0 > *c {
                let t2 = if line_get(&up, *c).is_some() { &mut up } else { &mut solo };
                t2.iter_mut().find(|e| e.0 == *c).unwrap().1 .0 = v.0;
            }
        }
    }
    let mut out: Vec<Head> = solo.iter().map(|(c, v)| Head { r: 0, c: *c, rs: 2, cs: v.0 - c + 1, segs: v.1.clone() }).collect();
    let mut runs: Vec<Vec<usize>> = vec![];
    let mut cur: Vec<usize> = vec![];
    for c in 0..nc {
        if line_get(&low, c).is_some() {
            cur.push(c);
        } else if !cur.is_empty() {
            runs.push(std::mem::take(&mut cur));
        }
    }
    if !cur.is_empty() {
        runs.push(cur);
    }
    for run in runs {
        let mut run = run;
        let mut ks: Vec<usize> = up.iter().map(|e| e.0).filter(|&c| run[0] <= c && c <= *run.last().unwrap()).collect();
        ks.sort();
        if ks.is_empty() {
            for &c in &run {
                out.push(Head { r: 0, c, rs: 2, cs: 1, segs: line_get(&low, c).unwrap().1.clone() });
            }
            continue;
        }
        while !run.is_empty() && run[0] < ks[0] && run.len() > ks.len() && (run.len() - 1) % ks.len() == 0 && run.len() % ks.len() != 0 {
            out.push(Head { r: 0, c: run[0], rs: 2, cs: 1, segs: line_get(&low, run[0]).unwrap().1.clone() });
            run.remove(0);
        }
        let mut parts: Vec<Vec<usize>>;
        if run.len() % ks.len() == 0 {
            let g = run.len() / ks.len();
            parts = (0..ks.len()).map(|i| run[i * g..(i + 1) * g].to_vec()).collect();
        } else {
            let ctr: Vec<f64> = ks
                .iter()
                .map(|&k| {
                    let v = &line_get(&up, k).unwrap().1;
                    v.iter().map(cx_of).sum::<f64>() / v.len() as f64
                })
                .collect();
            parts = vec![vec![]; ks.len()];
            for &c in &run {
                let m = (bounds[c].0 + bounds[c].1) / 2.0;
                let mut bi = 0;
                for i in 1..ks.len() {
                    if (ctr[i] - m).abs() < (ctr[bi] - m).abs() {
                        bi = i;
                    }
                }
                parts[bi].push(c);
            }
        }
        if parts.iter().any(|p| p.is_empty()) || parts.iter().zip(&ks).any(|(p, &k)| !(p[0] <= k && k <= *p.last().unwrap())) {
            return None;
        }
        for (p, &k) in parts.iter().zip(&ks) {
            out.push(Head { r: 0, c: p[0], rs: 1, cs: p.len(), segs: line_get(&up, k).unwrap().1.clone() });
            for &c in p {
                out.push(Head { r: 1, c, rs: 1, cs: 1, segs: line_get(&low, c).unwrap().1.clone() });
            }
        }
    }
    Some((out, 2))
}

type Item = (f64, BTreeMap<usize, (usize, Vec<V>)>);
fn span_labels(items: &[Item], c: usize, pitch: f64) -> Option<Vec<(usize, usize, Vec<V>)>> {
    let others = |i: usize| items[i].1.keys().any(|k| *k != c);
    let rows: Vec<usize> = (0..items.len()).filter(|&i| others(i)).collect();
    let labs: Vec<usize> = (0..items.len()).filter(|&i| items[i].1.contains_key(&c)).collect();
    if rows.is_empty() || labs.is_empty() || labs.len() >= rows.len() {
        return None;
    }
    let only = labs.iter().any(|&i| !others(i));
    if !only && rows[0] == labs[0] {
        return None;
    }
    let mut out = vec![];
    let mut s = 0;
    for &li in &labs {
        if s >= rows.len() {
            return None;
        }
        let (y0, yl) = (items[rows[s]].0, items[li].0);
        let want = 2.0 * yl - y0;
        let mut e = s;
        for k in s..rows.len() {
            if (items[rows[k]].0 - want).abs() < (items[rows[e]].0 - want).abs() {
                e = k;
            }
        }
        if (items[rows[e]].0 - want).abs() > 0.35 * pitch || yl < y0 - 0.35 * pitch {
            return None;
        }
        if (s..=e).any(|k| rows[k] != li && items[rows[k]].1.contains_key(&c)) {
            return None;
        }
        out.push((s, e - s + 1, items[li].1[&c].1.clone()));
        s = e + 1;
    }
    if s == rows.len() { Some(out) } else { None }
}

pub fn many_rows(rows: &[SRow], bands: &[(f64, f64)], bounds: &[(f64, f64)], sz: f64, texts: bool) -> bool {
    let mut right: HashMap<usize, f64> = HashMap::new();
    for s in rows.iter().flat_map(|r| r.segs.iter()) {
        let (c0, c1) = span_of(bounds, s);
        if c0 == c1 {
            let e = right.entry(c0).or_insert(0.0);
            *e = pmax(*e, sb(s)[2]);
        }
    }
    let mut lines: Vec<(usize, Vec<(usize, Option<V>, V)>)> = vec![];
    for (k, (b0, b1)) in bands.iter().enumerate() {
        let mut prev: HashMap<usize, V> = HashMap::new();
        for r in rows {
            let y = mid(&r.bbox);
            if *b0 <= y && y <= *b1 {
                let mut first: Vec<(usize, Option<V>, V)> = vec![];
                for s in &r.segs {
                    let c = span_of(bounds, s).0;
                    if !first.iter().any(|e| e.0 == c) {
                        first.push((c, prev.get(&c).cloned(), s.clone()));
                    }
                    prev.insert(c, s.clone());
                }
                lines.push((k, first));
            }
        }
    }
    let mut p0 = f64::INFINITY;
    for (_, p, s) in lines.iter().flat_map(|l| l.1.iter()) {
        if let Some(p) = p {
            let d = sb(s)[1] - sb(p)[1];
            if d >= 0.8 * sz {
                p0 = pmin(p0, d);
            }
        }
    }
    let p0 = if p0.is_finite() { p0 } else { 0.0 };
    let (mut strong, mut grouped, mut new) = (0, 0, vec![0; bands.len()]);
    let titled: Vec<bool> = (0..bands.len()).map(|b| lines.iter().find(|l| l.0 == b).map_or(false, |l| l.1.len() == 1 && l.1[0].0 == 0)).collect();
    for (k, first) in &lines {
        let (mut n, mut fig, mut txt, mut own, mut low) = (0, false, false, 0, 0);
        for (c, p, s) in first {
            let Some(p) = p else { continue };
            let (pt, t) = (p.st("text"), s.st("text"));
            let two = numtxt(&t) && numtxt(&pt);
            let far = sb(s)[1] - sb(p)[1] > 1.3 * p0;
            let on = goes_on(&pt, &t);
            if on {
                low += 1;
            } else {
                own += 1;
            }
            if far || (!on && (two || !wraps(p, s, right.get(c).copied().unwrap_or(sb(p)[2]), sz))) {
                n += 1;
                fig = fig || two;
                txt = txt || !two;
            }
        }
        let lead = first.iter().any(|e| e.0 == 0) && first.len() + 1 >= bounds.len();
        let opens = lead && (n >= 2 || (own >= 2 && low <= 1));
        new[*k] += opens as i32;
        grouped += (opens && titled[*k]) as i32;
        strong += (n >= 3 && fig && txt && lead) as i32;
    }
    if texts && (strong >= 2 || grouped >= 3 || new.iter().any(|&v| v >= 3)) {
        return true;
    }
    bands.iter().any(|(b0, b1)| {
        let xs: Vec<f64> = rows.iter().filter(|r| { let y = mid(&r.bbox); *b0 <= y && y <= *b1 }).flat_map(|r| r.segs.iter()).filter(|s| numtxt(&s.st("text"))).map(|s| sb(s)[2]).collect();
        xs.iter().any(|x| xs.iter().filter(|y| (**y - x).abs() <= 2.0).count() >= 3)
    })
}
pub struct GridT {
    pub t: V,
    pub nh: i64,
}
pub fn grid_table(cx: &Ctx, rows: &[SRow], bounds: &[(f64, f64)], sz: f64, nhead: usize, kind: &str, rules: &[f64]) -> Option<GridT> {
    let n0 = bounds.len();
    let mut bounds = merge_split_cols(rows, bounds);
    if nhead > 0 {
        bounds = merge_loose_cols(rows, nhead, bounds, sz);
    }
    let nc = bounds.len();
    let mut changed = nc != n0;
    let nhead = first_figures(rows, nhead);
    if nc < 2 || rows.len() < 3 || nhead >= rows.len() {
        return None;
    }
    let mut rows: Vec<SRow> = rows.to_vec();
    let r2 = split_at_bounds(cx, &rows, &bounds);
    if r2.iter().map(|r| r.segs.len()).sum::<usize>() != rows.iter().map(|r| r.segs.len()).sum::<usize>() {
        rows = r2;
        changed = true;
    }
    let body = &rows[nhead..];
    let l: Vec<Line> = body
        .iter()
        .map(|r| {
            let mut d: Line = vec![];
            for s in &r.segs {
                let (c0, c1) = span_of(&bounds, s);
                line_add(&mut d, c0, c1, vec![s.clone()]);
            }
            clip_line(&mut d);
            d
        })
        .collect();
    let bycol: Vec<Vec<usize>> = (0..nc).map(|c| (0..l.len()).filter(|&i| line_get(&l[i], c).is_some()).collect()).collect();
    let segs_at = |i: usize, c: usize| -> &Vec<V> { &line_get(&l[i], c).unwrap().1 };
    let numc: Vec<bool> = (0..nc)
        .map(|c| {
            let ix = &bycol[c];
            ix.len() >= 2 && ix.iter().filter(|&&i| segs_at(i, c).iter().all(|s| numtxt(&s.st("text")))).count() as f64 >= 0.6 * ix.len() as f64
        })
        .collect();
    let right: Vec<f64> = (0..nc)
        .map(|c| {
            let (mut m, mut m2): (Option<f64>, Option<f64>) = (None, None);
            for &i in &bycol[c] {
                let e = line_get(&l[i], c).unwrap();
                for s in &e.1 {
                    let x = sb(s)[2];
                    if span_of(&bounds, s).1 == c {
                        m = Some(m.map_or(x, |a| pmax(a, x)));
                    }
                    if e.0 == c {
                        m2 = Some(m2.map_or(x, |a| pmax(a, x)));
                    }
                }
            }
            m.or(m2).unwrap_or(0.0)
        })
        .collect();
    let wide: Vec<f64> = (0..nc).map(|c| fmax(bycol[c].iter().filter(|&&i| line_get(&l[i], c).unwrap().0 > c).flat_map(|&i| segs_at(i, c).iter()).map(|s| sb(s)[2]))).collect();
    let top = |i: usize, c: usize| segs_at(i, c).iter().map(|s| sb(s)[1]).fold(f64::INFINITY, pmin);
    let mut pit: Vec<f64> = vec![];
    for c in 0..nc {
        for w in bycol[c].windows(2) {
            let p = top(w[1], c) - top(w[0], c);
            if p >= 0.8 * sz {
                pit.push(p);
            }
        }
    }
    let p0 = if pit.is_empty() { 0.0 } else { pit.iter().cloned().fold(f64::INFINITY, pmin) };
    let tight = pmin(1.12 * p0, 1.75 * sz);
    let flat = (0..l.len().saturating_sub(1))
        .filter(|&i| (0..nc).any(|c| numc[c] && line_get(&l[i], c).is_some() && line_get(&l[i + 1], c).is_some() && { let d = top(i + 1, c) - top(i, c); 0.0 < d && d <= tight }))
        .count()
        >= 2;
    let reads = |i: usize, j: usize, c: usize| goes_on(&segs_at(i, c).last().unwrap().st("text"), &segs_at(j, c)[0].st("text"));
    let opens_row = |j: usize| -> bool {
        let cs: Vec<usize> = l[j].iter().map(|e| e.0).filter(|&c| line_get(&l[j - 1], c).is_some()).collect();
        let low = cs.iter().filter(|&&c| reads(j - 1, j, c)).count();
        line_get(&l[j], 0).is_some() && l[j].len() + 1 >= nc && cs.len() - low >= 2 && low <= 1 && cs.iter().any(|&c| { let d = top(j, c) - top(j - 1, c); 0.0 < d && d <= tight })
    };
    let plain = !flat && nc >= 3 && (1..l.len()).filter(|&j| opens_row(j)).count() >= 3;
    let cont = |i: usize, j: usize, c: usize| -> bool {
        if rules.iter().any(|&y| mid(&body[i].bbox) < y && y < mid(&body[j].bbox)) {
            return false;
        }
        let (a, b) = (line_get(&l[i], c).unwrap(), line_get(&l[j], c).unwrap());
        if flat && !goes_on(&a.1.last().unwrap().st("text"), &b.1[0].st("text")) {
            return false;
        }
        let d = top(j, c) - top(i, c);
        let over = a.0 == b.0 && a.0 > c && l[i].len() == 1 && l[j].len() == 1;
        if !over && numc[c] && !open_re(&a.1.last().unwrap().st("text")) {
            return false;
        }
        if !(0.8 * sz <= d && d <= tight) || (!over && (a.0 != c || b.0 != c)) {
            return false;
        }
        let mut am = &a.1[0];
        for s in &a.1 {
            if sb(s)[2] > sb(am)[2] {
                am = s;
            }
        }
        let mut bm = &b.1[0];
        for s in &b.1 {
            if sb(s)[0] < sb(bm)[0] {
                bm = s;
            }
        }
        wraps(am, bm, if over { wide[c] } else { right[c] }, sz)
    };
    let anch: Vec<bool> = l.iter().map(|d| d.iter().any(|(c, _)| numc[*c])).collect();
    let tcol = (0..nc).find(|&c| !numc[c] && !bycol[c].is_empty());
    let topal = tcol.map_or(false, |tc| anch[0] && (0..l.len()).all(|i| !anch[i] || line_get(&l[i], tc).is_some()));
    let opens: Vec<bool> = (0..l.len())
        .map(|i| tcol.map_or(false, |tc| line_get(&l[i], tc).map_or(false, |e| !(l[i].len() == 1 && e.0 > tc)) && !(i > 0 && line_get(&l[i - 1], tc).is_some() && cont(i - 1, i, tc))))
        .collect();
    let no = opens.iter().filter(|x| **x).count();
    let full = tcol.is_some() && nc >= 3 && no >= 3 && (0..l.len()).filter(|&i| opens[i] && l[i].len() + 1 >= nc).count() as f64 >= 0.8 * no as f64;
    let linked = |i: usize, j: usize, c: usize| -> bool { !(topal && anch[j]) && !(full && opens[j]) && l[i].iter().all(|(k, _)| line_get(&l[j], *k).is_none() || cont(i, j, *k)) && cont(i, j, c) };
    let padded = !flat && !plain && p0 <= 1.75 * sz && pit.iter().any(|&p| p > 1.18 * p0);
    let mut groups: Option<Vec<BTreeMap<usize, (usize, Vec<V>)>>> = None;
    if padded {
        let mut blocks: Vec<(usize, Vec<V>, usize)> = vec![];
        for c in 0..nc {
            let ix = &bycol[c];
            for (q, &i) in ix.iter().enumerate() {
                if q > 0 && linked(ix[q - 1], i, c) {
                    blocks.last_mut().unwrap().1.extend(segs_at(i, c).iter().cloned());
                } else {
                    blocks.push((c, segs_at(i, c).clone(), line_get(&l[i], c).unwrap().0));
                }
            }
        }
        let bb: Vec<Bb> = blocks.iter().map(|b| union_all(&b.1.iter().map(sb).collect::<Vec<_>>()).unwrap()).collect();
        let near = |a: usize, b: usize| v_overlap(&bb[a], &bb[b]) > 0.3 * pmin(bb[a][3] - bb[a][1], bb[b][3] - bb[b][1]);
        let nb = blocks.len();
        let adj: Vec<Vec<usize>> = (0..nb).map(|i| (0..nb).filter(|&k| blocks[k].0 != blocks[i].0 && near(i, k)).collect()).collect();
        let mut spans: HashSet<usize> = HashSet::new();
        for i in 0..nb {
            let mut seen: HashMap<usize, usize> = HashMap::new();
            for &k in &adj[i] {
                *seen.entry(blocks[k].0).or_insert(0) += 1;
            }
            if seen.values().any(|&v| v >= 2) {
                spans.insert(i);
            }
        }
        let mut comp: Vec<i64> = vec![-1; nb];
        let mut k = 0;
        for i in 0..nb {
            if comp[i] >= 0 {
                continue;
            }
            let mut st_ = vec![i];
            comp[i] = k;
            while let Some(a) = st_.pop() {
                if spans.contains(&a) {
                    continue;
                }
                for &b in &adj[a] {
                    if comp[b] < 0 && !spans.contains(&b) {
                        comp[b] = k;
                        st_.push(b);
                    }
                }
            }
            k += 1;
        }
        let mut g: Vec<BTreeMap<usize, (usize, Vec<V>)>> = vec![BTreeMap::new(); k as usize];
        let mut ok = true;
        for i in 0..nb {
            let d = &mut g[comp[i] as usize];
            if d.contains_key(&blocks[i].0) {
                ok = false;
            }
            d.entry(blocks[i].0).or_insert((blocks[i].2, vec![])).1.extend(blocks[i].1.iter().cloned());
        }
        if ok {
            groups = Some(g);
        }
    }
    if groups.is_none() && !plain && kind == "rules" && !rules.is_empty() && centred_row(&l, nc, sz, &right) {
        let mut g: BTreeMap<usize, (usize, Vec<V>)> = BTreeMap::new();
        for c in 0..nc {
            let w = bycol[c].iter().map(|&i| line_get(&l[i], c).unwrap().0).max().unwrap();
            g.insert(c, (w, bycol[c].iter().flat_map(|&i| segs_at(i, c).iter().cloned()).collect()));
        }
        groups = Some(vec![g]);
    }
    let groups = match groups {
        Some(g) => g,
        None => {
            let mut g: Vec<BTreeMap<usize, (usize, Vec<V>)>> = vec![];
            for (i, d) in l.iter().enumerate() {
                let go = !g.is_empty()
                    && i > 0
                    && (d.len() as f64 <= nc as f64 / 2.0 || (line_get(d, 0).is_none() && d.len() < nc))
                    && d.iter().all(|(c, _)| line_get(&l[i - 1], *c).is_some() && cont(i - 1, i, *c))
                    && (!plain || 2 * d.iter().filter(|(c, _)| reads(i - 1, i, *c)).count() >= d.len())
                    && !d.iter().any(|(c, v)| v.1.iter().any(|s| numtxt(&s.st("text")) && !open_re(&segs_at(i - 1, *c).last().unwrap().st("text"))));
                if go && d.iter().all(|(c, _)| g.last().unwrap().contains_key(c)) {
                    for (c, v) in d {
                        g.last_mut().unwrap().get_mut(c).unwrap().1.extend(v.1.iter().cloned());
                    }
                } else {
                    g.push(d.iter().map(|(c, v)| (*c, (v.0, v.1.clone()))).collect());
                }
            }
            g
        }
    };
    let mut items: Vec<Item> = groups
        .into_iter()
        .map(|d| {
            let u = union_all(&d.values().flat_map(|v| v.1.iter().map(sb)).collect::<Vec<_>>()).unwrap();
            (mid(&u), d)
        })
        .collect();
    items.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());
    if items.len() != l.len() {
        changed = true;
    }
    if kind == "rules" && !rules.is_empty() && nc >= 3 {
        let only0 = |x: &Item| x.1.len() == 1 && x.1.contains_key(&0);
        let lone: Vec<usize> = (0..items.len().saturating_sub(1)).filter(|&q| only0(&items[q]) && items[q + 1].1.len() + 1 >= nc && items[q + 1].1.contains_key(&0)).collect();
        if lone.iter().any(|&q| q == 0 || rules.iter().any(|&r| items[q - 1].0 < r && r < items[q].0)) {
            for q in lone {
                let e = items[q].1.get_mut(&0).unwrap();
                changed = changed || e.0 < nc - 1;
                e.0 = nc - 1;
            }
        }
    }
    let ys: Vec<f64> = items.iter().filter(|x| x.1.len() >= 2).map(|x| x.0).collect();
    let mut pitch = med_f(&ys.windows(2).map(|w| w[1] - w[0]).collect::<Vec<_>>(), 0.0);
    if pitch == 0.0 {
        pitch = 1.5 * sz;
    }
    let mut placed: Option<(usize, Vec<(usize, usize, Vec<V>)>)> = None;
    for c in 0..nc - 1 {
        if let Some(sl) = span_labels(&items, c, pitch) {
            if sl.iter().any(|x| x.1 > 1) {
                placed = Some((c, sl));
                break;
            }
        }
    }
    let (head, nh) = head_rows(&rows, nhead, nc, &bounds)?;
    if nh != nhead as i64 || head.iter().any(|h| h.rs > 1 || h.cs > 1 || span_of(&bounds, &h.segs[0]).0 != h.c) {
        changed = true;
    }
    let mut keep: Vec<Item> = items.clone();
    if let Some((c, _)) = &placed {
        keep.retain(|x| x.1.keys().any(|k| k != c));
        changed = true;
    }
    if !changed {
        return None;
    }
    let mut cells: Vec<V> = vec![];
    let mut occ: HashSet<(i64, usize)> = HashSet::new();
    let mut put = |r: i64, c: usize, rs: i64, cs: usize, segs: &[V]| -> bool {
        let mut cs = std::cmp::min(cs, nc - c);
        while cs > 1 && (r..r + rs).any(|q| occ.contains(&(q, c + cs - 1))) {
            cs -= 1;
        }
        if (r..r + rs).any(|q| (c..c + cs).any(|k| occ.contains(&(q, k)))) {
            return false;
        }
        for q in r..r + rs {
            for k in c..c + cs {
                occ.insert((q, k));
            }
        }
        let mut ls = segs.to_vec();
        ls.sort_by(|a, b| (round0(sb(a)[1]), sb(a)[0]).partial_cmp(&(round0(sb(b)[1]), sb(b)[0])).unwrap());
        cells.push(dd(vec![
            ("r", it(r)),
            ("c", it(c as i64)),
            ("rs", it(rs)),
            ("cs", it(cs as i64)),
            ("bbox", bbt(union_all(&ls.iter().map(sb).collect::<Vec<_>>()).unwrap())),
            ("paras", lst(vec![lst(ls.iter().map(line_).collect())])),
        ]));
        true
    };
    let mut ok = head.iter().all(|h| put(h.r, h.c, h.rs, h.cs, &h.segs));
    if let Some((c, sl)) = &placed {
        ok = ok && sl.iter().all(|(s, k, v)| put(nh + *s as i64, *c, *k as i64, 1, v));
    }
    for (r, (_, d)) in keep.iter().enumerate() {
        for (c, v) in d {
            if placed.as_ref().map_or(false, |p| p.0 == *c) {
                continue;
            }
            ok = ok && put(nh + r as i64, *c, 1, v.0 - c + 1, &v.1);
        }
    }
    if !ok {
        return None;
    }
    let nr = nh + keep.len() as i64;
    let mut ysr: HashMap<i64, Bb> = HashMap::new();
    for c in &cells {
        if gi(c, "rs") == 1 {
            let b = c.bx("bbox");
            let r = gi(c, "r");
            let u = match ysr.get(&r) {
                Some(o) => union_all(&[*o, b]).unwrap(),
                None => b,
            };
            ysr.insert(r, u);
        }
    }
    for r in 0..nr {
        let yb = ysr.get(&r).copied().unwrap_or([0.0, rows[0].bbox[1], 0.0, rows[0].bbox[3]]);
        for k in 0..nc {
            if !occ.contains(&(r, k)) {
                cells.push(dd(vec![
                    ("r", it(r)),
                    ("c", it(k as i64)),
                    ("rs", it(1)),
                    ("cs", it(1)),
                    ("bbox", bbt([bounds[k].0, yb[1], bounds[k].1, yb[3]])),
                    ("paras", lst(vec![])),
                    ("hole", V::Bool(true)),
                ]));
            }
        }
    }
    cells.sort_by_key(|c| (gi(c, "r"), gi(c, "c")));
    let bb = union_all(&rows.iter().flat_map(|r| r.segs.iter().map(sb)).collect::<Vec<_>>()).unwrap();
    let t = dd(vec![("bbox", bbt(bb)), ("cells", lst(cells)), ("nrows", it(nr)), ("ncols", it(nc as i64)), ("kind", st(kind))]);
    Some(GridT { t, nh })
}
pub fn set_header(t: &V, nh: i64) {
    for c in t.gl("cells") {
        c.setk("header", V::Bool(gi(&c, "r") < nh));
    }
}
pub fn bold_head(rows: &[SRow]) -> usize {
    let bold = |r: &SRow| r.segs.iter().all(|s| wgt(s) >= 600.0);
    let mut n = 0;
    for r in rows.iter().take(3) {
        if !bold(r) {
            break;
        }
        n += 1;
    }
    if n == 0 || n >= rows.len() || rows[n..].iter().all(bold) { 0 } else { n }
}
pub fn title_line(s: &V, body_size: f64) -> bool {
    let t = s.st("text");
    if is_caption_text(&t) {
        return true;
    }
    matches!(numbering_kind(&t), Some("part") | Some("chapter") | Some("section") | Some("article") | Some("roman") | Some("d1") | Some("d2") | Some("d3"))
        && (wgt(s) >= 600.0 || s.f("size") >= 1.12 * body_size)
        && gi(s, "nchar") <= 60
}
fn aligned(o: &Bb, b: &Bb) -> bool {
    (o[0] - b[0]).abs() <= 2.0 || (o[2] - b[2]).abs() <= 2.0 || ((o[0] + o[2]) - (b[0] + b[2])).abs() <= 4.0
}
fn fmin(it: impl Iterator<Item = f64>) -> f64 {
    it.fold(f64::INFINITY, pmin)
}
fn fmax(it: impl Iterator<Item = f64>) -> f64 {
    it.fold(f64::NEG_INFINITY, pmax)
}
pub fn label_line_above(g: Vec<Bb>, segs: &[V], used: &HashSet<usize>) -> Vec<Bb> {
    let (x0, x1, top, bot) = (fmin(g.iter().map(|b| b[0])), fmax(g.iter().map(|b| b[2])), g[0][1], g[g.len() - 1][1]);
    let ab: Vec<&V> = segs
        .iter()
        .filter(|s| {
            let b = sb(s);
            !used.contains(&pid(s)) && b[0] >= x0 - 2.0 && b[2] <= x1 + 2.0 && b[3] <= top + 1.0 && b[1] >= top - 2.2 * s.f("size") && !s.tr("rotated")
        })
        .collect();
    if ab.len() < 2 || fmax(ab.iter().map(|s| sb(s)[1])) - fmin(ab.iter().map(|s| sb(s)[1])) > 0.5 * ab[0].f("size") {
        return g;
    }
    if ab.iter().any(|s| {
        let t = s.st("text");
        is_caption_text(&t) || lstrip(&t).chars().next().map_or(true, |c| "(<[※".contains(c))
    }) {
        return g;
    }
    let low: Vec<Bb> = segs
        .iter()
        .filter(|s| {
            let b = sb(s);
            !used.contains(&pid(s)) && b[0] >= x0 - 2.0 && b[2] <= x1 + 2.0 && top - 1.0 <= b[1] && b[3] <= bot + 1.0
        })
        .map(sb)
        .collect();
    for s in &ab {
        let b = sb(s);
        if low.iter().filter(|o| aligned(o, &b)).count() < 2 {
            return g;
        }
    }
    let y = fmin(ab.iter().map(|s| sb(s)[1])) - 0.5;
    let mut out = vec![[x0, y, x1, y]];
    out.extend(g);
    out
}
pub fn rows_below(g: Vec<Bb>, segs: &[V], used: &HashSet<usize>) -> Vec<Bb> {
    let (x0, x1, top, bot) = (fmin(g.iter().map(|b| b[0])), fmax(g.iter().map(|b| b[2])), g[0][1], g[g.len() - 1][1]);
    let head: Vec<Bb> = segs
        .iter()
        .filter(|s| {
            let b = sb(s);
            !used.contains(&pid(s)) && b[0] >= x0 - 2.0 && b[2] <= x1 + 2.0 && b[1] >= top - 1.0 && b[3] <= bot + 1.0
        })
        .map(sb)
        .collect();
    let low: Vec<V> = segs.iter().filter(|s| sb(s)[1] >= bot - 1.0 && h_overlap(&sb(s), &[x0, 0.0, x1, 0.0]) > 0.0 && !s.tr("rotated")).cloned().collect();
    if head.len() < 2 || low.is_empty() {
        return g;
    }
    let mut y = bot;
    let mut n = 0;
    let ins: Vec<V> = segs.iter().filter(|s| { let b = sb(s); !used.contains(&pid(s)) && b[0] >= x0 - 2.0 && b[2] <= x1 + 2.0 }).cloned().collect();
    let lone: Vec<usize> = g
        .windows(2)
        .map(|w| {
            let q: Vec<V> = ins.iter().filter(|s| { let m = mid(&sb(s)); w[0][1] - 1.0 <= m && m <= w[1][1] }).cloned().collect();
            seg_rows(&q).iter().filter(|r| r.segs.len() >= 2).count()
        })
        .collect();
    let every = super::xmain::hcx("pdfheadband") && g.len() >= 4 && lone.iter().filter(|&&k| k == 1).count() as f64 >= 0.8 * lone.len() as f64;
    let left = fmin(head.iter().map(|b| b[0]));
    for r in seg_rows(&low) {
        let lh = pmax(4.0, r.bbox[3] - r.bbox[1]);
        if r.bbox[1] - y > (if n == 0 { 2.5 } else { 1.6 }) * lh {
            break;
        }
        if every && n > 0 {
            let x = sb(&r.segs[0])[0];
            if r.segs.len() > 1 || x <= left + 2.0 || !head.iter().any(|o| (o[0] - x).abs() <= 2.0) {
                break;
            }
            y = r.bbox[3];
            continue;
        }
        if r.segs.len() < 2 || r.segs.iter().any(|s| sb(s)[0] < x0 - 2.0 || sb(s)[2] > x1 + 2.0) {
            return g;
        }
        if fmax(r.segs.iter().map(|s| s.f("size"))) - fmin(r.segs.iter().map(|s| s.f("size"))) > 0.8 {
            return g;
        }
        for s in &r.segs {
            let b = sb(s);
            if !numtxt(&s.st("text")) && !head.iter().any(|o| aligned(o, &b)) {
                return g;
            }
        }
        n += 1;
        y = r.bbox[3];
    }
    if n > 0 {
        let mut g = g;
        g.push([x0, y + 0.5, x1, y + 0.5]);
        return g;
    }
    g
}
pub fn side_column(t: &V, segs: &[V]) -> HashSet<usize> {
    let no = HashSet::new();
    let [x0, mut y0, x1, y1] = t.bx("bbox");
    let (nr, nc) = (gi(t, "nrows"), gi(t, "ncols"));
    if nr < 3 || nc < 2 || t.tr("nested") {
        return no;
    }
    let cells = t.gl("cells");
    let mut band: BTreeMap<i64, (f64, f64)> = BTreeMap::new();
    let mut first: BTreeMap<i64, Vec<f64>> = BTreeMap::new();
    let mut left: BTreeMap<i64, Vec<f64>> = BTreeMap::new();
    let mut ord: Vec<i64> = vec![];
    for c in &cells {
        let ls: Vec<V> = c.get("paras").map_or(vec![], |p| p.seq().iter().flat_map(|x| x.seq()).collect());
        let (r, b) = (gi(c, "r"), c.bx("bbox"));
        if gi(c, "rs") == 1 {
            if !band.contains_key(&r) {
                ord.push(r);
            }
            let e = band.entry(r).or_insert((b[1], b[3]));
            *e = (pmin(e.0, b[1]), pmax(e.1, b[3]));
            if !ls.is_empty() {
                first.entry(r).or_default().push(fmin(ls.iter().map(|l| sb(l)[1])));
            }
        }
        if gi(c, "cs") == 1 && !ls.is_empty() {
            left.entry(gi(c, "c")).or_default().push(fmin(ls.iter().map(|l| sb(l)[0])));
        }
    }
    let side: Vec<V> = segs.iter().filter(|s| { let b = sb(s); let m = mid(&b); b[2] <= x0 + 2.0 && y0 - 1.0 <= m && m <= y1 + 1.0 && !s.tr("rotated") }).cloned().collect();
    if (side.len() as i64) < nr - 1 || side.is_empty() || (band.len() as i64) < nr {
        return no;
    }
    let sx = median(&side.iter().map(|s| sb(s)[0]).collect::<Vec<_>>(), 0.0);
    let mut rows: BTreeMap<i64, Vec<V>> = BTreeMap::new();
    for s in &side {
        let m = mid(&sb(s));
        let r = ord.iter().find(|r| band[r].0 - 1.0 <= m && m <= band[r].1 + 1.0);
        match r {
            Some(r) if (sb(s)[0] - sx).abs() <= 2.0 && list_marker(&s.st("text")).is_none() => rows.entry(*r).or_default().push(s.clone()),
            _ => return no,
        }
    }
    if (rows.len() as i64) < nr - 1 || rows.iter().any(|(r, v)| first.get(r).map_or(false, |f| { let y = fmin(v.iter().map(|s| sb(s)[1])); fmin(f.iter().map(|q| (y - q).abs())) > 0.4 * v[0].f("size") })) {
        return no;
    }
    let mut cx: Vec<(i64, f64)> = vec![];
    let mut seen: Vec<i64> = vec![];
    for c in &cells {
        let k = gi(c, "c");
        if left.contains_key(&k) && gi(c, "cs") == 1 && !seen.contains(&k) && c.get("paras").map_or(false, |p| p.seq().iter().any(|x| !x.seq().is_empty())) {
            seen.push(k);
            cx.push((k + 1, median(&left[&k], 0.0)));
        }
    }
    cx.push((0, sx));
    let sz = side[0].f("size");
    let mut head: BTreeMap<i64, V> = BTreeMap::new();
    for s in segs {
        let b = sb(s);
        if !(y0 - 2.2 * sz <= b[1] && b[3] <= y0 + 1.0 && b[0] >= sx - 2.0 && b[2] <= x1 + 2.0) {
            continue;
        }
        match cx.iter().find(|(_, x)| (x - b[0]).abs() <= 2.5) {
            Some((k, _)) if !head.contains_key(k) => {
                head.insert(*k, s.clone());
            }
            _ => {
                head.clear();
                break;
            }
        }
    }
    if (head.len() as i64) < std::cmp::max(2, nc) || !head.contains_key(&0) {
        head.clear();
    }
    let d = if head.is_empty() { 0 } else { 1 };
    let edge = pmin(sx, x0) - 2.0;
    let mut ivs: BTreeMap<i64, (f64, f64)> = BTreeMap::new();
    ivs.insert(0, (edge, x0));
    for c in &cells {
        if gi(c, "cs") == 1 {
            let b = c.bx("bbox");
            ivs.insert(gi(c, "c") + 1, (b[0], b[2]));
        }
    }
    let mut out: Vec<V> = cells
        .iter()
        .map(|c| {
            let n = c.copy();
            n.setk("r", V::Int(gi(c, "r") + d));
            n.setk("c", V::Int(gi(c, "c") + 1));
            n
        })
        .collect();
    for r in 0..nr {
        let mut v = rows.get(&r).cloned().unwrap_or_default();
        v.sort_by(|a, b| sb(a)[1].partial_cmp(&sb(b)[1]).unwrap());
        out.push(dd(vec![
            ("r", V::Int(r + d)),
            ("c", V::Int(0)),
            ("rs", V::Int(1)),
            ("cs", V::Int(1)),
            ("bbox", bbt([edge, band[&r].0, x0, band[&r].1])),
            ("paras", if v.is_empty() { lst(vec![]) } else { lst(vec![lst(v.iter().map(line_nc).collect())]) }),
        ]));
    }
    if d == 1 {
        let hy = fmin(head.values().map(|s| sb(s)[1]));
        for k in 0..=nc {
            let (a, b) = ivs.get(&k).copied().unwrap_or((x0, x1));
            out.push(dd(vec![
                ("r", V::Int(0)),
                ("c", V::Int(k)),
                ("rs", V::Int(1)),
                ("cs", V::Int(1)),
                ("bbox", bbt([a, hy, b, y0])),
                ("paras", head.get(&k).map_or(lst(vec![]), |s| lst(vec![lst(vec![line_nc(s)])]))),
            ]));
        }
        for c in &out {
            c.setk("header", V::Bool(gi(c, "r") == 0));
        }
        y0 = hy;
    }
    out.sort_by_key(|c| (gi(c, "r"), gi(c, "c")));
    t.setk("cells", lst(out));
    t.setk("nrows", V::Int(nr + d));
    t.setk("ncols", V::Int(nc + 1));
    t.setk("bbox", bbt([edge, y0, x1, y1]));
    rows.values().flatten().chain(head.values()).map(pid).collect()
}
fn plain_head(rows: &[SRow], i: usize) -> bool {
    let hs = &rows[i].segs;
    if hs.iter().any(|s| gi(s, "nchar") > 12 || pyre::is_search(r"[.。]\s*$", &s.st("text")) || list_marker(&s.st("text")).is_some())
        || (i > 0 && sb(&rows[i - 1].segs[0])[0] == sb(&hs[0])[0] && rows[i - 1].segs.len() >= 2) {
        return false;
    }
    let xs: Vec<f64> = hs.iter().map(|s| sb(s)[0]).collect();
    let (mut keyed, mut wrap, mut prev) = (0, 0, rows[i].bbox[3]);
    if xs.windows(2).any(|w| w[1] - w[0] < 3.0 * hs[0].f("size")) {
        return false;
    }
    for r in &rows[i + 1..] {
        let lh = pmax(4.0, r.bbox[3] - r.bbox[1]);
        if r.bbox[1] - prev > 1.8 * lh {
            break;
        }
        let ks: Vec<Option<usize>> = r.segs.iter().map(|s| xs.iter().position(|x| (sb(s)[0] - x).abs() <= 2.0)).collect();
        if ks.iter().any(|k| k.is_none()) || ks.iter().zip(&r.segs).any(|(k, s)| k.unwrap() + 1 < xs.len() && sb(s)[2] > xs[k.unwrap() + 1] + 60.0) {
            break;
        }
        if ks[0] == Some(0) {
            if gi(&r.segs[0], "nchar") > 20 || ks.len() < 2 {
                break;
            }
            keyed += 1;
        } else {
            wrap += 1;
        }
        prev = r.bbox[3];
    }
    keyed >= 3 && wrap >= 1
}
pub fn head_bands(objs: &[Obj], edges_h: &[Edge], segs: &[V], tables: &[Bb], body_size: f64, bold: bool) -> Vec<V> {
    let mut out: Vec<(Bb, &str)> = vec![];
    let free = |b: &Bb, out: &Vec<(Bb, &str)>| -> bool { !tables.iter().any(|t| inter_area(b, t) > 0.2 * pmax(1.0, area(b))) && !out.iter().any(|o| inter_area(b, &o.0) > 0.5 * area(b)) };
    let mut rects: Vec<Bb> = objs
        .iter()
        .filter(|o| o.kind == 0 && o.fill && !o.white && 0.8 * body_size <= o.b[3] - o.b[1] && o.b[3] - o.b[1] <= 5.0 * body_size && o.b[2] - o.b[0] >= 1.5 * body_size)
        .map(|o| [roundn(o.b[0], 1), roundn(o.b[1], 1), roundn(o.b[2], 1), roundn(o.b[3], 1)])
        .collect();
    rects.sort_by(|a, b| round0(a[1]).cmp(&round0(b[1])).then(a.partial_cmp(b).unwrap()));
    rects.dedup();
    let mut grp: Vec<Vec<Bb>> = vec![];
    for b in rects {
        if let Some(g) = grp.last_mut() {
            let l = g[g.len() - 1];
            if (b[1] - l[1]).abs() <= 1.5 && (b[3] - l[3]).abs() <= 1.5 && -1.5 <= b[0] - l[2] && b[0] - l[2] <= 3.0 {
                g.push(b);
                continue;
            }
        }
        grp.push(vec![b]);
    }
    for g in &grp {
        let u = union_all(g).unwrap();
        if g.len() >= 2 && free(&u, &out) {
            out.push((u, "cells"));
        }
    }
    let rows = seg_rows(&segs.iter().filter(|s| !s.tr("rotated")).cloned().collect::<Vec<_>>());
    let right = fmax(rows.iter().flat_map(|q| q.segs.iter()).map(|s| sb(s)[2])) + 1.0;
    for i in 0..rows.len().saturating_sub(1) {
        let (r, n) = (&rows[i], &rows[i + 1]);
        let rb = r.bbox;
        let lh = pmax(4.0, rb[3] - rb[1]);
        if r.segs.len() < 2 || n.segs.len() < 2 || n.bbox[1] - rb[3] > 1.8 * lh || r.segs.iter().any(|s| numtxt(&s.st("text"))) {
            continue;
        }
        let rule = edges_h.iter().find(|e| rb[3] - 0.3 * lh <= e.top && e.top <= rb[3] + 0.8 * lh && e.x0 <= rb[0] + 2.0 && e.x1 >= rb[2] - 2.0 && e.top <= n.bbox[1] + 1.0);
        let all_bold = |q: &SRow| q.segs.iter().all(|s| wgt(s) >= 600.0);
        let b = if let Some(e) = rule {
            [e.x0, rb[1] - 1.0, pmax(e.x1, rb[2] + 1.0), pmax(rb[3], e.top)]
        } else if bold && r.segs.len() >= 3 && ((all_bold(r) && !all_bold(n)) || plain_head(&rows, i)) {
            [rb[0] - 1.0, rb[1] - 1.0, right, rb[3] + 0.5]
        } else {
            continue;
        };
        if free(&b, &out) {
            out.push((b, "head"));
        }
    }
    out.into_iter().map(|(b, s)| dd(vec![("bbox", bbt(b)), ("src", st(s))])).collect()
}
#[allow(clippy::type_complexity)]
pub fn find_band_tables(cx: &Ctx, boxes: &[V], segs: &[V], w: f64, body_size: f64) -> (Vec<V>, HashSet<usize>, Vec<V>) {
    let mut out: Vec<V> = vec![];
    let mut used: HashSet<usize> = HashSet::new();
    let mut gone: Vec<V> = vec![];
    let mut bs = boxes.to_vec();
    bs.sort_by(|a, b| a.bx("bbox")[1].partial_cmp(&b.bx("bbox")[1]).unwrap());
    for bx in &bs {
        let bb = bx.bx("bbox");
        let (bw, bh) = (bb[2] - bb[0], bb[3] - bb[1]);
        if bw < 0.15 * w || bh > 5.0 * body_size || bh < 0.8 * body_size {
            continue;
        }
        let hs: Vec<V> = segs.iter().filter(|s| !used.contains(&pid(s)) && frac_inside(&sb(s), &bb) >= 0.85).flat_map(|s| resplit(cx, s, 0.6)).collect();
        if hs.len() < 2 {
            continue;
        }
        let hrows = seg_rows(&hs);
        if hrows.len() > 3 || hrows.iter().map(|r| r.segs.len()).max().unwrap() < 2 {
            continue;
        }
        let tgrid = super::xmain::hcx("pdftextgrid");
        let wide = |s: &V| { let t = s.st("text"); let mut c = strip(&t).chars(); matches!((c.next(), c.next()), (Some(x), None) if x as u32 >= 0x1100) };
        if tgrid && hrows.iter().any(|r| r.segs.len() >= 2 && r.segs.iter().all(wide)) {
            continue;
        }
        let sz = median(&hs.iter().map(|s| s.f("size")).collect::<Vec<_>>(), body_size);
        let low: Vec<V> = segs.iter().filter(|s| { let b = sb(s); !used.contains(&pid(s)) && b[1] >= bb[3] - 1.0 && b[0] >= bb[0] - 1.0 && b[2] <= bb[2] + 1.0 }).cloned().collect();
        let mut run: Vec<SRow> = vec![];
        let mut prev = bb[3];
        let hb = super::xmain::hcx("pdfheadband");
        let mut lab: Vec<f64> = hrows[hrows.len() - 1].segs.iter().map(|s| sb(s)[0]).collect();
        lab.sort_by(|a, b| a.partial_cmp(b).unwrap());
        for r in seg_rows(&low) {
            let lh = pmax(4.0, r.bbox[3] - r.bbox[1]);
            let one = &r.segs[0];
            let ob = sb(one);
            if hb && r.segs.len() == 1 && run.len() >= 2 {
                let m = fmin(run.iter().flat_map(|q| q.segs.iter()).map(|s| sb(s)[0]));
                if ob[0] < pmin(bb[0] + 4.0, m) - 2.0 || (ob[0] <= lab[0] + 2.0 && lab.len() >= 2 && ob[2] > lab[1] + sz) {
                    break;
                }
            }
            if r.bbox[1] - prev > 1.8 * lh || fmax(r.segs.iter().map(|s| s.f("size"))) >= 1.2 * sz || (r.segs.len() == 1 && ob[2] - ob[0] >= 0.6 * bw) {
                break;
            }
            if r.segs.len() == 1 && wgt(one) >= 600.0 && ob[0] <= bb[0] + 2.0 * sz && run.len() >= 2 && r.bbox[1] - prev > 0.8 * lh {
                break;
            }
            prev = pmax(prev, r.bbox[3]);
            run.push(r);
        }
        while run.len() > 1 && run[run.len() - 1].segs.len() < 2 && run[run.len() - 1].bbox[1] - run[run.len() - 2].bbox[3] > 0.5 * sz {
            let one = sb(&run[run.len() - 1].segs[0]);
            let up = &run[run.len() - 2];
            if hb && one[0] > lab[0] + 2.0 && one[1] - up.bbox[1] <= 1.75 * sz && up.segs.iter().any(|s| (sb(s)[0] - one[0]).abs() <= 2.0) {
                break;
            }
            run.pop();
        }
        if run.len() < 2 || super::xmain::hcx("pdftocform") && super::xq::only_labels(&hrows.iter().chain(run.iter()).map(|r| r.segs.iter().map(|s| strip(&s.st("text")).to_string()).collect()).collect::<Vec<Vec<String>>>()) {
            continue;
        }
        let mut rows = hrows.clone();
        for r in &run {
            let q: Vec<V> = r.segs.iter().flat_map(|s| resplit(cx, s, 0.6)).collect();
            rows.push(SRow { bbox: union_all(&q.iter().map(sb).collect::<Vec<_>>()).unwrap(), segs: q });
        }
        let rs: Vec<Vec<V>> = rows.iter().map(|r| r.segs.clone()).collect();
        let rv = rivers(if hrows.len() > 1 && hrows[0].segs.len() == 1 { &rs[1..] } else { &rs }, bb[0], bb[2], pmax(5.0, 0.7 * sz), 0);
        if rv.is_empty() {
            continue;
        }
        let bounds = merge_split_cols(&rows, &col_bounds(&rv, bb[0], bb[2], Some(&rs)));
        let bounds = order_cols(&rows, hrows.len(), bb[0], bb[2]).unwrap_or(bounds);
        let bounds: Bounds = bounds.into_iter().filter(|b| rs.iter().flatten().any(|s| { let c = cx_of(s); b.0 <= c && c <= b.1 })).collect();
        let nc = bounds.len();
        if nc < 2 {
            continue;
        }
        let near: HashSet<usize> = hs
            .iter()
            .map(|s| {
                let b = sb(s);
                let d = |i: usize| ((bounds[i].0 + bounds[i].1) - (b[0] + b[2])).abs();
                (1..nc).fold(0, |m, i| if d(i) < d(m) { i } else { m })
            })
            .collect();
        if nc != near.len() {
            continue;
        }
        if no_table(&rows, &bounds, hrows.len()) {
            continue;
        }
        let (t, nh) = match grid_table(cx, &rows, &bounds, sz, hrows.len(), "aligned", &[]) {
            Some(g) => (g.t, g.nh),
            None => (build_text_table(&rows, &bounds, "aligned", None, None), hrows.len() as i64),
        };
        set_header(&t, nh);
        let (nr, ncl) = (gi(&t, "nrows"), gi(&t, "ncols"));
        let filled: i64 = t.gl("cells").iter().filter(|c| !c.tr("hole")).map(|c| gi(c, "rs") * gi(c, "cs")).sum();
        if nr - nh < 1 || (filled as f64) < 0.6 * nr as f64 * ncl as f64 || (super::xmain::hcx("pdfeqtable") && equation(&t)) {
            continue;
        }
        if tgrid && nr - nh >= 2 {
            let cells = t.gl("cells");
            let n = |k: i64| -> i64 { cells.iter().filter(|c| { let c0 = gi(c, "c"); gi(c, "r") >= nh && c0 <= k && k < c0 + gi(c, "cs") && c.tr("paras") }).map(|c| gi(c, "rs")).sum() };
            if (0..ncl).any(|k| n(k) < 2) {
                continue;
            }
        }
        let tb = t.bx("bbox");
        t.setk("bbox", bbt([bb[0], bb[1], bb[2], pmax(tb[3], bb[3])]));
        out.push(t);
        for r in &run {
            used.extend(r.segs.iter().map(pid));
        }
        used.extend(segs.iter().filter(|s| frac_inside(&sb(s), &bb) >= 0.85).map(pid));
        gone.push(bx.clone());
    }
    (out, used, gone)
}

pub fn mark_runin(cx: &Ctx, segs: &[V]) {
    for s in segs {
        let t = s.st("text");
        if !t.contains(':') && !t.contains('\u{ff1a}') {
            continue;
        }
        let ch: Vec<usize> = seg_chars(s).into_iter().filter(|&c| cx.c(c).solid()).collect();
        let k = ch.iter().position(|&c| matches!(&*cx.c(c).text, ":" | "\u{ff1a}")).unwrap_or(0);
        if k > 0 && k + 1 < ch.len() {
            let wt = |c: &usize| cx.c(*c).weight_or(400).f();
            if fmin(ch[..k].iter().map(wt)) >= fmax(ch[k + 1..].iter().map(wt)) + 150.0 {
                s.setk("runin", V::Bool(true));
            }
        }
    }
}
pub fn mark_footnotes(cx: &Ctx, segs: &[V], body_size: f64) {
    let raised = |c: usize, size: f64| { let c = cx.c(c); !c.text.is_empty() && c.text.chars().all(isdecimal_c) && c.size <= 0.8 * size };
    let isd = |c: usize| { let t = &cx.c(c).text; !t.is_empty() && t.chars().all(isdecimal_c) };
    let solid = |s: &V| -> Vec<usize> { seg_chars(s).into_iter().filter(|&c| cx.c(c).solid()).collect() };
    let join = |v: &[usize]| -> String { v.iter().map(|&c| cx.c(c).text.to_string()).collect() };
    let mut notes: Vec<(String, V)> = vec![];
    for s in segs {
        let t = s.st("text");
        let sz = s.f("size");
        if !t.chars().next().map_or(false, isdecimal_c) || sz > 0.95 * body_size || s.tr("rotated") {
            continue;
        }
        let ch = solid(s);
        let mut k = 0;
        while k < ch.len() && k < 4 && raised(ch[k], sz) {
            k += 1;
        }
        if !(1 <= k && k <= 3) || k >= ch.len() || isd(ch[k]) || matches!(&*cx.c(ch[k]).text, "," | ";" | "" | ",;") || cx.c(ch[0]).bottom > cx.c(ch[k]).bottom - 0.05 * sz {
            continue;
        }
        let n = join(&ch[..k]);
        if notes.iter().any(|e| e.0 == n) || !t.starts_with(n.as_str()) || ch.len() - k < 5 {
            continue;
        }
        let b = sb(s);
        let below = segs
            .iter()
            .filter(|o| {
                let q = sb(o);
                o.f("size") > 0.95 * body_size && q[1] > b[3] - 1.0 && clen(&o.st("text")) >= 20 && !o.tr("rotated") && h_overlap(&q, &b) > 0.3 * pmin(b[2] - b[0], q[2] - q[0])
            })
            .count();
        if below >= 2 {
            continue;
        }
        notes.push((n, s.clone()));
    }
    if notes.is_empty() {
        return;
    }
    let mut hits: Vec<(String, V, usize, usize)> = vec![];
    for s in segs {
        if notes.iter().any(|e| e.1.ptr_eq(s)) || !s.st("text").chars().any(isdecimal_c) {
            continue;
        }
        let ch = solid(s);
        let sz = s.f("size");
        let mut i = 1;
        while i < ch.len() {
            if !raised(ch[i], sz) || isd(ch[i - 1]) {
                i += 1;
                continue;
            }
            let i0 = i;
            while i < ch.len() {
                let mut j = i;
                while j < ch.len() && raised(ch[j], sz) {
                    j += 1;
                }
                let n = join(&ch[i..j]);
                if notes.iter().any(|e| e.0 == n) && cx.c(ch[i]).bottom <= cx.c(ch[i0 - 1]).bottom - 0.05 * sz {
                    hits.push((n, s.clone(), i, j - i));
                }
                i = j;
                if j + 1 < ch.len() && &*cx.c(ch[j]).text == "," && cx.c(ch[j]).size <= 0.8 * sz && raised(ch[j + 1], sz) {
                    i = j + 1;
                } else {
                    break;
                }
            }
        }
    }
    let mut ok: HashSet<usize> = (0..notes.len()).filter(|&k| hits.iter().any(|h| h.0 == notes[k].0)).collect();
    let val: Vec<i64> = notes.iter().map(|e| super::st::dec_int(&e.0)).collect();
    let mut col: Vec<usize> = (0..notes.len()).collect();
    col.sort_by(|&a, &b| sb(&notes[a].1)[1].partial_cmp(&sb(&notes[b].1)[1]).unwrap());
    let mut more = !ok.is_empty();
    while more {
        more = false;
        for &k in &col {
            if ok.contains(&k) {
                continue;
            }
            for d in [-1i64, 1] {
                let want = (val[k] + d).to_string();
                let Some(m) = (0..notes.len()).find(|&m| notes[m].0 == want) else { continue };
                let (a, b) = (sb(&notes[m].1), sb(&notes[k].1));
                if ok.contains(&m) && h_overlap(&a, &b) > 0.0 && (a[1] - b[1]) * d as f64 > 0.0 {
                    ok.insert(k);
                    more = true;
                    break;
                }
            }
        }
    }
    for (k, (n, s)) in notes.iter().enumerate() {
        if !ok.contains(&k) {
            continue;
        }
        let t = s.st("text");
        s.setk("text", st(&format!("[^{}]: {}", n, lstrip(&t[n.len()..]))));
        s.setk("note", it(super::st::dec_int(n)));
    }
    let mut done: Vec<V> = vec![];
    for h in &hits {
        if done.iter().any(|d| d.ptr_eq(&h.1)) {
            continue;
        }
        done.push(h.1.clone());
        let mut t: Vec<char> = h.1.st("text").chars().collect();
        let pos: Vec<usize> = t.iter().enumerate().filter(|(_, c)| !pyre::is_space(**c)).map(|(p, _)| p).collect();
        let mut ed: Vec<&(String, V, usize, usize)> = hits.iter().filter(|x| x.1.ptr_eq(&h.1)).collect();
        ed.sort_by(|a, b| b.2.cmp(&a.2));
        for (n, _, i, k) in ed {
            if i + k <= pos.len() && pos[*i] + k <= t.len() && t[pos[*i]..pos[*i] + k].iter().collect::<String>() == *n {
                let a: String = t[..pos[*i]].iter().collect();
                let b: String = t[pos[*i] + k..].iter().collect();
                t = format!("{}[^{}]{}", rstrip(&a), n, b).chars().collect();
            }
        }
        h.1.setk("text", st(&t.iter().collect::<String>()));
    }
}

pub fn split_gutter(cx: &Ctx, segs: &[V], w: f64) -> Vec<V> {
    let mut hits: Vec<(f64, usize, usize)> = vec![];
    for (i, s) in segs.iter().enumerate() {
        let b = sb(s);
        if b[0] > 0.45 * w || b[2] < 0.55 * w || s.tr("rotated") {
            continue;
        }
        let mut prev: Option<usize> = None;
        for (k, c) in seg_chars(s).into_iter().enumerate() {
            let ch = cx.c(c);
            if ch.solid() {
                if let Some(p) = prev {
                    let pc = cx.c(p);
                    if ch.x0 - pc.x1 >= 0.75 * pmax(3.0, pmin(pc.size, ch.size)) && 0.35 * w < ch.x0 && ch.x0 < 0.65 * w {
                        hits.push((ch.x0, i, k));
                    }
                }
                prev = Some(c);
            }
        }
    }
    if hits.is_empty() {
        return segs.to_vec();
    }
    let (mut best, mut bn): (f64, (usize, usize)) = (0.0, (0, 0));
    for (x, _, _) in &hits {
        let n = hits.iter().filter(|h| (h.0 - x).abs() <= 1.5).map(|h| h.1).collect::<HashSet<_>>().len();
        let m = segs.iter().filter(|s| (sb(s)[0] - x).abs() <= 1.5).count();
        if ((n >= 3 && n + m >= 6) || m >= 8) && (n, m) > bn {
            best = *x;
            bn = (n, m);
        }
    }
    if bn == (0, 0) {
        return segs.to_vec();
    }
    let mut cut: HashMap<usize, usize> = HashMap::new();
    for (x, i, k) in &hits {
        if (x - best).abs() <= 1.5 {
            cut.insert(*i, *k);
        }
    }
    for (x, i, k) in &hits {
        let d = x - best;
        if !cut.contains_key(i) && 0.0 <= d && d <= 2.5 * segs[*i].f("size") {
            cut.insert(*i, *k);
        }
    }
    let l0 = fmin(cut.keys().map(|&i| sb(&segs[i])[0]));
    let r1 = fmax(cut.keys().map(|&i| sb(&segs[i])[2]));
    cut.retain(|&i, &mut k| {
        let (b, z) = (sb(&segs[i]), segs[i].f("size"));
        if b[0] - l0 > 3.0 * z && ((b[0] + b[2]) - (l0 + r1)).abs() <= 0.5 * z {
            return false;
        }
        let raw: String = seg_chars(&segs[i])[..k].iter().map(|&c| cx.c(c).text.to_string()).collect();
        let t = strip(&raw);
        !(!t.is_empty() && clen(t) <= 6 && !t.starts_with(['-', '\u{2013}', '\u{2014}']) && list_marker(&format!("{} x", t)).map_or(false, |m| strip(&m) == t)
            && segs.iter().filter(|s| { let q = sb(s); q[0] < b[0] - 3.0 && b[0] + 1.0 < q[2] && q[2] <= best && !s.tr("rotated") }).count() < 3)
    });
    let mut out = vec![];
    for (i, s) in segs.iter().enumerate() {
        match cut.get(&i) {
            Some(&k) => {
                let ch = seg_chars(s);
                out.extend(make_seg(cx, &ch[..k]));
                out.extend(make_seg(cx, &ch[k..]));
            }
            None => out.push(s.clone()),
        }
    }
    out
}
pub fn page_gutter(segs: &[V], w: f64) -> Option<(f64, f64, f64, f64)> {
    let mut m: Vec<&V> = segs.iter().filter(|s| { let x = sb(s)[0]; 0.35 * w < x && x < 0.7 * w && !s.tr("rotated") }).collect();
    m.sort_by(|a, b| sb(a)[0].partial_cmp(&sb(b)[0]).unwrap());
    if m.len() < 8 {
        return None;
    }
    let mut seen: Option<f64> = None;
    for s0 in &m {
        let x = sb(s0)[0];
        if seen.map_or(false, |p| x - p <= 2.0) {
            continue;
        }
        seen = Some(x);
        if m.iter().filter(|s| { let q = sb(s)[0]; x - 0.1 <= q && q <= x + 2.0 }).count() < 4 {
            continue;
        }
        let col: Vec<Bb> = m.iter().filter(|s| { let q = sb(s)[0]; x - 0.1 <= q && q <= x + 2.5 * s.f("size") }).map(|s| sb(s)).collect();
        if col.len() < 8 {
            continue;
        }
        let (y0, y1) = (fmin(col.iter().map(|b| b[1])), fmax(col.iter().map(|b| b[3])));
        let r1 = fmax(col.iter().map(|b| b[2]));
        if r1 - x < 0.2 * w || col.iter().filter(|b| b[2] - x >= 0.7 * (r1 - x)).count() < 5 {
            continue;
        }
        let left: Vec<Bb> = segs.iter().map(sb).filter(|b| b[2] <= x - 3.0 && b[3] > y0 && b[1] < y1).collect();
        if left.len() < 6 {
            continue;
        }
        let l0 = fmin(left.iter().map(|b| b[0]));
        if x - l0 < 0.2 * w || left.iter().filter(|b| b[2] - b[0] >= 0.7 * (x - l0)).count() < 6 {
            continue;
        }
        let r0 = fmax(left.iter().map(|b| b[2]));
        let x = segs.iter().filter(|s| !s.tr("rotated")).map(sb).filter(|b| r0 + 3.0 <= b[0] && b[0] < x && b[2] > x).map(|b| b[0]).fold(x, pmin);
        if r0 - l0 < 0.5 * (r1 - x) {
            continue;
        }
        let cross = segs.iter().map(sb).filter(|b| b[0] < x - 3.0 && x - 3.0 < b[2] && y0 <= mid(b) && mid(b) <= y1).count();
        if cross as f64 > 0.1 * (col.len() + left.len()) as f64 {
            continue;
        }
        return Some((x - 1.0, y0, y1, r0));
    }
    None
}
pub fn title_block(segs: &[V], gut: (f64, f64, f64, f64), h: f64) -> Option<(f64, f64)> {
    let (x, r0) = (gut.0, gut.3);
    let segs: Vec<&V> = segs.iter().filter(|s| !s.tr("rotated")).collect();
    let med = median(&segs.iter().map(|s| s.f("size")).collect::<Vec<_>>(), 10.0);
    let title: Vec<f64> = segs
        .iter()
        .filter(|s| { let b = sb(s); b[0] < pmin(x, r0) - 3.0 && b[2] > x + 3.0 && s.f("size") >= 1.25 * med && mid(&b) < 0.45 * h })
        .map(|s| sb(s)[3])
        .collect();
    if title.is_empty() {
        return None;
    }
    let t0 = fmax(title.into_iter());
    let mut t1: Option<f64> = None;
    for left in [true, false] {
        let mut col: Vec<&V> = segs.iter().filter(|s| { let b = sb(s); (if left { b[2] <= x + 3.0 } else { b[0] >= x - 3.0 }) && b[1] >= t0 - 1.0 }).copied().collect();
        col.sort_by(|a, b| sb(a)[1].partial_cmp(&sb(b)[1]).unwrap());
        if col.len() < 3 {
            continue;
        }
        let w = 0.7 * (fmax(col.iter().map(|s| sb(s)[2])) - fmin(col.iter().map(|s| sb(s)[0])));
        let wide: Vec<Bb> = col.iter().map(|s| sb(s)).filter(|b| b[2] - b[0] >= w).collect();
        let Some(k) = wide.windows(3).position(|q| q[1][1] - q[0][3] <= 0.6 * (q[0][3] - q[0][1]) && q[2][1] - q[1][3] <= 0.6 * (q[1][3] - q[1][1])) else { continue };
        let mut top = wide[k][1];
        let run = top;
        for s in &col {
            let b = sb(s);
            if b[3] <= run + 1.0 && run - b[3] <= 1.2 * (b[3] - b[1]) && wgt(s) >= 600.0 {
                top = pmin(top, b[1]);
            }
        }
        t1 = Some(t1.map_or(top, |t| pmin(t, top)));
    }
    let mut t1 = t1?;
    let y0 = gut.1;
    let row: Vec<Bb> = segs.iter().map(|s| sb(s)).filter(|b| b[1] < y0 + 3.0 && y0 + 3.0 < b[3]).collect();
    if !(row.iter().any(|b| b[2] <= x + 3.0) && row.iter().any(|b| b[0] >= x - 3.0)) {
        t1 = pmin(t1, y0);
    }
    if segs.iter().any(|s| { let m = mid(&sb(s)); t0 < m && m < t1 }) { Some((t0, t1)) } else { None }
}

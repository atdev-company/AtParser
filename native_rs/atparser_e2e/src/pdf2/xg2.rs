// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-FileCopyrightText: Copyright (c) 2004-2016 Yusuke Shinyama
// SPDX-FileCopyrightText: Copyright (c) 2015 Jeremy Singer-Vine
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0 AND MIT
// Contains parts derived from pdfplumber (MIT, (c) Jeremy Singer-Vine) and pdfminer.six (MIT, (c) Yusuke Shinyama). See THIRD_PARTY_NOTICES.
use super::geom::*;
use super::h::*;
use super::pyre;
use super::xg::*;
use super::xm::*;
use super::xt::*;
use std::collections::{HashMap, HashSet};

#[derive(Clone)]
pub struct SRow {
    pub bbox: Bb,
    pub segs: Vec<V>,
}
fn sb(s: &V) -> Bb {
    s.bx("bbox")
}
pub fn seg_rows(segs: &[V]) -> Vec<SRow> {
    let mut rows: Vec<SRow> = vec![];
    let mut ss = segs.to_vec();
    ss.sort_by(|a, b| (sb(a)[1], sb(a)[0]).partial_cmp(&(sb(b)[1], sb(b)[0])).unwrap());
    for s in ss {
        let b = sb(&s);
        let n = rows.len();
        let lo = if n > 4 { n - 4 } else { 0 };
        let mut placed = false;
        for ri in lo..n {
            let rb = rows[ri].bbox;
            if v_overlap(&rb, &b) >= 0.5 * pmin(rb[3] - rb[1], b[3] - b[1]) {
                rows[ri].segs.push(s.clone());
                rows[ri].bbox = union_all(&[rb, b]).unwrap();
                placed = true;
                break;
            }
        }
        if !placed {
            rows.push(SRow { bbox: b, segs: vec![s] });
        }
    }
    for r in rows.iter_mut() {
        r.segs.sort_by(|a, b| sb(a)[0].partial_cmp(&sb(b)[0]).unwrap());
    }
    rows.sort_by(|a, b| a.bbox[1].partial_cmp(&b.bbox[1]).unwrap());
    rows
}
fn figure_line(seg: &V) -> bool {
    let text = seg.st("text");
    let words: Vec<&str> = text.split(crate::util::is_space).filter(|w| !w.is_empty()).collect();
    let figures = words.iter().filter(|w| pyre::is_search(r"\d", w) && !pyre::is_search(r"[^\W\d_]", w)).count();
    words.len() >= 3 && 2 * figures >= words.len()
}
fn rows_segs(rows: &[SRow]) -> Vec<Vec<V>> {
    rows.iter().map(|r| r.segs.clone()).collect()
}
fn ub(v: &[V]) -> Bb {
    union_all(&v.iter().map(sb).collect::<Vec<_>>()).unwrap()
}

struct TC {
    r: i64,
    c: i64,
    rs: i64,
    cs: i64,
    lines: Vec<V>,
}
pub fn build_text_table(rows: &[SRow], cols_bounds: &[(f64, f64)], kind: &str, row_bands: Option<&[(f64, f64)]>, card_from: Option<usize>) -> V {
    let nc = cols_bounds.len();
    let col_of = |x: f64| -> usize {
        for (i, (_a, b)) in cols_bounds.iter().enumerate() {
            if x <= *b {
                return i;
            }
        }
        nc - 1
    };
    let cspan = |s: &V| -> (usize, usize) {
        let b = sb(s);
        (col_of(b[0] + 0.5), std::cmp::max(col_of(b[0] + 0.5), col_of(b[2] - 0.5)))
    };
    let mut out_rows: Vec<Vec<V>> = vec![];
    let mut spans: Vec<(usize, usize, V)> = vec![];
    if let Some(bands) = row_bands {
        let allsegs: Vec<V> = rows.iter().flat_map(|r| r.segs.clone()).collect();
        let mut rgt: HashMap<usize, f64> = HashMap::new();
        if super::xmain::hcx("pdfgrid") {
            for s in &allsegs {
                let (a, b) = cspan(s);
                if a == b {
                    let x = sb(s)[2];
                    let e = rgt.entry(a).or_insert(0.0);
                    *e = pmax(*e, x);
                }
            }
        }
        for band in bands {
            let bsegs: Vec<V> = allsegs.iter().filter(|s| { let b = sb(s); band.0 - 1.0 <= (b[1] + b[3]) / 2.0 && (b[1] + b[3]) / 2.0 <= band.1 + 1.0 }).cloned().collect();
            if bsegs.is_empty() {
                continue;
            }
            let mut cols: Vec<(usize, Vec<V>)> = vec![];
            for s in &bsegs {
                let k = cspan(s).0;
                match cols.iter_mut().find(|c| c.0 == k) {
                    Some(c) => c.1.push(s.clone()),
                    None => cols.push((k, vec![s.clone()])),
                }
            }
            let maxc = cols.iter().map(|c| c.1.len()).max().unwrap();
            let mut singles: HashSet<usize> = HashSet::new();
            if maxc >= 2 {
                for (_, v) in &cols {
                    if v.len() == 1 {
                        singles.insert(super::st::pid(&v[0]));
                    }
                }
            }
            let multi: Vec<&Vec<V>> = cols.iter().map(|c| &c.1).filter(|v| v.len() >= 2).collect();
            let mut rf: &Vec<V> = &vec![];
            let empty: Vec<V> = vec![];
            rf = &empty;
            for v in &multi {
                if rf.is_empty() || v.len() > rf.len() {
                    rf = v;
                }
            }
            let mut consistent = multi.iter().all(|v| v.iter().all(|s| rf.iter().any(|r| { let (a, b) = (sb(s), sb(r)); v_overlap(&a, &b) > 0.5 * pmin(a[3] - a[1], b[3] - b[1]) })));
            if consistent && multi.len() == 1 && !singles.is_empty() {
                let mut ls = multi[0].clone();
                ls.sort_by(|a, b| sb(a)[1].partial_cmp(&sb(b)[1]).unwrap());
                if !ls.iter().any(|s| list_marker(&s.st("text")).is_some()) && ls.windows(2).all(|w| sb(&w[1])[1] - sb(&w[0])[1] <= 1.35 * pmax(w[0].f("size"), w[1].f("size"))) {
                    consistent = false;
                }
            }
            if consistent && !multi.is_empty() && !rgt.is_empty() && super::xp::one_row(&cols, &rgt, median(&bsegs.iter().map(|s| s.f("size")).collect::<Vec<_>>(), 10.0)) {
                consistent = false;
            }
            if !consistent {
                out_rows.push(bsegs);
                continue;
            }
            let mut sub = seg_rows(&bsegs.iter().filter(|s| !singles.contains(&super::st::pid(s))).cloned().collect::<Vec<_>>());
            if sub.is_empty() {
                sub = seg_rows(&bsegs);
                singles.clear();
            }
            let base = out_rows.len();
            let nsub = sub.len();
            for r in &sub {
                out_rows.push(r.segs.clone());
            }
            for s in &bsegs {
                if singles.contains(&super::st::pid(s)) {
                    spans.push((base, nsub, s.clone()));
                }
            }
        }
    } else {
        let mut groups: Vec<Vec<&SRow>> = rows.iter().map(|r| vec![r]).collect();
        if let Some(cf) = card_from {
            let head: Vec<Vec<&SRow>> = groups[..cf].to_vec();
            let tail: Vec<&SRow> = groups[cf..].iter().flatten().copied().collect();
            groups = head;
            groups.push(tail);
            for g in &groups {
                out_rows.push(g.iter().flat_map(|r| r.segs.clone()).collect());
            }
            groups = vec![];
        }
        let first_filled = rows.iter().filter(|r| sb(&r.segs[0])[0] < cols_bounds[0].1).count() as f64 / std::cmp::max(1, rows.len()) as f64;
        if first_filled >= 0.6 && !groups.is_empty() {
            let mut merged: Vec<Vec<&SRow>> = vec![];
            for g in groups {
                let r = g[0];
                if let Some(mg) = merged.last() {
                    let prev = mg.last().unwrap();
                    let gap = r.bbox[1] - prev.bbox[3];
                    let h = r.bbox[3] - r.bbox[1];
                    if sb(&r.segs[0])[0] >= cols_bounds[0].1 && gap < 0.6 * h && !r.segs.iter().any(|s| numtxt(&s.st("text"))) {
                        merged.last_mut().unwrap().push(r);
                        continue;
                    }
                }
                merged.push(g);
            }
            groups = merged;
        }
        for g in groups {
            out_rows.push(g.iter().flat_map(|r| r.segs.clone()).collect());
        }
    }
    let mut occ: HashMap<(i64, i64), usize> = HashMap::new();
    let mut cells: Vec<TC> = vec![];
    let mut place = |ri: i64, rs: i64, s: &V, cells: &mut Vec<TC>, occ: &mut HashMap<(i64, i64), usize>| {
        let (c0, c1) = cspan(s);
        let (c0, c1) = (c0 as i64, c1 as i64);
        if let Some(&ci) = occ.get(&(ri, c0)) {
            cells[ci].lines.push(s.clone());
            return;
        }
        let mut c1b = c0;
        while c1b + 1 <= c1 && (ri..ri + rs).all(|r| !occ.contains_key(&(r, c1b + 1))) {
            c1b += 1;
        }
        let mut rs_ok = rs;
        while rs_ok > 1 && (ri..ri + rs_ok).any(|r| (c0..=c1b).any(|k| occ.contains_key(&(r, k)))) {
            rs_ok -= 1;
        }
        cells.push(TC { r: ri, c: c0, rs: rs_ok, cs: c1b - c0 + 1, lines: vec![s.clone()] });
        let idx = cells.len() - 1;
        for r in ri..ri + rs_ok {
            for k in c0..=c1b {
                occ.insert((r, k), idx);
            }
        }
    };
    for (base, k, s) in &spans {
        place(*base as i64, *k as i64, s, &mut cells, &mut occ);
    }
    for (ri, segs) in out_rows.iter().enumerate() {
        let mut ss = segs.clone();
        ss.sort_by(|a, b| (sb(a)[1], sb(a)[0]).partial_cmp(&(sb(b)[1], sb(b)[0])).unwrap());
        for s in &ss {
            place(ri as i64, 1, s, &mut cells, &mut occ);
        }
    }
    let nr = out_rows.len();
    let ys: Vec<(f64, f64)> = out_rows.iter().map(|segs| { let b = ub(segs); (b[1], b[3]) }).collect();
    let mut out_cells: Vec<V> = vec![];
    for c in &cells {
        let mut ls = c.lines.clone();
        let key = |s: &V| (round0(sb(s)[1]), sb(s)[0]);
        ls.sort_by(|a, b| (key(a).0 as f64, key(a).1).partial_cmp(&(key(b).0 as f64, key(b).1)).unwrap());
        out_cells.push(dd(vec![
            ("r", it(c.r)),
            ("c", it(c.c)),
            ("rs", it(c.rs)),
            ("cs", it(c.cs)),
            ("bbox", bbt(ub(&ls))),
            ("paras", lst(vec![lst(ls.iter().map(line_).collect())])),
        ]));
    }
    for r in 0..nr as i64 {
        for k in 0..nc as i64 {
            if !occ.contains_key(&(r, k)) {
                let (a, b) = cols_bounds[k as usize];
                out_cells.push(dd(vec![
                    ("r", it(r)),
                    ("c", it(k)),
                    ("rs", it(1)),
                    ("cs", it(1)),
                    ("bbox", tuple(vec![fl(a), fl(ys[r as usize].0), fl(b), fl(ys[r as usize].1)])),
                    ("paras", lst(vec![])),
                    ("hole", V::Bool(true)),
                ]));
            }
        }
    }
    out_cells.sort_by_key(|c| (gi(c, "r"), gi(c, "c")));
    let allb = ub(&out_rows.iter().flatten().cloned().collect::<Vec<_>>());
    dd(vec![("bbox", bbt(allb)), ("cells", lst(out_cells)), ("nrows", it(nr as i64)), ("ncols", it(nc as i64)), ("kind", st(kind))])
}

pub fn col_bounds(rivers: &[(f64, f64)], x0: f64, x1: f64, rows: Option<&[Vec<V>]>) -> Vec<(f64, f64)> {
    let mut bounds = vec![];
    let mut a = x0;
    for &(r0, r1) in rivers {
        let c = match rows {
            Some(r) if !r.is_empty() => best_cut(r, r0, r1),
            _ => (r0 + r1) / 2.0,
        };
        bounds.push((a, c));
        a = c;
    }
    bounds.push((a, x1));
    bounds
}
fn med_i(v: &[f64]) -> f64 {
    median(v, 0.0)
}
fn prose_like(segs: &[V], colsegs: &[Vec<V>], w: f64) -> bool {
    let numfrac = segs.iter().filter(|s| numtxt(&s.st("text"))).count() as f64 / std::cmp::max(1, segs.len()) as f64;
    let cols: Vec<&Vec<V>> = colsegs.iter().filter(|c| !c.is_empty()).collect();
    let nc = colsegs.len();
    let szs: Vec<f64> = cols.iter().map(|cs| median(&cs.iter().map(|s| s.f("size")).collect::<Vec<_>>(), 0.0)).collect();
    if !szs.is_empty() {
        let mn = szs.iter().cloned().fold(f64::INFINITY, pmin);
        let mx = szs.iter().cloned().fold(f64::NEG_INFINITY, pmax);
        if mn > 0.0 && mx / mn >= 1.15 && numfrac < 0.5 {
            return true;
        }
    }
    if numfrac < 0.5 {
        if cols.iter().any(|cs| cs.len() >= 3 && med_i(&cs.iter().map(|s| gi(s, "nchar") as f64).collect::<Vec<_>>()) > 30.0) {
            return true;
        }
        if cols.iter().filter(|cs| cs.iter().map(|s| { let b = sb(s); b[2] - b[0] }).fold(f64::NEG_INFINITY, pmax) >= 0.28 * w).count() >= 2 {
            return true;
        }
        let rows = seg_rows(segs);
        if (segs.len() as f64) < 0.7 * rows.len() as f64 * nc as f64 {
            return true;
        }
    }
    if nc == 2 && colsegs[1].len() >= 2 && colsegs[0].len() >= 3 {
        let mut rc = colsegs[1].clone();
        rc.sort_by(|a, b| sb(a)[1].partial_cmp(&sb(b)[1]).unwrap());
        if rc.iter().all(|s| pyre::is_match(r"^\d{1,4}$", &s.st("text"))) && !colsegs[0].iter().any(|s| numtxt(&s.st("text"))) {
            let v: Vec<i64> = rc.iter().map(|s| super::st::dec_int(&s.st("text"))).collect();
            let inc = v.windows(2).filter(|w| w[1] >= w[0]).count();
            let uniq: HashSet<i64> = v.iter().copied().collect();
            if inc as f64 >= 0.85 * (v.len() as f64 - 1.0) && uniq.len() >= 2 {
                let rr: Vec<f64> = rc.iter().map(|s| sb(s)[2]).collect();
                if v.len() >= 3 || rr.iter().cloned().fold(f64::NEG_INFINITY, pmax) - rr.iter().cloned().fold(f64::INFINITY, pmin) <= 2.0 {
                    return true;
                }
            }
        }
    }
    false
}
fn marker_only(t: &str) -> bool {
    pyre::is_match(r"^(?:[(（]?\d{1,3}[.)）]|[(（]?[A-Za-z][.)）]|[(（]?[ivxIVX]{1,5}[.)）]|[(（]?[가-하][.)）]|[①-⑳㉠-㉻㈀-㈜㉮-㉻]|[•·▪■□○●◦ㆍ◆◇▶▷※\-–—*])$", t)
}
fn dec_marker_only(t: &str) -> bool {
    pyre::is_match(r"^\d{1,3}(?:\.\d{1,3})+\.?$", t)
}
fn bare_num_re(t: &str) -> bool {
    pyre::is_match(r"^\d{1,3}$", t)
}
pub fn accept_alignment(rows: &[SRow], rivers: &[(f64, f64)], w: f64) -> bool {
    let nr = rows.len();
    let nc = rivers.len() + 1;
    if nr < 3 || nc < 2 {
        return false;
    }
    let multi = rows.iter().filter(|r| r.segs.len() >= 2).count();
    if (multi as f64) < pmax(2.0, 0.6 * nr as f64) {
        return false;
    }
    let segs: Vec<V> = rows.iter().flat_map(|r| r.segs.clone()).collect();
    let lens: Vec<f64> = segs.iter().map(|s| gi(s, "nchar") as f64).collect();
    if med_i(&lens) > 30.0 {
        return false;
    }
    let x0 = segs.iter().map(|s| sb(s)[0]).fold(f64::INFINITY, pmin);
    let x1 = segs.iter().map(|s| sb(s)[2]).fold(f64::NEG_INFINITY, pmax);
    let bounds = col_bounds(rivers, x0, x1, None);
    let colsegs: Vec<Vec<V>> = bounds.iter().map(|(a, b)| segs.iter().filter(|s| { let bb = sb(s); *a <= (bb[0] + bb[2]) / 2.0 && (bb[0] + bb[2]) / 2.0 <= *b }).cloned().collect()).collect();
    let numeric_col = colsegs.iter().any(|cs| !cs.is_empty() && cs.iter().filter(|s| numtxt(&s.st("text"))).count() as f64 >= 0.6 * cs.len() as f64);
    let widths: Vec<f64> = colsegs.iter().map(|cs| med_i(&cs.iter().map(|s| { let b = sb(s); b[2] - b[0] }).collect::<Vec<_>>())).collect();
    if nc == 2 && widths.iter().cloned().fold(f64::INFINITY, pmin) > 0.25 * w {
        return false;
    }
    let long_cols = colsegs.iter().filter(|cs| !cs.is_empty() && (med_i(&cs.iter().map(|s| gi(s, "nchar") as f64).collect::<Vec<_>>()) > 18.0 || med_i(&cs.iter().map(|s| { let b = sb(s); b[2] - b[0] }).collect::<Vec<_>>()) > 0.35 * w)).count();
    if long_cols >= 2 || (long_cols > 0 && !numeric_col) {
        return false;
    }
    if nc == 2 && hcx_flag("pdfmarkcol") && !colsegs[0].is_empty() && colsegs[0].iter().filter(|s| marker_only(strip(&s.st("text")))).count() as f64 >= 0.8 * colsegs[0].len() as f64 {
        return false;
    }
    if nc == 2 && !colsegs[0].is_empty() && !colsegs[1].is_empty() && hcx_flag("pdfmarkdec") {
        let tx: Vec<String> = colsegs[0].iter().map(|s| strip(&s.st("text")).to_string()).collect();
        let dec = tx.iter().filter(|t| dec_marker_only(t)).count();
        let mk = tx.iter().filter(|t| marker_only(t) || dec_marker_only(t) || (dec > 0 && bare_num_re(t))).count();
        if dec > 0 && mk as f64 >= 0.8 * tx.len() as f64 && med_i(&colsegs[1].iter().map(|s| gi(s, "nchar") as f64).collect::<Vec<_>>()) >= 6.0 && !colsegs[1].iter().any(|s| numtxt(&s.st("text"))) {
            return false;
        }
    }
    if nc == 2 && !numeric_col {
        let left = &colsegs[0];
        if left.is_empty() || med_i(&left.iter().map(|s| gi(s, "nchar") as f64).collect::<Vec<_>>()) > 14.0 {
            return false;
        }
        if nr < 4 {
            return false;
        }
        if (rows.iter().filter(|r| sb(&r.segs[0])[2] <= bounds[0].1 + 1.0).count() as f64) < 0.8 * nr as f64 {
            return false;
        }
        for cs in &colsegs {
            let mut xs: Vec<f64> = cs.iter().map(|s| sb(s)[0]).collect();
            xs.sort_by(|a, b| a.partial_cmp(b).unwrap());
            if xs.is_empty() {
                return false;
            }
            let m = median(&xs, 0.0);
            if (xs.iter().filter(|&&x| (x - m).abs() <= 4.0).count() as f64) < 0.8 * xs.len() as f64 {
                return false;
            }
        }
    }
    if nc >= 3 && !numeric_col && ((multi as f64) < 0.8 * nr as f64 || nr < 4) {
        return false;
    }
    !prose_like(&segs, &colsegs, w)
}

pub fn hrule_groups(edges_h: &[Edge], tables: &[V], w: f64) -> Vec<Vec<Bb>> {
    let mut rules: Vec<Bb> = vec![];
    for e in edges_h {
        if e.x1 - e.x0 < pmax(40.0, 0.12 * w) {
            continue;
        }
        let b = [e.x0, e.top, e.x1, e.bottom];
        if tables.iter().any(|t| frac_inside(&expand(&b, 1.0), &expand(&t.bx("bbox"), 2.0)) > 0.9) {
            continue;
        }
        rules.push(b);
    }
    rules.sort_by(|a, b| a[1].partial_cmp(&b[1]).unwrap());
    let mut ded: Vec<Bb> = vec![];
    for r in rules {
        if let Some(l) = ded.last() {
            if (r[1] - l[1]).abs() < 2.5 && h_overlap(&r, l) > 0.8 * pmin(r[2] - r[0], l[2] - l[0]) {
                let u = union_all(&[*l, r]).unwrap();
                *ded.last_mut().unwrap() = u;
                continue;
            }
        }
        ded.push(r);
    }
    let mut groups: Vec<Vec<Bb>> = vec![];
    for r in ded {
        let mut placed = false;
        for g in groups.iter_mut() {
            let rf = g[0];
            if (r[0] - rf[0]).abs() < 6.0 && (r[2] - rf[2]).abs() < 6.0 {
                g.push(r);
                placed = true;
                break;
            }
        }
        if !placed {
            groups.push(vec![r]);
        }
    }
    groups.into_iter().filter(|g| g.len() >= 2).collect()
}
fn ttxt(c: &V) -> String {
    strip(&lines_of(c).iter().map(|l| l.st("text").to_string()).collect::<Vec<_>>().join(" ")).to_string()
}
pub fn plausible_rule_table(t: &V, nrules: usize, has_vx: bool, width: f64, region: Option<Bb>, objs: &[Obj], page: Option<(f64, f64)>, grid_nh: i64) -> bool {
    if let Some(rg) = region {
        let diag = objs.iter().filter(|o| o.kind != 0 && frac_inside(&o.b, &expand(&rg, 2.0)) > 0.9 && (o.b[2] - o.b[0]) > 2.0 && (o.b[3] - o.b[1]) > 2.0).count();
        if diag >= 3 {
            return false;
        }
    }
    if let (Some(pg), true, Some(rg)) = (page, nrules <= 2 && !has_vx, region) {
        if (rg[3] - rg[1]) >= 0.7 * pg.1 && (rg[2] - rg[0]) >= 0.85 * pg.0 {
            return false;
        }
    }
    if has_vx {
        return true;
    }
    let (nr, nc) = (gi(t, "nrows"), gi(t, "ncols"));
    let cells: Vec<V> = t.gl("cells").into_iter().filter(|c| !c.tr("hole")).collect();
    if cells.is_empty() || nr * nc == 0 {
        return false;
    }
    let cover = cells.iter().map(|c| gi(c, "rs") * gi(c, "cs")).sum::<i64>() as f64 / (nr * nc) as f64;
    let mut lim = if nrules <= 2 { 0.9 } else { 0.8 };
    if grid_nh > 0 && cells.iter().filter(|c| gi(c, "r") == 0).map(|c| gi(c, "cs")).sum::<i64>() == nc {
        lim = 0.6;
    }
    if cover < lim {
        return false;
    }
    let mut wide = 0;
    for k in 0..nc {
        let cs: Vec<&V> = cells.iter().filter(|c| gi(c, "c") == k && gi(c, "cs") == 1).collect();
        if cs.len() < 2 {
            continue;
        }
        if cs.iter().all(|c| { let t = ttxt(c); clen(&t) <= 1 && !s_isalnum(&t) }) {
            return false;
        }
        let mut ws: Vec<f64> = cs.iter().map(|c| { let b = c.bx("bbox"); b[2] - b[0] }).collect();
        ws.sort_by(|a, b| a.partial_cmp(b).unwrap());
        let mut ns: Vec<usize> = cs.iter().map(|c| clen(&pyre::sub(r"\s", "", &ttxt(c)))).collect();
        ns.sort();
        let q = (0.75 * (cs.len() as f64 - 1.0)) as usize;
        if ws[q] >= 0.3 * width && ns[q] > 18 {
            wide += 1;
        }
    }
    if wide >= 2 && (nrules >= 4 || grid_nh > 0) && nc >= 3 && nr >= 3 && super::xmain::hcx("pdfgrid") {
        let mut fst: Vec<usize> = cells.iter().filter(|c| gi(c, "c") == 0 && gi(c, "cs") == 1).map(|c| clen(&pyre::sub(r"\s", "", &ttxt(c)))).collect();
        fst.sort();
        return !fst.is_empty() && fst[fst.len() / 2] <= 15;
    }
    wide < 2
}
pub struct RuleOut {
    pub tables: Vec<V>,
    pub used: HashSet<usize>,
    pub absorbed: Vec<V>,
}
#[allow(clippy::too_many_arguments)]
pub fn find_rule_tables(cx: &Ctx, segs: &[V], edges_h: &[Edge], edges_v: &[Edge], tables: &[V], w: f64, h: f64, body_size: f64, objs: &[Obj]) -> RuleOut {
    let mut out: Vec<V> = vec![];
    let mut used: HashSet<usize> = HashSet::new();
    let mut absorbed: Vec<V> = vec![];
    let mut groups: Vec<(Vec<Bb>, Vec<usize>)> = vec![];
    let hcx = super::xmain::hcx;
    let (ruletop, tabtail, pgrid) = (hcx("pdfruletop"), hcx("pdftabtail"), hcx("pdfgrid"));
    for mut g in hrule_groups(edges_h, tables, w) {
        g.sort_by(|a, b| a[1].partial_cmp(&b[1]).unwrap());
        let mut cur = vec![g[0]];
        let mut fcut: Vec<usize> = vec![];
        let sided = |a: &Bb, b: &Bb| -> bool {
            let at = |x: f64| objs.iter().any(|o| {
                let q = &o.b;
                q[1] <= a[1] + 4.0 && q[3] >= b[1] - 4.0 && ((q[2] - q[0] <= 3.0 && (q[0] - x).abs() <= 4.0) || (o.stroke && o.kind == 0 && pmin((q[0] - x).abs(), (q[2] - x).abs()) <= 4.0))
            });
            at(a[0]) && at(a[2])
        };
        let side: Vec<bool> = if pgrid { g.windows(2).map(|w| sided(&w[0], &w[1])).collect() } else { vec![] };
        for (q, r) in g[1..].iter().enumerate() {
            let mut here = false;
            if 0 < q && q + 1 < side.len() && side[q - 1] && side[q + 1] && !side[q] {
                if (q >= 2 && side[q - 2]) || (q + 2 < side.len() && side[q + 2]) {
                    here = true;
                } else {
                    groups.push((std::mem::take(&mut cur), std::mem::take(&mut fcut)));
                    cur = vec![*r];
                    continue;
                }
            }
            let band = [r[0] - 2.0, cur.last().unwrap()[1], r[2] + 2.0, r[1]];
            let mut prose = 0;
            let mut title: Option<f64> = None;
            let mut under = false;
            let in_band: Vec<V> = segs.iter().filter(|s| frac_inside(&sb(s), &band) > 0.8).cloned().collect();
            for row in seg_rows(&in_band) {
                if row.segs.len() == 1 && (sb(&row.segs[0])[2] - sb(&row.segs[0])[0]) >= 0.85 * (r[2] - r[0])
                    && !(super::xmain::hcx("pdffigrow") && figure_line(&row.segs[0]))
                {
                    prose += 1;
                }
                if row.segs.len() == 1 && ruletop && (super::xp::title_line(&row.segs[0], body_size)
                    || ((cur.len() == 1 || title.is_some()) && !under && pyre::is_search(r"[.。]\s*$", &row.segs[0].st("text")) && (sb(&row.segs[0])[0] - r[0]).abs() <= 1.5 * body_size)) {
                    title = Some(row.bbox[3]);
                    under = false;
                } else {
                    under = true;
                }
            }
            if let (Some(ty), true) = (title, prose < 2) {
                groups.push((std::mem::take(&mut cur), std::mem::take(&mut fcut)));
                cur = if under { vec![[r[0], ty + 0.5, r[2], ty + 0.5], *r] } else { vec![*r] };
                if here && under {
                    fcut.push(1);
                }
                continue;
            }
            if prose >= 2 {
                groups.push((std::mem::take(&mut cur), std::mem::take(&mut fcut)));
                cur = vec![*r];
            } else {
                if here {
                    fcut.push(cur.len());
                }
                cur.push(*r);
            }
        }
        groups.push((cur, fcut));
    }
    let mut todo: std::collections::VecDeque<(Vec<Bb>, Vec<usize>)> = groups.into();
    let mut last: Option<(Vec<Bb>, Vec<usize>, usize)> = None;
    loop {
        if let Some((g, cut, n)) = last.take() {
            if out.len() == n && !cut.is_empty() {
                let mut at = cut.clone();
                at.push(g.len());
                let mut a = 0;
                let mut parts = vec![];
                for b in at {
                    parts.push((g[a..b].to_vec(), vec![]));
                    a = b;
                }
                for p in parts.into_iter().rev() {
                    todo.push_front(p);
                }
            }
        }
        let Some((g0, cut)) = todo.pop_front() else { break };
        last = Some((g0.clone(), cut, out.len()));
        let mut g = g0;
        if g.len() == 1 && tabtail {
            let b0 = g[0];
            let pr = edges_h.iter().filter(|e| b0[0] + 6.0 < e.x0 && (e.x1 - b0[2]).abs() < 6.0 && e.x1 - e.x0 >= 0.4 * (b0[2] - b0[0]) && b0[1] + 6.0 < e.top && e.top < b0[1] + 6.0 * body_size).map(|e| e.top).fold(f64::INFINITY, pmin);
            if pr.is_finite() {
                g = vec![b0, [b0[0], pr, b0[2], pr]];
            }
        }
        if g.len() < 2 {
            continue;
        }
        if ruletop {
            g = super::xp::label_line_above(g, segs, &used);
        }
        if tabtail {
            g = super::xp::rows_below(g, segs, &used);
        }
        let x0 = g.iter().map(|b| b[0]).fold(f64::INFINITY, pmin);
        let x1 = g.iter().map(|b| b[2]).fold(f64::NEG_INFINITY, pmax);
        let top = g[0][1];
        let mut bot = g.last().unwrap()[1];
        if bot - top < 8.0 {
            continue;
        }
        let region = [x0 - 2.0, top - 1.0, x1 + 2.0, bot + 1.0];
        let others: Vec<&Edge> = edges_h.iter().filter(|e| region[1] + 2.0 < e.top && e.top < region[3] - 2.0 && e.x0 >= x0 - 2.0 && e.x1 <= x1 + 2.0 && (e.x1 - e.x0) >= 0.2 * (x1 - x0) && (e.x1 - e.x0) < 0.8 * (x1 - x0)).collect();
        let stacked = others.iter().enumerate().any(|(i, a)| others[i + 1..].iter().any(|b2| (a.x0 - b2.x0).abs() < 4.0 && (a.x1 - b2.x1).abs() < 4.0 && (a.top - b2.top).abs() > 4.0));
        if stacked {
            continue;
        }
        let mut orig: Vec<V> = segs.iter().filter(|s| !used.contains(&super::st::pid(s)) && frac_inside(&sb(s), &region) > 0.8).cloned().collect();
        let inner: Vec<V> = tables.iter().filter(|t| contains(&region, &t.bx("bbox"), 3.0) && !absorbed.iter().any(|a| a.ptr_eq(t))).cloned().collect();
        let mut rule_ys: Vec<f64> = g.iter().map(|b| b[1]).collect();
        rule_ys.extend(edges_h.iter().filter(|ed| (ed.x0 - x0).abs() <= 6.0 && (ed.x1 - x1).abs() <= 6.0).map(|ed| ed.top));
        let absorbable = |t2: &V| -> bool {
            let tb = t2.bx("bbox");
            if tb[2] - tb[0] >= (x1 - x0) - 8.0 {
                return false;
            }
            let c2 = t2.gl("cells");
            let ys2 = cluster_vals(&c2.iter().map(|c| c.bx("bbox")[1]).chain(c2.iter().map(|c| c.bx("bbox")[3])).collect::<Vec<_>>(), 2.5);
            if ys2.iter().all(|y| rule_ys.iter().any(|ry| (y - ry).abs() <= 3.0)) {
                return true;
            }
            let ry = cluster_vals(&c2.iter().map(|c| (c.bx("bbox")[1] + c.bx("bbox")[3]) / 2.0).collect::<Vec<_>>(), 2.5);
            let side: Vec<&V> = orig.iter().filter(|s| frac_inside(&sb(s), &expand(&tb, 1.0)) == 0.0).collect();
            let hit = ry.iter().filter(|&&y| side.iter().any(|s| sb(s)[1] - 1.0 <= y && y <= sb(s)[3] + 1.0)).count();
            ry.len() >= 3 && hit as f64 >= 0.8 * ry.len() as f64
        };
        if inner.iter().any(|t2| !absorbable(t2)) {
            continue;
        }
        let mut inner_lines: Vec<V> = vec![];
        for t in &inner {
            for c in t.gl("cells") {
                for ln in lines_of(&c) {
                    let d = ln.copy();
                    d.setk("nchar", it(clen(&pyre::sub(r"\s", "", &ln.st("text"))) as i64));
                    inner_lines.push(d);
                }
            }
        }
        if orig.len() + inner_lines.len() < 3 {
            continue;
        }
        let mut ins: Vec<V> = orig.iter().flat_map(|s| resplit(cx, s, 0.6)).collect();
        ins.extend(inner_lines.iter().cloned());
        let mut rows = seg_rows(&ins);
        let msz = median(&ins.iter().map(|s| s.f("size")).collect::<Vec<_>>(), body_size);
        for k in 1..rows.len() {
            let r = &rows[k];
            if r.segs.iter().map(|s| s.f("size")).fold(f64::NEG_INFINITY, pmax) >= 1.3 * msz && r.segs.len() == 1 {
                let cut_y = r.bbox[1];
                g.retain(|b| b[1] <= cut_y);
                bot = if g.is_empty() { cut_y } else { g.iter().map(|b| b[1]).fold(f64::NEG_INFINITY, pmax) };
                rows = rows[..k].iter().filter(|rr| rr.bbox[3] <= bot + 1.0).cloned().collect();
                ins = rows.iter().flat_map(|rr| rr.segs.clone()).collect();
                orig.retain(|s| sb(s)[3] <= bot + 1.0);
                break;
            }
        }
        if g.len() < 2 || rows.is_empty() {
            continue;
        }
        if rows.len() < 2 {
            continue;
        }
        let sz = median(&ins.iter().map(|s| s.f("size")).collect::<Vec<_>>(), body_size);
        let slack = std::cmp::max(0, (0.25 * rows.len() as f64) as i64);
        let mut rv = rivers(&rows_segs(&rows), x0, x1, pmax(5.0, 0.7 * sz), slack);
        if pgrid && slack > 0 {
            let from = rv.last().map_or(x0, |r| r.1);
            rv.extend(rivers(&rows_segs(&rows), from, x1, pmax(5.0, 0.7 * sz), 0));
        }
        if g.len() >= 3 && pgrid {
            let hl: Vec<&SRow> = rows.iter().filter(|r| (r.bbox[1] + r.bbox[3]) / 2.0 < g[1][1]).collect();
            if hl.len() == 1 && hl[0].segs.len() > rv.len() + 1 {
                for (mg, sl) in [(0.4 * sz, slack), (pmax(5.0, 0.7 * sz), 0), (0.4 * sz, 0)] {
                    let rv2 = rivers(&rows_segs(&rows), x0, x1, mg, sl);
                    if rv2.len() + 1 == hl[0].segs.len() {
                        rv = rv2;
                        break;
                    }
                }
            }
        }
        let vx: Vec<f64> = edges_v.iter().filter(|e| x0 + 3.0 < e.x0 && e.x0 < x1 - 3.0 && e.top >= top - 3.0 && e.bottom <= bot + 3.0 && (e.bottom - e.top) >= 0.6 * (bot - top)).map(|e| (e.x0 + e.x1) / 2.0).collect();
        let rseg = rows_segs(&rows);
        let mut cv: Vec<f64> = rv.iter().map(|&(r0, r1)| best_cut(&rseg, r0, r1)).collect();
        cv.extend(vx.iter().copied());
        let mut cuts = cluster_vals(&cv, 4.0);
        let mut edges_l = vec![x0];
        edges_l.extend(cuts.iter().copied());
        edges_l.push(x1);
        let ne = edges_l.len();
        let mut usedc: Vec<bool> = (0..ne - 1)
            .map(|i| {
                rows.iter().any(|r| r.segs.iter().any(|s| {
                    let b = sb(s);
                    let cxm = (b[0] + b[2]) / 2.0;
                    edges_l[i] <= cxm && cxm < edges_l[i + 1] + if i == ne - 2 { 1e-6 } else { 0.0 }
                }))
            })
            .collect();
        while !cuts.is_empty() && !usedc[0] {
            cuts.remove(0);
            usedc.remove(0);
        }
        while !cuts.is_empty() && !usedc[usedc.len() - 1] {
            cuts.pop();
            usedc.pop();
        }
        if cuts.is_empty() {
            continue;
        }
        let segs_all: Vec<V> = rows.iter().flat_map(|r| r.segs.clone()).collect();
        let mut few = false;
        if vx.is_empty() {
            if med_i(&segs_all.iter().map(|s| gi(s, "nchar") as f64).collect::<Vec<_>>()) > 45.0 {
                continue;
            }
            let multi = rows.iter().filter(|r| r.segs.len() >= 2).count();
            few = (multi as f64) < pmax(2.0, 0.4 * rows.len() as f64);
            if few && !(pgrid && g.len() >= 3) {
                continue;
            }
        }
        let mut bands: Option<Vec<(f64, f64)>> = None;
        if g.len() == 2 && vx.len() >= 2 {
            bands = Some(vec![(g[0][1], g[1][1])]);
        }
        if g.len() >= 4 {
            let ys: Vec<f64> = g.iter().map(|b| b[1]).collect();
            let cand: Vec<(f64, f64)> = (0..ys.len() - 1).map(|i| (ys[i], ys[i + 1])).collect();
            let cand: Vec<(f64, f64)> = cand.into_iter().filter(|c| rows.iter().any(|r| c.0 <= (r.bbox[1] + r.bbox[3]) / 2.0 && (r.bbox[1] + r.bbox[3]) / 2.0 <= c.1)).collect();
            if cand.len() >= 3 {
                bands = Some(cand);
            }
        }
        let mut bounds: Vec<(f64, f64)> = vec![];
        let mut a = x0;
        for &c in &cuts {
            bounds.push((a, c));
            a = c;
        }
        bounds.push((a, x1));
        let mut gt: Option<super::xp::GridT> = None;
        if pgrid && vx.is_empty() && inner.is_empty() {
            let above = |g: &[Bb]| rows.iter().filter(|r| (r.bbox[1] + r.bbox[3]) / 2.0 < g[1][1]).count();
            let lone = super::xp::lone_first(&rows);
            let lone0 = rows[0].segs.len() == 1 && rows[1].segs.len() >= 2;
            if let Some(oc) = super::xp::order_cols(&rows, if g.len() >= 3 && !lone { above(&g) } else { super::xp::bold_head(&rows) }, x0, x1) {
                bounds = oc;
            }
            let grouped = bands.as_ref().map_or(false, |b| super::xp::many_rows(&rows, b, &bounds, sz, hcx("pdfgrouprows")));
            if super::xp::no_table(&rows, &bounds, 0) {
                continue;
            }
            if bands.is_none() || lone0 || grouped {
                let nh = if g.len() >= 3 && !(bands.is_some() && lone) { rows.iter().filter(|r| (r.bbox[1] + r.bbox[3]) / 2.0 < g[1][1]).count() } else { super::xp::bold_head(&rows) };
                gt = super::xp::grid_table(cx, &rows, &bounds, sz, nh, "rules", &g[1..g.len() - 1].iter().map(|b| b[1]).collect::<Vec<_>>()).filter(|q| plausible_rule_table(&q.t, g.len(), false, x1 - x0, Some(region), objs, Some((w, h)), q.nh));
                if gt.is_none() && grouped {
                    bands = None;
                }
                if few && gt.is_some() {
                    let t = &gt.as_ref().unwrap().t;
                    let mut fr: HashMap<i64, usize> = HashMap::new();
                    for c in t.gl("cells") {
                        if c.get("paras").map_or(false, |p| p.seq().iter().any(|x| x.seq().iter().any(|l| !strip(&l.st("text")).is_empty()))) {
                            *fr.entry(gi(&c, "r")).or_insert(0) += 1;
                        }
                    }
                    if (fr.values().filter(|&&n| n >= 2).count() as f64) < pmax(2.0, 0.5 * gi(t, "nrows") as f64) {
                        gt = None;
                    }
                }
            }
            if gt.is_none() {
                bounds = super::xp::merge_split_cols(&rows, &bounds);
            }
        }
        if gt.is_none() && vx.is_empty() && few {
            let ruled = bands.as_ref().map_or(false, |bs| {
                let n = bs
                    .iter()
                    .filter(|(b0, b1)| {
                        let cs: HashSet<usize> = segs_all
                            .iter()
                            .map(sb)
                            .filter(|b| *b0 <= (b[1] + b[3]) / 2.0 && (b[1] + b[3]) / 2.0 <= *b1)
                            .map(|b| {
                                let d = |i: usize| (bounds[i].0 + bounds[i].1 - b[0] - b[2]).abs();
                                (1..bounds.len()).fold(0, |m, i| if d(i) < d(m) { i } else { m })
                            })
                            .collect();
                        cs.len() >= 2
                    })
                    .count();
                n as f64 >= 0.6 * bs.len() as f64
            });
            if !ruled {
                continue;
            }
        }
        let t = match &gt {
            Some(q) => q.t.clone(),
            None => {
                let t = build_text_table(&rows, &bounds, "rules", bands.as_deref(), None);
                if !plausible_rule_table(&t, g.len(), vx.len() >= 2, x1 - x0, Some(region), objs, Some((w, h)), 0) {
                    continue;
                }
                t
            }
        };
        if (vx.is_empty() || gi(&t, "nrows") <= 3) && hcx("pdfeqtable") && super::xp::equation(&t) {
            t.setk("kind", st("eq"));
            t.setk("eq", super::xp::eq_lines(cx, &rows));
        }
        let sbb = ub(&ins);
        let mut ys: Vec<f64> = g.iter().map(|b| b[1]).collect();
        for tb in tables {
            let b = tb.bx("bbox");
            if h_overlap(&b, &[x0, 0.0, x1, 0.0]) > 0.0 {
                ys.push(b[1]);
                ys.push(b[3]);
            }
        }
        let t_top = ys.iter().copied().filter(|&y| y <= sbb[1] + 1.0).fold(None, |a: Option<f64>, y| Some(a.map_or(y, |m| pmax(m, y)))).unwrap_or(sbb[1]);
        let t_bot = ys.iter().copied().filter(|&y| y >= sbb[3] - 1.0).fold(None, |a: Option<f64>, y| Some(a.map_or(y, |m| pmin(m, y)))).unwrap_or(sbb[3]);
        t.setk("bbox", bbt([x0, t_top, x1, t_bot]));
        match &gt {
            Some(q) if q.nh > 0 => super::xp::set_header(&t, q.nh),
            _ => mark_header(&t),
        }
        out.push(t.clone());
        for s in &orig {
            used.insert(super::st::pid(s));
        }
        let tbx = expand(&t.bx("bbox"), 3.0);
        let keep_inner: Vec<V> = inner.iter().filter(|t2| contains(&tbx, &t2.bx("bbox"), 1.0)).cloned().collect();
        absorbed.extend(keep_inner.iter().cloned());
        if keep_inner.len() < inner.len() {
            let mut drop: HashSet<usize> = HashSet::new();
            for t2 in inner.iter().filter(|t2| !keep_inner.iter().any(|k| k.ptr_eq(t2))) {
                for c in t2.gl("cells") {
                    for ln in lines_of(&c) {
                        drop.insert(super::st::pid(&ln));
                    }
                }
            }
            if !drop.is_empty() {
                out.pop();
                let ins2: Vec<V> = ins
                    .iter()
                    .filter(|s| !drop.contains(&super::st::pid(s)) && !inner.iter().filter(|t2| !keep_inner.iter().any(|k| k.ptr_eq(t2))).any(|t2| frac_inside(&sb(s), &t2.bx("bbox")) > 0.8))
                    .cloned()
                    .collect();
                let rows2 = seg_rows(&ins2);
                if !rows2.is_empty() {
                    let t2 = build_text_table(&rows2, &bounds, "rules", bands.as_deref(), None);
                    t2.setk("bbox", bbt([x0, t_top, x1, t_bot]));
                    mark_header(&t2);
                    out.push(t2);
                }
            }
        }
    }
    RuleOut { tables: out, used, absorbed }
}
fn same_cols(a: &SRow, b: &SRow) -> bool {
    let keys = |r: &SRow| -> Vec<(f64, f64, f64)> { r.segs.iter().map(|s| { let b = sb(s); (b[0], b[2], (b[0] + b[2]) / 2.0) }).collect() };
    let (ka, kb) = (keys(a), keys(b));
    let hit = kb.iter().filter(|x| ka.iter().any(|y| (x.0 - y.0).abs() < 4.0 || (x.1 - y.1).abs() < 4.0 || (x.2 - y.2).abs() < 4.0)).count();
    hit as f64 >= 0.7 * std::cmp::max(ka.len(), kb.len()) as f64
}
fn card_start(run: &[SRow], cb: &[(f64, f64)]) -> Option<usize> {
    if !hcx_flag("pdfcards") {
        return None;
    }
    let nc = cb.len();
    let col_of = |s: &V| -> usize {
        let b = sb(s);
        let x = (b[0] + b[2]) / 2.0;
        for (i, (_a, bb)) in cb.iter().enumerate() {
            if x <= *bb {
                return i;
            }
        }
        nc - 1
    };
    for k in 0..2usize {
        if run.len() <= k {
            return None;
        }
        let body = &run[k..];
        if body.len() < 3 {
            return None;
        }
        let segs: Vec<V> = body.iter().flat_map(|r| r.segs.clone()).collect();
        if segs.iter().any(|s| numtxt(&s.st("text"))) {
            continue;
        }
        if body.windows(2).any(|w| w[1].bbox[1] - w[0].bbox[3] > 0.6 * pmax(4.0, w[0].bbox[3] - w[0].bbox[1])) {
            continue;
        }
        let mut cols: Vec<(usize, Vec<V>)> = vec![];
        for s in &segs {
            let c = col_of(s);
            match cols.iter_mut().find(|e| e.0 == c) {
                Some(e) => e.1.push(s.clone()),
                None => cols.push((c, vec![s.clone()])),
            }
        }
        let mut good = 0;
        let mut ok = true;
        for (_, cs) in &cols {
            if cs.len() < 3 {
                if cs.len() == 2 && good > 0 {
                    continue;
                }
                ok = false;
                break;
            }
            let cxs: Vec<f64> = cs.iter().map(|s| { let b = sb(s); (b[0] + b[2]) / 2.0 }).collect();
            let x0s: Vec<f64> = cs.iter().map(|s| sb(s)[0]).collect();
            let wc = cs.iter().filter(|s| split_ws(&s.st("text")).len() >= 3).count();
            let rng = |v: &Vec<f64>| v.iter().cloned().fold(f64::NEG_INFINITY, pmax) - v.iter().cloned().fold(f64::INFINITY, pmin);
            if rng(&cxs) > 3.0 || rng(&x0s) < 4.0 || (wc as f64) < 0.7 * cs.len() as f64 {
                ok = false;
                break;
            }
            good += 1;
        }
        if ok && good >= 2 {
            return Some(k);
        }
    }
    None
}
pub fn find_aligned_tables(cx: &Ctx, segs: &[V], w: f64, _h: f64, body_size: f64, anchored: bool) -> (Vec<V>, HashSet<usize>) {
    let mut out: Vec<V> = vec![];
    let mut used: HashSet<usize> = HashSet::new();
    let free: Vec<V> = segs.iter().filter(|s| !s.tr("rotated")).cloned().collect();
    let rows = seg_rows(&free);
    let mut i = 0;
    while i < rows.len() {
        if rows[i].segs.len() < 2 {
            i += 1;
            continue;
        }
        let mut j = i + 1;
        let mut run: Vec<SRow> = vec![rows[i].clone()];
        let mut gaps: Vec<f64> = vec![];
        while j < rows.len() {
            let r = &rows[j];
            let prev = run.last().unwrap();
            let h = pmax(4.0, prev.bbox[3] - prev.bbox[1]);
            let gap = r.bbox[1] - prev.bbox[3];
            let lim = if !gaps.is_empty() {
                if anchored { pmax(1.8 * h, 1.5 * median(&gaps, 0.0)) } else { pmax(1.8 * h, 1.35 * gaps.iter().cloned().fold(f64::NEG_INFINITY, pmax)) }
            } else if r.segs.len() >= 3 && prev.segs.len() >= 3 && same_cols(prev, r) {
                8.0 * h
            } else if anchored {
                4.0 * h
            } else {
                1.8 * h
            };
            if gap > lim {
                break;
            }
            if r.segs.len() >= 2 {
                run.push(r.clone());
                gaps.push(pmax(gap, 0.0));
                j += 1;
                continue;
            }
            if gi(&r.segs[0], "nchar") <= 20 && j + 1 < rows.len() && rows[j + 1].segs.len() >= 2 && rows[j + 1].bbox[1] - r.bbox[3] <= 1.8 * h {
                run.push(r.clone());
                j += 1;
                continue;
            }
            break;
        }
        if run.len() >= 3 {
            let rids: Vec<usize> = run.iter().flat_map(|r| r.segs.iter().map(super::st::pid)).collect();
            if super::xmain::hcx("pdfgrid") {
                run = super::xp::split_aligned(cx, &run);
            }
            let all: Vec<V> = run.iter().flat_map(|r| r.segs.clone()).collect();
            let xs0 = all.iter().map(|s| sb(s)[0]).fold(f64::INFINITY, pmin);
            let xs1 = all.iter().map(|s| sb(s)[2]).fold(f64::NEG_INFINITY, pmax);
            let sz = median(&all.iter().map(|s| s.f("size")).collect::<Vec<_>>(), body_size);
            let rseg = rows_segs(&run);
            let rv = rivers(&rseg, xs0, xs1, pmax(6.0, 1.0 * sz), 0);
            if !rv.is_empty() && accept_alignment(&run, &rv, w) {
                let cb = col_bounds(&rv, xs0, xs1, Some(&rseg));
                if super::xmain::hcx("pdfgrid") && super::xp::no_table(&run, &cb, 0) {
                    i = j;
                    continue;
                }
                let t = build_text_table(&run, &cb, "aligned", None, card_start(&run, &cb));
                if super::xmain::hcx("pdfeqtable") && super::xp::equation(&t) {
                    t.setk("kind", st("eq"));
                    t.setk("eq", super::xp::eq_lines(cx, &run));
                } else if super::xmain::hcx("pdfgrid") {
                    super::xp::join_wrapped(&t, sz);
                }
                t.setk("_run", lst(run.iter().map(|r| dd(vec![("bbox", bbt(r.bbox)), ("segs", lst(r.segs.clone()))])).collect()));
                t.setk("_oids", lst(rids.iter().map(|i| it(*i as i64)).collect()));
                t.setk("_bounds", lst(cb.iter().map(|(a, b)| tuple(vec![fl(*a), fl(*b)])).collect()));
                mark_header(&t);
                t.setk("_segs", lst(all.clone()));
                out.push(t);
                used.extend(rids);
                i = j;
                continue;
            }
        }
        i += 1;
    }
    (out, used)
}

pub fn srow_from_v(v: &V) -> SRow {
    SRow { bbox: v.bx("bbox"), segs: v.gl("segs") }
}
pub fn bounds_from_v(v: &V) -> Vec<(f64, f64)> {
    v.seq().iter().map(|t| { let s = t.seq(); (num(&s[0]), num(&s[1])) }).collect()
}
pub fn srow_to_v(r: &SRow) -> V {
    dd(vec![("bbox", bbt(r.bbox)), ("segs", lst(r.segs.clone()))])
}
fn split_at_edges(cx: &Ctx, seg: &V, xs: &[f64]) -> Vec<V> {
    let chars = seg_chars(seg);
    if chars.is_empty() {
        return vec![seg.clone()];
    }
    let mut groups: Vec<Vec<usize>> = vec![vec![]];
    let mut prev: Option<usize> = None;
    for &c in &chars {
        let ch = cx.c(c);
        if let Some(p) = prev {
            if ch.solid() {
                let pc = cx.c(p);
                let gap = ch.x0 - pc.x1;
                if gap > 0.15 * pmax(3.0, pmin(pc.size, ch.size)) && xs.iter().any(|&x| pc.x0 + 0.5 * (pc.x1 - pc.x0) < x && x < ch.x0 + 0.5 * (ch.x1 - ch.x0)) {
                    groups.push(vec![]);
                }
            }
        }
        groups.last_mut().unwrap().push(c);
        if ch.solid() {
            prev = Some(c);
        }
    }
    if groups.len() == 1 {
        return vec![seg.clone()];
    }
    groups.iter().filter_map(|g| make_seg(cx, g)).collect()
}
fn rebuild_on_grid(cx: &Ctx, t: &V, xs: &[f64]) -> Option<V> {
    let tsegs = t.gl("_segs");
    let inner: Vec<f64> = xs[1..xs.len() - 1].to_vec();
    let pieces: Vec<V> = tsegs.iter().flat_map(|s| split_at_edges(cx, s, &inner)).collect();
    if pieces.len() == tsegs.len() {
        return None;
    }
    let nc = xs.len() as i64 - 1;
    let rows = seg_rows(&pieces);
    let mut cells: Vec<((i64, i64), Vec<V>)> = vec![];
    for (ri, r) in rows.iter().enumerate() {
        for q in &r.segs {
            let b = sb(q);
            let cxm = (b[0] + b[2]) / 2.0;
            let k = std::cmp::max(0, std::cmp::min(nc - 1, xs.iter().filter(|&&x| x < cxm).count() as i64 - 1));
            let key = (ri as i64, k);
            match cells.iter_mut().find(|e| e.0 == key) {
                Some(e) => e.1.push(q.clone()),
                None => cells.push((key, vec![q.clone()])),
            }
        }
    }
    let mut out: Vec<V> = vec![];
    for ((ri, k), mut ls) in cells {
        ls.sort_by(|a, b| (sb(a)[1], sb(a)[0]).partial_cmp(&(sb(b)[1], sb(b)[0])).unwrap());
        out.push(dd(vec![("r", it(ri)), ("c", it(k)), ("rs", it(1)), ("cs", it(1)), ("bbox", bbt(ub(&ls))), ("paras", lst(vec![lst(ls.iter().map(line_).collect())])), ("header", V::Bool(false))]));
    }
    let cset: HashSet<i64> = out.iter().map(|c| gi(c, "c")).collect();
    if cset.len() < 2 {
        return None;
    }
    let t2 = t.copy();
    t2.setk("cells", lst(out));
    t2.setk("nrows", it(rows.len() as i64));
    t2.setk("ncols", it(nc));
    Some(t2)
}
pub fn merge_continuations(cx: &Ctx, tables: Vec<V>, segs: &[V]) -> Vec<V> {
    let mut tables = tables;
    tables.sort_by(|a, b| a.bx("bbox")[1].partial_cmp(&b.bx("bbox")[1]).unwrap());
    let mut out: Vec<V> = vec![];
    for t0 in tables {
        let mut t = t0;
        if let Some(p) = out.last().cloned() {
            let tk = t.st("kind").to_string();
            if (tk == "aligned" || tk == "rules") && &*p.st("kind") == "ruled" {
                let (pb, tb) = (p.bx("bbox"), t.bx("bbox"));
                let gap = tb[1] - pb[3];
                let between = segs.iter().any(|s| { let b = sb(s); b[1] >= pb[3] - 1.0 && b[3] <= tb[1] + 1.0 && h_overlap(&b, &tb) > 0.0 });
                let row_h = (tb[3] - tb[1]) / std::cmp::max(1, gi(&t, "nrows")) as f64;
                if -2.0 <= gap && gap < pmax(20.0, 1.5 * row_h) && !between && h_overlap(&pb, &tb) > 0.8 * (tb[2] - tb[0]) {
                    let pc = p.gl("cells");
                    let xs = cluster_vals(&pc.iter().map(|c| c.bx("bbox")[0]).chain(pc.iter().map(|c| c.bx("bbox")[2])).collect::<Vec<_>>(), 2.5);
                    let mut ok = true;
                    let mut mapping: Vec<(i64, i64)> = vec![];
                    for c in t.gl("cells") {
                        if c.tr("hole") {
                            continue;
                        }
                        let cb = c.bx("bbox");
                        let cxm = (cb[0] + cb[2]) / 2.0;
                        let k = std::cmp::max(0, std::cmp::min(xs.len() as i64 - 2, xs.iter().filter(|&&x| x < cxm).count() as i64 - 1));
                        let ck = gi(&c, "c");
                        match mapping.iter_mut().find(|m| m.0 == ck) {
                            Some(m) => {
                                if m.1 != k {
                                    ok = false;
                                }
                                m.1 = k;
                            }
                            None => mapping.push((ck, k)),
                        }
                    }
                    let pn = gi(&p, "ncols");
                    if (!ok || (mapping.len() as f64) < 0.7 * pn as f64) && t.tr("_segs") && xs.len() as i64 - 1 == pn {
                        if let Some(t2) = rebuild_on_grid(cx, &t, &xs) {
                            t = t2;
                            mapping = vec![];
                            for c in t.gl("cells") {
                                if !c.tr("hole") {
                                    let ck = gi(&c, "c");
                                    match mapping.iter_mut().find(|m| m.0 == ck) {
                                        Some(m) => m.1 = ck,
                                        None => mapping.push((ck, ck)),
                                    }
                                }
                            }
                            ok = true;
                        }
                    }
                    let vset: HashSet<i64> = mapping.iter().map(|m| m.1).collect();
                    if ok && vset.len() == mapping.len() && mapping.len() >= 2 {
                        let mut base = gi(&p, "nrows");
                        let mut rows_used: std::collections::BTreeMap<i64, Vec<(i64, V)>> = Default::default();
                        for c in t.gl("cells") {
                            if c.tr("hole") {
                                continue;
                            }
                            let k = mapping.iter().find(|m| m.0 == gi(&c, "c")).unwrap().1;
                            let e = rows_used.entry(gi(&c, "r")).or_default();
                            match e.iter_mut().find(|x| x.0 == k) {
                                Some(x) => x.1 = c.clone(),
                                None => e.push((k, c.clone())),
                            }
                        }
                        let pcells = p.g("cells");
                        for (r, row) in &rows_used {
                            for k in 0..pn {
                                let c = match row.iter().find(|x| x.0 == k) {
                                    Some(x) => x.1.clone(),
                                    None => dd(vec![("c", it(k)), ("paras", lst(vec![])), ("hole", V::Bool(true)), ("bbox", tuple(vec![fl(xs[k as usize]), fl(tb[1]), fl(xs[k as usize + 1]), fl(tb[3])]))]),
                                };
                                let c = c.copy();
                                c.setk("r", it(base + r));
                                c.setk("c", it(k));
                                c.setk("rs", it(1));
                                c.setk("cs", it(1));
                                c.setk("header", V::Bool(false));
                                pcells.push(c);
                            }
                            base += 0;
                        }
                        p.setk("nrows", it(gi(&p, "nrows") + rows_used.len() as i64));
                        let mut order: Vec<i64> = p.gl("cells").iter().map(|c| gi(c, "r")).collect();
                        order.sort();
                        order.dedup();
                        for c in p.gl("cells") {
                            let r = gi(&c, "r");
                            c.setk("r", it(order.iter().position(|&x| x == r).unwrap() as i64));
                        }
                        p.setk("nrows", it(order.len() as i64));
                        p.setk("bbox", bbt(union_all(&[pb, tb]).unwrap()));
                        p.setk("kind", st("ruled+text"));
                        mark_header(&p);
                        continue;
                    }
                }
            }
        }
        out.push(t);
    }
    for t in &out {
        t.pop("_segs");
    }
    out
}
pub fn order_figure_text(segs: &[V]) -> Vec<V> {
    if segs.is_empty() {
        return vec![];
    }
    let n = segs.len();
    let mut parent: Vec<usize> = (0..n).collect();
    fn find(p: &mut Vec<usize>, mut a: usize) -> usize {
        while p[a] != a {
            p[a] = p[p[a]];
            a = p[a];
        }
        a
    }
    for i in 0..n {
        let a = sb(&segs[i]);
        let ha = a[3] - a[1];
        for j in i + 1..n {
            let b = sb(&segs[j]);
            let hb = b[3] - b[1];
            let h = pmax(1.0, pmin(ha, hb));
            let gap_y = pmax(b[1] - a[3], a[1] - b[3]);
            let same_row = v_overlap(&a, &b) > 0.5 * h;
            if same_row && pmax(b[0] - a[2], a[0] - b[2]) <= 0.8 * h {
                let (ra, rb) = (find(&mut parent, i), find(&mut parent, j));
                parent[ra] = rb;
            } else if !same_row && gap_y <= 0.8 * h && h_overlap(&a, &b) > 0.3 * pmin(a[2] - a[0], b[2] - b[0]) {
                let (ra, rb) = (find(&mut parent, i), find(&mut parent, j));
                parent[ra] = rb;
            }
        }
    }
    let mut groups: Vec<(usize, Vec<V>)> = vec![];
    for i in 0..n {
        let r = find(&mut parent, i);
        match groups.iter_mut().find(|g| g.0 == r) {
            Some(g) => g.1.push(segs[i].clone()),
            None => groups.push((r, vec![segs[i].clone()])),
        }
    }
    let mut blocks: Vec<(Bb, Vec<V>)> = groups.into_iter().map(|(_, g)| (ub(&g), g)).collect();
    blocks.sort_by(|a, b| a.0[1].partial_cmp(&b.0[1]).unwrap());
    let mut rows: Vec<(Bb, Vec<(Bb, Vec<V>)>)> = vec![];
    for b in blocks {
        if let Some(r) = rows.last_mut() {
            let rb = r.0;
            if v_overlap(&rb, &b.0) > 0.3 * pmin(rb[3] - rb[1], b.0[3] - b.0[1]) {
                r.0 = union_all(&[rb, b.0]).unwrap();
                r.1.push(b);
                continue;
            }
        }
        rows.push((b.0, vec![b]));
    }
    let mut out = vec![];
    for (_, mut bl) in rows {
        bl.sort_by(|a, b| a.0[0].partial_cmp(&b.0[0]).unwrap());
        for (_, mut g) in bl {
            g.sort_by(|a, b| {
                let ka = (round0(sb(a)[1] / 3.0) as f64, sb(a)[0]);
                let kb = (round0(sb(b)[1] / 3.0) as f64, sb(b)[0]);
                ka.partial_cmp(&kb).unwrap()
            });
            out.extend(g);
        }
    }
    out
}
pub fn vec_bullets(segs: &[V], objs: &[Obj]) {
    let v2 = super::xmain::hcx("pdfvecbullet2");
    let dots: Vec<&Obj> = objs.iter().filter(|o| (o.kind == 2 || o.kind == 0) && !o.white && ((o.fill && !o.stroke) || (v2 && o.kind == 2 && o.stroke && !o.fill))).collect();
    if dots.len() < 2 {
        return;
    }
    let off = if v2 { 0.42 } else { 0.3 };
    let mut hits: Vec<(V, f64, &Obj)> = vec![];
    for s in segs {
        let text = s.st("text");
        let lead = csl(lstrip(&text), 0, Some(1));
        let in_set = match lead.chars().next() { None => true, Some(c) => "•·▪■●○◦-–—*".contains(c) };
        if strip(&text).is_empty() || in_set {
            continue;
        }
        let b = sb(s);
        let sz = pmax(4.0, match s.get("size") { Some(v) if v.truthy() => num(&v), _ => 10.0 });
        for o in &dots {
            let (x0, t, x1, bt) = (o.b[0], o.b[1], o.b[2], o.b[3]);
            let (w, h) = (x1 - x0, bt - t);
            if !(0.15 * sz <= w && w <= 0.5 * sz && 0.15 * sz <= h && h <= 0.5 * sz) || pmax(w, h) > 1.6 * pmin(w, h) {
                continue;
            }
            let gap = b[0] - x1;
            if gap < 0.1 * sz || gap > 1.5 * sz {
                continue;
            }
            let fl_ = pmin(b[3] - b[1], 1.4 * sz);
            if ((t + bt) / 2.0 - (b[1] + fl_ / 2.0)).abs() > off * sz {
                continue;
            }
            if segs.iter().any(|o2| !o2.ptr_eq(s) && x0 - 1.5 * sz <= sb(o2)[2] && sb(o2)[2] <= x0 + 0.5 * sz && pmin(sb(o2)[3], b[3]) - pmax(sb(o2)[1], b[1]) > 0.5 * (b[3] - b[1])) {
                continue;
            }
            hits.push((s.clone(), x0, o));
            break;
        }
    }
    let mut byx: Vec<((i64, String), Vec<(V, &Obj)>)> = vec![];
    for (s, x0, o) in &hits {
        let key = (round0(x0 / 2.0), o.col.clone());
        match byx.iter_mut().find(|e| e.0 == key) {
            Some(e) => e.1.push((s.clone(), o)),
            None => byx.push((key, vec![(s.clone(), o)])),
        }
    }
    let mut okk: Vec<bool> = vec![false; byx.len()];
    for ki in 0..byx.len() {
        let k = byx[ki].0.clone();
        let mut near: Vec<V> = byx[ki].1.iter().map(|x| x.0.clone()).collect();
        for d in [-1i64, 1] {
            if let Some(e) = byx.iter().find(|e| e.0 == (k.0 + d, k.1.clone())) {
                near.extend(e.1.iter().map(|x| x.0.clone()));
            }
        }
        let ids: HashSet<usize> = near.iter().map(super::st::pid).collect();
        okk[ki] = ids.len() >= 2;
    }
    if v2 && okk.iter().any(|x| *x) {
        let wd = |o: &Obj| o.b[2] - o.b[0];
        let rf: Vec<f64> = byx.iter().zip(&okk).filter(|(_, k)| **k).flat_map(|(e, _)| e.1.iter().map(|x| wd(x.1))).collect();
        let cols: HashSet<String> = byx.iter().zip(&okk).filter(|(_, k)| **k).map(|(e, _)| e.0 .1.clone()).collect();
        for ki in 0..byx.len() {
            if !okk[ki] && cols.contains(&byx[ki].0 .1) && byx[ki].1.iter().all(|(_, o)| rf.iter().any(|w| (wd(o) - w).abs() <= 0.25 * w)) {
                okk[ki] = true;
            }
        }
    }
    for ki in 0..byx.len() {
        if !okk[ki] {
            continue;
        }
        for (s, o) in &byx[ki].1 {
            let text = s.st("text");
            if !text.starts_with('•') && !text.starts_with('◦') {
                s.setk("text", st(&format!("{} {}", if o.stroke && !o.fill { "◦" } else { "•" }, text)));
                let b = sb(s);
                s.setk("bbox", tuple(vec![fl(pmin(b[0], o.b[0])), fl(b[1]), fl(b[2]), fl(b[3])]));
                s.setk("nchar", it(match s.get("nchar") { Some(V::Int(i)) => i, _ => 0 } + 2));
            }
        }
    }
}
pub fn mark_checkboxes(segs: &[V], objs: &[Obj], tables: &[V]) {
    let mut sq: Vec<Bb> = vec![];
    let mut fills: Option<Vec<Bb>> = None;
    for o in objs {
        if !(o.kind == 0 || o.kind == 2) || !o.stroke || (o.fill && !o.white) {
            continue;
        }
        let b = o.b;
        let (w, h) = (b[2] - b[0], b[3] - b[1]);
        if w < 4.0 || h < 4.0 || (w - h).abs() > 0.15 * pmax(w, h) {
            continue;
        }
        if tables.iter().any(|t| frac_inside(&b, &t.bx("bbox")) > 0.5) {
            continue;
        }
        if fills.is_none() {
            fills = Some(objs.iter().filter(|f| f.fill && !f.white).map(|f| f.b).collect());
        }
        if fills.as_ref().unwrap().iter().any(|fb| (fb[0] - b[0]).abs() <= 1.0 && (fb[1] - b[1]).abs() <= 1.0 && (fb[2] - b[2]).abs() <= 1.0 && (fb[3] - b[3]).abs() <= 1.0) {
            continue;
        }
        sq.push(b);
    }
    if sq.is_empty() {
        return;
    }
    for (bi, b) in sq.iter().enumerate() {
        let mut best: Option<&V> = None;
        let mut bd: Option<f64> = None;
        for s in segs {
            let sbx = sb(s);
            let sz = s.f("size");
            if !(0.4 * sz <= b[2] - b[0] && b[2] - b[0] <= 2.0 * sz) {
                continue;
            }
            let cy = (sbx[1] + sbx[3]) / 2.0;
            if !(b[1] - 0.2 * sz <= cy && cy <= b[3] + 0.2 * sz) {
                continue;
            }
            let d = sbx[0] - b[2];
            if d < -0.5 || d > 3.0 * sz {
                continue;
            }
            if bd.is_none() || d < bd.unwrap() {
                best = Some(s);
                bd = Some(d);
            }
        }
        let Some(best) = best else { continue };
        let text = best.st("text");
        let lead = csl(lstrip(&text), 0, Some(1));
        let in_set = match lead.chars().next() { None => true, Some(c) => "☐☑☒".contains(c) };
        if in_set || list_marker(&text).is_some() {
            continue;
        }
        let bb = sb(best);
        if sq.iter().enumerate().any(|(oi, o)| oi != bi && (o[1] - b[1]).abs() < 1.0 && 0.0 < o[0] - b[2] && o[0] - b[2] < 20.0 * best.f("size") && o[0] > bb[0]) {
            continue;
        }
        best.setk("text", st(&format!("☐ {}", text)));
        best.setk("bbox", tuple(vec![fl(b[0]), fl(pmin(b[1], bb[1])), fl(bb[2]), fl(pmax(b[3], bb[3]))]));
    }
}
fn lum_ext(c: &Col) -> f64 {
    let v: Option<f64> = match c {
        Col::N(f) => Some(*f),
        Col::Seq(v) => match v.len() {
            1 => Some(v[0]),
            3 => Some(0.3 * v[0] + 0.59 * v[1] + 0.11 * v[2]),
            4 => Some((1.0 - v[3]) * (1.0 - (0.3 * v[0] + 0.59 * v[1] + 0.11 * v[2]))),
            _ => None,
        },
        _ => None,
    };
    v.unwrap_or(0.5)
}
pub fn drop_offset_copies(cx: &Ctx, chars: &[usize]) -> Vec<usize> {
    let mut at: std::collections::HashMap<(&str, &str, i64), usize> = Default::default();
    let mut b: Vec<Vec<usize>> = vec![];
    for &i in chars {
        let c = cx.c(i);
        if c.solid() {
            let n = *at.entry((&*c.text, &*c.font, (roundn(c.size, 1) * 1000.0).round() as i64)).or_insert(b.len());
            if n == b.len() {
                b.push(vec![]);
            }
            b[n].push(i);
        }
    }
    let mut drop: HashSet<usize> = HashSet::new();
    for mut cs in b {
        if cs.len() < 2 {
            continue;
        }
        cs.sort_by(|&a, &b| cx.c(a).x0.partial_cmp(&cx.c(b).x0).unwrap());
        for i in 0..cs.len() {
            let a = cs[i];
            if drop.contains(&a) {
                continue;
            }
            let ac = cx.c(a);
            let sz = pmax(1.0, ac.size);
            for &o in &cs[i + 1..] {
                let oc = cx.c(o);
                let dx = oc.x0 - ac.x0;
                if dx > 0.15 * sz {
                    break;
                }
                if drop.contains(&o) {
                    continue;
                }
                let dy = (oc.top - ac.top).abs();
                if dy <= 0.25 * sz && (dy >= 0.05 * sz || dx <= 0.1 * sz) {
                    if lum_ext(&oc.col) >= lum_ext(&ac.col) {
                        drop.insert(o);
                    } else {
                        drop.insert(a);
                        break;
                    }
                }
            }
        }
    }
    chars.iter().copied().filter(|i| !drop.contains(i)).collect()
}

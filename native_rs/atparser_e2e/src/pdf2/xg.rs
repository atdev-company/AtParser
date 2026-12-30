// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-FileCopyrightText: Copyright (c) 2004-2016 Yusuke Shinyama
// SPDX-FileCopyrightText: Copyright (c) 2015 Jeremy Singer-Vine
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0 AND MIT
// Contains parts derived from pdfplumber (MIT, (c) Jeremy Singer-Vine) and pdfminer.six (MIT, (c) Yusuke Shinyama). See THIRD_PARTY_NOTICES.
use super::geom::*;
use super::h::*;
use super::pyre;
use super::xm::*;
use super::xt::*;
use std::collections::{BTreeMap, HashMap, HashSet};

pub struct Obj {
    pub kind: u8,
    pub b: Bb,
    pub pts: Vec<(f64, f64)>,
    pub stroke: bool,
    pub fill: bool,
    pub white: bool,
    pub col: String,
}
pub fn obj_kind_str(k: u8) -> &'static str {
    ["rect", "line", "curve"][k as usize]
}
#[derive(Clone, Copy)]
pub struct Edge {
    pub x0: f64,
    pub x1: f64,
    pub top: f64,
    pub bottom: f64,
}
pub fn num_cell(t: &str) -> bool {
    pyre::is_match(r"^[\s\-–+±()%.,:/~△▲▼*\d원명건개년월일세호$€£¥]+$", t)
}
pub fn numtxt(t: &str) -> bool {
    t.chars().any(isdigit_c) && num_cell(t)
}
pub fn cluster_vals(vals: &[f64], tol: f64) -> Vec<f64> {
    let mut v = vals.to_vec();
    v.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let mut out = vec![];
    let mut grp: Vec<f64> = vec![];
    for x in v {
        if !grp.is_empty() && x - *grp.last().unwrap() > tol {
            out.push(psum(&grp) / grp.len() as f64);
            grp.clear();
        }
        grp.push(x);
    }
    if !grp.is_empty() {
        out.push(psum(&grp) / grp.len() as f64);
    }
    out
}
pub fn nearest_idx(vals: &[f64], v: f64) -> usize {
    let mut best: Option<f64> = None;
    let mut bi = 0;
    for (i, x) in vals.iter().enumerate() {
        let d = (x - v).abs();
        if best.is_none() || d < best.unwrap() {
            best = Some(d);
            bi = i;
        }
    }
    bi
}
fn cell(r: i64, c: i64, rs: i64, cs: i64, b: Bb) -> V {
    dd(vec![("r", it(r)), ("c", it(c)), ("rs", it(rs)), ("cs", it(cs)), ("bbox", bbt(b))])
}
pub fn gi(v: &V, k: &str) -> i64 {
    match v.g(k) {
        V::Int(i) => i,
        _ => panic!("int {}", k),
    }
}
pub fn gio(v: &V, k: &str, d: i64) -> i64 {
    match v.get(k) {
        Some(V::Int(i)) => i,
        _ => d,
    }
}
pub fn grid(cells: &[Bb], tol: f64) -> (Vec<V>, i64, i64, Vec<f64>, Vec<f64>) {
    let xs = cluster_vals(&cells.iter().map(|c| c[0]).chain(cells.iter().map(|c| c[2])).collect::<Vec<_>>(), tol);
    let ys = cluster_vals(&cells.iter().map(|c| c[1]).chain(cells.iter().map(|c| c[3])).collect::<Vec<_>>(), tol);
    let mut out: Vec<V> = vec![];
    for c in cells {
        let (c0, c1) = (nearest_idx(&xs, c[0]) as i64, nearest_idx(&xs, c[2]) as i64);
        let (r0, r1) = (nearest_idx(&ys, c[1]) as i64, nearest_idx(&ys, c[3]) as i64);
        if c1 <= c0 || r1 <= r0 {
            continue;
        }
        out.push(cell(r0, c0, r1 - r0, c1 - c0, [xs[c0 as usize], ys[r0 as usize], xs[c1 as usize], ys[r1 as usize]]));
    }
    let mut occ: HashMap<(i64, i64), usize> = HashMap::new();
    for (i, c) in out.iter().enumerate() {
        let (r, k, rs, cs) = (gi(c, "r"), gi(c, "c"), gi(c, "rs"), gi(c, "cs"));
        for rr in r..r + rs {
            for kk in k..k + cs {
                occ.entry((rr, kk)).or_insert(i);
            }
        }
    }
    let (nr, nc) = (ys.len() as i64 - 1, xs.len() as i64 - 1);
    for r in 0..nr.max(0) {
        for k in 0..nc.max(0) {
            if !occ.contains_key(&(r, k)) {
                let h = cell(r, k, 1, 1, [xs[k as usize], ys[r as usize], xs[k as usize + 1], ys[r as usize + 1]]);
                h.setk("hole", V::Bool(true));
                out.push(h);
                occ.insert((r, k), out.len() - 1);
            }
        }
    }
    let mut srt = out.clone();
    srt.sort_by_key(|c| (gi(c, "r"), gi(c, "c"), c.tr("hole")));
    let mut keep = vec![];
    let mut seen: HashSet<(i64, i64)> = HashSet::new();
    for c in srt {
        let (r, k, rs, cs) = (gi(&c, "r"), gi(&c, "c"), gi(&c, "rs"), gi(&c, "cs"));
        let slots: Vec<(i64, i64)> = (r..r + rs).flat_map(|rr| (k..k + cs).map(move |kk| (rr, kk))).collect();
        if slots.iter().any(|s| seen.contains(s)) {
            continue;
        }
        for s in slots {
            seen.insert(s);
        }
        keep.push(c);
    }
    (keep, nr, nc, xs, ys)
}
pub fn chars_in(cx: &Ctx, chars: &[usize], b: &Bb, tol: f64) -> Vec<usize> {
    let (x0, y0, x1, y1) = (b[0] - tol, b[1] - tol, b[2] + tol, b[3] + tol);
    chars
        .iter()
        .copied()
        .filter(|&i| {
            let c = cx.c(i);
            let (cxm, cym) = ((c.x0 + c.x1) / 2.0, (c.top + c.bottom) / 2.0);
            x0 <= cxm && cxm <= x1 && y0 <= cym && cym <= y1
        })
        .collect()
}
fn lm(t: &str) -> Option<String> {
    list_marker(t)
}
pub fn cell_paragraphs(cx: &Ctx, chars: &[usize]) -> (Vec<Vec<V>>, Vec<V>) {
    let rows = build_rows(cx, chars);
    let mut lines: Vec<V> = vec![];
    for r in &rows {
        if let Some(s) = make_seg(cx, &r.chars) {
            lines.push(s);
        }
    }
    let keep = lines.clone();
    let mut paras: Vec<Vec<V>> = vec![];
    let widest = lines.iter().map(|l| { let b = l.bx("bbox"); b[2] - b[0] }).fold(0.0, pmax);
    for ln in &lines {
        if let Some(pg) = paras.last() {
            let prev = pg.last().unwrap();
            let (lb, pb) = (ln.bx("bbox"), prev.bx("bbox"));
            let gap = lb[1] - pb[3];
            let text = ln.st("text");
            let toks = split_ws(&text);
            let cw = (lb[2] - lb[0]) / (std::cmp::max(1, clen(&text)) as f64);
            let lsz = ln.f("size");
            let need = pmin((if toks.is_empty() { 1 } else { clen(toks[0]) }) as f64 * cw, 4.5 * lsz) + 0.3 * lsz;
            let fits = (pb[2] - pb[0]) + need < widest - 1.0;
            if (lm(&text).is_none() || dot_wrap(&pg[0].st("text"), &prev.st("text"), &text, super::xmain::hcx("pdfdotwrap"))) && gap < 0.9 * pmax(lsz, prev.f("size")) && !(fits && lines.len() >= 2) {
                paras.last_mut().unwrap().push(ln.clone());
                continue;
            }
        }
        paras.push(vec![ln.clone()]);
    }
    (paras, keep)
}
pub fn line_nc(s: &V) -> V {
    dd(vec![
        ("text", s.g("text")),
        ("bbox", s.g("bbox")),
        ("size", s.g("size")),
        ("bold", s.g("bold")),
        ("weight", s.get("weight").unwrap_or(it(400))),
        ("font", s.g("font")),
        ("color", s.g("color")),
    ])
}
pub fn line_(s: &V) -> V {
    line_nc(s)
}
fn cells_of(t: &V) -> Vec<V> {
    t.gl("cells")
}
pub fn lines_of(c: &V) -> Vec<V> {
    match c.get("paras") {
        Some(ps) => ps.seq().iter().flat_map(|p| p.seq()).collect(),
        None => vec![],
    }
}
fn ctext(c: &V) -> String {
    lines_of(c).iter().map(|l| l.st("text").to_string()).collect::<Vec<_>>().join(" ")
}

pub fn effective_cols(cells: &[V], ncols: i64) -> i64 {
    let nrows = 1 + cells.iter().map(|c| gi(c, "r") + gi(c, "rs") - 1).max().unwrap();
    let mut aside: HashSet<i64> = HashSet::new();
    for c in cells {
        if gi(c, "rs") >= nrows && gi(c, "cs") == 1 && !c.tr("chars") && nrows >= 2 {
            aside.insert(gi(c, "c"));
        }
    }
    ncols - aside.len() as i64
}
pub fn content_axes(t: &V, images: &[Bb]) -> (usize, usize) {
    let mut rows: HashSet<i64> = HashSet::new();
    let mut cols: HashSet<i64> = HashSet::new();
    let mut arows: HashSet<i64> = HashSet::new();
    let mut acols: HashSet<i64> = HashSet::new();
    let mut pics = false;
    for c in cells_of(t) {
        let cb = c.bx("bbox");
        let pic = images.iter().any(|im| contains_pt(&cb, ((im[0] + im[2]) / 2.0, (im[1] + im[3]) / 2.0), 0.5));
        pics = pics || pic;
        if c.tr("chars") || pic {
            for r in gi(&c, "r")..gi(&c, "r") + gi(&c, "rs") {
                rows.insert(r);
            }
            for k in gi(&c, "c")..gi(&c, "c") + gi(&c, "cs") {
                cols.insert(k);
            }
            if c.tr("chars") {
                arows.insert(gi(&c, "r"));
                acols.insert(gi(&c, "c"));
            }
        }
    }
    if !pics && std::cmp::min(arows.len(), acols.len()) < 2 {
        return (1, 1);
    }
    (rows.len(), cols.len())
}
pub fn header_of_text(cx: &Ctx, bb: &Bb, chars: &[usize], cands: &[V]) -> bool {
    let bs = if chars.is_empty() { 10.0 } else { median(&chars.iter().map(|&c| cx.c(c).size).collect::<Vec<_>>(), 10.0) };
    let w = bb[2] - bb[0];
    let mut tops: HashSet<i64> = HashSet::new();
    for &ci in chars {
        let c = cx.c(ci);
        if c.top < bb[3] - 1.0 || c.top > bb[3] + 14.0 * bs {
            continue;
        }
        if c.x0 < bb[0] - 0.02 * w || c.x1 > bb[2] + 0.02 * w {
            continue;
        }
        if cands.iter().any(|o| contains(&o.bx("bbox"), &c.bbox(), 1.0)) {
            continue;
        }
        tops.insert(round0(c.top / pmax(1.0, 1.1 * bs)));
    }
    let near = chars.iter().any(|&ci| {
        let c = cx.c(ci);
        bb[3] - 1.0 <= c.top && c.top <= bb[3] + 4.0 * bs && bb[0] - 0.02 * w <= c.x0 && c.x1 <= bb[2] + 0.02 * w
    });
    near && tops.len() >= 3
}

pub struct Ruled {
    pub tops: Vec<V>,
    pub boxes: Vec<V>,
    pub edges_h: Vec<Edge>,
    pub edges_v: Vec<Edge>,
    pub headers: Vec<(Bb, Vec<(f64, f64)>)>,
}
pub fn find_ruled(cx: &Ctx, objs: &[Obj], chars: &[usize], images: &[Bb], w: f64, h: f64) -> Ruled {
    use crate::pdf::tables::*;
    let mut eh: Vec<Ed> = vec![];
    let mut ev: Vec<Ed> = vec![];
    let mut tmp: Vec<Ed> = vec![];
    for o in objs {
        tmp.clear();
        obj_edges(obj_kind_str(o.kind), &o.b, &o.pts, &mut tmp);
        for e in &tmp {
            if e.h { eh.push(*e) } else { ev.push(*e) }
        }
    }
    let eh = merge_collinear(&eh, true);
    let mut ev = merge_collinear(&ev, false);
    let extra = open_side_edges(&eh, &ev);
    ev.extend(extra);
    let ed = |v: &Vec<Ed>| -> Vec<Edge> { v.iter().map(|e| Edge { x0: e.x0, x1: e.x1, top: e.top, bottom: e.bottom }).collect() };
    let empty = |eh: &Vec<Ed>, ev: &Vec<Ed>| Ruled { tops: vec![], boxes: vec![], edges_h: ed(eh), edges_v: ed(ev), headers: vec![] };
    if eh.is_empty() || ev.is_empty() || ev.len() < 2 || eh.len() < 2 {
        return empty(&eh, &ev);
    }
    let tcs = match table_cells(&ev, &eh) {
        Ok(t) => t,
        Err(()) => return empty(&eh, &ev),
    };
    let mut cands: Vec<V> = vec![];
    for t in &tcs {
        let (cells, nr, nc, xs, ys) = grid(t, 2.5);
        if cells.is_empty() {
            continue;
        }
        cands.push(dd(vec![("bbox", bbt([xs[0], ys[0], *xs.last().unwrap(), *ys.last().unwrap()])), ("cells", lst(cells)), ("nrows", it(nr)), ("ncols", it(nc))]));
    }
    cands.sort_by(|a, b| (-area(&a.bx("bbox"))).partial_cmp(&(-area(&b.bx("bbox")))).unwrap());
    let mut accepted: Vec<V> = vec![];
    let mut boxes: Vec<V> = vec![];
    let mut headers: Vec<(Bb, Vec<(f64, f64)>)> = vec![];
    for t in &cands {
        let cells = cells_of(t);
        for c in &cells {
            c.setk("chars", idx_list(&chars_in(cx, chars, &c.bx("bbox"), 0.5)));
        }
        let nonempty = cells.iter().filter(|c| c.tr("chars")).count();
        let real: Vec<&V> = cells.iter().filter(|c| !c.tr("hole")).collect();
        let (nrows, ncols) = (gi(t, "nrows"), gi(t, "ncols"));
        let ncell = cells.len();
        if nrows >= 2 && ncols >= 2 && real.len() >= 3 {
            let holes = cells.iter().filter(|c| c.tr("hole")).count();
            if nonempty >= 2
                && (nonempty as f64 >= 0.25 * ncell as f64 || ncell <= 8)
                && effective_cols(&cells, ncols) >= 2
                && { let ca = content_axes(t, images); std::cmp::min(ca.0, ca.1) >= 2 }
                && (holes as f64) < 0.25 * (nrows * ncols) as f64
            {
                t.setk("kind", st("ruled"));
                accepted.push(t.clone());
                continue;
            }
            if nonempty == 0 {
                continue;
            }
        }
        let tb = t.bx("bbox");
        if nrows == 1 && ncols >= 2 && real.len() == ncell && ncell == nonempty && (tb[3] - tb[1]) <= 0.5 * h && !cands.iter().any(|o| !o.ptr_eq(t) && contains(&o.bx("bbox"), &tb, 2.0)) {
            let rws: Vec<Vec<Row>> = cells.iter().map(|c| build_rows(cx, &seq_idx(&c.g("chars")))).collect();
            let nl: Vec<usize> = rws.iter().map(|r| r.len()).collect();
            let wide = rws.iter().all(|rw| rw.iter().map(|r| r.chars.iter().filter(|&&ch| cx.c(ch).solid()).count()).max().unwrap_or(0) >= 3);
            if wide && nl.iter().filter(|&&n| n >= 2).count() as f64 >= pmax(2.0, 0.5 * nl.len() as f64) && !header_of_text(cx, &tb, chars, &cands) {
                t.setk("kind", st("ruled"));
                accepted.push(t.clone());
                continue;
            }
        }
        for c in &cells {
            if c.tr("chars") && !c.tr("hole") {
                boxes.push(dd(vec![("bbox", c.g("bbox")), ("src", st("grid"))]));
            }
        }
        if nrows == 1 && ncols >= 2 && nonempty >= 2 {
            let mut cols: Vec<(f64, f64)> = cells.iter().filter(|c| !c.tr("hole")).map(|c| (c.bx("bbox")[0], c.bx("bbox")[2])).collect();
            cols.sort_by(|a, b| a.partial_cmp(b).unwrap());
            headers.push((tb, cols));
        }
    }
    let mut tops: Vec<V> = vec![];
    for t in &accepted {
        let mut parent: Option<V> = None;
        let tb = t.bx("bbox");
        for o in &accepted {
            if o.ptr_eq(t) || area(&o.bx("bbox")) <= area(&tb) {
                continue;
            }
            for c in cells_of(o) {
                if contains(&c.bx("bbox"), &tb, 2.0) {
                    if parent.is_none() || area(&c.bx("bbox")) < area(&parent.as_ref().unwrap().bx("bbox")) {
                        parent = Some(c);
                    }
                }
            }
        }
        match parent {
            Some(p) => {
                if !p.has("tables") {
                    p.setk("tables", lst(vec![]));
                }
                p.g("tables").push(t.clone());
                t.setk("nested", V::Bool(true));
            }
            None => tops.push(t.clone()),
        }
    }
    let boxes: Vec<V> = boxes.into_iter().filter(|b| !accepted.iter().any(|t| contains(&t.bx("bbox"), &b.bx("bbox"), 1.0))).collect();
    let _ = w;
    Ruled { tops, boxes, edges_h: ed(&eh), edges_v: ed(&ev), headers }
}
pub fn seq_idx(v: &V) -> Vec<usize> {
    v.seq().iter().map(|x| match x { V::Int(i) => *i as usize, _ => panic!() }).collect()
}

pub fn finalize_table(cx: &Ctx, t: &V, all_chars: &[usize]) -> HashSet<usize> {
    let mut used: HashSet<usize> = HashSet::new();
    fn walk(cx: &Ctx, tb: &V, all: &[usize], used: &mut HashSet<usize>) {
        for c in cells_of(tb) {
            if let Some(subs) = c.get("tables") {
                for sub in subs.seq() {
                    walk(cx, &sub, all, used);
                }
            }
        }
        for c in cells_of(tb) {
            let mut chs: Vec<usize> = chars_in(cx, all, &c.bx("bbox"), 0.5).into_iter().filter(|i| !used.contains(i)).collect();
            if let Some(subs) = c.get("tables") {
                for sub in subs.seq() {
                    let sb = sub.bx("bbox");
                    chs.retain(|&i| {
                        let ch = cx.c(i);
                        !contains_pt(&sb, ((ch.x0 + ch.x1) / 2.0, (ch.top + ch.bottom) / 2.0), 0.5)
                    });
                }
            }
            for &i in &chs {
                used.insert(i);
            }
            let (paras, segs) = cell_paragraphs(cx, &chs);
            c.setk("paras", lst(paras.iter().map(|p| lst(p.iter().map(line_nc).collect())).collect()));
            let gap = if gio(&c, "cs", 1) >= 2 { 0.2 } else { 0.8 };
            let mut lines: Vec<V> = vec![];
            for s in &segs {
                lines.push(lst(resplit(cx, s, gap).iter().map(line_nc).collect()));
            }
            c.setk("_lines", lst(lines));
            c.pop("chars");
        }
    }
    walk(cx, t, all_chars, &mut used);
    if super::xmain::hcx("pdfbandcell") && !t.tr("nested") {
        split_banded_columns(t);
        split_banded_rows(t);
    }
    split_spanning_numbers(t);
    split_unruled_columns(t);
    split_unruled_rows(t);
    for c in cells_of(t) {
        c.pop("_lines");
    }
    mark_header(t);
    fn mark_nested(tb: &V) {
        for c in cells_of(tb) {
            if let Some(subs) = c.get("tables") {
                for sub in subs.seq() {
                    mark_header(&sub);
                    mark_nested(&sub);
                }
            }
        }
    }
    mark_nested(t);
    used
}

fn numeric_re(t: &str) -> bool {
    pyre::is_match(r"^[\d.,%+\-()/ ]*\d[\d.,%+\-()/ ]*$", t)
}
fn so(c: char) -> bool {
    let cp = c as u32;
    super::unitab3::SO.binary_search_by(|&(lo, hi)| if cp < lo { std::cmp::Ordering::Greater } else if cp > hi { std::cmp::Ordering::Less } else { std::cmp::Ordering::Equal }).is_ok()
}
fn ovl(a: &V, b: &V) -> bool {
    let (ab, bb) = (a.bx("bbox"), b.bx("bbox"));
    v_overlap(&ab, &bb) > 0.5 * pmin(ab[3] - ab[1], bb[3] - bb[1])
}
fn by_top(ls: &[V]) -> Vec<V> {
    let mut v = ls.to_vec();
    v.sort_by(|a, b| a.bx("bbox")[1].partial_cmp(&b.bx("bbox")[1]).unwrap());
    v
}

pub fn split_unruled_rows(t: &V) {
    if t.tr("nested") {
        return;
    }
    let script = |l: &V| -> char {
        let tx = l.st("text");
        let k = tx.chars().filter(|&ch| ('\u{2e80}'..='\u{9fff}').contains(&ch) || ('\u{ac00}'..='\u{d7af}').contains(&ch)).count();
        let a = tx.chars().filter(|&ch| ch.is_ascii() && ch.is_ascii_alphabetic()).count();
        if k > a { 'K' } else if a > 0 { 'L' } else { 'N' }
    };
    let bilingual = |multi: &[V]| -> bool {
        let mut ok = 0;
        for c in multi {
            let sc: HashSet<char> = lines_of(c).iter().map(|l| script(l)).collect();
            if sc.len() == 1 && sc.contains(&'N') {
                continue;
            }
            if !(sc.contains(&'K') && sc.contains(&'L')) {
                return false;
            }
            ok += 1;
        }
        ok >= 1
    };
    let width = |c: &V| -> f64 { psum(&lines_of(c).iter().map(|l| { let b = l.bx("bbox"); b[2] - b[0] }).collect::<Vec<_>>()) };
    let is_prose = |tx: &str| -> bool {
        let tx = strip(tx);
        tx.contains(' ') && tx.chars().filter(|&c| isalpha(c)).count() as f64 >= 0.5 * clen(&tx.replace(' ', "")) as f64
    };
    let one_paragraph = |c: &V| -> bool {
        let ls = by_top(&lines_of(c));
        let cb = c.bx("bbox");
        ls.len() >= 2 && ls[..ls.len() - 1].iter().all(|l| {
            let lb = l.bx("bbox");
            cb[2] - lb[2] < 2.5 * l.f("size") && lb[2] - lb[0] >= 0.6 * (cb[2] - cb[0]) && is_prose(&l.st("text"))
        })
    };
    let centred_label = |c: &V, dense: &V, dref: &[V]| -> bool {
        if c.ptr_eq(dense) {
            return false;
        }
        let ls = by_top(&lines_of(c));
        if ls.len() >= dref.len() {
            return false;
        }
        let mut idx: Vec<usize> = vec![];
        for l in &ls {
            let m: Vec<usize> = dref.iter().enumerate().filter(|(_, rl)| ovl(l, rl)).map(|(i, _)| i).collect();
            if m.is_empty() {
                return false;
            }
            idx.push(m[0]);
        }
        idx.windows(2).all(|w| w[1] as i64 - w[0] as i64 == 1) && idx[0] == dref.len() - 1 - idx[idx.len() - 1] && idx[0] > 0
    };
    let centred_block = |c: &V| -> bool {
        let ls = lines_of(c);
        if ls.len() < 2 {
            return false;
        }
        let sz = median(&ls.iter().map(|l| l.f("size")).collect::<Vec<_>>(), 10.0);
        let cb = c.bx("bbox");
        let mid = (cb[0] + cb[2]) / 2.0;
        let letters = psum(&ls.iter().map(|l| l.st("text").chars().filter(|&ch| isalpha(ch)).count() as f64).collect::<Vec<_>>()) / ls.len() as f64;
        let mut tops: Vec<f64> = ls.iter().map(|l| l.bx("bbox")[1]).collect();
        tops.sort_by(|a, b| a.partial_cmp(b).unwrap());
        let tight = tops.windows(2).all(|w| w[1] - w[0] < 1.75 * sz);
        tight && letters >= 2.0 && ls.iter().all(|l| { let b = l.bx("bbox"); ((b[0] + b[2]) / 2.0 - mid).abs() < 0.7 * sz })
    };
    let mixed_sizes = |c: &V| -> bool {
        let sz: Vec<f64> = lines_of(c).iter().map(|l| l.f("size")).collect();
        sz.iter().cloned().fold(f64::NEG_INFINITY, pmax) > 1.25 * sz.iter().cloned().fold(f64::INFINITY, pmin)
    };
    let nrows = gi(t, "nrows");
    let mut plan: BTreeMap<i64, (Vec<V>, Vec<V>)> = BTreeMap::new();
    let all_cells = cells_of(t);
    for r in 0..nrows {
        let cells: Vec<V> = all_cells.iter().filter(|c| gi(c, "r") == r && gi(c, "rs") == 1 && !c.tr("tables")).cloned().collect();
        let multi: Vec<V> = cells.iter().filter(|c| lines_of(c).len() >= 2).cloned().collect();
        if multi.len() < 2 {
            continue;
        }
        if multi.iter().all(|c| centred_block(c))
            || multi.iter().any(|c| mixed_sizes(c))
            || multi.iter().any(|c| lines_of(c).iter().any(|l| { let s = strip(&l.st("text")).to_string(); !s.is_empty() && s.chars().all(so) }))
        {
            continue;
        }
        if bilingual(&multi) {
            continue;
        }
        let mut dense = multi[0].clone();
        let key = |c: &V| (lines_of(c).len(), width(c));
        for c in &multi[1..] {
            if key(c).partial_cmp(&key(&dense)) == Some(std::cmp::Ordering::Greater) {
                dense = c.clone();
            }
        }
        if one_paragraph(&dense) {
            continue;
        }
        let dref = by_top(&lines_of(&dense));
        let on = |ls: &[V], rf: &[V]| ls.iter().all(|l| rf.iter().any(|rl| ovl(l, rl)));
        let has_num = multi.iter().any(|c| lines_of(c).iter().all(|l| numeric_re(strip(&l.st("text")))) && on(&lines_of(c), &dref));
        let aligned: Vec<V> = multi.iter().filter(|c| on(&lines_of(c), &dref) && !centred_label(c, &dense, &dref) && (has_num || !centred_block(c))).cloned().collect();
        if !aligned.iter().any(|c| c.ptr_eq(&dense)) {
            continue;
        }
        if aligned.len() < 2 {
            continue;
        }
        let others: Vec<&V> = aligned.iter().filter(|c| !c.ptr_eq(&dense)).collect();
        let mut sparse = others[0];
        for c in &others[1..] {
            if lines_of(c).len() > lines_of(sparse).len() {
                sparse = c;
            }
        }
        let mut rf: Option<Vec<V>> = None;
        if lines_of(sparse).len() == dref.len() {
            let shared = dref.iter().all(|rl| aligned.iter().filter(|c| lines_of(c).iter().any(|l| ovl(l, rl))).count() >= 2);
            if shared {
                rf = Some(dref.clone());
                if dref.len() == 2 && dref.iter().any(|l| is_prose(&l.st("text"))) {
                    for c in &cells {
                        let ls = lines_of(c);
                        if ls.len() == 1 && !dref.iter().any(|rl| ovl(&ls[0], rl)) {
                            rf = None;
                        }
                    }
                }
            }
        } else if lines_of(sparse).len() >= 2 {
            let sref = by_top(&lines_of(sparse));
            let first_ok = ovl(&sref[0], &dref[0]);
            let skips = if dref.len() > 2 { dref[1..dref.len() - 1].iter().any(|dl| !sref.iter().any(|sl| ovl(dl, sl))) } else { false };
            let rest_ok = true;
            if first_ok && rest_ok && skips && lines_of(sparse).len() >= 2 && dref.len() > sref.len() {
                rf = Some(sref.clone());
                if hcx_flag("pdfwraprow") {
                    let aidx: Vec<Option<usize>> = sref.iter().map(|sl| dref.iter().position(|dl| ovl(dl, sl))).collect();
                    if !aidx.contains(&None) && aidx.windows(2).all(|w| w[1].unwrap() as i64 - w[0].unwrap() as i64 == 1) {
                        rf = None;
                    }
                }
            }
        }
        let Some(rf) = rf else { continue };
        let al: Vec<V> = aligned.iter().filter(|c| c.ptr_eq(&dense) || on(&lines_of(c), &rf)).cloned().collect();
        if al.len() < 2 || (al.len() < multi.len() && rf.len() < 3) {
            continue;
        }
        let label_like = |c: &V| -> bool {
            let ls = lines_of(c);
            if ls.len() <= 2 {
                return true;
            }
            let h = psum(&ls.iter().map(|l| { let b = l.bx("bbox"); b[3] - b[1] }).collect::<Vec<_>>()) / ls.len() as f64;
            let top = ls.iter().map(|l| l.bx("bbox")[1]).fold(f64::INFINITY, pmin) - dref[0].bx("bbox")[1];
            let bot = dref[dref.len() - 1].bx("bbox")[3] - ls.iter().map(|l| l.bx("bbox")[3]).fold(f64::NEG_INFINITY, pmax);
            (top - bot).abs() < 1.2 * h
        };
        if multi.iter().filter(|c| !al.iter().any(|x| x.ptr_eq(c))).any(|c| !label_like(c)) {
            continue;
        }
        if al.iter().filter(|c| lines_of(c).iter().any(|l| is_prose(&l.st("text")))).count() >= 2 && al.iter().any(|c| lines_of(c).len() != rf.len()) {
            continue;
        }
        plan.insert(r, (by_top(&rf), al));
    }
    if plan.is_empty() {
        return;
    }
    let mut start: BTreeMap<i64, i64> = BTreeMap::new();
    let mut cnt: BTreeMap<i64, i64> = BTreeMap::new();
    let mut k = 0;
    for r in 0..nrows {
        start.insert(r, k);
        let n = plan.get(&r).map_or(1, |p| p.0.len() as i64);
        cnt.insert(r, n);
        k += n;
    }
    let mut out: Vec<V> = vec![];
    for c in &all_cells {
        let (r0, r1) = (gi(c, "r"), gi(c, "r") + gi(c, "rs"));
        if let (Some((rf, al)), true) = (plan.get(&r0), gi(c, "rs") == 1 && !c.tr("tables")) {
            let ls = lines_of(c);
            if ls.len() <= 1 || !al.iter().any(|x| x.ptr_eq(c)) {
                let d = c.copy();
                d.setk("r", it(start[&r0]));
                d.setk("rs", it(cnt[&r0]));
                out.push(d);
                continue;
            }
            let mut groups: Vec<Vec<V>> = vec![vec![]; rf.len()];
            for l in by_top(&ls) {
                let lb = l.bx("bbox");
                let h = lb[3] - lb[1];
                let mut j = 0;
                for (i, rl) in rf.iter().enumerate() {
                    if lb[1] >= rl.bx("bbox")[1] - 0.3 * h {
                        j = i;
                    }
                }
                groups[j].push(l);
            }
            for (j, rl) in rf.iter().enumerate() {
                let mine = &groups[j];
                let d = c.copy();
                d.setk("r", it(start[&r0] + j as i64));
                d.setk("rs", it(1));
                d.setk("paras", if mine.is_empty() { lst(vec![]) } else { lst(vec![lst(mine.clone())]) });
                let rb = rl.bx("bbox");
                let mut ys: Vec<f64> = mine.iter().map(|x| x.bx("bbox")[1]).collect();
                ys.push(rb[1]);
                let mut ye: Vec<f64> = mine.iter().map(|x| x.bx("bbox")[3]).collect();
                ye.push(rb[3]);
                let cb = c.bx("bbox");
                d.setk("bbox", tuple(vec![fl(cb[0]), fl(ys.iter().cloned().fold(f64::INFINITY, pmin) - 1.0), fl(cb[2]), fl(ye.iter().cloned().fold(f64::NEG_INFINITY, pmax) + 1.0)]));
                if mine.is_empty() {
                    d.setk("hole", V::Bool(true));
                }
                out.push(d);
            }
        } else {
            let d = c.copy();
            d.setk("r", it(start[&r0]));
            d.setk("rs", it((r0..r1).map(|x| cnt[&x]).sum::<i64>()));
            out.push(d);
        }
    }
    out.sort_by_key(|c| (gi(c, "r"), gi(c, "c")));
    t.setk("cells", lst(out));
    t.setk("nrows", it(k));
}
pub fn hcx_flag(k: &str) -> bool {
    super::xmain::hcx(k)
}
pub fn is_placeholder(t: &str) -> bool {
    let t = strip(t);
    let n = clen(t);
    0 < n && n <= 2 && !t.chars().any(isalnum)
}
fn bounds_union(v: &[V]) -> Bb {
    union_all(&v.iter().map(|s| s.bx("bbox")).collect::<Vec<_>>()).unwrap()
}
pub fn rivers(rows: &[Vec<V>], x0: f64, x1: f64, min_gap: f64, slack: i64) -> Vec<(f64, f64)> {
    let n = ((x1 - x0) as i64) + 2;
    if n <= 2 {
        return vec![];
    }
    if n > 20_000_000 {
        panic!("rivers-big");
    }
    let n = n as usize;
    let mut cov = vec![0i64; n];
    for r in rows {
        let mut mark = vec![false; n];
        for s in r {
            let b = s.bx("bbox");
            let a = (b[0] - x0) as i64;
            let bb = (b[2] - x0) as i64 + 1;
            let lo = std::cmp::max(0, a);
            let hi = std::cmp::min(n as i64, bb);
            if lo < hi {
                for m in lo..hi {
                    mark[m as usize] = true;
                }
            }
        }
        for i in 0..n {
            if mark[i] {
                cov[i] += 1;
            }
        }
    }
    let mut out = vec![];
    let mut start: Option<usize> = None;
    for i in 0..n {
        if cov[i] <= slack {
            if start.is_none() {
                start = Some(i);
            }
        } else if let Some(s) = start {
            if s > 0 && (i - s) as f64 >= min_gap {
                out.push((x0 + s as f64, x0 + i as f64));
            }
            start = None;
        }
    }
    out
}
fn seg_lines(c: &V) -> Vec<Vec<V>> {
    c.get("_lines").map_or(vec![], |l| l.seq().iter().map(|x| x.seq()).collect())
}
fn split_banded_columns(t: &V) {
    let cells = cells_of(t);
    let xs = cluster_vals(&cells.iter().map(|c| c.bx("bbox")[0]).chain(cells.iter().map(|c| c.bx("bbox")[2])).collect::<Vec<_>>(), 2.5);
    if xs.len() as i64 - 1 != gi(t, "ncols") {
        return;
    }
    let mut refs: BTreeMap<i64, Vec<(i64, Bb)>> = BTreeMap::new();
    for c in &cells {
        if gi(c, "cs") == 1 && !c.tr("tables") {
            let bs: Vec<V> = seg_lines(c).into_iter().flatten().collect();
            if !bs.is_empty() {
                refs.entry(gi(c, "c")).or_default().push((gi(c, "r"), bounds_union(&bs)));
            }
        }
    }
    let (mut new, mut changed): (Vec<V>, bool) = (vec![], false);
    for c in &cells {
        let (k0, k1) = (gi(c, "c"), gi(c, "c") + gi(c, "cs"));
        let lines = seg_lines(c);
        let segs: Vec<V> = lines.iter().flatten().cloned().collect();
        if gi(c, "cs") < 2 || gi(c, "rs") > 1 || c.tr("tables") || segs.len() < 2 {
            new.push(c.clone());
            continue;
        }
        let sz = median(&segs.iter().map(|s| s.f("size")).collect::<Vec<_>>(), 10.0);
        let mut subs: BTreeMap<i64, Vec<V>> = (k0..k1).map(|k| (k, vec![])).collect();
        let mut ok = true;
        'outer: for ln in &lines {
            let mut last: Option<(i64, f64)> = None;
            let mut ln = ln.clone();
            ln.sort_by(|a, b| a.bx("bbox")[0].partial_cmp(&b.bx("bbox")[0]).unwrap());
            for s in &ln {
                let b = s.bx("bbox");
                let m = (b[0] + b[2]) / 2.0;
                let k = match (k0..k1).find(|&k| xs[k as usize] <= m && m <= xs[k as usize + 1]) {
                    Some(k) if b[0] >= xs[k as usize] - 0.3 * sz && b[2] <= xs[k as usize + 1] + 0.3 * sz => k,
                    _ => {
                        ok = false;
                        break 'outer;
                    }
                };
                match last {
                    Some((lk, lx)) if lk != k && b[0] - lx < sz => {
                        ok = false;
                        break 'outer;
                    }
                    Some((lk, _)) if lk == k => {
                        let q = subs[&k].last().unwrap().clone();
                        q.setk("text", st(&format!("{} {}", q.st("text"), s.st("text"))));
                        let u = bounds_union(&[q.clone(), s.clone()]);
                        q.setk("bbox", bbt(u));
                    }
                    _ => subs.get_mut(&k).unwrap().push(s.copy()),
                }
                last = Some((k, b[2]));
            }
        }
        let full: Vec<i64> = subs.iter().filter(|(_, v)| !v.is_empty()).map(|(k, _)| *k).collect();
        if ok && full.len() >= 2 {
            for k in &full {
                let u = bounds_union(&subs[k]);
                let n: HashSet<i64> = refs.get(k).map_or(HashSet::new(), |v| {
                    v.iter().filter(|(_, b)| (b[0] - u[0]).abs() <= 0.2 * sz || (b[2] - u[2]).abs() <= 0.2 * sz || (b[0] + b[2] - u[0] - u[2]).abs() <= 0.4 * sz).map(|x| x.0).collect()
                });
                if n.len() < 2 {
                    ok = false;
                }
            }
        } else {
            ok = false;
        }
        if !ok {
            new.push(c.clone());
            continue;
        }
        changed = true;
        let cb = c.bx("bbox");
        for k in k0..k1 {
            let sv = &subs[&k];
            new.push(dd(vec![
                ("r", c.g("r")),
                ("c", it(k)),
                ("rs", it(1)),
                ("cs", it(1)),
                ("bbox", bbt([xs[k as usize], cb[1], xs[k as usize + 1], cb[3]])),
                ("paras", if sv.is_empty() { lst(vec![]) } else { lst(vec![lst(sv.clone())]) }),
                ("hole", V::Bool(sv.is_empty())),
                ("_lines", lst(sv.iter().map(|s| lst(vec![s.clone()])).collect())),
            ]));
        }
    }
    if changed {
        new.sort_by_key(|c| (gi(c, "r"), gi(c, "c")));
        t.setk("cells", lst(new));
    }
}
fn split_banded_rows(t: &V) {
    let cells = cells_of(t);
    let mut first: BTreeMap<i64, Vec<Bb>> = BTreeMap::new();
    let mut band: BTreeMap<i64, (f64, f64)> = BTreeMap::new();
    for c in &cells {
        if gi(c, "rs") == 1 && !c.tr("tables") {
            let (r, b) = (gi(c, "r"), c.bx("bbox"));
            let e = band.entry(r).or_insert((b[1], b[3]));
            *e = (pmin(e.0, b[1]), pmax(e.1, b[3]));
            let mut m: Option<Bb> = None;
            for s in seg_lines(c).iter().flatten() {
                let sb = s.bx("bbox");
                if m.map_or(true, |x| sb[1] < x[1]) {
                    m = Some(sb);
                }
            }
            if let Some(m) = m {
                first.entry(r).or_default().push(m);
            }
        }
    }
    let one: Vec<(i64, i64)> = cells.iter().filter(|c| gi(c, "rs") >= 2 && c.get("paras").map_or(0, |p| p.seq().iter().map(|x| x.ll()).sum::<usize>()) == 1).map(|c| (gi(c, "r"), gi(c, "rs"))).collect();
    let (mut new, mut changed): (Vec<V>, bool) = (vec![], false);
    for c in &cells {
        let (r0, rs) = (gi(c, "r"), gi(c, "rs"));
        let mut ls: Vec<V> = c.get("paras").map_or(vec![], |p| p.seq().iter().flat_map(|x| x.seq()).collect());
        ls.sort_by(|a, b| a.bx("bbox")[1].partial_cmp(&b.bx("bbox")[1]).unwrap());
        let mut ok = rs >= 2 && !one.contains(&(r0, rs)) && !c.tr("tables") && ls.len() as i64 >= rs && (r0..r0 + rs).all(|r| band.contains_key(&r) && first.contains_key(&r));
        let mut subs: BTreeMap<i64, Vec<V>> = (r0..r0 + rs).map(|r| (r, vec![])).collect();
        if ok {
            for l in &ls {
                let b = l.bx("bbox");
                let m = (b[1] + b[3]) / 2.0;
                match (r0..r0 + rs).find(|r| band[r].0 <= m && m <= band[r].1) {
                    Some(r) => subs.get_mut(&r).unwrap().push(l.clone()),
                    None => {
                        ok = false;
                        break;
                    }
                }
            }
            ok = ok && subs.iter().all(|(r, v)| {
                !v.is_empty() && {
                    let (b, z) = (v[0].bx("bbox"), v[0].f("size"));
                    first[r].iter().any(|x| (b[1] - x[1]).abs() <= 0.3 * z || (b[3] - x[3]).abs() <= 0.3 * z)
                }
            });
            if ok && rs == 2 && super::xp::wraps(&ls[0], &ls[1], c.bx("bbox")[2] - 0.5 * ls[0].f("size"), ls[0].f("size")) {
                ok = false;
            }
        }
        if !ok {
            new.push(c.clone());
            continue;
        }
        changed = true;
        let cb = c.bx("bbox");
        for r in r0..r0 + rs {
            let v = &subs[&r];
            new.push(dd(vec![
                ("r", it(r)),
                ("c", c.g("c")),
                ("rs", it(1)),
                ("cs", c.g("cs")),
                ("bbox", bbt([cb[0], band[&r].0, cb[2], band[&r].1])),
                ("paras", lst(vec![lst(v.clone())])),
                ("hole", V::Bool(false)),
                ("_lines", lst(v.iter().map(|l| lst(vec![l.clone()])).collect())),
            ]));
        }
    }
    if changed {
        new.sort_by_key(|c| (gi(c, "r"), gi(c, "c")));
        t.setk("cells", lst(new));
    }
}
pub fn split_spanning_numbers(t: &V) {
    if t.tr("nested") {
        return;
    }
    let cells = cells_of(t);
    let mut edge: BTreeMap<i64, Vec<(f64, f64)>> = BTreeMap::new();
    for c in &cells {
        if gi(c, "cs") == 1 && !c.tr("tables") {
            let b = c.bx("bbox");
            edge.entry(gi(c, "c")).or_default().push((b[0], b[2]));
        }
    }
    let mut cols: BTreeMap<i64, (f64, f64)> = edge.iter().map(|(k, v)| (*k, (median(&v.iter().map(|x| x.0).collect::<Vec<_>>(), 0.0), median(&v.iter().map(|x| x.1).collect::<Vec<_>>(), 0.0)))).collect();
    let xs = cluster_vals(&cells.iter().map(|c| c.bx("bbox")[0]).chain(cells.iter().map(|c| c.bx("bbox")[2])).collect::<Vec<_>>(), 2.5);
    let ncols = gi(t, "ncols");
    if xs.len() as i64 - 1 == ncols {
        cols = (0..ncols).map(|k| (k, (xs[k as usize], xs[k as usize + 1]))).collect();
    }
    let mut new: Vec<V> = vec![];
    let mut changed = false;
    for c in &cells {
        let lines: Vec<Vec<V>> = c.get("_lines").map_or(vec![], |l| l.seq().iter().map(|x| x.seq()).collect());
        let segs: Vec<V> = lines.iter().flatten().cloned().collect();
        let (k0, k1) = (gi(c, "c"), gi(c, "c") + gi(c, "cs"));
        let nnum = segs.iter().filter(|s| numtxt(&s.st("text"))).count();
        if gi(c, "cs") < 2 || c.tr("tables") || segs.len() < 2 || lines.iter().map(|l| l.len()).max().unwrap_or(0) < 2 || !segs.iter().all(|s| numtxt(&s.st("text")) || is_placeholder(&s.st("text"))) || (nnum as f64) < 0.5 * segs.len() as f64 {
            new.push(c.clone());
            continue;
        }
        let tol = 0.5 * median(&segs.iter().map(|s| s.f("size")).collect::<Vec<_>>(), 10.0);
        let mut ccols: Option<BTreeMap<i64, (f64, f64)>> = None;
        if (k0..k1).all(|k| cols.contains_key(&k)) {
            ccols = Some((k0..k1).map(|k| (k, cols[&k])).collect());
        } else if lines.len() >= 3 {
            let rowsv: Vec<Vec<V>> = lines.clone();
            let mn = segs.iter().map(|s| s.bx("bbox")[0]).fold(f64::INFINITY, pmin) - 1.0;
            let mx = segs.iter().map(|s| s.bx("bbox")[2]).fold(f64::NEG_INFINITY, pmax) + 1.0;
            let comp = rivers(&rowsv, mn, mx, pmax(4.0, 0.7 * 2.0 * tol), 0);
            let mut xs2 = vec![mn];
            xs2.extend(comp.iter().map(|(a, b)| (a + b) / 2.0));
            xs2.push(mx);
            if xs2.len() as i64 - 1 == gi(c, "cs") {
                ccols = Some((0..gi(c, "cs")).map(|i| (k0 + i, (xs2[i as usize], xs2[i as usize + 1]))).collect());
            }
        }
        let Some(cols_c) = ccols else {
            new.push(c.clone());
            continue;
        };
        let mut ok = true;
        let mut assign: Vec<i64> = vec![];
        for s in &segs {
            let sb = s.bx("bbox");
            let hit: Vec<i64> = (k0..k1).filter(|k| cols_c[k].0 - tol <= sb[0] && sb[2] <= cols_c[k].1 + tol).collect();
            if hit.len() != 1 {
                ok = false;
                break;
            }
            assign.push(hit[0]);
        }
        let aset: HashSet<i64> = assign.iter().copied().collect();
        if !ok || aset.len() < 2 {
            new.push(c.clone());
            continue;
        }
        changed = true;
        let mut subs: BTreeMap<i64, Vec<V>> = (k0..k1).map(|k| (k, vec![])).collect();
        let mut i = 0;
        for ln in &lines {
            let mut parts: Vec<(i64, Vec<V>)> = vec![];
            for s in ln {
                match parts.iter_mut().find(|p| p.0 == assign[i]) {
                    Some(p) => p.1.push(s.clone()),
                    None => parts.push((assign[i], vec![s.clone()])),
                }
                i += 1;
            }
            for (k, mut ss) in parts {
                ss.sort_by(|a, b| a.bx("bbox")[0].partial_cmp(&b.bx("bbox")[0]).unwrap());
                let m = ss[0].copy();
                m.setk("text", st(&ss.iter().map(|s| s.st("text").to_string()).collect::<Vec<_>>().join(" ")));
                m.setk("bbox", bbt(bounds_union(&ss)));
                subs.get_mut(&k).unwrap().push(m);
            }
        }
        let cb = c.bx("bbox");
        for k in k0..k1 {
            let nb = [cols_c[&k].0, cb[1], cols_c[&k].1, cb[3]];
            let sv = &subs[&k];
            new.push(dd(vec![
                ("r", c.g("r")),
                ("c", it(k)),
                ("rs", c.g("rs")),
                ("cs", it(1)),
                ("bbox", bbt(nb)),
                ("paras", if sv.is_empty() { lst(vec![]) } else { lst(vec![lst(sv.clone())]) }),
                ("hole", V::Bool(sv.is_empty())),
                ("_lines", if sv.is_empty() { lst(vec![]) } else { lst(vec![lst(sv.clone())]) }),
            ]));
        }
    }
    if changed {
        new.sort_by_key(|c| (gi(c, "r"), gi(c, "c")));
        t.setk("cells", lst(new));
    }
}
pub fn best_cut(rows: &[Vec<V>], r0: f64, r1: f64) -> f64 {
    let segs: Vec<Bb> = rows.iter().flatten().map(|s| s.bx("bbox")).collect();
    let mut best: Option<(i64, f64)> = None;
    let mut bx = (r0 + r1) / 2.0;
    let mut x = r0;
    while x <= r1 {
        let n = segs.iter().filter(|b| b[0] < x && x < b[2]).count() as i64;
        let key = (n, (x - (r0 + r1) / 2.0).abs());
        if best.is_none() || key.0 < best.unwrap().0 || (key.0 == best.unwrap().0 && key.1 < best.unwrap().1) {
            best = Some(key);
            bx = x;
        }
        x += 1.0;
    }
    bx
}
pub fn split_unruled_columns(t: &V) {
    if t.tr("nested") {
        return;
    }
    let cells = cells_of(t);
    let xs = cluster_vals(&cells.iter().map(|c| c.bx("bbox")[0]).chain(cells.iter().map(|c| c.bx("bbox")[2])).collect::<Vec<_>>(), 2.5);
    let nc = xs.len() as i64 - 1;
    if nc != gi(t, "ncols") || cells.iter().any(|c| gi(c, "c") + gi(c, "cs") > nc) {
        return;
    }
    let mut cuts_by_col: BTreeMap<i64, Vec<f64>> = BTreeMap::new();
    for k in 0..nc {
        let cs: Vec<&V> = cells.iter().filter(|c| gi(c, "c") == k && gi(c, "cs") == 1 && !c.tr("tables")).collect();
        let rows: Vec<Vec<V>> = cs.iter().flat_map(|c| c.get("_lines").map_or(vec![], |l| l.seq().iter().map(|x| x.seq()).collect::<Vec<_>>())).collect();
        if rows.len() < 3 {
            continue;
        }
        let sz = median(&rows.iter().flatten().map(|s| s.f("size")).collect::<Vec<_>>(), 10.0);
        let rv = rivers(&rows, xs[k as usize], xs[k as usize + 1], pmax(5.0, 0.7 * sz), std::cmp::max(0, (0.2 * rows.len() as f64) as i64));
        let mut good: Vec<f64> = vec![];
        for (r0, r1) in rv {
            let cut = best_cut(&rows, r0, r1);
            let left = rows.iter().filter(|r| r.iter().any(|s| s.bx("bbox")[2] <= cut)).count();
            let right = rows.iter().filter(|r| r.iter().any(|s| s.bx("bbox")[0] >= cut)).count();
            if left >= 2 && right >= 2 && (left + right) as f64 >= 0.6 * rows.len() as f64 + 2.0 {
                good.push(cut);
            }
        }
        if !good.is_empty() {
            cuts_by_col.insert(k, good);
        }
    }
    if cuts_by_col.is_empty() {
        return;
    }
    let mut newx: Vec<f64> = vec![];
    for k in 0..nc {
        newx.push(xs[k as usize]);
        if let Some(c) = cuts_by_col.get(&k) {
            newx.extend(c.iter().copied());
        }
    }
    newx.push(*xs.last().unwrap());
    let mut first: BTreeMap<i64, i64> = BTreeMap::new();
    let mut i = 0;
    for k in 0..nc {
        first.insert(k, i);
        i += 1 + cuts_by_col.get(&k).map_or(0, |c| c.len() as i64);
    }
    first.insert(nc, i);
    let mut out: Vec<V> = vec![];
    for c in &cells {
        let (k0, k1) = (gi(c, "c"), gi(c, "c") + gi(c, "cs"));
        if gi(c, "cs") == 1 && cuts_by_col.contains_key(&k0) && !c.tr("tables") {
            let nb = cuts_by_col[&k0].len() + 2;
            let bounds: Vec<f64> = (0..nb).map(|j| newx[(first[&k0] as usize) + j]).collect();
            let mut subs: Vec<Vec<V>> = vec![vec![]; bounds.len() - 1];
            for ln in c.get("_lines").map_or(vec![], |l| l.seq().iter().map(|x| x.seq()).collect::<Vec<_>>()) {
                let mut parts: Vec<(usize, Vec<V>)> = vec![];
                for s in &ln {
                    let sb = s.bx("bbox");
                    let cxm = (sb[0] + sb[2]) / 2.0;
                    let cnt = bounds[1..bounds.len() - 1].iter().filter(|&&b| cxm > b).count();
                    let j = std::cmp::min(subs.len() - 1, cnt);
                    match parts.iter_mut().find(|p| p.0 == j) {
                        Some(p) => p.1.push(s.clone()),
                        None => parts.push((j, vec![s.clone()])),
                    }
                }
                for (j, mut ss) in parts {
                    ss.sort_by(|a, b| a.bx("bbox")[0].partial_cmp(&b.bx("bbox")[0]).unwrap());
                    let merged = ss[0].copy();
                    merged.setk("text", st(&ss.iter().map(|s| s.st("text").to_string()).collect::<Vec<_>>().join(" ")));
                    merged.setk("bbox", bbt(bounds_union(&ss)));
                    subs[j].push(merged);
                }
            }
            let cb = c.bx("bbox");
            for (j, lines) in subs.iter().enumerate() {
                let nbx = [bounds[j], cb[1], bounds[j + 1], cb[3]];
                out.push(dd(vec![
                    ("r", c.g("r")),
                    ("c", it(first[&k0] + j as i64)),
                    ("rs", c.g("rs")),
                    ("cs", it(1)),
                    ("bbox", bbt(nbx)),
                    ("paras", if lines.is_empty() { lst(vec![]) } else { lst(vec![lst(lines.clone())]) }),
                    ("hole", V::Bool(lines.is_empty())),
                ]));
            }
        } else {
            let d = c.copy();
            d.setk("c", it(first[&k0]));
            d.setk("cs", it(first[&k1] - first[&k0]));
            out.push(d);
        }
    }
    out.sort_by_key(|c| (gi(c, "r"), gi(c, "c")));
    t.setk("cells", lst(out));
    t.setk("ncols", it(newx.len() as i64 - 1));
}
fn lum_str(color: &str) -> Option<f64> {
    let t = color.trim_matches(|c| c == '[' || c == ']');
    let mut v = vec![];
    for x in t.split(',') {
        v.push(super::st::py_float(x)?);
    }
    match v.len() {
        1 => Some(v[0]),
        3 => Some(0.3 * v[0] + 0.59 * v[1] + 0.11 * v[2]),
        4 => Some((1.0 - v[3]) * (1.0 - (0.3 * v[0] + 0.59 * v[1] + 0.11 * v[2]))),
        _ => None,
    }
}
fn bigrams(s: &str) -> HashSet<String> {
    let s: Vec<char> = pyre::sub(r"\s+", "", s).chars().collect();
    (0..s.len().saturating_sub(1)).map(|i| s[i..i + 2].iter().collect()).collect()
}
fn jaccard_ge(a: &str, b: &str) -> bool {
    let (x, y) = (bigrams(a), bigrams(b));
    !x.is_empty() && !y.is_empty() && (x.intersection(&y).count() as f64 / x.union(&y).count() as f64) >= 0.5
}
fn pure_num(t: &str) -> bool {
    pyre::is_match(r"^[\s\-+.,\d]+$", t)
}
fn year_re(t: &str) -> bool {
    pyre::is_match(r"^(1[89]|20)\d\d\s*년?$", t)
}
pub fn mark_header(t: &V) {
    let cells = cells_of(t);
    t.pop("_hweak");
    let nrows = gi(t, "nrows");
    if nrows < 2 {
        return;
    }
    let ncols = gi(t, "ncols");
    let row0: Vec<V> = cells.iter().filter(|c| gi(c, "r") == 0).cloned().collect();
    let mut hdr_rows = row0.iter().map(|c| gi(c, "rs")).max().unwrap_or(1);
    if hdr_rows >= nrows {
        hdr_rows = 1;
    }
    let bold = |c: &V| -> bool {
        let l = lines_of(c);
        !l.is_empty() && l.iter().all(|x| x.tr("bold"))
    };
    let head: Vec<V> = cells.iter().filter(|c| gi(c, "r") < hdr_rows).cloned().collect();
    let body: Vec<V> = cells.iter().filter(|c| gi(c, "r") >= hdr_rows).cloned().collect();
    let mut is_hdr = false;
    if !head.is_empty() && head.iter().all(|c| bold(c) || ctext(c).is_empty()) && !body.iter().all(|c| bold(c) || ctext(c).is_empty()) {
        is_hdr = true;
    } else {
        let lums = |cs: &[V]| -> Vec<Option<f64>> { cs.iter().flat_map(|c| lines_of(c)).map(|l| match l.get("color") { Some(V::Str(s)) => lum_str(&s), _ => None }).collect() };
        let hl: Vec<f64> = lums(&head).into_iter().flatten().collect();
        let bl: Vec<f64> = lums(&body).into_iter().flatten().collect();
        if !hl.is_empty() && !bl.is_empty() && hl.iter().cloned().fold(f64::INFINITY, pmin) >= 0.85 && (bl.iter().filter(|&&x| x >= 0.85).count() as f64) <= 0.2 * bl.len() as f64 {
            is_hdr = true;
        } else {
            let htxt: Vec<&V> = head.iter().filter(|c| !ctext(c).is_empty()).collect();
            let btxt: Vec<&V> = body.iter().filter(|c| !ctext(c).is_empty()).collect();
            let nz = |c: &V| -> String { let s = ctext(c); if s.is_empty() { "x".to_string() } else { s } };
            let hn = head.iter().filter(|c| num_cell(&nz(c))).count();
            let hpure = head.iter().filter(|c| pure_num(&nz(c)) && !year_re(strip(&ctext(c)))).count();
            let bn = btxt.iter().filter(|c| num_cell(&ctext(c))).count();
            let first_span: i64 = row0.iter().filter(|c| !ctext(c).is_empty()).map(|c| gi(c, "cs")).sum();
            let mut looks_data = (first_span as f64) < 0.5 * pmax(ncols as f64, row0.len() as f64) || hpure as f64 >= 0.5 * pmax(1.0, htxt.len() as f64);
            if !looks_data {
                let r1: Vec<&V> = body.iter().filter(|c| gi(c, "r") == hdr_rows && gi(c, "rs") == 1).collect();
                for hc_ in &head {
                    let ht = ctext(hc_);
                    if clen(&ht.replace(' ', "")) < 6 {
                        continue;
                    }
                    for bc in &r1 {
                        if gi(bc, "c") == gi(hc_, "c") && jaccard_ge(&ht, &ctext(bc)) {
                            looks_data = true;
                        }
                    }
                }
            }
            if looks_data {
            } else if hn == 0 && bn as f64 >= 0.3 * pmax(1.0, btxt.len() as f64) {
                is_hdr = true;
                t.setk("_hweak", V::Bool(true));
            } else if nrows >= 3 && head.iter().all(|c| clen(&ctext(c)) <= 30) && !htxt.is_empty() {
                is_hdr = true;
                t.setk("_hweak", V::Bool(true));
            } else if nrows == 2 && htxt.len() == head.len() && head.len() >= 2 && head.iter().all(|c| clen(&ctext(c)) <= 14) && btxt.iter().map(|c| clen(&ctext(c))).sum::<usize>() >= 2 * head.iter().map(|c| clen(&ctext(c))).sum::<usize>() {
                t.setk("_hweak", V::Bool(true));
                is_hdr = true;
            }
        }
    }
    if hdr_rows == 1 && nrows >= 3 && row0.iter().filter(|c| !ctext(c).is_empty()).count() == 1 && row0.len() == 1 && gi(&row0[0], "cs") >= 2 {
        let r1: Vec<&V> = cells.iter().filter(|c| gi(c, "r") == 1).collect();
        let r1t: Vec<&V> = r1.iter().copied().filter(|c| !ctext(c).is_empty()).collect();
        let r2: Vec<&V> = cells.iter().filter(|c| gi(c, "r") == 2 && gi(c, "rs") == 1).collect();
        if r1t.len() >= 2 && r1t.len() == r1.len() && r1t.iter().all(|c| clen(&ctext(c)) <= 30) && !r1t.iter().any(|c| num_cell(&ctext(c))) && !r1.iter().any(|c| gi(c, "rs") > 1) {
            let mut sim = false;
            for hc_ in &r1t {
                let ht = ctext(hc_);
                for bc in &r2 {
                    if gi(bc, "c") == gi(hc_, "c") && clen(&ht.replace(' ', "")) >= 6 && jaccard_ge(&ht, &ctext(bc)) {
                        sim = true;
                    }
                }
            }
            if !sim {
                for c in &cells {
                    c.setk("header", V::Bool(gi(c, "r") < 2));
                }
                return;
            }
        }
    }
    if is_hdr {
        let rowcells = |r: i64| -> Vec<&V> { cells.iter().filter(|c| gi(c, "r") == r && !ctext(c).is_empty()).collect() };
        for _ in 0..3 {
            let cur = rowcells(hdr_rows);
            let nxt = rowcells(hdr_rows + 1);
            if hdr_rows + 1 >= nrows || cur.len() < 2 || nxt.is_empty() {
                break;
            }
            if cur.iter().any(|c| num_cell(&ctext(c))) || cur.iter().any(|c| clen(&ctext(c)) > 40) {
                break;
            }
            if cells.iter().any(|c| gi(c, "r") == hdr_rows && gi(c, "rs") > 1) {
                break;
            }
            if nxt.len() < 2 || (nxt.iter().filter(|c| pure_num(&ctext(c))).count() as f64) < 0.6 * nxt.len() as f64 {
                let nn = rowcells(hdr_rows + 2);
                if hdr_rows + 2 < nrows && nxt.len() >= 2 && nn.len() >= 2 && !nxt.iter().any(|c| num_cell(&ctext(c))) && nn.iter().filter(|c| pure_num(&ctext(c))).count() as f64 >= 0.6 * nn.len() as f64 {
                    hdr_rows += 1;
                    continue;
                }
                break;
            }
            hdr_rows += 1;
            break;
        }
    }
    for c in &cells {
        c.setk("header", V::Bool(is_hdr && gi(c, "r") < hdr_rows));
    }
}

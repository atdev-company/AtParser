// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-FileCopyrightText: Copyright (c) 2004-2016 Yusuke Shinyama
// SPDX-FileCopyrightText: Copyright (c) 2015 Jeremy Singer-Vine
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0 AND MIT
// Contains parts derived from pdfplumber (MIT, (c) Jeremy Singer-Vine) and pdfminer.six (MIT, (c) Yusuke Shinyama). See THIRD_PARTY_NOTICES.
use super::geom::*;
use super::h::*;
use super::st::pid;
use super::xg::*;
use super::xg2::*;
use super::xm::*;
use std::collections::{HashMap, HashSet};

pub struct Gray {
    pub w: usize,
    pub h: usize,
    pub ptr: *const u8,
    pub keep: Option<pyo3::Py<pyo3::PyAny>>,
    pub own: Option<std::sync::Arc<crate::e2e::pdf::pdfium::GrayBuf>>,
}
impl Gray {
    #[inline]
    fn px(&self, y: usize, x: usize) -> u8 {
        debug_assert!(y < self.h && x < self.w);
        unsafe { *self.ptr.add(y * self.w + x) }
    }
}
pub struct Img {
    pub b: Bb,
    pub src: Option<(f64, f64)>,
}
pub trait Host {
    fn gray(&self, dpi: i64) -> Option<Gray>;
    fn gray_lazy(&self, dpi: i64) -> Option<Gray> {
        self.gray(dpi)
    }
    fn need_rows(&self, _g: &Gray, _rows: &[(usize, usize)]) {}
    fn blank_raster(&self, i: usize) -> bool;
    fn flat_masked(&self, i: usize) -> bool;
    fn img_sig(&self, i: usize) -> Option<String>;
}
fn sb(s: &V) -> Bb {
    s.bx("bbox")
}
fn fbb(f: &V) -> Bb {
    f.bx("bbox")
}
fn ubb(v: &[V]) -> Bb {
    union_all(&v.iter().map(sb).collect::<Vec<_>>()).unwrap()
}
fn argmax_hist(vals: impl Iterator<Item = u8>) -> u8 {
    let mut h = [0usize; 256];
    for v in vals {
        h[v as usize] += 1;
    }
    let mut best = 0;
    for i in 0..256 {
        if h[i] > h[best] {
            best = i;
        }
    }
    best as u8
}

pub fn find_boxes(objs: &[Obj], segs: &[V], tables: &[V], w: f64, h: f64) -> Vec<V> {
    let pa = w * h;
    let mut boxes: Vec<V> = vec![];
    for (oi, o) in objs.iter().enumerate() {
        if o.kind == 1 {
            continue;
        }
        let b = o.b;
        let (bw, bh) = (b[2] - b[0], b[3] - b[1]);
        if bw < 12.0 || bh < 8.0 || area(&b) > 0.6 * pa {
            continue;
        }
        if o.kind == 2 && o.pts.len() < 4 {
            continue;
        }
        if !o.stroke && !o.fill {
            continue;
        }
        if tables.iter().any(|t| frac_inside(&b, &t.bx("bbox")) > 0.8) {
            continue;
        }
        let (mut inside, mut cut) = (0, false);
        for s in segs {
            let f = frac_inside(&sb(s), &b);
            if f >= 0.85 {
                inside += 1;
            } else if f > 0.15 {
                cut = true;
                break;
            }
        }
        if inside > 0 && !cut {
            boxes.push(dd(vec![("bbox", bbt(b)), ("src", st(obj_kind_str(o.kind))), ("obj", it(oi as i64))]));
        }
    }
    boxes.extend(line_frames(objs, segs, tables, w, h));
    let mut srt = boxes.clone();
    srt.sort_by(|a, b| (-area(&fbb(a))).partial_cmp(&(-area(&fbb(b)))).unwrap());
    let mut out: Vec<V> = vec![];
    for bx in srt {
        let bb = fbb(&bx);
        if out.iter().any(|o| inter_area(&bb, &fbb(o)) > 0.9 * pmax(area(&bb), area(&fbb(o)))) {
            continue;
        }
        out.push(bx);
    }
    out
}
fn r1(x: f64) -> f64 {
    roundn(x, 1)
}
pub fn line_frames(objs: &[Obj], segs: &[V], tables: &[V], w: f64, h: f64) -> Vec<V> {
    if segs.is_empty() {
        return vec![];
    }
    let em = median(&segs.iter().map(|s| s.f("size")).collect::<Vec<_>>(), 10.0);
    let tol = pmax(1.5, 0.3 * em);
    let mut vv: Vec<(f64, f64, f64)> = vec![];
    let mut hh: Vec<(f64, f64, f64)> = vec![];
    for o in objs {
        let b = o.b;
        let (bw, bh) = (b[2] - b[0], b[3] - b[1]);
        if !o.stroke && !(o.kind == 0 && o.fill && !o.white) {
            continue;
        }
        if o.kind != 1 && o.kind != 0 {
            continue;
        }
        if bw <= 2.0 && bh >= 1.0 * em {
            vv.push(((b[0] + b[2]) / 2.0, b[1], b[3]));
        } else if bh <= 2.0 && bw >= 1.5 * em {
            hh.push(((b[1] + b[3]) / 2.0, b[0], b[2]));
        }
    }
    if vv.len() < 2 || hh.is_empty() {
        return vec![];
    }
    let uniq = |v: Vec<(f64, f64, f64)>| -> Vec<(f64, f64, f64)> {
        let mut x: Vec<(f64, f64, f64)> = v.iter().map(|a| (r1(a.0), r1(a.1), r1(a.2))).collect();
        x.sort_by(|a, b| a.partial_cmp(b).unwrap());
        x.dedup();
        x
    };
    let vv = uniq(vv);
    let hh = uniq(hh);
    let pa = w * h;
    let mut out: Vec<V> = vec![];
    let hl: Vec<(f64, f64, f64)> = hh.iter().copied().filter(|x| x.2 - x.1 >= 3.0 * em).collect();
    let nv = vv.len();
    for i in 0..nv {
        let (xl, tl, bl) = vv[i];
        for j in i + 1..nv {
            let (xr, tr, br) = vv[j];
            if xr - xl < 12.0 {
                continue;
            }
            if !(bl - tl >= 1.5 * em) && !(br - tr >= 1.5 * em) {
                continue;
            }
            if bl - tl < 1.5 * em && br - tr < 1.5 * em {
                continue;
            }
            if pmax(bl - tl, br - tr) < 1.5 * em {
                continue;
            }
            let (mut top, mut bot) = (pmin(tl, tr), pmax(bl, br));
            let (lo, hi) = (pmax(tl, tr), pmin(bl, br));
            let (mut tabbed, mut tha) = (false, 0.0);
            let mut ty: Option<f64> = None;
            let short = hi - lo < 0.6 * (bot - top) || bot - top < 8.0;
            if short || (tl - tr).abs() > tol {
                for &(hy, ha, hc) in &hl {
                    if lo - 3.0 * em <= hy && hy <= lo - tol && hc - ha >= 3.0 * em && ha > xl - tol && hc < xr + tol && ((hc - xr).abs() <= tol || (ha - xl).abs() <= tol) {
                        if ty.is_none() || hy < ty.unwrap() {
                            ty = Some(hy);
                            tha = ha;
                        }
                    }
                }
                if let Some(t_) = ty {
                    if hi - t_ < 2.0 * em || pmin(tl, tr) > t_ + tol {
                        ty = None;
                    }
                }
                if let Some(t_) = ty {
                    if vv.iter().any(|&(vx, vt, vb)| xl + tol < vx && vx < xr - tol && vt <= t_ + 2.0 * em && vb >= hi - 2.0 * em)
                        || vv.iter().any(|&(vx, vt, vb)| vx < pmin(xl, xr) - tol && pmin(vb, hi) - pmax(vt, t_) >= 0.5 * (hi - t_))
                    {
                        ty = None;
                    }
                }
                if ty.is_none() && short {
                    continue;
                }
                if let Some(t_) = ty {
                    top = t_;
                    bot = hi;
                    tabbed = true;
                }
            }
            if pmin(bl - tl, br - tr) < 1.5 * em && !tabbed {
                continue;
            }
            let closes = |y: f64| -> bool { hh.iter().any(|&(hy, ha, hc)| (hy - y).abs() <= tol && ha <= xl + tol && hc >= xr - tol) };
            if !tabbed && !(((bl - br).abs() <= tol) && closes(bot)) && !(((tl - tr).abs() <= tol) && closes(top)) {
                continue;
            }
            let b = [xl, top, xr, bot];
            if area(&b) > 0.6 * pa || tables.iter().any(|t| frac_inside(&b, &t.bx("bbox")) > 0.8) {
                continue;
            }
            let (mut inside, mut cut) = (0, false);
            for s in segs {
                let sbx = sb(s);
                let f = frac_inside(&sbx, &b);
                if tabbed && sbx[2] <= tha + tol && sbx[1] < ty.unwrap() + tol && f > 0.15 {
                    if f >= 0.85 {
                        inside += 1;
                    }
                    continue;
                }
                if f >= 0.85 {
                    inside += 1;
                } else if f > 0.15 {
                    cut = true;
                    break;
                }
            }
            if inside > 0 && !cut {
                out.push(dd(vec![("bbox", bbt(b)), ("src", st("frame"))]));
            }
        }
    }
    out
}

pub fn uf_clusters(bbs0: &[Bb], gap: f64) -> Vec<Vec<usize>> {
    let n = bbs0.len();
    let mut parent: Vec<usize> = (0..n).collect();
    fn find(p: &mut Vec<usize>, mut i: usize) -> usize {
        while p[i] != i {
            p[i] = p[p[i]];
            i = p[i];
        }
        i
    }
    let bbs: Vec<Bb> = bbs0.iter().map(|b| expand(b, gap)).collect();
    let mut order: Vec<usize> = (0..n).collect();
    order.sort_by(|&a, &b| bbs[a][0].partial_cmp(&bbs[b][0]).unwrap());
    for ii in 0..n {
        let i = order[ii];
        for &j in &order[ii + 1..] {
            if bbs[j][0] > bbs[i][2] {
                break;
            }
            if v_overlap(&bbs[i], &bbs[j]) >= 0.0 && h_overlap(&bbs[i], &bbs[j]) >= 0.0 {
                let (a, b) = (find(&mut parent, i), find(&mut parent, j));
                if a != b {
                    parent[a] = b;
                }
            }
        }
    }
    let mut groups: Vec<(usize, Vec<usize>)> = vec![];
    for i in 0..n {
        let r = find(&mut parent, i);
        match groups.iter_mut().find(|g| g.0 == r) {
            Some(g) => g.1.push(i),
            None => groups.push((r, vec![i])),
        }
    }
    groups.into_iter().map(|g| g.1).collect()
}
pub fn is_frame_x(cl: &[&Obj], bb: &Bb) -> bool {
    for o in cl {
        let b = o.b;
        let thin = (b[3] - b[1]) <= 3.0 || (b[2] - b[0]) <= 3.0;
        if o.kind == 2 && !thin {
            if (b[2] - b[0]) > 20.0 && (b[3] - b[1]) > 20.0 {
                if o.fill && !o.white {
                    return false;
                }
                continue;
            }
        }
        if o.kind == 0 && !thin && !(o.fill && !o.white) {
            continue;
        }
        if o.kind == 0 && !thin {
            return false;
        }
        let near = (b[0] - bb[0]).abs() < 4.0 || (b[2] - bb[2]).abs() < 4.0 || (b[1] - bb[1]).abs() < 4.0 || (b[3] - bb[3]).abs() < 4.0;
        if !near {
            return false;
        }
    }
    let tol = pmax(4.0, 0.15 * pmin(bb[2] - bb[0], bb[3] - bb[1]));
    let hs: Vec<Bb> = cl.iter().map(|o| o.b).filter(|b| (b[3] - b[1]) <= 3.0 && (b[2] - b[0]) > 3.0).collect();
    let vs: Vec<Bb> = cl.iter().map(|o| o.b).filter(|b| (b[2] - b[0]) <= 3.0 && (b[3] - b[1]) > 3.0).collect();
    if !hs.is_empty() && !hs.iter().any(|b| (b[1] - bb[1]).abs() < tol || (b[3] - bb[3]).abs() < tol) {
        return false;
    }
    if !vs.is_empty() && !vs.iter().any(|b| (b[0] - bb[0]).abs() < tol || (b[2] - bb[2]).abs() < tol) {
        return false;
    }
    true
}

fn rnd(v: f64, sc: f64) -> i64 {
    round0(v * sc)
}
pub fn unpainted(items: &[(Bb, i64)], arr: &Gray, sc: f64) -> HashSet<usize> {
    let (h_, w_) = (arr.h as i64, arr.w as i64);
    let mut out = HashSet::new();
    for (si, (sbx, nch)) in items.iter().enumerate() {
        if *nch < 2 {
            continue;
        }
        let (mut a0, mut b0, mut a1, mut b1) = (rnd(sbx[0], sc), rnd(sbx[1], sc), rnd(sbx[2], sc), rnd(sbx[3], sc));
        a0 = std::cmp::max(a0, 0);
        b0 = std::cmp::max(b0, 0);
        a1 = std::cmp::min(a1, w_);
        b1 = std::cmp::min(b1, h_);
        if (a1 - a0) * (b1 - b0) < 60 || a1 - a0 < 4 || b1 - b0 < 14 {
            continue;
        }
        let (rw, rh) = ((a1 - a0) as usize, (b1 - b0) as usize);
        let mut keep = vec![true; rw * rh];
        for (oi, (ob, _)) in items.iter().enumerate() {
            if oi == si || inter_area(ob, sbx) <= 0.0 {
                continue;
            }
            let (c0, d0, c1, d1) = (rnd(ob[0], sc), rnd(ob[1], sc), rnd(ob[2], sc), rnd(ob[3], sc));
            let (c0, d0, c1, d1) = (std::cmp::max(c0 - 1, a0), std::cmp::max(d0 - 1, b0), std::cmp::min(c1 + 1, a1), std::cmp::min(d1 + 1, b1));
            if c1 > c0 && d1 > d0 {
                for y in d0 - b0..d1 - b0 {
                    for x in c0 - a0..c1 - a0 {
                        keep[y as usize * rw + x as usize] = false;
                    }
                }
            }
        }
        let mut px: Vec<u8> = vec![];
        for y in 0..rh {
            for x in 0..rw {
                if keep[y * rw + x] {
                    px.push(arr.px(b0 as usize + y, a0 as usize + x));
                }
            }
        }
        if px.len() < 60 || (px.len() as f64) < 0.2 * (rw * rh) as f64 {
            continue;
        }
        let bg = argmax_hist(px.iter().copied()) as i16;
        let cnt = px.iter().filter(|&&p| (p as i16 - bg).abs() > 12).count();
        if cnt <= 1 {
            out.insert(si);
        }
    }
    out
}
pub fn unpainted_overdraw(cx: &Ctx, segs: &[V], shot: &Gray, sc: f64) -> HashSet<usize> {
    struct Run {
        bbox: Bb,
        nchar: i64,
        chars: Vec<usize>,
    }
    let mut runs_all: Vec<Vec<Run>> = vec![];
    for s in segs {
        let mut by: Vec<((String, i64), Vec<usize>)> = vec![];
        for c in seg_chars(s) {
            let ch = cx.c(c);
            if ch.solid() {
                let key = (ch.font.to_string(), (roundn(ch.size, 1) * 1000.0).round() as i64);
                match by.iter_mut().find(|e| e.0 == key) {
                    Some(e) => e.1.push(c),
                    None => by.push((key, vec![c])),
                }
            }
        }
        if by.len() < 2 {
            continue;
        }
        let runs: Vec<Run> = by.into_iter().map(|(_, cs)| Run { bbox: union_all(&cs.iter().map(|&c| cx.c(c).bbox()).collect::<Vec<_>>()).unwrap(), nchar: cs.len() as i64, chars: cs }).collect();
        let mut hit = false;
        for i in 0..runs.len() {
            for j in i + 1..runs.len() {
                if inter_area(&runs[i].bbox, &runs[j].bbox) > 0.3 * pmin(area(&runs[i].bbox), area(&runs[j].bbox)) {
                    hit = true;
                }
            }
        }
        if hit {
            runs_all.push(runs);
        }
    }
    let mut out: HashSet<usize> = HashSet::new();
    for runs in &runs_all {
        let items: Vec<(Bb, i64)> = runs.iter().map(|r| (r.bbox, r.nchar)).collect();
        let gh = unpainted(&items, shot, sc);
        if gh.len() == runs.len() {
            continue;
        }
        for (ri, r) in runs.iter().enumerate() {
            if gh.contains(&ri) {
                out.extend(r.chars.iter().copied());
                let c0 = cx.c(r.chars[0]);
                for sg in segs {
                    for c in seg_chars(sg) {
                        let ch = cx.c(c);
                        if !ch.solid() && ch.font == c0.font && roundn(ch.size, 1) == roundn(c0.size, 1) && inter_area(&ch.bbox(), &r.bbox) > 0.0 {
                            out.insert(c);
                        }
                    }
                }
            }
        }
    }
    out
}
pub fn buried_chars(cx: &Ctx, chars: &[usize], skip: &HashSet<usize>) -> Vec<usize> {
    let ch: Vec<usize> = chars.iter().copied().filter(|&c| cx.c(c).solid()).collect();
    let rkey = |c: usize| -> (String, i64, i64) {
        let x = cx.c(c);
        (x.font.to_string(), (roundn(x.size, 1) * 1000.0).round() as i64, round0(x.top / 1.5))
    };
    let cell = 16.0;
    let todo: Vec<usize> = ch.iter().copied().filter(|c| !skip.contains(c) && cx.c(*c).x1 - cx.c(*c).x0 > 0.0 && cx.c(*c).bottom - cx.c(*c).top > 0.0).collect();
    if todo.is_empty() {
        return vec![];
    }
    let thr = 1.15 * todo.iter().map(|&c| cx.c(c).size).fold(f64::INFINITY, pmin);
    let mut grid: HashMap<(i64, i64), Vec<usize>> = HashMap::new();
    let mut mxs: Option<f64> = None;
    for &c in &ch {
        let x = cx.c(c);
        if !(x.size >= thr) {
            continue;
        }
        if mxs.is_none() || x.size > mxs.unwrap() {
            mxs = Some(x.size);
        }
        for gx in (x.x0 / cell).floor() as i64..=(x.x1 / cell).floor() as i64 {
            for gy in (x.top / cell).floor() as i64..=(x.bottom / cell).floor() as i64 {
                grid.entry((gx, gy)).or_default().push(c);
            }
        }
    }
    if grid.is_empty() {
        return vec![];
    }
    let mxs = mxs.unwrap();
    let mut rlen: Option<HashMap<(String, i64, i64), i64>> = None;
    let mut out = vec![];
    for &c in &todo {
        let x = cx.c(c);
        if 1.15 * x.size > mxs {
            continue;
        }
        let mut seen: Vec<usize> = vec![];
        for gx in (x.x0 / cell).floor() as i64..=(x.x1 / cell).floor() as i64 {
            for gy in (x.top / cell).floor() as i64..=(x.bottom / cell).floor() as i64 {
                if let Some(g) = grid.get(&(gx, gy)) {
                    for &o in g {
                        let oc = cx.c(o);
                        if oc.size >= 1.15 * x.size && oc.x0 < x.x1 && oc.x1 > x.x0 && oc.top < x.bottom && oc.bottom > x.top && !seen.contains(&o) {
                            seen.push(o);
                        }
                    }
                }
            }
        }
        if seen.is_empty() {
            continue;
        }
        let (mut n, mut hit) = (0, 0);
        for i in 0..4 {
            for j in 0..4 {
                let px = x.x0 + (i as f64 + 0.5) * (x.x1 - x.x0) / 4.0;
                let py = x.top + (j as f64 + 0.5) * (x.bottom - x.top) / 4.0;
                n += 1;
                if seen.iter().any(|&o| { let oc = cx.c(o); oc.x0 <= px && px <= oc.x1 && oc.top <= py && py <= oc.bottom }) {
                    hit += 1;
                }
            }
        }
        if hit as f64 >= 0.7 * n as f64 {
            if rlen.is_none() {
                let mut m: HashMap<(String, i64, i64), i64> = HashMap::new();
                for &cc in &ch {
                    *m.entry(rkey(cc)).or_insert(0) += 1;
                }
                rlen = Some(m);
            }
            let rl = rlen.as_ref().unwrap();
            if 2 * rl[&rkey(c)] <= seen.iter().map(|&o| rl[&rkey(o)]).max().unwrap() {
                out.push(c);
            }
        }
    }
    out
}
pub fn hidden_small_chars(cx: &Ctx, host: &dyn Host, chars: &[usize], body_size: f64, w: f64, h: f64) -> HashSet<usize> {
    let cand0: Vec<usize> = chars.iter().copied().filter(|&c| cx.c(c).solid() && cx.c(c).size < 0.8 * body_size).collect();
    let cand_set: HashSet<usize> = cand0.iter().copied().collect();
    let mut cand = cand0.clone();
    cand.extend(buried_chars(cx, chars, &cand_set));
    if cand.len() < 8 {
        return HashSet::new();
    }
    let mut sizes: Vec<f64> = cand.iter().map(|&c| cx.c(c).size).collect();
    sizes.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let small = sizes[cand.len() / 10];
    let sc = pmin(pmin(8.0, pmax(1.5, 20.0 / pmax(small, 0.1))), (3.0e7 / pmax(w * h, 1.0)).powf(0.5));
    let arr = match host.gray_lazy((72.0 * sc) as i64) {
        Some(a) => a,
        None => return HashSet::new(),
    };
    let (h_, w_) = (arr.h, arr.w);
    let (sx, sy) = (w_ as f64 / w, h_ as f64 / h);
    let cand_ids: HashSet<usize> = cand.iter().copied().collect();
    let big: Vec<usize> = chars.iter().copied().filter(|&c| cx.c(c).size >= 0.8 * body_size).collect();
    let refall: Vec<usize> = chars.iter().copied().filter(|&c| { let t = &cx.c(c).text; !t.is_empty() && t.chars().all(isalnum) && cx.c(c).size >= 0.8 * body_size }).collect();
    let step = std::cmp::max(1, big.len() / 60);
    let lim = std::cmp::min(400, refall.len());
    let refs: Vec<usize> = (0..lim).step_by(step).map(|i| refall[i]).collect();
    {
        let mut rows: Vec<(usize, usize)> = vec![];
        for &c in &refs {
            let x = cx.c(c);
            let y0 = (pmax(x.top, 0.0) * sy) as usize;
            let y1 = (pmin(x.bottom, h) * sy + 0.999) as usize;
            let x0 = (pmax(x.x0, 0.0) * sx) as usize;
            let x1 = (pmin(x.x1, w) * sx + 0.999) as usize;
            let (y1c, x1c) = (std::cmp::min(y1, h_), std::cmp::min(x1, w_));
            if y0 < y1c && x0 < x1c {
                rows.push((y0, y1c));
            }
        }
        for &c in &cand {
            let x = cx.c(c);
            if x.size * pmin(sx, sy) < 5.0 || !x.text.chars().all(isalnum) || x.text.is_empty() {
                continue;
            }
            let cb = x.bbox();
            let (b0, b1) = ((pmax(cb[1], 0.0) * sy) as i64, (pmin(cb[3], h) * sy + 0.999) as i64);
            let (a0, a1) = ((pmax(cb[0], 0.0) * sx) as i64, (pmin(cb[2], w) * sx + 0.999) as i64);
            if a1 - a0 < 2 || b1 - b0 < 2 {
                continue;
            }
            rows.push((b0 as usize, std::cmp::min(b1 as usize, h_)));
        }
        host.need_rows(&arr, &rows);
    }
    if !refs.is_empty() {
        let mut good = 0;
        for &c in &refs {
            let x = cx.c(c);
            let y0 = (pmax(x.top, 0.0) * sy) as usize;
            let y1 = (pmin(x.bottom, h) * sy + 0.999) as usize;
            let x0 = (pmax(x.x0, 0.0) * sx) as usize;
            let x1 = (pmin(x.x1, w) * sx + 0.999) as usize;
            let (y1c, x1c) = (std::cmp::min(y1, h_), std::cmp::min(x1, w_));
            if y0 < y1c && x0 < x1c {
                let mut vals = vec![];
                for y in y0..y1c {
                    for xx in x0..x1c {
                        vals.push(arr.px(y, xx));
                    }
                }
                let bg = argmax_hist(vals.iter().copied()) as i16;
                if vals.iter().filter(|&&p| (p as i16 - bg).abs() > 12).count() > 1 {
                    good += 1;
                }
            }
        }
        if (good as f64) < 0.85 * refs.len() as f64 {
            return HashSet::new();
        }
    }
    let allb: Vec<Bb> = chars.iter().copied().filter(|&c| cx.c(c).solid() && !cand_ids.contains(&c)).map(|c| cx.c(c).bbox()).collect();
    let cell = pmax(8.0, 3.0 * body_size);
    let mut grid: HashMap<(i64, i64), Vec<usize>> = HashMap::new();
    for (i, b) in allb.iter().enumerate() {
        for gx in (b[0] / cell).floor() as i64..=(b[2] / cell).floor() as i64 {
            for gy in (b[1] / cell).floor() as i64..=(b[3] / cell).floor() as i64 {
                grid.entry((gx, gy)).or_default().push(i);
            }
        }
    }
    let mut status: Vec<(usize, u8)> = vec![];
    let mut covered: HashSet<usize> = HashSet::new();
    let set_status = |status: &mut Vec<(usize, u8)>, c: usize, v: u8| match status.iter_mut().find(|e| e.0 == c) {
        Some(e) => e.1 = v,
        None => status.push((c, v)),
    };
    for &c in &cand {
        let x = cx.c(c);
        if x.size * pmin(sx, sy) < 5.0 {
            continue;
        }
        if !x.text.chars().all(isalnum) || x.text.is_empty() {
            set_status(&mut status, c, 2);
            continue;
        }
        let cb = x.bbox();
        let (a0, b0) = ((pmax(cb[0], 0.0) * sx) as i64, (pmax(cb[1], 0.0) * sy) as i64);
        let (a1, b1) = ((pmin(cb[2], w) * sx + 0.999) as i64, (pmin(cb[3], h) * sy + 0.999) as i64);
        if a1 - a0 < 2 || b1 - b0 < 2 {
            continue;
        }
        let (kw, kh) = ((a1 - a0) as usize, (b1 - b0) as usize);
        let mut keep = vec![true; kw * kh];
        let mut seen: Vec<usize> = vec![];
        for gx in (cb[0] / cell).floor() as i64..=(cb[2] / cell).floor() as i64 {
            for gy in (cb[1] / cell).floor() as i64..=(cb[3] / cell).floor() as i64 {
                if let Some(g) = grid.get(&(gx, gy)) {
                    for &j in g {
                        if !seen.contains(&j) {
                            seen.push(j);
                        }
                    }
                }
            }
        }
        for j in seen {
            let ob = allb[j];
            if inter_area(&ob, &cb) <= 0.08 * area(&cb) {
                continue;
            }
            let (c0, d0) = (std::cmp::max((ob[0] * sx) as i64 - a0, 0), std::cmp::max((ob[1] * sy) as i64 - b0, 0));
            let (c1, d1) = (std::cmp::min((ob[2] * sx + 0.999) as i64 - a0, a1 - a0), std::cmp::min((ob[3] * sy + 0.999) as i64 - b0, b1 - b0));
            if c1 > c0 && d1 > d0 {
                for y in d0..d1 {
                    for xx in c0..c1 {
                        keep[y as usize * kw + xx as usize] = false;
                    }
                }
            }
        }
        if (b1 as usize) > h_ || (a1 as usize) > w_ {
            panic!("hidden-small shape mismatch");
        }
        let mut vals = Vec::with_capacity(kw * kh);
        for y in 0..kh {
            for xx in 0..kw {
                vals.push(arr.px(b0 as usize + y, a0 as usize + xx));
            }
        }
        let bg = argmax_hist(vals.iter().copied()) as i16;
        let ink: Vec<bool> = vals.iter().map(|&p| (p as i16 - bg).abs() > 12).collect();
        let n_ink = ink.iter().filter(|&&b| b).count();
        let keep_n = keep.iter().filter(|&&b| b).count();
        if n_ink <= 1 {
            set_status(&mut status, c, 0);
        } else if (keep_n as f64 / keep.len() as f64) < 0.3 {
            set_status(&mut status, c, 2);
            covered.insert(c);
        } else {
            let n_ik = ink.iter().zip(keep.iter()).filter(|(a, b)| **a && **b).count();
            set_status(&mut status, c, if n_ik <= 1 { 0 } else { 1 });
        }
    }
    if !status.iter().any(|e| e.1 == 0) {
        return HashSet::new();
    }
    let ids: Vec<usize> = status.iter().map(|e| e.0).collect();
    let stat = |c: usize| status.iter().find(|e| e.0 == c).unwrap().1;
    let n = ids.len();
    let mut parent: Vec<usize> = (0..n).collect();
    fn find(p: &mut Vec<usize>, mut a: usize) -> usize {
        while p[a] != a {
            p[a] = p[p[a]];
            a = p[a];
        }
        a
    }
    let cs = 2.0;
    let mut g2: HashMap<(i64, i64), Vec<usize>> = HashMap::new();
    for (ix, &i) in ids.iter().enumerate() {
        let c = cx.c(i);
        g2.entry(((c.x0 / (cs * 4.0)).floor() as i64, (c.top / (cs * 4.0)).floor() as i64)).or_default().push(ix);
    }
    for (ix, &i) in ids.iter().enumerate() {
        let c = cx.c(i);
        let (gx, gy) = ((c.x0 / (cs * 4.0)).floor() as i64, (c.top / (cs * 4.0)).floor() as i64);
        for dx in -1..=1i64 {
            for dy in -1..=1i64 {
                if let Some(g) = g2.get(&(gx + dx, gy + dy)) {
                    for &jx in g {
                        if jx <= ix {
                            continue;
                        }
                        let o = cx.c(ids[jx]);
                        let m = 0.6 * pmax(c.size, o.size);
                        if o.x0 - c.x1 <= m && c.x0 - o.x1 <= m && o.top - c.bottom <= m && c.top - o.bottom <= m {
                            let (ra, rb) = (find(&mut parent, ix), find(&mut parent, jx));
                            parent[ra] = rb;
                        }
                    }
                }
            }
        }
    }
    let mut runs: Vec<(usize, Vec<usize>)> = vec![];
    for ix in 0..n {
        let r = find(&mut parent, ix);
        match runs.iter_mut().find(|e| e.0 == r) {
            Some(e) => e.1.push(ids[ix]),
            None => runs.push((r, vec![ids[ix]])),
        }
    }
    let mut out: HashSet<usize> = HashSet::new();
    for (_, r) in &runs {
        if r.iter().any(|&i| stat(i) == 1) {
            let shown: Vec<usize> = r.iter().copied().filter(|&i| stat(i) == 1).collect();
            for &i in r {
                if stat(i) == 0 {
                    out.insert(i);
                } else if stat(i) == 2 && cx.c(i).text.chars().all(isalnum) && !cx.c(i).text.is_empty() {
                    let cb = cx.c(i).bbox();
                    if shown.iter().any(|&o| inter_area(&cb, &cx.c(o).bbox()) > 0.3 * area(&cb)) {
                        out.insert(i);
                    }
                }
            }
        } else if r.iter().any(|&i| stat(i) == 0) {
            out.extend(r.iter().copied());
        } else {
            out.extend(r.iter().copied().filter(|i| covered.contains(i)));
        }
    }
    out
}
pub fn phantom_vector(f: &V, segs: &[V], shot: &Gray, sc: f64) -> bool {
    let (h_, w_) = (shot.h as i64, shot.w as i64);
    let fb = fbb(f);
    let (mut x0, mut y0, mut x1, mut y1) = (rnd(fb[0], sc), rnd(fb[1], sc), rnd(fb[2], sc), rnd(fb[3], sc));
    x0 = std::cmp::max(0, x0);
    y0 = std::cmp::max(0, y0);
    x1 = std::cmp::min(w_, x1);
    y1 = std::cmp::min(h_, y1);
    if x1 - x0 < 3 || y1 - y0 < 3 {
        return false;
    }
    let (rw, rh) = ((x1 - x0) as usize, (y1 - y0) as usize);
    let mut keep = vec![true; rw * rh];
    let pad = 1;
    for s in segs {
        let b = sb(s);
        let (a0, b0, a1, b1) = (rnd(b[0], sc), rnd(b[1], sc), rnd(b[2], sc), rnd(b[3], sc));
        let (a0, b0, a1, b1) = (std::cmp::max(a0 - pad, x0), std::cmp::max(b0 - pad, y0), std::cmp::min(a1 + pad, x1), std::cmp::min(b1 + pad, y1));
        if a1 > a0 && b1 > b0 {
            for y in b0 - y0..b1 - y0 {
                for x in a0 - x0..a1 - x0 {
                    keep[y as usize * rw + x as usize] = false;
                }
            }
        }
    }
    let mut px: Vec<u8> = vec![];
    for y in 0..rh {
        for x in 0..rw {
            if keep[y * rw + x] {
                px.push(shot.px(y0 as usize + y, x0 as usize + x));
            }
        }
    }
    if px.len() < 50 {
        return false;
    }
    let bg = argmax_hist(px.iter().copied()) as i16;
    let ink = px.iter().filter(|&&p| (p as i16 - bg).abs() > 12).count() as f64 / px.len() as f64;
    ink < 0.004
}
pub fn background_marks(host: &dyn Host, bg_fig: &V, segs: &[V], w: f64, h: f64, body_size: f64) -> Vec<Bb> {
    let Some(shot) = host.gray((72.0 * 1.5) as i64) else { return vec![] };
    let sc = 1.5;
    let body_size = pmin(body_size, 0.013 * h);
    let (h_, w_) = (shot.h, shot.w);
    let mut gm = vec![0i16; h_ * w_];
    for y in 0..h_ {
        for x in 0..w_ {
            let a = shot.px(y, x) as i16;
            let gx = if x == 0 { 0 } else { (a - shot.px(y, x - 1) as i16).abs() };
            let gy = if y == 0 { 0 } else { (a - shot.px(y - 1, x) as i16).abs() };
            gm[y * w_ + x] = if gx > gy { gx } else { gy };
        }
    }
    let mut edge: Vec<bool> = gm.iter().map(|&v| v > 10).collect();
    let pad = 2;
    for s in segs {
        let b = sb(s);
        let (a0, b0, a1, b1) = (rnd(b[0], sc), rnd(b[1], sc), rnd(b[2], sc), rnd(b[3], sc));
        let ya = std::cmp::max(0, b0 - pad);
        let yb = std::cmp::min(h_ as i64, b1 + pad);
        let xa = std::cmp::max(0, a0 - pad);
        let xb = std::cmp::min(w_ as i64, a1 + pad);
        if ya < yb && xa < xb {
            for y in ya..yb {
                for x in xa..xb {
                    edge[y as usize * w_ + x as usize] = false;
                }
            }
        }
    }
    let emean = edge.iter().filter(|&&b| b).count() as f64 / edge.len() as f64;
    if emean > 0.03 {
        return vec![];
    }
    let blk = std::cmp::max(2, rnd(0.25 * body_size, sc) as usize);
    let (gh, gw) = (h_ / blk, w_ / blk);
    let mut g = vec![false; gh * gw];
    for y in 0..gh {
        for x in 0..gw {
            let mut any = false;
            'o: for yy in 0..blk {
                for xx in 0..blk {
                    if edge[(y * blk + yy) * w_ + x * blk + xx] {
                        any = true;
                        break 'o;
                    }
                }
            }
            g[y * gw + x] = any;
        }
    }
    let r = std::cmp::max(1, round0(0.35 * body_size * sc / blk as f64));
    let mut d = vec![false; gh * gw];
    for y in 0..gh as i64 {
        for x in 0..gw as i64 {
            let mut v = false;
            for dy in -r..=r {
                for dx in -r..=r {
                    if dx * dx + dy * dy <= r * r {
                        let (yy, xx) = (y + dy, x + dx);
                        if yy >= 0 && yy < gh as i64 && xx >= 0 && xx < gw as i64 && g[yy as usize * gw + xx as usize] {
                            v = true;
                        }
                    }
                }
            }
            d[y as usize * gw + x as usize] = v;
        }
    }
    let mut lab = vec![0i32; gh * gw];
    let mut out: Vec<(Vec<f64>, f64)> = vec![];
    let mut n = 0;
    for y0 in 0..gh {
        for x0 in 0..gw {
            if d[y0 * gw + x0] && lab[y0 * gw + x0] == 0 {
                n += 1;
                let mut stack = vec![(y0, x0)];
                lab[y0 * gw + x0] = n;
                let (mut ys, mut xs) = (vec![], vec![]);
                while let Some((y, x)) = stack.pop() {
                    ys.push(y);
                    xs.push(x);
                    let nb = [(y as i64 + 1, x as i64), (y as i64 - 1, x as i64), (y as i64, x as i64 + 1), (y as i64, x as i64 - 1)];
                    for (yy, xx) in nb {
                        if yy >= 0 && yy < gh as i64 && xx >= 0 && xx < gw as i64 && d[yy as usize * gw + xx as usize] && lab[yy as usize * gw + xx as usize] == 0 {
                            lab[yy as usize * gw + xx as usize] = n;
                            stack.push((yy as usize, xx as usize));
                        }
                    }
                }
                let (ymin, ymax) = (*ys.iter().min().unwrap(), *ys.iter().max().unwrap());
                let (xmin, xmax) = (*xs.iter().min().unwrap(), *xs.iter().max().unwrap());
                let mut cnt = 0usize;
                for y in ymin..=ymax {
                    for x in xmin..=xmax {
                        if g[y * gw + x] {
                            cnt += 1;
                        }
                    }
                }
                let fill = cnt as f64 / ((ymax - ymin + 1) * (xmax - xmin + 1)) as f64;
                let rr = r as f64;
                let bx = vec![(xmin as f64 + rr) * blk as f64 / sc, (ymin as f64 + rr) * blk as f64 / sc, (xmax as f64 + 1.0 - rr) * blk as f64 / sc, (ymax as f64 + 1.0 - rr) * blk as f64 / sc];
                out.push((bx, fill));
            }
        }
    }
    if out.len() > 24 {
        return vec![];
    }
    let mut res: Vec<Bb> = vec![];
    let fb = fbb(bg_fig);
    for (bx, fill) in out {
        let bx: Bb = [bx[0], bx[1], bx[2], bx[3]];
        let (bw, bh) = (bx[2] - bx[0], bx[3] - bx[1]);
        if bw < 3.0 * body_size || bh < 3.0 * body_size {
            continue;
        }
        if bh > 0.15 * h || bw > 0.5 * w || (pmax(bw, bh) > 1.6 * pmin(bw, bh) && fill < 0.25) {
            continue;
        }
        if bx[0] <= fb[0] + 1.0 || bx[1] <= fb[1] + 1.0 || bx[2] >= fb[2] - 1.0 || bx[3] >= fb[3] - 1.0 {
            continue;
        }
        if fill < 0.15 {
            continue;
        }
        let tx: f64 = psum(&segs.iter().map(|s| inter_area(&bx, &sb(s))).collect::<Vec<_>>());
        if tx > 0.1 * bw * bh || segs.iter().any(|s| frac_inside(&sb(s), &bx) >= 0.5) {
            continue;
        }
        let (a0, b0, a1, b1) = (rnd(bx[0], sc), rnd(bx[1], sc), rnd(bx[2], sc), rnd(bx[3], sc));
        let (ya, yb) = (std::cmp::max(0, b0), b1);
        let (xa, xb) = (std::cmp::max(0, a0), a1);
        let yb = std::cmp::min(yb, h_ as i64);
        let xb = std::cmp::min(xb, w_ as i64);
        if ya >= yb || xa >= xb {
            panic!("empty max()");
        }
        let mut mx = i16::MIN;
        for y in ya..yb {
            for x in xa..xb {
                mx = std::cmp::max(mx, gm[y as usize * w_ + x as usize]);
            }
        }
        if mx < 60 {
            continue;
        }
        res.push(bx);
    }
    if (1..=6).contains(&res.len()) { res } else { vec![] }
}

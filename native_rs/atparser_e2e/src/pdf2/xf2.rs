// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use super::geom::*;
use super::h::*;
use super::st::pid;
use super::xf::*;
use super::xg::*;
use super::xg2::*;
use super::xm::*;
use std::collections::{HashMap, HashSet};

fn sb(s: &V) -> Bb {
    s.bx("bbox")
}
fn fbb(f: &V) -> Bb {
    f.bx("bbox")
}
fn ubb(v: &[V]) -> Bb {
    union_all(&v.iter().map(sb).collect::<Vec<_>>()).unwrap()
}
fn nch(s: &V) -> i64 {
    gi(s, "nchar")
}
fn free_label(s: &V, segs: &[V], body_size: f64) -> bool {
    let b = sb(s);
    if nch(s) > 30 || s.f("size") > 1.5 * body_size || b[2] - b[0] > 24.0 * s.f("size") {
        return false;
    }
    let sz = s.f("size");
    for o in segs {
        if o.ptr_eq(s) || !(0.7 * sz < o.f("size") && o.f("size") < 1.4 * sz) {
            continue;
        }
        let ob = sb(o);
        let g = pmax(b[1] - ob[3], ob[1] - b[3]);
        if 0.0 < g && g <= 0.8 * sz && pmin(b[2], ob[2]) - pmax(b[0], ob[0]) > 0.0 && ((b[0] - ob[0]).abs() <= 0.5 * sz || (b[2] - ob[2]).abs() <= 0.5 * sz) {
            return false;
        }
    }
    true
}
fn label_row(cx: &Ctx, s: &V) -> bool {
    let ch: Vec<usize> = seg_chars(s).into_iter().filter(|&c| cx.c(c).solid()).collect();
    ch.windows(2).filter(|w| cx.c(w[1]).x0 - cx.c(w[0]).x1 >= 0.8 * s.f("size")).count() >= 2
}
fn sticks_out(grp: &[V], fb: &Bb, body_size: f64) -> bool {
    let gx0 = grp.iter().map(|x| sb(x)[0]).fold(f64::INFINITY, pmin);
    let gx1 = grp.iter().map(|x| sb(x)[2]).fold(f64::NEG_INFINITY, pmax);
    gx0 <= fb[0] - 0.5 * body_size || gx1 >= fb[2] + 0.5 * body_size
}
fn parts_of(f: &V) -> Vec<Bb> {
    f.g("parts").seq().iter().map(to_bb).collect()
}
fn parts_v(p: &[Bb]) -> V {
    lst(p.iter().map(|b| bbt(*b)).collect())
}

fn absorb_labels(figs: &mut Vec<V>, elig_idx: &mut Vec<usize>, segs: &[V], tables: &[V], body_size: f64, pa: f64) {
    let mut elig: Vec<V> = vec![];
    for f in figs.iter() {
        let fb = fbb(f);
        if area(&fb) < 0.02 * pa {
            continue;
        }
        let ins: Vec<&V> = segs.iter().filter(|s| frac_inside(&sb(s), &expand(&fb, 1.5)) >= 0.7).collect();
        if ins.iter().any(|s| nch(s) > 40) {
            continue;
        }
        f.setk("_nin", it(ins.len() as i64));
        elig.push(f.clone());
    }
    let _ = elig_idx;
    for _ in 0..3 {
        let mut claims: Vec<(usize, Vec<(f64, usize, V)>)> = vec![];
        let owned: HashSet<usize> = segs
            .iter()
            .filter(|s| figs.iter().any(|g| frac_inside(&sb(s), &expand(&fbb(g), 1.5)) >= 0.7) || tables.iter().any(|t| inter_area(&sb(s), &t.bx("bbox")) > 0.0))
            .map(pid)
            .collect();
        let free: Vec<&V> = segs.iter().filter(|o| !owned.contains(&pid(o))).collect();
        let in_column = |s: &V| -> bool {
            let (b, sz) = (sb(s), s.f("size"));
            let sc = (b[0] + b[2]) / 2.0;
            let mut n = 0;
            for o in &free {
                if o.ptr_eq(s) || nch(o) > 16 {
                    continue;
                }
                let ob = sb(o);
                if ((ob[1] + ob[3]) / 2.0 - (b[1] + b[3]) / 2.0).abs() < 0.5 * sz || (ob[1] - b[1]).abs() > 8.0 * sz {
                    continue;
                }
                if (((ob[0] + ob[2]) / 2.0) - sc).abs() <= 0.5 * sz || (ob[0] - b[0]).abs() <= 0.5 * sz || (ob[2] - b[2]).abs() <= 0.5 * sz {
                    n += 1;
                }
            }
            n >= 2
        };
        let mut add_claim = |claims: &mut Vec<(usize, Vec<(f64, usize, V)>)>, s: &V, c: (f64, usize, V)| match claims.iter_mut().find(|e| e.0 == pid(s)) {
            Some(e) => e.1.push(c),
            None => claims.push((pid(s), vec![c])),
        };
        for (fi, f) in elig.iter().enumerate() {
            let fb = fbb(f);
            let raster = f.tr("raster");
            let n_ = gio(f, "n", 0);
            if !raster && n_ >= 3 {
                for s in segs {
                    let b = sb(s);
                    if owned.contains(&pid(s)) || inter_area(&b, &fb) < 0.3 * area(&b) || !free_label(s, segs, body_size) || in_column(s) {
                        continue;
                    }
                    add_claim(&mut claims, s, (0.0, fi, s.clone()));
                }
            }
            if !raster && n_ >= 3 {
                let inside_f: Vec<&V> = segs.iter().filter(|o| frac_inside(&sb(o), &expand(&fb, 1.5)) >= 0.7).collect();
                for s in segs {
                    let b = sb(s);
                    if owned.contains(&pid(s)) || nch(s) > 24 || !free_label(s, segs, body_size) || in_column(s) {
                        continue;
                    }
                    let dx = pmax(pmax(fb[0] - b[2], b[0] - fb[2]), 0.0);
                    if !(0.0 < dx && dx <= 2.0 * body_size && fb[1] <= b[1] && b[3] <= fb[3]) {
                        continue;
                    }
                    if inside_f.iter().any(|o| { let ob = sb(o); v_overlap(&ob, &b) >= 0.25 * pmin(ob[3] - ob[1], b[3] - b[1]) && pmax(ob[0] - b[2], b[0] - ob[2]) <= 6.0 * body_size }) {
                        add_claim(&mut claims, s, (dx, fi, s.clone()));
                    }
                }
            }
            let mut cand: Vec<(V, f64)> = vec![];
            for s in segs {
                let b = sb(s);
                if owned.contains(&pid(s)) || nch(s) > 24 || !free_label(s, segs, body_size) || in_column(s) {
                    continue;
                }
                let dy = pmax(pmax(fb[1] - b[3], b[1] - fb[3]), 0.0);
                let dx = pmax(pmax(fb[0] - b[2], b[0] - fb[2]), 0.0);
                if dy > 2.0 * body_size || dx > 0.0 || inter_area(&b, &fb) > 0.3 * area(&b) {
                    continue;
                }
                cand.push((s.clone(), dy));
            }
            let nin = gio(f, "_nin", 0);
            for r in seg_rows(&cand.iter().map(|c| c.0.clone()).collect::<Vec<_>>()) {
                if r.segs.len() >= (if nin != 0 { 2 } else { 3 }) {
                    for s in &r.segs {
                        let dy = cand.iter().find(|c| c.0.ptr_eq(s)).unwrap().1;
                        add_claim(&mut claims, s, (dy, fi, s.clone()));
                    }
                }
            }
        }
        let mut takes: Vec<(usize, Vec<V>)> = vec![];
        for (_, cl) in &claims {
            let mut best = &cl[0];
            for c in &cl[1..] {
                if c.0 < best.0 {
                    best = c;
                }
            }
            match takes.iter_mut().find(|t| t.0 == best.1) {
                Some(t) => t.1.push(best.2.clone()),
                None => takes.push((best.1, vec![best.2.clone()])),
            }
        }
        let mut grew = false;
        for (fi, tk) in &takes {
            let f = &elig[*fi];
            let mut bbs = vec![fbb(f)];
            bbs.extend(tk.iter().map(sb));
            let u = union_all(&bbs).unwrap();
            if area(&u) > 0.4 * pa || tables.iter().any(|t| inter_area(&u, &t.bx("bbox")) > inter_area(&fbb(f), &t.bx("bbox"))) {
                continue;
            }
            if u != fbb(f) {
                f.setk("bbox", bbt(u));
                grew = true;
            }
        }
        if !grew {
            break;
        }
    }
    let mut merged = true;
    while merged {
        merged = false;
        'outer: for ai in 0..elig.len() {
            for bi in 0..elig.len() {
                let (a, b) = (&elig[ai], &elig[bi]);
                if a.ptr_eq(b) || !(fbb(a)[1] < fbb(b)[1]) || a.tr("raster") || b.tr("raster") {
                    continue;
                }
                let (ab, bb) = (fbb(a), fbb(b));
                if (ab[0] - bb[0]).abs() > body_size || (ab[2] - bb[2]).abs() > body_size {
                    continue;
                }
                let gap = bb[1] - ab[3];
                if !(0.0 < gap && gap <= 4.0 * body_size) {
                    continue;
                }
                let mid: Vec<&V> = segs.iter().filter(|o| { let ob = sb(o); ob[1] >= ab[3] - 1.0 && ob[3] <= bb[1] + 1.0 && ob[2] > ab[0] && ob[0] < ab[2] }).collect();
                if mid.len() > 2 || mid.iter().any(|o| nch(o) > 24 || !free_label(o, segs, body_size)) {
                    continue;
                }
                let mut ub_ = vec![ab, bb];
                ub_.extend(mid.iter().map(|o| sb(o)));
                let u = union_all(&ub_).unwrap();
                if area(&u) > 0.4 * pa || tables.iter().any(|t| inter_area(&u, &t.bx("bbox")) > 0.0) {
                    continue;
                }
                a.setk("bbox", bbt(u));
                a.setk("n", it(gio(a, "n", 0) + gio(b, "n", 0)));
                let bptr = b.clone();
                figs.retain(|f| !f.ptr_eq(&bptr));
                elig.retain(|f| !f.ptr_eq(&bptr));
                merged = true;
                break 'outer;
            }
        }
    }
    for f in &elig {
        f.pop("_nin");
    }
}

fn shape_on(b: &Bb, objs: &[Obj]) -> bool {
    let (w, h) = (b[2] - b[0], b[3] - b[1]);
    objs.iter().any(|o| {
        let s = o.b;
        o.fill && o.kind != 1
            && 0.8 * w <= s[2] - s[0] && s[2] - s[0] <= 1.25 * w
            && 0.8 * h <= s[3] - s[1] && s[3] - s[1] <= 1.25 * h
            && (s[0] + s[2] - b[0] - b[2]).abs() <= 2.0 * pmax(4.0, 0.1 * w)
            && (s[1] + s[3] - b[1] - b[3]).abs() <= 2.0 * pmax(4.0, 0.1 * h)
    })
}

#[allow(clippy::too_many_arguments)]
pub fn find_figures(cx: &Ctx, host: &dyn Host, imgs: &[Img], objs: &[Obj], tables: &[V], boxes: &[V], segs: &[V], w: f64, h: f64, body_size: f64) -> Vec<V> {
    let pa = w * h;
    let mut figs: Vec<V> = vec![];
    #[derive(Clone, PartialEq)]
    struct Rast {
        b: Bb,
        sig: Option<String>,
    }
    let mut rast: Vec<Rast> = vec![];
    for (ii, im) in imgs.iter().enumerate() {
        let b = [pmax(0.0, im.b[0]), pmax(0.0, im.b[1]), pmin(w, im.b[2]), pmin(h, im.b[3])];
        if b[2] - b[0] < 1.0 || b[3] - b[1] < 1.0 {
            continue;
        }
        if host.blank_raster(ii) {
            continue;
        }
        if super::xmain::hcx("pdfshadow") && shape_on(&b, objs) && host.flat_masked(ii) {
            continue;
        }
        let (sw, sh) = im.src.unwrap_or((0.0, 0.0));
        if 0.0 < sw * sh && sw * sh <= 4.0 {
            continue;
        }
        rast.push(Rast { b, sig: host.img_sig(ii) });
    }
    let bgr: Vec<Rast> = rast.iter().filter(|o| area(&o.b) >= 0.8 * pa).cloned().collect();
    let top: Vec<&Rast> = rast.iter().filter(|o| area(&o.b) < 0.8 * pa && area(&o.b) >= 0.0015 * pa && pmin(o.b[2] - o.b[0], o.b[3] - o.b[1]) >= 10.0).collect();
    if !bgr.is_empty() && !top.is_empty() {
        rast.retain(|o| !bgr.contains(o));
    }
    for cl in uf_clusters(&rast.iter().map(|o| o.b).collect::<Vec<_>>(), 1.5) {
        let bb = union_all(&cl.iter().map(|&i| rast[i].b).collect::<Vec<_>>()).unwrap();
        if area(&bb) < 0.0015 * pa || pmin(bb[2] - bb[0], bb[3] - bb[1]) < 10.0 {
            continue;
        }
        let mut sigs: Vec<String> = cl.iter().map(|&i| rast[i].sig.clone().unwrap_or_else(|| "?".into())).collect();
        sigs.sort();
        sigs.dedup();
        figs.push(dd(vec![
            ("bbox", bbt(bb)),
            ("kind", st("image")),
            ("n", it(cl.len() as i64)),
            ("raster", V::Bool(true)),
            ("parts", parts_v(&cl.iter().map(|&i| rast[i].b).collect::<Vec<_>>())),
            ("sig", tuple(sigs.iter().map(|s| st(s)).collect())),
        ]));
    }
    let box_objs: HashSet<i64> = boxes.iter().filter_map(|b| match b.get("obj") { Some(V::Int(i)) => Some(i), _ => None }).collect();
    let mut pool: Vec<usize> = vec![];
    for (oi, o) in objs.iter().enumerate() {
        if box_objs.contains(&(oi as i64)) {
            continue;
        }
        if tables.iter().any(|t| frac_inside(&o.b, &expand(&t.bx("bbox"), 2.0)) > 0.9) {
            continue;
        }
        if o.kind == 0 && o.white && !o.stroke {
            continue;
        }
        pool.push(oi);
    }
    let mut vec_: Vec<V> = vec![];
    for cl in uf_clusters(&pool.iter().map(|&i| objs[i].b).collect::<Vec<_>>(), 3.0) {
        let cl_o: Vec<&Obj> = cl.iter().map(|&i| &objs[pool[i]]).collect();
        let bb = union_all(&cl_o.iter().map(|o| o.b).collect::<Vec<_>>()).unwrap();
        let (bw, bh) = (bb[2] - bb[0], bb[3] - bb[1]);
        if cl_o.iter().all(|o| (o.b[3] - o.b[1]) <= 3.0) {
            continue;
        }
        if is_frame_pub(&cl_o, &bb) {
            continue;
        }
        let npts: usize = cl_o.iter().filter(|o| o.kind == 2).map(|o| o.pts.len()).sum();
        let strong = !(bw < 12.0 || bh < 12.0 || area(&bb) < 0.003 * pa || (cl_o.len() < 3 && npts < 10));
        if !strong && (pmax(bw, bh) < 3.0 || area(&bb) > 0.003 * pa) {
            continue;
        }
        let slab = cl_o.iter().any(|o| o.kind == 0 && o.fill && !o.white && (o.b[3] - o.b[1]) > 3.0 && (o.b[2] - o.b[0]) > 3.0);
        vec_.push(dd(vec![("bbox", bbt(bb)), ("kind", st("image")), ("n", it(cl_o.len() as i64)), ("nv", it(cl_o.len() as i64)), ("raster", V::Bool(false)), ("parts", lst(vec![])), ("strong", V::Bool(strong)), ("slab", V::Bool(slab))]));
    }
    let gap = 3.0 * body_size;
    let mut merged = true;
    while merged {
        merged = false;
        'o1: for i in 0..vec_.len() {
            for j in i + 1..vec_.len() {
                let (a, b) = (&vec_[i], &vec_[j]);
                if !(a.tr("strong") || b.tr("strong")) {
                    continue;
                }
                let (ab, bb) = (fbb(a), fbb(b));
                let dx = pmax(pmax(ab[0] - bb[2], bb[0] - ab[2]), 0.0);
                let dy = pmax(pmax(ab[1] - bb[3], bb[1] - ab[3]), 0.0);
                if dy > gap || dx > 0.5 * gap {
                    continue;
                }
                let u = union_all(&[ab, bb]).unwrap();
                if area(&u) > 0.4 * pa {
                    continue;
                }
                let inside: Vec<&V> = segs.iter().filter(|s| frac_inside(&sb(s), &u) >= 0.7).collect();
                if inside.iter().any(|s| nch(s) > 40) {
                    continue;
                }
                if tables.iter().any(|t| inter_area(&u, &t.bx("bbox")) > 0.0) {
                    continue;
                }
                a.setk("bbox", bbt(u));
                a.setk("n", it(gio(a, "n", 0) + gio(b, "n", 0)));
                a.setk("strong", V::Bool(true));
                a.setk("nv", it(gio(a, "nv", 0) + gio(b, "nv", 0)));
                let sl = a.tr("slab") || b.tr("slab");
                a.setk("slab", V::Bool(sl));
                vec_.remove(j);
                merged = true;
                break 'o1;
            }
        }
    }
    for v in &vec_ {
        if !v.tr("strong") || v.tr("raster") {
            continue;
        }
        let mut vb = fbb(v);
        let lns: Vec<&Obj> = objs.iter().filter(|o| o.kind == 1 && frac_inside(&o.b, &expand(&vb, 1.0)) > 0.0).collect();
        let axis = lns.iter().any(|o| (o.b[3] - o.b[1]) <= 1.5 && (o.b[2] - o.b[0]) >= 0.8 * (vb[2] - vb[0]));
        let ticks = lns.iter().filter(|o| (o.b[2] - o.b[0]) <= 1.5 && (o.b[3] - o.b[1]) >= 0.5 * body_size).count();
        let tl = axis && ticks >= 2 && (vb[3] - vb[1]) <= 6.0 * body_size && (vb[2] - vb[0]) >= 6.0 * (vb[3] - vb[1]);
        if v.tr("slab") && !tl {
            continue;
        }
        if !(tl || ((vb[3] - vb[1]) <= 3.0 * body_size && (vb[2] - vb[0]) >= 8.0 * (vb[3] - vb[1]))) {
            continue;
        }
        let ob = vb;
        let mut grew = true;
        while grew {
            grew = false;
            for s in segs {
                let sbx = sb(s);
                let sz = s.f("size");
                if nch(s) > 40 || sz > 1.3 * body_size || (sbx[2] - sbx[0] > 24.0 * sz && !label_row(cx, s)) || frac_inside(&sbx, &vb) >= 0.7 {
                    continue;
                }
                if segs.iter().any(|o| {
                    let obb = sb(o);
                    !o.ptr_eq(s) && o.f("size") > 0.7 * sz && o.f("size") < 1.4 * sz && 0.0 < pmax(sbx[1] - obb[3], obb[1] - sbx[3]) + 0.0 && pmax(sbx[1] - obb[3], obb[1] - sbx[3]) <= 0.8 * sz && pmin(sbx[2], obb[2]) - pmax(sbx[0], obb[0]) > 0.0 && ((sbx[0] - obb[0]).abs() <= 0.5 * sz || (sbx[2] - obb[2]).abs() <= 0.5 * sz)
                }) {
                    continue;
                }
                let dy = pmax(pmax(vb[1] - sbx[3], sbx[1] - vb[3]), 0.0);
                if dy > 1.2 * body_size || pmin(vb[2], sbx[2]) - pmax(vb[0], sbx[0]) <= 0.0 {
                    continue;
                }
                let u = union_all(&[vb, sbx]).unwrap();
                if u[1] < ob[1] - 7.0 * body_size || u[3] > ob[3] + 7.0 * body_size {
                    continue;
                }
                if area(&u) > 0.25 * pa || tables.iter().any(|t| inter_area(&u, &t.bx("bbox")) > 0.0) {
                    continue;
                }
                vb = u;
                grew = true;
            }
        }
        if vb != fbb(v) {
            v.setk("spine", V::Bool(true));
        }
        v.setk("bbox", bbt(vb));
    }
    for v in &vec_ {
        if v.tr("strong") {
            v.pop("strong");
            figs.push(v.clone());
        }
    }
    let mut merged = true;
    while merged {
        merged = false;
        'o2: for i in 0..figs.len() {
            for j in i + 1..figs.len() {
                let (a, b) = (fbb(&figs[i]), fbb(&figs[j]));
                if inter_area(&a, &b) > 0.3 * pmin(area(&a), area(&b)) || contains(&a, &b, 2.0) || contains(&b, &a, 2.0) {
                    let (fi, fj) = (figs[i].clone(), figs[j].clone());
                    fi.setk("bbox", bbt(union_all(&[a, b]).unwrap()));
                    fi.setk("raster", V::Bool(fi.tr("raster") || fj.tr("raster")));
                    let sp = if fi.tr("spine") { fi.g("spine") } else { fj.get("spine").unwrap_or(V::None) };
                    fi.setk("spine", sp);
                    let mut pp = parts_of(&fi);
                    pp.extend(parts_of(&fj));
                    fi.setk("parts", parts_v(&pp));
                    let sg = |f: &V| -> Vec<String> { match f.get("sig") { Some(v) if v.truthy() => v.seq().iter().map(|x| x.as_str().to_string()).collect(), _ => vec![] } };
                    if fi.tr("sig") || fj.tr("sig") {
                        let mut s: Vec<String> = sg(&fi);
                        s.extend(sg(&fj));
                        s.sort();
                        s.dedup();
                        fi.setk("sig", tuple(s.iter().map(|x| st(x)).collect()));
                    }
                    fi.setk("n", it(gio(&fi, "n", 0) + gio(&fj, "n", 0)));
                    fi.setk("nv", it(gio(&fi, "nv", 0) + gio(&fj, "nv", 0)));
                    figs.remove(j);
                    merged = true;
                    break 'o2;
                }
            }
        }
    }
    let mut outside: Vec<V> = vec![];
    for f in &figs {
        let tt: Vec<&V> = tables.iter().filter(|t| frac_inside(&fbb(f), &t.bx("bbox")) > 0.9).collect();
        if tt.is_empty() {
            outside.push(f.clone());
        } else if f.tr("raster") {
            let mut t0 = tt[0];
            for t in &tt[1..] {
                if area(&t.bx("bbox")) < area(&t0.bx("bbox")) {
                    t0 = t;
                }
            }
            if !t0.has("cell_figs") {
                t0.setk("cell_figs", lst(vec![]));
            }
            t0.g("cell_figs").push(bbt(fbb(f)));
            t0.setk("_pw", fl(w));
        }
    }
    figs = outside;
    let mut shot: Option<Option<Gray>> = None;
    let mut kept: Vec<V> = vec![];
    for f in &figs {
        if !f.tr("raster") && gio(f, "n", 0) >= 3 && area(&fbb(f)) < 0.5 * pa {
            if shot.is_none() {
                shot = Some(host.gray((72.0 * 1.5) as i64));
            }
            if let Some(Some(g)) = &shot {
                if phantom_vector(f, segs, g, 1.5) {
                    continue;
                }
            }
        }
        kept.push(f.clone());
    }
    figs = kept;
    for f in &figs {
        if f.tr("raster") || gio(f, "n", 0) < 20 {
            continue;
        }
        let fb = fbb(f);
        let fh = fb[3] - fb[1];
        let mut pr: Vec<V> = segs.iter().filter(|x| nch(x) >= 30 && frac_inside(&sb(x), &expand(&fb, 1.5)) >= 0.7).cloned().collect();
        pr.sort_by(|a, b| sb(a)[1].partial_cmp(&sb(b)[1]).unwrap());
        if pr.len() < 2 {
            continue;
        }
        let mut grp: Vec<V> = vec![pr[pr.len() - 1].clone()];
        for x in pr[..pr.len() - 1].iter().rev() {
            if sb(&grp[0])[1] - sb(x)[3] <= 0.8 * x.f("size") {
                grp.insert(0, x.clone());
            }
        }
        let (gt, gb) = (sb(&grp[0])[1], sb(grp.last().unwrap())[3]);
        if grp.len() >= 2 && sticks_out(&grp, &fb, body_size) && gt >= fb[1] + 0.6 * fh && gb >= fb[3] - 2.0 * body_size && gt - fb[1] >= 4.0 * body_size {
            f.setk("bbox", tuple(vec![fl(fb[0]), fl(fb[1]), fl(fb[2]), fl(gt - 1.0)]));
            continue;
        }
        let mut grp: Vec<V> = vec![pr[0].clone()];
        for x in &pr[1..] {
            if sb(x)[1] - sb(grp.last().unwrap())[3] <= 0.8 * x.f("size") {
                grp.push(x.clone());
            }
        }
        let (gt, gb) = (sb(&grp[0])[1], sb(grp.last().unwrap())[3]);
        if grp.len() >= 2 && sticks_out(&grp, &fb, body_size) && gb <= fb[1] + 0.4 * fh && gt <= fb[1] + 2.0 * body_size && fb[3] - gb >= 4.0 * body_size {
            f.setk("bbox", tuple(vec![fl(fb[0]), fl(gb + 1.0), fl(fb[2]), fl(fb[3])]));
        }
    }
    let mut dummy = vec![];
    absorb_labels(&mut figs, &mut dummy, segs, tables, body_size, pa);
    let mut out: Vec<V> = vec![];
    for f in &figs {
        let fb = expand(&fbb(f), 1.5);
        let mut ins: Vec<V> = segs.iter().filter(|s| frac_inside(&sb(s), &fb) >= 0.7).cloned().collect();
        let mut nchs: i64 = ins.iter().map(nch).sum();
        if !ins.is_empty() && area(&fbb(f)) < 0.03 * pa && !f.tr("spine") {
            let mut inline = false;
            let rows_h: f64 = psum(&seg_rows(&ins).iter().map(|r| r.bbox[3] - r.bbox[1]).collect::<Vec<_>>());
            let chip = rows_h >= 0.3 * (fbb(f)[3] - fbb(f)[1]);
            for s in &ins {
                let (sbx, sz) = (sb(s), s.f("size"));
                for o in segs {
                    if o.ptr_eq(s) || ins.iter().any(|x| veq_seg(x, o)) {
                        continue;
                    }
                    let ob = sb(o);
                    let fbx = if chip { fbb(f) } else { sbx };
                    if v_overlap(&sbx, &ob) > 0.5 * pmin(sbx[3] - sbx[1], ob[3] - ob[1]) && pmax(ob[0] - pmax(sbx[2], fbx[2]), pmin(sbx[0], fbx[0]) - ob[2]) < 1.5 * sz {
                        inline = true;
                        break;
                    }
                }
                if inline {
                    break;
                }
            }
            if inline {
                continue;
            }
        }
        let wide: Vec<&V> = ins.iter().filter(|s| nch(s) < 30 && (sb(s)[2] - sb(s)[0]) >= 20.0 * s.f("size")).collect();
        let aligned: Vec<&&V> = wide.iter().filter(|s| wide.iter().filter(|q| (sb(q)[0] - sb(s)[0]).abs() <= 0.5 * s.f("size") || (sb(q)[2] - sb(s)[2]).abs() <= 0.5 * s.f("size")).count() >= 3).collect();
        let mut longlines = ins.iter().filter(|s| nch(s) >= 30).count() + aligned.len();
        let _ = &mut longlines;
        let mut bodyish = longlines >= 3 && nchs >= 150;
        let fa = area(&fbb(f));
        if !ins.is_empty() && fa > 0.5 * pa {
            bodyish = true;
            nchs = std::cmp::max(nchs, 501);
        }
        let raster = f.tr("raster");
        let parts = parts_of(f);
        if !ins.is_empty() && !(bodyish && (fa > 0.2 * pa || nchs > 500 || !raster)) && !f.tr("spine") {
            let fw0 = pmax(1.0, fbb(f)[2] - fbb(f)[0]);
            let colm0: Vec<&V> = ins.iter().filter(|x| nch(x) >= 12).collect();
            let colm: Vec<&V> = colm0.iter().copied().filter(|x| colm0.iter().filter(|q| (sb(q)[0] - sb(x)[0]).abs() <= 0.5 * x.f("size")).count() >= 4).collect();
            let prose: Vec<&V> = ins.iter().filter(|x| nch(x) >= 20 || colm.iter().any(|c| veq_seg(c, x)) || ((sb(x)[2] - sb(x)[0]) >= 0.45 * fw0 && nch(x) >= 12)).collect();
            let pch: i64 = prose.iter().map(|x| nch(x)).sum();
            let rast_dom = raster && psum(&parts.iter().map(area).collect::<Vec<_>>()) >= 0.4 * fa;
            let pure = pch as f64 >= 0.9 * nchs as f64 && nchs >= (if prose.len() >= 3 { 60 } else { 200 });
            let colchars: i64 = colm.iter().map(|x| nch(x)).sum();
            if prose.len() >= 2 && pch as f64 >= 0.6 * nchs as f64 && (pure || (ins.len() <= 6 && !rast_dom) || (!raster && colm.len() >= 4 && colchars as f64 >= 0.6 * nchs as f64)) {
                if !rast_dom && gio(f, "n", 0) <= 20 * ins.len() as i64 {
                    f.setk("background", V::Bool(true));
                    continue;
                }
                f.setk("alt_segs", lst(vec![]));
                out.push(f.clone());
                continue;
            }
        }
        if bodyish && (fa > 0.2 * pa || nchs > 500 || !raster) {
            f.setk("background", V::Bool(true));
            for pp in &parts {
                if raster && 0.02 * pa <= area(pp) && area(pp) < 0.8 * pa && pmin(pp[2] - pp[0], pp[3] - pp[1]) >= 40.0 && parts.len() <= 12 {
                    out.push(dd(vec![("bbox", bbt(*pp)), ("kind", st("image")), ("n", it(1)), ("raster", V::Bool(true)), ("parts", parts_v(&[*pp])), ("alt_segs", lst(vec![])), ("mark", V::Bool(true))]));
                }
            }
            if raster && fa > 0.5 * pa {
                for mb in background_marks(host, f, segs, w, h, body_size) {
                    out.push(dd(vec![("bbox", bbt(mb)), ("kind", st("image")), ("n", it(1)), ("raster", V::Bool(true)), ("parts", parts_v(&[mb])), ("alt_segs", lst(vec![])), ("mark", V::Bool(true))]));
                }
                continue;
            }
            if !raster {
                continue;
            }
        }
        let lrows = if !ins.is_empty() { seg_rows(&ins) } else { vec![] };
        if raster && lrows.len() == 1 && nchs <= 60 && fa < 0.035 * pa && lrows[0].bbox[3] - lrows[0].bbox[1] >= 0.3 * (fbb(f)[3] - fbb(f)[1]) && lrows[0].bbox[2] - lrows[0].bbox[0] >= 0.15 * (fbb(f)[2] - fbb(f)[0]) {
            continue;
        }
        if raster && ins.len() >= 3 {
            let rows = seg_rows(&ins);
            if rows.len() >= 3 {
                let r0 = &rows[0].segs;
                let rest: Vec<V> = rows[1..].iter().flat_map(|r| r.segs.clone()).collect();
                if r0.iter().map(nch).sum::<i64>() <= 60
                    && r0.iter().map(|x| x.f("size")).fold(f64::INFINITY, pmin) >= 1.5 * rest.iter().map(|x| x.f("size")).fold(f64::NEG_INFINITY, pmax)
                    && r0.iter().map(|x| x.f("size")).fold(f64::INFINITY, pmin) >= 1.3 * body_size
                {
                    ins = rest;
                    nchs = ins.iter().map(nch).sum();
                }
            }
        }
        let rast_area: f64 = psum(&parts.iter().map(area).collect::<Vec<_>>());
        let nrows = if !ins.is_empty() { seg_rows(&ins).len() } else { 0 };
        let fb0 = fbb(f);
        let (fw_, fh_) = (fb0[2] - fb0[0], pmax(1.0, fb0[3] - fb0[1]));
        let vert = ins.iter().any(|s| (sb(s)[3] - sb(s)[1]) > 2.0 * (sb(s)[2] - sb(s)[0]) && nch(s) >= 3);
        let ins_rows = if !ins.is_empty() { seg_rows(&ins) } else { vec![] };
        let mut banner = !ins.is_empty()
            && !vert
            && (rast_area == 0.0 || fw_ / fh_ >= 4.0)
            && nrows <= 2
            && nchs <= 80
            && psum(&ins_rows.iter().map(|r| r.bbox[3] - r.bbox[1]).collect::<Vec<_>>()) >= 0.35 * (fb0[3] - fb0[1])
            && area(&ubb(&ins)) >= (if rast_area == 0.0 { 0.10 } else { 0.15 }) * area(&fb0);
        banner = banner
            || (!ins.is_empty()
                && !vert
                && !f.tr("background")
                && raster
                && gio(f, "nv", 0) < 3
                && 0.0 < rast_area
                && rast_area < 0.25 * area(&fb0)
                && nchs <= 400
                && fw_ >= 3.0 * fh_ / 2.0
                && area(&ubb(&ins)) >= 0.4 * area(&fb0)
                && ins_rows.iter().any(|r| r.bbox[2] - r.bbox[0] >= 0.45 * fw_));
        banner = banner
            || (!ins.is_empty()
                && !vert
                && !f.tr("background")
                && ins.len() <= 2
                && nchs <= 60
                && fh_ <= 8.0 * ins.iter().map(|s| s.f("size")).fold(f64::NEG_INFINITY, pmax)
                && ins.iter().map(|s| s.f("size")).fold(f64::NEG_INFINITY, pmax) >= 1.15 * body_size
                && (rast_area < 0.5 * area(&fb0) || psum(&ins.iter().map(|s| sb(s)[3] - sb(s)[1]).collect::<Vec<_>>()) >= 0.25 * (fb0[3] - fb0[1])));
        let flat = !ins.is_empty() && !banner && !f.tr("background") && gio(f, "n", 0) <= 3 && nrows == 1 && nchs <= 80 && area(&fb0) < 0.03 * pa && fh_ <= 3.5 * (ins_rows[0].bbox[3] - ins_rows[0].bbox[1]);
        if !ins.is_empty() && !banner && !flat && nrows == 1 && nchs <= 80 && fh_ >= 3.0 * (ins_rows[0].bbox[3] - ins_rows[0].bbox[1]) {
            let rb = ins_rows[0].bbox;
            let rh = rb[3] - rb[1];
            if rb[1] - fb0[1] <= 0.6 * rh || fb0[3] - rb[3] <= 0.6 * rh {
                f.setk("alt_segs", lst(vec![]));
                out.push(f.clone());
                continue;
            }
        }
        let banner = banner || flat;
        if banner {
            for p in &parts {
                if !ins.iter().any(|s| frac_inside(&sb(s), p) > 0.5) && area(p) >= 0.0015 * pa {
                    out.push(dd(vec![("bbox", bbt(*p)), ("kind", st("image")), ("n", it(1)), ("raster", V::Bool(true)), ("parts", parts_v(&[*p])), ("alt_segs", lst(vec![]))]));
                }
            }
            f.setk("as_box", V::Bool(true));
            out.push(f.clone());
            continue;
        }
        f.setk("alt_segs", if f.tr("background") { lst(vec![]) } else { lst(ins.clone()) });
        out.push(f.clone());
    }
    out
}
fn veq_seg(a: &V, b: &V) -> bool {
    a.ptr_eq(b) || super::st::veq(a, b)
}
pub fn is_frame_pub(cl: &[&Obj], bb: &Bb) -> bool {
    is_frame_x(cl, bb)
}

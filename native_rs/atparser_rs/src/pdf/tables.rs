// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-FileCopyrightText: Copyright (c) 2004-2016 Yusuke Shinyama
// SPDX-FileCopyrightText: Copyright (c) 2015 Jeremy Singer-Vine
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0 AND MIT
// Contains parts derived from pdfplumber (MIT, (c) Jeremy Singer-Vine) and pdfminer.six (MIT, (c) Yusuke Shinyama). See THIRD_PARTY_NOTICES.
use super::pyutil::*;
use pyo3::prelude::*;
use pyo3::types::{PyDict, PyList, PyString, PyTuple};
use std::collections::{HashMap, HashSet};

#[derive(Clone, Copy)]
pub(crate) struct Ed {
    pub(crate) x0: f64,
    pub(crate) x1: f64,
    pub(crate) top: f64,
    pub(crate) bottom: f64,
    pub(crate) width: f64,
    pub(crate) height: f64,
    pub(crate) h: bool,
}

fn mk(x0: f64, top: f64, x1: f64, bottom: f64, h: bool) -> Ed {
    Ed { x0, x1, top, bottom, width: x1 - x0, height: bottom - top, h }
}

pub(crate) fn obj_edges(kind: &str, b: &[f64; 4], pts: &[(f64, f64)], out: &mut Vec<Ed>) {
    let (x0, t, x1, bt) = (b[0], b[1], b[2], b[3]);
    let (w, h) = (x1 - x0, bt - t);
    if kind == "rect" {
        if h <= 2.5 && w > h {
            let y = (t + bt) / 2.0;
            out.push(mk(x0, y, x1, y, true));
        } else if w <= 2.5 && h > w {
            let x = (x0 + x1) / 2.0;
            out.push(mk(x, t, x, bt, false));
        } else {
            out.push(mk(x0, t, x1, t, true));
            out.push(mk(x0, bt, x1, bt, true));
            out.push(mk(x0, t, x0, bt, false));
            out.push(mk(x1, t, x1, bt, false));
        }
    } else {
        let p2;
        let pts = if pts.len() < 2 {
            p2 = [(x0, t), (x1, bt)];
            &p2[..]
        } else {
            pts
        };
        for k in 0..pts.len() - 1 {
            let (ax, ay) = pts[k];
            let (bx, by) = pts[k + 1];
            if (ay - by).abs() < 1.0 && (ax - bx).abs() >= 2.0 {
                let y = (ay + by) / 2.0;
                out.push(mk(pmin(ax, bx), y, pmax(ax, bx), y, true));
            } else if (ax - bx).abs() < 1.0 && (ay - by).abs() >= 2.0 {
                let x = (ax + bx) / 2.0;
                out.push(mk(x, pmin(ay, by), x, pmax(ay, by), false));
            }
        }
    }
}

pub(crate) fn merge_collinear(edges: &[Ed], horiz: bool) -> Vec<Ed> {
    let (gap, tol) = (3.5f64, 0.8f64);
    let pos = |e: &Ed| if horiz { (e.top + e.bottom) / 2.0 } else { (e.x0 + e.x1) / 2.0 };
    let mut idx: Vec<usize> = (0..edges.len()).collect();
    idx.sort_by(|&a, &b| pos(&edges[a]).partial_cmp(&pos(&edges[b])).unwrap());
    let mut groups: Vec<(f64, Vec<usize>)> = vec![];
    for &i in &idx {
        let p = pos(&edges[i]);
        if let Some(g) = groups.last_mut() {
            if p - g.0 <= tol {
                g.1.push(i);
                continue;
            }
        }
        groups.push((p, vec![i]));
    }
    let lo = |e: &Ed| if horiz { e.x0 } else { e.top };
    let mut out: Vec<Ed> = vec![];
    for (_, mut grp) in groups {
        grp.sort_by(|&a, &b| lo(&edges[a]).partial_cmp(&lo(&edges[b])).unwrap());
        let mut cur: Option<Ed> = None;
        for &i in &grp {
            let e = edges[i];
            if let Some(c) = cur.as_mut() {
                let chi = if horiz { c.x1 } else { c.bottom };
                if lo(&e) <= chi + gap {
                    let ehi = if horiz { e.x1 } else { e.bottom };
                    let m = pmax(chi, ehi);
                    if horiz { c.x1 = m } else { c.bottom = m }
                    continue;
                }
                out.push(*c);
            }
            cur = Some(e);
        }
        out.push(cur.unwrap());
    }
    for e in out.iter_mut() {
        e.width = e.x1 - e.x0;
        e.height = e.bottom - e.top;
    }
    out
}

pub(crate) fn open_side_edges(eh: &[Ed], ev: &[Ed]) -> Vec<Ed> {
    let mut out = vec![];
    let mut hs: Vec<Ed> = eh.iter().cloned().filter(|e| e.x1 - e.x0 >= 20.0).collect();
    hs.sort_by(|a, b| a.top.partial_cmp(&b.top).unwrap());
    for i in 0..hs.len() {
        let a = hs[i];
        for b in &hs[i + 1..] {
            if b.top - a.top < 2.0 {
                continue;
            }
            if (a.x0 - b.x0).abs() > 3.0 || (a.x1 - b.x1).abs() > 3.0 {
                continue;
            }
            let x0 = pmax(a.x0, b.x0);
            let x1 = pmin(a.x1, b.x1);
            let inner = ev.iter().any(|v| x0 + 3.0 < v.x0 && v.x0 < x1 - 3.0 && v.top <= a.top + 2.0 && v.bottom >= b.top - 2.0);
            if inner {
                let has_l = ev.iter().any(|v| (v.x0 - x0).abs() <= 3.0 && v.top <= a.top + 2.0 && v.bottom >= b.top - 2.0);
                let has_r = ev.iter().any(|v| (v.x0 - x1).abs() <= 3.0 && v.top <= a.top + 2.0 && v.bottom >= b.top - 2.0);
                if !has_l {
                    out.push(mk(a.x0, a.top, a.x0, b.top, false));
                }
                if !has_r {
                    out.push(mk(a.x1, a.top, a.x1, b.top, false));
                }
            }
            break;
        }
    }
    out
}

fn cluster_idx(keys: &[f64], tol: f64) -> Vec<Vec<usize>> {
    let mut uniq: Vec<f64> = vec![];
    let mut seen: HashSet<u64> = HashSet::new();
    for &k in keys {
        if seen.insert(nk(k)) {
            uniq.push(k);
        }
    }
    uniq.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let mut groups: Vec<Vec<f64>> = vec![];
    if tol == 0.0 || uniq.len() < 2 {
        for x in &uniq {
            groups.push(vec![*x]);
        }
    } else {
        let mut cur = vec![uniq[0]];
        let mut last = uniq[0];
        for &x in &uniq[1..] {
            if x <= last + tol {
                cur.push(x);
            } else {
                groups.push(cur);
                cur = vec![x];
            }
            last = x;
        }
        groups.push(cur);
    }
    let mut cid: HashMap<u64, usize> = HashMap::new();
    for (i, g) in groups.iter().enumerate() {
        for x in g {
            cid.insert(nk(*x), i);
        }
    }
    let mut out: Vec<Vec<usize>> = vec![vec![]; groups.len()];
    for (i, &k) in keys.iter().enumerate() {
        out[cid[&nk(k)]].push(i);
    }
    out.into_iter().filter(|g| !g.is_empty()).collect()
}

fn snap(edges: &mut Vec<Ed>, horiz_attr_top: bool, tol: f64) {
    let keys: Vec<f64> = edges.iter().map(|e| if horiz_attr_top { e.top } else { e.x0 }).collect();
    let clusters = cluster_idx(&keys, tol);
    let mut out = Vec::with_capacity(edges.len());
    for cl in clusters {
        let vals: Vec<f64> = cl.iter().map(|&i| keys[i]).collect();
        let avg = psum(&vals) / (cl.len() as f64);
        for &i in &cl {
            let mut e = edges[i];
            let v = avg - keys[i];
            if horiz_attr_top {
                e.top += v;
                e.bottom += v;
            } else {
                e.x0 += v;
                e.x1 += v;
            }
            out.push(e);
        }
    }
    *edges = out;
}

pub(crate) fn table_cells(ev: &[Ed], eh: &[Ed]) -> Result<Vec<Vec<[f64; 4]>>, ()> {
    let mut v: Vec<Ed> = vec![];
    for e in ev {
        let mut e = *e;
        e.h = e.top == e.bottom;
        if !e.h {
            v.push(e);
        }
    }
    let mut h: Vec<Ed> = vec![];
    for e in eh {
        let mut e = *e;
        e.h = e.top == e.bottom;
        if e.h {
            h.push(e);
        }
    }
    snap(&mut v, false, 3.0);
    snap(&mut h, true, 3.0);
    let mut edges: Vec<Ed> = v;
    edges.extend(h);
    let key = |e: &Ed| -> (u8, f64) { if e.h { (0, e.top) } else { (1, e.x0) } };
    let mut idx: Vec<usize> = (0..edges.len()).collect();
    idx.sort_by(|&a, &b| {
        let (ka, kb) = (key(&edges[a]), key(&edges[b]));
        ka.0.cmp(&kb.0).then(ka.1.partial_cmp(&kb.1).unwrap())
    });
    let mut merged: Vec<Ed> = vec![];
    let mut i = 0;
    while i < idx.len() {
        let k = key(&edges[idx[i]]);
        let mut j = i;
        while j < idx.len() && { let kj = key(&edges[idx[j]]); kj.0 == k.0 && kj.1 == k.1 } {
            j += 1;
        }
        let mut grp: Vec<Ed> = idx[i..j].iter().map(|&q| edges[q]).collect();
        let horiz = k.0 == 0;
        if horiz {
            grp.sort_by(|a, b| a.x0.partial_cmp(&b.x0).unwrap());
        } else {
            grp.sort_by(|a, b| a.top.partial_cmp(&b.top).unwrap());
        }
        let mut joined: Vec<Ed> = vec![grp[0]];
        for e in &grp[1..] {
            let last = *joined.last().unwrap();
            let (emin, lmax, emax) = if horiz { (e.x0, last.x1, e.x1) } else { (e.top, last.bottom, e.bottom) };
            if emin <= lmax + 3.0 {
                if emax > lmax {
                    let mut n = last;
                    if horiz {
                        if !(emax >= last.x0) { return Err(()); }
                        n.x1 = emax;
                        n.width = emax - last.x0;
                    } else {
                        if !(emax >= last.top) { return Err(()); }
                        let diff = emax - last.bottom;
                        n.bottom = emax;
                        n.height = last.height + diff;
                    }
                    *joined.last_mut().unwrap() = n;
                }
            } else {
                joined.push(*e);
            }
        }
        merged.extend(joined);
        i = j;
    }
    let edges: Vec<Ed> = merged.into_iter().filter(|e| (if e.h { e.width } else { e.height }) >= 3.0).collect();
    let mut vs: Vec<&Ed> = edges.iter().filter(|e| !e.h).collect();
    let mut hs: Vec<&Ed> = edges.iter().filter(|e| e.h).collect();
    vs.sort_by(|a, b| a.x0.partial_cmp(&b.x0).unwrap().then(a.top.partial_cmp(&b.top).unwrap()));
    hs.sort_by(|a, b| a.top.partial_cmp(&b.top).unwrap().then(a.x0.partial_cmp(&b.x0).unwrap()));
    struct Pt {
        x: f64,
        y: f64,
        v: Vec<[f64; 4]>,
        h: Vec<[f64; 4]>,
    }
    let mut pts: Vec<Pt> = vec![];
    let mut pmap: HashMap<(u64, u64), usize> = HashMap::new();
    for ve in &vs {
        for he in &hs {
            if ve.top <= he.top + 3.0 && ve.bottom >= he.top - 3.0 && ve.x0 >= he.x0 - 3.0 && ve.x0 <= he.x1 + 3.0 {
                let k = (nk(ve.x0), nk(he.top));
                let id = *pmap.entry(k).or_insert_with(|| {
                    pts.push(Pt { x: ve.x0, y: he.top, v: vec![], h: vec![] });
                    pts.len() - 1
                });
                pts[id].v.push([ve.x0, ve.top, ve.x1, ve.bottom]);
                pts[id].h.push([he.x0, he.top, he.x1, he.bottom]);
            }
        }
    }
    let mut order: Vec<usize> = (0..pts.len()).collect();
    order.sort_by(|&a, &b| pts[a].x.partial_cmp(&pts[b].x).unwrap().then(pts[a].y.partial_cmp(&pts[b].y).unwrap()));
    let n = order.len();
    let to_set = |l: &Vec<[f64; 4]>| -> HashSet<[u64; 4]> { l.iter().map(|b| [nk(b[0]), nk(b[1]), nk(b[2]), nk(b[3])]).collect() };
    let vset: Vec<HashSet<[u64; 4]>> = pts.iter().map(|p| to_set(&p.v)).collect();
    let hset: Vec<HashSet<[u64; 4]>> = pts.iter().map(|p| to_set(&p.h)).collect();
    let connects = |a: usize, b: usize| -> bool {
        if nk(pts[a].x) == nk(pts[b].x) && vset[a].iter().any(|k| vset[b].contains(k)) {
            return true;
        }
        if nk(pts[a].y) == nk(pts[b].y) && hset[a].iter().any(|k| hset[b].contains(k)) {
            return true;
        }
        false
    };
    let mut by_x: HashMap<u64, Vec<usize>> = HashMap::new();
    let mut by_y: HashMap<u64, Vec<usize>> = HashMap::new();
    for (pos, &pi) in order.iter().enumerate() {
        by_x.entry(nk(pts[pi].x)).or_default().push(pos);
        by_y.entry(nk(pts[pi].y)).or_default().push(pos);
    }
    let mut cells: Vec<[f64; 4]> = vec![];
    for i in 0..n {
        if i == n - 1 {
            continue;
        }
        let pt = order[i];
        let below: Vec<usize> = by_x[&nk(pts[pt].x)].iter().cloned().filter(|&q| q > i).map(|q| order[q]).collect();
        let right: Vec<usize> = by_y[&nk(pts[pt].y)].iter().cloned().filter(|&q| q > i).map(|q| order[q]).collect();
        'outer: for &bp in &below {
            if !connects(pt, bp) {
                continue;
            }
            for &rp in &right {
                if !connects(pt, rp) {
                    continue;
                }
                let brk = (nk(pts[rp].x), nk(pts[bp].y));
                if let Some(&br) = pmap.get(&brk) {
                    if connects(br, rp) && connects(br, bp) {
                        cells.push([pts[pt].x, pts[pt].y, pts[rp].x, pts[bp].y]);
                        break 'outer;
                    }
                }
            }
        }
    }
    let eq = |a: &[f64; 4], b: &[f64; 4]| a[0] == b[0] && a[1] == b[1] && a[2] == b[2] && a[3] == b[3];
    let mut remaining: Vec<[f64; 4]> = cells;
    let mut cur_corners: HashSet<(u64, u64)> = HashSet::new();
    let mut cur_cells: Vec<[f64; 4]> = vec![];
    let mut tables: Vec<Vec<[f64; 4]>> = vec![];
    while !remaining.is_empty() {
        let initial = cur_cells.len();
        let snapshot = remaining.clone();
        for cell in snapshot {
            let corners = [(nk(cell[0]), nk(cell[1])), (nk(cell[0]), nk(cell[3])), (nk(cell[2]), nk(cell[1])), (nk(cell[2]), nk(cell[3]))];
            let take = if cur_cells.is_empty() {
                true
            } else {
                corners.iter().filter(|c| cur_corners.contains(c)).count() > 0
            };
            if take {
                for c in corners {
                    cur_corners.insert(c);
                }
                cur_cells.push(cell);
                let p = remaining.iter().position(|r| eq(r, &cell)).ok_or(())?;
                remaining.remove(p);
            }
        }
        if cur_cells.len() == initial {
            tables.push(cur_cells.clone());
            cur_corners.clear();
            cur_cells.clear();
        }
    }
    if !cur_cells.is_empty() {
        tables.push(cur_cells.clone());
    }
    let tkey = |t: &Vec<[f64; 4]>| -> (f64, f64) {
        let mut best = (t[0][1], t[0][0]);
        for c in &t[1..] {
            let k = (c[1], c[0]);
            if k.0 < best.0 || (k.0 == best.0 && k.1 < best.1) {
                best = k;
            }
        }
        best
    };
    let mut keyed: Vec<((f64, f64), Vec<[f64; 4]>)> = tables.into_iter().map(|t| (tkey(&t), t)).collect();
    keyed.sort_by(|a, b| a.0 .0.partial_cmp(&b.0 .0).unwrap().then(a.0 .1.partial_cmp(&b.0 .1).unwrap()));
    Ok(keyed.into_iter().map(|k| k.1).filter(|t| t.len() > 1).collect())
}

fn edge_dict<'py>(py: Python<'py>, e: &Ed) -> Option<Bound<'py, PyDict>> {
    let d = PyDict::new(py);
    d.set_item("object_type", "line").ok()?;
    d.set_item("x0", e.x0).ok()?;
    d.set_item("x1", e.x1).ok()?;
    d.set_item("top", e.top).ok()?;
    d.set_item("bottom", e.bottom).ok()?;
    d.set_item("doctop", e.top).ok()?;
    d.set_item("width", e.width).ok()?;
    d.set_item("height", e.height).ok()?;
    d.set_item("orientation", if e.h { "h" } else { "v" }).ok()?;
    Some(d)
}

#[pyfunction]
pub fn pdf_ruled_edges<'py>(py: Python<'py>, objs: &Bound<'py, PyAny>) -> Option<Bound<'py, PyTuple>> {
    let objs = objs.cast::<PyList>().ok()?;
    let mut eh: Vec<Ed> = vec![];
    let mut ev: Vec<Ed> = vec![];
    let mut tmp: Vec<Ed> = vec![];
    for o in objs.iter() {
        let o = o.cast::<PyDict>().ok()?;
        let kind = dget(o, "kind")?.cast::<PyString>().ok()?.to_cow().ok()?.into_owned();
        let b = box4(&dget(o, "bbox")?)?;
        let mut pts: Vec<(f64, f64)> = vec![];
        if kind != "rect" {
            let p = dget(o, "pts")?;
            let l = p.cast::<PyList>().ok()?;
            for q in l.iter() {
                let t = q.cast::<PyTuple>().ok()?;
                if t.len() != 2 {
                    return None;
                }
                pts.push((num(&t.get_item(0).ok()?)?, num(&t.get_item(1).ok()?)?));
            }
        }
        tmp.clear();
        obj_edges(&kind, &b, &pts, &mut tmp);
        for e in &tmp {
            if e.h { eh.push(*e) } else { ev.push(*e) }
        }
    }
    let eh = merge_collinear(&eh, true);
    let mut ev = merge_collinear(&ev, false);
    let extra = open_side_edges(&eh, &ev);
    ev.extend(extra);
    let lh = PyList::empty(py);
    for e in &eh {
        lh.append(edge_dict(py, e)?).ok()?;
    }
    let lv = PyList::empty(py);
    for e in &ev {
        lv.append(edge_dict(py, e)?).ok()?;
    }
    let tabs: Option<Bound<'py, PyList>> = if eh.is_empty() || ev.is_empty() || ev.len() < 2 || eh.len() < 2 {
        None
    } else {
        match table_cells(&ev, &eh) {
            Err(()) => None,
            Ok(ts) => {
                let l = PyList::empty(py);
                for t in ts {
                    let c = PyList::empty(py);
                    for b in t {
                        c.append(PyTuple::new(py, b).ok()?).ok()?;
                    }
                    l.append(c).ok()?;
                }
                Some(l)
            }
        }
    };
    let t: Bound<'py, PyAny> = match tabs {
        Some(l) => l.into_any(),
        None => py.None().into_bound(py),
    };
    PyTuple::new(py, [lh.into_any(), lv.into_any(), t]).ok()
}

// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-FileCopyrightText: Copyright (c) 2004-2016 Yusuke Shinyama
// SPDX-FileCopyrightText: Copyright (c) 2015 Jeremy Singer-Vine
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0 AND MIT
// Contains parts derived from pdfplumber (MIT, (c) Jeremy Singer-Vine) and pdfminer.six (MIT, (c) Yusuke Shinyama). See THIRD_PARTY_NOTICES.
use super::pyutil::*;
use pyo3::prelude::*;
use pyo3::types::{PyBool, PyDict, PyList, PyString, PyTuple};
use std::collections::HashSet;

fn is_white(c: &Bound<'_, PyAny>) -> Option<bool> {
    if c.is_none() {
        return Some(false);
    }
    if is_bool(c) {
        return None;
    }
    if let Some(v) = num(c) {
        return Some(v >= 0.97);
    }
    if let Ok(st) = c.cast::<PyString>() {
        let t = st.to_cow().ok()?;
        if t.chars().any(|ch| ch.is_ascii() && !ch.is_ascii_digit()) {
            return Some(false);
        }
        if !t.chars().all(|ch| ch.is_ascii_digit()) {
            return None;
        }
        let vals: Vec<f64> = t.chars().map(|ch| ch.to_digit(10).unwrap() as f64).collect();
        return Some(white_vals(&vals));
    }
    let items: Vec<Bound<'_, PyAny>> = if let Ok(t) = c.cast::<PyTuple>() {
        t.iter().collect()
    } else if let Ok(l) = c.cast::<PyList>() {
        l.iter().collect()
    } else {
        return None;
    };
    let mut vals = Vec::with_capacity(items.len());
    for x in &items {
        vals.push(num(x)?);
    }
    Some(white_vals(&vals))
}

fn white_vals(vals: &[f64]) -> bool {
    match vals.len() {
        1 => vals[0] >= 0.97,
        3 => {
            let mut m = vals[0];
            for &v in &vals[1..] {
                if v < m { m = v }
            }
            m >= 0.97
        }
        4 => {
            let mut m = vals[0];
            for &v in &vals[1..] {
                if v > m { m = v }
            }
            m <= 0.03
        }
        _ => false,
    }
}

fn truthy(o: Option<Bound<'_, PyAny>>) -> Option<bool> {
    match o {
        None => Some(false),
        Some(x) => x.is_truthy().ok(),
    }
}

fn collect_inner<'py>(py: Python<'py>, lists: [&Bound<'py, PyAny>; 3], w: f64, h: f64) -> Option<Bound<'py, PyList>> {
    let pa = w * h;
    let out = PyList::empty(py);
    let kinds = ["rect", "line", "curve"];
    for (ki, lst) in lists.iter().enumerate() {
        let kind = kinds[ki];
        let lst = lst.cast::<PyList>().ok()?;
        for o in lst.iter() {
            let o = o.cast::<PyDict>().ok()?;
            let x0 = dnum(o, "x0")?;
            let top = dnum(o, "top")?;
            let x1 = dnum(o, "x1")?;
            let bottom = dnum(o, "bottom")?;
            let b = [pmax(0.0, x0), pmax(0.0, top), pmin(w, x1), pmin(h, bottom)];
            if b[2] < b[0] || b[3] < b[1] {
                continue;
            }
            let ot = dget(o, "object_type")?;
            let ots = ot.cast::<PyString>().ok()?.to_cow().ok()?.into_owned();
            let nsc = dget(o, "non_stroking_color");
            let white = match &nsc {
                None => false,
                Some(c) => is_white(c)?,
            };
            let stroke_t = truthy(dget(o, "stroke"))?;
            let fill_t = truthy(dget(o, "fill"))?;
            if ots == "line" {
            } else {
                if !stroke_t && !fill_t {
                    continue;
                }
                if fill_t && !stroke_t && white {
                    continue;
                }
            }
            if kind != "line" && area(&b) > 0.6 * pa {
                continue;
            }
            let d = PyDict::new(py);
            d.set_item("kind", kind).ok()?;
            d.set_item("bbox", PyTuple::new(py, b).ok()?).ok()?;
            let pts_o = dget(o, "pts");
            let pts_list = PyList::empty(py);
            if let Some(p) = pts_o {
                if p.is_truthy().ok()? {
                    let seq: Vec<Bound<'_, PyAny>> = if let Ok(l) = p.cast::<PyList>() {
                        l.iter().collect()
                    } else if let Ok(t) = p.cast::<PyTuple>() {
                        t.iter().collect()
                    } else {
                        return None;
                    };
                    for pt in seq {
                        let (xa, ya) = if let Ok(t) = pt.cast::<PyTuple>() {
                            if t.len() != 2 { return None; }
                            (t.get_item(0).ok()?, t.get_item(1).ok()?)
                        } else if let Ok(l) = pt.cast::<PyList>() {
                            if l.len() != 2 { return None; }
                            (l.get_item(0).ok()?, l.get_item(1).ok()?)
                        } else {
                            return None;
                        };
                        pts_list.append(PyTuple::new(py, [num(&xa)?, num(&ya)?]).ok()?).ok()?;
                    }
                }
            }
            d.set_item("pts", pts_list).ok()?;
            d.set_item("stroke", stroke_t || kind == "line").ok()?;
            d.set_item("fill", fill_t && kind != "line").ok()?;
            d.set_item("white_fill", white).ok()?;
            let col = match &nsc {
                None => "None".into_pyobject(py).ok()?.into_any(),
                Some(c) => c.repr().ok()?.into_any(),
            };
            d.set_item("col", col).ok()?;
            let lw = match dget(o, "linewidth") {
                None => 0.0,
                Some(v) => {
                    if v.is_none() { 0.0 }
                    else if v.is_truthy().ok()? { num(&v)? } else { 0.0 }
                }
            };
            d.set_item("lw", lw).ok()?;
            out.append(d).ok()?;
        }
    }
    Some(out)
}

#[pyfunction]
pub fn pdf_collect_graphics<'py>(py: Python<'py>, rects: &Bound<'py, PyAny>, lines: &Bound<'py, PyAny>, curves: &Bound<'py, PyAny>, w: f64, h: f64) -> Option<Bound<'py, PyList>> {
    if !(w.is_finite() && h.is_finite()) {
        return None;
    }
    collect_inner(py, [rects, lines, curves], w, h)
}

struct Obj {
    b: [f64; 4],
    stroke: bool,
    fill: bool,
    white: bool,
    kind: u8,
}

fn flag(d: &Bound<'_, PyDict>, k: &str) -> Option<bool> {
    let v = dget(d, k)?;
    v.is_truthy().ok()
}

#[pyfunction]
pub fn pdf_line_frames<'py>(py: Python<'py>, objs: &Bound<'py, PyAny>, segs: &Bound<'py, PyAny>, tables: &Bound<'py, PyAny>, w: f64, h: f64) -> Option<Bound<'py, PyList>> {
    if !(w.is_finite() && h.is_finite()) {
        return None;
    }
    let segs = segs.cast::<PyList>().ok()?;
    if segs.len() == 0 {
        return Some(PyList::empty(py));
    }
    let mut sb: Vec<[f64; 4]> = Vec::with_capacity(segs.len());
    let mut sizes = Vec::with_capacity(segs.len());
    for s in segs.iter() {
        let s = s.cast::<PyDict>().ok()?;
        sb.push(box4(&dget(s, "bbox")?)?);
        sizes.push(dnum(s, "size")?);
    }
    let em = median(&sizes);
    let tol = pmax(1.5, 0.3 * em);
    let objs = objs.cast::<PyList>().ok()?;
    let mut ov: Vec<Obj> = Vec::with_capacity(objs.len());
    for o in objs.iter() {
        let o = o.cast::<PyDict>().ok()?;
        let b = box4(&dget(o, "bbox")?)?;
        let kind = dget(o, "kind")?;
        let k = kind.cast::<PyString>().ok()?.to_cow().ok()?.into_owned();
        ov.push(Obj { b, stroke: flag(o, "stroke")?, fill: flag(o, "fill")?, white: flag(o, "white_fill")?, kind: match k.as_str() { "rect" => 0, "line" => 1, _ => 2 } });
    }
    let tables = tables.cast::<PyList>().ok()?;
    let mut tb: Vec<[f64; 4]> = Vec::with_capacity(tables.len());
    for t in tables.iter() {
        let t = t.cast::<PyDict>().ok()?;
        tb.push(box4(&dget(t, "bbox")?)?);
    }
    let mut v_raw: Vec<(f64, f64, f64)> = vec![];
    let mut h_raw: Vec<(f64, f64, f64)> = vec![];
    for o in &ov {
        let b = o.b;
        let (ww, hh) = (b[2] - b[0], b[3] - b[1]);
        if !o.stroke && !(o.kind == 0 && o.fill && !o.white) {
            continue;
        }
        if o.kind > 1 {
            continue;
        }
        if ww <= 2.0 && hh >= 1.0 * em {
            v_raw.push(((b[0] + b[2]) / 2.0, b[1], b[3]));
        } else if hh <= 2.0 && ww >= 1.5 * em {
            h_raw.push(((b[1] + b[3]) / 2.0, b[0], b[2]));
        }
    }
    let ret_empty = || Some(PyList::empty(py));
    if v_raw.len() < 2 || h_raw.is_empty() {
        return ret_empty();
    }
    fn dedupe_sorted(raw: &[(f64, f64, f64)]) -> Option<Vec<(f64, f64, f64)>> {
        let mut seen: HashSet<(u64, u64, u64)> = HashSet::new();
        let mut out = vec![];
        let nz = |x: f64| if x == 0.0 { 0.0f64 } else { x };
        for &(a, b, c) in raw {
            let r = (pround(a, 1)?, pround(b, 1)?, pround(c, 1)?);
            if seen.insert((nz(r.0).to_bits(), nz(r.1).to_bits(), nz(r.2).to_bits())) {
                out.push(r);
            }
        }
        out.sort_by(|x, y| x.partial_cmp(y).unwrap());
        Some(out)
    }
    let vv = dedupe_sorted(&v_raw)?;
    let hh_ = dedupe_sorted(&h_raw)?;
    let pa = w * h;
    let vx: Vec<f64> = vv.iter().map(|v| v.0).collect();
    let hy: Vec<f64> = hh_.iter().map(|v| v.0).collect();
    let hl: Vec<(f64, f64, f64)> = hh_.iter().cloned().filter(|h| h.2 - h.1 >= 3.0 * em).collect();
    let hyl: Vec<f64> = hl.iter().map(|v| v.0).collect();
    let li: Vec<usize> = vv.iter().enumerate().filter(|(_, v)| v.2 - v.1 >= 1.5 * em).map(|(k, _)| k).collect();
    let lif: Vec<f64> = li.iter().map(|&k| k as f64).collect();
    let vl: Vec<(f64, f64, f64)> = li.iter().map(|&k| vv[k]).collect();
    let mut out: Vec<([f64; 4])> = vec![];
    for i in 0..vv.len() {
        let (xl, tl, bl) = vv[i];
        let mut j0 = bisect_left(&vx, xl + 12.0 - 1e-6, i + 1);
        while j0 < vv.len() && vx[j0] - xl < 12.0 {
            j0 += 1;
        }
        let cand: &[(f64, f64, f64)] = if bl - tl >= 1.5 * em {
            &vv[j0.min(vv.len())..]
        } else {
            let s = bisect_left(&lif, j0 as f64, 0);
            &vl[s..]
        };
        for &(xr, tr, br) in cand {
            if xr - xl < 12.0 {
                continue;
            }
            if pmax(bl - tl, br - tr) < 1.5 * em {
                continue;
            }
            let mut top = pmin(tl, tr);
            let mut bot = pmax(bl, br);
            let lo = pmax(tl, tr);
            let hi = pmin(bl, br);
            let mut tabbed = false;
            let mut tha = 0.0f64;
            let mut ty: Option<f64> = None;
            let short = hi - lo < 0.6 * (bot - top) || bot - top < 8.0;
            if short || (tl - tr).abs() > tol {
                let s = bisect_left(&hyl, lo - 3.0 * em - 1e-6, 0);
                let e = bisect_right(&hyl, lo - tol + 1e-6);
                if s < e {
                    for &(hyv, ha, hc) in &hl[s..e] {
                        if lo - 3.0 * em <= hyv && hyv <= lo - tol && hc - ha >= 3.0 * em && ha > xl - tol && hc < xr + tol
                            && ((hc - xr).abs() <= tol || (ha - xl).abs() <= tol)
                        {
                            if ty.is_none() || hyv < ty.unwrap() {
                                ty = Some(hyv);
                                tha = ha;
                            }
                        }
                    }
                }
                if let Some(t) = ty {
                    if hi - t < 2.0 * em || pmin(tl, tr) > t + tol {
                        ty = None;
                    }
                }
                if let Some(t) = ty {
                    let c1 = vv.iter().any(|&(vxx, vt, vb)| xl + tol < vxx && vxx < xr - tol && vt <= t + 2.0 * em && vb >= hi - 2.0 * em);
                    let c2 = c1 || vv.iter().any(|&(vxx, vt, vb)| vxx < pmin(xl, xr) - tol && pmin(vb, hi) - pmax(vt, t) >= 0.5 * (hi - t));
                    if c2 {
                        ty = None;
                    }
                }
                if ty.is_none() && short {
                    continue;
                }
                if let Some(t) = ty {
                    top = t;
                    bot = hi;
                    tabbed = true;
                }
            }
            if pmin(bl - tl, br - tr) < 1.5 * em && !tabbed {
                continue;
            }
            let closes = |y: f64| -> bool {
                let s = bisect_left(&hy, y - tol - 1e-6, 0);
                let e = bisect_right(&hy, y + tol + 1e-6);
                if s >= e {
                    return false;
                }
                hh_[s..e].iter().any(|&(hyv, ha, hc)| (hyv - y).abs() <= tol && ha <= xl + tol && hc >= xr - tol)
            };
            if !tabbed && !(((bl - br).abs() <= tol) && closes(bot)) && !(((tl - tr).abs() <= tol) && closes(top)) {
                continue;
            }
            let b = [xl, top, xr, bot];
            if area(&b) > 0.6 * pa || tb.iter().any(|t| frac_inside(&b, t) > 0.8) {
                continue;
            }
            let mut inside = 0i64;
            let mut cut = false;
            for s in &sb {
                let f = frac_inside(s, &b);
                if tabbed && s[2] <= tha + tol && s[1] < ty.unwrap() + tol && f > 0.15 {
                    if f >= 0.85 { inside += 1; }
                    continue;
                }
                if f >= 0.85 {
                    inside += 1;
                } else if f > 0.15 {
                    cut = true;
                    break;
                }
            }
            if inside != 0 && !cut {
                out.push(b);
            }
        }
    }
    let res = PyList::empty(py);
    for b in out {
        let d = PyDict::new(py);
        d.set_item("bbox", PyTuple::new(py, b).ok()?).ok()?;
        d.set_item("src", "frame").ok()?;
        res.append(d).ok()?;
    }
    Some(res)
}
#[allow(dead_code)]
fn _unused(_: &PyBool) {}

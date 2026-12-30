// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
// “본 제품은 한글과컴퓨터의 ᄒᆞᆫ글 문서 파일(.hwp) 공개 문서를 참고하여 개발하였습니다.”
use super::blocks::*;
use super::common::*;
use crate::bail;
use crate::tir::ir::*;
use crate::tir::sym::sym;
use crate::util::R;
use std::rc::Rc;

const FULL: f64 = -1.0;

fn int_of(ir: &Ir, n: NId, key: crate::tir::sym::Sym) -> R<i64> {
    ir.req_int(n, key)
}
fn bv_of(ir: &Ir, n: NId) -> R<Option<[bool; 4]>> {
    match ir.get(n, k().bv) {
        Some(Val::Tuple(t)) if t.len() == 4 => {
            let mut a = [false; 4];
            for i in 0..4 {
                a[i] = matches!(t[i], Val::Bool(true));
            }
            Ok(Some(a))
        }
        Some(Val::None) | None => Ok(None),
        _ => bail!("cellgap bv"),
    }
}

pub fn share_edges(ir: &mut Ir, grid: &[Vec<NId>]) -> R<()> {
    let kk = k();
    let mut occ: std::collections::HashMap<(i64, i64), NId> = std::collections::HashMap::new();
    let mut order: Vec<(i64, i64)> = vec![];
    let mut budget = 200_000i64;
    for row in grid {
        for &c in row {
            let (r0, c0, rs, cs) = (int_of(ir, c, kk.r)?, int_of(ir, c, kk.c)?, int_of(ir, c, kk.rs)?, int_of(ir, c, kk.cs)?);
            budget -= rs.saturating_mul(cs).max(1);
            if budget < 0 {
                bail!("cellgap: huge spans");
            }
            for a in 0..rs {
                for b in 0..cs {
                    if occ.insert((r0 + a, c0 + b), c).is_none() {
                        order.push((r0 + a, c0 + b));
                    }
                }
            }
        }
    }
    let mut new: Vec<(NId, [bool; 4])> = vec![];
    for &(r, c) in &order {
        let x = occ[&(r, c)];
        for (y, i, kx) in [(occ.get(&(r, c + 1)), 1usize, 0usize), (occ.get(&(r + 1, c)), 3, 2)] {
            let y = match y {
                Some(&y) if y != x => y,
                _ => continue,
            };
            let (xb, yb) = match (bv_of(ir, x)?, bv_of(ir, y)?) {
                (Some(a), Some(b)) if a[i] != b[kx] => (a, b),
                _ => continue,
            };
            for (z, e, zb) in [(x, i, xb), (y, kx, yb)] {
                match new.iter_mut().find(|n| n.0 == z) {
                    Some(n) => n.1[e] = true,
                    None => {
                        let mut v = zb;
                        v[e] = true;
                        new.push((z, v));
                    }
                }
            }
        }
    }
    for (z, v) in new {
        ir.set(z, kk.bv, Val::Tuple(Rc::new(v.iter().map(|x| Val::Bool(*x)).collect())));
    }
    Ok(())
}

struct Ink {
    lines: Vec<[f64; 3]>,
    cur: [f64; 3],
    size: f64,
}

pub type ShapeOf<'a> = dyn Fn(&Val) -> (Option<i64>, Option<i64>) + 'a;

fn ink(ir: &Ir, pinfo: NId, shape: &ShapeOf) -> R<Option<(f64, f64, f64, f64)>> {
    let segs = match ir.get(pinfo, k().rsegs) {
        Some(Val::List(l)) => ir.list(*l),
        _ => return Ok(None),
    };
    let ids = match ir.get(pinfo, sym("rcid")) {
        Some(Val::List(l)) => ir.list(*l),
        _ => return Ok(None),
    };
    let mut st = Ink { lines: vec![], cur: [0.0; 3], size: 0.0 };
    for (seg, id) in segs.iter().zip(ids.iter()) {
        let t = match seg {
            Val::Tuple(t) if t.len() == 3 => t,
            _ => bail!("rseg"),
        };
        let text = match &t[0] {
            Val::Str(x) => x.clone(),
            _ => bail!("rseg text"),
        };
        let pt = match t[1] {
            Val::Float(f) => Some(f),
            _ => None,
        };
        let (ratio, spc) = shape(id);
        let em = match pt {
            Some(p) if p != 0.0 => p,
            _ => 10.0,
        } * 100.0;
        for ch in text.chars() {
            if ch == '\t' {
                return Ok(None);
            }
            if ch == '\n' {
                st.lines.push(st.cur);
                st.cur = [0.0; 3];
                continue;
            }
            let r = match ratio {
                Some(r) if r != 0 => r,
                _ => 100,
            };
            let w = em * r as f64 / 100.0 * ((if crate::unitab2::eaw_wfa(ch) { 1.0 } else { 0.5 }) + spc.unwrap_or(0) as f64 / 100.0);
            if crate::util::is_space(ch) {
                let i = if st.cur[1] != 0.0 { 2 } else { 0 };
                st.cur[i] += w;
            } else {
                st.cur[1] += st.cur[2] + w;
                st.cur[2] = 0.0;
                if em > st.size {
                    st.size = em;
                }
            }
        }
    }
    st.lines.push(st.cur);
    let mut best: Option<[f64; 3]> = None;
    for x in st.lines.iter().filter(|x| x[1] > 0.0) {
        if best.map_or(true, |b| x[1] > b[1]) {
            best = Some(*x);
        }
    }
    Ok(best.map(|b| (b[0], b[1], b[2], st.size)))
}

struct Sides {
    l: f64,
    r: f64,
    size: f64,
    full: bool,
}

fn sides(ir: &Ir, cell: NId, shape: &ShapeOf, unit: f64) -> R<Option<Sides>> {
    let kk = k();
    let mut res: Option<Sides> = None;
    let pad = match ir.get(cell, sym("pad")) {
        Some(Val::Tuple(t)) if t.len() == 2 => match (&t[0], &t[1]) {
            (Val::Int(a), Val::Int(b)) => (*a, *b),
            _ => bail!("pad"),
        },
        _ => (0, 0),
    };
    let kids = match ir.get(cell, kk.kids) {
        Some(Val::List(l)) => ir.list(*l),
        _ => bail!("cell kids"),
    };
    let int = |v: Option<&Val>| -> R<i64> {
        match v {
            None => Ok(0),
            Some(Val::Int(i)) => Ok(*i),
            _ => bail!("cellgap int"),
        }
    };
    for x in kids {
        let n = match x {
            Val::Node(n) => *n,
            _ => bail!("kid"),
        };
        let pi = match ir.get(n, kk.pinfo) {
            Some(Val::Node(p)) if ir.len(*p) > 0 => *p,
            _ => return Ok(None),
        };
        if !matches!(ir.get(n, kk.t), Some(Val::Str(t)) if &**t == "p") {
            return Ok(None);
        }
        let (before, w, after, size) = match ink(ir, pi, shape)? {
            Some(m) => m,
            None => {
                if matches!(ir.get(n, kk.text), Some(Val::Str(t)) if !pystrip(t).is_empty()) {
                    return Ok(None);
                }
                continue;
            }
        };
        let left = pad.0 as f64 + int(ir.get(pi, kk.left))? as f64 * unit;
        let right = pad.1 as f64 + int(ir.get(pi, sym("right")))? as f64 * unit;
        let cw = int(ir.get(cell, kk.w))?;
        let free = cw as f64 - left - right - before - w - after;
        let al = get_str(ir, pi, kk.align).map(|x| x.to_string()).unwrap_or_default();
        let full = free < 0.0 || al == "DISTRIBUTE" || al == "DISTRIBUTE_SPACE" || al == "DIVIDE";
        let f = if al == "RIGHT" { 1.0 } else if al == "CENTER" { 0.5 } else { 0.0 };
        let (lb, rb) = if full { (left, right) } else { (left + before + free * f, right + after + free * (1.0 - f)) };
        res = Some(match res {
            None => Sides { l: lb, r: rb, size, full },
            Some(o) => Sides { l: o.l.min(lb), r: o.r.min(rb), size: o.size.max(size), full: o.full || full },
        });
    }
    Ok(res)
}

pub fn mark(ir: &mut Ir, grid: &[Vec<NId>], shape: &ShapeOf, unit: f64) -> R<()> {
    let kk = k();
    let gapr = sym("gapr");
    for row in grid {
        for i in 1..row.len() {
            let (l, r) = (row[i - 1], row[i]);
            let (a, b) = match (bv_of(ir, l)?, bv_of(ir, r)?) {
                (Some(a), Some(b)) => (a, b),
                _ => continue,
            };
            if a[1] || b[0] || int_of(ir, l, kk.c)? + int_of(ir, l, kk.cs)? != int_of(ir, r, kk.c)? || !ir.gtruthy(l, kk.w) || !ir.gtruthy(r, kk.w) {
                continue;
            }
            let x = sides(ir, l, shape, unit)?;
            let y = sides(ir, r, shape, unit)?;
            if let (Some(x), Some(y)) = (x, y) {
                let v = if x.full || y.full { FULL } else { (x.r + y.l).max(0.0) / x.size.max(y.size) };
                ir.set(l, gapr, Val::Float(v));
            }
        }
    }
    Ok(())
}

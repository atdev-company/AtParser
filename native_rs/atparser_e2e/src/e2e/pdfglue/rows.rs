// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use crate::pdf2::h::*;
use crate::val::V;
use std::collections::HashSet;

fn short(s: &V, width: f64, share: f64, chars: usize) -> bool {
    let b = s.bx("bbox");
    b[2] - b[0] <= share * width && clen(&s.st("text")) <= chars
}

fn id(v: &V) -> usize {
    match v {
        V::Dict(d) => std::rc::Rc::as_ptr(d) as *const u8 as usize,
        _ => panic!("segment is no dict"),
    }
}

fn outside(d: &V) -> Vec<V> {
    let mut zones: Vec<[f64; 4]> = d.gl("tables").iter().map(|t| t.bx("bbox")).collect();
    zones.extend(d.gl("figures").iter().map(|f| f.bx("bbox")));
    let inside = |b: [f64; 4]| {
        let (x, y) = ((b[0] + b[2]) / 2.0, (b[1] + b[3]) / 2.0);
        zones.iter().any(|z| z[0] <= x && x <= z[2] && z[1] <= y && y <= z[3])
    };
    d.gl("segs").into_iter().filter(|s| !s.tr("rotated") && !strip(&s.st("text")).is_empty() && !inside(s.bx("bbox"))).collect()
}

fn next_row(a: &V, b: &V) -> bool {
    let step = b.bx("bbox")[1] - a.bx("bbox")[1];
    (a.f("size") - b.f("size")).abs() <= 0.6 && 0.9 * a.f("size") <= step && step <= 2.5 * a.f("size")
}

fn pairs(segs: &[V], width: f64) -> Vec<(V, V)> {
    let mut out: Vec<(V, V)> = vec![];
    for a in segs {
        if !short(a, width, 0.3, 24) {
            continue;
        }
        let (ab, asz) = (a.bx("bbox"), a.f("size"));
        let mut best: Option<(&V, f64)> = None;
        for b in segs {
            if id(b) == id(a) {
                continue;
            }
            let bb = b.bx("bbox");
            if (bb[1] - ab[1]).abs() <= 0.3 * asz && bb[0] >= ab[2] && best.map_or(true, |(_, x)| bb[0] < x) {
                best = Some((b, bb[0]));
            }
        }
        if let Some((b, _)) = best {
            let bb = b.bx("bbox");
            if (asz - b.f("size")).abs() <= 1.0 && short(b, width, 0.35, 40) && 0.5 * asz <= bb[0] - ab[2] && bb[0] - ab[2] <= 0.4 * width {
                out.push((a.clone(), b.clone()));
            }
        }
    }
    let keys: Vec<f64> = out.iter().map(|p| p.0.bx("bbox")[1]).collect();
    argsort_f(out.len(), |i| keys[i]).into_iter().map(|i| out[i].clone()).collect()
}

fn ragged(c: &[(V, V)]) -> bool {
    let size = c[0].1.f("size");
    let span = |v: Vec<f64>| v.iter().cloned().fold(v[0], pmax) - v.iter().cloned().fold(v[0], pmin);
    span(c.iter().map(|p| p.0.bx("bbox")[2]).collect()) >= size
        && span(c.iter().map(|p| p.1.bx("bbox")[0]).collect()) >= size
        && !c.iter().any(|p| [&p.0, &p.1].iter().any(|s| s.st("text").contains(['。', '、', '，'])))
}

fn chains(pairs: Vec<(V, V)>) -> Vec<Vec<(V, V)>> {
    let mut chains: Vec<Vec<(V, V)>> = vec![];
    for (a, b) in pairs {
        let at = chains.iter().position(|c| {
            let (x, y) = &c[c.len() - 1];
            next_row(x, &a) && (x.bx("bbox")[0] - a.bx("bbox")[0]).abs() <= 3.0 && (y.bx("bbox")[2] - b.bx("bbox")[2]).abs() <= 2.0
        });
        match at {
            Some(i) => chains[i].push((a, b)),
            None => chains.push(vec![(a, b)]),
        }
    }
    chains.into_iter().filter(|c| c.len() >= 3 && ragged(c)).collect()
}

fn min_v(a: V, b: V) -> V {
    if num(&b) < num(&a) {
        b
    } else {
        a
    }
}

fn add_v(a: V, b: V) -> V {
    match (a, b) {
        (V::Int(x), V::Int(y)) => V::Int(x + y),
        (x, y) => V::Float(num(&x) + num(&y)),
    }
}

fn merge(a: &V, b: &V) {
    let text = format!("{} {}", rstrip(&a.st("text")), lstrip(&b.st("text")));
    a.setk("text", st(&text));
    let (u, v) = (a.bx("bbox"), b.bx("bbox"));
    a.setk("bbox", bbt([pmin(u[0], v[0]), pmin(u[1], v[1]), pmax(u[2], v[2]), pmax(u[3], v[3])]));
    let n = add_v(a.get("nchar").unwrap_or(V::Int(0)), b.get("nchar").unwrap_or(V::Int(0)));
    a.setk("nchar", n);
    let bold = a.tr("bold") && b.tr("bold");
    a.setk("bold", V::Bool(bold));
    let w = min_v(a.get("weight").unwrap_or(V::Int(400)), b.get("weight").unwrap_or(V::Int(400)));
    a.setk("weight", w);
    a.setk("_row", V::Bool(true));
}

fn lower_c(c: char) -> bool {
    islower_c(c)
}

fn sentence(t: &str) -> bool {
    let t = strip(t);
    let (first, last) = match (t.chars().next(), t.chars().last()) {
        (Some(a), Some(b)) => (a, b),
        _ => panic!("IndexError"),
    };
    ".!?:;,-。．".contains(last) || lower_c(first) || t.contains(". ") || t.contains(['。', '、', '，'])
}

fn stacks(segs: &[V], width: f64) -> Vec<Vec<V>> {
    let tops: Vec<f64> = segs.iter().map(|s| s.bx("bbox")[1]).collect();
    let mut runs: Vec<Vec<V>> = vec![];
    for i in argsort_f(segs.len(), |i| tops[i]) {
        let s = &segs[i];
        let at = runs.iter().position(|r| {
            let l = &r[r.len() - 1];
            next_row(l, s) && (l.bx("bbox")[0] - s.bx("bbox")[0]).abs() <= 2.0
        });
        match at {
            Some(k) => runs[k].push(s.clone()),
            None => runs.push(vec![s.clone()]),
        }
    }
    runs.into_iter()
        .filter(|r| {
            let w: Vec<f64> = r.iter().map(|s| s.bx("bbox")[2] - s.bx("bbox")[0]).collect();
            let mx = w.iter().cloned().fold(w[0], pmax);
            r.len() >= 5 && mx <= 0.3 * width && 3 * w.iter().filter(|&&x| x >= 0.85 * mx).count() <= w.len() && !r.iter().any(|s| sentence(&s.st("text")))
        })
        .collect()
}

pub fn read_rows(d: &V) {
    let mut segs = outside(d);
    let width = d.f("w");
    let mut used: HashSet<usize> = HashSet::new();
    let mut gone: HashSet<usize> = HashSet::new();
    let cs = chains(pairs(&segs, width));
    let gaps: Vec<f64> = cs.iter().map(|c| median(&c.iter().map(|(a, b)| b.bx("bbox")[0] - a.bx("bbox")[2]).collect::<Vec<_>>(), 0.0)).collect();
    for i in argsort_f(cs.len(), |i| gaps[i]) {
        let free: Vec<&(V, V)> = cs[i].iter().filter(|(a, b)| !used.contains(&id(a)) && !used.contains(&id(b))).collect();
        if free.len() < 3 {
            continue;
        }
        for (a, b) in free {
            used.insert(id(a));
            used.insert(id(b));
            merge(a, b);
            gone.insert(id(b));
        }
    }
    if !gone.is_empty() {
        let kept: Vec<V> = d.gl("segs").into_iter().filter(|s| !gone.contains(&id(s))).collect();
        d.setk("segs", lst(kept));
        segs.retain(|s| !gone.contains(&id(s)));
    }
    for r in stacks(&segs, width) {
        for s in r {
            s.setk("_row", V::Bool(true));
        }
    }
}

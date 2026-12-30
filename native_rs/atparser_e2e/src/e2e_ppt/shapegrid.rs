// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use super::px::*;
use super::rules2::bail_py as bail_value;
use super::rules2::grid_try;
use super::rules3::is_value;
use crate::bail;
use crate::pptx::core::Item;
use crate::util::*;
use crate::val::*;
use std::collections::HashSet;

type Bb = [f64; 4];

fn ptext(b: &V) -> bool {
    matches!(b.get("t"), None) || &*b.text("t") == "p"
}
fn face(b: &V) -> (String, bool) {
    let st = sty(b);
    (format!("{:.1}", gn(&st, "size")), gt(&st, "bold"))
}
fn face_n(b: &V) -> (f64, bool) {
    let (s, bo) = face(b);
    (s.parse::<f64>().unwrap_or(0.0), bo)
}
fn worded(b: &V) -> bool {
    ptext(b) && !blank(&b.text("text"))
}
pub fn is_card(bl: &V) -> bool {
    let ps: Vec<V> = bl.items().into_iter().filter(worded).collect();
    if ps.iter().filter(|b| gt(b, "list")).count() >= 2 {
        return true;
    }
    if ps.len() < 2 || gt(&ps[0], "list") {
        return false;
    }
    let (s0, b0) = face_n(&ps[0]);
    ps[1..].iter().all(|b| {
        let (s1, b1) = face_n(b);
        (b0 && !b1 && s0 >= s1) || (s0 >= 1.3 * s1 && 1.3 * s1 > 0.0 && b0 >= b1)
    })
}
fn by_column(items: &[Item], rows: &[Vec<usize>]) -> bool {
    if rows.len() < 3 || rows[0].len() < 2 {
        return false;
    }
    let mut faces: Vec<(String, bool)> = vec![];
    for r in rows {
        let mut f: Vec<(String, bool)> = vec![];
        for &k in r {
            for b in items[k].bl.items() {
                if worded(&b) {
                    let x = face(&b);
                    if !f.contains(&x) {
                        f.push(x);
                    }
                }
            }
        }
        if f.len() != 1 {
            return false;
        }
        faces.push(f.pop().unwrap());
    }
    let tail: HashSet<&(String, bool)> = faces[1..].iter().collect();
    tail.len() > 1 && faces.windows(2).all(|w| w[0] != w[1])
}

fn cell(r: usize, c: usize, rs: usize, cs: usize, kids: Vec<V>) -> V {
    dict(vec![("r", V::Int(r as i64)), ("c", V::Int(c as i64)), ("rs", V::Int(rs as i64)), ("cs", V::Int(cs as i64)), ("header", V::Bool(false)), ("kids", list(kids))])
}

fn runs_on(items: &[Item], sh: &[(Bb, Option<usize>)], lx: &[f64], ly: &[f64], gap: f64) -> bool {
    let ins: HashSet<usize> = sh.iter().filter_map(|x| x.1.map(|k| vid(&items[k].bl))).collect();
    let mut hs: Vec<f64> = ly.windows(2).map(|w| w[1] - w[0]).collect();
    hs.sort_by(|a, b| a.total_cmp(b));
    let last = ly[ly.len() - 1];
    let lim = f64::max(hs[hs.len() / 2], hs[hs.len() - 1]) + gap;
    let spans: Vec<(f64, f64)> = sh.iter().map(|(bb, _)| ((bb[0] / gap).round_ties_even(), ((bb[0] + bb[2]) / gap).round_ties_even())).collect();
    let mut cols: Vec<i64> = vec![];
    for it in items {
        let bb = match it.bb {
            Some(b) => b,
            None => continue,
        };
        let d = bb[1] - last + gap;
        if ins.contains(&vid(&it.bl)) || it.kind != "text" || !(0.0 <= d && d <= lim) {
            continue;
        }
        let (a, b) = (bb[0] / gap, (bb[0] + bb[2]) / gap);
        if spans.iter().any(|(x, y)| (a - x).abs() <= 1.5 && (b - y).abs() <= 1.5) {
            let c = a.round_ties_even() as i64;
            if !cols.contains(&c) {
                cols.push(c);
            }
        }
    }
    cols.len() >= 2
}

fn second_table(rows: &[Vec<V>], ncols: usize) -> Option<usize> {
    let txt = |r: &[V]| -> Vec<String> { r.iter().map(|c| norm(&c.get("kids").map(|k| k.items()).unwrap_or_default().iter().map(|k| norm(&k.text("text"))).collect::<Vec<_>>().join(" "))).collect() };
    if rows.len() < 3 {
        return None;
    }
    for k in 2..rows.len() - 1 {
        if rows[k].len() == 1 && rows[k][0].get("cs").map_or(0, |v| v.int()) == ncols as i64 && gt(&rows[k][0], "kids") {
            let head = txt(&rows[k + 1]);
            if head.iter().filter(|t| !t.is_empty()).count() >= 2 && rows[..k].iter().any(|r| txt(r) == head) {
                return Some(k);
            }
        }
    }
    None
}

type Tiled = (V, HashSet<usize>, Bb);

fn lines(vs: &[f64], gap: f64) -> Vec<f64> {
    let mut out: Vec<Vec<f64>> = vec![vec![vs[0]]];
    for &v in &vs[1..] {
        let l = out.last_mut().unwrap();
        if v - l[l.len() - 1] <= gap {
            l.push(v);
        } else {
            out.push(vec![v]);
        }
    }
    out.iter().map(|g| g.iter().fold(0.0, |a, b| a + b) / g.len() as f64).collect()
}
fn near(ls: &[f64], v: f64) -> usize {
    let mut best = 0;
    for k in 1..ls.len() {
        if (ls[k] - v).abs() < (ls[best] - v).abs() {
            best = k;
        }
    }
    best
}

pub fn tile_table(items: &[Item], empties: &[Bb], gap: f64, maxlen: usize, strict: bool, depth: u32) -> R<Option<Tiled>> {
    if depth > 20 {
        bail!("tile depth");
    }
    let mut cand: Vec<(Bb, Option<usize>)> = vec![];
    for (k, it) in items.iter().enumerate() {
        let bb = match it.bb {
            Some(b) => b,
            None => continue,
        };
        if bb[2] <= 0.0 || bb[3] <= 0.0 || it.kind != "text" || it.bl.len() == 0 {
            continue;
        }
        let bl = it.bl.items();
        if !bl.iter().all(ptext) || bl.len() > 4 || bl.iter().map(|b| clen(&b.text("text"))).sum::<usize>() > maxlen {
            continue;
        }
        cand.push((bb, Some(k)));
    }
    for bb in empties {
        if bb[2] > 0.0 && bb[3] > 0.0 {
            cand.push((*bb, None));
        }
    }
    let n = cand.len();
    if n < 4 {
        return Ok(None);
    }
    if n > 600 {
        bail!("tile: too many shapes");
    }
    let mut par: Vec<usize> = (0..n).collect();
    fn find(par: &mut [usize], mut a: usize) -> usize {
        while par[a] != a {
            par[a] = par[par[a]];
            a = par[a];
        }
        a
    }
    for i in 0..n {
        let a = cand[i].0;
        for j in i + 1..n {
            let b = cand[j].0;
            let dx = f64::max(a[0], b[0]) - f64::min(a[0] + a[2], b[0] + b[2]);
            let dy = f64::max(a[1], b[1]) - f64::min(a[1] + a[3], b[1] + b[3]);
            let ox = if dx < 0.0 { -dx } else { 0.0 };
            let oy = if dy < 0.0 { -dy } else { 0.0 };
            if (dx <= gap && oy >= 0.3 * f64::min(a[3], b[3])) || (dy <= gap && ox >= 0.3 * f64::min(a[2], b[2])) {
                let (ri, rj) = (find(&mut par, i), find(&mut par, j));
                par[ri] = rj;
            }
        }
    }
    let mut comps: Vec<(usize, Vec<usize>)> = vec![];
    for i in 0..n {
        let r = find(&mut par, i);
        match comps.iter_mut().find(|c| c.0 == r) {
            Some(c) => c.1.push(i),
            None => comps.push((r, vec![i])),
        }
    }
    type Best = (usize, Vec<(usize, usize, usize, usize, Option<usize>)>, usize, usize, Vec<(Bb, Option<usize>)>);
    let mut best: Option<Best> = None;
    for (_, idx) in &comps {
        if idx.len() < 4 {
            continue;
        }
        let sh: Vec<(Bb, Option<usize>)> = idx.iter().map(|&i| cand[i]).collect();
        let uniq = |ax: usize| -> Vec<f64> {
            let mut v: Vec<f64> = sh.iter().flat_map(|(bb, _)| [bb[ax], bb[ax] + bb[ax + 2]]).collect();
            v.sort_by(|a, b| a.total_cmp(b));
            v.dedup();
            v
        };
        let (lx, ly) = (lines(&uniq(0), gap), lines(&uniq(1), gap));
        if lx.len() < 3 || ly.len() < 3 {
            continue;
        }
        let (rn, cn) = (ly.len() - 1, lx.len() - 1);
        let mut occ = vec![false; rn * cn];
        let mut nocc = 0usize;
        let mut cells = vec![];
        let mut ok = true;
        for (bb, it) in &sh {
            let (c0, c1) = (near(&lx, bb[0]), near(&lx, bb[0] + bb[2]));
            let (r0, r1) = (near(&ly, bb[1]), near(&ly, bb[1] + bb[3]));
            if c1 <= c0 || r1 <= r0 {
                ok = false;
                break;
            }
            for r in r0..r1 {
                for c in c0..c1 {
                    if occ[r * cn + c] {
                        ok = false;
                    } else {
                        occ[r * cn + c] = true;
                        nocc += 1;
                    }
                }
            }
            cells.push((r0, c0, r1 - r0, c1 - c0, *it));
        }
        if !ok || (nocc as f64) < 0.75 * rn as f64 * cn as f64 || cells.iter().filter(|x| x.4.is_some()).count() < 3 {
            continue;
        }
        if strict && (nocc < rn * cn || runs_on(items, &sh, &lx, &ly, gap)) {
            continue;
        }
        if best.as_ref().map_or(true, |b| nocc > b.0) {
            best = Some((nocc, cells, rn, cn, sh));
        }
    }
    let (_, mut cells, rn, cn, sh) = match best {
        Some(b) => b,
        None => return Ok(None),
    };
    let mut rows: Vec<Vec<V>> = vec![vec![]; rn];
    let mut used: HashSet<usize> = HashSet::new();
    cells.sort_by_key(|x| (x.0, x.1));
    let mut spans: Vec<(usize, usize, usize, usize)> = vec![];
    for &(r0, c0, rs, cs, it) in &cells {
        let mut kids = vec![];
        if let Some(k) = it {
            used.insert(vid(&items[k].bl));
            kids = items[k].bl.items().iter().map(|b| {
                let d = b.copy();
                d.pop("list");
                d
            }).collect();
        }
        rows[r0].push(cell(r0, c0, rs, cs, kids));
        spans.push((r0, c0, rs, cs));
    }
    for r in 0..rn {
        let mut cols: Vec<(usize, V)> = rows[r].iter().map(|x| (x.get("c").map_or(0, |v| v.int()) as usize, x.clone())).collect();
        for c in 0..cn {
            if !spans.iter().any(|&(r0, c0, rs, cs)| r >= r0 && r < r0 + rs && c >= c0 && c < c0 + cs) {
                cols.push((c, cell(r, c, 1, 1, vec![])));
            }
        }
        cols.sort_by_key(|x| x.0);
        rows[r] = cols.into_iter().map(|x| x.1).collect();
    }
    if strict {
        if let Some(cut) = second_table(&rows, cn) {
            let low: HashSet<usize> = cells.iter().filter(|x| x.0 >= cut).filter_map(|x| x.4.map(|k| vid(&items[k].bl))).collect();
            let y = sh.iter().filter_map(|(bb, it)| it.filter(|k| low.contains(&vid(&items[*k].bl))).map(|_| bb[1])).fold(None::<f64>, |a, b| Some(a.map_or(b, |a| a.min(b))));
            let y = match y {
                Some(y) => y,
                None => return bail_value("tile: min of empty"),
            };
            let upper: Vec<Item> = items.iter().filter(|it| !low.contains(&vid(&it.bl))).cloned().collect();
            let ue: Vec<Bb> = empties.iter().filter(|e| e[1] + e[3] / 2.0 < y).cloned().collect();
            if let Some(up) = tile_table(&upper, &ue, gap, maxlen, false, depth + 1)? {
                return Ok(Some(up));
            }
        }
    }
    let x0 = sh.iter().map(|x| x.0[0]).fold(f64::MAX, f64::min);
    let y0 = sh.iter().map(|x| x.0[1]).fold(f64::MAX, f64::min);
    let x1 = sh.iter().map(|x| x.0[0] + x.0[2]).fold(f64::MIN, f64::max);
    let y1 = sh.iter().map(|x| x.0[1] + x.0[3]).fold(f64::MIN, f64::max);
    let tab = dict(vec![("t", s("table")), ("rows", list(rows.into_iter().map(list).collect())), ("ncols", V::Int(cn as i64)), ("kind", s("native"))]);
    Ok(Some((tab, used, [x0, y0, x1 - x0, y1 - y0])))
}

pub enum SlideTab {
    Table(V, HashSet<usize>, Bb),
    Cards(Vec<Vec<Item>>, HashSet<usize>, Bb),
}

pub fn slide_table(items: &[Item], empties: &[Bb], width: f64, long_pairs: bool, tiles: bool, info: Option<&dyn Fn(&V) -> Option<V>>) -> R<Option<SlideTab>> {
    let kept: Vec<Item> = items.iter().filter(|it| !(it.kind == "text" && it.bl.len() > 0 && is_card(&it.bl))).cloned().collect();
    let items = &kept[..];
    let mut cells: Vec<Vec<usize>> = vec![];
    let mut a = grid_try(items, 0.05 * width, 90, &mut cells)?;
    if a.is_none() && long_pairs {
        a = grid_try(items, 0.05 * width, 400, &mut cells)?;
    }
    let mut a: Option<(V, HashSet<usize>, Bb)> = a.map(|(t, u, bb)| (t, u.into_iter().collect(), bb));
    let b = if tiles { tile_table(items, empties, 0.012 * width, 200, true, 0)? } else { None };
    if let (Some(x), Some(y)) = (&a, &b) {
        if y.1.len() > x.1.len() && y.1.is_superset(&x.1) {
            a = None;
        }
    }
    if let (Some(x), Some(y)) = (&a, &b) {
        if y.1.len() < x.1.len() && y.1.is_subset(&x.1) {
            let rest: Vec<Item> = items.iter().filter(|it| x.1.contains(&vid(&it.bl)) && !y.1.contains(&vid(&it.bl))).cloned().collect();
            if let Some(c) = tile_table(&rest, empties, 0.012 * width, 200, true, 0)? {
                let ids: HashSet<usize> = rest.iter().map(|it| vid(&it.bl)).collect();
                if c.1 == ids {
                    a = None;
                }
            }
        }
    }
    if let Some((tab, used, bb)) = a {
        if by_column(items, &cells) {
            let groups = (0..cells[0].len()).map(|c| cells.iter().map(|r| items[r[c]].clone()).collect()).collect();
            return Ok(Some(SlideTab::Cards(groups, used, bb)));
        }
        if let Some(info) = info {
            if cells.iter().flatten().any(|&k| info(&items[k].bl).map_or(false, |i| !(gt(&i, "fill") || gt(&i, "line")))) {
                let groups = cells.iter().map(|r| r.iter().map(|&k| items[k].clone()).collect()).collect();
                return Ok(Some(SlideTab::Cards(groups, used, bb)));
            }
        }
        return Ok(Some(SlideTab::Table(tab, used, bb)));
    }
    Ok(b.map(|(t, u, bb)| SlideTab::Table(t, u, bb)))
}

pub fn join_heads(items: Vec<Item>, w: f64, made: &[V], depth: u32) -> R<Vec<Item>> {
    if depth > 50 {
        bail!("join depth");
    }
    let tab: Vec<usize> = (0..items.len())
        .filter(|&k| items[k].bb.is_some() && items[k].bl.len() > 0 && list_get(&items[k].bl, 0).map_or(false, |f| made.iter().any(|t| same(t, &f))))
        .collect();
    for &ai in &tab {
        let a = &items[ai];
        let ta = list_get(&a.bl, 0).unwrap();
        let rows_a = ta.get("rows").map(|r| r.items()).unwrap_or_default();
        if rows_a.len() > 2 {
            continue;
        }
        let last = match rows_a.last() {
            Some(r) => r.items(),
            None => return bail_value("join: no rows"),
        };
        if !last.first().map_or(false, |c| !gt(c, "kids")) {
            continue;
        }
        for &bi in &tab {
            let b = &items[bi];
            let tb = list_get(&b.bl, 0).unwrap();
            let (abb, bbb) = (a.bb.unwrap(), b.bb.unwrap());
            let gap = bbb[1] - abb[1] - abb[3];
            if bi == ai || !matches!((tb.get("ncols"), ta.get("ncols")), (Some(V::Int(x)), Some(V::Int(y))) if x == y) || (abb[0] - bbb[0]).abs() > 0.02 * w || (abb[0] + abb[2] - bbb[0] - bbb[2]).abs() > 0.02 * w {
                continue;
            }
            let rows_b = tb.get("rows").map(|r| r.items()).unwrap_or_default();
            if rows_b.is_empty() {
                return bail_value("join: division");
            }
            if !(-0.01 * w <= gap && gap <= bbb[3] / rows_b.len() as f64) {
                continue;
            }
            let n = rows_a.len() as i64;
            let mut rows = rows_a.clone();
            for r in &rows_b {
                rows.push(list(r.items().iter().map(|c| c.with(vec![("r", V::Int(c.get("r").map_or(0, |v| v.int()) + n))])).collect()));
            }
            let new = Item { bb: Some([abb[0], abb[1], abb[2], bbb[1] + bbb[3] - abb[1]]), kind: a.kind, bl: list(vec![ta.with(vec![("rows", list(rows))])]) };
            let mut out = vec![];
            for (k, it) in items.iter().enumerate() {
                if k != bi {
                    out.push(if k == ai { new.clone() } else { it.clone() });
                }
            }
            return join_heads(out, w, made, depth + 1);
        }
    }
    Ok(items)
}

fn bbx(it: &Item) -> Bb {
    it.bb.unwrap_or([0.0; 4])
}

pub fn card_bands(all: &[Item], bands: Vec<Vec<usize>>, w: f64, h: f64, headcols: bool) -> R<Vec<Vec<usize>>> {
    let row = |g: &[usize]| -> Option<Vec<usize>> {
        if g.len() < 2 || g.iter().any(|&i| all[i].bb.is_none()) {
            return None;
        }
        let mut g = g.to_vec();
        g.sort_by(|&a, &b| bbx(&all[a])[0].total_cmp(&bbx(&all[b])[0]));
        if (0..g.len() - 1).any(|k| bbx(&all[g[k]])[0] + bbx(&all[g[k]])[2] > bbx(&all[g[k + 1]])[0] + 0.02 * w) {
            return None;
        }
        let tops = g.iter().map(|&i| bbx(&all[i])[1]);
        let (mx, mn) = (tops.clone().fold(f64::MIN, f64::max), tops.fold(f64::MAX, f64::min));
        if mx - mn <= 0.04 * h {
            Some(g)
        } else {
            None
        }
    };
    let ov = |x: usize, y: usize| -> f64 {
        let (a, b) = (bbx(&all[x]), bbx(&all[y]));
        (f64::min(a[0] + a[2], b[0] + b[2]) - f64::max(a[0], b[0])) / f64::max(1.0, f64::min(a[2], b[2]))
    };
    let over = |a: &[usize], b: &[usize]| -> bool {
        if b.iter().map(|&y| bbx(&all[y])[1]).fold(f64::MAX, f64::min) >= 0.9 * h {
            return false;
        }
        a.iter().enumerate().all(|(i, &x)| b.iter().enumerate().all(|(j, &y)| if i == j { ov(x, y) >= 0.6 } else { ov(x, y) <= 0.3 }))
    };
    let same_cols = |a: &[usize], b: &[usize]| -> bool {
        a.len() == b.len()
            && (over(a, b)
                || a.iter().zip(b).all(|(&x, &y)| {
                    let (p, q) = (bbx(&all[x]), bbx(&all[y]));
                    (p[0] - q[0]).abs() <= 0.03 * w || (p[0] + p[2] / 2.0 - q[0] - q[2] / 2.0).abs() <= 0.03 * w
                }))
    };
    let gap_below = |a: &[usize], b: &[usize]| -> f64 { b.iter().map(|&y| bbx(&all[y])[1]).fold(f64::MAX, f64::min) - a.iter().map(|&x| bbx(&all[x])[1] + bbx(&all[x])[3]).fold(f64::MIN, f64::max) };
    let aligned = |a: &[usize], b: &[usize]| same_cols(a, b) && gap_below(a, b) <= 0.1 * h;
    let values = |a: &[usize], b: &[usize]| -> R<bool> {
        let one = |i: usize| -> bool {
            let it = &all[i];
            it.kind == "text" && it.bl.len() == 1 && list_get(&it.bl, 0).map_or(false, |f| !gt(&f, "list") && !blank(&f.text("text")))
        };
        let tx = |i: usize| -> String { list_get(&all[i].bl, 0).map(|b| b.text("text").to_string()).unwrap_or_default() };
        if a.len() != b.len() || !a.iter().chain(b).all(|&i| one(i)) {
            return Ok(false);
        }
        for &i in a {
            if !is_value(strip(&tx(i)))? {
                return Ok(false);
            }
        }
        for &i in b {
            let t = tx(i);
            if is_value(strip(&t))? || clen(&t) > 80 {
                return Ok(false);
            }
        }
        let d = gap_below(a, b);
        Ok(a.iter().zip(b).all(|(&x, &y)| {
            let (p, q) = (bbx(&all[x]), bbx(&all[y]));
            f64::min(p[0] + p[2], q[0] + q[2]) - f64::max(p[0], q[0]) >= 0.5 * f64::min(p[2], q[2])
        }) && 0.0 <= d
            && d <= 0.35 * h)
    };
    type Sig = (&'static str, Option<(String, bool)>, bool);
    let sig = |r: &[usize]| -> R<Sig> {
        if r.iter().any(|&i| all[i].kind == "grp") {
            bail!("card_bands: grid group in a band");
        }
        let ps: Vec<V> = r.iter().flat_map(|&i| all[i].bl.items()).filter(worded).collect();
        if r.iter().all(|&i| all[i].kind == "unit") {
            return Ok(("unit", None, false));
        }
        Ok((all[r[0]].kind, ps.first().map(face), ps.iter().filter(|b| gt(b, "list")).count() * 2 > ps.len()))
    };
    let whole = |r: &[usize]| -> bool {
        for &i in r {
            let ls: Vec<String> = if all[i].kind == "text" {
                all[i].bl.items().iter().flat_map(|b| b.text("text").split('\n').map(|x| strip(x).to_string()).collect::<Vec<_>>()).filter(|x| !x.is_empty()).collect()
            } else {
                vec![]
            };
            if ls.len() < 2 || clen(&ls[0]) > 60 {
                return false;
            }
        }
        true
    };
    let like = |a: &[usize], b: &[usize]| -> R<bool> { Ok(sig(a)? == sig(b)? || (whole(a) && whole(b))) };
    let captions = |r: &[usize], k: usize| -> bool {
        if k == 0 || r.iter().any(|&i| all[i].kind != "text" || all[i].bl.len() > 2) {
            return false;
        }
        let pics: Vec<Bb> = bands[k - 1].iter().filter(|&&i| all[i].bb.is_some() && all[i].kind == "figure").map(|&i| bbx(&all[i])).collect();
        r.iter().all(|&i| {
            let a = bbx(&all[i]);
            pics.iter().any(|p| {
                let d = a[1] - p[1] - p[3];
                -0.03 * h <= d && d <= 0.05 * h && f64::min(a[0] + a[2], p[0] + p[2]) - f64::max(a[0], p[0]) >= 0.5 * f64::min(a[2], p[2])
            })
        })
    };
    let under = |r: &[usize], k: usize| -> R<Option<(Vec<Vec<usize>>, usize)>> {
        if r.iter().any(|&i| {
            let it = &all[i];
            it.kind != "text" || it.bl.len() != 1 || list_get(&it.bl, 0).map_or(true, |f| gt(&f, "list") || clen(&f.text("text")) > 80)
        }) {
            return Ok(None);
        }
        let mut faces: Vec<(String, bool)> = vec![];
        for &i in r {
            let f = face(&list_get(&all[i].bl, 0).unwrap());
            if !faces.contains(&f) {
                faces.push(f);
            }
        }
        if faces.len() > 1 {
            return Ok(None);
        }
        let mut x: Vec<f64> = r.iter().map(|&i| bbx(&all[i])[0]).collect();
        x.push(f64::INFINITY);
        let mut cols: Vec<Vec<usize>> = r.iter().map(|&l| vec![l]).collect();
        let mut n = 0;
        for g in &bands[k + 1..] {
            if let Some(q) = row(g) {
                if sig(&q)? == sig(r)? && same_cols(r, &q) {
                    break;
                }
            }
            let mut put: Vec<(usize, usize)> = vec![];
            for &it in g {
                let c = (0..r.len()).find(|&c| all[it].bb.map_or(false, |b| b[0] >= x[c] - 0.03 * w && b[0] + b[2] <= x[c + 1] + 0.02 * w));
                match c {
                    Some(c) => put.push((c, it)),
                    None => break,
                }
            }
            if put.len() < g.len() {
                break;
            }
            if n == 0 {
                let far = g.iter().map(|&i| bbx(&all[i])[1]).fold(f64::MAX, f64::min) - r.iter().map(|&i| bbx(&all[i])[1] + bbx(&all[i])[3]).fold(f64::MIN, f64::max) > 0.05 * h;
                let off = (0..r.len()).any(|d| {
                    let xs: Vec<f64> = put.iter().filter(|p| p.0 == d).map(|p| bbx(&all[p.1])[0]).collect();
                    let lo = if xs.is_empty() { -w } else { xs.iter().cloned().fold(f64::MAX, f64::min) };
                    let lo2 = if xs.is_empty() { w * 9.0 } else { lo };
                    lo - x[d] < -0.03 * w || lo2 - x[d] > 0.03 * w
                });
                if far || off {
                    break;
                }
            }
            for (c, it) in put {
                cols[c].push(it);
            }
            n += 1;
        }
        Ok(if n > 0 { Some((cols, n)) } else { None })
    };
    let mut out: Vec<Vec<usize>> = vec![];
    let mut i = 0;
    while i < bands.len() {
        let r = row(&bands[i]);
        let mut run: Vec<Vec<usize>> = match &r {
            Some(r) if !captions(r, i) => vec![r.clone()],
            _ => vec![],
        };
        while !run.is_empty() && i + run.len() < bands.len() {
            let nx = match row(&bands[i + run.len()]) {
                Some(x) => x,
                None => break,
            };
            if !aligned(run.last().unwrap(), &nx) && !(run.len() == 1 && values(&run[0], &nx)?) {
                break;
            }
            run.push(nx);
        }
        let m = run.len();
        let res = match &r {
            Some(r) if headcols && !captions(r, i) && (m < 2 || (m == 2 && !like(&run[0], &run[1])?)) => under(r, i)?,
            _ => None,
        };
        if let Some((cols, n)) = res {
            if n >= m {
                out.extend(cols);
                i += 1 + n;
                continue;
            }
        }
        if m < 2 {
            out.push(bands[i].clone());
            i += 1;
            continue;
        }
        let mut p = m;
        for q in 1..=m {
            if m % q != 0 {
                continue;
            }
            let mut all_like = true;
            for k in 0..m - q {
                if !like(&run[k], &run[k + q])? {
                    all_like = false;
                    break;
                }
            }
            if all_like {
                p = q;
                break;
            }
        }
        let mut same_kind = p == 1;
        if !same_kind {
            for k in 0..p - 1 {
                if like(&run[k], &run[k + 1])? {
                    same_kind = true;
                    break;
                }
            }
        }
        if same_kind && !(m == 2 && values(&run[0], &run[1])?) {
            out.extend(run);
        } else {
            let p = p.max(2);
            let mut k = 0;
            while k < m {
                if k + p > m || run[k..k + p].iter().any(|r| r.len() < run[0].len()) {
                    return bail_value("card_bands: index");
                }
                for c in 0..run[0].len() {
                    out.push((0..p).map(|q| run[k + q][c]).collect());
                }
                k += p;
            }
        }
        i += m;
    }
    Ok(out)
}

pub fn side_labels(all: &[Item], cols: Vec<Vec<usize>>, w: f64) -> Vec<Vec<usize>> {
    let mut out = vec![cols[0].clone()];
    for k in 1..cols.len() {
        let (a, c) = (&cols[k - 1], &cols[k]);
        if a.len() >= 2
            && (c.len() == a.len()
                || (c.len() > a.len()
                    && a.iter().all(|&i| {
                        let it = &all[i];
                        bbx(it)[2] <= 0.15 * w && (it.kind == "figure" || (it.kind == "text" && it.bl.items().iter().map(|b| clen(&b.text("text"))).sum::<usize>() <= 4))
                    })))
        {
            let mate: Vec<Option<usize>> = a
                .iter()
                .map(|&i| {
                    let p = bbx(&all[i]);
                    let cy = p[1] + p[3] / 2.0;
                    c.iter().position(|&j| {
                        let q = bbx(&all[j]);
                        q[1] <= cy && cy <= q[1] + q[3]
                    })
                })
                .collect();
            let uniq: HashSet<usize> = mate.iter().filter_map(|x| *x).collect();
            if mate.iter().all(|x| x.is_some()) && uniq.len() == mate.len() {
                let c = c.clone();
                out.last_mut().unwrap().extend(c);
                continue;
            }
        }
        out.push(c.clone());
    }
    out
}

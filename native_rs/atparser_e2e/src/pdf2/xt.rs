// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-FileCopyrightText: Copyright (c) 2004-2016 Yusuke Shinyama
// SPDX-FileCopyrightText: Copyright (c) 2015 Jeremy Singer-Vine
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0 AND MIT
// Contains parts derived from pdfplumber (MIT, (c) Jeremy Singer-Vine) and pdfminer.six (MIT, (c) Yusuke Shinyama). See THIRD_PARTY_NOTICES.
use super::geom::*;
use super::h::*;
use super::nfkc;
use super::pyre;
use super::xm::*;
use std::collections::HashMap;

pub const SPACE_GAP: f64 = 0.2;
pub const ORPHAN_GAP: f64 = 3.0;
pub const SPLIT_GAP: f64 = 1.2;
pub const TONE_GAP: f64 = 0.8;

pub struct Row {
    pub top: f64,
    pub bottom: f64,
    pub chars: Vec<usize>,
    pub cys: Option<Vec<f64>>,
}
fn cid_re(t: &str) -> bool {
    t.starts_with("(cid:") && pyre::is_match(r"^\(cid:\d+\)$", t)
}
pub fn ctrl_sub(s: &str) -> String {
    s.chars().map(|c| if matches!(c, '\x00'..='\x08' | '\x0b'..='\x1f' | '\x7f' | '\u{fffd}') { ' ' } else { c }).collect()
}
fn nfkc_str(t: &str) -> String {
    super::doc_a::nfkc(t)
}
const RAD_FROM: &str = "\u{2e81}\u{2e85}\u{2e87}\u{2e89}\u{2e92}\u{2e93}\u{2e94}\u{2e95}\u{2ea0}\u{2ea9}\u{2ebb}\u{2ebd}\u{2ec1}\u{2ec4}\u{2ec5}\u{2ec6}\u{2ec9}\u{2ecb}\u{2ed1}\u{2ed3}\u{2ed4}\u{2ed8}\u{2ed9}\u{2eda}\u{2edb}\u{2edc}\u{2edd}\u{2ee2}\u{2ee3}\u{2ee4}\u{2ee5}\u{2ee6}\u{2ee7}\u{2ee8}\u{2ee9}\u{2eea}\u{2eec}\u{2eee}\u{2eef}\u{2ef0}\u{2ef1}\u{2ef2}";
const RAD_TO: &str = "\u{5382}\u{4ebb}\u{51e0}\u{5202}\u{5df3}\u{5e7a}\u{5f51}\u{5f50}\u{6c11}\u{738b}\u{807f}\u{81fc}\u{864e}\u{897f}\u{89c1}\u{89d2}\u{8d1d}\u{8f66}\u{9577}\u{957f}\u{95e8}\u{9752}\u{97e6}\u{9875}\u{98ce}\u{98de}\u{98df}\u{9a6c}\u{9aa8}\u{9b3c}\u{9c7c}\u{9e1f}\u{5364}\u{9ea6}\u{9ec4}\u{9efe}\u{9f50}\u{9f7f}\u{7adc}\u{9f99}\u{9f9c}\u{4e80}";
fn unradical(t: &str) -> String {
    t.chars()
        .map(|c| match ('\u{2e80}'..='\u{2fd5}').contains(&c) {
            false => c.to_string(),
            true => match RAD_FROM.chars().position(|r| r == c) {
                Some(i) => RAD_TO.chars().nth(i).unwrap().to_string(),
                None => nfkc_str(&c.to_string()),
            },
        })
        .collect()
}
fn sorted_f(v: &[f64]) -> Vec<f64> {
    let mut s = v.to_vec();
    s.sort_by(|a, b| a.partial_cmp(b).unwrap());
    s
}

fn row_of(cx: &Ctx, rows: &[Row], c: usize, scys: &HashMap<usize, Vec<f64>>, ids: &[usize]) -> Option<usize> {
    let ch = cx.c(c);
    let h = ch.bottom - ch.top;
    let n = rows.len();
    let lo = if n > 12 { n - 12 } else { 0 };
    for ri in (lo..n).rev() {
        let r = &rows[ri];
        let ov = pmin(r.bottom, ch.bottom) - pmax(r.top, ch.top);
        if ov >= 0.5 * pmin(h, r.bottom - r.top) && ov > 0.0 {
            let rh = r.bottom - r.top;
            if let Some(cys) = &r.cys {
                if cys.len() >= 2 && 0.7 < h / pmax(rh, 0.1) && h / pmax(rh, 0.1) < 1.0 / 0.7 {
                    let sc = scys.get(&ids[ri]);
                    let sorted_tmp;
                    let arr: &Vec<f64> = match sc {
                        Some(s) if s.len() == cys.len() => s,
                        _ => {
                            sorted_tmp = sorted_f(cys);
                            &sorted_tmp
                        }
                    };
                    let d = (ch.top + ch.bottom) / 2.0 - arr[cys.len() / 2];
                    if d.abs() > 0.5 * pmin(h, rh) {
                        continue;
                    }
                }
            }
            return Some(ri);
        }
    }
    None
}

fn split_island(cx: &Ctx, ch: &[usize]) -> Option<(Vec<Vec<usize>>, Vec<usize>)> {
    let sol: Vec<usize> = ch.iter().copied().filter(|&c| cx.c(c).solid()).collect();
    if sol.len() < 6 {
        return None;
    }
    let mut hs: Vec<f64> = sol.iter().map(|&c| cx.c(c).bottom - cx.c(c).top).collect();
    hs.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let h = pmax(hs[hs.len() / 2], 0.1);
    let inr = |c: usize| -> bool {
        let hh = cx.c(c).bottom - cx.c(c).top;
        0.6 * h <= hh && hh <= 1.6 * h
    };
    let rest: Vec<usize> = ch.iter().copied().filter(|&c| !inr(c)).collect();
    let ch: Vec<usize> = ch.iter().copied().filter(|&c| inr(c)).collect();
    let sol: Vec<usize> = ch.iter().copied().filter(|&c| cx.c(c).solid()).collect();
    let n = sol.len();
    if n < 6 {
        return None;
    }
    let cy: Vec<f64> = sol.iter().map(|&c| (cx.c(c).top + cx.c(c).bottom) / 2.0).collect();
    let flips = (0..n - 1).filter(|&i| (cy[i + 1] - cy[i]).abs() > 0.45 * h).count();
    if (flips as f64) < pmax(3.0, 0.15 * n as f64) {
        return None;
    }
    let xs: Vec<f64> = sol.iter().map(|&c| (cx.c(c).x0 + cx.c(c).x1) / 2.0).collect();
    let nf = n as f64;
    let mx = psum(&xs) / nf;
    let my = psum(&cy) / nf;
    let sxx = psum(&xs.iter().map(|x| (x - mx).powi(2)).collect::<Vec<_>>());
    let syy = psum(&cy.iter().map(|y| (y - my).powi(2)).collect::<Vec<_>>());
    let sxy = psum(&xs.iter().zip(cy.iter()).map(|(x, y)| (x - mx) * (y - my)).collect::<Vec<_>>());
    if sxx > 0.0 && (syy - sxy * sxy / sxx) / nf < (0.3 * h).powi(2) && syy / nf > (0.5 * h).powi(2) {
        return None;
    }
    let mut order: Vec<usize> = (0..n).collect();
    order.sort_by(|&a, &b| cy[a].partial_cmp(&cy[b]).unwrap());
    let mut groups: Vec<Vec<usize>> = vec![vec![order[0]]];
    for w in order.windows(2) {
        let (a, b) = (w[0], w[1]);
        if cy[b] - cy[a] > 0.35 * h {
            groups.push(vec![]);
        }
        groups.last_mut().unwrap().push(b);
    }
    let minlen = pmax(3.0, 0.1 * nf);
    groups.retain(|g| g.len() as f64 >= minlen);
    if groups.len() < 2 || (groups.iter().map(|g| g.len()).sum::<usize>() as f64) < 0.6 * nf {
        return None;
    }
    let cents: Vec<f64> = groups.iter().map(|g| psum(&g.iter().map(|&i| cy[i]).collect::<Vec<_>>()) / g.len() as f64).collect();
    let mut parts: Vec<Vec<usize>> = vec![vec![]; groups.len()];
    for &c in &ch {
        let y = (cx.c(c).top + cx.c(c).bottom) / 2.0;
        let mut best = 0;
        let mut bv = (cents[0] - y).abs();
        for j in 1..cents.len() {
            let d = (cents[j] - y).abs();
            if d < bv {
                bv = d;
                best = j;
            }
        }
        parts[best].push(c);
    }
    let parts: Vec<Vec<usize>> = parts.into_iter().filter(|p| p.iter().any(|&c| cx.c(c).solid())).collect();
    Some((parts, rest))
}
fn mk_row(cx: &Ctx, mut chars: Vec<usize>) -> Row {
    let ps: Vec<usize> = chars.iter().copied().filter(|&c| cx.c(c).solid()).collect();
    chars.sort_by(|&a, &b| cx.c(a).x0.partial_cmp(&cx.c(b).x0).unwrap());
    Row {
        top: ps.iter().map(|&c| cx.c(c).top).fold(f64::INFINITY, pmin),
        bottom: ps.iter().map(|&c| cx.c(c).bottom).fold(f64::NEG_INFINITY, pmax),
        cys: Some(ps.iter().map(|&c| (cx.c(c).top + cx.c(c).bottom) / 2.0).collect()),
        chars,
    }
}
fn split_interleaved(cx: &Ctx, rows: Vec<Row>) -> Vec<Row> {
    let mut out: Vec<Row> = vec![];
    for r in rows {
        let ch = r.chars.clone();
        let mut sol: Vec<usize> = ch.iter().copied().filter(|&c| cx.c(c).solid()).collect();
        sol.sort_by(|&a, &b| cx.c(a).x0.partial_cmp(&cx.c(b).x0).unwrap());
        if sol.len() < 6 {
            out.push(r);
            continue;
        }
        let mut cuts: Vec<f64> = vec![];
        let mut reach = cx.c(sol[0]).x1;
        for &c in &sol[1..] {
            if cx.c(c).x0 - reach > 2.5 * pmax(cx.c(c).size, 1.0) {
                cuts.push(cx.c(c).x0);
            }
            reach = pmax(reach, cx.c(c).x1);
        }
        let mut isl: Vec<Vec<usize>> = vec![vec![]; cuts.len() + 1];
        for &c in &ch {
            let k = cuts.iter().filter(|&&x| cx.c(c).x0 >= x - 1e-6).count();
            isl[k].push(c);
        }
        let mut keep: Vec<usize> = vec![];
        let mut news: Vec<Vec<usize>> = vec![];
        let mut left: Vec<Vec<usize>> = vec![];
        for g in isl {
            match split_island(cx, &g) {
                None => left.push(g),
                Some((parts, rest)) => {
                    news.extend(parts);
                    keep.extend(rest);
                }
            }
        }
        if !news.is_empty() && super::xmain::hcx("pdfrowsplit") {
            split_alike(cx, &mut news, left, &mut keep);
        } else {
            keep.extend(left.into_iter().flatten());
        }
        if news.is_empty() {
            out.push(r);
            continue;
        }
        if keep.iter().any(|&c| cx.c(c).solid()) {
            out.push(mk_row(cx, keep));
        }
        for p in news {
            out.push(mk_row(cx, p));
        }
    }
    out
}

fn split_alike(cx: &Ctx, news: &mut Vec<Vec<usize>>, left: Vec<Vec<usize>>, keep: &mut Vec<usize>) {
    let mid = |c: usize| (cx.c(c).top + cx.c(c).bottom) / 2.0;
    let mut hs: Vec<f64> = news.iter().flatten().filter(|&&c| cx.c(c).solid()).map(|&c| cx.c(c).bottom - cx.c(c).top).collect();
    hs.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let h = pmax(hs[hs.len() / 2], 0.1);
    let mut mids: Vec<f64> = news
        .iter()
        .map(|p| {
            let v = sorted_f(&p.iter().filter(|&&c| cx.c(c).solid()).map(|&c| mid(c)).collect::<Vec<_>>());
            v[v.len() / 2]
        })
        .collect();
    mids.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let mut levels: Vec<f64> = vec![];
    for y in mids {
        if levels.last().map_or(true, |&l| y - l > 0.35 * h) {
            levels.push(y);
        }
    }
    for g in left {
        let mut parts: Vec<Vec<usize>> = vec![vec![]; levels.len()];
        let mut rest: Vec<usize> = vec![];
        for &c in &g {
            let y = mid(c);
            let mut j = 0;
            for k in 1..levels.len() {
                if (levels[k] - y).abs() < (levels[j] - y).abs() {
                    j = k;
                }
            }
            let hh = cx.c(c).bottom - cx.c(c).top;
            if 0.6 * h <= hh && hh <= 1.6 * h && (levels[j] - y).abs() <= 0.3 * h {
                parts[j].push(c);
            } else {
                rest.push(c);
            }
        }
        let solid = |p: &Vec<usize>| p.iter().any(|&c| cx.c(c).solid());
        if parts.iter().filter(|p| solid(p)).count() < 2 {
            keep.extend(g);
            continue;
        }
        for p in parts {
            if solid(&p) {
                news.push(p);
            } else {
                keep.extend(p);
            }
        }
        keep.extend(rest);
    }
}

pub fn build_rows(cx: &Ctx, chars: &[usize]) -> Vec<Row> {
    let mut solid: Vec<usize> = chars.iter().copied().filter(|&c| cx.c(c).solid()).collect();
    let spaces: Vec<usize> = chars.iter().copied().filter(|&c| !cx.c(c).solid()).collect();
    {
        let mut k: Vec<((f64, f64), usize)> = solid.iter().map(|&c| ((roundn(cx.c(c).top, 1), cx.c(c).x0), c)).collect();
        k.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());
        solid.clear();
        solid.extend(k.into_iter().map(|e| e.1));
    }
    let mut rows: Vec<Row> = vec![];
    let mut ids: Vec<usize> = vec![];
    let mut next_id = 0usize;
    let mut scys: HashMap<usize, Vec<f64>> = HashMap::new();
    let mut hmax: HashMap<usize, f64> = HashMap::new();
    for &c in &solid {
        let ch = cx.c(c);
        let ri = match row_of(cx, &rows, c, &scys, &ids) {
            Some(ri) => ri,
            None => {
                rows.push(Row { top: ch.top, bottom: ch.bottom, chars: vec![], cys: None });
                ids.push(next_id);
                next_id += 1;
                let last = rows.len() - 1;
                if rows[..last].windows(2).all(|w| w[0].top <= w[1].top) && !ch.top.is_nan() {
                    let at = rows[..last].partition_point(|r| r.top <= ch.top);
                    rows[at..].rotate_right(1);
                    ids[at..].rotate_right(1);
                    at
                } else {
                    let mut ord: Vec<usize> = (0..rows.len()).collect();
                    ord.sort_by(|&a, &b| rows[a].top.partial_cmp(&rows[b].top).unwrap());
                    let mut taken: Vec<Option<Row>> = rows.into_iter().map(Some).collect();
                    let old_ids = ids.clone();
                    rows = ord.iter().map(|&i| taken[i].take().unwrap()).collect();
                    ids = ord.iter().map(|&i| old_ids[i]).collect();
                    ids.iter().position(|&x| x == next_id - 1).unwrap()
                }
            }
        };
        let rid = ids[ri];
        rows[ri].chars.push(c);
        let cy_ = (ch.top + ch.bottom) / 2.0;
        rows[ri].cys.get_or_insert_with(Vec::new).push(cy_);
        let sc = scys.entry(rid).or_default();
        let pos = sc.iter().position(|&x| x > cy_).unwrap_or(sc.len());
        sc.insert(pos, cy_);
        let hc_ = ch.bottom - ch.top;
        let hm_ = match hmax.get(&rid) {
            Some(&h) if !(hc_ > h) => h,
            _ => hc_,
        };
        hmax.insert(rid, hm_);
        if ch.bottom - ch.top >= hm_ * 0.8 {
            rows[ri].top = if rows[ri].chars.len() > 1 { pmin(rows[ri].top, ch.top) } else { ch.top };
            rows[ri].bottom = pmax(rows[ri].bottom, ch.bottom);
        }
    }
    for &s in &spaces {
        let sh = cx.c(s);
        let cy = (sh.top + sh.bottom) / 2.0;
        let mut best: Option<(f64, usize)> = None;
        for (ri, r) in rows.iter().enumerate() {
            if r.top - 1.0 <= cy && cy <= r.bottom + 1.0 {
                let mid;
                let cc: &Vec<f64> = match &r.cys {
                    Some(c) if !c.is_empty() => c,
                    _ => {
                        mid = vec![(r.top + r.bottom) / 2.0];
                        &mid
                    }
                };
                let dist = (cy - sorted_f(cc)[cc.len() / 2]).abs();
                if best.is_none() || dist < best.unwrap().0 {
                    best = Some((dist, ri));
                }
            }
        }
        if let Some((_, ri)) = best {
            rows[ri].chars.push(s);
        }
    }
    for r in rows.iter_mut() {
        r.chars.sort_by(|&a, &b| cx.c(a).x0.partial_cmp(&cx.c(b).x0).unwrap());
    }
    let mut rows = split_interleaved(cx, rows);
    rows.sort_by(|a, b| {
        let ka = (a.top, a.chars.first().map_or(0.0, |&c| cx.c(c).x0));
        let kb = (b.top, b.chars.first().map_or(0.0, |&c| cx.c(c).x0));
        ka.partial_cmp(&kb).unwrap()
    });
    rows
}

fn line_space_gap(cx: &Ctx, chars: &[usize]) -> f64 {
    if chars.iter().any(|&c| !cx.c(c).solid()) {
        return SPACE_GAP;
    }
    let mut gs: Vec<f64> = vec![];
    for w in chars.windows(2) {
        let (p, c) = (cx.c(w[0]), cx.c(w[1]));
        gs.push((c.x0 - p.x1) / pmax(1.0, pmin(p.size, c.size)));
    }
    if gs.len() >= 8 && super::xmain::hcx("pdfwordgap") {
        let s = sorted_f(&gs);
        let (k, n) = (s.iter().filter(|&&g| g <= 0.05).count(), s.len());
        if !((k as f64) < 0.6 * n as f64 || n - k < 2 || !(0.1 <= s[k] && s[k] < SPACE_GAP) || s[k] - s[k - 1] < 0.07) {
            return (s[k] + pmax(s[k - 1], 0.0)) / 2.0;
        }
    }
    if gs.len() < 20 {
        return SPACE_GAP;
    }
    let lo = sorted_f(&gs.iter().copied().filter(|&g| g < 0.13).collect::<Vec<_>>());
    let cand: Vec<f64> = gs.iter().copied().filter(|&g| 0.15 <= g && g < SPACE_GAP).collect();
    let hi: Vec<f64> = gs.iter().copied().filter(|&g| SPACE_GAP <= g && g < 0.6).collect();
    if cand.is_empty() || hi.len() < 2 || (lo.len() as f64) < 0.7 * gs.len() as f64 {
        return SPACE_GAP;
    }
    if lo[(0.95 * (lo.len() as f64 - 1.0)) as usize] > 0.07 || gs.iter().any(|&g| 0.07 < g && g < 0.15) {
        return SPACE_GAP;
    }
    let (minhi, maxc, minc) = (hi.iter().cloned().fold(f64::INFINITY, pmin), cand.iter().cloned().fold(f64::NEG_INFINITY, pmax), cand.iter().cloned().fold(f64::INFINITY, pmin));
    if minhi - maxc > 0.06 || maxc - minc > 0.03 {
        return SPACE_GAP;
    }
    minc - 0.01
}

pub fn color_str(c: &Col) -> String {
    match c {
        Col::None => "[0.0]".into(),
        Col::N(f) => format!("[{}]", pyfloat_repr(*f)),
        Col::Seq(v) => format!("[{}]", v.iter().map(|x| pyfloat_repr(roundn(*x, 3))).collect::<Vec<_>>().join(", ")),
        Col::Bad => "[0.0]".into(),
    }
}
pub fn pyfloat_repr(f: f64) -> String {
    if f == f.trunc() && f.abs() < 1e16 {
        return format!("{:.1}", f);
    }
    let s = format!("{:?}", f);
    if s.contains('e') {
        let (m, e) = s.split_once('e').unwrap();
        let (sign, digits) = if let Some(d) = e.strip_prefix('-') { ('-', d) } else { ('+', e) };
        return format!("{}e{}{:0>2}", m, sign, digits);
    }
    s
}
fn lum_col(c: &Col) -> Option<f64> {
    let col: Vec<f64> = match c {
        Col::N(f) => return Some(*f),
        Col::Seq(v) => v.clone(),
        _ => return None,
    };
    match col.len() {
        1 => Some(col[0]),
        3 => Some(0.3 * col[0] + 0.59 * col[1] + 0.11 * col[2]),
        4 => Some(1.0 - pmin(1.0, 0.3 * col[0] + 0.59 * col[1] + 0.11 * col[2] + col[3])),
        _ => None,
    }
}
fn tone_jump(a: &Ch, b: &Ch) -> bool {
    match (lum_col(&a.col), lum_col(&b.col)) {
        (Some(x), Some(y)) => (x - y).abs() >= 0.6,
        _ => false,
    }
}

pub fn make_seg(cx: &Ctx, chars: &[usize]) -> Option<V> {
    let solid: Vec<usize> = chars.iter().copied().filter(|&c| cx.c(c).solid()).collect();
    if solid.is_empty() {
        return None;
    }
    let sizes: Vec<f64> = solid.iter().map(|&c| cx.c(c).size).collect();
    let size = median(&sizes, 10.0);
    let mut out: Vec<String> = vec![];
    let mut prev: Option<usize> = None;
    let mut pend_space = false;
    let mut sp_sz: Option<f64> = None;
    let mut dropped = false;
    let space_gap = line_space_gap(cx, chars);
    let last = *chars.last().unwrap();
    for &c in chars {
        let ch = cx.c(c);
        let mut t: String = ch.text.to_string();
        if !ch.solid() {
            pend_space = true;
            sp_sz = Some(ch.size);
            continue;
        }
        let mut sep = false;
        if let Some(p) = prev {
            let pc = cx.c(p);
            let gap = ch.x0 - pc.x1;
            let sz = pmax(1.0, pmin(pc.size, ch.size));
            if pend_space && gap <= super::xt::STRAY_GAP * sz && sp_sz.map_or(false, |s| s != 0.0 && (s - sz).abs() > 0.15 * sz) && stray_on() {
                pend_space = false;
            }
            if pend_space || gap > space_gap * sz {
                sep = true;
                if !out.is_empty() && out.last().unwrap() != " " {
                    out.push(" ".into());
                }
            }
        }
        if cid_re(&t) {
            if (prev.is_none() || sep) && c != last {
                t = "•".into();
            } else {
                dropped = true;
                prev = Some(c);
                pend_space = false;
                continue;
            }
        }
        if let Some(c0) = t.chars().next() {
            if ('\u{fb00}'..='\u{fb06}').contains(&c0) {
                t = nfkc_str(&t);
            } else if ('\u{2e80}'..='\u{2fd5}').contains(&c0) && hc("pdfradical") {
                t = unradical(&t);
            }
        }
        out.push(t);
        prev = Some(c);
        pend_space = false;
    }
    let mut text = ctrl_sub(&out.concat());
    if dropped {
        text = pyre::sub(r"\(\s*\)|\[\s*\]", "", &text);
    }
    let text = strip(&pyre::sub(r" {2,}", " ", &text)).to_string();
    let mut fonts: Vec<(std::rc::Rc<str>, usize)> = vec![];
    for &c in &solid {
        let f = cx.c(c).font.clone();
        match fonts.iter_mut().find(|e| e.0 == f) {
            Some(e) => e.1 += 1,
            None => fonts.push((f, 1)),
        }
    }
    let mut bf = &fonts[0];
    for e in &fonts {
        if e.1 > bf.1 {
            bf = e;
        }
    }
    let wts: Vec<Num> = solid.iter().map(|&c| cx.c(c).weight_or(400)).collect();
    let weight = median_num(&wts, Num::I(400));
    let col = &cx.c(solid[solid.len() / 2]).col;
    let big0: Vec<usize> = solid.iter().copied().filter(|&c| cx.c(c).size >= size * 0.8).collect();
    let big = if big0.is_empty() { solid.clone() } else { big0 };
    let bbox = [
        solid.iter().map(|&c| cx.c(c).x0).fold(f64::INFINITY, pmin),
        big.iter().map(|&c| cx.c(c).top).fold(f64::INFINITY, pmin),
        solid.iter().map(|&c| cx.c(c).x1).fold(f64::NEG_INFINITY, pmax),
        big.iter().map(|&c| cx.c(c).bottom).fold(f64::NEG_INFINITY, pmax),
    ];
    let mix = sizes.iter().filter(|&&z| (z - size).abs() > 0.8).count() as f64 / sizes.len() as f64;
    Some(dd(vec![
        ("bbox", bbt(bbox)),
        ("text", st(&text)),
        ("size", fl(roundn(size, 2))),
        ("bold", V::Bool(weight.f() >= 600.0)),
        ("weight", weight.v()),
        ("font", st(&clean_font(&bf.0))),
        ("color", st(&color_str(col))),
        ("nchar", it(solid.len() as i64)),
        ("size_mix", fl(roundn(mix, 3))),
        ("_chars", idx_list(chars)),
        ("tsp", V::Bool(!cx.c(last).solid())),
    ]))
}
pub const STRAY_GAP: f64 = 0.02;
fn stray_on() -> bool {
    hc("pdfstrayspace")
}

pub fn resplit(cx: &Ctx, seg: &V, gap_em: f64) -> Vec<V> {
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
                if gap > gap_em * pmax(3.0, pmin(pc.size, ch.size)) {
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

pub fn row_segments(cx: &mut Ctx, row: &Row, split: bool) -> Vec<V> {
    let chars = &row.chars;
    let mut groups: Vec<Vec<usize>> = vec![vec![]];
    let mut prev: Option<usize> = None;
    let mut padded = false;
    let mut gaps: Vec<(f64, bool)> = vec![];
    let bullet = cfg().bullet.clone();
    for &c in chars {
        let ch = cx.c(c).clone();
        if !ch.solid() {
            padded = true;
        } else if let (Some(p), true) = (prev, split) {
            let pc = cx.c(p);
            let gap = ch.x0 - pc.x1;
            let sz = pmax(4.0, pmin(pc.size, ch.size));
            if (gap > SPLIT_GAP * sz && gap > 6.0) || (gap > TONE_GAP * sz && gap > 4.0 && tone_jump(pc, &ch) && bullet.contains(&*ch.text)) {
                groups.push(vec![]);
                gaps.push((gap / sz, padded));
            }
        }
        if ch.solid() {
            prev = Some(c);
            padded = false;
        }
        groups.last_mut().unwrap().push(c);
    }
    if groups.len() > 1 {
        let solid_n: Vec<usize> = groups.iter().map(|g| g.iter().filter(|&&x| cx.c(x).solid()).count()).collect();
        let mut merged: Vec<Vec<usize>> = vec![groups[0].clone()];
        let mut mn: Vec<usize> = vec![solid_n[0]];
        for k in 1..groups.len() {
            let (em, pad) = gaps[k - 1];
            if pad && *mn.last().unwrap() == 1 && solid_n[k] == 1 && em <= ORPHAN_GAP {
                let l = merged.len() - 1;
                merged[l].extend(groups[k].iter().copied());
                *mn.last_mut().unwrap() += 1;
            } else {
                merged.push(groups[k].clone());
                mn.push(solid_n[k]);
            }
        }
        groups = merged;
    }
    if groups.len() > 1 && hc("pdfcidbullet") {
        let g0: Vec<usize> = groups[0].iter().copied().filter(|&c| cx.c(c).solid()).collect();
        if g0.len() == 1 && cid_re(&cx.c(g0[0]).text) {
            let nxt: Vec<usize> = groups[1].iter().copied().filter(|&c| cx.c(c).solid()).collect();
            if !nxt.is_empty() {
                let d = cx.c(nxt[0]).x0 - cx.c(g0[0]).x1;
                if 0.0 <= d && d <= 4.0 * pmax(4.0, cx.c(g0[0]).size) && !cid_re(&cx.c(nxt[0]).text) {
                    let mut nc = cx.c(g0[0]).clone();
                    nc.text = std::rc::Rc::from("•");
                    let ni = cx.push(nc);
                    for x in groups[0].iter_mut() {
                        if *x == g0[0] {
                            *x = ni;
                        }
                    }
                }
            }
        }
    }
    groups.iter().filter_map(|g| make_seg(cx, g)).collect()
}
pub fn chars_to_segs(cx: &mut Ctx, chars: &[usize], split: bool) -> Vec<V> {
    let mut segs = vec![];
    for r in build_rows(cx, chars) {
        segs.extend(row_segments(cx, &r, split));
    }
    segs
}

const ROT_SPACE_GAP: f64 = 0.2;
const ROT_SPLIT_GAP: f64 = 1.2;
struct RItem {
    c: usize,
    em: f64,
    p: f64,
    t: f64,
    dir: (bool, bool),
    ax: bool,
    u: (f64, f64),
    tilt: f64,
    gap: f64,
    sp: bool,
}
fn rot_frame(c: &Ch) -> (f64, (f64, f64), (f64, f64)) {
    let (nrm, u, n);
    match &c.matrix {
        Some(m) if (m[0].abs() + m[1].abs()) > 0.0 => {
            let (a, b) = (m[0], m[1]);
            nrm = (a * a + b * b).powf(0.5);
            u = (a / nrm, -b / nrm);
            n = (b / nrm, a / nrm);
        }
        _ => {
            nrm = 0.0;
            u = (0.0, 1.0);
            n = (1.0, 0.0);
        }
    }
    let cross = if u.1.abs() >= u.0.abs() { c.x1 - c.x0 } else { c.bottom - c.top };
    (pmax(pmax(if nrm >= 3.0 { nrm } else { 0.0 }, cross), 1.0), u, n)
}
fn rot_extent(cx: &Ctx, it_: &RItem) -> f64 {
    let c = cx.c(it_.c);
    let u = it_.u;
    let (w, h) = (c.x1 - c.x0, c.bottom - c.top);
    let (ux, uy) = (u.0.abs(), u.1.abs());
    let ext = if uy >= ux { (h - it_.em * ux) / pmax(uy, 1e-3) } else { (w - it_.em * uy) / pmax(ux, 1e-3) };
    pmax(ext, 0.0)
}
fn rot_gap(cx: &Ctx, a: &RItem, b: &RItem) -> f64 {
    (b.p - a.p) - (rot_extent(cx, a) + rot_extent(cx, b)) / 2.0
}
pub fn rotated_segs(cx: &Ctx, chars: &[usize]) -> Vec<V> {
    if chars.is_empty() {
        return vec![];
    }
    let mut items: Vec<RItem> = vec![];
    for &ci in chars {
        let c = cx.c(ci);
        let (em, u, n) = rot_frame(c);
        let (cxm, cym) = ((c.x0 + c.x1) / 2.0, (c.top + c.bottom) / 2.0);
        let axf = u.1.abs() >= u.0.abs();
        items.push(RItem {
            c: ci,
            em,
            p: cxm * u.0 + cym * u.1,
            t: cxm * n.0 + cym * n.1,
            dir: if axf { (u.1 > 0.0, u.0 > 0.0) } else { (u.0 > 0.0, u.1 > 0.0) },
            ax: axf,
            u,
            tilt: if axf { u.0 / u.1 } else { u.1 / u.0 },
            gap: 0.0,
            sp: false,
        });
    }
    let mut ins: Vec<(bool, (bool, bool))> = vec![];
    for it_ in &items {
        let k = (it_.ax, it_.dir);
        if !ins.contains(&k) {
            ins.push(k);
        }
    }
    let keys = py_set_order(&ins);
    let mut lines: Vec<Vec<usize>> = vec![];
    for key in keys {
        let mut same: Vec<usize> = (0..items.len()).filter(|&i| (items[i].ax, items[i].dir) == key).collect();
        same.sort_by(|&a, &b| items[a].tilt.partial_cmp(&items[b].tilt).unwrap());
        let mut tg: Vec<Vec<usize>> = vec![vec![same[0]]];
        for &i in &same[1..] {
            if items[i].tilt - items[*tg.last().unwrap().last().unwrap()].tilt > 0.03 {
                tg.push(vec![]);
            }
            tg.last_mut().unwrap().push(i);
        }
        for mut grp in tg {
            grp.sort_by(|&a, &b| items[a].t.partial_cmp(&items[b].t).unwrap());
            let mut cur: Vec<usize> = vec![grp[0]];
            for &i in &grp[1..] {
                let tail = if cur.len() > 8 { &cur[cur.len() - 8..] } else { &cur[..] };
                let ems = median(&tail.iter().map(|&x| items[x].em).collect::<Vec<_>>(), 10.0);
                if items[i].t - items[*cur.last().unwrap()].t > 0.35 * ems {
                    lines.push(std::mem::take(&mut cur));
                }
                cur.push(i);
            }
            lines.push(cur);
        }
    }
    let mut outl: Vec<Vec<usize>> = vec![];
    for mut ln in lines {
        ln.sort_by(|&a, &b| items[a].p.partial_cmp(&items[b].p).unwrap());
        let mut cur: Vec<usize> = vec![ln[0]];
        for &i in &ln[1..] {
            let prev = *cur.last().unwrap();
            let ems = pmax(items[prev].em, items[i].em);
            let gap = rot_gap(cx, &items[prev], &items[i]);
            if gap > ROT_SPLIT_GAP * ems && gap > 6.0 {
                outl.push(std::mem::take(&mut cur));
            }
            items[i].gap = gap;
            items[i].sp = gap > ROT_SPACE_GAP * ems;
            cur.push(i);
        }
        outl.push(cur);
    }
    let mut segs = vec![];
    for cur in outl {
        let mut parts: Vec<String> = vec![];
        for &i in &cur {
            if items[i].sp && !parts.is_empty() {
                parts.push(" ".into());
            }
            parts.push(cx.c(items[i].c).text.to_string());
        }
        let mut text = ctrl_sub(&parts.concat());
        if text.chars().any(|ch| ('\u{fb00}'..='\u{fb06}').contains(&ch)) {
            text = nfkc_str(&text);
        }
        if text.chars().any(|ch| ('\u{2e80}'..='\u{2fd5}').contains(&ch)) && hc("pdfradical") {
            text = unradical(&text);
        }
        let text = split_ws(&text).join(" ");
        if text.is_empty() {
            continue;
        }
        let solid: Vec<&Ch> = cur.iter().map(|&i| cx.c(items[i].c)).collect();
        let bbox = [
            solid.iter().map(|c| c.x0).fold(f64::INFINITY, pmin),
            solid.iter().map(|c| c.top).fold(f64::INFINITY, pmin),
            solid.iter().map(|c| c.x1).fold(f64::NEG_INFINITY, pmax),
            solid.iter().map(|c| c.bottom).fold(f64::NEG_INFINITY, pmax),
        ];
        segs.push(dd(vec![
            ("bbox", bbt(bbox)),
            ("text", st(&text)),
            ("size", fl(roundn(median(&solid.iter().map(|c| c.size).collect::<Vec<_>>(), 10.0), 2))),
            ("bold", V::Bool(false)),
            ("weight", it(400)),
            ("font", st(&clean_font(&solid[0].font))),
            ("color", st("[0.0]")),
            ("nchar", it(solid.len() as i64)),
            ("rotated", V::Bool(true)),
        ]));
    }
    segs
}

fn tuple_hash(items: &[u64]) -> u64 {
    const P1: u64 = 11400714785074694791;
    const P2: u64 = 14029467366897019727;
    const P5: u64 = 2870177450012600261;
    let mut acc = P5;
    for &lane in items {
        acc = acc.wrapping_add(lane.wrapping_mul(P2));
        acc = acc.rotate_left(31);
        acc = acc.wrapping_mul(P1);
    }
    acc = acc.wrapping_add((items.len() as u64) ^ (P5 ^ 3527539));
    if acc == u64::MAX {
        return 1546275796;
    }
    acc
}
fn py_set_order(ins: &[(bool, (bool, bool))]) -> Vec<(bool, (bool, bool))> {
    if ins.len() >= 5 {
        panic!("rotated-set-resize");
    }
    let mask = 7usize;
    let mut table: [Option<usize>; 8] = [None; 8];
    for (n, k) in ins.iter().enumerate() {
        let inner = tuple_hash(&[k.1 .0 as u64, k.1 .1 as u64]);
        let h = tuple_hash(&[k.0 as u64, inner]);
        let mut perturb = h;
        let mut i = (h as usize) & mask;
        loop {
            if table[i].is_none() {
                table[i] = Some(n);
                break;
            }
            perturb >>= 5;
            i = (i.wrapping_mul(5).wrapping_add(1).wrapping_add(perturb as usize)) & mask;
        }
    }
    table.iter().filter_map(|x| x.map(|n| ins[n])).collect()
}

// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use super::doc_a::*;
use super::geom::*;
use super::h::*;
use super::pyre;
use super::st::*;
use std::collections::{BTreeSet, HashMap, HashSet};

pub const CLAUSE_KINDS: &[&str] = &["part", "chapter", "section", "subsec", "article"];
pub fn toc_title2(t: &str) -> bool {
    pyre::is_match_i(r"^\s*(?:약\s*관\s*)?(?:목\s*차|차\s*례|contents|table\s+of\s+contents)\s*$", t)
}
pub fn clause_num(t: &str) -> Option<(i64, char)> {
    let g = pyre::m_groups(r"^\s*제\s*(\d+)\s*([편장절관조])(?!\s*의)", t)?;
    Some((dec_int(g[1].as_ref().unwrap()), g[2].as_ref().unwrap().chars().next().unwrap()))
}
fn is_ck(info: &V) -> bool {
    nk_of(info).map_or(false, |k| CLAUSE_KINDS.contains(&k.as_str()))
}
fn walk_text(es: &[V], pno: i64, seq: &mut Vec<(i64, V)>) {
    for e in es {
        let t = e.st("type");
        if &*t == "box" {
            walk_text(&e.gl("kids"), pno, seq);
        } else if &*t == "text" {
            seq.push((pno, e.clone()));
        }
    }
}
const KIND_ORDER: &str = "편장절관조";
fn kord(c: char) -> usize {
    KIND_ORDER.chars().position(|x| x == c).unwrap()
}

pub fn part_titles(laid: &[(V, V, V)], cands: &mut Cands) {
    let heads: HashMap<usize, V> = cands.iter().map(|c| (pid(&c.0), c.1.clone())).collect();
    let mut seq: Vec<(i64, V)> = vec![];
    for (pg, elems, _) in laid {
        let pno = match pg.g("pno") { V::Int(i) => i, _ => panic!() };
        walk_text(&elems.seq(), pno, &mut seq);
    }
    let cidx: HashMap<usize, usize> = cands.iter().enumerate().map(|(i, c)| (pid(&c.0), i)).collect();
    let txt: Vec<String> = seq.iter().map(|(_, e)| strip(&lines_join(e)).to_string()).collect();
    let mut skip: HashSet<usize> = HashSet::new();
    for k in 0..txt.len() {
        if toc_title2(&txt[k]) {
            for j in k + 1..seq.len() {
                if seq[j].0 != seq[k].0 || clen(&txt[j]) >= 40 {
                    break;
                }
                if let Some(h) = heads.get(&pid(&seq[j].1)) {
                    if is_ck(h) {
                        if j + 1 < seq.len() && seq[j + 1].0 == seq[j].0 && clen(&txt[j + 1]) >= 40 && !heads.contains_key(&pid(&seq[j + 1].1)) {
                            break;
                        }
                        skip.insert(pid(&seq[j].1));
                    }
                }
            }
        }
    }
    let is_clause = |k: usize| -> bool { heads.get(&pid(&seq[k].1)).map_or(false, |h| !skip.contains(&pid(&seq[k].1)) && is_ck(h)) };
    let mut last: HashMap<char, i64> = HashMap::new();
    let mut starts: Vec<(usize, bool)> = vec![];
    for k in 0..seq.len() {
        if !is_clause(k) {
            continue;
        }
        let Some((n, kd)) = clause_num(&txt[k]) else { continue };
        let lk = *last.get(&kd).unwrap_or(&0);
        if starts.is_empty() || (n == 1 && lk >= 1) || n < lk {
            starts.push((k, n == 1));
        }
        last.insert(kd, n);
    }
    if starts.len() < 2 {
        return;
    }
    let mut parts: Vec<(Vec<usize>, Vec<usize>, usize)> = vec![];
    for &(k, one) in &starts {
        let mut chain: Vec<usize> = vec![];
        let mut toc: Vec<usize> = vec![];
        let mut j: i64 = k as i64 - 1;
        let mk0 = clause_num(&txt[k]);
        let mut need: i64 = if mk0.is_some() && !one { mk0.unwrap().0 - 1 } else { 0 };
        while j >= 0 {
            let ju = j as usize;
            let (pj, ej) = (&seq[ju].0, &seq[ju].1);
            if seq[k].0 - pj > (if need != 0 { 8 } else { 3 }) {
                break;
            }
            if skip.contains(&pid(ej)) {
            } else if heads.contains_key(&pid(ej)) {
                if is_clause(ju) {
                    let (mj, mk) = (clause_num(&txt[ju]), clause_num(&txt[k]));
                    if let (Some(mj), Some(mk)) = (mj, mk) {
                        if mj.1 != mk.1 && mj.0 == 1 && kord(mj.1) < kord(mk.1) {
                            j -= 1;
                            continue;
                        }
                    }
                    break;
                }
                if toc_title2(&txt[ju]) { toc.push(ju) } else { chain.push(ju) }
            } else if need != 0 {
                if let Some(mm) = clause_num(&txt[ju]) {
                    if mm.1 == mk0.unwrap().1 && mm.0 == need {
                        need -= 1;
                    }
                }
            } else if clen(&txt[ju]) >= 40 {
                break;
            }
            j -= 1;
        }
        if need != 0 {
            chain = vec![];
            toc = vec![];
        }
        chain.reverse();
        if !chain.is_empty() && (one || !toc.is_empty() || chain.iter().any(|&j| pyre::is_search_i(r"(?:특약|약관|부록|별첨|별표|규정|규약|appendix|annex|rider|terms)", &txt[j]))) {
            if !parts.iter().any(|c| c.0[0] == chain[0]) {
                parts.push((chain, toc, k));
            }
        }
    }
    if parts.len() < 2 {
        return;
    }
    let pinfo = |j: usize| -> V { heads[&pid(&seq[j].1)].clone() };
    let mut doc_title: Option<usize> = None;
    let first_chain = parts[0].0.clone();
    let firstpos = (0..seq.len()).find(|&k| is_clause(k));
    {
        let mut keys: HashSet<String> = HashSet::new();
        let mut dist: Vec<usize> = vec![];
        for &j in &first_chain {
            let kk = olkey(&txt[j]);
            if keys.insert(kk) {
                dist.push(j);
            }
        }
        let others: Vec<(Vec<usize>, Vec<usize>, usize)> = parts[1..].to_vec();
        if dist.len() == 2 && (lvl(&pinfo(dist[0])) < lvl(&pinfo(dist[1])) || (pyre::is_search_i(r"(?:특약|약관|부록|별첨|별표|규정|규약|appendix|annex|rider|terms)", &txt[dist[1]]) && pinfo(dist[0]).f("size") >= pinfo(dist[1]).f("size") * 1.1)) {
            doc_title = Some(dist[0]);
            parts[0] = (dist[1..].to_vec(), parts[0].1.clone(), parts[0].2);
        } else if dist.len() == 1
            && Some(parts[0].2) == firstpos
            && others.len() >= 2
            && lvl(&pinfo(dist[0])) < others.iter().map(|c| lvl(&pinfo(c.0[0]))).min().unwrap()
            && pinfo(dist[0]).f("size") >= 1.1 * median(&others.iter().map(|c| pinfo(c.0[0]).f("size")).collect::<Vec<_>>(), 0.0)
        {
            doc_title = Some(dist[0]);
            parts = others;
        }
    }
    let mut ok_parts = vec![];
    for (chain, toc, k) in &parts {
        let ci = pinfo(*k);
        for (n_, &j) in chain.iter().enumerate() {
            let pj = pinfo(j);
            if lvl(&pj) < lvl(&ci) || pj.f("size") >= 1.15 * ci.f("size") {
                ok_parts.push((chain[n_..].to_vec(), toc.clone(), *k));
                break;
            }
        }
    }
    parts = ok_parts;
    if parts.len() < 2 {
        return;
    }
    let titles: Vec<usize> = parts.iter().map(|c| c.0[0]).collect();
    let tidx: Vec<usize> = titles.iter().map(|&t| cidx[&pid(&seq[t].1)]).collect();
    let mut ends: Vec<usize> = vec![];
    for (n_, _) in parts.iter().enumerate() {
        if n_ + 1 >= parts.len() {
            ends.push(cands.len());
        } else {
            let nxt = &parts[n_ + 1];
            ends.push(nxt.0.iter().chain(nxt.1.iter()).map(|&j| cidx[&pid(&seq[j].1)]).min().unwrap());
        }
    }
    let own0: Vec<i64> = tidx.iter().map(|&t| lvl(&cands[t].1)).collect();
    for (i, &t) in tidx.iter().enumerate() {
        let tkey = olkey(&txt[titles[i]]);
        for q in t + 1..ends[i] {
            let ci = &cands[q];
            let tx = lines_join(&ci.0);
            if !is_ck(&ci.1) && lvl(&ci.1) <= own0[i] && olkey(&tx) != tkey && !toc_title2(&tx) && !skip.contains(&pid(&ci.0)) {
                ends[i] = q;
                break;
            }
        }
    }
    let mut own: Vec<i64> = vec![];
    let mut cmin: Vec<Option<i64>> = vec![];
    for (i, &t) in tidx.iter().enumerate() {
        own.push(lvl(&cands[t].1));
        let cl: Vec<i64> = (t + 1..ends[i]).filter(|&q| is_ck(&cands[q].1) && !skip.contains(&pid(&cands[q].0))).map(|q| lvl(&cands[q].1)).collect();
        cmin.push(cl.iter().min().copied());
    }
    let keep: Vec<usize> = (0..cmin.len()).filter(|&i| cmin[i].is_some()).collect();
    if keep.len() < 2 {
        return;
    }
    let pick = |v: &Vec<usize>| -> Vec<usize> { keep.iter().map(|&i| v[i]).collect() };
    let titles = pick(&titles);
    let tidx = pick(&tidx);
    let ends = pick(&ends);
    let own: Vec<i64> = keep.iter().map(|&i| own[i]).collect();
    let cmin: Vec<i64> = keep.iter().map(|&i| cmin[i].unwrap()).collect();
    let fine: Vec<i64> = own.iter().zip(cmin.iter()).filter(|(o, c)| o < c).map(|(o, _)| *o).collect();
    let mut ref_: Option<i64> = None;
    if !fine.is_empty() {
        let mut cnt: Vec<(i64, i64)> = vec![];
        for &f in &fine {
            if let Some(e) = cnt.iter_mut().find(|e| e.0 == f) { e.1 += 1 } else { cnt.push((f, 1)) }
        }
        let top = cnt.iter().map(|e| e.1).max().unwrap();
        ref_ = Some(cnt.iter().filter(|e| e.1 == top).map(|e| e.0).min().unwrap());
    }
    let mut fin: Vec<i64> = own
        .iter()
        .zip(cmin.iter())
        .map(|(&o, &c)| if o < c { o } else { std::cmp::max(1, match ref_ { Some(r) if r != 0 => std::cmp::min(c - 1, r), _ => c - 1 }) })
        .collect();
    if let Some(dt) = doc_title {
        let d = lvl(&cands[cidx[&pid(&seq[dt].1)]].1);
        fin = fin.iter().zip(own.iter()).map(|(&f, &o)| if o > d { std::cmp::max(f, d + 1) } else { o }).collect();
    }
    let fin: Vec<i64> = fin.iter().map(|&f| std::cmp::min(f, 5)).collect();
    for (i, &t) in tidx.iter().enumerate() {
        let span: Vec<usize> = (t + 1..ends[i]).collect();
        if span.is_empty() {
            continue;
        }
        let tkey = olkey(&txt[titles[i]]);
        let rest: Vec<usize> = span.iter().copied().filter(|&q| !is_ck(&cands[q].1) && olkey(&lines_join(&cands[q].0)) == tkey && lvl(&cands[q].1) <= cmin[i] + 1 && q - t <= 6).collect();
        let toch: Vec<usize> = span.iter().copied().filter(|&q| !is_ck(&cands[q].1) && toc_title2(&lines_join(&cands[q].0))).collect();
        let req = fin[i] + 1 + if !rest.is_empty() { 1 } else { 0 };
        let mut delta = 0;
        if cmin[i] < req {
            delta = req - cmin[i];
        } else if fin[i] < own[i] && cmin[i] > req {
            delta = req - cmin[i];
        }
        let lv: Vec<i64> = span.iter().filter(|&&q| !skip.contains(&pid(&cands[q].0))).map(|&q| lvl(&cands[q].1)).collect();
        if delta > 0 && lv.iter().max().expect("max() of empty") + delta > 6 {
            delta = std::cmp::max(0, 6 - lv.iter().max().unwrap());
        }
        let special: BTreeSet<usize> = rest.iter().chain(toch.iter()).copied().collect();
        for &q in &span {
            if special.contains(&q) || skip.contains(&pid(&cands[q].0)) {
                continue;
            }
            set_lvl(&cands[q].1, std::cmp::min(6, std::cmp::max(1, lvl(&cands[q].1) + delta)));
        }
        for &q in &rest {
            set_lvl(&cands[q].1, fin[i] + 1);
        }
        for &q in &toch {
            if !rest.contains(&q) {
                set_lvl(&cands[q].1, std::cmp::max(lvl(&cands[q].1), fin[i] + 1));
            }
        }
        set_lvl(&cands[t].1, fin[i]);
    }
}

fn first_ord(t: &str) -> bool {
    pyre::is_match(r"^\s*(?:1[.)]\s|\(1\)\s?|Ⅰ[.\s]|가[.)]\s|\(?가\)\s)", t)
}
fn opens_after_content(cands: &Cands, i: usize) -> bool {
    let lv = lvl(&cands[i].1);
    if lv == 1 {
        return true;
    }
    let mut j = i as i64 - 1;
    while j >= 0 && lvl(&cands[j as usize].1) == lv && nk_of(&cands[j as usize].1).is_none() {
        if toc_title2(&lines_join(&cands[j as usize].0)) {
            return true;
        }
        j -= 1;
    }
    j >= 0 && lvl(&cands[j as usize].1) >= lv
}
pub fn inverted_titles(cands: &mut Cands) {
    let n = cands.len();
    let mut hits = vec![];
    for i in 0..n.saturating_sub(1) {
        let (info, info2) = (&cands[i].1, &cands[i + 1].1);
        let nk2 = nk_of(info2);
        if nk_of(info).is_some() || !nk2.as_deref().map_or(false, |k| ["part", "chapter", "section", "subsec"].contains(&k)) || lvl(info2) >= lvl(info) || lvl(info2) < 2 {
            continue;
        }
        let t1 = lines_join(&cands[i].0);
        let t2 = lines_join(&cands[i + 1].0);
        let Some(m) = clause_num(&t2) else { continue };
        if m.0 != 1 || clen(&t1) > 80 || toc_title2(&t1) || is_caption_text(&t1) || toc_re(&t1) {
            continue;
        }
        hits.push(i);
    }
    if hits.len() < 3 {
        return;
    }
    for i in hits {
        set_lvl(&cands[i].1, lvl(&cands[i + 1].1) - 1);
    }
}
pub fn run_parents(cands: &mut Cands) {
    let n = cands.len();
    let mut hits = vec![];
    for i in 0..n.saturating_sub(1) {
        let (info, info2) = (&cands[i].1, &cands[i + 1].1);
        if nk_of(info).is_some() || !is_ck(info2) || lvl(info2) != lvl(info) || lvl(info) >= 6 {
            continue;
        }
        let t1 = lines_join(&cands[i].0);
        let t2 = lines_join(&cands[i + 1].0);
        let Some(m) = clause_num(&t2) else { continue };
        if m.0 != 1 || clen(&t1) > 80 || toc_title2(&t1) || is_caption_text(&t1) || toc_re(&t1) {
            continue;
        }
        hits.push(i);
    }
    if hits.len() < 3 {
        return;
    }
    for i in hits {
        let l0 = lvl(&cands[i].1);
        let mut j = i + 1;
        while j < n {
            let ij = &cands[j].1;
            if lvl(ij) > l0 || (lvl(ij) == l0 && is_ck(ij)) {
                j += 1;
            } else {
                break;
            }
        }
        let span: Vec<V> = (i + 1..j).map(|q| cands[q].1.clone()).collect();
        if !span.is_empty() && span.iter().map(lvl).max().unwrap() < 6 {
            for x in &span {
                set_lvl(x, lvl(x) + 1);
            }
        }
    }
}
pub fn title_runs(cands: &mut Cands) {
    let n = cands.len();
    let mut i = 0;
    while n > 0 && i < n - 1 {
        let (e, info) = (&cands[i].0, &cands[i].1);
        let (e2, info2) = (&cands[i + 1].0, &cands[i + 1].1);
        let t2 = lines_join(e2);
        let t1 = lines_join(e);
        let nk2 = nk_of(info2);
        if nk_of(info).is_none()
            && nk2.as_deref().map_or(false, |k| ["d1", "roman", "han", "dpar", "pnum", "phan"].contains(&k))
            && lvl(info2) == lvl(info)
            && lvl(info) < 6
            && first_ord(&t2)
            && !toc_title2(&t1)
            && !is_caption_text(&t1)
            && opens_after_content(cands, i)
        {
            let l0 = lvl(info);
            let nk = nk2.unwrap();
            let mut j = i + 1;
            while j < n {
                let ij = &cands[j].1;
                if lvl(ij) > l0 || (lvl(ij) == l0 && nk_of(ij).as_deref() == Some(nk.as_str())) {
                    j += 1;
                } else {
                    break;
                }
            }
            let span: Vec<V> = (i + 1..j).map(|q| cands[q].1.clone()).collect();
            if span.iter().map(lvl).max().expect("max empty") < 6 {
                for x in &span {
                    set_lvl(x, lvl(x) + 1);
                }
            }
            i = j;
            continue;
        }
        i += 1;
    }
}

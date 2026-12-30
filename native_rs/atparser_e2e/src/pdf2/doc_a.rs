// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use super::geom::*;
use super::h::*;
use super::lex::*;
use super::pyre;
use super::st;
use std::collections::{BTreeSet, HashMap};

pub type Chrome = HashMap<i64, BTreeSet<usize>>;

pub fn sent_end(t: &str) -> bool {
    pyre::is_search(r"(다|요|음|함|임|니다|습니다)\s*[.。]\s*$|[.。]\s*$", t)
}
pub fn toc_re(t: &str) -> bool {
    pyre::is_search(r"(\.{3,}|·{3,}|…{2,}|_{3,}|-{4,})\s*\d+\s*$|\s{3,}\d+\s*$", t)
}
pub fn clause_head(t: &str) -> bool {
    pyre::is_match(r"^\s*제\s*\d+\s*조(의\s*\d+)?(\s|[(\[【<「]|$)", t)
}
pub fn pua_match0(t: &str) -> bool {
    t.chars().next().map_or(false, is_pua)
}
pub fn plain_bullet0(t: &str) -> bool {
    t.chars().next().map_or(false, |c| "-–•·∙".contains(c))
}

fn pno_of(pg: &V) -> i64 {
    match pg.g("pno") {
        V::Int(i) => i,
        _ => panic!("pno"),
    }
}

pub fn edge_rows(pg: &V) -> (BTreeSet<usize>, BTreeSet<usize>) {
    let segs = pg.gl("segs");
    let mut top = BTreeSet::new();
    let mut bot = BTreeSet::new();
    if segs.len() < 3 {
        return (top, bot);
    }
    let bbs: Vec<Bb> = segs.iter().map(|s| s.bx("bbox")).collect();
    for side in 0..2 {
        let key = |i: usize| if side == 0 { bbs[i][1] } else { -bbs[i][3] };
        let order = argsort_f(segs.len(), key);
        let f = bbs[order[0]];
        let row: Vec<usize> = order.iter().copied().filter(|&i| bbs[i][1] < f[3] && bbs[i][3] > f[1]).collect();
        let rest: Vec<usize> = order.iter().copied().filter(|i| !row.contains(i)).collect();
        if rest.is_empty() {
            continue;
        }
        let sz = row.iter().map(|&i| segs[i].f("size")).fold(f64::NEG_INFINITY, pmax);
        let gap = if side == 0 {
            rest.iter().map(|&i| bbs[i][1]).fold(f64::INFINITY, pmin) - row.iter().map(|&i| bbs[i][3]).fold(f64::NEG_INFINITY, pmax)
        } else {
            row.iter().map(|&i| bbs[i][1]).fold(f64::INFINITY, pmin) - rest.iter().map(|&i| bbs[i][3]).fold(f64::NEG_INFINITY, pmax)
        };
        if gap >= 1.2 * sz {
            if side == 0 { top = row.into_iter().collect() } else { bot = row.into_iter().collect() }
        }
    }
    (top, bot)
}

pub fn consecutive(pnos: &[i64], max_gap: i64) -> bool {
    let (mut run, mut best) = (1, 1);
    for w in pnos.windows(2) {
        run = if w[1] - w[0] <= max_gap { run + 1 } else { 1 };
        best = std::cmp::max(best, run);
    }
    best >= 3
}

struct Occ {
    pno: i64,
    cy: f64,
    i: usize,
    text: String,
}

fn short_doc_chrome(pages: &[V], chrome: &mut Chrome) {
    let mut w: std::collections::BTreeMap<i64, i64> = Default::default();
    for pg in pages {
        let h = pg.f("h");
        for s in pg.gl("segs") {
            let b = s.bx("bbox");
            let cy = (b[1] + b[3]) / 2.0;
            if 0.11 * h <= cy && cy <= 0.89 * h {
                *w.entry(round0(s.f("size") * 2.0)).or_insert(0) += s.f("nchar") as i64;
            }
        }
    }
    if w.is_empty() {
        return;
    }
    let tot: i64 = w.values().sum();
    let (mut acc, mut body) = (0, 10.0);
    for (k, v) in &w {
        acc += v;
        if acc * 2 >= tot {
            body = *k as f64 / 2.0;
            break;
        }
    }
    for pg in pages {
        let h = pg.f("h");
        let pno = pno_of(pg);
        let segs = pg.gl("segs");
        let (etop, ebot) = edge_rows(pg);
        for (side, edge) in [(0, etop), (1, ebot)] {
            for i in edge {
                let s = &segs[i];
                let b = s.bx("bbox");
                let raw = s.st("text");
                let t = strip(&raw);
                if t.is_empty() || clen(t) > 60 || (if side == 0 { b[3] > 0.09 * h } else { b[1] < 0.91 * h }) {
                    continue;
                }
                let sz = s.f("size");
                let m = pyre::get(r"(?:^|[\s|·/–-])(?:page|p\.)?\s*(\d{1,3})(?:\s*(?:/|of)\s*\d{1,3})?\s*(?:쪽|페이지|면|页|頁|ページ)?\s*[-–]?\s*$", true)
                    .search_from(&pyre::chars(t), 0)
                    .and_then(|c| c.group(1))
                    .map(|g| super::st::dec_int(&g));
                if side == 1 && m == Some(pno) && sz <= body + 0.5 {
                    chrome.entry(pno).or_default().insert(i);
                } else if sz <= 0.88 * body
                    && s.get("note").is_none()
                    && !(pyre::is_search_i(r"^\s*[\[<(【〔■□]|별지|서식|별표|양식|^\s*(?:form|annex|appendix|attachment|schedule)\b", t) || sent_end(t) || list_marker(t).is_some() || numbering_kind(t).is_some())
                {
                    chrome.entry(pno).or_default().insert(i);
                }
            }
        }
    }
}
pub fn detect_chrome(pages: &[V]) -> Chrome {
    let n = pages.len();
    let mut cands: Vec<((u8, String), Vec<Occ>)> = vec![];
    let mut cidx: HashMap<(u8, String), usize> = HashMap::new();
    let mut per_page: HashMap<i64, Vec<usize>> = HashMap::new();
    let mut ext: BTreeSet<(i64, usize)> = BTreeSet::new();
    let mut side_ids: BTreeSet<(i64, usize)> = BTreeSet::new();
    let mut glued: BTreeSet<(i64, usize)> = BTreeSet::new();
    for pg in pages {
        let (h, w) = (pg.f("h"), pg.f("w"));
        let pno = pno_of(pg);
        let segs = pg.gl("segs");
        let (etop, ebot) = edge_rows(pg);
        let mut ids = vec![];
        for (i, s) in segs.iter().enumerate() {
            let b = s.bx("bbox");
            let (cy, cx) = ((b[1] + b[3]) / 2.0, (b[0] + b[2]) / 2.0);
            let band: Option<u8>;
            if cy < 0.11 * h {
                band = Some(0)
            } else if cy > 0.89 * h {
                band = Some(1)
            } else if cy < 0.25 * h && etop.contains(&i) {
                band = Some(0);
                ext.insert((pno, i));
            } else if cy > 0.75 * h && ebot.contains(&i) {
                band = Some(1);
                ext.insert((pno, i));
            } else if cx < 0.12 * w || cx > 0.88 * w {
                band = Some(2)
            } else {
                band = None
            }
            let text = s.st("text");
            let Some(band) = band else { continue };
            if clen(&text) > 120 {
                continue;
            }
            if band == 2 && segs.iter().any(|o| {
                let ob = o.bx("bbox");
                !o.ptr_eq(s) && (ob[1] + ob[3]) / 2.0 > b[1] && (ob[1] + ob[3]) / 2.0 < b[3]
            }) {
                continue;
            }
            ids.push(i);
            if band == 2 {
                side_ids.insert((pno, i));
            } else if hc("pdfchromebody") && !(if band == 0 { &etop } else { &ebot }).contains(&i) && clause_head(&text) && !toc_re(&text) {
                glued.insert((pno, i));
            }
            let k = (band, norm_sig(&text));
            let ix = *cidx.entry(k.clone()).or_insert_with(|| {
                cands.push((k.clone(), vec![]));
                cands.len() - 1
            });
            cands[ix].1.push(Occ { pno, cy, i, text: text.to_string() });
        }
        per_page.insert(pno, ids);
    }
    let mut chrome: Chrome = HashMap::new();
    let min_rep = if n >= 6 { std::cmp::max(3, (0.2 * n as f64) as usize) } else { std::cmp::max(2, n) };
    let seg_of: HashMap<i64, Vec<V>> = pages.iter().map(|p| (pno_of(p), p.gl("segs"))).collect();
    let sig_pages: HashMap<(u8, String), usize> = cands.iter().map(|(k, v)| (k.clone(), v.iter().map(|o| o.pno).collect::<BTreeSet<_>>().len())).collect();
    let row_mates_repeat = |pno: i64, i: usize| -> bool {
        let sg = &seg_of[&pno];
        let b = sg[i].bx("bbox");
        if b[2] - b[0] <= b[3] - b[1] {
            return true;
        }
        for (j, o) in sg.iter().enumerate() {
            if j == i {
                continue;
            }
            let ob = o.bx("bbox");
            let cyo = (ob[1] + ob[3]) / 2.0;
            if b[1] < cyo && cyo < b[3] {
                let sig = norm_sig(&o.st("text"));
                let mut found = false;
                for band in 0..3u8 {
                    if *sig_pages.get(&(band, sig.clone())).unwrap_or(&0) >= 3 {
                        found = true;
                        break;
                    }
                }
                if !found {
                    return false;
                }
            }
        }
        true
    };
    let same_label = |occ: &[&Occ]| -> bool {
        let nums: Vec<(i64, Vec<String>)> = occ.iter().map(|o| (o.pno, pyre::findall(r"\d+", &o.text))).collect();
        !occ[0].text.chars().any(isalpha) || nums.iter().all(|x| x.1 == nums[0].1) || nums.iter().all(|x| x.1.contains(&x.0.to_string()))
    };
    for ((band, sig), occ) in &cands {
        if sig.is_empty() {
            continue;
        }
        let mut ys: Vec<f64> = occ.iter().map(|o| o.cy).collect();
        ys.sort_by(|a, b| a.partial_cmp(b).unwrap());
        let mut best: Vec<&Occ> = vec![];
        let mut best_n = 0;
        for y in ys {
            let grp: Vec<&Occ> = occ.iter().filter(|o| (o.cy - y).abs() <= 4.0).collect();
            let gn = grp.iter().map(|o| o.pno).collect::<BTreeSet<_>>().len();
            if gn > best_n {
                best = grp;
                best_n = gn;
            }
        }
        let npg = best_n;
        if npg >= min_rep || ((3..=5).contains(&n) && npg + 1 == n && best.iter().map(|o| o.pno).min() == Some(2) && hc("pdfchrome2") && same_label(&best) && best.iter().all(|o| row_mates_repeat(o.pno, o.i))) {
            for o in &best {
                if glued.contains(&(o.pno, o.i)) {
                    continue;
                }
                chrome.entry(o.pno).or_default().insert(o.i);
            }
        } else if n >= 6
            && npg >= 3
            && clen(sig) <= 60
            && !sent_end(&occ[0].text)
            && list_marker(&occ[0].text).is_none()
            && consecutive(&best.iter().map(|o| o.pno).collect::<BTreeSet<_>>().into_iter().collect::<Vec<_>>(), 2)
            && best.iter().all(|o| row_mates_repeat(o.pno, o.i))
        {
            let first = best.iter().map(|o| o.pno).min().unwrap();
            let mut sz: Vec<(i64, f64)> = vec![];
            for o in &best {
                let v = seg_of[&o.pno][o.i].f("size");
                if let Some(e) = sz.iter_mut().find(|e| e.0 == o.pno) {
                    e.1 = v;
                } else {
                    sz.push((o.pno, v));
                }
            }
            let mut later: Vec<f64> = sz.iter().filter(|(p, _)| *p != first).map(|(_, v)| *v).collect();
            later.sort_by(|a, b| a.partial_cmp(b).unwrap());
            let med = later[later.len() / 2];
            let firstsz = sz.iter().find(|e| e.0 == first).unwrap().1;
            let keep_first = firstsz > 1.15 * med || *band == 2;
            for o in &best {
                if o.pno != first || !keep_first {
                    chrome.entry(o.pno).or_default().insert(o.i);
                }
            }
        }
    }
    let mut slots: HashMap<(i64, i64, i64, i64), BTreeSet<i64>> = HashMap::new();
    for pg in pages {
        let pno = pno_of(pg);
        if let Some(set) = chrome.get(&pno) {
            let segs = pg.gl("segs");
            for &i in set {
                let s_ = &segs[i];
                if !strip(&s_.st("text")).is_empty() && !pagenum_match(&s_.st("text")) {
                    let b = s_.bx("bbox");
                    let cy = (b[1] + b[3]) / 2.0;
                    for edge in [0usize, 2] {
                        slots.entry((round0(cy / 2.0), round0(s_.f("size") * 2.0), edge as i64, round0(b[edge]))).or_default().insert(pno);
                    }
                }
            }
        }
    }
    for pg in pages {
        let pno = pno_of(pg);
        let segs = pg.gl("segs");
        for &i in &per_page[&pno] {
            let s_ = &segs[i];
            let text = s_.st("text");
            if chrome.get(&pno).map_or(false, |c| c.contains(&i)) || clen(&text) > 60 || sent_end(&text) {
                continue;
            }
            let b = s_.bx("bbox");
            let cy = (b[1] + b[3]) / 2.0;
            for edge in [0usize, 2] {
                for dy in [-1i64, 0, 1] {
                    let k = (round0(cy / 2.0) + dy, round0(s_.f("size") * 2.0), edge as i64, round0(b[edge]));
                    if slots.get(&k).map_or(0, |s| s.len()) >= min_rep {
                        chrome.entry(pno).or_default().insert(i);
                    }
                }
            }
        }
    }
    if n >= 3 {
        let mut vslots: Vec<((u8, i64, i64, u8, i64), Vec<(i64, usize)>)> = vec![];
        let mut vidx: HashMap<(u8, i64, i64, u8, i64), usize> = HashMap::new();
        let mut body_sz: Option<f64> = None;
        if hc("pdfvarytitle") {
            let mut w: Vec<(f64, i64)> = vec![];
            for pg in pages {
                let h = pg.f("h");
                for s_ in pg.gl("segs") {
                    let b = s_.bx("bbox");
                    let cy = (b[1] + b[3]) / 2.0;
                    if 0.11 * h <= cy && cy <= 0.89 * h {
                        let k = round0(s_.f("size") * 2.0) as f64 / 2.0;
                        let nc = match s_.g("nchar") { V::Int(i) => i, _ => panic!() };
                        if let Some(e) = w.iter_mut().find(|e| e.0 == k) { e.1 += nc } else { w.push((k, nc)) }
                    }
                }
            }
            if !w.is_empty() {
                let tot: i64 = w.iter().map(|e| e.1).sum();
                let mut acc = 0;
                let mut ks: Vec<(f64, i64)> = w.clone();
                ks.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());
                for (k, c) in ks {
                    acc += c;
                    if acc * 2 >= tot {
                        body_sz = Some(k);
                        break;
                    }
                }
            }
        }
        let sq = |t: &str| pyre::sub(r"\s+", "", t);
        let mut label: HashMap<String, usize> = HashMap::new();
        if hc("pdfchrome2") {
            for pg in pages {
                for s_ in pg.gl("segs") {
                    let t = s_.st("text");
                    if clen(&t) <= 40 && pyre::is_match_i(r"^\s*[\[<【]?\s*(?:붙\s*임|별\s*첨|첨\s*부|참\s*고|부\s*록|별\s*지|annex|appendix|attachment|enclosure|exhibit)\s*(?:\d{1,2}|[A-Z])\s*[\]>】.]?\s*$", &t) {
                        *label.entry(sq(&t)).or_insert(0) += 1;
                    }
                }
            }
        }
        for pg in pages {
            let h = pg.f("h");
            let pno = pno_of(pg);
            let (etop, ebot) = edge_rows(pg);
            let segs = pg.gl("segs");
            for &i in &per_page[&pno] {
                let s_ = &segs[i];
                if !label.is_empty() && label.get(&sq(&s_.st("text"))) == Some(&1) {
                    continue;
                }
                let b = s_.bx("bbox");
                let cy = (b[1] + b[3]) / 2.0;
                let side = if cy < 0.11 * h { Some(0u8) } else if cy > 0.89 * h { Some(1u8) } else { None };
                let Some(side) = side else { continue };
                if chrome.get(&pno).map_or(false, |c| c.contains(&i)) {
                    continue;
                }
                if !(if side == 0 { &etop } else { &ebot }).contains(&i)
                    && !(side == 0 && body_sz.map_or(false, |z| z != 0.0 && s_.f("size") <= 0.88 * z) && hc("pdfrunhead") && !segs.iter().any(|o| o.bx("bbox")[1] < b[1] - 1.0)) {
                    continue;
                }
                let t = strip(&s_.st("text")).to_string();
                if t.is_empty() || clen(&t) > 60 || sent_end(&t) {
                    continue;
                }
                if let Some(bs) = body_sz {
                    if bs != 0.0 && side == 0 && s_.f("size") >= 1.3 * bs {
                        continue;
                    }
                }
                for (anchor, x) in [(0u8, b[0]), (1u8, b[2]), (2u8, (b[0] + b[2]) / 2.0)] {
                    let k = (side, round0(cy / 2.0), round0(s_.f("size") * 2.0), anchor, round0(x / 2.0));
                    let ix = *vidx.entry(k).or_insert_with(|| {
                        vslots.push((k, vec![]));
                        vslots.len() - 1
                    });
                    vslots[ix].1.push((pno, i));
                }
            }
        }
        let need = std::cmp::max(3, (n + 1) / 2);
        for (_k, occ) in &vslots {
            let pn: BTreeSet<i64> = occ.iter().map(|o| o.0).collect();
            if pn.len() >= need {
                for &(p, i) in occ {
                    chrome.entry(p).or_default().insert(i);
                }
            }
        }
    }
    let mut ext_nums: Vec<(i64, usize, f64)> = vec![];
    let tnum = hc("pdftitlenum");
    let title_end = |pg: &V, segs: &[V], s: &V| -> bool {
        let big = match pg.get("body_size") { Some(v) if v.truthy() => num(&v), _ => 10.0 };
        let (b, sz) = (s.bx("bbox"), s.f("size"));
        sz >= 1.15 * big && segs.iter().any(|o| {
            let q = o.bx("bbox");
            !o.ptr_eq(s) && (o.f("size") - sz).abs() <= 0.5 && -1.0 <= b[1] - q[3] && b[1] - q[3] <= 0.9 * sz && q[2] - q[0] >= 6.0 * sz && ((q[0] - b[0]).abs() <= 3.0 || (q[0] + q[2] - b[0] - b[2]).abs() <= 6.0)
        })
    };
    for pg in pages {
        let pno = pno_of(pg);
        let segs = pg.gl("segs");
        for &i in &per_page[&pno] {
            let t = segs[i].st("text");
            if pagenum_match(&t) && clen(&t) <= 15 && !(tnum && title_end(pg, &segs, &segs[i])) {
                if ext.contains(&(pno, i)) {
                    let b = segs[i].bx("bbox");
                    ext_nums.push((pno, i, (b[1] + b[3]) / 2.0));
                } else {
                    chrome.entry(pno).or_default().insert(i);
                }
            }
        }
    }
    for &(p0, i0, y0) in &ext_nums {
        if ext_nums.iter().filter(|e| (e.2 - y0).abs() <= 4.0).map(|e| e.0).collect::<BTreeSet<_>>().len() >= min_rep {
            chrome.entry(p0).or_default().insert(i0);
        }
    }
    if n <= 2 && hc("pdfchrome1") {
        short_doc_chrome(pages, &mut chrome);
    }
    for pg in pages {
        let pno = pno_of(pg);
        if chrome.get(&pno).map_or(true, |c| c.is_empty()) {
            continue;
        }
        let h = pg.f("h");
        let segs = pg.gl("segs");
        let bandy = |a: f64, b: f64| (a + b) / 2.0 < 0.11 * h || (a + b) / 2.0 > 0.89 * h;
        let tr = toc_rows(pg);
        let body: Vec<(f64, f64)> = tr.iter().copied().filter(|(a, b)| !bandy(*a, *b)).collect();
        if body.len() < 4 {
            continue;
        }
        let ch_list: Vec<usize> = chrome[&pno].iter().copied().collect();
        for i in ch_list {
            let s_ = &segs[i];
            let b = s_.bx("bbox");
            if !(pyre::is_match(r"^\d{1,4}$", &s_.st("text")) && tr.iter().any(|t| t.0 == b[1] && t.1 == b[3])) {
                continue;
            }
            let ok = (0..segs.len()).any(|j| {
                j != i && {
                    let jb = segs[j].bx("bbox");
                    (b[2] - jb[2]).abs() < 0.5 * s_.f("size") && pyre::is_match(r"^\d{1,4}$", &segs[j].st("text")) && body.iter().any(|t| t.0 == jb[1] && t.1 == jb[3])
                }
            });
            if !ok {
                continue;
            }
            let ch = &chrome[&pno];
            let mates: Vec<usize> = (0..segs.len())
                .filter(|&k| {
                    let ob = segs[k].bx("bbox");
                    k != i && pmin(ob[3], b[3]) - pmax(ob[1], b[1]) > 0.0
                })
                .collect();
            if !mates.is_empty() {
                let any_in = mates.iter().any(|&k| {
                    let idx = segs.iter().position(|x| st::veq(x, &segs[k])).unwrap();
                    ch.contains(&idx)
                });
                if !any_in {
                    chrome.get_mut(&pno).unwrap().remove(&i);
                }
            }
        }
    }
    for pg in pages {
        let pno = pno_of(pg);
        let Some(ch) = chrome.get(&pno) else { continue };
        if ch.is_empty() {
            continue;
        }
        let segs = pg.gl("segs");
        let rest = segs.iter().enumerate().any(|(i, s_)| !ch.contains(&i) && !strip(&s_.st("text")).is_empty());
        let side: Vec<usize> = ch.iter().copied().filter(|&i| side_ids.contains(&(pno, i))).collect();
        if !rest && !side.is_empty() {
            let chm = chrome.get_mut(&pno).unwrap();
            for i in side {
                chm.remove(&i);
            }
        }
    }
    chrome
}

pub fn drop_repeated_figures(pages: &[V]) {
    let n = pages.len();
    if n < 6 {
        return;
    }
    let key = |f: &V| -> (Vec<i64>, String) {
        let b = f.bx("bbox");
        let sig = match f.get("sig") { None => st::vkey(&V::None), Some(o) => st::vkey(&o) };
        (b.iter().map(|v| round0(v / 4.0)).collect(), sig)
    };
    let mut cnt: HashMap<(Vec<i64>, String), usize> = HashMap::new();
    for pg in pages {
        for f in pg.gl("figures") {
            *cnt.entry(key(&f)).or_insert(0) += 1;
        }
    }
    let lim = std::cmp::max(3, (0.2 * n as f64) as usize);
    for pg in pages {
        let mut keep = vec![];
        for f in pg.gl("figures") {
            if cnt[&key(&f)] >= lim && !f.tr("alt") {
                continue;
            }
            keep.push(f);
        }
        pg.setk("figures", list(keep));
    }
}

pub fn toc_rows(page: &V) -> Vec<(f64, f64)> {
    let mut out = vec![];
    let (w, _h) = (page.f("w"), page.f("h"));
    let segs = page.gl("segs");
    if segs.is_empty() {
        return out;
    }
    let right = segs.iter().map(|s| s.bx("bbox")[2]).fold(f64::NEG_INFINITY, pmax);
    for s in &segs {
        let b = s.bx("bbox");
        if !(pyre::is_match(r"^\d{1,4}$", &s.st("text")) && b[0] > 0.6 * w && b[2] >= 0.85 * right) {
            continue;
        }
        let row: Vec<&V> = segs.iter().filter(|o| !o.ptr_eq(s) && pmin(o.bx("bbox")[3], b[3]) - pmax(o.bx("bbox")[1], b[1]) > 0.0).collect();
        if row.iter().any(|o| o.bx("bbox")[0] >= b[2]) {
            continue;
        }
        let left: Vec<&&V> = row.iter().filter(|o| o.bx("bbox")[2] < b[0]).collect();
        if left.is_empty() || left.iter().any(|o| pyre::is_match(r"^[\d.,%\-]{1,9}$", &o.st("text"))) {
            continue;
        }
        out.push((b[1], b[3]));
    }
    out
}

pub fn chromatic(col: &str) -> bool {
    let t = col.trim_matches(|c| c == '[' || c == ']');
    let mut v = vec![];
    for x in t.split(',') {
        match st::py_float(x) {
            Some(f) => v.push(f),
            None => return false,
        }
    }
    v.truncate(3);
    v.len() >= 3 && v.iter().cloned().fold(f64::NEG_INFINITY, pmax) - v.iter().cloned().fold(f64::INFINITY, pmin) >= 0.25
}
pub fn light(col: &str) -> bool {
    let t = col.trim_matches(|c| c == '[' || c == ']');
    let mut v = vec![];
    for x in t.split(',') {
        match st::py_float(x) {
            Some(f) => v.push(f),
            None => return false,
        }
    }
    (v.len() == 1 || v.len() == 3) && v.iter().cloned().fold(f64::INFINITY, pmin) >= 0.9
}
fn body_color() -> Option<String> {
    st::with(|s| s.body_color.clone())
}
pub fn accent_label(blk: &V, body_size: f64, page_body: f64) -> bool {
    let lines = blk.gl("lines");
    if lines.len() != 1 {
        return false;
    }
    let l0 = &lines[0];
    let text = strip(&l0.st("text")).to_string();
    if clen(&text) < 2 || clen(&text) > 50 || sent_end(&text) || pyre::is_search(r"://|www\.|@", &text) {
        return false;
    }
    let col = match l0.get("color") { Some(V::Str(s)) if !s.is_empty() => Some(s.to_string()), _ => None };
    let size = l0.f("size");
    if pyre::is_match(r"^\[\s*[^\[\]\d\s][^\[\]]{0,18}\]$", &text) && size >= page_body * 0.9 && size >= body_size * 0.8 {
        return true;
    }
    let bc = body_color();
    let Some(col) = col else { return false };
    if Some(&col) == bc.as_ref() {
        return false;
    }
    if light(&col) && bc.as_ref().map_or(false, |b| !b.is_empty()) && !light(bc.as_ref().unwrap()) {
        return size >= page_body * 0.8 && size >= body_size * 0.8;
    }
    chromatic(&col) && size >= page_body * 1.05 && size >= body_size * 0.9
}

pub const FB_WEIGHT: f64 = 650.0;

fn lines_text(lines: &[V]) -> String {
    lines.iter().map(|l| l.st("text").to_string()).collect::<Vec<_>>().join(" ")
}
pub fn wide(c: char) -> bool {
    ('\u{ac00}'..='\u{d7a3}').contains(&c) || ('\u{4e00}'..='\u{9fff}').contains(&c) || ('\u{3040}'..='\u{30ff}').contains(&c) || ('\u{2160}'..='\u{217f}').contains(&c)
}

const DATE_ONLY_RE: &str = r"^\s*[(\[]?\s*(?:\d{4}|['’‘]\d{2})\s*(?:[.\-/]|년)\s*\d{1,2}\s*(?:[.\-/]|월)\s*\d{1,2}\s*[.일]?\s*(?:[(（]\s*[월화수목금토일]\s*(?:요일)?\s*[)）])?\s*(?:\d{1,2}\s*:\s*\d{2}(?:\s*[AaPp][Mm])?)?\s*[)\]]?\s*$";
pub fn date_only(t: &str) -> bool {
    pyre::is_match(DATE_ONLY_RE, t)
}
pub fn heading_candidate(blk: &V, body_size: f64, body_bold: f64, page_body: Option<f64>) -> Option<V> {
    let lines = blk.gl("lines");
    let text = strip(&lines_text(&lines)).to_string();
    if text.is_empty() || lines.len() > 3 || clen(&text) > 100 {
        return None;
    }
    if !pyre::is_search(r"[A-Za-z가-힣぀-鿿]", &text) {
        return None;
    }
    if toc_re(&text) {
        return None;
    }
    let mut size_v = lines[0].g("size");
    for l in &lines {
        if num(&l.g("size")) > num(&size_v) {
            size_v = l.g("size");
        }
    }
    let size = num(&size_v);
    let wt = |l: &V| l.fo("weight", 400.0);
    let weight = lines.iter().map(|l| wt(l)).fold(f64::INFINITY, pmin);
    let bold = weight >= 600.0 || weight >= body_bold + 150.0;
    let mut nk: Option<String> = numbering_kind(&text).map(|s| s.to_string());
    if nk.is_none() && pyre::is_match(r"^\s*\d{1,2}\s+(?=[A-ZÀ-Þ가-힣])", &text) {
        nk = Some("d1".into());
    }
    let nk_in = |set: &[&str]| nk.as_deref().map_or(false, |k| set.contains(&k));
    let sym = st::with(|s| s.sym.clone());
    if !sym.is_empty() && lines.len() <= 3 {
        let t0 = lstrip(&lines[0].st("text")).to_string();
        if !t0.is_empty() && (pua_match0(&t0) || (plain_bullet0(&t0) && list_marker(&t0).is_some())) && !nk_in(&["d1", "d2", "d3", "roman"]) {
            let key = (round0(lines[0].f("size") * 2.0) as f64 / 2.0, lines[0].fo("weight", 400.0));
            if sym.iter().any(|k| *k == key) {
                return None;
            }
        }
    }
    let big = size >= body_size * 1.12 && size - body_size >= 1.0;
    if !big && nk.is_none() && lines.iter().any(|l| l.tr("runin")) && hc("pdfrunin") {
        return None;
    }
    let strong = weight >= body_bold + 150.0;
    if sent_end(&text) && !(big && size >= body_size * 1.4) {
        return None;
    }
    if list_marker(&text).is_some() && !(big || strong) && !nk_in(&["d1", "d2", "d3", "roman"]) {
        return None;
    }
    let fb = !big && lines.iter().all(|l| wt(l) == FB_WEIGHT);
    if fb && nk.is_none() {
        let t0 = text.chars().next().unwrap();
        if !(isalnum(t0) || "[“‘「『\"'".contains(t0)) || text.matches('[').count() > 1 || text.matches('(').count() != text.matches(')').count() {
            return None;
        }
    }
    if pyre::is_search(r"(귀하|귀중|님께)\s*$", &text) && clen(&text) <= 40 && nk.is_none() {
        return None;
    }
    if lines.len() >= 2 && nk.is_none() && pyre::is_search(r"[,，]\s", &text) && size < body_size * 1.4 && clen(&text) >= 40 {
        return None;
    }
    if let Some(pb) = page_body {
        if pb != 0.0 && strong && !big && nk.is_none() && size < 0.85 * pb && size < 0.85 * body_size && list_marker(&text).is_none() {
            return None;
        }
    }
    let nkv = || nk.as_deref().map_or(V::None, st);
    if big || (strong && clen(&text) <= 70) {
        return Some(dd(vec![("size", size_v.clone()), ("bold", V::Bool(bold)), ("nk", nkv()), ("fb", V::Bool(fb))]));
    }
    if nk_in(&["part", "chapter", "section", "subsec", "article", "chapnum"]) && lines.len() == 1 && clen(&text) <= 50 {
        return Some(dd(vec![("size", size_v.clone()), ("bold", V::Bool(bold)), ("nk", nkv())]));
    }
    if let Some(pb) = page_body {
        if pb != 0.0 && accent_label(blk, body_size, pb) {
            return Some(dd(vec![("size", size_v.clone()), ("bold", V::Bool(true)), ("nk", V::None), ("accent", V::Bool(true))]));
        }
    }
    if nk.is_none()
        && lines.len() == 1
        && hc("pdfitlabel")
        && text.ends_with(':')
        && clen(&text) >= 2
        && clen(&text) <= 40
        && split_ws(&text).len() <= 4
        && pyre::is_match(r"[A-ZÀ-Þ]", &text)
        && !pyre::is_search(r"\d|://|@", &text)
        && pyre::is_search_i(r"ital|obli", &match lines[0].get("font") { Some(V::Str(s)) => s.to_string(), _ => String::new() })
        && weight < 600.0
        && (size - body_size).abs() <= 0.1 * body_size
    {
        return Some(dd(vec![("size", size_v.clone()), ("bold", V::Bool(false)), ("nk", V::None), ("itlabel", V::Bool(true))]));
    }
    None
}

const CLOSING_RE: &str = r"(?:^|[\s.])끝\s*\.?\s*$|^\s*[-–—]\s.*\S\s*[-–—]\s*$|[(（]\s*(?:인|印|章|직인|서명|sign(?:ed|ature)?|seal)\s*[)）]\s*$";
fn formula_line(text: &str) -> bool {
    let ws = pyre::findall(r"[^\W\d_]+", text);
    if ws.iter().any(|w| clen(w) >= 3 || w.chars().map(|c| if wide(c) { 2 } else { 1 }).sum::<usize>() >= 3) {
        return false;
    }
    if pyre::is_search(r"[=√∑∫≤≥±×÷−+<>]", text) {
        return true;
    }
    ws.len() >= 2 && !text.contains('&') && ws.iter().all(|w| clen(w) == 1 && s_islower(w))
}

pub fn not_title_text(text: &str, big: bool) -> bool {
    if pyre::is_match(
        DATE_ONLY_RE,
        text,
    ) {
        return true;
    }
    if hc("pdfnohead") && (pyre::is_search_i(CLOSING_RE, text) || formula_line(text)) {
        return true;
    }
    if let Some(kv) = pyre::m_groups(r"^(.{1,40}?)\s*[:：]\s*(\S.*)$", text) {
        let v: Vec<char> = kv[2].clone().unwrap().chars().filter(|c| !isspace(*c)).collect();
        if !v.is_empty() && v.iter().filter(|c| isdigit_c(**c)).count() as f64 >= 0.4 * v.len() as f64 {
            return true;
        }
    }
    if big {
        return false;
    }
    let w: usize = text.chars().filter(|&c| isalpha(c) || wide(c)).map(|c| if wide(c) { 2 } else { 1 }).sum();
    if w < 2 || pyre::is_search("[=∈∉∝≤≥≠≈∑∏∫∂∇⊂⊆⊃∀∃\u{1D400}-\u{1D7FF}]", text) {
        return true;
    }
    let rest = pyre::sub(r"제\s*\d+\s*(?:편|장|절|관|조)(?:\s*의\s*\d+)?|^\s*[(\[]?\d+(?:\.\d+)*[.)\]]?(?=\s|$)", "", text);
    let ns: Vec<char> = rest.chars().filter(|c| !isspace(*c)).collect();
    !ns.is_empty() && ns.iter().filter(|c| isdigit_c(**c)).count() as f64 >= 0.4 * ns.len() as f64 && numbering_kind(text).is_none()
}

pub fn wraps_on(elems: &[V], i: usize, e: &V, body_size: f64) -> bool {
    let _ = body_size;
    let el = e.gl("lines");
    if el.len() != 1 || i + 1 >= elems.len() || &*elems[i + 1].st("type") != "text" {
        return false;
    }
    let (l, nx) = (&el[0], &elems[i + 1]);
    let t = strip(&l.st("text")).to_string();
    let sz = l.f("size");
    if t.is_empty() || ":：.。!?)]）』」".contains(t.chars().last().unwrap()) || sent_end(&t) {
        return false;
    }
    let nxl = nx.gl("lines");
    let nl = &nxl[0];
    let n0 = csl(lstrip(&nl.st("text")), 0, Some(1));
    if s_isupper(&n0) || s_isdigit(&n0) {
        return false;
    }
    if (nl.f("size") - sz).abs() > 0.12 * sz || nl.fo("weight", 400.0) >= l.fo("weight", 400.0) {
        return false;
    }
    let (eb, nb) = (l.bx("bbox"), nx.bx("bbox"));
    if !(0.0 <= nb[1] - eb[3] && nb[1] - eb[3] <= 0.8 * sz) {
        return false;
    }
    let right = nxl.iter().map(|x| x.bx("bbox")[2]).fold(f64::NEG_INFINITY, pmax);
    if nxl.len() < 2 && nxl[0].bx("bbox")[2] < eb[2] - sz {
        return false;
    }
    if !(eb[2] >= right - sz && nb[0] - 0.5 * sz <= eb[0] && eb[0] <= nb[0] + 4.0 * sz) {
        return false;
    }
    let full: Vec<f64> = if nxl.len() > 1 { nxl[..nxl.len() - 1].iter().map(|x| clen(strip(&x.st("text"))) as f64).collect() } else { vec![clen(strip(&nxl[0].st("text"))) as f64] };
    if (clen(&t) as f64) < 0.85 * median(&full, 0.0) {
        return false;
    }
    if nxl.len() >= 2 {
        let gaps: Vec<f64> = nxl.windows(2).map(|w| w[1].bx("bbox")[1] - w[0].bx("bbox")[3]).collect();
        let lead = median(&gaps, 0.0);
        return nb[1] - eb[3] <= lead + 0.15 * sz;
    }
    true
}

pub fn size_buckets(sizes: &[f64], tol: f64) -> Vec<(f64, f64)> {
    let mut v: Vec<f64> = sizes.to_vec();
    v.sort_by(|a, b| a.partial_cmp(b).unwrap());
    v.dedup();
    let mut rep = vec![];
    for grp in groups(&v, tol) {
        let r = grp.iter().cloned().fold(f64::NEG_INFINITY, pmax);
        for s in grp {
            rep.push((s, r));
        }
    }
    rep
}
pub fn rep_of(rep: &[(f64, f64)], s: f64) -> f64 {
    rep.iter().find(|e| e.0 == s).unwrap().1
}
pub fn groups(vals: &[f64], tol: f64) -> Vec<Vec<f64>> {
    let mut out: Vec<Vec<f64>> = vec![];
    for &v in vals {
        if !out.is_empty() && v - *out.last().unwrap().last().unwrap() <= tol {
            out.last_mut().unwrap().push(v);
        } else {
            out.push(vec![v]);
        }
    }
    out
}

pub fn nfkc(t: &str) -> String {
    let mut out = String::new();
    for c in t.chars() {
        let cp = c as u32;
        if !c.is_ascii() {
            if super::nfkc::NFKC_BAIL.binary_search_by(|&(lo, hi)| if cp < lo { std::cmp::Ordering::Greater } else if cp > hi { std::cmp::Ordering::Less } else { std::cmp::Ordering::Equal }).is_ok() {
                panic!("nfkc-bail");
            }
            if let Ok(i) = super::nfkc::NFKC1.binary_search_by(|e| e.0.cmp(&cp)) {
                out.push_str(super::nfkc::NFKC1[i].1);
                continue;
            }
        }
        out.push(c);
    }
    out
}
pub fn olkey(t: &str) -> String {
    let t = nfkc(t);
    let t = pyre::sub(r"^\s*(?:(?:\d+(?:\.\d+)*\.?|[IVXivx]+\.|[IVX]+(?=\s))\s*|제\s*\d+\s*[편장절관조]\s*)", "", &t);
    lower(&pyre::sub(r"\W+", "", &t))
}
pub fn outline_map(outline: &[(i64, String, Option<i64>)]) -> HashMap<String, i64> {
    let mut m: HashMap<String, i64> = HashMap::new();
    for (lvl, title, _) in outline {
        let key = olkey(title);
        if !key.is_empty() && clen(&key) >= 2 && !m.contains_key(&key) {
            m.insert(key, *lvl);
        }
    }
    m
}

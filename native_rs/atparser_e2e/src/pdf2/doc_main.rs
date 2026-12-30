// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use super::doc_a::*;
use super::doc_b::*;
use super::doc_c::*;
use super::doc_d::*;
use super::doc_e::*;
use super::doc_f::*;
use super::geom::*;
use super::h::*;
use super::layout::*;
use super::lex::*;
use super::pyre;
use super::st::*;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

pub struct Inp {
    pub raw: Vec<V>,
    pub n: i64,
    pub file_name: String,
    pub outline: Vec<(i64, String, Option<i64>)>,
    pub iconfig_area: f64,
    pub figvlm: bool,
}
pub struct Out {
    pub doc: V,
    pub page_mds: Vec<(i64, String)>,
    pub page_mds_x: Vec<(i64, String)>,
    pub soft: BTreeSet<i64>,
}

fn counter_add(v: &mut Vec<(f64, i64)>, k: f64, n: i64) {
    match v.iter_mut().find(|e| e.0 == k) {
        Some(e) => e.1 += n,
        None => v.push((k, n)),
    }
}
fn most_common(v: &[(f64, i64)]) -> Option<f64> {
    let mut best: Option<(f64, i64)> = None;
    for e in v {
        if best.is_none() || e.1 > best.unwrap().1 {
            best = Some(*e);
        }
    }
    best.map(|b| b.0)
}
fn cell_stats(t: &V, ts: &mut Vec<(f64, i64)>, tw: &mut Vec<(f64, i64)>) {
    for c in t.gl("cells") {
        if let Some(ps) = c.get("paras") {
            for p in ps.seq() {
                for l in p.seq() {
                    let n_ = clen(strip(&l.st("text"))) as i64;
                    counter_add(ts, round0(l.f("size") * 2.0) as f64 / 2.0, n_);
                    counter_add(tw, l.fo("weight", 400.0), n_);
                }
            }
        }
        if let Some(subs) = c.get("tables") {
            for sub in subs.seq() {
                cell_stats(&sub, ts, tw);
            }
        }
    }
}
fn lex_table(lex: &mut Lexicon, t: &V) {
    for c in t.gl("cells") {
        if let Some(ps) = c.get("paras") {
            for p in ps.seq() {
                for l in p.seq() {
                    lex.add_line(&l.st("text"));
                }
            }
        }
        if let Some(subs) = c.get("tables") {
            for sub in subs.seq() {
                lex_table(lex, &sub);
            }
        }
    }
}
fn sym_bullet_styles(raw: &[V]) -> Vec<(f64, f64)> {
    let mut per: Vec<((f64, f64), Vec<(i64, i64)>)> = vec![];
    let mut tot: Vec<((f64, f64), i64)> = vec![];
    for pg in raw {
        let pno = match pg.g("pno") { V::Int(i) => i, _ => panic!() };
        for s in pg.gl("segs") {
            let t = lstrip(&s.st("text")).to_string();
            let k = (round0(s.f("size") * 2.0) as f64 / 2.0, s.fo("weight", 400.0));
            match tot.iter_mut().find(|e| e.0 == k) {
                Some(e) => e.1 += 1,
                None => tot.push((k, 1)),
            }
            if !t.is_empty() && (pua_match0(&t) || plain_bullet0(&t)) && !strip(&csl(&t, 1, None)).is_empty() {
                let e = match per.iter_mut().find(|e| e.0 == k) {
                    Some(e) => e,
                    None => {
                        per.push((k, vec![]));
                        per.last_mut().unwrap()
                    }
                };
                match e.1.iter_mut().find(|x| x.0 == pno) {
                    Some(x) => x.1 += 1,
                    None => e.1.push((pno, 1)),
                }
            }
        }
    }
    let mut out = vec![];
    for (k, pages) in &per {
        let n: i64 = pages.iter().map(|p| p.1).sum();
        if n < 4 {
            continue;
        }
        let totk = tot.iter().find(|e| e.0 == *k).unwrap().1;
        if pages.iter().filter(|p| p.1 >= 2).map(|p| p.1).sum::<i64>() as f64 >= 0.5 * n as f64 || n as f64 >= 0.4 * totk as f64 {
            out.push(*k);
        }
    }
    out
}
type Spans = Vec<(f64, f64)>;
fn toc_page_styles(elems: &V, toc: &[(f64, f64)]) -> (Option<Vec<(f64, f64)>>, Option<Spans>, bool) {
    let mut flat: Vec<V> = vec![];
    fn rec(es: &[V], flat: &mut Vec<V>) {
        for e in es {
            let t = ty(e);
            if t == "box" {
                rec(&e.gl("kids"), flat);
            } else if t == "text" {
                flat.push(e.clone());
            }
        }
    }
    rec(&elems.seq(), &mut flat);
    let mut rows: Vec<V> = vec![];
    for e in &flat {
        let t = lines_join(e);
        if toc_re(&t) {
            rows.push(e.clone());
        } else if !toc.is_empty() && e.gl("lines").len() == 1 {
            let b = e.bx("bbox");
            let cy = (b[1] + b[3]) / 2.0;
            if toc.iter().any(|&(a, bb)| a - 1.0 <= cy && cy <= bb + 1.0) && !pyre::is_match(r"^\d{1,4}$", strip(&t)) {
                rows.push(e.clone());
            }
        }
    }
    if rows.len() < 4 {
        return (None, None, false);
    }
    let styles: Vec<(f64, f64)> = rows
        .iter()
        .map(|e| {
            let l = e.gl("lines");
            (l.iter().map(|x| x.f("size")).fold(f64::NEG_INFINITY, pmax), l.iter().map(|x| x.fo("weight", 400.0)).fold(f64::INFINITY, pmin))
        })
        .collect();
    if hc("pdftocmulti") {
        let mut ys: Vec<(f64, f64)> = rows.iter().map(|e| (e.bx("bbox")[1], e.bx("bbox")[3])).collect();
        ys.sort_by(|a, b| a.partial_cmp(b).unwrap());
        let gaps: Vec<f64> = ys.windows(2).map(|w| w[1].0 - w[0].1).collect();
        let ds: Vec<f64> = ys.windows(2).filter(|w| w[1].1 > w[0].1).map(|w| w[1].1 - w[0].1).collect();
        let pitch = median(&ds, 12.0);
        let mut spans: Spans = vec![];
        let (mut lo, mut hi) = (ys[0].0, ys[0].1);
        for (k, (y0, y1)) in ys[1..].iter().enumerate() {
            let g = gaps[k];
            if g > pmax(3.0 * pitch, 40.0) {
                spans.push((lo, hi));
                lo = *y0;
            }
            hi = pmax(hi, *y1);
        }
        spans.push((lo, hi));
        return (Some(styles), Some(spans), true);
    }
    let lo = rows.iter().map(|e| e.bx("bbox")[1]).fold(f64::INFINITY, pmin);
    let hi = rows.iter().map(|e| e.bx("bbox")[3]).fold(f64::NEG_INFINITY, pmax);
    (Some(styles), Some(vec![(lo, hi)]), false)
}
fn toc_label_span(span: &Option<Spans>, multi: bool, prev_toc: bool) -> Option<Spans> {
    let span = span.as_ref()?;
    if multi {
        Some(span.iter().enumerate().map(|(i, &(a, b))| (if prev_toc && i == 0 && a < 160.0 { -1e9 } else { a }, b)).collect())
    } else {
        Some(vec![(if prev_toc { -1e9 } else { span[0].0 }, span[0].1)])
    }
}

fn web_capture_window(laid: &Laid) {
    let mut seq: Vec<(V, V)> = vec![];
    fn walk(es: &V, seq: &mut Vec<(V, V)>) {
        for e in es.seq() {
            if ty(&e) == "box" {
                walk(&e.g("kids"), seq);
            } else {
                seq.push((es.clone(), e));
            }
        }
    }
    for (_, es, _) in laid {
        walk(es, &mut seq);
    }
    let tx: Vec<usize> = seq.iter().enumerate().filter(|(_, (_, e))| ty(e) == "text").map(|(k, _)| k).collect();
    if tx.len() < 30 {
        return;
    }
    let short = |e: &V| -> bool {
        let t = strip(&lines_join(e)).to_string();
        e.gl("lines").len() == 1 && clen(&t) <= 26 && !sent_end(&t)
    };
    let mut nav: BTreeSet<usize> = BTreeSet::new();
    let mut run: Vec<usize> = vec![];
    for k in tx.iter().map(|k| Some(*k)).chain(std::iter::once(None)) {
        if let Some(k) = k {
            if short(&seq[k].1) {
                run.push(k);
                continue;
            }
        }
        if run.len() >= 6 {
            nav.extend(run.iter().copied());
        }
        run.clear();
    }
    let statute = with(|s| s.statute);
    if statute || 2 * laid.iter().filter(|(p, _, _)| p.f("w") > p.f("h")).count() >= laid.len() {
        return;
    }
    if nav.len() < 40 || (nav.len() as f64) < 0.4 * tx.len() as f64 || !tx.iter().take(40).any(|k| nav.contains(k)) {
        return;
    }
    let guard = hc("pdfdropguard");
    let cnt = nav.iter().filter(|&&k| role(&seq[k].1) == "list item" && !(guard && !match seq[k].1.get("mkind") { Some(V::Str(s)) => s.starts_with("bullet"), _ => false })).count();
    if (cnt as f64) < 0.5 * nav.len() as f64 {
        return;
    }
    let mut drop: BTreeSet<usize> = BTreeSet::new();
    let heads: Vec<usize> = tx.iter().copied().filter(|&k| role(&seq[k].1) == "heading" && !nav.contains(&k)).collect();
    let msz = |k: usize| seq[k].1.gl("lines").iter().map(|l| l.f("size")).fold(f64::NEG_INFINITY, pmax);
    if !heads.is_empty() {
        let top = heads.iter().map(|&k| msz(k)).fold(f64::NEG_INFINITY, pmax);
        let start = *heads.iter().find(|&&k| msz(k) >= top - 0.5).unwrap();
        let before: Vec<usize> = tx.iter().copied().filter(|&k| k < start).collect();
        if !before.is_empty() && before.iter().filter(|k| nav.contains(k)).count() as f64 >= 0.5 * before.len() as f64 {
            drop.extend(0..start);
        }
        for &h in tx.iter().filter(|&&k| k > start && role(&seq[k].1) == "heading") {
            let nxt: Vec<usize> = tx.iter().copied().filter(|&k| k > h).take(15).collect();
            if nxt.len() >= 8 && nxt.iter().filter(|k| nav.contains(k)).count() as f64 >= 0.6 * nxt.len() as f64 {
                drop.extend(h..seq.len());
                break;
            }
        }
    }
    let mut run: Vec<usize> = vec![];
    for k in tx.iter().map(|k| Some(*k)).chain(std::iter::once(None)) {
        if let Some(k) = k {
            if nav.contains(&k) {
                run.push(k);
                continue;
            }
        }
        if run.len() >= 5 {
            drop.extend(run.iter().copied());
        }
        run.clear();
    }
    if drop.len() >= seq.len() {
        return;
    }
    if guard {
        let nch = |k: usize| seq[k].1.get("lines").map_or(0, |l| if l.truthy() { texts_len(&l.seq()) } else { 0 });
        let tot: usize = tx.iter().map(|&k| nch(k)).sum();
        let txs: HashSet<usize> = tx.iter().copied().collect();
        if tot != 0 && drop.iter().filter(|k| txs.contains(k)).map(|&k| nch(k)).sum::<usize>() as f64 > 0.5 * tot as f64 {
            return;
        }
    }
    for &k in &drop {
        seq[k].1.setk("_web_drop", V::Bool(true));
    }
    fn strip_marked(es: &V) {
        let kept: Vec<V> = es.seq().into_iter().filter(|e| !e.tr("_web_drop")).collect();
        if let V::List(l) = es {
            *l.borrow_mut() = kept.clone();
        }
        for e in kept {
            if ty(&e) == "box" {
                strip_marked(&e.g("kids"));
            }
        }
    }
    for (_, es, _) in laid {
        strip_marked(es);
    }
}

fn real_boxes(raw: &[V]) -> bool {
    fn hit(t: &str) -> bool {
        t.contains('☑') || t.contains('☒') || t.matches('☐').count() >= 2
    }
    fn tab(t: &V) -> bool {
        t.gl("cells").iter().any(|c| c.get("paras").map_or(false, |p| p.seq().iter().any(|x| x.seq().iter().any(|l| hit(&l.st("text"))))) || c.get("tables").map_or(false, |s| s.seq().iter().any(tab)))
    }
    raw.iter().any(|pg| pg.gl("segs").iter().any(|s| hit(&s.st("text"))) || pg.gl("tables").iter().any(tab))
}
fn headless_tables(raw: &[V], chrome: &mut Chrome) {
    let gi = |c: &V, k: &str| -> i64 { match c.get(k) { Some(V::Int(i)) => i, _ => 0 } };
    let lines = |c: &V| -> Vec<V> { c.get("paras").map_or(vec![], |p| p.seq().iter().flat_map(|x| x.seq()).filter(|l| !strip(&l.st("text")).is_empty()).collect()) };
    let none: BTreeSet<usize> = BTreeSet::new();
    for w in raw.windows(2) {
        let (p, n) = (&w[0], &w[1]);
        let cp = chrome.get(&gi(p, "pno")).unwrap_or(&none).clone();
        let cn = chrome.get(&gi(n, "pno")).unwrap_or(&none).clone();
        let mut t: Option<V> = None;
        for x in p.gl("tables") {
            if !x.tr("nested") && t.as_ref().map_or(true, |y| x.bx("bbox")[3] > y.bx("bbox")[3]) {
                t = Some(x);
            }
        }
        let nsegs = n.gl("segs");
        let Some(t) = t else { continue };
        if nsegs.is_empty() {
            continue;
        }
        let (nc, tb, cells) = (gi(&t, "ncols"), t.bx("bbox"), t.gl("cells"));
        if nc < 2 || gi(&t, "nrows") < 3 || p.gl("segs").iter().enumerate().any(|(i, s)| s.bx("bbox")[1] >= tb[3] - 1.0 && !cp.contains(&i) && !s.has("note")) {
            continue;
        }
        let mut cols: Vec<[f64; 6]> = vec![];
        for k in 0..nc {
            let cs: Vec<&V> = cells.iter().filter(|c| gi(c, "c") == k && gi(c, "cs") == 1 && !lines(c).is_empty()).collect();
            if cs.len() < 2 {
                break;
            }
            let ls: Vec<Bb> = cs.iter().flat_map(|c| lines(c)).map(|l| l.bx("bbox")).collect();
            let m = |f: &dyn Fn(&Bb) -> f64| median(&ls.iter().map(|b| f(b)).collect::<Vec<_>>(), 0.0);
            cols.push([m(&|b| b[0]), m(&|b| b[2]), m(&|b| (b[0] + b[2]) / 2.0), cs.iter().map(|c| c.bx("bbox")[0]).fold(f64::INFINITY, pmin),
                       cs.iter().map(|c| c.bx("bbox")[2]).fold(f64::NEG_INFINITY, pmax), ls.iter().map(|b| b[2]).fold(f64::NEG_INFINITY, pmax)]);
        }
        if (cols.len() as i64) < nc || cols.windows(2).any(|w| w[1][3] < w[0][5] - 1.0) {
            continue;
        }
        for a in cols.iter_mut() {
            a[3] = pmin(a[3], a[0] - 1.0);
            a[4] = pmax(a[4], a[5]);
        }
        for k in 0..cols.len() - 1 {
            cols[k][4] = cols[k + 1][3];
        }
        let nr = gi(&t, "nrows");
        let keyed = (1..nr).filter(|r| cells.iter().any(|c| gi(c, "c") == 0 && gi(c, "r") == *r && !lines(c).is_empty())).count() as f64 >= 0.8 * (nr - 1) as f64;
        let sz = median(&cells.iter().flat_map(|c| lines(c)).map(|l| l.f("size")).collect::<Vec<_>>(), 10.0);
        let body: Vec<V> = nsegs.iter().enumerate().filter(|(i, s)| !cn.contains(i) && !s.has("note") && !s.tr("rotated")).map(|x| x.1.clone()).collect();
        let mut run: Vec<(Bb, Vec<(usize, V)>, Vec<V>)> = vec![];
        let mut prev: Option<f64> = None;
        for r in super::xg2::seg_rows(&body) {
            let lh = pmax(4.0, r.bbox[3] - r.bbox[1]);
            if prev.map_or(false, |y| r.bbox[1] - y > 2.2 * lh) {
                break;
            }
            let mut d: Vec<(usize, V)> = vec![];
            let mut ok = true;
            let ps: Vec<V> = r.segs.iter().flat_map(|s| s.get("parts").map(|p| p.seq()).filter(|p| !p.is_empty()).unwrap_or(vec![s.clone()])).collect();
            for s in &ps {
                let b = s.bx("bbox");
                let k = cols.iter().position(|c| c[3] - 2.0 <= b[0] && b[2] <= c[4] + 2.0 && ((b[0] - c[0]).abs() <= 2.5 || (b[2] - c[1]).abs() <= 2.5 || ((b[0] + b[2]) / 2.0 - c[2]).abs() <= 2.5));
                match k {
                    Some(k) if !d.iter().any(|x| x.0 == k) && (s.f("size") - sz).abs() <= 0.6 => d.push((k, s.clone())),
                    _ => {
                        ok = false;
                        break;
                    }
                }
            }
            if !ok || d.is_empty() {
                break;
            }
            prev = Some(r.bbox[3]);
            run.push((r.bbox, d, r.segs.clone()));
        }
        let reads_on = |a: &V, b: &V, k: usize| -> bool {
            let (at, bt) = (a.st("text"), b.st("text"));
            b.bx("bbox")[1] - a.bx("bbox")[1] <= 1.75 * sz && a.tr("bold") == b.tr("bold") && super::xp::wraps(a, b, cols[k][5], sz)
                && !strip(&at).ends_with(['.', ':', ';', '!', '?']) && super::xp::goes_on(&at, &bt)
        };
        while run.last().map_or(false, |x| x.1.len() == 1 && x.1[0].0 == 0) {
            let n = run.len();
            if n > 1 && run[n - 2].1.iter().find(|x| x.0 == 0).map_or(false, |x| reads_on(&x.1, &run[n - 1].1[0].1, 0)) {
                break;
            }
            run.pop();
        }
        if run.len() < 2 || !run.iter().any(|x| x.1.len() >= 2) {
            continue;
        }
        let top = run[0].0[1];
        if n.gl("tables").iter().chain(n.gl("figures").iter().filter(|f| !f.tr("background"))).any(|x| x.bx("bbox")[1] < top + 1.0) {
            continue;
        }
        let mut rows: Vec<BTreeMap<usize, Vec<V>>> = vec![];
        for (_, d, _) in &run {
            let has0 = d.iter().any(|x| x.0 == 0);
            let only0 = d.len() == 1 && has0;
            let up = !rows.is_empty() && !has0 && (keyed || d.len() == 1)
                || rows.last().map_or(false, |l| has0 && d.iter().all(|(k, s)| l.get(k).map_or(false, |v| reads_on(&v[v.len() - 1], s, *k))));
            let wrap0 = !up && only0 && rows.last().and_then(|r| r.get(&0)).map_or(false, |v| {
                let l = &v[v.len() - 1];
                super::xp::wraps(l, &d[0].1, cols[0][5], sz) && d[0].1.bx("bbox")[1] - l.bx("bbox")[1] <= 1.75 * sz
            });
            if !(up || wrap0) {
                rows.push(BTreeMap::new());
            }
            let l = rows.last_mut().unwrap();
            for (k, s) in d {
                l.entry(*k).or_default().push(s.clone());
            }
        }
        let mut nc_: Vec<V> = vec![];
        for (q, d) in rows.iter().enumerate() {
            let y0 = d.values().flatten().map(|s| s.bx("bbox")[1]).fold(f64::INFINITY, pmin);
            let y1 = d.values().flatten().map(|s| s.bx("bbox")[3]).fold(f64::NEG_INFINITY, pmax);
            for k in 0..cols.len() {
                let ps = d.get(&k).map_or(vec![], |v| vec![lst(v.iter().map(super::xg::line_nc).collect())]);
                nc_.push(dd(vec![("r", V::Int(q as i64)), ("c", V::Int(k as i64)), ("rs", V::Int(1)), ("cs", V::Int(1)), ("bbox", bbt([cols[k][3], y0, cols[k][4], y1])), ("paras", lst(ps))]));
            }
        }
        let gone: HashSet<usize> = run.iter().flat_map(|x| x.2.iter()).map(pid).collect();
        let bb = [cols[0][3], top, cols[cols.len() - 1][4], run.iter().map(|x| x.0[3]).fold(f64::NEG_INFINITY, pmax)];
        let mut tabs = n.gl("tables");
        tabs.push(dd(vec![("bbox", bbt(bb)), ("nrows", V::Int(rows.len() as i64)), ("ncols", V::Int(nc)), ("cells", lst(nc_)), ("kind", st("aligned"))]));
        n.setk("tables", lst(tabs));
        n.setk("boxes", lst(n.gl("boxes").into_iter().filter(|b| { let x = b.bx("bbox"); frac_inside(&x, &bb) < 0.9 && !(frac_inside(&bb, &x) > 0.9 && area(&x) <= 1.5 * area(&bb)) }).collect()));
        let keep: Vec<usize> = (0..nsegs.len()).filter(|&i| !gone.contains(&pid(&nsegs[i]))).collect();
        chrome.insert(gi(n, "pno"), keep.iter().enumerate().filter(|(_, i)| cn.contains(i)).map(|x| x.0).collect());
        n.setk("segs", lst(keep.iter().map(|&i| nsegs[i].clone()).collect()));
    }
}
fn join_cut_rows(laid: &Laid) {
    let gi = |c: &V, k: &str| -> i64 { match c.get(k) { Some(V::Int(i)) => i, _ => 0 } };
    let lines = |c: &V| -> Vec<V> { c.get("paras").map_or(vec![], |p| p.seq().iter().flat_map(|x| x.seq()).filter(|l| !strip(&l.st("text")).is_empty()).collect()) };
    let row = |t: &V, r: i64| -> std::collections::BTreeMap<i64, V> { t.gl("cells").into_iter().filter(|c| gi(c, "r") <= r && r < gi(c, "r") + gi(c, "rs")).map(|c| (gi(&c, "c"), c)).collect() };
    let texts = |t: &V, r: i64| -> Vec<String> { row(t, r).values().map(|c| pyre::sub(r"\s+", "", &lines(c).iter().map(|l| l.st("text").to_string()).collect::<String>())).collect() };
    for w in laid.windows(2) {
        let (ea, eb) = (&w[0].1, &w[1].1);
        let Some(a) = ea.seq().into_iter().rev().find(|e| !e.tr("fnote")) else { continue };
        if eb.ll() == 0 {
            continue;
        }
        let b = eb.seq()[0].clone();
        if ty(&a) != "table" || ty(&b) != "table" {
            continue;
        }
        let (ta, tb) = (a.g("table"), b.g("table"));
        let (nc, na, nb) = (gi(&ta, "ncols"), gi(&ta, "nrows"), gi(&tb, "nrows"));
        if nc != gi(&tb, "ncols") || nc < 2 || na < 2 || ta.tr("nested") || tb.tr("nested") {
            continue;
        }
        let mut h = 0;
        while h < std::cmp::min(3, std::cmp::min(na - 1, nb - 1)) {
            let x = texts(&tb, h);
            if x.iter().all(|s| s.is_empty()) || x != texts(&ta, h) {
                break;
            }
            h += 1;
        }
        let (ra, rb) = (row(&ta, na - 1), row(&tb, h));
        if ra.values().chain(rb.values()).any(|c| gi(c, "rs") > 1 || gi(c, "cs") > 1 || c.tr("tables")) {
            continue;
        }
        let fill: Vec<i64> = rb.iter().filter(|(_, c)| !lines(c).is_empty()).map(|(k, _)| *k).collect();
        if fill.is_empty() || !(0..nc).any(|k| !fill.contains(&k) && ra.get(&k).map_or(false, |c| !lines(c).is_empty())) {
            continue;
        }
        let ok = fill.iter().all(|k| {
            let la = ra.get(k).map_or(vec![], |c| lines(c));
            if la.is_empty() {
                return false;
            }
            let (p, q) = (la[la.len() - 1].clone(), lines(&rb[k])[0].clone());
            let (tp, tq) = (strip(&p.st("text")).to_string(), strip(&q.st("text")).to_string());
            let right = ta.gl("cells").iter().filter(|c| gi(c, "c") == *k && gi(c, "cs") == 1).flat_map(|c| lines(c)).map(|l| l.bx("bbox")[2]).fold(f64::NEG_INFINITY, pmax);
            let c0 = tq.chars().next().unwrap();
            !(super::xg::numtxt(&tp) || super::xg::numtxt(&tq) || sent_end(&tp) || (p.f("size") - q.f("size")).abs() > 0.3 || !(super::h::islower_c(c0) || clen(&tp) >= 12 || wide(c0)))
                && super::xp::wraps(&p, &q, right, p.f("size"))
        });
        if !ok {
            continue;
        }
        for k in &fill {
            let mut ps = ra[k].gl("paras");
            let i = ps.len() - 1;
            let mut ls = ps[i].seq();
            ls.extend(lines(&rb[k]));
            ps[i] = lst(ls);
            ra[k].setk("paras", lst(ps));
        }
        if nb - 1 <= h {
            list_del(eb, 0);
            continue;
        }
        let keep: Vec<V> = tb.gl("cells").into_iter().filter(|c| gi(c, "r") != h).collect();
        for c in &keep {
            let r = gi(c, "r");
            if r > h {
                c.setk("r", V::Int(r - 1));
            }
        }
        tb.setk("cells", lst(keep));
        tb.setk("nrows", V::Int(nb - 1));
    }
}
fn data_banner(t: &V, lines: &[V], txt: &str, cands: &Cands) -> bool {
    if pyre::is_match(r"^\s*[^\W\d_]+\s*(?:\d{1,3}|[A-Z]|[IVX]{1,5})(?:[.:)\s]|$)", txt) {
        return false;
    }
    let size = lines.iter().map(|l| l.f("size")).fold(f64::NEG_INFINITY, pmax);
    let heads = cands.iter().filter(|(_, i)| i.tr("size")).map(|(_, i)| i.f("size")).fold(f64::INFINITY, pmin);
    if size >= heads - 0.3 {
        return false;
    }
    let (mut rows, mut cols): (std::collections::BTreeSet<i64>, std::collections::BTreeSet<i64>) = Default::default();
    let mut tx: Vec<String> = vec![];
    for c in t.gl("cells") {
        let x = c.get("paras").map_or(vec![], |p| if p.truthy() { p.seq() } else { vec![] }).iter().flat_map(|p| p.seq()).map(|l| l.st("text").to_string()).collect::<Vec<_>>().join(" ");
        let x = strip(&x).to_string();
        if super::xg::gi(&c, "r") != 0 && !x.is_empty() {
            rows.insert(super::xg::gi(&c, "r"));
            cols.insert(super::xg::gi(&c, "c"));
            tx.push(x);
        }
    }
    let mut n: Vec<usize> = tx.iter().map(|x| clen(x)).collect();
    n.sort();
    rows.len() >= 2 && cols.len() >= 2 && tx.len() as f64 >= 0.6 * ((super::xg::gi(t, "nrows") - 1) * super::xg::gi(t, "ncols")) as f64 && n[n.len() - 1] <= 150 && n[n.len() / 2] <= 40 && !tx.iter().any(|x| is_bullet_char(x.chars().next().unwrap()))
}
fn table_title_rows(elems: &V, cands: &mut Cands) {
    let mut i = 0;
    while i < elems.ll() {
        let e = elems.seq()[i].clone();
        if ty(&e) == "box" {
            table_title_rows(&e.g("kids"), cands);
        }
        if ty(&e) != "table" {
            i += 1;
            continue;
        }
        let t = e.g("table");
        let cells = t.gl("cells");
        let ri = |c: &V, k: &str| match c.g(k) { V::Int(i) => i, _ => panic!() };
        let row0: Vec<V> = cells.iter().filter(|c| ri(c, "r") == 0).cloned().collect();
        let full: Vec<V> = row0.iter().filter(|c| c.tr("paras") && c.gl("paras").iter().any(|p| p.seq().iter().any(|ln| !strip(&ln.st("text")).is_empty()))).cloned().collect();
        let ncols = ri(&t, "ncols");
        let nrows = ri(&t, "nrows");
        let tn = match t.get("ncols") { Some(V::Int(i)) => i, _ => 1 };
        let tr = match t.get("nrows") { Some(V::Int(i)) => i, _ => 1 };
        if (tn < 2 && tr > 1) || full.len() != 1 || (match full[0].get("cs") { Some(V::Int(i)) => i, _ => 1 }) != ncols || (match full[0].get("rs") { Some(V::Int(i)) => i, _ => 1 }) != 1 {
            i += 1;
            continue;
        }
        let c = &full[0];
        let lines: Vec<V> = c.gl("paras").iter().flat_map(|p| p.seq()).filter(|ln| !strip(&ln.st("text")).is_empty()).collect();
        let txt = strip(&lines.iter().map(|l| l.st("text").to_string()).collect::<Vec<_>>().join(" ")).to_string();
        let mk = list_marker(&txt);
        let numbered = numbering_kind(&txt).is_some() || (mk.as_ref().map_or(false, |m| !is_bullet_char(m.chars().next().unwrap())));
        let bold = lines.iter().all(|l| l.fo("weight", 400.0) >= 600.0);
        if lines.len() > 2 || clen(&txt) > 80 || sent_end(&txt) || txt.ends_with(':') || !(numbered || (bold && !hc("pdftitlecell") && !(hc("pdfbanner") && data_banner(&t, &lines, &txt, cands)))) || !pyre::is_search(r"[A-Za-z가-힣]", &txt) || not_title_text(&txt, false) {
            i += 1;
            continue;
        }
        let cb = c.bx("bbox");
        let h = dd(vec![("type", st("text")), ("lines", lst(lines.clone())), ("bbox", c.g("bbox")), ("role", st("heading"))]);
        let mut size = lines[0].g("size");
        for l in &lines {
            if num(&l.g("size")) > num(&size) {
                size = l.g("size");
            }
        }
        let nk = match numbering_kind(&txt) {
            Some(k) => st(k),
            None => if numbered { mk.as_ref().and_then(|m| marker_kind(m)).map_or(V::None, |s| st(&s)) } else { V::None },
        };
        let hinfo = dd(vec![("size", size), ("bold", V::Bool(bold)), ("nk", nk)]);
        h.setk("hinfo", hinfo.clone());
        cands.push((h.clone(), hinfo));
        if nrows <= 1 {
            list_set(elems, i, h);
        } else {
            let nc: Vec<V> = cells.iter().filter(|x| ri(x, "r") > 0).map(|x| x.with(vec![("r", it(ri(x, "r") - 1))])).collect();
            t.setk("cells", lst(nc));
            t.setk("nrows", it(nrows - 1));
            let tb = t.bx("bbox");
            let nb = tuple(vec![fl(tb[0]), fl(cb[3]), fl(tb[2]), fl(tb[3])]);
            t.setk("bbox", nb.clone());
            e.setk("bbox", nb);
            list_insert(elems, i, h);
            i += 1;
        }
        i += 1;
    }
}

fn repeated_labels(laid: &Laid, cands: &mut Cands, n: i64) {
    if n < 4 {
        return;
    }
    let mut occ: Vec<((String, i64, i64), Vec<(i64, V)>)> = vec![];
    let clause_like = |x: Option<&V>| -> bool { x.map_or(false, |x| ty(x) == "text" && x.tr("lines") && clause_head(&lines_join(x))) };
    fn walk(es: &V, pg: &V, occ: &mut Vec<((String, i64, i64), Vec<(i64, V)>)>, clause_like: &dyn Fn(Option<&V>) -> bool) {
        let ev = es.seq();
        for (k, e) in ev.iter().enumerate() {
            if ty(e) == "box" {
                walk(&e.g("kids"), pg, occ, clause_like);
            } else if ty(e) == "text" && role(e) == "heading" {
                let t = pyre::sub(r"\s+", "", &lines_join(e));
                if t.is_empty() || clen(&t) > 40 {
                    continue;
                }
                if hc("pdfchromebody") && clause_like(Some(e)) && !clause_like(ev.get(k + 1)) && !clause_like(if k > 0 { ev.get(k - 1) } else { None }) {
                    continue;
                }
                let (w, h) = (pg.f("w"), pg.f("h"));
                let b = e.bx("bbox");
                let key = (t, round0(b[0] / (0.02 * w)), round0(b[1] / (0.02 * h)));
                let pno = match pg.g("pno") { V::Int(i) => i, _ => panic!() };
                match occ.iter_mut().find(|o| o.0 == key) {
                    Some(o) => o.1.push((pno, e.clone())),
                    None => occ.push((key, vec![(pno, e.clone())])),
                }
            }
        }
    }
    for (pg, es, _) in laid {
        walk(es, pg, &mut occ, &clause_like);
    }
    let mut drop: HashSet<usize> = HashSet::new();
    for (_, v) in &occ {
        let pages: BTreeSet<i64> = v.iter().map(|x| x.0).collect();
        if pages.len() >= 3 && pages.len() as f64 >= 0.25 * n as f64 {
            for (_, e) in v {
                e.setk("role", st("paragraph"));
                e.pop("hinfo");
                drop.insert(pid(e));
            }
        }
    }
    if !drop.is_empty() {
        cands.retain(|c| !drop.contains(&pid(&c.0)));
    }
}
fn mark_raster_text_pages(laid: &Laid) {
    let mut cnt: Vec<i64> = laid.iter().map(|(pg, _, _)| match pg.g("nchars") { V::Int(i) => i, _ => panic!() }).filter(|&n| n > 0).collect();
    cnt.sort();
    let med = if cnt.is_empty() { 0 } else { cnt[cnt.len() / 2] };
    for (pg, elems, _) in laid {
        let nch = match pg.g("nchars") { V::Int(i) => i, _ => panic!() };
        if nch as f64 > 0.03 * med as f64 {
            continue;
        }
        let pa = pg.f("w") * pg.f("h");
        for e in elems.seq() {
            if ty(&e) != "figure" {
                continue;
            }
            let f = e.g("fig");
            let b = f.bx("bbox");
            if f.tr("raster") && (b[2] - b[0]) * (b[3] - b[1]) >= 0.5 * pa {
                f.setk("ocr_needed", V::Bool(true));
            }
        }
    }
}
fn arts_count(es: &[V], arts: &mut BTreeSet<i64>) {
    for e in es {
        let t = ty(e);
        if t == "box" {
            arts_count(&e.gl("kids"), arts);
        } else if t == "text" && e.tr("lines") && numbering_kind(&e.gl("lines")[0].st("text")) == Some("article") {
            if let Some(m) = pyre::m_groups(r"^\s*제\s*(\d+)\s*조", &e.gl("lines")[0].st("text")) {
                arts.insert(dec_int(m[1].as_ref().unwrap()));
            }
        }
    }
}

fn o_bullets(raw: &[V]) {
    let mut hits: Vec<(V, f64, f64)> = vec![];
    for pg in raw {
        for s in pg.gl("segs") {
            let t = s.st("text");
            let c: Vec<char> = t.chars().take(80).collect();
            if c.len() >= 3 && c[0] == 'o' && pyre::is_space(c[1]) && c[1..].iter().any(|x| !pyre::is_space(*x)) {
                let (x, z) = (s.bx("bbox")[0], s.f("size"));
                hits.push((s.clone(), x, z));
            }
        }
    }
    for (s, x, z) in &hits {
        if hits.iter().filter(|o| (o.1 - x).abs() <= 0.5 * z).count() >= 2 {
            let t = s.st("text");
            s.setk("text", st(&format!("\u{25cb}{}", &t[1..])));
        }
    }
}
fn glued_markers(raw: &[V]) {
    const SEQS: [&str; 3] = ["가나다라마바사아자차카타파하", "abcdefghijklmnopqrstuvwxyz", "ABCDEFGHIJKLMNOPQRSTUVWXYZ"];
    let mut lines: Vec<(V, usize, usize, char, usize, bool)> = vec![];
    for pg in raw {
        for s in pg.gl("segs") {
            let t: Vec<char> = s.st("text").chars().collect();
            let mut p = 0;
            while p < t.len() && pyre::is_space(t[p]) {
                p += 1;
            }
            if p + 1 >= t.len() || !(t[p + 1] == '.' || t[p + 1] == ')') {
                continue;
            }
            if let Some(q) = SEQS.iter().position(|x| x.contains(t[p])).filter(|&q| q == 0 || t[p + 1] == ')') {
                let v = SEQS[q].chars().position(|c| c == t[p]).unwrap();
                let glued = t.get(p + 2).map_or(false, |c| !pyre::is_space(*c) && *c != '.' && *c != ')');
                lines.push((s.clone(), q, v, t[p + 1], p + 2, glued));
            }
        }
    }
    if !lines.iter().any(|l| l.5) {
        return;
    }
    let mut groups: Vec<(usize, char, f64, Vec<usize>)> = vec![];
    for (i, l) in lines.iter().enumerate() {
        let (x0, sz) = (l.0.bx("bbox")[0], l.0.f("size"));
        match groups.iter_mut().find(|g| g.0 == l.1 && g.1 == l.3 && (g.2 - x0).abs() <= 0.5 * sz) {
            Some(g) => g.3.push(i),
            None => groups.push((l.1, l.3, x0, vec![i])),
        }
    }
    for (_, _, _, g) in &groups {
        for (i, &k) in g.iter().enumerate() {
            let v = lines[k].2 as i64;
            if (i > 0 && lines[g[i - 1]].2 as i64 == v - 1) || (i + 1 < g.len() && lines[g[i + 1]].2 as i64 == v + 1) {
                if lines[k].5 {
                    let t: Vec<char> = lines[k].0.st("text").chars().collect();
                    let e = lines[k].4;
                    let n: String = t[..e].iter().collect::<String>() + " " + &t[e..].iter().collect::<String>();
                    lines[k].0.setk("text", st(&n));
                }
            }
        }
    }
}

pub fn build(inp: Inp) -> Out {
    reset();
    let raw = &inp.raw;
    let n = inp.n;
    drop_repeated_figures(raw);
    let mut chrome = detect_chrome(raw);
    let mut sizes: Vec<(f64, i64)> = vec![];
    let mut weights: Vec<(f64, i64)> = vec![];
    let nch = |s: &V| match s.g("nchar") { V::Int(i) => i, _ => panic!("nchar") };
    for pg in raw {
        let mut all = pg.gl("segs");
        if let Some(ts) = pg.get("tick_stats") {
            all.extend(ts.seq());
        }
        for s in all {
            counter_add(&mut sizes, round0(s.f("size") * 2.0) as f64 / 2.0, nch(&s));
            counter_add(&mut weights, s.fo("weight", 400.0), nch(&s));
        }
    }
    let flow_n: i64 = sizes.iter().map(|e| e.1).sum();
    let mut tbl_sizes: Vec<(f64, i64)> = vec![];
    let mut tbl_weights: Vec<(f64, i64)> = vec![];
    for pg in raw {
        for t in pg.gl("tables") {
            cell_stats(&t, &mut tbl_sizes, &mut tbl_weights);
        }
    }
    if tbl_sizes.iter().map(|e| e.1).sum::<i64>() > 3 * std::cmp::max(flow_n, 1) {
        for (k, v) in &tbl_sizes {
            counter_add(&mut sizes, *k, *v);
        }
        for (k, v) in &tbl_weights {
            counter_add(&mut weights, *k, *v);
        }
    }
    let body_size = most_common(&sizes).unwrap_or(10.0);
    let body_bold = most_common(&weights).unwrap_or(400.0);
    let mut colors: Vec<(Option<String>, i64)> = vec![];
    for pg in raw {
        let mut all = pg.gl("segs");
        if let Some(ts) = pg.get("tick_stats") {
            all.extend(ts.seq());
        }
        for s in all {
            let c = match s.get("color") { Some(V::Str(x)) => Some(x.to_string()), _ => None };
            match colors.iter_mut().find(|e| e.0 == c) {
                Some(e) => e.1 += nch(&s),
                None => colors.push((c, nch(&s))),
            }
        }
    }
    let mut bc: Option<Option<String>> = None;
    {
        let mut best: Option<&(Option<String>, i64)> = None;
        for e in &colors {
            if best.is_none() || e.1 > best.unwrap().1 {
                best = Some(e);
            }
        }
        if let Some(b) = best {
            bc = Some(b.0.clone());
        }
    }
    with(|s| s.body_color = bc.flatten());
    if hc("pdfgluemark") {
        glued_markers(raw);
    }
    if hc("pdfobullet") {
        o_bullets(raw);
    }
    let mut lex = Lexicon::new();
    for pg in raw {
        for s in pg.gl("segs") {
            lex.add_line(&s.st("text"));
            lex.note_line_end(&s);
        }
        for t in pg.gl("tables") {
            lex_table(&mut lex, &t);
        }
    }
    for pg in raw {
        lex.calibrate_tsp(&pg.gl("segs"));
    }
    let sym = sym_bullet_styles(raw);
    with(|s| s.sym = sym);
    let boxes = real_boxes(raw);
    with(|s| s.boxes = boxes);
    if hc("pdfheadless") {
        headless_tables(raw, &mut chrome);
    }
    let mut laid: Laid = vec![];
    let mut cands: Cands = vec![];
    let empty_chrome: BTreeSet<usize> = BTreeSet::new();
    for pg in raw {
        let pno = match pg.g("pno") { V::Int(i) => i, _ => panic!() };
        let mut toc = toc_rows(pg);
        if toc.len() >= 4 && pg.tr("tables") {
            let segs = pg.gl("segs");
            let mut nr: Vec<i64> = segs.iter().filter(|x| pyre::is_match(r"^\d{1,4}$", &x.st("text")) && toc.iter().any(|&(a, b)| {
                let bb = x.bx("bbox");
                a - 1.0 <= (bb[1] + bb[3]) / 2.0 && (bb[1] + bb[3]) / 2.0 <= b + 1.0
            })).map(|x| round0(x.bx("bbox")[2])).collect();
            nr.sort();
            let edge = nr[nr.len() / 2] as f64;
            let is_toc_tbl = |t: &V| -> bool {
                if !matches!(t.get("kind"), Some(V::Str(s)) if &*s == "aligned") || !matches!(t.get("ncols"), Some(V::Int(2))) {
                    return false;
                }
                let cells = t.gl("cells");
                let last: Vec<&V> = cells.iter().filter(|c| matches!(c.get("c"), Some(V::Int(1)))).collect();
                last.len() as i64 == match t.g("nrows") { V::Int(i) => i, _ => panic!() }
                    && last.iter().all(|c| (c.bx("bbox")[2] - edge).abs() <= 2.0 && pyre::is_match(r"^\d{1,4}$", strip(&c.gl("paras").iter().flat_map(|p| p.seq()).map(|x| x.st("text").to_string()).collect::<Vec<_>>().join(""))))
            };
            let tables = pg.gl("tables");
            let dropt: Vec<V> = tables.iter().filter(|t| is_toc_tbl(t)).cloned().collect();
            if !dropt.is_empty() {
                for t in &dropt {
                    let mut cells = t.gl("cells");
                    cells.sort_by_key(|c| (match c.g("r") { V::Int(i) => i, _ => 0 }, match c.g("c") { V::Int(i) => i, _ => 0 }));
                    for c in cells {
                        for p_ in c.gl("paras") {
                            for x in p_.seq() {
                                pg.g("segs").push(x.copy());
                            }
                        }
                    }
                }
                let kept: Vec<V> = pg.gl("tables").into_iter().filter(|t| !dropt.iter().any(|d| veq(t, d))).collect();
                pg.setk("tables", lst(kept));
                toc = toc_rows(pg);
            }
        }
        let chrome_ids = chrome.get(&pno).unwrap_or(&empty_chrome);
        let (elems, chrome_el) = layout_page(pg, chrome_ids);
        if toc.len() < 4 {
            toc = vec![];
        }
        let (ts, span, multi) = toc_page_styles(&elems, &toc);
        let prev_toc = with(|s| s.prev_toc);
        let tl = toc_label_span(&span, multi, prev_toc);
        let pb = match pg.get("body_size") { Some(V::None) | None => None, Some(v) => Some(num(&v)) };
        classify_blocks(&elems, body_size, body_bold, &mut cands, &toc, pb, ts.as_deref(), &[], tl.as_deref(), true, None, None);
        if hc("pdflabelcluster") {
            r165_label_cluster(&elems.seq(), &mut cands, body_size, pb);
        }
        if hc("pdfaxislabel") {
            r176_axis(&elems.seq(), &mut cands);
        }
        join_toc_rows(&elems);
        with(|s| {
            s.prev_toc = ts.is_some();
            let tx: Vec<V> = elems.seq().into_iter().filter(|x| ty(x) == "text" && !x.tr("fnote")).collect();
            let from = if tx.len() > 20 { tx.len() - 20 } else { 0 };
            s.prev_tail = tx[from..].to_vec();
        });
        laid.push((pg.clone(), elems, chrome_el));
    }
    if hc("pdfissuer") {
        issuer_line(&laid, &mut cands);
    }
    if hc("pdfleadlabel") {
        lead_labels(&laid, &mut cands, body_size);
    }
    if hc("pdfcarryitem") {
        page_break_items(&laid, &mut cands, body_size);
    }
    if !laid.iter().any(|(_, e, _)| has_heading(&e.seq())) {
        centred_title(&laid, &mut cands);
    }
    let pages_elems: Vec<V> = laid.iter().map(|(_, e, _)| e.clone()).collect();
    cross_page_heads(&pages_elems, &mut cands);
    continue_head_series(&pages_elems, &mut cands);
    let mut arts: BTreeSet<i64> = BTreeSet::new();
    for (_, es, _) in &laid {
        arts_count(&es.seq(), &mut arts);
    }
    with(|s| s.statute = arts.len() >= 3);
    cross_page_paras(&laid, body_size, &mut lex);
    let olmap = outline_map(&inp.outline);
    let mut olpages: HashMap<String, Vec<Option<i64>>> = HashMap::new();
    for (_l, t, p) in &inp.outline {
        olpages.entry(olkey(t)).or_default().push(*p);
    }
    if olmap.len() >= 3 {
        let at_bookmark = |key: &str, pno: i64| -> bool {
            let ps: Vec<Option<i64>> = match olpages.get(key) { Some(v) if !v.is_empty() => v.clone(), _ => vec![None] };
            ps.iter().any(|q| q.map_or(true, |q| (q - pno).abs() <= 1))
        };
        fn heading_keys(es: &[V], acc: &mut HashSet<String>) {
            for e in es {
                if ty(e) == "box" {
                    heading_keys(&e.gl("kids"), acc);
                } else if ty(e) == "text" && role(e) == "heading" {
                    acc.insert(olkey(&lines_join(e)));
                }
            }
        }
        fn count_heads(es: &[V], n: &mut HashMap<String, usize>) {
            for e in es {
                if ty(e) == "box" {
                    count_heads(&e.gl("kids"), n);
                } else if ty(e) == "text" && role(e) == "heading" {
                    *n.entry(olkey(&lines_join(e))).or_insert(0) += 1;
                }
            }
        }
        let mut nhead: HashMap<String, usize> = HashMap::new();
        for (_, es, _) in &laid {
            count_heads(&es.seq(), &mut nhead);
        }
        let once = hc("pdfolonce");
        for (pg, elems, _) in &laid {
            let pno = match pg.g("pno") { V::Int(i) => i, _ => panic!() };
            with(|s| s.curp = pno);
            let mut have = HashSet::new();
            heading_keys(&elems.seq(), &mut have);
            fn promote(es: &[V], have: &HashSet<String>, olmap: &OlMap, at_bm: &dyn Fn(&str, i64) -> bool, cands: &mut Cands, once: bool, nhead: &mut HashMap<String, usize>, olpages: &HashMap<String, Vec<Option<i64>>>) {
                for e in es {
                    if ty(e) == "box" {
                        promote(&e.gl("kids"), have, olmap, at_bm, cands, once, nhead, olpages);
                    } else if ty(e) == "text" && matches!(role(e).as_str(), "paragraph" | "list item") && e.gl("lines").len() <= 2 && !e.tr("toc") {
                        let t = lines_join(e);
                        let k = olkey(&t);
                        let curp = with(|s| s.curp);
                        if clen(&t) <= 100 && olmap.contains_key(&k) && !have.contains(&k) && at_bm(&k, curp) && !pyre::is_match(r"^\s*[$€£¥₩]\s*\d[\d.,\s]*$", &t) && !(once && nhead.get(&k).copied().unwrap_or(0) >= olpages.get(&k).map_or(0, |v| v.len())) {
                            *nhead.entry(k.clone()).or_insert(0) += 1;
                            e.setk("role", st("heading"));
                            let lines = e.gl("lines");
                            let sz = lines.iter().map(|l| l.f("size")).fold(f64::NEG_INFINITY, pmax);
                            let nk = numbering_kind(&t).map_or(V::None, st);
                            let info = dd(vec![("size", fl(sz)), ("bold", V::Bool(true)), ("nk", nk)]);
                            e.setk("hinfo", info.clone());
                            cands.push((e.clone(), info));
                        }
                    }
                }
            }
            promote(&elems.seq(), &have, &olmap, &at_bookmark, &mut cands, once, &mut nhead, &olpages);
            fn join_split(es: &V, olmap: &OlMap, at_bm: &dyn Fn(&str, i64) -> bool, cands: &mut Cands) {
                let mut i = 0;
                while i < es.ll() {
                    let e = es.seq()[i].clone();
                    if ty(&e) == "box" {
                        join_split(&e.g("kids"), olmap, at_bm, cands);
                    } else if ty(&e) == "text" && matches!(role(&e).as_str(), "heading" | "paragraph" | "list item") && !e.tr("toc") {
                        let n = es.ll();
                        for j in i + 1..std::cmp::min(i + 4, n) {
                            let f = es.seq()[j].clone();
                            if ty(&f) != "text" || !matches!(role(&f).as_str(), "heading" | "paragraph" | "list item") || f.tr("toc") || !(role(&e) == "heading" || role(&f) == "heading") {
                                continue;
                            }
                            let (a, b) = (e.bx("bbox"), f.bx("bbox"));
                            let h = pmin(a[3] - a[1], b[3] - b[1]);
                            let mut all = e.gl("lines");
                            all.extend(f.gl("lines"));
                            let size = all.iter().map(|l| l.f("size")).fold(f64::NEG_INFINITY, pmax);
                            if pmin(a[3], b[3]) - pmax(a[1], b[1]) < 0.6 * h || !(0.0 <= b[0] - a[2] && b[0] - a[2] <= 12.0 * size) {
                                continue;
                            }
                            let t = all.iter().map(|l| l.st("text").to_string()).collect::<Vec<_>>().join(" ");
                            let k = olkey(&t);
                            let curp = with(|s| s.curp);
                            if clen(&t) <= 100 && olmap.contains_key(&k) && at_bm(&k, curp) && olkey(&lines_join(&e)) != k && olkey(&lines_join(&f)) != k {
                                e.setk("lines", lst(all.clone()));
                                e.setk("bbox", lst(vec![fl(pmin(a[0], b[0])), fl(pmin(a[1], b[1])), fl(pmax(a[2], b[2])), fl(pmax(a[3], b[3]))]));
                                e.setk("role", st("heading"));
                                let info = dd(vec![("size", fl(size)), ("bold", V::Bool(true)), ("nk", numbering_kind(&t).map_or(V::None, st))]);
                                e.setk("hinfo", info.clone());
                                cands.retain(|c| !c.0.ptr_eq(&f) && !c.0.ptr_eq(&e));
                                cands.push((e.clone(), info));
                                list_del(es, j);
                                break;
                            }
                        }
                    }
                    i += 1;
                }
            }
            join_split(elems, &olmap, &at_bookmark, &mut cands);
        }
    }
    if hc("pdfrowjoin") {
        join_cut_rows(&laid);
    }
    for (_, es, _) in &laid {
        table_title_rows(es, &mut cands);
    }
    let mut pos: HashMap<usize, usize> = HashMap::new();
    fn walk_pos(es: &[V], pos: &mut HashMap<usize, usize>) {
        for e in es {
            let l = pos.len();
            pos.entry(pid(e)).or_insert(l);
            if ty(e) == "box" {
                walk_pos(&e.gl("kids"), pos);
            }
        }
    }
    for (_, es, _) in &laid {
        walk_pos(&es.seq(), &mut pos);
    }
    let plen = pos.len();
    cands.sort_by_key(|c| *pos.get(&pid(&c.0)).unwrap_or(&plen));
    repeated_labels(&laid, &mut cands, n);
    if hc("pdfheadcont") {
        cont_heads(&mut cands, &olmap);
    }
    let snap: Option<HashMap<usize, Vec<(&'static str, V)>>> = if hc("pdfleafrun") {
        Some(cands.iter().map(|c| (pid(&c.0), match &c.1 { V::Dict(d) => d.borrow().clone(), _ => panic!() })).collect())
    } else {
        None
    };
    assign_levels(&mut cands, &inp.outline, n);
    if let Some(snap) = &snap {
        if leaf_runs(&laid, &mut cands, &olmap, 2) != 0 {
            for c in cands.iter() {
                if let V::Dict(d) = &c.1 {
                    *d.borrow_mut() = snap[&pid(&c.0)].clone();
                }
            }
            assign_levels(&mut cands, &inp.outline, n);
        }
    }
    if hc("pdfparts") {
        part_titles(&laid, &mut cands);
    }
    if hc("pdftitlerun") {
        title_runs(&mut cands);
    }
    if hc("pdfrunparent") {
        run_parents(&mut cands);
    }
    if hc("pdfinvtitle") {
        inverted_titles(&mut cands);
    }
    if hc("pdflonehead") {
        lone_heads(&laid, &mut cands, &olmap, body_size);
    }
    if hc("pdftabcap") {
        drop_captions(&mut cands);
    }
    if hc("pdfoffmargin") {
        off_margin_heads(&laid, &mut cands);
    }
    if hc("pdfendhead") {
        end_heads(&laid, &mut cands);
    }
    if hc("pdfnohead") {
        title_sublines(&laid, &mut cands, &olmap);
    }
    web_capture_window(&laid);
    let mut b = Builder { lex, next_id: 1, carry: vec![], carry_size: None, carry_pg: None, carry_pp: None, iconfig_area: inp.iconfig_area, figvlm: inp.figvlm };
    mark_raster_text_pages(&laid);
    let mut kids: Vec<V> = vec![];
    let mut page_mds: Vec<(i64, String)> = vec![];
    let mut page_mds_x: Vec<(i64, String)> = vec![];
    let mut soft: BTreeSet<i64> = BTreeSet::new();
    for (pg, elems, chrome_el) in &laid {
        let (w, h) = (pg.f("w"), pg.f("h"));
        let pno = match pg.g("pno") { V::Int(i) => i, _ => panic!() };
        for c in chrome_el.seq() {
            if ty(&c) == "header" {
                kids.push(b.text_el(&c, pno, h, "header", vec![]));
            }
        }
        let (jout, mout) = to_json_md(&mut b, elems, pno, w, h, true);
        kids.extend(jout);
        for c in chrome_el.seq() {
            if ty(&c) == "footer" {
                kids.push(b.text_el(&c, pno, h, "footer", vec![]));
            }
        }
        page_mds.push((pno, mout.iter().filter(|m| !strip(&m.text).is_empty()).map(|m| m.text.clone()).collect::<Vec<_>>().join("\n\n")));
        page_mds_x.push((pno, mout.iter().map(|m| m.alt.clone().unwrap_or_else(|| m.text.clone())).filter(|a| !strip(a).is_empty()).collect::<Vec<_>>().join("\n\n")));
        let lead = edge_leaf(&elems.seq(), false);
        if lead.map_or(false, |l| l.tr("xprev")) {
            soft.insert(pno);
        }
    }
    let sizes_map: std::collections::BTreeMap<i64, (i64, i64)> = laid.iter().map(|(pg, _, _)| (match pg.g("pno") { V::Int(i) => i, _ => panic!() }, (round0(pg.f("w")), round0(pg.f("h"))))).collect();
    continue_tables(&kids, &mut page_mds, body_size, &mut b, &mut page_mds_x, &sizes_map);
    let doc = dd(vec![
        ("file name", st(&inp.file_name)),
        ("number of pages", it(n)),
        ("author", V::None),
        ("title", V::None),
        ("creation date", V::None),
        ("modification date", V::None),
        ("kids", lst(kids)),
    ]);
    let doc = jsonable(&doc);
    Out { doc, page_mds, page_mds_x, soft }
}

pub fn jsonable(v: &V) -> V {
    match v {
        V::Dict(d) => dict(d.borrow().iter().filter(|(k, _)| !k.starts_with('_')).map(|(k, x)| (*k, jsonable(x))).collect()),
        V::List(_) | V::Tuple(_) => list(v.seq().iter().map(jsonable).collect()),
        V::Float(f) => V::Float(roundn(*f, 3)),
        o => o.clone(),
    }
}

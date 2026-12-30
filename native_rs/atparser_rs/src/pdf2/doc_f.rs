// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use super::doc_a::*;
use super::doc_b::*;
use super::doc_e::*;
use super::geom::*;
use super::h::*;
use super::lex::*;
use super::pyre;
use super::st::*;
use std::collections::{BTreeMap, HashSet};

pub fn esc(t: &str) -> String {
    t.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}
pub fn pdf_bbox(b: &Bb, h: f64) -> V {
    lst(vec![fl(roundn(b[0], 3)), fl(roundn(h - b[3], 3)), fl(roundn(b[2], 3)), fl(roundn(h - b[1], 3))])
}
#[derive(Clone, Debug)]
pub struct Md {
    pub text: String,
    pub alt: Option<String>,
}
pub type Carry = Vec<(Option<String>, f64)>;

pub struct Builder {
    pub lex: Lexicon,
    pub next_id: i64,
    pub carry: Carry,
    pub carry_size: Option<f64>,
    pub carry_pg: Option<(i64, Carry)>,
    pub carry_pp: Option<(i64, usize, Carry)>,
    pub iconfig_area: f64,
    pub figvlm: bool,
}
impl Builder {
    pub fn nid(&mut self) -> i64 {
        let i = self.next_id;
        self.next_id += 1;
        i
    }
    pub fn text_of(&mut self, lines: &[V]) -> String {
        let t = self.lex.join_lines_d(lines);
        if (t.contains("....") || t.contains(". . . .") || t.contains("\u{2026}\u{2026}") || t.contains("\u{b7}\u{b7}\u{b7}\u{b7}")) && hc("pdfleader") {
            return pyre::sub("\\s*(?:[.\u{2026}\u{b7}]\\s?){6,}\\s*(?=(?:\\d{1,4}|[ivxlc]{1,6})(?:\\s|$))", " ... ", &t);
        }
        t
    }
    pub fn text_el(&mut self, blk: &V, pno: i64, h: f64, typ: &str, extra: Vec<(&str, V)>) -> V {
        let lines = blk.gl("lines");
        let l0 = &lines[0];
        let id = self.nid();
        let content = self.text_of(&lines);
        let el = dd(vec![
            ("type", st(typ)),
            ("id", it(id)),
            ("page number", it(pno)),
            ("bounding box", pdf_bbox(&blk.bx("bbox"), h)),
            ("font", l0.get("font").unwrap_or(st(""))),
            ("font size", l0.get("size").unwrap_or(it(0))),
            ("text color", l0.get("color").unwrap_or(st("[0.0]"))),
            ("content", st(&content)),
        ]);
        for (k, v) in extra {
            el.setk(k, v);
        }
        el
    }
    pub fn table_el(&mut self, t: &V, pno: i64, h: f64) -> V {
        let cells = t.gl("cells");
        let mut rows: BTreeMap<i64, Vec<V>> = BTreeMap::new();
        for c in &cells {
            let r = match c.g("r") { V::Int(i) => i, _ => panic!() };
            rows.entry(r).or_default().push(c.clone());
        }
        let mut jrows = vec![];
        for (r, mut rc) in rows {
            rc.sort_by_key(|c| match c.g("c") { V::Int(i) => i, _ => panic!() });
            let mut jcells = vec![];
            for c in &rc {
                let mut kids: Vec<V> = vec![];
                if let Some(paras) = c.get("paras") {
                    for p in paras.seq() {
                        let pl = p.seq();
                        if pl.is_empty() {
                            continue;
                        }
                        let txt = self.lex.join_lines_d(&pl);
                        let mk = item_marker(&txt);
                        let id = self.nid();
                        let bbs: Vec<Bb> = pl.iter().map(|l| l.bx("bbox")).collect();
                        kids.push(dd(vec![
                            ("type", st(if mk.is_some() { "list item" } else { "paragraph" })),
                            ("id", it(id)),
                            ("page number", it(pno)),
                            ("bounding box", pdf_bbox(&union_all(&bbs).unwrap(), h)),
                            ("font", pl[0].get("font").unwrap_or(st(""))),
                            ("font size", pl[0].get("size").unwrap_or(it(0))),
                            ("content", st(&txt)),
                        ]));
                    }
                }
                if let Some(subs) = c.get("tables") {
                    for sub in subs.seq() {
                        let e = self.table_el(&sub, pno, h);
                        kids.push(e);
                    }
                }
                let cb = c.bx("bbox");
                if let Some(cf) = t.get("cell_figs") {
                    for fbv in cf.seq() {
                        let fb = to_bb(&fbv);
                        let (cx, cy) = ((fb[0] + fb[2]) / 2.0, (fb[1] + fb[3]) / 2.0);
                        if cb[0] <= cx && cx <= cb[2] && cb[1] <= cy && cy <= cb[3] {
                            let w = t.get("_pw");
                            let wv = w.as_ref().map(|v| if v.truthy() { num(v) } else { 0.0 }).unwrap_or(0.0);
                            let id = self.nid();
                            let rel = if wv != 0.0 { st(&format!("{:.3},{:.3},{:.3},{:.3}", pmax(0.0, fb[0] / wv), pmax(0.0, fb[1] / h), pmin(1.0, fb[2] / wv), pmin(1.0, fb[3] / h))) } else { V::None };
                            let im = dd(vec![("type", st("image")), ("id", it(id)), ("page number", it(pno)), ("bounding box", pdf_bbox(&fb, h)), ("image kind", st("raster")), ("content", st("")), ("_top", fl(fb[1])), ("_rel", rel)]);
                            let mut at = kids.len();
                            for (i, k) in kids.iter().enumerate() {
                                let kt = match k.get("_top") {
                                    Some(v) => num(&v),
                                    None => match k.get("bounding box") { Some(b) if b.truthy() => h - num(&b.seq()[3]), _ => 0.0 },
                                };
                                if kt > fb[1] {
                                    at = i;
                                    break;
                                }
                            }
                            kids.insert(at, im);
                        }
                    }
                }
                let id = self.nid();
                jcells.push(dd(vec![
                    ("type", st("table cell")),
                    ("id", it(id)),
                    ("page number", it(pno)),
                    ("bounding box", pdf_bbox(&cb, h)),
                    ("row number", it(match c.g("r") { V::Int(i) => i, _ => panic!() } + 1)),
                    ("column number", it(match c.g("c") { V::Int(i) => i, _ => panic!() } + 1)),
                    ("row span", c.g("rs")),
                    ("column span", c.g("cs")),
                    ("is_header", V::Bool(c.tr("header"))),
                    ("kids", lst(kids)),
                ]));
            }
            let id = self.nid();
            jrows.push(dd(vec![("type", st("table row")), ("row number", it(r + 1)), ("id", it(id)), ("cells", lst(jcells))]));
        }
        let id = self.nid();
        dd(vec![
            ("type", st("table")),
            ("id", it(id)),
            ("page number", it(pno)),
            ("bounding box", pdf_bbox(&t.bx("bbox"), h)),
            ("number of rows", t.g("nrows")),
            ("number of columns", t.g("ncols")),
            ("table kind", t.get("kind").unwrap_or(st(""))),
            ("rows", lst(jrows)),
            ("_hweak", V::Bool(t.tr("_hweak"))),
        ])
    }
}

struct LNode {
    nodes: Vec<(Option<V>, V, Vec<usize>)>,
    last: Option<i64>,
    x: Option<f64>,
}
fn new_l(arena: &mut Vec<LNode>) -> usize {
    arena.push(LNode { nodes: vec![], last: None, x: None });
    arena.len() - 1
}
fn new_in(arena: &mut Vec<LNode>, roots: &mut Vec<usize>, path: &Vec<(Option<String>, usize)>) -> usize {
    let c = new_l(arena);
    if let Some(&(_, p)) = path.last() {
        arena[p].nodes.last_mut().unwrap().2.push(c);
    } else {
        roots.push(c);
    }
    c
}
fn mkind_opt(e: &V) -> Option<String> {
    match e.get("mkind") {
        Some(V::Str(s)) => Some(s.to_string()),
        _ => None,
    }
}
fn build_l(arena: &mut Vec<LNode>, b: &mut Builder, c: usize, pno: i64, h: f64) -> Vec<(V, Bb)> {
    let nodes_n = arena[c].nodes.len();
    let mut promoted: Vec<(V, Bb)> = vec![];
    for k in 0..nodes_n {
        if arena[c].nodes[k].0.is_none() {
            let kids = arena[c].nodes[k].2.clone();
            for x in kids {
                promoted.extend(build_l(arena, b, x, pno, h));
            }
        }
    }
    let real: Vec<usize> = (0..nodes_n).filter(|&k| arena[c].nodes[k].0.is_some()).collect();
    if real.is_empty() {
        return promoted;
    }
    let mut its: Vec<V> = vec![];
    let mut els: Vec<V> = vec![];
    let mut kid_bbs: Vec<Bb> = vec![];
    for &k in &real {
        let (item, el, kids_ids) = arena[c].nodes[k].clone();
        let mut kk: Vec<V> = vec![];
        for x in kids_ids {
            for (d, bb) in build_l(arena, b, x, pno, h) {
                kk.push(d);
                kid_bbs.push(bb);
            }
        }
        el.setk("kids", lst(kk));
        its.push(item.unwrap());
        els.push(el);
    }
    let mut allb: Vec<Bb> = its.iter().map(|i| i.bx("bbox")).collect();
    allb.extend(kid_bbs);
    let u = union_all(&allb).unwrap();
    let id = b.nid();
    let unordered = its.iter().all(|i| mkind_opt(i).map_or(false, |m| !m.is_empty() && m.starts_with("bullet")));
    let n = els.len() as i64;
    let d = dd(vec![
        ("type", st("list")),
        ("id", it(id)),
        ("page number", it(pno)),
        ("bounding box", pdf_bbox(&u, h)),
        ("numbering style", st(if unordered { "unordered" } else { "ordered" })),
        ("number of list items", it(n)),
        ("list items", lst(els)),
    ]);
    let mut out = vec![(d, u)];
    out.extend(promoted);
    out
}
const LIST_EDGE: f64 = 0.3;
pub fn nest_lists(b: &mut Builder, items: &[V], pno: i64, h: f64, seed: Option<&Carry>) -> Vec<V> {
    let mut arena: Vec<LNode> = vec![];
    let mut roots: Vec<usize> = vec![];
    let mut path: Vec<(Option<String>, usize)> = vec![];
    let mut rom: std::collections::BTreeSet<usize> = Default::default();
    if hc("pdfroman") {
        let mks: Vec<Option<String>> = items.iter().map(|x| list_marker(&x.gl("lines")[0].st("text"))).collect();
        for (q, m1) in mks.iter().enumerate() {
            if let Some(m1) = m1 {
                if islower_c(m1.chars().next().unwrap()) || (m1.starts_with('(') && m1.chars().nth(1).map_or(false, islower_c)) {
                    let any = [q as i64 - 1, q as i64 + 1].iter().any(|&r| 0 <= r && (r as usize) < mks.len() && roman_step_pub(Some(m1), mks[r as usize].as_deref()));
                    if any {
                        rom.insert(q);
                    }
                }
            }
        }
    }
    let seed_ne = seed.map_or(false, |s| !s.is_empty());
    let i0k = mkind_opt(&items[0]);
    let i0sz = items[0].gl("lines").iter().map(|l| l.f("size")).fold(f64::NEG_INFINITY, pmax);
    if seed_ne && rom.is_empty() && hc("pdfladdercarry") {
        let s = seed.unwrap();
        let x0 = items[0].bx("bbox")[0];
        if let Some(ix) = s.iter().position(|(sk, _)| *sk == i0k) {
            if ix > 0 && (s[ix].1 - x0).abs() <= 1.5 * i0sz {
                for (sk, sx) in &s[..=ix] {
                    let ph = new_l(&mut arena);
                    arena[ph].nodes.push((None, dd(vec![("kids", lst(vec![]))]), vec![])); arena[ph].x = Some(*sx);
                    if let Some(&(_, p)) = path.last() {
                        arena[p].nodes.last_mut().unwrap().2.push(ph);
                    } else {
                        roots.push(ph);
                    }
                    path.push((sk.clone(), ph));
                }
            }
        }
    }
    if seed_ne && path.is_empty() && rom.is_empty() && hc("pdfladdercarry") && hc("pdfcarryx") && !seed.unwrap().iter().any(|(sk, _)| *sk == i0k) {
        let x0 = items[0].bx("bbox")[0];
        let lv: Vec<&(Option<String>, f64)> = seed.unwrap().iter().filter(|(_, sx)| *sx < x0 - 0.8 * i0sz).collect();
        if !lv.is_empty() && x0 - lv[lv.len() - 1].1 <= 5.0 * i0sz && list_marker(&items[0].gl("lines")[0].st("text")).as_deref().map_or(false, super::doc_d::marker_is_initial) {
            for (sk, sx) in lv {
                let ph = new_l(&mut arena);
                arena[ph].nodes.push((None, dd(vec![("kids", lst(vec![]))]), vec![])); arena[ph].x = Some(*sx);
                if let Some(&(_, p)) = path.last() {
                    arena[p].nodes.last_mut().unwrap().2.push(ph);
                } else {
                    roots.push(ph);
                }
                path.push((sk.clone(), ph));
            }
        }
    }
    if seed_ne && path.is_empty() && rom.is_empty() && hc("pdfladderlow") {
        let s = seed.unwrap();
        if i0k.as_ref().map_or(false, |m| !m.is_empty()) && s.last().unwrap().0 != i0k && !s.iter().any(|(sk, _)| *sk == i0k) {
            let m0 = i0k.clone().unwrap();
            let sl = s.last().unwrap().0.clone().unwrap_or_default();
            let g0 = csl(&m0, -1, None);
            let gs = csl(&sl, -1, None);
            if m0.starts_with("bullet:") && sl.starts_with("bullet:") && in_str(&gs, "□■◆◇▣❏❑◼◻") && in_str(&g0, "○●◎ㅇ-•·∙▪▫‣*") && items[0].bx("bbox")[0] >= s.last().unwrap().1 - 0.5 * i0sz {
                for (sk, sx) in s {
                    let ph = new_l(&mut arena);
                    arena[ph].nodes.push((None, dd(vec![("kids", lst(vec![]))]), vec![])); arena[ph].x = Some(*sx);
                    if let Some(&(_, p)) = path.last() {
                        arena[p].nodes.last_mut().unwrap().2.push(ph);
                    } else {
                        roots.push(ph);
                    }
                    path.push((sk.clone(), ph));
                }
            }
        }
    }
    let isz = |x: &V| x.gl("lines").iter().map(|l| l.f("size")).fold(f64::NEG_INFINITY, pmax);
    let mut stars: HashSet<usize> = HashSet::new();
    if hc("pdfstarnote") {
        let mut big = if seed_ne { b.carry_size } else { None };
        for (q, x) in items.iter().enumerate() {
            let z = isz(x);
            if mkind_opt(x).as_deref() == Some("bullet:*") && big.map_or(false, |g| z <= 0.93 * g) {
                stars.insert(q);
            } else {
                big = Some(z);
            }
        }
        b.carry_size = big;
    }
    let mut by_ind = false;
    if hc("pdfbulind") {
        let mut inn: Vec<&V> = items.iter().enumerate().filter(|(q, _)| !stars.contains(q)).map(|x| x.1).collect();
        if inn.is_empty() {
            inn = items.iter().collect();
        }
        let xs: Vec<f64> = inn.iter().map(|x| x.bx("bbox")[0]).collect();
        let n = n_clusters(&xs, 0.35 * isz(inn[0]));
        let ce: Vec<f64> = inn.iter().map(|x| { let q = x.bx("bbox"); q[0] + q[2] }).collect();
        let span = ce.iter().cloned().fold(f64::NEG_INFINITY, pmax) - ce.iter().cloned().fold(f64::INFINITY, pmin);
        by_ind = inn.len() >= 3 && 2 <= n && n <= std::cmp::max(3, inn.len() / 2) && n < inn.len() && !(span <= 4.0);
    }
    let note = || Some("note*".to_string());
    for (q, itm) in items.iter().enumerate() {
        if path.last().map_or(false, |p| p.0 == note()) && !stars.contains(&q) {
            path.pop();
        }
        if stars.contains(&q) {
            if q == 0 && seed_ne {
                roots.clear();
                path.clear();
                for (sk, sx) in seed.unwrap() {
                    let ph = new_l(&mut arena);
                    arena[ph].nodes.push((None, dd(vec![("kids", lst(vec![]))]), vec![])); arena[ph].x = Some(*sx);
                    if let Some(&(_, p)) = path.last() {
                        arena[p].nodes.last_mut().unwrap().2.push(ph);
                    } else {
                        roots.push(ph);
                    }
                    path.push((sk.clone(), ph));
                }
            }
            if !path.last().map_or(false, |p| p.0 == note()) {
                let c = new_in(&mut arena, &mut roots, &path);
                path.push((note(), c));
            }
            let c = path.last().unwrap().1;
            let el = b.text_el(itm, pno, h, "list item", vec![]);
            el.setk("kids", lst(vec![]));
            arena[c].nodes.push((Some(itm.clone()), el, vec![]));
            itm.setk("_depth", it(path.len() as i64 - 1));
            continue;
        }
        let mut k = mkind_opt(itm);
        let mk = list_marker(&itm.gl("lines")[0].st("text"));
        let init = mk.as_deref().map_or(false, super::doc_d::marker_is_initial);
        let v = mk.as_deref().and_then(marker_value);
        let ibb = itm.bx("bbox");
        if rom.contains(&q) {
            k = Some("romanlow".to_string());
            if !path.iter().any(|(pk, _)| *pk == k) {
                let x0 = ibb[0];
                let sz = itm.gl("lines").iter().map(|l| l.f("size")).fold(f64::NEG_INFINITY, pmax);
                let mut keep = 0;
                if let Some(&(_, pl)) = path.last() {
                    if !arena[pl].nodes.is_empty() && arena[pl].nodes.last().unwrap().0.as_ref().unwrap().bx("bbox")[0] < x0 - 0.5 * sz {
                        for (lv, (_, cl)) in path.iter().enumerate() {
                            if !arena[*cl].nodes.is_empty() && arena[*cl].nodes.last().unwrap().0.as_ref().unwrap().bx("bbox")[0] < x0 - 0.5 * sz {
                                keep = lv + 1;
                            }
                        }
                    }
                }
                path.truncate(keep);
                let c = new_in(&mut arena, &mut roots, &path);
                path.push((k.clone(), c));
                let el = b.text_el(itm, pno, h, "list item", vec![]);
                el.setk("kids", lst(vec![]));
                arena[c].nodes.push((Some(itm.clone()), el, vec![]));
                arena[c].last = None;
                itm.setk("_depth", it(path.len() as i64 - 1));
                continue;
            }
        }
        let mut idx = path.iter().position(|(pk, _)| *pk == k);
        if idx.is_some() && by_ind && k.as_ref().map_or(false, |s| !s.is_empty()) {
            let (x0, sz) = (ibb[0], isz(itm));
            let xs: Vec<Option<f64>> = path.iter().map(|(_, pc)| arena[*pc].nodes.last().and_then(|n| n.0.as_ref().map(|v| v.bx("bbox")[0]))).collect();
            let up = (0..path.len()).filter(|&x| xs[x].map_or(false, |v| v < x0 - 0.8 * sz)).max();
            let same: Vec<usize> = (0..path.len()).filter(|&x| path[x].0 == k && xs[x].is_some()).collect();
            let mut nest = false;
            if !same.is_empty() {
                let mut near = same[0];
                for &x in &same {
                    let (a, b) = ((xs[x].unwrap() - x0).abs(), (xs[near].unwrap() - x0).abs());
                    if a < b || (a == b && x > near) {
                        near = x;
                    }
                }
                if (xs[near].unwrap() - x0).abs() <= 0.8 * sz {
                    idx = Some(near);
                } else {
                    nest = true;
                }
            } else {
                nest = true;
            }
            if nest {
                if let Some(u) = up {
                    let top = same.iter().max().copied().unwrap_or(idx.unwrap());
                    if u >= top && init && x0 - xs[u].unwrap() <= 5.0 * sz && q > 0 && ibb[1] > items[q - 1].bx("bbox")[1] {
                        path.truncate(u + 1);
                        let c = new_in(&mut arena, &mut roots, &path);
                        path.push((k.clone(), c));
                        let el = b.text_el(itm, pno, h, "list item", vec![]);
                        el.setk("kids", lst(vec![]));
                        arena[c].nodes.push((Some(itm.clone()), el, vec![]));
                        arena[c].last = v;
                        itm.setk("_depth", it(path.len() as i64 - 1));
                        continue;
                    }
                }
            }
        }
        let c: usize;
        if let Some(idx) = idx {
            path.truncate(idx + 1);
            let mut cc = path[idx].1;
            if init && v == Some(1) && arena[cc].last.map_or(false, |l| l > 1) {
                path.truncate(idx);
                cc = new_in(&mut arena, &mut roots, &path);
                path.push((k.clone(), cc));
            }
            c = cc;
        } else if path.is_empty() || !init {
            path.clear();
            c = new_in(&mut arena, &mut roots, &path);
            path.push((k.clone(), c));
        } else {
            if hc("pdflistx") && rom.is_empty() {
                let (x0, sz) = (ibb[0], isz(itm));
                let xs: Vec<Option<f64>> = path.iter().map(|(_, pc)| arena[*pc].nodes.last().and_then(|n| n.0.as_ref().map(|v| v.bx("bbox")[0])).or(arena[*pc].x)).collect();
                if xs[xs.len() - 1].map_or(false, |v| v > x0 + LIST_EDGE * sz) && q > 0 && ibb[1] > items[q - 1].bx("bbox")[1] {
                    while !path.is_empty() && xs[path.len() - 1].map_or(false, |v| v > x0 + LIST_EDGE * sz) {
                        path.pop();
                    }
                    if !path.is_empty() && xs[path.len() - 1].map_or(false, |v| (v - x0).abs() <= LIST_EDGE * sz) {
                        path.pop();
                    }
                }
            }
            if !rom.is_empty() && path.last().map_or(false, |p| p.0.as_deref() == Some("romanlow")) {
                path.clear();
            }
            c = new_in(&mut arena, &mut roots, &path);
            path.push((k.clone(), c));
        }
        let el = b.text_el(itm, pno, h, "list item", vec![]);
        el.setk("kids", lst(vec![]));
        arena[c].nodes.push((Some(itm.clone()), el, vec![]));
        arena[c].last = v;
        itm.setk("_depth", it(path.len() as i64 - 1));
    }
    let mut out: Vec<V> = vec![];
    for r in roots.clone() {
        for (d, _) in build_l(&mut arena, b, r, pno, h) {
            out.push(d);
        }
    }
    if hc("pdfnoteflat") {
        for itm in items {
            if mkind_opt(itm).as_deref() == Some("bullet:※") {
                itm.setk("_depth", it(0));
            }
        }
    }
    b.carry = path
        .iter()
        .filter(|x| x.0.as_deref() != Some("note*"))
        .map(|(pk, pc)| {
            let xs: Vec<f64> = arena[*pc].nodes.iter().filter(|n| n.0.is_some()).map(|n| n.0.as_ref().unwrap().bx("bbox")[0]).collect();
            (pk.clone(), if xs.is_empty() { arena[*pc].x.unwrap_or(0.0) } else { *xs.last().unwrap() })
        })
        .collect();
    out
}
fn n_clusters(vals: &[f64], tol: f64) -> usize {
    let mut v = vals.to_vec();
    v.sort_by(|a, b| a.partial_cmp(b).unwrap());
    if v.is_empty() { 0 } else { 1 + v.windows(2).filter(|w| w[1] - w[0] > tol).count() }
}
fn in_str(s: &str, set: &str) -> bool {
    set.contains(s)
}
pub fn roman_step_pub(m1: Option<&str>, m2: Option<&str>) -> bool {
    let (m1, m2) = roman_par(m1, m2);
    let rv = |s: &str| -> Option<i64> { ["i", "ii", "iii", "iv", "v", "vi", "vii", "viii", "ix", "x", "xi", "xii"].iter().position(|x| *x == s).map(|p| p as i64 + 1) };
    let a = rv(&lower(m1.unwrap_or("").trim_end_matches(['.', ')'])));
    let b = rv(&lower(m2.unwrap_or("").trim_end_matches(['.', ')'])));
    match (a, b) {
        (Some(a), Some(b)) => (a - b).abs() == 1 && s_islower(&csl(m1.unwrap(), 0, Some(1))) && s_islower(&csl(m2.unwrap(), 0, Some(1))),
        _ => false,
    }
}
pub fn count_li(lists: &[V]) -> usize {
    lists.iter().map(|l| l.gl("list items").iter().map(|li| 1 + count_li(&li.get("kids").map_or(vec![], |k| if k.truthy() { k.seq() } else { vec![] }))).sum::<usize>()).sum()
}

pub fn merge_title_splits(b: &mut Builder, elems: &V) {
    let es = elems.seq();
    let mut out: Vec<V> = vec![];
    for e in es {
        let p = out.last().cloned();
        if let Some(p) = &p {
            if ty(&e) == "text" && ty(p) == "text" && role(&e) == "heading" && role(p) == "heading" && e.tr("hinfo") && p.tr("hinfo") {
                let ta = b.text_of(&p.gl("lines"));
                let tb = b.text_of(&e.gl("lines"));
                let pl = p.gl("lines");
                let el = e.gl("lines");
                let sz = pl.iter().map(|l| l.f("size")).fold(f64::NEG_INFINITY, pmax);
                let (pb, eb) = (p.bx("bbox"), e.bx("bbox"));
                let gap = eb[1] - pb[3];
                let bar = pyre::is_search(r"[｜|│¦]\s*$", &ta) && gap < 0.8 * sz;
                let mut stacked = false;
                let (ca, cb) = ((pb[0] + pb[2]) / 2.0, (eb[0] + eb[2]) / 2.0);
                let cent = (ca - cb).abs() < 0.5 * sz;
                if !bar && 0.0 <= gap && gap < (if cent { 1.1 } else { 0.8 }) * sz && numbering_kind(&ta).is_none() && numbering_kind(&tb).is_none() {
                    let mut left = (pb[0] - eb[0]).abs() < 0.5 * sz;
                    if hc("pdftitleright") && (pb[2] - eb[2]).abs() < 0.5 * sz {
                        left = true;
                    }
                    stacked = (left || cent) && lvl(&e.g("hinfo")) == lvl(&p.g("hinfo")) && { let m = el.iter().map(|l| l.f("size")).fold(f64::NEG_INFINITY, pmax); (if hc("pdftabcap") { 0.75 * sz } else { 0.0 }) <= m && m <= 1.05 * sz } && pl.len() + el.len() <= 4;
                }
                if bar || stacked {
                    let mut all = pl.clone();
                    all.extend(el);
                    p.setk("lines", lst(all));
                    p.setk("bbox", tuple(vec![fl(pmin(pb[0], eb[0])), fl(pmin(pb[1], eb[1])), fl(pmax(pb[2], eb[2])), fl(pmax(pb[3], eb[3]))]));
                    continue;
                }
            }
        }
        out.push(e);
    }
    if let V::List(l) = elems {
        *l.borrow_mut() = out;
    }
}
pub fn bullet_only_sub(txt: &str) -> String {
    let c = cfg();
    let pat = format!(r"^\s*[{}{}]\s*", re_escape(&c.bullet), "\u{e000}-\u{f8ff}");
    let re = pyre::get(&pat, false);
    pyre::sub_with(&re, txt, 1, &mut |_| String::new())
}
fn fnum(v: Option<V>) -> f64 {
    v.map(|x| num(&x)).unwrap_or(0.0)
}
pub fn to_json_md(b: &mut Builder, elems: &V, pno: i64, w: f64, h: f64, top: bool) -> (Vec<V>, Vec<Md>) {
    let mut jout: Vec<V> = vec![];
    let mut mout: Vec<Md> = vec![];
    merge_title_splits(b, elems);
    let mut i = 0;
    loop {
        let es = elems.seq();
        if i >= es.len() {
            break;
        }
        let e = es[i].clone();
        let t = ty(&e);
        if t == "text" && role(&e) == "list item" {
            let mut items: Vec<V> = vec![];
            while i < es.len() && ty(&es[i]) == "text" && role(&es[i]) == "list item" {
                items.push(es[i].clone());
                i += 1;
            }
            let mut md: Vec<String> = vec![];
            let mut mdx: Vec<String> = vec![];
            let mut seed: Option<Carry> = None;
            let s0 = i - items.len();
            if top && hc("pdfladdercarry") && es[..s0].iter().all(|x| x.tr("xprev")) {
                if let Some((p, c)) = &b.carry_pg {
                    if *p == pno - 1 {
                        seed = Some(c.clone());
                    }
                }
            }
            if top && seed.is_none() && hc("pdfladderlow") && s0 != 0 && s0 <= 2 {
                if let Some((p, cr)) = &b.carry_pg {
                    let ik = mkind_opt(&items[0]);
                    if *p == pno - 1 && !cr.is_empty() && ik.as_ref().map_or(false, |m| !m.is_empty()) && !cr.iter().any(|(sk, _)| *sk == ik) && es[..s0].iter().all(|x| ty(x) == "text" && role(x) == "paragraph" && x.bx("bbox")[0] > cr.last().unwrap().1 + 0.5 * x.gl("lines").iter().map(|l| l.f("size")).fold(f64::NEG_INFINITY, pmax)) && es[..s0].iter().map(|x| x.gl("lines").len()).sum::<usize>() <= 2 {
                        seed = Some(cr.clone());
                    }
                }
            }
            if top && seed.is_none() && hc("pdfladderpara") {
                if let Some((p, ix, c)) = &b.carry_pp {
                    if *p == pno && *ix < s0 && s0 - *ix <= 2 && es[*ix..s0].iter().all(|x| ty(x) == "text" && role(x) == "paragraph")
                        && es[*ix..s0].iter().filter(|x| !(hc("pdfstarnote") && lstrip(&x.gl("lines")[0].st("text")).starts_with('\u{203b}'))).map(|x| x.gl("lines").len()).sum::<usize>() <= 2 {
                        seed = Some(c.clone());
                    }
                }
            }
            let mut nl = nest_lists(b, &items, pno, h, seed.as_ref());
            if top {
                b.carry_pg = if es[std::cmp::min(i, es.len())..].iter().all(|x| x.tr("fnote")) { Some((pno, b.carry.clone())) } else { None };
                b.carry_pp = Some((pno, i, b.carry.clone()));
            }
            if hc("pdfdropguard") && count_li(&nl) != items.len() {
                for x in &items {
                    x.setk("_depth", it(0));
                }
                let bbs: Vec<Bb> = items.iter().map(|x| x.bx("bbox")).collect();
                let id = b.nid();
                let mut lis = vec![];
                for x in &items {
                    let el = b.text_el(x, pno, h, "list item", vec![]);
                    el.setk("kids", lst(vec![]));
                    lis.push(el);
                }
                nl = vec![dd(vec![
                    ("type", st("list")),
                    ("id", it(id)),
                    ("page number", it(pno)),
                    ("bounding box", pdf_bbox(&union_all(&bbs).unwrap(), h)),
                    ("numbering style", st("ordered")),
                    ("number of list items", it(items.len() as i64)),
                    ("list items", lst(lis)),
                ])];
            }
            jout.extend(nl);
            for itm in &items {
                let txt0 = b.text_el(itm, pno, h, "list item", vec![]).st("content").to_string();
                let statute = with(|s| s.statute);
                let depth = match itm.get("_depth") { Some(V::Int(d)) => d, _ => 0 };
                let ind = if statute && !hc("pdfclause") { String::new() } else { "  ".repeat(std::cmp::min(depth, if hc("pdfdeepind") { 7 } else { 3 }) as usize) };
                let xt = match itm.get("xtext") { Some(V::Str(s)) if !s.is_empty() => s.to_string(), _ => txt0.clone() };
                let mk = mkind_opt(itm);
                for (txt, acc) in [(&txt0, &mut md), (&xt, &mut mdx)] {
                    let mkd = mk.clone().unwrap_or_default();
                    if matches!(mkd.as_str(), "bullet:☐" | "bullet:☑" | "bullet:☒") && hc("pdfcheckbox") && with(|s| s.boxes) {
                        acc.push(format!("{}- {}", ind, esc(lstrip(txt))));
                    } else if !mkd.is_empty() && mkd.starts_with("bullet") {
                        acc.push(format!("{}- {}", ind, esc(&bullet_only_sub(txt))));
                    } else if !mkd.is_empty() && ((["lat", "plat", "roman"].iter().any(|p| mkd.starts_with(p)) && !statute) || (["han", "phan"].iter().any(|p| mkd.starts_with(p)) && hc("pdflisthan"))) {
                        acc.push(format!("{}- {}", ind, esc(txt)));
                    } else {
                        acc.push(format!("{}{}", ind, esc(txt)));
                    }
                }
            }
            let kinds: Vec<Option<String>> = items.iter().map(mkind_opt).collect();
            let unordered = kinds.iter().all(|k| k.as_ref().map_or(false, |k| k.starts_with("bullet")));
            let statute = with(|s| s.statute);
            let sep = if unordered || !statute || hc("pdfclause") { "\n" } else { "\n\n" };
            mout.push(Md { text: md.join(sep), alt: Some(mdx.join(sep)) });
            continue;
        }
        i += 1;
        if t == "text" {
            let r = match e.get("role") { Some(V::Str(s)) => s.to_string(), _ => "paragraph".into() };
            if r == "heading" {
                let lv = lvl(&e.g("hinfo"));
                let el = b.text_el(&e, pno, h, "heading", vec![("heading level", it(lv)), ("level", st(&format!("H{}", lv)))]);
                let content = el.st("content").to_string();
                let stripped = strip(&pyre::sub("[\u{e000}-\u{f8ff}]", "", &content)).to_string();
                let nc = if stripped.is_empty() { content } else { stripped };
                el.setk("content", st(&nc));
                jout.push(el);
                mout.push(Md { text: format!("{} {}", "#".repeat(lv as usize), esc(&nc)), alt: None });
            } else if r == "caption" {
                let el = b.text_el(&e, pno, h, "caption", vec![]);
                if let Some(link) = e.get("link") {
                    if !link.is_none() {
                        if !link.has("_captions") {
                            link.setk("_captions", lst(vec![]));
                        }
                        link.g("_captions").push(el.clone());
                    }
                }
                let c = esc(&el.st("content"));
                jout.push(el);
                mout.push(Md { text: c, alt: None });
            } else {
                let el = b.text_el(&e, pno, h, "paragraph", vec![]);
                let content = el.st("content").to_string();
                let alt = if e.tr("xprev") { String::new() } else { esc(&match e.get("xtext") { Some(V::Str(s)) if !s.is_empty() => s.to_string(), _ => content.clone() }) };
                jout.push(el);
                mout.push(Md { text: esc(&content), alt: Some(alt) });
            }
        } else if t == "box" {
            let (kj, km) = to_json_md(b, &e.g("kids"), pno, w, h, false);
            let id = b.nid();
            jout.push(dd(vec![("type", st("text block")), ("id", it(id)), ("page number", it(pno)), ("bounding box", pdf_bbox(&e.bx("bbox"), h)), ("kids", lst(kj))]));
            mout.extend(km);
        } else if t == "table" {
            let el = b.table_el(&e.g("table"), pno, h);
            e.setk("_json", el.clone());
            let html = table_html(&el);
            jout.push(el);
            mout.push(Md { text: html, alt: None });
        } else if t == "figure" {
            let f = e.g("fig");
            let altl = f.get("alt").map(|a| if a.truthy() { a.seq() } else { vec![] }).unwrap_or_default();
            let alt = if !altl.is_empty() { b.lex.join_lines_s(&altl.iter().map(|a| a.st("text").to_string()).collect::<Vec<_>>()) } else { String::new() };
            let fb = f.bx("bbox");
            let id = b.nid();
            let el = dd(vec![("type", st("image")), ("id", it(id)), ("page number", it(pno)), ("bounding box", pdf_bbox(&fb, h)), ("image kind", st(if f.tr("raster") { "raster" } else { "vector" })), ("content", st(&alt))]);
            let ocr = f.tr("ocr_needed");
            if ocr {
                el.setk("text layer", st("absent"));
            }
            e.setk("_json", el.clone());
            jout.push(el);
            let rel = format!("{:.3},{:.3},{:.3},{:.3}", pmax(0.0, fb[0] / w), pmax(0.0, fb[1] / h), pmin(1.0, fb[2] / w), pmin(1.0, fb[3] / h));
            if hc("pdficonfig") && strip(&alt).is_empty() && !ocr && (fb[2] - fb[0]) * (fb[3] - fb[1]) < b.iconfig_area * w * h {
                if f.tr("raster") && b.figvlm {
                    mout.push(Md { text: format!("<figure data-kind=\"image\" data-bbox=\"{}\" data-minor=\"1\"></figure>", rel), alt: None });
                }
                continue;
            }
            if hc("pdffigtext") && !f.tr("raster") && !ocr && !figtext_lines(&f).is_empty() {
                mout.push(Md { text: format!("<figure data-kind=\"image\" data-bbox=\"{}\"></figure>", rel), alt: None });
                for t in figtext_lines(&f) {
                    mout.push(Md { text: esc(&t), alt: None });
                }
                continue;
            }
            mout.push(Md { text: format!("<figure data-kind=\"image\" data-bbox=\"{}\"{}>{}</figure>", rel, if ocr { " data-ocr=\"needed\"" } else { "" }, esc(&alt)), alt: None });
        }
    }
    for e in elems.seq() {
        if let Some(j) = e.get("_json") {
            if !j.is_none() {
                if let Some(caps) = e.get("_captions") {
                    if caps.truthy() {
                        for c in caps.seq() {
                            c.setk("linked content id", j.g("id"));
                        }
                    }
                }
            }
        }
    }
    let _ = fnum;
    (jout, mout)
}
fn figlab_strip(t: &str) -> String {
    let r = pyre::sub(r"^[▶►●○■□◆◇•·∙\-]\s*", "", t);
    if r.is_empty() { t.to_string() } else { r }
}
fn grid_like(f: &V) -> bool {
    let al: Vec<V> = f.get("alt").map_or(vec![], |a| if a.truthy() { a.seq() } else { vec![] }).into_iter().filter(|a| !strip(&a.st("text")).is_empty()).collect();
    if al.len() < 12 {
        return false;
    }
    let mut hit = 0;
    for a in &al {
        let b = a.bx("bbox");
        let h = pmax(1.0, b[3] - b[1]);
        let cy = (b[1] + b[3]) / 2.0;
        let (mut r, mut c) = (0, 0);
        for o in &al {
            if o.ptr_eq(a) {
                continue;
            }
            let ob = o.bx("bbox");
            if ((ob[1] + ob[3]) / 2.0 - cy).abs() <= 0.5 * h {
                r += 1;
            }
            if pmin(pmin((ob[0] - b[0]).abs(), (ob[2] - b[2]).abs()), ((ob[0] + ob[2]) / 2.0 - (b[0] + b[2]) / 2.0).abs()) <= 0.5 * h {
                c += 1;
            }
        }
        if r >= 3 && c >= 3 {
            hit += 1;
        }
    }
    hit as f64 >= 0.7 * al.len() as f64
}
pub fn figtext_lines(f: &V) -> Vec<String> {
    let alt: Vec<String> = f.get("alt").map_or(vec![], |a| if a.truthy() { a.seq() } else { vec![] }).iter().map(|a| strip(&a.st("text")).to_string()).filter(|t| !t.is_empty()).collect();
    if alt.is_empty() {
        return vec![];
    }
    let word = alt.iter().filter(|t| t.chars().filter(|c| isalpha(*c)).count() >= 2).count();
    let rows = alt.iter().filter(|t| split_ws(t).len() >= 4).count();
    if grid_like(f) && alt.len() >= 12 {
        return alt.iter().map(|t| figlab_strip(t)).collect();
    }
    let one = alt.iter().filter(|t| split_ws(t).len() == 1).count() as f64 / alt.len() as f64;
    if !(rows >= 3 || (word >= 3 && word as f64 >= 0.4 * alt.len() as f64 && one < 0.9)) {
        return vec![];
    }
    alt.iter().map(|t| figlab_strip(t)).collect()
}
fn cell_html(cell: &V) -> String {
    let mut parts: Vec<String> = vec![];
    for k in cell.gl("kids") {
        let t = ty(&k);
        if t == "table" {
            parts.push(table_html(&k));
        } else if t == "image" {
            if let Some(r) = k.get("_rel") {
                if r.truthy() {
                    parts.push(format!("<figure data-kind=\"image\" data-bbox=\"{}\"></figure>", r.st_any()));
                }
            }
        } else {
            parts.push(esc(&match k.get("content") { Some(V::Str(s)) => s.to_string(), _ => String::new() }));
        }
    }
    parts.into_iter().filter(|p| !p.is_empty()).collect::<Vec<_>>().join("<br>")
}
trait StAny {
    fn st_any(&self) -> String;
}
impl StAny for V {
    fn st_any(&self) -> String {
        match self {
            V::Str(s) => s.to_string(),
            _ => panic!("not str"),
        }
    }
}
pub fn table_html(t: &V) -> String {
    let mut out: Vec<String> = vec!["<table>".into()];
    let cmp = hc("pdfcompact");
    for row in t.gl("rows") {
        if !cmp {
            out.push("  <tr>".into());
        }
        let mut cs: Vec<String> = vec![];
        for c in row.gl("cells") {
            let tag = if c.tr("is_header") { "th" } else { "td" };
            let mut attrs = String::new();
            if num(&c.g("row span")) > 1.0 {
                attrs += &format!(" rowspan=\"{}\"", num(&c.g("row span")) as i64);
            }
            if num(&c.g("column span")) > 1.0 {
                attrs += &format!(" colspan=\"{}\"", num(&c.g("column span")) as i64);
            }
            cs.push(format!("<{}{}>{}</{}>", tag, attrs, cell_html(&c), tag));
        }
        if cmp {
            out.push(format!("<tr>{}</tr>", cs.join("")));
        } else {
            for x in cs {
                out.push(format!("    {}", x));
            }
            out.push("  </tr>".into());
        }
    }
    out.push("</table>".into());
    out.join("\n")
}
fn col_widths(t: &V) -> Vec<f64> {
    let mut xs: Vec<f64> = vec![];
    for r in t.gl("rows") {
        for c in r.gl("cells") {
            let b = c.gl("bounding box");
            for v in [&b[0], &b[2]] {
                let x = roundn(num(v), 1);
                if !xs.contains(&x) {
                    xs.push(x);
                }
            }
        }
    }
    xs.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let mut m: Vec<f64> = vec![];
    for x in xs {
        if m.is_empty() || x - *m.last().unwrap() > 2.0 {
            m.push(x);
        }
    }
    m
}
fn grid_offset(xa: &[f64], xb: &[f64], tol: f64) -> Option<f64> {
    if std::cmp::min(xa.len(), xb.len()) < 3 || std::cmp::max(xa.len(), xb.len()) > 2 * std::cmp::min(xa.len(), xb.len()) {
        return None;
    }
    for d in [xa[0] - xb[0], xa[xa.len() - 1] - xb[xb.len() - 1]] {
        let eb: Vec<f64> = xb.iter().map(|x| x + d).collect();
        if xa.iter().all(|x| eb.iter().any(|y| (x - y).abs() <= tol)) || eb.iter().all(|x| xa.iter().any(|y| (x - y).abs() <= tol)) {
            return Some(d);
        }
    }
    None
}
fn cell_text(c: &V) -> String {
    if c.get("kids").map_or(false, |k| k.truthy()) { split_ws(&cell_html(c)).join(" ") } else { String::new() }
}
fn row_texts(row: &V) -> Vec<String> {
    row.gl("cells").iter().map(|c| pyre::sub(r"\s+", "", &cell_text(c))).collect()
}
fn bbn(c: &V) -> [f64; 4] {
    let b = c.gl("bounding box");
    [num(&b[0]), num(&b[1]), num(&b[2]), num(&b[3])]
}
fn rn(r: &V, k: &str) -> i64 {
    match r.g(k) { V::Int(i) => i, _ => panic!() }
}
fn cov_cells(a: &V) -> Vec<V> {
    let rows = a.gl("rows");
    let last = rn(&rows[rows.len() - 1], "row number");
    let mut out = vec![];
    for r in &rows {
        for c in r.gl("cells") {
            if rn(r, "row number") + rn(&c, "row span") - 1 >= last {
                out.push(c);
            }
        }
    }
    out
}
fn carry_first_row(a: &V, b: &V, off: Option<f64>, xa: &[f64], xb: &[f64]) -> bool {
    let row0 = b.gl("rows")[0].gl("cells");
    if row0.len() < 2 || row0.iter().all(|c| !cell_text(c).is_empty()) || !row0.iter().any(|c| !cell_text(c).is_empty()) {
        return false;
    }
    let cov = cov_cells(a);
    let off = off.unwrap_or(xa[0] - xb[0]);
    for c in &row0 {
        if !cell_text(c).is_empty() {
            continue;
        }
        let cb = bbn(c);
        let (x0, x1) = (cb[0] + off, cb[2] + off);
        for a in &cov {
            let ab = bbn(a);
            let o = pmin(ab[2], x1) - pmax(ab[0], x0);
            if o / pmax(1e-6, pmin(ab[2] - ab[0], x1 - x0)) >= 0.8 && !cell_text(a).is_empty() {
                return true;
            }
        }
    }
    false
}
pub fn join_cont(page_mds: &[(i64, String)], marker: bool) -> Vec<(i64, String)> {
    let contpg = with(|s| s.contpg.clone());
    if contpg.is_empty() {
        return page_mds.to_vec();
    }
    let mut out: Vec<(i64, String)> = vec![];
    for (p, m) in page_mds {
        if !out.is_empty() && contpg.contains(p) && m.starts_with("<table>\n") && out.last().unwrap().1.ends_with("</table>") {
            let (pp, pm) = out.last().unwrap().clone();
            let head = pm[..pm.len() - "</table>".len()].trim_end_matches('\n').to_string();
            let n = out.len();
            out[n - 1] = (pp, format!("{}\n{}{}", head, if marker { format!("<!-- page {} -->\n", p) } else { String::new() }, &m["<table>\n".len()..]));
            continue;
        }
        out.push((*p, m.clone()));
    }
    out
}
pub fn page_md_text(page_mds: &[(i64, String)], soft: &std::collections::BTreeSet<i64>) -> String {
    let pm = join_cont(page_mds, true);
    let mut out = String::new();
    for (i, (p, m)) in pm.iter().enumerate() {
        out.push_str(if i > 0 && soft.contains(p) { "\n" } else if i > 0 { "\n\n" } else { "" });
        out.push_str(&format!("<!-- page {} -->\n{}", p, m));
    }
    out.push('\n');
    out
}
pub fn doc_md(page_mds_x: &[(i64, String)]) -> String {
    let j = join_cont(page_mds_x, false);
    let mut s = j.iter().filter(|(_, m)| !m.is_empty()).map(|(_, m)| m.clone()).collect::<Vec<_>>().join("\n\n");
    s.push('\n');
    s
}

pub fn continue_tables(kids: &[V], page_mds: &mut Vec<(i64, String)>, body_size: f64, b_: &mut Builder, page_mds_x: &mut Vec<(i64, String)>, sizes: &BTreeMap<i64, (i64, i64)>) {
    let mut by: Vec<(i64, Vec<V>)> = vec![];
    for k in kids {
        let t = ty(k);
        if t != "header" && t != "footer" {
            let p = rn(k, "page number");
            match by.iter_mut().find(|e| e.0 == p) {
                Some(e) => e.1.push(k.clone()),
                None => by.push((p, vec![k.clone()])),
            }
        }
    }
    if by.len() < 2 {
        return;
    }
    let get = |p: i64| -> &Vec<V> { &by.iter().find(|e| e.0 == p).unwrap().1 };
    let has = |p: i64| by.iter().any(|e| e.0 == p);
    let mut lows: Vec<f64> = by.iter().map(|(_, v)| v.iter().map(|k| bbn(k)[1]).fold(f64::INFINITY, pmin)).collect();
    let mut highs: Vec<f64> = by.iter().map(|(_, v)| v.iter().map(|k| bbn(k)[3]).fold(f64::NEG_INFINITY, pmax)).collect();
    lows.sort_by(|a, b| a.partial_cmp(b).unwrap());
    highs.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let ref_bot = lows[(0.15 * (lows.len() as f64 - 1.0)) as usize];
    let ref_top = highs[(0.85 * (highs.len() as f64 - 1.0)) as usize];
    let tol = 3.0 * body_size;
    let mut refs: BTreeMap<i64, (f64, f64)> = BTreeMap::new();
    if !sizes.is_empty() && hc("pdfcontpage") {
        let mut cls: Vec<((i64, i64), Vec<i64>)> = vec![];
        for (pno, _) in &by {
            if let Some(s) = sizes.get(pno) {
                match cls.iter_mut().find(|c| c.0 == *s) {
                    Some(c) => c.1.push(*pno),
                    None => cls.push((*s, vec![*pno])),
                }
            }
        }
        for (_sz, pl) in &cls {
            if pl.len() >= 3 && cls.len() > 1 {
                let mut lo: Vec<f64> = pl.iter().map(|&q| get(q).iter().map(|k| bbn(k)[1]).fold(f64::INFINITY, pmin)).collect();
                let mut hi: Vec<f64> = pl.iter().map(|&q| get(q).iter().map(|k| bbn(k)[3]).fold(f64::NEG_INFINITY, pmax)).collect();
                lo.sort_by(|a, b| a.partial_cmp(b).unwrap());
                hi.sort_by(|a, b| a.partial_cmp(b).unwrap());
                for &q in pl {
                    refs.insert(q, (lo[(0.15 * (lo.len() as f64 - 1.0)) as usize], hi[(0.85 * (hi.len() as f64 - 1.0)) as usize]));
                }
            }
        }
    }
    let md_of: BTreeMap<i64, usize> = page_mds.iter().enumerate().map(|(i, (p, _))| (*p, i)).collect();
    let mut tabref: Option<(f64, f64)> = None;
    if hc("pdfcontpage") {
        let mut pairs: Vec<(V, V)> = vec![];
        for (q, v) in &by {
            if has(q + 1) {
                let (a, bb) = (v.last().unwrap().clone(), get(q + 1)[0].clone());
                if ty(&a) == "table" && ty(&bb) == "table" {
                    pairs.push((a, bb));
                }
            }
        }
        if pairs.len() >= 3 {
            let mut ab: Vec<f64> = pairs.iter().map(|(a, _)| bbn(a)[1]).collect();
            let mut bt: Vec<f64> = pairs.iter().map(|(_, b)| bbn(b)[3]).collect();
            ab.sort_by(|a, b| a.partial_cmp(b).unwrap());
            bt.sort_by(|a, b| a.partial_cmp(b).unwrap());
            let m = pairs.len() as f64;
            let (lo, hi) = (ab[0], *bt.last().unwrap());
            if ab.iter().filter(|&&x| x <= lo + tol).count() as f64 >= pmax(3.0, 0.6 * m) && bt.iter().filter(|&&x| x >= hi - tol).count() as f64 >= pmax(3.0, 0.6 * m) {
                tabref = Some((lo, hi));
            }
        }
    }
    let mut ps: Vec<i64> = by.iter().map(|e| e.0).collect();
    ps.sort();
    for p in ps {
        if !has(p + 1) {
            continue;
        }
        let (a, bt) = (get(p).last().unwrap().clone(), get(p + 1)[0].clone());
        if ty(&a) != "table" || ty(&bt) != "table" || !a.tr("rows") || !bt.tr("rows") {
            continue;
        }
        let (rb, rt) = if refs.contains_key(&p) && refs.contains_key(&(p + 1)) && sizes[&p] == sizes[&(p + 1)] { (refs[&p].0, refs[&(p + 1)].1) } else { (ref_bot, ref_top) };
        let (abb, bbb) = (bbn(&a), bbn(&bt));
        if abb[1] - rb > tol || rt - bbb[3] > tol {
            let ok = tabref.map_or(false, |(t0, t1)| t0 <= abb[1] && abb[1] <= t0 + tol && t1 - tol <= bbb[3] && bbb[3] <= t1);
            if !ok {
                continue;
            }
        }
        let xa = col_widths(&a);
        let xb = col_widths(&bt);
        let w = pmax(abb[2] - abb[0], bbb[2] - bbb[0]);
        let mut off = grid_offset(&xa, &xb, 0.02 * w);
        let same = off.is_some();
        let arows = a.gl("rows");
        let brows = bt.gl("rows");
        let ha = arows[0].gl("cells")[0].tr("is_header");
        let mut hb = brows[0].gl("cells")[0].tr("is_header");
        let rep = ha && hb && row_texts(&arows[0]) == row_texts(&brows[0]);
        if hb && !rep && same && ha && bt.tr("_hweak") && hc("pdfcontweak") {
            bt.setk("_oldhtml", st(&table_html(&bt)));
            for c in brows[0].gl("cells") {
                c.setk("is_header", V::Bool(false));
            }
            hb = false;
            bt.setk("_unheaded", V::Bool(true));
        } else if hb && !rep {
            if !(hc("pdfcontrow") && same && carry_first_row(&a, &bt, off, &xa, &xb)) {
                continue;
            }
            bt.setk("_oldhtml", st(&table_html(&bt)));
            let maxspan = brows[0].gl("cells").iter().map(|c| rn(c, "row span")).max().unwrap_or(1);
            for r_ in &brows {
                if rn(r_, "row number") <= maxspan && r_.gl("cells").iter().any(|c| c.tr("is_header")) {
                    for c in r_.gl("cells") {
                        c.setk("is_header", V::Bool(false));
                    }
                }
            }
            hb = false;
            bt.setk("_unheaded", V::Bool(true));
        }
        if !(rep || same) {
            continue;
        }
        let offv = off.unwrap_or(xa[0] - xb[0]);
        off = Some(offv);
        bt.setk("continues table", a.g("id"));
        if !hb && !rep && hc("pdfcontmerge") {
            with(|s| s.contpg.insert(p + 1));
        }
        let bi = if hb { 1 } else { 0 };
        if bi >= brows.len() {
            continue;
        }
        let old_html = match bt.get("_oldhtml") {
            Some(V::Str(s)) => {
                bt.pop("_oldhtml");
                s.to_string()
            }
            _ => table_html(&bt),
        };
        let cov = cov_cells(&a);
        let mut changed = match bt.get("_unheaded") { Some(v) => { bt.pop("_unheaded"); v.truthy() } None => false };
        for c in brows[bi].gl("cells") {
            if !cell_text(&c).is_empty() {
                continue;
            }
            let cb = bbn(&c);
            let (x0, x1) = (cb[0] + offv, cb[2] + offv);
            let mut cand: Option<V> = None;
            let mut best = 0.0;
            for a2 in &cov {
                let ab = bbn(a2);
                let o = pmin(ab[2], x1) - pmax(ab[0], x0);
                let f = o / pmax(1e-6, pmin(ab[2] - ab[0], x1 - x0));
                if f >= 0.8 && f > best {
                    cand = Some(a2.clone());
                    best = f;
                }
            }
            if let Some(cd) = cand {
                let ct = cell_text(&cd);
                if !ct.is_empty() && !(super::xg::gi(&c, "column number") > 1 && super::xg::numtxt(&ct) && hc("pdfcarryfig")) {
                    let mut nk: Vec<V> = vec![];
                    for k in cd.gl("kids") {
                        let id = b_.nid();
                        nk.push(k.with(vec![("page number", bt.g("page number")), ("id", it(id))]));
                    }
                    c.setk("kids", lst(nk));
                    c.setk("inherited", V::Bool(true));
                    changed = true;
                }
            }
        }
        if changed {
            if let Some(&i) = md_of.get(&(p + 1)) {
                let nh = table_html(&bt);
                let (pn, md) = page_mds[i].clone();
                page_mds[i] = (pn, md.replacen(&old_html, &nh, 1));
                if i < page_mds_x.len() {
                    let (pnx, mdx) = page_mds_x[i].clone();
                    page_mds_x[i] = (pnx, mdx.replacen(&old_html, &nh, 1));
                }
            }
        }
    }
    let _ = off_unused;
}
fn off_unused() {}

// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use super::doc_a::*;
use super::geom::*;
use super::h::*;
use super::pyre;
use super::st::*;
use std::collections::{HashMap, HashSet};

pub type OlMap = HashMap<String, i64>;

pub fn flat_non_box(es: &[V], out: &mut Vec<V>) {
    for e in es {
        if &*e.st("type") == "box" {
            flat_non_box(&e.gl("kids"), out);
        } else {
            out.push(e.clone());
        }
    }
}
fn seq_of_laid(laid: &Laid) -> Vec<V> {
    let mut seq = vec![];
    for (_, es, _) in laid {
        flat_non_box(&es.seq(), &mut seq);
    }
    seq
}
pub fn stack_next(seq: &[V], q: usize) -> bool {
    if q + 1 >= seq.len() {
        return false;
    }
    let (p, e) = (&seq[q], &seq[q + 1]);
    let ty = |x: &V| match x.get("type") { Some(V::Str(s)) => s.to_string(), _ => String::new() };
    if ty(e) != "text" || ty(p) != "text" || !(p.tr("bbox") && e.tr("bbox")) {
        return false;
    }
    let sz = p.gl("lines").iter().map(|l| l.f("size")).fold(f64::NEG_INFINITY, pmax);
    let (pb, eb) = (p.bx("bbox"), e.bx("bbox"));
    let gap = eb[1] - pb[3];
    let (ca, cb) = ((pb[0] + pb[2]) / 2.0, (eb[0] + eb[2]) / 2.0);
    let cent = (ca - cb).abs() < 0.5 * sz;
    if !(0.0 <= gap && gap < (if cent { 1.1 } else { 0.8 }) * sz) {
        return false;
    }
    let al = (pb[0] - eb[0]).abs() < 0.5 * sz || (pb[2] - eb[2]).abs() < 0.5 * sz;
    (al || cent) && e.gl("lines").iter().map(|l| l.f("size")).fold(f64::NEG_INFINITY, pmax) <= 1.05 * sz
}

fn demote(seq: &[V], drop: &HashSet<usize>) {
    for x in seq {
        if drop.contains(&pid(x)) {
            x.setk("role", st("paragraph"));
            x.pop("hinfo");
        }
    }
}

pub fn leaf_runs(laid: &Laid, cands: &mut Cands, olmap: &OlMap, minrun: usize) -> usize {
    let ids: HashMap<usize, V> = cands.iter().map(|c| (pid(&c.0), c.1.clone())).collect();
    let seq = seq_of_laid(laid);
    let n = seq.len();
    let mut orph: Vec<usize> = vec![];
    for (i, e) in seq.iter().enumerate() {
        let Some(info) = ids.get(&pid(e)) else { continue };
        if nk_of(info).is_some() || e.tr("toc") {
            continue;
        }
        if i + 1 < n {
            match ids.get(&pid(&seq[i + 1])) {
                None => continue,
                Some(ni) => {
                    if lvl(ni) > lvl(info) {
                        continue;
                    }
                }
            }
        }
        let t = lines_join(e);
        let lines = e.gl("lines");
        let sizes: HashSet<i64> = lines.iter().map(|l| round0(l.f("size"))).collect();
        if clen(&t) > 120 || lines.len() > 2 || olmap.contains_key(&olkey(&t)) || sizes.len() > 1 {
            continue;
        }
        orph.push(i);
    }
    let mut drop: HashSet<usize> = HashSet::new();
    let mut k = 0;
    while k < orph.len() {
        let mut m = k;
        while m + 1 < orph.len() && orph[m + 1] == orph[m] + 1 {
            m += 1;
        }
        let minl = orph[k..=m].iter().map(|&q| lvl(&ids[&pid(&seq[q])])).min().unwrap();
        if m - k + 1 >= (if minl >= 3 { minrun } else { minrun + 1 }) {
            for &q in &orph[k..=m] {
                drop.insert(pid(&seq[q]));
            }
        }
        k = m + 1;
    }
    if !drop.is_empty() {
        demote(&seq, &drop);
        cands.retain(|c| !drop.contains(&pid(&c.0)));
    }
    drop.len()
}

pub fn lone_heads(laid: &Laid, cands: &mut Cands, olmap: &OlMap, body_size: f64) -> usize {
    let ids: HashMap<usize, V> = cands.iter().map(|c| (pid(&c.0), c.1.clone())).collect();
    let seq = seq_of_laid(laid);
    let n = seq.len();
    let mut drop: HashSet<usize> = HashSet::new();
    let ty = |x: &V| match x.get("type") { Some(V::Str(s)) => s.to_string(), _ => String::new() };
    let first0 = seq.iter().find(|x| ty(x) == "text" && (ids.contains_key(&pid(x)) || matches!(x.get("role"), Some(V::Str(s)) if &*s == "paragraph" || &*s == "list item")));
    let first: Option<&V> = match first0 {
        Some(f) if ids.contains_key(&pid(f)) => Some(f),
        _ => None,
    };
    for (i, e) in seq.iter().enumerate() {
        let Some(info) = ids.get(&pid(e)) else { continue };
        if nk_of(info).is_some() || e.tr("toc") || !info.has("level") || first.map_or(false, |f| f.ptr_eq(e)) {
            continue;
        }
        if i + 1 >= n {
            continue;
        }
        let Some(ni) = ids.get(&pid(&seq[i + 1])) else { continue };
        if !ni.has("level") || lvl(ni) > lvl(info) {
            continue;
        }
        let t = lines_join(e);
        if clen(&t) > 120 || e.gl("lines").len() != 1 || olmap.contains_key(&olkey(&t)) || stack_next(&seq, i) || pyre::is_match(r"^\s*[\(\[<（「『【①-⓿■-●※★☆▶▷•\-·*]", &t) || rstrip(&t).ends_with(['?', '？']) {
            continue;
        }
        let nw = split_ws(&t).len();
        if (info.f("size") <= body_size * 1.12 && nw >= 2) || (nw >= 6 && !info.tr("bold")) {
            drop.insert(pid(e));
        }
    }
    if !drop.is_empty() {
        demote(&seq, &drop);
        cands.retain(|c| !drop.contains(&pid(&c.0)));
    }
    drop.len()
}

pub fn title_sublines(laid: &Laid, cands: &mut Cands, olmap: &OlMap) {
    fn walk(es: &[V], p: usize, seq: &mut Vec<(usize, V)>) {
        for e in es {
            let t = super::st::ty(e);
            if t == "box" {
                walk(&e.gl("kids"), p, seq);
            } else if t != "figure" && !e.tr("fnote") {
                seq.push((p, e.clone()));
            }
        }
    }
    let ids: HashMap<usize, V> = cands.iter().map(|c| (pid(&c.0), c.1.clone())).collect();
    let mut seq: Vec<(usize, V)> = vec![];
    for (p, (_, es, _)) in laid.iter().enumerate() {
        walk(&es.seq(), p, &mut seq);
    }
    let cand = |k: usize| -> Option<V> { if k < seq.len() { ids.get(&pid(&seq[k].1)).filter(|i| i.has("level")).cloned() } else { None } };
    let free = |k: usize| -> bool {
        cand(k).map_or(false, |i| nk_of(&i).is_none() && !seq[k].1.tr("toc") && !olmap.contains_key(&olkey(strip(&lines_join(&seq[k].1)))))
    };
    let mut drop: Vec<V> = vec![];
    if hc("pdfsubtitle") && seq.len() >= 3 && free(1) {
        if let (Some(a), Some(b), Some(c)) = (cand(0), cand(1), cand(2)) {
            if b.f("size") < a.f("size") - 0.5 && lvl(&c) <= lvl(&b) && seq[1].1.gl("lines").len() <= 2 {
                drop.push(seq[1].1.clone());
            }
        }
    }
    let end_fig = laid.last().and_then(|l| l.1.seq().into_iter().rev().find(|e| !e.tr("fnote"))).map_or(true, |e| super::st::ty(&e) == "figure");
    if seq.len() >= 3 && !end_fig {
        let n = seq.len() - 1;
        if free(n) && (0..n).any(|k| seq[k].0 == seq[n].0 && cand(k).is_none()) {
            drop.push(seq[n].1.clone());
        }
    }
    for e in &drop {
        drop_head(e, cands);
    }
}
pub fn drop_head(e: &V, cands: &mut Cands) {
    e.setk("role", st("paragraph"));
    e.pop("hinfo");
    cands.retain(|c| !c.0.ptr_eq(e));
}

pub fn cont_heads(cands: &mut Cands, olmap: &OlMap) -> usize {
    let mut drop: HashSet<usize> = HashSet::new();
    for (blk, info) in cands.iter() {
        if nk_of(info).is_some() || blk.tr("toc") {
            continue;
        }
        let t = strip(&lines_join(blk)).to_string();
        if t.is_empty() || olmap.contains_key(&olkey(&t)) {
            continue;
        }
        if pyre::is_search_i(r"(?:[,、，]|\s(?:or|and))\s*$", &t) || (pyre::is_match(r"^\(?[a-z][a-z'’-]*\s+\S", &t) && t.is_ascii() && split_ws(&t).len() >= 4) {
            drop.insert(pid(blk));
        }
    }
    if !drop.is_empty() {
        for (blk, _) in cands.iter() {
            if drop.contains(&pid(blk)) {
                blk.setk("role", st("paragraph"));
                blk.pop("hinfo");
            }
        }
        cands.retain(|c| !drop.contains(&pid(&c.0)));
    }
    drop.len()
}

#[derive(Clone, Debug)]
pub struct Key {
    pub n: bool,
    pub nk: String,
    pub num: i64,
    pub rep: f64,
    pub bold: bool,
    pub tag: u8,
}
impl PartialEq for Key {
    fn eq(&self, o: &Key) -> bool {
        self.n == o.n && self.nk == o.nk && self.num == o.num && self.rep == o.rep && self.bold == o.bold && self.tag == o.tag
    }
}
impl Key {
    fn len4(&self) -> bool {
        !self.n && self.tag != 0
    }
    fn to_v(&self) -> V {
        if self.n {
            tuple(vec![st("N"), st(&self.nk), it(self.num)])
        } else {
            let mut v = vec![st("S"), fl(self.rep), V::Bool(self.bold)];
            if self.tag == 1 {
                v.push(st("bx"));
            } else if self.tag == 2 {
                v.push(st("it"));
            }
            tuple(v)
        }
    }
}
pub struct KMap<T> {
    pub items: Vec<(Key, T)>,
}
impl<T> KMap<T> {
    fn new() -> Self {
        KMap { items: vec![] }
    }
    fn pos(&self, k: &Key) -> Option<usize> {
        self.items.iter().position(|e| e.0 == *k)
    }
    fn get(&self, k: &Key) -> Option<&T> {
        self.pos(k).map(|i| &self.items[i].1)
    }
    fn set(&mut self, k: Key, v: T) {
        match self.pos(&k) {
            Some(i) => self.items[i].1 = v,
            None => self.items.push((k, v)),
        }
    }
    fn has(&self, k: &Key) -> bool {
        self.pos(k).is_some()
    }
}
fn key_of(info: &V) -> Key {
    let t = info.g("key").seq();
    let kind = t[0].as_str();
    if &*kind == "N" {
        Key { n: true, nk: t[1].as_str().to_string(), num: match &t[2] { V::Int(i) => *i, _ => panic!() }, rep: 0.0, bold: false, tag: 0 }
    } else {
        let tag = if t.len() > 3 { if &*t[3].as_str() == "bx" { 1 } else { 2 } } else { 0 };
        Key { n: false, nk: String::new(), num: 0, rep: num(&t[1]), bold: t[2].truthy(), tag }
    }
}
fn fam_of(nk: &str) -> Option<&'static str> {
    if NUM_RANK_ORDER.contains(&nk) { Some(num_family(nk)) } else { None }
}
fn rank_of(nk: &str) -> usize {
    NUM_RANK_ORDER.iter().position(|x| *x == nk).unwrap_or(99)
}
pub fn lvl_f(info: &V) -> f64 {
    num(&info.g("level"))
}

fn always_under(cands: &Cands, k: &Key, up: &Key, size_of: &dyn Fn(&Key) -> f64) -> bool {
    let mut seen = false;
    for (_, info) in cands.iter() {
        let q = key_of(info);
        if q == *up {
            seen = true;
        } else if q == *k {
            if !seen {
                return false;
            }
        } else if size_of(&q) > size_of(up) + 0.35 {
            seen = false;
        }
    }
    true
}
pub fn assign_levels(cands: &mut Cands, outline: &[(i64, String, Option<i64>)], n_pages: i64) {
    let olmap = outline_map(outline);
    if cands.is_empty() {
        return;
    }
    let boxhead = hc("pdfboxhead");
    let sizes: Vec<f64> = cands.iter().map(|c| c.1.f("size")).collect();
    let rep = size_buckets(&sizes, 0.35);
    let r_of = |info: &V| rep_of(&rep, info.f("size"));
    let mut by_nk: Vec<((String, i64), Vec<f64>)> = vec![];
    for (_, info) in cands.iter() {
        let nk = nk_of(info);
        if let Some(nk) = nk {
            if !nk.is_empty() && !(info.tr("boxlabel") && boxhead) {
                let k = (nk, round0(r_of(info) / 3.0));
                match by_nk.iter_mut().find(|e| e.0 == k) {
                    Some(e) => e.1.push(r_of(info)),
                    None => by_nk.push((k, vec![r_of(info)])),
                }
            }
        }
    }
    let fam_rec: HashSet<Option<&str>> = by_nk.iter().filter(|(_, v)| v.len() >= 2).map(|(k, _)| fam_of(&k.0)).collect();
    let mut nk_size: Vec<((String, i64), f64)> = vec![];
    for (k, v) in &by_nk {
        let f = fam_of(&k.0);
        if v.len() >= 2 || (fam_rec.contains(&f) && f.is_some()) {
            nk_size.push((k.clone(), median(v, 0.0)));
        }
    }
    let nks = |k: &(String, i64)| nk_size.iter().find(|e| e.0 == *k).map(|e| e.1);
    let mut cnt: KMap<i64> = KMap::new();
    for (_, info) in cands.iter() {
        let nk = nk_of(info);
        let k: Key;
        let numk = round0(r_of(info) / 3.0);
        if nk.as_deref().map_or(false, |s| !s.is_empty()) && nks(&(nk.clone().unwrap(), numk)).is_some() && !(info.tr("boxlabel") && boxhead) {
            k = Key { n: true, nk: nk.unwrap(), num: numk, rep: 0.0, bold: false, tag: 0 };
        } else if info.tr("boxlabel") && boxhead {
            k = Key { n: false, nk: String::new(), num: 0, rep: r_of(info), bold: info.tr("bold"), tag: 1 };
        } else if info.tr("itlabel") && hc("pdfitlevel") {
            k = Key { n: false, nk: String::new(), num: 0, rep: r_of(info), bold: info.tr("bold"), tag: 2 };
        } else {
            k = Key { n: false, nk: String::new(), num: 0, rep: r_of(info), bold: info.tr("bold"), tag: 0 };
        }
        info.setk("key", k.to_v());
        let c = cnt.get(&k).copied().unwrap_or(0) + 1;
        cnt.set(k, c);
    }
    let size_of = |k: &Key| -> f64 { if k.n { nks(&(k.nk.clone(), k.num)).unwrap() } else { k.rep } };
    let sort_key = |k: &Key| -> (f64, i64, i64) {
        (-(round0(size_of(k) * 2.0) as f64) / 2.0, if k.n || k.bold { 0 } else { 1 }, if k.n { rank_of(&k.nk) as i64 } else { 50 })
    };
    let mut order: Vec<Key> = cnt.items.iter().map(|e| e.0.clone()).collect();
    order.sort_by(|a, b| {
        let (x, y) = (sort_key(a), sort_key(b));
        x.partial_cmp(&y).unwrap()
    });
    let fams: HashSet<&str> = NUM_RANK_ORDER.iter().map(|k| num_family(k)).collect();
    for fam in fams {
        let slots: Vec<usize> = order.iter().enumerate().filter(|(_, k)| k.n && fam_of(&k.nk) == Some(fam)).map(|(i, _)| i).collect();
        let mut numbered: Vec<Key> = slots.iter().map(|&i| order[i].clone()).collect();
        numbered.sort_by(|a, b| (rank_of(&a.nk) as f64, -size_of(a)).partial_cmp(&(rank_of(&b.nk) as f64, -size_of(b))).unwrap());
        for (i, k) in slots.iter().zip(numbered) {
            order[*i] = k;
        }
    }
    let n_pages_small = n_pages <= 3;
    let mut frequent: Vec<Key> = order.iter().filter(|k| *cnt.get(k).unwrap() >= 2 || n_pages_small).cloned().collect();
    if frequent.is_empty() {
        frequent = order.clone();
    }
    let mut lvl: KMap<f64> = KMap::new();
    let mut shift = 0.0;
    if !frequent.contains(&order[0]) {
        lvl.set(order[0].clone(), 1.0);
        shift = 1.0;
        let tk = key_of(&cands[0].1);
        if !frequent.contains(&tk) && !lvl.has(&tk) && size_of(&tk) >= size_of(&frequent[0]) + 1.0 {
            lvl.set(tk, 1.0);
        }
    }
    let mut cur = shift;
    let mut prev: Option<Key> = None;
    for k in &frequent {
        match &prev {
            None => cur += 1.0,
            Some(p) => {
                if size_of(k) < size_of(p) - 1.0 {
                    cur += 1.0;
                } else if size_of(k) <= size_of(p) - 0.4
                    && *cnt.get(k).unwrap() >= 2
                    && *cnt.get(p).unwrap() >= 2
                    && !k.n
                    && !p.n
                    && k.bold == p.bold
                    && k.tag == 0
                    && p.tag == 0
                    && hc("pdfhalfpt")
                    && always_under(cands, k, p, &size_of)
                {
                    cur += 1.0;
                } else if p.n && k.n && hc("pdfladder") && rank_of(&p.nk) <= 10 && (11..=13).contains(&rank_of(&k.nk)) {
                    cur += 1.0;
                }
            }
        }
        if prev.is_some() && k.n {
            let fam: Vec<f64> = lvl.items.iter().filter(|(f, _)| f.n && f.nk != k.nk && fam_of(&f.nk) == fam_of(&k.nk)).map(|(_, v)| *v).collect();
            if !fam.is_empty() {
                let m = fam.iter().cloned().fold(f64::NEG_INFINITY, pmax);
                if cur <= m {
                    cur = m + 1.0;
                }
            }
        }
        lvl.set(k.clone(), cur);
        prev = Some(k.clone());
    }
    for k in &order {
        if lvl.has(k) {
            continue;
        }
        if k.n {
            let fam: Vec<&Key> = frequent.iter().filter(|f| f.n && fam_of(&f.nk) == fam_of(&k.nk) && rank_of(&f.nk) < rank_of(&k.nk)).collect();
            if !fam.is_empty() {
                let m = fam.iter().map(|f| *lvl.get(f).unwrap()).fold(f64::NEG_INFINITY, pmax);
                lvl.set(k.clone(), m + 0.5);
                continue;
            }
        }
        let cand: Vec<&Key> = frequent.iter().filter(|f| size_of(f) <= size_of(k)).collect();
        let v = if !cand.is_empty() { *lvl.get(cand[0]).unwrap() } else { frequent.len() as f64 + shift };
        lvl.set(k.clone(), v);
    }
    if hc("pdfitlevel") {
        let ks: Vec<Key> = lvl.items.iter().filter(|(k, _)| !k.n && k.len4()).map(|(k, _)| k.clone()).collect();
        for k in ks {
            let up: Vec<f64> = lvl.items.iter().filter(|(f, _)| !f.n && *f != k && size_of(f) >= size_of(&k) - 0.01 && (f.bold || size_of(f) > size_of(&k) + 0.01)).map(|(_, v)| *v).collect();
            let kv = *lvl.get(&k).unwrap();
            if !up.is_empty() && kv <= up.iter().cloned().fold(f64::NEG_INFINITY, pmax) {
                lvl.set(k, up.iter().cloned().fold(f64::NEG_INFINITY, pmax) + 0.5);
            }
        }
    }
    if boxhead {
        let ks: Vec<Key> = lvl.items.iter().filter(|(k, _)| !k.n && k.tag == 1).map(|(k, _)| k.clone()).collect();
        for k in ks {
            let up: Vec<f64> = lvl.items.iter().filter(|(f, _)| !f.n && *f != k && f.tag != 1 && size_of(f) >= size_of(&k) - 0.01 && (f.bold || size_of(f) > size_of(&k) + 0.01)).map(|(_, v)| *v).collect();
            let kv = *lvl.get(&k).unwrap();
            if !up.is_empty() && kv <= up.iter().cloned().fold(f64::NEG_INFINITY, pmax) {
                lvl.set(k, up.iter().cloned().fold(f64::NEG_INFINITY, pmax) + 0.5);
            }
        }
    }
    let mut matched: Vec<(V, i64)> = vec![];
    for (blk, info) in cands.iter() {
        let l = *lvl.get(&key_of(info)).unwrap();
        info.setk("level", fl(l));
        if !olmap.is_empty() {
            if let Some(&ol) = olmap.get(&olkey(&lines_join(blk))) {
                if ol != 0 {
                    matched.push((info.clone(), ol));
                }
            }
        }
    }
    let mut consistent_outline = false;
    if matched.len() >= 3 {
        let top = matched.iter().map(|(i, _)| r_of(i)).fold(f64::NEG_INFINITY, pmax);
        let base: i64 = if cands.iter().any(|(_, i)| r_of(i) > top) { 1 } else { 0 };
        let mut votes: KMap<Vec<(i64, i64)>> = KMap::new();
        for (info, ol) in &matched {
            let k = key_of(info);
            let mut v = votes.get(&k).cloned().unwrap_or_default();
            match v.iter_mut().find(|e| e.0 == ol + base) {
                Some(e) => e.1 += 1,
                None => v.push((ol + base, 1)),
            }
            votes.set(k, v);
        }
        let most = |v: &Vec<(i64, i64)>| -> i64 {
            let mut best = v[0];
            for e in v {
                if e.1 > best.1 {
                    best = *e;
                }
            }
            best.0
        };
        let voted: Vec<i64> = order.iter().filter(|k| votes.has(k)).map(|k| most(votes.get(k).unwrap())).collect();
        let vset: HashSet<i64> = voted.iter().copied().collect();
        let oset: HashSet<i64> = matched.iter().map(|m| m.1).collect();
        let mut consistent = vset.len() >= 2 && voted.windows(2).all(|w| w[0] <= w[1]) && oset.len() >= 2;
        if !consistent && oset.len() >= 2 && matched.len() as f64 >= pmax(3.0, 0.5 * cands.len() as f64) {
            let sz: Vec<f64> = votes.items.iter().map(|e| size_of(&e.0)).collect();
            if sz.iter().cloned().fold(f64::NEG_INFINITY, pmax) - sz.iter().cloned().fold(f64::INFINITY, pmin) <= 1.0 {
                consistent = true;
            }
        }
        consistent_outline = consistent;
        if consistent {
            let mut key_lvl: KMap<i64> = KMap::new();
            let mut cur = base;
            for k in &order {
                if votes.has(k) {
                    let v = most(votes.get(k).unwrap());
                    key_lvl.set(k.clone(), v);
                    cur = v;
                } else {
                    key_lvl.set(k.clone(), cur + 1);
                }
            }
            for (_, info) in cands.iter() {
                info.setk("level", it(*key_lvl.get(&key_of(info)).unwrap()));
            }
            for (info, ol) in &matched {
                info.setk("level", it(ol + base));
            }
            if base != 0 && hc("pdftitleroot") {
                let t0 = &cands[0].1;
                if r_of(t0) > top && !matched.iter().any(|(i, _)| i.ptr_eq(t0)) {
                    t0.setk("level", it(1));
                    for (_, i1) in cands.iter().skip(1).take(3) {
                        if r_of(i1) != r_of(t0) || i1.tr("bold") != t0.tr("bold") || i1.tr("nk") || matched.iter().any(|(i, _)| i.ptr_eq(i1)) {
                            break;
                        }
                        i1.setk("level", it(1));
                    }
                }
            }
        }
    }
    if !consistent_outline {
        contextual_levels(cands, &lvl);
        for (_, info) in cands.iter() {
            let d = info.g("depth");
            info.pop("depth");
            info.setk("level", d);
        }
    }
    let mut used: Vec<f64> = vec![];
    for (_, info) in cands.iter() {
        let l = lvl_f(info);
        if !used.contains(&l) {
            used.push(l);
        }
    }
    used.sort_by(|a, b| a.partial_cmp(b).unwrap());
    for (_, info) in cands.iter() {
        let l = lvl_f(info);
        let i = used.iter().position(|&u| u == l).unwrap();
        info.setk("level", it(std::cmp::min(6, i as i64 + 1)));
    }
}

fn is_struct_kind(nk: &Option<String>) -> bool {
    nk.as_deref().map_or(false, |k| STRUCT_KINDS.contains(&k))
}
pub const STRUCT_KINDS: &[&str] = &["part", "chapter", "section", "subsec", "article", "chapnum"];

fn repeat_rank(cands: &[(V, V)], lvl: &KMap<f64>) {
    let mut first: Vec<(String, f64)> = vec![];
    for (i, (blk, info)) in cands.iter().enumerate() {
        let nxt = cands.get(i + 1).map(|c| &c.1);
        let k = olkey(&lines_join(blk));
        info.pop("rr");
        if clen(&k) < 4 {
            continue;
        }
        let r = *lvl.get(&key_of(info)).unwrap();
        let f = first.iter().find(|e| e.0 == k).map(|e| e.1);
        if f.is_some() && f.unwrap() < r && nxt.map_or(false, |n| is_struct_kind(&nk_of(n)) && rank_of(&nk_of(n).unwrap()) <= num_rank("article")) {
            info.setk("rr", fl(f.unwrap()));
        } else if f.is_none() {
            first.push((k, r));
        }
    }
}
fn rk(info: &V, lvl: &KMap<f64>) -> f64 {
    match info.get("rr") {
        Some(v) => num(&v),
        None => *lvl.get(&key_of(info)).unwrap(),
    }
}
fn contextual_levels(cands: &Cands, lvl: &KMap<f64>) {
    let main: Vec<(V, V)> = cands.iter().filter(|c| !c.1.tr("tab")).cloned().collect();
    contextual_levels_core(&main, lvl);
    let mut cur = 0i64;
    let mut tabd: Option<i64> = None;
    for (_, info) in cands.iter() {
        if info.tr("tab") {
            if tabd.is_none() {
                tabd = Some(cur + 1);
            }
            info.setk("depth", it(tabd.unwrap()));
        } else {
            cur = match info.g("depth") { V::Int(i) => i, _ => panic!() };
            tabd = None;
        }
    }
}
fn depth(info: &V) -> i64 {
    match info.g("depth") { V::Int(i) => i, _ => panic!("depth") }
}
fn contextual_levels_core(cands: &[(V, V)], lvl: &KMap<f64>) {
    repeat_rank(cands, lvl);
    let mut stack: Vec<f64> = vec![];
    for (_, info) in cands {
        let r = rk(info, lvl);
        while !stack.is_empty() && *stack.last().unwrap() >= r {
            stack.pop();
        }
        info.setk("depth", it(stack.len() as i64 + 1));
        stack.push(r);
    }
    unify_structural_depths(cands, lvl);
    let mut last: Vec<(String, usize)> = vec![];
    for (i, (blk, info)) in cands.iter().enumerate() {
        let k = olkey(&lines_join(blk));
        if info.has("rr") {
            if let Some(&(_, j)) = last.iter().find(|e| e.0 == k) {
                if depth(info) <= depth(&cands[j].1) && cands[j + 1..i].iter().all(|c| depth(&c.1) > depth(&cands[j].1)) {
                    info.setk("depth", it(depth(&cands[j].1) + 1));
                }
            }
        }
        match last.iter_mut().find(|e| e.0 == k) {
            Some(e) => e.1 = i,
            None => last.push((k, i)),
        }
    }
    for w in cands.windows(2) {
        let ((b1, i1), (b2, i2)) = (&w[0], &w[1]);
        let (x, y) = (b1.bx("bbox"), b2.bx("bbox"));
        if !(*lvl.get(&key_of(i2)).unwrap() < *lvl.get(&key_of(i1)).unwrap() && i2.f("size") > i1.f("size")) {
            continue;
        }
        let h = pmin(x[3] - x[1], y[3] - y[1]);
        let same_row = pmin(x[3], y[3]) - pmax(x[1], y[1]) >= 0.6 * h && 0.0 <= y[0] - x[2] && y[0] - x[2] <= 12.0 * i1.f("size");
        let stacked = 0.0 <= y[1] - x[3] && y[1] - x[3] <= 0.8 * i1.f("size") && pmin(x[2], y[2]) - pmax(x[0], y[0]) > 0.0;
        if same_row || stacked {
            i1.setk("depth", i2.g("depth"));
        }
    }
}

fn unify_structural_depths(cands: &[(V, V)], lvl: &KMap<f64>) {
    let mut seen: Vec<(String, Vec<(i64, i64)>)> = vec![];
    for (_, info) in cands {
        let nk = nk_of(info);
        if is_struct_kind(&nk) {
            let nk = nk.unwrap();
            let d = depth(info);
            let e = match seen.iter_mut().find(|e| e.0 == nk) {
                Some(e) => e,
                None => {
                    seen.push((nk.clone(), vec![]));
                    seen.last_mut().unwrap()
                }
            };
            match e.1.iter_mut().find(|x| x.0 == d) {
                Some(x) => x.1 += 1,
                None => e.1.push((d, 1)),
            }
        }
    }
    let mut kinds: Vec<&(String, Vec<(i64, i64)>)> = seen.iter().filter(|e| e.1.iter().map(|x| x.1).sum::<i64>() >= 3).collect();
    kinds.sort_by_key(|e| rank_of(&e.0));
    if !kinds.iter().any(|e| e.1.len() >= 2) {
        return;
    }
    let mut u: Vec<(String, i64)> = vec![];
    let mut prev = 0;
    for e in &kinds {
        let tot: i64 = e.1.iter().map(|x| x.1).sum();
        let m = e.1.iter().filter(|x| x.1 as f64 >= 0.25 * tot as f64).map(|x| x.0).min().unwrap();
        let v = std::cmp::max(m, prev + 1);
        u.push((e.0.clone(), v));
        prev = v;
    }
    let uget = |nk: &Option<String>| -> Option<i64> { nk.as_ref().and_then(|k| u.iter().find(|e| e.0 == *k).map(|e| e.1)) };
    let mut stack: Vec<f64> = vec![];
    let mut pos: Vec<usize> = vec![];
    for (_, info) in cands {
        let r = rk(info, lvl);
        while !stack.is_empty() && *stack.last().unwrap() >= r {
            stack.pop();
        }
        pos.push(stack.len());
        stack.push(r);
    }
    let n = cands.len();
    let orig: Vec<i64> = cands.iter().map(|c| depth(&c.1)).collect();
    let title_lvl1 = cands.iter().filter(|c| depth(&c.1) == 1).count() <= 3;
    let mut want: Vec<Option<i64>> = vec![None; n];
    for i in 0..n {
        let nk = nk_of(&cands[i].1);
        if let Some(v) = uget(&nk) {
            want[i] = Some(v);
            continue;
        }
        for j in i + 1..n {
            if pos[j] <= pos[i] {
                break;
            }
            if let Some(v) = uget(&nk_of(&cands[j].1)) {
                let mut w = v - (pos[j] as i64 - pos[i] as i64);
                if title_lvl1 {
                    w = std::cmp::max(w, 2);
                }
                want[i] = Some(w);
                break;
            }
        }
    }
    let mut stk: Vec<(i64, i64, bool)> = vec![];
    for (i, (_, info)) in cands.iter().enumerate() {
        while stk.len() > pos[i] {
            stk.pop();
        }
        let nk_i = nk_of(info);
        let in_u = uget(&nk_i).is_some();
        let mut shift = stk.last().map_or(0, |s| s.0);
        match want[i] {
            Some(w) if 1 <= w && w < orig[i] => {
                let floor = if !stk.is_empty() && (stk.last().unwrap().2 || (hc("pdfunifloor") && !in_u)) { stk.last().unwrap().1 + 1 } else { 1 };
                let ww = std::cmp::max(w, floor);
                shift = if ww < orig[i] { ww - orig[i] } else { stk.last().map_or(0, |s| s.0) };
            }
            Some(w) if w >= orig[i] => shift = 0,
            _ => {}
        }
        let d = std::cmp::max(1, orig[i] + shift);
        info.setk("depth", it(d));
        stk.push((shift, d, want[i].map_or(false, |w| !in_u && 1 <= w && w < orig[i])));
    }
}

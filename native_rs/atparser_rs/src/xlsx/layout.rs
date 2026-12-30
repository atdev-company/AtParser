// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use super::fmt::{exotic, rx};
use super::rxs::*;
use crate::bail;
use crate::unitab2::is_w;
use crate::util::*;
use crate::val::*;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::hash::{BuildHasherDefault, Hasher};
use std::rc::Rc;

#[derive(Default, Clone, Copy)]
pub struct PH(u64);
impl Hasher for PH {
    fn finish(&self) -> u64 {
        self.0
    }
    fn write(&mut self, b: &[u8]) {
        for &x in b {
            self.0 = (self.0 ^ x as u64).wrapping_mul(0x100000001b3);
        }
    }
    fn write_i64(&mut self, i: i64) {
        self.0 = (self.0.rotate_left(29) ^ (i as u64)).wrapping_mul(0x9E3779B97F4A7C15);
    }
}
pub type Pos = (i64, i64);
pub type PMap<T> = HashMap<Pos, T, BuildHasherDefault<PH>>;
pub type PSet = HashSet<Pos, BuildHasherDefault<PH>>;
pub fn pmap<T>() -> PMap<T> {
    HashMap::default()
}
pub fn pset() -> PSet {
    HashSet::default()
}

pub type Cell = (Rc<str>, u8);
pub type Cells = PMap<Cell>;
#[derive(Clone, Copy, Default)]
pub struct Bold {
    pub b: bool,
    pub size: Option<f64>,
}
pub type BoldMap = PMap<Bold>;
pub type Merge = (i64, i64, i64, i64);
pub type BBox = [i64; 4];

#[derive(Clone, Default)]
pub struct LFlags {
    pub spacerow: bool,
    pub sheetghost: bool,
    pub xlsxrulebox: bool,
    pub sheetbox: bool,
    pub sheetsparse: bool,
    pub sheetside: bool,
    pub xlsrowspan: bool,
    pub sheetairy: bool,
    pub sheetstack: bool,
    pub sheettitle: bool,
    pub xlstitlerun: bool,
    pub sheetunit: bool,
    pub sheetnotes: bool,
    pub sheetnote2: bool,
    pub notelabel: bool,
    pub sheetwide: bool,
    pub sheetwide2: bool,
    pub sheetwide2xls: bool,
    pub xlsonecell: bool,
    pub sheethead: bool,
    pub blanksheet: bool,
    pub sheetgeneric: bool,
    pub sheettextbox: bool,
}
pub const LFLAG_NAMES: [&str; 23] = [
    "spacerow", "sheetghost", "xlsxrulebox", "sheetbox", "sheetsparse", "sheetside", "xlsrowspan", "sheetairy", "sheetstack", "sheettitle", "xlstitlerun", "sheetunit", "sheetnotes", "sheetnote2",
    "notelabel", "sheetwide", "sheetwide2", "sheetwide2xls", "xlsonecell", "sheethead", "blanksheet", "sheetgeneric", "sheettextbox",
];
impl LFlags {
    pub fn from_slice(v: &[bool]) -> LFlags {
        LFlags {
            spacerow: v[0],
            sheetghost: v[1],
            xlsxrulebox: v[2],
            sheetbox: v[3],
            sheetsparse: v[4],
            sheetside: v[5],
            xlsrowspan: v[6],
            sheetairy: v[7],
            sheetstack: v[8],
            sheettitle: v[9],
            xlstitlerun: v[10],
            sheetunit: v[11],
            sheetnotes: v[12],
            sheetnote2: v[13],
            notelabel: v[14],
            sheetwide: v[15],
            sheetwide2: v[16],
            sheetwide2xls: v[17],
            xlsonecell: v[18],
            sheethead: v[19],
            blanksheet: v[20],
            sheetgeneric: v[21],
            sheettextbox: v[22],
        }
    }
}

pub fn blk(items: Vec<(&'static str, V)>) -> V {
    dict(items)
}
fn style_bold(b: bool) -> V {
    dict(vec![("bold", V::Bool(b))])
}
pub fn para(text: &str, page: i64, bold: bool, extra: Vec<(&'static str, V)>) -> V {
    let mut v = vec![("t", s("p")), ("text", s(text)), ("role", s("paragraph")), ("page", V::Int(page)), ("style", style_bold(bold))];
    v.extend(extra);
    dict(v)
}

fn is_ascii_alpha_or_hangul(c: char) -> bool {
    c.is_ascii_alphabetic() || ('\u{ac00}'..='\u{d7a3}').contains(&c)
}

pub fn spacer_rows(fl: &LFlags, rowh: &HashMap<i64, f64>, cells: &Cells, dflt: f64) -> BTreeSet<i64> {
    if !fl.spacerow {
        return BTreeSet::new();
    }
    let txt: HashSet<i64> = cells.keys().map(|k| k.0).collect();
    let mut hs: Vec<f64> = rowh.iter().filter(|(r, h)| txt.contains(r) && **h > 0.0).map(|(_, h)| *h).collect();
    hs.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let mut rf = if hs.is_empty() { dflt } else { hs[hs.len() / 2] };
    if rf != 0.0 && dflt != 0.0 && rf > dflt * 1.5 {
        rf = rf.min(dflt);
    }
    rowh.iter().filter(|(r, h)| !txt.contains(r) && 0.0 < **h && **h < 0.55 * rf).map(|(r, _)| *r).collect()
}

pub type Links = Vec<(Pos, Rc<str>)>;

pub fn squeeze_rows(gaps: &BTreeSet<i64>, cells: &Cells, merges: &[Merge], bold: &BoldMap, links: &Links, hidden_rows: &HashSet<i64>) -> (Cells, Vec<Merge>, BoldMap, Links, HashSet<i64>) {
    let gs: Vec<i64> = gaps.iter().copied().collect();
    let sh = |r: i64| r - gs.partition_point(|&g| g < r) as i64;
    let mut nc = pmap();
    for ((r, c), v) in cells {
        nc.insert((sh(*r), *c), v.clone());
    }
    let mut nb = pmap();
    for ((r, c), v) in bold {
        nb.insert((sh(*r), *c), *v);
    }
    let mut nl: PMap<Rc<str>> = pmap();
    for ((r, c), v) in links {
        nl.insert((sh(*r), *c), v.clone());
    }
    let mut order: Vec<Pos> = Vec::new();
    let mut seen = pset();
    for ((r, c), _) in links {
        let k = (sh(*r), *c);
        if seen.insert(k) {
            order.push(k);
        }
    }
    let nlv: Links = order.into_iter().map(|k| (k, nl[&k].clone())).collect();
    let nm = merges.iter().map(|&(r0, c0, r1, c1)| (sh(r0), c0, sh(r0).max(sh(r1) - if gaps.contains(&r1) { 1 } else { 0 }), c1)).collect();
    let hr = hidden_rows.iter().filter(|r| !gaps.contains(r)).map(|&r| sh(r)).collect();
    (nc, nm, nb, nlv, hr)
}

pub fn chars_len(s: &str) -> usize {
    s.chars().count()
}
fn first_cols(cells: &Cells, r: i64, cols: &[i64]) -> Vec<i64> {
    cols.iter().copied().filter(|c| cells.contains_key(&(r, *c))).collect()
}

enum NK {
    One(String),
    Two(String, String),
}

#[allow(clippy::too_many_arguments)]
pub fn note_tail(fl: &LFlags, cells: &Cells, used_rows: &[i64], used_cols: &[i64], page: i64, xls: bool, any_one: bool) -> R<(Vec<i64>, Vec<V>)> {
    if used_cols.len() < 3 {
        return Ok((used_rows.to_vec(), vec![]));
    }
    let mut ks: Vec<Option<NK>> = Vec::with_capacity(used_rows.len());
    for &r in used_rows {
        let fc = first_cols(cells, r, used_cols);
        let k = if fc.len() == 1 {
            let (tx, kind) = &cells[&(r, fc[0])];
            let t = strip(tx).to_string();
            if any_one {
                Some(NK::One(t))
            } else if *kind == b's' && !rx20().is_match(&t) && xls && fl.sheetnote2 && fc[0] == used_cols[0] && chars_len(&t) >= 20 && split_ws_count(&t) >= 3 {
                Some(NK::One(t))
            } else if rx20().is_match(&t) && *kind == b's' {
                Some(NK::One(t))
            } else {
                None
            }
        } else if fc.len() == 2 {
            let a = strip(&cells[&(r, fc[0])].0).to_string();
            let (bt, bk) = &cells[&(r, fc[1])];
            let b = strip(bt).to_string();
            if rx21().is_match(&a) && chars_len(&b) >= 12 && chars_len(&b) > chars_len(&a) && *bk == b's' {
                Some(NK::Two(a, b))
            } else {
                None
            }
        } else {
            None
        };
        ks.push(k);
    }
    if !any_one && fl.notelabel {
        let mut lab = false;
        for i in 0..ks.len() {
            let one_lab = match &ks[i] {
                Some(NK::One(t)) => chars_len(t) <= 12 && rx20().is_match(t) && { let rs = rstrip(t); rs.ends_with(':') || rs.ends_with('：') },
                _ => false,
            };
            if one_lab {
                lab = true;
            } else if lab && ks[i].is_none() {
                let fc = first_cols(cells, used_rows[i], used_cols);
                if fc.len() == 1 && fc[0] == used_cols[0] && cells[&(used_rows[i], fc[0])].1 == b's' {
                    let t = strip(&cells[&(used_rows[i], fc[0])].0).to_string();
                    if chars_len(&t) >= 20 && split_ws_count(&t) >= 3 {
                        ks[i] = Some(NK::One(t));
                        continue;
                    }
                }
                lab = false;
            } else if ks[i].is_none() {
                lab = false;
            }
        }
    }
    let nk = ks.iter().filter(|k| k.is_some()).count();
    if nk * 2 >= used_rows.len() {
        return Ok((used_rows.to_vec(), vec![]));
    }
    let mut n = 0usize;
    while (n as i64) < ks.len() as i64 - 2 && ks[ks.len() - 1 - n].is_some() {
        n += 1;
    }
    if n == 0 {
        return Ok((used_rows.to_vec(), vec![]));
    }
    let mut out = Vec::new();
    for k in &ks[ks.len() - n..] {
        let txt = match k.as_ref().unwrap() {
            NK::One(t) => t.clone(),
            NK::Two(m, b) => {
                let one_char_class = { let mut it = m.chars(); match (it.next(), it.next()) { (Some(c), None) => is_ascii_alpha_or_hangul(c), _ => false } };
                if isdigit(m)? || one_char_class {
                    format!("{}. {}", m, b)
                } else {
                    format!("{} {}", m, b)
                }
            }
        };
        out.push(blk(vec![("t", s("p")), ("text", s(&txt)), ("role", s("paragraph")), ("page", V::Int(page)), ("style", style_bold(false)), ("sheet_note", V::Bool(true))]));
    }
    Ok((used_rows[..used_rows.len() - n].to_vec(), out))
}

pub enum Seg {
    T(Vec<i64>),
    P(Pos, String),
}

fn data_num(t: &str) -> bool {
    static A: std::sync::OnceLock<regex::Regex> = std::sync::OnceLock::new();
    let a = A.get_or_init(|| regex::Regex::new(r"[0-9]{1,3}(?:,[0-9]{3})+|[0-9]+\.[0-9]+|[0-9][\t\n\x0b\x0c\r\x1c-\x1f \x{85}\x{a0}\x{1680}\x{2000}-\x{200a}\x{2028}\x{2029}\x{202f}\x{205f}\x{3000}]*%|[$\x{20a9}\x{a3}\x{20ac}\x{ffe6}\x{a5}][\t\n\x0b\x0c\r\x1c-\x1f \x{85}\x{a0}\x{1680}\x{2000}-\x{200a}\x{2028}\x{2029}\x{202f}\x{205f}\x{3000}]*[0-9]").unwrap());
    if a.is_match(t) {
        return true;
    }
    let cs: Vec<char> = t.chars().collect();
    for i in 0..cs.len() {
        if !cs[i].is_ascii_digit() {
            continue;
        }
        let mut j = i + 1;
        while j < cs.len() && is_space(cs[j]) {
            j += 1;
        }
        let rest: String = cs[j..].iter().take(3).collect();
        let len = if rest.starts_with('원') { 1 } else if rest.starts_with("USD") || rest.starts_with("KRW") { 3 } else { 0 };
        if len > 0 {
            let nxt = cs.get(j + len);
            if nxt.map_or(true, |c| !is_w(*c)) {
                return true;
            }
        }
    }
    false
}

pub fn wide_split(cells: &Cells, merges: &[Merge], cols: &[i64], rows: &[i64], multi: bool, xg: bool) -> R<Vec<Seg>> {
    if cols.len() < 4 {
        return Ok(vec![Seg::T(rows.to_vec())]);
    }
    let mut mg: HashMap<Pos, Pos> = HashMap::new();
    for &(r0, c0, r1, c1) in merges {
        mg.insert((r0, c0), (r1, c1));
    }
    let mut brk: HashMap<i64, (Pos, String)> = HashMap::new();
    let mut skip: HashSet<i64> = HashSet::new();
    for (i, &r) in rows.iter().enumerate() {
        if skip.contains(&r) {
            continue;
        }
        if i == 0 {
            continue;
        }
        let fc = first_cols(cells, r, cols);
        if fc.len() != 1 {
            continue;
        }
        let m = match mg.get(&(r, fc[0])) {
            Some(m) => *m,
            None => continue,
        };
        if m.0 != r && !multi {
            continue;
        }
        if m.0 != r {
            let cov: Vec<i64> = rows.iter().copied().filter(|&x| r < x && x <= m.0).collect();
            if cov.iter().any(|&x| cols.iter().any(|&c| cells.contains_key(&(x, c)))) {
                continue;
            }
            skip.extend(cov);
        }
        let span = cols.iter().filter(|&&c| fc[0] <= c && c <= m.1).count();
        let t = strip(&cells[&(r, fc[0])].0).to_string();
        if multi && i == rows.len() - 1 && m.0 == r && !t.split('\n').any(|x| rx22().is_match(strip(x))) {
            continue;
        }
        if i == rows.len() - 1 && !multi {
            continue;
        }
        if xg && !t.contains('\n') && (m.0 != r || i == rows.len() - 1) {
            let sec_label = rx25().is_match(&t);
            let tt: String = if !sec_label {
                match rx22().find(&t) {
                    Some(mm) => t[mm.end()..].to_string(),
                    None => t.clone(),
                }
            } else {
                let ci = t.find('.').unwrap();
                t[ci + 1..].to_string()
            };
            if data_num(&tt) {
                continue;
            }
            if sec_label && 0 < i && i < rows.len() - 1 && cols.iter().filter(|&&c| cells.contains_key(&(rows[i - 1], c))).count() >= 2 && cols.iter().filter(|&&c| cells.contains_key(&(rows[i + 1], c))).count() >= 2 {
                continue;
            }
        }
        if span as f64 >= 0.9 * cols.len() as f64 && chars_len(&t) >= 12 && split_ws_count(&t) >= 2 {
            brk.insert(r, ((r, fc[0]), t));
        }
    }
    if brk.is_empty() {
        return Ok(vec![Seg::T(rows.to_vec())]);
    }
    let mut out = Vec::new();
    let mut cur: Vec<i64> = Vec::new();
    for &r in rows {
        if skip.contains(&r) {
            continue;
        }
        if let Some(b) = brk.get(&r) {
            if !cur.is_empty() {
                out.push(Seg::T(std::mem::take(&mut cur)));
            }
            out.push(Seg::P(b.0, b.1.clone()));
        } else {
            cur.push(r);
        }
    }
    if !cur.is_empty() {
        out.push(Seg::T(cur));
    }
    Ok(out)
}

pub fn is_default_sheet(t: &str, loc: bool) -> bool {
    rx27().is_match(t) || (loc && rx28().is_match(t))
}

pub fn drop_blank_sheets(fl: &LFlags, per: Vec<Vec<V>>, loc: bool) -> Vec<Vec<V>> {
    if !fl.blanksheet {
        return per;
    }
    let blank: Vec<bool> = per.iter().map(|bl| bl.len() <= 1 && (bl.is_empty() || is_default_sheet(strip(&bl[0].text("text")), loc))).collect();
    if per.iter().all(|bl| bl.len() <= 1) {
        return per;
    }
    per.into_iter().zip(blank).filter(|(_, b)| !*b).map(|(bl, _)| bl).collect()
}

pub fn generic_sheet_title(fl: &LFlags, per: Vec<Vec<V>>, from_xls: bool) -> Vec<Vec<V>> {
    if !from_xls || !fl.sheetgeneric {
        return per;
    }
    let mut out = Vec::new();
    for bl in per {
        let mut bl = bl;
        if !bl.is_empty() && bl[0].get("sheet_name").map_or(false, |v| v.truthy()) && is_default_sheet_plain(strip(&bl[0].text("text"))) {
            let rest_first_ok = bl.len() > 1 && bl[1].text("t").as_ref() == "p" && bl[1].get("sheet_title").map_or(false, |v| v.truthy());
            if rest_first_ok {
                let nb = bl[1].with(vec![("outline", V::Int(1)), ("sheet_name", V::Bool(true)), ("role", s("paragraph")), ("style", style_bold(true))]);
                let mut nl = vec![nb];
                nl.extend(bl.drain(2..));
                bl = nl;
            }
        }
        out.push(bl);
    }
    out
}
fn is_default_sheet_plain(t: &str) -> bool {
    rx27().is_match(t)
}

pub fn shape_pos_key(b: &BBox) -> (i64, i64, i64, i64) {
    (b[0], b[1], b[2], b[3])
}

fn cols_of(b: &BBox, occupied: &Cells) -> BTreeSet<i64> {
    (b[1]..=b[3]).filter(|&c| (b[0]..=b[2]).any(|r| occupied.contains_key(&(r, c)))).collect()
}
fn rows_of(b: &BBox, occupied: &Cells) -> BTreeSet<i64> {
    (b[0]..=b[2]).filter(|&r| (b[1]..=b[3]).any(|c| occupied.contains_key(&(r, c)))).collect()
}
fn inter_len(a: &BTreeSet<i64>, b: &BTreeSet<i64>) -> usize {
    a.intersection(b).count()
}
fn union_len(a: &BTreeSet<i64>, b: &BTreeSet<i64>) -> usize {
    a.union(b).count()
}
fn ubox(a: &BBox, b: &BBox) -> BBox {
    [a[0].min(b[0]), a[1].min(b[1]), a[2].max(b[2]), a[3].max(b[3])]
}

pub fn merge_bordered(mut boxes: Vec<BBox>, bordered: &PSet, max_cells: usize) -> Vec<BBox> {
    if bordered.len() > max_cells {
        return boxes;
    }
    let mut comp: PMap<usize> = pmap();
    let mut cid = 0usize;
    for &p in bordered {
        if comp.contains_key(&p) {
            continue;
        }
        let mut stack = vec![p];
        comp.insert(p, cid);
        while let Some(q) = stack.pop() {
            for n in [(q.0 + 1, q.1), (q.0 - 1, q.1), (q.0, q.1 + 1), (q.0, q.1 - 1)] {
                if bordered.contains(&n) && !comp.contains_key(&n) {
                    comp.insert(n, cid);
                    stack.push(n);
                }
            }
        }
        cid += 1;
    }
    let ids = |b: &BBox| -> HashSet<usize> {
        let mut s = HashSet::new();
        for r in b[0]..=b[2] {
            for c in b[1]..=b[3] {
                if let Some(i) = comp.get(&(r, c)) {
                    s.insert(*i);
                }
            }
        }
        s
    };
    let mut changed = true;
    while changed {
        changed = false;
        let bid: Vec<HashSet<usize>> = boxes.iter().map(&ids).collect();
        'o: for i in 0..boxes.len() {
            for j in i + 1..boxes.len() {
                let (a, b) = (boxes[i], boxes[j]);
                let ov = a[3].min(b[3]) - a[1].max(b[1]) + 1;
                let narrow = (a[3] - a[1]).min(b[3] - b[1]) + 1;
                let stacked = (a[2] < b[0] || b[2] < a[0]) && ov as f64 >= 0.5 * narrow as f64;
                if !bid[i].is_empty() && bid[i].intersection(&bid[j]).next().is_some() && stacked {
                    boxes[i] = ubox(&a, &b);
                    boxes.remove(j);
                    changed = true;
                    break 'o;
                }
            }
        }
    }
    boxes
}

pub type Sides = PMap<[bool; 4]>;
fn side0(sides: &Sides, p: Pos) -> [bool; 4] {
    sides.get(&p).copied().unwrap_or([false; 4])
}
fn ruled_box(b: &BBox, occupied: &Cells, sides: &Sides) -> bool {
    let (r0, c0, r1, c1) = (b[0], b[1], b[2], b[3]);
    if r1 - r0 > 2 {
        return false;
    }
    let cols: Vec<i64> = (c0..=c1).filter(|&c| (r0..=r1).any(|r| occupied.contains_key(&(r, c)))).collect();
    for r in r0..=r1 {
        if !(side0(sides, (r, c0))[0] && side0(sides, (r, c1))[1]) {
            return false;
        }
    }
    cols.iter().all(|&c| side0(sides, (r0, c))[2] && side0(sides, (r1, c))[3])
}
fn own_box_idx(a: &BBox, bi: usize, boxes: &[BBox], occupied: &Cells, sides: &Sides) -> bool {
    let b = &boxes[bi];
    if b[0] <= a[2] + 1 || a[2] - a[0] < 1 || b[2] - b[0] != 1 || !ruled_box(b, occupied, sides) {
        return false;
    }
    if boxes.iter().enumerate().any(|(k, x)| k != bi && x[0] <= b[2] && x[2] >= b[0]) {
        return false;
    }
    let txt = |r: i64| (b[1]..=b[3]).any(|c| occupied.get(&(r, c)).map_or(false, |v| !strip(&v.0).is_empty()));
    if !(txt(b[0]) && txt(b[2])) {
        return false;
    }
    !((a[2] + 1)..b[0]).any(|r| (b[1]..=b[3]).any(|c| sides.contains_key(&(r, c))))
}

fn isolated(boxes: &[BBox], i: usize, j: usize) -> bool {
    let (a, b) = (&boxes[i], &boxes[j]);
    let (r0, r1) = (a[0].min(b[0]), a[2].max(b[2]));
    let (c0, c1) = (a[1].min(b[1]), a[3].max(b[3]));
    for (k, x) in boxes.iter().enumerate() {
        if k == i || k == j || x[2] < r0 || x[0] > r1 {
            continue;
        }
        if x[3] >= c0 - 5 && x[1] <= c1 + 5 {
            return false;
        }
    }
    true
}

fn info(b: &BBox, occupied: &Cells) -> Option<(BTreeSet<i64>, BTreeSet<i64>)> {
    if (b[2] - b[0] + 1) * (b[3] - b[1] + 1) > 200000 {
        return None;
    }
    Some((rows_of(b, occupied), cols_of(b, occupied)))
}

pub fn merge_sparse_columns(boxes: &mut Vec<BBox>, occupied: &Cells, pair: bool, rb: Option<&Sides>) {
    let mut changed = true;
    while changed {
        changed = false;
        boxes.sort_by_key(|b| (b[1], b[0]));
        'o: for i in 0..boxes.len() {
            for j in 0..boxes.len() {
                if i == j {
                    continue;
                }
                let (a, b) = (boxes[i], boxes[j]);
                let gap = b[1] - a[3] - 1;
                if !(1..=4).contains(&gap) {
                    continue;
                }
                let (ia, ib) = match (info(&a, occupied), info(&b, occupied)) {
                    (Some(x), Some(y)) => (x, y),
                    _ => continue,
                };
                if ia.1.len() > 1 && ib.1.len() > 1 {
                    continue;
                }
                let small = ia.0.len().min(ib.0.len());
                let cond_pair = pair || rb.map_or(false, |sd| ruled_box(&ubox(&a, &b), occupied, sd));
                if cond_pair && ia.1.len() == 1 && ib.1.len() == 1 && ia.0.len() == 2 && ia.0 == ib.0 && gap <= 2 && ia.0.iter().max().unwrap() - ia.0.iter().min().unwrap() == 1 && isolated(boxes, i, j) {
                } else if small < 3 {
                    let (sm, bg) = if ia.0.len() <= ib.0.len() { (&ia, &ib) } else { (&ib, &ia) };
                    if !(sm.1.len() <= 1 && sm.0.is_subset(&bg.0) && (bg.0.len() >= 3 || bg.1.len() >= 5)) {
                        continue;
                    }
                } else if (inter_len(&ia.0, &ib.0) as f64) < 0.5 * small as f64 {
                    continue;
                }
                boxes[i] = ubox(&a, &b);
                boxes.remove(j);
                changed = true;
                break 'o;
            }
        }
    }
}

fn numv(t: &str) -> bool {
    rx29().is_match(t)
}

fn side_values(ib: &(BTreeSet<i64>, BTreeSet<i64>), occupied: &Cells) -> bool {
    let c = *ib.1.iter().next().unwrap();
    let mut rows: Vec<i64> = ib.0.iter().copied().filter(|&r| occupied.contains_key(&(r, c))).collect();
    rows.sort();
    let rows = if rows.is_empty() { rows } else { rows[1..].to_vec() };
    let vals: Vec<&Cell> = rows.iter().map(|r| &occupied[&(*r, c)]).filter(|v| !strip(&v.0).is_empty()).collect();
    if vals.len() < 4 {
        return false;
    }
    let num = vals.iter().filter(|v| v.1 == b'n' || numv(&v.0)).count();
    num as f64 >= 0.8 * vals.len() as f64
}

fn side_rephead(ia: &(BTreeSet<i64>, BTreeSet<i64>), ib: &(BTreeSet<i64>, BTreeSet<i64>), occupied: &Cells) -> bool {
    let heads = |inf: &(BTreeSet<i64>, BTreeSet<i64>)| -> BTreeSet<String> {
        let mut out = BTreeSet::new();
        for r in inf.0.iter().take(2) {
            for c in inf.1.iter() {
                if let Some(v) = occupied.get(&(*r, *c)) {
                    if v.1 != b'n' && !strip(&v.0).is_empty() && !numv(&v.0) {
                        let t = strip(&v.0).to_lowercase();
                        out.insert(rx30().replace_all(&t, " ").into_owned());
                    }
                }
            }
        }
        out
    };
    let titled = |inf: &(BTreeSet<i64>, BTreeSet<i64>)| -> bool {
        let rs: Vec<i64> = inf.0.iter().copied().collect();
        if rs.len() < 2 {
            return false;
        }
        let txt = |r: i64, c: i64| occupied.get(&(r, c)).map_or(false, |v| !strip(&v.0).is_empty());
        let top: Vec<i64> = inf.1.iter().copied().filter(|&c| txt(rs[0], c)).collect();
        let nxt: Vec<i64> = inf.1.iter().copied().filter(|&c| txt(rs[1], c)).collect();
        top.len() == 1 && nxt.len() >= 2 && occupied[&(rs[0], top[0])].1 != b'n'
    };
    if titled(ia) && titled(ib) {
        return true;
    }
    let (ha, hb) = (heads(ia), heads(ib));
    let sh = ha.intersection(&hb).count();
    sh >= 2 && sh as f64 >= 0.5 * ha.len().min(hb.len()) as f64
}

pub fn merge_side_by_side(boxes: &mut Vec<BBox>, occupied: &Cells) {
    let mut changed = true;
    while changed {
        changed = false;
        boxes.sort_by_key(|b| (b[1], b[0]));
        'o: for i in 0..boxes.len() {
            for j in 0..boxes.len() {
                if i == j {
                    continue;
                }
                let (a, b) = (boxes[i], boxes[j]);
                if !(1..=4).contains(&(b[1] - a[3] - 1)) || (a[0] - b[0]).abs() > 1 {
                    continue;
                }
                let (ia, ib) = match (info(&a, occupied), info(&b, occupied)) {
                    (Some(x), Some(y)) => (x, y),
                    _ => continue,
                };
                if ia.1.len() < 2 || ib.1.len() < 2 {
                    continue;
                }
                let small = ia.0.len().min(ib.0.len());
                if small < 5 || (inter_len(&ia.0, &ib.0) as f64) < 0.9 * union_len(&ia.0, &ib.0) as f64 {
                    continue;
                }
                if !side_values(&ib, occupied) {
                    continue;
                }
                if side_rephead(&ia, &ib, occupied) {
                    continue;
                }
                boxes[i] = ubox(&a, &b);
                boxes.remove(j);
                changed = true;
                break 'o;
            }
        }
    }
}

pub fn merge_rowspan_side(boxes: &mut Vec<BBox>, occupied: &Cells, merges: &[Merge]) -> R<()> {
    let label_box = |b: &BBox| -> bool {
        let (r0, c0, r1, c1) = (b[0], b[1], b[2], b[3]);
        if r1 - r0 < 1 {
            return false;
        }
        let pos: Vec<Pos> = occupied.keys().copied().filter(|p| r0 <= p.0 && p.0 <= r1 && c0 <= p.1 && p.1 <= c1).collect();
        if pos.is_empty() {
            return false;
        }
        let mm: Vec<&Merge> = merges.iter().filter(|m| m.0 == r0 && m.2 == r1 && c0 <= m.1 && m.3 <= c1).collect();
        let mut cov = pset();
        for m in &mm {
            for r in m.0..=m.2 {
                for c in m.1..=m.3 {
                    cov.insert((r, c));
                }
            }
        }
        !mm.is_empty() && pos.iter().all(|p| cov.contains(p))
    };
    let nrows = |b: &BBox| -> usize { occupied.keys().filter(|p| b[0] <= p.0 && p.0 <= b[2] && b[1] <= p.1 && p.1 <= b[3]).map(|p| p.0).collect::<HashSet<_>>().len() };
    let mut changed = true;
    while changed {
        changed = false;
        'o: for i in 0..boxes.len() {
            for j in 0..boxes.len() {
                if i == j {
                    continue;
                }
                let (a, b) = (boxes[i], boxes[j]);
                if !(1..=2).contains(&(b[1] - a[3] - 1)) || a[0] != b[0] || a[2] != b[2] {
                    continue;
                }
                let cond = (label_box(&a) && nrows(&b) >= 2 && !label_box(&b)) || (label_box(&b) && nrows(&a) >= 2 && !label_box(&a));
                if !cond {
                    continue;
                }
                boxes[i] = ubox(&a, &b);
                boxes.remove(j);
                changed = true;
                break 'o;
            }
        }
    }
    Ok(())
}

pub fn merge_airy_rows(boxes: &mut Vec<BBox>, occupied: &Cells, two: bool, rb: Option<&Sides>) {
    let mut changed = true;
    while changed {
        changed = false;
        boxes.sort_by_key(|b| (b[0], b[1]));
        'o: for i in 0..boxes.len() {
            let a = boxes[i];
            let ca = cols_of(&a, occupied);
            if ca.len() < 2 {
                continue;
            }
            for j in 0..boxes.len() {
                let b = boxes[j];
                if i == j || b[2] - b[0] > 1 || b[0] != a[2] + 2 {
                    continue;
                }
                let cb = cols_of(&b, occupied);
                if let Some(sd) = rb {
                    if own_box_idx(&a, j, boxes, occupied, sd) {
                        continue;
                    }
                }
                let ic = inter_len(&ca, &cb) as f64;
                if cb.len() < 2 || ic < 0.75 * cb.len() as f64 {
                    continue;
                }
                if a[2] - a[0] < 1 && ic < 0.5 * ca.len() as f64 {
                    continue;
                }
                if a[2] - a[0] >= 1 && ic < 0.5 * ca.len() as f64 && cb.len() < 3 {
                    continue;
                }
                if two && a[2] - a[0] >= 1 && b[2] - b[0] == 1 && ic <= 0.5 * ca.len() as f64 && cb.len() < 3 {
                    continue;
                }
                boxes[i] = [a[0], a[1].min(b[1]), b[2], a[3].max(b[3])];
                boxes.remove(j);
                changed = true;
                break 'o;
            }
        }
    }
}

pub fn merge_stacked(boxes: &mut Vec<BBox>, occupied: &Cells, cells: &Cells, gap_max: i64, jac: f64, min_cols: usize) {
    let mut changed = true;
    while changed {
        changed = false;
        boxes.sort_by_key(|b| (b[0], b[1]));
        'o: for i in 0..boxes.len() {
            let a = boxes[i];
            let ca = cols_of(&a, occupied);
            if ca.len() < min_cols {
                continue;
            }
            for j in 0..boxes.len() {
                let b = boxes[j];
                if i == j || !(a[2] + 2 <= b[0] && b[0] <= a[2] + 1 + gap_max) {
                    continue;
                }
                let cb = cols_of(&b, occupied);
                if cb.len() < min_cols || (inter_len(&ca, &cb) as f64) < jac * union_len(&ca, &cb) as f64 || a[2] == a[0] {
                    continue;
                }
                let fb: Vec<String> = cb.iter().filter(|&&c| cells.contains_key(&(b[0], c))).map(|&c| strip(&cells[&(b[0], c)].0).to_string()).collect();
                if fb.len() as f64 <= 0.5 * cb.len() as f64 {
                    continue;
                }
                let fa: Vec<String> = ca.iter().filter(|&&c| cells.contains_key(&(a[0], c))).map(|&c| strip(&cells[&(a[0], c)].0).to_string()).collect();
                if fb.len() >= 2 && fa == fb {
                    continue;
                }
                boxes[i] = [a[0], a[1].min(b[1]), b[2], a[3].max(b[3])];
                boxes.remove(j);
                changed = true;
                break 'o;
            }
        }
    }
}

fn sh_depth(t: &str) -> R<Option<i64>> {
    let m32 = roman_match(t);
    if let Some(g1) = m32 {
        if g1 {
            return Ok(Some(1));
        }
    }
    if rx31().is_match(t) || m32.is_some() || rx36().is_match(t) {
        return Ok(Some(0));
    }
    if rx33().is_match(t) {
        return Ok(Some(1));
    }
    if rx34().is_match(t) {
        return Ok(Some(0));
    }
    if rx35().is_match(t) {
        return Ok(Some(1));
    }
    Ok(None)
}
fn roman_match(t: &str) -> Option<bool> {
    static REST: std::sync::OnceLock<regex::Regex> = std::sync::OnceLock::new();
    let ws = super::rxs::WS;
    let rest = REST.get_or_init(|| regex::Regex::new(&format!(r"^[{ws}]*[-.)\x{{2013}}]?[{ws}]*([0-9]{{1,2}}[{ws}]*[.)])?[{ws}]*[^{ws}]", ws = ws)).unwrap());
    let mut it = t.char_indices();
    let (_, c0) = it.next()?;
    let tail_at: usize;
    if ('\u{2160}'..='\u{216b}').contains(&c0) {
        tail_at = c0.len_utf8();
    } else {
        let mut n = 0;
        let mut end = 0;
        for (i, c) in t.char_indices() {
            if matches!(c, 'I' | 'V' | 'X') {
                n += 1;
                end = i + 1;
            } else {
                break;
            }
        }
        if n == 0 || n > 4 {
            return None;
        }
        let nx = t[end..].chars().next()?;
        if !(matches!(nx, '.' | ')' | '-') || is_space(nx)) {
            return None;
        }
        tail_at = end;
    }
    let m = rest.captures(&t[tail_at..])?;
    Some(m.get(1).is_some())
}

pub fn sheet_heads(fl: &LFlags, out: &mut [V], cells: &Cells, merges: &[Merge], bold: &BoldMap) -> R<()> {
    let _ = fl;
    if cells.is_empty() {
        return Ok(());
    }
    let mut rows: HashMap<i64, Vec<i64>> = HashMap::new();
    for &(r, c) in cells.keys() {
        rows.entry(r).or_default().push(c);
    }
    let size_of = |k: &Pos| -> Option<f64> { bold.get(k).and_then(|b| b.size).filter(|s| *s != 0.0) };
    let szs: Vec<f64> = cells.keys().filter_map(size_of).collect();
    if szs.is_empty() {
        return Ok(());
    }
    if szs.iter().any(|s| !s.is_finite()) {
        bail!("size-nonfinite");
    }
    let mut cnt: Vec<(f64, usize)> = Vec::new();
    for s in &szs {
        match cnt.iter_mut().find(|e| e.0 == *s) {
            Some(e) => e.1 += 1,
            None => cnt.push((*s, 1)),
        }
    }
    let mx = cnt.iter().map(|e| e.1).max().unwrap();
    if cnt.iter().filter(|e| e.1 == mx).count() > 1 {
        bail!("modal-tie");
    }
    let modal = cnt.iter().find(|e| e.1 == mx).unwrap().0;
    let nonempty: BTreeSet<i64> = rows.keys().copied().collect();
    let pos: HashMap<i64, usize> = nonempty.iter().enumerate().map(|(i, r)| (*r, i)).collect();
    let mut mg: HashMap<Pos, Pos> = HashMap::new();
    for &(r0, c0, r1, c1) in merges {
        mg.insert((r0, c0), (r1, c1));
    }
    let width = rows.values().map(|v| *v.iter().max().unwrap()).max().unwrap() - rows.values().map(|v| *v.iter().min().unwrap()).min().unwrap() + 1;
    let one = |r: i64| rows.get(&r).map_or(false, |v| v.len() == 1);
    let isbold = |r: i64| one(r) && bold.get(&(r, rows[&r][0])).map_or(false, |b| b.b);
    let mut tstart: HashSet<i64> = HashSet::new();
    for b in out.iter() {
        if b.text("t").as_ref() == "table" {
            if let Some(V::Int(r)) = b.get("row0") {
                tstart.insert(r);
            }
        }
    }
    let mut cand: Vec<(usize, bool, i64)> = Vec::new();
    let mut seen_title = false;
    for (i, b) in out.iter().enumerate() {
        let r = match b.get("row0") {
            Some(V::Int(r)) => r,
            _ => continue,
        };
        let truthy = |k: &str| b.get(k).map_or(false, |v| v.truthy());
        if b.text("t").as_ref() != "p" || truthy("sheet_note") || truthy("in_diagram") || truthy("textbox") || !one(r) {
            continue;
        }
        let t = strip(&b.text("text")).to_string();
        let c = rows[&r][0];
        if t.is_empty() || chars_len(&t) > 60 || split_ws_count(&t) > 9 || rx38().is_match(&t) || rx26().is_match(&t) || rx39().is_match(&t) {
            continue;
        }
        if t.chars().filter(|&ch| crate::xtab::isalpha(ch)).count() < 2 {
            continue;
        }
        let sz = size_of(&(r, c)).unwrap_or(modal);
        let bd = bold.get(&(r, c)).map_or(false, |b| b.b);
        let m = mg.get(&(r, c));
        let span = m.map_or(1, |m| m.1 - c + 1);
        let k = pos[&r];
        let pr_bold = isbold(r - 1);
        let nx_bold = isbold(r + 1);
        let big = sz >= modal * 1.15 && sz >= modal + 1.5;
        let dep = sh_depth(&t)?;
        let above_tab = (1..=3).any(|d| tstart.contains(&(r + d)));
        let title = dep.is_none() && k <= 2 && (big || (bd && sz > modal)) && !seen_title && !tstart.iter().any(|&x| x < r);
        if title {
            seen_title = true;
        }
        let mut sect = false;
        if !title && dep.is_some() && !rx37().is_match(&t) {
            let wide = span as f64 >= (3.0f64).max(0.5 * width as f64);
            if dep == Some(0) && (rx31().is_match(&t) || roman_match(&t).is_some() || rx36().is_match(&t)) {
                sect = (bd || sz > modal || wide || above_tab) && !(pr_bold && nx_bold);
            } else {
                sect = wide && (bd || sz > modal) && !(pr_bold && nx_bold);
            }
        }
        if title || sect {
            cand.push((i, title, dep.unwrap_or(0)));
        }
    }
    if cand.is_empty() || cand.len() > 40 {
        return Ok(());
    }
    for (i, title, dep) in cand {
        let b = &out[i];
        if title {
            b.set("sheet_title", V::Bool(true));
            continue;
        }
        b.set("outline", V::Int(2 + dep));
        b.set("role", s("paragraph"));
        b.set("sheet_head", V::Bool(true));
        let st = b.get("style");
        let nst = match st {
            Some(V::Dict(d)) if !d.borrow().is_empty() => {
                let n = dict(d.borrow().clone());
                n.set("bold", V::Bool(true));
                n
            }
            _ => dict(vec![("bold", V::Bool(true))]),
        };
        b.set("style", nst);
    }
    Ok(())
}

pub fn table(cells: &Cells, merges: &[Merge], bold: &BoldMap, links: &PMap<Rc<str>>, rows: &[i64], cols: &[i64], page: i64) -> V {
    let rix: HashMap<i64, usize> = rows.iter().enumerate().map(|(i, r)| (*r, i)).collect();
    let cix: HashMap<i64, usize> = cols.iter().enumerate().map(|(i, r)| (*r, i)).collect();
    let mut mstart: PMap<(usize, usize)> = pmap();
    let mut covered = pset();
    for &(r0, c0, r1, c1) in merges {
        if rix.contains_key(&r0) && cix.contains_key(&c0) {
            let rr: Vec<i64> = rows.iter().copied().filter(|&r| r0 <= r && r <= r1).collect();
            let cc: Vec<i64> = cols.iter().copied().filter(|&c| c0 <= c && c <= c1).collect();
            mstart.insert((r0, c0), (rr.len(), cc.len()));
            for &r in &rr {
                for &c in &cc {
                    if (r, c) != (r0, c0) {
                        covered.insert((r, c));
                    }
                }
            }
        }
    }
    let mut grid: Vec<V> = Vec::with_capacity(rows.len());
    for &r in rows {
        let mut row: Vec<V> = Vec::with_capacity(cols.len());
        for &c in cols {
            if covered.contains(&(r, c)) {
                continue;
            }
            let (rs, cs) = mstart.get(&(r, c)).copied().unwrap_or((1, 1));
            let txt: Rc<str> = cells.get(&(r, c)).map(|v| v.0.clone()).unwrap_or_else(|| Rc::from(""));
            let kids = if !txt.is_empty() {
                let lk = match links.get(&(r, c)) {
                    Some(l) => list(vec![tuple(vec![V::Str(txt.clone()), V::Str(l.clone())])]),
                    None => V::None,
                };
                list(vec![dict(vec![("t", s("p")), ("text", V::Str(txt.clone())), ("role", s("paragraph")), ("page", V::Int(page)), ("links", lk)])])
            } else {
                list(vec![])
            };
            row.push(dict(vec![("r", V::Int(rix[&r] as i64)), ("c", V::Int(cix[&c] as i64)), ("rs", V::Int(rs as i64)), ("cs", V::Int(cs as i64)), ("header", V::Bool(false)), ("kids", kids)]));
        }
        grid.push(list(row));
    }
    let first: Vec<Option<&Cell>> = cols.iter().map(|c| cells.get(&(rows[0], *c))).collect();
    let second: Vec<Option<&Cell>> = if rows.len() > 1 { cols.iter().map(|c| cells.get(&(rows[1], *c))).collect() } else { vec![] };
    let h1 = first.iter().all(|x| x.map_or(true, |x| x.1 == b's')) && second.iter().any(|x| x.map_or(false, |x| x.1 == b'n' || x.1 == b'd'));
    let h2 = cols.iter().filter(|c| cells.contains_key(&(rows[0], **c))).all(|c| bold.get(&(rows[0], *c)).map_or(false, |b| b.b));
    if h1 || h2 {
        if let V::List(g0) = &grid[0] {
            for cell in g0.borrow().iter() {
                cell.set("header", V::Bool(true));
            }
        }
    }
    dict(vec![("t", s("table")), ("rows", list(grid)), ("ncols", V::Int(cols.len() as i64)), ("kind", s("sheet")), ("page", V::Int(page))])
}

pub struct RegionCtx<'a> {
    pub fl: &'a LFlags,
    pub from_xls: bool,
    pub grid: bool,
    pub bordered: &'a PSet,
    pub sides: &'a Sides,
    pub sheethead: bool,
}

fn cc_boxes(occupied: &Cells) -> Vec<BBox> {
    let mut ps: Vec<Pos> = occupied.keys().copied().collect();
    ps.sort_unstable();
    let mut seen = pset();
    let mut boxes = Vec::new();
    for p in ps {
        if seen.contains(&p) {
            continue;
        }
        let mut stack = vec![p];
        seen.insert(p);
        let mut bx = [p.0, p.1, p.0, p.1];
        while let Some(q) = stack.pop() {
            bx[0] = bx[0].min(q.0);
            bx[1] = bx[1].min(q.1);
            bx[2] = bx[2].max(q.0);
            bx[3] = bx[3].max(q.1);
            for dr in -1..=1 {
                for dc in -1..=1 {
                    let n = (q.0 + dr, q.1 + dc);
                    if occupied.contains_key(&n) && !seen.contains(&n) {
                        seen.insert(n);
                        stack.push(n);
                    }
                }
            }
        }
        boxes.push(bx);
    }
    boxes
}

fn nf(cells: &Cells, r: i64, c0: i64, c1: i64) -> usize {
    (c0..=c1).filter(|&c| cells.contains_key(&(r, c))).count()
}

#[allow(clippy::too_many_arguments)]
pub fn regions(cx: &RegionCtx, cells0: &Cells, merges0: &[Merge], bold0: &BoldMap, links0: &Links, page: i64, hidden_rows0: &HashSet<i64>, hidden_cols: &HashSet<i64>, gap_rows: &BTreeSet<i64>, ghost0: &PSet) -> R<Vec<V>> {
    let fl = cx.fl;
    let grid = cx.grid;
    let from_xls = cx.from_xls;
    let mut ghost: PSet = if !ghost0.is_empty() && !cells0.is_empty() && !grid && fl.sheetghost { ghost0.clone() } else { pset() };
    if !ghost.is_empty() {
        let mr = cells0.keys().map(|k| k.0).max().unwrap() + 30;
        let mc = cells0.keys().map(|k| k.1).max().unwrap() + 2;
        ghost = ghost.into_iter().filter(|g| g.0 <= mr && g.1 <= mc && !cells0.contains_key(g)).collect();
    }
    let (cells, merges, bold, links_v, hidden_rows);
    if !gap_rows.is_empty() {
        let (a, b, c, d, e) = squeeze_rows(gap_rows, cells0, merges0, bold0, links0, hidden_rows0);
        cells = a;
        merges = b;
        bold = c;
        links_v = d;
        hidden_rows = e;
        if !ghost.is_empty() {
            let gs: Vec<i64> = gap_rows.iter().copied().collect();
            ghost = ghost.into_iter().filter(|(r, _)| !gap_rows.contains(r)).map(|(r, c)| (r - gs.partition_point(|&g| g < r) as i64, c)).collect();
        }
    } else {
        cells = cells0.clone();
        merges = merges0.to_vec();
        bold = bold0.clone();
        links_v = links0.clone();
        hidden_rows = hidden_rows0.clone();
    }
    let mut links: PMap<Rc<str>> = pmap();
    for (k, v) in &links_v {
        links.insert(*k, v.clone());
    }
    let mut rb: Option<Sides> = None;
    if !cx.sides.is_empty() && !grid && fl.xlsxrulebox && !from_xls {
        let r = if !gap_rows.is_empty() {
            let gs: Vec<i64> = gap_rows.iter().copied().collect();
            let mut m: Sides = pmap();
            for ((r, c), v) in cx.sides.iter() {
                if !gap_rows.contains(r) {
                    m.insert((r - gs.partition_point(|&g| g < *r) as i64, *c), *v);
                }
            }
            m
        } else {
            cx.sides.clone()
        };
        if !r.is_empty() {
            rb = Some(r);
        }
    }
    let mut occupied: Cells = cells.clone();
    for &(r0, c0, r1, c1) in &merges {
        for r in r0..=r1 {
            for c in c0..=c1 {
                if (r, c) != (r0, c0) && cells.contains_key(&(r0, c0)) {
                    occupied.entry((r, c)).or_insert_with(|| (Rc::from(""), b'm'));
                }
            }
        }
    }
    let mut boxes = cc_boxes(&occupied);
    let mut changed = true;
    while changed {
        changed = false;
        'o: for i in 0..boxes.len() {
            for j in i + 1..boxes.len() {
                let (a, b) = (boxes[i], boxes[j]);
                if !(a[2] < b[0] || b[2] < a[0] || a[3] < b[1] || b[3] < a[1]) {
                    boxes[i] = ubox(&a, &b);
                    boxes.remove(j);
                    changed = true;
                    break 'o;
                }
            }
        }
    }
    if !ghost.is_empty() {
        let mut gr: HashMap<i64, BTreeSet<i64>> = HashMap::new();
        for &(r, c) in &ghost {
            gr.entry(r).or_default().insert(c);
        }
        let textrows: HashSet<i64> = cells.keys().map(|k| k.0).collect();
        let mut order: Vec<usize> = (0..boxes.len()).collect();
        order.sort_by_key(|&i| boxes[i]);
        for bi in order {
            let bc: BTreeSet<i64> = (boxes[bi][1]..=boxes[bi][3]).filter(|&c| (boxes[bi][0]..=boxes[bi][2]).any(|r| occupied.contains_key(&(r, c)))).collect();
            let mut r = boxes[bi][2] + 1;
            let r_end = boxes[bi][2] + 31;
            while let Some(gs) = gr.get(&r) {
                if textrows.contains(&r) || r >= r_end {
                    break;
                }
                let inter: Vec<i64> = gs.intersection(&bc).copied().collect();
                if (inter.len() as f64) < (2.0f64).max(0.6 * bc.len() as f64) {
                    break;
                }
                for c in inter {
                    occupied.insert((r, c), (Rc::from(""), b'g'));
                }
                boxes[bi][2] = r;
                r += 1;
            }
        }
    }
    if !grid && 1 < boxes.len() && boxes.len() <= 400 && fl.sheetbox && !cx.bordered.is_empty() && gap_rows.is_empty() && !from_xls {
        boxes = merge_bordered(boxes, cx.bordered, 200000);
    }
    if !grid && 1 < boxes.len() && boxes.len() <= 400 && fl.sheetsparse {
        merge_sparse_columns(&mut boxes, &occupied, false, rb.as_ref());
    }
    if !grid && 1 < boxes.len() && boxes.len() <= 400 && from_xls && fl.sheetside {
        merge_side_by_side(&mut boxes, &occupied);
    }
    if !grid && 1 < boxes.len() && boxes.len() <= 400 && from_xls && fl.xlsrowspan {
        merge_rowspan_side(&mut boxes, &occupied, &merges)?;
    }
    if !grid && 1 < boxes.len() && boxes.len() <= 400 && fl.sheetairy {
        merge_airy_rows(&mut boxes, &occupied, false, rb.as_ref());
    }
    if !grid && 1 < boxes.len() && boxes.len() <= 400 && fl.sheetstack {
        merge_stacked(&mut boxes, &occupied, &cells, 1, 0.75, 2);
    }
    if grid && !boxes.is_empty() {
        boxes = vec![[boxes.iter().map(|b| b[0]).min().unwrap(), boxes.iter().map(|b| b[1]).min().unwrap(), boxes.iter().map(|b| b[2]).max().unwrap(), boxes.iter().map(|b| b[3]).max().unwrap()]];
    }
    let mut out: Vec<V> = Vec::new();
    let vis: Cells = cells.iter().filter(|(k, _)| !hidden_rows.contains(&k.0) && !hidden_cols.contains(&k.1)).map(|(k, v)| (*k, v.clone())).collect();
    let occ_vis: Cells = occupied.iter().filter(|(k, _)| !hidden_rows.contains(&k.0) && !hidden_cols.contains(&k.1)).map(|(k, v)| (*k, v.clone())).collect();
    let (cells, occupied) = (vis, occ_vis);
    boxes.sort();
    let bold_of = |p: &Pos| bold.get(p).map_or(false, |b| b.b);
    for bx in &boxes {
        let (mut r0, c0, r1, c1) = (bx[0], bx[1], bx[2], bx[3]);
        let unit_row = |r: i64| -> Option<String> {
            if !fl.sheetunit || nf(&cells, r, c0, c1) != 2 {
                return None;
            }
            let v: Vec<String> = (c0..=c1).filter(|&c| cells.contains_key(&(r, c))).map(|c| strip(&cells[&(r, c)].0).to_string()).collect();
            let (a, b) = (&v[0], &v[1]);
            if rx26().is_match(b) && !rx26().is_match(a) {
                Some(format!("{} {}", a, b))
            } else {
                None
            }
        };
        let lead = |r0: i64| -> bool {
            if !fl.sheettitle {
                return nf(&cells, r0 + 1, c0, c1) >= 2;
            }
            let mut k = 0;
            let lim = if from_xls && fl.xlstitlerun { 7 } else { 4 };
            for r in r0 + 1..=r1 {
                let n = nf(&cells, r, c0, c1);
                if n >= 2 {
                    return true;
                }
                if n == 1 {
                    k += 1;
                    if k >= lim {
                        return false;
                    }
                }
            }
            false
        };
        while !grid && r0 < r1 && (nf(&cells, r0, c0, c1) == 1 || unit_row(r0).is_some()) && lead(r0) {
            let c = (c0..=c1).find(|&c| cells.contains_key(&(r0, c))).unwrap();
            let ttxt: String = if nf(&cells, r0, c0, c1) == 1 { cells[&(r0, c)].0.to_string() } else { unit_row(r0).unwrap() };
            out.push(para(&ttxt, page, bold_of(&(r0, c)), vec![("sheet_title", V::Bool(true)), ("row0", V::Int(r0))]));
            r0 += 1;
        }
        let used_cols: Vec<i64> = (c0..=c1).filter(|&c| (r0..=r1).any(|r| occupied.contains_key(&(r, c)))).collect();
        let used_rows: Vec<i64> = (r0..=r1).filter(|&r| (grid && !hidden_rows.contains(&r)) || (c0..=c1).any(|c| occupied.contains_key(&(r, c)))).collect();
        if used_rows.is_empty() || used_cols.is_empty() {
            continue;
        }
        let mut used_rows = used_rows;
        let one = from_xls && !grid && fl.xlsonecell && used_rows.iter().all(|&r| nf(&cells, r, c0, c1) <= 1) && {
            let mut cs: BTreeSet<i64> = BTreeSet::new();
            for &r in &used_rows {
                for c in c0..=c1 {
                    if cells.contains_key(&(r, c)) {
                        cs.insert(c);
                    }
                }
            }
            cs.len() <= 1
        };
        if used_rows.len() >= 2 && used_cols.len() >= 2 && !one {
            let mut tail: Vec<V> = Vec::new();
            if !grid && fl.sheetnotes {
                let (ur, t) = note_tail(fl, &cells, &used_rows, &used_cols, page, from_xls, false)?;
                used_rows = ur;
                tail = t;
            }
            let mut segs = vec![Seg::T(used_rows.clone())];
            let mut w2 = false;
            if !grid && fl.sheetwide {
                w2 = fl.sheetwide2 && (!from_xls || fl.sheetwide2xls);
                segs = wide_split(&cells, &merges, &used_cols, &used_rows, w2, w2 && from_xls)?;
            }
            for sg in segs {
                match sg {
                    Seg::P(pos, text) => {
                        let mut ls: Vec<String> = if w2 { text.split('\n').map(|x| strip(x).to_string()).filter(|x| !x.is_empty()).collect() } else { vec![text.clone()] };
                        if ls.len() < 2 || ls.iter().filter(|x| rx22().is_match(x)).count() * 2 < ls.len() {
                            ls = vec![text.clone()];
                        } else if from_xls {
                            let mut jl: Vec<String> = Vec::new();
                            for x in ls {
                                if !jl.is_empty() && !rx22().is_match(&x) {
                                    let l = jl.last_mut().unwrap();
                                    l.push(' ');
                                    l.push_str(&x);
                                } else {
                                    jl.push(x);
                                }
                            }
                            ls = jl;
                        }
                        for l in ls {
                            out.push(para(&l, page, bold_of(&pos), vec![("row0", V::Int(pos.0)), ("sheet_wide", V::Bool(true))]));
                        }
                    }
                    Seg::T(sr) => {
                        let scols: Vec<i64> = used_cols.iter().copied().filter(|&c| sr.iter().any(|&r| occupied.contains_key(&(r, c)))).collect();
                        if sr.len() < 2 || scols.len() < 2 {
                            for &r in &sr {
                                for &c in &scols {
                                    if let Some(cv) = cells.get(&(r, c)) {
                                        out.push(para(&cv.0, page, bold_of(&(r, c)), vec![("row0", V::Int(r))]));
                                    }
                                }
                            }
                            continue;
                        }
                        let tb = table(&cells, &merges, &bold, &links, &sr, &scols, page);
                        tb.set("row0", V::Int(sr[0]));
                        out.push(tb);
                    }
                }
            }
            out.extend(tail);
        } else {
            for &r in &used_rows {
                for &c in &used_cols {
                    if let Some(cv) = cells.get(&(r, c)) {
                        out.push(para(&cv.0, page, bold_of(&(r, c)), vec![("row0", V::Int(r))]));
                    }
                }
            }
        }
    }
    if cx.sheethead && !grid && fl.sheethead {
        sheet_heads(fl, &mut out, &cells, &merges, &bold)?;
    }
    Ok(out)
}

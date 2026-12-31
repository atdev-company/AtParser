// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use crate::bail;
use super::join::{self, between, is_note, meta_rx, nchars, num_rx, period_rx, void_rx, Blk, Sh, MARK};
use super::layout::{BBox, BoldMap, Cell, Cells, Merge, PMap, PSet, Pos};
use crate::rxe::Rx;
use crate::util::*;
use crate::val::V;
use std::collections::{BTreeSet, HashMap, HashSet};
use std::rc::Rc;

pub const GAP: i64 = 2;
pub const MANY: usize = 4000;

macro_rules! re {
    ($f:ident, $p:expr, $fl:expr) => {
        fn $f() -> &'static Rx {
            static R: std::sync::OnceLock<Rx> = std::sync::OnceLock::new();
            R.get_or_init(|| Rx::new(&$p, $fl))
        }
    };
}
re!(dated_rx, format!(r"^(?:19|20)\d{{2}}(?:[-./]\d{{1,2}}){{0,2}}\.?{}$", MARK), 0);

fn is_digits(s: &str) -> R<bool> {
    isdigit(s)
}
fn tone(v: &Cell) -> R<u8> {
    let s = strip(&v.0);
    if s.is_empty() || void_rx().is_match(s) {
        return Ok(0);
    }
    if v.1 == b'e' {
        return Ok(b'v');
    }
    // (ascii only: is_digits refuses other digits, and must still be asked about those)
    if v.1 == b'n' && s.is_ascii() && !s.bytes().all(|c| c.is_ascii_digit()) {
        return Ok(b'v');
    }
    if v.1 == b'd' || dated_rx().is_match(s) && (v.1 != b'n' || is_digits(s)?) {
        return Ok(if v.1 == b'n' { b'y' } else { b'l' });
    }
    Ok(if v.1 == b'n' || num_rx().is_match(s) && !(v.1 == b's' && period_rx().is_match(s) && s.contains('/')) { b'v' } else { b'l' })
}

fn counted(s: &[&str]) -> R<bool> {
    if s.len() < 3 {
        return Ok(false);
    }
    let mut n: Vec<i64> = vec![];
    for x in s {
        if !(is_digits(x)? && nchars(x) < 4) {
            return Ok(false);
        }
    }
    for x in s {
        match x.parse::<i64>() {
            Ok(v) => n.push(v),
            Err(_) => bail!("sheet: int of a non-ascii digit"),
        }
    }
    if n[0] > 1 {
        return Ok(false);
    }
    Ok(n[1] == n[0] + 1 && n[2] == n[1] + 1 && n.windows(2).all(|w| w[1] == w[0] + 1 || w[1] == n[0] && w[0] >= n[2]))
}

type Row = Vec<(i64, u8)>;
fn tones(cells: &Cells, r: i64, cols: &[i64]) -> R<Row> {
    let mut t: Row = vec![];
    for &c in cols {
        t.push((c, tone(&cells[&(r, c)])?));
    }
    let n: Vec<usize> = (0..t.len()).filter(|&i| t[i].1 == b'v').collect();
    let s: Vec<&str> = n.iter().map(|&i| strip(&cells[&(r, t[i].0)].0)).collect();
    if counted(&s)? {
        for i in n {
            t[i].1 = b'l';
        }
    }
    Ok(t)
}
fn words_row(t: &Row) -> bool {
    !t.iter().any(|x| x.1 == b'v') && t.iter().filter(|x| x.1 != 0).count() as f64 > 0.8 * t.len() as f64
}

pub struct Shape {
    pub head: Vec<i64>,
    pub lines: Vec<i64>,
    pub recs: Vec<i64>,
    pub val: BTreeSet<i64>,
    pub named: BTreeSet<i64>,
    pub cols: BTreeSet<i64>,
    pub years: BTreeSet<i64>,
}

fn figures(tone: &HashMap<i64, Row>, recs: &[i64]) -> BTreeSet<i64> {
    let mut n: HashMap<i64, (usize, usize, usize, bool)> = HashMap::new();
    for r in recs {
        for &(c, k) in &tone[r] {
            let e = n.entry(c).or_insert((0, 0, 0, false));
            e.0 += 1;
            match k {
                b'l' => e.1 += 1,
                b'y' => e.2 += 1,
                b'v' => e.3 = true,
                _ => {}
            }
        }
    }
    n.into_iter().filter(|(_, e)| (e.1 + if e.3 { 0 } else { e.2 }) as f64 <= 0.1 * e.0 as f64).map(|x| x.0).collect()
}

impl Shape {
    pub fn new(sh: &Sh, all_rows: &[i64], filled: &dyn Fn(i64) -> Vec<i64>) -> R<Shape> {
        let mut rows = vec![];
        let mut tone_: HashMap<i64, Row> = HashMap::new();
        for &r in all_rows {
            let f = filled(r);
            if f.is_empty() {
                continue;
            }
            sh.spent(f.len() as u64 + 1)?;
            tone_.insert(r, tones(sh.cells, r, &f)?);
            rows.push(r);
        }
        let full: Vec<i64> = rows.iter().copied().filter(|r| tone_[r].len() >= 2).collect();
        let mut s = Shape { head: vec![], lines: vec![], recs: vec![], val: BTreeSet::new(), named: BTreeSet::new(), cols: BTreeSet::new(), years: BTreeSet::new() };
        for i in 0..6.min(full.len()) {
            if !words_row(&tone_[&full[i]]) {
                continue;
            }
            let mut j = i + 1;
            while j < full.len() && j - i < 4 && words_row(&tone_[&full[j]]) {
                j += 1;
            }
            let named: BTreeSet<i64> = full[i..j].iter().flat_map(|r| tone_[r].iter().map(|x| x.0)).collect();
            let val = figures(&tone_, &full[j..]);
            if val.len() >= 2 && val.intersection(&named).count() as f64 >= 0.8 * val.len() as f64 {
                s.head = full[i..j].to_vec();
                s.recs = full[j..].to_vec();
                s.val = val;
                s.named = named;
                break;
            }
        }
        if s.head.is_empty() {
            let k = full.iter().position(|r| !words_row(&tone_[r])).unwrap_or(full.len());
            s.recs = full[k..].to_vec();
            s.lines = rows.iter().copied().filter(|&r| s.recs.is_empty() || r < s.recs[0]).collect();
            s.val = figures(&tone_, &s.recs);
            s.named = full[..k].iter().flat_map(|r| tone_[r].iter().map(|x| x.0)).collect();
        }
        s.cols = s.recs.iter().flat_map(|r| tone_[r].iter().map(|x| x.0)).collect();
        let mut yr: HashMap<i64, bool> = s.cols.iter().map(|&c| (c, true)).collect();
        for r in &s.recs {
            for &(c, k) in &tone_[r] {
                if !(k == b'y' || k == 0) {
                    yr.insert(c, false);
                }
            }
        }
        s.years = s.cols.iter().copied().filter(|c| yr[c] && !s.val.contains(c)).collect();
        Ok(s)
    }
    fn headed(&self) -> bool {
        !self.head.is_empty()
    }
    fn headless(&self, val: &BTreeSet<i64>) -> bool {
        let v: BTreeSet<i64> = self.val.iter().copied().chain(self.years.intersection(val).copied()).collect();
        self.head.is_empty() && !self.recs.is_empty() && !self.val.is_empty() && v.len() >= 2 && self.lines.len() <= 3 && (self.val.intersection(&self.named).count() as f64) < 0.5 * self.val.len() as f64
    }
}

fn grid_shape(sh: &Sh, rows: &[i64], cols: &[i64]) -> R<Shape> {
    let f = |r: i64| -> Vec<i64> { cols.iter().copied().filter(|&c| sh.cells.get(&(r, c)).map_or(false, |v| !strip(&v.0).is_empty())).collect() };
    sh.spent((rows.len() * cols.len()) as u64)?;
    Shape::new(sh, rows, &f)
}

fn section(t: &str) -> bool {
    let t = strip(t);
    let n = nchars(t);
    between(t) || n > 0 && n <= 120 && !(is_note(t) || join::url_rx().is_search(t) || join::numbered_rx().is_match(t) || n >= 40 && join::sentence_end(t))
}
fn hull(bs: &[BBox]) -> BBox {
    join::hull(bs)
}

struct Sheet<'s, 'a> {
    sh: &'s Sh<'a>,
    boxes: Vec<BBox>,
    shapes: HashMap<BBox, Rc<Shape>>,
    wide: PMap<i64>,
}

impl<'s, 'a> Sheet<'s, 'a> {
    fn new(sh: &'s Sh<'a>, boxes: Vec<BBox>, merges: &[Merge]) -> Self {
        let mut boxes = boxes;
        boxes.sort();
        let mut wide: PMap<i64> = Default::default();
        for m in merges {
            if m.3 > m.1 {
                wide.insert((m.0, m.1), m.3);
            }
        }
        Sheet { sh, boxes, shapes: HashMap::new(), wide }
    }
    fn shape(&mut self, b: &BBox) -> R<Rc<Shape>> {
        if let Some(s) = self.shapes.get(b) {
            return Ok(s.clone());
        }
        let x = self.sh.at(*b, true);
        let s = Rc::new(Shape::new(self.sh, &x.rows, &|r| x.filled(r).to_vec())?);
        self.shapes.insert(*b, s.clone());
        Ok(s)
    }
    fn texts(&self, bs: &[BBox]) -> R<PMap<&'a str>> {
        let mut out: PMap<&'a str> = Default::default();
        let cells: &'a Cells = self.sh.cells;
        for b in bs {
            self.sh.spent(((b[2] - b[0] + 1) * (b[3] - b[1] + 1)).clamp(0, 1 << 40) as u64)?;
            for r in b[0]..=b[2] {
                for c in b[1]..=b[3] {
                    if let Some(v) = cells.get(&(r, c)) {
                        let t = strip(&v.0);
                        if !t.is_empty() {
                            out.insert((r, c), t);
                        }
                    }
                }
            }
        }
        Ok(out)
    }
    fn line(&self, bs: &[BBox]) -> R<Option<PMap<&'a str>>> {
        let h = hull(bs);
        if h[2] - h[0] > 3 {
            return Ok(None);
        }
        let t = self.texts(bs)?;
        let ok = (1..=3).contains(&t.len()) && t.keys().map(|p| p.0).collect::<HashSet<_>>().len() == t.len() && t.keys().map(|p| p.1).collect::<HashSet<_>>().len() == 1;
        Ok(if ok { Some(t) } else { None })
    }
    fn next_to(&self, row: i64, c0: i64, c1: i64, up: bool) -> R<Vec<BBox>> {
        let near = |b: &BBox| b[1] <= c1 && b[3] >= c0 || b[3] == b[1] && b[1] == c0 - 1 && b[2] - b[0] <= 3;
        let first = |r: i64| self.boxes.partition_point(|b| b[0] < r);
        let (pool, a): (&[BBox], Option<BBox>) = if up {
            let pool = &self.boxes[..first(row)];
            self.sh.spent(pool.len() as u64 / 4 + 1)?;
            let mut a: Option<BBox> = None;
            for b in pool {
                if row - 1 - GAP <= b[2] && b[2] < row && near(b) && a.map_or(true, |x| b[2] > x[2]) {
                    a = Some(*b);
                }
            }
            (pool, a)
        } else {
            let lo = first(row + 1);
            let pool = &self.boxes[lo..];
            let hi = first(row + GAP + 2).max(lo);
            (pool, self.boxes[lo..hi].iter().find(|b| near(b)).copied())
        };
        let Some(a) = a else { return Ok(vec![]) };
        let mut got = vec![a];
        let (mut lo, mut hi) = (a[0], a[2]);
        while got.len() <= 60 {
            let end = pool.partition_point(|b| b[0] < hi + 1);
            self.sh.spent(end as u64 / 4 + 1)?;
            let more: Vec<BBox> = pool[..end].iter().copied().filter(|b| b[2] >= lo && (!up || b[2] < row) && !got.contains(b) && near(b)).collect();
            if more.is_empty() {
                return Ok(got);
            }
            got.extend(more);
            lo = got.iter().map(|b| b[0]).min().unwrap();
            hi = got.iter().map(|b| b[2]).max().unwrap();
        }
        Ok(vec![])
    }
    fn heading(&self, bs: &[BBox], s: &Shape) -> R<bool> {
        let h = hull(bs);
        if h[2] - h[0] > 7 {
            return Ok(false);
        }
        let t = self.texts(bs)?;
        let mut rows: std::collections::BTreeMap<i64, BTreeSet<i64>> = Default::default();
        for &(r, c) in t.keys() {
            rows.entry(r).or_default().insert(c);
        }
        let wide: Vec<i64> = rows.iter().filter(|x| x.1.len() >= 2).map(|x| *x.0).collect();
        if wide.is_empty() || wide.len() > 4 {
            return Ok(false);
        }
        for (r, cs) in &rows {
            let cs: Vec<i64> = cs.iter().copied().collect();
            if tones(self.sh.cells, *r, &cs)?.iter().any(|x| x.1 == b'v') {
                return Ok(false);
            }
        }
        if t.values().all(|x| meta_rx().is_match(x)) {
            return Ok(false);
        }
        let over: BTreeSet<i64> = rows.range(wide[0]..).flat_map(|x| x.1.iter().copied()).collect();
        let Some(&mv) = s.val.iter().next() else { bail!("sheet: header without figures") };
        let names: BTreeSet<i64> = s.cols.iter().copied().filter(|&c| c < mv).collect();
        let right = s.cols.iter().filter(|&&c| c >= mv).count();
        let same = s.cols.is_subset(&over) && over.iter().next() == s.cols.iter().next() && over.iter().next_back() == s.cols.iter().next_back();
        let ov = over.intersection(&s.val).count();
        let or = over.iter().filter(|&&c| c >= mv && s.cols.contains(&c)).count();
        Ok(ov as f64 >= (2.0f64).max(0.8 * s.val.len() as f64)
            && or as f64 >= 0.75 * right as f64
            && (over.intersection(&s.cols).count() as f64 >= 0.6 * over.len() as f64 || same)
            && wide.iter().filter(|r| rows[r].intersection(&names).next().is_some() && rows[r].intersection(&s.val).count() as f64 >= 0.6 * s.val.len() as f64).count() <= 1)
    }
    fn groups(&self, bs: &[BBox], s: &Shape) -> R<bool> {
        let t = self.texts(bs)?;
        if t.keys().map(|p| p.0).collect::<HashSet<_>>().len() != 1 {
            return Ok(false);
        }
        let mut keys: Vec<Pos> = t.keys().copied().collect();
        keys.sort();
        for p in keys {
            let Some(&w) = self.wide.get(&p) else { return Ok(false) };
            let Some(&mx) = s.val.iter().next_back() else { bail!("sheet: no figures") };
            if !(s.val.contains(&p.1) && w <= mx) {
                return Ok(false);
            }
            let k = tone(&self.sh.cells[&p])?;
            if !(k == b'l' || k == b'y') {
                return Ok(false);
            }
        }
        Ok(true)
    }
    fn under_header(&mut self) -> R<()> {
        let empty = BTreeSet::new();
        for b in self.boxes.clone() {
            self.sh.spent(self.boxes.len() as u64 / 8 + 1)?;
            if !self.boxes.contains(&b) || !self.shape(&b)?.headless(&empty) {
                continue;
            }
            let s = self.shape(&b)?;
            let (mut row, mut part, mut lines) = (b[0], vec![b], 0usize);
            while lines <= 3 {
                let bs = self.next_to(row, b[1], b[3], true)?;
                let t = if bs.is_empty() { None } else { self.line(&bs)? };
                if let Some(t) = &t {
                    if part.len() == 1 + lines && !self.groups(&bs, &s)? && t.values().all(|x| section(x)) {
                        row = hull(&bs)[0];
                        part.extend(bs);
                        lines += 1;
                        continue;
                    }
                }
                if !bs.is_empty() && self.heading(&bs, &s)? {
                    part.extend(bs);
                    loop {
                        let up = self.next_to(hull(&part)[0], b[1], b[3], true)?;
                        if up.is_empty() || !self.groups(&up, &s)? {
                            break;
                        }
                        part.extend(up);
                    }
                    self.put(part)?;
                }
                break;
            }
        }
        Ok(())
    }
    fn put(&mut self, mut part: Vec<BBox>) -> R<Option<BBox>> {
        let mut bi = 0;
        for i in 1..part.len() {
            if part[i][2] > part[bi][2] {
                bi = i;
            }
        }
        let b = part[bi];
        let x = self.sh.at(b, true);
        let rows: Vec<i64> = x.rows.iter().copied().filter(|&r| !x.filled(r).is_empty()).collect();
        let mut k = rows.len();
        while k > 1 && x.filled(rows[k - 1]).len() == 1 && {
            let t = x.text(self.sh, rows[k - 1])[0];
            is_note(t) || nchars(t) >= 40
        } {
            k -= 1;
        }
        let used: BTreeSet<i64> = rows[..k].iter().flat_map(|&r| x.filled(r).iter().copied()).collect();
        let mut cut: Vec<BBox> = vec![];
        if k < rows.len() && !used.is_empty() {
            let (mn, mx) = (*used.iter().next().unwrap(), *used.iter().next_back().unwrap());
            if mx < b[3] || mn > b[1] {
                cut = vec![[rows[k], b[1], b[2], b[3]]];
                part.remove(bi);
                part.push([b[0], mn, rows[k - 1], mx]);
            }
        }
        let h = hull(&part);
        self.sh.spent((self.boxes.len() * (part.len() + 1)) as u64 / 8 + 1)?;
        let mut rest: Vec<BBox> = self.boxes.iter().copied().filter(|y| !part.contains(y) && *y != b).collect();
        if rest.iter().chain(cut.iter()).any(|y| y[0] <= h[2] && y[2] >= h[0] && y[1] <= h[3] && y[3] >= h[1]) {
            return Ok(None);
        }
        rest.push(h);
        rest.extend(cut);
        rest.sort();
        self.boxes = rest;
        Ok(Some(h))
    }
    fn carries_on(&mut self, b: &BBox, val: &BTreeSet<i64>, cols: &BTreeSet<i64>) -> R<bool> {
        let s = self.shape(b)?;
        if !s.headless(val) {
            return Ok(false);
        }
        let x = self.sh.at(*b, true);
        let same: BTreeSet<i64> = s.cols.intersection(val).copied().collect();
        for &r in &s.lines {
            if !x.text(self.sh, r).iter().all(|t| section(t)) {
                return Ok(false);
            }
        }
        let extra: Vec<i64> = s.cols.difference(cols).copied().collect();
        if !(same.len() as f64 >= (2.0f64).max(0.6 * val.len() as f64) && extra.len() as f64 <= 0.34 * s.cols.len() as f64) {
            return Ok(false);
        }
        if !extra.is_empty() {
            let (Some(&mn), Some(&mx)) = (cols.iter().next(), cols.iter().next_back()) else { bail!("sheet: no columns") };
            if !extra.iter().all(|&c| mn <= c && c <= mx) {
                return Ok(false);
            }
        }
        if !(s.val.difference(val).count() as f64 <= 0.2 * s.val.len() as f64 && same.iter().filter(|c| !s.val.contains(c) && !s.years.contains(c)).count() as f64 <= 0.1 * same.len() as f64) {
            return Ok(false);
        }
        let (Some(&a), Some(&v)) = (s.cols.iter().next(), val.iter().next()) else { bail!("sheet: no columns") };
        Ok(a <= v)
    }
    fn sections(&mut self) -> R<()> {
        for a0 in self.boxes.clone() {
            let mut a = a0;
            self.sh.spent(self.boxes.len() as u64 / 8 + 1)?;
            if !self.boxes.contains(&a) || !self.shape(&a)?.headed() {
                continue;
            }
            let top = self.shape(&a)?;
            let val = top.val.clone();
            let cols: BTreeSet<i64> = top.cols.union(&top.named).copied().collect();
            let mut last = a;
            let mut more = true;
            while more {
                more = false;
                let (mut row, mut part) = (a[2], vec![a]);
                let x = self.sh.at(last, true);
                if let Some(&e) = x.rows.iter().rev().find(|&&r| !x.filled(r).is_empty()) {
                    if x.filled(e).len() == 1 && is_note(x.text(self.sh, e)[0]) {
                        break;
                    }
                }
                for _ in 0..4 {
                    let bs = self.next_to(row, a[1], a[3], false)?;
                    let t = if bs.is_empty() { None } else { self.line(&bs)? };
                    if let Some(t) = &t {
                        if t.values().all(|x| section(x)) {
                            row = hull(&bs)[2];
                            part.extend(bs);
                            continue;
                        }
                    }
                    if bs.len() == 1 && t.is_none() && self.carries_on(&bs[0], &val, &cols)? {
                        let mut p = part.clone();
                        p.push(bs[0]);
                        if let Some(h) = self.put(p)? {
                            a = h;
                            last = bs[0];
                            more = true;
                        }
                    }
                    break;
                }
            }
        }
        Ok(())
    }
}

pub fn join_headers(sh: &Sh, boxes: Vec<BBox>, merges: &[Merge]) -> R<Vec<BBox>> {
    let mut s = Sheet::new(sh, boxes, merges);
    s.under_header()?;
    Ok(s.boxes)
}
pub fn join_sections(sh: &Sh, boxes: Vec<BBox>, merges: &[Merge]) -> R<Vec<BBox>> {
    let mut s = Sheet::new(sh, boxes, merges);
    s.under_header()?;
    s.sections()?;
    Ok(s.boxes)
}

pub fn ends(sh: &Sh, r: i64, last: i64, cols: &[i64], merges: &PMap<(i64, i64)>) -> R<Option<String>> {
    let f: Vec<i64> = cols.iter().copied().filter(|&c| sh.cells.contains_key(&(r, c))).collect();
    if f.len() != 2 || cols.len() < 4 || f[0] != cols[0] || merges.get(&(r, f[1])).map_or(f[1], |m| m.1) < cols[cols.len() - 1] {
        return Ok(None);
    }
    for &c in &f {
        if tone(&sh.cells[&(r, c)])? != b'l' || dated_rx().is_match(strip(&sh.cells[&(r, c)].0)) {
            return Ok(None);
        }
    }
    if cols.iter().filter(|&&c| sh.bordered.contains(&(r, c))).count() as f64 >= 0.8 * cols.len() as f64 {
        return Ok(None);
    }
    let rows: Vec<i64> = (r + 1..=last.min(r + 60)).collect();
    let s = grid_shape(sh, &rows, cols)?;
    if s.head.is_empty() || s.head[0] > r + 2 {
        return Ok(None);
    }
    let named: HashSet<i64> = s.head.iter().flat_map(|&q| cols.iter().copied().filter(move |&c| sh.cells.contains_key(&(q, c)))).collect();
    if !(named.contains(&f[0]) && named.contains(&cols[cols.len() - 1])) || nchars(&sh.cells[&(r, f[0])].0) + nchars(&sh.cells[&(r, f[1])].0) > 240 {
        return Ok(None);
    }
    Ok(Some(f.iter().map(|&c| sh.s(r, c)).collect::<Vec<_>>().join(" ")))
}

fn group(v: &Cell) -> R<bool> {
    let t = strip(&v.0);
    Ok(tone(v)? == b'l' && v.1 != b'd' && nchars(t) <= 80 && !t.ends_with(['.', '!', '?', '。']) && !t.contains('\n') && section(t) && !dated_rx().is_match(t) && !join::numbered_rx().is_match(&format!("{} x", t)))
}

pub fn opens_groups(sh: &Sh, r: i64, last: i64, cols: &[i64], merges: &PMap<(i64, i64)>) -> R<bool> {
    let cells = sh.cells;
    let f: Vec<i64> = cols.iter().copied().filter(|&c| cells.contains_key(&(r, c))).collect();
    if f.len() != 1 || !group(&cells[&(r, f[0])])? {
        return Ok(false);
    }
    let c0 = f[0];
    let look = |q: i64| (sh.is_bold(q, c0), merges.get(&(q, c0)).map_or(c0, |m| m.1));
    let (mut recs, mut more) = (0usize, false);
    for q in r + 1..=last {
        sh.spent(cols.len() as u64)?;
        let x: Vec<i64> = cols.iter().copied().filter(|&c| cells.contains_key(&(q, c))).collect();
        if x.len() >= 2 {
            if more {
                return Ok(true);
            }
            if recs == 0 && x.len() > 2 && words_row(&tones(cells, q, &x)?) {
                return Ok(false);
            }
            recs += 1;
        } else if !x.is_empty() {
            if recs == 0 || x == f && is_note(&cells[&(q, x[0])].0) {
                return Ok(false);
            }
            more = x == f && look(q) == look(r) && group(&cells[&(q, x[0])])?;
        }
    }
    Ok(false)
}

pub fn join_sparse(sh: &Sh, boxes: Vec<BBox>) -> R<Vec<BBox>> {
    let mut boxes = boxes;
    let mut top: HashMap<i64, Vec<BBox>> = HashMap::new();
    for b in &boxes {
        top.entry(b[0]).or_default().push(*b);
    }
    let mut order = boxes.clone();
    order.sort();
    for a in order {
        if a[3] - a[1] < 4 || a[2] - a[0] > 3 {
            continue;
        }
        let Some(b) = top.get(&(a[2] + 1)).and_then(|v| v.iter().find(|b| b[1] == a[1] && b[3] <= a[3] && b[2] - b[0] >= 4)).copied() else { continue };
        sh.spent(boxes.len() as u64)?;
        if !boxes.contains(&b) || !boxes.contains(&a) {
            continue;
        }
        sh.spent(((a[2] - a[0] + 1) * (a[3] - a[1] + 1)).max(0) as u64)?;
        let mut figure = false;
        let mut oc: HashSet<i64> = HashSet::new();
        for r in a[0]..=a[2] {
            for c in a[1]..=a[3] {
                if let Some(v) = sh.cells.get(&(r, c)) {
                    if tone(v)? == b'v' {
                        figure = true;
                    }
                }
                if sh.occupied.contains_key(&(r, c)) {
                    oc.insert(c);
                }
            }
        }
        if figure || oc.len() as i64 <= a[3] - a[1] {
            continue;
        }
        let part: Vec<BBox> = boxes.iter().copied().filter(|x| x[0] <= b[2] && x[2] >= a[0] && x[1] <= a[3] && x[3] >= a[1]).collect();
        let h = hull(&part);
        if h[1] == a[1] && h[3] == a[3] {
            boxes.retain(|x| !part.contains(x));
            boxes.push(h);
        }
    }
    Ok(boxes)
}

pub fn records_from(filled: &[usize]) -> bool {
    let n: Vec<usize> = filled.iter().copied().filter(|&x| x > 0).collect();
    n.len() >= 2 && n.iter().filter(|&&x| x > 1).count() as f64 >= 0.6 * n.len() as f64
}

pub fn header_rows(sh: &Sh, rows: &[i64], cols: &[i64], wide: &PSet) -> R<usize> {
    let s = grid_shape(sh, &rows[..rows.len().min(200)], cols)?;
    if s.head.is_empty() {
        return Ok(0);
    }
    let Some(k) = rows.iter().position(|&r| r == s.head[0]) else { bail!("sheet: header row") };
    let Some(n) = rows.iter().position(|&r| r == *s.head.last().unwrap()) else { bail!("sheet: header row") };
    let n = n + 1;
    let filled = |r: i64| -> Vec<i64> { cols.iter().copied().filter(|&c| sh.cells.get(&(r, c)).map_or(false, |v| !strip(&v.0).is_empty())).collect() };
    for i in 0..n.saturating_sub(1) {
        let (r, q) = (rows[i], rows[i + 1]);
        let (f, below) = (filled(r), filled(q));
        if i < k && (!f.iter().any(|&c| wide.contains(&(r, c))) || tones(sh.cells, r, &f)?.iter().any(|x| x.1 == b'v')) || below.contains(&cols[0]) && f.iter().any(|&c| !wide.contains(&(r, c)) && below.contains(&c)) {
            return Ok(0);
        }
    }
    Ok(n)
}

re!(blanks_rx, r"\A(?:[ \t\u3000]*\n)+|(?:\n[ \t\u3000]*)+\Z".to_string(), 0);

pub fn tidy(cells: &Cells) -> Option<Cells> {
    let edge = |c: Option<char>| c.map_or(false, |c| "\n \t\u{3000}".contains(c));
    let new: Vec<(Pos, Cell)> = cells
        .iter()
        .filter(|(_, v)| v.0.contains('\n') && (edge(v.0.chars().next()) || edge(v.0.chars().next_back())))
        .map(|(k, v)| {
            let s: String = blanks_rx().sub("", &v.0);
            (*k, (Rc::from(s), v.1))
        })
        .collect();
    if new.is_empty() {
        return None;
    }
    let mut out = cells.clone();
    out.extend(new);
    Some(out)
}

re!(item_rx, r"\(?(?:\d{1,2}|[a-z]|[ivx]{1,5})[.)]\Z".to_string(), 2);
re!(letters_rx, r"[^\W\d_]{3}".to_string(), 0);

fn text_of(b: &V) -> Rc<str> {
    match b.get("text") {
        Some(V::Str(s)) => s,
        _ => Rc::from(""),
    }
}

pub fn numbered_lines(out: &mut Vec<V>) -> R<()> {
    let mut row: Vec<(i64, Vec<usize>)> = vec![];
    let mut at: HashMap<i64, usize> = HashMap::new();
    for (i, b) in out.iter().enumerate() {
        if matches!(b.get("t"), Some(V::Str(ref s)) if &**s == "p") && !b.get("sheet_card").map_or(false, |x| x.truthy()) {
            if let Some(V::Int(r)) = b.get("row0") {
                let k = *at.entry(r).or_insert_with(|| {
                    row.push((r, vec![]));
                    row.len() - 1
                });
                row[k].1.push(i);
            }
        }
    }
    let mut pairs: Vec<(usize, usize, String)> = vec![];
    for (_, v) in &row {
        if v.len() == 2 && v[1] == v[0] + 1 && letters_rx().is_search(&text_of(&out[v[1]])) {
            pairs.push((v[0], v[1], strip(&text_of(&out[v[0]])).to_string()));
        }
    }
    let mut bare: Vec<u32> = vec![];
    for (_, _, t) in &pairs {
        if isdigit(t)? && nchars(t) < 3 {
            match t.parse() {
                Ok(v) => bare.push(v),
                Err(_) => bail!("sheet: int of a non-ascii digit"),
            }
        }
    }
    let counts = bare.len() > 1 && bare[0] < 2 && bare.windows(2).all(|w| w[1] == w[0] + 1);
    let mut gone: HashSet<usize> = HashSet::new();
    for (i, j, t) in pairs {
        if item_rx().is_match(&t) || counts && isdigit(&t)? && nchars(&t) < 3 {
            let new = format!("{} {}", t, strip(&text_of(&out[j])));
            out[j].set("text", V::Str(new.into()));
            gone.insert(i);
        }
    }
    if !gone.is_empty() {
        let mut k = 0;
        out.retain(|_| {
            k += 1;
            !gone.contains(&(k - 1))
        });
    }
    Ok(())
}

pub fn figures_stay(out: &[V]) {
    for b in out {
        if matches!(b.get("t"), Some(V::Str(ref s)) if &**s == "p") {
            let t = text_of(b);
            if num_rx().is_match(&t) && strip(&t).chars().next().map_or(false, |c| "-+–—−".contains(c)) {
                b.set("plain_line", V::Bool(true));
            }
        }
    }
}

// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use crate::bail;
use super::join::{self, Sh};
use super::layout::*;
use super::layout::{cols_of, inter_len, rows_of, ubox};
use super::rxs::{rx22, rx26, rx29};
use super::sect;
use crate::util::*;
use crate::val::*;
use std::collections::{BTreeSet, HashMap, HashSet};
use std::rc::Rc;

pub const DEFAULTS: [(&str, bool); 46] = [
    ("spacerow", true), ("sheetghost", true), ("xlsxrulebox", false), ("sheetbox", true), ("sheetsparse", true), ("sheetside", true), ("xlsrowspan", true),
    ("sheetairy", true), ("sheetstack", false), ("sheettitle", true), ("xlstitlerun", false), ("sheetunit", true), ("sheetnotes", true), ("sheetnote2", true),
    ("notelabel", true), ("sheetwide", true), ("sheetwide2", true), ("sheetwide2xls", true), ("xlsonecell", true), ("sheethead", false), ("sheetgeneric", false),
    ("sheetline", true), ("sheetonecell", true), ("sheetrowspan", true), ("sheetnoterow", true), ("sheettitlerow", true), ("sheetorder", true), ("sheetspacer", true),
    ("sheetsplit", true), ("sheetblock", true), ("sheetcont", true), ("sheetsection", true), ("sheetth", true), ("sheetraise", true), ("sheetintro", true),
    ("sheetgroups", true), ("sheetshow", true), ("sheettidy", true), ("sheetfmt2", true), ("sheetstrip", false), ("sheetthrows", false), ("odsrulebox", false),
    ("odssparsepair", false), ("odsairy2", false), ("odstitlerow", true), ("sheetcalc", true),
];

pub struct Ctx<'a> {
    pub from_xls: bool,
    pub grid: bool,
    pub bordered: &'a PSet,
    pub csv: bool,
}

fn nf(cells: &Cells, r: i64, c0: i64, c1: i64) -> usize {
    (c0..=c1).filter(|&c| cells.contains_key(&(r, c))).count()
}
fn first_col(cells: &Cells, r: i64, c0: i64, c1: i64) -> R<i64> {
    match (c0..=c1).find(|&c| cells.contains_key(&(r, c))) {
        Some(c) => Ok(c),
        None => Err(Bail("sheet: empty row".into())),
    }
}

struct Gaps(Vec<i64>);
impl Gaps {
    fn has(&self, r: i64) -> bool {
        self.0.binary_search(&r).is_ok()
    }
    fn sh(&self, r: i64) -> i64 {
        r - self.0.partition_point(|&g| g < r) as i64
    }
}

struct Shown {
    cells: Cells,
    merges: Vec<Merge>,
    bold: BoldMap,
    links: Links,
    ghost: PSet,
    bordered: PSet,
}

fn shown_cols(hidden: &HashSet<i64>, cells: &Cells, merges: &[Merge], bold: &BoldMap, links: &Links, ghost: &PSet, bordered: &PSet) -> R<Shown> {
    let mut hs: Vec<i64> = hidden.iter().copied().collect();
    hs.sort_unstable();
    let new = |c: i64| c - hs.partition_point(|&h| h < c) as i64;
    let mut mg: Vec<Merge> = vec![];
    let mut moved: PMap<Pos> = pmap();
    let mut work = 0i64;
    for &(r0, c0, r1, c1) in merges {
        work += (c1 - c0 + 1).max(0);
        if work > 2_000_000 {
            bail!("sheet: merge columns");
        }
        let vis: Vec<i64> = (c0..=c1).filter(|c| !hidden.contains(c)).collect();
        if let (Some(&a), Some(&z)) = (vis.first(), vis.last()) {
            if a != c0 {
                moved.insert((r0, c0), (r0, a));
            }
            if r1 > r0 || vis.len() > 1 {
                mg.push((r0, new(a), r1, new(z)));
            }
        }
    }
    let shift = |k: &Pos| -> Option<Pos> {
        let (r, c) = moved.get(k).copied().unwrap_or(*k);
        if hidden.contains(&c) {
            None
        } else {
            Some((r, new(c)))
        }
    };
    fn shift_map<T: Clone>(d: &PMap<T>, shift: &dyn Fn(&Pos) -> Option<Pos>) -> R<PMap<T>> {
        let mut out: PMap<T> = pmap();
        for (k, v) in d {
            if let Some(n) = shift(k) {
                if out.insert(n, v.clone()).is_some() {
                    bail!("sheet: two texts moved to one cell");
                }
            }
        }
        Ok(out)
    }
    let mut nl: Links = vec![];
    let mut at: PMap<usize> = pmap();
    for (k, v) in links {
        if let Some(n) = shift(k) {
            match at.get(&n) {
                Some(&i) => nl[i].1 = v.clone(),
                None => {
                    at.insert(n, nl.len());
                    nl.push((n, v.clone()));
                }
            }
        }
    }
    let plain = |s: &PSet| -> PSet { s.iter().filter(|p| !hidden.contains(&p.1)).map(|&(r, c)| (r, new(c))).collect() };
    Ok(Shown { cells: shift_map(cells, &shift)?, merges: mg, bold: shift_map(bold, &shift)?, links: nl, ghost: plain(ghost), bordered: plain(bordered) })
}

fn merge_sparse_columns(sh: &Sh, boxes: &mut Vec<BBox>) -> R<()> {
    let occupied = sh.occupied;
    type Info = Option<Rc<(BTreeSet<i64>, BTreeSet<i64>)>>;
    let mut seen: HashMap<BBox, Info> = HashMap::new();
    let mut info = |b: &BBox| -> R<Info> {
        if let Some(x) = seen.get(b) {
            return Ok(x.clone());
        }
        let area = (b[2] - b[0] + 1).saturating_mul(b[3] - b[1] + 1);
        let x = if area > 200000 {
            None
        } else {
            sh.spent(area.max(0) as u64 / 4)?;
            Some(Rc::new((rows_of(b, occupied), cols_of(b, occupied))))
        };
        seen.insert(*b, x.clone());
        Ok(x)
    };
    let mut changed = true;
    while changed {
        changed = false;
        boxes.sort_by_key(|b| (b[1], b[0]));
        'o: for i in 0..boxes.len() {
            sh.spent(boxes.len() as u64 / 4 + 1)?;
            for j in 0..boxes.len() {
                if i == j {
                    continue;
                }
                let (a, b) = (boxes[i], boxes[j]);
                let gap = b[1] - a[3] - 1;
                if !(1..=4).contains(&gap) {
                    continue;
                }
                let (Some(ia), Some(ib)) = (info(&a)?, info(&b)?) else { continue };
                if ia.1.len() > 1 && ib.1.len() > 1 {
                    continue;
                }
                sh.spent((ia.0.len() + ib.0.len()) as u64 / 8)?;
                let small = ia.0.len().min(ib.0.len());
                if small < 3 {
                    let (sm, bg) = if ia.0.len() <= ib.0.len() { (&ia, &ib) } else { (&ib, &ia) };
                    if !(sm.1.len() <= 1 && sm.0.is_subset(&bg.0) && (bg.0.len() >= 3 || bg.1.len() >= 5)) {
                        continue;
                    }
                } else if (inter_len(&ia.0, &ib.0) as f64) < 0.5 * small as f64 {
                    continue;
                }
                if ib.1.len() == 1 && ia.1.len() > 1 && !join::column_of(sh, &b, &ib.0, &a, &ia.0, true) && join::note_strip(sh, &b) {
                    continue;
                }
                if ib.1.len() == 1 && 1 < ia.1.len() && !join::column_of(sh, &b, &ib.0, &a, &ia.0, false) && join::own_label(sh, &a, &b) {
                    continue;
                }
                if ia.1.len() == 1 && 1 < ib.1.len() && gap >= 2 && join::answered(sh, &a, &b, &ia.0) {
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

fn merge_airy_rows(sh: &Sh, boxes: &mut Vec<BBox>) -> R<()> {
    let occupied = sh.occupied;
    let mut memo: HashMap<BBox, Rc<BTreeSet<i64>>> = HashMap::new();
    let mut cols = |b: &BBox| -> Rc<BTreeSet<i64>> { memo.entry(*b).or_insert_with(|| Rc::new(cols_of(b, occupied))).clone() };
    let mut changed = true;
    while changed {
        changed = false;
        boxes.sort_by_key(|b| (b[0], b[1]));
        'o: for i in 0..boxes.len() {
            let a = boxes[i];
            let ca = cols(&a);
            if ca.len() < 2 {
                continue;
            }
            sh.spent(boxes.len() as u64 / 4 + 1)?;
            for j in 0..boxes.len() {
                let b = boxes[j];
                if i == j || b[2] - b[0] > 1 || b[0] != a[2] + 2 {
                    continue;
                }
                let cb = cols(&b);
                let ic = inter_len(&ca, &cb) as f64;
                if cb.len() < 2 || ic < 0.75 * cb.len() as f64 {
                    continue;
                }
                if join::shifted(&sh.at(a, false), &sh.at(b, false))? {
                    continue;
                }
                if b[2] > b[0] && join::header_like(sh, &sh.at(b, false), Some(&sh.at(a, false))) == Some(true) {
                    continue;
                }
                if a[2] - a[0] < 1 && ic < 0.5 * ca.len() as f64 {
                    continue;
                }
                if a[2] - a[0] >= 1 && ic < 0.5 * ca.len() as f64 && cb.len() < 3 {
                    continue;
                }
                boxes[i] = [a[0], a[1].min(b[1]), b[2], a[3].max(b[3])];
                boxes.remove(j);
                changed = true;
                break 'o;
            }
        }
    }
    Ok(())
}

fn merge_grouped_rows(sh: &Sh, boxes: &mut Vec<BBox>, merges: &[Merge]) -> R<()> {
    let occupied = sh.occupied;
    let mut changed = true;
    while changed {
        changed = false;
        boxes.sort_by_key(|b| (b[0], b[1]));
        'o: for i in 0..boxes.len() {
            sh.spent(boxes.len() as u64 / 4 + 1)?;
            for j in 0..boxes.len() {
                let (a, b) = (boxes[i], boxes[j]);
                if i == j || !(1..=2).contains(&(b[1] - a[3] - 1)) || a[0] != b[0] || a[2] != b[2] {
                    continue;
                }
                sh.spent(merges.len() as u64 / 4 + 1)?;
                if !merges.iter().any(|m| m.0 > a[0] && m.2 <= a[2] && m.2 > m.0 && m.1 == a[1] && m.3 <= a[3]) {
                    continue;
                }
                if rows_of(&a, occupied) != rows_of(&b, occupied) {
                    continue;
                }
                let ma: HashSet<(i64, i64)> = merges.iter().filter(|m| m.1 == a[1] && a[0] < m.0 && m.2 > m.0 && m.2 <= a[2]).map(|m| (m.0, m.2)).collect();
                if merges.iter().any(|m| m.1 == b[1] && ma.contains(&(m.0, m.2))) {
                    continue;
                }
                boxes[i] = [a[0], a[1], a[2], b[3]];
                boxes.remove(j);
                changed = true;
                break 'o;
            }
        }
    }
    Ok(())
}

fn edge_cols(sh: &Sh, cols: &[i64], rows: &[i64]) -> R<Vec<i64>> {
    sh.spent((cols.len() * rows.len()) as u64 / 2)?;
    let full: Vec<bool> = cols.iter().map(|&c| rows.iter().any(|&r| sh.occupied.contains_key(&(r, c)))).collect();
    let Some(a) = full.iter().position(|&f| f) else { return Ok(vec![]) };
    let b = full.iter().rposition(|&f| f).unwrap();
    Ok(cols
        .iter()
        .enumerate()
        .filter(|&(k, &c)| full[k] || a < k && k < b && !sh.bordered.is_empty() && 2 * rows.iter().filter(|&&r| sh.bordered.contains(&(r, c))).count() >= rows.len())
        .map(|x| *x.1)
        .collect())
}

fn edge_lines(sh: &Sh, used_rows: &[i64], used_cols: &[i64], bordered: &PSet, mg: &HashMap<Pos, Pos>) -> R<(Vec<i64>, Vec<i64>)> {
    if used_cols.len() < 2 || used_rows.len() < 3 {
        return Ok((vec![], vec![]));
    }
    let cells = sh.cells;
    let c0 = used_cols[0];
    sh.spent((used_cols.len() * used_rows.len()) as u64)?;
    let count: HashMap<i64, usize> = used_rows.iter().map(|&r| (r, used_cols.iter().filter(|&&c| cells.contains_key(&(r, c))).count())).collect();
    let multi = |r: i64| count[&r] >= 2;
    let one = |r: i64| -> Option<&str> {
        if count[&r] != 1 || !cells.contains_key(&(r, c0)) {
            return None;
        }
        let v = &cells[&(r, c0)];
        let t = strip(&v.0);
        if t.is_empty() || v.1 != b's' || !join::has_alpha(t) || rx29().is_match(t) {
            return None;
        }
        Some(t)
    };
    let (mut body_b, mut body_n) = (0usize, 0usize);
    if !bordered.is_empty() {
        for &r in used_rows {
            if multi(r) {
                for &c in used_cols {
                    if cells.contains_key(&(r, c)) {
                        body_n += 1;
                        if bordered.contains(&(r, c)) {
                            body_b += 1;
                        }
                    }
                }
            }
        }
    }
    let ruled = body_n >= 4 && body_b * 2 >= body_n;
    let mut wid: Vec<(usize, i64)> = used_rows.iter().filter(|&&r| multi(r) && cells.contains_key(&(r, c0))).map(|&r| (join::nchars(strip(&cells[&(r, c0)].0)), r)).collect();
    wid.sort_by(|a, b| b.cmp(a));
    let is_line = |r: i64| -> R<bool> {
        let Some(t) = one(r) else { return Ok(false) };
        if ruled {
            let end = mg.get(&(r, c0)).map_or(c0, |m| m.1);
            sh.spent((end - c0 + 1).max(0) as u64)?;
            return Ok(!(c0..=end).any(|c| bordered.contains(&(r, c))));
        }
        let other = wid.iter().find(|x| x.1 != r).map_or(0, |x| x.0);
        let n = join::nchars(t);
        Ok(n >= 8 && n > 2 * other)
    };
    let n = used_rows.len();
    let mut lead = 0usize;
    while n - lead > 2 && is_line(used_rows[lead])? && !multi(used_rows[lead]) {
        lead += 1;
    }
    let mut rest = &used_rows[lead..];
    if rest.is_empty() || !multi(rest[0]) {
        lead = 0;
        rest = used_rows;
    }
    let m = rest.len();
    let mut trail = 0usize;
    while m - trail > 2 && is_line(rest[m - 1 - trail])? {
        trail += 1;
    }
    if trail > 0 && !multi(rest[m - trail - 1]) {
        trail = 0;
    }
    Ok((used_rows[..lead].to_vec(), rest[m - trail..].to_vec()))
}

pub fn table(sh: &Sh, merges: &[Merge], links: &PMap<Rc<str>>, rows: &[i64], cols: &[i64], page: i64, grid_mode: bool) -> R<V> {
    let cells = sh.cells;
    sh.spent((rows.len() * cols.len()) as u64 + merges.len() as u64)?;
    let rix: HashMap<i64, usize> = rows.iter().enumerate().map(|(i, r)| (*r, i)).collect();
    let cix: HashMap<i64, usize> = cols.iter().enumerate().map(|(i, r)| (*r, i)).collect();
    let mut mstart: PMap<(usize, usize)> = pmap();
    let mut covered = pset();
    for &(r0, c0, r1, c1) in merges {
        if rix.contains_key(&r0) && cix.contains_key(&c0) {
            let rr: Vec<i64> = rows.iter().copied().filter(|&r| r0 <= r && r <= r1).collect();
            let cc: Vec<i64> = cols.iter().copied().filter(|&c| c0 <= c && c <= c1).collect();
            mstart.insert((r0, c0), (rr.len(), cc.len()));
            sh.spent((rr.len() * cc.len()) as u64)?;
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
    let h2 = cols.iter().filter(|c| cells.contains_key(&(rows[0], **c))).all(|c| sh.is_bold(rows[0], *c));
    let set_header = |row: &V| {
        if let V::List(g) = row {
            for cell in g.borrow().iter() {
                cell.set("header", V::Bool(true));
            }
        }
    };
    let filled = |x: &&Option<&Cell>| x.map_or(false, |x| !strip(&x.0).is_empty());
    if (h1 || h2)
        && (cols.len() < 2
            || first.iter().filter(filled).count() > 1
            || cols.iter().zip(&first).any(|(c, x)| filled(&x) && mstart.get(&(rows[0], *c)).map_or(1, |m| m.1) > 1)
            || grid_mode)
    {
        let got: Vec<&Cell> = first.iter().filter_map(|x| *x).collect();
        if grid_mode || !join::value_row(&got) {
            set_header(&grid[0]);
        }
    }
    if !grid_mode && rows.len() > 2 {
        let wide: PSet = mstart.iter().filter(|(_, m)| m.1 > 1).map(|(p, _)| *p).collect();
        let nh = sect::header_rows(sh, rows, cols, &wide)?;
        for row in grid.iter().take(nh.min(1)) {
            set_header(row);
        }
    }
    Ok(dict(vec![("t", s("table")), ("rows", list(grid)), ("ncols", V::Int(cols.len() as i64)), ("kind", s("sheet")), ("page", V::Int(page))]))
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

#[allow(clippy::too_many_arguments)]
pub fn regions(cx: &Ctx, cells0: &Cells, merges0: &[Merge], bold0: &BoldMap, links0: &Links, page: i64, hidden_rows0: &HashSet<i64>, hidden_cols0: &HashSet<i64>, gap_rows: &BTreeSet<i64>, ghost0: &PSet) -> R<Vec<V>> {
    let fl = LFlags::from_slice(&LFLAG_NAMES.map(|n| DEFAULTS.iter().find(|d| d.0 == n).map_or(true, |d| d.1)));
    let grid = cx.grid;
    let from_xls = cx.from_xls;
    let tidied = if !grid { sect::tidy(cells0) } else { None };
    let cells0: &Cells = tidied.as_ref().unwrap_or(cells0);
    let none_hidden: HashSet<i64> = HashSet::new();
    let shown = if !hidden_cols0.is_empty() && !cells0.is_empty() && !grid { Some(shown_cols(hidden_cols0, cells0, merges0, bold0, links0, ghost0, cx.bordered)?) } else { None };
    let (cells0, merges0, bold0, links0, ghost0, self_bordered, hidden_cols): (&Cells, &[Merge], &BoldMap, &Links, &PSet, &PSet, &HashSet<i64>) = match &shown {
        Some(s) => (&s.cells, &s.merges, &s.bold, &s.links, &s.ghost, &s.bordered, &none_hidden),
        None => (cells0, merges0, bold0, links0, ghost0, cx.bordered, hidden_cols0),
    };
    let mut ghost: PSet = if !ghost0.is_empty() && !cells0.is_empty() && !grid { ghost0.clone() } else { pset() };
    if !ghost.is_empty() {
        let mr = cells0.keys().map(|k| k.0).max().unwrap() + 30;
        let mc = cells0.keys().map(|k| k.1).max().unwrap() + 2;
        ghost = ghost.into_iter().filter(|g| g.0 <= mr && g.1 <= mc && !cells0.contains_key(g)).collect();
    }
    let gaps = Gaps(gap_rows.iter().copied().collect());
    let (cells, merges, bold, links_v, hidden_rows);
    if !gap_rows.is_empty() {
        let (a, b, c, d, e) = squeeze_rows(gap_rows, cells0, merges0, bold0, links0, hidden_rows0);
        cells = a;
        merges = b;
        bold = c;
        links_v = d;
        hidden_rows = e;
        if !ghost.is_empty() {
            ghost = ghost.into_iter().filter(|(r, _)| !gaps.has(*r)).map(|(r, c)| (gaps.sh(r), c)).collect();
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
    let mut occupied: Cells = cells.clone();
    let mut area = 0i64;
    for &(r0, c0, r1, c1) in &merges {
        if cells.contains_key(&(r0, c0)) {
            area += (r1 - r0 + 1).max(0).saturating_mul((c1 - c0 + 1).max(0));
            if area > 3_000_000 {
                bail!("sheet: merged area");
            }
            for r in r0..=r1 {
                for c in c0..=c1 {
                    if (r, c) != (r0, c0) {
                        occupied.entry((r, c)).or_insert_with(|| (Rc::from(""), b'm'));
                    }
                }
            }
        }
    }
    let mut boxes = cc_boxes(&occupied);
    {
        let empty = PSet::default();
        let sh = Sh::new(&occupied, &cells, &bold, &empty);
        boxes = join::absorb(&sh, boxes, None)?;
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
            if !gr.contains_key(&(boxes[bi][2] + 1)) {
                continue;
            }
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
    let squeezed: Option<PSet> = if !self_bordered.is_empty() && !gap_rows.is_empty() { Some(self_bordered.iter().filter(|p| !gaps.has(p.0)).map(|&(r, c)| (gaps.sh(r), c)).collect()) } else { None };
    let brd: &PSet = squeezed.as_ref().unwrap_or(self_bordered);
    let sh = Sh::new(&occupied, &cells, &bold, brd);
    if !grid && boxes.len() > 1 {
        boxes = sect::join_sparse(&sh, boxes)?;
    }
    if !grid && 1 < boxes.len() && boxes.len() <= 400 && !self_bordered.is_empty() && gap_rows.is_empty() && !from_xls {
        boxes = merge_bordered(boxes, self_bordered, 200000);
    }
    if !grid && 1 < boxes.len() && boxes.len() <= 400 {
        merge_sparse_columns(&sh, &mut boxes)?;
    }
    if !grid && 1 < boxes.len() && boxes.len() <= 400 && from_xls {
        merge_rowspan_side(&mut boxes, &occupied, &merges)?;
    }
    if !grid && 1 < boxes.len() && boxes.len() <= 400 {
        merge_grouped_rows(&sh, &mut boxes, &merges)?;
    }
    if !grid && 1 < boxes.len() && boxes.len() <= 400 {
        boxes = join::absorb(&sh, boxes, None)?;
        boxes = join::merge_across(&sh, boxes, &merges)?;
        boxes = join::merge_beside(&sh, boxes, &merges)?;
    }
    if !grid && 1 < boxes.len() && boxes.len() <= sect::MANY {
        boxes = join::absorb(&sh, boxes, None)?;
        boxes = sect::join_headers(&sh, boxes, &merges)?;
    }
    if !grid && 1 < boxes.len() && boxes.len() <= 400 {
        boxes = join::absorb(&sh, boxes, None)?;
        boxes = join::merge_continued(&sh, boxes)?;
    }
    if !grid && 1 < boxes.len() && boxes.len() <= 400 {
        boxes = join::merge_beside(&sh, boxes, &merges)?;
    }
    if !grid && 1 < boxes.len() && boxes.len() <= 400 {
        boxes = join::merge_continued(&sh, boxes)?;
    }
    if !grid && 1 < boxes.len() && boxes.len() <= 400 {
        merge_airy_rows(&sh, &mut boxes)?;
    }
    if !grid && 1 < boxes.len() && boxes.len() <= sect::MANY {
        boxes = join::absorb(&sh, boxes, None)?;
        boxes = sect::join_sections(&sh, boxes, &merges)?;
    }
    if !grid && boxes.len() <= 400 {
        boxes = join::absorb(&sh, boxes, None)?;
        boxes = join::split_stacked(&sh, &boxes)?;
    }
    if grid && !boxes.is_empty() {
        boxes = vec![join::hull(&boxes)];
    }
    drop(sh);
    let mut out: Vec<V> = Vec::new();
    let vis: Cells = cells.iter().filter(|(k, _)| !hidden_rows.contains(&k.0) && !hidden_cols.contains(&k.1)).map(|(k, v)| (*k, v.clone())).collect();
    let occ_vis: Cells = occupied.iter().filter(|(k, _)| !hidden_rows.contains(&k.0) && !hidden_cols.contains(&k.1)).map(|(k, v)| (*k, v.clone())).collect();
    let (cells, occupied) = (vis, occ_vis);
    let sh = Sh::new(&occupied, &cells, &bold, brd);
    boxes.sort();
    let order: Vec<(BBox, u8)> = if !grid && boxes.len() <= 400 { join::reading_order(&sh, &boxes, &cells)? } else { boxes.iter().map(|b| (*b, 0)).collect() };
    let mg: Option<HashMap<Pos, Pos>> = if !grid { Some(merges.iter().map(|m| ((m.0, m.1), (m.2, m.3))).collect()) } else { None };
    let mgm: PMap<(i64, i64)> = merges.iter().map(|m| ((m.0, m.1), (m.2, m.3))).collect();
    let mg_all: HashMap<Pos, Pos> = merges.iter().map(|m| ((m.0, m.1), (m.2, m.3))).collect();
    let bold_of = |p: &Pos| bold.get(p).map_or(false, |b| b.b);
    let text = |r: i64, c: i64| -> &str { &cells[&(r, c)].0 };
    let t2 = !grid;
    for (bx, role) in order {
        let n0 = out.len();
        let (mut r0, c0, r1, c1) = (bx[0], bx[1], bx[2], bx[3]);
        sh.spent(((r1 - r0 + 1).max(0).saturating_mul((c1 - c0 + 1).max(0))) as u64)?;
        let count = |r: i64| nf(&cells, r, c0, c1);
        let lead = |r0: i64| -> bool {
            let (mut k, lim) = (0, 9);
            let far = if !grid { 60 } else { 0 };
            for r in r0 + 1..=r1 {
                let n = count(r);
                if n >= 2 {
                    return k < lim || sect::records_from(&(r..(r + 12).min(r1 + 1)).map(&count).collect::<Vec<_>>());
                }
                if n == 1 {
                    k += 1;
                    if k >= lim.max(far) {
                        return false;
                    }
                }
            }
            false
        };
        let unit_row = |r: i64| -> R<Option<String>> {
            let n = count(r);
            if n != 2 {
                return Ok(if t2 && n > 2 { join::meta_row(&sh, r, c0..=c1, r + 1) } else { None });
            }
            let v: Vec<&str> = (c0..=c1).filter(|&c| cells.contains_key(&(r, c))).map(|c| strip(text(r, c))).collect();
            let (a, b) = (v[0], v[1]);
            if t2 {
                if let Some(m) = join::meta_row(&sh, r, c0..=c1, r + 1) {
                    return Ok(Some(m));
                }
            }
            if rx26().is_match(b) && !rx26().is_match(a) {
                return Ok(Some(format!("{} {}", a, b)));
            }
            if t2 {
                let last = (r + 60).min(r1);
                sh.spent(((c1 - c0 + 1) * (last - r + 1).max(0)).max(0) as u64)?;
                let cols: Vec<i64> = (c0..=c1).filter(|&c| (r..=last).any(|q| occupied.contains_key(&(q, c)))).collect();
                return sect::ends(&sh, r, r1, &cols, &mgm);
            }
            Ok(None)
        };
        let group_head = |r: i64| -> R<bool> {
            if !t2 || count(r) != 1 {
                return Ok(false);
            }
            let c = first_col(&cells, r, c0, c1)?;
            let Some(m) = mg.as_ref().and_then(|g| g.get(&(r, c))) else { return Ok(false) };
            sh.spent((m.1 - c).max(0) as u64)?;
            Ok(m.1 > c && c > c0 && r < r1 && (c..=m.1).filter(|&q| cells.contains_key(&(m.0 + 1, q))).count() >= 2 && (c0..c).any(|q| cells.contains_key(&(m.0 + 1, q))))
        };
        let series = |r: i64, last: i64, cc: &[i64]| -> R<bool> {
            sh.spent(((last - r).max(0) * cc.len() as i64) as u64)?;
            Ok(join::opens_series(&cells, r, last, cc) || sect::opens_groups(&sh, r, last, cc, &mgm)?)
        };
        let only = if mg.is_some() { join::only_cell(&bx, &cells) } else { None };
        if let Some(p) = only {
            let mut extra = vec![("row0", V::Int(p.0))];
            if role == 2 {
                extra.push(("sheet_note", V::Bool(true)));
            }
            out.push(para(text(p.0, p.1), page, bold_of(&p), extra));
            continue;
        }
        let all_cols: Vec<i64> = (c0..=c1).collect();
        while !grid && r0 < r1 && (count(r0) == 1 || unit_row(r0)?.is_some()) && lead(r0) && !group_head(r0)? && !(t2 && series(r0, r1, &all_cols)?) {
            let c = first_col(&cells, r0, c0, c1)?;
            let n = count(r0);
            let ttxt: String = if n == 1 {
                text(r0, c).to_string()
            } else {
                match unit_row(r0)? {
                    Some(t) => t,
                    None => bail!("sheet: title row"),
                }
            };
            let mut extra = vec![("sheet_title", V::Bool(true)), ("row0", V::Int(r0))];
            if n > 1 {
                extra.push(("one_line", V::Bool(true)));
            }
            out.push(para(&ttxt, page, bold_of(&(r0, c)), extra));
            let mut jump = false;
            if let Some(e) = mg.as_ref().and_then(|g| g.get(&(r0, c))) {
                if n == 1 && e.0 > r0 {
                    let to = e.0.min(r1);
                    sh.spent(((to - r0).max(0) * (c1 - c0 + 1)) as u64)?;
                    jump = !(r0 + 1..=to).any(|q| (c0..=c1).any(|d| cells.contains_key(&(q, d))));
                }
            }
            r0 = if jump { (r0 + 1).max((mg_all[&(r0, c)].0 + 1).min(r1)) } else { r0 + 1 };
        }
        sh.spent(((r1 - r0 + 1).max(0).saturating_mul((c1 - c0 + 1).max(0))) as u64 * 2)?;
        let mut used_cols: Vec<i64> = (c0..=c1).filter(|&c| (r0..=r1).any(|r| occupied.contains_key(&(r, c)))).collect();
        let mut used_rows: Vec<i64> = (r0..=r1).filter(|&r| (grid && !hidden_rows.contains(&r)) || (c0..=c1).any(|c| occupied.contains_key(&(r, c)))).collect();
        if used_rows.is_empty() || used_cols.is_empty() {
            continue;
        }
        let mut ttail: Vec<(i64, V)> = Vec::new();
        if let Some(mgw) = &mg {
            if used_cols.len() >= 2 && used_rows.len() >= 3 && used_rows.iter().filter(|&&r| count(r) >= 2).count() * 2 >= used_rows.len() - 1 {
                let wide = |r: i64| -> Option<Pos> {
                    let mut fc = used_cols.iter().copied().filter(|c| cells.contains_key(&(r, *c)));
                    let f = fc.next()?;
                    if fc.next().is_some() || f != used_cols[0] {
                        return None;
                    }
                    let m = mgw.get(&(r, f))?;
                    if m.1 < *used_cols.last().unwrap() {
                        return None;
                    }
                    Some(*m)
                };
                let m = if t2 && series(used_rows[0], *used_rows.last().unwrap(), &used_cols)? { None } else { wide(used_rows[0]) };
                if let Some(m) = m {
                    if used_rows.iter().filter(|&&r| r > m.0).count() >= 2 {
                        let k = used_rows[0];
                        out.push(para(text(k, used_cols[0]), page, bold_of(&(k, used_cols[0])), vec![("sheet_title", V::Bool(true)), ("row0", V::Int(k))]));
                        used_rows.retain(|&r| r > m.0);
                    }
                }
                while used_rows.len() >= 3 {
                    let k = *used_rows.last().unwrap();
                    if wide(k).is_none() || t2 && (rx29().is_match(text(k, used_cols[0])) || cells[&(k, used_cols[0])].1 != b's') {
                        break;
                    }
                    ttail.push((k, para(text(k, used_cols[0]), page, false, vec![("sheet_note", V::Bool(true)), ("nrow", V::Int(k))])));
                    used_rows.pop();
                    if !t2 {
                        break;
                    }
                }
            }
        }
        if !grid {
            let (mut lead_l, trail_l) = edge_lines(&sh, &used_rows, &used_cols, self_bordered, &mg_all)?;
            if t2 && !lead_l.is_empty() {
                let last = *used_rows.last().unwrap();
                for k in 0..lead_l.len() {
                    if series(lead_l[k], last, &used_cols)? {
                        lead_l.truncate(k);
                        break;
                    }
                }
            }
            for &k in &lead_l {
                out.push(para(text(k, used_cols[0]), page, bold_of(&(k, used_cols[0])), vec![("sheet_title", V::Bool(true)), ("row0", V::Int(k))]));
            }
            for &k in &trail_l {
                ttail.push((k, para(text(k, used_cols[0]), page, false, vec![("sheet_note", V::Bool(true)), ("nrow", V::Int(k))])));
            }
            if !lead_l.is_empty() || !trail_l.is_empty() {
                let gone: HashSet<i64> = lead_l.iter().chain(trail_l.iter()).copied().collect();
                used_rows.retain(|r| !gone.contains(r));
                used_cols = edge_cols(&sh, &used_cols, &used_rows)?;
            }
        }
        ttail.sort_by_key(|x| x.0);
        let ttail: Vec<V> = ttail.into_iter().map(|x| x.1).collect();
        let one = !grid && used_rows.iter().all(|&r| count(r) <= 1) && {
            let mut cs: BTreeSet<i64> = BTreeSet::new();
            for &r in &used_rows {
                for c in c0..=c1 {
                    if cells.contains_key(&(r, c)) {
                        cs.insert(c);
                    }
                }
            }
            cs.len() <= 1 || !used_rows.iter().any(|&r| used_cols.iter().any(|&c| brd.contains(&(r, c))))
        };
        if used_rows.len() >= 2 && used_cols.len() >= 2 && !one {
            let mut tail: Vec<V> = Vec::new();
            if !grid {
                let (ur, t) = note_tail(&fl, &cells, &used_rows, &used_cols, page, from_xls, cx.csv)?;
                used_rows = ur;
                tail = t;
            }
            let mut segs = vec![Seg::T(used_rows.clone())];
            let w2 = !grid;
            if !grid {
                segs = wide_split(&cells, &merges, &used_cols, &used_rows, w2, w2 && from_xls, Some(&sh))?;
            }
            for sg in segs {
                match sg {
                    Seg::P(pos, t) => {
                        let mut ls: Vec<String> = if w2 { t.split('\n').map(|x| strip(x).to_string()).filter(|x| !x.is_empty()).collect() } else { vec![t.clone()] };
                        if ls.len() < 2 || ls.iter().filter(|x| rx22().is_match(x)).count() * 2 < ls.len() {
                            ls = vec![t.clone()];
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
                        let scols = edge_cols(&sh, &used_cols, &sr)?;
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
                        let tb = table(&sh, &merges, &links, &sr, &scols, page, grid)?;
                        tb.set("row0", V::Int(sr[0]));
                        tb.set("span", tuple(vec![V::Int(scols[0]), V::Int(*scols.last().unwrap())]));
                        out.push(tb);
                    }
                }
            }
            out.extend(tail);
            out.extend(ttail);
        } else {
            for &r in &used_rows {
                for &c in &used_cols {
                    if let Some(cv) = cells.get(&(r, c)) {
                        out.push(para(&cv.0, page, bold_of(&(r, c)), vec![("row0", V::Int(r))]));
                    }
                }
            }
        }
        if role == 2 {
            for b in &out[n0..] {
                if b.text("t").as_ref() == "p" {
                    b.set("sheet_note", V::Bool(true));
                }
            }
        }
    }
    if !grid {
        join::captions(&sh, &out, &cells, &merges, true)?;
        sect::numbered_lines(&mut out)?;
        sect::figures_stay(&out);
    }
    Ok(out)
}

fn cell_text(cell: &V) -> String {
    let kids = match cell.get("kids") {
        Some(k) => k.items(),
        None => vec![],
    };
    let t: Vec<String> = kids.iter().filter(|k| k.text("t").as_ref() == "p").map(|k| k.text("text").to_string()).collect();
    strip(&t.join("\n")).to_string()
}

pub fn note_rows(blocks: &mut Vec<V>) {
    let mut i = 0;
    while i < blocks.len() {
        let b = blocks[i].clone();
        i += 1;
        if b.text("t").as_ref() != "table" || b.text("kind").as_ref() != "sheet" || b.get("caption").map_or(false, |x| x.truthy()) {
            continue;
        }
        let rows = b.get("rows").map_or(vec![], |r| r.items());
        let nc = match b.get("ncols") {
            Some(V::Int(n)) => n,
            _ => 0,
        };
        if nc < 2 || rows.len() < 3 {
            continue;
        }
        let last = rows[rows.len() - 1].items();
        if last.len() != 1 || last[0].get("cs").map_or(1, |x| if let V::Int(n) = x { n } else { 1 }) < nc {
            continue;
        }
        let txt = cell_text(&last[0]);
        if txt.is_empty() || txt.contains('\n') || rx29().is_match(&txt) || !join::has_alpha(&txt) {
            continue;
        }
        let body = &rows[..rows.len() - 1];
        if body.iter().filter(|r| r.items().iter().filter(|c| c.get("kids").map_or(false, |k| k.truthy())).count() >= 2).count() * 2 < body.len() {
            continue;
        }
        if body.iter().filter(|r| r.items().len() == 1).count() * 2 >= body.len() {
            continue;
        }
        b.set("rows", list(body.to_vec()));
        let page = b.get("page").unwrap_or(V::None);
        blocks.insert(i, dict(vec![("t", s("p")), ("text", s(&txt)), ("role", s("paragraph")), ("page", page), ("style", dict(vec![("bold", V::Bool(false))])), ("sheet_note", V::Bool(true))]));
        i += 1;
    }
}

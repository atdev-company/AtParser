// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use super::dom::*;
use super::rd::Rd;
use super::rxs;
use crate::structure::re::Mode;
use crate::util::{strip, Bail, R};

const NEAR: f64 = 4.0;
const LONG: usize = 80;
const AT_LEFT: &str = r"(?:^|;)\s*left\s*:\s*(-?\d+(?:\.\d+)?|-?\.\d+)\s*([a-z]*|%)\s*(?:!important\s*)?(?:;|$)";
const AT_TOP: &str = r"(?:^|;)\s*top\s*:\s*(-?\d+(?:\.\d+)?|-?\.\d+)\s*([a-z]*|%)\s*(?:!important\s*)?(?:;|$)";
const AT_WIDTH: &str = r"(?:^|;)\s*width\s*:\s*(-?\d+(?:\.\d+)?|-?\.\d+)\s*([a-z]*|%)\s*(?:!important\s*)?(?:;|$)";
const AT_HEIGHT: &str = r"(?:^|;)\s*height\s*:\s*(-?\d+(?:\.\d+)?|-?\.\d+)\s*([a-z]*|%)\s*(?:!important\s*)?(?:;|$)";
const FREE: &str = r"position\s*:\s*(?:static|relative|fixed|sticky)|display\s*:\s*none|visibility\s*:\s*hidden";
const FRAME: &str = r"(?:^|;)\s*border(?:-(?:top|bottom|left|right))?\s*:(?!\s*(?:0|none)\b)";

fn px(style: &str, p: &'static str) -> R<Option<f64>> {
    let re = rxs::pat(p, 2)?;
    let ch = rxs::chars(style);
    let m = match re.exec(&ch, 0, Mode::Search, false).map_err(|_| Bail("regex step limit".into()))? {
        Some(m) => m,
        None => return Ok(None),
    };
    let unit = super::utl::lower(&rxs::sub_chars(&ch, &m, 2).unwrap_or_default())?;
    let k = match unit.as_str() {
        "" | "px" => 1.0,
        "pt" => 4.0 / 3.0,
        "pc" => 16.0,
        "in" => 96.0,
        "cm" => 37.8,
        "mm" => 3.78,
        "em" | "rem" => 16.0,
        "%" => 8.0,
        _ => return Ok(None),
    };
    let v: f64 = rxs::sub_chars(&ch, &m, 1).unwrap_or_default().parse().map_err(|_| Bail("postable: number".into()))?;
    Ok(Some(v * k))
}
fn steps(mut v: Vec<f64>) -> Vec<f64> {
    v.sort_by(|a, b| a.total_cmp(b));
    let mut out: Vec<f64> = vec![];
    for x in v {
        if out.last().map_or(true, |&l| x - l > NEAR) {
            out.push(x);
        }
    }
    out
}
fn at(s: &[f64], v: f64) -> usize {
    s.partition_point(|&x| x <= v).saturating_sub(1)
}
#[derive(Clone, Copy, PartialEq)]
enum Cell {
    Empty,
    Clash,
    El(Id),
}

fn grids(d: &Dom, boxes: &[(f64, f64, Id)], lines: &[(f64, f64, f64, f64)]) -> R<Vec<Vec<Vec<Cell>>>> {
    let tops = steps(boxes.iter().map(|b| b.0).collect());
    let mut rows: Vec<Vec<(f64, Id)>> = vec![vec![]; tops.len()];
    for &(top, left, e) in boxes {
        rows[at(&tops, top)].push((left, e));
    }
    let mut out = vec![];
    let mut run: Vec<&Vec<(f64, Id)>> = vec![];
    for k in 0..=rows.len() {
        if k < rows.len() && rows[k].len() > 1 {
            run.push(&rows[k]);
            continue;
        }
        let nrun = run.len();
        let cols = steps(run.iter().flat_map(|r| r.iter().map(|c| c.0)).collect());
        if nrun * cols.len() > 40000 {
            return Err(Bail("postable: huge grid".into()));
        }
        let ats = &tops[k - nrun..k];
        let mut grid = vec![vec![Cell::Empty; cols.len()]; nrun];
        for (r, cs) in run.iter().enumerate() {
            for &(left, e) in cs.iter() {
                let c = at(&cols, left);
                grid[r][c] = if grid[r][c] == Cell::Empty { Cell::El(e) } else { Cell::Clash };
            }
        }
        run.clear();
        let cells: Vec<Cell> = grid.iter().flatten().copied().filter(|&c| c != Cell::Empty).collect();
        if grid.len() < 3 || cells.contains(&Cell::Clash) || (cells.len() as f64) < 0.8 * grid.len() as f64 * cols.len() as f64 {
            continue;
        }
        let els: Vec<Id> = cells.iter().filter_map(|c| if let Cell::El(e) = c { Some(*e) } else { None }).collect();
        let mut texts: Vec<String> = els.iter().map(|&e| d.itertext(e).split(crate::util::is_space).filter(|w| !w.is_empty()).collect::<Vec<_>>().join(" ")).collect();
        texts.sort_by_key(|t| t.chars().count());
        if texts.last().map_or(0, |t| t.chars().count()) > LONG {
            continue;
        }
        let gaps = |s: &[f64], v: &[f64]| s.windows(2).filter(|w| v.iter().any(|&x| w[0] < x && x <= w[1] + NEAR)).count();
        let across: Vec<f64> = lines.iter().filter(|l| l.3 <= 3.0 && 3.0 < l.2).map(|l| l.0).filter(|&v| ats[0] < v).collect();
        let down: Vec<f64> = lines.iter().filter(|l| l.2 <= 3.0 && 3.0 < l.3).map(|l| l.1).collect();
        let mut ruled = 2 * gaps(ats, &across) >= ats.len() - 1 || gaps(&cols, &down) as isize == cols.len() as isize - 1;
        if !ruled {
            let mut framed = 0;
            for &e in &els {
                framed += rxs::p_search(FRAME, 2, d.attr(e, "style").unwrap_or(""))? as usize;
            }
            ruled = 2 * framed >= els.len();
        }
        let typed = || -> R<bool> {
            let mut n = 0;
            for t in &texts {
                let mut digit = false;
                for c in t.chars() {
                    if crate::util::isdigit(c.encode_utf8(&mut [0; 4]))? {
                        digit = true;
                        break;
                    }
                }
                n += digit as usize;
            }
            Ok(cols.len() >= 3 && texts[texts.len() / 2].chars().count() <= 16 && 3 * n >= texts.len())
        };
        if ruled || typed()? {
            out.push(grid);
        }
    }
    Ok(out)
}

pub fn take(rd: &mut Rd, root: Id) -> R<()> {
    let found: Vec<Id> = rd
        .dom
        .iter(root)
        .filter(|&e| rd.dom.is_el(e) && matches!(rd.dom.tag_str(e), "div" | "section" | "article" | "body" | "td") && rd.dom.n_kids(e) >= 6)
        .collect();
    for bx in found {
        let (mut cells, mut lines) = (vec![], vec![]);
        let kids: Vec<Id> = rd.dom.kids(bx).collect();
        for &e in &kids {
            if !rd.dom.is_el(e) {
                continue;
            }
            let d = &rd.dom;
            let style = d.attr(e, "style").unwrap_or("");
            if style.is_empty() {
                continue;
            }
            let (left, top) = (px(style, AT_LEFT)?, px(style, AT_TOP)?);
            let (left, top) = match (left, top) {
                (Some(l), Some(t)) => (l, t),
                _ => continue,
            };
            if rxs::p_search(FREE, 2, style)? {
                continue;
            }
            if strip(&d.itertext(e)).is_empty() {
                lines.push((top, left, px(style, AT_WIDTH)?.unwrap_or(99.0), px(style, AT_HEIGHT)?.unwrap_or(99.0)));
            } else if !d.iter(e).any(|x| d.is_el(x) && matches!(d.tag_str(x), "table" | "ul" | "ol" | "dl" | "h1" | "h2" | "h3" | "h4" | "h5" | "h6" | "img" | "svg" | "form")) && strip(d.tail(e)).is_empty() {
                cells.push((top, left, e));
            }
        }
        if cells.len() < 6 {
            continue;
        }
        for grid in grids(&rd.dom, &cells, &lines)? {
            let table = rd.new_tag("table", vec![]);
            let first = rd.dom.kids(bx).find(|&e| grid.iter().flatten().any(|&c| c == Cell::El(e)));
            match first {
                Some(f) => rd.add_prev(f, table),
                None => return Err(Bail("postable: cell moved".into())),
            }
            for r in &grid {
                let tr = rd.new_tag("tr", vec![]);
                rd.dom.append(table, tr);
                for &c in r {
                    let td = rd.new_tag("td", vec![]);
                    rd.dom.append(tr, td);
                    if let Cell::El(c) = c {
                        rd.dom.n[c as usize].attrs.retain(|a| a.0 != "style");
                        rd.dom.append_move(td, c);
                    }
                }
            }
        }
    }
    Ok(())
}

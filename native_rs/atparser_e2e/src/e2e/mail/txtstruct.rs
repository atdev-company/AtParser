// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use super::pats_gen::*;
use crate::unitab2::is_w;
use super::pystr::*;
use crate::bail;
use crate::pre;
use crate::util::R;
use std::collections::{BTreeSet, HashMap};

type Rows = Vec<Vec<String>>;

#[derive(Clone, Debug, PartialEq)]
pub struct Key(pub String, pub String);
fn k1(a: &str) -> Key {
    Key(a.to_string(), String::new())
}
fn k2(a: &str, b: &str) -> Key {
    Key(a.to_string(), b.to_string())
}

#[derive(Clone, Debug)]
pub enum El {
    Blank,
    EndChunk,
    H(Key, String, &'static str, Option<i32>),
    Pg(Vec<String>),
    Li(i64, String, String, String, bool),
    Tbl(Rows),
    Q(Vec<String>),
    P(String),
    Code(Vec<String>),
}

pub fn indent_of(s: &str) -> i64 {
    let mut n = 0;
    for ch in s.chars() {
        match ch {
            ' ' => n += 1,
            '\t' => n += 4,
            _ => break,
        }
    }
    n
}
pub fn sentence_like(t: &str) -> bool {
    let t = rstrip(t);
    let lc = match last_char(t) {
        None => return false,
        Some(c) => c,
    };
    if ".!?;,。…".contains(lc) {
        return true;
    }
    pre!(TS16).s(t) && dw(t) > 20
}
pub struct Lm {
    pub indent: i64,
    pub kind: &'static str,
    pub label: String,
    pub text: String,
}
pub fn list_marker(ln: &str) -> Option<Lm> {
    let m = pre!(TS6).mc(ln);
    if let Some(m) = m {
        return Some(Lm { indent: indent_of(&m.gs(1)), kind: "check", label: m.gs(2), text: strip(&m.gs(3)).to_string() });
    }
    if let Some(m) = pre!(TS5).mc(ln) {
        return Some(Lm { indent: indent_of(&m.gs(1)), kind: "bullet", label: "o".into(), text: strip(&m.gs(2)).to_string() });
    }
    let bul = pre!(TSBUL);
    if let Some(m) = bul.mc(ln) {
        let g2 = m.gs(2);
        if (g2 == "-" || g2 == "*" || g2 == "+") && pre!(TS19).m(ln) {
            return None;
        }
        return Some(Lm { indent: indent_of(&m.gs(1)), kind: "bullet", label: g2, text: strip(&m.gs(3)).to_string() });
    }
    let kinds: [(&'static str, usize); 8] = [("num", TS7), ("paren", TS8), ("circ", TS9), ("ganada", TS10), ("ganadap", TS11), ("alpha", TS12), ("roman", TS13), ("alphaU", TS14)];
    for (kind, p) in kinds.iter() {
        let rx = pat_cached(p);
        if let Some(m) = rx.mc(ln) {
            return Some(Lm { indent: indent_of(&m.gs(1)), kind, label: m.gs(2), text: strip(&m.gs(3)).to_string() });
        }
    }
    None
}
fn pat_cached(p: &usize) -> std::rc::Rc<super::pyre::Re> {
    pre!(*p)
}
pub fn caps_heading(t: &str) -> bool {
    let s = strip(t);
    let nletters = s.chars().filter(|c| isalpha(*c)).count();
    if nletters < 3 || clen(s) > 70 || !pre!(TS22).m(s) || s.contains(';') {
        return false;
    }
    let hw = pre!(TSHW);
    if pre!(TS23).s(s) && !hw.m(s) {
        return false;
    }
    if matches!(last_char(s), Some('.') | Some(',') | Some(';')) && !hw.m(s) {
        return false;
    }
    if !s.chars().filter(|c| isalpha(*c)).all(isupper) {
        return false;
    }
    true
}
fn head_key(ln: &str) -> Option<(Key, i32)> {
    let s = strip(ln);
    if s.is_empty() || dw(s) > 100 {
        return None;
    }
    if let Some(m) = pre!(TS25).mc(s) {
        if pre!(TS26).s(&m.gs(2).chars().take(12).collect::<String>()) {
            let dots = m.gs(1).matches('.').count() as i64;
            return Some((k2("dec", &(dots + 1).to_string()), 2));
        }
    }
    if pre!(TS27).m(s) {
        return Some((k2("dec", "1"), 1));
    }
    if pre!(TS28).m(s) {
        return Some((k2("decp", "1"), 1));
    }
    if pre!(TS29).m(s) {
        return Some((k1("romanu"), 2));
    }
    if pre!(TS30).m(s) {
        return Some((k1("romanl"), 1));
    }
    if let Some(m) = pre!(TS31).mc(s) {
        return Some((k1(&format!("ko_{}", m.gs(1))), 2));
    }
    let hre = pre!(TSHK);
    if let Some(m) = hre.mc(s) {
        return Some((k1(&lower(&m.gs(1))), 2));
    }
    if pre!(TS32).m(s) {
        return Some((k1("ganada"), 1));
    }
    if pre!(TS33).m(s) {
        return Some((k1("ganadap"), 1));
    }
    if pre!(TS34).m(s) {
        return Some((k1("paren"), 1));
    }
    if pre!(TS35).m(s) {
        return Some((k1("circ"), 1));
    }
    if pre!(TS36).m(s) {
        return Some((k1("alphaU"), 1));
    }
    if let Some(m) = pre!(TS37).mc(s) {
        if m.gs(1) != "※" {
            return Some((k2("mk", &m.gs(1)), 2));
        }
    }
    if pre!(TS38).m(s) && !pre!(TS39).m(s) {
        return Some((k2("br", "["), 2));
    }
    if pre!(TS40).m(s) {
        return Some((k2("br", "【"), 2));
    }
    if pre!(TS41).m(s) {
        return Some((k2("br", "<"), 2));
    }
    None
}
fn heading_ok(ln: &str, strength: i32) -> bool {
    let s = strip(ln);
    if sentence_like(s) {
        return false;
    }
    if strength == 1 && (dw(s) > 76 || nwords(s) > 14) {
        return false;
    }
    true
}

pub fn is_markdown(lines: &[String]) -> bool {
    let n = lines.len();
    let (mut atx, mut good) = (0usize, 0usize);
    let mut first: Option<usize> = None;
    let atx_m = |s: &str| -> bool { s.contains('#') && pre!(TS4).m(s) };
    for (i, ln) in lines.iter().enumerate() {
        if first.is_none() && !is_blank(ln) {
            first = Some(i);
        }
        if atx_m(ln) {
            atx += 1;
            if hash_run(lines, i, 2) > 1 || (i > 0 && hash_run(lines, i - 1, 2) > 1) {
                continue;
            }
            let prev_blank = i == 0 || is_blank(&lines[i - 1]) || atx_m(&lines[i - 1]) || lines[i - 1].starts_with('>');
            let next_blank = i + 1 >= n || is_blank(&lines[i + 1]) || atx_m(&lines[i + 1]) || lines[i + 1].starts_with('>');
            if prev_blank && next_blank {
                good += 1;
            }
        }
    }
    let mut sep = 0usize;
    for i in 1..n.min(200000) {
        if lines[i].contains('|') && lines[i].contains('-') && pre!(TS17).m(&lines[i]) && lines[i - 1].contains('|') {
            sep += 1;
        }
    }
    let links = lines.iter().take(20000).filter(|l| (l.contains('[')) && pre!(TS18).m(l)).count();
    let fences = lines.iter().take(20000).filter(|l| l.starts_with("```")).count();
    if atx > 0 && fences == 0 {
        let code = lines.iter().take(20000).filter(|l| indent_of(l) < 4 && code_signs(l) == 2).count();
        if code as f64 > 0.25 * lines.iter().take(20000).filter(|l| !is_blank(l)).count() as f64 {
            return false;
        }
    }
    if atx > 0 && good >= std::cmp::max(1, (0.6 * atx as f64) as usize) {
        if good >= 2 || (first.map_or(false, |f| atx_m(&lines[f]))) || sep > 0 || links > 0 {
            return true;
        }
    }
    if sep > 0 && (atx > 0 || links > 0 || fences > 0) {
        return true;
    }
    if links >= 3 && atx > 0 {
        return true;
    }
    false
}

fn split_cells_pipe(ln: &str) -> Vec<String> {
    let mut s = strip(ln);
    if let Some(r) = s.strip_prefix('|') {
        s = r;
    }
    if let Some(r) = s.strip_suffix('|') {
        s = r;
    }
    s.split('|').map(|c| strip(c).to_string()).collect()
}
fn grid_sep(s: &str) -> bool {
    s.contains('+') && pre!(TS2).m(s)
}
fn rule_re(s: &str) -> bool {
    pre!(TS1).m(s)
}
fn mixed_rule(s: &str) -> bool {
    pre!(TS3).m(s)
}
fn try_grid(lines: &[String], i: usize) -> Option<(Rows, usize)> {
    let n = lines.len();
    if !grid_sep(&lines[i]) {
        return None;
    }
    let mut rows: Vec<Vec<Vec<String>>> = vec![];
    let mut cur: Vec<Vec<String>> = vec![];
    let (mut nsep_inner, mut nbar) = (0usize, 0usize);
    let mut j = i + 1;
    while j < n {
        let ln = &lines[j];
        if grid_sep(ln) {
            if !cur.is_empty() {
                rows.push(std::mem::take(&mut cur));
                if j + 1 < n && strip(&lines[j + 1]).starts_with('|') {
                    nsep_inner += 1;
                }
            }
            j += 1;
            continue;
        }
        if strip(ln).starts_with('|') {
            cur.push(split_cells_pipe(ln));
            nbar += 1;
            j += 1;
            continue;
        }
        break;
    }
    if !cur.is_empty() {
        rows.push(cur);
    }
    if rows.is_empty() {
        return None;
    }
    if (nsep_inner as f64) < 0.5 * nbar as f64 {
        let follow: Vec<&Vec<String>> = rows.iter().filter(|g| g.len() > 1).flat_map(|g| g[1..].iter()).collect();
        let partial = follow.iter().filter(|r| r.iter().filter(|c| c.is_empty()).count() >= 1 && r.iter().any(|c| !c.is_empty())).count();
        if !(nsep_inner >= 2 && !follow.is_empty() && partial as f64 >= 0.7 * follow.len() as f64) {
            rows = rows.into_iter().flat_map(|g| g.into_iter().map(|r| vec![r])).collect();
        }
    }
    let mut out = vec![];
    for grp in &rows {
        let nc = grp.iter().map(|r| r.len()).max().unwrap_or(0);
        let mut row = vec![];
        for k in 0..nc {
            let parts: Vec<&str> = grp.iter().filter(|r| k < r.len() && !r[k].is_empty()).map(|r| r[k].as_str()).collect();
            row.push(strip(&parts.join(" ")).to_string());
        }
        out.push(row);
    }
    Some((out, j))
}
const BOX_CH: &str = "┌┐└┘├┤┬┴┼╔╗╚╝╠╣╦╩╬╒╕╘╛╞╡╤╧╪╓╖╙╜╟╢╥╨╫┏┓┗┛┣┫┳┻╋╭╮╰╯┍┑┕┙┝┥┯┷┿┎┒┖┚┠┨┰┸╂┞┟┡┢┦┧┩┪┭┮┱┲┵┶┹┺┽┾╀╁╃╄╅╆╇╈╉╊";
fn box_map(c: char) -> char {
    if "│║┃╎┆┊╏┇┋".contains(c) {
        '|'
    } else if "─━═╌┄┈┉╍╴╶╸╺".contains(c) {
        '-'
    } else if BOX_CH.contains(c) {
        '+'
    } else {
        c
    }
}
fn try_box(lines: &[String], i: usize) -> Option<(Rows, usize)> {
    let n = lines.len();
    let mut j = i;
    let mut norm: Vec<String> = vec![];
    while j < n {
        let t = strip(&lines[j]);
        let c0 = match first_char(t) {
            None => break,
            Some(c) => c,
        };
        if !(BOX_CH.contains(c0) || "│║┃".contains(c0)) {
            break;
        }
        norm.push(lines[j].chars().map(box_map).collect());
        j += 1;
    }
    if norm.len() < 3 || !grid_sep(&norm[0]) || !grid_sep(norm.last().unwrap()) {
        return None;
    }
    let r = try_grid(&norm, 0)?;
    Some((r.0, i + r.1))
}
fn try_pipe(lines: &[String], i: usize) -> Option<(Rows, usize)> {
    let n = lines.len();
    if !lines[i].contains('|') || grid_sep(&lines[i]) {
        return None;
    }
    let mut rows: Rows = vec![];
    let mut j = i;
    let mut cnt0: Option<usize> = None;
    while j < n {
        let ln = &lines[j];
        if mixed_rule(ln) && (ln.contains('-') || ln.contains('=')) && !rows.is_empty() {
            j += 1;
            continue;
        }
        if !ln.contains('|') {
            break;
        }
        let cells = split_cells_pipe(ln);
        if cells.len() < 2 {
            break;
        }
        match cnt0 {
            None => cnt0 = Some(cells.len()),
            Some(c) => {
                if (cells.len() as i64 - c as i64).abs() > 1 {
                    break;
                }
            }
        }
        rows.push(cells);
        j += 1;
    }
    if rows.len() < 2 {
        return None;
    }
    let tot: usize = rows.iter().flat_map(|r| r.iter()).map(|c| dw(c)).sum();
    let cnt: usize = rows.iter().map(|r| r.len()).sum();
    let cw = tot as f64 / std::cmp::max(1, cnt) as f64;
    if cw > 60.0 {
        return None;
    }
    Some((rows, j))
}
fn try_tab(lines: &[String], i: usize) -> Option<(Rows, usize)> {
    let n = lines.len();
    let mut j = i;
    let mut rows: Rows = vec![];
    let mut strong = 0;
    while j < n {
        let ln = lines[j].trim_end_matches(['\r', '\n']);
        let core = ln.trim_matches('\t');
        if core.trim_end_matches(' ').contains('\t') {
            let mut cells: Vec<String> = ln.split('\t').map(|c| strip(c).to_string()).collect();
            while cells.last().map_or(false, |c| c.is_empty()) {
                cells.pop();
            }
            let ne = cells.iter().filter(|c| !c.is_empty()).count();
            if ne >= 2 {
                strong += 1;
            } else if rows.is_empty() && ne < 2 {
                break;
            }
            rows.push(cells);
            j += 1;
            continue;
        }
        if !rows.is_empty() && strong >= 1 && ln.contains('\t') && !is_blank(core) && (!ln.starts_with('\t') || (rows.last().unwrap().first().map_or(false, |c| c.is_empty()))) {
            rows.push(ln.split('\t').map(|c| strip(c).to_string()).collect());
            j += 1;
            continue;
        }
        if !rows.is_empty() && strong >= 1 && !is_blank(ln) && j + 1 < n && lines[j + 1].trim_matches('\t').contains('\t') && clen(strip(ln)) <= 40 && !sentence_like(ln) {
            rows.push(vec![strip(ln).to_string()]);
            j += 1;
            continue;
        }
        break;
    }
    if strong < 2 || rows.len() < 2 {
        return None;
    }
    let lab = rows.iter().filter(|r| r.first().map_or(false, |c| c.ends_with(':') || c.ends_with('：'))).count();
    if lab as f64 >= 0.7 * rows.len() as f64 && rows.iter().map(|r| r.len()).max().unwrap() <= 3 {
        return None;
    }
    if rows.iter().all(|r| r.first().map_or(false, |c| c.is_empty()) && !r.is_empty()) && rows.iter().map(|r| r.len()).max().unwrap() > 1 {
        rows = rows.into_iter().map(|r| r[1..].to_vec()).collect();
    }
    let nc = rows.iter().map(|r| r.len()).max().unwrap();
    for r in rows.iter_mut() {
        while r.len() < nc {
            r.push(String::new());
        }
    }
    Some((rows, j))
}
fn occupancy(lines: &[&str]) -> Vec<Vec<bool>> {
    let mut occ = vec![];
    for ln in lines {
        let mut cols = vec![];
        for ch in ln.chars() {
            if ch == '\t' {
                cols.extend([false; 4]);
            } else {
                let w = if eaw_wf(ch) { 2 } else { 1 };
                for _ in 0..w {
                    cols.push(ch != ' ');
                }
            }
        }
        occ.push(cols);
    }
    occ
}
fn slice_cols(ln: &str, a: usize, b: usize) -> String {
    let mut out = String::new();
    let mut c = 0usize;
    for ch in ln.chars() {
        let w = if ch == '\t' { 4 } else if eaw_wf(ch) { 2 } else { 1 };
        if c + w > a && c < b {
            out.push(ch);
        }
        c += w;
        if c >= b {
            break;
        }
    }
    strip(&out).to_string()
}
fn space_table(lines: &[&str], has_rule: bool) -> Option<(Rows, Vec<(usize, usize)>)> {
    if lines.len() < 2 {
        return None;
    }
    let occ = occupancy(lines);
    let width = occ.iter().map(|o| o.len()).max().unwrap_or(0);
    let mut filled = vec![false; width];
    for o in &occ {
        for (k, v) in o.iter().enumerate() {
            if *v {
                filled[k] = true;
            }
        }
    }
    let mut regions: Vec<(usize, usize)> = vec![];
    let mut k = 0;
    while k < width {
        if filled[k] {
            let a = k;
            while k < width {
                if filled[k] {
                    k += 1;
                    continue;
                }
                let mut g = k;
                while g < width && !filled[g] {
                    g += 1;
                }
                if g - k >= 2 || g >= width {
                    break;
                }
                k = g;
            }
            regions.push((a, k));
        } else {
            k += 1;
        }
    }
    if regions.len() < 2 {
        return None;
    }
    let rows: Rows = lines.iter().map(|ln| regions.iter().map(|&(a, b)| slice_cols(ln, a, b)).collect()).collect();
    let nr = rows.len();
    let nc = regions.len();
    let mut sparse = 0;
    for c in 0..nc {
        let k = rows.iter().filter(|r| !r[c].is_empty()).count();
        if (k as f64) < f64::max(2.0, 0.5 * nr as f64) {
            sparse += 1;
            if k < 1 || sparse > 1 {
                return None;
            }
        }
    }
    let full = rows.iter().filter(|r| r.iter().filter(|x| !x.is_empty()).count() + 1 >= nc).count();
    if (full as f64) < 0.7 * nr as f64 {
        return None;
    }
    let cells: Vec<&String> = rows.iter().flat_map(|r| r.iter()).filter(|x| !x.is_empty()).collect();
    let tot: usize = cells.iter().map(|x| dw(x)).sum();
    if tot as f64 / std::cmp::max(1, cells.len()) as f64 > 42.0 {
        return None;
    }
    if cells.iter().filter(|x| pre!(TS43).s(x)).count() as f64 > 0.1 * cells.len() as f64 {
        return None;
    }
    if !has_rule {
        let first: Vec<usize> = rows.iter().filter(|r| !r[0].is_empty()).map(|r| dw(&r[0])).collect();
        let fs: usize = first.iter().sum();
        if nc == 2 && (nr < 3 || fs as f64 / std::cmp::max(1, first.len()) as f64 > 30.0) {
            return None;
        }
        if cells.iter().filter(|x| dw(x) > 40).count() as f64 > 0.25 * cells.len() as f64 {
            return None;
        }
        if cells.iter().filter(|x| first_char(x).map_or(false, islower)).count() as f64 > 0.5 * cells.len() as f64 {
            return None;
        }
    }
    let sent = rows.iter().filter(|r| r.iter().filter(|x| !x.is_empty()).any(|x| sentence_like(x))).count();
    if sent as f64 > 0.6 * nr as f64 && nc <= 2 {
        return None;
    }
    Some((rows, regions))
}
fn try_space(lines: &[String], i: usize) -> (Option<(Rows, usize, usize)>, usize) {
    let n = lines.len();
    let mut j = i;
    let mut cand: Vec<&str> = vec![];
    let mut cont: BTreeSet<usize> = BTreeSet::new();
    while j < n {
        let ln = lines[j].as_str();
        if is_blank(ln) {
            break;
        }
        let sl = strip(ln);
        let hdr_cond = ((j == i && indent_of(ln) >= 4) || (cand.len() == 1 && mixed_rule(cand[0]) && pre!(TS44).s(cand[0]) && indent_of(ln) >= 2))
            && dw(sl) <= 30
            && j + 1 < n
            && pre!(TS43).s(strip(&lines[j + 1]))
            && !pre!(TS43).s(sl)
            && !rule_re(ln);
        if hdr_cond {
            cand.push(ln);
            j += 1;
            continue;
        }
        if pre!(TS43).s(sl) || (mixed_rule(ln) && pre!(TS44).s(ln) && pre!(TS45).s(ln)) {
            cand.push(ln);
            j += 1;
            continue;
        }
        let prev = (0..cand.len()).rev().find(|k| !cont.contains(k));
        if let Some(p) = prev {
            if !mixed_rule(cand[p])
                && pre!(TS43).s(strip(cand[p]))
                && indent_of(ln) >= indent_of(cand[p]) + 2
                && dw(sl) <= 36
                && list_marker(ln).is_none()
                && !rule_re(ln)
                && !(sl.ends_with('.') || sl.ends_with(':') || sl.ends_with('!') || sl.ends_with('?'))
                && !pre!(TS46).m(sl)
            {
                let nx = if j + 1 < n { Some(lines[j + 1].as_str()) } else { None };
                if nx.is_none() || is_blank(nx.unwrap()) || pre!(TS43).s(strip(nx.unwrap())) || mixed_rule(nx.unwrap()) {
                    cont.insert(cand.len());
                    cand.push(ln);
                    j += 1;
                    continue;
                }
            }
        }
        break;
    }
    if cand.len() < 2 || pre!(TS47).m(&lines[i]) {
        return (None, 0);
    }
    let m = cand.len();
    for a in 0..std::cmp::min(3, m - 1) {
        let mut b = m;
        while b > std::cmp::max(a + 1, m.saturating_sub(3)) {
            if cont.contains(&a) {
                b -= 1;
                continue;
            }
            let seg = &cand[a..b];
            let is_rule = |x: &str| mixed_rule(x) && pre!(TS44).s(x);
            let data: Vec<&str> = seg.iter().enumerate().filter(|(k, x)| !is_rule(x) && !cont.contains(&(a + k))).map(|(_, x)| *x).collect();
            let has_rule = seg.iter().any(|x| is_rule(x));
            if data.len() < (if has_rule { 2 } else { 3 }) {
                b -= 1;
                continue;
            }
            if let Some((mut rows, regs)) = space_table(&data, has_rule) {
                let mut pos = 0usize;
                for (k, x) in seg.iter().enumerate() {
                    if cont.contains(&(a + k)) {
                        if pos >= 1 {
                            let ind = indent_of(x);
                            let mut col = 0usize;
                            for (q, (ra, _rb)) in regs.iter().enumerate() {
                                if (*ra as i64) <= ind + 1 {
                                    col = col.max(q);
                                }
                            }
                            let col = col.min(rows[pos - 1].len() - 1);
                            let cur = rows[pos - 1][col].clone();
                            rows[pos - 1][col] = strip(&format!("{} {}", cur, strip(x))).to_string();
                        }
                    } else if !is_rule(x) {
                        pos += 1;
                    }
                }
                return (Some((rows, i + a, i + b)), 0);
            }
            b -= 1;
        }
    }
    (None, if m > 30 { j } else { 0 })
}
fn delim_count(ln: &str, d: char) -> usize {
    let mut c = 0;
    let mut q = false;
    for ch in ln.chars() {
        if ch == '"' {
            q = !q;
        } else if ch == d && !q {
            c += 1;
        }
    }
    c
}
fn csv_rows(text: &str, d: char) -> Option<Vec<Vec<String>>> {
    #[derive(PartialEq, Clone, Copy)]
    enum S {
        StartRecord,
        StartField,
        InField,
        InQuoted,
        QuoteInQuoted,
        EatCrnl,
    }
    const LIMIT: usize = 131072;
    let mut rows = vec![];
    let mut fields: Vec<String> = vec![];
    let mut field = String::new();
    let mut flen = 0usize;
    let mut st = S::StartRecord;
    let mut lines: Vec<&str> = text.split_inclusive('\n').collect();
    if text.is_empty() {
        lines.clear();
    }
    macro_rules! add {
        ($c:expr) => {
            if flen >= LIMIT {
                return None;
            }
            field.push($c);
            flen += 1;
        };
    }
    macro_rules! save {
        () => {
            fields.push(std::mem::take(&mut field));
            flen = 0;
        };
    }
    for line in lines {
        let mut chars: Vec<Option<char>> = line.chars().map(Some).collect();
        chars.push(None);
        for c in chars {
            match st {
                S::StartRecord | S::StartField => {
                    if st == S::StartRecord {
                        if c.is_none() {
                        } else if c == Some('\n') || c == Some('\r') {
                            st = S::EatCrnl;
                            continue;
                        } else {
                            st = S::StartField;
                        }
                    }
                    if st == S::StartField {
                    match c {
                        None | Some('\n') | Some('\r') => {
                            save!();
                            st = if c.is_none() { S::StartRecord } else { S::EatCrnl };
                        }
                        Some('"') => st = S::InQuoted,
                        Some(x) if x == d => {
                            save!();
                        }
                        Some(x) => {
                            add!(x);
                            st = S::InField;
                        }
                    }
                    }
                }
                S::InField => match c {
                    None | Some('\n') | Some('\r') => {
                        save!();
                        st = if c.is_none() { S::StartRecord } else { S::EatCrnl };
                    }
                    Some(x) if x == d => {
                        save!();
                        st = S::StartField;
                    }
                    Some(x) => {
                        add!(x);
                    }
                },
                S::InQuoted => match c {
                    None => {}
                    Some('"') => st = S::QuoteInQuoted,
                    Some(x) => {
                        add!(x);
                    }
                },
                S::QuoteInQuoted => match c {
                    Some('"') => {
                        add!('"');
                        st = S::InQuoted;
                    }
                    Some(x) if x == d => {
                        save!();
                        st = S::StartField;
                    }
                    None | Some('\n') | Some('\r') => {
                        save!();
                        st = if c.is_none() { S::StartRecord } else { S::EatCrnl };
                    }
                    Some(x) => {
                        add!(x);
                        st = S::InField;
                    }
                },
                S::EatCrnl => match c {
                    Some('\n') | Some('\r') => {}
                    None => st = S::StartRecord,
                    _ => return None,
                },
            }
            if st == S::StartRecord && c.is_none() {
                rows.push(std::mem::take(&mut fields));
            }
        }
    }
    if flen != 0 || st == S::InQuoted {
        save!();
        rows.push(std::mem::take(&mut fields));
    }
    Some(rows)
}
enum Delim {
    Rows(Rows, usize),
    Fail(usize),
}
fn try_delim(lines: &[String], i: usize) -> Option<Delim> {
    let n = lines.len();
    for d in [',', ';'] {
        let c0 = delim_count(&lines[i], d);
        if c0 < 1 {
            continue;
        }
        let mut j = i;
        while j < n && delim_count(&lines[j], d) == c0 && !lstrip(&lines[j]).starts_with('>') {
            j += 1;
        }
        if j - i < (if c0 == 1 { 6 } else { 4 }) {
            continue;
        }
        let joined = lines[i..j].join("\n");
        let rows = match csv_rows(&joined, d) {
            None => return Some(Delim::Fail(j)),
            Some(r) => r.into_iter().map(|r| r.into_iter().map(|c| strip(&c).to_string()).collect::<Vec<_>>()).collect::<Rows>(),
        };
        let widths: BTreeSet<usize> = rows.iter().map(|r| r.len()).collect();
        if widths.len() != 1 {
            return Some(Delim::Fail(j));
        }
        let cells: Vec<&String> = rows.iter().flat_map(|r| r.iter()).collect();
        let avg = cells.iter().map(|c| dw(c)).sum::<usize>() as f64 / std::cmp::max(1, cells.len()) as f64;
        let longw = cells.iter().filter(|c| nwords(c) >= 5).count() as f64 / std::cmp::max(1, cells.len()) as f64;
        let rest: Vec<&Vec<String>> = rows.iter().skip(1).collect();
        let dig = rest.iter().flat_map(|r| r.iter()).filter(|c| pre!(TS48).s(c)).count() as f64 / std::cmp::max(1, rest.iter().map(|r| r.len()).sum::<usize>()) as f64;
        let ends = lines[i..j].iter().filter(|ln| match last_char(rstrip(ln)) { None => true, Some(c) => ".!?".contains(c) }).count() as f64 / (j - i) as f64;
        let low = cells.iter().filter(|c| first_char(c).map_or(false, islower)).count() as f64 / std::cmp::max(1, cells.len()) as f64;
        if rows.is_empty() {
            return Some(Delim::Fail(j));
        }
        let uniq: BTreeSet<&String> = rows[0].iter().collect();
        let hdr_like = c0 >= 3
            && j - i >= 6
            && rows[0].iter().all(|c| {
                let w = dw(c);
                0 < w && w <= 30 && nwords(c) <= 3 && !matches!(last_char(c), Some('.') | Some('!') | Some('?'))
            })
            && uniq.len() == rows[0].len();
        if hdr_like && ends <= 0.3 && low <= 0.9 {
            return Some(Delim::Rows(rows, j));
        }
        if avg > 30.0 || longw > 0.12 || ends > 0.4 || low > 0.4 || (dig < 0.2 && !(avg <= 16.0 && j - i >= 5)) || (c0 == 1 && (dig < 0.5 || avg > 24.0)) {
            return Some(Delim::Fail(j));
        }
        return Some(Delim::Rows(rows, j));
    }
    None
}
enum Ws {
    Rows(Rows, usize),
    Fail(usize),
}
fn is_num_tok(t: &str) -> bool {
    pre!(TS49).m(t)
}
fn try_ws(lines: &[String], i: usize) -> Option<Ws> {
    let n = lines.len();
    let k0 = nwords(&lines[i]);
    if k0 < 3 {
        return None;
    }
    let mut j = i;
    while j < n && nwords(&lines[j]) == k0 {
        j += 1;
    }
    if j - i < 4 {
        return None;
    }
    let mut ntok = 0usize;
    let mut num = 0usize;
    for ln in &lines[i..j] {
        for t in words(ln) {
            ntok += 1;
            if is_num_tok(t) {
                num += 1;
            }
        }
    }
    let fail = (num as f64 / ntok as f64) < 0.5
        || lines[i..j].iter().any(|l| mixed_rule(l))
        || lines[i..j].iter().any(|l| list_marker(l).is_some() && !pre!(TS50).m(l));
    if fail {
        return Some(Ws::Fail(j));
    }
    Some(Ws::Rows(lines[i..j].iter().map(|l| words(l).map(|w| w.to_string()).collect()).collect(), j))
}
pub fn rows_to_html(rows: &Rows) -> String {
    let nc = rows.iter().map(|r| r.len()).max().unwrap_or(0);
    let mut out = String::from("<table>");
    for r in rows {
        out.push_str("\n  <tr>");
        for k in 0..nc {
            out.push_str("<td>");
            if k < r.len() {
                for ch in r[k].chars() {
                    match ch {
                        '&' => out.push_str("&amp;"),
                        '<' => out.push_str("&lt;"),
                        '>' => out.push_str("&gt;"),
                        c => out.push(c),
                    }
                }
            }
            out.push_str("</td>");
        }
        out.push_str("</tr>");
    }
    out.push_str("\n</table>");
    out
}

fn kv_re(s: &str) -> bool {
    pre!(TS51).m(s)
}
fn doc_width(lines: &[String]) -> usize {
    let mut ws: Vec<usize> = vec![];
    let n = lines.len();
    let mut k = 0;
    while k < n {
        if is_blank(&lines[k]) {
            k += 1;
            continue;
        }
        let mut j = k;
        while j < n && !is_blank(&lines[j]) {
            j += 1;
        }
        if j - k >= 2 && !lines[k..j].iter().all(|x| kv_re(strip(x))) {
            ws.extend(lines[k..j - 1].iter().map(|x| dw(strip(x))));
        }
        k = j;
    }
    if ws.len() < 3 {
        return 0;
    }
    ws.sort();
    ws[(0.9 * (ws.len() - 1) as f64) as usize]
}
pub fn parse(text: &str) -> R<Vec<El>> {
    let t2;
    let text = if text.contains('\x0c') {
        t2 = text.replace('\x0c', "\n");
        &t2
    } else {
        text
    };
    let lines: Vec<String> = text.split('\n').map(|l| rstrip(l).to_string()).collect();
    let docw = doc_width(&lines);
    let mut els = vec![];
    let n = lines.len();
    let mut i = 0;
    let mut first_content = true;
    let fences = fence_pairs(&lines);
    let stamps = stamped_lines(&lines);
    let (middle, titles, heads) = centred(&lines)?;
    while i < n {
        if is_blank(&lines[i]) {
            els.push(El::Blank);
            i += 1;
            continue;
        }
        let mut j = i;
        while middle.contains(&j) {
            j += 1;
        }
        if j > i && (j == n || is_blank(&lines[j])) && (first_content || titles.contains(&i) || heads.contains(&i) || j > i + 1) && lines[i..j].iter().any(|x| x.chars().any(isalpha)) {
            let ind: BTreeSet<i64> = lines[i..j].iter().map(|x| indent_of(&expandtabs8(x))).collect();
            let wid: BTreeSet<usize> = lines[i..j].iter().map(|x| dw(strip(x)) / 4).collect();
            if ind.len() > 1 || wid.len() == 1 {
                proc_centred(&lines[i..j], &mut els, first_content, titles.contains(&i));
                i = j;
                first_content = false;
                continue;
            }
        }
        let end = match fences.get(&i) {
            Some(&k) => k + 1,
            None => code_end(&lines, i, false, &middle),
        };
        if end > 0 {
            els.push(El::Code(lines[i..end].to_vec()));
            els.push(El::EndChunk);
            i = end;
            first_content = false;
            continue;
        }
        let mut j = i + hash_run(&lines, i, 1 << 30);
        if j > i + 1 {
            while j < n && !is_blank(&lines[j]) && code_signs(&lines[j]) > 0 && !prose_like(&lines[j]) {
                j += 1;
            }
            els.push(El::Code(lines[i..j].to_vec()));
            els.push(El::EndChunk);
            i = j;
            first_content = false;
            continue;
        }
        let mut j = i + 1;
        while j < n
            && !is_blank(&lines[j])
            && !fences.contains_key(&j)
            && hash_run(&lines, j, 2) < 2
            && !(indent_of(&lines[j]) >= indent_of(&lines[j - 1]) + 2 && code_end(&lines, j, true, &middle) > 0 && !pre!(X_OPEN).s(&lines[j - 1]))
        {
            j += 1;
        }
        let chunk = &lines[i..j];
        if let Some((a, b)) = drawing(chunk) {
            if a > 0 {
                proc_chunk(&chunk[..a], &mut els, first_content, docw)?;
            }
            els.push(El::Code(chunk[a..b].to_vec()));
            els.push(El::EndChunk);
            if b < chunk.len() {
                proc_chunk(&chunk[b..], &mut els, false, docw)?;
            }
        } else if !stamps.is_empty() && (i..j).any(|k| stamps.contains(&k)) {
            proc_log(chunk, &(i..j).filter(|k| stamps.contains(k)).map(|k| k - i).collect(), &mut els, docw)?;
        } else if j - i > 1 && !first_content && code_chunk(chunk) {
            els.push(El::Code(chunk.to_vec()));
            els.push(El::EndChunk);
        } else {
            proc_chunk(chunk, &mut els, first_content, docw)?;
        }
        first_content = false;
        i = j;
    }
    Ok(els)
}
fn mail_header_len(ch: &[String]) -> usize {
    let mut k = 0;
    let mut keys: Vec<String> = vec![];
    for ln in ch {
        if let Some(m) = pre!(TS52).mc(strip(ln)) {
            let g = if m.set(1) { m.gs(1) } else { m.gs(2) };
            keys.push(lower(&g).replace(' ', ""));
            k += 1;
            continue;
        }
        if !keys.is_empty() && matches!(first_char(ln), Some(' ') | Some('\t')) && !is_blank(ln) && !pre!(TS53).m(ln) {
            k += 1;
            continue;
        }
        break;
    }
    if keys.len() < 2 {
        return 0;
    }
    let core_set = ["from", "to", "subject", "date", "sent", "보낸사람", "받는사람", "제목", "날짜", "보낸날짜", "발신", "수신", "보낸이", "받는이"];
    let ks: BTreeSet<&String> = keys.iter().collect();
    let core = ks.iter().filter(|k| core_set.contains(&k.as_str())).count();
    if (core >= 2 && keys.len() >= 3) || core >= 3 {
        return k;
    }
    0
}
fn proc_mail_header(ch: &[String], k: usize, els: &mut Vec<El>, as_title: bool) {
    let mut items: Vec<String> = vec![];
    for ln in &ch[..k] {
        if pre!(TS52).m(strip(ln)) || items.is_empty() {
            items.push(strip(ln).to_string());
        } else {
            let l = items.last_mut().unwrap();
            l.push(' ');
            l.push_str(strip(ln));
        }
    }
    let mut subj: Option<String> = None;
    let mut out: Vec<String> = vec![];
    for t in items {
        let m = pre!(TS52).mc(&t);
        let key = match &m {
            Some(m) => lower(&(if m.set(1) { m.gs(1) } else { m.gs(2) })).replace(' ', ""),
            None => String::new(),
        };
        if as_title && (key == "subject" || key == "제목") && subj.is_none() && !is_blank(&m.as_ref().unwrap().gs(3)) {
            subj = Some(strip(&m.unwrap().gs(3)).to_string());
        } else {
            out.push(pre!(TS54).sub_fn(&t, |mm| format!("{} ", mm.gs(1))));
        }
    }
    if let Some(s) = subj {
        els.push(El::H(k1("mailsubj"), s, "title", None));
    }
    for t in out {
        els.push(El::P(t));
    }
}
fn first_pg_ok(ch: &[String]) -> bool {
    let body: Vec<&String> = ch[1..].iter().filter(|x| !is_blank(x)).collect();
    if body.iter().filter(|x| caps_heading(strip(x))).count() as f64 > 0.3 * body.len() as f64 {
        return false;
    }
    !body.iter().take(3).all(|x| pre!(TS55).s(x))
}
fn pg_end_ok(s: &str) -> bool {
    match last_char(rstrip(s)) {
        None => true,
        Some(c) => ".:;!?)”\"다요".contains(c),
    }
}
fn proc_chunk(ch: &[String], els: &mut Vec<El>, first: bool, docw: usize) -> R<()> {
    let n = ch.len();
    let mut i = 0;
    let mut pg: Vec<String> = vec![];
    let (mut dfail, mut wfail, mut sfail) = (0usize, 0usize, 0usize);
    let mk = if !ch[0].contains('|') { mail_header_len(ch) } else { 0 };
    if mk > 0 {
        proc_mail_header(ch, mk, els, first);
        i = mk;
    } else if first && note_header(ch) {
        i = n;
        for x in ch {
            let (k, v) = match x.split_once(':') {
                Some(p) => p,
                None => x.split_once('\u{ff1a}').unwrap_or((x.as_str(), "")),
            };
            if TITLE_KEYS.contains(&lower(strip(k)).as_str()) && !strip(v).is_empty() {
                els.push(El::H(k1("doctitle"), strip(v).to_string(), "title", None));
            } else {
                els.push(El::P(strip(x).to_string()));
            }
        }
    }
    macro_rules! flush {
        () => {
            if !pg.is_empty() {
                els.push(El::Pg(std::mem::take(&mut pg)));
            }
        };
    }
    while i < n {
        let ln = ch[i].as_str();
        let s = strip(ln);
        if grid_sep(ln) {
            if let Some((rows, j)) = try_grid(ch, i) {
                flush!();
                if rows.len() == 1 && rows[0].len() == 1 {
                    els.push(El::H(k1("box"), rows[0][0].clone(), "title", None));
                } else {
                    els.push(El::Tbl(rows));
                }
                i = j;
                continue;
            }
        }
        if pre!(TS42).m(ln) {
            if let Some((rows, j)) = try_box(ch, i) {
                flush!();
                if rows.iter().map(|x| x.len()).max().unwrap_or(0) == 1 {
                    els.push(El::Pg(rows.iter().filter(|x| !x[0].is_empty()).map(|x| x[0].clone()).collect()));
                } else {
                    els.push(El::Tbl(rows));
                }
                i = j;
                continue;
            }
        }
        if ln.contains('|') && !lstrip(ln).starts_with('>') {
            if let Some((rows, j)) = try_pipe(ch, i) {
                flush!();
                els.push(El::Tbl(rows));
                i = j;
                continue;
            }
        }
        if ln.trim_matches('\t').contains('\t') && list_marker(ln).is_none() {
            if let Some((rows, j)) = try_tab(ch, i) {
                flush!();
                els.push(El::Tbl(rows));
                i = j;
                continue;
            }
        }
        if dfail <= i && (ln.matches(',').count() + ln.matches(';').count()) >= 1 {
            match try_delim(ch, i) {
                Some(Delim::Fail(j)) => dfail = j,
                Some(Delim::Rows(rows, j)) => {
                    flush!();
                    els.push(El::Tbl(rows));
                    i = j;
                    continue;
                }
                None => {}
            }
        }
        if i == 0 && pre!(X_ATX_RE).m(ln) && (n == 1 || code_signs(&ch[1]) == 0) && !rule_re(ln) {
            let t = pre!(X_HASHTAIL).sub("", strip(s.trim_start_matches('#')));
            if first_char(&t).map_or(false, isalnum) && dw(&t) <= 100 {
                let lv = (clen(s) - clen(s.trim_start_matches('#'))).to_string();
                els.push(El::H(k2("atx", &lv), t, "mark", Some(2)));
                i += 1;
                continue;
            }
        }
        if let Some(m) = pre!(X_MARKED_RE).mc(ln) {
            let (g1, g2) = (m.gs(1), m.gs(2));
            if (i == 0 || clen(&g1) > 2)
                && (n == 1 || g1 != "=")
                && !first_char(&g2).map_or(false, islower)
                && (g1.starts_with('=') || !sentence_like(g2.trim_end_matches('?')))
                && pre!(X_RX26).s(&g2)
                && !pre!(X_CLOCK).s(&g2)
            {
                flush!();
                els.push(El::H(k2("marked", &g1.chars().take(6).collect::<String>()), g2, "under", None));
                i += 1;
                continue;
            }
        }
        if rule_re(ln) {
            let ch0 = first_char(s).unwrap();
            if i + 2 < n && rule_re(&ch[i + 2]) && !rule_re(&ch[i + 1]) && !is_blank(&ch[i + 1]) && first_char(strip(&ch[i + 2])) == Some(ch0) {
                flush!();
                let fch = if "=-*".contains(ch0) { ch0.to_string() } else { "=".to_string() };
                els.push(El::H(k2("frame", &fch), pre!(TS56).sub("", strip(&ch[i + 1])), "title", None));
                i += 3;
                continue;
            }
            i += 1;
            continue;
        }
        if i + 1 < n && (rule_re(&ch[i + 1]) || pre!(X_TICKRULE).f(&ch[i + 1])) && first_char(strip(&ch[i + 1])).map_or(false, |c| "=-~^.*#+`".contains(c)) && pg.is_empty() && !list_marker(ln).map_or(false, |l| l.kind == "bullet" || l.kind == "check") && !rule_re(ln) {
            let u = strip(&ch[i + 1]);
            let ul = clen(u) as i64;
            if (ul - dw(s) as i64).abs() as f64 <= f64::max(6.0, 0.5 * dw(s) as f64) && ul >= 3 && dw(s) <= 100 {
                let nxt_tbl = i + 2 < n && ch[i + 2].contains("  ") && pre!(TS43).s(&ch[i + 2]) && "-=".contains(first_char(u).unwrap()) && pre!(TS43).s(ln);
                if !nxt_tbl {
                    flush!();
                    els.push(El::H(k2("under", &first_char(u).unwrap().to_string()), s.to_string(), "under", None));
                    i += 2;
                    continue;
                }
            }
        }
        if i + 2 < n && pre!(TS59).m(ln) && pre!(TS60).m(&ch[i + 1]) && pre!(TS59).m(&ch[i + 2]) {
            flush!();
            let t = pre!(TS61).sub("", &ch[i + 1]);
            els.push(El::H(k2("frame", "*"), strip(&t).to_string(), "title", None));
            i += 3;
            continue;
        }
        if pre!(TS62).m(ln) {
            let mut j = i;
            while j < n && pre!(TS62).m(&ch[j]) {
                j += 1;
            }
            flush!();
            els.push(El::Q(ch[i..j].to_vec()));
            i = j;
            continue;
        }
        let lm = list_marker(ln);
        let mut hk = head_key(ln);
        if lm.is_some() || hk.is_some() {
            if !pg.is_empty() && dw(strip(pg.last().unwrap())) as f64 >= 0.6 * (if docw >= 40 { docw } else { 1000 }) as f64 && !(pg_end_ok_last(&pg) || (lm.as_ref().map_or(false, |l| l.kind == "bullet" && l.indent > 0)) || clen(pg.last().unwrap()) < 12) {
                pg.push(ln.to_string());
                i += 1;
                continue;
            }
            let alone = i == 0 && n == 1;
            let nxt = if i + 1 < n { Some(ch[i + 1].as_str()) } else { None };
            let nxt_lm = nxt.and_then(list_marker);
            let mut same_kind = nxt_lm.as_ref().is_some() && lm.as_ref().is_some() && nxt_lm.as_ref().unwrap().kind == lm.as_ref().unwrap().kind;
            if nxt.is_some() && nxt_lm.is_none() && indent_of(nxt.unwrap()) > indent_of(ln) && hk.as_ref().map_or(false, |h| h.1 == 1) {
                same_kind = true;
            }
            if nxt_lm.is_some() && indent_of(nxt.unwrap()) > indent_of(ln) && hk.as_ref().map_or(false, |h| h.1 == 1) {
                same_kind = true;
            }
            if hk.as_ref().map_or(false, |h| h.1 == 1) && n > 1 && docw > 0 && dw(s) as f64 >= 0.7 * docw as f64 {
                same_kind = true;
            }
            if hk.as_ref().map_or(false, |h| h.0 .0 == "dec" || h.0 .0 == "decp") && nxt.is_some() && nxt_lm.is_none() && dw(s) as f64 >= f64::max(40.0, 0.5 * docw as f64) && mid_sentence(s, strip(nxt.unwrap())) {
                hk = None;
            }
            let prev_ok = pg.is_empty() || pg_end_ok_last(&pg);
            if hk.is_some() && lm.as_ref().map_or(false, |l| l.kind == "bullet") && hk.as_ref().unwrap().0 .0 != "mk" {
                hk = None;
            }
            if hk.is_some() && i > 0 && matches!(els.last(), Some(El::Li(..))) && indent_of(ln) > 0 {
                hk = None;
            }
            if hk.as_ref().map_or(false, |h| h.1 == 1) && lm.is_some() && i > 0 && pg.is_empty() {
                if let Some(El::Li(ind, kind, ..)) = els.last() {
                    if *kind == lm.as_ref().unwrap().kind && indent_of(ln) <= *ind {
                        hk = None;
                    }
                }
            }
            if let Some(h) = &hk {
                if heading_ok(ln, h.1) && (alone || (!same_kind && prev_ok && (h.1 == 2 || (nxt.is_some() && dw(s) <= 70)))) {
                    flush!();
                    els.push(El::H(h.0.clone(), s.to_string(), "mark", Some(h.1)));
                    i += 1;
                    continue;
                }
                if (h.0 .0 == "mk" || h.0 .0 == "br") && heading_ok(ln, h.1) {
                    flush!();
                    els.push(El::H(h.0.clone(), s.to_string(), "mark", Some(h.1)));
                    i += 1;
                    continue;
                }
            }
            if let Some(l) = lm {
                flush!();
                let indent = l.indent;
                let mut parts = vec![l.text];
                i += 1;
                while i < n {
                    let c2 = ch[i].as_str();
                    if list_marker(c2).is_some() {
                        break;
                    }
                    if !rule_re(c2) && (indent_of(c2) > indent || docw > 0 && carried(&ch[i - 1], c2, docw)) {
                        parts.push(strip(c2).to_string());
                        i += 1;
                        continue;
                    }
                    break;
                }
                els.push(El::Li(indent, l.kind.to_string(), l.label, glue(&parts), alone));
                continue;
            }
        }
        if i == 0 && pg.is_empty() {
            if caps_heading(s) && n == 1 {
                els.push(El::H(k1("caps"), s.to_string(), "caps", Some(2)));
                i += 1;
                continue;
            }
            if n >= 2
                && caps_heading(s)
                && !pre!(TS63).s(s)
                && nwords(s) <= 5
                && list_marker(&ch[1]).is_none()
                && !is_blank(&ch[1])
                && !caps_heading(strip(&ch[1]))
                && head_key(&ch[1]).is_none()
                && (indent_of(&ch[1]) >= indent_of(ln) + 2 || (indent_of(&ch[1]) == indent_of(ln) && dw(s) <= 30))
                && !pre!(TS64).m(s)
                && !s.contains("  ")
                && first_pg_ok(ch)
            {
                els.push(El::H(k1("caps"), s.to_string(), "caps", Some(2)));
                i += 1;
                continue;
            }
            if first && indent_of(ln) >= 4 && !sentence_like(s) && dw(s) <= 80 && (n == 1 || indent_of(&ch[1]) + 3 <= indent_of(ln)) {
                els.push(El::H(k1("center"), s.to_string(), "title", None));
                i += 1;
                continue;
            }
        }
        let r = if sfail <= i {
            let (r, sf) = try_space(ch, i);
            sfail = sf;
            r
        } else {
            None
        };
        if let Some((rows, a, b)) = r {
            if a > i {
                for x in &ch[i..a] {
                    pg.push(x.clone());
                }
            }
            flush!();
            els.push(El::Tbl(rows));
            i = b;
            continue;
        }
        if wfail <= i && nwords(ln) >= 3 && list_marker(ln).is_none() {
            match try_ws(ch, i) {
                Some(Ws::Fail(j)) => wfail = j,
                Some(Ws::Rows(rows, j)) => {
                    flush!();
                    els.push(El::Tbl(rows));
                    i = j;
                    continue;
                }
                None => {}
            }
        }
        pg.push(ln.to_string());
        i += 1;
    }
    flush!();
    els.push(El::EndChunk);
    Ok(())
}
fn pg_end_ok_last(pg: &[String]) -> bool {
    pg_end_ok(pg.last().unwrap())
}

fn aligned_terms(raw: &[String]) -> bool {
    let mut cols: BTreeSet<usize> = BTreeSet::new();
    let mut rest: Vec<Vec<char>> = vec![];
    for x in raw {
        let t = expandtabs4(x);
        match pre!(TS65).mc(&t) {
            Some(m) if clen(&m.gs(2)) <= 24 => {
                cols.insert(m.end(3));
            }
            _ => rest.push(t.chars().collect()),
        }
    }
    if cols.len() != 1 || rest.len() > 1 {
        return false;
    }
    let c = *cols.iter().next().unwrap();
    for t in &rest {
        if t.len() <= c || t[c - 1] != ' ' || t[c] == ' ' {
            return false;
        }
        let head1: String = t[..c - 1].iter().collect();
        if strip(&head1).contains("  ") {
            return false;
        }
        let head: String = t[..c].iter().collect();
        if clen(strip(&head)) > 24 {
            return false;
        }
    }
    true
}
fn two_line_wrap(ls: &[String], maxw: usize) -> bool {
    let w0 = dw(&ls[0]);
    let l0 = &ls[0];
    if w0 < 55 || (w0 as f64) < 0.85 * maxw as f64 || matches!(last_char(l0), Some(c) if ".!?:;。".contains(c)) || sentence_like(l0) {
        return false;
    }
    let w1 = ls[1].split(' ').next().unwrap();
    let c1 = first_char(&ls[1]);
    if w0 + 1 + dw(w1) <= maxw || dw(&ls[1]) > w0 || (!c1.map_or(false, islower) && !c1.map_or(false, isdigit)) {
        return false;
    }
    true
}
fn fits_wrap(ls: &[String]) -> bool {
    if ls.len() < 3 {
        return false;
    }
    let ws: Vec<usize> = ls[..ls.len() - 1].iter().map(|x| dw(x)).collect();
    let wg = *ws.iter().max().unwrap();
    let mn = *ws.iter().min().unwrap();
    if mn < 45 || (mn as f64) < 0.85 * wg as f64 || dw(ls.last().unwrap()) > wg {
        return false;
    }
    let ends = ls[..ls.len() - 1].iter().filter(|x| matches!(last_char(x), Some(c) if ".!?:;".contains(c))).count();
    if ends as f64 > 0.2 * (ls.len() - 1) as f64 {
        return false;
    }
    for k in 0..ls.len() - 1 {
        let w1 = ls[k + 1].split(' ').next().unwrap();
        if ws[k] + 1 + dw(w1) <= wg {
            return false;
        }
    }
    true
}
fn hanging_entries(raw: &[String], ind: &[i64]) -> Option<Vec<(usize, usize)>> {
    let n = raw.len();
    let base = *ind.iter().min().unwrap();
    if n < 2 || ind[0] != base {
        return None;
    }
    let deep: Vec<usize> = (0..n).filter(|k| ind[*k] > base).collect();
    let starts: Vec<usize> = (0..n).filter(|k| ind[*k] == base).collect();
    if starts.len() == 1 && deep.iter().map(|k| ind[*k]).collect::<BTreeSet<i64>>().len() == 1 {
        let r0 = expandtabs8(&raw[0]);
        let t = expandtabs8(&raw[1]);
        let lead = clen(&r0) - clen(lstrip(&r0));
        if let Some(m) = pre!(X_RX66).sc(lstrip(&r0)) {
            if lead + m.end(1) == clen(&t) - clen(lstrip(&t))
                && raw.iter().zip(raw.iter().skip(1)).all(|(a, b)| {
                    let sb = strip(b);
                    dw(&expandtabs8(a)) + first_word(sb) >= 60 && (first_char(sb).map_or(false, |c| islower(c) || c == '(') || sentence_like(a))
                })
            {
                return Some(vec![(0, n)]);
            }
        }
    }
    if n < 3 {
        return None;
    }
    if deep.is_empty() || starts.len() < 2 || starts.len() + deep.len() != n {
        return None;
    }
    let cmax = deep.iter().map(|k| ind[*k]).max().unwrap();
    if cmax < base + 4 || deep.iter().any(|k| ind[*k] < cmax - 1) {
        return None;
    }
    let mut ok = 0usize;
    for &k in &starts {
        let t = expandtabs4(&raw[k]);
        let tc: Vec<char> = t.chars().collect();
        let sub: String = tc.iter().skip(base as usize).collect();
        if let Some(m) = pre!(TS66).sc(&sub) {
            let col = base + m.end(1) as i64;
            if (col - cmax).abs() <= 1 {
                ok += 1;
            }
            continue;
        }
        if dw(strip(&t)) <= 60 && k + 1 < n && ind[k + 1] > base {
            ok += 1;
        }
    }
    if (ok as f64) < 0.7 * starts.len() as f64 {
        return None;
    }
    let mut out = vec![];
    for (q, &k) in starts.iter().enumerate() {
        out.push((k, if q + 1 < starts.len() { starts[q + 1] } else { n }));
    }
    Some(out)
}
fn unwrap_groups(els: Vec<El>) -> Vec<El> {
    let els = terms_apart(els);
    let mut words1: Vec<usize> = vec![];
    let mut widths: Vec<usize> = vec![];
    for e in &els {
        if let El::Pg(v) = e {
            if v.len() >= 2 && !v.iter().all(|x| kv_re(strip(x))) {
                for ln in &v[..v.len() - 1] {
                    widths.push(dw(strip(ln)));
                }
                words1.extend(v[1..].iter().map(|x| first_word(strip(x))));
            }
        }
    }
    let mut wrapped = false;
    let mut w = 0usize;
    if !widths.is_empty() {
        let mut sw = widths.clone();
        sw.sort();
        w = sw[std::cmp::min(sw.len() - 1, (0.95 * sw.len() as f64) as usize)];
        let near = widths.iter().filter(|x| **x as f64 >= 0.8 * w as f64).count();
        words1.sort_unstable();
        wrapped = w >= 20 && near as f64 >= 0.55 * widths.len() as f64 && words1[words1.len() / 2] <= 20;
    }
    let maxw = els.iter().filter_map(|e| if let El::Pg(v) = e { Some(v) } else { None }).flat_map(|v| v.iter()).map(|x| dw(strip(x))).max().unwrap_or(0);
    let groups: Vec<Vec<&str>> = els
        .iter()
        .filter_map(|e| if let El::Pg(v) = e { Some(v) } else { None })
        .filter(|v| v.iter().map(|x| indent_of(x)).collect::<BTreeSet<i64>>().len() == 1)
        .map(|v| v.iter().map(|x| strip(x)).collect())
        .collect();
    let (ww, share) = wrap_width(&groups);
    drop(groups);
    if w < 50 && (share < 0.7 || widths.len() < 6) {
        wrapped = false;
    }
    let mut out = vec![];
    for e in els {
        let v = match e {
            El::Pg(v) => v,
            o => {
                out.push(o);
                continue;
            }
        };
        let ind: Vec<i64> = v.iter().map(|x| indent_of(x)).collect();
        let ls: Vec<String> = v.iter().map(|x| strip(x).to_string()).collect();
        if let Some(ent) = hanging_entries(&v, &ind) {
            for (a, b) in ent {
                out.push(El::P(glue(&ls[a..b])));
            }
            continue;
        }
        if ls.len() >= 3 {
            let base = *ind.iter().min().unwrap();
            let starts: Vec<usize> = (1..ls.len()).filter(|k| ind[*k] >= base + 2 && ind[*k] > ind[*k - 1]).collect();
            if starts.len() >= 2 || (starts.len() == 1 && ind[0] >= base + 2) {
                let mut cut = vec![0usize];
                cut.extend(starts.iter().copied());
                for q in 0..cut.len() {
                    let (a, b) = (cut[q], if q + 1 < cut.len() { cut[q + 1] } else { ls.len() });
                    out.push(El::P(glue(&ls[a..b])));
                }
                continue;
            }
        }
        if ls.len() >= 2 && aligned_terms(&v) {
            for x in &ls {
                out.push(El::P(x.clone()));
            }
            continue;
        }
        if ls.len() >= 2 && ls.iter().all(|x| pre!(TS67).m(x)) && !ls[..ls.len() - 1].iter().all(|x| dw(x) as f64 >= 0.8 * w as f64) {
            for x in &ls {
                out.push(El::P(x.clone()));
            }
            continue;
        }
        let code = ls.iter().filter(|x| code_signs(x) == 2 && !prose_like(x)).count() as f64 >= f64::max(2.0, 0.5 * ls.len() as f64);
        if !wrapped
            && !code
            && (fits_wrap(&ls)
                || (ls.len() == 2 && two_line_wrap(&ls, maxw))
                || flows(&ls)
                || ww > 0
                    && ls.len() > 1
                    && ls.iter().zip(ls.iter().skip(1)).all(|(a, b)| tight(a, b, ww))
                    && (ls.len() > 2
                        || !sentence_like(&ls[0]) && !lastin(&ls[0], ":") && first_char(&ls[1]).map_or(false, isalnum) && !first_char(&ls[1]).map_or(false, isupper)))
        {
            out.push(El::P(glue(&ls)));
            continue;
        }
        if !wrapped || ls.len() == 1 {
            if ls.len() == 1 || wrapped {
                out.push(El::P(glue(&ls)));
            } else {
                for x in &ls {
                    out.push(El::P(x.clone()));
                }
            }
            continue;
        }
        let mut cur = vec![ls[0].clone()];
        for k in 1..ls.len() {
            if goes_on(&ls[k - 1], &ls[k], w, ww) {
                cur.push(ls[k].clone());
            } else {
                out.push(El::P(glue(&cur)));
                cur = vec![ls[k].clone()];
            }
        }
        out.push(El::P(glue(&cur)));
    }
    out
}
pub fn squash(t: &str) -> String {
    strip(&pre!(TS68).sub(" ", t)).to_string()
}
fn body_like(e: &El) -> bool {
    match e {
        El::Pg(v) => {
            if v.len() >= 2 && v.iter().all(|x| kv_re(strip(x))) {
                return true;
            }
            if v.len() == 1 && sentence_like(&v[0]) && !lastin(rstrip(&v[0]), ";,") && (nwords(&v[0]) >= 5 || v[0].chars().filter(|c| letter_cjk(*c)).count() >= 12) {
                return true;
            }
            let nw: usize = v.iter().map(|x| nwords(x)).sum();
            nw >= 14 && ((v.len() == 1 && dw(strip(&v[0])) >= 50) || v.iter().map(|x| dw(strip(x))).sum::<usize>() as f64 / v.len() as f64 >= 28.0)
        }
        El::Li(..) | El::Q(..) | El::Code(..) => true,
        _ => false,
    }
}
fn plain_headings(mut els: Vec<El>) -> Vec<El> {
    let mut chunks: Vec<Vec<usize>> = vec![];
    let mut cur: Vec<usize> = vec![];
    for (k, e) in els.iter().enumerate() {
        match e {
            El::Blank => continue,
            El::EndChunk => {
                if !cur.is_empty() {
                    chunks.push(std::mem::take(&mut cur));
                }
                cur = vec![];
                continue;
            }
            _ => cur.push(k),
        }
    }
    if !cur.is_empty() {
        chunks.push(cur);
    }
    let mut cand: Vec<usize> = vec![];
    let mut _nbody = 0;
    for (ci, ks) in chunks.iter().enumerate() {
        let e0 = &els[ks[0]];
        if body_like(e0) || ks.len() > 1 {
            _nbody += 1;
        }
        let v = match e0 {
            El::Pg(v) if ks.len() == 1 && v.len() == 1 && ci + 1 < chunks.len() => v,
            _ => continue,
        };
        let t = strip(&v[0]);
        if ci == 0 || dw(t) > 60 || nwords(t) > 9 || clen(t) < 2 {
            continue;
        }
        let c0 = first_char(t).unwrap();
        if pre!(TS70).s(t) || !isalnum(c0) || pre!(TS71).s(t) || sentence_like(t) || list_marker(t).is_some() || head_key(t).is_some() || pre!(TS69).m(t) {
            continue;
        }
        if islower(c0) || pre!(TS72).s(t) || pre!(TS73).s(t) || !pre!(TS26).s(t) || pre!(TS74).s(t) || t.contains("  ") || v[0].contains('\t') {
            continue;
        }
        if !body_like(&els[chunks[ci + 1][0]]) || kv_re(t) {
            continue;
        }
        cand.push(ks[0]);
    }
    let nshort = chunks.iter().filter(|ks| ks.len() == 1 && matches!(&els[ks[0]], El::Pg(v) if v.len() == 1 && dw(strip(&v[0])) < 50) && !body_like(&els[ks[0]])).count() as i64 - cand.len() as i64;
    let nmarked = els.iter().filter(|e| matches!(e, El::H(..))).count();
    if cand.len() >= 2 && nshort as f64 <= 0.5 * chunks.len() as f64 && nmarked < 3 {
        for k in cand {
            let t = if let El::Pg(v) = &els[k] { strip(&v[0]).to_string() } else { unreachable!() };
            els[k] = El::H(k1("plain2"), t, "plain2", Some(1));
        }
    }
    els
}
fn key_of(e: &El) -> Option<&Key> {
    if let El::H(k, ..) = e {
        Some(k)
    } else {
        None
    }
}
fn assemble(els: Vec<El>) -> R<String> {
    let mut els = plain_headings(lone_marks(els));
    for e in els.iter_mut() {
        if let El::H(_, t, ..) = e {
            if !t.chars().any(is_w) {
                *e = El::P(std::mem::take(t));
            }
        }
    }
    let mut els = unwrap_groups(els);
    for k in 0..els.len() {
        if matches!(els[k], El::Blank | El::EndChunk) {
            continue;
        }
        if let El::P(t) = &els[k] {
            if k + 2 < els.len() && matches!(els[k + 1], El::EndChunk) && matches!(els[k + 2], El::Blank) {
                let t = t.clone();
                let over = els.iter().filter(|x| matches!(x, El::H(..))).count() >= 2;
                let soft = over && nwords(&t) >= 3 && (t.starts_with('[')) == (t.ends_with(']')) && !t.starts_with('(') && !pre!(X_RX39).m(&t);
                let ends_bad = t.ends_with(':') || t.ends_with('：') || !soft && (t.ends_with(')') || t.ends_with(']'));
                if 2 <= clen(&t)
                    && dw(&t) <= 70
                    && !sentence_like(&t)
                    && !ends_bad
                    && list_marker(&t).is_none()
                    && head_key(&t).is_none()
                    && !pre!(TS75).s(&t)
                    && (!pre!(TS76).m(&t) || over && !pre!(TS52).m(&t) && nwords(&t) >= 4)
                    && !t.contains("http")
                    && !t.contains('@')
                    && els[k + 3..].iter().any(|x| matches!(x, El::Pg(_) | El::P(_) | El::Li(..) | El::Tbl(_) | El::H(..)))
                {
                    els[k] = El::H(k1("plain"), t, "plain", None);
                }
            }
        }
        break;
    }
    let seq_idx: Vec<usize> = (0..els.len()).filter(|k| !matches!(els[*k], El::Blank | El::EndChunk)).collect();
    let mut a = 0;
    while a < seq_idx.len() {
        let mut turned = false;
        if let El::H(key, _, kind, Some(1)) = &els[seq_idx[a]] {
            if *kind == "mark" {
                let key = key.clone();
                let mut b = a;
                while b < seq_idx.len() {
                    match &els[seq_idx[b]] {
                        El::H(k2_, _, _, Some(1)) if *k2_ == key => b += 1,
                        _ => break,
                    }
                }
                if b - a >= 3 {
                    for q in a..b {
                        let t = if let El::H(_, t, ..) = &els[seq_idx[q]] { t.clone() } else { unreachable!() };
                        els[seq_idx[q]] = El::Li(0, "num".into(), String::new(), t, true);
                    }
                    turned = true;
                }
            }
        }
        let _ = turned;
        a += 1;
    }
    let mut k = 0;
    while k < els.len() {
        let cond = if let El::H(key, text, _, _) = &els[k] {
            ["chapter", "part", "book", "appendix", "section", "article"].contains(&key.0.as_str()) && nwords(text) <= 3 && {
                let tail: String = text.chars().skip(5).collect();
                !pre!(TS77).s(&tail)
            }
        } else {
            false
        };
        if cond {
            let mut j = k + 1;
            while j < els.len() && matches!(els[j], El::Blank | El::EndChunk) {
                j += 1;
            }
            if j < els.len() {
                if let El::H(k2_, t2, ..) = &els[j] {
                    if ["caps", "plain", "mk", "centre"].contains(&k2_.0.as_str()) && j - k <= 4 {
                        let t2 = t2.clone();
                        if let El::H(_, t, _, _) = &mut els[k] {
                            *t = format!("{} {}", t, t2);
                        }
                        els.drain(k + 1..j + 1);
                    }
                }
            }
        }
        k += 1;
    }
    for k in 0..els.len() {
        if matches!(els[k], El::Blank | El::EndChunk) {
            continue;
        }
        if let El::H(key, ..) = &els[k] {
            if ["caps", "plain2", "under", "frame", "center"].contains(&key.0.as_str()) {
                let key = key.clone();
                let cnt = els.iter().filter(|x| key_of(x) == Some(&key)).count();
                if cnt >= 3 {
                    if let El::H(kk, ..) = &mut els[k] {
                        *kk = k1("doctitle");
                    }
                }
            }
        }
        break;
    }
    let mut stack: Vec<Key> = vec![];
    let mut levels: HashMap<usize, usize> = HashMap::new();
    for k in 0..els.len() {
        if let El::H(key, ..) = &els[k] {
            if let Some(p) = stack.iter().position(|x| x == key) {
                stack.truncate(p + 1);
            } else {
                stack.push(key.clone());
            }
            levels.insert(k, stack.iter().position(|x| x == key).unwrap() + 1);
        }
    }
    let mut out: Vec<(char, String)> = vec![];
    let mut lst_stack: Vec<i64> = vec![];
    for (k, e) in els.iter().enumerate() {
        if matches!(e, El::Blank | El::EndChunk) {
            continue;
        }
        if let El::Code(lines) = e {
            if !lst_stack.is_empty() && lines.iter().find(|x| !is_blank(x)).map_or(false, |x| indent_of(x) > *lst_stack.last().unwrap()) {
                let pad = "  ".repeat(lst_stack.len());
                let body = code_text(lines).split('\n').map(|x| if x.is_empty() { String::new() } else { format!("{}{}", pad, x) }).collect::<Vec<_>>().join("\n");
                out.push(('l', body));
                continue;
            }
        }
        if !matches!(e, El::Li(..)) {
            lst_stack.clear();
        }
        match e {
            El::H(_, t, ..) => out.push(('h', format!("{} {}", "#".repeat(std::cmp::min(6, levels[&k])), squash(t)))),
            El::P(t) => out.push(('p', {
                let x = squash(t);
                if pre!(X_HASHSTART).m(&x) { format!("\\{}", x) } else { x }
            })),
            El::Code(lines) => out.push(('c', code_text(lines))),
            El::Tbl(rows) => out.push(('t', rows_to_html(rows))),
            El::Q(lines) => {
                let mut paras: Vec<String> = vec![];
                let mut cur: Vec<String> = vec![];
                for ln in lines {
                    let body = strip(&pre!(TS78).sub("", ln)).to_string();
                    if !body.is_empty() {
                        cur.push(body);
                    } else {
                        if !cur.is_empty() {
                            paras.push(glue(&cur));
                        }
                        cur.clear();
                    }
                }
                if !cur.is_empty() {
                    paras.push(glue(&cur));
                }
                for p in paras {
                    out.push(('p', format!("> {}", squash(&p))));
                }
            }
            El::Li(indent, kind, lab, txt, _) => {
                let txt = squash(txt);
                while !lst_stack.is_empty() && *indent < *lst_stack.last().unwrap() {
                    lst_stack.pop();
                }
                if lst_stack.is_empty() || *indent > *lst_stack.last().unwrap() {
                    lst_stack.push(*indent);
                }
                let lv = lst_stack.len() - 1;
                let pad = "  ".repeat(lv);
                let line = if kind == "bullet" {
                    format!("{}- {}", pad, txt)
                } else if kind == "num" || kind == "paren" || kind == "circ" {
                    if lab.is_empty() { format!("{}{}", pad, txt) } else { format!("{}{} {}", pad, lab, txt) }
                } else {
                    format!("{}- {} {}", pad, lab, txt)
                };
                out.push(('l', line));
            }
            _ => bail!("txt-el"),
        }
    }
    let mut md: Vec<(char, String)> = vec![];
    for (kind, s) in out {
        if kind == 'l' && md.last().map_or(false, |x| x.0 == 'l') {
            let l = md.last_mut().unwrap();
            l.1.push('\n');
            l.1.push_str(&s);
        } else {
            md.push((kind, s));
        }
    }
    let joined = md.iter().map(|x| x.1.as_str()).collect::<Vec<_>>().join("\n\n");
    Ok(format!("{}\n", strip(&joined)))
}
fn looks_markup(text: &str) -> bool {
    let h: String = text.chars().take(400).collect();
    let h = h.trim_start_matches(['\u{feff}', ' ', '\t', '\r', '\n']);
    if pre!(TS79).m(h) {
        return true;
    }
    if matches!(first_char(h), Some('{') | Some('[')) && pre!(TS80).m(h) && !pre!(X_BRTITLE).m(h) {
        return true;
    }
    false
}
pub fn txt_to_md(text: &str) -> R<Option<String>> {
    if looks_markup(text) {
        return Ok(Some(String::new()));
    }
    let t2;
    let tx = if text.contains('\x0c') {
        t2 = text.replace('\x0c', "\n");
        &t2
    } else {
        text
    };
    let lines: Vec<String> = tx.split('\n').map(|s| s.to_string()).collect();
    if is_markdown(&lines) {
        return Ok(None);
    }
    Ok(Some(assemble(parse(text)?)?))
}

const TITLE_KEYS: [&str; 9] = ["title", "\u{c81c}\u{baa9}", "\u{4ef6}\u{540d}", "\u{6807}\u{9898}", "\u{6a19}\u{984c}", "\u{984c}\u{540d}", "titel", "titre", "t\u{ed}tulo"];

fn lastin(x: &str, set: &str) -> bool {
    last_char(x).map_or(true, |c| set.contains(c))
}
fn letter_cjk(c: char) -> bool {
    matches!(c, '\u{3040}'..='\u{30ff}' | '\u{3400}'..='\u{9fff}')
}
fn cjk_in(c: char) -> bool {
    matches!(c, '\u{2e80}'..='\u{30ff}' | '\u{3400}'..='\u{9fff}' | '\u{f900}'..='\u{faff}' | '\u{ff01}'..='\u{ff60}')
}
fn str_isupper(t: &str) -> bool {
    let mut cased = false;
    for c in t.chars() {
        if islower(c) {
            return false;
        }
        cased |= isupper(c);
    }
    cased
}
fn expandtabs8(x: &str) -> String {
    if !x.contains('\t') {
        return x.to_string();
    }
    let mut out = String::with_capacity(x.len() + 16);
    let mut col = 0;
    for c in x.chars() {
        if c == '\t' {
            let k = 8 - col % 8;
            out.extend(std::iter::repeat(' ').take(k));
            col += k;
        } else {
            out.push(c);
            col = if c == '\n' || c == '\r' { 0 } else { col + 1 };
        }
    }
    out
}
fn hash_count(x: &str) -> usize {
    if !x.contains('#') {
        return 0;
    }
    pre!(X_HASHES).mc(x).map_or(0, |m| m.end(1) - m.start(1))
}
fn hash_run(lines: &[String], i: usize, most: usize) -> usize {
    let m = hash_count(&lines[i]);
    let mut j = i;
    while m > 0 && j < lines.len() && j - i < most {
        if hash_count(&lines[j]) != m {
            break;
        }
        j += 1;
    }
    j - i
}
type Set = BTreeSet<usize>;
fn centred(lines: &[String]) -> R<(Set, Set, Set)> {
    let none = || Ok((Set::new(), Set::new(), Set::new()));
    let at: Vec<(i64, i64, usize)> = lines.iter().enumerate().filter(|(_, x)| !is_blank(x)).map(|(k, x)| (indent_of(&expandtabs8(x)), dw(strip(x)) as i64, k)).collect();
    let wide: Vec<i64> = at.iter().filter(|x| x.1 >= 40).map(|x| x.0).collect();
    if wide.len() < 3 {
        return none();
    }
    let mut count: HashMap<i64, usize> = HashMap::new();
    for &a in &wide {
        *count.entry(a).or_insert(0) += 1;
    }
    let top = *count.values().max().unwrap();
    let margin = set_order(&wide.iter().map(|&a| (a as u64, a as u64)).collect::<Vec<_>>()).into_iter().map(|a| a as i64).find(|a| count[a] == top).unwrap();
    centred_at(lines, &at, margin)
}
fn set_order(items: &[(u64, u64)]) -> Vec<u64> {
    fn insert(t: &mut [Option<(u64, u64)>], h: u64, k: u64) -> bool {
        let mask = t.len() - 1;
        let mut i = h as usize & mask;
        let mut perturb = h;
        loop {
            let probes = if i + 9 <= mask { 9 } else { 0 };
            for j in i..=i + probes {
                match t[j] {
                    None => {
                        t[j] = Some((h, k));
                        return true;
                    }
                    Some(e) if e.1 == k => return false,
                    _ => {}
                }
            }
            perturb >>= 5;
            i = (i * 5 + 1).wrapping_add(perturb as usize) & mask;
        }
    }
    let mut t: Vec<Option<(u64, u64)>> = vec![None; 8];
    let mut used = 0usize;
    for &(h, k) in items {
        if insert(&mut t, h, k) {
            used += 1;
            if used * 5 >= (t.len() - 1) * 3 {
                let want = if used > 50000 { used * 2 } else { used * 4 };
                let mut size = 8;
                while size <= want {
                    size *= 2;
                }
                let mut nt: Vec<Option<(u64, u64)>> = vec![None; size];
                for e in t.iter().flatten() {
                    insert(&mut nt, e.0, e.1);
                }
                t = nt;
            }
        }
    }
    t.into_iter().flatten().map(|e| e.1).collect()
}
fn half_hash(x: f64) -> u64 {
    let k = x.floor();
    if x == k {
        k as u64
    } else {
        (k as u64 + (1u64 << 60)) % ((1u64 << 61) - 1)
    }
}
fn centred_at(lines: &[String], at: &[(i64, i64, usize)], margin: i64) -> R<(Set, Set, Set)> {
    let none = || Ok((Set::new(), Set::new(), Set::new()));
    let mut ends: Vec<i64> = at.iter().filter(|x| x.0 == margin).map(|x| x.1).collect();
    ends.sort_unstable();
    let width = ends[(0.95 * (ends.len() - 1) as f64) as usize];
    let wf = width as f64;
    let axis: std::collections::BTreeMap<usize, f64> = at
        .iter()
        .filter(|&&(a, w, _)| a - margin >= 6 && w as f64 <= 0.86 * wf && ((a - margin) as f64 + w as f64 / 2.0 - wf / 2.0).abs() <= 0.12 * wf)
        .map(|&(a, w, k)| (k, (a - margin) as f64 + w as f64 / 2.0))
        .collect();
    if width < 50 || axis.is_empty() {
        return none();
    }
    let mut near: Vec<(f64, usize)> = vec![];
    if axis.len() < 2000 {
        let mut vals: Vec<f64> = axis.values().copied().collect();
        let order = set_order(&vals.iter().map(|&x| (half_hash(x), x.to_bits())).collect::<Vec<_>>());
        vals.sort_by(|a, b| a.total_cmp(b));
        for bits in order {
            let c = f64::from_bits(bits);
            let lo = vals.partition_point(|&x| x < c - 2.5);
            let hi = vals.partition_point(|&x| x <= c + 2.5);
            near.push((c, hi - lo));
        }
    } else {
        near.push((wf / 2.0, 9));
    }
    let key = |&(c, n): &(f64, usize)| (n, -(c - wf / 2.0).abs());
    let mut best = near[0];
    for x in &near[1..] {
        let (p, q) = (key(x), key(&best));
        if p.0 > q.0 || p.0 == q.0 && p.1 > q.1 {
            best = *x;
        }
    }
    let (c, n) = best;
    if n < 3 && (c - wf / 2.0).abs() > 0.07 * wf {
        return none();
    }
    centred_axis(lines, at, &axis, c, width)
}
fn centred_axis(lines: &[String], at: &[(i64, i64, usize)], axis: &std::collections::BTreeMap<usize, f64>, c: f64, width: i64) -> R<(Set, Set, Set)> {
    let mut level: std::collections::BTreeMap<i64, (usize, i64, i64)> = Default::default();
    for &(a, w, _) in at {
        let e = level.entry(a).or_insert((0, w, w));
        *e = (e.0 + 1, e.1.min(w), e.2.max(w));
    }
    let level: BTreeSet<i64> = level.into_iter().filter(|(_, v)| v.0 > 3 && v.2 - v.1 > 8).map(|x| x.0).collect();
    let mid: Set = at
        .iter()
        .filter(|&&(a, _, k)| {
            axis.get(&k).map_or(false, |x| (x - c).abs() <= 4.0) && !level.contains(&a) && code_signs(&lines[k]) == 0 && !pre!(X_COMMENT).m(&lines[k]) && !rule_re(&lines[k])
        })
        .map(|x| x.2)
        .collect();
    let order: Vec<usize> = at.iter().map(|x| x.2).collect();
    let low = |k: usize| lower(strip(&lines[k]));
    let mut times: HashMap<String, usize> = HashMap::new();
    for &k in &mid {
        *times.entry(low(k)).or_insert(0) += 1;
    }
    let body = order.iter().position(|k| !mid.contains(k)).unwrap_or(0);
    let other: Set = mid.iter().copied().filter(|&k| times[&low(k)] > 1 || pre!(X_CAPTION).m(strip(&lines[k]))).collect();
    let look = |t: &str| {
        if head_key(t).is_some() {
            "num"
        } else if str_isupper(t) {
            "caps"
        } else {
            ""
        }
    };
    let (mut alone, mut over): (Vec<usize>, Vec<i64>) = (vec![], vec![]);
    let nl = lines.len();
    for (n, &k) in order.iter().enumerate().take(order.len().saturating_sub(1)) {
        let t = strip(&lines[k]);
        if (n as i64) < 1.max(body as i64 - 1)
            || !mid.contains(&k)
            || !is_blank(&lines[(k + nl - 1) % nl])
            || !is_blank(&lines[k + 1])
            || !first_char(t).map_or(false, isalnum)
            || first_char(t).map_or(false, islower)
            || !pre!(X_TWOLETTERS).s(t)
            || sentence_like(t)
            || matches!(last_char(t), Some(',') | Some(';') | Some(':') | Some('\u{ff1a}'))
            || other.contains(&k)
            || t.contains('@')
            || t.contains("://")
            || mid.contains(&order[n + 1]) && (n < body || !caps_heading(t))
        {
            continue;
        }
        alone.push(k);
        if !mid.contains(&order[n + 1]) {
            over.push(at[n + 1].1);
        }
    }
    if !alone.is_empty() && alone[0] == order[(body + order.len() - 1) % order.len()] && body > 0 {
        let kinds: BTreeSet<&str> = alone.iter().map(|&k| look(strip(&lines[k]))).collect();
        if look(strip(&lines[alone[0]])).is_empty() || kinds.len() > 1 {
            alone.remove(0);
            if !over.is_empty() {
                over.remove(0);
            }
        }
    }
    let t = if over.len() > 1 || !over.is_empty() && over[0] as f64 >= 0.55 * width as f64 { alone.into_iter().collect() } else { Set::new() };
    Ok((mid, t, other))
}
fn proc_centred(ch: &[String], els: &mut Vec<El>, first: bool, title: bool) {
    let mut rows: Vec<String> = vec![];
    for x in ch {
        let x = strip(x).to_string();
        let join = !rows.is_empty()
            && (first_char(&x).map_or(false, islower) && !pre!(X_NEUTRAL).m(&x)
                || pre!(X_UNDONE).s(rows.last().unwrap())
                || rows.len() == 1 && (first || title) && str_isupper(&rows[0]) && str_isupper(&x) && !pre!(X_DIGIT).s(&x));
        if join {
            let a = rows.pop().unwrap();
            rows.push(glue(&[a, x]));
        } else {
            rows.push(x);
        }
    }
    let mut from = 0;
    if first || title {
        let t = &rows[0];
        if pre!(X_TWOLETTERS).s(t) && !sentence_like(t) && dw(t) <= 160 && !t.contains('@') && !t.contains("://") {
            els.push(El::H(k1(if first { "doctitle" } else { "centre" }), t.clone(), if first { "title" } else { "caps" }, Some(2)));
            from = 1;
        }
    }
    els.extend(rows.into_iter().skip(from).map(El::P));
    els.push(El::EndChunk);
}

fn drawing(ch: &[String]) -> Option<(usize, usize)> {
    if ch.len() > 500 {
        return None;
    }
    let branch = |x: &str| x.chars().any(|c| matches!(c, '\u{251c}' | '\u{2514}' | '\u{2570}' | '+' | '|' | '`' | '\\')) && pre!(X_BRANCH).m(x);
    let t: Vec<usize> = (0..ch.len()).filter(|&k| branch(&ch[k])).collect();
    if t.len() >= 2 && t.len() as f64 >= 0.6 * (t[t.len() - 1] - t[0] + 1) as f64 {
        let k = t[0];
        let root = k > 0 && (nwords(&ch[k - 1]) == 1 || !sentence_like(&ch[k - 1]) && !lastin(rstrip(&ch[k - 1]), ":"));
        return Some((k - root as usize, t[t.len() - 1] + 1));
    }
    let boxy = |x: &str| x.chars().any(|c| matches!(c, '+' | '\u{250c}' | '\u{256d}' | '\u{2554}')) && pre!(X_BOXES).s(x);
    if ch.iter().any(|x| boxy(x)) {
        return Some((0, ch.len()));
    }
    let links: Vec<usize> = (0..ch.len()).filter(|&k| pre!(X_LINKS).m(&ch[k]) && !rule_re(&ch[k])).collect();
    if links.len() >= 2 && links.len() as f64 >= (if ch.iter().any(|x| pre!(X_ARROW).s(x)) { 0.1 } else { 0.2 }) * ch.len() as f64 {
        for (k, x) in ch.iter().enumerate() {
            let got = (if grid_sep(x) { try_grid(ch, k) } else { None })
                .or_else(|| if pre!(X_BOX_TOP_RE).m(x) { try_box(ch, k) } else { None })
                .or_else(|| if x.contains('|') { try_pipe(ch, k) } else { None });
            if let Some(g) = got {
                return if links.iter().any(|&i| i >= g.1) { Some((0, ch.len())) } else { None };
            }
        }
        return Some((0, ch.len()));
    }
    None
}

fn neutral(x: &str) -> std::borrow::Cow<'_, str> {
    if x.contains('`') || x.contains("://") || x.contains("www.") || x.contains('@') {
        std::borrow::Cow::Owned(pre!(X_NEUTRAL).sub("x", x))
    } else {
        std::borrow::Cow::Borrowed(x)
    }
}
fn formal(x: &str) -> bool {
    if !x.contains(['[', ']', '(', ')', '{', '}', '<', '>', '\'', '"']) {
        return false;
    }
    let y = pre!(X_BOX).sub(" ", x);
    let w: Vec<&str> = words(&y).collect();
    let n = w.iter().filter(|y| pre!(X_SIGNS).f(y)).count();
    n >= 2 && n as f64 >= 0.3 * w.len() as f64
}
pub fn code_signs(x: &str) -> i32 {
    let x = neutral(x);
    if pre!(X_STRONG).s(&x) {
        2
    } else if pre!(X_OPTION).s(&x) || pre!(X_WEAK).s(&x) || formal(&x) {
        1
    } else {
        0
    }
}
fn prose_like(x: &str) -> bool {
    let cut = if x.contains('#') || x.contains("//") || x.contains("--") || x.contains(';') { pre!(X_TRAILCOMMENT).sub("", x) } else { x.to_string() };
    let w: Vec<&str> = words(&cut).collect();
    if x.chars().filter(|c| letter_cjk(*c)).count() >= 12 {
        return true;
    }
    if w.len() < 3 {
        return false;
    }
    let plain = w.iter().filter(|y| pre!(X_PLAIN).f(y)).count();
    let (n, p) = (w.len(), plain as f64);
    let end = last_char(rstrip(x));
    if n >= 6 && p >= (if code_signs(x) == 2 { 0.85 } else { 0.65 }) * n as f64 {
        return true;
    }
    if n == plain && end.map_or(true, |c| ";,".contains(c)) {
        return true;
    }
    n >= 4 && p >= 0.6 * n as f64 && end.map_or(true, |c| ".!?".contains(c)) && first_char(w[0]).map_or(true, |c| c.to_uppercase().eq(std::iter::once(c)))
}
fn data_like(body: &[&str]) -> bool {
    body.len() >= 3 && body.iter().all(|x| pre!(X_KVDATA).m(x)) && body.iter().zip(body.iter().skip(1)).any(|(x, y)| pre!(X_KVOPEN).m(x) && indent_of(y) > indent_of(x))
}
fn is_code(body: &[&str], inside: bool) -> bool {
    if data_like(body) {
        return true;
    }
    let star = body.iter().any(|x| x.contains("/*"));
    let body: Vec<&str> = body.iter().copied().filter(|x| !pre!(X_COMMENT).m(x) && !(star && pre!(X_STARCONT).m(x))).collect();
    let n = body.len();
    if n == 0 {
        return false;
    }
    let sg: Vec<i32> = body.iter().map(|x| code_signs(x)).collect();
    let strong = sg.iter().filter(|&&x| x == 2).count() as f64;
    if body.iter().filter(|x| prose_like(x)).count() as f64 > 0.2 * n as f64 || body.iter().filter(|x| list_marker(x).is_some()).count() as f64 > 0.5 * n as f64 {
        return false;
    }
    if (sg.iter().filter(|&&x| x > 0).count() as f64) < 0.5 * n as f64 && !(sg.iter().any(|&k| k > 0) && sg.iter().zip(body.iter()).all(|(&k, x)| k > 0 || pre!(X_COMMAND).f(x))) {
        return false;
    }
    if n == 1 {
        return strong == 1.0 || !inside && pre!(X_OPTION).s(&neutral(body[0]));
    }
    if strong < 0.5 * n as f64 && (inside || body.iter().filter(|x| pre!(X_RX43).s(strip(x))).count() as f64 >= 0.6 * n as f64) {
        return false;
    }
    true
}
fn code_chunk(ch: &[String]) -> bool {
    if ch.len() > 1 && ch.iter().filter(|x| formal(x)).count() as f64 >= 0.5 * ch.len() as f64 && !ch.iter().any(|x| prose_like(x) || list_marker(x).is_some()) {
        return true;
    }
    let all: Vec<&str> = ch.iter().map(|x| x.as_str()).collect();
    let body: Vec<&str> = all.iter().copied().filter(|x| !pre!(X_COMMENT).m(x)).collect();
    let sg: Vec<i32> = body.iter().map(|x| code_signs(x)).collect();
    if body.len() == 1 && ch.len() > 1 {
        return sg[0] > 0 && is_code(&all, false);
    }
    body.len() > 1 && sg.iter().all(|&x| x > 0) && is_code(&all, true) && (body.len() < ch.len() || sg.iter().filter(|&&x| x == 2).count() as f64 >= 0.7 * body.len() as f64)
}
fn stamp_form(x: &str) -> Option<String> {
    let head70: String = x.chars().take(70).collect();
    let m = pre!(X_CLOCK_AT).sc(&head70)?;
    if m.start(0) > 60 {
        return None;
    }
    let pre_: String = x.chars().take(m.start(0)).collect();
    let h = pre!(X_STAMPNAME).sub("[a]", lstrip(&pre_));
    let h = pre!(X_DIGITRUN).sub("0", &h);
    let h = pre!(X_WORDRUN).sub("a", &h);
    if clen(&h) <= 26 && pre!(X_STAMPHEAD).m(&h) && (!h.starts_with('a') || h.contains('0')) {
        Some(format!("{}0:0", h))
    } else {
        None
    }
}
fn stamped_lines(lines: &[String]) -> Set {
    let mut forms: HashMap<String, Vec<usize>> = HashMap::new();
    for (k, x) in lines.iter().enumerate() {
        if x.contains(':') {
            if let Some(f) = stamp_form(x) {
                forms.entry(f).or_default().push(k);
            }
        }
    }
    forms
        .into_values()
        .filter(|ks| ks.len() >= 3 && (ks.iter().filter(|&&k| pre!(X_STAMPROW).s(&lines[k])).count() as f64) < 0.5 * ks.len() as f64)
        .flatten()
        .collect()
}
fn proc_log(ch: &[String], at: &Set, els: &mut Vec<El>, docw: usize) -> R<()> {
    let mut k = 0;
    while k < ch.len() {
        let mut j = k;
        while j < ch.len() && !at.contains(&j) {
            j += 1;
        }
        if j > k {
            proc_chunk(&ch[k..j], els, false, docw)?;
            els.pop();
        }
        if j < ch.len() {
            els.push(El::P(strip(&ch[j]).to_string()));
        }
        k = j + 1;
    }
    els.push(El::EndChunk);
    Ok(())
}
fn fence_of(x: &str) -> Option<(usize, bool)> {
    if !x.contains("```") {
        return None;
    }
    pre!(X_FENCE_RE).mc(x).map(|m| (m.end(1) - m.start(1), m.end(2) > m.start(2)))
}
fn fence_pairs(lines: &[String]) -> std::collections::BTreeMap<usize, usize> {
    let mut out = std::collections::BTreeMap::new();
    let mut start: Option<usize> = None;
    let mut key: Option<(usize, String)> = None;
    for (k, x) in lines.iter().enumerate() {
        if start.is_none() && x.contains("-----") {
            if let Some(m) = pre!(X_ARMOR).mc(x) {
                if m.gs(1) == "BEGIN" {
                    key = Some((k, m.gs(2)));
                } else if key.as_ref().map_or(false, |q| q.1 == m.gs(2)) {
                    out.insert(key.take().unwrap().0, k);
                }
            }
        }
        if let Some((len, lang)) = fence_of(x) {
            if len >= 4 && !lang && k > 0 && !is_blank(&lines[k - 1]) && (k == 1 || is_blank(&lines[k - 2])) {
                let w = dw(strip(&lines[k - 1]));
                if 3 < w && w <= len {
                    continue;
                }
            }
            match start {
                None => start = Some(k),
                Some(_) if lang => start = Some(k),
                Some(s) => {
                    if len >= fence_of(&lines[s]).map_or(usize::MAX, |f| f.0) {
                        out.insert(s, k);
                        start = None;
                    }
                }
            }
        }
    }
    out
}
fn code_end(lines: &[String], i: usize, inside: bool, stop: &Set) -> usize {
    let ind = indent_of(&lines[i]);
    if ind < 2 || list_marker(&lines[i]).is_some() && code_signs(&lines[i]) < 2 {
        return 0;
    }
    let mut k = i;
    while k > 0 && is_blank(&lines[k - 1]) {
        k -= 1;
    }
    if k == 0 {
        return 0;
    }
    let above = indent_of(&lines[k - 1]);
    if ind < above + 2 {
        return 0;
    }
    let (mut j, mut end) = (i, i);
    while j < lines.len() && (is_blank(&lines[j]) || indent_of(&lines[j]) > above) && fence_of(&lines[j]).is_none() && !stop.contains(&j) {
        j += 1;
        if !is_blank(&lines[j - 1]) {
            end = j;
        }
    }
    let body: Vec<&str> = lines[i..end].iter().filter(|x| !is_blank(x)).map(|x| x.as_str()).collect();
    if is_code(&body, inside && !rstrip(&lines[i - 1]).ends_with(':')) {
        end
    } else {
        0
    }
}
fn code_text(lines: &[String]) -> String {
    let blank = |c: char| c == ' ' || c == '\t';
    let (lang, body): (String, Vec<String>) = match pre!(X_FENCE_RE).mc(&lines[0]) {
        Some(m) => {
            let own = clen(&lines[0]) - clen(lstrip(&lines[0]));
            let inner = if lines.len() >= 2 { &lines[1..lines.len() - 1] } else { &lines[0..0] };
            let cut = |x: &String| {
                let k = x.chars().take(own).take_while(|&c| blank(c)).count();
                x[k..].to_string()
            };
            (m.gs(2), inner.iter().map(cut).collect())
        }
        None => {
            let lead: Vec<Vec<char>> = lines.iter().filter(|x| !is_blank(x)).map(|x| x.chars().take_while(|&c| blank(c)).collect()).collect();
            let shortest = lead.iter().map(|x| x.len()).min().unwrap_or(0);
            let mut k = 0;
            while k < shortest && lead.iter().all(|x| x[k] == lead[0][k]) {
                k += 1;
            }
            (String::new(), lines.iter().map(|x| x.chars().skip(k).collect()).collect())
        }
    };
    let mut ticks = 3;
    for x in &body {
        if let Some(m) = pre!(X_TICKS).mc(x) {
            ticks = ticks.max(m.end(1) - m.start(1) + 1);
        }
    }
    let f = "`".repeat(ticks);
    let mut out = vec![format!("{}{}", f, lang)];
    out.extend(body.iter().map(|x| rstrip(x).to_string()));
    out.push(f);
    out.join("\n")
}
fn note_header(ch: &[String]) -> bool {
    ch.iter().all(|x| kv_re(strip(x))) && ch.iter().filter(|x| TITLE_KEYS.contains(&lower(strip(x.split([':', '\u{ff1a}']).next().unwrap())).as_str())).count() == 1
}

fn first_word(x: &str) -> usize {
    let w = x.split(' ').next().unwrap();
    if first_char(w).map_or(false, cjk_in) && clen(w) > 3 {
        2
    } else {
        dw(w)
    }
}
fn wrap_width(groups: &[Vec<&str>]) -> (usize, f64) {
    let mut pairs: Vec<(usize, usize)> = vec![];
    for g in groups {
        for (a, b) in g.iter().zip(g.iter().skip(1)) {
            let f = first_word(b);
            if f <= 20 {
                pairs.push((dw(a), dw(a) + f.max(1)));
            }
        }
    }
    if pairs.len() < 3 {
        return (0, 0.0);
    }
    let mut ends: std::collections::BTreeMap<usize, i64> = Default::default();
    for &(a, b) in &pairs {
        *ends.entry(a).or_insert(0) += 1;
        *ends.entry(b + 1).or_insert(0) -= 1;
    }
    let (mut best, mut width, mut run) = (0i64, 0usize, 0i64);
    for (&x, &d) in &ends {
        run += d;
        if run > best && x >= 30 {
            best = run;
            width = x;
        }
    }
    let long: Vec<&Vec<&str>> = groups.iter().filter(|g| g.len() >= 3).collect();
    let whole: Vec<usize> = long.iter().filter(|g| g.iter().zip(g.iter().skip(1)).all(|(a, b)| tight(a, b, width))).map(|g| g.len()).collect();
    let n = pairs.len() as f64;
    let ok = (whole.len() >= 2 || whole.iter().max().map_or(false, |&m| m >= 4)) && whole.len() as f64 >= 0.3 * long.len() as f64 && best as f64 >= 0.3 * n;
    (if ok { width } else { 0 }, best as f64 / n)
}
fn mid_sentence(a: &str, b: &str) -> bool {
    if sentence_like(a) && !lastin(a, ",;") {
        return false;
    }
    first_char(b).map_or(false, islower) && !pre!(X_NEUTRAL).m(b)
        || last_char(a) == Some(',')
        || pre!(X_RX72).s(a)
        || pre!(X_RX73).s(a)
        || dw(a) >= 60 && first_char(b).map_or(false, |c| c > '\u{2e80}')
}
fn goes_on(a: &str, b: &str, w: usize, ww: usize) -> bool {
    let room = (if ww > 0 { ww } else { w }) as i64 - dw(a) as i64 - 1 - first_word(b) as i64;
    let x: Vec<&str> = words(a).collect();
    let y: Vec<&str> = words(b).collect();
    if x.len() > 2 && y.len() >= 2 && x[..2] == y[..2] && (room >= 0 || !str_islower(x[0]) || !pre!(X_PLAIN).f(x[1]))
        || x.len() > 3 && x.iter().zip(y.iter()).filter(|(p, q)| p == q).count() as f64 >= 0.5 * x.len().max(y.len()) as f64
    {
        return false;
    }
    let code: Vec<bool> = [a, b].iter().map(|t| code_signs(t) == 2 && !prose_like(t)).collect();
    if code[0] && code[1]
        || (code[0] || code[1]) && room >= 0
        || !(a.chars().any(is_w) && b.chars().any(is_w))
        || pre!(X_COMMENT).m(a) && pre!(X_COMMENT).m(b)
        || y.len() == 1 && lastin(a, ":\u{ff1a}") && pre!(X_NEUTRAL).m(b)
    {
        return false;
    }
    let (end, mid) = (sentence_like(a) && !lastin(a, ",;"), mid_sentence(a, b));
    if room >= 0
        && (pre!(X_ENTRY).m(b)
            || !(mid && (first_char(b).map_or(false, islower) || last_char(a) == Some(','))) && pre!(X_RX67).m(b)
            || pre!(X_RX67).m(a) && pre!(X_RX67).m(b) && last_char(a) != Some(','))
    {
        return false;
    }
    if room < 0 || mid {
        return dw(a) as f64 >= (if mid { 0.5 } else { 0.6 }) * w as f64;
    }
    let new = first_char(b).map_or(false, isupper) && !(y.first().map_or(false, |t| clen(t) > 1 && str_isupper(t)));
    dw(a) as f64 >= 0.6 * w as f64 && !(new && room as f64 > (if end { 0.25 } else { 0.12 }) * w as f64)
}
fn str_islower(t: &str) -> bool {
    let mut cased = false;
    for c in t.chars() {
        if isupper(c) {
            return false;
        }
        cased |= islower(c);
    }
    cased
}
fn carried(a: &str, b: &str, w: usize) -> bool {
    let (a, b) = (strip(a), strip(b));
    pre!(X_RX26).s(b)
        && head_key(b).is_none()
        && goes_on(a, b, w, 0)
        && (!sentence_like(a) || lastin(a, ",;"))
        && (!first_char(b).map_or(false, isupper) || last_char(a) == Some(',') || pre!(X_RX72).s(a) || pre!(X_RX73).s(a) || prose_like(a))
}
fn flows(ls: &[String]) -> bool {
    if ls.len() < 2 {
        return false;
    }
    let w: Vec<usize> = ls.iter().map(|x| dw(x)).collect();
    let mx = *w.iter().max().unwrap();
    if (*w[..w.len() - 1].iter().min().unwrap() as f64) < f64::max(40.0, 0.6 * mx as f64)
        || (ls.iter().filter(|x| pre!(X_STOPMARK).s(x)).count() as f64) < ls.len() as f64 / 3.0
        || ls[..ls.len() - 1].iter().any(|x| nwords(x) < 5 && x.chars().filter(|c| letter_cjk(*c)).count() < 12)
    {
        return false;
    }
    let pairs: Vec<(&String, &String)> = ls.iter().zip(ls.iter().skip(1)).collect();
    pairs.iter().filter(|(a, b)| mid_sentence(a, b)).count() as f64 >= 0.5 * pairs.len() as f64 && pairs.iter().all(|(a, b)| goes_on(a, b, mx, 0))
}
fn tight(a: &str, b: &str, w: usize) -> bool {
    let (d, f) = (dw(a), first_word(b));
    d <= w && w < d + 1 + f && (f <= 20 || d as f64 >= 0.6 * w as f64)
}
fn terms_apart(els: Vec<El>) -> Vec<El> {
    let mut out = vec![];
    for e in els {
        if let El::Pg(v) = &e {
            if v.len() >= 3 && code_signs(&v[0]) < 2 {
                let ind: Vec<i64> = v.iter().map(|x| indent_of(x)).collect();
                if ind[1..].iter().all(|&x| x == ind[1]) && ind[1] >= ind[0] + 2 {
                    let far = v[1..].iter().map(|x| dw(rstrip(x))).max().unwrap() as i64 - ind[0];
                    if (dw(strip(&v[0])) + 1 + first_word(strip(&v[1]))) as f64 <= 0.8 * far as f64 {
                        out.push(El::Pg(v[..1].to_vec()));
                        out.push(El::Pg(v[1..].to_vec()));
                        continue;
                    }
                }
            }
        }
        out.push(e);
    }
    out
}
fn glue<S: AsRef<str>>(lines: &[S]) -> String {
    let lines: Vec<&str> = lines.iter().map(|x| strip(x.as_ref())).collect();
    let (mut cjk, mut all, mut spaces) = (0usize, 0usize, 0usize);
    for x in &lines {
        for c in x.chars() {
            all += 1;
            cjk += cjk_in(c) as usize;
            spaces += (c == ' ') as usize;
        }
    }
    let dense = 2 * cjk > all && spaces * 25 < all;
    let mut out = String::new();
    for x in lines {
        let space = !out.is_empty()
            && !x.is_empty()
            && !(dense && {
                let (p, q) = (last_char(&out).unwrap(), first_char(x).unwrap());
                cjk_in(q) || cjk_in(p) || "0123456789.,".contains(p) && isdigit(q)
            });
        if space {
            out.push(' ');
        }
        out.push_str(x);
    }
    out
}
fn lone_marks(mut els: Vec<El>) -> Vec<El> {
    let ks: Vec<usize> = (0..els.len()).filter(|&k| !matches!(els[k], El::Blank | El::EndChunk)).collect();
    let mut seen: std::collections::BTreeMap<(String, String, i64), Vec<(usize, String, bool, bool)>> = Default::default();
    for (a, &k) in ks.iter().enumerate() {
        let (key, t, alone) = match &els[k] {
            El::Pg(v) if v.len() == 1 => match head_key(&v[0]) {
                Some((h, _)) if h.0 == "mk" => ((h.0, h.1, -1i64), strip(&v[0]).to_string(), true),
                _ => continue,
            },
            El::Li(ind, kind, lab, txt, alone) if kind == "num" || kind == "bullet" && "\u{25a1}\u{25cb}\u{25c7}\u{25e6}\u{3147}\u{2610}\u{25ab}".contains(lab.as_str()) => {
                ((kind.clone(), if kind == "bullet" { lab.clone() } else { String::new() }, *ind), format!("{} {}", lab, txt), *alone)
            }
            _ => continue,
        };
        let body = match ks.get(a + 1).map(|&j| &els[j]) {
            Some(El::Pg(_)) | Some(El::Tbl(_)) | Some(El::Code(_)) | Some(El::Q(_)) => true,
            Some(El::Li(ind, kind, lab, ..)) => (kind.as_str(), if kind == "bullet" { lab.as_str() } else { "" }, *ind) != (key.0.as_str(), key.1.as_str(), key.2),
            _ => false,
        };
        let short = dw(&t) <= 60 && (matches!(last_char(&t), Some('?') | Some('\u{ff1f}')) || !sentence_like(&t) || key.0 == "mk");
        seen.entry(key).or_default().push((k, t, alone && body, short));
    }
    for (key, xs) in seen {
        let good: Vec<&(usize, String, bool, bool)> = xs.iter().filter(|x| x.2 && x.3).collect();
        if good.len() >= 2 && good.len() as f64 >= 0.75 * xs.len() as f64 && (key.0 != "num" || good.iter().any(|x| matches!(last_char(&x.1), Some('?') | Some('\u{ff1f}')))) {
            for (k, t, over, _) in &xs {
                if *over && dw(t) <= 76 {
                    let hk = if key.0 == "num" { k2("dec", "1") } else { k2("mk", &t.chars().take(1).collect::<String>()) };
                    els[*k] = El::H(hk, t.clone(), "mark", Some(2));
                }
            }
        }
    }
    els
}

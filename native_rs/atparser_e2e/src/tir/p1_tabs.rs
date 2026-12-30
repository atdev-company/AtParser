// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use super::api::*;
use super::fam_tables as T;
use super::ir::*;
use super::sym::*;
use crate::e2e_ppt::px::{clen, Rx};
use crate::util::{is_space, strip, Bail, R};

macro_rules! rx {
    ($p:expr) => {
        crate::rxp!($p, 0)
    };
}

fn seq(ir: &Ir, v: Option<&Val>) -> R<Vec<Val>> {
    Ok(match v {
        None | Some(Val::None) => vec![],
        Some(Val::List(l)) => ir.list(*l).clone(),
        Some(Val::Tuple(t)) => t.as_ref().clone(),
        _ => return bail("sequence type"),
    })
}
fn num(v: Option<&Val>, d: f64) -> R<f64> {
    Ok(match v {
        None => d,
        Some(Val::Int(i)) => *i as f64,
        Some(Val::Float(f)) => *f,
        Some(Val::Bool(b)) => (*b as i64) as f64,
        _ => return bail("number type"),
    })
}
fn tabs_of(ir: &Ir, b: NId) -> R<Option<NId>> {
    match ir.get(b, sym("tabs")) {
        Some(Val::Node(n)) => Ok(Some(*n)),
        Some(v) if ir.truthy(v) => bail("tabs type"),
        _ => Ok(None),
    }
}
fn lead_of(ir: &Ir, t: NId) -> R<i64> {
    Ok(match ir.get(t, sym("lead")) {
        None | Some(Val::None) => 0,
        Some(Val::Int(i)) => *i,
        Some(Val::Bool(b)) => *b as i64,
        _ => return bail("tabs lead"),
    })
}
fn cells(ir: &Ir, b: NId) -> R<Vec<String>> {
    let cols = T::cols_or_empty(ir, b)?;
    if let Some(t) = tabs_of(ir, b)? {
        if lead_of(ir, t)? != 0 {
            let mut out = vec![String::new()];
            if cols.is_empty() {
                out.push(ir.str_or(b, TEXT, "")?.to_string());
            } else {
                out.extend(cols);
            }
            return Ok(out);
        }
    }
    Ok(cols)
}
fn narrow(c: char) -> u64 {
    const T: [(u64, &str); 13] = [(222, "ijl'|"), (278, " .,:;!/\\fIt[]\u{a0}"), (333, "()-r`\u{2018}\u{2019}\u{201c}\u{201d}"), (500, "ckvxyzJ\u{2013}"), (584, "+<=>~"), (611, "FTZ"), (667, "ABEKPSVXY&"),
        (722, "CDHNRUw"), (778, "GOQ"), (833, "mM"), (889, "%"), (944, "W"), (1000, "\u{2014}\u{2026}")];
    if c == '@' {
        return 1015;
    }
    T.iter().find(|(_, s)| s.contains(c)).map_or(556, |x| x.0)
}
fn width(text: &str, size: f64, bold: bool) -> f64 {
    let em: u64 = text.chars().map(|c| if crate::e2e::mail::pystr::eaw_wf(c) { 1000 } else { narrow(c) }).sum();
    em as f64 * size / 1000.0 * if bold { 1.06 } else { 1.0 }
}
fn places(ir: &Ir, b: NId) -> R<Option<Vec<f64>>> {
    let tabs = tabs_of(ir, b)?;
    let mut cs = cells(ir, b)?;
    let Some(tabs) = tabs else { return Ok(None) };
    if cs.len() < 2 || cs[1..].iter().any(|c| c.contains('\n')) {
        return Ok(None);
    }
    let mut gaps = vec![];
    let lead = lead_of(ir, tabs)?;
    if lead != 0 {
        gaps.push(lead);
    }
    for g in seq(ir, ir.get(tabs, sym("gaps")))? {
        match g {
            Val::Int(i) => gaps.push(i),
            _ => return bail("tabs gap"),
        }
    }
    if gaps.len() != cs.len() - 1 {
        return Ok(None);
    }
    if gaps.iter().any(|&g| !(1..=1000).contains(&g)) {
        return bail("tabs gap count");
    }
    cs[0] = cs[0].rsplit('\n').next().unwrap_or("").to_string();
    let face = match ir.get(tabs, sym("face")) {
        Some(Val::Str(s)) => super::ext_f2b::py_lower(s)?,
        Some(v) if ir.truthy(v) => return bail("tabs face"),
        _ => String::new(),
    };
    let factors: [f64; 3] = if ["arial", "helvetica", "liberation sans", "arimo"].iter().any(|n| face.contains(n)) {
        [0.98, 1.0, 1.02]
    } else if ["times", "liberation serif", "tinos"].iter().any(|n| face.contains(n)) {
        [0.86, 0.9, 0.93]
    } else {
        [0.87, 1.0, 1.07]
    };
    let (mut size, mut bold) = (12.0, false);
    if let Some(Val::Node(st)) = ir.get(b, STYLE) {
        if let Some(v) = ir.get(*st, SIZE) {
            if ir.truthy(v) {
                size = num(Some(v), 12.0)?;
            }
        }
        bold = ir.gtruthy(*st, BOLD);
    }
    let start = num(ir.get(tabs, sym("start")), 0.0)?;
    let mut stops = vec![];
    for s in seq(ir, ir.get(tabs, sym("stops")))? {
        let p = seq(ir, Some(&s))?;
        let [at, Val::Str(kind)] = &p[..] else { return bail("tab stop") };
        stops.push((num(Some(at), 0.0)?, kind.clone()));
    }
    let every = match ir.get(tabs, sym("every")) {
        Some(v) if ir.truthy(v) => num(Some(v), 36.0)?,
        _ => 36.0,
    };
    let mut found: Vec<Vec<f64>> = vec![];
    for f in factors {
        let mut x = start;
        let mut out = vec![];
        for (k, cell) in cs.iter().enumerate() {
            let w = f * width(cell, size, bold);
            if k == 0 {
                x += w;
                continue;
            }
            let mut kind = "l";
            for _ in 0..gaps[k - 1] {
                if let Some((at, kd)) = stops.iter().find(|(at, _)| *at > x + 0.1) {
                    x = *at;
                    kind = if &**kd == "l" { "l" } else if &**kd == "c" { "c" } else { "r" };
                } else {
                    let q = x / every + 0.01;
                    if !q.is_finite() || q.abs() > 1e9 {
                        return bail("tab position");
                    }
                    x = (q.trunc() as i64 + 1) as f64 * every;
                    kind = "l";
                }
            }
            let r: f64 = format!("{:.1}", x).parse().map_err(|_| Bail("tab round".into()))?;
            out.push(r);
            x += if kind == "l" { w } else if kind == "c" { w / 2.0 } else { 0.0 };
        }
        if !found.contains(&out) {
            found.push(out);
        }
    }
    Ok(if found.len() == 1 { found.pop() } else { None })
}
fn columns(ir: &Ir, blocks: &[NId]) -> R<Option<Vec<f64>>> {
    let mut cnt: Vec<(Vec<f64>, usize)> = vec![];
    for &b in blocks {
        if let Some(p) = places(ir, b)? {
            if !p.is_empty() {
                match cnt.iter_mut().find(|x| x.0 == p) {
                    Some(x) => x.1 += 1,
                    None => cnt.push((p, 1)),
                }
            }
        }
    }
    let mut best: Option<(Vec<f64>, usize)> = None;
    for x in cnt {
        if best.as_ref().map_or(true, |b| x.1 > b.1) {
            best = Some(x);
        }
    }
    Ok(best.map(|b| b.0))
}
fn row(ir: &Ir, b: NId, cols: Option<Vec<f64>>) -> R<Option<Vec<String>>> {
    let here = places(ir, b)?;
    let (Some(here), Some(cols)) = (here, cols) else { return Ok(None) };
    if here.is_empty() || cols.is_empty() {
        return Ok(None);
    }
    let cs = cells(ir, b)?;
    let mut out = vec![String::new(); cols.len() + 1];
    out[0] = cs[0].clone();
    let mut last: i64 = -1;
    for (x, text) in here.iter().zip(cs[1..].iter()) {
        let Some(at) = cols.iter().position(|y| (x - y).abs() <= 2.0) else { return Ok(None) };
        if at as i64 <= last {
            return Ok(None);
        }
        out[at + 1] = text.clone();
        last = at as i64;
    }
    Ok(Some(out))
}
pub fn tab_kinds(rows: &[Vec<String>]) -> R<Vec<&'static str>> {
    let mut out = vec![];
    for j in 0..rows.first().map_or(0, |r| r.len()) {
        let mut cnt: Vec<(&'static str, usize)> = vec![];
        for r in rows {
            if j < r.len() && !strip(&r[j]).is_empty() {
                let k = T::tab_cell(&r[j])?;
                match cnt.iter_mut().find(|x| x.0 == k) {
                    Some(x) => x.1 += 1,
                    None => cnt.push((k, 1)),
                }
            }
        }
        let mut best = ("", 0);
        for x in cnt {
            if x.1 > best.1 {
                best = x;
            }
        }
        out.push(best.0);
    }
    Ok(out)
}
pub fn tab_fit(ir: &Ir, b: NId, full: &[NId], head: bool) -> R<Option<Vec<String>>> {
    let cs = T::cols_or_empty(ir, b)?;
    let Some(&f0) = full.first() else { return bail("tab_fit without rows") };
    let n = T::cols_of(ir, f0)?.len();
    if cs.len() == n + 1 {
        let note = |c: &str| {
            let t = strip(c);
            (1..=3).contains(&clen(t)) && t.chars().all(|c| matches!(c, '*' | '\u{2020}' | '\u{2021}'))
        };
        let at: Vec<usize> = (1..cs.len()).filter(|&k| note(&cs[k])).collect();
        if at.len() != 1 {
            return Ok(None);
        }
        let k = at[0];
        let mut out = cs[..k - 1].to_vec();
        out.push(format!("{} {}", cs[k - 1].trim_end_matches(is_space), strip(&cs[k])));
        out.extend_from_slice(&cs[k + 1..]);
        return Ok(Some(out));
    }
    let r = if cs.len() < n || head && cs.len() == n { row(ir, b, columns(ir, full)?)? } else { None };
    let Some(r) = r else { return Ok(None) };
    if r.len() != n {
        return Ok(None);
    }
    if head && cs.len() >= 2 {
        let mut prose = false;
        for x in &r {
            prose = prose || T::tab_cell(x)? == "prose";
        }
        if !prose {
            return Ok(Some(r));
        }
    }
    let mut frows = vec![];
    for &x in full {
        frows.push(T::cols_of(ir, x)?);
    }
    let kinds = tab_kinds(&frows)?;
    let near = &frows[frows.len() - 1];
    for ((x, k), y) in r.iter().zip(kinds.iter()).zip(near.iter()) {
        if !strip(x).is_empty() {
            let c = T::tab_cell(x)?;
            if c != *k && c != T::tab_cell(y)? {
                return Ok(None);
            }
        }
    }
    Ok(Some(r))
}
pub fn tab_item(ir: &Ir, b: NId) -> R<bool> {
    let c = T::cols_or_empty(ir, b)?;
    if c.len() != 2 || !rx!(r"\(?(?:\d{1,3}(?:\.\d{1,4})*|[A-Za-z]|[ivxlcIVXLC]{1,6})[.)]|\d{1,3}(?:\.\d{1,4})+").full(strip(&c[0]))? {
        return Ok(false);
    }
    Ok(matches!(T::tab_cell(&c[1])?, "short" | "prose"))
}
pub fn toc_styled(ir: &Ir, b: NId) -> R<bool> {
    let Some(Val::Node(p)) = ir.get(b, sym("pinfo")) else { return Ok(false) };
    for k in ["style_name", "pstyle"] {
        match ir.get(*p, sym(k)) {
            Some(Val::Str(s)) => {
                if super::rx::is_match(super::rx::Rx(super::rxdata::headtree::PATS, super::rxdata::headtree::TOC_STYLE), strip(s))? {
                    return Ok(true);
                }
            }
            Some(v) if ir.truthy(v) => return bail("style name type"),
            _ => {}
        }
    }
    Ok(false)
}
pub fn tab_contents(cx: &mut Cx, t: NId) -> R<Option<LId>> {
    let ir = &cx.ir;
    if !matches!(ir.get(t, KIND), Some(Val::Str(k)) if &**k == "tabs") {
        return Ok(None);
    }
    let cellrows = T::rows_nodes(ir, &T::rows_lists(ir, t)?)?;
    let mut rows: Vec<Vec<String>> = vec![];
    for r in &cellrows {
        let mut cs = vec![];
        for &c in r {
            cs.push((ir.req_int(c, C)?, c));
        }
        cs.sort_by_key(|x| x.0);
        let mut out = vec![];
        for (_, c) in cs {
            let mut tx = vec![];
            for k in ir.nodes_of(ir.req_list(c, KIDS)?)? {
                tx.push(ir.str_or(k, TEXT, "")?.to_string());
            }
            out.push(strip(&tx.join(" ")).to_string());
        }
        rows.push(out);
    }
    if rows.len() < 4 || !rows.iter().all(|r| (2..=3).contains(&r.len())) {
        return Ok(None);
    }
    let digits = rx!(r"\d{1,3}");
    let mut pages: Vec<i64> = vec![];
    for r in &rows {
        let last = &r[r.len() - 1];
        if digits.full(last)? {
            pages.push(crate::util::py_int(last)?.ok_or_else(|| Bail("int()".into()))?);
        }
    }
    if pages.len() < 3 || pages.windows(2).any(|w| w[0] > w[1]) || pages[0] == pages[pages.len() - 1] || rows[0][rows[0].len() - 1].is_empty() {
        return Ok(None);
    }
    for (i, r) in rows.iter().enumerate() {
        let last = &r[r.len() - 1];
        if !last.is_empty() && !rx!(r"\d{1,3}|[ivxl]{1,6}").full(last)?
            || last.is_empty() && !r[0].is_empty() && i != rows.len() - 1
            || rx!(r"[^\W\d_]").count(&r[..r.len() - 1].join(" "))? < 3
            || r.len() == 3 && !r[0].is_empty() && !r[1].is_empty() && !crate::rxp!(r"(?i)(?:[^\W\d_]{2,12}\s+)?(?:\d{1,3}(?:\.\d{1,3})*|[a-z]\d{0,2}|[ivxl]{1,6})[.):]?", 0).full(&r[0])?
        {
            return Ok(None);
        }
    }
    let page = cx.ir.get(t, PAGE).cloned();
    let mut out = vec![];
    for (r, cs) in rows.iter().zip(cellrows.iter()) {
        let mut first = None;
        'f: for &c in cs {
            for k in cx.ir.nodes_of(cx.ir.req_list(c, KIDS)?)? {
                if !strip(cx.ir.str_or(k, TEXT, "")?).is_empty() {
                    first = Some(k);
                    break 'f;
                }
            }
        }
        let Some(k) = first else { return bail("StopIteration") };
        let n = cx.ir.dict_copy(k);
        let joined: Vec<&str> = r.iter().filter(|x| !x.is_empty()).map(|x| x.as_str()).collect();
        cx.ir.set(n, TEXT, vstr(&joined.join(" ")));
        cx.ir.set(n, sym("toc_line"), Val::Bool(true));
        cx.ir.set(n, sym("_toctab"), Val::Bool(true));
        match &page {
            Some(Val::None) | None => {}
            Some(p) => cx.ir.set(n, PAGE, p.clone()),
        }
        out.push(Val::Node(n));
    }
    Ok(Some(cx.ir.new_list(out)))
}

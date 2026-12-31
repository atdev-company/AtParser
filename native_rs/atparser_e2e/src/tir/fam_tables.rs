// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use super::api::*;
use super::p1_tabs as P1;
use super::ir::*;
use super::rx::{self, Rx};
use super::rxdata::structure as S;
use super::sym::*;
use super::F;
use crate::util::{is_space, py_int, strip, Bail, R};
use std::collections::HashMap;
use std::rc::Rc;

pub(super) fn srx(i: usize) -> Rx {
    Rx(S::PATS, i)
}
const HWPX_ROW_GUARD: usize = 8;

pub(super) fn role_is(ir: &Ir, n: NId, s: &str) -> bool {
    match ir.get(n, ROLE) {
        None => s == "paragraph",
        Some(Val::Str(x)) => &**x == s,
        _ => false,
    }
}
pub(super) fn bv_of(ir: &Ir, c: NId) -> R<Option<Rc<Vec<Val>>>> {
    match ir.get(c, BV) {
        None | Some(Val::None) => Ok(None),
        Some(Val::Tuple(t)) => Ok(Some(t.clone())),
        _ => bail("bv type"),
    }
}
pub(super) fn bvi(bv: &Rc<Vec<Val>>, i: usize) -> R<&Val> {
    bv.get(i).ok_or_else(|| Bail("bv index".into()))
}
pub(super) fn need_bv(ir: &Ir, c: NId) -> R<Rc<Vec<Val>>> {
    bv_of(ir, c)?.ok_or_else(|| Bail("bv None".into()))
}
pub(super) fn kids_list(ir: &Ir, c: NId) -> R<LId> {
    ir.req_list(c, KIDS)
}
pub(super) fn kid_nodes(ir: &Ir, c: NId) -> R<Vec<NId>> {
    let l = kids_list(ir, c)?;
    ir.nodes_of(l)
}
pub(super) fn kid_vals(ir: &Ir, c: NId) -> R<Vec<Val>> {
    match ir.get(c, KIDS) {
        None => Ok(vec![]),
        Some(Val::List(l)) => Ok(ir.list(*l).clone()),
        _ => bail("kids type"),
    }
}
pub(super) fn text_len(ir: &Ir, k: NId) -> R<usize> {
    Ok(clen(ir.str_or(k, TEXT, "")?))
}
pub(super) fn style_get(ir: &Ir, k: NId, key: Sym) -> R<Option<Val>> {
    match ir.get(k, STYLE) {
        None | Some(Val::None) => Ok(None),
        Some(Val::Node(s)) => Ok(ir.get(*s, key).cloned()),
        Some(v) => {
            if ir.truthy(v) {
                bail("style type")
            } else {
                Ok(None)
            }
        }
    }
}
pub(super) fn style_key(ir: &Ir, s: NId) -> R<(f64, bool)> {
    let sz = match ir.get(s, SIZE) {
        None => 0.0,
        Some(v) => numf(v)?,
    };
    Ok((sz, ir.gtruthy(s, BOLD)))
}
pub(super) fn key_gt(a: (f64, bool), b: (f64, bool)) -> bool {
    a.0 > b.0 || (a.0 == b.0 && (a.1 as u8) > (b.1 as u8))
}
pub(super) fn pick_style(ir: &Ir, sts: &[NId], want_max: bool) -> R<NId> {
    let mut best = sts[0];
    let mut bk = style_key(ir, best)?;
    for &s in &sts[1..] {
        let k = style_key(ir, s)?;
        let better = if want_max { key_gt(k, bk) } else { key_gt(bk, k) };
        if better {
            best = s;
            bk = k;
        }
    }
    Ok(best)
}
pub(super) fn join_strs(v: &[&str], sep: &str) -> String {
    v.join(sep)
}
pub(super) fn ws_collapse(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut in_ws = false;
    for ch in s.chars() {
        if is_space(ch) {
            if !in_ws {
                out.push(' ');
            }
            in_ws = true;
        } else {
            in_ws = false;
            out.push(ch);
        }
    }
    out
}
pub(super) fn nonws_len(s: &str) -> usize {
    s.chars().filter(|c| !is_space(*c)).count()
}
pub(super) fn sorted_by_c(ir: &Ir, row: &[Val]) -> R<Vec<NId>> {
    let mut v = Vec::with_capacity(row.len());
    for c in row {
        let n = node(c)?;
        v.push((ir.req_int(n, C)?, n));
    }
    v.sort_by_key(|x| x.0);
    Ok(v.into_iter().map(|x| x.1).collect())
}
pub(super) fn rows_lists(ir: &Ir, t: NId) -> R<Vec<LId>> {
    let rows = ir.req_list(t, ROWS)?;
    let mut out = vec![];
    for r in ir.list(rows) {
        out.push(list_id(r)?);
    }
    Ok(out)
}
pub(super) fn ncols_or(ir: &Ir, t: NId, cells: &[NId], cs_get: bool) -> R<i64> {
    match ir.get(t, NCOLS) {
        Some(Val::Int(i)) if *i != 0 => return Ok(*i),
        None | Some(Val::None) | Some(Val::Int(_)) => {}
        _ => return bail("ncols type"),
    }
    let mut best: Option<i64> = None;
    for &c in cells {
        let cs = if cs_get { ir.int_or(c, CS, 1)? } else { ir.req_int(c, CS)? };
        let v = ir.req_int(c, C)? + cs;
        best = Some(match best {
            Some(b) if b >= v => b,
            _ => v,
        });
    }
    best.ok_or_else(|| Bail("max() empty".into()))
}

pub(super) fn kid_refs(ir: &Ir, c: NId) -> R<&[Val]> {
    match ir.get(c, KIDS) {
        None => Ok(&[]),
        Some(Val::List(l)) => Ok(ir.list(*l)),
        _ => bail("kids type"),
    }
}
pub fn has_content(ir: &Ir, cell: NId) -> R<bool> {
    for k in kid_refs(ir, cell)? {
        let kn = node(k)?;
        if t_eq(ir, k, "p")? && !strip(ir.str_or(kn, TEXT, "")?).is_empty() && !matches!(ir.get(kn, ROLE), Some(Val::Str(r)) if &**r == "comment") {
            return Ok(true);
        }
        if t_in(ir, k, &["table", "figure", "eq"])? {
            return Ok(true);
        }
        if t_eq(ir, k, "box")? && has_content(ir, kn)? {
            return Ok(true);
        }
    }
    Ok(false)
}
pub(super) fn cell_join(ir: &Ir, c: NId) -> R<String> {
    let mut parts: Vec<String> = vec![];
    for k in kid_vals(ir, c)? {
        if t_eq(ir, &k, "p")? {
            parts.push(ir.str_or(node(&k)?, TEXT, "")?.to_string());
        }
    }
    Ok(parts.join(" "))
}
pub fn cell_text(ir: &Ir, c: NId) -> R<String> {
    Ok(head(&cell_join(ir, c)?, 40).to_string())
}
pub fn cell_full(ir: &Ir, c: NId) -> R<String> {
    Ok(head(&cell_join(ir, c)?, 300).to_string())
}
pub(super) fn fig_only(ir: &Ir, c: NId) -> R<bool> {
    match ir.get(c, KIDS) {
        None | Some(Val::None) => return Ok(true),
        Some(v) if !ir.truthy(v) => return Ok(true),
        _ => {}
    }
    for k in kid_vals(ir, c)? {
        if !t_eq(ir, &k, "figure")? {
            return Ok(false);
        }
    }
    Ok(true)
}
pub(super) fn fire_cells(ir: &Ir, cells: &[NId]) -> R<()> {
    for &c in cells {
        cell_text(ir, c)?;
    }
    Ok(())
}

pub(super) fn hex_rgb(s: &str) -> R<Option<(u32, u32, u32)>> {
    let m = rx::fullmatch(srx(163), strip(s))?;
    Ok(m.map(|m| {
        let g = m.group(1).unwrap();
        let h = |i: usize| u32::from_str_radix(&g[i..i + 2], 16).unwrap();
        (h(0), h(2), h(4))
    }))
}
pub(super) fn shade_str(ir: &Ir, n: NId, k: Sym) -> R<String> {
    match ir.get(n, k) {
        None | Some(Val::None) => Ok(String::new()),
        Some(Val::Str(s)) => Ok(s.to_string()),
        Some(v) => {
            if ir.truthy(v) {
                bail("shade type")
            } else {
                Ok(String::new())
            }
        }
    }
}
pub(super) fn fill_lum(shade: &str) -> R<Option<f64>> {
    let Some((r, g, b)) = hex_rgb(shade)? else { return Ok(None) };
    let lin = |c: u32| {
        let x = c as f64 / 255.0;
        if x <= 0.04045 {
            x / 12.92
        } else {
            ((x + 0.055) / 1.055).powf(2.4)
        }
    };
    let v = [lin(r), lin(g), lin(b)];
    Ok(Some(0.2126 * v[0] + 0.7152 * v[1] + 0.0722 * v[2]))
}
pub(super) fn luma601(hexc: &str) -> R<Option<f64>> {
    let Some((r, g, b)) = hex_rgb(hexc)? else { return Ok(None) };
    Ok(Some((0.299 * r as f64 + 0.587 * g as f64 + 0.114 * b as f64) / 255.0))
}
pub(super) fn band_visible(ir: &Ir, cell: NId, k: NId) -> R<bool> {
    let Some(y) = luma601(&shade_str(ir, cell, SHADE)?)? else { return Ok(true) };
    if y < 0.86 {
        return Ok(true);
    }
    let col = match style_get(ir, k, COLOR)? {
        None | Some(Val::None) => String::new(),
        Some(Val::Str(s)) => s.to_string(),
        Some(v) => {
            if ir.truthy(&v) {
                return bail("color type");
            }
            String::new()
        }
    };
    let tc = luma601(&col)?;
    Ok(matches!(tc, Some(t) if t > 0.9) && y < 0.97)
}
pub(super) fn banner_bold(cx: &mut Cx, cell: NId, k: NId) -> R<bool> {
    if let Some(v) = style_get(&cx.ir, k, BOLD)? {
        if cx.ir.truthy(&v) {
            return Ok(true);
        }
    }
    if cx.hc.on("tabdark")? {
        let lum = fill_lum(&shade_str(&cx.ir, cell, SHADE)?)?;
        return Ok(matches!(lum, Some(l) if l < 0.25));
    }
    Ok(false)
}

pub(super) fn tab_cell(c: &str) -> R<&'static str> {
    let c = strip(c);
    if c.is_empty() {
        return Ok("empty");
    }
    if rx::is_full(srx(64), c)? {
        return Ok("fill");
    }
    if clen(c) <= 2 && rx::is_full(srx(65), c)? {
        return Ok("mark");
    }
    if rx::is_search(srx(66), c)? {
        return Ok("link");
    }
    if rx::is_full(srx(67), c)? {
        return Ok("num");
    }
    let cs = format!("{} ", c);
    if (rx::is_match(srx(S::ENUM_RE), &cs)? && clen(c) <= 5) || rx::is_full(srx(68), c)? {
        return Ok("enum");
    }
    Ok(if crate::util::split_ws_count(c) >= 8 { "prose" } else { "short" })
}
pub(super) fn py_sum_f64(xs: &[f64]) -> f64 {
    if xs.is_empty() {
        return 0.0;
    }
    let mut f = 0.0 + xs[0];
    let mut c = 0.0f64;
    for &x in &xs[1..] {
        let t = f + x;
        if f.abs() >= x.abs() {
            c += (f - t) + x;
        } else {
            c += (x - t) + f;
        }
        f = t;
    }
    if c != 0.0 && c.is_finite() {
        f += c;
    }
    f
}
#[derive(Default, Clone, Copy)]
pub struct Why {
    pub list: bool,
    pub toc: bool,
    pub empty_col: bool,
    pub prose: bool,
    pub keyvalue: bool,
    pub special: bool,
}
pub fn tab_score(rows: &[Vec<String>]) -> R<(f64, Why)> {
    if rows.is_empty() {
        return bail("empty rows");
    }
    let n = rows[0].len();
    if n == 0 {
        return bail("ZeroDivision");
    }
    let cols: Vec<Vec<&str>> = (0..n).map(|j| rows.iter().map(|r| if j < r.len() { r[j].as_str() } else { "" }).collect()).collect();
    let mut types: Vec<Vec<&'static str>> = Vec::with_capacity(n);
    for col in &cols {
        let mut t = Vec::with_capacity(col.len());
        for x in col {
            t.push(tab_cell(x)?);
        }
        types.push(t);
    }
    let uni = |t: &Vec<&'static str>| -> f64 {
        let t: Vec<&str> = t.iter().copied().filter(|x| *x != "fill" && *x != "empty").collect();
        if t.is_empty() {
            return 1.0;
        }
        let mut mx = 0usize;
        for k in &t {
            let c = t.iter().filter(|x| *x == k).count();
            if c > mx {
                mx = c;
            }
        }
        mx as f64 / t.len() as f64
    };
    let mut why = Why::default();
    let us: Vec<f64> = types.iter().map(|t| uni(t)).collect();
    let mut s = py_sum_f64(&us) / n as f64;
    s += if rows.len() >= 3 { 0.4 } else { -0.4 };
    let mut all_list = true;
    for (t, c) in types[0].iter().zip(cols[0].iter()) {
        let ok = *t == "enum" || {
            let cc = if c.is_empty() { "-" } else { c };
            (rx::is_match(srx(S::BULLET_RE), cc)? && clen(c) <= 2) || rx::is_match(srx(S::MARK_ONLY), c)?
        };
        if !ok {
            all_list = false;
            break;
        }
    }
    if all_list {
        s -= 2.0;
        why.list = true;
    }
    let last = &types[types.len() - 1];
    if last.iter().all(|t| *t == "num" || *t == "empty") && last.iter().any(|t| *t == "num") && types[..types.len() - 1].iter().any(|col| col.iter().any(|t| *t == "short" || *t == "prose")) {
        s -= 2.0;
        why.toc = true;
    }
    if types.iter().any(|col| col.iter().all(|t| *t == "empty")) {
        s -= 1.5;
        why.empty_col = true;
    }
    if types.iter().any(|col| col.iter().filter(|t| **t == "prose").count() as f64 >= 0.5 * col.len() as f64) {
        s -= 1.0;
        why.prose = true;
    }
    let mut allc = 0usize;
    let mut kvn = 0usize;
    for col in &cols {
        for c in col {
            if !strip(c).is_empty() {
                allc += 1;
                if rx::is_match(srx(69), c)? {
                    kvn += 1;
                }
            }
        }
    }
    if allc > 0 && kvn as f64 >= 0.5 * allc as f64 {
        s -= 1.0;
        why.keyvalue = true;
    }
    if types.iter().any(|col| col.iter().any(|t| *t == "link" || *t == "fill")) {
        s += 0.5;
        why.special = true;
    }
    Ok((s, why))
}

pub(super) fn cols_of(ir: &Ir, b: NId) -> R<Vec<String>> {
    let l = ir.req_list(b, COLS)?;
    let mut out = vec![];
    for v in ir.list(l) {
        match v {
            Val::Str(s) => out.push(s.to_string()),
            _ => return bail("cols elem"),
        }
    }
    Ok(out)
}
pub(super) fn cols_or_empty(ir: &Ir, b: NId) -> R<Vec<String>> {
    match ir.get(b, COLS) {
        None | Some(Val::None) => Ok(vec![]),
        Some(Val::List(l)) => {
            let mut out = vec![];
            for v in ir.list(*l) {
                match v {
                    Val::Str(s) => out.push(s.to_string()),
                    _ => return bail("cols elem"),
                }
            }
            Ok(out)
        }
        Some(v) => {
            if ir.truthy(v) {
                bail("cols type")
            } else {
                Ok(vec![])
            }
        }
    }
}
pub(super) fn style_or_new(ir: &mut Ir, b: NId) -> R<Val> {
    match ir.get(b, STYLE) {
        None | Some(Val::None) => Ok(Val::Node(ir.new_node(vec![]))),
        Some(Val::Node(s)) => {
            let s = *s;
            if ir.len(s) == 0 {
                Ok(Val::Node(ir.new_node(vec![])))
            } else {
                Ok(Val::Node(s))
            }
        }
        Some(v) => {
            if ir.truthy(v) {
                bail("style type")
            } else {
                Ok(Val::Node(ir.new_node(vec![])))
            }
        }
    }
}
pub(super) fn new_p(ir: &mut Ir, text: &str, style: Val) -> NId {
    ir.new_node(vec![(T, vstr("p")), (TEXT, vstr(text)), (ROLE, vstr("paragraph")), (STYLE, style)])
}
pub fn tab_tables(cx: &mut Cx, blocks: LId) -> R<LId> {
    let bl: Vec<Val> = cx.ir.list(blocks).clone();
    let mut out: Vec<Val> = vec![];
    let mut i = 0usize;
    let word = cx.hc.fmt_in(&["docx", "doc", "rtf", "odt", "hwp", "hwpx"]);
    let tabenum = word && cx.hc.on("tabenum")?;
    let tabshort = word && cx.hc.on("tabshort")?;
    let tocst = word && cx.hc.on("tocstyle")?;
    let mut known: Vec<Option<Vec<&'static str>>> = vec![];
    while i < bl.len() {
        let bv = &bl[i];
        let b = node(bv)?;
        if t_eq(&cx.ir, bv, "p")? {
            let cols0 = match cx.ir.get(b, COLS) {
                None | Some(Val::None) => None,
                Some(_) => Some(cols_or_empty(&cx.ir, b)?),
            };
            if let Some(cols) = cols0 {
                if !cols.is_empty() && cols.len() >= 2 && role_is(&cx.ir, b, "paragraph") && !(tabenum && P1::tab_item(&cx.ir, b)?) && !(tocst && P1::toc_styled(&cx.ir, b)?) {
                    let n = cols.len();
                    let mut j = i;
                    let mut idx: Vec<usize> = vec![];
                    let mut fills: Vec<(usize, Vec<NId>)> = vec![];
                    let mut made: HashMap<usize, Vec<String>> = HashMap::new();
                    while j < bl.len() && t_eq(&cx.ir, &bl[j], "p")? {
                        let bj = node(&bl[j])?;
                        if tabenum && P1::tab_item(&cx.ir, bj)? || tocst && P1::toc_styled(&cx.ir, bj)? {
                            break;
                        }
                        let cj = cols_or_empty(&cx.ir, bj)?;
                        if cj.len() == n {
                            idx.push(j);
                        } else if !idx.is_empty() && cj.is_empty() && rx::is_match(srx(S::FILL_LINE), cx.ir.str_or(bj, TEXT, "")?)? && role_is(&cx.ir, bj, "paragraph") {
                            let key = idx.len() - 1;
                            match fills.iter_mut().find(|f| f.0 == key) {
                                Some(f) => f.1.push(bj),
                                None => fills.push((key, vec![bj])),
                            }
                        } else if tabshort && !idx.is_empty() && (cj.len() >= 2 || matches!(cx.ir.get(bj, sym("tabs")), Some(Val::Node(t)) if cx.ir.gtruthy(*t, sym("lead")))) && role_is(&cx.ir, bj, "paragraph") {
                            let mut full = vec![];
                            for &k in &idx {
                                if !made.contains_key(&k) {
                                    full.push(node(&bl[k])?);
                                }
                            }
                            match P1::tab_fit(&cx.ir, bj, &full, false)? {
                                Some(r) => {
                                    made.insert(j, r);
                                    idx.push(j);
                                }
                                None => break,
                            }
                        } else {
                            break;
                        }
                        j += 1;
                    }
                    let mut rows_: Vec<Vec<String>> = vec![];
                    for &k in &idx {
                        let ck = match made.get(&k) {
                            Some(c) => c.clone(),
                            None => cols_of(&cx.ir, node(&bl[k])?)?,
                        };
                        let first = ck[0].trim_end_matches('\n');
                        let last = first.rsplit('\n').next().unwrap_or("");
                        let mut r = vec![strip(last).to_string()];
                        r.extend(ck[1..].iter().cloned());
                        rows_.push(r);
                    }
                    let (mut sc, why) = if idx.len() >= 2 { tab_score(&rows_)? } else { (0.0, Why::default()) };
                    if why.toc {
                        sc = if idx.len() >= 3 { 1.0 } else { sc };
                    }
                    let kinds = if tabshort && idx.len() >= 2 { Some(P1::tab_kinds(&rows_)?) } else { None };
                    if sc < 1.0 && n >= 3 && kinds.as_ref().map_or(false, |k| !k.is_empty()) && known.contains(&kinds) {
                        sc = 1.0;
                    }
                    if sc >= 1.0 {
                        known.push(kinds);
                        if tabshort {
                            let mut own = vec![];
                            for &k in &idx {
                                if !made.contains_key(&k) {
                                    own.push(node(&bl[k])?);
                                }
                            }
                            while i > 0 && !out.is_empty() {
                                let last = node(&out[out.len() - 1])?;
                                if last != node(&bl[i - 1])? || !t_eq(&cx.ir, &out[out.len() - 1], "p")? || !role_is(&cx.ir, last, "paragraph") {
                                    break;
                                }
                                let Some(fit) = P1::tab_fit(&cx.ir, last, &own, true)? else { break };
                                i -= 1;
                                out.pop();
                                made.insert(i, fit);
                                idx.insert(0, i);
                                for f in fills.iter_mut() {
                                    f.0 += 1;
                                }
                            }
                        }
                        let mut rows: Vec<Val> = vec![];
                        let mut cell_ids: Vec<Vec<NId>> = vec![];
                        for (r, &k) in idx.iter().enumerate() {
                            let bk = node(&bl[k])?;
                            let ck = match made.get(&k) {
                                Some(c) => c.clone(),
                                None => cols_of(&cx.ir, bk)?,
                            };
                            let mut row = vec![];
                            for (c, x) in ck.iter().enumerate() {
                                let kids = if !x.is_empty() {
                                    let st = style_or_new(&mut cx.ir, bk)?;
                                    let p = new_p(&mut cx.ir, x, st);
                                    vec![Val::Node(p)]
                                } else {
                                    vec![]
                                };
                                let kl = cx.ir.new_list(kids);
                                let cell = cx.ir.new_node(vec![(R, Val::Int(r as i64)), (C, Val::Int(c as i64)), (RS, Val::Int(1)), (CS, Val::Int(1)), (HEADER, Val::Bool(false)), (KIDS, Val::List(kl))]);
                                row.push(cell);
                            }
                            cell_ids.push(row.clone());
                            let rl = cx.ir.node_list(&row);
                            rows.push(Val::List(rl));
                        }
                        for (r, fl) in fills.iter() {
                            let last = *cell_ids[*r].last().ok_or_else(|| Bail("empty row".into()))?;
                            let kl = kids_list(&cx.ir, last)?;
                            let mut add = vec![];
                            for &f in fl {
                                let text = cx.ir.req_str(f, TEXT)?.to_string();
                                let st = style_or_new(&mut cx.ir, f)?;
                                add.push(Val::Node(new_p(&mut cx.ir, &text, st)));
                            }
                            cx.ir.list_extend(kl, add);
                        }
                        let rl = cx.ir.new_list(rows);
                        let page = cx.ir.get(b, PAGE).cloned().unwrap_or(Val::None);
                        let tb = cx.ir.new_node(vec![(T, vstr("table")), (ROWS, Val::List(rl)), (NCOLS, Val::Int(n as i64)), (KIND, vstr("tabs")), (PAGE, page)]);
                        out.push(Val::Node(tb));
                        i = j;
                        continue;
                    }
                }
            }
        }
        if t_eq(&cx.ir, bv, "box")? {
            let kl = cx.ir.req_list(b, KIDS)?;
            let nk = tab_tables(cx, kl)?;
            cx.ir.set(b, KIDS, Val::List(nk));
        }
        out.push(bv.clone());
        i += 1;
    }
    Ok(cx.ir.new_list(out))
}

pub(super) fn join_cells(ir: &mut Ir, cells: &[NId]) -> R<LId> {
    let mut all_ok = true;
    for &c in cells {
        let kl = ir.req_list(c, KIDS)?;
        if ir.list(kl).len() > 1 {
            all_ok = false;
            break;
        }
        let mut ok = true;
        for k in ir.list(kl) {
            if !t_eq(ir, k, "p")? {
                ok = false;
                break;
            }
        }
        if !ok {
            all_ok = false;
            break;
        }
    }
    if all_ok {
        let mut parts: Vec<NId> = vec![];
        for &c in cells {
            let kl = ir.req_list(c, KIDS)?;
            if let Some(f) = ir.list(kl).first() {
                let fnode = node(f)?;
                if !strip(ir.str_or(fnode, TEXT, "")?).is_empty() {
                    parts.push(fnode);
                }
            }
        }
        if parts.is_empty() {
            return Ok(ir.new_list(vec![]));
        }
        let mut notes: Vec<NId> = vec![];
        for &p in &parts[1..] {
            if rx::is_match(srx(S::NOTE_RE), ir.req_str(p, TEXT)?)? {
                notes.push(p);
            }
        }
        let mut kept: Vec<NId> = vec![];
        for &p in &parts {
            let mut inn = false;
            for &nn in &notes {
                if p == nn || ir.eq(&Val::Node(p), &Val::Node(nn)) {
                    inn = true;
                    break;
                }
            }
            if !inn {
                kept.push(p);
            }
        }
        if kept.is_empty() {
            return bail("IndexError parts[0]");
        }
        let p0 = ir.dict_copy(kept[0]);
        let mut texts: Vec<String> = vec![];
        for &p in &kept {
            texts.push(strip(ir.req_str(p, TEXT)?).to_string());
        }
        ir.set(p0, TEXT, vstr(&texts.join(" ")));
        let mut out = vec![Val::Node(p0)];
        out.extend(notes.iter().map(|n| Val::Node(*n)));
        return Ok(ir.new_list(out));
    }
    let mut out = vec![];
    for &c in cells {
        let kl = ir.req_list(c, KIDS)?;
        out.extend(ir.list(kl).iter().cloned());
    }
    Ok(ir.new_list(out))
}

pub(super) fn hwx_src(cx: &mut Cx, sub: &str) -> R<bool> {
    if !cx.hc.fmt_is("hwpx") {
        return Ok(false);
    }
    if cx.hc.on(&format!("hwx_{}", sub))? {
        return Ok(true);
    }
    Ok(cx.hc.on("hwpxsrcgrid")? && sub == "invis")
}
pub(super) fn any_bv(bv: &Rc<Vec<Val>>, ir: &Ir) -> bool {
    bv.iter().any(|x| ir.truthy(x))
}
const GAP_TIGHT: f64 = 1.05;
const GAP_FULL: f64 = -1.0;
fn cell_has_text(ir: &Ir, c: NId) -> R<bool> {
    let mut parts: Vec<String> = vec![];
    for kk in kid_vals(ir, c)? {
        if t_eq(ir, &kk, "p")? {
            let k = node(&kk)?;
            parts.push(match ir.get(k, sym("text")) {
                None => String::new(),
                Some(Val::Str(t)) => t.to_string(),
                _ => return bail("cell text type"),
            });
        }
    }
    Ok(parts.join(" ").chars().take(40).any(|c| !crate::util::is_space(c)))
}
fn text_lines(ir: &Ir, c: NId) -> R<Vec<Val>> {
    let mut out = vec![];
    for kk in kid_vals(ir, c)? {
        let k = node(&kk)?;
        match ir.get(k, sym("text")) {
            Some(Val::Str(t)) if t.chars().any(|c| !crate::util::is_space(c)) => out.push(kk),
            Some(v) if ir.truthy(v) && !matches!(v, Val::Str(_)) => return bail("cell text type"),
            _ => {}
        }
    }
    Ok(out)
}
fn one_text(ir: &Ir, pairs: &[(NId, NId)]) -> R<Option<bool>> {
    let (mut near, mut full) = (0, 0);
    for &(l, r) in pairs {
        let g = match ir.get(l, sym("gapr")) {
            None | Some(Val::None) => None,
            Some(Val::Float(f)) => Some(*f),
            Some(Val::Int(i)) => Some(*i as f64),
            _ => return bail("gapr type"),
        };
        let lt = ir.get(l, sym("tint")).cloned().unwrap_or(Val::None);
        let rt = ir.get(r, sym("tint")).cloned().unwrap_or(Val::None);
        if !ir.eq(&lt, &rt) || g.map_or(false, |g| g > GAP_TIGHT) {
            return Ok(Some(false));
        }
        let Some(g) = g else { continue };
        if g == GAP_FULL || text_lines(ir, l)?.len() != text_lines(ir, r)?.len() {
            full += 1;
        } else {
            near += 1;
        }
    }
    Ok(if near == 0 && full == 0 { None } else { Some(near > 0 && near >= full) })
}
fn join_lines(ir: &mut Ir, cells: &[NId]) -> R<Option<LId>> {
    let mut ks: Vec<Vec<Val>> = vec![];
    for &c in cells {
        let x = text_lines(ir, c)?;
        if !x.is_empty() {
            ks.push(x);
        }
    }
    if ks.len() < 2 || ks[0].len() < 2 || ks.iter().any(|x| x.len() != ks[0].len()) {
        return Ok(None);
    }
    for x in &ks {
        for k in x {
            if !t_eq(ir, k, "p")? {
                return Ok(None);
            }
        }
    }
    let mut out = vec![];
    for i in 0..ks[0].len() {
        let mut parts = vec![];
        for x in &ks {
            parts.push(match ir.get(node(&x[i])?, sym("text")) {
                Some(Val::Str(t)) => crate::util::strip(t).to_string(),
                _ => return bail("cell text type"),
            });
        }
        let n = ir.dict_copy(node(&ks[0][i])?);
        ir.set(n, sym("text"), Val::Str(parts.join(" ").as_str().into()));
        out.push(n);
    }
    Ok(Some(ir.node_list(&out)))
}
pub fn merge_invisible_columns(cx: &mut Cx, t: NId) -> R<NId> {
    if !cx.hc.on("invismerge")? {
        return Ok(t);
    }
    let gap = cx.hc.fmt_in(&["hwp", "hwpx"]) && cx.hc.on("cellgap")? && cx.ir.list(cx.ir.req_list(t, ROWS)?).len() > 1;
    let src = hwx_src(cx, "invis")?;
    if src && !gap {
        return Ok(t);
    }
    let cells = cells_of(&cx.ir, t)?;
    if cells.is_empty() {
        return Ok(t);
    }
    for &c in &cells {
        if bv_of(&cx.ir, c)?.is_none() {
            return Ok(t);
        }
    }
    let nc = ncols_or(&cx.ir, t, &cells, false)?;
    if cx.hc.on("robust86")? {
        for &c in &cells {
            let (cc, cs) = (cx.ir.req_int(c, C)?, cx.ir.req_int(c, CS)?);
            if cc < 0 || cs < 1 || cc + cs > nc {
                return Ok(t);
            }
        }
    }
    let nr = cx.ir.list(cx.ir.req_list(t, ROWS)?).len() as i64;
    if nc < 2 {
        return Ok(t);
    }
    let mut occ: HashMap<(i64, i64), NId> = HashMap::new();
    for &c in &cells {
        let (r, cc, rs, cs) = (cx.ir.req_int(c, R)?, cx.ir.req_int(c, C)?, cx.ir.req_int(c, RS)?, cx.ir.req_int(c, CS)?);
        if rs.max(0).saturating_mul(cs.max(0)) > 1_000_000 {
            return bail("huge span");
        }
        for a in 0..rs.max(0) {
            for b in 0..cs.max(0) {
                occ.insert((r + a, cc + b), c);
            }
        }
    }
    let mut bvs: HashMap<NId, Rc<Vec<Val>>> = HashMap::new();
    for &c in &cells {
        bvs.insert(c, need_bv(&cx.ir, c)?);
    }
    if !cells.iter().any(|c| any_bv(&bvs[c], &cx.ir)) {
        return Ok(t);
    }
    {
        let mut any01 = false;
        for &c in &cells {
            let b = &bvs[&c];
            if cx.ir.truthy(bvi(b, 0)?) || cx.ir.truthy(bvi(b, 1)?) {
                any01 = true;
                break;
            }
        }
        if !any01 {
            return Ok(t);
        }
    }
    let mut remove: Vec<i64> = vec![];
    for j in 1..nc {
        let (mut seen, mut ok) = (false, true);
        let mut pairs: Vec<(NId, NId)> = vec![];
        for r in 0..nr {
            let (l, rr) = (occ.get(&(r, j - 1)).copied(), occ.get(&(r, j)).copied());
            let (Some(l), Some(rr)) = (l, rr) else { continue };
            if l == rr {
                continue;
            }
            seen = true;
            let (lb, rb) = (&bvs[&l], &bvs[&rr]);
            let lfill = cx.ir.get(l, FILL).cloned().unwrap_or(Val::None);
            let rfill = cx.ir.get(rr, FILL).cloned().unwrap_or(Val::None);
            if cx.ir.truthy(bvi(lb, 1)?)
                || cx.ir.truthy(bvi(rb, 0)?)
                || cx.ir.req_int(l, R)? != cx.ir.req_int(rr, R)?
                || cx.ir.req_int(l, RS)? != cx.ir.req_int(rr, RS)?
                || !cx.ir.eq(&lfill, &rfill)
            {
                ok = false;
                break;
            }
            if gap && cell_has_text(&cx.ir, l)? && cell_has_text(&cx.ir, rr)? {
                pairs.push((l, rr));
            }
        }
        if seen && ok && gap {
            let one = one_text(&cx.ir, &pairs)?;
            ok = one != Some(false) && !(src && one.is_none());
        }
        if seen && ok {
            remove.push(j);
        }
    }
    if remove.is_empty() {
        return Ok(t);
    }
    let mut newc: HashMap<i64, i64> = HashMap::new();
    let mut k = 0;
    for j in 0..nc {
        if j > 0 && !remove.contains(&j) {
            k += 1;
        }
        newc.insert(j, k);
    }
    let nget = |m: &HashMap<i64, i64>, x: i64| -> R<i64> { m.get(&x).copied().ok_or_else(|| Bail("KeyError newc".into())) };
    let invisspan = cx.hc.on("invisspan")? && cx.hc.fmt_in(&["hwp", "hwpx"]);
    let src_rows = rows_lists(&cx.ir, t)?;
    let mut rows: Vec<Val> = vec![];
    for rl in src_rows {
        let rowv = cx.ir.list(rl).clone();
        let row = sorted_by_c(&cx.ir, &rowv)?;
        let mut out: Vec<NId> = vec![];
        let mut i = 0usize;
        while i < row.len() {
            let mut grp = vec![row[i]];
            while i + 1 < row.len() && {
                let lhs = nget(&newc, cx.ir.req_int(row[i + 1], C)?)?;
                let g = *grp.last().unwrap();
                let rhs = if invisspan { nget(&newc, cx.ir.req_int(g, C)? + cx.ir.req_int(g, CS)? - 1)? } else { nget(&newc, cx.ir.req_int(grp[0], C)?)? };
                lhs == rhs
            } {
                i += 1;
                grp.push(row[i]);
            }
            i += 1;
            let c0 = cx.ir.dict_copy(grp[0]);
            let last = *grp.last().unwrap();
            let c0c = nget(&newc, cx.ir.req_int(grp[0], C)?)?;
            cx.ir.set(c0, C, Val::Int(c0c));
            let c0cs = nget(&newc, cx.ir.req_int(last, C)? + cx.ir.req_int(last, CS)? - 1)? - c0c + 1;
            cx.ir.set(c0, CS, Val::Int(c0cs));
            let joined = if gap && grp.len() > 1 { join_lines(&mut cx.ir, &grp)? } else { None };
            let kids = if let Some(l) = joined { Val::List(l) } else if grp.len() > 1 { Val::List(join_cells(&mut cx.ir, &grp)?) } else { cx.ir.req(grp[0], KIDS)?.clone() };
            cx.ir.set(c0, KIDS, kids.clone());
            let kl = list_id(&kids)?;
            if grp.len() > 1 && cx.ir.list(kl).len() == 1 && t_eq(&cx.ir, &cx.ir.list(kl)[0].clone(), "p")? {
                let mut sts: Vec<NId> = vec![];
                for &g in &grp {
                    for kk in kid_vals(&cx.ir, g)? {
                        if t_eq(&cx.ir, &kk, "p")? {
                            let kn = node(&kk)?;
                            let s = match cx.ir.get(kn, STYLE) {
                                None | Some(Val::None) => cx.ir.new_node(vec![]),
                                Some(Val::Node(s)) => {
                                    let s = *s;
                                    if cx.ir.len(s) == 0 {
                                        cx.ir.new_node(vec![])
                                    } else {
                                        s
                                    }
                                }
                                Some(v) => {
                                    if cx.ir.truthy(v) {
                                        return bail("style type");
                                    }
                                    cx.ir.new_node(vec![])
                                }
                            };
                            sts.push(s);
                        }
                    }
                }
                if !sts.is_empty() {
                    let big = pick_style(&cx.ir, &sts, true)?;
                    let anyb = sts.iter().any(|s| cx.ir.gtruthy(*s, BOLD));
                    let ns = cx.ir.dict_copy(big);
                    cx.ir.set(ns, BOLD, Val::Bool(anyb));
                    let k0 = node(&cx.ir.list(kl)[0].clone())?;
                    let nk = cx.ir.dict_copy(k0);
                    cx.ir.set(nk, STYLE, Val::Node(ns));
                    cx.ir.list_set(kl, 0, Val::Node(nk));
                }
            }
            out.push(c0);
        }
        let l = cx.ir.node_list(&out);
        rows.push(Val::List(l));
    }
    let nt = cx.ir.dict_copy(t);
    let rl = cx.ir.new_list(rows);
    cx.ir.set(nt, ROWS, Val::List(rl));
    let last_nc = nget(&newc, nc - 1)? + 1;
    cx.ir.set(nt, NCOLS, Val::Int(last_nc));
    cx.ir.set(nt, MERGED_INVISIBLE, Val::Int(remove.len() as i64));
    let r0 = cx.ir.list(cx.ir.req_list(nt, ROWS)?)[0].clone();
    let r0l = list_id(&r0)?;
    let c0s = cx.ir.nodes_of(r0l)?;
    fire_cells(&cx.ir, &c0s)?;
    Ok(nt)
}

pub(super) fn bv_and(ir: &Ir, a: &Val, b: &Val) -> Val {
    if ir.truthy(a) {
        b.clone()
    } else {
        a.clone()
    }
}
pub fn merge_band_row(cx: &mut Cx, t: NId) -> R<NId> {
    if !cx.hc.on("bandmerge")? || !cx.hc.fmt_in(&["hwp", "hwpx"]) {
        return Ok(t);
    }
    let rows = match cx.ir.get(t, ROWS) {
        None | Some(Val::None) => vec![],
        Some(Val::List(l)) => cx.ir.list(*l).clone(),
        _ => return bail("rows type"),
    };
    if rows.len() < 2 {
        return Ok(t);
    }
    let row0 = cx.ir.list(list_id(&rows[0])?).clone();
    let row = sorted_by_c(&cx.ir, &row0)?;
    if row.len() < 3 {
        return Ok(t);
    }
    for &c in &row {
        if bv_of(&cx.ir, c)?.is_none() {
            return Ok(t);
        }
    }
    let fo_first = fig_only(&cx.ir, row[0])? && fig_only(&cx.ir, row[row.len() - 1])?;
    if !fo_first {
        return Ok(t);
    }
    let mut all_fig = true;
    for &c in &row {
        if !fig_only(&cx.ir, c)? {
            all_fig = false;
            break;
        }
    }
    if all_fig {
        return Ok(t);
    }
    let r0 = cx.ir.req_int(row[0], R)?;
    for &c in &row {
        if cx.ir.req_int(c, R)? != r0 || cx.ir.req_int(c, RS)? != 1 {
            return Ok(t);
        }
    }
    for w in row.windows(2) {
        let (a, b) = (w[0], w[1]);
        let (ab, bb) = (need_bv(&cx.ir, a)?, need_bv(&cx.ir, b)?);
        if cx.ir.req_int(a, C)? + cx.ir.req_int(a, CS)? != cx.ir.req_int(b, C)? || cx.ir.truthy(bvi(&ab, 1)?) || cx.ir.truthy(bvi(&bb, 0)?) {
            return Ok(t);
        }
    }
    let n = cx.ir.dict_copy(row[0]);
    let lastc = row[row.len() - 1];
    let cs = cx.ir.req_int(lastc, C)? + cx.ir.req_int(lastc, CS)? - cx.ir.req_int(row[0], C)?;
    cx.ir.set(n, CS, Val::Int(cs));
    let kids = join_cells(&mut cx.ir, &row)?;
    cx.ir.set(n, KIDS, Val::List(kids));
    let (b0, bl) = (need_bv(&cx.ir, row[0])?, need_bv(&cx.ir, lastc)?);
    let mut a2 = true;
    let mut a3 = true;
    for &c in &row {
        let b = need_bv(&cx.ir, c)?;
        if !cx.ir.truthy(bvi(&b, 2)?) {
            a2 = false;
        }
        if !cx.ir.truthy(bvi(&b, 3)?) {
            a3 = false;
        }
    }
    let bvn = Val::Tuple(Rc::new(vec![bvi(&b0, 0)?.clone(), bvi(&bl, 1)?.clone(), Val::Bool(a2), Val::Bool(a3)]));
    cx.ir.set(n, BV, bvn);
    let nt = cx.ir.dict_copy(t);
    let mut nrows = vec![];
    let rl = cx.ir.node_list(&[n]);
    nrows.push(Val::List(rl));
    for r in &rows[1..] {
        let l = cx.ir.list_copy(list_id(r)?);
        nrows.push(Val::List(l));
    }
    let nl = cx.ir.new_list(nrows);
    cx.ir.set(nt, ROWS, Val::List(nl));
    let prev = cx.ir.int_or(t, MERGED_INVISIBLE, 0)?;
    cx.ir.set(nt, MERGED_INVISIBLE, Val::Int(prev + row.len() as i64 - 1));
    fire_cells(&cx.ir, &row)?;
    Ok(nt)
}

pub fn merge_invisible_cells(cx: &mut Cx, t: NId) -> R<NId> {
    if !cx.hc.on("invismerge")? || hwx_src(cx, "cell")? {
        return Ok(t);
    }
    let t = merge_band_row(cx, t)?;
    if !cx.hc.on("viscell")? {
        return Ok(t);
    }
    let cells = cells_of(&cx.ir, t)?;
    if cells.is_empty() {
        return Ok(t);
    }
    for &c in &cells {
        if bv_of(&cx.ir, c)?.is_none() {
            return Ok(t);
        }
    }
    let mut any01 = false;
    for &c in &cells {
        let b = need_bv(&cx.ir, c)?;
        if cx.ir.truthy(bvi(&b, 0)?) || cx.ir.truthy(bvi(&b, 1)?) {
            any01 = true;
            break;
        }
    }
    if !any01 {
        return Ok(t);
    }
    let mut merged = 0i64;
    let mut rows: Vec<Val> = vec![];
    for rl in rows_lists(&cx.ir, t)? {
        let rowv = cx.ir.list(rl).clone();
        let row = sorted_by_c(&cx.ir, &rowv)?;
        let mut out: Vec<NId> = vec![];
        for c in row {
            if let Some(&l) = out.last() {
                let (lb, cb) = (need_bv(&cx.ir, l)?, need_bv(&cx.ir, c)?);
                let lfill = cx.ir.get(l, FILL).cloned().unwrap_or(Val::None);
                let cfill = cx.ir.get(c, FILL).cloned().unwrap_or(Val::None);
                if cx.ir.req_int(l, C)? + cx.ir.req_int(l, CS)? == cx.ir.req_int(c, C)?
                    && cx.ir.req_int(l, R)? == cx.ir.req_int(c, R)?
                    && cx.ir.req_int(l, RS)? == cx.ir.req_int(c, RS)?
                    && !cx.ir.truthy(bvi(&lb, 1)?)
                    && !cx.ir.truthy(bvi(&cb, 0)?)
                    && cx.ir.eq(&lfill, &cfill)
                {
                    let n = cx.ir.dict_copy(l);
                    let ncs = cx.ir.req_int(l, CS)? + cx.ir.req_int(c, CS)?;
                    cx.ir.set(n, CS, Val::Int(ncs));
                    cell_full(&cx.ir, l)?;
                    cell_full(&cx.ir, c)?;
                    let kids = join_cells(&mut cx.ir, &[l, c])?;
                    cx.ir.set(n, KIDS, Val::List(kids));
                    let b2 = bv_and(&cx.ir, bvi(&lb, 2)?, bvi(&cb, 2)?);
                    let b3 = bv_and(&cx.ir, bvi(&lb, 3)?, bvi(&cb, 3)?);
                    let nbv = Val::Tuple(Rc::new(vec![bvi(&lb, 0)?.clone(), bvi(&cb, 1)?.clone(), b2, b3]));
                    cx.ir.set(n, BV, nbv);
                    let li = out.len() - 1;
                    out[li] = n;
                    merged += 1;
                    continue;
                }
            }
            out.push(c);
        }
        let l = cx.ir.node_list(&out);
        rows.push(Val::List(l));
    }
    if merged == 0 {
        return Ok(t);
    }
    let nt = cx.ir.dict_copy(t);
    let r0 = list_id(&rows[0])?;
    let nl = cx.ir.new_list(rows);
    cx.ir.set(nt, ROWS, Val::List(nl));
    let prev = cx.ir.int_or(t, MERGED_INVISIBLE, 0)?;
    cx.ir.set(nt, MERGED_INVISIBLE, Val::Int(prev + merged));
    let r0c = cx.ir.nodes_of(r0)?;
    fire_cells(&cx.ir, &r0c)?;
    Ok(nt)
}

pub(super) struct Start {
    own: HashMap<i64, i64>,
    keys: Vec<(i64, i64)>,
    map: HashMap<(i64, i64), NId>,
}
impl Start {
    fn from_cells(ir: &Ir, cells: &[NId]) -> R<Start> {
        let mut s = Start { own: HashMap::new(), keys: vec![], map: HashMap::new() };
        for &c in cells {
            let k = (ir.req_int(c, R)?, ir.req_int(c, C)?);
            if s.map.insert(k, c).is_none() {
                s.keys.push(k);
            }
        }
        Ok(s)
    }
    fn values(&self) -> Vec<NId> {
        self.keys.iter().map(|k| self.map[k]).collect()
    }
    fn remove(&mut self, k: (i64, i64)) -> R<()> {
        if self.map.remove(&k).is_none() {
            return bail("KeyError del");
        }
        self.keys.retain(|x| *x != k);
        Ok(())
    }
}
pub(super) fn inv_row_loop(cx: &mut Cx, start: &mut Start) -> R<i64> {
    let mut merged = 0i64;
    let mut changed = true;
    while changed {
        changed = false;
        let mut cs: Vec<(i64, i64, NId)> = vec![];
        for c in start.values() {
            cs.push((cx.ir.req_int(c, R)?, cx.ir.req_int(c, C)?, c));
        }
        cs.sort_by_key(|x| (x.0, x.1));
        for (_, _, c) in cs {
            let key = (cx.ir.req_int(c, R)? + cx.ir.req_int(c, RS)?, cx.ir.req_int(c, C)?);
            let Some(&low) = start.map.get(&key) else { continue };
            if low == c || cx.ir.req_int(low, CS)? != cx.ir.req_int(c, CS)? {
                continue;
            }
            if !start.own.is_empty() && cx.ir.req_int(low, C)? >= start.own.get(&cx.ir.req_int(low, R)?).copied().unwrap_or(1 << 30) {
                continue;
            }
            let (a, b) = (need_bv(&cx.ir, c)?, need_bv(&cx.ir, low)?);
            let t = |v: &Rc<Vec<Val>>, i: usize| -> R<bool> { Ok(cx.ir.truthy(bvi(v, i)?)) };
            if t(&a, 0)? && t(&a, 1)? && t(&b, 0)? && t(&b, 1)? && !t(&a, 3)? && !t(&b, 2)? {
                if cx.hc.fmt_is("hwpx") && cx.hc.on("hwxrowtext")? && !strip(&cell_text(&cx.ir, c)?).is_empty() && !strip(&cell_text(&cx.ir, low)?).is_empty() {
                    continue;
                }
                let (ck, lk) = (kids_list(&cx.ir, c)?, kids_list(&cx.ir, low)?);
                let mut v = cx.ir.list(ck).clone();
                v.extend(cx.ir.list(lk).iter().cloned());
                let nk = cx.ir.new_list(v);
                cx.ir.set(c, KIDS, Val::List(nk));
                let nrs = cx.ir.req_int(c, RS)? + cx.ir.req_int(low, RS)?;
                cx.ir.set(c, RS, Val::Int(nrs));
                let nbv = Val::Tuple(Rc::new(vec![bvi(&a, 0)?.clone(), bvi(&a, 1)?.clone(), bvi(&a, 2)?.clone(), bvi(&b, 3)?.clone()]));
                cx.ir.set(c, BV, nbv);
                start.remove((cx.ir.req_int(low, R)?, cx.ir.req_int(low, C)?))?;
                merged += 1;
                changed = true;
                break;
            }
        }
    }
    Ok(merged)
}
pub fn merge_invisible_rows(cx: &mut Cx, t: NId) -> R<NId> {
    if !cx.hc.on("invismerge")? || hwx_src(cx, "row")? {
        return Ok(t);
    }
    let mut t = t;
    let mut cells = cells_of(&cx.ir, t)?;
    if cells.is_empty() {
        return Ok(t);
    }
    for &c in &cells {
        if bv_of(&cx.ir, c)?.is_none() {
            return Ok(t);
        }
    }
    let mut anyb = false;
    for &c in &cells {
        if any_bv(&need_bv(&cx.ir, c)?, &cx.ir) {
            anyb = true;
            break;
        }
    }
    if !anyb {
        return Ok(t);
    }
    let own = if cx.hc.fmt_in(&["hwp", "hwpx"]) && cx.hc.on("ownrows")? {
        let ncols = ncols_or(&cx.ir, t, &cells, false)?;
        super::p1_misc::own_rows(&cx.ir, t, ncols)?
    } else {
        HashMap::new()
    };
    let mut t_src: Option<NId> = None;
    if cx.hc.fmt_is("hwpx") && cx.hc.on("hwpxsrcrow")? {
        t_src = Some(t);
        let mut copies = vec![];
        for &c in &cells {
            copies.push(cx.ir.dict_copy(c));
        }
        let mut st0 = Start::from_cells(&cx.ir, &copies)?;
        st0.own = own.clone();
        let m0 = inv_row_loop(cx, &mut st0)?;
        if m0 == 0 {
            return Ok(t);
        }
        if m0 >= HWPX_ROW_GUARD as i64 {
            let r0 = cx.ir.list(cx.ir.req_list(t, ROWS)?)[0].clone();
            let cs0 = cx.ir.nodes_of(list_id(&r0)?)?;
            fire_cells(&cx.ir, &cs0)?;
            return Ok(t);
        }
        let dc = deepcopy(&mut cx.ir, &Val::Node(t));
        t = node(&dc)?;
        cells = cells_of(&cx.ir, t)?;
    }
    let mut start = Start::from_cells(&cx.ir, &cells)?;
    start.own = own;
    let merged = inv_row_loop(cx, &mut start)?;
    if merged == 0 {
        return Ok(t_src.unwrap_or(t));
    }
    if let Some(ts) = t_src {
        if merged >= HWPX_ROW_GUARD as i64 {
            let r0 = cx.ir.list(cx.ir.req_list(ts, ROWS)?)[0].clone();
            let cs0 = cx.ir.nodes_of(list_id(&r0)?)?;
            fire_cells(&cx.ir, &cs0)?;
            return Ok(ts);
        }
    }
    let vals = start.values();
    let mut used: Vec<i64> = vec![];
    for &c in &vals {
        used.push(cx.ir.req_int(c, R)?);
    }
    used.sort();
    used.dedup();
    let nr = cx.ir.list(cx.ir.req_list(t, ROWS)?).len() as i64;
    let empty: Vec<i64> = (0..nr).filter(|r| !used.contains(r)).collect();
    for &r in empty.iter().rev() {
        for &c in &vals {
            let (cr, crs) = (cx.ir.req_int(c, R)?, cx.ir.req_int(c, RS)?);
            if cr < r && r < cr + crs {
                cx.ir.set(c, RS, Val::Int(crs - 1));
            }
            if cr > r {
                cx.ir.set(c, R, Val::Int(cr - 1));
            }
        }
    }
    let mut byrow: Vec<(i64, Vec<NId>)> = vec![];
    for &c in &vals {
        let r = cx.ir.req_int(c, R)?;
        match byrow.iter_mut().find(|x| x.0 == r) {
            Some(x) => x.1.push(c),
            None => byrow.push((r, vec![c])),
        }
    }
    byrow.sort_by_key(|x| x.0);
    let mut rows: Vec<Val> = vec![];
    for (_, cs) in byrow {
        let mut v = vec![];
        for c in cs {
            v.push((cx.ir.req_int(c, C)?, c));
        }
        v.sort_by_key(|x| x.0);
        let ids: Vec<NId> = v.into_iter().map(|x| x.1).collect();
        let l = cx.ir.node_list(&ids);
        rows.push(Val::List(l));
    }
    let nt = cx.ir.dict_copy(t);
    let r0 = list_id(&rows[0])?;
    let nl = cx.ir.new_list(rows);
    cx.ir.set(nt, ROWS, Val::List(nl));
    let r0c = cx.ir.nodes_of(r0)?;
    fire_cells(&cx.ir, &r0c)?;
    Ok(nt)
}

pub(super) fn new_list_info(ir: &mut Ir, level: i64, ordered: bool, marker: &str) -> Val {
    Val::Node(ir.new_node(vec![(LEVEL, Val::Int(level)), (ORDERED, Val::Bool(ordered)), (MARKER, vstr(marker)), (EXPLICIT, Val::Bool(true))]))
}
pub fn marker_column_list(cx: &mut Cx, t: NId) -> R<Option<LId>> {
    let rows = rows_lists(&cx.ir, t)?;
    if rows.is_empty() || rows.iter().any(|r| cx.ir.list(*r).len() != 2) {
        return Ok(None);
    }
    if rows.len() < 2 {
        let rv = cx.ir.list(rows[0]).clone();
        let first = sorted_by_c(&cx.ir, &rv)?[0];
        let mut parts = vec![];
        for k in kid_vals(&cx.ir, first)? {
            if t_eq(&cx.ir, &k, "p")? {
                parts.push(cx.ir.str_or(node(&k)?, TEXT, "")?.to_string());
            }
        }
        if strip(&parts.join(" ")).is_empty() {
            return Ok(None);
        }
    }
    let mut items: Vec<NId> = vec![];
    let mut glyphs = 0usize;
    for r in &rows {
        let rv = cx.ir.list(*r).clone();
        let ab = sorted_by_c(&cx.ir, &rv)?;
        let (a, b) = (ab[0], ab[1]);
        let at = cell_join(&cx.ir, a)?;
        let mut bt: Vec<NId> = vec![];
        for k in kid_vals(&cx.ir, b)? {
            if t_eq(&cx.ir, &k, "p")? && !strip(cx.ir.str_or(node(&k)?, TEXT, "")?).is_empty() {
                bt.push(node(&k)?);
            }
        }
        if !rx::is_match(srx(S::MARK_ONLY), &at)? {
            return Ok(None);
        }
        let mut a_all_p = true;
        for k in kid_vals(&cx.ir, a)? {
            if !t_eq(&cx.ir, &k, "p")? {
                a_all_p = false;
                break;
            }
        }
        if !a_all_p || bt.is_empty() {
            return Ok(None);
        }
        let mut b_all_p = true;
        for k in kid_vals(&cx.ir, b)? {
            if !t_in(&cx.ir, &k, &["p"])? {
                b_all_p = false;
                break;
            }
        }
        if !b_all_p {
            return Ok(None);
        }
        let ats = strip(&at).to_string();
        if !ats.is_empty() {
            glyphs += 1;
        }
        let mk = if ats.is_empty() { "•".to_string() } else { ats };
        for k in bt {
            let mut txt = cx.ir.req_str(k, TEXT)?.to_string();
            if "☐☑☒".contains(mk.as_str()) {
                txt = format!("{} {}", mk, txt);
            }
            let n = cx.ir.dict_copy(k);
            cx.ir.set(n, TEXT, vstr(&txt));
            let li = new_list_info(&mut cx.ir, 0, false, &mk);
            cx.ir.set(n, LIST, li);
            items.push(n);
        }
    }
    if (glyphs as f64) < rows.len() as f64 / 2.0 {
        return Ok(None);
    }
    if cx.hc.on("cbmark")? {
        if items.len() >= 2 {
            let mut ni = vec![];
            for &k in &items {
                let lk = cx.ir.req_node(k, LIST)?;
                let mark_box = matches!(cx.ir.get(lk, MARKER), Some(Val::Str(m)) if &**m == "☐");
                let txt = cx.ir.req_str(k, TEXT)?.to_string();
                if mark_box && txt.starts_with("☐ ") {
                    let n = cx.ir.dict_copy(k);
                    let cut: String = txt.chars().skip(2).collect();
                    cx.ir.set(n, TEXT, vstr(&cut));
                    ni.push(n);
                } else {
                    ni.push(k);
                }
            }
            items = ni;
        } else if items.len() == 1 {
            let lk = cx.ir.req_node(items[0], LIST)?;
            if matches!(cx.ir.get(lk, MARKER), Some(Val::Str(m)) if &**m == "☐") {
                let src = cx.ir.nodes[items[0] as usize].items.clone();
                let n = cx.ir.new_node(src.into_iter().filter(|e| e.0 != LIST).collect());
                items = vec![n];
            }
        }
    }
    Ok(Some(cx.ir.node_list(&items)))
}

pub(super) fn fmt_text_family(cx: &Cx) -> bool {
    cx.hc.fmt_in(&["docx", "doc", "odt", "rtf"])
}
pub fn toc_table_lines(cx: &mut Cx, t: NId) -> R<Option<LId>> {
    if let Some(l) = toc_grid(cx, t)? {
        if !cx.ir.list(l).is_empty() {
            return Ok(Some(l));
        }
    }
    if cx.hc.fmt_in(&["docx", "doc", "rtf", "odt", "hwp", "hwpx"]) && cx.hc.on("toctabs")? {
        return P1::tab_contents(cx, t);
    }
    Ok(None)
}
fn toc_grid(cx: &mut Cx, t: NId) -> R<Option<LId>> {
    let rows = rows_lists(&cx.ir, t)?;
    if rows.len() < 3 {
        return Ok(None);
    }
    match cx.ir.get(t, NCOLS) {
        None => {}
        Some(Val::Int(n)) => {
            if *n > 3 {
                return Ok(None);
            }
        }
        _ => return bail("ncols type"),
    }
    let mut pages: Vec<i64> = vec![];
    let mut items: Vec<(Vec<String>, String, Vec<NId>)> = vec![];
    for rl in rows {
        let rv = cx.ir.list(rl).clone();
        let r = sorted_by_c(&cx.ir, &rv)?;
        if r.len() < 2 || r.len() > 3 {
            return Ok(None);
        }
        for &c in &r {
            if cx.ir.int_or(c, RS, 1)? > 1 || cx.ir.int_or(c, CS, 1)? > 1 || cx.ir.gtruthy(c, HEADER) {
                return Ok(None);
            }
        }
        for &c in &r {
            for k in kid_vals(&cx.ir, c)? {
                if !t_eq(&cx.ir, &k, "p")? {
                    return Ok(None);
                }
            }
        }
        let mut tx: Vec<String> = vec![];
        for &c in &r {
            let mut parts = vec![];
            for k in kid_vals(&cx.ir, c)? {
                parts.push(cx.ir.str_or(node(&k)?, TEXT, "")?.to_string());
            }
            tx.push(strip(&parts.join(" ")).to_string());
        }
        if !rx::is_full(srx(70), &tx[tx.len() - 1])? {
            return Ok(None);
        }
        let lab: Vec<String> = tx[..tx.len() - 1].to_vec();
        let mut ok2 = false;
        for x in &lab {
            if rx::findall_count(srx(71), x)? >= 2 {
                ok2 = true;
                break;
            }
        }
        if !ok2 {
            return Ok(None);
        }
        if lab.len() == 2 && !(rx::is_full(srx(72), &lab[0])? || lab[0].is_empty()) {
            return Ok(None);
        }
        if lab.len() == 2 && rx::is_full(srx(73), &lab[0])? && !(cx.hc.on("r158Btoc")? && matches!(cx.ir.get(t, KIND), Some(Val::Str(k)) if &**k == "tabs") && fmt_text_family(cx)) {
            return Ok(None);
        }
        let pg = match py_int(&tx[tx.len() - 1])? {
            Some(p) => p,
            None => return bail("int() ValueError"),
        };
        pages.push(pg);
        let line = tx.iter().filter(|x| !x.is_empty()).cloned().collect::<Vec<_>>().join(" ");
        items.push((lab, line, r));
    }
    if pages.windows(2).any(|w| w[1] < w[0]) {
        return Ok(None);
    }
    let mut out: Vec<NId> = vec![];
    for (lab, line, r) in items.iter() {
        let mut kfound: Option<NId> = None;
        'o: for &c in r {
            for k in kid_vals(&cx.ir, c)? {
                if t_eq(&cx.ir, &k, "p")? && !strip(cx.ir.str_or(node(&k)?, TEXT, "")?).is_empty() {
                    kfound = Some(node(&k)?);
                    break 'o;
                }
            }
        }
        let k = kfound.ok_or_else(|| Bail("StopIteration".into()))?;
        let b = cx.ir.dict_copy(k);
        cx.ir.set(b, TEXT, vstr(line));
        cx.ir.pop(b, LIST);
        cx.ir.set(b, TOC_LINE, Val::Bool(true));
        cx.ir.set(b, _TOCTAB, Val::Bool(true));
        match cx.ir.get(t, PAGE) {
            None | Some(Val::None) => {}
            Some(p) => {
                let p = p.clone();
                cx.ir.set(b, PAGE, p);
            }
        }
        if lab.len() == 2 && rx::is_full(srx(74), &lab[0])? {
            let tabs = matches!(cx.ir.get(t, KIND), Some(Val::Str(k)) if &**k == "tabs");
            let mut blocked = false;
            if cx.hc.on("r158Btoc")? && tabs && fmt_text_family(cx) {
                for x in items.iter() {
                    if x.0.len() == 2 && rx::is_full(srx(73), &x.0[0])? {
                        blocked = true;
                        break;
                    }
                }
            }
            if !blocked {
                let li = new_list_info(&mut cx.ir, 0, true, &lab[0]);
                cx.ir.set(b, LIST, li);
            }
        }
        out.push(b);
    }
    Ok(Some(cx.ir.node_list(&out)))
}

pub fn form_like(cx: &mut Cx, t: NId) -> R<bool> {
    let (mut rows_with, mut form, mut single) = (0i64, 0i64, 0i64);
    for rl in rows_lists(&cx.ir, t)? {
        let rv = cx.ir.list(rl).clone();
        let row = sorted_by_c(&cx.ir, &rv)?;
        let mut idx: Vec<usize> = vec![];
        for (i, &c) in row.iter().enumerate() {
            if has_content(&cx.ir, c)? {
                idx.push(i);
            }
        }
        if idx.len() != 1 {
            continue;
        }
        rows_with += 1;
        if row.len() == 1 {
            single += 1;
        }
        if idx[0] == 0 && row.len() > 1 {
            form += 1;
        }
    }
    let thr = |x: f64| if x > 1.0 { x } else { 1.0 };
    if rows_with > 0 && form as f64 >= thr(rows_with as f64 / 2.0) {
        return Ok(true);
    }
    Ok(cx.hc.on("formbanner")? && form >= 3 && form as f64 >= thr((rows_with - single) as f64 / 2.0))
}
pub fn title_row_ok(ir: &Ir, b: NId) -> R<bool> {
    let rows = ir.req_list(b, ROWS)?;
    if ir.list(rows).len() != 1 {
        return Ok(false);
    }
    let cells = ir.nodes_of(list_id(&ir.list(rows)[0])?)?;
    if !(1..=5).contains(&cells.len()) {
        return Ok(false);
    }
    let mut figs = 0;
    for &c in &cells {
        for k in kid_vals(ir, c)? {
            if t_in(ir, &k, &["figure", "img", "image"])? {
                figs += 1;
            }
        }
    }
    let mut txt: Vec<NId> = vec![];
    for &c in &cells {
        let mut any = false;
        for k in kid_vals(ir, c)? {
            if t_eq(ir, &k, "p")? && !strip(ir.str_or(node(&k)?, TEXT, "")?).is_empty() {
                any = true;
                break;
            }
        }
        if any {
            txt.push(c);
        }
    }
    for &c in &cells {
        for k in kid_vals(ir, c)? {
            if t_eq(ir, &k, "table")? {
                return Ok(false);
            }
        }
    }
    Ok(figs >= 1 && txt.len() == 1 && clen(&cell_text(ir, txt[0])?) <= 30)
}
pub(super) fn text_sum(ir: &Ir, cells: &[NId], only_p: bool) -> R<usize> {
    let mut s = 0;
    for &c in cells {
        for k in kid_vals(ir, c)? {
            if only_p && !t_eq(ir, &k, "p")? {
                continue;
            }
            s += text_len(ir, node(&k)?)?;
        }
    }
    Ok(s)
}
pub(super) fn compose_t(cx: &mut Cx, t: NId) -> R<NId> {
    let a = merge_invisible_columns(cx, t)?;
    let b = merge_invisible_cells(cx, a)?;
    merge_invisible_rows(cx, b)
}
pub fn merge_label_row(cx: &mut Cx, b: NId, nxt: NId, title: bool) -> R<Option<NId>> {
    let cells = cells_of(&cx.ir, b)?;
    let mut full: Vec<NId> = vec![];
    for &c in &cells {
        if has_content(&cx.ir, c)? {
            full.push(c);
        }
    }
    let nr = cx.ir.list(cx.ir.req_list(b, ROWS)?).len();
    if title {
        if nr != 1 || !(2..=5).contains(&cells.len()) || text_sum(&cx.ir, &cells, true)? > 30 {
            return Ok(None);
        }
        for &c in &cells {
            for k in kid_vals(&cx.ir, c)? {
                if !(t_in(&cx.ir, &k, &["p", "figure", "img", "image"])? || !t_eq(&cx.ir, &k, "table")?) {
                    return Ok(None);
                }
            }
        }
        full = cells.clone();
    } else if nr != 1 || full.len() < 3 || full.len() != cells.len() {
        return Ok(None);
    }
    if !title {
        for &c in &full {
            let kv = kid_vals(&cx.ir, c)?;
            let mut all_p = true;
            for k in &kv {
                if !t_eq(&cx.ir, k, "p")? {
                    all_p = false;
                    break;
                }
            }
            if !(all_p && kv.len() <= 3) {
                return Ok(None);
            }
        }
        if text_sum(&cx.ir, &full, false)? > 150 {
            return Ok(None);
        }
    }
    let dc = deepcopy(&mut cx.ir, &Val::Node(nxt));
    let nxt = node(&dc)?;
    for c in cells_of(&cx.ir, nxt)? {
        let kl = kids_list(&cx.ir, c)?;
        let nk = degen_tables(cx, kl, true)?;
        cx.ir.set(c, KIDS, Val::List(nk));
    }
    let nxt = compose_t(cx, nxt)?;
    let nrows = rows_lists(&cx.ir, nxt)?;
    let mut nc2cells = cells_of(&cx.ir, nxt)?;
    if title {
        let mut alt = vec![];
        for rl in nrows.iter().skip(1) {
            alt.extend(cx.ir.nodes_of(*rl)?);
        }
        if !alt.is_empty() {
            nc2cells = alt;
        }
    }
    if nrows.len() < 2 || nc2cells.is_empty() {
        return Ok(None);
    }
    let mut any_thin = false;
    for rl in &nrows {
        let mut n = 0;
        for c in cx.ir.nodes_of(*rl)? {
            if has_content(&cx.ir, c)? {
                n += 1;
            }
        }
        if n < 2 {
            any_thin = true;
            break;
        }
    }
    if any_thin {
        let mut any_rs = false;
        for &c in &nc2cells {
            if cx.ir.int_or(c, RS, 1)? > 1 {
                any_rs = true;
                break;
            }
        }
        if !any_rs {
            return Ok(None);
        }
    }
    let nc2 = ncols_or(&cx.ir, nxt, &nc2cells, true)?;
    let nc = full.len() as i64;
    if nc2 < nc || nc2 < 4 {
        return Ok(None);
    }
    let mut spans = vec![1i64; nc as usize];
    let mut spare = nc2 - nc;
    let mut keyed: Vec<(i64, usize)> = vec![];
    for i in 0..nc as usize {
        let mut s = 0usize;
        for k in kid_vals(&cx.ir, full[i])? {
            s += text_len(&cx.ir, node(&k)?)?;
        }
        keyed.push((-(s as i64), i));
    }
    keyed.sort_by_key(|x| x.0);
    let order: Vec<usize> = keyed.into_iter().map(|x| x.1).collect();
    let mut k = 0usize;
    while spare > 0 {
        spans[order[k % nc as usize]] += 1;
        spare -= 1;
        k += 1;
    }
    if title && cx.hc.on("bandmerge")? && cx.hc.fmt_in(&["hwp", "hwpx"]) {
        let fs = sorted_by_c(&cx.ir, &full.iter().map(|c| Val::Node(*c)).collect::<Vec<_>>())?;
        let mut cond = fs.len() >= 3;
        if cond {
            for &c in &fs {
                if bv_of(&cx.ir, c)?.is_none() {
                    cond = false;
                    break;
                }
            }
        }
        if cond && fig_only(&cx.ir, fs[0])? && fig_only(&cx.ir, fs[fs.len() - 1])? {
            let mut all_fig = true;
            for &c in &fs {
                if !fig_only(&cx.ir, c)? {
                    all_fig = false;
                    break;
                }
            }
            if !all_fig {
                let mut gaps = true;
                for w in fs.windows(2) {
                    let (ab, bb) = (need_bv(&cx.ir, w[0])?, need_bv(&cx.ir, w[1])?);
                    if !(!cx.ir.truthy(bvi(&ab, 1)?) && !cx.ir.truthy(bvi(&bb, 0)?)) {
                        gaps = false;
                        break;
                    }
                }
                if gaps {
                    let n = cx.ir.dict_copy(fs[0]);
                    cx.ir.set(n, R, Val::Int(0));
                    cx.ir.set(n, C, Val::Int(0));
                    cx.ir.set(n, CS, Val::Int(nc2));
                    cx.ir.set(n, RS, Val::Int(1));
                    let kids = join_cells(&mut cx.ir, &fs)?;
                    cx.ir.set(n, KIDS, Val::List(kids));
                    let (b0, bl) = (need_bv(&cx.ir, fs[0])?, need_bv(&cx.ir, fs[fs.len() - 1])?);
                    let (mut a2, mut a3) = (true, true);
                    for &c in &fs {
                        let b = need_bv(&cx.ir, c)?;
                        if !cx.ir.truthy(bvi(&b, 2)?) {
                            a2 = false;
                        }
                        if !cx.ir.truthy(bvi(&b, 3)?) {
                            a3 = false;
                        }
                    }
                    let nbv = Val::Tuple(Rc::new(vec![bvi(&b0, 0)?.clone(), bvi(&bl, 1)?.clone(), Val::Bool(a2), Val::Bool(a3)]));
                    cx.ir.set(n, BV, nbv);
                    fire_cells(&cx.ir, &fs)?;
                    let nl = cx.ir.node_list(&[n]);
                    let mut rows = vec![Val::List(nl)];
                    for rl in &nrows {
                        let mut row = vec![];
                        for c in cx.ir.nodes_of(*rl)? {
                            let cc = cx.ir.dict_copy(c);
                            let r = cx.ir.req_int(c, R)? + 1;
                            cx.ir.set(cc, R, Val::Int(r));
                            row.push(cc);
                        }
                        let l = cx.ir.node_list(&row);
                        rows.push(Val::List(l));
                    }
                    let out = cx.ir.dict_copy(nxt);
                    let rl = cx.ir.new_list(rows);
                    cx.ir.set(out, ROWS, Val::List(rl));
                    cx.ir.set(out, NCOLS, Val::Int(nc2));
                    return Ok(Some(out));
                }
            }
        }
    }
    let mut srt: Vec<(i64, NId)> = vec![];
    for &c in &full {
        srt.push((cx.ir.req_int(c, C)?, c));
    }
    srt.sort_by_key(|x| x.0);
    let mut row: Vec<NId> = vec![];
    let mut col = 0i64;
    for (i, (_, c)) in srt.iter().enumerate() {
        let n = cx.ir.dict_copy(*c);
        cx.ir.set(n, R, Val::Int(0));
        cx.ir.set(n, C, Val::Int(col));
        cx.ir.set(n, CS, Val::Int(spans[i]));
        cx.ir.set(n, RS, Val::Int(1));
        col += spans[i];
        row.push(n);
    }
    let rl0 = cx.ir.node_list(&row);
    let mut rows = vec![Val::List(rl0)];
    for rl in &nrows {
        let mut r2 = vec![];
        for c in cx.ir.nodes_of(*rl)? {
            let cc = cx.ir.dict_copy(c);
            let r = cx.ir.req_int(c, R)? + 1;
            cx.ir.set(cc, R, Val::Int(r));
            r2.push(cc);
        }
        let l = cx.ir.node_list(&r2);
        rows.push(Val::List(l));
    }
    let out = cx.ir.dict_copy(nxt);
    let rl = cx.ir.new_list(rows);
    cx.ir.set(out, ROWS, Val::List(rl));
    cx.ir.set(out, NCOLS, Val::Int(nc2));
    Ok(Some(out))
}

pub(super) fn first_kid_text_has_nl(ir: &Ir, c: NId) -> R<bool> {
    let kl = kids_list(ir, c)?;
    let k0 = ir.list(kl).first().ok_or_else(|| Bail("IndexError kids[0]".into()))?;
    Ok(ir.str_or(node(k0)?, TEXT, "")?.contains('\n'))
}
pub(super) fn kids_len(ir: &Ir, c: NId) -> R<usize> {
    Ok(ir.list(kids_list(ir, c)?).len())
}
pub(super) fn nonblank_kids(ir: &Ir, c: NId) -> R<Vec<NId>> {
    let mut out = vec![];
    for k in kid_vals(ir, c)? {
        if !(t_eq(ir, &k, "p")? && strip(ir.str_or(node(&k)?, TEXT, "")?).is_empty()) {
            out.push(node(&k)?);
        }
    }
    Ok(out)
}
pub(super) fn style_or_empty_node(ir: &mut Ir, k: NId) -> R<NId> {
    match ir.get(k, STYLE) {
        None | Some(Val::None) => Ok(ir.new_node(vec![])),
        Some(Val::Node(s)) => {
            let s = *s;
            if ir.len(s) == 0 {
                Ok(ir.new_node(vec![]))
            } else {
                Ok(s)
            }
        }
        Some(v) => {
            if ir.truthy(v) {
                bail("style type")
            } else {
                Ok(ir.new_node(vec![]))
            }
        }
    }
}
pub(super) fn all_bold(ir: &Ir, sts: &[NId]) -> bool {
    sts.iter().all(|s| ir.gtruthy(*s, BOLD))
}
pub(super) fn any_bold(ir: &Ir, sts: &[NId]) -> bool {
    sts.iter().any(|s| ir.gtruthy(*s, BOLD))
}
pub fn degen_tables(cx: &mut Cx, blocks: LId, nested: bool) -> R<LId> {
    let bl: Vec<Val> = cx.ir.list(blocks).clone();
    let mut out: Vec<Val> = vec![];
    let mut skip: Vec<usize> = vec![];
    for bi in 0..bl.len() {
        if skip.contains(&bi) {
            continue;
        }
        let bv = &bl[bi];
        let mut b = node(bv)?;
        if t_eq(&cx.ir, bv, "table")? {
            if cx.ir.gtruthy(b, sym("_field")) {
                for c in cells_of(&cx.ir, b)? {
                    let kl = kids_list(&cx.ir, c)?;
                    let nk = degen_tables(cx, kl, true)?;
                    cx.ir.set(c, KIDS, Val::List(nk));
                }
                out.push(Val::Node(b));
                continue;
            }
            if cx.hc.on("masttitle")? && cx.hc.fmt_in(&["hwp", "hwpx"]) && bi + 1 < bl.len() && t_eq(&cx.ir, &bl[bi + 1], "table")? && title_row_ok(&cx.ir, b)? {
                let (mut tgt, mut used) = (node(&bl[bi + 1])?, 1usize);
                if bi + 2 < bl.len() && t_eq(&cx.ir, &bl[bi + 2], "table")? {
                    let mut mg0 = merge_label_row(cx, tgt, node(&bl[bi + 2])?, false)?;
                    if mg0.is_none() && cx.ir.list(cx.ir.req_list(tgt, ROWS)?).len() > 1 {
                        let dc = deepcopy(&mut cx.ir, &Val::Node(tgt));
                        let pre = compose_t(cx, node(&dc)?)?;
                        if cx.ir.list(cx.ir.req_list(pre, ROWS)?).len() == 1 {
                            mg0 = merge_label_row(cx, pre, node(&bl[bi + 2])?, false)?;
                        }
                    }
                    if let Some(m) = mg0 {
                        tgt = m;
                        used = 2;
                    }
                }
                if let Some(mg) = merge_label_row(cx, b, tgt, true)? {
                    for x in bi + 1..bi + 1 + used {
                        skip.push(x);
                    }
                    let rows = rows_lists(&cx.ir, mg)?;
                    for rl in rows.iter().take(2) {
                        let cs = cx.ir.nodes_of(*rl)?;
                        fire_cells(&cx.ir, &cs)?;
                    }
                    out.push(Val::Node(mg));
                    continue;
                }
            }
            if cx.hc.on("mhmerge")? && bi + 1 < bl.len() && t_eq(&cx.ir, &bl[bi + 1], "table")? {
                let nxtb = node(&bl[bi + 1])?;
                let mut mg = merge_label_row(cx, b, nxtb, false)?;
                if mg.is_none() && cx.hc.on("mastpre")? && cx.ir.list(cx.ir.req_list(b, ROWS)?).len() > 1 {
                    let dc = deepcopy(&mut cx.ir, &Val::Node(b));
                    let pre = compose_t(cx, node(&dc)?)?;
                    if cx.ir.list(cx.ir.req_list(pre, ROWS)?).len() == 1 {
                        mg = merge_label_row(cx, pre, nxtb, false)?;
                    }
                }
                if let Some(m) = mg {
                    skip.push(bi + 1);
                    let rl = rows_lists(&cx.ir, m)?;
                    if let Some(r0) = rl.first() {
                        let cs = cx.ir.nodes_of(*r0)?;
                        fire_cells(&cx.ir, &cs)?;
                    }
                    out.push(Val::Node(m));
                    continue;
                }
            }
            for c in cells_of(&cx.ir, b)? {
                let kl = kids_list(&cx.ir, c)?;
                let nk = degen_tables(cx, kl, true)?;
                cx.ir.set(c, KIDS, Val::List(nk));
            }
            if !(cx.ir.gtruthy(b, SLIDE_GRID) && cx.hc.on("slidekeep")?) {
                b = compose_t(cx, b)?;
            }
            if let Some(ml) = marker_column_list(cx, b)? {
                if cx.ir.list(ml).len() == 1 && cx.hc.fmt_in(&["hwp", "hwpx"]) && cx.hc.on("markrow1")? {
                    let it = node(&cx.ir.list(ml)[0].clone())?;
                    let marker = match cx.ir.get(it, LIST) {
                        Some(Val::Node(l)) => cx.ir.str_or(*l, MARKER, "")?.to_string(),
                        _ => String::new(),
                    };
                    if cx.ir.gtruthy(it, LIST) && "\u{25a1}\u{25a0}\u{25c6}\u{25c7}\u{25a3}\u{274f}\u{2751}\u{25fc}\u{25fb}".contains(&marker) {
                        let k = cx.ir.dict_copy(it);
                        cx.ir.pop(k, LIST);
                        cx.ir.pop(k, IN_CELL);
                        let t = format!("{} {}", marker, strip(cx.ir.req_str(k, TEXT)?));
                        cx.ir.set(k, TEXT, Val::Str(t.as_str().into()));
                        out.push(Val::Node(k));
                        continue;
                    }
                }
                if !cx.ir.list(ml).is_empty() {
                    let items = cx.ir.list(ml).clone();
                    for it in &items {
                        cx.ir.req_str(node(it)?, TEXT)?;
                    }
                    out.extend(items);
                    continue;
                }
            }
            if cx.hc.on("toctab")? && cx.hc.fmt_in(&["docx", "doc", "odt", "rtf", "hwp", "hwpx"]) {
                if let Some(tl) = toc_table_lines(cx, b)? {
                    if !cx.ir.list(tl).is_empty() {
                        for it in cx.ir.list(tl).clone() {
                            let n = node(&it)?;
                            cx.ir.req_str(n, TEXT)?;
                            out.push(it);
                        }
                        continue;
                    }
                }
            }
            let cells = cells_of(&cx.ir, b)?;
            let nr = cx.ir.list(cx.ir.req_list(b, ROWS)?).len();
            let nc = if cells.is_empty() && matches!(cx.ir.get(b, NCOLS), None | Some(Val::None) | Some(Val::Int(0))) { 1 } else { ncols_or(&cx.ir, b, &cells, true)? };
            let mut full: Vec<NId> = vec![];
            for &c in &cells {
                if has_content(&cx.ir, c)? {
                    full.push(c);
                }
            }
            let mut per_row: HashMap<i64, usize> = HashMap::new();
            for &c in &full {
                *per_row.entry(cx.ir.req_int(c, R)?).or_insert(0) += 1;
            }
            let max_per_row = per_row.values().copied().max();
            let frame = !full.is_empty() && max_per_row.unwrap() <= 1 && (!form_like(cx, b)? || super::p1_misc::lineless(cx, b)?);
            if full.is_empty() && nr >= 2 && nc >= 2 {
                out.push(Val::Node(b));
                continue;
            }
            let mut drawn = false;
            if nr == 1 {
                let mut cond = full.len() >= 3;
                if !cond && full.len() == 2 {
                    cond = true;
                    for &c in &full {
                        if clen(&cell_text(&cx.ir, c)?) < 20 {
                            cond = false;
                            break;
                        }
                    }
                }
                if cond {
                    let mut all_bv = true;
                    for &c in &full {
                        match bv_of(&cx.ir, c)? {
                            Some(bv) if !bv.is_empty() && any_bv(&bv, &cx.ir) => {}
                            _ => {
                                all_bv = false;
                                break;
                            }
                        }
                    }
                    if all_bv {
                        let mut s = 0usize;
                        for &c in &full {
                            for k in kid_vals(&cx.ir, c)? {
                                if t_eq(&cx.ir, &k, "p")? {
                                    s += text_len(&cx.ir, node(&k)?)?;
                                }
                            }
                        }
                        drawn = !(s <= 120);
                    }
                }
            }
            let mastline = {
                let a = cx.hc.on("mastline")? || cx.hc.on("mastjoin")?;
                if a && nr == 1 && full.len() >= 4 {
                    let mut all_p = true;
                    'ap: for &c in &full {
                        for k in kid_vals(&cx.ir, c)? {
                            if !t_eq(&cx.ir, &k, "p")? {
                                all_p = false;
                                break 'ap;
                            }
                        }
                    }
                    if all_p {
                        let mut mid = !cx.hc.on("mastjoin")? || cx.hc.on("mastjoin2")? || cx.hc.on("mastline")?;
                        if !mid {
                            mid = true;
                            for &c in &full {
                                if !(kids_len(&cx.ir, c)? == 1 && !first_kid_text_has_nl(&cx.ir, c)?) {
                                    mid = false;
                                    break;
                                }
                            }
                        }
                        mid && text_sum(&cx.ir, &full, false)? <= 160
                    } else {
                        false
                    }
                } else {
                    false
                }
            };
            let fmt_rtf = cx.hc.fmt_is("rtf");
            if !drawn && cx.hc.on("rtffigrow")? && fmt_rtf && nr == 1 && cells.len() >= 3 && !full.is_empty() {
                let mut any_fig = false;
                'af: for &c in &cells {
                    for k in kid_vals(&cx.ir, c)? {
                        if t_eq(&cx.ir, &k, "figure")? {
                            any_fig = true;
                            break 'af;
                        }
                    }
                }
                if any_fig {
                    let mut all_full_bv = true;
                    for &c in &cells {
                        match bv_of(&cx.ir, c)? {
                            Some(bv) if !bv.is_empty() && bv.iter().all(|x| cx.ir.truthy(x)) => {}
                            _ => {
                                all_full_bv = false;
                                break;
                            }
                        }
                    }
                    if all_full_bv {
                        drawn = true;
                    }
                }
            }
            if !drawn && cx.hc.on("rowkeep4")? && cx.hc.fmt_is("hwp") && nr == 1 && full.len() >= 4 && !cx.ir.gtruthy(b, MERGED_INVISIBLE) && !mastline {
                drawn = true;
            }
            if !drawn && cx.hc.on("row1keep3")? && cx.hc.fmt_in(&["docx", "doc"]) && nr == 1 && full.len() >= 3 && !cx.ir.gtruthy(b, MERGED_INVISIBLE) {
                let mut ok = true;
                for &c in &full {
                    if !(kids_len(&cx.ir, c)? == 1 && t_eq(&cx.ir, &cx.ir.list(kids_list(&cx.ir, c)?)[0].clone(), "p")?) {
                        ok = false;
                        break;
                    }
                }
                if ok {
                    drawn = true;
                }
            }
            if !drawn && nr == 1 && full.len() >= 2 && cx.hc.fmt_is("hwpx") && cx.hc.on("hwxrow1keep")? && !mastline && {
                let mut small = 0usize;
                let small_key = sym("small");
                for &c in &full {
                    let mut all = true;
                    for k in &cx.ir.list(kids_list(&cx.ir, c)?).clone() {
                        let &Val::Node(k) = k else { return Err(Bail("row1: cell kid".into())) };
                        if !cx.ir.gtruthy(k, small_key) {
                            all = false;
                            break;
                        }
                    }
                    small += all as usize;
                }
                full.len() - small >= 3 || cells.len() >= 4
            } {
                let blocked = full.len() == 2 && rx::is_full(srx(102), &cell_text(&cx.ir, full[0])?)?;
                if !blocked {
                    drawn = true;
                }
            }
            if !drawn && nr == 1 {
                let a = (cx.hc.fmt_is("html") && cx.hc.on("htmlth1row")?) || (cx.hc.fmt_is("epub") && cx.hc.on("epubth1row")?);
                if a && full.len() >= 2 && full.iter().any(|c| cx.ir.gtruthy(*c, HEADER)) && !full.iter().any(|c| cx.ir.gtruthy(*c, HROW)) {
                    drawn = true;
                }
            }
            if !drawn && nr == 1 && cx.hc.fmt_is("epub") && cx.hc.on("epubrow2prose")? && full.len() >= 2 {
                let mut all_long = true;
                for &c in &full {
                    let mut parts = vec![];
                    for k in kid_vals(&cx.ir, c)? {
                        if t_eq(&cx.ir, &k, "p")? {
                            parts.push(cx.ir.str_or(node(&k)?, TEXT, "")?.to_string());
                        }
                    }
                    if nonws_len(&parts.join(" ")) < 150 {
                        all_long = false;
                        break;
                    }
                    for k in kid_vals(&cx.ir, c)? {
                        if !(t_eq(&cx.ir, &k, "p")? && !cx.ir.gtruthy(node(&k)?, HEADING)) {
                            all_long = false;
                            break;
                        }
                    }
                    if !all_long {
                        break;
                    }
                }
                if all_long {
                    drawn = true;
                }
            }
            if !drawn && nc == 1 && nr >= 2 && cx.hc.fmt_is("epub") && cx.hc.on("epub1colth")? && cells.iter().any(|c| cx.ir.gtruthy(*c, HEADER)) && full.len() >= 2 {
                drawn = true;
            }
            if !drawn && cx.ir.gtruthy(b, sym("ruled")) && cx.hc.on("ruledtab")? && full.len() >= 2 && (nr == 1 || nc == 1) {
                drawn = true;
            }
            if !drawn && nc == 1 && !nested && cx.hc.fmt_in(&["docx", "doc", "odt", "rtf"]) && cx.hc.on("ruledlist")? && super::p1_misc::ruled_list(&cx.ir, b)? {
                drawn = true;
            }
            if !drawn && nc == 1 && nr >= 2 && !nested && cx.hc.fmt_in(&["docx", "doc", "odt", "rtf"]) && cx.hc.on("formbox")? && super::p1_misc::box_with_heads(&cx.ir, b)? {
                drawn = true;
            }
            if drawn {
                fire_cells(&cx.ir, &full.iter().take(6).copied().collect::<Vec<_>>())?;
                out.push(Val::Node(b));
                continue;
            }
            if cx.ir.gtruthy(b, SLIDE_GRID) && cx.hc.on("slidegrid")? && cells.len() > 1 && !full.is_empty() && (nr >= 3 || max_per_row.unwrap() >= 2) {
                out.push(Val::Node(b));
                continue;
            }
            if cx.hc.on("captab")? && full.len() == 1 && fmt_text_family(cx) {
                let nb = nonblank_kids(&cx.ir, full[0])?;
                if nb.len() == 1 && rx::is_match(srx(103), &cell_text(&cx.ir, full[0])?)? && clen(&cell_text(&cx.ir, full[0])?) <= 150 {
                    let k1 = nb[0];
                    let c0 = full[0];
                    if cx.hc.on("tabpart")? && nr == 1 && nc == 1 && t_eq(&cx.ir, &Val::Node(k1), "p")? && cx.ir.gtruthy(c0, SHADE) && band_visible(&cx.ir, c0, k1)? && banner_bold(cx, c0, k1)? && !cx.ir.gtruthy(k1, LIST) {
                        let n = cx.ir.dict_copy(k1);
                        cx.ir.set(n, _BANNER, Val::Bool(true));
                        let ct = cell_text(&cx.ir, c0)?;
                        cx.ir.set(n, TEXT, vstr(&ct));
                        out.push(Val::Node(n));
                        continue;
                    }
                    out.push(Val::Node(b));
                    continue;
                }
            }
            if cells.len() == 1 || nr == 1 || nc == 1 || frame || full.is_empty() {
                let mut srt: Vec<(i64, i64, NId)> = vec![];
                for &c in &full {
                    srt.push((cx.ir.req_int(c, R)?, cx.ir.req_int(c, C)?, c));
                }
                srt.sort_by_key(|x| (x.0, x.1));
                let mut kids: Vec<Val> = vec![];
                for (_, _, c) in &srt {
                    kids.extend(kid_vals(&cx.ir, *c)?);
                }
                let mut bn = None;
                if cx.hc.on("bandnote")? && nr == 1 && full.len() == 2 && !nested && cx.hc.fmt_in(&["hwp", "hwpx"]) {
                    let mut sorted = full.clone();
                    let mut keyed = vec![];
                    for &c in &sorted {
                        keyed.push((cx.ir.req_int(c, C)?, c));
                    }
                    keyed.sort_by_key(|x| x.0);
                    sorted = keyed.into_iter().map(|x| x.1).collect();
                    let mut parts: Vec<Vec<NId>> = vec![];
                    for &c in &sorted {
                        let mut v = vec![];
                        for k in kid_vals(&cx.ir, c)? {
                            if !t_eq(&cx.ir, &k, "p")? || !strip(cx.ir.str_or(node(&k)?, TEXT, "")?).is_empty() {
                                v.push(node(&k)?);
                            }
                        }
                        parts.push(v);
                    }
                    bn = super::p1_misc::with_note(&mut cx.ir, &parts[0], &parts[1])?;
                    if let Some(b_) = &bn {
                        let mut label = vec![];
                        for k in kid_vals(&cx.ir, sorted[0])? {
                            if t_eq(&cx.ir, &k, "p")? && !strip(cx.ir.req_str(node(&k)?, TEXT)?).is_empty() {
                                label.push(node(&k)?);
                            }
                        }
                        let c0 = cx.ir.dict_copy(sorted[0]);
                        let l0 = cx.ir.node_list(&label);
                        cx.ir.set(c0, KIDS, Val::List(l0));
                        let c1 = cx.ir.dict_copy(sorted[1]);
                        let l1 = cx.ir.node_list(&[b_.1]);
                        cx.ir.set(c1, KIDS, Val::List(l1));
                        full = vec![c0, c1];
                        kids = kid_vals(&cx.ir, c0)?;
                        kids.extend(kid_vals(&cx.ir, c1)?);
                    }
                }
                let mut kind = if frame && nr > 1 && nc > 1 { "frame".to_string() } else { format!("table{}x{}", nr, nc) };
                let mj = {
                    let mut r = cx.hc.on("mastjoin")? && cx.hc.fmt_in(&["hwp", "hwpx"]) && nr == 1 && full.len() >= 4;
                    if r {
                        let mut all_p = true;
                        'm1: for &c in &full {
                            for k in kid_vals(&cx.ir, c)? {
                                if !t_eq(&cx.ir, &k, "p")? {
                                    all_p = false;
                                    break 'm1;
                                }
                            }
                        }
                        r = all_p && text_sum(&cx.ir, &full, false)? <= 160;
                    }
                    if r {
                        let mut m2 = cx.hc.on("mastjoin2")?;
                        if !m2 {
                            m2 = true;
                            for &c in &full {
                                if !(kids_len(&cx.ir, c)? == 1 && !first_kid_text_has_nl(&cx.ir, c)?) {
                                    m2 = false;
                                    break;
                                }
                            }
                        }
                        r = m2;
                    }
                    r
                };
                let mut row1_cond = false;
                if !mj && nr == 1 && full.len() > 1 {
                    let mut all1 = true;
                    for &c in &full {
                        if !(kids_len(&cx.ir, c)? == 1 && t_eq(&cx.ir, &cx.ir.list(kids_list(&cx.ir, c)?)[0].clone(), "p")? && !first_kid_text_has_nl(&cx.ir, c)?) {
                            all1 = false;
                            break;
                        }
                    }
                    if all1 {
                        let mut s = 0usize;
                        for &c in &full {
                            s += text_len(&cx.ir, node(&cx.ir.list(kids_list(&cx.ir, c)?)[0].clone())?)?;
                        }
                        row1_cond = s <= 120;
                    }
                }
                if mj || row1_cond {
                    let k00 = node(&cx.ir.list(kids_list(&cx.ir, full[0])?)[0].clone())?;
                    let p0 = cx.ir.dict_copy(k00);
                    let mut mj2 = false;
                    if mj {
                        let mut all1 = true;
                        for &c in &full {
                            if !(kids_len(&cx.ir, c)? == 1 && !first_kid_text_has_nl(&cx.ir, c)?) {
                                all1 = false;
                                break;
                            }
                        }
                        mj2 = !all1;
                    }
                    let mut full2 = full.clone();
                    if mj {
                        let mut parts: Vec<String> = vec![];
                        for &c in &full {
                            for k in kid_vals(&cx.ir, c)? {
                                let t = cx.ir.str_or(node(&k)?, TEXT, "")?;
                                if !strip(t).is_empty() {
                                    parts.push(strip(&ws_collapse(t)).to_string());
                                }
                            }
                        }
                        cx.ir.set(p0, TEXT, vstr(&parts.join(" ")));
                        full2 = vec![];
                        for &c in &full {
                            let mut tx = vec![];
                            for k in kid_vals(&cx.ir, c)? {
                                tx.push(cx.ir.str_or(node(&k)?, TEXT, "")?.to_string());
                            }
                            let first = node(&cx.ir.list(kids_list(&cx.ir, c)?)[0].clone())?;
                            let nk = cx.ir.dict_copy(first);
                            cx.ir.set(nk, TEXT, vstr(&tx.join(" ")));
                            let kl = cx.ir.node_list(&[nk]);
                            let nc_ = cx.ir.dict_copy(c);
                            cx.ir.set(nc_, KIDS, Val::List(kl));
                            full2.push(nc_);
                        }
                    } else {
                        let mut parts = vec![];
                        for &c in &full {
                            let k0 = node(&cx.ir.list(kids_list(&cx.ir, c)?)[0].clone())?;
                            parts.push(strip(cx.ir.req_str(k0, TEXT)?).to_string());
                        }
                        cx.ir.set(p0, TEXT, vstr(&parts.join(" ")));
                    }
                    cx.ir.pop(p0, LIST);
                    let mut sts: Vec<NId> = vec![];
                    for &c in &full2 {
                        let k0 = node(&cx.ir.list(kids_list(&cx.ir, c)?)[0].clone())?;
                        sts.push(style_or_empty_node(&mut cx.ir, k0)?);
                    }
                    let big = pick_style(&cx.ir, &sts, true)?;
                    let bold = if cx.hc.on("row1bold")? && fmt_text_family(cx) { all_bold(&cx.ir, &sts) } else { any_bold(&cx.ir, &sts) };
                    let ns = cx.ir.dict_copy(big);
                    cx.ir.set(ns, BOLD, Val::Bool(bold));
                    cx.ir.set(p0, STYLE, Val::Node(ns));
                    cx.ir.set(p0, BANNER, Val::Bool(true));
                    if mj && (cx.hc.fmt_is("hwp") || mj2) {
                        let small = pick_style(&cx.ir, &sts, false)?;
                        let ns2 = cx.ir.dict_copy(small);
                        cx.ir.set(ns2, BOLD, Val::Bool(false));
                        cx.ir.set(p0, STYLE, Val::Node(ns2));
                        cx.ir.pop(p0, BANNER);
                    }
                    if mj {
                        cx.ir.set(p0, MASTHEAD, Val::Bool(true));
                    }
                    kids = vec![Val::Node(p0)];
                    kind = "row1".to_string();
                } else if nr == 1 && kids.len() == 1 && t_eq(&cx.ir, &kids[0], "p")? && cx.ir.gtruthy(b, MERGED_INVISIBLE) {
                    let k0 = node(&kids[0])?;
                    let n = cx.ir.dict_copy(k0);
                    cx.ir.set(n, BANNER, Val::Bool(true));
                    kids = vec![Val::Node(n)];
                    kind = "row1".to_string();
                }
                if cx.hc.on("degband")? && !nested && nc == 1 && nr >= 2 && cx.hc.fmt_in(&["docx", "odt", "rtf"]) && kind.starts_with("table") && !full.is_empty() && cx.ir.req_int(full[0], R)? == 0 {
                    let c0 = full[0];
                    let k0s = nonblank_kids(&cx.ir, c0)?;
                    if k0s.len() == 1 && t_eq(&cx.ir, &Val::Node(k0s[0]), "p")? && cx.ir.gtruthy(c0, SHADE) && band_visible(&cx.ir, c0, k0s[0])? && banner_bold(cx, c0, k0s[0])? && !cx.ir.gtruthy(k0s[0], LIST) {
                        let txt = match cx.ir.get(k0s[0], TEXT) {
                            None | Some(Val::None) => String::new(),
                            Some(Val::Str(s)) => s.to_string(),
                            Some(v) => {
                                if cx.ir.truthy(v) {
                                    return bail("text type");
                                }
                                String::new()
                            }
                        };
                        let st = strip(&txt);
                        if clen(st) <= 100 && !st.contains('\n') {
                            let mut nk: Vec<Val> = vec![];
                            for k in &kids {
                                let kn = node(k)?;
                                if kn == k0s[0] {
                                    let n = cx.ir.dict_copy(kn);
                                    cx.ir.set(n, _BANNER, Val::Bool(true));
                                    cx.ir.set(n, _DEGBAND, Val::Bool(true));
                                    let sty = style_or_empty_node(&mut cx.ir, kn)?;
                                    let ns = cx.ir.dict_copy(sty);
                                    cx.ir.set(ns, BOLD, Val::Bool(true));
                                    cx.ir.set(n, STYLE, Val::Node(ns));
                                    nk.push(Val::Node(n));
                                } else {
                                    nk.push(k.clone());
                                }
                            }
                            kids = nk;
                        }
                    }
                }
                if nr == 1 && !nested && cx.hc.fmt_in(&["hwp", "hwpx"]) && cx.hc.on("bands")? {
                    super::p1_hwp::band_class(cx, &kids, &full, &kind)?;
                }
                fire_cells(&cx.ir, &full.iter().take(6).copied().collect::<Vec<_>>())?;
                if let Some((above, _, below)) = &bn {
                    let mut all: Vec<Val> = above.iter().map(|k| Val::Node(*k)).collect();
                    all.append(&mut kids);
                    all.extend(below.iter().map(|k| Val::Node(*k)));
                    kids = all;
                }
                let kl = cx.ir.new_list(kids);
                let page = cx.ir.get(b, PAGE).cloned().unwrap_or(Val::None);
                let cap = cx.ir.get(b, CAPTION).cloned().unwrap_or(Val::None);
                let bx = cx.ir.new_node(vec![(T, vstr("box")), (KIDS, Val::List(kl)), (PAGE, page), (FROM, vstr(&kind)), (CAPTION, cap)]);
                out.push(Val::Node(bx));
                continue;
            }
        } else if t_eq(&cx.ir, bv, "box")? {
            let kl = kids_list(&cx.ir, b)?;
            let nk = degen_tables(cx, kl, false)?;
            cx.ir.set(b, KIDS, Val::List(nk));
        }
        out.push(Val::Node(b));
    }
    Ok(cx.ir.new_list(out))
}

pub(super) fn rx30_sub_space(s: &str) -> String {
    ws_collapse(s)
}
fn style_list_depth(cx: &mut Cx, blocks: LId) -> R<()> {
    use crate::tir::sym::sym;
    let mut ps = vec![];
    iter_paras(&cx.ir, blocks, true, &mut ps)?;
    let rx = crate::e2e_ppt::px::Rx(r"^(?P<n>.*\D)\s*(?P<d>[2-9])$", 0);
    for (b, _) in ps {
        let ir = &cx.ir;
        let Some(Val::Node(li)) = ir.get(b, sym("list")) else { continue };
        let li = *li;
        if !ir.gtruthy(li, sym("explicit")) || ir.gtruthy(li, sym("level")) {
            continue;
        }
        let zero = match ir.get(b, sym("nkey")) {
            Some(Val::Tuple(t)) if t.len() > 1 => matches!(t[1], Val::Int(0)),
            Some(Val::List(l)) if ir.list(*l).len() > 1 => matches!(ir.list(*l)[1], Val::Int(0)),
            Some(v) if ir.truthy(v) => return bail("nkey type"),
            _ => true,
        };
        if !zero {
            continue;
        }
        let name: Vec<char> = pinfo_style_name(ir, b)?.chars().collect();
        if let Some(m) = rx.ex(&name, 0, crate::structure::re::Mode::Match)? {
            let d = name[m[4] as usize].to_digit(10).unwrap_or(2) as i64;
            cx.ir.set(li, sym("level"), Val::Int(d - 1));
        }
    }
    Ok(())
}
pub(super) fn pinfo_style_name(ir: &Ir, k: NId) -> R<String> {
    let pi = match ir.get(k, PINFO) {
        None | Some(Val::None) => return Ok(String::new()),
        Some(Val::Node(p)) => *p,
        Some(v) => {
            if ir.truthy(v) {
                return bail("pinfo type");
            }
            return Ok(String::new());
        }
    };
    match ir.get(pi, STYLE_NAME) {
        None | Some(Val::None) => Ok(String::new()),
        Some(Val::Str(s)) => Ok(s.to_string()),
        Some(v) => {
            if ir.truthy(v) {
                bail("style_name type")
            } else {
                Ok(String::new())
            }
        }
    }
}
pub(super) fn headstyle(ir: &Ir, k: NId) -> R<bool> {
    rx::is_search(srx(S::HEADSTYLE_RE), &pinfo_style_name(ir, k)?)
}
pub(super) fn outline_or_headstyle(ir: &Ir, k: NId) -> R<bool> {
    Ok(ir.gtruthy(k, OUTLINE) || headstyle(ir, k)?)
}
pub(super) fn py_lower_ascii(s: &str) -> R<String> {
    if !s.is_ascii() {
        return bail("lower non-ascii");
    }
    Ok(s.to_ascii_lowercase())
}
pub(super) fn str_or_empty(ir: &Ir, n: NId, k: Sym) -> R<String> {
    match ir.get(n, k) {
        None | Some(Val::None) => Ok(String::new()),
        Some(Val::Str(s)) => Ok(s.to_string()),
        Some(v) => {
            if ir.truthy(v) {
                bail("str type")
            } else {
                Ok(String::new())
            }
        }
    }
}
pub(super) fn rows_nodes(ir: &Ir, rows: &[LId]) -> R<Vec<Vec<NId>>> {
    rows.iter().map(|r| ir.nodes_of(*r)).collect()
}
pub(super) fn has_content_row(ir: &Ir, r: &[NId]) -> R<bool> {
    for &c in r {
        if has_content(ir, c)? {
            return Ok(true);
        }
    }
    Ok(false)
}
pub fn shade_banner(cx: &mut Cx, rows: &[Vec<NId>], ri: usize, cell: NId, k: NId, nc: i64) -> R<bool> {
    let ok_fmt = cx.hc.fmt_in(&["docx", "odt"]) || (cx.hc.fmt_is("rtf") && cx.hc.on("rtfshade")?);
    if ri != 0 || !ok_fmt || !cx.ir.gtruthy(cell, SHADE) || rows.len() < 2 {
        return Ok(false);
    }
    if cx.hc.on("bandlum")? && !band_visible(&cx.ir, cell, k)? {
        return Ok(false);
    }
    if !banner_bold(cx, cell, k)? || cx.ir.gtruthy(k, LIST) {
        return Ok(false);
    }
    let rest = &rows[1..];
    let mut nfull: Vec<usize> = vec![];
    for r in rest {
        let mut n = 0;
        for &c in r {
            if has_content(&cx.ir, c)? {
                n += 1;
            }
        }
        nfull.push(n);
    }
    if !(rest.len() >= 2 || (rest.len() == 1 && nfull[0] >= 3)) {
        return Ok(false);
    }
    let mut nban = 0;
    for r in rest {
        let mut f: Vec<NId> = vec![];
        for &c in r {
            if has_content(&cx.ir, c)? {
                f.push(c);
            }
        }
        if f.len() == 1 && cx.ir.gtruthy(f[0], SHADE) && cx.ir.req_int(f[0], CS)? >= nc {
            let blocked = cx.hc.on("bandhead")? && py_lower_ascii(&str_or_empty(&cx.ir, f[0], SHADE)?)? != py_lower_ascii(&str_or_empty(&cx.ir, cell, SHADE)?)?;
            if !blocked {
                let ks2 = nonblank_kids(&cx.ir, f[0])?;
                if ks2.len() == 1 && t_eq(&cx.ir, &Val::Node(ks2[0]), "p")? && banner_bold(cx, f[0], ks2[0])? {
                    let t = strip(cx.ir.str_or(ks2[0], TEXT, "")?).to_string();
                    if clen(&t) <= 150 && !rx::is_search(srx(S::SENT_END), &t)? {
                        nban += 1;
                    }
                }
            }
        }
    }
    Ok(nban < 2)
}
pub(super) fn py_round_half_even(x: f64) -> f64 {
    x.round_ties_even()
}
pub fn bold_band(cx: &mut Cx, rows: &[Vec<NId>], ri: usize, cell: NId, k: NId, _nc: i64) -> R<bool> {
    if !cx.hc.fmt_in(&["docx", "doc"]) || !(0 < ri && ri + 1 < rows.len()) || cx.ir.gtruthy(k, LIST) {
        return Ok(false);
    }
    let sz = style_get(&cx.ir, k, SIZE)?;
    let t = strip(&ws_collapse(cx.ir.str_or(k, TEXT, "")?)).to_string();
    let bold = match style_get(&cx.ir, k, BOLD)? {
        Some(v) => cx.ir.truthy(&v),
        None => false,
    };
    let szt = match &sz {
        Some(v) => cx.ir.truthy(v),
        None => false,
    };
    if !bold || !szt || !(2..=80).contains(&clen(&t)) || rx::is_search(srx(S::SENT_END), &t)? || t.ends_with(':') || t.ends_with('：') || rx::is_full(srx(164), &t)? {
        return Ok(false);
    }
    let sz = numf(sz.as_ref().unwrap())?;
    let mut above = false;
    for r in &rows[..ri] {
        if has_content_row(&cx.ir, r)? {
            above = true;
            break;
        }
    }
    if !above {
        return Ok(false);
    }
    let mut below = false;
    for r in &rows[ri + 1..] {
        if has_content_row(&cx.ir, r)? {
            below = true;
            break;
        }
    }
    if !below {
        return Ok(false);
    }
    let mut cnt: Vec<(f64, i64)> = vec![];
    let mut mx = 0.0f64;
    for r2 in rows {
        for &c in r2 {
            if c == cell {
                continue;
            }
            for kk in kid_vals(&cx.ir, c)? {
                if t_eq(&cx.ir, &kk, "p")? {
                    let kn = node(&kk)?;
                    let tx = strip(cx.ir.str_or(kn, TEXT, "")?).to_string();
                    if !tx.is_empty() {
                        if let Some(zv) = style_get(&cx.ir, kn, SIZE)? {
                            if cx.ir.truthy(&zv) {
                                let z = numf(&zv)?;
                                let key = py_round_half_even(z * 2.0) / 2.0;
                                match cnt.iter_mut().find(|e| e.0 == key) {
                                    Some(e) => e.1 += clen(&tx) as i64,
                                    None => cnt.push((key, clen(&tx) as i64)),
                                }
                                if z > mx {
                                    mx = z;
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    if cnt.is_empty() {
        return Ok(false);
    }
    let mut mode = cnt[0];
    for e in &cnt[1..] {
        if e.1 > mode.1 {
            mode = *e;
        }
    }
    let mode = mode.0;
    Ok(sz >= mode * 1.1 && sz >= mode + 1.0 && sz >= mx - 0.01)
}
pub(super) fn edge_trim(cx: &mut Cx, mut seg: Vec<Vec<NId>>, lead: bool, trail: bool, trail1: bool) -> R<Vec<Vec<NId>>> {
    fn emptyrow(ir: &Ir, r: &[NId], one: bool) -> R<bool> {
        if r.is_empty() {
            return Ok(false);
        }
        if has_content_row(ir, r)? {
            return Ok(false);
        }
        for &c in r {
            if ir.req_int(c, RS)? != 1 {
                return Ok(false);
            }
        }
        Ok(!one || r.len() == 1)
    }
    if lead {
        while seg.len() > 1 && emptyrow(&cx.ir, &seg[0], false)? {
            seg.remove(0);
        }
    }
    if trail || trail1 {
        while seg.len() > 1 && emptyrow(&cx.ir, &seg[seg.len() - 1], !trail)? {
            seg.pop();
        }
    }
    let mut out = vec![];
    for (i, r) in seg.iter().enumerate() {
        let mut row = vec![];
        for &c in r {
            let n = cx.ir.dict_copy(c);
            cx.ir.set(n, R, Val::Int(i as i64));
            row.push(n);
        }
        out.push(row);
    }
    Ok(out)
}
pub(super) fn row_flat_kids(ir: &Ir, kids: &[Val]) -> R<Option<Vec<NId>>> {
    let mut out = vec![];
    for k in kids {
        let kn = node(k)?;
        if t_eq(ir, k, "p")? {
            if !strip(ir.str_or(kn, TEXT, "")?).is_empty() {
                out.push(kn);
            }
        } else if t_eq(ir, k, "figure")? {
            out.push(kn);
        } else if t_eq(ir, k, "box")? {
            let kl = ir.req_list(kn, KIDS)?;
            match row_flat_kids(ir, &ir.list(kl).clone())? {
                None => return Ok(None),
                Some(s) => out.extend(s),
            }
        } else {
            return Ok(None);
        }
    }
    Ok(Some(out))
}
pub(super) fn compact_cols(cx: &mut Cx, rows: Vec<Vec<NId>>, keep: bool) -> R<(Vec<Vec<NId>>, i64)> {
    let mut cells: Vec<NId> = vec![];
    for r in &rows {
        cells.extend(r.iter().copied());
    }
    if cells.is_empty() {
        return Ok((rows, 0));
    }
    if keep {
        let mut m = i64::MIN;
        for &c in &cells {
            m = m.max(cx.ir.req_int(c, C)? + cx.ir.req_int(c, CS)?);
        }
        return Ok((rows, m));
    }
    let mut used: Vec<i64> = vec![];
    for &c in &cells {
        used.push(cx.ir.req_int(c, C)?);
        used.push(cx.ir.req_int(c, C)? + cx.ir.req_int(c, CS)?);
    }
    used.sort();
    used.dedup();
    let idx = |b: i64| used.iter().position(|x| *x == b).unwrap() as i64;
    let mut out = vec![];
    for r in &rows {
        let mut row = vec![];
        for &c in r {
            let (cc, cs) = (cx.ir.req_int(c, C)?, cx.ir.req_int(c, CS)?);
            let (a, b) = (idx(cc), idx(cc + cs));
            let n = cx.ir.dict_copy(c);
            cx.ir.set(n, C, Val::Int(a));
            cx.ir.set(n, CS, Val::Int(b - a));
            row.push(n);
        }
        out.push(row);
    }
    Ok((out, used.len() as i64 - 1))
}
pub(super) enum Cut {
    One(NId),
    Many(Vec<Val>),
}
pub(super) fn row_span_set(ir: &Ir, rows: &[Vec<NId>]) -> R<Vec<bool>> {
    let n = rows.len() as i64;
    let mut s = vec![false; rows.len()];
    for r2 in rows {
        for &c in r2 {
            let (r, rs) = (ir.req_int(c, R)?, ir.req_int(c, RS)?);
            let lo = (r + 1).max(0);
            let hi = (r + rs).min(n);
            let mut i = lo;
            while i < hi {
                s[i as usize] = true;
                i += 1;
            }
        }
    }
    Ok(s)
}
pub fn lift_head_rows(cx: &mut Cx, blocks: LId) -> R<LId> {
    let bl: Vec<Val> = cx.ir.list(blocks).clone();
    let mut out: Vec<Val> = vec![];
    for bv in &bl {
        let b = node(bv)?;
        if t_eq(&cx.ir, bv, "box")? {
            let kl = kids_list(&cx.ir, b)?;
            let nk = lift_head_rows(cx, kl)?;
            cx.ir.set(b, KIDS, Val::List(nk));
        }
        if !t_eq(&cx.ir, bv, "table")? || cx.ir.list(cx.ir.req_list(b, ROWS)?).len() < 2 {
            out.push(bv.clone());
            continue;
        }
        let rows_l = rows_lists(&cx.ir, b)?;
        let rows = rows_nodes(&cx.ir, &rows_l)?;
        let all_cells: Vec<NId> = rows.iter().flatten().copied().collect();
        let nc = ncols_or(&cx.ir, b, &all_cells, false)?;
        let spn = row_span_set(&cx.ir, &rows)?;
        let mut cuts: Vec<(usize, Cut)> = vec![];
        let mut fwr: Vec<bool> = vec![];
        for r in &rows {
            let mut fc: Vec<NId> = vec![];
            for &c in r {
                if has_content(&cx.ir, c)? {
                    fc.push(c);
                }
            }
            fwr.push(fc.len() == 1 && cx.ir.req_int(fc[0], CS)? >= nc && cx.ir.req_int(fc[0], RS)? == 1);
        }
        let mut fwrun: Vec<i64> = vec![0; rows.len()];
        {
            let mut a = 0usize;
            while a < rows.len() {
                if fwr[a] {
                    let mut bb = a;
                    while bb + 1 < rows.len() && fwr[bb + 1] {
                        bb += 1;
                    }
                    for x in a..=bb {
                        fwrun[x] = (bb - a + 1) as i64;
                    }
                    a = bb + 1;
                } else {
                    a += 1;
                }
            }
        }
        let hf: std::collections::HashMap<usize, NId> = if cx.hc.on("hwxheadfoot")? && cx.hc.fmt_is("hwpx") { super::fam_f1h::hf_runs(cx, &rows, nc)? } else { std::collections::HashMap::new() };
        let mut hf = hf;
        if !hf.is_empty() && cx.ir.gtruthy(b, sym("_inbody")) {
            for ri in 0..rows.len() {
                if !hf.contains_key(&ri) {
                    continue;
                }
                let mut fc: Vec<NId> = vec![];
                for &c in &rows[ri] {
                    if has_content(&cx.ir, c)? {
                        fc.push(c);
                    }
                }
                if fc.len() == 1 {
                    let ps = kid_vals(&cx.ir, fc[0])?;
                    if super::p1_title::keep_row(&cx.ir, b, &rows, &ps, ri)? {
                        hf.remove(&ri);
                    }
                }
            }
        }
        let mut frc: Vec<bool> = vec![false; rows.len()];
        for (ri, row) in rows.iter().enumerate() {
            if let Some(&hk) = hf.get(&ri) {
                if super::fam_f1h::lh_hf_cut(cx, &rows, ri, hk, nc, &mut cuts, &mut frc)? {
                    continue;
                }
            }
            let mut full: Vec<NId> = vec![];
            for &c in row {
                if has_content(&cx.ir, c)? {
                    full.push(c);
                }
            }
            if cx.hc.on("tabheadnum2")? && full.len() == 2 && row.len() == 2 && (ri > 0 || cx.hc.on("tabheadnum0")?) && ri + 1 < rows.len() {
                let (c0, c1) = (full[0], full[1]);
                let k0 = nonblank_kids(&cx.ir, c0)?;
                let k1 = nonblank_kids(&cx.ir, c1)?;
                let mut ok = cx.ir.req_int(c0, CS)? + cx.ir.req_int(c1, CS)? >= nc && cx.ir.req_int(c0, RS)? == 1 && cx.ir.req_int(c1, RS)? == 1 && k0.len() == 1 && t_eq(&cx.ir, &Val::Node(k0[0]), "p")? && !k1.is_empty();
                if ok {
                    for &k in &k1 {
                        if !t_eq(&cx.ir, &Val::Node(k), "p")? {
                            ok = false;
                            break;
                        }
                    }
                }
                if ok {
                    ok = rx::is_full(srx(167), strip(cx.ir.str_or(k0[0], TEXT, "")?))?
                        && outline_or_headstyle(&cx.ir, k1[0])?
                        && outline_or_headstyle(&cx.ir, k0[0])?
                        && (2..=150).contains(&clen(strip(cx.ir.str_or(k1[0], TEXT, "")?)))
                        && !spn[ri];
                }
                if ok {
                    let h = cx.ir.dict_copy(k1[0]);
                    let t0 = strip(cx.ir.req_str(k0[0], TEXT)?).to_string();
                    let t1 = strip(cx.ir.req_str(k1[0], TEXT)?).to_string();
                    cx.ir.set(h, TEXT, vstr(&format!("{} {}", t0, t1)));
                    cx.ir.pop(h, LIST);
                    let mut lst = vec![Val::Node(h)];
                    lst.extend(k1[1..].iter().map(|k| Val::Node(*k)));
                    cuts.push((ri, Cut::Many(lst)));
                }
                continue;
            }
            if cx.hc.on("tabhead3")? && full.len() >= 2 && full.len() == row.len() && {
                let mut s = 0;
                for &c in row {
                    s += cx.ir.req_int(c, CS)?;
                }
                s >= nc
            } && {
                let mut a = true;
                for &c in row {
                    if cx.ir.req_int(c, RS)? != 1 {
                        a = false;
                        break;
                    }
                }
                a
            } && !spn[ri]
            {
                let figonly = |ir: &Ir, c: NId| -> R<bool> {
                    let kv = kid_vals(ir, c)?;
                    let mut all = true;
                    for k in &kv {
                        let isfig = t_eq(ir, k, "figure")?;
                        if !(isfig || (t_eq(ir, k, "p")? && strip(ir.str_or(node(k)?, TEXT, "")?).is_empty())) {
                            all = false;
                            break;
                        }
                    }
                    if !all {
                        return Ok(false);
                    }
                    for k in &kv {
                        if t_eq(ir, k, "figure")? {
                            return Ok(true);
                        }
                    }
                    Ok(false)
                };
                let mut txc: Vec<NId> = vec![];
                let mut nfig = 0;
                for &c in &full {
                    if !figonly(&cx.ir, c)? {
                        txc.push(c);
                    }
                }
                for &c in &full {
                    if figonly(&cx.ir, c)? {
                        nfig += 1;
                    }
                }
                if txc.len() == 1 && full.len() - 1 == nfig {
                    let ks3 = nonblank_kids(&cx.ir, txc[0])?;
                    let mut okk = (1..=3).contains(&ks3.len());
                    if okk {
                        for &k in &ks3 {
                            if !(t_eq(&cx.ir, &Val::Node(k), "p")? && outline_or_headstyle(&cx.ir, k)?) {
                                okk = false;
                                break;
                            }
                        }
                    }
                    if okk {
                        let mut parts = vec![];
                        for &k in &ks3 {
                            parts.push(strip(&rx30_sub_space(cx.ir.str_or(k, TEXT, "")?)).to_string());
                        }
                        let txt3 = strip(&parts.join(" ")).to_string();
                        if (2..=150).contains(&clen(&txt3)) && !rx::is_search(srx(S::SENT_END), &txt3)? && !cx.ir.gtruthy(ks3[0], LIST) {
                            let h3 = cx.ir.dict_copy(ks3[0]);
                            cx.ir.set(h3, TEXT, vstr(&txt3));
                            let mut lst: Vec<Val> = vec![];
                            for c in sorted_by_c(&cx.ir, &row.iter().map(|c| Val::Node(*c)).collect::<Vec<_>>())? {
                                if c == txc[0] {
                                    lst.push(Val::Node(h3));
                                } else {
                                    for k in kid_vals(&cx.ir, c)? {
                                        if t_eq(&cx.ir, &k, "figure")? {
                                            lst.push(k);
                                        }
                                    }
                                }
                            }
                            cuts.push((ri, Cut::Many(lst)));
                            continue;
                        }
                    }
                }
            }
            if super::fam_f1h::lh_hwp_branches(cx, b, &rows, ri, row, &full, nc, &spn, &fwrun, &mut cuts, &mut frc)? {
                continue;
            }
            let mut rmin = i64::MAX;
            for &c in row {
                rmin = rmin.min(cx.ir.req_int(c, C)?);
            }
            let part = if cx.hc.on("tabpart")? && ri == 0 && full.len() == 1 {
                let f0 = full[0];
                if cx.ir.req_int(f0, CS)? < nc && cx.ir.gtruthy(f0, SHADE) && cx.ir.req_int(f0, C)? == rmin && row.iter().all(|c| cx.ir.gtruthy(*c, SHADE)) {
                    cx.hc.fmt_in(&["docx", "odt", "rtf"])
                } else {
                    false
                }
            } else {
                false
            };
            let relax = full.len() == 1 && cx.hc.on("tabboldband")? && cx.hc.fmt_in(&["docx", "doc"]) && {
                let f0 = full[0];
                if cx.ir.req_int(f0, CS)? < nc {
                    let mut s = 0;
                    for &c in row {
                        if c != f0 {
                            s += cx.ir.req_int(c, CS)?;
                        }
                    }
                    let mut all1 = true;
                    for &c in row {
                        if cx.ir.req_int(c, RS)? != 1 {
                            all1 = false;
                            break;
                        }
                    }
                    cx.ir.req_int(f0, CS)? + s >= nc && all1 && cx.ir.req_int(f0, C)? == rmin
                } else {
                    false
                }
            };
            if full.len() != 1 {
                continue;
            }
            let f0 = full[0];
            if (nc < 2 && !cx.ir.gtruthy(b, sym("_nc_ok"))) || (cx.ir.req_int(f0, CS)? < nc && !part && !relax) || cx.ir.req_int(f0, RS)? != 1 {
                continue;
            }
            let ks = nonblank_kids(&cx.ir, f0)?;
            if ks.len() != 1 || !t_eq(&cx.ir, &Val::Node(ks[0]), "p")? {
                continue;
            }
            let k = ks[0];
            if relax && cx.ir.req_int(f0, CS)? < nc && !part && !(cx.hc.on("tabboldband")? && bold_band(cx, &rows, ri, f0, k, nc)?) {
                continue;
            }
            let txt = strip(&rx30_sub_space(cx.ir.str_or(k, TEXT, "")?)).to_string();
            let marked = cx.ir.gtruthy(k, OUTLINE) || cx.ir.gtruthy(k, sym("_tocref")) || headstyle(&cx.ir, k)?;
            if !marked && !(cx.hc.on("tabshade")? && shade_banner(cx, &rows, ri, f0, k, nc)?) && !(cx.hc.on("tabboldband")? && bold_band(cx, &rows, ri, f0, k, nc)?) {
                continue;
            }
            if part && (txt.trim_end_matches(is_space).ends_with(':') || txt.trim_end_matches(is_space).ends_with('：')) {
                continue;
            }
            let bhend = cx.hc.on("bandhead")? && ri == 0 && txt.ends_with('.') && {
                let t1 = &txt[..txt.len() - 1];
                !rx::is_search(srx(S::SENT_END), t1)?
            } && crate::util::split_ws_count(&txt) >= 3
                && !(cx.ir.gtruthy(k, OUTLINE) || headstyle(&cx.ir, k)?)
                && {
                    let mut anyx = false;
                    for x in &out {
                        let xn = node(x)?;
                        let xt = cx.ir.req(xn, T)?.clone();
                        let isp = matches!(&xt, Val::Str(s) if &**s == "p");
                        let isf = matches!(&xt, Val::Str(s) if &**s == "figure");
                        let notpf = !(isp || isf);
                        let role_hf = matches!(cx.ir.get(xn, ROLE), Some(Val::Str(r)) if &**r == "header" || &**r == "footer");
                        if notpf || (isp && !strip(cx.ir.str_or(xn, TEXT, "")?).is_empty() && !role_hf) {
                            anyx = true;
                            break;
                        }
                    }
                    !anyx
                };
            let n = clen(&txt);
            if n > 150 || n < 2 || (rx::is_search(srx(S::SENT_END), &txt)? && !bhend) || (cx.ir.gtruthy(k, LIST) && !cx.hc.on("tabheadnum")?) {
                continue;
            }
            if spn[ri] {
                continue;
            }
            let kk = cx.ir.dict_copy(k);
            if bhend {
                cx.ir.set(kk, sym("_bnd"), Val::Bool(true));
            }
            if ri == 0 && !marked_no_tocref(&cx.ir, k)? {
                if cx.hc.on("tabpart")? {
                    cx.ir.set(kk, _BANNER, Val::Bool(true));
                }
                cx.ir.set(kk, sym("_shcut"), Val::Bool(true));
                if cx.hc.on("tabdark")? && !matches!(style_get(&cx.ir, k, BOLD)?, Some(ref v) if cx.ir.truthy(v)) {
                    let sty = style_or_empty_node(&mut cx.ir, k)?;
                    let ns = cx.ir.dict_copy(sty);
                    cx.ir.set(ns, BOLD, Val::Bool(true));
                    cx.ir.set(kk, STYLE, Val::Node(ns));
                }
            }
            if cx.ir.gtruthy(k, LIST) {
                let ln = cx.ir.req_node(k, LIST)?;
                if cx.ir.gtruthy(ln, MARKER) {
                    cx.ir.pop(kk, LIST);
                    cx.ir.set(kk, sym("_num"), Val::Bool(true));
                }
            }
            cuts.push((ri, Cut::One(kk)));
        }
        if cuts.is_empty() {
            out.push(bv.clone());
            continue;
        }
        let mut last = 0usize;
        let numcut = cx.hc.on("tabheadnum")? && cuts.iter().any(|(ri0, k0)| match k0 {
            Cut::Many(_) => !frc[*ri0],
            Cut::One(d) => cx.ir.gtruthy(*d, sym("_num")),
        });
        let nrows = rows.len();
        let mut all_cuts: Vec<(usize, Option<usize>)> = (0..cuts.len()).map(|i| (cuts[i].0, Some(i))).collect();
        all_cuts.push((nrows, None));
        for (ri, ci) in all_cuts {
            let mut seg: Vec<Vec<NId>> = vec![];
            let hi = ri.max(last).min(nrows);
            let lo = last.min(hi);
            for r in &rows[lo..hi] {
                let mut row = vec![];
                for &c in r {
                    let n = cx.ir.dict_copy(c);
                    let nr = cx.ir.req_int(c, R)? - last as i64;
                    cx.ir.set(n, R, Val::Int(nr));
                    row.push(n);
                }
                seg.push(row);
            }
            if cx.hc.on("tabedge25")? && !cuts.is_empty() && !seg.is_empty() {
                let t1 = cx.hc.on("tabedge25e")?;
                seg = edge_trim(cx, seg, last > 0, ci.is_some(), t1)?;
            }
            if !seg.is_empty() && cx.hc.on("hwxtailfw")? && cx.hc.fmt_is("hwpx") {
                let sl = seg.len() as i64;
                let mut nseg: Vec<Vec<NId>> = vec![];
                for r in &seg {
                    let mut nr = vec![];
                    for &c in r {
                        let (cr, crs) = (cx.ir.req_int(c, R)?, cx.ir.int_or(c, RS, 1)?);
                        if cr + crs > sl && sl > cr {
                            let n = cx.ir.dict_copy(c);
                            cx.ir.set(n, RS, Val::Int(sl - cr));
                            nr.push(n);
                        } else {
                            nr.push(c);
                        }
                    }
                    nseg.push(nr);
                }
                seg = nseg;
            }
            let mut anyc = false;
            for r in &seg {
                if has_content_row(&cx.ir, r)? {
                    anyc = true;
                    break;
                }
            }
            if !seg.is_empty() && anyc {
                let kg = cx.hc.on("keepgrid25")? && cx.hc.fmt_in(&["docx", "odt", "rtf", "doc"]);
                let (seg2, nc2) = compact_cols(cx, seg, kg)?;
                let nt = cx.ir.dict_copy(b);
                let rl: Vec<Val> = seg2.iter().map(|r| Val::List(cx.ir.node_list(r))).collect();
                let rll = cx.ir.new_list(rl);
                cx.ir.set(nt, ROWS, Val::List(rll));
                let ncv = if nc2 != 0 { Val::Int(nc2) } else { cx.ir.get(b, NCOLS).cloned().unwrap_or(Val::None) };
                cx.ir.set(nt, NCOLS, ncv);
                if kg {
                    cx.ir.set(nt, sym("_keepcols"), Val::Bool(true));
                }
                let first_one_shcut = match cuts.first() {
                    Some((_, Cut::One(d))) => cx.ir.gtruthy(*d, sym("_shcut")),
                    _ => false,
                };
                if last == 1 && seg2.len() == 1 && !cuts.is_empty() && first_one_shcut {
                    out.push(Val::Node(nt));
                    if let Some((_, Cut::One(d))) = cuts.first() {
                        cx.ir.pop(*d, sym("_shcut"));
                    }
                } else if numcut || cx.hc.on("tabheadseg")? {
                    let l1 = cx.ir.node_list(&[nt]);
                    let l2 = degen_tables(cx, l1, false)?;
                    out.extend(cx.ir.list(l2).clone());
                } else {
                    out.push(Val::Node(nt));
                }
            }
            if let Some(i) = ci {
                match &cuts[i].1 {
                    Cut::Many(v) => {
                        out.extend(v.iter().cloned());
                        last = ri + 1;
                        continue;
                    }
                    Cut::One(d) => out.push(Val::Node(*d)),
                }
            }
            last = ri + 1;
        }
    }
    Ok(cx.ir.new_list(out))
}
pub(super) fn marked_no_tocref(ir: &Ir, k: NId) -> R<bool> {
    Ok(ir.gtruthy(k, OUTLINE) || ir.gtruthy(k, sym("_tocref")) || headstyle(ir, k)?)
}

const SZ_TITLE: f64 = 1.15;
pub(super) fn is_alpha1(c: char) -> bool {
    if c.is_ascii() {
        c.is_ascii_alphabetic()
    } else {
        let u = c as u32;
        crate::structure::tables::ALPHA.binary_search_by(|&(a, b)| if u < a { std::cmp::Ordering::Greater } else if u > b { std::cmp::Ordering::Less } else { std::cmp::Ordering::Equal }).is_ok()
    }
}
pub fn stamp_srcrows(cx: &mut Cx, blocks: LId) -> R<LId> {
    for v in cx.ir.list(blocks).clone() {
        let Val::Node(b) = v else { continue };
        let t = cx.ir.get(b, T).cloned();
        let is_t = |s: &str| matches!(&t, Some(Val::Str(x)) if &**x == s);
        if is_t("table") && !cx.ir.has(b, sym("_srcrows")) {
            let rows = match cx.ir.get(b, ROWS) {
                None => vec![],
                Some(Val::List(l)) => cx.ir.list(*l).clone(),
                _ => return bail("rows type"),
            };
            let mut mx = 1i64;
            let mut first = true;
            for r in &rows {
                for c in cx.ir.list(list_id(r)?).clone() {
                    let rs = cx.ir.int_or(node(&c)?, RS, 1)?;
                    if first || rs > mx {
                        mx = rs;
                        first = false;
                    }
                }
            }
            let n = (rows.len() as i64).max(mx);
            cx.ir.set(b, sym("_srcrows"), Val::Int(n));
        }
        if is_t("box") {
            match cx.ir.get(b, KIDS) {
                None => {}
                Some(Val::List(l)) => {
                    let l = *l;
                    stamp_srcrows(cx, l)?;
                }
                _ => return bail("kids type"),
            }
        }
    }
    Ok(blocks)
}
pub(super) fn iter_paras(ir: &Ir, blocks: LId, top: bool, out: &mut Vec<(NId, bool)>) -> R<()> {
    for b in ir.list(blocks) {
        let bn = node(b)?;
        if t_eq(ir, b, "p")? {
            out.push((bn, top));
        } else if t_eq(ir, b, "box")? {
            iter_paras(ir, ir.req_list(bn, KIDS)?, top, out)?;
        } else if t_eq(ir, b, "table")? {
            for rl in rows_lists(ir, bn)? {
                for c in ir.nodes_of(rl)? {
                    iter_paras(ir, kids_list(ir, c)?, false, out)?;
                }
            }
        }
    }
    Ok(())
}
pub fn body_font(cx: &mut Cx, blocks: LId, body_sz: f64) -> R<Val> {
    let mut ps = vec![];
    iter_paras(&cx.ir, blocks, true, &mut ps)?;
    let mut cnt: Vec<(Rc<str>, i64)> = vec![];
    for (b, _) in ps {
        let font = style_get(&cx.ir, b, FONT)?;
        let Some(font) = font else { continue };
        if !role_is(&cx.ir, b, "paragraph") || !cx.ir.truthy(&font) {
            continue;
        }
        let sz = match style_get(&cx.ir, b, SIZE)? {
            None => body_sz,
            Some(v) => numf(&v)?,
        };
        if !((sz - body_sz).abs() < 0.3) {
            continue;
        }
        let Val::Str(f) = font else { return bail("font type") };
        let n = match cx.ir.get(b, TEXT) {
            None | Some(Val::None) => 0,
            Some(Val::Str(s)) => clen(strip(s)) as i64,
            Some(v) => {
                if cx.ir.truthy(v) {
                    return bail("text type");
                }
                0
            }
        };
        match cnt.iter_mut().find(|e| e.0 == f) {
            Some(e) => e.1 += n,
            None => cnt.push((f, n)),
        }
    }
    if cnt.is_empty() {
        return Ok(Val::None);
    }
    let mut best = &cnt[0];
    for e in &cnt[1..] {
        if e.1 > best.1 {
            best = e;
        }
    }
    Ok(Val::Str(best.0.clone()))
}
pub(super) fn align_of(ir: &Ir, k: NId) -> R<Val> {
    match ir.get(k, PINFO) {
        None | Some(Val::None) => Ok(Val::None),
        Some(Val::Node(p)) => Ok(ir.get(*p, ALIGN).cloned().unwrap_or(Val::None)),
        Some(v) => {
            if ir.truthy(v) {
                bail("pinfo type")
            } else {
                Ok(Val::None)
            }
        }
    }
}
pub(super) fn style_f(ir: &Ir, k: NId, key: Sym, dflt: f64) -> R<f64> {
    match style_get(ir, k, key)? {
        None => Ok(dflt),
        Some(v) => numf(&v),
    }
}
pub fn merge_number_only(cx: &mut Cx, bl: LId) -> R<LId> {
    let src = cx.ir.list(bl).clone();
    let mut out: Vec<Val> = vec![];
    for bv in &src {
        let b = node(bv)?;
        if t_eq(&cx.ir, bv, "box")? {
            let kl = kids_list(&cx.ir, b)?;
            let nk = merge_number_only(cx, kl)?;
            cx.ir.set(b, KIDS, Val::List(nk));
        }
        if let Some(last) = out.last().cloned() {
            if t_eq(&cx.ir, bv, "p")? && t_eq(&cx.ir, &last, "p")? {
                let ln = node(&last)?;
                if rx::is_match(srx(S::NUM_ONLY_RE), cx.ir.str_or(ln, TEXT, "")?)?
                    && role_is(&cx.ir, b, "paragraph")
                    && role_is(&cx.ir, ln, "paragraph")
                    && !cx.ir.gtruthy(ln, LIST)
                    && !cx.ir.gtruthy(b, LIST)
                {
                    let bt = cx.ir.req_str(b, TEXT)?.to_string();
                    let nn = clen(strip(&bt));
                    if 0 < nn && nn <= 40 && !bt.contains('\n') && !rx::is_search(srx(S::SENT_END), &bt)? {
                        let same = (style_f(&cx.ir, ln, SIZE, 0.0)? - style_f(&cx.ir, b, SIZE, 0.0)?).abs() < 0.3
                            && (match style_get(&cx.ir, ln, BOLD)? { Some(v) => cx.ir.truthy(&v), None => false })
                                == (match style_get(&cx.ir, b, BOLD)? { Some(v) => cx.ir.truthy(&v), None => false })
                            && {
                                let (x, y) = (align_of(&cx.ir, ln)?, align_of(&cx.ir, b)?);
                                cx.ir.eq(&x, &y)
                            };
                        if same {
                            let nt = format!("{} {}", strip(cx.ir.req_str(ln, TEXT)?), strip(&bt));
                            cx.ir.set(ln, TEXT, vstr(&nt));
                            continue;
                        }
                    }
                }
            }
        }
        out.push(bv.clone());
    }
    Ok(cx.ir.new_list(out))
}
pub fn split_item_lines(cx: &mut Cx, blocks: LId) -> R<LId> {
    let src = cx.ir.list(blocks).clone();
    let mut out: Vec<Val> = vec![];
    for bv in &src {
        let b = node(bv)?;
        if t_eq(&cx.ir, bv, "box")? {
            let kl = kids_list(&cx.ir, b)?;
            let nk = split_item_lines(cx, kl)?;
            cx.ir.set(b, KIDS, Val::List(nk));
        }
        if !t_eq(&cx.ir, bv, "p")? || cx.ir.gtruthy(b, LIST) || cx.ir.gtruthy(b, OUTLINE) || !role_is(&cx.ir, b, "paragraph") || !cx.ir.str_or(b, TEXT, "")?.trim_matches(is_space).contains('\n') {
            out.push(bv.clone());
            continue;
        }
        let text = cx.ir.req_str(b, TEXT)?.to_string();
        let lines: Vec<&str> = text.split('\n').collect();
        let mut segs: Vec<Vec<&str>> = vec![vec![lines[0]]];
        for x in &lines[1..] {
            let y = x.replace('\t', " ");
            let isitem = (rx::is_match(srx(S::ENUM_RE), &y)? || (rx::is_match(srx(S::BULLET_RE), &y)? && {
                let f: String = strip(&y).chars().take(1).collect();
                !"-–—*+".contains(f.as_str())
            })) && !rx::is_match(srx(S::NOTE_RE), &y)?;
            if isitem {
                segs.push(vec![x]);
            } else {
                let li = segs.len() - 1;
                segs[li].push(x);
            }
        }
        segs.retain(|g| !strip(&g.concat()).is_empty());
        let y0 = if segs.is_empty() { String::new() } else { segs[0][0].replace('\t', " ") };
        let opens = rx::is_match(srx(S::ENUM_RE), &y0)? || rx::is_match(srx(S::BULLET_RE), &y0)?;
        if segs.len() < 2 || (!opens && segs.len() < 3) {
            out.push(bv.clone());
            continue;
        }
        let items = cx.ir.nodes[b as usize].items.clone();
        for g in &segs {
            let raw = g.join("\n");
            let raw = raw.trim_matches('\n');
            let nb = cx.ir.new_node(items.iter().filter(|e| e.0 != TEXT && e.0 != COLS && e.0 != LINKS).cloned().collect());
            cx.ir.set(nb, TEXT, vstr(strip(raw)));
            if raw.trim_matches(|c| c == '\t' || c == ' ' || c == '\n').contains('\t') {
                let cols: Vec<Val> = strip(raw).split('\t').filter(|x| !x.is_empty()).map(|x| vstr(strip(x))).collect();
                let cl = cx.ir.new_list(cols);
                cx.ir.set(nb, COLS, Val::List(cl));
            }
            out.push(Val::Node(nb));
        }
    }
    Ok(cx.ir.new_list(out))
}
pub(super) fn rowspan_covers(ir: &Ir, rows: &[Vec<NId>], ri: i64) -> R<bool> {
    for r2 in rows {
        for &c in r2 {
            let (r, rs) = (ir.req_int(c, R)?, ir.req_int(c, RS)?);
            if r < ri && ri < r + rs {
                return Ok(true);
            }
        }
    }
    Ok(false)
}
pub fn gap_split(cx: &mut Cx, blocks: LId) -> R<LId> {
    let src = cx.ir.list(blocks).clone();
    let mut out: Vec<Val> = vec![];
    for bv in &src {
        let b = node(bv)?;
        if t_eq(&cx.ir, bv, "box")? {
            let kl = kids_list(&cx.ir, b)?;
            let nk = gap_split(cx, kl)?;
            cx.ir.set(b, KIDS, Val::List(nk));
        }
        if !t_eq(&cx.ir, bv, "table")? || cx.ir.list(cx.ir.req_list(b, ROWS)?).len() < 3 {
            out.push(bv.clone());
            continue;
        }
        let rows_l = rows_lists(&cx.ir, b)?;
        let rows = rows_nodes(&cx.ir, &rows_l)?;
        let vb = |ir: &Ir, r: &[NId]| -> R<bool> {
            for &c in r {
                if let Some(bv) = bv_of(ir, c)? {
                    if !bv.is_empty() && (ir.truthy(bvi(&bv, 0)?) || ir.truthy(bvi(&bv, 1)?)) {
                        return Ok(true);
                    }
                }
            }
            Ok(false)
        };
        let mut cuts: Vec<usize> = vec![];
        for ri in 1..rows.len() - 1 {
            let r = &rows[ri];
            if r.is_empty() {
                continue;
            }
            let mut skip = false;
            for &c in r {
                if has_content(&cx.ir, c)? {
                    skip = true;
                    break;
                }
                match bv_of(&cx.ir, c)? {
                    None => {
                        skip = true;
                        break;
                    }
                    Some(bv) => {
                        if cx.ir.truthy(bvi(&bv, 0)?) || cx.ir.truthy(bvi(&bv, 1)?) {
                            skip = true;
                            break;
                        }
                    }
                }
            }
            if skip {
                continue;
            }
            let mut anyrs = rowspan_covers(&cx.ir, &rows, ri as i64)?;
            if !anyrs {
                for &c in r {
                    if cx.ir.req_int(c, RS)? > 1 {
                        anyrs = true;
                        break;
                    }
                }
            }
            if anyrs {
                continue;
            }
            if vb(&cx.ir, &rows[ri - 1])? && vb(&cx.ir, &rows[ri + 1])? {
                cuts.push(ri);
            }
        }
        if !cuts.is_empty() && cuts[0] < 2 {
            cuts.remove(0);
        }
        if !cuts.is_empty() && rows.len() - cuts[cuts.len() - 1] - 1 == 1 {
            let mut n = 0;
            for &c in &rows[rows.len() - 1] {
                if has_content(&cx.ir, c)? {
                    n += 1;
                }
            }
            if n >= 3 {
                cuts.pop();
            }
        }
        if !cuts.is_empty() {
            let mut bnd: Vec<i64> = vec![-1];
            bnd.extend(cuts.iter().map(|x| *x as i64));
            bnd.push(rows.len() as i64);
            let lens: Vec<i64> = (0..bnd.len() - 1).map(|i| bnd[i + 1] - bnd[i] - 1).collect();
            if lens.iter().filter(|x| **x == 1).count() * 2 > lens.len() {
                cuts.clear();
            }
        }
        if cuts.is_empty() {
            out.push(bv.clone());
            continue;
        }
        let mut last = 0usize;
        let mut all_cuts = cuts.clone();
        all_cuts.push(rows.len());
        for ri in all_cuts {
            let hi = ri.max(last).min(rows.len());
            let lo = last.min(hi);
            let mut seg: Vec<Vec<NId>> = vec![];
            for r in &rows[lo..hi] {
                let mut row = vec![];
                for &c in r {
                    let n = cx.ir.dict_copy(c);
                    let nr = cx.ir.req_int(c, R)? - last as i64;
                    cx.ir.set(n, R, Val::Int(nr));
                    row.push(n);
                }
                seg.push(row);
            }
            let mut anyc = false;
            for r in &seg {
                if has_content_row(&cx.ir, r)? {
                    anyc = true;
                    break;
                }
            }
            if !seg.is_empty() && anyc {
                let kg = cx.hc.on("keepgrid25")? && cx.hc.fmt_in(&["docx", "odt", "rtf", "doc"]);
                let (seg2, nc2) = compact_cols(cx, seg, kg)?;
                let nt = cx.ir.dict_copy(b);
                let rl: Vec<Val> = seg2.iter().map(|r| Val::List(cx.ir.node_list(r))).collect();
                let rll = cx.ir.new_list(rl);
                cx.ir.set(nt, ROWS, Val::List(rll));
                let ncv = if nc2 != 0 { Val::Int(nc2) } else { cx.ir.get(b, NCOLS).cloned().unwrap_or(Val::None) };
                cx.ir.set(nt, NCOLS, ncv);
                cx.ir.set(nt, sym("_gapseg"), Val::Bool(last == 0));
                if kg {
                    cx.ir.set(nt, sym("_keepcols"), Val::Bool(true));
                }
                out.push(Val::Node(nt));
            }
            last = ri + 1;
        }
    }
    Ok(cx.ir.new_list(out))
}
pub fn lift_prose_rows(cx: &mut Cx, blocks: LId) -> R<LId> {
    let src = cx.ir.list(blocks).clone();
    let mut out: Vec<Val> = vec![];
    for bv in &src {
        let b = node(bv)?;
        if t_eq(&cx.ir, bv, "box")? {
            let kl = kids_list(&cx.ir, b)?;
            let nk = lift_prose_rows(cx, kl)?;
            cx.ir.set(b, KIDS, Val::List(nk));
        }
        if !t_eq(&cx.ir, bv, "table")? || cx.ir.list(cx.ir.req_list(b, ROWS)?).len() < 2 {
            out.push(bv.clone());
            continue;
        }
        let rows_l = rows_lists(&cx.ir, b)?;
        let rows = rows_nodes(&cx.ir, &rows_l)?;
        let all_cells: Vec<NId> = rows.iter().flatten().copied().collect();
        let nc = ncols_or(&cx.ir, b, &all_cells, false)?;
        let mut cuts: Vec<(usize, Vec<NId>)> = vec![];
        for (ri, row) in rows.iter().enumerate() {
            let mut full = vec![];
            for &c in row {
                if has_content(&cx.ir, c)? {
                    full.push(c);
                }
            }
            if full.len() != 1 || nc < 2 || cx.ir.req_int(full[0], CS)? < nc || cx.ir.req_int(full[0], RS)? != 1 {
                continue;
            }
            let kl = kids_list(&cx.ir, full[0])?;
            let flat = match row_flat_kids(&cx.ir, &cx.ir.list(kl).clone())? {
                Some(f) => f,
                None => continue,
            };
            if flat.len() < 3 {
                continue;
            }
            let mut allp = true;
            for &k in &flat {
                if !t_eq(&cx.ir, &Val::Node(k), "p")? {
                    allp = false;
                    break;
                }
            }
            if !allp || !flat.iter().any(|k| cx.ir.gtruthy(*k, LIST)) {
                continue;
            }
            if rowspan_covers(&cx.ir, &rows, ri as i64)? {
                continue;
            }
            let l0 = str_or_empty(&cx.ir, flat[0], TEXT)?;
            let l0 = strip(&l0);
            if rx::is_search(srx(170), l0)? && crate::util::split_ws_count(l0) <= 3 {
                continue;
            }
            cuts.push((ri, flat));
        }
        if cuts.is_empty() {
            out.push(bv.clone());
            continue;
        }
        let mut last = 0usize;
        let mut all: Vec<(usize, Option<Vec<NId>>)> = cuts.into_iter().map(|(r, f)| (r, Some(f))).collect();
        all.push((rows.len(), None));
        for (ri, flat) in all {
            let hi = ri.max(last).min(rows.len());
            let lo = last.min(hi);
            let mut seg: Vec<Vec<NId>> = vec![];
            for r in &rows[lo..hi] {
                let mut row = vec![];
                for &c in r {
                    let n = cx.ir.dict_copy(c);
                    let nr = cx.ir.req_int(c, R)? - last as i64;
                    cx.ir.set(n, R, Val::Int(nr));
                    row.push(n);
                }
                seg.push(row);
            }
            if cx.hc.on("tabedge25")? && !seg.is_empty() {
                let t1 = cx.hc.on("tabedge25e")?;
                seg = edge_trim(cx, seg, last > 0, flat.is_some(), t1)?;
            }
            let mut anyc = false;
            for r in &seg {
                if has_content_row(&cx.ir, r)? {
                    anyc = true;
                    break;
                }
            }
            if !seg.is_empty() && anyc {
                let kg = cx.hc.on("keepgrid25")? && cx.hc.fmt_in(&["docx", "odt", "rtf", "doc"]);
                let (seg2, nc2) = compact_cols(cx, seg, kg)?;
                let nt = cx.ir.dict_copy(b);
                let rl: Vec<Val> = seg2.iter().map(|r| Val::List(cx.ir.node_list(r))).collect();
                let rll = cx.ir.new_list(rl);
                cx.ir.set(nt, ROWS, Val::List(rll));
                let ncv = if nc2 != 0 { Val::Int(nc2) } else { cx.ir.get(b, NCOLS).cloned().unwrap_or(Val::None) };
                cx.ir.set(nt, NCOLS, ncv);
                if kg {
                    cx.ir.set(nt, sym("_keepcols"), Val::Bool(true));
                }
                out.push(Val::Node(nt));
            }
            if let Some(f) = flat {
                for k in &f {
                    cx.ir.str_or(*k, TEXT, "")?;
                }
                out.extend(f.iter().map(|k| Val::Node(*k)));
            }
            last = ri + 1;
        }
    }
    Ok(cx.ir.new_list(out))
}
pub(super) fn nonblank_p_text(ir: &Ir, c: NId) -> R<bool> {
    for k in kid_vals(ir, c)? {
        if t_eq(ir, &k, "p")? && !strip(ir.str_or(node(&k)?, TEXT, "")?).is_empty() {
            return Ok(true);
        }
    }
    Ok(false)
}
pub(super) fn row_flat_cell(ir: &Ir, c: NId) -> R<Option<Vec<NId>>> {
    row_flat_kids(ir, &kid_vals(ir, c)?)
}
pub fn lift_lead_title(cx: &mut Cx, blocks: LId, body_sz: f64) -> R<LId> {
    let src = cx.ir.list(blocks).clone();
    for (bi, bv) in src.iter().enumerate() {
        let b = node(bv)?;
        if t_eq(&cx.ir, bv, "p")? && !strip(cx.ir.str_or(b, TEXT, "")?).is_empty() && !matches!(cx.ir.get(b, ROLE), Some(Val::Str(r)) if &**r == "footer" || &**r == "header") {
            return Ok(blocks);
        }
        if !t_eq(&cx.ir, bv, "table")? {
            continue;
        }
        let rows_l = rows_lists(&cx.ir, b)?;
        if rows_l.len() < 3 {
            return Ok(blocks);
        }
        let rows = rows_nodes(&cx.ir, &rows_l)?;
        let row = rows[0].clone();
        for &c in &row {
            if cx.ir.req_int(c, RS)? != 1 {
                return Ok(blocks);
            }
        }
        let mut txt: Vec<NId> = vec![];
        for &c in &row {
            if nonblank_p_text(&cx.ir, c)? {
                txt.push(c);
            }
        }
        if txt.len() != 1 {
            return Ok(blocks);
        }
        for &c in &row {
            if row_flat_cell(&cx.ir, c)?.is_none() {
                return Ok(blocks);
            }
        }
        if cx.hc.on("mastkeep")? && cx.hc.fmt_in(&["hwp", "hwpx"]) {
            let mut ruled = true;
            for &c in &row {
                ruled = ruled && bv_of(&cx.ir, c)?.map_or(false, |v| !v.is_empty() && v.iter().all(|x| cx.ir.truthy(x)));
            }
            if ruled {
                return Ok(blocks);
            }
        }
        let flat = row_flat_cell(&cx.ir, txt[0])?.unwrap();
        let mut ps: Vec<NId> = vec![];
        for &k in &flat {
            if t_eq(&cx.ir, &Val::Node(k), "p")? {
                ps.push(k);
            }
        }
        if !(2 <= ps.len() && ps.len() <= 4) || ps.len() != flat.len() {
            return Ok(blocks);
        }
        for &k in &ps {
            let bold = match style_get(&cx.ir, k, BOLD)? {
                Some(v) => cx.ir.truthy(&v),
                None => false,
            };
            let t = strip(&ws_collapse(cx.ir.req_str(k, TEXT)?)).to_string();
            let big = !bold && !(style_f(&cx.ir, k, SIZE, 0.0)? >= SZ_TITLE * body_sz);
            if big || clen(&t) > 100 || clen(&t) < 3 || rx::is_search(srx(S::SENT_END), &t)? || cx.ir.gtruthy(k, LIST) || strip(cx.ir.req_str(k, TEXT)?).contains('\n') {
                return Ok(blocks);
            }
        }
        let mut rest: Vec<Vec<NId>> = vec![];
        for r in &rows[1..] {
            let mut rr = vec![];
            for &c in r {
                let n = cx.ir.dict_copy(c);
                let nr = cx.ir.req_int(c, R)? - 1;
                cx.ir.set(n, R, Val::Int(nr));
                rr.push(n);
            }
            rest.push(rr);
        }
        let mut fig: Vec<Val> = vec![];
        for &c in &row {
            for k in kid_vals(&cx.ir, c)? {
                if t_eq(&cx.ir, &k, "figure")? {
                    fig.push(k);
                }
            }
        }
        let (rest2, nc2) = compact_cols(cx, rest, false)?;
        let t2 = cx.ir.dict_copy(b);
        let rl: Vec<Val> = rest2.iter().map(|r| Val::List(cx.ir.node_list(r))).collect();
        let rll = cx.ir.new_list(rl);
        cx.ir.set(t2, ROWS, Val::List(rll));
        let ncv = if nc2 != 0 { Val::Int(nc2) } else { cx.ir.get(b, NCOLS).cloned().unwrap_or(Val::None) };
        cx.ir.set(t2, NCOLS, ncv);
        ws_collapse(cx.ir.req_str(ps[0], TEXT)?);
        let mut psn: Vec<Val> = vec![];
        for (i, &k) in ps.iter().enumerate() {
            let n = cx.ir.dict_copy(k);
            cx.ir.set(n, sym("leadline"), Val::Int(i as i64 + 1));
            psn.push(Val::Node(n));
        }
        let mut res: Vec<Val> = src[..bi].to_vec();
        if cx.hc.on("leadfigord")? {
            let tc = cx.ir.req_int(txt[0], C)?;
            let rv: Vec<Val> = row.iter().map(|c| Val::Node(*c)).collect();
            let sorted = sorted_by_c(&cx.ir, &rv)?;
            let (mut figb, mut figa) = (vec![], vec![]);
            for &c in &sorted {
                let cc = cx.ir.req_int(c, C)?;
                if cc < tc {
                    for k in kid_vals(&cx.ir, c)? {
                        if t_eq(&cx.ir, &k, "figure")? {
                            figb.push(k);
                        }
                    }
                }
            }
            for &c in &sorted {
                let cc = cx.ir.req_int(c, C)?;
                if cc > tc {
                    for k in kid_vals(&cx.ir, c)? {
                        if t_eq(&cx.ir, &k, "figure")? {
                            figa.push(k);
                        }
                    }
                }
            }
            res.extend(figb);
            res.extend(psn);
            res.extend(figa);
        } else {
            res.extend(psn);
            res.extend(fig);
        }
        res.push(Val::Node(t2));
        res.extend(src[bi + 1..].iter().cloned());
        return Ok(cx.ir.new_list(res));
    }
    Ok(blocks)
}
pub(super) fn sz_of(ir: &Ir, k: NId) -> R<f64> {
    style_f(ir, k, SIZE, 0.0)
}
pub(super) fn py_index(ir: &Ir, flat: &[NId], target: NId) -> Option<usize> {
    flat.iter().position(|x| *x == target || ir.eq(&Val::Node(*x), &Val::Node(target)))
}
pub(super) fn t0ok(cx: &mut Cx, b: NId, ri: usize, out: &[Val], run: &[NId], first: &str) -> R<bool> {
    let k = run[0];
    if !(ri == 0 && run.len() == 1 && cx.hc.fmt_in(&["docx", "odt", "rtf", "doc"]) && first.ends_with('.')) {
        return Ok(false);
    }
    if rx::is_search(srx(S::SENT_END), &first[..first.len() - 1])? {
        return Ok(false);
    }
    if !matches!(style_get(&cx.ir, k, BOLD)?, Some(ref v) if cx.ir.truthy(v)) {
        return Ok(false);
    }
    let al = align_of(&cx.ir, k)?;
    if !matches!(&al, Val::Str(s) if ["CENTER", "CENTRE", "center", "centre"].contains(&&**s)) {
        return Ok(false);
    }
    for x in out {
        let xn = node(x)?;
        if !t_eq(&cx.ir, x, "p")? {
            return Ok(false);
        }
        if !strip(cx.ir.str_or(xn, TEXT, "")?).is_empty() && !matches!(cx.ir.get(xn, ROLE), Some(Val::Str(r)) if &**r == "header" || &**r == "footer") {
            return Ok(false);
        }
    }
    let r0 = rows_lists(&cx.ir, b)?;
    for c in cx.ir.nodes_of(r0[0])? {
        if cx.ir.gtruthy(c, SHADE) {
            return Ok(false);
        }
    }
    Ok(true)
}
pub fn lift_title_rows(cx: &mut Cx, blocks: LId, body_sz: f64) -> R<LId> {
    let src = cx.ir.list(blocks).clone();
    let mut out: Vec<Val> = vec![];
    for bv in &src {
        let mut b = Some(node(bv)?);
        let bn = b.unwrap();
        if t_eq(&cx.ir, bv, "box")? {
            let kl = kids_list(&cx.ir, bn)?;
            let nk = lift_title_rows(cx, kl, body_sz)?;
            cx.ir.set(bn, KIDS, Val::List(nk));
        }
        let nrows0 = if t_eq(&cx.ir, bv, "table")? { cx.ir.list(cx.ir.req_list(bn, ROWS)?).len() } else { 0 };
        if t_eq(&cx.ir, bv, "table")? && (nrows0 >= 3 || (nrows0 == 2 && cx.ir.gtruthy(bn, sym("_gapseg")) && cx.hc.on("gapsplitx")?)) {
            let rows_l = rows_lists(&cx.ir, bn)?;
            let rows = rows_nodes(&cx.ir, &rows_l)?;
            let all_cells: Vec<NId> = rows.iter().flatten().copied().collect();
            let nc = ncols_or(&cx.ir, bn, &all_cells, false)?;
            let nr = rows.len();
            for ri in [nr - 1, 0] {
                let row = rows[ri].clone();
                if ri > 0 && cx.hc.fmt_is("odt") && cx.hc.on("odtttlast")? {
                    let ab = &rows[ri - 1];
                    if ab.len() as i64 == nc {
                        let mut all1 = true;
                        for &c in ab {
                            if !(cx.ir.req_int(c, CS)? == 1 && cx.ir.req_int(c, RS)? == 1) {
                                all1 = false;
                                break;
                            }
                        }
                        if all1 {
                            continue;
                        }
                    }
                }
                let logo = {
                    let mut l = ri == 0 && row.len() == 2;
                    if l {
                        for &c in &row {
                            if cx.ir.req_int(c, RS)? != 1 {
                                l = false;
                                break;
                            }
                        }
                    }
                    l = l && nc >= (if cx.hc.on("logo2")? { 2 } else { 4 });
                    if l {
                        let mut ntext = 0;
                        for &c in &row {
                            if nonblank_p_text(&cx.ir, c)? {
                                ntext += 1;
                            }
                        }
                        l = ntext == 1;
                    }
                    if l {
                        let mut nfig = 0;
                        for &c in &row {
                            let mut anyfig = false;
                            for k in kid_vals(&cx.ir, c)? {
                                if t_eq(&cx.ir, &k, "figure")? {
                                    anyfig = true;
                                    break;
                                }
                            }
                            if anyfig && !nonblank_p_text(&cx.ir, c)? {
                                nfig += 1;
                            }
                        }
                        l = nfig == 1;
                    }
                    if l {
                        for &c in &row {
                            if row_flat_cell(&cx.ir, c)?.is_none() {
                                l = false;
                                break;
                            }
                        }
                    }
                    l
                };
                if !logo && (row.len() != 1 || cx.ir.req_int(row[0], CS)? < nc || nc < 2 || cx.ir.req_int(row[0], RS)? != 1) {
                    continue;
                }
                let flat: Vec<NId> = if logo {
                    let rv: Vec<Val> = row.iter().map(|c| Val::Node(*c)).collect();
                    let mut f = vec![];
                    for c in sorted_by_c(&cx.ir, &rv)? {
                        f.extend(row_flat_cell(&cx.ir, c)?.unwrap_or_default());
                    }
                    f
                } else {
                    row_flat_cell(&cx.ir, row[0])?.unwrap_or_default()
                };
                if flat.is_empty() {
                    continue;
                }
                if cx.hc.on("bandmerge")? && ri == 0 && !logo && cx.hc.fmt_in(&["hwp", "hwpx"]) && flat.len() >= 3 && t_eq(&cx.ir, &Val::Node(flat[0]), "figure")? && t_eq(&cx.ir, &Val::Node(flat[flat.len() - 1]), "figure")? {
                    continue;
                }
                let mut big: Vec<NId> = vec![];
                for &k in &flat {
                    if t_eq(&cx.ir, &Val::Node(k), "p")? && sz_of(&cx.ir, k)? >= SZ_TITLE * body_sz {
                        big.push(k);
                    }
                }
                if big.is_empty() {
                    continue;
                }
                let i0 = py_index(&cx.ir, &flat, big[0]).unwrap();
                if cx.hc.fmt_is("odt") && cx.hc.on("odttbold")? && !matches!(style_get(&cx.ir, big[0], BOLD)?, Some(ref v) if cx.ir.truthy(v)) {
                    continue;
                }
                let mut run: Vec<NId> = vec![];
                for &k in &flat[i0..] {
                    if t_eq(&cx.ir, &Val::Node(k), "p")? && sz_of(&cx.ir, k)? >= SZ_TITLE * body_sz && (sz_of(&cx.ir, k)? - sz_of(&cx.ir, big[0])?).abs() < 0.3 {
                        run.push(k);
                    } else {
                        break;
                    }
                }
                if logo && nc < 4 {
                    run.truncate(1);
                    for &k in &flat[i0 + 1..] {
                        if t_eq(&cx.ir, &Val::Node(k), "p")? {
                            cx.ir.set(k, sym("_nomerge"), Val::Bool(true));
                        }
                    }
                }
                let mut fparts = vec![];
                for &k in &run {
                    fparts.push(cx.ir.req_str(k, TEXT)?.split('\n').next().unwrap_or("").to_string());
                }
                let first = strip(&ws_collapse(&fparts.join(" "))).to_string();
                let sent = rx::is_search(srx(S::SENT_END), &first)?;
                if clen(&first) > 100 || clen(&first) < 4 || (sent && !(cx.hc.on("tabtitle0")? && t0ok(cx, bn, ri, &out, &run, &first)?)) || run.len() > 3 {
                    continue;
                }
                if cx.hc.on("captab")? && rx::is_match(srx(176), &first)? {
                    continue;
                }
                if logo && nc < 4 && (nonws_len(&first) <= 8 && !rx::is_search(srx(150), &first)?) {
                    continue;
                }
                if logo && nc >= 4 && cx.hc.on("hwplogolbl")? && cx.hc.fmt_in(&["hwp", "hwpx"]) && nonws_len(&first) <= 8 && !rx::is_search(srx(150), &first)? {
                    continue;
                }
                if cx.hc.on("tabtitlepos")? && ri == 0 && !logo && cx.hc.fmt_in(&["docx", "odt", "rtf", "doc"]) && !row.iter().any(|c| cx.ir.gtruthy(*c, SHADE)) {
                    let mut keep = false;
                    for x in &out {
                        if t_eq(&cx.ir, x, "table")? {
                            keep = true;
                            break;
                        }
                    }
                    if !keep {
                        for x in &out {
                            let xn = node(x)?;
                            if t_eq(&cx.ir, x, "p")? {
                                let xt = cx.ir.str_or(xn, TEXT, "")?;
                                let cond = crate::util::split_ws_count(xt) >= 8 || rx::is_search(srx(S::SENT_END), strip(xt))?;
                                if cond && !cx.ir.gtruthy(xn, OUTLINE) && !cx.ir.gtruthy(xn, BANNER) {
                                    keep = true;
                                    break;
                                }
                            }
                        }
                    }
                    if keep {
                        continue;
                    }
                }
                let head = cx.ir.dict_copy(run[0]);
                cx.ir.set(head, BANNER, Val::Bool(true));
                if run.len() > 1 {
                    let mut ts = vec![];
                    for &k in &run {
                        ts.push(strip(cx.ir.req_str(k, TEXT)?).to_string());
                    }
                    cx.ir.set(head, TEXT, vstr(&ts.join(" ")));
                    cx.ir.set(head, sym("merged_lines"), Val::Int(run.len() as i64));
                }
                let mut rest: Vec<Vec<NId>> = vec![];
                for (j, r) in rows.iter().enumerate() {
                    if j != ri {
                        rest.push(r.clone());
                    }
                }
                if ri == 0 {
                    for r in &rest {
                        for &c in r {
                            let v = cx.ir.req_int(c, R)? - 1;
                            cx.ir.set(c, R, Val::Int(v));
                        }
                    }
                }
                let (rest2, nc2) = compact_cols(cx, rest, false)?;
                let t2 = cx.ir.dict_copy(bn);
                let rl: Vec<Val> = rest2.iter().map(|r| Val::List(cx.ir.node_list(r))).collect();
                let rll = cx.ir.new_list(rl);
                cx.ir.set(t2, ROWS, Val::List(rll));
                let ncv = if nc2 != 0 { Val::Int(nc2) } else { cx.ir.get(bn, NCOLS).cloned().unwrap_or(Val::None) };
                cx.ir.set(t2, NCOLS, ncv);
                for x in out.iter().rev().take(4) {
                    let xn = node(x)?;
                    cx.ir.req(xn, T)?;
                    if let Some(v) = cx.ir.get(xn, TEXT) {
                        if cx.ir.truthy(v) && !matches!(v, Val::Str(_)) {
                            return bail("fire text type");
                        }
                    }
                }
                let pre: Vec<Val> = flat[..i0].iter().map(|k| Val::Node(*k)).collect();
                let mut grp: Vec<Val> = pre;
                grp.push(Val::Node(head));
                grp.extend(flat[(i0 + run.len()).min(flat.len())..].iter().map(|k| Val::Node(*k)));
                let mut t2s: Vec<Val> = vec![Val::Node(t2)];
                if logo && cx.hc.on("logo2")? {
                    let nt = cx.ir.dict_copy(t2);
                    cx.ir.set(nt, sym("_nc_ok"), Val::Bool(true));
                    let l1 = cx.ir.node_list(&[nt]);
                    let l2 = lift_head_rows(cx, l1)?;
                    t2s = vec![];
                    for y in cx.ir.list(l2).clone() {
                        if t_eq(&cx.ir, &y, "table")? {
                            let ll = cx.ir.new_list(vec![y.clone()]);
                            let dl = degen_tables(cx, ll, false)?;
                            t2s.extend(cx.ir.list(dl).clone());
                        } else {
                            t2s.push(y);
                        }
                    }
                }
                if ri == 0 {
                    out.extend(grp);
                    out.extend(t2s);
                } else {
                    out.extend(t2s);
                    out.extend(grp);
                }
                b = None;
                break;
            }
            if b.is_none() {
                continue;
            }
        }
        out.push(bv.clone());
    }
    Ok(cx.ir.new_list(out))
}
pub(super) fn cell_key(ir: &Ir, c: NId) -> R<String> {
    fn walk(ir: &Ir, kids: &[Val], out: &mut String) -> R<()> {
        for k in kids {
            let kn = node(k)?;
            if t_eq(ir, k, "p")? {
                out.push_str(&ws_remove(ir.str_or(kn, TEXT, "")?));
            } else if t_eq(ir, k, "figure")? {
                out.push_str("<fig>");
            } else if t_eq(ir, k, "box")? {
                walk(ir, &ir.list(ir.req_list(kn, KIDS)?).clone(), out)?;
            } else {
                match ir.get(kn, T) {
                    Some(Val::Str(s)) => {
                        out.push('<');
                        out.push_str(s);
                        out.push('>');
                    }
                    _ => return bail("cell_key t type"),
                }
            }
        }
        Ok(())
    }
    let mut s = String::new();
    walk(ir, &kid_vals(ir, c)?, &mut s)?;
    Ok(s)
}
pub(super) fn ws_remove(s: &str) -> String {
    s.chars().filter(|c| !is_space(*c)).collect()
}
pub(super) fn sig_set(ir: &Ir, row: &[NId]) -> R<Vec<i64>> {
    let mut v = vec![];
    for &c in row {
        let (a, b) = (ir.req_int(c, C)?, ir.req_int(c, CS)?);
        v.push(a);
        v.push(a + b);
    }
    v.sort();
    v.dedup();
    Ok(v)
}
pub(super) fn rows_overrun(ir: &Ir, rows: &[Vec<NId>]) -> R<bool> {
    for r in rows {
        for &c in r {
            if ir.req_int(c, R)? + ir.req_int(c, RS)? > rows.len() as i64 {
                return Ok(true);
            }
        }
    }
    Ok(false)
}
fn page_same(ir: &Ir, a: NId, b: NId) -> bool {
    match (ir.get(a, PAGE), ir.get(b, PAGE)) {
        (None | Some(Val::None), None | Some(Val::None)) => true,
        (Some(Val::Int(x)), Some(Val::Int(y))) => x == y,
        (Some(Val::Str(x)), Some(Val::Str(y))) => x == y,
        _ => false,
    }
}
fn new_card(ir: &Ir, ra: &[Vec<NId>], rb: &[Vec<NId>]) -> R<bool> {
    let labels = |rows: &[Vec<NId>]| -> R<Vec<String>> {
        let mut out = vec![];
        for &c in rows.iter().skip(1).flatten() {
            if ir.req_int(c, C)? == 0 {
                let x = strip_tags(&cell_key(ir, c)?).to_string();
                if x.chars().any(|c| c != '_' && crate::unitab2::is_w(c) && !(c.is_ascii_digit() || (!c.is_ascii() && crate::unitab::is_nd(c)))) {
                    out.push(x);
                }
            }
        }
        Ok(out)
    };
    let (la, lb) = (labels(ra)?, labels(rb)?);
    let set = |v: &[String]| v.iter().collect::<std::collections::HashSet<_>>().len();
    if set(&lb) < 2 || (set(&lb) as f64) < 0.6 * lb.len() as f64 || (set(&la) as f64) < 0.6 * la.len() as f64 {
        return Ok(false);
    }
    let (mut k, mut n) = (0, 0);
    for x in &lb {
        if let Some(i) = la[k..].iter().position(|y| y == x) {
            k += i + 1;
            n += 1;
        }
    }
    Ok(3 * n >= 2 * lb.len())
}
pub fn tab_cont(cx: &mut Cx, blocks: LId) -> R<LId> {
    let src = cx.ir.list(blocks).clone();
    let mut out: Vec<Val> = vec![];
    for bv in &src {
        let b = node(bv)?;
        if t_eq(&cx.ir, bv, "box")? {
            let kl = kids_list(&cx.ir, b)?;
            let nk = tab_cont(cx, kl)?;
            cx.ir.set(b, KIDS, Val::List(nk));
        }
        if t_eq(&cx.ir, bv, "table")? && cx.ir.list(cx.ir.req_list(b, ROWS)?).len() >= 2 && !(cx.hc.odtsep && !cx.ir.gtruthy(b, sym("cont"))) {
            let mut j = out.len() as i64 - 1;
            while j >= 0 {
                let x = &out[j as usize];
                let xn = node(x)?;
                if t_eq(&cx.ir, x, "p")? && strip(cx.ir.str_or(xn, TEXT, "")?).is_empty() && !cx.ir.gtruthy(xn, LIST) {
                    j -= 1;
                } else {
                    break;
                }
            }
            let a: Option<NId> = if j >= 0 { Some(node(&out[j as usize])?) } else { None };
            if let Some(an) = a {
                if t_eq(&cx.ir, &out[j as usize], "table")? && cx.ir.list(cx.ir.req_list(an, ROWS)?).len() >= 2 && cx.hc.ts24 {
                    let gap: Vec<Val> = out[j as usize + 1..].to_vec();
                    let gapn = gap.len() as i64 + match cx.ir.get(b, sym("gapn")) {
                        None | Some(Val::None) => 0,
                        Some(Val::Int(i)) => *i,
                        _ => return bail("gapn type"),
                    };
                    let mut pb = false;
                    for e in &gap {
                        if cx.ir.gtruthy(node(e)?, sym("pbrk")) {
                            pb = true;
                            break;
                        }
                    }
                    pb = pb || cx.ir.gtruthy(b, sym("gappb")) || cx.ir.gtruthy(b, sym("pbrk"));
                    let ra = rows_nodes(&cx.ir, &rows_lists(&cx.ir, an)?)?;
                    let rb = rows_nodes(&cx.ir, &rows_lists(&cx.ir, b)?)?;
                    let ca: Vec<NId> = ra.iter().flatten().copied().collect();
                    let cb: Vec<NId> = rb.iter().flatten().copied().collect();
                    let nca = ncols_or(&cx.ir, an, &ca, false)?;
                    let ncb = ncols_or(&cx.ir, b, &cb, false)?;
                    if (gapn == 0 || (gapn == 1 && pb)) && nca == ncb && nca >= 2 && pb && rb[0].len() >= 2 && !(cx.hc.on("tabcard")? && new_card(&cx.ir, &ra, &rb)?) && sig_set(&cx.ir, &ra[ra.len() - 1])? == sig_set(&cx.ir, &rb[0])? && !rows_overrun(&cx.ir, &ra)? && !rows_overrun(&cx.ir, &rb)? {
                        let n0 = ra.len() as i64;
                        let mut skip = 0usize;
                        if rb.len() >= 2 {
                            let mut all1 = true;
                            for &c in &rb[0] {
                                if cx.ir.req_int(c, RS)? != 1 {
                                    all1 = false;
                                    break;
                                }
                            }
                            if all1 {
                                let mut ka = vec![];
                                for &c in &ra[0] {
                                    ka.push((cx.ir.req_int(c, C)?, cx.ir.req_int(c, CS)?, cell_key(&cx.ir, c)?));
                                }
                                let mut kb = vec![];
                                for &c in &rb[0] {
                                    kb.push((cx.ir.req_int(c, C)?, cx.ir.req_int(c, CS)?, cell_key(&cx.ir, c)?));
                                }
                                if ka == kb {
                                    skip = 1;
                                }
                            }
                        }
                        let mut rest: Vec<Val> = vec![];
                        for r in &rb[skip..] {
                            let mut row = vec![];
                            for &c in r {
                                let n = cx.ir.dict_copy(c);
                                let nr = cx.ir.req_int(c, R)? + n0 - skip as i64;
                                cx.ir.set(n, R, Val::Int(nr));
                                row.push(n);
                            }
                            let l = cx.ir.node_list(&row);
                            rest.push(Val::List(l));
                        }
                        let mut nrows: Vec<Val> = cx.ir.list(cx.ir.req_list(an, ROWS)?).clone();
                        nrows.extend(rest);
                        let na = cx.ir.dict_copy(an);
                        let nl = cx.ir.new_list(nrows);
                        cx.ir.set(na, ROWS, Val::List(nl));
                        out[j as usize] = Val::Node(na);
                        out.truncate(j as usize + 1);
                        continue;
                    }
                    if gapn >= 1 && !(gapn == 1 && pb) {
                        out.push(bv.clone());
                        continue;
                    }
                }
            }
            if let Some(an) = a {
                if t_eq(&cx.ir, &out[j as usize], "table")? && page_same(&cx.ir, an, b) {
                    if cx.ir.gtruthy(an, sym("_gapafter")) && cx.hc.on("tabgap")? {
                        out.push(bv.clone());
                        continue;
                    }
                    if cx.hc.on("tabcontpb")? && !(cx.ir.gtruthy(b, sym("cont")) || cx.ir.gtruthy(b, sym("pbrk")) || cx.ir.gtruthy(b, sym("gappb"))) {
                        let mut later = false;
                        for e in &out[j as usize + 1..] {
                            later = later || cx.ir.gtruthy(node(e)?, sym("pbrk"));
                        }
                        if !later {
                            out.push(bv.clone());
                            continue;
                        }
                    }
                }
            }
            if let Some(an) = a {
                if t_eq(&cx.ir, &out[j as usize], "table")? && cx.ir.list(cx.ir.req_list(an, ROWS)?).len() >= 2 {
                    let ra = rows_nodes(&cx.ir, &rows_lists(&cx.ir, an)?)?;
                    let rb = rows_nodes(&cx.ir, &rows_lists(&cx.ir, b)?)?;
                    let ca: Vec<NId> = ra.iter().flatten().copied().collect();
                    let cb: Vec<NId> = rb.iter().flatten().copied().collect();
                    let nca = ncols_or(&cx.ir, an, &ca, false)?;
                    let ncb = ncols_or(&cx.ir, b, &cb, false)?;
                    let (h0, h1) = (ra[0].clone(), rb[0].clone());
                    let mut ka = vec![];
                    for &c in &h0 {
                        ka.push((cx.ir.req_int(c, C)?, cx.ir.req_int(c, CS)?, cell_key(&cx.ir, c)?));
                    }
                    let mut kb = vec![];
                    for &c in &h1 {
                        kb.push((cx.ir.req_int(c, C)?, cx.ir.req_int(c, CS)?, cell_key(&cx.ir, c)?));
                    }
                    if nca == ncb && ka == kb && ra.len() >= 3 && nca >= 2 && h0.len() >= 2 && !(cx.hc.on("tabcard")? && new_card(&cx.ir, &ra, &rb)?) {
                        let mut all_tag = true;
                        for x in &ka {
                            if strip_tags(&x.2).is_empty() {
                                all_tag = false;
                                break;
                            }
                        }
                        let mut rs1 = true;
                        for &c in h0.iter().chain(h1.iter()) {
                            if cx.ir.req_int(c, RS)? != 1 {
                                rs1 = false;
                                break;
                            }
                        }
                        if all_tag && rs1 && rb.len() >= 2 && !rows_overrun(&cx.ir, &ra)? {
                            let n0 = ra.len() as i64;
                            let mut rest: Vec<Val> = vec![];
                            for r in &rb[1..] {
                                let mut row = vec![];
                                for &c in r {
                                    let n = cx.ir.dict_copy(c);
                                    let nr = cx.ir.req_int(c, R)? - 1 + n0;
                                    cx.ir.set(n, R, Val::Int(nr));
                                    row.push(n);
                                }
                                let l = cx.ir.node_list(&row);
                                rest.push(Val::List(l));
                            }
                            let mut nrows: Vec<Val> = cx.ir.list(cx.ir.req_list(an, ROWS)?).clone();
                            nrows.extend(rest);
                            let na = cx.ir.dict_copy(an);
                            let nl = cx.ir.new_list(nrows);
                            cx.ir.set(na, ROWS, Val::List(nl));
                            out[j as usize] = Val::Node(na);
                            out.truncate(j as usize + 1);
                            continue;
                        }
                    }
                }
            }
        }
        out.push(bv.clone());
    }
    Ok(cx.ir.new_list(out))
}
pub(super) fn strip_tags(s: &str) -> String {
    let cs: Vec<char> = s.chars().collect();
    let mut out = String::new();
    let mut i = 0;
    while i < cs.len() {
        if cs[i] == '<' {
            let mut j = i + 1;
            while j < cs.len() && cs[j].is_ascii_lowercase() {
                j += 1;
            }
            if j > i + 1 && j < cs.len() && cs[j] == '>' {
                i = j + 1;
                continue;
            }
        }
        out.push(cs[i]);
        i += 1;
    }
    out
}
pub(super) fn num_family(t: &str) -> R<bool> {
    let t = strip(t);
    for i in 6..=19 {
        if rx::is_match(srx(i), t)? {
            return Ok(true);
        }
    }
    Ok(false)
}
pub(super) fn letter_spaced(t: &str) -> bool {
    let tk: Vec<&str> = t.split(is_space).filter(|x| !x.is_empty()).collect();
    tk.len() >= 4 && tk.iter().all(|x| clen(x) == 1 && x.chars().all(is_alpha1))
}
pub(super) fn opening_pair(ir: &Ir, out: &[Val], a: NId, b: NId) -> R<bool> {
    for x in &out[..out.len() - 1] {
        let xn = node(x)?;
        if t_eq(ir, x, "p")? && !strip(ir.str_or(xn, TEXT, "")?).is_empty() {
            return Ok(false);
        }
    }
    let nb = clen(ir.req_str(b, TEXT)?);
    let (pa, pb) = (ir.get(a, PINFO).cloned().unwrap_or(Val::None), ir.get(b, PINFO).cloned().unwrap_or(Val::None));
    let get = |p: &Val, k: Sym| -> R<Val> {
        match p {
            Val::None => Ok(Val::None),
            Val::Node(n) => Ok(ir.get(*n, k).cloned().unwrap_or(Val::None)),
            v => {
                if ir.truthy(v) {
                    bail("pinfo type")
                } else {
                    Ok(Val::None)
                }
            }
        }
    };
    let truthy_ab = ir.truthy(&ir.get(a, HINFO).cloned().unwrap_or(Val::None)) || ir.truthy(&ir.get(b, HINFO).cloned().unwrap_or(Val::None));
    Ok(nb <= 60 && ir.eq(&get(&pa, ALIGN)?, &get(&pb, ALIGN)?) && ir.eq(&get(&pa, STYLE_NAME)?, &get(&pb, STYLE_NAME)?) && ir.eq(&get(&pa, sym("auto"))?, &get(&pb, sym("auto"))?) && !truthy_ab && !matches!(pa, Val::None))
}
pub(super) fn lax_pair_ok(ta: &str, tb: &str) -> R<bool> {
    let (a, b) = (strip(ta), strip(tb));
    if num_family(a)? || num_family(b)? || rx::is_match(srx(S::NOTE_RE), a)? || rx::is_match(srx(S::NOTE_RE), b)? || rx::is_match(srx(128), b)? {
        return Ok(false);
    }
    if rx::is_search(srx(129), a)? || rx::is_search(srx(129), b)? {
        return Ok(false);
    }
    let ch = ws_remove(a);
    if ch.is_empty() {
        return Ok(true);
    }
    let digits = ch.chars().filter(|c| c.is_ascii_digit() || crate::unitab::is_digit_char(*c)).count();
    Ok((digits as f64) / (clen(&ch) as f64) < 0.4)
}
pub(super) fn t2p_ok(ta: &str, tb: &str) -> R<bool> {
    let (ta, tb) = (strip(ta), strip(tb));
    if ta.is_empty() || tb.is_empty() || rx::is_search(srx(41), &format!("{}{}", ta, tb))? {
        return Ok(false);
    }
    if rx::is_search(srx(42), ta)? || rx::is_search(srx(43), ta)? {
        return Ok(false);
    }
    if rx::is_search(srx(43), tb)? || rx::is_search(srx(44), tb)? {
        return Ok(false);
    }
    if rx::is_match(srx(45), tb)? {
        return Ok(false);
    }
    Ok(true)
}
pub fn merge_title_lines(cx: &mut Cx, bl: LId, body_sz: f64, in_box: bool) -> R<LId> {
    let src = cx.ir.list(bl).clone();
    let mut out: Vec<Val> = vec![];
    for bv in &src {
        let b = node(bv)?;
        if t_eq(&cx.ir, bv, "box")? {
            let kl = kids_list(&cx.ir, b)?;
            let inb = cx.ir.list(kl).len() <= 4;
            let nk = merge_title_lines(cx, kl, body_sz, inb)?;
            cx.ir.set(b, KIDS, Val::List(nk));
        }
        if let Some(last) = out.last().cloned() {
            if t_eq(&cx.ir, bv, "p")? && t_eq(&cx.ir, &last, "p")? && role_is(&cx.ir, b, "paragraph") && role_is(&cx.ir, node(&last)?, "paragraph")
                && !(super::p1_decl::DECL.with(|d| d.get()) && !cx.ir.gtruthy(b, _AUTHLV) && !cx.ir.gtruthy(node(&last)?, _AUTHLV)) {
                let a = node(&last)?;
                let (at, bt) = (cx.ir.req_str(a, TEXT)?.to_string(), cx.ir.req_str(b, TEXT)?.to_string());
                if cx.hc.co && letter_spaced(strip(&at)) && letter_spaced(strip(&bt)) && !strip(&at).contains('\n') && !strip(&bt).contains('\n') {
                    cx.ir.set(a, sym("_cover"), Val::Bool(true));
                    cx.ir.set(b, sym("_cover"), Val::Bool(true));
                    out.push(bv.clone());
                    continue;
                }
                let sa_size = style_f(&cx.ir, a, SIZE, 0.0)?;
                let sb_size = style_f(&cx.ir, b, SIZE, 0.0)?;
                if cx.hc.fmt_is("odt") && cx.hc.on("title2p")? {
                    let mut any = false;
                    for x in &out[..out.len() - 1] {
                        let xn = node(x)?;
                        if t_eq(&cx.ir, x, "p")? && !strip(cx.ir.str_or(xn, TEXT, "")?).is_empty() && style_f(&cx.ir, xn, SIZE, 0.0)? >= sa_size - 1.0 {
                            any = true;
                            break;
                        }
                    }
                    let none_of = |ir: &Ir, n: NId, k: Sym| matches!(ir.get(n, k), None | Some(Val::None));
                    if !any && out.len() < 40 && sa_size >= 1.3 * body_sz && t2p_ok(&at, &bt)? && none_of(&cx.ir, a, OUTLINE) && none_of(&cx.ir, b, OUTLINE) && none_of(&cx.ir, a, sym("inh_outline")) && none_of(&cx.ir, b, sym("inh_outline")) {
                        out.push(bv.clone());
                        continue;
                    }
                }
                let joinit = (cx.hc.on("titlepair")? && super::p1_title::title_pair(&cx.ir, a, b)?) || (in_box && cx.hc.on("titlerun")? && super::p1_title::title_run(&cx.ir, a, b, body_sz)?);
                if joinit {
                    let nt = format!("{} {}", at.trim_end_matches(is_space), bt.trim_start_matches(is_space));
                    cx.ir.set(a, TEXT, vstr(&nt));
                    let ml = cx.ir.int_or(a, sym("merged_lines"), 1)? + 1;
                    cx.ir.set(a, sym("merged_lines"), Val::Int(ml));
                    continue;
                }
                let ell = cx.hc.fmt_in(&["docx", "doc", "rtf", "odt", "hwp", "hwpx"]) && cx.hc.on("titleell")? && rx::is_search(super::p1_guess::px(super::p1_pats::ST_ELLIPSIS_END), &at)?;
                let lax = cx.hc.ts && ((in_box && cx.hc.fmt_in(&["hwp", "hwpx"])) || (cx.hc.hm2 && opening_pair(&cx.ir, &out, a, b)?)) && sa_size >= body_sz + 1.5 && lax_pair_ok(&at, &bt)?;
                let thr = if lax { 1.1 } else { 1.3 };
                let a_bold = match style_get(&cx.ir, a, BOLD)? { Some(v) => cx.ir.truthy(&v), None => false };
                let b_bold = match style_get(&cx.ir, b, BOLD)? { Some(v) => cx.ir.truthy(&v), None => false };
                if sa_size >= thr * body_sz && (sa_size - sb_size).abs() < 0.3 && (ell || a_bold == b_bold) && !cx.ir.gtruthy(a, LIST) && !cx.ir.gtruthy(b, LIST) {
                    let sent_a = rx::is_search(srx(S::SENT_END), at.trim_end_matches(|c| c == '!' || c == '?'))?;
                    let sent_ok = ell || !sent_a || (in_box && cx.hc.fmt_in(&["hwp", "hwpx"]) && cx.hc.on("titlesent")? && sa_size >= 1.3 * body_sz);
                    if sent_ok && clen(&at) + clen(&bt) <= 100 && !rx::is_match(srx(S::BULLET_RE), &bt)? && !rx::is_match(srx(S::ATTACH_RE), &bt)? && !cx.ir.gtruthy(b, sym("_nomerge")) && !(cx.hc.fmt_in(&["docx", "doc", "rtf", "odt", "hwp", "hwpx"]) && cx.hc.on("titletoc")? && super::p1_title::contents_title(&bt)?) && !(cx.hc.fmt_in(&["docx", "doc", "rtf", "odt", "hwp", "hwpx"]) && cx.hc.on("coverlines")? && cx.ir.int_or(b, sym("gap"), 0)? >= 2) && !(cx.hc.on("hmergenum")? && cx.hc.fmt_in(&["hwp", "hwpx"]) && { let (f, n) = super::p1_hwp::marker(&bt)?; n.is_some() && !matches!(f.as_deref(), Some("1" | "ga" | "annex" | "annex<")) }) && !(cx.hc.on("hmergeenum")? && rx::is_match(srx(S::ENUM_RE), &bt)?) && !(cx.hc.on("hmergecirc")? && cx.hc.fmt_in(&["hwp", "hwpx"]) && rx::is_match(srx(S::_CIRC_ENUM), &bt)?) && !(cx.hc.on("hwpmast2")? && cx.hc.fmt_in(&["hwp", "hwpx"]) && rx::is_match(srx(130), &bt)?) {
                        let center = |ir: &Ir, n: NId| -> R<bool> { Ok(matches!(align_of(ir, n)?, Val::Str(ref s) if &**s == "CENTER")) };
                        let ok = in_box || (center(&cx.ir, a)? && center(&cx.ir, b)?) || (cx.hc.hm2 && opening_pair(&cx.ir, &out, a, b)?) || ell;
                        if ok {
                            let nt = format!("{} {}", at.trim_end_matches(is_space), bt.trim_start_matches(is_space));
                            cx.ir.set(a, TEXT, vstr(&nt));
                            let ml = cx.ir.int_or(a, sym("merged_lines"), 1)? + 1;
                            cx.ir.set(a, sym("merged_lines"), Val::Int(ml));
                            continue;
                        }
                    }
                }
            }
        }
        out.push(bv.clone());
    }
    Ok(cx.ir.new_list(out))
}

pub(super) fn round2(x: f64) -> R<f64> {
    if !x.is_finite() {
        return bail("round non-finite");
    }
    Ok(py_round_half_even(x * 2.0) / 2.0)
}
pub(super) fn most_common<K: Copy>(v: &[(K, i64)]) -> Option<(K, i64)> {
    let mut best: Option<(K, i64)> = None;
    for e in v {
        match best {
            Some(b) if b.1 >= e.1 => {}
            _ => best = Some(*e),
        }
    }
    best
}
pub(super) fn bump(v: &mut Vec<((f64, bool), i64)>, k: (f64, bool), n: i64) {
    match v.iter_mut().find(|e| e.0 == k) {
        Some(e) => e.1 += n,
        None => v.push((k, n)),
    }
}
pub fn body_style(cx: &mut Cx, blocks: LId) -> R<(f64, bool)> {
    let mut ps = vec![];
    iter_paras(&cx.ir, blocks, true, &mut ps)?;
    let mut cnt: Vec<((f64, bool), i64)> = vec![];
    let mut cnt_top: Vec<((f64, bool), i64)> = vec![];
    for (b, mut top) in ps.iter().copied() {
        if cx.ir.gtruthy(b, sym("_tabnote")) {
            top = false;
        } else if !role_is(&cx.ir, b, "paragraph") {
            continue;
        }
        let n = match cx.ir.get(b, TEXT) {
            None | Some(Val::None) => 0,
            Some(Val::Str(s)) => clen(strip(s)) as i64,
            Some(v) => {
                if cx.ir.truthy(v) {
                    return bail("text type");
                }
                0
            }
        };
        let key = (round2(style_f(&cx.ir, b, SIZE, 10.0)?)?, match style_get(&cx.ir, b, BOLD)? { Some(v) => cx.ir.truthy(&v), None => false });
        bump(&mut cnt, key, n);
        if top {
            bump(&mut cnt_top, key, n);
        }
    }
    let sum_top: i64 = cnt_top.iter().map(|e| e.1).sum();
    let sum_all: i64 = cnt.iter().map(|e| e.1).sum();
    let mut use_top = false;
    if sum_top >= 300 && sum_top as f64 >= 0.25 * sum_all as f64 && !cnt.is_empty() {
        use_top = most_common(&cnt_top).unwrap().0 .0 != most_common(&cnt).unwrap().0 .0;
    }
    let cnt = if use_top { cnt_top } else { cnt };
    if cnt.is_empty() {
        return Ok((10.0, false));
    }
    let ((sz, bold), _) = most_common(&cnt).unwrap();
    if bold && cx.hc.on("bodysent")? {
        let mut sent: Vec<((f64, bool), i64)> = vec![];
        for (b, _) in ps.iter().copied() {
            if !role_is(&cx.ir, b, "paragraph") {
                continue;
            }
            let t = match cx.ir.get(b, TEXT) {
                None | Some(Val::None) => String::new(),
                Some(Val::Str(s)) => strip(s).to_string(),
                Some(v) => {
                    if cx.ir.truthy(v) {
                        return bail("text type");
                    }
                    String::new()
                }
            };
            if !t.is_empty() && rx::is_search(srx(S::SENT_END), &t)? {
                let key = (round2(style_f(&cx.ir, b, SIZE, 10.0)?)?, match style_get(&cx.ir, b, BOLD)? { Some(v) => cx.ir.truthy(&v), None => false });
                bump(&mut sent, key, clen(&t) as i64);
            }
        }
        if !sent.is_empty() {
            let ((sz2, bold2), _) = most_common(&sent).unwrap();
            if !bold2 {
                return Ok((sz2, bold2));
            }
        }
    }
    Ok((sz, bold))
}
thread_local! {
    pub static STAGE: std::cell::RefCell<Vec<(&'static str, f64)>> = std::cell::RefCell::new(Vec::new());
}
pub(super) fn stage<T>(name: &'static str, f: impl FnOnce() -> T) -> T {
    let t0 = std::time::Instant::now();
    let r = f();
    let dt = t0.elapsed().as_secs_f64();
    STAGE.with(|s| {
        let mut s = s.borrow_mut();
        match s.iter_mut().find(|e| e.0 == name) {
            Some(e) => e.1 += dt,
            None => s.push((name, dt)),
        }
    });
    r
}
pub fn infer_pre(cx: &mut Cx, blocks: LId, no_degen: bool, slides: bool) -> R<Val> {
    use super::fam_f1h as H;
    let hwx = cx.hc.fmt_in(&["hwp", "hwpx"]);
    let mut blocks = blocks;
    if cx.hc.on_cfg("onerowtext")? {
        blocks = stage("stamp_srcrows", || stamp_srcrows(cx, blocks))?;
    }
    blocks = stage("split_item_lines", || split_item_lines(cx, blocks))?;
    if cx.hc.on_cfg("hwonepagehf")? && cx.hc.fmt_is("hwp") {
        blocks = stage("hwp_onepage_hf", || H::hwp_onepage_hf(cx, blocks))?;
    }
    let ts24 = cx.hc.on_cfg("tabsep24")? && cx.hc.fmt_in(&["docx", "odt"]);
    let odtsep = cx.hc.on_cfg("odtsep")? && cx.hc.fmt_is("odt");
    cx.hc.ts24 = ts24;
    cx.hc.odtsep = odtsep;
    if cx.hc.on_cfg("piclayout")? && cx.hc.fmt_in(&["docx", "doc", "rtf", "odt", "hwp", "hwpx"]) {
        blocks = stage("pic_layout", || super::p1_layout::pic_layout(cx, blocks, None))?;
    }
    if cx.hc.on_cfg("gridcut")? && cx.hc.fmt_in(&["doc", "rtf"]) {
        blocks = stage("grid_cut", || super::p1_layout::grid_cut(cx, blocks))?;
    }
    if cx.hc.on_cfg("tabcont")? && cx.hc.fmt_in(&["docx", "odt", "rtf", "hwp", "hwpx"]) {
        blocks = stage("tab_cont", || tab_cont(cx, blocks))?;
    }
    if cx.hc.on_cfg("declkeeprow")? && cx.hc.fmt_in(&["hwp", "hwpx"]) {
        super::p1_layout::mark_body_tables(cx, blocks)?;
    }
    let slide = cx.hc.fmt_in(&["pptx", "ppt", "odp"]) && cx.hc.on_cfg("slidekeep")?;
    if cx.hc.on_cfg("tabprose")? && !slide {
        blocks = stage("lift_prose_rows", || lift_prose_rows(cx, blocks))?;
    }
    if cx.hc.on_cfg("gapsplit")? && (cx.hc.fmt_is("odt") || (cx.hc.on_cfg("gapsplitx")? && cx.hc.fmt_in(&["docx", "rtf", "doc"]))) {
        blocks = stage("gap_split", || gap_split(cx, blocks))?;
    }
    if hwx && cx.hc.on_cfg("hwptitlecell")? {
        blocks = stage("hwp_titlecell", || H::hwp_titlecell(cx, blocks))?;
    }
    if hwx && cx.hc.on_cfg("hwptitletab")? {
        blocks = stage("hwp_titletab", || H::hwp_titletab(cx, blocks))?;
    }
    if hwx && cx.hc.on_cfg("brktab")? {
        blocks = stage("hwp_brktab", || H::hwp_brktab(cx, blocks))?;
    }
    if !no_degen {
        let t = stage("tab_tables", || tab_tables(cx, blocks))?;
        if hwx && cx.hc.on_cfg("fieldrow")? {
            super::p1_misc::mark_field_rows(cx, t)?;
        }
        blocks = stage("degen_tables", || degen_tables(cx, t, false))?;
    }
    let (body_sz, body_bold) = stage("body_style", || body_style(cx, blocks))?;
    if hwx && cx.hc.on_cfg("hwpmastlbl")? {
        blocks = stage("hwp_mastlabel", || H::hwp_mastlabel(cx, blocks))?;
    }
    if hwx && cx.hc.on_cfg("hwpembargo")? {
        blocks = stage("hwp_embargo", || H::hwp_embargo(cx, blocks))?;
    }
    if hwx && cx.hc.on_cfg("hwpclosers")? {
        let sig = cx.hc.on_cfg("hwpsig")?;
        blocks = stage("hwp_closers", || H::hwp_closers(cx, blocks, sig))?;
    }
    if hwx && cx.hc.on_cfg("hwptsplit")? {
        blocks = stage("hwp_titlesplit", || {
            let mut st = false;
            H::hwp_titlesplit(cx, blocks, body_sz, &mut st, blocks)
        })?;
    }
    if hwx && cx.hc.on_cfg("hwpart")? {
        blocks = stage("hwp_artsplit", || H::hwp_artsplit(cx, blocks))?;
    }
    if !slide {
        blocks = stage("lift_title_rows", || lift_title_rows(cx, blocks, body_sz))?;
    }
    if cx.hc.on_cfg("leadtitle")? && !slide {
        blocks = stage("lift_lead_title", || lift_lead_title(cx, blocks, body_sz))?;
    }
    if hwx && cx.hc.on_cfg("tocref")? {
        stage("tocref", || H::tocref_stage(cx, blocks, false))?;
    } else if hwx && cx.hc.on_cfg("tocreflist")? {
        stage("tocref", || H::tocref_stage(cx, blocks, true))?;
    }
    if cx.hc.on_cfg("hwxformrow")? && cx.hc.fmt_is("hwpx") {
        blocks = stage("rulea_peel", || H::rulea_peel(cx, blocks))?;
    }
    if cx.hc.on_cfg("tabhead")? && !slide {
        blocks = stage("lift_head_rows", || lift_head_rows(cx, blocks))?;
    }
    if cx.hc.fmt_in(&["docx", "doc", "rtf"]) && cx.hc.on_cfg("lsdepth")? {
        style_list_depth(cx, blocks)?;
    }
    super::p1_decl::count_decl(cx, blocks, slides)?;
    if cx.hc.on_cfg("boxrepeat")? && cx.hc.fmt_in(&["docx", "doc", "rtf", "odt", "hwp", "hwpx"]) {
        super::p1_layout::box_repeats(cx, blocks)?;
    }
    super::p1_decl::mark_decl(cx, blocks)?;
    if cx.hc.fmt_in(&["docx", "doc", "rtf", "odt", "hwp", "hwpx"]) && cx.hc.on("dashwrap")? {
        blocks = super::p1_title::join_dash_wrap(cx, blocks)?;
    }
    super::p1_hwp::front_mark(cx, blocks, body_sz)?;
    if cx.hc.fmt_in(&["docx", "doc", "rtf", "odt", "hwp", "hwpx"]) && cx.hc.on("coverlines")? && !slide {
        blocks = stage("titleblock_join", || super::p1_decl::cover_join(cx, blocks, body_sz, body_bold))?;
    }
    let ts = cx.hc.on_cfg("titlesz")? && !slides;
    let hm2 = cx.hc.on_cfg("hmerge2")? && !slides && cx.hc.fmt_in(&["docx", "doc", "odt", "rtf", "hwp", "hwpx"]);
    let co = cx.hc.on_cfg("coverorg")? && cx.hc.fmt_in(&["hwp", "hwpx"]);
    cx.hc.ts = ts;
    cx.hc.hm2 = hm2;
    cx.hc.co = co;
    let t = if slide { blocks } else { stage("merge_title_lines", || merge_title_lines(cx, blocks, body_sz, false))? };
    blocks = stage("merge_number_only", || merge_number_only(cx, t))?;
    let bf = stage("body_font", || body_font(cx, blocks, body_sz))?;
    Ok(Val::Tuple(Rc::new(vec![
        Val::List(blocks),
        Val::Float(body_sz),
        Val::Bool(body_bold),
        bf,
        Val::Tuple(Rc::new(vec![Val::Bool(ts24), Val::Bool(odtsep), Val::Bool(ts), Val::Bool(hm2), Val::Bool(co)])),
    ])))
}

pub(super) fn arg<'a>(a: &'a [Val], i: usize) -> R<&'a Val> {
    a.get(i).ok_or_else(|| Bail("missing arg".into()))
}
pub(super) fn opt_node(n: Option<NId>) -> Val {
    match n {
        Some(x) => Val::Node(x),
        None => Val::None,
    }
}
pub(super) fn f_has_content(cx: &mut Cx, a: &[Val]) -> R<Val> {
    Ok(Val::Bool(has_content(&cx.ir, node(arg(a, 0)?)?)?))
}
pub(super) fn f_cell_text(cx: &mut Cx, a: &[Val]) -> R<Val> {
    Ok(vstr(&cell_text(&cx.ir, node(arg(a, 0)?)?)?))
}
pub(super) fn f_cell_full(cx: &mut Cx, a: &[Val]) -> R<Val> {
    Ok(vstr(&cell_full(&cx.ir, node(arg(a, 0)?)?)?))
}
pub(super) fn f_join_cells(cx: &mut Cx, a: &[Val]) -> R<Val> {
    let cells = cx.ir.nodes_of(list_id(arg(a, 0)?)?)?;
    Ok(Val::List(join_cells(&mut cx.ir, &cells)?))
}
pub(super) fn f_form_like(cx: &mut Cx, a: &[Val]) -> R<Val> {
    Ok(Val::Bool(form_like(cx, node(arg(a, 0)?)?)?))
}
pub(super) fn f_title_row_ok(cx: &mut Cx, a: &[Val]) -> R<Val> {
    Ok(Val::Bool(title_row_ok(&cx.ir, node(arg(a, 0)?)?)?))
}
pub(super) fn strish(cx: &Cx, v: &Val) -> R<String> {
    match v {
        Val::None => Ok(String::new()),
        Val::Str(s) => Ok(s.to_string()),
        x => {
            if cx.ir.truthy(x) {
                bail("str type")
            } else {
                Ok(String::new())
            }
        }
    }
}
pub(super) fn optf(x: Option<f64>) -> Val {
    match x {
        Some(f) => Val::Float(f),
        None => Val::None,
    }
}
pub(super) fn f_fill_lum(cx: &mut Cx, a: &[Val]) -> R<Val> {
    Ok(optf(fill_lum(&strish(cx, arg(a, 0)?)?)?))
}
pub(super) fn f_luma601(cx: &mut Cx, a: &[Val]) -> R<Val> {
    Ok(optf(luma601(&strish(cx, arg(a, 0)?)?)?))
}
pub(super) fn f_band_visible(cx: &mut Cx, a: &[Val]) -> R<Val> {
    Ok(Val::Bool(band_visible(&cx.ir, node(arg(a, 0)?)?, node(arg(a, 1)?)?)?))
}
pub(super) fn f_banner_bold(cx: &mut Cx, a: &[Val]) -> R<Val> {
    let (c, k) = (node(arg(a, 0)?)?, node(arg(a, 1)?)?);
    Ok(Val::Bool(banner_bold(cx, c, k)?))
}
pub(super) fn f_tab_cell(_cx: &mut Cx, a: &[Val]) -> R<Val> {
    match arg(a, 0)? {
        Val::Str(s) => Ok(vstr(tab_cell(s)?)),
        _ => bail("str"),
    }
}
pub(super) fn f_tab_score(cx: &mut Cx, a: &[Val]) -> R<Val> {
    let mut rows: Vec<Vec<String>> = vec![];
    for r in cx.ir.list(list_id(arg(a, 0)?)?) {
        let mut row = vec![];
        for x in cx.ir.list(list_id(r)?) {
            match x {
                Val::Str(s) => row.push(s.to_string()),
                _ => return bail("row elem"),
            }
        }
        rows.push(row);
    }
    let (s, w) = tab_score(&rows)?;
    let mut items = vec![];
    for (k, on) in [("list", w.list), ("toc", w.toc), ("empty_col", w.empty_col), ("prose", w.prose), ("keyvalue", w.keyvalue), ("special", w.special)] {
        if on {
            items.push((sym(k), Val::Int(1)));
        }
    }
    let d = cx.ir.new_node(items);
    Ok(Val::Tuple(Rc::new(vec![Val::Float(s), Val::Node(d)])))
}
pub(super) fn f_tab_tables(cx: &mut Cx, a: &[Val]) -> R<Val> {
    Ok(Val::List(tab_tables(cx, list_id(arg(a, 0)?)?)?))
}
pub(super) fn f_degen_tables(cx: &mut Cx, a: &[Val]) -> R<Val> {
    let nested = match a.get(1) {
        None => false,
        Some(Val::Bool(b)) => *b,
        _ => return bail("nested type"),
    };
    Ok(Val::List(degen_tables(cx, list_id(arg(a, 0)?)?, nested)?))
}
pub(super) fn f_mic(cx: &mut Cx, a: &[Val]) -> R<Val> {
    Ok(Val::Node(merge_invisible_columns(cx, node(arg(a, 0)?)?)?))
}
pub(super) fn f_mbr(cx: &mut Cx, a: &[Val]) -> R<Val> {
    Ok(Val::Node(merge_band_row(cx, node(arg(a, 0)?)?)?))
}
pub(super) fn f_mivc(cx: &mut Cx, a: &[Val]) -> R<Val> {
    Ok(Val::Node(merge_invisible_cells(cx, node(arg(a, 0)?)?)?))
}
pub(super) fn f_mir(cx: &mut Cx, a: &[Val]) -> R<Val> {
    Ok(Val::Node(merge_invisible_rows(cx, node(arg(a, 0)?)?)?))
}
pub(super) fn f_mcl(cx: &mut Cx, a: &[Val]) -> R<Val> {
    Ok(match marker_column_list(cx, node(arg(a, 0)?)?)? {
        Some(l) => Val::List(l),
        None => Val::None,
    })
}
pub(super) fn f_ttl(cx: &mut Cx, a: &[Val]) -> R<Val> {
    Ok(match toc_table_lines(cx, node(arg(a, 0)?)?)? {
        Some(l) => Val::List(l),
        None => Val::None,
    })
}
pub(super) fn f_mlr(cx: &mut Cx, a: &[Val]) -> R<Val> {
    let title = match a.get(2) {
        None => false,
        Some(Val::Bool(b)) => *b,
        _ => return bail("title type"),
    };
    let (b, n) = (node(arg(a, 0)?)?, node(arg(a, 1)?)?);
    Ok(opt_node(merge_label_row(cx, b, n, title)?))
}

pub(super) fn f_lift_head_rows(cx: &mut Cx, a: &[Val]) -> R<Val> {
    Ok(Val::List(lift_head_rows(cx, list_id(arg(a, 0)?)?)?))
}
pub(super) fn f_shade_banner(cx: &mut Cx, a: &[Val]) -> R<Val> {
    let rows = rows_from_val(&cx.ir, arg(a, 0)?)?;
    let ri = usize_arg(arg(a, 1)?)?;
    Ok(Val::Bool(shade_banner(cx, &rows, ri, node(arg(a, 2)?)?, node(arg(a, 3)?)?, int_arg(arg(a, 4)?)?)?))
}
pub(super) fn f_bold_band(cx: &mut Cx, a: &[Val]) -> R<Val> {
    let rows = rows_from_val(&cx.ir, arg(a, 0)?)?;
    let ri = usize_arg(arg(a, 1)?)?;
    Ok(Val::Bool(bold_band(cx, &rows, ri, node(arg(a, 2)?)?, node(arg(a, 3)?)?, int_arg(arg(a, 4)?)?)?))
}
pub(super) fn rows_from_val(ir: &Ir, v: &Val) -> R<Vec<Vec<NId>>> {
    let l = list_id(v)?;
    let mut out = vec![];
    for r in ir.list(l) {
        out.push(ir.nodes_of(list_id(r)?)?);
    }
    Ok(out)
}
pub(super) fn usize_arg(v: &Val) -> R<usize> {
    match v {
        Val::Int(i) if *i >= 0 => Ok(*i as usize),
        _ => bail("usize arg"),
    }
}
pub(super) fn int_arg(v: &Val) -> R<i64> {
    match v {
        Val::Int(i) => Ok(*i),
        _ => bail("int arg"),
    }
}

pub(super) fn f_stamp(cx: &mut Cx, a: &[Val]) -> R<Val> {
    Ok(Val::List(stamp_srcrows(cx, list_id(arg(a, 0)?)?)?))
}
pub(super) fn f_body_font(cx: &mut Cx, a: &[Val]) -> R<Val> {
    body_font(cx, list_id(arg(a, 0)?)?, numf(arg(a, 1)?)?)
}
pub(super) fn f_mno(cx: &mut Cx, a: &[Val]) -> R<Val> {
    Ok(Val::List(merge_number_only(cx, list_id(arg(a, 0)?)?)?))
}
pub(super) fn f_sil(cx: &mut Cx, a: &[Val]) -> R<Val> {
    Ok(Val::List(split_item_lines(cx, list_id(arg(a, 0)?)?)?))
}
pub(super) fn f_gap(cx: &mut Cx, a: &[Val]) -> R<Val> {
    Ok(Val::List(gap_split(cx, list_id(arg(a, 0)?)?)?))
}
pub(super) fn f_lpr(cx: &mut Cx, a: &[Val]) -> R<Val> {
    Ok(Val::List(lift_prose_rows(cx, list_id(arg(a, 0)?)?)?))
}
pub(super) fn f_llt(cx: &mut Cx, a: &[Val]) -> R<Val> {
    Ok(Val::List(lift_lead_title(cx, list_id(arg(a, 0)?)?, numf(arg(a, 1)?)?)?))
}
pub(super) fn f_ltr(cx: &mut Cx, a: &[Val]) -> R<Val> {
    Ok(Val::List(lift_title_rows(cx, list_id(arg(a, 0)?)?, numf(arg(a, 1)?)?)?))
}
pub(super) fn f_tcont(cx: &mut Cx, a: &[Val]) -> R<Val> {
    Ok(Val::List(tab_cont(cx, list_id(arg(a, 0)?)?)?))
}
pub(super) fn f_mtl(cx: &mut Cx, a: &[Val]) -> R<Val> {
    let in_box = match a.get(2) {
        None => false,
        Some(Val::Bool(b)) => *b,
        _ => return bail("in_box type"),
    };
    Ok(Val::List(merge_title_lines(cx, list_id(arg(a, 0)?)?, numf(arg(a, 1)?)?, in_box)?))
}

pub(super) fn f_body_style(cx: &mut Cx, a: &[Val]) -> R<Val> {
    let (sz, b) = body_style(cx, list_id(arg(a, 0)?)?)?;
    Ok(Val::Tuple(Rc::new(vec![Val::Float(sz), Val::Bool(b)])))
}
pub(super) fn f_infer_pre(cx: &mut Cx, a: &[Val]) -> R<Val> {
    let nd = matches!(arg(a, 1)?, Val::Bool(true));
    let sl = matches!(arg(a, 2)?, Val::Bool(true));
    infer_pre(cx, list_id(arg(a, 0)?)?, nd, sl)
}

pub const FNS: &[(&str, F)] = &[
    ("body_style", f_body_style),
    ("infer_pre", f_infer_pre),
    ("_stamp_srcrows", f_stamp),
    ("_body_font", f_body_font),
    ("_merge_number_only", f_mno),
    ("split_item_lines", f_sil),
    ("_gap_split", f_gap),
    ("_lift_prose_rows", f_lpr),
    ("_lift_lead_title", f_llt),
    ("_lift_title_rows", f_ltr),
    ("_tab_cont", f_tcont),
    ("_pic_layout", |cx, a| Ok(Val::List(super::p1_layout::pic_layout(cx, list_id(arg(a, 0)?)?, None)?))),
    ("_mark_body_tables", |cx, a| super::p1_layout::mark_body_tables(cx, list_id(arg(a, 0)?)?).map(|_| Val::None)),
    ("_box_repeats", |cx, a| super::p1_layout::box_repeats(cx, list_id(arg(a, 0)?)?).map(|_| Val::None)),
    ("_mark_field_rows", |cx, a| super::p1_misc::mark_field_rows(cx, list_id(arg(a, 0)?)?).map(|_| Val::None)),
    ("relevel", |cx, a| super::p1_misc::relevel(cx, list_id(arg(a, 0)?)?, numf(arg(a, 1)?)?).map(|_| Val::None)),
    ("_merge_title_lines", f_mtl),
    ("_lift_head_rows", f_lift_head_rows),
    ("_shade_banner", f_shade_banner),
    ("_bold_band", f_bold_band),
    ("_has_content", f_has_content),
    ("_cell_text", f_cell_text),
    ("_cell_full", f_cell_full),
    ("_join_cells", f_join_cells),
    ("_form_like", f_form_like),
    ("_title_row_ok", f_title_row_ok),
    ("_fill_lum", f_fill_lum),
    ("_luma601", f_luma601),
    ("_band_visible", f_band_visible),
    ("_banner_bold", f_banner_bold),
    ("_tab_cell", f_tab_cell),
    ("_tab_score", f_tab_score),
    ("tab_tables", f_tab_tables),
    ("degen_tables", f_degen_tables),
    ("merge_invisible_columns", f_mic),
    ("merge_band_row", f_mbr),
    ("merge_invisible_cells", f_mivc),
    ("merge_invisible_rows", f_mir),
    ("marker_column_list", f_mcl),
    ("toc_table_lines", f_ttl),
    ("_merge_label_row", f_mlr),
];

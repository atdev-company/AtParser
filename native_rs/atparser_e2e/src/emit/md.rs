// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use super::prx::*;
use super::{Ctx, R};
use crate::bail;
use crate::util::{is_space, strip, Bail};
use crate::val::{dict, list, s as vs, V};
use std::rc::Rc;

pub type S = Rc<str>;

pub fn gstr(b: &V, k: &str, default: &str) -> R<S> {
    match b.get(k) {
        None => Ok(if default.is_empty() { EMPTY.with(|p| p.clone()) } else { Rc::from(default) }),
        Some(V::Str(x)) => Ok(x),
        _ => bail!("not-str"),
    }
}
pub fn gstr_n(b: &V, k: &str, default: &str) -> R<S> {
    match b.get(k) {
        None | Some(V::None) => Ok(Rc::from(if b.has(k) { "" } else { default })),
        Some(V::Str(x)) => Ok(x),
        _ => bail!("not-str"),
    }
}
pub fn gint(b: &V, k: &str, default: i64) -> R<i64> {
    match b.get(k) {
        None => Ok(default),
        Some(V::Int(i)) => Ok(i),
        Some(V::Bool(x)) => Ok(x as i64),
        _ => bail!("not-int"),
    }
}
pub fn gtruthy(b: &V, k: &str) -> bool {
    b.get(k).map_or(false, |v| v.truthy())
}
pub fn gt(b: &V) -> R<S> {
    match b.get("t") {
        Some(V::Str(x)) => Ok(x),
        _ => bail!("no-t"),
    }
}
thread_local! {
    static PARA: S = Rc::from("paragraph");
    static EMPTY: S = Rc::from("");
}
pub fn role_of(b: &V) -> S {
    match b.get("role") {
        None => PARA.with(|p| p.clone()),
        Some(V::Str(x)) => x,
        _ => Rc::from("\u{1}"),
    }
}
pub fn role_opt(b: &V) -> Option<S> {
    match b.get("role") {
        Some(V::Str(x)) => Some(x),
        Some(_) => Some(Rc::from("\u{1}")),
        None => None,
    }
}
pub fn kids_of(b: &V) -> R<Vec<V>> {
    match b.get("kids") {
        None => Ok(vec![]),
        Some(V::List(l)) => Ok(l.borrow().clone()),
        Some(V::Tuple(t)) => Ok(t.as_ref().clone()),
        _ => bail!("kids"),
    }
}
fn seq_items(v: &V) -> R<Vec<V>> {
    match v {
        V::List(l) => Ok(l.borrow().clone()),
        V::Tuple(t) => Ok(t.as_ref().clone()),
        _ => bail!("not-seq"),
    }
}
fn num(v: &V) -> R<f64> {
    match v {
        V::Int(i) => Ok(*i as f64),
        V::Float(f) => Ok(*f),
        V::Bool(b) => Ok(*b as i64 as f64),
        _ => bail!("not-num"),
    }
}
fn is_role(r: &str, names: &[&str]) -> bool {
    names.contains(&r)
}
fn nchars(s: &str) -> usize {
    s.chars().count()
}
fn first_cp(s: &str) -> Option<u32> {
    s.chars().next().map(|c| c as u32)
}
fn has_exotic(s: &str) -> bool {
    exotic(s)
}
fn ind_len(s: &str) -> usize {
    s.len() - s.trim_start_matches(' ').len()
}

pub struct Em<'a> {
    pub cx: &'a Ctx,
    pub nest: i32,
    pub dot_min: Option<i64>,
    pub dot_list: bool,
    pub last_list: Option<S>,
    pub lh: Vec<(i64, String, Option<i64>)>,
    pub lnear: bool,
}

pub fn dotted(t: Option<&str>) -> Option<i64> {
    let t = strip(t.unwrap_or(""));
    let g = dotnum(t)?;
    if dot_toc(t) || t.contains('\n') {
        return None;
    }
    Some(g)
}

fn cell_number_strip(t: &str) -> &str {
    let a = t.trim_start_matches(is_space);
    let digits = a.chars().take_while(|&c| c.is_ascii_digit() || crate::unitab::is_nd(c)).count();
    let k = if (1..=3).contains(&digits) {
        a.char_indices().nth(digits).map(|x| x.0)
    } else if digits == 0 && a.starts_with(|c: char| c.is_ascii_alphabetic()) {
        Some(1)
    } else {
        None
    };
    if let Some(k) = k {
        let r = &a[k..];
        if r.starts_with('.') || r.starts_with(')') {
            let after = &r[1..];
            if after.starts_with(is_space) {
                return after.trim_start_matches(is_space);
            }
        }
    }
    t
}
fn cget_i(c: &V, k: &str, d: i64) -> R<i64> {
    gint(c, k, d)
}
fn crs(c: &V) -> R<i64> {
    gint(c, "rs", 1)
}
fn ccs(c: &V) -> R<i64> {
    gint(c, "cs", 1)
}

impl<'a> Em<'a> {
    pub fn new(cx: &'a Ctx) -> Self {
        Em { cx, nest: 0, dot_min: None, dot_list: false, last_list: None, lh: vec![], lnear: false }
    }
    fn fmt_in(&self, names: &[&str]) -> bool {
        match self.cx.fmt.as_deref() {
            Some(f) => names.contains(&f),
            None => false,
        }
    }
    fn fmt_is(&self, n: &str) -> bool {
        self.cx.fmt.as_deref() == Some(n)
    }

    pub fn bare_amp(&self, s: String) -> String {
        let f = &self.cx.fl;
        if s.contains("&amp;") && ((self.fmt_in(&["odp", "ppt", "pptx"]) && f.ampbare) || (self.fmt_in(&["hwp", "hwpx"]) && f.hwampbare) || (self.fmt_in(&["html", "epub", "eml"]) && f.webamp) || (self.fmt_in(&["docx", "doc", "odt", "rtf"]) && f.wordampbare)) {
            return bare_amp_sub(&s);
        }
        s
    }
    pub fn lit_lt(&self, s: String) -> String {
        let f = &self.cx.fl;
        let mut s = self.bare_amp(s);
        if s.contains("&amp;") && s.contains('$') && self.fmt_in(&["epub", "html"]) && f.mathtex {
            s = mathtex_sub(&s);
        }
        if !s.contains('&') || !f.ltlit {
            return s;
        }
        let t = tagopen_sub(&s, f.ltmailat);
        let t = t.replace("&lt;", "<").replace('\0', "&lt;").replace("&gt;", ">");
        quote_sub(&t)
    }
    fn label_link(&self, lt: &str, url: &str) -> R<bool> {
        if !self.fmt_is("docx") || !self.cx.fl.linklabelplain {
            return Ok(false);
        }
        let t = strip(lt);
        if has_exotic(t) {
            bail!("ci-exotic");
        }
        if linkword(t) {
            return Ok(false);
        }
        if urlish(t) {
            return Ok(false);
        }
        let u = strip(url);
        let low: String = u.chars().take(7).map(|c| c.to_ascii_lowercase()).collect();
        Ok(low.starts_with("http") || low.starts_with("mailto:") || low.starts_with("ftp"))
    }
    pub fn md_inline(&self, text: &str, links: Option<V>) -> R<String> {
        let mut s = esc(text);
        let lk: Vec<V> = match &links {
            None | Some(V::None) => vec![],
            Some(l) => seq_items(l)?,
        };
        let mut pos = 0usize;
        for pair in lk.iter() {
            let pr = seq_items(pair)?;
            if pr.len() != 2 {
                bail!("link-pair");
            }
            let (lt, url) = (&pr[0], &pr[1]);
            if !lt.truthy() || !url.truthy() {
                continue;
            }
            let (lt, url) = match (lt, url) {
                (V::Str(a), V::Str(b)) => (a.clone(), b.clone()),
                _ => bail!("link-type"),
            };
            if strip(&url) == strip(&lt) {
                continue;
            }
            let us = strip(&url);
            let ulow: String = us.chars().take(7).map(|c| c.to_ascii_lowercase()).collect();
            if ulow == "mailto:" {
                let rest: String = us.chars().skip(7).collect();
                let first = rest.split('?').next().unwrap_or("");
                if strip(first) == strip(&lt) && self.cx.fl.mailtoplain {
                    continue;
                }
            }
            if self.label_link(&lt, &url)? {
                continue;
            }
            let e = esc(strip(&lt));
            let mut i = match s[pos..].find(&e) {
                Some(i) => pos + i,
                None => continue,
            };
            let an = |c: char| c.is_ascii_alphanumeric();
            let (head, tail) = (e.chars().next().map_or(false, an), e.chars().next_back().map_or(false, an));
            if self.cx.fl.linkword && self.fmt_in(&["html", "epub", "eml", "msg"]) && (head || tail) {
                let mut j = Some(i);
                while let Some(at) = j {
                    let lo = s[..at].chars().next_back().unwrap_or(' ');
                    let hi = s[at + e.len()..].chars().next().unwrap_or(' ');
                    if !((head && an(lo)) || (tail && an(hi))) {
                        i = at;
                        break;
                    }
                    let step = at + s[at..].chars().next().map_or(1, |c| c.len_utf8());
                    j = s[step..].find(&e).map(|x| x + step);
                }
            }
            let rep = format!("[{}]({})", e, url.replace(' ', "%20").replace(')', "%29"));
            s = format!("{}{}{}", &s[..i], rep, &s[i + e.len()..]);
            pos = i + rep.len();
        }
        if lk.len() > 1 && self.cx.fl.linkmerge && self.fmt_in(&["odp", "odt", "ods", "ppt", "pptx", "xls", "xlsx"]) {
            s = linkmerge(&s);
        }
        Ok(s)
    }
    fn join_wraps(&self, txt: &str) -> String {
        let lines: Vec<&str> = txt.split('\n').collect();
        let mut out: Vec<String> = vec![lines[0].to_string()];
        for ln in &lines[1..] {
            if strip(ln).is_empty() {
                continue;
            }
            let prev = out.last().unwrap().trim_end_matches(is_space).to_string();
            let pl = prev.chars().last();
            let mut wrap = pl.map_or(false, is_alpha) && strip(ln).chars().next().map_or(false, is_alpha);
            if !wrap && (pl.is_none() || matches!(pl, Some(',') | Some('，'))) && self.cx.fl.wrapcomma && self.fmt_in(&["hwp", "hwpx"]) {
                wrap = true;
            }
            if !wrap || bullet_re(ln) || enum_re(ln) || note_re(ln) || label_line(ln) {
                out.push(ln.to_string());
            } else {
                let l = out.last_mut().unwrap();
                *l = format!("{} {}", l.trim_end_matches(is_space), strip(ln));
            }
        }
        out.join("\n")
    }

    pub fn cell_md(&mut self, cell: &V) -> R<String> {
        let mut parts: Vec<String> = vec![];
        for k in kids_of(cell)? {
            let t = gt(&k)?;
            match &*t {
                "table" => {
                    self.nest += 1;
                    let r = self.table_md(&k);
                    self.nest -= 1;
                    parts.push(r?);
                }
                "p" => {
                    if let Some(r) = role_opt(&k) {
                        if is_role(&r, &["header", "footer", "comment"]) {
                            continue;
                        }
                    }
                    let tx = gstr(&k, "text", "")?;
                    let mut txs: &str = &tx;
                    if let Some(cp) = first_cp(txs) {
                        if cp >= 0xF0000 && !(0xF02B1..=0xF02BF).contains(&cp) {
                            let f = &self.cx.fl;
                            if f.puacell && self.fmt_in(&["hwp", "hwpx"]) && pua_cell(txs) {
                                txs = pua_cell_strip(txs);
                            }
                        }
                    }
                    if self.cx.fl.celllist && self.fmt_in(&["html", "epub", "eml", "msg"]) && k.get("list").map_or(false, |l| l.truthy() && gtruthy(&l, "ordered"))
                        && txs.chars().next().map_or(false, crate::unitab2::isalnum)
                    {
                        txs = cell_number_strip(txs);
                    }
                    let m = self.md_inline(txs, k.get("links"))?;
                    parts.push(m.replace('\n', "<br>"));
                }
                "figure" => parts.push(self.figure_md(&k)?),
                "eq" => parts.push(self.eq_md(&k, true)?),
                "box" => {
                    let c = dict(vec![("kids", k.get("kids").unwrap_or_else(|| list(vec![])))]);
                    parts.push(self.cell_md(&c)?);
                }
                _ => {}
            }
        }
        Ok(parts.into_iter().filter(|p| !p.is_empty()).collect::<Vec<_>>().join("<br>"))
    }
    fn onerow_text(&mut self, row: &[V]) -> R<String> {
        for c in row {
            if crs(c)? > 1 {
                return Ok(String::new());
            }
        }
        let mut parts: Vec<String> = vec![];
        for c in row {
            for k in kids_of(c)? {
                let kt = gt(&k)?;
                let is_p = &*kt == "p";
                if !(is_p || &*kt == "eq") || (is_p && is_role(&role_of(&k), &["heading", "caption", "title"])) {
                    if is_p && is_role(&role_of(&k), &["header", "footer", "comment"]) {
                        continue;
                    }
                    return Ok(String::new());
                }
            }
            let x = self.cell_md(c)?;
            if x.contains("<table") || x.contains("<figure") {
                return Ok(String::new());
            }
            let x = sub_br(&x, " ");
            let x = sub_ws1(&x);
            let x = strip(&x);
            if !x.is_empty() {
                parts.push(x.to_string());
            }
        }
        if parts.is_empty() {
            return Ok(String::new());
        }
        let mut s = self.lit_lt(parts.join(" "));
        if onerow_lead(&s) {
            s = format!("\\{}", s);
        }
        Ok(s)
    }
    fn blank_cell(&mut self, c: &V) -> R<bool> {
        Ok(strip(&self.cell_md(c)?).is_empty())
    }
    fn fill_keep(&mut self, rr: &[Vec<V>]) -> R<std::collections::BTreeSet<i64>> {
        let mut ncol = 0;
        for row in rr {
            for c in row {
                ncol = ncol.max(gint(c, "c", 0)? + ccs(c)?);
            }
        }
        let mut keep = std::collections::BTreeSet::new();
        for j in 0..ncol {
            let mut st: Vec<(usize, V)> = vec![];
            for (ri, row) in rr.iter().enumerate() {
                for c in row {
                    if req_i(c, "c")? == j && ccs(c)? == 1 {
                        st.push((ri, c.clone()));
                    }
                }
            }
            if st.is_empty() {
                continue;
            }
            let mut all_empty = true;
            for (_, c) in &st {
                if !self.blank_cell(c)? {
                    all_empty = false;
                    break;
                }
            }
            if !all_empty || st.len() < 2.max(rr.len() / 3) {
                continue;
            }
            let mut good = 0usize;
            for (ri, e) in &st {
                let row = &rr[*ri];
                let mut lf: Option<V> = None;
                for c in row {
                    if req_i(c, "c")? + ccs(c)? == j {
                        lf = Some(c.clone());
                        break;
                    }
                }
                let lf = match lf {
                    Some(x) => x,
                    None => continue,
                };
                let x = self.cell_md(&lf)?;
                let tx = sub_br(&x, " ");
                let tx = strip(&tx).to_string();
                if tx.is_empty() || nchars(&tx) > 30 || tx.contains("<table") || tx.contains("<figure") {
                    continue;
                }
                let w = lf.get("w");
                if !w.as_ref().map_or(false, |v| v.truthy()) {
                    continue;
                }
                let wv = num(&w.unwrap())?;
                let ew = match e.get("w") {
                    None => 0.0,
                    Some(v) => num(&v)?,
                };
                if ew < 0.5 * wv {
                    continue;
                }
                let lfc = req_i(&lf, "c")?;
                let mut ll: Option<V> = None;
                for c in row {
                    if req_i(c, "c")? + ccs(c)? == lfc {
                        ll = Some(c.clone());
                        break;
                    }
                }
                if let Some(l0) = ll {
                    let ok = self.blank_cell(&l0)? && keep.contains(&req_i(&l0, "c")?);
                    if !ok {
                        continue;
                    }
                }
                good += 1;
            }
            if good * 2 >= st.len() {
                keep.insert(j);
            }
        }
        Ok(keep)
    }
    fn hwp_squeeze(&mut self, rr0: Vec<Vec<V>>, do_rows: bool, do_cols: bool, fill: bool) -> R<Vec<Vec<V>>> {
        let mut rr: Vec<Vec<V>> = rr0.iter().map(|row| row.iter().map(|c| c.copy()).collect()).collect();
        if do_rows {
            let mut i = rr.len() as i64 - 2;
            while i >= 1 {
                let iu = i as usize;
                let row = rr[iu].clone();
                let mut ok = !row.is_empty();
                if ok {
                    for c in &row {
                        if !(crs(c)? == 1 && self.blank_cell(c)?) {
                            ok = false;
                            break;
                        }
                    }
                }
                if ok {
                    let mut any = false;
                    'a: for k in 0..iu {
                        for c in &rr[k] {
                            if k as i64 + crs(c)? > i {
                                any = true;
                                break 'a;
                            }
                        }
                    }
                    if any {
                        for k in 0..iu {
                            for c in &rr[k] {
                                if k as i64 + crs(c)? > i {
                                    c.set("rs", V::Int(crs(c)? - 1));
                                }
                            }
                        }
                        rr.remove(iu);
                    }
                }
                i -= 1;
            }
        }
        if do_cols {
            let mut ncol = 0;
            for row in &rr {
                for c in row {
                    ncol = ncol.max(req_i(c, "c")? + ccs(c)?);
                }
            }
            let fk = if fill { self.fill_keep(&rr)? } else { Default::default() };
            let mut j = ncol - 1;
            while j >= 0 && ncol > 2 {
                if fk.contains(&j) {
                    j -= 1;
                    continue;
                }
                let mut start: Vec<V> = vec![];
                for row in &rr {
                    for c in row {
                        if req_i(c, "c")? == j && ccs(c)? == 1 {
                            start.push(c.clone());
                        }
                    }
                }
                let mut all_e = !start.is_empty();
                if all_e {
                    for c in &start {
                        if !self.blank_cell(c)? {
                            all_e = false;
                            break;
                        }
                    }
                }
                let mut narrow = true;
                if all_e && !start.is_empty() {
                    let mut sum = 0i64;
                    for c in &start {
                        narrow &= matches!(c.get("w"), Some(V::Int(w)) if 0 < w && w < 1000);
                        sum += gint(c, "rs", 1)?;
                    }
                    narrow &= sum >= 2.max(rr.len() as i64 / 3);
                }
                if all_e && !start.is_empty() && (start.len() >= 2.max(rr.len() / 3) || narrow) {
                    let mut new: Vec<Vec<V>> = vec![];
                    for row in &rr {
                        let mut nr: Vec<V> = vec![];
                        for c in row {
                            let cc = req_i(c, "c")?;
                            let cs_ = ccs(c)?;
                            if cc == j && cs_ == 1 {
                                continue;
                            }
                            if cc <= j && j < cc + cs_ {
                                c.set("cs", V::Int(cs_ - 1));
                            } else if cc > j {
                                c.set("c", V::Int(cc - 1));
                            }
                            nr.push(c.clone());
                        }
                        new.push(nr);
                    }
                    if new.iter().all(|r| !r.is_empty()) {
                        rr = new;
                        ncol -= 1;
                    }
                }
                j -= 1;
            }
        }
        Ok(rr)
    }

    pub fn table_md(&mut self, t0: &V) -> R<String> {
        let f = &self.cx.fl;
        let keepcols = gtruthy(t0, "_keepcols");
        let rows0 = match t0.get("rows") {
            Some(v) => v,
            None => bail!("no-rows"),
        };
        let rows = canon_rows(&rows0, keepcols)?;
        let t = t0.with(vec![("rows", rows)]);
        let mut rows_v: Vec<Vec<V>> = rows_of(&t)?;
        let mut t = t;
        let sr1: i64 = match t.get("_srcrows") {
            None | Some(V::None) => rows_v.len() as i64,
            Some(V::Int(i)) => i,
            _ => bail!("srcrows"),
        };
        if f.edgeblank && self.fmt_in(&["hwp", "hwpx"]) {
            let mut rr = rows_v.clone();
            while rr.len() > 1 && self.blank_row(&rr[0])? {
                rr.remove(0);
            }
            let mut kt = 0usize;
            let mut tl: Vec<Vec<V>> = vec![];
            if f.hwkeeptail && self.fmt_is("hwp") && self.nest == 0 {
                while kt + 1 < rr.len() && self.blank_row(&rr[rr.len() - 1 - kt])? {
                    kt += 1;
                }
                if kt > 0 {
                    tl = rr.split_off(rr.len() - kt);
                }
            }
            loop {
                if !(rr.len() > 1 && self.blank_row(&rr[rr.len() - 1])? && kt == 0) {
                    break;
                }
                let n = rr.len();
                let mut cov = false;
                for (i, row) in rr[..n - 1].iter().enumerate() {
                    for c in row {
                        if crs(c)? > (n - 1 - i) as i64 {
                            cov = true;
                        }
                    }
                }
                if cov {
                    break;
                }
                rr.pop();
            }
            if f.hwpemptyrow && rr.len() > 1 {
                let mut cov: std::collections::BTreeSet<usize> = Default::default();
                for (i, row) in rr.iter().enumerate() {
                    for c in row {
                        let rs = crs(c)?;
                        let mut k = i + 1;
                        while (k as i64) < i as i64 + rs {
                            cov.insert(k);
                            k += 1;
                        }
                    }
                }
                if (f.hwpsplit || f.hwpsplit2) && self.nest == 0 {
                    let mut ncol = 1;
                    let mut first = true;
                    for row in &rr {
                        for c in row {
                            let v = req_i(c, "c")? + ccs(c)?;
                            if first {
                                ncol = v;
                                first = false;
                            } else {
                                ncol = ncol.max(v);
                            }
                        }
                    }
                    let mut cuts: Vec<usize> = vec![];
                    for (i, row) in rr.iter().enumerate() {
                        if 0 < i && i < rr.len() - 1 && !cov.contains(&i) && self.blank_row(row)? && (f.hwpsplit2 || (row.len() == 1 && ccs(&row[0])? >= ncol)) {
                            cuts.push(i);
                        }
                    }
                    if !cuts.is_empty() && self.fmt_is("hwpx") && f.hwxsplitedge {
                        let mut nc = vec![];
                        for &i in &cuts {
                            let full0 = i == 1 && self.full_row(&rr[0])?;
                            let full1 = i == rr.len() - 2 && self.full_row(&rr[rr.len() - 1])?;
                            if !(full0 || full1) {
                                nc.push(i);
                            }
                        }
                        cuts = nc;
                    }
                    if !cuts.is_empty() {
                        let mut parts: Vec<Vec<Vec<V>>> = vec![];
                        let mut a = 0usize;
                        let mut ends = cuts.clone();
                        ends.push(rr.len());
                        for i in ends {
                            let seg: Vec<Vec<V>> = rr[a..i].to_vec();
                            if !seg.is_empty() {
                                parts.push(seg);
                            }
                            a = i + 1;
                        }
                        if parts.len() >= 3 && parts.iter().filter(|x| x.len() == 1).count() * 2 > parts.len() {
                            parts.clear();
                        }
                        if parts.len() >= 2 {
                            let mut outs = vec![];
                            for pt in parts {
                                let tt = t.with(vec![("rows", rows_to_v(&pt))]);
                                outs.push(self.table_md(&tt)?);
                            }
                            return Ok(outs.join("\n\n"));
                        }
                    }
                }
                let mut keep: Vec<Vec<V>> = vec![];
                for (i, row) in rr.iter().enumerate() {
                    if cov.contains(&i) || !self.blank_row(row)? {
                        keep.push(row.clone());
                    }
                }
                if !keep.is_empty() {
                    rr = keep;
                }
            }
            if kt > 0 {
                rr.extend(tl);
            }
            if (f.hwpcovrow || f.hwpemptycol) && rr.len() > 1 {
                let kg = f.hwkeepgrid;
                let mut kgc = false;
                if kg {
                    let mut tot = 0usize;
                    let mut filled = 0usize;
                    for row in &rr {
                        for c in row {
                            tot += 1;
                            if !self.blank_cell(c)? {
                                filled += 1;
                            }
                        }
                    }
                    kgc = tot > 0 && 4 * filled <= tot;
                }
                let do_rows = f.hwpcovrow && !(kg && kgc);
                let do_cols = f.hwpemptycol && !gtruthy(&t, "_slv") && !f.r153bnosq && !kgc;
                let fill = f.hwxkeepecol && self.fmt_is("hwpx");
                rr = self.hwp_squeeze(rr, do_rows, do_cols, fill)?;
            }
            t.set("rows", rows_to_v(&rr));
            rows_v = rr.clone();
            if f.hwunwrap && self.nest == 0 && !gtruthy(&t, "caption") && {
                let mut ok = true;
                for row in &rr {
                    if !(row.len() == 1 && req_i(&row[0], "c")? == 0 && crs(&row[0])? == 1) {
                        ok = false;
                        break;
                    }
                }
                ok
            } {
                let mut tx: Vec<String> = vec![];
                for row in &rr {
                    tx.push(self.cell_md(&row[0])?);
                }
                if !tx.iter().any(|x| x.contains("<table") || x.contains("<figure")) && tx.iter().any(|x| !strip(x).is_empty()) {
                    let o: Vec<String> = tx.iter().filter(|x| !strip(x).is_empty()).map(|x| strip(&sub_br(x, "\n")).to_string()).collect();
                    return Ok(o.join("\n\n"));
                }
                if f.hwunwrapnest && self.fmt_is("hwp") && tx.iter().any(|x| x.contains("<table")) && !tx.iter().any(|x| x.contains("<figure")) {
                    let mut kids: Vec<V> = vec![];
                    for row in &rr {
                        for k in kids_of(&row[0])? {
                            let kt = gt(&k)?;
                            let drop = &*kt == "p" && (strip(&gstr(&k, "text", "")?).is_empty() || is_role(&role_or_none(&k), &["header", "footer", "comment"]));
                            if !drop {
                                kids.push(k);
                            }
                        }
                    }
                    let mut np: Vec<V> = vec![];
                    let mut all_pt = true;
                    for k in &kids {
                        let kt = gt(k)?;
                        if &*kt == "p" {
                            np.push(k.clone());
                        } else if &*kt != "table" {
                            all_pt = false;
                        }
                    }
                    let mut tot = 0usize;
                    for k in &np {
                        tot += nchars(&gstr(k, "text", "")?);
                    }
                    if all_pt && np.len() >= 4 && tot >= 200 {
                        let mut o: Vec<String> = vec![];
                        for k in &kids {
                            if &*gt(k)? == "p" {
                                let tx = gstr(k, "text", "")?;
                                o.push(self.md_inline(&tx, k.get("links"))?);
                            } else {
                                o.push(self.table_md(k)?);
                            }
                        }
                        let o: Vec<String> = o.into_iter().filter(|x| !strip(x).is_empty()).collect();
                        return Ok(o.join("\n\n"));
                    }
                }
            }
        }
        let mut lead_note = String::new();
        if f.hwformnote && self.fmt_in(&["hwp", "hwpx"]) && self.nest == 0 && !gtruthy(&t, "caption") && rows_v.len() >= 2 {
            let rr = rows_v.clone();
            let mut notes: Vec<String> = vec![];
            while rr.len() - notes.len() >= 2 && notes.len() < 3 {
                let row = &rr[notes.len()];
                let mut any_rs = false;
                for c in row {
                    if crs(c)? != 1 {
                        any_rs = true;
                    }
                }
                if any_rs {
                    break;
                }
                let mut tx: Vec<String> = vec![];
                for c in row {
                    tx.push(self.cell_md(c)?);
                }
                let ne: Vec<&String> = tx.iter().filter(|x| !strip(x).is_empty()).collect();
                if ne.is_empty() || ne.iter().any(|x| x.contains("<table") || x.contains("<figure")) {
                    break;
                }
                let mut allm = true;
                for x in &ne {
                    let y = sub_br(x, " ");
                    if !form_note(&y) {
                        allm = false;
                        break;
                    }
                }
                if !allm {
                    break;
                }
                notes.push(ne.iter().map(|x| strip(&sub_br(x, " ")).to_string()).collect::<Vec<_>>().join(" "));
            }
            if !notes.is_empty() {
                rows_v = rr[notes.len()..].to_vec();
                t = t.with(vec![("rows", rows_to_v(&rows_v))]);
                lead_note = notes.join("\n\n") + "\n\n";
            }
        }
        let mut cap = String::new();
        if f.capfold && self.fmt_is("pptx") && rows_v.len() >= 2 && rows_v[0].len() == 1 {
            let c0 = rows_v[0][0].clone();
            let tx = self.cell_md(&c0)?;
            let tx = strip(&tx).to_string();
            if ccs(&c0)? >= 2 && crs(&c0)? == 1 && !tx.contains("<br>") {
                if has_exotic(&tx) {
                    bail!("ci-exotic");
                }
                if table_caption(&tx) {
                    cap = tx + "\n\n";
                    rows_v = rows_v[1..].to_vec();
                    t = t.with(vec![("rows", rows_to_v(&rows_v))]);
                }
            }
        }
        let tform = self.cx.tform;
        if tform && matches!(t.get("kind"), Some(V::Str(ref k)) if &**k == "sheet") {
            let st = self.sheet_table(&t, &rows_v, sr1)?;
            return Ok(if lead_note.is_empty() && cap.is_empty() { st } else { format!("{}{}{}", lead_note, cap, st) });
        }
        let compact = (self.fmt_in(&["ppt", "pptx"]) && f.ragcompact)
            || (self.fmt_in(&["hwp", "hwpx"]) && f.hwcompact)
            || (self.fmt_is("pdf") && f.pdfcompact)
            || (self.fmt_in(&["csv", "tsv"]) && f.csvcompact)
            || (self.fmt_is("odp") && f.odpcompact)
            || (self.fmt_is("rtf") && f.rtfcompact)
            || (self.fmt_in(&["xls", "xlsx", "ods"]) && f.xlscompact)
            || (self.fmt_is("docx") && f.dxrowline);
        let field = gtruthy(&t, "_field") && f.fieldrowgrid;
        let ruled_list = gtruthy(&t, "ruled") && rows_v.len() == 1 && rows_v[0].iter().any(|c| kids_of(c).map_or(false, |ks| ks.iter().any(|k| gtruthy(k, "list"))));
        if f.onerowtext && rows_v.len() == 1 && self.nest == 0 && !gtruthy(&t, "caption") && sr1 <= 1 && !field && !ruled_list {
            let o1 = self.onerow_text(&rows_v[0].clone())?;
            if !o1.is_empty() {
                return Ok(format!("{}{}{}", lead_note, cap, o1));
            }
        }
        let mut out: Vec<String> = vec!["<table>".to_string()];
        if compact {
            for row in &rows_v {
                let mut cs_s = String::new();
                for c in row {
                    let tag = if gtruthy(c, "header") { "th" } else { "td" };
                    let mut attrs = String::new();
                    if crs(c)? > 1 {
                        attrs += &format!(" rowspan=\"{}\"", crs(c)?);
                    }
                    if ccs(c)? > 1 {
                        attrs += &format!(" colspan=\"{}\"", ccs(c)?);
                    }
                    cs_s += &format!("<{}{}>{}</{}>", tag, attrs, self.cell_md(c)?, tag);
                }
                out.push(format!("<tr>{}</tr>", cs_s));
            }
        } else {
            for row in &rows_v {
                out.push("  <tr>".to_string());
                for c in row {
                    let tag = if gtruthy(c, "header") { "th" } else { "td" };
                    let mut attrs = String::new();
                    if crs(c)? > 1 {
                        attrs += &format!(" rowspan=\"{}\"", crs(c)?);
                    }
                    if ccs(c)? > 1 {
                        attrs += &format!(" colspan=\"{}\"", ccs(c)?);
                    }
                    out.push(format!("    <{}{}>{}</{}>", tag, attrs, self.cell_md(c)?, tag));
                }
                out.push("  </tr>".to_string());
            }
        }
        out.push("</table>".to_string());
        let body = out.join("\n");
        let body = if tform && !compact { super::sheet::tight(&body) } else { body };
        Ok(format!("{}{}{}", lead_note, cap, body))
    }
    fn sheet_table(&mut self, t: &V, rows: &[Vec<V>], srcrows: i64) -> R<String> {
        if rows.len() == 1 && self.cx.fl.onerowtext && self.nest == 0 && srcrows <= 1 {
            let x = self.onerow_text(&rows[0].clone())?;
            if !x.is_empty() {
                return Ok(x);
            }
        }
        if rows.is_empty() {
            bail!("sheet-norows");
        }
        let (mut heads, mut texts, mut span) = (Vec::with_capacity(rows.len()), Vec::with_capacity(rows.len()), false);
        for row in rows {
            let mut tx = Vec::with_capacity(row.len());
            for c in row {
                tx.push(self.cell_md(c)?.to_string());
            }
            texts.push(tx);
            let mut head = false;
            for c in row {
                if crs(c)? > 1 || ccs(c)? > 1 {
                    span = true;
                }
                if gtruthy(c, "header") {
                    head = true;
                }
            }
            heads.push(if head { Some(row.iter().map(|c| gtruthy(c, "header")).collect::<Vec<bool>>()) } else { None });
        }
        let html = |texts: &[Vec<String>]| -> R<String> {
            let mut out = String::from("<table>");
            for ((row, h), x) in rows.iter().zip(&heads).zip(texts) {
                out.push_str("\n<tr>");
                let mut spanned = false;
                if span {
                    for c in row {
                        if crs(c)? > 1 || ccs(c)? > 1 {
                            spanned = true;
                        }
                    }
                }
                if spanned || h.is_some() {
                    for (c, v) in row.iter().zip(x) {
                        let g = if gtruthy(c, "header") { "th" } else { "td" };
                        out.push('<');
                        out.push_str(g);
                        if spanned {
                            if crs(c)? > 1 {
                                out.push_str(&format!(" rowspan=\"{}\"", crs(c)?));
                            }
                            if ccs(c)? > 1 {
                                out.push_str(&format!(" colspan=\"{}\"", ccs(c)?));
                            }
                        }
                        out.push('>');
                        out.push_str(v);
                        out.push_str("</");
                        out.push_str(g);
                        out.push('>');
                    }
                } else {
                    out.push_str("<td>");
                    out.push_str(&x.join("</td><td>"));
                    out.push_str("</td>");
                }
                out.push_str("</tr>");
            }
            out.push_str("\n</table>");
            Ok(out)
        };
        let cap = t.get("cap_id").map_or(false, |v| !v.is_none());
        let lim = super::sheet::CAPTION_LIMIT;
        if span || cap && (rows.len() > lim || texts.iter().map(|x| x.iter().map(|c| c.chars().count()).sum::<usize>() + 3 * x.len()).sum::<usize>() > lim + 200) {
            return html(&texts);
        }
        match super::sheet::pipe_rows(&heads, &texts)? {
            Some(p) if !(cap && p.chars().count() > lim) => {
                let h = html(&texts)?;
                super::sheet::PIPES.with(|v| v.borrow_mut().push((p.clone(), h)));
                Ok(p)
            }
            _ => html(&texts),
        }
    }
    fn blank_row(&mut self, row: &[V]) -> R<bool> {
        for c in row {
            if !(crs(c)? == 1 && self.blank_cell(c)?) {
                return Ok(false);
            }
        }
        Ok(true)
    }
    fn full_row(&mut self, row: &[V]) -> R<bool> {
        if row.len() < 2 {
            return Ok(false);
        }
        for c in row {
            if self.blank_cell(c)? {
                return Ok(false);
            }
        }
        Ok(true)
    }

    pub fn figure_md(&mut self, b: &V) -> R<String> {
        let f = &self.cx.fl;
        let kind = gstr(b, "kind", "image")?;
        let src_s = |b: &V| -> R<Option<String>> {
            match b.get("src") {
                Some(v) if v.truthy() => match v {
                    V::Str(x) => Ok(Some(esc(&x).replace('"', "&quot;"))),
                    _ => bail!("src"),
                },
                _ => Ok(None),
            }
        };
        if (self.fmt_in(&["ppt", "pptx"]) && f.ragfig) || (self.fmt_in(&["hwp", "hwpx"]) && f.hwfig) || (self.fmt_is("odp") && f.odpfig) {
            let fs = if f.figstd {
                match src_s(b)? {
                    Some(x) => format!(" data-src=\"{}\"", x),
                    None => String::new(),
                }
            } else {
                String::new()
            };
            let fs = if gtruthy(b, "minor") { fs + " data-minor=\"1\"" } else { fs };
            let alt = if f.ragkeepalt { esc(&gstr_n(b, "alt", "")?).replace('\n', " ") } else { String::new() };
            let mut s = format!("<figure data-kind=\"{}\"{}>{}</figure>", if f.ragkeepkind { &*kind } else { "image" }, fs, alt);
            let data = b.get("data");
            let has_data = data.as_ref().map_or(false, |v| v.truthy());
            if &*kind == "chart" && f.ragnochart {
                return if has_data { self.table_md(&data.unwrap()) } else { Ok(String::new()) };
            }
            if has_data && f.ragnofig {
                return self.table_md(&data.unwrap());
            }
            if has_data && !(f.ragchart && gtruthy(b, "_dupvis")) && !(f.ragchartnodata && &*kind == "chart") {
                s += "\n\n";
                s += &self.table_md(&data.unwrap())?;
            }
            return Ok(s);
        }
        let mut attrs = format!(" data-kind=\"{}\"", kind);
        let page = gint(b, "page", 1)?;
        let bb = b.get("bbox");
        let ps = self.cx.page_size.get(&page).copied();
        if let (Some(bbv), Some((w, h))) = (&bb, ps) {
            if bbv.truthy() {
                let it = seq_items(bbv)?;
                if it.len() < 4 {
                    bail!("bbox");
                }
                let (b0, b1, b2, b3) = (num(&it[0])?, num(&it[1])?, num(&it[2])?, num(&it[3])?);
                if w == 0.0 || h == 0.0 {
                    bail!("zero-page");
                }
                let mx0 = |x: f64| if x > 0.0 { x } else { 0.0 };
                let mn1 = |x: f64| if x < 1.0 { x } else { 1.0 };
                attrs += &format!(" data-bbox=\"{:.3},{:.3},{:.3},{:.3}\"", mx0(b0 / w), mx0((h - b3) / h), mn1(b2 / w), mn1((h - b1) / h));
            }
        }
        if let Some(x) = src_s(b)? {
            attrs += &format!(" data-src=\"{}\"", x);
        }
        if gtruthy(b, "minor") {
            attrs += " data-minor=\"1\"";
        }
        let mut s = format!("<figure{}>{}</figure>", attrs, esc(&gstr_n(b, "alt", "")?).replace('\n', " "));
        if let Some(dv) = b.get("data") {
            if dv.truthy() {
                s += "\n\n";
                s += &self.table_md(&dv)?;
            }
        }
        Ok(s)
    }
    pub fn eq_md(&mut self, b: &V, inline: bool) -> R<String> {
        let pick = |k: &str| -> R<Option<S>> {
            match b.get(k) {
                Some(V::Str(x)) if !x.is_empty() => Ok(Some(x)),
                None | Some(V::None) => Ok(None),
                Some(V::Str(_)) => Ok(None),
                _ => bail!("eq-type"),
            }
        };
        let x = match pick("latex")? {
            Some(x) => x,
            None => pick("script")?.unwrap_or_else(|| Rc::from("")),
        };
        let x = strip(&x);
        if x.is_empty() {
            return Ok(String::new());
        }
        let disp = match b.get("display") {
            None => true,
            Some(v) => v.truthy(),
        };
        if inline || !disp {
            return Ok(format!("${}$", x));
        }
        Ok(format!("$$\n{}\n$$", x))
    }

    fn list_md(&mut self, items0: &[V]) -> R<String> {
        let f = &self.cx.fl;
        let mut items: Vec<V> = items0.to_vec();
        let mut letter_run = 0usize;
        for it in &items {
            let li = it.get("list").ok_or_else(|| Bail("no-list".into()))?;
            if gtruthy(&li, "ordered") && letter_item(&gstr(it, "text", "")?) {
                letter_run += 1;
            }
        }
        let letter_run = letter_run >= 2;
        if f.lbsplit {
            let glb_on = f.lbsplit2;
            let lbl3_on = f.lbsplit3;
            let own_on = f.lbsplit4;
            let mut nit: Vec<V> = vec![];
            for it in &items {
                let tx = gstr(it, "text", "")?;
                let listing = it.get("fence").map_or(false, |v| !v.is_none()) || gtruthy(it, "pre") || tx.contains("```");
                let mut parts: Vec<String> = if tx.contains('\n') { lbm_split(&tx, glb_on, lbl3_on, own_on && !listing) } else { vec![tx.to_string()] };
                if parts.len() > 1 {
                    let mut mg: Vec<String> = vec![parts[0].clone()];
                    for p in &parts[1..] {
                        let mut circ = circ_lead(p);
                        if own_on && own_lead(p.trim_start_matches(is_space)) {
                            circ = true;
                        }
                        if glb_on && glb_lead(p) {
                            circ = true;
                        }
                        if lbl3_on && label_colon_lead(p) && label_colon_lead(strip_bullet_ws(&mg[0])) {
                            circ = true;
                        }
                        let paren = paren_lead(&mg[0]);
                        let last_conn = {
                            let l = mg.last().unwrap();
                            let t = l.trim_end_matches(is_space);
                            matches!(t.chars().last(), Some('\u{2192}') | Some('\u{21d2}') | Some('~') | Some(','))
                        };
                        if (circ || paren) && !last_conn {
                            mg.push(p.clone());
                        } else {
                            let l = mg.last_mut().unwrap();
                            *l = format!("{} {}", l, strip(p));
                        }
                    }
                    parts = mg;
                }
                if parts.len() > 1 && parts.iter().all(|p| !strip(p).is_empty()) {
                    for (k, p) in parts.iter().enumerate() {
                        let dd = it.copy();
                        dd.set("text", vs(strip(p)));
                        if k > 0 {
                            let li = it.get("list").unwrap();
                            let nl = li.with(vec![("ordered", V::Bool(false)), ("marker", vs("-"))]);
                            dd.set("list", nl.clone());
                            if glb_on {
                                let dt = gstr(&dd, "text", "")?;
                                if glb_one(&dt) {
                                    let c0 = dt.chars().next().unwrap();
                                    if c0 == '\u{261e}' || c0 == '\u{21b3}' {
                                        nl.set("level", V::Int(gint(&li, "level", 0)? + 1));
                                    }
                                    let rest = lstrip_ws(&dt[c0.len_utf8()..]);
                                    let nt = if rest.is_empty() { dt.to_string() } else { rest.to_string() };
                                    dd.set("text", vs(&nt));
                                }
                            }
                        }
                        if k > 0 && own_on && own_lead(p.trim_start_matches(is_space)) {
                            let li = it.get("list").unwrap();
                            if p.starts_with(is_space) {
                                dd.get("list").unwrap().set("level", V::Int(gint(&li, "level", 0)? + 1));
                            }
                            let dt = gstr(&dd, "text", "")?;
                            let c0 = dt.chars().next().unwrap_or(' ');
                            let nt = if LB_BULLETS.contains(c0) { lstrip_ws(&dt[c0.len_utf8().min(dt.len())..]).to_string() } else { format!("\u{2022} {}", dt) };
                            dd.set("text", vs(&nt));
                        }
                        nit.push(dd);
                    }
                } else if parts.len() > 1 {
                    let j: Vec<&str> = parts.iter().map(|x| strip(x)).collect();
                    nit.push(it.with(vec![("text", vs(&j.join(" ")))]));
                } else {
                    nit.push(it.clone());
                }
            }
            items = nit;
        }
        let mut dotoff: Option<i64> = None;
        let mut dlb = false;
        if f.dldotlist && self.dot_list {
            if self.fmt_is("doc") {
                let mut any1 = false;
                for x in &items {
                    if dotted(Some(&gstr(x, "text", "")?)).is_some() {
                        any1 = true;
                        break;
                    }
                }
                if any1 {
                    for x in &items {
                        let li = x.get("list").ok_or_else(|| Bail("no-list".into()))?;
                        if gtruthy(&li, "explicit") && gtruthy(&li, "ordered") {
                            let m = marker_strip(&li)?;
                            let tx = gstr(x, "text", "")?;
                            if full_d13(&m) && d13_ws_nonws(&tx) && dotted(Some(&tx)).is_none() {
                                dlb = true;
                                break;
                            }
                        }
                    }
                }
            }
        }
        let dd_all: Vec<Option<i64>> = if self.dot_list {
            let mut v = vec![];
            for x in &items {
                v.push(dotted(Some(&gstr(x, "text", "")?)));
            }
            v
        } else {
            vec![]
        };
        let mut md: Vec<String> = vec![];
        let nlow_o = items.iter().filter(|x| x.get("list").map_or(false, |l| matches!(l.get("marker"), Some(V::Str(ref m)) if &**m == "o"))).count();
        let (mut seen, mut lp): (usize, Option<i64>) = (0, None);
        let hw = self.fmt_in(&["rtf", "odt", "hwp", "hwpx"]);
        for (itx, it) in items.iter().enumerate() {
            let li = it.get("list").ok_or_else(|| Bail("no-list".into()))?;
            note_item(&mut self.lh, &md, seen, lp);
            seen = md.len();
            lp = if gtruthy(&li, "explicit") { Some(gint(&li, "level", 0)?) } else { None };
            let lvl = gint(&li, "level", 0)?;
            let ind = "  ".repeat(lvl.max(0) as usize);
            let tx0 = gstr(it, "text", "")?;
            let mut txt = self.md_inline(&tx0, it.get("links"))?.replace('\n', " ");
            txt = self.lit_lt(txt);
            if gtruthy(&li, "cont") {
                md.push(String::new());
                match it.get("fence") {
                    Some(V::None) | None => md.push(format!("{}   {}", ind, strip(&txt))),
                    Some(lang) => {
                        let lang = match &lang {
                            V::Str(x) => x.to_string(),
                            _ => bail!("fence-type"),
                        };
                        let lines: Vec<String> = fenced(&tx0, &lang).iter().map(|l| format!("{}   {}", ind, l).trim_end_matches(is_space).to_string()).collect();
                        md.push(lines.join("\n"));
                    }
                }
                continue;
            }
            if !gtruthy(&li, "ordered") {
                if !(gtruthy(&li, "explicit") && self.own_sign(&txt)?) {
                    txt = strip_bullet(&txt).to_string();
                }
                if f.puabu && self.fmt_in(&["docx", "odt", "rtf", "pptx"]) {
                    txt = strip_pua_lead(&txt).to_string();
                }
                let marker: Option<S> = match li.get("marker") {
                    None | Some(V::None) => None,
                    Some(V::Str(m)) => Some(m),
                    Some(v) if !v.truthy() => None,
                    _ => bail!("marker-type"),
                };
                if let Some(m) = &marker {
                    if !m.is_empty() && "\u{25b3}\u{ffed}\u{22c4}\u{25fe}".contains(&**m) && f.glyphbu {
                        txt = strip_marker(&txt, m).to_string();
                    }
                    if !m.is_empty() && "\u{2192}\u{261e}\u{21b3}".contains(&**m) && f.arrowbu {
                        txt = strip_marker(&txt, m).to_string();
                    }
                    if &**m == "o" && f.obullet {
                        txt = obullet_strip(&txt, nlow_o >= 2);
                    }
                }
                md.push(format!("{}- {}", ind, txt));
            } else if dlb && gtruthy(&li, "explicit") && gtruthy(&li, "ordered") && full_d13(&marker_strip(&li)?) && d13_ws_nonws(&txt) && dotted(Some(&txt)).is_none() {
                md.push(format!("{}- {}", ind, strip(&txt)));
            } else if letter_run && letter_item(&txt) && self.cx.lettered {
                let mut ind = ind;
                if gtruthy(&li, "explicit") && hw && self.cx.fl.lbexpl2 {
                    ind = let_indent(&self.lh, !md.is_empty() || self.lnear, &txt, lvl, itx, &items)?;
                }
                md.push(format!("{}- {}", ind, txt));
            } else if gtruthy(&li, "explicit") && letter_item(&txt) && self.cx.fl.lbexpl && self.fmt_in(&["docx", "doc"]) {
                md.push(format!("{}- {}", ind, txt));
            } else if gtruthy(&li, "explicit") && letter_item(&txt) && self.cx.fl.lbexpl2 && hw && !gtruthy(it, "_notitem") {
                md.push(format!("{}- {}", let_indent(&self.lh, !md.is_empty() || self.lnear, &txt, lvl, itx, &items)?, txt));
            } else if self.dot_list && dotted(Some(&txt)).is_some() {
                let prev: i64 = match md.last() {
                    Some(l) => (ind_len(l) / 2) as i64,
                    None => -1,
                };
                let mut dd = dd_all.clone();
                if dd.iter().all(|d| d.is_none()) {
                    dd[itx] = dotted(Some(&txt));
                }
                let dmin = dd.iter().flatten().min().copied().unwrap();
                let mut base = i64::MAX;
                for (x, d) in items.iter().zip(dd.iter()) {
                    if d.is_some() {
                        let l = x.get("list").ok_or_else(|| Bail("no-list".into()))?;
                        base = base.min(gint(&l, "level", 0)?.max(0));
                    }
                }
                if dotoff.is_none() {
                    dotoff = Some(if dlb { 0 } else { (base - (prev + 1)).max(0) });
                    if !md.is_empty() && !dlb && hw && self.cx.fl.lbexpl2 {
                        let mine = dotted(Some(&txt)).unwrap();
                        let mut low = 99;
                        for (d, x, _) in self.lh.iter().rev().take(400) {
                            if *d < low && dotted(Some(x)) == Some(mine) {
                                dotoff = Some(base.min(base + mine - dmin - d));
                                break;
                            }
                            low = low.min(*d);
                        }
                    }
                }
                let lv = (base - dotoff.unwrap() + dotted(Some(&txt)).unwrap() - dmin).min(prev + 1);
                md.push(format!("{}- {}", "  ".repeat(lv.max(0) as usize), strip(&txt)));
            } else {
                md.push(format!("{}{}", ind, txt));
            }
        }
        note_item(&mut self.lh, &md, seen, lp);
        self.lnear = true;
        Ok(md.join("\n"))
    }

    fn list_run(&mut self, items: &[V]) -> R<String> {
        let (near, n) = (self.lnear, self.lh.len());
        let md = self.list_md(items)?;
        if near || !self.fmt_in(&["rtf", "odt", "hwp", "hwpx"]) || !self.cx.fl.listcode {
            return Ok(md);
        }
        let mut k = self.lh[n..].iter().map(|x| x.0).min().unwrap_or(0);
        if k < 2 || !md_item(&md) {
            return Ok(md);
        }
        let first = self.lh[n].clone();
        k = match let_before(&self.lh[..n], &first.1) {
            None => k - 1,
            Some(d) => k.min(first.0 - d),
        };
        if k <= 0 {
            return Ok(md);
        }
        for x in self.lh[n..].iter_mut() {
            x.0 -= k;
        }
        let pad = " ".repeat(2 * k as usize);
        Ok(md.split('\n').map(|l| l.strip_prefix(pad.as_str()).unwrap_or(l)).collect::<Vec<_>>().join("\n"))
    }

    fn own_sign(&self, text: &str) -> R<bool> {
        if !self.fmt_is("html") || std::env::var("ATPARSER_HCONV").map_or(false, |v| v.contains("-html_signword")) {
            return Ok(false);
        }
        let (p, fl) = if text.trim_start_matches(is_space).starts_with('#') {
            (r"\s{0,3}#{1,6}(?:\s(?=.{120}|.*\s#{1,6}(?:\s|$))|\s*$)", crate::structure::re::F_S)
        } else {
            (r"\s*(?:[-\u2013\u2014]{2}|[-\u2013\u2014](?=[a-z0-9])(?!.*[\u3040-\u9fff\uac00-\ud7a3])|\+(?=\d)|\*(?=[.*\w]))", 0)
        };
        let re = crate::structure::re::Regex::compile(p, fl).map_err(|e| Bail(format!("sign re {}", e)))?;
        let ch: Vec<char> = text.chars().collect();
        Ok(re.exec(&ch, 0, crate::structure::re::Mode::Match, false).map_err(|_| Bail("sign re".into()))?.is_some())
    }

    fn quote_list(&self, run: &[V], md: String) -> R<String> {
        let qd = run.first().and_then(|x| x.get("quoted"));
        match qd {
            Some(q) if q.truthy() && self.cx.fl.quoteprefix => {
                let n = match q {
                    V::Int(i) => i,
                    _ => 1,
                };
                let qp = "> ".repeat(n.max(0) as usize);
                Ok(md.split('\n').map(|l| format!("{}{}", qp, l).trim_end_matches(is_space).to_string()).collect::<Vec<_>>().join("\n"))
            }
            _ => Ok(md),
        }
    }

    fn subhead_run(&self, blocks: &[V], i: usize, j: usize, sd_ok: bool) -> R<bool> {
        let f = &self.cx.fl;
        if !f.subhead || j - i < 2 {
            return Ok(false);
        }
        if f.slidedash && self.fmt_in(&["pptx", "ppt", "odp"]) && !matches!(blocks[i].get("page"), None | Some(V::Int(1))) {
            return Ok(false);
        }
        if f.sumdash && self.fmt_in(&["hwp", "hwpx"]) && !sd_ok {
            return Ok(false);
        }
        let mut k = i as i64 - 1;
        while k >= 0 {
            let bk = &blocks[k as usize];
            let t = gt(bk)?;
            if &*t == "break" || (&*t == "p" && role_opt(bk).map_or(false, |r| is_role(&r, &["header", "footer", "comment"]))) {
                k -= 1;
            } else {
                break;
            }
        }
        if k < 0 {
            return Ok(false);
        }
        let bk = &blocks[k as usize];
        if &*gt(bk)? != "p" || role_opt(bk).as_deref() != Some("heading") {
            return Ok(false);
        }
        match bk.get("level") {
            Some(V::Int(1)) => {}
            Some(V::Int(_)) | Some(V::None) | None => return Ok(false),
            _ => bail!("level-type"),
        }
        for it in &blocks[i..j] {
            let li = it.get("list").ok_or_else(|| Bail("no-list".into()))?;
            if gtruthy(&li, "ordered") || gint(&li, "level", 0)? != 0 || gtruthy(&li, "note") || !marker_dash(&li, false)? {
                return Ok(false);
            }
        }
        let last = if f.subheadall { j } else { j - 1 };
        for it in &blocks[i..last] {
            if subhead_sent(strip(&gstr(it, "text", "")?)) {
                return Ok(false);
            }
        }
        Ok(true)
    }
    fn subshort_n(&self, blocks: &[V], i: usize, j: usize, sd_ok: bool) -> R<usize> {
        let f = &self.cx.fl;
        if !f.subshort || !self.fmt_in(&["hwp", "hwpx"]) || (f.sumdash && !sd_ok) {
            return Ok(0);
        }
        let mut k = i as i64 - 1;
        while k >= 0 {
            let bk = &blocks[k as usize];
            let t = gt(bk)?;
            if &*t == "break" || (&*t == "p" && role_opt(bk).map_or(false, |r| is_role(&r, &["header", "footer", "comment"]))) {
                k -= 1;
            } else {
                break;
            }
        }
        let mut kb: Option<V> = if k >= 0 { Some(blocks[k as usize].clone()) } else { None };
        while let Some(b) = kb.clone() {
            if &*gt(&b)? != "box" {
                break;
            }
            let mut last = None;
            for x in kids_of(&b)? {
                if &*gt(&x)? != "break" {
                    last = Some(x);
                }
            }
            kb = last;
        }
        let kb = match kb {
            Some(x) => x,
            None => return Ok(0),
        };
        if &*gt(&kb)? != "p" || role_opt(&kb).as_deref() != Some("heading") {
            return Ok(0);
        }
        match kb.get("level") {
            Some(V::Int(1)) => {}
            Some(V::Int(_)) | Some(V::None) | None => return Ok(0),
            _ => bail!("level-type"),
        }
        let mut n = 0usize;
        for it in &blocks[i..j] {
            let li = it.get("list").ok_or_else(|| Bail("no-list".into()))?;
            let tx0 = gstr(it, "text", "")?;
            let tx = strip_bullet(strip(&tx0));
            if gtruthy(&li, "ordered") || gint(&li, "level", 0)? != 0 || gtruthy(&li, "note") || !marker_dash(&li, true)? || nchars(tx) > 60 || subhead_sent(tx) {
                break;
            }
            n += 1;
        }
        if n == 0 {
            return Ok(0);
        }
        if n < j - i {
            return Ok(n);
        }
        let mut m = j;
        while m < blocks.len() && &*gt(&blocks[m])? == "break" {
            m += 1;
        }
        if m < blocks.len() && &*gt(&blocks[m])? == "p" && role_opt(&blocks[m]).as_deref() == Some("heading") {
            return Ok(0);
        }
        Ok(n)
    }

    pub fn blocks_md(&mut self, blocks: &[V]) -> R<Vec<S>> {
        let f = &self.cx.fl;
        let mut out: Vec<S> = vec![];
        let mut i = 0usize;
        let mut caps: Vec<(V, usize)> = vec![];
        let mut qprev: Option<(usize, i64)> = None;
        let mut tgm: Vec<(usize, V)> = vec![];
        while i < blocks.len() {
            let b = &blocks[i];
            let t = gt(b)?;
            tgm.push((out.len(), b.clone()));
            if &*t == "p" && b.get("list").map_or(false, |v| v.truthy()) && &*role_of(b) == "paragraph" {
                let mut j = i;
                while j < blocks.len() && &*gt(&blocks[j])? == "p" && gtruthy(&blocks[j], "list") && &*role_of(&blocks[j]) == "paragraph" {
                    j += 1;
                }
                let mut run: Vec<V> = blocks[i..j].to_vec();
                if f.sumdash && self.fmt_in(&["hwp", "hwpx"]) {
                    let nsum = if self.subhead_run(blocks, i, j, true)? { if f.subheadall { j - i } else { j - i - 1 } } else { self.subshort_n(blocks, i, j, true)? };
                    if nsum > 0 {
                        let mut head: Vec<V> = run[..nsum].to_vec();
                        let mut m = j;
                        while m < blocks.len() && &*gt(&blocks[m])? == "break" {
                            m += 1;
                        }
                        let mut enc: Option<V> = None;
                        if nsum == j - i && m < blocks.len() && &*gt(&blocks[m])? == "p" && !gtruthy(&blocks[m], "list") {
                            let mt = gstr(&blocks[m], "text", "")?;
                            let ht = gstr(head.last().unwrap(), "text", "")?;
                            if dash_end(&mt) && !dash_lead(&mt) && !dash_end_only(&ht) {
                                enc = head.pop();
                            }
                        }
                        if !head.is_empty() {
                            let r = self.list_md(&head)?;
                            out.push(Rc::from(r));
                        }
                        if let Some(e) = enc {
                            let tx = self.md_inline(&gstr(&e, "text", "")?, e.get("links"))?.replace('\n', " ");
                            let tx = self.lit_lt(tx);
                            let tx = strip(&tx).to_string();
                            out.push(Rc::from(format!("\\- {}", strip_bullet(&tx))));
                        }
                        run = run[nsum..].to_vec();
                        let mut mn: Option<i64> = None;
                        for it in &run {
                            let l = gint(&it.get("list").ok_or_else(|| Bail("no-list".into()))?, "level", 0)?;
                            mn = Some(mn.map_or(l, |x| x.min(l)));
                        }
                        let mn = mn.unwrap_or(0);
                        if mn > 0 {
                            let mut nr = vec![];
                            for it in &run {
                                let li = it.get("list").unwrap();
                                let l = gint(&li, "level", 0)?;
                                nr.push(it.with(vec![("list", li.with(vec![("level", V::Int(l - mn))]))]));
                            }
                            run = nr;
                        }
                    }
                    if !run.is_empty() {
                        let md = self.list_run(&run)?;
                        let r: S = Rc::from(self.quote_list(&run, md)?);
                        out.push(r.clone());
                        self.last_list = Some(r);
                    }
                    i = j;
                    continue;
                }
                if self.subhead_run(blocks, i, j, false)? {
                    let allsub = f.subheadall;
                    let sel: Vec<V> = if allsub { run.clone() } else { run[..run.len() - 1].to_vec() };
                    for it in &sel {
                        let tx = self.md_inline(&gstr(it, "text", "")?, it.get("links"))?.replace('\n', " ");
                        let tx = self.lit_lt(tx);
                        let tx = strip(&tx).to_string();
                        let tx = strip_bullet(&tx).to_string();
                        let trail = if f.subheadtrail && !tx.ends_with('-') { " -" } else { "" };
                        out.push(Rc::from(format!("\\- {}{}", tx, trail)));
                    }
                    run = if allsub { vec![] } else { run[run.len() - 1..].to_vec() };
                } else {
                    let nsub = self.subshort_n(blocks, i, j, false)?;
                    if nsub > 0 {
                        let mut sl: Vec<String> = vec![];
                        for it in &run[..nsub] {
                            let tx = self.md_inline(&gstr(it, "text", "")?, it.get("links"))?.replace('\n', " ");
                            let tx = self.lit_lt(tx);
                            let tx = strip(&tx).to_string();
                            sl.push(format!("\\- {}", strip_bullet(&tx)));
                        }
                        out.push(Rc::from(sl.join("\n")));
                        run = run[nsub..].to_vec();
                    }
                }
                if !run.is_empty() {
                    let md = self.list_run(&run)?;
                    let r: S = Rc::from(self.quote_list(&run, md)?);
                    out.push(r.clone());
                    self.last_list = Some(r);
                }
                i = j;
                continue;
            }
            i += 1;
            if matches!(&*t, "table" | "figure" | "eq") {
                self.lnear = false;
            }
            match &*t {
                "p" => {
                    let role = role_of(b);
                    if is_role(&role, &["header", "footer", "comment"]) {
                        continue;
                    }
                    if !strip(&gstr_n(b, "text", "")?).is_empty() {
                        self.lnear = false;
                        if &*role == "heading" {
                            self.lh.clear();
                        }
                    }
                    if &*role == "paragraph" {
                        if let Some(lang) = b.get("fence").filter(|v| !v.is_none()) {
                            let lang = match &lang {
                                V::Str(x) => x.to_string(),
                                _ => bail!("fence-type"),
                            };
                            let qp = "> ".repeat(gint(b, "quoted", 0).unwrap_or(0).max(0) as usize);
                            let lines: Vec<String> = fenced(&gstr(b, "text", "")?, &lang).iter().map(|l| format!("{}{}", qp, l).trim_end_matches(is_space).to_string()).collect();
                            out.push(Rc::from(lines.join("\n")));
                            continue;
                        }
                    }
                    if gtruthy(b, "pre") && f.epubpre {
                        let tx = gstr(b, "text", "")?;
                        if self.fmt_is("epub") && !strip(&tx).is_empty() {
                            out.push(Rc::from(format!("```\n{}\n```", tx.trim_matches('\n'))));
                            continue;
                        }
                    }
                    let tx0 = gstr(b, "text", "")?;
                    let mut txt = self.md_inline(&tx0, b.get("links"))?;
                    if &*role != "heading" {
                        txt = self.lit_lt(txt);
                    }
                    if strip(&txt).is_empty() {
                        continue;
                    }
                    if &*role == "heading" {
                        if f.hlit {
                            txt = txt.replace("&lt;", "<").replace("&gt;", ">");
                        }
                        txt = self.bare_amp(txt);
                        let lv = match b.get("level") {
                            Some(V::Int(l)) => l,
                            _ => bail!("level"),
                        };
                        out.push(Rc::from(format!("{} {}", "#".repeat(lv.max(0) as usize), strip(&txt.replace('\n', " ")))));
                        if let Some(V::Str(m)) = b.get("ctx_mark").filter(|v| v.truthy()) {
                            out.push(Rc::from(format!("<!-- document: {} -->", m)));
                        }
                    } else if is_role(&role, &["footnote", "endnote"]) {
                        out.push(Rc::from(txt));
                    } else {
                        let mut txt = txt;
                        if gtruthy(b, "sharp") || esc_sharp(&txt) && (f.odtescsharp && self.fmt_is("odt") || self.own_sign(&txt)?) {
                            txt = format!("\\{}", lstrip_ws(&txt));
                        } else if gtruthy(b, "dashsub") && matches!(lstrip_ws(&txt).chars().next(), None | Some('-') | Some('\u{2013}') | Some('\u{2014}') | Some('+') | Some('*')) {
                            txt = format!("\\{}", lstrip_ws(&txt));
                        } else if list_mark(&txt) {
                            txt = self.join_wraps(&txt);
                        } else if self.dot_min.is_some()
                            && !gtruthy(b, "list")
                            && !(gtruthy(b, "_dem") && f.odtnodot && self.fmt_is("odt"))
                            && dotted(Some(&txt)).is_some()
                        {
                            let pl = match out.last() {
                                Some(o) => o.rsplit('\n').next().unwrap_or("").to_string(),
                                None => String::new(),
                            };
                            let prev: i64 = if lstrip_ws_sp(&pl).starts_with("- ") { (ind_len(&pl) / 2) as i64 } else { -1 };
                            let dm = self.dot_min.unwrap();
                            let mut lv = ((dotted(Some(&txt)).unwrap() - dm).max(0)).min(prev + 1);
                            if f.dotparent && (self.fmt_is("docx") || (self.fmt_is("doc") && f.dldotparent)) {
                                let tt = strip(&txt);
                                let n0: Option<String> = dotnum(tt).map(|_| tt.split('.').next().unwrap_or("").to_string());
                                let mo = num_item(&pl);
                                let mk = dash_num_item(&pl);
                                let mo_hit = match (&n0, &mo) {
                                    (Some(a), Some((_, n))) => a == n,
                                    _ => false,
                                };
                                if mo_hit {
                                    lv = lv.max((mo.as_ref().unwrap().0 / 2) as i64 + 1);
                                } else if let (Some(a), Some((il, n))) = (&n0, &mk) {
                                    if a == n {
                                        lv = lv.max((*il / 2) as i64);
                                    }
                                }
                            }
                            txt = format!("{}- {}", "  ".repeat(lv.max(0) as usize), strip(&txt));
                        }
                        if gtruthy(b, "quoted") && f.quoteprefix && !gtruthy(b, "list") {
                            let qd = match b.get("quoted") {
                                Some(V::Int(i)) => i,
                                _ => 1,
                            };
                            let qp = "> ".repeat(qd.max(0) as usize);
                            txt = txt.split('\n').map(|l| format!("{}{}", qp, l).trim_end_matches(is_space).to_string()).collect::<Vec<_>>().join("\n");
                            if let Some((at, d)) = qprev {
                                if !out.is_empty() && at == out.len() - 1 && d == qd {
                                    let n = out.len() - 1;
                                    out[n] = Rc::from(format!("{}\n{}\n{}", out[n], qp.trim_end_matches(is_space), txt));
                                    continue;
                                }
                            }
                            qprev = Some((out.len(), qd));
                        }
                        let before = match b.get("ctx_before") {
                            Some(V::Str(x)) if !x.is_empty() => Some(x),
                            _ => None,
                        };
                        if let Some(x) = &before {
                            if gtruthy(b, "ctx_glue") {
                                out.push(Rc::from(format!("<!-- document: {} -->\n{}", x, txt)));
                                continue;
                            }
                            out.push(Rc::from(format!("<!-- document: {} -->", x)));
                        }
                        if let Some(c) = b.get("cap_of").filter(|v| !v.is_none()) {
                            if !txt.contains('\n') && !list_mark(&txt) {
                                caps.push((c, out.len()));
                            }
                        }
                        out.push(Rc::from(txt));
                    }
                }
                "table" => {
                    let mut tm = self.table_md(b)?;
                    if let Some(cid) = b.get("cap_id").filter(|v| !v.is_none()) {
                        let key = cap_key(&cid)?;
                        let mut ks = vec![];
                        let mut rest = vec![];
                        for (n, q) in caps.drain(..) {
                            if cap_key(&n)? == key {
                                ks.push(q);
                            } else {
                                rest.push((n, q));
                            }
                        }
                        caps = rest;
                        let on = match self.cx.fmt.as_deref() {
                            Some("xlsx") => f.xlsxcaption,
                            Some("ods") => f.odscaption,
                            _ => f.xlscaption,
                        };
                        if !ks.is_empty() && tm.starts_with("<table>") && on {
                            let t_ = self.cx.tform;
                            let cap: String = ks.iter().map(|&q| &*out[q]).collect::<Vec<_>>().join(if t_ { " " } else { "<br>" });
                            tm = tm.replacen("<table>", &format!("<table>{}<caption>{}</caption>", if t_ { "" } else { "\n  " }, cap), 1);
                            for &q in ks.iter().rev() {
                                out.remove(q);
                                for c in caps.iter_mut() {
                                    if c.1 > q {
                                        c.1 -= 1;
                                    }
                                }
                            }
                        }
                    }
                    if let Some(V::Str(x)) = b.get("ctx_before").filter(|v| v.truthy()) {
                        out.push(Rc::from(format!("<!-- document: {} -->", x)));
                    }
                    if b.get("ctx_cap").map_or(false, |v| !v.is_none()) && !tm.starts_with("<table>") {
                        if let Some(h) = super::sheet::PIPES.with(|v| v.borrow().iter().rev().find(|e| e.0 == tm).map(|e| e.1.clone())) {
                            tm = h;
                        }
                    }
                    if let Some(V::Str(x)) = b.get("ctx_cap").filter(|v| v.truthy()) {
                        if tm.starts_with("<table>") {
                            tm = into_caption(&tm, &x);
                        }
                    }
                    out.push(Rc::from(tm));
                }
                "figure" => {
                    let r = self.figure_md(b)?;
                    out.push(Rc::from(r));
                }
                "eq" => {
                    let s = self.eq_md(b, false)?;
                    if !s.is_empty() {
                        out.push(Rc::from(s));
                    }
                }
                "box" => {
                    let kids = kids_of(b)?;
                    let prev = self.last_list.clone();
                    let sub = self.blocks_md(&kids)?;
                    self.last_list = prev.clone();
                    let mut pure = !kids.is_empty();
                    for k in &kids {
                        if !(&*gt(k)? == "p" && gtruthy(k, "list") && &*role_of(k) == "paragraph") {
                            pure = false;
                            break;
                        }
                    }
                    let same = !out.is_empty()
                        && !sub.is_empty()
                        && (out.last().unwrap().rsplit('\n').next().map_or(false, |l| lstrip_ws_sp(l).starts_with("- ")) == sub[0].split('\n').next().map_or(false, |l| lstrip_ws_sp(l).starts_with("- ")));
                    let is_prev = match (&prev, out.last()) {
                        (Some(p), Some(o)) => Rc::ptr_eq(p, o),
                        _ => false,
                    };
                    let sublen = sub.len();
                    if pure && sublen == 1 && !out.is_empty() && is_prev && same {
                        let n = out.len() - 1;
                        let joined: S = Rc::from(format!("{}\n{}", out[n], sub[0]));
                        out[n] = joined.clone();
                        self.last_list = Some(joined);
                        continue;
                    }
                    out.extend(sub);
                    if pure && sublen == 1 {
                        self.last_list = out.last().cloned();
                    }
                }
                _ => {}
            }
        }
        if tgm.iter().any(|x| gtruthy(&x.1, "_tight")) {
            let mut k = tgm.len() as i64 - 1;
            while k > 0 {
                let ku = k as usize;
                let (s0, bk) = (tgm[ku].0, tgm[ku].1.clone());
                let e0 = if ku + 1 < tgm.len() { tgm[ku + 1].0 } else { out.len() };
                if gtruthy(&bk, "_tight")
                    && e0 as i64 - s0 as i64 == 1
                    && tgm[ku - 1].0 as i64 == s0 as i64 - 1
                    && &*gt(&tgm[ku - 1].1)? == "p"
                    && &*gt(&bk)? == "p"
                    && !out[s0 - 1].starts_with('#')
                    && !out[s0].starts_with('#')
                    && !out[s0 - 1].contains("\n\n")
                    && !out[s0].contains("\n\n")
                {
                    let j: S = Rc::from(format!("{}\n{}", out[s0 - 1], out[s0]));
                    out[s0 - 1] = j;
                    out.remove(s0);
                    for m in ku + 1..tgm.len() {
                        tgm[m].0 -= 1;
                    }
                }
                k -= 1;
            }
        }
        Ok(out)
    }
}

fn into_caption(md: &str, text: &str) -> String {
    let t = format!("<!-- document: {} -->", text);
    let rest = &md[7..];
    let after = rest.trim_start_matches(is_space);
    let ws = &rest[..rest.len() - after.len()];
    if let Some(body) = after.strip_prefix("<caption>") {
        return format!("<table>{}<caption>{}{}", ws, t, body);
    }
    format!("<table>{}<caption>{}</caption>{}{}", if ws.contains(' ') { ws } else { "" }, t, ws, after)
}
fn cap_key(v: &V) -> R<String> {
    Ok(match v {
        V::Int(i) => i.to_string(),
        V::Str(x) => x.to_string(),
        _ => bail!("cap-id-type"),
    })
}
fn fenced(text: &str, lang: &str) -> Vec<String> {
    let mut n = 3;
    for line in text.split('\n') {
        let t = line.trim_start_matches(is_space);
        let k = t.len() - t.trim_start_matches('`').len();
        if k >= 3 {
            n = n.max(k + 1);
        }
    }
    let f = "`".repeat(n);
    let mut out = vec![format!("{}{}", f, lang)];
    out.extend(text.trim_matches('\n').split('\n').map(|x| x.to_string()));
    out.push(f);
    out
}
fn md_item(s: &str) -> bool {
    let t = s.trim_start_matches(' ');
    if t.starts_with("- ") {
        return true;
    }
    let d = t.chars().take_while(|&c| c.is_ascii_digit() || crate::unitab::is_nd(c)).count();
    let r: String = t.chars().skip(d).take(2).collect();
    (1..=9).contains(&d) && (r == ". " || r == ") ")
}
fn note_item(lh: &mut Vec<(i64, String, Option<i64>)>, md: &[String], seen: usize, lp: Option<i64>) {
    if md.len() > seen && !strip(&md[seen]).is_empty() {
        let x = md[seen].trim_start_matches(' ');
        let d = ((md[seen].len() - x.len()) / 2) as i64;
        lh.push((d, x.strip_prefix("- ").unwrap_or(x).to_string(), lp));
    }
}
fn letk(t: &str) -> Option<(bool, String, String)> {
    let c: Vec<char> = t.chars().collect();
    let open = c.first() == Some(&'(');
    let mut i = open as usize;
    let s = i;
    if c.get(i).map_or(false, |x| x.is_ascii_alphabetic()) {
        while i < c.len() && i - s < 5 && c[i].is_ascii_alphabetic() {
            i += 1;
        }
    } else if c.get(i).map_or(false, |x| ('\u{ac00}'..='\u{d7a3}').contains(x)) {
        i += 1;
    } else {
        return None;
    }
    let m = i;
    while i < c.len() && (c[i] == '.' || c[i] == ')') {
        i += 1;
    }
    if i == m || !c.get(i).map_or(true, |&x| is_space(x)) {
        return None;
    }
    Some((open, c[s..m].iter().collect(), c[m..i].iter().collect()))
}
fn let_next(a: &str, b: &str) -> bool {
    const KO: &str = "\u{ac00}\u{b098}\u{b2e4}\u{b77c}\u{b9c8}\u{bc14}\u{c0ac}\u{c544}\u{c790}\u{cc28}\u{ce74}\u{d0c0}\u{d30c}\u{d558}";
    const ROMAN: [&str; 20] = ["i", "ii", "iii", "iv", "v", "vi", "vii", "viii", "ix", "x", "xi", "xii", "xiii", "xiv", "xv", "xvi", "xvii", "xviii", "xix", "xx"];
    let one = |x: &str| if x.chars().count() == 1 { x.chars().next() } else { None };
    if let (Some(x), Some(y)) = (one(a), one(b)) {
        let k: Vec<char> = KO.chars().collect();
        if let (Some(i), Some(j)) = (k.iter().position(|&c| c == x), k.iter().position(|&c| c == y)) {
            return j == i + 1;
        }
        if x.is_ascii() && y.is_ascii() && y as u32 == x as u32 + 1 {
            return true;
        }
    }
    match (ROMAN.iter().position(|&r| r == a), ROMAN.iter().position(|&r| r == b)) {
        (Some(i), Some(j)) => j == i + 1,
        _ => false,
    }
}
fn upper(x: &str) -> bool {
    x.chars().all(|c| c.is_ascii_uppercase())
}
fn let_indent(hist: &[(i64, String, Option<i64>)], near: bool, txt: &str, level: i64, k: usize, items: &[V]) -> R<String> {
    let pad = |d: i64| "  ".repeat(d.max(0) as usize);
    let (open, raw, close) = match letk(txt) {
        Some(m) if !hist.is_empty() => m,
        _ => return Ok(pad(level)),
    };
    let mark = raw.to_lowercase();
    let same = |q: &(bool, String, String)| q.0 == open && q.2 == close;
    let q = if k + 1 < items.len() { letk(strip(&gstr(&items[k + 1], "text", "")?)) } else { None };
    let roman = mark == "i" && q.map_or(false, |q| same(&q) && q.1.to_lowercase() == "ii");
    let mut low = 99i64;
    let mut other: Option<i64> = None;
    let mut done: Vec<i64> = vec![];
    let from = if roman { hist.len() } else { hist.len().saturating_sub(400) };
    for (d, x, r) in hist[from..].iter().rev() {
        let d = *d;
        if let Some(q) = letk(x) {
            if same(&q) && d <= low && upper(&q.1) == upper(&raw) {
                let a = q.1.to_lowercase();
                if a == mark {
                    done.push(d);
                } else if !done.contains(&d) && let_next(&a, &mark) {
                    if r.is_none() || *r == Some(level) {
                        return Ok(pad(d));
                    }
                    other = other.or(Some(d));
                }
            }
        }
        low = low.min(d);
    }
    if let Some(d) = other {
        return Ok(pad(d));
    }
    if !near {
        return Ok(pad(level));
    }
    let (d, prev, _) = hist.last().unwrap();
    if (mark == "a" || mark == "i" || mark == "\u{ac00}") && level <= *d {
        let left = |x: &V| -> R<f64> {
            match x.get("pinfo") {
                Some(p) if p.truthy() => match p.get("left") {
                    Some(V::Int(i)) => Ok(i as f64),
                    Some(V::Float(f)) => Ok(f),
                    Some(v) if !v.truthy() => Ok(0.0),
                    None => Ok(0.0),
                    _ => bail!("pinfo-left"),
                },
                _ => Ok(0.0),
            }
        };
        let colon = prev.trim_end_matches(is_space).ends_with([':', '\u{ff1a}']);
        if colon || k > 0 && left(&items[k])? >= left(&items[k - 1])? + 9.0 {
            return Ok(pad(d + 1));
        }
    }
    Ok(pad(level.max(0).min(d + 1)))
}
fn let_before(hist: &[(i64, String, Option<i64>)], new: &str) -> Option<i64> {
    let m = letk(new)?;
    let mark = m.1.to_lowercase();
    let mut low = 99i64;
    let mut done: Vec<i64> = vec![];
    for (d, x, _) in hist[hist.len().saturating_sub(400)..].iter().rev() {
        let d = *d;
        if let Some(q) = letk(x) {
            if d <= low && q.0 == m.0 && q.2 == m.2 && upper(&q.1) == upper(&m.1) {
                let a = q.1.to_lowercase();
                if a == mark {
                    done.push(d);
                } else if !done.contains(&d) && let_next(&a, &mark) {
                    return Some(d);
                }
            }
        }
        low = low.min(d);
    }
    None
}
fn lstrip_ws_sp(s: &str) -> &str {
    lstrip_ws(s)
}
fn role_or_none(b: &V) -> S {
    role_opt(b).unwrap_or_else(|| Rc::from("\u{1}"))
}
fn req_i(c: &V, k: &str) -> R<i64> {
    match c.get(k) {
        Some(V::Int(i)) => Ok(i),
        Some(V::Bool(b)) => Ok(b as i64),
        _ => bail!("req-int"),
    }
}
fn marker_strip(li: &V) -> R<String> {
    match li.get("marker") {
        None | Some(V::None) => Ok(String::new()),
        Some(V::Str(m)) => Ok(strip(&m).to_string()),
        Some(v) if !v.truthy() => Ok(String::new()),
        _ => bail!("marker-type"),
    }
}
fn marker_dash(li: &V, _sub: bool) -> R<bool> {
    match li.get("marker") {
        None => Ok(true),
        Some(V::Str(m)) => Ok(matches!(&*m, "-" | "\u{2013}" | "\u{2014}")),
        Some(V::None) => Ok(false),
        _ => bail!("marker-type"),
    }
}
fn circ_lead(p: &str) -> bool {
    let t = lstrip_ws(p);
    match t.chars().next() {
        Some(c) => ('\u{2460}'..='\u{2473}').contains(&c) || ('\u{3260}'..='\u{327f}').contains(&c) || ('\u{2776}'..='\u{277f}').contains(&c),
        None => false,
    }
}
fn glb_chr(c: char) -> bool {
    ('\u{2780}'..='\u{2793}').contains(&c) || c == '\u{261e}' || c == '\u{21b3}' || c == '*' || ('\u{e000}'..='\u{f8ff}').contains(&c) || ('\u{f0000}'..='\u{ffffd}').contains(&c)
}
fn glb_lead(p: &str) -> bool {
    lstrip_ws(p).chars().next().map_or(false, glb_chr)
}
fn glb_one(t: &str) -> bool {
    t.chars().next().map_or(false, |c| c == '\u{261e}' || c == '\u{21b3}' || c == '*' || ('\u{e000}'..='\u{f8ff}').contains(&c) || ('\u{f0000}'..='\u{ffffd}').contains(&c))
}
fn paren_lead(s: &str) -> bool {
    let mut it = s.chars();
    loop {
        match it.next() {
            Some('(') => return true,
            Some(c) if is_space(c) || is_bullet_char(c) => continue,
            _ => return false,
        }
    }
}
fn strip_bullet_ws(s: &str) -> &str {
    s.trim_start_matches(|c: char| is_space(c) || is_bullet_char(c))
}
fn label_colon_lead(p: &str) -> bool {
    let c = cs(p);
    let n = c.len();
    let mut q = 0;
    while q < n && is_space(c[q]) {
        q += 1;
    }
    label_colon_at(&c, q)
}
fn label_colon_at(c: &[char], q: usize) -> bool {
    let n = c.len();
    let cls = |x: char| !is_space(x) && !matches!(x, ':' | '\u{ff1a}' | '(' | ')');
    if q >= n || !cls(c[q]) || d(c[q]) {
        return false;
    }
    let mut e = q + 1;
    while e < n && cls(c[e]) {
        e += 1;
    }
    let r = e - (q + 1);
    if !(1..=14).contains(&r) {
        return false;
    }
    let mut p = e;
    if p < n && c[p] == '(' {
        let mut k = p + 1;
        while k < n && c[k] != '(' && c[k] != ')' && c[k] != '\n' {
            k += 1;
        }
        let l = k - (p + 1);
        if (1..=25).contains(&l) && k < n && c[k] == ')' {
            p = k + 1;
        } else {
            return false;
        }
    }
    while p < n && is_space(c[p]) {
        p += 1;
    }
    if !(p < n && (c[p] == ':' || c[p] == '\u{ff1a}')) {
        return false;
    }
    p += 1;
    while p < n && is_space(c[p]) {
        p += 1;
    }
    p < n
}
const LB_BULLETS: &str = "-\u{2013}\u{2022}\u{b7}\u{25aa}\u{25e6}\u{2023}";
fn own_lead(p: &str) -> bool {
    let mut it = p.chars();
    let c0 = match it.next() {
        Some(c) => c,
        None => return false,
    };
    if !(LB_BULLETS.contains(c0) || "\u{25a0}\u{25a1}\u{25cb}\u{25cf}\u{25b6}\u{25b7}\u{25ba}\u{203b}".contains(c0)) {
        return false;
    }
    let rest = it.as_str();
    let t = rest.trim_start_matches([' ', '\t', '\u{a0}', '\u{3000}']);
    t.len() < rest.len() && t.chars().next().map_or(false, |c| !is_space(c))
}
fn lbm_look(c: &[char], p0: usize, glb: bool, lbl3: bool) -> bool {
    let n = c.len();
    let mut p = p0;
    while p < n && is_space(c[p]) {
        p += 1;
    }
    if p >= n {
        return false;
    }
    let x = c[p];
    if ('\u{2460}'..='\u{2473}').contains(&x) || ('\u{3260}'..='\u{327f}').contains(&x) || ('\u{2776}'..='\u{277f}').contains(&x) {
        return true;
    }
    if x == '(' {
        let mut k = p + 1;
        while k < n && c[k] != '(' && c[k] != ')' {
            k += 1;
        }
        let l = k - (p + 1);
        if (1..=30).contains(&l) && k < n && c[k] == ')' {
            let mut w = k + 1;
            while w < n && is_space(c[w]) {
                w += 1;
            }
            if w < n {
                return true;
            }
        }
    }
    if d(x) {
        let mut e = p;
        while e < n && d(c[e]) {
            e += 1;
        }
        let r = e - p;
        if (1..=2).contains(&r) && e < n && (c[e] == '.' || c[e] == ')') && e + 1 < n && is_space(c[e + 1]) {
            return true;
        }
    }
    if glb && glb_chr(x) {
        let mut w = p + 1;
        while w < n && is_space(c[w]) {
            w += 1;
        }
        if w < n {
            return true;
        }
    }
    if lbl3 && label_colon_at(c, p) {
        return true;
    }
    false
}
fn lbm_split(tx: &str, glb: bool, lbl3: bool, own: bool) -> Vec<String> {
    let c = cs(tx);
    let mut parts = vec![];
    let mut cur = String::new();
    for i in 0..c.len() {
        if c[i] == '\n' && (lbm_look(&c, i + 1, glb, lbl3) || own && own_lead(&c[i + 1..].iter().collect::<String>().trim_start_matches([' ', '\t', '\u{a0}', '\u{3000}']))) {
            parts.push(std::mem::take(&mut cur));
        } else {
            cur.push(c[i]);
        }
    }
    parts.push(cur);
    parts
}
fn dash_end(t: &str) -> bool {
    let c = cs(t);
    let mut n = c.len();
    while n > 0 && is_space(c[n - 1]) {
        n -= 1;
    }
    if n == 0 || !(c[n - 1] == '-' || c[n - 1] == '\u{2013}') {
        return false;
    }
    let e = n - 1;
    if e >= 1 && !is_space(c[e - 1]) {
        return true;
    }
    e >= 2 && is_space(c[e - 1]) && !is_space(c[e - 2])
}
fn dash_lead(t: &str) -> bool {
    let q = lstrip_ws(t);
    matches!(q.chars().next(), Some('-') | Some('\u{2013}'))
}
fn dash_end_only(t: &str) -> bool {
    let q = t.trim_end_matches(is_space);
    matches!(q.chars().last(), Some('-') | Some('\u{2013}'))
}
fn capno(t: &str) -> bool {
    use crate::unitab2::is_w;
    let c = cs(t);
    let n = c.len();
    let p = {
        let mut q = 0;
        while q < n && is_space(c[q]) {
            q += 1;
        }
        q
    };
    if p >= n {
        return false;
    }
    let x = c[p];
    if !is_w(x) && !is_space(x) && !matches!(x, '(' | '"' | '\'' | '[') {
        return true;
    }
    if d(x) {
        let mut e = p;
        while e < n && d(c[e]) {
            e += 1;
        }
        let r = e - p;
        if r <= 3 && e < n && (c[e] == '.' || c[e] == ')' || is_space(c[e])) {
            return true;
        }
    }
    if x == '(' {
        let mut e = p + 1;
        while e < n && d(c[e]) {
            e += 1;
        }
        let r = e - (p + 1);
        if (1..=3).contains(&r) && e < n && c[e] == ')' {
            return true;
        }
        if p + 2 < n && is_w(c[p + 1]) && c[p + 2] == ')' {
            return true;
        }
    }
    if (('\u{ac00}'..='\u{d7a3}').contains(&x) || x.is_ascii_alphabetic()) && p + 2 < n && (c[p + 1] == '.' || c[p + 1] == ')') && is_space(c[p + 2]) {
        return true;
    }
    ('\u{2160}'..='\u{217f}').contains(&x) || ('\u{2460}'..='\u{2473}').contains(&x)
}
fn num_item(pl: &str) -> Option<(usize, String)> {
    let c = cs(pl);
    let n = c.len();
    let mut p = 0;
    while p < n && is_space(c[p]) {
        p += 1;
    }
    let mut e = p;
    while e < n && d(c[e]) {
        e += 1;
    }
    let r = e - p;
    if (1..=3).contains(&r) && e + 1 < n && (c[e] == '.' || c[e] == ')') && is_space(c[e + 1]) {
        return Some((p, c[p..e].iter().collect()));
    }
    None
}
fn dash_num_item(pl: &str) -> Option<(usize, String)> {
    let c = cs(pl);
    let n = c.len();
    let mut p = 0;
    while p < n && is_space(c[p]) {
        p += 1;
    }
    if !(p + 1 < n && c[p] == '-' && c[p + 1] == ' ') {
        return None;
    }
    let a = p + 2;
    let mut e = a;
    while e < n && d(c[e]) {
        e += 1;
    }
    let r1 = e - a;
    if !(1..=3).contains(&r1) || e >= n || c[e] != '.' {
        return None;
    }
    let b0 = e + 1;
    let mut f = b0;
    while f < n && d(c[f]) {
        f += 1;
    }
    let r2 = f - b0;
    for k in (1..=r2.min(3)).rev() {
        let nx = b0 + k;
        if nx >= n || !(d(c[nx]) || c[nx] == '.') {
            return Some((p, c[a..e].iter().collect()));
        }
    }
    None
}

pub fn rows_of(t: &V) -> R<Vec<Vec<V>>> {
    let rv = match t.get("rows") {
        Some(v) => v,
        None => bail!("no-rows"),
    };
    let mut out = vec![];
    for r in seq_items(&rv)? {
        out.push(seq_items(&r)?);
    }
    Ok(out)
}
pub fn rows_to_v(rr: &[Vec<V>]) -> V {
    list(rr.iter().map(|r| list(r.clone())).collect())
}
pub fn canon_rows(rows: &V, keepcols: bool) -> R<V> {
    let rr: Vec<Vec<V>> = {
        let mut o = vec![];
        for r in seq_items(rows)? {
            o.push(seq_items(&r)?);
        }
        o
    };
    let cells: Vec<&V> = rr.iter().flat_map(|r| r.iter()).collect();
    if cells.is_empty() {
        return Ok(rows.clone());
    }
    let mut cb: std::collections::BTreeSet<i64> = Default::default();
    let mut rb: std::collections::BTreeSet<i64> = Default::default();
    let mut maxc = i64::MIN;
    for c in &cells {
        let cc = req_i(c, "c")?;
        let cs_ = ccs(c)?;
        let r = req_i(c, "r")?;
        let rs = crs(c)?;
        cb.insert(cc);
        cb.insert(cc + cs_);
        rb.insert(r);
        rb.insert(r + rs);
        maxc = maxc.max(cc + cs_);
    }
    let cb: Vec<i64> = if keepcols { (0..=maxc).collect() } else { cb.into_iter().collect() };
    let rb: Vec<i64> = rb.into_iter().collect();
    if cb.len() as i64 - 1 == maxc && rb.len() == rr.len() + 1 {
        return Ok(rows.clone());
    }
    let ci = |v: i64| -> R<i64> { cb.binary_search(&v).map(|p| p as i64).map_err(|_| Bail("canon-idx".into())) };
    let ri = |v: i64| -> R<i64> { rb.binary_search(&v).map(|p| p as i64).map_err(|_| Bail("canon-idx".into())) };
    let mut out: Vec<Vec<V>> = vec![vec![]; rb.len() - 1];
    for c in &cells {
        let n = c.copy();
        let cc = req_i(c, "c")?;
        let cs_ = ccs(c)?;
        let r = req_i(c, "r")?;
        let rs = crs(c)?;
        n.set("c", V::Int(ci(cc)?));
        n.set("cs", V::Int(ci(cc + cs_)? - ci(cc)?));
        n.set("r", V::Int(ri(r)?));
        n.set("rs", V::Int(ri(r + rs)? - ri(r)?));
        let rix = ri(r)? as usize;
        if rix >= out.len() {
            bail!("canon-row");
        }
        out[rix].push(n);
    }
    let mut res: Vec<V> = vec![];
    for mut r in out {
        if r.is_empty() {
            continue;
        }
        r.sort_by_key(|c| c.get("c").map(|v| if let V::Int(i) = v { i } else { 0 }).unwrap_or(0));
        res.push(list(r));
    }
    Ok(list(res))
}

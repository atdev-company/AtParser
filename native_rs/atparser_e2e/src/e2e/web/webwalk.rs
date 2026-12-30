// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use super::cssbox;
use super::dom::*;
use super::rd::*;
use super::rxs;
use super::tables::t;
use super::utl::*;
use super::webctl::*;
use crate::tir::ir::*;
use crate::tir::sym::*;
use crate::util::{is_space, strip, Bail, R};
use std::collections::{HashMap, HashSet};

const GLYPH_NUM: &str = r"^(?:\((\d{1,3}|[A-Za-z])\)|(\d{1,3})[.)]|([A-Za-z])[.)])(?=[\s\u00a0])";
const BOLDSTYLE: &str = r"font-weight\s*:\s*(?:bold|[6-9]00)";
pub const FOOT_CHROME: &str = r"(^|[\s_-])(share|sharing|sns|social|related|tags?|tagcloud|categor(?:y|ies)|cat-links|comments?|nav|navi|navigation|pager|pagination|copyright|legal|sitemap|newsletter|subscribe)($|[\s_-])";
pub const FOOT_LEGAL: &str = "\u{c0ac}\u{c5c5}\u{c790}\\s*\u{b4f1}\u{b85d}\\s*\u{bc88}\u{d638}|\u{d1b5}\u{c2e0}\\s*\u{d310}\u{b9e4}\u{c5c5}|\u{ac1c}\u{c778}\u{c815}\u{bcf4}\\s*(?:\u{cc98}\u{b9ac}|\u{cde8}\u{ae09})\\s*\u{bc29}\u{ce68}|\u{c774}\u{c6a9}\\s*\u{c57d}\u{ad00}|\u{c800}\u{c791}\u{ad8c}|privacy\\s+policy|terms\\s+of\\s+(?:use|service)|cookie";
const LINE_END: &str = "[.!?\u{2026}\u{3002}\u{ff01}\u{ff1f}][\"')\\]\u{201d}\u{2019}\u{300d}\u{300f}\u{ff09}]*$";
const LINE_LABEL: &str = "^[^\\W\\d_][^:\u{ff1a}.!?]{0,14}[:\u{ff1a}](?:\\s|$)";
const LINE_ADDRESS: &str = r"(?:https?://|www\.|[\w.+-]+@[\w-]+\.)";
const LINE_RULE: &str = r"^[-=_]{2,}$";
const HID_DECL: &str = r"(?<![-\w])(display|visibility)\s*:\s*([a-z-]+)";
const HID_SEL: &str = r"^([a-z][a-z0-9]*)?(?:([.#])([\w-]+))?$";
const IND_LEN: &str = r"^\s*(-?\d*\.?\d+)\s*([a-z%]*)\s*$";
const IND_DECL: &str = r"(?<![-\w])(margin-left|padding-left|margin-inline-start|padding-inline-start|margin|padding)\s*:\s*([^;}]+)";

fn mo(p: &'static str, fl: u32, s: &str, search: bool) -> R<Option<(Vec<Option<String>>, usize, usize)>> {
    let re = rxs::pat(p, fl)?;
    let ch = rxs::chars(s);
    let mode = if search { crate::structure::re::Mode::Search } else { crate::structure::re::Mode::Match };
    Ok(re
        .exec(&ch, 0, mode, false)
        .map_err(|_| Bail("regex step limit".into()))?
        .map(|c| ((0..=re.ngroups).map(|g| rxs::sub_chars(&ch, &c, g)).collect(), c[0] as usize, c[1] as usize)))
}
fn all(p: &'static str, fl: u32, s: &str) -> R<Vec<Vec<Option<String>>>> {
    let re = rxs::pat(p, fl)?;
    let ch = rxs::chars(s);
    let (mut out, mut pos) = (vec![], 0usize);
    while pos <= ch.len() {
        match re.exec(&ch, pos, crate::structure::re::Mode::Search, false).map_err(|_| Bail("regex step limit".into()))? {
            Some(c) => {
                out.push((0..=re.ngroups).map(|g| rxs::sub_chars(&ch, &c, g)).collect());
                pos = (c[1] as usize).max(pos + 1);
                if out.len() > 2000 {
                    return Err(Bail("regex: too many matches".into()));
                }
            }
            None => break,
        }
    }
    Ok(out)
}

pub fn parse_hidden(text: &str) -> R<(HashMap<String, bool>, HashSet<String>)> {
    let mut out = HashMap::new();
    let mut shown = HashSet::new();
    if !(text.contains("display") || text.contains("visibility") || text.to_ascii_lowercase().contains("display") || text.to_ascii_lowercase().contains("visibility")) {
        return Ok((out, shown));
    }
    let css = cssbox::strip_comments(text);
    for (sel, body) in cssbox::rules(&css) {
        let mut v: Option<bool> = None;
        for m in all(HID_DECL, 2, body)? {
            let k = lower(m[1].as_deref().unwrap_or(""))?;
            let val = lower(m[2].as_deref().unwrap_or(""))?;
            if k == "display" {
                v = Some(val == "none");
            } else if val == "hidden" || val == "collapse" {
                v = Some(true);
            } else if v.is_none() {
                v = Some(false);
            }
        }
        let v = match v {
            Some(v) => v,
            None => continue,
        };
        for one in sel.split(',') {
            let one = lower(strip(one))?;
            let mm = mo(HID_SEL, 2, &one, false)?.is_some();
            if mm && !one.is_empty() {
                out.insert(one.clone(), v);
            }
            if !v && !mm && rxs::p_search(r":(?:hover|focus|focus-within|active|target)\b", 0, &one)? {
                continue;
            }
            if !v || !mm {
                for x in all(r"[.#][\w-]+", 0, &one)? {
                    shown.insert(x[0].as_deref().unwrap_or("").chars().skip(1).collect());
                }
            }
        }
    }
    Ok((out, shown))
}
fn ind_len(x: &str) -> R<Option<f64>> {
    let x = x.replace("!important", "");
    let m = match mo(IND_LEN, 2, &x, false)? {
        Some(m) => m,
        None => return Ok(None),
    };
    let v: f64 = m.0[1].as_deref().unwrap_or("").parse().map_err(|_| Bail("indent: float".into()))?;
    let u = lower(m.0[2].as_deref().unwrap_or(""))?;
    Ok(match u.as_str() {
        "" => Some(if v == 0.0 { 0.0 } else { v * 0.75 }),
        "in" => Some(v * 72.0),
        "pt" => Some(v),
        "px" => Some(v * 0.75),
        "em" | "rem" | "pc" => Some(v * 12.0),
        "cm" => Some(v * 28.35),
        "mm" => Some(v * 2.835),
        "ex" | "ch" => Some(v * 6.0),
        "%" | "vw" | "vh" => Some(v * 0.12),
        "q" => Some(v * 0.709),
        _ => None,
    })
}
pub fn indent_of_decls(body: &str) -> R<Option<f64>> {
    if !(body.to_ascii_lowercase().contains("margin") || body.to_ascii_lowercase().contains("padding")) {
        return Ok(None);
    }
    let mut last: Vec<(String, f64)> = vec![];
    for m in all(IND_DECL, 2, body)? {
        let mut prop = lower(m[1].as_deref().unwrap_or(""))?;
        let mut val = strip(m[2].as_deref().unwrap_or("")).to_string();
        if prop == "margin" || prop == "padding" {
            let v2 = val.replace("!important", "");
            let parts: Vec<&str> = v2.split(is_space).filter(|x| !x.is_empty()).collect();
            let k = match parts.len() {
                1 => 0,
                2 | 3 => 1,
                4 => 3,
                _ => continue,
            };
            val = parts[k].to_string();
            prop = format!("{}-left", prop);
        } else if prop.ends_with("inline-start") {
            prop = format!("{}-left", prop.split('-').next().unwrap_or(""));
        }
        if let Some(v) = ind_len(&val)? {
            match last.iter_mut().find(|x| x.0 == prop) {
                Some(x) => x.1 = v,
                None => last.push((prop, v)),
            }
        }
    }
    Ok(if last.is_empty() { None } else { Some(last.iter().map(|x| x.1).sum()) })
}
pub fn parse_indents(text: &str) -> R<HashMap<String, f64>> {
    let mut out = HashMap::new();
    let css = cssbox::strip_comments(text);
    for (sel, body) in cssbox::rules(&css) {
        let v = match indent_of_decls(body)? {
            Some(v) => v,
            None => continue,
        };
        for one in sel.split(',') {
            let one = strip(one);
            if !one.is_empty() && !one.contains([' ', '>', ':', '[']) {
                out.insert(one.to_string(), v);
            }
        }
    }
    Ok(out)
}

fn mail_lines(part: &str) -> R<String> {
    let lines: Vec<&str> = part.split(BRMARK).map(strip).filter(|x| !x.is_empty()).collect();
    if lines.len() < 2 {
        return Ok(lines.concat());
    }
    let mut labels = vec![];
    let mut ends = vec![];
    for x in &lines {
        labels.push(mo(LINE_LABEL, 0, x, false)?.is_some());
        ends.push(rxs::p_search(LINE_END, 0, x)?);
    }
    if labels.iter().filter(|&&b| b).count() < 2 {
        labels = vec![false; lines.len()];
    }
    let mut sentence = vec![false; lines.len()];
    let mut hit = false;
    for i in (0..lines.len()).rev() {
        hit = ends[i] || (hit && !(i + 1 < lines.len() && labels[i + 1]));
        sentence[i] = hit;
    }
    let mut out = lines[0].to_string();
    for i in 1..lines.len() {
        let (a, b) = (lines[i - 1], lines[i]);
        let sep = if labels[i] || mo(LINE_RULE, 0, b, false)?.is_some() || mo(LINE_RULE, 0, a, false)?.is_some() {
            "\n"
        } else if b.chars().next().map_or(false, |c| crate::pyuni::islower(c)) && mo(LINE_ADDRESS, 2, b, false)?.is_none() {
            " "
        } else if ends[i - 1] || a.ends_with(':') || a.ends_with('\u{ff1a}') {
            "\n"
        } else if sentence[i - 1] || a.chars().count() + a.chars().filter(|&c| crate::e2e::mail::pystr::eaw_wf(c)).count() > 60 {
            " "
        } else {
            "\n"
        };
        out.push_str(sep);
        out.push_str(b);
    }
    Ok(out)
}
fn split_blank(txt: &str, blank: bool) -> Vec<String> {
    let ch: Vec<char> = txt.chars().collect();
    let mark: Vec<char> = BRMARK.chars().collect();
    let n = ch.len();
    let at_mark = |i: usize| i + mark.len() <= n && ch[i..i + mark.len()] == mark[..];
    let ws = |mut i: usize| {
        while i < n && is_space(ch[i]) {
            i += 1;
        }
        i
    };
    let mut out = vec![];
    let (mut i, mut last) = (0usize, 0usize);
    while i < n {
        let j = ws(i);
        let mut end = None;
        if at_mark(j) {
            let mut k = j + mark.len();
            let mut count = 1;
            loop {
                let m = ws(k);
                if at_mark(m) {
                    k = m + mark.len();
                    count += 1;
                } else {
                    break;
                }
            }
            if count >= 2 {
                end = Some(ws(k));
            }
        }
        if end.is_none() && blank && j < n && ch[j] == '\u{e000}' {
            end = Some(ws(j + 1));
        }
        match end {
            Some(e) => {
                out.push(ch[last..i].iter().collect());
                last = e;
                i = e;
            }
            None => i = if j > i { j } else { i + 1 },
        }
    }
    out.push(ch[last..].iter().collect());
    out
}
fn mark_to(s: &str, rep: &str) -> String {
    let mut o = String::with_capacity(s.len());
    let mut rest = s;
    while let Some(p) = rest.find(BRMARK) {
        o.push_str(rest[..p].trim_end_matches(' '));
        o.push_str(rep);
        rest = rest[p + BRMARK.len()..].trim_start_matches(' ');
    }
    o.push_str(rest);
    o
}

impl Rd {
    pub fn ancestors_over(&self, e: Id, n: usize) -> bool {
        self.dom.ancestors(e).nth(n).is_some()
    }
    pub fn is_checkbox(&mut self, e: Id) -> R<bool> {
        Ok(!self.flat && lower(self.a(e, "type"))? == "checkbox" && !self.hidden(e)? && self.hc("checkbox"))
    }
    pub fn check_mark(&self, e: Id) -> &'static str {
        match self.dom.attr(e, "checked") {
            Some(v) if !v.eq_ignore_ascii_case("false") => "[x] ",
            _ => "[ ] ",
        }
    }
    pub fn in_cell_anc(&self, e: Id) -> bool {
        self.dom.ancestors(e).any(|a| matches!(self.tg(a), t::TD | t::TH))
    }
    pub fn css_hidden(&self, e: Id) -> R<bool> {
        let (h, tog) = match &self.hidsel {
            Some(x) if !x.0.is_empty() || !x.1.is_empty() => (&x.0, &x.1),
            _ => return Ok(false),
        };
        let tag = lower(self.tn(e))?;
        let cls = lower(self.a(e, "class"))?;
        let id = lower(self.a(e, "id"))?;
        if cls.split(is_space).filter(|c| !c.is_empty()).any(|c| tog.contains(c)) || tog.contains(&id) {
            return Ok(false);
        }
        let mut got = h.get(&tag).copied();
        for c in cls.split(is_space).filter(|c| !c.is_empty()) {
            for k in [format!(".{}", c), format!("{}.{}", tag, c)] {
                if let Some(&v) = h.get(&k) {
                    got = Some(v);
                }
            }
        }
        if !id.is_empty() {
            for k in [format!("#{}", id), format!("{}#{}", tag, id)] {
                if let Some(&v) = h.get(&k) {
                    got = Some(v);
                }
            }
        }
        Ok(got == Some(true))
    }
    pub fn wraps_blocks(&self, c: Id) -> bool {
        let tg = self.tg(c);
        let wrap = self.wh("wrapblock");
        let ok = ((tg == t::A || tg == t::SPAN) && self.on()) || (wrap && !matches!(self.dom.tag_str(c), "br" | "img" | "wbr" | "sub" | "sup" | "code" | "ruby" | "math" | "time" | "abbr" | "q"));
        ok && self.dom.desc(c).any(|d| {
            d != c && self.dom.is_el(d) && {
                let s = self.dom.tag_str(d);
                matches!(s, "h1" | "h2" | "h3" | "h4" | "h5" | "h6" | "p" | "ul" | "ol" | "table") || (wrap && matches!(s, "div" | "blockquote" | "pre" | "dl" | "figure" | "section" | "article"))
            }
        })
    }

    pub fn split_lines(&mut self, wk: &mut Wk, txt: &str, links: &[Lk]) -> R<bool> {
        let pick = |part: &str| -> Vec<Lk> { links.iter().filter(|x| !x.0.is_empty() && part.contains(strip(&x.0))).cloned().collect() };
        if self.flat && !wk.in_cell && self.hc("mailbr") && txt.contains(BRMARK) {
            for part in split_blank(txt, true) {
                let part = mail_lines(&part)?;
                let l = pick(&part);
                self.para(wk, &part, &l, "paragraph", None);
            }
            return Ok(true);
        }
        if !txt.contains(BRMARK) || !self.wh("brpara") {
            return Ok(false);
        }
        if wk.in_cell {
            if !self.onh("brwrap") {
                return Ok(false);
            }
            for x in txt.split(BRMARK) {
                if rxs::matches(29, strip(x))? {
                    return Ok(false);
                }
            }
        }
        let parts: Vec<&str> = txt.split(BRMARK).collect();
        if !(parts.len() > 2 && parts[1..parts.len() - 1].iter().any(|p| strip(p).is_empty())) {
            return Ok(false);
        }
        for part in split_blank(txt, false) {
            let part = mark_to(&part, if wk.in_cell { "\n" } else { " " });
            let o = nl_collapse(&part);
            let l = pick(&part);
            self.para(wk, strip(&o), &l, "paragraph", None);
        }
        Ok(true)
    }

    pub(crate) fn own_style(&mut self, e: Id) -> R<super::css::Css> {
        let mut st = super::css::Css::default();
        let tag = self.tn(e).to_string();
        for c in self.a(e, "class").to_string().split(is_space).filter(|x| !x.is_empty()) {
            if let Some(d) = self.css.get(&format!(".{}", c)) {
                st.update(d);
            }
            if let Some(d) = self.css.get(&format!("{}.{}", tag, c)) {
                st.update(d);
            }
        }
        let style = self.a(e, "style").to_string();
        let ic = self.inline_css(&style)?;
        st.update(&ic);
        Ok(st)
    }
    pub fn font_size_of(&self, e: Id) -> R<f64> {
        if self.tn(e) != "font" {
            return Ok(0.0);
        }
        let g = match rxs::p_full_g(r"\s*([+-]?)(\d)\s*", 0, self.a(e, "size"))? {
            Some(g) => g,
            None => return Ok(0.0),
        };
        let n = crate::util::py_int(g[2].as_deref().unwrap_or("0"))?.unwrap_or(0);
        let k = match g[1].as_deref().unwrap_or("") {
            "+" => 3 + n,
            "-" => 3 - n,
            _ => n,
        };
        Ok([7.5, 10.0, 12.0, 13.5, 18.0, 24.0, 36.0][(k.max(1).min(7) - 1) as usize])
    }
    fn ground(&self, e: Id) -> R<String> {
        let mut xs = vec![e];
        if matches!(self.tg(e), t::TD | t::TH) {
            if let Some(p) = self.dom.par(e) {
                xs.push(p);
            }
        }
        for x in xs {
            let mut c = self.a(x, "bgcolor").to_string();
            if c.is_empty() {
                c = mo(r"background(?:-color)?\s*:\s*([^;]+)", 2, self.a(x, "style"), true)?.and_then(|m| m.0[1].clone()).unwrap_or_default();
            }
            let c = lower(strip(&c))?;
            if !c.is_empty() && !matches!(c.as_str(), "transparent" | "none" | "inherit") {
                return Ok(format!("ground {}", c));
            }
        }
        Ok(String::new())
    }
    pub fn line_face(&mut self, el: Id) -> R<Option<(String, f64, String, bool)>> {
        let mut size: Vec<u64> = vec![];
        let mut colour: Vec<String> = vec![];
        let mut bold = true;
        let mut n = 0;
        let els: Vec<Id> = self.dom.iter(el).collect();
        if els.len() > 300 {
            return Err(Bail("line_face: huge".into()));
        }
        for e in els {
            let mut ss = vec![];
            if self.dom.is_el(e) && !strip(self.dom.text(e)).is_empty() {
                ss.push(e);
            }
            if e != el && !strip(self.dom.tail(e)).is_empty() {
                if let Some(p) = self.dom.par(e) {
                    ss.push(p);
                }
            }
            for x in ss {
                n += 1;
                let mut up = self.self_ancs(x);
                match up.iter().position(|&a| a == el) {
                    Some(i) => up.truncate(i + 1),
                    None => up = vec![el],
                }
                let mut sz = 0.0;
                for &a in &up {
                    let f = self.font_size_of(a)?;
                    if f != 0.0 {
                        sz = f;
                        break;
                    }
                }
                if !size.contains(&f64::to_bits(sz)) {
                    size.push(f64::to_bits(sz));
                }
                let col = up.iter().find(|&&a| self.tn(a) == "font" && !self.a(a, "color").is_empty()).map_or(String::new(), |&a| self.a(a, "color").to_string());
                if !colour.contains(&col) {
                    colour.push(col);
                }
                if bold {
                    let mut b = false;
                    for &a in &up {
                        if matches!(self.tn(a), "b" | "strong") || self.own_style(a)?.bold == Some(true) {
                            b = true;
                            break;
                        }
                    }
                    bold = b;
                }
            }
        }
        if n == 0 {
            return Ok(None);
        }
        let mut cls = self.a(el, "class").split(is_space).filter(|x| !x.is_empty()).collect::<Vec<_>>().join(" ");
        if cls.is_empty() {
            cls = self.ground(el)?;
        }
        Ok(Some((cls, if size.len() == 1 { f64::from_bits(size[0]) } else { 0.0 }, if colour.len() == 1 { colour.remove(0) } else { String::new() }, bold)))
    }
    pub fn ruled(&mut self, tbl: Id) -> R<bool> {
        let b = strip(self.dom.attr(tbl, "border").unwrap_or("")).to_string();
        if crate::util::isdigit(&b)? {
            if !b.is_ascii() {
                crate::bail!("html: border non-ascii digit");
            }
            return Ok(b.chars().any(|c| c != '0'));
        }
        if self.cas.is_none() {
            return Ok(false);
        }
        let cells: Vec<Id> = self.own_cells(tbl).into_iter().take(6).collect();
        let cas = self.cas.as_mut().unwrap();
        if cas.has_rule_of(&self.dom, tbl)? {
            return Ok(true);
        }
        for td in cells {
            if cas.has_rule_of(&self.dom, td)? {
                return Ok(true);
            }
        }
        Ok(false)
    }
    pub fn vl_mark(&mut self, blk: NId, el: Id, nest: i64) -> R<()> {
        if self.cas.is_none() || !self.dom.is_el(el) {
            return Ok(());
        }
        let mut tgt = el;
        loop {
            if !strip(self.dom.text(tgt)).is_empty() {
                break;
            }
            let nxt = match self.dom.el_kids(tgt).next() {
                Some(n) => n,
                None => break,
            };
            if !matches!(lower(self.tn(nxt))?.as_str(), "p" | "div" | "section" | "article" | "blockquote" | "span" | "font" | "b" | "strong" | "i" | "em" | "a") || !strip(self.dom.tail(nxt)).is_empty() {
                break;
            }
            tgt = nxt;
        }
        let cas = self.cas.as_mut().unwrap();
        let x = cas.left_of(&self.dom, tgt)?;
        self.vl.insert(blk, (x, nest));
        if self.bqn != 0 && self.wh("bq") {
            self.ir.set(blk, sym("quoted"), Val::Int(self.bqn));
        }
        Ok(())
    }
    pub fn glyph_item(&mut self, wk: &mut Wk, el: Id, blk: NId) -> R<()> {
        let text = self.blk_text(blk).to_string();
        let mut it = text.chars();
        let (c0, c1) = (it.next(), it.next());
        if it.next().is_none() || wk.in_cell {
            return Ok(());
        }
        let (c0, c1) = (c0.unwrap(), c1.unwrap());
        let m = mo(GLYPH_NUM, 0, &text, false)?;
        if m.is_none() && !(matches!(c1, ' ' | '\u{a0}' | '\u{3000}' | '\t') && (c0 == 'o' || cssbox::is_symbol(c0))) {
            return Ok(());
        }
        let cas = self.cas.as_mut().unwrap();
        let hanging = cas.hanging(&self.dom, el)?;
        let fs = cas.font_size(&self.dom, el)?;
        let sure = hanging || cssbox::lead_width(&self.dom, el, fs) > 0.0;
        let (ordered, rest, body, marker, letter) = match &m {
            Some((g, _, end)) => {
                let raw = g[1].clone().or_else(|| g[2].clone()).or_else(|| g[3].clone()).unwrap_or_default();
                let alpha_ = !raw.is_empty() && raw.chars().all(alpha);
                let num = if alpha_ { (raw.chars().next().unwrap().to_ascii_lowercase() as i64 - 96).to_string() } else { raw };
                let rest: String = text.chars().skip(*end).collect();
                let rest = strip(&rest).to_string();
                let body = format!("{}. {}", num, rest);
                let letter = if alpha_ { num.parse::<i64>().ok() } else { None };
                (true, rest, body, format!("{}.", num), letter)
            }
            None => {
                if c0 == 'o' && !sure {
                    return Ok(());
                }
                let rest: String = text.chars().skip(1).collect();
                let rest = strip(&rest).to_string();
                (false, rest.clone(), rest, "\u{2022}".to_string(), None)
            }
        };
        if rest.is_empty() {
            return Ok(());
        }
        let x = self.cas.as_mut().unwrap().left_of(&self.dom, el)?;
        self.gc.insert(blk, Gc { sure, text: body, ordered, marker, vl: (x, 0), letter });
        Ok(())
    }
    pub fn rank_runs(&mut self, wk: &mut Wk) -> R<()> {
        if self.gc.is_empty() && self.vl.is_empty() {
            return Ok(());
        }
        let bl = wk.blocks.clone();
        let n = bl.len();
        if self.onh("letterrun") {
            self.letter_runs(&bl)?;
        }
        let mut ok: Vec<NId> = vec![];
        for (i, b) in bl.iter().enumerate() {
            if let Some(gc) = self.gc.get(b) {
                let near = [i as i64 - 1, i as i64 + 1].iter().any(|&j| j >= 0 && (j as usize) < n && (self.gc.contains_key(&bl[j as usize]) || self.vl.contains_key(&bl[j as usize])));
                if gc.sure || near {
                    ok.push(*b);
                }
            }
        }
        for b in &bl {
            if let Some(gc) = self.gc.remove(b) {
                if ok.contains(b) {
                    self.ir.set(*b, TEXT, vs(&gc.text));
                    let li = self.list_info(0, gc.ordered, &gc.marker);
                    self.ir.set(*b, LIST, li);
                    self.vl.insert(*b, gc.vl);
                }
            }
        }
        let mut i = 0;
        while i < n {
            if !self.vl.contains_key(&bl[i]) {
                i += 1;
                continue;
            }
            let (mut j, mut run) = (i, vec![]);
            while j < n {
                if self.vl.contains_key(&bl[j]) {
                    run.push(bl[j]);
                } else if self.blk_t(bl[j]) == "p" {
                    break;
                }
                j += 1;
            }
            let items: Vec<(f64, i64)> = run.iter().map(|b| self.vl[b]).collect();
            let ranks = cssbox::rank_levels(&items);
            for (b, r) in run.iter().zip(ranks) {
                if let Some(Val::Node(li)) = self.ir.get(*b, LIST) {
                    let li = *li;
                    self.ir.set(li, LEVEL, Val::Int(r));
                }
                self.vl.remove(b);
            }
            i = j;
        }
        Ok(())
    }

    fn len_nospace(&self, x: Id) -> usize {
        len_nows(&self.dom.itertext(x))
    }
    pub fn content_aside(&mut self, c: Id, parent: Id) -> R<bool> {
        if !self.wh("asidebody") {
            return Ok(false);
        }
        if self.in_cell_anc(c) {
            return Ok(true);
        }
        let links = |rd: &Rd| -> usize { rd.dom.iter_tags(c, &[t::A]).map(|a| rd.len_nospace(a)).sum() };
        if (self.flat || self.epub) && self.hc("epubaside") {
            let tt = self.len_nospace(c);
            return Ok(tt > 0 && (links(self) as f64) < 0.9 * tt as f64);
        }
        if !self.dom.ancestors(c).any(|a| matches!(self.tg(a), t::ARTICLE | t::MAIN | t::SECTION)) {
            let par = self.dom.par(c);
            let beside = par.map_or(false, |p| {
                self.dom.el_kids(p).any(|x| x != c && matches!(self.tn(x), "p" | "h1" | "h2" | "h3" | "h4" | "h5" | "h6" | "ul" | "ol" | "table" | "blockquote" | "pre" | "dl") && clen(strip(&self.dom.itertext(x))) >= 20)
            });
            if !beside {
                return Ok(false);
            }
        }
        if self.hc("asideflow") {
            let tt = self.len_nospace(c);
            let l = links(self);
            if tt >= 12 && l as f64 <= 0.1 * tt as f64 && !self.dom.desc(c).any(|x| x != c && matches!(self.tn(x), "form" | "input" | "button" | "nav")) {
                return Ok(true);
            }
        }
        self.content_header_of(c, parent, true)
    }
    pub fn content_footer(&mut self, c: Id) -> R<bool> {
        if !self.wh("artfoot") {
            return Ok(false);
        }
        let own = self.dom.ancestors(c).find(|&a| matches!(self.tn(a), "article" | "section" | "blockquote" | "aside" | "nav" | "body"));
        if !own.map_or(false, |o| matches!(self.tn(o), "article" | "section" | "blockquote")) {
            return Ok(false);
        }
        if self.dom.iter(c).any(|x| self.dom.is_el(x) && matches!(self.tn(x), "nav" | "form" | "input" | "button" | "select" | "textarea")) {
            return Ok(false);
        }
        let els = self.els(c);
        for x in els {
            if rxs::p_search(FOOT_CHROME, 2, &self.hint(x)?)? {
                return Ok(false);
            }
        }
        let tx = strip(&collapse_ws(&self.dom.itertext(c))).to_string();
        if clen(&tx) < 4 || clen(&tx) > 1500 || rxs::search(65, &tx)? || rxs::p_search(FOOT_LEGAL, 2, &tx)? {
            return Ok(false);
        }
        let l: usize = self.dom.iter_tags(c, &[t::A]).map(|x| clen(strip(&collapse_ws(&self.dom.itertext(x))))).sum();
        Ok(l as f64 <= 0.55 * clen(&tx) as f64)
    }

    pub fn blk_role(&self, b: NId) -> Option<&str> {
        match self.ir.get(b, ROLE) {
            Some(Val::Str(s)) => Some(s),
            _ => None,
        }
    }
    pub fn cells_of(&self, b: NId) -> Vec<NId> {
        let mut out = vec![];
        if self.blk_t(b) == "table" {
            if let Some(Val::List(rows)) = self.ir.get(b, ROWS) {
                for r in self.ir.list(*rows) {
                    if let Val::List(cells) = r {
                        for c in self.ir.list(*cells) {
                            if let Val::Node(c) = c {
                                out.push(*c);
                            }
                        }
                    }
                }
            }
        }
        out
    }
    pub fn kids_of(&self, c: NId) -> Vec<NId> {
        match self.ir.get(c, KIDS) {
            Some(Val::List(l)) => self.ir.list(*l).iter().filter_map(|v| if let Val::Node(n) = v { Some(*n) } else { None }).collect(),
            _ => vec![],
        }
    }
    fn style_val(&self, b: NId, k: Sym) -> Option<&Val> {
        match self.ir.get(b, STYLE) {
            Some(Val::Node(n)) => self.ir.get(*n, k),
            _ => None,
        }
    }
    pub fn style_size(&self, b: NId) -> Option<f64> {
        match self.style_val(b, SIZE) {
            Some(Val::Float(f)) => Some(*f),
            Some(Val::Int(i)) => Some(*i as f64),
            _ => None,
        }
    }
    pub fn style_size_truthy(&self, b: NId) -> bool {
        self.style_size(b).map_or(false, |v| v != 0.0)
    }
    pub fn style_set(&mut self, b: NId, k: Sym, v: Val) {
        let mut items = match self.ir.get(b, STYLE) {
            Some(Val::Node(n)) => self.ir.nodes[*n as usize].items.clone(),
            _ => vec![],
        };
        match items.iter_mut().find(|x| x.0 == k) {
            Some(x) => x.1 = v,
            None => items.push((k, v)),
        }
        let n = self.ir.new_node(items);
        self.ir.set(b, STYLE, Val::Node(n));
    }

    fn li_block(&mut self, wk: &mut Wk, text: &str, links: &[Lk], level: i64, ordered: bool, marker: &str, cont: bool) -> NId {
        let st = self.ir.new_node(vec![]);
        let lv = self.links_val(links);
        let li = self.list_info(level, ordered, marker);
        if cont {
            if let Val::Node(n) = &li {
                self.ir.set(*n, sym("cont"), Val::Bool(true));
            }
        }
        let n = self.ir.new_node(vec![(T, vs("p")), (TEXT, vs(text)), (ROLE, vs("paragraph")), (STYLE, Val::Node(st)), (LINKS, lv), (LIST, li)]);
        wk.blocks.push(n);
        n
    }
    fn own_lists(&self, li: Id) -> Vec<Id> {
        self.dom
            .iter_tags(li, &[t::UL, t::OL])
            .filter(|&x| x != li && self.dom.ancestors(x).find(|&a| matches!(self.tg(a), t::UL | t::OL | t::LI | t::TABLE)) == Some(li))
            .collect()
    }
    fn item_tables(&self, li: Id) -> Vec<Id> {
        self.dom
            .iter_tags(li, &[t::TABLE])
            .filter(|&x| x != li && !self.dom.ancestors(x).take_while(|&a| a != li).any(|a| matches!(self.tg(a), t::TABLE | t::UL | t::OL)))
            .collect()
    }
    fn indent_of(&self, e: Id) -> R<Option<f64>> {
        if let Some(v) = indent_of_decls(self.a(e, "style"))? {
            return Ok(Some(v));
        }
        let mut got = None;
        let tag = lower(self.tn(e))?;
        for cls in self.a(e, "class").split(is_space).filter(|x| !x.is_empty()) {
            for k in [format!(".{}", cls), format!("{}.{}", tag, cls)] {
                if let Some(&v) = self.cssind.get(&k) {
                    got = Some(v);
                }
            }
        }
        Ok(got)
    }
    fn item_code(&mut self, wk: &Wk, x: Id) -> R<Option<(String, String)>> {
        if !self.hc("prefence") || wk.in_cell {
            return Ok(None);
        }
        let p = match self.only_code(x) {
            Some(p) => p,
            None => return Ok(None),
        };
        let lang = match self.code_language(p)? {
            Some(l) => l,
            None => return Ok(None),
        };
        let tx = self.pre_text(p)?;
        Ok(Some((crate::util::rstrip(tx.trim_matches('\n')).to_string(), lang)))
    }
    pub fn list(&mut self, wk: &mut Wk, el: Id, level: i64) -> R<()> {
        if self.ancestors_over(el, 400) {
            crate::bail!("html: deep tree");
        }
        let ordered = self.tg(el) == t::OL;
        let mut n: i64 = if ordered {
            let sv = self.dom.attr(el, "start").unwrap_or("1");
            let sv = if sv.is_empty() { "1" } else { sv };
            match crate::util::py_int(sv)? {
                Some(v) => v - 1,
                None => crate::bail!("html: ol start ValueError"),
            }
        } else {
            0
        };
        let fmt = if self.wh("oldigit") {
            "DIGIT"
        } else {
            match self.dom.attr(el, "type").unwrap_or("1") {
                "a" => "LATIN_SMALL",
                "A" => "LATIN_CAPITAL",
                "i" => "ROMAN_SMALL",
                "I" => "ROMAN_CAPITAL",
                _ => "DIGIT",
            }
        };
        let kids: Vec<Id> = self.dom.kids(el).collect();
        let mut ind: HashMap<Id, i64> = HashMap::new();
        if self.cas.is_none() && !self.flat && self.hc("indentdepth") {
            let mut vals = vec![];
            for &x in &kids {
                if self.dom.is_el(x) && self.tg(x) == t::LI {
                    let v = self.indent_of(x)?.unwrap_or(0.0);
                    vals.push((x, round1(v)));
                }
            }
            let mut dist: Vec<f64> = vals.iter().map(|v| v.1).collect();
            dist.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
            dist.dedup();
            if dist.len() >= 2 {
                for (x, v) in vals {
                    ind.insert(x, dist.iter().position(|&d| d == v).unwrap_or(0) as i64);
                }
            }
        }
        let alone = self.labels.is_some() && self.dom.kids(el).filter(|&x| self.dom.is_el(x) && self.tg(x) == t::LI).count() == 1;
        for li in kids {
            if self.dom.is_el(li) && matches!(self.tg(li), t::UL | t::OL) && (self.flat || self.wh("ulinul")) {
                self.list(wk, li, level + 1)?;
                continue;
            }
            if !self.dom.is_el(li) || self.tg(li) != t::LI {
                continue;
            }
            if self.on() && self.hh.lihead {
                let hs: Vec<Id> = self.dom.iter_tags(li, &HN).collect();
                let mut any = false;
                for h in hs {
                    if !self.dom.ancestors(h).take_while(|&a| a != li).any(|a| matches!(self.tg(a), t::UL | t::OL | t::TABLE)) {
                        any = true;
                        break;
                    }
                }
                if any {
                    self.walk(wk, li, level)?;
                    continue;
                }
            }
            n += 1;
            if ordered && self.cas.is_some() {
                let v = strip(self.dom.attr(li, "value").unwrap_or("")).to_string();
                if crate::util::isdigit(v.trim_start_matches('-'))? {
                    n = match crate::util::py_int(&v)? {
                        Some(v) => v,
                        None => crate::bail!("html: li value"),
                    };
                }
            }
            if !strip(self.dom.tail(li)).is_empty() {
                crate::bail!("html: li tail text");
            }
            let lidiv = self.wh("lidiv");
            let sub: Vec<Id> = if lidiv { self.own_lists(li) } else { self.dom.kids(li).filter(|&c| self.dom.is_el(c) && matches!(self.tg(c), t::UL | t::OL)).collect() };
            let clone = self.dom.deepcopy(li);
            self.dom.n[clone as usize].tail.clear();
            self.serialize_roundtrip(clone)?;
            let ck: Vec<Id> = self.dom.kids(clone).collect();
            for s in ck {
                if self.dom.is_el(s) && matches!(self.tg(s), t::UL | t::OL | t::TABLE) {
                    self.dom.drop_tree(s);
                }
            }
            if lidiv {
                for s in self.own_lists(clone) {
                    self.dom.drop_tree(s);
                }
            }
            let mut src_tbls = vec![];
            let litable = self.wh("litable");
            if litable {
                let deep = self.item_tables(clone);
                src_tbls = self.item_tables(li);
                for tb in deep {
                    self.dom.drop_tree(tb);
                }
            }
            if self.onh("looselist") {
                self.open_boxes(clone);
            }
            let mut pics: Vec<(Option<Id>, Id)> = vec![];
            if self.onh("lifig") {
                let found = self.item_pictures(clone)?;
                for &x in &found {
                    let mut top = x;
                    while let Some(p) = self.dom.par(top) {
                        if p == clone {
                            break;
                        }
                        top = p;
                    }
                    let mut s = Some(top);
                    while let Some(y) = s {
                        if self.dom.is_el(y) && matches!(self.tg(y), t::P | t::DIV | t::BLOCKQUOTE | t::PRE) {
                            break;
                        }
                        s = self.dom.prev_sib(y);
                    }
                    pics.push((s, x));
                }
                for &(_, x) in &pics {
                    if self.tg(x) == t::FIGURE {
                        self.dom.drop_tree(x);
                    }
                }
            }
            type Part = (String, Vec<Lk>, Option<String>, Option<Id>);
            let mut bc = vec![];
            if self.wh("licont") {
                for x in self.dom.kids(clone).collect::<Vec<_>>() {
                    if self.dom.is_el(x) && matches!(self.tg(x), t::P | t::DIV | t::BLOCKQUOTE | t::PRE) && !self.hidden(x)? {
                        bc.push(x);
                    }
                }
            }
            let mut lk = vec![];
            let mut conts: Vec<Part> = vec![];
            let txt: String;
            if !bc.is_empty() {
                let mut bt: Vec<Part> = vec![];
                for x in bc {
                    let mut l2 = vec![];
                    let cd = if self.on() { self.item_code(wk, x)? } else { None };
                    let (it, lang) = match cd {
                        Some((c, lang)) => (c, Some(lang)),
                        None => (self.inline_text(wk, x, &mut l2)?.replace('\n', " "), None),
                    };
                    bt.push((it, l2, lang, None));
                    bt.extend(pics.iter().filter(|p| p.0 == Some(x)).map(|p| ("\u{25a1}".to_string(), vec![], None, Some(p.1))));
                    self.dom.drop_tree(x);
                }
                let own = self.inline_text(wk, clone, &mut lk)?.replace('\n', " ");
                bt.retain(|t| !strip(&t.0).is_empty());
                if !strip(&own).is_empty() {
                    txt = own;
                } else {
                    lk = vec![];
                    match bt.iter().position(|t| !strip(&t.0).is_empty() && t.3.is_none()) {
                        Some(at) => {
                            let first = bt.remove(at);
                            txt = first.0.replace('\n', " ");
                            lk = first.1;
                        }
                        None => txt = String::new(),
                    }
                }
                conts = bt;
            } else {
                txt = self.inline_text(wk, clone, &mut lk)?.replace('\n', " ");
            }
            let mut all_conts: Vec<Part> = pics.iter().filter(|p| p.0.is_none()).map(|p| ("\u{25a1}".to_string(), vec![], None, Some(p.1))).collect();
            all_conts.extend(conts);
            let lab = if self.labels.is_some() {
                let labels = self.labels.as_mut().unwrap();
                labels.of(&self.dom, li, el, n, alone)?
            } else {
                None
            };
            let lv = level + ind.get(&li).copied().unwrap_or(0);
            if !strip(&txt).is_empty() {
                let b = match lab {
                    Some(lab) if !lab.is_empty() => {
                        let own = strip(&collapse_ws(&txt)).to_string();
                        let text = if own.starts_with(&lab) { own } else { format!("{} {}", lab, own) };
                        self.li_block(wk, &text, &lk, lv, false, "\u{2022}", false)
                    }
                    _ => {
                        let mark = if ordered { format!("{}.", numfmt(n, fmt)) } else { "\u{2022}".to_string() };
                        let text = if ordered { format!("{} {}", mark, txt) } else { txt };
                        self.li_block(wk, &text, &lk, lv, ordered, &mark, false)
                    }
                };
                self.vl_mark(b, li, level)?;
                if self.dom.attr(li, "data-atparser-toc").map_or(false, |v| !v.is_empty()) {
                    self.ir.set(b, crate::tir::sym::sym("_tocnest"), crate::tir::ir::Val::Bool(true));
                }
            }
            for (ct, clk, lang, pic) in all_conts {
                if let Some(p) = pic {
                    let d = self.dom.new_el(t::DIV, vec![]);
                    let c = self.dom.deepcopy(p);
                    self.dom.n[c as usize].tail.clear();
                    self.dom.append(d, c);
                    self.walk(wk, d, 0)?;
                    continue;
                }
                if !strip(&ct).is_empty() {
                    let b = self.li_block(wk, strip(&ct), &clk, lv, false, "", true);
                    if let Some(lang) = lang {
                        self.ir.set(b, TEXT, vs(&ct));
                        self.ir.set(b, PRE, Val::Bool(true));
                        self.ir.set(b, sym("fence"), vs(&lang));
                    }
                    self.vl_mark(b, li, level)?;
                }
            }
            let tbls = if litable { src_tbls } else { self.dom.kids(li).filter(|&c| self.dom.is_el(c) && self.tg(c) == t::TABLE).collect() };
            for c in tbls {
                if let Some(tb) = self.table(wk, c)? {
                    wk.blocks.push(tb);
                }
            }
            for s in sub {
                self.list(wk, s, level + 1 + ind.get(&li).copied().unwrap_or(0))?;
            }
        }
        Ok(())
    }
}

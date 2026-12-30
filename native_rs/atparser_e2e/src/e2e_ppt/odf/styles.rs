// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use super::OFl;
use crate::bail;
use crate::e2e_ppt::px::*;
use crate::rxp;
use crate::util::*;
use crate::xlsx::fmt::py_float;
use roxmltree::Node;
use std::cell::RefCell;
use std::collections::{HashMap, HashSet};

pub type N<'a> = Node<'a, 'static>;

pub fn ln<'a>(n: N<'a>) -> &'a str {
    n.tag_name().name()
}
pub fn at<'a>(n: N<'a>, name: &str) -> Option<&'a str> {
    for a in n.attributes() {
        if a.name() == name {
            return Some(a.value());
        }
    }
    None
}
pub fn atd<'a>(n: N<'a>, name: &str, d: &'a str) -> &'a str {
    at(n, name).unwrap_or(d)
}
pub fn att<'a>(n: N<'a>, name: &str) -> Option<&'a str> {
    at(n, name).filter(|s| !s.is_empty())
}
pub fn kids<'a>(n: N<'a>) -> Vec<N<'a>> {
    n.children().filter(|c| c.is_element()).collect()
}
pub fn kids_named<'a>(n: N<'a>, name: &str) -> Vec<N<'a>> {
    n.children().filter(|c| c.is_element() && ln(*c) == name).collect()
}
pub fn child<'a>(n: N<'a>, name: &str) -> Option<N<'a>> {
    n.children().find(|c| c.is_element() && ln(*c) == name)
}
pub fn desc<'a>(n: N<'a>, name: &str) -> Option<N<'a>> {
    n.descendants().find(|c| c.is_element() && ln(*c) == name)
}
pub fn iter_el<'a>(n: N<'a>) -> impl Iterator<Item = N<'a>> {
    n.descendants().filter(|c| c.is_element())
}
pub fn text_of(n: N) -> String {
    let mut s = String::new();
    for c in n.children() {
        if c.is_text() {
            s.push_str(c.text().unwrap_or(""));
        } else {
            break;
        }
    }
    s
}
pub fn tail_of(n: N) -> String {
    let mut s = String::new();
    let mut x = n.next_sibling();
    while let Some(t) = x {
        if t.is_text() {
            s.push_str(t.text().unwrap_or(""));
            x = t.next_sibling();
        } else {
            break;
        }
    }
    s
}
pub fn itertext(n: N) -> String {
    let mut s = String::new();
    for d in n.descendants() {
        if d.is_text() {
            s.push_str(d.text().unwrap_or(""));
        }
    }
    s
}
pub fn adict<'a>(n: N<'a>) -> HashMap<&'a str, &'a str> {
    let mut m = HashMap::new();
    for a in n.attributes() {
        m.entry(a.name()).or_insert(a.value());
    }
    m
}
pub fn int_or1(s: &str) -> R<i64> {
    if s.is_empty() {
        return Ok(1);
    }
    match py_int(s)? {
        Some(v) => Ok(v),
        None => bail!("valueerror int"),
    }
}
pub fn oint(n: N, name: &str) -> R<i64> {
    int_or1(atd(n, name, "1"))
}

pub fn length_pt(v: Option<&str>) -> R<f64> {
    let s = v.unwrap_or("");
    if s.is_empty() {
        return Ok(0.0);
    }
    if has_exotic_digit(s) {
        bail!("length unicode digit");
    }
    let b: Vec<char> = s.chars().collect();
    let mut i = 0;
    while i < b.len() && is_space(b[i]) {
        i += 1;
    }
    let mut j = i;
    if j < b.len() && b[j] == '-' {
        j += 1;
    }
    let mut k = j;
    while k < b.len() && (b[k].is_ascii_digit() || b[k] == '.') {
        k += 1;
    }
    if k == j {
        return Ok(0.0);
    }
    let num: String = b[i..k].iter().collect();
    let mut m = k;
    while m < b.len() && is_space(b[m]) {
        m += 1;
    }
    let rest: String = b[m..].iter().take(2).collect();
    let f = match rest.as_str() {
        "cm" => 28.3465,
        "mm" => 2.83465,
        "in" => 72.0,
        "pt" => 1.0,
        "pc" => 12.0,
        "px" => 0.75,
        _ => 1.0,
    };
    match py_float(&num)? {
        Some(x) => Ok(x * f),
        None => bail!("length float valueerror"),
    }
}
pub fn round1(x: f64) -> f64 {
    format!("{:.1}", x).parse::<f64>().unwrap_or(x)
}

#[derive(Clone, Default)]
pub struct SDef {
    pub parent: Option<String>,
    pub name: Option<String>,
    pub display: Option<String>,
    pub outline: Option<String>,
    pub auto: bool,
    pub size: Option<f64>,
    pub size_pct: Option<f64>,
    pub bold: Option<bool>,
    pub italic: Option<bool>,
    pub underline: Option<bool>,
    pub font: Option<String>,
    pub hidden: bool,
    pub sup: Option<bool>,
    pub caps: Option<bool>,
    pub left: Option<f64>,
    pub align: Option<String>,
    pub brk: Option<bool>,
    pub indent: Option<f64>,
    pub tabs: Option<Vec<(f64, char)>>,
    pub above: Option<f64>,
    pub below: Option<f64>,
    pub master: bool,
    pub fonta: Option<String>,
    pub gfill: Option<String>,
    pub gline: Option<String>,
    pub ganchor: Option<String>,
    pub bv: Option<[bool; 4]>,
    pub shade: Option<String>,
    pub colw: Option<f64>,
    pub rowh: Option<f64>,
    pub hidden_table: bool,
}
#[derive(Clone, PartialEq)]
pub enum Lvl {
    Num { fmt: String, prefix: String, suffix: String, start: i64, disp: i64 },
    Bullet(String),
}
#[derive(Clone)]
pub struct Rs {
    pub size: f64,
    pub bold: bool,
    pub italic: bool,
    pub font: String,
    pub fonta: String,
    pub underline: bool,
    pub hidden: bool,
    pub caps: bool,
    pub sup: bool,
}
#[derive(Clone, Default)]
pub struct Ov {
    pub size: Option<f64>,
    pub bold: Option<bool>,
    pub italic: Option<bool>,
    pub font: Option<String>,
    pub fonta: Option<String>,
    pub hidden: bool,
    pub underline: Option<bool>,
    pub caps: Option<bool>,
    pub sup: Option<bool>,
}
type Key = Option<String>;
pub struct Styles {
    pub units: bool,
    pub st: HashMap<Key, SDef>,
    pub lists: HashMap<Key, HashMap<i64, Lvl>>,
    pub nofmt: HashSet<(Key, i64)>,
    pub default_size: f64,
    pub default_bold: bool,
    pub tab_every: f64,
    pub listedge: HashMap<(Key, i64), f64>,
    rc: RefCell<HashMap<Key, Rs>>,
    oc: RefCell<HashMap<Key, Ov>>,
}

const BOLDS: [&str; 5] = ["bold", "600", "700", "800", "900"];

impl Styles {
    pub fn new(roots: &[Option<N>], units: bool, f: &OFl) -> R<Styles> {
        let mut s = Styles { units, st: HashMap::new(), lists: HashMap::new(), nofmt: HashSet::new(), default_size: 12.0, default_bold: false, tab_every: 36.0, listedge: HashMap::new(), rc: RefCell::new(HashMap::new()), oc: RefCell::new(HashMap::new()) };
        for root in roots {
            let root = match root {
                Some(r) => *r,
                None => continue,
            };
            for o in iter_el(root) {
                let n = ln(o);
                if n == "outline-level-style" {
                    if att(o, "num-format").is_some() {
                        oint(o, "level")?;
                        oint(o, "start-value")?;
                        oint(o, "display-levels")?;
                    }
                }
            }
            let mut auto_ids: HashSet<roxmltree::NodeId> = HashSet::new();
            for a in iter_el(root) {
                if ln(a) == "automatic-styles" {
                    for x in a.children().filter(|c| c.is_element()) {
                        auto_ids.insert(x.id());
                    }
                }
            }
            for st in iter_el(root) {
                let n = ln(st);
                if n == "style" {
                    s.add_style(st, auto_ids.contains(&st.id()), f)?;
                } else if n == "default-style" {
                    if at(st, "family") == Some("paragraph") {
                        if let Some(dp) = child(st, "paragraph-properties") {
                            if let Some(v) = att(dp, "tab-stop-distance") {
                                let x = length_pt(Some(v))?;
                                if x != 0.0 {
                                    s.tab_every = x;
                                }
                            }
                        }
                        if let Some(tp) = child(st, "text-properties") {
                            let fs = atd(tp, "font-size", "");
                            if fs.ends_with("pt") {
                                s.default_size = length_pt(Some(fs))?;
                            }
                            if f.defbold && at(tp, "font-weight").map_or(false, |w| BOLDS.contains(&w)) {
                                s.default_bold = true;
                            }
                        }
                    }
                } else if n == "list-style" {
                    let mut lv: HashMap<i64, Lvl> = HashMap::new();
                    for l in kids(st) {
                        let k = oint(l, "level")?;
                        let ln_ = ln(l);
                        if matches!(ln_, "list-level-style-number" | "list-level-style-bullet" | "list-level-style-image") {
                            if let Some(lp) = child(l, "list-level-properties") {
                                let la = child(lp, "list-level-label-alignment");
                                let key = (at(st, "name").map(String::from), k);
                                if let Some(m) = la.and_then(|la| at(la, "margin-left")) {
                                    s.listedge.insert(key, length_pt(Some(m))?);
                                } else if at(lp, "space-before").is_some() || at(lp, "min-label-width").is_some() {
                                    let v = length_pt(Some(att(lp, "space-before").unwrap_or("0")))? + length_pt(Some(att(lp, "min-label-width").unwrap_or("0")))?;
                                    s.listedge.insert(key, v);
                                }
                            }
                        }
                        if ln_ == "list-level-style-number" {
                            if at(l, "num-format") == Some("") && !(att(l, "num-prefix").is_some() || att(l, "num-suffix").is_some()) {
                                s.nofmt.insert((at(st, "name").map(String::from), k));
                            }
                            let fmt = att(l, "num-format").unwrap_or("1").to_string();
                            let prefix = att(l, "num-prefix").unwrap_or("").to_string();
                            let suffix = att(l, "num-suffix").unwrap_or("").to_string();
                            let start = oint(l, "start-value")?;
                            let disp = oint(l, "display-levels")?;
                            lv.insert(k, Lvl::Num { fmt, prefix, suffix, start, disp });
                        } else if ln_ == "list-level-style-bullet" {
                            lv.insert(k, Lvl::Bullet(att(l, "bullet-char").unwrap_or("•").to_string()));
                        }
                    }
                    s.lists.insert(at(st, "name").map(String::from), lv);
                }
            }
        }
        Ok(s)
    }

    fn add_style(&mut self, sn: N, auto: bool, f: &OFl) -> R<()> {
        let sa = adict(sn);
        let mut ks: HashMap<&str, N> = HashMap::new();
        for c in kids(sn) {
            ks.entry(ln(c)).or_insert(c);
        }
        let truthy = |x: Option<&&str>| -> Option<String> { x.filter(|v| !v.is_empty()).map(|v| v.to_string()) };
        let name = sa.get("name").map(|x| x.to_string());
        let display = match truthy(sa.get("display-name")) {
            Some(d) => Some(d),
            None => name.clone(),
        };
        let mut d = SDef { parent: sa.get("parent-style-name").map(|x| x.to_string()), name: name.clone(), display, outline: sa.get("default-outline-level").map(|x| x.to_string()), auto, ..Default::default() };
        if let Some(tp) = ks.get("text-properties") {
            let tpa = adict(*tp);
            let fs = truthy(tpa.get("font-size"));
            if let Some(fsv) = fs.as_deref().filter(|x| x.ends_with("pt")) {
                d.size = Some(length_pt(Some(fsv))?);
            } else if self.units && rxp!(r"\s*[\d.]+\s*(in|cm|mm|pc)").full(fs.as_deref().unwrap_or(""))? {
                d.size = Some(round1(length_pt(fs.as_deref())?));
            } else if let Some(fsv) = fs.as_deref().filter(|x| x.ends_with('%')) {
                match py_float(&fsv[..fsv.len() - 1])? {
                    Some(v) => d.size_pct = Some(v),
                    None => bail!("size pct valueerror"),
                }
            }
            if let Some(w) = truthy(tpa.get("font-weight")) {
                d.bold = Some(BOLDS.contains(&w.as_str()));
            }
            if let Some(w) = truthy(tpa.get("font-style")) {
                d.italic = Some(w == "italic");
            }
            if let Some(w) = truthy(tpa.get("text-underline-style")) {
                d.underline = Some(w != "none");
            }
            if let Some(w) = truthy(tpa.get("font-name")) {
                d.font = Some(w);
            }
            if let Some(w) = truthy(tpa.get("font-name-asian")) {
                d.fonta = Some(w);
            }
            if tpa.get("display") == Some(&"none") {
                d.hidden = true;
            }
            let tp_s = tpa.get("text-position").copied().unwrap_or("");
            if let Some(tok) = tp_s.split(is_space).find(|x| !x.is_empty()) {
                let mut sup = tok == "super";
                if !sup && rxp!(r"\d+(\.\d+)?%$").is_match(tok)? {
                    if has_exotic_digit(tok) {
                        bail!("sup unicode digit");
                    }
                    match py_float(&tok[..tok.len() - 1])? {
                        Some(v) => sup = v > 0.0,
                        None => bail!("sup valueerror"),
                    }
                }
                d.sup = Some(sup);
            }
            let tt = truthy(tpa.get("text-transform"));
            let fv = truthy(tpa.get("font-variant"));
            if (tt.is_some() || fv.is_some()) && f.odtscaps {
                if let Some(t) = &tt {
                    d.caps = Some(t == "uppercase");
                }
            } else if tt.is_some() || fv.is_some() {
                d.caps = Some(tt.as_deref() == Some("uppercase") || fv.as_deref() == Some("small-caps"));
            }
        }
        if let Some(pp) = ks.get("paragraph-properties") {
            let ppa = adict(*pp);
            if let Some(ts) = child(*pp, "tab-stops") {
                let mut v: Vec<(f64, char)> = vec![];
                for t in kids(ts) {
                    let k = match at(t, "type") {
                        Some("center") => 'c',
                        Some("right") => 'r',
                        Some("char") => 'd',
                        _ => 'l',
                    };
                    let p = (length_pt(Some(at(t, "position").unwrap_or("0")))?, k);
                    if !v.contains(&p) {
                        v.push(p);
                    }
                }
                d.tabs = Some(v);
            }
            let m = truthy(ppa.get("margin-left")).or_else(|| truthy(ppa.get("margin-start"))).or_else(|| truthy(ppa.get("margin")));
            if f.odtinherit {
                if let Some(m) = &m {
                    d.left = Some(length_pt(Some(m))?);
                }
                d.align = ppa.get("text-align").map(|x| x.to_string());
                d.brk = truthy(ppa.get("break-before")).map(|x| x == "page");
                if let Some(x) = truthy(ppa.get("text-indent")) {
                    d.indent = Some(length_pt(Some(&x))?);
                }
            } else {
                d.left = Some(length_pt(Some(m.as_deref().unwrap_or("0")))?);
                d.align = Some(ppa.get("text-align").copied().unwrap_or("").to_string());
                d.brk = Some(ppa.get("break-before") == Some(&"page"));
                d.indent = Some(length_pt(Some(truthy(ppa.get("text-indent")).as_deref().unwrap_or("0")))?);
            }
            for (side, slot) in [("margin-top", 0), ("margin-bottom", 1)] {
                if let Some(v) = truthy(ppa.get(side)).or_else(|| truthy(ppa.get("margin"))) {
                    if !v.ends_with('%') {
                        let x = Some(length_pt(Some(&v))?);
                        if slot == 0 {
                            d.above = x;
                        } else {
                            d.below = x;
                        }
                    }
                }
            }
        }
        if truthy(sa.get("master-page-name")).is_some() {
            d.master = true;
        }
        if self.units {
            if let Some(gp) = ks.get("graphic-properties") {
                let ga = adict(*gp);
                d.gfill = ga.get("fill").map(|x| x.to_string());
                d.gline = ga.get("stroke").map(|x| x.to_string());
                d.ganchor = ga.get("textarea-vertical-align").map(|x| x.to_string());
            }
        }
        if let Some(tcp) = ks.get("table-cell-properties") {
            let tcpa = adict(*tcp);
            let mut bv = [false; 4];
            for (i, side) in ["left", "right", "top", "bottom"].iter().enumerate() {
                let b = truthy(tcpa.get(format!("border-{}", side).as_str())).or_else(|| tcpa.get("border").map(|x| x.to_string()));
                bv[i] = match b {
                    None => false,
                    Some(b) => !b.contains("none") && !b.contains("hidden") && !rxp!(r"\s*0+(\.0+)?(pt|cm|mm|in|px)?\s").is_match(&format!("{} ", b))?,
                };
            }
            if truthy(tcpa.get("border")).is_some() || truthy(tcpa.get("border-left")).is_some() {
                d.bv = Some(bv);
            }
            let bg = tcpa.get("background-color").filter(|x| !x.is_empty()).map(|x| x.to_lowercase()).unwrap_or_default();
            if !bg.is_empty() && !["transparent", "#ffffff", "#fff", "white"].contains(&bg.as_str()) {
                d.shade = Some(bg);
            }
        }
        if let Some(tcol) = ks.get("table-column-properties") {
            if let Some(w) = att(*tcol, "column-width") {
                d.colw = Some(length_pt(Some(w))?);
            }
        }
        if let Some(trp) = ks.get("table-row-properties") {
            if let Some(w) = att(*trp, "row-height") {
                d.rowh = Some(length_pt(Some(w))?);
            }
        }
        if let Some(tbp) = ks.get("table-properties") {
            if at(*tbp, "display") == Some("false") {
                d.hidden_table = true;
            }
        }
        self.st.insert(name, d);
        Ok(())
    }

    fn chain(&self, name: &Key) -> Vec<&SDef> {
        let mut out = vec![];
        let mut seen: HashSet<String> = HashSet::new();
        let mut cur = name.clone();
        loop {
            let n = match &cur {
                Some(n) if !n.is_empty() => n.clone(),
                _ => break,
            };
            let d = match self.st.get(&Some(n.clone())) {
                Some(d) => d,
                None => break,
            };
            if !seen.insert(n) {
                break;
            }
            out.push(d);
            cur = d.parent.clone();
        }
        out
    }
    pub fn resolve(&self, name: &Key) -> Rs {
        if let Some(r) = self.rc.borrow().get(name) {
            return r.clone();
        }
        let mut out = Rs { size: self.default_size, bold: self.default_bold, italic: false, font: String::new(), fonta: String::new(), underline: false, hidden: false, caps: false, sup: false };
        for s in self.chain(name).into_iter().rev() {
            if let Some(v) = s.size {
                out.size = v;
            }
            if let Some(v) = s.bold {
                out.bold = v;
            }
            if let Some(v) = s.italic {
                out.italic = v;
            }
            if let Some(v) = &s.font {
                out.font = v.clone();
            }
            if let Some(v) = &s.fonta {
                out.fonta = v.clone();
            }
            if s.hidden {
                out.hidden = true;
            }
            if let Some(v) = s.underline {
                out.underline = v;
            }
            if let Some(v) = s.caps {
                out.caps = v;
            }
            if let Some(v) = s.sup {
                out.sup = v;
            }
            if let Some(p) = s.size_pct {
                out.size = out.size * p / 100.0;
            }
        }
        self.rc.borrow_mut().insert(name.clone(), out.clone());
        out
    }
    pub fn overlay(&self, name: &Key) -> Ov {
        if let Some(r) = self.oc.borrow().get(name) {
            return r.clone();
        }
        let mut out = Ov::default();
        for s in self.chain(name).into_iter().rev() {
            if let Some(v) = s.size {
                out.size = Some(v);
            }
            if let Some(v) = s.bold {
                out.bold = Some(v);
            }
            if let Some(v) = s.italic {
                out.italic = Some(v);
            }
            if let Some(v) = &s.font {
                out.font = Some(v.clone());
            }
            if let Some(v) = &s.fonta {
                out.fonta = Some(v.clone());
            }
            if s.hidden {
                out.hidden = true;
            }
            if let Some(v) = s.underline {
                out.underline = Some(v);
            }
            if let Some(v) = s.caps {
                out.caps = Some(v);
            }
            if let Some(v) = s.sup {
                out.sup = Some(v);
            }
            if let (Some(p), Some(sz)) = (s.size_pct, out.size) {
                out.size = Some(sz * p / 100.0);
            }
        }
        self.oc.borrow_mut().insert(name.clone(), out.clone());
        out
    }
    pub fn prop<T>(&self, name: &Key, g: impl Fn(&SDef) -> Option<T>) -> Option<T> {
        for s in self.chain(name) {
            if let Some(v) = g(s) {
                return Some(v);
            }
        }
        None
    }
    pub fn p_indent(&self, n: &Key) -> Option<f64> {
        self.prop(n, |s| s.indent)
    }
    pub fn p_size(&self, n: &Key) -> Option<f64> {
        self.prop(n, |s| s.size)
    }
    pub fn p_left(&self, n: &Key) -> Option<f64> {
        self.prop(n, |s| s.left)
    }
    pub fn p_align(&self, n: &Key) -> Option<String> {
        self.prop(n, |s| s.align.clone())
    }
    pub fn p_display(&self, n: &Key) -> Option<String> {
        self.prop(n, |s| s.display.clone())
    }
    pub fn p_break(&self, n: &Key) -> bool {
        self.prop(n, |s| s.brk).unwrap_or(false)
    }
    pub fn p_outline(&self, n: &Key) -> Option<String> {
        self.prop(n, |s| s.outline.clone())
    }
    pub fn p_bv(&self, n: &Key) -> Option<[bool; 4]> {
        self.prop(n, |s| s.bv)
    }
    pub fn p_shade(&self, n: &Key) -> Option<String> {
        self.prop(n, |s| s.shade.clone())
    }
    pub fn p_colw(&self, n: &Key) -> Option<f64> {
        self.prop(n, |s| s.colw)
    }
    pub fn p_hidden_table(&self, n: &Key) -> bool {
        self.prop(n, |s| if s.hidden_table { Some(true) } else { None }).unwrap_or(false)
    }
}

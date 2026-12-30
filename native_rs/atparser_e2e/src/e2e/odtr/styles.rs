// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use crate::bail;
use crate::styles::numfmt_fmt;
use crate::util::{is_space, py_int, strip, R};
use super::fxml::{attr, ln, N};
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

pub fn pyfloat(s: &str) -> R<f64> {
    let t = strip(s);
    if t.is_empty() || !t.bytes().all(|b| b.is_ascii_digit() || matches!(b, b'.' | b'e' | b'E' | b'+' | b'-')) {
        bail!("odt: float");
    }
    match t.parse::<f64>() {
        Ok(x) => Ok(x),
        Err(_) => bail!("odt: float ValueError"),
    }
}

pub fn length_pt(v: Option<&str>) -> R<f64> {
    let v = match v {
        None => return Ok(0.0),
        Some(v) => v,
    };
    if !v.is_ascii() {
        if v.chars().any(|c| !c.is_ascii() && (crate::unitab::is_nd(c) || is_space(c))) {
            bail!("odt: length non-ascii");
        }
    }
    let b = v.as_bytes();
    let mut i = 0;
    while i < b.len() && is_space(b[i] as char) {
        i += 1;
    }
    let st = i;
    if i < b.len() && b[i] == b'-' {
        i += 1;
    }
    let ds = i;
    while i < b.len() && (b[i].is_ascii_digit() || b[i] == b'.') {
        i += 1;
    }
    if i == ds {
        return Ok(0.0);
    }
    let x: f64 = match v[st..i].parse::<f64>() {
        Ok(x) => x,
        Err(_) => bail!("odt: float ValueError"),
    };
    while i < b.len() && is_space(b[i] as char) {
        i += 1;
    }
    let rest = &v[i..];
    let f = if rest.starts_with("cm") {
        28.3465
    } else if rest.starts_with("mm") {
        2.83465
    } else if rest.starts_with("in") {
        72.0
    } else if rest.starts_with("pt") {
        1.0
    } else if rest.starts_with("pc") {
        12.0
    } else if rest.starts_with("px") {
        0.75
    } else {
        1.0
    };
    Ok(x * f)
}

pub fn pint(v: Option<&str>, dflt: i64) -> R<i64> {
    match v {
        None | Some("") => Ok(dflt),
        Some(s) => match py_int(s)? {
            Some(i) => Ok(i),
            None => bail!("odt: int ValueError"),
        },
    }
}

pub fn rx4_match(b: &str) -> R<bool> {
    if !b.is_ascii() {
        bail!("odt: border non-ascii");
    }
    let t = format!("{} ", b);
    let by = t.as_bytes();
    let ws = |c: u8| matches!(c, b' ' | b'\t' | b'\n' | b'\r' | 0x0b | 0x0c | 0x1c..=0x1f);
    let mut i = 0;
    while i < by.len() && ws(by[i]) {
        i += 1;
    }
    let z0 = i;
    while i < by.len() && by[i] == b'0' {
        i += 1;
    }
    if i == z0 {
        return Ok(false);
    }
    for zend in (z0 + 1..=i).rev() {
        let mut dots = vec![zend];
        if zend < by.len() && by[zend] == b'.' {
            let mut k = zend + 1;
            let k0 = k;
            while k < by.len() && by[k] == b'0' {
                k += 1;
            }
            for e in (k0 + 1..=k).rev() {
                dots.insert(0, e);
            }
        }
        for &d in &dots {
            let mut ends = vec![d];
            for u in ["pt", "cm", "mm", "in", "px"] {
                if by[d..].starts_with(u.as_bytes()) {
                    ends.insert(0, d + 2);
                }
            }
            for &e in &ends {
                if e < by.len() && ws(by[e]) {
                    return Ok(true);
                }
            }
        }
    }
    Ok(false)
}

#[derive(Default, Clone)]
pub struct St {
    pub parent: Option<Rc<str>>,
    pub display: Option<Rc<str>>,
    pub outline: Option<Rc<str>>,
    pub auto: bool,
    pub size: Option<f64>,
    pub size_pct: Option<f64>,
    pub bold: Option<bool>,
    pub italic: Option<bool>,
    pub underline: Option<bool>,
    pub font: Option<Rc<str>>,
    pub hidden: bool,
    pub sup: Option<bool>,
    pub caps: Option<bool>,
    pub left: Option<f64>,
    pub align: Option<Rc<str>>,
    pub brk: Option<bool>,
    pub bv: Option<[bool; 4]>,
    pub shade: Option<Rc<str>>,
    pub colw: Option<f64>,
    pub fonta: Option<Rc<str>>,
    pub tabs: Option<Rc<Vec<(f64, char)>>>,
    pub indent: Option<f64>,
    pub above: Option<f64>,
    pub below: Option<f64>,
    pub master: bool,
}

#[derive(Clone)]
pub struct Res {
    pub size: f64,
    pub bold: bool,
    pub italic: bool,
    pub font: Rc<str>,
    pub fonta: Option<Rc<str>>,
    pub underline: bool,
    pub hidden: bool,
    pub caps: bool,
    pub sup: bool,
}
#[derive(Clone, Default)]
pub struct Ov {
    pub font: Option<Rc<str>>,
    pub fonta: Option<Rc<str>>,
    pub size: Option<f64>,
    pub bold: Option<bool>,
    pub italic: Option<bool>,
    pub underline: Option<bool>,
    pub hidden: Option<bool>,
    pub caps: Option<bool>,
    pub sup: Option<bool>,
}

#[derive(Clone)]
pub enum LvS {
    Num { fmt: Rc<str>, prefix: Rc<str>, suffix: Rc<str>, start: i64, disp: i64 },
    Bullet(Rc<str>),
}
impl LvS {
    pub fn key(&self) -> String {
        match self {
            LvS::Num { fmt, prefix, suffix, start, disp } => format!("n|{}|{}|{}|{}|{}", fmt, prefix, suffix, start, disp),
            LvS::Bullet(c) => format!("b|{}", c),
        }
    }
}

#[derive(Default)]
pub struct Flags {
    pub caps: bool,
    pub odtscaps: bool,
    pub defbold: bool,
    pub inherit: bool,
    pub builtin: bool,
}

pub struct Styles {
    pub st: HashMap<Rc<str>, St>,
    pub st_none: Option<St>,
    pub lists: HashMap<Option<Rc<str>>, HashMap<i64, LvS>>,
    pub default_size: f64,
    pub default_bold: bool,
    pub outline: HashMap<i64, (Rc<str>, Rc<str>, Rc<str>, i64, i64)>,
    pub lsn: HashSet<Rc<str>>,
    pub nodigit: HashSet<(Option<Rc<str>>, i64)>,
    pub tab_every: f64,
    rc: HashMap<String, Rc<Res>>,
    oc: HashMap<String, Ov>,
}

fn rs(s: &str) -> Rc<str> {
    Rc::from(s)
}
const BOLDS: [&str; 5] = ["bold", "600", "700", "800", "900"];

impl Styles {
    pub fn build(roots: &[Option<N>], fl: &Flags) -> R<Styles> {
        let mut s = Styles {
            st: HashMap::new(),
            st_none: None,
            lists: HashMap::new(),
            default_size: 12.0,
            default_bold: false,
            outline: HashMap::new(),
            lsn: HashSet::new(),
            nodigit: HashSet::new(),
            tab_every: 36.0,
            rc: HashMap::new(),
            oc: HashMap::new(),
        };
        for root in roots.iter().flatten() {
            for o in root.descendants() {
                if !o.is_element() {
                    continue;
                }
                match ln(o) {
                    "outline-level-style" => {
                        if let Some(f) = attr(Some(o), "num-format") {
                            if !f.is_empty() {
                                let lvl = pint(attr(Some(o), "level"), 1)?;
                                s.outline.insert(
                                    lvl,
                                    (rs(f), rs(attr(Some(o), "num-prefix").unwrap_or("")), rs(attr(Some(o), "num-suffix").unwrap_or("")), pint(attr(Some(o), "start-value"), 1)?, pint(attr(Some(o), "display-levels"), 1)?),
                                );
                            }
                        }
                    }
                    "style" => {
                        if let Some(l) = attr(Some(o), "list-style-name") {
                            if !l.is_empty() {
                                if let Some(nm) = attr(Some(o), "name") {
                                    s.lsn.insert(rs(nm));
                                }
                            }
                        }
                        s.style(o, fl)?;
                    }
                    "default-style" => {
                        if attr(Some(o), "family") == Some("paragraph") {
                            if let Some(dp) = o.children().find(|c| c.is_element() && ln(*c) == "paragraph-properties") {
                                if let Some(d) = attr(Some(dp), "tab-stop-distance").filter(|x| !x.is_empty()) {
                                    let v = length_pt(Some(d))?;
                                    if v != 0.0 {
                                        s.tab_every = v;
                                    }
                                }
                            }
                            if let Some(tp) = o.children().find(|c| c.is_element() && ln(*c) == "text-properties") {
                                if let Some(fs) = attr(Some(tp), "font-size") {
                                    if fs.ends_with("pt") {
                                        s.default_size = length_pt(Some(fs))?;
                                    }
                                }
                                if fl.defbold {
                                    if let Some(w) = attr(Some(tp), "font-weight") {
                                        if BOLDS.contains(&w) {
                                            s.default_bold = true;
                                        }
                                    }
                                }
                            }
                        }
                    }
                    "list-style" => {
                        let mut lv: HashMap<i64, LvS> = HashMap::new();
                        for l in o.children().filter(|c| c.is_element()) {
                            let k = pint(attr(Some(l), "level"), 1)?;
                            match ln(l) {
                                "list-level-style-number" => {
                                    if attr(Some(l), "num-format") == Some("") {
                                        s.nodigit.insert((attr(Some(o), "name").map(rs), k));
                                    }
                                    let nf = match attr(Some(l), "num-format") {
                                        None | Some("") => "1",
                                        Some(x) => x,
                                    };
                                    lv.insert(
                                        k,
                                        LvS::Num {
                                            fmt: rs(nf),
                                            prefix: rs(attr(Some(l), "num-prefix").unwrap_or("")),
                                            suffix: rs(attr(Some(l), "num-suffix").unwrap_or("")),
                                            start: pint(attr(Some(l), "start-value"), 1)?,
                                            disp: pint(attr(Some(l), "display-levels"), 1)?,
                                        },
                                    );
                                }
                                "list-level-style-bullet" => {
                                    let bc = match attr(Some(l), "bullet-char") {
                                        None | Some("") => "•",
                                        Some(x) => x,
                                    };
                                    lv.insert(k, LvS::Bullet(rs(bc)));
                                }
                                _ => {}
                            }
                        }
                        s.lists.insert(attr(Some(o), "name").map(rs), lv);
                    }
                    _ => {}
                }
            }
        }
        if fl.builtin {
            for (name, size, bold) in [("Title", 28.0, true), ("Subtitle", 18.0, false)] {
                if !s.st.contains_key(name) {
                    let d = St { display: Some(rs(name)), size: Some(size), bold: Some(bold), italic: Some(false), align: Some(rs("center")), ..Default::default() };
                    s.st.insert(rs(name), d);
                }
            }
        }
        Ok(s)
    }

    fn style(&mut self, s: N, fl: &Flags) -> R<()> {
        let mut d = St::default();
        let mut tp = None;
        let mut pp = None;
        let mut tcp = None;
        let mut tcol = None;
        for c in s.children().filter(|c| c.is_element()) {
            let slot = match ln(c) {
                "text-properties" => &mut tp,
                "paragraph-properties" => &mut pp,
                "table-cell-properties" => &mut tcp,
                "table-column-properties" => &mut tcol,
                _ => continue,
            };
            if slot.is_none() {
                *slot = Some(c);
            }
        }
        let name = attr(Some(s), "name");
        d.parent = attr(Some(s), "parent-style-name").map(rs);
        d.display = match attr(Some(s), "display-name") {
            Some(x) if !x.is_empty() => Some(rs(x)),
            _ => name.map(rs),
        };
        d.outline = attr(Some(s), "default-outline-level").map(rs);
        d.auto = s.parent().map_or(false, |p| p.is_element() && ln(p) == "automatic-styles");
        if let Some(tp) = tp {
            let a = |k: &str| attr(Some(tp), k);
            if let Some(fs) = a("font-size") {
                if fs.ends_with("pt") {
                    d.size = Some(length_pt(Some(fs))?);
                } else if fs.ends_with('%') {
                    d.size_pct = Some(pyfloat(&fs[..fs.len() - 1])?);
                }
            }
            if let Some(w) = a("font-weight") {
                if !w.is_empty() {
                    d.bold = Some(BOLDS.contains(&w));
                }
            }
            if let Some(w) = a("font-style") {
                if !w.is_empty() {
                    d.italic = Some(w == "italic");
                }
            }
            if let Some(w) = a("text-underline-style") {
                if !w.is_empty() {
                    d.underline = Some(w != "none");
                }
            }
            if let Some(w) = a("font-name") {
                if !w.is_empty() {
                    d.font = Some(rs(w));
                }
            }
            if let Some(w) = a("font-name-asian") {
                if !w.is_empty() {
                    d.fonta = Some(rs(w));
                }
            }
            if a("display") == Some("none") {
                d.hidden = true;
            }
            if let Some(tpos) = a("text-position") {
                if let Some(t0) = tpos.split(is_space).find(|x| !x.is_empty()) {
                    let mut sup = t0 == "super";
                    if !sup {
                        if t0.chars().any(|c| !c.is_ascii() && crate::unitab::is_nd(c)) {
                            bail!("odt: text-position unicode digit");
                        }
                        let b = t0.as_bytes();
                        let mut i = 0;
                        while i < b.len() && b[i].is_ascii_digit() {
                            i += 1;
                        }
                        if i > 0 {
                            if i < b.len() && b[i] == b'.' {
                                let mut k = i + 1;
                                while k < b.len() && b[k].is_ascii_digit() {
                                    k += 1;
                                }
                                if k > i + 1 {
                                    i = k;
                                }
                            }
                            if i + 1 == b.len() && b[i] == b'%' {
                                sup = pyfloat(&t0[..t0.len() - 1])? > 0.0;
                            }
                        }
                    }
                    self.sup_set(&mut d, sup);
                }
            }
            let tt = a("text-transform");
            let fv = a("font-variant");
            let ttb = tt.map_or(false, |x| !x.is_empty());
            let fvb = fv.map_or(false, |x| !x.is_empty());
            if (ttb || fvb) && fl.odtscaps {
                if ttb {
                    d.caps = Some(tt == Some("uppercase"));
                }
            } else if ttb || fvb {
                d.caps = Some(tt == Some("uppercase") || fv == Some("small-caps"));
            }
        }
        if let Some(pp) = pp {
            let a = |k: &str| attr(Some(pp), k);
            let ne = |k: &str| a(k).filter(|x| !x.is_empty());
            if let Some(ts) = pp.children().find(|c| c.is_element() && ln(*c) == "tab-stops") {
                let mut v: Vec<(f64, char)> = vec![];
                for t in ts.children().filter(|c| c.is_element()) {
                    let kind = match attr(Some(t), "type") {
                        Some("center") => 'c',
                        Some("right") => 'r',
                        Some("char") => 'd',
                        _ => 'l',
                    };
                    let at = (length_pt(Some(attr(Some(t), "position").unwrap_or("0")))?, kind);
                    if !v.contains(&at) {
                        if v.len() >= 256 {
                            bail!("odt: many tab stops");
                        }
                        v.push(at);
                    }
                }
                d.tabs = Some(Rc::new(v));
            }
            let ml = ne("margin-left").or_else(|| ne("margin-start")).or_else(|| ne("margin"));
            if ml.is_none() && a("margin") == Some("") {
                bail!("odt: empty margin");
            }
            if fl.inherit {
                if let Some(x) = ml {
                    d.left = Some(length_pt(Some(x))?);
                }
                d.align = a("text-align").map(rs);
                d.brk = a("break-before").map(|x| x == "page");
                if let Some(x) = a("text-indent") {
                    d.indent = Some(if x.is_empty() { 0.0 } else { length_pt(Some(x))? });
                }
            } else {
                d.left = Some(length_pt(Some(ml.unwrap_or("0")))?);
                d.align = Some(rs(a("text-align").unwrap_or("")));
                d.brk = Some(a("break-before") == Some("page"));
                d.indent = Some(length_pt(Some(ne("text-indent").unwrap_or("0")))?);
            }
            if let Some(x) = ne("margin-top").or_else(|| ne("margin")).filter(|x| !x.ends_with('%')) {
                d.above = Some(length_pt(Some(x))?);
            }
            if let Some(x) = ne("margin-bottom").or_else(|| ne("margin")).filter(|x| !x.ends_with('%')) {
                d.below = Some(length_pt(Some(x))?);
            }
        }
        d.master = attr(Some(s), "master-page-name").map_or(false, |x| !x.is_empty());
        if let Some(tcp) = tcp {
            let a = |k: &str| attr(Some(tcp), k);
            let mut bv = [false; 4];
            for (i, side) in ["left", "right", "top", "bottom"].iter().enumerate() {
                let k = format!("border-{}", side);
                let b = match a(&k) {
                    Some(x) if !x.is_empty() => Some(x),
                    _ => a("border"),
                };
                bv[i] = match b {
                    None => false,
                    Some(b) => !b.contains("none") && !b.contains("hidden") && !rx4_match(b)?,
                };
            }
            let t1 = a("border").map_or(false, |x| !x.is_empty());
            let t2 = a("border-left").map_or(false, |x| !x.is_empty());
            d.bv = if t1 || t2 { Some(bv) } else { None };
            let bg = a("background-color").unwrap_or("").to_lowercase();
            if !bg.is_empty() && !matches!(bg.as_str(), "transparent" | "#ffffff" | "#fff" | "white") {
                d.shade = Some(rs(&bg));
            }
        }
        if let Some(tcol) = tcol {
            if let Some(w) = attr(Some(tcol), "column-width") {
                if !w.is_empty() {
                    d.colw = Some(length_pt(Some(w))?);
                }
            }
        }
        match name {
            Some(n) => {
                self.st.insert(rs(n), d);
            }
            None => self.st_none = Some(d),
        }
        Ok(())
    }
    fn sup_set(&self, d: &mut St, v: bool) {
        d.sup = Some(v);
    }

    #[inline]
    pub fn get(&self, name: Option<&str>) -> Option<&St> {
        match name {
            Some(n) => self.st.get(n),
            None => self.st_none.as_ref(),
        }
    }
    pub fn contains(&self, name: Option<&str>) -> bool {
        self.get(name).is_some()
    }

    fn chain<'s>(&'s self, name: Option<&str>) -> Vec<&'s St> {
        let mut out: Vec<&St> = vec![];
        let mut seen: Vec<&str> = vec![];
        let mut cur: Option<&str> = name;
        loop {
            let n = match cur {
                Some(n) if !n.is_empty() => n,
                _ => break,
            };
            if seen.contains(&n) {
                break;
            }
            let s = match self.st.get(n) {
                Some(s) => s,
                None => break,
            };
            seen.push(n);
            out.push(s);
            cur = s.parent.as_deref();
        }
        out
    }

    pub fn resolve(&mut self, name: Option<&str>) -> Rc<Res> {
        let key = name.unwrap_or("");
        if let Some(r) = self.rc.get(key) {
            return r.clone();
        }
        let r = Rc::new(self.resolve0(name));
        self.rc.insert(key.to_string(), r.clone());
        r
    }
    fn resolve0(&self, name: Option<&str>) -> Res {
        let mut out = Res { size: self.default_size, bold: self.default_bold, italic: false, font: rs(""), fonta: None, underline: false, hidden: false, caps: false, sup: false };
        let ch = self.chain(name);
        for s in ch.iter().rev() {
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
                out.fonta = Some(v.clone());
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
        out
    }
    pub fn overlay(&mut self, name: &str) -> Ov {
        if let Some(o) = self.oc.get(name) {
            return o.clone();
        }
        let o = self.overlay0(name);
        self.oc.insert(name.to_string(), o.clone());
        o
    }
    fn overlay0(&self, name: &str) -> Ov {
        let mut out = Ov::default();
        let ch = self.chain(Some(name));
        for s in ch.iter().rev() {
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
                out.hidden = Some(true);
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
        out
    }

    pub fn prop<T>(&self, name: Option<&str>, f: impl Fn(&St) -> Option<T>) -> Option<T> {
        let mut seen: Vec<&str> = vec![];
        let mut cur = name;
        loop {
            let n = match cur {
                Some(n) if !n.is_empty() => n,
                _ => return None,
            };
            if seen.contains(&n) {
                return None;
            }
            let s = self.st.get(n)?;
            seen.push(n);
            if let Some(v) = f(s) {
                return Some(v);
            }
            cur = s.parent.as_deref();
        }
    }
    pub fn fmt_num(n: i64, f: &str) -> R<String> {
        let name = match f {
            "1" => "DIGIT",
            "a" => "LATIN_SMALL",
            "A" => "LATIN_CAPITAL",
            "i" => "ROMAN_SMALL",
            "I" => "ROMAN_CAPITAL",
            "가, 나, 다, ..." => "HANGUL_SYLLABLE",
            "①, ②, ③, ..." => "CIRCLED_DIGIT",
            "ㄱ, ㄴ, ㄷ, ..." => "HANGUL_JAMO",
            _ => "DIGIT",
        };
        numfmt_fmt(n, name)
    }
}

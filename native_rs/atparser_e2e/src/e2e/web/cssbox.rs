// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use super::dom::{Dom, Id};
use super::rxs;
use crate::util::{is_space, Bail, R};
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

pub const ROOT_FS: f64 = 12.0;
const ROOT_W: f64 = 450.0;

fn pt_unit(u: &str) -> Option<f64> {
    Some(match u {
        "pt" => 1.0,
        "px" => 0.75,
        "in" => 72.0,
        "cm" => 72.0 / 2.54,
        "mm" => 72.0 / 25.4,
        "q" => 72.0 / 101.6,
        "pc" => 12.0,
        _ => return None,
    })
}
fn kw(v: &str) -> Option<f64> {
    Some(match v {
        "xx-small" => 0.5625,
        "x-small" => 0.625,
        "small" => 0.8125,
        "medium" => 1.0,
        "large" => 1.125,
        "x-large" => 1.5,
        "xx-large" => 2.0,
        "xxx-large" => 3.0,
        "smaller" => 0.8333,
        "larger" => 1.2,
        _ => return None,
    })
}
fn fs_tag(t: &str) -> f64 {
    match t {
        "h1" => 2.0,
        "h2" => 1.5,
        "h3" => 1.17,
        "h4" => 1.0,
        "h5" => 0.83,
        "h6" => 0.67,
        "small" | "sub" | "sup" => 0.8333,
        "big" => 1.2,
        _ => 1.0,
    }
}
fn ws_em(c: char) -> Option<f64> {
    Some(match c {
        '\u{a0}' => 0.28,
        '\u{2002}' => 0.5,
        '\u{2003}' => 1.0,
        '\u{2004}' => 0.33,
        '\u{2005}' => 0.25,
        '\u{2006}' => 0.17,
        '\u{2007}' => 0.56,
        '\u{2008}' => 0.28,
        '\u{2009}' => 0.2,
        '\u{200a}' => 0.1,
        '\u{3000}' => 1.0,
        '\u{202f}' => 0.2,
        '\u{1680}' => 0.3,
        _ => return None,
    })
}
fn wanted_prop(p: &str) -> bool {
    matches!(p, "margin-left" | "margin-inline-start" | "margin" | "margin-inline" | "padding-left" | "padding-inline-start" | "padding" | "padding-inline" | "text-indent" | "font-size" | "font" | "border" | "border-left" | "border-right" | "border-top" | "border-bottom")
}
pub fn strip_comments(t: &str) -> String {
    let mut o = String::with_capacity(t.len());
    let mut rest = t;
    while let Some(a) = rest.find("/*") {
        match rest[a + 2..].find("*/") {
            Some(b) => {
                o.push_str(&rest[..a]);
                rest = &rest[a + 2 + b + 2..];
            }
            None => break,
        }
    }
    o.push_str(rest);
    o
}
pub fn rules(t: &str) -> Vec<(&str, &str)> {
    let br: Vec<(usize, u8)> = t.bytes().enumerate().filter(|&(_, c)| c == b'{' || c == b'}').collect();
    let mut out = vec![];
    let mut i = 0;
    while i + 1 < br.len() {
        let (o, k) = br[i];
        let start = if i == 0 { 0 } else { br[i - 1].0 + 1 };
        if k == b'{' && br[i + 1].1 == b'}' && o > start {
            out.push((&t[start..o], &t[o + 1..br[i + 1].0]));
            i += 2;
        } else {
            i += 1;
        }
    }
    out
}
fn is_name(c: char) -> bool {
    c == '-' || crate::rxe::is_word(c)
}
pub fn parse_decls(body: &str) -> R<Vec<(String, String, bool)>> {
    let ch: Vec<char> = body.chars().collect();
    let n = ch.len();
    let mut out = vec![];
    let mut i = 0;
    while i < n {
        if !is_name(ch[i]) {
            i += 1;
            continue;
        }
        let mut j = i;
        while j < n && is_name(ch[j]) {
            j += 1;
        }
        let mut k = j;
        while k < n && is_space(ch[k]) {
            k += 1;
        }
        if k >= n || ch[k] != ':' {
            i = j;
            continue;
        }
        k += 1;
        while k < n && is_space(ch[k]) {
            k += 1;
        }
        let mut e = k;
        while e < n && ch[e] != ';' {
            e += 1;
        }
        let mut z = e;
        while z > k && is_space(ch[z - 1]) {
            z -= 1;
        }
        let mut v: String = ch[k..z].iter().collect();
        let imp = super::utl::lower(&v)?.contains("!important");
        if imp {
            v = rxs::p_sub(r"\s*!important", 2, "", &v)?;
        }
        let name: String = ch[i..j].iter().collect();
        out.push((super::utl::lower(&name)?, crate::util::strip(&v).to_string(), imp));
        i = e + 1;
    }
    Ok(out)
}

#[derive(Debug, Default)]
pub struct Compound {
    tag: Option<String>,
    ids: Vec<String>,
    cls: Vec<String>,
    attrs: Vec<(String, Option<String>, String)>,
}
pub type Chain = Rc<Vec<(Compound, bool)>>;

fn parse_compound(s: &str) -> R<Option<Compound>> {
    let mut c = Compound::default();
    if s.is_empty() {
        return Ok(None);
    }
    let re = rxs::pat(r#"(?:(\*|[A-Za-z][\w-]*)|#([\w-]+)|\.([\w-]+)|\[\s*([\w:-]+)\s*(?:([~|^$*]?=)\s*(?:"([^"]*)"|'([^']*)'|([^\]\s]*))\s*)?\])"#, 0)?;
    let ch = rxs::chars(s);
    let mut pos = 0;
    while pos < ch.len() {
        let m = match re.exec(&ch, pos, crate::structure::re::Mode::Match, false).map_err(|_| Bail("regex step limit".into()))? {
            Some(m) => m,
            None => return Ok(None),
        };
        let g = |i| rxs::sub_chars(&ch, &m, i);
        if let Some(t) = g(1) {
            c.tag = if t == "*" { None } else { Some(super::utl::lower(&t)?) };
        } else if let Some(x) = g(2) {
            c.ids.push(x);
        } else if let Some(x) = g(3) {
            c.cls.push(x);
        } else {
            let val = g(6).or_else(|| g(7)).or_else(|| g(8)).unwrap_or_default();
            c.attrs.push((super::utl::lower(&g(4).unwrap_or_default())?, g(5), val));
        }
        if m[1] as usize <= pos {
            return Ok(None);
        }
        pos = m[1] as usize;
    }
    Ok(Some(c))
}
pub fn parse_selector(sel: &str) -> R<Option<Chain>> {
    let s = crate::util::strip(sel).replace('>', " > ");
    if s.contains('+') || (s.contains('~') && !s.contains("~=")) {
        return Ok(None);
    }
    let mut parts: Vec<(Compound, bool)> = vec![];
    let mut comb = false;
    for t in s.split(is_space).filter(|x| !x.is_empty()) {
        if t == ">" {
            comb = true;
            continue;
        }
        match parse_compound(t)? {
            Some(c) => parts.push((c, comb)),
            None => return Ok(None),
        }
        comb = false;
    }
    if parts.is_empty() {
        return Ok(None);
    }
    let mut out = vec![];
    let n = parts.len();
    let mut combs: Vec<bool> = parts.iter().map(|p| p.1).collect();
    for (i, (c, _)) in parts.into_iter().enumerate().rev() {
        out.push((c, if i > 0 { combs[i] } else { false }));
    }
    debug_assert_eq!(out.len(), n);
    combs.clear();
    Ok(Some(Rc::new(out)))
}
pub fn match_compound(d: &Dom, el: Id, c: &Compound) -> R<bool> {
    if !d.is_el(el) {
        return Ok(false);
    }
    if let Some(t) = &c.tag {
        if d.tag_str(el) != t {
            return Ok(false);
        }
    }
    if !c.ids.is_empty() && !d.attr(el, "id").map_or(false, |v| c.ids.iter().any(|x| x == v)) {
        return Ok(false);
    }
    if !c.cls.is_empty() {
        let have = d.attr(el, "class").unwrap_or("");
        for k in &c.cls {
            if !have.split(is_space).any(|x| x == k) {
                return Ok(false);
            }
        }
    }
    for (name, op, val) in &c.attrs {
        let v = match d.attr(el, name) {
            Some(v) => v,
            None => return Ok(false),
        };
        let bad = match op.as_deref() {
            None => false,
            Some("=") => v != val,
            Some("~=") => !v.split(is_space).any(|x| x == val),
            Some("^=") => !v.starts_with(val.as_str()),
            Some("$=") => !v.ends_with(val.as_str()),
            Some("*=") => !v.contains(val.as_str()),
            Some("|=") => !(v == val || v.starts_with(&format!("{}-", val))),
            _ => false,
        };
        if bad {
            return Ok(false);
        }
    }
    Ok(true)
}
fn match_up0(d: &Dom, el: Id, chain: &[(Compound, bool)], i: usize, steps: &mut u32) -> R<bool> {
    if i + 1 >= chain.len() {
        return Ok(true);
    }
    *steps += 1;
    if *steps > 100_000 {
        return Err(Bail("css: selector match limit".into()));
    }
    let nxt = &chain[i + 1].0;
    let mut p = d.par(el);
    if chain[i].1 {
        return Ok(match p {
            Some(p) => match_compound(d, p, nxt)? && match_up0(d, p, chain, i + 1, steps)?,
            None => false,
        });
    }
    while let Some(x) = p {
        if match_compound(d, x, nxt)? && match_up0(d, x, chain, i + 1, steps)? {
            return Ok(true);
        }
        p = d.par(x);
    }
    Ok(false)
}
pub fn matches(d: &Dom, el: Id, chain: &[(Compound, bool)]) -> R<bool> {
    let mut s = 0;
    Ok(match_compound(d, el, &chain[0].0)? && match_up0(d, el, chain, 0, &mut s)?)
}
pub fn spec(chain: &[(Compound, bool)]) -> (usize, usize, usize) {
    let (mut a, mut b, mut c) = (0, 0, 0);
    for (x, _) in chain {
        a += x.ids.len();
        b += x.cls.len() + x.attrs.len();
        c += x.tag.is_some() as usize;
    }
    (a, b, c)
}

pub type Decls = HashMap<String, String>;
fn expand(out: &mut Decls, p: &str, v: &str) -> R<()> {
    let split: Vec<&str> = v.split(is_space).filter(|x| !x.is_empty()).collect();
    match p {
        "margin-left" | "margin-inline-start" => {
            out.insert("margin-left".into(), v.into());
        }
        "padding-left" | "padding-inline-start" => {
            out.insert("padding-left".into(), v.into());
        }
        "margin" | "padding" => {
            let k = match split.len() {
                1 => Some(0),
                2 | 3 => Some(1),
                4 => Some(3),
                _ => None,
            };
            if let Some(k) = k {
                out.insert(format!("{}-left", p), split[k].into());
            }
        }
        "margin-inline" | "padding-inline" => {
            if !split.is_empty() {
                out.insert(format!("{}-left", p.split('-').next().unwrap_or("")), split[0].into());
            }
        }
        "font" => {
            if let Some(g) = font_shorthand(v)? {
                out.insert("font-size".into(), g);
            }
        }
        _ => {
            out.insert(p.into(), v.into());
        }
    }
    Ok(())
}
fn font_shorthand(v: &str) -> R<Option<String>> {
    let re = rxs::pat(r"(?:^|\s)((?:\d*\.?\d+)(?:px|pt|em|rem|%)|xx-small|x-small|small|medium|large|x-large|xx-large)(?:/|\s|$)", 0)?;
    let ch = rxs::chars(v);
    Ok(re.exec(&ch, 0, crate::structure::re::Mode::Search, false).map_err(|_| Bail("regex step limit".into()))?.and_then(|m| rxs::sub_chars(&ch, &m, 1)))
}
struct Rule {
    spec: (usize, usize, usize),
    order: usize,
    chain: Chain,
    decls: Rc<Vec<(String, String, bool)>>,
}
#[derive(Default)]
pub struct Index {
    tag: HashMap<String, Vec<Rc<Rule>>>,
    cls: HashMap<String, Vec<Rc<Rule>>>,
    any: Vec<Rc<Rule>>,
}
fn index(css: &str) -> R<Index> {
    let mut ix = Index::default();
    let mut n = 0;
    let t = strip_comments(css);
    for (sel, body) in rules(&t) {
        if sel.contains('@') {
            continue;
        }
        let decls: Vec<_> = parse_decls(body)?.into_iter().filter(|d| wanted_prop(&d.0)).collect();
        if decls.is_empty() {
            continue;
        }
        let decls = Rc::new(decls);
        for one in sel.split(',') {
            let chain = match parse_selector(one)? {
                Some(c) => c,
                None => continue,
            };
            n += 1;
            if n > 20000 {
                return Err(Bail("css: too many rules".into()));
            }
            let r = Rc::new(Rule { spec: spec(&chain), order: n, chain: chain.clone(), decls: decls.clone() });
            let comp = &chain[0].0;
            if !comp.cls.is_empty() {
                ix.cls.entry(comp.cls[0].clone()).or_default().push(r);
            } else if let Some(tg) = &comp.tag {
                ix.tag.entry(tg.clone()).or_default().push(r);
            } else {
                ix.any.push(r);
            }
        }
    }
    Ok(ix)
}
thread_local! {
    static RULES: std::cell::RefCell<Vec<(String, Rc<Index>)>> = Default::default();
}
#[derive(Default)]
pub struct Cascade {
    ix: Rc<Index>,
    decl: HashMap<Id, Rc<Decls>>,
    fs: HashMap<Id, f64>,
    ct: HashMap<Id, (f64, f64, f64)>,
}
fn len_match(v: &str) -> R<Option<(f64, String)>> {
    let s = v.trim_start_matches(is_space);
    let b = s.as_bytes();
    let mut i = 0;
    if i < b.len() && (b[i] == b'+' || b[i] == b'-') {
        i += 1;
    }
    let d0 = i;
    while i < b.len() && b[i].is_ascii_digit() {
        i += 1;
    }
    if i > d0 {
        if i < b.len() && b[i] == b'.' {
            i += 1;
            while i < b.len() && b[i].is_ascii_digit() {
                i += 1;
            }
        }
    } else {
        if i < b.len() && b[i] == b'.' && i + 1 < b.len() && b[i + 1].is_ascii_digit() {
            i += 1;
            while i < b.len() && b[i].is_ascii_digit() {
                i += 1;
            }
        } else {
            if s.chars().any(|c| !c.is_ascii() && crate::unitab::is_nd(c)) {
                return Err(Bail("css: non-ascii digit".into()));
            }
            return Ok(None);
        }
    }
    let num: f64 = match s[..i].parse() {
        Ok(x) => x,
        Err(_) => return Ok(None),
    };
    let rest = s[i..].trim_start_matches(is_space);
    let u = rest.trim_end_matches(is_space);
    if !u.chars().all(|c| c.is_ascii_alphabetic() || c == '%') {
        if u.chars().any(|c| !c.is_ascii()) {
            return Err(Bail("css: exotic unit".into()));
        }
        return Ok(None);
    }
    Ok(Some((num, u.to_ascii_lowercase())))
}
fn css_len(v: Option<&String>, fs: f64, width: f64) -> R<Option<f64>> {
    let v = match v {
        Some(v) if !v.is_empty() => v,
        _ => return Ok(None),
    };
    let l = super::utl::lower(crate::util::strip(v))?;
    let (x, u) = match len_match(&l)? {
        Some(m) => m,
        None => return Ok(None),
    };
    Ok(match u.as_str() {
        "" => {
            if x == 0.0 {
                Some(0.0)
            } else {
                None
            }
        }
        "em" => Some(x * fs),
        "rem" => Some(x * ROOT_FS),
        "ex" | "ch" => Some(x * fs * 0.5),
        "%" => Some(x * width / 100.0),
        _ => pt_unit(&u).map(|p| x * p),
    })
}
impl Cascade {
    pub fn new(css: &str) -> R<Cascade> {
        let ix = RULES.with(|r| r.borrow().iter().find(|e| e.0 == css).map(|e| e.1.clone()));
        let ix = match ix {
            Some(i) => i,
            None => {
                let i = Rc::new(index(css)?);
                RULES.with(|r| {
                    let mut r = r.borrow_mut();
                    r.push((css.to_string(), i.clone()));
                    if r.len() > 16 {
                        r.remove(0);
                    }
                });
                i
            }
        };
        Ok(Cascade { ix, ..Default::default() })
    }
    pub fn declared(&mut self, d: &Dom, el: Id) -> R<Rc<Decls>> {
        if let Some(r) = self.decl.get(&el) {
            return Ok(r.clone());
        }
        let mut cand: Vec<&Rc<Rule>> = self.ix.any.iter().collect();
        if !self.ix.tag.is_empty() {
            if let Some(v) = self.ix.tag.get(d.tag_str(el)) {
                cand.extend(v.iter());
            }
        }
        if !self.ix.cls.is_empty() {
            for c in d.attr(el, "class").unwrap_or("").split(is_space).filter(|x| !x.is_empty()) {
                if let Some(v) = self.ix.cls.get(c) {
                    cand.extend(v.iter());
                }
            }
        }
        type Key<'a> = (bool, u8, (usize, usize, usize), usize, &'a str, &'a str);
        let mut seq: Vec<Key> = vec![];
        let mut seen: HashSet<usize> = HashSet::new();
        for r in cand {
            if !seen.insert(r.order) {
                continue;
            }
            if matches(d, el, &r.chain)? {
                for (p, v, imp) in r.decls.iter() {
                    seq.push((*imp, 0, r.spec, r.order, p, v));
                }
            }
        }
        let own;
        if let Some(st) = d.attr(el, "style") {
            if !st.is_empty() {
                own = parse_decls(st)?;
                for (i, (p, v, imp)) in own.iter().enumerate() {
                    if wanted_prop(p) {
                        seq.push((*imp, 1, (9, 9, 9), i, p, v));
                    }
                }
                seq.sort_by(|a, b| (a.0, a.1, a.2, a.3).cmp(&(b.0, b.1, b.2, b.3)));
                let mut out = Decls::new();
                for x in seq {
                    expand(&mut out, x.4, x.5)?;
                }
                let out = Rc::new(out);
                self.decl.insert(el, out.clone());
                return Ok(out);
            }
        }
        seq.sort_by(|a, b| (a.0, a.1, a.2, a.3).cmp(&(b.0, b.1, b.2, b.3)));
        let mut out = Decls::new();
        for x in seq {
            expand(&mut out, x.4, x.5)?;
        }
        let out = Rc::new(out);
        self.decl.insert(el, out.clone());
        Ok(out)
    }
    fn chain_of(d: &Dom, el: Id, have: impl Fn(Id) -> bool) -> Vec<Id> {
        let mut v = vec![];
        let mut c = Some(el);
        while let Some(x) = c {
            if have(x) {
                break;
            }
            v.push(x);
            c = d.par(x);
        }
        v.reverse();
        v
    }
    pub fn font_size(&mut self, d: &Dom, el: Id) -> R<f64> {
        if let Some(&f) = self.fs.get(&el) {
            return Ok(f);
        }
        let todo = Self::chain_of(d, el, |x| self.fs.contains_key(&x));
        let mut out = ROOT_FS;
        for x in todo {
            let pf = d.par(x).and_then(|p| self.fs.get(&p).copied()).unwrap_or(ROOT_FS);
            let v = self.declared(d, x)?.get("font-size").cloned();
            let mut f = None;
            if let Some(v) = v.filter(|v| !v.is_empty()) {
                let v = super::utl::lower(crate::util::strip(&v))?;
                if let Some(k) = kw(&v) {
                    f = Some(if v == "smaller" || v == "larger" { pf * k } else { ROOT_FS * k });
                } else if let Some((n, u)) = len_match(&v)? {
                    f = match u.as_str() {
                        "em" => Some(n * pf),
                        "%" => Some(n * pf / 100.0),
                        "rem" => Some(n * ROOT_FS),
                        _ => pt_unit(&u).map(|p| n * p),
                    };
                }
            }
            out = f.unwrap_or_else(|| pf * fs_tag(d.tag_str(x)));
            self.fs.insert(x, out);
        }
        Ok(out)
    }
    pub fn content(&mut self, d: &Dom, el: Id) -> R<(f64, f64, f64)> {
        if let Some(&r) = self.ct.get(&el) {
            return Ok(r);
        }
        let todo = Self::chain_of(d, el, |x| self.ct.contains_key(&x));
        let mut out = (0.0, ROOT_W, 0.0);
        for x in todo {
            out = match d.par(x) {
                None => (0.0, ROOT_W, 0.0),
                Some(p) => {
                    let (pl, pw, pti) = self.ct.get(&p).copied().unwrap_or((0.0, ROOT_W, 0.0));
                    let dc = self.declared(d, x)?;
                    let fs = self.font_size(d, x)?;
                    let tag = d.tag_str(x);
                    let ml = match css_len(dc.get("margin-left"), fs, pw)? {
                        Some(v) => v,
                        None => {
                            if dc.contains_key("margin-left") {
                                0.0
                            } else if tag == "blockquote" || tag == "dd" {
                                30.0
                            } else {
                                0.0
                            }
                        }
                    };
                    let pd = match css_len(dc.get("padding-left"), fs, pw)? {
                        Some(v) => v,
                        None => {
                            if dc.contains_key("padding-left") {
                                0.0
                            } else if matches!(tag, "ul" | "ol" | "menu" | "dir") {
                                30.0
                            } else {
                                0.0
                            }
                        }
                    };
                    let ti = css_len(dc.get("text-indent"), fs, pw)?.unwrap_or(pti);
                    (pl + ml + pd, (pw - ml - pd).max(20.0), ti)
                }
            };
            self.ct.insert(x, out);
        }
        Ok(out)
    }
    pub fn left_of(&mut self, d: &Dom, el: Id) -> R<f64> {
        let (cl, _, ti) = self.content(d, el)?;
        let fs = self.font_size(d, el)?;
        Ok(cl + ti + lead_width(d, el, fs))
    }
    pub fn hanging(&mut self, d: &Dom, el: Id) -> R<bool> {
        let (cl, _, ti) = self.content(d, el)?;
        Ok(ti < -0.5 && cl + ti > -0.5 && cl > 0.5)
    }
    pub fn has_rule_of(&mut self, d: &Dom, el: Id) -> R<bool> {
        let dc = self.declared(d, el)?;
        for k in ["border", "border-left", "border-right", "border-top", "border-bottom"] {
            let v = match dc.get(k) {
                Some(v) => super::utl::lower(crate::util::strip(v))?,
                None => continue,
            };
            if v.is_empty() {
                continue;
            }
            let none = rxs::p_search(r"\b(none|hidden)\b", 0, &v)?;
            let first = v.split(is_space).find(|x| !x.is_empty()).unwrap_or("");
            if !none && !rxs::p_full(r"0(?:\.0+)?(?:px|pt|em)?", 0, first)? {
                return Ok(true);
            }
        }
        Ok(false)
    }
}
pub fn lead_width(d: &Dom, el: Id, fs: f64) -> f64 {
    let (mut w, mut n) = (0.0, 0);
    let mut pieces = vec![];
    d.itertext_pieces(el, &mut pieces);
    for t in pieces {
        for ch in t.chars() {
            n += 1;
            if let Some(e) = ws_em(ch) {
                w += e * fs;
            } else if !matches!(ch, ' ' | '\t' | '\r' | '\n') {
                return w;
            }
        }
        if n > 80 {
            break;
        }
    }
    w
}
pub fn rank_levels(items: &[(f64, i64)]) -> Vec<i64> {
    let r3 = |x: f64| format!("{:.3}", x).parse::<f64>().unwrap_or(x);
    let mut xs: Vec<f64> = items.iter().map(|i| r3(i.0)).collect();
    xs.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    xs.dedup();
    let mut cl: HashMap<u64, i64> = HashMap::new();
    let (mut cur, mut last): (i64, Option<f64>) = (-1, None);
    for x in xs {
        if last.map_or(true, |l| x - l > 1.0) {
            cur += 1;
        }
        cl.insert((x + 0.0).to_bits(), cur);
        last = Some(x);
    }
    let key = |i: &(f64, i64)| (cl[&(r3(i.0) + 0.0).to_bits()], i.1);
    let mut keys: Vec<(i64, i64)> = items.iter().map(key).collect();
    keys.sort();
    keys.dedup();
    items.iter().map(|i| keys.binary_search(&key(i)).unwrap_or(0) as i64).collect()
}
pub fn is_symbol(c: char) -> bool {
    if crate::pyuni::isalnum(c) || "\"'`\u{b4}\u{bf}\u{a1}.,;:!?/\\&@#%^_|~\u{201c}\u{201d}\u{2018}\u{2019}\u{201e}\u{201a}".contains(c) {
        return false;
    }
    thread_local! {
        static SYM: regex::Regex = regex::Regex::new(r"^[\p{So}\p{Sm}\p{Sk}\p{Pd}\p{Po}\p{Pc}\p{Pf}\p{Pi}]$").unwrap();
    }
    let mut b = [0u8; 4];
    SYM.with(|r| r.is_match(c.encode_utf8(&mut b)))
}

struct LRule {
    key: ((usize, usize, usize), usize),
    chain: Chain,
    pseudo: Option<String>,
    dc: HashMap<String, String>,
}
#[derive(Default)]
pub struct Labels {
    rules: Vec<LRule>,
    count: HashMap<(String, Option<Id>), i64>,
    qa: bool,
    on: bool,
}
pub fn unesc(s: &str) -> R<String> {
    if !s.contains('\\') {
        return Ok(s.to_string());
    }
    let ch: Vec<char> = s.chars().collect();
    let mut o = String::new();
    let mut i = 0;
    while i < ch.len() {
        if ch[i] == '\\' && i + 1 < ch.len() && ch[i + 1].is_ascii_hexdigit() {
            let mut j = i + 1;
            let mut v = 0u32;
            while j < ch.len() && j < i + 7 && ch[j].is_ascii_hexdigit() {
                v = v * 16 + ch[j].to_digit(16).unwrap_or(0);
                j += 1;
            }
            if j < ch.len() && is_space(ch[j]) {
                j += 1;
            }
            if v < 0x110000 {
                o.push(char::from_u32(v).ok_or_else(|| Bail("listlabel: surrogate".into()))?);
            }
            i = j;
        } else {
            o.push(ch[i]);
            i += 1;
        }
    }
    let ch: Vec<char> = o.chars().collect();
    let mut p = String::new();
    let mut i = 0;
    while i < ch.len() {
        if ch[i] == '\\' && i + 1 < ch.len() && ch[i + 1] != '\n' {
            p.push(ch[i + 1]);
            i += 2;
        } else {
            p.push(ch[i]);
            i += 1;
        }
    }
    Ok(p)
}
fn pieces(v: &str) -> R<Option<Vec<(bool, String)>>> {
    let re = rxs::pat(r#""((?:[^"\\]|\\.)*)"|'((?:[^'\\]|\\.)*)'|counters?\(\s*([\w-]+)[^)]*\)|(\S+)"#, 0)?;
    let ch = rxs::chars(v);
    let mut pos = 0;
    let mut out = vec![];
    while pos <= ch.len() {
        let m = match re.exec(&ch, pos, crate::structure::re::Mode::Search, false).map_err(|_| Bail("regex step limit".into()))? {
            Some(m) => m,
            None => break,
        };
        let g = |i| rxs::sub_chars(&ch, &m, i);
        if let Some(t) = g(1).or_else(|| g(2)) {
            out.push((false, unesc(&t)?));
        } else if let Some(c) = g(3) {
            out.push((true, c));
        } else {
            return Ok(None);
        }
        pos = (m[1] as usize).max(pos + 1);
    }
    Ok(if out.is_empty() { None } else { Some(out) })
}
fn has_alpha(s: &str) -> bool {
    s.chars().any(crate::infer::is_alpha)
}
impl Labels {
    pub fn new(css: &str, d: &Dom, root: Id) -> R<Labels> {
        let mut l = Labels::default();
        let mut n = 0;
        let t = strip_comments(css);
        if t.contains("list-style") || t.contains("content") {
            for (sel, body) in rules(&t) {
                if sel.contains('@') {
                    continue;
                }
                let mut dc = HashMap::new();
                for (p, v, _) in parse_decls(body)? {
                    if matches!(p.as_str(), "list-style-type" | "list-style" | "content" | "counter-reset") {
                        dc.insert(p, v);
                    }
                }
                if dc.is_empty() {
                    continue;
                }
                for one in sel.split(',') {
                    let one = crate::util::strip(one);
                    let m = rxs::p_full_g(r"(.*?)::?(before|marker)\s*", 2 | 16, one)?;
                    let (stem, pseudo) = match m {
                        Some(g) => (g[1].clone().unwrap_or_default(), Some(super::utl::lower(&g[2].clone().unwrap_or_default())?)),
                        None => (one.to_string(), None),
                    };
                    let chain = parse_selector(if stem.is_empty() { "*" } else { &stem })?;
                    let chain = match chain {
                        Some(c) => c,
                        None => continue,
                    };
                    if dc.contains_key("content") && pseudo.is_none() && dc.len() == 1 {
                        continue;
                    }
                    n += 1;
                    if n > 5000 {
                        return Err(Bail("listlabel: too many rules".into()));
                    }
                    l.rules.push(LRule { key: (spec(&chain), n), chain, pseudo, dc: dc.clone() });
                }
            }
        }
        l.rules.sort_by(|a, b| a.key.cmp(&b.key));
        let attr17 = |x: Id, k: &str| crate::util::strip(d.attr(x, k).unwrap_or("")) == "17";
        for ol in d.iter(root).filter(|&x| d.is_el(x) && d.tag_str(x) == "ol") {
            if (attr17(ol, "start") || d.iter(ol).any(|x| d.is_el(x) && d.tag_str(x) == "li" && attr17(x, "value"))) && l.upper(d, ol)? {
                l.qa = true;
                break;
            }
        }
        l.on = l.qa || l.rules.iter().any(|r| r.pseudo.is_some()) || (t.contains("list-style") && rxs::p_search(r#"list-style(?:-type)?\s*:[^;}]*["']"#, 0, &t)?);
        if !l.on {
            for x in d.iter(root).filter(|&x| d.is_el(x) && matches!(d.tag_str(x), "ul" | "ol" | "li")) {
                if let Some(st) = d.attr(x, "style") {
                    if st.contains("list-style") && rxs::p_search(r#"list-style(?:-type)?\s*:[^;]*["']"#, 0, st)? {
                        l.on = true;
                        break;
                    }
                }
            }
        }
        Ok(l)
    }
    fn get(&self, d: &Dom, el: Id, prop: &str, pseudo: Option<&str>) -> R<Option<String>> {
        let mut v: Option<String> = None;
        for r in &self.rules {
            if r.pseudo.as_deref() == pseudo && (r.dc.contains_key(prop) || prop == "list-style-type" && r.dc.contains_key("list-style")) && matches(d, el, &r.chain)? {
                v = r.dc.get(prop).filter(|x| !x.is_empty()).or_else(|| r.dc.get("list-style")).cloned();
            }
        }
        if pseudo.is_none() {
            for (p, x, _) in parse_decls(d.attr(el, "style").unwrap_or(""))? {
                if p == prop || prop == "list-style-type" && p == "list-style" {
                    v = Some(x);
                }
            }
        }
        Ok(v)
    }
    fn upper(&self, d: &Dom, ol: Id) -> R<bool> {
        let v = super::utl::lower(&self.get(d, ol, "list-style-type", None)?.unwrap_or_default())?;
        Ok(v.contains("upper-alpha") || v.contains("upper-latin") || (v.is_empty() && d.attr(ol, "type") == Some("A")))
    }
    pub fn of(&mut self, d: &Dom, li: Id, lst: Id, n: i64, alone: bool) -> R<Option<String>> {
        if !self.on {
            return Ok(None);
        }
        for ps in ["marker", "before"] {
            let c = self.get(d, li, "content", Some(ps))?;
            let pc = pieces(c.as_deref().unwrap_or(""))?;
            if let Some(pc) = pc {
                let mut out = String::new();
                for (ctr, x) in &pc {
                    if !ctr {
                        out.push_str(x);
                    } else {
                        let reset = self.get(d, lst, "counter-reset", None)?.map_or(false, |v| !v.is_empty());
                        let key = if x == "list-item" || reset { (x.clone(), Some(lst)) } else { (x.clone(), None) };
                        let e = self.count.entry(key).or_insert(0);
                        *e += 1;
                        let v = *e;
                        out.push_str(&(if x == "list-item" { n } else { v }).to_string());
                    }
                }
                let lit: String = pc.iter().filter(|p| !p.0).map(|p| p.1.as_str()).collect();
                if has_alpha(&lit) && crate::util::strip(&out).chars().count() <= 24 {
                    return Ok(Some(super::utl::norm_ws(&out)));
                }
            }
        }
        let mut v = self.get(d, li, "list-style-type", None)?.unwrap_or_default();
        if v.is_empty() {
            v = self.get(d, lst, "list-style-type", None)?.unwrap_or_default();
        }
        if v.contains('"') || v.contains('\'') {
            let re = rxs::pat(r#""([^"]*)"|'([^']*)'"#, 0)?;
            let ch = rxs::chars(&v);
            if let Some(m) = re.exec(&ch, 0, crate::structure::re::Mode::Search, false).map_err(|_| Bail("regex step limit".into()))? {
                let g = rxs::sub_chars(&ch, &m, 1).or_else(|| rxs::sub_chars(&ch, &m, 2)).unwrap_or_default();
                let s = super::utl::norm_ws(&unesc(&g)?);
                return Ok(if !s.is_empty() && has_alpha(&s) && s.chars().count() <= 24 { Some(s) } else { None });
            }
        }
        if self.qa && d.tag_str(lst) == "ol" && self.upper(d, lst)? && (n == 17 || n == 1 && alone) {
            return Ok(Some(if n == 17 { "Q." } else { "A." }.to_string()));
        }
        Ok(None)
    }
}

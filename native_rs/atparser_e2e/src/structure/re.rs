// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use super::tables;
use crate::unitab;
use crate::unitab2;
use crate::util::is_space;

pub const F_I: u32 = 2;
pub const F_S: u32 = 16;

#[derive(Debug, Clone)]
enum Item {
    Ch(char),
    Range(char, char),
    Cat(u8),
    RangeI(char, char, std::sync::Arc<[u32]>),
}
#[derive(Debug, Clone)]
enum Node {
    Empty,
    Lit(char),
    LitI(Vec<char>),
    Any,
    AnyNl,
    Set { items: Vec<Item>, neg: bool, icase: bool, ascii: [u64; 2] },
    Cat(Vec<Node>),
    Alt(Vec<Node>),
    Rep { n: Box<Node>, min: u32, max: u32, greedy: bool },
    Group(usize, Box<Node>),
    BackRef(usize),
    Look { ahead: bool, neg: bool, n: Box<Node>, width: usize },
    Begin,
    End,
    EndStr,
    Bound(bool),
    Gate(Box<FirstSet>, Box<Node>),
}

#[derive(Debug, Clone)]
struct FirstSet {
    ascii: [bool; 128],
    items: Vec<(Vec<Item>, bool, bool)>,
    any_nonascii: bool,
}
pub struct Regex {
    node: Node,
    fs: Option<FirstSet>,
    req: Vec<char>,
    pub ngroups: usize,
    pub names: Vec<(String, usize)>,
    pub pat: String,
    pub flags: u32,
    first: Option<char>,
    anchored: bool,
    page_suffix: u8,
    any_of: Option<Vec<char>>,
    digit_end: bool,
}

#[inline]
pub fn slower(c: char) -> char {
    if c.is_ascii() {
        return c.to_ascii_lowercase();
    }
    // no entry of the table lies in these ranges (CJK ideographs, Hangul syllables)
    if matches!(c as u32, 0x2d2e..=0xa63f | 0xac00..=0xfaff) {
        return c;
    }
    match tables::SLOWER.binary_search_by_key(&(c as u32), |x| x.0) {
        Ok(i) => char::from_u32(tables::SLOWER[i].1).unwrap_or(c),
        Err(_) => c,
    }
}
const EQUIV: &[&[u32]] = &[
    &[0x69, 0x131], &[0x73, 0x17f], &[0xb5, 0x3bc], &[0x345, 0x3b9, 0x1fbe], &[0x390, 0x1fd3], &[0x3b0, 0x1fe3], &[0x3b2, 0x3d0], &[0x3b5, 0x3f5],
    &[0x3b8, 0x3d1], &[0x3ba, 0x3f0], &[0x3c0, 0x3d6], &[0x3c1, 0x3f1], &[0x3c2, 0x3c3], &[0x3c6, 0x3d5], &[0x1e61, 0x1e9b], &[0xfb05, 0xfb06],
];
fn fixes_of(lo: char) -> Option<&'static [u32]> {
    let u = lo as u32;
    // outside the span of the groups below, or one of the ASCII letters that are in none
    if (u < 0xb5 && u != 0x69 && u != 0x73) || (0x2000..0xfb05).contains(&u) {
        return None;
    }
    for g in EQUIV {
        if g.contains(&u) {
            return Some(g);
        }
    }
    None
}
fn iscased(c: char) -> bool {
    if c.is_ascii() {
        return c.is_ascii_alphabetic();
    }
    let u = c as u32;
    inr(tables::CASED, u)
}
fn inr(t: &[(u32, u32)], u: u32) -> bool {
    t.binary_search_by(|&(a, b)| if u < a { std::cmp::Ordering::Greater } else if u > b { std::cmp::Ordering::Less } else { std::cmp::Ordering::Equal }).is_ok()
}

struct Parser<'a> {
    c: Vec<char>,
    i: usize,
    ng: usize,
    names: Vec<(String, usize)>,
    icase: bool,
    dotall: bool,
    _p: &'a (),
}
type PR<T> = Result<T, String>;
impl<'a> Parser<'a> {
    fn start_after_flags(&self) -> usize {
        let mut j = 2;
        while j < self.c.len() && self.c[j] != ')' {
            j += 1;
        }
        j + 1
    }
    fn peek(&self) -> Option<char> {
        self.c.get(self.i).copied()
    }
    fn eat(&mut self, ch: char) -> bool {
        if self.peek() == Some(ch) {
            self.i += 1;
            true
        } else {
            false
        }
    }
    fn alt(&mut self) -> PR<Node> {
        let mut alts = vec![self.seq()?];
        while self.eat('|') {
            alts.push(self.seq()?);
        }
        Ok(if alts.len() == 1 { alts.pop().unwrap() } else { Node::Alt(alts) })
    }
    fn seq(&mut self) -> PR<Node> {
        let mut v = vec![];
        while let Some(ch) = self.peek() {
            if ch == '|' || ch == ')' {
                break;
            }
            let a = self.atom()?;
            let a = self.quant(a)?;
            v.push(a);
        }
        Ok(match v.len() {
            0 => Node::Empty,
            1 => v.pop().unwrap(),
            _ => Node::Cat(v),
        })
    }
    fn num(&mut self) -> Option<u32> {
        let st = self.i;
        let mut n: u32 = 0;
        while let Some(ch) = self.peek() {
            if ch.is_ascii_digit() {
                n = n.saturating_mul(10).saturating_add(ch as u32 - 48);
                self.i += 1;
            } else {
                break;
            }
        }
        if self.i == st {
            None
        } else {
            Some(n)
        }
    }
    fn quant(&mut self, a: Node) -> PR<Node> {
        let mut a = a;
        loop {
            let (min, max) = match self.peek() {
                Some('*') => {
                    self.i += 1;
                    (0, u32::MAX)
                }
                Some('+') => {
                    self.i += 1;
                    (1, u32::MAX)
                }
                Some('?') => {
                    self.i += 1;
                    (0, 1)
                }
                Some('{') => {
                    let save = self.i;
                    self.i += 1;
                    let lo = self.num();
                    let mut hi = lo;
                    let mut ok = true;
                    if self.eat(',') {
                        hi = self.num();
                        if hi.is_none() {
                            hi = Some(u32::MAX);
                        }
                    } else if lo.is_none() {
                        ok = false;
                    }
                    if ok && self.eat('}') && (lo.is_some() || hi.is_some()) {
                        let lo = lo.unwrap_or(0);
                        (lo, hi.unwrap_or(u32::MAX))
                    } else {
                        self.i = save;
                        return Ok(a);
                    }
                }
                _ => return Ok(a),
            };
            if matches!(a, Node::Begin | Node::End | Node::EndStr | Node::Bound(_)) && false {
                return Err("nothing to repeat".into());
            }
            let greedy = !self.eat('?');
            if self.peek() == Some('+') {
                return Err("possessive".into());
            }
            a = Node::Rep { n: Box::new(a), min, max, greedy };
            if matches!(self.peek(), Some('*') | Some('+') | Some('?')) {
                return Err("multiple repeat".into());
            }
            return Ok(a);
        }
    }
    fn lit(&self, ch: char) -> Node {
        if self.icase && iscased_or_fix(ch) {
            let lo = slower(ch);
            let mut v = vec![lo];
            if let Some(f) = fixes_of(lo) {
                v = f.iter().filter_map(|&u| char::from_u32(u)).collect();
            }
            Node::LitI(v)
        } else {
            Node::Lit(ch)
        }
    }
    fn escape_cat(ch: char) -> Option<u8> {
        Some(match ch {
            'd' => 0,
            'D' => 1,
            's' => 2,
            'S' => 3,
            'w' => 4,
            'W' => 5,
            _ => return None,
        })
    }
    fn esc_char(&mut self, ch: char, in_class: bool) -> PR<char> {
        Ok(match ch {
            'n' => '\n',
            't' => '\t',
            'r' => '\r',
            'f' => '\x0c',
            'v' => '\x0b',
            'a' => '\x07',
            'b' if in_class => '\x08',
            '0' => '\0',
            'x' => {
                let h: String = self.c[self.i..(self.i + 2).min(self.c.len())].iter().collect();
                if h.len() != 2 {
                    return Err("bad \\x".into());
                }
                self.i += 2;
                char::from_u32(u32::from_str_radix(&h, 16).map_err(|_| "bad \\x".to_string())?).ok_or("bad")?
            }
            'U' => {
                let h: String = self.c[self.i..(self.i + 8).min(self.c.len())].iter().collect();
                if h.len() != 8 {
                    return Err("bad \\U".into());
                }
                self.i += 8;
                char::from_u32(u32::from_str_radix(&h, 16).map_err(|_| "bad \\U".to_string())?).ok_or("bad")?
            }
            'u' => {
                let h: String = self.c[self.i..(self.i + 4).min(self.c.len())].iter().collect();
                if h.len() != 4 {
                    return Err("bad \\u".into());
                }
                self.i += 4;
                char::from_u32(u32::from_str_radix(&h, 16).map_err(|_| "bad \\u".to_string())?).ok_or("bad")?
            }
            c if c.is_ascii_alphanumeric() => return Err(format!("unsupported escape \\{}", c)),
            c => c,
        })
    }
    fn atom(&mut self) -> PR<Node> {
        let ch = self.peek().ok_or("eof")?;
        self.i += 1;
        match ch {
            '.' => Ok(if self.dotall { Node::AnyNl } else { Node::Any }),
            '^' => Ok(Node::Begin),
            '$' => Ok(Node::End),
            '(' => self.group(),
            '[' => self.class(),
            '\\' => {
                let e = self.peek().ok_or("trailing backslash")?;
                self.i += 1;
                if let Some(k) = Self::escape_cat(e) {
                    return Ok(char_set(vec![Item::Cat(k)], false, false));
                }
                match e {
                    'A' => Ok(Node::Begin),
                    'Z' => Ok(Node::EndStr),
                    'b' => Ok(Node::Bound(true)),
                    'B' => Ok(Node::Bound(false)),
                    '1'..='9' => {
                        let mut n = e as usize - 48;
                        if let Some(d) = self.peek() {
                            if d.is_ascii_digit() {
                                return Err("multi-digit backref".into());
                            }
                        }
                        let _ = &mut n;
                        Ok(Node::BackRef(n))
                    }
                    _ => {
                        let c = self.esc_char(e, false)?;
                        Ok(self.lit(c))
                    }
                }
            }
            '*' | '+' | '?' => Err("nothing to repeat".into()),
            c => Ok(self.lit(c)),
        }
    }
    fn group(&mut self) -> PR<Node> {
        if self.eat('?') {
            let k = self.peek().ok_or("eof")?;
            self.i += 1;
            match k {
                ':' => {
                    let n = self.alt()?;
                    if !self.eat(')') {
                        return Err("missing )".into());
                    }
                    Ok(n)
                }
                'P' => {
                    if self.eat('<') {
                        let mut name = String::new();
                        while let Some(c) = self.peek() {
                            self.i += 1;
                            if c == '>' {
                                break;
                            }
                            name.push(c);
                        }
                        self.ng += 1;
                        let idx = self.ng;
                        self.names.push((name, idx));
                        let n = self.alt()?;
                        if !self.eat(')') {
                            return Err("missing )".into());
                        }
                        Ok(Node::Group(idx, Box::new(n)))
                    } else if self.eat('=') {
                        let mut name = String::new();
                        while let Some(c) = self.peek() {
                            self.i += 1;
                            if c == ')' {
                                break;
                            }
                            name.push(c);
                        }
                        let idx = self.names.iter().find(|x| x.0 == name).ok_or("unknown group")?.1;
                        Ok(Node::BackRef(idx))
                    } else {
                        Err("bad (?P".into())
                    }
                }
                '=' | '!' => {
                    let n = self.alt()?;
                    if !self.eat(')') {
                        return Err("missing )".into());
                    }
                    Ok(Node::Look { ahead: true, neg: k == '!', n: Box::new(n), width: 0 })
                }
                '<' => {
                    let k2 = self.peek().ok_or("eof")?;
                    self.i += 1;
                    if k2 != '=' && k2 != '!' {
                        return Err("bad (?<".into());
                    }
                    let n = self.alt()?;
                    if !self.eat(')') {
                        return Err("missing )".into());
                    }
                    let w = fixed_width(&n).ok_or("look-behind requires fixed-width pattern")?;
                    Ok(Node::Look { ahead: false, neg: k2 == '!', n: Box::new(n), width: w })
                }
                'i' | 's' | '-' => {
                    self.i -= 1;
                    let mut on = true;
                    let (mut ic, mut da) = (self.icase, self.dotall);
                    loop {
                        let c = self.peek().ok_or("eof")?;
                        self.i += 1;
                        match c {
                            '-' => on = false,
                            'i' => ic = on,
                            's' => da = on,
                            ')' => {
                                if self.i != self.start_after_flags() {
                                    return Err("global flags not at start".into());
                                }
                                self.icase = ic;
                                self.dotall = da;
                                return Ok(Node::Empty);
                            }
                            ':' => {
                                let (oi, od) = (self.icase, self.dotall);
                                self.icase = ic;
                                self.dotall = da;
                                let n = self.alt()?;
                                self.icase = oi;
                                self.dotall = od;
                                if !self.eat(')') {
                                    return Err("missing )".into());
                                }
                                return Ok(n);
                            }
                            _ => return Err("unsupported inline flag".into()),
                        }
                    }
                }
                _ => Err(format!("unsupported (?{}", k)),
            }
        } else {
            self.ng += 1;
            let idx = self.ng;
            let n = self.alt()?;
            if !self.eat(')') {
                return Err("missing )".into());
            }
            Ok(Node::Group(idx, Box::new(n)))
        }
    }
    fn class(&mut self) -> PR<Node> {
        let neg = self.eat('^');
        let mut items = vec![];
        let mut first = true;
        loop {
            let ch = self.peek().ok_or("unterminated class")?;
            self.i += 1;
            if ch == ']' && !first {
                break;
            }
            first = false;
            let lo: Option<char> = if ch == '\\' {
                let e = self.peek().ok_or("eof")?;
                self.i += 1;
                if let Some(k) = Self::escape_cat(e) {
                    items.push(Item::Cat(k));
                    None
                } else {
                    Some(self.esc_char(e, true)?)
                }
            } else {
                Some(ch)
            };
            if let Some(lo) = lo {
                if self.peek() == Some('-') && self.c.get(self.i + 1).map_or(false, |&c| c != ']') {
                    self.i += 1;
                    let h = self.peek().ok_or("eof")?;
                    self.i += 1;
                    let hi = if h == '\\' {
                        let e = self.peek().ok_or("eof")?;
                        self.i += 1;
                        if Self::escape_cat(e).is_some() {
                            return Err("bad range".into());
                        }
                        self.esc_char(e, true)?
                    } else {
                        h
                    };
                    if hi < lo {
                        return Err("bad character range".into());
                    }
                    items.push(Item::Range(lo, hi));
                } else {
                    items.push(Item::Ch(lo));
                }
            }
        }
        Ok(char_set(items, neg, self.icase))
    }
}
fn iscased_or_fix(c: char) -> bool {
    iscased(c) || fixes_of(slower(c)).is_some()
}
fn fixed_width(n: &Node) -> Option<usize> {
    Some(match n {
        Node::Empty | Node::Begin | Node::End | Node::EndStr | Node::Bound(_) | Node::Look { .. } => 0,
        Node::Lit(_) | Node::LitI(_) | Node::Any | Node::AnyNl | Node::Set { .. } => 1,
        Node::Cat(v) => {
            let mut t = 0;
            for x in v {
                t += fixed_width(x)?;
            }
            t
        }
        Node::Alt(v) => {
            let w = fixed_width(&v[0])?;
            for x in v {
                if fixed_width(x)? != w {
                    return None;
                }
            }
            w
        }
        Node::Rep { n, min, max, .. } => {
            if min != max {
                return None;
            }
            fixed_width(n)? * (*min as usize)
        }
        Node::Group(_, n) | Node::Gate(_, n) => fixed_width(n)?,
        Node::BackRef(_) => return None,
    })
}

impl Regex {
    pub fn compile(pat: &str, flags: u32) -> Result<Regex, String> {
        SEEN.lock().unwrap_or_else(|e| e.into_inner()).insert((pat.to_string(), flags));
        Self::build(pat, flags, true)
    }
    pub fn build(pat: &str, flags: u32, gated: bool) -> Result<Regex, String> {
        if flags & !(F_I | F_S) != 0 {
            return Err("flags".into());
        }
        let mut p = Parser { c: pat.chars().collect(), i: 0, ng: 0, names: vec![], icase: flags & F_I != 0, dotall: flags & F_S != 0, _p: &() };
        let mut node = p.alt()?;
        if p.i != p.c.len() {
            return Err("unbalanced )".into());
        }
        if gated {
            images(&mut node);
        }
        let first = first_lit(&node);
        let anchored = starts_begin(&node);
        let fs = build_first(&node);
        let mut req = vec![];
        collect_req(&node, &mut req);
        req.truncate(2);
        let page_suffix = match pat {
            r"\s\d{1,3}\s*$" => 3,
            r"\s+\d{1,4}\s*$" => 4,
            _ => 0,
        };
        let any_of = if req.is_empty() { need_any(&node) } else { None };
        let digit_end = ends_in_digits(&node);
        let node = if gated { gate(node) } else { node };
        Ok(Regex { node, fs, req, page_suffix, any_of, digit_end, ngroups: p.ng, names: p.names, pat: pat.to_string(), flags, first, anchored })
    }
}
fn first_of(n: &Node) -> Option<(Vec<(Vec<Item>, bool, bool)>, bool)> {
    Some(match n {
        Node::Empty | Node::Begin | Node::End | Node::EndStr | Node::Bound(_) => (vec![], true),
        Node::Lit(c) => (vec![(vec![Item::Ch(*c)], false, false)], false),
        Node::LitI(v) => (v.iter().map(|c| (vec![Item::Ch(*c)], false, true)).collect::<Vec<_>>(), false),
        Node::Any => (vec![(vec![Item::Ch('\n')], true, false)], false),
        Node::AnyNl => return None,
        Node::Set { items, neg, icase, .. } => (vec![(items.clone(), *neg, *icase)], false),
        Node::Group(_, n) | Node::Gate(_, n) => return first_of(n),
        Node::Alt(v) => {
            let mut all = vec![];
            let mut nullable = false;
            for x in v {
                let (f, nl) = first_of(x)?;
                all.extend(f);
                nullable |= nl;
            }
            (all, nullable)
        }
        Node::Cat(v) => {
            let mut all = vec![];
            for x in v {
                let (f, nl) = first_of(x)?;
                all.extend(f);
                if !nl {
                    return Some((all, false));
                }
            }
            (all, true)
        }
        Node::Rep { n, min, .. } => {
            let (f, nl) = first_of(n)?;
            (f, nl || *min == 0)
        }
        Node::Look { .. } => (vec![], true),
        Node::BackRef(_) => return None,
    })
}
fn build_first(n: &Node) -> Option<FirstSet> {
    let (items, nullable) = first_of(n)?;
    if nullable {
        return None;
    }
    let mut fs = FirstSet { ascii: [false; 128], items: vec![], any_nonascii: false };
    for c in 0u8..128 {
        let ch = c as char;
        fs.ascii[c as usize] = items.iter().any(|(it, neg, ic)| set_match(it, *neg, *ic, ch));
    }
    fs.items = items;
    Some(fs)
}
impl FirstSet {
    #[inline]
    fn ok(&self, c: char) -> bool {
        if (c as u32) < 128 {
            self.ascii[c as usize]
        } else {
            self.items.iter().any(|(it, neg, ic)| set_match(it, *neg, *ic, c))
        }
    }
}
fn gate(n: Node) -> Node {
    match n {
        Node::Cat(v) => Node::Cat(v.into_iter().map(gate).collect()),
        Node::Alt(v) => Node::Alt(
            v.into_iter()
                .map(|b| {
                    let fs = build_first(&b);
                    let b = gate(b);
                    match fs {
                        Some(f) => Node::Gate(Box::new(f), Box::new(b)),
                        None => b,
                    }
                })
                .collect(),
        ),
        Node::Rep { n, min, max, greedy } => Node::Rep { n: Box::new(gate(*n)), min, max, greedy },
        Node::Group(g, n) => Node::Group(g, Box::new(gate(*n))),
        Node::Look { ahead, neg, n, width } => Node::Look { ahead, neg, n: Box::new(gate(*n)), width },
        x => x,
    }
}
pub static SEEN: std::sync::Mutex<std::collections::BTreeSet<(String, u32)>> = std::sync::Mutex::new(std::collections::BTreeSet::new());
fn images(n: &mut Node) {
    match n {
        Node::Set { items, icase: true, .. } => {
            for it in items.iter_mut() {
                let Item::Range(a, b) = *it else { continue };
                if b as u32 - a as u32 > 1024 {
                    continue;
                }
                let mut img = vec![];
                for ch in (a as u32..=b as u32).filter_map(char::from_u32) {
                    let l = slower(ch);
                    img.push(l as u32);
                    if let Some(f) = fixes_of(l) {
                        img.extend_from_slice(f);
                    }
                }
                img.sort_unstable();
                img.dedup();
                *it = Item::RangeI(a, b, img.into());
            }
        }
        Node::Cat(v) | Node::Alt(v) => v.iter_mut().for_each(images),
        Node::Rep { n, .. } | Node::Group(_, n) | Node::Look { n, .. } | Node::Gate(_, n) => images(n),
        _ => {}
    }
}
fn collect_req(n: &Node, out: &mut Vec<char>) {
    match n {
        Node::Lit(c) => {
            if !out.contains(c) {
                out.push(*c)
            }
        }
        Node::Cat(v) => {
            for x in v {
                collect_req(x, out)
            }
        }
        Node::Group(_, x) => collect_req(x, out),
        Node::Rep { n, min, .. } if *min >= 1 => collect_req(n, out),
        _ => {}
    }
}
fn need_any(n: &Node) -> Option<Vec<char>> {
    match n {
        Node::Lit(c) => Some(vec![*c]),
        Node::Set { items, neg: false, icase: false, .. } => items.iter().map(|it| if let Item::Ch(c) = it { Some(*c) } else { None }).collect::<Option<Vec<char>>>().filter(|v| !v.is_empty()),
        Node::Group(_, x) => need_any(x),
        Node::Rep { n, min, .. } if *min >= 1 => need_any(n),
        Node::Cat(v) => v.iter().filter_map(need_any).min_by_key(|x| x.len()),
        Node::Alt(v) => {
            let mut all: Vec<char> = vec![];
            for x in v {
                for c in need_any(x)? {
                    if !all.contains(&c) {
                        all.push(c);
                    }
                }
            }
            Some(all).filter(|v| !v.is_empty() && v.len() <= 16)
        }
        _ => None,
    }
}
fn is_cat_set(n: &Node, kind: u8) -> bool {
    match n {
        Node::Set { items, neg: false, .. } => matches!(items.as_slice(), [Item::Cat(k)] if *k == kind),
        _ => false,
    }
}
fn ends_in_digits(n: &Node) -> bool {
    let Node::Cat(v) = n else { return false };
    let [.., d, sp, Node::End] = v.as_slice() else { return false };
    if !matches!(sp, Node::Rep { n, min: 0, .. } if is_cat_set(n, 2)) {
        return false;
    }
    let d = match d {
        Node::Group(_, x) => &**x,
        x => x,
    };
    match d {
        Node::Rep { n, min, .. } => *min >= 1 && is_cat_set(n, 0),
        x => is_cat_set(x, 0),
    }
}
fn first_lit(n: &Node) -> Option<char> {
    match n {
        Node::Lit(c) => Some(*c),
        Node::Cat(v) => first_lit(v.first()?),
        Node::Group(_, n) => first_lit(n),
        Node::Rep { n, min, .. } if *min >= 1 => first_lit(n),
        _ => None,
    }
}
fn starts_begin(n: &Node) -> bool {
    match n {
        Node::Begin => true,
        Node::Cat(v) => v.first().map_or(false, starts_begin),
        Node::Group(_, n) => starts_begin(n),
        Node::Alt(v) => v.iter().all(starts_begin),
        _ => false,
    }
}

pub type Caps = Vec<i64>;

struct M<'a> {
    s: &'a [char],
    caps: Caps,
    steps: u64,
    start: usize,
    must_advance: bool,
    fullmatch: bool,
    depth: u32,
}

#[inline]
fn is_word(c: char) -> bool {
    unitab2::is_w(c)
}
fn cat_match(k: u8, c: char) -> bool {
    match k {
        0 => unitab::is_nd(c) || c.is_ascii_digit(),
        1 => !(unitab::is_nd(c) || c.is_ascii_digit()),
        2 => is_space(c),
        3 => !is_space(c),
        4 => is_word(c),
        _ => !is_word(c),
    }
}
fn char_set(items: Vec<Item>, neg: bool, icase: bool) -> Node {
    let mut ascii = [0u64; 2];
    for byte in 0u8..128 {
        if set_match(&items, neg, icase, byte as char) {
            ascii[(byte >> 6) as usize] |= 1u64 << (byte & 63);
        }
    }
    Node::Set { items, neg, icase, ascii }
}
#[inline]
fn in_set(items: &[Item], neg: bool, icase: bool, ascii: &[u64; 2], c: char) -> bool {
    if c.is_ascii() {
        ascii[c as usize >> 6] & (1u64 << (c as u32 & 63)) != 0
    } else {
        set_match(items, neg, icase, c)
    }
}
fn set_match(items: &[Item], neg: bool, icase: bool, c: char) -> bool {
    let c2 = if icase { slower(c) } else { c };
    let mut hit = false;
    for it in items {
        match it {
            Item::Ch(x) => {
                if icase {
                    let lx = slower(*x);
                    if lx == c2 || fixes_of(lx).map_or(false, |f| f.contains(&(c2 as u32))) {
                        hit = true;
                        break;
                    }
                } else if *x == c {
                    hit = true;
                    break;
                }
            }
            Item::Range(a, b) => {
                if icase {
                    if *a <= c2 && c2 <= *b || ((c2 as u32) < 0x110000 && range_icase(*a, *b, c2)) {
                        hit = true;
                        break;
                    }
                } else if *a <= c && c <= *b {
                    hit = true;
                    break;
                }
            }
            Item::RangeI(a, b, img) => {
                if *a <= c2 && c2 <= *b || img.binary_search(&(c2 as u32)).is_ok() {
                    hit = true;
                    break;
                }
            }
            Item::Cat(k) => {
                if cat_match(*k, c2) {
                    hit = true;
                    break;
                }
            }
        }
    }
    hit != neg
}
fn range_icase(a: char, b: char, c2: char) -> bool {
    let (au, bu) = (a as u32, b as u32);
    if bu - au <= 1024 {
        for x in au..=bu {
            if let Some(ch) = char::from_u32(x) {
                let l = slower(ch);
                if l == c2 {
                    return true;
                }
                if let Some(f) = fixes_of(l) {
                    if f.contains(&(c2 as u32)) {
                        return true;
                    }
                }
            }
        }
        false
    } else {
        let u = c2 as u32;
        u >= au && u <= bu
    }
}

impl<'a> M<'a> {
    fn m(&mut self, n: &Node, i: usize, k: &mut dyn FnMut(&mut M<'a>, usize) -> bool) -> bool {
        self.steps += 1;
        match n {
            Node::Empty => k(self, i),
            Node::Gate(f, n) => {
                self.steps -= 1;
                i < self.s.len() && f.ok(self.s[i]) && self.m(n, i, k)
            }
            Node::Lit(c) => i < self.s.len() && self.s[i] == *c && k(self, i + 1),
            Node::LitI(v) => i < self.s.len() && {
                let l = slower(self.s[i]);
                v.contains(&l)
            } && k(self, i + 1),
            Node::Any => i < self.s.len() && self.s[i] != '\n' && k(self, i + 1),
            Node::AnyNl => i < self.s.len() && k(self, i + 1),
            Node::Set { items, neg, icase, ascii } => i < self.s.len() && in_set(items, *neg, *icase, ascii, self.s[i]) && k(self, i + 1),
            Node::Cat(v) => self.cat(v, i, k),
            Node::Alt(v) => {
                for a in v {
                    if self.m(a, i, k) {
                        return true;
                    }
                }
                false
            }
            Node::Group(g, inner) => {
                let g = *g;
                let old = (self.caps[2 * g], self.caps[2 * g + 1]);
                let r = self.m(inner, i, &mut |me: &mut M<'a>, j| {
                    let sv = (me.caps[2 * g], me.caps[2 * g + 1]);
                    me.caps[2 * g] = i as i64;
                    me.caps[2 * g + 1] = j as i64;
                    if k(me, j) {
                        true
                    } else {
                        me.caps[2 * g] = sv.0;
                        me.caps[2 * g + 1] = sv.1;
                        false
                    }
                });
                if !r {
                    self.caps[2 * g] = old.0;
                    self.caps[2 * g + 1] = old.1;
                }
                r
            }
            Node::BackRef(g) => {
                let (a, b) = (self.caps[2 * g], self.caps[2 * g + 1]);
                if a < 0 {
                    return false;
                }
                let l = (b - a) as usize;
                if i + l > self.s.len() {
                    return false;
                }
                for t in 0..l {
                    if self.s[a as usize + t] != self.s[i + t] {
                        return false;
                    }
                }
                k(self, i + l)
            }
            Node::Look { ahead, neg, n, width } => {
                let ok = if *ahead {
                    let saved = self.caps.clone();
                    let r = self.m(n, i, &mut |_, _| true);
                    if *neg || !r {
                        self.caps = saved;
                    }
                    r
                } else {
                    if i < *width {
                        false
                    } else {
                        let st = i - *width;
                        let saved = self.caps.clone();
                        let r = self.m(n, st, &mut |_, j| j == i);
                        if *neg || !r {
                            self.caps = saved;
                        }
                        r
                    }
                };
                if ok != *neg {
                    k(self, i)
                } else {
                    false
                }
            }
            Node::Begin => i == 0 && k(self, i),
            Node::End => (i == self.s.len() || (i + 1 == self.s.len() && self.s[i] == '\n')) && k(self, i),
            Node::EndStr => i == self.s.len() && k(self, i),
            Node::Bound(want) => {
                let a = i > 0 && is_word(self.s[i - 1]);
                let b = i < self.s.len() && is_word(self.s[i]);
                ((a != b) == *want) && k(self, i)
            }
            Node::Rep { n, min, max, greedy } => self.rep(n, *min, *max, *greedy, i, k),
        }
    }
    fn cat(&mut self, v: &[Node], i: usize, k: &mut dyn FnMut(&mut M<'a>, usize) -> bool) -> bool {
        match v.split_first() {
            None => k(self, i),
            Some((h, t)) => {
                if t.is_empty() {
                    self.m(h, i, k)
                } else {
                    self.m(h, i, &mut |me: &mut M<'a>, j| me.cat(t, j, k))
                }
            }
        }
    }
    fn single(n: &Node) -> bool {
        matches!(n, Node::Lit(_) | Node::LitI(_) | Node::Any | Node::AnyNl | Node::Set { .. })
    }
    fn one(&self, n: &Node, i: usize) -> bool {
        if i >= self.s.len() {
            return false;
        }
        let c = self.s[i];
        match n {
            Node::Lit(x) => *x == c,
            Node::LitI(v) => v.contains(&slower(c)),
            Node::Any => c != '\n',
            Node::AnyNl => true,
            Node::Set { items, neg, icase, ascii } => in_set(items, *neg, *icase, ascii, c),
            _ => false,
        }
    }
    fn rep(&mut self, n: &Node, min: u32, max: u32, greedy: bool, i: usize, k: &mut dyn FnMut(&mut M<'a>, usize) -> bool) -> bool {
        if Self::single(n) {
            let mut cnt = 0usize;
            let lim = if max == u32::MAX { usize::MAX } else { max as usize };
            if greedy {
                while cnt < lim && self.one(n, i + cnt) {
                    cnt += 1;
                }
                if cnt < min as usize {
                    return false;
                }
                let mut c = cnt;
                loop {
                    if k(self, i + c) {
                        return true;
                    }
                    if c == min as usize {
                        return false;
                    }
                    c -= 1;
                }
            } else {
                while cnt < min as usize {
                    if !self.one(n, i + cnt) {
                        return false;
                    }
                    cnt += 1;
                }
                loop {
                    if k(self, i + cnt) {
                        return true;
                    }
                    if cnt >= lim || !self.one(n, i + cnt) {
                        return false;
                    }
                    cnt += 1;
                }
            }
        }
        self.rep_gen(n, min, max, greedy, i, 0, usize::MAX, k)
    }
    #[allow(clippy::too_many_arguments)]
    fn rep_gen(&mut self, n: &Node, min: u32, max: u32, greedy: bool, i: usize, count: u32, last: usize, k: &mut dyn FnMut(&mut M<'a>, usize) -> bool) -> bool {
        self.depth += 1;
        if self.depth > 3000 {
            self.steps = u64::MAX / 2;
            self.depth -= 1;
            return false;
        }
        let r = (|| {
            if count < min {
                return self.m(n, i, &mut |me: &mut M<'a>, j| me.rep_gen(n, min, max, greedy, j, count + 1, i, k));
            }
            let can_more = (max == u32::MAX || count < max) && i != last;
            if greedy {
                if can_more && self.m(n, i, &mut |me: &mut M<'a>, j| me.rep_gen(n, min, max, greedy, j, count + 1, i, k)) {
                    return true;
                }
                k(self, i)
            } else {
                if k(self, i) {
                    return true;
                }
                can_more && self.m(n, i, &mut |me: &mut M<'a>, j| me.rep_gen(n, min, max, greedy, j, count + 1, i, k))
            }
        })();
        self.depth -= 1;
        r
    }
}

pub enum Mode {
    Match,
    Full,
    Search,
}
#[derive(Debug)]
pub struct Abort;

impl Regex {
    #[inline]
    pub fn misses_start(&self, s: &str, mode: &Mode) -> bool {
        if matches!(mode, Mode::Search) && !self.anchored { return false; }
        if let Some(fs) = &self.fs {
            if let Some(&c) = s.as_bytes().first() {
                return c.is_ascii() && !fs.ascii[c as usize];
            }
        }
        false
    }
    #[inline]
    pub fn search_class(&self, s: &str) -> Option<bool> {
        match &self.node {
            Node::Set { items, neg, icase, ascii } => Some(s.chars().any(|c| in_set(items, *neg, *icase, ascii, c))),
            _ => None,
        }
    }
    fn attempt(&self, s: &[char], st: usize, must_advance: bool, full: bool, buf: &mut Caps) -> Result<Option<Caps>, Abort> {
        buf.clear();
        buf.resize(2 * (self.ngroups + 1), -1);
        let mut m = M { s, caps: std::mem::take(buf), steps: 0, start: st, must_advance, fullmatch: full, depth: 0 };
        let mut end = usize::MAX;
        let (ma, f) = (must_advance, full);
        let r = m.m(&self.node, st, &mut |me: &mut M, j| {
            if (f && j != me.s.len()) || (ma && j == st) {
                return false;
            }
            end = j;
            true
        });
        let _ = (m.start, m.fullmatch);
        if m.steps >= u64::MAX / 4 || m.steps > 20_000_000 {
            return Err(Abort);
        }
        if r {
            m.caps[0] = st as i64;
            m.caps[1] = end as i64;
            Ok(Some(m.caps))
        } else {
            *buf = m.caps;
            Ok(None)
        }
    }
    pub fn exec(&self, s: &[char], from: usize, mode: Mode, must_advance: bool) -> Result<Option<Caps>, Abort> {
        if RXPROF.load(std::sync::atomic::Ordering::Relaxed) {
            let t0 = std::time::Instant::now();
            let r = self.exec0(s, from, mode, must_advance);
            let dt = t0.elapsed().as_nanos() as u64;
            RXSTAT.with(|m| {
                let mut m = m.borrow_mut();
                let e = m.entry(self.pat.clone()).or_insert((0, 0, 0));
                e.0 += 1;
                e.1 += dt;
                e.2 += (s.len().saturating_sub(from)) as u64;
            });
            return r;
        }
        self.exec0(s, from, mode, must_advance)
    }
    fn exec0(&self, s: &[char], from: usize, mode: Mode, must_advance: bool) -> Result<Option<Caps>, Abort> {
        if !matches!(mode, Mode::Search) {
            if let Some(fs) = &self.fs {
                if let Some(&c) = s.get(from) {
                    if c.is_ascii() && !fs.ascii[c as usize] { return Ok(None); }
                }
            }
        } else if self.page_suffix != 0 && s.len() <= 4096 {
            let mut i = s.len();
            while i > from && is_space(s[i - 1]) { i -= 1; }
            let end = i;
            while i > from && cat_match(0, s[i - 1]) {
                i -= 1;
                if end - i > self.page_suffix as usize { return Ok(None); }
            }
            if i == end || i <= from || !is_space(s[i - 1]) { return Ok(None); }
            i -= 1;
            if self.page_suffix == 4 {
                while i > from && is_space(s[i - 1]) { i -= 1; }
            }
            return Ok(Some(vec![i as i64, s.len() as i64]));
        }
        for c in &self.req {
            if !s[from.min(s.len())..].contains(c) {
                return Ok(None);
            }
        }
        if let Some(set) = &self.any_of {
            if !s[from.min(s.len())..].iter().any(|c| set.contains(c)) {
                return Ok(None);
            }
        }
        if self.digit_end && !s.iter().rev().find(|&&c| !is_space(c)).map_or(false, |&c| cat_match(0, c)) {
            return Ok(None);
        }
        let mut buf: Caps = Vec::new();
        match mode {
            Mode::Match => self.attempt(s, from, must_advance, false, &mut buf),
            Mode::Full => self.attempt(s, from, must_advance, true, &mut buf),
            Mode::Search => {
                let mut st = from;
                let mut ma = must_advance;
                while st <= s.len() {
                    if let Some(f) = self.first {
                        if !ma {
                            match s[st..].iter().position(|&c| c == f) {
                                Some(p) => st += p,
                                None => return Ok(None),
                            }
                        }
                    }
                    if self.anchored && st > 0 {
                        return Ok(None);
                    }
                    if let Some(fs) = &self.fs {
                        if !ma {
                            match s[st..].iter().position(|&c| fs.ok(c)) {
                                Some(p) => st += p,
                                None => return Ok(None),
                            }
                        } else if st >= s.len() || !fs.ok(s[st]) {
                            ma = false;
                            st += 1;
                            continue;
                        }
                    }
                    if let Some(c) = self.attempt(s, st, ma, false, &mut buf)? {
                        return Ok(Some(c));
                    }
                    ma = false;
                    st += 1;
                }
                Ok(None)
            }
        }
    }
}

pub static RXPROF: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
thread_local! {
    pub static RXSTAT: std::cell::RefCell<std::collections::HashMap<String, (u64, u64, u64)>> = std::cell::RefCell::new(Default::default());
}

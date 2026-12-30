// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use crate::unitab;
use crate::unitab2;
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

#[derive(Clone, Debug)]
enum ClsItem {
    Range(char, char),
    Digit(bool),
    Space(bool),
    Word(bool),
}
#[derive(Clone, Debug)]
struct Cls {
    neg: bool,
    items: Vec<ClsItem>,
    icase: bool,
}
#[derive(Clone, Debug)]
enum Node {
    Char(char, bool),
    Any(bool),
    Cls(Cls),
    Digit(bool),
    Space(bool),
    Word(bool),
    Bol(bool),
    Eol(bool),
    StrStart,
    StrEnd,
    WordB(bool),
    Cat(Vec<Node>),
    Alt(Vec<Node>),
    Rep(Box<Node>, usize, usize, bool),
    Group(Box<Node>, usize),
    Look(Box<Node>, bool, bool),
    Backref(usize, bool),
    Empty,
}
#[derive(Clone, Debug)]
enum Ins {
    Char(char, bool),
    Any(bool),
    Cls(Rc<Cls>),
    Digit(bool),
    Space(bool),
    Word(bool),
    Bol(bool),
    Eol(bool),
    StrStart,
    StrEnd,
    WordB(bool),
    Split(usize, usize),
    Jmp(usize),
    Save(usize),
    Look(usize, usize, bool, bool),
    Backref(usize, bool),
    Mark(usize),
    Progress(usize),
    Match,
}
pub struct Re {
    prog: Vec<Ins>,
    ngroups: usize,
    nslots: usize,
    first: Option<Vec<usize>>,
    ascii_first: u128,
    at_start: bool,
}
pub struct Caps<'a> {
    pub s: &'a [char],
    pub g: Vec<Option<(usize, usize)>>,
}
impl<'a> Caps<'a> {
    pub fn start(&self) -> usize {
        self.g[0].unwrap().0
    }
    pub fn end(&self) -> usize {
        self.g[0].unwrap().1
    }
    pub fn group(&self, i: usize) -> Option<String> {
        self.g.get(i).copied().flatten().map(|(a, b)| self.s[a..b].iter().collect())
    }
    pub fn span(&self, i: usize) -> Option<(usize, usize)> {
        self.g.get(i).copied().flatten()
    }
}

struct P<'a> {
    c: &'a [char],
    i: usize,
    ng: usize,
    icase: bool,
    dotall: bool,
    multi: bool,
}
impl<'a> P<'a> {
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
    fn alt(&mut self) -> Node {
        let mut alts = vec![self.cat()];
        while self.eat('|') {
            alts.push(self.cat());
        }
        if alts.len() == 1 {
            alts.pop().unwrap()
        } else {
            Node::Alt(alts)
        }
    }
    fn cat(&mut self) -> Node {
        let mut v = vec![];
        while let Some(ch) = self.peek() {
            if ch == '|' || ch == ')' {
                break;
            }
            let a = self.atom();
            let a = self.quant(a);
            v.push(a);
        }
        if v.len() == 1 {
            v.pop().unwrap()
        } else {
            Node::Cat(v)
        }
    }
    fn num(&mut self) -> Option<usize> {
        let s = self.i;
        while self.peek().map_or(false, |c| c.is_ascii_digit()) {
            self.i += 1;
        }
        if s == self.i {
            None
        } else {
            Some(self.c[s..self.i].iter().collect::<String>().parse().unwrap())
        }
    }
    fn quant(&mut self, a: Node) -> Node {
        let (lo, hi) = match self.peek() {
            Some('*') => {
                self.i += 1;
                (0, usize::MAX)
            }
            Some('+') => {
                self.i += 1;
                (1, usize::MAX)
            }
            Some('?') => {
                self.i += 1;
                (0, 1)
            }
            Some('{') => {
                let save = self.i;
                self.i += 1;
                let lo = self.num();
                let r;
                if self.eat(',') {
                    let hi = self.num();
                    r = Some((lo.unwrap_or(0), hi.unwrap_or(usize::MAX)));
                } else {
                    r = lo.map(|x| (x, x));
                }
                if r.is_some() && self.eat('}') {
                    r.unwrap()
                } else {
                    self.i = save;
                    return a;
                }
            }
            _ => return a,
        };
        let lazy = self.eat('?');
        Node::Rep(Box::new(a), lo, hi, !lazy)
    }
    fn esc_class(&mut self, ch: char) -> Option<ClsItem> {
        Some(match ch {
            'd' => ClsItem::Digit(true),
            'D' => ClsItem::Digit(false),
            's' => ClsItem::Space(true),
            'S' => ClsItem::Space(false),
            'w' => ClsItem::Word(true),
            'W' => ClsItem::Word(false),
            _ => return None,
        })
    }
    fn esc_char(&mut self, ch: char) -> char {
        match ch {
            'n' => '\n',
            't' => '\t',
            'r' => '\r',
            'f' => '\x0c',
            'v' => '\x0b',
            'a' => '\x07',
            '0' => '\0',
            'x' => {
                let h: String = self.c[self.i..self.i + 2].iter().collect();
                self.i += 2;
                char::from_u32(u32::from_str_radix(&h, 16).unwrap()).unwrap()
            }
            'u' => {
                let h: String = self.c[self.i..self.i + 4].iter().collect();
                self.i += 4;
                char::from_u32(u32::from_str_radix(&h, 16).unwrap()).unwrap()
            }
            'U' => {
                let h: String = self.c[self.i..self.i + 8].iter().collect();
                self.i += 8;
                char::from_u32(u32::from_str_radix(&h, 16).unwrap()).unwrap()
            }
            c => c,
        }
    }
    fn class(&mut self) -> Node {
        let neg = self.eat('^');
        let mut items = vec![];
        let mut first = true;
        loop {
            let ch = self.peek().expect("unterminated class");
            self.i += 1;
            if ch == ']' && !first {
                break;
            }
            first = false;
            let lo;
            if ch == '\\' {
                let e = self.peek().unwrap();
                self.i += 1;
                if let Some(it) = self.esc_class(e) {
                    items.push(it);
                    continue;
                }
                lo = self.esc_char(e);
            } else {
                lo = ch;
            }
            if self.peek() == Some('-') && self.c.get(self.i + 1).map_or(false, |&c| c != ']') {
                self.i += 1;
                let h = self.peek().unwrap();
                self.i += 1;
                let hi = if h == '\\' {
                    let e = self.peek().unwrap();
                    self.i += 1;
                    self.esc_char(e)
                } else {
                    h
                };
                items.push(ClsItem::Range(lo, hi));
            } else {
                items.push(ClsItem::Range(lo, lo));
            }
        }
        Node::Cls(Cls { neg, items, icase: self.icase })
    }
    fn atom(&mut self) -> Node {
        let ch = self.peek().unwrap();
        self.i += 1;
        match ch {
            '.' => Node::Any(self.dotall),
            '^' => Node::Bol(self.multi),
            '$' => Node::Eol(self.multi),
            '[' => self.class(),
            '(' => {
                if self.eat('?') {
                    let k = self.peek().unwrap();
                    self.i += 1;
                    match k {
                        ':' => {
                            let n = self.alt();
                            self.eat(')');
                            n
                        }
                        '=' | '!' => {
                            let n = self.alt();
                            self.eat(')');
                            Node::Look(Box::new(n), true, k == '!')
                        }
                        '<' => {
                            let k2 = self.peek().unwrap();
                            self.i += 1;
                            let n = self.alt();
                            self.eat(')');
                            Node::Look(Box::new(n), false, k2 == '!')
                        }
                        'P' => panic!("named groups unsupported"),
                        _ => {
                            self.i -= 1;
                            let mut on = true;
                            let save = (self.icase, self.dotall, self.multi);
                            loop {
                                let f = self.peek().unwrap();
                                self.i += 1;
                                match f {
                                    '-' => on = false,
                                    'i' => self.icase = on,
                                    's' => self.dotall = on,
                                    'm' => self.multi = on,
                                    ':' => {
                                        let n = self.alt();
                                        self.eat(')');
                                        self.icase = save.0;
                                        self.dotall = save.1;
                                        self.multi = save.2;
                                        return n;
                                    }
                                    ')' => return Node::Empty,
                                    _ => panic!("bad flag"),
                                }
                            }
                        }
                    }
                } else {
                    self.ng += 1;
                    let idx = self.ng;
                    let n = self.alt();
                    self.eat(')');
                    Node::Group(Box::new(n), idx)
                }
            }
            '\\' => {
                let e = self.peek().unwrap();
                self.i += 1;
                match e {
                    'd' => Node::Digit(true),
                    'D' => Node::Digit(false),
                    's' => Node::Space(true),
                    'S' => Node::Space(false),
                    'w' => Node::Word(true),
                    'W' => Node::Word(false),
                    'b' => Node::WordB(true),
                    'B' => Node::WordB(false),
                    'A' => Node::StrStart,
                    'Z' => Node::StrEnd,
                    '1'..='9' => Node::Backref(e.to_digit(10).unwrap() as usize, self.icase),
                    _ => Node::Char(self.esc_char(e), self.icase),
                }
            }
            c => Node::Char(c, self.icase),
        }
    }
}

struct Comp {
    prog: Vec<Ins>,
    nslots: usize,
}
impl Comp {
    fn emit(&mut self, n: &Node) {
        match n {
            Node::Char(c, i) => self.prog.push(Ins::Char(*c, *i)),
            Node::Any(d) => self.prog.push(Ins::Any(*d)),
            Node::Cls(c) => self.prog.push(Ins::Cls(Rc::new(c.clone()))),
            Node::Digit(b) => self.prog.push(Ins::Digit(*b)),
            Node::Space(b) => self.prog.push(Ins::Space(*b)),
            Node::Word(b) => self.prog.push(Ins::Word(*b)),
            Node::Bol(m) => self.prog.push(Ins::Bol(*m)),
            Node::Eol(m) => self.prog.push(Ins::Eol(*m)),
            Node::StrStart => self.prog.push(Ins::StrStart),
            Node::StrEnd => self.prog.push(Ins::StrEnd),
            Node::WordB(b) => self.prog.push(Ins::WordB(*b)),
            Node::Empty => {}
            Node::Backref(i, ic) => self.prog.push(Ins::Backref(*i, *ic)),
            Node::Cat(v) => {
                for x in v {
                    self.emit(x)
                }
            }
            Node::Alt(v) => {
                let mut jmps = vec![];
                for (k, x) in v.iter().enumerate() {
                    if k + 1 < v.len() {
                        let sp = self.prog.len();
                        self.prog.push(Ins::Split(0, 0));
                        self.emit(x);
                        jmps.push(self.prog.len());
                        self.prog.push(Ins::Jmp(0));
                        let nx = self.prog.len();
                        self.prog[sp] = Ins::Split(sp + 1, nx);
                    } else {
                        self.emit(x);
                    }
                }
                let end = self.prog.len();
                for j in jmps {
                    self.prog[j] = Ins::Jmp(end);
                }
            }
            Node::Group(x, i) => {
                self.prog.push(Ins::Save(2 * i));
                self.emit(x);
                self.prog.push(Ins::Save(2 * i + 1));
            }
            Node::Look(x, ahead, neg) => {
                let at = self.prog.len();
                self.prog.push(Ins::Look(0, 0, *ahead, *neg));
                self.emit(x);
                self.prog.push(Ins::Match);
                let end = self.prog.len();
                self.prog[at] = Ins::Look(at + 1, end, *ahead, *neg);
            }
            Node::Rep(x, lo, hi, greedy) => {
                for _ in 0..*lo {
                    self.emit(x);
                }
                if *hi == usize::MAX {
                    let slot = self.nslots;
                    self.nslots += 1;
                    let sp = self.prog.len();
                    self.prog.push(Ins::Split(0, 0));
                    self.prog.push(Ins::Mark(slot));
                    self.emit(x);
                    self.prog.push(Ins::Progress(slot));
                    self.prog.push(Ins::Jmp(sp));
                    let end = self.prog.len();
                    self.prog[sp] = if *greedy { Ins::Split(sp + 1, end) } else { Ins::Split(end, sp + 1) };
                } else {
                    let mut splits = vec![];
                    for _ in *lo..*hi {
                        splits.push(self.prog.len());
                        self.prog.push(Ins::Split(0, 0));
                        self.emit(x);
                    }
                    let end = self.prog.len();
                    for sp in splits {
                        self.prog[sp] = if *greedy { Ins::Split(sp + 1, end) } else { Ins::Split(end, sp + 1) };
                    }
                }
            }
        }
    }
}

fn lower1(c: char) -> char {
    if c.is_ascii() {
        return c.to_ascii_lowercase();
    }
    if crate::e2e::mail::common::newer_case(c) {
        return c;
    }
    let mut it = c.to_lowercase();
    let a = it.next().unwrap();
    if it.next().is_some() {
        c
    } else {
        a
    }
}
fn ceq(a: char, b: char) -> bool {
    a == b || lower1(a) == lower1(b)
}
pub fn is_space(c: char) -> bool {
    crate::util::is_space(c)
}
pub fn is_word(c: char) -> bool {
    unitab2::is_w(c)
}
pub fn is_digit(c: char) -> bool {
    c.is_ascii_digit() || (!c.is_ascii() && unitab::is_nd(c))
}
fn cls_match(cl: &Cls, c: char) -> bool {
    let test = |c: char| -> bool {
        cl.items.iter().any(|it| match it {
            ClsItem::Range(a, b) => *a <= c && c <= *b,
            ClsItem::Digit(p) => is_digit(c) == *p,
            ClsItem::Space(p) => is_space(c) == *p,
            ClsItem::Word(p) => is_word(c) == *p,
        })
    };
    let mut m = test(c);
    if !m && cl.icase {
        let l = lower1(c);
        let mut u = c.to_uppercase();
        let u1 = u.next().unwrap();
        let u1 = if u.next().is_some() || crate::e2e::mail::common::newer_case(c) { c } else { u1 };
        m = (l != c && test(l)) || (u1 != c && test(u1));
    }
    m != cl.neg
}

struct M<'a> {
    p: &'a [Ins],
    s: &'a [char],
    steps: usize,
}
impl<'a> M<'a> {
    fn wordb(&self, pos: usize) -> bool {
        let a = pos > 0 && is_word(self.s[pos - 1]);
        let b = pos < self.s.len() && is_word(self.s[pos]);
        a != b
    }
    fn run(&mut self, mut ip: usize, mut pos: usize, caps: &mut Vec<Option<usize>>, slots: &mut Vec<usize>, endpos: &mut usize) -> bool {
        enum Bt {
            Alt(usize, usize),
            Cap(usize, Option<usize>),
            Slot(usize, usize),
        }
        let mut st: Vec<Bt> = vec![];
        loop {
            self.steps += 1;
            let ok = match &self.p[ip] {
                Ins::Match => {
                    *endpos = pos;
                    return true;
                }
                Ins::Char(c, ic) => {
                    if pos < self.s.len() && (self.s[pos] == *c || (*ic && ceq(self.s[pos], *c))) {
                        pos += 1;
                        ip += 1;
                        true
                    } else {
                        false
                    }
                }
                Ins::Any(d) => {
                    if pos < self.s.len() && (*d || self.s[pos] != '\n') {
                        pos += 1;
                        ip += 1;
                        true
                    } else {
                        false
                    }
                }
                Ins::Cls(cl) => {
                    if pos < self.s.len() && cls_match(cl, self.s[pos]) {
                        pos += 1;
                        ip += 1;
                        true
                    } else {
                        false
                    }
                }
                Ins::Digit(p) => {
                    if pos < self.s.len() && is_digit(self.s[pos]) == *p {
                        pos += 1;
                        ip += 1;
                        true
                    } else {
                        false
                    }
                }
                Ins::Space(p) => {
                    if pos < self.s.len() && is_space(self.s[pos]) == *p {
                        pos += 1;
                        ip += 1;
                        true
                    } else {
                        false
                    }
                }
                Ins::Word(p) => {
                    if pos < self.s.len() && is_word(self.s[pos]) == *p {
                        pos += 1;
                        ip += 1;
                        true
                    } else {
                        false
                    }
                }
                Ins::Bol(m) => {
                    if pos == 0 || (*m && self.s[pos - 1] == '\n') {
                        ip += 1;
                        true
                    } else {
                        false
                    }
                }
                Ins::Eol(m) => {
                    let n = self.s.len();
                    if pos == n || (pos + 1 == n && self.s[pos] == '\n') || (*m && self.s[pos] == '\n') {
                        ip += 1;
                        true
                    } else {
                        false
                    }
                }
                Ins::StrStart => {
                    if pos == 0 {
                        ip += 1;
                        true
                    } else {
                        false
                    }
                }
                Ins::StrEnd => {
                    if pos == self.s.len() {
                        ip += 1;
                        true
                    } else {
                        false
                    }
                }
                Ins::WordB(p) => {
                    if self.wordb(pos) == *p {
                        ip += 1;
                        true
                    } else {
                        false
                    }
                }
                Ins::Split(a, b) => {
                    st.push(Bt::Alt(*b, pos));
                    ip = *a;
                    true
                }
                Ins::Jmp(a) => {
                    ip = *a;
                    true
                }
                Ins::Save(k) => {
                    st.push(Bt::Cap(*k, caps[*k]));
                    caps[*k] = Some(pos);
                    ip += 1;
                    true
                }
                Ins::Mark(k) => {
                    st.push(Bt::Slot(*k, slots[*k]));
                    slots[*k] = pos;
                    ip += 1;
                    true
                }
                Ins::Progress(k) => {
                    if slots[*k] == pos {
                        false
                    } else {
                        ip += 1;
                        true
                    }
                }
                Ins::Backref(g, ic) => match (caps[2 * g], caps[2 * g + 1]) {
                    (Some(a), Some(b)) => {
                        let n = b - a;
                        if pos + n <= self.s.len() && (0..n).all(|k| self.s[a + k] == self.s[pos + k] || (*ic && ceq(self.s[a + k], self.s[pos + k]))) {
                            pos += n;
                            ip += 1;
                            true
                        } else {
                            false
                        }
                    }
                    _ => false,
                },
                Ins::Look(start, end, ahead, neg) => {
                    let mut found = false;
                    if *ahead {
                        let mut c2 = caps.clone();
                        let mut e = 0;
                        found = self.run(*start, pos, &mut c2, slots, &mut e);
                        if found && !*neg {
                            for k in 0..caps.len() {
                                if caps[k] != c2[k] {
                                    st.push(Bt::Cap(k, caps[k]));
                                    caps[k] = c2[k];
                                }
                            }
                        }
                    } else {
                        for b in (0..=pos).rev() {
                            let mut c2 = caps.clone();
                            let mut e = 0;
                            let sub = M { p: self.p, s: &self.s[..pos], steps: 0 };
                            let mut sub = sub;
                            if sub.run(*start, b, &mut c2, slots, &mut e) && e == pos {
                                found = true;
                                break;
                            }
                        }
                    }
                    if found != *neg {
                        ip = *end;
                        true
                    } else {
                        false
                    }
                }
            };
            if !ok {
                loop {
                    match st.pop() {
                        None => return false,
                        Some(Bt::Alt(i, p)) => {
                            ip = i;
                            pos = p;
                            break;
                        }
                        Some(Bt::Cap(k, v)) => caps[k] = v,
                        Some(Bt::Slot(k, v)) => slots[k] = v,
                    }
                }
            }
        }
    }
}

impl Re {
    pub fn new(pat: &str, ic: bool) -> Re {
        Re::with(pat, ic, false, false)
    }
    pub fn with(pat: &str, ic: bool, dotall: bool, multi: bool) -> Re {
        let chars: Vec<char> = pat.chars().collect();
        let mut p = P { c: &chars, i: 0, ng: 0, icase: ic, dotall, multi };
        let n = p.alt();
        assert!(p.i == chars.len(), "regex parse error in {}", pat);
        let mut c = Comp { prog: vec![], nslots: 0 };
        c.prog.push(Ins::Save(0));
        c.emit(&n);
        c.prog.push(Ins::Save(1));
        c.prog.push(Ins::Match);
        let at_start = matches!(c.prog.get(1), Some(Ins::StrStart) | Some(Ins::Bol(false)));
        let mut re = Re { prog: c.prog, ngroups: p.ng, nslots: c.nslots, first: None, ascii_first: 0, at_start };
        re.first = re.first_set();
        if re.first.is_some() {
            re.ascii_first = (0..128u8).filter(|&b| re.can_start(b as char)).fold(0, |m, b| m | 1u128 << b);
        }
        re
    }
    fn first_set(&self) -> Option<Vec<usize>> {
        let (mut todo, mut seen, mut out) = (vec![0usize], vec![false; self.prog.len()], vec![]);
        while let Some(ip) = todo.pop() {
            if std::mem::replace(&mut seen[ip], true) {
                continue;
            }
            match &self.prog[ip] {
                Ins::Char(..) | Ins::Any(_) | Ins::Cls(_) | Ins::Digit(_) | Ins::Space(_) | Ins::Word(_) => out.push(ip),
                Ins::Split(a, b) => todo.extend([*a, *b]),
                Ins::Jmp(a) => todo.push(*a),
                Ins::Look(_, end, _, _) => todo.push(*end),
                Ins::Bol(_) | Ins::Eol(_) | Ins::StrStart | Ins::StrEnd | Ins::WordB(_) | Ins::Save(_) | Ins::Mark(_) | Ins::Progress(_) => todo.push(ip + 1),
                Ins::Backref(..) | Ins::Match => return None,
            }
        }
        Some(out)
    }
    fn can_start(&self, x: char) -> bool {
        self.first.as_ref().unwrap().iter().any(|&ip| match &self.prog[ip] {
            Ins::Char(c, ic) => x == *c || (*ic && ceq(x, *c)),
            Ins::Any(d) => *d || x != '\n',
            Ins::Cls(cl) => cls_match(cl, x),
            Ins::Digit(p) => is_digit(x) == *p,
            Ins::Space(p) => is_space(x) == *p,
            Ins::Word(p) => is_word(x) == *p,
            _ => true,
        })
    }
    pub fn match_at<'a>(&self, s: &'a [char], pos: usize) -> Option<Caps<'a>> {
        let mut caps = vec![None; 2 * (self.ngroups + 1)];
        let mut slots = vec![usize::MAX; self.nslots];
        let mut m = M { p: &self.prog, s, steps: 0 };
        let mut e = 0;
        if m.run(0, pos, &mut caps, &mut slots, &mut e) {
            Some(Caps { s, g: (0..=self.ngroups).map(|i| match (caps[2 * i], caps[2 * i + 1]) { (Some(a), Some(b)) => Some((a, b)), _ => None }).collect() })
        } else {
            None
        }
    }
    pub fn search_from<'a>(&self, s: &'a [char], from: usize) -> Option<Caps<'a>> {
        for p in from..=s.len() {
            if self.at_start && p > 0 {
                break;
            }
            if self.first.is_some() {
                match s.get(p) {
                    Some(&x) if if (x as u32) < 128 { self.ascii_first >> (x as u32) & 1 == 1 } else { self.can_start(x) } => {}
                    _ => continue,
                }
            }
            if let Some(c) = self.match_at(s, p) {
                return Some(c);
            }
        }
        None
    }
}

thread_local! {
    static CACHE: RefCell<[HashMap<String, Rc<Re>, std::hash::BuildHasherDefault<Fnv>>; 2]> = RefCell::new(Default::default());
}
pub struct Fnv(u64);
impl Default for Fnv {
    fn default() -> Fnv {
        Fnv(0xcbf29ce484222325)
    }
}
impl std::hash::Hasher for Fnv {
    fn finish(&self) -> u64 {
        self.0
    }
    fn write(&mut self, b: &[u8]) {
        let mut it = b.chunks_exact(8);
        for c in &mut it {
            self.0 = (self.0.rotate_left(5) ^ u64::from_le_bytes(c.try_into().unwrap())).wrapping_mul(0x517cc1b727220a95);
        }
        for &x in it.remainder() {
            self.0 = (self.0 ^ x as u64).wrapping_mul(0x100000001b3);
        }
    }
}
pub fn get(pat: &str, ic: bool) -> Rc<Re> {
    CACHE.with(|c| {
        let mut c = c.borrow_mut();
        let m = &mut c[ic as usize];
        if let Some(r) = m.get(pat) {
            return r.clone();
        }
        let r = Rc::new(Re::new(pat, ic));
        m.insert(pat.to_string(), r.clone());
        r
    })
}
pub fn chars(s: &str) -> Vec<char> {
    s.chars().collect()
}
pub fn is_match(pat: &str, s: &str) -> bool {
    let cs = chars(s);
    get(pat, false).match_at(&cs, 0).is_some()
}
pub fn is_match_i(pat: &str, s: &str) -> bool {
    let cs = chars(s);
    get(pat, true).match_at(&cs, 0).is_some()
}
pub fn is_search(pat: &str, s: &str) -> bool {
    let cs = chars(s);
    get(pat, false).search_from(&cs, 0).is_some()
}
pub fn is_search_i(pat: &str, s: &str) -> bool {
    let cs = chars(s);
    get(pat, true).search_from(&cs, 0).is_some()
}
pub fn m_groups(pat: &str, s: &str) -> Option<Vec<Option<String>>> {
    let cs = chars(s);
    get(pat, false).match_at(&cs, 0).map(|c| (0..c.g.len()).map(|i| c.group(i)).collect())
}
pub fn s_groups(pat: &str, s: &str) -> Option<Vec<Option<String>>> {
    let cs = chars(s);
    get(pat, false).search_from(&cs, 0).map(|c| (0..c.g.len()).map(|i| c.group(i)).collect())
}
pub fn is_fullmatch(pat: &str, s: &str) -> bool {
    let cs = chars(s);
    get(&format!("(?:{})\\Z", pat), false).match_at(&cs, 0).is_some()
}
pub fn sub_with(re: &Re, s: &str, count: usize, f: &mut dyn FnMut(&Caps) -> String) -> String {
    let cs = chars(s);
    let mut out = String::new();
    let mut pos = 0;
    let mut last = 0;
    let mut n = 0;
    while pos <= cs.len() && (count == 0 || n < count) {
        match re.search_from(&cs, pos) {
            None => break,
            Some(c) => {
                let (a, b) = (c.start(), c.end());
                out.extend(cs[last..a].iter());
                out.push_str(&f(&c));
                last = b;
                n += 1;
                if b == a {
                    if a < cs.len() {
                        out.push(cs[a]);
                    }
                    last = a + 1;
                    pos = a + 1;
                } else {
                    pos = b;
                }
            }
        }
    }
    if last < cs.len() {
        out.extend(cs[last..].iter());
    }
    out
}
pub fn sub(pat: &str, repl: &str, s: &str) -> String {
    let re = get(pat, false);
    sub_with(&re, s, 0, &mut |_| repl.to_string())
}
pub fn sub_i(pat: &str, repl: &str, s: &str) -> String {
    let re = get(pat, true);
    sub_with(&re, s, 0, &mut |_| repl.to_string())
}
pub fn findall(pat: &str, s: &str) -> Vec<String> {
    let re = get(pat, false);
    let cs = chars(s);
    let mut out = vec![];
    let mut pos = 0;
    while pos <= cs.len() {
        match re.search_from(&cs, pos) {
            None => break,
            Some(c) => {
                out.push(if re.ngroups == 0 { c.group(0).unwrap() } else { c.group(1).unwrap_or_default() });
                pos = if c.end() == c.start() { c.end() + 1 } else { c.end() };
            }
        }
    }
    out
}
pub fn finditer(pat: &str, s: &str) -> Vec<Vec<Option<(usize, usize)>>> {
    let re = get(pat, false);
    let cs = chars(s);
    let mut out = vec![];
    let mut pos = 0;
    while pos <= cs.len() {
        match re.search_from(&cs, pos) {
            None => break,
            Some(c) => {
                pos = if c.end() == c.start() { c.end() + 1 } else { c.end() };
                out.push(c.g);
            }
        }
    }
    out
}

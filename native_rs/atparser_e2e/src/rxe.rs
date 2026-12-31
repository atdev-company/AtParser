// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use crate::htuni::ALNUM;
use crate::unitab;

#[derive(Debug)]
enum Item {
    R(char, char),
    Digit,
    NDigit,
    Space,
    NSpace,
    Word,
    NWord,
}
#[derive(Debug)]
struct Set {
    neg: bool,
    items: Vec<Item>,
}
#[derive(Debug)]
enum Node {
    Lit(char),
    Any,
    Set(Set),
    Bol,
    Eol,
    WordB,
    NWordB,
    Group(Box<Node>, Option<usize>),
    Alt(Vec<Node>),
    Seq(Vec<Node>),
    Rep(Box<Node>, u32, u32, bool),
    Look(Box<Node>, bool),
    Empty,
}
pub struct Rx {
    node: Node,
    ncap: usize,
    icase: bool,
    dotall: bool,
    multi: bool,
    names: Vec<(String, usize)>,
    anchored: bool,
    pre: Option<Box<Pre>>,
    need: Option<Box<Pre>>,
    plus: bool,
    pat: String,
}
pub static RXE_PROF: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
thread_local! {
    pub static RXE_STAT: std::cell::RefCell<std::collections::HashMap<String, (u64, u64, u64)>> = std::cell::RefCell::new(Default::default());
}
fn rxe_rec(pat: &str, t0: std::time::Instant, len: usize) {
    let dt = t0.elapsed().as_nanos() as u64;
    RXE_STAT.with(|m| {
        let mut m = m.borrow_mut();
        let e = m.entry(pat.to_string()).or_insert((0, 0, 0));
        e.0 += 1;
        e.1 += dt;
        e.2 += len as u64;
    });
}
pub type Caps = Vec<Option<(usize, usize)>>;

fn in_ranges(t: &[(u32, u32)], c: u32) -> bool {
    let (mut lo, mut hi) = (0usize, t.len());
    while lo < hi {
        let m = (lo + hi) / 2;
        if c < t[m].0 {
            hi = m
        } else if c > t[m].1 {
            lo = m + 1
        } else {
            return true;
        }
    }
    false
}
pub fn is_alnum(c: char) -> bool {
    if c.is_ascii() {
        return c.is_ascii_alphanumeric();
    }
    in_ranges(ALNUM, c as u32)
}
pub fn is_word(c: char) -> bool {
    c == '_' || is_alnum(c)
}
pub fn is_digit_re(c: char) -> bool {
    if c.is_ascii() {
        return c.is_ascii_digit();
    }
    unitab::is_nd(c)
}
/// kana, CJK ideographs, Hangul syllables: letters without a second case
#[inline]
fn caseless(c: char) -> bool {
    matches!(c as u32, 0x3040..=0x30ff | 0x4e00..=0x9fff | 0xac00..=0xd7a3)
}
fn fold(c: char) -> char {
    if c.is_ascii() {
        return c.to_ascii_lowercase();
    }
    if caseless(c) {
        return c;
    }
    let mut l = c.to_lowercase();
    match (l.next(), l.next()) {
        (Some(x), None) => x,
        _ => c,
    }
}
fn upper1(c: char) -> char {
    if c.is_ascii() {
        return c.to_ascii_uppercase();
    }
    if caseless(c) {
        return c;
    }
    let mut l = c.to_uppercase();
    match (l.next(), l.next()) {
        (Some(x), None) => x,
        _ => c,
    }
}
fn exotic(c: char) -> bool {
    matches!(c, '\u{17f}' | '\u{212a}' | '\u{131}' | '\u{130}')
}

/// The characters a match can begin with, for a pattern that cannot match the empty string: a place that starts
/// with any other character is not worth a backtracking attempt.
#[derive(Debug)]
struct Pre {
    ascii: u128,
    set: Set,
    icase: bool,
}
impl Pre {
    fn new(node: &Node, icase: bool) -> Option<Box<Pre>> {
        let mut items = vec![];
        if starts(node, icase, &mut items)? {
            return None;
        }
        Some(Pre::of(items, icase))
    }
    /// Characters of which every match holds at least one: a text without any of them has no match.
    fn need(node: &Node, icase: bool) -> Option<Box<Pre>> {
        Some(Pre::of(needs(node)?.1, icase))
    }
    fn of(items: Vec<Item>, icase: bool) -> Box<Pre> {
        let set = Set { neg: false, items };
        let ascii = (0u8..128).filter(|&b| set.has(b as char, icase)).fold(0u128, |m, b| m | 1 << b);
        Box::new(Pre { ascii, set, icase })
    }
    fn found(&self, s: &str) -> bool {
        s.chars().any(|c| self.may(c))
    }
    #[inline]
    fn may(&self, c: char) -> bool {
        if c.is_ascii() {
            return self.ascii >> (c as u32) & 1 != 0;
        }
        // an exotic letter must reach the engine, which hands such a text over
        (self.icase && exotic(c)) || self.set.has(c, self.icase)
    }
}
impl Item {
    fn copy(&self) -> Item {
        match self {
            Item::R(a, b) => Item::R(*a, *b),
            Item::Digit => Item::Digit,
            Item::NDigit => Item::NDigit,
            Item::Space => Item::Space,
            Item::NSpace => Item::NSpace,
            Item::Word => Item::Word,
            Item::NWord => Item::NWord,
        }
    }
}
/// (how common, items): the narrowest set of which every match of n must contain a character; None when there is none.
fn needs(n: &Node) -> Option<(u64, Vec<Item>)> {
    match n {
        Node::Lit(c) => Some((1, vec![Item::R(*c, *c)])),
        Node::Set(st) if !st.neg => {
            let mut size = 0u64;
            for i in &st.items {
                size += match i {
                    Item::R(a, b) => (*b as u64).saturating_sub(*a as u64) + 1,
                    Item::Digit => 30,
                    _ => return None,
                };
            }
            Some((size, st.items.iter().map(Item::copy).collect()))
        }
        Node::Group(inner, _) => needs(inner),
        Node::Seq(v) => v.iter().filter_map(needs).min_by_key(|x| x.0),
        Node::Rep(inner, mn, _, _) if *mn >= 1 => needs(inner),
        Node::Alt(v) => {
            let (mut size, mut items) = (0u64, vec![]);
            for a in v {
                let (n, i) = needs(a)?;
                size = size.saturating_add(n);
                items.extend(i);
            }
            (items.len() <= 64).then_some((size, items))
        }
        _ => None,
    }
}
/// Adds the possible first characters of n to out; Some(true) when n can also match nothing; None when unknown.
fn starts(n: &Node, ic: bool, out: &mut Vec<Item>) -> Option<bool> {
    Some(match n {
        Node::Lit(c) => {
            out.push(Item::R(*c, *c));
            false
        }
        Node::Set(st) if !st.neg => {
            out.extend(st.items.iter().map(Item::copy));
            false
        }
        Node::Set(_) | Node::Any => return None,
        Node::Empty | Node::Bol | Node::Eol | Node::WordB | Node::NWordB => true,
        Node::Look(..) if !ic => true,
        Node::Look(..) => return None,
        Node::Group(inner, _) => starts(inner, ic, out)?,
        Node::Alt(v) => {
            let mut empty = false;
            for a in v {
                empty |= starts(a, ic, out)?;
            }
            empty
        }
        Node::Seq(v) => {
            for x in v {
                if !starts(x, ic, out)? {
                    return Some(false);
                }
            }
            true
        }
        Node::Rep(inner, mn, mx, _) => *mx == 0 || starts(inner, ic, out)? || *mn == 0,
    })
}
fn plus_set(n: &Node) -> bool {
    match n {
        Node::Rep(inner, 1, u32::MAX, true) => matches!(**inner, Node::Set(_)),
        Node::Seq(v) if v.len() == 1 => plus_set(&v[0]),
        _ => false,
    }
}
fn plus_set_ref(n: &Node) -> Option<&Set> {
    match n {
        Node::Rep(inner, _, _, _) => match &**inner {
            Node::Set(s) => Some(s),
            _ => None,
        },
        Node::Seq(v) => plus_set_ref(&v[0]),
        _ => None,
    }
}
struct P<'a> {
    c: Vec<char>,
    i: usize,
    ncap: usize,
    names: Vec<(String, usize)>,
    icase: &'a mut bool,
    dotall: &'a mut bool,
    multi: &'a mut bool,
}
impl<'a> P<'a> {
    fn peek(&self) -> Option<char> {
        self.c.get(self.i).copied()
    }
    fn alt(&mut self) -> Node {
        let mut alts = vec![self.seq()];
        while self.peek() == Some('|') {
            self.i += 1;
            alts.push(self.seq());
        }
        if alts.len() == 1 {
            alts.pop().unwrap()
        } else {
            Node::Alt(alts)
        }
    }
    fn seq(&mut self) -> Node {
        let mut v = vec![];
        while let Some(c) = self.peek() {
            if c == '|' || c == ')' {
                break;
            }
            let a = self.atom();
            let a = self.quant(a);
            v.push(a);
        }
        if v.is_empty() {
            Node::Empty
        } else if v.len() == 1 {
            v.pop().unwrap()
        } else {
            Node::Seq(v)
        }
    }
    fn quant(&mut self, a: Node) -> Node {
        let (mn, mx) = match self.peek() {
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
                let mut a1 = String::new();
                while let Some(d) = self.peek() {
                    if d.is_ascii_digit() {
                        a1.push(d);
                        self.i += 1
                    } else {
                        break;
                    }
                }
                let mut b1 = None;
                let mut comma = false;
                if self.peek() == Some(',') {
                    comma = true;
                    self.i += 1;
                    let mut s = String::new();
                    while let Some(d) = self.peek() {
                        if d.is_ascii_digit() {
                            s.push(d);
                            self.i += 1
                        } else {
                            break;
                        }
                    }
                    b1 = Some(s);
                }
                if self.peek() != Some('}') || (a1.is_empty() && !comma) {
                    self.i = save;
                    return a;
                }
                self.i += 1;
                let mn: u32 = if a1.is_empty() { 0 } else { a1.parse().unwrap() };
                let mx: u32 = if !comma { mn } else { match b1 { Some(s) if !s.is_empty() => s.parse().unwrap(), _ => u32::MAX } };
                (mn, mx)
            }
            _ => return a,
        };
        let mut greedy = true;
        if self.peek() == Some('?') {
            self.i += 1;
            greedy = false;
        } else if self.peek() == Some('+') {
            panic!("rxe possessive");
        }
        Node::Rep(Box::new(a), mn, mx, greedy)
    }
    fn esc_char(&mut self, c: char) -> Option<char> {
        Some(match c {
            'n' => '\n',
            't' => '\t',
            'r' => '\r',
            'f' => '\x0c',
            'v' => '\x0b',
            '0' => '\0',
            'a' => '\x07',
            'x' | 'u' | 'U' => {
                let n = match c {
                    'x' => 2,
                    'u' => 4,
                    _ => 8,
                };
                let h: String = self.c[self.i..self.i + n].iter().collect();
                self.i += n;
                char::from_u32(u32::from_str_radix(&h, 16).unwrap()).unwrap()
            }
            _ if !c.is_alphanumeric() => c,
            _ => return None,
        })
    }
    fn atom(&mut self) -> Node {
        let c = self.peek().unwrap();
        self.i += 1;
        match c {
            '.' => Node::Any,
            '^' => Node::Bol,
            '$' => Node::Eol,
            '(' => {
                if self.peek() == Some('?') {
                    self.i += 1;
                    let k = self.peek().unwrap();
                    self.i += 1;
                    match k {
                        ':' => {
                            let n = self.alt();
                            self.expect(')');
                            Node::Group(Box::new(n), None)
                        }
                        '=' | '!' => {
                            let n = self.alt();
                            self.expect(')');
                            Node::Look(Box::new(n), k == '!')
                        }
                        'P' => {
                            assert_eq!(self.peek(), Some('<'));
                            self.i += 1;
                            let mut nm = String::new();
                            while self.peek() != Some('>') {
                                nm.push(self.peek().unwrap());
                                self.i += 1;
                            }
                            self.i += 1;
                            self.ncap += 1;
                            let idx = self.ncap;
                            self.names.push((nm, idx));
                            let n = self.alt();
                            self.expect(')');
                            Node::Group(Box::new(n), Some(idx))
                        }
                        'i' | 's' | 'm' => {
                            let mut f = k;
                            loop {
                                match f {
                                    'i' => *self.icase = true,
                                    's' => *self.dotall = true,
                                    'm' => *self.multi = true,
                                    _ => panic!("rxe flag"),
                                }
                                let nx = self.peek().unwrap();
                                self.i += 1;
                                if nx == ')' {
                                    break;
                                }
                                f = nx;
                            }
                            Node::Empty
                        }
                        _ => panic!("rxe group syntax {}", k),
                    }
                } else {
                    self.ncap += 1;
                    let idx = self.ncap;
                    let n = self.alt();
                    self.expect(')');
                    Node::Group(Box::new(n), Some(idx))
                }
            }
            '[' => self.set(),
            '\\' => {
                let e = self.peek().unwrap();
                self.i += 1;
                match e {
                    's' => Node::Set(Set { neg: false, items: vec![Item::Space] }),
                    'S' => Node::Set(Set { neg: false, items: vec![Item::NSpace] }),
                    'd' => Node::Set(Set { neg: false, items: vec![Item::Digit] }),
                    'D' => Node::Set(Set { neg: false, items: vec![Item::NDigit] }),
                    'w' => Node::Set(Set { neg: false, items: vec![Item::Word] }),
                    'W' => Node::Set(Set { neg: false, items: vec![Item::NWord] }),
                    'b' => Node::WordB,
                    'B' => Node::NWordB,
                    'A' => Node::Bol,
                    'Z' => Node::Eol,
                    _ => match self.esc_char(e) {
                        Some(ch) => Node::Lit(ch),
                        None => panic!("rxe escape {}", e),
                    },
                }
            }
            _ => Node::Lit(c),
        }
    }
    fn expect(&mut self, c: char) {
        assert_eq!(self.peek(), Some(c));
        self.i += 1;
    }
    fn set(&mut self) -> Node {
        let mut neg = false;
        if self.peek() == Some('^') {
            neg = true;
            self.i += 1;
        }
        let mut items = vec![];
        let mut first = true;
        loop {
            let c = self.peek().unwrap();
            self.i += 1;
            if c == ']' && !first {
                break;
            }
            first = false;
            let lo: char;
            if c == '\\' {
                let e = self.peek().unwrap();
                self.i += 1;
                match e {
                    's' => {
                        items.push(Item::Space);
                        continue;
                    }
                    'S' => {
                        items.push(Item::NSpace);
                        continue;
                    }
                    'd' => {
                        items.push(Item::Digit);
                        continue;
                    }
                    'D' => {
                        items.push(Item::NDigit);
                        continue;
                    }
                    'w' => {
                        items.push(Item::Word);
                        continue;
                    }
                    'W' => {
                        items.push(Item::NWord);
                        continue;
                    }
                    'b' => lo = '\x08',
                    _ => lo = self.esc_char(e).unwrap_or_else(|| panic!("rxe set escape {}", e)),
                }
            } else {
                lo = c;
            }
            if self.peek() == Some('-') && self.c.get(self.i + 1).map_or(false, |&x| x != ']') {
                self.i += 1;
                let h = self.peek().unwrap();
                self.i += 1;
                let hi = if h == '\\' {
                    let e = self.peek().unwrap();
                    self.i += 1;
                    self.esc_char(e).unwrap()
                } else {
                    h
                };
                items.push(Item::R(lo, hi));
            } else {
                items.push(Item::R(lo, lo));
            }
        }
        Node::Set(Set { neg, items })
    }
}

struct M<'a> {
    rx: &'a Rx,
    s: &'a str,
    caps: Caps,
    steps: u64,
}
impl Set {
    fn has(&self, c: char, icase: bool) -> bool {
        let t = |x: char| -> bool {
            self.items.iter().any(|it| match it {
                Item::R(a, b) => *a <= x && x <= *b,
                Item::Digit => is_digit_re(x),
                Item::NDigit => !is_digit_re(x),
                Item::Space => crate::util::is_space(x),
                Item::NSpace => !crate::util::is_space(x),
                Item::Word => is_word(x),
                Item::NWord => !is_word(x),
            })
        };
        let mut r = t(c);
        if !r && icase {
            let l = fold(c);
            let u = upper1(c);
            r = t(l) || t(u);
        }
        r != self.neg
    }
}
impl<'a> M<'a> {
    fn ch(&self, pos: usize) -> Option<char> {
        self.s[pos..].chars().next()
    }
    fn prev(&self, pos: usize) -> Option<char> {
        self.s[..pos].chars().next_back()
    }
    fn chk(&self, c: char) {
        if self.rx.icase && exotic(c) {
            std::panic::resume_unwind(Box::new("rxe exotic fold"));
        }
    }
    fn m(&mut self, n: &Node, pos: usize, k: &mut dyn FnMut(&mut Self, usize) -> bool) -> bool {
        self.steps += 1;
        if self.steps > 5_000_000 {
            panic!("rxe step limit");
        }
        match n {
            Node::Empty => k(self, pos),
            Node::Lit(l) => match self.ch(pos) {
                Some(c) => {
                    let ok = if self.rx.icase {
                        self.chk(c);
                        c == *l || fold(c) == fold(*l)
                    } else {
                        c == *l
                    };
                    ok && k(self, pos + c.len_utf8())
                }
                None => false,
            },
            Node::Any => match self.ch(pos) {
                Some(c) if c != '\n' || self.rx.dotall => k(self, pos + c.len_utf8()),
                _ => false,
            },
            Node::Set(st) => match self.ch(pos) {
                Some(c) => {
                    if self.rx.icase {
                        self.chk(c);
                    }
                    st.has(c, self.rx.icase) && k(self, pos + c.len_utf8())
                }
                None => false,
            },
            Node::Bol => (pos == 0 || (self.rx.multi && self.prev(pos) == Some('\n'))) && k(self, pos),
            Node::Eol => {
                let end = self.s.len();
                let ok = pos == end || (self.s.as_bytes()[pos] == b'\n' && (pos + 1 == end || self.rx.multi));
                ok && k(self, pos)
            }
            Node::WordB | Node::NWordB => {
                let a = self.prev(pos).map_or(false, is_word);
                let b = self.ch(pos).map_or(false, is_word);
                ((a != b) == matches!(n, Node::WordB)) && k(self, pos)
            }
            Node::Group(inner, idx) => match idx {
                None => self.m(inner, pos, k),
                Some(i) => {
                    let i = *i;
                    let old = self.caps[i];
                    let r = self.m(inner, pos, &mut |me: &mut Self, e| {
                        let o2 = me.caps[i];
                        me.caps[i] = Some((pos, e));
                        if k(me, e) {
                            true
                        } else {
                            me.caps[i] = o2;
                            false
                        }
                    });
                    if !r {
                        self.caps[i] = old;
                    }
                    r
                }
            },
            Node::Alt(v) => {
                for a in v {
                    if self.m(a, pos, k) {
                        return true;
                    }
                }
                false
            }
            Node::Seq(v) => self.seq(v, 0, pos, k),
            Node::Rep(inner, mn, mx, greedy) => self.rep(inner, *mn, *mx, *greedy, 0, pos, k),
            Node::Look(inner, neg) => {
                let saved = self.caps.clone();
                let r = self.m(inner, pos, &mut |_, _| true);
                if *neg {
                    self.caps = saved;
                    !r && k(self, pos)
                } else {
                    r && k(self, pos)
                }
            }
        }
    }
    fn seq(&mut self, v: &[Node], i: usize, pos: usize, k: &mut dyn FnMut(&mut Self, usize) -> bool) -> bool {
        if i == v.len() {
            return k(self, pos);
        }
        self.m(&v[i], pos, &mut |me: &mut Self, p| me.seq(v, i + 1, p, k))
    }
    fn rep(&mut self, n: &Node, mn: u32, mx: u32, greedy: bool, cnt: u32, pos: usize, k: &mut dyn FnMut(&mut Self, usize) -> bool) -> bool {
        if greedy && matches!(n, Node::Lit(_) | Node::Any | Node::Set(_)) && cnt == 0 {
            let mut ends = vec![pos];
            let mut p = pos;
            while (ends.len() as u32 - 1) < mx {
                let mut one = None;
                self.m(n, p, &mut |_, e| {
                    one = Some(e);
                    true
                });
                match one {
                    Some(e) => {
                        p = e;
                        ends.push(p)
                    }
                    None => break,
                }
            }
            let mut i = ends.len() as i64 - 1;
            while i >= mn as i64 {
                if k(self, ends[i as usize]) {
                    return true;
                }
                i -= 1;
            }
            return false;
        }
        if cnt < mn {
            return self.m(n, pos, &mut |me: &mut Self, p| {
                if p == pos && cnt + 1 >= mn {
                    return k(me, p);
                }
                me.rep(n, mn, mx, greedy, cnt + 1, p, k)
            });
        }
        if greedy {
            if cnt < mx {
                let r = self.m(n, pos, &mut |me: &mut Self, p| {
                    if p == pos {
                        return k(me, p);
                    }
                    me.rep(n, mn, mx, greedy, cnt + 1, p, k)
                });
                if r {
                    return true;
                }
            }
            k(self, pos)
        } else {
            if k(self, pos) {
                return true;
            }
            if cnt < mx {
                return self.m(n, pos, &mut |me: &mut Self, p| {
                    if p == pos {
                        return false;
                    }
                    me.rep(n, mn, mx, greedy, cnt + 1, p, k)
                });
            }
            false
        }
    }
}

impl Rx {
    pub fn new(pat: &str, flags: u32) -> Rx {
        let mut icase = flags & 2 != 0;
        let mut multi = flags & 8 != 0;
        let mut dotall = flags & 16 != 0;
        let mut p = P { c: pat.chars().collect(), i: 0, ncap: 0, names: vec![], icase: &mut icase, dotall: &mut dotall, multi: &mut multi };
        let node = p.alt();
        assert!(p.i == p.c.len(), "rxe trailing");
        let (ncap, names) = (p.ncap, p.names);
        let anchored = !multi && match &node {
            Node::Seq(v) => matches!(v.first(), Some(Node::Bol)),
            Node::Bol => true,
            _ => false,
        };
        let pre = Pre::new(&node, icase);
        let need = Pre::need(&node, icase);
        let plus = !icase && ncap == 0 && plus_set(&node);
        Rx { node, ncap, icase, dotall, multi, names, anchored, pre, need, plus, pat: pat.to_string() }
    }
    pub fn pattern(&self) -> &str {
        &self.pat
    }
    pub fn group_index(&self, name: &str) -> usize {
        self.names.iter().find(|x| x.0 == name).unwrap().1
    }
    fn at(&self, s: &str, start: usize, full: bool) -> Option<Caps> {
        if RXE_PROF.load(std::sync::atomic::Ordering::Relaxed) {
            let t0 = std::time::Instant::now();
            let r = self.at1(s, start, full);
            rxe_rec(&self.pat, t0, s.len());
            return r;
        }
        self.at1(s, start, full)
    }
    fn at1(&self, s: &str, start: usize, full: bool) -> Option<Caps> {
        if let Some(pre) = &self.pre {
            if !pre.may(s[start..].chars().next()?) {
                return None;
            }
        }
        let mut m = M { rx: self, s, caps: vec![None; self.ncap + 1], steps: 0 };
        self.at_with(&mut m, start, full)
    }
    fn at_with(&self, m: &mut M, start: usize, full: bool) -> Option<Caps> {
        let len = m.s.len();
        let mut endp = None;
        let node = &self.node;
        for c in m.caps.iter_mut() {
            *c = None;
        }
        let ok = m.m(node, start, &mut |_, e| {
            if full && e != len {
                return false;
            }
            endp = Some(e);
            true
        });
        if ok {
            let mut c = std::mem::take(&mut m.caps);
            c[0] = Some((start, endp.unwrap()));
            Some(c)
        } else {
            None
        }
    }
    pub fn match_(&self, s: &str) -> Option<Caps> {
        self.at(s, 0, false)
    }
    pub fn match_at(&self, s: &str, pos: usize) -> Option<Caps> {
        self.at(s, pos, false)
    }
    pub fn fullmatch(&self, s: &str) -> Option<Caps> {
        self.at(s, 0, true)
    }
    pub fn search(&self, s: &str) -> Option<Caps> {
        self.search_from(s, 0)
    }
    pub fn search_from(&self, s: &str, from: usize) -> Option<Caps> {
        if RXE_PROF.load(std::sync::atomic::Ordering::Relaxed) {
            let t0 = std::time::Instant::now();
            let r = self.search_from1(s, from);
            rxe_rec(&self.pat, t0, s.len());
            return r;
        }
        self.search_from1(s, from)
    }
    fn search_from1(&self, s: &str, from: usize) -> Option<Caps> {
        if self.plus {
            if let Some(st) = plus_set_ref(&self.node) {
                let mut it = s[from..].char_indices();
                let mut a = None;
                for (i, c) in &mut it {
                    if st.has(c, false) {
                        a = Some(from + i);
                        break;
                    }
                }
                let a = a?;
                let mut e = s.len();
                for (i, c) in s[a..].char_indices() {
                    if !st.has(c, false) {
                        e = a + i;
                        break;
                    }
                }
                return Some(vec![Some((a, e))]);
            }
        }
        if let Some(need) = &self.need {
            if !need.found(&s[from..]) {
                return None;
            }
        }
        let mut p = from;
        let mut m: Option<M> = None;
        loop {
            let may = match &self.pre {
                None => true,
                Some(pre) => s[p..].chars().next().is_some_and(|c| pre.may(c)),
            };
            if may {
                let m = m.get_or_insert_with(|| M { rx: self, s, caps: vec![None; self.ncap + 1], steps: 0 });
                if let Some(c) = self.at_with(m, p, false) {
                    return Some(c);
                }
            }
            if self.anchored {
                return None;
            }
            match s[p..].chars().next() {
                Some(c) => p += c.len_utf8(),
                None => return None,
            }
        }
    }
    pub fn is_match(&self, s: &str) -> bool {
        self.match_(s).is_some()
    }
    pub fn is_search(&self, s: &str) -> bool {
        self.search(s).is_some()
    }
    pub fn find_all<'s>(&self, s: &'s str) -> Vec<&'s str> {
        let mut out = vec![];
        let mut pos = 0;
        while pos <= s.len() {
            match self.search_from(s, pos) {
                None => break,
                Some(c) => {
                    let (a, b) = c[0].unwrap();
                    out.push(&s[a..b]);
                    if b == a {
                        match s[b..].chars().next() {
                            Some(ch) => pos = b + ch.len_utf8(),
                            None => break,
                        }
                    } else {
                        pos = b;
                    }
                }
            }
        }
        out
    }
    pub fn sub(&self, repl: &str, s: &str) -> String {
        self.sub_n(repl, s, 0)
    }
    pub fn sub_n(&self, repl: &str, s: &str, maxn: usize) -> String {
        if self.plus {
            if let Some(set) = plus_set_ref(&self.node) {
                let mut out = String::with_capacity(s.len());
                let mut rest = 0;
                let mut count = 0;
                let mut in_match = false;
                for (i, c) in s.char_indices() {
                    if set.has(c, false) {
                        if !in_match {
                            out.push_str(&s[rest..i]);
                            out.push_str(repl);
                            count += 1;
                            in_match = true;
                        }
                        rest = i + c.len_utf8();
                    } else if in_match {
                        if count == maxn { break; }
                        in_match = false;
                    }
                }
                out.push_str(&s[rest..]);
                return out;
            }
        }
        let mut out = String::new();
        let mut last = 0;
        let mut pos = 0;
        let mut n = 0;
        while pos <= s.len() {
            if maxn > 0 && n >= maxn {
                break;
            }
            match self.search_from(s, pos) {
                None => break,
                Some(c) => {
                    let (a, b) = c[0].unwrap();
                    out.push_str(&s[last..a]);
                    out.push_str(repl);
                    last = b;
                    n += 1;
                    if b == a {
                        match s[b..].chars().next() {
                            Some(ch) => {
                                out.push(ch);
                                last = b + ch.len_utf8();
                                pos = last;
                            }
                            None => break,
                        }
                    } else {
                        pos = b;
                    }
                }
            }
        }
        out.push_str(&s[last..]);
        out
    }
    pub fn split_first<'s>(&self, s: &'s str) -> &'s str {
        match self.search(s) {
            Some(c) => &s[..c[0].unwrap().0],
            None => s,
        }
    }
    pub fn split_all<'s>(&self, s: &'s str) -> Vec<&'s str> {
        let mut out = vec![];
        let mut last = 0;
        let mut pos = 0;
        while pos <= s.len() {
            match self.search_from(s, pos) {
                None => break,
                Some(c) => {
                    let (a, b) = c[0].unwrap();
                    out.push(&s[last..a]);
                    last = b;
                    if b == a {
                        match s[b..].chars().next() {
                            Some(ch) => pos = b + ch.len_utf8(),
                            None => break,
                        }
                    } else {
                        pos = b;
                    }
                }
            }
        }
        out.push(&s[last..]);
        out
    }
}
pub fn grp<'s>(c: &Caps, s: &'s str, i: usize) -> Option<&'s str> {
    c[i].map(|(a, b)| &s[a..b])
}

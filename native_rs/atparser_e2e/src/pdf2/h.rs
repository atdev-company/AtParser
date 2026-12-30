// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
pub use crate::val::*;
use std::cell::RefCell;
use std::rc::Rc;

pub type Bb = [f64; 4];

thread_local! {
    static INTERN: RefCell<std::collections::HashMap<String, &'static str>> = RefCell::new(Default::default());
}
pub fn key(k: &str) -> &'static str {
    INTERN.with(|m| {
        let mut m = m.borrow_mut();
        if let Some(x) = m.get(k) {
            return *x;
        }
        let l: &'static str = Box::leak(k.to_string().into_boxed_str());
        m.insert(k.to_string(), l);
        l
    })
}
pub fn num(v: &V) -> f64 {
    match v {
        V::Int(i) => *i as f64,
        V::Float(f) => *f,
        V::Bool(b) => *b as i64 as f64,
        _ => panic!("num: not a number"),
    }
}
pub fn is_num(v: &V) -> bool {
    matches!(v, V::Int(_) | V::Float(_) | V::Bool(_))
}
impl V {
    pub fn f(&self, k: &str) -> f64 {
        num(&self.get(k).unwrap_or_else(|| panic!("KeyError {}", k)))
    }
    pub fn fo(&self, k: &str, d: f64) -> f64 {
        match self.get(k) {
            Some(V::None) | None => d,
            Some(v) => num(&v),
        }
    }
    pub fn st(&self, k: &str) -> Rc<str> {
        match self.get(k) {
            Some(V::Str(x)) => x,
            _ => panic!("KeyError/str {}", k),
        }
    }
    pub fn bx(&self, k: &str) -> Bb {
        to_bb(&self.get(k).unwrap_or_else(|| panic!("KeyError {}", k)))
    }
    pub fn tr(&self, k: &str) -> bool {
        self.get(k).map_or(false, |v| v.truthy())
    }
    pub fn g(&self, k: &str) -> V {
        self.get(k).unwrap_or_else(|| panic!("KeyError {}", k))
    }
    pub fn gl(&self, k: &str) -> Vec<V> {
        match self.get(k) {
            Some(V::List(l)) => l.borrow().clone(),
            Some(V::Tuple(t)) => t.to_vec(),
            _ => panic!("KeyError/list {}", k),
        }
    }
    pub fn seq(&self) -> Vec<V> {
        match self {
            V::List(l) => l.borrow().clone(),
            V::Tuple(t) => t.to_vec(),
            _ => panic!("not a sequence"),
        }
    }
    pub fn as_str(&self) -> Rc<str> {
        match self {
            V::Str(x) => x.clone(),
            _ => panic!("not str"),
        }
    }
    pub fn setk(&self, k: &str, v: V) {
        if let V::Dict(d) = self {
            let mut m = d.borrow_mut();
            for e in m.iter_mut() {
                if e.0 == k {
                    e.1 = v;
                    return;
                }
            }
            m.push((key(k), v));
        } else {
            panic!("setk on non-dict");
        }
    }
    pub fn dict_len(&self) -> usize {
        if let V::Dict(d) = self {
            d.borrow().len()
        } else {
            0
        }
    }
    pub fn is_dict(&self) -> bool {
        matches!(self, V::Dict(_))
    }
    pub fn keys(&self) -> Vec<&'static str> {
        if let V::Dict(d) = self {
            d.borrow().iter().map(|e| e.0).collect()
        } else {
            vec![]
        }
    }
    pub fn lpush(&self, v: V) {
        self.push(v)
    }
    pub fn ll(&self) -> usize {
        match self {
            V::List(l) => l.borrow().len(),
            V::Tuple(t) => t.len(),
            _ => 0,
        }
    }
}
pub fn to_bb(v: &V) -> Bb {
    let s = v.seq();
    [num(&s[0]), num(&s[1]), num(&s[2]), num(&s[3])]
}
pub fn bbt(b: Bb) -> V {
    tuple(vec![V::Float(b[0]), V::Float(b[1]), V::Float(b[2]), V::Float(b[3])])
}
pub fn fl(x: f64) -> V {
    V::Float(x)
}
pub fn it(x: i64) -> V {
    V::Int(x)
}
pub fn st(x: &str) -> V {
    s(x)
}
pub fn lst(items: Vec<V>) -> V {
    list(items)
}
pub fn dd(items: Vec<(&str, V)>) -> V {
    dict(items.into_iter().map(|(k, v)| (key(k), v)).collect())
}
pub fn round0(x: f64) -> i64 {
    let r = x.round();
    if (x - x.trunc()).abs() == 0.5 {
        let t = x.trunc();
        if (t as i64) % 2 == 0 { t as i64 } else { r as i64 }
    } else {
        r as i64
    }
}
pub fn roundn(x: f64, nd: usize) -> f64 {
    if !x.is_finite() || x.abs() > 1e15 {
        return x;
    }
    if nd <= 12 {
        let bits = x.to_bits();
        let ex = ((bits >> 52) & 0x7ff) as i32;
        let m = if ex == 0 { bits & ((1 << 52) - 1) } else { (bits & ((1 << 52) - 1)) | (1 << 52) };
        let e = ex.max(1) - 1075;
        if e >= 0 {
            return x;
        }
        let p = 10u64.pow(nd as u32);
        let n = m as u128 * p as u128;
        let s = (-e) as u32;
        let q = if s >= 128 {
            0
        } else {
            let (q, rem, half) = (n >> s, n & ((1u128 << s) - 1), 1u128 << (s - 1));
            q + (rem > half || (rem == half && q & 1 == 1)) as u128
        };
        if q < (1u128 << 53) {
            return (q as u64 as f64 / p as f64).copysign(x);
        }
    }
    format!("{:.*}", nd, x).parse::<f64>().unwrap()
}
#[inline]
pub fn pmax(a: f64, b: f64) -> f64 {
    if b > a { b } else { a }
}
#[inline]
pub fn pmin(a: f64, b: f64) -> f64 {
    if b < a { b } else { a }
}
pub fn psum(xs: &[f64]) -> f64 {
    crate::pdf::pyutil::psum(xs)
}
pub fn median(xs: &[f64], d: f64) -> f64 {
    if xs.is_empty() {
        return d;
    }
    let mut v = xs.to_vec();
    v.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let n = v.len();
    if n % 2 == 1 { v[n / 2] } else { (v[n / 2 - 1] + v[n / 2]) / 2.0 }
}
pub fn chars_of(s: &str) -> Vec<char> {
    s.chars().collect()
}
pub fn clen(s: &str) -> usize {
    s.chars().count()
}
pub fn strip(s: &str) -> &str {
    crate::util::strip(s)
}
pub fn lstrip(s: &str) -> &str {
    crate::util::lstrip(s)
}
pub fn rstrip(s: &str) -> &str {
    crate::util::rstrip(s)
}
pub fn split_ws(s: &str) -> Vec<&str> {
    s.split(crate::util::is_space).filter(|x| !x.is_empty()).collect()
}
pub fn isspace(c: char) -> bool {
    crate::util::is_space(c)
}
fn inr(t: &[(u32, u32)], c: char) -> bool {
    let cp = c as u32;
    t.binary_search_by(|&(lo, hi)| if cp < lo { std::cmp::Ordering::Greater } else if cp > hi { std::cmp::Ordering::Less } else { std::cmp::Ordering::Equal }).is_ok()
}
pub fn isalpha(c: char) -> bool {
    if c.is_ascii() { c.is_ascii_alphabetic() } else { inr(super::unitab3::ALPHA, c) }
}
pub fn islower_c(c: char) -> bool {
    inr(super::unitab3::LOWER, c)
}
pub fn isupper_c(c: char) -> bool {
    inr(super::unitab3::UPPERC, c)
}
pub fn isalnum(c: char) -> bool {
    crate::unitab2::isalnum(c)
}
pub fn isdigit_c(c: char) -> bool {
    c.is_ascii_digit() || (!c.is_ascii() && crate::unitab::is_digit_char(c))
}
pub fn isdecimal_c(c: char) -> bool {
    c.is_ascii_digit() || (!c.is_ascii() && crate::unitab::is_nd(c))
}
pub fn isnumeric_c(c: char) -> bool {
    inr(super::unitab3::NUMERIC, c)
}
pub fn s_isalpha(s: &str) -> bool {
    !s.is_empty() && s.chars().all(isalpha)
}
pub fn s_isdigit(s: &str) -> bool {
    !s.is_empty() && s.chars().all(isdigit_c)
}
pub fn s_isalnum(s: &str) -> bool {
    !s.is_empty() && s.chars().all(isalnum)
}
pub fn s_isupper(s: &str) -> bool {
    let mut any = false;
    for c in s.chars() {
        if islower_c(c) || matches!(c as u32, 0x1c5 | 0x1c8 | 0x1cb | 0x1f2 | 0x1f88..=0x1f8f | 0x1f98..=0x1f9f | 0x1fa8..=0x1faf | 0x1fbc | 0x1fcc | 0x1ffc) {
            return false;
        }
        if isupper_c(c) {
            any = true;
        }
    }
    any
}
pub fn s_islower(s: &str) -> bool {
    let mut any = false;
    for c in s.chars() {
        if isupper_c(c) {
            return false;
        }
        if islower_c(c) {
            any = true;
        }
    }
    any
}
fn cased15(s: &str, f: fn(&str) -> String) -> String {
    let mut o = String::with_capacity(s.len());
    let mut from = 0;
    for (i, c) in s.char_indices().filter(|&(_, c)| c >= '\u{1c89}' && crate::e2e::mail::common::newer_case(c)) {
        o.push_str(&f(&s[from..i]));
        o.push(c);
        from = i + c.len_utf8();
    }
    o.push_str(&f(&s[from..]));
    o
}
pub fn lower(s: &str) -> String {
    cased15(s, str::to_lowercase)
}
pub fn upper(s: &str) -> String {
    cased15(s, str::to_uppercase)
}
pub fn is_ascii(s: &str) -> bool {
    s.is_ascii()
}
pub fn csl(s: &str, a: i64, b: Option<i64>) -> String {
    let cs: Vec<char> = s.chars().collect();
    let n = cs.len() as i64;
    let norm = |i: i64| -> usize {
        let j = if i < 0 { i + n } else { i };
        j.clamp(0, n) as usize
    };
    let a = norm(a);
    let b = b.map_or(cs.len(), norm);
    if a >= b { String::new() } else { cs[a..b].iter().collect() }
}
pub fn join(sep: &str, parts: &[String]) -> String {
    parts.join(sep)
}
pub fn argsort_f(n: usize, key: impl Fn(usize) -> f64) -> Vec<usize> {
    let mut v: Vec<usize> = (0..n).collect();
    v.sort_by(|&a, &b| key(a).partial_cmp(&key(b)).unwrap());
    v
}

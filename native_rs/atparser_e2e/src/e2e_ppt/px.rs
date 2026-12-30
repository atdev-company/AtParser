// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use crate::structure::re::{Mode, Regex};
use crate::util::{is_space, Bail, R};
use crate::val::*;
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

thread_local! {
    static CACHE: RefCell<crate::tir::rx::FxMap<(usize, u32), Rc<Regex>>> = RefCell::new(Default::default());
}
fn get(p: &'static str, fl: u32) -> R<Rc<Regex>> {
    let key = (p.as_ptr() as usize ^ (p.len() << 48), fl);
    CACHE.with(|c| {
        if let Some(x) = c.borrow().get(&key) {
            return Ok(x.clone());
        }
        let re = Regex::compile(p, fl).map_err(|e| Bail(format!("re.compile {}", e)))?;
        let re = Rc::new(re);
        c.borrow_mut().insert(key, re.clone());
        Ok(re)
    })
}
pub const I: u32 = 2;
pub struct Rx(pub &'static str, pub u32);
impl Rx {
    pub fn ex_ma(&self, s: &[char], from: usize, ma: bool) -> R<Option<Vec<i64>>> {
        let re = get(self.0, self.1)?;
        re.exec(s, from, Mode::Search, ma).map_err(|_| Bail("regex step limit".into()))
    }
    pub fn ex(&self, s: &[char], from: usize, m: Mode) -> R<Option<Vec<i64>>> {
        let re = get(self.0, self.1)?;
        re.exec(s, from, m, false).map_err(|_| Bail("regex step limit".into()))
    }
    fn run(&self, s: &str, mode: Mode) -> R<Option<Vec<i64>>> {
        let re = get(self.0, self.1)?;
        if re.misses_start(s, &mode) { return Ok(None); }
        let c = crate::tir::rx::to_chars(s);
        re.exec(&c, 0, mode, false).map_err(|_| Bail("regex step limit".into()))
    }
    pub fn search(&self, s: &str) -> R<bool> {
        Ok(self.run(s, Mode::Search)?.is_some())
    }
    pub fn is_match(&self, s: &str) -> R<bool> {
        Ok(self.run(s, Mode::Match)?.is_some())
    }
    pub fn full(&self, s: &str) -> R<bool> {
        Ok(self.run(s, Mode::Full)?.is_some())
    }
    pub fn count(&self, s: &str) -> R<usize> {
        let c = crate::tir::rx::to_chars(s);
        let (mut pos, mut n, mut ma) = (0usize, 0usize, false);
        let re = get(self.0, self.1)?;
        while pos <= c.len() {
            match re.exec(&c, pos, Mode::Search, ma).map_err(|_| Bail("regex step limit".into()))? {
                Some(m) => {
                    n += 1;
                    let (a, b) = (m[0] as usize, m[1] as usize);
                    ma = b == a;
                    pos = b;
                }
                None => break,
            }
        }
        Ok(n)
    }
    pub fn find(&self, s: &str) -> R<Option<(usize, usize)>> {
        Ok(self.run(s, Mode::Search)?.map(|m| (m[0] as usize, m[1] as usize)))
    }
}
#[macro_export]
macro_rules! rxp {
    ($p:expr) => {
        $crate::e2e_ppt::px::Rx($p, 0)
    };
    ($p:expr, $f:expr) => {
        $crate::e2e_ppt::px::Rx($p, $f)
    };
}

pub fn clen(s: &str) -> usize {
    s.chars().count()
}
pub fn norm(s: &str) -> String {
    let mut o = String::with_capacity(s.len());
    for w in s.split(is_space).filter(|x| !x.is_empty()) {
        if !o.is_empty() {
            o.push(' ');
        }
        o.push_str(w);
    }
    o
}
pub fn nsplit(s: &str) -> usize {
    s.split(is_space).filter(|x| !x.is_empty()).count()
}
pub fn first_char(s: &str) -> Option<char> {
    s.chars().next()
}
pub fn islower_c(c: char) -> bool {
    crate::pyuni::islower(c)
}
pub fn isalnum_c(c: char) -> bool {
    crate::unitab2::isalnum(c)
}
pub fn isupper(s: &str) -> bool {
    let mut cased = false;
    for c in s.chars() {
        if crate::pyuni::islower(c) || is_title(c) {
            return false;
        }
        if crate::pyuni::isupper(c) {
            cased = true;
        }
    }
    cased
}
fn is_title(c: char) -> bool {
    matches!(c as u32, 0x1c5 | 0x1c8 | 0x1cb | 0x1f2 | 0x1f88..=0x1f8f | 0x1f98..=0x1f9f | 0x1fa8..=0x1faf | 0x1fbc | 0x1fcc | 0x1ffc)
}
pub fn lower(s: &str) -> String {
    s.to_lowercase()
}
pub fn blank(s: &str) -> bool {
    s.chars().all(is_space)
}
pub fn round_i(x: f64) -> i64 {
    x.round_ties_even() as i64
}

pub fn num_of(v: &Option<V>) -> f64 {
    match v {
        Some(V::Int(i)) => *i as f64,
        Some(V::Float(f)) => *f,
        Some(V::Bool(b)) => *b as i64 as f64,
        _ => 0.0,
    }
}
pub fn gn(d: &V, k: &str) -> f64 {
    num_of(&d.get(k))
}
pub fn gt(d: &V, k: &str) -> bool {
    d.get(k).map_or(false, |v| v.truthy())
}
pub fn tt(b: &V) -> Rc<str> {
    b.text("t")
}
pub fn is_p(b: &V) -> bool {
    &*b.text("t") == "p"
}
pub fn sty(b: &V) -> V {
    match b.get("style") {
        Some(v @ V::Dict(_)) if v.truthy() => v,
        _ => dict(vec![]),
    }
}
pub fn has_style(b: &V) -> bool {
    gt(b, "style")
}
pub fn same(a: &V, b: &V) -> bool {
    a.ptr_eq(b)
}
pub fn vid(v: &V) -> usize {
    match v {
        V::List(l) => Rc::as_ptr(l) as *const u8 as usize,
        V::Dict(d) => Rc::as_ptr(d) as *const u8 as usize,
        _ => 0,
    }
}
pub fn list_clear(v: &V) {
    if let V::List(l) = v {
        l.borrow_mut().clear();
    }
}
pub fn list_del_from(v: &V, from: usize) {
    if let V::List(l) = v {
        let mut m = l.borrow_mut();
        if from < m.len() {
            m.truncate(from);
        }
    }
}
pub fn list_del(v: &V, i: usize) {
    if let V::List(l) = v {
        l.borrow_mut().remove(i);
    }
}
pub fn list_get(v: &V, i: usize) -> Option<V> {
    if let V::List(l) = v {
        l.borrow().get(i).cloned()
    } else {
        None
    }
}
pub fn index_of(bl: &V, b: &V) -> Option<usize> {
    if let V::List(l) = bl {
        l.borrow().iter().position(|x| x.ptr_eq(b))
    } else {
        None
    }
}
pub fn nth_num(v: &V, i: usize) -> f64 {
    match v {
        V::Tuple(t) => num_of(&t.get(i).cloned()),
        V::List(l) => num_of(&l.borrow().get(i).cloned()),
        _ => 0.0,
    }
}

pub fn dcopy(v: &V, memo: &mut HashMap<usize, V>) -> V {
    match v {
        V::List(l) => {
            let k = Rc::as_ptr(l) as *const u8 as usize;
            if let Some(x) = memo.get(&k) {
                return x.clone();
            }
            let n = list(vec![]);
            memo.insert(k, n.clone());
            let items: Vec<V> = l.borrow().iter().map(|x| dcopy(x, memo)).collect();
            if let V::List(nl) = &n {
                *nl.borrow_mut() = items;
            }
            n
        }
        V::Dict(d) => {
            let k = Rc::as_ptr(d) as *const u8 as usize;
            if let Some(x) = memo.get(&k) {
                return x.clone();
            }
            let n = dict(vec![]);
            memo.insert(k, n.clone());
            let items: Vec<(&'static str, V)> = d.borrow().iter().map(|(a, x)| (*a, dcopy(x, memo))).collect();
            if let V::Dict(nd) = &n {
                *nd.borrow_mut() = items;
            }
            n
        }
        V::Tuple(t) => tuple(t.iter().map(|x| dcopy(x, memo)).collect()),
        o => o.clone(),
    }
}

// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use super::h::*;
use std::cell::RefCell;
use std::collections::BTreeSet;

#[derive(Default)]
pub struct St {
    pub body_color: Option<String>,
    pub sym: Vec<(f64, f64)>,
    pub prev_toc: bool,
    pub statute: bool,
    pub prev_tail: Vec<V>,
    pub curp: i64,
    pub contpg: BTreeSet<i64>,
    pub boxes: bool,
}
thread_local! {
    pub static ST: RefCell<St> = RefCell::new(St::default());
}
pub fn with<R>(f: impl FnOnce(&mut St) -> R) -> R {
    ST.with(|s| f(&mut s.borrow_mut()))
}
pub fn reset() {
    ST.with(|s| *s.borrow_mut() = St::default());
}
pub fn veq(a: &V, b: &V) -> bool {
    match (a, b) {
        (V::None, V::None) => true,
        (V::Str(x), V::Str(y)) => x == y,
        (V::Bool(_) | V::Int(_) | V::Float(_), V::Bool(_) | V::Int(_) | V::Float(_)) => num(a) == num(b),
        (V::List(_) | V::Tuple(_), V::List(_) | V::Tuple(_)) => {
            if std::mem::discriminant(a) != std::mem::discriminant(b) {
                return false;
            }
            let (x, y) = (a.seq(), b.seq());
            x.len() == y.len() && x.iter().zip(y.iter()).all(|(p, q)| veq(p, q))
        }
        (V::Dict(x), V::Dict(y)) => {
            if std::rc::Rc::ptr_eq(x, y) {
                return true;
            }
            let (x, y) = (x.borrow(), y.borrow());
            x.len() == y.len() && x.iter().all(|(k, v)| y.iter().any(|(k2, v2)| k == k2 && veq(v, v2)))
        }
        _ => false,
    }
}
pub fn py_float(s: &str) -> Option<f64> {
    let t = strip(s);
    if t.is_empty() {
        return None;
    }
    let l = t.to_ascii_lowercase();
    let body = l.trim_start_matches(['+', '-']);
    if body.starts_with("inf") || body.starts_with("nan") {
        return match body {
            "inf" | "infinity" => Some(if l.starts_with('-') { f64::NEG_INFINITY } else { f64::INFINITY }),
            "nan" => Some(f64::NAN),
            _ => None,
        };
    }
    if t.chars().any(|c| !(c.is_ascii_digit() || "+-.eE_".contains(c))) {
        return None;
    }
    if t.contains('_') {
        return None;
    }
    t.parse::<f64>().ok()
}
pub fn pid(v: &V) -> usize {
    match v {
        V::Dict(d) => std::rc::Rc::as_ptr(d) as *const u8 as usize,
        V::List(l) => std::rc::Rc::as_ptr(l) as *const u8 as usize,
        _ => panic!("pid of non-container"),
    }
}
pub fn dec_int(s: &str) -> i64 {
    let mut v: i64 = 0;
    for c in s.chars() {
        let d = if c.is_ascii_digit() {
            c as i64 - '0' as i64
        } else {
            let cp = c as u32;
            let r = crate::unitab::ND.iter().find(|r| r.0 <= cp && cp <= r.1).expect("not a digit");
            ((cp - r.0) % 10) as i64
        };
        v = v * 10 + d;
    }
    v
}
pub type Cands = Vec<(V, V)>;
pub fn lvl(info: &V) -> i64 {
    match info.g("level") {
        V::Int(i) => i,
        _ => panic!("level"),
    }
}
pub fn set_lvl(info: &V, l: i64) {
    info.setk("level", V::Int(l));
}
pub fn nk_of(info: &V) -> Option<String> {
    match info.get("nk") {
        Some(V::Str(s)) => Some(s.to_string()),
        _ => None,
    }
}
pub fn lines_join(e: &V) -> String {
    e.gl("lines").iter().map(|l| l.st("text").to_string()).collect::<Vec<_>>().join(" ")
}
pub type Laid = Vec<(V, V, V)>;
pub fn ty(e: &V) -> String {
    match e.get("type") {
        Some(V::Str(s)) => s.to_string(),
        _ => String::new(),
    }
}
pub fn role(e: &V) -> String {
    match e.get("role") {
        Some(V::Str(s)) => s.to_string(),
        _ => String::new(),
    }
}
pub fn list_del(l: &V, i: usize) {
    if let V::List(x) = l {
        x.borrow_mut().remove(i);
    } else {
        panic!("list_del")
    }
}
pub fn list_insert(l: &V, i: usize, v: V) {
    if let V::List(x) = l {
        x.borrow_mut().insert(i, v);
    } else {
        panic!("list_insert")
    }
}
pub fn list_set(l: &V, i: usize, v: V) {
    if let V::List(x) = l {
        x.borrow_mut()[i] = v;
    } else {
        panic!("list_set")
    }
}
pub fn texts_len(lines: &[V]) -> usize {
    lines.iter().map(|l| super::h::clen(&l.st("text"))).sum()
}

pub fn vkey(v: &V) -> String {
    match v {
        V::None => "N".into(),
        V::Bool(b) => format!("n{}", *b as i64 as f64),
        V::Int(i) => format!("n{}", *i as f64),
        V::Float(f) => format!("n{}", f),
        V::Str(s) => format!("S{}:{}", s.len(), s),
        V::List(_) | V::Tuple(_) => format!("T[{}]", v.seq().iter().map(vkey).collect::<Vec<_>>().join(",")),
        V::Dict(_) => panic!("vkey dict"),
        V::Py(_) => panic!("vkey py"),
    }
}

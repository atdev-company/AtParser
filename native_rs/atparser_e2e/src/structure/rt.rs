// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use crate::util::Bail;
use std::cell::RefCell;
use std::collections::HashMap as StdHashMap;
#[derive(Default, Clone, Copy)]
pub struct Fx(u64);
impl std::hash::Hasher for Fx {
    #[inline]
    fn write(&mut self, b: &[u8]) {
        let mut h = self.0;
        for c in b.chunks(8) {
            let mut v = 0u64;
            for (i, x) in c.iter().enumerate() {
                v |= (*x as u64) << (8 * i);
            }
            h = (h.rotate_left(5) ^ v).wrapping_mul(0x517cc1b727220a95);
        }
        self.0 = h;
    }
    #[inline]
    fn write_u64(&mut self, v: u64) {
        self.0 = (self.0.rotate_left(5) ^ v).wrapping_mul(0x517cc1b727220a95);
    }
    #[inline]
    fn write_usize(&mut self, v: usize) {
        self.write_u64(v as u64)
    }
    #[inline]
    fn write_u8(&mut self, v: u8) {
        self.write_u64(v as u64)
    }
    #[inline]
    fn write_i64(&mut self, v: i64) {
        self.write_u64(v as u64)
    }
    #[inline]
    fn finish(&self) -> u64 {
        self.0
    }
}
pub type HashMap<K, V> = StdHashMap<K, V, std::hash::BuildHasherDefault<Fx>>;
use std::rc::Rc;

pub type R<T> = Result<T, Bail>;
pub fn err<T>(m: &str) -> R<T> {
    Err(Bail(m.to_string()))
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Ty {
    Int,
    Float,
    Bool,
    NoneT,
    Str,
    List,
    Dict,
    Tuple,
    Set,
}

pub type FnRc = Rc<dyn Fn(&[P]) -> R<P>>;

#[derive(Clone)]
pub enum P {
    None,
    Bool(bool),
    Int(i64),
    Float(f64),
    Str(Rc<str>),
    List(Rc<RefCell<Vec<P>>>),
    Tuple(Rc<Vec<P>>),
    Dict(Rc<RefCell<PD>>),
    Set(Rc<RefCell<PD>>),
    Func(FnRc),
    Match(Rc<crate::structure::rtre::Mt>),
    Rx(Rc<crate::structure::rtre::Rx>),
    Type(Ty),
    Unb,
    Py(Rc<pyo3::Py<pyo3::PyAny>>),
}

#[derive(Clone, PartialEq, Eq, Hash)]
pub enum HK {
    None,
    Int(i64),
    Str(Rc<str>),
    Tup(Vec<HK>),
    F(u64),
    Id(usize),
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum DK {
    Plain,
    Counter,
    DefList,
    DefInt,
    Frozen,
}
#[derive(Clone)]
pub enum Idx {
    S(HashMap<Rc<str>, usize>),
    G(HashMap<HK, usize>),
}
#[derive(Clone)]
pub struct PD {
    pub e: Vec<(P, P)>,
    pub idx: Option<Idx>,
    pub kind: DK,
}

pub fn hk(p: &P) -> R<HK> {
    Ok(match p {
        P::None => HK::None,
        P::Bool(b) => HK::Int(*b as i64),
        P::Int(i) => HK::Int(*i),
        P::Float(f) => {
            if f.fract() == 0.0 && f.abs() < 9e18 {
                HK::Int(*f as i64)
            } else {
                HK::F(f.to_bits())
            }
        }
        P::Str(s) => HK::Str(s.clone()),
        P::Tuple(t) => {
            let mut v = Vec::with_capacity(t.len());
            for x in t.iter() {
                v.push(hk(x)?);
            }
            HK::Tup(v)
        }
        P::Type(t) => HK::Id(*t as usize + 1),
        P::Py(o) => HK::Id(Rc::as_ptr(o) as *const u8 as usize),
        P::Func(f) => HK::Id(Rc::as_ptr(f) as *const u8 as usize),
        P::Set(s) if s.borrow().kind == DK::Frozen => {
            let mut v: Vec<HK> = vec![];
            for (k, _) in s.borrow().e.iter() {
                v.push(hk(k)?);
            }
            v.sort_by_key(|x| {
                use std::hash::{Hash, Hasher};
                let mut h = std::collections::hash_map::DefaultHasher::new();
                x.hash(&mut h);
                h.finish()
            });
            HK::Tup(v)
        }
        _ => return err("unhashable"),
    })
}

impl PD {
    pub fn new() -> PD {
        PD { e: vec![], idx: None, kind: DK::Plain }
    }
    fn reindex(&mut self) -> R<()> {
        if self.e.iter().all(|(k, _)| matches!(k, P::Str(_))) {
            let mut m: HashMap<Rc<str>, usize> = HashMap::with_capacity_and_hasher(self.e.len() * 2, Default::default());
            for (i, (k, _)) in self.e.iter().enumerate() {
                if let P::Str(s) = k {
                    m.insert(s.clone(), i);
                }
            }
            self.idx = Some(Idx::S(m));
        } else {
            let mut m = HashMap::with_capacity_and_hasher(self.e.len() * 2, Default::default());
            for (i, (k, _)) in self.e.iter().enumerate() {
                m.insert(hk(k)?, i);
            }
            self.idx = Some(Idx::G(m));
        }
        Ok(())
    }
    pub fn find(&mut self, k: &P) -> R<Option<usize>> {
        if let P::Str(s) = k {
            return Ok(self.find_s(s));
        }
        if self.e.len() > 8 {
            if !matches!(self.idx, Some(Idx::G(_))) {
                if matches!(self.idx, Some(Idx::S(_))) || self.e.iter().all(|(kk, _)| matches!(kk, P::Str(_))) {
                    hk(k)?;
                    return Ok(None);
                }
                self.reindex()?;
            }
            if let Some(Idx::G(m)) = &self.idx {
                return Ok(m.get(&hk(k)?).copied());
            }
        }
        let h = hk(k)?;
        for (i, (kk, _)) in self.e.iter().enumerate() {
            if hk(kk)? == h {
                return Ok(Some(i));
            }
        }
        Ok(None)
    }
    pub fn find_s(&mut self, k: &str) -> Option<usize> {
        if self.e.len() > 8 {
            if self.idx.is_none() {
                self.reindex().ok()?;
            }
            match &self.idx {
                Some(Idx::S(m)) => return m.get(k).copied(),
                Some(Idx::G(m)) => return m.get(&HK::Str(Rc::from(k))).copied(),
                None => {}
            }
        }
        for (i, (kk, _)) in self.e.iter().enumerate() {
            if let P::Str(t) = kk {
                if &**t == k {
                    return Some(i);
                }
            }
        }
        None
    }
    pub fn get(&mut self, k: &P) -> R<Option<P>> {
        Ok(self.find(k)?.map(|i| self.e[i].1.clone()))
    }
    pub fn set(&mut self, k: P, v: P) -> R<()> {
        match self.find(&k)? {
            Some(i) => self.e[i].1 = v,
            None => {
                let n = self.e.len();
                match (&mut self.idx, &k) {
                    (Some(Idx::S(m)), P::Str(ks)) => {
                        m.insert(ks.clone(), n);
                    }
                    (Some(Idx::G(m)), _) => {
                        m.insert(hk(&k)?, n);
                    }
                    (Some(Idx::S(_)), _) => self.idx = None,
                    _ => {}
                }
                self.e.push((k, v));
            }
        }
        Ok(())
    }
    pub fn remove(&mut self, k: &P) -> R<Option<P>> {
        match self.find(k)? {
            Some(i) => {
                let (_, v) = self.e.remove(i);
                self.idx = None;
                Ok(Some(v))
            }
            None => Ok(None),
        }
    }
}

pub fn s(x: &str) -> P {
    P::Str(Rc::from(x))
}
pub fn st(x: String) -> P {
    P::Str(Rc::from(x))
}
pub fn i(x: i64) -> P {
    P::Int(x)
}
pub fn list(v: Vec<P>) -> P {
    P::List(Rc::new(RefCell::new(v)))
}
pub fn tup(v: Vec<P>) -> P {
    P::Tuple(Rc::new(v))
}
pub fn dict_new() -> P {
    P::Dict(Rc::new(RefCell::new(PD::new())))
}
pub fn dict_from(items: Vec<(P, P)>) -> R<P> {
    let mut d = PD::new();
    for (k, v) in items {
        d.set(k, v)?;
    }
    Ok(P::Dict(Rc::new(RefCell::new(d))))
}
pub fn set_from(items: Vec<P>) -> R<P> {
    let mut d = PD::new();
    for k in items {
        if d.find(&k)?.is_none() {
            d.set(k, P::None)?;
        }
    }
    Ok(P::Set(Rc::new(RefCell::new(d))))
}
pub fn fset_from(items: Vec<P>) -> R<P> {
    let mut d = PD::new();
    d.kind = DK::Frozen;
    for k in items {
        if d.find(&k)?.is_none() {
            d.set(k, P::None)?;
        }
    }
    Ok(P::Set(Rc::new(RefCell::new(d))))
}
pub fn bl(b: bool) -> P {
    P::Bool(b)
}

#[inline]
pub fn truthy(p: &P) -> bool {
    match p {
        P::None => false,
        P::Bool(b) => *b,
        P::Int(x) => *x != 0,
        P::Float(x) => *x != 0.0,
        P::Str(x) => !x.is_empty(),
        P::List(l) => !l.borrow().is_empty(),
        P::Tuple(t) => !t.is_empty(),
        P::Dict(d) => !d.borrow().e.is_empty(),
        P::Set(d) => !d.borrow().e.is_empty(),
        _ => true,
    }
}
pub fn is_none(p: &P) -> bool {
    matches!(p, P::None)
}
pub fn is(a: &P, b: &P) -> bool {
    match (a, b) {
        (P::None, P::None) => true,
        (P::Bool(x), P::Bool(y)) => x == y,
        (P::List(x), P::List(y)) => Rc::ptr_eq(x, y),
        (P::Dict(x), P::Dict(y)) => Rc::ptr_eq(x, y),
        (P::Set(x), P::Set(y)) => Rc::ptr_eq(x, y),
        (P::Tuple(x), P::Tuple(y)) => Rc::ptr_eq(x, y),
        (P::Str(x), P::Str(y)) => Rc::ptr_eq(x, y),
        (P::Int(x), P::Int(y)) => x == y,
        (P::Type(x), P::Type(y)) => x == y,
        _ => false,
    }
}
pub fn id_of(p: &P) -> R<P> {
    Ok(P::Int(match p {
        P::List(x) => Rc::as_ptr(x) as *const u8 as usize as i64,
        P::Dict(x) => Rc::as_ptr(x) as *const u8 as usize as i64,
        P::Set(x) => Rc::as_ptr(x) as *const u8 as usize as i64,
        P::Tuple(x) => Rc::as_ptr(x) as *const u8 as usize as i64,
        P::Str(x) => Rc::as_ptr(x) as *const u8 as usize as i64,
        _ => return err("id of scalar"),
    }))
}
fn num(p: &P) -> Option<f64> {
    match p {
        P::Bool(b) => Some(*b as i64 as f64),
        P::Int(x) => Some(*x as f64),
        P::Float(x) => Some(*x),
        _ => None,
    }
}
fn intv(p: &P) -> Option<i64> {
    match p {
        P::Bool(b) => Some(*b as i64),
        P::Int(x) => Some(*x),
        _ => None,
    }
}
pub fn eq(a: &P, b: &P) -> R<bool> {
    Ok(match (a, b) {
        (P::None, P::None) => true,
        (P::Str(x), P::Str(y)) => x == y,
        (P::Int(x), P::Int(y)) => x == y,
        (P::List(x), P::List(y)) => {
            if Rc::ptr_eq(x, y) {
                return Ok(true);
            }
            let (x, y) = (x.borrow(), y.borrow());
            if x.len() != y.len() {
                return Ok(false);
            }
            for k in 0..x.len() {
                if !(is(&x[k], &y[k]) || eq(&x[k], &y[k])?) {
                    return Ok(false);
                }
            }
            true
        }
        (P::Tuple(x), P::Tuple(y)) => {
            if x.len() != y.len() {
                return Ok(false);
            }
            for k in 0..x.len() {
                if !(is(&x[k], &y[k]) || eq(&x[k], &y[k])?) {
                    return Ok(false);
                }
            }
            true
        }
        (P::Dict(x), P::Dict(y)) => {
            if Rc::ptr_eq(x, y) {
                return Ok(true);
            }
            let xs: Vec<(P, P)> = x.borrow().e.clone();
            if xs.len() != y.borrow().e.len() {
                return Ok(false);
            }
            for (k, v) in xs.iter() {
                let o = y.borrow_mut().get(k)?;
                match o {
                    Some(w) => {
                        if !(is(v, &w) || eq(v, &w)?) {
                            return Ok(false);
                        }
                    }
                    None => return Ok(false),
                }
            }
            true
        }
        (P::Set(x), P::Set(y)) => {
            let xs: Vec<P> = x.borrow().e.iter().map(|e| e.0.clone()).collect();
            if xs.len() != y.borrow().e.len() {
                return Ok(false);
            }
            for k in xs.iter() {
                if y.borrow_mut().find(k)?.is_none() {
                    return Ok(false);
                }
            }
            true
        }
        (P::Type(x), P::Type(y)) => x == y,
        (P::Func(x), P::Func(y)) => Rc::ptr_eq(x, y),
        _ => {
            if let (Some(x), Some(y)) = (num(a), num(b)) {
                if let (Some(xi), Some(yi)) = (intv(a), intv(b)) {
                    xi == yi
                } else {
                    x == y
                }
            } else {
                false
            }
        }
    })
}
pub fn cmp(a: &P, b: &P) -> R<std::cmp::Ordering> {
    use std::cmp::Ordering::*;
    match (a, b) {
        (P::Str(x), P::Str(y)) => return Ok(x.as_ref().cmp(y.as_ref())),
        (P::Int(x), P::Int(y)) => return Ok(x.cmp(y)),
        (P::Tuple(x), P::Tuple(y)) => return seq_cmp(x, y),
        (P::List(x), P::List(y)) => {
            let (x, y) = (x.borrow().clone(), y.borrow().clone());
            return seq_cmp(&x, &y);
        }
        _ => {}
    }
    if let (Some(xi), Some(yi)) = (intv(a), intv(b)) {
        return Ok(xi.cmp(&yi));
    }
    if let (Some(x), Some(y)) = (num(a), num(b)) {
        return match x.partial_cmp(&y) {
            Some(o) => Ok(o),
            None => err("nan compare"),
        };
    }
    let _ = (Less, Equal);
    err("TypeError: not orderable")
}
fn seq_cmp(x: &[P], y: &[P]) -> R<std::cmp::Ordering> {
    use std::cmp::Ordering::*;
    for k in 0..x.len().min(y.len()) {
        if !(is(&x[k], &y[k]) || eq(&x[k], &y[k])?) {
            return cmp(&x[k], &y[k]);
        }
    }
    Ok(x.len().cmp(&y.len()))
}
pub fn lt(a: &P, b: &P) -> R<bool> {
    Ok(cmp(a, b)? == std::cmp::Ordering::Less)
}
pub fn le(a: &P, b: &P) -> R<bool> {
    Ok(cmp(a, b)? != std::cmp::Ordering::Greater)
}
pub fn gt(a: &P, b: &P) -> R<bool> {
    Ok(cmp(a, b)? == std::cmp::Ordering::Greater)
}
pub fn ge(a: &P, b: &P) -> R<bool> {
    Ok(cmp(a, b)? != std::cmp::Ordering::Less)
}

pub fn clen(x: &str) -> usize {
    if x.is_ascii() {
        x.len()
    } else {
        x.chars().count()
    }
}
pub fn boff(x: &str, n: usize) -> usize {
    if x.is_ascii() {
        n.min(x.len())
    } else {
        match x.char_indices().nth(n) {
            Some((b, _)) => b,
            None => x.len(),
        }
    }
}
pub fn substr(x: &Rc<str>, a: usize, b: usize) -> P {
    if a >= b {
        return s("");
    }
    if x.is_ascii() {
        let b = b.min(x.len());
        if a >= b {
            return s("");
        }
        return s(&x[a..b]);
    }
    let ba = boff(x, a);
    let bb = boff(x, b);
    s(&x[ba..bb])
}

pub fn len(p: &P) -> R<i64> {
    Ok(match p {
        P::Str(x) => clen(x) as i64,
        P::List(l) => l.borrow().len() as i64,
        P::Tuple(t) => t.len() as i64,
        P::Dict(d) => d.borrow().e.len() as i64,
        P::Set(d) => d.borrow().e.len() as i64,
        _ => return err("TypeError: len"),
    })
}
pub fn items(p: &P) -> R<Vec<P>> {
    Ok(match p {
        P::List(l) => l.borrow().clone(),
        P::Tuple(t) => (**t).clone(),
        P::Dict(d) => d.borrow().e.iter().map(|e| e.0.clone()).collect(),
        P::Set(d) => d.borrow().e.iter().map(|e| e.0.clone()).collect(),
        P::Str(x) => x.chars().map(|c| s(c.encode_utf8(&mut [0; 4]))).collect(),
        _ => return err("TypeError: not iterable"),
    })
}
pub fn contains(c: &P, x: &P) -> R<bool> {
    Ok(match c {
        P::Str(h) => match x {
            P::Str(n) => h.contains(n.as_ref()),
            _ => return err("TypeError: in str"),
        },
        P::List(l) => {
            let v = l.borrow();
            for y in v.iter() {
                if is(y, x) || eq(y, x)? {
                    return Ok(true);
                }
            }
            false
        }
        P::Tuple(t) => {
            for y in t.iter() {
                if is(y, x) || eq(y, x)? {
                    return Ok(true);
                }
            }
            false
        }
        P::Dict(d) => d.borrow_mut().find(x)?.is_some(),
        P::Set(d) => d.borrow_mut().find(x)?.is_some(),
        P::Func(f) => truthy(&f(&[x.clone()])?),
        _ => return err("TypeError: in"),
    })
}

pub fn add(a: &P, b: &P) -> R<P> {
    match (a, b) {
        (P::Int(x), P::Int(y)) => x.checked_add(*y).map(P::Int).ok_or_else(|| Bail("overflow".into())),
        (P::Str(x), P::Str(y)) => {
            let mut r = String::with_capacity(x.len() + y.len());
            r.push_str(x);
            r.push_str(y);
            Ok(st(r))
        }
        (P::List(x), P::List(y)) => {
            let mut v = x.borrow().clone();
            v.extend(y.borrow().iter().cloned());
            Ok(list(v))
        }
        (P::Tuple(x), P::Tuple(y)) => {
            let mut v = (**x).clone();
            v.extend(y.iter().cloned());
            Ok(tup(v))
        }
        _ => {
            if let (Some(x), Some(y)) = (intv(a), intv(b)) {
                return x.checked_add(y).map(P::Int).ok_or_else(|| Bail("overflow".into()));
            }
            if let (Some(x), Some(y)) = (num(a), num(b)) {
                return Ok(P::Float(x + y));
            }
            err("TypeError: add")
        }
    }
}
pub fn sub(a: &P, b: &P) -> R<P> {
    if let (Some(x), Some(y)) = (intv(a), intv(b)) {
        return x.checked_sub(y).map(P::Int).ok_or_else(|| Bail("overflow".into()));
    }
    if let (Some(x), Some(y)) = (num(a), num(b)) {
        return Ok(P::Float(x - y));
    }
    if let (P::Set(x), P::Set(y)) = (a, b) {
        let xs: Vec<P> = x.borrow().e.iter().map(|e| e.0.clone()).collect();
        let mut out = vec![];
        for k in xs {
            if y.borrow_mut().find(&k)?.is_none() {
                out.push(k);
            }
        }
        return set_from(out);
    }
    err("TypeError: sub")
}
pub fn mul(a: &P, b: &P) -> R<P> {
    if let (Some(x), Some(y)) = (intv(a), intv(b)) {
        return x.checked_mul(y).map(P::Int).ok_or_else(|| Bail("overflow".into()));
    }
    if let (Some(x), Some(y)) = (num(a), num(b)) {
        return Ok(P::Float(x * y));
    }
    match (a, b) {
        (P::Str(x), n) | (n, P::Str(x)) if intv(n).is_some() => {
            let n = intv(n).unwrap();
            Ok(st(x.repeat(n.max(0) as usize)))
        }
        (P::List(x), n) | (n, P::List(x)) if intv(n).is_some() => {
            let n = intv(n).unwrap().max(0) as usize;
            let v = x.borrow().clone();
            let mut o = Vec::with_capacity(v.len() * n);
            for _ in 0..n {
                o.extend(v.iter().cloned());
            }
            Ok(list(o))
        }
        _ => err("TypeError: mul"),
    }
}
pub fn div(a: &P, b: &P) -> R<P> {
    match (num(a), num(b)) {
        (Some(x), Some(y)) => {
            if y == 0.0 {
                return err("ZeroDivisionError");
            }
            if let (Some(xi), Some(yi)) = (intv(a), intv(b)) {
                if xi.abs() < (1 << 53) && yi.abs() < (1 << 53) {
                    return Ok(P::Float(xi as f64 / yi as f64));
                }
                return err("big int division");
            }
            Ok(P::Float(x / y))
        }
        _ => err("TypeError: div"),
    }
}
pub fn floordiv(a: &P, b: &P) -> R<P> {
    if let (Some(x), Some(y)) = (intv(a), intv(b)) {
        if y == 0 {
            return err("ZeroDivisionError");
        }
        let q = x.checked_div(y).ok_or(Bail("overflow".into()))?;
        return Ok(P::Int(if x % y != 0 && ((x < 0) != (y < 0)) { q - 1 } else { q }));
    }
    err("floordiv float")
}
pub fn modulo(a: &P, b: &P) -> R<P> {
    if let (Some(x), Some(y)) = (intv(a), intv(b)) {
        if y == 0 {
            return err("ZeroDivisionError");
        }
        let r = x % y;
        return Ok(P::Int(if r != 0 && ((r < 0) != (y < 0)) { r + y } else { r }));
    }
    if let P::Str(f) = a {
        return fmt_percent(f, b);
    }
    err("TypeError: mod")
}
fn fmt_percent(f: &str, b: &P) -> R<P> {
    let args: Vec<P> = match b {
        P::Tuple(t) => (**t).clone(),
        x => vec![x.clone()],
    };
    let mut out = String::new();
    let mut it = f.chars().peekable();
    let mut k = 0;
    while let Some(c) = it.next() {
        if c != '%' {
            out.push(c);
            continue;
        }
        match it.next() {
            Some('%') => out.push('%'),
            Some('s') => {
                out.push_str(&to_str(args.get(k).ok_or(Bail("fmt".into()))?)?);
                k += 1
            }
            Some('d') => {
                match args.get(k) {
                    Some(P::Int(x)) => out.push_str(&x.to_string()),
                    _ => return err("fmt %d"),
                }
                k += 1
            }
            _ => return err("fmt"),
        }
    }
    if k != args.len() {
        return err("fmt count");
    }
    Ok(st(out))
}
pub fn to_str(p: &P) -> R<String> {
    Ok(match p {
        P::Str(x) => x.to_string(),
        P::Int(x) => x.to_string(),
        P::Bool(b) => (if *b { "True" } else { "False" }).to_string(),
        P::None => "None".to_string(),
        _ => return err("str() of object"),
    })
}
pub fn neg(a: &P) -> R<P> {
    match a {
        P::Int(x) => x.checked_neg().map(P::Int).ok_or_else(|| Bail("overflow".into())),
        P::Bool(b) => Ok(P::Int(-(*b as i64))),
        P::Float(x) => Ok(P::Float(-x)),
        _ => err("TypeError: neg"),
    }
}
pub fn pow(a: &P, b: &P) -> R<P> {
    match (intv(a), intv(b)) {
        (Some(x), Some(y)) if y >= 0 && y < 64 => x.checked_pow(y as u32).map(P::Int).ok_or_else(|| Bail("overflow".into())),
        _ => match (num(a), num(b)) {
            (Some(x), Some(y)) if x > 0.0 || (y.fract() == 0.0) => {
                let r = x.powf(y);
                if r.is_finite() { Ok(P::Float(r)) } else { err("pow nonfinite") }
            }
            _ => err("pow"),
        },
    }
}
pub fn bitor(a: &P, b: &P) -> R<P> {
    if let (P::Set(x), P::Set(y)) = (a, b) {
        let mut v: Vec<P> = x.borrow().e.iter().map(|e| e.0.clone()).collect();
        v.extend(y.borrow().e.iter().map(|e| e.0.clone()));
        return set_from(v);
    }
    if let (Some(x), Some(y)) = (intv(a), intv(b)) {
        return Ok(P::Int(x | y));
    }
    err("bitor")
}

fn norm_idx(i: i64, n: usize) -> Option<usize> {
    let j = if i < 0 { i + n as i64 } else { i };
    if j < 0 || j as usize >= n {
        None
    } else {
        Some(j as usize)
    }
}
pub fn getitem(c: &P, k: &P) -> R<P> {
    match c {
        P::Dict(d) => {
            let r = d.borrow_mut().get(k)?;
            match r {
                Some(v) => Ok(v),
                None => {
                    let kind = d.borrow().kind;
                    match kind {
                        DK::Counter | DK::DefInt => {
                            d.borrow_mut().set(k.clone(), P::Int(0))?;
                            Ok(P::Int(0))
                        }
                        DK::DefList => {
                            let l = list(vec![]);
                            d.borrow_mut().set(k.clone(), l.clone())?;
                            Ok(l)
                        }
                        _ => err("KeyError"),
                    }
                }
            }
        }
        P::List(l) => {
            let i = intv(k).ok_or(Bail("TypeError: list index".into()))?;
            let l = l.borrow();
            match norm_idx(i, l.len()) {
                Some(j) => Ok(l[j].clone()),
                None => err("IndexError"),
            }
        }
        P::Tuple(l) => {
            let i = intv(k).ok_or(Bail("TypeError: tuple index".into()))?;
            match norm_idx(i, l.len()) {
                Some(j) => Ok(l[j].clone()),
                None => err("IndexError"),
            }
        }
        P::Str(x) => {
            let i = intv(k).ok_or(Bail("TypeError: str index".into()))?;
            let n = clen(x);
            match norm_idx(i, n) {
                Some(j) => Ok(substr(x, j, j + 1)),
                None => err("IndexError"),
            }
        }
        _ => err("TypeError: not subscriptable"),
    }
}
pub fn getitem_s(c: &P, k: &str) -> R<P> {
    if let P::Dict(d) = c {
        let mut d = d.borrow_mut();
        if let Some(i) = d.find_s(k) {
            return Ok(d.e[i].1.clone());
        }
        let kind = d.kind;
        drop(d);
        if kind != DK::Plain {
            return getitem(c, &s(k));
        }
        return err("KeyError");
    }
    getitem(c, &s(k))
}
pub fn slice_bounds(n: usize, lo: &P, hi: &P) -> R<(usize, usize)> {
    let f = |p: &P, dflt: i64| -> R<i64> {
        match p {
            P::None => Ok(dflt),
            x => intv(x).ok_or(Bail("TypeError: slice index".into())),
        }
    };
    let n_i = n as i64;
    let mut a = f(lo, 0)?;
    let mut b = f(hi, n_i)?;
    if a < 0 {
        a = (a + n_i).max(0)
    }
    if b < 0 {
        b = (b + n_i).max(0)
    }
    a = a.min(n_i);
    b = b.min(n_i);
    Ok((a as usize, b.max(a) as usize))
}
pub fn slice(c: &P, lo: &P, hi: &P) -> R<P> {
    match c {
        P::Str(x) => {
            let n = clen(x);
            let (a, b) = slice_bounds(n, lo, hi)?;
            Ok(substr(x, a, b))
        }
        P::List(l) => {
            let l = l.borrow();
            let (a, b) = slice_bounds(l.len(), lo, hi)?;
            Ok(list(l[a..b].to_vec()))
        }
        P::Tuple(l) => {
            let (a, b) = slice_bounds(l.len(), lo, hi)?;
            Ok(tup(l[a..b].to_vec()))
        }
        _ => err("TypeError: slice"),
    }
}
pub fn setitem(c: &P, k: &P, v: P) -> R<()> {
    match c {
        P::Dict(d) => d.borrow_mut().set(k.clone(), v),
        P::List(l) => {
            let i = intv(k).ok_or(Bail("TypeError".into()))?;
            let mut l = l.borrow_mut();
            let n = l.len();
            match norm_idx(i, n) {
                Some(j) => {
                    l[j] = v;
                    Ok(())
                }
                None => err("IndexError"),
            }
        }
        _ => err("TypeError: item assignment"),
    }
}
pub fn setitem_s(c: &P, k: &'static str, v: P) -> R<()> {
    if let P::Dict(d) = c {
        let mut d = d.borrow_mut();
        if let Some(i) = d.find_s(k) {
            d.e[i].1 = v;
            return Ok(());
        }
        return d.set(s(k), v);
    }
    setitem(c, &s(k), v)
}
pub fn delitem(c: &P, k: &P) -> R<()> {
    match c {
        P::Dict(d) => match d.borrow_mut().remove(k)? {
            Some(_) => Ok(()),
            None => err("KeyError"),
        },
        P::List(l) => {
            let i = intv(k).ok_or(Bail("TypeError".into()))?;
            let mut l = l.borrow_mut();
            let n = l.len();
            match norm_idx(i, n) {
                Some(j) => {
                    l.remove(j);
                    Ok(())
                }
                None => err("IndexError"),
            }
        }
        _ => err("TypeError: del"),
    }
}
pub fn del_slice(c: &P, lo: &P, hi: &P) -> R<()> {
    if let P::List(l) = c {
        let mut l = l.borrow_mut();
        let (a, b) = slice_bounds(l.len(), lo, hi)?;
        l.drain(a..b);
        return Ok(());
    }
    err("TypeError: del slice")
}
pub fn set_slice(c: &P, lo: &P, hi: &P, v: &P) -> R<()> {
    if let P::List(l) = c {
        let nv = items(v)?;
        let mut l = l.borrow_mut();
        let (a, b) = slice_bounds(l.len(), lo, hi)?;
        l.splice(a..b, nv);
        return Ok(());
    }
    err("TypeError: slice assign")
}
pub fn unpack(p: &P, n: usize) -> R<Vec<P>> {
    let v = items(p)?;
    if v.len() != n {
        return err("ValueError: unpack");
    }
    Ok(v)
}

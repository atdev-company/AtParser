// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-FileCopyrightText: Copyright (c) 2001-2023 Python Software Foundation
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0 AND PSF-2.0
// Ported or generated from CPython 3.12 (PSF-2.0, (c) Python Software Foundation); changed: rewritten in Rust, reduced to the cases used. See THIRD_PARTY_NOTICES.
use super::rt::*;
use super::rtre;
use super::tables;
use crate::unitab;
use crate::util::{is_space, Bail};
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

fn inr(t: &[(u32, u32)], u: u32) -> bool {
    t.binary_search_by(|&(a, b)| if u < a { std::cmp::Ordering::Greater } else if u > b { std::cmp::Ordering::Less } else { std::cmp::Ordering::Equal }).is_ok()
}
fn as_str<'a>(p: &'a P) -> R<&'a Rc<str>> {
    match p {
        P::Str(x) => Ok(x),
        _ => err("TypeError: expected str"),
    }
}
fn as_int(p: &P) -> R<i64> {
    match p {
        P::Int(x) => Ok(*x),
        P::Bool(b) => Ok(*b as i64),
        _ => err("TypeError: expected int"),
    }
}
pub fn call(f: &P, a: &[P]) -> R<P> {
    match f {
        P::Func(fr) => fr(a),
        _ => err("TypeError: not callable"),
    }
}

pub fn b_any(v: &[P]) -> bool {
    v.iter().any(truthy)
}
pub fn b_all(v: &[P]) -> bool {
    v.iter().all(truthy)
}
pub fn b_sum(v: &[P], start: Option<&P>) -> R<P> {
    let mut acc = start.cloned().unwrap_or(P::Int(0));
    let mut i = 0usize;
    if let P::Int(mut ir) = acc {
        while i < v.len() {
            match &v[i] {
                P::Int(_) | P::Bool(_) => {
                    let xv = match &v[i] { P::Int(x) => *x, P::Bool(b) => *b as i64, _ => 0 };
                    match ir.checked_add(xv) {
                        Some(n) => ir = n,
                        None => break,
                    }
                }
                _ => break,
            }
            i += 1;
        }
        acc = P::Int(ir);
    }
    while i < v.len() {
        if let P::Float(fr0) = acc {
            let (mut f, mut c) = (fr0, 0.0f64);
            while i < v.len() {
                let x = match &v[i] {
                    P::Float(x) => *x,
                    P::Int(n) => {
                        f += *n as f64;
                        i += 1;
                        continue;
                    }
                    P::Bool(b) => {
                        f += *b as i64 as f64;
                        i += 1;
                        continue;
                    }
                    _ => break,
                };
                let t = f + x;
                if f.abs() >= x.abs() {
                    c += (f - t) + x;
                } else {
                    c += (x - t) + f;
                }
                f = t;
                i += 1;
            }
            if c != 0.0 && c.is_finite() {
                f += c;
            }
            acc = P::Float(f);
            if i >= v.len() {
                break;
            }
        }
        acc = add(&acc, &v[i])?;
        i += 1;
    }
    Ok(acc)
}
pub fn b_minmax(v: Vec<P>, key: Option<&P>, default: Option<&P>, want_max: bool) -> R<P> {
    if v.is_empty() {
        return match default {
            Some(d) => Ok(d.clone()),
            None => err("ValueError: empty min/max"),
        };
    }
    let keys: Vec<P> = match key {
        Some(k) if !matches!(k, P::None) => v.iter().map(|x| call(k, &[x.clone()])).collect::<R<_>>()?,
        _ => v.clone(),
    };
    let mut best = 0usize;
    for i in 1..v.len() {
        let c = cmp(&keys[i], &keys[best])?;
        if (want_max && c == std::cmp::Ordering::Greater) || (!want_max && c == std::cmp::Ordering::Less) {
            best = i;
        }
    }
    Ok(v[best].clone())
}
pub fn b_sorted(v: Vec<P>, key: Option<&P>, reverse: bool) -> R<Vec<P>> {
    let _t = super::rtx::tag(6);
    let keys: Vec<P> = match key {
        Some(k) if !matches!(k, P::None) => v.iter().map(|x| call(k, &[x.clone()])).collect::<R<_>>()?,
        _ => v.clone(),
    };
    let mut idx: Vec<usize> = (0..v.len()).collect();
    let errc: RefCell<Option<Bail>> = RefCell::new(None);
    idx.sort_by(|&a, &b| {
        if errc.borrow().is_some() {
            return std::cmp::Ordering::Equal;
        }
        let r = match (cmp(&keys[a], &keys[b]), cmp(&keys[b], &keys[a])) {
            (Ok(x), Ok(_)) => x,
            (Err(e), _) | (_, Err(e)) => {
                *errc.borrow_mut() = Some(e);
                std::cmp::Ordering::Equal
            }
        };
        if reverse {
            r.reverse()
        } else {
            r
        }
    });
    if let Some(e) = errc.into_inner() {
        return Err(e);
    }
    Ok(idx.into_iter().map(|i| v[i].clone()).collect())
}
pub fn b_int(p: &P) -> R<P> {
    match p {
        P::Int(_) => Ok(p.clone()),
        P::Bool(b) => Ok(P::Int(*b as i64)),
        P::Float(f) => {
            if f.is_finite() && f.abs() < 9e18 {
                Ok(P::Int(f.trunc() as i64))
            } else {
                err("int(float)")
            }
        }
        P::Str(x) => match crate::util::py_int(x)? {
            Some(n) => Ok(P::Int(n)),
            None => err("ValueError: int()"),
        },
        _ => err("TypeError: int()"),
    }
}
pub fn b_float(p: &P) -> R<P> {
    match p {
        P::Int(x) => Ok(P::Float(*x as f64)),
        P::Bool(b) => Ok(P::Float(*b as i64 as f64)),
        P::Float(_) => Ok(p.clone()),
        _ => err("float()"),
    }
}
pub fn b_abs(p: &P) -> R<P> {
    match p {
        P::Int(x) => x.checked_abs().map(P::Int).ok_or(Bail("overflow".into())),
        P::Bool(b) => Ok(P::Int(*b as i64)),
        P::Float(f) => Ok(P::Float(f.abs())),
        _ => err("abs"),
    }
}
pub fn b_round(p: &P, nd: Option<&P>) -> R<P> {
    let x = match p {
        P::Int(_) | P::Bool(_) => return if nd.is_none() { b_int(p) } else { Ok(p.clone()) },
        P::Float(f) => *f,
        _ => return err("round"),
    };
    match nd {
        None | Some(P::None) => {
            if !x.is_finite() || x.abs() > 9e15 {
                return err("round big");
            }
            Ok(P::Int(x.round_ties_even() as i64))
        }
        Some(n) => {
            let n = as_int(n)?;
            if !(0..=15).contains(&n) || !x.is_finite() {
                return err("round nd");
            }
            let t = format!("{:.*}", n as usize, x);
            Ok(P::Float(t.parse::<f64>().map_err(|_| Bail("round parse".into()))?))
        }
    }
}
pub fn b_enumerate(v: Vec<P>, start: i64) -> Vec<P> {
    v.into_iter().enumerate().map(|(i, x)| tup(vec![P::Int(i as i64 + start), x])).collect()
}
pub fn b_zip(vs: Vec<Vec<P>>) -> Vec<P> {
    let n = vs.iter().map(|v| v.len()).min().unwrap_or(0);
    (0..n).map(|i| tup(vs.iter().map(|v| v[i].clone()).collect())).collect()
}
pub fn b_range(a: i64, b: i64, st: i64) -> R<Vec<P>> {
    if st == 0 {
        return err("range step 0");
    }
    let mut v = vec![];
    let mut x = a;
    while (st > 0 && x < b) || (st < 0 && x > b) {
        v.push(P::Int(x));
        x += st;
    }
    Ok(v)
}
pub fn b_list(p: &P) -> R<P> {
    Ok(list(items(p)?))
}
pub fn b_tuple(p: &P) -> R<P> {
    Ok(tup(items(p)?))
}
pub fn b_set(p: &P) -> R<P> {
    set_from(items(p)?)
}
pub fn b_dict_copy(p: &P) -> R<P> {
    match p {
        P::Dict(d) => {
            let mut n = d.borrow().clone();
            n.idx = None;
            n.kind = DK::Plain;
            Ok(P::Dict(Rc::new(RefCell::new(n))))
        }
        P::List(_) | P::Tuple(_) => {
            let mut d = PD::new();
            for it in items(p)? {
                let kv = items(&it)?;
                if kv.len() != 2 {
                    return err("dict() seq");
                }
                d.set(kv[0].clone(), kv[1].clone())?;
            }
            Ok(P::Dict(Rc::new(RefCell::new(d))))
        }
        _ => err("dict()"),
    }
}
pub fn b_isinstance(x: &P, t: &P) -> R<bool> {
    match t {
        P::Tuple(ts) => {
            for y in ts.iter() {
                if b_isinstance(x, y)? {
                    return Ok(true);
                }
            }
            Ok(false)
        }
        P::Type(ty) => Ok(match (x, ty) {
            (P::Int(_), Ty::Int) | (P::Bool(_), Ty::Int) | (P::Bool(_), Ty::Bool) | (P::Float(_), Ty::Float) | (P::Str(_), Ty::Str) | (P::List(_), Ty::List) | (P::Dict(_), Ty::Dict) | (P::Tuple(_), Ty::Tuple) | (P::None, Ty::NoneT) => true,
            (P::Set(_), Ty::Set) => true,
            (P::Dict(d), Ty::Dict) if d.borrow().kind != DK::Plain => true,
            _ => false,
        }),
        _ => err("isinstance arg"),
    }
}
pub fn b_type(x: &P) -> R<P> {
    Ok(P::Type(match x {
        P::Int(_) => Ty::Int,
        P::Bool(_) => Ty::Bool,
        P::Float(_) => Ty::Float,
        P::Str(_) => Ty::Str,
        P::List(_) => Ty::List,
        P::Dict(d) if d.borrow().kind == DK::Plain => Ty::Dict,
        P::Tuple(_) => Ty::Tuple,
        P::None => Ty::NoneT,
        P::Set(_) => Ty::Set,
        _ => return err("type()"),
    }))
}
pub fn counter(v: Vec<P>) -> R<P> {
    let mut d = PD::new();
    d.kind = DK::Counter;
    for x in v {
        let c = match d.get(&x)? {
            Some(P::Int(n)) => n,
            _ => 0,
        };
        d.set(x, P::Int(c + 1))?;
    }
    Ok(P::Dict(Rc::new(RefCell::new(d))))
}
pub fn defaultdict(kind: DK) -> P {
    let mut d = PD::new();
    d.kind = kind;
    P::Dict(Rc::new(RefCell::new(d)))
}
pub fn deepcopy(p: &P) -> R<P> {
    let _t = super::rtx::tag(7);
    let mut memo: HashMap<usize, P> = HashMap::new();
    dc(p, &mut memo)
}
fn dc(p: &P, memo: &mut HashMap<usize, P>) -> R<P> {
    match p {
        P::List(l) => {
            let key = Rc::as_ptr(l) as *const u8 as usize;
            if let Some(x) = memo.get(&key) {
                return Ok(x.clone());
            }
            let out = Rc::new(RefCell::new(Vec::new()));
            memo.insert(key, P::List(out.clone()));
            let src = l.borrow().clone();
            let mut v = Vec::with_capacity(src.len());
            for x in src.iter() {
                v.push(dc(x, memo)?);
            }
            *out.borrow_mut() = v;
            Ok(P::List(out))
        }
        P::Dict(d) => {
            let key = Rc::as_ptr(d) as *const u8 as usize;
            if let Some(x) = memo.get(&key) {
                return Ok(x.clone());
            }
            let kind = d.borrow().kind;
            let out = Rc::new(RefCell::new(PD { e: vec![], idx: None, kind }));
            memo.insert(key, P::Dict(out.clone()));
            let src = d.borrow().e.clone();
            for (k, v) in src.iter() {
                let nk = dc(k, memo)?;
                let nv = dc(v, memo)?;
                out.borrow_mut().set(nk, nv)?;
            }
            Ok(P::Dict(out))
        }
        P::Set(d) => {
            let key = Rc::as_ptr(d) as *const u8 as usize;
            if let Some(x) = memo.get(&key) {
                return Ok(x.clone());
            }
            let kind = d.borrow().kind;
            let out = Rc::new(RefCell::new(PD { e: vec![], idx: None, kind }));
            memo.insert(key, P::Set(out.clone()));
            let src = d.borrow().e.clone();
            for (k, _) in src.iter() {
                let nk = dc(k, memo)?;
                out.borrow_mut().set(nk, P::None)?;
            }
            Ok(P::Set(out))
        }
        P::Tuple(t) => {
            let key = Rc::as_ptr(t) as *const u8 as usize;
            if let Some(x) = memo.get(&key) {
                return Ok(x.clone());
            }
            let mut v = Vec::with_capacity(t.len());
            let mut same = true;
            for x in t.iter() {
                let y = dc(x, memo)?;
                if !is(&y, x) {
                    same = false;
                }
                v.push(y);
            }
            let r = if same { p.clone() } else { tup(v) };
            memo.insert(key, r.clone());
            Ok(r)
        }
        P::Match(_) | P::Rx(_) | P::Py(_) => err("deepcopy opaque"),
        _ => Ok(p.clone()),
    }
}
pub fn seqmatch_ratio(a: &str, b: &str) -> R<f64> {
    let a: Vec<char> = a.chars().collect();
    let b: Vec<char> = b.chars().collect();
    if b.len() >= 200 {
        return err("autojunk");
    }
    let mut b2j: HashMap<char, Vec<usize>> = HashMap::new();
    for (j, c) in b.iter().enumerate() {
        b2j.entry(*c).or_default().push(j);
    }
    let mut queue = vec![(0usize, a.len(), 0usize, b.len())];
    let mut matched = 0usize;
    while let Some((alo, ahi, blo, bhi)) = queue.pop() {
        let (mut besti, mut bestj, mut bestsize) = (alo, blo, 0usize);
        let mut j2len: HashMap<usize, usize> = HashMap::new();
        for i in alo..ahi {
            let mut nj: HashMap<usize, usize> = HashMap::new();
            if let Some(js) = b2j.get(&a[i]) {
                for &j in js {
                    if j < blo {
                        continue;
                    }
                    if j >= bhi {
                        break;
                    }
                    let k = if j > 0 { j2len.get(&(j - 1)).copied().unwrap_or(0) } else { 0 } + 1;
                    nj.insert(j, k);
                    if k > bestsize {
                        besti = i + 1 - k;
                        bestj = j + 1 - k;
                        bestsize = k;
                    }
                }
            }
            j2len = nj;
        }
        if bestsize > 0 {
            matched += bestsize;
            if alo < besti && blo < bestj {
                queue.push((alo, besti, blo, bestj));
            }
            if besti + bestsize < ahi && bestj + bestsize < bhi {
                queue.push((besti + bestsize, ahi, bestj + bestsize, bhi));
            }
        }
    }
    let t = a.len() + b.len();
    Ok(if t == 0 { 1.0 } else { 2.0 * matched as f64 / t as f64 })
}

fn is_ws_ch(c: char) -> bool {
    is_space(c)
}
pub fn s_strip(x: &Rc<str>, chars: Option<&P>, left: bool, right: bool) -> R<P> {
    let t: &str = x;
    let r: &str = match chars {
        None | Some(P::None) => {
            let mut r = t;
            if left {
                r = r.trim_start_matches(is_ws_ch);
            }
            if right {
                r = r.trim_end_matches(is_ws_ch);
            }
            r
        }
        Some(P::Str(cs)) => {
            let set: Vec<char> = cs.chars().collect();
            let mut r = t;
            if left {
                r = r.trim_start_matches(|c| set.contains(&c));
            }
            if right {
                r = r.trim_end_matches(|c| set.contains(&c));
            }
            r
        }
        _ => return err("strip arg"),
    };
    if r.len() == t.len() {
        Ok(P::Str(x.clone()))
    } else {
        Ok(s(r))
    }
}
pub fn s_split(x: &Rc<str>, sep: Option<&P>, maxsplit: i64) -> R<P> {
    let mut out: Vec<P> = vec![];
    match sep {
        None | Some(P::None) => {
            if maxsplit >= 0 {
                return err("split maxsplit with None sep");
            }
            for w in x.split(is_ws_ch).filter(|w| !w.is_empty()) {
                out.push(s(w));
            }
        }
        Some(P::Str(sp)) => {
            if sp.is_empty() {
                return err("empty separator");
            }
            if maxsplit < 0 {
                for w in x.split(&**sp) {
                    out.push(s(w));
                }
            } else {
                for w in x.splitn(maxsplit as usize + 1, &**sp) {
                    out.push(s(w));
                }
            }
        }
        _ => return err("split arg"),
    }
    Ok(list(out))
}
pub fn s_lower(x: &Rc<str>) -> R<P> {
    if x.is_ascii() {
        return Ok(s(&x.to_ascii_lowercase()));
    }
    Ok(st(super::pylower::lower_full(x)))
}
pub fn s_upper(x: &Rc<str>) -> R<P> {
    if x.is_ascii() {
        return Ok(s(&x.to_ascii_uppercase()));
    }
    let mut o = String::with_capacity(x.len());
    for c in x.chars() {
        if c.is_ascii() {
            o.push(c.to_ascii_uppercase());
        } else {
            match tables::UPPERF.binary_search_by_key(&(c as u32), |e| e.0) {
                Ok(i) => o.push_str(tables::UPPERF[i].1),
                Err(_) => o.push(c),
            }
        }
    }
    Ok(st(o))
}
fn is_alpha(c: char) -> bool {
    crate::pyuni::isalpha(c)
}
fn s_pred(x: &str, f: impl Fn(char) -> bool) -> bool {
    !x.is_empty() && x.chars().all(f)
}
fn cased(c: char) -> bool {
    inr(tables::CASED, c as u32)
}
pub fn s_islower(x: &str) -> bool {
    let mut any = false;
    for c in x.chars() {
        if inr(tables::ISUPPER, c as u32) || inr(tables::ISTITLE, c as u32) {
            return false;
        }
        if inr(tables::ISLOWER, c as u32) {
            any = true;
        }
    }
    any
}
pub fn s_isupper(x: &str) -> bool {
    let mut any = false;
    for c in x.chars() {
        if inr(tables::ISLOWER, c as u32) || inr(tables::ISTITLE, c as u32) {
            return false;
        }
        if inr(tables::ISUPPER, c as u32) {
            any = true;
        }
    }
    any
}
pub fn arrow_name(c: char) -> bool {
    inr(tables::ARROW, c as u32)
}

fn kwget<'a>(kw: &'a [(&str, P)], k: &str) -> Option<&'a P> {
    kw.iter().find(|x| x.0 == k).map(|x| &x.1)
}
pub fn meth(r: &P, name: &str, a: &[P], kw: &[(&str, P)]) -> R<P> {
    let _t = super::rtx::tag(4);
    match r {
        P::Dict(d) => match name {
            "get" => {
                let r = d.borrow_mut().get(&a[0])?;
                Ok(match r {
                    Some(v) => v,
                    None => a.get(1).cloned().unwrap_or(P::None),
                })
            }
            "setdefault" => {
                let r = d.borrow_mut().get(&a[0])?;
                match r {
                    Some(v) => Ok(v),
                    None => {
                        let v = a.get(1).cloned().unwrap_or(P::None);
                        d.borrow_mut().set(a[0].clone(), v.clone())?;
                        Ok(v)
                    }
                }
            }
            "pop" => {
                let r = d.borrow_mut().remove(&a[0])?;
                match r {
                    Some(v) => Ok(v),
                    None => match a.get(1) {
                        Some(x) => Ok(x.clone()),
                        None => err("KeyError"),
                    },
                }
            }
            "items" => Ok(list(d.borrow().e.iter().map(|(k, v)| tup(vec![k.clone(), v.clone()])).collect())),
            "values" => Ok(list(d.borrow().e.iter().map(|e| e.1.clone()).collect())),
            "keys" => Ok(list(d.borrow().e.iter().map(|e| e.0.clone()).collect())),
            "update" => {
                let src = match &a[0] {
                    P::Dict(o) => o.borrow().e.clone(),
                    _ => return err("update arg"),
                };
                for (k, v) in src {
                    d.borrow_mut().set(k, v)?;
                }
                Ok(P::None)
            }
            "clear" => {
                let mut b = d.borrow_mut();
                b.e.clear();
                b.idx = None;
                Ok(P::None)
            }
            "copy" => b_dict_copy(r),
            "most_common" => {
                let it: Vec<P> = d.borrow().e.iter().map(|(k, v)| tup(vec![k.clone(), v.clone()])).collect();
                let srt = b_sorted(it, Some(&P::Func(Rc::new(|a: &[P]| getitem(&a[0], &P::Int(1))))), true)?;
                let n = match a.get(0) {
                    Some(P::Int(n)) => *n as usize,
                    _ => srt.len(),
                };
                Ok(list(srt.into_iter().take(n).collect()))
            }
            _ => err(&format!("dict.{}", name)),
        },
        P::List(l) => match name {
            "append" => {
                l.borrow_mut().push(a[0].clone());
                Ok(P::None)
            }
            "extend" => {
                let v = items(&a[0])?;
                l.borrow_mut().extend(v);
                Ok(P::None)
            }
            "pop" => {
                let mut l = l.borrow_mut();
                if a.is_empty() {
                    return l.pop().ok_or(Bail("IndexError: pop".into()));
                }
                let i = as_int(&a[0])?;
                let n = l.len() as i64;
                let j = if i < 0 { i + n } else { i };
                if j < 0 || j >= n {
                    return err("IndexError");
                }
                Ok(l.remove(j as usize))
            }
            "index" => {
                let v = l.borrow().clone();
                for (k, y) in v.iter().enumerate() {
                    if is(y, &a[0]) || eq(y, &a[0])? {
                        return Ok(P::Int(k as i64));
                    }
                }
                err("ValueError: index")
            }
            "count" => {
                let v = l.borrow().clone();
                let mut n = 0;
                for y in v.iter() {
                    if is(y, &a[0]) || eq(y, &a[0])? {
                        n += 1;
                    }
                }
                Ok(P::Int(n))
            }
            "sort" => {
                let v = l.borrow().clone();
                let rev = kwget(kw, "reverse").map_or(false, truthy);
                let out = b_sorted(v, kwget(kw, "key"), rev)?;
                *l.borrow_mut() = out;
                Ok(P::None)
            }
            "insert" => {
                let i = as_int(&a[0])?;
                let mut l = l.borrow_mut();
                let n = l.len() as i64;
                let j = if i < 0 { (i + n).max(0) } else { i.min(n) };
                l.insert(j as usize, a[1].clone());
                Ok(P::None)
            }
            "clear" => {
                l.borrow_mut().clear();
                Ok(P::None)
            }
            "copy" => Ok(list(l.borrow().clone())),
            "remove" => {
                let v = l.borrow().clone();
                for (k, y) in v.iter().enumerate() {
                    if is(y, &a[0]) || eq(y, &a[0])? {
                        l.borrow_mut().remove(k);
                        return Ok(P::None);
                    }
                }
                err("ValueError: remove")
            }
            _ => err(&format!("list.{}", name)),
        },
        P::Tuple(t) => match name {
            "index" => {
                for (k, y) in t.iter().enumerate() {
                    if is(y, &a[0]) || eq(y, &a[0])? {
                        return Ok(P::Int(k as i64));
                    }
                }
                err("ValueError: index")
            }
            "count" => {
                let mut n = 0;
                for y in t.iter() {
                    if is(y, &a[0]) || eq(y, &a[0])? {
                        n += 1;
                    }
                }
                Ok(P::Int(n))
            }
            _ => err(&format!("tuple.{}", name)),
        },
        P::Set(d) => match name {
            "add" => {
                if d.borrow_mut().find(&a[0])?.is_none() {
                    d.borrow_mut().set(a[0].clone(), P::None)?;
                }
                Ok(P::None)
            }
            "discard" => {
                d.borrow_mut().remove(&a[0])?;
                Ok(P::None)
            }
            "update" => {
                for x in items(&a[0])? {
                    if d.borrow_mut().find(&x)?.is_none() {
                        d.borrow_mut().set(x, P::None)?;
                    }
                }
                Ok(P::None)
            }
            _ => err(&format!("set.{}", name)),
        },
        P::Str(x) => smeth(x, name, a, kw),
        P::Match(m) => match name {
            "group" => rtre::m_group(m, a),
            "start" => rtre::m_start(m, a),
            "end" => rtre::m_end(m, a),
            "span" => rtre::m_span(m, a),
            "groups" => Ok(rtre::m_groups(m)),
            _ => err(&format!("match.{}", name)),
        },
        P::Rx(rx) => {
            let sarg = as_str(&a[0])?;
            match name {
                "match" => rtre::exec(rx, sarg, super::re::Mode::Match, 0),
                "search" => rtre::exec(rx, sarg, super::re::Mode::Search, 0),
                "fullmatch" => rtre::exec(rx, sarg, super::re::Mode::Full, 0),
                "findall" => rtre::findall(rx, sarg),
                "finditer" => rtre::finditer(rx, sarg),
                "split" => rtre::split(rx, sarg, 0),
                _ => err(&format!("rx.{}", name)),
            }
        }
        _ => err(&format!("method {} on non-object", name)),
    }
}
pub fn rx_sub(rx: &P, repl: &P, x: &P, count: Option<&P>) -> R<P> {
    match (rx, x) {
        (P::Rx(r), P::Str(sx)) => {
            let c = match count {
                Some(P::Int(n)) => *n as usize,
                None => 0,
                _ => return err("count"),
            };
            rtre::sub(r, repl, sx, c)
        }
        _ => err("sub args"),
    }
}
fn smeth(x: &Rc<str>, name: &str, a: &[P], kw: &[(&str, P)]) -> R<P> {
    match name {
        "strip" => s_strip(x, a.get(0), true, true),
        "lstrip" => s_strip(x, a.get(0), true, false),
        "rstrip" => s_strip(x, a.get(0), false, true),
        "split" => {
            let sep = a.get(0).or(kwget(kw, "sep"));
            let ms = a.get(1).or(kwget(kw, "maxsplit")).map(as_int).transpose()?.unwrap_or(-1);
            s_split(x, sep, ms)
        }
        "join" => {
            let v = items(&a[0])?;
            let mut o = String::new();
            for (k, e) in v.iter().enumerate() {
                if k > 0 {
                    o.push_str(x);
                }
                match e {
                    P::Str(t) => o.push_str(t),
                    _ => return err("TypeError: join"),
                }
            }
            Ok(st(o))
        }
        "startswith" | "endswith" => {
            let st_ = name == "startswith";
            let chk = |p: &P| -> R<bool> {
                let t = as_str(p)?;
                Ok(if st_ { x.starts_with(&**t) } else { x.ends_with(&**t) })
            };
            if a.len() != 1 {
                return err("startswith args");
            }
            match &a[0] {
                P::Tuple(ts) => {
                    for t in ts.iter() {
                        if chk(t)? {
                            return Ok(P::Bool(true));
                        }
                    }
                    Ok(P::Bool(false))
                }
                p => Ok(P::Bool(chk(p)?)),
            }
        }
        "replace" => {
            let (o, n) = (as_str(&a[0])?, as_str(&a[1])?);
            if o.is_empty() {
                return err("replace empty");
            }
            Ok(match a.get(2) {
                Some(c) => st(x.replacen(&**o, n, as_int(c)?.max(0) as usize)),
                None => st(x.replace(&**o, n)),
            })
        }
        "lower" => s_lower(x),
        "upper" => s_upper(x),
        "isalpha" => Ok(P::Bool(s_pred(x, is_alpha))),
        "isdigit" => Ok(P::Bool(s_pred(x, |c| c.is_ascii_digit() || unitab::is_digit_char(c)))),
        "isspace" => Ok(P::Bool(s_pred(x, is_space))),
        "islower" => Ok(P::Bool(s_islower(x))),
        "isupper" => Ok(P::Bool(s_isupper(x))),
        "isascii" => Ok(P::Bool(x.is_ascii())),
        "count" => {
            let t = as_str(&a[0])?;
            if t.is_empty() {
                return Ok(P::Int(clen(x) as i64 + 1));
            }
            Ok(P::Int(x.matches(&**t).count() as i64))
        }
        "index" => {
            let t = as_str(&a[0])?;
            match x.find(&**t) {
                Some(b) => Ok(P::Int(clen(&x[..b]) as i64)),
                None => err("ValueError: substring not found"),
            }
        }
        "find" => {
            let t = as_str(&a[0])?;
            match x.find(&**t) {
                Some(b) => Ok(P::Int(clen(&x[..b]) as i64)),
                None => Ok(P::Int(-1)),
            }
        }
        "translate" => {
            let tab = &a[0];
            let mut o = String::with_capacity(x.len());
            for c in x.chars() {
                let k = P::Int(c as i64);
                let r = match tab {
                    P::Dict(d) => d.borrow_mut().get(&k)?,
                    _ => return err("translate table"),
                };
                match r {
                    None => o.push(c),
                    Some(P::None) => {}
                    Some(P::Int(n)) => o.push(char::from_u32(n as u32).ok_or(Bail("chr".into()))?),
                    Some(P::Str(t)) => o.push_str(&t),
                    _ => return err("translate value"),
                }
            }
            Ok(st(o))
        }
        _ => err(&format!("str.{}", name)),
    }
}
pub fn maketrans(a: &str, b: &str) -> R<P> {
    let (x, y): (Vec<char>, Vec<char>) = (a.chars().collect(), b.chars().collect());
    if x.len() != y.len() {
        return err("maketrans");
    }
    let mut d = PD::new();
    for (p, q) in x.iter().zip(y.iter()) {
        d.set(P::Int(*p as i64), P::Int(*q as i64))?;
    }
    Ok(P::Dict(Rc::new(RefCell::new(d))))
}

#[inline]
pub fn m_get(r: &P, k: &P, d: Option<P>) -> R<P> {
    if let P::Dict(dd) = r {
        let v = dd.borrow_mut().get(k)?;
        return Ok(match v {
            Some(x) => x,
            None => d.unwrap_or(P::None),
        });
    }
    meth(r, "get", &match d { Some(x) => vec![k.clone(), x], None => vec![k.clone()] }, &[])
}
#[inline]
pub fn m_get_s(r: &P, k: &str, d: Option<P>) -> R<P> {
    if let P::Dict(dd) = r {
        let mut b = dd.borrow_mut();
        if let Some(i) = b.find_s(k) {
            return Ok(b.e[i].1.clone());
        }
        return Ok(d.unwrap_or(P::None));
    }
    meth(r, "get", &match d { Some(x) => vec![s(k), x], None => vec![s(k)] }, &[])
}
#[inline]
pub fn m_append(r: &P, x: P) -> R<P> {
    if let P::List(l) = r {
        l.borrow_mut().push(x);
        return Ok(P::None);
    }
    meth(r, "append", &[x], &[])
}
pub fn m_strip(r: &P, mode: u8) -> R<P> {
    let _t = super::rtx::tag(5);
    if let P::Str(x) = r {
        return s_strip(x, None, mode & 1 != 0, mode & 2 != 0);
    }
    meth(r, ["", "lstrip", "rstrip", "strip"][mode as usize], &[], &[])
}
pub fn m_rx(r: &P, mode: u8, x: &P) -> R<P> {
    if let (P::Rx(rx), P::Str(sx)) = (r, x) {
        let m = match mode {
            0 => super::re::Mode::Match,
            1 => super::re::Mode::Search,
            _ => super::re::Mode::Full,
        };
        return rtre::exec(rx, sx, m, 0);
    }
    meth(r, ["match", "search", "fullmatch"][mode as usize], &[x.clone()], &[])
}
pub fn m_group1(r: &P, g: Option<&P>) -> R<P> {
    if let P::Match(m) = r {
        return match g {
            None => Ok(rtre::group1(m, 0)),
            Some(P::Int(n)) if *n >= 0 && (*n as usize) <= m.rx.re.ngroups => Ok(rtre::group1(m, *n as usize)),
            Some(x) => rtre::m_group(m, std::slice::from_ref(x)),
        };
    }
    meth(r, "group", &match g { Some(x) => vec![x.clone()], None => vec![] }, &[])
}
pub fn m_startswith(r: &P, a: &P, start: bool) -> R<P> {
    let _t = super::rtx::tag(5);
    if let (P::Str(x), P::Str(t)) = (r, a) {
        return Ok(P::Bool(if start { x.starts_with(&**t) } else { x.ends_with(&**t) }));
    }
    meth(r, if start { "startswith" } else { "endswith" }, &[a.clone()], &[])
}

// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use super::rt::*;
use super::rtm::*;
use super::rtre;
use crate::util::Bail;
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

struct SyncCell<T>(std::cell::UnsafeCell<T>);
// SAFETY: the structure runtime is only ever entered with the GIL held (single thread at a time)
unsafe impl<T> Sync for SyncCell<T> {}
static CONSTS: SyncCell<Vec<P>> = SyncCell(std::cell::UnsafeCell::new(Vec::new()));
static GL: SyncCell<Vec<P>> = SyncCell(std::cell::UnsafeCell::new(Vec::new()));
thread_local! {
    static RXC: RefCell<HashMap<(String, u32), P>> = RefCell::new(HashMap::new());
    pub static ENVTOK: RefCell<Vec<String>> = RefCell::new(Vec::new());
    pub static KW: RefCell<Vec<(String, P)>> = RefCell::new(Vec::new());
    pub static EXTERN: RefCell<Option<Rc<dyn Fn(&str, &str, &[P], &[(String, P)]) -> R<P>>>> = RefCell::new(None);
    pub static FIRE: RefCell<Option<P>> = RefCell::new(None);
}
#[inline]
fn cvec() -> &'static Vec<P> {
    unsafe { &*CONSTS.0.get() }
}
#[inline]
#[allow(clippy::mut_from_ref)]
fn gvec() -> &'static mut Vec<P> {
    unsafe { &mut *GL.0.get() }
}
pub fn init_tables(consts: Vec<P>, nglobals: usize) {
    unsafe {
        *CONSTS.0.get() = consts;
        *GL.0.get() = vec![P::Unb; nglobals];
    }
}
pub fn initialised() -> bool {
    !gvec().is_empty()
}
#[inline]
pub fn k(n: usize) -> P {
    cvec()[n].clone()
}
#[inline]
pub fn gl(n: usize) -> P {
    gvec()[n].clone()
}
#[inline]
pub fn glr(n: usize) -> &'static P {
    &gvec()[n]
}
pub fn set_gl(n: usize, v: P) {
    gvec()[n] = v;
}
#[inline]
pub fn rd(p: &P) -> R<P> {
    match p {
        P::Unb => err("UnboundLocalError"),
        x => Ok(x.clone()),
    }
}
#[inline]
pub fn chk(p: &P) -> R<&P> {
    match p {
        P::Unb => err("UnboundLocalError"),
        x => Ok(x),
    }
}
pub fn as_i(p: &P) -> R<i64> {
    match p {
        P::Int(x) => Ok(*x),
        P::Bool(b) => Ok(*b as i64),
        _ => err("TypeError: int expected"),
    }
}
pub fn as_s(p: &P) -> R<&str> {
    match p {
        P::Str(x) => Ok(x),
        _ => err("TypeError: str expected"),
    }
}
pub enum It {
    Live(Rc<RefCell<Vec<P>>>, usize),
    Snap(std::vec::IntoIter<P>),
}
impl It {
    #[inline]
    pub fn next(&mut self) -> Option<P> {
        match self {
            It::Live(l, i) => {
                let r = l.borrow().get(*i).cloned();
                *i += 1;
                r
            }
            It::Snap(v) => v.next(),
        }
    }
}
pub fn mkiter(p: &P) -> R<It> {
    Ok(match p {
        P::List(l) => It::Live(l.clone(), 0),
        _ => It::Snap(items(p)?.into_iter()),
    })
}
pub fn first_of(p: &P) -> R<P> {
    let v = items(p)?;
    v.into_iter().next().ok_or(Bail("StopIteration".into()))
}
pub fn dict_merge(d: &P, o: &P) -> R<()> {
    if let (P::Dict(a), P::Dict(b)) = (d, o) {
        let src = b.borrow().e.clone();
        for (kk, v) in src {
            a.borrow_mut().set(kk, v)?;
        }
        return Ok(());
    }
    err("dict merge")
}
pub fn dict_with(base: P, kw: &[(&str, P)]) -> R<P> {
    for (kk, v) in kw {
        setitem(&base, &s(kk), v.clone())?;
    }
    Ok(base)
}
pub fn iadd(a: &P, b: &P) -> R<P> {
    if let P::List(l) = a {
        let v = items(b)?;
        l.borrow_mut().extend(v);
        return Ok(a.clone());
    }
    add(a, b)
}
pub fn rev_slice(p: &P) -> R<P> {
    match p {
        P::List(l) => {
            let mut v = l.borrow().clone();
            v.reverse();
            Ok(list(v))
        }
        P::Tuple(t) => {
            let mut v = (**t).clone();
            v.reverse();
            Ok(tup(v))
        }
        P::Str(x) => Ok(st(x.chars().rev().collect())),
        _ => err("rev_slice"),
    }
}
pub fn rx_cached(pat: &str, flags: u32) -> R<P> {
    if let Some(p) = RXC.with(|c| c.borrow().get(&(pat.to_string(), flags)).cloned()) {
        return Ok(p);
    }
    let p = rtre::compile(pat, flags)?;
    RXC.with(|c| c.borrow_mut().insert((pat.to_string(), flags), p.clone()));
    Ok(p)
}
pub fn rx_compile(pat: &P, flags: u32) -> R<P> {
    rx_cached(as_s(pat)?, flags)
}
pub fn bound(obj: &P, name: &str) -> P {
    let o = obj.clone();
    let n = name.to_string();
    P::Func(Rc::new(move |a: &[P]| meth(&o, &n, a, &[])))
}
pub fn lazyspan(rows: P) -> P {
    let cache: RefCell<Option<Vec<i64>>> = RefCell::new(None);
    let rows2 = rows.clone();
    P::Func(Rc::new(move |a: &[P]| -> R<P> {
        if cache.borrow().is_none() {
            let rs = items(&rows2)?;
            let n = rs.len() as i64;
            let mut set: Vec<i64> = vec![];
            for r2 in rs.iter() {
                for c in items(r2)? {
                    let r = as_i(&getitem_s(&c, "r")?)?;
                    let rsp = as_i(&getitem_s(&c, "rs")?)?;
                    let lo = (r + 1).max(0);
                    let hi = (r + rsp).min(n);
                    let mut x = lo;
                    while x < hi {
                        set.push(x);
                        x += 1;
                    }
                }
            }
            *cache.borrow_mut() = Some(set);
        }
        let ri = as_i(&a[0])?;
        Ok(P::Bool(cache.borrow().as_ref().unwrap().contains(&ri)))
    }))
}
pub fn map_dictget(v: Vec<P>, key: &P, dflt: Option<P>) -> R<Vec<P>> {
    let mut out = Vec::with_capacity(v.len());
    for d in v.iter() {
        match d {
            P::Dict(_) => {
                let r = meth(d, "get", &match &dflt { Some(x) => vec![key.clone(), x.clone()], None => vec![key.clone()] }, &[])?;
                out.push(r);
            }
            _ => return err("map dict.get on non-dict"),
        }
    }
    Ok(out)
}
pub fn env_get(name: &str, d: P) -> R<P> {
    match std::env::var_os(name) {
        Some(v) => match v.into_string() {
            Ok(x) => Ok(st(x)),
            Err(_) => err("non-utf8 env"),
        },
        None => Ok(d),
    }
}
pub fn py_fire() -> P {
    FIRE.with(|f| f.borrow().clone().unwrap_or(P::None))
}
pub fn bi_len() -> P {
    P::Func(Rc::new(|a: &[P]| Ok(P::Int(len(&a[0])?))))
}
pub fn bi_abs() -> P {
    P::Func(Rc::new(|a: &[P]| b_abs(&a[0])))
}
pub fn extern_fn(module: &str, name: &str) -> P {
    let m = module.to_string();
    let n = name.to_string();
    P::Func(Rc::new(move |a: &[P]| {
        let kw: Vec<(String, P)> = KW.with(|k| std::mem::take(&mut *k.borrow_mut()));
        let f = EXTERN.with(|e| e.borrow().clone()).ok_or(Bail("no extern".into()))?;
        f(&m, &n, a, &kw)
    }))
}
pub fn extern_call(name: &str, a: &[P]) -> R<P> {
    err(&format!("extern {}", name))
}
pub fn callkw(f: &P, a: &[P], kw: &[(&str, P)]) -> R<P> {
    KW.with(|k| *k.borrow_mut() = kw.iter().map(|(n, v)| (n.to_string(), v.clone())).collect());
    call(f, a)
}
pub fn may_have_char(x: &P, ch: &P) -> R<bool> {
    let c = as_s(ch)?;
    if c.chars().any(|d| d == '"' || d == '\\' || (d as u32) < 0x20) {
        return Ok(true);
    }
    fn walk(x: &P, c: &str) -> R<bool> {
        Ok(match x {
            P::Str(t) => t.contains(c),
            P::List(l) => {
                for e in l.borrow().iter() {
                    if walk(e, c)? {
                        return Ok(true);
                    }
                }
                false
            }
            P::Tuple(l) => {
                for e in l.iter() {
                    if walk(e, c)? {
                        return Ok(true);
                    }
                }
                false
            }
            P::Dict(d) => {
                for (kk, v) in d.borrow().e.iter() {
                    if walk(kk, c)? || walk(v, c)? {
                        return Ok(true);
                    }
                }
                false
            }
            P::Set(_) | P::Py(_) | P::Func(_) | P::Match(_) | P::Rx(_) => return Ok(true),
            _ => false,
        })
    }
    walk(x, c)
}
pub fn hconv(cfg: &P, name: &str) -> R<bool> {
    if truthy(cfg) {
        if let P::Dict(d) = cfg {
            let mut buf = String::with_capacity(3 + name.len());
            buf.push_str("hc_");
            buf.push_str(name);
            let mut dd = d.borrow_mut();
            if let Some(i) = dd.find_s(&buf) {
                let v = dd.e[i].1.clone();
                if !is_none(&v) {
                    return Ok(truthy(&v));
                }
            }
        } else {
            let v = meth(cfg, "get", &[st(format!("hc_{}", name))], &[])?;
            if !is_none(&v) {
                return Ok(truthy(&v));
            }
        }
    }
    let hc = glr(super::gen::G_HCONV);
    let mut v = truthy(&m_get_s(hc, name, Some(P::Bool(false)))?);
    let rf = glr(super::gen::G__RFMT);
    let fk = if truthy(rf) { getitem(rf, &P::Int(-1))? } else { getitem(glr(super::gen::G__FMT), &P::Int(0))? };
    if v {
        let off = meth(glr(super::gen::G_HCONV_FMT_OFF), "get", &[fk, tup(vec![])], &[])?;
        if contains(&off, &s(name))? {
            v = false;
        }
    }
    ENVTOK.with(|e| {
        let e = e.borrow();
        if e.len() == 1 && e[0].is_empty() {
            return;
        }
        for tok in e.iter() {
            if *tok == format!("-{}", name) || tok == "-all" {
                v = false;
            } else if *tok == format!("+{}", name) || tok == "+all" {
                v = true;
            }
        }
    });
    Ok(v)
}

pub fn uname_arrow(c: &P) -> R<P> {
    let t = as_s(c)?;
    let mut it = t.chars();
    match (it.next(), it.next()) {
        (Some(ch), None) => Ok(if arrow_name(ch) { s("ARROW") } else { s("") }),
        _ => err("unicodedata.name arg"),
    }
}
pub fn b_int16(p: &P) -> R<P> {
    match p {
        P::Str(x) => match crate::util::py_int16(x)? {
            Some(n) => Ok(P::Int(n)),
            None => err("ValueError: int(,16)"),
        },
        _ => err("int base needs str"),
    }
}

#[inline]
pub fn cget(c: &Rc<RefCell<P>>) -> R<P> {
    let r = c.borrow().clone();
    match r {
        P::Unb => err("UnboundLocalError"),
        x => Ok(x),
    }
}
#[inline]
pub fn cset(c: &Rc<RefCell<P>>, v: P) {
    let old = std::mem::replace(&mut *c.borrow_mut(), v);
    drop(old);
}

fn trep(p: &P) -> String {
    match p {
        P::None => "N".into(),
        P::Bool(b) => (if *b { "T" } else { "F" }).into(),
        P::Int(i) => format!("i{}", if i.abs() > 1_000_000_000_000 { 0 } else { *i }),
        P::Float(f) => format!("f{}", f.to_bits()),
        P::Str(x) => format!("s{}:{}", clen(x), x.chars().take(12).collect::<String>().replace(['\n', ';', '(', ')'], "_")),
        P::List(l) => format!("L{}#{:x}", l.borrow().len(), dig(p)),
        P::Tuple(t) => format!("U{}#{:x}", t.len(), dig(p)),
        P::Dict(d) => format!("D{}#{:x}", d.borrow().e.len(), dig(p)),
        P::Set(d) => format!("S{}", d.borrow().e.len()),
        _ => "O".into(),
    }
}
pub fn trace_enter(name: &str, a: &[&P]) {
    eprintln!("TR {}({})", name, a.iter().map(|x| trep(x)).collect::<Vec<_>>().join(";"));
}

fn dig(p: &P) -> u64 {
    let mut h: u64 = 0xcbf29ce484222325;
    fn mix(h: &mut u64, b: &[u8]) {
        for x in b {
            *h ^= *x as u64;
            *h = h.wrapping_mul(0x100000001b3);
        }
    }
    fn w(h: &mut u64, p: &P, d: u32) {
        if d > 40 {
            return;
        }
        match p {
            P::None => mix(h, b"N"),
            P::Bool(b) => mix(h, if *b { b"T" } else { b"F" }),
            P::Int(i) => {
                if i.abs() > 1_000_000_000_000 {
                    mix(h, b"I")
                } else {
                    mix(h, b"i");
                    mix(h, &i.to_le_bytes())
                }
            }
            P::Float(f) => {
                mix(h, b"f");
                mix(h, &f.to_bits().to_le_bytes())
            }
            P::Str(s) => {
                mix(h, b"s");
                mix(h, &(s.len() as u64).to_le_bytes());
                mix(h, s.as_bytes())
            }
            P::List(l) => {
                mix(h, b"[");
                for x in l.borrow().iter() {
                    w(h, x, d + 1)
                }
                mix(h, b"]")
            }
            P::Tuple(t) => {
                mix(h, b"(");
                for x in t.iter() {
                    w(h, x, d + 1)
                }
                mix(h, b")")
            }
            P::Dict(dd) => {
                mix(h, b"{");
                for (k, v) in dd.borrow().e.iter() {
                    w(h, k, d + 1);
                    w(h, v, d + 1)
                }
                mix(h, b"}")
            }
            _ => mix(h, b"O"),
        }
    }
    w(&mut h, p, 0);
    h
}

thread_local! {
    pub static PROF: RefCell<(Vec<[u64; 3]>, Vec<(usize, std::time::Instant, u64)>)> = RefCell::new((Vec::new(), Vec::new()));
}
pub struct PG;
pub fn prof_enter(i: usize) -> PG {
    PROF.with(|p| p.borrow_mut().1.push((i, std::time::Instant::now(), 0)));
    PG
}
impl Drop for PG {
    fn drop(&mut self) {
        PROF.with(|p| {
            let mut p = p.borrow_mut();
            if let Some((i, t, child)) = p.1.pop() {
                let el = t.elapsed().as_nanos() as u64;
                if p.0.len() <= i {
                    p.0.resize(i + 1, [0, 0, 0]);
                }
                p.0[i][0] += el;
                p.0[i][1] += el.saturating_sub(child);
                p.0[i][2] += 1;
                if let Some(top) = p.1.last_mut() {
                    top.2 += el;
                }
            }
        });
    }
}

pub static CUR: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
pub static SAMPLES: [std::sync::atomic::AtomicU64; 16] = [const { std::sync::atomic::AtomicU64::new(0) }; 16];
pub struct Tag(usize);
#[inline]
pub fn tag(n: usize) -> Tag {
    Tag(CUR.swap(n, std::sync::atomic::Ordering::Relaxed))
}
impl Drop for Tag {
    #[inline]
    fn drop(&mut self) {
        CUR.store(self.0, std::sync::atomic::Ordering::Relaxed);
    }
}
pub fn start_sampler() {
    std::thread::spawn(|| loop {
        std::thread::sleep(std::time::Duration::from_micros(200));
        let c = CUR.load(std::sync::atomic::Ordering::Relaxed);
        SAMPLES[c.min(15)].fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    });
}

pub fn dict_entries(d: &P) -> R<Vec<(P, P)>> {
    match d {
        P::Dict(x) => Ok(x.borrow().e.clone()),
        _ => err("items() on non-dict"),
    }
}

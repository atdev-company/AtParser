#![allow(clippy::all)]
// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
#![allow(dead_code)]
pub mod a;
pub mod b;
pub mod bodystyle;
pub mod c;
pub mod py;
pub mod sm;

use crate::htpats;
pub use crate::rxe::{grp, Caps, Rx};
pub use crate::util::{is_space, strip};
pub use crate::val::*;
#[derive(Default, Clone, Copy)]
pub struct Fx(u64);
impl std::hash::Hasher for Fx {
    #[inline]
    fn finish(&self) -> u64 {
        self.0
    }
    #[inline]
    fn write(&mut self, b: &[u8]) {
        let mut h = self.0;
        let mut it = b.chunks_exact(8);
        for c in &mut it {
            h = (h.rotate_left(5) ^ u64::from_le_bytes([c[0], c[1], c[2], c[3], c[4], c[5], c[6], c[7]])).wrapping_mul(0x517cc1b727220a95);
        }
        let r = it.remainder();
        if !r.is_empty() {
            let mut v = 0u64;
            for (i, x) in r.iter().enumerate() {
                v |= (*x as u64) << (8 * i);
            }
            h = (h.rotate_left(5) ^ v).wrapping_mul(0x517cc1b727220a95);
        }
        self.0 = h;
    }
    #[inline]
    fn write_u32(&mut self, i: u32) {
        self.0 = (self.0.rotate_left(5) ^ i as u64).wrapping_mul(0x517cc1b727220a95);
    }
    #[inline]
    fn write_u64(&mut self, i: u64) {
        self.0 = (self.0.rotate_left(5) ^ i).wrapping_mul(0x517cc1b727220a95);
    }
    #[inline]
    fn write_usize(&mut self, i: usize) {
        self.write_u64(i as u64)
    }
    #[inline]
    fn write_i64(&mut self, i: i64) {
        self.write_u64(i as u64)
    }
}
pub type HashMap<K, V> = std::collections::HashMap<K, V, std::hash::BuildHasherDefault<Fx>>;
pub use std::rc::Rc;
pub use std::sync::OnceLock;

macro_rules! rx_table {
    ($fname:ident, $tab:ident, $n:expr) => {
        pub fn $fname(i: u32) -> &'static Rx {
            static C: [OnceLock<Rx>; $n] = [const { OnceLock::new() }; $n];
            let slot = &C[i as usize];
            slot.get_or_init(|| {
                let (_, p, f) = htpats::$tab.iter().find(|x| x.0 == i).expect("pattern");
                Rx::new(p, *f)
            })
        }
    };
}
rx_table!(ht, HT, 128);
rx_table!(dx, DX, 32);
rx_table!(ld, LD, 8);
rx_table!(st, ST, 170);

pub fn rxs(p: &'static str, f: u32) -> Rx {
    Rx::new(p, f)
}

pub struct Ctx<'a> {
    pub hc: Box<dyn FnMut(bool, &str) -> bool + 'a>,
    hc_cache: [HashMap<String, bool>; 2],
    pub fmt_global: Option<String>,
    pub container: HashMap<usize, usize>,
    pub seq: Vec<V>,
    pub seqpos: HashMap<usize, usize>,
    pub puanum: bool,
    pub hwpfam: bool,
    pub att_bare: bool,
    pub flags_set: bool,
    pub lazy_rows: Option<Box<dyn FnMut(&V) -> Option<V> + 'a>>,
    pub fires: Option<Vec<(String, String)>>,
    pub keep: Vec<V>,
    nk_cache: std::cell::RefCell<HashMap<(String, bool), NKey>>,
    norm_cache: std::cell::RefCell<HashMap<String, String>>,
}
impl<'a> Ctx<'a> {
    pub fn new(hc: Box<dyn FnMut(bool, &str) -> bool + 'a>, fmt_global: Option<String>) -> Ctx<'a> {
        Ctx { hc, hc_cache: [HashMap::default(), HashMap::default()], fmt_global, container: HashMap::default(), seq: vec![], seqpos: HashMap::default(), puanum: false, hwpfam: false, att_bare: false, flags_set: false, lazy_rows: None, fires: None, keep: vec![], nk_cache: std::cell::RefCell::new(HashMap::default()), norm_cache: std::cell::RefCell::new(HashMap::default()) }
    }
    pub fn h(&mut self, name: &str) -> bool {
        if let Some(v) = self.hc_cache[0].get(name) {
            return *v;
        }
        let v = (self.hc)(true, name);
        self.hc_cache[0].insert(name.to_string(), v);
        v
    }
    pub fn h0(&mut self, name: &str) -> bool {
        if let Some(v) = self.hc_cache[1].get(name) {
            return *v;
        }
        let v = (self.hc)(false, name);
        self.hc_cache[1].insert(name.to_string(), v);
        v
    }
    #[inline]
    pub fn fire(&mut self, rule: &str, text: &str) {
        if let Some(f) = self.fires.as_mut() {
            f.push((rule.to_string(), text.chars().take(160).collect()));
        }
    }
    pub fn cont(&self, b: &V) -> Option<usize> {
        self.container.get(&id(b)).copied()
    }
}

#[inline]
pub fn id(v: &V) -> usize {
    match v {
        V::Dict(d) => Rc::as_ptr(d) as *const u8 as usize,
        V::List(l) => Rc::as_ptr(l) as *const u8 as usize,
        V::Tuple(t) => Rc::as_ptr(t) as *const u8 as usize,
        _ => 0,
    }
}
pub fn getv(b: &V, k: &str) -> V {
    b.get(k).unwrap_or(V::None)
}
pub fn isnone(b: &V, k: &str) -> bool {
    matches!(b.get(k), None | Some(V::None))
}
pub fn tr(b: &V, k: &str) -> bool {
    b.get(k).map_or(false, |v| v.truthy())
}
pub fn sget(b: &V, k: &str) -> Rc<str> {
    match b.get(k) {
        Some(V::Str(s)) => s,
        _ => Rc::from(""),
    }
}
pub fn tx(b: &V) -> Rc<str> {
    sget(b, "text")
}
pub fn dict_or_empty(v: V) -> V {
    match v {
        V::Dict(_) => v,
        _ => dict(vec![]),
    }
}
pub fn dd(b: &V, k: &str) -> V {
    match b.get(k) {
        Some(V::Dict(d)) => V::Dict(d),
        _ => dict(vec![]),
    }
}
pub fn style(b: &V) -> V {
    dd(b, "style")
}
pub fn fnum(v: &V) -> Option<f64> {
    match v {
        V::Int(i) => Some(*i as f64),
        V::Float(f) => Some(*f),
        V::Bool(b) => Some(if *b { 1.0 } else { 0.0 }),
        _ => None,
    }
}
pub fn size(st: &V) -> f64 {
    match st.get("size") {
        Some(v) => fnum(&v).unwrap_or(0.0),
        None => 0.0,
    }
}
pub fn size_d0(st: &V) -> f64 {
    match st.get("size") {
        Some(V::None) => panic!("size None"),
        Some(v) => fnum(&v).unwrap_or_else(|| panic!("size type")),
        None => 0.0,
    }
}
pub fn bold(st: &V) -> bool {
    tr(st, "bold")
}
pub fn is_head(b: &V) -> bool {
    matches!(b.get("role"), Some(V::Str(ref s)) if &**s == "heading") && tr(b, "level")
}
pub fn lvl(b: &V) -> i64 {
    match b.get("level") {
        Some(V::Int(i)) => i,
        Some(V::Bool(x)) => x as i64,
        _ => panic!("level"),
    }
}
pub fn role(b: &V) -> Rc<str> {
    match b.get("role") {
        None => Rc::from("paragraph"),
        Some(V::Str(s)) => s,
        _ => Rc::from("\u{0}none"),
    }
}
pub fn bt(b: &V) -> Rc<str> {
    match b.get("t") {
        Some(V::Str(s)) => s,
        _ => panic!("t"),
    }
}
pub fn is_p(b: &V) -> bool {
    matches!(b.get("t"), Some(V::Str(ref s)) if &**s == "p")
}
pub fn t_is(b: &V, k: &str) -> bool {
    matches!(b.get("t"), Some(V::Str(ref s)) if &**s == k)
}
pub fn nsp(t: &str) -> String {
    let mut o = String::with_capacity(t.len());
    for w in t.split(is_space).filter(|x| !x.is_empty()) {
        if !o.is_empty() {
            o.push(' ');
        }
        o.push_str(w);
    }
    o
}
pub fn nwords(t: &str) -> usize {
    t.split(is_space).filter(|x| !x.is_empty()).count()
}
pub fn clen(t: &str) -> usize {
    t.chars().count()
}
pub fn s(x: &str) -> V {
    V::Str(Rc::from(x))
}
pub fn vi(i: i64) -> V {
    V::Int(i)
}
pub fn r1(x: f64) -> i64 {
    if crate::util::half_point(x) { return (x * 10.0) as i64; }
    let t = format!("{:.1}", x);
    let t = t.replace('.', "");
    t.parse::<i64>().unwrap_or(0)
}
pub fn veq(a: &V, b: &V) -> bool {
    match (a, b) {
        (V::None, V::None) => true,
        (V::Str(x), V::Str(y)) => x == y,
        (V::List(x), V::List(y)) => {
            Rc::ptr_eq(x, y) || {
                let (x, y) = (x.borrow(), y.borrow());
                x.len() == y.len() && x.iter().zip(y.iter()).all(|(p, q)| veq(p, q))
            }
        }
        (V::Dict(x), V::Dict(y)) => {
            Rc::ptr_eq(x, y) || {
                let (x, y) = (x.borrow(), y.borrow());
                x.len() == y.len() && x.iter().all(|(k, v)| y.iter().find(|e| e.0 == *k).map_or(false, |e| veq(v, &e.1)))
            }
        }
        (V::Tuple(x), V::Tuple(y)) => Rc::ptr_eq(x, y) || (x.len() == y.len() && x.iter().zip(y.iter()).all(|(p, q)| veq(p, q))),
        (V::Py(x), V::Py(y)) => Rc::ptr_eq(x, y) || pyo3::Python::attach(|py| pyo3::types::PyAnyMethods::eq(x.bind(py), y.bind(py)).unwrap_or(false)),
        (V::Py(_), _) | (_, V::Py(_)) => false,
        _ => match (fnum_eq(a), fnum_eq(b)) {
            (Some(x), Some(y)) => x == y,
            _ => false,
        },
    }
}
fn fnum_eq(v: &V) -> Option<f64> {
    match v {
        V::Int(i) => Some(*i as f64),
        V::Float(f) => Some(*f),
        V::Bool(b) => Some(*b as i64 as f64),
        _ => None,
    }
}
pub fn contains(lst: &[V], x: &V) -> bool {
    lst.iter().any(|y| id(y) == id(x) && id(x) != 0 || veq(y, x))
}
pub fn index_eq(lst: &[V], x: &V) -> usize {
    lst.iter().position(|y| (id(y) == id(x) && id(x) != 0) || veq(y, x)).expect("index")
}
pub fn same(a: &V, b: &V) -> bool {
    id(a) != 0 && id(a) == id(b)
}
pub fn lst(v: &V) -> Vec<V> {
    match v {
        V::List(l) => l.borrow().clone(),
        _ => vec![],
    }
}
pub fn kids(b: &V) -> Vec<V> {
    match b.get("kids") {
        Some(V::List(l)) => l.borrow().clone(),
        _ => vec![],
    }
}
pub fn lget(v: &V, k: &str) -> V {
    getv(v, k)
}
pub fn pinfo_get(b: &V, k: &str) -> V {
    getv(&dd(b, "pinfo"), k)
}
#[derive(Default)]
pub struct Cnt<K: PartialEq + Clone> {
    pub v: Vec<(K, i64)>,
}
impl<K: PartialEq + Clone> Cnt<K> {
    pub fn new() -> Self {
        Cnt { v: vec![] }
    }
    pub fn add(&mut self, k: K, n: i64) {
        if let Some(e) = self.v.iter_mut().find(|e| e.0 == k) {
            e.1 += n
        } else {
            self.v.push((k, n))
        }
    }
    pub fn get(&self, k: &K) -> i64 {
        self.v.iter().find(|e| e.0 == *k).map_or(0, |e| e.1)
    }
    pub fn most_common1(&self) -> Option<(K, i64)> {
        let mut best: Option<&(K, i64)> = None;
        for e in &self.v {
            if best.map_or(true, |b| e.1 > b.1) {
                best = Some(e)
            }
        }
        best.cloned()
    }
    pub fn total(&self) -> i64 {
        self.v.iter().map(|e| e.1).sum()
    }
    pub fn len(&self) -> usize {
        self.v.len()
    }
}

pub fn set(c: &mut Ctx, b: &V, lv: i64, rule: &str) {
    if lv != 0 && tr(b, "_parenp") {
        return;
    }
    let before = if is_head(b) { lvl(b) } else { 0 };
    if lv == before {
        return;
    }
    if lv != 0 {
        b.set("role", s("heading"));
        b.set("level", vi(lv));
    } else {
        b.set("role", s("paragraph"));
        b.pop("level");
    }
    let t = tx(b);
    c.fire(rule, &t);
}
pub fn set_head(b: &V, lv: i64) {
    b.set("role", s("heading"));
    b.set("level", vi(lv));
}
pub fn to_para(b: &V) {
    b.set("role", s("paragraph"));
    b.pop("level");
}

static FAM: &[(&str, &str)] = &[
    ("제N편", r"^제\s*(\d+)\s*편"), ("제N장", r"^제\s*(\d+)\s*장"), ("제N절", r"^제\s*(\d+)\s*절"),
    ("제N관", r"^제\s*(\d+)\s*관"), ("제N조", r"^제\s*(\d+)\s*조"),
    ("N.N.N", r"^(\d+)\.(\d+)\.(\d+)\.?\s"), ("N.N", r"^(\d+)\.(\d+)\.?\s"), ("N.", r"^(\d+)\.\s"),
    ("(N)", r"^\((\d+)\)"), ("N)", r"^(\d+)\)\s"), ("가.", r"^([가-하])\.\s"), ("(가)", r"^\(([가-하])\)"),
    ("A.", r"^([A-Z])\.\s"), ("R.", r"^([ⅠⅡⅢⅣⅤⅥⅦⅧⅨⅩ]+|[IVX]+)\s*\."), ("①", r"^([①-⑳])"),
    ("부표N", r"^(?:부표|별표|별첨|부록|Appendix|Annex)\s*(\d+)"),
];
static FAM_HWP: &[(&str, &str)] = &[("가)", r"^([가-하])\)\s"), ("⑴", r"^([⑴-⒇])"), ("㉮", r"^([㉮-㉻])")];
fn fam_rx() -> &'static Vec<(&'static str, Rx)> {
    static C: OnceLock<Vec<(&'static str, Rx)>> = OnceLock::new();
    C.get_or_init(|| FAM.iter().chain(FAM_HWP.iter()).map(|(k, p)| (*k, Rx::new(p, 0))).collect())
}
pub const HANGUL: &str = "가나다라마바사아자차카타파하";
fn roman(g: &str) -> Option<i64> {
    Some(match g {
        "Ⅰ" | "I" => 1,
        "Ⅱ" | "II" => 2,
        "Ⅲ" | "III" => 3,
        "Ⅳ" | "IV" => 4,
        "Ⅴ" | "V" => 5,
        "Ⅵ" | "VI" => 6,
        "Ⅶ" | "VII" => 7,
        "Ⅷ" | "VIII" => 8,
        "Ⅸ" | "IX" => 9,
        "Ⅹ" | "X" => 10,
        _ => return None,
    })
}
pub type NKey = (Option<&'static str>, Vec<i64>);
pub fn num_key(c: &Ctx, text: &str, pua: bool) -> NKey {
    let key = (text.to_string(), pua && c.puanum);
    if let Some(v) = c.nk_cache.borrow().get(&key) {
        return v.clone();
    }
    let r = num_key_raw(c, text, pua);
    c.nk_cache.borrow_mut().insert(key, r.clone());
    r
}
fn num_key_raw(c: &Ctx, text: &str, pua: bool) -> NKey {
    let sx = nsp(text);
    if pua && c.puanum {
        if let Some(f) = sx.chars().next() {
            if ('\u{F02B1}'..='\u{F02BF}').contains(&f) {
                return (Some("①"), vec![f as i64 - 0xF02B0]);
            }
        }
    }
    let nfam = if c.hwpfam { FAM.len() + FAM_HWP.len() } else { FAM.len() };
    for (k, rx) in fam_rx().iter().take(nfam) {
        let m = match rx.match_(&sx) {
            Some(m) => m,
            None => continue,
        };
        let mut nums = vec![];
        for gi in 1..m.len() {
            let g = match grp(&m, &sx, gi) {
                Some(g) => g,
                None => continue,
            };
            let chs: Vec<char> = g.chars().collect();
            let one = chs.len() == 1;
            if one && ('\u{2474}'..='\u{2487}').contains(&chs[0]) {
                nums.push(chs[0] as i64 - 0x2474 + 1);
            } else if one && ('\u{326e}'..='\u{327b}').contains(&chs[0]) {
                nums.push(chs[0] as i64 - 0x326e + 1);
            } else if one && ('①'..='⑳').contains(&chs[0]) {
                nums.push(chs[0] as i64 - '①' as i64 + 1);
            } else if !g.is_empty() && chs.iter().all(|&ch| crate::infer::decimal(ch).is_some()) {
                let mut v: i64 = 0;
                for &ch in &chs {
                    v = v * 10 + crate::infer::decimal(ch).unwrap() as i64;
                }
                nums.push(v);
            } else if let Some(r) = roman(g) {
                nums.push(r);
            } else if one && HANGUL.contains(chs[0]) {
                nums.push(HANGUL.chars().position(|x| x == chs[0]).unwrap() as i64 + 1);
            } else if one && crate::infer::is_alpha(chs[0]) {
                let u = chs[0].to_uppercase().next().unwrap();
                nums.push(u as i64 - 64);
            }
        }
        return (Some(k), nums);
    }
    (None, vec![])
}
pub fn nk(c: &Ctx, b: &V) -> NKey {
    num_key(c, &tx(b), false)
}
pub fn nk0(c: &Ctx, b: &V) -> Option<&'static str> {
    nk(c, b).0
}

pub fn flat(c: &mut Ctx, blocks: &V) -> Vec<V> {
    c.container.clear();
    c.keep.clear();
    let mut out = vec![];
    flat_in(c, blocks, &mut out, 0);
    out
}
fn flat_in(c: &mut Ctx, blocks: &V, out: &mut Vec<V>, boxid: usize) {
    for b in lst(blocks) {
        if t_is(&b, "box") {
            c.keep.push(b.clone());
            let k = getv(&b, "kids");
            let k = if let V::List(_) = k { k } else { list(vec![]) };
            flat_in(c, &k, out, id(&b));
        } else if t_is(&b, "p") {
            c.keep.push(b.clone());
            c.container.insert(id(&b), boxid);
            out.push(b);
        }
    }
}
fn seqflat(c: &mut Ctx, blocks: &V) {
    for b in lst(blocks) {
        if t_is(&b, "box") {
            let k = getv(&b, "kids");
            let k = if let V::List(_) = k { k } else { list(vec![]) };
            seqflat(c, &k);
        } else {
            c.seqpos.insert(id(&b), c.seq.len());
            c.seq.push(b);
        }
    }
}
pub fn norm(t: &str) -> String {
    let a = ht(3).sub("", t);
    let a = ht(4).sub("", &a);
    ht(5).sub("", &a).to_lowercase()
}
pub fn normc(c: &Ctx, t: &str) -> String {
    if let Some(v) = c.norm_cache.borrow().get(t) {
        return v.clone();
    }
    let r = norm(t);
    c.norm_cache.borrow_mut().insert(t.to_string(), r.clone());
    r
}
pub fn src(b: &V) -> Option<Rc<str>> {
    match dd(b, "hinfo").get("src") {
        Some(V::Str(s)) => Some(s),
        _ => None,
    }
}
pub fn src_is(b: &V, x: &str) -> bool {
    src(b).map_or(false, |s| &*s == x)
}
pub fn src_in(b: &V, xs: &[&str]) -> bool {
    src(b).map_or(false, |s| xs.contains(&&*s))
}
pub fn heads_of(paras: &[V]) -> Vec<V> {
    paras.iter().filter(|b| is_head(b)).cloned().collect()
}
pub const FLOW_FMTS: &[&str] = &["docx", "doc", "odt", "rtf", "hwp", "hwpx"];

pub struct Cfg {
    pub d: V,
}
impl Cfg {
    pub fn fmt(&self) -> Option<Rc<str>> {
        match self.d.get("_fmt") {
            Some(V::Str(s)) => Some(s),
            _ => None,
        }
    }
    pub fn fmt_is(&self, x: &str) -> bool {
        self.fmt().map_or(false, |s| &*s == x)
    }
    pub fn fmt_in(&self, xs: &[&str]) -> bool {
        self.fmt().map_or(false, |s| xs.contains(&&*s))
    }
    pub fn slides(&self) -> bool {
        tr(&self.d, "slides")
    }
    pub fn non_flow(&self) -> bool {
        match self.fmt() {
            Some(s) => !s.is_empty() && !FLOW_FMTS.contains(&&*s),
            None => false,
        }
    }
}
pub fn caps_s<'a>(m: &Caps, t: &'a str, i: usize) -> Option<&'a str> {
    grp(m, t, i)
}

pub fn is_digit_py(c: char) -> bool {
    if c.is_ascii() {
        return c.is_ascii_digit();
    }
    let t = crate::htuni::ISDIGIT;
    let u = c as u32;
    t.binary_search_by(|&(lo, hi)| if u < lo { std::cmp::Ordering::Greater } else if u > hi { std::cmp::Ordering::Less } else { std::cmp::Ordering::Equal }).is_ok()
}

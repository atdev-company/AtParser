// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use super::f5c_base::lim;
use super::api::*;
use super::ir::*;
use super::rx::{self, Rx};
use super::rxdata::{headtree as H, structure as S};
use super::sym::*;
use super::F;
use crate::structure::re::{Mode, Regex};
use crate::util::{is_space, strip, Bail, R};
use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

pub fn hrx(i: usize) -> Rx {
    Rx(H::PATS, i)
}
pub fn srx(i: usize) -> Rx {
    Rx(S::PATS, i)
}

#[derive(Clone, Copy)]
pub struct Ks {
    pub parenp: Sym,
    pub toc_line: Sym,
    pub inh_outline: Sym,
    pub lt: Sym,
    pub nomerge: Sym,
    pub grp: Sym,
    pub t2p: Sym,
    pub front2: Sym,
    pub formtitle: Sym,
    pub tspeer: Sym,
    pub plain_line: Sym,
    pub lp: Sym,
    pub msent: Sym,
    pub tocref: Sym,
    pub sheet_name: Sym,
    pub inh: Sym,
    pub all_blocks: Sym,
    pub blocks: Sym,
    pub fmt: Sym,
    pub slides: Sym,
    pub toc: Sym,
    pub toc_demote: Sym,
    pub small_heads: Sym,
    pub fhdr: Sym,
    pub underline: Sym,
    pub slide_title: Sym,
    pub merged_lines: Sym,
}
thread_local! {
    static KS: Ks = Ks {
        parenp: sym("_parenp"), toc_line: TOC_LINE, inh_outline: sym("inh_outline"), lt: sym("_lt"), nomerge: sym("_nomerge"), grp: sym("_grp"),
        t2p: sym("_t2p"), front2: sym("_front2"), formtitle: sym("_formtitle"), tspeer: sym("_tspeer"), plain_line: sym("plain_line"),
        lp: sym("_lp"), msent: sym("_msent"), tocref: sym("_tocref"), sheet_name: sym("sheet_name"), inh: sym("inh"),
        all_blocks: sym("_all_blocks"), blocks: sym("_blocks"), fmt: sym("_fmt"), slides: sym("slides"), toc: sym("toc"),
        toc_demote: sym("toc_demote"), small_heads: sym("small_heads"), fhdr: sym("fhdr"), underline: sym("underline"),
        slide_title: sym("slide_title"), merged_lines: sym("merged_lines"),
    };
}
pub fn ks() -> Ks {
    KS.with(|k| *k)
}

#[derive(Default)]
pub struct Ht {
    pub container: HashMap<NId, u32>,
    pub corder: Vec<NId>,
    pub seq: Vec<NId>,
    pub seqpos: HashMap<NId, usize>,
    pub hwpfam: bool,
    pub puanum: bool,
    pub att_bare: bool,
}
pub const TOP: u32 = u32::MAX;
thread_local! {
    static HT: RefCell<Ht> = RefCell::new(Ht::default());
}
pub fn with_ht<T>(f: impl FnOnce(&mut Ht) -> T) -> T {
    HT.with(|h| f(&mut h.borrow_mut()))
}
pub fn container_of(b: NId) -> Option<u32> {
    HT.with(|h| h.borrow().container.get(&b).copied())
}

#[derive(Clone, Copy)]
pub struct Cfg(pub Option<NId>);
impl Cfg {
    pub fn get<'a>(&self, ir: &'a Ir, k: Sym) -> Option<&'a Val> {
        self.0.and_then(|n| ir.get(n, k))
    }
    pub fn truthy(&self, ir: &Ir, k: Sym) -> bool {
        self.0.map_or(false, |n| ir.gtruthy(n, k))
    }
    pub fn slides(&self, ir: &Ir) -> bool {
        self.truthy(ir, ks().slides)
    }
    pub fn fmt(&self, ir: &Ir) -> R<Option<Rc<str>>> {
        match self.get(ir, ks().fmt) {
            None | Some(Val::None) => Ok(None),
            Some(Val::Str(s)) => Ok(Some(s.clone())),
            _ => bail("cfg _fmt type"),
        }
    }
    pub fn fmt_is(&self, ir: &Ir, s: &str) -> R<bool> {
        Ok(self.fmt(ir)?.as_deref() == Some(s))
    }
    pub fn fmt_in(&self, ir: &Ir, ss: &[&str]) -> R<bool> {
        Ok(match self.fmt(ir)? {
            Some(f) => ss.contains(&&*f),
            None => false,
        })
    }
    pub fn slides_or_nonflow(&self, ir: &Ir) -> R<bool> {
        if self.slides(ir) {
            return Ok(true);
        }
        Ok(match self.fmt(ir)? {
            Some(f) => !f.is_empty() && !FLOW_FMTS.contains(&&*f),
            None => false,
        })
    }
}
pub const FLOW_FMTS: [&str; 6] = ["docx", "doc", "odt", "rtf", "hwp", "hwpx"];

pub fn is_head(ir: &Ir, n: NId) -> bool {
    matches!(ir.get(n, ROLE), Some(Val::Str(s)) if &**s == "heading") && ir.gtruthy(n, LEVEL)
}
pub fn lvl(ir: &Ir, n: NId) -> R<i64> {
    ir.req_int(n, LEVEL)
}
pub fn txt(ir: &Ir, n: NId) -> R<&str> {
    ir.str_or(n, TEXT, "")
}
pub fn txt_or(ir: &Ir, n: NId) -> R<&str> {
    match ir.get(n, TEXT) {
        None | Some(Val::None) => Ok(""),
        Some(Val::Str(s)) => Ok(s),
        _ => bail("text type"),
    }
}
pub fn sub_of(ir: &Ir, n: NId, k: Sym) -> R<Option<NId>> {
    match ir.get(n, k) {
        None | Some(Val::None) => Ok(None),
        Some(Val::Node(x)) => Ok(Some(*x)),
        Some(v) => {
            if ir.truthy(v) {
                bail("dict expected")
            } else {
                Ok(None)
            }
        }
    }
}
pub fn sget<'a>(ir: &'a Ir, n: NId, k: Sym, key: Sym) -> R<Option<&'a Val>> {
    Ok(match sub_of(ir, n, k)? {
        None => None,
        Some(s) => ir.get(s, key),
    })
}
pub fn sget_strict<'a>(ir: &'a Ir, n: NId, k: Sym, key: Sym) -> R<Option<&'a Val>> {
    match ir.get(n, k) {
        None => Ok(None),
        Some(Val::Node(x)) => Ok(ir.get(*x, key)),
        _ => bail("style strict"),
    }
}
pub fn num_or0(ir: &Ir, v: Option<&Val>) -> R<f64> {
    match v {
        None | Some(Val::None) => Ok(0.0),
        Some(x @ (Val::Int(_) | Val::Float(_))) => {
            if ir.truthy(x) {
                numf(x)
            } else {
                Ok(0.0)
            }
        }
        _ => bail("num_or0"),
    }
}
pub fn size_or0(ir: &Ir, n: NId) -> R<f64> {
    num_or0(ir, sget(ir, n, STYLE, SIZE)?)
}
pub fn size_truthy(ir: &Ir, n: NId) -> R<Option<f64>> {
    match sget(ir, n, STYLE, SIZE)? {
        Some(v) if ir.truthy(v) => Ok(Some(numf(v)?)),
        _ => Ok(None),
    }
}
pub fn bold(ir: &Ir, n: NId) -> R<bool> {
    Ok(match sget(ir, n, STYLE, BOLD)? {
        Some(v) => ir.truthy(v),
        None => false,
    })
}
pub fn src(ir: &Ir, n: NId) -> R<Option<Rc<str>>> {
    match sget(ir, n, HINFO, SRC)? {
        None | Some(Val::None) => Ok(None),
        Some(Val::Str(s)) => Ok(Some(s.clone())),
        _ => bail("src type"),
    }
}
pub fn src_in(s: &Option<Rc<str>>, ss: &[&str]) -> bool {
    match s {
        Some(x) => ss.contains(&&**x),
        None => false,
    }
}
pub const SRC3: [&str; 3] = ["style", "outline", "attach"];
pub fn is_none_key(ir: &Ir, n: NId, k: Sym) -> bool {
    matches!(ir.get(n, k), None | Some(Val::None))
}
pub fn eq_int(ir: &Ir, n: NId, k: Sym, i: i64) -> bool {
    match ir.get(n, k) {
        Some(v) => ir.eq(v, &Val::Int(i)),
        None => false,
    }
}
fn nodes(ir: &Ir, v: &Val) -> R<Vec<NId>> {
    let l = list_id(v)?;
    ir.nodes_of(l)
}
fn clen_u(s: &str) -> usize {
    clen(s)
}

thread_local! {
    static RE_T: RefCell<super::rx::FxMap<(usize, usize), Rc<Regex>>> = RefCell::new(Default::default());
    static RE_P: RefCell<super::rx::FxMap<usize, Rc<Regex>>> = RefCell::new(Default::default());
}
fn re_of(r: Rx) -> R<Rc<Regex>> {
    let key = (r.0.as_ptr() as usize, r.1);
    RE_T.with(|c| {
        if let Some(x) = c.borrow().get(&key) {
            return Ok(x.clone());
        }
        let (pat, fl) = r.0[r.1];
        let re = Rc::new(Regex::compile(pat, fl & !32).map_err(|e| Bail(format!("re.compile {}", e)))?);
        c.borrow_mut().insert(key, re.clone());
        Ok(re)
    })
}
pub fn re_lit(pat: &'static str) -> R<Rc<Regex>> {
    let key = pat.as_ptr() as usize;
    RE_P.with(|c| {
        if let Some(x) = c.borrow().get(&key) {
            return Ok(x.clone());
        }
        let re = Rc::new(Regex::compile(pat, 0).map_err(|e| Bail(format!("re.compile {}", e)))?);
        c.borrow_mut().insert(key, re.clone());
        Ok(re)
    })
}
pub fn sub_all(r: Rx, s: &str, repl: &str) -> R<String> {
    if let Some(out) = super::rx::keep_word_chars(r, s, repl) { return Ok(out); }
    let re = re_of(r)?;
    let chars = super::rx::to_chars(s);
    let mut out = String::with_capacity(s.len());
    let (mut pos, mut last, mut ma) = (0usize, 0usize, false);
    while pos <= chars.len() {
        match re.exec(&chars, pos, Mode::Search, ma).map_err(|_| Bail("regex step limit".into()))? {
            None => break,
            Some(c) => {
                let (a, b) = (c[0] as usize, c[1] as usize);
                out.extend(chars[last..a].iter());
                out.push_str(repl);
                last = b;
                ma = b == a;
                pos = b;
            }
        }
    }
    out.extend(chars[last..].iter());
    Ok(out)
}
pub struct Mt {
    pub groups: Vec<Option<String>>,
    pub end: usize,
}
fn mk_mt(chars: &[char], c: &[i64]) -> Mt {
    let n = c.len() / 2;
    let mut groups = Vec::with_capacity(n);
    for g in 0..n {
        let (a, b) = (c[2 * g], c[2 * g + 1]);
        groups.push(if a < 0 { None } else { Some(chars[a as usize..b as usize].iter().collect()) });
    }
    Mt { groups, end: c[1] as usize }
}
pub fn match_re(re: &Regex, s: &str) -> R<Option<Mt>> {
    if re.misses_start(s, &Mode::Match) { return Ok(None); }
    let chars = super::rx::to_chars(s);
    Ok(re.exec(&chars, 0, Mode::Match, false).map_err(|_| Bail("regex step limit".into()))?.map(|c| mk_mt(&chars, &c)))
}
pub fn full_re(re: &Regex, s: &str) -> R<Option<Mt>> {
    if re.misses_start(s, &Mode::Full) { return Ok(None); }
    let chars = super::rx::to_chars(s);
    Ok(re.exec(&chars, 0, Mode::Full, false).map_err(|_| Bail("regex step limit".into()))?.map(|c| mk_mt(&chars, &c)))
}
pub fn m_match(r: Rx, s: &str) -> R<Option<Mt>> {
    let re = re_of(r)?;
    match_re(&re, s)
}
pub fn m_full(r: Rx, s: &str) -> R<Option<Mt>> {
    let re = re_of(r)?;
    full_re(&re, s)
}

pub fn nsp(s: &str) -> String {
    let mut o = String::with_capacity(s.len());
    for w in s.split(is_space).filter(|x| !x.is_empty()) {
        if !o.is_empty() {
            o.push(' ');
        }
        o.push_str(w);
    }
    o
}
fn lower_ok(u: u32) -> bool {
    if u == 0x130 || u == 0x3A3 {
        return false;
    }
    matches!(u, 0xC0..=0x58F | 0x10A0..=0x10FF | 0x13A0..=0x13FF | 0x1C90..=0x1CBF | 0x1E00..=0x1FFF | 0x2100..=0x218F | 0x24B6..=0x24CF | 0x2C00..=0x2CFF | 0xA640..=0xA69F | 0xA720..=0xA7BF | 0xFF21..=0xFF3A | 0x10400..=0x1044F | 0x1E900..=0x1E943)
}
pub fn py_lower(s: &str) -> R<String> {
    if s.is_ascii() {
        return Ok(s.to_ascii_lowercase());
    }
    let mut o = String::with_capacity(s.len());
    let mut has_sigma = false;
    for c in s.chars() {
        if c.is_ascii() {
            o.push(c.to_ascii_lowercase());
            continue;
        }
        if c == '\u{3a3}' {
            has_sigma = true;
            o.push(c);
            continue;
        }
        let mut l = c.to_lowercase();
        let first = l.next().unwrap();
        if l.len() == 0 && first == c {
            o.push(c);
            continue;
        }
        let u = c as u32;
        if lower_ok(u) {
            o.push(first);
            for x in l {
                o.push(x);
            }
        } else {
            return bail(&format!("lower: cased char U+{:04X}", c as u32));
        }
    }
    if has_sigma {
        return Ok(crate::structure::pylower::lower_full(s));
    }
    Ok(o)
}
pub fn round1(x: f64) -> R<f64> {
    if crate::util::half_point(x) { return Ok(x); }
    if !x.is_finite() {
        return bail("round non-finite");
    }
    let s = format!("{:.1}", x);
    s.parse::<f64>().map_err(|_| Bail("round parse".into()))
}
fn rstrip_bang(s: &str) -> &str {
    s.trim_end_matches(|c| c == '!' || c == '?')
}

pub mod sm {
    use std::collections::HashMap;
    pub struct Sm {
        b: Vec<char>,
        b2j: HashMap<char, Vec<usize>>,
        cidx: HashMap<char, usize>,
        full: Vec<i32>,
        scratch: std::cell::RefCell<(Vec<usize>, Vec<usize>, Vec<i32>)>,
    }
    impl Sm {
        pub fn new(b: &str) -> Sm {
            let b: Vec<char> = b.chars().collect();
            let mut b2j: HashMap<char, Vec<usize>> = HashMap::new();
            let mut cidx: HashMap<char, usize> = HashMap::new();
            let mut full: Vec<i32> = vec![];
            for (i, &c) in b.iter().enumerate() {
                b2j.entry(c).or_default().push(i);
                let n = cidx.len();
                let k = *cidx.entry(c).or_insert(n);
                if k == full.len() {
                    full.push(0);
                }
                full[k] += 1;
            }
            let n = b.len();
            if n >= 200 {
                let ntest = n / 100 + 1;
                b2j.retain(|_, v| v.len() <= ntest);
            }
            let lb = b.len();
            let nf = full.len();
            Sm { b, b2j, cidx, full, scratch: std::cell::RefCell::new((vec![0; lb + 1], vec![0; lb + 1], vec![0; nf])) }
        }
        fn longest(&self, a: &[char], alo: usize, ahi: usize, blo: usize, bhi: usize, prev: &mut Vec<usize>, new: &mut Vec<usize>) -> (usize, usize, usize) {
            let (mut besti, mut bestj, mut bestsize) = (alo, blo, 0usize);
            let mut prev_t: Vec<usize> = vec![];
            let mut new_t: Vec<usize> = vec![];
            for i in alo..ahi {
                new_t.clear();
                if let Some(js) = self.b2j.get(&a[i]) {
                    for &j in js {
                        if j < blo {
                            continue;
                        }
                        if j >= bhi {
                            break;
                        }
                        let k = if j > 0 { prev[j - 1] } else { 0 } + 1;
                        new[j] = k;
                        new_t.push(j);
                        if k > bestsize {
                            besti = i + 1 - k;
                            bestj = j + 1 - k;
                            bestsize = k;
                        }
                    }
                }
                for &j in &prev_t {
                    prev[j] = 0;
                }
                std::mem::swap(prev, new);
                std::mem::swap(&mut prev_t, &mut new_t);
            }
            for &j in &prev_t {
                prev[j] = 0;
            }
            while besti > alo && bestj > blo && a[besti - 1] == self.b[bestj - 1] {
                besti -= 1;
                bestj -= 1;
                bestsize += 1;
            }
            while besti + bestsize < ahi && bestj + bestsize < bhi && a[besti + bestsize] == self.b[bestj + bestsize] {
                bestsize += 1;
            }
            (besti, bestj, bestsize)
        }
        pub fn ratio(&self, a: &[char]) -> f64 {
            let (la, lb) = (a.len(), self.b.len());
            if la + lb == 0 {
                return 1.0;
            }
            let mut matches = 0usize;
            let mut sc = self.scratch.borrow_mut();
            let (prev, new, _) = &mut *sc;
            let mut queue = vec![(0usize, la, 0usize, lb)];
            while let Some((alo, ahi, blo, bhi)) = queue.pop() {
                let (i, j, k) = self.longest(a, alo, ahi, blo, bhi, prev, new);
                if k > 0 {
                    matches += k;
                    if alo < i && blo < j {
                        queue.push((alo, i, blo, j));
                    }
                    if i + k < ahi && j + k < bhi {
                        queue.push((i + k, ahi, j + k, bhi));
                    }
                }
            }
            2.0 * matches as f64 / (la + lb) as f64
        }
        pub fn real_quick_ratio(&self, a: &[char]) -> f64 {
            let (la, lb) = (a.len(), self.b.len());
            if la + lb == 0 {
                return 1.0;
            }
            2.0 * la.min(lb) as f64 / (la + lb) as f64
        }
        pub fn quick_ratio(&self, a: &[char]) -> f64 {
            let (la, lb) = (a.len(), self.b.len());
            if la + lb == 0 {
                return 1.0;
            }
            let mut sc = self.scratch.borrow_mut();
            let avail = &mut sc.2;
            avail.copy_from_slice(&self.full);
            let mut matches = 0i64;
            for c in a {
                if let Some(&k) = self.cidx.get(c) {
                    if avail[k] > 0 {
                        matches += 1;
                    }
                    avail[k] -= 1;
                }
            }
            2.0 * matches as f64 / (la + lb) as f64
        }
    }
    pub fn ratio(a: &str, b: &str) -> f64 {
        let ac: Vec<char> = a.chars().collect();
        Sm::new(b).ratio(&ac)
    }
}

pub fn norm(t: &str) -> R<String> {
    let a = sub_all(hrx(H::_NORM1), t, "")?;
    let b = sub_all(hrx(H::_NORM2), &a, "")?;
    let c = sub_all(hrx(H::_NORM3), &b, "")?;
    py_lower(&c)
}
pub fn norm_of(ir: &Ir, n: NId) -> R<String> {
    norm(txt_or(ir, n)?)
}

const HANGUL: &str = "가나다라마바사아자차카타파하";
fn is_ws(c: char) -> bool {
    is_space(c)
}
fn skip_ws(c: &[char], mut i: usize) -> usize {
    while i < c.len() && is_ws(c[i]) {
        i += 1;
    }
    i
}
fn digs(c: &[char], i: usize) -> Option<usize> {
    let mut j = i;
    while j < c.len() && crate::infer::decimal(c[j]).is_some() {
        j += 1;
    }
    if j > i {
        Some(j)
    } else {
        None
    }
}
fn sp(c: &[char], i: usize) -> bool {
    i < c.len() && is_ws(c[i])
}
fn chq(c: &[char], i: usize, x: char) -> bool {
    i < c.len() && c[i] == x
}
fn hg(x: char) -> bool {
    ('\u{ac00}'..='\u{d558}').contains(&x)
}
enum G {
    D(usize, usize),
    C(char),
    R(usize, usize),
}
fn matchfam(c: &[char], hwp: bool) -> Option<(usize, Vec<G>)> {
    if chq(c, 0, '제') {
        let i = skip_ws(c, 1);
        if let Some(j) = digs(c, i) {
            let k = skip_ws(c, j);
            for (fi, t) in ['편', '장', '절', '관', '조'].iter().enumerate() {
                if chq(c, k, *t) {
                    return Some((fi, vec![G::D(i, j)]));
                }
            }
        }
    }
    if let Some(a1) = digs(c, 0) {
        if chq(c, a1, '.') {
            if let Some(b1) = digs(c, a1 + 1) {
                if chq(c, b1, '.') {
                    if let Some(c1) = digs(c, b1 + 1) {
                        let k = if chq(c, c1, '.') { c1 + 1 } else { c1 };
                        if sp(c, k) || (k != c1 && sp(c, c1)) {
                            return Some((5, vec![G::D(0, a1), G::D(a1 + 1, b1), G::D(b1 + 1, c1)]));
                        }
                    }
                }
            }
            if let Some(b1) = digs(c, a1 + 1) {
                let k = if chq(c, b1, '.') { b1 + 1 } else { b1 };
                if sp(c, k) || (k != b1 && sp(c, b1)) {
                    return Some((6, vec![G::D(0, a1), G::D(a1 + 1, b1)]));
                }
            }
            if sp(c, a1 + 1) {
                return Some((7, vec![G::D(0, a1)]));
            }
        }
    }
    if chq(c, 0, '(') {
        if let Some(a1) = digs(c, 1) {
            if chq(c, a1, ')') {
                return Some((8, vec![G::D(1, a1)]));
            }
        }
    }
    if let Some(a1) = digs(c, 0) {
        if chq(c, a1, ')') && sp(c, a1 + 1) {
            return Some((9, vec![G::D(0, a1)]));
        }
    }
    if !c.is_empty() && hg(c[0]) && chq(c, 1, '.') && sp(c, 2) {
        return Some((10, vec![G::C(c[0])]));
    }
    if chq(c, 0, '(') && c.len() > 1 && hg(c[1]) && chq(c, 2, ')') {
        return Some((11, vec![G::C(c[1])]));
    }
    if !c.is_empty() && c[0].is_ascii_uppercase() && chq(c, 1, '.') && sp(c, 2) {
        return Some((12, vec![G::C(c[0])]));
    }
    if !c.is_empty() {
        let rom = |x: char| ('Ⅰ'..='Ⅹ').contains(&x);
        let mut j = 0;
        while j < c.len() && rom(c[j]) {
            j += 1;
        }
        let mut found = None;
        if j > 0 {
            let k = skip_ws(c, j);
            if chq(c, k, '.') {
                found = Some(j);
            }
        }
        if found.is_none() {
            let mut j2 = 0;
            while j2 < c.len() && matches!(c[j2], 'I' | 'V' | 'X') {
                j2 += 1;
            }
            if j2 > 0 {
                let k = skip_ws(c, j2);
                if chq(c, k, '.') {
                    found = Some(j2);
                }
            }
        }
        if let Some(j) = found {
            return Some((13, vec![G::R(0, j)]));
        }
    }
    if !c.is_empty() && ('\u{2460}'..='\u{2473}').contains(&c[0]) {
        return Some((14, vec![G::C(c[0])]));
    }
    for p in ["부표", "별표", "별첨", "부록", "Appendix", "Annex"] {
        let pc: Vec<char> = p.chars().collect();
        if c.len() >= pc.len() && c[..pc.len()] == pc[..] {
            let i = skip_ws(c, pc.len());
            if let Some(j) = digs(c, i) {
                return Some((15, vec![G::D(i, j)]));
            }
        }
    }
    if hwp {
        if !c.is_empty() && hg(c[0]) && chq(c, 1, ')') && sp(c, 2) {
            return Some((16, vec![G::C(c[0])]));
        }
        if !c.is_empty() && ('\u{2474}'..='\u{2487}').contains(&c[0]) {
            return Some((17, vec![G::C(c[0])]));
        }
        if !c.is_empty() && ('\u{326e}'..='\u{327b}').contains(&c[0]) {
            return Some((18, vec![G::C(c[0])]));
        }
    }
    None
}
const NKEYS: [&str; 19] = ["제N편", "제N장", "제N절", "제N관", "제N조", "N.N.N", "N.N", "N.", "(N)", "N)", "가.", "(가)", "A.", "R.", "①", "부표N", "가)", "⑴", "㉮"];
fn roman(g: &[char]) -> Option<i64> {
    let s: String = g.iter().collect();
    Some(match s.as_str() {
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
fn conv_g(g: &[char]) -> R<Option<i64>> {
    if g.len() == 1 {
        let x = g[0] as u32;
        if (0x2474..=0x2487).contains(&x) {
            return Ok(Some((x - 0x2474 + 1) as i64));
        }
        if (0x326e..=0x327b).contains(&x) {
            return Ok(Some((x - 0x326e + 1) as i64));
        }
        if (0x2460..=0x2473).contains(&x) {
            return Ok(Some((x - 0x2460 + 1) as i64));
        }
    }
    if !g.is_empty() && g.iter().all(|&x| crate::infer::decimal(x).is_some()) {
        if g.len() > 18 {
            return bail("num_key big int");
        }
        let mut v: i64 = 0;
        for &x in g {
            v = v * 10 + crate::infer::decimal(x).unwrap() as i64;
        }
        return Ok(Some(v));
    }
    if let Some(v) = roman(g) {
        return Ok(Some(v));
    }
    if g.len() == 1 {
        if let Some(p) = HANGUL.chars().position(|y| y == g[0]) {
            return Ok(Some(p as i64 + 1));
        }
        if crate::infer::is_alpha(g[0]) {
            let u = g[0];
            if u.is_ascii_uppercase() || hg(u) {
                return Ok(Some(u as i64 - 64));
            }
            return bail("num_key alpha");
        }
    }
    Ok(None)
}
pub fn num_key(text: &str, pua: bool) -> R<Option<(&'static str, Vec<i64>)>> {
    let s = nsp(text);
    let c: Vec<char> = s.chars().collect();
    let (puanum, hwp) = with_ht(|h| (h.puanum, h.hwpfam));
    if pua && puanum && !c.is_empty() && ('\u{F02B1}'..='\u{F02BF}').contains(&c[0]) {
        return Ok(Some(("①", vec![c[0] as i64 - 0xF02B0])));
    }
    match matchfam(&c, hwp) {
        None => Ok(None),
        Some((fi, gs)) => {
            let mut nums: Vec<i64> = Vec::new();
            for g in &gs {
                let gv: Vec<char> = match g {
                    G::D(a, b) | G::R(a, b) => c[*a..*b].to_vec(),
                    G::C(x) => vec![*x],
                };
                if let Some(v) = conv_g(&gv)? {
                    nums.push(v);
                }
            }
            Ok(Some((NKEYS[fi], nums)))
        }
    }
}
pub fn nk0(text: &str) -> R<Option<&'static str>> {
    Ok(num_key(text, false)?.map(|x| x.0))
}
pub fn nk_of(ir: &Ir, n: NId) -> R<Option<(&'static str, Vec<i64>)>> {
    num_key(txt_or(ir, n)?, false)
}
pub fn script(t: &str) -> Option<&'static str> {
    let mut cnt: Vec<(&'static str, usize)> = vec![];
    for ch in t.chars() {
        if !crate::infer::is_alpha(ch) {
            continue;
        }
        let k = if ('\u{600}'..='\u{6ff}').contains(&ch) || ('\u{fb50}'..='\u{feff}').contains(&ch) {
            "arab"
        } else if ('\u{ac00}'..='\u{d7a3}').contains(&ch) {
            "hang"
        } else if ('\u{4e00}'..='\u{9fff}').contains(&ch) {
            "cjk"
        } else if ('\u{400}'..='\u{4ff}').contains(&ch) {
            "cyr"
        } else {
            "latn"
        };
        match cnt.iter_mut().find(|e| e.0 == k) {
            Some(e) => e.1 += 1,
            None => cnt.push((k, 1)),
        }
    }
    let mut best: Option<(&'static str, usize)> = None;
    for e in cnt {
        if best.map_or(true, |b| e.1 > b.1) {
            best = Some(e);
        }
    }
    best.map(|b| b.0)
}
pub fn set_lv(cx: &mut Cx, b: NId, lv: i64) -> R<()> {
    let k = ks();
    if lv != 0 && cx.ir.gtruthy(b, k.parenp) {
        return Ok(());
    }
    let before = if is_head(&cx.ir, b) { lvl(&cx.ir, b)? } else { 0 };
    if lv == before {
        return Ok(());
    }
    if lv != 0 {
        cx.ir.set(b, ROLE, vstr("heading"));
        cx.ir.set(b, LEVEL, Val::Int(lv));
    } else {
        cx.ir.set(b, ROLE, vstr("paragraph"));
        cx.ir.pop(b, LEVEL);
    }
    Ok(())
}
pub fn heads_of(ir: &Ir, paras: &[NId]) -> Vec<NId> {
    paras.iter().copied().filter(|b| is_head(ir, *b)).collect()
}

pub fn flat(cx: &mut Cx, blocks: LId) -> R<Vec<NId>> {
    with_ht(|h| {
        h.container.clear();
        h.corder.clear();
    });
    let mut out = vec![];
    flat_in(cx, blocks, &mut out, TOP)?;
    Ok(out)
}
fn flat_in(cx: &mut Cx, blocks: LId, out: &mut Vec<NId>, boxid: u32) -> R<()> {
    let items = cx.ir.list(blocks).clone();
    for bv in &items {
        let b = node(bv)?;
        if t_eq(&cx.ir, bv, "box")? {
            let kids = match cx.ir.get(b, KIDS) {
                None => None,
                Some(Val::List(l)) => Some(*l),
                _ => return bail("kids type"),
            };
            if let Some(kl) = kids {
                flat_in(cx, kl, out, b)?;
            }
        } else if t_eq(&cx.ir, bv, "p")? {
            with_ht(|h| {
                if h.container.insert(b, boxid).is_none() {
                    h.corder.push(b);
                }
            });
            out.push(b);
        }
    }
    Ok(())
}
pub fn seqflat(cx: &mut Cx, blocks: LId) -> R<()> {
    let items = cx.ir.list(blocks).clone();
    for bv in &items {
        let b = node(bv)?;
        if t_eq(&cx.ir, bv, "box")? {
            let kids = match cx.ir.get(b, KIDS) {
                None => None,
                Some(Val::List(l)) => Some(*l),
                _ => return bail("kids type"),
            };
            if let Some(kl) = kids {
                seqflat(cx, kl)?;
            }
        } else {
            with_ht(|h| {
                h.seqpos.insert(b, h.seq.len());
                h.seq.push(b);
            });
        }
    }
    Ok(())
}

pub fn nn_face(ir: &Ir, a: NId, b: NId) -> R<bool> {
    let (sa, sb) = (size_or0(ir, a)?, size_or0(ir, b)?);
    if (sa - sb).abs() > 1.6 || bold(ir, a)? != bold(ir, b)? {
        return Ok(false);
    }
    let (fa, fb) = (sget(ir, a, STYLE, FONT)?, sget(ir, b, STYLE, FONT)?);
    Ok(match (fa, fb) {
        (Some(x), Some(y)) if ir.truthy(x) && ir.truthy(y) => ir.eq(x, y),
        _ => true,
    })
}
pub fn same_face(ir: &Ir, a: NId, b: NId) -> R<bool> {
    let (sa, sb) = (size_or0(ir, a)?, size_or0(ir, b)?);
    if (sa - sb).abs() >= 0.3 || bold(ir, a)? != bold(ir, b)? {
        return Ok(false);
    }
    let (fa, fb) = (sget(ir, a, STYLE, FONT)?, sget(ir, b, STYLE, FONT)?);
    Ok(match (fa, fb) {
        (Some(x), Some(y)) if ir.truthy(x) && ir.truthy(y) => ir.eq(x, y),
        _ => true,
    })
}
pub fn title_line(ir: &Ir, b: NId, maxlen: usize, msent_ok: bool) -> R<bool> {
    let k = ks();
    let raw = txt_or(ir, b)?;
    let t = nsp(raw);
    if t.is_empty() || clen(&t) > maxlen || strip(raw).contains('\n') {
        return Ok(false);
    }
    if rx::is_search(hrx(49), &t)? {
        return Ok(false);
    }
    let role_ok = match ir.get(b, ROLE) {
        None => true,
        Some(Val::Str(s)) => &**s == "paragraph",
        Some(_) => false,
    };
    if !role_ok || ir.gtruthy(b, k.plain_line) || ir.gtruthy(b, k.lp) || !(msent_ok || !ir.gtruthy(b, k.msent)) || ir.gtruthy(b, k.toc_line) || ir.gtruthy(b, sym("_tocl")) || ir.gtruthy(b, COLS) {
        return Ok(false);
    }
    Ok(!match sget(ir, b, LIST, EXPLICIT)? {
        Some(v) => ir.truthy(v),
        None => false,
    })
}
pub fn t2p_ok(ta: &str, tb: &str) -> R<bool> {
    let (ta, tb) = (strip(ta), strip(tb));
    if ta.is_empty() || tb.is_empty() || rx::is_search(srx(41), &format!("{}{}", ta, tb))? {
        return Ok(false);
    }
    if rx::is_search(srx(42), ta)? || rx::is_search(srx(43), ta)? {
        return Ok(false);
    }
    if rx::is_search(srx(43), tb)? || rx::is_search(srx(44), tb)? {
        return Ok(false);
    }
    if rx::is_match(srx(45), tb)? {
        return Ok(false);
    }
    Ok(true)
}
pub fn org_line(ta: &str, tb: &str) -> R<bool> {
    let (ta, tb) = (strip(ta), strip(tb));
    if ta.is_empty() || ta.contains('\n') || clen(ta) > 40 || rx::is_search(srx(41), ta)? {
        return Ok(false);
    }
    if ta.split(is_space).filter(|x| !x.is_empty()).count() > 5 || rx::is_search(srx(46), ta)? || rx::is_match(srx(47), ta)? {
        return Ok(false);
    }
    Ok(tb.is_empty() || clen(tb) > clen(ta) + 8)
}
fn script_of(t: &str) -> Option<&'static str> {
    let rtl = t.chars().filter(|&c| ('\u{590}'..='\u{8ff}').contains(&c)).count();
    let lat = t.chars().filter(|&c| c.is_ascii_alphabetic()).count();
    if rtl + lat < 4 {
        return None;
    }
    if rtl > 2 * lat {
        Some("rtl")
    } else if lat > 2 * rtl {
        Some("latin")
    } else {
        None
    }
}
pub fn script_flip(a: &str, b: &str) -> bool {
    match (script_of(a), script_of(b)) {
        (Some(x), Some(y)) => x != y,
        _ => false,
    }
}
fn size_strict0(ir: &Ir, n: NId) -> R<f64> {
    match sget(ir, n, STYLE, SIZE)? {
        None => Ok(0.0),
        Some(v) => numf(v),
    }
}
fn pos_map(ps: &[NId]) -> HashMap<NId, usize> {
    let mut m = HashMap::with_capacity(ps.len());
    for (i, p) in ps.iter().enumerate() {
        m.insert(*p, i);
    }
    m
}
fn has_char_w(s: &str) -> R<bool> {
    rx::is_search(hrx(19), s)
}

pub fn rule_scriptmirror(cx: &mut Cx, heads: &[NId], cfg: Cfg, paras: Option<&[NId]>) -> R<()> {
    if cfg.slides_or_nonflow(&cx.ir)? || heads.len() < 8 {
        return Ok(());
    }
    let mut segs: Vec<(&'static str, Vec<NId>)> = vec![];
    for &h in heads {
        let sc = match script(txt_or(&cx.ir, h)?) {
            Some(s) => s,
            None => continue,
        };
        match segs.last_mut() {
            Some(l) if l.0 == sc => l.1.push(h),
            _ => segs.push((sc, vec![h])),
        }
    }
    let mut uniq: Vec<&str> = segs.iter().map(|x| x.0).collect();
    uniq.sort();
    uniq.dedup();
    if segs.len() < 2 || uniq.len() != segs.len() || segs.iter().any(|x| x.1.len() < 3) {
        return Ok(());
    }
    let r = segs[0].1.clone();
    let l0 = lvl(&cx.ir, r[0])?;
    for &h in &r[1..] {
        if lvl(&cx.ir, h)? <= l0 {
            return Ok(());
        }
    }
    let mut cn: Vec<(i64, usize)> = vec![];
    for &h in &r[1..] {
        let l = lvl(&cx.ir, h)?;
        match cn.iter_mut().find(|e| e.0 == l) {
            Some(e) => e.1 += 1,
            None => cn.push((l, 1)),
        }
    }
    let mut lc = cn[0];
    for e in &cn {
        if e.1 > lc.1 {
            lc = *e;
        }
    }
    let lc = lc.0;
    let empty: Vec<NId> = vec![];
    let ps: &[NId] = paras.unwrap_or(&empty);
    for (sc, g) in segs[1..].iter() {
        let mut ls: Vec<i64> = vec![];
        for &h in g {
            ls.push(lvl(&cx.ir, h)?);
        }
        ls.sort();
        ls.dedup();
        if ls.len() != 1 || lvl(&cx.ir, g[0])? > l0 {
            continue;
        }
        let ratio = (g.len() - 1) as f64 / (1.max(r.len() - 1)) as f64;
        if !(0.7 <= ratio && ratio <= 1.3) {
            continue;
        }
        let mut kids: Vec<NId> = g[1..].to_vec();
        let pos = pos_map(ps);
        let n0: i64 = pos.get(&g[0]).map(|x| *x as i64).unwrap_or(-1);
        let mut pv: Option<NId> = None;
        if n0 > 0 {
            for &x in ps[..n0 as usize].iter().rev() {
                if !strip(txt_or(&cx.ir, x)?).is_empty() {
                    pv = Some(x);
                    break;
                }
            }
        }
        if let Some(pv) = pv {
            let k = ks();
            let ok = {
                let ir = &cx.ir;
                t_eq(ir, &Val::Node(pv), "p")? && !is_head(ir, pv) && !ir.gtruthy(pv, LIST) && script(txt_or(ir, pv)?) == Some(*sc) && clen(strip(txt_or(ir, pv)?)) <= 100 && {
                    match size_truthy(ir, pv)? {
                        Some(sp_) => {
                            let s0 = size_or0(ir, g[0])?;
                            (sp_ - s0).abs() <= 0.3 && bold(ir, pv)? == bold(ir, g[0])?
                        }
                        None => false,
                    }
                }
            };
            let _ = k;
            if ok {
                set_lv(cx, pv, l0)?;
                kids = g.clone();
            }
        }
        for &h in &kids {
            set_lv(cx, h, lc)?;
        }
    }
    Ok(())
}

pub fn toc_entries(cx: &mut Cx, paras: &[NId], cfg: Cfg) -> R<Vec<(String, i64, Option<NId>)>> {
    let k = ks();
    let mut ents: Vec<(String, i64, Option<NId>)> = vec![];
    let tocv = cfg.get(&cx.ir, k.toc).cloned();
    if let Some(tv) = tocv {
        if cx.ir.truthy(&tv) {
            let items: Vec<Val> = match &tv {
                Val::List(l) => cx.ir.list(*l).clone(),
                Val::Tuple(t) => (**t).clone(),
                _ => return bail("toc type"),
            };
            for e in items {
                let pair: Vec<Val> = match &e {
                    Val::Tuple(t) => (**t).clone(),
                    Val::List(l) => cx.ir.list(*l).clone(),
                    _ => return bail("toc entry type"),
                };
                if pair.len() != 2 {
                    return bail("toc entry len");
                }
                let t = match &pair[0] {
                    Val::Str(s) => s.to_string(),
                    Val::None => String::new(),
                    _ => return bail("toc text type"),
                };
                let lv = match &pair[1] {
                    Val::Int(i) => *i,
                    _ => return bail("toc level type"),
                };
                ents.push((t, lv, None));
            }
        }
    }
    for &b in paras {
        let sn: String = match sget(&cx.ir, b, PINFO, STYLE_NAME)? {
            None | Some(Val::None) => String::new(),
            Some(Val::Str(s)) => s.to_string(),
            _ => return bail("style_name type"),
        };
        if let Some(m) = m_match(hrx(H::TOC_STYLE), strip(&sn))? {
            cx.ir.set(b, k.toc_line, Val::Bool(true));
            let d = m.groups[1].as_ref().unwrap();
            let mut v: i64 = 0;
            for ch in d.chars() {
                v = v * 10 + crate::infer::decimal(ch).ok_or_else(|| Bail("toc digit".into()))? as i64;
            }
            let text = match cx.ir.get(b, TEXT) {
                None => String::new(),
                Some(Val::Str(s)) => s.to_string(),
                Some(Val::None) => String::new(),
                _ => return bail("toc text type"),
            };
            ents.push((text, v, Some(b)));
        }
    }
    let mut out = vec![];
    for (t, lv, b) in ents {
        let n = norm(&t)?;
        if !n.is_empty() {
            out.push((n, lv, b));
        }
    }
    Ok(out)
}

pub fn rule_toc(cx: &mut Cx, paras: &[NId], cfg: Cfg) -> R<()> {
    let k = ks();
    let ents = toc_entries(cx, paras, cfg)?;
    if ents.len() < 3 {
        return Ok(());
    }
    let mut body: Vec<NId> = paras.iter().copied().filter(|b| !cx.ir.gtruthy(*b, k.toc_line)).collect();
    let ea0 = cfg.fmt_is(&cx.ir, "epub")? && cx.hc.on("epubtoc")?;
    let mut nb: HashMap<NId, String> = HashMap::new();
    let tocl = sym("_tocl");
    let mut m_order: Vec<NId> = vec![];
    let mut m_map: HashMap<NId, (NId, i64)> = HashMap::new();
    let mut ents = ents;
    if ea0 {
        body.retain(|&b| !cx.ir.gtruthy(b, tocl));
        let mut en: HashSet<String> = HashSet::new();
        for (t, _, _) in &ents {
            en.insert(sub_all(hrx(6), t, "")?);
            en.insert(t.clone());
        }
        for &b in &body {
            let ordered = match cx.ir.get(b, LIST) {
                Some(Val::Node(l)) => cx.ir.get(*l, sym("ordered")).map_or(false, |v| cx.ir.truthy(v)),
                _ => false,
            };
            let n = if ordered { norm(&crate::e2e::web::rxs::p_sub(r"^\s*\d+[.)]\s+", 0, "", txt_or(&cx.ir, b)?)?)? } else { norm_of(&cx.ir, b)? };
            nb.insert(b, n);
        }
        let mut hit: Vec<bool> = Vec::with_capacity(body.len());
        for &b in &body {
            let n = &nb[&b];
            let h = !is_head(&cx.ir, b) && !n.is_empty() && (en.contains(n) || en.contains(&sub_all(hrx(6), n, "")?));
            hit.push(h);
        }
        let mut skip: HashSet<NId> = HashSet::new();
        let mut i = 0;
        while i < body.len() {
            if hit[i] {
                let mut j = i;
                while j < body.len() && hit[j] {
                    j += 1;
                }
                if j - i >= 3 {
                    for q in i..j {
                        skip.insert(body[q]);
                    }
                }
                i = j;
            } else {
                i += 1;
            }
        }
        if !skip.is_empty() {
            body = body.into_iter().filter(|b| !skip.contains(b)).collect();
        }
        if cx.hc.on_cfg("bookheads")? {
            let toc: Vec<(String, i64)> = match cfg.get(&cx.ir, k.toc).cloned() {
                Some(Val::List(l)) => {
                    let mut out = vec![];
                    for v in cx.ir.list(l) {
                        match v {
                            Val::Tuple(t) if t.len() == 2 => match (&t[0], &t[1]) {
                                (Val::Str(a), Val::Int(b)) => out.push((a.to_string(), *b)),
                                _ => return bail("toc entry type"),
                            },
                            _ => return bail("toc entry"),
                        }
                    }
                    out
                }
                Some(v) if cx.ir.truthy(&v) => return bail("toc type"),
                _ => vec![],
            };
            let tk = sym("_toc");
            let mut at: Vec<(usize, NId)> = vec![];
            for &b in body.iter().rev() {
                if !is_head(&cx.ir, b) {
                    continue;
                }
                if let Some(Val::Int(v)) = cx.ir.get(b, tk) {
                    let v = *v as usize;
                    if v < toc.len() {
                        match at.iter_mut().find(|e| e.0 == v) {
                            Some(e) => e.1 = b,
                            None => at.push((v, b)),
                        }
                    }
                }
            }
            for &(e, b) in &at {
                m_order.push(b);
                m_map.insert(b, (b, toc[e].1));
            }
            ents = vec![];
            for (i, (t, lv)) in toc.iter().enumerate() {
                if at.iter().any(|e| e.0 == i) {
                    continue;
                }
                let n = norm(t)?;
                if !n.is_empty() {
                    ents.push((n, *lv, None));
                }
            }
        }
    }
    let mut keyed: Vec<(String, NId)> = Vec::with_capacity(body.len());
    for &b in &body {
        let kk = match nb.get(&b) {
            Some(x) => x.clone(),
            None => norm_of(&cx.ir, b)?,
        };
        keyed.push((kk, b));
    }
    let keyed_chars: Vec<Vec<char>> = keyed.iter().map(|(k, _)| k.chars().collect()).collect();
    let mut bylen: HashMap<usize, Vec<usize>> = HashMap::new();
    for (n, (kk, _)) in keyed.iter().enumerate() {
        if !kk.is_empty() {
            bylen.entry(keyed_chars[n].len()).or_default().push(n);
        }
    }
    for (t, lv, _) in &ents {
        let (mut best, mut bb): (f64, Option<NId>) = (0.0, None);
        let tl = clen(t);
        let w = f64::max(8.0, 0.5 * tl as f64);
        let lb = tl as f64;
        let lo = std::cmp::max(0i64, (lb - w) as i64 - 1);
        let hi = (lb + w) as i64 + 2;
        let mut cand: Vec<usize> = vec![];
        let mut l = lo;
        while l < hi {
            let lu = l as usize;
            let skipl = (lu + tl) != 0 && 2.0 * (lu.min(tl) as f64) / ((lu + tl) as f64) < 0.9;
            if !skipl {
                if let Some(v) = bylen.get(&lu) {
                    cand.extend(v.iter().copied());
                }
            }
            l += 1;
        }
        cand.sort();
        let sm = sm::Sm::new(t);
        for n in cand {
            let (kk, b) = (&keyed[n].0, keyed[n].1);
            let kl = keyed_chars[n].len();
            if m_map.contains_key(&b) || (kl as f64 - tl as f64).abs() > w {
                continue;
            }
            let r;
            if kk == t {
                r = 1.0;
            } else {
                if (kl + tl) != 0 && 2.0 * (kl.min(tl) as f64) / ((kl + tl) as f64) < 0.9 {
                    continue;
                }
                if sm.real_quick_ratio(&keyed_chars[n]) < 0.9 || sm.quick_ratio(&keyed_chars[n]) < 0.9 {
                    continue;
                }
                r = sm.ratio(&keyed_chars[n]);
            }
            if r > best || (ea0 && r == best && bb.is_some() && is_head(&cx.ir, b) && !is_head(&cx.ir, bb.unwrap())) {
                best = r;
                bb = Some(b);
            }
        }
        if let Some(bb) = bb {
            if best >= 0.9 {
                if !m_map.contains_key(&bb) {
                    m_order.push(bb);
                }
                m_map.insert(bb, (bb, *lv));
            }
        }
    }
    let matches: Vec<(NId, i64)> = m_order.iter().map(|k| m_map[k]).collect();
    let mut offs: Vec<(i64, usize)> = vec![];
    for (b, lv) in &matches {
        if is_head(&cx.ir, *b) {
            let d = lvl(&cx.ir, *b)? - lv;
            match offs.iter_mut().find(|e| e.0 == d) {
                Some(e) => e.1 += 1,
                None => offs.push((d, 1)),
            }
        }
    }
    if offs.is_empty() {
        return Ok(());
    }
    let mut off = offs[0];
    for e in &offs {
        if e.1 > off.1 {
            off = *e;
        }
    }
    let off = off.0;
    let ea = cfg.fmt_is(&cx.ir, "epub")? && cx.hc.on("epubtoc")?;
    for (b, lv) in &matches {
        let new = std::cmp::max(1, std::cmp::min(lim(), lv + off));
        if ea && is_head(&cx.ir, *b) && cx.ir.gtruthy(*b, OUTLINE) {
            continue;
        }
        if ea && !is_head(&cx.ir, *b) && cx.hc.on("epubtoc2")? {
            let bi = body.iter().position(|x| x == b);
            if let Some(bi) = bi {
                if bi >= 1 && is_head(&cx.ir, body[bi - 1]) && cx.ir.gtruthy(body[bi - 1], OUTLINE) {
                    continue;
                }
            }
        }
        let fire_ok = is_head(&cx.ir, *b) || {
            let t = txt(&cx.ir, *b)?;
            clen(t) <= 120 && !rx::is_search(hrx(H::SENT_END), t)?
        };
        if fire_ok {
            set_lv(cx, *b, new)?;
        }
    }
    if cfg.truthy(&cx.ir, k.toc_demote) && matches.len() as f64 >= 0.8 * ents.len() as f64 {
        let mx = match ents.iter().map(|e| e.1).max() {
            Some(v) => v,
            None => return bail("toc_demote without entries"),
        };
        let top = mx + off;
        for &b in &body {
            if is_head(&cx.ir, b) && !m_map.contains_key(&b) && lvl(&cx.ir, b)? <= top && nk0(txt_or(&cx.ir, b)?)?.is_none() {
                set_lv(cx, b, 0)?;
            }
        }
    }
    Ok(())
}

pub fn rule_anchor(cx: &mut Cx, heads: &[NId], cfg: Cfg) -> R<()> {
    if heads.len() < 3 || cfg.slides(&cx.ir) {
        return Ok(());
    }
    let t = heads[0];
    let tsz = match size_truthy(&cx.ir, t)? {
        Some(x) => x,
        None => return Ok(()),
    };
    if lvl(&cx.ir, t)? != 1 {
        return Ok(());
    }
    let rest = &heads[1..];
    let mut top = vec![];
    for &b in rest {
        if lvl(&cx.ir, b)? == 1 {
            top.push(b);
        }
    }
    let mut small = 0usize;
    for &b in &top {
        if let Some(sz) = size_truthy(&cx.ir, b)? {
            if sz < tsz - 0.4 && !cx.ir.gtruthy(b, OUTLINE) {
                small += 1;
            }
        }
    }
    if small < 2 || (small as f64) < 0.5 * top.len() as f64 {
        return Ok(());
    }
    for &b in rest {
        if let Some(sz) = size_truthy(&cx.ir, b)? {
            if sz < tsz - 0.4 && !cx.ir.gtruthy(b, OUTLINE) {
                txt(&cx.ir, t)?;
                let l = lvl(&cx.ir, b)?;
                set_lv(cx, b, std::cmp::min(lim(), l + 1))?;
            }
        }
    }
    Ok(())
}

const PRX: &str = r"(?i)\s*([^\W\d_]{3,12})\.?\s+(?:\d+|[IVXLC]+|[A-Z])\b";
pub fn parallel_part(ir: &Ir, t: NId, top: &[NId]) -> R<bool> {
    let re = re_lit(PRX)?;
    let pw = match match_re(&re, txt(ir, t)?)? {
        Some(m) => m,
        None => return Ok(false),
    };
    let g = py_lower(pw.groups[1].as_ref().unwrap())?;
    for &x in top {
        if let Some(m) = match_re(&re, txt(ir, x)?)? {
            if py_lower(m.groups[1].as_ref().unwrap())? == g {
                return Ok(true);
            }
        }
    }
    Ok(false)
}
fn wk(x: &str) -> R<Option<String>> {
    match m_match(hrx(H::_WORDNUM_RX), &nsp(x))? {
        Some(m) => Ok(Some(py_lower(m.groups[1].as_ref().unwrap())?)),
        None => Ok(None),
    }
}
pub fn rule_titlelead(cx: &mut Cx, heads: &[NId], cfg: Cfg) -> R<()> {
    if cfg.slides_or_nonflow(&cx.ir)? {
        return Ok(());
    }
    let tl1 = cx.hc.on_cfg("tl1")?;
    let f3 = cfg.fmt_in(&cx.ir, &["docx", "doc", "rtf"])?;
    if heads.len() < (if tl1 && f3 { 2 } else { 3 }) {
        return Ok(());
    }
    let t = heads[0];
    let rest = &heads[1..];
    if cx.ir.gtruthy(t, crate::tir::sym::sym("_firstsec")) {
        let face = |cx: &Cx, b: NId| -> R<(i64, bool)> {
            let z = match sget(&cx.ir, b, STYLE, SIZE)? {
                Some(v) if cx.ir.truthy(v) => numf(v)?,
                _ => 0.0,
            };
            Ok(((z * 10.0).round_ties_even() as i64, sget(&cx.ir, b, STYLE, BOLD)?.map_or(false, |v| cx.ir.truthy(v))))
        };
        let ft = face(cx, t)?;
        for &b in rest {
            if face(cx, b)? == ft {
                let l = lvl(&cx.ir, b)?;
                set_lv(cx, t, l)?;
                break;
            }
        }
        return Ok(());
    }
    let mut m = i64::MAX;
    for &b in rest {
        m = m.min(lvl(&cx.ir, b)?);
    }
    let tlv = lvl(&cx.ir, t)?;
    if tlv <= m || m != 1 {
        return Ok(());
    }
    let tk = nk0(txt_or(&cx.ir, t)?)?;
    if let Some(tk) = tk {
        for &b in rest {
            if nk0(txt_or(&cx.ir, b)?)? == Some(tk) {
                return Ok(());
            }
        }
    }
    let tsz = size_or0(&cx.ir, t)?;
    let mut top: Vec<f64> = vec![];
    let mut top_b: Vec<NId> = vec![];
    for &b in rest {
        if lvl(&cx.ir, b)? == 1 {
            top.push(size_or0(&cx.ir, b)?);
            top_b.push(b);
        }
    }
    let nbig = top.iter().filter(|x| **x > tsz + 0.4).count();
    let f_od = cfg.fmt_in(&cx.ir, &["odt", "docx"])?;
    let minor = cx.hc.on_cfg("tlbig2")? && f_od && 3 * nbig <= top.len() && src_in(&src(&cx.ir, t)?, &SRC3) && {
        if top.is_empty() {
            return bail("sorted(top)[..] empty");
        }
        let mut s = top.clone();
        s.sort_by(|a, b| a.partial_cmp(b).unwrap());
        tsz >= s[top.len() / 2] - 0.4
    };
    let one = cx.hc.on_cfg("tl1")? && f3 && (1..=2).contains(&top.len());
    if one {
        for &b_ in &top_b {
            let kk = nk0(txt_or(&cx.ir, b_)?)?;
            if let Some(kk) = kk {
                for &x in rest {
                    if nk0(txt_or(&cx.ir, x)?)? == Some(kk) && lvl(&cx.ir, x)? > 1 {
                        return Ok(());
                    }
                }
            }
        }
    }
    let mx = top.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
    if tsz != 0.0 && !top.is_empty() && tsz < mx - 0.4 && !minor && !one && !(cx.hc.on_cfg("tlbig")? && f_od) {
        return Ok(());
    }
    if top.len() < 3 && !one {
        return Ok(());
    }
    let ttxt = nsp(txt_or(&cx.ir, t)?);
    if rx::is_match(hrx(H::_CONTENTS_RX), &ttxt)? {
        return Ok(());
    }
    if let Some(wt) = wk(&ttxt)? {
        for &b in rest {
            if wk(txt_or(&cx.ir, b)?)? == Some(wt.clone()) {
                return Ok(());
            }
        }
    }
    let mn = top.iter().cloned().fold(f64::INFINITY, f64::min);
    if !bold(&cx.ir, t)? && tsz != 0.0 && !top.is_empty() && tsz <= mn + 0.4 && !cx.ir.gtruthy(t, OUTLINE) {
        return Ok(());
    }
    set_lv(cx, t, 1)?;
    for &b in rest {
        let l = lvl(&cx.ir, b)?;
        set_lv(cx, b, std::cmp::min(lim(), l + 1))?;
    }
    Ok(())
}

pub fn rule_titlemerge(cx: &mut Cx, heads: &[NId], paras: &[NId], cfg: Cfg) -> R<()> {
    let k = ks();
    if cfg.slides_or_nonflow(&cx.ir)? || heads.len() < 2 {
        return Ok(());
    }
    let a = heads[0];
    let mut b = heads[1];
    let pos = pos_map(paras);
    if cx.hc.on_cfg("tmerge3")? && lvl(&cx.ir, a)? == 1 && pos.get(&a).map_or(false, |_| true) && pos[&a] + 1 < paras.len() {
        let nb = paras[pos[&a] + 1];
        if nb != b && !is_head(&cx.ir, nb) && t_eq(&cx.ir, &Val::Node(nb), "p")? && !cx.ir.gtruthy(nb, LIST) && size_truthy(&cx.ir, nb)?.is_some() {
            b = nb;
        }
    }
    if lvl(&cx.ir, a)? != 1 || (is_head(&cx.ir, b) && lvl(&cx.ir, b)? != 1) {
        return Ok(());
    }
    let pb = pos.get(&b).map(|x| *x as i64).unwrap_or(-9);
    let pa = pos.get(&a).map(|x| *x as i64).unwrap_or(0);
    if pb - pa != 1 {
        return Ok(());
    }
    let gap = with_ht(|h| -> Option<(usize, usize)> {
        if !h.seq.is_empty() {
            if let (Some(&ia), Some(&ib)) = (h.seqpos.get(&a), h.seqpos.get(&b)) {
                return Some((ia, ib));
            }
        }
        None
    });
    if let Some((ia, ib)) = gap {
        let seq: Vec<NId> = with_ht(|h| if ia + 1 < ib { h.seq[ia + 1..ib.min(h.seq.len())].to_vec() } else { vec![] });
        for x in seq {
            if !t_eq(&cx.ir, &Val::Node(x), "p")? {
                return Ok(());
            }
        }
    }
    if cx.ir.gtruthy(a, OUTLINE) || cx.ir.gtruthy(b, OUTLINE) || cx.ir.gtruthy(b, k.nomerge) || cx.ir.gtruthy(b, k.grp) || cx.ir.gtruthy(a, crate::tir::sym::sym("_alone")) {
        return Ok(());
    }
    let sa_size = sget(&cx.ir, a, STYLE, SIZE)?.cloned();
    let sa_truthy = sa_size.as_ref().map_or(false, |v| cx.ir.truthy(v));
    if !sa_truthy {
        return Ok(());
    }
    let sa = numf(sa_size.as_ref().unwrap())?;
    let sb_raw = sget(&cx.ir, b, STYLE, SIZE)?;
    let sb = match sb_raw {
        None => 0.0,
        Some(v) => numf(v)?,
    };
    if (sa - sb).abs() > 0.3 || bold(&cx.ir, a)? != bold(&cx.ir, b)? {
        return Ok(());
    }
    {
        let (fa, fb) = (sget(&cx.ir, a, STYLE, FONT)?, sget(&cx.ir, b, STYLE, FONT)?);
        if let (Some(x), Some(y)) = (fa, fb) {
            if cx.ir.truthy(x) && cx.ir.truthy(y) && !cx.ir.eq(x, y) {
                return Ok(());
            }
        }
    }
    let ta = strip(txt_or(&cx.ir, a)?).to_string();
    let tb = strip(txt_or(&cx.ir, b)?).to_string();
    let ell = cx.hc.on_cfg("tmerge2")? && (rx::is_search(hrx(16), &ta)? || m_match(hrx(17), &tb)?.is_some());
    if ta.is_empty()
        || tb.is_empty()
        || (rx::is_search(hrx(H::SENT_END), rstrip_bang(&ta))? && !ell)
        || clen(&ta) + clen(&tb) > 150
        || rx::is_search(hrx(18), &tb)?
        || nk0(&tb)?.is_some()
        || nk0(&ta)?.is_some()
    {
        return Ok(());
    }
    if cx.hc.on("titletoc")? && crate::tir::p1_title::contents_title(&tb)? {
        return Ok(());
    }
    if cx.hc.on_cfg("mirrorhead")? && script_flip(&ta, &tb) {
        return Ok(());
    }
    if cx.hc.on_cfg("r13guards")? && (rx::is_match(srx(S::ATTACH_RE), &ta)? || rx::is_match(srx(S::ATTACH_RE), &tb)?) {
        return Ok(());
    }
    let b_head = is_head(&cx.ir, b);
    if !b_head {
        let mut others: Vec<f64> = vec![];
        for &x in paras {
            if x != a && x != b && t_eq(&cx.ir, &Val::Node(x), "p")? {
                others.push(num_or0(&cx.ir, sget_strict(&cx.ir, x, STYLE, SIZE)?)?);
            }
        }
        let mx = others.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
        if !bold(&cx.ir, a)? && !(!others.is_empty() && sa > mx + 0.3) {
            return Ok(());
        }
    }
    let fmt_odt = cfg.fmt_is(&cx.ir, "odt")?;
    if cx.hc.on_cfg("orgmast")? && fmt_odt && t2p_ok(&ta, &tb)? && org_line(&ta, &tb)? && !b_head && is_none_key(&cx.ir, b, OUTLINE) && is_none_key(&cx.ir, b, k.inh_outline) {
        set_lv(cx, a, 0)?;
        set_lv(cx, b, 1)?;
        return Ok(());
    }
    if cx.hc.on_cfg("title2p")? && fmt_odt && t2p_ok(&ta, &tb)? && is_none_key(&cx.ir, b, OUTLINE) && is_none_key(&cx.ir, b, k.inh_outline) && {
        let mut any = false;
        for &x in paras {
            if eq_int(&cx.ir, x, OUTLINE, 1) || eq_int(&cx.ir, x, k.inh_outline, 1) {
                any = true;
                break;
            }
        }
        any
    } {
        cx.ir.set(b, ROLE, vstr("paragraph"));
        cx.ir.pop(b, LEVEL);
        cx.ir.set(b, k.t2p, Val::Bool(true));
        return Ok(());
    }
    if cx.hc.on_cfg("hwpsub2")? && cfg.fmt_in(&cx.ir, &["hwp", "hwpx"])? {
        cx.ir.set(b, ROLE, vstr("paragraph"));
        cx.ir.pop(b, LEVEL);
        cx.ir.set(b, k.t2p, Val::Bool(true));
        return Ok(());
    }
    cx.ir.set(a, TEXT, vstr(&format!("{} {}", ta, tb)));
    cx.ir.set(b, TEXT, vstr(""));
    cx.ir.set(b, ROLE, vstr("paragraph"));
    cx.ir.pop(b, LEVEL);
    Ok(())
}

pub fn rule_leadtitle(cx: &mut Cx, heads: &[NId], paras: &[NId], cfg: Cfg) -> R<()> {
    let k = ks();
    if cfg.slides_or_nonflow(&cx.ir)? || heads.len() < 2 {
        return Ok(());
    }
    let t = heads[0];
    let rest = &heads[1..];
    let tl = lvl(&cx.ir, t)?;
    if tl < 2 {
        return Ok(());
    }
    let pos = pos_map(paras);
    let p0 = pos.get(&t).copied().unwrap_or(0);
    let mut pre: Vec<NId> = vec![];
    for &x in &paras[..p0] {
        if has_char_w(txt_or(&cx.ir, x)?)? {
            pre.push(x);
        }
    }
    if cx.hc.on_cfg("mastjoin")? {
        pre.retain(|x| !cx.ir.gtruthy(*x, MASTHEAD));
    }
    if !pre.is_empty() {
        let mut ok = cx.hc.on_cfg("leadtitle3")? && pre.len() <= 2;
        if ok {
            for &x in &pre {
                let tx = txt_or(&cx.ir, x)?;
                if !t_eq(&cx.ir, &Val::Node(x), "p")? || tx.split(is_space).filter(|w| !w.is_empty()).count() > 6 || rx::is_search(hrx(20), tx)? {
                    ok = false;
                    break;
                }
            }
        }
        if !ok {
            return Ok(());
        }
    }
    let ttxt = nsp(txt_or(&cx.ir, t)?);
    if rx::is_match(hrx(H::_CONTENTS_RX), &ttxt)? || nk0(&ttxt)?.is_some() || clen(&ttxt) > 150 {
        return Ok(());
    }
    let mut above: Vec<NId> = vec![];
    for &b in rest {
        if lvl(&cx.ir, b)? < tl {
            above.push(b);
        }
    }
    if !above.is_empty() {
        let n0 = pos.get(&t).map(|x| *x as i64).unwrap_or(0);
        for &b in &above {
            if pos.get(&b).map(|x| *x as i64).unwrap_or(1_000_000) - n0 <= 12 {
                return Ok(());
            }
        }
        let mut any_eq = false;
        for &b in rest {
            if lvl(&cx.ir, b)? == tl {
                any_eq = true;
                break;
            }
        }
        if !any_eq {
            for &b in rest {
                let l = lvl(&cx.ir, b)?;
                if l > tl {
                    set_lv(cx, b, std::cmp::max(2, l - (tl - 1)))?;
                }
            }
        }
        set_lv(cx, t, 1)?;
        cx.ir.set(t, k.lt, Val::Bool(true));
        return Ok(());
    }
    let mut same = false;
    for &b in rest {
        if lvl(&cx.ir, b)? == tl {
            same = true;
            break;
        }
    }
    if !same {
        for &b in rest {
            let l = lvl(&cx.ir, b)?;
            set_lv(cx, b, std::cmp::max(2, l - (tl - 1)))?;
        }
    }
    set_lv(cx, t, 1)?;
    Ok(())
}

type Face = (f64, bool, Option<Rc<str>>);
fn face(ir: &Ir, b: NId) -> R<Face> {
    let sz = size_or0(ir, b)?;
    Ok((round1(sz)?, bold(ir, b)?, src(ir, b)?))
}
fn size_raw(ir: &Ir, b: NId) -> R<Option<f64>> {
    size_truthy(ir, b)
}
pub fn rule_titleshift(cx: &mut Cx, heads: &[NId], cfg: Cfg, paras: Option<&[NId]>) -> R<()> {
    let k = ks();
    if cfg.slides_or_nonflow(&cx.ir)? || heads.len() < 2 {
        return Ok(());
    }
    let t = heads[0];
    if lvl(&cx.ir, t)? != 1 || cx.ir.gtruthy(t, k.lt) {
        return Ok(());
    }
    let rest = &heads[1..];
    let mut first: Option<usize> = None;
    for (i, &b) in rest.iter().enumerate() {
        if lvl(&cx.ir, b)? == 1 {
            first = Some(i);
            break;
        }
    }
    let first = match first {
        Some(f) => f,
        None => return Ok(()),
    };
    let mut top: Vec<NId> = vec![];
    for &b in rest {
        if lvl(&cx.ir, b)? == 1 {
            top.push(b);
        }
    }
    if let Some(tk) = nk0(txt_or(&cx.ir, t)?)? {
        for &b in &top {
            if nk0(txt_or(&cx.ir, b)?)? == Some(tk) {
                return Ok(());
            }
        }
    }
    if cx.ir.gtruthy(t, crate::tir::sym::sym("_firstsec")) && !(cx.hc.on_cfg("onetitle")? && parallel_part(&cx.ir, t, &top)?) {
        return Ok(());
    }
    if cx.hc.on_cfg("onetitle")? && parallel_part(&cx.ir, t, &top)? {
        return Ok(());
    }
    let tsz_o = size_raw(&cx.ir, t)?;
    let tsz = tsz_o.unwrap_or(0.0);
    let mut szs: Vec<Option<f64>> = vec![];
    for &b in &top {
        szs.push(size_raw(&cx.ir, b)?);
    }
    let larger = tsz_o.is_some() && szs.iter().all(|z| matches!(z, Some(z) if *z < tsz - 0.4));
    let mut has_kids = false;
    for &b in &rest[..first] {
        if lvl(&cx.ir, b)? >= 2 {
            has_kids = true;
            break;
        }
    }
    let mut lead = false;
    if let Some(ps) = paras {
        if cx.hc.on_cfg("tslead")? {
            let pos = pos_map(ps);
            let n0 = pos.get(&t).copied().unwrap_or(0);
            let mut any = false;
            for &x in &ps[..n0] {
                if !has_char_w(txt_or(&cx.ir, x)?)? || is_head(&cx.ir, x) || cx.ir.gtruthy(x, LIST) {
                    continue;
                }
                if cx.hc.on_cfg("r15chrome")? {
                    if let Some(Val::Str(r)) = cx.ir.get(x, ROLE) {
                        if ["header", "footer", "page_header", "page_footer"].contains(&&**r) {
                            continue;
                        }
                    }
                }
                if cx.ir.gtruthy(x, k.fhdr) && cx.hc.on_cfg("fhdr")? {
                    continue;
                }
                any = true;
                break;
            }
            lead = !any;
            if lead && tsz_o.is_some() && szs.iter().any(|z| matches!(z, Some(z) if *z > tsz + 0.4)) {
                lead = false;
            }
            if lead && cx.hc.on_cfg("r13guards")? {
                let _ = sub_of(&cx.ir, t, STYLE)?;
                if rx::is_full(hrx(21), strip(txt(&cx.ir, t)?))? {
                    lead = false;
                }
            }
        }
    }
    let fmt_odt = cfg.fmt_is(&cx.ir, "odt")?;
    if !(larger || has_kids || lead) && cx.hc.on_cfg("r152Atsodt")? && fmt_odt && lvl(&cx.ir, rest[0])? == 1 && first == 0 && rest.len() > 1 && lvl(&cx.ir, rest[1])? >= 2 && tsz_o.is_some() {
        let r0s = size_strict0(&cx.ir, rest[0])?;
        if r0s > tsz + 0.4 && src_in(&src(&cx.ir, rest[0])?, &SRC3) {
            txt(&cx.ir, rest[0])?;
            txt(&cx.ir, t)?;
            lead = true;
        }
    }
    if !(larger || has_kids || lead) {
        return Ok(());
    }
    let mut peers: Vec<Face> = vec![];
    if cx.hc.on_cfg("tspeer")? {
        for &b in &rest[..first] {
            if lvl(&cx.ir, b)? == 2 && size_truthy(&cx.ir, b)?.is_some() {
                peers.push(face(&cx.ir, b)?);
            }
        }
    }
    let face_in = |ir: &Ir, b: NId, peers: &Vec<Face>| -> R<bool> {
        let f = face(ir, b)?;
        Ok(peers.iter().any(|p| p.0 == f.0 && p.1 == f.1 && p.2 == f.2))
    };
    let (mut on, mut hold): (bool, Option<i64>) = (false, None);
    let mut ts2 = cx.hc.on_cfg("tsface2")? && cfg.fmt_in(&cx.ir, &["odt", "docx"])? && tsz_o.is_some();
    let tb = bold(&cx.ir, t)?;
    let tund = match sget(&cx.ir, t, STYLE, k.underline)? {
        Some(v) => cx.ir.truthy(v),
        None => false,
    };
    let mut faceon = false;
    let fcs = |ir: &Ir, x: NId| -> R<bool> {
        match size_truthy(ir, x)? {
            None => Ok(false),
            Some(xs) => {
                if xs > tsz + 0.4 {
                    return Ok(true);
                }
                if (xs - tsz).abs() > 0.4 || bold(ir, x)? != tb {
                    return Ok(false);
                }
                let xu = match sget(ir, x, STYLE, k.underline)? {
                    Some(v) => ir.truthy(v),
                    None => false,
                };
                Ok(xu == tund)
            }
        }
    };
    if ts2 {
        let mut nface = 0;
        for &b in &top {
            if src_in(&src(&cx.ir, b)?, &SRC3) && fcs(&cx.ir, b)? {
                nface += 1;
            }
        }
        let fs_size = size_or0(&cx.ir, rest[first])?;
        let mut big = false;
        for &b in &top {
            if src_in(&src(&cx.ir, b)?, &SRC3) && size_strict0(&cx.ir, b)? > tsz + 0.4 {
                big = true;
                break;
            }
        }
        if !big && nface >= 1 && fcs(&cx.ir, rest[first])? && (fs_size - tsz).abs() <= 0.4 {
            let mut cond = false;
            if cx.hc.on_cfg("tsface3")? {
                let mut any_small = false;
                for &b in &top {
                    if src_in(&src(&cx.ir, b)?, &SRC3) {
                        let s = size_strict0(&cx.ir, b)?;
                        if 0.0 < s && s < tsz - 0.4 {
                            any_small = true;
                            break;
                        }
                    }
                }
                if any_small {
                    let mut dup3 = false;
                    for &b in &top[1..] {
                        let nb = norm_of(&cx.ir, b)?;
                        let mut c = 0;
                        for &x in heads {
                            if norm_of(&cx.ir, x)? == nb {
                                c += 1;
                            }
                        }
                        if c >= 3 {
                            dup3 = true;
                            break;
                        }
                    }
                    cond = !dup3;
                }
            }
            if cond {
                txt(&cx.ir, rest[first])?;
                txt(&cx.ir, t)?;
            } else {
                ts2 = false;
            }
        }
    }
    for (bi, &b) in rest.iter().enumerate() {
        if ts2 && !faceon && lvl(&cx.ir, b)? == 1 && src_in(&src(&cx.ir, b)?, &SRC3) && size_truthy(&cx.ir, b)?.is_some() && bi >= first {
            if fcs(&cx.ir, b)? {
                faceon = true;
                txt(&cx.ir, b)?;
                txt(&cx.ir, t)?;
                txt(&cx.ir, rest[first])?;
            }
        }
        if faceon {
            continue;
        }
        let bl = lvl(&cx.ir, b)?;
        if bl == 1 {
            on = true;
            hold = None;
        } else if on && hold.map_or(false, |h| bl > h) {
            continue;
        } else if on && bl >= 2 && face_in(&cx.ir, b, &peers)? {
            hold = Some(bl);
            cx.ir.set(b, k.tspeer, Val::Bool(true));
            continue;
        } else {
            hold = None;
        }
        if on {
            txt(&cx.ir, t)?;
            set_lv(cx, b, std::cmp::min(lim(), bl + 1))?;
        }
    }
    Ok(())
}

pub fn rule_onetitle(cx: &mut Cx, heads: &[NId], cfg: Cfg) -> R<()> {
    let k = ks();
    if cfg.slides(&cx.ir) || !cfg.fmt_in(&cx.ir, &["odt", "docx"])? || heads.len() < 2 {
        return Ok(());
    }
    let t = heads[0];
    if lvl(&cx.ir, t)? != 1 {
        return Ok(());
    }
    let mut top: Vec<NId> = vec![];
    for &b in &heads[1..] {
        if lvl(&cx.ir, b)? == 1 {
            top.push(b);
        }
    }
    if top.is_empty() {
        return Ok(());
    }
    let mut first = 0usize;
    for (i, &b) in heads[1..].iter().enumerate() {
        if lvl(&cx.ir, b)? == 1 {
            first = i;
            break;
        }
    }
    let tsz = size_truthy(&cx.ir, t)?;
    let mut larger = tsz.is_some();
    if larger {
        let ts = tsz.unwrap();
        for &b in &top {
            match size_truthy(&cx.ir, b)? {
                Some(z) if z < ts - 0.4 => {}
                _ => {
                    larger = false;
                    break;
                }
            }
        }
    }
    let mut kids = false;
    for &b in &heads[1..1 + first] {
        if lvl(&cx.ir, b)? >= 2 {
            kids = true;
            break;
        }
    }
    if !(larger || kids) {
        return Ok(());
    }
    if let Some(tk) = nk0(txt_or(&cx.ir, t)?)? {
        for &b in &top {
            if nk0(txt_or(&cx.ir, b)?)? == Some(tk) {
                return Ok(());
            }
        }
    }
    if parallel_part(&cx.ir, t, &top)? {
        return Ok(());
    }
    let tn = py_lower(strip(&sub_all(hrx(5), txt(&cx.ir, t)?, " ")?))?;
    for &b in &top {
        if py_lower(strip(&sub_all(hrx(5), txt(&cx.ir, b)?, " ")?))? == tn {
            return Ok(());
        }
    }
    if cfg.fmt_is(&cx.ir, "odt")? && is_none_key(&cx.ir, t, OUTLINE) && is_none_key(&cx.ir, t, k.inh_outline) {
        let mut any = false;
        for &b in heads {
            if eq_int(&cx.ir, b, OUTLINE, 1) || eq_int(&cx.ir, b, k.inh_outline, 1) {
                any = true;
                break;
            }
        }
        if !any {
            return Ok(());
        }
    }
    let mut on = false;
    for &b in &heads[1..] {
        let l = lvl(&cx.ir, b)?;
        if l == 1 {
            on = true;
        }
        if on {
            txt(&cx.ir, t)?;
            set_lv(cx, b, std::cmp::min(lim(), l + 1))?;
        }
    }
    Ok(())
}

pub fn rule_noticetitle(cx: &mut Cx, paras: &[NId]) -> R<()> {
    let k = ks();
    for i in 0..paras.len().min(8) {
        let b = paras[i];
        let t = strip(txt_or(&cx.ir, b)?).to_string();
        if clen(&t) > 70 || !rx::is_search(hrx(H::_NOTICE_NO), &t)? {
            continue;
        }
        if is_head(&cx.ir, b) && (!is_none_key(&cx.ir, b, OUTLINE) || nk0(&t)?.is_some()) {
            continue;
        }
        let mut rest: Vec<NId> = vec![];
        for &x in &paras[i + 1..(i + 6).min(paras.len())] {
            if !strip(txt_or(&cx.ir, x)?).is_empty() {
                rest.push(x);
            }
        }
        if rest.is_empty() {
            return Ok(());
        }
        let p = rest[0];
        let pt = strip(txt_or(&cx.ir, p)?).to_string();
        if clen(&pt) > 80 || rx::is_search(hrx(23), &pt)? || pt.contains("함에 있어") || pt.contains('\n') || nk0(&pt)?.is_some() || rx::is_match(srx(S::BULLET_RE), &pt)? || rx::is_full(hrx(24), &pt)? {
            return Ok(());
        }
        if is_head(&cx.ir, p) && (!is_none_key(&cx.ir, p, OUTLINE) || !is_none_key(&cx.ir, p, k.inh_outline)) {
            return Ok(());
        }
        let was_h1 = is_head(&cx.ir, p) && eq_int(&cx.ir, p, LEVEL, 1);
        if is_head(&cx.ir, b) {
            set_lv(cx, b, 0)?;
            cx.ir.set(b, k.parenp, Val::Bool(true));
        }
        set_lv(cx, p, 1)?;
        if was_h1 {
            return Ok(());
        }
        if rest.len() > 1 {
            let q = rest[1];
            let qt = strip(txt_or(&cx.ir, q)?).to_string();
            if is_head(&cx.ir, q) && eq_int(&cx.ir, q, LEVEL, 1) && is_none_key(&cx.ir, q, OUTLINE) && is_none_key(&cx.ir, q, k.inh_outline) && nk0(&qt)?.is_none() && !rx::is_match(srx(S::BULLET_RE), &qt)? {
                set_lv(cx, q, 0)?;
            }
        }
        return Ok(());
    }
    Ok(())
}

fn all_blocks(cx: &Cx, cfg: Cfg) -> R<Vec<NId>> {
    match cfg.get(&cx.ir, ks().all_blocks) {
        None | Some(Val::None) => Ok(vec![]),
        Some(Val::List(l)) => cx.ir.nodes_of(*l),
        _ => bail("_all_blocks type"),
    }
}
pub fn rule_front(cx: &mut Cx, heads: &[NId], cfg: Cfg) -> R<()> {
    let k = ks();
    if cfg.slides_or_nonflow(&cx.ir)? || heads.len() < 4 {
        return Ok(());
    }
    let t = heads[0];
    if lvl(&cx.ir, t)? != 1 {
        return Ok(());
    }
    for &b in &heads[1..] {
        if lvl(&cx.ir, b)? == 1 {
            return Ok(());
        }
    }
    let allb = all_blocks(cx, cfg)?;
    let pos = pos_map(&allb);
    if !pos.contains_key(&t) {
        return Ok(());
    }
    let hid: HashSet<NId> = heads.iter().copied().collect();
    let has_body = |ir: &Ir, h: NId, nxt: Option<NId>| -> R<bool> {
        let i = match pos.get(&h) {
            Some(i) => *i,
            None => return Ok(true),
        };
        let j = match nxt {
            Some(n) => pos.get(&n).copied().unwrap_or(allb.len()),
            None => allb.len(),
        };
        if i + 1 < j {
            for &x in &allb[i + 1..j] {
                if hid.contains(&x) || ir.gtruthy(x, k.t2p) {
                    continue;
                }
                let is_p = matches!(ir.get(x, T), Some(Val::Str(s)) if &**s == "p");
                if !is_p || has_char_w(txt_or(ir, x)?)? {
                    return Ok(true);
                }
            }
        }
        Ok(false)
    };
    let tn = norm_of(&cx.ir, t)?;
    let mut front: Vec<NId> = vec![];
    for kk in 1..heads.len() {
        let h = heads[kk];
        let nxt = if kk + 1 < heads.len() { Some(heads[kk + 1]) } else { None };
        let tx = txt(&cx.ir, h)?.to_string();
        if nk0(&tx)?.is_some() || tx.split(is_space).filter(|x| !x.is_empty()).count() > 10 {
            break;
        }
        if rx::is_match(hrx(26), &tx)? {
            break;
        }
        if norm(&tx)? == tn && kk <= 3 && cx.hc.on_cfg("front_dup")? {
            front.push(h);
            continue;
        }
        if has_body(&cx.ir, h, nxt)? || has_body(&cx.ir, heads[kk - 1], Some(h))? {
            if front.last() == Some(&heads[kk - 1]) && cx.hc.on_cfg("hwpfront2")? && cfg.fmt_in(&cx.ir, &["hwp", "hwpx"])? && !has_body(&cx.ir, heads[kk - 1], Some(h))? && !rx::is_search(hrx(27), &tx)? && clen(&tx) <= 60 && nxt.is_some() && nk0(txt(&cx.ir, nxt.unwrap())?)?.is_some() && heads.len() - kk - 1 >= 3 {
                let fa = size_truthy(&cx.ir, heads[kk - 1])?;
                if let Some(fa) = fa {
                    let fb = size_strict0(&cx.ir, h)?;
                    if (fa - fb).abs() <= 0.3 && bold(&cx.ir, heads[kk - 1])? == bold(&cx.ir, h)? {
                        cx.ir.set(h, k.front2, Val::Bool(true));
                        front.push(h);
                        continue;
                    }
                }
            }
            break;
        }
        front.push(h);
    }
    if !front.is_empty() && norm(txt(&cx.ir, *front.last().unwrap())?)? != tn {
        let stop = heads[1..].iter().copied().find(|h| !front.contains(h));
        let mut cleared = false;
        if let Some(stop) = stop {
            if cx.hc.on_cfg("frontol")? && cx.ir.gtruthy(stop, OUTLINE) && front.iter().all(|f| cx.ir.gtruthy(*f, OUTLINE)) {
                let mut seq2: Vec<NId> = front[1..].to_vec();
                seq2.push(stop);
                let mut all_lt = true;
                for (a, b2) in front.iter().zip(seq2.iter()) {
                    let (x, y) = (cx.ir.req(*a, OUTLINE)?.clone(), cx.ir.req(*b2, OUTLINE)?.clone());
                    let (x, y) = (numf(&x)?, numf(&y)?);
                    if !(x < y) {
                        all_lt = false;
                        break;
                    }
                }
                if all_lt {
                    front.clear();
                    cleared = true;
                }
            }
            if !cleared && lvl(&cx.ir, stop)? > lvl(&cx.ir, *front.last().unwrap())? && !cx.ir.gtruthy(*front.last().unwrap(), k.front2) {
                front.pop();
            }
        }
    }
    let rest: Vec<NId> = heads[1..].iter().copied().filter(|b| !front.contains(b)).collect();
    if front.is_empty() || rest.len() < 3 {
        return Ok(());
    }
    for &f in &front {
        set_lv(cx, f, 0)?;
    }
    let mut ml = i64::MAX;
    for &b in &rest {
        ml = ml.min(lvl(&cx.ir, b)?);
    }
    if ml > 2 {
        for &b in &rest {
            let l = lvl(&cx.ir, b)?;
            set_lv(cx, b, std::cmp::max(2, l - (ml - 2)))?;
        }
    }
    Ok(())
}

fn ins_after(cx: &mut Cx, bl: LId, t: NId, nb: NId) -> R<bool> {
    let items = cx.ir.list(bl).clone();
    for (i, xv) in items.iter().enumerate() {
        let x = node(xv)?;
        if x == t {
            cx.ir.touch_list(bl);
            cx.ir.lists[bl as usize].v.insert(i + 1, Val::Node(nb));
            return Ok(true);
        }
        if matches!(cx.ir.get(x, T), Some(Val::Str(s)) if &**s == "box") {
            let kids = match cx.ir.get(x, KIDS) {
                None => None,
                Some(Val::List(l)) => Some(*l),
                _ => return bail("kids type"),
            };
            if let Some(kl) = kids {
                if ins_after(cx, kl, t, nb)? {
                    return Ok(true);
                }
            }
        }
    }
    Ok(false)
}
pub fn rule_fieldtitle(cx: &mut Cx, paras: &[NId], cfg: Cfg) -> R<()> {
    let k = ks();
    if cfg.slides(&cx.ir) || !cfg.fmt_in(&cx.ir, &["hwp", "hwpx"])? {
        return Ok(());
    }
    let mut hits: Vec<usize> = vec![];
    for (n, &b) in paras.iter().take(60).enumerate() {
        if m_match(hrx(H::_FIELDTITLE), txt_or(&cx.ir, b)?)?.is_some() {
            hits.push(n);
        }
    }
    if hits.len() != 1 || hits[0] >= 15 {
        return Ok(());
    }
    let n = hits[0];
    let t = paras[n];
    let ttext = cx.ir.req_str(t, TEXT)?.to_string();
    let body = m_match(hrx(H::_FIELDTITLE), &ttext)?.unwrap().groups[1].clone().unwrap();
    if rx::findall_count(hrx(13), &body)? < 8 {
        return Ok(());
    }
    let before: Vec<NId> = paras[..n].iter().copied().filter(|b| is_head(&cx.ir, *b)).collect();
    for &b in &before {
        if lvl(&cx.ir, b)? >= 2 {
            return Ok(());
        }
    }
    if is_head(&cx.ir, t) && lvl(&cx.ir, t)? == 1 {
        return Ok(());
    }
    for &b in &before {
        let tb = sub_all(hrx(29), txt(&cx.ir, b)?, "")?;
        if clen(&tb) > 12 || rx::is_search(hrx(30), &tb)? {
            return Ok(());
        }
    }
    for &b in &before {
        txt(&cx.ir, t)?;
        set_lv(cx, b, 0)?;
    }
    let mut lines: Vec<String> = ttext.split('\n').filter(|x| !strip(x).is_empty()).map(|x| x.to_string()).collect();
    let mut tail: Option<String> = None;
    if lines.len() >= 2 && rx::is_match(hrx(31), lines.last().unwrap())? {
        let mut kidx = None;
        for i in 1..lines.len() {
            if rx::is_match(hrx(31), &lines[i])? {
                kidx = Some(i);
                break;
            }
        }
        let kk = kidx.unwrap();
        tail = Some(lines[kk..].join("\n"));
        lines.truncate(kk);
    }
    cx.ir.set(t, TEXT, vstr(&nsp(&lines.join(" "))));
    set_lv(cx, t, 1)?;
    if let Some(tail) = tail {
        if !tail.is_empty() {
            let skip = [ROLE, LEVEL, TEXT, OUTLINE];
            let items: Vec<(Sym, Val)> = cx.ir.nodes[t as usize].items.iter().filter(|(kk, _)| !skip.contains(kk)).cloned().collect();
            let tt = cx.ir.req(t, T)?.clone();
            let nb = cx.ir.new_node(items);
            cx.ir.set(nb, T, tt);
            cx.ir.set(nb, ROLE, vstr("paragraph"));
            cx.ir.set(nb, TEXT, vstr(&tail));
            let bl = match cfg.get(&cx.ir, k.blocks) {
                Some(Val::List(l)) => Some(*l),
                None | Some(Val::None) => None,
                _ => return bail("_blocks type"),
            };
            if let Some(bl) = bl {
                ins_after(cx, bl, t, nb)?;
            }
        }
    }
    Ok(())
}

pub fn rule_masthead(cx: &mut Cx, paras: &[NId], heads: &[NId], cfg: Cfg) -> R<()> {
    let k = ks();
    if cfg.slides_or_nonflow(&cx.ir)? || heads.len() < 2 {
        return Ok(());
    }
    let (a, b) = (heads[0], heads[1]);
    if cx.ir.gtruthy(a, crate::tir::sym::sym("_decltitle")) || cx.ir.gtruthy(a, k.formtitle) {
        return Ok(());
    }
    if cx.hc.on("mastown")? {
        if nk0(txt_or(&cx.ir, b)?)?.is_some() {
            return Ok(());
        }
        let seq = with_ht(|h| h.seq.clone());
        if !seq.is_empty() && crate::tir::fam_f3::own_text_sibling(cx, a, b, &seq)? {
            return Ok(());
        }
    }
    let m2 = cx.hc.on_cfg("mast2")?;
    let (la, lb) = (lvl(&cx.ir, a)?, lvl(&cx.ir, b)?);
    if m2 && la <= 2 && lb <= 2 && !(la == 1 && lb == 1) {
        let ta = sub_all(hrx(29), txt(&cx.ir, a)?, "")?;
        let tb = sub_all(hrx(29), txt(&cx.ir, b)?, "")?;
        let mut pos: HashMap<NId, usize> = HashMap::new();
        let mut n = 0usize;
        for &x in paras {
            if cx.ir.gtruthy(x, k.grp) && cx.hc.on_cfg("hwpgrp")? {
                continue;
            }
            pos.insert(x, n);
            n += 1;
        }
        let ok = !ta.is_empty()
            && clen(&ta) <= 12
            && !rx::is_search(hrx(32), &ta)?
            && !(cx.hc.on_cfg("brktab")? && rx::is_search(hrx(33), &ta)?)
            && (clen(&tb) as f64) >= f64::max(10.0, 2.5 * clen(&ta) as f64)
            && pos.get(&b).map(|x| *x as i64).unwrap_or(1_000_000) - pos.get(&a).map(|x| *x as i64).unwrap_or(0) <= 40
            && !cx.ir.gtruthy(a, OUTLINE)
            && !(la == 2 && lb == 2)
            && !(cx.hc.on_cfg("mastlarge")? && cfg.fmt_in(&cx.ir, &["docx", "doc", "odt", "rtf", "hwp", "hwpx"])? && clen(&ta) > 8 && {
                let za = sget(&cx.ir, a, STYLE, SIZE)?.map_or(Ok(0.0), |v| if cx.ir.truthy(v) { numf(v) } else { Ok(0.0) })?;
                let zb = sget(&cx.ir, b, STYLE, SIZE)?.map_or(Ok(0.0), |v| if cx.ir.truthy(v) { numf(v) } else { Ok(0.0) })?;
                za >= 1.25 * if zb == 0.0 { 99.0 } else { zb }
            })
            && !(lb == 2 && {
                let mut any = false;
                for &x in &heads[2..] {
                    if lvl(&cx.ir, x)? == 1 {
                        any = true;
                        break;
                    }
                }
                any
            });
        if ok {
            txt(&cx.ir, b)?;
            set_lv(cx, a, 0)?;
            if lvl(&cx.ir, b)? == 2 {
                set_lv(cx, b, 1)?;
            }
        }
        return Ok(());
    }
    if la != 1 || lb != 1 {
        return Ok(());
    }
    let ta = sub_all(hrx(29), txt(&cx.ir, a)?, "")?;
    let tb = sub_all(hrx(29), txt(&cx.ir, b)?, "")?;
    if ta.is_empty() || clen(&ta) > 8 || rx::is_search(hrx(34), &ta)? || (clen(&tb) as f64) < f64::max(10.0, 2.5 * clen(&ta) as f64) {
        return Ok(());
    }
    let mut pos = pos_map(paras);
    if cx.hc.on_cfg("hwpgrp")? {
        pos.clear();
        let mut n = 0usize;
        for &x in paras {
            if cx.ir.gtruthy(x, k.grp) {
                continue;
            }
            pos.insert(x, n);
            n += 1;
        }
    }
    let dpos = pos.get(&b).map(|x| *x as i64).unwrap_or(1_000_000) - pos.get(&a).map(|x| *x as i64).unwrap_or(0);
    if dpos > 12 {
        return Ok(());
    }
    let fmt_odt = cfg.fmt_is(&cx.ir, "odt")?;
    if cx.hc.on_cfg("title2p")? {
        let atxt = txt_or(&cx.ir, a)?.to_string();
        let btxt = txt_or(&cx.ir, b)?.to_string();
        let orgm = cx.hc.on_cfg("orgmast")? && org_line(&atxt, &btxt)?;
        if !orgm && fmt_odt && t2p_ok(&atxt, &btxt)? && dpos == 1 && is_none_key(&cx.ir, b, OUTLINE) && is_none_key(&cx.ir, b, k.inh_outline) {
            if let Some(sa) = size_truthy(&cx.ir, a)? {
                let sb = size_strict0(&cx.ir, b)?;
                if (sa - sb).abs() <= 0.3 && bold(&cx.ir, a)? == bold(&cx.ir, b)? {
                    return Ok(());
                }
            }
        }
    }
    if cx.hc.on_cfg("hwpmastsz")? && cfg.fmt_in(&cx.ir, &["hwp", "hwpx"])? {
        let (sa, sb) = (size_truthy(&cx.ir, a)?, size_truthy(&cx.ir, b)?);
        if let (Some(sa), Some(sb)) = (sa, sb) {
            if sa >= 2.0 * sb {
                return Ok(());
            }
        }
    }
    txt(&cx.ir, b)?;
    set_lv(cx, a, 0)?;
    Ok(())
}

fn page_key(ir: &Ir, b: NId) -> R<Option<i64>> {
    match ir.get(b, PAGE) {
        None => Ok(Some(1)),
        Some(Val::None) => Ok(None),
        Some(Val::Int(i)) => Ok(Some(*i)),
        _ => bail("page type"),
    }
}
pub fn rule_hfake(cx: &mut Cx, paras: &[NId], heads_in: &[NId], cfg: Cfg) -> R<()> {
    let k = ks();
    let book = cfg.fmt_is(&cx.ir, "epub")? && cx.hc.on_cfg("bookheads")?;
    let tk = sym("_toc");
    let listed = |ir: &Ir, b: NId| book && ir.get(b, tk).map_or(false, |v| !v.is_none());
    let same = |ir: &Ir, b: NId| -> R<String> {
        if book {
            let t = txt_or(ir, b)?.split(is_space).filter(|x| !x.is_empty()).collect::<Vec<_>>().join(" ");
            crate::e2e::epub::tree::casefold(&t)
        } else {
            norm_of(ir, b)
        }
    };
    if !cfg.slides(&cx.ir) {
        let mut firsts: HashMap<Option<i64>, NId> = HashMap::new();
        for &b in paras {
            firsts.entry(page_key(&cx.ir, b)?).or_insert(b);
        }
        let npages = firsts.len();
        let mut pages: HashMap<String, HashSet<Option<i64>>> = HashMap::new();
        let mut opens: HashMap<String, usize> = HashMap::new();
        for &b in heads_in {
            let t = same(&cx.ir, b)?;
            let pg = page_key(&cx.ir, b)?;
            pages.entry(t.clone()).or_default().insert(pg);
            let o = opens.entry(t).or_insert(0);
            if firsts.get(&pg) == Some(&b) {
                *o += 1;
            }
        }
        let mut seen: HashSet<String> = HashSet::new();
        for &b in heads_in {
            let t = same(&cx.ir, b)?;
            if !t.is_empty() {
                let np = pages[&t].len();
                if np >= 3 && np as f64 >= 0.5 * npages as f64 && opens[&t] == np {
                    if seen.contains(&t) && !listed(&cx.ir, b) {
                        set_lv(cx, b, 0)?;
                    }
                    seen.insert(t);
                }
            }
        }
    }
    let heads: Vec<NId> = heads_in.iter().copied().filter(|b| is_head(&cx.ir, *b)).collect();
    let ab = cfg.get(&cx.ir, k.all_blocks).cloned();
    let idx_src: Vec<NId> = match ab {
        Some(v) if cx.ir.truthy(&v) => match v {
            Val::List(l) => cx.ir.nodes_of(l)?,
            _ => return bail("_all_blocks type"),
        },
        _ => paras.to_vec(),
    };
    let idx = pos_map(&idx_src);
    let mut run: Vec<NId> = vec![];
    let boxkeep = cx.hc.on_cfg("numrunbox")?;
    let fam4 = ["N.", "N)", "(N)", "①"];
    fn close(cx: &mut Cx, run: &mut Vec<NId>, idx: &HashMap<NId, usize>, book: bool) -> R<()> {
        if run.len() >= 3 {
            let mut sent = 0usize;
            for &b in run.iter() {
                let t = txt(&cx.ir, b)?;
                if rx::is_search(hrx(H::SENT_END), t)? || clen(t) > 80 {
                    sent += 1;
                }
            }
            let mut adjacent = 0usize;
            for w in run.windows(2) {
                let ib = *idx.get(&w[1]).ok_or_else(|| Bail("KeyError idx".into()))?;
                let ia = *idx.get(&w[0]).ok_or_else(|| Bail("KeyError idx".into()))?;
                if ib as i64 - ia as i64 == 1 {
                    adjacent += 1;
                }
            }
            let authored = book && run.iter().all(|&b| cx.ir.gtruthy(b, OUTLINE));
            if sent as f64 >= 0.5 * run.len() as f64 && !authored || adjacent >= run.len() - 1 {
                let members = run.clone();
                for b in members {
                    set_lv(cx, b, 0)?;
                    cx.ir.set(b, ks().plain_line, Val::Bool(true));
                }
            }
        }
        run.clear();
        Ok(())
    }
    for &b in &heads {
        if cx.ir.gtruthy(b, k.tocref) || listed(&cx.ir, b) {
            close(cx, &mut run, &idx, book)?;
            continue;
        }
        if cx.ir.gtruthy(b, k.sheet_name) && cx.hc.on_cfg("sheetnumrun")? && cfg.fmt_in(&cx.ir, &["xls", "xlsx", "ods"])? {
            close(cx, &mut run, &idx, book)?;
            continue;
        }
        if match sget(&cx.ir, b, HINFO, k.inh)? {
            Some(v) => cx.ir.truthy(v),
            None => false,
        } {
            close(cx, &mut run, &idx, book)?;
            continue;
        }
        if boxkeep && matches!(sget(&cx.ir, b, HINFO, SRC)?, Some(Val::Str(s)) if &**s == "box") {
            close(cx, &mut run, &idx, book)?;
            continue;
        }
        let nk = nk_of(&cx.ir, b)?;
        let (kk, nums) = match &nk {
            Some((kk, nums)) => (Some(*kk), nums.clone()),
            None => (None, vec![]),
        };
        let in_fam = kk.map_or(false, |x| fam4.contains(&x));
        if in_fam && !nums.is_empty() && !run.is_empty() {
            let last = *run.last().unwrap();
            let lk = nk_of(&cx.ir, last)?;
            if let Some((lkk, lnums)) = lk {
                if Some(lkk) == kk && nums[nums.len() - 1] == lnums[lnums.len() - 1] + 1 && lvl(&cx.ir, b)? == lvl(&cx.ir, last)? {
                    run.push(b);
                    continue;
                }
            }
        }
        close(cx, &mut run, &idx, book)?;
        if in_fam && !nums.is_empty() {
            run.push(b);
        }
    }
    close(cx, &mut run, &idx, book)?;
    for &b in &heads {
        if is_head(&cx.ir, b) && !rx::is_search(hrx(45), txt(&cx.ir, b)?)? {
            set_lv(cx, b, 0)?;
        }
    }
    if cx.hc.on_cfg("attdup")? {
        let title = |ir: &Ir, b: NId, r: Rx| -> R<String> {
            let t = txt_or(ir, b)?;
            match m_match(r, t)? {
                None => Ok(String::new()),
                Some(m) => {
                    let rest: String = t.chars().skip(m.end).collect();
                    norm(&sub_all(hrx(48), &rest, "")?)
                }
            }
        };
        let hs: Vec<NId> = paras.iter().copied().filter(|b| is_head(&cx.ir, *b)).collect();
        for (i, &b) in hs.iter().enumerate() {
            let tb = title(&cx.ir, b, hrx(46))?;
            if clen(&tb) < 6 {
                continue;
            }
            for &c in &hs[i + 1..] {
                let tc = title(&cx.ir, c, hrx(47))?;
                if !rx::is_match(hrx(46), txt(&cx.ir, c)?)? && !tc.is_empty() && sm::ratio(&tb, &tc) >= 0.9 {
                    set_lv(cx, b, 0)?;
                    break;
                }
            }
        }
    }
    if cfg.truthy(&cx.ir, k.small_heads) {
        let mut sizes: Vec<(f64, usize)> = vec![];
        for &b in paras {
            if let Some(sz) = size_truthy(&cx.ir, b)? {
                if !is_head(&cx.ir, b) {
                    let key = round1(sz)?;
                    let w = clen(txt(&cx.ir, b)?);
                    match sizes.iter_mut().find(|e| e.0 == key) {
                        Some(e) => e.1 += w,
                        None => sizes.push((key, w)),
                    }
                }
            }
        }
        let body = if sizes.is_empty() {
            None
        } else {
            let mut bst = sizes[0];
            for e in &sizes {
                if e.1 > bst.1 {
                    bst = *e;
                }
            }
            Some(bst.0)
        };
        for &b in &heads {
            if let (Some(body), Some(sz)) = (body, size_truthy(&cx.ir, b)?) {
                if body != 0.0 && is_head(&cx.ir, b) && !cx.ir.gtruthy(b, OUTLINE) && !cx.ir.gtruthy(b, k.slide_title) && sz < 0.8 * body && !rx::is_match(hrx(44), txt(&cx.ir, b)?)? {
                    set_lv(cx, b, 0)?;
                }
            }
        }
    }
    Ok(())
}

pub fn rule_tocleaf(cx: &mut Cx, heads: &[NId], _cfg: Cfg) -> R<()> {
    for (kk, &h) in heads.iter().enumerate() {
        if !rx::is_match(hrx(H::TOC_TITLE_RE), strip(txt_or(&cx.ir, h)?))? || !cx.ir.gtruthy(h, LEVEL) {
            continue;
        }
        let rest = &heads[kk + 1..];
        let hl = lvl(&cx.ir, h)?;
        if rest.is_empty() || lvl(&cx.ir, rest[0])? <= hl {
            continue;
        }
        let d = lvl(&cx.ir, rest[0])? - hl;
        for &x in rest {
            let xl = lvl(&cx.ir, x)?;
            if xl <= hl {
                break;
            }
            cx.ir.set(x, LEVEL, Val::Int(std::cmp::max(hl, xl - d)));
        }
        cx.ir.req(h, TEXT)?;
    }
    Ok(())
}

fn st_arg(args: &[Val], n: usize, cx: &mut Cx) -> R<()> {
    with_ht(|h| *h = Ht::default());
    if args.len() == n {
        return Ok(());
    }
    if args.len() != n + 1 {
        return bail("arity");
    }
    match &args[n] {
        Val::Tuple(t) if t.len() == 4 => {
            let b = |v: &Val| matches!(v, Val::Bool(true));
            let seq: Vec<NId> = match &t[3] {
                Val::List(l) => cx.ir.nodes_of(*l)?,
                _ => return bail("state seq"),
            };
            with_ht(|h| {
                h.hwpfam = b(&t[0]);
                h.puanum = b(&t[1]);
                h.att_bare = b(&t[2]);
                for (i, n) in seq.iter().enumerate() {
                    h.seqpos.insert(*n, i);
                }
                h.seq = seq;
            });
            Ok(())
        }
        _ => bail("state arg"),
    }
}
fn cfg_arg(v: &Val) -> R<Cfg> {
    match v {
        Val::None => Ok(Cfg(None)),
        Val::Node(n) => Ok(Cfg(Some(*n))),
        _ => bail("cfg type"),
    }
}
fn opt_list(cx: &Cx, v: &Val) -> R<Option<Vec<NId>>> {
    match v {
        Val::None => Ok(None),
        _ => Ok(Some(nodes(&cx.ir, v)?)),
    }
}
fn f_flat(cx: &mut Cx, a: &[Val]) -> R<Val> {
    st_arg(a, 1, cx)?;
    let l = list_id(&a[0])?;
    let ps = flat(cx, l)?;
    Ok(Val::List(cx.ir.node_list(&ps)))
}
fn f_flat_c(cx: &mut Cx, a: &[Val]) -> R<Val> {
    st_arg(a, 1, cx)?;
    let l = list_id(&a[0])?;
    let ps = flat(cx, l)?;
    let pl = Val::List(cx.ir.node_list(&ps));
    let pairs: Vec<Val> = with_ht(|h| h.corder.iter().map(|p| Val::Tuple(Rc::new(vec![Val::Node(*p), match h.container[p] { TOP => Val::None, b => Val::Node(b) }]))).collect());
    let pairs = Val::List(cx.ir.new_list(pairs));
    Ok(Val::Tuple(Rc::new(vec![pl, pairs])))
}
fn f_seqflat_c(cx: &mut Cx, a: &[Val]) -> R<Val> {
    st_arg(a, 1, cx)?;
    with_ht(|h| {
        h.seq.clear();
        h.seqpos.clear();
    });
    let l = list_id(&a[0])?;
    seqflat(cx, l)?;
    let s: Vec<NId> = with_ht(|h| h.seq.clone());
    Ok(Val::List(cx.ir.node_list(&s)))
}
fn f_is_head(cx: &mut Cx, a: &[Val]) -> R<Val> {
    st_arg(a, 1, cx)?;
    let n = node(&a[0])?;
    if !matches!(cx.ir.get(n, ROLE), Some(Val::Str(s)) if &**s == "heading") {
        return Ok(Val::Bool(false));
    }
    Ok(cx.ir.get(n, LEVEL).cloned().unwrap_or(Val::None))
}
fn f_norm(cx: &mut Cx, a: &[Val]) -> R<Val> {
    st_arg(a, 1, cx)?;
    match &a[0] {
        Val::None => Ok(vstr(&norm("")?)),
        Val::Str(s) => Ok(vstr(&norm(s)?)),
        _ => bail("norm arg"),
    }
}
fn f_num_key(cx: &mut Cx, a: &[Val]) -> R<Val> {
    st_arg(a, 2, cx)?;
    let t = match &a[0] {
        Val::None => "",
        Val::Str(s) => &**s,
        _ => return bail("num_key arg"),
    };
    let pua = match &a[1] {
        Val::Bool(b) => *b,
        _ => return bail("pua arg"),
    };
    Ok(match num_key(t, pua)? {
        None => Val::Tuple(Rc::new(vec![Val::None, Val::None])),
        Some((k, nums)) => Val::Tuple(Rc::new(vec![vstr(k), Val::Tuple(Rc::new(nums.into_iter().map(Val::Int).collect()))])),
    })
}
fn f_set(cx: &mut Cx, a: &[Val]) -> R<Val> {
    st_arg(a, 3, cx)?;
    let b = node(&a[0])?;
    let lv = match &a[1] {
        Val::Int(i) => *i,
        _ => return bail("lv type"),
    };
    set_lv(cx, b, lv)?;
    Ok(Val::None)
}
fn f_script(cx: &mut Cx, a: &[Val]) -> R<Val> {
    st_arg(a, 1, cx)?;
    match &a[0] {
        Val::Str(s) => Ok(script(s).map_or(Val::None, vstr)),
        _ => bail("script arg"),
    }
}
fn f_title_line(cx: &mut Cx, a: &[Val]) -> R<Val> {
    st_arg(a, 3, cx)?;
    let (ml, ms) = match (&a[1], &a[2]) {
        (Val::Int(i), Val::Bool(b)) if *i >= 0 => (*i as usize, *b),
        _ => return bail("title_line args"),
    };
    Ok(Val::Bool(title_line(&cx.ir, node(&a[0])?, ml, ms)?))
}
fn f_src(cx: &mut Cx, a: &[Val]) -> R<Val> {
    st_arg(a, 1, cx)?;
    Ok(src(&cx.ir, node(&a[0])?)?.map_or(Val::None, |s| Val::Str(s)))
}
fn f_same_face(cx: &mut Cx, a: &[Val]) -> R<Val> {
    st_arg(a, 2, cx)?;
    Ok(Val::Bool(same_face(&cx.ir, node(&a[0])?, node(&a[1])?)?))
}
fn f_nn_face(cx: &mut Cx, a: &[Val]) -> R<Val> {
    st_arg(a, 2, cx)?;
    Ok(Val::Bool(nn_face(&cx.ir, node(&a[0])?, node(&a[1])?)?))
}
fn f_parallel_part(cx: &mut Cx, a: &[Val]) -> R<Val> {
    st_arg(a, 2, cx)?;
    let top = nodes(&cx.ir, &a[1])?;
    Ok(Val::Bool(parallel_part(&cx.ir, node(&a[0])?, &top)?))
}
fn f_scriptmirror(cx: &mut Cx, a: &[Val]) -> R<Val> {
    st_arg(a, 3, cx)?;
    let heads = nodes(&cx.ir, &a[0])?;
    let ps = opt_list(cx, &a[2])?;
    rule_scriptmirror(cx, &heads, cfg_arg(&a[1])?, ps.as_deref())?;
    Ok(Val::None)
}
fn f_toc_entries(cx: &mut Cx, a: &[Val]) -> R<Val> {
    st_arg(a, 2, cx)?;
    let ps = nodes(&cx.ir, &a[0])?;
    let r = toc_entries(cx, &ps, cfg_arg(&a[1])?)?;
    let items: Vec<Val> = r.into_iter().map(|(t, l, b)| Val::Tuple(Rc::new(vec![vstr(&t), Val::Int(l), b.map_or(Val::None, Val::Node)]))).collect();
    Ok(Val::List(cx.ir.new_list(items)))
}
fn f_rule_toc(cx: &mut Cx, a: &[Val]) -> R<Val> {
    st_arg(a, 2, cx)?;
    let ps = nodes(&cx.ir, &a[0])?;
    rule_toc(cx, &ps, cfg_arg(&a[1])?)?;
    Ok(Val::None)
}
macro_rules! heads_cfg {
    ($name:ident, $rule:ident) => {
        fn $name(cx: &mut Cx, a: &[Val]) -> R<Val> {
            st_arg(a, 2, cx)?;
            let heads = nodes(&cx.ir, &a[0])?;
            $rule(cx, &heads, cfg_arg(&a[1])?)?;
            Ok(Val::None)
        }
    };
}
heads_cfg!(f_anchor, rule_anchor);
heads_cfg!(f_titlelead, rule_titlelead);
heads_cfg!(f_onetitle, rule_onetitle);
heads_cfg!(f_front, rule_front);
heads_cfg!(f_tocleaf, rule_tocleaf);
fn f_titlemerge(cx: &mut Cx, a: &[Val]) -> R<Val> {
    st_arg(a, 3, cx)?;
    let (heads, ps) = (nodes(&cx.ir, &a[0])?, nodes(&cx.ir, &a[1])?);
    rule_titlemerge(cx, &heads, &ps, cfg_arg(&a[2])?)?;
    Ok(Val::None)
}
fn f_leadtitle(cx: &mut Cx, a: &[Val]) -> R<Val> {
    st_arg(a, 3, cx)?;
    let (heads, ps) = (nodes(&cx.ir, &a[0])?, nodes(&cx.ir, &a[1])?);
    rule_leadtitle(cx, &heads, &ps, cfg_arg(&a[2])?)?;
    Ok(Val::None)
}
fn f_titleshift(cx: &mut Cx, a: &[Val]) -> R<Val> {
    st_arg(a, 3, cx)?;
    let heads = nodes(&cx.ir, &a[0])?;
    let ps = opt_list(cx, &a[2])?;
    rule_titleshift(cx, &heads, cfg_arg(&a[1])?, ps.as_deref())?;
    Ok(Val::None)
}
fn f_noticetitle(cx: &mut Cx, a: &[Val]) -> R<Val> {
    st_arg(a, 1, cx)?;
    let ps = nodes(&cx.ir, &a[0])?;
    rule_noticetitle(cx, &ps)?;
    Ok(Val::None)
}
fn f_fieldtitle(cx: &mut Cx, a: &[Val]) -> R<Val> {
    st_arg(a, 2, cx)?;
    let ps = nodes(&cx.ir, &a[0])?;
    rule_fieldtitle(cx, &ps, cfg_arg(&a[1])?)?;
    Ok(Val::None)
}
fn f_masthead(cx: &mut Cx, a: &[Val]) -> R<Val> {
    st_arg(a, 3, cx)?;
    let (ps, heads) = (nodes(&cx.ir, &a[0])?, nodes(&cx.ir, &a[1])?);
    rule_masthead(cx, &ps, &heads, cfg_arg(&a[2])?)?;
    Ok(Val::None)
}
fn f_hfake(cx: &mut Cx, a: &[Val]) -> R<Val> {
    st_arg(a, 3, cx)?;
    let (ps, heads) = (nodes(&cx.ir, &a[0])?, nodes(&cx.ir, &a[1])?);
    rule_hfake(cx, &ps, &heads, cfg_arg(&a[2])?)?;
    Ok(Val::None)
}

pub const FNS: &[(&str, F)] = &[
    ("_flat", f_flat),
    ("_flat_c", f_flat_c),
    ("_seqflat_c", f_seqflat_c),
    ("is_head", f_is_head),
    ("norm", f_norm),
    ("num_key", f_num_key),
    ("_set", f_set),
    ("_script", f_script),
    ("_title_line", f_title_line),
    ("_src", f_src),
    ("_same_face", f_same_face),
    ("_nn_face", f_nn_face),
    ("_parallel_part", f_parallel_part),
    ("rule_scriptmirror", f_scriptmirror),
    ("toc_entries", f_toc_entries),
    ("rule_toc", f_rule_toc),
    ("rule_anchor", f_anchor),
    ("rule_titlelead", f_titlelead),
    ("rule_titlemerge", f_titlemerge),
    ("rule_leadtitle", f_leadtitle),
    ("rule_titleshift", f_titleshift),
    ("rule_onetitle", f_onetitle),
    ("rule_noticetitle", f_noticetitle),
    ("rule_front", f_front),
    ("rule_fieldtitle", f_fieldtitle),
    ("rule_masthead", f_masthead),
    ("rule_hfake", f_hfake),
    ("rule_tocleaf", f_tocleaf),
];

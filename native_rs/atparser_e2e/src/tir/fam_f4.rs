// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use super::api::*;
use super::fam_f4_data as D;
use super::ir::*;
use super::rx::{self, Rx, M};
use super::rxdata::structure as S;
use super::sym::*;
use super::F;
use crate::structure::re::{Mode, Regex};
use crate::util::{py_int, rstrip, strip, Bail, R};
use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

fn srx(i: usize) -> Rx {
    Rx(S::PATS, i)
}
const BULLET: usize = S::BULLET_RE;
const ENUM: usize = S::ENUM_RE;
const NOTE_RE: usize = S::NOTE_RE;
const DASHSUB_RE: usize = S::DASHSUB_RE;
const BARENUM: usize = S::BARENUM_RE;

thread_local! {
    static RE: RefCell<super::rx::FxMap<usize, Rc<Regex>>> = RefCell::new(Default::default());
}
fn compiled(pat: &'static str, fl: u32) -> R<Rc<Regex>> {
    let key = pat.as_ptr() as usize ^ ((pat.len()) << 48);
    RE.with(|c| {
        if let Some(x) = c.borrow().get(&key) {
            return Ok(x.clone());
        }
        let re = Rc::new(Regex::compile(pat, fl & !32).map_err(|e| Bail(format!("re.compile {}", e)))?);
        c.borrow_mut().insert(key, re.clone());
        Ok(re)
    })
}
fn pm(pat: &'static str, fl: u32, s: &str, mode: Mode) -> R<Option<M>> {
    let re = compiled(pat, fl)?;
    if re.misses_start(s, &mode) { return Ok(None); }
    let chars = super::rx::to_chars(s);
    match re.exec(&chars, 0, mode, false).map_err(|_| Bail("regex step limit".into()))? {
        Some(caps) => Ok(Some(M { chars, caps })),
        None => Ok(None),
    }
}
fn tmatch(i: usize, s: &str) -> R<Option<M>> {
    let (p, f) = S::PATS[i];
    pm(p, f, s, Mode::Match)
}
fn tsearch(i: usize, s: &str) -> R<bool> {
    rx::is_search(srx(i), s)
}
fn tis(i: usize, s: &str) -> R<bool> {
    rx::is_match(srx(i), s)
}
fn mlen0(m: &M) -> usize {
    (m.end(0) - m.start(0)) as usize
}

fn arg<'a>(a: &'a [Val], i: usize) -> R<&'a Val> {
    a.get(i).ok_or_else(|| Bail("missing arg".into()))
}
fn tq(ir: &Ir, b: NId, s: &str) -> R<bool> {
    match ir.get(b, T) {
        Some(Val::Str(x)) => Ok(&**x == s),
        Some(_) => Ok(false),
        None => bail("KeyError t"),
    }
}
fn tin(ir: &Ir, b: NId, ss: &[&str]) -> R<bool> {
    match ir.get(b, T) {
        Some(Val::Str(x)) => Ok(ss.contains(&&**x)),
        Some(_) => Ok(false),
        None => bail("KeyError t"),
    }
}
fn role_par(ir: &Ir, b: NId) -> bool {
    match ir.get(b, ROLE) {
        None => true,
        Some(Val::Str(x)) => &**x == "paragraph",
        _ => false,
    }
}
fn role_eq(ir: &Ir, b: NId, s: &str) -> bool {
    matches!(ir.get(b, ROLE), Some(Val::Str(x)) if &**x == s)
}
fn txt(ir: &Ir, b: NId) -> R<Rc<str>> {
    match ir.get(b, TEXT) {
        None => Ok(Rc::from("")),
        Some(Val::Str(s)) => Ok(s.clone()),
        _ => bail("text not str"),
    }
}
fn txt_or(ir: &Ir, b: NId) -> R<Rc<str>> {
    match ir.get(b, TEXT) {
        None | Some(Val::None) => Ok(Rc::from("")),
        Some(Val::Str(s)) => Ok(s.clone()),
        Some(v) => {
            if ir.truthy(v) {
                bail("text or: not str")
            } else {
                Ok(Rc::from(""))
            }
        }
    }
}
fn li_node(ir: &Ir, b: NId) -> R<NId> {
    match ir.get(b, LIST) {
        Some(Val::Node(x)) => Ok(*x),
        _ => bail("b[list]"),
    }
}
fn li_t(ir: &Ir, b: NId) -> R<Option<NId>> {
    match ir.get(b, LIST) {
        None => Ok(None),
        Some(Val::Node(x)) => Ok(if ir.len(*x) > 0 { Some(*x) } else { None }),
        Some(v) => {
            if ir.truthy(v) {
                bail("list truthy non-dict")
            } else {
                Ok(None)
            }
        }
    }
}
fn li_or(ir: &Ir, b: NId, dflt_only: bool) -> R<Option<NId>> {
    match ir.get(b, LIST) {
        None => Ok(None),
        Some(Val::Node(x)) => Ok(Some(*x)),
        Some(v) => {
            if !dflt_only && !ir.truthy(v) {
                Ok(None)
            } else {
                bail("list or: not a dict")
            }
        }
    }
}
fn ogt(ir: &Ir, n: Option<NId>, k: Sym) -> bool {
    match n {
        Some(x) => ir.gtruthy(x, k),
        None => false,
    }
}
fn left_of(ir: &Ir, b: NId) -> R<f64> {
    let pi = match ir.get(b, PINFO) {
        None | Some(Val::None) => None,
        Some(Val::Node(x)) => Some(*x),
        Some(v) => {
            if ir.truthy(v) {
                return bail("pinfo not dict");
            }
            None
        }
    };
    match pi {
        None => Ok(0.0),
        Some(x) => match ir.get(x, LEFT) {
            None => Ok(0.0),
            Some(v) => numf(v),
        },
    }
}
fn page_of(ir: &Ir, b: NId) -> Val {
    ir.get(b, PAGE).cloned().unwrap_or(Val::None)
}
fn nd(v: &Val) -> R<NId> {
    node(v)
}
fn level_i(ir: &Ir, ln: NId) -> R<i64> {
    ir.int_or(ln, LEVEL, 0)
}
fn new_li(ir: &mut Ir, ordered: bool, marker: &str, strip_key: bool) -> Val {
    let mut items = vec![(LEVEL, Val::Int(0)), (ORDERED, Val::Bool(ordered)), (MARKER, vstr(marker))];
    if strip_key {
        items.push((STRIP, Val::Bool(false)));
    }
    Val::Node(ir.new_node(items))
}
fn sort_dedup(v: &mut Vec<f64>) {
    v.sort_by(|a, b| a.partial_cmp(b).unwrap());
    v.dedup();
}

fn is_nd(c: char) -> bool {
    c.is_ascii_digit() || crate::unitab::is_nd(c)
}
fn mk_kind_str(mk: &str) -> &'static str {
    let mut it = mk.chars();
    let c0 = it.next();
    let c1 = it.next();
    if c0 == Some('(') && c1.map(is_nd).unwrap_or(false) {
        return "o:pp";
    }
    {
        let mut cs = mk.chars().peekable();
        let mut n = 0;
        while cs.peek().map(|c| is_nd(*c)).unwrap_or(false) {
            cs.next();
            n += 1;
        }
        if n > 0 && cs.next() == Some(')') {
            return "o:p";
        }
    }
    if c0.map(is_nd).unwrap_or(false) {
        return "o:d";
    }
    if matches!(c0, Some('\u{2460}'..='\u{2473}')) {
        return "o:c";
    }
    let hg = |c: Option<char>| matches!(c, Some('\u{ac00}'..='\u{d558}'));
    {
        let (a, b) = if c0 == Some('(') { (c1, it.next()) } else { (c0, c1) };
        if hg(a) && b == Some(')') {
            return "o:hp";
        }
    }
    if hg(c0) {
        return "o:h";
    }
    {
        let a = if c0 == Some('(') { c1 } else { c0 };
        if matches!(a, Some(c) if c.is_ascii_alphabetic()) {
            return "o:l";
        }
    }
    if matches!(c0, Some('i') | Some('v') | Some('x')) {
        return "o:r";
    }
    "o:?"
}
pub fn marker_kind(ir: &Ir, b: NId) -> R<String> {
    let li = li_or(ir, b, false)?;
    let mk: Rc<str> = match li {
        None => Rc::from(""),
        Some(x) => match ir.get(x, MARKER) {
            None => Rc::from(""),
            Some(Val::Str(s)) => s.clone(),
            Some(v) => {
                if ir.truthy(v) {
                    return bail("marker not str");
                }
                Rc::from("")
            }
        },
    };
    let ln = li_node(ir, b)?;
    if !ir.gtruthy(ln, ORDERED) {
        return Ok(format!("b:{}", mk));
    }
    Ok(mk_kind_str(&mk).to_string())
}
pub fn is_item_text(t: &str) -> R<bool> {
    Ok((tis(BULLET, t)? || tis(ENUM, t)?) && !tis(NOTE_RE, t)?)
}

fn blocks_lists(ir: &Ir, bl: LId, out: &mut Vec<LId>) -> R<()> {
    out.push(bl);
    for v in ir.list(bl).clone() {
        let b = nd(&v)?;
        match ir.get(b, T) {
            Some(Val::Str(x)) if &**x == "box" => {
                let kids = match ir.get(b, KIDS) {
                    None => continue,
                    Some(Val::List(l)) => *l,
                    _ => return bail("kids type"),
                };
                blocks_lists(ir, kids, out)?;
            }
            _ => {}
        }
    }
    Ok(())
}
fn bullet_ranks(ir: &Ir, seq: &[NId]) -> R<Vec<(String, usize)>> {
    let mut info: Vec<(String, f64, usize)> = vec![];
    for (i, &b) in seq.iter().enumerate() {
        if !tq(ir, b, "p")? {
            continue;
        }
        let t = txt(ir, b)?;
        if let Some(m) = tmatch(BULLET, &t)? {
            let mk = m.group(1).ok_or_else(|| Bail("bullet group".into()))?;
            let left = left_of(ir, b)?;
            match info.iter_mut().find(|e| e.0 == mk) {
                None => info.push((mk, left, i)),
                Some(e) => {
                    if left < e.1 {
                        e.1 = left;
                    }
                }
            }
        }
    }
    let mut order: Vec<usize> = (0..info.len()).collect();
    order.sort_by(|&a, &b| info[a].1.partial_cmp(&info[b].1).unwrap().then(info[a].2.cmp(&info[b].2)));
    Ok(order.into_iter().enumerate().map(|(r, k)| (info[k].0.clone(), r)).collect())
}
pub fn doc_bullet_ranks(ir: &Ir, blocks: LId) -> R<Vec<(String, usize)>> {
    let mut ls = vec![];
    blocks_lists(ir, blocks, &mut ls)?;
    let mut seq = vec![];
    for bl in ls {
        for v in ir.list(bl) {
            let x = nd(v)?;
            if matches!(ir.get(x, T), Some(Val::Str(s)) if &**s == "p") {
                seq.push(x);
            }
        }
    }
    bullet_ranks(ir, &seq)
}
fn rk_get<'a>(rk: &'a [(String, usize)], k: &str) -> Option<usize> {
    rk.iter().find(|e| e.0 == k).map(|e| e.1)
}
fn k2(k: &str) -> &str {
    let mut it = k.char_indices();
    it.next();
    match it.next() {
        Some((_, _)) => match it.next() {
            Some((i, _)) => &k[i..],
            None => "",
        },
        None => "",
    }
}

fn index_of(ir: &Ir, bl: LId, b: NId) -> Option<usize> {
    ir.list(bl).iter().position(|x| matches!(x, Val::Node(n) if *n == b))
}
pub fn note_after_item(ir: &Ir, bl: LId, b: NId, nest: bool) -> R<bool> {
    let i = match index_of(ir, bl, b) {
        None | Some(0) => return Ok(false),
        Some(i) => i,
    };
    let p = nd(&ir.list(bl)[i - 1])?;
    if nest {
        if !tq(ir, p, "p")? {
            return Ok(false);
        }
        let l = li_or(ir, p, false)?;
        return Ok(ogt(ir, l, NEST));
    }
    if !tq(ir, p, "p")? {
        return Ok(false);
    }
    if li_t(ir, p)?.is_some() {
        return Ok(true);
    }
    let t = txt(ir, p)?;
    is_item_text(&t)
}
fn nb_ok(ir: &Ir, x: NId) -> R<Val> {
    if !tq(ir, x, "p")? {
        return Ok(Val::Bool(false));
    }
    if let Some(l) = li_t(ir, x)? {
        return Ok(Val::Node(l));
    }
    let t = txt(ir, x)?;
    Ok(Val::Bool(is_item_text(&t)?))
}
pub fn note_between(ir: &Ir, bl: LId, b: NId) -> R<Val> {
    let i = match index_of(ir, bl, b) {
        None => return Ok(Val::Bool(false)),
        Some(i) => i,
    };
    let n = ir.list(bl).len();
    if i == 0 || i + 1 >= n {
        return Ok(Val::Bool(false));
    }
    let p = nd(&ir.list(bl)[i - 1])?;
    let nx = nd(&ir.list(bl)[i + 1])?;
    let a = nb_ok(ir, p)?;
    if !ir.truthy(&a) {
        return Ok(a);
    }
    nb_ok(ir, nx)
}

fn slide_marker_ok(ir: &Ir, bl: LId, b: NId, t: &str, g0: &str, g: &str) -> R<bool> {
    if (g == "+" || g == "-") && g0.ends_with(g) && t[g0.len().min(t.len())..].chars().next().map_or(false, crate::pyuni::isdigit::<char>) {
        return Ok(false);
    }
    if !matches!(g, "-" | "\u{2013}" | "\u{2014}") {
        return Ok(true);
    }
    let Some(i) = index_of(ir, bl, b) else { return Ok(true) };
    let blv: Vec<NId> = ir.nodes_of(bl)?;
    let near = |k: Option<usize>| -> R<String> {
        Ok(match k.and_then(|k| blv.get(k)) {
            Some(&x) if tq(ir, x, "p")? => txt(ir, x)?.to_string(),
            _ => String::new(),
        })
    };
    let (prev, next) = (near(i.checked_sub(1))?, near(Some(i + 1))?);
    let tail = prev.trim_end_matches(|c| crate::util::is_space(c) || ".,!?\u{3002}".contains(c));
    if tail.chars().last().map_or(false, |c| "\"\u{201d}\u{2019}\u{bb}\u{300d}\u{300f}'".contains(c)) {
        return Ok(false);
    }
    Ok(g == "-" || [prev, next].iter().any(|x| x.trim_start_matches(crate::util::is_space).starts_with(g)))
}

fn is_alpha1(c: char) -> bool {
    if c.is_ascii() {
        c.is_ascii_alphabetic()
    } else {
        let u = c as u32;
        crate::structure::tables::ALPHA.binary_search_by(|&(a, b)| if u < a { std::cmp::Ordering::Greater } else if u > b { std::cmp::Ordering::Less } else { std::cmp::Ordering::Equal }).is_ok()
    }
}
type DashCache = Option<(LId, usize, HashSet<NId>)>;
pub fn dash_ok(ir: &Ir, cache: &mut DashCache, bl: LId, b: NId) -> R<bool> {
    let t = txt(ir, b)?;
    let al = t.chars().filter(|c| is_alpha1(*c)).count();
    if al > 0 {
        let hg = t.chars().filter(|c| ('\u{ac00}'..='\u{d7a3}').contains(c)).count();
        if hg as f64 >= 0.3 * al as f64 {
            return Ok(true);
        }
    }
    let n = ir.list(bl).len();
    let stale = match cache {
        Some((l, ln, _)) => *l != bl || *ln != n,
        None => true,
    };
    if stale {
        let blv: Vec<NId> = ir.nodes_of(bl)?;
        let isd = |x: NId| -> R<bool> { Ok(tq(ir, x, "p")? && tmatch(236, &txt(ir, x)?)?.is_some()) };
        let mut paras = 0usize;
        for &x in &blv {
            if tq(ir, x, "p")? && role_par(ir, x) {
                paras += 1;
            }
        }
        let mut nd_ = 0usize;
        for &x in &blv {
            if tq(ir, x, "p")? && role_par(ir, x) && isd(x)? {
                nd_ += 1;
            }
        }
        let frac = nd_ as f64 / (paras.max(1)) as f64;
        let mut ok: HashSet<NId> = HashSet::new();
        let mut i = 0;
        while i < blv.len() {
            if isd(blv[i])? {
                let mut j = i;
                while j < blv.len() && isd(blv[j])? {
                    j += 1;
                }
                let mut nb: Vec<NId> = vec![];
                for xi in [i as i64 - 1, j as i64] {
                    if xi >= 0 && (xi as usize) < blv.len() && tq(ir, blv[xi as usize], "p")? {
                        nb.push(blv[xi as usize]);
                    }
                }
                let mut any = false;
                for &x in &nb {
                    let t = txt(ir, x)?;
                    if let Some(m) = tmatch(BULLET, &t)? {
                        let g = m.group(1);
                        if g.as_deref() != Some("\u{2013}") && g.as_deref() != Some("\u{2014}") {
                            any = true;
                            break;
                        }
                    }
                }
                if any {
                    for &x in &blv[i..j] {
                        ok.insert(x);
                    }
                    i = j;
                    continue;
                }
                let mut ln: Vec<usize> = vec![];
                for &x in &blv[i..j] {
                    ln.push(clen(&txt(ir, x)?));
                }
                ln.sort();
                if j - i >= 3 && ln[ln.len() / 2] <= 100 && frac < 0.1 {
                    for &x in &blv[i..j] {
                        ok.insert(x);
                    }
                }
                i = j;
            } else {
                i += 1;
            }
        }
        *cache = Some((bl, n, ok));
    }
    Ok(cache.as_ref().unwrap().2.contains(&b))
}

fn typed(cx: &Cx, b: NId) -> R<Option<(usize, i64)>> {
    let ir = &cx.ir;
    if !tq(ir, b, "p")? || !role_par(ir, b) || ir.gtruthy(b, OUTLINE) || ir.gtruthy(b, IN_CELL) || ir.gtruthy(b, PRE) {
        return Ok(None);
    }
    if let Some(li) = li_t(ir, b)? {
        if ir.gtruthy(li, EXPLICIT) || ir.gtruthy(li, NOTE) || !ir.gtruthy(li, ORDERED) {
            return Ok(None);
        }
    }
    let t = txt_or(ir, b)?;
    match t.trim_start_matches(crate::util::is_space).chars().next() {
        Some(c) if is_nd(c) || c == '(' => {}
        _ => return Ok(None),
    }
    for (k, i) in [142usize, 143, 144, 145].iter().enumerate() {
        if let Some(m) = tmatch(*i, &t)? {
            let g = m.group(1).ok_or_else(|| Bail("typparent group".into()))?;
            let n = py_int(&g)?.ok_or_else(|| Bail("int".into()))?;
            return Ok(Some((k, n)));
        }
    }
    Ok(None)
}
fn decl(ir: &Ir, b: NId) -> R<bool> {
    if !tq(ir, b, "p")? {
        return Ok(false);
    }
    match li_t(ir, b)? {
        None => Ok(false),
        Some(li) => Ok(ir.gtruthy(li, EXPLICIT) && !ir.gtruthy(li, NOTE) && role_par(ir, b)),
    }
}
pub fn typparent(cx: &mut Cx, bl: LId) -> R<()> {
    let blv: Vec<NId> = cx.ir.nodes_of(bl)?;
    let n = blv.len();
    let mut items: Vec<(usize, usize, i64)> = vec![];
    for (i, &b) in blv.iter().enumerate() {
        if tq(&cx.ir, b, "p")? && strip(&txt_or(&cx.ir, b)?).is_empty() {
            continue;
        }
        if let Some((kd, num)) = typed(cx, b)? {
            items.push((i, kd, num));
        }
    }
    let mut chains: Vec<Vec<(usize, usize, i64)>> = vec![];
    let mut cur: Vec<(usize, usize, i64)> = vec![];
    let mut sec_prev: i64 = -1;
    for it in items {
        let (i, kd, num) = it;
        let mut brk = false;
        if sec_prev >= 0 {
            for x in &blv[(sec_prev as usize + 1).min(n)..i] {
                if tq(&cx.ir, *x, "p")? && (cx.ir.gtruthy(*x, OUTLINE) || role_eq(&cx.ir, *x, "heading")) {
                    brk = true;
                    break;
                }
            }
        }
        if !cur.is_empty() && (brk || kd != cur[cur.len() - 1].1 || num != cur[cur.len() - 1].2 + 1) {
            chains.push(std::mem::take(&mut cur));
        }
        cur.push(it);
        sec_prev = i as i64;
    }
    if !cur.is_empty() {
        chains.push(cur);
    }
    let mut plan: Vec<(Vec<(usize, usize, i64)>, HashMap<usize, Vec<NId>>)> = vec![];
    for ch in chains {
        if ch.len() < 2 {
            continue;
        }
        let mut kids: HashMap<usize, Vec<NId>> = HashMap::new();
        for k in 0..ch.len() {
            let i = ch[k].0;
            let end = if k + 1 < ch.len() { ch[k + 1].0 } else { n };
            let mut grp: Vec<NId> = vec![];
            for j in i + 1..end {
                let b = blv[j];
                if tq(&cx.ir, b, "p")? && strip(&txt_or(&cx.ir, b)?).is_empty() {
                    continue;
                }
                if decl(&cx.ir, b)? {
                    grp.push(b);
                } else {
                    break;
                }
            }
            let pl = left_of(&cx.ir, blv[i])?;
            if !grp.is_empty() {
                let mut all = true;
                for g in &grp {
                    if !(left_of(&cx.ir, *g)? > pl) {
                        all = false;
                        break;
                    }
                }
                if all {
                    kids.insert(i, grp);
                }
            }
        }
        plan.push((ch, kids));
    }
    let kinds: HashSet<usize> = plan.iter().filter(|(_, k)| !k.is_empty()).map(|(c, _)| c[0].1).collect();
    for (ch, kids) in &plan {
        if kids.is_empty() && !(cx.hc.on("typparent2")? && kinds.contains(&ch[0].1)) {
            continue;
        }
        for &(i, kd, num) in ch {
            let b = blv[i];
            if li_t(&cx.ir, b)?.is_none() {
                if kd == 0 {
                    let t = cx.ir.req_str(b, TEXT)?.to_string();
                    if let Some(m) = rx::search(srx(146), &t)? {
                        let g1 = m.group(1).ok_or_else(|| Bail("sub group".into()))?;
                        let rest: String = m.chars[m.end(0) as usize..].iter().collect();
                        let head: String = m.chars[..m.start(0) as usize].iter().collect();
                        let nt = format!("{}{}. {}", head, g1, rest);
                        cx.ir.set(b, TEXT, vstr(&nt));
                    }
                }
                let l = new_li(&mut cx.ir, true, &format!("{}.", num), false);
                cx.ir.set(b, LIST, l);
            }
            txt(&cx.ir, b)?;
            if let Some(g) = kids.get(&i) {
                if !g.is_empty() {
                    let mut mn = i64::MAX;
                    for x in g {
                        let ln = li_node(&cx.ir, *x)?;
                        mn = mn.min(level_i(&cx.ir, ln)?);
                    }
                    for x in g {
                        let bl_ = li_node(&cx.ir, b)?;
                        let xl = li_node(&cx.ir, *x)?;
                        let lv = (level_i(&cx.ir, bl_)? + 1 + level_i(&cx.ir, xl)? - mn).min(5);
                        cx.ir.set(xl, LEVEL, Val::Int(lv));
                    }
                }
            }
        }
    }
    Ok(())
}

pub fn captions(cx: &mut Cx, blocks: LId) -> R<()> {
    let bv = cx.ir.list(blocks).clone();
    for (i, v) in bv.iter().enumerate() {
        let b = nd(v)?;
        if !tq(&cx.ir, b, "p")? || !role_par(&cx.ir, b) || cx.ir.gtruthy(b, LIST) {
            continue;
        }
        let t = txt(&cx.ir, b)?;
        if !tis(S::caption(), &t)? || clen(cx.ir.req_str(b, TEXT)?) > 150 {
            continue;
        }
        if cx.ir.gtruthy(b, _BANNER) && cx.hc.on("tabpart")? {
            continue;
        }
        let mut any = false;
        for j in [i as i64 - 1, i as i64 + 1] {
            if j >= 0 && (j as usize) < bv.len() {
                let x = nd(&bv[j as usize])?;
                if tin(&cx.ir, x, &["table", "figure"])? {
                    any = true;
                    break;
                }
            }
        }
        if any {
            cx.ir.set(b, ROLE, vstr("caption"));
        }
    }
    Ok(())
}

const ARROWS: &str = "\u{21d2}\u{21e8}\u{2794}\u{279c}\u{2799}\u{279b}\u{279d}\u{279e}";
fn is_arrow(ir: &Ir, b: Option<NId>) -> R<bool> {
    let Some(b) = b else { return Ok(false) };
    if !tq(ir, b, "p")? {
        return Ok(false);
    }
    let l = li_or(ir, b, false)?;
    let mk: Rc<str> = match l {
        None => Rc::from(""),
        Some(x) => match ir.get(x, MARKER) {
            None => Rc::from(""),
            Some(Val::Str(s)) => s.clone(),
            _ => return bail("marker type"),
        },
    };
    let first = head(&mk, 1);
    if !ARROWS.contains(first) {
        return Ok(false);
    }
    Ok(!mk.is_empty())
}
pub fn lone_arrows(cx: &mut Cx, blocks: LId) -> R<()> {
    let bv = cx.ir.list(blocks).clone();
    for k in 0..bv.len() {
        let b = nd(&bv[k])?;
        if tq(&cx.ir, b, "box")? {
            let kids = match cx.ir.get(b, KIDS) {
                None => continue,
                Some(Val::List(l)) => *l,
                _ => return bail("kids type"),
            };
            lone_arrows(cx, kids)?;
        } else if is_arrow(&cx.ir, Some(b))? {
            let prev = if k > 0 { Some(nd(&bv[k - 1])?) } else { None };
            let nxt = if k + 1 < bv.len() { Some(nd(&bv[k + 1])?) } else { None };
            let pl = match prev {
                Some(p) => tq(&cx.ir, p, "p")? && cx.ir.gtruthy(p, LIST),
                None => false,
            };
            if pl {
                continue;
            }
            let nl = match nxt {
                Some(p) => tq(&cx.ir, p, "p")? && cx.ir.gtruthy(p, LIST),
                None => false,
            };
            if nl {
                continue;
            }
            if cx.hc.on("arrownest")? && cx.hc.fmt_in(&["hwp", "hwpx"]) {
                let mut j = k as i64 - 1;
                let mut par: Option<NId> = None;
                while j >= 0 && k as i64 - j <= 4 && tq(&cx.ir, nd(&bv[j as usize])?, "p")? {
                    let x = nd(&bv[j as usize])?;
                    let xl = li_t(&cx.ir, x)?;
                    let cond = match xl {
                        Some(l) if cx.ir.gtruthy(l, NOTE) => true,
                        Some(_) => false,
                        None => tis(227, &txt(&cx.ir, x)?)?,
                    };
                    if cond {
                        j -= 1;
                        continue;
                    }
                    if let Some(l) = xl {
                        let ok = match cx.ir.get(l, MARKER) {
                            None | Some(Val::None) => false,
                            Some(Val::Str(s)) => matches!(&**s, "\u{3147}" | "o" | "\u{25cb}" | "\u{25e6}"),
                            Some(v) => {
                                if cx.ir.truthy(v) {
                                    false
                                } else {
                                    false
                                }
                            }
                        };
                        if ok {
                            par = Some(x);
                        }
                    }
                    break;
                }
                if let Some(p) = par {
                    let pln = li_node(&cx.ir, p)?;
                    let lv = level_i(&cx.ir, pln)? + 1;
                    let bln = li_node(&cx.ir, b)?;
                    cx.ir.set(bln, LEVEL, Val::Int(lv));
                    txt(&cx.ir, b)?;
                    continue;
                }
            }
            cx.ir.pop(b, LIST);
        }
    }
    Ok(())
}

struct Prev {
    left: f64,
    kind: String,
    level: i64,
    pos: usize,
    stack: Option<Vec<String>>,
    page: Val,
    text: Rc<str>,
}
struct Ctx {
    blocks: LId,
    dash: DashCache,
}
struct W {
    run: Vec<NId>,
    pos: HashMap<NId, usize>,
    kvotes: Vec<(String, Vec<(Option<String>, i64)>)>,
    prev: Option<Prev>,
}

fn liststart(t: &str) -> R<bool> {
    Ok(pm(D::LISTSTART, 0, t, Mode::Match)?.is_some())
}
fn typp_cond(cx: &mut Cx) -> R<bool> {
    Ok((cx.hc.fmt_is("docx") || (cx.hc.fmt_is("doc") && cx.hc.on("dltypparent")?)) && cx.hc.on("typparent")?)
}
fn first_item(ir: &Ir, run: &[NId]) -> R<Option<NId>> {
    for &x in run {
        let l = li_node(ir, x)?;
        if !ir.gtruthy(l, EXPLICIT) && !ir.gtruthy(l, NOTE) {
            return Ok(Some(x));
        }
    }
    Ok(None)
}
fn items_of(ir: &Ir, run: &[NId]) -> R<Vec<NId>> {
    let mut out = vec![];
    for &x in run {
        if li_t(ir, x)?.is_some() {
            let l = li_node(ir, x)?;
            if !ir.gtruthy(l, EXPLICIT) && !ir.gtruthy(l, NOTE) {
                out.push(x);
            }
        }
    }
    Ok(out)
}
fn gt_page(a: &Val, b: &Val) -> R<bool> {
    Ok(numf(a)? > numf(b)?)
}
fn btw_all(ir: &Ir, btw: &[Val]) -> R<bool> {
    for v in btw {
        let x = nd(v)?;
        if !tq(ir, x, "p")? {
            continue;
        }
        let t = txt_or(ir, x)?;
        if strip(&t).is_empty() && !ir.gtruthy(x, LIST) {
            continue;
        }
        if role_eq(ir, x, "heading") && tis(238, &t)? {
            continue;
        }
        if tis(NOTE_RE, &t)? {
            continue;
        }
        return Ok(false);
    }
    Ok(true)
}
fn btw_any_box_table(ir: &Ir, btw: &[Val]) -> R<bool> {
    for v in btw {
        if tin(ir, nd(v)?, &["box", "table"])? {
            return Ok(true);
        }
    }
    Ok(false)
}

fn close(cx: &mut Cx, cc: &mut Ctx, w: &mut W, bl: LId) -> R<()> {
    if w.run.is_empty() {
        return Ok(());
    }
    let fmt_hw = cx.hc.fmt_in(&["hwp", "hwpx"]);
    let mut lefts: Vec<f64> = vec![];
    for &b in &w.run {
        let l = li_or(&cx.ir, b, true)?;
        if !ogt(&cx.ir, l, NEST) {
            lefts.push(left_of(&cx.ir, b)?);
        }
    }
    sort_dedup(&mut lefts);
    let mut npx = false;
    {
        let mut any_np = false;
        for &b in &w.run {
            if cx.ir.gtruthy(b, _NESTPAR) {
                any_np = true;
                break;
            }
        }
        if any_np && cx.hc.on("nestpar")? {
            let mut lx = vec![];
            for &b in &w.run {
                let l = li_or(&cx.ir, b, true)?;
                if !ogt(&cx.ir, l, NEST) && !cx.ir.gtruthy(b, _NESTPAR) {
                    lx.push(left_of(&cx.ir, b)?);
                }
            }
            sort_dedup(&mut lx);
            if lx.len() > 1 {
                lefts = lx;
                npx = true;
            }
        }
    }
    let mut lvdone: HashMap<NId, i64> = HashMap::new();
    let mut lmap: Vec<(f64, i64)> = vec![];
    let clu = if cx.hc.on("leftclu")? && fmt_hw { true } else { cx.hc.on("odtlistclu")? && cx.hc.fmt_is("odt") };
    if clu && lefts.len() > 1 {
        let tol = if cx.hc.fmt_is("odt") { 6.0 } else { 1000.0 };
        let mut cl = 0i64;
        for i in 0..lefts.len() {
            if i > 0 && lefts[i] - lefts[i - 1] > tol {
                cl += 1;
            }
            lmap.push((lefts[i], cl));
        }
        if cl == 0 {
            lefts.truncate(1);
        } else {
            lefts = (0..=cl).map(|x| x as f64).collect();
        }
    }
    let mut stack: Vec<String> = vec![];
    let mut last_lv: i64 = 0;
    let mut forced: Option<i64> = None;

    if cx.hc.on("r151Asum")? && fmt_hw && lefts.len() <= 1 && w.prev.is_none() {
        let its = items_of(&cx.ir, &w.run)?;
        let mut ks = vec![];
        for &x in &its {
            ks.push(marker_kind(&cx.ir, x)?);
        }
        let mut n = 0;
        while n < ks.len() && ks[n] == ks[0] {
            n += 1;
        }
        if n >= 2 && n < ks.len() && matches!(ks[0].as_str(), "b:-" | "b:\u{2013}" | "b:\u{2014}") && clen(&ks[n]) == 3 && "\u{25a1}\u{25a0}\u{25c8}\u{25cb}\u{3147}\u{274d}\u{25c7}\u{25aa}\u{25cf}".contains(ks[n].chars().nth(2).unwrap()) && {
            let mut same = true;
            for q in 0..n {
                if !(its[q] == w.run[q] || cx.ir.eq(&Val::Node(its[q]), &Val::Node(w.run[q]))) {
                    same = false;
                    break;
                }
            }
            same
        } {
            for q in 0..n {
                let x = w.run[q];
                let l = li_node(&cx.ir, x)?;
                cx.ir.set(l, LEVEL, Val::Int(0));
                txt(&cx.ir, x)?;
            }
            w.run.drain(..n);
        }
    }
    if cx.hc.on("ptopdepth")? && fmt_hw && w.prev.is_some() && lefts.len() <= 1 {
        let f0 = first_item(&cx.ir, &w.run)?;
        let (pl, plv, ppos, pk) = {
            let p = w.prev.as_ref().unwrap();
            (p.left, p.level, p.pos, p.kind.clone())
        };
        if let Some(f0) = f0 {
            if plv > 0 && (left_of(&cx.ir, f0)? - pl).abs() <= 1000.0 && marker_kind(&cx.ir, f0)? == pk {
                let d = w.pos.get(&f0).map(|x| *x as i64).unwrap_or(-99) - ppos as i64;
                if 0 < d && d <= 3 {
                    forced = Some(plv);
                }
            }
        }
    }
    if cx.hc.on("ptopstack")? && fmt_hw && w.prev.as_ref().map(|p| p.stack.as_ref().map(|s| !s.is_empty()).unwrap_or(false)).unwrap_or(false) && lefts.len() <= 1 {
        let f0 = first_item(&cx.ir, &w.run)?;
        let (pl, ppos, pstack, ppg) = {
            let p = w.prev.as_ref().unwrap();
            (p.left, p.pos, p.stack.clone().unwrap(), p.page.clone())
        };
        if let Some(f0) = f0 {
            let pg = page_of(&cx.ir, f0);
            if !pg.is_none() && !ppg.is_none() && gt_page(&pg, &ppg)? && (left_of(&cx.ir, f0)? - pl).abs() <= 0.0 && pstack.contains(&marker_kind(&cx.ir, f0)?) {
                let d = w.pos.get(&f0).map(|x| *x as i64).unwrap_or(-99) - ppos as i64;
                if 0 < d && d <= 3 {
                    let blv = cx.ir.list(bl).clone();
                    let fp = w.pos[&f0];
                    let mut all = true;
                    for k_ in ppos + 1..fp {
                        let bk = nd(&blv[k_])?;
                        if !tq(&cx.ir, bk, "box")? {
                            all = false;
                            break;
                        }
                        let kids = match cx.ir.get(bk, KIDS) {
                            None => vec![],
                            Some(Val::List(l)) => cx.ir.list(*l).clone(),
                            _ => return bail("kids type"),
                        };
                        let mut anyb = false;
                        for xv in &kids {
                            let x_ = nd(xv)?;
                            if matches!(cx.ir.get(x_, T), Some(Val::Str(s)) if &**s == "p") {
                                let t = txt_or(&cx.ir, x_)?;
                                if tis(BULLET, &t)? {
                                    anyb = true;
                                    break;
                                }
                            }
                        }
                        if !anyb {
                            all = false;
                            break;
                        }
                    }
                    if all {
                        stack = pstack.clone();
                    }
                }
            }
        }
    }
    if cx.hc.on("ptopcont")? && fmt_hw && w.prev.as_ref().map(|p| p.stack.as_ref().map(|s| !s.is_empty()).unwrap_or(false)).unwrap_or(false) && lefts.len() <= 1 && forced.is_none() {
        let f0 = first_item(&cx.ir, &w.run)?;
        let (pl, pk, plv, ppos, pst, ppg, ptxt) = {
            let p = w.prev.as_ref().unwrap();
            (p.left, p.kind.clone(), p.level, p.pos, p.stack.clone().unwrap(), p.page.clone(), p.text.clone())
        };
        if let Some(f0) = f0 {
            let pg = page_of(&cx.ir, f0);
            if plv > 0 && !pg.is_none() && !ppg.is_none() && gt_page(&pg, &ppg)? {
                let d = w.pos.get(&f0).map(|x| *x as i64).unwrap_or(-99) - ppos as i64;
                if d == 2 && (left_of(&cx.ir, f0)? - pl).abs() <= 0.0 && marker_kind(&cx.ir, f0)? == pk && !tsearch(237, &ptxt)? {
                    let nb = nd(&cx.ir.list(bl)[ppos + 1])?;
                    if tq(&cx.ir, nb, "p")? && !cx.ir.gtruthy(nb, LIST) && role_par(&cx.ir, nb) && {
                        let a = page_of(&cx.ir, nb);
                        cx.ir.eq(&a, &pg)
                    } && !tis(BULLET, &txt_or(&cx.ir, nb)?)?
                    {
                        stack = pst;
                    }
                }
            }
        }
    }
    if cx.hc.on("r151Acap")? && fmt_hw && lefts.len() <= 1 && forced.is_none() && stack.is_empty() && w.prev.as_ref().map(|p| p.stack.as_ref().map(|s| !s.is_empty()).unwrap_or(false)).unwrap_or(false) {
        let f0 = first_item(&cx.ir, &w.run)?;
        if let Some(f0) = f0 {
            let ppos = w.prev.as_ref().unwrap().pos;
            let fpos = w.pos.get(&f0).map(|x| *x as i64).unwrap_or(-1);
            if fpos > ppos as i64 && marker_kind(&cx.ir, f0)?.starts_with("b:") {
                let rk = doc_bullet_ranks(&cx.ir, cc.blocks)?;
                let ps0 = w.prev.as_ref().unwrap().stack.as_ref().unwrap()[0].clone();
                let kf = marker_kind(&cx.ir, f0)?;
                let blv = cx.ir.list(bl).clone();
                let btw: Vec<Val> = blv[ppos + 1..fpos as usize].to_vec();
                let mut pairs = 0;
                let mut its2: Vec<NId> = vec![];
                for v in &blv {
                    let x = nd(v)?;
                    if tq(&cx.ir, x, "p")? && li_t(&cx.ir, x)?.is_some() {
                        let l = li_node(&cx.ir, x)?;
                        if !cx.ir.gtruthy(l, EXPLICIT) && !cx.ir.gtruthy(l, NOTE) {
                            its2.push(x);
                        }
                    }
                }
                for q in 1..its2.len() {
                    if marker_kind(&cx.ir, its2[q - 1])? == ps0 && marker_kind(&cx.ir, its2[q])? == kf {
                        pairs += 1;
                    }
                }
                if ps0.starts_with("b:") && rk_get(&rk, k2(&ps0)) == Some(0) && rk_get(&rk, k2(&kf)).unwrap_or(0) == 1 && pairs >= 2 && kf != ps0 && btw.len() <= 12 && btw_any_box_table(&cx.ir, &btw)? && btw_all(&cx.ir, &btw)? {
                    let lim = rk_get(&rk, k2(&kf)).ok_or_else(|| Bail("rk".into()))?;
                    let mut sv: Vec<(usize, String)> = rk.iter().map(|(m, r)| (*r, format!("b:{}", m))).collect();
                    sv.sort_by_key(|e| e.0);
                    stack = sv.into_iter().filter(|e| e.0 < lim).map(|e| e.1).collect();
                    if stack.is_empty() || stack[0] != ps0 {
                        stack = vec![];
                    }
                }
            }
        }
    }
    if cx.hc.on("r151Acap2")? && fmt_hw && lefts.len() <= 1 && forced.is_none() && stack.is_empty() && w.prev.as_ref().map(|p| p.stack.as_ref().map(|s| !s.is_empty()).unwrap_or(false)).unwrap_or(false) {
        let f0 = first_item(&cx.ir, &w.run)?;
        if let Some(f0) = f0 {
            let ppos = w.prev.as_ref().unwrap().pos;
            let fpos = w.pos.get(&f0).map(|x| *x as i64).unwrap_or(-1);
            if fpos > ppos as i64 && marker_kind(&cx.ir, f0)?.starts_with("b:") {
                let kf = marker_kind(&cx.ir, f0)?;
                let vt: Vec<(Option<String>, i64)> = w.kvotes.iter().find(|e| e.0 == kf).map(|e| e.1.clone()).unwrap_or_default();
                let mut par: Option<String> = None;
                let mut best = i64::MIN;
                for (k_, c) in &vt {
                    if let Some(k_) = k_ {
                        if par.is_none() || *c > best {
                            par = Some(k_.clone());
                            best = *c;
                        }
                    }
                }
                let blv = cx.ir.list(bl).clone();
                let btw: Vec<Val> = blv[ppos + 1..fpos as usize].to_vec();
                let ps = w.prev.as_ref().unwrap().stack.clone().unwrap();
                if let Some(par) = par {
                    let none_c = vt.iter().find(|e| e.0.is_none()).map(|e| e.1).unwrap_or(0);
                    if best >= 2 && none_c == 0 && ps.contains(&par) && kf != par && btw.len() <= 12 && {
                        let mut anyx = false;
                        for v in &btw {
                            let x = nd(v)?;
                            if tq(&cx.ir, x, "box")? {
                                let kids = match cx.ir.get(x, KIDS) {
                                    None => vec![],
                                    Some(Val::List(l)) => cx.ir.list(*l).clone(),
                                    _ => return bail("kids type"),
                                };
                                for yv in &kids {
                                    let y = nd(yv)?;
                                    if matches!(cx.ir.get(y, T), Some(Val::Str(s)) if &**s == "p") && role_eq(&cx.ir, y, "heading") && !tis(238, &txt_or(&cx.ir, y)?)? {
                                        anyx = true;
                                        break;
                                    }
                                }
                                if anyx {
                                    break;
                                }
                            }
                        }
                        !anyx
                    } && btw_any_box_table(&cx.ir, &btw)?
                        && btw_all(&cx.ir, &btw)?
                    {
                        let ix = ps.iter().position(|x| *x == par).unwrap();
                        stack = ps[..=ix].to_vec();
                    }
                }
            }
        }
    }
    if cx.hc.on("sumnest")? && fmt_hw && lefts.len() <= 1 && forced.is_none() && stack.is_empty() {
        let f0 = first_item(&cx.ir, &w.run)?;
        let mut pb: Option<NId> = None;
        if let Some(f0) = f0 {
            let p = w.pos.get(&f0).copied().unwrap_or(0);
            if p > 0 {
                pb = Some(nd(&cx.ir.list(bl)[p - 1])?);
            }
        }
        if let Some(pb) = pb {
            if tq(&cx.ir, pb, "box")? {
                let kids: Vec<Val> = match cx.ir.get(pb, KIDS) {
                    None | Some(Val::None) => vec![],
                    Some(Val::List(l)) => cx.ir.list(*l).clone(),
                    Some(v) => {
                        if cx.ir.truthy(v) {
                            return bail("kids type");
                        }
                        vec![]
                    }
                };
                if kids.len() == 1 {
                    let k0 = nd(&kids[0])?;
                    if tq(&cx.ir, k0, "p")? && role_par(&cx.ir, k0) && cx.ir.gtruthy(k0, LIST) && tis(239, &txt_or(&cx.ir, k0)?)? {
                        let bold = match cx.ir.get(k0, STYLE) {
                            None | Some(Val::None) => false,
                            Some(Val::Node(s)) => cx.ir.gtruthy(*s, BOLD),
                            Some(v) => {
                                if cx.ir.truthy(v) {
                                    return bail("style type");
                                }
                                false
                            }
                        };
                        if !bold && marker_kind(&cx.ir, f0.unwrap())? != "b:\u{25a1}" {
                            stack = vec!["b:\u{25a1}".to_string()];
                        }
                    }
                }
            }
        }
    }
    if cx.hc.on("runtoprank")? && fmt_hw && lefts.len() <= 1 && forced.is_none() && stack.is_empty() {
        let rk = doc_bullet_ranks(&cx.ir, cc.blocks)?;
        let its = items_of(&cx.ir, &w.run)?;
        if !its.is_empty() {
            let k0 = marker_kind(&cx.ir, its[0])?;
            if k0.starts_with("b:") && rk_get(&rk, k2(&k0)).is_some() {
                let r0 = rk_get(&rk, k2(&k0)).unwrap();
                let mut hi: Vec<String> = vec![];
                for &x in &its {
                    let mk = marker_kind(&cx.ir, x)?;
                    if mk.starts_with("b:") {
                        if let Some(r) = rk_get(&rk, k2(&mk)) {
                            if r < r0 && !hi.contains(&mk) {
                                hi.push(mk);
                            }
                        }
                    }
                }
                hi.sort_by_key(|k| rk_get(&rk, k2(k)).unwrap());
                let ps: Option<Vec<String>> = w.prev.as_ref().and_then(|p| p.stack.clone());
                let mut hi2: Vec<String> = vec![];
                for k in hi {
                    if !matches!(k.as_str(), "b:\u{25a1}" | "b:\u{25a0}" | "b:\u{25c8}" | "b:\u{3147}") {
                        continue;
                    }
                    let ok = match &ps {
                        Some(p) if !p.is_empty() && p[0] == k => {
                            let pp = w.prev.as_ref().unwrap().pos;
                            let end = w.pos.get(&its[0]).copied().unwrap_or(0);
                            let mut anyh = false;
                            let blv = cx.ir.list(bl).clone();
                            let mut j = pp + 1;
                            while j < end {
                                let bj = nd(&blv[j])?;
                                if role_eq(&cx.ir, bj, "heading") {
                                    let t = txt_or(&cx.ir, bj)?;
                                    let g = match tmatch(BULLET, &t)? {
                                        Some(m) => m.group(1).unwrap_or_default(),
                                        None => String::new(),
                                    };
                                    if g == k2(&k) {
                                        anyh = true;
                                        break;
                                    }
                                }
                                j += 1;
                            }
                            !anyh
                        }
                        _ => false,
                    };
                    if ok {
                        hi2.push(k);
                    }
                }
                if !hi2.is_empty() {
                    stack = vec![hi2[0].clone()];
                }
            }
        }
    }
    if cx.hc.on("rankseed")? && fmt_hw && lefts.len() <= 1 && forced.is_none() && stack.is_empty() {
        let rk = doc_bullet_ranks(&cx.ir, cc.blocks)?;
        let mut ks: Vec<String> = vec![];
        for &x in &w.run {
            if li_t(&cx.ir, x)?.is_some() {
                let l = li_node(&cx.ir, x)?;
                if !cx.ir.gtruthy(l, EXPLICIT) && !cx.ir.gtruthy(l, NOTE) {
                    let k_ = marker_kind(&cx.ir, x)?;
                    if !ks.contains(&k_) {
                        ks.push(k_);
                    }
                }
            }
        }
        if ks.len() >= 2 && ks.iter().all(|k| k.starts_with("b:") && rk_get(&rk, k2(k)).is_some()) {
            let mut so = ks.clone();
            so.sort_by_key(|k| rk_get(&rk, k2(k)).unwrap());
            if so != ks && so[0] != ks[0] {
                stack = so;
            }
        }
    }

    let run: Vec<NId> = w.run.clone();
    for &b in &run {
        let l = li_or(&cx.ir, b, true)?;
        if ogt(&cx.ir, l, EXPLICIT) {
            continue;
        }
        let ln = li_node(&cx.ir, b)?;
        if cx.ir.gtruthy(ln, NOTE) {
            cx.ir.set(ln, LEVEL, Val::Int((last_lv + 1).min(5)));
            if cx.ir.gtruthy(ln, PARA) {
                cx.ir.pop(b, LIST);
            }
            continue;
        }
        let mut lv: i64;
        let mut np_hit: Option<(NId, i64)> = None;
        if npx && cx.ir.gtruthy(b, _NESTPAR) {
            let (first, second): (Option<NId>, Val) = match cx.ir.get(b, _NESTPAR) {
                Some(Val::Tuple(t)) if t.len() >= 2 => (if let Val::Node(n) = &t[0] { Some(*n) } else { None }, t[1].clone()),
                Some(Val::List(l)) if cx.ir.list(*l).len() >= 2 => {
                    let v = cx.ir.list(*l);
                    (if let Val::Node(n) = &v[0] { Some(*n) } else { None }, v[1].clone())
                }
                _ => return bail("_nestpar shape"),
            };
            if let Some(f) = first {
                if lvdone.contains_key(&f) {
                    match second {
                        Val::Int(d) => np_hit = Some((f, d)),
                        _ => return bail("_nestpar depth"),
                    }
                }
            }
        }
        if let Some((f, d)) = np_hit {
            lv = lvdone[&f] + d;
        } else if let Some(f) = forced {
            lv = f;
        } else if lefts.len() > 1 {
            let lf = left_of(&cx.ir, b)?;
            if !lmap.is_empty() {
                let key = lmap.iter().find(|e| e.0 == lf).map(|e| e.1).ok_or_else(|| Bail("lmap KeyError".into()))?;
                lv = lefts.iter().position(|v| *v == key as f64).ok_or_else(|| Bail("index".into()))? as i64;
            } else if lefts.contains(&lf) {
                lv = lefts.iter().position(|v| *v == lf).unwrap() as i64;
            } else {
                lv = lefts.iter().filter(|v| **v < lf).count() as i64;
            }
        } else {
            let k = marker_kind(&cx.ir, b)?;
            let first = w.run.first() == Some(&b);
            if let Some(ix) = stack.iter().position(|s| *s == k) {
                lv = ix as i64;
                stack.truncate(ix + 1);
            } else {
                stack.push(k.clone());
                lv = stack.len() as i64 - 1;
            }
            if !first {
                let pk = if lv > 0 { Some(stack[lv as usize - 1].clone()) } else { None };
                let pos_ = match w.kvotes.iter().position(|e| e.0 == k) {
                    Some(p) => p,
                    None => {
                        w.kvotes.push((k.clone(), vec![]));
                        w.kvotes.len() - 1
                    }
                };
                let d = &mut w.kvotes[pos_].1;
                match d.iter_mut().find(|e| e.0 == pk) {
                    Some(e) => e.1 += 1,
                    None => d.push((pk, 1)),
                }
            }
        }
        let _ = &mut lv;
        cx.ir.set(ln, LEVEL, Val::Int(lv.min(5)));
        lvdone.insert(b, lv);
        last_lv = lv.min(5);
    }
    if cx.hc.on("lstkidflat")? && (cx.hc.fmt_is("docx") || (cx.hc.fmt_is("doc") && cx.hc.on("dlkidflat")?)) {
        let mut its: Vec<NId> = vec![];
        for &x in &w.run {
            match cx.ir.get(x, LIST) {
                None | Some(Val::None) => {}
                Some(_) => its.push(x),
            }
        }
        let mut ix = 0usize;
        while ix < its.len() {
            let x0 = its[ix];
            let l0 = li_node(&cx.ir, x0)?;
            let skip = {
                let ir = &cx.ir;
                if ir.gtruthy(l0, EXPLICIT) || ir.gtruthy(l0, NOTE) || level_i(ir, l0)? < 1 || ix == 0 {
                    true
                } else {
                    let pl = li_node(ir, its[ix - 1])?;
                    level_i(ir, pl)? != ir.req_int(l0, LEVEL)? - 1 || !ir.gtruthy(pl, EXPLICIT)
                }
            };
            if skip {
                ix += 1;
                continue;
            }
            let k0 = marker_kind(&cx.ir, x0)?;
            let mut jx = ix + 1;
            let mut g: Vec<NId> = vec![];
            let l0lv = cx.ir.req_int(l0, LEVEL)?;
            while jx < its.len() {
                let y = its[jx];
                let ly = li_node(&cx.ir, y)?;
                if cx.ir.gtruthy(ly, EXPLICIT) || cx.ir.gtruthy(ly, NOTE) || marker_kind(&cx.ir, y)? != k0 || level_i(&cx.ir, ly)? >= l0lv || left_of(&cx.ir, y)? >= left_of(&cx.ir, x0)? {
                    break;
                }
                g.push(y);
                jx += 1;
            }
            for y in g {
                txt(&cx.ir, y)?;
                let ly = li_node(&cx.ir, y)?;
                cx.ir.set(ly, LEVEL, Val::Int(l0lv));
            }
            ix = jx.max(ix + 1);
        }
    }
    let mut li_: Option<NId> = None;
    for &x in w.run.iter().rev() {
        if cx.ir.has(x, LIST) {
            let l = li_node(&cx.ir, x)?;
            if !cx.ir.gtruthy(l, EXPLICIT) && !cx.ir.gtruthy(l, NOTE) && w.pos.contains_key(&x) {
                li_ = Some(x);
                break;
            }
        }
    }
    w.prev = match li_ {
        Some(x) => {
            let l = li_node(&cx.ir, x)?;
            let level = cx.ir.req_int(l, LEVEL)?;
            Some(Prev {
                left: left_of(&cx.ir, x)?,
                kind: marker_kind(&cx.ir, x)?,
                level,
                pos: w.pos[&x],
                stack: if lefts.len() <= 1 && forced.is_none() { Some(stack.clone()) } else { None },
                page: page_of(&cx.ir, x),
                text: txt(&cx.ir, x)?,
            })
        }
        None => None,
    };
    w.run.clear();
    Ok(())
}

fn walk(cx: &mut Cx, cc: &mut Ctx, bl: LId) -> R<()> {
    let bls: Vec<Val> = cx.ir.list(bl).clone();
    if bls.len() <= 1 {
        let mut slow = false;
        if let Some(v) = bls.first() {
            let b0 = nd(v)?;
            if !tq(&cx.ir, b0, "p")? {
                slow = true;
            } else if role_par(&cx.ir, b0) && !cx.ir.gtruthy(b0, PLAIN_LINE) {
                if cx.ir.gtruthy(b0, LIST) || liststart(&txt(&cx.ir, b0)?)? {
                    slow = true;
                }
            }
        }
        if !slow {
            if typp_cond(cx)? {
                typparent(cx, bl)?;
            }
            return Ok(());
        }
    }
    let blv: Vec<NId> = cx.ir.nodes_of(bl)?;
    let mut w = W { run: vec![], pos: HashMap::new(), kvotes: vec![], prev: None };
    for (ix, x) in blv.iter().enumerate() {
        w.pos.insert(*x, ix);
    }
    let mut chains: Vec<Vec<NId>> = vec![];
    let mut cur: Vec<NId> = vec![];
    let (mut nxt, mut last): (i64, i64) = (1, -99);
    for (ix, &b) in blv.iter().enumerate() {
        let tocl = cx.ir.gtruthy(b, crate::tir::sym::sym("_tocl")) && cx.hc.fmt_in(&["docx", "doc", "rtf", "odt", "hwp", "hwpx"]) && cx.hc.on("tocstyle")?;
        if tq(&cx.ir, b, "p")? && role_par(&cx.ir, b) && !cx.ir.gtruthy(b, LIST) && !tocl {
            let t = txt(&cx.ir, b)?;
            if !matches!(t.trim_start_matches(crate::util::is_space).chars().next(), Some(c) if is_nd(c)) {
                continue;
            }
            let Some(m) = tmatch(BARENUM, &t)? else { continue };
            if cx.ir.gtruthy(b, IN_DIAGRAM) && cx.hc.on("numseqdgm")? {
                continue;
            }
            let n = py_int(&m.group(1).ok_or_else(|| Bail("barenum group".into()))?)?.ok_or_else(|| Bail("int".into()))?;
            if !cur.is_empty() && n == nxt && ix as i64 - last <= 4 {
                cur.push(b);
                nxt += 1;
                last = ix as i64;
            } else if n == 1 {
                chains.push(std::mem::take(&mut cur));
                cur = vec![b];
                nxt = 2;
                last = ix as i64;
            }
        }
    }
    chains.push(cur);
    if cx.hc.on("numseq")? {
        for ch in &chains {
            if cx.hc.on("numseqlong")? && ch.len() >= 3 {
                let mut ls: Vec<usize> = vec![];
                for &b in ch {
                    ls.push(clen(&txt(&cx.ir, b)?));
                }
                ls.sort();
                let mut nsent = 0;
                for &b in ch {
                    if tsearch(240, &txt(&cx.ir, b)?)? {
                        nsent += 1;
                    }
                }
                if ls[ls.len() / 2] > 100 && nsent * 2 >= ch.len() {
                    continue;
                }
            }
            if ch.len() >= 3 {
                let mut c = 0;
                for &b in ch {
                    if tis(241, &txt(&cx.ir, b)?)? {
                        c += 1;
                    }
                }
                if c * 2 < ch.len() {
                    for &b in ch {
                        let l = new_li(&mut cx.ir, false, "n", true);
                        cx.ir.set(b, LIST, l);
                        cx.ir.req_str(b, TEXT)?;
                    }
                }
            }
        }
    }
    let mut arab_ids: HashSet<NId> = HashSet::new();
    if cx.hc.on("arabenum")? {
        let mut idx: Vec<usize> = vec![];
        for (k, &x) in blv.iter().enumerate() {
            if tq(&cx.ir, x, "p")? && role_par(&cx.ir, x) && !cx.ir.gtruthy(x, LIST) && tis(242, &txt(&cx.ir, x)?)? {
                idx.push(k);
            }
        }
        for u in 0..idx.len() {
            let k = idx[u];
            if (u > 0 && k - idx[u - 1] <= 2) || (u + 1 < idx.len() && idx[u + 1] - k <= 2) {
                arab_ids.insert(blv[k]);
            }
        }
    }
    let mut drop: HashSet<NId> = HashSet::new();
    let fmt_hw = cx.hc.fmt_in(&["hwp", "hwpx"]);
    for &b in &blv {
        if cx.ir.gtruthy(b, FLATNOTE) && !w.run.is_empty() && (cx.hc.on("pptxnestnote")? || cx.hc.on("pptnestnote")?) {
            continue;
        }
        if cx.ir.gtruthy(b, PLAIN_LINE) {
            close(cx, cc, &mut w, bl)?;
            continue;
        }
        if tq(&cx.ir, b, "p")? && role_par(&cx.ir, b) {
            let txt_ = txt(&cx.ir, b)?;
            let t: &str = &txt_;
            let ls = liststart(t)?;
            if !w.run.is_empty() && !cx.ir.gtruthy(b, LIST) && cx.hc.on("listcont")? && tis(243, t)? && !cx.hc.fmt_in(&["pptx", "ppt", "odp"]) && !tis(244, t)? && {
                let rl = li_or(&cx.ir, *w.run.last().unwrap(), true)?;
                !ogt(&cx.ir, rl, NOTE)
                    // a word processor's own list: a paragraph back at the margin is body text, not the rest of the item
                    && !(cx.hc.fmt_in(&["docx", "doc", "odt", "rtf"]) && ogt(&cx.ir, rl, EXPLICIT) && left_of(&cx.ir, b)? == 0.0)
            } && (!ls || (!tis(BULLET, t)? && !tis(ENUM, t)?))
            {
                let prev = *w.run.last().unwrap();
                let pt_ = txt(&cx.ir, prev)?;
                let pt = rstrip(&pt_);
                if !pt.is_empty() && clen(pt) > 12 && tsearch(245, pt)? && !cx.ir.gtruthy(prev, LINKS) && !cx.ir.gtruthy(b, LINKS) {
                    let nt = format!("{} {}", pt, strip(t));
                    cx.ir.set(prev, TEXT, vstr(&nt));
                    drop.insert(b);
                    continue;
                }
            }
            if !cx.ir.gtruthy(b, LIST) && cx.hc.on("puarule")? && ls && rx::is_full(srx(246), t)? {
                cx.ir.set(b, ROLE, vstr("comment"));
                close(cx, cc, &mut w, bl)?;
                continue;
            }
            if cx.ir.gtruthy(b, LIST) && cx.hc.on("dashsublist")? && fmt_hw && {
                let ln = li_node(&cx.ir, b)?;
                !cx.ir.gtruthy(ln, ORDERED) && !cx.ir.gtruthy(ln, NOTE) && {
                    let mk: Rc<str> = match cx.ir.get(ln, MARKER) {
                        None | Some(Val::None) => Rc::from(""),
                        Some(Val::Str(s)) => s.clone(),
                        Some(v) => {
                            if cx.ir.truthy(v) {
                                return bail("marker type");
                            }
                            Rc::from("")
                        }
                    };
                    matches!(head(&mk, 1), "-" | "\u{2013}" | "\u{2014}")
                }
            } && !cx.ir.gtruthy(b, super::sym::sym("_dashitem")) && tis(DASHSUB_RE, &t.replace('\n', " "))?
            {
                cx.ir.pop(b, LIST);
                cx.ir.set(b, DASHSUB, Val::Bool(true));
                cx.ir.set(b, TEXT, vstr(&t.replace('\n', " ")));
            }
            if !cx.ir.gtruthy(b, LIST) && ls && tis(NOTE_RE, t)? {
                let mut nn = false;
                if !w.run.is_empty() && cx.hc.on("notenest")? && fmt_hw && tis(S::STARNOTE_RE, t)? {
                    nn = note_after_item(&cx.ir, bl, b, false)?;
                }
                let pn = !nn && cx.hc.on("notenest")? && fmt_hw && note_after_item(&cx.ir, bl, b, true)?;
                let cond = nn || {
                    if !w.run.is_empty() && cx.hc.on("notelist")? {
                        let nbv = note_between(&cx.ir, bl, b)?;
                        cx.ir.truthy(&nbv) && !pn
                    } else {
                        false
                    }
                };
                if cond && !cx.ir.gtruthy(b, FLATNOTE) {
                    let mut items = vec![(LEVEL, Val::Int(0)), (ORDERED, Val::Bool(false)), (MARKER, vstr("*")), (STRIP, Val::Bool(false)), (NOTE, Val::Bool(true))];
                    if cx.hc.on("notelist_hwp")? && cx.hc.fmt_is("hwp") && !nn {
                        items.push((PARA, Val::Bool(true)));
                    }
                    if nn {
                        items.push((NEST, Val::Bool(true)));
                    }
                    let l = cx.ir.new_node(items);
                    cx.ir.set(b, LIST, Val::Node(l));
                    w.run.push(b);
                    continue;
                }
            } else if !cx.ir.gtruthy(b, LIST) && cx.hc.on("dashsub")? && !cx.ir.gtruthy(b, super::sym::sym("_dashitem")) && ls && tis(DASHSUB_RE, t)? {
                cx.ir.set(b, DASHSUB, Val::Bool(true));
            } else if !cx.ir.gtruthy(b, LIST) && !cx.ir.gtruthy(b, MAIL_NOLIST) && !(cx.ir.gtruthy(b, DASHSUB) && cx.hc.on("dashsublist")?) {
                let mut m = if ls { tmatch(BULLET, t)? } else { None };
                if let Some(mm) = &m {
                    let g = mm.group(1);
                    if matches!(g.as_deref(), Some("\u{2013}") | Some("\u{2014}")) && cx.hc.fmt_is("epub") && cx.hc.on("epubdash")? && !dash_ok(&cx.ir, &mut cc.dash, bl, b)? {
                        m = None;
                    }
                }
                if let Some(mm) = &m {
                    if cx.hc.fmt_in(&["pptx", "ppt", "odp"]) && cx.hc.on("slidedash")? {
                        let g0 = mm.group(0).ok_or_else(|| Bail("group".into()))?;
                        let g = mm.group(1).ok_or_else(|| Bail("group".into()))?;
                        if !slide_marker_ok(&cx.ir, bl, b, t, &g0, &g)? {
                            m = None;
                        }
                    }
                }
                if m.as_ref().map_or(false, |mm| mm.group(1).as_deref() == Some("+")) && cx.hc.on("plusnum")? {
                    let rest = t.trim_start_matches(crate::util::is_space);
                    if rest.strip_prefix('+').and_then(|x| x.chars().next()).map_or(false, crate::pyuni::re_digit::<char>) {
                        m = None;
                    }
                }
                if m.is_none() && cx.hc.on("glyphbu")? && fmt_hw {
                    m = if ls { pm(D::GLYPHBU_RE, 0, t, Mode::Match)? } else { None };
                    if m.is_none() && !w.run.is_empty() && cx.hc.on("arrowbu")? {
                        let pat: &'static str = if cx.hc.on("hookbu")? { D::ARROWBU_HOOK } else { D::ARROWBU };
                        m = pm(pat, 0, t, Mode::Match)?;
                    }
                    if let Some(mm) = &m {
                        let g = mm.group(1).ok_or_else(|| Bail("group".into()))?;
                        if t.matches(g.as_str()).count() >= 2 {
                            m = None;
                        }
                    }
                }
                let e = if ls { tmatch(ENUM, t)? } else { None };
                if m.is_none() && e.is_none() && arab_ids.contains(&b) {
                    let l = new_li(&mut cx.ir, false, "ar", true);
                    cx.ir.set(b, LIST, l);
                    w.run.push(b);
                    continue;
                }
                let tl = clen(t);
                if let Some(mm) = m.as_ref().filter(|mm| tl > mlen0(mm)) {
                    let g = mm.group(1).ok_or_else(|| Bail("group".into()))?;
                    let l = new_li(&mut cx.ir, false, &g, true);
                    cx.ir.set(b, LIST, l);
                } else if let Some(ee) = e.as_ref().filter(|ee| tl > mlen0(ee)) {
                    let g = ee.group(1).ok_or_else(|| Bail("group".into()))?;
                    let l = new_li(&mut cx.ir, true, &g, false);
                    cx.ir.set(b, LIST, l);
                }
            }
            if cx.ir.gtruthy(b, LIST) {
                w.run.push(b);
                continue;
            }
        }
        close(cx, cc, &mut w, bl)?;
        if tq(&cx.ir, b, "box")? {
            let k = cx.ir.req_list(b, KIDS)?;
            walk(cx, cc, k)?;
        } else if tq(&cx.ir, b, "table")? {
            let rows = cx.ir.req_list(b, ROWS)?;
            for rv in cx.ir.list(rows).clone() {
                let rl = list_id(&rv)?;
                for cv in cx.ir.list(rl).clone() {
                    let c = nd(&cv)?;
                    let k = cx.ir.req_list(c, KIDS)?;
                    walk(cx, cc, k)?;
                }
            }
        }
    }
    close(cx, cc, &mut w, bl)?;
    if !drop.is_empty() {
        let nv: Vec<Val> = cx.ir.list(bl).iter().filter(|x| !matches!(x, Val::Node(n) if drop.contains(n))).cloned().collect();
        cx.ir.touch_list(bl);
        cx.ir.lists[bl as usize].v = nv;
    }
    if typp_cond(cx)? {
        typparent(cx, bl)?;
    }
    Ok(())
}
fn dash_items(cx: &mut Cx, bl: LId, under: &mut bool) -> R<()> {
    for bv in cx.ir.list(bl).clone() {
        if tq(&cx.ir, node(&bv)?, "box")? {
            let k = cx.ir.req_list(node(&bv)?, KIDS)?;
            dash_items(cx, k, under)?;
        } else if tq(&cx.ir, node(&bv)?, "table")? {
            let rows = cx.ir.req_list(node(&bv)?, ROWS)?;
            for row in cx.ir.list(rows).clone() {
                let r = list_id(&row)?;
                for c in cx.ir.list(r).clone() {
                    let k = cx.ir.req_list(node(&c)?, KIDS)?;
                    dash_items(cx, k, under)?;
                }
            }
        } else if tq(&cx.ir, node(&bv)?, "p")? {
            let b = node(&bv)?;
            let raw = txt(&cx.ir, b)?;
            let t = strip(&raw);
            if t.is_empty() {
                continue;
            }
            if matches!(cx.ir.get(b, ROLE), Some(Val::Str(r)) if &**r == "heading") {
                *under = true;
            } else if *under && role_par(&cx.ir, b) {
                let first: Option<char> = if cx.ir.gtruthy(b, LIST) {
                    let ln = li_node(&cx.ir, b)?;
                    match cx.ir.get(ln, MARKER) {
                        None | Some(Val::None) => None,
                        Some(Val::Str(m)) => m.chars().next(),
                        _ => return bail("marker type"),
                    }
                } else {
                    t.chars().next()
                };
                if !matches!(first, Some('-') | Some('\u{2013}')) {
                    *under = false;
                } else if tis(DASHSUB_RE, &t.replace('\n', " "))? && matches!(t.chars().last(), Some('-') | Some('\u{2013}')) {
                    cx.ir.set(b, super::sym::sym("_dashitem"), Val::Bool(true));
                }
            }
        }
    }
    Ok(())
}
pub fn lists(cx: &mut Cx, blocks: LId) -> R<()> {
    if cx.hc.on("dashitem")? {
        let mut under = false;
        dash_items(cx, blocks, &mut under)?;
    }
    let mut cc = Ctx { blocks, dash: None };
    walk(cx, &mut cc, blocks)
}

fn f_lists(cx: &mut Cx, a: &[Val]) -> R<Val> {
    lists(cx, list_id(arg(a, 0)?)?)?;
    Ok(Val::None)
}
fn f_typparent(cx: &mut Cx, a: &[Val]) -> R<Val> {
    typparent(cx, list_id(arg(a, 0)?)?)?;
    Ok(Val::None)
}
fn f_marker_kind(cx: &mut Cx, a: &[Val]) -> R<Val> {
    Ok(vstr(&marker_kind(&cx.ir, nd(arg(a, 0)?)?)?))
}
fn f_is_item_text(cx: &mut Cx, a: &[Val]) -> R<Val> {
    match arg(a, 0)? {
        Val::Str(s) => Ok(Val::Bool(is_item_text(s)?)),
        _ => bail("is_item_text arg"),
    }
}
fn f_note_between(cx: &mut Cx, a: &[Val]) -> R<Val> {
    note_between(&cx.ir, list_id(arg(a, 0)?)?, nd(arg(a, 1)?)?)
}
fn f_note_after_item(cx: &mut Cx, a: &[Val]) -> R<Val> {
    let nest = match a.get(2) {
        None => false,
        Some(Val::Bool(b)) => *b,
        _ => return bail("nest arg"),
    };
    Ok(Val::Bool(note_after_item(&cx.ir, list_id(arg(a, 0)?)?, nd(arg(a, 1)?)?, nest)?))
}
fn f_doc_bullet_ranks(cx: &mut Cx, a: &[Val]) -> R<Val> {
    let rk = doc_bullet_ranks(&cx.ir, list_id(arg(a, 0)?)?)?;
    let items: Vec<(Sym, Val)> = rk.iter().map(|(k, r)| (sym(k), Val::Int(*r as i64))).collect();
    Ok(Val::Node(cx.ir.new_node(items)))
}
fn f_dash_ok(cx: &mut Cx, a: &[Val]) -> R<Val> {
    let mut cache: DashCache = None;
    Ok(Val::Bool(dash_ok(&cx.ir, &mut cache, list_id(arg(a, 0)?)?, nd(arg(a, 1)?)?)?))
}
fn f_lone_arrows(cx: &mut Cx, a: &[Val]) -> R<Val> {
    lone_arrows(cx, list_id(arg(a, 0)?)?)?;
    Ok(Val::None)
}
fn f_captions(cx: &mut Cx, a: &[Val]) -> R<Val> {
    captions(cx, list_id(arg(a, 0)?)?)?;
    Ok(Val::None)
}

pub const FNS: &[(&str, F)] = &[
    ("_lists", f_lists),
    ("_typparent", f_typparent),
    ("_marker_kind", f_marker_kind),
    ("_is_item_text", f_is_item_text),
    ("_note_between", f_note_between),
    ("_note_after_item", f_note_after_item),
    ("_doc_bullet_ranks", f_doc_bullet_ranks),
    ("_dash_ok", f_dash_ok),
    ("_lone_arrows", f_lone_arrows),
    ("_captions", f_captions),
];

pub fn prewarm() {
    for (p, fl) in S::PATS.iter() {
        let _ = compiled(p, *fl);
    }
}

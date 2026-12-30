// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use super::api::*;
use super::ext_f3 as ex;
use super::ir::*;
use super::rx::{self, Rx};
use super::rxdata::structure as S;
use super::sym::*;
use super::F;
use crate::util::{is_space, split_ws_count, strip, Bail, R};
use std::collections::HashMap;
use std::rc::Rc;

fn srx(i: usize) -> Rx {
    Rx(S::PATS, i)
}
fn is_m(i: usize, s: &str) -> R<bool> {
    rx::is_match(srx(i), s)
}
fn is_s(i: usize, s: &str) -> R<bool> {
    rx::is_search(srx(i), s)
}

#[derive(Clone, Copy)]
struct K {
    fam: Sym,
    plain: Sym,
    numhead: Sym,
    inh: Sym,
    part_title: Sym,
    titlelabel: Sym,
    inh_outline: Sym,
    xf_outline: Sym,
    in_cell_x: Sym,
    hdrtitle: Sym,
    formtitle: Sym,
    attmark: Sym,
    leadline: Sym,
    attcont: Sym,
    underline: Sym,
}
thread_local! {
    static KK: K = K {
        fam: sym("fam"), plain: sym("plain"), numhead: sym("numhead"), inh: sym("inh"), part_title: sym("part_title"), titlelabel: sym("titlelabel"),
        inh_outline: sym("inh_outline"), xf_outline: sym("xf_outline"), in_cell_x: sym("in_cell_x"), hdrtitle: sym("hdrtitle"),
        formtitle: sym("_formtitle"), attmark: sym("_attmark"), leadline: sym("leadline"), attcont: sym("_attcont"), underline: sym("underline"),
    };
}
fn kk() -> K {
    KK.with(|k| *k)
}

pub struct LevIn<'a> {
    pub blocks: LId,
    pub seq: &'a [NId],
    pub numsib: &'a [(NId, Val, String)],
    pub numhead: &'a [(NId, String, String)],
    pub inhhead: &'a [(NId, Val, String)],
    pub claus: &'a std::collections::HashSet<NId>,
    pub branks: &'a [(String, usize)],
    pub paras: &'a [NId],
    pub box_of: &'a std::collections::HashMap<NId, NId>,
    pub body_sz: f64,
    pub body_bold: bool,
    pub faq: bool,
}

fn is_p(ir: &Ir, b: NId) -> R<bool> {
    match ir.get(b, T) {
        Some(Val::Str(x)) => Ok(&**x == "p"),
        Some(_) => Ok(false),
        None => bail("KeyError t"),
    }
}
fn t_is(ir: &Ir, b: NId, s: &str) -> R<bool> {
    match ir.get(b, T) {
        Some(Val::Str(x)) => Ok(&**x == s),
        Some(_) => Ok(false),
        None => bail("KeyError t"),
    }
}
fn t_in_(ir: &Ir, b: NId, ss: &[&str]) -> R<bool> {
    match ir.get(b, T) {
        Some(Val::Str(x)) => Ok(ss.contains(&&**x)),
        Some(_) => Ok(false),
        None => bail("KeyError t"),
    }
}
fn nv(v: &Val) -> R<f64> {
    match v {
        Val::Int(i) if i.unsigned_abs() <= (1u64 << 53) => Ok(*i as f64),
        Val::Float(f) if !f.is_nan() => Ok(*f),
        _ => bail("nv"),
    }
}
fn st_node(ir: &Ir, c: NId) -> R<Option<NId>> {
    match ir.get(c, STYLE) {
        None => Ok(None),
        Some(Val::Node(n)) => Ok(if ir.len(*n) == 0 { None } else { Some(*n) }),
        Some(v) => {
            if ir.truthy(v) {
                bail("style type")
            } else {
                Ok(None)
            }
        }
    }
}
fn pin_node(ir: &Ir, c: NId) -> R<Option<NId>> {
    match ir.get(c, PINFO) {
        None => Ok(None),
        Some(Val::Node(n)) => Ok(if ir.len(*n) == 0 { None } else { Some(*n) }),
        Some(v) => {
            if ir.truthy(v) {
                bail("pinfo type")
            } else {
                Ok(None)
            }
        }
    }
}
fn st_size(ir: &Ir, c: NId, dflt: f64) -> R<f64> {
    match st_node(ir, c)? {
        None => Ok(dflt),
        Some(n) => match ir.get(n, SIZE) {
            None => Ok(dflt),
            Some(v) => nv(v),
        },
    }
}
fn st_size_val(ir: &Ir, c: NId) -> R<Val> {
    Ok(match st_node(ir, c)? {
        None => Val::None,
        Some(n) => ir.get(n, SIZE).cloned().unwrap_or(Val::None),
    })
}
fn st_flag(ir: &Ir, c: NId, key: Sym) -> R<bool> {
    Ok(match st_node(ir, c)? {
        None => false,
        Some(n) => ir.gtruthy(n, key),
    })
}
fn pin_left(ir: &Ir, c: NId) -> R<f64> {
    match pin_node(ir, c)? {
        None => Ok(0.0),
        Some(n) => match ir.get(n, LEFT) {
            None => Ok(0.0),
            Some(v) => nv(v),
        },
    }
}
fn txt_d(ir: &Ir, c: NId) -> R<Rc<str>> {
    match ir.get(c, TEXT) {
        None => Ok(Rc::from("")),
        Some(Val::Str(s)) => Ok(s.clone()),
        _ => bail("text type"),
    }
}
fn txt_r(ir: &Ir, c: NId) -> R<Rc<str>> {
    match ir.get(c, TEXT) {
        Some(Val::Str(s)) => Ok(s.clone()),
        Some(_) => bail("text type"),
        None => bail("KeyError text"),
    }
}
fn txt_or(ir: &Ir, c: NId) -> R<Rc<str>> {
    match ir.get(c, TEXT) {
        None => Ok(Rc::from("")),
        Some(Val::Str(s)) => Ok(s.clone()),
        Some(v) => {
            if ir.truthy(v) {
                bail("text type")
            } else {
                Ok(Rc::from(""))
            }
        }
    }
}
fn hin(ir: &Ir, b: NId) -> R<NId> {
    ir.req_node(b, HINFO)
}
fn src_in(ir: &Ir, b: NId, ss: &[&str]) -> R<bool> {
    let h = hin(ir, b)?;
    match ir.get(h, SRC) {
        Some(Val::Str(x)) => Ok(ss.contains(&&**x)),
        Some(_) => Ok(false),
        None => bail("KeyError src"),
    }
}
fn src_is(ir: &Ir, b: NId, s: &str) -> R<bool> {
    src_in(ir, b, &[s])
}
fn src_str(ir: &Ir, b: NId) -> R<Rc<str>> {
    let h = hin(ir, b)?;
    match ir.get(h, SRC) {
        Some(Val::Str(x)) => Ok(x.clone()),
        Some(_) => bail("src type"),
        None => bail("KeyError src"),
    }
}
fn hg_t(ir: &Ir, b: NId, k: Sym) -> R<bool> {
    let h = hin(ir, b)?;
    Ok(ir.gtruthy(h, k))
}
fn lvl(ir: &Ir, b: NId) -> R<i64> {
    let h = hin(ir, b)?;
    match ir.get(h, LEVEL) {
        Some(Val::Int(i)) => Ok(*i),
        Some(_) => bail("level type"),
        None => bail("KeyError level"),
    }
}
fn set_lvl(ir: &mut Ir, b: NId, v: i64) -> R<()> {
    let h = hin(ir, b)?;
    ir.set(h, LEVEL, Val::Int(v));
    Ok(())
}
fn gt(ir: &Ir, b: NId, k: Sym) -> bool {
    ir.gtruthy(b, k)
}
fn role_par(ir: &Ir, b: NId) -> bool {
    match ir.get(b, ROLE) {
        None => true,
        Some(Val::Str(x)) => &**x == "paragraph",
        _ => false,
    }
}
fn id_pos(seq: &[NId]) -> HashMap<NId, usize> {
    let mut m = HashMap::with_capacity(seq.len());
    for (n, x) in seq.iter().enumerate() {
        m.insert(*x, n);
    }
    m
}
fn list_contains(ir: &Ir, lst: &[NId], x: NId) -> bool {
    lst.iter().any(|y| *y == x || ir.eq(&Val::Node(*y), &Val::Node(x)))
}
fn list_index(ir: &Ir, lst: &[NId], x: NId) -> Option<usize> {
    lst.iter().position(|y| *y == x || ir.eq(&Val::Node(*y), &Val::Node(x)))
}
fn nl_collapse(s: &str) -> String {
    if !s.contains('\n') {
        return s.to_string();
    }
    let cs: Vec<char> = s.chars().collect();
    let mut out = String::with_capacity(s.len());
    let mut i = 0;
    while i < cs.len() {
        if is_space(cs[i]) {
            let mut j = i;
            let mut nl = false;
            while j < cs.len() && is_space(cs[j]) {
                nl |= cs[j] == '\n';
                j += 1;
            }
            if nl {
                out.push(' ');
            } else {
                out.extend(cs[i..j].iter());
            }
            i = j;
        } else {
            out.push(cs[i]);
            i += 1;
        }
    }
    out
}
fn ws_collapse(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut in_ws = false;
    for ch in s.chars() {
        if is_space(ch) {
            if !in_ws {
                out.push(' ');
            }
            in_ws = true;
        } else {
            in_ws = false;
            out.push(ch);
        }
    }
    out
}
fn nk(s: &str) -> R<String> {
    if s.is_ascii() {
        let t: String = s.chars().filter(|c| c.is_ascii_alphanumeric() || *c == '_').collect();
        return Ok(t.to_ascii_lowercase());
    }
    ex::py_lower(&ex::sub(srx(131), "", s)?)
}
fn round_half(x: f64) -> R<f64> {
    let y = x * 2.0;
    if !y.is_finite() || y.abs() > 9.0e15 {
        return bail("round range");
    }
    Ok(y.round_ties_even() / 2.0)
}
fn round2i(x: f64) -> R<i64> {
    let y = x * 2.0;
    if !y.is_finite() || y.abs() > 9.0e15 {
        return bail("round range");
    }
    Ok(y.round_ties_even() as i64)
}
fn sort_by_order(cands: &mut Vec<NId>, order: &HashMap<NId, usize>) {
    cands.sort_by_key(|c| order.get(c).copied().unwrap_or(0));
}
fn next_content(ir: &Ir, seq: &[NId], i: usize) -> R<Option<NId>> {
    for x in &seq[(i + 1).min(seq.len())..] {
        if !(is_p(ir, *x)? && strip(&txt_d(ir, *x)?).is_empty()) {
            return Ok(Some(*x));
        }
    }
    Ok(None)
}
fn fmt_in(cx: &Cx, ss: &[&str]) -> bool {
    cx.hc.fmt_in(ss)
}
const DOC_FMTS: [&str; 4] = ["docx", "doc", "odt", "rtf"];

pub fn org_line(ta: &str, tb: &str) -> R<bool> {
    let (ta, tb) = (strip(ta), strip(tb));
    if ta.is_empty() || ta.contains('\n') || clen(ta) > 40 || is_s(41, ta)? {
        return Ok(false);
    }
    if split_ws_count(ta) > 5 || is_s(46, ta)? || is_m(47, ta)? {
        return Ok(false);
    }
    Ok(tb.is_empty() || clen(tb) > clen(ta) + 8)
}
pub fn t2p_ok(ta: &str, tb: &str) -> R<bool> {
    let (ta, tb) = (strip(ta), strip(tb));
    if ta.is_empty() || tb.is_empty() || is_s(41, &format!("{}{}", ta, tb))? {
        return Ok(false);
    }
    if is_s(42, ta)? || is_s(43, ta)? {
        return Ok(false);
    }
    if is_s(43, tb)? || is_s(44, tb)? {
        return Ok(false);
    }
    if is_m(45, tb)? {
        return Ok(false);
    }
    Ok(true)
}
const FAMS: [&str; 14] = ["pyeon", "jang", "jeol", "gwan", "jo", "roman", "dec2", "dec3", "dec", "han", "paren", "hanparen", "circ", "circd"];
fn num_family(t: &str) -> R<Option<&'static str>> {
    let t = strip(t);
    for (k, f) in FAMS.iter().enumerate() {
        if is_m(6 + k, t)? {
            return Ok(Some(f));
        }
    }
    Ok(None)
}

fn lf_txt(ir: &Ir, x: NId) -> R<Option<String>> {
    if is_p(ir, x)? {
        Ok(Some(strip(&nl_collapse(&txt_d(ir, x)?)).to_string()))
    } else {
        Ok(None)
    }
}
pub fn letter_filter(cx: &mut Cx, cands: &[NId], seq: &[NId]) -> R<Option<Vec<NId>>> {
    let ir = &cx.ir;
    let idx = id_pos(seq);
    let mut tx: Vec<Option<String>> = Vec::with_capacity(seq.len());
    for x in seq {
        tx.push(lf_txt(ir, *x)?);
    }
    let nonempty = |n: usize| tx[n].as_deref().map(|t| !t.is_empty()).unwrap_or(false);
    let mut closes = vec![];
    let mut dears = vec![];
    for n in 0..seq.len() {
        if is_p(ir, seq[n])? && nonempty(n) && clen(tx[n].as_deref().unwrap()) <= 30 && is_m(S::LETTER_CLOSE_RE, tx[n].as_deref().unwrap())? {
            closes.push(n);
        }
    }
    for n in 0..seq.len() {
        if is_p(ir, seq[n])? && nonempty(n) && clen(tx[n].as_deref().unwrap()) <= 80 && is_m(S::LETTER_DEAR_RE, tx[n].as_deref().unwrap())? {
            dears.push(n);
        }
    }
    if closes.is_empty() || dears.is_empty() || *dears.iter().min().unwrap() > *closes.last().unwrap() {
        return Ok(None);
    }
    let d0 = *dears.iter().min().unwrap();
    let mut drop: std::collections::HashSet<NId> = Default::default();
    if cx.hc.on_cfg("sigblock")? {
        for &c in &closes {
            if c < d0 {
                continue;
            }
            let pg = ir.get(seq[c], PAGE).cloned().unwrap_or(Val::None);
            for n in c + 1..seq.len() {
                let x = seq[n];
                let xpg = ir.get(x, PAGE).cloned().unwrap_or(Val::None);
                if !is_p(ir, x)? || !ir.eq(&xpg, &pg) {
                    break;
                }
                let t = tx[n].as_deref().unwrap_or("");
                if t.is_empty() {
                    continue;
                }
                if clen(t) > 60 {
                    break;
                }
                if cands.contains(&x) {
                    let srcok = match ir.get(x, HINFO) {
                        None => true,
                        Some(Val::Node(h)) => match ir.get(*h, SRC) {
                            None | Some(Val::None) => true,
                            Some(Val::Str(s)) => &**s == "bold" || &**s == "style",
                            Some(_) => false,
                        },
                        Some(v) => {
                            if ir.truthy(v) {
                                return bail("hinfo type");
                            }
                            true
                        }
                    };
                    if srcok {
                        drop.insert(x);
                    }
                }
            }
        }
    }
    if cx.hc.on_cfg("addrbold")? {
        let mut first: Option<usize> = None;
        for n in 0..seq.len() {
            if is_p(ir, seq[n])? && nonempty(n) {
                first = Some(n);
                break;
            }
        }
        for &x in cands {
            let n = match idx.get(&x) {
                None => continue,
                Some(n) => *n,
            };
            if Some(n) == first {
                continue;
            }
            let src_bold = match ir.get(x, HINFO) {
                None => false,
                Some(Val::Node(h)) => matches!(ir.get(*h, SRC), Some(Val::Str(s)) if &**s == "bold"),
                Some(v) => {
                    if ir.truthy(v) {
                        return bail("hinfo type");
                    }
                    false
                }
            };
            if !src_bold || gt(ir, x, OUTLINE) {
                continue;
            }
            let t = tx[n].as_deref();
            if n < d0 {
                let between: Vec<Option<&str>> = seq[n + 1..d0].iter().enumerate().map(|(k, _)| tx[n + 1 + k].as_deref()).collect();
                let all_short = between.iter().all(|y| y.map(|s| clen(s) <= 60).unwrap_or(false));
                if all_short && between.iter().filter(|y| y.map(|s| !s.is_empty()).unwrap_or(false)).count() <= 4 {
                    match t {
                        None => return bail("len(None)"),
                        Some(t) => {
                            if clen(t) <= 60 {
                                drop.insert(x);
                            }
                        }
                    }
                }
            } else if n < d0 + 4 {
                let t = match t {
                    None => return bail("match(None)"),
                    Some(t) => t,
                };
                if is_m(S::LETTER_SUBJ_RE, t)? {
                    let mut all_p = true;
                    for y in &seq[(d0 + 1).min(n)..n] {
                        if !t_is(ir, *y, "p")? {
                            all_p = false;
                            break;
                        }
                    }
                    if all_p {
                        drop.insert(x);
                    }
                }
            }
        }
    }
    if !drop.is_empty() {
        return Ok(Some(cands.iter().copied().filter(|x| !drop.contains(x)).collect()));
    }
    Ok(None)
}

pub fn sent_lead_bullet(t: &str) -> R<bool> {
    let m = match ex::match_(srx(S::BULLET_RE), t)? {
        None => return Ok(false),
        Some(m) => m,
    };
    let g = m.group(1).unwrap_or_default();
    if !"□■".contains(g.as_str()) {
        return Ok(false);
    }
    let body = strip(&t.chars().skip(m.end(0) as usize).collect::<String>()).to_string();
    Ok(is_s(157, &body)? || is_m(S::_SENT_LEAD_RE, &body)?)
}
pub fn hw_closing(t: &str) -> R<bool> {
    is_s(S::_HW_CLOSE_RE, strip(t))
}

const TOP_BULLETS: &str = "□■◆◇▣❏❑◼◻";
fn label_colon(rest: &str) -> R<bool> {
    let r = ex::sub(srx(125), "", rest)?;
    is_m(126, strip(&r))
}
fn bhead_kv(cx: &mut Cx, rest: &str) -> R<bool> {
    if !is_s(S::BHEAD_KV, rest)? {
        return Ok(false);
    }
    if !cx.hc.on_cfg("kvparen")? || is_m(120, rest)? {
        return Ok(true);
    }
    if is_s(S::BHEAD_KV, &ex::sub(srx(S::_KV_NEST), " ", rest)?)? {
        return Ok(true);
    }
    is_s(121, rest)
}
struct Face {
    g: String,
    sz: i64,
    bold: bool,
    font: Val,
}
fn face(ir: &Ir, b: NId, g: &str) -> R<Face> {
    let sz = round2i(st_size(ir, b, 0.0)?)?;
    let font = match st_node(ir, b)? {
        None => Val::None,
        Some(n) => ir.get(n, FONT).cloned().unwrap_or(Val::None),
    };
    Ok(Face { g: g.to_string(), sz, bold: st_flag(ir, b, BOLD)?, font })
}
fn face_eq(ir: &Ir, a: &Face, b: &Face) -> bool {
    a.g == b.g && a.sz == b.sz && a.bold == b.bold && ir.eq(&a.font, &b.font)
}
fn bhead_peers(cx: &mut Cx, seq: &[NId], cands: &mut Vec<NId>, _branks: &[(String, usize)]) -> R<()> {
    let mut cnt: Vec<(Face, i64)> = vec![];
    let mut have: std::collections::HashSet<NId> = Default::default();
    for &c in cands.iter() {
        have.insert(c);
        let ir = &cx.ir;
        let hs = match ir.get(c, HINFO) {
            None => None,
            Some(Val::Node(h)) => Some(*h),
            Some(v) => {
                if ir.truthy(v) {
                    return bail("hinfo type");
                }
                None
            }
        };
        let m = ex::match_(srx(S::BULLET_RE), &txt_or(ir, c)?)?;
        if is_p(ir, c)? {
            if let (Some(h), Some(m)) = (hs, m) {
                let src_b = matches!(ir.get(h, SRC), Some(Val::Str(s)) if &**s == "bullet");
                let g = m.group(1).unwrap_or_default();
                if src_b && !ir.gtruthy(h, kk().plain) && TOP_BULLETS.contains(g.as_str()) {
                    let f = face(ir, c, &g)?;
                    match cnt.iter_mut().find(|e| face_eq(ir, &e.0, &f)) {
                        Some(e) => e.1 += 1,
                        None => cnt.push((f, 1)),
                    }
                }
            }
        }
    }
    let mut add: Vec<NId> = vec![];
    for i in 0..seq.len() {
        let b = seq[i];
        let ir = &cx.ir;
        if !is_p(ir, b)? || have.contains(&b) || gt(ir, b, IN_CELL) || gt(ir, b, OUTLINE) || !role_par(ir, b) {
            continue;
        }
        match ir.get(b, LIST) {
            None => {}
            Some(Val::Node(li)) => {
                if ir.len(*li) != 0 {
                    let lev0 = ir.get(*li, LEVEL).map(|v| ir.eq(v, &Val::Int(0))).unwrap_or(false);
                    if !(lev0 && !ir.gtruthy(*li, ORDERED)) {
                        continue;
                    }
                }
            }
            Some(v) => {
                if ir.truthy(v) {
                    return bail("list type");
                }
            }
        }
        let one = strip(&nl_collapse(&txt_or(ir, b)?)).to_string();
        let m = match ex::match_(srx(S::BULLET_RE), &one)? {
            None => continue,
            Some(m) => m,
        };
        let g = m.group(1).unwrap_or_default();
        if !TOP_BULLETS.contains(g.as_str()) {
            continue;
        }
        let f = face(ir, b, &g)?;
        let c = cnt.iter().find(|e| face_eq(ir, &e.0, &f)).map(|e| e.1).unwrap_or(0);
        if c < 2 {
            continue;
        }
        let body: String = one.chars().skip(m.end(0) as usize).collect();
        if clen(&body) > 24 || is_s(109, &body)? || is_m(159, &body)? || is_s(S::_TOPIC_CLAUSE, &body)? || is_s(S::SENT_END, &one)? || is_s(S::NOMINAL_END, &one)? || label_colon(&body)? {
            continue;
        }
        if bhead_kv(cx, &body)? {
            continue;
        }
        let ir = &cx.ir;
        let nxt = match next_content(ir, seq, i)? {
            None => continue,
            Some(n) => n,
        };
        if is_p(ir, nxt)? {
            if let Some(m2) = ex::match_(srx(S::BULLET_RE), &txt_or(ir, nxt)?)? {
                if m2.group(1) == m.group(1) {
                    continue;
                }
            }
        }
        let h = cx.ir.new_node(vec![(SRC, vstr("bullet")), (kk().fam, Val::None), (kk().plain, Val::Bool(false))]);
        cx.ir.set(b, TEXT, vstr(&one));
        cx.ir.set(b, HINFO, Val::Node(h));
        add.push(b);
    }
    if !add.is_empty() {
        let order = id_pos(seq);
        cands.extend(add);
        sort_by_order(cands, &order);
    }
    Ok(())
}

fn fam_of(ir: &Ir, b: NId) -> R<Option<Rc<str>>> {
    let h = hin(ir, b)?;
    match ir.get(h, kk().fam) {
        None => Ok(None),
        Some(Val::Str(s)) => Ok(if s.is_empty() { None } else { Some(s.clone()) }),
        Some(v) => {
            if ir.truthy(v) {
                bail("fam type")
            } else {
                Ok(None)
            }
        }
    }
}
fn is_numfam(s: &str) -> bool {
    matches!(s, "dec" | "han" | "jang" | "jeol" | "roman")
}
pub fn assign_levels(cx: &mut Cx, cands: &[NId], body_sz: f64, faq: bool) -> R<()> {
    if cands.is_empty() {
        return Ok(());
    }
    let k = kk();
    let mut outl = vec![];
    let mut att = vec![];
    let mut rest = vec![];
    for &b in cands {
        if src_is(&cx.ir, b, "outline")? {
            outl.push(b);
        }
    }
    for &b in cands {
        if src_is(&cx.ir, b, "attach")? {
            att.push(b);
        }
    }
    for &b in cands {
        src_in(&cx.ir, b, &["bullet", "bracket", "box"])?;
    }
    for &b in cands {
        if src_in(&cx.ir, b, &["style", "bold"])? {
            rest.push(b);
        }
    }
    let mut top_outline: Option<i64> = None;
    for &b in &outl {
        let l = lvl(&cx.ir, b)?;
        top_outline = Some(top_outline.map_or(l, |t| t.min(l)));
    }
    let ul = cx.hc.on("ulrank")? && faq;
    let mut bsz: Option<Val> = None;
    if cx.hc.on("bandhead")? {
        let mut best: Option<(f64, Val)> = None;
        for &b in &rest {
            if gt(&cx.ir, b, _BANNER) {
                let v = match st_node(&cx.ir, b)? {
                    None => Val::Float(body_sz),
                    Some(n) => cx.ir.get(n, SIZE).cloned().unwrap_or(Val::Float(body_sz)),
                };
                let f = nv(&v)?;
                match &best {
                    Some((bf, _)) if *bf >= f => {}
                    _ => best = Some((f, v)),
                }
            }
        }
        bsz = best.map(|x| x.1);
    }
    if let Some(bv) = &bsz {
        let bf = nv(bv)?;
        for &b in &rest {
            if gt(&cx.ir, b, _BANNER) {
                let d = bf - st_size(&cx.ir, b, body_sz)?;
                if 0.0 < d && d <= 2.0 {
                    let nn = match st_node(&cx.ir, b)? {
                        None => cx.ir.new_node(vec![]),
                        Some(n) => cx.ir.dict_copy(n),
                    };
                    cx.ir.set(nn, SIZE, bv.clone());
                    cx.ir.set(b, STYLE, Val::Node(nn));
                }
            }
        }
    }
    let key_of = |ir: &Ir, b: NId| -> R<(f64, bool, bool)> {
        let ub = if ul { st_flag(ir, b, k.underline)? } else { false };
        Ok((round_half(st_size(ir, b, body_sz)?)?, st_flag(ir, b, BOLD)?, ub))
    };
    let mut keys: Vec<(f64, bool, bool)> = vec![];
    for &b in &rest {
        let kv = key_of(&cx.ir, b)?;
        if !keys.contains(&kv) {
            keys.push(kv);
        }
    }
    keys.sort_by(|a, b| (-a.0).partial_cmp(&(-b.0)).unwrap().then((!a.1).cmp(&!b.1)).then((!a.2).cmp(&!b.2)));
    let rank = |kv: &(f64, bool, bool)| keys.iter().position(|x| x == kv).unwrap() as i64 + 1;
    for &b in &rest {
        let kv = key_of(&cx.ir, b)?;
        let lv0 = rank(&kv);
        let mut lv = lv0;
        if let Some(top) = top_outline {
            let mut osz = f64::NEG_INFINITY;
            for &ob in &outl {
                let s = st_size(&cx.ir, ob, body_sz)?;
                if s > osz {
                    osz = s;
                }
            }
            lv = if kv.0 > osz * 1.1 { 1 } else { 1.max(top) + lv };
            if (cx.hc.fmt_is("epub") && cx.hc.on("epubimpl")?) || (cx.hc.fmt_is("html") && cx.hc.on("htmlimpl")?) {
                let ci = list_index(&cx.ir, cands, b).ok_or_else(|| Bail("index".into()))?;
                let mut prev: Vec<NId> = vec![];
                for &c in cands[..ci].iter().rev() {
                    if src_is(&cx.ir, c, "outline")? {
                        prev.push(c);
                    }
                }
                if prev.is_empty() {
                    let fs = |ir: &Ir, c: NId| -> R<f64> {
                        let v = st_size_val(ir, c)?;
                        if ir.truthy(&v) {
                            nv(&v)
                        } else {
                            Ok(body_sz)
                        }
                    };
                    let mut first: Option<NId> = None;
                    for &c in cands {
                        if src_in(&cx.ir, c, &["style", "bold"])? {
                            first = Some(c);
                            break;
                        }
                    }
                    let oi = list_index(&cx.ir, cands, outl[0]).ok_or_else(|| Bail("index".into()))?;
                    let mut after = vec![];
                    for &c in &cands[..oi] {
                        if src_in(&cx.ir, c, &["style", "bold"])? && Some(c) != first {
                            after.push(c);
                        }
                    }
                    let mut cond = Some(b) == first;
                    if cond {
                        let fb = fs(&cx.ir, b)?;
                        for &c in &after {
                            if !(fb > fs(&cx.ir, c)? + 0.5) {
                                cond = false;
                                break;
                            }
                        }
                    }
                    if cond {
                        cond = kv.0 > st_size(&cx.ir, outl[0], 0.0)? * 1.05;
                    }
                    lv = if cond { 1.max(top - 1) } else { 1.max(top) };
                } else {
                    let mut l = i64::MAX;
                    for &c in &prev {
                        l = l.min(lvl(&cx.ir, c)?);
                    }
                    lv = l;
                    for &c in &prev {
                        let s_ = fs_or_body(&cx.ir, c, body_sz)?;
                        if s_ > kv.0 + 0.5 {
                            lv = lvl(&cx.ir, c)? + lv0;
                            break;
                        }
                        if (s_ - kv.0).abs() <= 0.5 {
                            lv = lvl(&cx.ir, c)?;
                            break;
                        }
                    }
                }
            }
        }
        set_lvl(&mut cx.ir, b, lv)?;
    }
    if !outl.is_empty() && cx.hc.on("odtsamesib")? && cx.hc.fmt_is("odt") {
        let mut of: Vec<((f64, bool), Vec<i64>)> = vec![];
        for &b in cands {
            let sz = st_size_val(&cx.ir, b)?;
            if !cx.ir.truthy(&sz) || b == cands[0] {
                continue;
            }
            let fk = (round_half(nv(&sz)?)?, st_flag(&cx.ir, b, BOLD)?);
            if src_is(&cx.ir, b, "outline")? {
                let l = lvl(&cx.ir, b)?;
                match of.iter_mut().find(|e| e.0 == fk) {
                    Some(e) => e.1.push(l),
                    None => of.push((fk, vec![l])),
                }
            } else if src_in(&cx.ir, b, &["style", "bold"])? && !hg_t(&cx.ir, b, k.fam)? {
                if let Some(e) = of.iter().find(|e| e.0 == fk) {
                    let lvs = &e.1;
                    if !lvs.is_empty() && lvs.iter().all(|x| *x == lvs[0]) && lvl(&cx.ir, b)? != lvs[0] {
                        let l0 = lvs[0];
                        set_lvl(&mut cx.ir, b, l0)?;
                    }
                }
            }
        }
    }
    for &b in &rest {
        if hg_t(&cx.ir, b, k.titlelabel)? {
            set_lvl(&mut cx.ir, b, 0)?;
        }
    }
    {
        let mut fams: Vec<Rc<str>> = vec![];
        for &b in &rest {
            if let Some(f) = fam_of(&cx.ir, b)? {
                if is_numfam(&f) && !fams.contains(&f) {
                    fams.push(f);
                }
            }
        }
        for f in fams {
            let mut mem = vec![];
            for &b in &rest {
                if fam_of(&cx.ir, b)?.as_deref() == Some(&*f) {
                    mem.push(b);
                }
            }
            let mut lo = i64::MAX;
            for &b in &mem {
                lo = lo.min(lvl(&cx.ir, b)?);
            }
            for &b in &mem {
                set_lvl(&mut cx.ir, b, lo)?;
            }
        }
    }
    let mut by_rank: Vec<(i64, Vec<NId>)> = vec![];
    for &b in &rest {
        let l = lvl(&cx.ir, b)?;
        match by_rank.iter_mut().find(|e| e.0 == l) {
            Some(e) => e.1.push(b),
            None => by_rank.push((l, vec![b])),
        }
    }
    by_rank.sort_by_key(|e| e.0);
    let mut shift = 0i64;
    let mut fin: HashMap<NId, i64> = HashMap::new();
    for (l, bs) in &by_rank {
        let mut fams: Vec<Rc<str>> = vec![];
        for &b in bs {
            if let Some(f) = fam_of(&cx.ir, b)? {
                if !FAMS.contains(&&*f) {
                    return bail("fam not in NUM_PATTERNS");
                }
                if !fams.contains(&f) {
                    fams.push(f);
                }
            }
        }
        fams.sort_by_key(|f| FAMS.iter().position(|x| *x == &**f).unwrap());
        for &b in bs {
            let f = fam_of(&cx.ir, b)?;
            let extra = match &f {
                Some(f) => fams.iter().position(|x| x == f).unwrap_or(0) as i64,
                None => 0,
            };
            fin.insert(b, l + shift + extra);
        }
        shift += 0.max(fams.len() as i64 - 1);
    }
    for &b in &rest {
        set_lvl(&mut cx.ir, b, fin[&b])?;
    }
    let mut last_num: Option<NId> = None;
    for &b in cands {
        if src_is(&cx.ir, b, "style")? {
            let f = fam_of(&cx.ir, b)?;
            if f.as_deref() == Some("circd") {
                let v = match last_num {
                    Some(ln) => lvl(&cx.ir, ln)? + 1,
                    None => 2,
                };
                set_lvl(&mut cx.ir, b, v)?;
            } else if let Some(f) = f {
                if matches!(&*f, "dec" | "han" | "roman" | "jang" | "jeol") {
                    last_num = Some(b);
                }
            }
        }
    }
    let mut body = vec![];
    for &b2 in cands {
        if src_in(&cx.ir, b2, &["style", "bold", "outline"])? {
            let h = hin(&cx.ir, b2)?;
            if cx.ir.has(h, LEVEL) {
                body.push(b2);
            }
        }
    }
    let a_lv;
    if !body.is_empty() {
        let mut top = i64::MAX;
        for &b2 in &body {
            top = top.min(lvl(&cx.ir, b2)?);
        }
        let mut tops = vec![];
        for &b2 in &body {
            if lvl(&cx.ir, b2)? == top {
                tops.push(b2);
            }
        }
        let mut titled = tops.len() == 1 && tops[0] == body[0] && body.len() > 1;
        if titled {
            titled = att.is_empty() || {
                let a = list_index(&cx.ir, cands, tops[0]).ok_or_else(|| Bail("index".into()))?;
                let c = list_index(&cx.ir, cands, att[0]).ok_or_else(|| Bail("index".into()))?;
                a < c
            };
        }
        a_lv = if titled { top + 1 } else { top };
    } else {
        a_lv = 1;
    }
    for &b in &att {
        set_lvl(&mut cx.ir, b, a_lv)?;
    }
    let mut deepest = 0i64;
    for &b2 in rest.iter().chain(att.iter()) {
        deepest = deepest.max(lvl(&cx.ir, b2)?);
    }
    let mut prev: Option<NId> = None;
    for &b in cands {
        if src_in(&cx.ir, b, &["bullet", "bracket", "box"])? {
            let v = (if deepest != 0 { deepest.min(1) } else { 0 }) + 1;
            set_lvl(&mut cx.ir, b, v)?;
            if src_in(&cx.ir, b, &["bracket", "box"])? {
                if let Some(p) = prev {
                    if src_is(&cx.ir, p, "bullet")? {
                        let pl = lvl(&cx.ir, p)? + 1;
                        set_lvl(&mut cx.ir, b, pl)?;
                    }
                }
            }
        }
        prev = Some(b);
    }
    let cut: i64 = if cx.hc.fmt_in(&["hwp", "hwpx"]) && cx.hc.on("deeplevels")? { 12 } else { 6 };
    let mut lv_all: Vec<i64> = vec![];
    for &b in cands {
        let l = lvl(&cx.ir, b)?;
        if !lv_all.contains(&l) {
            lv_all.push(l);
        }
    }
    lv_all.sort();
    for &b in cands {
        let l = lvl(&cx.ir, b)?;
        let r = lv_all.iter().position(|x| *x == l).unwrap() as i64 + 1;
        set_lvl(&mut cx.ir, b, r.min(cut))?;
    }
    Ok(())
}
fn fs_or_body(ir: &Ir, c: NId, body_sz: f64) -> R<f64> {
    let v = st_size_val(ir, c)?;
    if ir.truthy(&v) {
        nv(&v)
    } else {
        Ok(body_sz)
    }
}

fn fire_name(s: &str) -> R<&'static str> {
    Ok(match s {
        "outline" => "s-outline",
        "style" => "s-hstyle",
        "bold" => "s-hbold",
        "attach" => "s-attach",
        "bullet" => "s-bhead",
        "bracket" => "s-bracket",
        "box" => "s-boxtitle",
        _ => return bail("KeyError fire name"),
    })
}
fn has_hconv_fmt(cx: &Cx) -> bool {
    fmt_in(cx, &DOC_FMTS)
}

pub fn levels_pre(cx: &mut Cx, li: &LevIn<'_>, mut cands: Vec<NId>) -> R<(Vec<NId>, Option<NId>)> {
    let k = kk();
    let seq = li.seq;
    let body_sz = li.body_sz;
    if !li.numsib.is_empty() {
        let have: std::collections::HashSet<NId> = cands.iter().copied().collect();
        for (b, lv, one) in li.numsib.iter() {
            if !have.contains(b) {
                cx.ir.pop(*b, LIST);
                cx.ir.set(*b, TEXT, vstr(one));
                cx.ir.set(*b, OUTLINE, lv.clone());
                let h = cx.ir.new_node(vec![(SRC, vstr("outline")), (LEVEL, lv.clone())]);
                cx.ir.set(*b, HINFO, Val::Node(h));
                cands.push(*b);
            }
        }
        let order = id_pos(seq);
        sort_by_order(&mut cands, &order);
    }
    let numface = cx.hc.on_cfg("numface")? && (cx.hc.fmt_in(&["odt", "docx"]) || (cx.hc.fmt_in(&["rtf", "doc"]) && cx.hc.on_cfg("rtfnumface")?)) && !cands.is_empty();
    if numface {
        let ul = cx.hc.on_cfg("numfaceul")?;
        let nshape = |t: &str| -> R<Option<(String, bool, String)>> {
            match ex::match_(srx(215), t)? {
                None => Ok(None),
                Some(m) => Ok(Some((ex::sub(srx(216), "D", &m.group(1).unwrap_or_default())?, !m.group(2).unwrap_or_default().is_empty(), m.group(3).unwrap_or_default()))),
            }
        };
        let nface = |ir: &Ir, b: NId| -> R<(bool, f64, Val, Option<bool>)> {
            let font = match st_node(ir, b)? {
                None => Val::None,
                Some(n) => ir.get(n, FONT).cloned().unwrap_or(Val::None),
            };
            let size = round_half(st_size(ir, b, body_sz)?)?;
            Ok((st_flag(ir, b, BOLD)?, size, font, if ul { Some(st_flag(ir, b, k.underline)?) } else { None }))
        };
        type Key = ((String, bool, String), (bool, f64, Val, Option<bool>));
        let key_eq = |ir: &Ir, a: &Key, b: &Key| -> bool { a.0 == b.0 && a.1 .0 == b.1 .0 && a.1 .1 == b.1 .1 && ir.eq(&a.1 .2, &b.1 .2) && a.1 .3 == b.1 .3 };
        let mut grp: Vec<(Key, Vec<NId>)> = vec![];
        for &c in &cands {
            if !is_p(&cx.ir, c)? || gt(&cx.ir, c, IN_CELL) || gt(&cx.ir, c, LIST) {
                continue;
            }
            let one_c = strip(&nl_collapse(&txt_d(&cx.ir, c)?)).to_string();
            if let Some(sh) = nshape(&one_c)? {
                let key: Key = (sh, nface(&cx.ir, c)?);
                match grp.iter_mut().find(|e| key_eq(&cx.ir, &e.0, &key)) {
                    Some(e) => e.1.push(c),
                    None => grp.push((key, vec![c])),
                }
            }
        }
        let mut keep: Vec<(Key, Vec<NId>)> = vec![];
        for (key, v) in grp {
            if v.len() >= 2 {
                let mut firsts: Vec<String> = vec![];
                for &x in &v {
                    let s = strip(&nl_collapse(&txt_r(&cx.ir, x)?)).to_string();
                    let m = ex::match_(srx(217), &s)?.ok_or_else(|| Bail("group of None".into()))?;
                    let g0 = m.group(0).unwrap_or_default();
                    if !firsts.contains(&g0) {
                        firsts.push(g0);
                    }
                }
                if firsts.len() >= 2 {
                    keep.push((key, v));
                }
            }
        }
        if !keep.is_empty() {
            let have: std::collections::HashSet<NId> = cands.iter().copied().collect();
            let order = id_pos(seq);
            let mut add: Vec<NId> = vec![];
            for i in 0..seq.len() {
                let b = seq[i];
                let ir = &cx.ir;
                if !is_p(ir, b)? || have.contains(&b) || !role_par(ir, b) || gt(ir, b, LIST) || gt(ir, b, IN_CELL) || gt(ir, b, OUTLINE) || li.claus.contains(&b) {
                    continue;
                }
                let one = strip(&nl_collapse(&txt_d(ir, b)?)).to_string();
                let sh = nshape(&one)?;
                let sh = match sh {
                    None => continue,
                    Some(s) => s,
                };
                if txt_d(ir, b)?.trim_matches(is_space).contains('\n') || clen(&one) > 260 || !is_s(71, &one)? {
                    continue;
                }
                let key: Key = (sh, nface(ir, b)?);
                let v = match keep.iter().find(|e| key_eq(ir, &e.0, &key)) {
                    None => continue,
                    Some(e) => &e.1,
                };
                if next_content(ir, seq, i)?.is_none() {
                    continue;
                }
                let prev: Vec<NId> = v.iter().copied().filter(|c| order.get(c).copied().unwrap_or(0) < i).collect();
                let src = if !prev.is_empty() { *prev.last().unwrap() } else { v[0] };
                let sh_ = hin(ir, src)?;
                let nh = cx.ir.dict_copy(sh_);
                cx.ir.set(b, TEXT, vstr(&one));
                cx.ir.set(b, HINFO, Val::Node(nh));
                add.push(b);
            }
            if !add.is_empty() {
                cands.extend(add);
                sort_by_order(&mut cands, &order);
            }
        }
    }
    if !li.numhead.is_empty() || !li.inhhead.is_empty() {
        let have: std::collections::HashSet<NId> = cands.iter().copied().collect();
        for (b, one, mk) in li.numhead.iter() {
            if !have.contains(b) {
                cx.ir.pop(*b, LIST);
                let t = if !mk.is_empty() { format!("{} {}", mk, one) } else { one.clone() };
                cx.ir.set(*b, TEXT, vstr(&t));
                let h = cx.ir.new_node(vec![(SRC, vstr("bullet")), (k.fam, Val::None), (k.plain, Val::Bool(false)), (k.numhead, Val::Bool(true))]);
                cx.ir.set(*b, HINFO, Val::Node(h));
                cands.push(*b);
            }
        }
        for (b, lv, one) in li.inhhead.iter() {
            cx.ir.pop(*b, LIST);
            cx.ir.set(*b, TEXT, vstr(one));
            cx.ir.set(*b, OUTLINE, lv.clone());
            let h = cx.ir.new_node(vec![(SRC, vstr("outline")), (LEVEL, lv.clone()), (k.inh, Val::Bool(true))]);
            cx.ir.set(*b, HINFO, Val::Node(h));
            if !have.contains(b) {
                cands.push(*b);
            }
        }
        let order = id_pos(seq);
        sort_by_order(&mut cands, &order);
    }
    if (cx.hc.on_cfg("sigblock")? || cx.hc.on_cfg("addrbold")?) && !cands.is_empty() && has_hconv_fmt(cx) {
        if let Some(n) = letter_filter(cx, &cands, seq)? {
            cands = n;
        }
    }
    if cx.hc.on_cfg("bpeer")? && cx.hc.fmt_in(&["hwp", "hwpx"]) && !cands.is_empty() {
        bhead_peers(cx, seq, &mut cands, li.branks)?;
    }
    cands = super::p1_guess::word_filters(cx, seq, li.blocks, cands, body_sz, li.body_bold)?;
    cands = super::p1_title::frame_lead(cx, cands, li.blocks, seq, body_sz)?;
    let mut nplain = 0;
    for &c in &cands {
        if hg_t(&cx.ir, c, k.plain)? {
            nplain += 1;
        }
    }
    if nplain >= 5 {
        if cx.hc.on_cfg("tlhead")? && cx.hc.fmt_in(&["hwp", "hwpx"]) {
            let mut out = vec![];
            for &c in &cands {
                if !hg_t(&cx.ir, c, k.plain)? || (kid_run(cx, li, c)? && !tl_clause_after_bullet(&cx.ir, c)?) {
                    out.push(c);
                }
            }
            cands = out;
        } else {
            let mut out = vec![];
            for &c in &cands {
                if !hg_t(&cx.ir, c, k.plain)? {
                    out.push(c);
                }
            }
            cands = out;
        }
    }
    if cx.hc.on_cfg("leadsent")? && has_hconv_fmt(cx) {
        let mut ld = vec![];
        for &c in &cands {
            if lead(&cx.ir, c)? && !(xf(cx, li, c)? && (cx.hc.fmt_is("odt") || cx.hc.on_cfg("explface25")?) && txt_r(&cx.ir, c)?.matches(':').count() == 1) {
                ld.push(c);
            }
        }
        if !ld.is_empty() {
            cands.retain(|c| !ld.contains(c));
        }
    }
    if (cx.hc.on_cfg("pleasep")? || cx.hc.on_cfg("brkph")?) && has_hconv_fmt(cx) {
        let mut pd = vec![];
        for &c in &cands {
            let t = strip(&txt_r(&cx.ir, c)?).to_string();
            let mut r = false;
            if !(!is_p(&cx.ir, c)? || gt(&cx.ir, c, IN_CELL) || gt(&cx.ir, c, _BANNER) || gt(&cx.ir, c, LIST)) {
                let expl = match cx.ir.get(c, HINFO) {
                    None => false,
                    Some(Val::Node(h)) => matches!(cx.ir.get(*h, SRC), Some(Val::Str(s)) if &**s == "outline"),
                    Some(v) => {
                        if cx.ir.truthy(v) {
                            return bail("hinfo type");
                        }
                        false
                    }
                };
                if cx.hc.on_cfg("pleasep")? && is_m(221, &t)? && !t.ends_with('?') {
                    r = !expl || t.ends_with('.');
                } else if cx.hc.on_cfg("brkph")? && t.starts_with('[') && !expl && Some(c) != cands.first().copied() && !is_s(222, &t)? {
                    r = true;
                }
            }
            if r && !xf(cx, li, c)? {
                pd.push(c);
            }
        }
        if !pd.is_empty() {
            cands.retain(|c| !pd.contains(c));
        }
    }
    if cx.hc.on_cfg("mastlbl")? && has_hconv_fmt(cx) && cands.len() >= 2 {
        let ix = id_pos(seq);
        let mut keep: Vec<NId> = vec![];
        for kx in 0..cands.len() {
            let c = cands[kx];
            let ir = &cx.ir;
            let mut drop = false;
            if kx + 1 < cands.len() && is_p(ir, c)? && !gt(ir, c, IN_CELL) && !gt(ir, c, _BANNER) && !gt(ir, cands[kx + 1], _BANNER) {
                let mut ok = true;
                if cx.hc.on_cfg("mastxs")? && kx > 0 && (gt(ir, c, OUTLINE) || gt(ir, c, k.inh_outline) || gt(ir, c, k.xf_outline)) {
                    ok = false;
                }
                if ok && src_in(ir, c, &["style", "bold", "outline"])? && !hg_t(ir, c, k.fam)? && clen(strip(&txt_r(ir, c)?)) <= 60 && !gt(ir, c, LIST) && !is_m(223, strip(&txt_r(ir, c)?))? {
                    let ct = strip(&txt_r(ir, c)?).to_string();
                    let mut n_same = 0;
                    for &x in &cands {
                        if strip(&txt_r(ir, x)?) == ct {
                            n_same += 1;
                        }
                    }
                    if n_same < 3 {
                        let n = cands[kx + 1];
                        let (ia, ib) = (ix.get(&c).copied(), ix.get(&n).copied());
                        st_node(ir, c)?;
                        st_node(ir, n)?;
                        if let (Some(ia), Some(ib)) = (ia, ib) {
                            if ib > ia {
                                let sa = st_size(ir, c, body_sz)?;
                                let sb = st_size(ir, n, body_sz)?;
                                if sb - sa >= 2.0 {
                                    let mut all = true;
                                    for &x in &seq[ia + 1..ib] {
                                        if !(t_is(ir, x, "p")? && strip(&txt_d(ir, x)?).is_empty()) {
                                            all = false;
                                            break;
                                        }
                                    }
                                    if all {
                                        drop = true;
                                    }
                                }
                            }
                        }
                    }
                }
            }
            if !drop {
                keep.push(c);
            }
        }
        cands = keep;
    }
    if cx.hc.fmt_in(&["docx", "doc", "rtf", "odt", "hwp", "hwpx"]) && cx.hc.on("amountline")? {
        let mut keep = vec![];
        for &c in &cands {
            let cols = super::fam_tables::cols_or_empty(&cx.ir, c)?;
            let amount = cols.len() >= 2 && !cx.ir.gtruthy(c, super::sym::_AUTHLV)
                && crate::rxp!(r"(?i)[(+\u2013-]?\s*(?:[\u20a9$\u00a3\u20ac\u00a5]\s?\d[\d.,]*\s?(?:k|m|bn)?|\d[\d.,]*\s?(?:\uc6d0|[\u20a9$\u00a3\u20ac\u00a5]))\s*\)?", 2).full(crate::util::strip(&cols[cols.len() - 1]))?;
            if !amount {
                keep.push(c);
            }
        }
        cands = keep;
    }
    if cx.hc.on_cfg("mastlbl25")? && has_hconv_fmt(cx) && cands.len() >= 2 {
        let (c0, c1) = (cands[0], cands[1]);
        let ir = &cx.ir;
        let t0 = strip(&ws_collapse(&txt_r(ir, c0)?)).to_string();
        let t1 = strip(&ws_collapse(&txt_r(ir, c1)?)).to_string();
        st_node(ir, c0)?;
        st_node(ir, c1)?;
        let i0 = seq.iter().position(|x| *x == c0).unwrap_or(99);
        let mut pre = 0;
        for &x in &seq[..i0.min(seq.len())] {
            let tv = ir.get(x, T);
            let is_pp = matches!(tv, Some(Val::Str(s)) if &**s == "p");
            if is_pp && !strip(&txt_or(ir, x)?).is_empty() {
                pre += 1;
            }
        }
        let mut ok = pre <= 2 && is_p(ir, c0)? && is_p(ir, c1)? && !gt(ir, c0, k.in_cell_x) && !gt(ir, c0, LIST) && !gt(ir, c0, _BANNER) && !gt(ir, c1, _BANNER) && !hg_t(ir, c0, k.fam)? && !hg_t(ir, c1, k.fam)?;
        if ok {
            let mut n_same = 0;
            for &x in &cands {
                if strip(&txt_r(ir, x)?) == strip(&txt_r(ir, c0)?) {
                    n_same += 1;
                }
            }
            ok = n_same == 1;
        }
        let dflt = Val::Float(body_sz);
        let s_get = |c: NId| -> R<Val> {
            Ok(match st_node(ir, c)? {
                None => dflt.clone(),
                Some(n) => ir.get(n, SIZE).cloned().unwrap_or_else(|| dflt.clone()),
            })
        };
        if ok {
            let mut first = ok && t0.ends_with(':') && !t1.ends_with(':') && clen(&t0) <= 40 && src_in(ir, c0, &["style", "bold", "outline"])? && src_in(ir, c1, &["style", "bold", "outline"])?;
            if first {
                let (s0, s1) = (nv(&s_get(c0)?)?, nv(&s_get(c1)?)?);
                first = s1 >= s0 - 0.3 && clen(&t1) > clen(&t0);
            }
            if first {
                cands = cands[1..].to_vec();
            } else if gt(ir, c0, k.hdrtitle) && !gt(ir, c1, k.hdrtitle) && src_in(ir, c1, &["style", "outline"])? {
                let (s0, s1) = (nv(&s_get(c0)?)?, nv(&s_get(c1)?)?);
                if s1 >= s0 - 2.5 {
                    cands = cands[1..].to_vec();
                }
            }
        }
    }
    if cx.hc.on_cfg("attmark")? && cx.hc.fmt_in(&["hwp", "hwpx"]) {
        let pos = id_pos(seq);
        for &c in &cands {
            let n = pos.get(&c).copied();
            let n = match n {
                None => continue,
                Some(n) => n,
            };
            if !src_in(&cx.ir, c, &["style", "bold"])? || hg_t(&cx.ir, c, k.fam)? {
                continue;
            }
            let mut pv: Option<NId> = None;
            for &x in seq[..n].iter().rev() {
                if !(is_p(&cx.ir, x)? && strip(&txt_d(&cx.ir, x)?).is_empty()) {
                    pv = Some(x);
                    break;
                }
            }
            if let Some(pv) = pv {
                if gt(&cx.ir, pv, k.attmark) {
                    let h = cx.ir.new_node(vec![(SRC, vstr("attach")), (k.fam, Val::None), (k.part_title, Val::Bool(true))]);
                    cx.ir.set(c, HINFO, Val::Node(h));
                }
            }
        }
    }
    for kx in 1..cands.len() {
        let (a, c) = (cands[kx - 1], cands[kx]);
        if src_is(&cx.ir, a, "attach")? && src_is(&cx.ir, c, "style")? && st_size(&cx.ir, c, 0.0)? >= st_size(&cx.ir, a, 0.0)? && !hg_t(&cx.ir, c, k.fam)? {
            let h = cx.ir.new_node(vec![(SRC, vstr("attach")), (k.fam, Val::None), (k.part_title, Val::Bool(true))]);
            cx.ir.set(c, HINFO, Val::Node(h));
        }
    }
    let mut mast: Option<NId> = None;
    if cands.len() > 1 && mast_cond(cx, li, &cands)? && !mast_spared(cx, li, &cands)? {
        let m = cands[0];
        cands = cands[1..].to_vec();
        mast = Some(m);
        let msz = st_size(&cx.ir, m, 0.0)?;
        let nsz = st_size(&cx.ir, cands[0], 0.0)?;
        if msz < 1.4 * body_sz || msz <= 1.1 * nsz {
            cx.ir.pop(m, HINFO);
            mast = None;
        }
    }
    if cx.hc.on_cfg("tocrem")? {
        let mut keys: Vec<String> = vec![];
        for &c in &cands {
            let t = nk(&txt_r(&cx.ir, c)?)?;
            if !keys.contains(&t) {
                keys.push(t);
            }
        }
        let mut keep = vec![];
        for &c in &cands {
            let ct = txt_r(&cx.ir, c)?;
            let m = ex::match_(srx(224), strip(&ct))?;
            let mut prev: Option<NId> = None;
            if m.is_some() {
                let pi = seq.iter().position(|x| *x == c).unwrap_or(0);
                for &x in seq[..pi].iter().rev() {
                    if !(is_p(&cx.ir, x)? && strip(&txt_d(&cx.ir, x)?).is_empty()) {
                        prev = Some(x);
                        break;
                    }
                }
            }
            let after_toc = match prev {
                Some(p) => t_is(&cx.ir, p, "table")? && matches!(cx.ir.get(p, KIND), Some(Val::Str(s)) if &**s == "tabs"),
                None => false,
            };
            if let Some(m) = &m {
                if src_in(&cx.ir, c, &["style", "bold"])? {
                    let g1 = nk(&m.group(1).unwrap_or_default())?;
                    if clen(&g1) >= 6 && (after_toc || (keys.contains(&g1) && g1 != nk(&ct)?)) {
                        continue;
                    }
                }
            }
            keep.push(c);
        }
        cands = keep;
    }
    {
        let mut out = vec![];
        for kx in 0..cands.len() {
            let c = cands[kx];
            let mut drop = false;
            if kx + 1 < cands.len() && nk(&txt_r(&cx.ir, c)?)? == nk(&txt_r(&cx.ir, cands[kx + 1])?)? && src_is(&cx.ir, cands[kx + 1], "outline")? && src_in(&cx.ir, c, &["style", "bold"])? {
                drop = true;
            }
            if !drop {
                out.push(c);
            }
        }
        cands = out;
    }
    if cx.hc.on_cfg("tiercollapse")? && cx.hc.fmt_in(&["odt", "docx", "doc", "rtf"]) {
        let tol = if cx.hc.fmt_is("odt") { 2.0 } else { 0.5 };
        let mut ol = vec![];
        for &c in &cands {
            if src_is(&cx.ir, c, "outline")? {
                ol.push(c);
            }
        }
        let mut lvs: Vec<i64> = vec![];
        for &c in &ol {
            let l = lvl(&cx.ir, c)?;
            if !lvs.contains(&l) {
                lvs.push(l);
            }
        }
        lvs.sort();
        let fp = |ir: &Ir, l: i64| -> R<(f64, bool, Vec<Option<&'static str>>)> {
            let mut mem = vec![];
            for &c in &ol {
                if lvl(ir, c)? == l {
                    mem.push(c);
                }
            }
            let mut szs = vec![];
            for &c in &mem {
                szs.push(st_size(ir, c, body_sz)?);
            }
            szs.sort_by(|a, b| a.partial_cmp(b).unwrap());
            let sz = szs[mem.len() / 2];
            let mut nb = 0;
            for &c in &mem {
                if st_flag(ir, c, BOLD)? {
                    nb += 1;
                }
            }
            let bd = nb * 2 > mem.len();
            let mut fams: Vec<Option<&'static str>> = vec![];
            for &c in &mem {
                let f = num_family(&txt_r(ir, c)?)?;
                if !fams.contains(&f) {
                    fams.push(f);
                }
            }
            Ok((sz, bd, fams))
        };
        let mut map: Vec<(i64, i64)> = vec![];
        for w in 0..lvs.len().saturating_sub(1) {
            let (a, b2) = (lvs[w], lvs[w + 1]);
            let (fa, fb) = (fp(&cx.ir, a)?, fp(&cx.ir, b2)?);
            if (fa.0 - fb.0).abs() <= tol && fa.1 == fb.1 {
                let na: Vec<_> = fa.2.iter().filter(|x| x.is_some()).collect();
                let nb_: Vec<_> = fb.2.iter().filter(|x| x.is_some()).collect();
                let same_set = fa.2.len() == fb.2.len() && fa.2.iter().all(|x| fb.2.contains(x));
                if !(!na.is_empty() && !nb_.is_empty() && !same_set) {
                    let v = map.iter().find(|e| e.0 == a).map(|e| e.1).unwrap_or(a);
                    match map.iter_mut().find(|e| e.0 == b2) {
                        Some(e) => e.1 = v,
                        None => map.push((b2, v)),
                    }
                }
            }
        }
        for &c in &ol {
            let l = lvl(&cx.ir, c)?;
            if let Some(e) = map.iter().find(|e| e.0 == l) {
                let to = e.1;
                txt_r(&cx.ir, c)?;
                set_lvl(&mut cx.ir, c, to)?;
            }
        }
    }
    if cx.hc.on_cfg("bheadsent")? && cx.hc.fmt_in(&["hwp", "hwpx"]) {
        let mut drop = vec![];
        for &c in &cands {
            if src_is(&cx.ir, c, "bullet")? && sent_lead_bullet(&txt_or(&cx.ir, c)?)? {
                drop.push(c);
            }
        }
        for &c in &drop {
            txt_r(&cx.ir, c)?;
        }
        let ir = &cx.ir;
        cands = cands.iter().copied().filter(|c| !list_contains(ir, &drop, *c)).collect();
    }
    if cx.hc.on_cfg("hwclose")? && cx.hc.fmt_is("hwp") {
        let mut drop = vec![];
        for &c in &cands {
            if !src_is(&cx.ir, c, "outline")? && hw_closing(&txt_or(&cx.ir, c)?)? && !(cx.hc.on_cfg("bands")? && cx.ir.gtruthy(c, BANNER)) {
                drop.push(c);
            }
        }
        for &c in &drop {
            txt_r(&cx.ir, c)?;
        }
        let ir = &cx.ir;
        cands = cands.iter().copied().filter(|c| !list_contains(ir, &drop, *c)).collect();
    }
    {
        let ranks: std::collections::HashMap<String, usize> = li.branks.iter().cloned().collect();
        cands = super::p1_hwp::cand_filters(cx, seq, li.paras, cands, li.box_of, &ranks, body_sz)?;
    }
    assign_levels(cx, &cands, body_sz, li.faq)?;
    if cands.len() >= 3 {
        let mut lvset: Vec<i64> = vec![];
        for &c in &cands {
            if !src_is(&cx.ir, c, "box")? {
                let l = lvl(&cx.ir, c)?;
                if !lvset.contains(&l) {
                    lvset.push(l);
                }
            }
        }
        let mut all_non_outline = true;
        if lvset.len() == 1 {
            for &c in &cands {
                if src_is(&cx.ir, c, "outline")? {
                    all_non_outline = false;
                    break;
                }
            }
        }
        if lvset.len() == 1 && all_non_outline {
            let mut lead = 0;
            for &x in seq {
                if x == cands[0] {
                    break;
                }
                if t_is(&cx.ir, x, "p")? && role_par(&cx.ir, x) && !strip(&txt_d(&cx.ir, x)?).is_empty() {
                    lead += 1;
                }
            }
            if lead <= 1 {
                for &c in &cands[1..] {
                    let l = lvl(&cx.ir, c)?;
                    set_lvl(&mut cx.ir, c, l + 1)?;
                }
                cx.ir.req(cands[0], TEXT)?;
            }
        }
    }
    let l1: Vec<NId> = cands.iter().copied().filter(|c| cx.ir.get(*c, k.leadline).map(|v| cx.ir.eq(v, &Val::Int(1))).unwrap_or(false)).collect();
    if !l1.is_empty() && mast.is_none() {
        let l2: Vec<NId> = cands.iter().copied().filter(|c| cx.ir.get(*c, k.leadline).map(|v| cx.ir.eq(v, &Val::Int(2))).unwrap_or(false)).collect();
        let floor = if !l2.is_empty() { 3 } else { 2 };
        for &c in &cands {
            if c == l1[0] {
                set_lvl(&mut cx.ir, c, 1)?;
            } else if !l2.is_empty() && c == l2[0] {
                set_lvl(&mut cx.ir, c, 2)?;
            } else if !src_is(&cx.ir, c, "outline")? {
                let l = lvl(&cx.ir, c)?;
                set_lvl(&mut cx.ir, c, l.max(floor))?;
            }
        }
    }
    if let Some(m) = mast {
        set_lvl(&mut cx.ir, m, 1)?;
        let mut n = vec![m];
        n.extend(cands.iter().copied());
        cands = n;
    }
    for &b in &cands {
        cx.ir.set(b, ROLE, vstr("heading"));
        let l = {
            let h = hin(&cx.ir, b)?;
            cx.ir.req(h, LEVEL)?.clone()
        };
        cx.ir.set(b, LEVEL, l);
        cx.ir.pop(b, LIST);
        fire_name(&src_str(&cx.ir, b)?)?;
        cx.ir.req(b, TEXT)?;
        st_size_val(&cx.ir, b)?;
        st_flag(&cx.ir, b, BOLD)?;
    }
    Ok((cands, mast))
}
fn mast_cond(cx: &mut Cx, li: &LevIn<'_>, cands: &[NId]) -> R<bool> {
    let k = kk();
    let (c0, c1) = (cands[0], cands[1]);
    if !src_in(&cx.ir, c0, &["style", "bold"])? {
        return Ok(false);
    }
    let t0 = txt_r(&cx.ir, c0)?;
    if clen(strip(&t0)) > 20 {
        return Ok(false);
    }
    let mut n_same = 0;
    for &c in cands {
        if cx.ir.eq(cx.ir.req(c, TEXT)?, cx.ir.req(c0, TEXT)?) {
            n_same += 1;
        }
    }
    if n_same != 1 {
        return Ok(false);
    }
    if !src_in(&cx.ir, c1, &["style", "bold"])? || gt(&cx.ir, c0, k.formtitle) || hg_t(&cx.ir, c0, k.fam)? {
        return Ok(false);
    }
    let t1 = txt_r(&cx.ir, c1)?;
    if !(clen(strip(&t1)) > clen(strip(&t0)) + 8) {
        return Ok(false);
    }
    let mut inner = cx.hc.on_cfg("title2p")?;
    if inner {
        let org = cx.hc.on_cfg("orgmast")? && org_line(&t0, &t1)?;
        inner = !org;
    }
    if inner {
        inner = cx.hc.fmt_is("odt") && t2p_ok(&t0, &t1)?;
    }
    if inner {
        let none_or = |ir: &Ir, c: NId, key: Sym| matches!(ir.get(c, key), None | Some(Val::None));
        inner = none_or(&cx.ir, c1, OUTLINE) && none_or(&cx.ir, c1, k.inh_outline);
    }
    if inner {
        let s0 = st_size_val(&cx.ir, c0)?;
        inner = cx.ir.truthy(&s0);
    }
    if inner {
        let z0 = st_size(&cx.ir, c0, 0.0)?;
        let z1 = st_size(&cx.ir, c1, 0.0)?;
        inner = (z0 - z1).abs() <= 0.3;
    }
    if inner {
        inner = st_flag(&cx.ir, c0, BOLD)? == st_flag(&cx.ir, c1, BOLD)?;
    }
    if inner {
        inner = st_size(&cx.ir, c0, 0.0)? >= 1.4 * li.body_sz;
    }
    Ok(!inner)
}
fn mast_spared(cx: &mut Cx, li: &LevIn<'_>, cands: &[NId]) -> R<bool> {
    let (c0, c1) = (cands[0], cands[1]);
    let word = cx.hc.fmt_in(&["docx", "doc", "rtf", "odt", "hwp", "hwpx"]);
    if cx.hc.on_cfg("mastsib")? && own_text_sibling(cx, c0, c1, li.seq)? {
        cx.ir.set(c0, sym("_firstsec"), Val::Bool(true));
        return Ok(true);
    }
    if word && cx.hc.on_cfg("mastlarge")? && txt_r(&cx.ir, c0)?.chars().filter(|&c| c != '_' && crate::unitab2::isalnum(c)).count() > 8 {
        let z1 = st_size(&cx.ir, c1, 0.0)?;
        if st_size(&cx.ir, c0, 0.0)? >= 1.25 * (if z1 == 0.0 { 99.0 } else { z1 }) {
            return Ok(true);
        }
    }
    Ok(word && cx.hc.on_cfg("mastown")? && num_family(&txt_r(&cx.ir, c1)?)?.is_some())
}
pub fn own_text_sibling(cx: &mut Cx, a: NId, c: NId, seq: &[NId]) -> R<bool> {
    let word = cx.hc.fmt_in(&["docx", "doc", "rtf", "odt", "hwp", "hwpx"]);
    if (st_size(&cx.ir, a, 0.0)? - st_size(&cx.ir, c, 0.0)?).abs() > 0.3 || st_flag(&cx.ir, a, BOLD)? != st_flag(&cx.ir, c, BOLD)? {
        return Ok(false);
    }
    let (i, j) = match (seq.iter().position(|&x| x == a), seq.iter().position(|&x| x == c)) {
        (Some(i), Some(j)) => (i, j),
        _ => return Ok(false),
    };
    let tablegap = word && cx.hc.on_cfg("tablegap")?;
    for &x in seq.get(i + 1..j).unwrap_or(&[]) {
        if t_is(&cx.ir, x, "table")? {
            if tablegap && matches!(cx.ir.get(x, sym("rows")), Some(Val::List(l)) if cx.ir.list(*l).len() > 1) {
                return Ok(true);
            }
        } else if is_p(&cx.ir, x)? && matches!(cx.ir.get(x, ROLE), None) {
            let t = txt_d(&cx.ir, x)?;
            let t = strip(&t);
            if t.chars().count() >= 30 && super::p1_decl::sent_end(t)? {
                return Ok(true);
            }
        } else if is_p(&cx.ir, x)? && matches!(cx.ir.get(x, ROLE), Some(Val::Str(r)) if &**r == "paragraph") {
            let t = txt_d(&cx.ir, x)?;
            let t = strip(&t);
            if t.chars().count() >= 30 && super::p1_decl::sent_end(t)? {
                return Ok(true);
            }
        }
    }
    Ok(false)
}
fn lead(ir: &Ir, c: NId) -> R<bool> {
    let t = strip(&txt_r(ir, c)?).to_string();
    Ok(t.ends_with(':') && split_ws_count(&t) >= 8 && !is_m(219, &t)? && !(t.matches(':').count() == 1 && is_m(220, &t)?))
}
fn xf(cx: &mut Cx, li: &LevIn<'_>, c: NId) -> R<bool> {
    let k = kk();
    if !(cx.hc.on_cfg("explface")? && has_hconv_fmt(cx)) {
        return Ok(false);
    }
    let ir = &cx.ir;
    if !is_p(ir, c)? || gt(ir, c, LIST) || !(gt(ir, c, OUTLINE) || gt(ir, c, k.inh_outline) || gt(ir, c, k.xf_outline)) {
        return Ok(false);
    }
    if st_flag(ir, c, BOLD)? && !li.body_bold {
        return Ok(true);
    }
    Ok(st_size(ir, c, li.body_sz)? >= li.body_sz + 0.5)
}
fn kid_run(cx: &mut Cx, li: &LevIn<'_>, c: NId) -> R<bool> {
    let ir = &cx.ir;
    let seq = li.seq;
    let n = match list_index(ir, seq, c) {
        None => None,
        Some(i) => next_content(ir, seq, i)?,
    };
    let n = match n {
        None => return Ok(false),
        Some(n) => n,
    };
    if t_in_(ir, n, &["table", "figure"])? {
        return Ok(true);
    }
    let ct = txt_d(ir, c)?;
    let m1 = ex::match_(srx(S::BULLET_RE), &ct)?;
    let m2 = ex::match_(srx(S::BULLET_RE), &txt_or(ir, n)?)?;
    if let (Some(m1), Some(m2)) = (&m1, &m2) {
        if m1.group(1) != m2.group(1) {
            let rk = |g: Option<String>| -> i64 {
                let g = g.unwrap_or_default();
                li.branks.iter().find(|e| *e.0 == *g).map(|e| e.1 as i64).unwrap_or(0)
            };
            if rk(m2.group(1)) > rk(m1.group(1)) {
                return Ok(true);
            }
            return Ok(pin_left(ir, n)? > pin_left(ir, c)?);
        }
    }
    Ok(m1.is_some() && m2.is_none() && is_m(S::_CIRC_ENUM, &txt_or(ir, n)?)?)
}
fn tl_clause_after_bullet(ir: &Ir, c: NId) -> R<bool> {
    let t = txt_or(ir, c)?;
    let end = match ex::match_(srx(S::BULLET_RE), &t)? {
        Some(m) => m.end(0) as usize,
        None => 0,
    };
    let rest: String = t.chars().skip(end).collect();
    is_s(S::_TL_CLAUSE, &rest)
}

pub fn levels_post(cx: &mut Cx, cands: &[NId], flat: Option<&[NId]>) -> R<()> {
    if cx.hc.fmt_is("rtf") && cx.hc.on_cfg("rtfauth")? {
        let flat = match flat {
            Some(f) => f,
            None => return bail("rtfauth needs _flat"),
        };
        let mut last: Option<i64> = None;
        for &b in flat {
            let role_h = matches!(cx.ir.get(b, ROLE), Some(Val::Str(s)) if &**s == "heading");
            if !role_h || !cx.ir.gtruthy(b, LEVEL) {
                continue;
            }
            let cur = match cx.ir.get(b, LEVEL) {
                Some(Val::Int(i)) => *i,
                _ => return bail("level type"),
            };
            if cx.ir.gtruthy(b, OUTLINE) {
                let o = match cx.ir.get(b, OUTLINE) {
                    Some(Val::Int(i)) => *i,
                    _ => return bail("outline type"),
                };
                let nl = o.min(6);
                let _ = cur;
                cx.ir.set(b, LEVEL, Val::Int(nl));
                last = Some(nl);
            } else if let Some(l) = last {
                cx.ir.set(b, LEVEL, Val::Int((l + 1).min(6)));
            }
        }
    }
    let k = kk();
    for &b in cands {
        let v = cx.ir.pop(b, k.attcont);
        let truthy = match &v {
            None => false,
            Some(v) => cx.ir.truthy(v),
        };
        if truthy {
            cx.ir.set(b, ROLE, vstr("paragraph"));
            cx.ir.pop(b, LEVEL);
            cx.ir.req(b, TEXT)?;
        }
    }
    Ok(())
}

fn arg<'a>(a: &'a [Val], i: usize) -> R<&'a Val> {
    a.get(i).ok_or_else(|| Bail("missing arg".into()))
}
fn ids_of(ir: &Ir, v: &Val) -> R<(LId, Vec<NId>)> {
    let l = list_id(v)?;
    Ok((l, ir.nodes_of(l)?))
}
fn put_ids(ir: &mut Ir, l: LId, ids: &[NId]) {
    ir.touch_list(l);
    ir.lists[l as usize].v = ids.iter().map(|n| Val::Node(*n)).collect();
}
fn str_arg(cx: &Cx, v: &Val) -> R<String> {
    match v {
        Val::Str(s) => Ok(s.to_string()),
        Val::None => Ok(String::new()),
        v => {
            if cx.ir.truthy(v) {
                bail("str arg type")
            } else {
                Ok(String::new())
            }
        }
    }
}
fn f_org_line(cx: &mut Cx, a: &[Val]) -> R<Val> {
    let ta = str_arg(cx, arg(a, 0)?)?;
    let tb = match a.get(1) {
        None => String::new(),
        Some(v) => str_arg(cx, v)?,
    };
    Ok(Val::Bool(org_line(&ta, &tb)?))
}
fn f_letter_filter(cx: &mut Cx, a: &[Val]) -> R<Val> {
    let (cl, cands) = ids_of(&cx.ir, arg(a, 0)?)?;
    let (_, seq) = ids_of(&cx.ir, arg(a, 1)?)?;
    match letter_filter(cx, &cands, &seq)? {
        None => Ok(Val::List(cl)),
        Some(v) => Ok(Val::List(cx.ir.node_list(&v))),
    }
}
fn f_sent_lead_bullet(cx: &mut Cx, a: &[Val]) -> R<Val> {
    match arg(a, 0)? {
        Val::Str(s) => Ok(Val::Bool(sent_lead_bullet(s)?)),
        _ => {
            let _ = cx;
            bail("sent_lead_bullet arg")
        }
    }
}
fn f_hw_closing(_cx: &mut Cx, a: &[Val]) -> R<Val> {
    match arg(a, 0)? {
        Val::Str(s) => Ok(Val::Bool(hw_closing(s)?)),
        _ => bail("hw_closing arg"),
    }
}
fn branks_of(ir: &Ir, v: &Val) -> R<Vec<(String, usize)>> {
    match v {
        Val::None => Ok(vec![]),
        Val::Node(n) => {
            let mut out = vec![];
            for (kx, x) in ir.nodes[*n as usize].items.iter() {
                match x {
                    Val::Int(i) if *i >= 0 => out.push((name(*kx).to_string(), *i as usize)),
                    _ => return bail("branks value"),
                }
            }
            Ok(out)
        }
        _ => bail("branks type"),
    }
}
fn f_bhead_peers(cx: &mut Cx, a: &[Val]) -> R<Val> {
    let (_, seq) = ids_of(&cx.ir, arg(a, 0)?)?;
    let (cl, mut cands) = ids_of(&cx.ir, arg(a, 1)?)?;
    let br = branks_of(&cx.ir, arg(a, 3)?)?;
    bhead_peers(cx, &seq, &mut cands, &br)?;
    put_ids(&mut cx.ir, cl, &cands);
    Ok(Val::List(cl))
}
fn f_assign_levels(cx: &mut Cx, a: &[Val]) -> R<Val> {
    let (_, cands) = ids_of(&cx.ir, arg(a, 0)?)?;
    let sz = numf(arg(a, 1)?)?;
    let faq = matches!(a.get(2), Some(Val::Bool(true)));
    assign_levels(cx, &cands, sz, faq)?;
    Ok(Val::None)
}
fn node_vec(ir: &Ir, v: &Val) -> R<Vec<(Vec<Val>,)>> {
    let l = list_id(v)?;
    let mut out = vec![];
    for x in ir.list(l) {
        match x {
            Val::Tuple(t) => out.push((t.to_vec(),)),
            _ => return bail("tuple expected"),
        }
    }
    Ok(out)
}
fn rcs(v: &Val) -> R<Rc<str>> {
    match v {
        Val::Str(s) => Ok(s.clone()),
        _ => bail("str expected"),
    }
}
fn f_levels_pre(cx: &mut Cx, a: &[Val]) -> R<Val> {
    let (_, seq) = ids_of(&cx.ir, arg(a, 0)?)?;
    let (_, cands) = ids_of(&cx.ir, arg(a, 1)?)?;
    let mut numsib = vec![];
    for (t,) in node_vec(&cx.ir, arg(a, 2)?)? {
        numsib.push((node(&t[0])?, t[1].clone(), rcs(&t[2])?.to_string()));
    }
    let mut numhead = vec![];
    for (t,) in node_vec(&cx.ir, arg(a, 3)?)? {
        numhead.push((node(&t[0])?, rcs(&t[1])?.to_string(), rcs(&t[2])?.to_string()));
    }
    let mut inhhead = vec![];
    for (t,) in node_vec(&cx.ir, arg(a, 4)?)? {
        inhhead.push((node(&t[0])?, t[1].clone(), rcs(&t[2])?.to_string()));
    }
    let branks = branks_of(&cx.ir, arg(a, 5)?)?;
    let body_sz = numf(arg(a, 6)?)?;
    let body_bold = matches!(arg(a, 7)?, Val::Bool(true));
    let faq = matches!(arg(a, 8)?, Val::Bool(true));
    let empty = std::collections::HashMap::new();
    let li = LevIn { paras: &[], box_of: &empty, blocks: 0, seq: &seq, numsib: &numsib, numhead: &numhead, inhhead: &inhhead, branks: &branks, claus: &Default::default(), body_sz, body_bold, faq };
    let (c, m) = levels_pre(cx, &li, cands)?;
    let cl = cx.ir.node_list(&c);
    Ok(Val::Tuple(Rc::new(vec![Val::List(cl), match m {
        Some(n) => Val::Node(n),
        None => Val::None,
    }])))
}
fn f_levels_post(cx: &mut Cx, a: &[Val]) -> R<Val> {
    let (_, cands) = ids_of(&cx.ir, arg(a, 0)?)?;
    let flat = match a.get(1) {
        None | Some(Val::None) => None,
        Some(v) => Some(ids_of(&cx.ir, v)?.1),
    };
    levels_post(cx, &cands, flat.as_deref())?;
    Ok(Val::None)
}

pub const FNS: &[(&str, F)] = &[
    ("org_line", f_org_line),
    ("_letter_filter", f_letter_filter),
    ("_sent_lead_bullet", f_sent_lead_bullet),
    ("_hw_closing", f_hw_closing),
    ("_bhead_peers", f_bhead_peers),
    ("_assign_levels", f_assign_levels),
    ("levels_pre", f_levels_pre),
    ("levels_post", f_levels_post),
];

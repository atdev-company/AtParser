// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use super::f5c_base::lim;
use super::api::*;
use super::fam_tables::body_style;
use super::ir::*;
use super::rx::{self, Rx};
use super::rxdata::headtree as H;
use super::rxdata::structure as S;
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
fn srx(i: usize) -> Rx {
    Rx(S::PATS, i)
}

#[derive(Default)]
pub struct St {
    pub cont: HashMap<NId, i64>,
    pub hwpfam: bool,
    pub att_bare: bool,
    pub puanum: bool,
}
thread_local! {
    pub static ST: RefCell<St> = RefCell::new(St::default());
    static NKC: RefCell<HashMap<(String, bool, bool), NK>> = RefCell::new(HashMap::new());
    static RXC: RefCell<super::rx::FxMap<(usize, usize), Rc<Regex>>> = RefCell::new(Default::default());
}
pub fn cont_get(n: NId) -> Option<i64> {
    ST.with(|s| s.borrow().cont.get(&n).copied())
}
pub fn cont_truthy(n: NId) -> bool {
    cont_get(n).map_or(false, |v| v != 0)
}
pub fn st_flags() -> (bool, bool, bool) {
    ST.with(|s| {
        let s = s.borrow();
        (s.hwpfam, s.att_bare, s.puanum)
    })
}
pub fn state_arg<'a>(cx: &Cx, args: &'a [Val], n: usize) -> R<&'a [Val]> {
    if args.len() > n {
        let l = list_id(&args[n])?;
        let v = cx.ir.list(l);
        let fl = list_id(v.get(0).ok_or_else(|| Bail("state".into()))?)?;
        let f = cx.ir.list(fl);
        let g = |i: usize| -> R<bool> {
            match f.get(i) {
                Some(Val::Bool(b)) => Ok(*b),
                _ => bail("state flag"),
            }
        };
        let (a, b, c) = (g(0)?, g(1)?, g(2)?);
        let mut cont = HashMap::new();
        for e in &v[1..] {
            let el = list_id(e)?;
            let ev = cx.ir.list(el);
            match (ev.get(0), ev.get(1)) {
                (Some(Val::Node(p)), Some(Val::Int(bx))) => {
                    cont.insert(*p, *bx);
                }
                _ => return bail("state cont"),
            }
        }
        ST.with(|s| *s.borrow_mut() = St { cont, hwpfam: a, att_bare: b, puanum: c });
        NKC.with(|c| c.borrow_mut().clear());
    }
    Ok(&args[..n])
}

fn get_re(r: Rx) -> R<Rc<Regex>> {
    let key = (r.0.as_ptr() as usize, r.1);
    RXC.with(|c| {
        if let Some(x) = c.borrow().get(&key) {
            return Ok(x.clone());
        }
        let (pat, fl) = r.0[r.1];
        let re = Rc::new(Regex::compile(pat, fl & !32).map_err(|e| Bail(format!("re.compile {}", e)))?);
        c.borrow_mut().insert(key, re.clone());
        Ok(re)
    })
}
pub fn rmatch(r: Rx, s: &str) -> R<Option<rx::M>> {
    let re = get_re(r)?;
    if re.misses_start(s, &Mode::Match) { return Ok(None); }
    let chars = super::rx::to_chars(s);
    match re.exec(&chars, 0, Mode::Match, false).map_err(|_| Bail("regex step limit".into()))? {
        Some(caps) => Ok(Some(rx::M { chars, caps })),
        None => Ok(None),
    }
}

static MYP: &[(&str, u32)] = &[
    ("", 0),
    (r"^제\s*(\d+)\s*편", 32),
    (r"^제\s*(\d+)\s*장", 32),
    (r"^제\s*(\d+)\s*절", 32),
    (r"^제\s*(\d+)\s*관", 32),
    (r"^제\s*(\d+)\s*조", 32),
    (r"^(\d+)\.(\d+)\.(\d+)\.?\s", 32),
    (r"^(\d+)\.(\d+)\.?\s", 32),
    (r"^(\d+)\.\s", 32),
    (r"^\((\d+)\)", 32),
    (r"^(\d+)\)\s", 32),
    (r"^([가-하])\.\s", 32),
    (r"^\(([가-하])\)", 32),
    (r"^([A-Z])\.\s", 32),
    (r"^([ⅠⅡⅢⅣⅤⅥⅦⅧⅨⅩ]+|[IVX]+)\s*\.", 32),
    (r"^([①-⑳])", 32),
    (r"^(?:부표|별표|별첨|부록|Appendix|Annex)\s*(\d+)", 32),
    (r"^([가-하])\)\s", 32),
    (r"^([⑴-⒇])", 32),
    (r"^([㉮-㉻])", 32),
    (r"(?i)\s*([^\W\d_]{3,12})\.?\s+(?:\d+|[IVXLC]+|[A-Z])\b", 34),
];
const FAM_NAMES: [&str; 19] = ["제N편", "제N장", "제N절", "제N관", "제N조", "N.N.N", "N.N", "N.", "(N)", "N)", "가.", "(가)", "A.", "R.", "①", "부표N", "가)", "⑴", "㉮"];
const FAM_GROUPS: [usize; 19] = [1, 1, 1, 1, 1, 3, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1];
pub fn fam_rank(k: &str) -> i64 {
    FAM_NAMES.iter().position(|x| *x == k).map_or(99, |i| i as i64)
}
const HANGUL: &str = "가나다라마바사아자차카타파하";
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
fn nwords(s: &str) -> usize {
    s.split(is_space).filter(|x| !x.is_empty()).count()
}
fn tail_from(s: &str, n: usize) -> &str {
    if s.is_ascii() {
        return &s[n.min(s.len())..];
    }
    match s.char_indices().nth(n) {
        Some((i, _)) => &s[i..],
        None => "",
    }
}
fn dec_val(g: &str) -> R<i64> {
    let mut v: i64 = 0;
    for ch in g.chars() {
        let d = crate::infer::decimal(ch).ok_or_else(|| Bail("decimal".into()))? as i64;
        v = v.checked_mul(10).and_then(|x| x.checked_add(d)).ok_or_else(|| Bail("big int".into()))?;
    }
    Ok(v)
}
pub fn round1(x: f64) -> R<f64> {
    if crate::util::half_point(x) { return Ok(if x == 0.0 { 0.0 } else { x }); }
    if !x.is_finite() || x.abs() > 1e15 {
        return bail("round");
    }
    let r: f64 = format!("{:.1}", x).parse().map_err(|_| Bail("round".into()))?;
    Ok(if r == 0.0 { 0.0 } else { r })
}
#[derive(Default)]
struct Ctr<K: PartialEq + Clone> {
    v: Vec<(K, i64)>,
}
impl<K: PartialEq + Clone> Ctr<K> {
    fn add(&mut self, k: K, n: i64) {
        match self.v.iter_mut().find(|e| e.0 == k) {
            Some(e) => e.1 += n,
            None => self.v.push((k, n)),
        }
    }
    fn get(&self, k: &K) -> i64 {
        self.v.iter().find(|e| &e.0 == k).map_or(0, |e| e.1)
    }
    fn most_common1(&self) -> Option<(K, i64)> {
        let mut best: Option<&(K, i64)> = None;
        for e in &self.v {
            if best.map_or(true, |b| e.1 > b.1) {
                best = Some(e);
            }
        }
        best.cloned()
    }
}

pub fn is_head(ir: &Ir, b: NId) -> bool {
    matches!(ir.get(b, ROLE), Some(Val::Str(x)) if &**x == "heading") && ir.gtruthy(b, LEVEL)
}
pub fn lvl(ir: &Ir, b: NId) -> R<i64> {
    ir.req_int(b, LEVEL)
}
fn role_para(ir: &Ir, b: NId) -> bool {
    match ir.get(b, ROLE) {
        None => true,
        Some(Val::Str(x)) => &**x == "paragraph",
        _ => false,
    }
}
fn role_in(ir: &Ir, b: NId, ss: &[&str]) -> bool {
    match ir.get(b, ROLE) {
        None => ss.contains(&"paragraph"),
        Some(Val::Str(x)) => ss.contains(&&**x),
        _ => false,
    }
}
pub fn tx(ir: &Ir, b: NId) -> R<&str> {
    ir.str_or(b, TEXT, "")
}
pub fn txo(ir: &Ir, b: NId) -> R<&str> {
    match ir.get(b, TEXT) {
        None | Some(Val::None) => Ok(""),
        Some(Val::Str(s)) => Ok(s),
        Some(v) => {
            if ir.truthy(v) {
                bail("text type")
            } else {
                Ok("")
            }
        }
    }
}
pub fn sub(ir: &Ir, b: NId, outer: Sym, inner: Sym) -> R<Val> {
    match ir.get(b, outer) {
        None | Some(Val::None) => Ok(Val::None),
        Some(Val::Node(n)) => Ok(ir.get(*n, inner).cloned().unwrap_or(Val::None)),
        Some(v) => {
            if ir.truthy(v) {
                bail("sub: not a dict")
            } else {
                Ok(Val::None)
            }
        }
    }
}
fn num0(ir: &Ir, v: &Val) -> R<f64> {
    if !ir.truthy(v) {
        return Ok(0.0);
    }
    numf(v)
}
pub fn style_size(ir: &Ir, b: NId) -> R<f64> {
    let v = sub(ir, b, STYLE, SIZE)?;
    num0(ir, &v)
}
pub fn style_bold(ir: &Ir, b: NId) -> R<bool> {
    Ok(ir.truthy(&sub(ir, b, STYLE, BOLD)?))
}
fn src_val(ir: &Ir, b: NId) -> R<Val> {
    sub(ir, b, HINFO, SRC)
}
fn src_in(ir: &Ir, b: NId, ss: &[&str]) -> R<bool> {
    Ok(matches!(src_val(ir, b)?, Val::Str(x) if ss.contains(&&*x)))
}
fn list_explicit(ir: &Ir, b: NId) -> R<bool> {
    Ok(ir.truthy(&sub(ir, b, LIST, EXPLICIT)?))
}
fn nodes_vec(ir: &Ir, v: &Val) -> R<Vec<NId>> {
    ir.nodes_of(list_id(v)?)
}
fn cfg_of(v: &Val) -> R<Option<NId>> {
    match v {
        Val::None => Ok(None),
        Val::Node(n) => Ok(Some(*n)),
        _ => bail("cfg type"),
    }
}
fn cfg_get(ir: &Ir, cfg: Option<NId>, k: &str) -> Val {
    match cfg {
        Some(c) => ir.get(c, sym(k)).cloned().unwrap_or(Val::None),
        None => Val::None,
    }
}
fn cfg_fmt(ir: &Ir, cfg: Option<NId>) -> R<Option<Rc<str>>> {
    match cfg_get(ir, cfg, "_fmt") {
        Val::None => Ok(None),
        Val::Str(s) => Ok(Some(s)),
        v => {
            if ir.truthy(&v) {
                bail("fmt type")
            } else {
                Ok(None)
            }
        }
    }
}
fn fmt_in(f: &Option<Rc<str>>, ss: &[&str]) -> bool {
    f.as_deref().map_or(false, |x| ss.contains(&x))
}
const FLOW_FMTS: [&str; 6] = ["docx", "doc", "odt", "rtf", "hwp", "hwpx"];
fn non_flow(ir: &Ir, cfg: Option<NId>) -> R<bool> {
    if ir.truthy(&cfg_get(ir, cfg, "slides")) {
        return Ok(true);
    }
    let f = cfg_fmt(ir, cfg)?;
    Ok(match f {
        Some(x) => !x.is_empty() && !FLOW_FMTS.contains(&&*x),
        None => false,
    })
}

pub fn set_(cx: &mut Cx, b: NId, lv: i64) -> R<()> {
    if lv != 0 && cx.ir.gtruthy(b, _PARENP) {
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
    tx(&cx.ir, b)?;
    Ok(())
}

pub type NK = (Option<&'static str>, Vec<i64>);
pub fn num_key(text: &str, pua: bool) -> R<NK> {
    let (hwpfam, _ab, puanum) = st_flags();
    let ck = (text.to_string(), pua && puanum, hwpfam);
    if let Some(v) = NKC.with(|c| c.borrow().get(&ck).cloned()) {
        return Ok(v);
    }
    let r = num_key_raw(text, pua, hwpfam, puanum)?;
    NKC.with(|c| {
        let mut c = c.borrow_mut();
        if c.len() > 200000 {
            c.clear();
        }
        c.insert(ck, r.clone());
    });
    Ok(r)
}
fn num_key_raw(text: &str, pua: bool, hwpfam: bool, puanum: bool) -> R<NK> {
    let s = nsp(text);
    if pua && puanum {
        if let Some(f) = s.chars().next() {
            if ('\u{F02B1}'..='\u{F02BF}').contains(&f) {
                return Ok((Some("①"), vec![f as i64 - 0xF02B0]));
            }
        }
    }
    let nfam = if hwpfam { 19 } else { 16 };
    for fi in 0..nfam {
        let m = match rmatch(Rx(MYP, fi + 1), &s)? {
            Some(m) => m,
            None => continue,
        };
        let mut nums = vec![];
        for gi in 1..=FAM_GROUPS[fi] {
            let g = match m.group(gi) {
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
                nums.push(dec_val(&g)?);
            } else if let Some(r) = roman(&g) {
                nums.push(r);
            } else if one && HANGUL.contains(chs[0]) {
                nums.push(HANGUL.chars().position(|x| x == chs[0]).unwrap() as i64 + 1);
            } else if one && crate::infer::is_alpha(chs[0]) {
                let mut u = chs[0].to_uppercase();
                let c0 = u.next().unwrap();
                if u.next().is_some() {
                    return bail("upper multi");
                }
                nums.push(c0 as i64 - 64);
            }
        }
        return Ok((Some(FAM_NAMES[fi]), nums));
    }
    Ok((None, vec![]))
}
fn nk_of(ir: &Ir, b: NId, pua: bool) -> R<NK> {
    num_key(tx(ir, b)?, pua)
}

fn size0(ir: &Ir, b: NId) -> R<f64> {
    style_size(ir, b)
}
fn fonts_differ(ir: &Ir, a: NId, b: NId) -> R<bool> {
    let (fa, fb) = (sub(ir, a, STYLE, FONT)?, sub(ir, b, STYLE, FONT)?);
    Ok(ir.truthy(&fa) && ir.truthy(&fb) && !ir.eq(&fa, &fb))
}
pub fn nn_face(ir: &Ir, a: NId, b: NId) -> R<bool> {
    if (size0(ir, a)? - size0(ir, b)?).abs() > 1.6 || style_bold(ir, a)? != style_bold(ir, b)? {
        return Ok(false);
    }
    Ok(!fonts_differ(ir, a, b)?)
}
pub fn same_face(ir: &Ir, a: NId, b: NId) -> R<bool> {
    if (size0(ir, a)? - size0(ir, b)?).abs() >= 0.3 || style_bold(ir, a)? != style_bold(ir, b)? {
        return Ok(false);
    }
    Ok(!fonts_differ(ir, a, b)?)
}
fn face_eq(ir: &Ir, a: NId, b: NId) -> R<bool> {
    let (sa, sb) = (sub(ir, a, STYLE, SIZE)?, sub(ir, b, STYLE, SIZE)?);
    if !(ir.truthy(&sa) && ir.truthy(&sb)) {
        return Ok(false);
    }
    Ok((numf(&sa)? - numf(&sb)?).abs() < 0.3 && style_bold(ir, a)? == style_bold(ir, b)? && src_in(ir, b, &["style", "bold", "outline"])?)
}
fn face_lighter(ir: &Ir, x: NId, lab: NId) -> R<bool> {
    let (sx, sl) = (sub(ir, x, STYLE, SIZE)?, sub(ir, lab, STYLE, SIZE)?);
    if !ir.truthy(&sx) || !ir.truthy(&sl) {
        return Ok(false);
    }
    let (fx, fl) = (numf(&sx)?, numf(&sl)?);
    Ok(fx < fl - 0.4 || ((fx - fl).abs() <= 0.4 && style_bold(ir, lab)? && !style_bold(ir, x)?))
}
pub fn title_line(ir: &Ir, b: NId, maxlen: usize, msent_ok: bool) -> R<bool> {
    let raw = txo(ir, b)?;
    let t = nsp(raw);
    if t.is_empty() || t.chars().count() > maxlen || strip(raw).contains('\n') {
        return Ok(false);
    }
    if rx::is_search(hrx(49), &t)? {
        return Ok(false);
    }
    Ok(role_para(ir, b)
        && !ir.gtruthy(b, PLAIN_LINE)
        && !ir.gtruthy(b, _LP)
        && (msent_ok || !ir.gtruthy(b, _MSENT))
        && !ir.gtruthy(b, TOC_LINE)
        && !ir.gtruthy(b, sym("_tocl"))
        && !ir.gtruthy(b, COLS)
        && !list_explicit(ir, b)?)
}
fn bold_line(ir: &Ir, b: NId, maxlen: usize) -> R<Val> {
    let raw = txo(ir, b)?;
    let t = nsp(raw);
    if t.is_empty() || t.chars().count() > maxlen || strip(raw).contains('\n') {
        return Ok(Val::Bool(false));
    }
    let bold = sub(ir, b, STYLE, BOLD)?;
    if !ir.truthy(&bold) {
        return Ok(bold);
    }
    Ok(Val::Bool(role_para(ir, b) && !ir.gtruthy(b, PLAIN_LINE) && !ir.gtruthy(b, sym("_tocl")) && !ir.gtruthy(b, TOC_LINE) && !ir.gtruthy(b, COLS)))
}
pub fn is_caps(t: &str) -> Option<bool> {
    let al: Vec<char> = t.chars().filter(|&c| crate::infer::is_alpha(c)).collect();
    let l: Vec<char> = al
        .iter()
        .copied()
        .filter(|c| c.to_lowercase().collect::<String>() != c.to_uppercase().collect::<String>())
        .collect();
    if l.len() < 3 || (l.len() as f64) < 0.8 * al.len() as f64 {
        return None;
    }
    Some(l.iter().all(|c| crate::pyuni::isupper(c)))
}
fn caps_true(t: &str) -> bool {
    is_caps(t) == Some(true)
}
pub fn peer_of(ir: &Ir, a: NId, c: NId) -> R<bool> {
    let (ka, na) = nk_of(ir, a, false)?;
    let (kc, nc) = nk_of(ir, c, false)?;
    Ok(ka.is_some() && ka == kc && !na.is_empty() && !nc.is_empty() && na.len() == nc.len() && na[..na.len() - 1] == nc[..nc.len() - 1] && nc[nc.len() - 1] > na[na.len() - 1])
}
pub fn ser_key(ir: &Ir, b: NId) -> R<Option<(String, i64)>> {
    let raw = txo(ir, b)?;
    let stripped: String = raw.chars().filter(|c| !matches!(c, '*' | '_' | '`' | '\\')).collect();
    let t = nsp(&stripped);
    let m = match rmatch(hrx(11), &t)? {
        Some(m) => m,
        None => return Ok(None),
    };
    let g = m.group(2).unwrap();
    let n: Option<i64> = if g.chars().next().map_or(false, |c| c.is_ascii_digit() || crate::unitab::is_nd(c)) {
        Some(dec_val(&g)?)
    } else if let Some(r) = roman(&g) {
        Some(r)
    } else if g.chars().count() == 1 {
        Some(g.chars().next().unwrap() as i64 - 64)
    } else {
        None
    };
    match n {
        Some(n) if n != 0 => Ok(Some((m.group(1).unwrap().to_lowercase(), n))),
        _ => Ok(None),
    }
}
pub fn att_any(t: &str, wide: bool) -> R<bool> {
    if rx::is_match(hrx(36), t)? {
        return Ok(true);
    }
    if !wide {
        return Ok(false);
    }
    let (_, att_bare, _) = st_flags();
    if att_bare && rx::is_match(hrx(38), t)? {
        return Ok(true);
    }
    match rmatch(hrx(37), t)? {
        Some(m) => match m.group(4) {
            Some(g) if !g.is_empty() => {
                let c = g.chars().next().unwrap();
                let isdig = if c.is_ascii() { c.is_ascii_digit() } else { crate::unitab::is_digit_char(c) };
                Ok(!":：-~)]>】〉".contains(c) && !isdig)
            }
            _ => Ok(false),
        },
        None => Ok(false),
    }
}
pub fn parallel_part(ir: &Ir, t: NId, top: &[NId]) -> R<bool> {
    let pw = match rmatch(hrx_my(20), tx(ir, t)?)? {
        Some(m) => m,
        None => return Ok(false),
    };
    let w = pw.group(1).unwrap().to_lowercase();
    for x in top {
        if let Some(m) = rmatch(hrx_my(20), tx(ir, *x)?)? {
            if m.group(1).unwrap().to_lowercase() == w {
                return Ok(true);
            }
        }
    }
    Ok(false)
}
fn hrx_my(i: usize) -> Rx {
    Rx(MYP, i)
}
pub fn dl_inlist(cx: &Cx, paras: &[NId], n: usize, b: NId) -> R<bool> {
    let ir = &cx.ir;
    let dn = |c: NId| -> R<Option<NId>> {
        match ir.get(c, LIST) {
            None | Some(Val::None) => Ok(None),
            Some(Val::Node(x)) => Ok(Some(*x)),
            Some(v) => {
                if ir.truthy(v) {
                    bail("list type")
                } else {
                    Ok(None)
                }
            }
        }
    };
    let lget = |l: Option<NId>, k: Sym| -> Val { l.and_then(|x| ir.get(x, k).cloned()).unwrap_or(Val::None) };
    let li = dn(b)?;
    if !cx.hc.fmt_is("doc") {
        return Ok(false);
    }
    if !ir.truthy(&lget(li, EXPLICIT)) || !ir.truthy(&lget(li, ORDERED)) {
        return Ok(false);
    }
    let lv = match li.and_then(|x| ir.get(x, LEVEL)) {
        None => 0.0,
        Some(v) => numf(v)?,
    };
    if lv < 1.0 || !ir.gtruthy(b, NKEY) || ir.gtruthy(b, OUTLINE) {
        return Ok(false);
    }
    let nk0 = |c: NId| -> R<Val> {
        match ir.get(c, NKEY) {
            None | Some(Val::None) => Ok(Val::None),
            Some(Val::Tuple(t)) => Ok(t.get(0).cloned().unwrap_or(Val::None)),
            Some(Val::List(l)) => Ok(ir.list(*l).get(0).cloned().unwrap_or(Val::None)),
            Some(v) => {
                if ir.truthy(v) {
                    bail("nkey type")
                } else {
                    Ok(Val::None)
                }
            }
        }
    };
    let bk = nk0(b)?;
    for q in (0..n).rev() {
        let c = paras[q];
        if is_head(ir, c) && !ir.eq(&nk0(c)?, &bk) {
            return Ok(false);
        }
        let lc = dn(c)?;
        if ir.eq(&nk0(c)?, &bk) && ir.truthy(&lget(lc, EXPLICIT)) {
            let lcl = match lc.and_then(|x| ir.get(x, LEVEL)) {
                None => 0.0,
                Some(v) => numf(v)?,
            };
            if lcl == lv - 1.0 {
                return Ok(true);
            }
        }
    }
    Ok(false)
}

fn heads_of(ir: &Ir, paras: &[NId]) -> Vec<NId> {
    paras.iter().copied().filter(|b| is_head(ir, *b)).collect()
}
fn vint(v: i64) -> Val {
    Val::Int(v)
}

pub fn rule_sibx(cx: &mut Cx, heads: &[NId]) -> R<()> {
    let n = heads.len();
    let mut keys = Vec::with_capacity(n);
    for b in heads {
        keys.push(ser_key(&cx.ir, *b)?);
    }
    let mut done: HashSet<usize> = HashSet::new();
    let mut i = 0usize;
    while i < n {
        if keys[i].is_none() || done.contains(&i) {
            i += 1;
            continue;
        }
        let (w, mut last) = keys[i].clone().unwrap();
        let mut chain = vec![i];
        let mut j = i + 1;
        while j < n {
            if let Some((w2, l2)) = &keys[j] {
                if *w2 == w && *l2 == last + 1 {
                    chain.push(j);
                    last += 1;
                    j += 1;
                    continue;
                }
            }
            let mut mn = i64::MAX;
            for c in &chain {
                mn = mn.min(lvl(&cx.ir, heads[*c])?);
            }
            if lvl(&cx.ir, heads[j])? > mn {
                j += 1;
                continue;
            }
            break;
        }
        if chain.len() >= 3 {
            let mut lv: Ctr<i64> = Ctr::default();
            for c in &chain {
                lv.add(lvl(&cx.ir, heads[*c])?, 1);
            }
            let (mode, mc) = lv.most_common1().unwrap();
            if lv.v.len() > 1 && mc >= 2 {
                let mut moves: Vec<(usize, i64)> = vec![];
                let cs: HashSet<usize> = chain.iter().copied().collect();
                for c in &chain {
                    let old = lvl(&cx.ir, heads[*c])?;
                    if old == mode {
                        continue;
                    }
                    let delta = mode - old;
                    let mut kids = vec![];
                    for q in (*c + 1)..n {
                        if lvl(&cx.ir, heads[q])? <= old || cs.contains(&q) {
                            break;
                        }
                        kids.push(q);
                    }
                    moves.push((*c, mode));
                    for q in kids {
                        moves.push((q, (lvl(&cx.ir, heads[q])? + delta).min(lim()).max(1)));
                    }
                }
                for (q, l2) in moves {
                    set_(cx, heads[q], l2)?;
                }
            }
        }
        for c in &chain {
            done.insert(*c);
        }
        i = if chain.len() > 1 { *chain.last().unwrap() + 1 } else { i + 1 };
    }
    Ok(())
}

pub fn rule_numpeer(cx: &mut Cx, heads: &[NId]) -> R<()> {
    let n = heads.len();
    let mut info: Vec<NK> = Vec::with_capacity(n);
    for b in heads {
        info.push(nk_of(&cx.ir, *b, false)?);
    }
    for bi in 0..n {
        let b = heads[bi];
        let (k, nn) = info[bi].clone();
        if !matches!(k, Some("N.") | Some("N.N") | Some("N.N.N")) || nn.is_empty() {
            continue;
        }
        let lv = lvl(&cx.ir, b)?;
        let mut p: Option<usize> = None;
        let mut q: Option<usize> = None;
        let same = |ij: &NK| -> bool { ij.0 == k && !ij.1.is_empty() && ij.1.len() == nn.len() && ij.1[..ij.1.len() - 1] == nn[..nn.len() - 1] };
        for j in (0..bi).rev() {
            let lj = lvl(&cx.ir, heads[j])?;
            if lj < lv && same(&info[j]) && info[j].1[info[j].1.len() - 1] == nn[nn.len() - 1] - 1 {
                p = Some(j);
                break;
            }
            if lj <= lv - 1 && info[j].0 != k {
                break;
            }
        }
        for j in (bi + 1)..n {
            if same(&info[j]) && info[j].1[info[j].1.len() - 1] == nn[nn.len() - 1] + 1 {
                q = Some(j);
                break;
            }
            if lvl(&cx.ir, heads[j])? < lv && info[j].0 != k {
                break;
            }
        }
        if p.is_none() && q.is_none() {
            continue;
        }
        let l = match p {
            Some(pp) => lvl(&cx.ir, heads[pp])?,
            None => lvl(&cx.ir, heads[q.unwrap()])?,
        };
        if l < 2 || l >= lv || (p.is_some() && q.is_some() && lvl(&cx.ir, heads[q.unwrap()])? != l) {
            continue;
        }
        let mut ok = true;
        let mut js = vec![];
        if let Some(pp) = p {
            js.push(pp);
        }
        if let Some(qq) = q {
            js.push(qq);
        }
        for j in &js {
            if (size0(&cx.ir, b)? - size0(&cx.ir, heads[*j])?).abs() >= 0.3 || style_bold(&cx.ir, b)? != style_bold(&cx.ir, heads[*j])? {
                ok = false;
            }
        }
        if let Some(pp) = p {
            for j in (pp + 1)..bi {
                if lvl(&cx.ir, heads[j])? <= l {
                    ok = false;
                    break;
                }
            }
        }
        if let Some(qq) = q {
            for j in (bi + 1)..qq {
                if lvl(&cx.ir, heads[j])? <= l {
                    ok = false;
                    break;
                }
            }
        }
        if !ok {
            continue;
        }
        let delta = l - lv;
        set_(cx, b, l)?;
        for j in (bi + 1)..n {
            if lvl(&cx.ir, heads[j])? <= lv {
                break;
            }
            let nl = (lvl(&cx.ir, heads[j])? + delta).min(lim()).max(1);
            set_(cx, heads[j], nl)?;
        }
    }
    Ok(())
}

pub fn rule_dotfam(cx: &mut Cx, paras: &[NId]) -> R<()> {
    rule_nnfam(cx, paras, true)
}

pub fn rule_nnfam(cx: &mut Cx, paras: &[NId], dot: bool) -> R<()> {
    let rxi = if dot { 10 } else { 9 };
    let (hwpfam, _, _) = st_flags();
    let mut mem: Vec<(usize, i64, i64, NId)> = vec![];
    for (n, &b) in paras.iter().enumerate() {
        let t = nsp(txo(&cx.ir, b)?);
        let m = match rmatch(hrx(rxi), &t)? {
            Some(m) => m,
            None => continue,
        };
        let after = tail_from(&t, m.end(0) as usize).to_string();
        if !rx::is_search(hrx(13), &after)? {
            continue;
        }
        if cx.ir.gtruthy(b, _TOCNEST) {
            continue;
        }
        if dot && hwpfam && cx.hc.on("dotfield")? && rx::is_match(hrx(14), &after)? {
            continue;
        }
        if dot && cx.hc.on("dldotlist")? && dl_inlist(cx, paras, n, b)? {
            continue;
        }
        let ok;
        if dot {
            let ex = if list_explicit(&cx.ir, b)? {
                let l = cx.ir.pop(b, LIST);
                match l {
                    Some(Val::Node(ln)) => Some(cx.ir.dict_copy(ln)),
                    _ => return bail("list pop"),
                }
            } else {
                None
            };
            ok = is_head(&cx.ir, b) || (title_line(&cx.ir, b, 80, false)? && !rx::is_search(hrx(15), &t)?);
            if let Some(e) = ex {
                cx.ir.set(b, LIST, Val::Node(e));
            }
        } else {
            ok = is_head(&cx.ir, b) || (title_line(&cx.ir, b, 80, false)? && !list_explicit(&cx.ir, b)?);
        }
        if !ok {
            continue;
        }
        mem.push((n, dec_val(&m.group(1).unwrap())?, dec_val(&m.group(2).unwrap())?, b));
    }
    let mut chains: Vec<Vec<(usize, i64, i64, NId)>> = vec![];
    let mut cur: Vec<(usize, i64, i64, NId)> = vec![];
    for it in mem {
        if !cur.is_empty() {
            let (_, a, c, b0) = *cur.last().unwrap();
            let mut ok = (it.1 == a && it.2 == c + 1) || (it.1 == a + 1 && it.2 == 1);
            if ok && dot && cx.hc.on("nnbreak")? {
                let last_n = cur.last().unwrap().0;
                for q in (last_n + 1)..it.0 {
                    let x = paras[q];
                    let tt = nsp(txo(&cx.ir, x)?);
                    if rmatch(hrx(rxi), &tt)?.is_some() && !cx.ir.gtruthy(x, IN_CELL) {
                        ok = false;
                        break;
                    }
                }
            }
            ok = ok && cont_truthy(it.3) == cont_truthy(b0) && cx.ir.gtruthy(it.3, IN_CELL) == cx.ir.gtruthy(b0, IN_CELL) && nn_face(&cx.ir, it.3, b0)?;
            if ok {
                cur.push(it);
                continue;
            }
            chains.push(std::mem::take(&mut cur));
        }
        cur = vec![it];
    }
    chains.push(cur);
    let rule_dot = dot;
    for ch in chains {
        let nh = ch.iter().filter(|it| is_head(&cx.ir, it.3)).count();
        if ch.len() < 3 && !(ch.len() >= 2 && nh >= 1) {
            continue;
        }
        let first = ch[0].0;
        let mut par = 0i64;
        let mut parb: Option<NId> = None;
        for q in (0..first).rev() {
            if is_head(&cx.ir, paras[q]) {
                let mut inch = false;
                for it in &ch {
                    if cx.ir.eq(&Val::Node(paras[q]), &Val::Node(it.3)) {
                        inch = true;
                        break;
                    }
                }
                if !inch {
                    par = lvl(&cx.ir, paras[q])?;
                    parb = Some(paras[q]);
                    break;
                }
            }
        }
        let lv = (par + 1).min(lim());
        let nnpar = cx.hc.on("nnpar")?;
        if rule_dot {
            let mut skip = false;
            for it in &ch {
                if cx.ir.gtruthy(it.3, OUTLINE) && is_head(&cx.ir, it.3) && lvl(&cx.ir, it.3)? != lv {
                    skip = true;
                    break;
                }
            }
            if skip {
                continue;
            }
        }
        for i in 0..ch.len() {
            let b = ch[i].3;
            let old = if is_head(&cx.ir, b) { lvl(&cx.ir, b)? } else { 0 };
            let end = if i + 1 < ch.len() { ch[i + 1].0 } else { paras.len() };
            let mut subv: Vec<NId> = vec![];
            for q in (ch[i].0 + 1)..end {
                let c = paras[q];
                if is_head(&cx.ir, c) {
                    let cl = lvl(&cx.ir, c)?;
                    if cl < old.max(lv) && !(old == 0 && cl < lv) {
                        break;
                    }
                    if old == 0 && par != 0 && cl <= par && nnpar {
                        break;
                    }
                    if let Some(pb) = parb {
                        if cx.hc.on("nnseries")? && cx.hc.fmt_in(&["docx", "doc", "rtf", "odt", "hwp", "hwpx"]) && cl == par {
                            let kc = nk_of(&cx.ir, c, false)?.0;
                            if kc.is_some() && kc == nk_of(&cx.ir, pb, false)?.0 && nn_face(&cx.ir, c, pb)? {
                                break;
                            }
                        }
                    }
                    if cx.hc.on("nnpeer")? {
                        if let Some(pb) = parb {
                            if peer_of(&cx.ir, pb, c)? {
                                break;
                            }
                        }
                    }
                    subv.push(c);
                }
            }
            let nt = nsp(cx.ir.req_str(b, TEXT)?);
            cx.ir.set(b, TEXT, vstr(&nt));
            cx.ir.pop(b, LIST);
            set_(cx, b, lv)?;
            if !subv.is_empty() {
                let mut mn = i64::MAX;
                for c in &subv {
                    mn = mn.min(lvl(&cx.ir, *c)?);
                }
                let delta = lv + 1 - mn;
                if delta > 0 {
                    for c in &subv {
                        let nl = (lvl(&cx.ir, *c)? + delta).min(lim());
                        set_(cx, *c, nl)?;
                    }
                }
            }
        }
    }
    Ok(())
}

pub fn rule_sib(cx: &mut Cx, heads: &[NId], rule: &str) -> R<()> {
    let n = heads.len();
    let mut i = 0usize;
    while i < n {
        let (k, nums) = nk_of(&cx.ir, heads[i], false)?;
        if k.is_none() {
            i += 1;
            continue;
        }
        let mut chain = vec![i];
        let mut j = i + 1;
        let mut last = nums;
        while j < n {
            let (k2, n2) = nk_of(&cx.ir, heads[j], false)?;
            if k2 == k && !n2.is_empty() && !last.is_empty() && n2[n2.len() - 1] == last[last.len() - 1] + 1 && n2[..n2.len() - 1] == last[..last.len() - 1] {
                chain.push(j);
                last = n2;
                j += 1;
                continue;
            }
            let mut mn = i64::MAX;
            for c in &chain {
                mn = mn.min(lvl(&cx.ir, heads[*c])?);
            }
            if lvl(&cx.ir, heads[j])? > mn {
                j += 1;
                continue;
            }
            break;
        }
        if chain.len() >= 3 {
            let mut lc: Ctr<i64> = Ctr::default();
            for c in &chain {
                lc.add(lvl(&cx.ir, heads[*c])?, 1);
            }
            let mode = lc.most_common1().unwrap().0;
            for &c in &chain {
                let b = heads[c];
                let bl = lvl(&cx.ir, b)?;
                let mut leaf = c + 1 >= n || lvl(&cx.ir, heads[c + 1])? <= bl;
                if !leaf && rule == "s-sibpost" {
                    leaf = chain.contains(&(c + 1)) && lvl(&cx.ir, heads[c + 1])? == mode;
                }
                if leaf && (bl - mode).abs() == 1 {
                    set_(cx, b, mode)?;
                }
            }
        }
        i = if chain.len() > 1 { (i + 1).max(*chain.last().unwrap() + 1) } else { i + 1 };
    }
    Ok(())
}

pub fn rule_lblsib(cx: &mut Cx, heads: &[NId], cfg: Option<NId>) -> R<()> {
    let hs = heads_of(&cx.ir, heads);
    let n = hs.len();
    for i in 0..n {
        let b = hs[i];
        if !rx::is_search(hrx(42), tx(&cx.ir, b)?)? || i + 1 >= n {
            continue;
        }
        if cfg.is_some() && cfg_fmt(&cx.ir, cfg)?.as_deref() == Some("epub") && cx.ir.gtruthy(b, OUTLINE) && cx.hc.on_cfg("epubcolonh")? {
            continue;
        }
        let l = lvl(&cx.ir, b)?;
        let mut j = i + 1;
        while j < n && lvl(&cx.ir, hs[j])? > l {
            j += 1;
        }
        let run: Vec<NId> = hs[i + 1..j].to_vec();
        if !run.is_empty() {
            let mut cnt = 0usize;
            for x in &run {
                if rx::is_match(hrx(43), tx(&cx.ir, *x)?)? {
                    cnt += 1;
                }
            }
            if cnt * 2 >= run.len() {
                continue;
            }
        }
        if !run.is_empty() && cfg.is_some() && cfg_fmt(&cx.ir, cfg)?.as_deref() == Some("odt") && cx.hc.on_cfg("lblface")? {
            let mut mn = i64::MAX;
            for y in &run {
                mn = mn.min(lvl(&cx.ir, *y)?);
            }
            let mut all = true;
            for x in &run {
                if lvl(&cx.ir, *x)? == mn && !face_lighter(&cx.ir, *x, b)? {
                    all = false;
                    break;
                }
            }
            if all {
                continue;
            }
        }
        if !run.is_empty() {
            let mut mn = i64::MAX;
            for x in &run {
                mn = mn.min(lvl(&cx.ir, *x)?);
            }
            if mn > l {
                let d = mn - l;
                for x in &run {
                    let nl = lvl(&cx.ir, *x)? - d;
                    set_(cx, *x, nl)?;
                }
            }
        }
    }
    Ok(())
}

pub fn rule_tiergap(cx: &mut Cx, heads: &[NId], cfg: Option<NId>) -> R<()> {
    if non_flow(&cx.ir, cfg)? || heads.len() < 4 {
        return Ok(());
    }
    if lvl(&cx.ir, heads[0])? != 1 {
        return Ok(());
    }
    let odt_fmt = cfg_fmt(&cx.ir, cfg)?.as_deref() == Some("odt");
    let mut top2 = 2i64;
    if cfg_fmt(&cx.ir, cfg)?.as_deref() == Some("odt") && cx.hc.on_cfg("tgodt")? {
        let ir = &cx.ir;
        let isnone = |b: NId, k: Sym| matches!(ir.get(b, k), None | Some(Val::None));
        let one = Val::Int(1);
        if isnone(heads[0], OUTLINE) && isnone(heads[0], INH_OUTLINE) {
            let mut any = false;
            for b in heads {
                let (o, io) = (ir.get(*b, OUTLINE).cloned().unwrap_or(Val::None), ir.get(*b, INH_OUTLINE).cloned().unwrap_or(Val::None));
                if ir.eq(&o, &one) || ir.eq(&io, &one) {
                    any = true;
                    break;
                }
            }
            if !any {
                top2 = 3;
            }
        }
    }
    let mut lv = vec![];
    for b in heads {
        lv.push(lvl(&cx.ir, *b)?);
    }
    let mut cnt: Ctr<i64> = Ctr::default();
    for &l in &lv {
        if l >= 2 {
            cnt.add(l, 1);
        }
    }
    if cnt.v.is_empty() {
        return Ok(());
    }
    let mx = cnt.v.iter().map(|e| e.1).max().unwrap();
    let m = cnt.v.iter().filter(|e| e.1 == mx).map(|e| e.0).min().unwrap();
    if m < 4 || cnt.get(&m) < 3 {
        return Ok(());
    }
    let f = lv.iter().position(|&l| l >= m).unwrap();
    if lv[f..].iter().any(|&l| l < m) || !lv[..f].iter().any(|&l| 2 <= l && l < m) {
        return Ok(());
    }
    for k in 0..f.saturating_sub(1) {
        if lv[k + 1] < lv[k] {
            return Ok(());
        }
    }
    if heads[..f].iter().any(|&b| cx.ir.gtruthy(b, super::sym::sym("_peerfix"))) && !odt_fmt {
        return Ok(());
    }
    if lv[..f].iter().filter(|&&l| l == m - 1).count() < 2 {
        return Ok(());
    }
    if top2 == 3 && !lv[1..f.max(1)].contains(&2) {
        top2 = 2;
    }
    for &b in &heads[f..] {
        let nl = top2.max(lvl(&cx.ir, b)? - (m - top2));
        set_(cx, b, nl)?;
    }
    Ok(())
}

pub fn rule_bandsib(cx: &mut Cx, heads: &[NId], _cfg: Option<NId>) -> R<()> {
    let mut last_b: Option<NId> = None;
    let mut last_nb: Option<NId> = None;
    for &b in heads {
        if !cx.ir.gtruthy(b, _BANNER) {
            last_nb = Some(b);
            last_b = None;
            continue;
        }
        let l = lvl(&cx.ir, b)?;
        let tgt;
        if let Some(lb) = last_b {
            tgt = lvl(&cx.ir, lb)?;
        } else if match last_nb {
            Some(p) => lvl(&cx.ir, p)? >= 2,
            None => false,
        } {
            let p = last_nb.unwrap();
            let psz = size0(&cx.ir, p)?;
            let bsz = size0(&cx.ir, b)?;
            if nk_of(&cx.ir, b, false)?.0.is_some() {
                tgt = l;
            } else if nk_of(&cx.ir, p, false)?.0.is_some() || (cx.hc.on_cfg("bandroman")? && rx::is_match(hrx(86), tx(&cx.ir, p)?)?) {
                tgt = lvl(&cx.ir, p)? + 1;
            } else if psz > bsz + 0.4 && src_in(&cx.ir, p, &["style", "bold"])? {
                tgt = lvl(&cx.ir, p)?;
            } else {
                tgt = l;
            }
        } else {
            tgt = l;
        }
        if tgt != l && 1 < tgt && tgt <= 6 {
            set_(cx, b, tgt)?;
        }
        last_b = Some(b);
    }
    type FKey = (u64, bool, Option<Rc<str>>);
    let fc = |ir: &Ir, x: NId| -> R<FKey> {
        let s = round1(size0(ir, x)?)?;
        let src = match src_val(ir, x)? {
            Val::None => None,
            Val::Str(s) => Some(s),
            _ => return bail("src type"),
        };
        Ok((s.to_bits(), style_bold(ir, x)?, src))
    };
    let mut lv_by: Vec<(FKey, Vec<i64>)> = vec![];
    for &b in heads {
        if cx.ir.gtruthy(b, _BANNER) {
            let k = fc(&cx.ir, b)?;
            let l = lvl(&cx.ir, b)?;
            match lv_by.iter_mut().find(|e| e.0 == k) {
                Some(e) => {
                    if !e.1.contains(&l) {
                        e.1.push(l)
                    }
                }
                None => lv_by.push((k, vec![l])),
            }
        }
    }
    for &b in heads {
        if !cx.ir.gtruthy(b, _BANNER) {
            let k = fc(&cx.ir, b)?;
            if f64::from_bits(k.0) != 0.0 {
                if let Some(e) = lv_by.iter().find(|e| e.0 == k) {
                    if e.1.len() == 1 {
                        let t = e.1[0];
                        if lvl(&cx.ir, b)? > t && t >= 2 {
                            set_(cx, b, t)?;
                        }
                    }
                }
            }
        }
    }
    Ok(())
}

pub fn rule_optnest(cx: &mut Cx, heads: &[NId]) -> R<()> {
    let n = heads.len();
    let mut i = 1usize;
    while i < n {
        let q = heads[i - 1];
        let l = lvl(&cx.ir, q)?;
        if !(rmatch(hrx(84), txo(&cx.ir, q)?)?.is_some() && lvl(&cx.ir, heads[i])? == l && l < 6) {
            i += 1;
            continue;
        }
        let mut run: Vec<usize> = vec![];
        let mut j = i;
        let mut exp = 'A';
        while j < n {
            let h = heads[j];
            let hl = lvl(&cx.ir, h)?;
            if hl > l {
                j += 1;
                continue;
            }
            let m = if hl == l { rmatch(hrx(85), txo(&cx.ir, h)?)? } else { None };
            match m {
                Some(m) if m.group(1).unwrap() == exp.to_string() => {
                    run.push(j);
                    exp = char::from_u32(exp as u32 + 1).ok_or_else(|| Bail("chr".into()))?;
                    j += 1;
                }
                _ => break,
            }
        }
        if run.len() < 3 || run[0] != i {
            i += 1;
            continue;
        }
        let mut end = j;
        let last = *run.last().unwrap();
        if end < n && lvl(&cx.ir, heads[end])? == l && !rx::is_match(hrx(84), txo(&cx.ir, heads[end])?)? && !rx::is_match(hrx(85), txo(&cx.ir, heads[end])?)? && nn_face(&cx.ir, heads[end], heads[last])? && (end + 1 >= n || lvl(&cx.ir, heads[end + 1])? < l || rx::is_match(hrx(84), txo(&cx.ir, heads[end + 1])?)?) {
            end += 1;
            while end < n && lvl(&cx.ir, heads[end])? > l {
                end += 1;
            }
        }
        for k in i..end {
            let nl = (lvl(&cx.ir, heads[k])? + 1).min(lim());
            set_(cx, heads[k], nl)?;
        }
        i = end;
    }
    Ok(())
}

pub fn rule_capstier(cx: &mut Cx, heads: &[NId], cfg: Option<NId>) -> R<()> {
    if non_flow(&cx.ir, cfg)? || heads.len() < 4 {
        return Ok(());
    }
    let mut groups: Vec<((i64, u64, bool), Vec<usize>)> = vec![];
    for (i, &b) in heads.iter().enumerate() {
        let k = (lvl(&cx.ir, b)?, round1(size0(&cx.ir, b)?)?.to_bits(), style_bold(&cx.ir, b)?);
        match groups.iter_mut().find(|e| e.0 == k) {
            Some(e) => e.1.push(i),
            None => groups.push((k, vec![i])),
        }
    }
    for (fc, idx) in groups {
        if idx.len() < 4 || fc.0 < 1 {
            continue;
        }
        let mut caps: Vec<Option<bool>> = vec![];
        for &i in &idx {
            caps.push(is_caps(tx(&cx.ir, heads[i])?));
        }
        if caps.iter().any(|c| c.is_none()) {
            continue;
        }
        let caps: Vec<bool> = caps.into_iter().map(|c| c.unwrap()).collect();
        if !caps[0] || caps.iter().filter(|c| **c).count() < 2 || caps.iter().filter(|c| !**c).count() < 2 {
            continue;
        }
        let trans = caps.windows(2).filter(|w| w[0] && !w[1]).count();
        if trans < 2 {
            continue;
        }
        let l = fc.0;
        let mut any_ol = false;
        for &i in &idx {
            if cx.ir.gtruthy(heads[i], OUTLINE) {
                any_ol = true;
                break;
            }
        }
        if any_ol {
            continue;
        }
        let mut mv: std::collections::BTreeSet<usize> = Default::default();
        for (&i, &c) in idx.iter().zip(caps.iter()) {
            if c {
                continue;
            }
            mv.insert(i);
            for j in (i + 1)..heads.len() {
                if lvl(&cx.ir, heads[j])? <= l {
                    break;
                }
                mv.insert(j);
            }
        }
        for j in mv {
            let nl = (lvl(&cx.ir, heads[j])? + 1).min(lim());
            set_(cx, heads[j], nl)?;
        }
    }
    Ok(())
}

fn arg(a: &[Val], i: usize) -> R<&Val> {
    a.get(i).ok_or_else(|| Bail("arity".into()))
}
fn astr(a: &[Val], i: usize) -> R<String> {
    match arg(a, i)? {
        Val::Str(s) => Ok(s.to_string()),
        _ => bail("str arg"),
    }
}
fn abool(a: &[Val], i: usize) -> R<bool> {
    match arg(a, i)? {
        Val::Bool(b) => Ok(*b),
        _ => bail("bool arg"),
    }
}
fn aint(a: &[Val], i: usize) -> R<i64> {
    match arg(a, i)? {
        Val::Int(b) => Ok(*b),
        _ => bail("int arg"),
    }
}
fn anode(a: &[Val], i: usize) -> R<NId> {
    node(arg(a, i)?)
}
fn opt_bool(b: Option<bool>) -> Val {
    match b {
        None => Val::None,
        Some(x) => Val::Bool(x),
    }
}

fn f_sibx(cx: &mut Cx, a: &[Val]) -> R<Val> {
    let a = state_arg(cx, a, 2)?;
    let h = nodes_vec(&cx.ir, arg(a, 0)?)?;
    rule_sibx(cx, &h)?;
    Ok(Val::None)
}
fn f_numpeer(cx: &mut Cx, a: &[Val]) -> R<Val> {
    let a = state_arg(cx, a, 2)?;
    let h = nodes_vec(&cx.ir, arg(a, 0)?)?;
    rule_numpeer(cx, &h)?;
    Ok(Val::None)
}
fn f_nnfam(cx: &mut Cx, a: &[Val]) -> R<Val> {
    let a = state_arg(cx, a, 3)?;
    let p = nodes_vec(&cx.ir, arg(a, 0)?)?;
    let dot = match arg(a, 1)? {
        Val::None => false,
        Val::Bool(b) => *b,
        _ => return bail("rx arg"),
    };
    rule_nnfam(cx, &p, dot)?;
    Ok(Val::None)
}
fn f_dotfam(cx: &mut Cx, a: &[Val]) -> R<Val> {
    let a = state_arg(cx, a, 1)?;
    let p = nodes_vec(&cx.ir, arg(a, 0)?)?;
    rule_dotfam(cx, &p)?;
    Ok(Val::None)
}
fn f_sib(cx: &mut Cx, a: &[Val]) -> R<Val> {
    let a = state_arg(cx, a, 2)?;
    let h = nodes_vec(&cx.ir, arg(a, 0)?)?;
    let r = astr(a, 1)?;
    rule_sib(cx, &h, &r)?;
    Ok(Val::None)
}
fn f_lblsib(cx: &mut Cx, a: &[Val]) -> R<Val> {
    let a = state_arg(cx, a, 2)?;
    let h = nodes_vec(&cx.ir, arg(a, 0)?)?;
    let c = cfg_of(arg(a, 1)?)?;
    rule_lblsib(cx, &h, c)?;
    Ok(Val::None)
}
fn f_tiergap(cx: &mut Cx, a: &[Val]) -> R<Val> {
    let a = state_arg(cx, a, 2)?;
    let h = nodes_vec(&cx.ir, arg(a, 0)?)?;
    let c = cfg_of(arg(a, 1)?)?;
    rule_tiergap(cx, &h, c)?;
    Ok(Val::None)
}
fn f_bandsib(cx: &mut Cx, a: &[Val]) -> R<Val> {
    let a = state_arg(cx, a, 2)?;
    let h = nodes_vec(&cx.ir, arg(a, 0)?)?;
    let c = cfg_of(arg(a, 1)?)?;
    rule_bandsib(cx, &h, c)?;
    Ok(Val::None)
}
fn f_optnest(cx: &mut Cx, a: &[Val]) -> R<Val> {
    let a = state_arg(cx, a, 1)?;
    let h = nodes_vec(&cx.ir, arg(a, 0)?)?;
    rule_optnest(cx, &h)?;
    Ok(Val::None)
}
fn f_capstier(cx: &mut Cx, a: &[Val]) -> R<Val> {
    let a = state_arg(cx, a, 2)?;
    let h = nodes_vec(&cx.ir, arg(a, 0)?)?;
    let c = cfg_of(arg(a, 1)?)?;
    rule_capstier(cx, &h, c)?;
    Ok(Val::None)
}
fn f_peer_of(cx: &mut Cx, a: &[Val]) -> R<Val> {
    let a = state_arg(cx, a, 2)?;
    Ok(Val::Bool(peer_of(&cx.ir, anode(a, 0)?, anode(a, 1)?)?))
}
fn f_ser_key(cx: &mut Cx, a: &[Val]) -> R<Val> {
    let a = state_arg(cx, a, 1)?;
    Ok(match ser_key(&cx.ir, anode(a, 0)?)? {
        None => Val::None,
        Some((w, n)) => Val::Tuple(Rc::new(vec![vstr(&w), vint(n)])),
    })
}
fn f_is_caps(cx: &mut Cx, a: &[Val]) -> R<Val> {
    let a = state_arg(cx, a, 1)?;
    Ok(opt_bool(is_caps(&astr(a, 0)?)))
}
fn f_att_any(cx: &mut Cx, a: &[Val]) -> R<Val> {
    let a = state_arg(cx, a, 2)?;
    Ok(Val::Bool(att_any(&astr(a, 0)?, abool(a, 1)?)?))
}
fn f_nn_face(cx: &mut Cx, a: &[Val]) -> R<Val> {
    let a = state_arg(cx, a, 2)?;
    Ok(Val::Bool(nn_face(&cx.ir, anode(a, 0)?, anode(a, 1)?)?))
}
fn f_same_face(cx: &mut Cx, a: &[Val]) -> R<Val> {
    let a = state_arg(cx, a, 2)?;
    Ok(Val::Bool(same_face(&cx.ir, anode(a, 0)?, anode(a, 1)?)?))
}
fn f_face_eq(cx: &mut Cx, a: &[Val]) -> R<Val> {
    let a = state_arg(cx, a, 2)?;
    Ok(Val::Bool(face_eq(&cx.ir, anode(a, 0)?, anode(a, 1)?)?))
}
fn f_face_lighter(cx: &mut Cx, a: &[Val]) -> R<Val> {
    let a = state_arg(cx, a, 2)?;
    Ok(Val::Bool(face_lighter(&cx.ir, anode(a, 0)?, anode(a, 1)?)?))
}
fn f_title_line(cx: &mut Cx, a: &[Val]) -> R<Val> {
    let a = state_arg(cx, a, 3)?;
    let ml = aint(a, 1)?;
    if ml < 0 {
        return bail("maxlen");
    }
    Ok(Val::Bool(title_line(&cx.ir, anode(a, 0)?, ml as usize, abool(a, 2)?)?))
}
fn f_boldline(cx: &mut Cx, a: &[Val]) -> R<Val> {
    let a = state_arg(cx, a, 2)?;
    let ml = aint(a, 1)?;
    if ml < 0 {
        return bail("maxlen");
    }
    bold_line(&cx.ir, anode(a, 0)?, ml as usize)
}
fn f_parallel_part(cx: &mut Cx, a: &[Val]) -> R<Val> {
    let a = state_arg(cx, a, 2)?;
    let top = nodes_vec(&cx.ir, arg(a, 1)?)?;
    Ok(Val::Bool(parallel_part(&cx.ir, anode(a, 0)?, &top)?))
}
fn f_dl_inlist(cx: &mut Cx, a: &[Val]) -> R<Val> {
    let a = state_arg(cx, a, 3)?;
    let p = nodes_vec(&cx.ir, arg(a, 0)?)?;
    let n = aint(a, 1)?;
    if n < 0 || n as usize > p.len() {
        return bail("n");
    }
    Ok(Val::Bool(dl_inlist(cx, &p, n as usize, anode(a, 2)?)?))
}

pub const FNS: &[(&str, F)] = &[
    ("rule_sibx", f_sibx),
    ("rule_numpeer", f_numpeer),
    ("rule_nnfam", f_nnfam),
    ("rule_dotfam", f_dotfam),
    ("rule_sib", f_sib),
    ("rule_lblsib", f_lblsib),
    ("rule_tiergap", f_tiergap),
    ("rule_bandsib", f_bandsib),
    ("rule_optnest", f_optnest),
    ("rule_capstier", f_capstier),
    ("_peer_of", f_peer_of),
    ("_ser_key", f_ser_key),
    ("_is_caps", f_is_caps),
    ("_att_any", f_att_any),
    ("_nn_face", f_nn_face),
    ("_same_face", f_same_face),
    ("_face_eq", f_face_eq),
    ("_face_lighter", f_face_lighter),
    ("_title_line", f_title_line),
    ("_boldline", f_boldline),
    ("_parallel_part", f_parallel_part),
    ("_dl_inlist", f_dl_inlist),
];
pub use super::fam_f5b_b::FNS_B;
#[allow(dead_code)]
fn _unused(_: &Val) {
    let _ = (body_style as usize, srx as usize, &cont_get as *const _);
}

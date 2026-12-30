// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use super::api::*;
use super::ir::*;
use super::rx::{self, Rx, M};
use super::rxdata::headtree as H;
use super::sym::*;
use crate::structure::re::{Mode, Regex};
use crate::util::{is_space, strip, Bail, R};
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

#[derive(Default)]
pub struct HtState {
    pub container: HashMap<NId, i64>,
    pub seq: Vec<NId>,
    pub seqpos: HashMap<NId, usize>,
    pub att_bare: bool,
    pub puanum: bool,
    pub hwpfam: bool,
    pub run_ctr: i64,
}
thread_local! {
    pub static HT: RefCell<HtState> = RefCell::new(HtState::default());
}
pub fn container_get(b: NId) -> Option<i64> {
    HT.with(|h| h.borrow().container.get(&b).copied())
}
pub fn container_truthy(b: NId) -> bool {
    container_get(b).map(|x| x != 0).unwrap_or(false)
}
pub fn att_bare() -> bool {
    HT.with(|h| h.borrow().att_bare)
}

pub fn hx(i: usize) -> Rx {
    Rx(H::PATS, i)
}
pub fn sx(i: usize) -> Rx {
    Rx(super::rxdata::structure::PATS, i)
}
pub const EXTRA: &[(&str, u32)] = &[
    ("^제\\s*(\\d+)\\s*편", 32),
    ("^제\\s*(\\d+)\\s*장", 32),
    ("^제\\s*(\\d+)\\s*절", 32),
    ("^제\\s*(\\d+)\\s*관", 32),
    ("^제\\s*(\\d+)\\s*조", 32),
    ("^(\\d+)\\.(\\d+)\\.(\\d+)\\.?\\s", 32),
    ("^(\\d+)\\.(\\d+)\\.?\\s", 32),
    ("^(\\d+)\\.\\s", 32),
    ("^\\((\\d+)\\)", 32),
    ("^(\\d+)\\)\\s", 32),
    ("^([가-하])\\.\\s", 32),
    ("^\\(([가-하])\\)", 32),
    ("^([A-Z])\\.\\s", 32),
    ("^([ⅠⅡⅢⅣⅤⅥⅦⅧⅨⅩ]+|[IVX]+)\\s*\\.", 32),
    ("^([①-⑳])", 32),
    ("^(?:부표|별표|별첨|부록|Appendix|Annex)\\s*(\\d+)", 32),
    ("^([가-하])\\)\\s", 32),
    ("^([\\u2474-\\u2487])", 32),
    ("^([\\u326e-\\u327b])", 32),
    ("^\\s*([<＜〈《≪].*[>＞〉》≫]|\\[[^\\[\\]]*\\]|【[^【】]*】)\\s*$", 32),
    ("^\\s*[<＜〈《≪].*[>＞〉》≫]\\s*$", 32),
    ("[0-9A-Za-z가-힣(]", 32),
    ("(다|함|음|임|됨|있음|없음)[\\.\\)]?$", 32),
    ("(?i)\\s*([^\\W\\d_]{3,12})\\.?\\s+(?:\\d+|[IVXLC]+|[A-Z])\\b", 32),
];
pub fn ex(i: usize) -> Rx {
    Rx(EXTRA, i)
}
pub const FAM_KEYS: [&str; 19] = [
    "제N편", "제N장", "제N절", "제N관", "제N조", "N.N.N", "N.N", "N.", "(N)", "N)", "가.", "(가)", "A.", "R.", "①", "부표N", "가)", "⑴", "㉮",
];

thread_local! {
    static CACHE: RefCell<super::rx::FxMap<(usize, usize), Rc<Regex>>> = RefCell::new(Default::default());
}
fn get(r: Rx) -> R<Rc<Regex>> {
    let key = (r.0.as_ptr() as usize, r.1);
    CACHE.with(|c| {
        if let Some(x) = c.borrow().get(&key) {
            return Ok(x.clone());
        }
        let (pat, fl) = r.0[r.1];
        let re = Rc::new(Regex::compile(pat, fl & !32).map_err(|e| Bail(format!("re.compile {}", e)))?);
        c.borrow_mut().insert(key, re.clone());
        Ok(re)
    })
}
pub fn match_(r: Rx, s: &str) -> R<Option<M>> {
    let re = get(r)?;
    if re.misses_start(s, &Mode::Match) { return Ok(None); }
    let chars = super::rx::to_chars(s);
    match re.exec(&chars, 0, Mode::Match, false).map_err(|_| Bail("regex step limit".into()))? {
        Some(caps) => Ok(Some(M { chars, caps })),
        None => Ok(None),
    }
}
pub fn sub_all(r: Rx, s: &str, repl: &str) -> R<String> {
    if let Some(out) = super::rx::keep_word_chars(r, s, repl) { return Ok(out); }
    let re = get(r)?;
    let chars = super::rx::to_chars(s);
    let (mut pos, mut ma, mut last) = (0usize, false, 0usize);
    let mut out = String::new();
    while pos <= chars.len() {
        match re.exec(&chars, pos, Mode::Search, ma).map_err(|_| Bail("regex step limit".into()))? {
            Some(c) => {
                let (a, b) = (c[0] as usize, c[1] as usize);
                out.extend(chars[last..a].iter());
                out.push_str(repl);
                last = b;
                ma = b == a;
                pos = b;
            }
            None => break,
        }
    }
    out.extend(chars[last..].iter());
    Ok(out)
}
pub fn split1_head(r: Rx, s: &str) -> R<String> {
    match rx::search(r, s)? {
        Some(m) => Ok(m.chars[..m.start(0) as usize].iter().collect()),
        None => Ok(s.to_string()),
    }
}
pub fn drop_ws(s: &str) -> String {
    s.chars().filter(|c| !is_space(*c)).collect()
}

pub fn k_parenp() -> Sym {
    _PARENP
}
pub fn text_or(ir: &Ir, b: NId) -> R<Rc<str>> {
    match ir.get(b, TEXT) {
        None | Some(Val::None) => Ok(Rc::from("")),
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
pub fn text_get(ir: &Ir, b: NId) -> R<Rc<str>> {
    match ir.get(b, TEXT) {
        None => Ok(Rc::from("")),
        Some(Val::Str(s)) => Ok(s.clone()),
        _ => bail("text_get type"),
    }
}
pub fn trim(s: &str) -> &str {
    strip(s)
}
pub fn is_head(ir: &Ir, b: NId) -> bool {
    matches!(ir.get(b, ROLE), Some(Val::Str(s)) if &**s == "heading") && ir.gtruthy(b, LEVEL)
}
pub fn lvl(ir: &Ir, b: NId) -> R<i64> {
    ir.req_int(b, LEVEL)
}
pub fn role_eq(ir: &Ir, b: NId, s: &str) -> bool {
    match ir.get(b, ROLE) {
        None => s == "paragraph",
        Some(Val::Str(x)) => &**x == s,
        _ => false,
    }
}
pub fn tstr(ir: &Ir, b: NId) -> R<Rc<str>> {
    match ir.get(b, T) {
        Some(Val::Str(s)) => Ok(s.clone()),
        Some(_) => bail("t not a str"),
        None => bail("KeyError t"),
    }
}
pub fn t_is(ir: &Ir, b: NId, s: &str) -> R<bool> {
    Ok(&*tstr(ir, b)? == s)
}
pub fn left(ir: &Ir, b: NId) -> R<f64> {
    let p = match ir.get(b, PINFO) {
        None | Some(Val::None) => return Ok(0.0),
        Some(Val::Node(p)) => *p,
        Some(v) => {
            if ir.truthy(v) {
                return bail("pinfo type");
            }
            return Ok(0.0);
        }
    };
    match ir.get(p, LEFT) {
        None | Some(Val::None) => Ok(0.0),
        Some(Val::Int(i)) => Ok(*i as f64),
        Some(Val::Float(f)) if !f.is_nan() => Ok(*f),
        Some(Val::Bool(false)) => Ok(0.0),
        _ => bail("left type"),
    }
}
pub fn src_of(ir: &Ir, b: NId) -> R<Option<Rc<str>>> {
    let h = match ir.get(b, HINFO) {
        None | Some(Val::None) => return Ok(None),
        Some(Val::Node(h)) => *h,
        Some(v) => {
            if ir.truthy(v) {
                return bail("hinfo type");
            }
            return Ok(None);
        }
    };
    match ir.get(h, SRC) {
        None | Some(Val::None) => Ok(None),
        Some(Val::Str(s)) => Ok(Some(s.clone())),
        _ => bail("src type"),
    }
}
pub fn style_size(ir: &Ir, b: NId) -> R<Option<f64>> {
    let st = match ir.get(b, STYLE) {
        None | Some(Val::None) => return Ok(None),
        Some(Val::Node(s)) => *s,
        Some(v) => {
            if ir.truthy(v) {
                return bail("style type");
            }
            return Ok(None);
        }
    };
    match ir.get(st, SIZE) {
        None | Some(Val::None) => Ok(None),
        Some(Val::Int(i)) => Ok(Some(*i as f64)),
        Some(Val::Float(f)) if !f.is_nan() => Ok(Some(*f)),
        Some(Val::Bool(false)) => Ok(None),
        _ => bail("size type"),
    }
}

pub fn hinfo_default(ir: &mut Ir, b: NId, src: &str) {
    if !ir.has(b, HINFO) {
        let n = ir.new_node(vec![(SRC, vstr(src)), (FAM, Val::None)]);
        ir.set(b, HINFO, Val::Node(n));
    }
}
pub fn new_list_dict(ir: &mut Ir, lv: i64, explicit: bool) -> NId {
    let mut it = vec![(LEVEL, Val::Int(lv)), (ORDERED, Val::Bool(false)), (MARKER, vstr(""))];
    if explicit {
        it.push((EXPLICIT, Val::Bool(true)));
    }
    ir.new_node(it)
}
pub fn make_heading(ir: &mut Ir, b: NId, lv: i64) {
    ir.set(b, ROLE, vstr("heading"));
    ir.set(b, LEVEL, Val::Int(lv));
}
pub fn make_para(ir: &mut Ir, b: NId) {
    ir.set(b, ROLE, vstr("paragraph"));
    ir.pop(b, LEVEL);
}
pub fn index_eq(ir: &Ir, xs: &[NId], x: NId) -> Option<usize> {
    xs.iter().position(|y| *y == x || ir.eq(&Val::Node(*y), &Val::Node(x)))
}

pub fn set_lv(cx: &mut Cx, b: NId, lv: i64) -> R<()> {
    let ir = &mut cx.ir;
    if lv != 0 && ir.gtruthy(b, _PARENP) {
        return Ok(());
    }
    let before = if is_head(ir, b) { lvl(ir, b)? } else { 0 };
    if lv == before {
        return Ok(());
    }
    if lv != 0 {
        make_heading(ir, b, lv);
    } else {
        make_para(ir, b);
    }
    Ok(())
}
pub fn heads_of(ir: &Ir, paras: &[NId]) -> Vec<NId> {
    paras.iter().copied().filter(|b| is_head(ir, *b)).collect()
}

fn kids_of(ir: &Ir, b: NId) -> R<Vec<Val>> {
    match ir.get(b, KIDS) {
        None => Ok(vec![]),
        Some(Val::List(l)) => Ok(ir.list(*l).clone()),
        _ => bail("kids type"),
    }
}
fn flat_rec(ir: &Ir, blocks: &[Val], out: &mut Vec<NId>, boxid: i64, cont: &mut HashMap<NId, i64>) -> R<()> {
    for v in blocks {
        let b = node(v)?;
        let t = tstr(ir, b)?;
        if &*t == "box" {
            let kids = kids_of(ir, b)?;
            flat_rec(ir, &kids, out, b as i64 + 1, cont)?;
        } else if &*t == "p" {
            cont.insert(b, boxid);
            out.push(b);
        }
    }
    Ok(())
}
pub fn flat(cx: &Cx, blocks: LId) -> R<Vec<NId>> {
    let bl = cx.ir.list(blocks).clone();
    let mut out = vec![];
    let mut cont = HashMap::new();
    flat_rec(&cx.ir, &bl, &mut out, 0, &mut cont)?;
    HT.with(|h| h.borrow_mut().container = cont);
    Ok(out)
}
fn seqflat_rec(ir: &Ir, blocks: &[Val], seq: &mut Vec<NId>, pos: &mut HashMap<NId, usize>) -> R<()> {
    for v in blocks {
        let b = node(v)?;
        if t_is(ir, b, "box")? {
            let kids = kids_of(ir, b)?;
            seqflat_rec(ir, &kids, seq, pos)?;
        } else {
            pos.insert(b, seq.len());
            seq.push(b);
        }
    }
    Ok(())
}
pub fn seqflat(cx: &Cx, blocks: LId) -> R<()> {
    let bl = cx.ir.list(blocks).clone();
    let (mut seq, mut pos) = HT.with(|h| {
        let mut h = h.borrow_mut();
        (std::mem::take(&mut h.seq), std::mem::take(&mut h.seqpos))
    });
    let r = seqflat_rec(&cx.ir, &bl, &mut seq, &mut pos);
    HT.with(|h| {
        let mut h = h.borrow_mut();
        h.seq = seq;
        h.seqpos = pos;
    });
    r
}
pub fn all_blocks(ir: &Ir, blocks: &[Val], out: &mut Vec<NId>) -> R<()> {
    for v in blocks {
        let b = node(v)?;
        if t_is(ir, b, "box")? {
            let kids = kids_of(ir, b)?;
            all_blocks(ir, &kids, out)?;
        } else {
            out.push(b);
        }
    }
    Ok(())
}

fn roman_val(g: &str) -> Option<i64> {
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
const HANGUL: &str = "가나다라마바사아자차카타파하";
pub fn num_key(text: &str, pua: bool) -> R<Option<(&'static str, Vec<i64>)>> {
    let s: String = text.split(is_space).filter(|x| !x.is_empty()).collect::<Vec<_>>().join(" ");
    let (puanum, hwpfam) = HT.with(|h| {
        let h = h.borrow();
        (h.puanum, h.hwpfam)
    });
    if pua && puanum {
        if let Some(c) = s.chars().next() {
            if ('\u{F02B1}'..='\u{F02BF}').contains(&c) {
                return Ok(Some(("①", vec![c as i64 - 0xF02B0])));
            }
        }
    }
    let n = if hwpfam { 19 } else { 16 };
    for k in 0..n {
        let m = match match_(ex(k), &s)? {
            Some(m) => m,
            None => continue,
        };
        let mut nums = vec![];
        let ng = ng_of(k);
        for gi in 1..=ng {
            let g = match m.group(gi) {
                Some(g) => g,
                None => continue,
            };
            let cs: Vec<char> = g.chars().collect();
            let c0 = cs.first().copied();
            if cs.len() == 1 && ('\u{2474}'..='\u{2487}').contains(&cs[0]) {
                nums.push(cs[0] as i64 - 0x2474 + 1);
            } else if cs.len() == 1 && ('\u{326e}'..='\u{327b}').contains(&cs[0]) {
                nums.push(cs[0] as i64 - 0x326e + 1);
            } else if cs.len() == 1 && ('①'..='⑳').contains(&cs[0]) {
                nums.push(cs[0] as i64 - '①' as i64 + 1);
            } else if !cs.is_empty() && cs.iter().all(|c| crate::infer::decimal(*c).is_some()) {
                let mut v: i64 = 0;
                for c in &cs {
                    v = v.checked_mul(10).and_then(|x| x.checked_add(crate::infer::decimal(*c).unwrap() as i64)).ok_or_else(|| Bail("num_key big int".into()))?;
                }
                nums.push(v);
            } else if let Some(r) = roman_val(&g) {
                nums.push(r);
            } else if cs.len() == 1 && HANGUL.contains(c0.unwrap()) {
                nums.push(HANGUL.chars().position(|c| c == cs[0]).unwrap() as i64 + 1);
            } else if cs.len() == 1 && crate::infer::is_alpha(cs[0]) {
                if !cs[0].is_ascii() {
                    return bail("num_key non-ascii alpha");
                }
                nums.push(cs[0].to_ascii_uppercase() as i64 - 64);
            }
        }
        return Ok(Some((FAM_KEYS[k], nums)));
    }
    Ok(None)
}
fn ng_of(k: usize) -> usize {
    match k {
        5 => 3,
        6 => 2,
        _ => 1,
    }
}

pub fn circ_class(c: char) -> bool {
    let u = c as u32;
    (0x2460..=0x2473).contains(&u) || (0x2776..=0x2793).contains(&u) || (0x24eb..=0x24f4).contains(&u) || (0xf02b1..=0xf02c4).contains(&u)
}
pub fn circ_any(t: &str) -> Option<(char, usize)> {
    let mut it = t.char_indices().skip_while(|(_, c)| is_space(*c));
    let (i, c) = it.next()?;
    if circ_class(c) {
        Some((c, i + c.len_utf8()))
    } else {
        None
    }
}
pub fn circ_h(t: &str) -> bool {
    match t.chars().next() {
        Some(c) => {
            let u = c as u32;
            (0x2460..=0x2473).contains(&u) || (0x2776..=0x2793).contains(&u) || (0x24eb..=0x24f4).contains(&u) || (0xf0000..=0xffffd).contains(&u) || (0xe000..=0xf8ff).contains(&u)
        }
        None => false,
    }
}
pub fn circ_multi_n(t: &str) -> usize {
    t.chars().filter(|c| circ_class(*c)).count()
}
pub fn circ_multi_chars(t: &str) -> Vec<char> {
    t.chars().filter(|c| circ_class(*c)).collect()
}
pub fn circ_fam_c(c: char) -> i64 {
    let u = c as u32;
    if (0x2460..=0x2473).contains(&u) {
        1
    } else if (0x2776..=0x277f).contains(&u) || (0x24eb..=0x24f4).contains(&u) {
        2
    } else if (0x2780..=0x2789).contains(&u) {
        3
    } else if (0x278a..=0x2793).contains(&u) {
        4
    } else {
        5
    }
}
pub fn circ_fam(t: &str) -> Option<i64> {
    circ_any(t).map(|(c, _)| circ_fam_c(c))
}
pub fn circ_num_c(c: char) -> Option<i64> {
    let u = c as u32 as i64;
    for (lo, hi, base) in [(0x2460i64, 0x2473i64, 1i64), (0x2776, 0x277f, 1), (0x24eb, 0x24f4, 11), (0x2780, 0x2789, 1), (0x278a, 0x2793, 1), (0xf02b1, 0xf02c4, 1)] {
        if lo <= u && u <= hi {
            return Some(u - lo + base);
        }
    }
    None
}
pub fn circ_num(t: &str) -> Option<i64> {
    circ_any(t).and_then(|(c, _)| circ_num_c(c))
}
pub fn circ_body(t: &str) -> &str {
    match circ_any(t) {
        Some((_, e)) => strip(&t[e..]),
        None => strip(t),
    }
}
pub fn circ_field(t: &str) -> R<bool> {
    let body = circ_body(t);
    Ok(rx::is_match(hx(57), body)? || rx::is_match(hx(58), body)?)
}
pub fn circ_sentform(cx: &mut Cx, t: &str) -> R<bool> {
    let c2 = cx.hc.on("circsent2")?;
    let mut body: String = circ_body(t).to_string();
    if c2 {
        body = strip(&split1_head(hx(59), &body)?).to_string();
    }
    let flat0 = if c2 { Some(drop_ws(&body)) } else { None };
    if clen(&drop_ws(&body)) >= 40 {
        body = sub_all(hx(61), &body, "")?;
    }
    let mut flat = match circ_any(t) {
        Some((_, e)) => drop_ws(&t[e..]),
        None => drop_ws(t),
    };
    if c2 {
        flat = flat0.unwrap();
    }
    let br = body.trim_end_matches(is_space);
    let ending = if c2 { rx::is_search(hx(65), br)? } else { rx::is_search(ex(22), br)? };
    if ending {
        return Ok(true);
    }
    if clen(&flat) >= 40 {
        return Ok(true);
    }
    if c2 {
        body = sub_all(hx(62), &body, "")?;
        if clen(&drop_ws(&body)) < 25 {
            return Ok(false);
        }
    }
    rx::is_search(hx(63), &body)
}
pub fn circ_sentstrong(t: &str) -> R<bool> {
    let body = circ_body(t);
    let body = strip(&split1_head(hx(59), body)?).to_string();
    rx::is_search(hx(65), body.trim_end_matches(is_space))
}

pub fn py_lower(s: &str) -> R<String> {
    if s.is_ascii() {
        return Ok(s.to_ascii_lowercase());
    }
    let mut sigma = false;
    for c in s.chars() {
        if c == '\u{3a3}' {
            sigma = true;
            continue;
        }
        let mut l = c.to_lowercase();
        if !(l.next() == Some(c) && l.next().is_none()) {
            return bail("lower: non-ascii cased char");
        }
    }
    if sigma {
        return Ok(crate::structure::pylower::lower_full(s));
    }
    Ok(s.to_string())
}
pub fn cfg_truthy(ir: &Ir, cfg: Option<NId>, k: Sym) -> bool {
    match cfg {
        Some(c) => ir.gtruthy(c, k),
        None => false,
    }
}
pub fn parallel_part(ir: &Ir, t: NId, top: &[NId]) -> R<bool> {
    let pw = match match_(ex(23), &text_get(ir, t)?)? {
        Some(m) => m,
        None => return Ok(false),
    };
    let g = py_lower(&pw.group(1).unwrap_or_default())?;
    for x in top {
        if let Some(m) = match_(ex(23), &text_get(ir, *x)?)? {
            if py_lower(&m.group(1).unwrap_or_default())? == g {
                return Ok(true);
            }
        }
    }
    Ok(false)
}

thread_local!(static LIM: std::cell::Cell<i64> = const { std::cell::Cell::new(6) });
pub fn lim() -> i64 {
    LIM.with(|c| c.get())
}
pub fn set_lim(v: i64) {
    LIM.with(|c| c.set(v));
}

// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use super::api::*;
use super::catpsc::is_psc;
use super::ir::*;
use super::rx::{self, Rx, M};
use super::rxdata::dxrecall as D;
use super::rxdata::ladder as L;
use super::sym::*;
use super::F;
use crate::structure::re::{Mode, Regex};
use crate::util::{is_space, py_int, strip, Bail, R};
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

fn arg<'a>(a: &'a [Val], i: usize) -> R<&'a Val> {
    a.get(i).ok_or_else(|| Bail("missing arg".into()))
}
thread_local! {
    static CACHE: RefCell<super::rx::FxMap<(usize, usize), Rc<Regex>>> = RefCell::new(Default::default());
}
fn get_re(r: Rx) -> R<Rc<Regex>> {
    let key = (r.0.as_ptr() as usize, r.1);
    CACHE.with(|c| {
        if let Some(x) = c.borrow().get(&key) {
            return Ok(x.clone());
        }
        let (pat, fl) = r.0[r.1];
        let re = Regex::compile(pat, fl & !32).map_err(|e| Bail(format!("re.compile {}", e)))?;
        let re = Rc::new(re);
        c.borrow_mut().insert(key, re.clone());
        Ok(re)
    })
}
pub(super) fn rmatch(r: Rx, chars: Vec<char>) -> R<Option<M>> {
    let re = get_re(r)?;
    match re.exec(&chars, 0, Mode::Match, false).map_err(|_| Bail("regex step limit".into()))? {
        Some(caps) => Ok(Some(M { chars, caps })),
        None => Ok(None),
    }
}
fn lx(i: usize) -> Rx {
    Rx(L::PATS, i)
}
fn dx(i: usize) -> Rx {
    Rx(D::PATS, i)
}
pub(super) fn is_alpha(c: char) -> bool {
    crate::infer::is_alpha(c)
}
pub(super) fn isdigit_c(c: char) -> bool {
    if c.is_ascii() {
        c.is_ascii_digit()
    } else {
        crate::unitab::is_digit_char(c)
    }
}
pub(super) fn isalnum_c(c: char) -> bool {
    crate::unitab2::isalnum(c)
}
pub(super) fn islower_c(c: char) -> bool {
    let mut b = [0u8; 4];
    crate::structure::rtm::s_islower(c.encode_utf8(&mut b))
}
pub(super) fn ws_words(s: &str) -> Vec<&str> {
    s.split(is_space).filter(|x| !x.is_empty()).collect()
}
pub(super) fn norm_ws(s: &str) -> String {
    ws_words(s).join(" ")
}
pub(super) fn pyint(s: &str) -> R<i64> {
    match py_int(s)? {
        Some(v) => Ok(v),
        None => bail("int()"),
    }
}
pub(super) fn str_or_empty<'a>(ir: &'a Ir, v: Option<&'a Val>) -> R<&'a str> {
    match v {
        None | Some(Val::None) => Ok(""),
        Some(Val::Str(s)) => Ok(s),
        _ => bail("text type"),
    }
}
pub(super) fn text_of(ir: &Ir, n: NId) -> R<&str> {
    str_or_empty(ir, ir.get(n, TEXT))
}
pub(super) fn is_t(ir: &Ir, n: NId, s: &str) -> bool {
    matches!(ir.get(n, T), Some(Val::Str(x)) if &**x == s)
}
pub(super) fn val_is_str(v: Option<&Val>, s: &str) -> bool {
    matches!(v, Some(Val::Str(x)) if &**x == s)
}
pub(super) fn dict_or_none(ir: &Ir, n: NId, k: Sym) -> R<Option<NId>> {
    match ir.get(n, k) {
        None | Some(Val::None) => Ok(None),
        Some(Val::Node(x)) => Ok(if ir.len(*x) == 0 { None } else { Some(*x) }),
        Some(v) => {
            if ir.truthy(v) {
                bail("dict expected")
            } else {
                Ok(None)
            }
        }
    }
}
pub(super) fn node_get<'a>(ir: &'a Ir, n: Option<NId>, k: Sym) -> Option<&'a Val> {
    n.and_then(|x| ir.get(x, k))
}
pub(super) fn align_center(ir: &Ir, b: NId) -> R<bool> {
    let p = dict_or_none(ir, b, PINFO)?;
    Ok(val_is_str(node_get(ir, p, ALIGN), "CENTER"))
}
pub(super) fn ord(c: char) -> i64 {
    c as u32 as i64
}

const VARIANTS: &[(&str, &str)] = &[
    ("o", "○◦ㅇ°⚬❍"),
    ("dash", "-–—ㅡ―‒−"),
    ("dot", "·∙•‧⋅●・"),
    ("note", "※＊*"),
    ("tri", "▶►▸▷▹➤➢"),
    ("box", "□■◻◼▢▪▫☐❏❑"),
    ("diamond", "◇◆◈❖"),
    ("check", "✓✔☑√"),
    ("arrow", "→⇒⇨➔➜➙➛➝➞☞↳"),
    ("star", "★☆✱"),
    ("tri_up", "△▲"),
    ("circle2", "◎◉"),
];
fn variant(c: char) -> Option<&'static str> {
    let mut r = None;
    for (cls, chars) in VARIANTS {
        if chars.contains(c) {
            r = Some(*cls);
        }
    }
    r
}
const PROSE_PUNCT: &str = "([{<«‹「『【〔〈《“‘\"'.,:;!?…~/%&@#$^_=|\\`";
const HANGUL_SEQ: &str = "가나다라마바사아자차카타파하";
const JAMO_SEQ: &str = "ㄱㄴㄷㄹㅁㅂㅅㅇㅈㅊㅋㅌㅍㅎ";
const SELF_ENUM: &[(&str, &str)] = &[
    ("circ_num", "①②③④⑤⑥⑦⑧⑨⑩⑪⑫⑬⑭⑮⑯⑰⑱⑲⑳㉑㉒㉓㉔㉕㉖㉗㉘㉙㉚㉛㉜㉝㉞㉟"),
    ("circ_neg", "❶❷❸❹❺❻❼❽❾❿"),
    ("circ_sans", "➀➁➂➃➄➅➆➇➈➉"),
    ("circ_sans_neg", "➊➋➌➍➎➏➐➑➒➓"),
    ("circ_jamo", "㉠㉡㉢㉣㉤㉥㉦㉧㉨㉩㉪㉫㉬㉭"),
    ("circ_hangul", "㉮㉯㉰㉱㉲㉳㉴㉵㉶㉷㉸㉹㉺㉻"),
    ("paren_num", "⑴⑵⑶⑷⑸⑹⑺⑻⑼⑽⑾⑿⒀⒁⒂⒃⒄⒅⒆⒇"),
    ("paren_lat", "⒜⒝⒞⒟⒠⒡⒢⒣⒤⒥⒦⒧⒨⒩⒪⒫⒬⒭⒮⒯⒰⒱⒲⒳⒴⒵"),
    ("paren_jamo", "㈀㈁㈂㈃㈄㈅㈆㈇㈈㈉㈊㈋㈌㈍"),
    ("paren_hangul", "㈎㈏㈐㈑㈒㈓㈔㈕㈖㈗㈘㈙㈚㈛"),
    ("circ_lat_u", "ⒶⒷⒸⒹⒺⒻⒼⒽⒾⒿⓀⓁⓂⓃⓄⓅⓆⓇⓈⓉⓊⓋⓌⓍⓎⓏ"),
    ("circ_lat_l", "ⓐⓑⓒⓓⓔⓕⓖⓗⓘⓙⓚⓛⓜⓝⓞⓟⓠⓡⓢⓣⓤⓥⓦⓧⓨⓩ"),
    ("roman_u", "ⅠⅡⅢⅣⅤⅥⅦⅧⅨⅩⅪⅫ"),
    ("roman_l", "ⅰⅱⅲⅳⅴⅵⅶⅷⅸⅹⅺⅻ"),
];
fn self_map(c: char) -> Option<(&'static str, i64)> {
    let mut r = None;
    for (cls, s) in SELF_ENUM {
        for (i, ch) in s.chars().enumerate() {
            if ch == c {
                r = Some((*cls, i as i64 + 1));
            }
        }
    }
    r
}
const OPEN: &str = "([（［〔【<〈";
const CLOSE: &str = ")]）］〕】>〉";
const SUFFIX: &str = ".．:)）]";
const WRAPS: &str = "<>＜＞〈〉[]【】《》≪≫";
fn cfind(s: &str, c: char) -> i64 {
    s.chars().position(|x| x == c).map(|p| p as i64).unwrap_or(-1)
}

pub fn roman_val(s: &str) -> R<Option<i64>> {
    if !s.is_ascii() {
        return bail("roman_val non-ascii");
    }
    let u = s.to_ascii_uppercase();
    let val = |c: char| -> Option<i64> {
        match c {
            'I' => Some(1),
            'V' => Some(5),
            'X' => Some(10),
            'L' => Some(50),
            'C' => Some(100),
            _ => None,
        }
    };
    let cs: Vec<char> = u.chars().collect();
    if cs.is_empty() || cs.iter().any(|c| val(*c).is_none()) {
        return Ok(None);
    }
    let mut tot = 0i64;
    for i in 0..cs.len() {
        let v = val(cs[i]).unwrap();
        if i + 1 < cs.len() && val(cs[i + 1]).unwrap() > v {
            tot -= v;
        } else {
            tot += v;
        }
    }
    const CANON: [&str; 21] = ["", "I", "II", "III", "IV", "V", "VI", "VII", "VIII", "IX", "X", "XI", "XII", "XIII", "XIV", "XV", "XVI", "XVII", "XVIII", "XIX", "XX"];
    Ok(if tot >= 1 && tot <= 20 && CANON[tot as usize] == u { Some(tot) } else { None })
}

pub fn enum_core(core: &str) -> R<Vec<(String, i64)>> {
    let cc: Vec<char> = core.chars().collect();
    let mut out = vec![];
    if let Some(m) = rmatch(lx(2), cc.clone())? {
        return Ok(vec![(format!("je_{}", m.group(2).unwrap()), pyint(&m.group(1).unwrap())?)]);
    }
    if rx::is_match(lx(3), core)? {
        let parts: Vec<&str> = core.split('.').collect();
        return Ok(vec![(format!("dec{}", parts.len()), pyint(parts[parts.len() - 1])?)]);
    }
    if !cc.is_empty() && cc.iter().all(|c| isdigit_c(*c)) {
        return Ok(vec![("dec".to_string(), pyint(core)?)]);
    }
    if cc.len() == 1 {
        if let Some(p) = HANGUL_SEQ.chars().position(|x| x == cc[0]) {
            return Ok(vec![("hangul".to_string(), p as i64 + 1)]);
        }
        if let Some(p) = JAMO_SEQ.chars().position(|x| x == cc[0]) {
            return Ok(vec![("jamo".to_string(), p as i64 + 1)]);
        }
    }
    if rx::is_match(lx(4), core)? {
        let upper = cc.iter().all(|c| c.is_ascii_uppercase());
        if let Some(rv) = roman_val(core)? {
            out.push((if upper { "roman_u" } else { "roman_l" }.to_string(), rv));
        }
        if cc.len() == 1 {
            let l = cc[0].to_ascii_lowercase();
            out.push((if upper { "lat_u" } else { "lat_l" }.to_string(), ord(l) - 96));
        }
    }
    Ok(out)
}

#[derive(Clone, PartialEq, Debug)]
pub enum Shape {
    Wrap,
    Glyph,
    SelfEnum,
    Enum,
    Bare,
}
#[derive(Clone, Debug)]
pub struct Prefix {
    pub shape: Shape,
    pub cls: Option<String>,
    pub raw: String,
    pub val: Option<i64>,
    pub sep: bool,
    pub style: Option<String>,
    pub types: Vec<(String, i64)>,
}
impl Prefix {
    fn glyph(cls: String, raw: String, sep: bool) -> Prefix {
        Prefix { shape: Shape::Glyph, cls: Some(cls), raw, val: None, sep, style: None, types: vec![] }
    }
    fn is_glyph(&self) -> bool {
        matches!(self.shape, Shape::Glyph)
    }
    fn is_enum(&self) -> bool {
        matches!(self.shape, Shape::SelfEnum | Shape::Enum | Shape::Bare)
    }
}

fn ch_at(t: &[char], i: usize) -> Option<char> {
    t.get(i).copied()
}
fn lstrip_ladder(s: &str) -> &str {
    s.trim_start_matches(|c: char| c == ' ' || c == '\t' || c == '\u{3000}' || c == '\u{feff}')
}

pub fn parse_prefix(text: &str) -> R<Option<Prefix>> {
    let t_s = lstrip_ladder(text);
    if t_s.is_empty() {
        return Ok(None);
    }
    let t: Vec<char> = t_s.chars().collect();
    let one = norm_ws(t_s);
    if let Some(m) = rmatch(lx(6), one.chars().collect())? {
        let (g1, g2) = (m.group(1).unwrap(), m.group(2).unwrap());
        let pair: Vec<char> = format!("{}{}", g1, g2).chars().collect();
        let w: Vec<char> = WRAPS.chars().collect();
        let mut pos = -1i64;
        for i in 0..w.len().saturating_sub(1) {
            if w[i] == pair[0] && w[i + 1] == pair[1] {
                pos = i as i64;
                break;
            }
        }
        if pos >= 0 && pos % 2 == 0 {
            return Ok(Some(Prefix { shape: Shape::Wrap, cls: Some(format!("wrap{}{}", g1, g2)), raw: g1, val: None, sep: true, style: None, types: vec![] }));
        }
    }
    let c0 = t[0];
    if (c0 == 'ㅇ' || c0 == 'ㅡ') && matches!(ch_at(&t, 1), Some(' ') | Some('\t') | Some('\u{3000}')) {
        return Ok(Some(Prefix::glyph(variant(c0).unwrap().to_string(), c0.to_string(), true)));
    }
    if let Some((cls, v)) = self_map(c0) {
        let sep = matches!(ch_at(&t, 1), Some(' ') | Some('\t') | Some('\u{3000}') | None);
        return Ok(Some(Prefix { shape: Shape::SelfEnum, cls: Some(cls.to_string()), raw: c0.to_string(), val: Some(v), sep, style: None, types: vec![(cls.to_string(), v)] }));
    }
    if let Some(m) = rmatch(lx(L::ENUM_RE), t.clone())? {
        let op = m.group(1).unwrap_or_default();
        let core = m.group(2).unwrap();
        let cl = m.group(3).unwrap_or_default();
        let sep: Option<String> = m.group(4);
        let cands = enum_core(&core)?;
        if !cands.is_empty() {
            let mut ok = false;
            let c0t = cands[0].0.as_str();
            let sep_truthy = sep.as_deref().map(|s| !s.is_empty()).unwrap_or(false);
            let mend = m.end(0) as usize;
            if !op.is_empty() && !cl.is_empty() && {
                let o = cfind(OPEN, op.chars().next().unwrap());
                o == cfind(CLOSE, cl.chars().next().unwrap()) && o >= 0
            } {
                ok = true;
            } else if op.is_empty() && !cl.is_empty() && SUFFIX.contains(cl.chars().next().unwrap()) {
                ok = true;
            } else if op.is_empty() && cl.is_empty() && c0t.starts_with("je_") {
                ok = true;
            } else if op.is_empty() && cl.is_empty() && (c0t.starts_with("dec2") || c0t.starts_with("dec3") || c0t.starts_with("dec4")) && sep_truthy {
                ok = true;
            } else if op.is_empty() && cl.is_empty() && c0t == "dec" && sep_truthy && mend < t.len() && is_alpha(t[mend]) {
                let raw: String = t[m.start(0) as usize..mend].iter().collect();
                return Ok(Some(Prefix { shape: Shape::Bare, cls: None, raw: strip(&raw).to_string(), val: Some(cands[0].1), sep: true, style: Some("%s_".to_string()), types: cands }));
            }
            if ok && (sep.is_some() || c0t.starts_with("je_")) {
                if sep.is_none() && mend < t.len() && isalnum_c(t[mend]) && !c0t.starts_with("je_") {
                    ok = false;
                }
            }
            if ok {
                let style = format!("{}%s{}", op, if cl.is_empty() { String::new() } else { cl.chars().next().unwrap().to_string() });
                let raw: String = t[m.start(0) as usize..mend].iter().collect();
                return Ok(Some(Prefix { shape: Shape::Enum, cls: None, raw: strip(&raw).to_string(), val: Some(cands[0].1), sep: sep_truthy, style: Some(style), types: cands }));
            }
        }
    }
    if !(isalnum_c(c0) || is_space(c0)) && !PROSE_PUNCT.contains(c0) {
        let mut run = c0.to_string();
        let mut k = 1usize;
        while k < t.len() && t[k] == c0 && k < 3 {
            run.push(t[k]);
            k += 1;
        }
        let sep = k >= t.len() || matches!(t[k], ' ' | '\t' | '\u{3000}');
        if c0 == '-' && k < t.len() && isdigit_c(t[k]) {
            return Ok(None);
        }
        let cls = match variant(c0) {
            Some(c) => c.to_string(),
            None => {
                if is_psc(c0) || ('\u{e000}'..='\u{f8ff}').contains(&c0) || c0 >= '\u{f0000}' {
                    format!("g:{}", c0)
                } else {
                    return Ok(None);
                }
            }
        };
        return Ok(Some(Prefix::glyph(cls, run, sep)));
    }
    if t.len() >= 2 && t[0] == 'o' && (t[1] == ' ' || t[1] == '\t') && t.len() > 2 && !islower_c(t[2]) {
        return Ok(Some(Prefix::glyph("o".to_string(), "o".to_string(), true)));
    }
    Ok(None)
}

pub fn item_class(cx: &mut Cx, text: &str, marker: &str) -> R<(Option<String>, Option<i64>)> {
    let t = lstrip_ladder(text);
    if let Some(c) = t.chars().next() {
        if c >= '\u{f0000}' {
            if let Some((series, n)) = crate::emit::hnc::number(t) {
                return Ok((Some(format!("pua:{series}")), Some(n)));
            }
        }
    }
    let p = parse_prefix(t)?;
    if let Some(p) = &p {
        if p.is_glyph() {
            return Ok((Some(format!("g:{}", p.raw.chars().next().unwrap())), None));
        }
        if p.is_enum() {
            if let Some(cls) = &p.cls {
                if cls == "circ_sans_neg" && cx.hc.on("circsent")? {
                    return Ok((Some("e:circ_neg".to_string()), p.val));
                }
                return Ok((Some(format!("e:{}", cls)), p.val));
            }
            let (typ, v) = &p.types[0];
            let style = p.style.clone().unwrap_or_else(|| "%s".to_string());
            return Ok((Some(format!("e:{}", style.replacen("%s", typ, 1))), Some(*v)));
        }
    }
    let mk = strip(marker);
    if !mk.is_empty() {
        let q = parse_prefix(&format!("{} x", mk))?;
        if let Some(q) = &q {
            if q.is_glyph() {
                return Ok((Some(format!("g:{}", q.raw.chars().next().unwrap())), None));
            }
            if q.is_enum() {
                let (typ, v) = &q.types[0];
                let style = q.style.clone().unwrap_or_else(|| "%s".to_string());
                return Ok((Some(format!("e:{}", style.replacen("%s", typ, 1))), Some(*v)));
            }
        }
        return Ok((Some(format!("m:{}", mk)), None));
    }
    Ok((None, None))
}

pub fn sections(ir: &Ir, blocks: LId) -> R<Vec<Vec<NId>>> {
    let mut secs: Vec<Vec<NId>> = vec![vec![]];
    fn walk(ir: &Ir, bl: &[Val], si: usize, secs: &mut Vec<Vec<NId>>) -> R<()> {
        for v in bl {
            let b = node(v)?;
            if is_t(ir, b, "box") {
                secs[si].push(b);
                secs.push(vec![]);
                let ni = secs.len() - 1;
                match ir.get(b, KIDS) {
                    None => {}
                    Some(Val::List(l)) => walk(ir, ir.list(*l), ni, secs)?,
                    _ => return bail("kids type"),
                }
            } else {
                if ir.get(b, T).is_none() || true {
                    secs[si].push(b);
                }
            }
        }
        Ok(())
    }
    let bl = ir.list(blocks).clone();
    walk(ir, &bl, 0, &mut secs)?;
    Ok(secs)
}

struct Fl {
    free: Vec<u64>,
    next: u64,
}
impl Fl {
    fn alloc(&mut self) -> R<u64> {
        if let Some(id) = self.free.pop() {
            return Ok(id);
        }
        self.next += 1;
        Ok(self.next)
    }
}
#[derive(Clone)]
struct Rung {
    cls: Rc<str>,
    item: Option<usize>,
    id: u64,
    lv0: Option<i64>,
    hang: bool,
}
#[derive(Clone)]
pub struct Item {
    b: NId,
    cls: Rc<str>,
    val: Option<i64>,
    scope: i64,
    depth: usize,
    run: i64,
    lv0: i64,
    hang: bool,
    pcls: Option<Rc<str>>,
    pid: Option<u64>,
    plv0: Option<i64>,
    phang: bool,
}
fn free_rungs(fl: &mut Fl, rs: &[Rung]) {
    for r in rs.iter().rev() {
        if r.item.is_none() {
            fl.free.push(r.id);
        }
    }
}
fn scan(cx: &mut Cx, sec: &[NId], flat: bool, pm: Option<&Vec<(Rc<str>, Option<Rc<str>>)>>) -> R<Vec<Item>> {
    let mut items: Vec<Item> = vec![];
    let (mut scope, mut run) = (0i64, 0i64);
    let mut stack: Vec<Rung> = vec![];
    let mut fl = Fl { free: vec![], next: 0 };
    for &b in sec {
        let is_p = is_t(&cx.ir, b, "p");
        if is_p && val_is_str(cx.ir.get(b, ROLE), "heading") {
            scope += 1;
            run += 1;
            let old = std::mem::take(&mut stack);
            free_rungs(&mut fl, &old);
            continue;
        }
        let role_par = match cx.ir.get(b, ROLE) {
            None => true,
            Some(Val::Str(s)) => &**s == "paragraph",
            _ => false,
        };
        let li: Option<NId> = if is_p && role_par {
            match cx.ir.get(b, LIST) {
                None => None,
                Some(Val::Node(x)) => {
                    if cx.ir.len(*x) == 0 {
                        None
                    } else {
                        Some(*x)
                    }
                }
                Some(v) => {
                    if cx.ir.truthy(v) {
                        return bail("list type");
                    }
                    None
                }
            }
        } else {
            None
        };
        let Some(li) = li else {
            if is_t(&cx.ir, b, "box") {
                let old = std::mem::take(&mut stack);
                free_rungs(&mut fl, &old);
            }
            if !is_p || !strip(text_of(&cx.ir, b)?).is_empty() {
                run += 1;
            }
            continue;
        };
        if cx.ir.gtruthy(li, EXPLICIT) || cx.ir.gtruthy(li, sym("note")) {
            continue;
        }
        if cx.ir.gtruthy(b, sym("_csflip")) {
            continue;
        }
        if flat && align_center(&cx.ir, b)? {
            continue;
        }
        let text: String = match cx.ir.get(b, TEXT) {
            None => String::new(),
            Some(Val::Str(s)) => s.to_string(),
            _ => return bail("text type"),
        };
        let marker: String = match cx.ir.get(li, MARKER) {
            None | Some(Val::None) => String::new(),
            Some(Val::Str(s)) => s.to_string(),
            Some(v) => {
                if cx.ir.truthy(v) {
                    return bail("marker type");
                }
                String::new()
            }
        };
        let (cls, val) = item_class(cx, &text, &marker)?;
        let Some(cls) = cls else { continue };
        let cls: Rc<str> = Rc::from(cls.as_str());
        if let Some(pm) = pm {
            if !pm.is_empty() && stack.is_empty() {
                let look = |c: &Rc<str>| -> Option<Option<Rc<str>>> { pm.iter().find(|e| &e.0 == c).map(|e| e.1.clone()) };
                let mut chain: Vec<Rc<str>> = vec![];
                let mut c: Option<Rc<str>> = look(&cls).flatten();
                while let Some(cc) = c.clone() {
                    if chain.contains(&cc) || cc == cls {
                        break;
                    }
                    chain.push(cc.clone());
                    c = look(&cc).flatten();
                }
                for cc in chain.iter().rev() {
                    let id = fl.alloc()?;
                    stack.push(Rung { cls: cc.clone(), item: None, id, lv0: None, hang: false });
                }
            }
        }
        if let Some(k) = stack.iter().position(|r| r.cls == cls) {
            let rest: Vec<Rung> = stack.drain(k..).collect();
            free_rungs(&mut fl, &rest);
        }
        let lv0 = match cx.ir.get(li, LEVEL) {
            None => 0,
            Some(Val::Int(i)) => *i,
            _ => return bail("level type"),
        };
        let hang = {
            let p = dict_or_none(&cx.ir, b, PINFO)?;
            match node_get(&cx.ir, p, sym("indent")) {
                None | Some(Val::None) => false,
                Some(Val::Int(i)) => *i < 0,
                Some(Val::Float(f)) if !f.is_nan() => *f < 0.0,
                _ => return bail("indent type"),
            }
        };
        let id = fl.alloc()?;
        let top = stack.last();
        let a = Item {
            b,
            cls: cls.clone(),
            val,
            scope,
            depth: stack.len(),
            run,
            lv0,
            hang,
            pcls: top.map(|r| r.cls.clone()),
            pid: top.map(|r| r.id),
            plv0: top.and_then(|r| r.lv0),
            phang: top.map(|r| r.hang).unwrap_or(false),
        };
        let ix = items.len();
        stack.push(Rung { cls, item: Some(ix), id, lv0: Some(lv0), hang });
        items.push(a);
    }
    Ok(items)
}

fn regular(items: &[Item]) -> (f64, f64, f64, f64, usize, usize) {
    let mut by: Vec<(Rc<str>, Vec<&Item>)> = vec![];
    for a in items {
        match by.iter_mut().find(|e| e.0 == a.cls) {
            Some(e) => e.1.push(a),
            None => by.push((a.cls.clone(), vec![a])),
        }
    }
    let n = items.len();
    let (mut d, mut p, mut e) = (0.0f64, 0.0f64, 0.0f64);
    let mut ne = 0usize;
    fn maxcount<K: PartialEq + Clone>(it: impl Iterator<Item = K>) -> usize {
        let mut c: Vec<(K, usize)> = vec![];
        for k in it {
            match c.iter_mut().find(|x| x.0 == k) {
                Some(x) => x.1 += 1,
                None => c.push((k, 1)),
            }
        }
        c.iter().map(|x| x.1).max().unwrap_or(0)
    }
    for (_, xs) in &by {
        d += maxcount(xs.iter().map(|a| a.depth)) as f64;
        p += maxcount(xs.iter().map(|a| a.pcls.clone())) as f64;
        if xs[0].val.is_some() {
            let mut last: Vec<((i64, Option<u64>), Option<i64>)> = vec![];
            let mut ok = 0usize;
            for a in xs {
                let key = (a.scope, a.pid);
                let pv = last.iter().find(|x| x.0 == key).and_then(|x| x.1);
                ok += (pv.is_none() || a.val == Some(pv.unwrap() + 1)) as usize;
                match last.iter_mut().find(|x| x.0 == key) {
                    Some(x) => x.1 = a.val,
                    None => last.push((key, a.val)),
                }
            }
            e += ok as f64;
            ne += xs.len();
        }
    }
    let (d, p) = (d / n as f64, p / n as f64);
    let e = if ne > 0 { e / ne as f64 } else { 1.0 };
    let r = d.min(p).min(e);
    (r, d, p, e, n, by.len())
}

const T_REG: f64 = 0.90;
const MIN_ITEMS: usize = 3;

pub fn ladder_depth(cx: &mut Cx, blocks: LId, fire: bool, flat: bool) -> R<i64> {
    let mut changed = 0i64;
    for sec in sections(&cx.ir, blocks)? {
        let mut items = scan(cx, &sec, flat, None)?;
        if flat && !items.is_empty() {
            let mut votes: Vec<(Rc<str>, Vec<(Option<Rc<str>>, usize)>)> = vec![];
            for a in &items {
                let e = match votes.iter().position(|v| v.0 == a.cls) {
                    Some(i) => i,
                    None => {
                        votes.push((a.cls.clone(), vec![]));
                        votes.len() - 1
                    }
                };
                match votes[e].1.iter_mut().find(|x| x.0 == a.pcls) {
                    Some(x) => x.1 += 1,
                    None => votes[e].1.push((a.pcls.clone(), 1)),
                }
            }
            let pm: Vec<(Rc<str>, Option<Rc<str>>)> = votes
                .iter()
                .map(|(c, v)| {
                    let mut best = &v[0];
                    for x in v.iter() {
                        if x.1 > best.1 {
                            best = x;
                        }
                    }
                    (c.clone(), best.0.clone())
                })
                .collect();
            if pm.iter().any(|x| x.1.is_some()) {
                items = scan(cx, &sec, flat, Some(&pm))?;
            }
        }
        if items.len() < MIN_ITEMS {
            continue;
        }
        let (r, _d, _p, _e, _n, k) = regular(&items);
        if k < 2 || r < T_REG {
            continue;
        }
        let mut inv: Vec<i64> = vec![];
        for a in &items {
            if let Some(plv0) = a.plv0 {
                if (a.lv0 < plv0 || (flat && a.lv0 == plv0)) && (a.hang || a.phang) {
                    inv.push(a.run);
                }
            }
        }
        let mut sec_changed = 0i64;
        for a in &items {
            if !inv.contains(&a.run) {
                continue;
            }
            if cx.ir.gtruthy(a.b, sym("_csrun")) && cx.hc.on("circsent2")? {
                continue;
            }
            let li = match cx.ir.get(a.b, LIST) {
                Some(Val::Node(x)) => *x,
                _ => return bail("list"),
            };
            let lv = (a.depth as i64).min(5);
            let cur = match cx.ir.get(li, LEVEL) {
                None => 0,
                Some(Val::Int(i)) => *i,
                _ => return bail("level type"),
            };
            if cur != lv {
                if fire {
                    match cx.ir.get(a.b, TEXT) {
                        Some(Val::Str(_)) => {}
                        _ => return bail("fire text"),
                    }
                }
                cx.ir.set(li, LEVEL, Val::Int(lv));
                sec_changed += 1;
            }
        }
        changed += sec_changed;
        let mut last: Val = Val::Int(0);
        for &b in &sec {
            let is_p = is_t(&cx.ir, b, "p");
            let li: Option<NId> = if is_p {
                match cx.ir.get(b, LIST) {
                    None => None,
                    Some(Val::Node(x)) if cx.ir.len(*x) > 0 => Some(*x),
                    Some(v) if !cx.ir.truthy(v) => None,
                    _ => return bail("list type"),
                }
            } else {
                None
            };
            if is_p && val_is_str(cx.ir.get(b, ROLE), "heading") {
                last = Val::Int(-1);
            } else if let Some(li) = li {
                if cx.ir.gtruthy(li, sym("note")) && sec_changed != 0 {
                    let l = match &last {
                        Val::Int(i) => *i,
                        _ => return bail("last type"),
                    };
                    cx.ir.set(li, LEVEL, Val::Int((l + 1).min(5)));
                } else {
                    last = cx.ir.get(li, LEVEL).cloned().unwrap_or(Val::Int(0));
                }
            }
        }
    }
    Ok(changed)
}

const RANKS: &[(&str, i64)] = &[
    ("pyeon", 1),
    ("jang", 2),
    ("jeol", 3),
    ("gwan", 4),
    ("jo", 5),
    ("roman", 10),
    ("upper", 11),
    ("dec", 12),
    ("dec2", 13),
    ("dec3", 14),
    ("han", 15),
    ("paren", 16),
    ("parenp", 17),
    ("hanparen", 18),
    ("hanparenp", 19),
    ("lower", 20),
    ("lroman", 21),
    ("circ", 22),
];
fn rank_of(f: &str) -> Option<i64> {
    RANKS.iter().find(|x| x.0 == f).map(|x| x.1)
}
const HAN: &str = "가나다라마바사아자차카타파하";
const CIRC: &str = "①②③④⑤⑥⑦⑧⑨⑩⑪⑫⑬⑭⑮⑯⑰⑱⑲⑳";
fn rom(s: &str) -> Option<i64> {
    Some(match s {
        "i" => 1,
        "ii" => 2,
        "iii" => 3,
        "iv" => 4,
        "v" => 5,
        "vi" => 6,
        "vii" => 7,
        "viii" => 8,
        "ix" => 9,
        "x" => 10,
        "xi" => 11,
        "xii" => 12,
        _ => return None,
    })
}
fn urom(s: &str) -> Option<i64> {
    Some(match s {
        "Ⅰ" => 1,
        "Ⅱ" => 2,
        "Ⅲ" => 3,
        "Ⅳ" => 4,
        "Ⅴ" => 5,
        "Ⅵ" => 6,
        "Ⅶ" => 7,
        "Ⅷ" => 8,
        "Ⅸ" => 9,
        "Ⅹ" => 10,
        _ => return None,
    })
}
const PATS: &[(&str, usize)] = &[
    ("pyeon", 8),
    ("jang", 9),
    ("jeol", 10),
    ("jo", 11),
    ("roman", 12),
    ("dec3", 13),
    ("dec2", 14),
    ("dec", 15),
    ("han", 16),
    ("paren", 17),
    ("parenp", 18),
    ("hanparen", 19),
    ("hanparenp", 20),
    ("upper", 21),
    ("lroman", 22),
    ("lower", 23),
    ("circ", 24),
    ("box", 25),
];
pub type Parsed = (&'static str, Option<i64>, String);

pub fn parse(one: &str) -> R<Option<Parsed>> {
    let chars: Vec<char> = one.chars().collect();
    for (fam, ix) in PATS {
        let Some(m) = rmatch(dx(*ix), chars.clone())? else { continue };
        let tok = m.group(1).unwrap();
        let rest = strip(&m.group(2).unwrap()).to_string();
        let n: Option<i64> = match *fam {
            "roman" => urom(&tok).or_else(|| rom(&tok.to_ascii_lowercase())),
            "han" | "hanparen" | "hanparenp" => Some(HAN.chars().position(|c| tok.chars().next() == Some(c)).unwrap() as i64 + 1),
            "upper" => Some(ord(tok.chars().next().unwrap()) - 64),
            "lower" => Some(ord(tok.chars().next().unwrap()) - 96),
            "lroman" => rom(&tok),
            "circ" => Some(CIRC.chars().position(|c| tok.chars().next() == Some(c)).unwrap() as i64 + 1),
            "box" => None,
            _ => Some(pyint(&tok)?),
        };
        if *fam == "roman" && rest.chars().next().map(islower_c).unwrap_or(false) && tok.is_ascii() {
            continue;
        }
        return Ok(Some((*fam, n, rest)));
    }
    Ok(None)
}
pub fn one_of(ir: &Ir, b: NId) -> R<String> {
    Ok(norm_ws(&text_of(ir, b)?.replace('\n', " ")))
}
fn ko(t: &str) -> bool {
    let n = t.chars().filter(|c| ('가'..='힣').contains(c)).count();
    n >= (t.chars().count() / 4).max(1)
}
pub fn title_like(rest: &str, strict: bool) -> R<bool> {
    let t = strip(rest);
    let tl = t.chars().count();
    if t.is_empty() || tl > (if strict { 40 } else { 56 }) || (strict && !ko(t) && ws_words(t).len() > 8) {
        return Ok(false);
    }
    if rx::is_search(dx(D::_TOCTAIL), t)? {
        return Ok(false);
    }
    let body = t.trim_end_matches(|c| c == ':' || c == ' ' || c == '：');
    let bl = body.chars().count();
    let tail3: Vec<char> = body.chars().rev().take(3).collect();
    if (rx::is_search(dx(D::_END), body)? && !((body.ends_with('요') || body.ends_with('까')) && bl <= 8 && !tail3.contains(&' '))) || (rx::is_search(dx(D::_END_SOFT), body)? && bl > 14) {
        return Ok(false);
    }
    if rx::is_search(dx(D::_FIELD), t)? {
        return Ok(false);
    }
    if !ko(t) && ws_words(t).len() > 10 {
        return Ok(false);
    }
    Ok(true)
}

#[derive(Clone, PartialEq, Debug)]
enum Inst {
    None,
    Int(i64),
    Str(Rc<str>),
}
#[derive(Clone, PartialEq, Debug)]
pub struct Key {
    fam: &'static str,
    lvl: i64,
    inst: Inst,
    two: bool,
}
fn key3(fam: &'static str) -> Key {
    Key { fam, lvl: 0, inst: Inst::None, two: false }
}
fn rank(k: &Key) -> Option<i64> {
    rank_of(k.fam)
}
fn cmp_keys(a: &Key, b: &Key) -> R<Option<i64>> {
    if a.two {
        return bail("IndexError a[2]");
    }
    if a.inst != Inst::None {
        if b.two {
            return bail("IndexError b[2]");
        }
        if a.inst == b.inst {
            return Ok(Some(a.lvl - b.lvl));
        }
    }
    let (ra, rb) = (rank_of(a.fam), rank_of(b.fam));
    let (Some(ra), Some(rb)) = (ra, rb) else { return Ok(None) };
    if a.fam == b.fam {
        return Ok(Some(a.lvl - b.lvl));
    }
    Ok(Some(ra - rb))
}
fn key_of(ir: &Ir, b: NId, fam: &'static str) -> R<Key> {
    let nk = ir.get(b, NKEY);
    let truthy = nk.map(|v| ir.truthy(v)).unwrap_or(false);
    if truthy {
        let ls = dict_or_none(ir, b, LIST)?;
        let expl = node_get(ir, ls, EXPLICIT).map(|v| ir.truthy(v)).unwrap_or(false);
        if expl || ls.is_none() {
            let elems: Vec<Val> = match nk.unwrap() {
                Val::Tuple(t) => t.to_vec(),
                Val::List(l) => ir.list(*l).clone(),
                _ => return bail("nkey type"),
            };
            if elems.len() < 2 {
                return bail("nkey len");
            }
            let lvl = match &elems[1] {
                Val::Int(i) => *i,
                _ => return bail("nkey[1] type"),
            };
            let inst = match &elems[0] {
                Val::None => Inst::None,
                Val::Int(i) => Inst::Int(*i),
                Val::Str(s) => Inst::Str(s.clone()),
                _ => return bail("nkey[0] type"),
            };
            return Ok(Key { fam, lvl, inst, two: false });
        }
    }
    Ok(key3(fam))
}

type Face = (f64, bool, bool);
pub(super) fn numv(v: Option<&Val>, dflt: f64) -> R<f64> {
    match v {
        None => Ok(dflt),
        Some(x) => numf(x),
    }
}
fn style_of(ir: &Ir, b: NId) -> R<Option<NId>> {
    dict_or_none(ir, b, STYLE)
}
fn norm_face(ir: &Ir, b: NId, body_sz: f64) -> R<Face> {
    let st = style_of(ir, b)?;
    let sz = numv(node_get(ir, st, SIZE), body_sz)?;
    let x = sz * 2.0;
    if !x.is_finite() || x.abs() > 1e15 {
        return bail("face size");
    }
    let bold = node_get(ir, st, BOLD).map(|v| ir.truthy(v)).unwrap_or(false);
    Ok((x.round_ties_even() / 2.0, bold, align_center(ir, b)?))
}

struct Dx<'a> {
    cx: &'a mut Cx,
    body_sz: f64,
    body_bold: bool,
    one: HashMap<NId, Rc<str>>,
}
impl<'a> Dx<'a> {
    fn one(&mut self, b: NId) -> R<Rc<str>> {
        if let Some(s) = self.one.get(&b) {
            return Ok(s.clone());
        }
        let s: Rc<str> = Rc::from(one_of(&self.cx.ir, b)?.as_str());
        self.one.insert(b, s.clone());
        Ok(s)
    }
    fn is_cell(&self, b: NId) -> bool {
        self.cx.ir.gtruthy(b, IN_CELL)
    }
    fn is_h(&self, b: NId) -> bool {
        val_is_str(self.cx.ir.get(b, ROLE), "heading") && self.cx.ir.gtruthy(b, LEVEL)
    }
    fn size(&self, b: NId) -> R<f64> {
        let st = style_of(&self.cx.ir, b)?;
        numv(node_get(&self.cx.ir, st, SIZE), self.body_sz)
    }
    fn bold(&self, b: NId) -> R<bool> {
        let st = style_of(&self.cx.ir, b)?;
        Ok(node_get(&self.cx.ir, st, BOLD).map(|v| self.cx.ir.truthy(v)).unwrap_or(false))
    }
    fn cue(&self, b: NId) -> R<bool> {
        Ok((self.bold(b)? && !self.body_bold) || self.size(b)? >= self.body_sz + 0.9 || align_center(&self.cx.ir, b)?)
    }
    fn cue2(&self, b: NId) -> R<bool> {
        Ok((self.bold(b)? && !self.body_bold) || self.size(b)? >= self.body_sz + 1.6 || align_center(&self.cx.ir, b)?)
    }
    fn has_nl(&self, b: NId) -> R<bool> {
        Ok(strip(text_of(&self.cx.ir, b)?).contains('\n'))
    }
}

fn odt_walk(ir: &Ir, bl: LId, out: &mut Vec<NId>) -> R<()> {
    for v in ir.list(bl).clone() {
        let b = node(&v)?;
        out.push(b);
        for k in [KIDS, sym("blocks")] {
            if let Some(Val::List(l)) = ir.get(b, k) {
                odt_walk(ir, *l, out)?;
            }
        }
        match ir.get(b, sym("cells")) {
            None | Some(Val::None) => {}
            Some(Val::List(l)) => {
                for c in ir.list(*l).clone() {
                    if let Val::Node(cn) = c {
                        if let Some(Val::List(kl)) = ir.get(cn, KIDS) {
                            odt_walk(ir, *kl, out)?;
                        }
                    }
                }
            }
            Some(v) => {
                if ir.truthy(v) {
                    return bail("cells type");
                }
            }
        }
    }
    Ok(())
}
fn tin(ir: &Ir, b: NId, ss: &[&str]) -> bool {
    matches!(ir.get(b, T), Some(Val::Str(x)) if ss.contains(&&**x))
}
fn level_int(ir: &Ir, b: NId) -> R<i64> {
    match ir.get(b, LEVEL) {
        Some(Val::Int(i)) => Ok(*i),
        _ => bail("level type"),
    }
}

fn has_content(d: &mut Dx, items: &[NId], idx: &HashMap<NId, usize>, info: &HashMap<NId, Parsed>, b: NId) -> R<bool> {
    let k = idx[&b];
    let pf: Option<&str> = info.get(&b).map(|x| x.0);
    let lenient = pf == Some("box") || {
        let o = d.one(b)?;
        let r = o.trim_end_matches(is_space);
        r.ends_with(':') || r.ends_with('：')
    };
    let mut n = 0i64;
    let hi = (k + 10).min(items.len());
    for &x in &items[(k + 1).min(items.len())..hi] {
        if !is_t(&d.cx.ir, x, "p") {
            return Ok(true);
        }
        if d.is_cell(x) {
            continue;
        }
        let t = d.one(x)?;
        if t.is_empty() {
            continue;
        }
        let xf = info.get(&x).map(|v| v.0);
        if let Some(xf) = xf {
            let rk = |f: Option<&str>| f.and_then(rank_of).unwrap_or(50);
            if Some(xf) == pf || rk(Some(xf)) <= rk(pf) {
                return Ok(n > 0);
            }
            return Ok(n > 0 || lenient || rk(pf) <= 10 || title_like(&info[&x].2, false)?);
        }
        if d.is_h(x) {
            return Ok(n > 0);
        }
        let lst = dict_or_none(&d.cx.ir, x, LIST)?;
        let mk = node_get(&d.cx.ir, lst, MARKER).map(|v| d.cx.ir.truthy(v)).unwrap_or(false);
        let lm = mk || rx::is_match(dx(D::BULLET_LEAD), &t)?;
        if lm && t.chars().count() < 90 {
            return Ok(n > 0 || lenient);
        }
        n += 1;
        if t.chars().count() >= 18 || n >= 2 {
            return Ok(true);
        }
    }
    Ok(false)
}

fn prose_next(d: &mut Dx, items: &[NId], idx: &HashMap<NId, usize>, b: NId) -> R<bool> {
    let k = idx[&b];
    let hi = (k + 4).min(items.len());
    for &x in &items[(k + 1).min(items.len())..hi] {
        if !is_t(&d.cx.ir, x, "p") {
            return Ok(true);
        }
        let t = d.one(x)?;
        if !t.is_empty() {
            let lst = dict_or_none(&d.cx.ir, x, LIST)?;
            let mk = node_get(&d.cx.ir, lst, MARKER).map(|v| d.cx.ir.truthy(v)).unwrap_or(false);
            return Ok(t.chars().count() >= 25 && !mk);
        }
    }
    Ok(false)
}

struct Ent {
    key: Key,
    lv: i64,
    face: Face,
    ix: i64,
}

pub fn run(cx: &mut Cx, blocks: LId, body_sz: f64, body_bold: bool) -> R<i64> {
    let mut d = Dx { cx, body_sz, body_bold, one: HashMap::new() };
    let mut all = vec![];
    odt_walk(&d.cx.ir, blocks, &mut all)?;
    let items: Vec<NId> = all.into_iter().filter(|&b| tin(&d.cx.ir, b, &["p", "table", "figure", "multi"])).collect();
    let paras: Vec<NId> = items.iter().copied().filter(|&b| is_t(&d.cx.ir, b, "p") && !d.is_cell(b)).collect();
    if paras.iter().filter(|&&b| d.cx.ir.gtruthy(b, sym("_authlv"))).count() >= 3 {
        return Ok(0);
    }
    let mut idx: HashMap<NId, usize> = HashMap::new();
    for (k, &b) in items.iter().enumerate() {
        idx.insert(b, k);
    }
    let first = paras.iter().copied().find(|&b| d.is_h(b));
    for &b in &paras {
        let st = style_of(&d.cx.ir, b)?;
        if Some(b) == first || !d.is_h(b) || d.cx.ir.gtruthy(b, sym("_authlv")) || d.cx.ir.gtruthy(b, sym("is_title")) || d.has_nl(b)? {
            continue;
        }
        let bold = node_get(&d.cx.ir, st, BOLD).map(|v| d.cx.ir.truthy(v)).unwrap_or(false);
        if (bold && !d.body_bold) || d.size(b)? >= d.body_sz + 0.9 || align_center(&d.cx.ir, b)? {
            continue;
        }
        let one = d.one(b)?;
        let pr = parse(&one)?;
        let rest: String = strip(match &pr {
            Some(p) => &p.2,
            None => &one,
        })
        .to_string();
        let kor = ko(&rest);
        let rl = rest.chars().count();
        let hit = if kor {
            rl >= 22 && rx::is_search(dx(27), &rest)?
        } else {
            rl >= 40 && rx::is_search(dx(28), &rest)? && ws_words(&rest).len() >= 7
        };
        if hit {
            d.cx.ir.set(b, ROLE, vstr("paragraph"));
            d.cx.ir.pop(b, LEVEL);
        }
    }
    let exist: Vec<NId> = paras.iter().copied().filter(|&b| d.is_h(b)).collect();
    let mut info: HashMap<NId, Parsed> = HashMap::new();
    for &b in &paras {
        let role_par = match d.cx.ir.get(b, ROLE) {
            None => true,
            Some(Val::Str(s)) => &**s == "paragraph",
            _ => false,
        };
        if (!role_par && !d.is_h(b)) || d.cx.ir.gtruthy(b, sym("_cover")) || d.cx.ir.gtruthy(b, sym("_mast")) || d.cx.ir.gtruthy(b, sym("_authlv")) {
            continue;
        }
        let one = d.one(b)?;
        if one.is_empty() || d.has_nl(b)? {
            continue;
        }
        if let Some(pr) = parse(&one)? {
            info.insert(b, pr);
        }
    }
    let mut groups: Vec<(Key, Vec<NId>)> = vec![];
    for &b in &paras {
        if let Some(pr) = info.get(&b) {
            if !d.cx.ir.gtruthy(b, sym("_lp")) {
                let k = key_of(&d.cx.ir, b, pr.0)?;
                match groups.iter_mut().find(|g| g.0 == k) {
                    Some(g) => g.1.push(b),
                    None => groups.push((k, vec![b])),
                }
            }
        }
    }
    let mut new: HashMap<NId, Key> = HashMap::new();
    for (key, bs) in &groups {
        let fam = key.fam;
        let mut runs: Vec<Vec<NId>> = vec![];
        let mut cur: Vec<NId> = vec![];
        let mut prev: Option<i64> = None;
        for &b in bs {
            let n = info[&b].1;
            if !cur.is_empty() && n.is_some() && prev.is_some() && n.unwrap() <= prev.unwrap() {
                runs.push(std::mem::take(&mut cur));
            }
            cur.push(b);
            prev = n;
        }
        if !cur.is_empty() {
            runs.push(cur);
        }
        let mut accepted_any = bs.iter().any(|&b| d.is_h(b));
        let mut deferred: Vec<NId> = vec![];
        for r in &runs {
            let mut good: Vec<(NId, bool)> = vec![];
            for &b in r {
                let rest = info[&b].2.clone();
                if d.is_h(b) {
                    good.push((b, true));
                    continue;
                }
                let mut ok = title_like(&rest, !d.cue(b)?)?;
                if ok && fam != "jo" && !d.cue2(b)? {
                    let pi = dict_or_none(&d.cx.ir, b, PINFO)?;
                    let sn = match node_get(&d.cx.ir, pi, STYLE_NAME) {
                        None | Some(Val::None) => String::new(),
                        Some(Val::Str(s)) => s.to_string(),
                        Some(v) => {
                            if d.cx.ir.truthy(v) {
                                return bail("style_name type");
                            }
                            String::new()
                        }
                    };
                    if sn.to_ascii_lowercase().contains("list") {
                        ok = false;
                    }
                }
                if ok {
                    let lst = dict_or_none(&d.cx.ir, b, LIST)?;
                    let expl = node_get(&d.cx.ir, lst, EXPLICIT).map(|v| d.cx.ir.truthy(v)).unwrap_or(false);
                    if expl && !d.cue(b)? {
                        ok = prose_next(&mut d, &items, &idx, b)?;
                    }
                }
                let fin = ok && (if fam == "jo" { true } else { d.cue(b)? || has_content(&mut d, &items, &idx, &info, b)? });
                good.push((b, fin));
            }
            let ng = good.iter().filter(|x| x.1).count();
            let mut cnt = 0usize;
            let acc_cond = r.len() >= 2 && ng >= 2 && (ng as f64) >= 0.6 * r.len() as f64 && {
                for &(b, o) in &good {
                    if o && (d.is_h(b) || has_content(&mut d, &items, &idx, &info, b)?) {
                        cnt += 1;
                    }
                }
                (cnt as f64) >= 0.6 * ng as f64
            };
            if acc_cond {
                for &(b, o) in &good {
                    if o && !d.is_h(b) {
                        new.insert(b, key.clone());
                    }
                }
                accepted_any = true;
            } else if r.len() == 1 && good[0].1 && !d.is_h(good[0].0) {
                deferred.push(good[0].0);
            } else if r.len() >= 2 && r.iter().any(|&b| d.is_h(b)) {
                for &(b, o) in &good {
                    if o && !d.is_h(b) {
                        new.insert(b, key.clone());
                    }
                }
            }
        }
        if accepted_any || deferred.len() >= 2 {
            for &b in &deferred {
                if d.cue(b)? || has_content(&mut d, &items, &idx, &info, b)? {
                    new.insert(b, key.clone());
                }
            }
        }
    }
    let mut ctr: Vec<NId> = vec![];
    let mut nonempty: Vec<NId> = vec![];
    for &b in &paras {
        if !d.one(b)?.is_empty() {
            nonempty.push(b);
        }
    }
    if nonempty.len() >= 8 {
        let mut first_body = 0usize;
        for (k, &b) in nonempty.iter().enumerate() {
            if d.one(b)?.chars().count() >= 40 && !align_center(&d.cx.ir, b)? {
                first_body = k;
                break;
            }
        }
        for (k, &b) in nonempty.iter().enumerate() {
            let role_par = val_is_str(d.cx.ir.get(b, ROLE), "paragraph");
            if k == 0 || (k as i64) < first_body as i64 - 1 || (k as i64 == first_body as i64 - 1 && first_body < 3) || !role_par || new.contains_key(&b) || d.cx.ir.gtruthy(b, LIST) || d.cx.ir.gtruthy(b, sym("_cover")) || d.cx.ir.gtruthy(b, sym("_mast")) || info.contains_key(&b) {
                continue;
            }
            let one = d.one(b)?;
            if !align_center(&d.cx.ir, b)? || one.chars().count() > 34 || rx::is_search(dx(D::_END), &one)? || rx::is_match(dx(D::_DATE), &one)? || rx::is_search(dx(D::_SIGN), &one)? || rx::is_search(dx(D::_FIELD), &one)? || rx::is_full(dx(29), &one)? || d.has_nl(b)? {
                continue;
            }
            let nx = nonempty.get(k + 1).copied();
            let Some(nx) = nx else { continue };
            let nxl = d.one(nx)?.chars().count();
            if d.is_cell(nx) || (align_center(&d.cx.ir, nx)? && nxl < 40) || nxl < 12 {
                continue;
            }
            ctr.push(b);
        }
        if ctr.len() < 2 || ctr.len() as f64 > 0.45 * nonempty.len() as f64 {
            ctr.clear();
        }
    }
    let ctr_key = Key { fam: "ctr", lvl: 0, inst: Inst::None, two: true };
    for &b in &ctr {
        new.insert(b, ctr_key.clone());
    }
    if new.is_empty() && !exist.iter().any(|b| info.contains_key(b)) {
        return Ok(0);
    }
    let cand: Vec<NId> = paras.iter().copied().filter(|&b| new.contains_key(&b) || d.is_h(b)).collect();
    let title: Option<NId> = if !exist.is_empty() && matches!(d.cx.ir.get(exist[0], LEVEL), Some(v) if d.cx.ir.eq(v, &Val::Int(1))) && !exist[1..].iter().any(|&e| matches!(d.cx.ir.get(e, LEVEL), Some(v) if d.cx.ir.eq(v, &Val::Int(1)))) && !cand.is_empty() && cand[0] == exist[0] {
        Some(exist[0])
    } else {
        None
    };
    let base = if title.is_some() { 2 } else { 1 };
    let mut stack: Vec<Ent> = vec![];
    let mut lvl: HashMap<NId, i64> = HashMap::new();
    let mut face_lv: Vec<(Face, i64)> = vec![];
    let mut top_rank: Option<i64> = None;
    {
        let mut ks: Vec<Key> = new.values().cloned().collect();
        for &b in &exist {
            if let Some(pr) = info.get(&b) {
                ks.push(key_of(&d.cx.ir, b, pr.0)?);
            }
        }
        for k in &ks {
            if let Some(r) = rank(k) {
                top_rank = Some(top_rank.map_or(r, |t| t.min(r)));
            }
        }
    }
    const SUB: i64 = 15;
    for &b in &cand {
        let face = norm_face(&d.cx.ir, b, d.body_sz)?;
        if Some(b) == title {
            stack = vec![Ent { key: Key { fam: "T", lvl: 0, inst: Inst::None, two: false }, lv: 1, face, ix: -1 }];
            continue;
        }
        let isnew = new.contains_key(&b);
        let key: Key = if isnew {
            new[&b].clone()
        } else if let Some(pr) = info.get(&b) {
            key_of(&d.cx.ir, b, pr.0)?
        } else {
            key3("L")
        };
        let rk = rank(&key);
        let bix = idx[&b] as i64;
        if rk.is_none() && key.fam == "ctr" && face_lv.iter().any(|x| x.0 == face) && !d.cx.ir.gtruthy(b, sym("_authlv")) {
            let lv = face_lv.iter().find(|x| x.0 == face).unwrap().1;
            while stack.last().map_or(false, |s| s.lv >= lv) {
                stack.pop();
            }
            stack.push(Ent { key, lv, face, ix: bix });
            lvl.insert(b, lv.min(6));
            continue;
        }
        if !isnew {
            let cur = level_int(&d.cx.ir, b)?;
            let lv;
            if d.cx.ir.gtruthy(b, sym("_authlv")) {
                lv = cur;
            } else {
                let mut l = cur;
                if let Some(rk) = rk {
                    if let Some(same) = stack.iter().find(|s| s.key == key) {
                        l = same.lv;
                    } else {
                        let mut par: Option<usize> = None;
                        for si in (0..stack.len()).rev() {
                            let c_ = cmp_keys(&stack[si].key, &key)?;
                            if matches!(c_, Some(c) if c < 0) {
                                par = Some(si);
                                break;
                            }
                            let s = &stack[si];
                            if s.key.fam == "L" && rk >= SUB && s.lv >= cur {
                                let first_eq = stack.iter().position(|x| x.key == s.key && x.lv == s.lv && x.face == s.face && x.ix == s.ix).unwrap();
                                if !stack[first_eq + 1..].iter().any(|x| rank(&x.key).is_some()) {
                                    let lo = ((s.ix + 1).max(0) as usize).min(items.len());
                                    let hi = (bix.max(0) as usize).min(items.len());
                                    let mut any = false;
                                    if lo < hi {
                                        for &x in &items[lo..hi] {
                                            let xp = is_t(&d.cx.ir, x, "p");
                                            if xp && d.is_cell(x) {
                                                continue;
                                            }
                                            if !xp || (!d.one(x)?.is_empty() && !d.is_h(x) && !d.is_cell(x)) {
                                                any = true;
                                                break;
                                            }
                                        }
                                    }
                                    if any {
                                        par = Some(si);
                                        break;
                                    }
                                }
                            }
                        }
                        if let Some(pi) = par {
                            if cur <= stack[pi].lv {
                                l = stack[pi].lv + 1;
                            }
                        }
                    }
                }
                lv = l;
            }
            while stack.last().map_or(false, |s| s.lv >= lv) {
                stack.pop();
            }
            stack.push(Ent { key, lv, face, ix: bix });
            lvl.insert(b, lv.min(6));
            if rk.is_none() && !face_lv.iter().any(|x| x.0 == face) {
                face_lv.push((face, lv));
            }
            continue;
        }
        let same: Option<i64> = if key.fam == "ctr" { stack.iter().find(|s| s.face == face && s.key.fam != "T").map(|s| s.lv) } else { stack.iter().find(|s| s.key == key).map(|s| s.lv) };
        let lv;
        if let Some(sl) = same {
            lv = sl;
            while stack.last().map_or(false, |s| s.lv > lv) {
                stack.pop();
            }
            if stack.last().map_or(false, |s| s.lv == lv) {
                stack.pop();
            }
        } else {
            loop {
                let Some(top) = stack.last() else { break };
                let c1 = cmp_keys(&top.key, &key)?;
                if c1.is_none() {
                    break;
                }
                let c2 = cmp_keys(&top.key, &key)?;
                if c2.unwrap() > 0 {
                    stack.pop();
                } else {
                    break;
                }
            }
            if matches!((rk, top_rank), (Some(r), Some(t)) if r <= 10 && r <= t) {
                while stack.last().map_or(false, |s| s.key.fam != "T") {
                    stack.pop();
                }
            } else if stack.last().map_or(false, |s| s.key.fam == "ctr" && s.face == face) && rk.is_some() {
                stack.pop();
            }
            lv = stack.last().map_or(base, |s| s.lv + 1);
        }
        stack.push(Ent { key, lv, face, ix: bix });
        lvl.insert(b, lv.min(6));
        if rk.is_none() && !face_lv.iter().any(|x| x.0 == face) {
            face_lv.push((face, lv));
        }
    }
    let mut n_new = 0i64;
    for &b in &cand {
        let Some(&nl) = lvl.get(&b) else { continue };
        let was: Val = if d.is_h(b) { d.cx.ir.get(b, LEVEL).cloned().unwrap_or(Val::None) } else { Val::Int(0) };
        if !d.cx.ir.eq(&was, &Val::Int(nl)) {
            if new.contains_key(&b) {
                d.cx.ir.pop(b, LIST);
                n_new += 1;
            }
            d.cx.ir.set(b, ROLE, vstr("heading"));
            d.cx.ir.set(b, LEVEL, Val::Int(nl));
        }
    }
    Ok(n_new)
}

pub fn title_lead(cx: &mut Cx, blocks: LId, body_sz: f64, body_bold: bool) -> R<i64> {
    let mut d = Dx { cx, body_sz, body_bold, one: HashMap::new() };
    let mut all = vec![];
    odt_walk(&d.cx.ir, blocks, &mut all)?;
    let paras: Vec<NId> = all.iter().copied().filter(|&b| is_t(&d.cx.ir, b, "p") && !d.is_cell(b)).collect();
    let heads: Vec<NId> = paras.iter().copied().filter(|&b| d.is_h(b)).collect();
    if heads.len() < 2 || heads.iter().any(|&b| d.cx.ir.gtruthy(b, sym("is_title"))) {
        return Ok(0);
    }
    let mut lvls = vec![];
    for &b in &heads {
        lvls.push(level_int(&d.cx.ir, b)?);
    }
    let minl = *lvls.iter().min().unwrap();
    if heads.iter().any(|&b| d.cx.ir.gtruthy(b, sym("_authlv"))) && minl > 1 {
        return Ok(0);
    }
    let h1 = lvls.iter().filter(|&&l| l == 1).count();
    if h1 < 2 || minl != 1 {
        return Ok(0);
    }
    let first_h = heads[0];
    let items: Vec<NId> = all.iter().copied().filter(|&b| tin(&d.cx.ir, b, &["p", "table", "figure", "multi"])).collect();
    let mut cand: Option<NId> = None;
    for &b in &items {
        if b == first_h {
            return Ok(0);
        }
        if !is_t(&d.cx.ir, b, "p") {
            continue;
        }
        if d.is_cell(b) || d.one(b)?.is_empty() {
            continue;
        }
        cand = Some(b);
        break;
    }
    let Some(cand) = cand else { return Ok(0) };
    let role_par = match d.cx.ir.get(cand, ROLE) {
        None => true,
        Some(Val::Str(s)) => &**s == "paragraph",
        _ => false,
    };
    if !role_par || d.cx.ir.gtruthy(cand, LIST) || d.cx.ir.gtruthy(cand, sym("_cover")) || d.cx.ir.gtruthy(cand, sym("_mast")) {
        return Ok(0);
    }
    let one = d.one(cand)?;
    let cue = d.cue(cand)?;
    let ol = one.chars().count();
    if !cue || d.has_nl(cand)? || ol > 120 || ol < 2 {
        return Ok(0);
    }
    if rx::is_search(dx(D::_END), &one)? || (rx::is_match(dx(D::_DATE), &one)? && ol <= 30) || rx::is_search(dx(D::_SIGN), &one)? || rx::is_search(dx(D::_FIELD), &one)? || rx::is_search(dx(D::_TOCTAIL), &one)? || parse(&one)?.is_some() {
        return Ok(0);
    }
    for (i, &b) in heads.iter().enumerate() {
        d.cx.ir.set(b, LEVEL, Val::Int((lvls[i] + 1).min(6)));
    }
    d.cx.ir.set(cand, ROLE, vstr("heading"));
    d.cx.ir.set(cand, LEVEL, Val::Int(1));
    Ok(1)
}

pub fn peer_runs(cx: &mut Cx, blocks: LId, minrun: i64) -> R<i64> {
    let mut d = Dx { cx, body_sz: 0.0, body_bold: false, one: HashMap::new() };
    let mut all = vec![];
    odt_walk(&d.cx.ir, blocks, &mut all)?;
    let mut items: Vec<NId> = vec![];
    for &b in &all {
        if tin(&d.cx.ir, b, &["p", "table", "figure", "multi"]) {
            if is_t(&d.cx.ir, b, "p") && d.one(b)?.is_empty() && !d.cx.ir.gtruthy(b, IN_CELL) {
                continue;
            }
            items.push(b);
        }
    }
    let is_h = |d: &Dx, b: NId| is_t(&d.cx.ir, b, "p") && d.is_h(b) && !d.is_cell(b);
    let (mut n, mut k) = (0i64, 0usize);
    while k < items.len() {
        if !is_h(&d, items[k]) {
            k += 1;
            continue;
        }
        let mut j = k;
        while j + 1 < items.len() && is_h(&d, items[j + 1]) && {
            let (a, b) = (d.cx.ir.get(items[j + 1], LEVEL).cloned(), d.cx.ir.get(items[k], LEVEL).cloned());
            d.cx.ir.eq(&a.unwrap(), &b.unwrap())
        } {
            j += 1;
        }
        let run: Vec<NId> = items[k..=j].to_vec();
        if run.len() as i64 >= minrun && !run.iter().any(|&b| d.cx.ir.gtruthy(b, sym("_authlv"))) {
            let mut np = 0usize;
            for &b in &run {
                let o = d.one(b)?;
                if parse(&o)?.is_some() {
                    np += 1;
                }
            }
            if np as f64 >= 0.6 * run.len() as f64 {
                for &b in &run {
                    d.cx.ir.set(b, ROLE, vstr("paragraph"));
                    d.cx.ir.pop(b, LEVEL);
                    n += 1;
                }
            }
        }
        k = j + 1;
    }
    Ok(n)
}

fn strv(s: &str) -> Val {
    vstr(s)
}
fn opt_str(s: Option<String>) -> Val {
    match s {
        Some(x) => Val::Str(Rc::from(x.as_str())),
        None => Val::None,
    }
}
fn text_arg(v: &Val) -> R<&str> {
    match v {
        Val::Str(s) => Ok(s),
        Val::None => Ok(""),
        _ => bail("text arg"),
    }
}
fn f_roman_val(_cx: &mut Cx, a: &[Val]) -> R<Val> {
    let Val::Str(s) = arg(a, 0)? else { return bail("roman_val arg") };
    Ok(match roman_val(s)? {
        Some(v) => Val::Int(v),
        None => Val::None,
    })
}
fn f_enum_core(cx: &mut Cx, a: &[Val]) -> R<Val> {
    let Val::Str(s) = arg(a, 0)? else { return bail("enum_core arg") };
    let r = enum_core(s)?;
    let vs: Vec<Val> = r.into_iter().map(|(t, v)| Val::Tuple(Rc::new(vec![strv(&t), Val::Int(v)]))).collect();
    Ok(Val::List(cx.ir.new_list(vs)))
}
fn prefix_node(cx: &mut Cx, p: &Prefix) -> Val {
    let types = |cx: &mut Cx, p: &Prefix| -> Val {
        let vs: Vec<Val> = p.types.iter().map(|(t, v)| Val::Tuple(Rc::new(vec![strv(t), Val::Int(*v)]))).collect();
        Val::List(cx.ir.new_list(vs))
    };
    let kind = |p: &Prefix| match p.shape {
        Shape::Wrap => "wrap",
        Shape::Glyph => "glyph",
        _ => "enum",
    };
    let val = match p.val {
        Some(v) => Val::Int(v),
        None => Val::None,
    };
    let mut items: Vec<(Sym, Val)> = vec![(sym("kind"), strv(kind(p)))];
    match p.shape {
        Shape::Wrap | Shape::Glyph => {
            items.push((sym("cls"), opt_str(p.cls.clone())));
            items.push((sym("raw"), strv(&p.raw)));
            items.push((sym("val"), val));
            items.push((sym("sep"), Val::Bool(p.sep)));
        }
        Shape::SelfEnum => {
            items.push((sym("cls"), opt_str(p.cls.clone())));
            items.push((sym("raw"), strv(&p.raw)));
            items.push((sym("val"), val));
            items.push((sym("sep"), Val::Bool(p.sep)));
            let t = types(cx, p);
            items.push((sym("types"), t));
        }
        Shape::Enum | Shape::Bare => {
            items.push((sym("cls"), Val::None));
            items.push((sym("style"), opt_str(p.style.clone())));
            items.push((sym("raw"), strv(&p.raw)));
            let t = types(cx, p);
            items.push((sym("types"), t));
            items.push((sym("val"), val));
            items.push((sym("sep"), Val::Bool(p.sep)));
            if p.shape == Shape::Bare {
                items.push((sym("bare"), Val::Bool(true)));
            }
        }
    }
    Val::Node(cx.ir.new_node(items))
}
fn f_parse_prefix(cx: &mut Cx, a: &[Val]) -> R<Val> {
    let t = text_arg(arg(a, 0)?)?;
    Ok(match parse_prefix(t)? {
        Some(p) => prefix_node(cx, &p),
        None => Val::None,
    })
}
fn f_item_class(cx: &mut Cx, a: &[Val]) -> R<Val> {
    let t = text_arg(arg(a, 0)?)?.to_string();
    let m = match a.get(1) {
        None | Some(Val::None) => String::new(),
        Some(Val::Str(s)) => s.to_string(),
        Some(v) => {
            if cx.ir.truthy(v) {
                return bail("marker arg");
            }
            String::new()
        }
    };
    let (c, v) = item_class(cx, &t, &m)?;
    Ok(Val::Tuple(Rc::new(vec![opt_str(c), v.map(Val::Int).unwrap_or(Val::None)])))
}
fn f_sections(cx: &mut Cx, a: &[Val]) -> R<Val> {
    let l = list_id(arg(a, 0)?)?;
    let secs = sections(&cx.ir, l)?;
    let mut out = vec![];
    for s in secs {
        out.push(Val::List(cx.ir.node_list(&s)));
    }
    Ok(Val::List(cx.ir.new_list(out)))
}
fn f_regular(cx: &mut Cx, a: &[Val]) -> R<Val> {
    if let Some(v) = a.get(1) {
        if cx.ir.truthy(v) {
            return bail("orph");
        }
    }
    let l = list_id(arg(a, 0)?)?;
    let ns = cx.ir.nodes_of(l)?;
    let mut items = vec![];
    for n in ns {
        let cls = cx.ir.req_str(n, sym("cls"))?;
        let optstr = |v: Option<&Val>| -> R<Option<Rc<str>>> {
            match v {
                Some(Val::Str(s)) => Ok(Some(s.clone())),
                Some(Val::None) => Ok(None),
                _ => bail("str|None"),
            }
        };
        let optint = |v: Option<&Val>| -> R<Option<i64>> {
            match v {
                Some(Val::Int(i)) => Ok(Some(*i)),
                Some(Val::None) => Ok(None),
                _ => bail("int|None"),
            }
        };
        let depth = cx.ir.req_int(n, sym("depth"))?;
        if depth < 0 {
            return bail("depth");
        }
        let pid = optint(cx.ir.get(n, sym("pid")))?;
        items.push(Item {
            b: n,
            cls: Rc::from(cls),
            val: optint(cx.ir.get(n, sym("val")))?,
            scope: cx.ir.req_int(n, sym("scope"))?,
            depth: depth as usize,
            run: 0,
            lv0: 0,
            hang: false,
            pcls: optstr(cx.ir.get(n, sym("pcls")))?,
            pid: pid.map(|x| x as u64),
            plv0: None,
            phang: false,
        });
        if let Some(p) = pid {
            if p < 0 {
                return bail("pid");
            }
        }
    }
    if items.is_empty() {
        return bail("ZeroDivision");
    }
    let (r, d, p, e, n, k) = regular(&items);
    Ok(Val::Tuple(Rc::new(vec![Val::Float(r), Val::Float(d), Val::Float(p), Val::Float(e), Val::Int(n as i64), Val::Int(k as i64)])))
}
fn f_ladder_depth(cx: &mut Cx, a: &[Val]) -> R<Val> {
    let l = list_id(arg(a, 0)?)?;
    let fire = cx.ir.truthy(arg(a, 1)?);
    let flat = cx.ir.truthy(arg(a, 2)?);
    Ok(Val::Int(ladder_depth(cx, l, fire, flat)?))
}
fn f_parse(_cx: &mut Cx, a: &[Val]) -> R<Val> {
    let Val::Str(s) = arg(a, 0)? else { return bail("parse arg") };
    Ok(match parse(s)? {
        Some((f, n, r)) => Val::Tuple(Rc::new(vec![strv(f), n.map(Val::Int).unwrap_or(Val::None), strv(&r)])),
        None => Val::None,
    })
}
fn f_one(cx: &mut Cx, a: &[Val]) -> R<Val> {
    let b = node(arg(a, 0)?)?;
    Ok(strv(&one_of(&cx.ir, b)?))
}
fn f_title_like(_cx: &mut Cx, a: &[Val]) -> R<Val> {
    let Val::Str(s) = arg(a, 0)? else { return bail("title_like arg") };
    let strict = match a.get(2) {
        None => false,
        Some(Val::Bool(b)) => *b,
        _ => return bail("strict"),
    };
    Ok(Val::Bool(title_like(s, strict)?))
}
fn f_run(cx: &mut Cx, a: &[Val]) -> R<Val> {
    let l = list_id(arg(a, 0)?)?;
    let sz = numf(arg(a, 1)?)?;
    let bold = match arg(a, 2)? {
        Val::Bool(b) => *b,
        _ => return bail("body_bold"),
    };
    Ok(Val::Int(run(cx, l, sz, bold)?))
}
fn f_title_lead(cx: &mut Cx, a: &[Val]) -> R<Val> {
    let l = list_id(arg(a, 0)?)?;
    let sz = numf(arg(a, 1)?)?;
    let bold = match arg(a, 2)? {
        Val::Bool(b) => *b,
        _ => return bail("body_bold"),
    };
    Ok(Val::Int(title_lead(cx, l, sz, bold)?))
}
fn f_peer_runs(cx: &mut Cx, a: &[Val]) -> R<Val> {
    let l = list_id(arg(a, 0)?)?;
    let m = match a.get(1) {
        None => 3,
        Some(Val::Int(i)) => *i,
        _ => return bail("minrun"),
    };
    Ok(Val::Int(peer_runs(cx, l, m)?))
}
fn f_norm_face(cx: &mut Cx, a: &[Val]) -> R<Val> {
    let b = node(arg(a, 0)?)?;
    let f = norm_face(&cx.ir, b, numf(arg(a, 1)?)?)?;
    Ok(Val::Tuple(Rc::new(vec![Val::Float(f.0), Val::Bool(f.1), Val::Bool(f.2)])))
}

fn static_fam(s: &str) -> R<&'static str> {
    for (n, _) in RANKS {
        if *n == s {
            return Ok(n);
        }
    }
    for n in ["T", "L", "ctr", "box"] {
        if n == s {
            return Ok(n);
        }
    }
    bail("unknown family")
}
fn key_from_val(ir: &Ir, v: &Val) -> R<Key> {
    let Val::Tuple(t) = v else { return bail("key type") };
    if t.len() == 2 {
        let Val::Str(f) = &t[0] else { return bail("key fam") };
        if &**f != "ctr" || !matches!(t[1], Val::Int(0)) {
            return bail("2-tuple key");
        }
        return Ok(Key { fam: "ctr", lvl: 0, inst: Inst::None, two: true });
    }
    if t.len() != 3 {
        return bail("key len");
    }
    let Val::Str(f) = &t[0] else { return bail("key fam") };
    let lvl = match &t[1] {
        Val::Int(i) => *i,
        _ => return bail("key lvl"),
    };
    let inst = match &t[2] {
        Val::None => Inst::None,
        Val::Int(i) => Inst::Int(*i),
        Val::Str(s) => Inst::Str(s.clone()),
        _ => return bail("key inst"),
    };
    let _ = ir;
    Ok(Key { fam: static_fam(f)?, lvl, inst, two: false })
}
fn f_ko(_cx: &mut Cx, a: &[Val]) -> R<Val> {
    let Val::Str(s) = arg(a, 0)? else { return bail("ko arg") };
    Ok(Val::Bool(ko(s)))
}
fn f_rank(cx: &mut Cx, a: &[Val]) -> R<Val> {
    let k = key_from_val(&cx.ir, arg(a, 0)?)?;
    Ok(rank(&k).map(Val::Int).unwrap_or(Val::None))
}
fn f_cmp(cx: &mut Cx, a: &[Val]) -> R<Val> {
    let (x, y) = (key_from_val(&cx.ir, arg(a, 0)?)?, key_from_val(&cx.ir, arg(a, 1)?)?);
    Ok(cmp_keys(&x, &y)?.map(Val::Int).unwrap_or(Val::None))
}
fn f_key(cx: &mut Cx, a: &[Val]) -> R<Val> {
    let b = node(arg(a, 0)?)?;
    let Val::Str(f) = arg(a, 1)? else { return bail("key fam arg") };
    let k = key_of(&cx.ir, b, static_fam(f)?)?;
    let inst = match &k.inst {
        Inst::None => Val::None,
        Inst::Int(i) => Val::Int(*i),
        Inst::Str(s) => Val::Str(s.clone()),
    };
    Ok(Val::Tuple(Rc::new(vec![strv(k.fam), Val::Int(k.lvl), inst])))
}
fn f_is_cell(cx: &mut Cx, a: &[Val]) -> R<Val> {
    let b = node(arg(a, 0)?)?;
    Ok(Val::Bool(cx.ir.gtruthy(b, IN_CELL)))
}

pub const FNS: &[(&str, F)] = &[
    ("ladder.roman_val", f_roman_val),
    ("ladder._enum_core", f_enum_core),
    ("ladder.parse_prefix", f_parse_prefix),
    ("ladder.item_class", f_item_class),
    ("ladder._sections", f_sections),
    ("ladder._regular", f_regular),
    ("ladder.ladder_depth", f_ladder_depth),
    ("dxrecall.parse", f_parse),
    ("dxrecall._one", f_one),
    ("dxrecall.title_like", f_title_like),
    ("dxrecall._norm_face", f_norm_face),
    ("dxrecall._ko", f_ko),
    ("dxrecall._rank", f_rank),
    ("dxrecall._cmp", f_cmp),
    ("dxrecall._key", f_key),
    ("dxrecall._is_cell", f_is_cell),
    ("dxrecall.run", f_run),
    ("dxrecall.title_lead", f_title_lead),
    ("dxrecall.peer_runs", f_peer_runs),
];

pub(super) fn rsub(r: Rx, s: &str, repl: &str) -> R<String> {
    let re = get_re(r)?;
    let chars: Vec<char> = s.chars().collect();
    let mut out = String::new();
    let (mut pos, mut last) = (0usize, 0usize);
    while pos <= chars.len() {
        match re.exec(&chars, pos, Mode::Search, false).map_err(|_| Bail("regex step limit".into()))? {
            Some(c) => {
                let (a, b) = (c[0] as usize, c[1] as usize);
                if a == b {
                    return bail("empty match in sub");
                }
                out.extend(&chars[last..a]);
                out.push_str(repl);
                last = b;
                pos = b;
            }
            None => break,
        }
    }
    out.extend(&chars[last.min(chars.len())..]);
    Ok(out)
}

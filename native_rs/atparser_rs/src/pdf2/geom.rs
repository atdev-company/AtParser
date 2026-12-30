// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use super::h::*;
use super::pyre;
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

pub fn area(b: &Bb) -> f64 {
    let w = b[2] - b[0];
    let h = b[3] - b[1];
    (if w > 0.0 { w } else { 0.0 }) * (if h > 0.0 { h } else { 0.0 })
}
pub fn inter_area(a: &Bb, b: &Bb) -> f64 {
    let w = (if b[2] < a[2] { b[2] } else { a[2] }) - (if b[0] > a[0] { b[0] } else { a[0] });
    let h = (if b[3] < a[3] { b[3] } else { a[3] }) - (if b[1] > a[1] { b[1] } else { a[1] });
    (if w > 0.0 { w } else { 0.0 }) * (if h > 0.0 { h } else { 0.0 })
}
pub fn union_all(bs: &[Bb]) -> Option<Bb> {
    if bs.is_empty() {
        return None;
    }
    let mut r = bs[0];
    for b in &bs[1..] {
        if b[0] < r[0] { r[0] = b[0] }
        if b[1] < r[1] { r[1] = b[1] }
        if b[2] > r[2] { r[2] = b[2] }
        if b[3] > r[3] { r[3] = b[3] }
    }
    Some(r)
}
pub fn expand(b: &Bb, d: f64) -> Bb {
    [b[0] - d, b[1] - d, b[2] + d, b[3] + d]
}
pub fn contains_pt(b: &Bb, p: (f64, f64), tol: f64) -> bool {
    b[0] - tol <= p.0 && p.0 <= b[2] + tol && b[1] - tol <= p.1 && p.1 <= b[3] + tol
}
pub fn contains(o: &Bb, i: &Bb, tol: f64) -> bool {
    o[0] - tol <= i[0] && o[1] - tol <= i[1] && i[2] <= o[2] + tol && i[3] <= o[3] + tol
}
pub fn frac_inside(inner: &Bb, outer: &Bb) -> f64 {
    let w = inner[2] - inner[0];
    let h = inner[3] - inner[1];
    let a = (if w > 0.0 { w } else { 0.0 }) * (if h > 0.0 { h } else { 0.0 });
    if a <= 0.0 {
        let c = ((inner[0] + inner[2]) / 2.0, (inner[1] + inner[3]) / 2.0);
        return if contains_pt(outer, c, 0.0) { 1.0 } else { 0.0 };
    }
    inter_area(inner, outer) / a
}
pub fn v_overlap(a: &Bb, b: &Bb) -> f64 {
    pmin(a[3], b[3]) - pmax(a[1], b[1])
}
pub fn h_overlap(a: &Bb, b: &Bb) -> f64 {
    pmin(a[2], b[2]) - pmax(a[0], b[0])
}

pub fn is_hangul(c: char) -> bool {
    ('가'..='힣').contains(&c) || ('ㄱ'..='ㆎ').contains(&c)
}
pub fn is_hangul_s(s: &str) -> bool {
    s.chars().next().map_or(false, is_hangul)
}

pub fn font_is_bold(f: &str) -> bool {
    if f.is_empty() {
        return false;
    }
    let name = match f.split_once('+') {
        Some((_, r)) => r,
        None => f,
    };
    let cs = pyre::chars(name);
    pyre::get(r"(bold|black|heavy|semibold|demibold|extrabold|ultrabold|[-,_ ](bd|b|hv|eb|sb)$)", true).search_from(&cs, 0).is_some()
}
pub fn clean_font(f: &str) -> String {
    match f.split_once('+') {
        Some((_, r)) => r.to_string(),
        None => f.to_string(),
    }
}

pub struct Cfg {
    pub flags: HashMap<String, bool>,
    pub flags163: HashMap<String, bool>,
    pub bullet: String,
    pub jamo: bool,
    pub list_re: Rc<pyre::Re>,
    pub glue: bool,
}
thread_local! {
    pub static CFG: RefCell<Option<Rc<Cfg>>> = RefCell::new(None);
}
pub fn cfg() -> Rc<Cfg> {
    CFG.with(|c| c.borrow().clone().expect("cfg not set"))
}
pub fn hc(name: &str) -> bool {
    *cfg().flags.get(name).unwrap_or_else(|| panic!("flag {}", name))
}
pub fn hc163(name: &str) -> bool {
    *cfg().flags163.get(name).unwrap_or_else(|| panic!("flag163 {}", name))
}
pub fn re_escape(s: &str) -> String {
    let mut o = String::new();
    for c in s.chars() {
        if ".^$*+?{}[]\\|()-#&~ \t\n\r\x0b\x0c".contains(c) {
            o.push('\\');
        }
        o.push(c);
    }
    o
}
pub fn set_cfg(flags: HashMap<String, bool>, flags163: HashMap<String, bool>, bullet: String, jamo: bool, list_pat: &str) {
    let re = Rc::new(pyre::Re::new(list_pat, false));
    let glue = flags.get("pdfgluemark").copied().unwrap_or(true);
    CFG.with(|c| *c.borrow_mut() = Some(Rc::new(Cfg { flags, flags163, bullet, jamo, list_re: re, glue })));
}
pub fn is_bullet_char(ch: char) -> bool {
    cfg().bullet.contains(ch) || is_pua(ch)
}
pub fn is_pua(c: char) -> bool {
    ('\u{e000}'..='\u{f8ff}').contains(&c)
}

pub fn list_marker(text: &str) -> Option<String> {
    let t = lstrip(text);
    if let Some(c0) = t.chars().next() {
        if is_pua(c0) && !strip(&t[c0.len_utf8()..]).is_empty() {
            return Some(c0.to_string());
        }
    }
    let cs = pyre::chars(text);
    let c = cfg();
    let m = c.list_re.match_at(&cs, 0)?;
    let mk = m.group(1).unwrap();
    let end = m.end();
    if c.jamo && mk == "ㅇ" {
        match cs.get(end) {
            Some(' ') | Some('\t') | Some('\u{a0}') => {}
            _ => return None,
        }
    }
    let rest: String = cs[end..].iter().collect();
    if mk.chars().next().map_or(false, isdecimal_c) && rest.chars().next().map_or(false, isdecimal_c) {
        return None;
    }
    if (mk == "-" || mk == "–" || mk == "−") && pyre::is_match(r"^\.?\d", &rest) {
        return None;
    }
    Some(mk)
}
pub fn item_marker(text: &str) -> Option<String> {
    let mk = list_marker(text)?;
    let a = pyre::sub(r"\s+", "", text);
    let b = pyre::sub(r"\s+", "", &mk);
    if csl(&a, clen(&b) as i64, None).is_empty() {
        return None;
    }
    Some(mk)
}
pub fn marker_kind(mk: &str) -> Option<String> {
    let c0 = mk.chars().next()?;
    if is_bullet_char(c0) {
        return Some(format!("bullet:{}", c0));
    }
    let last = mk.chars().last().unwrap();
    if isdecimal_c(c0) {
        return Some(format!("num{}", last));
    }
    if c0 == '(' {
        let c1 = mk.chars().nth(1);
        if c1.map_or(false, isdecimal_c) {
            return Some("pnum".into());
        }
        if c1.map_or(false, |c| "가나다라마바사아자차카타파하".contains(c)) {
            return Some("phan".into());
        }
        return Some("plat".into());
    }
    let o = c0 as u32;
    if (0x2460..=0x2473).contains(&o) || (0x3251..=0x325f).contains(&o) || (0x32b1..=0x32bf).contains(&o) {
        return Some("circ".into());
    }
    if (0x3260..=0x327f).contains(&o) {
        return Some("circhan".into());
    }
    if (0x2474..=0x2487).contains(&o) {
        return Some("pnum".into());
    }
    if "가나다라마바사아자차카타파하".contains(c0) {
        return Some(format!("han{}", last));
    }
    if ('ⅰ'..='ⅿ').contains(&c0) || ('Ⅰ'..='Ⅿ').contains(&c0) {
        return Some("roman".into());
    }
    Some(format!("lat{}", last))
}

pub const NUMBERING: &[(&str, &str)] = &[
    ("part", r"^\s*제\s*\d+\s*편"),
    ("chapter", r"^\s*제\s*\d+\s*장"),
    ("section", r"^\s*제\s*\d+\s*절"),
    ("subsec", r"^\s*제\s*\d+\s*관"),
    ("article", r"^\s*제\s*\d+\s*조(의\s*\d+)?\s*[(\[【<「]"),
    ("article", r"^\s*제\s*\d+\s*조(의\s*\d+)?\s"),
    ("roman", r"^\s*[ⅠⅡⅢⅣⅤⅥⅦⅧⅨⅩ]+[.\s]"),
    ("chapnum", r"^\s*(chapter|part)\s+\d+"),
    ("d3", r"^\s*\d+\.\d+\.\d+\.?\s"),
    ("d2", r"^\s*\d+\.\d+\.?\s"),
    ("d1", r"^\s*\d+\.\s"),
    ("dpar", r"^\s*\d+\)\s"),
    ("pnum", r"^\s*\(\d+\)\s?"),
    ("han", r"^\s*[가나다라마바사아자차카타파하]\.\s"),
    ("phan", r"^\s*\(?[가나다라마바사아자차카타파하]\)\s"),
    ("circ", r"^\s*[①-⑳]"),
];
pub const NUM_RANK_ORDER: &[&str] = &["part", "chapter", "section", "subsec", "chapnum", "roman", "d1", "article", "d2", "d3", "dpar", "pnum", "han", "phan", "circ"];
pub fn num_rank(k: &str) -> usize {
    NUM_RANK_ORDER.iter().position(|x| *x == k).unwrap()
}
pub fn num_family(k: &str) -> &'static str {
    match k {
        "part" | "chapter" | "section" | "subsec" | "article" => "ko",
        "chapnum" => "en",
        "roman" => "roman",
        "d1" | "d2" | "d3" => "dec",
        "dpar" | "pnum" => "par",
        "han" | "phan" => "han",
        "circ" => "circ",
        _ => panic!("NUM_FAMILY {}", k),
    }
}
pub fn numbering_kind(text: &str) -> Option<&'static str> {
    let cs = pyre::chars(text);
    let glue = cfg().glue;
    for (k, p) in NUMBERING {
        let ic = *k == "chapnum";
        let p: &str = if glue && *k == "d1" { r"^\s*(?:\d+\.\s|\d{1,2}\.(?=[가-힣]))" } else { p };
        if pyre::get(p, ic).match_at(&cs, 0).is_some() {
            return Some(k);
        }
    }
    None
}

const CAPTION_KW: &str = r"(?:그림|표|도표|사진|차트|Figure|Fig\.|Table|Chart|Exhibit)";
pub fn caption_re_match(text: &str) -> bool {
    let p = format!(
        r"^\s*(?:[<\[〈【(]\s*)?{}\s*(?:\d+|[Ⅰ-Ⅻ]+|(?-i:[IVX]+(?![A-Za-z])))(?:[.\-]\d+)*(?:\s*[.:)\]】>〉\-–—|]|\s+(?!(?-i:[a-z]))|\s*$)",
        CAPTION_KW
    );
    pyre::is_match_i(&p, text)
}
pub fn caption_open_match(text: &str) -> bool {
    pyre::is_match(r"^\s*[<\[〈【(]", text)
}
pub fn caption_close_match(text: &str) -> bool {
    let p = format!(r"^[^<\[〈【()\]】>〉]*?{}\s*\d+\s*[\]】>〉)]", CAPTION_KW);
    pyre::is_match_i(&p, text)
}
pub fn caption_mark_match(text: &str) -> bool {
    pyre::is_match(r"^\s*[●○◦■□▪▶▷•·<\[〈【]", text)
}
pub const DOTS: &str = "\u{b7}\u{30fb}\u{ff65}\u{318d}\u{2027}\u{2219}";
pub fn dot_wrap(first: &str, prev: &str, text: &str, on: bool) -> bool {
    let (t, p) = (super::h::lstrip(text), super::h::rstrip(prev));
    let mut c = t.chars();
    let (Some(d), Some(n), Some(l)) = (c.next(), c.next(), p.chars().last()) else { return false };
    if !on || !DOTS.contains(d) || super::h::lstrip(first).chars().next() == Some(d) {
        return false;
    }
    (super::h::isalnum(l) || ")]*\u{201d}\u{2019}\u{ff63}'".contains(l)) && (!super::h::isspace(n) || p.contains(&format!(" {} ", d)))
}
pub fn is_caption_text(text: &str) -> bool {
    caption_re_match(text) && !caption_close_match(text)
}
pub fn pagenum_match(text: &str) -> bool {
    pyre::is_match_i(r"^\s*[-–—|·\s]*((page|p\.)\s*)?[\divxlcIVXLC]{1,5}(\s*(/|of)\s*\d{1,5})?[-–—|·\s]*$", text)
}
pub fn norm_sig(text: &str) -> String {
    let t = pyre::sub(r"\s+", "", text);
    pyre::sub(r"\d+", "#", &t)
}

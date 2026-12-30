// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use crate::bail;
use crate::util::*;
use super::fxml::*;
use std::cell::RefCell;
use std::rc::Rc;
use crate::tir::rx::FxMap as HashMap;

#[derive(Clone, Debug)]
pub struct RS {
    pub size: f64,
    pub bold: bool,
    pub italic: bool,
    pub color: Rc<str>,
    pub font: Rc<str>,
    pub valign: Option<String>,
    pub raise: i64,
    pub hidden: bool,
    pub caps: bool,
    pub small_caps: bool,
}
impl RS {
    pub fn default_r() -> RS {
        RS { size: 10.0, bold: false, italic: false, color: "#000000".into(), font: Rc::from(""), valign: None, raise: 0, hidden: false, caps: false, small_caps: false }
    }
}
fn on(el: Option<N>) -> bool {
    match el {
        None => false,
        Some(_) => !matches!(attr(el, "val"), Some("0") | Some("false") | Some("off")),
    }
}
pub fn rpr(rp: Option<N>, base: &mut RS) -> R<()> {
    let rp = match rp {
        None => return Ok(()),
        Some(r) => r,
    };
    let mut props = [None; 10];
    for c in rp.children().filter(|c| c.is_element()) {
        let i = match ln(c) {
            "sz" => 0,
            "b" => 1,
            "i" => 2,
            "color" => 3,
            "rFonts" => 4,
            "vertAlign" => 5,
            "position" => 6,
            "vanish" => 7,
            "caps" => 8,
            "smallCaps" => 9,
            _ => continue,
        };
        props[i].get_or_insert(c);
    }
    if let Some(sz) = props[0] {
        if let Some(v) = attr(Some(sz), "val") {
            if !v.is_empty() {
                if let Some(i) = py_int(v)? {
                    base.size = i as f64 / 2.0;
                }
            }
        }
    }
    if let Some(b) = props[1] {
        base.bold = on(Some(b));
    }
    if let Some(i) = props[2] {
        base.italic = on(Some(i));
    }
    if let Some(c) = props[3] {
        if let Some(v) = attr(Some(c), "val") {
            if !v.is_empty() && v != "auto" {
                base.color = Rc::from(format!("#{}", v));
            }
        }
    }
    if let Some(f) = props[4] {
        let fv = attr(Some(f), "eastAsia").filter(|x| !x.is_empty()).or(attr(Some(f), "ascii").filter(|x| !x.is_empty())).or(attr(Some(f), "hAnsi").filter(|x| !x.is_empty()));
        if let Some(x) = fv {
            base.font = Rc::from(x);
        }
    }
    if let Some(va) = props[5] {
        base.valign = attr(Some(va), "val").map(|x| x.to_string());
    }
    if let Some(pos) = props[6] {
        let v = attr_or(Some(pos), "val", "0");
        if isdigit(v.trim_start_matches('-'))? {
            match py_int(v)? {
                Some(x) => base.raise = x,
                None => bail!("position-int"),
            }
        }
    }
    if let Some(v) = props[7] {
        base.hidden = on(Some(v));
    }
    if let Some(e) = props[8] {
        base.caps = on(Some(e));
    }
    if let Some(e) = props[9] {
        base.small_caps = on(Some(e));
    }
    Ok(())
}

pub struct StyleDef<'a> {
    pub typ: Option<String>,
    pub name: Option<String>,
    pub based: Option<String>,
    pub rpr: Option<N<'a>>,
    pub ppr: Option<N<'a>>,
    pub tbl_borders: Option<N<'a>>,
}
pub struct Styles<'a> {
    pub st: HashMap<Option<String>, StyleDef<'a>>,
    pub default_r: RS,
    pub default_para: Option<String>,
    cache: RefCell<HashMap<Option<String>, HashMap<Option<String>, RS>>>,
}
impl<'a> Styles<'a> {
    pub fn new(root: Option<N<'a>>) -> R<Styles<'a>> {
        let mut s = Styles { st: HashMap::default(), default_r: RS::default_r(), default_para: None, cache: RefCell::new(HashMap::default()) };
        let root = match root {
            None => return Ok(s),
            Some(r) => r,
        };
        if let Some(dd) = desc(Some(root), "docDefaults") {
            let rp = desc(Some(dd), "rPr");
            let mut b = s.default_r.clone();
            rpr(rp, &mut b)?;
            s.default_r = b;
        }
        for st in children(Some(root), "style") {
            let sid = attr(Some(st), "styleId").map(|x| x.to_string());
            let nm = child(Some(st), "name");
            let typ = attr(Some(st), "type").map(|x| x.to_string());
            let name = if nm.is_some() { attr(nm, "val").map(|x| x.to_string()).or(sid.clone()) } else { sid.clone() };
            let tblpr = child(Some(st), "tblPr");
            let d = StyleDef {
                typ: typ.clone(),
                name,
                based: attr(child(Some(st), "basedOn"), "val").map(|x| x.to_string()),
                rpr: child(Some(st), "rPr"),
                ppr: child(Some(st), "pPr"),
                tbl_borders: if tblpr.is_some() { desc(tblpr, "tblBorders") } else { None },
            };
            s.st.insert(sid.clone(), d);
            if typ.as_deref() == Some("paragraph") && matches!(attr(Some(st), "default"), Some("1") | Some("true")) {
                s.default_para = sid;
            }
        }
        Ok(s)
    }
    pub fn chain(&self, sid: &Option<String>) -> Vec<&StyleDef<'a>> {
        let mut out: Vec<&StyleDef<'a>> = Vec::new();
        let mut cur = sid;
        while cur.as_ref().is_some_and(|s| !s.is_empty()) {
            let Some(d) = self.st.get(cur) else { break };
            if out.iter().any(|&prev| std::ptr::eq::<StyleDef>(prev, d)) { break; }
            out.push(d);
            cur = &d.based;
        }
        out.reverse();
        out
    }
    pub fn run_style(&self, psid: &Option<String>, rsid: &Option<String>) -> R<RS> {
        if let Some(r) = self.cache.borrow().get(psid).and_then(|row| row.get(rsid)) {
            return Ok(r.clone());
        }
        let mut d = self.default_r.clone();
        for s in self.chain(psid) {
            rpr(s.rpr, &mut d)?;
        }
        for s in self.chain(rsid) {
            rpr(s.rpr, &mut d)?;
        }
        self.cache.borrow_mut().entry(psid.clone()).or_default().insert(rsid.clone(), d.clone());
        Ok(d)
    }
    pub fn para_prop(&self, psid: &Option<String>, name: &str) -> Option<N<'a>> {
        let mut cur = psid;
        for _ in 0..self.st.len() {
            if cur.as_deref()?.is_empty() { break; }
            let s = self.st.get(cur)?;
            if let Some(c) = child(s.ppr, name) { return Some(c); }
            if &s.based == cur { break; }
            cur = &s.based;
        }
        None
    }
    pub fn table_borders(&self, sid: &Option<String>) -> Option<N<'a>> {
        for s in self.chain(sid).into_iter().rev() {
            if s.tbl_borders.is_some() {
                return s.tbl_borders;
            }
        }
        None
    }
    pub fn name(&self, sid: &Option<String>) -> String {
        match self.st.get(sid) {
            Some(d) => d.name.clone().unwrap_or_default(),
            None => String::new(),
        }
    }
}

pub struct Lvl {
    pub fmt: String,
    pub text: String,
    pub start: i64,
    pub left: i64,
}
pub struct AbsNum {
    pub lvls: HashMap<i64, Lvl>,
}
pub struct Num {
    pub abs: Option<String>,
    pub ov: Vec<(i64, i64)>,
}
pub struct Numbering {
    pub abs: HashMap<Option<String>, AbsNum>,
    pub num: HashMap<Option<String>, Num>,
    cnt: HashMap<Option<String>, Vec<(i64, i64)>>,
    last_num: HashMap<Option<String>, Option<String>>,
}
pub fn n_int(s: &str, d: i64, docxfloat: bool) -> R<i64> {
    match py_int(s)? {
        Some(v) => Ok(v),
        None => {
            if !docxfloat {
                bail!("n-valueerror");
            }
            py_int_via_float(s, d)
        }
    }
}
impl Numbering {
    pub fn new(root: Option<N>, docxfloat: bool) -> R<Numbering> {
        let mut nb = Numbering { abs: HashMap::default(), num: HashMap::default(), cnt: HashMap::default(), last_num: HashMap::default() };
        let root = match root {
            None => return Ok(nb),
            Some(r) => r,
        };
        for a in children(Some(root), "abstractNum") {
            let mut lv: HashMap<i64, Lvl> = HashMap::default();
            for l in children(Some(a), "lvl") {
                let il = n_int(attr_or(Some(l), "ilvl", "0"), 0, docxfloat)?;
                let ind = desc(child(Some(l), "pPr"), "ind");
                let start_s = attr_or(child(Some(l), "start"), "val", "1");
                let start = if start_s.is_empty() { 1 } else { n_int(start_s, 1, docxfloat)? };
                let left = if ind.is_some() {
                    let inner = attr_or(ind, "start", "0");
                    let v = match attr(ind, "left") {
                        Some(x) => x,
                        None => inner,
                    };
                    if v.is_empty() { 0 } else { n_int(v, 0, docxfloat)? }
                } else {
                    0
                };
                lv.insert(il, Lvl { fmt: attr_or(child(Some(l), "numFmt"), "val", "decimal").to_string(), text: attr_or(child(Some(l), "lvlText"), "val", "").to_string(), start, left });
            }
            nb.abs.insert(attr(Some(a), "abstractNumId").map(|x| x.to_string()), AbsNum { lvls: lv });
        }
        for n in children(Some(root), "num") {
            let mut ov: Vec<(i64, i64)> = Vec::new();
            for o in children(Some(n), "lvlOverride") {
                if let Some(so) = child(Some(o), "startOverride") {
                    let k = n_int(attr_or(Some(o), "ilvl", "0"), 0, docxfloat)?;
                    let v = n_int(attr_or(Some(so), "val", "1"), 1, docxfloat)?;
                    if let Some(e) = ov.iter_mut().find(|e| e.0 == k) {
                        e.1 = v;
                    } else {
                        ov.push((k, v));
                    }
                }
            }
            nb.num.insert(attr(Some(n), "numId").map(|x| x.to_string()), Num { abs: attr(child(Some(n), "abstractNumId"), "val").map(|x| x.to_string()), ov });
        }
        Ok(nb)
    }
    fn level(&self, num_id: &str, ilvl: i64) -> Option<(&Num, &Lvl)> {
        let n = self.num.get(&Some(num_id.to_string()))?;
        let a = self.abs.get(&n.abs)?;
        let l = a.lvls.get(&ilvl)?;
        Some((n, l))
    }
    pub fn label(&mut self, num_id: &str, ilvl: i64) -> R<(String, bool, i64)> {
        let (absid, ov, lv_fmt, lv_text, lv_start, lv_left) = match self.level(num_id, ilvl) {
            None => return Ok((String::new(), false, 0)),
            Some((n, l)) => (n.abs.clone(), n.ov.clone(), l.fmt.clone(), l.text.clone(), l.start, l.left),
        };
        let cnt = self.cnt.entry(absid.clone()).or_default();
        let last = self.last_num.get(&absid).cloned();
        let cur = Some(num_id.to_string());
        if last.as_ref() != Some(&cur) {
            self.last_num.insert(absid.clone(), cur.clone());
            if last.is_some() && !ov.is_empty() {
                for (k, v) in ov.iter() {
                    set_cnt(cnt, *k, v - 1);
                    cnt.retain(|e| e.0 <= *k);
                }
            }
        }
        if !cnt.iter().any(|e| e.0 == ilvl) {
            let base = ov.iter().find(|e| e.0 == ilvl).map(|e| e.1).unwrap_or(lv_start);
            set_cnt(cnt, ilvl, base - 1);
        }
        for e in cnt.iter_mut() {
            if e.0 == ilvl {
                e.1 += 1;
            }
        }
        cnt.retain(|e| e.0 <= ilvl);
        if lv_fmt == "bullet" {
            let ch: String = if lv_text.is_empty() { "•".to_string() } else { lv_text.clone() };
            let c0 = ch.chars().next().unwrap();
            let out = if strip(&ch).is_empty() || (c0 as u32) >= 0xF000 { "•".to_string() } else { ch };
            return Ok((out, true, lv_left));
        }
        let a = &self.abs[&absid].lvls;
        if has_exotic_digit(&lv_text) {
            bail!("lvltext-unicode-digit");
        }
        let cs: Vec<char> = lv_text.chars().collect();
        let mut out = String::new();
        let mut i = 0;
        while i < cs.len() {
            if cs[i] == '%' && i + 1 < cs.len() && cs[i + 1].is_ascii_digit() {
                let k = cs[i + 1].to_digit(10).unwrap() as i64 - 1;
                let (l2fmt, l2start) = match a.get(&k) {
                    Some(l) => (l.fmt.as_str(), l.start),
                    None => (lv_fmt.as_str(), lv_start),
                };
                let v = cnt.iter().find(|e| e.0 == k).map(|e| e.1).unwrap_or(l2start);
                out.push_str(&numfmt_fmt(v, docx_numfmt(l2fmt))?);
                i += 2;
            } else {
                out.push(cs[i]);
                i += 1;
            }
        }
        Ok((out, false, lv_left))
    }
}
fn set_cnt(cnt: &mut Vec<(i64, i64)>, k: i64, v: i64) {
    if let Some(e) = cnt.iter_mut().find(|e| e.0 == k) {
        e.1 = v;
    } else {
        cnt.push((k, v));
    }
}
fn docx_numfmt(f: &str) -> &'static str {
    match f {
        "decimal" => "DIGIT",
        "upperRoman" => "ROMAN_CAPITAL",
        "lowerRoman" => "ROMAN_SMALL",
        "upperLetter" => "LATIN_CAPITAL",
        "lowerLetter" => "LATIN_SMALL",
        "ganada" => "HANGUL_SYLLABLE",
        "chosung" => "HANGUL_JAMO",
        "decimalEnclosedCircle" => "CIRCLED_DIGIT",
        "koreanDigital" => "KOREAN_DIGITAL",
        "koreanCounting" => "KOREAN_COUNTING",
        "koreanLegal" => "KOREAN_COUNTING",
        "koreanDigital2" => "KOREAN_DIGITAL",
        "ideographDigital" => "IDEOGRAPH",
        "decimalZero" => "DIGIT",
        "none" => "NONE",
        "bullet" => "BULLET",
        _ => "DIGIT",
    }
}
const HANGUL: &str = "가나다라마바사아자차카타파하";
const JAMO: &str = "ㄱㄴㄷㄹㅁㅂㅅㅇㅈㅊㅋㅌㅍㅎ";
const IDEO: &str = "一二三四五六七八九十";
const CIRCLED: &str = "①②③④⑤⑥⑦⑧⑨⑩⑪⑫⑬⑭⑮⑯⑰⑱⑲⑳";
fn roman(mut n: i64) -> String {
    let vals: [(i64, &str); 13] = [(1000, "M"), (900, "CM"), (500, "D"), (400, "CD"), (100, "C"), (90, "XC"), (50, "L"), (40, "XL"), (10, "X"), (9, "IX"), (5, "V"), (4, "IV"), (1, "I")];
    let mut out = String::new();
    for (v, s) in vals {
        while n >= v {
            out.push_str(s);
            n -= v;
        }
    }
    out
}
fn cyc(n: i64, alpha: &str) -> String {
    if n <= 0 {
        return n.to_string();
    }
    let cs: Vec<char> = alpha.chars().collect();
    cs[((n - 1) as usize) % cs.len()].to_string()
}
fn latin(mut n: i64, upper: bool) -> String {
    let mut s: Vec<char> = Vec::new();
    while n > 0 {
        n -= 1;
        s.push((65 + (n % 26) as u8) as char);
        n /= 26;
    }
    s.reverse();
    let t: String = s.into_iter().collect();
    if upper { t } else { t.to_lowercase() }
}
fn ideo(n: i64) -> String {
    let id: Vec<char> = IDEO.chars().collect();
    if (1..=10).contains(&n) {
        return id[(n - 1) as usize].to_string();
    }
    if n < 100 {
        let t = n.div_euclid(10);
        let o = n.rem_euclid(10);
        let mut s = String::new();
        if t > 1 {
            s.push(id[(t - 1) as usize]);
        }
        s.push('十');
        if o != 0 {
            s.push(id[(o - 1) as usize]);
        }
        return s;
    }
    n.to_string()
}
pub fn numfmt_fmt(n: i64, f: &str) -> R<String> {
    Ok(match f {
        "DIGIT" => n.to_string(),
        "CIRCLED_DIGIT" => {
            let cs: Vec<char> = CIRCLED.chars().collect();
            if n >= 1 && (n as usize) <= cs.len() { cs[(n - 1) as usize].to_string() } else { n.to_string() }
        }
        "ROMAN_CAPITAL" => roman(n),
        "ROMAN_SMALL" => roman(n).to_lowercase(),
        "LATIN_CAPITAL" => latin(n, true),
        "LATIN_SMALL" => latin(n, false),
        "HANGUL_SYLLABLE" => cyc(n, HANGUL),
        "HANGUL_JAMO" => cyc(n, JAMO),
        "KOREAN_DIGITAL" => {
            if n < 0 {
                bail!("numfmt-neg");
            }
            if n < 10 {
                "영일이삼사오육칠팔구".chars().nth(n as usize).unwrap().to_string()
            } else {
                n.to_string()
            }
        }
        "KOREAN_COUNTING" => {
            let l = ["하나", "둘", "셋", "넷", "다섯", "여섯", "일곱", "여덟", "아홉", "열"];
            if (1..=10).contains(&n) { l[(n - 1) as usize].to_string() } else { n.to_string() }
        }
        "IDEOGRAPH" => ideo(n),
        "NONE" => String::new(),
        _ => n.to_string(),
    })
}

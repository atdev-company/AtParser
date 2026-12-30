// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use super::rx::*;
use crate::bail;
use crate::docx::{clean, rels_of, Rels};
use crate::unitab2::isalnum;
use crate::util::*;
use crate::val::*;
use crate::e2e_ppt::fxml::*;
use crate::xmlt::decode;
use crate::zipr::Zip;
use std::cell::RefCell;
use std::borrow::Cow;
use std::collections::{BTreeMap, HashMap};
use std::rc::Rc;

const EMU: f64 = 12700.0;

#[derive(Clone, Default, Debug)]
pub struct Flags {
    pub hidshape: bool,
    pub namedtitle: bool,
    pub namedtitlepptx: bool,
    pub phlabel: bool,
    pub cltbl: bool,
    pub titletail: bool,
    pub titletail2: bool,
    pub tjoin2: bool,
    pub tblover2: bool,
    pub tblay: bool,
    pub tblbul: bool,
    pub cardhead: bool,
    pub otherbu: bool,
    pub phgeom: bool,
    pub pptxxy: bool,
    pub puasym: bool,
    pub starfn: bool,
    pub caps: bool,
    pub pptxnestnote: bool,
    pub pptxnestind: bool,
    pub pptxleadtab: bool,
    pub starnote: bool,
    pub pptxstarsp: bool,
    pub pptxlead: bool,
    pub pptxlead2: bool,
    pub bucont: bool,
    pub pptxrank: bool,
    pub pptx_spacecols: bool,
    pub charttl: bool,
    pub ragchart: bool,
    pub r6_numsp: bool,
    pub r6_tblrow1: bool,
    pub legacy: bool,
    pub tab_text: bool,
    pub leadtab: bool,
    pub lead_gate: bool,
    pub lead2_gate: bool,
    pub slideedge: bool,
    pub slidetile: bool,
    pub smart: bool,
    pub smartgrid: bool,
    pub dgmlead: bool,
    pub dgmbul: bool,
}
pub const FLAG_NAMES: &[&str] = &[
    "hidshape", "namedtitle", "namedtitlepptx", "phlabel", "cltbl", "titletail", "titletail2", "tjoin2", "tblover2", "tblay", "tblbul", "cardhead", "otherbu", "phgeom", "pptxxy", "puasym", "starfn", "caps",
    "pptxnestnote", "pptxnestind", "pptxleadtab", "starnote", "pptxstarsp", "pptxlead", "pptxlead2", "bucont", "pptxrank", "pptx_spacecols", "charttl", "ragchart", "slideedge", "slidetile",
];
impl Flags {
    pub fn from_slice(h: &[bool], numsp: bool, tblrow1: bool) -> Flags {
        Flags {
            hidshape: h[0],
            namedtitle: h[1],
            namedtitlepptx: h[2],
            phlabel: h[3],
            cltbl: h[4],
            titletail: h[5],
            titletail2: h[6],
            tjoin2: h[7],
            tblover2: h[8],
            tblay: h[9],
            tblbul: h[10],
            cardhead: h[11],
            otherbu: h[12],
            phgeom: h[13],
            pptxxy: h[14],
            puasym: h[15],
            starfn: h[16],
            caps: h[17],
            pptxnestnote: h[18],
            pptxnestind: h[19],
            pptxleadtab: h[20],
            starnote: h[21],
            pptxstarsp: h[22],
            pptxlead: h[23],
            pptxlead2: h[24],
            bucont: h[25],
            pptxrank: h[26],
            pptx_spacecols: h[27],
            charttl: h[28],
            ragchart: h[29],
            r6_numsp: numsp,
            r6_tblrow1: tblrow1,
            legacy: false,
            tab_text: h[20],
            leadtab: h[20],
            lead_gate: true,
            lead2_gate: true,
            slideedge: h[30],
            slidetile: h[31],
            smart: false,
            smartgrid: false,
            dgmlead: false,
            dgmbul: false,
        }
    }
    pub fn legacy(mut self, nestnote: bool, nestind: bool, starsp: bool, lead: bool, lead2: bool, leadtab: bool) -> Flags {
        self.legacy = true;
        self.pptxnestnote = nestnote;
        self.pptxnestind = nestind;
        self.pptxstarsp = starsp;
        self.pptxlead = lead;
        self.pptxlead2 = lead2;
        self.leadtab = leadtab;
        self.tab_text = false;
        self.lead_gate = lead;
        self.lead2_gate = lead2;
        self.namedtitlepptx = true;
        self
    }
}

pub struct PartDoc {
    pub doc: roxmltree::Document<'static>,
    _text: Box<str>,
}
pub struct FxPart {
    pub doc: Doc<'static>,
    _text: Box<str>,
}
pub fn load_fx(bytes: Vec<u8>) -> R<FxPart> {
    let t: Box<str> = match String::from_utf8(bytes) {
        Ok(mut st) => {
            if st.starts_with('\u{feff}') {
                st.drain(..3);
            }
            decode(st.as_bytes())?;
            st.into_boxed_str()
        }
        Err(e) => decode(e.as_bytes())?.to_string().into_boxed_str(),
    };
    let s: &'static str = unsafe { &*(t.as_ref() as *const str) };
    let doc = parse(s)?;
    Ok(FxPart { doc, _text: t })
}
pub fn load_part(bytes: &[u8]) -> R<PartDoc> {
    let t: Box<str> = decode(bytes)?.to_string().into_boxed_str();
    let s: &'static str = unsafe { &*(t.as_ref() as *const str) };
    let doc = crate::xmlt::parse(s)?;
    Ok(PartDoc { doc, _text: t })
}

#[derive(Clone, Default, Debug)]
pub struct Lv {
    pub sz: Option<f64>,
    pub b: Option<bool>,
    pub cap: Option<String>,
    pub bu: Option<Bu>,
    pub mar: Option<i64>,
}
impl Lv {
    fn is_empty(&self) -> bool {
        self.sz.is_none() && self.b.is_none() && self.cap.is_none() && self.bu.is_none() && self.mar.is_none()
    }
}
#[derive(Clone, Debug, PartialEq)]
pub enum Bu {
    NoneBu,
    Auto(String, i64),
    Char(String),
}
pub type Styles = BTreeMap<i64, Lv>;

pub struct Cache {
    pub roots: HashMap<String, Option<Rc<FxPart>>>,
    pub rels: HashMap<String, Rc<Rels>>,
    pub otherbase: HashMap<Option<String>, Option<Styles>>,
    pub inh: HashMap<String, (Vec<(Option<[f64; 4]>, V)>, bool)>,
    pub rawbuf: HashMap<String, Vec<u8>>,
}
impl Cache {
    pub fn new() -> Cache {
        Cache { roots: HashMap::new(), rels: HashMap::new(), otherbase: HashMap::new(), inh: HashMap::new(), rawbuf: HashMap::new() }
    }
}

pub struct Env<'z> {
    pub z: &'z Zip,
    pub fl: Flags,
    pub w: f64,
    pub h: f64,
    pub pre: bool,
    pub ftr_cnt: HashMap<String, i64>,
    pub layout: Option<String>,
    pub master: Option<String>,
    pub cache: &'z RefCell<Cache>,
    pub py: Option<&'z dyn PyHooks>,
    pub depth: i64,
}
pub trait PyHooks {
    fn chart_table(&self, bytes: &[u8]) -> R<(Option<V>, String)>;
    fn chart_labels(&self, bytes: &[u8]) -> R<Vec<String>>;
    fn omml(&self, wrapped: &str) -> R<String>;
}
impl<'z> Env<'z> {
    pub fn part_root(&self, part: Option<&str>) -> R<Option<Rc<FxPart>>> {
        let p = match part {
            Some(p) if !p.is_empty() && self.z.has(p) => p,
            _ => return Ok(None),
        };
        if let Some(r) = self.cache.borrow().roots.get(p) {
            return Ok(r.clone());
        }
        Ok(Some(get_doc(self.z, self.cache, p)?))
    }
}

pub fn get_doc(z: &Zip, cache: &RefCell<Cache>, p: &str) -> R<Rc<FxPart>> {
    if let Some(Some(d)) = cache.borrow().roots.get(p) {
        return Ok(d.clone());
    }
    let mut t0 = std::time::Instant::now();
    let pre = cache.borrow_mut().rawbuf.remove(p);
    let b = match pre {
        Some(b) => b,
        None => z.read(p)?,
    };
    super::tick("g.inflate", &mut t0);
    let pd = Rc::new(load_fx(b)?);
    super::tick("g.xmlparse", &mut t0);
    cache.borrow_mut().roots.insert(p.to_string(), Some(pd.clone()));
    Ok(pd)
}
pub fn get_rels(z: &Zip, cache: &RefCell<Cache>, p: &str) -> R<Rc<Rels>> {
    if let Some(r) = cache.borrow().rels.get(p) {
        return Ok(r.clone());
    }
    let r = Rc::new(rels_of(z, p)?);
    cache.borrow_mut().rels.insert(p.to_string(), r.clone());
    Ok(r)
}
pub use crate::e2e_ppt::fxml::rid;
fn pint(s: &str) -> R<i64> {
    if s.len() <= 18 {
        if let Ok(x) = s.parse::<i64>() { return Ok(x); }
    }
    match py_int(s)? {
        Some(v) => Ok(v),
        None => bail!("valueerror"),
    }
}
fn pint_d(s: Option<&str>, d: i64) -> R<i64> {
    match s {
        None => Ok(d),
        Some("") => Ok(d),
        Some(x) => pint(x),
    }
}
fn mul(a: i64, b: i64) -> R<i64> {
    match a.checked_mul(b) {
        Some(v) if v.abs() < (1i64 << 53) => Ok(v),
        _ => bail!("int-overflow"),
    }
}
fn big(v: i64) -> R<f64> {
    if v.abs() >= (1i64 << 53) {
        bail!("int-big");
    }
    Ok(v as f64)
}
fn truthy_f(x: f64) -> bool {
    x != 0.0
}
fn is_title_ph(t: &str) -> bool {
    t == "title" || t == "ctrTitle"
}
fn tx_of(n: N) -> String {
    text(n)
}
fn desc_texts(p: N) -> String {
    let mut s = String::new();
    for x in p.descendants().filter(|c| c.is_element() && ln(*c) == "t") {
        for piece in x.children().map_while(|n| n.text()) {
            s.push_str(piece);
        }
    }
    s
}
fn fl_eq(a: f64, b: f64) -> bool {
    a == b
}

pub fn py_eq(a: &V, b: &V) -> bool {
    match (a, b) {
        (V::None, V::None) => true,
        (V::Str(x), V::Str(y)) => x == y,
        (V::Bool(x), V::Bool(y)) => x == y,
        (V::Int(x), V::Int(y)) => x == y,
        (V::Float(x), V::Float(y)) => x == y,
        (V::Int(x), V::Float(y)) | (V::Float(y), V::Int(x)) => (*x as f64) == *y,
        (V::Bool(x), V::Int(y)) | (V::Int(y), V::Bool(x)) => (*x as i64) == *y,
        (V::Bool(x), V::Float(y)) | (V::Float(y), V::Bool(x)) => (*x as i64 as f64) == *y,
        (V::List(x), V::List(y)) => {
            if Rc::ptr_eq(x, y) {
                return true;
            }
            let (x, y) = (x.borrow(), y.borrow());
            x.len() == y.len() && x.iter().zip(y.iter()).all(|(p, q)| ptr_or_eq(p, q))
        }
        (V::Tuple(x), V::Tuple(y)) => x.len() == y.len() && x.iter().zip(y.iter()).all(|(p, q)| ptr_or_eq(p, q)),
        (V::Dict(x), V::Dict(y)) => {
            if Rc::ptr_eq(x, y) {
                return true;
            }
            let (x, y) = (x.borrow(), y.borrow());
            if x.len() != y.len() {
                return false;
            }
            for (k, v) in x.iter() {
                match y.iter().find(|e| e.0 == *k) {
                    Some(e) => {
                        if !ptr_or_eq(v, &e.1) {
                            return false;
                        }
                    }
                    None => return false,
                }
            }
            true
        }
        _ => false,
    }
}
fn ptr_or_eq(a: &V, b: &V) -> bool {
    a.ptr_eq(b) || py_eq(a, b)
}
fn get_t(b: &V) -> Rc<str> {
    b.text("t")
}
fn text_of(b: &V) -> Rc<str> {
    b.text("text")
}
fn has_text(b: &V) -> bool {
    !strip(&text_of(b)).is_empty()
}

pub fn bb_v(b: &Option<[f64; 4]>) -> V {
    match b {
        Some(a) => list(a.iter().map(|x| V::Float(*x)).collect()),
        None => V::None,
    }
}

pub fn lst<'a>(l: Option<N<'a>>) -> R<Styles> {
    let mut out = Styles::new();
    for el in elems(l) {
        let n = ln(el);
        if !(n.starts_with("lvl") && n.ends_with("pPr")) {
            continue;
        }
        let c3 = match n.chars().nth(3) {
            Some(c) => c,
            None => continue,
        };
        if c3.is_ascii() {
            if !c3.is_ascii_digit() {
                continue;
            }
        } else if crate::unitab::is_digit_char(c3) {
            bail!("lvl-digit-unicode");
        } else {
            continue;
        }
        let mut d = Lv::default();
        let dr = child(Some(el), "defRPr");
        if let Some(dr) = dr {
            if let Some(sz) = attr(Some(dr), "sz") {
                if !sz.is_empty() {
                    if let Some(v) = py_int(sz)? {
                        d.sz = Some(big(v)? / 100.0);
                    }
                }
            }
            if let Some(b) = attr(Some(dr), "b") {
                d.b = Some(b == "1" || b == "true");
            }
            if let Some(c) = attr(Some(dr), "cap") {
                d.cap = Some(c.to_string());
            }
        }
        if child(Some(el), "buNone").is_some() {
            d.bu = Some(Bu::NoneBu);
        } else if let Some(a) = child(Some(el), "buAutoNum") {
            let ty = attr_or(Some(a), "type", "arabicPeriod").to_string();
            let st = pint_d(Some(attr_or(Some(a), "startAt", "1")), 1)?;
            d.bu = Some(Bu::Auto(ty, st));
        } else if let Some(c) = child(Some(el), "buChar") {
            d.bu = Some(Bu::Char(attr_or(Some(c), "char", "\u{2022}").to_string()));
        }
        if let Some(m) = attr(Some(el), "marL") {
            if let Some(v) = py_int(m)? {
                d.mar = Some(v);
            }
        }
        let lvn = c3.to_digit(10).unwrap() as i64;
        out.insert(lvn - 1, d);
    }
    Ok(out)
}

impl<'z> Env<'z> {
    fn tb_styles<'a>(&self, tb: N<'a>) -> R<Option<Styles>> {
        let own = lst(child(Some(tb), "lstStyle"))?;
        if !self.fl.otherbu {
            return Ok(if own.is_empty() { None } else { Some(own) });
        }
        let mas = self.master.clone();
        let have = self.cache.borrow().otherbase.contains_key(&mas);
        if !have {
            let root = self.part_root(mas.as_deref())?;
            let v = match root {
                Some(pd) => {
                    let ost = desc(Some(pd.doc.root_element()), "otherStyle");
                    match ost {
                        Some(o) => Some(lst(Some(o))?),
                        None => None,
                    }
                }
                None => None,
            };
            self.cache.borrow_mut().otherbase.insert(mas.clone(), v);
        }
        let base = self.cache.borrow().otherbase.get(&mas).cloned().unwrap();
        let base = match base {
            Some(b) => b,
            None => return Ok(if own.is_empty() { None } else { Some(own) }),
        };
        let mut out = own;
        for (lv, d) in base.iter() {
            if matches!(d.bu, Some(Bu::Auto(..)) | Some(Bu::Char(..))) || d.bu == Some(Bu::NoneBu) {
                let mut dd = out.get(lv).cloned().unwrap_or_default();
                if dd.bu.is_none() {
                    dd.bu = d.bu.clone();
                }
                out.insert(*lv, dd);
            }
            if d.mar.is_some() {
                let dd = out.entry(*lv).or_default();
                if dd.mar.is_none() {
                    dd.mar = d.mar;
                }
            }
        }
        Ok(if out.is_empty() { None } else { Some(out) })
    }

    fn ph_match(&self, ph2: N, typ: &str, idx: Option<&str>, is_t: bool, use_idx: bool) -> bool {
        let t2 = attr_or(Some(ph2), "type", "body");
        let i2 = attr(Some(ph2), "idx");
        let chrome = |t: &str| matches!(t, "ftr" | "dt" | "sldNum" | "hdr");
        if chrome(typ) || chrome(t2) {
            t2 == typ
        } else if use_idx && idx.is_some() && i2 == idx {
            true
        } else if use_idx && idx.is_some() && i2.is_some() && typ == "body" {
            false
        } else {
            is_title_ph(t2) == is_t && (is_t || t2 == "body" || t2 == "obj" || t2 == "subTitle" || t2 == typ)
        }
    }

    fn ph_styles<'a>(&self, ph: N<'a>, tb: N<'a>) -> R<Styles> {
        let typ = attr_or(Some(ph), "type", "body");
        let idx = attr(Some(ph), "idx");
        let is_t = is_title_ph(typ);
        let mut chain: Vec<Styles> = vec![lst(child(Some(tb), "lstStyle"))?];
        for (part, use_idx) in [(self.layout.clone(), true), (self.master.clone(), false)] {
            let root = self.part_root(part.as_deref())?;
            if let Some(pd) = root {
                for s in pd.doc.root_element().descendants().filter(|c| c.is_element() && ln(*c) == "sp") {
                    let p2 = desc(child(Some(s), "nvSpPr"), "ph");
                    let p2 = match p2 {
                        Some(p) => p,
                        None => continue,
                    };
                    if self.ph_match(p2, typ, idx, is_t, use_idx) {
                        chain.push(lst(child(child(Some(s), "txBody"), "lstStyle"))?);
                        break;
                    }
                }
            }
        }
        let mroot = self.part_root(self.master.as_deref())?;
        let tag = if is_t {
            "titleStyle"
        } else if typ == "body" || typ == "obj" || typ == "subTitle" {
            "bodyStyle"
        } else {
            "otherStyle"
        };
        chain.push(match mroot {
            Some(pd) => lst(desc(Some(pd.doc.root_element()), tag))?,
            None => Styles::new(),
        });
        let mut out = Styles::new();
        for d in chain {
            for (lv, dd) in d {
                if dd.is_empty() {
                    continue;
                }
                let e = out.entry(lv).or_default();
                if e.sz.is_none() {
                    e.sz = dd.sz;
                }
                if e.b.is_none() {
                    e.b = dd.b;
                }
                if e.cap.is_none() {
                    e.cap = dd.cap.clone();
                }
                if e.bu.is_none() {
                    e.bu = dd.bu.clone();
                }
                if e.mar.is_none() {
                    e.mar = dd.mar;
                }
            }
        }
        Ok(out)
    }

    fn ph_geom<'a>(&self, sp: N<'a>) -> R<Option<[i64; 4]>> {
        let ph = if ln(sp) == "sp" { desc(child(Some(sp), "nvSpPr"), "ph") } else { None };
        let ph = match ph {
            Some(p) => p,
            None => return Ok(None),
        };
        let typ = attr_or(Some(ph), "type", "body");
        let idx = attr(Some(ph), "idx");
        let is_t = is_title_ph(typ);
        for (part, use_idx) in [(self.layout.clone(), true), (self.master.clone(), false)] {
            let root = self.part_root(part.as_deref())?;
            if let Some(pd) = root {
                for s in pd.doc.root_element().descendants().filter(|c| c.is_element() && ln(*c) == "sp") {
                    let p2 = match desc(child(Some(s), "nvSpPr"), "ph") {
                        Some(p) => p,
                        None => continue,
                    };
                    if self.ph_match(p2, typ, idx, is_t, use_idx) {
                        if let Some(x) = xfrm(s)? {
                            return Ok(Some(x));
                        }
                        break;
                    }
                }
            }
        }
        Ok(None)
    }

    fn box_<'a>(&self, sp: N<'a>, off: (f64, f64), scale: (f64, f64)) -> R<Option<[f64; 4]>> {
        let mut x = xfrm(sp)?;
        if x.is_none() && self.fl.phgeom {
            x = self.ph_geom(sp)?;
        }
        let x = match x {
            Some(x) => x,
            None => return Ok(None),
        };
        Ok(Some([off.0 + scale.0 * big(x[0])?, off.1 + scale.1 * big(x[1])?, scale.0 * big(x[2])?, scale.1 * big(x[3])?]))
    }
}

pub fn xfrm<'a>(sp: N<'a>) -> R<Option<[i64; 4]>> {
    let x = match desc(Some(sp), "xfrm") {
        Some(x) => x,
        None => return Ok(None),
    };
    let (off, ext) = (child(Some(x), "off"), child(Some(x), "ext"));
    if off.is_none() || ext.is_none() {
        return Ok(None);
    }
    let g = |n: Option<N>, k: &str| -> R<Option<i64>> {
        match attr(n, k) {
            None => Ok(Some(0)),
            Some(s) => py_int(s),
        }
    };
    let a = g(off, "x")?;
    let b = g(off, "y")?;
    let c = g(ext, "cx")?;
    let d = g(ext, "cy")?;
    match (a, b, c, d) {
        (Some(a), Some(b), Some(c), Some(d)) => Ok(Some([a, b, c, d])),
        _ => Ok(None),
    }
}

fn pua<'a>(t: Cow<'a, str>, fl: &Flags) -> Cow<'a, str> {
    if !fl.puasym || !t.as_bytes().contains(&0xef) || !t.chars().any(|c| ('\u{f000}'..='\u{f0ff}').contains(&c)) {
        return t;
    }
    Cow::Owned(t.chars()
        .map(|c| {
            if ('\u{f000}'..='\u{f0ff}').contains(&c) {
                match c as u32 {
                    0xF0A8 | 0xF06F => '☐',
                    0xF071 => '❑',
                    0xF0FE => '☑',
                    0xF0FD | 0xF078 => '☒',
                    0xF0FC => '✓',
                    0xF0FB => '✗',
                    0xF0A7 => '▪',
                    0xF0B7 => '•',
                    0xF06E | 0xF06C => '●',
                    0xF076 => '❖',
                    0xF0D8 => '➢',
                    0xF0E0 | 0xF0DE => '→',
                    0xF0A1 => '○',
                    _ => c,
                }
            } else {
                c
            }
        })
        .collect())
}

fn roman(mut n: i64) -> R<String> {
    if n > 100000 {
        bail!("roman-big");
    }
    let vals: [(i64, &str); 13] = [(1000, "M"), (900, "CM"), (500, "D"), (400, "CD"), (100, "C"), (90, "XC"), (50, "L"), (40, "XL"), (10, "X"), (9, "IX"), (5, "V"), (4, "IV"), (1, "I")];
    let mut out = String::new();
    for (v, s) in vals {
        while n >= v {
            out.push_str(s);
            n -= v;
        }
    }
    Ok(out)
}
fn latin(mut n: i64, upper: bool) -> String {
    let mut s = Vec::new();
    while n > 0 {
        n -= 1;
        s.push((65 + (n % 26) as u8) as char);
        n /= 26;
    }
    s.reverse();
    let o: String = s.into_iter().collect();
    if upper {
        o
    } else {
        o.to_lowercase()
    }
}
fn cyc(n: i64, a: &str) -> String {
    if n <= 0 {
        return n.to_string();
    }
    let cs: Vec<char> = a.chars().collect();
    cs[((n - 1) as usize) % cs.len()].to_string()
}
fn numfmt(n: i64, f: &str) -> R<String> {
    Ok(match f {
        "DIGIT" => n.to_string(),
        "CIRCLED_DIGIT" => {
            let c: Vec<char> = "①②③④⑤⑥⑦⑧⑨⑩⑪⑫⑬⑭⑮⑯⑰⑱⑲⑳".chars().collect();
            if n >= 1 && (n as usize) <= c.len() {
                c[(n - 1) as usize].to_string()
            } else {
                n.to_string()
            }
        }
        "ROMAN_CAPITAL" => roman(n)?,
        "ROMAN_SMALL" => roman(n)?.to_lowercase(),
        "LATIN_CAPITAL" => latin(n, true),
        "LATIN_SMALL" => latin(n, false),
        "HANGUL_SYLLABLE" => cyc(n, "가나다라마바사아자차카타파하"),
        _ => bail!("numfmt"),
    })
}
fn auto_fmt(t: &str) -> (&'static str, &'static str) {
    match t {
        "arabicPeriod" => ("DIGIT", "%s."),
        "arabicParenR" => ("DIGIT", "%s)"),
        "arabicParenBoth" => ("DIGIT", "(%s)"),
        "arabicPlain" => ("DIGIT", "%s"),
        "romanUcPeriod" => ("ROMAN_CAPITAL", "%s."),
        "romanLcPeriod" => ("ROMAN_SMALL", "%s."),
        "alphaUcPeriod" => ("LATIN_CAPITAL", "%s."),
        "alphaLcPeriod" => ("LATIN_SMALL", "%s."),
        "alphaLcParenR" => ("LATIN_SMALL", "%s)"),
        "alphaUcParenR" => ("LATIN_CAPITAL", "%s)"),
        "circleNumDbPlain" => ("CIRCLED_DIGIT", "%s"),
        "ea1JpnKorPeriod" => ("HANGUL_SYLLABLE", "%s."),
        "hangulKoreanPeriod" => ("HANGUL_SYLLABLE", "%s."),
        _ => ("DIGIT", "%s."),
    }
}

struct Anchor {
    blk: V,
    ts: f64,
    typed: bool,
    mpos: f64,
    li: Option<bool>,
    stk: Option<Vec<(f64, i64)>>,
}
#[derive(Clone, Default)]
struct Meta {
    ws2: Option<(i64, i64)>,
    nestref: Option<(V, i64)>,
}

fn pgeo(ppr: Option<N>, lvl: i64, ph_type: Option<&str>, lstmar: bool, texts: &str, sz: f64) -> R<Option<(f64, f64, f64)>> {
    if lstmar {
        return Ok(None);
    }
    let ml = if ppr.is_some() { attr(ppr, "marL") } else { None };
    let ind = if ppr.is_some() { attr(ppr, "indent") } else { None };
    if ph_type.is_some() && (ml.is_none() || ind.is_none()) {
        return Ok(None);
    }
    if ml.is_none() && lvl != 0 {
        return Ok(None);
    }
    let conv = |s: Option<&str>| -> R<Option<f64>> {
        match s {
            None | Some("") => Ok(Some(0.0)),
            Some(x) => match py_int(x)? {
                Some(v) => Ok(Some(big(v)? / EMU)),
                None => Ok(None),
            },
        }
    };
    let m = conv(ml)?;
    let i = if m.is_some() { conv(ind)? } else { None };
    let (m, i) = match (m, i) {
        (Some(m), Some(i)) => (m, i),
        _ => return Ok(None),
    };
    let w = gw(&" ".repeat(0), sz);
    let _ = w;
    let nws = lead_sp(texts);
    let ws: String = texts.chars().take(nws).collect();
    let g = gw(&ws, sz);
    Ok(Some((m + i + g, m, g)))
}

impl<'z> Env<'z> {
    pub fn paragraphs<'a>(&self, tx: N<'a>, srels: &Rels, ph_type: Option<&str>, styles: Option<&Styles>, cell: bool) -> R<Vec<V>> {
        let fl = &self.fl;
        let mut out: Vec<V> = Vec::new();
        let mut meta: Vec<Meta> = Vec::new();
        let mut star_idx: Vec<usize> = Vec::new();
        let mut counters: Vec<((i64, String), i64)> = Vec::new();
        let nest_n = fl.pptxnestnote;
        let nest_i = !cell && fl.pptxnestind;
        let nest_on = nest_n || nest_i;
        let mut lstmar = false;
        if nest_on {
            if let Some(ls) = child(Some(tx), "lstStyle") {
                lstmar = ls.descendants().filter(|c| c.is_element()).any(|x| attr(Some(x), "marL").is_some());
            }
        }
        let styles_truthy = styles.map_or(false, |m| !m.is_empty());
        let mut anchor: Option<Anchor> = None;
        let empty_lv = Lv::default();
        for p in tx.children().filter(|p| p.is_element() && ln(*p) == "p") {
            let ppr = child(Some(p), "pPr");
            let lvl: i64 = if ppr.is_some() { pint_d(attr(ppr, "lvl").or(Some("0")), 0)? } else { 0 };
            let sty: &Lv = styles.and_then(|m| m.get(&lvl)).unwrap_or(&empty_lv);
            let mut raw = Cow::Borrowed("");
            let mut first_size: Option<((f64, bool), i64)> = None;
            let mut sizes: Vec<((f64, bool), i64)> = Vec::new();
            let mut links: Vec<V> = Vec::new();
            let mut uline = false;
            for r in p.children().filter(|c| c.is_element()) {
                let n = ln(r);
                if n == "r" || n == "fld" {
                    let mut t = pua(run_text(r), fl);
                    let rpr = child(Some(r), "rPr");
                    if rpr.is_some() && !strip(&t).is_empty() && rx7_full(&t) && pint_d(attr(rpr, "baseline").or(Some("0")), 0)? > 0 && fl.starfn {
                        t = Cow::Owned(format!("\u{fff9}{}\u{fffb}", strip(&t)));
                    }
                    let cap = attr(rpr, "cap").or(sty.cap.as_deref());
                    if matches!(cap, Some("all") | Some("small")) && fl.caps {
                        let up = upper_safe(&t)?;
                        if up != t {
                            t = Cow::Owned(up);
                        }
                    }
                    let sz: f64 = if rpr.is_some() { big(pint_d(attr(rpr, "sz").or(Some("0")), 0)?)? / 100.0 } else { 0.0 };
                    let b = if let Some(v) = attr(rpr, "b") {
                        v == "1" || v == "true"
                    } else {
                        sty.b.unwrap_or(false)
                    };
                    let szk = if truthy_f(sz) {
                        sz
                    } else if sty.sz.map_or(false, truthy_f) {
                        sty.sz.unwrap()
                    } else {
                        18.0
                    };
                    let key = (szk, b);
                    let trimmed = strip(&t);
                    let ln_t = nchars(trimmed) as i64;
                    if first_size.is_none() {
                        first_size = Some((key, ln_t));
                    } else {
                        match first_size.iter_mut().chain(sizes.iter_mut()).find(|e| fl_eq(e.0 .0, key.0) && e.0 .1 == key.1) {
                            Some(e) => e.1 += ln_t,
                            None => sizes.push((key, ln_t)),
                        }
                    }
                    if !trimmed.is_empty() && rpr.is_some() {
                        let u = attr(rpr, "u");
                        if u.is_some() && u != Some("none") {
                            uline = true;
                        }
                    }
                    let h = if rpr.is_some() { desc(rpr, "hlinkClick") } else { None };
                    if let Some(h) = h {
                        if let Some(rel) = srels.get(rid(Some(h), "id")) {
                            if rel.ext && !trimmed.is_empty() {
                                links.push(tuple(vec![s(trimmed), s(&rel.tgt)]));
                            }
                        }
                    }
                    if raw.is_empty() {
                        raw = t;
                    } else {
                        raw.to_mut().push_str(&t);
                    }
                } else if n == "br" {
                    raw.to_mut().push('\n');
                } else if n == "tab" && fl.tab_text {
                    raw.to_mut().push('\t');
                } else if n == "AlternateContent" || n == "m" {
                    if let Some(m) = desc(Some(r), "oMath") {
                        let ph = match self.py {
                            Some(p) => p,
                            None => bail!("omml"),
                        };
                        let lx = ph.omml(&wrap_node(m)?)?;
                        raw.to_mut().push_str(&format!(" ${}$ ", lx));
                    }
                }
            }
            let mut text = clean(&raw);
            if strip(&text).is_empty() {
                continue;
            }
            let (sz, bold) = {
                let mut best: Option<&((f64, bool), i64)> = None;
                for e in first_size.iter().chain(sizes.iter()) {
                    if best.map_or(true, |b| e.1 > b.1) {
                        best = Some(e);
                    }
                }
                match best {
                    Some(e) => e.0,
                    None => (if sty.sz.map_or(false, truthy_f) { sty.sz.unwrap() } else { 18.0 }, sty.b.unwrap_or(false)),
                }
            };
            let mut bu: Option<Bu> = None;
            let auto = child(ppr, "buAutoNum");
            let bullet = child(ppr, "buChar");
            let own_bu = bullet.is_some() || auto.is_some();
            if ppr.is_some() {
                if child(ppr, "buNone").is_some() {
                    bu = Some(Bu::NoneBu);
                } else if let Some(a) = auto {
                    let ty = attr_or(Some(a), "type", "arabicPeriod").to_string();
                    let st = pint_d(Some(attr_or(Some(a), "startAt", "1")), 1)?;
                    bu = Some(Bu::Auto(ty, st));
                } else if let Some(c) = bullet {
                    bu = Some(Bu::Char(attr_or(Some(c), "char", "\u{2022}").to_string()));
                }
            }
            if bu.is_none() && styles_truthy {
                bu = sty.bu.clone();
            }
            if bu.is_none() && ph_type == Some("body") && !styles_truthy {
                bu = Some(Bu::Char("\u{2022}".to_string()));
            }
            let bu_tuple = matches!(bu, Some(Bu::Auto(..)) | Some(Bu::Char(..)));
            if !bu_tuple && fl.starnote && !fl.pptxstarsp && rx8(&text) && !rx9(&text) {
                star_idx.push(out.len());
            }
            let align = if ppr.is_some() { attr_or(ppr, "algn", "") } else { "" };
            let mut fields = Vec::with_capacity(10);
            fields.extend([
                ("t", self::s("p")),
                ("text", self::s(&text)),
                ("style", dict(vec![("size", V::Float(sz)), ("bold", V::Bool(bold))])),
                ("role", self::s("paragraph")),
                ("links", if links.is_empty() { V::None } else { list(links) }),
                ("pinfo", dict(vec![("left", V::Int(mul(lvl, 100)?)), ("align", self::s(align))])),
            ]);
            let blk = dict(fields);
            let mut cur = Meta::default();
            let last_has_list = out.last().map_or(false, |b| b.get("list").map_or(false, |l| l.truthy()));
            if bu == Some(Bu::NoneBu) && !out.is_empty() && last_has_list && fl.lead_gate {
                let mut ws = lead_sp(&raw);
                if fl.leadtab {
                    ws = tabws_len(&raw);
                }
                if fl.pptxlead && ws >= 2 && rx10(&text) {
                    blk.get("pinfo").unwrap().set("left", V::Int(mul(lvl, 100)? + (ws as i64) * 10));
                }
            } else if !bu_tuple && fl.lead2_gate {
                let mut ws2 = lead_sp(&raw);
                if fl.leadtab {
                    ws2 = tabws_len(&raw);
                }
                if fl.pptxlead2 && rx11(&text) {
                    cur.ws2 = Some((mul(lvl, 100)?, ws2 as i64));
                }
            }
            if uline {
                blk.get("style").unwrap().set("uline", V::Bool(true));
            }
            if bold && first_size.iter().chain(sizes.iter()).any(|(k, n)| !k.1 && *n > 0) {
                blk.set("bmix", V::Bool(true));
            }
            {
                let stripped = raw.trim_matches(['\t', ' ', '\n']);
                if stripped.contains('\t') && !bu_tuple {
                    let cols: Vec<V> = tab_split(strip(&raw)).iter().map(|x| s(&clean(x))).collect();
                    blk.set("cols", list(cols));
                }
            }
            if let Some(b) = &bu {
                match b {
                    Bu::Auto(ty, start) => {
                        let (f, pat) = auto_fmt(ty);
                        let k = (lvl, ty.clone());
                        let cur_v = match counters.iter().find(|e| e.0 == k) {
                            Some(e) => e.1,
                            None => start - 1,
                        } + 1;
                        match counters.iter_mut().find(|e| e.0 == k) {
                            Some(e) => e.1 = cur_v,
                            None => counters.push((k.clone(), cur_v)),
                        }
                        counters.retain(|e| e.0 .0 <= lvl);
                        let lab = pat.replace("%s", &numfmt(cur_v, f)?);
                        blk.set("text", s(&format!("{} {}", lab, text)));
                        blk.set("list", dict(vec![("level", V::Int(lvl)), ("ordered", V::Bool(true)), ("marker", s(&lab)), ("explicit", V::Bool(true))]));
                    }
                    Bu::Char(c) => {
                        let first = c.chars().next();
                        let ch = match first {
                            Some(f) if (f as u32) < 0xF000 => c.clone(),
                            _ => "\u{2022}".to_string(),
                        };
                        blk.set("list", dict(vec![("level", V::Int(lvl)), ("ordered", V::Bool(false)), ("marker", s(&ch)), ("explicit", V::Bool(true))]));
                    }
                    Bu::NoneBu => {}
                }
            }
            if blk.get("list").map_or(false, |l| l.truthy()) && own_bu {
                blk.get("list").unwrap().set("own", V::Bool(true));
            }
            if nest_on {
                let geo = pgeo(ppr, lvl, ph_type, lstmar, &raw, sz)?;
                let t0: String = lstrip_sp3(&text).to_string();
                let mk: Option<usize> = if bu_tuple || nest_note(&t0) { None } else { nest_mark(&t0) };
                if bu_tuple {
                    let ml = if ppr.is_some() { attr(ppr, "marL") } else { None };
                    let ind = if ppr.is_some() { attr(ppr, "indent") } else { None };
                    anchor = None;
                    if let (Some(g), Some(_)) = (geo, ml) {
                        if pint_d(ind, 0)? <= 0 && nchars(&t0) > 0 {
                            anchor = Some(Anchor { blk: blk.clone(), ts: g.1, typed: false, mpos: g.0 - g.2, li: None, stk: None });
                        }
                    }
                } else if mk.is_some()
                    && nchars(&t0) > mk.unwrap()
                    && nest_i
                    && anchor.as_ref().map_or(false, |a| a.typed && a.li.unwrap_or(true) && a.stk.as_ref().map_or(0, |s| s.len()) > 1)
                    && geo.is_some()
                    && !out.is_empty()
                    && anchor.as_ref().unwrap().stk.as_ref().unwrap()[1..].iter().any(|e| (e.0 - geo.unwrap().0).abs() <= 0.3 * sz)
                {
                    let a = anchor.as_mut().unwrap();
                    let g = geo.unwrap();
                    let stk = a.stk.as_mut().unwrap();
                    let si = (1..stk.len()).find(|&j| (stk[j].0 - g.0).abs() <= 0.3 * sz).unwrap();
                    stk.truncate(si + 1);
                    cur.nestref = Some((a.blk.clone(), stk[si].1));
                    cur.ws2 = None;
                } else if mk.is_some() && nchars(&t0) > mk.unwrap() {
                    let mkstr: String = t0.chars().take(mk.unwrap()).collect();
                    anchor = match geo {
                        Some(g) => Some(Anchor { blk: blk.clone(), ts: g.0 + gw(&mkstr, sz), typed: true, mpos: g.0, li: Some(nest_li(&t0)), stk: None }),
                        None => None,
                    };
                } else if anchor.is_some() && geo.is_some() && !out.is_empty() {
                    let g = geo.unwrap();
                    let tol = 0.3 * sz;
                    let (fs, ts) = (g.0, anchor.as_ref().unwrap().ts);
                    let isn = nest_note(&t0);
                    let en = if isn { nest_n } else { nest_i };
                    let nest;
                    if isn {
                        nest = fs >= ts - tol;
                    } else {
                        let a = anchor.as_ref().unwrap();
                        nest = fs - a.mpos > tol && a.li.unwrap_or(true);
                    }
                    if !en {
                        anchor = None;
                    } else if nest {
                        if !isn && text.contains('\n') {
                            text = strip(&rx14_sub(&text)).to_string();
                            blk.set("text", s(&text));
                        }
                        let a = anchor.as_mut().unwrap();
                        if a.stk.is_none() {
                            a.stk = Some(vec![(a.mpos, 0)]);
                        }
                        let stk = a.stk.as_mut().unwrap();
                        let si = (1..stk.len()).find(|&j| (stk[j].0 - fs).abs() <= tol);
                        let dp;
                        if let Some(si) = si {
                            stk.truncate(si + 1);
                            dp = stk[si].1;
                        } else {
                            while stk.len() > 1 && stk[stk.len() - 1].0 > fs {
                                stk.pop();
                            }
                            dp = stk[stk.len() - 1].1 + 1;
                            stk.push((fs, dp));
                        }
                        if a.typed {
                            blk.set("text", s(&format!("- {}", lstrip_sp3(&text))));
                            cur.nestref = Some((a.blk.clone(), dp));
                        } else {
                            let lvl0 = a.blk.get("list").and_then(|l| l.get("level")).map(|v| v.int()).unwrap_or(0);
                            blk.set("list", dict(vec![("level", V::Int(lvl0 + if isn { 1 } else { dp })), ("ordered", V::Bool(false)), ("marker", s("\u{2022}")), ("explicit", V::Bool(true))]));
                            blk.set("_nestc", V::Bool(true));
                            if isn {
                                blk.set("text", s(&format!("\u{2022} {}", lstrip_sp3(&text))));
                            }
                        }
                        cur.ws2 = None;
                    } else if isn {
                        blk.set("flatnote", V::Bool(true));
                        anchor = None;
                    } else {
                        anchor = None;
                    }
                } else {
                    anchor = None;
                }
            }
            if ppr.is_some() && bu == Some(Bu::NoneBu) && !out.is_empty() {
                let last = out.last().unwrap().clone();
                if last.get("list").map_or(false, |l| l.truthy()) && last.get("_bumar").map_or(false, |v| !v.is_none()) && !blk.get("_nestc").map_or(false, |v| v.truthy()) {
                    let ml = pint_d(attr(ppr, "marL").or(Some("0")), 0)?;
                    if fl.bucont && ml > 0 && pint_d(attr(ppr, "indent").or(Some("0")), 0)? == 0 && ml == last.get("_bumar").unwrap().int() && lvl == last.get("list").unwrap().get("level").unwrap().int() {
                        let nt = format!("{} {}", rstrip(&last.text("text")), text);
                        last.set("text", s(&nt));
                        continue;
                    }
                }
            }
            if fl.slideedge && blk.get("list").map_or(false, |l| l.truthy()) {
                match if ppr.is_some() { attr(ppr, "marL") } else { None } {
                    Some(m) => {
                        if let Some(v) = py_int(m)? {
                            blk.set("_eff", V::Int(v));
                        }
                    }
                    None => blk.set("_eff", V::Int(match sty.mar {
                        Some(m) => m,
                        None => mul(lvl, 457200)?,
                    })),
                }
            }
            if blk.get("list").map_or(false, |l| l.truthy()) && ppr.is_some() {
                blk.set("_bumar", V::Int(pint_d(attr(ppr, "marL").or(Some("0")), 0)?));
                blk.set("_marx", V::Bool(attr(ppr, "marL").is_some() && !blk.get("_nestc").map_or(false, |v| v.truthy())));
            }
            out.push(blk);
            meta.push(cur);
        }
        for i in star_idx {
            if i < out.len() {
                let o = &out[i];
                let has_list = |b: &V| b.get("list").map_or(false, |l| l.truthy());
                if !has_list(o) && !(i > 0 && has_list(&out[i - 1])) && !(i + 1 < out.len() && has_list(&out[i + 1])) && o.text("text").starts_with('*') {
                    let t = o.text("text");
                    let rest: String = t.chars().skip(1).collect();
                    let nt = format!("*{}", rest.trim_start_matches([' ', '\t', '\u{a0}']));
                    o.set("text", s(&nt));
                }
            }
        }
        {
            let w2: Vec<usize> = (0..out.len()).filter(|&i| meta[i].ws2.is_some()).collect();
            let on = w2.iter().filter(|&&i| meta[i].ws2.unwrap().1 >= 2).count() >= 2 && !w2.iter().any(|&i| meta[i].ws2.unwrap().1 == 1);
            for &i in &w2 {
                let (a, n) = meta[i].ws2.unwrap();
                if on && n >= 2 {
                    out[i].get("pinfo").unwrap().set("left", V::Int(a + n * 10));
                }
            }
        }
        for i in 0..out.len() {
            if let Some((ab, cells)) = meta[i].nestref.take() {
                out[i].set("_nestpar", tuple(vec![ab.clone(), V::Int(cells)]));
                let l = ab.get("pinfo").unwrap().get("left").unwrap().int();
                out[i].get("pinfo").unwrap().set("left", V::Int(l + cells));
            }
        }
        if fl.r6_numsp {
            let nm: Vec<usize> = (0..out.len()).filter(|&i| !out[i].get("list").map_or(false, |l| l.truthy()) && rx15(&out[i].text("text"))).collect();
            if nm.len() >= 2 {
                for i in nm {
                    let t = rx16_sub(&out[i].text("text"));
                    out[i].set("text", s(&t));
                }
            }
        }
        if fl.pptxrank {
            let mut i = 0;
            while i < out.len() {
                if !out[i].get("list").map_or(false, |l| l.truthy()) {
                    i += 1;
                    continue;
                }
                let mut j = i;
                while j < out.len() && out[j].get("list").map_or(false, |l| l.truthy()) {
                    j += 1;
                }
                let run: Vec<V> = out[i..j].to_vec();
                if fl.slideedge && run.iter().all(|bk| bk.get("_eff").is_some()) {
                    let xs: Vec<f64> = run.iter().map(|bk| format!("{:.3}", bk.get("_eff").unwrap().int() as f64 / 12700.0).parse::<f64>().unwrap_or(0.0)).collect();
                    let mut u = xs.clone();
                    u.sort_by(|a, b| a.total_cmp(b));
                    u.dedup();
                    let mut cl: Vec<i64> = Vec::with_capacity(u.len());
                    let (mut cur, mut last) = (-1i64, None::<f64>);
                    for &x in &u {
                        if last.map_or(true, |l| x - l > 1.0) {
                            cur += 1;
                        }
                        cl.push(cur);
                        last = Some(x);
                    }
                    for (bk, x) in run.iter().zip(xs.iter()) {
                        let c = cl[u.iter().position(|v| v == x).unwrap_or(0)];
                        if let Some(l) = bk.get("list") {
                            l.set("level", V::Int(c));
                        }
                    }
                    i = j;
                    continue;
                }
                let level = |b: &V| b.get("list").unwrap().get("level").unwrap().int();
                let mut lv: Vec<i64> = run.iter().map(|b| level(b)).collect();
                lv.sort();
                lv.dedup();
                let mk: Vec<Option<i64>> = run
                    .iter()
                    .map(|bk| {
                        if bk.get("_marx").map_or(false, |v| v.truthy()) {
                            match bk.get("_bumar") {
                                Some(V::Int(i)) => Some(i),
                                _ => None,
                            }
                        } else {
                            None
                        }
                    })
                    .collect();
                let use_m = mk.iter().all(|m| m.is_some());
                let mut rank: Vec<(i64, i64)> = Vec::new();
                let mut prev: Option<(i64, Option<f64>)> = None;
                for &l in &lv {
                    let ms: Vec<i64> = if use_m { run.iter().zip(mk.iter()).filter(|(bk, _)| level(bk) == l).map(|(_, m)| m.unwrap()).collect() } else { vec![] };
                    let mean: Option<f64> = if ms.is_empty() { None } else { Some(ms.iter().sum::<i64>() as f64 / ms.len() as f64) };
                    let rk_of = |rank: &Vec<(i64, i64)>, k: i64| rank.iter().find(|e| e.0 == k).unwrap().1;
                    let r;
                    if let (Some(p), Some(m)) = (prev, mean) {
                        if p.1.is_some() && m <= p.1.unwrap() + 20000.0 {
                            r = rk_of(&rank, p.0);
                        } else {
                            r = rk_of(&rank, p.0) + 1;
                        }
                    } else if let Some(p) = prev {
                        r = rk_of(&rank, p.0) + 1;
                    } else {
                        r = 0;
                    }
                    rank.push((l, r));
                    prev = Some((l, mean));
                }
                let base = if run.iter().all(|bk| bk.get("list").unwrap().get("own").map_or(false, |v| v.truthy())) { 0 } else { lv[0] };
                for bk in &run {
                    let l = level(bk);
                    let r = rank.iter().find(|e| e.0 == l).unwrap().1;
                    bk.get("list").unwrap().set("level", V::Int(r + base));
                }
                i = j;
            }
        }
        if fl.pptx_spacecols {
            let tk = |b: &V| -> Vec<String> {
                if !b.get("list").map_or(false, |l| l.truthy()) && !b.get("cols").map_or(false, |l| l.truthy()) && !b.text("text").contains('\n') {
                    ws_split(&b.text("text")).iter().map(|x| x.to_string()).collect()
                } else {
                    vec![]
                }
            };
            let mut i = 0;
            while i < out.len() {
                let n = tk(&out[i]).len();
                let mut j = i;
                while n >= 3 && j < out.len() && tk(&out[j]).len() == n && tk(&out[j]).iter().all(|x| nchars(x) <= 3) {
                    j += 1;
                }
                if j - i >= 3 {
                    let mut rws = Vec::new();
                    for (r, b) in out[i..j].iter().enumerate() {
                        let mut row = Vec::new();
                        for (c, x) in tk(b).iter().enumerate() {
                            let st = match b.get("style") {
                                Some(v) if v.truthy() => v.copy(),
                                _ => dict(vec![]),
                            };
                            row.push(dict(vec![
                                ("r", V::Int(r as i64)),
                                ("c", V::Int(c as i64)),
                                ("rs", V::Int(1)),
                                ("cs", V::Int(1)),
                                ("header", V::Bool(false)),
                                ("kids", list(vec![dict(vec![("t", s("p")), ("text", s(x)), ("role", s("paragraph")), ("style", st)])])),
                            ]));
                        }
                        rws.push(list(row));
                    }
                    let tbl = dict(vec![("t", s("table")), ("rows", list(rws)), ("ncols", V::Int(n as i64)), ("kind", s("native"))]);
                    out.splice(i..j, vec![tbl]);
                    i += 1;
                    continue;
                }
                i = std::cmp::max(j, i + 1);
            }
        }
        Ok(out)
    }
}
fn s(x: &str) -> V {
    crate::val::s(x)
}
fn xml_esc(v: &str) -> String {
    v.replace('&', "&amp;").replace('<', "&lt;").replace('"', "&quot;")
}
fn wrap_node(m: N) -> R<String> {
    let r = match m.rox_node() {
        Some(r) => r,
        None => bail!("omml-node"),
    };
    let mut w = String::from("<w");
    for ns in r.namespaces() {
        match ns.name() {
            Some(p) => w.push_str(&format!(" xmlns:{}=\"{}\"", p, xml_esc(ns.uri()))),
            None => w.push_str(&format!(" xmlns=\"{}\"", xml_esc(ns.uri()))),
        }
    }
    w.push('>');
    w.push_str(&r.document().input_text()[r.range()]);
    w.push_str("</w>");
    Ok(w)
}

#[derive(Clone)]
pub struct Item {
    pub bb: Option<[f64; 4]>,
    pub kind: &'static str,
    pub bl: V,
}
pub struct TblGeo {
    pub tt: V,
    pub bb: [f64; 4],
    pub gc: Vec<i64>,
    pub rh: Vec<i64>,
}
pub struct Sh<'e, 'z> {
    pub env: &'e Env<'z>,
    pub srels: &'e Rels,
    pub conts: Vec<[f64; 4]>,
    pub empties: Vec<[f64; 4]>,
    pub tblgeo: Vec<TblGeo>,
    pub shpinfo: Vec<(V, V)>,
    pub ftr_inc: Vec<String>,
    pub chrome: Vec<(&'static str, String)>,
    pub saw_ftr: bool,
    ntc: HashMap<usize, HashMap<usize, &'static str>>,
}
fn items_v(items: &[Item]) -> V {
    list(items.iter().map(|it| tuple(vec![bb_v(&it.bb), s(it.kind), it.bl.clone()])).collect())
}
pub fn items_to_v(items: &[Item]) -> V {
    items_v(items)
}

impl<'e, 'z> Sh<'e, 'z> {
    pub fn new(env: &'e Env<'z>, srels: &'e Rels) -> Sh<'e, 'z> {
        Sh { env, srels, conts: vec![], empties: vec![], tblgeo: vec![], shpinfo: vec![], ftr_inc: vec![], chrome: vec![], saw_ftr: false, ntc: HashMap::new() }
    }

    fn note_empty<'a>(&mut self, sp: N<'a>, off: (f64, f64), scale: (f64, f64)) {
        if !self.env.fl.slidetile || desc(Some(sp), "ph").is_some() {
            return;
        }
        let spp = match child(Some(sp), "spPr") {
            Some(x) => x,
            None => return,
        };
        let g = child(Some(spp), "prstGeom");
        if g.is_some() && !matches!(attr_or(g, "prst", "rect"), "rect" | "roundRect" | "snip1Rect" | "flowChartProcess") {
            return;
        }
        let ln_ = child(Some(spp), "ln");
        let filled = child(Some(spp), "solidFill").is_some() || child(Some(spp), "gradFill").is_some();
        if !(filled || (ln_.is_some() && child(ln_, "solidFill").is_some())) {
            return;
        }
        if let Ok(Some(bb)) = self.env.box_(sp, off, scale) {
            self.empties.push(bb);
        }
    }

    fn named_title<'a>(&mut self, sp: N<'a>, tree: N<'a>) -> R<Option<&'static str>> {
        let cn = desc(Some(sp), "cNvPr");
        let nm = strip(attr(cn, "name").unwrap_or(""));
        if !rx18(nm)? {
            return Ok(None);
        }
        let key = tree.id() as usize;
        if !self.ntc.contains_key(&key) {
            let mut map: HashMap<usize, &'static str> = HashMap::new();
            if tree.descendants().filter(|c| c.is_element() && ln(*c) == "ph").any(|p| attr(Some(p), "type").map_or(false, is_title_ph)) {
            } else {
                let mut cand: Vec<(f64, usize, N<'a>)> = Vec::new();
                for e in children(Some(tree), "sp") {
                    let cn2 = desc(Some(e), "cNvPr");
                    let n2 = strip(attr(cn2, "name").unwrap_or(""));
                    let tb2 = child(Some(e), "txBody");
                    if desc(Some(e), "ph").is_some() || tb2.is_none() || !rx18(n2)? {
                        continue;
                    }
                    let parts: Vec<String> = children(tb2, "p").iter().map(|p| desc_texts(*p)).collect();
                    let tx = strip(&parts.join(" ")).to_string();
                    let bb2 = self.env.box_(e, (0.0, 0.0), (1.0, 1.0))?;
                    if !tx.is_empty() && nchars(&tx) <= 150 && bb2.is_some() {
                        let l = cand.len();
                        cand.push((bb2.unwrap()[1], l, e));
                    }
                }
                cand.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap().then(a.1.cmp(&b.1)));
                let top = if !cand.is_empty() && cand[0].0 <= 0.45 * self.env.h * EMU { Some(cand[0].2.id() as usize) } else { None };
                if let Some(t) = top {
                    for (_, _, e) in &cand {
                        let id = e.id() as usize;
                        map.insert(id, if id == t { "title" } else { "sub" });
                    }
                }
            }
            self.ntc.insert(key, map);
        }
        Ok(self.ntc.get(&key).unwrap().get(&(sp.id() as usize)).copied())
    }

    fn note_container<'a>(&mut self, sp: N<'a>, tb: Option<N<'a>>, off: (f64, f64), scale: (f64, f64)) -> R<()> {
        if !self.env.fl.cardhead {
            return Ok(());
        }
        if let Some(tb) = tb {
            if tb.children().filter(|p| p.is_element() && ln(*p) == "p").any(|p| {
                p.descendants().filter(|t| t.is_element() && ln(*t) == "t").any(|t| {
                    t.children().take_while(|c| c.is_text()).any(|c| !strip(c.text().unwrap_or("")).is_empty())
                })
            }) {
                return Ok(());
            }
        }
        let sppr = child(Some(sp), "spPr");
        let g = if sppr.is_some() { child(sppr, "prstGeom") } else { None };
        match g {
            Some(g) if matches!(attr_or(Some(g), "prst", ""), "rect" | "roundRect" | "round2SameRect" | "round1Rect" | "snip1Rect") => {}
            _ => return Ok(()),
        }
        let fill = child(sppr, "solidFill").is_some() || child(sppr, "gradFill").is_some();
        let lnn = child(sppr, "ln");
        let line = lnn.is_some() && child(lnn, "solidFill").is_some();
        if !(fill || line) {
            return Ok(());
        }
        if let Some(bb) = self.env.box_(sp, off, scale)? {
            self.conts.push(bb);
        }
        Ok(())
    }

    fn title_tail<'a>(&self, tb: N<'a>, bl: &[V]) -> R<Option<(String, String)>> {
        let ps = children(Some(tb), "p");
        if bl.len() != 1 || ps.len() != 1 {
            return Ok(None);
        }
        let fl = &self.env.fl;
        let t2 = fl.titletail2;
        let mut rs: Vec<(Option<i64>, String, Option<String>)> = Vec::new();
        let kids: Vec<N<'a>> = if t2 { elems(Some(ps[0])) } else { children(Some(ps[0]), "r") };
        for r in kids {
            if t2 && ln(r) == "br" {
                if let Some(l) = rs.last_mut() {
                    l.1.push(' ');
                }
                continue;
            }
            if t2 && ln(r) != "r" && ln(r) != "fld" {
                continue;
            }
            let t = pua(Cow::Owned(desc_texts(r)), fl).into_owned();
            if t2 && !rs.is_empty() && (strip(&t).is_empty() || rx17_full(strip(&t))) {
                rs.last_mut().unwrap().1.push_str(&t);
                continue;
            }
            if strip(&t).is_empty() {
                continue;
            }
            let rp = child(Some(r), "rPr");
            let sz = if rp.is_some() { attr(rp, "sz") } else { None };
            let szv = match sz {
                Some(x) if !x.is_empty() => {
                    if !x.is_ascii() {
                        bail!("sz-unicode");
                    }
                    if x.bytes().all(|c| c.is_ascii_digit()) {
                        Some(pint(x)?)
                    } else {
                        None
                    }
                }
                _ => None,
            };
            let b = if rp.is_some() { attr(rp, "b").map(|x| x.to_string()) } else { None };
            rs.push((szv, t, b));
        }
        if rs.len() < 2 || rs[0].0.map_or(true, |v| v == 0) {
            return Ok(None);
        }
        let first = rs[0].0.unwrap();
        let mut k = 1;
        while k < rs.len() && rs[k].0 == rs[0].0 {
            k += 1;
        }
        let isb = |b: &Option<String>| matches!(b.as_deref(), Some("1") | Some("true"));
        if k >= rs.len() || rs[k..].iter().any(|(z, _, b)| z.map_or(true, |z| z == 0) || (z.unwrap() as f64) > 0.9 * (first as f64) || isb(b)) || !rs[..k].iter().all(|(_, _, b)| isb(b)) {
            return Ok(None);
        }
        let head: String = strip(&rs[..k].iter().map(|x| x.1.as_str()).collect::<String>()).to_string();
        let rest: String = strip(&rs[k..].iter().map(|x| x.1.as_str()).collect::<String>()).to_string();
        Ok(if !head.is_empty() && nchars(&rest) >= 3 { Some((head, rest)) } else { None })
    }

    fn table<'a>(&self, tbl: N<'a>) -> R<V> {
        let fl = &self.env.fl;
        let mut rows: Vec<Vec<V>> = Vec::new();
        for (r, tr) in children(Some(tbl), "tr").into_iter().enumerate() {
            let mut row: Vec<V> = Vec::new();
            let mut col: i64 = 0;
            for tc in children(Some(tr), "tc") {
                let hm = attr(Some(tc), "hMerge");
                let vm = attr(Some(tc), "vMerge");
                if matches!(hm, Some("1") | Some("true")) || matches!(vm, Some("1") | Some("true")) {
                    col += 1;
                    continue;
                }
                let tb = child(Some(tc), "txBody");
                let kids: Vec<V> = match tb {
                    Some(tb) => self.env.paragraphs(tb, self.srels, None, None, true)?,
                    None => vec![],
                };
                for k in &kids {
                    let l = k.get("list");
                    k.pop("list");
                    if let Some(l) = l {
                        if l.truthy() && l.get("own").map_or(false, |v| v.truthy()) {
                            k.set("_cellist", l);
                        }
                    }
                }
                let rs = pint_d(attr(Some(tc), "rowSpan").or(Some("1")), 1)?;
                let cs = pint_d(attr(Some(tc), "gridSpan").or(Some("1")), 1)?;
                row.push(dict(vec![("r", V::Int(r as i64)), ("c", V::Int(col)), ("rs", V::Int(rs)), ("cs", V::Int(cs)), ("header", V::Bool(false)), ("kids", list(kids))]));
                col += 1;
            }
            rows.push(row);
        }
        let nonempty: Vec<Vec<V>> = rows.iter().filter(|r| !r.is_empty()).cloned().collect();
        let rows: Vec<Vec<V>> = if nonempty.is_empty() { rows } else { nonempty };
        let ng = children(child(Some(tbl), "tblGrid"), "gridCol").len() as i64;
        let ncols: i64 = if ng != 0 {
            ng
        } else {
            let mut m = 0i64;
            for rw in &rows {
                for c in rw {
                    m = std::cmp::max(m, c.get("c").unwrap().int() + c.get("cs").unwrap().int());
                }
            }
            m
        };
        let rows_v = || list(rows.iter().map(|r| list(r.clone())).collect());
        let mk = |rv: V| dict(vec![("t", s("table")), ("rows", rv), ("ncols", V::Int(ncols)), ("kind", s("native")), ("slide_grid", V::Bool(true))]);
        if fl.tblay {
            let mut full: Vec<V> = Vec::new();
            for rw in &rows {
                for c in rw {
                    for k in c.get("kids").unwrap().items() {
                        if &*get_t(&k) != "p" || has_text(&k) {
                            full.push(k);
                        }
                    }
                }
            }
            let nrows = rows.len();
            if fl.r6_tblrow1 && nrows == 1 && ncols >= 2 && rows.iter().map(|r| r.len()).sum::<usize>() >= 2 && !full.iter().any(|k| k.get("_cellist").map_or(false, |v| v.truthy())) {
                return Ok(mk(rows_v()));
            }
            if full.is_empty() {
                return Ok(dict(vec![("t", s("empty")), ("tbl", mk(rows_v()))]));
            }
            if nrows == 1 || ncols == 1 {
                if fl.tblbul {
                    for k in &full {
                        if let Some(cl) = k.get("_cellist") {
                            if cl.truthy() {
                                k.set("list", cl);
                            }
                        }
                    }
                }
                return Ok(dict(vec![("t", s("unwrap")), ("kids", list(full)), ("tbl", mk(rows_v()))]));
            }
        }
        Ok(mk(rows_v()))
    }

    pub fn shapes<'a>(&mut self, tree: Option<N<'a>>, off: (f64, f64), scale: (f64, f64)) -> R<Vec<Item>> {
        let env = self.env;
        let fl = &env.fl;
        let mut items: Vec<Item> = Vec::new();
        let mut pend: Option<V> = None;
        for sp in elems(tree) {
            let n = ln(sp);
            if fl.hidshape && matches!(n, "sp" | "cxnSp" | "graphicFrame" | "pic" | "grpSp") {
                let cn = desc(Some(sp), "cNvPr");
                if cn.is_some() && matches!(attr_or(cn, "hidden", "0"), "1" | "true") {
                    continue;
                }
            }
            if n == "sp" || n == "cxnSp" {
                let ph = desc(child(Some(sp), "nvSpPr"), "ph");
                let mut ph_type: Option<String> = ph.map(|p| attr_or(Some(p), "type", "body").to_string());
                if matches!(ph_type.as_deref(), Some("dt") | Some("sldNum")) {
                    continue;
                }
                let nt = if ph.is_none() && n == "sp" && fl.namedtitle && fl.namedtitlepptx && off.0 == 0.0 && off.1 == 0.0 { self.named_title(sp, tree.unwrap())? } else { None };
                if nt == Some("title") {
                    ph_type = Some("title".to_string());
                }
                if matches!(ph_type.as_deref(), Some("ftr") | Some("hdr")) {
                    self.saw_ftr = true;
                    let ft = child(Some(sp), "txBody");
                    let key = if ft.is_some() && desc(ft, "fld").is_none() {
                        let parts: Vec<String> = children(ft, "p").iter().map(|t| strip(&desc_texts(*t)).to_string()).collect();
                        strip(&parts.join(" ")).to_string()
                    } else {
                        String::new()
                    };
                    if env.pre {
                        self.ftr_inc.push(key);
                        continue;
                    }
                    let cnt = env.ftr_cnt.get(&key).copied().unwrap_or(0);
                    if key.is_empty() || nchars(&key) < 40 || cnt != 1 {
                        if !key.is_empty() {
                            self.chrome.push((if ph_type.as_deref() == Some("hdr") { "header" } else { "footer" }, key));
                        }
                        continue;
                    }
                    ph_type = None;
                }
                let tb = child(Some(sp), "txBody");
                if n == "sp" && ph.is_none() && desc(Some(sp), "ph").is_none() {
                    self.note_container(sp, tb, off, scale)?;
                }
                let tb = match tb {
                    Some(t) => t,
                    None => {
                        self.note_empty(sp, off, scale);
                        continue;
                    }
                };
                let styles: Option<Styles> = match ph {
                    Some(p) => Some(env.ph_styles(p, tb)?),
                    None => env.tb_styles(tb)?,
                };
                let blv = env.paragraphs(tb, self.srels, ph_type.as_deref(), styles.as_ref(), false)?;
                let mut bl: Vec<V> = blv;
                if bl.is_empty() {
                    self.note_empty(sp, off, scale);
                    continue;
                }
                if nt == Some("sub") {
                    for b in &bl {
                        if &*get_t(b) == "p" && !b.get("list").map_or(false, |l| l.truthy()) {
                            b.set("outline", V::Int(2));
                        }
                    }
                }
                let is_title = ph_type.as_deref().map_or(false, is_title_ph);
                if is_title {
                    if bl.iter().any(|b| b.get("text").is_none()) || bl[0].get("style").is_none() {
                        bail!("keyerror");
                    }
                    let joined: String = bl.iter().map(|b| b.text("text").to_string()).collect::<Vec<_>>().join("\n");
                    let mut parts: Vec<String> = rx19_split(&joined).into_iter().filter(|x| !strip(x).is_empty()).collect();
                    let lvl0 = 1i64;
                    let tail = if fl.titletail { self.title_tail(tb, &bl)? } else { None };
                    if let Some(t) = tail {
                        let st0 = bl[0].get("style").unwrap();
                        let nb = vec![
                            dict(vec![("t", s("p")), ("text", s(&norm_ws(&t.0))), ("style", st0.clone()), ("role", s("paragraph")), ("outline", V::Int(lvl0)), ("slide_title", V::Bool(true)), ("pinfo", dict(vec![("left", V::Int(0)), ("align", s(""))]))]),
                            dict(vec![("t", s("p")), ("text", s(&norm_ws(&t.1))), ("style", st0), ("role", s("paragraph")), ("pinfo", dict(vec![("left", V::Int(0)), ("align", s(""))]))]),
                        ];
                        items.push(Item { bb: env.box_(sp, off, scale)?, kind: "title", bl: list(nb) });
                        continue;
                    }
                    if fl.tjoin2 && parts.len() > 1 {
                        parts = vec![parts.join(" ")];
                    }
                    let st = bl[0].get("style").unwrap();
                    let sel: Vec<String> = if parts.len() > 2 { parts[..2].to_vec() } else { parts };
                    bl = sel
                        .iter()
                        .enumerate()
                        .map(|(i, x)| {
                            dict(vec![
                                ("t", s("p")),
                                ("text", s(&norm_ws(x))),
                                ("style", st.clone()),
                                ("role", s("paragraph")),
                                ("outline", V::Int(lvl0 + std::cmp::min(i as i64, 1))),
                                ("slide_title", V::Bool(i == 0)),
                                ("pinfo", dict(vec![("left", V::Int(0)), ("align", s(""))])),
                            ])
                        })
                        .collect();
                } else if ph.is_some() && matches!(attr(ph, "type"), None | Some("obj") | Some("body")) {
                    if fl.phlabel {
                        let tl: usize = bl.iter().filter(|b| &*get_t(b) == "p").map(|b| nchars(&b.text("text"))).sum();
                        let np = bl.iter().filter(|b| &*get_t(b) == "p").count();
                        if let Some(pd) = &pend {
                            if !pd.get("_tblpend").map_or(false, |v| v.truthy()) && tl > nchars(&pd.text("text")) && (np >= 2 || tl >= 30) {
                                pd.set("_phlab", V::Bool(true));
                            }
                        }
                        pend = None;
                        let pt = attr(ph, "type");
                        if pt == Some("body") && attr(ph, "idx").is_some() && bl.len() == 1 && &*get_t(&bl[0]) == "p" && !bl[0].get("list").map_or(false, |l| l.truthy()) {
                            pend = Some(bl[0].clone());
                            let g = match xfrm(sp)? {
                                Some(x) => Some(x),
                                None => env.ph_geom(sp)?,
                            };
                            bl[0].set("_phgx", g.map_or(V::None, |x| list(x.iter().map(|v| V::Int(*v)).collect())));
                        } else if fl.cltbl && matches!(pt, None | Some("obj")) && attr(ph, "idx").is_some() && bl.len() == 1 && &*get_t(&bl[0]) == "p" && !bl[0].get("list").map_or(false, |l| l.truthy()) {
                            pend = Some(bl[0].clone());
                            bl[0].set("_tblpend", V::Bool(true));
                            let g = match xfrm(sp)? {
                                Some(x) => Some(x),
                                None => env.ph_geom(sp)?,
                            };
                            bl[0].set("_phgx", g.map_or(V::None, |x| list(x.iter().map(|v| V::Int(*v)).collect())));
                        }
                    }
                }
                if ph_type.as_deref() == Some("subTitle") {
                    for b in &bl {
                        b.set("_subph", V::Bool(true));
                        if !b.get("list").and_then(|l| l.get("own")).map_or(false, |v| v.truthy()) {
                            b.pop("list");
                        }
                    }
                }
                let kind = if is_title { "title" } else { "text" };
                let bll = list(bl);
                items.push(Item { bb: env.box_(sp, off, scale)?, kind, bl: bll.clone() });
                let spp = child(Some(sp), "spPr");
                let g = if spp.is_some() { child(spp, "prstGeom") } else { None };
                let ll = if spp.is_some() { child(spp, "ln") } else { None };
                let info = dict(vec![
                    ("fill", V::Bool(spp.is_some() && (child(spp, "solidFill").is_some() || child(spp, "gradFill").is_some()))),
                    ("line", V::Bool(ll.is_some() && child(ll, "solidFill").is_some())),
                    ("prst", s(if g.is_some() { attr_or(g, "prst", "") } else { "" })),
                ]);
                self.shpinfo.push((bll, info));
            } else if n == "pic" {
                let cnv = desc(Some(sp), "cNvPr");
                let descr = attr(cnv, "descr").unwrap_or("");
                let title = attr(cnv, "title");
                let alt = strip(&format!("{}{}", descr, match title {
                    Some(t) if !t.is_empty() => format!(" {}", t),
                    _ => String::new(),
                }))
                .to_string();
                let blip = desc(Some(sp), "blip");
                let src: Option<String> = match blip {
                    Some(b) => Some(self.srels.get(rid(Some(b), "embed")).map(|r| r.tgt.clone()).unwrap_or_default()),
                    None => None,
                };
                let srcv = match &src {
                    Some(x) if !x.is_empty() => s(x),
                    _ => V::None,
                };
                items.push(Item { bb: env.box_(sp, off, scale)?, kind: "figure", bl: list(vec![dict(vec![("t", s("figure")), ("kind", s("image")), ("alt", s(&alt)), ("src", srcv)])]) });
            } else if n == "graphicFrame" {
                let gd = desc(Some(sp), "graphicData");
                let uri = if gd.is_some() { attr_or(gd, "uri", "") } else { "" };
                let bb = env.box_(sp, off, scale)?;
                if desc(gd, "tbl").is_some() {
                    let tblnode = desc(gd, "tbl").unwrap();
                    let mut t = self.table(tblnode)?;
                    if fl.tblover2 && bb.is_some() {
                        let gc: Vec<i64> = children(child(Some(tblnode), "tblGrid"), "gridCol").iter().map(|g| pint_d(attr(Some(*g), "w"), 0)).collect::<R<Vec<_>>>()?;
                        let rh: Vec<i64> = children(Some(tblnode), "tr").iter().map(|tr| pint_d(attr(Some(*tr), "h"), 0)).collect::<R<Vec<_>>>()?;
                        let tt = match &*t.text("t") {
                            "empty" | "unwrap" => t.get("tbl").unwrap(),
                            _ => t.clone(),
                        };
                        if gc.iter().sum::<i64>() > 0 && rh.iter().sum::<i64>() > 0 {
                            self.tblgeo.push(TblGeo { tt, bb: bb.unwrap(), gc, rh });
                        }
                    }
                    let tkind = t.text("t");
                    let mut have_t = true;
                    if &*tkind == "empty" {
                        items.push(Item { bb, kind: "_tblay_empty", bl: list(vec![t.get("tbl").unwrap()]) });
                        have_t = false;
                    } else if &*tkind == "unwrap" {
                        let prevt = items.iter().rev().find(|it| matches!(it.kind, "table" | "text" | "figure"));
                        let tbl = t.get("tbl").unwrap();
                        let ok = match prevt {
                            Some(pv) if pv.kind == "table" => {
                                let pn = pv.bl.items()[0].get("ncols");
                                let tn = tbl.get("ncols").unwrap();
                                pn.map_or(false, |p| py_eq(&p, &tn)) && tn.int() > 1
                            }
                            _ => false,
                        };
                        if ok {
                            t = tbl;
                        } else {
                            items.push(Item { bb, kind: "text", bl: t.get("kids").unwrap() });
                            have_t = false;
                        }
                    }
                    if have_t {
                        if let Some(pd) = &pend {
                            if pd.get("_tblpend").map_or(false, |v| v.truthy()) || fl.cltbl {
                                if desc(child(Some(sp), "nvGraphicFramePr"), "ph").is_some() {
                                    pd.set("_phlab", V::Bool(true));
                                }
                                pend = None;
                            }
                        }
                        items.push(Item { bb, kind: "table", bl: list(vec![t]) });
                    }
                } else if uri.ends_with("/chart") {
                    let ph = match env.py {
                        Some(p) => p,
                        None => bail!("chart"),
                    };
                    let c = desc(gd, "chart");
                    let tgt = self.srels.get(rid(c, "id")).map(|r| r.tgt.clone()).unwrap_or_default();
                    let alt0 = attr(desc(Some(sp), "cNvPr"), "descr").unwrap_or("").to_string();
                    let b = dict(vec![("t", s("figure")), ("kind", s("chart")), ("alt", s(&alt0)), ("src", if tgt.is_empty() { V::None } else { s(&tgt) })]);
                    let intgt = env.z.has(&tgt);
                    if intgt {
                        let bytes = env.z.read(&tgt)?;
                        let (tab, title) = ph.chart_table(&bytes)?;
                        if let Some(tab) = tab {
                            b.set("data", tab);
                            if alt0.is_empty() {
                                b.set("alt", s(if fl.charttl { "" } else { &title }));
                            }
                        }
                    }
                    let mut lbl: Vec<V> = Vec::new();
                    if fl.charttl && intgt {
                        let bytes = env.z.read(&tgt)?;
                        for x in ph.chart_labels(&bytes)? {
                            lbl.push(dict(vec![("t", s("p")), ("text", s(&x)), ("role", s("paragraph")), ("in_diagram", V::Bool(true)), ("chart_lbl", V::Bool(true))]));
                        }
                    }
                    lbl.push(b);
                    items.push(Item { bb, kind: "figure", bl: list(lbl) });
                } else if uri.ends_with("/diagram") {
                    if !fl.smart {
                        bail!("diagram");
                    }
                    let sa = env.smartart(gd, self.srels)?;
                    for b in &sa {
                        b.set("in_diagram", V::Bool(true));
                    }
                    items.push(Item { bb, kind: "text", bl: list(sa) });
                } else {
                    if let Some(ole) = desc(gd, "oleObj") {
                        if env.depth < 1 {
                            let prog = attr_or(Some(ole), "progId", "");
                            let spec = ["PowerPoint.Slide", "PowerPoint.Show", "Excel.Sheet", "Excel.Chart", "Word.Document"].iter().any(|p| prog.starts_with(p));
                            let tgt = self.srels.get(rid(Some(ole), "id")).map(|r| r.tgt.clone()).unwrap_or_default();
                            if spec && env.z.has(&tgt) {
                                bail!("ole-embedded");
                            }
                        }
                    }
                    let cn = desc(Some(sp), "cNvPr");
                    let alt = attr(cn, "descr").unwrap_or("");
                    items.push(Item { bb, kind: "figure", bl: list(vec![dict(vec![("t", s("figure")), ("kind", s("ole")), ("alt", s(alt)), ("src", V::None)])]) });
                }
            } else if n == "grpSp" {
                let gx = desc(child(Some(sp), "grpSpPr"), "xfrm");
                let (mut o2, mut s2) = (off, scale);
                if let Some(gx) = gx {
                    let (o, e, co, ce) = (child(Some(gx), "off"), child(Some(gx), "ext"), child(Some(gx), "chOff"), child(Some(gx), "chExt"));
                    if o.is_some() && e.is_some() && co.is_some() && ce.is_some() {
                        let gi = |nn: Option<N>, k: &str, d: i64| -> R<i64> {
                            match attr(nn, k) {
                                None => Ok(d),
                                Some(x) => pint(x),
                            }
                        };
                        let ecx = gi(e, "cx", 1)?;
                        let cecx = gi(ce, "cx", 1)?;
                        let sx = big(ecx)? / big(std::cmp::max(1, cecx))?;
                        let ecy = gi(e, "cy", 1)?;
                        let cecy = gi(ce, "cy", 1)?;
                        let sy = big(ecy)? / big(std::cmp::max(1, cecy))?;
                        let ox = big(gi(o, "x", 0)?)?;
                        let cox = big(gi(co, "x", 0)?)?;
                        let oy = big(gi(o, "y", 0)?)?;
                        let coy = big(gi(co, "y", 0)?)?;
                        o2 = (off.0 + scale.0 * (ox - sx * cox), off.1 + scale.1 * (oy - sy * coy));
                        s2 = (scale.0 * sx, scale.1 * sy);
                    }
                }
                let sub = self.shapes(Some(sp), o2, s2)?;
                items.extend(sub);
            } else if n == "AlternateContent" {
                let ch = child(Some(sp), "Choice");
                let use_ = match ch {
                    Some(c) if c.children().filter(|x| x.is_element()).count() > 0 => Some(c),
                    _ => child(Some(sp), "Fallback"),
                };
                if let Some(u) = use_ {
                    let sub = self.shapes(Some(u), off, scale)?;
                    items.extend(sub);
                }
            }
        }
        if items.iter().any(|it| it.kind == "_tblay_empty") {
            let inside = |b: &Option<[f64; 4]>, tb: &Option<[f64; 4]>| -> bool {
                match (b, tb) {
                    (Some(b), Some(tb)) => {
                        let (cx, cy) = (b[0] + b[2] / 2.0, b[1] + b[3] / 2.0);
                        tb[0] <= cx && cx <= tb[0] + tb[2] && tb[1] <= cy && cy <= tb[1] + tb[3]
                    }
                    _ => false,
                }
            };
            let mut out: Vec<Item> = Vec::new();
            for it in &items {
                if it.kind == "_tblay_empty" {
                    if items.iter().any(|o| o.kind == "text" && inside(&o.bb, &it.bb)) {
                        out.push(Item { bb: it.bb, kind: "table", bl: it.bl.clone() });
                    }
                    continue;
                }
                out.push(it.clone());
            }
            items = out;
        }
        if fl.ragchart && items.iter().any(|it| it.kind == "figure" && it.bl.items().first().map_or(false, |b| b.get("data").map_or(false, |d| d.truthy()))) {
            if items.iter().any(|it| it.kind == "table" && it.bl.items().first().map_or(false, |b| b.get("rows").map_or(false, |d| d.truthy()))) {
                bail!("ragchart");
            }
        }
        Ok(items)
    }
}

pub fn order(items: Vec<Item>, row_top: bool) -> R<Vec<Item>> {
    order_opt(items, row_top, None)
}
#[derive(Clone, Copy)]
pub struct XyOpt {
    pub w: f64,
    pub h: f64,
    pub cardcols: bool,
    pub units: bool,
    pub headcols: bool,
}
pub fn order_opt(items: Vec<Item>, row_top: bool, opt: Option<&XyOpt>) -> R<Vec<Item>> {
    let titles: Vec<Item> = items.iter().filter(|i| i.kind == "title").cloned().collect();
    let rest: Vec<Item> = items.iter().filter(|i| i.kind != "title").cloned().collect();
    let nobox: Vec<Item> = rest.iter().filter(|i| i.bb.is_none()).cloned().collect();
    let mut rest: Vec<Item> = rest.into_iter().filter(|i| i.bb.is_some()).collect();
    for i in &rest {
        let b = i.bb.unwrap();
        if b.iter().any(|x| x.is_nan()) {
            bail!("nan");
        }
    }
    rest.sort_by(|a, b| {
        let (x, y) = (a.bb.unwrap(), b.bb.unwrap());
        x[1].partial_cmp(&y[1]).unwrap().then(x[0].partial_cmp(&y[0]).unwrap())
    });
    if row_top {
        if rest.len() > 400 {
            bail!("many-items");
        }
        let idx: Vec<usize> = (0..rest.len()).collect();
        let ord = xycut(&rest, idx, 45720.0, 0.15, opt)?;
        let mut out = titles;
        out.extend(ord.into_iter().map(|i| rest[i].clone()));
        out.extend(nobox);
        return Ok(out);
    }
    struct Row {
        items: Vec<Item>,
        y1: f64,
        h: f64,
    }
    let mut rows: Vec<Row> = Vec::new();
    for it in rest {
        let b = it.bb.unwrap();
        let (y0, y1) = (b[1], b[1] + b[3]);
        if !rows.is_empty() && y0 < rows.last().unwrap().y1 - 0.3 * f64::min(b[3], rows.last().unwrap().h) && b[3] > 0.0 {
            let l = rows.last_mut().unwrap();
            l.items.push(it);
            if y1 > l.y1 {
                l.y1 = y1;
            }
        } else {
            rows.push(Row { items: vec![it], y1, h: f64::max(1.0, b[3]) });
        }
    }
    let mut out = titles;
    for mut r in rows {
        r.items.sort_by(|a, b| a.bb.unwrap()[0].partial_cmp(&b.bb.unwrap()[0]).unwrap());
        out.extend(r.items);
    }
    out.extend(nobox);
    Ok(out)
}

fn xycut(all: &[Item], its: Vec<usize>, tol: f64, ov: f64, opt: Option<&XyOpt>) -> R<Vec<usize>> {
    if its.len() <= 1 {
        return Ok(its);
    }
    let bb = |i: usize| all[i].bb.unwrap();
    for ax in [1usize, 0usize] {
        let mut srt = its.clone();
        srt.sort_by(|&a, &b| bb(a)[ax].partial_cmp(&bb(b)[ax]).unwrap().then(bb(a)[1 - ax].partial_cmp(&bb(b)[1 - ax]).unwrap()));
        let mut groups: Vec<Vec<usize>> = Vec::new();
        let mut cur: Vec<usize> = Vec::new();
        let mut end: Option<f64> = None;
        let mut esz = 0.0f64;
        for &it in &srt {
            let a0 = bb(it)[ax];
            let a1 = bb(it)[ax] + bb(it)[ax + 2];
            if !cur.is_empty() && a0 >= end.unwrap() + tol - ov * f64::max(bb(it)[ax + 2], esz) {
                groups.push(std::mem::take(&mut cur));
                end = None;
                esz = 0.0;
            }
            cur.push(it);
            if end.is_none() || a1 > end.unwrap() {
                end = Some(a1);
                esz = bb(it)[ax + 2];
            }
        }
        groups.push(cur);
        if let Some(o) = opt {
            if ax == 0 && groups.len() > 1 && o.units {
                groups = crate::e2e_ppt::shapegrid::side_labels(all, groups, o.w);
            }
        }
        if groups.len() > 1 {
            if let Some(o) = opt {
                if ax == 1 && o.cardcols {
                    groups = crate::e2e_ppt::shapegrid::card_bands(all, groups, o.w, o.h, o.headcols)?;
                }
            }
            let mut out = Vec::new();
            for g in groups {
                out.extend(xycut(all, g, tol, ov, opt)?);
            }
            return Ok(out);
        }
    }
    let x0 = its.iter().map(|&i| bb(i)[0]).fold(f64::INFINITY, f64::min);
    let x1 = its.iter().map(|&i| bb(i)[0] + bb(i)[2]).fold(f64::NEG_INFINITY, f64::max);
    let mut wide: Vec<usize> = its.iter().copied().filter(|&i| bb(i)[2] >= 0.6 * (x1 - x0) && bb(i)[2] > 0.0).collect();
    if !wide.is_empty() && its.len() >= 4 && its.len() - wide.len() >= 2 {
        let y0 = its.iter().map(|&i| bb(i)[1]).fold(f64::INFINITY, f64::min);
        let y1 = its.iter().map(|&i| bb(i)[1] + bb(i)[3]).fold(f64::NEG_INFINITY, f64::max);
        let bg: Vec<usize> = wide.iter().copied().filter(|&w| bb(w)[3] >= 0.6 * (y1 - y0)).collect();
        wide.retain(|w| !bg.contains(w));
        let rest: Vec<usize> = its.iter().copied().filter(|i| !wide.contains(i) && !bg.contains(i)).collect();
        let mut out = xycut(all, rest, tol, ov, opt)?;
        let mut bgs = bg.clone();
        bgs.sort_by(|&a, &b| bb(a)[1].partial_cmp(&bb(b)[1]).unwrap().then(bb(a)[0].partial_cmp(&bb(b)[0]).unwrap()));
        if opt.map_or(false, |o| o.units) && !bgs.is_empty() {
            let y = bg.iter().map(|&i| bb(i)[1]).fold(f64::INFINITY, f64::min);
            let up: Vec<usize> = out.iter().copied().filter(|&i| bb(i)[1] + bb(i)[3] / 2.0 < y).collect();
            let mut o2 = up.clone();
            o2.extend(bgs);
            o2.extend(out.iter().copied().filter(|i| !up.contains(i)));
            out = o2;
        } else {
            let mut o2 = bgs;
            o2.extend(out);
            out = o2;
        }
        let mut ws = wide.clone();
        ws.sort_by(|&a, &b| bb(a)[1].partial_cmp(&bb(b)[1]).unwrap());
        for w in ws {
            let cy = bb(w)[1] + bb(w)[3] / 2.0;
            let pos = out.iter().position(|&i| bb(i)[1] >= cy).unwrap_or(out.len());
            out.insert(pos, w);
        }
        return Ok(out);
    }
    if its.len() >= 4 {
        let ext = x1 - x0;
        let base: Vec<usize> = its.iter().copied().filter(|&i| bb(i)[2] < 0.45 * ext).collect();
        let cross: Vec<usize> = its.iter().copied().filter(|&i| bb(i)[2] >= 0.45 * ext).collect();
        if !cross.is_empty() && base.len() >= 2 {
            let mut groups: Vec<Vec<usize>> = Vec::new();
            let mut cur: Vec<usize> = Vec::new();
            let mut end: Option<f64> = None;
            let mut esz = 0.0f64;
            let mut sb = base.clone();
            sb.sort_by(|&a, &b| bb(a)[0].partial_cmp(&bb(b)[0]).unwrap().then(bb(a)[1].partial_cmp(&bb(b)[1]).unwrap()));
            for it in sb {
                if !cur.is_empty() && bb(it)[0] >= end.unwrap() + tol - ov * f64::max(bb(it)[2], esz) {
                    groups.push(std::mem::take(&mut cur));
                    end = None;
                    esz = 0.0;
                }
                cur.push(it);
                if end.is_none() || bb(it)[0] + bb(it)[2] > end.unwrap() {
                    end = Some(bb(it)[0] + bb(it)[2]);
                    esz = bb(it)[2];
                }
            }
            groups.push(cur);
            if groups.len() > 1 {
                let starts: Vec<f64> = groups.iter().map(|g| g.iter().map(|&i| bb(i)[0]).fold(f64::INFINITY, f64::min)).collect();
                for &w in &cross {
                    let k = starts.iter().enumerate().filter(|(_, &st)| st <= bb(w)[0] + tol).map(|(j, _)| j).max().unwrap_or(0);
                    groups[k].push(w);
                }
                let mut out = Vec::new();
                for g in groups {
                    out.extend(xycut(all, g, tol, ov, opt)?);
                }
                return Ok(out);
            }
        }
    }
    struct Row {
        items: Vec<usize>,
        y1: f64,
        h: f64,
    }
    let mut rows: Vec<Row> = Vec::new();
    let mut srt = its.clone();
    srt.sort_by(|&a, &b| bb(a)[1].partial_cmp(&bb(b)[1]).unwrap().then(bb(a)[0].partial_cmp(&bb(b)[0]).unwrap()));
    for it in srt {
        let b = bb(it);
        let (y0, y1) = (b[1], b[1] + b[3]);
        if !rows.is_empty() && y0 < rows.last().unwrap().y1 - 0.3 * f64::min(b[3], rows.last().unwrap().h) && b[3] > 0.0 {
            rows.last_mut().unwrap().items.push(it);
        } else {
            rows.push(Row { items: vec![it], y1, h: f64::max(1.0, b[3]) });
        }
    }
    let mut out = Vec::new();
    for mut r in rows {
        r.items.sort_by(|&a, &b| bb(a)[0].partial_cmp(&bb(b)[0]).unwrap());
        if opt.map_or(false, |o| o.units) {
            let line = &mut r.items;
            for k in 1..line.len() {
                let p = bb(line[k]);
                let mut m = k;
                while m > 0 && p[1] + p[3] <= bb(line[m - 1])[1] + 0.25 * p[3] && {
                    let q = bb(line[m - 1]);
                    f64::min(p[0] + p[2], q[0] + q[2]) - f64::max(p[0], q[0]) >= 0.5 * f64::min(p[2], q[2])
                } {
                    line.swap(m - 1, m);
                    m -= 1;
                }
            }
        }
        out.extend(r.items);
    }
    Ok(out)
}

fn item_eq(a: &Item, b: &Item) -> bool {
    let bb_eq = match (&a.bb, &b.bb) {
        (None, None) => true,
        (Some(x), Some(y)) => x == y,
        _ => false,
    };
    bb_eq && a.kind == b.kind && (a.bl.ptr_eq(&b.bl) || py_eq(&a.bl, &b.bl))
}
pub fn tbl_over(items: Vec<Item>, geo: &[TblGeo]) -> R<Vec<Item>> {
    let mut out: Vec<Item> = items.clone();
    for it in &items {
        let bb = match it.bb {
            Some(b) if it.kind == "text" && b[2] > 0.0 && b[3] > 0.0 => b,
            _ => continue,
        };
        let bl = it.bl.items();
        if bl.is_empty() || bl.iter().any(|b| &*get_t(b) != "p") {
            continue;
        }
        if !bl.iter().any(|b| has_text(b)) {
            continue;
        }
        for tit in &items {
            if tit.kind != "table" {
                continue;
            }
            let first = match tit.bl.items().into_iter().next() {
                Some(f) => f,
                None => continue,
            };
            let g = match geo.iter().find(|g| g.tt.ptr_eq(&first)) {
                Some(g) => g,
                None => continue,
            };
            let fb = g.bb;
            let (gc, rh) = (&g.gc, &g.rh);
            let sx = fb[2] / (gc.iter().sum::<i64>() as f64);
            let sy = fb[3] / (rh.iter().sum::<i64>() as f64);
            let mut xs = vec![fb[0]];
            let mut ys = vec![fb[1]];
            for w in gc {
                let l = *xs.last().unwrap();
                xs.push(l + (*w as f64) * sx);
            }
            for h in rh {
                let l = *ys.last().unwrap();
                ys.push(l + (*h as f64) * sy);
            }
            let area = bb[2] * bb[3];
            let mut hit: Option<V> = None;
            for row in first.get("rows").unwrap().items() {
                for c in row.items() {
                    let (cc, cs) = (c.get("c").unwrap().int(), c.get("cs").unwrap().int());
                    let (cr, rs) = (c.get("r").unwrap().int(), c.get("rs").unwrap().int());
                    let c0 = cc;
                    let c1 = std::cmp::min(cc + cs, gc.len() as i64);
                    let r0 = cr;
                    let r1 = std::cmp::min(cr + rs, rh.len() as i64);
                    if c0 >= gc.len() as i64 || r0 >= rh.len() as i64 {
                        continue;
                    }
                    if c0 < 0 || c1 < 0 || r0 < 0 || r1 < 0 {
                        bail!("neg-index");
                    }
                    let ix = f64::min(bb[0] + bb[2], xs[c1 as usize]) - f64::max(bb[0], xs[c0 as usize]);
                    let iy = f64::min(bb[1] + bb[3], ys[r1 as usize]) - f64::max(bb[1], ys[r0 as usize]);
                    if ix > 0.0 && iy > 0.0 && ix * iy >= 0.8 * area {
                        hit = Some(c.clone());
                    }
                }
            }
            if let Some(h) = hit {
                let kids = h.get("kids").unwrap().items();
                if !kids.iter().any(|k| &*get_t(k) != "p" || has_text(k)) {
                    h.set("kids", list(bl.iter().map(|b| b.copy()).collect()));
                    if let Some(p) = out.iter().position(|o| o.bl.ptr_eq(&it.bl) || item_eq(o, it)) {
                        out.remove(p);
                    }
                    break;
                }
            }
        }
    }
    Ok(out)
}

impl<'z> Env<'z> {
    pub fn inherited_pics(&self, part: &str) -> R<(Vec<Item>, bool)> {
        if !self.cache.borrow().inh.contains_key(part) {
            let pd = get_doc(self.z, self.cache, part)?;
            let root = pd.doc.root_element();
            let prels = get_rels(self.z, self.cache, part)?;
            let mut out: Vec<(Option<[f64; 4]>, V)> = Vec::new();
            let full = 0.9 * (self.w * EMU) * (self.h * EMU);
            let tree = desc(Some(root), "spTree");
            if let Some(tree) = tree {
                for sp in tree.descendants().filter(|c| c.is_element()) {
                    if ln(sp) != "pic" || desc(Some(sp), "ph").is_some() {
                        continue;
                    }
                    let bb = self.box_(sp, (0.0, 0.0), (1.0, 1.0))?;
                    if let Some(b) = bb {
                        if b[2] * b[3] >= full {
                            continue;
                        }
                        if b[2] * b[3] < 0.001 * (self.w * EMU) * (self.h * EMU) {
                            continue;
                        }
                    }
                    let blip = desc(Some(sp), "blip");
                    let src = match blip {
                        Some(bl) => Some(prels.get(rid(Some(bl), "embed")).map(|r| r.tgt.clone()).unwrap_or_default()),
                        None => None,
                    };
                    let cnv = desc(Some(sp), "cNvPr");
                    let alt = strip(attr(cnv, "descr").unwrap_or("")).to_string();
                    let srcv = match &src {
                        Some(x) if !x.is_empty() => s(x),
                        _ => V::None,
                    };
                    out.push((bb, dict(vec![("t", s("figure")), ("kind", s("image")), ("alt", s(&alt)), ("src", srcv), ("inherited", V::Bool(true))])));
                }
            }
            let show = !matches!(attr(Some(root), "showMasterSp"), Some("0") | Some("false"));
            self.cache.borrow_mut().inh.insert(part.to_string(), (out, show));
        }
        let c = self.cache.borrow();
        let (v, show) = c.inh.get(part).unwrap();
        Ok((v.iter().map(|(bb, f)| Item { bb: *bb, kind: "figure", bl: list(vec![f.copy()]) }).collect(), *show))
    }
}

pub struct SlideOut {
    pub srels: Rc<Rels>,
    pub items: Vec<Item>,
    pub layout: Option<String>,
    pub master: Option<String>,
    pub conts: Vec<[f64; 4]>,
    pub empties: Vec<[f64; 4]>,
    pub shpinfo: Vec<(V, V)>,
    pub ftr_inc: Vec<String>,
    pub chrome: Vec<(&'static str, String)>,
    pub row_top: bool,
    pub ftr_dep: bool,
}

pub fn slide_items(z: &Zip, cache: &RefCell<Cache>, part: &str, fl: &Flags, w: f64, h: f64, pre: bool, ftr_cnt: HashMap<String, i64>, row_top: bool, py: Option<&dyn PyHooks>, depth: i64) -> R<SlideOut> {
    let mut tt = std::time::Instant::now();
    let pd = get_doc(z, cache, part)?;
    super::tick("parse", &mut tt);
    let root = pd.doc.root_element();
    let srels = get_rels(z, cache, part)?;
    let tree = desc(Some(root), "spTree");
    let layout = srels.order.iter().filter_map(|k| srels.map.get(k)).find(|r| r.typ == "slideLayout" && z.has(&r.tgt)).map(|r| r.tgt.clone());
    let master = match &layout {
        Some(l) => {
            let lr = get_rels(z, cache, l)?;
            lr.order.iter().filter_map(|k| lr.map.get(k)).find(|r| r.typ == "slideMaster" && z.has(&r.tgt)).map(|r| r.tgt.clone())
        }
        None => None,
    };
    let env = Env { z, fl: fl.clone(), w, h, pre, ftr_cnt, layout: layout.clone(), master: master.clone(), cache, py, depth };
    let mut inh: Vec<Item> = Vec::new();
    if let Some(l) = &layout {
        let (li, lshow) = env.inherited_pics(l)?;
        inh.extend(li);
        if let Some(m) = &master {
            if lshow && !matches!(attr(Some(root), "showMasterSp"), Some("0") | Some("false")) {
                inh.extend(env.inherited_pics(m)?.0);
            }
        }
    }
    let mut seen: Vec<(Option<[i64; 4]>, Option<String>)> = Vec::new();
    let mut uniq: Vec<Item> = Vec::new();
    for it in inh {
        let key_bb = match it.bb {
            Some(b) => {
                let mut k = [0i64; 4];
                for i in 0..4 {
                    let v = b[i] / 1e4;
                    if !v.is_finite() {
                        bail!("nonfinite");
                    }
                    k[i] = v.round_ties_even() as i64;
                }
                Some(k)
            }
            None => None,
        };
        let src = it.bl.items()[0].get("src").and_then(|v| if let V::Str(x) = v { Some(x.to_string()) } else { None });
        let key = (key_bb, src);
        if !seen.contains(&key) {
            seen.push(key);
            uniq.push(it);
        }
    }
    super::tick("rels+inh", &mut tt);
    let mut sh = Sh::new(&env, &srels);
    let mut shp = sh.shapes(tree, (0.0, 0.0), (1.0, 1.0))?;
    super::tick("shapes", &mut tt);
    if fl.tblover2 && !sh.tblgeo.is_empty() {
        shp = tbl_over(shp, &sh.tblgeo)?;
    }
    let (ww, hh) = (w * EMU, h * EMU);
    shp.retain(|it| !match it.bb {
        Some(b) => b[0] + b[2] <= 0.0 || b[1] + b[3] <= 0.0 || b[0] >= ww || b[1] >= hh,
        None => false,
    });
    let mut all = uniq;
    all.extend(shp);
    let items = order(all, row_top)?;
    let ftr_dep = sh.saw_ftr;
    let empties = std::mem::take(&mut sh.empties);
    let SlideOutParts { conts, shpinfo, ftr_inc, chrome } = SlideOutParts { conts: sh.conts, shpinfo: sh.shpinfo, ftr_inc: sh.ftr_inc, chrome: sh.chrome };
    Ok(SlideOut { srels, items, layout, master, conts, empties, shpinfo, ftr_inc, chrome, row_top, ftr_dep })
}
struct SlideOutParts {
    conts: Vec<[f64; 4]>,
    shpinfo: Vec<(V, V)>,
    ftr_inc: Vec<String>,
    chrome: Vec<(&'static str, String)>,
}
#[allow(dead_code)]
fn _unused() {
    let _ = isalnum('a');
}

fn p_block(text: &str) -> V {
    dict(vec![("t", s("p")), ("text", s(text)), ("role", s("paragraph")), ("style", dict(vec![]))])
}
impl<'z> Env<'z> {
    fn parse_part_opt(&self, name: &str) -> R<Option<Rc<FxPart>>> {
        if !self.z.has(name) {
            return Ok(None);
        }
        let raw = self.z.read(name)?;
        if raw.windows(4).any(|w| w == b"<!--") || (raw.windows(2).any(|w| w == b"<?") && !raw.starts_with(b"<?xml")) {
            bail!("diagram part comment / pi");
        }
        Ok(Some(get_doc(self.z, self.cache, name)?))
    }
    pub fn smartart<'a>(&self, gd: Option<N<'a>>, srels: &Rels) -> R<Vec<V>> {
        let dm = rid(desc(gd, "relIds"), "dm");
        let tgt = match dm {
            Some(d) => srels.get(Some(d)).map(|r| r.tgt.clone()).unwrap_or_default(),
            None => String::new(),
        };
        let mut out: Vec<V> = vec![];
        if !self.z.has(&tgt) {
            return Ok(out);
        }
        let pd = match self.parse_part_opt(&tgt)? {
            Some(p) => p,
            None => return Ok(out),
        };
        let root = pd.doc.root_element();
        let ext = root.descendants().find(|x| x.is_element() && ln(*x) == "dataModelExt");
        let drw = match ext {
            Some(e) => match attr(Some(e), "relId") {
                Some(r) => srels.get(Some(r)).map(|r| r.tgt.clone()).unwrap_or_default(),
                None => String::new(),
            },
            None => String::new(),
        };
        if self.z.has(&drw) {
            let dd = self.parse_part_opt(&drw)?;
            let mut blocks: Vec<V> = vec![];
            if let Some(dd) = &dd {
                let droot = dd.doc.root_element();
                if self.fl.smartgrid {
                    if let Some(tab) = self.smart_grid(droot, srels)? {
                        return Ok(vec![tab]);
                    }
                }
                for sp in droot.descendants().filter(|x| x.is_element()) {
                    if ln(sp) == "sp" {
                        if let Some(tb) = child(Some(sp), "txBody") {
                            let st = lst(child(Some(tb), "lstStyle"))?;
                            let bl_ = self.paragraphs(tb, srels, None, if st.is_empty() { None } else { Some(&st) }, false)?;
                            if self.fl.dgmlead {
                                self.dgm_lead(&bl_)?;
                            }
                            blocks.extend(bl_);
                        }
                    }
                }
            }
            if blocks.iter().any(|b| !blank_s(&b.text("text"))) {
                return Ok(blocks);
            }
        }
        let mut typ: Vec<(Option<String>, String)> = vec![];
        let mut text: Vec<(Option<String>, String)> = vec![];
        let mut bold_: Vec<(Option<String>, bool)> = vec![];
        fn setk<T>(v: &mut Vec<(Option<String>, T)>, k: Option<String>, x: T) {
            match v.iter_mut().find(|e| e.0 == k) {
                Some(e) => e.1 = x,
                None => v.push((k, x)),
            }
        }
        for pt in root.descendants().filter(|x| x.is_element() && ln(*x) == "pt") {
            let mid = attr(Some(pt), "modelId").map(|x| x.to_string());
            setk(&mut typ, mid.clone(), attr_or(Some(pt), "type", "node").to_string());
            let tb = child(Some(pt), "t");
            let b = match tb {
                Some(tb) => {
                    let a = tb.descendants().any(|x| x.is_element() && ln(x) == "rPr" && matches!(attr(Some(x), "b"), Some("1") | Some("true")));
                    let bb = tb.descendants().any(|x| {
                        x.is_element() && ln(x) == "rPr" && matches!(attr(Some(x), "b"), Some("0") | Some("false")) && x.parent().map_or(false, |p| p.is_element() && ln(p) == "r")
                    });
                    a && !bb
                }
                None => false,
            };
            setk(&mut bold_, mid.clone(), b);
            let mut parts: Vec<String> = vec![];
            for p_ in children(tb, "p") {
                let ts: Vec<String> = p_.descendants().filter(|x| x.is_element() && ln(*x) == "t").map(|x| crate::e2e_ppt::fxml::text(x)).collect();
                parts.push(strip(&ts.join(" ")).to_string());
            }
            setk(&mut text, mid, strip(&parts.join(" ")).to_string());
        }
        let mut kids: Vec<(Option<String>, Vec<(i64, Option<String>)>)> = vec![];
        for c in root.descendants().filter(|x| x.is_element() && ln(*x) == "cxn") {
            if attr_or(Some(c), "type", "parOf") == "parOf" {
                let so = match attr(Some(c), "srcOrd") {
                    None | Some("") => 0,
                    Some(x) => match py_int(x)? {
                        Some(v) => v,
                        None => bail!("srcOrd valueerror"),
                    },
                };
                let src = attr(Some(c), "srcId").map(|x| x.to_string());
                let dst = attr(Some(c), "destId").map(|x| x.to_string());
                if dst.is_none() {
                    bail!("destId none");
                }
                match kids.iter_mut().find(|e| e.0 == src) {
                    Some(e) => e.1.push((so, dst)),
                    None => kids.push((src, vec![(so, dst)])),
                }
            }
        }
        let docs: Vec<&Option<String>> = typ.iter().filter(|(_, t)| t == "doc").map(|(m, _)| m).collect();
        let getv = |v: &Vec<(Option<String>, String)>, k: &Option<String>| v.iter().find(|e| &e.0 == k).map(|e| e.1.clone());
        if docs.is_empty() {
            for (mid, t) in &typ {
                if t == "node" {
                    if let Some(x) = getv(&text, mid) {
                        if !x.is_empty() {
                            out.push(p_block(&x));
                        }
                    }
                }
            }
            return Ok(out);
        }
        let mut presof: Vec<(Option<String>, Vec<Option<String>>)> = vec![];
        for c in root.descendants().filter(|x| x.is_element() && ln(*x) == "cxn") {
            if attr(Some(c), "type") == Some("presOf") {
                let src = attr(Some(c), "srcId").map(|x| x.to_string());
                let dst = attr(Some(c), "destId").map(|x| x.to_string());
                match presof.iter_mut().find(|e| e.0 == src) {
                    Some(e) => {
                        if !e.1.contains(&dst) {
                            e.1.push(dst)
                        }
                    }
                    None => presof.push((src, vec![dst])),
                }
            }
        }
        let mut dgmbul = self.fl.dgmbul;
        if dgmbul {
            let lo = rid(desc(gd, "relIds"), "lo");
            let lot = match lo {
                Some(l) => srels.get(Some(l)).map(|r| r.tgt.clone()).unwrap_or_default(),
                None => String::new(),
            };
            if self.z.has(&lot) {
                if let Some(lr) = self.parse_part_opt(&lot)? {
                    if lr.doc.root_element().descendants().any(|x| x.is_element() && ln(x) == "param" && attr(Some(x), "type") == Some("stBulletLvl")) {
                        dgmbul = false;
                    }
                }
            }
        }
        struct W<'b> {
            kids: &'b Vec<(Option<String>, Vec<(i64, Option<String>)>)>,
            typ: &'b Vec<(Option<String>, String)>,
            text: &'b Vec<(Option<String>, String)>,
            bold_: &'b Vec<(Option<String>, bool)>,
            presof: &'b Vec<(Option<String>, Vec<Option<String>>)>,
            dgmbul: bool,
            dgmlead: bool,
            seen: Vec<Option<String>>,
            out: Vec<V>,
        }
        fn walk(w: &mut W, mid: &Option<String>, depth: i64) -> R<()> {
            if depth > 400 {
                bail!("smartart depth");
            }
            let mut ks: Vec<(i64, Option<String>)> = w.kids.iter().find(|e| &e.0 == mid).map(|e| e.1.clone()).unwrap_or_default();
            ks.sort();
            for (_, d) in ks {
                let po = w.presof.iter().find(|e| e.0 == d);
                let bul_ok = !(w.dgmbul
                    && po.map_or(false, |p| !p.1.is_empty())
                    && !po.unwrap().1.iter().any(|q| w.presof.iter().filter(|(_, v)| v.contains(q)).count() >= 2));
                let t = w.typ.iter().find(|e| e.0 == d).map(|e| e.1.as_str());
                if w.seen.contains(&d) || !matches!(t, Some("node") | None) {
                    continue;
                }
                w.seen.push(d.clone());
                let tx = w.text.iter().find(|e| e.0 == d).map(|e| e.1.clone()).unwrap_or_default();
                if !tx.is_empty() {
                    let b = p_block(&tx);
                    if depth >= 2 && bul_ok {
                        b.set("list", dict(vec![("level", V::Int(std::cmp::min(depth - 2, 5))), ("ordered", V::Bool(false)), ("marker", s("\u{2022}")), ("explicit", V::Bool(true))]));
                    }
                    let kd = w.kids.iter().find(|e| e.0 == d);
                    let bold_d = w.bold_.iter().find(|e| e.0 == d).map(|e| e.1);
                    if depth == 1
                        && w.dgmlead
                        && bold_d == Some(true)
                        && kd.map_or(false, |k| !k.1.is_empty())
                        && tx.chars().count() <= 45
                        && kd.unwrap().1.iter().all(|(_, k)| w.bold_.iter().find(|e| &e.0 == k).map(|e| e.1) != Some(true))
                        && tx.split(is_space).filter(|x| !x.is_empty()).count() <= 7
                        && !rx21_search(&tx)?
                    {
                        b.set("outline", V::Int(2));
                        b.set("lead_label", V::Bool(true));
                    }
                    w.out.push(b);
                }
                walk(w, &d, depth + 1)?;
            }
            Ok(())
        }
        let mut w = W { kids: &kids, typ: &typ, text: &text, bold_: &bold_, presof: &presof, dgmbul, dgmlead: self.fl.dgmlead, seen: vec![], out: vec![] };
        walk(&mut w, docs[0], 1)?;
        Ok(w.out)
    }

    fn dgm_lead(&self, bl: &[V]) -> R<()> {
        let ps: Vec<&V> = bl.iter().filter(|b| &*b.text("t") != "p" || !blank_s(&b.text("text"))).collect();
        if ps.len() < 2 {
            return Ok(());
        }
        let (b, nx) = (ps[0], ps[1]);
        let bold = |x: &V| x.get("style").map_or(false, |st| st.get("bold").map_or(false, |v| v.truthy()));
        if &*b.text("t") != "p" || &*nx.text("t") != "p" || b.get("list").map_or(false, |v| v.truthy()) || !nx.get("list").map_or(false, |v| v.truthy()) || !bold(b) {
            return Ok(());
        }
        if bold(nx) || b.get("bmix").map_or(false, |v| v.truthy()) {
            return Ok(());
        }
        let t = norm_ws(&b.text("text"));
        let n = t.chars().count();
        if !(3 <= n && n <= 45) || t.split(' ').count() > 7 || strip(&b.text("text")).contains('\n') || !rx22_search(&t)? {
            return Ok(());
        }
        if t.chars().next().map_or(false, |c| crate::pyuni::islower(c)) || rx21_search(&t)? || rx23_full(&t)? {
            return Ok(());
        }
        b.set("outline", V::Int(2));
        b.set("lead_label", V::Bool(true));
        Ok(())
    }

    fn smart_grid<'a>(&self, droot: N<'a>, srels: &Rels) -> R<Option<V>> {
        let mut cells: Vec<(f64, f64, f64, f64, Vec<V>)> = vec![];
        for sp in droot.descendants().filter(|x| x.is_element()) {
            if ln(sp) != "sp" {
                continue;
            }
            let xf = sp.descendants().find(|x| x.is_element() && ln(*x) == "xfrm");
            let (off, ext) = match xf {
                Some(x) => (child(Some(x), "off"), child(Some(x), "ext")),
                None => (None, None),
            };
            let (off, ext) = match (off, ext) {
                (Some(o), Some(e)) => (o, e),
                _ => continue,
            };
            let gi = |n: N, k: &str| -> R<i64> {
                match attr(Some(n), k) {
                    None | Some("") => Ok(0),
                    Some(x) => match py_int(x)? {
                        Some(v) => Ok(v),
                        None => bail!("xfrm valueerror"),
                    },
                }
            };
            let (x, y, w, h) = (gi(off, "x")?, gi(off, "y")?, gi(ext, "cx")?, gi(ext, "cy")?);
            if w <= 0 || h <= 0 {
                continue;
            }
            let tb = child(Some(sp), "txBody");
            let mut kids: Vec<V> = match tb {
                Some(tb) => self.paragraphs(tb, srels, None, None, false)?,
                None => vec![],
            };
            kids.retain(|k| !blank_s(&k.text("text")));
            if !kids.is_empty() {
                let tot: usize = kids.iter().map(|k| k.text("text").chars().count()).sum();
                if kids.len() > 3 || kids.iter().any(|k| k.get("list").map_or(false, |v| v.truthy())) || tot > 90 {
                    return Ok(None);
                }
                for k in &kids {
                    k.pop("list");
                }
            } else if sp.descendants().any(|x| x.is_element() && ln(x) == "blip") {
                kids = vec![dict(vec![("t", s("figure")), ("kind", s("image")), ("alt", s("")), ("src", V::None)])];
            } else {
                continue;
            }
            cells.push((x as f64 + w as f64 / 2.0, y as f64 + h as f64 / 2.0, h as f64, x as f64, kids));
        }
        if cells.len() < 6 {
            return Ok(None);
        }
        cells.sort_by(|a, b| a.1.partial_cmp(&b.1).unwrap().then(a.3.partial_cmp(&b.3).unwrap()));
        let mut rows: Vec<Vec<usize>> = vec![];
        for i in 0..cells.len() {
            if let Some(last) = rows.last_mut() {
                let f = last[0];
                if (cells[i].1 - cells[f].1).abs() <= 0.25 * f64::min(cells[i].2, cells[f].2) {
                    last.push(i);
                    continue;
                }
            }
            rows.push(vec![i]);
        }
        let n = rows[0].len();
        if n < 2 || rows.len() < 3 || rows.iter().any(|r| r.len() != n) {
            return Ok(None);
        }
        for r in rows.iter_mut() {
            r.sort_by(|a, b| cells[*a].3.partial_cmp(&cells[*b].3).unwrap());
        }
        let tol = 0.05 * cells.iter().map(|c| c.3 + c.0).fold(f64::MIN, f64::max);
        if rows.iter().any(|r| (0..n).any(|k| (cells[r[k]].3 - cells[rows[0][k]].3).abs() > tol)) {
            return Ok(None);
        }
        if !cells.iter().any(|c| &*c.4[0].text("t") == "p") {
            return Ok(None);
        }
        let mut trows: Vec<V> = vec![];
        for (i, r) in rows.iter().enumerate() {
            let mut row: Vec<V> = vec![];
            for (k, ci) in r.iter().enumerate() {
                let kids: Vec<V> = cells[*ci].4.iter().map(|b| b.copy()).collect();
                row.push(dict(vec![("r", V::Int(i as i64)), ("c", V::Int(k as i64)), ("rs", V::Int(1)), ("cs", V::Int(1)), ("header", V::Bool(false)), ("kids", list(kids))]));
            }
            trows.push(list(row));
        }
        Ok(Some(dict(vec![("t", s("table")), ("rows", list(trows)), ("ncols", V::Int(n as i64)), ("kind", s("native"))])))
    }
}
fn blank_s(t: &str) -> bool {
    t.chars().all(is_space)
}

fn rx21_search(t: &str) -> R<bool> {
    crate::e2e_ppt::px::Rx(r"[.。?？!,，;；:]\s*$", 0).search(t)
}
fn rx22_search(t: &str) -> R<bool> {
    crate::e2e_ppt::px::Rx(r"[^\W\d_]", 0).search(t)
}
fn rx23_full(t: &str) -> R<bool> {
    crate::e2e_ppt::px::Rx(r"[\d\s.,%:/()-]+", 0).full(t)
}

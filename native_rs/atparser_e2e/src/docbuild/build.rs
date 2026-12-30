// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use std::fmt::Write as _;
use super::escher;
use super::ms::{self, Doc, Style};
use super::*;
use std::collections::{BTreeSet, HashMap};
use std::rc::Rc;

pub const NSDECL: &str = "xmlns:w=\"http://schemas.openxmlformats.org/wordprocessingml/2006/main\" xmlns:r=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships\" xmlns:m=\"http://schemas.openxmlformats.org/officeDocument/2006/math\" xmlns:v=\"urn:schemas-microsoft-com:vml\" xmlns:wp=\"http://schemas.openxmlformats.org/drawingml/2006/wordprocessingDrawing\" xmlns:a=\"http://schemas.openxmlformats.org/drawingml/2006/main\" xmlns:pic=\"http://schemas.openxmlformats.org/drawingml/2006/picture\" xmlns:wps=\"http://schemas.microsoft.com/office/word/2010/wordprocessingShape\"";
const W_NS: &str = "http://schemas.openxmlformats.org/wordprocessingml/2006/main";
const R_NS: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships";
const XMLDECL: &str = "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n";
const EDGE_TOL: i64 = 12;

fn is_named_sti(s: u32) -> bool {
    matches!(s, 0..=9 | 19..=27 | 31 | 32 | 43 | 66 | 67 | 74)
}

#[derive(Clone, Debug)]
pub enum Color {
    Ico(u8),
    Rgb(String),
}
#[derive(Clone, Default)]
pub struct Props {
    pub b: Option<bool>,
    pub i: Option<bool>,
    pub caps: Option<bool>,
    pub smallcaps: Option<bool>,
    pub vanish: Option<bool>,
    pub sz: Option<u16>,
    pub color: Option<Color>,
    pub f0: Option<u16>,
    pub f1: Option<u16>,
    pub f2: Option<u16>,
    pub fbi: Option<u16>,
    pub iss: Option<u8>,
    pub pos: Option<i16>,
    pub istd: Option<u16>,
    pub spec: Option<bool>,
    pub data: Option<bool>,
    pub ole2: Option<bool>,
    pub picloc: Option<u32>,
    pub sym: Option<(u16, u16)>,
    pub rdel: Option<bool>,
    pub fldvan: Option<bool>,
    pub obj: Option<bool>,
}
pub type Base = [Option<bool>; 5];

fn toggle(val: u8, base: bool) -> R<bool> {
    match val {
        0 => Ok(false),
        1 => Ok(true),
        0x80 => Ok(base),
        0x81 => Ok(!base),
        _ => Err(er(Er::U, file!(), line!())),
    }
}
fn bget(base: &Base, k: usize) -> bool {
    base[k].unwrap_or(false)
}
fn b0(v: &[u8]) -> R<u8> {
    at(v, 0)
}

pub fn char_props(sprms: &[ms::Sprm], base: &Base) -> R<Props> {
    let mut p = Props::default();
    for &(op, v) in sprms {
        match op {
            0x0835 => p.b = Some(toggle(b0(v)?, bget(base, 0))?),
            0x0836 => p.i = Some(toggle(b0(v)?, bget(base, 1))?),
            0x083B => p.caps = Some(toggle(b0(v)?, bget(base, 2))?),
            0x083A => p.smallcaps = Some(toggle(b0(v)?, bget(base, 3))?),
            0x083C => p.vanish = Some(toggle(b0(v)?, bget(base, 4))?),
            0x4A43 => p.sz = Some(u16le(v, 0)?),
            0x2A42 => p.color = Some(Color::Ico(b0(v)?)),
            0x6870 => {
                if v.len() < 4 {
                    return Err(er(Er::F, file!(), line!()));
                }
                if v[3] != 0xFF {
                    p.color = Some(Color::Rgb(format!("{:02X}{:02X}{:02X}", v[0], v[1], v[2])));
                }
            }
            0x4A4F => p.f0 = Some(u16le(v, 0)?),
            0x4A51 => p.f2 = Some(u16le(v, 0)?),
            0x4A50 => p.f1 = Some(u16le(v, 0)?),
            0x4A5E => p.fbi = Some(u16le(v, 0)?),
            0x2A48 => {
                let x = b0(v)?;
                if x > 2 {
                    return Err(er(Er::U, file!(), line!()));
                }
                p.iss = Some(x);
            }
            0x4845 => p.pos = Some(i16le(v, 0)?),
            0x4A30 => p.istd = Some(u16le(v, 0)?),
            0x0855 => p.spec = Some(b0(v)? & 1 != 0),
            0x0806 => p.data = Some(b0(v)? & 1 != 0),
            0x080A => p.ole2 = Some(b0(v)? & 1 != 0),
            0x0856 => p.obj = Some(b0(v)? & 1 != 0),
            0x6A03 => p.picloc = Some(u32le(v, 0)?),
            0x6A09 => p.sym = Some((u16le(v, 0)?, u16le(v, 2)?)),
            0x0800 => p.rdel = Some(b0(v)? & 1 != 0),
            0x0802 => p.fldvan = Some(b0(v)? & 1 != 0),
            _ => {}
        }
    }
    Ok(p)
}

fn color_val(c: &Option<Color>) -> Option<String> {
    match c {
        None => None,
        Some(Color::Rgb(h)) => Some(h.clone()),
        Some(Color::Ico(n)) => Some(
            if *n <= 16 {
                match n {
                    0 | 1 => "000000",
                    2 => "0000FF",
                    3 => "00FFFF",
                    4 => "00FF00",
                    5 => "FF00FF",
                    6 => "FF0000",
                    7 => "FFFF00",
                    8 => "FFFFFF",
                    9 => "000080",
                    10 => "008080",
                    11 => "008000",
                    12 => "800080",
                    13 => "800000",
                    14 => "808000",
                    15 => "808080",
                    _ => "C0C0C0",
                }
            } else {
                "auto"
            }
            .to_string(),
        ),
    }
}

const SHADE_PCT: [(u16, i64); 12] = [(2, 5), (3, 10), (4, 20), (5, 25), (6, 30), (7, 40), (8, 50), (9, 60), (10, 70), (11, 75), (12, 80), (13, 90)];

fn shade(cf: &[u8], cb: &[u8], ipat: u16) -> Option<String> {
    let rgb = |c: &[u8]| -> Option<[i64; 3]> {
        if c[3] == 0xFF {
            None
        } else {
            Some([c[0] as i64, c[1] as i64, c[2] as i64])
        }
    };
    let hex = |c: [i64; 3]| format!("{:02X}{:02X}{:02X}", c[0], c[1], c[2]);
    let (fore, back) = (rgb(cf), rgb(cb));
    if ipat == 0xFFFF || ipat == 0 {
        return back.map(hex);
    }
    if ipat == 1 {
        return fore.map(hex);
    }
    let pct = match SHADE_PCT.iter().find(|x| x.0 == ipat) {
        Some(x) => Some(x.1),
        None => {
            if ipat < 0x40 {
                Some(50)
            } else {
                None
            }
        }
    };
    let pct = match pct {
        Some(p) => p,
        None => return back.map(hex),
    };
    let f = fore.unwrap_or([0, 0, 0]);
    let b = back.unwrap_or([255, 255, 255]);
    let mut o = [0i64; 3];
    for i in 0..3 {
        let x = (f[i] * pct) as f64 / 100.0 + (b[i] * (100 - pct)) as f64 / 100.0;
        o[i] = x.round_ties_even() as i64;
    }
    Some(hex(o))
}

const PAPERS: [(i64, i64); 8] = [(16838, 23811), (8391, 11906), (5940, 8391), (12240, 15840), (12240, 20160), (10440, 15120), (10318, 14570), (9979, 14173)];
fn snap_page(w: i64, h: i64) -> (i64, i64) {
    for (sw, sh) in [(11906, 16838), (16838, 11906)] {
        if (w - sw).abs() <= 20 && (h - sh).abs() <= 25 {
            return (sw, sh);
        }
    }
    for (pw, ph) in PAPERS {
        for (sw, sh) in [(pw, ph), (ph, pw)] {
            if (w - sw).abs() <= 16 && (h - sh).abs() <= 14 {
                return (sw, sh);
            }
        }
    }
    (w, h)
}

fn in_asian(c: u32) -> bool {
    matches!(c, 0x1100..=0x11ff | 0x2e80..=0x303f | 0x3040..=0x30ff | 0x3100..=0x318f | 0x31a0..=0x9fff | 0xa960..=0xa97f | 0xac00..=0xd7ff | 0xf900..=0xfaff | 0xff00..=0xffef | 0x20000..=0x3ffff)
}
fn in_cplx(c: u32) -> bool {
    matches!(c, 0x0590..=0x08ff | 0x0e00..=0x0e7f)
}
fn in_ws(c: u32) -> bool {
    matches!(c, 0x20 | 0xa0 | 0x3000)
}
#[inline]
fn emit_piece(text: &str, out: &mut String) {
    out.push_str("<w:t xml:space=\"preserve\">");
    xesc_into(text, out);
    out.push_str("</w:t>");
}

pub(crate) fn script_pieces<E>(text: &str, mut emit: impl FnMut(&str) -> Result<(), E>) -> Result<(), E> {
    if text.is_empty() { return Ok(()); }
    if text.is_ascii() {
        emit(text)?;
        return Ok(());
    }
    let mut start = 0;
    let mut active = None;
    let mut ideographic_space = false;
    for (at, ch) in text.char_indices() {
        let c = ch as u32;
        if in_ws(c) {
            if c == 0x3000 && active == Some((false, false)) {
                emit(&text[start..at])?;
                start = at;
                active = Some((true, false));
            }
            ideographic_space |= c == 0x3000;
            continue;
        }
        let script = (in_asian(c), in_cplx(c));
        if active.is_none() && ideographic_space {
            active = Some((true, false));
        }
        if active.is_some_and(|prev| prev != script) {
            emit(&text[start..at])?;
            start = at;
        }
        active = Some(script);
    }
    emit(&text[start..])
}

fn emit_script_runs(text: &str, out: &mut String) {
    let result: Result<(), std::convert::Infallible> = script_pieces(text, |piece| {
        emit_piece(piece, out);
        Ok(())
    });
    result.unwrap();
}

pub struct Para<'a> {
    pub cp0: i64,
    pub cp1: i64,
    pub term: u32,
    pub istd: u32,
    pub sprms: Vec<ms::Sprm<'a>>,
    pub intable: bool,
    pub ttp: bool,
    pub itap: u32,
    pub icell: bool,
    pub ittp: bool,
    pub pbb: u8,
}
impl<'a> Clone for Para<'a> {
    fn clone(&self) -> Self {
        Para { cp0: self.cp0, cp1: self.cp1, term: self.term, istd: self.istd, sprms: self.sprms.clone(), intable: self.intable, ttp: self.ttp, itap: self.itap, icell: self.icell, ittp: self.ittp, pbb: self.pbb }
    }
}

#[derive(PartialEq, Eq, Clone, Copy, Debug)]
pub enum Kind {
    Main,
    Hdr,
    Shape,
    Txbx,
    Ftn,
    Edn,
    Atn,
}
pub struct Field {
    pub res: bool,
    pub parts: String,
    pub lkind: u8,
    pub hdata: Option<(Option<String>, Option<String>)>,
    pub begin: usize,
    pub instr_x: Option<String>,
    pub ftext: String,
    pub eq: bool,
}
pub struct Story {
    pub kind: Kind,
    pub fstack: Vec<Field>,
    pub draw: bool,
}
impl Story {
    pub fn new(kind: Kind) -> Story {
        Story { kind, fstack: Vec::new(), draw: kind != Kind::Hdr }
    }
}

enum Tok {
    T(String),
    X(String),
}
enum Pay {
    T(Vec<Tok>),
    X(String),
    M(String),
    S(i64, String, bool),
    R(String),
}
struct Item {
    rx: Rc<str>,
    pay: Pay,
}

struct RowDef {
    header: bool,
    edges: Vec<i64>,
    tcs: Vec<Tc>,
    tblb: Option<[bool; 6]>,
}
struct Tc {
    brc: [u8; 4],
    vm: u8,
    fill: Option<String>,
    merged: bool,
    right: usize,
}
enum CellItem<'p, 'a> {
    P(&'p Para<'a>),
    Nested(&'p [Para<'a>]),
}

type RprKey = ([Option<u16>; 5], [Option<bool>; 5], Option<u16>, Option<u8>, Option<i16>, Option<String>);
pub(crate) struct PlainRun {
    pub style: Option<usize>,
    pub text: String,
}

#[derive(Default)]
pub(crate) struct ReaderRuns {
    pub xml: String,
    pub paragraphs: Vec<Vec<PlainRun>>,
}

struct RunTable {
    by_xml: crate::tir::rx::FxMap<Rc<str>, usize>,
    runs: ReaderRuns,
}

impl RunTable {
    fn index(&mut self, rx: &Rc<str>) -> Option<usize> {
        if rx.is_empty() { return None; }
        let next = self.by_xml.len();
        let index = self.by_xml.entry(rx.clone()).or_insert_with(|| {
            self.runs.xml.push_str("<w:rPr>");
            self.runs.xml.push_str(rx);
            self.runs.xml.push_str("</w:rPr>");
            next
        });
        Some(*index)
    }

    fn plain(&mut self, items: Vec<Item>, out: &mut String) {
        let mut runs: Vec<PlainRun> = Vec::with_capacity(items.len());
        for item in items {
            let Pay::T(tokens) = item.pay else { unreachable!() };
            let style = self.index(&item.rx);
            for token in tokens {
                let Tok::T(text) = token else { unreachable!() };
                if let Some(last) = runs.last_mut().filter(|r| r.style == style) {
                    last.text.push_str(&text);
                } else {
                    runs.push(PlainRun { style, text });
                }
            }
        }
        write!(out, r#"<w:plain i="{}"/>"#, self.runs.paragraphs.len()).unwrap();
        self.runs.paragraphs.push(runs);
    }
}

pub struct Builder<'a> {
    pub d: &'a Doc,
    sty: HashMap<u32, &'a Style>,
    pcs0: Vec<i64>,
    ids_used: BTreeSet<u32>,
    eff: HashMap<u32, Base>,
    flat: HashMap<u32, Props>,
    rpr_memo: crate::tir::rx::FxMap<RprKey, Rc<str>>,
    run_props: crate::tir::rx::FxMap<(u32, bool, &'a [u8]), (Props, Rc<str>)>,
    run_table: Option<RunTable>,
    cur_istd: u32,
    outline_num: bool,
    numids: HashMap<u32, Option<u32>>,
    numids_nn: usize,
    numxml: Vec<String>,
    nlevels: HashMap<u32, usize>,
    lvleft: HashMap<u32, Vec<i64>>,
    lists: Option<ms::Lists>,
    rid: u32,
    rels: Vec<String>,
    media: Vec<(String, Vec<u8>)>,
    nmedia: u32,
    ndraw: u32,
    dgg: Option<Rc<escher::Dgg>>,
    notes: [Vec<String>; 2],
    comments: Vec<String>,
    sect_xml: Vec<String>,
    refcps: std::collections::HashSet<u32>,
    parts: Vec<(String, Vec<u8>)>,
    depth: u32,
}

fn sprm_ops(g: &[u8]) -> R<Vec<ms::Sprm<'_>>> {
    ms::parse_sprms(g)
}

impl<'a> Builder<'a> {
    pub fn new(d: &'a Doc) -> Builder<'a> {
        let mut sty = HashMap::new();
        for s in d.styles.iter().flatten() {
            sty.insert(s.istd as u32, s);
        }
        let mut refcps = std::collections::HashSet::new();
        for v in [&d.fnd_ref, &d.edn_ref] {
            if !v.is_empty() {
                for &c in &v[..v.len() - 1] {
                    refcps.insert(c);
                }
            }
        }
        Builder {
            rpr_memo: Default::default(),
            run_table: None,
            run_props: Default::default(),
            d,
            sty,
            pcs0: d.pieces.iter().map(|p| p.0).collect(),
            ids_used: BTreeSet::new(),
            eff: HashMap::new(),
            flat: HashMap::new(),
            cur_istd: 0,
            outline_num: false,
            numids: HashMap::new(),
            numids_nn: 0,
            numxml: Vec::new(),
            nlevels: HashMap::new(),
            lvleft: HashMap::new(),
            lists: None,
            rid: 1,
            rels: Vec::new(),
            media: Vec::new(),
            nmedia: 0,
            ndraw: 0,
            dgg: None,
            notes: [Vec::new(), Vec::new()],
            comments: Vec::new(),
            sect_xml: Vec::new(),
            refcps,
            parts: Vec::new(),
            depth: 0,
        }
    }

    fn fc_of(&self, cp: i64) -> i64 {
        let i = self.pcs0.partition_point(|&x| x <= cp) as i64 - 1;
        let (c0, _c1, fc, w) = self.d.pieces[i.max(0) as usize];
        fc as i64 + (cp - c0) * if w { 2 } else { 1 }
    }
    fn papx_at(&self, cp: i64) -> (u32, &'a [u8]) {
        let d = self.d;
        let fc = self.fc_of(cp);
        let i = d.papx_fc.partition_point(|&x| (x as i64) <= fc) as i64 - 1;
        if i >= 0 {
            let r = &d.papx[i as usize];
            if fc < r.fc1 as i64 {
                return (r.istd as u32, &r.g);
            }
        }
        (0, &[])
    }
    fn chpx_runs(&self, cp0: i64, cp1: i64) -> R<Vec<(i64, i64, &'a [u8])>> {
        let d = self.d;
        let mut out = Vec::new();
        let mut cp = cp0;
        while cp < cp1 {
            let i = self.pcs0.partition_point(|&x| x <= cp) as i64 - 1;
            let (c0, c1, fc0, w) = d.pieces[i.max(0) as usize];
            let ce = cp1.min(c1);
            let cw: i64 = if w { 2 } else { 1 };
            let mut fc = fc0 as i64 + (cp - c0) * cw;
            if ce <= cp {
                return Err(er(Er::F, file!(), line!()));
            }
            while cp < ce {
                let j = d.chpx_fc.partition_point(|&x| (x as i64) <= fc) as i64 - 1;
                let (fcend, g): (i64, &'a [u8]);
                if j >= 0 && fc < d.chpx[j as usize].fc1 as i64 {
                    let r = &d.chpx[j as usize];
                    fcend = r.fc1 as i64;
                    g = &r.g;
                } else {
                    fcend = if ((j + 1) as usize) < d.chpx.len() { d.chpx[(j + 1) as usize].fc0 as i64 } else { fc + (ce - cp) * cw };
                    g = &[];
                }
                let n = (ce - cp).min(1.max(-((-(fcend - fc)).div_euclid(cw))));
                if n <= 0 {
                    return Err(er(Er::U, file!(), line!()));
                }
                out.push((cp, cp + n, g));
                cp += n;
                fc += n * cw;
            }
        }
        Ok(out)
    }

    fn lo_name(&self, s: &Style) -> R<String> {
        if is_named_sti(s.sti) {
            return ms_sti(s.sti);
        }
        if s.sti == 62 {
            for x in self.d.styles.iter().flatten() {
                if !std::ptr::eq(x, s) && lower_ascii_eq(util_strip(&x.name), "heading") {
                    return Ok("Title".into());
                }
            }
            return Ok("Heading".into());
        }
        let n = util_strip(&s.name);
        Ok(if n.is_empty() { format!("Style{}", s.istd) } else { n.to_string() })
    }
    fn style_id(&mut self, istd: u32) -> R<String> {
        self.ids_used.insert(istd);
        if !self.sty.contains_key(&istd) {
            return Err(er(Er::U, file!(), line!()));
        }
        Ok(format!("S{}", istd))
    }
    fn eff_bools(&mut self, istd: u32, seen: &mut Vec<u32>) -> R<Base> {
        if let Some(b) = self.eff.get(&istd) {
            return Ok(*b);
        }
        let s = match self.sty.get(&istd) {
            Some(s) => *s,
            None => return Ok([None; 5]),
        };
        if seen.contains(&istd) {
            return Ok([None; 5]);
        }
        let mut base: Base = [None; 5];
        if s.base != 0xFFF {
            seen.push(istd);
            base = self.eff_bools(s.base, seen)?;
            seen.pop();
        }
        let sp = sprm_ops(&s.chpx)?;
        let pr = char_props(&sp, &base)?;
        let vals = [pr.b, pr.i, pr.caps, pr.smallcaps, pr.vanish];
        for k in 0..5 {
            if vals[k].is_some() {
                base[k] = vals[k];
            }
        }
        self.eff.insert(istd, base);
        Ok(base)
    }
    fn char_props_b(&mut self, g: &[u8], base: &Base) -> R<Props> {
        let sp = sprm_ops(g)?;
        let mut base = *base;
        for &(op, v) in &sp {
            if op == 0x4A30 {
                let cs = u16le(v, 0)? as u32;
                if let Some(s) = self.sty.get(&cs) {
                    if s.kind == 2 {
                        let e = self.eff_bools(cs, &mut Vec::new())?;
                        for k in 0..5 {
                            if e[k].is_some() {
                                base[k] = e[k];
                            }
                        }
                    }
                }
            }
        }
        char_props(&sp, &base)
    }
    fn flat_props(&mut self, istd: u32) -> R<Props> {
        if let Some(c) = self.flat.get(&istd) {
            return Ok(c.clone());
        }
        let mut chain: Vec<&'a Style> = Vec::new();
        let mut i = istd as i64;
        let mut seen: Vec<i64> = Vec::new();
        while i >= 0 && self.sty.contains_key(&(i as u32)) && !seen.contains(&i) {
            seen.push(i);
            let s = self.sty[&(i as u32)];
            chain.push(s);
            i = if s.base != 0xFFF { s.base as i64 } else { -1 };
        }
        let mut acc = Props::default();
        let ftc = self.d.stshi.ftc;
        acc.sz = Some(20);
        acc.f0 = Some(ftc[0]);
        acc.f1 = Some(ftc[1]);
        acc.fbi = Some(ftc[3]);
        let mut base: Base = [None; 5];
        for st in chain.iter().rev() {
            let sp = sprm_ops(&st.chpx)?;
            let pr = char_props(&sp, &base)?;
            let vals = [pr.b, pr.i, pr.caps, pr.smallcaps, pr.vanish];
            for k in 0..5 {
                if vals[k].is_some() {
                    base[k] = vals[k];
                }
            }
            if pr.b.is_some() {
                acc.b = pr.b;
            }
            if pr.i.is_some() {
                acc.i = pr.i;
            }
            if pr.caps.is_some() {
                acc.caps = pr.caps;
            }
            if pr.smallcaps.is_some() {
                acc.smallcaps = pr.smallcaps;
            }
            if pr.vanish.is_some() {
                acc.vanish = pr.vanish;
            }
            if pr.sz.is_some() {
                acc.sz = pr.sz;
            }
            if pr.color.is_some() {
                acc.color = pr.color.clone();
            }
            if pr.f0.is_some() {
                acc.f0 = pr.f0;
            }
            if pr.f1.is_some() {
                acc.f1 = pr.f1;
            }
            if pr.f2.is_some() {
                acc.f2 = pr.f2;
            }
            if pr.fbi.is_some() {
                acc.fbi = pr.fbi;
            }
            if pr.iss.is_some() {
                acc.iss = pr.iss;
            }
            if pr.pos.is_some() {
                acc.pos = pr.pos;
            }
            if pr.f2.is_some() && pr.f0.is_none() {
                acc.f0 = None;
            }
        }
        self.flat.insert(istd, acc.clone());
        Ok(acc)
    }
    fn overlay(flat: &Props, pr: &Props) -> Props {
        let mut q = pr.clone();
        macro_rules! ov {
            ($f:ident) => {
                if q.$f.is_none() {
                    q.$f = flat.$f.clone();
                }
            };
        }
        ov!(b);
        ov!(i);
        ov!(caps);
        ov!(smallcaps);
        ov!(vanish);
        ov!(sz);
        ov!(color);
        ov!(f0);
        ov!(f1);
        ov!(f2);
        ov!(fbi);
        ov!(iss);
        ov!(pos);
        q
    }
    fn fontname(&self, ftc: u16) -> R<String> {
        let f = self.d.ffn.get(ftc as usize).ok_or_else(|| er(Er::U, file!(), line!()))?;
        Ok(if f.alt.is_empty() { f.main.clone() } else { format!("{};{}", f.main, f.alt) })
    }
    fn rpr_xml(&mut self, p: &Props) -> R<String> {
        let mut o = String::new();
        if let Some(s) = p.istd {
            write!(o, "<w:rStyle w:val=\"{}\"/>", self.style_id(s as u32)?).expect("write to String");
        }
        let mut fa: Vec<String> = Vec::new();
        let lat = if p.f2.is_some() { p.f2 } else { p.f0 };
        if let Some(l) = lat {
            let n = xesc(&self.fontname(l)?);
            fa.push(format!("w:ascii=\"{}\" w:hAnsi=\"{}\"", n, n));
        }
        if let Some(f) = p.f1 {
            fa.push(format!("w:eastAsia=\"{}\"", xesc(&self.fontname(f)?)));
        }
        if let Some(f) = p.fbi {
            fa.push(format!("w:cs=\"{}\"", xesc(&self.fontname(f)?)));
        }
        if !fa.is_empty() {
            write!(o, "<w:rFonts {}/>", fa.join(" ")).expect("write to String");
        }
        for (v, tag) in [(p.b, "b"), (p.i, "i"), (p.caps, "caps"), (p.smallcaps, "smallCaps"), (p.vanish, "vanish")] {
            if let Some(v) = v {
                if v {
                    write!(o, "<w:{}/>", tag).expect("write to String");
                } else {
                    write!(o, "<w:{} w:val=\"false\"/>", tag).expect("write to String");
                }
            }
        }
        if let Some(c) = color_val(&p.color) {
            write!(o, "<w:color w:val=\"{}\"/>", c).expect("write to String");
        }
        if let Some(s) = p.sz {
            write!(o, "<w:sz w:val=\"{}\"/>", s).expect("write to String");
        }
        match p.iss {
            Some(1) => o.push_str("<w:vertAlign w:val=\"superscript\"/>"),
            Some(2) => o.push_str("<w:vertAlign w:val=\"subscript\"/>"),
            _ => {}
        }
        if let Some(x) = p.pos {
            write!(o, "<w:position w:val=\"{}\"/>", x).expect("write to String");
        }
        Ok(o)
    }

    fn styles_xml(&mut self) -> R<String> {
        let mut out = String::new();
        out.push_str(XMLDECL);
        write!(out, "<w:styles xmlns:w=\"{}\">", W_NS).expect("write to String");
        out.push_str("<w:docDefaults><w:rPrDefault><w:rPr><w:rFonts w:ascii=\"Liberation Serif\" w:hAnsi=\"Liberation Serif\" w:eastAsia=\"Noto Serif CJK SC\" w:cs=\"Noto Sans\"/><w:sz w:val=\"24\"/><w:szCs w:val=\"24\"/></w:rPr></w:rPrDefault></w:docDefaults>");
        let mut need: BTreeSet<u32> = BTreeSet::new();
        let mut stack: Vec<u32> = self.ids_used.iter().copied().collect();
        while let Some(i) = stack.pop() {
            if need.contains(&i) || !self.sty.contains_key(&i) {
                continue;
            }
            need.insert(i);
            let b = self.sty[&i].base;
            if b != 0xFFF {
                stack.push(b);
            }
        }
        for istd in need {
            let s: &'a Style = self.sty[&istd];
            if s.kind != 1 && s.kind != 2 {
                return Err(er(Er::U, file!(), line!()));
            }
            let typ = if s.kind == 1 { "paragraph" } else { "character" };
            let sid = self.style_id(istd)?;
            let nm = xesc(&self.lo_name(s)?);
            let mut x = format!("<w:style w:type=\"{}\" w:styleId=\"{}\"><w:name w:val=\"{}\"/>", typ, sid, nm);
            let flat = (19..=27).contains(&s.sti) && s.kind == 1;
            if s.base != 0xFFF && self.sty.contains_key(&s.base) && !flat {
                write!(x, "<w:basedOn w:val=\"S{}\"/>", s.base).expect("write to String");
            }
            if s.kind == 1 && !flat {
                let ppr = self.style_ppr(s)?;
                if !ppr.is_empty() {
                    write!(x, "<w:pPr>{}</w:pPr>", ppr).expect("write to String");
                }
            }
            let base = if s.base != 0xFFF { self.eff_bools(s.base, &mut Vec::new())? } else { [None; 5] };
            let sp = sprm_ops(&s.chpx)?;
            let mut pr = char_props(&sp, &base)?;
            if flat {
                let fp = self.flat_props(s.istd as u32)?;
                pr = Self::overlay(&fp, &pr);
            }
            if s.kind == 1 && s.base == 0xFFF {
                if pr.sz.is_none() {
                    pr.sz = Some(20);
                }
                let ftc = self.d.stshi.ftc;
                if pr.f0.is_none() && pr.f2.is_none() {
                    pr.f0 = Some(ftc[0]);
                }
                if pr.f1.is_none() {
                    pr.f1 = Some(ftc[1]);
                }
                if pr.fbi.is_none() {
                    pr.fbi = Some(ftc[3]);
                }
            }
            let rp = self.rpr_xml(&pr)?;
            write!(x, "<w:rPr>{}</w:rPr>", rp).expect("write to String");
            x.push_str("</w:style>");
            out.push_str(&x);
        }
        out.push_str("</w:styles>");
        Ok(out)
    }
    fn style_ppr(&mut self, s: &Style) -> R<String> {
        let mut o = String::new();
        for (op, v) in sprm_ops(&s.papx)? {
            if op == 0x2640 && b0(v)? < 9 {
                let l = b0(v)?;
                write!(o, "<w:numPr><w:ilvl w:val=\"{}\"/><w:numId w:val=\"1\"/></w:numPr><w:outlineLvl w:val=\"{}\"/>", l, l).expect("write to String");
                self.outline_num = true;
            }
        }
        Ok(o)
    }
}

fn util_strip(s: &str) -> &str {
    crate::util::strip(s)
}
fn ms_sti(sti: u32) -> R<String> {
    super::STI_NAMES.get(sti as usize).map(|s| s.to_string()).ok_or_else(|| er(Er::F, file!(), line!()))
}

fn nfc_name(n: u8) -> &'static str {
    match n {
        0 => "decimal",
        1 => "upperRoman",
        2 => "lowerRoman",
        3 => "upperLetter",
        4 => "lowerLetter",
        10 => "ideographDigital",
        18 => "decimalEnclosedCircle",
        22 => "decimalZero",
        23 => "bullet",
        24 => "ganada",
        25 => "chosung",
        40 => "koreanDigital",
        41 => "koreanCounting",
        42 => "koreanLegal",
        43 => "koreanDigital2",
        255 => "none",
        _ => "decimal",
    }
}
const URL_MONIKER: [u8; 16] = [0xe0, 0xc9, 0xea, 0x79, 0xf9, 0xba, 0xce, 0x11, 0x8c, 0x82, 0x00, 0xaa, 0x00, 0x4b, 0xa9, 0x0b];

fn up_starts(s: &str, prefix: &str) -> bool {
    let mut it = s.chars();
    for p in prefix.chars() {
        match it.next() {
            Some(c) => {
                let u = if c.is_ascii() {
                    c.to_ascii_uppercase()
                } else if c == '\u{131}' {
                    'I'
                } else {
                    '\0'
                };
                if u != p {
                    return false;
                }
            }
            None => return false,
        }
    }
    true
}
fn is_ctrl(c: u32) -> bool {
    c < 0x20 || c == 0xfffe || c == 0xffff || (0xd800..0xe000).contains(&c)
}
fn is_pua(c: u32) -> bool {
    (0xf020..=0xf0ff).contains(&c)
}

fn bare_url(u: &str) -> bool {
    let b: Vec<char> = u.chars().collect();
    if b.is_empty() || !b[0].is_ascii_alphabetic() {
        return false;
    }
    let mut i = 1;
    while i < b.len() && (b[i].is_ascii_alphanumeric() || matches!(b[i], '+' | '.' | '-')) {
        i += 1;
    }
    if i + 3 > b.len() || b[i] != ':' || b[i + 1] != '/' || b[i + 2] != '/' {
        return false;
    }
    let rest = &b[i + 3..];
    !rest.is_empty() && rest.iter().all(|c| !matches!(c, '/' | '?' | '#'))
}

fn hyp_match(s: &str) -> R<Option<(Option<String>, Option<String>)>> {
    if s.chars().any(|c| matches!(c, '\u{130}' | '\u{131}' | '\u{212a}')) {
        return Err(er(Er::F, file!(), line!()));
    }
    let c: Vec<char> = s.chars().collect();
    let n = c.len();
    let mut i = 0;
    while i < n && crate::util::is_space(c[i]) {
        i += 1;
    }
    let lit: Vec<char> = "HYPERLINK".chars().collect();
    if i + lit.len() > n {
        return Ok(None);
    }
    for k in 0..lit.len() {
        if !c[i + k].eq_ignore_ascii_case(&lit[k]) {
            return Ok(None);
        }
    }
    i += lit.len();
    let st = i;
    while i < n && crate::util::is_space(c[i]) {
        i += 1;
    }
    if i == st {
        return Ok(None);
    }
    let mut url: Option<String> = None;
    let mut done = false;
    if i < n && c[i] == '"' {
        let mut k = i + 1;
        while k < n && c[k] != '"' {
            k += 1;
        }
        if k < n && k > i + 1 {
            url = Some(c[i + 1..k].iter().collect());
            i = k + 1;
            done = true;
        }
    }
    if !done && i < n && !crate::util::is_space(c[i]) && c[i] != '\\' && c[i] != '"' {
        let mut k = i + 1;
        while k < n && !crate::util::is_space(c[k]) && c[k] != '"' {
            k += 1;
        }
        url = Some(c[i..k].iter().collect());
        i = k;
    }
    let mut frag: Option<String> = None;
    let mut k = i;
    while k + 1 < n {
        if c[k] == '\\' && (c[k + 1] == 'l' || c[k + 1] == 'L') {
            let mut q = k + 2;
            let qs = q;
            while q < n && crate::util::is_space(c[q]) {
                q += 1;
            }
            if q > qs && q < n && c[q] == '"' {
                let mut e = q + 1;
                while e < n && c[e] != '"' {
                    e += 1;
                }
                if e < n {
                    frag = Some(c[q + 1..e].iter().collect());
                    break;
                }
            }
        }
        k += 1;
    }
    Ok(Some((url, frag)))
}

fn field_instr(f: &mut Field) -> R<String> {
    let s0 = std::mem::take(&mut f.parts);
    let cleaned = bad_xml_sub(&s0);
    let mut s = String::with_capacity(cleaned.len());
    let mut in_ws = false;
    for ch in cleaned.chars() {
        if crate::util::is_space(ch) {
            if !in_ws {
                s.push(' ');
            }
            in_ws = true;
        } else {
            in_ws = false;
            s.push(ch);
        }
    }
    f.ftext = util_strip(&s).to_string();
    if util_strip(&s).is_empty() {
        return Ok(String::new());
    }
    let mut out_s = s.clone();
    if let Some((mut url, mut frag)) = hyp_match(&s)? {
        if let Some(h) = &f.hdata {
            url = h.0.clone();
            frag = h.1.clone();
        }
        let _ = &frag;
        if let Some(u) = &mut url {
            if !u.is_empty() && bare_url(u) {
                u.push('/');
            }
        }
        match url {
            None => {
                out_s = "HYPERLINK".to_string();
                f.lkind = 2;
            }
            Some(u) => {
                out_s = format!("HYPERLINK \"{}\"", u);
                f.lkind = 1;
            }
        }
    }
    let x = format!("<w:instrText xml:space=\"preserve\">{}</w:instrText>", xesc(&out_s));
    if f.lkind == 1 {
        f.instr_x = Some(x.clone());
    }
    Ok(x)
}

impl<'a> Builder<'a> {
    fn numid(&mut self, ilfo: u32) -> R<Option<u32>> {
        if let Some(v) = self.numids.get(&ilfo) {
            return Ok(*v);
        }
        let d = self.d;
        if self.lists.is_none() {
            self.lists = Some(ms::parse_lists(d)?);
        }
        let lists = self.lists.as_ref().unwrap();
        if ilfo < 1 || ilfo as usize > lists.lfo.len() {
            self.numids.insert(ilfo, None);
            return Ok(None);
        }
        let (lsid, ov) = &lists.lfo[ilfo as usize - 1];
        let lv0 = match lists.lst.get(lsid) {
            Some(l) => l,
            None => {
                self.numids.insert(ilfo, None);
                return Ok(None);
            }
        };
        let mut lv: Vec<ms::Lvl> = lv0.clone();
        for (ilvl, sa, lvl) in ov {
            if (*ilvl as usize) < lv.len() {
                if let Some(l) = lvl {
                    lv[*ilvl as usize] = l.clone();
                } else if let Some(sa) = sa {
                    lv[*ilvl as usize].start = *sa;
                }
            }
        }
        let nid = self.numids_nn as u32 + 2;
        let mut x = String::new();
        for (i, l) in lv.iter().enumerate() {
            let fmt = nfc_name(l.nfc);
            let mut txt = String::new();
            if fmt == "bullet" {
                match l.xst.first() {
                    None => txt.push('\u{2022}'),
                    Some(&c) => {
                        if !(0xd800..0xe000).contains(&c) {
                            txt.push(char::from_u32(c).unwrap());
                        }
                    }
                }
            } else {
                for &c in &l.xst {
                    if c < 9 {
                        write!(txt, "%{}", c + 1).expect("write to String");
                    } else if !(0xd800..0xe000).contains(&c) {
                        txt.push(char::from_u32(c).unwrap());
                    }
                }
            }
            let txt = bad_xml_sub(&txt);
            write!(x, "<w:lvl w:ilvl=\"{}\"><w:start w:val=\"{}\"/><w:numFmt w:val=\"{}\"/><w:lvlText w:val=\"{}\"/><w:lvlJc w:val=\"left\"/></w:lvl>", i, l.start, fmt, xesc(&txt)).expect("write to String");
        }
        let mut lefts = Vec::new();
        for l in &lv {
            let mut left: i64 = 0;
            for (op, v) in ms::parse_sprms(&l.papx)? {
                if op == 0x840F && left == 0 {
                    left = i16le(v, 0)? as i64;
                } else if op == 0x845E {
                    left = i16le(v, 0)? as i64;
                }
            }
            lefts.push(left);
        }
        self.numids.insert(ilfo, Some(nid));
        self.numids_nn += 1;
        self.numxml.push(format!("<w:abstractNum w:abstractNumId=\"{}\">{}</w:abstractNum><w:num w:numId=\"{}\"><w:abstractNumId w:val=\"{}\"/></w:num>", nid, x, nid, nid));
        self.nlevels.insert(nid, lv.len());
        self.lvleft.insert(nid, lefts);
        Ok(Some(nid))
    }

    fn para_list(&self, p: &Para, pistd: u32) -> R<Option<(u32, u32)>> {
        let mut ilfo: Option<u32> = None;
        let mut ilvl: Option<u32> = None;
        for &(op, v) in &p.sprms {
            if op == 0x460B {
                ilfo = Some(u16le(v, 0)? as u32);
            } else if op == 0x260A {
                ilvl = Some(b0(v)? as u32);
            }
        }
        if ilfo.is_none() || ilvl.is_none() {
            let mut seen: Vec<u32> = Vec::new();
            let mut i = pistd as i64;
            while i >= 0 && self.sty.contains_key(&(i as u32)) && !seen.contains(&(i as u32)) {
                seen.push(i as u32);
                let st = self.sty[&(i as u32)];
                for (op, v) in ms::parse_sprms(&st.papx)? {
                    if op == 0x460B && ilfo.is_none() {
                        ilfo = Some(u16le(v, 0)? as u32);
                    } else if op == 0x260A && ilvl.is_none() {
                        ilvl = Some(b0(v)? as u32);
                    }
                }
                i = if st.base != 0xFFF { st.base as i64 } else { -1 };
            }
        }
        match ilfo {
            None | Some(0) => Ok(None),
            Some(x) if x >= 0xF000 => Ok(None),
            Some(x) => Ok(Some((x, ilvl.unwrap_or(0)))),
        }
    }

    pub fn paragraphs(&self, cp0: i64, cp1: i64, secends: &[u32]) -> R<Vec<Para<'a>>> {
        let d = self.d;
        let txt = &d.text;
        let mut out = Vec::new();
        let mut cp = cp0;
        if cp1 > txt.len() as i64 || cp0 < 0 || cp1 < cp0 {
            return Err(er(Er::U, file!(), line!()));
        }
        while cp < cp1 {
            let mut pos = cp;
            let mut e: i64 = -1;
            loop {
                let mut m: Option<i64> = None;
                let mut k = pos;
                while k < cp1 {
                    let c = txt[k as usize];
                    if c == 0x0d || c == 0x07 || c == 0x0c {
                        m = Some(k);
                        break;
                    }
                    k += 1;
                }
                match m {
                    None => break,
                    Some(ms_) => {
                        if txt[ms_ as usize] == 0x0c && !secends.contains(&((ms_ + 1) as u32)) {
                            pos = ms_ + 1;
                            continue;
                        }
                        e = ms_;
                        break;
                    }
                }
            }
            let (pcp0, pcp1, term, nxt, ee);
            if e < 0 {
                ee = if cp1 - 1 > cp { cp1 - 1 } else { cp };
                pcp0 = cp;
                pcp1 = cp1;
                term = 0u32;
                nxt = cp1;
            } else {
                ee = e;
                pcp0 = cp;
                pcp1 = e;
                term = txt[e as usize];
                nxt = e + 1;
            }
            let (istd, g) = self.papx_at(ee);
            let mut sprms = ms::parse_sprms(g)?;
            if sprms.iter().any(|x| x.0 == 0x6646) {
                let mut sp2: Vec<ms::Sprm<'a>> = Vec::new();
                for &(op, v) in &sprms {
                    if op == 0x6646 {
                        let off = u32le(v, 0)? as usize;
                        let dd = match &d.data {
                            Some(x) => x,
                            None => return Err(er(Er::U, file!(), line!())),
                        };
                        if off + 2 > dd.len() {
                            return Err(er(Er::U, file!(), line!()));
                        }
                        let cb = u16le(dd, off)? as usize;
                        if off + 2 + cb > dd.len() {
                            return Err(er(Er::U, file!(), line!()));
                        }
                        sp2.extend(ms::parse_sprms_range(dd, off + 2, Some(off + 2 + cb))?);
                    } else {
                        sp2.push((op, v));
                    }
                }
                sprms = sp2;
            }
            let mut p = Para { cp0: pcp0, cp1: pcp1, term, istd, sprms: Vec::new(), intable: false, ttp: false, itap: 0, icell: false, ittp: false, pbb: 0 };
            for &(op, v) in &sprms {
                match op {
                    0x2416 => p.intable = b0(v)? != 0,
                    0x2417 => p.ttp = b0(v)? != 0,
                    0x6649 => p.itap = u32le(v, 0)?,
                    0x244B => p.icell = b0(v)? != 0,
                    0x244C => p.ittp = b0(v)? != 0,
                    0x2407 => p.pbb = (b0(v)? != 0) as u8,
                    _ => {}
                }
            }
            if p.intable && p.itap < 1 {
                p.itap = 1;
            }
            if p.itap > 1 {
                p.intable = true;
            }
            if !p.intable {
                p.itap = 0;
            }
            p.sprms = sprms;
            out.push(p);
            cp = nxt;
        }
        Ok(out)
    }

    fn sect_for(&self, cp: i64) -> R<&String> {
        let i = self.d.sect_cps.partition_point(|&x| (x as i64) < cp) as i64 - 1;
        if self.sect_xml.is_empty() {
            return Err(er(Er::F, file!(), line!()));
        }
        let i = i.max(0).min(self.sect_xml.len() as i64 - 1);
        Ok(&self.sect_xml[i as usize])
    }

    fn para_xml(&mut self, p: &Para<'a>, story: &mut Story) -> R<String> {
        let mut istd = p.istd;
        let ok = self.sty.get(&istd).map_or(false, |s| s.kind == 1);
        if !ok {
            if !self.sty.get(&0).map_or(false, |s| s.kind == 1) {
                return Err(er(Er::U, file!(), line!()));
            }
            istd = 0;
        }
        if story.kind == Kind::Hdr && !p.intable && p.sprms.iter().any(|x| x.0 == 0x8418 || x.0 == 0x8419) {
            return Ok(String::new());
        }
        let boxed = story.kind == Kind::Shape;
        let mut ppr = String::with_capacity(160);
        ppr.push_str("<w:p><w:pPr>");
        self.ids_used.insert(istd);
        if !boxed {
            write!(ppr, "<w:pStyle w:val=\"S{}\"/>", istd).expect("write to String");
        }
        let mut dleft: Option<i64> = None;
        let mut has_ind = false;
        for &(op, v) in &p.sprms {
            if matches!(op, 0x845E | 0x840F | 0x840E | 0x845D | 0x8460 | 0x8411) {
                has_ind = true;
            }
            if op == 0x845E || op == 0x840F {
                dleft = Some(i16le(v, 0)? as i64);
            } else if op == 0x2461 || op == 0x2403 {
                let x = b0(v)?;
                if x <= 3 {
                    write!(ppr, "<w:jc w:val=\"{}\"/>", ["left", "center", "right", "both"][x as usize]).expect("write to String");
                }
            } else if op == 0x2640 {
                let x = b0(v)?;
                if x < 9 && !boxed {
                    write!(ppr, "<w:outlineLvl w:val=\"{}\"/>", x).expect("write to String");
                }
            }
        }
        let lst = if story.kind != Kind::Atn { self.para_list(p, istd)? } else { None };
        let mut nid: Option<u32> = None;
        let mut lvl = 0usize;
        if let Some(l) = lst {
            nid = self.numid(l.0)?;
            if let Some(n) = nid {
                lvl = (l.1 as usize).min(self.nlevels[&n] - 1);
                if !boxed {
                    write!(ppr, "<w:numPr><w:ilvl w:val=\"{}\"/><w:numId w:val=\"{}\"/></w:numPr>", lvl, n).expect("write to String");
                } else if dleft.is_none() {
                    has_ind = true;
                }
            }
        }
        if has_ind {
            let ll = match dleft {
                Some(x) => x,
                None => match nid {
                    Some(n) => self.lvleft[&n][lvl],
                    None => 0,
                },
            };
            write!(ppr, "<w:ind w:left=\"{}\"/>", ll).expect("write to String");
        }
        if p.term == 0x0c {
            let s = self.sect_for(p.cp1 + 1)?.clone();
            ppr.push_str(&s);
        }
        ppr.push_str("</w:pPr>");
        self.runs_xml(p, istd, story, &mut ppr)?;
        ppr.push_str("</w:p>");
        Ok(ppr)
    }

    fn link_rx(&mut self, pr: &Props, lk: u8, rx: &Rc<str>) -> R<Rc<str>> {
        let mut q = pr.clone();
        if lk == 1 {
            if q.color.is_none() && !self.style_has_color(q.istd.map(|x| x as u32))? {
                q.color = Some(Color::Rgb("0000FF".into()));
            }
        } else if q.istd.map_or(false, |s| self.sty.get(&(s as u32)).map_or(false, |st| st.sti == 85 || st.sti == 86)) {
            q.istd = None;
        } else {
            return Ok(rx.clone());
        }
        Ok(Rc::from(self.rpr_xml(&q)?))
    }
    fn style_has_color(&self, istd: Option<u32>) -> R<bool> {
        let mut seen: Vec<u32> = Vec::new();
        let mut cur = istd;
        while let Some(i) = cur {
            if !self.sty.contains_key(&i) || seen.contains(&i) {
                break;
            }
            seen.push(i);
            let st = self.sty[&i];
            for (op, v) in ms::parse_sprms(&st.chpx)? {
                if (op == 0x2A42 && b0(v)? != 0) || (op == 0x6870 && at(v, 3)? != 0xFF) {
                    return Ok(true);
                }
            }
            cur = if st.base != 0xFFF { Some(st.base) } else { None };
        }
        Ok(false)
    }
    fn symbol_font(&mut self, pr: &Props) -> R<Option<String>> {
        let mut ftc = if pr.f2.is_some() { pr.f2 } else { pr.f0 };
        if ftc.is_none() {
            let ci = self.cur_istd;
            let mut fl = self.flat.get(&ci).cloned();
            if fl.is_none() && self.sty.contains_key(&ci) {
                fl = Some(self.flat_props(ci)?);
            }
            ftc = fl.and_then(|f| if f.f2.is_some() { f.f2 } else { f.f0 });
        }
        match ftc {
            Some(f) if (f as usize) < self.d.ffn.len() => {
                let f = &self.d.ffn[f as usize];
                Ok(if f.chs == 2 { Some(f.main.clone()) } else { None })
            }
            _ => Ok(None),
        }
    }

    fn open_run(&mut self, rx: &Rc<str>, out: &mut String) {
        if let Some(table) = &mut self.run_table {
            if let Some(index) = table.index(rx) {
                write!(out, "<w:r runIndex=\"{}\">", index).unwrap();
            } else {
                out.push_str("<w:r>");
            }
        } else {
            out.push_str("<w:r><w:rPr>");
            out.push_str(rx);
            out.push_str("</w:rPr>");
        }
    }

    fn runs_xml(&mut self, p: &Para<'a>, istd: u32, story: &mut Story, out: &mut String) -> R<()> {
        self.cur_istd = istd;
        let base = self.eff_bools(istd, &mut Vec::new())?;
        let mut items: Vec<Item> = Vec::new();
        let empty: Rc<str> = Rc::from("");
        for f in &story.fstack {
            if f.res && f.lkind == 1 {
                if let Some(ix) = &f.instr_x {
                    items.push(Item { rx: empty.clone(), pay: Pay::X("<w:fldChar w:fldCharType=\"begin\"/>".into()) });
                    items.push(Item { rx: empty.clone(), pay: Pay::X(ix.clone()) });
                    items.push(Item { rx: empty.clone(), pay: Pay::X("<w:fldChar w:fldCharType=\"separate\"/>".into()) });
                }
            }
        }
        let d = self.d;
        for (c0, c1, g) in self.chpx_runs(p.cp0, p.cp1)? {
            let start = (c0 as usize).min(d.text.len());
            let end = (c1 as usize).min(d.text.len());
            let seg = &d.text[start.min(end)..end];
            let style_key = (istd, story.kind == Kind::Shape, g);
            if let Some((pr, rx)) = self.run_props.get(&style_key).cloned() {
                self.seg_xml(c0, seg, &pr, &rx, &mut items, story)?;
                continue;
            }
            let mut pr = self.char_props_b(g, &base)?;
            if pr.rdel == Some(true) {
                continue;
            }
            if story.kind == Kind::Shape {
                let fp = self.flat_props(istd)?;
                pr = Self::overlay(&fp, &pr);
            }
            let key: RprKey = ([pr.istd, pr.f0, pr.f1, pr.f2, pr.fbi], [pr.b, pr.i, pr.caps, pr.smallcaps, pr.vanish], pr.sz, pr.iss, pr.pos, color_val(&pr.color));
            let rx: Rc<str> = match self.rpr_memo.get(&key) {
                Some(r) => r.clone(),
                None => {
                    let r: Rc<str> = Rc::from(self.rpr_xml(&pr)?);
                    self.rpr_memo.insert(key, r.clone());
                    r
                }
            };
            if self.run_props.len() < 2048 {
                self.run_props.insert(style_key, (pr.clone(), rx.clone()));
            }
            self.seg_xml(c0, seg, &pr, &rx, &mut items, story)?;
        }
        for f in story.fstack.iter().rev() {
            if f.res && f.lkind == 1 && f.instr_x.is_some() {
                items.push(Item { rx: empty.clone(), pay: Pay::X("<w:fldChar w:fldCharType=\"end\"/>".into()) });
            }
        }
        if story.kind == Kind::Main && self.depth == 1 && !p.intable && !items.is_empty() {
            if let Some(table) = &mut self.run_table {
                if items.iter().all(|it| matches!(&it.pay, Pay::T(toks)
                    if toks.iter().all(|t| matches!(t, Tok::T(_))))) {
                    let offset = out.len();
                    table.plain(items, out);
                    let runs = table.runs.paragraphs.last().unwrap();
                    if runs.iter().any(|r| r.text.contains("lastRenderedPageBreak")) {
                        out.truncate(offset);
                        let runs = table.runs.paragraphs.pop().unwrap();
                        for r in runs {
                            if let Some(index) = r.style {
                                write!(out, r#"<w:r runIndex="{}">"#, index).unwrap();
                            } else { out.push_str("<w:r>"); }
                            emit_script_runs(&r.text, out);
                            out.push_str("</w:r>");
                        }
                    }
                    return Ok(());
                }
            }
        }
        let nmath = items.iter().filter(|it| matches!(it.pay, Pay::M(_))).count();
        if nmath > 0 {
            let alone = nmath == 1
                && !items.iter().any(|it| {
                    if let Pay::T(toks) = &it.pay {
                        let t: String = toks.iter().filter_map(|k| if let Tok::T(t) = k { Some(t.as_str()) } else { None }).collect();
                        !util_strip(&t).is_empty()
                    } else {
                        false
                    }
                });
            items = items
                .into_iter()
                .map(|it| match it.pay {
                    Pay::M(x) => Item { rx: it.rx, pay: Pay::R(if alone { format!("<m:oMathPara>{}</m:oMathPara>", x) } else { x }) },
                    _ => it,
                })
                .collect();
        }
        if items.iter().any(|it| matches!(&it.pay, Pay::S(_, _, true))) {
            let (mut a, mut b): (Vec<Item>, Vec<Item>) = (Vec::new(), Vec::new());
            for it in items {
                if matches!(&it.pay, Pay::S(_, _, true)) {
                    b.push(it);
                } else {
                    a.push(it);
                }
            }
            a.extend(b);
            items = a;
        }
        if items.iter().any(|it| matches!(it.pay, Pay::S(..))) {
            let n = items.len();
            let mut new: Vec<Item> = Vec::new();
            let mut src: Vec<Option<Item>> = items.into_iter().map(Some).collect();
            let mut k = 0;
            while k < n {
                if matches!(src[k].as_ref().unwrap().pay, Pay::S(..)) {
                    let mut j = k;
                    while j < n && matches!(src[j].as_ref().unwrap().pay, Pay::S(..)) {
                        j += 1;
                    }
                    let mut grp: Vec<Item> = (k..j).map(|x| src[x].take().unwrap()).collect();
                    grp.sort_by_key(|it| if let Pay::S(z, _, _) = it.pay { z } else { 0 });
                    for it in grp {
                        if let Pay::S(_, x, _) = it.pay {
                            new.push(Item { rx: it.rx, pay: Pay::R(x) });
                        }
                    }
                    k = j;
                } else {
                    new.push(src[k].take().unwrap());
                    k += 1;
                }
            }
            items = new;
        }
        let n = items.len();
        let mut i = 0;
        while i < n {
            match &items[i].pay {
                Pay::R(x) => {
                    out.push_str(x);
                    i += 1;
                    continue;
                }
                Pay::T(_) => {
                    let rx = &items[i].rx;
                    self.open_run(rx, out);
                    let mut pending: std::borrow::Cow<'_, str> = std::borrow::Cow::Borrowed("");
                    while i < n && (Rc::ptr_eq(&items[i].rx, rx) || items[i].rx == *rx) {
                        let Pay::T(toks) = &items[i].pay else { break };
                        for tok in toks {
                            match tok {
                                Tok::T(t) if pending.is_empty() => pending = std::borrow::Cow::Borrowed(t),
                                Tok::T(t) => pending.to_mut().push_str(t),
                                Tok::X(t) => {
                                    emit_script_runs(&pending, out);
                                    pending = std::borrow::Cow::Borrowed("");
                                    out.push_str(t);
                                }
                            }
                        }
                        i += 1;
                    }
                    emit_script_runs(&pending, out);
                    out.push_str("</w:r>");
                }
                Pay::X(x) => {
                    self.open_run(&items[i].rx, out);
                    out.push_str(x);
                    out.push_str("</w:r>");
                    i += 1;
                }
                Pay::M(_) | Pay::S(..) => return Err(er(Er::F, file!(), line!())),
            }
        }
        Ok(())
    }
}

struct SegCx {
    cur: Vec<Tok>,
    rxl: [Option<Rc<str>>; 3],
}

impl<'a> Builder<'a> {
    fn curx(&mut self, story: &Story, cx: &mut SegCx, pr: &Props, rx: &Rc<str>) -> R<Rc<str>> {
        let mut lk = 0u8;
        for f in story.fstack.iter().rev() {
            if f.res && f.lkind != 0 {
                lk = f.lkind;
                break;
            }
        }
        if lk == 0 {
            return Ok(rx.clone());
        }
        if let Some(r) = &cx.rxl[lk as usize] {
            return Ok(r.clone());
        }
        let r = self.link_rx(pr, lk, rx)?;
        cx.rxl[lk as usize] = Some(r.clone());
        Ok(r)
    }
    fn flush(&mut self, story: &Story, cx: &mut SegCx, pr: &Props, rx: &Rc<str>, items: &mut Vec<Item>) -> R<()> {
        if !cx.cur.is_empty() {
            let r = self.curx(story, cx, pr, rx)?;
            items.push(Item { rx: r, pay: Pay::T(std::mem::take(&mut cx.cur)) });
        }
        Ok(())
    }
    fn special(&mut self, xml: String, story: &Story, cx: &mut SegCx, pr: &Props, rx: &Rc<str>, items: &mut Vec<Item>) -> R<()> {
        self.flush(story, cx, pr, rx, items)?;
        if !xml.is_empty() {
            let r = self.curx(story, cx, pr, rx)?;
            items.push(Item { rx: r, pay: Pay::X(xml) });
        }
        Ok(())
    }
    fn text(&mut self, t: String, symfont: &Option<String>, cx: &mut SegCx) {
        if t.is_empty() {
            return;
        }
        if let Some(sf) = symfont {
            if t.chars().any(|c| is_pua(c as u32)) {
                let mut k = 0usize;
                for (bi, c) in t.char_indices() {
                    if is_pua(c as u32) {
                        if bi > k {
                            cx.cur.push(Tok::T(t[k..bi].to_string()));
                        }
                        cx.cur.push(Tok::X(format!("<w:sym w:font=\"{}\" w:char=\"{:04X}\"/>", xesc(sf), c as u32)));
                        k = bi + c.len_utf8();
                    }
                }
                if k < t.len() {
                    cx.cur.push(Tok::T(t[k..].to_string()));
                }
                return;
            }
        }
        cx.cur.push(Tok::T(t));
    }

    fn seg_xml(&mut self, c0: i64, seg: &[u32], pr: &Props, rx: &Rc<str>, items: &mut Vec<Item>, story: &mut Story) -> R<()> {
        let d = self.d;
        if story.kind == Kind::Main && !self.refcps.is_empty() {
            let hits: Vec<i64> = (c0..c0 + seg.len() as i64).filter(|&cp| cp >= 0 && cp <= u32::MAX as i64 && self.refcps.contains(&(cp as u32)) && seg[(cp - c0) as usize] >= 0x20).collect();
            if !hits.is_empty() {
                let mut pos = 0usize;
                for cp in hits {
                    let i = (cp - c0) as usize;
                    if i > pos {
                        self.seg_xml(c0 + pos as i64, &seg[pos..i], pr, rx, items, story)?;
                    }
                    let x = self.note_ref(cp)?;
                    if !x.is_empty() {
                        items.push(Item { rx: rx.clone(), pay: Pay::X(x) });
                    }
                    pos = i + 1;
                }
                if pos < seg.len() {
                    self.seg_xml(c0 + pos as i64, &seg[pos..], pr, rx, items, story)?;
                }
                return Ok(());
            }
        }
        if pr.sym.is_some() && seg.len() == 1 && seg[0] == 0x28 {
            let x = self.sym_run(pr.sym.unwrap());
            items.push(Item { rx: rx.clone(), pay: Pay::X(x) });
            return Ok(());
        }
        let symfont = self.symbol_font(pr)?;
        let mut cx = SegCx { cur: Vec::new(), rxl: [None, None, None] };
        let mut last = 0usize;
        let mut idx = 0usize;
        while idx < seg.len() {
            if !is_ctrl(seg[idx]) {
                idx += 1;
                continue;
            }
            let i = idx;
            idx += 1;
            let t_u = &seg[last..i];
            let t: String = s32(t_u);
            last = i + 1;
            let ch = seg[i];
            if story.fstack.last().map_or(false, |f| !f.res) {
                story.fstack.last_mut().unwrap().parts.push_str(&t);
                if ch == 0x14 {
                    let x = field_instr(story.fstack.last_mut().unwrap())?;
                    self.special(x, story, &mut cx, pr, rx, items)?;
                    story.fstack.last_mut().unwrap().res = true;
                    self.special("<w:fldChar w:fldCharType=\"separate\"/>".into(), story, &mut cx, pr, rx, items)?;
                    if pr.ole2 == Some(true) && pr.picloc.is_some() && up_starts(&story.fstack.last().unwrap().ftext, "EMBED") {
                        if let Some(eq) = d.eqs.get(&format!("_{}", pr.picloc.unwrap())) {
                            self.flush(story, &mut cx, pr, rx, items)?;
                            let m = super::mtef::to_omml(eq)?;
                            let r = self.curx(story, &mut cx, pr, rx)?;
                            items.push(Item { rx: r, pay: Pay::M(m) });
                            story.fstack.last_mut().unwrap().eq = true;
                        }
                    }
                } else if ch == 0x15 {
                    let x = field_instr(story.fstack.last_mut().unwrap())?;
                    self.special(x, story, &mut cx, pr, rx, items)?;
                    story.fstack.pop();
                    self.special("<w:fldChar w:fldCharType=\"end\"/>".into(), story, &mut cx, pr, rx, items)?;
                } else if ch == 0x01 {
                    if pr.data == Some(true) && pr.picloc.is_some() {
                        let picloc = pr.picloc.unwrap() as usize;
                        let f = story.fstack.last().unwrap();
                        if f.parts.contains("FORM") {
                            let ffx = self.ffdata(picloc);
                            if !ffx.is_empty() {
                                let bi = f.begin;
                                if bi >= items.len() {
                                    return Err(er(Er::F, file!(), line!()));
                                }
                                let rx0 = items[bi].rx.clone();
                                items[bi] = Item { rx: rx0, pay: Pay::X(format!("<w:fldChar w:fldCharType=\"begin\">{}</w:fldChar>", ffx)) };
                            }
                        } else if f.hdata.is_none() {
                            let h = self.hyperlink_data(picloc);
                            story.fstack.last_mut().unwrap().hdata = h;
                        }
                    }
                } else if ch == 0x13 {
                    let x = field_instr(story.fstack.last_mut().unwrap())?;
                    self.special(x, story, &mut cx, pr, rx, items)?;
                    story.fstack.last_mut().unwrap().parts.clear();
                    self.special("<w:fldChar w:fldCharType=\"begin\"/>".into(), story, &mut cx, pr, rx, items)?;
                    story.fstack.push(new_field(items.len().wrapping_sub(1)));
                }
                continue;
            }
            let fldvan = pr.fldvan == Some(true);
            if !fldvan {
                self.text(t, &symfont, &mut cx);
            }
            match ch {
                0x09 => {
                    if !fldvan {
                        cx.cur.push(Tok::X("<w:tab/>".into()));
                    }
                }
                0x0b => {
                    if !fldvan {
                        cx.cur.push(if story.kind == Kind::Atn { Tok::T(" ".into()) } else { Tok::X("<w:br/>".into()) });
                    }
                }
                0x1e => cx.cur.push(Tok::X("<w:noBreakHyphen/>".into())),
                0x1f => cx.cur.push(Tok::X("<w:softHyphen/>".into())),
                0x13 => {
                    let mut ff = String::new();
                    if pr.data == Some(true) && pr.picloc.is_some() {
                        ff = self.ffdata(pr.picloc.unwrap() as usize);
                    }
                    self.special(format!("<w:fldChar w:fldCharType=\"begin\">{}</w:fldChar>", ff), story, &mut cx, pr, rx, items)?;
                    story.fstack.push(new_field(items.len().wrapping_sub(1)));
                }
                0x14 => {}
                0x15 => {
                    if !story.fstack.is_empty() {
                        story.fstack.pop();
                        self.special("<w:fldChar w:fldCharType=\"end\"/>".into(), story, &mut cx, pr, rx, items)?;
                    }
                }
                0x01 => {
                    if pr.spec == Some(true) && pr.data != Some(true) && pr.picloc.is_some() && story.draw && !story.fstack.iter().any(|f| f.eq) {
                        let obj = story.fstack.iter().filter(|f| f.res).any(|f| up_starts(&f.ftext, "EMBED") || up_starts(&f.ftext, "LINK ") || up_starts(&f.ftext, "OLE"));
                        let x = self.pic_run(pr, obj)?;
                        self.special(x, story, &mut cx, pr, rx, items)?;
                    }
                }
                0x08 => {
                    if pr.spec == Some(true) && story.kind == Kind::Main && !story.fstack.iter().any(|f| f.eq) {
                        if let Some((z, x, fl)) = self.shape_run(c0 + i as i64)? {
                            self.flush(story, &mut cx, pr, rx, items)?;
                            items.push(Item { rx: rx.clone(), pay: Pay::S(z, x, fl) });
                        }
                    }
                }
                0x02 => {
                    if pr.spec == Some(true) && story.kind == Kind::Main {
                        let x = self.note_ref(c0 + i as i64)?;
                        self.special(x, story, &mut cx, pr, rx, items)?;
                    }
                }
                0x05 => {
                    if pr.spec == Some(true) && story.kind == Kind::Main {
                        let x = self.comment_ref(c0 + i as i64)?;
                        self.special(x, story, &mut cx, pr, rx, items)?;
                    }
                }
                _ => {}
            }
        }
        let t = s32(&seg[last.min(seg.len())..]);
        if story.fstack.last().map_or(false, |f| !f.res) {
            story.fstack.last_mut().unwrap().parts.push_str(&t);
        } else if pr.fldvan != Some(true) {
            self.text(t, &symfont, &mut cx);
        }
        self.flush(story, &mut cx, pr, rx, items)?;
        Ok(())
    }

    fn hyperlink_data(&self, off: usize) -> Option<(Option<String>, Option<String>)> {
        let dd = self.d.data.as_ref()?;
        if off + 100 > dd.len() {
            return None;
        }
        let lcb = u32le(dd, off).ok()? as usize;
        let cbh = u16le(dd, off + 4).ok()? as usize;
        let end = dd.len().min(off + lcb);
        let mut q = off + cbh + 1 + 16;
        let _ver = u32le(dd, q).ok()?;
        let flags = u32le(dd, q + 4).ok()?;
        q += 8;
        if flags & 0x10 != 0 {
            let n = u32le(dd, q).ok()? as usize;
            q += 4 + 2 * n;
        }
        if flags & 0x80 != 0 {
            let n = u32le(dd, q).ok()? as usize;
            q += 4 + 2 * n;
        }
        let mut url: Option<String> = None;
        let mut loc: Option<String> = None;
        if flags & 0x1 != 0 {
            if flags & 0x100 != 0 {
                let n = u32le(dd, q).ok()? as usize;
                let s = utf16_replace(sl(dd, q + 4, q + 4 + 2 * n));
                url = Some(upto_nul(&s).to_string());
                q += 4 + 2 * n;
            } else {
                let guid = sl(dd, q, q + 16);
                q += 16;
                if guid != URL_MONIKER {
                    return None;
                }
                let n = u32le(dd, q).ok()? as usize;
                let s = utf16_replace(sl(dd, q + 4, q + 4 + n));
                url = Some(upto_nul(&s).to_string());
                q += 4 + n;
            }
        }
        if flags & 0x8 != 0 && q + 4 <= end {
            let n = u32le(dd, q).ok()? as usize;
            let s = utf16_replace(sl(dd, q + 4, q + 4 + 2 * n));
            loc = Some(upto_nul(&s).to_string());
        }
        let nz = |x: Option<String>| x.filter(|s| !s.is_empty());
        let (url, loc) = (nz(url), nz(loc));
        if url.is_none() && loc.is_none() {
            return None;
        }
        Some((url, loc))
    }

    fn ffdata(&self, off: usize) -> String {
        fn inner(dd: &[u8], off: usize) -> Option<String> {
            if off + 80 > dd.len() {
                return Some(String::new());
            }
            let q = off + u16le(dd, off + 4).ok()? as usize;
            if u32le(dd, q).ok()? != 0xFFFFFFFF {
                return Some(String::new());
            }
            let bits = u16le(dd, q + 4).ok()?;
            if bits & 3 != 1 {
                return Some(String::new());
            }
            let ires = (bits >> 2) & 0x1F;
            let n = u16le(dd, q + 10).ok()? as usize;
            let wdef = u16le(dd, q + 10 + 2 + 2 * n + 2).ok()?;
            let chk = ires == 1 || (ires == 25 && wdef == 1);
            Some(format!("<w:ffData><w:checkBox><w:default w:val=\"{}\"/><w:checked w:val=\"{}\"/></w:checkBox></w:ffData>", wdef & 1, if chk { 1 } else { 0 }))
        }
        match &self.d.data {
            None => String::new(),
            Some(dd) => inner(dd, off).unwrap_or_default(),
        }
    }

    fn next_rid(&mut self) -> u32 {
        self.rid += 1;
        self.rid
    }
    fn add_media(&mut self, ext: &str, blob: Vec<u8>) -> String {
        self.nmedia += 1;
        let name = format!("media/image{}.{}", self.nmedia, ext);
        self.media.push((format!("word/{}", name), blob));
        let rid = format!("rId{}", self.next_rid());
        self.rels.push(format!("<Relationship Id=\"{}\" Type=\"{}/image\" Target=\"{}\"/>", rid, R_NS, name));
        rid
    }
    fn pic_xml(&mut self, cx: i64, cy: i64, alt: &str, ext: &str, blob: Vec<u8>) -> String {
        let rid = self.add_media(ext, blob);
        self.ndraw += 1;
        format!(
            "<w:drawing><wp:inline><wp:extent cx=\"{}\" cy=\"{}\"/><wp:docPr id=\"{}\" name=\"Image{}\" descr=\"{}\"/><a:graphic><a:graphicData uri=\"http://schemas.openxmlformats.org/drawingml/2006/picture\"><pic:pic><pic:blipFill><a:blip r:embed=\"{}\"/></pic:blipFill></pic:pic></a:graphicData></a:graphic></wp:inline></w:drawing>",
            cx.max(0),
            cy.max(0),
            self.ndraw,
            self.ndraw,
            xesc(&bad_xml_sub(alt)),
            rid
        )
    }
    fn pic_run(&mut self, pr: &Props, obj: bool) -> R<String> {
        let empty: Vec<u8> = Vec::new();
        let data: &Vec<u8> = self.d.data.as_ref().unwrap_or(&empty);
        let info = match escher::parse_inline_pic(data, pr.picloc.unwrap() as usize) {
            Ok(i) => i,
            Err(Er::U) => return Ok(String::new()),
            Err(e) => return Err(e),
        };
        let blob = match info.blob {
            None => return Ok(String::new()),
            Some(b) => b,
        };
        let ext = info.ext.unwrap();
        if pr.ole2 == Some(true) || obj {
            let rid = self.add_media(ext, blob);
            return Ok(format!("<w:object><v:shape><v:imagedata r:id=\"{}\"/></v:shape></w:object>", rid));
        }
        Ok(self.pic_xml(info.w * 635, info.h * 635, "", ext, blob))
    }
    fn dgg(&mut self) -> R<Rc<escher::Dgg>> {
        if self.dgg.is_none() {
            let (fc, lcb) = self.d.fl(ms::F_DGGINFO);
            let g = match escher::parse_dgg(&self.d.tb, fc, lcb) {
                Ok(g) => g,
                Err(Er::B) => return Err(Er::B),
                Err(_) => escher::Dgg::empty(),
            };
            self.dgg = Some(Rc::new(g));
        }
        Ok(self.dgg.as_ref().unwrap().clone())
    }
    fn shape_run(&mut self, cp: i64) -> R<Option<(i64, String, bool)>> {
        let d = self.d;
        if cp < 0 || cp > u32::MAX as i64 {
            return Ok(None);
        }
        let spa = match d.spa.get(&(cp as u32)) {
            Some(s) => s,
            None => return Ok(None),
        };
        let g = self.dgg()?;
        let si = match g.map.get(&spa.spid) {
            Some(i) => *i,
            None => return Ok(None),
        };
        let sh = &g.shapes[si];
        let mut z = g.order.get(&spa.spid).map(|x| *x as i64).unwrap_or(0);
        if matches!(sh.props.get(&0x00C0), Some(escher::Prop::B(b)) if !b.is_empty()) {
            z -= 1000000;
        }
        let mut members: Vec<&escher::Shape> = vec![sh];
        for &k in &sh.kids {
            members.push(&g.shapes[k]);
        }
        let mut out = String::new();
        let mut any = false;
        let flat = !members.iter().skip(1).any(|m| !m.kids.is_empty());
        for (mi, m) in members.into_iter().enumerate() {
            let x = self.shape_one(m, spa, &g, if flat && mi > 0 { m.at } else { None })?;
            if !x.is_empty() {
                out.push_str(&x);
                any = true;
            }
        }
        if !any {
            return Ok(None);
        }
        Ok(Some((z, out, ((spa.flags >> 3) & 3) == 2 && d.txbx.contains_key(&spa.spid))))
    }
    fn shape_one(&mut self, sh: &escher::Shape, spa: &ms::Spa, g: &escher::Dgg, at: Option<[i32; 4]>) -> R<String> {
        let d = self.d;
        let spid = sh.spid.unwrap_or(i64::MIN);
        let cx = ((spa.r as i64 - spa.x as i64) * 635).max(0);
        let cy = ((spa.b as i64 - spa.y as i64) * 635).max(0);
        let tbx = if sh.spid.is_some() { d.txbx.get(&spid) } else { None };
        let wa = match sh.props.get(&0x00C0) {
            Some(escher::Prop::B(b)) if !b.is_empty() => Some(b),
            _ => None,
        };
        if tbx.is_none() {
            if let Some(wa) = wa {
                let txt = bad_xml_sub(&escher::wz(wa));
                if !util_strip(&txt).is_empty() {
                    let k = if self.sty.contains_key(&0) { 0 } else { *self.sty.keys().min().ok_or_else(|| er(Er::F, file!(), line!()))? };
                    let sid = self.style_id(k)?;
                    let mut inner = String::new();
                    for line in txt.replace('\r', "\n").split('\n') {
                        if !util_strip(line).is_empty() {
                            write!(inner, "<w:p><w:pPr><w:pStyle w:val=\"{}\"/></w:pPr><w:r><w:rPr></w:rPr><w:t xml:space=\"preserve\">{}</w:t></w:r></w:p>", sid, xesc(line)).expect("write to String");
                        }
                    }
                    self.ndraw += 1;
                    return Ok(format!(
                        "<w:r><w:drawing><wp:anchor><wp:extent cx=\"{}\" cy=\"{}\"/><wp:docPr id=\"{}\" name=\"Shape{}\"/><a:graphic><a:graphicData uri=\"http://schemas.microsoft.com/office/word/2010/wordprocessingShape\"><wps:wsp><wps:txbx><w:txbxContent>{}</w:txbxContent></wps:txbx></wps:wsp></a:graphicData></a:graphic></wp:anchor></w:drawing></w:r>",
                        cx, cy, self.ndraw, self.ndraw, inner
                    ));
                }
            }
        }
        if let Some(tbx) = tbx {
            let c0 = d.base[ms::ST_TXBX] + tbx.0 as i64;
            let c1 = d.base[ms::ST_TXBX] + tbx.1 as i64;
            if c1 > c0 + 1 {
                let mut sub = Story::new(if sh.typ == Some(202) { Kind::Txbx } else { Kind::Shape });
                let paras = self.paragraphs(c0, c1, &[])?;
                let inner = self.body_xml(paras, &mut sub, true)?;
                let by = (spa.flags >> 3) & 3;
                let rel = if by < 3 { ["margin", "page", "paragraph"][by as usize] } else { "paragraph" };
                self.ndraw += 1;
                let at = match at {
                    Some(a) => format!(" at=\"{} {} {} {} {}\"", spa.spid, a[0], a[1], a[2], a[3]),
                    None => String::new(),
                };
                let relh = ["margin", "page", "column", "column"][((spa.flags >> 1) & 3) as usize];
                return Ok(format!(
                    "<w:r><w:drawing><wp:anchor{}><wp:positionH relativeFrom=\"{}\"><wp:posOffset>{}</wp:posOffset></wp:positionH><wp:positionV relativeFrom=\"{}\"><wp:posOffset>{}</wp:posOffset></wp:positionV><wp:extent cx=\"{}\" cy=\"{}\"/><wp:docPr id=\"{}\" name=\"Shape{}\"/><a:graphic><a:graphicData uri=\"http://schemas.microsoft.com/office/word/2010/wordprocessingShape\"><wps:wsp><wps:txbx><w:txbxContent>{}</w:txbxContent></wps:txbx></wps:wsp></a:graphicData></a:graphic></wp:anchor></w:drawing></w:r>",
                    at,
                    relh,
                    spa.x as i64 * 635,
                    rel,
                    spa.y as i64 * 635,
                    cx,
                    cy,
                    self.ndraw,
                    self.ndraw,
                    inner
                ));
            }
            return Ok(String::new());
        }
        if let Some(escher::Prop::I(pib)) = sh.props.get(&0x0104) {
            let pib = *pib as usize;
            if pib >= 1 && pib <= g.bstore.len() {
                let (fo, _size, emb) = &g.bstore[pib - 1];
                let mut emb: Option<escher::Blip> = emb.clone();
                if emb.is_none() {
                    if let Some(fo) = fo {
                        if *fo != 0xFFFFFFFF {
                            emb = match escher::parse_blip(&d.wd, *fo as usize, None) {
                                Ok(x) => x,
                                Err(Er::B) => return Err(Er::B),
                                Err(_) => None,
                            };
                        }
                    }
                }
                if let Some((ext, blob)) = emb {
                    let x = self.pic_xml(cx, cy, "", ext, blob);
                    return Ok(format!("<w:r>{}</w:r>", x));
                }
            }
        }
        Ok(String::new())
    }

    fn note_ref(&mut self, cp: i64) -> R<String> {
        let d = self.d;
        for (ki, refs, txts, base, tag) in [(0usize, &d.fnd_ref, &d.fnd_txt, d.base[ms::ST_FTN], "footnote"), (1usize, &d.edn_ref, &d.edn_txt, d.base[ms::ST_EDN], "endnote")] {
            if let Some(k) = refs.iter().position(|&c| c as i64 == cp) {
                if k + 1 >= txts.len() || k + 1 >= refs.len() {
                    return Ok(String::new());
                }
                let nid = self.notes[ki].len() + 1;
                let c0 = base + txts[k] as i64;
                let c1 = base + txts[k + 1] as i64;
                self.notes[ki].push(String::new());
                let mut inner = String::new();
                if c1 > c0 {
                    let paras = self.paragraphs(c0, c1, &[])?;
                    let mut st = Story::new(if ki == 0 { Kind::Ftn } else { Kind::Edn });
                    inner = self.body_xml(paras, &mut st, true)?;
                }
                self.notes[ki][nid - 1] = format!("<w:{} w:id=\"{}\">{}</w:{}>", tag, nid, inner, tag);
                return Ok(format!("<w:{}Reference w:id=\"{}\"/>", tag, nid));
            }
        }
        Ok(String::new())
    }
    fn comment_ref(&mut self, cp: i64) -> R<String> {
        let d = self.d;
        for (k, &(rcp, ibst)) in d.atn_ref.iter().enumerate() {
            if rcp as i64 == cp && k + 1 < d.atn_txt.len() {
                let c0 = d.base[ms::ST_ATN] + d.atn_txt[k] as i64;
                let c1 = d.base[ms::ST_ATN] + d.atn_txt[k + 1] as i64;
                let cid = self.comments.len() + 1;
                self.comments.push(String::new());
                let mut inner = String::new();
                if c1 > c0 {
                    let paras = self.paragraphs(c0, c1, &[])?;
                    let mut st = Story::new(Kind::Atn);
                    inner = self.body_xml(paras, &mut st, true)?;
                }
                let au = d.atn_owners.get(ibst as usize).cloned().unwrap_or_default();
                self.comments[cid - 1] = format!("<w:comment w:id=\"{}\" w:author=\"{}\">{}</w:comment>", cid, xesc(&bad_xml_sub(&au)), inner);
                return Ok(format!("<w:commentReference w:id=\"{}\"/>", cid));
            }
        }
        Ok(String::new())
    }
    fn sym_run(&self, sym: (u16, u16)) -> String {
        let (ftc, ch) = sym;
        let name = self.d.ffn.get(ftc as usize).map(|f| f.main.as_str()).unwrap_or("");
        let mut ch = ch as u32;
        let ln = name.to_ascii_lowercase();
        if ch < 0x100 && (ln.starts_with("symbol") || ln.starts_with("wingdings") || ln.starts_with("webdings")) {
            ch |= 0xF000;
        }
        format!("<w:sym w:font=\"{}\" w:char=\"{:04X}\"/>", xesc(name), ch)
    }
}

fn new_field(begin: usize) -> Field {
    Field { res: false, parts: String::new(), lkind: 0, hdata: None, begin, instr_x: None, ftext: String::new(), eq: false }
}

impl<'a> Builder<'a> {
    fn body_xml(&mut self, paras: Vec<Para<'a>>, story: &mut Story, _tables: bool) -> R<String> {
        self.depth += 1;
        if self.depth > 48 {
            return Err(er(Er::F, file!(), line!()));
        }
        let r = self.body_xml_in(paras, story);
        self.depth -= 1;
        r
    }
    fn body_xml_in(&mut self, paras: Vec<Para<'a>>, story: &mut Story) -> R<String> {
        let mut out: Vec<String> = Vec::new();
        let paras = self.expand(paras)?;
        let n = paras.len();
        let mut i = 0;
        while i < n {
            let p = &paras[i];
            if p.intable {
                let mut j = i;
                while j < n && paras[j].intable {
                    j += 1;
                }
                if story.kind == Kind::Shape {
                    let grp: Vec<&Para<'a>> = paras[i..j].iter().filter(|q| !(q.ttp || q.ittp)).collect();
                    if !grp.is_empty() {
                        let px = self.para_xml(grp[0], story)?;
                        let mut rest = String::new();
                        for q in &grp[1..] {
                            self.runs_xml(q, q.istd, story, &mut rest)?;
                        }
                        let mut s = px;
                        if !s.ends_with("</w:p>") {
                            return Err(er(Er::F, file!(), line!()));
                        }
                        s.truncate(s.len() - 6);
                        s.push_str(&rest);
                        s.push_str("</w:p>");
                        out.push(s);
                    }
                } else {
                    out.push(self.table_xml(&paras[i..j], story, 1)?);
                }
                i = j;
            } else {
                if p.pbb != 0 && !out.is_empty() {
                    let last = out.last_mut().unwrap();
                    if last.starts_with("<w:p>") {
                        if !last.ends_with("</w:p>") {
                            return Err(er(Er::F, file!(), line!()));
                        }
                        last.truncate(last.len() - 6);
                        last.push_str("<w:r><w:br w:type=\"page\"/></w:r></w:p>");
                    } else {
                        out.push("<w:p><w:r><w:br w:type=\"page\"/></w:r></w:p>".into());
                    }
                } else if p.pbb == 2 {
                    out.push("<w:p><w:r><w:br w:type=\"page\"/></w:r></w:p>".into());
                }
                let x = self.para_xml(p, story)?;
                out.push(x);
                i += 1;
            }
        }
        Ok(out.concat())
    }

    fn expand(&self, paras: Vec<Para<'a>>) -> R<Vec<Para<'a>>> {
        let txt = &self.d.text;
        let mut out: Vec<Para<'a>> = Vec::new();
        let pb = |c: u32| c == 0x0c || c == 0x0e;
        for p in paras {
            let has = !p.intable && (p.cp0..p.cp1).any(|k| pb(txt[k as usize]));
            if !has {
                out.push(p);
                continue;
            }
            let mut a = p.cp0;
            let mut first = true;
            loop {
                let mut b: i64 = -1;
                let mut k = a;
                while k < p.cp1 {
                    let c = txt[k as usize];
                    if pb(c) {
                        if c == 0x0c || self.sect_cols(k)? <= 1 {
                            b = k;
                            break;
                        }
                    }
                    k += 1;
                }
                let mut q = p.clone();
                q.cp0 = a;
                q.cp1 = if b >= 0 { b } else { p.cp1 };
                if b >= 0 {
                    q.term = 0;
                }
                if !first {
                    q.pbb = 2;
                }
                if !(first && q.cp1 == q.cp0 && b >= 0 && !out.is_empty()) {
                    out.push(q);
                }
                if b < 0 {
                    break;
                }
                first = false;
                a = b + 1;
            }
        }
        Ok(out)
    }

    fn sect_cols(&self, cp: i64) -> R<u32> {
        let d = self.d;
        let i = d.sect_cps.partition_point(|&x| (x as i64) <= cp) as i64 - 1;
        if d.sects.is_empty() {
            return Err(er(Er::F, file!(), line!()));
        }
        let i = i.max(0).min(d.sects.len() as i64 - 1) as usize;
        for (op, v) in ms::parse_sprms(&d.sects[i])? {
            if op == 0x500B {
                return Ok(if v.len() == 1 { v[0] as u32 + 1 } else { u16le(v, 0)? as u32 + 1 });
            }
        }
        Ok(1)
    }

    fn table_xml(&mut self, grp: &[Para<'a>], story: &mut Story, depth: u32) -> R<String> {
        self.depth += 1;
        if self.depth > 48 {
            return Err(er(Er::F, file!(), line!()));
        }
        let r = self.table_xml_in(grp, story, depth);
        self.depth -= 1;
        r
    }
    fn table_xml_in(&mut self, grp: &[Para<'a>], story: &mut Story, depth: u32) -> R<String> {
        let mut rows: Vec<(Vec<Vec<CellItem<'_, 'a>>>, &Para<'a>)> = Vec::new();
        let mut cells: Vec<Vec<CellItem<'_, 'a>>> = Vec::new();
        let mut cur: Vec<CellItem<'_, 'a>> = Vec::new();
        let mut i = 0;
        let n = grp.len();
        while i < n {
            let p = &grp[i];
            if p.itap > depth {
                let mut j = i;
                while j < n && grp[j].itap > depth {
                    j += 1;
                }
                cur.push(CellItem::Nested(&grp[i..j]));
                i = j;
                continue;
            }
            let isttp = if depth == 1 { p.ttp } else { p.ittp };
            let iscell = if depth == 1 { p.term == 0x07 } else { p.icell };
            if isttp {
                rows.push((std::mem::take(&mut cells), p));
                cur = Vec::new();
            } else if iscell {
                cur.push(CellItem::P(p));
                cells.push(std::mem::take(&mut cur));
            } else {
                cur.push(CellItem::P(p));
            }
            i += 1;
        }
        if !cur.is_empty() || !cells.is_empty() {
            return Err(er(Er::U, file!(), line!()));
        }
        let mut defs: Vec<RowDef> = Vec::new();
        for (cs, ttp) in &rows {
            defs.push(row_def(ttp, cs.len())?);
        }
        if defs.is_empty() {
            return Err(er(Er::F, file!(), line!()));
        }
        let base = defs[0].edges[0];
        for r in defs.iter_mut() {
            let sh = r.edges[0] - base;
            if sh != 0 && sh.abs() <= EDGE_TOL {
                for e in r.edges.iter_mut() {
                    *e -= sh;
                }
            }
        }
        let mut edges: Vec<i64> = defs.iter().flat_map(|r| r.edges.iter().copied()).collect();
        edges.sort();
        edges.dedup();
        let pos = |e: i64| -> usize { edges.binary_search(&e).unwrap() };
        let mut out = format!("<w:tbl><w:tblPr><w:tblW w:w=\"{}\" w:type=\"dxa\"/></w:tblPr><w:tblGrid>", edges[edges.len() - 1] - edges[0]);
        for w in edges.windows(2) {
            write!(out, "<w:gridCol w:w=\"{}\"/>", w[1] - w[0]).expect("write to String");
        }
        out.push_str("</w:tblGrid>");
        let nrow = rows.len();
        let pad_cell = |a: i64, b: i64| -> String {
            let span = pos(b) - pos(a);
            format!("<w:tc><w:tcPr><w:tcW w:w=\"{}\" w:type=\"dxa\"/>{}</w:tcPr><w:p/></w:tc>", b - a, if span > 1 { format!("<w:gridSpan w:val=\"{}\"/>", span) } else { String::new() })
        };
        for (ri, (cs, _ttp)) in rows.iter().enumerate() {
            let r = &defs[ri];
            let mut trpr = String::new();
            if r.header && defs[..ri].iter().all(|x| x.header) {
                trpr.push_str("<w:tblHeader w:val=\"true\"/>");
            }
            write!(out, "<w:tr><w:trPr>{}</w:trPr>", trpr).expect("write to String");
            if r.edges[0] > edges[0] {
                out.push_str(&pad_cell(edges[0], r.edges[0]));
            }
            let ncell = cs.len();
            let mut carry: Vec<&CellItem<'_, 'a>> = Vec::new();
            for (k, content) in cs.iter().enumerate() {
                let tc = &r.tcs[k];
                if tc.merged {
                    continue;
                }
                let right = tc.right;
                let span = pos(r.edges[right]) as i64 - pos(r.edges[k]) as i64;
                if span == 0 {
                    carry.extend(content.iter());
                    continue;
                }
                let mut cont: Vec<&CellItem<'_, 'a>> = Vec::new();
                if !carry.is_empty() {
                    cont.append(&mut carry);
                }
                cont.extend(content.iter());
                let mut tcpr = format!("<w:tcW w:w=\"{}\" w:type=\"dxa\"/>", r.edges[right] - r.edges[k]);
                if span > 1 {
                    write!(tcpr, "<w:gridSpan w:val=\"{}\"/>", span).expect("write to String");
                }
                let mut brc = tc.brc;
                if let Some(tbl) = &r.tblb {
                    let want = [
                        tbl[if ri == 0 { 0 } else { 4 }],
                        tbl[if k == 0 { 1 } else { 5 }],
                        tbl[if ri == nrow - 1 { 2 } else { 4 }],
                        tbl[if right == ncell { 3 } else { 5 }],
                    ];
                    for q in 0..4 {
                        brc[q] = if brc[q] == 2 { 2 } else if brc[q] == 1 || want[q] { 1 } else { 0 };
                    }
                }
                let mut sides = String::new();
                for (x, vis) in ["top", "left", "bottom", "right"].iter().zip(brc.iter()) {
                    if *vis == 1 {
                        write!(sides, "<w:{} w:val=\"single\" w:sz=\"4\" w:space=\"0\" w:color=\"000000\"/>", x).expect("write to String");
                    }
                }
                write!(tcpr, "<w:tcBorders>{}</w:tcBorders>", sides).expect("write to String");
                if let Some(f) = &tc.fill {
                    write!(tcpr, "<w:shd w:fill=\"{}\" w:val=\"clear\"/>", f).expect("write to String");
                }
                if tc.vm == 1 {
                    tcpr.push_str("<w:vMerge w:val=\"restart\"/>");
                } else if tc.vm == 2 {
                    tcpr.push_str("<w:vMerge/>");
                }
                let mut body = String::new();
                for it in cont {
                    match it {
                        CellItem::Nested(g) => {
                            body.push_str(&self.table_xml(g, story, depth + 1)?);
                            body.push_str("<w:p/>");
                        }
                        CellItem::P(p) => body.push_str(&self.para_xml(p, story)?),
                    }
                }
                write!(out, "<w:tc><w:tcPr>{}</w:tcPr>{}</w:tc>", tcpr, body).expect("write to String");
            }
            if r.edges[r.edges.len() - 1] < edges[edges.len() - 1] {
                out.push_str(&pad_cell(r.edges[r.edges.len() - 1], edges[edges.len() - 1]));
            }
            out.push_str("</w:tr>");
        }
        out.push_str("</w:tbl>");
        Ok(out)
    }
}

fn row_def(ttp: &Para, ncell: usize) -> R<RowDef> {
    let mut header = false;
    let (mut deft, mut shd, mut tb, mut tb80): (Option<&[u8]>, Option<&[u8]>, Option<&[u8]>, Option<&[u8]>) = (None, None, None, None);
    for &(op, v) in &ttp.sprms {
        match op {
            0xD608 => deft = Some(v),
            0x3404 => header = b0(v)? != 0,
            0xD612 => shd = Some(v),
            0xD605 => tb80 = Some(v),
            0xD613 => tb = Some(v),
            _ => {}
        }
    }
    let deft = deft.ok_or_else(|| er(Er::U, file!(), line!()))?;
    let itc = at(deft, 0)? as usize;
    if itc != ncell || itc < 1 {
        return Err(er(Er::U, file!(), line!()));
    }
    if deft.len() < 1 + 2 * (itc + 1) {
        return Err(er(Er::U, file!(), line!()));
    }
    let mut edges: Vec<i64> = Vec::with_capacity(itc + 1);
    for k in 0..=itc {
        edges.push(i16le(deft, 1 + 2 * k)? as i64);
    }
    if edges.windows(2).any(|w| w[1] < w[0]) {
        return Err(er(Er::U, file!(), line!()));
    }
    let mut tcs: Vec<Tc> = Vec::new();
    let mut o = 1 + 2 * (itc + 1);
    let ntc = (deft.len() - o) / 20;
    for k in 0..itc {
        let tcgrf;
        let mut brcs = [0u8; 4];
        if k < ntc {
            tcgrf = u16le(deft, o)?;
            for q in 0..4 {
                let bw = deft[o + 4 + 4 * q];
                let bt = deft[o + 5 + 4 * q];
                brcs[q] = if bt == 0xFF || bw == 0xFF { 2 } else if bt != 0 && bw != 0 { 1 } else { 0 };
            }
            o += 20;
        } else {
            tcgrf = 0;
        }
        let vm = if tcgrf & 0x0040 != 0 {
            1
        } else if tcgrf & 0x0020 != 0 {
            2
        } else {
            0
        };
        let mut fill = None;
        if let Some(s) = shd {
            if 10 * k + 10 <= s.len() {
                fill = shade(&s[10 * k..10 * k + 4], &s[10 * k + 4..10 * k + 8], u16le(s, 10 * k + 8)?);
            }
        }
        tcs.push(Tc { brc: brcs, vm, fill, merged: tcgrf & 0x0002 != 0, right: k + 1 });
    }
    for k in 0..itc {
        if tcs[k].merged && k > 0 {
            let mut g = k - 1;
            while g > 0 && tcs[g].merged {
                g -= 1;
            }
            tcs[g].right = k + 1;
        }
    }
    let mut tblb = None;
    let nz = |x: u8| x != 0 && x != 0xFF;
    if let Some(t) = tb80.filter(|t| t.len() >= 24) {
        let mut a = [false; 6];
        for q in 0..6 {
            a[q] = nz(t[4 * q + 1]) && nz(t[4 * q]);
        }
        tblb = Some(a);
    } else if let Some(t) = tb.filter(|t| t.len() >= 48) {
        let mut a = [false; 6];
        for q in 0..6 {
            a[q] = nz(t[8 * q + 5]) && nz(t[8 * q + 4]);
        }
        tblb = Some(a);
    }
    Ok(RowDef { header, edges, tcs, tblb })
}

struct SectProps {
    w: i64,
    h: i64,
    title: bool,
}
fn sect_props(g: &[u8]) -> R<SectProps> {
    let (mut w, mut h, mut title) = (12240i64, 15840i64, false);
    for (op, v) in ms::parse_sprms(g)? {
        match op {
            0xB01F => w = u16le(v, 0)? as i64,
            0xB020 => h = u16le(v, 0)? as i64,
            0x301D => {
                b0(v)?;
            }
            0x300A => title = b0(v)? != 0,
            _ => {}
        }
    }
    let (w, h) = snap_page(w, h);
    Ok(SectProps { w, h, title })
}

fn digits_removed(t: &[u32]) -> Vec<u32> {
    t.iter()
        .copied()
        .filter(|&c| !((0x30..=0x39).contains(&c) || (c < 0x110000 && char::from_u32(c).map_or(false, |ch| crate::unitab::is_nd(ch)))))
        .collect()
}

impl<'a> Builder<'a> {
    fn hdd_story(&self, k: usize) -> Option<(i64, i64)> {
        let h = &self.d.hdd;
        if k + 1 >= h.len() {
            return None;
        }
        let base = self.d.base[ms::ST_HDD];
        Some((base + h[k] as i64, base + h[k + 1] as i64))
    }
    fn build_sections(&mut self) -> R<()> {
        let d = self.d;
        let facing = !d.dop.is_empty() && d.dop[0] & 1 != 0;
        self.sect_xml = Vec::new();
        let mut last: HashMap<(u8, u8), Option<String>> = HashMap::new();
        let mut lastkey: HashMap<(u8, u8), Vec<u32>> = HashMap::new();
        let mut prev_sig: Option<Vec<(u16, Vec<u8>)>> = None;
        for (si, g) in d.sects.iter().enumerate() {
            let sp = sect_props(g)?;
            let mut sig: Vec<(u16, Vec<u8>)> = ms::parse_sprms(g)?.into_iter().filter(|(op, _)| matches!(op, 0xB01F | 0xB020 | 0x301D)).map(|(op, v)| (op, v.to_vec())).collect();
            sig.sort();
            let newstyle = si > 0 && prev_sig.as_ref() != Some(&sig);
            prev_sig = Some(sig);
            let mut refs: [Vec<String>; 2] = [Vec::new(), Vec::new()];
            if !d.hdd.is_empty() {
                let idx = |part: usize, kd: u8| -> usize {
                    match (part, kd) {
                        (0, 1) => 6,
                        (0, 0) => 7,
                        (1, 1) => 8,
                        (1, 0) => 9,
                        (0, 2) => 10,
                        _ => 11,
                    }
                };
                let mut kinds: Vec<u8> = vec![0];
                if facing {
                    kinds.insert(0, 1);
                }
                if sp.title {
                    kinds.push(2);
                }
                for part in 0..2usize {
                    for &kd in &kinds {
                        let kn = ["default", "even", "first"][kd as usize];
                        let pname = if part == 0 { "header" } else { "footer" };
                        let rng = self.hdd_story(idx(part, kd) + 6 * si);
                        if let Some(r) = rng {
                            if r.1 - r.0 == 1 {
                                last.insert((part as u8, kd), None);
                                continue;
                            }
                        }
                        let x: String;
                        match rng {
                            Some(r) if r.1 - r.0 >= 2 => {
                                let paras = self.paragraphs(r.0, r.1, &[])?;
                                let mut st = Story::new(Kind::Hdr);
                                x = self.body_xml(paras, &mut st, true)?;
                                let key = digits_removed(&d.text[(r.0 as usize).min(d.text.len())..(r.1 as usize).min(d.text.len())]);
                                let same = lastkey.get(&(part as u8, kd)) == Some(&key);
                                lastkey.insert((part as u8, kd), key);
                                last.insert((part as u8, kd), Some(x.clone()));
                                if same && !newstyle {
                                    continue;
                                }
                            }
                            _ => {
                                let prev = last.get(&(part as u8, kd)).cloned().flatten();
                                match prev {
                                    Some(px) if newstyle => x = px,
                                    _ => continue,
                                }
                            }
                        }
                        let name = format!("{}{}.xml", pname, self.parts.len() + 1);
                        let tag = if part == 0 { "hdr" } else { "ftr" };
                        self.parts.push((format!("word/{}", name), format!("{}<w:{} {}>{}</w:{}>", XMLDECL, tag, NSDECL, x, tag).into_bytes()));
                        let rid = format!("rId{}", self.next_rid());
                        self.rels.push(format!("<Relationship Id=\"{}\" Type=\"{}/{}\" Target=\"{}\"/>", rid, R_NS, pname, name));
                        refs[part].push(format!("<w:{}Reference w:type=\"{}\" r:id=\"{}\"/>", pname, kn, rid));
                    }
                }
            }
            self.sect_xml.push(format!("<w:sectPr>{}{}<w:pgSz w:w=\"{}\" w:h=\"{}\"/>{}</w:sectPr>", refs[0].concat(), refs[1].concat(), sp.w, sp.h, if sp.title { "<w:titlePg/>" } else { "" }));
        }
        Ok(())
    }

    pub fn build(&mut self) -> R<Vec<(String, Vec<u8>)>> {
        let d = self.d;
        if d.styles.is_empty() {
            return Err(er(Er::U, file!(), line!()));
        }
        if d.sects.is_empty() || d.sect_cps.len() != d.sects.len() + 1 {
            return Err(er(Er::U, file!(), line!()));
        }
        self.rels = vec![format!("<Relationship Id=\"rId1\" Type=\"{}/styles\" Target=\"styles.xml\"/>", R_NS)];
        self.rid = 1;
        self.media = Vec::new();
        self.nmedia = 0;
        self.ndraw = 0;
        self.dgg = None;
        self.notes = [Vec::new(), Vec::new()];
        self.comments = Vec::new();
        let secends: Vec<u32> = d.sect_cps[1..].to_vec();
        let mut tt = std::time::Instant::now();
        self.build_sections()?;
        bt("sections", &mut tt);
        let paras = self.paragraphs(0, d.ccp[ms::ST_TEXT], &secends)?;
        bt("paragraphs", &mut tt);
        let mut story = Story::new(Kind::Main);
        let body = self.body_xml(paras, &mut story, true)?;
        bt("body_xml", &mut tt);
        let last = self.sect_xml.last().ok_or_else(|| er(Er::F, file!(), line!()))?.clone();
        if !last.contains("<w:pgSz") {
            return Err(er(Er::F, file!(), line!()));
        }
        let styles_xml = self.styles_xml()?;
        bt("styles_xml", &mut tt);
        let doc = format!("{}<w:document {}><w:body>{}{}</w:body></w:document>", XMLDECL, NSDECL, body, last);
        let summ = ms::parse_summary(&d.summary)?;
        for v in [&summ.title, &summ.author].into_iter().flatten() {
            if has_bad_xml(v) {
                return Err(er(Er::U, file!(), line!()));
            }
        }
        let core = core_xml(&summ)?;
        let mut parts = std::mem::take(&mut self.parts);
        parts.push(("docProps/core.xml".into(), core.into_bytes()));
        parts.push(("word/document.xml".into(), doc.into_bytes()));
        parts.push(("word/styles.xml".into(), styles_xml.into_bytes()));
        for (ki, tag, fname) in [(0usize, "footnotes", "footnotes.xml"), (1usize, "endnotes", "endnotes.xml")] {
            if !self.notes[ki].is_empty() {
                parts.push((format!("word/{}", fname), format!("{}<w:{} {}>{}</w:{}>", XMLDECL, tag, NSDECL, self.notes[ki].concat(), tag).into_bytes()));
                let r = self.next_rid();
                self.rels.push(format!("<Relationship Id=\"rId{}\" Type=\"{}/{}\" Target=\"{}\"/>", r, R_NS, tag, fname));
            }
        }
        if !self.comments.is_empty() {
            parts.push(("word/comments.xml".into(), format!("{}<w:comments {}>{}</w:comments>", XMLDECL, NSDECL, self.comments.concat()).into_bytes()));
            let r = self.next_rid();
            self.rels.push(format!("<Relationship Id=\"rId{}\" Type=\"{}/comments\" Target=\"comments.xml\"/>", r, R_NS));
        }
        if self.outline_num || !self.numxml.is_empty() {
            let mut lv = String::new();
            for i in 0..9 {
                write!(lv, "<w:lvl w:ilvl=\"{}\"><w:start w:val=\"1\"/><w:numFmt w:val=\"none\"/><w:suff w:val=\"nothing\"/><w:lvlText w:val=\"\"/><w:lvlJc w:val=\"left\"/><w:pPr><w:ind w:left=\"0\" w:hanging=\"0\"/></w:pPr></w:lvl>", i).expect("write to String");
            }
            parts.push((
                "word/numbering.xml".into(),
                format!("{}<w:numbering xmlns:w=\"{}\"><w:abstractNum w:abstractNumId=\"1\">{}</w:abstractNum><w:num w:numId=\"1\"><w:abstractNumId w:val=\"1\"/></w:num>{}</w:numbering>", XMLDECL, W_NS, lv, self.numxml.concat()).into_bytes(),
            ));
            let r = self.next_rid();
            self.rels.push(format!("<Relationship Id=\"rId{}\" Type=\"{}/numbering\" Target=\"numbering.xml\"/>", r, R_NS));
        }
        parts.push((
            "word/_rels/document.xml.rels".into(),
            format!("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\">{}</Relationships>", self.rels.concat()).into_bytes(),
        ));
        parts.extend(std::mem::take(&mut self.media));
        Ok(parts)
    }
}

#[repr(C)]
struct Tm {
    sec: i32,
    min: i32,
    hour: i32,
    mday: i32,
    mon: i32,
    year: i32,
    wday: i32,
    yday: i32,
    isdst: i32,
    gmtoff: i64,
    zone: *const u8,
}
extern "C" {
    fn localtime_r(t: *const i64, out: *mut Tm) -> *mut Tm;
}

fn civil(days: i64) -> (i64, i64, i64) {
    let z = days + 719468;
    let era = z.div_euclid(146097);
    let doe = z.rem_euclid(146097);
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    (if m <= 2 { y + 1 } else { y }, m, d)
}

fn iso(ft: u64) -> R<Option<String>> {
    if ft == 0 {
        return Ok(None);
    }
    let ts = (ft / 10_000_000) as i64 - 11644473600;
    if (315532800..=4102444800).contains(&ts) {
        let mut tm = Tm { sec: 0, min: 0, hour: 0, mday: 0, mon: 0, year: 0, wday: 0, yday: 0, isdst: 0, gmtoff: 0, zone: std::ptr::null() };
        let r = unsafe { localtime_r(&ts, &mut tm) };
        if r.is_null() {
            return Err(er(Er::B, file!(), line!()));
        }
        return Ok(Some(format!("{:04}-{:02}-{:02}T{:02}:{:02}:{:02}Z", tm.year as i64 + 1900, tm.mon + 1, tm.mday, tm.hour, tm.min, tm.sec)));
    }
    let secs = (ft / 10_000_000) as i64;
    let days = secs.div_euclid(86400) + (-(11644473600i64 / 86400));
    let rem = secs.rem_euclid(86400);
    let (y, m, d) = civil(days);
    if !(1..=9999).contains(&y) {
        return Err(er(Er::U, file!(), line!()));
    }
    Ok(Some(format!("{:04}-{:02}-{:02}T{:02}:{:02}:{:02}Z", y, m, d, rem / 3600, (rem % 3600) / 60, rem % 60)))
}

fn core_xml(s: &ms::Summary) -> R<String> {
    let mut o = String::from("<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n<cp:coreProperties xmlns:cp=\"http://schemas.openxmlformats.org/package/2006/metadata/core-properties\" xmlns:dc=\"http://purl.org/dc/elements/1.1/\" xmlns:dcterms=\"http://purl.org/dc/terms/\" xmlns:xsi=\"http://www.w3.org/2001/XMLSchema-instance\">");
    if let Some(c) = s.created {
        if let Some(t) = iso(c)? {
            write!(o, "<dcterms:created xsi:type=\"dcterms:W3CDTF\">{}</dcterms:created>", t).expect("write to String");
        }
    }
    if let Some(a) = &s.author {
        if !a.is_empty() {
            write!(o, "<dc:creator>{}</dc:creator>", xesc(a)).expect("write to String");
        }
    }
    if let Some(m) = s.modified {
        if let Some(t) = iso(m)? {
            write!(o, "<dcterms:modified xsi:type=\"dcterms:W3CDTF\">{}</dcterms:modified>", t).expect("write to String");
        }
    }
    if let Some(t) = &s.title {
        if !t.is_empty() {
            write!(o, "<dc:title>{}</dc:title>", xesc(t)).expect("write to String");
        }
    }
    o.push_str("</cp:coreProperties>");
    Ok(o)
}

pub fn package_parts(parts: Vec<(String, Vec<u8>)>) -> Vec<(String, Vec<u8>)> {
    let ct = "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<Types xmlns=\"http://schemas.openxmlformats.org/package/2006/content-types\"><Default Extension=\"rels\" ContentType=\"application/vnd.openxmlformats-package.relationships+xml\"/><Default Extension=\"xml\" ContentType=\"application/xml\"/><Override PartName=\"/docProps/core.xml\" ContentType=\"application/vnd.openxmlformats-package.core-properties+xml\"/><Override PartName=\"/word/document.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml\"/></Types>";
    let rels = "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\"><Relationship Id=\"rId1\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument\" Target=\"word/document.xml\"/><Relationship Id=\"rId2\" Type=\"http://schemas.openxmlformats.org/package/2006/relationships/metadata/core-properties\" Target=\"docProps/core.xml\"/></Relationships>";
    let mut out = vec![("[Content_Types].xml".to_string(), ct.as_bytes().to_vec()), ("_rels/.rels".to_string(), rels.as_bytes().to_vec())];
    out.extend(parts);
    out
}

pub fn zip_image(parts: &[(String, Vec<u8>)]) -> Vec<u8> {
    let mut out: Vec<u8> = Vec::new();
    let mut cd: Vec<u8> = Vec::new();
    for (name, data) in parts {
        let off = out.len() as u32;
        let crc = crc32fast::hash(data);
        out.extend_from_slice(&0x04034b50u32.to_le_bytes());
        out.extend_from_slice(&[20, 0, 0, 0, 0, 0, 0, 0x21, 0, 0]);
        out.extend_from_slice(&crc.to_le_bytes());
        out.extend_from_slice(&(data.len() as u32).to_le_bytes());
        out.extend_from_slice(&(data.len() as u32).to_le_bytes());
        out.extend_from_slice(&(name.len() as u16).to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(name.as_bytes());
        out.extend_from_slice(data);
        cd.extend_from_slice(&0x02014b50u32.to_le_bytes());
        cd.extend_from_slice(&[20, 0, 20, 0, 0, 0, 0, 0, 0, 0x21]);
        cd.extend_from_slice(&[0, 0]);
        cd.extend_from_slice(&crc.to_le_bytes());
        cd.extend_from_slice(&(data.len() as u32).to_le_bytes());
        cd.extend_from_slice(&(data.len() as u32).to_le_bytes());
        cd.extend_from_slice(&(name.len() as u16).to_le_bytes());
        cd.extend_from_slice(&[0u8; 12]);
        cd.extend_from_slice(&off.to_le_bytes());
        cd.extend_from_slice(name.as_bytes());
    }
    let cdoff = out.len() as u32;
    let n = parts.len() as u16;
    out.extend_from_slice(&cd);
    out.extend_from_slice(&0x06054b50u32.to_le_bytes());
    out.extend_from_slice(&[0, 0, 0, 0]);
    out.extend_from_slice(&n.to_le_bytes());
    out.extend_from_slice(&n.to_le_bytes());
    out.extend_from_slice(&(cd.len() as u32).to_le_bytes());
    out.extend_from_slice(&cdoff.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());
    out
}

thread_local! {
    pub static BT_ON: std::cell::Cell<bool> = std::cell::Cell::new(false);
    pub static BT: std::cell::RefCell<Vec<(&'static str, f64)>> = std::cell::RefCell::new(Vec::new());
}
pub fn bt(name: &'static str, t: &mut std::time::Instant) {
    if BT_ON.with(|b| b.get()) {
        let n = std::time::Instant::now();
        BT.with(|x| x.borrow_mut().push((name, (n - *t).as_secs_f64() * 1e3)));
        *t = n;
    }
}
pub fn doc_to_parts(raw: &[u8]) -> R<Vec<(String, Vec<u8>)>> {
    let mut tt = std::time::Instant::now();
    let d = ms::parse(raw)?;
    bt("ms_parse", &mut tt);
    let mut b = Builder::new(&d);
    let parts = b.build()?;
    bt("build_rest", &mut tt);
    let r = package_parts(parts);
    bt("package_parts", &mut tt);
    Ok(r)
}

pub(crate) fn doc_for_reader(raw: &[u8]) -> R<(Vec<(String, Vec<u8>)>, ReaderRuns)> {
    let d = ms::parse(raw)?;
    let mut builder = Builder::new(&d);
    builder.run_table = Some(RunTable {
        by_xml: Default::default(),
        runs: ReaderRuns { xml: format!("<w:runs xmlns:w=\"{}\">", W_NS), paragraphs: Vec::new() },
    });
    let parts = builder.build()?;
    let mut table = builder.run_table.unwrap().runs;
    table.xml.push_str("</w:runs>");
    Ok((parts, table))
}

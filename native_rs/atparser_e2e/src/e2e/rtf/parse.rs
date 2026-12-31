// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use super::codec::{self, Cdc};
use super::model::*;
use super::prep::{self, Level, Style, TsMap};
use super::rxu;
use super::text::*;
use crate::bail;
use crate::structure::re::Mode;
use crate::tir::rx::FxMap;
use crate::util::{is_space, strip, R};
use std::collections::BTreeMap;
use std::rc::Rc;

#[derive(Default, Clone, Copy)]
pub struct Flags {
    pub styname2: bool,
    pub bv: bool,
    pub uskip: bool,
    pub star: bool,
    pub linkbare: bool,
    pub chk: bool,
    pub eqruby: bool,
    pub shp: bool,
    pub shptxt: bool,
    pub notepard: bool,
    pub listtext: bool,
    pub ulhead: bool,
    pub pn: bool,
    pub num: bool,
    pub pagechrome: bool,
    pub sliver: bool,
    pub sliver3: bool,
    pub slivervm: bool,
    pub vmdup: bool,
    pub shade: bool,
    pub cellpict: bool,
    pub figstd: bool,
    pub typedtab: bool,
    pub marginnum: bool,
    pub asciirule: bool,
    pub styname: bool,
    pub lnsplitx: bool,
    pub encfix: bool,
    pub pseudofn: bool,
    pub based: bool,
    pub face: bool,
    pub lead: bool,
    pub pagecut: bool,
    pub shprslt: bool,
    pub ignor: bool,
    pub fldbutton: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Dest {
    None,
    Ignorable,
    Skip,
    Pict,
    NestProps,
    ListText,
    FldInst,
    FldRslt,
    Field,
    Footnote,
    Header,
    Footer,
    ShpTxt,
    NonShpPict,
    FontTbl,
    StyleSheet,
    ListTable,
    Other,
    Sp,
    ShpRslt,
}
#[derive(Clone, Copy)]
struct St {
    ul: bool,
    bold: bool,
    italic: bool,
    hidden: bool,
    caps: bool,
    sup: bool,
    fs_set: bool,
    b_set: bool,
    size: f64,
    font: Option<i64>,
    uc: i64,
    dest: Dest,
    pib: bool,
}
impl St {
    fn new() -> St {
        St { ul: false, bold: false, italic: false, hidden: false, caps: false, sup: false, fs_set: false, b_set: false, size: 12.0, font: None, uc: 1, dest: Dest::None, pib: false }
    }
}

struct Para {
    text: String,
    sizes: Vec<((f64, bool), usize)>,
    links: Vec<(String, String)>,
    outline: Option<i64>,
    listtext: Option<String>,
    intbl: bool,
    style: Option<i64>,
    itap: i64,
    ulc: usize,
    tot: usize,
    lb: Vec<[usize; 2]>,
    align: Option<u8>,
    ilvl: i64,
    ls: Option<i64>,
    fi: i64,
    left: i64,
    has_surr: bool,
    itc: usize,
    face: Option<i64>,
    tx: Vec<(f64, char)>,
    tq: Option<char>,
    cut: Option<usize>,
}
impl Para {
    fn new() -> Para {
        Para { text: String::new(), sizes: vec![], links: vec![], outline: None, listtext: None, intbl: false, style: None, itap: 0, ulc: 0, tot: 0, lb: vec![[0, 0]], align: None, ilvl: 0, ls: None, fi: 0, left: 0, has_surr: false, itc: 0, face: None, tx: vec![], tq: None, cut: None }
    }
}
struct Note {
    para: Para,
    done: Vec<Blk>,
    end: bool,
    mark: String,
    gap: Gap,
}
type Gap = Option<(usize, i64)>;
struct Fld {
    inst: String,
    start: usize,
}
#[derive(Clone, Copy, Default)]
struct Bd([u8; 6]);
impl Bd {
    fn get(&self, ix: usize) -> Option<bool> {
        match self.0[ix] {
            0 => None,
            1 => Some(false),
            _ => Some(true),
        }
    }
}
struct RCell {
    kids: Vec<Blk>,
    hm: u8,
    x: Option<i64>,
    shade: Option<String>,
    bd: Bd,
    tb: Bd,
}
#[derive(Default)]
struct Ctx {
    row: Vec<Vec<Blk>>,
    merges: Vec<(u8, i64)>,
    flags: u8,
    table: Vec<Vec<RCell>>,
    kids: Vec<Blk>,
    shades: Vec<Option<String>>,
    cur: Option<String>,
    bds: Vec<Bd>,
    cb: Bd,
    tb: Bd,
    bsel: Option<(bool, usize)>,
    tsn: Option<i64>,
    gap: Gap,
}

pub struct Rd<'a> {
    d: &'a [u8],
    ucs: std::cell::OnceCell<Vec<(usize, i64)>>,
    f: Flags,
    cp_name: String,
    cp_cdc: Cdc,
    cp_explicit: bool,
    fonts: FxMap<i64, Option<(&'static str, Cdc)>>,
    symbol_fonts: Vec<i64>,
    styles: Vec<(i64, Style)>,
    sidx: FxMap<i64, usize>,
    tstyles: FxMap<i64, TsMap>,
    lists: FxMap<i64, Vec<Level>>,
    list_cnt: FxMap<i64, BTreeMap<i64, i64>>,
    ctbl: Option<Vec<Option<String>>>,
    pub blocks: Vec<Blk>,
    chrome: Vec<Blk>,
    pub page: i64,
    fnn: i64,
    en: i64,
    notes: Vec<Blk>,
    endnotes: Vec<Blk>,
    header_cands: Vec<PBlk>,
    npict: i64,
    st: St,
    stack: Vec<St>,
    para: Para,
    ctx: BTreeMap<i64, Ctx>,
    pend: Vec<u8>,
    skip: i64,
    fstack: Vec<Fld>,
    listtext: Option<String>,
    note_stack: Vec<Note>,
    lstack: Vec<i64>,
    scratch: String,
    pub eqs: Vec<String>,
    faces: FxMap<i64, String>,
    deftab: f64,
    gap: Gap,
    npar: i64,
    shape_n: i64,
    shape_from: (i64, Vec<String>),
    shape_at: [Option<i64>; 4],
    nshp: i64,
}

#[derive(Clone, Copy)]
enum Sink {
    Blocks,
    Kids(i64),
    Done,
    Tmp,
}

fn num_fmt(n: i64, f: &str) -> R<String> {
    const HANGUL: &str = "가나다라마바사아자차카타파하";
    const JAMO: &str = "ㄱㄴㄷㄹㅁㅂㅅㅇㅈㅊㅋㅌㅍㅎ";
    const CIRCLED: &str = "①②③④⑤⑥⑦⑧⑨⑩⑪⑫⑬⑭⑮⑯⑰⑱⑲⑳";
    fn roman(mut n: i64) -> R<String> {
        if n > 200000 {
            bail!("rtf: roman range");
        }
        let vals = [(1000, "M"), (900, "CM"), (500, "D"), (400, "CD"), (100, "C"), (90, "XC"), (50, "L"), (40, "XL"), (10, "X"), (9, "IX"), (5, "V"), (4, "IV"), (1, "I")];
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
        let mut s: Vec<char> = vec![];
        while n > 0 {
            n -= 1;
            s.push((65 + (n % 26) as u8) as char);
            n /= 26;
        }
        s.reverse();
        let r: String = s.into_iter().collect();
        if upper {
            r
        } else {
            r.to_lowercase()
        }
    }
    fn cyc(n: i64, a: &str) -> String {
        if n <= 0 {
            return n.to_string();
        }
        let c: Vec<char> = a.chars().collect();
        c[((n - 1) as usize) % c.len()].to_string()
    }
    Ok(match f {
        "DIGIT" => n.to_string(),
        "CIRCLED_DIGIT" => {
            let c: Vec<char> = CIRCLED.chars().collect();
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
        "HANGUL_SYLLABLE" => cyc(n, HANGUL),
        "HANGUL_JAMO" => cyc(n, JAMO),
        _ => n.to_string(),
    })
}

fn sym_map(v: u32) -> &'static str {
    match v {
        0xF0A8 | 0xF06F => "☐",
        0xF071 => "❑",
        0xF0FE => "☑",
        0xF0FD | 0xF078 => "☒",
        0xF0FC => "✓",
        0xF0FB => "✗",
        0xF0A7 => "▪",
        0xF0B7 => "•",
        0xF06E => "■",
        0xF076 => "❖",
        0xF0D8 => "➢",
        0xF0E0 => "→",
        0xF0A1 => "○",
        0xF06C => "●",
        _ => "•",
    }
}
const SURR_BASE: u32 = 0x10F800;

fn fix_surr(raw: &str) -> String {
    let cs: Vec<char> = raw.chars().collect();
    let mut out = String::with_capacity(raw.len());
    let mut i = 0;
    while i < cs.len() {
        let c = cs[i] as u32;
        if c >= SURR_BASE && c < SURR_BASE + 0x800 {
            let u = 0xD800 + (c - SURR_BASE);
            if u < 0xDC00 && i + 1 < cs.len() {
                let c2 = cs[i + 1] as u32;
                if c2 >= SURR_BASE && c2 < SURR_BASE + 0x800 {
                    let l = 0xD800 + (c2 - SURR_BASE);
                    if (0xDC00..0xE000).contains(&l) {
                        let cp = 0x10000 + ((u - 0xD800) << 10) + (l - 0xDC00);
                        out.push(char::from_u32(cp).unwrap());
                        i += 2;
                        continue;
                    }
                }
            }
            out.push('\u{fffd}');
            i += 1;
            continue;
        }
        out.push(cs[i]);
        i += 1;
    }
    out
}

fn upper_ascii_only(s: &str) -> R<String> {
    if s.is_ascii() {
        return Ok(s.to_ascii_uppercase());
    }
    let mut o = String::with_capacity(s.len() + 4);
    for c in s.chars() {
        if c.is_ascii() {
            o.push(c.to_ascii_uppercase());
        } else {
            match crate::unitab2::upper_of(c) {
                Some(u) => o.push_str(u),
                None => o.push(c),
            }
        }
    }
    Ok(o)
}

fn is_ws_b(c: u8) -> bool {
    matches!(c, b' ' | b'\t' | b'\n' | b'\r' | 0x0b | 0x0c)
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum W {
    Other,
    Bkmk,
    NoNestTables,
    Pict,
    PnText,
    Named(Dest),
    Field,
    FldInst,
    FldRslt,
    ListText,
    Footnote,
    FtnAlt,
    HeaderFooter(bool),
    Chftn,
    ShpTxt,
    Par,
    Align(u8),
    Pard,
    Intbl,
    Itap,
    Cell,
    NestCell,
    Row,
    NestRow,
    Trowd,
    Ts,
    BSide(bool, usize),
    Brdr,
    ClCbPat,
    Merge(u8),
    CellX,
    S,
    OutlineLevel,
    Ilvl,
    Ls,
    Li,
    Fi,
    Page,
    Sect,
    Caps,
    Super,
    Up,
    NoSuperSub,
    Plain,
    Ul,
    UlNone,
    B,
    I,
    V,
    Fs,
    F,
    Uc,
    U,
    Special(&'static str),
    AtParserEq,
    ShpInst,
    NestTableProps,
    Tx,
    Tq(char),
    DefTab,
}
fn wid(w: &[u8]) -> W {
    match w {
        b"par" => W::Par,
        b"cell" => W::Cell,
        b"row" => W::Row,
        b"b" => W::B,
        b"i" => W::I,
        b"fs" => W::Fs,
        b"f" => W::F,
        b"s" => W::S,
        b"u" => W::U,
        b"uc" => W::Uc,
        b"pard" => W::Pard,
        b"plain" => W::Plain,
        b"tab" => W::Special("\t"),
        b"line" => W::Special("\n"),
        b"emdash" => W::Special("\u{2014}"),
        b"endash" => W::Special("\u{2013}"),
        b"bullet" => W::Special("\u{2022}"),
        b"lquote" => W::Special("\u{2018}"),
        b"rquote" => W::Special("\u{2019}"),
        b"ldblquote" => W::Special("\u{201c}"),
        b"rdblquote" => W::Special("\u{201d}"),
        b"emspace" | b"enspace" | b"qmspace" => W::Special(" "),
        b"intbl" => W::Intbl,
        b"itap" => W::Itap,
        b"nestcell" => W::NestCell,
        b"nestrow" => W::NestRow,
        b"trowd" => W::Trowd,
        b"cellx" => W::CellX,
        b"ts" => W::Ts,
        b"li" => W::Li,
        b"fi" => W::Fi,
        b"ls" => W::Ls,
        b"ilvl" => W::Ilvl,
        b"outlinelevel" => W::OutlineLevel,
        b"page" => W::Page,
        b"column" => W::Page,
        b"tx" => W::Tx,
        b"tqc" => W::Tq('c'),
        b"tqr" => W::Tq('r'),
        b"tqdec" => W::Tq('d'),
        b"deftab" => W::DefTab,
        b"sect" => W::Sect,
        b"caps" => W::Caps,
        b"super" => W::Super,
        b"up" => W::Up,
        b"nosupersub" | b"sub" | b"dn" => W::NoSuperSub,
        b"ul" | b"uld" | b"uldb" | b"ulw" | b"ulth" => W::Ul,
        b"ulnone" | b"ulc" => W::UlNone,
        b"v" | b"deleted" => W::V,
        b"qc" => W::Align(b'c'),
        b"ql" => W::Align(b'l'),
        b"qr" => W::Align(b'r'),
        b"qj" => W::Align(b'j'),
        b"clmgf" => W::Merge(1),
        b"clmrg" => W::Merge(2),
        b"clvmgf" => W::Merge(4),
        b"clvmrg" => W::Merge(8),
        b"clcbpat" => W::ClCbPat,
        b"clbrdrl" => W::BSide(false, 2),
        b"clbrdrr" => W::BSide(false, 3),
        b"clbrdrt" => W::BSide(false, 0),
        b"clbrdrb" => W::BSide(false, 1),
        b"trbrdrl" => W::BSide(true, 2),
        b"trbrdrr" => W::BSide(true, 3),
        b"trbrdrt" => W::BSide(true, 0),
        b"trbrdrb" => W::BSide(true, 1),
        b"trbrdrh" => W::BSide(true, 4),
        b"trbrdrv" => W::BSide(true, 5),
        b"bkmkstart" | b"bkmkend" => W::Bkmk,
        b"nonesttables" => W::NoNestTables,
        b"pict" => W::Pict,
        b"pntext" => W::PnText,
        b"fonttbl" => W::Named(Dest::FontTbl),
        b"stylesheet" => W::Named(Dest::StyleSheet),
        b"listtable" => W::Named(Dest::ListTable),
        b"nonshppict" => W::Named(Dest::NonShpPict),
        b"colortbl" | b"info" | b"listoverridetable" | b"object" | b"themedata" | b"latentstyles" | b"datastore" | b"xmlnstbl" | b"rsidtbl" | b"generator" | b"revtbl" | b"pnseclvl" | b"annotation" | b"ftnsep" | b"ftnsepc" | b"aftnsep" | b"aftnsepc" | b"pntxta" | b"pntxtb" => W::Named(Dest::Other),
        b"sp" | b"sn" | b"sv" => W::Named(Dest::Sp),
        b"shprslt" => W::Named(Dest::ShpRslt),
        b"field" => W::Field,
        b"fldinst" => W::FldInst,
        b"fldrslt" => W::FldRslt,
        b"listtext" => W::ListText,
        b"footnote" => W::Footnote,
        b"ftnalt" => W::FtnAlt,
        b"header" | b"headerl" | b"headerr" | b"headerf" => W::HeaderFooter(true),
        b"footer" | b"footerl" | b"footerr" | b"footerf" => W::HeaderFooter(false),
        b"chftn" => W::Chftn,
        b"shptxt" => W::ShpTxt,
        b"atparsereq" => W::AtParserEq,
        b"shpinst" => W::ShpInst,
        b"nesttableprops" => W::NestTableProps,
        _ => {
            if w.starts_with(b"brdr") {
                W::Brdr
            } else {
                W::Other
            }
        }
    }
}

impl<'a> Rd<'a> {
    pub fn new(d: &'a [u8], f: Flags, tb: prep::Tables, tstyles: FxMap<i64, TsMap>, lists: FxMap<i64, Vec<Level>>, rtfstyname2: bool) -> Rd<'a> {
        let _ = rtfstyname2;
        let cp_cdc = codec::lookup(&tb.cp_name);
        let deftab = 36.0;
        let mut fonts: FxMap<i64, Option<(&'static str, Cdc)>> = FxMap::default();
        for (k, v) in tb.fonts {
            fonts.insert(k, v.map(|n| (n, codec::lookup(n))));
        }
        Rd {
            d,
            ucs: std::cell::OnceCell::new(),
            f,
            cp_name: tb.cp_name,
            cp_cdc,
            cp_explicit: tb.cp_explicit,
            fonts,
            symbol_fonts: tb.symbol_fonts,
            styles: tb.styles,
            sidx: tb.sidx,
            tstyles,
            lists,
            list_cnt: FxMap::default(),
            ctbl: None,
            blocks: vec![],
            chrome: vec![],
            page: 1,
            fnn: 0,
            en: 0,
            notes: vec![],
            endnotes: vec![],
            header_cands: vec![],
            npict: 0,
            st: St::new(),
            stack: vec![],
            para: Para::new(),
            ctx: BTreeMap::new(),
            pend: vec![],
            skip: 0,
            fstack: vec![],
            listtext: None,
            note_stack: vec![],
            lstack: vec![],
            scratch: String::new(),
            eqs: vec![],
            faces: tb.faces,
            deftab,
            gap: None,
            npar: 0,
            shape_n: 0,
            shape_from: (0, vec![]),
            shape_at: [None; 4],
            nshp: 0,
        }
    }
    fn style_of(&self, id: Option<i64>) -> Option<&Style> {
        id.and_then(|i| self.sidx.get(&i)).map(|&ix| &self.styles[ix].1)
    }
    fn cx(&mut self, d: i64) -> &mut Ctx {
        self.ctx.entry(d).or_default()
    }
    fn pdepth(&self) -> i64 {
        if self.para.itap != 0 {
            self.para.itap
        } else if self.para.intbl {
            1
        } else {
            0
        }
    }
    fn tdepth(&self) -> i64 {
        if self.st.dest == Dest::NestProps {
            self.para.itap.max(2)
        } else {
            1
        }
    }
    fn accepts(dest: Dest) -> bool {
        matches!(dest, Dest::None | Dest::FldRslt | Dest::Footnote | Dest::Header | Dest::Footer | Dest::ShpTxt | Dest::ListText | Dest::FldInst)
    }
    fn flush_bytes(&mut self) -> R<()> {
        if !self.pend.is_empty() {
            let b = std::mem::take(&mut self.pend);
            self.add_bytes(&b)?;
            self.pend = b;
            self.pend.clear();
        }
        Ok(())
    }
    fn add_bytes(&mut self, b: &[u8]) -> R<()> {
        if b.is_empty() || self.st.hidden || !Self::accepts(self.st.dest) {
            return Ok(());
        }
        let mut s = std::mem::take(&mut self.scratch);
        s.clear();
        if let Some(f) = self.st.font {
            if self.symbol_fonts.contains(&f) {
                for &x in b {
                    if x > 0x20 {
                        s.push_str(sym_map(0xF000 | x as u32));
                    } else {
                        s.push(x as char);
                    }
                }
                let r = self.add(&s);
                self.scratch = s;
                return r;
            }
        }
        let mut cdc = self.cp_cdc;
        let mut name: &str = &self.cp_name;
        if let Some(f) = self.st.font {
            if let Some(Some((n, c))) = self.fonts.get(&f) {
                cdc = *c;
                name = n;
            }
        }
        if name == "cp1252" && self.cp_name != "cp1252" && self.cp_explicit && self.f.encfix {
            cdc = self.cp_cdc;
        }
        if codec::decode(cdc, b, &mut s).is_err() {
            s.clear();
            codec::decode_cp1252_replace(b, &mut s);
        }
        let r = self.add(&s);
        self.scratch = s;
        r
    }
    fn target(&mut self) -> &mut Para {
        match self.note_stack.last_mut() {
            Some(n) => &mut n.para,
            None => &mut self.para,
        }
    }
    fn add(&mut self, s0: &str) -> R<()> {
        if s0.is_empty() || self.st.hidden {
            return Ok(());
        }
        match self.st.dest {
            Dest::ListText => {
                self.listtext.get_or_insert_with(String::new).push_str(s0);
                return Ok(());
            }
            Dest::FldInst => {
                if let Some(f) = self.fstack.last_mut() {
                    f.inst.push_str(s0);
                }
                return Ok(());
            }
            d if d != Dest::None && !matches!(d, Dest::FldRslt | Dest::Footnote | Dest::Header | Dest::Footer | Dest::ShpTxt) => return Ok(()),
            _ => {}
        }
        let mut owned: Option<String> = None;
        if !s0.is_ascii() && s0.chars().any(|c| c as u32 >= SURR_BASE) {
            bail!("rtf: sentinel char");
        }
        if self.st.caps {
            owned = Some(upper_ascii_only(s0)?);
        }
        if self.st.sup && self.f.pseudofn && digits13(owned.as_deref().unwrap_or(s0)) {
            let t = owned.as_deref().unwrap_or(s0);
            let core = strip(t);
            let lead = &t[..t.len() - t.trim_start_matches(is_space).len()];
            let trail = &t[t.trim_end_matches(is_space).len()..];
            owned = Some(format!("{}\u{fff9}{}\u{fffb}{}", lead, core, trail));
        }
        let s: &str = owned.as_deref().unwrap_or(s0);
        let (ul, size, bold, italic, font) = (self.st.ul, self.st.size, self.st.bold, self.st.italic, self.st.font);
        let n = nws(s);
        let t = self.target();
        t.text.push_str(s);
        if ul && n > 0 {
            t.ulc += n;
        }
        if n > 0 {
            t.tot += n;
            if italic {
                t.itc += n;
            }
            t.face = font;
        }
        let k = (size, bold);
        match t.sizes.iter_mut().find(|e| e.0 .0.to_bits() == k.0.to_bits() && e.0 .1 == k.1) {
            Some(e) => e.1 += n,
            None => t.sizes.push((k, n)),
        }
        if s == "\n" {
            t.lb.push([0, 0]);
        } else {
            let l = t.lb.last_mut().unwrap();
            l[if bold { 0 } else { 1 }] += n;
        }
        Ok(())
    }
    fn end_main(&mut self, to: Sink) -> R<()> {
        let mut p = std::mem::replace(&mut self.para, Para::new());
        let r = self.end_para(&mut p, to);
        self.para = p;
        let out = r?;
        self.sink(to, out);
        Ok(())
    }
    fn sink(&mut self, to: Sink, v: Vec<Blk>) {
        if v.is_empty() {
            return;
        }
        match to {
            Sink::Blocks => self.blocks.extend(v),
            Sink::Kids(d) => self.cx(d).kids.extend(v),
            Sink::Done => {
                if let Some(n) = self.note_stack.last_mut() {
                    n.done.extend(v);
                }
            }
            Sink::Tmp => {}
        }
    }
    fn end_note_para(&mut self) -> R<()> {
        let mut p = std::mem::replace(&mut self.note_stack.last_mut().unwrap().para, Para::new());
        let r = self.end_para(&mut p, Sink::Done);
        let n = self.note_stack.last_mut().unwrap();
        n.para = p;
        n.done.extend(r?);
        Ok(())
    }
    fn typed_marker_tab(&self, raw: &str, p: &Para) -> R<Option<String>> {
        const PAT: &str = "^[ \u{a0}]*((?:[•·▪◦○●■□–\\-—*➢➤✓✔►‣⁃◆◇➔→]|\\(?\\d{1,3}(?:\\.\\d{1,3})*[.)]?|\\(?[A-Za-z][.)]|\\([ivxIVX]{1,5}\\)|[ivxIVX]{1,5}[.)]))\\t+([^\\t].*)$";
        let ch: Vec<char> = raw.chars().collect();
        let caps = match rxu::exec(PAT, 16, &ch, 0, Mode::Match)? {
            Some(c) => c,
            None => return Ok(None),
        };
        let mut mk = rxu::group(&ch, &caps, 1).unwrap();
        let rest = rxu::group(&ch, &caps, 2).unwrap();
        let rs = strip_set(&rest, &['\t', ' ']);
        if rs.contains('\t') || strip(&rest).is_empty() {
            return Ok(None);
        }
        let r0 = strip(&rest).chars().next().unwrap();
        if !(py_isalpha(r0) || "(“\"'‘[«".contains(r0)) {
            return Ok(None);
        }
        if digits13(&mk) {
            if !(p.fi < 0 && p.left > 0) {
                return Ok(None);
            }
            mk.push('.');
        } else {
            let mc: Vec<char> = mk.chars().collect();
            let single_alpha = mc.len() == 1 && mc[0].is_ascii_alphabetic();
            let (mut a, mut b) = (0usize, mc.len());
            if b > 0 && mc[a] == '(' {
                a += 1;
            }
            if b > a && mc[b - 1] == ')' {
                b -= 1;
            }
            let core = &mc[a..b];
            let roman = !core.is_empty() && core.len() <= 5 && core.iter().all(|c| matches!(c, 'i' | 'v' | 'x' | 'I' | 'V' | 'X'));
            let has_punct = mk.contains('.') || mk.contains(')');
            if single_alpha || (roman && !has_punct) {
                return Ok(None);
            }
        }
        Ok(Some(format!("{} {}", mk, strip(&rest))))
    }
    fn strip_margin_nums(&self, raw: String) -> R<String> {
        if raw.matches('\n').count() < 3 {
            return Ok(raw);
        }
        if has_exotic(&raw) {
            bail!("rtf: unicode digit");
        }
        let lines: Vec<&str> = raw.split('\n').collect();
        let ms: Vec<Option<(i64, Option<i64>, usize)>> = lines.iter().map(|l| margnum(l)).collect();
        let nz: Vec<usize> = (0..lines.len()).filter(|&i| !strip(lines[i]).is_empty()).collect();
        let idx: Vec<usize> = nz.iter().copied().filter(|&i| ms[i].is_some()).collect();
        if idx.len() < 4 || (idx.len() as f64) < 0.75 * nz.len() as f64 {
            return Ok(raw);
        }
        let keys: Vec<(i64, Option<i64>)> = idx.iter().map(|&i| (ms[i].unwrap().0, ms[i].unwrap().1)).collect();
        let dec = keys.iter().filter(|k| k.1.is_some()).count();
        if dec > 0 && dec != keys.len() {
            return Ok(raw);
        }
        if dec == 0 && keys.len() < 10 {
            return Ok(raw);
        }
        let mut ok = 0usize;
        for w in keys.windows(2) {
            let ((a1, b1), (a2, b2)) = (w[0], w[1]);
            let good = match b1 {
                None => a2 == a1 + 1,
                Some(b1) => (a2 == a1 && b2.map_or(false, |b2| b2 == b1 + 1)) || (a2 == a1 + 1 && b2.map_or(false, |b2| b2 <= 1)),
            };
            if good {
                ok += 1;
            }
        }
        if (ok as f64) < 0.8 * (keys.len() as f64 - 1.0) {
            return Ok(raw);
        }
        let bodies: Vec<&str> = idx.iter().map(|&i| strip(&lines[i][ms[i].unwrap().2..])).collect();
        let mut wraps = 0usize;
        for w in bodies.windows(2) {
            let (x, y) = (w[0], w[1]);
            if !x.is_empty() && !y.is_empty() {
                let xl = x.chars().last().unwrap();
                let y0 = y.chars().next().unwrap();
                if !".:;?!)\"”’".contains(xl) && py_islower(y0) {
                    wraps += 1;
                }
            }
        }
        if wraps < 2 || (wraps as f64) < 0.2 * (bodies.len() as f64 - 1.0) {
            return Ok(raw);
        }
        let mut out: Vec<&str> = Vec::with_capacity(lines.len());
        for (i, l) in lines.iter().enumerate() {
            out.push(match ms[i] {
                Some(m) => &l[m.2..],
                None => l,
            });
        }
        Ok(out.join("\n"))
    }

    fn clear_para(p: &mut Para) {
        p.text.clear();
        p.sizes.clear();
        p.links.clear();
        p.ulc = 0;
        p.itc = 0;
        p.tot = 0;
        p.lb = vec![[0, 0]];
        p.outline = None;
        p.listtext = None;
        p.ilvl = 0;
        p.ls = None;
    }
    fn based_outline(&self, id: Option<i64>) -> Option<i64> {
        let mut seen = 0;
        let mut cur = self.style_of(self.style_of(id)?.based);
        while let Some(s) = cur {
            if seen >= 8 {
                break;
            }
            if let Some(o) = s.outline.filter(|o| *o != 0) {
                return Some(o);
            }
            if let Some(v) = rx12(&s.name) {
                return Some(v);
            }
            cur = self.style_of(s.based);
            seen += 1;
        }
        None
    }
    fn end_para(&mut self, p: &mut Para, to: Sink) -> R<Vec<Blk>> {
        let mut raw = std::mem::take(&mut p.text);
        let raw_nonblank = !strip(&raw).is_empty();
        if p.has_surr {
            raw = fix_surr(&raw);
            p.has_surr = false;
        }
        let has_tab = raw.contains('\t');
        if has_tab && self.f.marginnum {
            raw = self.strip_margin_nums(raw)?;
        }
        let lt = p.listtext.take();
        if (lt.is_none() || p.ls.map_or(false, |x| x != 0)) && raw_nonblank {
            self.lstack.clear();
        }
        let ls_truthy = p.ls.map_or(false, |x| x != 0);
        if lt.is_none() && !ls_truthy && self.f.typedtab && has_tab {
            if let Some(r) = self.typed_marker_tab(&raw, p)? {
                raw = r;
            }
        }
        let mut txt = crate::docx::clean(&raw);
        if !strip(&txt).is_empty() && self.f.asciirule && lt.is_none() && !ls_truthy && p.outline.map_or(true, |o| o == 0) && ascii_rule(&txt) {
            txt.clear();
        }
        if let Some(ci) = p.cut.take() {
            let nonblank = !strip(&txt).is_empty();
            let last = matches!(to, Sink::Blocks) && ci + 1 == self.blocks.len();
            if !nonblank || (last && txt.chars().next().map_or(false, py_islower)) {
                if nonblank {
                    match self.blocks.get_mut(ci) {
                        Some(Blk::P(c)) => {
                            c.text.push(' ');
                            c.text.push_str(strip(&txt));
                            let mut l: Vec<(String, String)> = c.links.as_ref().map_or_else(Vec::new, |x| (**x).clone());
                            l.extend(p.links.iter().cloned());
                            c.links = if l.is_empty() { None } else { Some(Rc::new(l)) };
                        }
                        _ => bail!("rtf: cut into a non-paragraph"),
                    }
                }
                Self::clear_para(p);
                return Ok(vec![]);
            }
        }
        let mut face: Option<(bool, bool, bool)> = None;
        if p.tot > 0 && self.f.face {
            face = Some((p.itc as f64 >= 0.9 * p.tot as f64, p.ulc as f64 >= 0.9 * p.tot as f64 && p.links.is_empty(), false));
        }
        let mut sizes = std::mem::take(&mut p.sizes);
        let mut lb = std::mem::take(&mut p.lb);
        if self.f.ulhead && p.tot > 0 && p.ulc == p.tot && p.links.is_empty() && !sizes.is_empty() && !sizes.iter().any(|k| k.0 .1) && crate::util::split_ws_count(&txt) <= 12 && !{
            let t = crate::util::rstrip(&txt);
            t.ends_with('.') || t.ends_with(',') || t.ends_with(';')
        } {
            for k in sizes.iter_mut() {
                k.0 .1 = true;
            }
            let s: usize = lb.iter().map(|x| x[0] + x[1]).sum();
            lb = vec![[s, 0]];
            if let Some(f) = face.as_mut() {
                f.2 = true;
            }
        }
        let mut out: Vec<Blk> = vec![];
        if !strip(&txt).is_empty() {
            let sz = {
                let mut best: Option<((f64, bool), usize)> = None;
                for e in &sizes {
                    if best.map_or(true, |b| e.1 > b.1) {
                        best = Some(*e);
                    }
                }
                best.map(|b| b.0).unwrap_or((12.0, false))
            };
            let sty = self.style_of(p.style);
            let al = p.align.or(sty.and_then(|s| s.align)).unwrap_or(b'l');
            let align: &'static str = match al {
                b'c' => "CENTER",
                b'j' => "JUSTIFY",
                b'r' => "RIGHT",
                _ => "LEFT",
            };
            let mut style_name = None;
            if self.f.styname {
                if let Some(s) = sty {
                    if !s.name.is_empty() {
                        style_name = Some(s.name.clone());
                    }
                }
            }
            let pinfo = Rc::new(PInfo { left: p.left, align, style_name });
            let links = if p.links.is_empty() { None } else { Some(Rc::new(std::mem::take(&mut p.links))) };
            let mut b = PBlk { text: txt.clone(), role: "paragraph", style: Some(sz), page: self.page, full: true, links, pinfo: Some(pinfo), cols: None, is_title: false, outline: None, list: None, nkey: None, outline_last: false, face, ..Default::default() };
            let lead = raw.chars().take_while(|&c| c == ' ' || c == '\u{a0}').count() as i64;
            if lead != 0 && lt.is_none() && !ls_truthy && self.f.lead {
                if let Some(pi) = b.pinfo.as_mut().and_then(Rc::get_mut) {
                    pi.left += 110 * lead;
                }
            }
            if has_tab && raw.trim_end_matches(['\t', ' ']).contains('\t') && lt.is_none() && !ls_truthy && strip_set(&raw, &['\t', ' ']).contains('\t') {
                let r = strip(&raw);
                let mut cols = vec![];
                let mut cur = String::new();
                let mut in_tab = false;
                for ch in r.chars() {
                    if ch == '\t' {
                        if !in_tab {
                            cols.push(crate::docx::clean(&cur));
                            cur.clear();
                            in_tab = true;
                        }
                    } else {
                        in_tab = false;
                        cur.push(ch);
                    }
                }
                cols.push(crate::docx::clean(&cur));
                b.cols = Some(cols);
            }
            if has_tab && raw.trim_end_matches(['\t', ' ']).contains('\t') && lt.is_none() && !ls_truthy {
                let (l, f) = (p.left as f64 / 20.0, p.fi as f64 / 20.0);
                let fname = p.face.and_then(|i| self.faces.get(&i)).cloned().unwrap_or_default();
                b.tabs = Some(Rc::new(super::model::stated(&raw, &p.tx, self.deftab, l + f, if f < 0.0 { Some(l) } else { None }, fname)));
            }
            let sty_name: Option<String> = sty.map(|s| s.name.clone());
            let sty_outline = sty.and_then(|s| s.outline);
            let mut ol = p.outline.filter(|o| *o != 0).or(sty_outline.filter(|o| *o != 0));
            if ol.is_none() {
                if let Some(nm) = &sty_name {
                    let mut m = rx12(nm);
                    if m.is_none() && self.f.styname2 && nm.contains(',') {
                        for al in nm.split(',') {
                            m = rx13(al);
                            if m.is_some() {
                                break;
                            }
                        }
                    }
                    if let Some(v) = m {
                        ol = Some(v);
                    } else if let Some(v) = if self.f.based { self.based_outline(p.style) } else { None } {
                        ol = Some(v);
                    } else if rx14(nm) {
                        ol = Some(1);
                        b.is_title = true;
                    }
                }
            }
            let ol_t = ol.filter(|o| *o != 0);
            if let Some(o) = ol_t {
                b.outline = Some(o.min(6));
                if !b.is_title {
                    b.authlv = b.outline;
                }
                if let Some(l) = &lt {
                    if self.f.num {
                        let mk = strip(l);
                        if rx15(mk) && rx16(mk) {
                            b.text = format!("{} {}", mk, txt);
                        }
                    }
                }
            } else if lt.is_none() && ls_truthy && self.lists.get(&p.ls.unwrap()).map_or(false, |l| !l.is_empty()) {
                let ls = p.ls.unwrap();
                let nlev = self.lists[&ls].len() as i64;
                let lv0 = p.ilvl.min(nlev - 1);
                let lvi = if lv0 < 0 {
                    if lv0 + nlev < 0 {
                        bail!("rtf: list index");
                    }
                    lv0 + nlev
                } else {
                    lv0
                };
                let (nfc, start, tpl) = self.lists[&ls][lvi as usize].clone();
                let lv = lv0;
                if nfc == 23 || (nfc == 255 && !strip(&tpl).is_empty()) {
                    let m = strip(&tpl);
                    b.list = Some(Rc::new(ListInfo { level: lv, ordered: false, marker: if m.is_empty() { "•".to_string() } else { m.to_string() } }));
                } else if nfc != 255 {
                    if has_exotic(&tpl) {
                        bail!("rtf: unicode digit");
                    }
                    let cnt = self.list_cnt.entry(ls).or_default();
                    let cur = *cnt.get(&lv).unwrap_or(&(start - 1)) + 1;
                    cnt.insert(lv, cur);
                    let ks: Vec<i64> = cnt.keys().copied().filter(|k| *k > lv).collect();
                    for k in ks {
                        cnt.remove(&k);
                    }
                    let f = match nfc {
                        0 => "DIGIT",
                        1 => "ROMAN_CAPITAL",
                        2 => "ROMAN_SMALL",
                        3 => "LATIN_CAPITAL",
                        4 => "LATIN_SMALL",
                        24 => "HANGUL_SYLLABLE",
                        25 => "HANGUL_JAMO",
                        18 => "CIRCLED_DIGIT",
                        _ => "DIGIT",
                    };
                    let tc: Vec<char> = tpl.chars().collect();
                    let mut mk = String::new();
                    let mut i = 0;
                    while i < tc.len() {
                        if tc[i] == '%' && i + 1 < tc.len() && tc[i + 1].is_ascii_digit() {
                            let g = tc[i + 1].to_digit(10).unwrap() as i64;
                            mk.push_str(&num_fmt(*cnt.get(&(g - 1)).unwrap_or(&1), f)?);
                            i += 2;
                        } else {
                            mk.push(tc[i]);
                            i += 1;
                        }
                    }
                    if mk.is_empty() {
                        mk = format!("{}.", cur);
                    }
                    let mks = strip(&mk).to_string();
                    b.text = format!("{} {}", mks, txt);
                    b.list = Some(Rc::new(ListInfo { level: lv, ordered: true, marker: mks }));
                }
            } else if let Some(l) = &lt {
                let mk = strip(l).to_string();
                if ls_truthy && self.f.pn {
                    if let Some(v) = rx18(&mk)? {
                        self.list_cnt.entry(p.ls.unwrap()).or_default().insert(p.ilvl, v);
                    }
                }
                let mut ordered = rx19(&mk) && !rx20(&mk);
                if !ordered && self.f.num && rx21(&mk) {
                    ordered = true;
                }
                let mut lvl = p.ilvl;
                if !ls_truthy && self.f.pn {
                    let lf = p.left;
                    while let Some(&t) = self.lstack.last() {
                        if t > lf + 100 {
                            self.lstack.pop();
                        } else {
                            break;
                        }
                    }
                    if self.lstack.is_empty() || lf > *self.lstack.last().unwrap() + 100 {
                        self.lstack.push(lf);
                    }
                    lvl = self.lstack.len() as i64 - 1;
                }
                b.list = Some(Rc::new(ListInfo { level: lvl, ordered, marker: if mk.is_empty() { "•".to_string() } else { mk.clone() } }));
                if ordered {
                    b.text = format!("{} {}", mk, txt);
                }
            }
            if ls_truthy && self.f.num {
                b.nkey = Some((p.ls.unwrap(), p.ilvl));
            }
            let mut pcs: Option<Vec<Blk>> = None;
            if self.f.lnsplitx && b.outline.map_or(true, |o| o == 0) && b.list.is_none() && b.cols.is_none() && lt.is_none() && strip(&raw).contains('\n') {
                let rl: Vec<&str> = raw.split('\n').collect();
                if rl.len() == lb.len() {
                    let n_ = rl.len();
                    let mut cand: Vec<usize> = vec![];
                    for k in 0..n_ {
                        let t_ = strip(rl[k]);
                        let lbk = lb[k];
                        let tl = clen(t_);
                        if !(lbk[0] > 0 && lbk[1] == 0 && (2..=80).contains(&tl) && crate::util::split_ws_count(t_) <= 12 && !t_.ends_with(['.', ',', ';', ':']) && !t_.chars().next().map_or(false, py_islower)) {
                            continue;
                        }
                        if k == 0 || !strip(rl[k - 1]).is_empty() || !rl[..k].iter().any(|x| !strip(x).is_empty()) {
                            continue;
                        }
                        if k + 1 < n_ && !strip(rl[k + 1]).is_empty() && lb[k + 1][0] > 0 {
                            continue;
                        }
                        cand.push(k);
                    }
                    if !cand.is_empty() {
                        let mut v: Vec<Blk> = vec![];
                        let mut a = 0usize;
                        let mut ks = cand.clone();
                        ks.push(n_);
                        for k in ks {
                            if k > a {
                                let joined: Vec<&str> = rl[a..k].iter().map(|x| strip(x)).collect();
                                let bd = strip(&joined.join("\n")).to_string();
                                if !bd.is_empty() {
                                    let mut pb = b.clone();
                                    pb.text = crate::docx::clean(&bd);
                                    pb.style = Some((sz.0, false));
                                    v.push(Blk::P(pb));
                                }
                            }
                            if k < n_ {
                                let mut pb = b.clone();
                                pb.text = crate::docx::clean(strip(rl[k]));
                                pb.style = Some((sz.0, true));
                                v.push(Blk::P(pb));
                            }
                            a = k + 1;
                        }
                        pcs = Some(v);
                    }
                }
            }
            let (len, st) = self.sink_gap(to);
            let n = match st {
                Some((at, n)) if at == len => n,
                _ => 0,
            };
            match pcs {
                Some(mut v) if !v.is_empty() => {
                    if let Some(Blk::P(x)) = v.first_mut() {
                        x.gap = Some(n);
                    }
                    out.extend(v)
                }
                _ => {
                    b.gap = Some(n);
                    out.push(Blk::P(b))
                }
            }
        } else {
            let (len, st) = self.sink_gap(to);
            let next = match st {
                Some((at, n)) if at == len => n + 1,
                _ => 1,
            };
            let v = Some((len, next));
            match to {
                Sink::Blocks => self.gap = v,
                Sink::Kids(d) => self.cx(d).gap = v,
                Sink::Done => {
                    if let Some(n) = self.note_stack.last_mut() {
                        n.gap = v;
                    }
                }
                Sink::Tmp => {}
            }
        }
        Self::clear_para(p);
        Ok(out)
    }

    fn sink_gap(&mut self, to: Sink) -> (usize, Gap) {
        match to {
            Sink::Blocks => (self.blocks.len(), self.gap),
            Sink::Kids(d) => {
                let c = self.cx(d);
                (c.kids.len(), c.gap)
            }
            Sink::Done => self.note_stack.last().map_or((0, None), |n| (n.done.len(), n.gap)),
            Sink::Tmp => (0, None),
        }
    }
    fn flush_nested(&mut self, d: i64) -> R<()> {
        let ks: Vec<i64> = self.ctx.keys().copied().filter(|k| *k > d).rev().collect();
        for k in ks {
            let tbl = std::mem::take(&mut self.ctx.get_mut(&k).unwrap().table);
            if !tbl.is_empty() {
                if let Some(blk) = self.build_table(tbl)? {
                    self.cx(k - 1).kids.push(blk);
                }
            }
        }
        Ok(())
    }
    fn cell_end(&mut self, d: i64) -> R<()> {
        self.flush_nested(d)?;
        self.cx(d);
        self.end_main(Sink::Kids(d))?;
        let c = self.cx(d);
        let kids = std::mem::take(&mut c.kids);
        c.row.push(kids);
        Ok(())
    }
    fn row_end(&mut self, d: i64) {
        let rtfbv = self.f.bv;
        let _ = rtfbv;
        let c = self.ctx.entry(d).or_default();
        let tsn = c.tsn;
        let mut tbm: Bd = Bd::default();
        if let Some(t) = tsn.and_then(|t| self.tstyles.get(&t)) {
            tbm = Bd(*t);
        }
        let c = self.ctx.get_mut(&d).unwrap();
        for ix in 0..6 {
            if c.tb.0[ix] != 0 {
                tbm.0[ix] = c.tb.0[ix];
            }
        }
        let row = std::mem::take(&mut c.row);
        let mut cells: Vec<RCell> = Vec::with_capacity(row.len());
        for (i, kids) in row.into_iter().enumerate() {
            let (m, x) = if i < c.merges.len() { (c.merges[i].0, Some(c.merges[i].1)) } else { (0, None) };
            cells.push(RCell { kids, hm: m, x, shade: c.shades.get(i).cloned().flatten(), bd: c.bds.get(i).copied().unwrap_or_default(), tb: tbm });
        }
        if !cells.is_empty() {
            c.table.push(cells);
        }
    }
    fn close_table(&mut self) -> R<()> {
        self.flush_nested(1)?;
        let tbl = std::mem::take(&mut self.cx(1).table);
        if tbl.is_empty() {
            return Ok(());
        }
        for g in split_grids(tbl) {
            if let Some(blk) = self.build_table(g)? {
                self.blocks.push(blk);
            }
        }
        Ok(())
    }
    fn build_table(&mut self, mut table: Vec<Vec<RCell>>) -> R<Option<Blk>> {
        if table.is_empty() {
            return Ok(None);
        }
        let mut xs: Vec<i64> = table.iter().flat_map(|r| r.iter().filter_map(|c| c.x)).collect();
        xs.sort_unstable();
        xs.dedup();
        if xs.iter().any(|x| x.abs() > (1i64 << 50)) {
            bail!("rtf: cellx range");
        }
        if xs.len() > 2 {
            let tol = (if self.f.sliver3 { 0.03 } else { 0.015 }) * ((xs[xs.len() - 1] - 0.min(xs[0])) as f64);
            let mut rep: FxMap<i64, i64> = FxMap::default();
            let mut groups: Vec<Vec<i64>> = vec![vec![xs[0]]];
            for &x in &xs[1..] {
                if (x - *groups.last().unwrap().last().unwrap()) as f64 <= tol {
                    groups.last_mut().unwrap().push(x);
                } else {
                    groups.push(vec![x]);
                }
            }
            for g in &groups {
                for &x in g {
                    rep.insert(x, *g.last().unwrap());
                }
            }
            for row in table.iter_mut() {
                for c in row.iter_mut() {
                    if let Some(x) = c.x {
                        c.x = Some(rep[&x]);
                    }
                }
            }
            let mut v: Vec<i64> = rep.values().copied().collect();
            v.sort_unstable();
            v.dedup();
            xs = v;
        }
        let bvon = self.f.bv;
        let nrows = table.len();
        let mut grid: Vec<Vec<Cell>> = vec![];
        let mut open_v: FxMap<i64, (usize, usize)> = FxMap::default();
        let mut v0: FxMap<(usize, usize), Vec<String>> = FxMap::default();
        let mut tbl = table;
        for r in 0..nrows {
            let cells = std::mem::take(&mut tbl[r]);
            let ncl = cells.len();
            let mut bvs: Vec<[bool; 4]> = Vec::with_capacity(ncl);
            if bvon {
                for (k, cell) in cells.iter().enumerate() {
                    let (cb, tb) = (&cell.bd, &cell.tb);
                    let pick = |side_c: usize, tb_key_first: usize, tb_key_other: usize, first: bool| -> bool {
                        match cb.get(side_c) {
                            Some(v) => v,
                            None => tb.get(if first { tb_key_first } else { tb_key_other }).unwrap_or(false),
                        }
                    };
                    let lft = pick(2, 2, 5, k == 0);
                    let rgt = pick(3, 3, 5, k == ncl - 1);
                    let top = pick(0, 0, 4, r == 0);
                    let bot = pick(1, 1, 4, r == nrows - 1);
                    bvs.push([lft, rgt, top, bot]);
                }
            }
            let mut out_row: Vec<Cell> = vec![];
            let mut c: i64 = 0;
            let mut prev: Option<usize> = None;
            let mut vprev: Option<(usize, usize)> = None;
            let mut left: Option<i64> = None;
            for (ci, cell) in cells.into_iter().enumerate() {
                let m = cell.hm;
                let mut span: i64 = 1;
                let mut kids = cell.kids;
                if self.f.slivervm && prev.is_none() && vprev.is_some() && self.f.sliver && cell.x.is_some() && !xs.is_empty() && left.is_some() && cell.x.unwrap() <= left.unwrap() && m & 8 == 0 && m & 2 == 0 {
                    let (vr, vi) = vprev.unwrap();
                    if vr == r {
                        out_row[vi].kids.append(&mut kids);
                    } else {
                        grid[vr][vi].kids.append(&mut kids);
                    }
                    continue;
                }
                if self.f.sliver && cell.x.is_some() && !xs.is_empty() && left.is_some() && cell.x.unwrap() <= left.unwrap() && prev.is_some() && m & 8 == 0 {
                    out_row[prev.unwrap()].kids.append(&mut kids);
                    continue;
                }
                if let (Some(cx), false) = (cell.x, xs.is_empty()) {
                    let lo = left.unwrap_or(i64::MIN);
                    span = xs.iter().filter(|&&x| lo < x && x <= cx).count() as i64;
                    if span < 1 {
                        span = 1;
                    }
                    left = Some(cx);
                }
                if m & 2 != 0 && prev.is_some() {
                    let pi = prev.unwrap();
                    out_row[pi].cs += 1;
                    if bvon {
                        if let (Some(pb), Some(cb)) = (out_row[pi].bv, bvs.get(ci).copied()) {
                            out_row[pi].bv = Some([pb[0], cb[1], pb[2], pb[3]]);
                        }
                    }
                    out_row[pi].kids.append(&mut kids);
                    c += 1;
                    continue;
                }
                if m & 8 != 0 && open_v.contains_key(&c) {
                    let (orow, oi) = open_v[&c];
                    {
                        let ov: &mut Cell = if orow == r { &mut out_row[oi] } else { &mut grid[orow][oi] };
                        ov.rs += 1;
                        if bvon {
                            if let (Some(ob), Some(cb)) = (ov.bv, bvs.get(ci).copied()) {
                                ov.bv = Some([ob[0], ob[1], ob[2], cb[3]]);
                            }
                        }
                        if self.f.vmdup {
                            let seen = v0.entry((orow, oi)).or_insert_with(|| ov.kids.iter().filter_map(|k| if let Blk::P(p) = k { Some(strip(&p.text).to_string()) } else { None }).collect());
                            let new: Vec<Blk> = kids.into_iter().filter(|k| !matches!(k, Blk::P(p) if seen.iter().any(|s| s == strip(&p.text)))).collect();
                            ov.kids.extend(new);
                        } else {
                            ov.kids.append(&mut kids);
                        }
                    }
                    vprev = Some((orow, oi));
                    prev = None;
                    c += span;
                    continue;
                }
                let mut x = Cell { r: r as i64, c, rs: 1, cs: span, kids, bv: if bvon { bvs.get(ci).copied() } else { None }, shade: None, fill: None };
                if let Some(sh) = &cell.shade {
                    if self.f.shade {
                        x.shade = Some(sh.clone());
                        if bvon {
                            x.fill = Some(sh.clone());
                        }
                    }
                }
                if m & 4 != 0 {
                    open_v.insert(c, (r, out_row.len()));
                } else {
                    open_v.remove(&c);
                }
                out_row.push(x);
                prev = Some(out_row.len() - 1);
                vprev = None;
                c += span;
            }
            grid.push(out_row);
        }
        if grid.iter().any(|g| !g.is_empty()) {
            grid.retain(|g| !g.is_empty());
        }
        for (i, g) in grid.iter_mut().enumerate() {
            for x in g.iter_mut() {
                x.r = i as i64;
            }
        }
        let ncols = grid.iter().flat_map(|g| g.iter().map(|x| x.c + x.cs)).max().unwrap_or(0);
        Ok(Some(Blk::T(TBlk { rows: grid, ncols, page: self.page, gapafter: 0 })))
    }

    fn ctbl_hex(&mut self, n: i64) -> R<Option<String>> {
        if self.ctbl.is_none() {
            self.ctbl = Some(prep::color_table(self.d)?);
        }
        let cl = self.ctbl.as_ref().unwrap();
        let h = if n >= 0 && (n as usize) < cl.len() { cl[n as usize].clone() } else { None };
        Ok(match h {
            Some(s) if s != "#ffffff" => Some(s),
            _ => None,
        })
    }

    pub fn run(&mut self) -> R<()> {
        let d = self.d;
        let n = d.len();
        let mut i = 0usize;
        while i < n {
            let c = d[i];
            match c {
                b'\\' => {
                    let c1 = match d.get(i + 1) {
                        Some(c) => *c,
                        None => {
                            i += 1;
                            continue;
                        }
                    };
                    if c1.is_ascii_alphabetic() {
                        let mut j = i + 2;
                        while j < n && d[j].is_ascii_alphabetic() {
                            j += 1;
                        }
                        let w = &d[i + 1..j];
                        let mut num: Option<i64> = None;
                        let mut k = j;
                        if k < n && d[k] == b'-' {
                            k += 1;
                        }
                        let de = {
                            let mut e = k;
                            while e < n && d[e].is_ascii_digit() {
                                e += 1;
                            }
                            e
                        };
                        let mut huge = false;
                        if de > k {
                            let mut v: i64 = 0;
                            if de - k > 17 {
                                huge = true;
                                v = i64::MAX / 4;
                            } else {
                                for &x in &d[k..de] {
                                    v = v * 10 + (x - b'0') as i64;
                                }
                            }
                            num = Some(if d[j] == b'-' { -v } else { v });
                            j = de;
                        }
                        if j < n && d[j] == b' ' {
                            j += 1;
                        }
                        i = j;
                        self.flush_bytes()?;
                        if self.skip != 0 && self.f.uskip {
                            self.skip = 0;
                        }
                        self.word(w, num, huge, i)?;
                        continue;
                    }
                    if c1 == b'\'' && i + 3 < n + 0 && d[i + 2].is_ascii_hexdigit() && d[i + 3].is_ascii_hexdigit() {
                        let v = (hexv(d[i + 2]) << 4) | hexv(d[i + 3]);
                        i += 4;
                        if self.skip != 0 {
                            self.skip -= 1;
                            continue;
                        }
                        self.pend.push(v);
                        continue;
                    }
                    i += 2;
                    self.flush_bytes()?;
                    if self.skip != 0 && self.f.uskip {
                        self.skip = 0;
                    }
                    self.symbol(c1)?;
                }
                b'{' => {
                    i += 1;
                    self.flush_bytes()?;
                    if self.skip != 0 && self.f.uskip {
                        self.skip = 0;
                    }
                    self.stack.push(self.st);
                }
                b'}' => {
                    i += 1;
                    self.flush_bytes()?;
                    if self.skip != 0 && self.f.uskip {
                        self.skip = 0;
                    }
                    self.close_group()?;
                }
                b'\r' | b'\n' => {
                    i += 1;
                    if c == b'\r' && i < n && d[i] == b'\n' {
                        i += 1;
                    }
                    self.flush_bytes()?;
                }
                _ => {
                    let mut j = i + 1;
                    while j < n && !matches!(d[j], b'\\' | b'{' | b'}' | b'\r' | b'\n') {
                        j += 1;
                    }
                    let mut text = &d[i..j];
                    i = j;
                    self.flush_bytes()?;
                    if self.skip != 0 {
                        let ln = text.len() as i64;
                        let nn = self.skip.min(ln);
                        let start = if nn >= 0 { nn } else { (ln + nn).max(0) };
                        text = &text[start as usize..];
                        self.skip -= nn;
                    }
                    if Self::accepts(self.st.dest) || true {
                        self.add_bytes(text)?;
                    }
                }
            }
        }
        self.flush_bytes()?;
        self.close_table()?;
        self.end_main(Sink::Blocks)?;
        let notes = std::mem::take(&mut self.notes);
        self.blocks.extend(notes);
        let en = std::mem::take(&mut self.endnotes);
        self.blocks.extend(en);
        Ok(())
    }

    fn symbol(&mut self, c: u8) -> R<()> {
        match c {
            b'*' => {
                if self.st.dest == Dest::None || (self.f.ignor && matches!(self.st.dest, Dest::FldRslt | Dest::Footnote | Dest::Header | Dest::Footer | Dest::ShpTxt | Dest::ListText)) {
                    self.st.dest = Dest::Ignorable;
                }
            }
            b'\\' => self.add("\\")?,
            b'{' => self.add("{")?,
            b'}' => self.add("}")?,
            b'~' => self.add(" ")?,
            b'_' => self.add("-")?,
            _ => {}
        }
        Ok(())
    }

    fn close_group(&mut self) -> R<()> {
        let closing = self.st.dest;
        let prev = self.stack.pop().unwrap_or_else(St::new);
        if closing == Dest::Field && prev.dest != Dest::Field && !self.fstack.is_empty() {
            let f = self.fstack.pop().unwrap();
            let mut mm = hyperlink_quoted(&f.inst);
            if mm.is_none() && self.f.linkbare {
                mm = hyperlink_bare(&f.inst);
            }
            let (chk, eqruby) = (self.f.chk, self.f.eqruby);
            let self_button = self.f.fldbutton;
            let tgt = self.target();
            if self_button && f.inst.contains("BUTTON") {
                let tail: String = tgt.text.chars().skip(f.start).collect();
                if strip(&tail).is_empty() {
                    let t = crate::e2e::doc::fx::docx_fx::button_text(&f.inst)?;
                    tgt.text.push_str(&t);
                }
            }
            let tail: String = tgt.text.chars().skip(f.start).collect();
            if f.inst.to_ascii_uppercase().contains("FORMCHECKBOX") && strip(&tail).is_empty() && chk {
                tgt.text.push('\u{2610}');
            }
            let tail: String = tgt.text.chars().skip(f.start).collect();
            if eqruby && strip(&tail).is_empty() && eq_match(&f.inst)? {
                let ch: Vec<char> = f.inst.chars().collect();
                const PAT: &str = "\\\\o(?:\\\\[a-z]{2})*\\s*\\(\\s*\\\\s\\\\up\\s*\\d+\\s*\\(([^()]*)\\)\\s*,\\s*([^()]*?)\\s*\\)";
                if let Some(caps) = rxu::exec(PAT, 16, &ch, 0, Mode::Search)? {
                    let g2 = rxu::group(&ch, &caps, 2).unwrap_or_default();
                    if !strip(&g2).is_empty() {
                        self.target().text.push_str(strip(&g2));
                    }
                }
            }
            if let Some(url) = mm {
                let tgt = self.target();
                let lt: String = tgt.text.chars().skip(f.start).collect();
                let lt = strip(&lt).to_string();
                if !lt.is_empty() {
                    tgt.links.push((lt, url));
                }
            }
        }
        if closing == Dest::Footnote && prev.dest != Dest::Footnote && !self.note_stack.is_empty() {
            let mut nb = self.note_stack.pop().unwrap();
            let mut tmp = vec![];
            let r = {
                let mut p = std::mem::replace(&mut nb.para, Para::new());
                self.end_para(&mut p, Sink::Tmp)
            };
            tmp.extend(r?);
            let txt = strip(&nb.done.iter().chain(tmp.iter()).map(|b| match b {
                Blk::P(p) => p.text.as_str(),
                _ => "",
            }).collect::<Vec<_>>().join(" ")).to_string();
            let blk = Blk::P(PBlk { text: format!("{}: {}", nb.mark, txt), role: if !nb.end { "footnote" } else { "endnote" }, style: None, page: self.page, full: false, links: None, pinfo: None, cols: None, is_title: false, outline: None, list: None, nkey: None, outline_last: false, ..Default::default() });
            if !nb.end {
                self.notes.push(blk);
            } else {
                self.endnotes.push(blk);
            }
        }
        if closing == Dest::ShpTxt && prev.dest != Dest::ShpTxt && !self.note_stack.is_empty() {
            let mut nb = self.note_stack.pop().unwrap();
            let mut p = std::mem::replace(&mut nb.para, Para::new());
            let tmp = self.end_para(&mut p, Sink::Tmp)?;
            let mut sb = nb.done;
            sb.extend(tmp);
            if !sb.is_empty() {
                let at = match self.shape_at {
                    [Some(l), Some(t), Some(r), Some(b)] => Some(Rc::new((self.shape_from.clone(), [l, t, r - l, b - t]))),
                    _ => None,
                };
                self.nshp += 1;
                for x in sb.iter_mut() {
                    if let Blk::P(x) = x {
                        x.shp = Some(self.shape_n);
                        x.at = at.clone();
                        x.shp_line = Some(self.nshp);
                    }
                }
                if self.para.intbl {
                    let d = self.pdepth();
                    self.cx(d).kids.extend(sb);
                } else {
                    self.close_table()?;
                    self.end_main(Sink::Blocks)?;
                    self.nshp += 1;
                    for x in sb.iter_mut() {
                        if let Blk::P(x) = x {
                            x.shp_line = Some(self.nshp);
                        }
                    }
                    self.blocks.extend(sb);
                }
            }
        }
        if matches!(closing, Dest::Header | Dest::Footer) && !matches!(prev.dest, Dest::Header | Dest::Footer) && !self.note_stack.is_empty() {
            let mut nb = self.note_stack.pop().unwrap();
            let mut p = std::mem::replace(&mut nb.para, Para::new());
            let tmp = self.end_para(&mut p, Sink::Tmp)?;
            let mut all = nb.done;
            all.extend(tmp);
            let texts: Vec<&str> = all.iter().map(|b| if let Blk::P(p) = b { p.text.as_str() } else { "" }).collect();
            let t = strip(&texts.join("\n")).to_string();
            if !t.is_empty() {
                self.chrome.push(Blk::P(PBlk { text: t, role: if closing == Dest::Header { "header" } else { "footer" }, style: None, page: 1, full: false, links: None, pinfo: None, cols: None, is_title: false, outline: None, list: None, nkey: None, outline_last: false, ..Default::default() }));
            }
            if closing == Dest::Header && self.header_cands.is_empty() {
                self.header_cands = all
                    .into_iter()
                    .filter_map(|b| if let Blk::P(p) = b { Some(p) } else { None })
                    .collect();
            }
        }
        if closing == Dest::ListText && prev.dest != Dest::ListText {
            self.para.listtext = Some(self.listtext.take().unwrap_or_default());
        }
        self.st = prev;
        Ok(())
    }
}

fn hexv(c: u8) -> u8 {
    match c {
        b'0'..=b'9' => c - b'0',
        b'a'..=b'f' => c - b'a' + 10,
        _ => c - b'A' + 10,
    }
}
fn has_exotic(s: &str) -> bool {
    !s.is_ascii() && s.chars().any(crate::unitab::is_nd)
}
fn ascii_rule(t: &str) -> bool {
    let cs: Vec<char> = t.chars().collect();
    let mut i = 0;
    while i < cs.len() && is_space(cs[i]) {
        i += 1;
    }
    if i >= cs.len() {
        return false;
    }
    let c = cs[i];
    if !"=-_~*#+^".contains(c) {
        return false;
    }
    let mut j = i;
    while j < cs.len() && cs[j] == c {
        j += 1;
    }
    if j - i < 3 {
        return false;
    }
    cs[j..].iter().all(|x| is_space(*x))
}
fn margnum(l: &str) -> Option<(i64, Option<i64>, usize)> {
    let b = l.as_bytes();
    let mut i = 0;
    while i < b.len() && (b[i] == b' ' || b[i] == b'\t') {
        i += 1;
    }
    let st = i;
    while i < b.len() && b[i].is_ascii_digit() && i - st < 3 {
        i += 1;
    }
    if i == st {
        return None;
    }
    let a: i64 = l[st..i].parse().ok()?;
    let mut bb = None;
    let mut j = i;
    if j < b.len() && b[j] == b'.' {
        let s2 = j + 1;
        let mut k = s2;
        while k < b.len() && b[k].is_ascii_digit() && k - s2 < 3 {
            k += 1;
        }
        if k > s2 {
            bb = Some(l[s2..k].parse().ok()?);
            j = k;
        }
    }
    let mut e = j;
    while e < b.len() && b[e] == b' ' {
        e += 1;
    }
    let ts = e;
    while e < b.len() && b[e] == b'\t' {
        e += 1;
    }
    if e == ts {
        if bb.is_some() {
            let mut e2 = i;
            while e2 < b.len() && b[e2] == b' ' {
                e2 += 1;
            }
            let t2 = e2;
            while e2 < b.len() && b[e2] == b'\t' {
                e2 += 1;
            }
            if e2 > t2 {
                return Some((a, None, e2));
            }
        }
        return None;
    }
    Some((a, bb, e))
}
fn hyperlink_quoted(inst: &str) -> Option<String> {
    let mut from = 0;
    while let Some(k) = inst[from..].find("HYPERLINK") {
        let s = from + k + 9;
        let rest = &inst[s..];
        let t = rest.trim_start_matches(is_space);
        if t.len() < rest.len() {
            if let Some(r) = t.strip_prefix('"') {
                if let Some(e) = r.find('"') {
                    if e > 0 {
                        return Some(r[..e].to_string());
                    }
                }
            }
        }
        from += k + 1;
    }
    None
}
fn hyperlink_bare(inst: &str) -> Option<String> {
    let mut from = 0;
    while let Some(k) = inst[from..].find("HYPERLINK") {
        let s = from + k + 9;
        let rest = &inst[s..];
        let t = rest.trim_start_matches(is_space);
        if t.len() < rest.len() {
            for pre in ["https:", "http:", "ftp:", "mailto:"] {
                if let Some(r) = t.strip_prefix(pre) {
                    let e = r.find(is_space).unwrap_or(r.len());
                    if e > 0 {
                        return Some(format!("{}{}", pre, &r[..e]));
                    }
                }
            }
        }
        from += k + 1;
    }
    None
}
fn eq_match(inst: &str) -> R<bool> {
    let t = inst.trim_start_matches(is_space);
    if let Some(r) = t.strip_prefix("EQ") {
        return Ok(match r.chars().next() {
            None => true,
            Some(c) => !crate::unitab2::is_w(c),
        });
    }
    Ok(false)
}
fn split_grids(rows: Vec<Vec<RCell>>) -> Vec<Vec<Vec<RCell>>> {
    let xs_all: Vec<i64> = rows.iter().flat_map(|r| r.iter().filter_map(|c| c.x)).collect();
    let tol = if xs_all.is_empty() { 0.0 } else { 0.02 * ((xs_all.iter().max().unwrap() - xs_all.iter().min().unwrap()) as f64) };
    let mut groups: Vec<Vec<Vec<RCell>>> = vec![];
    let mut cur: Vec<Vec<RCell>> = vec![];
    for r in rows {
        if let Some(last) = cur.last() {
            let xa: Vec<i64> = last.iter().filter_map(|c| c.x).collect();
            let a = &xa[..xa.len().saturating_sub(1)];
            let xb: Vec<i64> = r.iter().filter_map(|c| c.x).collect();
            let b = &xb[..xb.len().saturating_sub(1)];
            if a.len() >= 2 && b.len() >= 2 && !a.iter().any(|x| b.iter().any(|y| ((x - y).abs() as f64) <= tol)) {
                groups.push(std::mem::take(&mut cur));
            }
        }
        cur.push(r);
    }
    groups.push(cur);
    groups
}

impl<'a> Rd<'a> {
    fn add_sentinel(&mut self, cp: u32) {
        let ch = char::from_u32(SURR_BASE + (cp - 0xD800)).unwrap();
        let mut b = [0u8; 4];
        let s = ch.encode_utf8(&mut b).to_string();
        let st = self.st;
        if st.hidden {
            return;
        }
        match st.dest {
            Dest::ListText | Dest::FldInst => {
                let _ = self.add(&s);
            }
            d if d != Dest::None && !matches!(d, Dest::FldRslt | Dest::Footnote | Dest::Header | Dest::Footer | Dest::ShpTxt) => {}
            _ => {
                let t = self.target();
                t.text.push(ch);
                t.has_surr = true;
                let k = (st.size, st.bold);
                match t.sizes.iter_mut().find(|e| e.0 .0.to_bits() == k.0.to_bits() && e.0 .1 == k.1) {
                    Some(_) => {}
                    None => t.sizes.push((k, 0)),
                }
                t.lb.last_mut().unwrap()[if st.bold { 0 } else { 1 }] += 1;
                t.tot += 1;
                if st.ul {
                    t.ulc += 1;
                }
                if st.italic {
                    t.itc += 1;
                }
                t.face = st.font;
                if let Some(e) = t.sizes.iter_mut().find(|e| e.0 .0.to_bits() == k.0.to_bits() && e.0 .1 == k.1) {
                    e.1 += 1;
                }
            }
        }
    }

    fn new_note(&mut self, end: bool) {
        self.note_stack.push(Note { para: Para::new(), done: vec![], end, mark: String::new(), gap: None });
    }

    fn pict_alt(&self, tok_end: usize) -> R<String> {
        let d = self.d;
        let sl = &d[tok_end..(tok_end + 4000).min(d.len())];
        let mut i = 0;
        while i < sl.len() && is_ws_b(sl[i]) {
            i += 1;
        }
        if !sl[i..].starts_with(b"{\\*\\picprop") {
            return Ok(String::new());
        }
        i += 11;
        let needle = b"{\\sn wzDescription}{\\sv";
        let mut from = i;
        let grp: &[u8];
        loop {
            let p = match memchr::memmem::find(&sl[from..], needle) {
                Some(p) => from + p,
                None => return Ok(String::new()),
            };
            let mut j = p + needle.len();
            if j < sl.len() && sl[j] == b' ' {
                j += 1;
            }
            let js = j;
            while j < sl.len() {
                let c = sl[j];
                if c == b'\\' {
                    if j + 1 < sl.len() && sl[j + 1] != b'{' && sl[j + 1] != b'}' {
                        j += 2;
                        continue;
                    }
                    break;
                }
                if c == b'{' || c == b'}' {
                    break;
                }
                j += 1;
            }
            if j < sl.len() && sl[j] == b'}' {
                grp = &sl[js..j];
                break;
            }
            from = p + 1;
        }
        let mut alt = String::new();
        let mut uskip = 0i64;
        let ucs = self.ucs.get_or_init(|| super::math::uc_index(d));
        // grp is a slice of d
        let mut uc = super::math::uc_at(ucs, grp.as_ptr() as usize - d.as_ptr() as usize);
        let g = grp;
        let n = g.len();
        let mut j = 0;
        while j < n {
            let c = g[j];
            if c == b'\\' {
                let c1 = g.get(j + 1).copied();
                if c1 == Some(b'u') {
                    let mut x = j + 2;
                    if x < n && g[x] == b'-' {
                        x += 1;
                    }
                    let mut e = x;
                    while e < n && g[e].is_ascii_digit() {
                        e += 1;
                    }
                    if e > x {
                        let mag = prep::pint(&g[x..e])?;
                        let v = if g[j + 2] == b'-' { -mag } else { mag };
                        let cp = v.rem_euclid(65536) as u32;
                        if (0xD800..0xE000).contains(&cp) {
                            bail!("rtf: alt surrogate");
                        }
                        alt.push(char::from_u32(cp).unwrap());
                        uskip = uc;
                        j = e;
                        if j < n && g[j] == b' ' {
                            j += 1;
                        }
                        continue;
                    }
                }
                if c1 == Some(b'\'') && j + 3 < n + 0 && g[j + 2].is_ascii_hexdigit() && g[j + 3].is_ascii_hexdigit() {
                    let v = (hexv(g[j + 2]) << 4) | hexv(g[j + 3]);
                    j += 4;
                    if uskip > 0 {
                        uskip -= 1;
                    } else {
                        let mut t = String::new();
                        if codec::decode(codec::lookup("cp1252"), &[v], &mut t).is_ok() {
                            alt.push_str(&t);
                        } else {
                            alt.push(v as char);
                        }
                    }
                    continue;
                }
                match c1 {
                    Some(l) if l.is_ascii_alphabetic() => {
                        let mut e = j + 2;
                        while e < n && g[e].is_ascii_alphabetic() {
                            e += 1;
                        }
                        let mut k = e;
                        if k < n && g[k] == b'-' {
                            k += 1;
                        }
                        let mut de = k;
                        while de < n && g[de].is_ascii_digit() {
                            de += 1;
                        }
                        if de > k {
                            if &g[j + 1..k] == b"uc" {
                                uc = prep::pint(&g[k..de])?;
                            }
                            e = de;
                        }
                        if e < n && g[e] == b' ' {
                            e += 1;
                        }
                        j = e;
                    }
                    Some(b'\n') | None => {
                        j += 1;
                    }
                    Some(b'*') => {
                        j += 2;
                    }
                    Some(x) => {
                        alt.push(x as char);
                        j += 2;
                    }
                }
                continue;
            }
            if c == b'\r' || c == b'\n' {
                j += 1;
                continue;
            }
            let mut e = j;
            while e < n && !matches!(g[e], b'\\' | b'{' | b'}' | b'\r' | b'\n') {
                e += 1;
            }
            let mut t = &g[j..e];
            if uskip > 0 {
                let k = (uskip as usize).min(t.len());
                t = &t[k..];
                uskip -= k as i64;
            }
            for &x in t {
                alt.push(x as char);
            }
            j = e;
        }
        if self.f.encfix {
            let cs: Vec<char> = alt.chars().collect();
            let mut out = String::new();
            let mut k = 0;
            while k < cs.len() {
                if ('\u{80}'..='\u{ff}').contains(&cs[k]) {
                    let mut e = k;
                    let mut bytes = vec![];
                    while e < cs.len() && ('\u{80}'..='\u{ff}').contains(&cs[e]) {
                        bytes.push(cs[e] as u32 as u8);
                        e += 1;
                    }
                    let mut done = false;
                    if self.cp_name != "cp1252" {
                        if let Cdc::Missing = self.cp_cdc {
                            bail!("rtf: LookupError");
                        }
                        let mut t = String::new();
                        if codec::decode(self.cp_cdc, &bytes, &mut t).is_ok() {
                            out.push_str(&t);
                            done = true;
                        }
                    }
                    if !done {
                        let mut t = String::new();
                        if codec::decode(codec::lookup("cp1252"), &bytes, &mut t).is_ok() {
                            out.push_str(&t);
                        } else {
                            for b in &bytes {
                                out.push(*b as char);
                            }
                        }
                    }
                    k = e;
                } else {
                    out.push(cs[k]);
                    k += 1;
                }
            }
            alt = out;
        }
        Ok(strip(&crate::docx::clean(&alt)).to_string())
    }

    fn word(&mut self, w: &[u8], n: Option<i64>, huge: bool, tok_end: usize) -> R<()> {
        let wd = wid(w);
        if huge && matches!(wd, W::Ts | W::Itap | W::Ls | W::Li | W::Fi | W::Ilvl | W::OutlineLevel | W::S | W::Caps | W::Super | W::Up | W::Ul | W::B | W::I | W::V | W::Fs | W::F | W::Uc | W::U | W::CellX | W::ClCbPat | W::Brdr | W::AtParserEq | W::Tx | W::DefTab) || (huge && w.starts_with(b"shp")) {
            bail!("rtf: huge number");
        }
        if self.st.dest == Dest::Ignorable {
            match wd {
                W::AtParserEq if n.map_or(false, |k| k >= 0 && (k as usize) < self.eqs.len() && !self.eqs[k as usize].is_empty()) => {
                    let k = n.unwrap() as usize;
                    if strip(&self.para.text).is_empty() && !self.para.intbl {
                        let latex = self.eqs[k].clone();
                        self.blocks.push(Blk::E(Eq { latex, page: self.page }));
                    }
                    self.st.dest = Dest::Skip;
                    return Ok(());
                }
                W::ShpInst if self.f.shp => {
                    self.st.dest = match self.stack.last().map(|s| s.dest) {
                        Some(d @ (Dest::FldRslt | Dest::Footnote | Dest::Header | Dest::Footer | Dest::ShpTxt | Dest::ListText)) => d,
                        _ => Dest::None,
                    };
                    return Ok(());
                }
                W::FldInst | W::Footnote => {
                    self.st.dest = self.stack.last().map_or(Dest::None, |s| s.dest);
                }
                W::NestTableProps => {
                    self.st.dest = Dest::NestProps;
                    let d = self.para.itap.max(2);
                    let c = self.cx(d);
                    c.merges.clear();
                    c.flags = 0;
                    return Ok(());
                }
                _ => {
                    self.st.dest = Dest::Skip;
                    return Ok(());
                }
            }
        }
        if wd == W::Bkmk && self.f.star {
            self.st.dest = Dest::Skip;
            return Ok(());
        }
        if wd == W::NoNestTables {
            self.st.dest = Dest::Skip;
            return Ok(());
        }
        if wd == W::Pict && !matches!(self.st.dest, Dest::NonShpPict | Dest::Pict | Dest::FontTbl | Dest::StyleSheet | Dest::ListTable) {
            let alt = self.pict_alt(tok_end)?;
            self.npict += 1;
            let goal = |k: &[u8]| -> Option<i64> {
                let sl = &self.d[tok_end..(tok_end + 600).min(self.d.len())];
                for at in memchr::memmem::find_iter(sl, k) {
                    let mut j = at + k.len();
                    let mut v: i64 = 0;
                    while j < sl.len() && sl[j].is_ascii_digit() {
                        v = v.saturating_mul(10).saturating_add((sl[j] - b'0') as i64);
                        j += 1;
                    }
                    if j > at + k.len() {
                        return Some(v);
                    }
                }
                None
            };
            let bar = matches!((goal(b"\\picwgoal"), goal(b"\\pichgoal")), (Some(w), Some(h)) if h > 0 && h.saturating_mul(10) <= w);
            let fig = Blk::F(Fig { alt, src: if self.f.figstd { Some(format!("rtf:pict/{}", self.npict)) } else { None }, page: self.page, bar });
            if self.st.dest == Dest::Sp {
                for s in self.stack.iter_mut() {
                    s.pib = true;
                }
            }
            if self.st.dest == Dest::ShpRslt && self.st.pib && self.f.shprslt {
            } else if self.f.cellpict && self.pdepth() != 0 && self.note_stack.is_empty() {
                let d = self.pdepth();
                self.end_main(Sink::Kids(d))?;
                self.cx(d).kids.push(fig);
            } else {
                self.blocks.push(fig);
            }
            self.st.dest = Dest::Pict;
            return Ok(());
        }
        if wd == W::PnText && self.st.dest == Dest::None && self.f.pn {
            self.st.dest = Dest::ListText;
            self.listtext = Some(String::new());
            return Ok(());
        }
        let dest = self.st.dest;
        if dest == Dest::Skip || (dest == Dest::Pict && wd != W::Pict) || matches!(dest, Dest::Other | Dest::Sp | Dest::ShpRslt | Dest::NonShpPict | Dest::FontTbl | Dest::StyleSheet | Dest::ListTable) {
            return Ok(());
        }
        if w.starts_with(b"shp") && !matches!(wd, W::Named(_)) {
            if w == b"shp" || w == b"shpgrp" {
                self.st.pib = false;
            }
            if self.note_stack.is_empty() && self.st.dest == Dest::None {
                if w == b"shp" {
                    self.shape_n += 1;
                    self.shape_from = (self.npar, vec![]);
                    self.shape_at = [None; 4];
                } else if let Some(k) = [&b"shpleft"[..], b"shptop", b"shpright", b"shpbottom"].iter().position(|x| *x == w) {
                    self.shape_at[k] = n;
                } else if w.starts_with(b"shpbx") || w.starts_with(b"shpby") {
                    self.shape_from.1.push(String::from_utf8_lossy(w).into_owned());
                }
            }
        }
        match wd {
            W::Named(d) => {
                self.st.dest = d;
                return Ok(());
            }
            W::PnText => {
                self.st.dest = Dest::Other;
                return Ok(());
            }
            W::Field => {
                if self.st.dest == Dest::None {
                    self.st.dest = Dest::Field;
                }
                let start = self.target().text.chars().count();
                self.fstack.push(Fld { inst: String::new(), start });
                return Ok(());
            }
            W::FldInst => {
                self.st.dest = Dest::FldInst;
                return Ok(());
            }
            W::FldRslt => {
                self.st.dest = Dest::FldRslt;
                return Ok(());
            }
            W::ListText => {
                self.st.dest = Dest::ListText;
                self.listtext = Some(String::new());
                return Ok(());
            }
            W::Footnote => {
                self.st.dest = Dest::Footnote;
                self.new_note(false);
                return Ok(());
            }
            W::FtnAlt => {
                if let Some(nb) = self.note_stack.last_mut() {
                    nb.end = true;
                }
                return Ok(());
            }
            W::HeaderFooter(h) => {
                self.st.dest = if h { Dest::Header } else { Dest::Footer };
                self.new_note(false);
                return Ok(());
            }
            W::Chftn => {
                if !self.note_stack.is_empty() && self.st.dest == Dest::Footnote {
                    let (en, fnn) = (self.en, self.fnn);
                    let nb = self.note_stack.last_mut().unwrap();
                    if nb.mark.is_empty() {
                        if nb.end {
                            nb.mark = format!("[^e{}]", en + 1);
                            self.en += 1;
                        } else {
                            nb.mark = format!("[^{}]", fnn + 1);
                            self.fnn += 1;
                        }
                        let m = self.note_stack.last().unwrap().mark.clone();
                        self.para.text.push_str(&m);
                    }
                }
                return Ok(());
            }
            W::ShpTxt => {
                if self.f.shp && self.note_stack.is_empty() && self.st.dest == Dest::None {
                    self.st.dest = Dest::ShpTxt;
                    self.new_note(false);
                    return Ok(());
                }
                if self.f.shptxt && self.note_stack.is_empty() && !self.para.intbl && !strip(&self.para.text).is_empty() {
                    self.close_table()?;
                    self.end_main(Sink::Blocks)?;
                    return Ok(());
                }
                return Ok(());
            }
            W::Par => {
                if !self.note_stack.is_empty() {
                    return self.end_note_para();
                }
                self.npar += 1;
                if self.para.intbl {
                    let d = self.pdepth();
                    self.flush_nested(d)?;
                    return self.end_main(Sink::Kids(d));
                }
                self.close_table()?;
                if let Some(Blk::T(t)) = self.blocks.last_mut() {
                    if strip(&self.para.text).is_empty() {
                        t.gapafter += 1;
                    }
                }
                self.end_main(Sink::Blocks)?;
                if !self.notes.is_empty() {
                    let ns = std::mem::take(&mut self.notes);
                    self.blocks.extend(ns);
                }
                return Ok(());
            }
            W::Align(c) => {
                if self.st.dest == Dest::None {
                    self.para.align = Some(c);
                }
                return Ok(());
            }
            W::Pard => {
                if !self.note_stack.is_empty() && matches!(self.st.dest, Dest::Footnote | Dest::Header | Dest::Footer | Dest::ShpTxt) && self.f.notepard {
                    return Ok(());
                }
                if self.st.dest == Dest::ListText && self.f.listtext {
                    return Ok(());
                }
                let p = &mut self.para;
                p.align = None;
                p.itap = 0;
                p.intbl = false;
                p.outline = None;
                p.style = None;
                p.ilvl = 0;
                p.ls = None;
                p.fi = 0;
                p.left = 0;
                p.tx.clear();
                p.tq = None;
                return Ok(());
            }
            W::Intbl => {
                self.para.intbl = true;
                return Ok(());
            }
            W::Itap => {
                self.para.itap = n.unwrap_or(0);
                self.para.intbl = n.unwrap_or(0) != 0;
                return Ok(());
            }
            W::Cell => return self.cell_end(1),
            W::NestCell => {
                let d = self.para.itap.max(2);
                return self.cell_end(d);
            }
            W::Row => {
                self.row_end(1);
                return Ok(());
            }
            W::NestRow => {
                let d = self.para.itap.max(2);
                self.row_end(d);
                return Ok(());
            }
            W::Trowd => {
                let d = self.tdepth();
                let c = self.cx(d);
                c.merges.clear();
                c.flags = 0;
                c.shades.clear();
                c.cur = None;
                c.bds.clear();
                c.cb = Bd::default();
                c.tb = Bd::default();
                c.bsel = None;
                c.tsn = None;
                return Ok(());
            }
            W::Ts => {
                if self.f.bv && self.st.dest == Dest::None {
                    let d = self.tdepth();
                    self.cx(d).tsn = n;
                }
                return Ok(());
            }
            W::BSide(tr, side) => {
                if self.f.bv {
                    let d = self.tdepth();
                    let c = self.cx(d);
                    c.bsel = Some((tr, side));
                    let m = if tr { &mut c.tb } else { &mut c.cb };
                    if m.0[side] == 0 {
                        m.0[side] = 2;
                    }
                }
                return Ok(());
            }
            W::Brdr => {
                if self.f.bv {
                    let d = self.tdepth();
                    let c = self.cx(d);
                    if let Some((tr, side)) = c.bsel {
                        let m = if tr { &mut c.tb } else { &mut c.cb };
                        match w {
                            b"brdrtbl" => m.0[side] = 0,
                            b"brdrnil" | b"brdrnone" | b"brdrhidden" => m.0[side] = 1,
                            b"brdrw" if n == Some(0) => m.0[side] = 1,
                            b"brdrw" | b"brdrcf" | b"brdrsh" | b"brdrframe" | b"brdrsp" => {}
                            _ => m.0[side] = 2,
                        }
                    }
                }
                return Ok(());
            }
            W::ClCbPat => {
                if n.map_or(false, |x| x != 0) && self.f.shade {
                    let h = self.ctbl_hex(n.unwrap())?;
                    let d = self.tdepth();
                    self.cx(d).cur = h;
                }
                return Ok(());
            }
            W::Merge(fl) => {
                let d = self.tdepth();
                self.cx(d).flags |= fl;
                return Ok(());
            }
            W::CellX => {
                let d = self.tdepth();
                let c = self.cx(d);
                c.merges.push((c.flags, n.unwrap_or(0)));
                c.shades.push(c.cur.take());
                let cb = c.cb;
                c.bds.push(cb);
                c.cb = Bd::default();
                c.bsel = None;
                c.flags = 0;
                return Ok(());
            }
            W::S => {
                if !self.note_stack.is_empty() && matches!(self.st.dest, Dest::Footnote | Dest::Header | Dest::Footer | Dest::ShpTxt) && self.f.notepard {
                    return Ok(());
                }
                self.para.style = n;
                if let Some(s) = self.style_of(n) {
                    let (fs, b) = (s.fs, s.b);
                    if !self.st.fs_set {
                        if let Some(f) = fs {
                            if f != 0.0 {
                                self.st.size = f;
                            }
                        }
                    }
                    if !self.st.b_set {
                        if let Some(b) = b {
                            self.st.bold = b;
                        }
                    }
                }
                return Ok(());
            }
            W::OutlineLevel => {
                self.para.outline = match n {
                    Some(v) if v < 9 => Some(v + 1),
                    _ => None,
                };
                if n.is_none() {
                }
                return Ok(());
            }
            W::Ilvl => {
                self.para.ilvl = n.unwrap_or(0);
                return Ok(());
            }
            W::Ls => {
                self.para.ls = n;
                return Ok(());
            }
            W::Li => {
                self.para.left = n.unwrap_or(0);
                return Ok(());
            }
            W::Fi => {
                self.para.fi = n.unwrap_or(0);
                return Ok(());
            }
            W::Tq(k) => {
                self.para.tq = Some(k);
                return Ok(());
            }
            W::Tx => {
                let v = (n.unwrap_or(0) as f64 / 20.0, self.para.tq.take().unwrap_or('l'));
                if !self.para.tx.contains(&v) {
                    if self.para.tx.len() >= 512 {
                        bail!("rtf: many tab stops");
                    }
                    self.para.tx.push(v);
                }
                return Ok(());
            }
            W::DefTab => {
                self.deftab = n.filter(|x| *x != 0).unwrap_or(720) as f64 / 20.0;
                return Ok(());
            }
            W::Page => {
                if self.f.pagecut && self.note_stack.is_empty() && self.st.dest == Dest::None && self.pdepth() == 0 && !strip(&self.para.text).is_empty() {
                    let ol = self.para.outline;
                    self.close_table()?;
                    self.end_main(Sink::Blocks)?;
                    if self.blocks.is_empty() {
                        bail!("rtf: cut without a block");
                    }
                    self.para.outline = ol;
                    self.para.cut = Some(self.blocks.len() - 1);
                }
                if w == b"column" {
                    return Ok(());
                }
                self.page += 1;
                return Ok(());
            }
            W::Sect => {
                self.close_table()?;
                return self.end_main(Sink::Blocks);
            }
            W::Caps => {
                self.st.caps = n != Some(0);
                return Ok(());
            }
            W::Super => {
                self.st.sup = n != Some(0);
                return Ok(());
            }
            W::Up => {
                self.st.sup = n.unwrap_or(6) > 0;
                return Ok(());
            }
            W::NoSuperSub => {
                self.st.sup = false;
                return Ok(());
            }
            W::Plain => {
                let st = &mut self.st;
                st.bold = false;
                st.italic = false;
                st.hidden = false;
                st.caps = false;
                st.sup = false;
                st.ul = false;
                st.size = 12.0;
                st.fs_set = false;
                st.b_set = false;
                let sid = self.para.style;
                if let Some(s) = self.style_of(sid) {
                    let (fs, b) = (s.fs, s.b);
                    if let Some(f) = fs {
                        if f != 0.0 {
                            self.st.size = f;
                        }
                    }
                    if b == Some(true) {
                        self.st.bold = true;
                    }
                }
                return Ok(());
            }
            W::Ul => {
                if self.f.ulhead {
                    self.st.ul = n != Some(0);
                }
                return Ok(());
            }
            W::UlNone => {
                if self.f.ulhead {
                    self.st.ul = false;
                }
                return Ok(());
            }
            W::B => {
                self.st.bold = n != Some(0);
                self.st.b_set = true;
                return Ok(());
            }
            W::I => {
                self.st.italic = n != Some(0);
                return Ok(());
            }
            W::V => {
                self.st.hidden = n != Some(0);
                return Ok(());
            }
            W::Fs => {
                let v = match n {
                    Some(0) | None => 24,
                    Some(v) => v,
                };
                self.st.size = v as f64 / 2.0;
                self.st.fs_set = true;
                return Ok(());
            }
            W::F => {
                self.st.font = n;
                return Ok(());
            }
            W::Uc => {
                self.st.uc = n.unwrap_or(1);
                return Ok(());
            }
            W::U => {
                let n = match n {
                    Some(v) if (-65536..=0x10FFFF).contains(&v) => v,
                    _ => return Ok(()),
                };
                let v = if n >= 0 { n } else { n + 65536 } as u32;
                if (0xF000..=0xF0FF).contains(&v) {
                    self.add(sym_map(v))?;
                } else if (0xD800..0xE000).contains(&v) {
                    self.add_sentinel(v);
                } else {
                    let ch = char::from_u32(v).unwrap();
                    let mut b = [0u8; 4];
                    self.add(ch.encode_utf8(&mut b))?;
                }
                self.skip = self.st.uc;
                return Ok(());
            }
            W::Special(s) => {
                return self.add(s);
            }
            _ => {}
        }
        Ok(())
    }

    pub fn finish(mut self) -> R<(Vec<Blk>, i64)> {
        let mut merged: Vec<Blk> = Vec::with_capacity(self.blocks.len());
        for b in std::mem::take(&mut self.blocks) {
            if let Blk::P(bp) = &b {
                if bp.is_title {
                    if let Some(Blk::P(last)) = merged.last_mut() {
                        if last.is_title {
                            let sz_close = |a: &PBlk, b: &PBlk| (a.style.map_or(12.0, |s| s.0) - b.style.map_or(12.0, |s| s.0)).abs() < 0.1;
                            if clen(&last.text) + clen(&bp.text) <= 120 && (!self.f.styname2 || sz_close(last, bp)) {
                                let t = format!("{} {}", crate::util::rstrip(&last.text), crate::util::lstrip(&bp.text));
                                last.text = t;
                                continue;
                            }
                            if self.f.styname2 {
                                let mut nb = b;
                                if let Blk::P(x) = &mut nb {
                                    x.outline = None;
                                    x.is_title = false;
                                }
                                merged.push(nb);
                                continue;
                            }
                        }
                    }
                }
            }
            merged.push(b);
        }
        let mut blocks = merged;
        let mut titles: Vec<Blk> = vec![];
        if !self.header_cands.is_empty() {
            let mut cnt: Vec<(f64, usize)> = vec![];
            for b in &blocks {
                if let Blk::P(p) = b {
                    if p.role == "paragraph" {
                        let k = round_half_even(p.style.map_or(12.0, |s| s.0) * 2.0) / 2.0;
                        let n = nws(&p.text);
                        match cnt.iter_mut().find(|e| e.0 == k) {
                            Some(e) => e.1 += n,
                            None => cnt.push((k, n)),
                        }
                    }
                }
            }
            let mut body = 12.0;
            let mut bn: Option<usize> = None;
            for e in &cnt {
                if bn.map_or(true, |x| e.1 > x) {
                    bn = Some(e.1);
                    body = e.0;
                }
            }
            let mut top = 0.0f64;
            for b in &blocks {
                if let Blk::P(p) = b {
                    if p.role == "paragraph" && clen(&p.text) <= 150 {
                        let s = p.style.map_or(0.0, |s| s.0);
                        if s > top {
                            top = s;
                        }
                    }
                }
            }
            let flat: String = blocks.iter().filter_map(|b| if let Blk::P(p) = b { Some(p.text.as_str()) } else { None }).collect::<Vec<_>>().concat().chars().filter(|c| !is_space(*c)).collect();
            for b in &self.header_cands {
                let sz = b.style.map_or(0.0, |s| s.0);
                let nsp: String = b.text.chars().filter(|c| !is_space(*c)).collect();
                if sz >= (1.5 * body).max(top) && clen(&b.text) <= 150 && !strip(&b.text).is_empty() && !flat.contains(&nsp) {
                    let mut t = b.clone();
                    t.outline_last = b.outline.is_none();
                    t.outline = Some(1);
                    t.page = 1;
                    t.role = "paragraph";
                    titles.push(Blk::P(t));
                }
            }
        }
        if self.f.pagechrome {
            blocks = drop_page_chrome(blocks)?;
        }
        let mut out = std::mem::take(&mut self.chrome);
        out.extend(titles);
        out.extend(blocks);
        Ok((out, self.page))
    }
}
fn round_half_even(x: f64) -> f64 {
    let r = x.round();
    if (x - x.trunc()).abs() == 0.5 {
        2.0 * (x / 2.0).round()
    } else {
        r
    }
}

fn page_of(b: &Blk) -> i64 {
    match b {
        Blk::P(p) => p.page,
        Blk::T(t) => t.page,
        Blk::F(f) => f.page,
        Blk::E(e) => e.page,
    }
}
fn text_of(b: &Blk) -> &str {
    match b {
        Blk::P(p) => &p.text,
        _ => "",
    }
}
fn chrome_key(b: &Blk) -> R<Option<String>> {
    match b {
        Blk::P(p) => {
            if p.cols.is_none() && clen(&p.text) > 200 {
                return Ok(None);
            }
            let mut s = String::new();
            let mut ws = false;
            for c in p.text.chars() {
                if is_space(c) {
                    if !ws {
                        s.push(' ');
                    }
                    ws = true;
                } else {
                    ws = false;
                    s.push(c);
                }
            }
            let t = strip(&s).to_lowercase();
            let t = pgnum_sub(&t, true)?;
            let has = t.chars().any(|c| crate::unitab2::isalnum(c) && !(c.is_ascii_digit() || crate::unitab::is_nd(c)));
            Ok(if has { Some(t) } else { None })
        }
        _ => Ok(None),
    }
}
const PGNUM: &str = "\\bpage\\s+\\d+(\\s+of\\s+\\d+)?\\b|\\b\\d+\\s+of\\s+\\d+\\b";
const PGTAIL: &str = "\\s*\\bpage\\s+\\d+(\\s+of\\s+\\d+)?\\s*$";
fn rx_sub(pat: &'static str, flags: u32, t: &str, repl: &str) -> R<String> {
    let cs: Vec<char> = t.chars().collect();
    let mut out = String::new();
    let mut pos = 0usize;
    let mut last = 0usize;
    while pos <= cs.len() {
        match rxu::exec(pat, flags, &cs, pos, Mode::Search)? {
            Some(c) => {
                let (a, b) = (c[0] as usize, c[1] as usize);
                out.extend(cs[last..a].iter());
                out.push_str(repl);
                last = b;
                pos = if b == a { b + 1 } else { b };
                if b == a {
                    if a < cs.len() {
                        out.push(cs[a]);
                        last = a + 1;
                    }
                }
            }
            None => break,
        }
    }
    out.extend(cs[last.min(cs.len())..].iter());
    Ok(out)
}
fn pgnum_sub(t: &str, _x: bool) -> R<String> {
    rx_sub(PGNUM, 2, t, "page #")
}
fn drop_page_chrome(blocks: Vec<Blk>) -> R<Vec<Blk>> {
    let mut pages: BTreeMap<i64, Vec<usize>> = BTreeMap::new();
    for (i, b) in blocks.iter().enumerate() {
        pages.entry(page_of(b)).or_default().push(i);
    }
    if pages.len() < 2 {
        return Ok(blocks);
    }
    let order: Vec<i64> = pages.keys().copied().collect();
    let mut cand: BTreeMap<i64, (usize, usize, Vec<String>)> = BTreeMap::new();
    for pi in 1..order.len() {
        let cur = &pages[&order[pi]];
        let prev = &pages[&order[pi - 1]];
        if order[pi] != order[pi - 1] + 1 {
            continue;
        }
        for l in [3usize, 2, 1] {
            if cur.len() < l {
                continue;
            }
            let mut ks: Vec<String> = vec![];
            let mut bad = false;
            for &i in &cur[..l] {
                match chrome_key(&blocks[i])? {
                    Some(k) => ks.push(k),
                    None => {
                        bad = true;
                        break;
                    }
                }
            }
            if bad {
                continue;
            }
            let mut pk: Vec<Option<String>> = vec![];
            for &i in prev.iter().take(l + 3) {
                pk.push(chrome_key(&blocks[i])?);
            }
            let mut hit = None;
            if pk.len() >= l {
                for o in 0..=(pk.len() - l) {
                    if (0..l).all(|x| pk[o + x].as_ref() == Some(&ks[x])) {
                        hit = Some(o);
                        break;
                    }
                }
            }
            if let Some(o) = hit {
                cand.insert(order[pi], (l, prev[o], ks));
                break;
            }
        }
    }
    let mut drop: std::collections::BTreeSet<usize> = Default::default();
    let mut strip_s: std::collections::BTreeSet<usize> = Default::default();
    let mut byrun: Vec<((usize, Vec<String>), Vec<(i64, usize)>)> = vec![];
    for (pg, (l, rf, ks)) in &cand {
        match byrun.iter_mut().find(|e| e.0 .0 == *l && e.0 .1 == *ks) {
            Some(e) => e.1.push((*pg, *rf)),
            None => byrun.push(((*l, ks.clone()), vec![(*pg, *rf)])),
        }
    }
    for ((l, _ks), lst) in &byrun {
        if lst.len() < 2 {
            continue;
        }
        for (pg, rf) in lst {
            drop.extend(pages[pg][..*l].iter().copied());
            strip_s.extend(*rf..*rf + *l);
        }
    }
    if drop.is_empty() {
        return Ok(blocks);
    }
    let mut out = Vec::with_capacity(blocks.len());
    for (i, mut b) in blocks.into_iter().enumerate() {
        if drop.contains(&i) {
            continue;
        }
        if strip_s.contains(&i) {
            if let Blk::P(p) = &mut b {
                let t = text_of_p(p);
                let cs: Vec<char> = t.chars().collect();
                if rxu::exec(PGTAIL, 2, &cs, 0, Mode::Search)?.is_some() {
                    p.text = rx_sub(PGTAIL, 2, &p.text, "")?;
                }
            }
        }
        out.push(b);
    }
    Ok(out)
}
fn text_of_p(p: &PBlk) -> String {
    p.text.clone()
}

// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-FileCopyrightText: Copyright (c) 2004-2016 Yusuke Shinyama
// SPDX-FileCopyrightText: Copyright (c) 2015 Jeremy Singer-Vine
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0 AND MIT
// Derived from pdfminer.six (MIT, (c) Yusuke Shinyama) and pdfplumber (MIT, (c) Jeremy Singer-Vine), translated to Rust. See THIRD_PARTY_NOTICES.
use super::actualtext::{self, Learned};
use super::doc::Doc;
use super::font::*;
use super::lex::*;
use super::obj::*;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

pub type M6 = [f64; 6];

#[derive(Clone, PartialEq, Debug)]
pub enum Color {
    Int0,
    Num(f64),
    Seq(Vec<f64>),
    Name(Rc<str>),
    Pat(Vec<f64>, Rc<str>),
}

pub struct Cs {
    pub name: Rc<str>,
    pub n: i64,
}

#[derive(Clone)]
pub struct TextState {
    pub font: Option<Rc<Font>>,
    pub fontsize: f64,
    pub charspace: f64,
    pub wordspace: f64,
    pub scaling: f64,
    pub leading: f64,
    pub render: i64,
    pub rise: f64,
    pub matrix: M6,
    pub linematrix: (f64, f64),
}
impl TextState {
    fn new() -> TextState {
        TextState { font: None, fontsize: 0.0, charspace: 0.0, wordspace: 0.0, scaling: 100.0, leading: 0.0, render: 0, rise: 0.0, matrix: IDENT, linematrix: (0.0, 0.0) }
    }
}

#[derive(Clone)]
pub struct GState {
    pub linewidth: f64,
    pub dash: Option<(Obj, Obj)>,
    pub scolor: Rc<Color>,
    pub scs: Rc<Cs>,
    pub ncolor: Rc<Color>,
    pub ncs: Rc<Cs>,
}

pub const IDENT: M6 = [1.0, 0.0, 0.0, 1.0, 0.0, 0.0];

pub fn mult_matrix(m1: &M6, m0: &M6) -> M6 {
    let (a1, b1, c1, d1, e1, f1) = (m1[0], m1[1], m1[2], m1[3], m1[4], m1[5]);
    let (a0, b0, c0, d0, e0, f0) = (m0[0], m0[1], m0[2], m0[3], m0[4], m0[5]);
    [a0 * a1 + c0 * b1, b0 * a1 + d0 * b1, a0 * c1 + c0 * d1, b0 * c1 + d0 * d1, a0 * e1 + c0 * f1 + e0, b0 * e1 + d0 * f1 + f0]
}
pub fn apply_pt(m: &M6, x: f64, y: f64) -> (f64, f64) {
    (m[0] * x + m[2] * y + m[4], m[1] * x + m[3] * y + m[5])
}
fn pymin(v: &[f64]) -> f64 {
    let mut r = v[0];
    for &x in &v[1..] {
        if x < r {
            r = x;
        }
    }
    r
}
fn pymax(v: &[f64]) -> f64 {
    let mut r = v[0];
    for &x in &v[1..] {
        if x > r {
            r = x;
        }
    }
    r
}
pub fn apply_rect(m: &M6, r: [f64; 4]) -> [f64; 4] {
    let (x0, y0, x1, y1) = (r[0], r[1], r[2], r[3]);
    let (left1, bottom1) = apply_pt(m, x0, y0);
    let (right1, bottom2) = apply_pt(m, x1, y0);
    let (right2, top1) = apply_pt(m, x1, y1);
    let (left2, top2) = apply_pt(m, x0, y1);
    [pymin(&[left1, left2, right1, right2]), pymin(&[bottom1, bottom2, top1, top2]), pymax(&[left1, left2, right1, right2]), pymax(&[bottom1, bottom2, top1, top2])]
}

pub struct Char {
    pub matrix: M6,
    pub fontname: Rc<str>,
    pub adv: f64,
    pub upright: bool,
    pub y0: f64,
    pub y1: f64,
    pub x0: f64,
    pub x1: f64,
    pub width: f64,
    pub height: f64,
    pub size: f64,
    pub render: i64,
    pub text: Rc<str>,
    pub ncs: Rc<str>,
    pub scolor: Rc<Color>,
    pub ncolor: Rc<Color>,
}
#[derive(Clone, Copy, PartialEq)]
pub enum PK {
    Rect,
    Line,
    Curve,
}
pub struct PathObj {
    pub kind: PK,
    pub x0: f64,
    pub y0: f64,
    pub x1: f64,
    pub y1: f64,
    pub pts: Vec<(f64, f64)>,
    pub linewidth: f64,
    pub stroke: bool,
    pub fill: bool,
    pub evenodd: bool,
    pub scolor: Rc<Color>,
    pub ncolor: Rc<Color>,
}
pub struct ImageObj {
    pub x0: f64,
    pub y0: f64,
    pub x1: f64,
    pub y1: f64,
    pub stream: Rc<Stream>,
}
#[derive(Default)]
pub struct Out {
    pub chars: Vec<Char>,
    pub paths: Vec<PathObj>,
    pub images: Vec<ImageObj>,
}

#[derive(Clone)]
enum Seg {
    M(f64, f64),
    L(f64, f64),
    C(f64, f64, f64, f64, f64, f64),
    V(f64, f64, f64, f64),
    Y(f64, f64, f64, f64),
    H,
}
impl Seg {
    fn op(&self) -> u8 {
        match self {
            Seg::M(..) => b'm',
            Seg::L(..) => b'l',
            Seg::C(..) => b'c',
            Seg::V(..) => b'v',
            Seg::Y(..) => b'y',
            Seg::H => b'h',
        }
    }
    fn last(&self) -> Option<(f64, f64)> {
        match self {
            Seg::M(x, y) | Seg::L(x, y) => Some((*x, *y)),
            Seg::C(_, _, _, _, x, y) => Some((*x, *y)),
            Seg::V(_, _, x, y) | Seg::Y(_, _, x, y) => Some((*x, *y)),
            Seg::H => None,
        }
    }
}

struct IState {
    resources: Option<Rc<Dict>>,
    fontmap: HashMap<String, Rc<Font>>,
    xobjmap: HashMap<String, Obj>,
    csmap: HashMap<String, Rc<Cs>>,
    gstack: Vec<(M6, TextState, GState)>,
    ctm: M6,
    ts: TextState,
    gs: GState,
    curpath: Vec<Seg>,
    argstack: Vec<Obj>,
    stream_ids: HashSet<u32>,
    parent_ids: HashSet<u32>,
}

pub struct PageGeom {
    pub h: f64,
    pub mb_x0: f64,
    pub mb_top: f64,
}

pub struct Interp<'a> {
    pub doc: &'a Doc,
    pub fm: &'a FontMgr,
    pub out: Out,
    dev_ctm: M6,
    figs: Vec<[f64; 4]>,
    pub geom: PageGeom,
    depth: usize,
    pub actual: Option<Rc<Learned>>,
    pub collect: Option<Vec<actualtext::Span>>,
    marks: Vec<Option<(String, Vec<(Rc<Font>, i64)>, usize)>>,
    predefined: HashMap<String, Rc<Cs>>,
}

fn sf(o: &Obj) -> R<Option<f64>> {
    match o {
        Obj::Int(i) => Ok(Some(*i as f64)),
        Obj::Real(f) => Ok(Some(*f)),
        Obj::Bool(_) | Obj::Str(_) => bl("safe_float of bool/bytes"),
        _ => Ok(None),
    }
}

fn keyword_method(k: &[u8]) -> Option<&'static str> {
    Some(match k {
        b"q" => "q",
        b"Q" => "Q",
        b"cm" => "cm",
        b"w" => "w",
        b"J" => "J",
        b"j" => "j",
        b"M" => "M",
        b"d" => "d",
        b"ri" => "ri",
        b"i" => "i",
        b"gs" => "gs",
        b"m" => "m",
        b"l" => "l",
        b"c" => "c",
        b"v" => "v",
        b"y" => "y",
        b"h" => "h",
        b"re" => "re",
        b"S" => "S",
        b"s" => "s",
        b"f" => "f",
        b"F" => "F",
        b"f*" => "f*",
        b"B" => "B",
        b"B*" => "B*",
        b"b" => "b",
        b"b*" => "b*",
        b"n" => "n",
        b"W" => "W",
        b"W*" => "W*",
        b"CS" => "CS",
        b"cs" => "cs",
        b"G" => "G",
        b"g" => "g",
        b"RG" => "RG",
        b"rg" => "rg",
        b"K" => "K",
        b"k" => "k",
        b"SCN" => "SCN",
        b"scn" => "scn",
        b"SC" => "SC",
        b"sc" => "sc",
        b"sh" => "sh",
        b"BT" => "BT",
        b"ET" => "ET",
        b"BX" => "BX",
        b"EX" => "EX",
        b"MP" => "MP",
        b"DP" => "DP",
        b"BMC" => "BMC",
        b"BDC" => "BDC",
        b"EMC" => "EMC",
        b"Tc" => "Tc",
        b"Tw" => "Tw",
        b"Tz" => "Tz",
        b"TL" => "TL",
        b"Tf" => "Tf",
        b"Tr" => "Tr",
        b"Ts" => "Ts",
        b"Td" => "Td",
        b"TD" => "TD",
        b"Tm" => "Tm",
        b"T*" => "T*",
        b"TJ" => "TJ",
        b"Tj" => "Tj",
        b"'" => "'",
        b"\"" => "\"",
        b"BI" => "BI",
        b"ID" => "ID",
        b"EI" => "EI",
        b"Do" => "Do",
        _ => return None,
    })
}
fn nargs(op: &str) -> usize {
    match op {
        "q" | "Q" | "h" | "S" | "s" | "f" | "f*" | "B" | "B*" | "b" | "b*" | "n" | "W" | "W*" | "SCN" | "scn" | "SC" | "sc" | "BT" | "ET" | "BX" | "EX" | "EMC" | "T*" | "BI" | "ID" => 0,
        "w" | "J" | "j" | "M" | "ri" | "i" | "gs" | "CS" | "cs" | "G" | "g" | "sh" | "MP" | "BMC" | "Tc" | "Tw" | "Tz" | "TL" | "Tr" | "Ts" | "TJ" | "Tj" | "'" | "EI" | "Do" => 1,
        "d" | "m" | "l" | "DP" | "BDC" | "Tf" | "Td" | "TD" => 2,
        "RG" | "rg" | "\"" => 3,
        "v" | "y" | "re" | "K" | "k" => 4,
        "c" | "cm" | "Tm" => 6,
        "F" => 0,
        _ => 0,
    }
}

impl<'a> Interp<'a> {
    pub fn new(doc: &'a Doc, fm: &'a FontMgr, geom: PageGeom) -> Interp<'a> {
        let mut predefined = HashMap::new();
        for (n, c) in [("DeviceGray", 1), ("CalRGB", 3), ("CalGray", 1), ("Lab", 3), ("DeviceRGB", 3), ("DeviceCMYK", 4), ("Separation", 1), ("Indexed", 1), ("Pattern", 1)] {
            predefined.insert(n.to_string(), Rc::new(Cs { name: Rc::from(n), n: c }));
        }
        Interp { doc, fm, out: Out::default(), dev_ctm: IDENT, figs: vec![], geom, depth: 0, actual: None, collect: None, marks: vec![], predefined }
    }

    fn new_state(&self, ctm: M6, parent_ids: HashSet<u32>) -> IState {
        let g = self.predefined["DeviceGray"].clone();
        IState {
            resources: None,
            fontmap: HashMap::new(),
            xobjmap: HashMap::new(),
            csmap: self.predefined.clone(),
            gstack: vec![],
            ctm,
            ts: TextState::new(),
            gs: GState { linewidth: 0.0, dash: None, scolor: Rc::new(Color::Int0), scs: g.clone(), ncolor: Rc::new(Color::Int0), ncs: g },
            curpath: vec![],
            argstack: vec![],
            stream_ids: HashSet::new(),
            parent_ids,
        }
    }

    pub fn process_page(&mut self, mediabox: [f64; 4], rotate: i64, resources: Option<Rc<Dict>>, contents: Vec<Obj>) -> R<()> {
        let (x0, y0, x1, y1) = (mediabox[0], mediabox[1], mediabox[2], mediabox[3]);
        let ctm: M6 = match rotate {
            90 => [0.0, -1.0, 1.0, 0.0, -y0, x1],
            180 => [-1.0, 0.0, 0.0, -1.0, x1, y1],
            270 => [0.0, 1.0, -1.0, 0.0, y1, -x0],
            _ => [1.0, 0.0, 0.0, 1.0, -x0, -y0],
        };
        self.dev_ctm = ctm;
        self.render_contents(resources, contents, ctm, HashSet::new())
    }

    fn render_contents(&mut self, resources: Option<Rc<Dict>>, streams: Vec<Obj>, ctm: M6, parent_ids: HashSet<u32>) -> R<()> {
        if self.depth > 40 {
            return bl("form nesting too deep");
        }
        let mut st = self.new_state(ctm, parent_ids);
        self.init_resources(&mut st, resources)?;
        self.dev_ctm = ctm;
        self.execute(&mut st, streams)
    }

    fn init_resources(&self, st: &mut IState, resources: Option<Rc<Dict>>) -> R<()> {
        st.resources = resources.clone();
        let res = match resources {
            Some(r) if r.len() > 0 => r,
            _ => return Ok(()),
        };
        for (k, v) in res.items.iter() {
            match &**k {
                "Font" => {
                    let fd = self.doc.dict_value(v)?;
                    for (fontid, spec) in fd.items.iter() {
                        let objid = if let Obj::Ref(i) = spec { Some(*i) } else { None };
                        let sd = self.doc.dict_value(spec)?;
                        let f = self.fm.get_font(self.doc, objid, &sd)?;
                        st.fontmap.insert(fontid.to_string(), f);
                    }
                }
                "ColorSpace" => {
                    let cd = self.doc.dict_value(v)?;
                    for (csid, spec) in cd.items.iter() {
                        let sp = self.doc.resolve(spec)?;
                        if let Some(cs) = self.get_colorspace(&sp)? {
                            st.csmap.insert(csid.to_string(), cs);
                        }
                    }
                }
                "ProcSet" => {
                    self.doc.list_value(v)?;
                }
                "XObject" => {
                    let xd = self.doc.dict_value(v)?;
                    for (xid, x) in xd.items.iter() {
                        st.xobjmap.insert(xid.to_string(), x.clone());
                    }
                }
                _ => {}
            }
        }
        Ok(())
    }

    fn get_colorspace(&self, spec: &Obj) -> R<Option<Rc<Cs>>> {
        let name: String;
        let mut list: Option<&Rc<Vec<Obj>>> = None;
        match spec {
            Obj::Arr(a) => {
                if a.is_empty() {
                    return bl("empty colorspace array");
                }
                name = literal_name_of(&a[0])?;
                list = Some(a);
            }
            o => name = literal_name_of(o)?,
        }
        if let Some(a) = list {
            if name == "ICCBased" && a.len() >= 2 {
                let s = self.doc.stream_value(&a[1])?;
                match s {
                    Some(s) => match s.attrs.get("N") {
                        Some(Obj::Int(n)) => return Ok(Some(Rc::new(Cs { name: Rc::from(name.as_str()), n: *n }))),
                        _ => return bl("ICCBased N"),
                    },
                    None => return bl("ICCBased stream missing"),
                }
            } else if name == "DeviceN" && a.len() >= 2 {
                let l = self.doc.list_value(&a[1])?;
                return Ok(Some(Rc::new(Cs { name: Rc::from(name.as_str()), n: l.len() as i64 })));
            }
        }
        Ok(self.predefined.get(&name).cloned())
    }

    fn execute(&mut self, st: &mut IState, streams: Vec<Obj>) -> R<()> {
        let mut valid: Vec<Rc<Vec<u8>>> = vec![];
        st.stream_ids.clear();
        for o in streams.iter() {
            let s = self.doc.stream_value(o)?;
            let s = match s {
                Some(s) => s,
                None => continue,
            };
            let id = match s.objid {
                Some(i) => i,
                None => continue,
            };
            if st.parent_ids.contains(&id) {
                continue;
            }
            valid.push(self.doc.stream_data(&s)?);
            st.stream_ids.insert(id);
        }
        if valid.is_empty() {
            return Ok(());
        }
        let mut sp = StackParser::new(Lexer::from_streams(valid)?, Mode::Content);
        let mut abuf: Vec<Obj> = Vec::with_capacity(8);
        loop {
            let (_, obj) = match sp.nextobject(&NoCtx) {
                Ok(x) => x,
                Err(PErr::Eof) => break,
                Err(e) => return Err(e),
            };
            if let Obj::Kw(k) = &obj {
                let op = match keyword_method(k) {
                    Some(op) => op,
                    None => {
                        if !k.is_ascii() {
                            return bl("non-ascii keyword");
                        }
                        continue;
                    }
                };
                let n = nargs(op);
                if n > 0 {
                    let len = st.argstack.len();
                    if len >= n {
                        let mut args = std::mem::take(&mut abuf);
                        args.clear();
                        args.extend(st.argstack.drain(len - n..));
                        let r = self.do_op(st, op, &args, &mut sp);
                        abuf = args;
                        r?;
                    } else {
                        st.argstack.clear();
                    }
                } else {
                    self.do_op(st, op, &[], &mut sp)?;
                }
            } else {
                st.argstack.push(obj);
            }
        }
        Ok(())
    }

    fn pop_n(st: &mut IState, n: usize) -> Vec<Obj> {
        if n == 0 {
            return vec![];
        }
        let len = st.argstack.len();
        let s = len.saturating_sub(n);
        st.argstack.split_off(s)
    }

    fn set_ctm(&mut self, ctm: M6) {
        self.dev_ctm = ctm;
    }

    fn do_op(&mut self, st: &mut IState, op: &str, a: &[Obj], _sp: &mut StackParser) -> R<()> {
        match op {
            "q" => st.gstack.push((st.ctm, st.ts.clone(), st.gs.clone())),
            "Q" => {
                if let Some((ctm, ts, gs)) = st.gstack.pop() {
                    st.ctm = ctm;
                    st.ts = ts;
                    st.gs = gs;
                    self.set_ctm(st.ctm);
                }
            }
            "cm" => {
                let mut v = [0.0; 6];
                for i in 0..6 {
                    match sf(&a[i])? {
                        Some(f) => v[i] = f,
                        None => return Ok(()),
                    }
                }
                st.ctm = mult_matrix(&v, &st.ctm);
                self.set_ctm(st.ctm);
            }
            "w" => {
                if let Some(w) = sf(&a[0])? {
                    let p = std::hint::black_box(0.5f64);
                    let scale = (st.ctm[0].powi(2) + st.ctm[1].powi(2)).powf(p);
                    st.gs.linewidth = w * scale;
                }
            }
            "J" | "j" | "M" | "ri" | "i" | "gs" => {}
            "d" => st.gs.dash = Some((a[0].clone(), a[1].clone())),
            "m" | "l" => {
                if let (Some(x), Some(y)) = (sf(&a[0])?, sf(&a[1])?) {
                    st.curpath.push(if op == "m" { Seg::M(x, y) } else { Seg::L(x, y) });
                }
            }
            "c" => {
                let mut v = [0.0; 6];
                for i in 0..6 {
                    match sf(&a[i])? {
                        Some(f) => v[i] = f,
                        None => return Ok(()),
                    }
                }
                st.curpath.push(Seg::C(v[0], v[1], v[2], v[3], v[4], v[5]));
            }
            "v" | "y" => {
                let mut v = [0.0; 4];
                for i in 0..4 {
                    match sf(&a[i])? {
                        Some(f) => v[i] = f,
                        None => return Ok(()),
                    }
                }
                st.curpath.push(if op == "v" { Seg::V(v[0], v[1], v[2], v[3]) } else { Seg::Y(v[0], v[1], v[2], v[3]) });
            }
            "h" => st.curpath.push(Seg::H),
            "re" => {
                let mut v = [0.0; 4];
                for i in 0..4 {
                    match sf(&a[i])? {
                        Some(f) => v[i] = f,
                        None => return Ok(()),
                    }
                }
                let (x, y, w, h) = (v[0], v[1], v[2], v[3]);
                st.curpath.push(Seg::M(x, y));
                st.curpath.push(Seg::L(x + w, y));
                st.curpath.push(Seg::L(x + w, y + h));
                st.curpath.push(Seg::L(x, y + h));
                st.curpath.push(Seg::H);
            }
            "S" | "f" | "f*" | "B" | "B*" => {
                let (stroke, fill, eo) = match op {
                    "S" => (true, false, false),
                    "f" => (false, true, false),
                    "f*" => (false, true, true),
                    "B" => (true, true, false),
                    _ => (true, true, true),
                };
                let path = std::mem::take(&mut st.curpath);
                self.paint_path(&st.gs, stroke, fill, eo, &path)?;
            }
            "s" | "b" | "b*" => {
                st.curpath.push(Seg::H);
                let (stroke, fill, eo) = match op {
                    "s" => (true, false, false),
                    "b" => (true, true, false),
                    _ => (true, true, true),
                };
                let path = std::mem::take(&mut st.curpath);
                self.paint_path(&st.gs, stroke, fill, eo, &path)?;
            }
            "F" | "W" | "W*" | "sh" | "BX" | "EX" | "BI" | "ID" | "ET" => {}
            "n" => st.curpath.clear(),
            "CS" | "cs" => {
                if let Obj::Name(n) = &a[0] {
                    if let Some(c) = st.csmap.get(&name_str(n)) {
                        if op == "CS" {
                            st.gs.scs = c.clone();
                        } else {
                            st.gs.ncs = c.clone();
                        }
                    }
                } else {
                    return bl("CS/cs operand not a name");
                }
            }
            "G" | "g" => {
                if let Some(g) = sf(&a[0])? {
                    let c = st.csmap.get("DeviceGray").cloned().ok_or(PErr::Bail("no DeviceGray".into()))?;
                    if op == "G" {
                        st.gs.scolor = Rc::new(Color::Num(g));
                        st.gs.scs = c;
                    } else {
                        st.gs.ncolor = Rc::new(Color::Num(g));
                        st.gs.ncs = c;
                    }
                }
            }
            "RG" | "rg" => {
                let mut v = vec![];
                for x in a.iter() {
                    match sf(x)? {
                        Some(f) => v.push(f),
                        None => return Ok(()),
                    }
                }
                let c = st.csmap.get("DeviceRGB").cloned().ok_or(PErr::Bail("no DeviceRGB".into()))?;
                if op == "RG" {
                    st.gs.scolor = Rc::new(Color::Seq(v));
                    st.gs.scs = c;
                } else {
                    st.gs.ncolor = Rc::new(Color::Seq(v));
                    st.gs.ncs = c;
                }
            }
            "K" | "k" => {
                let mut v = vec![];
                for x in a.iter() {
                    match sf(x)? {
                        Some(f) => v.push(f),
                        None => return Ok(()),
                    }
                }
                let c = st.csmap.get("DeviceCMYK").cloned().ok_or(PErr::Bail("no DeviceCMYK".into()))?;
                if op == "K" {
                    st.gs.scolor = Rc::new(Color::Seq(v));
                    st.gs.scs = c;
                } else {
                    st.gs.ncolor = Rc::new(Color::Seq(v));
                    st.gs.ncs = c;
                }
            }
            "SCN" | "scn" | "SC" | "sc" => {
                let stroke = op == "SCN" || op == "SC";
                let cs = if stroke { st.gs.scs.clone() } else { st.gs.ncs.clone() };
                if cs.n < 0 {
                    return bl("negative ncomponents");
                }
                let comps = Self::pop_n(st, cs.n as usize);
                if comps.len() as i64 != cs.n {
                    return Ok(());
                }
                let newc: Option<Color>;
                if &*cs.name != "Pattern" {
                    newc = self.parse_color_components(&comps)?.map(|v| v);
                } else if !comps.is_empty() {
                    match comps.last().unwrap() {
                        Obj::Name(n) => {
                            let pn = name_str(n);
                            if comps.len() == 1 {
                                newc = Some(Color::Name(Rc::from(pn.as_str())));
                            } else {
                                let base = self.parse_color_components(&comps[..comps.len() - 1])?;
                                match base {
                                    Some(Color::Num(f)) => newc = Some(Color::Pat(vec![f], Rc::from(pn.as_str()))),
                                    Some(Color::Seq(v)) => newc = Some(Color::Pat(v, Rc::from(pn.as_str()))),
                                    _ => newc = None,
                                }
                            }
                        }
                        _ => newc = None,
                    }
                } else {
                    newc = None;
                }
                if let Some(c) = newc {
                    if stroke {
                        st.gs.scolor = Rc::new(c);
                    } else {
                        st.gs.ncolor = Rc::new(c);
                    }
                }
            }
            "MP" | "DP" => {}
            "BMC" => {
                if self.actual.is_some() {
                    self.marks.push(None);
                }
            }
            "BDC" => {
                if self.actual.is_some() {
                    let ent = self.span_open(&a[1])?;
                    self.marks.push(ent);
                }
            }
            "EMC" => {
                if let Some(Some((text, glyphs, start))) = self.marks.pop() {
                    self.span_close(text, glyphs, start)?;
                }
            }
            "BT" => {
                st.ts.matrix = IDENT;
                st.ts.linematrix = (0.0, 0.0);
            }
            "Tc" => {
                if let Some(v) = sf(&a[0])? {
                    st.ts.charspace = v;
                }
            }
            "Tw" => {
                if let Some(v) = sf(&a[0])? {
                    st.ts.wordspace = v;
                }
            }
            "Tz" => {
                if let Some(v) = sf(&a[0])? {
                    st.ts.scaling = v;
                }
            }
            "TL" => {
                if let Some(v) = sf(&a[0])? {
                    st.ts.leading = -v;
                }
            }
            "Tf" => {
                let fname = match &a[0] {
                    Obj::Name(n) => name_str(n),
                    _ => return bl("Tf fontid not a name"),
                };
                match st.fontmap.get(&fname) {
                    Some(f) => st.ts.font = Some(f.clone()),
                    None => {
                        let empty = Rc::new(Dict::new());
                        st.ts.font = Some(self.fm.get_font(self.doc, None, &empty)?);
                    }
                }
                if let Some(v) = sf(&a[1])? {
                    st.ts.fontsize = v;
                }
            }
            "Tr" => match &a[0] {
                Obj::Int(i) => st.ts.render = *i,
                Obj::Real(f) => {
                    if !f.is_finite() {
                        return bl("Tr nonfinite");
                    }
                    st.ts.render = f.trunc() as i64;
                }
                Obj::Bool(_) | Obj::Str(_) => return bl("Tr bool/bytes"),
                _ => {}
            },
            "Ts" => {
                if let Some(v) = sf(&a[0])? {
                    st.ts.rise = v;
                }
            }
            "Td" | "TD" => {
                let tx = sf(&a[0])?;
                let ty = sf(&a[1])?;
                if let (Some(tx), Some(ty)) = (tx, ty) {
                    let m = st.ts.matrix;
                    let e_new = tx * m[0] + ty * m[2] + m[4];
                    let f_new = tx * m[1] + ty * m[3] + m[5];
                    st.ts.matrix = [m[0], m[1], m[2], m[3], e_new, f_new];
                }
                if op == "TD" {
                    if let Some(ty) = ty {
                        st.ts.leading = ty;
                    }
                }
                st.ts.linematrix = (0.0, 0.0);
            }
            "Tm" => {
                let mut v = [0.0; 6];
                for i in 0..6 {
                    match sf(&a[i])? {
                        Some(f) => v[i] = f,
                        None => return Ok(()),
                    }
                }
                st.ts.matrix = v;
                st.ts.linematrix = (0.0, 0.0);
            }
            "T*" => {
                self.t_a(st);
            }
            "TJ" => {
                let seq = match &a[0] {
                    Obj::Arr(l) => l.clone(),
                    _ => return bl("TJ operand not a list"),
                };
                self.do_tj(st, &seq)?;
            }
            "Tj" => {
                self.do_tj(st, std::slice::from_ref(&a[0]))?;
            }
            "'" => {
                self.t_a(st);
                self.do_tj(st, std::slice::from_ref(&a[0]))?;
            }
            "\"" => {
                if let Some(v) = sf(&a[0])? {
                    st.ts.wordspace = v;
                }
                if let Some(v) = sf(&a[1])? {
                    st.ts.charspace = v;
                }
                self.do_tj(st, std::slice::from_ref(&a[2]))?;
            }
            "EI" => {
                if let Obj::Stream(s) = &a[0] {
                    if s.attrs.has("W") && s.attrs.has("H") {
                        self.begin_figure([0.0, 0.0, 1.0, 1.0], IDENT)?;
                        self.render_image(s.clone())?;
                        self.figs.pop();
                    }
                }
            }
            "Do" => self.do_do(st, &a[0])?,
            _ => {}
        }
        Ok(())
    }

    fn span_open(&self, props: &Obj) -> R<Option<(String, Vec<(Rc<Font>, i64)>, usize)>> {
        if self.marks.iter().any(|m| m.is_some()) {
            return Ok(None);
        }
        let raw = match props {
            Obj::Dict(d) => match d.get("ActualText") {
                Some(v) => self.doc.resolve(v)?,
                None => return Ok(None),
            },
            _ => return Ok(None),
        };
        Ok(match raw {
            Obj::Str(s) => actualtext::span_text(&s).map(|t| (t, vec![], self.out.chars.len())),
            _ => None,
        })
    }

    fn span_close(&mut self, text: String, glyphs: Vec<(Rc<Font>, i64)>, start: usize) -> R<()> {
        let n = glyphs.len();
        if n == 0 || n > actualtext::MAX_GLYPHS || self.out.chars.len() != start + n {
            return Ok(());
        }
        let mut recs = Vec::with_capacity(n);
        for (f, cid) in &glyphs {
            recs.push(actualtext::glyph(f, *cid)?);
        }
        if let Some(spans) = self.collect.as_mut() {
            if glyphs.iter().all(|(f, _)| f.widths_str.is_empty() && self.fm.holds(f)) {
                spans.push(actualtext::Span { glyphs: recs, text });
            }
            return Ok(());
        }
        if let Some(learned) = &self.actual {
            if let Some(new) = actualtext::rewrite(&recs, &text, learned) {
                for (c, t) in self.out.chars[start..].iter_mut().zip(new) {
                    c.text = t;
                }
            }
        }
        Ok(())
    }

    fn t_a(&self, st: &mut IState) {
        let m = st.ts.matrix;
        st.ts.matrix = [m[0], m[1], m[2], m[3], st.ts.leading * m[2] + m[4], st.ts.leading * m[3] + m[5]];
        st.ts.linematrix = (0.0, 0.0);
    }

    fn parse_color_components(&self, comps: &[Obj]) -> R<Option<Color>> {
        match comps.len() {
            1 => Ok(sf(&comps[0])?.map(Color::Num)),
            3 | 4 => {
                let mut v = vec![];
                for x in comps {
                    match sf(x)? {
                        Some(f) => v.push(f),
                        None => return Ok(None),
                    }
                }
                Ok(Some(Color::Seq(v)))
            }
            _ => Ok(None),
        }
    }

    fn do_tj(&mut self, st: &mut IState, seq: &[Obj]) -> R<()> {
        let font = match &st.ts.font {
            Some(f) => f.clone(),
            None => return Ok(()),
        };
        let ts = &st.ts;
        let matrix = mult_matrix(&ts.matrix, &self.dev_ctm);
        let fontsize = ts.fontsize;
        let scaling = ts.scaling * 0.01;
        let charspace = ts.charspace * scaling;
        let mut wordspace = ts.wordspace * scaling;
        let rise = ts.rise;
        if font.is_multibyte() {
            wordspace = 0.0;
        }
        let dxscale = 0.001 * fontsize * scaling;
        if font.is_vertical() {
            return bl("vertical text");
        }
        let (mut x, y) = ts.linematrix;
        let mut needcharspace = false;
        let (a, b, c, d, e, f) = (matrix[0], matrix[1], matrix[2], matrix[3], matrix[4], matrix[5]);
        let descent = font.get_descent() * fontsize;
        let bt = descent + rise;
        let tp = bt + fontsize;
        let ncs_name: Rc<str> = st.gs.ncs.name.clone();
        let sc = st.gs.scolor.clone();
        let nc = st.gs.ncolor.clone();
        let render = st.ts.render;
        let fname: Rc<str> = font.name();
        let upr = a * d * scaling > 0.0 && b * c <= 0.0;
        for obj in seq.iter() {
            match obj {
                Obj::Int(i) => {
                    x -= (*i as f64) * dxscale;
                    needcharspace = true;
                }
                Obj::Real(r) => {
                    x -= *r * dxscale;
                    needcharspace = true;
                }
                Obj::Bool(_) => return bl("bool in TJ"),
                Obj::Str(bytes) => {
                    for cid in font.decode(bytes) {
                        if needcharspace {
                            x += charspace;
                        }
                        let (mut text, textwidth) = font.glyph(cid)?;
                        if let Some(learned) = self.actual.as_ref().filter(|l| !l.is_empty()) {
                            if let Some(t) = learned.get(&actualtext::key(&font, cid)) {
                                text = t.clone();
                            }
                        }
                        if let Some(span) = self.marks.iter_mut().find_map(|m| m.as_mut()) {
                            if span.1.len() <= actualtext::MAX_GLYPHS {
                                span.1.push((font.clone(), cid));
                            }
                        }
                        let m4 = x * a + y * c + e;
                        let m5 = x * b + y * d + f;
                        let adv = textwidth * fontsize * scaling;
                        let left1 = a * 0.0 + c * bt + m4;
                        let bottom1 = b * 0.0 + d * bt + m5;
                        let right1 = a * adv + c * bt + m4;
                        let bottom2 = b * adv + d * bt + m5;
                        let right2 = a * adv + c * tp + m4;
                        let top1 = b * adv + d * tp + m5;
                        let left2 = a * 0.0 + c * tp + m4;
                        let top2 = b * 0.0 + d * tp + m5;
                        let mut x0 = pymin(&[left1, left2, right1, right2]);
                        let mut y0 = pymin(&[bottom1, bottom2, top1, top2]);
                        let mut x1 = pymax(&[left1, left2, right1, right2]);
                        let mut y1 = pymax(&[bottom1, bottom2, top1, top2]);
                        if x1 < x0 {
                            std::mem::swap(&mut x0, &mut x1);
                        }
                        if y1 < y0 {
                            std::mem::swap(&mut y0, &mut y1);
                        }
                        let height = y1 - y0;
                        self.out.chars.push(Char { matrix: [a, b, c, d, m4, m5], fontname: fname.clone(), adv, upright: upr, y0, y1, x0, x1, width: x1 - x0, height, size: height, render, text, ncs: ncs_name.clone(), scolor: sc.clone(), ncolor: nc.clone() });
                        x += adv;
                        if cid == 32 && wordspace != 0.0 {
                            x += wordspace;
                        }
                        needcharspace = true;
                    }
                }
                _ => {}
            }
        }
        st.ts.linematrix = (x, y);
        Ok(())
    }

    fn paint_path(&mut self, gs: &GState, stroke: bool, fill: bool, evenodd: bool, path: &[Seg]) -> R<()> {
        let shape: Vec<u8> = path.iter().map(|s| s.op()).collect();
        if shape.first() != Some(&b'm') {
            return Ok(());
        }
        let nm = shape.iter().filter(|&&c| c == b'm').count();
        if nm > 1 {
            let mut i = 0;
            while i < shape.len() {
                if shape[i] == b'm' {
                    let mut j = i + 1;
                    while j < shape.len() && shape[j] != b'm' {
                        j += 1;
                    }
                    if j > i + 1 {
                        self.paint_path(gs, stroke, fill, evenodd, &path[i..j])?;
                    }
                    i = j;
                } else {
                    i += 1;
                }
            }
            return Ok(());
        }
        let ctm = self.dev_ctm;
        let first = path[0].last().unwrap();
        let mut pts: Vec<(f64, f64)> = Vec::with_capacity(path.len());
        for p in path.iter() {
            let (x, y) = match p.last() {
                Some(t) => t,
                None => first,
            };
            pts.push(apply_pt(&ctm, x, y));
        }
        let mut shape = shape;
        if shape.len() > 3 && shape[shape.len() - 2..] == [b'l', b'h'] && pts[pts.len() - 2] == pts[0] {
            let n = shape.len();
            shape.truncate(n - 2);
            shape.push(b'h');
            pts.pop();
        }
        let sh: &[u8] = &shape;
        let kind: PK;
        let ptsv: Vec<(f64, f64)>;
        if sh == b"mlh" || sh == b"ml" {
            kind = PK::Line;
            ptsv = vec![pts[0], pts[1]];
        } else if sh == b"mlllh" || sh == b"mllll" {
            if pts.len() != 5 {
                return bl("rect shape with wrong pts");
            }
            let ((x0, y0), (x1, y1), (x2, y2), (x3, y3)) = (pts[0], pts[1], pts[2], pts[3]);
            let is_closed_loop = pts[0] == pts[4];
            let sq = (x0 == x1 && y1 == y2 && x2 == x3 && y3 == y0) || (y0 == y1 && x1 == x2 && y2 == y3 && x3 == x0);
            if is_closed_loop && sq {
                kind = PK::Rect;
                let (bx0, by0, bx1, by1) = (pts[0].0, pts[0].1, pts[2].0, pts[2].1);
                ptsv = vec![(bx0, by0), (bx1, by0), (bx1, by1), (bx0, by1)];
            } else {
                kind = PK::Curve;
                ptsv = pts;
            }
        } else {
            kind = PK::Curve;
            ptsv = pts;
        }
        let (mut x0, mut y0, mut x1, mut y1) = (f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY);
        for &(x, y) in ptsv.iter() {
            if x < x0 {
                x0 = x;
            }
            if y < y0 {
                y0 = y;
            }
            if x > x1 {
                x1 = x;
            }
            if y > y1 {
                y1 = y;
            }
        }
        self.out.paths.push(PathObj { kind, x0, y0, x1, y1, pts: ptsv, linewidth: gs.linewidth, stroke, fill, evenodd, scolor: gs.scolor.clone(), ncolor: gs.ncolor.clone() });
        Ok(())
    }

    fn begin_figure(&mut self, bbox: [f64; 4], matrix: M6) -> R<()> {
        let m = mult_matrix(&matrix, &self.dev_ctm);
        let (x, y, w, h) = (bbox[0], bbox[1], bbox[2], bbox[3]);
        let rect = [x, y, x + w, y + h];
        self.figs.push(apply_rect(&m, rect));
        Ok(())
    }
    fn render_image(&mut self, stream: Rc<Stream>) -> R<()> {
        let b = *self.figs.last().ok_or(PErr::Bail("image outside figure".into()))?;
        self.out.images.push(ImageObj { x0: b[0], y0: b[1], x1: b[2], y1: b[3], stream });
        Ok(())
    }

    fn do_do(&mut self, st: &mut IState, arg: &Obj) -> R<()> {
        let xobjid = match arg {
            Obj::Name(n) => name_str(n),
            _ => return bl("Do operand not a name"),
        };
        let xo = match st.xobjmap.get(&xobjid) {
            Some(x) => x.clone(),
            None => return Ok(()),
        };
        let xobj = match self.doc.stream_value(&xo)? {
            Some(s) => s,
            None => return Ok(()),
        };
        let subtype = xobj.attrs.get("Subtype");
        if subtype.map_or(false, |s| s.is_name("Form")) && xobj.attrs.has("BBox") {
            let bbox = self.doc.list_value(xobj.attrs.get("BBox").unwrap())?;
            let matrix_l: Rc<Vec<Obj>> = match xobj.attrs.get("Matrix") {
                Some(m) => self.doc.list_value(m)?,
                None => Rc::new(vec![Obj::Int(1), Obj::Int(0), Obj::Int(0), Obj::Int(1), Obj::Int(0), Obj::Int(0)]),
            };
            if bbox.len() != 4 || matrix_l.len() != 6 {
                return bl("form BBox/Matrix length");
            }
            let num = |o: &Obj| -> R<f64> {
                match self.doc.resolve(o)? {
                    Obj::Int(i) => Ok(i as f64),
                    Obj::Real(f) => Ok(f),
                    _ => bl("form BBox/Matrix element not a number"),
                }
            };
            let mut bb = [0.0; 4];
            for i in 0..4 {
                bb[i] = num(&bbox[i])?;
            }
            let mut mm = [0.0; 6];
            for i in 0..6 {
                mm[i] = num(&matrix_l[i])?;
            }
            let xobjres = xobj.attrs.get("Resources");
            let truthy = match xobjres {
                None => false,
                Some(Obj::Null) => false,
                Some(Obj::Dict(d)) => d.len() > 0,
                Some(Obj::Arr(a)) => !a.is_empty(),
                Some(Obj::Int(i)) => *i != 0,
                Some(Obj::Str(s)) => !s.is_empty(),
                Some(_) => true,
            };
            let resources: Option<Rc<Dict>> = if truthy {
                Some(self.doc.dict_value(xobjres.unwrap())?)
            } else {
                st.resources.clone()
            };
            let mut pids = st.parent_ids.clone();
            pids.extend(st.stream_ids.iter().copied());
            self.begin_figure(bb, mm)?;
            let ctm2 = mult_matrix(&mm, &st.ctm);
            self.depth += 1;
            let r = self.render_contents(resources, vec![Obj::Stream(xobj.clone())], ctm2, pids);
            self.depth -= 1;
            r?;
            self.figs.pop();
        } else if subtype.map_or(false, |s| s.is_name("Image")) && xobj.attrs.has("Width") && xobj.attrs.has("Height") {
            self.begin_figure([0.0, 0.0, 1.0, 1.0], IDENT)?;
            self.render_image(xobj.clone())?;
            self.figs.pop();
        }
        Ok(())
    }
}

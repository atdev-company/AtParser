// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use crate::docbuild::{er, i16le, sl, u16le, u32le, utf16_replace, Er, R};
use std::collections::HashMap;

macro_rules! U {
    () => {
        er(Er::U, file!(), line!())
    };
}
macro_rules! F {
    () => {
        er(Er::F, file!(), line!())
    };
}
macro_rules! B {
    () => {
        er(Er::B, file!(), line!())
    };
}
pub(crate) use {B, F, U};

#[derive(Clone, Copy, Debug)]
pub struct Rec {
    pub ver: u8,
    pub inst: u16,
    pub ty: u16,
    pub len: usize,
    pub body: usize,
}
impl Rec {
    pub fn data<'a>(&self, d: &'a [u8]) -> &'a [u8] {
        sl(d, self.body, self.body + self.len)
    }
    pub fn children(&self, d: &[u8]) -> R<Vec<Rec>> {
        parse_records(d, self.body, self.body + self.len)
    }
    pub fn find(&self, d: &[u8], ty: u16) -> R<Option<Rec>> {
        Ok(self.children(d)?.into_iter().find(|k| k.ty == ty))
    }
    pub fn u32at(&self, d: &[u8], off: usize) -> R<u32> {
        u32le(d, self.body + off)
    }
}
pub fn parse_records(d: &[u8], start: usize, end: usize) -> R<Vec<Rec>> {
    let mut out = Vec::new();
    let mut i = start;
    while i < end {
        if i + 8 > end {
            return Err(U!());
        }
        let vi = u16le(d, i)?;
        let ty = u16le(d, i + 2)?;
        let ln = u32le(d, i + 4)? as usize;
        let body = i + 8;
        if body + ln > end {
            return Err(U!());
        }
        out.push(Rec { ver: (vi & 15) as u8, inst: vi >> 4, ty, len: ln, body });
        i = body + ln;
    }
    Ok(out)
}

pub enum Pics {
    Mat(Vec<u8>),
    Lazy(crate::pptcfb::LazyStream),
}
pub struct Deck<'a> {
    pub d: std::borrow::Cow<'a, [u8]>,
    pub pics: Option<Pics>,
    raw: &'a [u8],
    pub summary: Option<Vec<u8>>,
    starts: Vec<usize>,
    persist: HashMap<u32, u32>,
    pub doc_ref: u32,
}
impl<'a> Deck<'a> {
    pub fn new(raw: &'a [u8]) -> R<Deck<'a>> {
        let want: Vec<String> = ["PowerPoint Document", "Current User", "Pictures", "SummaryInformation", "\x05SummaryInformation"].iter().map(|s| s.to_string()).collect();
        let (st, mut lz) = crate::pptcfb::cfb_streams_lazy(raw, &want, &["Pictures", "PowerPoint Document"]).map_err(|_| U!())?;
        let mut m: HashMap<String, Vec<u8>> = st.into_iter().collect();
        let d: std::borrow::Cow<'a, [u8]> = match lz.iter().position(|(n, _)| n == "PowerPoint Document") {
            Some(i) => {
                let (_, l) = lz.remove(i);
                match l.contiguous() {
                    Some(o) => std::borrow::Cow::Borrowed(raw.get(o..o.checked_add(l.size).ok_or(U!())?).ok_or(U!())?),
                    None => std::borrow::Cow::Owned(l.get(raw, 0, l.size).ok_or(U!())?),
                }
            }
            None => std::borrow::Cow::Owned(m.remove("PowerPoint Document").ok_or(U!())?),
        };
        let cu = m.remove("Current User").ok_or(U!())?;
        if cu.len() < 20 {
            return Err(U!());
        }
        if u32le(&cu, 12)? != 0xE391C05F {
            return Err(U!());
        }
        let off_edit = u32le(&cu, 16)? as usize;
        let mut starts = Vec::new();
        let mut i = 0usize;
        while i < d.len() {
            if i + 8 > d.len() {
                return Err(U!());
            }
            starts.push(i);
            i += 8 + u32le(&d, i + 4)? as usize;
        }
        if i != d.len() {
            return Err(U!());
        }
        let mut dk = Deck { d, pics: match (m.remove("Pictures"), lz.pop()) {
            (Some(v), _) => Some(Pics::Mat(v)),
            (None, Some((_, l))) => Some(Pics::Lazy(l)),
            _ => None,
        },
            raw, summary: m.remove("\x05SummaryInformation"), starts, persist: HashMap::new(), doc_ref: 0 };
        let mut seen: Vec<usize> = Vec::new();
        let mut off = off_edit;
        let mut first = true;
        let n = dk.d.len();
        loop {
            if seen.contains(&off) || off + 8 > n || dk.starts.binary_search(&off).is_err() {
                return Err(U!());
            }
            seen.push(off);
            let ty = u16le(&dk.d, off + 2)?;
            let ln = u32le(&dk.d, off + 4)? as usize;
            if ty != 0x0FF5 || ln < 28 || off + 8 + ln > n {
                return Err(U!());
            }
            let b = off + 8;
            let off_last = u32le(&dk.d, b + 8)? as usize;
            let off_pd = u32le(&dk.d, b + 12)? as usize;
            let doc_ref = u32le(&dk.d, b + 16)?;
            if ln > 32 {
                return Err(U!());
            }
            if first {
                dk.doc_ref = doc_ref;
                first = false;
            }
            if off_pd + 8 > n || dk.starts.binary_search(&off_pd).is_err() {
                return Err(U!());
            }
            let ty2 = u16le(&dk.d, off_pd + 2)?;
            let ln2 = u32le(&dk.d, off_pd + 4)? as usize;
            if ty2 != 0x1772 || off_pd + 8 + ln2 > n {
                return Err(U!());
            }
            let mut p = off_pd + 8;
            let end = p + ln2;
            while p < end {
                if p + 4 > end {
                    return Err(U!());
                }
                let w = u32le(&dk.d, p)?;
                let (pid, cnt) = (w & 0xFFFFF, (w >> 20) as usize);
                p += 4;
                if p + 4 * cnt > end {
                    return Err(U!());
                }
                for k in 0..cnt {
                    let v = u32le(&dk.d, p + 4 * k)?;
                    dk.persist.entry(pid + k as u32).or_insert(v);
                }
                p += 4 * cnt;
            }
            if off_last == 0 {
                break;
            }
            off = off_last;
        }
        Ok(dk)
    }
    pub fn record_at_persist(&self, pid: u32) -> R<Rec> {
        let off = *self.persist.get(&pid).ok_or(U!())? as usize;
        if off + 8 > self.d.len() || self.starts.binary_search(&off).is_err() {
            return Err(U!());
        }
        let vi = u16le(&self.d, off)?;
        let ty = u16le(&self.d, off + 2)?;
        let ln = u32le(&self.d, off + 4)? as usize;
        if off + 8 + ln > self.d.len() {
            return Err(U!());
        }
        Ok(Rec { ver: (vi & 15) as u8, inst: vi >> 4, ty, len: ln, body: off + 8 })
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Prop {
    I(u32),
    B(u32),
    C(u32),
}
impl Prop {
    pub fn int(&self) -> Option<u32> {
        match self {
            Prop::I(v) => Some(*v),
            _ => None,
        }
    }
}
#[derive(Default, Clone)]
pub struct Shape {
    pub grp_kind: bool,
    pub sptype: u16,
    pub props: crate::tir::rx::FxMap<u16, Prop>,
    pub cplx: crate::tir::rx::FxMap<u16, Vec<u8>>,
    pub anchor: Option<[i32; 4]>,
    pub child_anchor: Option<[i32; 4]>,
    pub text: Option<Rec>,
    pub kids: Vec<Shape>,
    pub grp: Option<Vec<u8>>,
    pub clientdata: Vec<Rec>,
    pub hasfsp: bool,
    pub tabflag: bool,
}
pub fn parse_fopt(d: &[u8], r: &Rec, props: &mut crate::tir::rx::FxMap<u16, Prop>, cplx: &mut crate::tir::rx::FxMap<u16, Vec<u8>>) -> R<()> {
    let mut p = r.body;
    let n = r.inst as usize;
    let end = r.body + r.len;
    if p + 6 * n > end {
        return Err(U!());
    }
    props.reserve(n);
    let mut order: Vec<(u16, u32)> = Vec::new();
    for _ in 0..n {
        let pid = u16le(d, p)?;
        let val = u32le(d, p + 2)?;
        p += 6;
        let base = pid & 0x3FFF;
        if pid & 0x8000 != 0 {
            order.push((base, val));
            props.insert(base, Prop::C(val));
        } else {
            props.insert(base, if pid & 0x4000 != 0 { Prop::B(val) } else { Prop::I(val) });
        }
    }
    for (base, ln) in order {
        let ln = ln as usize;
        if p + ln > end {
            return Err(U!());
        }
        cplx.insert(base, sl(d, p, p + ln).to_vec());
        p += ln;
    }
    Ok(())
}
pub fn parse_drawing(d: &[u8], rec: &Rec) -> R<Shape> {
    let dg = rec.find(d, 0xF002)?.ok_or(U!())?;
    let grp = dg.find(d, 0xF003)?.ok_or(U!())?;
    let root = parse_spgr(d, &grp, 0)?;
    Ok(root)
}
fn parse_spgr(d: &[u8], rec: &Rec, depth: u32) -> R<Shape> {
    if depth > 150 {
        return Err(B!());
    }
    let mut g = Shape { grp_kind: true, ..Default::default() };
    for k in rec.children(d)? {
        if k.ty == 0xF003 {
            g.kids.push(parse_spgr(d, &k, depth + 1)?);
        } else if k.ty == 0xF004 {
            g.kids.push(parse_spcont(d, &k)?);
        }
    }
    Ok(g)
}
fn parse_spcont(d: &[u8], rec: &Rec) -> R<Shape> {
    let mut s = Shape::default();
    for k in rec.children(d)? {
        match k.ty {
            0xF00A => {
                u32le(d, k.body)?;
                u32le(d, k.body + 4)?;
                s.sptype = k.inst;
                s.hasfsp = true;
            }
            0xF00B => {
                parse_fopt(d, &k, &mut s.props, &mut s.cplx)?;
            }
            0xF121 | 0xF122 => {
                let mut props = Default::default();
                let mut cplx = Default::default();
                if parse_fopt(d, &k, &mut props, &mut cplx).is_ok() {
                    let props: crate::tir::rx::FxMap<u16, Prop> = props;
                    if let Some(p) = props.get(&0x39F) {
                        s.tabflag = match p {
                            Prop::I(v) | Prop::B(v) | Prop::C(v) => v & 1 != 0,
                        };
                    }
                }
            }
            0xF010 => {
                let dd = k.data(d);
                if dd.len() == 8 {
                    let g = |o: usize| i16le(dd, o).map(|v| v as i32);
                    let (top, left, right, bottom) = (g(0)?, g(2)?, g(4)?, g(6)?);
                    s.anchor = Some([left, top, right, bottom]);
                } else if dd.len() == 16 {
                    let g = |o: usize| u32le(dd, o).map(|v| v as i32);
                    let (top, left, right, bottom) = (g(0)?, g(4)?, g(8)?, g(12)?);
                    s.anchor = Some([left, top, right, bottom]);
                } else {
                    return Err(U!());
                }
            }
            0xF00F => {
                let dd = k.data(d);
                if dd.len() != 16 {
                    return Err(U!());
                }
                let g = |o: usize| u32le(dd, o).map(|v| v as i32);
                s.child_anchor = Some([g(0)?, g(4)?, g(8)?, g(12)?]);
            }
            0xF00D => s.text = Some(k),
            0xF011 => s.clientdata = if k.ver == 15 { k.children(d)? } else { vec![] },
            0xF009 => s.grp = Some(k.data(d).to_vec()),
            _ => {}
        }
    }
    Ok(s)
}

#[derive(Clone, Default, Debug)]
pub struct Pf {
    pub m: Option<u32>,
    pub bflags: Option<u32>,
    pub bm: Option<u32>,
    pub bchar: Option<u32>,
    pub bfont: Option<u32>,
    pub align: Option<u32>,
    pub lsp: Option<i32>,
    pub spb: Option<i32>,
    pub left: Option<u32>,
    pub indent: Option<u32>,
}
#[derive(Clone, Default, Debug)]
pub struct Cf {
    pub m: Option<u32>,
    pub style: Option<u32>,
    pub sm: Option<u32>,
    pub font: Option<u32>,
    pub size: Option<u32>,
    pub pos: Option<i32>,
}
fn rd16(d: &[u8], pos: &mut usize, end: usize, signed: bool) -> R<i32> {
    if *pos + 2 > end {
        return Err(U!());
    }
    let v = if signed { i16le(d, *pos)? as i32 } else { u16le(d, *pos)? as i32 };
    *pos += 2;
    Ok(v)
}
pub fn parse_pf(d: &[u8], mut pos: usize, end: usize) -> R<(Pf, usize)> {
    if pos + 4 > end {
        return Err(U!());
    }
    let m = u32le(d, pos)?;
    pos += 4;
    if m & ((1 << 9) | (1 << 22) | (1 << 23) | (1 << 24) | (1 << 25) | 0xFC000000) != 0 {
        return Err(U!());
    }
    let mut o = Pf { m: Some(m), ..Default::default() };
    if m & 0xF != 0 {
        o.bflags = Some(rd16(d, &mut pos, end, false)? as u32);
    }
    if m & (1 << 7) != 0 {
        o.bchar = Some(rd16(d, &mut pos, end, false)? as u32);
    }
    if m & (1 << 4) != 0 {
        o.bfont = Some(rd16(d, &mut pos, end, false)? as u32);
    }
    if m & (1 << 6) != 0 {
        rd16(d, &mut pos, end, true)?;
    }
    if m & (1 << 5) != 0 {
        if pos + 4 > end {
            return Err(U!());
        }
        pos += 4;
    }
    if m & (1 << 11) != 0 {
        o.align = Some(rd16(d, &mut pos, end, false)? as u32);
    }
    if m & (1 << 12) != 0 {
        o.lsp = Some(rd16(d, &mut pos, end, true)?);
    }
    if m & (1 << 13) != 0 {
        o.spb = Some(rd16(d, &mut pos, end, true)?);
    }
    if m & (1 << 14) != 0 {
        rd16(d, &mut pos, end, true)?;
    }
    if m & (1 << 8) != 0 {
        o.left = Some(rd16(d, &mut pos, end, false)? as u32);
    }
    if m & (1 << 10) != 0 {
        o.indent = Some(rd16(d, &mut pos, end, false)? as u32);
    }
    if m & (1 << 15) != 0 {
        rd16(d, &mut pos, end, false)?;
    }
    if m & (1 << 20) != 0 {
        let n = rd16(d, &mut pos, end, false)? as usize;
        if pos + 4 * n > end {
            return Err(U!());
        }
        for i in 0..n {
            u32le(d, pos + 4 * i)?;
        }
        pos += 4 * n;
    }
    if m & (1 << 16) != 0 {
        rd16(d, &mut pos, end, false)?;
    }
    if m & ((1 << 17) | (1 << 18) | (1 << 19)) != 0 {
        rd16(d, &mut pos, end, false)?;
    }
    if m & (1 << 21) != 0 {
        rd16(d, &mut pos, end, false)?;
    }
    Ok((o, pos))
}
pub fn parse_cf(d: &[u8], mut pos: usize, end: usize) -> R<(Cf, usize)> {
    if pos + 4 > end {
        return Err(U!());
    }
    let m = u32le(d, pos)?;
    pos += 4;
    if m & ((1 << 20) | (1 << 24) | (1 << 25) | (1 << 26) | 0xF8000000) != 0 {
        return Err(U!());
    }
    let mut o = Cf { m: Some(m), ..Default::default() };
    if m & 0xFFFF != 0 {
        o.style = Some(rd16(d, &mut pos, end, false)? as u32);
    }
    if m & (1 << 16) != 0 {
        o.font = Some(rd16(d, &mut pos, end, false)? as u32);
    }
    if m & (1 << 21) != 0 {
        rd16(d, &mut pos, end, false)?;
    }
    if m & (1 << 22) != 0 {
        rd16(d, &mut pos, end, false)?;
    }
    if m & (1 << 23) != 0 {
        rd16(d, &mut pos, end, false)?;
    }
    if m & (1 << 17) != 0 {
        o.size = Some(rd16(d, &mut pos, end, false)? as u32);
    }
    if m & (1 << 18) != 0 {
        if pos + 4 > end {
            return Err(U!());
        }
        pos += 4;
    }
    if m & (1 << 19) != 0 {
        o.pos = Some(rd16(d, &mut pos, end, true)?);
    }
    Ok((o, pos))
}
pub fn merge_pf(base: &mut Pf, add: &Pf) {
    let m = add.m;
    if let Some(v) = add.bflags {
        let bm = match m {
            Some(m) => m & 0xF,
            None => add.bm.unwrap_or(0xF),
        };
        base.bflags = Some((base.bflags.unwrap_or(0) & !bm) | (v & bm));
        base.bm = Some(base.bm.unwrap_or(0) | bm);
    }
    macro_rules! cp {
        ($f:ident) => {
            if add.$f.is_some() {
                base.$f = add.$f;
            }
        };
    }
    cp!(bchar);
    cp!(bfont);
    cp!(align);
    cp!(lsp);
    cp!(spb);
    cp!(left);
    cp!(indent);
}
pub fn merge_cf(base: &mut Cf, add: &Cf) {
    let m = add.m;
    if let Some(v) = add.style {
        let sm = match m {
            Some(m) => m & 0xFFFF,
            None => add.sm.unwrap_or(0xFFFF),
        };
        base.style = Some((base.style.unwrap_or(0) & !sm) | (v & sm));
        base.sm = Some(base.sm.unwrap_or(0) | sm);
    }
    macro_rules! cp {
        ($f:ident) => {
            if add.$f.is_some() {
                base.$f = add.$f;
            }
        };
    }
    cp!(font);
    cp!(size);
    cp!(pos);
}
pub type Levels = Vec<(Pf, Cf)>;
pub fn parse_master_style(d: &[u8], rec: &Rec) -> R<Levels> {
    let end = rec.body + rec.len;
    let mut pos = rec.body;
    if rec.len < 2 {
        return Err(U!());
    }
    let n = u16le(d, pos)? as usize;
    pos += 2;
    if n > 5 {
        return Err(U!());
    }
    let mut out = Vec::new();
    for _ in 0..n {
        if rec.inst >= 5 {
            pos += 2;
        }
        let (pf, p2) = parse_pf(d, pos, end)?;
        let (cf, p3) = parse_cf(d, p2, end)?;
        pos = p3;
        out.push((pf, cf));
    }
    if pos != end {
        return Err(U!());
    }
    Ok(out)
}

#[derive(Clone, Default)]
pub struct TextObj {
    pub ttype: Option<u32>,
    pub text: Vec<char>,
    pub pf: Option<Vec<(i64, u32, Pf)>>,
    pub cf: Option<Vec<(i64, Cf)>>,
    pub ruler: Option<Rec>,
    pub fields: Vec<(u16, i64)>,
    pub ilinks: Vec<Option<u32>>,
    pub iranges: Vec<Option<(u32, u32)>>,
    pub has_style: Option<Rec>,
}
pub fn utf16_strict(b: &[u8]) -> R<Vec<char>> {
    let n = b.len() / 2;
    let units: Vec<u16> = (0..n).map(|i| u16::from_le_bytes([b[2 * i], b[2 * i + 1]])).collect();
    let mut out = Vec::with_capacity(n);
    for r in char::decode_utf16(units.into_iter()) {
        match r {
            Ok(c) => out.push(c),
            Err(_) => return Err(F!()),
        }
    }
    if b.len() % 2 == 1 {
        return Err(F!());
    }
    Ok(out)
}
const CP1252: [u32; 32] = [
    0x20AC, 0, 0x201A, 0x0192, 0x201E, 0x2026, 0x2020, 0x2021, 0x02C6, 0x2030, 0x0160, 0x2039, 0x0152, 0, 0x017D, 0, 0, 0x2018, 0x2019, 0x201C, 0x201D, 0x2022, 0x2013, 0x2014, 0x02DC, 0x2122,
    0x0161, 0x203A, 0x0153, 0, 0x017E, 0x0178,
];
pub fn cp1252_strict(b: &[u8]) -> Option<Vec<char>> {
    let mut o = Vec::with_capacity(b.len());
    for &c in b {
        if (0x80..0xA0).contains(&c) {
            let v = CP1252[(c - 0x80) as usize];
            if v == 0 {
                return None;
            }
            o.push(char::from_u32(v)?);
        } else {
            o.push(c as char);
        }
    }
    Some(o)
}
pub fn parse_text(d: &[u8], recs: &[Rec]) -> R<TextObj> {
    let mut t = TextObj::default();
    for k in recs {
        match k.ty {
            3999 => {
                if k.len != 4 {
                    return Err(U!());
                }
                t.ttype = Some(u32le(d, k.body)?);
            }
            4000 => {
                if k.len % 2 != 0 {
                    return Err(U!());
                }
                t.text = utf16_strict(k.data(d))?;
            }
            4008 => {
                let b = k.data(d);
                t.text = match cp1252_strict(b) {
                    Some(v) => v,
                    None => b.iter().map(|&c| c as char).collect(),
                };
            }
            4001 => {
                if t.has_style.is_none() {
                    t.has_style = Some(*k);
                }
            }
            4006 => t.ruler = Some(*k),
            4056 | 4087 | 4088 | 4089 | 4090 => {
                t.fields.push((k.ty, if k.len >= 4 { u32le(d, k.body)? as i64 } else { -1 }));
            }
            4082 => {
                let ia = if k.ver == 15 { k.children(d)?.into_iter().find(|x| x.ty == 4083) } else { None };
                t.ilinks.push(match ia {
                    Some(ia) if ia.len >= 12 => Some(u32le(d, ia.body + 4)?),
                    _ => None,
                });
            }
            4063 => t.iranges.push(if k.len >= 8 { Some((u32le(d, k.body)?, u32le(d, k.body + 4)?)) } else { None }),
            _ => {}
        }
    }
    Ok(t)
}
pub fn parse_styletext(d: &[u8], t: &mut TextObj) -> R<()> {
    let k = match t.has_style {
        Some(k) => k,
        None => return Ok(()),
    };
    let (mut pos, end) = (k.body, k.body + k.len);
    let total = t.text.len() as i64 + 1;
    let mut pf = Vec::new();
    let mut acc = 0i64;
    while acc < total {
        if pos + 6 > end {
            return Err(U!());
        }
        let cnt = u32le(d, pos)? as i64;
        let lvl = u16le(d, pos + 4)? as u32;
        pos += 6;
        let (o, p2) = parse_pf(d, pos, end)?;
        pos = p2;
        if cnt == 0 {
            return Err(U!());
        }
        pf.push((cnt, lvl, o));
        acc += cnt;
    }
    if acc != total {
        return Err(U!());
    }
    let mut cf = Vec::new();
    acc = 0;
    while acc < total {
        if pos + 4 > end {
            return Err(U!());
        }
        let cnt = u32le(d, pos)? as i64;
        pos += 4;
        let (o, p2) = parse_cf(d, pos, end)?;
        pos = p2;
        if cnt == 0 {
            return Err(U!());
        }
        cf.push((cnt, o));
        acc += cnt;
    }
    if acc != total || pos != end {
        return Err(U!());
    }
    t.pf = Some(pf);
    t.cf = Some(cf);
    Ok(())
}
#[derive(Default, Clone, Debug)]
pub struct Ruler {
    pub left: HashMap<u32, u32>,
    pub indent: HashMap<u32, u32>,
}
pub fn parse_ruler(d: &[u8], rec: &Rec) -> R<Ruler> {
    let (mut pos, end) = (rec.body, rec.body + rec.len);
    if rec.len < 4 {
        return Err(U!());
    }
    let m = u32le(d, pos)?;
    pos += 4;
    if m & !0x1FFF != 0 {
        return Err(U!());
    }
    let mut out = Ruler::default();
    if m & 2 != 0 {
        rd16(d, &mut pos, end, false)?;
    }
    if m & 1 != 0 {
        rd16(d, &mut pos, end, false)?;
    }
    if m & 4 != 0 {
        let n = rd16(d, &mut pos, end, false)? as usize;
        if pos + 4 * n > end {
            return Err(U!());
        }
        pos += 4 * n;
    }
    for i in 0..5u32 {
        if m & (1 << (3 + i)) != 0 {
            let v = rd16(d, &mut pos, end, false)? as u32;
            out.left.insert(i, v);
        }
        if m & (1 << (8 + i)) != 0 {
            let v = rd16(d, &mut pos, end, false)? as u32;
            out.indent.insert(i, v);
        }
    }
    if pos != end {
        return Err(U!());
    }
    Ok(out)
}
#[derive(Clone, Debug, Default)]
pub struct Sp9 {
    pub auto: Option<u32>,
    pub start: u32,
    pub noscheme: bool,
}
pub fn parse_sp9(d: &[u8], rec: &Rec) -> R<Vec<Sp9>> {
    let (mut pos, end) = (rec.body, rec.body + rec.len);
    let mut out = Vec::new();
    while pos < end {
        if pos + 4 > end {
            return Err(U!());
        }
        let m = u32le(d, pos)?;
        pos += 4;
        if m & !((1 << 23) | (1 << 24) | (1 << 25)) != 0 {
            return Err(U!());
        }
        let mut e = Sp9 { auto: None, start: 1, noscheme: false };
        if m & (1 << 23) != 0 {
            if pos + 2 > end {
                return Err(U!());
            }
            pos += 2;
        }
        let mut has_auto = 0;
        if m & (1 << 25) != 0 {
            if pos + 2 > end {
                return Err(U!());
            }
            has_auto = u16le(d, pos)?;
            pos += 2;
        }
        if m & (1 << 24) != 0 {
            if pos + 4 > end {
                return Err(U!());
            }
            let (scheme, start) = (u16le(d, pos)? as u32, u16le(d, pos + 2)? as u32);
            pos += 4;
            if has_auto != 0 {
                e.auto = Some(scheme);
                e.start = start;
            }
        } else if has_auto != 0 {
            e.noscheme = true;
        }
        if pos + 8 > end {
            return Err(U!());
        }
        let cm = u32le(d, pos)?;
        pos += 4;
        if cm & !0x100000 != 0 {
            return Ok(out);
        }
        if cm & 0x100000 != 0 {
            pos += 4;
        }
        if pos + 4 > end {
            return Err(U!());
        }
        let sm = u32le(d, pos)?;
        pos += 4;
        if sm != 0 {
            return Ok(out);
        }
        out.push(e);
    }
    Ok(out)
}
pub fn tagged_records(d: &[u8], prog: &Rec, want: u16) -> R<Vec<Rec>> {
    fn walk(d: &[u8], r: &Rec, want: u16, out: &mut Vec<Rec>, depth: u32) -> R<()> {
        if depth > 150 {
            return Err(B!());
        }
        for k in parse_records(d, r.body, r.body + r.len)? {
            if k.ty == want {
                out.push(k);
            }
            if k.ver == 15 || k.ty == 5003 {
                walk(d, &k, want, out, depth + 1)?;
            }
        }
        Ok(())
    }
    let mut out = Vec::new();
    walk(d, prog, want, &mut out, 0)?;
    Ok(out)
}

pub struct Slide {
    pub slide_id: u32,
    pub master_ref: Option<u32>,
    pub notes_ref: Option<u32>,
    pub hidden: bool,
    pub rec: Rec,
    pub drawing: Option<Rec>,
    pub texts: Vec<TextObj>,
    pub satflags: Option<u32>,
}
pub struct Model<'a> {
    pub deck: Deck<'a>,
    pub slide_size: (i32, i32),
    pub fonts: Vec<Rec>,
    pub env_styles: HashMap<u16, Levels>,
    pub slides: Vec<Slide>,
    pub masters: HashMap<u32, (Rec, Vec<TextObj>)>,
    pub pf9: HashMap<(u32, u32), Vec<Sp9>>,
    pub exobjs: HashMap<u32, ExObj>,
    pub hlinks: HashMap<u32, HashMap<u16, String>>,
    pub blips: Vec<Option<(&'static str, [u8; 16])>>,
    pub notes: HashMap<u32, (Rec, Vec<TextObj>)>,
}
#[derive(Clone, Copy)]
pub struct ExObj {
    pub kind: u16,
    pub sub: u32,
    pub persist: u32,
}
struct Group {
    pid: u32,
    sid: u32,
    flags: u32,
    atoms: Vec<Rec>,
}
fn slwt_groups(d: &[u8], rec: &Rec) -> R<Vec<Group>> {
    let mut out: Vec<Group> = Vec::new();
    let mut cur: Option<Group> = None;
    for k in rec.children(d)? {
        if k.ty == 1011 {
            if let Some(c) = cur.take() {
                out.push(c);
            }
            if k.len != 20 {
                return Err(U!());
            }
            let (pid, flags, _ct, sid) = (u32le(d, k.body)?, u32le(d, k.body + 4)?, u32le(d, k.body + 8)?, u32le(d, k.body + 12)?);
            cur = Some(Group { pid, sid, flags, atoms: vec![] });
        } else {
            match cur.as_mut() {
                None => return Err(U!()),
                Some(c) => c.atoms.push(k),
            }
        }
    }
    if let Some(c) = cur.take() {
        out.push(c);
    }
    Ok(out)
}
fn split_texts(d: &[u8], atoms: &[Rec]) -> R<Vec<TextObj>> {
    let mut groups: Vec<Vec<Rec>> = Vec::new();
    for k in atoms {
        if k.ty == 3999 {
            groups.push(vec![*k]);
        } else if let Some(g) = groups.last_mut() {
            g.push(*k);
        } else {
            return Err(U!());
        }
    }
    let mut out = Vec::new();
    for g in groups {
        let mut t = parse_text(d, &g)?;
        parse_styletext(d, &mut t)?;
        out.push(t);
    }
    Ok(out)
}
fn blip_ext(t: u16) -> Option<&'static str> {
    Some(match t {
        0xF01A => "emf",
        0xF01B => "wmf",
        0xF01C => "pict",
        0xF01D => "jpeg",
        0xF01E => "png",
        0xF01F => "bmp",
        0xF029 => "tiff",
        0xF02A => "jpeg",
        _ => return None,
    })
}
fn parse_bstore(dk: &Deck, doc: &Rec) -> R<Vec<Option<(&'static str, [u8; 16])>>> {
    let d = &dk.d;
    let mut out = Vec::new();
    for kk in doc.children(d)? {
        if kk.ty != 1035 {
            continue;
        }
        let r: R<bool> = (|| {
            let dgg = kk.find(d, 0xF000)?;
            let bs = match dgg {
                Some(g) => g.find(d, 0xF001)?,
                None => None,
            };
            let bs = match bs {
                Some(b) => b,
                None => return Ok(true),
            };
            for b in bs.children(d)? {
                if b.ty != 0xF007 || b.len < 36 {
                    out.push(None);
                    continue;
                }
                let dd = b.data(d);
                let mut uid = [0u8; 16];
                uid.copy_from_slice(&dd[2..18]);
                let fo = u32le(dd, 28)? as usize;
                let mut typ: Option<u16> = None;
                if dd.len() >= 44 {
                    typ = Some(u16le(dd, 38)?);
                } else if let Some(p) = &dk.pics {
                    match p {
                        Pics::Mat(p) => {
                            if fo + 8 <= p.len() {
                                typ = Some(u16le(p, fo + 2)?);
                            }
                        }
                        Pics::Lazy(l) => {
                            if fo + 8 <= l.size {
                                let raw = dk.raw;
                                let b = l.get(raw, fo + 2, 2).ok_or(F!())?;
                                typ = Some(u16::from_le_bytes([b[0], b[1]]));
                            }
                        }
                    }
                }
                let mut ext = typ.and_then(blip_ext);
                if ext.is_none() {
                    ext = match dd[0] {
                        2 => Some("emf"),
                        3 => Some("wmf"),
                        4 => Some("pict"),
                        5 => Some("jpeg"),
                        6 => Some("png"),
                        7 => Some("bmp"),
                        17 => Some("tiff"),
                        18 => Some("jpeg"),
                        _ => None,
                    };
                }
                out.push(ext.map(|e| (e, uid)));
            }
            Ok(false)
        })();
        match r {
            Ok(true) => return Ok(out),
            Ok(false) => {}
            Err(Er::U) => return Ok(out),
            Err(e) => return Err(e),
        }
    }
    Ok(out)
}
pub fn build_model(raw: &[u8]) -> R<Model<'_>> {
    let dk = Deck::new(raw)?;
    let d = &dk.d;
    let doc = dk.record_at_persist(dk.doc_ref)?;
    if doc.ty != 1000 {
        return Err(U!());
    }
    let kids = doc.children(d)?;
    let da = kids.iter().find(|k| k.ty == 1001).ok_or(U!())?;
    if da.len != 40 {
        return Err(U!());
    }
    let sx = u32le(d, da.body)? as i32;
    let sy = u32le(d, da.body + 4)? as i32;
    let mut fonts = Vec::new();
    let mut env_styles = HashMap::new();
    if let Some(env) = kids.iter().find(|k| k.ty == 1010) {
        for k in env.children(d)? {
            if k.ty == 2005 {
                fonts = k.children(d)?.into_iter().filter(|x| x.ty == 4023).collect();
            } else if k.ty == 4003 {
                env_styles.insert(k.inst, parse_master_style(d, &k)?);
            }
        }
    }
    let mut lists: HashMap<u16, Vec<Group>> = HashMap::new();
    for k in &kids {
        if k.ty == 4080 {
            lists.insert(k.inst, slwt_groups(d, k)?);
        }
    }
    let mut slides = Vec::new();
    let mut masters = HashMap::new();
    if let Some(g0) = lists.get(&0) {
        for g in g0 {
            let texts = split_texts(d, &g.atoms)?;
            let rec = dk.record_at_persist(g.pid)?;
            if rec.ty != 1006 {
                return Err(U!());
            }
            slides.push(Slide { slide_id: g.sid, master_ref: None, notes_ref: None, hidden: false, rec, drawing: None, texts, satflags: None });
        }
    }
    if let Some(g1) = lists.get(&1) {
        for g in g1 {
            let rec = dk.record_at_persist(g.pid)?;
            if rec.ty != 1016 && rec.ty != 1006 {
                return Err(U!());
            }
            let t = split_texts(d, &g.atoms)?;
            masters.insert(g.sid, (rec, t));
        }
    }
    let mut pf9 = HashMap::new();
    for k in &kids {
        if k.ty == 2000 {
            for q in k.children(d)? {
                if q.ty == 5000 {
                    let hdrs = tagged_records(d, &q, 4015)?;
                    let sps = tagged_records(d, &q, 4012)?;
                    if hdrs.len() != sps.len() {
                        continue;
                    }
                    for (h, sp) in hdrs.iter().zip(sps.iter()) {
                        if h.len != 8 {
                            continue;
                        }
                        let key = (u32le(d, h.body)?, u32le(d, h.body + 4)?);
                        if pf9.contains_key(&key) {
                            continue;
                        }
                        match parse_sp9(d, sp) {
                            Ok(v) => {
                                pf9.insert(key, v);
                            }
                            Err(Er::U) => {}
                            Err(e) => return Err(e),
                        }
                    }
                }
            }
        }
    }
    let mut exobjs = HashMap::new();
    for k in &kids {
        if k.ty == 1033 {
            let r: R<()> = (|| {
                for e in k.children(d)? {
                    if e.ty == 4044 || e.ty == 4046 || e.ty == 4078 {
                        if let Some(a) = e.find(d, 4035)? {
                            if a.len >= 24 {
                                let eid = u32le(d, a.body + 8)?;
                                let sub = u32le(d, a.body + 12)?;
                                let pid = u32le(d, a.body + 16)?;
                                u32le(d, a.body + 20)?;
                                exobjs.insert(eid, ExObj { kind: e.ty, sub, persist: pid });
                            }
                        }
                    }
                }
                Ok(())
            })();
            match r {
                Ok(()) | Err(Er::U) => {}
                Err(e) => return Err(e),
            }
        }
    }
    let mut hlinks: HashMap<u32, HashMap<u16, String>> = HashMap::new();
    for k in &kids {
        if k.ty == 1033 {
            let r: R<()> = (|| {
                for e in k.children(d)? {
                    if e.ty == 4055 {
                        let hid = match e.find(d, 4051)? {
                            Some(h) if h.len >= 4 => h,
                            _ => continue,
                        };
                        let mut strs = HashMap::new();
                        for c in e.children(d)? {
                            if c.ty == 4026 && c.len % 2 == 0 {
                                let s = utf16_replace(c.data(d));
                                let s = s.split('\0').next().unwrap_or("").to_string();
                                strs.insert(c.inst, s);
                            }
                        }
                        hlinks.insert(u32le(d, hid.body)?, strs);
                    }
                }
                Ok(())
            })();
            match r {
                Ok(()) | Err(Er::U) => {}
                Err(e) => return Err(e),
            }
        }
    }
    let blips = parse_bstore(&dk, &doc)?;
    let mut notes = HashMap::new();
    if let Some(g2) = lists.get(&2) {
        for g in g2 {
            let rec = dk.record_at_persist(g.pid)?;
            if rec.ty != 1008 {
                return Err(U!());
            }
            let t = split_texts(d, &g.atoms)?;
            notes.insert(g.sid, (rec, t));
        }
    }
    for s in slides.iter_mut() {
        for k in s.rec.children(d)? {
            if k.ty == 1007 {
                if k.len != 24 {
                    return Err(U!());
                }
                s.master_ref = Some(u32le(d, k.body + 12)?);
                s.notes_ref = Some(u32le(d, k.body + 16)?);
                s.satflags = Some(u16le(d, k.body + 20)? as u32);
                u32le(d, k.body)?;
            } else if k.ty == 1017 {
                if k.len != 16 {
                    return Err(U!());
                }
                s.hidden = u16le(d, k.body + 10)? & 4 != 0;
            } else if k.ty == 1036 {
                s.drawing = Some(k);
            }
        }
    }
    let _ = (&lists, sx);
    Ok(Model { deck: dk, slide_size: (sx, sy), fonts, env_styles, slides, masters, pf9, exobjs, hlinks, blips, notes })
}

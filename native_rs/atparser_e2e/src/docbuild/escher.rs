// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use super::*;
use std::collections::HashMap;

pub fn blip_ext(rt: u16) -> Option<&'static str> {
    Some(match rt {
        0xF01A => "emf",
        0xF01B => "wmf",
        0xF01C => "pict",
        0xF01D => "jpg",
        0xF01E => "png",
        0xF01F => "dib",
        0xF029 => "tif",
        0xF02A => "jpg",
        _ => return None,
    })
}
pub type Blip = (&'static str, Vec<u8>);

pub fn records(buf: &[u8], start: usize, end: usize) -> R<Vec<(u16, u16, usize, usize)>> {
    let mut out = Vec::new();
    let mut p = start;
    while p + 8 <= end {
        let vi = u16le(buf, p)?;
        let rt = u16le(buf, p + 2)?;
        let ln = u32le(buf, p + 4)? as usize;
        out.push((vi, rt, ln, p + 8));
        p += 8 + ln;
    }
    Ok(out)
}

pub fn zdecompress(raw: &[u8]) -> R<Option<Vec<u8>>> {
    let mut cap = (raw.len() * 4).max(1024);
    loop {
        if cap > 64 * 1024 * 1024 {
            return Err(er(Er::B, file!(), line!()));
        }
        let mut v = vec![0u8; cap];
        let (n, rc) = {
            let (o, rc) = zlib_rs::decompress_slice(&mut v, raw, zlib_rs::InflateConfig { window_bits: 15 });
            (o.len(), rc)
        };
        match rc {
            zlib_rs::ReturnCode::Ok => {
                v.truncate(n);
                return Ok(Some(v));
            }
            zlib_rs::ReturnCode::BufError if n >= cap => {
                cap *= 4;
            }
            _ => return Ok(None),
        }
    }
}

pub fn parse_blip(buf: &[u8], off: usize, end: Option<usize>) -> R<Option<Blip>> {
    let end = end.unwrap_or(buf.len());
    if off + 8 > end {
        return Ok(None);
    }
    let vi = u16le(buf, off)?;
    let rt = u16le(buf, off + 2)?;
    let ln = u32le(buf, off + 4)? as usize;
    let ext = match blip_ext(rt) {
        Some(e) => e,
        None => return Ok(None),
    };
    let body = off + 8;
    let stop = end.min(body + ln);
    let uid2 = if (vi >> 4) & 1 != 0 { 16 } else { 0 };
    let mut q = body + 16 + uid2;
    if matches!(rt, 0xF01A | 0xF01B | 0xF01C) {
        if q + 34 > stop {
            return Ok(None);
        }
        let cbsave = u32le(buf, q + 28)? as usize;
        let comp = at(buf, q + 32)?;
        q += 34;
        let mut raw = sl(buf, q, stop.min(q + cbsave)).to_vec();
        if comp == 0 {
            match zdecompress(&raw)? {
                Some(v) => raw = v,
                None => return Ok(None),
            }
        }
        return Ok(Some((ext, raw)));
    }
    q += 1;
    if q > stop {
        return Ok(None);
    }
    Ok(Some((ext, sl(buf, q, stop).to_vec())))
}

#[derive(Clone)]
pub enum Prop {
    I(u32),
    B(Vec<u8>),
}
pub type Props = HashMap<u16, Prop>;

fn fopt(buf: &[u8], body: usize, ln: usize, vi: u16) -> R<HashMap<u16, Prop>> {
    let n = (vi >> 4) as usize;
    let mut props: HashMap<u16, Prop> = HashMap::new();
    let stop = body + ln;
    if n > 4000 || body + 6 * n > stop {
        return Ok(props);
    }
    let mut cx: Vec<(u16, usize)> = Vec::new();
    for i in 0..n {
        let opid = u16le(buf, body + 6 * i)?;
        let val = u32le(buf, body + 6 * i + 2)?;
        let pid = opid & 0x3FFF;
        if opid & 0x8000 != 0 {
            cx.push((pid, val as usize));
            props.insert(pid, Prop::B(Vec::new()));
        } else {
            props.insert(pid, Prop::I(val));
        }
    }
    let mut q = body + 6 * n;
    for (pid, sz) in cx {
        props.insert(pid, Prop::B(sl(buf, q, q + sz).to_vec()));
        q += sz;
    }
    Ok(props)
}

pub struct Shape {
    pub spid: Option<i64>,
    pub typ: Option<u32>,
    pub props: Props,
    pub end: usize,
    pub kids: Vec<usize>,
    pub at: Option<[i32; 4]>,
}

pub fn parse_shape(buf: &[u8], off: usize, end: usize) -> R<Shape> {
    let _vi = u16le(buf, off)?;
    let rt = u16le(buf, off + 2)?;
    let ln = u32le(buf, off + 4)? as usize;
    if rt != 0xF004 {
        return Err(er(Er::U, file!(), line!()));
    }
    let mut sh = Shape { spid: None, typ: None, props: HashMap::new(), end: off + 8 + ln, kids: Vec::new(), at: None };
    for (v2, t2, l2, b2) in records(buf, off + 8, end.min(off + 8 + ln))? {
        if t2 == 0xF00F && l2 >= 16 {
            sh.at = Some([u32le(buf, b2)? as i32, u32le(buf, b2 + 4)? as i32, u32le(buf, b2 + 8)? as i32, u32le(buf, b2 + 12)? as i32]);
        }
        if t2 == 0xF00A && l2 >= 8 {
            sh.typ = Some((v2 >> 4) as u32);
            sh.spid = Some(u32le(buf, b2)? as i64);
        } else if t2 == 0xF00B {
            for (k, v) in fopt(buf, b2, l2, v2)? {
                sh.props.insert(k, v);
            }
        } else if t2 == 0xF121 || t2 == 0xF122 {
            for (k, v) in fopt(buf, b2, l2, v2)? {
                sh.props.entry(k).or_insert(v);
            }
        }
    }
    Ok(sh)
}

fn walk_shapes(buf: &[u8], start: usize, end: usize, out: &mut Vec<Shape>, depth: usize) -> R<()> {
    if depth > 12 {
        return Err(er(Er::U, file!(), line!()));
    }
    for (_vi, rt, ln, body) in records(buf, start, end)? {
        if rt == 0xF004 {
            let sh = parse_shape(buf, body - 8, end)?;
            out.push(sh);
        } else if rt == 0xF003 {
            let n0 = out.len();
            walk_shapes(buf, body, end.min(body + ln), out, depth + 1)?;
            if out.len() > n0 {
                let kids: Vec<usize> = (n0 + 1..out.len()).collect();
                out[n0].kids = kids;
            }
        } else if rt == 0xF002 {
            walk_shapes(buf, body, end.min(body + ln), out, depth + 1)?;
        }
    }
    Ok(())
}

pub struct Dgg {
    pub bstore: Vec<(Option<u32>, usize, Option<Blip>)>,
    pub shapes: Vec<Shape>,
    pub map: HashMap<i64, usize>,
    pub order: HashMap<i64, usize>,
}
impl Dgg {
    pub fn empty() -> Dgg {
        Dgg { bstore: vec![], shapes: vec![], map: HashMap::new(), order: HashMap::new() }
    }
}

pub fn parse_dgg(tb: &[u8], fc: u32, lcb: u32) -> R<Dgg> {
    if lcb == 0 || fc as u64 + lcb as u64 > tb.len() as u64 {
        return Ok(Dgg::empty());
    }
    let (fc, lcb) = (fc as usize, lcb as usize);
    let end = fc + lcb;
    let mut dg = Dgg::empty();
    let mut p = fc;
    if p + 8 > end {
        return Ok(Dgg::empty());
    }
    let rt = u16le(tb, p + 2)?;
    let ln = u32le(tb, p + 4)? as usize;
    if rt != 0xF000 {
        return Err(er(Er::U, file!(), line!()));
    }
    let dend = p + 8 + ln;
    for (_v2, t2, l2, b2) in records(tb, p + 8, end.min(dend))? {
        if t2 == 0xF001 {
            for (_v3, t3, l3, b3) in records(tb, b2, end.min(b2 + l2))? {
                if t3 == 0xF007 && l3 >= 36 {
                    let size = u32le(tb, b3 + 20)? as usize;
                    let _cref = u32le(tb, b3 + 24)?;
                    let fodelay = u32le(tb, b3 + 28)?;
                    let cbname = at(tb, b3 + 33)? as usize;
                    let mut emb = None;
                    let q = b3 + 36 + cbname;
                    if q + 8 <= b3 + l3 {
                        emb = parse_blip(tb, q, Some(b3 + l3))?;
                    }
                    dg.bstore.push((Some(fodelay), size, emb));
                } else if blip_ext(t3).is_some() {
                    dg.bstore.push((None, l3, parse_blip(tb, b3 - 8, Some(b3 + l3))?));
                } else {
                    dg.bstore.push((None, 0, None));
                }
            }
        }
    }
    p = dend;
    while p + 1 + 8 <= end {
        p += 1;
        let rt = u16le(tb, p + 2)?;
        let ln = u32le(tb, p + 4)? as usize;
        if rt != 0xF002 {
            break;
        }
        walk_shapes(tb, p + 8, end.min(p + 8 + ln), &mut dg.shapes, 0)?;
        p += 8 + ln;
    }
    for (i, s) in dg.shapes.iter().enumerate() {
        if let Some(id) = s.spid {
            if !dg.map.contains_key(&id) {
                dg.order.insert(id, dg.map.len());
                dg.map.insert(id, i);
            }
        }
    }
    Ok(dg)
}

pub fn wz(b: &[u8]) -> String {
    if b.is_empty() {
        return String::new();
    }
    let s = utf16_replace(b);
    upto_nul(&s).to_string()
}

pub struct InlinePic {
    pub w: i64,
    pub h: i64,
    pub ext: Option<&'static str>,
    pub blob: Option<Vec<u8>>,
}

pub fn parse_inline_pic(data: &[u8], off: usize) -> R<InlinePic> {
    if off + 68 > data.len() {
        return Err(er(Er::U, file!(), line!()));
    }
    let lcb = u32le(data, off)? as usize;
    let cbh = u16le(data, off + 4)?;
    if lcb < 68 || off + lcb > data.len() || cbh != 0x44 {
        return Err(er(Er::U, file!(), line!()));
    }
    let mm = u16le(data, off + 6)?;
    let dxa = u16le(data, off + 28)? as i64;
    let dya = u16le(data, off + 30)? as i64;
    let mx = u16le(data, off + 32)? as i64;
    let my = u16le(data, off + 34)? as i64;
    let end = off + lcb;
    let mut q = off + 68;
    if mm == 0x66 {
        if q >= end {
            return Err(er(Er::U, file!(), line!()));
        }
        q += 1 + at(data, q)? as usize;
    }
    let mut res = InlinePic { w: if mx != 0 { dxa * mx / 1000 } else { dxa }, h: if my != 0 { dya * my / 1000 } else { dya }, ext: None, blob: None };
    if q + 8 > end {
        return Ok(res);
    }
    let rt = u16le(data, q + 2)?;
    if rt != 0xF004 {
        return Ok(res);
    }
    let sh = parse_shape(data, q, end)?;
    let q = sh.end;
    for (_vi, rt, ln, body) in records(data, q, end)? {
        let b;
        if rt == 0xF007 && ln >= 36 {
            let cbname = at(data, body + 33)? as usize;
            b = parse_blip(data, body + 36 + cbname, Some(end.min(body + ln)))?;
        } else if blip_ext(rt).is_some() {
            b = parse_blip(data, body - 8, Some(end.min(body + ln)))?;
        } else {
            continue;
        }
        if let Some((e, bl)) = b {
            res.ext = Some(e);
            res.blob = Some(bl);
            break;
        }
    }
    Ok(res)
}

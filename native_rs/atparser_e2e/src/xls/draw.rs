// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use super::biff::*;
use crate::bail;
use crate::util::*;
use std::collections::HashMap;

pub struct Atom {
    pub cont: bool,
    pub typ: u16,
    pub inst: u16,
    pub o: usize,
    pub ln: usize,
}
fn atoms(b: &[u8]) -> R<Vec<Atom>> {
    let (mut pos, n) = (0usize, b.len());
    let mut out = Vec::new();
    while pos + 8 <= n {
        let vi = u16at(b, pos)?;
        let typ = u16at(b, pos + 2)?;
        let ln = u32at(b, pos + 4)? as usize;
        if typ < 0xF000 {
            bail!("bad Escher record");
        }
        if vi & 15 == 15 {
            out.push(Atom { cont: true, typ, inst: vi >> 4, o: pos + 8, ln });
            pos += 8;
        } else {
            out.push(Atom { cont: false, typ, inst: vi >> 4, o: pos + 8, ln });
            pos += 8 + ln;
        }
    }
    Ok(out)
}

#[derive(Default, Clone)]
pub struct Shp {
    pub pib: Option<u32>,
    pub anchor: Option<[u16; 8]>,
    pub flags: u32,
    pub alt: Option<String>,
    pub txbx: bool,
    pub props: HashMap<u16, u32>,
    pub cprops: HashMap<u16, Vec<u8>>,
    pub ot: u16,
    pub oid: u16,
}

fn shapes(sh: &Sh) -> R<Vec<Shp>> {
    let mut shp: Vec<Shp> = Vec::new();
    let allb: Vec<u8> = sh.dr.iter().filter_map(|e| if let DrEv::E(b) = e { Some(b.as_slice()) } else { None }).flatten().copied().collect();
    let b = &allb[..];
    let mut cur: Option<usize> = None;
    for a in atoms(b)? {
        if a.cont {
            if a.typ == 0xF004 {
                shp.push(Shp::default());
                cur = Some(shp.len() - 1);
            }
            continue;
        }
        let ci = match cur {
            Some(c) => c,
            None => continue,
        };
        let s = &mut shp[ci];
        let (o, ln) = (a.o, a.ln);
        if a.typ == 0xF00A && ln >= 8 {
            let _sp = u32at(b, o)?;
            s.flags = u32at(b, o + 4)?;
        } else if a.typ == 0xF00B {
            let n = a.inst as usize;
            let mut props: HashMap<u16, u32> = HashMap::new();
            let mut q = o;
            let mut cplx: Vec<(u16, u32)> = Vec::new();
            for _ in 0..n {
                if q + 6 > o + ln {
                    break;
                }
                let pid = u16at(b, q)?;
                let val = u32at(b, q + 2)?;
                q += 6;
                props.insert(pid & 0x3FFF, val);
                if pid & 0x8000 != 0 {
                    cplx.push((pid & 0x3FFF, val));
                }
            }
            let mut cprops: HashMap<u16, Vec<u8>> = HashMap::new();
            for (pid, val) in cplx {
                let aa = q.min(b.len());
                let bb = (q + val as usize).min(b.len());
                cprops.insert(pid, b[aa..bb].to_vec());
                q += val as usize;
            }
            if let Some(v) = props.get(&0x104) {
                s.pib = Some(*v);
            }
            if let Some(av) = cprops.get(&0x381) {
                if !av.is_empty() {
                    let t = dec_u16le(av);
                    s.alt = Some(t.trim_end_matches('\x00').to_string());
                }
            }
            s.props = props;
            s.cprops = cprops;
        } else if a.typ == 0xF010 && ln >= 18 {
            let mut an = [0u16; 8];
            for (k, slot) in an.iter_mut().enumerate() {
                *slot = u16at(b, o + 2 + 2 * k)?;
            }
            s.anchor = Some(an);
        } else if a.typ == 0xF00D {
            s.txbx = true;
        }
    }
    let rest: Vec<&Shp> = shp.iter().filter(|s| s.flags & 4 == 0).collect();
    let objs: Vec<(u16, u16)> = sh.dr.iter().filter_map(|e| if let DrEv::O(t, i) = e { Some((*t, *i)) } else { None }).collect();
    if rest.len() != objs.len() && (!objs.is_empty() || !rest.is_empty()) {
        bail!("shape / object count mismatch");
    }
    Ok(rest.iter().zip(objs.iter()).map(|(s, e)| {
        let mut s = (*s).clone();
        s.ot = e.0;
        s.oid = e.1;
        s
    }).collect())
}

fn blip_data(bk: &Book, idx: usize, md_only: bool) -> R<(&'static str, Vec<u8>)> {
    let b = &bk.dgg[..];
    let mut k = 0usize;
    for a in atoms(b)? {
        if a.cont || a.typ != 0xF007 {
            continue;
        }
        k += 1;
        if k != idx {
            continue;
        }
        let (o, ln) = (a.o, a.ln);
        let cb = if ln >= 36 { u8at(b, o + 33)? as usize } else { 0 };
        let mut q = o + 36 + cb;
        if ln <= 36 + cb || q + 8 > o + ln {
            bail!("picture data not embedded");
        }
        let vi = u16at(b, q)?;
        let bt = u16at(b, q + 2)?;
        let bl = u32at(b, q + 4)? as usize;
        let inst = vi >> 4;
        q += 8;
        let end = (q + bl).min(o + ln);
        q += 16;
        if bt == 0xF01D || bt == 0xF01E {
            if inst == 0x46B || inst == 0x6E1 {
                q += 16;
            }
            q += 1;
            let data = b[q.min(b.len())..end.min(b.len()).max(q.min(b.len()))].to_vec();
            if data.starts_with(b"\x89PNG\r\n\x1a\n") {
                return Ok(("png", data));
            }
            if data.starts_with(b"\xff\xd8\xff") {
                if inst == 0x6E3 {
                    bail!("CMYK JPEG");
                }
                return Ok(("jpeg", data));
            }
            bail!("picture format");
        }
        if bt == 0xF01A || bt == 0xF01B {
            if inst == 0x3D5 || inst == 0x217 {
                q += 16;
            }
            let _ = u32at(b, q)?;
            let comp = u8at(b, q + 32)?;
            let a0 = (q + 34).min(b.len());
            let raw = &b[a0..end.min(b.len()).max(a0)];
            let data: Vec<u8> = if comp == 0 {
                if !md_only {
                    bail!("compressed metafile");
                }
                match miniz_oxide::inflate::decompress_to_vec_zlib_with_limit(raw, 1 << 26) {
                    Ok(v) => v,
                    Err(e) => match e.status {
                        miniz_oxide::inflate::TINFLStatus::NeedsMoreInput => e.output,
                        _ => bail!("metafile data"),
                    },
                }
            } else {
                raw.to_vec()
            };
            if bt == 0xF01A && data.get(40..44) == Some(&b" EMF"[..]) {
                return Ok(("emf", data));
            }
            if bt == 0xF01B && (data.starts_with(&[0xd7, 0xcd, 0xc6, 0x9a]) || data.starts_with(&[0x01, 0x00, 0x09, 0x00]) || data.starts_with(&[0x02, 0x00, 0x09, 0x00])) {
                return Ok(("wmf", data));
            }
            bail!("metafile format");
        }
        bail!("picture record type");
    }
    bail!("picture index")
}

fn valid(ext: &str, data: &[u8]) -> bool {
    let n = data.len();
    if ext == "png" {
        let mut q = 8usize;
        while q + 12 <= n {
            let ln = u32::from_be_bytes([data[q], data[q + 1], data[q + 2], data[q + 3]]) as usize;
            let typ = &data[q + 4..q + 8];
            if q + 12 + ln > n {
                return false;
            }
            if (typ == b"IHDR" || typ == b"PLTE" || typ == b"IDAT") && crc32fast::hash(&data[q + 4..q + 8 + ln]) != u32::from_be_bytes([data[q + 8 + ln], data[q + 9 + ln], data[q + 10 + ln], data[q + 11 + ln]]) {
                return false;
            }
            if typ == b"IEND" {
                return true;
            }
            q += 12 + ln;
        }
        return false;
    }
    if ext == "jpeg" {
        let mut e = n;
        while e > 0 && matches!(data[e - 1], 0 | b' ' | b'\r' | b'\n') {
            e -= 1;
        }
        return data[..e].ends_with(&[0xff, 0xd9]);
    }
    if ext == "emf" {
        let mut q = 0usize;
        while q + 8 <= n {
            let t = u32::from_le_bytes([data[q], data[q + 1], data[q + 2], data[q + 3]]);
            let sz = u32::from_le_bytes([data[q + 4], data[q + 5], data[q + 6], data[q + 7]]) as usize;
            if sz < 8 || sz % 4 != 0 || q + sz > n {
                return false;
            }
            if t == 14 {
                return true;
            }
            q += sz;
        }
        return false;
    }
    true
}

pub enum Item {
    F(usize, &'static str, Option<String>),
    T(u16, String),
}

pub fn figures(bk: &Book, md_only: bool) -> R<HashMap<usize, Vec<Item>>> {
    if md_only && bk.pivot && bk.sheets.iter().any(|s| !s.dr.is_empty() || s.has_drawing) {
        bail!("pivot cache with drawings");
    }
    let mut names: HashMap<(&'static str, Vec<u8>), usize> = HashMap::new();
    let mut out: HashMap<usize, Vec<Item>> = HashMap::new();
    for (si, sh) in bk.sheets.iter().enumerate() {
        if sh.dr.is_empty() && !sh.has_drawing {
            continue;
        }
        if sh.stype != 0 {
            bail!("chart / macro sheet");
        }
        if sh.has_drawing && sh.dr_other.is_empty() {
            bail!("chart substream");
        }
        let shp = shapes(sh)?;
        let mut items: Vec<Item> = Vec::new();
        for s in &shp {
            let ot = s.ot;
            let hidden = s.props.get(&0x3BF).copied().unwrap_or(0) & 0x20002 == 0x20002;
            if s.flags & 0x10 != 0 {
                bail!("OLE object");
            }
            if ot == 8 {
                let pib = s.pib.unwrap_or(0);
                if pib == 0 || hidden {
                    bail!("picture without index / hidden");
                }
                if let Some(a) = s.anchor.filter(|_| md_only) {
                    let h_pos = a[6] > a[2] || (a[6] == a[2] && a[7] > a[3]);
                    let w_neg = a[4] < a[0] || (a[4] == a[0] && a[5] < a[1]);
                    if !h_pos {
                        continue;
                    }
                    if w_neg {
                        bail!("picture with inverted width");
                    }
                }
                let (ext, data) = blip_data(bk, pib as usize, md_only)?;
                if !valid(ext, &data) {
                    bail!("picture data not decodable");
                }
                let key = (ext, data);
                let nn = names.len() + 1;
                let id = *names.entry(key).or_insert(nn);
                items.push(Item::F(id, ext, s.alt.clone()));
            } else if matches!(ot, 1 | 2 | 3 | 4 | 6 | 30 | 20 | 25) || (md_only && matches!(ot, 7 | 11)) {
                if ot == 20 || ot == 25 {
                    continue;
                }
                if s.pib.is_some() || s.props.contains_key(&0x186) {
                    bail!("shape with picture fill");
                }
                if hidden {
                    bail!("hidden shape");
                }
                let t: String = sh.txo.get(&s.oid).cloned().unwrap_or_default();
                if !strip(&t).is_empty() && ot != 2 && !(md_only && matches!(ot, 6 | 7 | 11)) {
                    bail!("text in a drawing object");
                }
                if strip(&t).is_empty() {
                    if (s.txbx || s.props.get(&0xC0).copied().unwrap_or(0) != 0) && !sh.txo.contains_key(&s.oid) {
                        bail!("text shape without text record");
                    }
                    continue;
                }
                if t.chars().any(|ch| (ch as u32) < 32 && ch != '\n' && ch != '\t') {
                    bail!("control characters in shape text");
                }
                let a = match s.anchor {
                    Some(a) => a,
                    None => bail!("text shape anchor"),
                };
                if md_only && a[2] == a[6] && a[3] == a[7] {
                    continue;
                }
                if md_only && a[0] == a[4] && a[1] == a[5] {
                    bail!("zero-width text shape");
                }
                let row = a[2];
                if sh.rows.get(&row).map_or(false, |r| r.1 & 0x20 != 0) {
                    bail!("text shape anchor");
                }
                items.push(Item::T(row, t));
            } else {
                bail!("drawing object");
            }
        }
        if !items.is_empty() {
            out.insert(si, items);
        }
    }
    Ok(out)
}

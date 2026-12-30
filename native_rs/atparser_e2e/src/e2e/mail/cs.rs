// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-FileCopyrightText: Copyright (c) 2001-2023 Python Software Foundation
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0 AND PSF-2.0
// Ported or generated from CPython 3.12 (PSF-2.0, (c) Python Software Foundation); changed: rewritten in Rust, reduced to the cases used. See THIRD_PARTY_NOTICES.
use super::csalias::{KINDS, NAMES as ALIASES, SB};
use crate::bail;
use crate::docmeta2::codecs;
use crate::util::R;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Cs {
    Utf8,
    Ascii,
    Latin1,
    Cp1252,
    Cp949,
    EucKr,
    Sb(usize),
}
pub enum Look {
    Known(Cs),
    Other,
    Unknown,
}
fn norm(name: &str) -> String {
    let lower = name.to_lowercase();
    let mut out = String::new();
    let mut punct = false;
    for c in lower.chars() {
        if crate::unitab2::isalnum(c) || c == '.' {
            if punct && !out.is_empty() {
                out.push('_');
            }
            out.push(c);
            punct = false;
        } else {
            punct = true;
        }
    }
    out
}
pub fn lookup_full(name: &str) -> Look {
    if !name.is_ascii() || name.contains('\0') {
        return Look::Other;
    }
    let n = norm(name);
    let find = |k: &str| ALIASES.iter().find(|a| a.0 == k).map(|a| a.1);
    let canon = match find(&n).or_else(|| find(&n.replace('.', "_"))) {
        Some(c) => c,
        None => return Look::Unknown,
    };
    match KINDS.iter().find(|k| k.0 == canon).map(|k| k.1) {
        Some("Utf8") => Look::Known(Cs::Utf8),
        Some("Ascii") => Look::Known(Cs::Ascii),
        Some("Latin1") => Look::Known(Cs::Latin1),
        Some("Cp949") => Look::Known(Cs::Cp949),
        Some("EucKr") => Look::Known(Cs::EucKr),
        Some("SB") => {
            if canon == "cp1252" {
                return Look::Known(Cs::Cp1252);
            }
            match SB.iter().position(|x| x.0 == canon) {
                Some(i) => Look::Known(Cs::Sb(i)),
                None => Look::Other,
            }
        }
        _ => Look::Other,
    }
}
pub fn lookup(name: &str) -> Option<Cs> {
    match lookup_full(name) {
        Look::Known(c) => Some(c),
        _ => None,
    }
}
pub fn decode_strict(cs: Cs, b: &[u8]) -> Option<String> {
    match cs {
        Cs::Utf8 => std::str::from_utf8(b).ok().map(|s| s.to_string()),
        Cs::Ascii => if b.is_ascii() { Some(String::from_utf8_lossy(b).into_owned()) } else { None },
        Cs::Latin1 => Some(codecs::latin1(b)),
        Cs::Cp1252 => codecs::cp1252(b),
        Cs::Cp949 => codecs::cp949(b),
        Cs::Sb(i) => {
            let t = &SB[i].1;
            let mut o = String::with_capacity(b.len());
            for &x in b {
                let u = t[x as usize];
                if u == 0xFFFF_FFFF {
                    return None;
                }
                o.push(char::from_u32(u)?);
            }
            Some(o)
        }
        Cs::EucKr => {
            let mut i = 0;
            while i < b.len() {
                let c = b[i];
                if c < 0x80 {
                    i += 1;
                } else if (0xA1..=0xFE).contains(&c) && i + 1 < b.len() && (0xA1..=0xFE).contains(&b[i + 1]) {
                    i += 2;
                } else {
                    return None;
                }
            }
            codecs::cp949(b)
        }
    }
}
pub fn decode_replace(cs: Cs, b: &[u8]) -> R<String> {
    match cs {
        Cs::Utf8 => Ok(String::from_utf8_lossy(b).into_owned()),
        Cs::Ascii => Ok(b.iter().map(|&c| if c < 0x80 { c as char } else { '\u{fffd}' }).collect()),
        Cs::Cp1252 => {
            let mut s = String::with_capacity(b.len());
            for &c in b {
                if (0x80..0xA0).contains(&c) {
                    match codecs::cp1252(&[c]) {
                        Some(t) => s.push_str(&t),
                        None => s.push('\u{fffd}'),
                    }
                } else {
                    s.push(c as char);
                }
            }
            Ok(s)
        }
        Cs::Sb(i) => {
            let t = &SB[i].1;
            Ok(b.iter().map(|&x| if t[x as usize] == 0xFFFF_FFFF { '\u{fffd}' } else { char::from_u32(t[x as usize]).unwrap() }).collect())
        }
        _ => match decode_strict(cs, b) {
            Some(s) => Ok(s),
            None => bail!("decode-replace"),
        },
    }
}

pub fn a2b_qp(data: &[u8]) -> Vec<u8> {
    let n = data.len();
    let mut out = Vec::with_capacity(n);
    let mut i = 0;
    let hexv = |c: u8| -> Option<u8> {
        match c {
            b'0'..=b'9' => Some(c - b'0'),
            b'A'..=b'F' => Some(c - b'A' + 10),
            b'a'..=b'f' => Some(c - b'a' + 10),
            _ => None,
        }
    };
    while i < n {
        if data[i] == b'=' {
            i += 1;
            if i >= n {
                break;
            }
            if data[i] == b'\n' || data[i] == b'\r' {
                if data[i] != b'\n' {
                    while i < n && data[i] != b'\n' {
                        i += 1;
                    }
                }
                if i < n {
                    i += 1;
                }
            } else if data[i] == b'=' {
                out.push(b'=');
                i += 1;
            } else if i + 1 < n && hexv(data[i]).is_some() && hexv(data[i + 1]).is_some() {
                out.push((hexv(data[i]).unwrap() << 4) | hexv(data[i + 1]).unwrap());
                i += 2;
            } else {
                out.push(b'=');
            }
        } else {
            out.push(data[i]);
            i += 1;
        }
    }
    out
}
pub fn a2b_base64(data: &[u8], strict: bool) -> Option<Vec<u8>> {
    fn val(c: u8) -> Option<u8> {
        match c {
            b'A'..=b'Z' => Some(c - b'A'),
            b'a'..=b'z' => Some(c - b'a' + 26),
            b'0'..=b'9' => Some(c - b'0' + 52),
            b'+' => Some(62),
            b'/' => Some(63),
            _ => None,
        }
    }
    if strict && !data.is_empty() && data[0] == b'=' {
        return None;
    }
    let mut out = vec![];
    let (mut quad_pos, mut leftchar, mut pads) = (0u8, 0u32, 0u8);
    let mut padding_started = false;
    let n = data.len();
    let mut i = 0;
    while i < n {
        let c = data[i];
        if c == b'=' {
            padding_started = true;
            if quad_pos >= 2 {
                pads += 1;
                if quad_pos + pads >= 4 {
                    if strict && i + 1 < n {
                        return None;
                    }
                    return Some(out);
                }
            }
            i += 1;
            continue;
        }
        let this = match val(c) {
            Some(v) => v as u32,
            None => {
                if strict {
                    return None;
                }
                i += 1;
                continue;
            }
        };
        if strict && padding_started {
            return None;
        }
        pads = 0;
        match quad_pos {
            0 => {
                quad_pos = 1;
                leftchar = this;
            }
            1 => {
                quad_pos = 2;
                out.push(((leftchar << 2) | (this >> 4)) as u8);
                leftchar = this & 0x0f;
            }
            2 => {
                quad_pos = 3;
                out.push(((leftchar << 4) | (this >> 2)) as u8);
                leftchar = this & 0x03;
            }
            _ => {
                quad_pos = 0;
                out.push(((leftchar << 6) | this) as u8);
                leftchar = 0;
            }
        }
        i += 1;
    }
    if quad_pos != 0 {
        return None;
    }
    Some(out)
}
fn b64decode(s: &[u8], validate: bool) -> Option<Vec<u8>> {
    a2b_base64(s, validate)
}
pub fn decode_b(enc: &[u8]) -> Vec<u8> {
    let pad_err = enc.len() % 4;
    let mut e1 = enc.to_vec();
    if pad_err != 0 {
        e1.extend_from_slice(&b"==="[..4 - pad_err]);
    }
    if let Some(v) = b64decode(&e1, true) {
        return v;
    }
    if let Some(v) = b64decode(enc, false) {
        return v;
    }
    let mut e2 = enc.to_vec();
    e2.extend_from_slice(b"==");
    if let Some(v) = b64decode(&e2, false) {
        return v;
    }
    enc.to_vec()
}

const B64: [u8; 256] = {
    let mut t = [0xffu8; 256];
    let a = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut i = 0;
    while i < 64 {
        t[a[i] as usize] = i as u8;
        i += 1;
    }
    t
};
pub fn decode_b64_lines(d: &[u8]) -> Option<Vec<u8>> {
    let mut out = Vec::with_capacity(d.len() / 4 * 3 + 3);
    let (mut acc, mut n, mut i) = (0u32, 0u32, 0usize);
    while i < d.len() {
        while n == 0 && i + 4 <= d.len() {
            let (a, b, c, e) = (B64[d[i] as usize], B64[d[i + 1] as usize], B64[d[i + 2] as usize], B64[d[i + 3] as usize]);
            if (a | b | c | e) & 0x80 != 0 {
                break;
            }
            let v = (a as u32) << 18 | (b as u32) << 12 | (c as u32) << 6 | e as u32;
            out.extend_from_slice(&[(v >> 16) as u8, (v >> 8) as u8, v as u8]);
            i += 4;
        }
        if i >= d.len() {
            break;
        }
        let c = d[i];
        i += 1;
        if c == b'\r' || c == b'\n' {
            continue;
        }
        if c == b'=' {
            let rest: Vec<u8> = d[i..].iter().copied().filter(|&c| c != b'\r' && c != b'\n').collect();
            match n {
                2 if rest == b"=" => out.push((acc >> 4) as u8),
                3 if rest.is_empty() => out.extend_from_slice(&[(acc >> 10) as u8, (acc >> 2) as u8]),
                _ => return None,
            }
            return Some(out);
        }
        let v = B64[c as usize];
        if v == 0xff {
            return None;
        }
        acc = acc << 6 | v as u32;
        n += 1;
        if n == 4 {
            out.extend_from_slice(&[(acc >> 16) as u8, (acc >> 8) as u8, acc as u8]);
            acc = 0;
            n = 0;
        }
    }
    if n == 0 {
        Some(out)
    } else {
        None
    }
}

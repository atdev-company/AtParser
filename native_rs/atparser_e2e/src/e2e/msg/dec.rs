// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use super::pats_gen::CP949_ALPHA;
use crate::docmeta2::codecs;
use crate::util::{Bail, R};

pub struct DecFlags {
    pub encfix: bool,
    pub enccp1252: bool,
    pub enccompare: bool,
}

fn utf16_nobom(data: &[u8]) -> Option<bool> {
    let s = &data[..data.len().min(8192)];
    if s.len() < 8 {
        return None;
    }
    let (mut ev, mut od) = (0usize, 0usize);
    for (i, &b) in s.iter().enumerate() {
        if b == 0 {
            if i % 2 == 0 {
                ev += 1
            } else {
                od += 1
            }
        }
    }
    if od >= 4 && ev * 10 <= od {
        return Some(true);
    }
    if ev >= 4 && od * 10 <= ev {
        return Some(false);
    }
    None
}

fn is_alpha_cp949(c: char) -> bool {
    let u = c as u32;
    if CP949_ALPHA.binary_search_by(|&(a, b)| if u < a { std::cmp::Ordering::Greater } else if u > b { std::cmp::Ordering::Less } else { std::cmp::Ordering::Equal }).is_ok() {
        return true;
    }
    false
}

fn hangul_ok(t: &str) -> bool {
    let (mut h, mut o) = (0usize, 0usize);
    for c in t.chars() {
        if ('\u{ac00}'..='\u{d7a3}').contains(&c) {
            h += 1;
        } else if c > '\x7f' && is_alpha_cp949(c) {
            o += 1;
        }
    }
    if h < o {
        return false;
    }
    if h == 0 {
        return true;
    }
    let mut h2 = 0usize;
    let mut run = 0usize;
    for c in t.chars() {
        if ('\u{ac00}'..='\u{d7a3}').contains(&c) {
            run += 1;
        } else {
            if run >= 2 {
                h2 += run;
            }
            run = 0;
        }
    }
    if run >= 2 {
        h2 += run;
    }
    (h2 as f64) >= 0.6 * (h as f64)
}

fn find_sub(h: &[u8], n: &[u8]) -> Option<usize> {
    if n.is_empty() || h.len() < n.len() {
        return None;
    }
    h.windows(n.len()).position(|w| w == n)
}
fn is_bws(c: u8) -> bool {
    matches!(c, b' ' | b'\t' | b'\n' | b'\r' | 0x0c | 0x0b)
}
fn is_csch(c: u8) -> bool {
    c.is_ascii_alphanumeric() || c == b'_' || c == b'-'
}

fn find_charset(data: &[u8]) -> Option<String> {
    let d = &data[..data.len().min(4096)];
    let mut from = 0;
    while let Some(p) = find_sub(&d[from..], b"charset") {
        let mut i = from + p + 7;
        while i < d.len() && is_bws(d[i]) {
            i += 1;
        }
        if i < d.len() && d[i] == b'=' {
            i += 1;
            while i < d.len() && is_bws(d[i]) {
                i += 1;
            }
            if i < d.len() && (d[i] == b'"' || d[i] == b'\'') {
                i += 1;
            }
            let s = i;
            while i < d.len() && is_csch(d[i]) {
                i += 1;
            }
            if i > s {
                return Some(String::from_utf8_lossy(&d[s..i]).into_owned());
            }
        }
        from += p + 1;
    }
    let mut i = 0;
    while i < data.len() && is_bws(data[i]) {
        i += 1;
    }
    if data[i..].starts_with(b"<?xml") {
        let b = &data[i + 5..];
        let lim = b.iter().position(|&c| c == b'>').unwrap_or(b.len());
        let mut from = 0;
        while let Some(p) = find_sub(&b[from..lim.max(from)], b"encoding") {
            let mut j = from + p + 8;
            while j < b.len() && is_bws(b[j]) {
                j += 1;
            }
            if j < b.len() && b[j] == b'=' {
                j += 1;
                while j < b.len() && is_bws(b[j]) {
                    j += 1;
                }
                if j < b.len() && (b[j] == b'"' || b[j] == b'\'') {
                    j += 1;
                    let s = j;
                    while j < b.len() && is_csch(b[j]) {
                        j += 1;
                    }
                    if j > s {
                        return Some(String::from_utf8_lossy(&b[s..j]).into_owned());
                    }
                }
            }
            from += p + 1;
        }
    }
    None
}

fn alias(cs: &str) -> &str {
    match cs {
        "iso-8859-1" | "iso8859-1" | "latin1" | "latin-1" | "l1" | "us-ascii" | "ascii" | "ansi_x3.4-1968" | "windows-1252" => "cp1252",
        "ks_c_5601-1987" | "ks_c_5601" | "ksc5601" | "ksc_5601" | "ks_c_5601-1989" | "euc-kr" | "euckr" | "x-euc-kr" | "korean" | "x-windows-949" | "windows-949" | "uhc" => "cp949",
        "gb2312" => "gb18030",
        "gbk" => "gb18030",
        "big5" => "big5hkscs",
        "shift_jis" | "shift-jis" | "sjis" | "x-sjis" => "cp932",
        "iso-8859-9" => "cp1254",
        x => x,
    }
}

fn latin1(b: &[u8]) -> String {
    codecs::latin1(b)
}

pub fn decode(data: &[u8], hint: Option<&str>, fl: &DecFlags) -> R<String> {
    if !fl.encfix {
        return decode_old(data);
    }
    if data.starts_with(b"\xef\xbb\xbf") {
        return Ok(String::from_utf8_lossy(&data[3..]).into_owned());
    }
    if data.starts_with(b"\xff\xfe\x00\x00") || data.starts_with(b"\x00\x00\xfe\xff") {
        return Err(Bail("decode utf-32".into()));
    }
    if data.starts_with(b"\xff\xfe") {
        return Ok(codecs::utf16(&data[2..], true));
    }
    if data.starts_with(b"\xfe\xff") {
        return Ok(codecs::utf16(&data[2..], false));
    }
    if let Some(le) = utf16_nobom(data) {
        let s = codecs::utf16(data, le);
        return Ok(s.trim_start_matches('\u{feff}').to_string());
    }
    let cs0: Option<String> = match hint {
        Some(h) if !h.is_empty() => Some(h.to_string()),
        _ => find_charset(data),
    };
    let mut cs = crate::e2e::mail::pystr::strip(&cs0.unwrap_or_default()).to_ascii_lowercase();
    if matches!(cs.as_str(), "utf-8" | "utf8" | "unicode-1-1-utf-8" | "x-unicode20utf8") {
        cs = "utf-8".into();
    } else if ["utf-16", "utf-32", "ucs-2", "unicode", "utf16", "utf32"].iter().any(|p| cs.starts_with(p)) {
        cs = "utf-8".into();
    }
    let mut cs: String = alias(&cs).to_string();
    if cs == "cp1252" && !fl.enccp1252 {
        cs = "latin-1".into();
    }
    if let Ok(s) = std::str::from_utf8(data) {
        return Ok(s.to_string());
    }
    let canon: Option<&'static str> = if cs.is_empty() {
        None
    } else {
        match super::codec::lookup(&cs)? {
            Some(n) => Some(n),
            None => {
                cs = String::new();
                None
            }
        }
    };
    if !cs.is_empty() && cs != "utf-8" {
        if let Some(t) = super::codec::strict(canon.unwrap(), data)? {
            if cs != "cp949" || hangul_ok(&t) {
                return Ok(t);
            }
        }
    }
    if let Some(t) = codecs::cp949(data) {
        if hangul_ok(&t) {
            return Ok(t);
        }
    }
    if cs == "cp1252" || cs == "latin-1" {
        return Ok(latin1(data));
    }
    if !cs.is_empty() {
        return super::codec::replace(canon.unwrap(), data);
    }
    if fl.enccp1252 {
        if let Some(t) = codecs::cp1252(data) {
            return Ok(t);
        }
    }
    Ok(latin1(data))
}

fn decode_old(data: &[u8]) -> R<String> {
    if data.starts_with(b"\xef\xbb\xbf") {
        return Ok(String::from_utf8_lossy(&data[3..]).into_owned());
    }
    if data.starts_with(b"\xff\xfe") || data.starts_with(b"\xfe\xff") {
        return Err(Bail("decode_old utf-16".into()));
    }
    if find_sub(&data[..data.len().min(4096)], b"charset=").is_some() {
        return Err(Bail("decode_old charset".into()));
    }
    if let Ok(s) = std::str::from_utf8(data) {
        return Ok(s.to_string());
    }
    if let Some(t) = codecs::cp949(data) {
        return Ok(t);
    }
    Ok(latin1(data))
}

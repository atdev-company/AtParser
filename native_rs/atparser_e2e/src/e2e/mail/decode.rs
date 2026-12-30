// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use crate::bail;
use crate::docmeta2::codecs;
use crate::tir::hc::Hc;
use crate::util::R;

fn is_bws(c: u8) -> bool {
    matches!(c, b' ' | b'\t' | b'\n' | b'\r' | 0x0c | 0x0b)
}
fn is_cs(c: u8) -> bool {
    c.is_ascii_alphanumeric() || c == b'_' || c == b'-'
}
fn find_charset(d: &[u8]) -> Option<String> {
    let d = &d[..d.len().min(4096)];
    let pat = b"charset";
    let mut from = 0;
    while from + pat.len() <= d.len() {
        let p = match d[from..].windows(pat.len()).position(|w| w == pat) {
            Some(p) => from + p,
            None => return None,
        };
        let mut i = p + pat.len();
        while i < d.len() && is_bws(d[i]) {
            i += 1;
        }
        if i < d.len() && d[i] == b'=' {
            i += 1;
            while i < d.len() && is_bws(d[i]) {
                i += 1;
            }
            let mut tries = vec![i];
            if i < d.len() && (d[i] == b'"' || d[i] == b'\'') {
                tries.insert(0, i + 1);
            }
            for s in tries {
                let mut e = s;
                while e < d.len() && is_cs(d[e]) {
                    e += 1;
                }
                if e > s {
                    return Some(String::from_utf8_lossy(&d[s..e]).into_owned());
                }
            }
        }
        from = p + 1;
    }
    None
}
fn find_xml_enc(d: &[u8]) -> Option<String> {
    let mut i = 0;
    while i < d.len() && is_bws(d[i]) {
        i += 1;
    }
    if !d[i..].starts_with(b"<?xml") {
        return None;
    }
    i += 5;
    let pat = b"encoding";
    let mut p = i;
    loop {
        if d[p..].starts_with(pat) {
            let mut k = p + pat.len();
            while k < d.len() && is_bws(d[k]) {
                k += 1;
            }
            if k < d.len() && d[k] == b'=' {
                k += 1;
                while k < d.len() && is_bws(d[k]) {
                    k += 1;
                }
                if k < d.len() && (d[k] == b'"' || d[k] == b'\'') {
                    let s = k + 1;
                    let mut e = s;
                    while e < d.len() && is_cs(d[e]) {
                        e += 1;
                    }
                    if e > s {
                        return Some(String::from_utf8_lossy(&d[s..e]).into_owned());
                    }
                }
            }
        }
        if p >= d.len() || d[p] == b'>' {
            return None;
        }
        p += 1;
    }
}
fn alias(cs: &str) -> &str {
    match cs {
        "iso-8859-1" | "iso8859-1" | "latin1" | "latin-1" | "l1" | "us-ascii" | "ascii" | "ansi_x3.4-1968" | "windows-1252" => "cp1252",
        "ks_c_5601-1987" | "ks_c_5601" | "ksc5601" | "ksc_5601" | "ks_c_5601-1989" | "euc-kr" | "euckr" | "x-euc-kr" | "korean" | "x-windows-949" | "windows-949" | "uhc" => "cp949",
        o => o,
    }
}
fn hangul_ok(t: &str) -> bool {
    let h = t.chars().filter(|c| ('\u{ac00}'..='\u{d7a3}').contains(c)).count();
    let o = t.chars().filter(|c| *c > '\x7f' && super::pystr::isalpha(*c) && !('\u{ac00}'..='\u{d7a3}').contains(c)).count();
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
    h2 as f64 >= 0.6 * h as f64
}
pub fn utf16_nobom(data: &[u8]) -> bool {
    let s = &data[..data.len().min(8192)];
    if s.len() < 8 {
        return false;
    }
    let ev = s.iter().step_by(2).filter(|b| **b == 0).count();
    let od = s.iter().skip(1).step_by(2).filter(|b| **b == 0).count();
    (od >= 4 && ev * 10 <= od) || (ev >= 4 && od * 10 <= ev)
}
pub fn decode(data: &[u8], hint: Option<&str>, hc: &mut Hc) -> R<String> {
    if !hc.on("encfix")? {
        bail!("encfix off");
    }
    if data.starts_with(&[0xef, 0xbb, 0xbf]) {
        return Ok(String::from_utf8_lossy(&data[3..]).into_owned());
    }
    let compare = hc.on("enccompare")?;
    if compare && (data.starts_with(&[0xff, 0xfe]) || data.starts_with(&[0xfe, 0xff]) || data.starts_with(&[0, 0, 0xfe, 0xff]) || utf16_nobom(data) || crate::e2e::marks::textenc_case(data)) {
        return crate::e2e::marks::py_decode(data, hint);
    }
    if data.starts_with(&[0xff, 0xfe]) || data.starts_with(&[0xfe, 0xff]) || data.starts_with(&[0, 0, 0xfe, 0xff]) {
        bail!("decode-utf16-bom");
    }
    if utf16_nobom(data) {
        bail!("decode-utf16-nobom");
    }
    if let Ok(s) = std::str::from_utf8(data) {
        return Ok(s.to_string());
    }
    let cs0: Option<String> = match hint {
        Some(h) if !h.is_empty() => Some(h.to_string()),
        _ => find_charset(data).or_else(|| find_xml_enc(data)),
    };
    let mut cs = super::pystr::lower(super::pystr::strip(cs0.as_deref().unwrap_or("")));
    if matches!(cs.as_str(), "utf-8" | "utf8" | "unicode-1-1-utf-8" | "x-unicode20utf8") {
        cs = "utf-8".to_string();
    } else if ["utf-16", "utf-32", "ucs-2", "unicode", "utf16", "utf32"].iter().any(|p| cs.starts_with(p)) {
        cs = "utf-8".to_string();
    }
    let mut cs = alias(&cs).to_string();
    if cs == "cp1252" && !hc.on("enccp1252")? {
        cs = "latin-1".to_string();
    }
    if !matches!(cs.as_str(), "" | "utf-8" | "cp949" | "cp1252" | "latin-1") {
        bail!("decode-charset");
    }
    if cs == "cp949" {
        if let Some(t) = codecs::cp949(data) {
            if hangul_ok(&t) {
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
        return Ok(codecs::latin1(data));
    }
    if cs == "utf-8" {
        return Ok(String::from_utf8_lossy(data).into_owned());
    }
    if cs == "cp949" {
        bail!("decode-cp949-replace");
    }
    if hc.on("enccp1252")? {
        if let Some(t) = codecs::cp1252(data) {
            return Ok(t);
        }
    }
    Ok(codecs::latin1(data))
}

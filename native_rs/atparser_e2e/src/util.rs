// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
#[derive(Debug, Clone)]
pub struct Bail(pub String);
pub type R<T> = Result<T, Bail>;
#[macro_export]
macro_rules! bail {
    ($r:expr) => {
        return Err($crate::util::Bail($r.to_string()))
    };
}

pub fn is_space(c: char) -> bool {
    matches!(c, '\t' | '\n' | '\x0b' | '\x0c' | '\r' | '\x1c' | '\x1d' | '\x1e' | '\x1f' | ' ' | '\u{85}' | '\u{a0}' | '\u{1680}' | '\u{2000}'..='\u{200a}' | '\u{2028}' | '\u{2029}' | '\u{202f}' | '\u{205f}' | '\u{3000}')
}
pub fn strip(s: &str) -> &str {
    s.trim_matches(is_space)
}
pub fn lstrip(s: &str) -> &str {
    s.trim_start_matches(is_space)
}
pub fn rstrip(s: &str) -> &str {
    s.trim_end_matches(is_space)
}
pub fn split_ws_count(s: &str) -> usize {
    s.split(is_space).filter(|x| !x.is_empty()).count()
}
pub fn char_len(s: &str) -> usize {
    s.chars().count()
}
pub fn has_exotic_digit(s: &str) -> bool {
    s.chars().any(crate::unitab::is_nd)
}
pub fn isdigit(s: &str) -> R<bool> {
    Ok(!s.is_empty() && s.chars().all(|c| c.is_ascii_digit() || crate::unitab::is_digit_char(c)))
}
pub fn py_int(s: &str) -> R<Option<i64>> {
    let t = strip(s);
    if t.is_empty() {
        return Ok(None);
    }
    if !t.is_ascii() {
        if has_exotic_digit(t) {
            bail!("int-unicode");
        }
        return Ok(None);
    }
    let b = t.as_bytes();
    let mut i = 0;
    let mut neg = false;
    if b[0] == b'+' || b[0] == b'-' {
        neg = b[0] == b'-';
        i = 1;
    }
    if i >= b.len() {
        return Ok(None);
    }
    let mut prev_us = true;
    let mut v: i128 = 0;
    for &c in &b[i..] {
        if c == b'_' {
            if prev_us {
                return Ok(None);
            }
            prev_us = true;
        } else if c.is_ascii_digit() {
            prev_us = false;
            v = v * 10 + (c - b'0') as i128;
            if v > (1i128 << 62) {
                bail!("int-overflow");
            }
        } else {
            return Ok(None);
        }
    }
    if prev_us {
        return Ok(None);
    }
    Ok(Some(if neg { -(v as i64) } else { v as i64 }))
}
pub fn py_int16(s: &str) -> R<Option<i64>> {
    let t = strip(s);
    if !t.is_ascii() {
        if has_exotic_digit(t) {
            bail!("int16-unicode");
        }
        return Ok(None);
    }
    let mut b = t.as_bytes();
    if b.is_empty() {
        return Ok(None);
    }
    let mut neg = false;
    if b[0] == b'+' || b[0] == b'-' {
        neg = b[0] == b'-';
        b = &b[1..];
    }
    if b.len() >= 2 && b[0] == b'0' && (b[1] == b'x' || b[1] == b'X') {
        b = &b[2..];
        if !b.is_empty() && b[0] == b'_' {
            b = &b[1..];
        }
    }
    if b.is_empty() {
        return Ok(None);
    }
    let mut prev_us = true;
    let mut v: i128 = 0;
    for &c in b {
        if c == b'_' {
            if prev_us {
                return Ok(None);
            }
            prev_us = true;
        } else if c.is_ascii_hexdigit() {
            prev_us = false;
            v = v * 16 + (c as char).to_digit(16).unwrap() as i128;
            if v > (1i128 << 62) {
                bail!("int16-overflow");
            }
        } else {
            return Ok(None);
        }
    }
    if prev_us {
        return Ok(None);
    }
    Ok(Some(if neg { -(v as i64) } else { v as i64 }))
}
pub fn py_int_via_float(s: &str, d: i64) -> R<i64> {
    let t = strip(s);
    if !t.is_ascii() || t.contains('_') {
        bail!("float-exotic");
    }
    let low = t.to_ascii_lowercase();
    let body = low.trim_start_matches(['+', '-']);
    if (low.len() - body.len()) <= 1 && (body == "inf" || body == "infinity" || body == "nan") {
        return Ok(d);
    }
    let b = low.as_bytes();
    let mut i = 0;
    if i < b.len() && (b[i] == b'+' || b[i] == b'-') {
        i += 1;
    }
    let ds = i;
    while i < b.len() && b[i].is_ascii_digit() {
        i += 1;
    }
    let mut nd = i - ds;
    if i < b.len() && b[i] == b'.' {
        i += 1;
        let fs = i;
        while i < b.len() && b[i].is_ascii_digit() {
            i += 1;
        }
        nd += i - fs;
    }
    if nd == 0 {
        return Ok(d);
    }
    if i < b.len() && b[i] == b'e' {
        i += 1;
        if i < b.len() && (b[i] == b'+' || b[i] == b'-') {
            i += 1;
        }
        let es = i;
        while i < b.len() && b[i].is_ascii_digit() {
            i += 1;
        }
        if i == es {
            return Ok(d);
        }
    }
    if i != b.len() {
        return Ok(d);
    }
    match low.parse::<f64>() {
        Ok(f) => {
            if !f.is_finite() {
                return Ok(d);
            }
            if f.abs() >= 9.0e15 {
                bail!("float-big");
            }
            Ok(f.trunc() as i64)
        }
        Err(_) => bail!("float-parse"),
    }
}
pub fn py_upper_ascii_only(s: &str) -> R<String> {
    if !s.is_ascii() {
        bail!("upper-nonascii");
    }
    Ok(s.to_ascii_uppercase())
}

#[inline]
pub fn half_point(x: f64) -> bool {
    x.abs() <= 1_000_000.0 && (x * 2.0).fract() == 0.0
}

pub fn figvlm_on() -> bool {
    std::env::var("ATPARSER_FIGVLM").map_or(false, |v| !matches!(v.trim().to_lowercase().as_str(), "" | "off" | "0" | "none" | "false"))
}

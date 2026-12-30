// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-FileCopyrightText: Copyright (c) 2020 ExecutableBookProject
// SPDX-FileCopyrightText: Copyright (c) 2014 Vitaly Puzrin, Alex Kocharin
// SPDX-FileCopyrightText: Copyright (c) 2015 Vitaly Puzrin, Alex Kocharin
// SPDX-FileCopyrightText: Copyright (c) 2021 Taneli Hukkinen
// SPDX-FileCopyrightText: Copyright Joyent, Inc. and Node contributors
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0 AND MIT
// Ported from mdurl / markdown-it-py (MIT), with the URL parser of Node.js (MIT, (c) Joyent, Inc. and Node contributors). See THIRD_PARTY_NOTICES.
use super::tabs::{ENT, PUNCT};
use crate::bail;
use crate::util::R;

pub fn entity(name: &str) -> Option<&'static str> {
    ENT.binary_search_by(|e| e.0.cmp(name)).ok().map(|i| ENT[i].1)
}
pub fn valid_code(c: u32) -> bool {
    if (0xD800..=0xDFFF).contains(&c) || (0xFDD0..=0xFDEF).contains(&c) || (c & 0xFFFF) == 0xFFFF || (c & 0xFFFF) == 0xFFFE || c <= 8 || c == 0x0B || (0x0E..=0x1F).contains(&c) || (0x7F..=0x9F).contains(&c) || c > 0x10FFFF {
        return false;
    }
    true
}
const ESC: &str = "!\"#$%&'()*+,-./:;<=>?@[\\]^_`{|}~";
pub fn unescape_all(s: &str) -> String {
    if !s.contains('\\') && !s.contains('&') {
        return s.to_string();
    }
    let b = s.as_bytes();
    let mut out = String::with_capacity(s.len());
    let mut i = 0;
    let mut last = 0;
    while i < b.len() {
        if b[i] == b'\\' && i + 1 < b.len() && b[i + 1] < 0x80 && ESC.as_bytes().contains(&b[i + 1]) {
            out.push_str(&s[last..i]);
            out.push(b[i + 1] as char);
            i += 2;
            last = i;
            continue;
        }
        if b[i] == b'&' {
            let mut j = i + 1;
            if j < b.len() && (b[j].is_ascii_alphabetic() || b[j] == b'#') {
                j += 1;
                let st = j;
                while j < b.len() && b[j].is_ascii_alphanumeric() && j - st < 31 {
                    j += 1;
                }
                if j - st >= 1 && j < b.len() && b[j] == b';' {
                    let name = &s[i + 1..j];
                    let rep: Option<String> = if let Some(v) = entity(name) {
                        Some(v.to_string())
                    } else if let Some(d) = name.strip_prefix('#') {
                        let code = if d.len() >= 1 && d.len() <= 8 && d.bytes().all(|c| c.is_ascii_digit()) {
                            d.parse::<u32>().ok()
                        } else if (d.starts_with('x') || d.starts_with('X')) && d.len() >= 2 && d.len() <= 9 && d[1..].bytes().all(|c| c.is_ascii_hexdigit()) {
                            u32::from_str_radix(&d[1..], 16).ok()
                        } else {
                            None
                        };
                        match code {
                            Some(c) if valid_code(c) => char::from_u32(c).map(|c| c.to_string()),
                            _ => None,
                        }
                    } else {
                        None
                    };
                    if let Some(r) = rep {
                        out.push_str(&s[last..i]);
                        out.push_str(&r);
                        i = j + 1;
                        last = i;
                        continue;
                    }
                }
            }
        }
        i += 1;
    }
    out.push_str(&s[last..]);
    out
}
pub fn escape_html(s: &str) -> String {
    let mut o = String::with_capacity(s.len() + 8);
    for c in s.chars() {
        match c {
            '&' => o.push_str("&amp;"),
            '<' => o.push_str("&lt;"),
            '>' => o.push_str("&gt;"),
            '"' => o.push_str("&quot;"),
            c => o.push(c),
        }
    }
    o
}
fn is_punct_nonascii(c: char) -> bool {
    let u = c as u32;
    PUNCT.binary_search_by(|r| if u < r.0 { std::cmp::Ordering::Greater } else if u > r.1 { std::cmp::Ordering::Less } else { std::cmp::Ordering::Equal }).is_ok()
}
pub fn is_punct(c: char) -> bool {
    if c.is_ascii() {
        matches!(c, '!'..='/' | ':'..='@' | '['..='`' | '{'..='~')
    } else {
        is_punct_nonascii(c)
    }
}
pub fn is_white(c: char) -> bool {
    let u = c as u32;
    matches!(u, 0x09..=0x0D | 0x20 | 0xA0 | 0x1680 | 0x202F | 0x205F | 0x3000 | 0x2000..=0x200A)
}
pub fn normalize_link(u: &str) -> R<String> {
    Ok(super::mdurl::normalize_link(u))
}
pub fn validate_link(u: &str) -> bool {
    let l = crate::util::strip(u).to_lowercase();
    for p in ["vbscript:", "javascript:", "file:", "data:"] {
        if l.starts_with(p) {
            if l.starts_with("data:image/") {
                let r = &l[11..];
                return ["gif;", "png;", "jpeg;", "webp;"].iter().any(|x| r.starts_with(x));
            }
            return false;
        }
    }
    true
}
pub fn norm_ref(s: &str) -> String {
    let t = super::full::md_trim(s);
    let mut out = String::new();
    let mut ws = false;
    for c in t.chars() {
        let w = matches!(c as u32, 0x09..=0x0D | 0x20 | 0xA0 | 0x1680 | 0x202F | 0x205F | 0x3000 | 0x2000..=0x200A | 0x2028 | 0x2029);
        if w {
            if !ws {
                out.push(' ');
            }
            ws = true;
        } else {
            out.push(c);
            ws = false;
        }
    }
    out.to_lowercase().to_uppercase()
}

// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use crate::util::{is_space, R};

pub use crate::rxe::{is_alnum, is_word};
pub use crate::tir::fam_f5a::py_lower;
pub use crate::util::strip;

#[inline]
pub fn clen(s: &str) -> usize {
    if s.is_ascii() {
        s.len()
    } else {
        s.chars().count()
    }
}
pub fn norm_ws(s: &str) -> String {
    let mut o = String::with_capacity(s.len());
    for w in s.split(is_space).filter(|x| !x.is_empty()) {
        if !o.is_empty() {
            o.push(' ');
        }
        o.push_str(w);
    }
    o
}
pub fn collapse_ws(s: &str) -> String {
    let mut o = String::with_capacity(s.len());
    let mut prev = false;
    for c in s.chars() {
        if is_space(c) {
            if !prev {
                o.push(' ');
            }
            prev = true;
        } else {
            prev = false;
            o.push(c);
        }
    }
    o
}
pub fn drop_ws(s: &str) -> String {
    s.chars().filter(|&c| !is_space(c)).collect()
}
pub fn len_nows(s: &str) -> usize {
    s.chars().filter(|&c| !is_space(c)).count()
}
pub fn clean(s: &str) -> String {
    let mut t = String::with_capacity(s.len());
    for c in s.chars() {
        let u = c as u32;
        if (u <= 8) || u == 0x0b || u == 0x0c || (0x0e..=0x1f).contains(&u) || u == 0xfffe || u == 0xffff {
            continue;
        }
        t.push(if c == '\t' { ' ' } else { c });
    }
    let mut o = String::with_capacity(t.len());
    let cs: Vec<char> = t.chars().collect();
    let mut i = 0;
    while i < cs.len() {
        if cs[i] == ' ' || cs[i] == '\u{a0}' {
            let mut j = i;
            while j < cs.len() && (cs[j] == ' ' || cs[j] == '\u{a0}') {
                j += 1;
            }
            if j - i >= 2 {
                o.push(' ');
            } else {
                o.push(cs[i]);
            }
            i = j;
        } else {
            o.push(cs[i]);
            i += 1;
        }
    }
    o.trim_matches(' ').to_string()
}
pub fn wsnorm(s: &str) -> String {
    let a = ws_inline(s);
    nl_trim(&a)
}
pub fn ws_inline(s: &str) -> String {
    let mut o = String::with_capacity(s.len());
    let mut prev = false;
    for c in s.chars() {
        if matches!(c, ' ' | '\t' | '\r' | '\x0c' | '\x0b' | '\u{a0}') {
            if !prev {
                o.push(' ');
            }
            prev = true;
        } else {
            prev = false;
            o.push(c);
        }
    }
    o
}
pub fn nl_trim(s: &str) -> String {
    if !s.contains('\n') {
        return s.to_string();
    }
    let cs: Vec<char> = s.chars().collect();
    let mut o = String::with_capacity(s.len());
    let mut i = 0;
    while i < cs.len() {
        if cs[i] == ' ' || cs[i] == '\n' {
            let mut j = i;
            while j < cs.len() && cs[j] == ' ' {
                j += 1;
            }
            if j < cs.len() && cs[j] == '\n' {
                j += 1;
                while j < cs.len() && cs[j] == ' ' {
                    j += 1;
                }
                o.push('\n');
                i = j;
            } else {
                for _ in i..j {
                    o.push(' ');
                }
                i = j;
            }
        } else {
            o.push(cs[i]);
            i += 1;
        }
    }
    o
}
pub fn nl_collapse(s: &str) -> String {
    let mut o = String::with_capacity(s.len());
    let mut prev = false;
    for c in s.chars() {
        if c == '\n' {
            if !prev {
                o.push('\n');
            }
            prev = true;
        } else {
            prev = false;
            o.push(c);
        }
    }
    o
}
pub fn splitlines(s: &str) -> Vec<&str> {
    let mut out = vec![];
    let b = s.as_bytes();
    let mut start = 0;
    let mut it = s.char_indices().peekable();
    while let Some((i, c)) = it.next() {
        let brk = matches!(c, '\n' | '\r' | '\x0b' | '\x0c' | '\x1c' | '\x1d' | '\x1e' | '\u{85}' | '\u{2028}' | '\u{2029}');
        if brk {
            out.push(&s[start..i]);
            let mut end = i + c.len_utf8();
            if c == '\r' && end < b.len() && b[end] == b'\n' {
                it.next();
                end += 1;
            }
            start = end;
        }
    }
    if start < s.len() {
        out.push(&s[start..]);
    }
    out
}
pub fn round1(x: f64) -> f64 {
    format!("{:.1}", x).parse::<f64>().unwrap_or(x)
}
pub fn lower(s: &str) -> R<String> {
    py_lower(s)
}
pub fn any_alnum(s: &str) -> bool {
    s.chars().any(is_alnum)
}

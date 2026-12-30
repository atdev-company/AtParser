// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use crate::bail;
use crate::util::*;

pub fn exotic_fold(s: &str) -> bool {
    s.chars().any(|c| matches!(c, '\u{17f}' | '\u{212a}' | '\u{131}' | '\u{130}'))
}
fn starts_ci(s: &str, lit: &str) -> Option<usize> {
    let mut it = s.char_indices();
    for lc in lit.chars() {
        match it.next() {
            Some((_, c)) => {
                if c != lc && !(c.is_ascii() && lc.is_ascii() && c.to_ascii_lowercase() == lc.to_ascii_lowercase()) && !(lc == 'ü' && (c == 'Ü' || c == 'ü')) {
                    return None;
                }
            }
            None => return None,
        }
    }
    Some(it.next().map(|(i, _)| i).unwrap_or(s.len()))
}
fn alt_ws_digit(s: &str, alts: &[&str], digit_ok: impl Fn(char) -> bool) -> Option<char> {
    for a in alts {
        if let Some(n) = starts_ci(s, a) {
            let rest = &s[n..];
            let rest2 = rest.trim_start_matches(is_space);
            let mut cs = rest2.chars();
            if let Some(d) = cs.next() {
                if digit_ok(d) {
                    let tail = cs.as_str();
                    if tail.is_empty() || tail == "\n" {
                        return Some(d);
                    }
                }
            }
        }
    }
    None
}
pub fn heading_name(s: &str) -> R<Option<i64>> {
    if exotic_fold(s) || has_exotic_digit(s) {
        bail!("rx-exotic");
    }
    Ok(alt_ws_digit(s, &["heading", "제목", "titre", "überschrift", "encabezado", "见出し"], |c| c.is_ascii_digit()).map(|c| c.to_digit(10).unwrap() as i64))
}
pub fn toc_name(s: &str) -> R<Option<i64>> {
    if exotic_fold(s) {
        bail!("rx-exotic");
    }
    Ok(alt_ws_digit(s, &["toc", "contents", "content", "table of contents", "목차", "目次"], |c| ('1'..='9').contains(&c)).map(|c| c.to_digit(10).unwrap() as i64))
}
pub fn toc_page(s: &str) -> R<bool> {
    if exotic_fold(s) || has_exotic_digit(s) {
        bail!("rx-exotic");
    }
    let n = s.chars().count();
    if s.is_empty() {
        return Ok(false);
    }
    if n <= 4 && s.chars().all(|c| c.is_ascii_digit()) {
        return Ok(true);
    }
    Ok(n <= 6 && s.chars().all(|c| matches!(c.to_ascii_lowercase(), 'i' | 'v' | 'x' | 'l' | 'c' | 'd' | 'm') && c.is_ascii()))
}
fn is_dot(c: char) -> bool {
    matches!(c, '.' | '\u{2026}' | '\u{b7}')
}
pub fn toc_leader_sub(t: &str) -> R<String> {
    if exotic_fold(t) || has_exotic_digit(t) {
        bail!("rx-exotic");
    }
    let idx: Vec<usize> = t.char_indices().map(|(i, _)| i).chain(std::iter::once(t.len())).collect();
    for &i in &idx {
        if leader_tail_matches(&t[i..]) {
            return Ok(t[..i].to_string());
        }
    }
    Ok(t.to_string())
}
fn leader_tail_matches(s: &str) -> bool {
    let s = s.trim_start_matches(is_space);
    let nd = s.chars().take_while(|&c| is_dot(c)).count();
    if nd < 3 {
        return false;
    }
    let rest: String = s.chars().skip(nd).collect();
    let rest = rest.trim_start_matches(is_space);
    let rest = rest.trim_end_matches(is_space);
    if rest.is_empty() {
        return true;
    }
    let n = rest.chars().count();
    (n <= 4 && rest.chars().all(|c| c.is_ascii_digit())) || (n <= 6 && rest.chars().all(|c| c.is_ascii() && matches!(c.to_ascii_lowercase(), 'i' | 'v' | 'x' | 'l' | 'c' | 'd' | 'm')))
}
pub fn hyperlink(s: &str) -> Option<String> {
    let key = "HYPERLINK";
    let mut from = 0;
    while let Some(p) = s[from..].find(key) {
        let a = from + p + key.len();
        let rest = &s[a..];
        let r2 = rest.trim_start_matches(is_space);
        if r2.len() < rest.len() && r2.starts_with('"') {
            let body = &r2[1..];
            if let Some(q) = body.find('"') {
                if q > 0 {
                    return Some(body[..q].to_string());
                }
            }
        }
        from += p + 1;
    }
    None
}

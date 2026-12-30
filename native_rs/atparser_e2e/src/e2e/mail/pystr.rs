// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use super::mtab::*;
use crate::util::is_space;

fn inr(t: &[(u32, u32)], c: char) -> bool {
    let cp = c as u32;
    t.binary_search_by(|&(lo, hi)| if cp < lo { std::cmp::Ordering::Greater } else if cp > hi { std::cmp::Ordering::Less } else { std::cmp::Ordering::Equal }).is_ok()
}
pub fn isalpha(c: char) -> bool {
    if c.is_ascii() { c.is_ascii_alphabetic() } else { inr(ISALPHA, c) }
}
pub fn isupper(c: char) -> bool {
    if c.is_ascii() { c.is_ascii_uppercase() } else { inr(ISUPPER, c) }
}
pub fn islower(c: char) -> bool {
    if c.is_ascii() { c.is_ascii_lowercase() } else { inr(ISLOWER, c) }
}
pub fn isdigit(c: char) -> bool {
    if c.is_ascii() { c.is_ascii_digit() } else { inr(ISDIGIT, c) }
}
pub fn isalnum(c: char) -> bool {
    crate::unitab2::isalnum(c)
}
pub fn eaw_wf(c: char) -> bool {
    !c.is_ascii() && inr(EAW_WF, c)
}
pub fn dw(s: &str) -> usize {
    if s.is_ascii() {
        return s.len();
    }
    s.chars().map(|c| if eaw_wf(c) { 2 } else { 1 }).sum()
}
pub fn clen(s: &str) -> usize {
    if s.is_ascii() { s.len() } else { s.chars().count() }
}
pub fn strip(s: &str) -> &str {
    s.trim_matches(is_space)
}
pub fn rstrip(s: &str) -> &str {
    s.trim_end_matches(is_space)
}
pub fn lstrip(s: &str) -> &str {
    s.trim_start_matches(is_space)
}
pub fn is_blank(s: &str) -> bool {
    s.chars().all(is_space)
}
pub fn words(s: &str) -> impl Iterator<Item = &str> {
    s.split(is_space).filter(|x| !x.is_empty())
}
pub fn nwords(s: &str) -> usize {
    words(s).count()
}
pub fn first_char(s: &str) -> Option<char> {
    s.chars().next()
}
pub fn last_char(s: &str) -> Option<char> {
    s.chars().next_back()
}
pub fn expandtabs4(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut col = 0usize;
    for c in s.chars() {
        match c {
            '\t' => {
                let n = 4 - (col % 4);
                for _ in 0..n {
                    out.push(' ');
                }
                col += n;
            }
            '\n' | '\r' => {
                out.push(c);
                col = 0;
            }
            _ => {
                out.push(c);
                col += 1;
            }
        }
    }
    out
}
pub fn lower(s: &str) -> String {
    if s.is_ascii() { s.to_ascii_lowercase() } else { s.to_lowercase() }
}
pub fn split_nl(s: &str) -> Vec<&str> {
    s.split('\n').collect()
}

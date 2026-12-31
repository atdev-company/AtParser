// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use super::pytab::*;
use crate::unitab::is_nd;
use crate::util::{is_space, R};

pub fn isd(c: char) -> bool {
    c.is_ascii_digit() || is_nd(c)
}
fn inr(t: &[(u32, u32)], c: char) -> bool {
    let cp = c as u32;
    t.binary_search_by(|&(lo, hi)| if cp < lo { std::cmp::Ordering::Greater } else if cp > hi { std::cmp::Ordering::Less } else { std::cmp::Ordering::Equal }).is_ok()
}
pub fn py_isalpha(c: char) -> bool {
    if c.is_ascii() {
        c.is_ascii_alphabetic()
    } else {
        inr(ISALPHA, c)
    }
}
pub fn py_islower(c: char) -> bool {
    if c.is_ascii() {
        c.is_ascii_lowercase()
    } else {
        inr(ISLOWER, c)
    }
}
pub fn nws(s: &str) -> usize {
    if s.is_ascii() {
        let b = s.as_bytes();
        let (mut a, mut e) = (0, b.len());
        while a < e && is_space(b[a] as char) {
            a += 1;
        }
        while e > a && is_space(b[e - 1] as char) {
            e -= 1;
        }
        e - a
    } else {
        crate::util::strip(s).chars().count()
    }
}
pub fn clen(s: &str) -> usize {
    if s.is_ascii() {
        s.len()
    } else {
        s.chars().count()
    }
}
pub fn strip_set<'a>(s: &'a str, set: &[char]) -> &'a str {
    s.trim_matches(|c| set.contains(&c))
}
fn dgroups(c: &[char]) -> Option<usize> {
    let n = c.len();
    let mut i = 0;
    let mut run = 0;
    while i < n && isd(c[i]) && run < 3 {
        i += 1;
        run += 1;
    }
    if run == 0 {
        return None;
    }
    loop {
        if i < n && c[i] == '.' {
            let mut j = i + 1;
            let mut r = 0;
            while j < n && isd(c[j]) && r < 3 {
                j += 1;
                r += 1;
            }
            if r > 0 {
                i = j;
                continue;
            }
        }
        break;
    }
    Some(i)
}
pub fn rx21(s: &str) -> bool {
    let c: Vec<char> = s.chars().collect();
    // a full number may close with a dot ("1.2."); a single number with a dot is read by rx19
    let n = c.len();
    dgroups(&c).is_some_and(|i| i == n || i + 1 == n && c[i] == '.' && c[..i].contains(&'.'))
}
pub fn rx15(s: &str) -> bool {
    let c: Vec<char> = s.chars().collect();
    let n = c.len();
    let tail_ok = |i: usize| i == n || (i + 1 == n && (c[i] == '.' || c[i] == ')'));
    if let Some(i) = dgroups(&c) {
        if tail_ok(i) {
            return true;
        }
    }
    if n >= 1 && c[0].is_ascii_alphabetic() && tail_ok(1) {
        return true;
    }
    let mut k = 0;
    while k < n && matches!(c[k], 'i' | 'v' | 'x' | 'I' | 'V' | 'X') {
        k += 1;
    }
    if k >= 1 {
        for m in (1..=k.min(5)).rev() {
            if tail_ok(m) {
                return true;
            }
        }
    }
    false
}
pub fn rx16(s: &str) -> bool {
    s.chars().any(|c| isd(c) || c == '.' || c == ')')
}
pub fn rx19(s: &str) -> bool {
    let c: Vec<char> = s.chars().collect();
    let n = c.len();
    let w = crate::unitab2::is_w;
    for st in [1usize, 0] {
        if st == 1 && !(n > 0 && (c[0] == '(' || c[0] == '[')) {
            continue;
        }
        let rest = &c[st..];
        for k in 1..=4usize {
            if rest.len() == k + 1 && rest[..k].iter().all(|x| w(*x)) && matches!(rest[k], '.' | ')' | ']') {
                return true;
            }
        }
    }
    false
}
pub fn rx20(s: &str) -> bool {
    let mut it = s.chars();
    match (it.next(), it.next()) {
        (Some(c), None) => "•·▪◦○●■□–-".contains(c),
        _ => false,
    }
}
pub fn rx18(s: &str) -> R<Option<i64>> {
    let c: Vec<char> = s.chars().collect();
    let n = c.len();
    let mut i = 0;
    if i < n && c[i] == '(' {
        i += 1;
    }
    let st = i;
    while i < n && isd(c[i]) && i - st < 4 {
        i += 1;
    }
    if i == st {
        return Ok(None);
    }
    let e = i;
    if !(i == n || (i + 1 == n && (c[i] == '.' || c[i] == ')'))) {
        return Ok(None);
    }
    if c[st..e].iter().any(|x| !x.is_ascii_digit()) {
        crate::bail!("rtf: unicode digit");
    }
    let v: String = c[st..e].iter().collect();
    Ok(Some(v.parse().unwrap()))
}
pub fn digits13(s: &str) -> bool {
    let t = crate::util::strip(s);
    let n = t.chars().count();
    (1..=3).contains(&n) && t.chars().all(isd)
}
pub fn lower_ascii_eq(a: &str, b: &str) -> bool {
    a.eq_ignore_ascii_case(b)
}
pub fn rx12(name: &str) -> Option<i64> {
    let c: Vec<char> = name.chars().collect();
    let n = c.len();
    if n < 7 {
        return None;
    }
    let h: String = c[..7].iter().collect();
    if !h.eq_ignore_ascii_case("heading") {
        return None;
    }
    let mut i = 7;
    while i < n && is_space(c[i]) {
        i += 1;
    }
    if i < n && isd(c[i]) {
        let d = c[i];
        let j = i + 1;
        if j == n || (j + 1 == n && c[j] == '\n') {
            return d.to_digit(10).map(|x| x as i64).or_else(|| digit_val(d));
        }
    }
    None
}
fn digit_val(c: char) -> Option<i64> {
    let _ = c;
    None
}
pub fn rx13(s: &str) -> Option<i64> {
    let c: Vec<char> = s.chars().collect();
    let n = c.len();
    let mut i = 0;
    while i < n && is_space(c[i]) {
        i += 1;
    }
    if i + 7 > n {
        return None;
    }
    let h: String = c[i..i + 7].iter().collect();
    if !h.eq_ignore_ascii_case("heading") {
        return None;
    }
    i += 7;
    while i < n && is_space(c[i]) {
        i += 1;
    }
    if i < n && c[i].is_ascii_digit() {
        let d = c[i].to_digit(10).unwrap() as i64;
        let mut j = i + 1;
        while j < n && is_space(c[j]) {
            j += 1;
        }
        if j == n {
            return Some(d);
        }
    }
    None
}
pub fn rx14(name: &str) -> bool {
    let t = name.strip_suffix('\n').unwrap_or(name);
    t.eq_ignore_ascii_case("title")
}

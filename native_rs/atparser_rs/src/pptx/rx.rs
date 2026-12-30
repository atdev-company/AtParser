// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use crate::bail;
use crate::unitab::is_nd;
use crate::unitab2::{eaw_wfa, is_w, isalnum};
use crate::util::*;

pub fn is_d(c: char) -> bool {
    c.is_ascii_digit() || is_nd(c)
}
pub fn is_hs(c: char) -> bool {
    matches!(c, ' ' | '\t' | '\u{a0}' | '\u{3000}')
}
pub fn chars(s: &str) -> Vec<char> {
    s.chars().collect()
}
pub fn nchars(s: &str) -> usize {
    s.chars().count()
}
pub fn ws_split(s: &str) -> Vec<&str> {
    s.split(is_space).filter(|x| !x.is_empty()).collect()
}
pub fn norm_ws(s: &str) -> String {
    ws_split(s).join(" ")
}
pub fn lstrip_sp3(s: &str) -> &str {
    s.trim_start_matches([' ', '\u{a0}', '\u{3000}'])
}

pub fn lead_sp(s: &str) -> usize {
    s.chars().take_while(|&c| matches!(c, ' ' | '\u{a0}' | '\u{3000}')).count()
}
pub fn tabws_len(s: &str) -> usize {
    let mut n = 0usize;
    let mut t = 0usize;
    for c in s.chars() {
        if c == '\t' {
            t += 1;
            n += 1;
        } else if matches!(c, ' ' | '\u{a0}' | '\u{3000}') {
            n += 1;
        } else {
            break;
        }
    }
    t * 4 + n - t
}

fn d12_close(cs: &[char], i: usize, closers: &[char]) -> Option<usize> {
    let mut k = 0;
    while i + k < cs.len() && is_d(cs[i + k]) {
        k += 1;
    }
    if (k == 1 || k == 2) && i + k < cs.len() && closers.contains(&cs[i + k]) {
        Some(k + 1)
    } else {
        None
    }
}
fn mark_core(cs: &[char], wide: bool) -> Option<usize> {
    let c = *cs.first()?;
    let single = if wide {
        matches!(c, '-' | '\u{2013}' | '\u{2014}' | '\u{2022}' | '\u{b7}' | '\u{25cb}' | '\u{25aa}' | '\u{25ab}' | '\u{25a0}' | '\u{25a1}' | '\u{25e6}' | '\u{25cf}' | '\u{25ce}' | '\u{25c7}' | '\u{25c6}' | '\u{25b6}' | '\u{25b7}' | '\u{2192}' | '\u{21d2}' | '\u{27a2}' | '\u{2713}')
    } else {
        matches!(c, '-' | '\u{2013}' | '\u{2014}' | '\u{2022}' | '\u{b7}' | '\u{25aa}')
    };
    if single {
        return Some(1);
    }
    if is_d(c) {
        return d12_close(cs, 0, &['.', ')']);
    }
    if ('\u{2460}'..='\u{2473}').contains(&c) {
        return Some(1);
    }
    if c == '(' {
        let mut k = 0;
        while 1 + k < cs.len() && is_d(cs[1 + k]) {
            k += 1;
        }
        if (k == 1 || k == 2) && 1 + k < cs.len() && cs[1 + k] == ')' {
            return Some(k + 2);
        }
        return None;
    }
    if ('\u{ac00}'..='\u{d7a3}').contains(&c) && cs.get(1) == Some(&'.') {
        return Some(2);
    }
    None
}
pub fn nest_mark(t: &str) -> Option<usize> {
    let cs = chars(t);
    let k = mark_core(&cs, true)?;
    let mut j = k;
    while j < cs.len() && is_hs(cs[j]) {
        j += 1;
    }
    Some(j)
}
pub fn nest_li(t: &str) -> bool {
    let cs = chars(t);
    match mark_core(&cs, false) {
        None => false,
        Some(k) => {
            let mut j = k;
            while j < cs.len() && is_hs(cs[j]) {
                j += 1;
            }
            j < cs.len() && !is_space(cs[j])
        }
    }
}
pub fn nest_note(t: &str) -> bool {
    let cs = chars(t);
    let mut j = match cs.first() {
        Some('*') => {
            if cs.get(1) == Some(&'*') {
                return false;
            }
            1
        }
        Some('\u{203b}') => 1,
        _ => return false,
    };
    while j < cs.len() && is_hs(cs[j]) {
        j += 1;
    }
    j < cs.len() && !is_space(cs[j])
}
pub fn rx13(t: &str) -> bool {
    match t.chars().next() {
        Some(c) => !(is_w(c) || is_space(c) || c == '(' || c == '[' || c == '$'),
        None => false,
    }
}
pub fn rx14_sub(s: &str) -> String {
    let cs = chars(s);
    let mut out = String::new();
    let mut i = 0;
    while i < cs.len() {
        let mut j = i;
        while j < cs.len() && is_hs(cs[j]) {
            j += 1;
        }
        if j < cs.len() && cs[j] == '\n' {
            j += 1;
            while j < cs.len() && is_hs(cs[j]) {
                j += 1;
            }
            out.push(' ');
            i = j;
        } else {
            out.push(cs[i]);
            i += 1;
        }
    }
    out
}
pub fn rx7_full(t: &str) -> bool {
    let t = lstrip(t);
    let t = rstrip(t);
    if t.is_empty() {
        return false;
    }
    let n = t.chars().count();
    if t.chars().all(|c| c == '*') {
        return n <= 3;
    }
    n == 1 && matches!(t.chars().next(), Some('\u{2020}') | Some('\u{2021}') | Some('\u{a7}'))
}
pub fn rx8(t: &str) -> bool {
    let cs = chars(t);
    if cs.first() != Some(&'*') {
        return false;
    }
    let mut j = 1;
    while j < cs.len() && matches!(cs[j], ' ' | '\t' | '\u{a0}') {
        j += 1;
    }
    j > 1 && j < cs.len() && !is_space(cs[j]) && cs[j] != '*'
}
pub fn rx9(t: &str) -> bool {
    let cs = chars(t);
    for p in 0..cs.len() {
        if cs[p] != '\n' {
            continue;
        }
        let mut j = p + 1;
        while j < cs.len() && is_space(cs[j]) {
            j += 1;
        }
        if j < cs.len() && cs[j] == '*' && j + 1 < cs.len() && is_space(cs[j + 1]) {
            return true;
        }
    }
    false
}
pub fn rx10(t: &str) -> bool {
    matches!(t.chars().next(), Some('-' | '\u{2013}' | '\u{2014}' | '\u{2022}' | '\u{b7}' | '\u{25cb}' | '\u{25aa}' | '\u{25ab}' | '\u{25a0}' | '\u{25a1}' | '\u{25e6}' | '*'))
}
pub fn rx11(t: &str) -> bool {
    let cs = chars(t);
    let c = match cs.first() {
        Some(c) => *c,
        None => return false,
    };
    if matches!(c, '-' | '\u{2013}' | '\u{2014}' | '\u{2022}' | '\u{b7}' | '\u{25cb}' | '\u{25aa}' | '\u{25ab}' | '\u{25a0}' | '\u{25a1}' | '\u{25e6}' | '*' | '\u{21d2}' | '\u{25b6}' | '\u{25b7}' | '\u{25c6}' | '\u{25c7}' | '\u{25cf}' | '\u{25ce}' | '\u{203b}' | '\u{2192}')
        || ('\u{2460}'..='\u{2473}').contains(&c)
        || ('\u{2474}'..='\u{2487}').contains(&c)
        || ('\u{3260}'..='\u{327f}').contains(&c)
        || ('\u{2776}'..='\u{277f}').contains(&c)
    {
        return true;
    }
    let mut st = 0;
    if c == '(' || c == '\u{ff08}' {
        st = 1;
    }
    for start in [0usize, st] {
        if start == 1 && st == 0 {
            continue;
        }
        let mut k = 0;
        while start + k < cs.len() && is_d(cs[start + k]) {
            k += 1;
        }
        if k == 0 {
            continue;
        }
        let e = start + k;
        if start == 0 {
            if e + 1 < cs.len() && (cs[e] == '.' || cs[e] == ')') && is_space(cs[e + 1]) {
                return true;
            }
            if e < cs.len() && (cs[e] == ')' || cs[e] == '\u{ff09}') {
                return true;
            }
        } else if e < cs.len() && (cs[e] == ')' || cs[e] == '\u{ff09}') {
            return true;
        }
    }
    false
}
pub fn rx15(t: &str) -> bool {
    let cs = chars(t);
    let mut i = 0;
    while i < cs.len() && is_space(cs[i]) {
        i += 1;
    }
    let mut k = 0;
    while i + k < cs.len() && is_d(cs[i + k]) {
        k += 1;
    }
    if !(k == 1 || k == 2) {
        return false;
    }
    let e = i + k;
    if e >= cs.len() || !(cs[e] == '.' || cs[e] == ')') {
        return false;
    }
    match cs.get(e + 1) {
        Some(&c) => !(is_space(c) || is_d(c) || matches!(c, '.' | ')' | '\u{b0}' | '%')),
        None => false,
    }
}
pub fn rx16_sub(t: &str) -> String {
    let cs = chars(t);
    let mut i = 0;
    while i < cs.len() && is_space(cs[i]) {
        i += 1;
    }
    let mut k = 0;
    while i + k < cs.len() && is_d(cs[i + k]) {
        k += 1;
    }
    if (k == 1 || k == 2) && i + k < cs.len() && (cs[i + k] == '.' || cs[i + k] == ')') {
        let e = i + k + 1;
        let mut o: String = cs[..e].iter().collect();
        o.push(' ');
        o.extend(cs[e..].iter());
        return o;
    }
    t.to_string()
}
pub fn rx17_full(t: &str) -> bool {
    !t.is_empty() && t.chars().all(|c| c == '_' || !isalnum(c))
}
pub fn rx18(nm: &str) -> R<bool> {
    if nm.chars().any(|c| matches!(c, '\u{17f}' | '\u{212a}' | '\u{131}' | '\u{130}')) {
        bail!("rx-exotic");
    }
    let low = nm.to_lowercase_ascii_only();
    let rest: &str = if let Some(r) = low.strip_prefix("title") {
        r
    } else if let Some(r) = low.strip_prefix("제목") {
        r
    } else {
        return Ok(false);
    };
    let tail_ok = |r: &str| -> bool {
        let r = lstrip(r);
        r.chars().all(is_d)
    };
    if let Some(r) = rest.strip_prefix(" placeholder") {
        if tail_ok(r) {
            return Ok(true);
        }
    }
    Ok(tail_ok(rest))
}
trait LowAscii {
    fn to_lowercase_ascii_only(&self) -> String;
}
impl LowAscii for str {
    fn to_lowercase_ascii_only(&self) -> String {
        self.chars().map(|c| if c.is_ascii() { c.to_ascii_lowercase() } else { c }).collect()
    }
}
pub fn rx19_split(s: &str) -> Vec<String> {
    let cs = chars(s);
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut i = 0;
    while i < cs.len() {
        if cs[i] == '\n' {
            let mut j = i + 1;
            while j < cs.len() && (cs[j] == ' ' || cs[j] == '\t') {
                j += 1;
            }
            if j < cs.len() && cs[j] == '\n' {
                out.push(std::mem::take(&mut cur));
                i = j + 1;
                continue;
            }
        }
        cur.push(cs[i]);
        i += 1;
    }
    out.push(cur);
    out
}
pub fn tab_split(s: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut in_tab = false;
    for c in s.chars() {
        if c == '\t' {
            if !in_tab {
                out.push(std::mem::take(&mut cur));
                in_tab = true;
            }
        } else {
            in_tab = false;
            cur.push(c);
        }
    }
    out.push(cur);
    out
}
pub fn gw(s: &str, sz: f64) -> f64 {
    let mut w = 0.0f64;
    for ch in s.chars() {
        if ch == ' ' || ch == '\u{a0}' {
            w += 0.3;
        } else if ch == '\u{3000}' {
            w += 1.0;
        } else if ch == '-' {
            w += 0.33;
        } else if ch == '\u{2022}' || ch == '\u{b7}' || ch == '*' {
            w += 0.42;
        } else if ch.is_ascii_digit() || crate::unitab::is_digit_char(ch) {
            w += 0.55;
        } else if matches!(ch, '.' | ',' | ')' | '(') {
            w += 0.3;
        } else if eaw_wfa(ch) {
            w += 1.0;
        } else {
            w += 0.5;
        }
    }
    w * sz
}
pub fn upper_safe(t: &str) -> R<String> {
    let mut o = String::with_capacity(t.len());
    for c in t.chars() {
        if c.is_ascii() {
            o.push(c.to_ascii_uppercase());
        } else {
            match crate::unitab2::upper_of(c) {
                Some(u) => o.push_str(u),
                None => o.push(c),
            }
        }
    }
    Ok(o)
}

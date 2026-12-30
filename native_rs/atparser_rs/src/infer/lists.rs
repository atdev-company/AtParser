// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use super::*;
use pyo3::intern;

fn inr(t: &[(u32, u32)], c: u32) -> bool {
    t.iter().any(|&(a, b)| c >= a && c <= b)
}
const SINGLES: &[u32] = &[
    0x28, 0x2a, 0x203b, 0xc8fc, 0x2d, 0x2013, 0x2014, 0x2b, 0x2022, 0xb7, 0x2219, 0x25e6, 0x2023, 0x2043, 0x25cb, 0x25cf, 0x25ce, 0x25c7, 0x25c6, 0x25a1, 0x25a0, 0x25aa, 0x25ab, 0x25b6, 0x25b7, 0x25ba,
    0x25b8, 0x27a2, 0x27a4, 0x21d2, 0x21e8, 0x2794, 0x279c, 0x2799, 0x279b, 0x279d, 0x279e, 0x2713, 0x2714, 0x2605, 0x2606, 0x274d, 0x274f, 0x2751, 0x25a3, 0x25c8, 0x25c9, 0x3147, 0xac00, 0xb098, 0xb2e4,
    0xb77c, 0xb9c8, 0xbc14, 0xc0ac, 0xc544, 0xc790, 0xcc28, 0xce74, 0xd0c0, 0xd30c, 0xd558, 0x25b3, 0xffed, 0x22c4, 0x25fe,
];
const RANGES: &[(u32, u32)] = &[(0x2460, 0x2473), (0xe000, 0xf8ff), (0xf0000, 0xffffd), (0x621, 0x64a), (0x66e, 0x6d3)];

fn is_dig(c: char) -> bool {
    c.is_ascii_digit() || crate::unitab::is_nd(c)
}
const HANGUL: &[u32] = &[0xac00, 0xb098, 0xb2e4, 0xb77c, 0xb9c8, 0xbc14, 0xc0ac, 0xc544, 0xc790, 0xcc28, 0xce74, 0xd0c0, 0xd30c, 0xd558];
pub fn list_start(t: &str) -> bool {
    let s = t.trim_start_matches(is_space);
    let mut it = s.chars();
    let c = match it.next() {
        Some(c) => c,
        None => return false,
    };
    let u = c as u32;
    let rest = it.as_str();
    let n = rest.chars().next();
    let ws_after = |r: &str, skip: usize| r.chars().nth(skip).map_or(false, is_space);
    if inr(RANGES, u) || (SINGLES.contains(&u) && u != 0x28 && !HANGUL.contains(&u)) {
        return true;
    }
    if is_dig(c) {
        let k = 1 + rest.chars().take_while(|&x| is_dig(x)).count();
        if k > 2 {
            return false;
        }
        let r2 = &rest[rest.char_indices().nth(k - 1).map_or(rest.len(), |x| x.0)..];
        let m = r2.chars().next();
        if matches!(m, Some(')') | Some('.')) && ws_after(r2, 1) {
            return true;
        }
        if m.map_or(false, is_space) {
            let after = r2.trim_start_matches(is_space).chars().next();
            return after.map_or(false, |a| !a.is_ascii() || a.is_ascii_alphabetic());
        }
        return false;
    }
    if c == '(' {
        let mut q = rest.chars();
        let f = match q.next() {
            Some(f) => f,
            None => return false,
        };
        if is_dig(f) {
            let k = 1 + q.as_str().chars().take_while(|&x| is_dig(x)).count();
            if k > 2 {
                return false;
            }
            let r2: String = rest.chars().skip(k).collect();
            return r2.starts_with(')') && ws_after(&r2, 1);
        }
        if f.is_ascii_alphabetic() || HANGUL.contains(&(f as u32)) {
            let r2 = q.as_str();
            return r2.starts_with(')') && ws_after(r2, 1);
        }
        return false;
    }
    if HANGUL.contains(&u) {
        return matches!(n, Some('.') | Some(')')) && ws_after(rest, 1);
    }
    if c == 'o' && n.map_or(false, is_space) {
        return true;
    }
    if c.is_ascii_alphabetic() && matches!(n, Some('.') | Some(')')) && ws_after(rest, 1) {
        return true;
    }
    if matches!(c, 'i' | 'v' | 'x') {
        let b = s.as_bytes();
        let mut k = 0;
        while k < b.len() && matches!(b[k], b'i' | b'v' | b'x') {
            k += 1;
        }
        if k < b.len() && matches!(b[k], b')' | b'.') && s[k + 1..].chars().next().map_or(false, is_space) {
            return true;
        }
    }
    false
}

pub fn probe(t: &str) -> bool {
    list_start(t)
}

fn walk<'py>(py: Python<'py>, bl: &B<'py>, depth: usize) -> Option<()> {
    if depth > 40 {
        return None;
    }
    let l = exact_list(bl)?;
    let (kt, kkids, krows, krole, ktext, klist, kplain) = (intern!(py, "t"), intern!(py, "kids"), intern!(py, "rows"), intern!(py, "role"), intern!(py, "text"), intern!(py, "list"), intern!(py, "plain_line"));
    for b in l.iter() {
        let d = exact_dict(&b)?;
        let t = exact_str(&dget(d, kt)??)?;
        if let Some(v) = dget(d, kplain)? {
            if truthy(&v)? {
                return None;
            }
        }
        if t == "p" {
            let role_par = match dget(d, krole)? {
                None => true,
                Some(v) => exact_str(&v)? == "paragraph",
            };
            if role_par {
                if let Some(v) = dget(d, klist)? {
                    if truthy(&v)? {
                        return None;
                    }
                }
                let txt = match dget(d, ktext)? {
                    None => String::new(),
                    Some(v) => exact_str(&v)?,
                };
                if list_start(&txt) {
                    return None;
                }
            }
        } else if t == "box" {
            walk(py, &dget(d, kkids)??, depth + 1)?;
        } else if t == "table" {
            let rows = dget(d, krows)??;
            for row in exact_list(&rows)?.iter() {
                for c in exact_list(&row)?.iter() {
                    let cd = exact_dict(&c)?;
                    walk(py, &dget(cd, kkids)??, depth + 1)?;
                }
            }
        }
    }
    Some(())
}

pub fn run(py: Python<'_>, args: &Bound<'_, PyTuple>) -> Option<Py<PyAny>> {
    if args.len() != 1 {
        return None;
    }
    let bl = args.get_item(0).ok()?;
    walk(py, &bl, 0)?;
    Some(py.None())
}

// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use crate::structure::re::{Caps, Mode, Regex};
use crate::util::{Bail, R};
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

thread_local! {
    static CACHE: RefCell<HashMap<(u64, u32), Rc<Regex>>> = RefCell::new(HashMap::new());
}
fn fx(p: &str) -> u64 {
    let mut h: u64 = 0xcbf29ce484222325;
    for &b in p.as_bytes() {
        h = (h.rotate_left(5) ^ b as u64).wrapping_mul(0x517cc1b727220a95);
    }
    h ^ p.len() as u64
}
pub fn get(p: &str, fl: u32) -> R<Rc<Regex>> {
    let key = (fx(p), fl);
    CACHE.with(|c| {
        if let Some(r) = c.borrow().get(&key) {
            return Ok(r.clone());
        }
        let r = Rc::new(Regex::compile(p, fl).map_err(|e| Bail(format!("md re {}", e)))?);
        c.borrow_mut().insert(key, r.clone());
        Ok(r)
    })
}
pub fn chars(s: &str) -> Vec<char> {
    if s.is_ascii() {
        s.bytes().map(|b| b as char).collect()
    } else {
        s.chars().collect()
    }
}
pub fn exec(re: &Regex, s: &[char], from: usize, mode: Mode, ma: bool) -> R<Option<Caps>> {
    re.exec(s, from, mode, ma).map_err(|_| Bail("md re step limit".into()))
}
pub fn slice(s: &[char], a: i64, b: i64) -> String {
    s[a as usize..b as usize].iter().collect()
}
pub fn grp(s: &[char], c: &Caps, g: usize) -> Option<String> {
    if c[2 * g] < 0 {
        None
    } else {
        Some(slice(s, c[2 * g], c[2 * g + 1]))
    }
}
pub fn gidx(re: &Regex, name: &str) -> usize {
    re.names.iter().find(|x| x.0 == name).map(|x| x.1).unwrap_or(0)
}
pub fn pstrip(s: &str) -> &str {
    crate::util::strip(s)
}
pub fn finditer(re: &Regex, s: &[char]) -> R<Vec<Caps>> {
    let mut out = vec![];
    let (mut pos, mut ma) = (0usize, false);
    while pos <= s.len() {
        match exec(re, s, pos, Mode::Search, ma)? {
            Some(c) => {
                let (a, b) = (c[0] as usize, c[1] as usize);
                ma = b == a;
                pos = b;
                out.push(c);
            }
            None => break,
        }
    }
    Ok(out)
}
pub fn sub_const(re: &Regex, s: &str, rep: &str) -> R<String> {
    let ch = chars(s);
    let ms = finditer(re, &ch)?;
    if ms.is_empty() {
        return Ok(s.to_string());
    }
    let mut out = String::with_capacity(s.len());
    let mut last = 0usize;
    for c in ms {
        out.extend(ch[last..c[0] as usize].iter());
        out.push_str(rep);
        last = c[1] as usize;
    }
    out.extend(ch[last..].iter());
    Ok(out)
}

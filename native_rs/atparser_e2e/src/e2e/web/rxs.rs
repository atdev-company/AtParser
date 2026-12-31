// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use super::rxtab::PATS;
use crate::structure::re::{Caps, Mode, Regex};
use crate::util::{Bail, R};
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

thread_local! {
    static CACHE: RefCell<Vec<Option<Rc<Regex>>>> = RefCell::new(vec![None; PATS.len()]);
}
pub fn prewarm() {
    for i in 0..PATS.len() {
        let _ = get(i);
    }
}
pub fn get(i: usize) -> R<Rc<Regex>> {
    CACHE.with(|c| {
        if let Some(Some(r)) = c.borrow().get(i) {
            return Ok(r.clone());
        }
        let (pat, fl) = PATS[i];
        let re = Rc::new(Regex::compile(pat, fl & !32).map_err(|e| Bail(format!("re.compile {}", e)))?);
        c.borrow_mut()[i] = Some(re.clone());
        Ok(re)
    })
}
fn ex(re: &Regex, ch: &[char], pos: usize, mode: Mode) -> R<Option<Caps>> {
    re.exec(ch, pos, mode, false).map_err(|_| Bail("regex step limit".into()))
}
#[inline]
pub fn chars(s: &str) -> Vec<char> {
    if s.is_ascii() {
        s.bytes().map(|b| b as char).collect()
    } else {
        s.chars().collect()
    }
}
pub fn sub_chars(ch: &[char], c: &Caps, g: usize) -> Option<String> {
    let (a, b) = (c[2 * g], c[2 * g + 1]);
    if a < 0 {
        None
    } else {
        Some(ch[a as usize..b as usize].iter().collect())
    }
}
thread_local! {
    static MEMO: RefCell<HashMap<(u8, usize), HashMap<String, bool>>> = RefCell::new(HashMap::new());
}
fn memo(kind: u8, i: usize, s: &str, mode: Mode) -> R<bool> {
    if s.len() > 300 {
        let re = get(i)?;
        return Ok(ex(&re, &chars(s), 0, mode)?.is_some());
    }
    if let Some(v) = MEMO.with(|m| m.borrow().get(&(kind, i)).and_then(|h| h.get(s).copied())) {
        return Ok(v);
    }
    let re = get(i)?;
    let v = ex(&re, &chars(s), 0, mode)?.is_some();
    MEMO.with(|m| {
        let mut m = m.borrow_mut();
        let h = m.entry((kind, i)).or_default();
        if h.len() > 20000 {
            h.clear();
        }
        h.insert(s.to_string(), v);
    });
    Ok(v)
}
pub fn search(i: usize, s: &str) -> R<bool> {
    memo(0, i, s, Mode::Search)
}
pub fn matches(i: usize, s: &str) -> R<bool> {
    memo(1, i, s, Mode::Match)
}
pub fn fullmatch(i: usize, s: &str) -> R<bool> {
    memo(2, i, s, Mode::Full)
}
pub fn search_g(i: usize, s: &str) -> R<Option<Vec<Option<String>>>> {
    let re = get(i)?;
    let ch = chars(s);
    Ok(ex(&re, &ch, 0, Mode::Search)?.map(|c| (0..=re.ngroups).map(|g| sub_chars(&ch, &c, g)).collect()))
}
pub fn match_g(i: usize, s: &str) -> R<Option<(Vec<Option<String>>, usize)>> {
    let re = get(i)?;
    let ch = chars(s);
    Ok(ex(&re, &ch, 0, Mode::Match)?.map(|c| ((0..=re.ngroups).map(|g| sub_chars(&ch, &c, g)).collect(), c[1] as usize)))
}
pub fn fullmatch_g(i: usize, s: &str) -> R<Option<Vec<Option<String>>>> {
    let re = get(i)?;
    let ch = chars(s);
    Ok(ex(&re, &ch, 0, Mode::Full)?.map(|c| (0..=re.ngroups).map(|g| sub_chars(&ch, &c, g)).collect()))
}
pub fn finditer(i: usize, s: &str) -> R<Vec<Caps>> {
    let re = get(i)?;
    let ch = chars(s);
    let mut out = vec![];
    let mut pos = 0;
    while pos <= ch.len() {
        match ex(&re, &ch, pos, Mode::Search)? {
            Some(c) => {
                if c[1] == c[0] {
                    return Err(Bail("empty match".into()));
                }
                pos = c[1] as usize;
                out.push(c);
            }
            None => break,
        }
    }
    Ok(out)
}
pub fn sub(i: usize, repl: &str, s: &str) -> R<String> {
    let re = get(i)?;
    let ch = chars(s);
    let mut out = String::with_capacity(s.len());
    let mut pos = 0;
    let mut last = 0;
    while pos <= ch.len() {
        match ex(&re, &ch, pos, Mode::Search)? {
            Some(c) => {
                if c[1] == c[0] {
                    return Err(Bail("empty match".into()));
                }
                out.extend(&ch[last..c[0] as usize]);
                out.push_str(repl);
                pos = c[1] as usize;
                last = pos;
            }
            None => break,
        }
    }
    out.extend(&ch[last..]);
    Ok(out)
}
pub fn split(i: usize, s: &str) -> R<Vec<String>> {
    let re = get(i)?;
    let ch = chars(s);
    let mut out = vec![];
    let mut pos = 0;
    let mut last = 0;
    while pos <= ch.len() {
        match ex(&re, &ch, pos, Mode::Search)? {
            Some(c) => {
                if c[1] == c[0] {
                    return Err(Bail("empty match".into()));
                }
                out.push(ch[last..c[0] as usize].iter().collect::<String>());
                pos = c[1] as usize;
                last = pos;
            }
            None => break,
        }
    }
    out.push(ch[last..].iter().collect::<String>());
    Ok(out)
}

thread_local! {
    // keyed by where the pattern text lies, so a lookup does not hash the whole pattern
    static PCACHE: RefCell<crate::tir::rx::FxMap<(usize, usize, u32), Rc<Regex>>> = RefCell::new(Default::default());
}
pub fn pat(p: &'static str, fl: u32) -> R<Rc<Regex>> {
    PCACHE.with(|c| {
        let key = (p.as_ptr() as usize, p.len(), fl);
        if let Some(r) = c.borrow().get(&key) {
            return Ok(r.clone());
        }
        let re = Rc::new(Regex::compile(p, fl).map_err(|e| Bail(format!("re.compile {}", e)))?);
        c.borrow_mut().insert(key, re.clone());
        Ok(re)
    })
}
pub fn p_search(p: &'static str, fl: u32, s: &str) -> R<bool> {
    let re = pat(p, fl)?;
    Ok(ex(&re, &chars(s), 0, Mode::Search)?.is_some())
}
pub fn p_match(p: &'static str, fl: u32, s: &str) -> R<bool> {
    let re = pat(p, fl)?;
    Ok(ex(&re, &chars(s), 0, Mode::Match)?.is_some())
}
pub fn p_full(p: &'static str, fl: u32, s: &str) -> R<bool> {
    let re = pat(p, fl)?;
    Ok(ex(&re, &chars(s), 0, Mode::Full)?.is_some())
}
pub fn p_full_g(p: &'static str, fl: u32, s: &str) -> R<Option<Vec<Option<String>>>> {
    let re = pat(p, fl)?;
    let ch = chars(s);
    Ok(ex(&re, &ch, 0, Mode::Full)?.map(|c| (0..=re.ngroups).map(|g| sub_chars(&ch, &c, g)).collect()))
}
pub fn p_sub(p: &'static str, fl: u32, repl: &str, s: &str) -> R<String> {
    let re = pat(p, fl)?;
    let ch = chars(s);
    let mut out = String::with_capacity(s.len());
    let (mut pos, mut last) = (0usize, 0usize);
    while pos <= ch.len() {
        match ex(&re, &ch, pos, Mode::Search)? {
            Some(c) => {
                if c[1] == c[0] {
                    return Err(Bail("empty match".into()));
                }
                out.extend(&ch[last..c[0] as usize]);
                out.push_str(repl);
                pos = c[1] as usize;
                last = pos;
            }
            None => break,
        }
    }
    out.extend(&ch[last..]);
    Ok(out)
}

// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use super::rx::Rx;
use crate::structure::re::{Mode, Regex};
use crate::structure::tables;
use crate::util::{is_space, Bail, R};
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

thread_local! {
    static TCACHE: RefCell<super::rx::FxMap<(usize, usize), Rc<Regex>>> = RefCell::new(Default::default());
    static DCACHE: RefCell<HashMap<(String, u32), Rc<Regex>>> = RefCell::new(HashMap::new());
}
fn get_t(r: Rx) -> R<Rc<Regex>> {
    let key = (r.0.as_ptr() as usize, r.1);
    TCACHE.with(|c| {
        if let Some(x) = c.borrow().get(&key) {
            return Ok(x.clone());
        }
        let (pat, fl) = r.0[r.1];
        let re = Rc::new(Regex::compile(pat, fl & !32).map_err(|e| Bail(format!("re.compile {}", e)))?);
        c.borrow_mut().insert(key, re.clone());
        Ok(re)
    })
}
fn get_d(pat: &str, flags: u32) -> R<Rc<Regex>> {
    DCACHE.with(|c| {
        let key = (pat.to_string(), flags);
        if let Some(x) = c.borrow().get(&key) {
            return Ok(x.clone());
        }
        let re = Rc::new(Regex::compile(pat, flags & !32).map_err(|e| Bail(format!("re.compile {}", e)))?);
        c.borrow_mut().insert(key, re.clone());
        Ok(re)
    })
}
pub struct Mt {
    pub chars: Vec<char>,
    pub caps: Vec<i64>,
}
impl Mt {
    pub fn group(&self, g: usize) -> Option<String> {
        let (a, b) = (self.caps[2 * g], self.caps[2 * g + 1]);
        if a < 0 {
            None
        } else {
            Some(self.chars[a as usize..b as usize].iter().collect())
        }
    }
    pub fn start(&self, g: usize) -> usize {
        self.caps[2 * g] as usize
    }
    pub fn end(&self, g: usize) -> usize {
        self.caps[2 * g + 1] as usize
    }
    pub fn after(&self) -> String {
        self.chars[self.end(0)..].iter().collect()
    }
}
fn run(re: &Regex, s: &str, mode: Mode) -> R<Option<Mt>> {
    if re.misses_start(s, &mode) { return Ok(None); }
    let chars = super::rx::to_chars(s);
    match re.exec(&chars, 0, mode, false).map_err(|_| Bail("regex step limit".into()))? {
        Some(caps) => Ok(Some(Mt { chars, caps })),
        None => Ok(None),
    }
}
pub fn rmatch(r: Rx, s: &str) -> R<Option<Mt>> {
    run(&*get_t(r)?, s, Mode::Match)
}
pub fn rsearch(r: Rx, s: &str) -> R<Option<Mt>> {
    run(&*get_t(r)?, s, Mode::Search)
}
pub fn rfull(r: Rx, s: &str) -> R<Option<Mt>> {
    run(&*get_t(r)?, s, Mode::Full)
}
pub fn dmatch(pat: &str, flags: u32, s: &str) -> R<Option<Mt>> {
    run(&*get_d(pat, flags)?, s, Mode::Match)
}
pub fn sub_const(r: Rx, s: &str, repl: &str) -> R<String> {
    if let Some(out) = super::rx::keep_word_chars(r, s, repl) { return Ok(out); }
    let re = get_t(r)?;
    let chars = super::rx::to_chars(s);
    let mut out = String::with_capacity(s.len());
    let mut pos = 0usize;
    let mut last = 0usize;
    while pos <= chars.len() {
        match re.exec(&chars, pos, Mode::Search, false).map_err(|_| Bail("regex step limit".into()))? {
            Some(c) => {
                let (a, b) = (c[0] as usize, c[1] as usize);
                if a == b {
                    return Err(Bail("sub: empty match".into()));
                }
                out.extend(chars[last..a].iter());
                out.push_str(repl);
                last = b;
                pos = b;
            }
            None => break,
        }
    }
    out.extend(chars[last..].iter());
    Ok(out)
}
pub fn sub_nl(s: &str) -> String {
    if !s.contains('\n') {
        return s.to_string();
    }
    let mut out = String::with_capacity(s.len());
    let cs: Vec<char> = s.chars().collect();
    let mut i = 0;
    while i < cs.len() {
        if is_space(cs[i]) {
            let mut j = i;
            let mut nl = false;
            while j < cs.len() && is_space(cs[j]) {
                if cs[j] == '\n' {
                    nl = true;
                }
                j += 1;
            }
            if nl {
                out.push(' ');
            } else {
                out.extend(cs[i..j].iter());
            }
            i = j;
        } else {
            out.push(cs[i]);
            i += 1;
        }
    }
    out
}
pub fn sub_ws(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut in_ws = false;
    for ch in s.chars() {
        if is_space(ch) {
            if !in_ws {
                out.push(' ');
            }
            in_ws = true;
        } else {
            in_ws = false;
            out.push(ch);
        }
    }
    out
}
pub fn nonws_len(s: &str) -> usize {
    s.chars().filter(|c| !is_space(*c)).count()
}
fn inr(t: &[(u32, u32)], u: u32) -> bool {
    t.binary_search_by(|&(a, b)| if u < a { std::cmp::Ordering::Greater } else if u > b { std::cmp::Ordering::Less } else { std::cmp::Ordering::Equal }).is_ok()
}
pub fn isalpha(c: char) -> bool {
    if c.is_ascii() {
        c.is_ascii_alphabetic()
    } else {
        inr(tables::ALPHA, c as u32)
    }
}
pub fn isupper1(c: char) -> bool {
    inr(tables::ISUPPER, c as u32)
}
pub fn lower1(c: char) -> String {
    if c.is_ascii() {
        return c.to_ascii_lowercase().to_string();
    }
    if c == '\u{3a3}' {
        return "\u{3c3}".to_string();
    }
    match tables::LOWER.binary_search_by_key(&(c as u32), |e| e.0) {
        Ok(i) => tables::LOWER[i].1.to_string(),
        Err(_) => c.to_string(),
    }
}
pub fn upper1(c: char) -> String {
    if c.is_ascii() {
        return c.to_ascii_uppercase().to_string();
    }
    match tables::UPPERF.binary_search_by_key(&(c as u32), |e| e.0) {
        Ok(i) => tables::UPPERF[i].1.to_string(),
        Err(_) => c.to_string(),
    }
}
pub fn py_lower(s: &str) -> R<String> {
    if s.is_ascii() {
        return Ok(s.to_ascii_lowercase());
    }
    Ok(crate::structure::pylower::lower_full(s))
}
pub fn arrow_name(c: char) -> bool {
    crate::structure::rtm::arrow_name(c)
}
pub fn islower1(c: char) -> bool {
    inr(tables::ISLOWER, c as u32)
}
pub fn round1(x: f64) -> R<f64> {
    if crate::util::half_point(x) { return Ok(x); }
    if !x.is_finite() {
        return Err(Bail("round non-finite".into()));
    }
    format!("{:.1}", x).parse::<f64>().map_err(|_| Bail("round parse".into()))
}
pub fn strip_chars<'a>(s: &'a str, chars: &str) -> &'a str {
    s.trim_matches(|c| chars.contains(c))
}
pub fn any_caseless_alpha(s: &str) -> bool {
    s.chars().any(|c| isalpha(c) && lower1(c) == upper1(c))
}

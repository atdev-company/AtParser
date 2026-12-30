// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use crate::structure::re::{Caps, Mode, Regex};
use crate::util::{is_space, Bail, R};
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

pub struct Pat(pub &'static str, pub u32);

thread_local! {
    static CACHE: RefCell<HashMap<usize, Rc<Regex>>> = RefCell::new(HashMap::new());
}
fn get(p: &'static Pat) -> R<Rc<Regex>> {
    let key = p as *const Pat as usize;
    CACHE.with(|c| {
        if let Some(r) = c.borrow().get(&key) {
            return Ok(r.clone());
        }
        let re = Regex::compile(p.0, p.1 & !32).map_err(|e| Bail(format!("re.compile {}", e)))?;
        let re = Rc::new(re);
        c.borrow_mut().insert(key, re.clone());
        Ok(re)
    })
}
pub struct Mt {
    pub chars: Vec<char>,
    pub caps: Caps,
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
    pub fn end(&self) -> usize {
        self.caps[1] as usize
    }
}
fn run(p: &'static Pat, s: &str, mode: Mode) -> R<Option<Mt>> {
    let re = get(p)?;
    let chars: Vec<char> = s.chars().collect();
    match re.exec(&chars, 0, mode, false).map_err(|_| Bail("regex step limit".into()))? {
        Some(caps) => Ok(Some(Mt { chars, caps })),
        None => Ok(None),
    }
}
pub fn search(p: &'static Pat, s: &str) -> R<Option<Mt>> {
    run(p, s, Mode::Search)
}
pub fn match_(p: &'static Pat, s: &str) -> R<Option<Mt>> {
    run(p, s, Mode::Match)
}
pub fn fullmatch(p: &'static Pat, s: &str) -> R<Option<Mt>> {
    run(p, s, Mode::Full)
}
pub fn is_search(p: &'static Pat, s: &str) -> R<bool> {
    Ok(search(p, s)?.is_some())
}
pub fn is_match(p: &'static Pat, s: &str) -> R<bool> {
    Ok(match_(p, s)?.is_some())
}
pub fn is_full(p: &'static Pat, s: &str) -> R<bool> {
    Ok(fullmatch(p, s)?.is_some())
}
pub fn finditer(p: &'static Pat, s: &str) -> R<(Vec<char>, Vec<Caps>)> {
    let re = get(p)?;
    let chars: Vec<char> = s.chars().collect();
    let mut out = Vec::new();
    let (mut pos, mut ma) = (0usize, false);
    while pos <= chars.len() {
        match re.exec(&chars, pos, Mode::Search, ma).map_err(|_| Bail("regex step limit".into()))? {
            Some(c) => {
                let (a, b) = (c[0] as usize, c[1] as usize);
                ma = b == a;
                pos = b;
                out.push(c);
            }
            None => break,
        }
    }
    Ok((chars, out))
}
pub fn collect(ch: &[char], a: i64, b: i64) -> String {
    ch[a as usize..b as usize].iter().collect()
}

pub fn split_ws(s: &str) -> impl Iterator<Item = &str> {
    s.split(is_space).filter(|x| !x.is_empty())
}
pub fn collapse_ws(s: &str) -> String {
    let mut o = String::with_capacity(s.len());
    let mut inrun = false;
    for c in s.chars() {
        if is_space(c) {
            if !inrun {
                o.push(' ');
                inrun = true;
            }
        } else {
            inrun = false;
            o.push(c);
        }
    }
    o
}
pub fn remove_ws(s: &str) -> String {
    s.chars().filter(|c| !is_space(*c)).collect()
}
pub fn nows_len(s: &str) -> usize {
    s.chars().filter(|c| !is_space(*c)).count()
}
pub fn sub_rx26(s: &str) -> String {
    let mut o = String::with_capacity(s.len());
    let mut inrun = false;
    for c in s.chars() {
        if matches!(c, ' ' | '\t' | '\r' | '\x0c' | '\x0b' | '\u{a0}') {
            if !inrun {
                o.push(' ');
                inrun = true;
            }
        } else {
            inrun = false;
            o.push(c);
        }
    }
    o
}
pub fn sub_rx7(s: &str) -> String {
    if !s.contains('\n') {
        return s.to_string();
    }
    let b: Vec<char> = s.chars().collect();
    let mut o = String::with_capacity(s.len());
    let mut i = 0;
    while i < b.len() {
        let mut j = i;
        while j < b.len() && b[j] == ' ' {
            j += 1;
        }
        if j < b.len() && b[j] == '\n' {
            j += 1;
            while j < b.len() && b[j] == ' ' {
                j += 1;
            }
            o.push('\n');
            i = j;
        } else {
            o.push(b[i]);
            i += 1;
        }
    }
    o
}
pub fn sub_nl_runs(s: &str) -> String {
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
pub fn wsnorm(s: &str) -> String {
    sub_rx7(&sub_rx26(s))
}
pub fn char_len(s: &str) -> usize {
    s.chars().count()
}
pub fn first_is_space(s: &str) -> bool {
    s.chars().next().map(is_space).unwrap_or(false)
}
pub fn last_is_space(s: &str) -> bool {
    s.chars().next_back().map(is_space).unwrap_or(false)
}
pub fn pyfloat_digits(s: &str) -> R<f64> {
    if !s.is_ascii() {
        return Err(Bail("float-unicode".into()));
    }
    let t = s.strip_prefix('-').unwrap_or(s);
    let dots = t.bytes().filter(|b| *b == b'.').count();
    let digits = t.bytes().filter(|b| b.is_ascii_digit()).count();
    if dots > 1 || digits == 0 || !t.bytes().all(|b| b.is_ascii_digit() || b == b'.') {
        return Err(Bail("float ValueError".into()));
    }
    s.parse::<f64>().map_err(|_| Bail("float parse".into()))
}
pub fn round1(x: f64) -> f64 {
    format!("{:.1}", x).parse::<f64>().unwrap_or(x)
}

pub fn pjoin(a: &str, b: &str) -> String {
    if b.starts_with('/') {
        return b.to_string();
    }
    if a.is_empty() {
        return b.to_string();
    }
    if a.ends_with('/') {
        format!("{}{}", a, b)
    } else {
        format!("{}/{}", a, b)
    }
}
pub fn pnormpath(path: &str) -> String {
    if path.is_empty() {
        return ".".to_string();
    }
    let mut initial = 0;
    if path.starts_with('/') {
        initial = 1;
        if path.starts_with("//") && !path.starts_with("///") {
            initial = 2;
        }
    }
    let mut comps: Vec<&str> = Vec::new();
    for c in path.split('/') {
        if c.is_empty() || c == "." {
            continue;
        }
        if c != ".." || (initial == 0 && comps.is_empty()) || comps.last().map(|l| *l == "..").unwrap_or(false) {
            comps.push(c);
        } else if !comps.is_empty() {
            comps.pop();
        }
    }
    let mut p = comps.join("/");
    if initial > 0 {
        p = format!("{}{}", "/".repeat(initial), p);
    }
    if p.is_empty() {
        ".".to_string()
    } else {
        p
    }
}
pub fn pdirname(p: &str) -> String {
    match p.rfind('/') {
        None => String::new(),
        Some(i) => {
            let head = &p[..i + 1];
            if head.bytes().all(|b| b == b'/') {
                head.to_string()
            } else {
                head.trim_end_matches('/').to_string()
            }
        }
    }
}

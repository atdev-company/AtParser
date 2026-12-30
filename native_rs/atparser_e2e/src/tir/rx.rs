// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use crate::structure::re::{Caps, Mode, Regex};
use crate::util::{Bail, R};
use std::cell::RefCell;
use std::rc::Rc;

#[derive(Default, Clone, Copy)]
pub struct Fx(u64);
impl std::hash::Hasher for Fx {
    fn finish(&self) -> u64 {
        self.0
    }
    fn write(&mut self, b: &[u8]) {
        let mut h = self.0;
        let mut it = b.chunks_exact(8);
        for c in &mut it {
            h = (h.rotate_left(5) ^ u64::from_le_bytes([c[0], c[1], c[2], c[3], c[4], c[5], c[6], c[7]])).wrapping_mul(0x517cc1b727220a95);
        }
        let r = it.remainder();
        if !r.is_empty() {
            let mut v = 0u64;
            let mut end = r.len();
            if end & 1 != 0 {
                end -= 1;
                v = r[end] as u64;
            }
            if end & 2 != 0 {
                end -= 2;
                v = v << 16 | u16::from_le_bytes([r[end], r[end + 1]]) as u64;
            }
            if end == 4 {
                v = v << 32 | u32::from_le_bytes([r[0], r[1], r[2], r[3]]) as u64;
            }
            h = (h.rotate_left(5) ^ v).wrapping_mul(0x517cc1b727220a95);
        }
        self.0 = h;
    }
    fn write_u64(&mut self, i: u64) {
        self.0 = (self.0.rotate_left(5) ^ i).wrapping_mul(0x517cc1b727220a95);
    }
    fn write_usize(&mut self, i: usize) {
        self.write_u64(i as u64)
    }
    fn write_u32(&mut self, i: u32) {
        self.write_u64(i as u64)
    }
}
pub type FxBuild = std::hash::BuildHasherDefault<Fx>;
pub type FxMap<K, V> = std::collections::HashMap<K, V, FxBuild>;

pub type Tab = &'static [(&'static str, u32)];
thread_local! {
    static LASTS: RefCell<(String, Vec<char>)> = RefCell::new((String::new(), Vec::new()));
    static CACHE: RefCell<FxMap<(usize, usize), Rc<Regex>>> = RefCell::new(FxMap::default());
    static SCR: RefCell<Vec<char>> = RefCell::new(Vec::new());
}

pub fn to_chars(s: &str) -> Vec<char> {
    let mut v = Vec::with_capacity(s.len());
    fill(&mut v, s);
    v
}
#[inline]
pub fn fill(v: &mut Vec<char>, s: &str) {
        v.clear();
        v.reserve(s.len());
        unsafe {
            let p = v.as_mut_ptr();
            let mut n = 0usize;
            if s.is_ascii() {
                for b in s.bytes() {
                    *p.add(n) = b as char;
                    n += 1;
                }
            } else {
                for c in s.chars() {
                    *p.add(n) = c;
                    n += 1;
                }
            }
            v.set_len(n);
        }
}

#[derive(Clone, Copy)]
pub struct Rx(pub Tab, pub usize);

fn get(r: Rx) -> R<Rc<Regex>> {
    let key = (r.0.as_ptr() as usize, r.1);
    CACHE.with(|c| {
        if let Some(x) = c.borrow().get(&key) {
            return Ok(x.clone());
        }
        let (pat, fl) = r.0[r.1];
        let re = Regex::compile(pat, fl & !32).map_err(|e| Bail(format!("re.compile {}", e)))?;
        let re = Rc::new(re);
        c.borrow_mut().insert(key, re.clone());
        Ok(re)
    })
}

pub struct M {
    pub chars: Vec<char>,
    pub caps: Caps,
}
impl M {
    pub fn group(&self, g: usize) -> Option<String> {
        let (a, b) = (self.caps[2 * g], self.caps[2 * g + 1]);
        if a < 0 {
            None
        } else {
            Some(self.chars[a as usize..b as usize].iter().collect())
        }
    }
    pub fn start(&self, g: usize) -> i64 {
        self.caps[2 * g]
    }
    pub fn end(&self, g: usize) -> i64 {
        self.caps[2 * g + 1]
    }
}

fn with_chars<T>(s: &str, f: impl FnOnce(&[char]) -> T) -> T {
    LASTS.with(|l| {
        let mut l = l.borrow_mut();
        if l.0 != s {
            l.0.clear();
            l.0.push_str(s);
            let (st, v) = &mut *l;
            fill(v, st);
        }
        f(&l.1)
    })
}
fn run(r: Rx, s: &str, mode: Mode) -> R<bool> {
    let re = get(r)?;
    if re.misses_start(s, &mode) { return Ok(false); }
    if matches!(mode, Mode::Search) {
        if let Some(found) = re.search_class(s) { return Ok(found); }
    }
    with_chars(s, |v| re.exec(v, 0, mode, false).map(|m| m.is_some()).map_err(|_| Bail("regex step limit".into())))
}
pub fn is_match(r: Rx, s: &str) -> R<bool> {
    run(r, s, Mode::Match)
}
pub fn is_search(r: Rx, s: &str) -> R<bool> {
    run(r, s, Mode::Search)
}
pub fn is_full(r: Rx, s: &str) -> R<bool> {
    run(r, s, Mode::Full)
}
pub fn search(r: Rx, s: &str) -> R<Option<M>> {
    let re = get(r)?;
    if re.misses_start(s, &Mode::Search) { return Ok(None); }
    with_chars(s, |v| {
        let found = re.exec(v, 0, Mode::Search, false).map_err(|_| Bail("regex step limit".into()))?;
        Ok(found.map(|caps| M { chars: v.to_vec(), caps }))
    })
}
pub fn match_at_start(r: Rx, s: &str) -> R<Option<M>> {
    let re = get(r)?;
    if re.misses_start(s, &Mode::Match) { return Ok(None); }
    with_chars(s, |v| {
        let found = re.exec(v, 0, Mode::Match, false).map_err(|_| Bail("regex step limit".into()))?;
        Ok(found.map(|caps| M { chars: v.to_vec(), caps }))
    })
}
pub fn fullmatch(r: Rx, s: &str) -> R<Option<M>> {
    let re = get(r)?;
    if re.misses_start(s, &Mode::Full) { return Ok(None); }
    with_chars(s, |v| {
        let found = re.exec(v, 0, Mode::Full, false).map_err(|_| Bail("regex step limit".into()))?;
        Ok(found.map(|caps| M { chars: v.to_vec(), caps }))
    })
}
pub fn findall_count(r: Rx, s: &str) -> R<usize> {
    let re = get(r)?;
    let chars: Vec<char> = to_chars(s);
    let (mut pos, mut n, mut ma) = (0usize, 0usize, false);
    while pos <= chars.len() {
        match re.exec(&chars, pos, Mode::Search, ma).map_err(|_| Bail("regex step limit".into()))? {
            Some(c) => {
                n += 1;
                let (a, b) = (c[0] as usize, c[1] as usize);
                ma = b == a;
                pos = b;
            }
            None => break,
        }
    }
    Ok(n)
}

pub fn prewarm() {
    use super::rxdata as D;
    for tab in [D::structure::PATS, D::headtree::PATS, D::dxrecall::PATS, D::ladder::PATS] {
        for i in 0..tab.len() {
            let _ = get(Rx(tab, i));
        }
    }
}

pub fn keep_word_chars(r: Rx, s: &str, repl: &str) -> Option<String> {
    if repl.is_empty() && matches!(r.0[r.1], (r"\W" | r"\W+", 32)) {
        let mut out = String::with_capacity(s.len());
        out.extend(s.chars().filter(|&c| crate::unitab2::is_w(c)));
        return Some(out);
    }
    None
}

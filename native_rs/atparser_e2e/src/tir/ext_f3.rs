// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use super::rx::{Rx, M};
use crate::structure::re::{Mode, Regex};
use crate::util::{Bail, R};
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

thread_local! {
    static CACHE: RefCell<super::rx::FxMap<(usize, usize), Rc<Regex>>> = RefCell::new(Default::default());
}
fn get(r: Rx) -> R<Rc<Regex>> {
    let key = (r.0.as_ptr() as usize, r.1);
    CACHE.with(|c| {
        if let Some(x) = c.borrow().get(&key) {
            return Ok(x.clone());
        }
        let (pat, fl) = r.0[r.1];
        let re = Rc::new(Regex::compile(pat, fl & !32).map_err(|e| Bail(format!("re.compile {}", e)))?);
        c.borrow_mut().insert(key, re.clone());
        Ok(re)
    })
}
pub fn match_(r: Rx, s: &str) -> R<Option<M>> {
    let re = get(r)?;
    if re.misses_start(s, &Mode::Match) { return Ok(None); }
    let chars = super::rx::to_chars(s);
    match re.exec(&chars, 0, Mode::Match, false).map_err(|_| Bail("regex step limit".into()))? {
        Some(caps) => Ok(Some(M { chars, caps })),
        None => Ok(None),
    }
}
pub fn sub(r: Rx, repl: &str, s: &str) -> R<String> {
    if let Some(out) = super::rx::keep_word_chars(r, s, repl) { return Ok(out); }
    let re = get(r)?;
    let chars = super::rx::to_chars(s);
    let mut out = String::with_capacity(s.len());
    let (mut pos, mut last, mut ma) = (0usize, 0usize, false);
    while pos <= chars.len() {
        match re.exec(&chars, pos, Mode::Search, ma).map_err(|_| Bail("regex step limit".into()))? {
            Some(c) => {
                let (a, b) = (c[0] as usize, c[1] as usize);
                out.extend(chars[last..a].iter());
                out.push_str(repl);
                last = b;
                ma = b == a;
                pos = b;
            }
            None => break,
        }
    }
    out.extend(chars[last..].iter());
    Ok(out)
}
pub fn py_lower(s: &str) -> R<String> {
    if s.is_ascii() {
        return Ok(s.to_ascii_lowercase());
    }
    let mut out = String::with_capacity(s.len());
    let mut has_sigma = false;
    for c in s.chars() {
        if c == '\u{130}' {
            return Err(Bail("lower special".into()));
        }
        has_sigma |= c == '\u{3a3}';
        out.push(crate::structure::re::slower(c));
    }
    if has_sigma {
        return Ok(crate::structure::pylower::lower_full(s));
    }
    Ok(out)
}

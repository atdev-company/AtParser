// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use super::pats_gen::PATS;
use crate::structure::re::{Caps, Mode, Regex};
use crate::util::{Bail, R};
use std::cell::RefCell;
use std::rc::Rc;

thread_local! {
    static CACHE: RefCell<Vec<Option<Rc<Regex>>>> = RefCell::new(vec![None; PATS.len()]);
}

pub fn get(i: usize) -> R<Rc<Regex>> {
    CACHE.with(|c| {
        let mut c = c.borrow_mut();
        if let Some(r) = &c[i] {
            return Ok(r.clone());
        }
        let (pat, fl) = PATS[i];
        let re = Rc::new(Regex::compile(pat, fl & !32).map_err(|e| Bail(format!("re.compile {}", e)))?);
        c[i] = Some(re.clone());
        Ok(re)
    })
}
pub fn prewarm() {
    for i in 0..PATS.len() {
        let _ = get(i);
    }
}
pub fn m(i: usize, s: &[char]) -> R<Option<Caps>> {
    get(i)?.exec(s, 0, Mode::Match, false).map_err(|_| Bail("regex step limit".into()))
}
pub fn search(i: usize, s: &[char]) -> R<Option<Caps>> {
    get(i)?.exec(s, 0, Mode::Search, false).map_err(|_| Bail("regex step limit".into()))
}
pub fn chars(s: &str) -> Vec<char> {
    s.chars().collect()
}
pub fn grp(s: &[char], caps: &Caps, g: usize) -> Option<String> {
    let (a, b) = (caps[2 * g], caps[2 * g + 1]);
    if a < 0 {
        None
    } else {
        Some(s[a as usize..b as usize].iter().collect())
    }
}

// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use crate::structure::re::{Caps, Mode, Regex};
use crate::util::{Bail, R};
use std::cell::RefCell;
use std::rc::Rc;

thread_local! {
    static CACHE: RefCell<Vec<(usize, Rc<Regex>)>> = RefCell::new(Vec::new());
}
pub fn get(pat: &'static str, flags: u32) -> R<Rc<Regex>> {
    let key = pat.as_ptr() as usize;
    CACHE.with(|c| {
        if let Some(e) = c.borrow().iter().find(|e| e.0 == key) {
            return Ok(e.1.clone());
        }
        let re = Rc::new(Regex::compile(pat, flags).map_err(|e| Bail(format!("re.compile {}", e)))?);
        c.borrow_mut().push((key, re.clone()));
        Ok(re)
    })
}
pub fn exec(pat: &'static str, flags: u32, s: &[char], from: usize, mode: Mode) -> R<Option<Caps>> {
    let re = get(pat, flags)?;
    re.exec(s, from, mode, false).map_err(|_| Bail("regex step limit".into()))
}
pub fn group(s: &[char], caps: &Caps, g: usize) -> Option<String> {
    let (a, b) = (caps[2 * g], caps[2 * g + 1]);
    if a < 0 {
        None
    } else {
        Some(s[a as usize..b as usize].iter().collect())
    }
}

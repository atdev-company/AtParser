// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use crate::structure::re::{Caps, Mode, Regex};
use crate::util::{Bail, R};
use std::cell::RefCell;
use std::rc::Rc;

pub const ALPHA: usize = 1;
pub const AND_OR: usize = 2;
pub const LEADIN: usize = 3;
pub const NUMLEAD: usize = 4;
pub const NUMLEAD2: usize = 5;
pub const SUP: usize = 6;
pub const SUP_LB: usize = 7;
pub const NOTE: usize = 8;
pub const UREF: usize = 9;

const USUP: &str = "\\u2070\\u00b9\\u00b2\\u00b3\\u2074\\u2075\\u2076\\u2077\\u2078\\u2079";
thread_local! {
    static PATS: Vec<(String, u32)> = vec![
        (String::new(), 0),
        ("^\\s*\\(?([a-z])[.)]+[\\s\\u00a0]+\\S".to_string(), 32),
        ("(and|or|and/or)[.;]?".to_string(), 34),
        ("[:,]\\s*$".to_string(), 32),
        ("\\s*\\(?\\d+[.)]\\s".to_string(), 32),
        ("\\s*\\(?\\d+[.)]".to_string(), 32),
        ("\\ufff9(\\d{1,3})(?:\\ufffa([^\\ufffb]*))?\\ufffb".to_string(), 32),
        ("(?<=\\S)\\ufff9(\\d{1,3})(?:\\ufffa([^\\ufffb]*))?\\ufffb".to_string(), 32),
        (format!("^\\s*(?:\\ufff9(?P<s>\\d{{1,3}})(?:\\ufffa[^\\ufffb]*)?\\ufffb\\s*|(?P<u>[{u}]{{1,3}})\\s*|\\((?P<p>\\d{{1,3}})\\)\\s+|\\[(?P<b>\\d{{1,3}})\\]\\s+|(?P<r>\\d{{1,3}})\\)\\s*|(?P<d>\\d{{1,3}})\\s+)(?P<rest>\\S.*)$", u = USUP), 32 | 16),
        (format!("(?<=[^\\s\\d{u}])([{u}]{{1,2}})(?![{u}\\d])", u = USUP), 32),
    ];
    static CACHE: RefCell<Vec<Option<Rc<Regex>>>> = RefCell::new(vec![None; 16]);
}

pub fn get(i: usize) -> R<Rc<Regex>> {
    CACHE.with(|c| {
        if let Some(Some(r)) = c.borrow().get(i) {
            return Ok(r.clone());
        }
        let (pat, fl) = PATS.with(|p| p[i].clone());
        let re = Rc::new(Regex::compile(&pat, fl & !32).map_err(|e| Bail(format!("re.compile {}", e)))?);
        c.borrow_mut()[i] = Some(re.clone());
        Ok(re)
    })
}
pub fn exec(re: &Regex, chars: &[char], pos: usize, mode: Mode) -> R<Option<Caps>> {
    re.exec(chars, pos, mode, false).map_err(|_| Bail("regex step limit".into()))
}
pub fn finditer(re: &Regex, chars: &[char]) -> R<Vec<Caps>> {
    let mut out = vec![];
    let mut pos = 0;
    while pos <= chars.len() {
        match exec(re, chars, pos, Mode::Search)? {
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
pub fn grp(chars: &[char], c: &Caps, g: usize) -> Option<String> {
    let (a, b) = (c[2 * g], c[2 * g + 1]);
    if a < 0 {
        None
    } else {
        Some(chars[a as usize..b as usize].iter().collect())
    }
}

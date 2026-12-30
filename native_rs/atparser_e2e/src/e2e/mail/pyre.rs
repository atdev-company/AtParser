// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use crate::structure::re::{Caps, Mode, Regex};
use crate::util::{Bail, R};
use std::cell::RefCell;

thread_local! {
    static OVER: std::cell::Cell<bool> = std::cell::Cell::new(false);
}
fn over<T>(v: T) -> T {
    OVER.with(|c| c.set(true));
    v
}
pub fn take_over() -> bool {
    OVER.with(|c| c.replace(false))
}

pub struct Re(pub Regex);
pub struct Mt {
    pub chars: std::rc::Rc<Vec<char>>,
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
    pub fn gs(&self, g: usize) -> String {
        self.group(g).unwrap_or_default()
    }
    pub fn start(&self, g: usize) -> usize {
        self.caps[2 * g] as usize
    }
    pub fn end(&self, g: usize) -> usize {
        self.caps[2 * g + 1] as usize
    }
    pub fn set(&self, g: usize) -> bool {
        self.caps[2 * g] >= 0
    }
    pub fn sl(&self, a: usize, b: usize) -> String {
        self.chars[a..b].iter().collect()
    }
}
thread_local! {
    static SCR: RefCell<Vec<char>> = RefCell::new(Vec::with_capacity(512));
}
#[inline]
pub fn to_chars(s: &str) -> Vec<char> {
    let mut v = Vec::with_capacity(s.len());
    fill(&mut v, s);
    v
}
#[inline]
fn fill(v: &mut Vec<char>, s: &str) {
    if s.is_ascii() {
        v.extend(s.bytes().map(|b| b as char));
    } else {
        v.extend(s.chars());
    }
}
impl Re {
    pub fn new(p: &(&str, u32)) -> Re {
        Re(Regex::compile(p.0, p.1).unwrap_or_else(|e| panic!("re.compile {} {}", p.0, e)))
    }
    #[inline]
    fn run(&self, s: &str, mode: Mode) -> bool {
        SCR.with(|sc| {
            let mut v = sc.borrow_mut();
            v.clear();
            fill(&mut v, s);
            match self.0.exec(&v, 0, mode, false) {
                Ok(m) => m.is_some(),
                Err(_) => over(false),
            }
        })
    }
    pub fn m(&self, s: &str) -> bool {
        self.run(s, Mode::Match)
    }
    pub fn s(&self, s: &str) -> bool {
        self.run(s, Mode::Search)
    }
    pub fn f(&self, s: &str) -> bool {
        self.run(s, Mode::Full)
    }
    fn mk(&self, s: &str, mode: Mode) -> Option<Mt> {
        let chars = std::rc::Rc::new(to_chars(s));
        match self.0.exec(&chars, 0, mode, false) {
            Ok(Some(caps)) => Some(Mt { chars, caps }),
            Ok(None) => None,
            Err(_) => over(None),
        }
    }
    pub fn mc(&self, s: &str) -> Option<Mt> {
        self.mk(s, Mode::Match)
    }
    pub fn sc(&self, s: &str) -> Option<Mt> {
        self.mk(s, Mode::Search)
    }
    pub fn fc(&self, s: &str) -> Option<Mt> {
        self.mk(s, Mode::Full)
    }
    pub fn all(&self, s: &str) -> Vec<Mt> {
        let chars = std::rc::Rc::new(to_chars(s));
        let mut out = vec![];
        let mut pos = 0usize;
        let mut ma = false;
        loop {
            if pos > chars.len() {
                break;
            }
            match self.0.exec(&chars, pos, Mode::Search, ma) {
                Ok(Some(caps)) => {
                    let (a, b) = (caps[0] as usize, caps[1] as usize);
                    out.push(Mt { chars: chars.clone(), caps });
                    pos = b;
                    ma = a == b;
                }
                Ok(None) => break,
                Err(_) => {
                    over(());
                    break;
                }
            }
        }
        out
    }
    pub fn sub(&self, repl: &str, s: &str) -> String {
        self.sub_fn(s, |_| repl.to_string())
    }
    pub fn sub_fn(&self, s: &str, mut f: impl FnMut(&Mt) -> String) -> String {
        let chars = std::rc::Rc::new(to_chars(s));
        let mut out = String::new();
        let mut pos = 0usize;
        let mut last = 0usize;
        let mut ma = false;
        loop {
            if pos > chars.len() {
                break;
            }
            match self.0.exec(&chars, pos, Mode::Search, ma) {
                Ok(Some(caps)) => {
                    let (a, b) = (caps[0] as usize, caps[1] as usize);
                    out.extend(chars[last..a].iter());
                    let m = Mt { chars: chars.clone(), caps };
                    out.push_str(&f(&m));
                    last = b;
                    pos = b;
                    ma = a == b;
                }
                Ok(None) => break,
                Err(_) => {
                    over(());
                    break;
                }
            }
        }
        out.extend(chars[last..].iter());
        out
    }
}
#[allow(dead_code)]
pub fn chk<T>(r: Option<T>, why: &str) -> R<T> {
    r.ok_or_else(|| Bail(why.to_string()))
}
thread_local! {
    static TAB: RefCell<Vec<Option<std::rc::Rc<Re>>>> = RefCell::new(Vec::new());
}
pub fn get(idx: usize) -> std::rc::Rc<Re> {
    TAB.with(|t| {
        let mut t = t.borrow_mut();
        if t.len() < super::pats_gen::ALL.len() {
            t.resize(super::pats_gen::ALL.len(), None);
        }
        if let Some(r) = &t[idx] {
            return r.clone();
        }
        let r = std::rc::Rc::new(Re::new(&super::pats_gen::ALL[idx]));
        t[idx] = Some(r.clone());
        r
    })
}
pub fn prewarm() {
    for i in 0..super::pats_gen::ALL.len() {
        let p = &super::pats_gen::ALL[i];
        if Regex::compile(p.0, p.1).is_ok() {
            let _ = get(i);
        }
    }
}
#[macro_export]
macro_rules! pre {
    ($p:expr) => {
        $crate::e2e::mail::pyre::get($p)
    };
}

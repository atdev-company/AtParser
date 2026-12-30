// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use super::re::{Abort, Mode, Regex};
use super::rt::*;
use crate::util::Bail;
use std::rc::Rc;

pub struct Rx {
    pub re: Regex,
}
pub struct Mt {
    pub s: Rc<str>,
    pub caps: Vec<i64>,
    pub rx: Rc<Rx>,
}

pub fn compile(pat: &str, flags: u32) -> R<P> {
    match Regex::compile(pat, flags) {
        Ok(re) => Ok(P::Rx(Rc::new(Rx { re }))),
        Err(e) => Err(Bail(format!("re.compile: {}", e))),
    }
}
fn chars_of(x: &str) -> Vec<char> {
    x.chars().collect()
}
thread_local! {
    static SCR: std::cell::RefCell<Vec<char>> = std::cell::RefCell::new(Vec::new());
}
thread_local! {
    static LASTS: std::cell::RefCell<Option<(Rc<str>, Rc<Vec<char>>)>> = std::cell::RefCell::new(None);
}
fn with_chars_rc<T>(x: &Rc<str>, f: impl FnOnce(&[char]) -> T) -> T {
    let cs: Rc<Vec<char>> = LASTS.with(|l| {
        let mut l = l.borrow_mut();
        if let Some((s, v)) = l.as_ref() {
            if Rc::ptr_eq(s, x) {
                return v.clone();
            }
        }
        let v = Rc::new(x.chars().collect::<Vec<char>>());
        *l = Some((x.clone(), v.clone()));
        v
    });
    f(&cs)
}
fn mk(rx: &Rc<Rx>, s: &Rc<str>, caps: Vec<i64>) -> P {
    P::Match(Rc::new(Mt { s: s.clone(), caps, rx: rx.clone() }))
}
fn ab(_: Abort) -> Bail {
    Bail("regex step limit".into())
}
pub fn exec(rx: &Rc<Rx>, x: &Rc<str>, mode: Mode, pos: usize) -> R<P> {
    let _t = super::rtx::tag(1);
    let res = with_chars_rc(x, |cs| if pos > cs.len() { Ok(None) } else { rx.re.exec(cs, pos, mode, false).map_err(ab) })?;
    Ok(match res {
        Some(c) => mk(rx, x, c),
        None => P::None,
    })
}
fn grp_idx(m: &Mt, g: &P) -> R<usize> {
    match g {
        P::Int(n) => {
            if *n < 0 || *n as usize > m.rx.re.ngroups {
                return err("IndexError: no such group");
            }
            Ok(*n as usize)
        }
        P::Str(nm) => m.rx.re.names.iter().find(|x| x.0 == **nm).map(|x| x.1).ok_or(Bail("IndexError: no such group".into())),
        _ => err("group arg"),
    }
}
pub fn group1(m: &Mt, g: usize) -> P {
    let (a, b) = (m.caps[2 * g], m.caps[2 * g + 1]);
    if a < 0 {
        P::None
    } else {
        substr(&m.s, a as usize, b as usize)
    }
}
pub fn m_group(m: &Mt, a: &[P]) -> R<P> {
    if a.is_empty() {
        return Ok(group1(m, 0));
    }
    if a.len() == 1 {
        return Ok(group1(m, grp_idx(m, &a[0])?));
    }
    let mut v = vec![];
    for g in a {
        v.push(group1(m, grp_idx(m, g)?));
    }
    Ok(tup(v))
}
pub fn m_start(m: &Mt, a: &[P]) -> R<P> {
    let g = if a.is_empty() { 0 } else { grp_idx(m, &a[0])? };
    Ok(P::Int(m.caps[2 * g]))
}
pub fn m_end(m: &Mt, a: &[P]) -> R<P> {
    let g = if a.is_empty() { 0 } else { grp_idx(m, &a[0])? };
    Ok(P::Int(m.caps[2 * g + 1]))
}
pub fn m_span(m: &Mt, a: &[P]) -> R<P> {
    let g = if a.is_empty() { 0 } else { grp_idx(m, &a[0])? };
    Ok(tup(vec![P::Int(m.caps[2 * g]), P::Int(m.caps[2 * g + 1])]))
}
pub fn m_groups(m: &Mt) -> P {
    tup((1..=m.rx.re.ngroups).map(|g| group1(m, g)).collect())
}

fn all_matches(rx: &Rc<Rx>, x: &Rc<str>, count: usize) -> R<Vec<Vec<i64>>> {
    with_chars_rc(x, |cs| all_matches_cs(rx, cs, count))
}
fn all_matches_cs(rx: &Rc<Rx>, cs: &[char], count: usize) -> R<Vec<Vec<i64>>> {
    let mut out = vec![];
    let mut start = 0usize;
    let mut must = false;
    while (count == 0 || out.len() < count) && start <= cs.len() {
        match rx.re.exec(cs, start, Mode::Search, must).map_err(ab)? {
            Some(c) => {
                let (b, e) = (c[0] as usize, c[1] as usize);
                must = e == b;
                start = e;
                out.push(c);
            }
            None => break,
        }
    }
    Ok(out)
}
pub fn findall(rx: &Rc<Rx>, x: &Rc<str>) -> R<P> {
    let _t = super::rtx::tag(3);
    let ms = all_matches(rx, x, 0)?;
    let ng = rx.re.ngroups;
    let mut out = vec![];
    for c in ms {
        let m = Mt { s: x.clone(), caps: c, rx: rx.clone() };
        out.push(match ng {
            0 => group1(&m, 0),
            1 => {
                let g = group1(&m, 1);
                if let P::None = g {
                    s("")
                } else {
                    g
                }
            }
            _ => tup((1..=ng).map(|g| match group1(&m, g) { P::None => s(""), v => v }).collect()),
        });
    }
    Ok(list(out))
}
pub fn finditer(rx: &Rc<Rx>, x: &Rc<str>) -> R<P> {
    let _t = super::rtx::tag(3);
    Ok(list(all_matches(rx, x, 0)?.into_iter().map(|c| mk(rx, x, c)).collect()))
}
pub fn split(rx: &Rc<Rx>, x: &Rc<str>, maxsplit: usize) -> R<P> {
    let ms = all_matches(rx, x, maxsplit)?;
    let mut out = vec![];
    let mut last = 0usize;
    for c in ms {
        let m = Mt { s: x.clone(), caps: c.clone(), rx: rx.clone() };
        out.push(substr(x, last, c[0] as usize));
        for g in 1..=rx.re.ngroups {
            out.push(group1(&m, g));
        }
        last = c[1] as usize;
    }
    out.push(substr(x, last, clen(x)));
    Ok(list(out))
}
fn expand(tpl: &str, m: &Mt) -> R<String> {
    let mut out = String::new();
    let mut it = tpl.chars().peekable();
    while let Some(c) = it.next() {
        if c != '\\' {
            out.push(c);
            continue;
        }
        match it.next() {
            Some(d) if d.is_ascii_digit() => {
                if it.peek().map_or(false, |x| x.is_ascii_digit()) {
                    return err("template two-digit group");
                }
                let g = d as usize - 48;
                if g > m.rx.re.ngroups {
                    return err("invalid group");
                }
                if let P::Str(t) = group1(m, g) {
                    out.push_str(&t);
                }
            }
            Some('g') => {
                if it.next() != Some('<') {
                    return err("template");
                }
                let mut nm = String::new();
                for ch in it.by_ref() {
                    if ch == '>' {
                        break;
                    }
                    nm.push(ch);
                }
                let gi = if let Ok(n) = nm.parse::<usize>() { n } else { m.rx.re.names.iter().find(|x| x.0 == nm).map(|x| x.1).ok_or(Bail("group".into()))? };
                if let P::Str(t) = group1(m, gi) {
                    out.push_str(&t);
                }
            }
            Some('n') => out.push('\n'),
            Some('t') => out.push('\t'),
            Some('\\') => out.push('\\'),
            _ => return err("template escape"),
        }
    }
    Ok(out)
}
pub fn sub(rx: &Rc<Rx>, repl: &P, x: &Rc<str>, count: usize) -> R<P> {
    let _t = super::rtx::tag(2);
    let ms = all_matches(rx, x, count)?;
    if ms.is_empty() {
        return Ok(P::Str(x.clone()));
    }
    let mut out = String::new();
    let mut last = 0usize;
    let ascii = x.is_ascii();
    let cs: Vec<char> = if ascii { vec![] } else { chars_of(x) };
    let piece = |a: usize, b: usize, out: &mut String| {
        if a < b {
            if ascii {
                out.push_str(&x[a..b]);
            } else {
                out.extend(cs[a..b].iter());
            }
        }
    };
    let tpl: Option<Rc<str>> = if let P::Str(t) = repl { Some(t.clone()) } else { None };
    let simple = tpl.as_ref().map_or(false, |t| !t.contains('\\'));
    for c in ms {
        piece(last, c[0] as usize, &mut out);
        let m = Mt { s: x.clone(), caps: c.clone(), rx: rx.clone() };
        match &tpl {
            Some(t) if simple => out.push_str(t),
            Some(t) => out.push_str(&expand(t, &m)?),
            None => {
                let r = call(repl, &[P::Match(Rc::new(Mt { s: x.clone(), caps: c.clone(), rx: rx.clone() }))])?;
                match r {
                    P::Str(t) => out.push_str(&t),
                    _ => return err("sub callback must return str"),
                }
            }
        }
        last = c[1] as usize;
    }
    piece(last, if ascii { x.len() } else { cs.len() }, &mut out);
    Ok(st(out))
}
pub fn call(f: &P, a: &[P]) -> R<P> {
    match f {
        P::Func(fr) => fr(a),
        _ => err("TypeError: not callable"),
    }
}

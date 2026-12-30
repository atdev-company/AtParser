// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use crate::e2e_ppt::px::{clen, Rx};
use crate::e2e_ppt::slidectx::casefold;
use crate::structure::re::Mode;
use crate::tir::ir::{vstr, Ir, LId, NId, Val};
use crate::tir::sym::sym;
use crate::util::{Bail, R};
use std::collections::HashMap;

const FRONT: usize = 2000;
const LINE: usize = 80;

fn get<'a>(ir: &'a Ir, n: NId, k: &str) -> Option<&'a Val> {
    ir.get(n, sym(k)).filter(|v| !matches!(v, Val::None))
}
fn int(ir: &Ir, n: NId, k: &str) -> R<Option<i64>> {
    match get(ir, n, k) {
        None => Ok(None),
        Some(Val::Int(i)) => Ok(Some(*i)),
        Some(Val::Bool(b)) => Ok(Some(*b as i64)),
        _ => Err(Bail(format!("booktree: {}", k))),
    }
}
fn text(ir: &Ir, n: NId) -> String {
    match get(ir, n, "text") {
        Some(Val::Str(s)) => s.to_string(),
        _ => String::new(),
    }
}
fn chs(s: &str) -> Vec<char> {
    s.chars().collect()
}
fn key(t: &str) -> R<String> {
    let t = if t.contains("[^") {
        let c = chs(t);
        let rx = Rx(r"\[\^\w+\]", 0);
        let (mut o, mut pos) = (String::new(), 0);
        while pos < c.len() {
            match rx.ex(&c, pos, Mode::Search)? {
                Some(m) => {
                    o.extend(&c[pos..m[0] as usize]);
                    pos = m[1] as usize;
                }
                None => break,
            }
        }
        o.extend(&c[pos.min(c.len())..]);
        o
    } else {
        t.to_string()
    };
    Ok(casefold(&super::epub::tree::nfkc(&t)?)?.chars().filter(|&c| crate::unitab2::isalnum(c)).collect())
}
fn head_of(t: &str) -> R<String> {
    let rx = Rx("\\s*[:\u{ff1a};|(\\[\u{ff08}\u{ff3b}\u{3014}\u{3008}\u{300a}<]\\s*|\\s+[\\-\u{2013}\u{2014}\u{2015}/\u{b7}~\u{301c}]+\\s+|\\s*[\u{2014}\u{2015}]\\s*", 0);
    let c = chs(t);
    Ok(match rx.ex(&c, 0, Mode::Search)? {
        Some(m) => c[..m[0] as usize].iter().collect(),
        None => t.to_string(),
    })
}
fn says(line: &str, titles: &[String]) -> R<i64> {
    let a = key(line)?;
    let mut best = 0;
    if a.is_empty() {
        return Ok(0);
    }
    for t in titles {
        let b = key(t)?;
        if a == b || (!b.is_empty() && (a == key(&head_of(t)?)? || b == key(&head_of(line)?)?)) {
            return Ok(2);
        }
        let (short, long) = if clen(&a) <= clen(&b) { (&a, &b) } else { (&b, &a) };
        if clen(short) >= if short.chars().any(|c| c > '\u{2e7f}') { 4 } else { 8 } && 2 * clen(short) >= clen(long) && (long.starts_with(short.as_str()) || long.ends_with(short.as_str())) {
            best = 1;
        }
    }
    Ok(best)
}
fn head(ir: &Ir, b: NId) -> bool {
    matches!(get(ir, b, "role"), Some(Val::Str(s)) if &**s == "heading") && get(ir, b, "level").is_some_and(|v| ir.truthy(v))
}
fn level(ir: &Ir, b: NId) -> R<i64> {
    int(ir, b, "level")?.ok_or_else(|| Bail("booktree: level".into()))
}
fn set_level(ir: &mut Ir, b: NId, lv: i64) -> R<()> {
    let lv = lv.clamp(1, 6);
    if lv != level(ir, b)? {
        ir.set(b, sym("level"), Val::Int(lv));
    }
    Ok(())
}
fn toc_of(ir: &Ir, book: NId) -> R<Vec<i64>> {
    let mut out = vec![];
    if let Some(Val::List(l)) = get(ir, book, "toc") {
        for e in ir.list(*l) {
            let depth = match e {
                Val::Tuple(t) if t.len() == 2 => t[1].clone(),
                Val::List(l) if ir.list(*l).len() == 2 => ir.list(*l)[1].clone(),
                _ => return Err(Bail("booktree: toc".into())),
            };
            match depth {
                Val::Int(d) => out.push(d),
                _ => return Err(Bail("booktree: depth".into())),
            }
        }
    }
    Ok(out)
}
fn nest(ir: &mut Ir, heads: &[NId], toc: &[i64]) -> R<()> {
    let mut up: Vec<Option<usize>> = vec![];
    let mut open: Vec<usize> = vec![];
    for (k, &depth) in toc.iter().enumerate() {
        while open.last().is_some_and(|&o| toc[o] >= depth) {
            open.pop();
        }
        up.push(open.last().copied());
        open.push(k);
    }
    let mut of: HashMap<usize, NId> = HashMap::new();
    let mut by: HashMap<i64, (NId, i64)> = HashMap::new();
    let mut was: HashMap<NId, i64> = HashMap::new();
    let mut trail: Vec<(i64, i64, Option<i64>)> = vec![];
    for &b in heads {
        let lv = level(ir, b)?;
        was.insert(b, lv);
        let k = int(ir, b, "_toc")?.map(|k| k as usize);
        let around = int(ir, b, "_in")?.and_then(|n| by.get(&n).copied());
        let mut step = match int(ir, b, "_by")?.and_then(|n| by.get(&n)) {
            Some(x) => x.1,
            None => match around {
                Some(a) => a.1,
                None => {
                    let page = int(ir, b, "page")?;
                    let no = ir.has(b, sym("_no"));
                    trail.iter().rev().find(|(l, _, p)| *l <= lv && (p.is_none() || (*p == page && !no))).map_or(0, |x| x.1)
                }
            },
        };
        if let Some(k) = k {
            let mut p = up.get(k).copied().flatten();
            while p.is_some_and(|p| !of.contains_key(&p)) {
                p = up[p.unwrap()];
            }
            step = match p.map(|p| of[&p]) {
                Some(h) if was[&h] <= lv => (level(ir, h)? + 1 - lv).max(level(ir, h)? - was[&h]),
                _ => 0,
            };
            of.entry(k).or_insert(b);
        }
        if let Some((a, _)) = around {
            if get(ir, b, "_sub").is_some_and(|v| ir.truthy(v)) && lv + step <= level(ir, a)? {
                let at = int(ir, a, "_toc")?.map(|x| x as usize);
                let below = match (k, at) {
                    (Some(k), Some(p)) => {
                        let mut x = Some(k);
                        while x.is_some_and(|x| x != p) {
                            x = up.get(x.unwrap()).copied().flatten();
                        }
                        x.is_some()
                    }
                    _ => true,
                };
                if below {
                    step = level(ir, a)? + 1 - lv;
                }
            }
        }
        trail.push((lv, step, if around.is_some() { int(ir, b, "page")? } else { None }));
        if ir.has(b, sym("_no")) {
            if let Some(n) = int(ir, b, "_no")? {
                by.insert(n, (b, step));
            }
        }
        set_level(ir, b, lv + step)?;
    }
    Ok(())
}
fn ints(ir: &Ir, book: NId, k: &str) -> Vec<i64> {
    match get(ir, book, k) {
        Some(Val::List(l)) => ir.list(*l).iter().filter_map(|v| if let Val::Int(i) = v { Some(*i) } else { None }).collect(),
        _ => vec![],
    }
}
fn title(ir: &mut Ir, paras: &[NId], book: NId) -> R<()> {
    let mut names: Vec<String> = match get(ir, book, "titles") {
        Some(Val::List(l)) => ir.list(*l).iter().filter_map(|v| if let Val::Str(s) = v { Some(s.to_string()) } else { None }).collect(),
        _ => vec![],
    };
    let (titlepages, contents) = (ints(ir, book, "titlepages"), ints(ir, book, "contents"));
    let mut before = 0;
    let (mut top, mut sure, mut line) = (None::<NId>, -1i64, None::<NId>);
    for &b in paras {
        let t = text(ir, b);
        if !head(ir, b) {
            let flag = |k: &str| get(ir, b, k).is_some_and(|v| ir.truthy(v));
            let plain = match ir.get(b, sym("role")) {
                None => true,
                Some(Val::Str(s)) => &**s == "paragraph",
                _ => false,
            };
            if line.is_none() && clen(&t) <= 3 * LINE && plain && !(flag("list") || flag("in_cell") || flag("_tocl")) && says(&t, &names)? == 2 {
                line = Some(b);
            }
            before += if clen(&t) > LINE { clen(&t) } else { 0 };
            if before > FRONT {
                break;
            }
            continue;
        }
        let mut good = says(&t, &names)?;
        if good == 0 {
            good = if int(ir, b, "page")?.is_some_and(|p| titlepages.contains(&p)) { 0 } else { -1 };
        }
        if good > sure {
            top = Some(b);
            sure = good;
            if sure == 2 {
                break;
            }
        }
    }
    if let Some(l) = line {
        if sure < 1 {
            top = Some(l);
            ir.set(l, sym("role"), vstr("heading"));
            ir.set(l, sym("level"), Val::Int(1));
        }
    }
    let Some(top) = top else { return Ok(()) };
    names.push(text(ir, top));
    let at = paras.iter().position(|&b| b == top).ok_or_else(|| Bail("booktree: top".into()))?;
    let mut rest: std::collections::VecDeque<NId> = paras[at + 1..].iter().copied().filter(|&b| head(ir, b)).collect();
    let number = Rx(r"^\s*(?:\d{1,3}(?:\.\d{1,3})*[.)]?|[IVXLC]{1,6}[.)])\s+(?=\S)", 0);
    while let Some(&b) = rest.front() {
        let t = text(ir, b);
        let c = chs(&t);
        let t = match number.ex(&c, 0, Mode::Match)? {
            Some(m) => c[m[1] as usize..].iter().collect(),
            None => t,
        };
        if !(says(&t, &names)? != 0 && level(ir, b)? <= level(ir, top)?.max(1)) {
            break;
        }
        rest.pop_front();
        let page = int(ir, b, "page")?;
        if page.is_some_and(|p| contents.contains(&p)) && page != int(ir, top, "page")? {
            ir.set(b, sym("role"), vstr("paragraph"));
            ir.set(b, sym("text"), vstr(""));
            ir.pop(b, sym("level"));
        }
    }
    set_level(ir, top, 1)?;
    let mut first = false;
    for &b in &rest {
        first = first || level(ir, b)? <= 1;
        if first {
            let l = level(ir, b)?;
            set_level(ir, b, l + 1)?;
        }
    }
    Ok(())
}
pub fn run(ir: &mut Ir, blocks: LId, book: NId, booknest: bool, booktitle: bool) -> R<()> {
    let mut paras = vec![];
    crate::tir::p1_decl::iter_paras(ir, blocks, &mut paras)?;
    if booknest {
        let heads: Vec<NId> = paras.iter().copied().filter(|&b| head(ir, b)).collect();
        let toc = toc_of(ir, book)?;
        nest(ir, &heads, &toc)?;
    }
    if booktitle {
        title(ir, &paras, book)?;
    }
    Ok(())
}

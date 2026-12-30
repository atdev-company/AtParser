// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use super::docmark_pats as P;
use crate::e2e_ppt::px::{clen, isupper, islower_c, norm, Rx};
use crate::e2e_ppt::slidectx as sc;
use crate::structure::re::Mode;
use crate::util::{is_space, strip, Bail, R};
use crate::val::V;
use crate::xtab::isalpha;
use std::collections::{HashMap, HashSet};
use std::sync::LazyLock;

const BUDGET: f64 = 34.0;
const N_ITEMS: usize = 90;
const LONG: f64 = 450.0;
const EVERY: f64 = 300.0;

macro_rules! r {
    ($n:ident, $f:ident) => {
        Rx(P::$n, P::$f)
    };
}
macro_rules! x {
    ($p:expr) => {
        Rx($p, 0)
    };
    ($p:expr, i) => {
        Rx($p, 2)
    };
}

static LABEL: LazyLock<HashMap<&'static str, K>> = LazyLock::new(|| {
    let mut m = HashMap::new();
    for (k, s) in [(K::When, P::LABEL_WHEN), (K::Who, P::LABEL_WHO), (K::No, P::LABEL_NO), (K::Name, P::LABEL_NAME), (K::Other, P::LABEL_OTHER)] {
        for w in s.split(' ') {
            m.insert(w, k);
        }
    }
    m
});
static SECTION: LazyLock<HashSet<&'static str>> = LazyLock::new(|| P::SECTION.split(' ').collect());

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum K {
    When,
    Who,
    No,
    Name,
    Other,
}

#[derive(Clone, Default)]
struct It {
    x: String,
    h: i64,
    z: f64,
    bold: bool,
    li: bool,
    lk: bool,
    p: i64,
    boxed: Option<usize>,
    cell: Option<(i64, i64)>,
    mh: bool,
    mf: bool,
    att: bool,
    lab: Vec<(K, String)>,
    run: bool,
}

fn num(v: Option<V>) -> f64 {
    match v {
        Some(V::Int(i)) => i as f64,
        Some(V::Float(f)) => f,
        Some(V::Bool(b)) => b as u8 as f64,
        _ => 0.0,
    }
}
fn truthy(b: &V, k: &str) -> bool {
    b.get(k).is_some_and(|v| v.truthy())
}
fn id_of(b: &V) -> usize {
    match b {
        V::Dict(d) => std::rc::Rc::as_ptr(d) as *const u8 as usize,
        _ => 0,
    }
}
fn att_re() -> Rx {
    x!("(?:\u{cca8}\u{bd80}|Attachment): ")
}
fn items(blocks: &[V], boxed: Option<usize>, cell: Option<(i64, i64)>, out: &mut Vec<It>) -> R<()> {
    for b in blocks {
        match &*b.text("t") {
            "p" => {
                if matches!(b.get("role"), Some(V::Str(ref r)) if matches!(&**r, "header" | "footer" | "comment" | "footnote" | "endnote")) || truthy(b, "_unseen") || truthy(b, "pre") {
                    continue;
                }
                let style = b.get("style").unwrap_or(V::None);
                let heading = matches!(b.get("role"), Some(V::Str(ref r)) if &**r == "heading");
                let text = b.text("text");
                let mut lk = false;
                if let Some(links) = b.get("links").filter(|v| v.truthy()) {
                    let mut n = 0usize;
                    for k in links.items() {
                        if k.truthy() {
                            let first = match &k {
                                V::Tuple(t) => t.first().cloned(),
                                V::List(l) => l.borrow().first().cloned(),
                                _ => return Err(Bail("docmark links".into())),
                            };
                            if let Some(V::Str(s)) = first {
                                n += clen(&s);
                            }
                        }
                    }
                    lk = n as f64 >= 0.6 * clen(&text) as f64;
                }
                let outline = num(b.get("outline"));
                let mail_head = truthy(b, "mail_head");
                out.push(It {
                    x: norm(&text),
                    h: if heading {
                        let l = num(b.get("level")) as i64;
                        if l != 0 {
                            l
                        } else {
                            1
                        }
                    } else {
                        0
                    },
                    z: num(style.get("size")),
                    bold: truthy(&style, "bold"),
                    li: truthy(b, "list"),
                    lk,
                    p: match b.get("page") {
                        Some(v) => num(Some(v)) as i64,
                        None => 1,
                    },
                    boxed,
                    cell,
                    mh: mail_head && outline == 1.0,
                    mf: truthy(b, "mail_header"),
                    att: mail_head && outline == 2.0 && att_re().is_match(&text)?,
                    lab: vec![],
                    run: false,
                });
            }
            "box" => {
                let kids = b.get("kids").map(|v| v.items()).unwrap_or_default();
                items(&kids, boxed.or(Some(id_of(b))), cell, out)?;
            }
            "table" => {
                for (r, row) in b.get("rows").map(|v| v.items()).unwrap_or_default().iter().enumerate() {
                    for (c, ce) in row.items().iter().enumerate() {
                        if matches!(ce, V::Dict(_)) {
                            let kids = ce.get("kids").map(|v| v.items()).unwrap_or_default();
                            let at = cell.unwrap_or_else(|| {
                                (ce.get("r").map(|v| v.int()).unwrap_or(r as i64), ce.get("c").map(|v| v.int()).unwrap_or(c as i64))
                            });
                            items(&kids, Some(id_of(b)), Some(at), out)?;
                        }
                    }
                }
            }
            _ => {}
        }
    }
    Ok(())
}

fn pdf_items(kids: &[V], boxed: Option<usize>, out: &mut Vec<It>) -> R<()> {
    let line = |x: Option<V>| -> R<String> {
        match x {
            Some(V::Str(s)) => Ok(norm(&s)),
            Some(v) if v.truthy() => Err(Bail("docmark: content".into())),
            _ => Ok(String::new()),
        }
    };
    let id = |k: &V| -> usize { k.get("id").map(|v| v.int() as usize).unwrap_or(0) };
    for k in kids {
        let t = k.get("type");
        let pg = match k.get("page number") {
            Some(v) if v.truthy() => v.int(),
            _ => 1,
        };
        let Some(V::Str(t)) = t else { continue };
        match &*t {
            "paragraph" | "heading" => {
                let h = if &*t == "heading" {
                    let l = num(k.get("heading level")) as i64;
                    if l != 0 { l } else { 1 }
                } else {
                    0
                };
                let font = match k.get("font") {
                    Some(V::Str(s)) => s.to_string(),
                    Some(v) if v.truthy() => return Err(Bail("docmark: font".into())),
                    _ => String::new(),
                };
                let bold = font.to_ascii_lowercase().contains("bold");
                out.push(It { x: line(k.get("content"))?, h, z: num(k.get("font size")), bold, p: pg, boxed, ..Default::default() });
            }
            "text block" => {
                let kids = k.get("kids").map(|v| v.items()).unwrap_or_default();
                pdf_items(&kids, boxed.or(Some(id(k))), out)?;
            }
            "list" => {
                for it in k.get("list items").map(|v| v.items()).unwrap_or_default() {
                    out.push(It { x: line(it.get("content"))?, z: num(it.get("font size")), li: true, p: pg, boxed, ..Default::default() });
                }
            }
            "table" => {
                for (r, row) in k.get("rows").map(|v| v.items()).unwrap_or_default().iter().enumerate() {
                    for (c, cell) in row.get("cells").map(|v| v.items()).unwrap_or_default().iter().enumerate() {
                        let kids = cell.get("kids").map(|v| v.items()).unwrap_or_default();
                        let n = out.len();
                        pdf_items(&kids, Some(id(k)), out)?;
                        for it in &mut out[n..] {
                            it.cell = Some((r as i64, c as i64));
                        }
                    }
                }
            }
            _ => {}
        }
    }
    Ok(())
}

fn isalnum(c: char) -> bool {
    crate::unitab2::isalnum(c)
}
fn key(t: &str) -> R<String> {
    sc::casefold(&t.chars().filter(|&c| isalnum(c)).collect::<String>())
}
fn has_alpha(s: &str) -> bool {
    s.chars().any(isalpha)
}
fn high(s: &str) -> bool {
    s.chars().any(|c| c > '\u{2e7f}')
}
fn chs(s: &str) -> Vec<char> {
    s.chars().collect()
}
fn take(c: &[char], a: i64, b: i64) -> String {
    c[a as usize..b as usize].iter().collect()
}
fn groups(rx: Rx, s: &str, mode: Mode) -> R<Option<Vec<Option<String>>>> {
    let c = chs(s);
    Ok(rx.ex(&c, 0, mode)?.map(|m| (0..m.len() / 2).map(|g| if m[2 * g] < 0 { None } else { Some(take(&c, m[2 * g], m[2 * g + 1])) }).collect()))
}
fn after_match(rx: Rx, s: &str) -> R<Option<String>> {
    let c = chs(s);
    Ok(rx.ex(&c, 0, Mode::Match)?.map(|m| take(&c, m[1], c.len() as i64)))
}
fn sub(rx: Rx, s: &str) -> R<String> {
    sc::sub_all(rx, s)
}
fn tight(t: &str) -> R<String> {
    let mut it = t.chars().skip(1);
    Ok(if it.next() == Some(' ') && r!(SPACED, SPACED_F).full(t)? { t.replace(' ', "") } else { t.to_string() })
}
fn date(t: &str) -> R<bool> {
    Rx(sc::DATE, 2).search(t)
}
fn last_of(t: &str, set: &str) -> bool {
    t.chars().last().is_some_and(|c| set.contains(c))
}
fn running(t: &str, large: bool) -> bool {
    let n = clen(t);
    if large && n <= 260 {
        if t.trim_end_matches(is_space).chars().last().is_some_and(|c| !".\u{3002}".contains(c)) {
            return false;
        }
    }
    if n > 160 {
        return true;
    }
    let e = t.trim_end_matches(|c| "\"'\u{201d}\u{2019})".contains(c));
    last_of(e, ".!?\u{3002}") && (t.split(is_space).filter(|w| !w.is_empty()).count() > 9 || e.ends_with("\u{b2e4}."))
}
fn says(t: &str) -> R<bool> {
    let e = t.trim_end_matches(|c| "\"'\u{201d}\u{2019}\u{300d}\u{300f}\u{ff09} ".contains(c));
    Ok(e.ends_with('\u{3002}') || (e.ends_with('.') && sc::nsplit_(e) > 5 && !date(t)? && !r!(SHORTENED, SHORTENED_F).search(e)?))
}
fn day(t: &str) -> R<String> {
    if !t.chars().any(|c| c.is_ascii_digit() || crate::unitab::is_digit_char(c)) {
        return Ok(String::new());
    }
    Ok(match groups(r!(DAY, DAY_F), t, Mode::Search)? {
        Some(g) => norm_keep(g[0].as_deref().unwrap_or("")),
        None => String::new(),
    })
}
fn norm_keep(t: &str) -> String {
    norm(t)
}
fn field(t: &str) -> R<Option<(K, String)>> {
    let m = groups(r!(COLON, COLON_F), t, Mode::Match)?;
    if let Some(m) = &m {
        let (g1, g2) = (m[1].as_deref().unwrap_or(""), m[2].as_deref().unwrap_or(""));
        let k = key(g1)?;
        if let Some(kind) = LABEL.get(k.as_str()) {
            return Ok(Some((*kind, strip(g2).to_string())));
        }
        if clen(&k) <= 34 && ["number", "referencenumber", "approvalreference", "\u{bc88}\u{d638}"].iter().any(|s| k.ends_with(s)) && x!(r"\d").search(g2)? && clen(g2) <= 30 {
            return Ok(Some((K::No, strip(g2).to_string())));
        }
    }
    let n = clen(t);
    if n <= 30 {
        if let Some(kind) = LABEL.get(key(t)?.as_str()) {
            return Ok(Some((*kind, String::new())));
        }
    }
    if let Some(rest) = after_match(r!(WHEN, WHEN_F), t)? {
        if n <= 160 && !day(t)?.is_empty() {
            return Ok(Some((K::When, rest)));
        }
    }
    if let Some(rest) = after_match(r!(NO, NO_F), t)? {
        if n <= 60 {
            return Ok(Some((K::No, rest)));
        }
    }
    Ok(None)
}
fn brackets() -> Rx {
    x!("[(\\[<\u{2039}\u{300a}][^)\\]>\u{203a}\u{300b}]*[)\\]>\u{203a}\u{300b}]")
}
fn org(t: &str) -> R<String> {
    let c = chs(t);
    let mut o = String::new();
    let mut pos = 0;
    while pos < c.len() {
        match brackets().ex(&c, pos, Mode::Search)? {
            Some(m) => {
                o.extend(&c[pos..m[0] as usize]);
                o.push(' ');
                pos = m[1] as usize;
            }
            None => break,
        }
    }
    o.extend(&c[pos.min(c.len())..]);
    let mut t = norm(&o);
    if let Some((a, _)) = r!(RANKS, RANKS_F).find(&t)? {
        t = t.chars().take(a).collect::<String>().trim_matches(|c| " ,/".contains(c)).to_string();
    }
    let t = tight(&t)?;
    let t = t.trim_matches(|c| " ,/\u{b7}:-".contains(c)).to_string();
    if t.is_empty()
        || clen(&t) > 60
        || r!(PHONE, PHONE_F).search(&t)?
        || x!(sc::PERSON).search(&t)?
        || Rx(sc::URL, 2).search(&t)?
        || sc::template(&t)?
        || !has_alpha(&t)
        || LABEL.contains_key(key(&t)?.as_str())
        || ["\u{ba85}", "\u{c77c}\u{c2dc}", "\u{bc88}\u{d638}", "\u{ad6c}\u{bd84}"].iter().any(|s| t.strip_suffix('\n').unwrap_or(&t).ends_with(s))
    {
        return Ok(String::new());
    }
    Ok(t)
}
fn contact(blocks: &[V]) -> R<String> {
    for b0 in blocks {
        let mut b = b0.clone();
        if &*b.text("t") == "box" {
            let k = b.get("kids").map(|v| v.items()).unwrap_or_default();
            if k.len() == 1 {
                b = k[0].clone();
            }
        }
        let n = b.get("rows").filter(|v| v.truthy()).map(|v| v.len()).unwrap_or(0);
        let has_t = b.get("t").is_some();
        let kind = if has_t { b.text("t") } else { b.text("type") };
        if n == 0 || n > 12 || &*kind != "table" {
            continue;
        }
        let mut l = vec![];
        if has_t {
            items(std::slice::from_ref(&b), None, None, &mut l)?;
        } else {
            pdf_items(std::slice::from_ref(&b), None, &mut l)?;
        }
        l.retain(|x| !x.x.is_empty());
        if l.len() > 1 && l.len() < 60 && l[0].cell.is_some() {
            let first: String = l.iter().filter(|x| x.cell == l[0].cell).map(|x| x.x.as_str()).collect();
            if key(&first)?.starts_with("\u{b2f4}\u{b2f9}\u{bd80}\u{c11c}") {
                let c0 = l[0].cell.unwrap();
                let row: Vec<&It> = l.iter().filter(|x| x.cell.is_some_and(|c| c.0 == c0.0)).collect();
                let mut boss = false;
                for x in &row {
                    if x!("\u{cc45}\u{c784}\u{c790}|\u{b2f4}\u{b2f9}\u{c790}").is_match(&key(&x.x)?)? {
                        boss = true;
                        break;
                    }
                }
                if boss {
                    let c = row.iter().find_map(|x| x.cell.filter(|c| c.1 > c0.1).map(|c| c.1));
                    let text: Vec<&str> = row.iter().filter(|x| x.cell.map(|y| y.1) == c).map(|x| x.x.as_str()).collect();
                    return org(&text.join(" "));
                }
            }
        }
    }
    Ok(String::new())
}

fn toc(t: &str) -> R<bool> {
    r!(TOC, TOC_F).full(strip(t))
}
fn name(t: &str) -> R<bool> {
    let k = key(t)?;
    if k.is_empty()
        || r!(MAST, MAST_F).full(&k)?
        || toc(t)?
        || SECTION.contains(k.as_str())
        || r!(NUMBERED, NUMBERED_F).is_match(t)?
        || r!(BARE, BARE_F).full(strip(t))?
        || sc::template(t)?
    {
        return Ok(false);
    }
    let handle = x!(r"^@[\w.\-]+/(?=[\w.\-]+$)");
    let bare = if t.starts_with('@') { sub(handle, t)? } else { t.to_string() };
    if x!(sc::PERSON).search(&bare)? || r!(PHONE, PHONE_F).search(t)? || (Rx(sc::CAPT, 2).is_match(t)? && x!(r"\W*[^\W\d]+\.?\s*[\d<\[(:]").is_match(t)?) {
        return Ok(false);
    }
    if x!("(?:note|nb|important|warning|attention|redacted|official)\\b\\s*(?:$|[:\\-\u{2013}\u{2014}])|[&,;)]", i).is_match(t)? || x!(r"\bx{4,}\b", i).search(t)? {
        return Ok(false);
    }
    if t.contains("___")
        || x!(r"\buse only\b", i).search(t)?
        || x!(r"\W*[^\W\d]+\W+(?:19|20)\d\d\W*").full(t)?
        || x!("(?:dear|hello|address of)\\b|\u{c548}\u{b155}\u{d558}\u{c138}\u{c694}|\u{c874}\u{acbd}\u{d558}\u{b294}", i).is_match(t)?
    {
        return Ok(false);
    }
    let r = t.trim_end_matches(is_space);
    if ((r.ends_with(':') || r.ends_with('\u{ff1a}')) && sc::nsplit_(t) <= 3) || !has_alpha(&k) || (r!(PRESS, PRESS_F).search(t)? && date(t)?) {
        return Ok(false);
    }
    let d = sub(r!(DAY, DAY_F), t)?;
    let d = sub(x!(r"\b(?:revised|published|updated|(?:re-?)?issued|version|draft|final|date[ds]?|as|of|on|at|from|to)\b", i), &d)?;
    Ok(d.chars().filter(|&c| isalpha(c)).count() >= if high(&d) { 2 } else { 3 })
}
fn good(t: &str) -> R<bool> {
    let w: Vec<String> = sc::words(t)?.into_iter().filter(|w| has_alpha(w)).collect();
    Ok(w.len() >= 2 || (!w.is_empty() && clen(&w[0]) >= if high(&w[0]) { 3 } else { 6 }))
}
fn nwords(t: &str) -> R<usize> {
    Ok(sc::words(t)?.len())
}
fn title_of(l: &[It], body: f64, short: bool) -> R<Option<usize>> {
    let (mut best, mut pick, mut nh, mut low) = (0.0f64, None::<usize>, 0, 0.0f64);
    let mut seen: Vec<usize> = vec![];
    let mut press = false;
    for x in l.iter().take(12) {
        if r!(MAST, MAST_F).full(&key(&x.x)?)? {
            press = true;
            break;
        }
    }
    let or1 = |z: f64| if z != 0.0 { z } else { 1.0 };
    for (i, x) in l.iter().enumerate() {
        let t = x.x.as_str();
        if toc(t)? && !(x.cell.is_some() && i < 3) {
            break;
        }
        if x.h != 0 {
            nh += 1;
        }
        if running(t, body != 0.0 && x.z >= 1.3 * body) && x.h == 0 && x.cell.is_none() {
            if r!(PRESS, PRESS_F).search(t)? {
                continue;
            }
            if pick.is_none() && i <= 1 {
                if let Some(j) = (i + 1..l.len()).find(|&j| l[j].h != 0) {
                    if l[j].h == 1 && j <= i + 2 && name(&l[j].x)? && l.iter().filter(|y| y.h == 1).count() == 1 {
                        continue;
                    }
                }
            }
            break;
        }
        if x.h != 0 && (r!(NUMBERED, NUMBERED_F).is_match(t)? || SECTION.contains(key(t)?.as_str())) {
            if pick.is_some() {
                break;
            }
            if x!(r"(?:appendix|annexe?|attachment|enclosure|schedule)\s+[\dA-Z]{1,3}[.:]?", i).full(strip(t))? {
                continue;
            }
            low = low.max(or1(x.z));
        }
        let big = (body != 0.0 && x.z >= (if x.cell.is_some() && !press { 1.5 } else { 1.2 }) * body) || (press && x.cell.is_none() && pick.is_none() && x.z > body && day(t)?.is_empty());
        if i != 0 && x.h == 0 && !big {
            continue;
        }
        if x.li
            || !name(t)?
            || (r!(AUTHORS, AUTHORS_F).search(t)? && sc::nsplit_(t) <= 12)
            || !x.lab.is_empty()
            || r!(ORG, ORG_F).full(t)?
            || r!(ACT, ACT_F).full(t)?
            || ((t.ends_with(':') || t.ends_with('\u{ff1a}')) && x.h == 0)
            || (low != 0.0 && or1(x.z) <= low)
        {
            continue;
        }
        if x.h == 0 && !big {
            let nx = l[i + 1..].iter().find(|y| !y.x.is_empty());
            let ok = i == 0 && x.bold && x.cell.is_none() && nx.is_some_and(|n| !n.bold && n.h == 0) && nwords(t)? >= 3 && clen(t) <= 150 && !r!(SENT, SENT_F).search(t)?;
            if !ok {
                continue;
            }
        }
        if !good(t)? && !(short && x.h == 1 && nh == 1) {
            continue;
        }
        let base = if x.z != 0.0 {
            x.z
        } else if x.h != 0 {
            12.0 * (1.6 - 0.1 * x.h as f64)
        } else {
            12.0 * 1.0
        };
        let s = base * (if x.bold { 1.05 } else { 1.0 }) * (if x.h == 1 { 1.2 } else if x.h != 0 { 1.05 } else { 1.0 });
        if let Some(p) = pick {
            if x.h != 0 && l[p].h != 0 && (l[p].z - x.z).abs() <= 0.6 && key(&l[p].x)?.contains(&key(t)?) {
                continue;
            }
        }
        if s > best + 0.01 {
            best = s;
            pick = Some(i);
        }
        if x.h == 0 || x.z != 0.0 {
            seen.push(i);
        }
    }
    if let Some(p) = pick {
        if isupper(&l[p].x) && nwords(&l[p].x)? <= 3 {
            let mut more = vec![];
            for &i in &seen {
                let y = &l[i];
                if i != p
                    && i < p
                    && y.z >= 0.65 * l[p].z
                    && nwords(&y.x)? >= 4
                    && !date(&y.x)?
                    && !r!(BY, BY_F).is_match(&y.x)?
                    && y.z >= 1.25 * (if body != 0.0 { body } else { 99.0 })
                    && !x!(r"version|v\d", i).is_match(&y.x)?
                {
                    more.push(i);
                }
            }
            let mut m: Option<usize> = None;
            for i in more {
                if m.is_none_or(|m| l[i].z > l[m].z) {
                    m = Some(i);
                }
            }
            if m.is_some() {
                pick = m;
            }
        }
    }
    Ok(pick)
}
fn whole(l: &[It], k: usize, body: f64) -> R<(usize, usize)> {
    let x = &l[k];
    let same = |y: &It| -> R<bool> {
        Ok((y.z - x.z).abs() <= 0.6
            && y.bold == x.bold
            && !y.li
            && y.lab.is_empty()
            && y.cell.is_none() == x.cell.is_none()
            && name(&y.x)?
            && !r!(NUMBERED, NUMBERED_F).is_match(&y.x)?
            && !y.x.starts_with(|c| "-\u{2013}\u{2014}=~".contains(c))
            && !running(&y.x, false)
            && !r!(DAY, DAY_F).full(y.x.trim_matches(|c| "() ".contains(c)))?
            && !r!(BY, BY_F).is_match(&y.x)?)
    };
    let large = body != 0.0 && x.z >= 1.25 * body;
    let (mut a, mut b) = (k, k);
    let mut n = clen(&x.x);
    while b + 1 < l.len()
        && b - k < 3
        && same(&l[b + 1])?
        && n + clen(&l[b + 1].x) <= 170
        && (large || r!(OPEN, OPEN_F).search(&l[b].x)? || r!(CONT, CONT_F).is_match(&l[b + 1].x)? || l[b + 1].x.chars().next().is_some_and(islower_c))
    {
        b += 1;
        n += clen(&l[b].x);
    }
    while a > 0 && k - a < 2 && same(&l[a - 1])? && n + clen(&l[a - 1].x) <= 170 && (large || r!(OPEN, OPEN_F).search(&l[a - 1].x)?) {
        a -= 1;
        n += clen(&l[a].x);
    }
    Ok((a, b))
}
fn lines(items: Vec<It>) -> R<Vec<It>> {
    let mut l: Vec<It> = vec![];
    for mut it in items {
        if !it.x.is_empty() {
            it.x = tight(&it.x)?;
            it.run = clen(&it.x) > 200;
            l.push(it);
            if l.len() >= N_ITEMS {
                break;
            }
        }
    }
    for i in 0..l.len() {
        if !l[i].lab.is_empty() || l[i].run {
            continue;
        }
        let parts: Vec<String> = if l[i].x.contains('|') || l[i].x.contains('\u{2502}') {
            let c = chs(&l[i].x);
            let mut out = vec![];
            let (mut last, mut pos) = (0usize, 0usize);
            while pos < c.len() {
                match r!(BAR, BAR_F).ex(&c, pos, Mode::Search)? {
                    Some(m) => {
                        out.push(c[last..m[0] as usize].iter().collect());
                        last = m[1] as usize;
                        pos = last;
                    }
                    None => break,
                }
            }
            out.push(c[last..].iter().collect());
            out
        } else {
            vec![l[i].x.clone()]
        };
        let f: Vec<Option<(K, String)>> = parts.iter().map(|p| field(p)).collect::<R<_>>()?;
        if parts.len() > 1 && f.iter().any(|y| y.is_some()) {
            l[i].lab = f.into_iter().flatten().collect();
            continue;
        }
        let f = if parts.len() == 1 { f.into_iter().next().unwrap_or(None) } else { None };
        let Some(f) = f else { continue };
        if !f.1.is_empty() || f.0 == K::Other {
            l[i].lab = vec![f];
            continue;
        }
        let mut val: Vec<(usize, i64)> = vec![];
        let x = &l[i];
        for j in i + 1..(i + 5).min(l.len()) {
            let y = &l[j];
            if let Some(xc) = x.cell {
                let Some(yc) = y.cell else { break };
                if y.boxed != x.boxed || yc.0 != xc.0 {
                    break;
                }
                if !val.is_empty() && yc.1 != val[0].1 {
                    break;
                }
            } else if y.cell.is_some() || y.h != 0 || (!val.is_empty() && f.0 != K::Who) {
                break;
            }
            if field(&y.x)?.is_some() {
                if x.cell.is_some_and(|xc| y.cell.is_some_and(|yc| yc.1 == xc.1)) && val.is_empty() {
                    continue;
                }
                break;
            }
            val.push((j, if x.cell.is_some() { y.cell.map(|c| c.1).unwrap_or(0) } else { 0 }));
            if x.cell.is_none() {
                break;
            }
        }
        let mut v: String = val.iter().map(|&(j, _)| l[j].x.as_str()).collect::<Vec<_>>().join(" ");
        if let Some(xc) = x.cell {
            if !val.is_empty() && val[0].1 != xc.1 {
                let row = l[i.saturating_sub(12)..(i + 16).min(l.len())].iter().any(|y| y.cell.is_some_and(|yc| y.boxed == x.boxed && yc.0 == xc.0 && yc.1 > val[0].1));
                if f.0 == K::Name && (xc.1 != 0 || row || ["\u{ba85}", "\u{c77c}\u{c2dc}", "\u{bc88}\u{d638}", "\u{ad6c}\u{bd84}", "\u{ae30}\u{ad00}", "\u{ae08}\u{c561}", "\u{c77c}\u{c790}"].iter().any(|s| v.ends_with(s))) {
                    v.clear();
                }
            }
        }
        l[i].lab = vec![(f.0, v)];
    }
    Ok(l)
}
fn split_label(l: &mut Vec<It>) -> R<()> {
    let mut i = 0;
    while i + 1 < l.len() {
        let (a, b) = (&l[i], &l[i + 1]);
        if a.cell.is_some() && a.cell == b.cell && a.boxed == b.boxed && clen(&a.x) <= 4 && clen(&b.x) <= 4 && LABEL.contains_key(key(&format!("{}{}", a.x, b.x))?.as_str()) {
            let bx = l.remove(i + 1).x;
            l[i].x.push_str(&bx);
        } else {
            i += 1;
        }
    }
    Ok(())
}

#[derive(Clone, Default)]
struct Front {
    title: String,
    rest: Vec<(u8, usize, String)>,
    heads: Vec<String>,
    who: String,
    press: bool,
}

struct Add<'a> {
    title: &'a str,
    nt: String,
    rest: Vec<(u8, usize, String)>,
}
impl Add<'_> {
    fn add(&mut self, rank: u8, i: usize, t: &str) -> R<()> {
        let _ = self.title;
        let t = sub(x!("^[\\s\\-\u{2013}\u{2014}=~<>\u{2039}\u{203a}|,\u{2756}\u{25cb}\u{25a1}\u{25aa}\u{2022}]+|[\\s\\-\u{2013}\u{2014}=~<>\u{2039}\u{203a}|,]+$"), t)?;
        let q = key(&t)?;
        if q.is_empty() || self.nt.contains(&q) || (q.contains(&self.nt) && 2 * clen(&self.nt) > clen(&q)) || r!(HOLE, HOLE_F).search(&t)? {
            return Ok(());
        }
        let keys: Vec<String> = self.rest.iter().map(|y| key(&y.2)).collect::<R<_>>()?;
        if keys.iter().any(|k| k.contains(&q)) {
            return Ok(());
        }
        let mut k = keys.iter();
        self.rest.retain(|y| {
            let ky = k.next().unwrap();
            !q.contains(ky.as_str()) || y.0 < rank || clen(&q) > 2 * clen(ky)
        });
        self.rest.push((rank, i, t));
        Ok(())
    }
}

fn front(items: Vec<It>, short: bool, web: bool) -> R<(Option<Front>, usize)> {
    let mut raw: Vec<It> = vec![];
    let mut text = 0;
    let mut used = 0;
    for it in items {
        used += 1;
        if !it.x.is_empty() {
            if clen(&it.x) > 160 && it.cell.is_none() {
                text += 1;
            }
            raw.push(it);
            if raw.len() >= N_ITEMS || text > 4 {
                break;
            }
        }
    }
    for x in raw.iter_mut().take(12) {
        let pat = x!("((?:\u{bcf4}\\s*\u{b3c4}|\u{b3d9}\\s*\u{c815})\\s*(?:\u{cc38}\\s*\u{ace0}|\u{c124}\\s*\u{ba85}|\u{d574}\\s*\u{ba85})?\\s*\u{c790}\\s*\u{b8cc})\\s*(?=\\S)");
        if x.x.starts_with(['\u{bcf4}', '\u{b3d9}']) {
            if let Some(rest) = after_match(pat, &x.x)? {
                if r!(ORG, ORG_F).full(&tight(&rest)?)? {
                    x.x = rest;
                }
            }
        }
    }
    split_label(&mut raw)?;
    let l = lines(raw)?;
    if l.is_empty() {
        return Ok((None, used));
    }
    let mut w: Vec<(f64, usize)> = vec![];
    for x in &l {
        if (x.z != 0.0 && x.h == 0 && x.cell.is_none()) || (x.z != 0.0 && running(&x.x, false)) {
            match w.iter_mut().find(|e| e.0 == x.z) {
                Some(e) => e.1 += clen(&x.x),
                None => w.push((x.z, clen(&x.x))),
            }
        }
    }
    let body = w.iter().copied().fold(None::<(f64, usize)>, |m, e| match m {
        Some(m) if (m.1, -m.0) >= (e.1, -e.0) => Some(m),
        _ => Some(e),
    });
    let body = body.map(|e| e.0).unwrap_or(0.0);
    let mut k = title_of(&l, body, short)?;
    let mut named: Option<(String, usize)> = None;
    'n: for (at, x) in l.iter().take(40).enumerate() {
        for (kd, v) in &x.lab {
            if *kd == K::Name && !v.is_empty() && name(v)? && good(v)? && clen(v) <= 150 {
                named = Some((v.clone(), at));
                break 'n;
            }
        }
    }
    if let Some((v, _)) = &named {
        if r!(LATER, LATER_F).search(v)? || r!(HOLE, HOLE_F).search(v)? {
            named = None;
        }
    }
    if let (Some((v, at)), Some(kk)) = (&named, k) {
        if l[*at].cell.is_none() && r!(SAYS, SAYS_F).is_match(&l[*at].x)? && *at < kk && !r!(HOLE, HOLE_F).search(v)? {
            k = None;
        }
    }
    if k.is_none() && named.is_none() {
        return Ok((None, used));
    }
    let (k, a, b, mut title) = match k {
        None => {
            let v = named.as_ref().unwrap().0.clone();
            let Some(i) = l.iter().position(|x| x.lab.iter().any(|(kd, y)| *kd == K::Name && *y == v)) else { return Err(Bail("docmark: named".into())) };
            (i, i, i, v)
        }
        Some(k) => {
            let (a, b) = whole(&l, k, body)?;
            let mut title = l[a..=b].iter().map(|x| x.x.as_str()).collect::<Vec<_>>().join(" ");
            if let Some(rest) = after_match(x!("\\s*(?:\u{c81c}\\s*\u{baa9}|\u{ac74}\\s*\u{ba85}|subject|title|re)\\s*[:\u{ff1a}]\\s*(?=\\S)", i), &title)? {
                title = rest;
            }
            if r!(PREFIX, PREFIX_F).search(&title)? {
                let s = sub(r!(PREFIX, PREFIX_F), &title)?;
                let s = sub(x!("[\\s\\-\u{2013}\u{2014}:(,]+$"), &s)?;
                if !s.is_empty() {
                    title = s;
                }
            }
            (k, a, b, title)
        }
    };
    let mut ad = Add { title: "", nt: key(&title)?, rest: vec![] };
    if let Some((v, _)) = &named {
        let v = v.clone();
        if key(&v)? != key(&title)? && l[k].cell.is_some() && l.iter().any(|x| x.boxed == l[k].boxed && x.lab.iter().any(|(kd, y)| *kd == K::Name && *y == v)) {
            let t = title.clone();
            ad.add(1, k, &t)?;
            title = v;
            ad.nt = key(&title)?;
        }
    }
    if let Some((v, at)) = &named {
        if !key(&title)?.contains(&key(v)?) {
            ad.add(0, *at, v)?;
        }
    }
    let mut heads: Vec<String> = l[..=b].iter().filter(|x| x.h != 0).map(|x| x.x.clone()).collect();
    let mut end = l.len();
    for i in b + 1..l.len() {
        if (l[i].h != 0 && l[i].lab.is_empty() && !r!(DAY, DAY_F).full(l[i].x.trim_matches(|c| "() ".contains(c)))?) || toc(&l[i].x)? || l[i].p > l[b].p + 1 || i > b + 30 {
            end = i;
            break;
        }
    }
    let (mut give, mut any): (Option<(usize, String)>, Option<(usize, String)>) = (None, None);
    let mut who = String::new();
    let mut big = 0;
    for (i, x) in l[..end].iter().enumerate() {
        for (kd, v) in &x.lab {
            if *kd == K::When && !day(v)?.is_empty() {
                let slot = if x!("\\s*\u{bc30}\\s*\u{d3ec}").is_match(&x.x)? { &mut give } else { &mut any };
                if slot.is_none() {
                    let c = chs(v);
                    let pat = x!("\u{bc30}\\s*\u{d3ec}\\s*[:\u{ff1a}]?");
                    let (mut pos, mut last) = (0, 0);
                    while pos < c.len() {
                        match pat.ex(&c, pos, Mode::Search)? {
                            Some(m) => {
                                pos = m[1] as usize;
                                last = pos;
                            }
                            None => break,
                        }
                    }
                    let mut d = day(&c[last..].iter().collect::<String>())?;
                    if d.is_empty() {
                        d = day(v)?;
                    }
                    *slot = Some((i, d));
                }
            } else if *kd == K::Who && !org(v)?.is_empty() && who.is_empty() {
                who = org(v)?;
                let w = who.clone();
                ad.add(1, i, &w)?;
            } else if *kd == K::No && x!(r"\d").search(v)? && clen(v) <= 40 && !r!(PHONE, PHONE_F).search(v)? && !sc::template(v)? {
                let lab = groups(x!(r"\s*(version|revision|rev|issue|ref)", i), &x.x, Mode::Match)?;
                let first: String = v.chars().take(1).collect();
                match lab {
                    Some(g) if !x!(r"[a-z]", i).search(&first)? => {
                        let w = g[1].clone().unwrap_or_default();
                        if !w.is_ascii() {
                            return Err(Bail("docmark: capitalize".into()));
                        }
                        let w = w[..1].to_ascii_uppercase() + &w[1..].to_ascii_lowercase();
                        ad.add(1, i, &format!("{} {}", w, v))?;
                    }
                    _ => ad.add(1, i, v)?,
                }
            }
        }
    }
    let mut d: Option<(usize, String)> = give.or(any);
    if let Some((i, t)) = &d {
        ad.add(0, *i, t)?;
    }
    let mut nw = 0;
    for i in 0..a {
        let x = &l[i];
        let t = x.x.as_str();
        if !x.lab.is_empty()
            || clen(t) > 100
            || t.starts_with(['#', '*', '\u{203b}'])
            || r!(MAST, MAST_F).full(&key(t)?)?
            || r!(PHONE, PHONE_F).search(t)?
            || r!(RANKS, RANKS_F).search(t)?
            || Rx(sc::URL, 2).search(t)?
            || r!(PRESS, PRESS_F).search(t)?
            || x.li
            || running(t, false)
            || says(t)?
            || x!("\\s\u{c774}\u{d6c4}$|\u{bcf4}\u{b3c4}\u{c790}\u{b8cc}").search(t)?
            || x!(r"(?:note|address of)\b|official$", i).is_match(t)?
            || t.matches('\u{2610}').count() > 1
            || r!(LATER, LATER_F).search(t)?
        {
            continue;
        }
        let dt = day(t)?;
        if !dt.is_empty() || (date(t)? && x!(r"[\W\d]*(?:\w+\W+)?(?:19|20)\d\d\W*").full(t)?) {
            if d.is_none() {
                let v = if dt.is_empty() { t.to_string() } else { dt };
                ad.add(0, i, &v)?;
                d = Some((i, v));
            }
            continue;
        }
        if body != 0.0 && x.z >= 1.25 * body && name(t)? && good(t)? && big < 2 && !(x.boxed.is_some() && l[a].boxed.is_none() && r!(ORG, ORG_F).full(t)?) {
            big += 1;
            ad.add(1, i, t)?;
            continue;
        }
        let o = org(t)?;
        if Rx(sc::ISSUER, 2).search(&o)?
            && clen(t) <= 60
            && (t.chars().next().is_some_and(|c| c > '\u{2e7f}') || (sc::nsplit_(t) > 1 && x!(r"\b[A-Z]").count(t)? > 1))
            && !(!who.is_empty() && x.cell.is_some())
            && nw < 2
        {
            nw += 1;
            ad.add(1, i, &o)?;
        } else if i + 1 == a && x.cell.is_none() && sc::content_line(t, &title)? && name(t)? {
            ad.add(2, i, t)?;
        }
    }
    for i in b + 1..l.len() {
        let x = &l[i];
        let t = x.x.as_str();
        if !x.lab.is_empty() || x.lk {
            continue;
        }
        if (x.cell.is_some() && !(l[b].cell == x.cell && l[b].boxed == x.boxed)) || running(t, false) || says(t)? || toc(t)? || x.p > l[b].p || i - b > 12 {
            break;
        }
        if x!("[\u{ac00}-\u{d7a3}] {1,3}[\u{ac00}-\u{d7a3}](?=\\s|$)").is_match(t)? {
            break;
        }
        let nt = l.get(i + 1);
        let dated = date(t)?;
        if x.h != 0 {
            let nx = l[i + 1..].iter().find(|y| y.h != 0);
            let ok = (dated && clen(t) <= 60 && !r!(NUMBERED, NUMBERED_F).is_match(t)? && nt.is_some_and(|n| !running(&n.x, false) && !n.li && n.cell.is_none()))
                || r!(DAY, DAY_F).full(t.trim_matches(|c| "() ".contains(c)))?
                || r!(BY, BY_F).is_match(t)?
                || match nx {
                    Some(n) => x.z != 0.0 && n.z != 0.0 && x.z >= 1.25 * n.z && !r!(NUMBERED, NUMBERED_F).is_match(t)? && !SECTION.contains(key(t)?.as_str()),
                    None => false,
                };
            if !ok {
                break;
            }
            heads.push(t.to_string());
        }
        if let Some(n) = nt {
            let nz = |d: f64| if n.z != 0.0 { n.z } else { d };
            if x.h == 0
                && !x.li
                && !x!("\\s*[-\u{2013}\u{2014}=(]").is_match(t)?
                && ((x.bold && !n.bold) || x.z >= 1.2 * nz(99.0))
                && (running(&n.x, false) || says(&n.x)? || n.li)
                && !dated
                && !(i == b + 1 && x.z >= 1.2 * nz(99.0))
            {
                break;
            }
        }
        if !x.li && i > b + 1 && l[i - 1].li && l[i - 1].boxed == x.boxed && !x!("\\s*[-\u{2013}\u{2014}=]").is_match(t)? && !dated {
            continue;
        }
        if (x.li && !x!("\\s*[-\u{2013}\u{2014}=]\\s*\\S").is_match(t)?) || (r!(NUMBERED, NUMBERED_F).is_match(t)? && !dated) {
            break;
        }
        if x!(r"note\b", i).is_match(t)? || r!(POST, POST_F).search(t)? || t.matches('\u{2610}').count() > 1 || r!(LATER, LATER_F).search(t)? {
            continue;
        }
        if web && i > b + 1 && !dated {
            continue;
        }
        if (t.chars().filter(|&c| isalpha(c)).count() as f64) < 0.5 * clen(&t.replace(' ', "")) as f64 && !dated && !x!(r"[A-Z]{2,}\b").is_match(t)? {
            continue;
        }
        if r!(PHONE, PHONE_F).search(t)?
            || (r!(RANKS, RANKS_F).search(t)? && high(t))
            || clen(t) > 120
            || !sc::content_line(t, &title)?
            || SECTION.contains(key(t)?.as_str())
            || t.starts_with(['#', '*', '\u{203b}'])
            || r!(PRESS, PRESS_F).search(t)?
            || r!(LEGAL, LEGAL_F).search(t)?
            || (x!(r"[^\W\d]\s+\d{1,3}$").search(t)? && !dated)
            || x!(r"(?:dear|hello|address of)\b", i).is_match(t)?
        {
            continue;
        }
        if i == b + 1 && !x.li && body != 0.0 && x.z >= 1.25 * body && good(t)? && !r!(BY, BY_F).is_match(t)? && !dated {
            ad.add(0, i, t)?;
            continue;
        }
        let short_enough = clen(t) <= 60;
        let rank = if date(&sub(Rx(sc::URL, 2), t)?)? && short_enough {
            if d.is_none() && !ad.rest.iter().any(|y| y.0 == 0) {
                0
            } else {
                1
            }
        } else if Rx(sc::ISSUER, 2).search(t)? && short_enough {
            1
        } else if !x.li {
            2
        } else {
            3
        };
        ad.add(rank, i, t)?;
    }
    let mut press = false;
    for x in l.iter().take(12) {
        if r!(MAST, MAST_F).full(&key(&x.x)?)? {
            press = true;
            break;
        }
    }
    Ok((Some(Front { title, rest: ad.rest, heads, who, press }), used))
}

fn compose(title: &str, rest: &[(u8, usize, String)], budget: f64) -> R<String> {
    let title = sc::cut(title, budget);
    let mut n = sc::tok(&title);
    let mut takes: Vec<(usize, &str)> = vec![];
    let mut order: Vec<&(u8, usize, String)> = rest.iter().collect();
    order.sort_by_key(|y| (y.0, y.1));
    for (_, i, t) in order {
        if !day(t)?.is_empty() && nwords(&sub(r!(DAY, DAY_F), t)?)? < 2 {
            let mut dated = false;
            for (_, y) in &takes {
                if !day(y)?.is_empty() {
                    dated = true;
                    break;
                }
            }
            if dated {
                continue;
            }
        }
        if n + sc::tok(t) + 1.0 <= budget {
            takes.push((*i, t));
            n += sc::tok(t) + 1.0;
        }
    }
    takes.sort();
    let mut parts = vec![title.as_str()];
    parts.extend(takes.iter().map(|x| x.1));
    Ok(parts.join(" \u{b7} "))
}
fn clean(t: &str) -> R<String> {
    if t.is_ascii() && !t.contains("[^") {
        return Ok(norm(t));
    }
    let pat = x!("\\[\\^[^\\]]*\\]|[\u{e000}-\u{f8ff}\u{f0000}-\u{10ffff}\u{ad}\u{200b}-\u{200f}\u{2060}\u{feff}\u{fffc}\u{fffd}]|\u{b6}\\s*$");
    Ok(norm(&sub(pat, t)?))
}
fn say(c: Option<&Front>, mode: &str) -> R<String> {
    let Some(c) = c else { return Ok(String::new()) };
    if c.title.is_empty() {
        return Ok(String::new());
    }
    let mut rest = vec![];
    if mode != "title" {
        for (r, i, t) in &c.rest {
            rest.push((*r, *i, clean(t)?));
        }
    }
    Ok(sc::comment_text(&compose(&clean(&c.title)?, &rest, BUDGET)?))
}
fn mail(its: &[It]) -> R<Option<Front>> {
    let sub_ = its.iter().find(|x| x.mh).map(|x| x.x.clone()).unwrap_or_default();
    let mut f: Vec<(String, String)> = vec![];
    for x in its {
        if x.mf {
            let (k, v) = x.x.split_once(':').unwrap_or((&x.x, ""));
            let k = key(k)?;
            if !f.iter().any(|e| e.0 == k) {
                f.push((k, strip(v).to_string()));
            }
        }
    }
    let c = front(its.iter().filter(|x| !x.mh && !x.mf).cloned().collect(), false, false)?.0;
    let subj = if x!(r"\(.*\)").full(&sub_)? { String::new() } else { sub_ };
    let get = |k: &str| f.iter().find(|e| e.0 == k).map(|e| e.1.clone()).unwrap_or_default();
    let mut v = get("\u{b0a0}\u{c9dc}");
    if v.is_empty() {
        v = get("date");
    }
    let mut rest = vec![];
    let m = groups(x!(r"\d{1,2} [A-Z][a-z]{2} (?:19|20)\d\d|(?:19|20)\d\d-\d\d-\d\d"), &v, Mode::Search)?;
    let d = day(&v)?;
    if m.is_some() || !d.is_empty() {
        rest.push((2u8, 1001usize, match m {
            Some(g) => g[0].clone().unwrap_or_default(),
            None => d,
        }));
    }
    if subj.is_empty() {
        return Ok(c.map(|mut c| {
            c.rest.extend(rest);
            c
        }));
    }
    if let Some(c) = &c {
        let (a, b) = (key(&c.title)?, key(&subj)?);
        if b.contains(&a) || a.contains(&b) {
            let mut heads = vec![subj.clone()];
            heads.extend(c.heads.iter().cloned());
            let mut r = c.rest.clone();
            r.extend(rest);
            return Ok(Some(Front { title: subj, rest: r, heads, ..Default::default() }));
        }
    }
    Ok(Some(Front { title: subj.clone(), rest, heads: vec![subj], ..Default::default() }))
}

fn property(c: Option<Front>, meta: &Meta, fmt: &str, head: &str, bookname: &mut dyn FnMut() -> R<bool>) -> R<Option<Front>> {
    let t = norm(&meta.title);
    let mut c = c.unwrap_or_default();
    let done = |c: Front| if c.title.is_empty() { None } else { Some(c) };
    if fmt == "md" {
        let mut rest = vec![];
        for (i, (k, v)) in meta.front.iter().enumerate() {
            let mut s = v.clone();
            if *k == 0 {
                let d = day(v)?;
                if !d.is_empty() {
                    s = d;
                }
            }
            rest.push((*k, 500 + i, s));
        }
        if !t.is_empty() && name(&t)? && !meta.own {
            c = Front { title: t.clone(), heads: vec![t], ..Default::default() };
        }
        if c.title.is_empty() {
            return Ok(None);
        }
        let mut all = c.title.clone();
        for y in &c.rest {
            all.push_str(&y.2);
        }
        let all = key(&all)?;
        for y in rest {
            if !all.contains(&key(&y.2)?) {
                c.rest.push(y);
            }
        }
        return Ok(Some(c));
    }
    let mut alone = false;
    if fmt == "epub" {
        alone = bookname()?;
        if alone {
            c.rest.clear();
        }
    }
    if t.is_empty() || !name(&t)? || x!(r"\.(?:docx?|html?|hwpx?|pdf|indd|epub)\b|_|^(?:untitled|unknown|index|home)\b", i).search(&t)? {
        return Ok(done(c));
    }
    if alone {
        c.title = t;
        return Ok(Some(c));
    }
    if fmt == "epub" {
        let who = norm(&meta.author);
        let (nt, nc) = (key(&t)?, key(&c.title)?);
        let mut rest = vec![];
        if !(!nc.contains(&nt) && !nt.contains(&nc)) {
            for y in &c.rest {
                if sc::content_line(&y.2, &t)? {
                    rest.push(y.clone());
                }
            }
        }
        let said: HashSet<String> = sc::words(&format!("{} {}", t, rest.iter().map(|y| y.2.as_str()).collect::<Vec<_>>().join(" ")))?.into_iter().collect();
        if !who.is_empty() && !x!(sc::PERSON).search(&who)? && clen(&who) <= 60 && !sc::words(&who)?.iter().any(|w| clen(w) > 2 && said.contains(w)) {
            rest.push((2, 500, who));
        }
        c.title = t;
        c.rest = rest;
        return Ok(Some(c));
    }
    let tc = chs(&t);
    let mut parts: Vec<String> = vec![];
    let (mut last, mut pos) = (0usize, 0usize);
    while pos < tc.len() {
        match r!(SEP, SEP_F).ex(&tc, pos, Mode::Search)? {
            Some(m) => {
                parts.push(tc[last..m[0] as usize].iter().collect());
                last = m[1] as usize;
                pos = last;
            }
            None => break,
        }
    }
    parts.push(tc[last..].iter().collect());
    parts.retain(|p| !strip(p).is_empty());
    if parts.is_empty() {
        return Ok(done(c));
    }
    let site = if parts.len() > 1 { strip(parts.last().unwrap()).to_string() } else { String::new() };
    let own = if site.is_empty() { t.clone() } else { t[..t.rfind(&site).unwrap_or(0)].trim_end_matches(|x| " -|\u{2013}\u{2014}\u{b7}\u{bb}\u{2022}:".contains(x)).to_string() };
    let (h, p0) = (key(&c.title)?, key(&parts[0])?);
    if !h.is_empty() && h != p0 && p0.contains(&h) && clen(&p0) as f64 <= 2.5 * clen(&h) as f64 && !key(&site)?.contains(&h) {
        c.title = strip(&parts[0]).to_string();
    } else if !h.is_empty() && (h == p0 || key(&own)?.contains(&h) || (parts.len() > 1 && h.contains(&p0) && clen(&p0) >= 4)) {
    } else if clen(&p0) >= 2 && (parts.len() > 1 || good(&parts[0])?) && name(&parts[0])? && key(head)?.contains(&p0) {
        c = Front { title: strip(&parts[0]).to_string(), heads: c.heads, ..Default::default() };
    } else {
        return Ok(if h.is_empty() { None } else { Some(c) });
    }
    if !site.is_empty() {
        let ns = key(&site)?;
        let mut said = key(&c.title)?.contains(&ns) || clen(&site) > 40;
        for y in &c.rest {
            said = said || key(&y.2)?.contains(&ns);
        }
        if !said {
            c.rest.push((1, 500, site));
        }
    }
    Ok(Some(c))
}

#[derive(Default)]
struct Meta {
    title: String,
    author: String,
    front: Vec<(u8, String)>,
    own: bool,
}

fn line_starts(t: &str) -> impl Iterator<Item = usize> + '_ {
    std::iter::once(0).chain(t.match_indices('\n').map(|(i, _)| i + 1))
}

fn front_matter(src: &str, meta: &mut Meta) -> R<()> {
    let head = src.strip_prefix('\u{feff}').unwrap_or(src).trim_start_matches(is_space);
    if !(head.starts_with("---") || head.starts_with("+++")) {
        return Ok(());
    }
    let c = chs(src);
    let pat = Rx("\u{feff}?\\s*(---|\\+\\+\\+)[ \\t]*\\r?\\n(.*?)\\r?\\n\\1[ \\t]*(?:\\r?\\n|$)", 16);
    let Some(m) = pat.ex(&c, 0, Mode::Match)? else { return Ok(()) };
    let body_at = m[1] as usize;
    let block = c[m[4] as usize..m[5] as usize].to_vec();
    let mut f: Vec<(String, String)> = vec![];
    let line = x!("(?<![^\\n])([A-Za-z_\\-\u{ac00}-\u{d7a3} ]{2,30})\\s*[:=][ \\t]*(\\S.*)(?![^\\n])");
    let mut pos = 0;
    while pos < block.len() {
        let Some(g) = line.ex(&block, pos, Mode::Search)? else { break };
        let k = key(&take(&block, g[2], g[3]))?;
        let v = take(&block, g[4], g[5]);
        let v = strip(&v).trim_matches(['"', '\'']).to_string();
        if !f.iter().any(|e| e.0 == k) {
            f.push((k, v));
        }
        pos = (g[1] as usize).max(pos + 1);
    }
    let mut out = vec![];
    for (rank, keys) in [
        (0u8, "date published updated \u{b0a0}\u{c9dc} \u{c791}\u{c131}\u{c77c} \u{c77c}\u{c790}"),
        (1, "organization organisation publisher department company \u{ae30}\u{ad00} \u{bd80}\u{c11c} \u{bc1c}\u{d589}"),
        (1, "docno documentno number reference \u{bb38}\u{c11c}\u{bc88}\u{d638}"),
        (2, "author \u{c791}\u{c131}\u{c790}"),
    ] {
        let v = keys.split(' ').find_map(|k| f.iter().find(|e| e.0 == k && !e.1.is_empty()).map(|e| e.1.clone())).unwrap_or_default();
        if !v.is_empty() && clen(&v) <= 60 && !v.starts_with(|c| "[{|>&*".contains(c)) && !x!(sc::PERSON).search(&v)? && !sc::template(&v)? && (rank != 0 || !day(&v)?.is_empty()) {
            out.push((rank, v));
        }
    }
    let rest: String = c[body_at..].iter().collect();
    let mut body = rest;
    if body.contains("```") || body.contains("~~~") {
        body = sub(Rx("(?<![^\\n]) {0,3}(```+|~~~+).*?(?<![^\\n]) {0,3}\\1", 16), &body)?;
    }
    meta.own = x!("(?<![^\\n])# +\\S|(?<![^\\n])\\S.*\\n=+[ \\t]*(?![^\\n])").search(&body)?;
    meta.title = f.iter().find(|e| e.0 == "title").map(|e| e.1.clone()).unwrap_or_default();
    meta.front = out;
    Ok(())
}

pub type Parts = Vec<(String, String, Vec<String>)>;

fn mark(blocks: &[V], fmt: &str, meta: &Meta, mode: &str, has_meta: bool, bookname: &mut dyn FnMut() -> R<bool>) -> R<Parts> {
    let mut its = vec![];
    if fmt == "pdf" {
        pdf_items(blocks, None, &mut its)?;
    } else {
        items(blocks, None, None, &mut its)?;
    }
    if fmt == "eml" || fmt == "msg" {
        let mut part: Vec<(String, Vec<It>)> = vec![(String::new(), vec![])];
        for it in its {
            if it.att {
                part.push((it.x.clone(), vec![]));
            } else if !it.x.is_empty() {
                part.last_mut().unwrap().1.push(it);
            }
        }
        let mut out: Parts = vec![];
        for (at, its) in part {
            let c = if !at.is_empty() {
                let its: Vec<It> = its
                    .into_iter()
                    .take(N_ITEMS)
                    .map(|mut x| {
                        if x.h != 0 {
                            x.h = (x.h - 2).max(1);
                        }
                        x
                    })
                    .collect();
                front(its, false, false)?.0
            } else {
                mail(&its)?
            };
            let mut s = say(c.as_ref(), mode)?;
            if s.is_empty() && !at.is_empty() {
                s = out[0].1.clone();
            }
            out.push((at, s, c.map(|c| c.heads).unwrap_or_default()));
        }
        return Ok(if out.iter().any(|x| !x.1.is_empty()) { out } else { vec![] });
    }
    let web = matches!(fmt, "md" | "html" | "htm" | "xhtml");
    let webmeta = matches!(fmt, "html" | "htm" | "xhtml" | "epub" | "md");
    let texts: Vec<String> = if webmeta { its.iter().map(|x| x.x.clone()).collect() } else { vec![] };
    let (mut c, used) = front(its, fmt == "md", web)?;
    if webmeta && has_meta {
        let mut head = String::new();
        for t in texts.iter().take(used) {
            head.push_str(t);
            if head.len() > 24000 {
                break;
            }
        }
        let head: String = head.chars().take(6000).collect();
        c = property(c, meta, fmt, &head, bookname)?;
    }
    if let Some(c) = &mut c {
        if c.press && c.who.is_empty() {
            let who = contact(blocks)?;
            if !who.is_empty() {
                c.rest.push((1, 900, who));
            }
        }
    }
    let t = say(c.as_ref(), mode)?;
    Ok(if t.is_empty() { vec![] } else { vec![(String::new(), t, c.unwrap().heads)] })
}

pub fn of(fmt: &str, blocks: &V, meta: &V, mode: &str, source: Option<&str>, bookname: &mut dyn FnMut() -> R<bool>) -> R<Parts> {
    let text = |k: &str| -> R<String> {
        match meta.get(k) {
            Some(V::Str(s)) => Ok(s.to_string()),
            Some(v) if v.truthy() => Err(Bail("docmark: meta".into())),
            _ => Ok(String::new()),
        }
    };
    let mut m = Meta { title: text("title")?, author: text("author")?, ..Default::default() };
    let mut has = matches!(meta, V::Dict(d) if !d.borrow().is_empty());
    if let Some(src) = source {
        let head: String = src.chars().take(20000).collect();
        let before = (m.title.clone(), m.front.len());
        front_matter(&head, &mut m)?;
        has = has || before != (m.title.clone(), m.front.len()) || !m.front.is_empty() || m.own;
    }
    mark(&blocks.items(), fmt, &m, mode, has, bookname)
}

fn cut_data(t: &str) -> String {
    let b = t.as_bytes();
    let mut o = String::with_capacity(t.len().min(4096));
    let (mut done, mut from) = (0, 0);
    while let Some(p) = t[from..].find("data:") {
        let p = from + p;
        from = p + 5;
        if p == 0 || !matches!(b[p - 1], b'"' | b'\'' | b'(') {
            continue;
        }
        let rest = &t[p + 5..];
        let n = rest.find(['"', '\'', ')']).unwrap_or(rest.len());
        if rest[..n].chars().take(99).count() == 99 {
            o.push_str(&t[done..p]);
            done = p + 5 + n;
            from = done;
        }
    }
    o.push_str(&t[done..]);
    o
}
fn tlen(t: &str) -> R<f64> {
    let cut;
    let t = if t.contains("data:") {
        cut = cut_data(t);
        cut.as_str()
    } else {
        t
    };
    if t.is_ascii() {
        return Ok(t.len() as f64 / 3.5);
    }
    let n = clen(t);
    let c = (t.len() - n) as f64 / 2.0;
    Ok(0.65 * c + (n as f64 - c) / 3.5)
}
fn plain(t: &str) -> R<String> {
    let u;
    let t = if t.contains('&') {
        u = crate::e2e::mail::common::html_unescape(t)?;
        u.as_str()
    } else {
        t
    };
    if t.contains(']') {
        let c = chs(t);
        let mut o = String::new();
        let mut pos = 0;
        let pat = x!(r"\]\([^)]*\)|\[\^[^\]]*\]");
        while pos < c.len() {
            match pat.ex(&c, pos, Mode::Search)? {
                Some(m) => {
                    o.extend(&c[pos..m[0] as usize]);
                    o.push(']');
                    pos = m[1] as usize;
                }
                None => break,
            }
        }
        o.extend(&c[pos.min(c.len())..]);
        return key(&o);
    }
    key(t)
}
struct Head {
    k: isize,
    start: usize,
    end: usize,
    text: String,
    level: usize,
    fence: Option<String>,
}
fn heads_of(m: &str, out: &mut Vec<Head>, k: isize) {
    for a in line_starts(m) {
        let e = m[a..].find('\n').map_or(m.len(), |i| a + i);
        let line = &m[a..e];
        let s = line.len() - line.trim_start_matches(' ').len();
        if s > 3 {
            continue;
        }
        let r = &line[s..];
        if r.starts_with('#') {
            let level = r.len() - r.trim_start_matches('#').len();
            if level > 6 {
                continue;
            }
            let after = &r[level..];
            let body = after.trim_start_matches([' ', '\t']);
            if body.len() == after.len() || body.chars().next().is_none_or(is_space) {
                continue;
            }
            out.push(Head { k, start: a, end: e, text: body.trim_end_matches([' ', '\t']).to_string(), level, fence: None });
        } else if r.starts_with("```") || r.starts_with("~~~") {
            out.push(Head { k, start: a, end: e, text: String::new(), level: 0, fence: Some(r.to_string()) });
        }
    }
}
fn fence(line: &str, now: String) -> String {
    let t = line.trim_start_matches(is_space);
    let sign = t.chars().next().filter(|&c| c == '`' || c == '~');
    let n = match sign {
        Some(c) => t.len() - t.trim_start_matches(c).len(),
        None => 0,
    };
    let run = if n >= 3 { &t[..n] } else { "" };
    let rest = if n >= 3 { &t[n..] } else { "" };
    let rest = rest.split('\n').next().unwrap_or("");
    if !now.is_empty() {
        return if !run.is_empty() && run.starts_with(&now) && strip(rest).is_empty() { String::new() } else { now };
    }
    if !run.is_empty() && (run.starts_with('~') || !rest.contains('`')) {
        run.to_string()
    } else {
        String::new()
    }
}
fn blank_code(t: &str) -> String {
    let mut o = t.as_bytes().to_vec();
    let mut i = 0;
    while let Some(a) = t[i..].find('`') {
        let a = i + a;
        let Some(b) = t[a + 1..].find('`') else { break };
        let b = a + 1 + b;
        for x in &mut o[a..=b] {
            *x = b' ';
        }
        i = b + 1;
    }
    String::from_utf8(o).unwrap_or_else(|_| t.to_string())
}
fn figure_word(t: &str) -> Option<usize> {
    let mut it = t.char_indices();
    for want in "figure".chars() {
        let (_, c) = it.next()?;
        if !(c.eq_ignore_ascii_case(&want) || (want == 'i' && matches!(c, '\u{130}' | '\u{131}'))) {
            return None;
        }
    }
    match it.next() {
        Some((_, c)) if crate::unitab2::is_w(c) => None,
        Some((n, _)) => Some(n),
        None => Some(t.len()),
    }
}
fn figure_spans(m: &str) -> Vec<(usize, usize)> {
    let mut out = vec![];
    let mut pos = 0;
    while let Some(p) = m[pos..].find('<') {
        let p = pos + p;
        pos = p + 1;
        let Some(n) = figure_word(&m[p + 1..]) else { continue };
        let mut at = p + 1 + n;
        while let Some(q) = m[at..].find('<') {
            let q = at + q;
            at = q + 1;
            let close = m[q + 1..].starts_with('/');
            let w = q + 1 + close as usize;
            if let Some(n) = figure_word(&m[w..]) {
                if close && m[w + n..].starts_with('>') {
                    out.push((p, w + n + 1));
                    pos = w + n + 1;
                }
                break;
            }
        }
    }
    out
}
fn tables(m: &str) -> Vec<(usize, usize)> {
    let owned;
    let m = if m.contains('`') {
        owned = blank_code(m);
        owned.as_str()
    } else {
        m
    };
    let b = m.as_bytes();
    let word = |i: usize| m[i..].chars().next().is_some_and(crate::unitab2::is_w);
    let (mut out, mut depth, mut at) = (vec![], 0usize, 0usize);
    let mut i = 0;
    while let Some(p) = m[i..].find('<') {
        let p = i + p;
        i = p + 1;
        let close = b.get(p + 1) == Some(&b'/');
        let q = p + 1 + close as usize;
        if b.len() < q + 5 || !b[q..q + 5].eq_ignore_ascii_case(b"table") || (b.len() > q + 5 && word(q + 5)) {
            continue;
        }
        if !close {
            if depth == 0 {
                at = p;
            }
            depth += 1;
        } else if depth > 0 {
            depth -= 1;
            if depth == 0 {
                out.push((at, q + 5));
            }
        }
    }
    out
}
fn again(parts: &[(usize, usize, &str)], every: f64) -> R<Vec<(usize, usize, bool)>> {
    let (mut out, mut run, mut table, mut above, mut fc) = (vec![], 0.0f64, 0i64, String::new(), String::new());
    for &(k, at0, text) in parts {
        let mut at = at0;
        let mut prev = true;
        for x in text.split('\n') {
            if x.chars().all(is_space) {
                prev = true;
            } else {
                let html = x.contains('<');
                let f: String = x.trim_start_matches(is_space).chars().take(3).collect();
                if run >= every
                    && table == 0
                    && fc.is_empty()
                    && !x.starts_with([' ', '\t', '|', '>'])
                    && !r!(LATE, LATE_F).is_match(x)?
                    && !(x.starts_with('<') && clen(&above) <= 80 && r!(TABLE, TABLE_F).is_match(x)?)
                {
                    let item = r!(ITEM, ITEM_F).is_match(x)?;
                    let tail = above.trim_end_matches(is_space);
                    if (prev && !(item && (tail.ends_with(':') || tail.ends_with('\u{ff1a}')))) || (item && (above.starts_with(' ') || r!(ITEM, ITEM_F).is_match(&above)?)) {
                        out.push((k, at, !prev));
                        run = 0.0;
                    }
                }
                if (f == "```" || f == "~~~") && fc != "$$" {
                    fc = fence(x, fc);
                } else if f.starts_with("$$") && x.matches("$$").count() == 1 && (fc.is_empty() || fc == "$$") {
                    fc = if fc.is_empty() { "$$".into() } else { String::new() };
                } else if html && fc.is_empty() {
                    let mut low = x.to_lowercase();
                    if low.contains('`') {
                        let mut o = String::new();
                        let mut r = low.as_str();
                        while let Some(a) = r.find('`') {
                            let Some(b) = r[a + 1..].find('`') else { break };
                            o.push_str(&r[..a]);
                            r = &r[a + b + 2..];
                        }
                        o.push_str(r);
                        low = o;
                    }
                    let n = |s: &str| low.matches(s).count() as i64;
                    table = (table + n("<table") - n("</table") + n("<figure") - n("</figure")).max(0);
                }
                run += tlen(x)?;
                prev = false;
                above = x.to_string();
            }
            at += x.len() + 1;
        }
    }
    Ok(out)
}
fn new_text(text: &str, above: &[&str]) -> R<String> {
    let told = |k: &str| above.iter().any(|h| !h.is_empty() && (*h == k || (clen(h) > 8 && (k.contains(h) || h.contains(k)))));
    let parts: Vec<&str> = text.split(" \u{b7} ").collect();
    if !told(&key(parts[0])?) {
        return Ok(text.to_string());
    }
    let mut out = vec![];
    for x in parts {
        if !told(&key(x)?) {
            out.push(x);
        }
    }
    Ok(out.join(" \u{b7} "))
}
fn is_short(sec: &[(usize, usize, &str)], short: usize) -> R<bool> {
    let mut n = 0;
    for (_, _, x) in sec {
        for line in x.split('\n') {
            let l = if line.contains('<') { sub(r!(TAG, TAG_F), line)? } else { line.to_string() };
            n += l.chars().filter(|&c| isalnum(c)).count();
            if n >= short {
                return Ok(false);
            }
        }
    }
    Ok(true)
}

pub fn put(page_mds: &[(i64, String)], parts: &Parts) -> R<Option<Vec<(i64, String)>>> {
    if parts.is_empty() {
        return Ok(None);
    }
    let short: usize = match std::env::var("ATPARSER_MARK_SHORT") {
        Ok(v) => strip(&v).parse().map_err(|_| Bail("ATPARSER_MARK_SHORT".into()))?,
        Err(_) => 0,
    };
    let mut todo: std::collections::VecDeque<&(String, String, Vec<String>)> = parts.iter().collect();
    let start = |p: &(String, String, Vec<String>)| -> R<(String, HashSet<String>)> { Ok((p.1.clone(), p.2.iter().map(|h| plain(h)).collect::<R<_>>()?)) };
    let (mut text, mut skip, mut opening) = (String::new(), HashSet::new(), true);
    let shown = |t: &str| format!("<!-- document: {} -->", t);
    if todo[0].0.is_empty() {
        (text, skip) = start(todo.pop_front().unwrap())?;
    }
    let first = text.clone();
    let t: Vec<&str> = page_mds.iter().map(|x| x.1.as_str()).collect();
    let mut heads = vec![Head { k: -1, start: 0, end: 0, text: String::new(), level: 0, fence: None }];
    let mut fc = String::new();
    for (k, m) in t.iter().enumerate() {
        if !(m.contains('#') || m.contains("```") || m.contains("~~~")) {
            continue;
        }
        let mut found = vec![];
        heads_of(m, &mut found, k as isize);
        if found.is_empty() {
            continue;
        }
        let mut figures: Vec<(usize, usize)> = vec![];
        if m.contains("<figure") {
            figures = figure_spans(m);
            figures.extend(tables(m));
        }
        for h in found {
            if figures.iter().any(|&(a, b)| a < h.start && h.start < b) {
                continue;
            }
            match &h.fence {
                Some(f) => fc = fence(f, fc),
                None if fc.is_empty() => heads.push(h),
                None => {}
            }
        }
    }
    let mut add: Vec<Vec<(usize, String)>> = vec![vec![]; t.len()];
    let n = t.len() as isize;
    let mut path: Vec<(usize, String)> = vec![];
    let mut any = false;
    for hi in 0..heads.len() {
        let h = &heads[hi];
        let (k2, s2) = heads.get(hi + 1).map_or((n, 0), |x| (x.k, x.start));
        let (k, e) = (h.k, h.end);
        let mut own = false;
        let mut mine = k >= 0;
        if mine {
            let q = plain(&h.text)?;
            path.retain(|x| x.0 < h.level);
            path.push((h.level, q.clone()));
            if !todo.is_empty() && q == plain(&todo[0].0)? {
                own = true;
                text = first.clone();
            } else if opening && skip.contains(&q) {
                mine = false;
            } else {
                opening = false;
            }
        }
        if !text.is_empty() {
            let mut sec: Vec<(usize, usize, &str)> = vec![];
            if k == k2 {
                if k >= 0 {
                    sec.push((k as usize, e, &t[k as usize][e..s2]));
                }
            } else {
                if k >= 0 {
                    sec.push((k as usize, e, &t[k as usize][e..]));
                }
                for i in (k + 1)..k2 {
                    sec.push((i as usize, 0, t[i as usize]));
                }
                if k2 < n && s2 != 0 {
                    sec.push((k2 as usize, 0, &t[k2 as usize][..s2]));
                }
            }
            if sec.iter().any(|(_, _, x)| !x.chars().all(is_space)) {
                if mine {
                    let here = if is_short(&sec, short)? { new_text(&text, &path.iter().map(|x| x.1.as_str()).collect::<Vec<_>>())? } else { text.clone() };
                    if !here.is_empty() {
                        let m = t[k as usize];
                        let y = if e + 1 >= m.len() {
                            ""
                        } else {
                            let from = e + 1;
                            match m[from..].find('\n') {
                                Some(i) => &m[from..from + i + 1],
                                None => &m[from..],
                            }
                        };
                        let gap = if !y.is_empty() && !y.chars().all(is_space) { "\n" } else { "" };
                        add[k as usize].push((e, format!("\n\n{}{}", shown(&here), gap)));
                        any = true;
                    }
                }
                let mut total = 0.0;
                for (_, _, x) in &sec {
                    total += tlen(x)?;
                }
                if total > LONG {
                    for (i, at, tight) in again(&sec, EVERY)? {
                        add[i].push((at, format!("{}{}", shown(&text), if tight { "\n" } else { "\n\n" })));
                        any = true;
                    }
                }
            }
        }
        if own {
            (text, skip) = start(todo.pop_front().unwrap())?;
            opening = true;
        }
    }
    if !any {
        return Ok(None);
    }
    let mut out = vec![];
    for (k, (p, m)) in page_mds.iter().enumerate() {
        if add[k].is_empty() {
            out.push((*p, m.clone()));
            continue;
        }
        let mut z = String::with_capacity(m.len() + 200);
        let mut at = 0;
        for (i, x) in &add[k] {
            if *i > at {
                z.push_str(&m[at..(*i).min(m.len())]);
            }
            z.push_str(x);
            at = *i;
        }
        z.push_str(&m[at.min(m.len())..]);
        out.push((*p, z));
    }
    Ok(Some(out))
}

pub fn put_text(md: &str, page_md: &str, parts: &Parts) -> R<(String, String)> {
    if parts.is_empty() {
        return Ok((md.to_string(), page_md.to_string()));
    }
    let mut chunks: Vec<(i64, String)> = vec![];
    let mut marks: Vec<&str> = vec![];
    let (mut from, mut at) = (0usize, 0usize);
    while at < page_md.len() {
        let end = page_md[at..].find('\n').map(|i| at + i);
        let line = &page_md[at..end.unwrap_or(page_md.len())];
        if let Some(d) = line.strip_prefix("<!-- page ").and_then(|x| x.strip_suffix(" -->")) {
            if !d.is_ascii() {
                return Err(Bail("docmark: page mark".into()));
            }
            if !d.is_empty() && d.bytes().all(|c| c.is_ascii_digit()) {
                chunks.push((chunks.len() as i64, page_md[from..at].to_string()));
                from = end.map_or(page_md.len(), |e| e + 1);
                marks.push(&page_md[at..from]);
            }
        }
        at = end.map_or(page_md.len(), |e| e + 1);
    }
    chunks.push((chunks.len() as i64, page_md[from..].to_string()));
    let put1 = put(&chunks, parts)?.unwrap_or(chunks);
    let mut pm = String::new();
    for (i, (_, t)) in put1.iter().enumerate() {
        pm.push_str(t);
        if let Some(m) = marks.get(i) {
            pm.push_str(m);
        }
    }
    let md = put(&[(1, md.to_string())], parts)?.map(|mut x| x.remove(0).1).unwrap_or_else(|| md.to_string());
    Ok((md, pm))
}

// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use super::tree::*;
use crate::e2e::web::cssbox;
use crate::e2e::web::dom::*;
use crate::util::{rstrip, R};
use std::collections::HashMap;

pub const KEPT: &str = "\u{e00b}";
const HEADS: [&str; 6] = ["h1", "h2", "h3", "h4", "h5", "h6"];
const INLINE: [&str; 11] = ["a", "span", "small", "sup", "sub", "b", "i", "em", "strong", "font", "tt"];
const PAGE: &str = r#"\W*(?:p(?:a?ge?)?|s(?:eite)?|\u7b2c)?\W*(\d{1,4}|[ivxlc]{1,8})\s*(?:\ucabd|\u9801|\u9875)?\W*"#;
const PAGE_ID: &str = r#"(?:^|[^a-z])(?:page|pg|p)[_\-.]?(\d{1,4}|[ivxlc]{1,8})$"#;
const PAGE_CLASS: &str = r#"page[_\-]?(?:num|no(?!t)|nr|break)"#;
const BRACKETED: &str = r#"\s*[\[({]\W*(?:p(?:a?ge?)?)?\W*(\d{1,4}|[ivxlc]{1,8})[\])}]"#;
const CAPTION: usize = 20;
const LINE: usize = 80;
pub const APART: &str = r#"float\s*:\s*right|position\s*:\s*absolute"#;
const BLOCK: [&str; 26] = ["p", "div", "ul", "ol", "dl", "li", "table", "blockquote", "section", "article", "main", "aside", "header", "footer", "nav", "pre", "figure", "hr", "center", "address", "h1", "h2", "h3", "h4", "h5", "h6"];
const VERSE: &str = r#"(?:^|[^a-z])(?:poem|poetry|verse|stanza|strophe|line-?group|lg|song|hymn|lyrics?)(?![a-z])"#;
const ITEM: &str = r#"\s*(?:[\-*+#>|=\u2010-\u2013\u2022-\u2043\u25a0-\u25ff\u2700-\u27bf\u00b7\u30fb\u203a\u00bb\u00a7]|\d{1,3}[.)\uff0e\uff09]|[a-zA-Z]\)|\(\w{1,3}\))"#;
const END: &str = r#"[.!?:\u2026\u3002\uff01\uff1f\uff1a][\"'\u201d\u2019\u300d\u300f)\]]*$"#;

fn ruby(d: &mut Dom, root: Id) -> R<()> {
    for e in tagged(d, root, &["rp"]) {
        d.drop_tree(e);
    }
    for r in tagged(d, root, &["ruby"]) {
        let small = tagged(d, r, &["rt", "rtc"]);
        if !small.is_empty() {
            let rt: String = tagged(d, r, &["rt"]).iter().map(|&x| said(d, x)).collect();
            let n = len(&key(&rt)?);
            if skip(&key(&said(d, r))?, n).is_empty() {
                continue;
            }
        }
        for e in small {
            if d.par(e).is_some() {
                d.drop_tree(e);
            }
        }
    }
    Ok(())
}

fn pagemarks(d: &mut Dom, root: Id, listed: Option<&HashMap<String, String>>) -> R<()> {
    for e in els(d, root) {
        let mut ids: Vec<String> = vec![];
        for k in [d.attr(e, "id"), if tag(d, e) == "a" { d.attr(e, "name") } else { None }].into_iter().flatten() {
            if !k.is_empty() {
                ids.push(k.to_string());
            }
        }
        let text = if !ids.is_empty() || !get(d, e, "class").is_empty() || !types(d, e)?.is_empty() { said(d, e) } else { String::new() };
        if len(&text) > 24 {
            continue;
        }
        let mut numbers: Vec<String> = vec![];
        for k in &ids {
            if let Some(v) = listed.and_then(|l| l.get(k)).filter(|v| !v.is_empty()) {
                numbers.push(casefold(v)?);
            }
            if let Some(g) = search_g(PAGE_ID, 2, k)? {
                numbers.push(casefold(g[1].as_deref().unwrap_or(""))?);
            }
        }
        if let Some(g) = full_g(PAGE, 2, &text)? {
            let brk = types(d, e)?.iter().any(|x| x == "pagebreak");
            let n = casefold(g[1].as_deref().unwrap_or(""))?;
            if brk || INLINE.contains(&tag(d, e)) && get(d, e, "href").is_empty() && (search(PAGE_CLASS, 2, get(d, e, "class"))? || numbers.contains(&n)) {
                if !brk && has_ancestor(d, e, &HEADS) {
                    continue;
                }
                let all: Vec<Id> = d.iter(e).collect();
                for x in all {
                    if d.is_el(x) {
                        d.n[x as usize].text.clear();
                    }
                    if x != e {
                        d.n[x as usize].tail.clear();
                    }
                }
            }
        } else if strip(&text).is_empty() && !numbers.is_empty() {
            if let Some((g, end)) = match_g(BRACKETED, 2, d.tail(e))? {
                if numbers.contains(&casefold(g[1].as_deref().unwrap_or(""))?) {
                    let rest = skip(d.tail(e), end).to_string();
                    d.n[e as usize].tail = rest;
                }
            }
        }
    }
    Ok(())
}

fn basename(p: &str) -> &str {
    p.rsplit('/').next().unwrap_or("")
}
fn is_file(alt: &str, src: &str) -> R<bool> {
    let base = casefold(basename(src.split('?').next().unwrap_or("")))?;
    if base.is_empty() {
        return Ok(false);
    }
    let a = strip(alt).replace('\\', "/");
    let a = casefold(basename(&a))?;
    let stem = base.rfind('.').map_or(base.as_str(), |i| &base[..i]);
    Ok(a == base || a == stem)
}
fn caption(d: &Dom, img: Id) -> R<String> {
    if let Some(up) = d.ancestors(img).find(|&a| tag(d, a) == "figure") {
        return Ok(first(d, up, &["figcaption"]).map(|c| said(d, c)).unwrap_or_default());
    }
    let mut e = img;
    loop {
        if d.next_sib(e).is_some() || !strip(d.tail(e)).is_empty() {
            break;
        }
        let p = match d.par(e) {
            Some(p) => p,
            None => break,
        };
        if !["p", "div", "a", "span", "center"].contains(&tag(d, p)) || !key(&said(d, p))?.is_empty() {
            break;
        }
        e = p;
    }
    if !strip(d.tail(e)).is_empty() {
        return Ok(String::new());
    }
    let mut n = d.next_sib(e);
    while let Some(x) = n {
        if d.is_el(x) && tag(d, x) != "br" {
            break;
        }
        n = d.next_sib(x);
    }
    Ok(n.map(|x| said(d, x)).unwrap_or_default())
}
fn local(t: &str) -> &str {
    t.rsplit(':').next().unwrap_or("")
}
fn pictures(d: &mut Dom, root: Id) -> R<()> {
    const SHAPES: [&str; 11] = ["image", "text", "path", "rect", "circle", "ellipse", "line", "polygon", "polyline", "use", "foreignobject"];
    for s in tagged(d, root, &["svg"]) {
        let inside: Vec<Id> = els(d, s).into_iter().filter(|&x| SHAPES.contains(&local(tag(d, x)))).collect();
        if inside.len() == 1 && local(tag(d, inside[0])) == "image" && d.par(s).is_some() {
            let src = d.n[inside[0] as usize].attrs.iter().find(|a| local(a.0.rsplit('}').next().unwrap_or("")) == "href").map(|a| a.1.clone());
            if let Some(src) = src.filter(|s| !s.is_empty() && !s.starts_with("data:")) {
                let t = first(d, s, &["title"]).unwrap_or(s);
                let alt = norm(&said(d, t));
                let img = new_el(d, "img");
                d.set_attr(img, "src", &src);
                d.set_attr(img, "alt", &alt);
                d.n[img as usize].tail = d.tail(s).to_string();
                replace(d, s, img);
            }
        }
    }
    for img in tagged(d, root, &["img"]) {
        let alt = get(d, img, "alt").to_string();
        let a = key(&alt)?;
        if !a.is_empty() && is_file(&alt, get(d, img, "src"))? {
            d.set_attr(img, "alt", "");
        } else if !a.is_empty() {
            let c = key(&caption(d, img)?)?;
            if c.contains(&a) && len(&c) <= len(&a) + CAPTION {
                d.set_attr(img, "alt", "");
            }
        }
    }
    Ok(())
}

fn pictitles(d: &mut Dom, root: Id, entries: &[(String, String)]) -> R<()> {
    let heads = tagged(d, root, &HEADS);
    for &h in &heads {
        let img = match first(d, h, &["img"]) {
            Some(i) => i,
            None => continue,
        };
        if !key(&said(d, h))?.is_empty() {
            continue;
        }
        let mut around: Vec<String> = vec![];
        let mut xs = vec![h];
        xs.extend(d.iter(h));
        xs.extend(d.ancestors(h).filter(|&a| ["div", "section", "article"].contains(&tag(d, a))));
        for x in xs {
            if d.is_el(x) {
                around.extend([d.attr(x, "id"), d.attr(x, "name")].into_iter().flatten().filter(|k| !k.is_empty()).map(|k| k.to_string()));
            }
        }
        if let Some(prev) = d.prev_sib(h) {
            if d.is_el(prev) && key(&said(d, prev))?.is_empty() {
                around.extend([d.attr(prev, "id"), d.attr(prev, "name")].into_iter().flatten().filter(|k| !k.is_empty()).map(|k| k.to_string()));
            }
        }
        let mut label = entries.iter().find(|(_, at)| around.contains(at) || at.is_empty() && h == heads[0]).map(|x| x.0.clone()).unwrap_or_default();
        if label.is_empty() {
            label = strip(get(d, img, "alt")).to_string();
        }
        if !key(&label)?.is_empty() && !is_file(&label, get(d, img, "src"))? {
            d.n[h as usize].text = label.clone();
            if key(&label)?.contains(&key(get(d, img, "alt"))?) {
                d.set_attr(img, "alt", "");
            }
        }
    }
    Ok(())
}

pub struct Rules {
    pub ruby: bool,
    pub pagemark: bool,
    pub picture: bool,
}
pub fn ready(d: &mut Dom, root: Id, on: &Rules, entries: &[(String, String)], listed: Option<&HashMap<String, String>>) -> R<()> {
    if on.ruby {
        ruby(d, root)?;
    }
    if on.pagemark {
        pagemarks(d, root, listed)?;
    }
    if on.picture {
        pictures(d, root)?;
        pictitles(d, root, entries)?;
    }
    Ok(())
}

pub fn boxes(docs: &mut [(Dom, Id)]) -> R<()> {
    let mut found: Vec<(usize, Id, String)> = vec![];
    let mut seen: HashMap<String, usize> = HashMap::new();
    for (k, (d, root)) in docs.iter().enumerate() {
        if let Some(b) = body(d, *root) {
            for e in d.el_kids(b).filter(|&e| matches!(tag(d, e), "header" | "footer")) {
                let mut words = String::new();
                for c in key(&said(d, e))?.chars() {
                    if !isdigit(c.encode_utf8(&mut [0; 4]))? {
                        words.push(c);
                    }
                }
                *seen.entry(words.clone()).or_insert(0) += 1;
                found.push((k, e, words));
            }
        }
    }
    for (k, e, words) in found {
        let d = &mut docs[k].0;
        if !words.is_empty() && seen[&words] == 1 || first(d, e, &HEADS).is_some() {
            set_tag(d, e, "div");
        }
    }
    Ok(())
}

fn leaf(d: &Dom, e: Id) -> bool {
    !d.desc(e).any(|c| c != e && d.is_el(c) && BLOCK.contains(&tag(d, c)))
}
fn broken(d: &Dom, e: Id) -> Vec<String> {
    let mut out = vec![d.text(e).to_string()];
    for c in d.kids(e) {
        if d.is_el(c) {
            if tag(d, c) == "br" {
                out.push(String::new());
            } else {
                let mut inner = broken(d, c).into_iter();
                if let Some(f) = inner.next() {
                    out.last_mut().unwrap().push_str(&f);
                }
                out.extend(inner);
            }
        }
        out.last_mut().unwrap().push_str(d.tail(c));
    }
    out
}
fn wide(c: char) -> bool {
    crate::e2e::mail::pystr::eaw_wf(c)
}
fn columns(t: &str) -> usize {
    t.chars().map(|c| if wide(c) { 2 } else { 1 }).sum()
}
fn full_lines(rows: &[String]) -> R<Vec<Option<bool>>> {
    let width = rows.iter().map(|r| columns(r)).max().unwrap_or(0);
    let n = rows.len() - 1;
    if !(55..=100).contains(&width) {
        return Ok(vec![None; n]);
    }
    let full: Vec<bool> = rows.windows(2).map(|w| {
        let (a, b) = (&w[0], &w[1]);
        !a.is_empty() && !b.is_empty() && {
            let f = b.chars().next().unwrap();
            let head = if wide(f) { 2 } else { columns(b.split(' ').next().unwrap_or("")) };
            columns(a) + head + 1 > width - 3
        }
    }).collect();
    let mut sure = 0usize;
    for (f, a) in full.iter().zip(rows.iter()) {
        if *f && !search(END, 0, a)? {
            sure += 1;
        }
    }
    let pairs = rows.windows(2).filter(|w| !w[0].is_empty() && !w[1].is_empty()).count();
    Ok(if sure > 0 && sure as f64 >= 0.7 * pairs as f64 { full.into_iter().map(Some).collect() } else { vec![None; n] })
}

pub fn lines(d: &mut Dom, root: Id) -> R<()> {
    for bx in tagged(d, root, &["div", "section", "blockquote"]) {
        if !(search(VERSE, 2, get(d, bx, "class"))? || search(VERSE, 2, &types(d, bx)?.join(" "))?) || has_ancestor(d, bx, &["td", "th", "li"]) {
            continue;
        }
        let mut kids: Vec<Option<Id>> = d.el_kids(bx).map(Some).collect();
        kids.push(None);
        let mut run: Vec<Id> = vec![];
        for c in kids {
            let mut text = String::new();
            if let Some(c) = c {
                if matches!(tag(d, c), "div" | "p") && leaf(d, c) && first(d, c, &["img", "br"]).is_none() {
                    text = norm(&said(d, c));
                }
            }
            if !key(&text)?.is_empty() && len(&text) <= LINE && !matches(ITEM, 0, &text)? {
                run.push(c.unwrap());
                continue;
            }
            for &x in run.iter().skip(1) {
                let h = run[0];
                let last = d.n[h as usize].last;
                if last == NONE {
                    let t = rstrip(d.text(h)).to_string();
                    d.n[h as usize].text = t;
                } else {
                    let t = rstrip(d.tail(last)).to_string();
                    d.n[last as usize].tail = t;
                }
                let t = format!("{}{}", KEPT, d.text(x).trim_start_matches(crate::util::is_space));
                d.n[x as usize].text = t;
                d.n[x as usize].tail.clear();
                d.append_move(h, x);
                drop_tag(d, x);
            }
            if run.len() > 1 {
                set_tag(d, run[0], "p");
            }
            run.clear();
        }
    }
    for e in tagged(d, root, &["p", "div", "blockquote", "center", "address"]) {
        if first(d, e, &["br"]).is_none() || !leaf(d, e) || has_ancestor(d, e, &["td", "th", "li", "dd", "dt", "h1", "h2", "h3", "h4", "h5", "h6"]) {
            continue;
        }
        let rows: Vec<String> = broken(d, e).iter().map(|t| norm(t)).collect();
        let mut item = false;
        for r in &rows {
            if matches(ITEM, 0, r)? {
                item = true;
                break;
            }
        }
        if item || rows.iter().filter(|r| !r.is_empty()).count() < 2 {
            continue;
        }
        let brs = tagged(d, e, &["br"]);
        let full = full_lines(&rows)?;
        for (i, (&br, &f)) in brs.iter().zip(full.iter()).enumerate() {
            let (a, b) = (&rows[i], &rows[i + 1]);
            let f = f == Some(true);
            if !a.is_empty() && !b.is_empty() && (!f || wide(a.chars().next_back().unwrap()) && wide(b.chars().next().unwrap())) {
                let t = format!("{}{}", if f { "" } else { KEPT }, d.tail(br).trim_start_matches(crate::util::is_space));
                d.n[br as usize].tail = t;
                drop_tag(d, br);
            }
        }
    }
    Ok(())
}

pub fn beside(d: &mut Dom, root: Id, css: &str) -> R<()> {
    let mut chains: Vec<cssbox::Chain> = vec![];
    if search(APART, 2, css)? {
        let t = cssbox::strip_comments(css);
        for (names, rule) in cssbox::rules(&t) {
            if !names.contains('@') && crate::e2e::web::rxs::p_search(APART, 2, rule)? {
                for n in names.split(',') {
                    if let Some(c) = cssbox::parse_selector(n)? {
                        chains.push(c);
                    }
                }
            }
        }
    }
    for e in tagged(d, root, &INLINE) {
        let mut apart = search(APART, 2, get(d, e, "style"))?;
        if !apart {
            for c in &chains {
                if cssbox::matches(d, e, c)? {
                    apart = true;
                    break;
                }
            }
        }
        if !apart {
            continue;
        }
        let front = match d.prev_sib(e) {
            None => d.par(e).map(|p| d.text(p).to_string()).unwrap_or_default(),
            Some(p) if !d.tail(p).is_empty() => d.tail(p).to_string(),
            Some(p) if INLINE.contains(&tag(d, p)) => said(d, p),
            Some(_) => String::new(),
        };
        if front.chars().next_back().map_or(false, |c| !crate::util::is_space(c)) && !key(&said(d, e))?.is_empty() {
            let t = format!(" {}", d.text(e));
            d.n[e as usize].text = t;
        }
        if d.tail(e).chars().next().map_or(false, alnum) {
            let t = format!(" {}", d.tail(e));
            d.n[e as usize].tail = t;
        }
    }
    Ok(())
}

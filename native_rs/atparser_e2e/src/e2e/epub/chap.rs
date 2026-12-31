// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use super::tree::*;
use crate::bail;
use crate::e2e::web::dom::*;
use crate::util::{rstrip, R};
use std::collections::{HashMap, HashSet};

const HEADS: [&str; 6] = ["h1", "h2", "h3", "h4", "h5", "h6"];
const LINES: [&str; 12] = ["p", "div", "center", "blockquote", "address", "header", "h1", "h2", "h3", "h4", "h5", "h6"];
const BLOCK: [&str; 26] = ["pre", "li", "dt", "dd", "td", "th", "caption", "figcaption", "summary", "section", "article", "main", "aside", "footer", "body", "p", "div", "center", "blockquote", "address", "header", "h1", "h2", "h3", "h4", "h5"];
const HOLDERS: [&str; 12] = ["li", "dt", "dd", "td", "th", "caption", "figcaption", "figure", "table", "nav", "aside", "ul"];
const LINE: usize = 80;
const ABOVE: usize = 6;
const FEW: usize = 3;
const TOKEN: &str = r#"[\u3040-\u30ff\u3400-\u9fff\uf900-\ufaff]|\d+|[^\W\d_]+"#;
const MARK: &str = r#"\[\^\w+\]"#;
const END: &str = r#"[.!?\u2026\u3002\uff01\uff1f\uff0e][\"'\u201d\u2019\u300d\u300f)\]]*\s*$"#;
const ROMAN: &str = r#"(?=[ivxl])(x[cl]|l?x{0,3})(ix|iv|v?i{0,3})"#;
const PAGE: &str = r#"\W*(?:p(?:a?ge?)?|s(?:eite)?)\W*(?:\d{1,4}|[ivxlc]{1,8})\W*"#;
const WORDS: [&str; 20] = ["one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten", "eleven", "twelve", "thirteen", "fourteen", "fifteen", "sixteen", "seventeen", "eighteen", "nineteen", "twenty"];
const HAN: &str = "\u{3007}\u{4e00}\u{4e8c}\u{4e09}\u{56db}\u{4e94}\u{516d}\u{4e03}\u{516b}\u{4e5d}\u{5341}\u{767e}";

fn holder(t: &str) -> bool {
    HOLDERS.contains(&t) || matches!(t, "ol" | "dl")
}
fn block(t: &str) -> bool {
    BLOCK.contains(&t) || t == "h6"
}
fn heads_level(t: &str) -> Option<i64> {
    HEADS.iter().position(|h| *h == t).map(|i| i as i64 + 1)
}

fn roman(w: &str) -> R<String> {
    // most words hold another letter: no need to run the pattern on them
    if !w.bytes().all(|b| matches!(b, b'i' | b'v' | b'x' | b'l' | b'c')) || !full(ROMAN, 0, w)? {
        return Ok(w.to_string());
    }
    let v = |c: char| match c {
        'i' => 1i64,
        'v' => 5,
        'x' => 10,
        'l' => 50,
        'c' => 100,
        _ => 0,
    };
    let ch: Vec<char> = w.chars().collect();
    let mut s = 0i64;
    for i in 0..ch.len() {
        let a = v(ch[i]);
        let b = ch.get(i + 1).map_or(0, |&c| v(c));
        s += if a < b { -a } else { a };
    }
    Ok(s.to_string())
}
pub fn words(t: &str) -> R<Vec<String>> {
    let marked = if t.contains("[^") { sub(MARK, 0, "", t)? } else { t.to_string() };
    let t = casefold(&nfkc(&marked)?)?;
    let mut out = vec![];
    for w in findall(TOKEN, 0, &t)? {
        out.push(match WORDS.iter().position(|x| *x == w) {
            Some(i) => (i + 1).to_string(),
            None => roman(&w)?,
        });
    }
    Ok(out)
}
fn spoken(t: &str) -> bool {
    has_word(t)
}
fn han(w: &str) -> bool {
    len(w) == 1 && HAN.contains(w)
}
fn bare(ws: &[String]) -> R<bool> {
    let mut names = vec![];
    for w in ws {
        if !isdigit(w)? && !han(w) {
            names.push(w);
        }
    }
    if names.len() >= ws.len() {
        return Ok(false);
    }
    Ok(if names.iter().all(|w| len(w) == 1) { names.len() <= 2 } else { names.len() == 1 && isdigit(ws.last().unwrap())? })
}
fn core_at(ws: &[String]) -> R<usize> {
    let top = 8i64.min(ws.len() as i64 - 1);
    let mut i = top;
    while i > 0 {
        if bare(&ws[..i as usize])? {
            return Ok(i as usize);
        }
        i -= 1;
    }
    Ok(0)
}

pub fn uncount(d: &mut Dom, root: Id) -> R<()> {
    for nav in tagged(d, root, &["nav"]) {
        let lists = tagged(d, nav, &["ol"]);
        for &ol in &lists {
            let lis: Vec<Id> = d.el_kids(ol).filter(|&c| tag(d, c) == "li").collect();
            let mut fronts: Vec<Vec<String>> = vec![];
            for li in lis {
                let e = first(d, li, &["a", "span"]).unwrap_or(li);
                let ws = words(&said(d, e))?;
                let at = core_at(&ws)?;
                fronts.push(if at == 0 { ws } else { ws[..at].to_vec() });
            }
            let mut any = false;
            for w in fronts.windows(2) {
                let shape = |x: &[String]| -> R<Vec<String>> {
                    let mut o = vec![];
                    for w in x {
                        o.push(if isdigit(w)? || han(w) { "#".to_string() } else { w.clone() });
                    }
                    Ok(o)
                };
                if w[0] != w[1] {
                    let a = shape(&w[0])?;
                    if a.iter().any(|x| x == "#") && a == shape(&w[1])? {
                        any = true;
                        break;
                    }
                }
            }
            if any {
                for &each in &lists {
                    set_tag(d, each, "ul");
                }
                break;
            }
        }
    }
    Ok(())
}

fn run_in(a: &[String], b: &[String]) -> bool {
    !a.is_empty() && a.len() <= b.len() && b.windows(a.len()).any(|w| w == a)
}
fn says(ws: &[String], want: &[String], lines: usize) -> R<f64> {
    if ws == want {
        return Ok(9.0);
    }
    if bare(ws)? {
        return Ok(if run_in(ws, want) { 2.0 } else { 0.0 });
    }
    let cw = &ws[core_at(ws)?..];
    let cn = &want[core_at(want)?..];
    if cw == cn {
        return Ok(8.0);
    }
    if run_in(ws, want) && 2 * ws.len() >= cn.len() {
        return Ok(4.0 + ws.len() as f64 / want.len() as f64);
    }
    Ok(if lines == 1 && run_in(want, ws) && 2 * want.len() >= ws.len() { 3.0 } else { 0.0 })
}

struct Page {
    lines: Vec<Id>,
    ids: HashMap<String, Id>,
    count: HashMap<Id, usize>,
}
impl Page {
    fn new(d: &Dom, root: Id) -> Page {
        let mut p = Page { lines: vec![], ids: HashMap::new(), count: HashMap::new() };
        let top = body(d, root).unwrap_or(root);
        for e in els(d, top) {
            p.count.insert(e, p.lines.len());
            for k in [d.attr(e, "id"), if tag(d, e) == "a" { d.attr(e, "name") } else { None }].into_iter().flatten() {
                if !k.is_empty() {
                    p.ids.entry(k.to_string()).or_insert(e);
                }
            }
            if block(tag(d, e)) && !d.desc(e).any(|c| c != e && d.is_el(c) && block(tag(d, c))) && (spoken(&said(d, e)) || first(d, e, &["img"]).is_some()) && !bar(d, e) {
                p.lines.push(e);
            }
        }
        p
    }
    fn place(&self, d: &Dom, anchor: &str) -> Option<usize> {
        if anchor.is_empty() {
            return Some(0);
        }
        let x = *self.ids.get(anchor)?;
        let n = *self.count.get(&x)?;
        let mut blk = Some(x);
        while let Some(b) = blk {
            if block(tag(d, b)) {
                break;
            }
            blk = d.par(b);
        }
        if let Some(b) = blk {
            if n > 0 && self.lines[n - 1] == b && x != b {
                let mut front = 0;
                let mut up = x;
                while up != b {
                    let mut s = d.prev_sib(up);
                    while let Some(k) = s {
                        front += size(d.tail(k));
                        if d.is_el(k) {
                            front += size(&said(d, k));
                        }
                        s = d.prev_sib(k);
                    }
                    up = d.par(up)?;
                    front += size(d.text(up));
                }
                if front == 0 {
                    return Some(n - 1);
                }
                if front < size(&said(d, b)) {
                    return None;
                }
            }
        }
        Some(n)
    }
}

fn opening(d: &Dom, lines: &[Id], want: &[String]) -> R<(&'static str, Vec<Id>)> {
    let mut near: Vec<(Id, String, Vec<String>)> = vec![];
    for &e in lines.iter().take(ABOVE) {
        let text = strip(&said(d, e)).to_string();
        let n = len(&text);
        let ws = if n <= 4 * LINE { words(&text)? } else { vec![] };
        near.push((e, text, ws));
        if n > LINE {
            break;
        }
    }
    let room = LINE.max(2 * want.iter().map(|w| len(w)).sum::<usize>());
    let mut best = 0.0;
    let mut take: Vec<Id> = vec![];
    for i in 0..near.len() {
        for j in i + 1..=near.len().min(i + 4) {
            if near[j - 1].2.is_empty() || len(&near[j - 1].1) > room {
                break;
            }
            let ws: Vec<String> = near[i..j].iter().flat_map(|x| x.2.iter().cloned()).collect();
            let good = says(&ws, want, j - i)?;
            if good > best {
                best = good;
                take = near[i..j].iter().map(|x| x.0).collect();
            }
        }
    }
    if !take.is_empty() {
        return Ok(("says", take));
    }
    for (e, text, _) in &near {
        let e = *e;
        if heads_level(tag(d, e)).is_some() {
            return Ok(("other", vec![e]));
        }
        if text.is_empty() {
            for i in tagged(d, e, &["img"]) {
                if says(&words(get(d, i, "alt"))?, want, 1)? > 0.0 {
                    return Ok(("picture", vec![e]));
                }
            }
        } else if len(text) > LINE || search(END, 0, text)? {
            let head: String = text.chars().take(4 * LINE).collect();
            let ws = words(&head)?;
            return Ok((if ws.len() >= want.len() && &ws[..want.len()] == want { "starts" } else { "bare" }, vec![e]));
        } else {
            return Ok(("other", vec![e]));
        }
    }
    Ok(match near.first() {
        Some(x) => ("image", vec![x.0]),
        None => ("empty", vec![]),
    })
}

fn bar(d: &Dom, e: Id) -> bool {
    if !(tag(d, e) == "li" || has_ancestor(d, e, &["li"])) {
        return false;
    }
    let text = said(d, e);
    spoken(&text) && tagged(d, e, &["a"]).iter().filter(|&&a| !get(d, a, "href").is_empty()).map(|&a| size(&said(d, a))).sum::<usize>() == size(&text)
}
type Look = (String, String);
fn look(d: &Dom, e: Id) -> Look {
    let mut c: Vec<&str> = words_ws(get(d, e, "class")).collect();
    c.sort_unstable();
    (tag(d, e).to_string(), c.join(" "))
}
fn short(d: &Dom, e: Id) -> R<bool> {
    let text = strip(&said(d, e)).to_string();
    Ok(spoken(&text) && len(&text) <= LINE && !search(END, 0, &text)?)
}

fn flat_words(d: &Dom, lines: &[Id]) -> R<Vec<String>> {
    let mut ws = vec![];
    for &e in lines {
        ws.extend(words(&said(d, e))?);
    }
    Ok(ws)
}
fn heading(d: &mut Dom, lines: &[Id], level: i64, label: &str, want: &[String], twice: bool) -> R<()> {
    let head = lines[0];
    let more = &lines[1..];
    let ws = flat_words(d, lines)?;
    let plain = !lines.iter().any(|&e| els(d, e).iter().any(|&x| matches!(tag(d, x), "img" | "sup") || tag(d, x) == "a" && !get(d, x, "href").is_empty()));
    if plain && (!more.is_empty() && ws == want || (bare(&ws)? || twice) && ws.len() < want.len()) {
        for x in d.kids(head).collect::<Vec<_>>() {
            d.unlink(x);
        }
        d.n[head as usize].text = label.to_string();
    } else {
        for &e in more {
            if e == head || d.ancestors(head).any(|a| a == e) {
                bail!("epub: heading lines nest");
            }
            let last = d.n[head as usize].last;
            let add = d.text(e).trim_start_matches(crate::util::is_space).to_string();
            if last == NONE {
                let t = format!("{} {}", rstrip(d.text(head)), add);
                d.n[head as usize].text = t;
            } else {
                let t = format!("{} {}", rstrip(d.tail(last)), add);
                d.n[last as usize].tail = t;
            }
            for k in d.kids(e).collect::<Vec<_>>() {
                d.append_move(head, k);
            }
        }
    }
    set_tag(d, head, &format!("h{}", level));
    for &e in more {
        d.drop_tree(e);
    }
    Ok(())
}
fn above(d: &mut Dom, line: Id, level: i64, label: &str) -> R<()> {
    let h = new_el(d, &format!("h{}", level));
    d.n[h as usize].text = label.to_string();
    if LINES.contains(&tag(d, line)) || tag(d, line) == "pre" {
        if d.par(line).is_none() {
            bail!("epub: opening line left the page");
        }
        insert_before(d, line, h);
    } else {
        let t = std::mem::take(&mut d.n[line as usize].text);
        d.n[h as usize].tail = t;
        prepend(d, line, h);
    }
    Ok(())
}

pub struct NavEntry<'a> {
    pub doc: usize,
    pub name: &'a str,
    pub anchor: &'a str,
    pub label: &'a str,
    pub depth: i64,
}
struct Found {
    kind: &'static str,
    lines: Vec<Id>,
    label: String,
    want: Vec<String>,
    depth: i64,
    doc: usize,
    name: String,
    heads: Vec<i64>,
    first: Vec<Id>,
}
pub fn openings(docs: &mut [(Dom, Id)], entries: &[NavEntry], titles: &[String]) -> R<()> {
    let mut pages: Vec<(usize, Page)> = vec![];
    let mut todo = vec![];
    let mut tw = vec![];
    for t in titles {
        tw.push(words(t)?);
    }
    for e in entries {
        let want = words(e.label)?;
        if want.is_empty() {
            continue;
        }
        let k = match pages.iter().position(|p| p.0 == e.doc) {
            Some(k) => k,
            None => {
                let (d, root) = &docs[e.doc];
                pages.push((e.doc, Page::new(d, *root)));
                pages.len() - 1
            }
        };
        if let Some(at) = pages[k].1.place(&docs[e.doc].0, e.anchor) {
            todo.push((k, at, e, want));
        }
    }
    let mut starts: HashMap<usize, Vec<usize>> = HashMap::new();
    for (k, at, ..) in &todo {
        starts.entry(*k).or_default().push(*at);
    }
    let mut found: Vec<Found> = vec![];
    let mut seen: HashMap<&'static str, usize> = HashMap::new();
    let mut levels: Vec<(i64, Vec<(i64, usize)>)> = vec![];
    let mut looks: HashMap<Look, usize> = HashMap::new();
    let mut tops: HashSet<(usize, Id)> = HashSet::new();
    for (k, at, e, want) in todo {
        let doc = pages[k].0;
        let d = &docs[doc].0;
        let ls = &pages[k].1.lines;
        let end = starts[&k].iter().copied().filter(|&s| s > at).min().unwrap_or(ls.len()).min(ls.len());
        let first_lines: Vec<Id> = ls[at.min(end)..end].iter().copied().take(ABOVE).collect();
        tops.extend(first_lines.iter().map(|&x| (doc, x)));
        let (mut kind, lines) = opening(d, &first_lines, &want)?;
        let heads: Vec<i64> = lines.iter().filter_map(|&x| heads_level(tag(d, x))).collect();
        if kind == "says" && !heads.is_empty() {
            let lv = match levels.iter().position(|x| x.0 == e.depth) {
                Some(i) => i,
                None => {
                    levels.push((e.depth, vec![]));
                    levels.len() - 1
                }
            };
            match levels[lv].1.iter_mut().find(|x| x.0 == heads[0]) {
                Some(x) => x.1 += 1,
                None => levels[lv].1.push((heads[0], 1)),
            }
            if heads.len() > 1 || lines.len() == 1 || flat_words(d, &lines)? != want {
                kind = "head";
            }
        } else if kind != "empty" && (holder(tag(d, lines[0])) || d.ancestors(lines[0]).any(|a| holder(tag(d, a)))) || kind == "says" && lines.iter().any(|&x| !LINES.contains(&tag(d, x))) {
            kind = "held";
        } else if kind == "says" && lines.len() == 1 {
            *looks.entry(look(d, lines[0])).or_insert(0) += 1;
        }
        *seen.entry(kind).or_insert(0) += 1;
        found.push(Found { kind, lines, label: e.label.to_string(), want, depth: e.depth, doc, name: e.name.to_string(), heads, first: first_lines });
    }
    let mut usual: HashSet<Look> = HashSet::new();
    if !looks.is_empty() {
        let mut every: HashMap<Look, usize> = HashMap::new();
        for (doc, p) in &pages {
            for &e in &p.lines {
                *every.entry(look(&docs[*doc].0, e)).or_insert(0) += 1;
            }
        }
        let mut over: HashMap<Look, usize> = HashMap::new();
        for &(doc, e) in &tops {
            if short(&docs[doc].0, e)? {
                *over.entry(look(&docs[doc].0, e)).or_insert(0) += 1;
            }
        }
        for (k, &n) in &looks {
            if !every.is_empty() && !k.1.is_empty() && n >= FEW && 5 * over.get(k).copied().unwrap_or(0) >= 4 * every.get(k).copied().unwrap_or(0) {
                usual.insert(k.clone());
            }
        }
    }
    let count = |k: &str| seen.get(k).copied().unwrap_or(0) as i64;
    let total: i64 = seen.values().sum::<usize>() as i64;
    let is_bare = count("bare") >= FEW as i64 && 2 * count("bare") > total - count("empty") - count("image");
    let known: Vec<(i64, i64)> = levels.iter().map(|(d, c)| {
        let mut best = c[0];
        for &x in c {
            if x.1 > best.1 {
                best = x;
            }
        }
        (*d, best.0)
    }).collect();
    let mut done: HashSet<(usize, Id)> = HashSet::new();
    let mut printed: HashMap<String, usize> = HashMap::new();
    for f in &found {
        if f.kind == "says" && f.lines.len() == 1 {
            *printed.entry(words(&said(&docs[f.doc].0, f.lines[0]))?.join(" ")).or_insert(0) += 1;
        }
    }
    for f in &found {
        let d = &mut docs[f.doc].0;
        let mut kind = f.kind;
        let mut lines = f.lines.clone();
        if kind == "other" || kind == "says" && lines.len() == 1 && bare(&words(&said(d, lines[0]))?)? {
            let mut title = None;
            for &e in &f.first {
                if heads_level(tag(d, e)).is_some() || usual.contains(&look(d, e)) && short(d, e)? {
                    title = Some(e);
                    break;
                }
            }
            if let Some(t) = title {
                if heads_level(tag(d, t)).is_none() {
                    kind = "says";
                    lines = vec![t];
                }
            }
        }
        let near = known.iter().map(|x| x.0).min_by_key(|&d| ((d - f.depth).abs(), d)).unwrap_or(f.depth);
        let level = match f.heads.first() {
            Some(&h) => h,
            None => (known.iter().find(|x| x.0 == near).map_or(near, |x| x.1) + f.depth - near).min(6).max(1),
        };
        if kind == "says" && !lines.iter().any(|&x| done.contains(&(f.doc, x))) {
            let twice = lines.len() == 1 && printed.get(&words(&said(d, lines[0]))?.join(" ")).copied().unwrap_or(0) > 1;
            heading(d, &lines, level, &f.label, &f.want, twice)?;
            done.extend(lines.iter().map(|&x| (f.doc, x)));
        } else {
            let take = if tw.contains(&f.want) { kind == "image" } else { kind == "picture" || kind == "bare" && is_bare };
            if take && !full(PAGE, 2, &f.label)? {
                let base = f.name.rsplit('/').next().unwrap_or("");
                let stem = base.rfind('.').map_or(base, |i| &base[..i]);
                if casefold(strip(&f.label))? != casefold(stem)? {
                    above(d, lines[0], level, &f.label)?;
                    if kind == "picture" {
                        for i in tagged(d, lines[0], &["img"]) {
                            if run_in(&words(get(d, i, "alt"))?, &f.want) {
                                d.set_attr(i, "alt", "");
                            }
                        }
                    }
                }
            }
        }
    }
    Ok(())
}

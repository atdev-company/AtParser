// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use super::pkg::Package;
use super::tree::*;
use crate::bail;
use crate::e2e::web::dom::*;
use crate::util::{is_space, rstrip, R};
use std::collections::{HashMap, HashSet};

const REAR: [&str; 4] = ["endnote", "endnotes", "rearnote", "rearnotes"];
const REF: [&str; 2] = ["noteref", "annoref"];
const BODY: [&str; 4] = ["footnote", "endnote", "rearnote", "annotation"];
const LISTS: [&str; 3] = ["footnotes", "endnotes", "rearnotes"];
const BODY_LISTS: [&str; 7] = ["footnote", "endnote", "rearnote", "annotation", "footnotes", "endnotes", "rearnotes"];
const LONG: usize = 20000;
const HEADS: [&str; 6] = ["h1", "h2", "h3", "h4", "h5", "h6"];
const HEAVY: [&str; 7] = ["table", "ul", "ol", "dl", "pre", "figure", "img"];
const MARK: &str = r#"[\[({<]*\s*(?:(?:\u6ce8|\u8a3b|\uc8fc|\u8a33\u6ce8|(?:foot|end)?note|fn)?[\s.]*)(\d{1,4}[a-z]?|(?=[ivxl])(?:xl|l?x{0,3})(?:ix|iv|v?i{0,3})|[a-z]|[\*†‡§¶\#※✱⁎]{1,5}\s?\d{0,3})\s*[\])}>]*[.:]?"#;
const OPEN: &str = r#"[\s\[({<\uff08\uff3b\u3014\u3010]*(?:\u6ce8|\u8a3b|\uc8fc|\u8a33\u6ce8|(?:foot|end)?note|fn)?[\s.]*"#;
const CLOSE: &str = r#"[\s\])}>\uff09\uff3d\u3015\u3011.:\uff1a\uff0e\u3001,]*"#;
const REST: &str = r#"\s*(?:\(\s*,*\s*\)|\[\s*,*\s*\]|[\s,.:])*"#;
const NAMED: &str = r#"note|(?:^|[\s_\-])fn|ftn"#;
const SIGNS: &str = "*\u{2020}\u{2021}\u{a7}\u{b6}#\u{203b}\u{2731}\u{204e}";

fn block_tag(t: &str) -> bool {
    matches!(t, "p" | "li" | "div" | "aside" | "dd" | "dt" | "td" | "th" | "tr" | "tbody" | "table" | "blockquote" | "section" | "article" | "main" | "body" | "ul" | "ol" | "dl" | "pre" | "figure" | "figcaption" | "caption" | "header" | "footer" | "nav" | "center" | "hr" | "h1" | "h2" | "h3" | "h4" | "h5" | "h6")
}
fn large(t: &str) -> bool {
    matches!(t, "html" | "body" | "section" | "article" | "main" | "ul" | "ol" | "dl" | "nav" | "header")
}
fn heavy(t: &str) -> bool {
    HEAVY.contains(&t) || t == "svg"
}
fn canon(t: &str) -> R<Option<String>> {
    let t = nfkc(t)?;
    Ok(match full_g(MARK, 2, strip(&t))? {
        Some(g) => {
            let k = casefold(g[1].as_deref().unwrap_or(""))?.replace(' ', "");
            let s = k.trim_start_matches(|c| SIGNS.contains(c));
            Some(if s.is_empty() { k.clone() } else { s.to_string() })
        }
        None => None,
    })
}
fn block(d: &Dom, mut e: Id) -> Id {
    while !block_tag(tag(d, e)) {
        match d.par(e) {
            Some(p) => e = p,
            None => break,
        }
    }
    e
}
fn before(d: &Dom, mut x: Id, top: Id) -> R<String> {
    let mut out: Vec<String> = vec![];
    while x != top {
        let mut s = d.prev_sib(x);
        while let Some(k) = s {
            out.push(d.tail(k).to_string());
            if d.is_el(k) {
                out.push(said(d, k));
            }
            s = d.prev_sib(k);
        }
        x = match d.par(x) {
            Some(p) => p,
            None => bail!("epub: note outside its block"),
        };
        out.push(d.text(x).to_string());
    }
    out.reverse();
    Ok(out.concat())
}
fn tys(d: &Dom, e: Id, set: &[&str]) -> R<bool> {
    Ok(has_type(&types(d, e)?, set))
}
fn start(d: &Dom, x: Id, mark: &Option<String>) -> R<Option<Id>> {
    let mut b = Some(block(d, x));
    if let Some(bb) = b.filter(|&bb| bb != x) {
        let front = before(d, x, bb)?;
        if has_word(&front) && canon(front.trim_matches(|c| matches!(c, ' ' | '(' | '[' | '\n')))? != *mark {
            b = if !has_word(skip(&said(d, bb), len(&front))) { next_el(d, bb) } else { None };
        } else if !has_word(&format!("{}{}", said(d, x), d.tail(x))) && d.el_kids(bb).any(|c| block_tag(tag(d, c))) {
            b = next_el(d, x);
        }
    }
    for _ in 0..3 {
        match b {
            Some(k) if !has_word(&said(d, k)) => b = next_el(d, k),
            _ => break,
        }
    }
    let b = match b {
        Some(k) if block_tag(tag(d, k)) && !HEADS.contains(&tag(d, k)) => k,
        _ => return Ok(None),
    };
    Ok(Some(if matches!(tag(d, b), "td" | "th" | "tbody") { d.ancestors(b).find(|&a| tag(d, a) == "tr").unwrap_or(b) } else { b }))
}
fn whole(d: &Dom, k: usize, mut b: Id, load: &HashMap<(usize, Id), usize>) -> R<Option<Id>> {
    let ld = |e: Id| load.get(&(k, e)).copied().unwrap_or(0);
    let ups: Vec<Id> = d.ancestors(b).collect();
    for up in ups {
        let t = tag(d, up);
        if large(t) || tag(d, b) == "li" || ld(up) > 1 || has_word(&before(d, b, up)?) {
            break;
        }
        if matches!(t, "li" | "aside" | "dd") || tys(d, up, &BODY)? || matches!(t, "div" | "blockquote") && search(r#"note(?!s)"#, 2, get(d, up, "class"))? {
            b = up;
        } else if t != "div" {
            break;
        }
    }
    if tag(d, b) != "tr" {
        return Ok(Some(b));
    }
    let table = d.ancestors(b).find(|&a| tag(d, a) == "table");
    Ok(match table {
        Some(t) if tagged(d, t, &["tr"]).iter().all(|&r| !has_word(&said(d, r)) || ld(r) > 0) => Some(b),
        _ => None,
    })
}
fn parts(d: &Dom, note: Id) -> Vec<Id> {
    let mut out = vec![note];
    while tag(d, note) == "dt" {
        match next_el(d, *out.last().unwrap()) {
            Some(n) if tag(d, n) == "dd" => out.push(n),
            _ => break,
        }
    }
    out
}
fn int_attr(d: &Dom, e: Id, k: &str, or: i64) -> R<i64> {
    let v = get(d, e, k);
    if v.is_empty() || !isdigit(v)? {
        return Ok(or);
    }
    match crate::util::py_int(v)? {
        Some(x) => Ok(x),
        None => bail!("epub: list number"),
    }
}
fn number(d: &Dom, li: Id) -> R<Option<String>> {
    let ol = match d.par(li) {
        Some(p) if tag(d, li) == "li" && tag(d, p) == "ol" => p,
        _ => return Ok(None),
    };
    let mut n = int_attr(d, ol, "start", 1)?;
    for c in d.el_kids(ol).filter(|&c| tag(d, c) == "li") {
        n = int_attr(d, c, "value", n)?;
        if c == li {
            return Ok(Some(n.to_string()));
        }
        n += 1;
    }
    Ok(None)
}
fn lead(raw: &str, mark: &Option<String>) -> R<(usize, usize)> {
    let i = match match_g(OPEN, 2, raw)? {
        Some((_, e)) => e,
        None => bail!("epub: note opening"),
    };
    if let Some(m) = mark.as_ref().filter(|m| !m.is_empty()) {
        let ch: Vec<char> = raw.chars().collect();
        for k in 1..9 {
            let part: String = ch.iter().skip(i).take(k).collect();
            if canon(&part)?.as_ref() == Some(m) && !ch.get(i + k).map_or(false, |&c| alnum(c)) {
                let at = (i + k).min(ch.len());
                let tail: String = ch[at..].iter().collect();
                let e = match match_g(CLOSE, 0, &tail)? {
                    Some((_, e)) => e,
                    None => 0,
                };
                return Ok((i, at + e));
            }
        }
    }
    Ok((0, 0))
}
fn named(d: &Dom, e: Id, more: &str) -> R<bool> {
    let mut s = format!("{} {}", get(d, e, "class"), get(d, e, "id"));
    if !more.is_empty() {
        s.push(' ');
        s.push_str(more);
    }
    search(NAMED, 2, &s)
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
struct El(usize, Id);
struct Pages<'a> {
    names: &'a [String],
    ids: Vec<HashMap<String, Id>>,
    book: &'a Package,
}
impl<'a> Pages<'a> {
    fn target(&self, docs: &[(Dom, Id)], a: El, at: usize) -> R<(Option<String>, String, Option<El>)> {
        let (name, anchor) = self.book.place(get(&docs[a.0].0, a.1, "href"), &self.names[at])?;
        let x = name.as_ref().and_then(|n| self.names.iter().position(|x| x == n)).and_then(|k| self.ids[k].get(&anchor).map(|&e| El(k, e)));
        Ok((name, anchor, x))
    }
    fn back(&self, docs: &[(Dom, Id)], a: El, at: usize, r: El, home: usize) -> R<i32> {
        if !get(&docs[a.0].0, a.1, "href").contains('#') {
            return Ok(0);
        }
        let x = match self.target(docs, a, at)?.2 {
            Some(x) if x.0 == home => x,
            _ => return Ok(0),
        };
        let d = &docs[r.0].0;
        let line = block(d, r.1);
        Ok(if !block_tag(tag(d, x.1)) && (block(d, x.1) == line || d.iter(x.1).any(|e| e == r.1 && tag(d, e) == "a")) {
            2
        } else if x.1 == line || d.ancestors(line).any(|u| u == x.1) && !large(tag(d, x.1)) {
            1
        } else {
            0
        })
    }
}
struct Mark {
    a: El,
    at: usize,
    mark: Option<String>,
    note: El,
    name: usize,
    anchor: String,
}
fn sure(pages: &Pages, docs: &[(Dom, Id)], m: &Mark) -> R<bool> {
    let d = &docs[m.note.0].0;
    let note = m.note.1;
    let own_body = tys(d, note, &BODY)?;
    let a_d = &docs[m.a.0].0;
    let a = m.a.1;
    let mut typed = tys(a_d, a, &REF)? || own_body;
    if !typed {
        for u in d.ancestors(note) {
            if tys(d, u, &BODY_LISTS)? {
                typed = true;
                break;
            }
        }
    }
    if typed {
        return Ok(!large(tag(d, note)) || own_body);
    }
    let ps = parts(d, note);
    let text = ps.iter().map(|&p| said(d, p)).collect::<Vec<_>>().join(" ");
    let ml = m.mark.as_ref().map_or(0, |x| len(x));
    if large(tag(d, note)) || first(d, note, &HEADS).is_some() || len(&text) > LONG || size(&text) < ml + 2 {
        return Ok(false);
    }
    let shown = nfkc(&said(a_d, a))?;
    let shown = strip(&shown);
    let mut raised = first(a_d, a, &["sup"]).is_some() || has_ancestor(a_d, a, &["sup"]);
    if !raised {
        raised = shown.starts_with('[')
            || rstrip(&before(a_d, a, block(a_d, a))?).ends_with('[') && a_d.tail(a).trim_start_matches(is_space).starts_with(']')
            || m.mark.as_ref().map_or(false, |x| x.is_empty() || !x.chars().all(alnum));
    }
    let mut way = 0;
    for &p in &ps {
        for k in tagged(d, p, &["a"]) {
            way = way.max(pages.back(docs, El(m.note.0, k), m.name, m.a, m.at)?);
        }
    }
    let alpha = m.mark.as_ref().map_or(false, |x| !x.is_empty() && x.chars().all(crate::xtab::isalpha));
    if m.mark.is_none() || alpha && !raised {
        way = if way == 2 && m.mark.is_some() { way } else { 0 };
    }
    let same = m.mark.is_some() && (lead(&text, &m.mark)?.1 > 0 || number(d, note)? == m.mark);
    Ok(way + raised as i32 + same as i32 + named(a_d, a, "")? as i32 + named(d, note, &m.anchor)? as i32 >= 2)
}

fn texts(d: &Dom, e: Id, out: &mut Vec<(Id, bool)>) {
    out.push((e, false));
    for c in d.kids(e) {
        if d.is_el(c) {
            texts(d, c, out);
        }
        out.push((c, true));
    }
}
fn cut(d: &mut Dom, e: Id, mut n: usize) {
    if n == 0 {
        return;
    }
    let mut v = vec![];
    texts(d, e, &mut v);
    for (x, tail) in v {
        let s = if tail { &mut d.n[x as usize].tail } else { &mut d.n[x as usize].text };
        let l = len(s);
        let rest = skip(s, n).to_string();
        *s = rest;
        n -= n.min(l);
        if n == 0 {
            return;
        }
    }
}
fn around(d: &Dom, e: Id) -> R<(String, String)> {
    let up = match d.par(e) {
        Some(p) => p,
        None => bail!("epub: note mark without parent"),
    };
    let head = match d.prev_sib(e) {
        Some(p) => d.tail(p).to_string(),
        None => d.text(up).to_string(),
    };
    Ok((head, d.tail(e).to_string()))
}
fn write_around(d: &mut Dom, e: Id, head: String, tail: String) {
    d.n[e as usize].tail = tail;
    match d.prev_sib(e) {
        Some(p) => d.n[p as usize].tail = head,
        None => {
            let up = d.n[e as usize].par;
            d.n[up as usize].text = head;
        }
    }
}
fn pair(c: char) -> Option<char> {
    Some(match c {
        '[' => ']',
        '(' => ')',
        '\u{ff08}' => '\u{ff09}',
        '\u{ff3b}' => '\u{ff3d}',
        '\u{3014}' => '\u{3015}',
        _ => return None,
    })
}
fn put(d: &mut Dom, e: Id, text: &str) -> R<()> {
    let mut alone = e;
    loop {
        let p = match d.par(alone) {
            Some(p) => p,
            None => bail!("epub: note mark without parent"),
        };
        if matches!(tag(d, p), "sup" | "span" | "small" | "b" | "strong" | "i" | "em") && strip(&said(d, p)) == strip(&said(d, alone)) && d.n_kids(p) == 1 {
            alone = p;
        } else {
            break;
        }
    }
    let (head, tail) = around(d, alone)?;
    if let Some(close) = rstrip(&head).chars().next_back().and_then(pair) {
        let t = tail.trim_start_matches(is_space);
        if t.starts_with(close) {
            let h = rstrip(&head);
            let h = h[..h.len() - h.chars().next_back().map_or(0, |c| c.len_utf8())].to_string();
            write_around(d, alone, h, skip(t, 1).to_string());
        }
    }
    let (head, tail) = around(d, e)?;
    write_around(d, e, format!("{}{}{}", head, text, tail), String::new());
    d.unlink(e);
    Ok(())
}
fn no_mark(d: &Dom, note: Id, mark: &Option<String>) -> R<usize> {
    let raw = said(d, note);
    let (begin, end) = lead(&raw, mark)?;
    let head: String = raw.chars().take(begin).collect();
    if end > 0 && number(d, note)?.is_some() && strip(&head).is_empty() {
        let mut n = begin as i64;
        let mut v = vec![];
        texts(d, note, &mut v);
        for (x, tail) in v {
            n -= len(if tail { d.tail(x) } else { d.text(x) }) as i64;
            if n < 0 {
                return Ok(if !tail && !block_tag(tag(d, x)) { end } else { 0 });
            }
        }
    }
    Ok(end)
}
struct Ref {
    a: El,
    at: usize,
    mark: Option<String>,
}
fn write_note(pages: &Pages, docs: &mut [(Dom, Id)], note: El, name: usize, refs: &[Ref], label: &str) -> R<()> {
    let (k, e) = (note.0, note.1);
    let mark = refs[0].mark.clone();
    {
        let d = &mut docs[k].0;
        for more in parts(d, e).into_iter().skip(1) {
            d.append_move(e, more);
        }
        if let Some(prev) = d.prev_sib(e) {
            if tag(d, e) == "dd" && tag(d, prev) == "dt" && mark.as_ref().map_or(false, |m| !m.is_empty()) && canon(&said(d, prev))? == mark {
                d.unlink(prev);
            }
        }
    }
    let mut n = no_mark(&docs[k].0, e, &mark)?;
    cut(&mut docs[k].0, e, n);
    let total = size(&said(&docs[k].0, e));
    for a in tagged(&docs[k].0, e, &["a"]) {
        let mut hit = tys(&docs[k].0, a, &["backlink", "referrer"])?;
        if !hit {
            for r in refs {
                if pages.back(docs, El(k, a), name, r.a, r.at)? > 0 {
                    hit = true;
                    break;
                }
            }
        }
        if !hit {
            continue;
        }
        let d = &mut docs[k].0;
        let text = said(d, a);
        let front = before(d, a, e)?;
        let letters = size(&text);
        if letters == 0 || letters <= 20 && 2 * letters < total && (!has_word(&front) || !has_word(skip(&said(d, e), len(&front) + len(&text)))) {
            if n == 0 && !has_word(&front) {
                n = 1;
            }
            put(d, a, "")?;
        } else {
            drop_tag(d, a);
        }
    }
    let d = &mut docs[k].0;
    if n > 0 {
        let t = said(d, e);
        let m = match match_g(REST, 0, &t)? {
            Some((_, m)) => m,
            None => 0,
        };
        cut(d, e, m);
    }
    let mut rest: Option<Id> = None;
    for c in d.kids(e).collect::<Vec<_>>() {
        if rest.is_none() && d.is_el(c) && (heavy(tag(d, c)) || d.iter(c).any(|x| d.is_el(x) && heavy(tag(d, x)))) && has_word(&before(d, c, e)?) {
            rest = Some(new_el(d, "div"));
        }
        if let Some(r) = rest {
            d.append_move(r, c);
        }
    }
    for c in els(d, e) {
        if c != e && block_tag(tag(d, c)) {
            let t = format!(" {}", d.tail(c));
            d.n[c as usize].tail = t;
        }
    }
    d.n[e as usize].attrs.clear();
    set_tag(d, e, "aside");
    d.set_attr(e, "epub:type", "footnote");
    d.set_attr(e, "data-note", label);
    if let Some(r) = rest {
        let t = std::mem::take(&mut d.n[e as usize].tail);
        d.n[r as usize].tail = t;
        if d.par(e).is_none() {
            bail!("epub: note is the page");
        }
        add_next(d, e, r);
        d.set_attr(r, "data-note-rest", label);
    }
    Ok(())
}
fn is_note(d: &Dom, e: Id) -> bool {
    tag(d, e) == "aside" && d.attr(e, "data-note").is_some()
}
fn open_up(docs: &mut [(Dom, Id)], notes: &[El], typed: &[El]) -> R<()> {
    let mut boxes: Vec<El> = vec![];
    let mut seen: HashSet<El> = HashSet::new();
    for n in notes {
        let d = &docs[n.0].0;
        for up in d.ancestors(n.1) {
            if matches!(tag(d, up), "body" | "html") || seen.contains(&El(n.0, up)) {
                break;
            }
            seen.insert(El(n.0, up));
            boxes.push(El(n.0, up));
        }
    }
    for &El(k, up) in &boxes {
        let d = &mut docs[k].0;
        if matches!(tag(d, up), "ol" | "ul" | "dl") {
            let ol = tag(d, up) == "ol";
            for c in d.el_kids(up).filter(|&c| matches!(tag(d, c), "li" | "dt" | "dd")).collect::<Vec<_>>() {
                let v = get(d, c, "value");
                let t = format!("{}{}", if ol && !v.is_empty() { format!("{}. ", v) } else { String::new() }, d.text(c).trim_start_matches(is_space));
                d.n[c as usize].text = t;
                set_tag(d, c, "div");
            }
        }
        if matches!(tag(d, up), "ol" | "ul" | "dl" | "table" | "tbody" | "aside" | "footer") {
            set_tag(d, up, "div");
        }
        if d.el_kids(up).all(|c| is_note(d, c)) {
            pop_attr(d, up, "class");
            pop_attr(d, up, "style");
        }
    }
    for &El(k, e) in boxes.iter().chain(typed.iter()) {
        let d = &mut docs[k].0;
        for a in ["epub:type", "{http://www.idpf.org/2007/ops}type", "role", "hidden"] {
            pop_attr(d, e, a);
        }
        if search(r#"display\s*:\s*none"#, 2, get(d, e, "style"))? {
            pop_attr(d, e, "style");
        }
        if matches!(tag(d, e), "aside" | "footer") {
            set_tag(d, e, "div");
        }
    }
    Ok(())
}
fn level_of(t: &str) -> Option<i64> {
    HEADS.iter().position(|h| *h == t).map(|i| i as i64 + 1)
}
fn heading(docs: &mut [(Dom, Id)], notes: &[(El, usize)]) -> R<()> {
    let mut levels: Vec<(i64, usize)> = vec![];
    for (d, r) in docs.iter() {
        if let Some(h) = first(d, *r, &HEADS) {
            let l = level_of(tag(d, h)).unwrap_or(1);
            match levels.iter_mut().find(|x| x.0 == l) {
                Some(x) => x.1 += 1,
                None => levels.push((l, 1)),
            }
        }
    }
    if levels.is_empty() {
        return Ok(());
    }
    let mut boxes: Vec<(El, usize)> = vec![];
    let mut at: HashMap<El, usize> = HashMap::new();
    for &(n, name) in notes {
        let d = &docs[n.0].0;
        for up in d.ancestors(n.1) {
            if tag(d, up) == "html" {
                continue;
            }
            match at.get(&El(n.0, up)) {
                Some(&i) => boxes[i].1 = name,
                None => {
                    at.insert(El(n.0, up), boxes.len());
                    boxes.push((El(n.0, up), name));
                }
            }
        }
    }
    let mut common = levels[0];
    for &x in &levels {
        if x.1 > common.1 {
            common = x;
        }
    }
    for (El(k, bx), name) in boxes {
        let d = &docs[k].0;
        let kids: Vec<Id> = d.el_kids(bx).filter(|&c| has_word(&said(d, c))).collect();
        if kids.len() < 2 || !matches!(tag(d, kids[0]), "p" | "div") || !kids[1..].iter().all(|&c| is_note(d, c)) {
            continue;
        }
        let mut loose = d.text(bx).to_string();
        for c in d.kids(bx) {
            loose.push_str(d.tail(c));
        }
        if has_word(&loose) {
            continue;
        }
        let text = said(d, kids[0]);
        let line = strip(&text);
        if len(line) <= 40 && !line.contains("[^") && first(d, kids[0], &["h1", "h2", "h3", "h4", "h5", "h6", "aside", "img", "table", "li"]).is_none() {
            let above = first(&docs[name].0, docs[name].1, &HEADS).and_then(|h| level_of(tag(&docs[name].0, h)));
            let l = match above {
                Some(a) => (a + 1).min(6),
                None => common.0,
            };
            set_tag(&mut docs[k].0, kids[0], &format!("h{}", l));
        }
    }
    Ok(())
}
fn unit_of(d: &Dom, r: Id) -> Id {
    let start = block(d, r);
    let mut unit = start;
    for up in d.ancestors(start) {
        let t = tag(d, up);
        if matches!(t, "body" | "section" | "article" | "main" | "aside") {
            break;
        }
        if matches!(t, "ul" | "ol" | "dl" | "table" | "blockquote" | "figure") {
            unit = up;
        }
    }
    unit
}
fn scan(d: &Dom, k: usize, e: Id, fresh: &mut bool, inside: &mut Option<Id>, stay: &mut HashSet<El>) {
    if inside.is_none() {
        if HEADS.contains(&tag(d, e)) {
            *fresh = true;
            *inside = Some(e);
        } else if is_note(d, e) || !get(d, e, "data-note-rest").is_empty() {
            *inside = Some(e);
            if *fresh {
                stay.insert(El(k, e));
            }
        } else if has_word(d.text(e)) {
            *fresh = false;
        }
    }
    for c in d.el_kids(e) {
        scan(d, k, c, fresh, inside, stay);
    }
    if *inside == Some(e) {
        *inside = None;
    }
    *fresh = *fresh && (inside.is_some() || !has_word(d.tail(e)));
}
fn follow(docs: &mut [(Dom, Id)], notes: &[El], units: &[Option<El>]) -> R<()> {
    let mut stay: HashSet<El> = HashSet::new();
    for (k, (d, r)) in docs.iter().enumerate() {
        let (mut fresh, mut inside) = (false, None);
        scan(d, k, *r, &mut fresh, &mut inside, &mut stay);
    }
    let mut last: HashMap<El, Id> = HashMap::new();
    for (&note, &unit) in notes.iter().zip(units) {
        let unit = match unit {
            Some(u) if !stay.contains(&note) => u,
            _ => continue,
        };
        let d = &mut docs[note.0].0;
        if unit.0 != note.0 {
            bail!("epub: note unit on another page");
        }
        if d.ancestors(note.1).any(|a| a == unit.1) {
            continue;
        }
        let unit = d.ancestors(unit.1).find(|&u| is_note(d, u)).unwrap_or(unit.1);
        let mut es = vec![note.1];
        if let Some(rest) = next_el(d, note.1) {
            if d.attr(rest, "data-note-rest") == d.attr(note.1, "data-note") && d.attr(rest, "data-note-rest").is_some() {
                es.push(rest);
            }
        }
        for e in es {
            let (head, tail) = around(d, e)?;
            write_around(d, e, head + &tail, String::new());
            let at = last.get(&El(note.0, unit)).copied().unwrap_or(unit);
            if at == e || d.par(at).is_none() || d.ancestors(at).any(|a| a == e) {
                bail!("epub: note follows itself");
            }
            add_next(d, at, e);
            last.insert(El(note.0, unit), e);
        }
    }
    Ok(())
}

pub fn link(docs: &mut [(Dom, Id)], names: &[String], book: &Package, skip_docs: &HashSet<String>, closed: &HashSet<(Option<String>, String)>, near: bool) -> R<()> {
    let mut ids = vec![];
    for (d, r) in docs.iter() {
        let mut m: HashMap<String, Id> = HashMap::new();
        for e in els(d, *r) {
            for k in [d.attr(e, "id"), if tag(d, e) == "a" { d.attr(e, "name") } else { None }].into_iter().flatten() {
                if !k.is_empty() {
                    m.entry(k.to_string()).or_insert(e);
                }
            }
        }
        ids.push(m);
    }
    let pages = Pages { names, ids, book };
    let mut found: Vec<Mark> = vec![];
    for at in 0..docs.len() {
        if skip_docs.contains(&names[at]) {
            continue;
        }
        let d = &docs[at].0;
        for a in tagged(d, docs[at].1, &["a"]) {
            if !get(d, a, "href").contains('#') {
                continue;
            }
            let kinds = types(d, a)?;
            let text = said(d, a);
            if has_type(&kinds, &["backlink", "referrer", "biblioref", "glossref"]) {
                continue;
            }
            let (name, anchor, x) = pages.target(docs, El(at, a), at)?;
            let mut typed = has_type(&kinds, &REF);
            if !typed {
                if let Some(x) = x {
                    typed = tys(&docs[x.0].0, x.1, &BODY)?;
                }
            }
            let mark = if typed || len(&text) <= 24 { canon(&text)? } else { None };
            if !typed && (mark.is_none() && (has_word(&text) || first(d, a, &["img"]).is_none()) || !has_word(&before(d, a, block(d, a))?)) {
                continue;
            }
            let x = match x {
                Some(x) if !closed.contains(&(name.clone(), anchor.clone())) => x,
                _ => continue,
            };
            let note = match start(&docs[x.0].0, x.1, &mark)? {
                Some(n) => El(x.0, n),
                None => continue,
            };
            if note.0 == at && d.iter(note.1).any(|e| e == a) {
                continue;
            }
            let m = Mark { a: El(at, a), at, mark, note, name: x.0, anchor };
            if sure(&pages, docs, &m)? {
                found.push(m);
            }
        }
    }
    let mut starts: Vec<El> = vec![];
    let mut seen: HashSet<El> = HashSet::new();
    for m in &found {
        if seen.insert(m.note) {
            starts.push(m.note);
        }
    }
    let mut load: HashMap<(usize, Id), usize> = HashMap::new();
    for &El(k, b) in &starts {
        *load.entry((k, b)).or_insert(0) += 1;
        for up in docs[k].0.ancestors(b) {
            *load.entry((k, up)).or_insert(0) += 1;
        }
    }
    let mut wholes: HashMap<El, Option<Id>> = HashMap::new();
    for &b in &starts {
        wholes.insert(b, whole(&docs[b.0].0, b.0, b.1, &load)?);
    }
    let mut notes: Vec<(El, usize, Vec<Ref>)> = vec![];
    let mut at_note: HashMap<El, usize> = HashMap::new();
    for m in found {
        let w = match wholes[&m.note] {
            Some(w) => El(m.note.0, w),
            None => continue,
        };
        if load.get(&(w.0, w.1)).copied().unwrap_or(0) != 1 || w.0 == m.a.0 && docs[w.0].0.ancestors(m.a.1).any(|a| a == w.1) {
            continue;
        }
        let i = *at_note.entry(w).or_insert_with(|| {
            notes.push((w, m.name, vec![]));
            notes.len() - 1
        });
        notes[i].2.push(Ref { a: m.a, at: m.at, mark: m.mark });
    }
    let mut typed: Vec<El> = vec![];
    for (k, (d, r)) in docs.iter().enumerate() {
        if skip_docs.contains(&names[k]) {
            continue;
        }
        for e in els(d, *r) {
            if !at_note.contains_key(&El(k, e)) && tys(d, e, &BODY_LISTS)? {
                typed.push(El(k, e));
            }
        }
    }
    let mut lists: Vec<El> = vec![];
    for (w, ..) in &notes {
        let d = &docs[w.0].0;
        if number(d, w.1)?.is_some() {
            if let Some(p) = d.par(w.1) {
                if !lists.contains(&El(w.0, p)) {
                    lists.push(El(w.0, p));
                }
            }
        }
    }
    for El(k, ol) in lists {
        let d = &mut docs[k].0;
        let mut set = vec![];
        for li in d.el_kids(ol).filter(|&c| tag(d, c) == "li") {
            set.push((li, number(d, li)?));
        }
        for (li, n) in set {
            if let Some(n) = n {
                d.set_attr(li, "value", &n);
            }
        }
    }
    let mut units: Vec<Option<El>> = vec![];
    for (w, name, refs) in &notes {
        let d = &docs[w.0].0;
        let mut u = None;
        if refs[0].at == *name {
            let mut rear = tys(d, w.1, &REAR)?;
            for e in d.ancestors(w.1) {
                if rear {
                    break;
                }
                rear = tys(d, e, &REAR)?;
            }
            if !rear {
                let r = refs[0].a;
                u = Some(El(r.0, unit_of(&docs[r.0].0, r.1)));
            }
        }
        units.push(u);
    }
    let marks: Vec<Option<String>> = notes.iter().map(|n| n.2.iter().filter_map(|r| r.mark.clone()).find(|m| !m.is_empty())).collect();
    let mut own: Vec<(String, i64)> = vec![];
    for m in marks.iter().flatten() {
        if isdigit(m)? {
            match crate::util::py_int(m)? {
                Some(v) => own.push((m.clone(), v)),
                None => bail!("epub: note number"),
            }
        }
    }
    if own.iter().map(|x| x.1).collect::<HashSet<_>>().len() != own.len() {
        own.clear();
    }
    let own: HashMap<String, i64> = own.into_iter().collect();
    let mut n = own.values().copied().max().unwrap_or(0);
    let labels: Vec<String> = marks.iter().map(|m| match m.as_ref().and_then(|m| own.get(m)) {
        Some(v) => v.to_string(),
        None => {
            n += 1;
            n.to_string()
        }
    }).collect();
    for ((w, name, refs), label) in notes.iter().zip(&labels) {
        write_note(&pages, docs, *w, *name, refs, label)?;
        docs[w.0].0.set_attr(w.1, "data-note", label);
    }
    for (w, _, refs) in &notes {
        let label = docs[w.0].0.attr(w.1, "data-note").unwrap_or("").to_string();
        for r in refs {
            let d = &mut docs[r.a.0].0;
            if r.mark.is_some() || !has_word(&said(d, r.a.1)) {
                put(d, r.a.1, &format!("[^{}]", label))?;
            } else {
                for k in ["href", "epub:type", "role"] {
                    pop_attr(d, r.a.1, k);
                }
                let t = format!("[^{}]{}", label, d.tail(r.a.1));
                d.n[r.a.1 as usize].tail = t;
            }
        }
    }
    let ns: Vec<El> = notes.iter().map(|n| n.0).collect();
    open_up(docs, &ns, &typed)?;
    heading(docs, &notes.iter().map(|n| (n.0, n.1)).collect::<Vec<_>>())?;
    if near {
        follow(docs, &ns, &units)?;
    }
    Ok(())
}

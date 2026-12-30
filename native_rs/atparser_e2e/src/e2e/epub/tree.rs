// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use crate::bail;
use crate::e2e::web::dom::*;
use crate::e2e::web::rxs;
use crate::structure::re::Mode;
use crate::util::{is_space, R};

pub use crate::util::strip;

pub fn said(d: &Dom, e: Id) -> String {
    d.itertext(e)
}
pub fn tag(d: &Dom, e: Id) -> &str {
    d.tag_str(e)
}
pub fn get<'a>(d: &'a Dom, e: Id, k: &str) -> &'a str {
    d.attr(e, k).unwrap_or("")
}
pub fn els(d: &Dom, e: Id) -> Vec<Id> {
    d.iter(e).filter(|&x| d.is_el(x)).collect()
}
pub fn tagged(d: &Dom, e: Id, tags: &[&str]) -> Vec<Id> {
    d.iter(e).filter(|&x| d.is_el(x) && tags.contains(&d.tag_str(x))).collect()
}
pub fn first(d: &Dom, e: Id, tags: &[&str]) -> Option<Id> {
    d.iter(e).find(|&x| d.is_el(x) && tags.contains(&d.tag_str(x)))
}
pub fn body(d: &Dom, root: Id) -> Option<Id> {
    d.el_kids(root).find(|&x| d.tag_str(x) == "body")
}
pub fn words_ws(s: &str) -> impl Iterator<Item = &str> {
    s.split(is_space).filter(|w| !w.is_empty())
}
pub fn norm(s: &str) -> String {
    words_ws(s).collect::<Vec<_>>().join(" ")
}
pub fn types(d: &Dom, e: Id) -> R<Vec<String>> {
    let v = [get(d, e, "epub:type"), get(d, e, "{http://www.idpf.org/2007/ops}type"), get(d, e, "role")].join(" ");
    let mut out = vec![];
    for t in words_ws(&v) {
        let l = lower(t)?;
        out.push(l.strip_prefix("doc-").map(|x| x.to_string()).unwrap_or(l));
    }
    Ok(out)
}
pub fn has_type(t: &[String], set: &[&str]) -> bool {
    t.iter().any(|x| set.contains(&x.as_str()))
}
pub fn lower(s: &str) -> R<String> {
    crate::e2e::web::utl::lower(s)
}
pub fn casefold(s: &str) -> R<String> {
    use super::unitab::FOLD;
    if s.is_ascii() {
        return Ok(s.to_ascii_lowercase());
    }
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match FOLD.binary_search_by(|e| e.0.cmp(&(c as u32))) {
            Ok(i) => out.push_str(FOLD[i].1),
            Err(_) => out.extend(c.to_lowercase()),
        }
    }
    Ok(out)
}
fn ccc(c: char) -> u8 {
    use super::unitab::CCC;
    CCC.binary_search_by(|e| e.0.cmp(&(c as u32))).map_or(0, |i| CCC[i].1)
}
fn composed(a: char, b: char) -> Option<char> {
    use super::unitab::PAIRS;
    let (x, y) = (a as u32, b as u32);
    if (0x1100..=0x1112).contains(&x) && (0x1161..=0x1175).contains(&y) {
        return char::from_u32(0xac00 + ((x - 0x1100) * 21 + (y - 0x1161)) * 28);
    }
    if (0xac00..=0xd7a3).contains(&x) && (x - 0xac00) % 28 == 0 && (0x11a8..=0x11c2).contains(&y) {
        return char::from_u32(x + y - 0x11a7);
    }
    PAIRS.binary_search_by(|e| (e.0, e.1).cmp(&(x, y))).ok().and_then(|i| char::from_u32(PAIRS[i].2))
}
pub fn nfkc(s: &str) -> R<String> {
    normal(s, super::unitab::NFKD)
}
pub fn nfc(s: &str) -> R<String> {
    normal(s, super::unitab::NFD)
}
fn normal(s: &str, table: &[(u32, &str)]) -> R<String> {
    if s.is_ascii() {
        return Ok(s.to_string());
    }
    let mut d: Vec<(char, u8)> = Vec::with_capacity(s.len());
    for c in s.chars() {
        let cp = c as u32;
        if (0xac00..=0xd7a3).contains(&cp) {
            let i = cp - 0xac00;
            for x in [Some(0x1100 + i / 588), Some(0x1161 + i % 588 / 28), Some(0x11a7 + i % 28).filter(|_| i % 28 != 0)].into_iter().flatten() {
                d.push((char::from_u32(x).unwrap_or(c), 0));
            }
        } else if let Ok(i) = table.binary_search_by(|e| e.0.cmp(&cp)) {
            d.extend(table[i].1.chars().map(|x| (x, ccc(x))));
        } else {
            d.push((c, ccc(c)));
        }
    }
    let mut i = 0;
    while i < d.len() {
        let mut j = i;
        while j < d.len() && d[j].1 != 0 {
            j += 1;
        }
        d[i..j].sort_by_key(|x| x.1);
        i = j + 1;
    }
    let mut out: Vec<char> = Vec::with_capacity(d.len());
    let mut starter: Option<usize> = None;
    let mut last = 0u8;
    for (c, k) in d {
        if let Some(p) = starter {
            let adjacent = out.len() == p + 1;
            if adjacent || (last != 0 && last < k) {
                if let Some(x) = composed(out[p], c) {
                    out[p] = x;
                    continue;
                }
            }
        }
        if k == 0 {
            starter = Some(out.len());
        }
        last = k;
        out.push(c);
    }
    Ok(out.into_iter().collect())
}
pub fn key(s: &str) -> R<String> {
    Ok(casefold(&nfkc(s)?)?.chars().filter(|&c| crate::unitab2::isalnum(c)).collect())
}
pub fn alnum(c: char) -> bool {
    crate::unitab2::isalnum(c)
}
pub fn has_word(s: &str) -> bool {
    s.chars().any(alnum)
}
pub fn size(s: &str) -> usize {
    s.chars().filter(|&c| alnum(c)).count()
}
pub fn len(s: &str) -> usize {
    s.chars().count()
}
pub fn isdigit(s: &str) -> R<bool> {
    crate::util::isdigit(s)
}

pub fn search(p: &'static str, fl: u32, s: &str) -> R<bool> {
    rxs::p_search(p, fl, s)
}
pub fn matches(p: &'static str, fl: u32, s: &str) -> R<bool> {
    rxs::p_match(p, fl, s)
}
pub fn full(p: &'static str, fl: u32, s: &str) -> R<bool> {
    rxs::p_full(p, fl, s)
}
pub type G = Vec<Option<String>>;
fn run(p: &'static str, fl: u32, s: &str, mode: Mode) -> R<Option<(G, usize, usize)>> {
    let re = rxs::pat(p, fl)?;
    let ch = rxs::chars(s);
    let c = match re.exec(&ch, 0, mode, false) {
        Ok(Some(c)) => c,
        Ok(None) => return Ok(None),
        Err(_) => bail!("regex step limit"),
    };
    Ok(Some(((0..=re.ngroups).map(|g| rxs::sub_chars(&ch, &c, g)).collect(), c[0] as usize, c[1] as usize)))
}
pub fn match_g(p: &'static str, fl: u32, s: &str) -> R<Option<(G, usize)>> {
    Ok(run(p, fl, s, Mode::Match)?.map(|x| (x.0, x.2)))
}
pub fn full_g(p: &'static str, fl: u32, s: &str) -> R<Option<G>> {
    Ok(run(p, fl, s, Mode::Full)?.map(|x| x.0))
}
pub fn search_g(p: &'static str, fl: u32, s: &str) -> R<Option<G>> {
    Ok(run(p, fl, s, Mode::Search)?.map(|x| x.0))
}
pub fn sub(p: &'static str, fl: u32, repl: &str, s: &str) -> R<String> {
    rxs::p_sub(p, fl, repl, s)
}
pub fn skip(s: &str, n: usize) -> &str {
    match s.char_indices().nth(n) {
        Some((i, _)) => &s[i..],
        None => "",
    }
}

pub fn insert_before(d: &mut Dom, at: Id, new: Id) {
    d.unlink(new);
    let p = d.n[at as usize].par;
    let pr = d.n[at as usize].prev;
    d.n[new as usize].par = p;
    d.n[new as usize].prev = pr;
    d.n[new as usize].next = at;
    d.n[at as usize].prev = new;
    if pr == NONE {
        d.n[p as usize].first = new;
    } else {
        d.n[pr as usize].next = new;
    }
}
pub fn add_next(d: &mut Dom, at: Id, new: Id) {
    d.unlink(new);
    d.insert_after(at, new);
}
pub fn prepend(d: &mut Dom, p: Id, c: Id) {
    d.unlink(c);
    match d.n[p as usize].first {
        NONE => d.append(p, c),
        f => insert_before(d, f, c),
    }
}
pub fn drop_tag(d: &mut Dom, e: Id) {
    let p = match d.par(e) {
        Some(p) => p,
        None => return,
    };
    let text = std::mem::take(&mut d.n[e as usize].text);
    let tail = std::mem::take(&mut d.n[e as usize].tail);
    let kids: Vec<Id> = d.kids(e).collect();
    let add = |d: &mut Dom, prev: Option<Id>, s: &str| match prev {
        Some(x) => d.n[x as usize].tail.push_str(s),
        None => d.n[p as usize].text.push_str(s),
    };
    let prev = d.prev_sib(e);
    add(d, prev, &text);
    for k in &kids {
        insert_before(d, e, *k);
    }
    let prev = d.prev_sib(e);
    add(d, prev, &tail);
    d.unlink(e);
}
pub fn replace(d: &mut Dom, old: Id, new: Id) {
    insert_before(d, old, new);
    d.unlink(old);
}
pub fn new_el(d: &mut Dom, name: &str) -> Id {
    let t = d.tag_id(name);
    d.new_el(t, vec![])
}
pub fn set_tag(d: &mut Dom, e: Id, name: &str) {
    let t = d.tag_id(name);
    d.n[e as usize].tag = t;
}
pub fn pop_attr(d: &mut Dom, e: Id, k: &str) {
    d.n[e as usize].attrs.retain(|a| a.0 != k);
}
pub fn has_ancestor(d: &Dom, e: Id, tags: &[&str]) -> bool {
    d.ancestors(e).any(|a| tags.contains(&d.tag_str(a)))
}
pub fn next_el(d: &Dom, e: Id) -> Option<Id> {
    let mut x = d.next_sib(e);
    while let Some(k) = x {
        if d.is_el(k) {
            break;
        }
        x = d.next_sib(k);
    }
    x
}
pub fn findall(p: &'static str, fl: u32, s: &str) -> R<Vec<String>> {
    let re = rxs::pat(p, fl)?;
    let ch = rxs::chars(s);
    let mut out = vec![];
    let mut pos = 0;
    while pos <= ch.len() {
        match re.exec(&ch, pos, Mode::Search, false) {
            Ok(Some(c)) => {
                if c[1] == c[0] {
                    bail!("empty match");
                }
                out.push(ch[c[0] as usize..c[1] as usize].iter().collect());
                pos = c[1] as usize;
            }
            Ok(None) => break,
            Err(_) => bail!("regex step limit"),
        }
    }
    Ok(out)
}

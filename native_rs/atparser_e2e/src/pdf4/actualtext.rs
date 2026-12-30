// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-FileCopyrightText: Copyright (c) 2004-2016 Yusuke Shinyama
// SPDX-FileCopyrightText: Copyright (c) 2015 Jeremy Singer-Vine
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0 AND MIT
// Derived from pdfminer.six (MIT, (c) Yusuke Shinyama) and pdfplumber (MIT, (c) Jeremy Singer-Vine), translated to Rust. See THIRD_PARTY_NOTICES.
use super::font::{Font, Kind};
use super::obj::R;
use crate::pdf2::nfkc::NFKC1;
use std::collections::HashMap;
use std::rc::Rc;

pub const MAX_GLYPHS: usize = 4;
pub const MAX_TEXT: usize = 8;

pub type Key = (usize, i64);
pub type Learned = HashMap<Key, Rc<str>>;

#[derive(Clone)]
pub struct Glyph {
    pub key: Key,
    pub mapped: Option<Rc<str>>,
    pub shown: Rc<str>,
}

pub struct Span {
    pub glyphs: Vec<Glyph>,
    pub text: String,
}

pub fn key(font: &Rc<Font>, cid: i64) -> Key {
    (Rc::as_ptr(font) as usize, cid)
}

pub fn glyph(font: &Rc<Font>, cid: i64) -> R<Glyph> {
    let shown = font.glyph(cid)?.0;
    let mapped = match &font.kind {
        Kind::Simple { unicode_map: Some(um), .. } | Kind::Cid { unicode_map: Some(um), .. } => um.get(cid)?,
        _ => font.to_unichr(cid)?,
    };
    Ok(Glyph { key: key(font, cid), mapped, shown })
}

pub fn span_text(raw: &[u8]) -> Option<String> {
    let t = if let Some(rest) = raw.strip_prefix(b"\xfe\xff") {
        if rest.len() % 2 != 0 {
            return None;
        }
        String::from_utf16(&rest.chunks(2).map(|c| u16::from_be_bytes([c[0], c[1]])).collect::<Vec<u16>>()).ok()?
    } else if let Some(rest) = raw.strip_prefix(b"\xef\xbb\xbf") {
        std::str::from_utf8(rest).ok()?.to_string()
    } else if raw.iter().all(|&b| (32..127).contains(&b)) {
        String::from_utf8(raw.to_vec()).ok()?
    } else {
        return None;
    };
    if t.chars().all(crate::util::is_space) || t.chars().count() > MAX_TEXT || t.chars().any(|c| c == '\u{ad}' || c == '\u{fffd}' || c.is_control()) {
        return None;
    }
    Some(t)
}

fn anchor(m: &Option<Rc<str>>) -> Option<Rc<str>> {
    let s = m.as_ref()?;
    let mut it = s.chars();
    match (it.next(), it.next()) {
        (Some(c), None) if c != '\u{fffd}' && !c.is_control() => Some(s.clone()),
        _ => None,
    }
}

fn rest(vals: &[Option<Rc<str>>], i: usize, mapped: &Option<Rc<str>>, text: &str) -> Option<Rc<str>> {
    let join = |v: &[Option<Rc<str>>]| v.iter().map(|x| x.as_deref().unwrap_or("")).collect::<String>();
    let (pre, post) = (join(&vals[..i]), join(&vals[i + 1..]));
    if text.len() <= pre.len() + post.len() || !text.starts_with(&pre) || !text.ends_with(&post) {
        return None;
    }
    let x = &text[pre.len()..text.len() - post.len()];
    if x.chars().all(crate::util::is_space) {
        return None;
    }
    if let Some(m) = mapped {
        if !(m.starts_with(x) || m.ends_with(x)) {
            return None;
        }
    }
    Some(Rc::from(x))
}

fn values(glyphs: &[Glyph], learned: &Learned) -> (Vec<Option<Rc<str>>>, Vec<usize>) {
    let vals: Vec<Option<Rc<str>>> = glyphs.iter().map(|g| learned.get(&g.key).cloned().or_else(|| anchor(&g.mapped))).collect();
    let unk = (0..vals.len()).filter(|&i| vals[i].is_none()).collect();
    (vals, unk)
}

pub fn learn(spans: &[Span]) -> Learned {
    let mut learned = Learned::new();
    loop {
        let mut votes: HashMap<Key, HashMap<Rc<str>, usize>> = HashMap::new();
        for s in spans {
            let (vals, unk) = values(&s.glyphs, &learned);
            if unk.len() != 1 {
                continue;
            }
            let i = unk[0];
            if let Some(x) = rest(&vals, i, &s.glyphs[i].mapped, &s.text) {
                *votes.entry(s.glyphs[i].key).or_default().entry(x).or_insert(0) += 1;
            }
        }
        let mut grew = false;
        for (k, c) in votes {
            let total: usize = c.values().sum();
            if let Some((x, _)) = c.into_iter().find(|(_, n)| 2 * n > total) {
                learned.insert(k, x);
                grew = true;
            }
        }
        if !grew {
            return learned;
        }
    }
}

fn fold(t: &str) -> String {
    let mut out = String::with_capacity(t.len());
    for c in t.chars() {
        match NFKC1.binary_search_by(|e| e.0.cmp(&(c as u32))) {
            Ok(i) => out.push_str(NFKC1[i].1),
            Err(_) => out.push(c),
        }
    }
    out
}

pub fn rewrite(glyphs: &[Glyph], text: &str, learned: &Learned) -> Option<Vec<Rc<str>>> {
    let shown: String = glyphs.iter().map(|g| learned.get(&g.key).unwrap_or(&g.shown).to_string()).collect();
    if fold(&shown) == fold(text) {
        return None;
    }
    let (mut vals, unk) = values(glyphs, learned);
    if unk.len() != 1 {
        return None;
    }
    let i = unk[0];
    vals[i] = Some(rest(&vals, i, &glyphs[i].mapped, text)?);
    vals.into_iter().collect()
}

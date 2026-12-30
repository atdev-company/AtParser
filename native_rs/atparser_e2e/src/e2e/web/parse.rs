// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-FileCopyrightText: Copyright (C) 1998-2012 Daniel Veillard
// SPDX-FileCopyrightText: Copyright (c) 2004 Infrae
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0 AND MIT AND BSD-3-Clause
// Follows the behaviour and tables of libxml2 (MIT, (c) Daniel Veillard) and lxml (BSD-3-Clause, (c) Infrae). See THIRD_PARTY_NOTICES.
use super::dom::*;
use super::ents::ENTS;
use super::tables::{self, t, CLOSED_BY, HEAD_CLOSERS, VOID};
use crate::bail;
use crate::util::{Bail, R};

#[inline]
fn is_ws(c: u8) -> bool {
    matches!(c, b' ' | b'\t' | b'\n' | b'\r' | 0x0c)
}
#[inline]
fn is_alpha(c: u8) -> bool {
    c.is_ascii_alphabetic()
}
const MAXNAME: usize = 90;

fn prio(tag: u16) -> u8 {
    match tag {
        t::DIV => 150,
        t::TD | t::TH => 160,
        t::TR => 170,
        t::THEAD | t::TBODY | t::TFOOT => 180,
        t::TABLE => 190,
        t::HEAD | t::BODY => 200,
        t::HTML => 220,
        _ => 100,
    }
}
#[inline]
fn bit(m: u128, tag: u16) -> bool {
    (tag as usize) < 128 && (m >> tag) & 1 == 1
}

fn decode_numeric(code: u64) -> char {
    if code == 0 || code > 0x10FFFF || (0xD800..=0xDFFF).contains(&code) {
        return '\u{fffd}';
    }
    let c1: Option<u32> = match code {
        0x80 => Some(0x20AC),
        0x82 => Some(0x201A),
        0x83 => Some(0x0192),
        0x84 => Some(0x201E),
        0x85 => Some(0x2026),
        0x86 => Some(0x2020),
        0x87 => Some(0x2021),
        0x88 => Some(0x02C6),
        0x89 => Some(0x2030),
        0x8A => Some(0x0160),
        0x8B => Some(0x2039),
        0x8C => Some(0x0152),
        0x8E => Some(0x017D),
        0x91 => Some(0x2018),
        0x92 => Some(0x2019),
        0x93 => Some(0x201C),
        0x94 => Some(0x201D),
        0x95 => Some(0x2022),
        0x96 => Some(0x2013),
        0x97 => Some(0x2014),
        0x98 => Some(0x02DC),
        0x99 => Some(0x2122),
        0x9A => Some(0x0161),
        0x9B => Some(0x203A),
        0x9C => Some(0x0153),
        0x9E => Some(0x017E),
        0x9F => Some(0x0178),
        _ => None,
    };
    char::from_u32(c1.unwrap_or(code as u32)).unwrap_or('\u{fffd}')
}
const MAXLEN: usize = 33;
fn ent_lookup(name: &str) -> Option<&'static str> {
    ENTS.binary_search_by(|e| e.0.cmp(name)).ok().map(|i| ENTS[i].1)
}
pub fn char_ref(b: &[u8], s: &str, i: usize, in_attr: bool) -> (Option<CharOut>, usize) {
    let n = b.len();
    let mut j = i + 1;
    if j < n && b[j] == b'#' {
        j += 1;
        let mut hex = false;
        if j < n && (b[j] == b'x' || b[j] == b'X') {
            hex = true;
            j += 1;
        }
        let mut k = j;
        while k < n && (if hex { b[k].is_ascii_hexdigit() } else { b[k].is_ascii_digit() }) {
            k += 1;
        }
        if k == j {
            return (None, i + 1);
        }
        let v: u64 = if k - j < 10 { u64::from_str_radix(&s[j..k], if hex { 16 } else { 10 }).unwrap_or(0x110000) } else { 0x110000 };
        if k < n && b[k] == b';' {
            k += 1;
        }
        return (Some(CharOut::C(decode_numeric(v))), k);
    }
    let mut k = j;
    while k < n && b[k].is_ascii_alphanumeric() && k - j < MAXLEN {
        k += 1;
    }
    if k < n && b[k] == b';' {
        k += 1;
    }
    let mut end = k;
    while end > j {
        let c = &s[j..end];
        if let Some(v) = ent_lookup(c) {
            if c.ends_with(';') {
                return (Some(CharOut::S(v)), end);
            }
            if in_attr && end < n && (b[end] == b'=' || b[end].is_ascii_alphanumeric()) {
                return (None, i + 1);
            }
            return (Some(CharOut::S(v)), end);
        }
        end -= 1;
    }
    (None, i + 1)
}
pub enum CharOut {
    C(char),
    S(&'static str),
}
pub fn decode_text(s: &str, in_attr: bool) -> String {
    if !s.contains('&') {
        return s.to_string();
    }
    let b = s.as_bytes();
    let mut out = String::with_capacity(s.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'&' {
            match char_ref(b, s, i, in_attr) {
                (None, j) => {
                    out.push('&');
                    i = j;
                }
                (Some(CharOut::C(c)), j) => {
                    out.push(c);
                    i = j;
                }
                (Some(CharOut::S(v)), j) => {
                    out.push_str(v);
                    i = j;
                }
            }
        } else {
            let k = memchr::memchr(b'&', &b[i..]).map(|x| x + i).unwrap_or(b.len());
            out.push_str(&s[i..k]);
            i = k;
        }
    }
    out
}

pub struct Parsed {
    pub dom: Dom,
    pub root: Id,
}

struct P<'a> {
    s: &'a str,
    b: &'a [u8],
    i: usize,
    dom: Dom,
    stack: Vec<Id>,
    root: Id,
    root_closed: bool,
    html: u8,
    depth: u32,
}

fn bool_attr(name: &str) -> bool {
    matches!(name, "checked" | "compact" | "declare" | "defer" | "disabled" | "ismap" | "multiple" | "nohref" | "noresize" | "noshade" | "nowrap" | "readonly" | "selected")
}
fn lower_ascii(s: &str) -> String {
    if s.bytes().any(|c| c.is_ascii_uppercase()) {
        s.to_ascii_lowercase()
    } else {
        s.to_string()
    }
}

pub fn parse_document(text: &str) -> R<Parsed> {
    if text.as_bytes().contains(&0) {
        bail!("html: NUL");
    }
    let norm;
    let s: &str = if text.as_bytes().contains(&b'\r') {
        norm = text.replace("\r\n", "\n").replace('\r', "\n");
        &norm
    } else {
        text
    };
    let mut p = P { s, b: s.as_bytes(), i: 0, dom: Dom::new(), stack: Vec::with_capacity(32), root: NONE, root_closed: false, html: 0, depth: 0 };
    p.run()?;
    if p.root == NONE {
        bail!("html: empty document");
    }
    Ok(Parsed { dom: p.dom, root: p.root })
}

impl<'a> P<'a> {
    #[inline]
    fn cur_tag(&self) -> Option<u16> {
        self.stack.last().map(|&e| self.dom.tag(e))
    }
    fn push(&mut self, tag: u16, attrs: Vec<(String, String)>) -> R<()> {
        let e = self.dom.new_el(tag, attrs);
        if self.root == NONE {
            self.root = e;
        } else if let Some(&p) = self.stack.last() {
            self.dom.append(p, e);
        } else {
            bail!("html: second root");
        }
        self.stack.push(e);
        if self.stack.len() > 200 {
            bail!("html: deep");
        }
        if tag == t::FRAMESET {
            bail!("html: frameset");
        }
        if self.html < 3 && tag == t::HEAD {
            self.html = 3;
        }
        if self.html < 10 && tag == t::BODY {
            self.html = 10;
        }
        Ok(())
    }
    fn pop(&mut self) {
        self.stack.pop();
        if self.stack.is_empty() && self.root != NONE {
            self.root_closed = true;
        }
    }
    fn add_text(&mut self, t: &str) {
        if t.is_empty() {
            return;
        }
        let Some(&c) = self.stack.last() else { return };
        let l = self.dom.n[c as usize].last;
        if l != NONE {
            self.dom.n[l as usize].tail.push_str(t);
        } else {
            self.dom.n[c as usize].text.push_str(t);
        }
    }
    fn add_comment(&mut self, t: &str) {
        let Some(&c) = self.stack.last() else { return };
        let e = self.dom.new_comment(t.to_string());
        self.dom.append(c, e);
    }
    fn auto_close(&mut self, new: u16) {
        while let Some(&top) = self.stack.last() {
            let tt = self.dom.tag(top);
            let closes = ((new as usize) < tables::KNOWN.len() && bit(CLOSED_BY[new as usize], tt)) || (tt == t::HEAD && bit(HEAD_CLOSERS, new))
                || (new == t::BODY && tt == t::HEAD)
                || ((new == t::BODY || new == t::HEAD) && tt == t::P);
            if closes {
                self.pop();
            } else {
                break;
            }
        }
    }
    fn check_implied(&mut self, new: u16) -> R<()> {
        if new == t::HTML {
            return Ok(());
        }
        if self.stack.is_empty() && !self.root_closed {
            self.push(t::HTML, vec![])?;
        }
        if new == t::BODY || new == t::HEAD {
            return Ok(());
        }
        if self.stack.len() <= 1 && matches!(new, t::SCRIPT | t::STYLE | t::META | t::LINK | t::TITLE | t::BASE) {
            if self.html >= 3 {
                return Ok(());
            }
            self.push(t::HEAD, vec![])?;
        } else if !matches!(new, t::NOFRAMES | t::FRAME | t::FRAMESET) {
            if self.html >= 10 {
                return Ok(());
            }
            for &e in &self.stack {
                let tg = self.dom.tag(e);
                if tg == t::BODY || tg == t::HEAD {
                    return Ok(());
                }
            }
            self.push(t::BODY, vec![])?;
        }
        Ok(())
    }
    fn text_chunk(&mut self, txt: &str) -> R<()> {
        if txt.is_empty() || self.root_closed {
            return Ok(());
        }
        let mut txt = txt;
        if self.stack.is_empty() && self.root == NONE {
            txt = txt.trim_start_matches(|c| matches!(c, ' ' | '\t' | '\n' | '\r' | '\x0c'));
            if txt.is_empty() {
                return Ok(());
            }
        }
        let cur = self.cur_tag();
        if cur.is_none() || cur == Some(t::HTML) || cur == Some(t::HEAD) {
            let k = txt.bytes().take_while(|&c| is_ws(c)).count();
            if k > 0 {
                if k >= 1000 {
                    bail!("html: long blank run");
                }
                let (a, b) = txt.split_at(k);
                self.add_text(a);
                txt = b;
            }
            if txt.is_empty() {
                return Ok(());
            }
            self.auto_close(t::P);
            self.check_implied(t::P)?;
        }
        self.add_text(txt);
        Ok(())
    }
    fn run(&mut self) -> R<()> {
        let b = self.b;
        let n = b.len();
        loop {
            while self.i < n && is_ws(b[self.i]) {
                self.i += 1;
            }
            if b[self.i..].starts_with(b"<!--") {
                self.comment_tok(true);
                continue;
            }
            if b[self.i..].starts_with(b"<?") {
                self.bogus(true, 1);
                continue;
            }
            if n - self.i >= 9 && b[self.i..self.i + 9].eq_ignore_ascii_case(b"<!DOCTYPE") {
                self.doctype();
                continue;
            }
            break;
        }
        self.content()
    }
    fn doctype(&mut self) {
        match memchr::memchr(b'>', &self.b[self.i..]) {
            Some(k) => self.i += k + 1,
            None => self.i = self.b.len(),
        }
    }
    fn bogus(&mut self, top: bool, off: usize) {
        let st = (self.i + off).min(self.b.len());
        let (txt, ni) = match memchr::memchr(b'>', &self.b[st..]) {
            Some(k) => (&self.s[st..st + k], st + k + 1),
            None => (&self.s[st..], self.b.len()),
        };
        self.i = ni;
        if !top {
            self.add_comment(txt);
        }
    }
    fn comment_tok(&mut self, top: bool) {
        let b = self.b;
        let j = self.i + 4;
        let txt: &str;
        if b[j..].starts_with(b">") {
            txt = "";
            self.i = j + 1;
        } else if b[j..].starts_with(b"->") {
            txt = "";
            self.i = j + 2;
        } else {
            let mut k = j;
            loop {
                match memchr::memmem::find(&b[k..], b"--") {
                    None => {
                        txt = &self.s[j..];
                        self.i = b.len();
                        break;
                    }
                    Some(a0) => {
                        let a = k + a0;
                        if b[a..].starts_with(b"-->") {
                            txt = &self.s[j..a];
                            self.i = a + 3;
                            break;
                        }
                        if b[a..].starts_with(b"--!>") {
                            txt = &self.s[j..a];
                            self.i = a + 4;
                            break;
                        }
                        k = a + 1;
                    }
                }
            }
        }
        if !top {
            self.add_comment(txt);
        }
    }
    fn read_attrs(&mut self) -> R<(Vec<(String, String)>, bool, bool)> {
        let b = self.b;
        let n = b.len();
        let mut attrs: Vec<(String, String)> = Vec::new();
        loop {
            while self.i < n && is_ws(b[self.i]) {
                self.i += 1;
            }
            if self.i >= n {
                return Ok((attrs, false, false));
            }
            let c = b[self.i];
            if c == b'>' {
                self.i += 1;
                return Ok((attrs, false, true));
            }
            if c == b'/' {
                if b[self.i..].starts_with(b"/>") {
                    self.i += 2;
                    return Ok((attrs, true, true));
                }
                self.i += 1;
                continue;
            }
            let mut j = self.i;
            if c == b'=' {
                j += 1;
            }
            while j < n && !is_ws(b[j]) && b[j] != b'/' && b[j] != b'>' && b[j] != b'=' {
                j += 1;
            }
            if j - self.i >= MAXNAME {
                bail!("html: long attr name");
            }
            let name = lower_ascii(&self.s[self.i..j]);
            self.i = j;
            while self.i < n && is_ws(b[self.i]) {
                self.i += 1;
            }
            let mut val = String::new();
            let mut haseq = false;
            if self.i < n && b[self.i] == b'=' {
                haseq = true;
                self.i += 1;
                while self.i < n && is_ws(b[self.i]) {
                    self.i += 1;
                }
                if self.i >= n {
                    return Ok((attrs, false, false));
                }
                let q = b[self.i];
                if q == b'"' || q == b'\'' {
                    match memchr::memchr(q, &b[self.i + 1..]) {
                        None => {
                            self.i = n;
                            return Ok((attrs, false, false));
                        }
                        Some(k) => {
                            val = decode_text(&self.s[self.i + 1..self.i + 1 + k], true);
                            self.i = self.i + 1 + k + 1;
                        }
                    }
                } else {
                    let mut j = self.i;
                    while j < n && !is_ws(b[j]) && b[j] != b'>' {
                        j += 1;
                    }
                    val = decode_text(&self.s[self.i..j], true);
                    self.i = j;
                }
            }
            if !haseq && bool_attr(&name) {
                val = name.clone();
            }
            if !attrs.iter().any(|a| a.0 == name) {
                attrs.push((name, val));
            }
        }
    }
    fn content(&mut self) -> R<()> {
        let b = self.b;
        let n = b.len();
        while self.i < n {
            let c = b[self.i];
            if let Some(&top) = self.stack.last() {
                if !self.root_closed {
                    let tg = self.dom.tag(top);
                    if matches!(tg, t::IFRAME | t::NOFRAMES | t::SCRIPT | t::STYLE | t::XMP | t::NOEMBED | t::TEXTAREA | t::TITLE) {
                        if self.raw_content(tg)? {
                            continue;
                        }
                    } else if tg == t::PLAINTEXT {
                        let rest = &self.s[self.i..];
                        self.add_text(rest);
                        self.i = n;
                        continue;
                    }
                }
            }
            if c == b'<' {
                let nx = if self.i + 1 < n { b[self.i + 1] } else { 0 };
                if nx == b'/' {
                    let nx2 = if self.i + 2 < n { b[self.i + 2] } else { 0 };
                    if is_alpha(nx2) {
                        self.end_tag()?;
                    } else if nx2 == b'>' {
                        self.i += 3;
                    } else if self.i + 2 >= n {
                        bail!("html: </ at EOF");
                    } else {
                        self.bogus(false, 2);
                    }
                } else if nx == b'!' {
                    if b[self.i..].starts_with(b"<!--") {
                        self.comment_tok(false);
                    } else if n - self.i >= 9 && b[self.i..self.i + 9].eq_ignore_ascii_case(b"<!DOCTYPE") {
                        self.doctype();
                    } else {
                        self.bogus(false, 2);
                    }
                } else if nx == b'?' {
                    self.bogus(false, 1);
                } else if is_alpha(nx) {
                    self.start_tag()?;
                } else {
                    self.text_chunk("<")?;
                    self.i += 1;
                }
            } else if c == b'&' {
                match char_ref(b, self.s, self.i, false) {
                    (None, _) => {
                        self.text_chunk("&")?;
                        self.i += 1;
                    }
                    (Some(CharOut::C(ch)), j) => {
                        let mut buf = [0u8; 4];
                        self.text_chunk(ch.encode_utf8(&mut buf))?;
                        self.i = j;
                    }
                    (Some(CharOut::S(v)), j) => {
                        self.text_chunk(v)?;
                        self.i = j;
                    }
                }
            } else {
                let k = self.i + memchr::memchr2(b'<', b'&', &b[self.i..]).unwrap_or(n - self.i);
                let t = &self.s[self.i..k];
                self.i = k;
                self.text_chunk(t)?;
            }
        }
        Ok(())
    }
    fn tag_name(&mut self, j: usize) -> R<(String, usize)> {
        let b = self.b;
        let n = b.len();
        let mut k = j;
        while k < n && !is_ws(b[k]) && b[k] != b'/' && b[k] != b'>' {
            k += 1;
        }
        if k - j >= MAXNAME {
            bail!("html: long tag name");
        }
        let nm = &self.s[j..k];
        if !nm.is_ascii() {
            bail!("html: non-ascii tag name");
        }
        Ok((lower_ascii(nm), k))
    }
    fn end_tag(&mut self) -> R<()> {
        let (name, k) = self.tag_name(self.i + 2)?;
        self.i = k;
        let (_a, _sc, ok) = self.read_attrs()?;
        if !ok {
            return Ok(());
        }
        if self.root_closed {
            return Ok(());
        }
        let tg = match self.dom.find_tag(&name) {
            Some(x) => x,
            None => return Ok(()),
        };
        if self.depth > 0 && (tg == t::HTML || tg == t::BODY || tg == t::HEAD) {
            self.depth -= 1;
            return Ok(());
        }
        if !self.stack.iter().any(|&e| self.dom.tag(e) == tg) {
            return Ok(());
        }
        let pr = prio(tg);
        for &e in self.stack.iter().rev() {
            let tt = self.dom.tag(e);
            if tt == tg {
                break;
            }
            if prio(tt) > pr {
                return Ok(());
            }
        }
        while self.dom.tag(*self.stack.last().unwrap()) != tg {
            self.pop();
        }
        self.pop();
        Ok(())
    }
    fn start_tag(&mut self) -> R<()> {
        let (name, k) = self.tag_name(self.i + 1)?;
        self.i = k;
        if self.root_closed {
            self.read_attrs()?;
            return Ok(());
        }
        let tg = self.dom.tag_id(&name);
        self.auto_close(tg);
        self.check_implied(tg)?;
        let (attrs, selfclose, ok) = self.read_attrs()?;
        if !ok {
            return Ok(());
        }
        let mut discard = false;
        if !self.stack.is_empty() && tg == t::HTML {
            discard = true;
            self.depth += 1;
        }
        if self.stack.len() != 1 && tg == t::HEAD {
            discard = true;
            self.depth += 1;
        }
        if tg == t::BODY {
            for &e in &self.stack {
                if self.dom.tag(e) == t::BODY {
                    discard = true;
                    self.depth += 1;
                }
            }
        }
        if !discard {
            self.push(tg, attrs)?;
        }
        let Some(top) = self.cur_tag() else { return Ok(()) };
        if selfclose {
            self.pop();
            return Ok(());
        }
        if bit(VOID, top) {
            self.pop();
        }
        Ok(())
    }
    fn raw_content(&mut self, tg: u16) -> R<bool> {
        let b = self.b;
        let n = b.len();
        let k = if tg == t::SCRIPT {
            find_script_end(b, self.i)
        } else {
            let name = self.dom.tag_str(*self.stack.last().unwrap());
            find_end_tag(b, self.i, name.as_bytes())
        };
        if k == self.i {
            return Ok(false);
        }
        let _ = n;
        let txt = &self.s[self.i..k];
        self.i = k;
        if tg == t::TEXTAREA || tg == t::TITLE {
            let d = decode_text(txt, false);
            self.add_text(&d);
        } else {
            self.add_text(txt);
        }
        Ok(true)
    }
}
fn eq_ci_at(b: &[u8], i: usize, pat: &[u8]) -> bool {
    b.len() >= i + pat.len() && b[i..i + pat.len()].eq_ignore_ascii_case(pat)
}
fn find_end_tag(b: &[u8], from: usize, name: &[u8]) -> usize {
    let n = b.len();
    let mut k = from;
    while k < n {
        match memchr::memchr(b'<', &b[k..]) {
            None => return n,
            Some(x) => {
                let a = k + x;
                if b.len() > a + 1 && b[a + 1] == b'/' && eq_ci_at(b, a + 2, name) {
                    let e = a + 2 + name.len();
                    if e >= n || is_ws(b[e]) || b[e] == b'/' || b[e] == b'>' {
                        return a;
                    }
                }
                k = a + 1;
            }
        }
    }
    n
}
fn find_script_end(b: &[u8], from: usize) -> usize {
    let n = b.len();
    let at_end = |i: usize| -> bool {
        if b.len() > i + 1 && b[i] == b'<' && b[i + 1] == b'/' && eq_ci_at(b, i + 2, b"script") {
            let e = i + 8;
            return e >= n || is_ws(b[e]) || b[e] == b'/' || b[e] == b'>';
        }
        false
    };
    let mut i = from;
    let mut state = 0u8;
    while i < n {
        match memchr::memchr2(b'<', b'-', &b[i..]) {
            None => return n,
            Some(x) => i += x,
        }
        match state {
            0 => {
                if at_end(i) {
                    return i;
                }
                if b[i..].starts_with(b"<!--") {
                    state = 1;
                    i += 4;
                } else {
                    i += 1;
                }
            }
            1 => {
                if b[i..].starts_with(b"-->") {
                    state = 0;
                    i += 3;
                    continue;
                }
                if at_end(i) {
                    return i;
                }
                if eq_ci_at(b, i, b"<script") && (i + 7 >= n || is_ws(b[i + 7]) || b[i + 7] == b'/' || b[i + 7] == b'>') {
                    state = 2;
                    i += 7;
                    continue;
                }
                i += 1;
            }
            _ => {
                if b[i..].starts_with(b"-->") {
                    state = 0;
                    i += 3;
                    continue;
                }
                if at_end(i) {
                    state = 1;
                    i += 9;
                    continue;
                }
                i += 1;
            }
        }
    }
    n
}
#[allow(dead_code)]
fn _u(_: Bail) {}

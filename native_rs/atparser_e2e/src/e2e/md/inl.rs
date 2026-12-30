// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-FileCopyrightText: Copyright (c) 2020 ExecutableBookProject
// SPDX-FileCopyrightText: Copyright (c) 2014 Vitaly Puzrin, Alex Kocharin
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0 AND MIT
// Ported from markdown-it-py (MIT, (c) ExecutableBookProject), a port of markdown-it (MIT, (c) Vitaly Puzrin, Alex Kocharin). See THIRD_PARTY_NOTICES.
use super::full::Tok;
use super::mdu::*;
use super::rg;
use crate::bail;
use crate::structure::re::Mode;
use crate::util::R;

#[derive(Clone)]
struct Delim {
    marker: char,
    length: i64,
    token: usize,
    end: i64,
    open: bool,
    close: bool,
}
pub struct Env<'a> {
    pub refs: &'a [(String, (String, String))],
    pub has_refs: bool,
}
struct St<'a> {
    src: Vec<char>,
    env: &'a Env<'a>,
    toks: Vec<Tok>,
    pos: usize,
    pos_max: usize,
    level: i64,
    pending: String,
    pending_level: i64,
    cache: std::collections::HashMap<usize, usize>,
    lists: Vec<Vec<Delim>>,
    cur: usize,
    prev: Vec<usize>,
    order: Vec<usize>,
    backticks: Option<std::collections::HashMap<usize, usize>>,
}
const TERM: &str = "\n!#$%&*+-:<=>@[\\]^_`{}~";

fn tk(ty: &'static str, tag: &'static str, nesting: i8) -> Tok {
    Tok { ty, tag, nesting, ..Default::default() }
}
impl<'a> St<'a> {
    fn new(src: &str, env: &'a Env<'a>) -> St<'a> {
        let v: Vec<char> = src.chars().collect();
        let n = v.len();
        St { src: v, env, toks: vec![], pos: 0, pos_max: n, level: 0, pending: String::new(), pending_level: 0, cache: Default::default(), lists: vec![vec![]], cur: 0, prev: vec![], order: vec![], backticks: None }
    }
    fn push_pending(&mut self) {
        let mut t = tk("text", "", 0);
        t.content = std::mem::take(&mut self.pending);
        t.level = self.pending_level;
        self.toks.push(t);
    }
    fn push(&mut self, ty: &'static str, tag: &'static str, nesting: i8) -> usize {
        if !self.pending.is_empty() {
            self.push_pending();
        }
        let mut t = tk(ty, tag, nesting);
        if nesting < 0 {
            self.level -= 1;
            self.cur = self.prev.pop().unwrap_or(0);
        }
        t.level = self.level;
        if nesting > 0 {
            self.level += 1;
            self.prev.push(self.cur);
            self.lists.push(vec![]);
            self.cur = self.lists.len() - 1;
            self.order.push(self.cur);
        }
        self.pending_level = self.level;
        self.toks.push(t);
        self.toks.len() - 1
    }
    fn scan_delims(&self, start: usize, can_split: bool) -> (bool, bool, usize) {
        let marker = self.src[start];
        let last = if start > 0 { self.src[start - 1] } else { ' ' };
        let mut pos = start;
        while pos < self.pos_max && self.src[pos] == marker {
            pos += 1;
        }
        let count = pos - start;
        let next = if pos < self.pos_max { self.src[pos] } else { ' ' };
        let (lp, np) = (is_punct(last), is_punct(next));
        let (lw, nw) = (is_white(last), is_white(next));
        let left = !(nw || (np && !(lw || lp)));
        let right = !(lw || (lp && !(nw || np)));
        (left && (can_split || !right || lp), right && (can_split || !left || np), count)
    }

    fn rule(&mut self, r: usize, silent: bool) -> R<bool> {
        match r {
            0 => Ok(self.text(silent)),
            1 => Ok(self.newline(silent)),
            2 => Ok(self.escape(silent)),
            3 => Ok(self.backtick(silent)),
            4 => Ok(self.strike(silent)),
            5 => Ok(self.emph(silent)),
            6 => self.link(silent),
            7 => self.image(silent),
            8 => self.autolink(silent),
            9 => self.html_inline(silent),
            10 => Ok(self.entity_rule(silent)),
            _ => Ok(false),
        }
    }
    fn text(&mut self, silent: bool) -> bool {
        let mut p = self.pos;
        let n = self.src.len();
        while p < n && !TERM.contains(self.src[p]) {
            p += 1;
        }
        let pos = if p < n { p } else { self.pos_max };
        if pos == self.pos {
            return false;
        }
        if !silent {
            let end = pos.min(n);
            let s: String = self.src[self.pos..end].iter().collect();
            self.pending.push_str(&s);
        }
        self.pos = pos;
        true
    }
    fn newline(&mut self, silent: bool) -> bool {
        let mut pos = self.pos;
        if self.src[pos] != '\n' {
            return false;
        }
        if !silent {
            let pc: Vec<char> = self.pending.chars().collect();
            let pmax = pc.len() as i64 - 1;
            if pmax >= 0 && pc[pmax as usize] == ' ' {
                if pmax >= 1 && pc[(pmax - 1) as usize] == ' ' {
                    let mut ws = pmax - 1;
                    while ws >= 1 && pc[(ws - 1) as usize] == ' ' {
                        ws -= 1;
                    }
                    self.pending = pc[..ws as usize].iter().collect();
                    self.push("hardbreak", "br", 0);
                } else {
                    self.pending = pc[..pc.len() - 1].iter().collect();
                    self.push("softbreak", "br", 0);
                }
            } else {
                self.push("softbreak", "br", 0);
            }
        }
        pos += 1;
        while pos < self.pos_max && (self.src[pos] == ' ' || self.src[pos] == '\t') {
            pos += 1;
        }
        self.pos = pos;
        true
    }
    fn escape(&mut self, silent: bool) -> bool {
        let mut pos = self.pos;
        if self.src[pos] != '\\' {
            return false;
        }
        pos += 1;
        if pos >= self.pos_max {
            return false;
        }
        let c1 = self.src[pos];
        if c1 == '\n' {
            if !silent {
                self.push("hardbreak", "br", 0);
            }
            pos += 1;
            while pos < self.pos_max && (self.src[pos] == ' ' || self.src[pos] == '\t') {
                pos += 1;
            }
            self.pos = pos;
            return true;
        }
        let esc = "!\"#$%&'()*+,-./:;<=>?@[\\]^_`{|}~";
        if !silent {
            let k = self.push("text_special", "", 0);
            self.toks[k].content = if esc.contains(c1) { c1.to_string() } else { format!("\\{}", c1) };
        }
        self.pos = pos + 1;
        true
    }
    fn backtick(&mut self, silent: bool) -> bool {
        let start = self.pos;
        if self.src[start] != '`' {
            return false;
        }
        let max = self.pos_max;
        let mut pos = start + 1;
        while pos < max && self.src[pos] == '`' {
            pos += 1;
        }
        let ol = pos - start;
        if self.backticks.is_none() {
            let mut m = std::collections::HashMap::new();
            let n = self.src.len();
            let mut p = 0;
            while p < n {
                if self.src[p] == '`' {
                    let st = p;
                    while p < n && self.src[p] == '`' {
                        p += 1;
                    }
                    m.insert(p - st, st);
                } else {
                    p += 1;
                }
            }
            self.backticks = Some(m);
        }
        let ok = self.backticks.as_ref().unwrap().get(&ol).map_or(false, |&v| v >= pos);
        if ok {
            let n = self.src.len();
            let mut match_end = pos;
            loop {
                let mut ms = match_end;
                while ms < n && self.src[ms] != '`' {
                    ms += 1;
                }
                if ms >= n || ms >= max {
                    break;
                }
                match_end = ms + 1;
                while match_end < n && self.src[match_end] == '`' {
                    match_end += 1;
                }
                if match_end > max {
                    break;
                }
                if match_end - ms == ol {
                    if !silent {
                        let k = self.push("code_inline", "code", 0);
                        let mut c: String = self.src[pos..ms].iter().collect::<String>().replace('\n', " ");
                        if c.starts_with(' ') && c.ends_with(' ') && c.chars().any(|x| x != ' ') {
                            c = c[1..c.len() - 1].to_string();
                        }
                        self.toks[k].content = c;
                        self.toks[k].markup = "`".repeat(ol);
                    }
                    self.pos = match_end;
                    return true;
                }
            }
        }
        if !silent {
            self.pending.push_str(&"`".repeat(ol));
        }
        self.pos = pos;
        true
    }
    fn strike(&mut self, silent: bool) -> bool {
        let start = self.pos;
        let ch = self.src[start];
        if silent || ch != '~' {
            return false;
        }
        let (o, c, len) = self.scan_delims(start, true);
        let mut length = len;
        if length < 2 {
            return false;
        }
        if length % 2 == 1 {
            let k = self.push("text", "", 0);
            self.toks[k].content = "~".to_string();
            length -= 1;
        }
        let mut i = 0;
        while i < length {
            let k = self.push("text", "", 0);
            self.toks[k].content = "~~".to_string();
            let d = Delim { marker: '~', length: 0, token: self.toks.len() - 1, end: -1, open: o, close: c };
            let _ = k;
            self.lists[self.cur].push(d);
            i += 2;
        }
        self.pos += len;
        true
    }
    fn emph(&mut self, silent: bool) -> bool {
        let start = self.pos;
        let marker = self.src[start];
        if silent || (marker != '_' && marker != '*') {
            return false;
        }
        let (o, c, len) = self.scan_delims(start, marker == '*');
        for _ in 0..len {
            let k = self.push("text", "", 0);
            self.toks[k].content = marker.to_string();
            let d = Delim { marker, length: len as i64, token: self.toks.len() - 1, end: -1, open: o, close: c };
            self.lists[self.cur].push(d);
        }
        self.pos += len;
        true
    }
    fn entity_rule(&mut self, silent: bool) -> bool {
        let pos = self.pos;
        if self.src[pos] != '&' || pos + 1 >= self.pos_max {
            return false;
        }
        let n = self.src.len();
        if self.src[pos + 1] == '#' {
            let mut j = pos + 2;
            let hex = j < n && (self.src[j] == 'x' || self.src[j] == 'X');
            let st;
            if hex {
                j += 1;
                st = j;
                while j < n && self.src[j].is_ascii_hexdigit() && j - st < 6 {
                    j += 1;
                }
                if j == st {
                    return false;
                }
            } else {
                st = j;
                while j < n && self.src[j].is_ascii_digit() && j - st < 7 {
                    j += 1;
                }
                if j == st {
                    return false;
                }
            }
            if j >= n || self.src[j] != ';' {
                return false;
            }
            if !silent {
                let d: String = self.src[st..j].iter().collect();
                let code = if hex { u32::from_str_radix(&d, 16).unwrap_or(0xFFFD) } else { d.parse::<u32>().unwrap_or(0xFFFD) };
                let k = self.push("text_special", "", 0);
                self.toks[k].content = if valid_code(code) { char::from_u32(code).unwrap_or('\u{FFFD}').to_string() } else { "\u{FFFD}".to_string() };
            }
            self.pos = j + 1;
            return true;
        }
        let mut j = pos + 1;
        if j < n && self.src[j].is_ascii_alphabetic() {
            j += 1;
            let st = j;
            while j < n && self.src[j].is_ascii_alphanumeric() && j - st < 31 {
                j += 1;
            }
            if j > st && j < n && self.src[j] == ';' {
                let name: String = self.src[pos + 1..j].iter().collect();
                if let Some(v) = entity(&name) {
                    if !silent {
                        let k = self.push("text_special", "", 0);
                        self.toks[k].content = v.to_string();
                    }
                    self.pos = j + 1;
                    return true;
                }
            }
        }
        false
    }
    fn autolink(&mut self, silent: bool) -> R<bool> {
        let mut pos = self.pos;
        if self.src[pos] != '<' {
            return Ok(false);
        }
        let start = pos;
        loop {
            pos += 1;
            if pos >= self.pos_max {
                return Ok(false);
            }
            let ch = self.src[pos];
            if ch == '<' {
                return Ok(false);
            }
            if ch == '>' {
                break;
            }
        }
        let url: String = self.src[start + 1..pos].iter().collect();
        let re1 = rg::get(r"^([a-zA-Z][a-zA-Z0-9+.\-]{1,31}):([^<>\x00-\x20]*)$", 0)?;
        let uc: Vec<char> = url.chars().collect();
        let is_url = rg::exec(&re1, &uc, 0, Mode::Search, false)?.is_some();
        let re2 = rg::get(r"^([a-zA-Z0-9.!#$%&'*+\/=?^_`{|}~-]+@[a-zA-Z0-9](?:[a-zA-Z0-9-]{0,61}[a-zA-Z0-9])?(?:\.[a-zA-Z0-9](?:[a-zA-Z0-9-]{0,61}[a-zA-Z0-9])?)*)$", 0)?;
        let is_mail = !is_url && rg::exec(&re2, &uc, 0, Mode::Search, false)?.is_some();
        if !is_url && !is_mail {
            return Ok(false);
        }
        let full = if is_mail { normalize_link(&format!("mailto:{}", url))? } else { normalize_link(&url)? };
        if !validate_link(&full) {
            return Ok(false);
        }
        if !silent {
            let k = self.push("link_open", "a", 1);
            self.toks[k].attrs = vec![("href".into(), full)];
            self.toks[k].markup = "autolink".into();
            let k = self.push("text", "", 0);
            self.toks[k].content = super::mdurl::normalize_link_text(&url);
            let k = self.push("link_close", "a", -1);
            self.toks[k].markup = "autolink".into();
        }
        self.pos += uc.len() + 2;
        Ok(true)
    }
    fn html_inline(&mut self, silent: bool) -> R<bool> {
        let pos = self.pos;
        let max = self.pos_max;
        if self.src[pos] != '<' || pos + 2 >= max {
            return Ok(false);
        }
        let ch = self.src[pos + 1];
        if ch != '!' && ch != '?' && ch != '/' && !ch.is_ascii_alphabetic() {
            return Ok(false);
        }
        let n = self.src.len();
        let last_of = |s: &St, t: &str| -> i64 {
            let tc: Vec<char> = t.chars().collect();
            let mut i = n as i64 - tc.len() as i64;
            while i >= 0 {
                if s.src[i as usize..i as usize + tc.len()] == tc[..] {
                    return i;
                }
                i -= 1;
            }
            -1
        };
        let sw = |s: &St, t: &str| -> bool { t.chars().enumerate().all(|(k, c)| pos + k < n && s.src[pos + k] == c) };
        let p = pos as i64;
        if sw(self, "<!--") {
            if last_of(self, ">") < p + 4 {
                return Ok(false);
            }
            if !sw(self, "<!-->") && !sw(self, "<!--->") && last_of(self, "-->") < p + 4 {
                return Ok(false);
            }
        } else if sw(self, "<![CDATA[") {
            if last_of(self, "]]>") < p + 9 {
                return Ok(false);
            }
        } else if ch == '?' {
            if last_of(self, "?>") < p + 2 {
                return Ok(false);
            }
        } else if ch == '!' {
            if last_of(self, ">") < p + 3 {
                return Ok(false);
            }
        } else if last_of(self, ">") < p + 2 {
            return Ok(false);
        }
        let re = rg::get(HTML_TAG, 0)?;
        let m = match rg::exec(&re, &self.src, pos, Mode::Match, false)? {
            Some(m) => m,
            None => return Ok(false),
        };
        let end = m[1] as usize;
        if !silent {
            let k = self.push("html_inline", "", 0);
            self.toks[k].content = self.src[pos..end].iter().collect();
        }
        self.pos = end;
        Ok(true)
    }

    fn skip_token(&mut self) -> R<()> {
        let pos = self.pos;
        if let Some(&c) = self.cache.get(&pos) {
            self.pos = c;
            return Ok(());
        }
        let mut ok = false;
        if self.level < 20 {
            for r in 0..11 {
                self.level += 1;
                let o = self.rule(r, true);
                self.level -= 1;
                if o? {
                    ok = true;
                    if self.pos <= pos {
                        bail!("md: inline rule did not advance");
                    }
                    break;
                }
            }
        } else {
            self.pos = self.pos_max;
        }
        if !ok {
            self.pos += 1;
        }
        self.cache.insert(pos, self.pos);
        Ok(())
    }
    fn parse_label(&mut self, start: usize, disable_nested: bool) -> R<i64> {
        let old = self.pos;
        let mut found = false;
        self.pos = start + 1;
        let mut level = 1;
        while self.pos < self.pos_max {
            let marker = self.src[self.pos];
            if marker == ']' {
                level -= 1;
                if level == 0 {
                    found = true;
                    break;
                }
            }
            let prev = self.pos;
            self.skip_token()?;
            if marker == '[' {
                if prev == self.pos - 1 {
                    level += 1;
                } else if disable_nested {
                    self.pos = old;
                    return Ok(-1);
                }
            }
        }
        let r = if found { self.pos as i64 } else { -1 };
        self.pos = old;
        Ok(r)
    }
    fn skip_ws_nl(&self, mut pos: usize, max: usize) -> usize {
        while pos < max {
            let c = self.src[pos];
            if c != ' ' && c != '\t' && c != '\n' {
                break;
            }
            pos += 1;
        }
        pos
    }
    fn lookup_ref(&self, label: &str) -> Option<(String, String)> {
        let k = norm_ref(label);
        self.env.refs.iter().find(|r| r.0 == k).map(|r| r.1.clone())
    }
    fn link(&mut self, silent: bool) -> R<bool> {
        let (mut href, mut title) = (String::new(), String::new());
        let mut label: Option<String> = None;
        let old_pos = self.pos;
        let max = self.pos_max;
        let mut parse_ref = true;
        if self.src[self.pos] != '[' {
            return Ok(false);
        }
        let label_start = self.pos + 1;
        let label_end = self.parse_label(self.pos, true)?;
        if label_end < 0 {
            return Ok(false);
        }
        let label_end = label_end as usize;
        let mut pos = label_end + 1;
        if pos < max && self.src[pos] == '(' {
            parse_ref = false;
            pos += 1;
            pos = self.skip_ws_nl(pos, max);
            if pos >= max {
                return Ok(false);
            }
            let mut start = pos;
            let d = parse_dest(&self.src, pos, self.pos_max);
            if let Some((dp, ds)) = d {
                href = normalize_link(&ds)?;
                if validate_link(&href) {
                    pos = dp;
                } else {
                    href = String::new();
                }
                start = pos;
                pos = self.skip_ws_nl(pos, max);
                let t = parse_title(&self.src, pos, self.pos_max);
                if pos < max && start != pos && t.ok {
                    title = t.s;
                    pos = t.pos;
                    pos = self.skip_ws_nl(pos, max);
                }
            }
            if pos >= max || self.src[pos] != ')' {
                parse_ref = true;
            }
            pos += 1;
        }
        if parse_ref {
            if !self.env.has_refs {
                return Ok(false);
            }
            if pos < max && self.src[pos] == '[' {
                let start = pos + 1;
                let p2 = self.parse_label(pos, false)?;
                if p2 >= 0 {
                    label = Some(self.src[start..p2 as usize].iter().collect());
                    pos = p2 as usize + 1;
                } else {
                    pos = label_end + 1;
                }
            } else {
                pos = label_end + 1;
            }
            let lb = match label {
                Some(l) if !l.is_empty() => l,
                _ => self.src[label_start..label_end].iter().collect(),
            };
            match self.lookup_ref(&lb) {
                Some((h, t)) => {
                    href = h;
                    title = t;
                }
                None => {
                    self.pos = old_pos;
                    return Ok(false);
                }
            }
        }
        if !silent {
            self.pos = label_start;
            self.pos_max = label_end;
            let k = self.push("link_open", "a", 1);
            self.toks[k].attrs = vec![("href".into(), href)];
            if !title.is_empty() {
                self.toks[k].attr_set("title", &title);
            }
            self.tokenize()?;
            self.push("link_close", "a", -1);
        }
        self.pos = pos;
        self.pos_max = max;
        Ok(true)
    }
    fn image(&mut self, silent: bool) -> R<bool> {
        let mut label: Option<String> = None;
        let mut href = String::new();
        let old_pos = self.pos;
        let max = self.pos_max;
        if self.src[self.pos] != '!' {
            return Ok(false);
        }
        if self.pos + 1 < self.pos_max && self.src[self.pos + 1] != '[' {
            return Ok(false);
        }
        let label_start = self.pos + 2;
        let label_end = self.parse_label(self.pos + 1, false)?;
        if label_end < 0 {
            return Ok(false);
        }
        let label_end = label_end as usize;
        let mut pos = label_end + 1;
        let mut title = String::new();
        if pos < max && self.src[pos] == '(' {
            pos += 1;
            pos = self.skip_ws_nl(pos, max);
            if pos >= max {
                return Ok(false);
            }
            let d = parse_dest(&self.src, pos, self.pos_max);
            if let Some((dp, ds)) = d {
                href = normalize_link(&ds)?;
                if validate_link(&href) {
                    pos = dp;
                } else {
                    href = String::new();
                }
            }
            let start = pos;
            pos = self.skip_ws_nl(pos, max);
            let t = parse_title(&self.src, pos, self.pos_max);
            if pos < max && start != pos && t.ok {
                title = t.s;
                pos = t.pos;
                pos = self.skip_ws_nl(pos, max);
            }
            if pos >= max || self.src[pos] != ')' {
                self.pos = old_pos;
                return Ok(false);
            }
            pos += 1;
        } else {
            if !self.env.has_refs {
                return Ok(false);
            }
            if pos < max && self.src[pos] == '[' {
                let start = pos + 1;
                let p2 = self.parse_label(pos, false)?;
                if p2 >= 0 {
                    label = Some(self.src[start..p2 as usize].iter().collect());
                    pos = p2 as usize + 1;
                } else {
                    pos = label_end + 1;
                }
            } else {
                pos = label_end + 1;
            }
            let lb = match label {
                Some(l) if !l.is_empty() => l,
                _ => self.src[label_start..label_end].iter().collect(),
            };
            match self.lookup_ref(&lb) {
                Some((h, t)) => {
                    href = h;
                    title = t;
                }
                None => {
                    self.pos = old_pos;
                    return Ok(false);
                }
            }
        }
        if !silent {
            let content: String = self.src[label_start..label_end].iter().collect();
            let children = parse_inline(&content, self.env)?;
            let k = self.push("image", "img", 0);
            self.toks[k].attrs = vec![("src".into(), href), ("alt".into(), String::new())];
            self.toks[k].children = children;
            self.toks[k].content = content;
            if !title.is_empty() {
                self.toks[k].attr_set("title", &title);
            }
        }
        self.pos = pos;
        self.pos_max = max;
        Ok(true)
    }

    fn tokenize(&mut self) -> R<()> {
        let end = self.pos_max;
        while self.pos < end {
            let pos = self.pos;
            let mut ok = false;
            if self.level < 20 {
                for r in 0..11 {
                    if self.rule(r, false)? {
                        ok = true;
                        if self.pos <= pos {
                            bail!("md: inline rule did not advance");
                        }
                        break;
                    }
                }
            }
            if ok {
                if self.pos >= end {
                    break;
                }
                continue;
            }
            self.pending.push(self.src[self.pos]);
            self.pos += 1;
        }
        if !self.pending.is_empty() {
            self.push_pending();
        }
        Ok(())
    }
    fn balance(&mut self) {
        let order: Vec<usize> = std::iter::once(0).chain(self.order.iter().copied()).collect();
        for li in order {
            let mut d = std::mem::take(&mut self.lists[li]);
            process_delims(&mut d);
            self.lists[li] = d;
        }
    }
    fn post_strike(&mut self) {
        let order: Vec<usize> = std::iter::once(0).chain(self.order.iter().copied()).collect();
        for li in order {
            let d = self.lists[li].clone();
            let mut lone: Vec<usize> = vec![];
            for sd in d.iter() {
                if sd.marker != '~' || sd.end == -1 {
                    continue;
                }
                let ed = &d[sd.end as usize];
                let markup = self.toks[sd.token].content.clone();
                let t = &mut self.toks[sd.token];
                t.ty = "s_open";
                t.tag = "s";
                t.nesting = 1;
                t.markup = markup.clone();
                t.content.clear();
                let t = &mut self.toks[ed.token];
                t.ty = "s_close";
                t.tag = "s";
                t.nesting = -1;
                t.markup = markup;
                t.content.clear();
                if ed.token >= 1 && self.toks[ed.token - 1].ty == "text" && self.toks[ed.token - 1].content == "~" {
                    lone.push(ed.token - 1);
                }
            }
            while let Some(i) = lone.pop() {
                let mut j = i + 1;
                while j < self.toks.len() && self.toks[j].ty == "s_close" {
                    j += 1;
                }
                j -= 1;
                if i != j {
                    self.toks.swap(i, j);
                }
            }
        }
    }
    fn post_emph(&mut self) {
        let order: Vec<usize> = std::iter::once(0).chain(self.order.iter().copied()).collect();
        for li in order {
            let d = self.lists[li].clone();
            let mut i = d.len() as i64 - 1;
            while i >= 0 {
                let sd = &d[i as usize];
                if (sd.marker != '_' && sd.marker != '*') || sd.end == -1 {
                    i -= 1;
                    continue;
                }
                let ed = &d[sd.end as usize];
                let strong = i > 0
                    && d[(i - 1) as usize].end == sd.end + 1
                    && d[(i - 1) as usize].marker == sd.marker
                    && d[(i - 1) as usize].token + 1 == sd.token
                    && d[(sd.end + 1) as usize].token == ed.token + 1;
                let ch = sd.marker.to_string();
                let (ty_o, ty_c, tag) = if strong { ("strong_open", "strong_close", "strong") } else { ("em_open", "em_close", "em") };
                let markup = if strong { ch.repeat(2) } else { ch };
                let t = &mut self.toks[sd.token];
                t.ty = ty_o;
                t.tag = tag;
                t.nesting = 1;
                t.markup = markup.clone();
                t.content.clear();
                let t = &mut self.toks[ed.token];
                t.ty = ty_c;
                t.tag = tag;
                t.nesting = -1;
                t.markup = markup;
                t.content.clear();
                if strong {
                    self.toks[d[(i - 1) as usize].token].content.clear();
                    self.toks[d[(sd.end + 1) as usize].token].content.clear();
                    i -= 1;
                }
                i -= 1;
            }
        }
    }
    fn fragments_join(&mut self) {
        let mut level = 0i64;
        let max = self.toks.len();
        let (mut curr, mut last) = (0usize, 0usize);
        let mut out: Vec<Tok> = Vec::with_capacity(max);
        let _ = &mut last;
        while curr < max {
            if self.toks[curr].nesting < 0 {
                level -= 1;
            }
            self.toks[curr].level = level;
            if self.toks[curr].nesting > 0 {
                level += 1;
            }
            if self.toks[curr].ty == "text" && curr + 1 < max && self.toks[curr + 1].ty == "text" {
                let mut parts = String::new();
                parts.push_str(&self.toks[curr].content);
                curr += 1;
                while curr < max && self.toks[curr].ty == "text" {
                    parts.push_str(&self.toks[curr].content);
                    curr += 1;
                }
                let mut merged = self.toks[curr - 1].clone();
                merged.content = parts;
                merged.level = level;
                out.push(merged);
                continue;
            }
            out.push(self.toks[curr].clone());
            curr += 1;
        }
        self.toks = out;
    }
}
fn process_delims(d: &mut Vec<Delim>) {
    if d.is_empty() {
        return;
    }
    let mut bottoms: Vec<(char, [i64; 6])> = vec![];
    let max = d.len();
    let mut header = 0usize;
    let mut last_tok: i64 = -2;
    let mut jumps: Vec<i64> = vec![];
    let mut ci = 0usize;
    while ci < max {
        jumps.push(0);
        let (cm, ct) = (d[ci].marker, d[ci].token as i64);
        if d[header].marker != cm || last_tok != ct - 1 {
            header = ci;
        }
        last_tok = ct;
        if !d[ci].close {
            ci += 1;
            continue;
        }
        let bi = match bottoms.iter().position(|b| b.0 == cm) {
            Some(i) => i,
            None => {
                bottoms.push((cm, [-1; 6]));
                bottoms.len() - 1
            }
        };
        let slot = (if d[ci].open { 3 } else { 0 }) + (d[ci].length % 3) as usize;
        let min_opener = bottoms[bi].1[slot];
        let mut oi = header as i64 - jumps[header] - 1;
        let mut new_min = oi;
        while oi > min_opener {
            let ou = oi as usize;
            if d[ou].marker != cm {
                oi -= jumps[ou] + 1;
                continue;
            }
            if d[ou].open && d[ou].end < 0 {
                let mut odd = false;
                if (d[ou].close || d[ci].open) && ((d[ou].length + d[ci].length) % 3 == 0) && (d[ou].length % 3 != 0 || d[ci].length % 3 != 0) {
                    odd = true;
                }
                if !odd {
                    let last_jump = if oi > 0 && !d[ou - 1].open { jumps[ou - 1] + 1 } else { 0 };
                    jumps[ci] = ci as i64 - oi + last_jump;
                    jumps[ou] = last_jump;
                    d[ci].open = false;
                    d[ou].end = ci as i64;
                    d[ou].close = false;
                    new_min = -1;
                    last_tok = -2;
                    break;
                }
            }
            oi -= jumps[ou] + 1;
        }
        if new_min != -1 {
            bottoms[bi].1[(if d[ci].open { 3 } else { 0 }) + (d[ci].length % 3) as usize] = new_min;
        }
        ci += 1;
    }
}

const HTML_TAG: &str = concat!(
    r#"(?:<[A-Za-z][A-Za-z0-9\-]*(?:\s+[a-zA-Z_:][a-zA-Z0-9:._-]*(?:\s*=\s*(?:[^"'=<>`\x00-\x20]+|'[^']*'|"[^"]*"))?)*\s*\/?>"#,
    r#"|<\/[A-Za-z][A-Za-z0-9\-]*\s*>"#,
    r#"|<!---?>|<!--(?:[^-]|-[^-]|--[^>])*-->"#,
    r#"|<[?][\s\S]*?[?]>"#,
    r#"|<![A-Za-z][^>]*>"#,
    r#"|<!\[CDATA\[[\s\S]*?\]\]>)"#
);

fn parse_dest(s: &[char], mut pos: usize, max: usize) -> Option<(usize, String)> {
    let start = pos;
    if pos < s.len() && s[pos] == '<' {
        pos += 1;
        while pos < max {
            let c = s[pos];
            if c == '\n' || c == '<' {
                return None;
            }
            if c == '>' {
                let t: String = s[start + 1..pos].iter().collect();
                return Some((pos + 1, unescape_all(&t)));
            }
            if c == '\\' && pos + 1 < max {
                pos += 2;
                continue;
            }
            pos += 1;
        }
        return None;
    }
    let mut level = 0;
    while pos < max {
        let c = s[pos];
        if c == ' ' || (c as u32) < 0x20 || c as u32 == 0x7f {
            break;
        }
        if c == '\\' && pos + 1 < max {
            if s[pos + 1] == ' ' {
                break;
            }
            pos += 2;
            continue;
        }
        if c == '(' {
            level += 1;
            if level > 32 {
                return None;
            }
        }
        if c == ')' {
            if level == 0 {
                break;
            }
            level -= 1;
        }
        pos += 1;
    }
    if start == pos || level != 0 {
        return None;
    }
    let t: String = s[start..pos].iter().collect();
    Some((pos, unescape_all(&t)))
}
struct Title {
    ok: bool,
    pos: usize,
    s: String,
}
fn parse_title(s: &[char], start: usize, max: usize) -> Title {
    let mut st = Title { ok: false, pos: 0, s: String::new() };
    let mut pos = start;
    let mut start = start;
    if pos >= max {
        return st;
    }
    let mut marker = s[pos];
    if marker != '"' && marker != '\'' && marker != '(' {
        return st;
    }
    start += 1;
    pos += 1;
    if marker == '(' {
        marker = ')';
    }
    while pos < max {
        let c = s[pos];
        if c == marker {
            st.pos = pos + 1;
            st.s = unescape_all(&s[start..pos].iter().collect::<String>());
            st.ok = true;
            return st;
        } else if c == '(' && marker == ')' {
            return st;
        } else if c == '\\' && pos + 1 < max {
            pos += 1;
        }
        pos += 1;
    }
    st
}

pub fn parse_inline(src: &str, env: &Env) -> R<Vec<Tok>> {
    let mut st = St::new(src, env);
    st.tokenize()?;
    st.balance();
    st.post_strike();
    st.post_emph();
    st.fragments_join();
    Ok(st.toks)
}

fn join_text(toks: Vec<Tok>) -> Vec<Tok> {
    let mut out: Vec<Tok> = vec![];
    for mut t in toks {
        if t.ty == "text_special" {
            t.ty = "text";
        }
        if !t.children.is_empty() {
            let ch = std::mem::take(&mut t.children);
            t.children = join_text(ch);
        }
        if t.ty == "text" {
            if let Some(l) = out.last_mut() {
                if l.ty == "text" {
                    l.content.push_str(&t.content);
                    continue;
                }
            }
        }
        out.push(t);
    }
    out
}

fn attrs_s(t: &Tok) -> String {
    let mut r = String::new();
    for (k, v) in &t.attrs {
        r.push(' ');
        r.push_str(&escape_html(k));
        r.push_str("=\"");
        r.push_str(&escape_html(v));
        r.push('"');
    }
    r
}
fn render_token(toks: &[Tok], i: usize) -> String {
    let t = &toks[i];
    if t.hidden {
        return String::new();
    }
    let mut r = String::new();
    if t.block && t.nesting != -1 && i > 0 && toks[i - 1].hidden {
        r.push('\n');
    }
    r.push_str(if t.nesting == -1 { "</" } else { "<" });
    r.push_str(t.tag);
    r.push_str(&attrs_s(t));
    if t.nesting == 0 {
        r.push_str(" /");
    }
    let mut need_lf = false;
    if t.block {
        need_lf = true;
        if t.nesting == 1 && i + 1 < toks.len() {
            let n = &toks[i + 1];
            if n.ty == "inline" || n.hidden {
                need_lf = false;
            } else if n.nesting == -1 && n.tag == t.tag {
                need_lf = false;
            }
        }
    }
    r.push_str(if need_lf { ">\n" } else { ">" });
    r
}
fn as_text(toks: &[Tok]) -> String {
    let mut o = String::new();
    for t in toks {
        match t.ty {
            "text" | "code_inline" | "html_inline" | "html_block" => o.push_str(&t.content),
            "image" => o.push_str(&as_text(&t.children)),
            "softbreak" | "hardbreak" => o.push('\n'),
            _ => {}
        }
    }
    o
}
fn render_inline(toks: &mut [Tok]) -> String {
    let mut out = String::new();
    for i in 0..toks.len() {
        match toks[i].ty {
            "code_inline" => {
                out.push_str("<code");
                out.push_str(&attrs_s(&toks[i]));
                out.push('>');
                out.push_str(&escape_html(&toks[i].content));
                out.push_str("</code>");
            }
            "image" => {
                let alt = if toks[i].children.is_empty() { String::new() } else { as_text(&toks[i].children) };
                toks[i].attr_set("alt", &alt);
                out.push_str(&render_token(toks, i));
            }
            "hardbreak" => out.push_str("<br />\n"),
            "softbreak" => out.push('\n'),
            "text" => out.push_str(&escape_html(&toks[i].content)),
            "html_inline" => out.push_str(&toks[i].content),
            _ => out.push_str(&render_token(toks, i)),
        }
    }
    out
}
pub fn render(toks: &mut Vec<Tok>, env: &Env) -> R<String> {
    for t in toks.iter_mut() {
        if t.ty == "inline" {
            let ch = parse_inline(&t.content, env)?;
            t.children = join_text(ch);
        }
    }
    let mut out = String::new();
    for i in 0..toks.len() {
        let ty = toks[i].ty;
        if ty == "inline" {
            if !toks[i].children.is_empty() {
                let mut ch = std::mem::take(&mut toks[i].children);
                out.push_str(&render_inline(&mut ch));
            }
        } else if ty == "code_block" {
            out.push_str("<pre");
            out.push_str(&attrs_s(&toks[i]));
            out.push_str("><code>");
            out.push_str(&escape_html(&toks[i].content));
            out.push_str("</code></pre>\n");
        } else if ty == "fence" {
            let info = super::full::md_trim(&unescape_all(&toks[i].info)).to_string();
            let mut lang = String::new();
            if !info.is_empty() {
                let end = info.find(|c: char| super::full::md_ws_pub(c)).unwrap_or(info.len());
                lang = info[..end].to_string();
            }
            let hl = escape_html(&toks[i].content);
            if info.is_empty() {
                out.push_str("<pre><code");
                out.push_str(&attrs_s(&toks[i]));
                out.push('>');
            } else {
                out.push_str(&format!("<pre><code class=\"{}\">", escape_html(&format!("language-{}", lang))));
            }
            out.push_str(&hl);
            out.push_str("</code></pre>\n");
        } else if ty == "html_block" {
            out.push_str(&toks[i].content);
        } else if ty == "hr" || ty == "paragraph_open" || true {
            out.push_str(&render_token(toks, i));
        }
    }
    Ok(out)
}

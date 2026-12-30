// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-FileCopyrightText: Copyright (c) 2020 ExecutableBookProject
// SPDX-FileCopyrightText: Copyright (c) 2014 Vitaly Puzrin, Alex Kocharin
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0 AND MIT
// Ported from markdown-it-py (MIT, (c) ExecutableBookProject), a port of markdown-it (MIT, (c) Vitaly Puzrin, Alex Kocharin). See THIRD_PARTY_NOTICES.
use crate::bail;
use crate::util::R;

#[derive(Clone, Debug, Default)]
pub struct Tok {
    pub ty: &'static str,
    pub tag: &'static str,
    pub nesting: i8,
    pub markup: String,
    pub a: i64,
    pub b: i64,
    pub level: i64,
    pub hidden: bool,
    pub block: bool,
    pub content: String,
    pub info: String,
    pub attrs: Vec<(String, String)>,
    pub children: Vec<Tok>,
}
impl Tok {
    pub fn attr_set(&mut self, k: &str, v: &str) {
        match self.attrs.iter_mut().find(|e| e.0 == k) {
            Some(e) => e.1 = v.to_string(),
            None => self.attrs.push((k.to_string(), v.to_string())),
        }
    }
}
pub struct Refs(pub Vec<(String, (String, String))>);

#[derive(Clone, Copy, PartialEq, Eq)]
enum Rl {
    Table,
    Code,
    Fence,
    Blockquote,
    Hr,
    List,
    Reference,
    Html,
    Heading,
    LHeading,
    Paragraph,
}
const ALL: &[Rl] = &[Rl::Table, Rl::Code, Rl::Fence, Rl::Blockquote, Rl::Hr, Rl::List, Rl::Reference, Rl::Html, Rl::Heading, Rl::LHeading, Rl::Paragraph];
const T_PARA: &[Rl] = &[Rl::Table, Rl::Fence, Rl::Blockquote, Rl::Hr, Rl::List, Rl::Html, Rl::Heading];
const T_REF: &[Rl] = T_PARA;
const T_BQ: &[Rl] = &[Rl::Fence, Rl::Blockquote, Rl::Hr, Rl::List, Rl::Html, Rl::Heading];
const T_LIST: &[Rl] = &[Rl::Fence, Rl::Blockquote, Rl::Hr];

#[derive(Clone, Copy, PartialEq, Eq)]
enum Parent {
    Root,
    Blockquote,
    List,
    Paragraph,
    Reference,
    Table,
}

pub struct St<'a> {
    src: &'a [u8],
    b: Vec<i64>,
    e: Vec<i64>,
    ts: Vec<i64>,
    sc: Vec<i64>,
    bs: Vec<i64>,
    blk: i64,
    line: i64,
    line_max: i64,
    parent: Parent,
    level: i64,
    list_indent: i64,
    tight: bool,
    pub toks: Vec<Tok>,
    pub refs: Vec<(String, (String, String))>,
}

#[inline]
fn is_str_space(c: u8) -> bool {
    c == b' ' || c == b'\t'
}
pub fn md_ws_pub(c: char) -> bool {
    md_ws(c)
}
fn md_ws(c: char) -> bool {
    matches!(c as u32, 0x09 | 0x0A | 0x0B | 0x0C | 0x0D | 0x20 | 0xA0 | 0x1680 | 0x202F | 0x205F | 0x3000 | 0x2000..=0x200A | 0x2028 | 0x2029)
}
pub fn md_trim(s: &str) -> &str {
    s.trim_matches(md_ws)
}

impl<'a> St<'a> {
    fn new(src: &'a [u8]) -> St<'a> {
        let n = src.len();
        let (mut b, mut e, mut ts, mut sc, mut bs) = (vec![], vec![], vec![], vec![], vec![]);
        let mut start = 0usize;
        while start < n {
            let end = match memchr(b'\n', &src[start..]) {
                Some(p) => start + p,
                None => n,
            };
            let (mut indent, mut offset, mut pos) = (0i64, 0i64, start);
            while pos < end {
                let c = src[pos];
                if !is_str_space(c) {
                    break;
                }
                indent += 1;
                if c == b'\t' {
                    offset += 4 - offset % 4;
                } else {
                    offset += 1;
                }
                pos += 1;
            }
            if pos == end && end == n {
                break;
            }
            b.push(start as i64);
            e.push(end as i64);
            ts.push(indent);
            sc.push(offset);
            bs.push(0);
            start = if end < n { end + 1 } else { n };
        }
        b.push(n as i64);
        e.push(n as i64);
        ts.push(0);
        sc.push(0);
        bs.push(0);
        let line_max = b.len() as i64 - 1;
        St { src, b, e, ts, sc, bs, blk: 0, line: 0, line_max, parent: Parent::Root, level: 0, list_indent: -1, tight: false, toks: vec![], refs: vec![] }
    }
    #[inline]
    fn at(&self, p: i64) -> Option<u8> {
        if p >= 0 && (p as usize) < self.src.len() {
            Some(self.src[p as usize])
        } else {
            None
        }
    }
    #[inline]
    fn is_empty(&self, l: i64) -> bool {
        self.b[l as usize] + self.ts[l as usize] >= self.e[l as usize]
    }
    fn skip_empty(&self, mut f: i64) -> i64 {
        while f < self.line_max {
            if self.b[f as usize] + self.ts[f as usize] < self.e[f as usize] {
                break;
            }
            f += 1;
        }
        f
    }
    fn skip_spaces(&self, mut p: i64) -> i64 {
        while let Some(c) = self.at(p) {
            if !is_str_space(c) {
                break;
            }
            p += 1;
        }
        p
    }
    fn skip_char(&self, mut p: i64, ch: u8) -> i64 {
        while let Some(c) = self.at(p) {
            if c != ch {
                break;
            }
            p += 1;
        }
        p
    }
    #[inline]
    fn is_code_block(&self, l: i64) -> bool {
        self.sc[l as usize] - self.blk >= 4
    }
    fn push(&mut self, ty: &'static str, tag: &'static str, nesting: i8) -> usize {
        let mut t = Tok { ty, tag, nesting, block: true, ..Default::default() };
        if nesting < 0 {
            self.level -= 1;
        }
        t.level = self.level;
        if nesting > 0 {
            self.level += 1;
        }
        self.toks.push(t);
        self.toks.len() - 1
    }
    fn get_lines(&self, begin: i64, end: i64, indent: i64, keep_last_lf: bool) -> String {
        if begin >= end {
            return String::new();
        }
        let mut out: Vec<u8> = vec![];
        let mut line = begin;
        while line < end {
            let lu = line as usize;
            let mut line_indent = 0i64;
            let line_start = self.b[lu];
            let mut first = line_start;
            let last = if line + 1 < end || keep_last_lf { (self.e[lu] + 1).min(self.src.len() as i64) } else { self.e[lu] };
            while first < last && line_indent < indent {
                let ch = self.src[first as usize];
                if is_str_space(ch) {
                    if ch == b'\t' {
                        line_indent += 4 - (line_indent + self.bs[lu]) % 4;
                    } else {
                        line_indent += 1;
                    }
                } else if first - line_start < self.ts[lu] {
                    line_indent += 1;
                } else {
                    break;
                }
                first += 1;
            }
            if line_indent > indent {
                for _ in 0..(line_indent - indent) {
                    out.push(b' ');
                }
            }
            out.extend_from_slice(&self.src[first as usize..last.max(first) as usize]);
            line += 1;
        }
        String::from_utf8_lossy(&out).into_owned()
    }
    fn tokenize(&mut self, start_line: i64, end_line: i64) -> R<()> {
        let mut line = start_line;
        let mut has_empty = false;
        while line < end_line {
            line = self.skip_empty(line);
            self.line = line;
            if line >= end_line {
                break;
            }
            if self.sc[line as usize] < self.blk {
                break;
            }
            if self.level >= 20 {
                self.line = end_line;
                break;
            }
            let mut ok = false;
            for &r in ALL {
                if self.rule(r, line, end_line, false)? {
                    ok = true;
                    if self.line <= line {
                        bail!("md: block rule did not advance");
                    }
                    break;
                }
            }
            if !ok {
                bail!("md: no block rule matched");
            }
            self.tight = !has_empty;
            line = self.line;
            if (line - 1) < end_line && self.is_empty(line - 1) {
                has_empty = true;
            }
            if line < end_line && self.is_empty(line) {
                has_empty = true;
                line += 1;
                self.line = line;
            }
        }
        Ok(())
    }

    fn rule(&mut self, r: Rl, s: i64, e: i64, silent: bool) -> R<bool> {
        Ok(match r {
            Rl::Table => self.table(s, e, silent),
            Rl::Code => self.code(s, e),
            Rl::Fence => self.fence(s, e, silent),
            Rl::Blockquote => self.blockquote(s, e, silent)?,
            Rl::Hr => self.hr(s, silent),
            Rl::List => self.list(s, e, silent)?,
            Rl::Reference => self.reference(s, silent)?,
            Rl::Html => self.html(s, e, silent),
            Rl::Heading => self.heading(s, silent),
            Rl::LHeading => self.lheading(s, e),
            Rl::Paragraph => self.paragraph(s),
        })
    }
    fn terminates(&mut self, chain: &[Rl], line: i64, end: i64) -> R<bool> {
        for &r in chain {
            if self.rule(r, line, end, true)? {
                return Ok(true);
            }
        }
        Ok(false)
    }

    fn code(&mut self, s: i64, e: i64) -> bool {
        if !self.is_code_block(s) {
            return false;
        }
        let mut last = s + 1;
        let mut next = s + 1;
        while next < e {
            if self.is_empty(next) {
                next += 1;
                continue;
            }
            if self.is_code_block(next) {
                next += 1;
                last = next;
                continue;
            }
            break;
        }
        self.line = last;
        let c = self.get_lines(s, last, 4 + self.blk, false) + "\n";
        let k = self.push("code_block", "code", 0);
        self.toks[k].content = c;
        self.toks[k].a = s;
        self.toks[k].b = self.line;
        true
    }

    fn fence(&mut self, s: i64, e: i64, silent: bool) -> bool {
        let mut pos = self.b[s as usize] + self.ts[s as usize];
        let maximum = self.e[s as usize];
        if self.is_code_block(s) {
            return false;
        }
        if pos + 3 > maximum {
            return false;
        }
        let marker = match self.at(pos) {
            Some(c) => c,
            None => return false,
        };
        if marker != b'~' && marker != b'`' {
            return false;
        }
        let mem = pos;
        pos = self.skip_char(pos, marker);
        let length = pos - mem;
        if length < 3 {
            return false;
        }
        if marker == b'`' && self.src[pos as usize..maximum as usize].contains(&b'`') {
            return false;
        }
        if silent {
            return true;
        }
        let (pos0, max0) = (pos, maximum);
        let mut next = s;
        let mut have_end = false;
        loop {
            next += 1;
            if next >= e {
                break;
            }
            let mut p = self.b[next as usize] + self.ts[next as usize];
            let mem2 = p;
            let maximum = self.e[next as usize];
            if p < maximum && self.sc[next as usize] < self.blk {
                break;
            }
            match self.at(p) {
                None => break,
                Some(c) => {
                    if c != marker {
                        continue;
                    }
                }
            }
            if self.is_code_block(next) {
                continue;
            }
            p = self.skip_char(p, marker);
            if p - mem2 < length {
                continue;
            }
            p = self.skip_spaces(p);
            if p < maximum {
                continue;
            }
            have_end = true;
            break;
        }
        self.line = next + if have_end { 1 } else { 0 };
        let params = String::from_utf8_lossy(&self.src[pos0 as usize..max0 as usize]).into_owned();
        let content = self.get_lines(s + 1, next, self.sc[s as usize], true);
        let k = self.push("fence", "code", 0);
        self.toks[k].info = params;
        self.toks[k].content = content;
        self.toks[k].markup = String::from_utf8_lossy(&self.src[mem as usize..pos0 as usize]).into_owned();
        self.toks[k].a = s;
        self.toks[k].b = self.line;
        true
    }

    fn hr(&mut self, s: i64, silent: bool) -> bool {
        let mut pos = self.b[s as usize] + self.ts[s as usize];
        let maximum = self.e[s as usize];
        if self.is_code_block(s) {
            return false;
        }
        let marker = match self.at(pos) {
            Some(c) => c,
            None => return false,
        };
        pos += 1;
        if marker != b'*' && marker != b'-' && marker != b'_' {
            return false;
        }
        let mut cnt = 1;
        while pos < maximum {
            let ch = self.src[pos as usize];
            pos += 1;
            if ch != marker && !is_str_space(ch) {
                return false;
            }
            if ch == marker {
                cnt += 1;
            }
        }
        if cnt < 3 {
            return false;
        }
        if silent {
            return true;
        }
        self.line = s + 1;
        let k = self.push("hr", "hr", 0);
        self.toks[k].a = s;
        self.toks[k].b = self.line;
        self.toks[k].markup = (marker as char).to_string().repeat(cnt + 1);
        true
    }

    fn heading(&mut self, s: i64, silent: bool) -> bool {
        let mut pos = self.b[s as usize] + self.ts[s as usize];
        let maximum = self.e[s as usize];
        if self.is_code_block(s) {
            return false;
        }
        let ch = match self.at(pos) {
            Some(c) => c,
            None => return false,
        };
        if ch != b'#' || pos >= maximum {
            return false;
        }
        let mut level = 1;
        pos += 1;
        let mut ch = self.at(pos);
        while ch == Some(b'#') && pos < maximum && level <= 6 {
            level += 1;
            pos += 1;
            ch = self.at(pos);
        }
        if level > 6 || (pos < maximum && !ch.map_or(false, is_str_space)) {
            return false;
        }
        if silent {
            return true;
        }
        let mut maximum = maximum;
        while maximum > pos && is_str_space(self.src[(maximum - 1) as usize]) {
            maximum -= 1;
        }
        let mut tmp = maximum;
        while tmp > pos && self.src[(tmp - 1) as usize] == b'#' {
            tmp -= 1;
        }
        if tmp > pos && is_str_space(self.src[(tmp - 1) as usize]) {
            maximum = tmp;
        }
        self.line = s + 1;
        let tag: &'static str = ["", "h1", "h2", "h3", "h4", "h5", "h6"][level as usize];
        let k = self.push("heading_open", tag, 1);
        self.toks[k].markup = "#".repeat(level as usize);
        self.toks[k].a = s;
        self.toks[k].b = self.line;
        let content = md_trim(&String::from_utf8_lossy(&self.src[pos as usize..maximum as usize])).to_string();
        let k2 = self.push("inline", "", 0);
        self.toks[k2].content = content;
        self.toks[k2].a = s;
        self.toks[k2].b = self.line;
        let k3 = self.push("heading_close", tag, -1);
        self.toks[k3].markup = "#".repeat(level as usize);
        true
    }

    fn lheading(&mut self, s: i64, e: i64) -> bool {
        let mut level = 0;
        let mut marker = 0u8;
        let mut next = s + 1;
        if self.is_code_block(s) {
            return false;
        }
        let _old = self.parent;
        self.parent = Parent::Paragraph;
        while next < e && !self.is_empty(next) {
            if self.sc[next as usize] - self.blk > 3 {
                next += 1;
                continue;
            }
            if self.sc[next as usize] >= self.blk {
                let mut pos = self.b[next as usize] + self.ts[next as usize];
                let maximum = self.e[next as usize];
                if pos < maximum {
                    let m = self.src[pos as usize];
                    if m == b'-' || m == b'=' {
                        pos = self.skip_char(pos, m);
                        pos = self.skip_spaces(pos);
                        if pos >= maximum {
                            level = if m == b'=' { 1 } else { 2 };
                            marker = m;
                            break;
                        }
                    }
                }
            }
            if self.sc[next as usize] < 0 {
                next += 1;
                continue;
            }
            let t = self.terminates(T_PARA, next, e).unwrap_or(false);
            if t {
                break;
            }
            next += 1;
        }
        if level == 0 {
            return false;
        }
        let content = md_trim(&self.get_lines(s, next, self.blk, false)).to_string();
        self.line = next + 1;
        let tag: &'static str = if level == 1 { "h1" } else { "h2" };
        let k = self.push("heading_open", tag, 1);
        self.toks[k].markup = (marker as char).to_string();
        self.toks[k].a = s;
        self.toks[k].b = self.line;
        let k2 = self.push("inline", "", 0);
        self.toks[k2].content = content;
        let k3 = self.push("heading_close", tag, -1);
        self.toks[k3].markup = (marker as char).to_string();
        self.parent = _old;
        true
    }

    fn paragraph(&mut self, s: i64) -> bool {
        let mut next = s + 1;
        let end = self.line_max;
        let old = self.parent;
        self.parent = Parent::Paragraph;
        while next < end {
            if self.is_empty(next) {
                break;
            }
            if self.sc[next as usize] - self.blk > 3 {
                next += 1;
                continue;
            }
            if self.sc[next as usize] < 0 {
                next += 1;
                continue;
            }
            if self.terminates(T_PARA, next, end).unwrap_or(false) {
                break;
            }
            next += 1;
        }
        let content = md_trim(&self.get_lines(s, next, self.blk, false)).to_string();
        self.line = next;
        let k = self.push("paragraph_open", "p", 1);
        self.toks[k].a = s;
        self.toks[k].b = self.line;
        let k2 = self.push("inline", "", 0);
        self.toks[k2].content = content;
        self.push("paragraph_close", "p", -1);
        self.parent = old;
        true
    }

    fn html(&mut self, s: i64, e: i64, silent: bool) -> bool {
        let pos = self.b[s as usize] + self.ts[s as usize];
        let maximum = self.e[s as usize];
        if self.is_code_block(s) {
            return false;
        }
        if self.at(pos) != Some(b'<') {
            return false;
        }
        let line_text = &self.src[pos as usize..maximum as usize];
        let seq = match html_seq(line_text) {
            Some(q) => q,
            None => return false,
        };
        if silent {
            return seq != 7;
        }
        let mut next = s + 1;
        let ends_on_blank = seq >= 6;
        if !html_end(seq, line_text) {
            while next < e {
                if self.sc[next as usize] < self.blk && (ends_on_blank || !self.is_empty(next)) {
                    break;
                }
                let pos = self.b[next as usize] + self.ts[next as usize];
                let maximum = self.e[next as usize];
                let lt = &self.src[pos as usize..maximum as usize];
                if html_end(seq, lt) {
                    if !lt.is_empty() {
                        next += 1;
                    }
                    break;
                }
                next += 1;
            }
        }
        self.line = next;
        let c = self.get_lines(s, next, self.blk, true);
        let k = self.push("html_block", "", 0);
        self.toks[k].content = c;
        true
    }

    fn blockquote(&mut self, s: i64, e: i64, silent: bool) -> R<bool> {
        let old_line_max = self.line_max;
        let mut pos = self.b[s as usize] + self.ts[s as usize];
        let mut max = self.e[s as usize];
        if self.is_code_block(s) {
            return Ok(false);
        }
        if self.at(pos) != Some(b'>') {
            return Ok(false);
        }
        pos += 1;
        if silent {
            return Ok(true);
        }
        let su = s as usize;
        let mut initial = self.sc[su] + 1;
        let mut offset = initial;
        let second = self.at(pos);
        let mut adjust_tab = false;
        let space_after;
        if second == Some(b' ') {
            pos += 1;
            initial += 1;
            offset += 1;
            adjust_tab = false;
            space_after = true;
        } else if second == Some(b'\t') {
            space_after = true;
            if (self.bs[su] + offset) % 4 == 3 {
                pos += 1;
                initial += 1;
                offset += 1;
                adjust_tab = false;
            } else {
                adjust_tab = true;
            }
        } else {
            space_after = false;
        }
        let mut old_b = vec![self.b[su]];
        self.b[su] = pos;
        while pos < max {
            let ch = self.src[pos as usize];
            if is_str_space(ch) {
                if ch == b'\t' {
                    offset += 4 - (offset + self.bs[su] + if adjust_tab { 1 } else { 0 }) % 4;
                } else {
                    offset += 1;
                }
            } else {
                break;
            }
            pos += 1;
        }
        let mut old_bs = vec![self.bs[su]];
        self.bs[su] = self.sc[su] + 1 + if space_after { 1 } else { 0 };
        let mut last_line_empty = pos >= max;
        let mut old_sc = vec![self.sc[su]];
        self.sc[su] = offset - initial;
        let mut old_ts = vec![self.ts[su]];
        self.ts[su] = pos - self.b[su];

        let old_parent = self.parent;
        self.parent = Parent::Blockquote;
        let mut next = s + 1;
        while next < e {
            let nu = next as usize;
            let is_outdented = self.sc[nu] < self.blk;
            pos = self.b[nu] + self.ts[nu];
            max = self.e[nu];
            if pos >= max {
                break;
            }
            let evaluates = self.src[pos as usize] == b'>' && !is_outdented;
            pos += 1;
            if evaluates {
                initial = self.sc[nu] + 1;
                offset = initial;
                let nc = self.at(pos);
                let sp;
                if nc == Some(b' ') {
                    pos += 1;
                    initial += 1;
                    offset += 1;
                    adjust_tab = false;
                    sp = true;
                } else if nc == Some(b'\t') {
                    sp = true;
                    if (self.bs[nu] + offset) % 4 == 3 {
                        pos += 1;
                        initial += 1;
                        offset += 1;
                        adjust_tab = false;
                    } else {
                        adjust_tab = true;
                    }
                } else {
                    sp = false;
                }
                old_b.push(self.b[nu]);
                self.b[nu] = pos;
                while pos < max {
                    let ch = self.src[pos as usize];
                    if is_str_space(ch) {
                        if ch == b'\t' {
                            offset += 4 - (offset + self.bs[nu] + if adjust_tab { 1 } else { 0 }) % 4;
                        } else {
                            offset += 1;
                        }
                    } else {
                        break;
                    }
                    pos += 1;
                }
                last_line_empty = pos >= max;
                old_bs.push(self.bs[nu]);
                self.bs[nu] = self.sc[nu] + 1 + if sp { 1 } else { 0 };
                old_sc.push(self.sc[nu]);
                self.sc[nu] = offset - initial;
                old_ts.push(self.ts[nu]);
                self.ts[nu] = pos - self.b[nu];
                next += 1;
                continue;
            }
            if last_line_empty {
                break;
            }
            if self.terminates(T_BQ, next, e)? {
                self.line_max = next;
                if self.blk != 0 {
                    old_b.push(self.b[nu]);
                    old_bs.push(self.bs[nu]);
                    old_ts.push(self.ts[nu]);
                    old_sc.push(self.sc[nu]);
                    self.sc[nu] -= self.blk;
                }
                break;
            }
            old_b.push(self.b[nu]);
            old_bs.push(self.bs[nu]);
            old_ts.push(self.ts[nu]);
            old_sc.push(self.sc[nu]);
            self.sc[nu] = -1;
            next += 1;
        }
        let old_indent = self.blk;
        self.blk = 0;
        let k = self.push("blockquote_open", "blockquote", 1);
        self.toks[k].markup = ">".to_string();
        self.tokenize(s, next)?;
        let k2 = self.push("blockquote_close", "blockquote", -1);
        self.toks[k2].markup = ">".to_string();
        self.line_max = old_line_max;
        self.parent = old_parent;
        for (i, item) in old_ts.iter().enumerate() {
            let k = s as usize + i;
            self.b[k] = old_b[i];
            self.ts[k] = *item;
            self.sc[k] = old_sc[i];
            self.bs[k] = old_bs[i];
        }
        self.blk = old_indent;
        Ok(true)
    }

    fn skip_bullet(&self, l: i64) -> i64 {
        let mut pos = self.b[l as usize] + self.ts[l as usize];
        let maximum = self.e[l as usize];
        let marker = match self.at(pos) {
            Some(c) => c,
            None => return -1,
        };
        pos += 1;
        if marker != b'*' && marker != b'-' && marker != b'+' {
            return -1;
        }
        if pos < maximum {
            let ch = self.src[pos as usize];
            if !is_str_space(ch) {
                return -1;
            }
        }
        pos
    }
    fn skip_ordered(&self, l: i64) -> i64 {
        let start = self.b[l as usize] + self.ts[l as usize];
        let mut pos = start;
        let maximum = self.e[l as usize];
        if pos + 1 >= maximum {
            return -1;
        }
        let ch = self.src[pos as usize];
        pos += 1;
        if !ch.is_ascii_digit() {
            return -1;
        }
        loop {
            if pos >= maximum {
                return -1;
            }
            let ch = self.src[pos as usize];
            pos += 1;
            if ch.is_ascii_digit() {
                if pos - start >= 10 {
                    return -1;
                }
                continue;
            }
            if ch == b')' || ch == b'.' {
                break;
            }
            return -1;
        }
        if pos < maximum {
            let ch = self.src[pos as usize];
            if !is_str_space(ch) {
                return -1;
            }
        }
        pos
    }
    fn list(&mut self, s: i64, e: i64, silent: bool) -> R<bool> {
        let mut terminating = false;
        if self.is_code_block(s) {
            return Ok(false);
        }
        if self.list_indent >= 0 && self.sc[s as usize] - self.list_indent >= 4 && self.sc[s as usize] < self.blk {
            return Ok(false);
        }
        if silent && self.parent == Parent::Paragraph && self.sc[s as usize] >= self.blk {
            terminating = true;
        }
        let mut pos_after = self.skip_ordered(s);
        let ordered;
        let mut start;
        if pos_after >= 0 {
            ordered = true;
            start = self.b[s as usize] + self.ts[s as usize];
            let mv = &self.src[start as usize..(pos_after - 1) as usize];
            if terminating && mv != b"1" {
                let v: u64 = std::str::from_utf8(mv).ok().and_then(|x| x.parse().ok()).unwrap_or(0);
                if v != 1 {
                    return Ok(false);
                }
            }
        } else {
            pos_after = self.skip_bullet(s);
            if pos_after >= 0 {
                ordered = false;
                start = 0;
            } else {
                return Ok(false);
            }
        }
        if terminating && self.skip_spaces(pos_after) >= self.e[s as usize] {
            return Ok(false);
        }
        let marker_char = self.src[(pos_after - 1) as usize];
        if silent {
            return Ok(true);
        }
        let list_tok = self.toks.len();
        let first_start = if ordered { start } else { 0 };
        let first_marker_end = pos_after;
        let k = self.push(if ordered { "ordered_list_open" } else { "bullet_list_open" }, if ordered { "ol" } else { "ul" }, 1);
        self.toks[k].a = s;
        self.toks[k].markup = (marker_char as char).to_string();
        if ordered {
            let mv = String::from_utf8_lossy(&self.src[first_start as usize..(first_marker_end - 1) as usize]).into_owned();
            let v: u64 = mv.parse().unwrap_or(0);
            if v != 1 {
                self.toks[k].attrs.push(("start".to_string(), v.to_string()));
            }
        }
        let mut tight = true;
        let mut prev_empty_end = false;
        let mut next_line = s;
        let mut start_line = s;
        let old_parent = self.parent;
        self.parent = Parent::List;
        while next_line < e {
            let mut pos = pos_after;
            let maximum = self.e[next_line as usize];
            let initial = self.sc[next_line as usize] + pos_after - (self.b[start_line as usize] + self.ts[start_line as usize]);
            let mut offset = initial;
            while pos < maximum {
                let ch = self.src[pos as usize];
                if ch == b'\t' {
                    offset += 4 - (offset + self.bs[next_line as usize]) % 4;
                } else if ch == b' ' {
                    offset += 1;
                } else {
                    break;
                }
                pos += 1;
            }
            let content_start = pos;
            let mut indent_after = if content_start >= maximum { 1 } else { offset - initial };
            if indent_after > 4 {
                indent_after = 1;
            }
            let indent = initial + indent_after;
            let ik = self.push("list_item_open", "li", 1);
            self.toks[ik].a = start_line;
            self.toks[ik].markup = (marker_char as char).to_string();
            let old_tight = self.tight;
            let sl = start_line as usize;
            let old_b = self.b[sl];
            let old_ts = self.ts[sl];
            let old_sc = self.sc[sl];
            let old_list_indent = self.list_indent;
            self.list_indent = self.blk;
            self.blk = indent;
            self.tight = true;
            self.ts[sl] = content_start - self.b[sl];
            self.sc[sl] = offset;
            if content_start >= maximum && self.is_empty(start_line + 1) {
                self.line = (self.line + 2).min(e);
            } else {
                self.tokenize(start_line, e)?;
            }
            if !self.tight || prev_empty_end {
                tight = false;
            }
            prev_empty_end = (self.line - start_line) > 1 && self.is_empty(self.line - 1);
            self.blk = self.list_indent;
            self.list_indent = old_list_indent;
            let _ = old_b;
            self.ts[sl] = old_ts;
            self.sc[sl] = old_sc;
            self.tight = old_tight;
            let ck = self.push("list_item_close", "li", -1);
            self.toks[ck].markup = (marker_char as char).to_string();
            next_line = self.line;
            start_line = self.line;
            if next_line >= e {
                break;
            }
            if self.sc[next_line as usize] < self.blk {
                break;
            }
            if self.is_code_block(start_line) {
                break;
            }
            if self.terminates(T_LIST, next_line, e)? {
                break;
            }
            if ordered {
                pos_after = self.skip_ordered(next_line);
                if pos_after < 0 {
                    break;
                }
                start = self.b[next_line as usize] + self.ts[next_line as usize];
                let _ = start;
            } else {
                pos_after = self.skip_bullet(next_line);
                if pos_after < 0 {
                    break;
                }
            }
            if self.at(pos_after - 1) != Some(marker_char) {
                break;
            }
        }
        let ck = self.push(if ordered { "ordered_list_close" } else { "bullet_list_close" }, if ordered { "ol" } else { "ul" }, -1);
        self.toks[ck].markup = (marker_char as char).to_string();
        self.toks[list_tok].b = next_line;
        self.line = next_line;
        self.parent = old_parent;
        if tight {
            let level = self.toks[list_tok].level + 2;
            let mut i = list_tok + 2;
            let length = self.toks.len().saturating_sub(2);
            while i < length {
                if self.toks[i].level == level && self.toks[i].ty == "paragraph_open" {
                    self.toks[i + 2].hidden = true;
                    self.toks[i].hidden = true;
                    i += 2;
                }
                i += 1;
            }
        }
        Ok(true)
    }

    fn get_next_line(&mut self, next: i64) -> R<Option<Vec<u8>>> {
        let end = self.line_max;
        if next >= end || self.is_empty(next) {
            return Ok(None);
        }
        let mut cont = false;
        if self.is_code_block(next) {
            cont = true;
        }
        if self.sc[next as usize] < 0 {
            cont = true;
        }
        if !cont {
            let old = self.parent;
            self.parent = Parent::Reference;
            let t = self.terminates(T_REF, next, end)?;
            self.parent = old;
            if t {
                return Ok(None);
            }
        }
        let pos = self.b[next as usize] + self.ts[next as usize];
        let maximum = self.e[next as usize];
        let hi = ((maximum + 1) as usize).min(self.src.len());
        Ok(Some(self.src[pos as usize..hi].to_vec()))
    }
    fn reference(&mut self, s: i64, silent: bool) -> R<bool> {
        let mut pos = self.b[s as usize] + self.ts[s as usize];
        let maximum0 = self.e[s as usize];
        let mut next = s + 1;
        if self.is_code_block(s) {
            return Ok(false);
        }
        if self.at(pos) != Some(b'[') {
            return Ok(false);
        }
        let hi = ((maximum0 + 1) as usize).min(self.src.len());
        let mut string: Vec<u8> = self.src[pos as usize..hi].to_vec();
        let mut maximum = string.len() as i64;
        let ch_at = |st: &Vec<u8>, p: i64| -> Option<u8> { if p >= 0 && (p as usize) < st.len() { Some(st[p as usize]) } else { None } };
        let mut label_end: Option<i64> = None;
        pos = 1;
        while pos < maximum {
            let ch = ch_at(&string, pos).unwrap();
            if ch == b'[' {
                return Ok(false);
            } else if ch == b']' {
                label_end = Some(pos);
                break;
            } else if ch == b'\n' {
                if let Some(lc) = self.get_next_line(next)? {
                    string.extend_from_slice(&lc);
                    maximum = string.len() as i64;
                    next += 1;
                }
            } else if ch == b'\\' {
                pos += 1;
                if pos < maximum && ch_at(&string, pos) == Some(b'\n') {
                    if let Some(lc) = self.get_next_line(next)? {
                        string.extend_from_slice(&lc);
                        maximum = string.len() as i64;
                        next += 1;
                    }
                }
            }
            pos += 1;
        }
        let label_end = match label_end {
            Some(l) if ch_at(&string, l + 1) == Some(b':') => l,
            _ => return Ok(false),
        };
        pos = label_end + 2;
        while pos < maximum {
            let ch = ch_at(&string, pos).unwrap();
            if ch == b'\n' {
                if let Some(lc) = self.get_next_line(next)? {
                    string.extend_from_slice(&lc);
                    maximum = string.len() as i64;
                    next += 1;
                }
            } else if is_str_space(ch) {
            } else {
                break;
            }
            pos += 1;
        }
        let (dok, dpos, dstr_start, dstr_end) = parse_dest(&string, pos, maximum);
        if !dok {
            return Ok(false);
        }
        let dest_s = super::mdu::unescape_all(&String::from_utf8_lossy(&string[dstr_start as usize..dstr_end as usize]));
        let href = super::mdu::normalize_link(&dest_s)?;
        if !super::mdu::validate_link(&href) {
            return Ok(false);
        }
        pos = dpos;
        let dest_end_pos = pos;
        let dest_end_line = next;
        let start = pos;
        while pos < maximum {
            let ch = ch_at(&string, pos).unwrap();
            if ch == b'\n' {
                if let Some(lc) = self.get_next_line(next)? {
                    string.extend_from_slice(&lc);
                    maximum = string.len() as i64;
                    next += 1;
                }
            } else if is_str_space(ch) {
            } else {
                break;
            }
            pos += 1;
        }
        let mut tr = parse_title(&string, pos, maximum, None);
        while tr.can_continue {
            let lc = match self.get_next_line(next)? {
                Some(l) => l,
                None => break,
            };
            string.extend_from_slice(&lc);
            pos = maximum;
            maximum = string.len() as i64;
            next += 1;
            tr = parse_title(&string, pos, maximum, Some(&tr));
        }
        let mut title_ok = false;
        let mut title = String::new();
        if pos < maximum && start != pos && tr.ok {
            title = tr.s.clone();
            title_ok = !title.is_empty();
            pos = tr.pos;
        } else {
            pos = dest_end_pos;
            next = dest_end_line;
        }
        while pos < maximum {
            if !is_str_space(ch_at(&string, pos).unwrap()) {
                break;
            }
            pos += 1;
        }
        if pos < maximum && ch_at(&string, pos) != Some(b'\n') && title_ok {
            title_ok = false;
            title.clear();
            pos = dest_end_pos;
            next = dest_end_line;
            while pos < maximum {
                if !is_str_space(ch_at(&string, pos).unwrap()) {
                    break;
                }
                pos += 1;
            }
        }
        let _ = title_ok;
        if pos < maximum && ch_at(&string, pos) != Some(b'\n') {
            return Ok(false);
        }
        let lab = std::str::from_utf8(&string[1..label_end as usize]).map_err(|_| crate::util::Bail("md: label utf8".into()))?;
        if md_trim(lab).is_empty() {
            return Ok(false);
        }
        if silent {
            return Ok(true);
        }
        self.line = next;
        let key = super::mdu::norm_ref(lab);
        if !self.refs.iter().any(|r| r.0 == key) {
            self.refs.push((key, (href, title)));
        }
        Ok(true)
    }

    fn table(&mut self, s: i64, e: i64, silent: bool) -> bool {
        if s + 2 > e {
            return false;
        }
        let mut next = s + 1;
        if self.sc[next as usize] < self.blk {
            return false;
        }
        if self.is_code_block(next) {
            return false;
        }
        let mut pos = self.b[next as usize] + self.ts[next as usize];
        if pos >= self.e[next as usize] {
            return false;
        }
        let first = self.src[pos as usize];
        pos += 1;
        if first != b'|' && first != b'-' && first != b':' {
            return false;
        }
        if pos >= self.e[next as usize] {
            return false;
        }
        let second = self.src[pos as usize];
        pos += 1;
        if second != b'|' && second != b'-' && second != b':' && !is_str_space(second) {
            return false;
        }
        if first == b'-' && is_str_space(second) {
            return false;
        }
        while pos < self.e[next as usize] {
            let ch = self.src[pos as usize];
            if ch != b'|' && ch != b'-' && ch != b':' && !is_str_space(ch) {
                return false;
            }
            pos += 1;
        }
        let line_text = self.get_line(s + 1);
        let cols: Vec<&[u8]> = line_text.split(|&c| c == b'|').collect();
        let mut aligns: Vec<&'static str> = vec![];
        for i in 0..cols.len() {
            let t = md_trim_b(cols[i]);
            if t.is_empty() {
                if i == 0 || i == cols.len() - 1 {
                    continue;
                } else {
                    return false;
                }
            }
            let mut k = 0;
            if t[k] == b':' {
                k += 1;
            }
            let d0 = k;
            while k < t.len() && t[k] == b'-' {
                k += 1;
            }
            if k == d0 {
                return false;
            }
            if k < t.len() && t[k] == b':' {
                k += 1;
            }
            if k != t.len() {
                return false;
            }
            aligns.push(if t[t.len() - 1] == b':' { if t[0] == b':' { "center" } else { "right" } } else if t[0] == b':' { "left" } else { "" });
        }
        let lt = md_trim_b(self.get_line(s));
        if !lt.contains(&b'|') {
            return false;
        }
        if self.is_code_block(s) {
            return false;
        }
        let mut columns = escaped_split(lt);
        if !columns.is_empty() && columns[0].is_empty() {
            columns.remove(0);
        }
        if !columns.is_empty() && columns.last().unwrap().is_empty() {
            columns.pop();
        }
        let column_count = columns.len();
        if column_count == 0 || column_count != aligns.len() {
            return false;
        }
        if silent {
            return true;
        }
        let old_parent = self.parent;
        self.parent = Parent::Table;
        let tok_idx = self.push("table_open", "table", 1);
        self.toks[tok_idx].a = s;
        let k = self.push("thead_open", "thead", 1);
        self.toks[k].a = s;
        self.push("tr_open", "tr", 1);
        for i in 0..columns.len() {
            let k = self.push("th_open", "th", 1);
            if !aligns[i].is_empty() {
                self.toks[k].attrs.push(("style".to_string(), format!("text-align:{}", aligns[i])));
            }
            let k2 = self.push("inline", "", 0);
            self.toks[k2].content = md_trim(&columns[i]).to_string();
            self.push("th_close", "th", -1);
        }
        self.push("tr_close", "tr", -1);
        self.push("thead_close", "thead", -1);
        let mut auto = 0i64;
        next = s + 2;
        let mut tbody = false;
        while next < e {
            if self.sc[next as usize] < self.blk {
                break;
            }
            if self.terminates(T_BQ, next, e).unwrap_or(false) {
                break;
            }
            let lt = md_trim_b(self.get_line(next));
            if lt.is_empty() {
                break;
            }
            if self.is_code_block(next) {
                break;
            }
            let mut cols = escaped_split(lt);
            if !cols.is_empty() && cols[0].is_empty() {
                cols.remove(0);
            }
            if !cols.is_empty() && cols.last().unwrap().is_empty() {
                cols.pop();
            }
            auto += column_count as i64 - cols.len() as i64;
            if auto > 0x10000 {
                break;
            }
            if next == s + 2 {
                self.push("tbody_open", "tbody", 1);
                tbody = true;
            }
            self.push("tr_open", "tr", 1);
            for i in 0..column_count {
                let k = self.push("td_open", "td", 1);
                if !aligns[i].is_empty() {
                    self.toks[k].attrs.push(("style".to_string(), format!("text-align:{}", aligns[i])));
                }
                let k2 = self.push("inline", "", 0);
                self.toks[k2].content = match cols.get(i) {
                    Some(c) if !c.is_empty() => md_trim(c).to_string(),
                    _ => String::new(),
                };
                self.push("td_close", "td", -1);
            }
            self.push("tr_close", "tr", -1);
            next += 1;
        }
        if tbody {
            self.push("tbody_close", "tbody", -1);
        }
        self.push("table_close", "table", -1);
        self.toks[tok_idx].b = next;
        self.parent = old_parent;
        self.line = next;
        true
    }
    fn get_line(&self, l: i64) -> &'a [u8] {
        let pos = self.b[l as usize] + self.ts[l as usize];
        let max = self.e[l as usize];
        &self.src[pos as usize..max.max(pos) as usize]
    }
}

fn md_trim_b(s: &[u8]) -> &[u8] {
    match std::str::from_utf8(s) {
        Ok(t) => md_trim(t).as_bytes(),
        Err(_) => s,
    }
}
fn escaped_split(s: &[u8]) -> Vec<String> {
    let mut out: Vec<String> = vec![];
    let (mut pos, n, mut esc, mut last) = (0usize, s.len(), false, 0usize);
    let mut current: Vec<u8> = vec![];
    while pos < n {
        let ch = s[pos];
        if ch == b'|' {
            if !esc {
                current.extend_from_slice(&s[last..pos]);
                out.push(String::from_utf8_lossy(&current).into_owned());
                current.clear();
                last = pos + 1;
            } else {
                current.extend_from_slice(&s[last..pos - 1]);
                last = pos;
            }
        }
        esc = ch == b'\\';
        pos += 1;
    }
    current.extend_from_slice(&s[last..]);
    out.push(String::from_utf8_lossy(&current).into_owned());
    out
}

fn memchr(c: u8, s: &[u8]) -> Option<usize> {
    s.iter().position(|&x| x == c)
}

fn parse_dest(s: &[u8], mut pos: i64, maximum: i64) -> (bool, i64, i64, i64) {
    let start = pos;
    let at = |p: i64| -> Option<u8> { if p >= 0 && (p as usize) < s.len() { Some(s[p as usize]) } else { None } };
    if at(pos) == Some(b'<') {
        pos += 1;
        while pos < maximum {
            let code = at(pos).unwrap();
            if code == b'\n' || code == b'<' {
                return (false, 0, 0, 0);
            }
            if code == b'>' {
                return (true, pos + 1, start + 1, pos);
            }
            if code == b'\\' && pos + 1 < maximum {
                pos += 2;
                continue;
            }
            pos += 1;
        }
        return (false, 0, 0, 0);
    }
    let mut level = 0;
    while pos < maximum {
        let code = match at(pos) {
            Some(c) => c,
            None => break,
        };
        if code == 0x20 {
            break;
        }
        if code < 0x20 || code == 0x7f {
            break;
        }
        if code == b'\\' && pos + 1 < maximum {
            if at(pos + 1) == Some(0x20) {
                break;
            }
            pos += 2;
            continue;
        }
        if code == b'(' {
            level += 1;
            if level > 32 {
                return (false, 0, 0, 0);
            }
        }
        if code == b')' {
            if level == 0 {
                break;
            }
            level -= 1;
        }
        pos += 1;
    }
    if start == pos {
        return (false, 0, 0, 0);
    }
    if level != 0 {
        return (false, 0, 0, 0);
    }
    (true, pos, start, pos)
}
struct Title {
    n: usize,
    s: String,
    ok: bool,
    can_continue: bool,
    pos: i64,
    marker: u8,
}
fn parse_title(s: &[u8], start: i64, maximum: i64, prev: Option<&Title>) -> Title {
    let start = if let Some(p) = prev { let _ = p; start } else { start };
    let mut pos = start;
    let mut st = Title { n: 0, s: String::new(), ok: false, can_continue: false, pos: 0, marker: 0 };
    let mut start = start;
    let at = |p: i64| -> Option<u8> { if p >= 0 && (p as usize) < s.len() { Some(s[p as usize]) } else { None } };
    match prev {
        Some(p) => {
            st.marker = p.marker;
            st.n = p.n;
            st.s = p.s.clone();
        }
        None => {
            if pos >= maximum {
                return st;
            }
            let mut marker = at(pos).unwrap_or(0);
            if marker != b'"' && marker != b'\'' && marker != b'(' {
                return st;
            }
            pos += 1;
            start += 1;
            if marker == b'(' {
                marker = b')';
            }
            st.marker = marker;
        }
    }
    while pos < maximum {
        let code = at(pos);
        if code == Some(st.marker) {
            st.pos = pos + 1;
            st.n += (pos - start) as usize;
            st.s.push_str(&super::mdu::unescape_all(&String::from_utf8_lossy(&s[start as usize..pos as usize])));
            st.ok = true;
            return st;
        } else if code == Some(b'(') && st.marker == b')' {
            return st;
        } else if code == Some(b'\\') && pos + 1 < maximum {
            pos += 1;
        }
        pos += 1;
    }
    st.can_continue = true;
    st.n += (pos - start).max(0) as usize;
    st.s.push_str(&super::mdu::unescape_all(&String::from_utf8_lossy(&s[start as usize..(pos.max(start)) as usize])));
    st
}

fn ci_prefix(s: &[u8], p: &[u8]) -> bool {
    s.len() >= p.len() && s[..p.len()].iter().zip(p).all(|(a, b)| a.to_ascii_lowercase() == *b)
}
fn ws_at(s: &[u8], i: usize) -> bool {
    match std::str::from_utf8(&s[i..]) {
        Ok(t) => t.chars().next().map_or(false, crate::util::is_space),
        Err(_) => {
            let end = (i + 4).min(s.len());
            for k in (i + 1..=end).rev() {
                if let Ok(t) = std::str::from_utf8(&s[i..k]) {
                    return t.chars().next().map_or(false, crate::util::is_space);
                }
            }
            false
        }
    }
}
const BLOCK_NAMES: &[&str] = &[
    "address", "article", "aside", "base", "basefont", "blockquote", "body", "caption", "center", "col", "colgroup", "dd", "details", "dialog", "dir", "div", "dl", "dt",
    "fieldset", "figcaption", "figure", "footer", "form", "frame", "frameset", "h1", "h2", "h3", "h4", "h5", "h6", "head", "header", "hr", "html", "iframe", "legend", "li", "link",
    "main", "menu", "menuitem", "nav", "noframes", "ol", "optgroup", "option", "p", "param", "search", "section", "summary", "table", "tbody", "td", "tfoot", "th", "thead", "title",
    "tr", "track", "ul",
];
fn html_seq(t: &[u8]) -> Option<u8> {
    for n in ["script", "pre", "style", "textarea"] {
        if t.len() > 1 && ci_prefix(&t[1..], n.as_bytes()) {
            let i = 1 + n.len();
            if i == t.len() || t[i] == b'>' || ws_at(t, i) {
                return Some(1);
            }
        }
    }
    if t.starts_with(b"<!--") {
        return Some(2);
    }
    if t.starts_with(b"<?") {
        return Some(3);
    }
    if t.len() >= 3 && t.starts_with(b"<!") && t[2].is_ascii_alphabetic() {
        return Some(4);
    }
    if t.starts_with(b"<![CDATA[") {
        return Some(5);
    }
    {
        let mut i = 1;
        if t.len() > 1 && t[1] == b'/' {
            i = 2;
        }
        if t.len() > i {
            for n in BLOCK_NAMES {
                if ci_prefix(&t[i..], n.as_bytes()) {
                    let j = i + n.len();
                    if j == t.len() || ws_at(t, j) || t[j] == b'>' || (t[j] == b'/' && j + 1 < t.len() && t[j + 1] == b'>') {
                        return Some(6);
                    }
                }
            }
        }
    }
    if html_open_close_line(t) {
        return Some(7);
    }
    None
}
fn html_end(seq: u8, t: &[u8]) -> bool {
    match seq {
        1 => {
            let mut i = 0;
            while i + 2 < t.len() {
                if t[i] == b'<' && t[i + 1] == b'/' {
                    for n in ["script", "pre", "style", "textarea"] {
                        if ci_prefix(&t[i + 2..], n.as_bytes()) && t.get(i + 2 + n.len()) == Some(&b'>') {
                            return true;
                        }
                    }
                }
                i += 1;
            }
            false
        }
        2 => find(t, b"-->"),
        3 => find(t, b"?>"),
        4 => t.contains(&b'>'),
        5 => find(t, b"]]>"),
        _ => t.is_empty(),
    }
}
fn find(t: &[u8], p: &[u8]) -> bool {
    t.windows(p.len()).any(|w| w == p)
}
fn html_open_close_line(t: &[u8]) -> bool {
    if t.len() < 3 || t[0] != b'<' {
        return false;
    }
    let sp = |c: u8| c == b' ' || c == b'\t' || c == 0x0b || c == 0x0c || c == b'\r' || c == b'\n';
    if t.iter().any(|&c| c >= 0x80) {
        return html_open_close_engine(t);
    }
    let _ = sp;
    let n = t.len();
    let mut i = 1;
    if t[i] == b'/' {
        i += 1;
        if i >= n || !t[i].is_ascii_alphabetic() {
            return false;
        }
        i += 1;
        while i < n && (t[i].is_ascii_alphanumeric() || t[i] == b'-') {
            i += 1;
        }
        while i < n && is_ws(t[i]) {
            i += 1;
        }
        if i >= n || t[i] != b'>' {
            return false;
        }
        i += 1;
        while i < n && is_ws(t[i]) {
            i += 1;
        }
        return i == n;
    }
    if !t[i].is_ascii_alphabetic() {
        return false;
    }
    i += 1;
    while i < n && (t[i].is_ascii_alphanumeric() || t[i] == b'-') {
        i += 1;
    }
    loop {
        let mut j = i;
        while j < n && is_ws(t[j]) {
            j += 1;
        }
        if j > i && j < n && (t[j].is_ascii_alphabetic() || t[j] == b'_' || t[j] == b':') {
            let mut k = j + 1;
            while k < n && (t[k].is_ascii_alphanumeric() || matches!(t[k], b':' | b'.' | b'_' | b'-')) {
                k += 1;
            }
            let mut m = k;
            while m < n && is_ws(t[m]) {
                m += 1;
            }
            if m < n && t[m] == b'=' {
                m += 1;
                while m < n && is_ws(t[m]) {
                    m += 1;
                }
                if m < n {
                    let c = t[m];
                    let mut v = m;
                    if c == b'"' || c == b'\'' {
                        v += 1;
                        while v < n && t[v] != c {
                            v += 1;
                        }
                        if v < n {
                            i = v + 1;
                            continue;
                        }
                    } else {
                        while v < n && !matches!(t[v], b'"' | b'\'' | b'=' | b'<' | b'>' | b'`') && t[v] > 0x20 {
                            v += 1;
                        }
                        if v > m {
                            i = v;
                            continue;
                        }
                    }
                }
            }
            i = k;
            continue;
        }
        break;
    }
    while i < n && is_ws(t[i]) {
        i += 1;
    }
    if i < n && t[i] == b'/' {
        i += 1;
    }
    if i >= n || t[i] != b'>' {
        return false;
    }
    i += 1;
    while i < n && is_ws(t[i]) {
        i += 1;
    }
    i == n
}
#[inline]
fn is_ws(c: u8) -> bool {
    matches!(c, b' ' | b'\t' | b'\n' | 0x0b | 0x0c | b'\r' | 0x1c | 0x1d | 0x1e | 0x1f)
}
fn html_open_close_engine(t: &[u8]) -> bool {
    thread_local! {
        static RX: crate::structure::re::Regex = crate::structure::re::Regex::compile(
            r#"(?:<[A-Za-z][A-Za-z0-9\-]*(?:\s+[a-zA-Z_:][a-zA-Z0-9:._-]*(?:\s*=\s*(?:[^"'=<>`\x00-\x20]+|'[^']*'|"[^"]*"))?)*\s*\/?>|<\/[A-Za-z][A-Za-z0-9\-]*\s*>)\s*"#, 0).unwrap();
    }
    let s: Vec<char> = String::from_utf8_lossy(t).chars().collect();
    RX.with(|r| matches!(r.exec(&s, 0, crate::structure::re::Mode::Full, false), Ok(Some(_))))
}

pub fn parse(src: &[u8]) -> R<(Vec<Tok>, Vec<(String, (String, String))>)> {
    if src.is_empty() {
        return Ok((vec![], vec![]));
    }
    let mut st = St::new(src);
    let (a, b) = (st.line, st.line_max);
    st.tokenize(a, b)?;
    Ok((st.toks, st.refs))
}

// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-FileCopyrightText: Copyright (c) 2004-2016 Yusuke Shinyama
// SPDX-FileCopyrightText: Copyright (c) 2015 Jeremy Singer-Vine
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0 AND MIT
// Derived from pdfminer.six (MIT, (c) Yusuke Shinyama) and pdfplumber (MIT, (c) Jeremy Singer-Vine), translated to Rust. See THIRD_PARTY_NOTICES.
use super::obj::*;
use std::collections::VecDeque;
use std::rc::Rc;

pub const BUFSIZ: usize = 4096;

#[derive(Default, Clone, Copy)]
pub struct Fx(u64);
impl std::hash::Hasher for Fx {
    fn finish(&self) -> u64 {
        self.0
    }
    fn write(&mut self, bytes: &[u8]) {
        for &b in bytes {
            self.0 = (self.0.rotate_left(5) ^ b as u64).wrapping_mul(0x517cc1b727220a95);
        }
    }
}
pub type FxB = std::hash::BuildHasherDefault<Fx>;
thread_local! {
    static KWS: std::cell::RefCell<std::collections::HashMap<Vec<u8>, Rc<Vec<u8>>, FxB>> = std::cell::RefCell::new(Default::default());
}
pub fn kw(b: &[u8]) -> Obj {
    KWS.with(|m| {
        let mut m = m.borrow_mut();
        if let Some(r) = m.get(b) {
            return Obj::Kw(r.clone());
        }
        if m.len() > 4096 {
            return Obj::Kw(Rc::new(b.to_vec()));
        }
        let r = Rc::new(b.to_vec());
        m.insert(b.to_vec(), r.clone());
        Obj::Kw(r)
    })
}

pub fn is_space(c: u8) -> bool {
    matches!(c, b' ' | b'\t' | b'\n' | b'\r' | 0x0b | 0x0c)
}
fn end_literal(c: u8) -> bool {
    matches!(c, b'#' | b'/' | b'%' | b'[' | b']' | b'(' | b')' | b'<' | b'>' | b'{' | b'}') || is_space(c)
}
fn is_hex(c: u8) -> bool {
    c.is_ascii_hexdigit()
}

#[derive(Clone, Copy, PartialEq)]
enum St {
    Main,
    Comment,
    Literal,
    LiteralHex,
    Number,
    Float,
    Keyword,
    Str,
    Str1,
    WOpen,
    WClose,
    HexStr,
}

pub enum Src {
    File { data: Rc<Vec<u8>>, fp: usize },
    Streams { list: Vec<Rc<Vec<u8>>>, istream: usize, cur: Option<(Rc<Vec<u8>>, usize)> },
}

pub struct Lexer {
    pub src: Src,
    pub eof: bool,
    pub buf: Vec<u8>,
    pub bufpos: usize,
    pub charpos: usize,
    st: St,
    curtoken: Vec<u8>,
    curtokenpos: usize,
    tokens: VecDeque<(usize, Obj)>,
    paren: i32,
    hex: Vec<u8>,
    oct: Vec<u8>,
}

fn py_float(b: &[u8]) -> Option<f64> {
    let s = std::str::from_utf8(b).ok()?;
    if !s.bytes().any(|c| c.is_ascii_digit()) {
        return None;
    }
    s.parse::<f64>().ok()
}

impl Lexer {
    pub fn new(src: Src) -> R<Lexer> {
        let mut l = Lexer { src, eof: false, buf: vec![], bufpos: 0, charpos: 0, st: St::Main, curtoken: vec![], curtokenpos: 0, tokens: VecDeque::new(), paren: 0, hex: vec![], oct: vec![] };
        l.seek(0)?;
        Ok(l)
    }
    pub fn from_data(data: Rc<Vec<u8>>) -> R<Lexer> {
        Lexer::new(Src::File { data, fp: 0 })
    }
    pub fn from_streams(list: Vec<Rc<Vec<u8>>>) -> R<Lexer> {
        let mut l = Lexer { src: Src::Streams { list, istream: 0, cur: None }, eof: false, buf: vec![], bufpos: 0, charpos: 0, st: St::Main, curtoken: vec![], curtokenpos: 0, tokens: VecDeque::new(), paren: 0, hex: vec![], oct: vec![] };
        l.seek(0)?;
        Ok(l)
    }
    fn fillfp(&mut self) -> R<bool> {
        if let Src::Streams { list, istream, cur } = &mut self.src {
            if cur.is_none() {
                if *istream < list.len() {
                    *cur = Some((list[*istream].clone(), 0));
                    *istream += 1;
                    return Ok(true);
                } else {
                    return Err(PErr::Eof);
                }
            }
        }
        Ok(false)
    }
    pub fn fp_tell(&self) -> usize {
        match &self.src {
            Src::File { fp, .. } => *fp,
            Src::Streams { cur, .. } => cur.as_ref().map(|c| c.1).unwrap_or(0),
        }
    }
    pub fn fp_seek(&mut self, pos: usize) {
        match &mut self.src {
            Src::File { fp, .. } => *fp = pos,
            Src::Streams { cur, .. } => {
                if let Some(c) = cur {
                    c.1 = pos
                }
            }
        }
    }
    fn fp_read(&mut self, n: usize) -> Vec<u8> {
        match &mut self.src {
            Src::File { data, fp } => {
                let a = (*fp).min(data.len());
                let b = (a + n).min(data.len());
                *fp = (*fp).max(a) + (b - a);
                if *fp < a {
                    *fp = a;
                }
                data[a..b].to_vec()
            }
            Src::Streams { cur, .. } => {
                if let Some(c) = cur {
                    let a = c.1.min(c.0.len());
                    let b = (a + n).min(c.0.len());
                    c.1 = a + (b - a);
                    c.0[a..b].to_vec()
                } else {
                    vec![]
                }
            }
        }
    }
    pub fn fp_read_exact_at(&mut self, pos: usize, n: usize) -> Vec<u8> {
        self.fp_seek(pos);
        self.fp_read(n)
    }
    pub fn data_len(&self) -> usize {
        match &self.src {
            Src::File { data, .. } => data.len(),
            Src::Streams { cur, .. } => cur.as_ref().map(|c| c.0.len()).unwrap_or(0),
        }
    }
    pub fn seek(&mut self, pos: usize) -> R<()> {
        if matches!(self.src, Src::Streams { .. }) {
            self.fillfp()?;
        }
        self.fp_seek(pos);
        self.bufpos = pos;
        self.buf.clear();
        self.charpos = 0;
        self.st = St::Main;
        self.curtoken.clear();
        self.curtokenpos = 0;
        self.tokens.clear();
        self.eof = false;
        Ok(())
    }
    pub fn fillbuf(&mut self) -> R<bool> {
        if self.charpos < self.buf.len() {
            return Ok(false);
        }
        if matches!(self.src, Src::Streams { .. }) {
            let mut new_stream;
            loop {
                new_stream = self.fillfp()?;
                self.bufpos = self.fp_tell();
                self.buf = self.fp_read(BUFSIZ);
                if !self.buf.is_empty() {
                    break;
                }
                if let Src::Streams { cur, .. } = &mut self.src {
                    *cur = None;
                }
            }
            self.charpos = 0;
            return Ok(new_stream);
        }
        self.bufpos = self.fp_tell();
        self.buf = self.fp_read(BUFSIZ);
        if self.buf.is_empty() {
            return Err(PErr::Eof);
        }
        self.charpos = 0;
        Ok(false)
    }
    pub fn nextline(&mut self) -> R<(usize, Vec<u8>)> {
        let mut linebuf: Vec<u8> = vec![];
        let linepos = self.bufpos + self.charpos;
        let mut eol = false;
        loop {
            self.fillbuf()?;
            if eol {
                let c = self.buf.get(self.charpos).copied();
                if c == Some(b'\n') {
                    linebuf.push(b'\n');
                    self.charpos += 1;
                }
                break;
            }
            let rest = &self.buf[self.charpos.min(self.buf.len())..];
            if let Some(p) = rest.iter().position(|&c| c == b'\r' || c == b'\n') {
                let end = self.charpos + p + 1;
                linebuf.extend_from_slice(&self.buf[self.charpos..end]);
                self.charpos = end;
                if linebuf.last() == Some(&b'\r') {
                    eol = true;
                } else {
                    break;
                }
            } else {
                linebuf.extend_from_slice(rest);
                self.charpos = self.buf.len();
            }
        }
        Ok((linepos, linebuf))
    }
    fn add_token(&mut self, o: Obj) {
        self.tokens.push_back((self.curtokenpos, o));
    }
    fn parse1(&mut self, s: &[u8], i: usize) -> R<usize> {
        match self.st {
            St::Main => self.p_main(s, i),
            St::Comment => self.p_comment(s, i),
            St::Literal => self.p_literal(s, i),
            St::LiteralHex => self.p_literal_hex(s, i),
            St::Number => self.p_number(s, i),
            St::Float => self.p_float(s, i),
            St::Keyword => self.p_keyword(s, i),
            St::Str => self.p_string(s, i),
            St::Str1 => self.p_string_1(s, i),
            St::WOpen => self.p_wopen(s, i),
            St::WClose => self.p_wclose(s, i),
            St::HexStr => self.p_hexstring(s, i),
        }
    }
    fn p_main(&mut self, s: &[u8], i: usize) -> R<usize> {
        let mut j = i;
        while j < s.len() && is_space(s[j]) {
            j += 1;
        }
        if j >= s.len() {
            return Ok(s.len());
        }
        let c = s[j];
        self.curtokenpos = self.bufpos + j;
        match c {
            b'%' => {
                self.curtoken = vec![b'%'];
                self.st = St::Comment;
            }
            b'/' => {
                self.curtoken.clear();
                self.st = St::Literal;
            }
            b'-' | b'+' | b'0'..=b'9' => {
                self.curtoken = vec![c];
                self.st = St::Number;
            }
            b'.' => {
                self.curtoken = vec![c];
                self.st = St::Float;
            }
            _ if c.is_ascii_alphabetic() => {
                self.curtoken = vec![c];
                self.st = St::Keyword;
            }
            b'(' => {
                self.curtoken.clear();
                self.paren = 1;
                self.st = St::Str;
            }
            b'<' => {
                self.curtoken.clear();
                self.st = St::WOpen;
            }
            b'>' => {
                self.curtoken.clear();
                self.st = St::WClose;
            }
            0 => {}
            _ => {
                self.add_token(kw(&[c]));
            }
        }
        Ok(j + 1)
    }
    fn p_comment(&mut self, s: &[u8], i: usize) -> R<usize> {
        let i = i.min(s.len());
        match s[i..].iter().position(|&c| c == b'\r' || c == b'\n') {
            None => {
                self.curtoken.extend_from_slice(&s[i..]);
                Ok(s.len())
            }
            Some(p) => {
                let j = i + p;
                self.curtoken.extend_from_slice(&s[i..j]);
                self.st = St::Main;
                Ok(j)
            }
        }
    }
    fn p_literal(&mut self, s: &[u8], i: usize) -> R<usize> {
        let i = i.min(s.len());
        match s[i..].iter().position(|&c| end_literal(c)) {
            None => {
                self.curtoken.extend_from_slice(&s[i..]);
                Ok(s.len())
            }
            Some(p) => {
                let j = i + p;
                self.curtoken.extend_from_slice(&s[i..j]);
                let c = s[j];
                if c == b'#' {
                    self.hex.clear();
                    self.st = St::LiteralHex;
                    return Ok(j + 1);
                }
                let name = Rc::new(std::mem::take(&mut self.curtoken));
                self.add_token(Obj::Name(name));
                self.st = St::Main;
                Ok(j)
            }
        }
    }
    fn p_literal_hex(&mut self, s: &[u8], i: usize) -> R<usize> {
        if let Some(&c) = s.get(i) {
            if is_hex(c) && self.hex.len() < 2 {
                self.hex.push(c);
                return Ok(i + 1);
            }
        }
        if !self.hex.is_empty() {
            let h = std::str::from_utf8(&self.hex).unwrap();
            let v = u8::from_str_radix(h, 16).map_err(|_| PErr::Bail("hex".into()))?;
            self.curtoken.push(v);
        }
        self.st = St::Literal;
        Ok(i)
    }
    fn p_number(&mut self, s: &[u8], i: usize) -> R<usize> {
        let i = i.min(s.len());
        match s[i..].iter().position(|c| !c.is_ascii_digit()) {
            None => {
                self.curtoken.extend_from_slice(&s[i..]);
                Ok(s.len())
            }
            Some(p) => {
                let j = i + p;
                self.curtoken.extend_from_slice(&s[i..j]);
                let c = s[j];
                if c == b'.' {
                    self.curtoken.push(c);
                    self.st = St::Float;
                    return Ok(j + 1);
                }
                let t = &self.curtoken;
                let digits = if !t.is_empty() && (t[0] == b'-' || t[0] == b'+') { &t[1..] } else { &t[..] };
                if !digits.is_empty() && digits.iter().all(|c| c.is_ascii_digit()) {
                    let st = std::str::from_utf8(t).unwrap();
                    match st.parse::<i64>() {
                        Ok(v) => {
                            if v.unsigned_abs() > (1u64 << 52) {
                                return bl("big int");
                            }
                            self.add_token(Obj::Int(v));
                        }
                        Err(_) => return bl("big int"),
                    }
                }
                self.st = St::Main;
                Ok(j)
            }
        }
    }
    fn p_float(&mut self, s: &[u8], i: usize) -> R<usize> {
        let i = i.min(s.len());
        match s[i..].iter().position(|c| !c.is_ascii_digit()) {
            None => {
                self.curtoken.extend_from_slice(&s[i..]);
                Ok(s.len())
            }
            Some(p) => {
                let j = i + p;
                self.curtoken.extend_from_slice(&s[i..j]);
                if let Some(f) = py_float(&self.curtoken) {
                    if !f.is_finite() {
                        return bl("inf float");
                    }
                    self.add_token(Obj::Real(f));
                }
                self.st = St::Main;
                Ok(j)
            }
        }
    }
    fn p_keyword(&mut self, s: &[u8], i: usize) -> R<usize> {
        let i = i.min(s.len());
        match s[i..].iter().position(|&c| end_literal(c)) {
            None => {
                self.curtoken.extend_from_slice(&s[i..]);
                Ok(s.len())
            }
            Some(p) => {
                let j = i + p;
                self.curtoken.extend_from_slice(&s[i..j]);
                let t = std::mem::take(&mut self.curtoken);
                if t == b"true" {
                    self.add_token(Obj::Bool(true));
                } else if t == b"false" {
                    self.add_token(Obj::Bool(false));
                } else {
                    self.add_token(kw(&t));
                }
                self.st = St::Main;
                Ok(j)
            }
        }
    }
    fn p_string(&mut self, s: &[u8], i: usize) -> R<usize> {
        let i = i.min(s.len());
        match s[i..].iter().position(|&c| c == b'(' || c == b')' || c == b'\\') {
            None => {
                self.curtoken.extend_from_slice(&s[i..]);
                Ok(s.len())
            }
            Some(p) => {
                let j = i + p;
                self.curtoken.extend_from_slice(&s[i..j]);
                let c = s[j];
                if c == b'\\' {
                    self.oct.clear();
                    self.st = St::Str1;
                    return Ok(j + 1);
                }
                if c == b'(' {
                    self.paren += 1;
                    self.curtoken.push(c);
                    return Ok(j + 1);
                }
                if c == b')' {
                    self.paren -= 1;
                    if self.paren != 0 {
                        self.curtoken.push(c);
                        return Ok(j + 1);
                    }
                }
                let t = std::mem::take(&mut self.curtoken);
                self.add_token(Obj::Str(Rc::new(t)));
                self.st = St::Main;
                Ok(j + 1)
            }
        }
    }
    fn p_string_1(&mut self, s: &[u8], i: usize) -> R<usize> {
        let c = s.get(i).copied();
        if let Some(c) = c {
            if (b'0'..=b'7').contains(&c) && self.oct.len() < 3 {
                self.oct.push(c);
                return Ok(i + 1);
            }
        }
        if !self.oct.is_empty() {
            let v = u32::from_str_radix(std::str::from_utf8(&self.oct).unwrap(), 8).unwrap();
            if v >= 256 {
                return bl("invalid octal");
            }
            self.curtoken.push(v as u8);
            self.st = St::Str;
            return Ok(i);
        }
        let mut i = i;
        if let Some(c) = c {
            let esc = match c {
                b'b' => Some(8u8),
                b't' => Some(9),
                b'n' => Some(10),
                b'f' => Some(12),
                b'r' => Some(13),
                b'(' => Some(40),
                b')' => Some(41),
                b'\\' => Some(92),
                _ => None,
            };
            if let Some(e) = esc {
                self.curtoken.push(e);
            } else if c == b'\r' && s.len() > i + 1 && s[i + 1] == b'\n' {
                i += 1;
            }
        }
        self.st = St::Str;
        Ok(i + 1)
    }
    fn p_wopen(&mut self, s: &[u8], i: usize) -> R<usize> {
        let c = s.get(i).copied();
        let mut i = i;
        if c == Some(b'<') {
            self.add_token(kw(b"<<"));
            self.st = St::Main;
            i += 1;
        } else {
            self.st = St::HexStr;
        }
        Ok(i)
    }
    fn p_wclose(&mut self, s: &[u8], i: usize) -> R<usize> {
        let c = s.get(i).copied();
        let mut i = i;
        if c == Some(b'>') {
            self.add_token(kw(b">>"));
            i += 1;
        }
        self.st = St::Main;
        Ok(i)
    }
    fn p_hexstring(&mut self, s: &[u8], i: usize) -> R<usize> {
        let i = i.min(s.len());
        match s[i..].iter().position(|&c| !(is_space(c) || is_hex(c))) {
            None => {
                self.curtoken.extend_from_slice(&s[i..]);
                Ok(s.len())
            }
            Some(p) => {
                let j = i + p;
                self.curtoken.extend_from_slice(&s[i..j]);
                let digits: Vec<u8> = self.curtoken.iter().copied().filter(|&c| !is_space(c)).collect();
                let mut out = vec![];
                let mut k = 0;
                while k < digits.len() {
                    let h = if k + 1 < digits.len() { std::str::from_utf8(&digits[k..k + 2]).unwrap() } else { std::str::from_utf8(&digits[k..k + 1]).unwrap() };
                    out.push(u8::from_str_radix(h, 16).unwrap());
                    k += 2;
                }
                self.curtoken.clear();
                self.add_token(Obj::Str(Rc::new(out)));
                self.st = St::Main;
                Ok(j)
            }
        }
    }
    fn fast_token(&mut self) -> R<Option<(usize, Obj)>> {
        let n = self.buf.len();
        let mut j = self.charpos;
        loop {
            let buf = &self.buf;
            while j < n && is_space(buf[j]) {
                j += 1;
            }
            if j >= n {
                self.charpos = j;
                return Ok(None);
            }
            let c = buf[j];
            let tok: Obj;
            let end: usize;
            match c {
                b'-' | b'+' | b'0'..=b'9' | b'.' => {
                    let mut k = j + 1;
                    while k < n && buf[k].is_ascii_digit() {
                        k += 1;
                    }
                    if k >= n {
                        self.charpos = j;
                        return Ok(None);
                    }
                    if c == b'.' || buf[k] == b'.' {
                        let mut m = if c == b'.' { k } else { k + 1 };
                        while m < n && buf[m].is_ascii_digit() {
                            m += 1;
                        }
                        if m >= n {
                            self.charpos = j;
                            return Ok(None);
                        }
                        match py_float(&buf[j..m]) {
                            Some(f) => {
                                if !f.is_finite() {
                                    return bl("inf float");
                                }
                                tok = Obj::Real(f);
                            }
                            None => {
                                j = m;
                                continue;
                            }
                        }
                        end = m;
                    } else {
                        let t = &buf[j..k];
                        let digits = if t[0] == b'-' || t[0] == b'+' { &t[1..] } else { t };
                        if digits.is_empty() {
                            j = k;
                            continue;
                        }
                        let v: i64 = match std::str::from_utf8(t).unwrap().parse() {
                            Ok(v) => v,
                            Err(_) => return bl("big int"),
                        };
                        if v.unsigned_abs() > (1u64 << 52) {
                            return bl("big int");
                        }
                        tok = Obj::Int(v);
                        end = k;
                    }
                }
                _ if c.is_ascii_alphabetic() => {
                    let mut k = j + 1;
                    while k < n && !end_literal(buf[k]) {
                        k += 1;
                    }
                    if k >= n {
                        self.charpos = j;
                        return Ok(None);
                    }
                    let t = &buf[j..k];
                    tok = if t == b"true" {
                        Obj::Bool(true)
                    } else if t == b"false" {
                        Obj::Bool(false)
                    } else {
                        kw(t)
                    };
                    end = k;
                }
                b'/' => {
                    let mut k = j + 1;
                    while k < n && !end_literal(buf[k]) {
                        k += 1;
                    }
                    if k >= n || buf[k] == b'#' {
                        self.charpos = j;
                        return Ok(None);
                    }
                    tok = Obj::Name(Rc::new(buf[j + 1..k].to_vec()));
                    end = k;
                }
                b'(' => {
                    let mut k = j + 1;
                    while k < n && !matches!(buf[k], b'(' | b')' | b'\\') {
                        k += 1;
                    }
                    if k >= n || buf[k] != b')' {
                        self.charpos = j;
                        return Ok(None);
                    }
                    tok = Obj::Str(Rc::new(buf[j + 1..k].to_vec()));
                    end = k + 1;
                }
                b'<' => {
                    if j + 1 < n && buf[j + 1] == b'<' {
                        tok = kw(b"<<");
                        end = j + 2;
                    } else {
                        let mut k = j + 1;
                        while k < n && (is_space(buf[k]) || is_hex(buf[k])) {
                            k += 1;
                        }
                        if k + 1 >= n || buf[k] != b'>' || buf[k + 1] == b'>' {
                            self.charpos = j;
                            return Ok(None);
                        }
                        let mut out = Vec::with_capacity((k - j) / 2 + 1);
                        let mut hi: Option<u8> = None;
                        for &d in &buf[j + 1..k] {
                            if is_space(d) {
                                continue;
                            }
                            let v = (d as char).to_digit(16).unwrap() as u8;
                            match hi.take() {
                                Some(h) => out.push((h << 4) | v),
                                None => hi = Some(v),
                            }
                        }
                        if let Some(h) = hi {
                            out.push(h);
                        }
                        tok = Obj::Str(Rc::new(out));
                        end = k + 1;
                    }
                }
                b'>' => {
                    if j + 1 < n && buf[j + 1] == b'>' {
                        tok = kw(b">>");
                        end = j + 2;
                    } else {
                        self.charpos = j;
                        return Ok(None);
                    }
                }
                b'[' | b']' | b'{' | b'}' => {
                    tok = kw(&[c]);
                    end = j + 1;
                }
                _ => {
                    self.charpos = j;
                    return Ok(None);
                }
            }
            self.curtokenpos = self.bufpos + j;
            self.charpos = end;
            return Ok(Some((self.curtokenpos, tok)));
        }
    }
    pub fn nexttoken(&mut self) -> R<(usize, Obj)> {
        if self.eof {
            return Err(PErr::Eof);
        }
        while self.tokens.is_empty() {
            if self.st == St::Main && self.charpos < self.buf.len() {
                if let Some(t) = self.fast_token()? {
                    return Ok(t);
                }
            }
            match self.fillbuf() {
                Ok(changed) => {
                    let buf = std::mem::take(&mut self.buf);
                    let r = if changed && !self.curtoken.is_empty() {
                        self.parse1(b"\n", 0).map(|_| ())
                    } else {
                        let cp = self.charpos;
                        self.parse1(&buf, cp).map(|n| self.charpos = n)
                    };
                    self.buf = buf;
                    r?;
                }
                Err(PErr::Eof) => {
                    self.charpos = self.parse1(b"\n", 0)?;
                    self.eof = true;
                    if self.tokens.is_empty() {
                        return Err(PErr::Eof);
                    }
                }
                Err(e) => return Err(e),
            }
        }
        Ok(self.tokens.pop_front().unwrap())
    }
}

pub type Entry = (usize, Obj);

pub trait Ctx {
    fn int_len(&self, o: &Obj) -> R<i64>;
}
pub struct NoCtx;
impl Ctx for NoCtx {
    fn int_len(&self, _o: &Obj) -> R<i64> {
        bl("no document context")
    }
}
pub fn find_sub(h: &[u8], n: &[u8]) -> Option<usize> {
    if n.is_empty() || h.len() < n.len() {
        return None;
    }
    h.windows(n.len()).position(|w| w == n)
}

#[derive(Clone, Copy, PartialEq)]
pub enum Mode {
    Pdf,
    PdfStream,
    Content,
    Plain,
}

pub struct StackParser {
    pub lx: Lexer,
    pub mode: Mode,
    pub fallback: bool,
    pub context: Vec<(usize, Option<u8>, Vec<Entry>)>,
    pub curtype: Option<u8>,
    pub curstack: Vec<Entry>,
    pub results: VecDeque<Entry>,
    pub kw_owner: Option<Box<dyn FnMut(&mut Vec<Entry>, &mut VecDeque<Entry>, usize, &[u8]) -> R<bool>>>,
}

impl StackParser {
    pub fn new(lx: Lexer, mode: Mode) -> StackParser {
        StackParser { lx, mode, fallback: false, context: vec![], curtype: None, curstack: vec![], results: VecDeque::new(), kw_owner: None }
    }
    pub fn reset(&mut self) {
        self.context.clear();
        self.curtype = None;
        self.curstack.clear();
        self.results.clear();
    }
    pub fn seek(&mut self, pos: usize) -> R<()> {
        self.lx.seek(pos)?;
        self.reset();
        Ok(())
    }
    pub fn push(&mut self, e: Entry) {
        self.curstack.push(e);
    }
    pub fn pop(&mut self, n: usize) -> Vec<Entry> {
        let len = self.curstack.len();
        let start = len.saturating_sub(n);
        self.curstack.split_off(start)
    }
    pub fn popall(&mut self) -> Vec<Entry> {
        std::mem::take(&mut self.curstack)
    }
    fn start_type(&mut self, pos: usize, t: u8) {
        let old = std::mem::take(&mut self.curstack);
        self.context.push((pos, self.curtype, old));
        self.curtype = Some(t);
    }
    fn end_type(&mut self, t: u8) -> R<(usize, Vec<Obj>)> {
        if self.curtype != Some(t) {
            return Err(PErr::Bail("type mismatch".into()));
        }
        let objs: Vec<Obj> = self.curstack.iter().map(|(_, o)| o.clone()).collect();
        let (pos, ct, cs) = self.context.pop().unwrap();
        self.curtype = ct;
        self.curstack = cs;
        Ok((pos, objs))
    }
    pub fn nextobject(&mut self, cx: &dyn Ctx) -> R<Entry> {
        while self.results.is_empty() {
            let (pos, tok) = self.lx.nexttoken()?;
            if self.mode == Mode::Content && self.context.is_empty() && self.curstack.is_empty() {
                match &tok {
                    Obj::Int(_) | Obj::Real(_) | Obj::Bool(_) | Obj::Str(_) | Obj::Name(_) => return Ok((pos, tok)),
                    Obj::Kw(k) if !matches!(k.as_slice(), b"[" | b"]" | b"<<" | b">>" | b"{" | b"}" | b"BI" | b"ID") => return Ok((pos, tok)),
                    _ => {}
                }
            }
            match &tok {
                Obj::Int(_) | Obj::Real(_) | Obj::Bool(_) | Obj::Str(_) | Obj::Name(_) => self.push((pos, tok)),
                Obj::Kw(k) => {
                    let k: &[u8] = k;
                    match k {
                        b"[" => self.start_type(pos, b'a'),
                        b"]" => {
                            let (p, objs) = self.end_type(b'a')?;
                            self.push((p, Obj::Arr(Rc::new(objs))));
                        }
                        b"<<" => self.start_type(pos, b'd'),
                        b">>" => {
                            let (p, objs) = self.end_type(b'd')?;
                            if objs.len() % 2 != 0 {
                                return bl("Invalid dictionary construct");
                            }
                            let mut pairs: Vec<(Rc<str>, Obj)> = Vec::with_capacity(objs.len() / 2);
                            for ch in objs.chunks(2) {
                                let kname = match &ch[0] {
                                    Obj::Name(n) => name_str(n),
                                    _ => return bl("dict key not a literal"),
                                };
                                if !ch[1].is_null() {
                                    pairs.push((Rc::from(kname.as_str()), ch[1].clone()));
                                }
                            }
                            self.push((p, Obj::Dict(Rc::new(Dict::build(pairs)))));
                        }
                        b"{" => self.start_type(pos, b'p'),
                        b"}" => {
                            let (p, objs) = self.end_type(b'p')?;
                            self.push((p, Obj::Arr(Rc::new(objs))));
                        }
                        _ => self.do_keyword(pos, &tok, cx)?,
                    }
                }
                _ => return bl("unknown token"),
            }
            if self.context.is_empty() {
                self.flush();
            }
        }
        Ok(self.results.pop_front().unwrap())
    }
    fn flush(&mut self) {
        match self.mode {
            Mode::PdfStream | Mode::Content => {
                let all = self.popall();
                self.results.extend(all);
            }
            _ => {}
        }
    }
    fn do_keyword(&mut self, pos: usize, tok: &Obj, cx: &dyn Ctx) -> R<()> {
        let k: &[u8] = match tok {
            Obj::Kw(k) => k,
            _ => unreachable!(),
        };
        match self.mode {
            Mode::Plain => {
                if let Some(mut f) = self.kw_owner.take() {
                    let r = f(&mut self.curstack, &mut self.results, pos, k);
                    self.kw_owner = Some(f);
                    r?;
                }
                Ok(())
            }
            Mode::Pdf => self.do_kw_pdf(pos, tok, k, cx),
            Mode::PdfStream => {
                match k {
                    b"R" => {
                        let two = self.pop(2);
                        if two.len() != 2 {
                            return bl("R with <2 operands");
                        }
                        match &two[0].1 {
                            Obj::Int(i) if *i >= 0 => self.push((pos, Obj::Ref(*i as u32))),
                            _ => return bl("R objid"),
                        }
                    }
                    b"obj" | b"endobj" => {}
                    _ => self.push((pos, tok.clone())),
                }
                Ok(())
            }
            Mode::Content => {
                match k {
                    b"BI" => self.start_type(pos, b'i'),
                    b"ID" => return self.do_id(pos),
                    _ => self.push((pos, tok.clone())),
                }
                Ok(())
            }
        }
    }
    fn do_kw_pdf(&mut self, pos: usize, tok: &Obj, k: &[u8], cx: &dyn Ctx) -> R<()> {
        match k {
            b"xref" | b"startxref" => {
                let p = self.pop(1);
                self.results.extend(p);
            }
            b"endobj" => {
                let p = self.pop(4);
                self.results.extend(p);
            }
            b"null" => self.push((pos, Obj::Null)),
            b"R" => {
                if self.curstack.len() >= 2 {
                    let two = self.pop(2);
                    match &two[0].1 {
                        Obj::Int(i) if *i >= 0 && *i < u32::MAX as i64 => self.push((pos, Obj::Ref(*i as u32))),
                        _ => return bl("R objid"),
                    }
                }
            }
            b"stream" => return self.do_stream(pos, cx),
            _ => self.push((pos, tok.clone())),
        }
        Ok(())
    }
    fn do_stream(&mut self, pos: usize, cx: &dyn Ctx) -> R<()> {
        let popped = self.pop(1);
        if popped.len() != 1 {
            return bl("Invalid stream dictionary");
        }
        let dic = match &popped[0].1 {
            Obj::Dict(d) => d.clone(),
            _ => return bl("stream dict not a dict"),
        };
        if self.fallback {
            return bl("fallback parser");
        }
        let mut objlen: i64 = 0;
        if let Some(l) = dic.get("Length") {
            objlen = cx.int_len(l)?;
        }
        if objlen < 0 {
            return bl("negative Length");
        }
        let mut objlen = objlen as usize;
        self.seek(pos)?;
        let line = match self.lx.nextline() {
            Ok((_, l)) => l,
            Err(PErr::Eof) => return Ok(()),
            Err(e) => return Err(e),
        };
        let pos = pos + line.len();
        let data = self.lx.fp_read_exact_at(pos, objlen);
        self.seek(pos + objlen)?;
        loop {
            let line = match self.lx.nextline() {
                Ok((_, l)) => l,
                Err(PErr::Eof) => break,
                Err(e) => return Err(e),
            };
            if let Some(i) = find_sub(&line, b"endstream") {
                objlen += i;
                break;
            }
            objlen += line.len();
        }
        self.seek(pos + objlen)?;
        let st = Stream::new(dic, data);
        self.push((pos, Obj::Stream(Rc::new(st))));
        Ok(())
    }
    fn do_id(&mut self, pos: usize) -> R<()> {
        let (_, objs) = self.end_type(b'i')?;
        if objs.len() % 2 != 0 {
            return bl("inline dict odd");
        }
        let mut pairs: Vec<(Rc<str>, Obj)> = vec![];
        for ch in objs.chunks(2) {
            let kname = match &ch[0] {
                Obj::Name(n) => name_str(n),
                _ => return bl("inline key"),
            };
            match &ch[1] {
                Obj::Ref(_) => return bl("inline ref"),
                v => pairs.push((Rc::from(kname.as_str()), v.clone())),
            }
        }
        let d = Dict::build(pairs);
        let mut eos: &[u8] = b"EI";
        if let Some(f) = d.get("F") {
            match f {
                Obj::Name(n) => {
                    if n.as_slice() == b"ASCII85Decode" || n.as_slice() == b"A85" {
                        eos = b"~>";
                    }
                }
                Obj::Arr(a) => match a.first() {
                    Some(Obj::Name(n)) => {
                        if n.as_slice() == b"ASCII85Decode" || n.as_slice() == b"A85" {
                            eos = b"~>";
                        }
                    }
                    _ => return bl("inline filter array"),
                },
                _ => return bl("inline filter"),
            }
        }
        let (p2, mut data) = self.get_inline_data(pos + 3, eos)?;
        if eos != b"EI" {
            data.extend_from_slice(eos);
        }
        let st = Stream::new(Rc::new(d), data);
        self.push((p2, Obj::Stream(Rc::new(st))));
        Ok(())
    }
    pub fn get_inline_data(&mut self, pos: usize, target: &[u8]) -> R<(usize, Vec<u8>)> {
        self.seek(pos)?;
        let mut i = 0usize;
        let mut data: Vec<u8> = vec![];
        while i <= target.len() {
            self.lx.fillbuf()?;
            if i > 0 {
                let ci = self.lx.buf[self.lx.charpos];
                data.push(ci);
                self.lx.charpos += 1;
                if (target.len() <= i && is_space(ci)) || (i < target.len() && ci == target[i]) {
                    i += 1;
                } else {
                    i = 0;
                }
            } else {
                let cp = self.lx.charpos;
                match self.lx.buf[cp..].iter().position(|&c| c == target[0]) {
                    Some(j) => {
                        data.extend_from_slice(&self.lx.buf[cp..cp + j + 1]);
                        self.lx.charpos = cp + j + 1;
                        i = 1;
                    }
                    None => {
                        data.extend_from_slice(&self.lx.buf[cp..]);
                        self.lx.charpos = self.lx.buf.len();
                    }
                }
            }
        }
        let keep = data.len().saturating_sub(target.len() + 1);
        data.truncate(keep);
        let data = strip_eol_re(&data);
        Ok((pos, data))
    }
}

pub struct RevLines {
    data: Rc<Vec<u8>>,
    pos: usize,
    buf: Vec<u8>,
    s: Vec<u8>,
    have_s: bool,
}
impl RevLines {
    pub fn new(data: Rc<Vec<u8>>) -> RevLines {
        let pos = data.len();
        RevLines { data, pos, buf: vec![], s: vec![], have_s: false }
    }
}
impl Iterator for RevLines {
    type Item = Vec<u8>;
    fn next(&mut self) -> Option<Vec<u8>> {
        loop {
            if self.have_s {
                let n = self.s.iter().rposition(|&c| c == b'\r' || c == b'\n');
                match n {
                    None => {
                        let mut nb = std::mem::take(&mut self.s);
                        nb.extend_from_slice(&self.buf);
                        self.buf = nb;
                        self.have_s = false;
                    }
                    Some(n) => {
                        let mut line = self.s[n..].to_vec();
                        line.extend_from_slice(&self.buf);
                        self.s.truncate(n);
                        self.buf = vec![];
                        return Some(line);
                    }
                }
            } else {
                if self.pos == 0 {
                    return None;
                }
                let prevpos = self.pos;
                self.pos = self.pos.saturating_sub(BUFSIZ);
                self.s = self.data[self.pos..prevpos].to_vec();
                if self.s.is_empty() {
                    return None;
                }
                self.have_s = true;
            }
        }
    }
}

pub fn strip_eol_re(data: &[u8]) -> Vec<u8> {
    let n = data.len();
    let dollar = |p: usize| p == n || (p + 1 == n && data[p] == b'\n');
    let mut out = Vec::with_capacity(n);
    let mut i = 0;
    while i < n {
        if i + 1 < n && data[i] == b'\r' && data[i + 1] == b'\n' && dollar(i + 2) {
            i += 2;
            continue;
        }
        if (data[i] == b'\r' || data[i] == b'\n') && dollar(i + 1) {
            i += 1;
            continue;
        }
        out.push(data[i]);
        i += 1;
    }
    out
}

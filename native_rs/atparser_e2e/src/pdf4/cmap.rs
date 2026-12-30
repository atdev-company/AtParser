// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-FileCopyrightText: Copyright (c) 2004-2016 Yusuke Shinyama
// SPDX-FileCopyrightText: Copyright (c) 2015 Jeremy Singer-Vine
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0 AND MIT
// Derived from pdfminer.six (MIT, (c) Yusuke Shinyama) and pdfplumber (MIT, (c) Jeremy Singer-Vine), translated to Rust. See THIRD_PARTY_NOTICES.
use super::enc::*;
use super::lex::*;
use super::obj::*;
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

pub enum J {
    Null,
    Bool(bool),
    Int(i64),
    Str(String),
    Arr(Vec<J>),
    Obj(Vec<(String, J)>),
}
struct JP<'a> {
    s: &'a [u8],
    i: usize,
}
impl<'a> JP<'a> {
    fn skip(&mut self) -> R<()> {
        self.ws();
        let s = self.s;
        let mut depth = 0usize;
        loop {
            let c = *s.get(self.i).ok_or(PErr::Bail("json eof".into()))?;
            match c {
                b'"' => {
                    self.i += 1;
                    while *s.get(self.i).ok_or(PErr::Bail("json eof".into()))? != b'"' {
                        if s[self.i] == b'\\' {
                            self.i += 1;
                        }
                        self.i += 1;
                    }
                    self.i += 1;
                    if depth == 0 {
                        return Ok(());
                    }
                }
                b'{' | b'[' => {
                    depth += 1;
                    self.i += 1;
                }
                b'}' | b']' => {
                    depth -= 1;
                    self.i += 1;
                    if depth == 0 {
                        return Ok(());
                    }
                }
                b',' | b':' | b' ' | b'\n' | b'\t' | b'\r' => {
                    self.i += 1;
                }
                _ => {
                    while self.i < s.len() && !matches!(s[self.i], b',' | b'}' | b']' | b' ' | b'\n') {
                        self.i += 1;
                    }
                    if depth == 0 {
                        return Ok(());
                    }
                }
            }
        }
    }
    fn cid_map(&mut self) -> R<UM> {
        let s = self.s;
        if s.get(self.i) != Some(&b'{') {
            return bl("CID2UNICHR type");
        }
        self.i += 1;
        let mut m = UM::default();
        self.ws();
        if s.get(self.i) == Some(&b'}') {
            self.i += 1;
            return Ok(m);
        }
        loop {
            self.ws();
            if s.get(self.i) != Some(&b'"') {
                return bl("cid key");
            }
            self.i += 1;
            let st = self.i;
            while s.get(self.i).copied().ok_or(PErr::Bail("json eof".into()))? != b'"' {
                self.i += 1;
            }
            let key: i64 = std::str::from_utf8(&s[st..self.i]).ok().and_then(|t| t.parse().ok()).ok_or(PErr::Bail("cid key".into()))?;
            self.i += 1;
            self.ws();
            if s.get(self.i) != Some(&b':') {
                return bl("json colon");
            }
            self.i += 1;
            self.ws();
            if s.get(self.i) != Some(&b'"') {
                return bl("cid2unichr val");
            }
            let vs = self.i + 1;
            let mut e = vs;
            let mut plain = true;
            loop {
                let c = *s.get(e).ok_or(PErr::Bail("json eof".into()))?;
                if c == b'"' {
                    break;
                }
                if c == b'\\' {
                    plain = false;
                    e += 2;
                    continue;
                }
                e += 1;
            }
            if plain {
                match std::str::from_utf8(&s[vs..e]) {
                    Ok(t) => {
                        m.insert(key, Rc::from(t));
                    }
                    Err(_) => return bl("json utf8"),
                }
                self.i = e + 1;
            } else {
                match self.val()? {
                    J::Str(t) => {
                        m.insert(key, Rc::from(t.as_str()));
                    }
                    _ => return bl("cid2unichr val"),
                }
            }
            self.ws();
            match s.get(self.i) {
                Some(b',') => self.i += 1,
                Some(b'}') => {
                    self.i += 1;
                    return Ok(m);
                }
                _ => return bl("json obj"),
            }
        }
    }
    fn ws(&mut self) {
        while self.i < self.s.len() && matches!(self.s[self.i], b' ' | b'\n' | b'\t' | b'\r') {
            self.i += 1;
        }
    }
    fn val(&mut self) -> R<J> {
        self.ws();
        if self.i >= self.s.len() {
            return bl("json eof");
        }
        match self.s[self.i] {
            b'{' => {
                self.i += 1;
                let mut items = vec![];
                self.ws();
                if self.s.get(self.i) == Some(&b'}') {
                    self.i += 1;
                    return Ok(J::Obj(items));
                }
                loop {
                    self.ws();
                    let k = match self.val()? {
                        J::Str(s) => s,
                        _ => return bl("json key"),
                    };
                    self.ws();
                    if self.s.get(self.i) != Some(&b':') {
                        return bl("json colon");
                    }
                    self.i += 1;
                    let v = self.val()?;
                    items.push((k, v));
                    self.ws();
                    match self.s.get(self.i) {
                        Some(b',') => self.i += 1,
                        Some(b'}') => {
                            self.i += 1;
                            return Ok(J::Obj(items));
                        }
                        _ => return bl("json obj"),
                    }
                }
            }
            b'[' => {
                self.i += 1;
                let mut items = vec![];
                self.ws();
                if self.s.get(self.i) == Some(&b']') {
                    self.i += 1;
                    return Ok(J::Arr(items));
                }
                loop {
                    items.push(self.val()?);
                    self.ws();
                    match self.s.get(self.i) {
                        Some(b',') => self.i += 1,
                        Some(b']') => {
                            self.i += 1;
                            return Ok(J::Arr(items));
                        }
                        _ => return bl("json arr"),
                    }
                }
            }
            b'"' => {
                self.i += 1;
                let mut out: Vec<u16> = vec![];
                loop {
                    let c = *self.s.get(self.i).ok_or(PErr::Bail("json str".into()))?;
                    self.i += 1;
                    match c {
                        b'"' => break,
                        b'\\' => {
                            let e = *self.s.get(self.i).ok_or(PErr::Bail("json esc".into()))?;
                            self.i += 1;
                            match e {
                                b'n' => out.push(10),
                                b't' => out.push(9),
                                b'r' => out.push(13),
                                b'b' => out.push(8),
                                b'f' => out.push(12),
                                b'/' => out.push(b'/' as u16),
                                b'\\' => out.push(b'\\' as u16),
                                b'"' => out.push(b'"' as u16),
                                b'u' => {
                                    let h = std::str::from_utf8(self.s.get(self.i..self.i + 4).ok_or(PErr::Bail("json u".into()))?).map_err(|_| PErr::Bail("json u".into()))?;
                                    out.push(u16::from_str_radix(h, 16).map_err(|_| PErr::Bail("json u".into()))?);
                                    self.i += 4;
                                }
                                _ => return bl("json esc"),
                            }
                        }
                        _ => {
                            let start = self.i - 1;
                            let len = if c < 0x80 { 1 } else if c >> 5 == 6 { 2 } else if c >> 4 == 14 { 3 } else { 4 };
                            let end = start + len;
                            let t = std::str::from_utf8(self.s.get(start..end).ok_or(PErr::Bail("json utf8".into()))?).map_err(|_| PErr::Bail("json utf8".into()))?;
                            out.extend(t.encode_utf16());
                            self.i = end;
                        }
                    }
                }
                match String::from_utf16(&out) {
                    Ok(s) => Ok(J::Str(s)),
                    Err(_) => bl("json lone surrogate"),
                }
            }
            b't' if self.s[self.i..].starts_with(b"true") => {
                self.i += 4;
                Ok(J::Bool(true))
            }
            b'f' if self.s[self.i..].starts_with(b"false") => {
                self.i += 5;
                Ok(J::Bool(false))
            }
            b'n' if self.s[self.i..].starts_with(b"null") => {
                self.i += 4;
                Ok(J::Null)
            }
            b'-' | b'0'..=b'9' => {
                let st = self.i;
                self.i += 1;
                while self.i < self.s.len() && self.s[self.i].is_ascii_digit() {
                    self.i += 1;
                }
                if self.i < self.s.len() && matches!(self.s[self.i], b'.' | b'e' | b'E') {
                    return bl("json float");
                }
                std::str::from_utf8(&self.s[st..self.i]).unwrap().parse::<i64>().map(J::Int).map_err(|_| PErr::Bail("json int".into()))
            }
            _ => bl("json value"),
        }
    }
}
pub fn json_parse(s: &[u8]) -> R<J> {
    let mut p = JP { s, i: 0 };
    let v = p.val()?;
    p.ws();
    if p.i != s.len() {
        return bl("json trailing");
    }
    Ok(v)
}

pub fn gunzip(d: &[u8]) -> R<Vec<u8>> {
    if d.len() < 18 || d[0] != 0x1f || d[1] != 0x8b || d[2] != 8 {
        return bl("gzip header");
    }
    let flg = d[3];
    let mut p = 10usize;
    if flg & 4 != 0 {
        let xl = d[p] as usize | (d[p + 1] as usize) << 8;
        p += 2 + xl;
    }
    if flg & 8 != 0 {
        while d[p] != 0 {
            p += 1;
        }
        p += 1;
    }
    if flg & 16 != 0 {
        while d[p] != 0 {
            p += 1;
        }
        p += 1;
    }
    if flg & 2 != 0 {
        p += 2;
    }
    miniz_oxide::inflate::decompress_to_vec_with_limit(&d[p..d.len() - 8], 1usize << 30).map_err(|_| PErr::Bail("gunzip".into()))
}

pub enum Node {
    Leaf(i64),
    Branch(Trie),
}
#[derive(Default)]
pub struct Trie {
    pub m: HashMap<i64, Node>,
}
pub struct PyCMap {
    pub code2cid: Trie,
    pub vertical: bool,
}
pub type UM = HashMap<i64, Rc<str>, super::lex::FxB>;
pub struct UniMap {
    pub m: Rc<UM>,
    pub identity: bool,
}

pub enum CMap {
    IdentityH,
    IdentityV,
    ByteH,
    ByteV,
    Table(Rc<PyCMap>),
    Empty,
}
impl CMap {
    pub fn is_vertical(&self) -> bool {
        match self {
            CMap::IdentityV | CMap::ByteV => true,
            CMap::Table(t) => t.vertical,
            _ => false,
        }
    }
    pub fn decode(&self, code: &[u8]) -> Vec<i64> {
        match self {
            CMap::IdentityH | CMap::IdentityV => {
                let n = code.len() / 2;
                (0..n).map(|i| ((code[2 * i] as i64) << 8) | code[2 * i + 1] as i64).collect()
            }
            CMap::ByteH | CMap::ByteV => code.iter().map(|&c| c as i64).collect(),
            CMap::Empty => vec![],
            CMap::Table(t) => {
                let mut out = vec![];
                let mut d = &t.code2cid;
                for &i in code {
                    if let Some(x) = d.m.get(&(i as i64)) {
                        match x {
                            Node::Leaf(c) => {
                                out.push(*c);
                                d = &t.code2cid;
                            }
                            Node::Branch(b) => d = b,
                        }
                    } else {
                        d = &t.code2cid;
                    }
                }
                out
            }
        }
    }
}

thread_local! {
    static CMAP_CACHE: RefCell<HashMap<String, Rc<PyCMap>>> = RefCell::new(HashMap::new());
    static UMAP_CACHE: RefCell<HashMap<(String, bool), Rc<UM>>> = RefCell::new(HashMap::new());
    pub static CMAP_DIR: RefCell<String> = RefCell::new(String::new());
}

fn load_raw(name: &str) -> R<Option<Vec<u8>>> {
    let name = name.replace('\0', "");
    if name.contains('/') || name.contains("..") || name.is_empty() {
        return bl("cmap name path");
    }
    let mut dirs: Vec<String> = vec![];
    dirs.push(std::env::var("CMAP_PATH").unwrap_or_else(|_| "/usr/share/pdfminer/".to_string()));
    dirs.push(CMAP_DIR.with(|d| d.borrow().clone()));
    for d in dirs {
        if d.is_empty() {
            continue;
        }
        let p = std::path::Path::new(&d).join(format!("{}.json.gz", name));
        if p.exists() {
            let raw = std::fs::read(&p).map_err(|_| PErr::Bail("cmap read".into()))?;
            return Ok(Some(gunzip(&raw)?));
        }
    }
    Ok(None)
}

fn load_json(name: &str) -> R<Option<J>> {
    match load_raw(name)? {
        Some(t) => Ok(Some(json_parse(&t)?)),
        None => Ok(None),
    }
}

fn conv_trie(j: &J) -> R<Trie> {
    let mut t = Trie::default();
    if let J::Obj(items) = j {
        for (k, v) in items {
            let key: i64 = k.parse().map_err(|_| PErr::Bail("code2cid key".into()))?;
            let node = match v {
                J::Int(c) => Node::Leaf(*c),
                J::Obj(_) => Node::Branch(conv_trie(v)?),
                _ => return bl("code2cid val"),
            };
            t.m.insert(key, node);
        }
        Ok(t)
    } else {
        bl("code2cid not obj")
    }
}

pub fn get_cmap(name: &str) -> R<Option<CMap>> {
    match name {
        "Identity-H" => return Ok(Some(CMap::IdentityH)),
        "Identity-V" => return Ok(Some(CMap::IdentityV)),
        "OneByteIdentityH" => return Ok(Some(CMap::ByteH)),
        "OneByteIdentityV" => return Ok(Some(CMap::ByteV)),
        _ => {}
    }
    if let Some(c) = CMAP_CACHE.with(|m| m.borrow().get(name).cloned()) {
        return Ok(Some(CMap::Table(c)));
    }
    let j = match load_json(name)? {
        Some(j) => j,
        None => return Ok(None),
    };
    let items = match &j {
        J::Obj(i) => i,
        _ => return bl("cmap json"),
    };
    let mut code2cid = Trie::default();
    let mut vertical = false;
    let mut has_c2c = false;
    for (k, v) in items {
        if k == "CODE2CID" {
            has_c2c = true;
            match v {
                J::Obj(o) if o.is_empty() => {}
                J::Obj(_) => code2cid = conv_trie(v)?,
                _ => return bl("CODE2CID type"),
            }
        } else if k == "IS_VERTICAL" {
            vertical = match v {
                J::Bool(b) => *b,
                J::Int(i) => *i != 0,
                _ => return bl("IS_VERTICAL"),
            };
        }
    }
    if !has_c2c {
        return bl("no CODE2CID");
    }
    let c = Rc::new(PyCMap { code2cid, vertical });
    CMAP_CACHE.with(|m| m.borrow_mut().insert(name.to_string(), c.clone()));
    Ok(Some(CMap::Table(c)))
}

pub fn get_unicode_map(name: &str, vertical: bool) -> R<Option<UniMap>> {
    if let Some(c) = UMAP_CACHE.with(|m| m.borrow().get(&(name.to_string(), vertical)).cloned()) {
        return Ok(Some(UniMap { m: c, identity: false }));
    }
    let txt = match load_raw(&format!("to-unicode-{}", name))? {
        Some(t) => t,
        None => return Ok(None),
    };
    let want = if vertical { "CID2UNICHR_V" } else { "CID2UNICHR_H" };
    let mut p = JP { s: &txt, i: 0 };
    p.ws();
    if p.s.get(p.i) != Some(&b'{') {
        return bl("umap json");
    }
    p.i += 1;
    let (mut got, mut other_h, mut other_v) = (None, false, false);
    p.ws();
    if p.s.get(p.i) == Some(&b'}') {
        return bl("umap attrs missing");
    }
    loop {
        p.ws();
        let k = match p.val()? {
            J::Str(s) => s,
            _ => return bl("json key"),
        };
        p.ws();
        if p.s.get(p.i) != Some(&b':') {
            return bl("json colon");
        }
        p.i += 1;
        p.ws();
        if k == want {
            got = Some(p.cid_map()?);
        } else if k == "CID2UNICHR_H" || k == "CID2UNICHR_V" {
            if k == "CID2UNICHR_H" {
                other_h = true;
            } else {
                other_v = true;
            }
            p.skip()?;
        } else {
            p.skip()?;
        }
        p.ws();
        match p.s.get(p.i) {
            Some(b',') => p.i += 1,
            Some(b'}') => break,
            _ => return bl("json obj"),
        }
    }
    let _ = (other_h, other_v);
    let has = |nm: &str| -> bool { find_key(&txt, nm) };
    if got.is_none() || !has("CID2UNICHR_H") || !has("CID2UNICHR_V") {
        return bl("umap attrs missing");
    }
    let c = Rc::new(got.unwrap());
    UMAP_CACHE.with(|m| m.borrow_mut().insert((name.to_string(), vertical), c.clone()));
    Ok(Some(UniMap { m: c, identity: false }))
}

fn find_key(txt: &[u8], k: &str) -> bool {
    let pat = format!("\"{}\"", k);
    txt.windows(pat.len()).any(|w| w == pat.as_bytes())
}

impl UniMap {
    pub fn empty() -> UniMap {
        UniMap { m: Rc::new(UM::default()), identity: false }
    }
    pub fn identity() -> UniMap {
        UniMap { m: Rc::new(UM::default()), identity: true }
    }
    pub fn get(&self, cid: i64) -> R<Option<Rc<str>>> {
        if self.identity {
            if !(0..=0x10ffff).contains(&cid) || (0xd800..=0xdfff).contains(&cid) {
                return bl("chr() out of range / surrogate");
            }
            return Ok(Some(Rc::from(char::from_u32(cid as u32).unwrap().to_string().as_str())));
        }
        Ok(self.m.get(&cid).cloned())
    }
}

fn utf16be_ignore(b: &[u8]) -> String {
    let mut out = String::new();
    let n = b.len() / 2;
    let u = |i: usize| ((b[2 * i] as u32) << 8) | b[2 * i + 1] as u32;
    let mut i = 0;
    while i < n {
        let x = u(i);
        if (0xd800..0xdc00).contains(&x) {
            if i + 1 < n {
                let y = u(i + 1);
                if (0xdc00..0xe000).contains(&y) {
                    let c = 0x10000 + ((x - 0xd800) << 10) + (y - 0xdc00);
                    out.push(char::from_u32(c).unwrap());
                    i += 2;
                    continue;
                }
            }
            i += 1;
            continue;
        }
        if (0xdc00..0xe000).contains(&x) {
            i += 1;
            continue;
        }
        out.push(char::from_u32(x).unwrap());
        i += 1;
    }
    out
}

fn nunpack(b: &[u8]) -> R<u64> {
    if b.len() > 8 {
        return bl("nunpack wide");
    }
    let mut v = 0u64;
    for &c in b {
        v = (v << 8) | c as u64;
    }
    Ok(v)
}

fn add_cid2unichr(m: &mut UM, cid: i64, code: &Obj) -> R<()> {
    if let Obj::Str(b) = code {
        if b.len() == 2 {
            let x = ((b[0] as u32) << 8) | b[1] as u32;
            if !(0xd800..0xe000).contains(&x) {
                let c = char::from_u32(x).unwrap();
                if c != '\u{a0}' {
                    let mut tmp = [0u8; 4];
                    m.insert(cid, Rc::from(&*c.encode_utf8(&mut tmp)));
                    return Ok(());
                }
            }
        }
    }
    let u: String = match code {
        Obj::Name(n) => match std::str::from_utf8(n) {
            Ok(s) => match name2unicode(s) {
                N2U::Ok(x) => x,
                _ => return bl("name2unicode in cmap"),
            },
            Err(_) => return bl("non-utf8 literal"),
        },
        Obj::Str(b) => utf16be_ignore(b),
        Obj::Int(c) => {
            if !(0..=0x10ffff).contains(c) || (0xd800..=0xdfff).contains(c) {
                return bl("chr() range");
            }
            char::from_u32(*c as u32).unwrap().to_string()
        }
        _ => return bl("PDFTypeError cid2unichr"),
    };
    if u == "\u{a0}" && m.get(&cid).map(|s| &**s) == Some(" ") {
        return Ok(());
    }
    m.insert(cid, Rc::from(u.as_str()));
    Ok(())
}

pub fn parse_tounicode(data: Rc<Vec<u8>>) -> R<UniMap> {
    let map: Rc<RefCell<UM>> = Rc::new(RefCell::new(UM::default()));
    let in_cmap = Rc::new(RefCell::new(true));
    let m2 = map.clone();
    let ic = in_cmap.clone();
    let mut sp = StackParser::new(Lexer::from_data(data)?, Mode::Plain);
    sp.kw_owner = Some(Box::new(move |stack: &mut Vec<Entry>, _results, pos, k: &[u8]| -> R<bool> {
        let popall = |s: &mut Vec<Entry>| -> Vec<Obj> { std::mem::take(s).into_iter().map(|(_, o)| o).collect() };
        match k {
            b"begincmap" => {
                *ic.borrow_mut() = true;
                stack.clear();
                return Ok(true);
            }
            b"endcmap" => {
                *ic.borrow_mut() = false;
                return Ok(true);
            }
            _ => {}
        }
        if !*ic.borrow() {
            return Ok(true);
        }
        match k {
            b"def" => {
                if stack.len() < 2 {
                    return bl("def with <2 operands");
                }
                let n = stack.len();
                stack.truncate(n - 2);
            }
            b"usecmap" => {
                if stack.is_empty() {
                    return bl("usecmap without operand");
                }
                let (_, o) = stack.pop().unwrap();
                match o {
                    Obj::Name(n) => {
                        let nm = name_str(&n);
                        match nm.as_str() {
                            "Identity-H" | "Identity-V" | "OneByteIdentityH" | "OneByteIdentityV" => {}
                            _ => {
                                get_cmap(&nm)?;
                            }
                        }
                    }
                    _ => return bl("usecmap non-literal"),
                }
            }
            b"begincodespacerange" | b"endcodespacerange" | b"begincidrange" | b"begincidchar" | b"beginbfrange" | b"beginbfchar" | b"beginnotdefrange" | b"endnotdefrange" => {
                stack.clear();
            }
            b"endcidrange" => {
                let objs = popall(stack);
                let mut mm = m2.borrow_mut();
                for ch in objs.chunks(3) {
                    if ch.len() < 3 {
                        break;
                    }
                    let (sb, eb, cid) = match (&ch[0], &ch[1], &ch[2]) {
                        (Obj::Str(a), Obj::Str(b), Obj::Int(c)) => (a, b, *c),
                        _ => continue,
                    };
                    if sb.len() != eb.len() {
                        continue;
                    }
                    let (sp_, ep_) = (&sb[..sb.len().saturating_sub(4)], &eb[..eb.len().saturating_sub(4)]);
                    if sp_ != ep_ {
                        continue;
                    }
                    let svar = &sb[sb.len().saturating_sub(4)..];
                    let evar = &eb[eb.len().saturating_sub(4)..];
                    let (start, end) = (nunpack(svar)?, nunpack(evar)?);
                    let vlen = svar.len();
                    if end >= start && end - start > 2_000_000 {
                        return bl("cidrange too large");
                    }
                    if end >= start {
                        for i in 0..=(end - start) {
                            let v = start + i;
                            if v > u32::MAX as u64 {
                                return bl("struct.error cidrange");
                            }
                            let tail = (v as u32).to_be_bytes();
                            let mut x = sp_.to_vec();
                            x.extend_from_slice(&tail[4 - vlen..]);
                            add_cid2unichr(&mut mm, cid + i as i64, &Obj::Str(Rc::new(x)))?;
                        }
                    }
                }
            }
            b"endcidchar" => {
                let objs = popall(stack);
                let mut mm = m2.borrow_mut();
                for ch in objs.chunks(2) {
                    if ch.len() < 2 {
                        break;
                    }
                    if let (Obj::Int(cid), Obj::Str(_)) = (&ch[0], &ch[1]) {
                        add_cid2unichr(&mut mm, *cid, &ch[1])?;
                    }
                }
            }
            b"endbfrange" => {
                let objs = popall(stack);
                let mut mm = m2.borrow_mut();
                for ch in objs.chunks(3) {
                    if ch.len() < 3 {
                        break;
                    }
                    let (sb, eb) = match (&ch[0], &ch[1]) {
                        (Obj::Str(a), Obj::Str(b)) => (a, b),
                        _ => continue,
                    };
                    if sb.len() != eb.len() {
                        continue;
                    }
                    let (start, end) = (nunpack(sb)? as i64, nunpack(eb)? as i64);
                    match &ch[2] {
                        Obj::Arr(code) => {
                            for (cid, uv) in (start..=end).zip(code.iter()) {
                                add_cid2unichr(&mut mm, cid, uv)?;
                            }
                        }
                        Obj::Str(code) => {
                            let var = &code[code.len().saturating_sub(4)..];
                            let base = nunpack(var)?;
                            let prefix = &code[..code.len().saturating_sub(4)];
                            let vlen = var.len();
                            if end >= start && end - start > 2_000_000 {
                                return bl("bfrange too large");
                            }
                            if end >= start {
                                for i in 0..=(end - start) {
                                    let v = base + i as u64;
                                    if v > u32::MAX as u64 {
                                        return bl("struct.error bfrange");
                                    }
                                    let tail = (v as u32).to_be_bytes();
                                    let mut x = prefix.to_vec();
                                    x.extend_from_slice(&tail[4 - vlen..]);
                                    add_cid2unichr(&mut mm, start + i, &Obj::Str(Rc::new(x)))?;
                                }
                            }
                        }
                        _ => return bl("bfrange code type"),
                    }
                }
            }
            b"endbfchar" => {
                let objs = popall(stack);
                let mut mm = m2.borrow_mut();
                for ch in objs.chunks(2) {
                    if ch.len() < 2 {
                        break;
                    }
                    if let (Obj::Str(cid), Obj::Str(_)) = (&ch[0], &ch[1]) {
                        add_cid2unichr(&mut mm, nunpack(cid)? as i64, &ch[1])?;
                    }
                }
            }
            _ => stack.push((pos, Obj::Kw(Rc::new(k.to_vec())))),
        }
        Ok(true)
    }));
    match sp.nextobject(&NoCtx) {
        Ok(_) => {}
        Err(PErr::Eof) => {}
        Err(e) => return Err(e),
    }
    drop(sp);
    let m = Rc::try_unwrap(map).map_err(|_| PErr::Bail("map rc".into()))?.into_inner();
    Ok(UniMap { m: Rc::new(m), identity: false })
}

pub fn utf16be_ignore_pub(b: &[u8]) -> String {
    utf16be_ignore(b)
}

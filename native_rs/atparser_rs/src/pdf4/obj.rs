// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-FileCopyrightText: Copyright (c) 2004-2016 Yusuke Shinyama
// SPDX-FileCopyrightText: Copyright (c) 2015 Jeremy Singer-Vine
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0 AND MIT
// Derived from pdfminer.six (MIT, (c) Yusuke Shinyama) and pdfplumber (MIT, (c) Jeremy Singer-Vine), translated to Rust. See THIRD_PARTY_NOTICES.
use std::cell::OnceCell;
use std::collections::HashMap;
use std::rc::Rc;

#[derive(Debug)]
pub enum PErr {
    Eof,
    Bail(String),
}
pub type R<T> = Result<T, PErr>;
pub fn bl<T>(s: &str) -> R<T> {
    Err(PErr::Bail(s.to_string()))
}

#[derive(Clone)]
pub enum Obj {
    Null,
    Bool(bool),
    Int(i64),
    Real(f64),
    Str(Rc<Vec<u8>>),
    Name(Rc<Vec<u8>>),
    Arr(Rc<Vec<Obj>>),
    Dict(Rc<Dict>),
    Stream(Rc<Stream>),
    Ref(u32),
    Kw(Rc<Vec<u8>>),
}

#[derive(Default)]
pub struct Dict {
    pub items: Vec<(Rc<str>, Obj)>,
    idx: OnceCell<HashMap<Rc<str>, usize>>,
}
impl Dict {
    pub fn new() -> Dict {
        Dict::default()
    }
    pub fn from_items(items: Vec<(Rc<str>, Obj)>) -> Dict {
        Dict { items, idx: OnceCell::new() }
    }
    pub fn build(pairs: Vec<(Rc<str>, Obj)>) -> Dict {
        let mut items: Vec<(Rc<str>, Obj)> = Vec::with_capacity(pairs.len());
        let mut seen: HashMap<Rc<str>, usize> = HashMap::new();
        for (k, v) in pairs {
            if let Some(&i) = seen.get(&k) {
                items[i].1 = v;
            } else {
                seen.insert(k.clone(), items.len());
                items.push((k, v));
            }
        }
        Dict { items, idx: OnceCell::new() }
    }
    pub fn get(&self, k: &str) -> Option<&Obj> {
        if self.items.len() <= 12 {
            for (kk, v) in self.items.iter() {
                if &**kk == k {
                    return Some(v);
                }
            }
            return None;
        }
        let idx = self.idx.get_or_init(|| self.items.iter().enumerate().map(|(i, (k, _))| (k.clone(), i)).collect());
        idx.get(k).map(|&i| &self.items[i].1)
    }
    pub fn has(&self, k: &str) -> bool {
        self.get(k).is_some()
    }
    pub fn len(&self) -> usize {
        self.items.len()
    }
    pub fn copy_with(&self, extra: Vec<(Rc<str>, Obj)>) -> Dict {
        let mut pairs = self.items.clone();
        pairs.extend(extra);
        Dict::build(pairs)
    }
}

pub struct Stream {
    pub attrs: Rc<Dict>,
    pub raw: Vec<u8>,
    pub objid: Option<u32>,
    pub genno: u32,
    pub data: OnceCell<Rc<Vec<u8>>>,
}
impl Stream {
    pub fn new(attrs: Rc<Dict>, raw: Vec<u8>) -> Stream {
        Stream { attrs, raw, objid: None, genno: 0, data: OnceCell::new() }
    }
}

pub fn bytes_repr(b: &[u8]) -> String {
    let q = if b.contains(&b'\'') && !b.contains(&b'"') { '"' } else { '\'' };
    let mut s = String::from("b");
    s.push(q);
    for &c in b {
        match c {
            b'\\' => s.push_str("\\\\"),
            b'\t' => s.push_str("\\t"),
            b'\n' => s.push_str("\\n"),
            b'\r' => s.push_str("\\r"),
            _ if c as char == q => {
                s.push('\\');
                s.push(q);
            }
            0x20..=0x7e => s.push(c as char),
            _ => s.push_str(&format!("\\x{:02x}", c)),
        }
    }
    s.push(q);
    s
}

pub fn name_str(b: &[u8]) -> String {
    match std::str::from_utf8(b) {
        Ok(s) => s.to_string(),
        Err(_) => bytes_repr(b),
    }
}

impl Obj {
    pub fn is_null(&self) -> bool {
        matches!(self, Obj::Null)
    }
    pub fn name(&self) -> Option<&[u8]> {
        match self {
            Obj::Name(n) => Some(n),
            _ => None,
        }
    }
    pub fn is_name(&self, s: &str) -> bool {
        matches!(self, Obj::Name(n) if n.as_slice() == s.as_bytes())
    }
    pub fn is_kw(&self, s: &str) -> bool {
        matches!(self, Obj::Kw(n) if n.as_slice() == s.as_bytes())
    }
    pub fn num(&self) -> Option<f64> {
        match self {
            Obj::Int(i) => Some(*i as f64),
            Obj::Real(f) => Some(*f),
            _ => None,
        }
    }
    pub fn attrs(&self) -> Option<&Dict> {
        match self {
            Obj::Dict(d) => Some(d),
            Obj::Stream(s) => Some(&s.attrs),
            _ => None,
        }
    }
}

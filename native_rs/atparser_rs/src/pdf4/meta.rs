// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-FileCopyrightText: Copyright (c) 2004-2016 Yusuke Shinyama
// SPDX-FileCopyrightText: Copyright (c) 2015 Jeremy Singer-Vine
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0 AND MIT
// Derived from pdfminer.six (MIT, (c) Yusuke Shinyama) and pdfplumber (MIT, (c) Jeremy Singer-Vine), translated to Rust. See THIRD_PARTY_NOTICES.
use super::data::PDFDOC;
use super::doc::*;
use super::obj::*;
use std::collections::HashMap;
use std::rc::Rc;

pub enum MV {
    Null,
    Bool(bool),
    Int(i64),
    Real(f64),
    Str(String),
    List(Vec<MV>),
    Dict(Vec<(String, MV)>),
}

fn utf16be_ignore(b: &[u8]) -> String {
    super::cmap::utf16be_ignore_pub(b)
}
pub fn decode_bytes(b: &[u8]) -> String {
    if b.starts_with(b"\xfe\xff") {
        return utf16be_ignore(&b[2..]);
    }
    b.iter().map(|&c| PDFDOC[c as usize]).collect::<Vec<_>>().concat()
}
fn decode_name(n: &[u8]) -> String {
    match std::str::from_utf8(n) {
        Ok(s) => {
            if s.chars().all(|c| (c as u32) < 256) {
                s.chars().map(|c| PDFDOC[c as usize]).collect::<Vec<_>>().concat()
            } else {
                s.to_string()
            }
        }
        Err(_) => decode_bytes(n),
    }
}

fn rd(doc: &Doc, o: &Obj, depth: usize) -> R<MV> {
    if depth > 30 {
        return bl("metadata depth");
    }
    let o = match o {
        Obj::Ref(i) => doc.getobj(*i)?.unwrap_or(Obj::Null),
        o => o.clone(),
    };
    Ok(match o {
        Obj::Null => MV::Null,
        Obj::Bool(b) => MV::Bool(b),
        Obj::Int(i) => MV::Int(i),
        Obj::Real(f) => MV::Real(f),
        Obj::Str(s) => MV::Str(decode_bytes(&s)),
        Obj::Name(n) => MV::Str(decode_name(&n)),
        Obj::Arr(a) => {
            let mut v = vec![];
            for x in a.iter() {
                v.push(rd(doc, x, depth + 1)?);
            }
            MV::List(v)
        }
        Obj::Dict(d) => {
            let mut v = vec![];
            for (k, x) in d.items.iter() {
                v.push((k.to_string(), rd(doc, x, depth + 1)?));
            }
            MV::Dict(v)
        }
        _ => return bl("metadata value type"),
    })
}

pub fn metadata(doc: &Doc) -> R<Vec<(String, MV)>> {
    let mut merged: Vec<(Rc<str>, Obj)> = vec![];
    for info in doc.info.borrow().iter() {
        merged.extend(info.items.iter().cloned());
    }
    let d = Dict::build(merged);
    let mut out = vec![];
    for (k, v) in d.items.iter() {
        out.push((k.to_string(), rd(doc, v, 0)?));
    }
    Ok(out)
}

fn truthy(o: &Obj) -> bool {
    match o {
        Obj::Null => false,
        Obj::Bool(b) => *b,
        Obj::Int(i) => *i != 0,
        Obj::Real(f) => *f != 0.0,
        Obj::Str(s) => !s.is_empty(),
        Obj::Arr(a) => !a.is_empty(),
        Obj::Dict(d) => d.len() > 0,
        _ => true,
    }
}

struct OEntry {
    level: i64,
    title: String,
    dest: Option<Obj>,
    action: Option<Obj>,
}

fn search(doc: &Doc, entry: &Obj, level: i64, out: &mut Vec<OEntry>, depth: usize) -> R<()> {
    if depth > 200 {
        return bl("outline too deep (python RecursionError path)");
    }
    let e = doc.dict_value(entry)?;
    if e.has("Title") && (e.has("A") || e.has("Dest")) {
        let t = match doc.resolve(e.get("Title").unwrap())? {
            Obj::Str(s) => decode_bytes(&s),
            _ => String::new(),
        };
        out.push(OEntry { level, title: t, dest: e.get("Dest").cloned(), action: e.get("A").cloned() });
    }
    if e.has("First") && e.has("Last") {
        search(doc, e.get("First").unwrap(), level + 1, out, depth + 1)?;
    }
    if e.has("Next") {
        search(doc, e.get("Next").unwrap(), level, out, depth + 1)?;
    }
    Ok(())
}

enum LErr {
    Key,
    Other,
    Bail(PErr),
}
impl From<PErr> for LErr {
    fn from(e: PErr) -> LErr {
        LErr::Bail(e)
    }
}

fn lookup_name(doc: &Doc, cat: &Dict, key: &[u8], d: &Dict, depth: usize) -> Result<Option<Obj>, LErr> {
    if depth > 100 {
        return Err(LErr::Bail(PErr::Bail("name tree depth".into())));
    }
    if let Some(l) = d.get("Limits") {
        let l = doc.list_value(l)?;
        if l.len() != 2 {
            return Err(LErr::Other);
        }
        let (k1, k2) = (doc.resolve(&l[0]).map_err(LErr::Bail)?, doc.resolve(&l[1]).map_err(LErr::Bail)?);
        let (k1, k2) = match (&l[0], &l[1]) {
            (Obj::Str(a), Obj::Str(b)) => (a.clone(), b.clone()),
            _ => {
                let _ = (k1, k2);
                return Err(LErr::Other);
            }
        };
        if key < &k1[..] || &k2[..] < key {
            return Ok(None);
        }
    }
    if let Some(n) = d.get("Names") {
        let objs = doc.list_value(n)?;
        let mut found: Option<Obj> = None;
        for ch in objs.chunks(2) {
            if ch.len() < 2 {
                break;
            }
            match &ch[0] {
                Obj::Str(k) => {
                    if &k[..] == key {
                        found = Some(ch[1].clone());
                    }
                }
                Obj::Ref(_) | Obj::Arr(_) | Obj::Dict(_) | Obj::Stream(_) => return Err(LErr::Other),
                _ => {}
            }
        }
        return match found {
            Some(v) => Ok(Some(v)),
            None => Err(LErr::Key),
        };
    }
    if let Some(k) = d.get("Kids") {
        let kids = doc.list_value(k)?;
        for c in kids.iter() {
            let cd = doc.dict_value(c)?;
            let v = lookup_name(doc, cat, key, &cd, depth + 1)?;
            if let Some(v) = v {
                if truthy(&v) {
                    return Ok(Some(v));
                }
            }
        }
    }
    Err(LErr::Key)
}

fn get_dest(doc: &Doc, name: &[u8]) -> Result<Obj, LErr> {
    let cat = doc.catalog.borrow().clone();
    let r: Result<Option<Obj>, LErr> = (|| {
        let names = match cat.get("Names") {
            Some(n) => doc.dict_value(n)?,
            None => return Err(LErr::Key),
        };
        let d0 = match names.get("Dests") {
            Some(d) => doc.dict_value(d)?,
            None => return Err(LErr::Key),
        };
        lookup_name(doc, &cat, name, &d0, 0)
    })();
    match r {
        Ok(Some(v)) => Ok(v),
        Ok(None) => Ok(Obj::Null),
        Err(LErr::Key) => {
            let d0 = match cat.get("Dests") {
                Some(d) => doc.dict_value(d)?,
                None => return Err(LErr::Other),
            };
            let key = String::from_utf8_lossy(name).to_string();
            if std::str::from_utf8(name).is_err() {
                return Err(LErr::Other);
            }
            match d0.get(&key) {
                Some(v) => Ok(v.clone()),
                None => Err(LErr::Other),
            }
        }
        Err(e) => Err(e),
    }
}

fn dest_page(doc: &Doc, pm: &HashMap<u32, i64>, dest: &Option<Obj>, action: &Option<Obj>) -> R<Option<i64>> {
    let r: Result<Option<i64>, LErr> = (|| {
        let mut d: Obj = match dest {
            Some(x) => doc.resolve(x)?,
            None => Obj::Null,
        };
        if d.is_null() {
            if let Some(a) = action {
                let a = doc.resolve(a)?;
                d = match &a {
                    Obj::Dict(ad) => match ad.get("D") {
                        Some(x) => doc.resolve(x)?,
                        None => Obj::Null,
                    },
                    Obj::Stream(s) => match s.attrs.get("D") {
                        Some(x) => doc.resolve(x)?,
                        None => Obj::Null,
                    },
                    _ => Obj::Null,
                };
            }
        }
        if let Obj::Str(s) = &d {
            let g = get_dest(doc, s)?;
            d = doc.resolve(&g)?;
        }
        if let Some(a) = d.attrs() {
            if let Some(x) = a.get("D") {
                d = doc.resolve(x)?;
            }
        }
        if let Obj::Arr(l) = &d {
            if let Some(r) = l.first() {
                return match r {
                    Obj::Int(i) => Ok(Some(i + 1)),
                    Obj::Ref(id) => Ok(pm.get(id).copied()),
                    Obj::Bool(_) => Err(LErr::Bail(PErr::Bail("bool dest".into()))),
                    _ => Ok(None),
                };
            }
        }
        Ok(None)
    })();
    match r {
        Ok(v) => Ok(v),
        Err(LErr::Bail(e)) => Err(e),
        Err(_) => Ok(None),
    }
}

pub fn outline(doc: &Doc, pages: &[super::page::PageInfo]) -> R<Vec<(i64, String, Option<i64>)>> {
    let cat = doc.catalog.borrow().clone();
    let mut out = vec![];
    let root = match cat.get("Outlines") {
        Some(r) => r.clone(),
        None => return Ok(out),
    };
    let pm: HashMap<u32, i64> = pages.iter().enumerate().map(|(i, p)| (p.objid, i as i64 + 1)).collect();
    let mut ents = vec![];
    search(doc, &root, 0, &mut ents, 0)?;
    for e in ents {
        if e.title.is_empty() {
            continue;
        }
        let t = super::font::py_strip_full(&e.title).to_string();
        let pg = dest_page(doc, &pm, &e.dest, &e.action)?;
        out.push((e.level, t, pg));
    }
    Ok(out)
}

fn number_tree(doc: &Doc, o: &Obj, items: &mut Vec<(i64, Obj)>, depth: usize) -> R<()> {
    if depth > 20 {
        return bl("number tree depth");
    }
    let d = doc.dict_value(o)?;
    if let Some(n) = d.get("Nums") {
        let nums = doc.list_value(n)?;
        for ch in nums.chunks(2) {
            if ch.len() == 2 {
                items.push((doc.int_value(&ch[0])?, ch[1].clone()));
            }
        }
    }
    if let Some(k) = d.get("Kids") {
        let kids = doc.list_value(k)?;
        for c in kids.iter() {
            number_tree(doc, c, items, depth + 1)?;
        }
    }
    Ok(())
}

pub fn check_page_labels(doc: &Doc, npages: usize) -> R<()> {
    let cat = doc.catalog.borrow().clone();
    let pl = match cat.get("PageLabels") {
        Some(p) => p.clone(),
        None => return Ok(()),
    };
    let d = doc.dict_value(&pl)?;
    let _ = d;
    let mut items: Vec<(i64, Obj)> = vec![];
    number_tree(doc, &pl, &mut items, 0)?;
    items.sort_by_key(|t| t.0);
    let mut ranges: Vec<(i64, Obj)> = items;
    if ranges.is_empty() || ranges[0].0 != 0 {
        ranges.insert(0, (0, Obj::Dict(Rc::new(Dict::new()))));
    }
    let mut remaining = npages as i64;
    let n = ranges.len();
    for (i, (start, ld)) in ranges.iter().enumerate() {
        if remaining <= 0 {
            break;
        }
        let ld = doc.dict_value(ld)?;
        let style = ld.get("S").cloned();
        let first = match ld.get("St") {
            Some(s) => doc.int_value(s)?,
            None => 1,
        };
        let count = if i + 1 == n { remaining } else { (ranges[i + 1].0 - start).max(0).min(remaining) };
        for k in 0..count {
            let v = first + k;
            match &style {
                Some(Obj::Name(nm)) => match nm.as_slice() {
                    b"R" | b"r" => {
                        if !(0 < v && v < 4000) {
                            return bl("page label roman range");
                        }
                    }
                    b"A" | b"a" => {
                        if v <= 0 {
                            return bl("page label alpha range");
                        }
                    }
                    _ => {}
                },
                _ => {}
            }
        }
        remaining -= count;
    }
    Ok(())
}

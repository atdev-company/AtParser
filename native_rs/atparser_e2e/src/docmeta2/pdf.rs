// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-FileCopyrightText: Copyright (c) 2004-2016 Yusuke Shinyama
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0 AND MIT
// Contains parts derived from pdfminer.six (MIT, (c) Yusuke Shinyama). See THIRD_PARTY_NOTICES.
use super::codecs;
use super::dm::*;
use super::pdfdoc::PDFDOC;
use crate::bail;
use crate::util::Bail;
use crate::xmlt;
use std::cell::RefCell;
use std::collections::{HashMap, VecDeque};
use std::rc::Rc;

#[derive(Clone, Debug)]
pub enum O {
    Null,
    B(bool),
    I(i64),
    F(f64),
    Name(String),
    Str(Vec<u8>),
    Arr(Vec<O>),
    Dict(Rc<Vec<(String, O)>>),
    Ref(i64),
    Stm(Rc<Stm>),
    Kw(Vec<u8>),
}
#[derive(Debug)]
pub struct Stm {
    pub dict: Vec<(String, O)>,
    pub raw: Vec<u8>,
}
fn dget<'a>(d: &'a [(String, O)], k: &str) -> Option<&'a O> {
    d.iter().find(|(a, _)| a == k).map(|x| &x.1)
}
fn is_ws(c: u8) -> bool {
    matches!(c, b' ' | b'\t' | b'\n' | b'\r' | 0x0c | 0x0b)
}
fn is_delim(c: u8) -> bool {
    matches!(c, b'#' | b'/' | b'%' | b'[' | b']' | b'(' | b')' | b'<' | b'>' | b'{' | b'}') || is_ws(c)
}
struct Lx<'a> {
    d: &'a [u8],
    pos: usize,
}
impl<'a> Lx<'a> {
    fn at(&self, i: usize) -> Option<u8> {
        self.d.get(i).copied()
    }
    fn next(&mut self) -> R<Option<(usize, O)>> {
        let d = self.d;
        let n = d.len();
        loop {
            let mut j = self.pos;
            while j < n && is_ws(d[j]) {
                j += 1;
            }
            if j >= n {
                self.pos = n;
                return Ok(None);
            }
            let c = d[j];
            let start = j;
            if c == b'%' {
                let mut k = j + 1;
                while k < n && d[k] != b'\r' && d[k] != b'\n' {
                    k += 1;
                }
                self.pos = k;
                continue;
            } else if c == b'/' {
                let mut name: Vec<u8> = vec![];
                let mut k = j + 1;
                loop {
                    let s = k;
                    while k < n && !is_delim(d[k]) {
                        k += 1;
                    }
                    name.extend_from_slice(&d[s..k]);
                    if k < n && d[k] == b'#' {
                        k += 1;
                        let mut hx = vec![];
                        while k < n && d[k].is_ascii_hexdigit() && hx.len() < 2 {
                            hx.push(d[k]);
                            k += 1;
                        }
                        if !hx.is_empty() {
                            name.push(u8::from_str_radix(std::str::from_utf8(&hx).unwrap(), 16).unwrap());
                        }
                        continue;
                    }
                    break;
                }
                self.pos = k;
                return match String::from_utf8(name) {
                    Ok(s) => Ok(Some((start, O::Name(s)))),
                    Err(_) => bail!("pdf-name-utf8"),
                };
            } else if c == b'-' || c == b'+' || c.is_ascii_digit() || c == b'.' {
                let mut tok = vec![c];
                let mut k = j + 1;
                let mut float = c == b'.';
                if !float {
                    while k < n && d[k].is_ascii_digit() {
                        tok.push(d[k]);
                        k += 1;
                    }
                    if k < n && d[k] == b'.' {
                        tok.push(b'.');
                        k += 1;
                        float = true;
                    }
                }
                if float {
                    while k < n && d[k].is_ascii_digit() {
                        tok.push(d[k]);
                        k += 1;
                    }
                    self.pos = k;
                    let s = std::str::from_utf8(&tok).unwrap();
                    if let Ok(f) = s.parse::<f64>() {
                        if s.bytes().any(|b| b.is_ascii_digit()) {
                            return Ok(Some((start, O::F(f))));
                        }
                    }
                    continue;
                }
                self.pos = k;
                let s = std::str::from_utf8(&tok).unwrap();
                match s.parse::<i64>() {
                    Ok(v) => return Ok(Some((start, O::I(v)))),
                    Err(_) => {
                        if s.bytes().any(|b| b.is_ascii_digit()) {
                            bail!("pdf-bigint");
                        }
                        continue;
                    }
                }
            } else if c.is_ascii_alphabetic() {
                let mut k = j + 1;
                while k < n && !is_delim(d[k]) {
                    k += 1;
                }
                self.pos = k;
                let w = &d[j..k];
                return Ok(Some((start, if w == b"true" { O::B(true) } else if w == b"false" { O::B(false) } else { O::Kw(w.to_vec()) })));
            } else if c == b'(' {
                let mut out: Vec<u8> = vec![];
                let mut depth = 1;
                let mut k = j + 1;
                loop {
                    if k >= n {
                        bail!("pdf-string-eof");
                    }
                    let b = d[k];
                    if b == b'\\' {
                        k += 1;
                        if k >= n {
                            bail!("pdf-string-eof");
                        }
                        let e = d[k];
                        if (b'0'..=b'7').contains(&e) {
                            let mut oc = vec![];
                            while k < n && (b'0'..=b'7').contains(&d[k]) && oc.len() < 3 {
                                oc.push(d[k]);
                                k += 1;
                            }
                            let v = u32::from_str_radix(std::str::from_utf8(&oc).unwrap(), 8).unwrap();
                            if v > 255 {
                                bail!("pdf-octal");
                            }
                            out.push(v as u8);
                            continue;
                        }
                        match e {
                            b'b' => out.push(8),
                            b't' => out.push(9),
                            b'n' => out.push(10),
                            b'f' => out.push(12),
                            b'r' => out.push(13),
                            b'(' => out.push(40),
                            b')' => out.push(41),
                            b'\\' => out.push(92),
                            b'\r' => {
                                if d.get(k + 1) == Some(&b'\n') {
                                    k += 1;
                                }
                            }
                            _ => {}
                        }
                        k += 1;
                    } else if b == b'(' {
                        depth += 1;
                        out.push(b);
                        k += 1;
                    } else if b == b')' {
                        depth -= 1;
                        k += 1;
                        if depth > 0 {
                            out.push(b);
                        } else {
                            break;
                        }
                    } else {
                        out.push(b);
                        k += 1;
                    }
                }
                self.pos = k;
                return Ok(Some((start, O::Str(out))));
            } else if c == b'<' {
                if self.at(j + 1) == Some(b'<') {
                    self.pos = j + 2;
                    return Ok(Some((start, O::Kw(b"<<".to_vec()))));
                }
                let mut k = j + 1;
                let mut hx: Vec<u8> = vec![];
                while k < n && (d[k].is_ascii_hexdigit() || is_ws(d[k])) {
                    if !is_ws(d[k]) {
                        hx.push(d[k]);
                    }
                    k += 1;
                }
                let mut bytes = vec![];
                let mut i = 0;
                while i < hx.len() {
                    let h = |c: u8| (c as char).to_digit(16).unwrap() as u8;
                    if i + 1 < hx.len() {
                        bytes.push(h(hx[i]) * 16 + h(hx[i + 1]));
                        i += 2;
                    } else {
                        bytes.push(h(hx[i]));
                        i += 1;
                    }
                }
                self.pos = k;
                return Ok(Some((start, O::Str(bytes))));
            } else if c == b'>' {
                if self.at(j + 1) == Some(b'>') {
                    self.pos = j + 2;
                    return Ok(Some((start, O::Kw(b">>".to_vec()))));
                }
                self.pos = j + 1;
                continue;
            } else if c == 0 {
                self.pos = j + 1;
                continue;
            } else {
                self.pos = j + 1;
                return Ok(Some((start, O::Kw(vec![c]))));
            }
        }
    }
    fn nextline(&mut self) -> Option<(usize, &'a [u8])> {
        let d = self.d;
        if self.pos >= d.len() {
            return None;
        }
        let s = self.pos;
        let mut k = s;
        while k < d.len() && d[k] != b'\r' && d[k] != b'\n' {
            k += 1;
        }
        if k >= d.len() {
            self.pos = d.len();
            return Some((s, &d[s..]));
        }
        let mut e = k + 1;
        if d[k] == b'\r' && d.get(k + 1) == Some(&b'\n') {
            e += 1;
        }
        self.pos = e;
        Some((s, &d[s..e]))
    }
}
#[derive(Clone)]
enum Xr {
    Table(HashMap<i64, (Option<i64>, i64, i64)>, Vec<(String, O)>),
    Stream { ranges: Vec<(i64, i64)>, data: Vec<u8>, fl: [usize; 3], trailer: Vec<(String, O)> },
}
impl Xr {
    fn trailer(&self) -> &Vec<(String, O)> {
        match self {
            Xr::Table(_, t) => t,
            Xr::Stream { trailer, .. } => trailer,
        }
    }
    fn get_pos(&self, objid: i64) -> R<Option<(Option<i64>, i64, i64)>> {
        match self {
            Xr::Table(o, _) => Ok(o.get(&objid).copied()),
            Xr::Stream { ranges, data, fl, .. } => {
                let mut index = 0i64;
                let mut found = false;
                for (start, n) in ranges {
                    if *start <= objid && objid < start + n {
                        index += objid - start;
                        found = true;
                        break;
                    }
                    index += n;
                }
                if !found {
                    return Ok(None);
                }
                let entlen = fl[0] + fl[1] + fl[2];
                let off = entlen * index as usize;
                if off + entlen > data.len() {
                    bail!("pdf-xref-short");
                }
                let ent = &data[off..off + entlen];
                let nu = |s: &[u8], dflt: i64| -> R<i64> {
                    if s.is_empty() {
                        return Ok(dflt);
                    }
                    if s.len() > 7 {
                        bail!("pdf-xref-wide");
                    }
                    Ok(s.iter().fold(0i64, |a, b| a * 256 + *b as i64))
                };
                let f1 = nu(&ent[..fl[0]], 1)?;
                let f2 = nu(&ent[fl[0]..fl[0] + fl[1]], 0)?;
                let f3 = nu(&ent[fl[0] + fl[1]..], 0)?;
                Ok(match f1 {
                    1 => Some((None, f2, f3)),
                    2 => Some((Some(f2), f3, 0)),
                    _ => None,
                })
            }
        }
    }
}
pub struct Doc<'a> {
    d: &'a [u8],
    xrefs: RefCell<Vec<Xr>>,
    cache: RefCell<HashMap<i64, O>>,
    objstm: RefCell<HashMap<i64, Rc<Vec<O>>>>,
    depth: RefCell<u32>,
}
struct Ps<'a, 'd> {
    lx: Lx<'a>,
    doc: Option<&'d Doc<'a>>,
    stream_mode: bool,
    curstack: Vec<(usize, O)>,
    context: Vec<(usize, Option<char>, Vec<(usize, O)>)>,
    curtype: Option<char>,
    results: VecDeque<(usize, O)>,
}
fn kw(o: &O, s: &[u8]) -> bool {
    matches!(o, O::Kw(k) if k == s)
}
impl<'a, 'd> Ps<'a, 'd> {
    fn new(d: &'a [u8], pos: usize, doc: Option<&'d Doc<'a>>, stream_mode: bool) -> Self {
        Ps { lx: Lx { d, pos }, doc, stream_mode, curstack: vec![], context: vec![], curtype: None, results: VecDeque::new() }
    }
    fn pop(&mut self, n: usize) -> Vec<(usize, O)> {
        let l = self.curstack.len();
        let k = l.saturating_sub(n);
        self.curstack.split_off(k)
    }
    fn end_type(&mut self, t: char) -> R<(usize, Vec<O>)> {
        if self.curtype != Some(t) {
            bail!("pdf-type-mismatch");
        }
        let objs: Vec<O> = self.curstack.iter().map(|x| x.1.clone()).collect();
        let (pos, ct, cs) = self.context.pop().unwrap();
        self.curtype = ct;
        self.curstack = cs;
        Ok((pos, objs))
    }
    fn next_object(&mut self) -> R<(usize, O)> {
        loop {
            if let Some(r) = self.results.pop_front() {
                return Ok(r);
            }
            let (pos, tok) = match self.lx.next()? {
                Some(t) => t,
                None => bail!("pdf-eof"),
            };
            match &tok {
                O::Kw(k) if k == b"[" || k == b"{" => {
                    let t = if k == b"[" { 'a' } else { 'p' };
                    let old = std::mem::take(&mut self.curstack);
                    self.context.push((pos, self.curtype, old));
                    self.curtype = Some(t);
                }
                O::Kw(k) if k == b"]" => {
                    let (p, objs) = self.end_type('a')?;
                    self.curstack.push((p, O::Arr(objs)));
                }
                O::Kw(k) if k == b"}" => bail!("pdf-proc"),
                O::Kw(k) if k == b"<<" => {
                    let old = std::mem::take(&mut self.curstack);
                    self.context.push((pos, self.curtype, old));
                    self.curtype = Some('d');
                }
                O::Kw(k) if k == b">>" => {
                    let (p, objs) = self.end_type('d')?;
                    if objs.len() % 2 != 0 {
                        bail!("pdf-dict-odd");
                    }
                    let mut dv: Vec<(String, O)> = vec![];
                    for ch in objs.chunks(2) {
                        let key = match &ch[0] {
                            O::Name(s) => s.clone(),
                            _ => bail!("pdf-dict-key"),
                        };
                        if matches!(ch[1], O::Null) {
                            continue;
                        }
                        match dv.iter_mut().find(|(a, _)| *a == key) {
                            Some(e) => e.1 = ch[1].clone(),
                            None => dv.push((key, ch[1].clone())),
                        }
                    }
                    self.curstack.push((p, O::Dict(Rc::new(dv))));
                }
                O::Kw(k) => {
                    let k = k.clone();
                    self.do_keyword(pos, &k)?;
                }
                _ => self.curstack.push((pos, tok.clone())),
            }
            if self.context.is_empty() && self.stream_mode {
                let all = std::mem::take(&mut self.curstack);
                self.results.extend(all);
            }
        }
    }
    fn do_keyword(&mut self, pos: usize, k: &[u8]) -> R<()> {
        if self.stream_mode {
            if k == b"R" {
                if self.curstack.len() < 2 {
                    bail!("pdf-R-stream");
                }
                let p = self.pop(2);
                match &p[0].1 {
                    O::I(i) => self.curstack.push((pos, O::Ref(*i))),
                    _ => bail!("pdf-R-id"),
                }
                return Ok(());
            }
            if k == b"obj" || k == b"endobj" {
                return Ok(());
            }
            self.curstack.push((pos, O::Kw(k.to_vec())));
            return Ok(());
        }
        match k {
            b"xref" | b"startxref" => {
                let p = self.pop(1);
                self.results.extend(p);
            }
            b"endobj" => {
                let p = self.pop(4);
                self.results.extend(p);
            }
            b"null" => self.curstack.push((pos, O::Null)),
            b"R" => {
                if self.curstack.len() >= 2 {
                    let p = self.pop(2);
                    match &p[0].1 {
                        O::I(i) => self.curstack.push((pos, O::Ref(*i))),
                        _ => bail!("pdf-R-id"),
                    }
                }
            }
            b"stream" => {
                let p = self.pop(1);
                if p.len() != 1 {
                    bail!("pdf-stream-dict");
                }
                let dic = match &p[0].1 {
                    O::Dict(d) => d.clone(),
                    _ => bail!("pdf-stream-dict"),
                };
                let mut objlen: i64 = 0;
                if let Some(l) = dget(&dic, "Length") {
                    let doc = match self.doc {
                        Some(d) => d,
                        None => bail!("pdf-no-doc"),
                    };
                    if let O::I(v) = doc.resolve(l)? {
                        objlen = v;
                    }
                }
                let d = self.lx.d;
                self.lx.pos = pos;
                let (_, line) = match self.lx.nextline() {
                    Some(x) => x,
                    None => bail!("pdf-stream-eof"),
                };
                let data_pos = pos + line.len();
                if objlen < 0 {
                    bail!("pdf-neg-length");
                }
                let end = (data_pos + objlen as usize).min(d.len());
                let data = d[data_pos.min(d.len())..end].to_vec();
                let from = data_pos + objlen as usize;
                let hay = if from <= d.len() { &d[from..] } else { &d[0..0] };
                match hay.windows(9).position(|w| w == b"endstream") {
                    Some(i) => self.lx.pos = from + i,
                    None => bail!("pdf-no-endstream"),
                }
                self.curstack.push((data_pos, O::Stm(Rc::new(Stm { dict: dic.as_ref().clone(), raw: data }))));
            }
            _ => self.curstack.push((pos, O::Kw(k.to_vec()))),
        }
        Ok(())
    }
}
impl<'a> Doc<'a> {
    fn resolve(&self, o: &O) -> R<O> {
        let mut x = o.clone();
        let mut n = 0;
        while let O::Ref(id) = x {
            n += 1;
            if n > 64 {
                bail!("pdf-ref-loop");
            }
            x = self.getobj(id)?.unwrap_or(O::Null);
        }
        Ok(x)
    }
    fn dict_value(&self, o: &O) -> R<Vec<(String, O)>> {
        match self.resolve(o)? {
            O::Dict(d) => Ok(d.as_ref().clone()),
            _ => Ok(vec![]),
        }
    }
    fn getobj(&self, objid: i64) -> R<Option<O>> {
        if let Some(o) = self.cache.borrow().get(&objid) {
            return Ok(Some(o.clone()));
        }
        {
            let mut dp = self.depth.borrow_mut();
            *dp += 1;
            if *dp > 200 {
                bail!("pdf-deep");
            }
        }
        let r = self.getobj_inner(objid);
        *self.depth.borrow_mut() -= 1;
        let r = r?;
        if let Some(o) = &r {
            self.cache.borrow_mut().insert(objid, o.clone());
        }
        Ok(r)
    }
    fn getobj_inner(&self, objid: i64) -> R<Option<O>> {
        if self.xrefs.borrow().is_empty() {
            bail!("pdf-doc-uninit");
        }
        let n = self.xrefs.borrow().len();
        for i in 0..n {
            let pos = { self.xrefs.borrow()[i].get_pos(objid)? };
            let (strm, index, _gen) = match pos {
                Some(p) => p,
                None => continue,
            };
            let obj = match strm {
                Some(sid) => {
                    let st = self.getobj(sid)?.unwrap_or(O::Null);
                    let st = match st {
                        O::Stm(s) => s,
                        _ => bail!("pdf-objstm-notstream"),
                    };
                    self.objstm_get(sid, &st, index as usize)?
                }
                None => self.parse_at(index, objid)?,
            };
            return Ok(Some(obj));
        }
        Ok(None)
    }
    fn parse_at(&self, pos: i64, objid: i64) -> R<O> {
        if pos < 0 || pos as usize >= self.d.len() {
            bail!("pdf-bad-offset");
        }
        let mut ps = Ps::new(self.d, pos as usize, Some(self), false);
        let t1 = ps.lx.next()?;
        let _g = ps.lx.next()?;
        let t3 = ps.lx.next()?;
        match (t1, t3) {
            (Some((_, O::I(i))), Some((_, k))) if i == objid && kw(&k, b"obj") => {}
            _ => bail!("pdf-objid-mismatch"),
        }
        Ok(ps.next_object()?.1)
    }
    fn objstm_get(&self, sid: i64, st: &Rc<Stm>, index: usize) -> R<O> {
        let cached = self.objstm.borrow().get(&sid).cloned();
        let objs = match cached {
            Some(o) => o,
            None => {
                let n = match dget(&st.dict, "N") {
                    Some(O::I(n)) => *n as usize,
                    _ => bail!("pdf-objstm-N"),
                };
                let data = self.stream_data(st)?;
                let mut ps = Ps::new(&data, 0, Some(self), true);
                let mut v = vec![];
                loop {
                    match ps.next_object() {
                        Ok((_, o)) => v.push(o),
                        Err(e) if e.0 == "pdf-eof" => break,
                        Err(e) => return Err(e),
                    }
                }
                let rc = Rc::new(v);
                self.objstm.borrow_mut().insert(sid, rc.clone());
                let _ = n;
                rc
            }
        };
        let n = match dget(&st.dict, "N") {
            Some(O::I(n)) => *n as usize,
            _ => bail!("pdf-objstm-N"),
        };
        match objs.get(n * 2 + index) {
            Some(o) => Ok(o.clone()),
            None => bail!("pdf-objstm-index"),
        }
    }
    fn stream_data(&self, s: &Stm) -> R<Vec<u8>> {
        let filt = match dget(&s.dict, "F").or_else(|| dget(&s.dict, "Filter")) {
            Some(f) => self.resolve(f)?,
            None => O::Null,
        };
        let params = match dget(&s.dict, "DP").or_else(|| dget(&s.dict, "DecodeParms")).or_else(|| dget(&s.dict, "FDecodeParms")) {
            Some(f) => self.resolve(f)?,
            None => O::Null,
        };
        let falsy = |o: &O| matches!(o, O::Null) || matches!(o, O::Arr(a) if a.is_empty());
        if falsy(&filt) {
            return Ok(s.raw.clone());
        }
        let fl: Vec<O> = match filt {
            O::Arr(a) => a,
            x => vec![x],
        };
        let pl: Vec<O> = match params {
            O::Arr(a) => a,
            x => vec![x; fl.len()],
        };
        let mut data = s.raw.clone();
        for (i, f) in fl.iter().enumerate() {
            let f = self.resolve(f)?;
            let p = match pl.get(i) {
                Some(p) => self.resolve(p)?,
                None => break,
            };
            match &f {
                O::Name(n) if n == "FlateDecode" || n == "Fl" => {
                    data = match miniz_oxide::inflate::decompress_to_vec_zlib(&data) {
                        Ok(v) => v,
                        Err(_) => bail!("pdf-flate"),
                    };
                }
                _ => bail!("pdf-filter"),
            }
            if let O::Dict(pd) = &p {
                if let Some(pr) = dget(pd, "Predictor") {
                    let pred = match self.resolve(pr)? {
                        O::I(v) => v,
                        _ => bail!("pdf-predictor"),
                    };
                    if pred == 1 {
                    } else if pred >= 10 {
                        let g = |k: &str, d: i64| -> R<i64> {
                            match dget(pd, k) {
                                None => Ok(d),
                                Some(o) => match self.resolve(o)? {
                                    O::I(v) => Ok(v),
                                    _ => Ok(0),
                                },
                            }
                        };
                        let (colors, columns, bpc) = (g("Colors", 1)?, g("Columns", 1)?, g("BitsPerComponent", 8)?);
                        data = png_predictor(colors, columns, bpc, &data)?;
                    } else {
                        bail!("pdf-predictor-kind");
                    }
                }
            } else if !matches!(p, O::Null) {
                bail!("pdf-params");
            }
        }
        Ok(data)
    }
}
fn png_predictor(colors: i64, columns: i64, bpc: i64, data: &[u8]) -> R<Vec<u8>> {
    if bpc != 8 || colors != 1 || columns < 1 {
        bail!("pdf-png-params");
    }
    let nbytes = columns as usize;
    if data.len() % (nbytes + 1) != 0 {
        bail!("pdf-png-partial");
    }
    let bpp = 1usize;
    let mut out: Vec<u8> = Vec::with_capacity(data.len());
    let mut above = vec![0u8; nbytes];
    for row in data.chunks(nbytes + 1) {
        let ft = row[0];
        let enc = &row[1..];
        let mut raw: Vec<u8> = Vec::with_capacity(nbytes);
        match ft {
            0 => raw.extend_from_slice(enc),
            1 => {
                for (j, &x) in enc.iter().enumerate() {
                    let l = if j < bpp { 0 } else { raw[j - bpp] };
                    raw.push(x.wrapping_add(l));
                }
            }
            2 => {
                for (j, &x) in enc.iter().enumerate() {
                    raw.push(x.wrapping_add(above[j]));
                }
            }
            3 => {
                for (j, &x) in enc.iter().enumerate() {
                    let l = if j < bpp { 0 } else { raw[j - bpp] } as u32;
                    raw.push(x.wrapping_add(((l + above[j] as u32) / 2) as u8));
                }
            }
            4 => {
                for (j, &x) in enc.iter().enumerate() {
                    let (a, c) = if j < bpp { (0i32, 0i32) } else { (raw[j - bpp] as i32, above[j - bpp] as i32) };
                    let b = above[j] as i32;
                    let p = a + b - c;
                    let (pa, pb, pc) = ((p - a).abs(), (p - b).abs(), (p - c).abs());
                    let pr = if pa <= pb && pa <= pc { a } else if pb <= pc { b } else { c };
                    raw.push(x.wrapping_add(pr as u8));
                }
            }
            _ => bail!("pdf-png-filter"),
        }
        out.extend_from_slice(&raw);
        above = raw;
    }
    Ok(out)
}
fn find_xref(d: &[u8]) -> R<usize> {
    let mut prev: &[u8] = b"";
    let mut end = d.len();
    let mut i = d.len();
    while i > 0 {
        i -= 1;
        if d[i] == b'\r' || d[i] == b'\n' {
            let line = &d[i + 1..end];
            end = i;
            let t = trim(line);
            if t == b"startxref" {
                if prev.is_empty() || !prev.iter().all(|c| c.is_ascii_digit()) {
                    bail!("pdf-startxref-digits");
                }
                let v: u64 = std::str::from_utf8(prev).unwrap().parse().map_err(|_| Bail("pdf-startxref".into()))?;
                if v >= (1 << 31) {
                    bail!("pdf-startxref-big");
                }
                return Ok(v as usize);
            }
            if !t.is_empty() {
                prev = t;
            }
        }
    }
    bail!("pdf-no-startxref")
}
fn trim(b: &[u8]) -> &[u8] {
    let mut s = 0;
    let mut e = b.len();
    while s < e && is_ws(b[s]) {
        s += 1;
    }
    while e > s && is_ws(b[e - 1]) {
        e -= 1;
    }
    &b[s..e]
}
fn read_xref_from<'a>(doc: &Doc<'a>, start: usize, depth: u32) -> R<()> {
    if depth > 40 || start >= doc.d.len() {
        bail!("pdf-xref-chain");
    }
    let mut ps = Ps::new(doc.d, start, Some(doc), false);
    let (tpos, tok) = match ps.lx.next()? {
        Some(t) => t,
        None => bail!("pdf-xref-eof"),
    };
    let xr = if let O::I(_) = tok {
        ps.lx.pos = tpos;
        let _ = ps.lx.next()?;
        let _ = ps.lx.next()?;
        let _ = ps.lx.next()?;
        let (_, st) = ps.next_object()?;
        let st = match st {
            O::Stm(s) => s,
            _ => bail!("pdf-xref-notstream"),
        };
        if !matches!(dget(&st.dict, "Type"), Some(O::Name(n)) if n == "XRef") {
            bail!("pdf-xref-type");
        }
        let size = match dget(&st.dict, "Size") {
            Some(O::I(v)) => *v,
            _ => bail!("pdf-xref-size"),
        };
        let idx: Vec<i64> = match dget(&st.dict, "Index") {
            None => vec![0, size],
            Some(O::Arr(a)) => a.iter().map(|x| if let O::I(v) = x { Ok(*v) } else { Err(Bail("pdf-index".into())) }).collect::<R<Vec<_>>>()?,
            _ => bail!("pdf-index"),
        };
        if idx.len() % 2 != 0 {
            bail!("pdf-index-odd");
        }
        let ranges: Vec<(i64, i64)> = idx.chunks(2).map(|c| (c[0], c[1])).collect();
        let w: Vec<usize> = match dget(&st.dict, "W") {
            Some(O::Arr(a)) if a.len() == 3 => a.iter().map(|x| if let O::I(v) = x { if *v >= 0 { Ok(*v as usize) } else { Err(Bail("pdf-W".into())) } } else { Err(Bail("pdf-W".into())) }).collect::<R<Vec<_>>>()?,
            _ => bail!("pdf-W"),
        };
        if matches!(dget(&st.dict, "Length"), Some(O::Ref(_))) {
            bail!("pdf-xref-length-ref");
        }
        let data = doc.stream_data(&st)?;
        Xr::Stream { ranges, data, fl: [w[0], w[1], w[2]], trailer: st.dict.clone() }
    } else {
        if !kw(&tok, b"xref") {
            bail!("pdf-xref-kw");
        }
        let _ = ps.lx.nextline();
        let mut offs: HashMap<i64, (Option<i64>, i64, i64)> = HashMap::new();
        loop {
            let (lp, line) = match ps.lx.nextline() {
                Some(x) => x,
                None => bail!("pdf-xref-eof"),
            };
            let line = trim(line);
            if line.is_empty() {
                continue;
            }
            if line.starts_with(b"trailer") {
                ps.lx.pos = lp;
                break;
            }
            let f: Vec<&[u8]> = line.split(|c| *c == b' ').collect();
            if f.len() != 2 {
                bail!("pdf-xref-line");
            }
            let p = |b: &[u8]| std::str::from_utf8(b).ok().and_then(|s| s.parse::<i64>().ok());
            let (s, nobj) = match (p(f[0]), p(f[1])) {
                (Some(a), Some(b)) => (a, b),
                _ => bail!("pdf-xref-line"),
            };
            for objid in s..s + nobj {
                let (_, l) = match ps.lx.nextline() {
                    Some(x) => x,
                    None => bail!("pdf-xref-eof"),
                };
                let l = trim(l);
                let f: Vec<&[u8]> = l.split(|c| *c == b' ').collect();
                if f.len() != 3 {
                    bail!("pdf-xref-entry");
                }
                if f[2] != b"n" {
                    continue;
                }
                match (p(f[0]), p(f[1])) {
                    (Some(a), Some(g)) => {
                        offs.insert(objid, (None, a, g));
                    }
                    _ => bail!("pdf-xref-entry-int"),
                }
            }
        }
        let (_, t) = match ps.lx.next()? {
            Some(x) => x,
            None => bail!("pdf-trailer"),
        };
        if !kw(&t, b"trailer") {
            bail!("pdf-trailer");
        }
        let dobj = match ps.next_object() {
            Ok((_, O::Dict(d))) => d,
            Ok(_) => bail!("pdf-trailer-dict"),
            Err(e) if e.0 == "pdf-eof" => match ps.curstack.pop() {
                Some((_, O::Dict(d))) if ps.curstack.is_empty() && ps.context.is_empty() => d,
                _ => bail!("pdf-trailer-eof"),
            },
            Err(e) => return Err(e),
        };
        let tr = dobj.as_ref().clone();
        Xr::Table(offs, tr)
    };
    let tr = xr.trailer().clone();
    doc.xrefs.borrow_mut().push(xr);
    if let Some(x) = dget(&tr, "XRefStm") {
        match doc.resolve(x)? {
            O::I(p) if p >= 0 => read_xref_from(doc, p as usize, depth + 1)?,
            _ => bail!("pdf-xrefstm"),
        }
    }
    if let Some(x) = dget(&tr, "Prev") {
        match doc.resolve(x)? {
            O::I(p) if p >= 0 => read_xref_from(doc, p as usize, depth + 1)?,
            _ => bail!("pdf-prev"),
        }
    }
    Ok(())
}
fn decode_pdfdoc(b: &[u8]) -> String {
    b.iter().map(|&c| char::from_u32(PDFDOC[c as usize]).unwrap()).collect()
}
fn pdf_str(v: &[u8]) -> R<String> {
    if v.starts_with(&[0xfe, 0xff]) {
        return Ok(codecs::utf16(&v[2..], false));
    }
    if v.starts_with(&[0xff, 0xfe]) {
        return Ok(codecs::utf16(&v[2..], true));
    }
    if v.starts_with(&[0xef, 0xbb, 0xbf]) {
        return match std::str::from_utf8(&v[3..]) {
            Ok(s) => Ok(s.to_string()),
            Err(_) => bail!("pdf-bom-utf8"),
        };
    }
    if v.iter().any(|b| *b >= 0x80) {
        if let Ok(s) = std::str::from_utf8(v) {
            if s.chars().any(|c| (c as u32) >= 0x80) {
                return Ok(s.to_string());
            }
        }
    }
    Ok(decode_pdfdoc(v))
}
const PDF_INFO: [(&str, &str); 8] = [
    ("Title", "title"),
    ("Subject", "subject"),
    ("Author", "authors"),
    ("Keywords", "keywords"),
    ("Creator", "application"),
    ("Producer", "producer"),
    ("CreationDate", "created"),
    ("ModDate", "modified"),
];
const XMP_MAP: [(&str, &str); 14] = [
    ("title", "title"),
    ("creator", "authors"),
    ("description", "description"),
    ("subject", "keywords"),
    ("Keywords", "keywords"),
    ("Producer", "producer"),
    ("CreatorTool", "application"),
    ("CreateDate", "created"),
    ("ModifyDate", "modified"),
    ("MetadataDate", "_metadate"),
    ("language", "language"),
    ("publisher", "publisher"),
    ("rights", "rights"),
    ("identifier", "identifier"),
];
fn itertext(n: xmlt::N) -> String {
    let mut s = String::new();
    for d in n.descendants() {
        if d.is_text() {
            s.push_str(d.text().unwrap_or(""));
        }
    }
    s
}
enum XV {
    S(String),
    L(Vec<String>),
}
fn xmp_put(m: &mut Dm, f: &str, v: Option<XV>) -> R<()> {
    let v = match v {
        None => return Ok(()),
        Some(v) => v,
    };
    match (f, v) {
        ("authors", XV::S(s)) => m.put_split("authors", Some(&s)),
        ("keywords", XV::S(s)) => m.put_split("keywords", Some(&s)),
        ("authors", XV::L(l)) | ("keywords", XV::L(l)) => {
            let it: Vec<&str> = l.iter().map(|x| x.as_str()).collect();
            m.put_items(f, &it);
        }
        ("created", XV::S(s)) | ("modified", XV::S(s)) => m.put_date(f, Some(&s))?,
        (_, XV::S(s)) => m.put_str(f, Some(&s)),
        (_, XV::L(_)) => bail!("xmp-list-in-str"),
    }
    Ok(())
}
fn xmp(m: &mut Dm, data: &str, std: &str) -> R<()> {
    let s = data;
    let (mut a, mut b) = (s.find("<x:xmpmeta").map(|x| x as i64).unwrap_or(-1), s.rfind("</x:xmpmeta>").map(|x| x as i64).unwrap_or(-1));
    if a < 0 {
        a = s.find("<rdf:RDF").map(|x| x as i64).unwrap_or(-1);
        b = s.rfind("</rdf:RDF>").map(|x| x as i64).unwrap_or(-1);
        if b >= 0 {
            b += "</rdf:RDF>".len() as i64;
        }
    } else if b >= 0 {
        b += "</x:xmpmeta>".len() as i64;
    }
    let body = if a >= 0 && b > a { &s[a as usize..b as usize] } else { s };
    if body.is_empty() {
        return Ok(());
    }
    let doc = xmlt::parse(body)?;
    m.std(std);
    for desc in doc.root_element().descendants().filter(|e| e.is_element() && xmlt::ln(*e) == "Description") {
        for at in desc.attributes() {
            let kk = at.name();
            if let Some((_, f)) = XMP_MAP.iter().find(|(x, _)| *x == kk) {
                m.raw(std, kk, MV::s(at.value()));
                if !f.starts_with('_') {
                    xmp_put(m, f, Some(XV::S(at.value().to_string())))?;
                }
            }
        }
        for el in desc.children().filter(|c| c.is_element()) {
            let k = xmlt::ln(el);
            let f = match XMP_MAP.iter().find(|(x, _)| *x == k) {
                Some((_, f)) => *f,
                None => continue,
            };
            let lis: Vec<String> = el.descendants().filter(|x| x.is_element() && xmlt::ln(*x) == "li").filter_map(|li| clean(&itertext(li))).collect();
            let v: Option<XV> = if matches!(k, "title" | "description" | "rights") {
                match lis.first() {
                    Some(x) => Some(XV::S(x.clone())),
                    None => clean(&itertext(el)).map(XV::S),
                }
            } else if !lis.is_empty() {
                Some(XV::L(lis))
            } else {
                clean(&itertext(el)).map(XV::S)
            };
            match &v {
                Some(XV::S(s)) => m.raw(std, k, MV::s(s)),
                Some(XV::L(l)) => m.raw(std, k, MV::S(l.join("; "))),
                None => {}
            }
            if !f.starts_with('_') {
                xmp_put(m, f, v)?;
            }
        }
    }
    Ok(())
}
pub fn pdf(path: &str) -> R<Dm> {
    let data = crate::e2e::detect::metadata_bytes(path)?;
    if !data.starts_with(b"%PDF") && !data[..data.len().min(1024)].windows(4).any(|w| w == b"%PDF") {
        bail!("pdf-header");
    }
    let doc = Doc { d: &data, xrefs: RefCell::new(vec![]), cache: RefCell::new(HashMap::new()), objstm: RefCell::new(HashMap::new()), depth: RefCell::new(0) };
    let start = find_xref(&data)?;
    read_xref_from(&doc, start, 0)?;
    let mut infos: Vec<Vec<(String, O)>> = vec![];
    let mut catalog: Option<Vec<(String, O)>> = None;
    let xr = doc.xrefs.borrow().clone();
    for x in xr.iter() {
        let tr = x.trailer();
        if dget(tr, "Encrypt").is_some() {
            bail!("pdf-encrypted");
        }
        if let Some(i) = dget(tr, "Info") {
            infos.push(doc.dict_value(i)?);
        }
        if let Some(r) = dget(tr, "Root") {
            catalog = Some(doc.dict_value(r)?);
            break;
        }
    }
    let cat = match catalog {
        Some(c) => c,
        None => bail!("pdf-no-root"),
    };
    let mut info: Vec<(String, MV)> = vec![];
    for d in &infos {
        for (k, v) in d {
            let v = doc.resolve(v)?;
            let item: Option<MV> = match &v {
                O::Name(n) => Some(MV::S(n.clone())),
                O::Str(b) => Some(MV::S(pdf_str(b)?)),
                O::I(i) => Some(MV::I(*i)),
                O::F(f) => {
                    if !f.is_finite() {
                        bail!("pdf-nonfinite");
                    }
                    Some(MV::F(*f))
                }
                O::B(b) => Some(MV::B(*b)),
                _ => None,
            };
            if let Some(it) = item {
                if !info.iter().any(|(a, _)| a == k) {
                    info.push((k.clone(), it));
                }
            }
        }
    }
    let mut m = Dm::new();
    if !info.is_empty() {
        m.std("pdf-info");
        for (k, v) in &info {
            let mv = v.clone();
            m.raw("pdf-info", k, mv.clone());
            if let Some((_, f)) = PDF_INFO.iter().find(|(a, _)| a == k) {
                match &mv {
                    MV::S(s) => match *f {
                        "authors" => m.put_split("authors", Some(s)),
                        "keywords" => m.put_split("keywords", Some(s)),
                        "created" | "modified" => m.put_date(f, Some(s))?,
                        _ => m.put_str(f, Some(s)),
                    },
                    _ => bail!("pdf-info-nonstr"),
                }
            } else if k != "Trapped" {
                if let MV::S(s) = &mv {
                    m.custom(Some(k), clean(s).map_or(MV::N, MV::S));
                }
            }
        }
    }
    if let Some(md) = dget(&cat, "Metadata") {
        if let O::Stm(s) = doc.resolve(md)? {
            let raw = doc.stream_data(&s)?;
            let txt = match String::from_utf8(raw) {
                Ok(t) => t,
                Err(_) => bail!("pdf-xmp-utf8"),
            };
            if !txt.is_empty() {
                xmp(&mut m, &txt, "pdf-xmp")?;
            }
        }
    }
    if let Some(p) = dget(&cat, "Pages") {
        if let O::Dict(pd) = doc.resolve(p)? {
            if let Some(c) = dget(&pd, "Count") {
                if let O::I(n) = doc.resolve(c)? {
                    m.put_count("page_count", Some(n), true);
                }
            }
        }
    }
    if let Some(l) = dget(&cat, "Lang") {
        if let O::Str(b) = doc.resolve(l)? {
            let s = pdf_str(&b)?;
            if !s.is_empty() {
                m.put_str("language", Some(&s));
            }
        }
    }
    Ok(m)
}

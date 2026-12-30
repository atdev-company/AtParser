// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-FileCopyrightText: Copyright (c) 2004-2016 Yusuke Shinyama
// SPDX-FileCopyrightText: Copyright (c) 2015 Jeremy Singer-Vine
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0 AND MIT
// Derived from pdfminer.six (MIT, (c) Yusuke Shinyama) and pdfplumber (MIT, (c) Jeremy Singer-Vine), translated to Rust. See THIRD_PARTY_NOTICES.
use super::filt;
use super::lex::*;
use super::obj::*;
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

enum XRef {
    Table { offsets: HashMap<u32, (Option<u32>, i64, i64)>, trailer: Rc<Dict> },
    Stream { data: Rc<Vec<u8>>, entlen: usize, fl: [usize; 3], ranges: Vec<(i64, i64)>, trailer: Rc<Dict> },
}

impl XRef {
    fn trailer(&self) -> &Rc<Dict> {
        match self {
            XRef::Table { trailer, .. } => trailer,
            XRef::Stream { trailer, .. } => trailer,
        }
    }
    fn get_pos(&self, objid: u32) -> Option<(Option<u32>, i64, i64)> {
        match self {
            XRef::Table { offsets, .. } => offsets.get(&objid).copied(),
            XRef::Stream { data, entlen, fl, ranges, .. } => {
                let objid = objid as i64;
                let mut index = 0i64;
                let mut found = false;
                for &(start, nobjs) in ranges {
                    if start <= objid && objid < start + nobjs {
                        index += objid - start;
                        found = true;
                        break;
                    } else {
                        index += nobjs;
                    }
                }
                if !found {
                    return None;
                }
                let off = *entlen * index as usize;
                let ent: &[u8] = if off < data.len() { &data[off..(off + *entlen).min(data.len())] } else { &[] };
                let nun = |s: &[u8], default: i64| -> i64 {
                    if s.is_empty() {
                        default
                    } else {
                        let mut v: i64 = 0;
                        for &c in s {
                            v = v.wrapping_shl(8) | c as i64;
                        }
                        v
                    }
                };
                let f1 = nun(&ent[..fl[0].min(ent.len())], 1);
                let f2 = nun(&ent[fl[0].min(ent.len())..(fl[0] + fl[1]).min(ent.len())], 0);
                let f3 = nun(&ent[(fl[0] + fl[1]).min(ent.len())..], 0);
                if f1 == 1 {
                    Some((None, f2, f3))
                } else if f1 == 2 {
                    Some((Some(f2 as u32), f3, 0))
                } else {
                    None
                }
            }
        }
    }
}

pub struct Doc {
    pub crypt: RefCell<Option<Rc<super::crypt::Crypt>>>,
    pub data: Rc<Vec<u8>>,
    xrefs: RefCell<Vec<XRef>>,
    ready: RefCell<bool>,
    cache: RefCell<HashMap<u32, Obj>>,
    parsed_objs: RefCell<HashMap<u32, Rc<(Vec<Obj>, i64)>>>,
    pub catalog: RefCell<Rc<Dict>>,
    pub info: RefCell<Vec<Rc<Dict>>>,
}

impl Ctx for Doc {
    fn int_len(&self, o: &Obj) -> R<i64> {
        if !*self.ready.borrow() {
            if matches!(o, Obj::Ref(_)) {
                return bl("Length ref before document init");
            }
        }
        match self.resolve(o)? {
            Obj::Int(i) => Ok(i),
            _ => Ok(0),
        }
    }
}

fn parse_int_field(b: &[u8]) -> R<Option<i64>> {
    let d = if !b.is_empty() && (b[0] == b'-' || b[0] == b'+') { &b[1..] } else { b };
    if d.is_empty() || !d.iter().all(|c| c.is_ascii_digit()) {
        return bl("int field");
    }
    let s = std::str::from_utf8(b).unwrap();
    match s.parse::<i64>() {
        Ok(v) => Ok(Some(v)),
        Err(_) => bl("int field big"),
    }
}

impl Doc {
    pub fn open(data: Rc<Vec<u8>>) -> R<Rc<Doc>> {
        let doc = Rc::new(Doc {
            crypt: RefCell::new(None),
            data: data.clone(),
            xrefs: RefCell::new(vec![]),
            ready: RefCell::new(false),
            cache: RefCell::new(HashMap::new()),
            parsed_objs: RefCell::new(HashMap::new()),
            catalog: RefCell::new(Rc::new(Dict::new())),
            info: RefCell::new(vec![]),
        });
        let mut sp = StackParser::new(Lexer::from_data(data)?, Mode::Pdf);
        let pos = doc.find_xref()?;
        let mut xr: Vec<XRef> = vec![];
        doc.read_xref_from(&mut sp, pos, &mut xr, 0)?;
        *doc.xrefs.borrow_mut() = xr;
        let mut found_root = false;
        let n = doc.xrefs.borrow().len();
        for i in 0..n {
            let trailer = doc.xrefs.borrow()[i].trailer().clone();
            if trailer.len() == 0 {
                continue;
            }
            if trailer.has("Encrypt") {
                *doc.ready.borrow_mut() = true;
                doc.init_crypt(&trailer)?;
            }
            *doc.ready.borrow_mut() = true;
            if let Some(info) = trailer.get("Info") {
                let d = doc.dict_value(info)?;
                doc.info.borrow_mut().push(d);
            }
            if let Some(root) = trailer.get("Root") {
                let c = doc.dict_value(root)?;
                *doc.catalog.borrow_mut() = c;
                found_root = true;
                break;
            }
        }
        *doc.ready.borrow_mut() = true;
        if !found_root {
            return bl("no Root");
        }
        Ok(doc)
    }

    fn find_xref(&self) -> R<usize> {
        let mut prev: Vec<u8> = vec![];
        for line in RevLines::new(self.data.clone()) {
            let line: Vec<u8> = {
                let mut a = 0;
                let mut b = line.len();
                while a < b && is_space(line[a]) {
                    a += 1;
                }
                while b > a && is_space(line[b - 1]) {
                    b -= 1;
                }
                line[a..b].to_vec()
            };
            if line == b"startxref" {
                if prev.is_empty() || !prev.iter().all(|c| c.is_ascii_digit()) {
                    return bl("xref pos not digit");
                }
                let s = std::str::from_utf8(&prev).unwrap();
                let start: i64 = s.parse().map_err(|_| PErr::Bail("xref pos".into()))?;
                if start >= (1i64 << 31) {
                    return bl("xref pos too large");
                }
                return Ok(start as usize);
            }
            if !line.is_empty() {
                prev = line;
            }
        }
        bl("no startxref")
    }

    fn read_xref_from(&self, sp: &mut StackParser, start: usize, xrefs: &mut Vec<XRef>, depth: usize) -> R<()> {
        if depth > 64 {
            return bl("xref chain depth");
        }
        sp.seek(start)?;
        sp.reset();
        let (pos, token) = match sp.lx.nexttoken() {
            Ok(t) => t,
            Err(PErr::Eof) => return bl("xref eof"),
            Err(e) => return Err(e),
        };
        let xref;
        if let Obj::Int(_) = token {
            sp.seek(pos)?;
            sp.reset();
            xref = self.load_xref_stream(sp)?;
        } else if token.is_kw("xref") {
            sp.lx.nextline()?;
            xref = self.load_xref_table(sp)?;
        } else {
            return bl("xref token");
        }
        let trailer = xref.trailer().clone();
        xrefs.push(xref);
        if let Some(x) = trailer.get("XRefStm") {
            let p = match x {
                Obj::Int(i) => *i,
                _ => return bl("XRefStm"),
            };
            if p < 0 {
                return bl("XRefStm neg");
            }
            self.read_xref_from(sp, p as usize, xrefs, depth + 1)?;
        }
        if let Some(x) = trailer.get("Prev") {
            let p = match x {
                Obj::Int(i) => *i,
                _ => return bl("Prev"),
            };
            if p < 0 {
                return bl("Prev neg");
            }
            self.read_xref_from(sp, p as usize, xrefs, depth + 1)?;
        }
        Ok(())
    }

    fn load_xref_table(&self, sp: &mut StackParser) -> R<XRef> {
        let mut offsets: HashMap<u32, (Option<u32>, i64, i64)> = HashMap::new();
        loop {
            let (pos, line) = match sp.lx.nextline() {
                Ok(x) => x,
                Err(PErr::Eof) => return bl("xref table eof"),
                Err(e) => return Err(e),
            };
            let line = trim(&line);
            if line.is_empty() {
                continue;
            }
            if line.starts_with(b"trailer") {
                sp.seek(pos)?;
                break;
            }
            let f: Vec<&[u8]> = line.split(|&c| c == b' ').collect();
            if f.len() != 2 {
                return bl("xref subsection header");
            }
            let start = parse_int_field(f[0])?.unwrap();
            let nobjs = parse_int_field(f[1])?.unwrap();
            if nobjs < 0 || nobjs > 10_000_000 {
                return bl("xref nobjs");
            }
            let mut objid = start;
            while objid < start + nobjs {
                let l = match sp.lx.nextline() {
                    Ok((_, l)) => l,
                    Err(PErr::Eof) => return bl("xref eof"),
                    Err(e) => return Err(e),
                };
                let l = trim(&l);
                let f: Vec<&[u8]> = l.split(|&c| c == b' ').collect();
                if f.len() != 3 {
                    return bl("xref entry format");
                }
                if f[2] != b"n" {
                    objid += 1;
                    continue;
                }
                let pos_i = parse_int_field(f[0])?.unwrap();
                let gen_i = parse_int_field(f[1])?.unwrap();
                if objid < 0 || objid > u32::MAX as i64 {
                    return bl("xref objid");
                }
                offsets.insert(objid as u32, (None, pos_i, gen_i));
                objid += 1;
            }
        }
        let (_, kwd) = match sp.lx.nexttoken() {
            Ok(x) => x,
            Err(_) => return bl("trailer eof"),
        };
        if !kwd.is_kw("trailer") {
            return bl("trailer kw");
        }
        let (_, dic) = match sp.nextobject(self) {
            Ok(x) => x,
            Err(_) => return bl("trailer dict"),
        };
        let trailer = match dic {
            Obj::Dict(d) => d,
            _ => return bl("trailer not a dict"),
        };
        Ok(XRef::Table { offsets, trailer })
    }

    fn load_xref_stream(&self, sp: &mut StackParser) -> R<XRef> {
        for _ in 0..3 {
            sp.lx.nexttoken().map_err(|_| PErr::Bail("xref stream header".into()))?;
        }
        let (_, st) = sp.nextobject(self).map_err(|e| match e {
            PErr::Eof => PErr::Bail("xref stream eof".into()),
            e => e,
        })?;
        let stream = match st {
            Obj::Stream(s) => s,
            _ => return bl("xref stream not a stream"),
        };
        if !stream.attrs.get("Type").map_or(false, |t| t.is_name("XRef")) {
            return bl("xref stream type");
        }
        let size = match stream.attrs.get("Size") {
            Some(Obj::Int(i)) => *i,
            _ => return bl("xref Size"),
        };
        let index: Vec<i64> = match stream.attrs.get("Index") {
            None => vec![0, size],
            Some(Obj::Arr(a)) => {
                let mut v = vec![];
                for x in a.iter() {
                    match x {
                        Obj::Int(i) => v.push(*i),
                        _ => return bl("Index entry"),
                    }
                }
                v
            }
            _ => return bl("Index"),
        };
        if index.len() % 2 != 0 {
            return bl("Index odd");
        }
        let ranges: Vec<(i64, i64)> = index.chunks(2).map(|c| (c[0], c[1])).collect();
        let w = match stream.attrs.get("W") {
            Some(Obj::Arr(a)) if a.len() == 3 => {
                let mut v = [0usize; 3];
                for (i, x) in a.iter().enumerate() {
                    match x {
                        Obj::Int(n) if *n >= 0 && *n < 16 => v[i] = *n as usize,
                        _ => return bl("W entry"),
                    }
                }
                v
            }
            _ => return bl("W"),
        };
        let data = self.stream_data(&stream)?;
        let entlen = w[0] + w[1] + w[2];
        Ok(XRef::Stream { data, entlen, fl: w, ranges, trailer: stream.attrs.clone() })
    }

    pub fn getobj(&self, objid: u32) -> R<Option<Obj>> {
        if self.xrefs.borrow().is_empty() {
            return bl("PDFDocument not initialized");
        }
        if let Some(o) = self.cache.borrow().get(&objid) {
            return Ok(Some(o.clone()));
        }
        let nx = self.xrefs.borrow().len();
        for xi in 0..nx {
            let pos = self.xrefs.borrow()[xi].get_pos(objid);
            let (strmid, index, genno) = match pos {
                Some(p) => p,
                None => continue,
            };
            let r: R<Obj> = if let Some(sid) = strmid {
                let so = match self.getobj(sid)? {
                    Some(o) => o,
                    None => Obj::Null,
                };
                let stream = match so {
                    Obj::Stream(s) => Some(s),
                    _ => None,
                };
                match stream {
                    None => bl("objstm not a stream"),
                    Some(s) => self.getobj_objstm(&s, index, sid),
                }
            } else {
                if index < 0 {
                    return bl("neg offset");
                }
                let o = self.getobj_parse(index as usize, objid);
                match o {
                    Ok(o) => self.decipher_all(objid, genno as u32, o),
                    e => e,
                }
            };
            let obj = match r {
                Ok(o) => o,
                Err(PErr::Eof) => continue,
                Err(PErr::Bail(m)) if m == "PDFSyntaxError" => continue,
                Err(e) => return Err(e),
            };
            let obj = match obj {
                Obj::Stream(s) => {
                    let s = match Rc::try_unwrap(s) {
                        Ok(mut s) => {
                            s.objid = Some(objid);
                            s.genno = genno as u32;
                            s
                        }
                        Err(_) => return bl("shared stream"),
                    };
                    Obj::Stream(Rc::new(s))
                }
                o => o,
            };
            self.cache.borrow_mut().insert(objid, obj.clone());
            return Ok(Some(obj));
        }
        Ok(None)
    }

    fn init_crypt(&self, trailer: &Rc<Dict>) -> R<()> {
        let eb = |m: String| PErr::Bail(format!("encrypt: {}", m));
        let docid0: Vec<u8> = match trailer.get("ID") {
            None => vec![],
            Some(i) => {
                let l = self.list_value(i)?;
                match l.first() {
                    Some(Obj::Str(s)) => (**s).clone(),
                    Some(_) => return bl("encrypt: docid type"),
                    None => return bl("encrypt: empty ID"),
                }
            }
        };
        let enc = self.dict_value(trailer.get("Encrypt").unwrap())?;
        match self.dget(&enc, "Filter")? {
            Some(Obj::Name(n)) if n.as_slice() == b"Standard" => {}
            _ => return bl("encrypt: filter"),
        }
        let geti = |k: &str, d: Option<i64>| -> R<i64> {
            match enc.get(k) {
                Some(v) => self.int_value(v),
                None => d.ok_or_else(|| PErr::Bail(format!("encrypt: missing {}", k))),
            }
        };
        let gets = |k: &str, req: bool| -> R<Vec<u8>> {
            match enc.get(k) {
                Some(v) => Ok(match self.resolve(v)? {
                    Obj::Str(s) => (*s).clone(),
                    _ => vec![],
                }),
                None if req => Err(PErr::Bail(format!("encrypt: missing {}", k))),
                None => Ok(vec![]),
            }
        };
        let v = geti("V", Some(0))?;
        let r = geti("R", None)?;
        let p0 = geti("P", None)?;
        let p = if p0 > 0 { p0 } else { p0 + (1i64 << 32) };
        let o = gets("O", true)?;
        let u = gets("U", true)?;
        let length = geti("Length", Some(40))?;
        let mut pr = super::crypt::Params { v, r, p, o, u, length, docid0, oe: vec![], ue: vec![], encrypt_metadata: true, cf: None };
        if v >= 4 {
            let name = |k: &str| -> R<String> {
                match enc.get(k) {
                    Some(x) => match self.resolve(x)? {
                        Obj::Name(n) => Ok(String::from_utf8_lossy(&n).to_string()),
                        _ => bl("encrypt: name"),
                    },
                    None => bl("encrypt: missing name"),
                }
            };
            let cfd = self.dict_value(enc.get("CF").ok_or_else(|| PErr::Bail("encrypt: no CF".into()))?)?;
            let mut cf = vec![];
            for (k, val) in cfd.items.iter() {
                let d = match self.resolve(val)? {
                    Obj::Dict(d) => d,
                    _ => return bl("encrypt: CF entry"),
                };
                let c = match d.get("CFM") {
                    Some(x) => match self.resolve(x)? {
                        Obj::Name(n) => String::from_utf8_lossy(&n).to_string(),
                        _ => return bl("encrypt: CFM"),
                    },
                    None => return bl("encrypt: CFM missing"),
                };
                cf.push((k.to_string(), c));
            }
            pr.cf = Some((name("StmF")?, name("StrF")?, cf));
            pr.encrypt_metadata = match enc.get("EncryptMetadata") {
                None => true,
                Some(x) => match self.resolve(x)? {
                    Obj::Bool(b) => b,
                    Obj::Int(i) => i != 0,
                    _ => return bl("encrypt: EncryptMetadata"),
                },
            };
            if v == 5 {
                pr.oe = gets("OE", true)?;
                pr.ue = gets("UE", true)?;
            }
        }
        let c = super::crypt::Crypt::new(&pr).map_err(eb)?;
        *self.crypt.borrow_mut() = Some(Rc::new(c));
        Ok(())
    }
    fn decipher_all(&self, objid: u32, genno: u32, o: Obj) -> R<Obj> {
        let c = match self.crypt.borrow().clone() {
            Some(c) => c,
            None => return Ok(o),
        };
        fn go(c: &super::crypt::Crypt, objid: u32, genno: u32, o: &Obj) -> R<Obj> {
            Ok(match o {
                Obj::Str(s) if !s.is_empty() => Obj::Str(Rc::new(c.decrypt(objid, genno, s, false).map_err(|m| PErr::Bail(format!("decrypt: {}", m)))?)),
                Obj::Arr(a) => {
                    let mut v = Vec::with_capacity(a.len());
                    for x in a.iter() {
                        v.push(go(c, objid, genno, x)?);
                    }
                    Obj::Arr(Rc::new(v))
                }
                Obj::Dict(d) => {
                    let mut items = Vec::with_capacity(d.items.len());
                    for (k, x) in d.items.iter() {
                        items.push((k.clone(), go(c, objid, genno, x)?));
                    }
                    Obj::Dict(Rc::new(Dict::from_items(items)))
                }
                o => o.clone(),
            })
        }
        go(&c, objid, genno, &o)
    }
    fn getobj_parse(&self, pos: usize, objid: u32) -> R<Obj> {
        let mut sp = StackParser::new(Lexer::from_data(self.data.clone())?, Mode::Pdf);
        sp.seek(pos)?;
        let (_, objid1) = sp.lx.nexttoken()?;
        let (_, _genno) = sp.lx.nexttoken()?;
        let (_, mut kwd) = sp.lx.nexttoken()?;
        let mut objid1 = objid1;
        if !matches!(&objid1, Obj::Int(i) if *i == objid as i64) {
            let mut x: Vec<Obj> = vec![];
            while !kwd.is_kw("obj") {
                let (_, k) = sp.lx.nexttoken()?;
                kwd = k;
                x.push(kwd.clone());
            }
            if x.len() >= 2 {
                objid1 = x[x.len() - 2].clone();
            }
        }
        match &objid1 {
            Obj::Int(i) if *i == objid as i64 => {}
            Obj::Real(_) | Obj::Bool(_) => return bl("objid float"),
            _ => return Err(PErr::Bail("PDFSyntaxError".into())),
        }
        if !kwd.is_kw("obj") {
            return Err(PErr::Bail("PDFSyntaxError".into()));
        }
        let (_, obj) = sp.nextobject(self)?;
        Ok(obj)
    }

    fn getobj_objstm(&self, stream: &Rc<Stream>, index: i64, _objid: u32) -> R<Obj> {
        let sid = match stream.objid {
            Some(s) => s,
            None => return bl("objstm without objid"),
        };
        let cached = self.parsed_objs.borrow().get(&sid).cloned();
        let po = match cached {
            Some(p) => p,
            None => {
                let n = match stream.attrs.get("N") {
                    Some(Obj::Int(i)) => *i,
                    None => 0,
                    _ => return bl("objstm N"),
                };
                let data = self.stream_data(stream)?;
                let mut sp = StackParser::new(Lexer::from_data(data)?, Mode::PdfStream);
                let mut objs = vec![];
                loop {
                    match sp.nextobject(self) {
                        Ok((_, o)) => objs.push(o),
                        Err(PErr::Eof) => break,
                        Err(e) => return Err(e),
                    }
                }
                let p = Rc::new((objs, n));
                self.parsed_objs.borrow_mut().insert(sid, p.clone());
                p
            }
        };
        let (objs, n) = (&po.0, po.1);
        let i = n * 2 + index;
        if i < 0 || i as usize >= objs.len() {
            return Err(PErr::Bail("PDFSyntaxError".into()));
        }
        Ok(objs[i as usize].clone())
    }

    pub fn resolve(&self, o: &Obj) -> R<Obj> {
        let mut cur = o.clone();
        let mut guard = 0;
        while let Obj::Ref(id) = cur {
            cur = self.getobj(id)?.unwrap_or(Obj::Null);
            guard += 1;
            if guard > 1000 {
                return bl("ref loop");
            }
        }
        Ok(cur)
    }
    pub fn dict_value(&self, o: &Obj) -> R<Rc<Dict>> {
        match self.resolve(o)? {
            Obj::Dict(d) => Ok(d),
            _ => Ok(Rc::new(Dict::new())),
        }
    }
    pub fn list_value(&self, o: &Obj) -> R<Rc<Vec<Obj>>> {
        match self.resolve(o)? {
            Obj::Arr(a) => Ok(a),
            _ => Ok(Rc::new(vec![])),
        }
    }
    pub fn int_value(&self, o: &Obj) -> R<i64> {
        match self.resolve(o)? {
            Obj::Int(i) => Ok(i),
            Obj::Bool(_) => bl("bool as int"),
            _ => Ok(0),
        }
    }
    pub fn num_value(&self, o: &Obj) -> R<f64> {
        match self.resolve(o)? {
            Obj::Int(i) => Ok(i as f64),
            Obj::Real(f) => Ok(f),
            Obj::Bool(_) => bl("bool as num"),
            _ => Ok(0.0),
        }
    }
    pub fn stream_value(&self, o: &Obj) -> R<Option<Rc<Stream>>> {
        match self.resolve(o)? {
            Obj::Stream(s) => Ok(Some(s)),
            _ => Ok(None),
        }
    }
    pub fn dget(&self, d: &Dict, k: &str) -> R<Option<Obj>> {
        match d.get(k) {
            Some(v) => Ok(Some(self.resolve(v)?)),
            None => Ok(None),
        }
    }

    pub fn stream_data(&self, s: &Rc<Stream>) -> R<Rc<Vec<u8>>> {
        if let Some(d) = s.data.get() {
            return Ok(d.clone());
        }
        let d = Rc::new(self.decode_stream(s)?);
        let _ = s.data.set(d.clone());
        Ok(d)
    }
    fn get_filters(&self, s: &Stream) -> R<Vec<(Obj, Obj)>> {
        let fo = match s.attrs.get("F") {
            Some(f) => Some(f),
            None => s.attrs.get("Filter"),
        };
        let filters = match fo {
            Some(f) => self.resolve(f)?,
            None => Obj::Arr(Rc::new(vec![])),
        };
        let po = match s.attrs.get("DP") {
            Some(f) => Some(f),
            None => match s.attrs.get("DecodeParms") {
                Some(f) => Some(f),
                None => s.attrs.get("FDecodeParms"),
            },
        };
        let params = match po {
            Some(f) => self.resolve(f)?,
            None => Obj::Dict(Rc::new(Dict::new())),
        };
        let falsy = match &filters {
            Obj::Null => true,
            Obj::Arr(a) => a.is_empty(),
            Obj::Int(0) => true,
            Obj::Str(s) => s.is_empty(),
            Obj::Dict(d) => d.len() == 0,
            _ => false,
        };
        if falsy {
            return Ok(vec![]);
        }
        let fl: Vec<Obj> = match filters {
            Obj::Arr(a) => a.iter().cloned().collect(),
            o => vec![o],
        };
        let pl: Vec<Obj> = match params {
            Obj::Arr(a) => a.iter().cloned().collect(),
            o => vec![o; fl.len()],
        };
        let mut out = vec![];
        for (f, p) in fl.iter().zip(pl.iter()) {
            out.push((self.resolve(f)?, self.resolve(p)?));
        }
        Ok(out)
    }
    fn decode_stream(&self, s: &Rc<Stream>) -> R<Vec<u8>> {
        let mut data: Vec<u8> = s.raw.clone();
        if let Some(c) = self.crypt.borrow().clone() {
            let id = match s.objid {
                Some(i) => i,
                None => return bl("decrypt: stream without objid"),
            };
            let meta = matches!(s.attrs.get("Type"), Some(Obj::Name(n)) if n.as_slice() == b"Metadata");
            data = c.decrypt(id, s.genno, &data, meta).map_err(|m| PErr::Bail(format!("decrypt: {}", m)))?;
        }
        let filters = self.get_filters(s)?;
        if filters.is_empty() {
            return Ok(data);
        }
        for (f, params) in filters.iter() {
            let fname = match f {
                Obj::Name(n) => n.as_slice(),
                _ => return bl("filter not a name"),
            };
            match fname {
                b"FlateDecode" | b"Fl" => data = filt::flate(&data)?,
                b"ASCII85Decode" | b"A85" => data = filt::ascii85(&data)?,
                b"ASCIIHexDecode" | b"AHx" => data = filt::asciihex(&data)?,
                b"RunLengthDecode" | b"RL" => data = filt::runlength(&data)?,
                b"DCTDecode" | b"DCT" | b"JBIG2Decode" | b"JPXDecode" => {}
                _ => return bl("unsupported filter"),
            }
            if let Obj::Dict(pd) = params {
                if let Some(pr) = pd.get("Predictor") {
                    let pred = self.int_value(pr)?;
                    let geti = |k: &str, d: i64| -> R<i64> {
                        match pd.get(k) {
                            Some(v) => self.int_value(v),
                            None => Ok(d),
                        }
                    };
                    if pred == 1 {
                    } else if pred == 2 {
                        let colors = geti("Colors", 1)?;
                        let columns = geti("Columns", 1)?;
                        let bpc = geti("BitsPerComponent", 8)?;
                        data = filt::tiff_predictor(colors, columns, bpc, &data)?;
                    } else if pred >= 10 {
                        let colors = geti("Colors", 1)?;
                        let columns = geti("Columns", 1)?;
                        let bpc = geti("BitsPerComponent", 8)?;
                        data = filt::png_predictor(colors, columns, bpc, &data)?;
                    } else {
                        return bl("unsupported predictor");
                    }
                }
            } else if !matches!(params, Obj::Null | Obj::Arr(_)) {
                return bl("odd DecodeParms");
            } else if let Obj::Arr(a) = params {
                if !a.is_empty() {
                    return bl("array DecodeParms");
                }
            }
        }
        Ok(data)
    }
}

fn trim(b: &[u8]) -> &[u8] {
    let mut a = 0;
    let mut e = b.len();
    while a < e && is_space(b[a]) {
        a += 1;
    }
    while e > a && is_space(b[e - 1]) {
        e -= 1;
    }
    &b[a..e]
}

pub struct PageObj {
    pub objid: u32,
    pub attrs: Rc<Dict>,
}

impl Doc {
    pub fn create_pages(&self) -> R<Vec<PageObj>> {
        let cat = self.catalog.borrow().clone();
        let mut out = vec![];
        let root = match cat.get("Pages") {
            Some(r) => r.clone(),
            None => return bl("no Pages"),
        };
        let mut visited: std::collections::HashSet<u32> = std::collections::HashSet::new();
        self.dfs(&root, &cat, &mut visited, &mut out, 0)?;
        if out.is_empty() {
            return bl("no pages found");
        }
        super::meta::check_page_labels(self, out.len())?;
        Ok(out)
    }
    fn dfs(&self, obj: &Obj, parent: &Dict, visited: &mut std::collections::HashSet<u32>, out: &mut Vec<PageObj>, depth: usize) -> R<()> {
        if depth > 200 {
            return bl("page tree depth");
        }
        let object_id = match obj {
            Obj::Ref(i) => *i,
            _ => return bl("page tree: not a ref"),
        };
        let d = self.dict_value(obj)?;
        let mut props: Vec<(Rc<str>, Obj)> = d.items.clone();
        if visited.contains(&object_id) {
            return Ok(());
        }
        visited.insert(object_id);
        for (k, v) in parent.items.iter() {
            if matches!(&**k, "Resources" | "MediaBox" | "CropBox" | "Rotate") && !props.iter().any(|(kk, _)| kk == k) {
                props.push((k.clone(), v.clone()));
            }
        }
        let pd = Dict::from_items(props);
        let ty = match pd.get("Type") {
            Some(t) => Some(t.clone()),
            None => pd.get("type").cloned(),
        };
        let is_pages = ty.as_ref().map_or(false, |t| t.is_name("Pages"));
        let is_page = ty.as_ref().map_or(false, |t| t.is_name("Page"));
        if is_pages && pd.has("Kids") {
            let kids = self.list_value(pd.get("Kids").unwrap())?;
            for c in kids.iter() {
                self.dfs(c, &pd, visited, out, depth + 1)?;
            }
        } else if is_page {
            out.push(PageObj { objid: object_id, attrs: Rc::new(pd) });
        }
        Ok(())
    }
}

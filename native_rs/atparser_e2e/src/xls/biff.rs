// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use crate::bail;
use crate::util::R;
use std::collections::HashMap;
use std::rc::Rc;

pub fn u16at(b: &[u8], o: usize) -> R<u16> {
    match b.get(o..o + 2) {
        Some(x) => Ok(u16::from_le_bytes([x[0], x[1]])),
        None => bail!("oob"),
    }
}
pub fn u32at(b: &[u8], o: usize) -> R<u32> {
    match b.get(o..o + 4) {
        Some(x) => Ok(u32::from_le_bytes([x[0], x[1], x[2], x[3]])),
        None => bail!("oob"),
    }
}
pub fn f64at(b: &[u8], o: usize) -> R<f64> {
    match b.get(o..o + 8) {
        Some(x) => Ok(f64::from_le_bytes([x[0], x[1], x[2], x[3], x[4], x[5], x[6], x[7]])),
        None => bail!("oob"),
    }
}
pub fn u8at(b: &[u8], o: usize) -> R<u8> {
    match b.get(o) {
        Some(x) => Ok(*x),
        None => bail!("oob"),
    }
}
pub fn slice(b: &[u8], o: usize, n: usize) -> R<&[u8]> {
    match o.checked_add(n).and_then(|e| b.get(o..e)) {
        Some(x) => Ok(x),
        None => bail!("oob"),
    }
}

fn dec_latin1(b: &[u8]) -> String {
    b.iter().map(|&c| c as char).collect()
}
pub fn dec_u16le(b: &[u8]) -> String {
    let v: Vec<u16> = b.chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect();
    let mut s = String::from_utf16_lossy(&v);
    if b.len() % 2 == 1 {
        s.push('\u{FFFD}');
    }
    s
}

pub fn cfb_stream(buf: &[u8]) -> R<Vec<u8>> {
    if buf.get(..8) != Some(&[0xd0, 0xcf, 0x11, 0xe0, 0xa1, 0xb1, 0x1a, 0xe1][..]) {
        bail!("not an OLE2 file");
    }
    let ssh = u16at(buf, 0x1E)?;
    if ssh != 9 && ssh != 12 {
        bail!("sector shift");
    }
    let ss = 1usize << ssh;
    let mss = 1usize << u16at(buf, 0x20)?;
    let nfat = u32at(buf, 0x2C)? as usize;
    let dir0 = u32at(buf, 0x30)? as usize;
    let cutoff = u32at(buf, 0x38)? as usize;
    let mfat0 = u32at(buf, 0x3C)? as usize;
    let dif0 = u32at(buf, 0x44)? as usize;
    let ndif = u32at(buf, 0x48)? as usize;
    let _ = u32at(buf, 0x40)?;
    let base = if ss > 512 { ss } else { 512 };
    let sec = |i: usize| -> R<&[u8]> {
        let o = base.checked_add(i.checked_mul(ss).unwrap_or(usize::MAX)).unwrap_or(usize::MAX);
        match o.checked_add(ss) {
            Some(e) if e <= buf.len() => Ok(&buf[o..e]),
            _ => bail!("truncated container"),
        }
    };
    let mut difat: Vec<u32> = Vec::new();
    for k in 0..109 {
        difat.push(u32at(buf, 0x4C + 4 * k)?);
    }
    let mut d = dif0 as u32;
    for _ in 0..ndif {
        if d >= 0xFFFFFFFA {
            break;
        }
        let s = sec(d as usize)?;
        for k in 0..(ss / 4 - 1) {
            difat.push(u32at(s, 4 * k)?);
        }
        d = u32at(s, ss - 4)?;
    }
    let mut fat: Vec<u32> = Vec::new();
    let use_n = if nfat <= difat.len() { nfat } else { difat.len() };
    for &f in &difat[..use_n] {
        if f >= 0xFFFFFFFA {
            continue;
        }
        let s = sec(f as usize)?;
        for k in 0..ss / 4 {
            fat.push(u32at(s, 4 * k)?);
        }
    }
    let chain = |start: u32| -> R<Vec<u32>> {
        let mut out = Vec::new();
        let mut i = start;
        while i < 0xFFFFFFFA && out.len() < 10_000_000 {
            out.push(i);
            if i as usize >= fat.len() {
                bail!("bad fat chain");
            }
            i = fat[i as usize];
        }
        Ok(out)
    };
    let mut dirdata: Vec<u8> = Vec::new();
    for i in chain(dir0 as u32)? {
        dirdata.extend_from_slice(sec(i as usize)?);
    }
    let mut ent: Option<(u32, usize)> = None;
    let mut root: Option<(u32, usize)> = None;
    let mut k = 0;
    while k + 128 <= dirdata.len() {
        let e = &dirdata[k..k + 128];
        let nl = u16at(e, 0x40)? as usize;
        let name = dec_u16le(&e[..nl.saturating_sub(2).max(0).min(128)]);
        let typ = e[0x42];
        let start = u32at(e, 0x74)?;
        let size = u32at(e, 0x78)? as usize;
        if typ == 5 {
            root = Some((start, size));
        } else if typ == 2 && (name == "Workbook" || name == "Book") && ent.is_none() {
            ent = Some((start, size));
        }
        k += 128;
    }
    let (start, size) = match ent {
        Some(e) => e,
        None => bail!("no Workbook stream"),
    };
    if size >= cutoff {
        let mut data: Vec<u8> = Vec::new();
        for i in chain(start)? {
            data.extend_from_slice(sec(i as usize)?);
        }
        if data.len() < size {
            bail!("short stream");
        }
        data.truncate(size);
        return Ok(data);
    }
    let root = match root {
        Some(r) => r,
        None => bail!("no root"),
    };
    let mut mini: Vec<u8> = Vec::new();
    for i in chain(root.0)? {
        mini.extend_from_slice(sec(i as usize)?);
    }
    let mut mfat: Vec<u32> = Vec::new();
    for i in chain(mfat0 as u32)? {
        let s = sec(i as usize)?;
        for k in 0..ss / 4 {
            mfat.push(u32at(s, 4 * k)?);
        }
    }
    let mut out: Vec<u8> = Vec::new();
    let mut nout = 0usize;
    let mut i = start;
    while i < 0xFFFFFFFA && nout * mss < size + mss {
        let a = (i as usize).saturating_mul(mss);
        let b = ((i as usize) + 1).saturating_mul(mss);
        let a2 = a.min(mini.len());
        let b2 = b.min(mini.len());
        out.extend_from_slice(&mini[a2..b2]);
        nout += 1;
        if i as usize >= mfat.len() {
            bail!("bad mini chain");
        }
        i = mfat[i as usize];
    }
    if out.len() < size {
        bail!("short mini stream");
    }
    out.truncate(size);
    Ok(out)
}

pub struct Chunks<'a> {
    pub p: Vec<&'a [u8]>,
    pub i: usize,
    pub o: usize,
    pub runs: Option<Vec<u16>>,
}
impl<'a> Chunks<'a> {
    pub fn new(p: Vec<&'a [u8]>) -> Chunks<'a> {
        Chunks { p, i: 0, o: 0, runs: None }
    }
    pub fn eof(&mut self) -> bool {
        while self.i < self.p.len() && self.o >= self.p[self.i].len() {
            self.i += 1;
            self.o = 0;
        }
        self.i >= self.p.len()
    }
    pub fn take(&mut self, mut n: usize) -> R<Vec<u8>> {
        let mut out = Vec::new();
        while n > 0 {
            if self.eof() {
                bail!("string runs past record");
            }
            let seg = self.p[self.i];
            let k = n.min(seg.len() - self.o);
            out.extend_from_slice(&seg[self.o..self.o + k]);
            self.o += k;
            n -= k;
        }
        Ok(out)
    }
    pub fn u8(&mut self) -> R<u8> {
        Ok(self.take(1)?[0])
    }
    pub fn u16(&mut self) -> R<u16> {
        let t = self.take(2)?;
        Ok(u16::from_le_bytes([t[0], t[1]]))
    }
    pub fn u32(&mut self) -> R<u32> {
        let t = self.take(4)?;
        Ok(u32::from_le_bytes([t[0], t[1], t[2], t[3]]))
    }
    pub fn skip(&mut self, mut n: usize) {
        while n > 0 {
            if self.eof() {
                return;
            }
            let k = n.min(self.p[self.i].len() - self.o);
            self.o += k;
            n -= k;
        }
    }
    pub fn ustr(&mut self, cch: Option<usize>, flags: Option<u8>) -> R<String> {
        let cch = match cch {
            Some(c) => c,
            None => self.u16()? as usize,
        };
        let flags = match flags {
            Some(f) => f,
            None => self.u8()?,
        };
        let mut wide = flags & 1 != 0;
        let nruns = if flags & 8 != 0 { self.u16()? as usize } else { 0 };
        let ext = if flags & 4 != 0 { self.u32()? as usize } else { 0 };
        let mut out = String::new();
        let mut left = cch;
        while left > 0 {
            if self.i >= self.p.len() {
                bail!("string runs past record");
            }
            let avail = (self.p[self.i].len().saturating_sub(self.o)) / if wide { 2 } else { 1 };
            let k = left.min(avail);
            if k > 0 {
                let raw = self.take(k * if wide { 2 } else { 1 })?;
                out.push_str(&if wide { dec_u16le(&raw) } else { dec_latin1(&raw) });
                left -= k;
            }
            if left > 0 {
                self.i += 1;
                self.o = 0;
                if self.i >= self.p.len() {
                    bail!("string runs past record");
                }
                if self.p[self.i].is_empty() {
                    bail!("empty chunk");
                }
                wide = self.p[self.i][0] & 1 != 0;
                self.o = 1;
            }
        }
        self.runs = None;
        if nruns > 0 {
            let rb = self.take(4 * nruns)?;
            self.runs = Some(rb.chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect());
        }
        if ext > 0 {
            self.skip(ext);
        }
        Ok(out)
    }
}

pub fn ustr_simple(d: &[u8], o: usize, len_bytes: usize) -> R<(String, usize)> {
    let mut o = o;
    let cch = if len_bytes == 1 { u8at(d, o)? as usize } else { u16at(d, o)? as usize };
    o += len_bytes;
    let fl = u8at(d, o)?;
    o += 1;
    let mut rich = 0usize;
    if fl & 8 != 0 {
        rich = u16at(d, o)? as usize;
        o += 2;
    }
    let mut ext = 0usize;
    if fl & 4 != 0 {
        ext = u32at(d, o)? as usize;
        o += 4;
    }
    let s;
    if fl & 1 != 0 {
        let a = o.min(d.len());
        let b = (o + 2 * cch).min(d.len());
        s = dec_u16le(&d[a..b]);
        o += 2 * cch;
    } else {
        let a = o.min(d.len());
        let b = (o + cch).min(d.len());
        s = dec_latin1(&d[a..b]);
        o += cch;
    }
    Ok((s, o + 4 * rich + ext))
}

#[derive(Clone, Copy)]
pub struct Xf {
    pub font: u16,
    pub fmt: u16,
    pub bd: u16,
    pub halign: u8,
}
#[derive(Clone)]
pub enum XK {
    N(f64),
    S(Rc<str>),
    B(bool),
    E(u8),
    Z,
}
#[derive(Clone)]
pub struct XC {
    pub k: XK,
    pub xf: u16,
    pub sst: Option<u32>,
}
#[derive(Clone)]
pub enum DrEv {
    E(Vec<u8>),
    O(u16, u16),
}
pub struct Sh {
    pub name: String,
    pub visible: u8,
    pub stype: u8,
    pub offset: usize,
    pub cells: HashMap<(u16, u16), XC>,
    pub order: Vec<(u16, u16)>,
    pub rows: HashMap<u16, (u16, u32)>,
    pub cols: Vec<(u16, u16, u16, u16, u16)>,
    pub merges: Vec<(u16, u16, u16, u16)>,
    pub links: Vec<((u16, u16, u16, u16), String)>,
    pub notes: Vec<(u16, u16, u16)>,
    pub default_row_h: Option<u16>,
    pub has_drawing: bool,
    pub n_obj: usize,
    pub dr: Vec<DrEv>,
    pub dr_other: std::collections::BTreeSet<u16>,
    pub fcells: Vec<((u16, u16), (u16, Vec<u8>, bool))>,
    pub shr: Vec<((u16, u16), (u16, u16, u16, u16, Vec<u8>))>,
    pub arr: Vec<((u16, u16), (u16, u16, u16, u16, Vec<u8>))>,
    pub txo: HashMap<u16, String>,
    pub defcolw: u16,
    pub stdcolw: Option<u16>,
}
impl Sh {
    fn put(&mut self, k: (u16, u16), v: XC) {
        if self.cells.insert(k, v).is_none() {
            self.order.push(k);
        }
    }
}

pub struct Book {
    pub pivot: bool,
    pub date1904: bool,
    pub codepage: u16,
    pub fonts: Vec<(u16, u16)>,
    pub xfs: Vec<Xf>,
    pub formats: HashMap<u16, String>,
    pub formats_order: Vec<u16>,
    pub charset: Option<i64>,
    pub raised: std::collections::HashSet<u16>,
    pub sheets: Vec<Sh>,
    pub sst: Vec<Rc<str>>,
    pub sst_runs: HashMap<usize, Vec<u16>>,
    pub xti: Vec<(u16, i16, i16)>,
    pub supbooks: Vec<u16>,
    pub names: Vec<(String, u16, u16, Vec<u8>)>,
    pub dgg: Vec<u8>,
}

fn rk(v: u32) -> f64 {
    let x = if v & 2 != 0 { ((v as i32) >> 2) as f64 } else { f64::from_bits(((v & 0xFFFFFFFC) as u64) << 32) };
    if v & 1 != 0 {
        x / 100.0
    } else {
        x
    }
}

pub fn parse_bytes(raw: &[u8]) -> R<Book> {
    let buf = cfb_stream(raw)?;
    let n = buf.len();
    let mut bk = Book { pivot: false, date1904: false, codepage: 1252, fonts: vec![], xfs: vec![], formats: HashMap::new(), formats_order: vec![], charset: None, raised: Default::default(), sheets: vec![], sst: vec![], sst_runs: HashMap::new(), xti: vec![], supbooks: vec![], names: vec![], dgg: Vec::new() };
    let t = u16at(&buf, 0)?;
    let ln = u16at(&buf, 2)? as usize;
    if t != 0x0809 {
        bail!("no BOF");
    }
    let ver = u16at(&buf, 4)?;
    if ver != 0x0600 {
        bail!("BIFF version");
    }
    let mut sst_parts: Option<Vec<&[u8]>> = None;
    let mut bsheets: Vec<(String, u8, u8, usize)> = Vec::new();
    let mut pos = 4 + ln;
    let mut depth = 1;
    let mut closed = false;
    while pos + 4 <= n {
        let t = u16at(&buf, pos)?;
        let ln = u16at(&buf, pos + 2)? as usize;
        let o = pos + 4;
        if t == 0 || o + ln > n {
            bail!("zero / truncated record");
        }
        let d = &buf[o..o + ln];
        match t {
            0x0809 => depth += 1,
            0x000A => {
                depth -= 1;
                if depth == 0 {
                    closed = true;
                    break;
                }
            }
            0x002F => bail!("encrypted"),
            0x00C6 | 0x00D5 => bk.pivot = true,
            0x0042 => bk.codepage = u16at(d, 0)?,
            0x0022 => bk.date1904 = u16at(d, 0)? != 0,
            0x0031 => {
                let h = u16at(d, 0)?;
                let wt = u16at(d, 6)?;
                u16at(d, 4)?;
                if bk.charset.is_none() {
                    bk.charset = Some(if d.len() > 12 { d[12] as i64 } else { 0 });
                }
                if d.len() >= 10 && u16at(d, 8)? == 1 {
                    bk.raised.insert(bk.fonts.len() as u16);
                }
                bk.fonts.push((h, wt));
                if bk.fonts.len() == 4 {
                    bk.fonts.push((h, wt));
                }
            }
            0x041E => {
                let idx = u16at(d, 0)?;
                if bk.formats.insert(idx, ustr_simple(d, 2, 2)?.0).is_none() {
                    bk.formats_order.push(idx);
                }
            }
            0x00E0 => {
                let font = u16at(d, 0)?;
                let fmt = u16at(d, 2)?;
                let _flags = u16at(d, 4)?;
                let _wrap = (u8at(d, 6)? >> 3) & 1;
                let _used = u8at(d, 9)?;
                let bd = u16at(d, 10)?;
                bk.xfs.push(Xf { font, fmt, bd, halign: u8at(d, 6)? & 7 });
            }
            0x0017 => {
                let k = u16at(d, 0)? as usize;
                let mut v = Vec::new();
                for i in 0..k {
                    v.push((u16at(d, 2 + 6 * i)?, u16at(d, 4 + 6 * i)? as i16, u16at(d, 6 + 6 * i)? as i16));
                }
                bk.xti = v;
            }
            0x01AE => bk.supbooks.push(if d.len() >= 4 { u16at(d, 2)? } else { 0 }),
            0x0018 => {
                let grbit = u16at(d, 0)?;
                let cch = u8at(d, 3)? as usize;
                let cce = u16at(d, 4)? as usize;
                let itab = u16at(d, 8)?;
                let o2 = 14;
                let wd = if u8at(d, o2)? & 1 != 0 { 2 } else { 1 };
                let nm = if grbit & 0x20 != 0 {
                    format!("\x00builtin{}", u8at(d, o2 + 1)?)
                } else {
                    let a = (o2 + 1).min(d.len());
                    let b = (o2 + 1 + cch * wd).min(d.len());
                    if wd == 2 { dec_u16le(&d[a..b]) } else { dec_latin1(&d[a..b]) }
                };
                let o3 = o2 + 1 + cch * wd;
                let a = o3.min(d.len());
                let b = (o3 + cce).min(d.len());
                bk.names.push((nm, grbit, itab, d[a..b].to_vec()));
            }
            0x0085 => {
                let off = u32at(d, 0)? as usize;
                let vis = u8at(d, 4)?;
                let typ = u8at(d, 5)?;
                let nm = ustr_simple(d, 6, 1)?.0;
                bsheets.push((nm, vis & 3, typ, off));
            }
            0x00EB => {
                let mut p2 = pos + 4 + ln;
                bk.dgg.extend_from_slice(d);
                while p2 + 4 <= n && u16at(&buf, p2)? == 0x003C {
                    let l2 = u16at(&buf, p2 + 2)? as usize;
                    let a = (p2 + 4).min(n);
                    let b = (p2 + 4 + l2).min(n);
                    bk.dgg.extend_from_slice(&buf[a..b]);
                    p2 += 4 + l2;
                }
            }
            0x00FC => {
                let mut parts: Vec<&[u8]> = vec![d];
                let mut p2 = pos + 4 + ln;
                while p2 + 4 <= n && u16at(&buf, p2)? == 0x003C {
                    let l2 = u16at(&buf, p2 + 2)? as usize;
                    let a = (p2 + 4).min(n);
                    let b = (p2 + 4 + l2).min(n);
                    parts.push(&buf[a..b]);
                    p2 += 4 + l2;
                }
                sst_parts = Some(parts);
            }
            _ => {}
        }
        pos += 4 + ln;
    }
    if !closed {
        bail!("workbook globals without EOF");
    }
    if let Some(parts) = sst_parts {
        let cnt = u32at(parts[0], 4)? as usize;
        let mut ch = Chunks::new(parts);
        ch.o = 8;
        let mut out: Vec<Rc<str>> = Vec::new();
        for _ in 0..cnt {
            if ch.eof() {
                break;
            }
            let s = ch.ustr(None, None)?;
            out.push(Rc::from(s.as_str()));
            if let Some(r) = ch.runs.take() {
                bk.sst_runs.insert(out.len() - 1, r);
            }
        }
        bk.sst = out;
    }
    for (nm, vis, typ, off) in bsheets {
        let mut sh = Sh { name: nm, visible: vis, stype: typ, offset: off, cells: HashMap::new(), order: vec![], rows: HashMap::new(), cols: vec![], merges: vec![], links: vec![], notes: vec![], default_row_h: None, has_drawing: false, n_obj: 0, dr: vec![], dr_other: Default::default(), fcells: vec![], shr: vec![], arr: vec![], txo: HashMap::new(), defcolw: 8, stdcolw: None };
        if typ == 0 {
            scan_sheet(&buf, &bk, &mut sh)?;
        } else {
            sh.has_drawing = true;
        }
        bk.sheets.push(sh);
    }
    Ok(bk)
}

fn put_fcell(sh: &mut Sh, k: (u16, u16), v: (u16, Vec<u8>, bool)) {
    match sh.fcells.iter_mut().find(|e| e.0 == k) {
        Some(e) => e.1 = v,
        None => sh.fcells.push((k, v)),
    }
}

fn scan_sheet(buf: &[u8], bk: &Book, sh: &mut Sh) -> R<()> {
    let n = buf.len();
    let mut pos = sh.offset;
    let t = u16at(buf, pos)?;
    let ln = u16at(buf, pos + 2)? as usize;
    if t != 0x0809 {
        bail!("bad sheet offset");
    }
    pos += 4 + ln;
    let mut depth = 1;
    let mut last_formula: Option<(u16, u16, u16)> = None;
    let mut cur_obj: Option<u16> = None;
    let mut closed = false;
    while pos + 4 <= n {
        let t = u16at(buf, pos)?;
        let ln = u16at(buf, pos + 2)? as usize;
        let o = pos + 4;
        let nxt = o + ln;
        if t == 0 || nxt > n {
            bail!("bad record");
        }
        match t {
            0x00FD => {
                let (r, c, xf, i) = (u16at(buf, o)?, u16at(buf, o + 2)?, u16at(buf, o + 4)?, u32at(buf, o + 6)?);
                let s: Rc<str> = if (i as usize) < bk.sst.len() { bk.sst[i as usize].clone() } else { Rc::from("") };
                sh.put((r, c), XC { k: XK::S(s), xf, sst: if bk.sst_runs.contains_key(&(i as usize)) { Some(i) } else { None } });
            }
            0x027E => {
                let (r, c, xf, v) = (u16at(buf, o)?, u16at(buf, o + 2)?, u16at(buf, o + 4)?, u32at(buf, o + 6)?);
                sh.put((r, c), XC { k: XK::N(rk(v)), xf, sst: None });
            }
            0x0203 => {
                let (r, c, xf) = (u16at(buf, o)?, u16at(buf, o + 2)?, u16at(buf, o + 4)?);
                sh.put((r, c), XC { k: XK::N(f64at(buf, o + 6)?), xf, sst: None });
            }
            0x00BD => {
                let (r, c0) = (u16at(buf, o)?, u16at(buf, o + 2)?);
                let c1 = u16at(buf, nxt - 2)?;
                let mut p2 = o + 4;
                let mut c = c0 as u32;
                while c <= c1 as u32 {
                    let xf = u16at(buf, p2)?;
                    let v = u32at(buf, p2 + 2)?;
                    sh.put((r, c as u16), XC { k: XK::N(rk(v)), xf, sst: None });
                    p2 += 6;
                    c += 1;
                }
            }
            0x0201 => {
                let (r, c, xf) = (u16at(buf, o)?, u16at(buf, o + 2)?, u16at(buf, o + 4)?);
                sh.put((r, c), XC { k: XK::Z, xf, sst: None });
            }
            0x00BE => {
                let (r, c0) = (u16at(buf, o)?, u16at(buf, o + 2)?);
                let c1 = u16at(buf, nxt - 2)?;
                let mut p2 = o + 4;
                let mut c = c0 as u32;
                while c <= c1 as u32 {
                    sh.put((r, c as u16), XC { k: XK::Z, xf: u16at(buf, p2)?, sst: None });
                    p2 += 2;
                    c += 1;
                }
            }
            0x0204 | 0x00D6 => {
                let (r, c, xf) = (u16at(buf, o)?, u16at(buf, o + 2)?, u16at(buf, o + 4)?);
                let s = ustr_simple(buf, o + 6, 2)?.0;
                sh.put((r, c), XC { k: XK::S(Rc::from(s.as_str())), xf, sst: None });
            }
            0x0205 => {
                let (r, c, xf) = (u16at(buf, o)?, u16at(buf, o + 2)?, u16at(buf, o + 4)?);
                let (v, isb) = (u8at(buf, o + 6)?, u8at(buf, o + 7)?);
                sh.put((r, c), XC { k: if isb == 0 { XK::B(v != 0) } else { XK::E(v) }, xf, sst: None });
            }
            0x0006 => {
                let (r, c, xf) = (u16at(buf, o)?, u16at(buf, o + 2)?, u16at(buf, o + 4)?);
                let cce = u16at(buf, o + 20)? as usize;
                let rg = {
                    let a = (o + 22).min(n);
                    let b = (o + 22 + cce).min(n);
                    buf[a..b].to_vec()
                };
                put_fcell(sh, (r, c), (u16at(buf, o + 14)?, rg, cce != ln.wrapping_sub(22)));
                if u8at(buf, o + 12)? == 0xFF && u8at(buf, o + 13)? == 0xFF {
                    let k = u8at(buf, o + 6)?;
                    let kk = if k == 0 {
                        last_formula = Some((r, c, xf));
                        XK::S(Rc::from(""))
                    } else if k == 1 {
                        XK::B(u8at(buf, o + 8)? != 0)
                    } else if k == 2 {
                        XK::E(u8at(buf, o + 8)?)
                    } else {
                        XK::S(Rc::from(""))
                    };
                    sh.put((r, c), XC { k: kk, xf, sst: None });
                } else {
                    sh.put((r, c), XC { k: XK::N(f64at(buf, o + 6)?), xf, sst: None });
                }
            }
            0x0207 => {
                if let Some((r, c, xf)) = last_formula {
                    let mut parts: Vec<&[u8]> = vec![&buf[o..nxt]];
                    let mut p2 = nxt;
                    while p2 + 4 <= n && u16at(buf, p2)? == 0x003C {
                        let l2 = u16at(buf, p2 + 2)? as usize;
                        let a = (p2 + 4).min(n);
                        let b = (p2 + 4 + l2).min(n);
                        parts.push(&buf[a..b]);
                        p2 += 4 + l2;
                    }
                    let mut ch = Chunks::new(parts);
                    let s = ch.ustr(None, None)?;
                    sh.put((r, c), XC { k: XK::S(Rc::from(s.as_str())), xf, sst: None });
                    last_formula = None;
                }
            }
            0x0208 => {
                let r = u16at(buf, o)?;
                let h = u16at(buf, o + 6)?;
                let fl = u32at(buf, o + 12)?;
                sh.rows.insert(r, (h, fl));
            }
            0x007D => {
                sh.cols.push((u16at(buf, o)?, u16at(buf, o + 2)?, u16at(buf, o + 4)?, u16at(buf, o + 6)?, u16at(buf, o + 8)?));
            }
            0x00E5 => {
                let k = u16at(buf, o)? as usize;
                for i in 0..k {
                    let (r0, r1, c0, c1) = (u16at(buf, o + 2 + 8 * i)?, u16at(buf, o + 4 + 8 * i)?, u16at(buf, o + 6 + 8 * i)?, u16at(buf, o + 8 + 8 * i)?);
                    sh.merges.push((r0, c0, r1, c1));
                }
            }
            0x04BC => {
                let (r0, r1, c0, c1) = (u16at(buf, o)?, u16at(buf, o + 2)?, u8at(buf, o + 4)? as u16, u8at(buf, o + 5)? as u16);
                let cce = u16at(buf, o + 8)? as usize;
                let a = (o + 10).min(n);
                let b = (o + 10 + cce).min(n);
                let v = (r0, r1, c0, c1, buf[a..b].to_vec());
                match sh.shr.iter_mut().find(|e| e.0 == (r0, c0)) {
                    Some(e) => e.1 = v,
                    None => sh.shr.push(((r0, c0), v)),
                }
            }
            0x0221 => {
                let (r0, r1, c0, c1) = (u16at(buf, o)?, u16at(buf, o + 2)?, u8at(buf, o + 4)? as u16, u8at(buf, o + 5)? as u16);
                let cce = u16at(buf, o + 12)? as usize;
                let a = (o + 14).min(n);
                let b = (o + 14 + cce).min(n);
                let v = (r0, r1, c0, c1, buf[a..b].to_vec());
                match sh.arr.iter_mut().find(|e| e.0 == (r0, c0)) {
                    Some(e) => e.1 = v,
                    None => sh.arr.push(((r0, c0), v)),
                }
            }
            0x0055 => sh.defcolw = u16at(buf, o)?,
            0x0099 => sh.stdcolw = Some(u16at(buf, o)?),
            0x0225 => sh.default_row_h = Some(u16at(buf, o + 2)?),
            0x01B8 => hlink(buf, o, nxt, sh),
            0x001C => {
                let (r, c, _fl, oid) = (u16at(buf, o)?, u16at(buf, o + 2)?, u16at(buf, o + 4)?, u16at(buf, o + 6)?);
                sh.notes.push((r, c, oid));
            }
            0x01B6 => {
                let mut cch = u16at(buf, o + 10)? as i64;
                let mut p2 = nxt;
                let mut chars = String::new();
                while cch > 0 && p2 + 4 <= n && u16at(buf, p2)? == 0x003C {
                    let l2 = u16at(buf, p2 + 2)? as usize;
                    let fl2 = u8at(buf, p2 + 4)?;
                    let a = (p2 + 5).min(n);
                    let b = (p2 + 4 + l2).min(n).max(a);
                    let seg = &buf[a..b];
                    let w = if fl2 & 1 != 0 { 2 } else { 1 };
                    let k = (cch as usize).min(seg.len() / w);
                    if fl2 & 1 != 0 {
                        chars.push_str(&dec_u16le(&seg[..k * 2]));
                    } else {
                        chars.push_str(&dec_latin1(&seg[..k]));
                    }
                    cch -= k as i64;
                    p2 += 4 + l2;
                }
                if let Some(co) = cur_obj {
                    sh.txo.insert(co, chars);
                }
                cur_obj = None;
            }
            0x00EC => {
                let mut parts: Vec<u8> = buf[o..nxt].to_vec();
                let mut p2 = nxt;
                while p2 + 4 <= n && u16at(buf, p2)? == 0x003C {
                    let l2 = u16at(buf, p2 + 2)? as usize;
                    let a = (p2 + 4).min(n);
                    let b = (p2 + 4 + l2).min(n);
                    parts.extend_from_slice(&buf[a..b]);
                    p2 += 4 + l2;
                }
                sh.dr.push(DrEv::E(parts));
            }
            0x005D => {
                if u16at(buf, o)? == 0x15 {
                    let ot = u16at(buf, o + 4)?;
                    let oid = u16at(buf, o + 6)?;
                    cur_obj = Some(oid);
                    sh.dr.push(DrEv::O(ot, oid));
                    if ot != 0x19 && ot != 0x14 {
                        sh.has_drawing = true;
                        sh.dr_other.insert(ot);
                    }
                    sh.n_obj += 1;
                }
            }
            0x0809 => {
                sh.has_drawing = true;
                depth += 1;
            }
            0x000A => {
                depth -= 1;
                if depth == 0 {
                    closed = true;
                    break;
                }
            }
            _ => {}
        }
        pos = nxt;
    }
    if !closed {
        bail!("sheet without EOF");
    }
    Ok(())
}

fn hlink(buf: &[u8], o: usize, end: usize, sh: &mut Sh) {
    let r = (|| -> R<Option<((u16, u16, u16, u16), String)>> {
        let (r0, r1, c0, c1) = (u16at(buf, o)?, u16at(buf, o + 2)?, u16at(buf, o + 4)?, u16at(buf, o + 6)?);
        let mut p = o + 8 + 16;
        if p + 8 > end {
            return Ok(None);
        }
        let flags = u32at(buf, p + 4)?;
        p += 8;
        if flags & 0x10 != 0 {
            let cch = u32at(buf, p)? as usize;
            p += 4 + 2 * cch;
        }
        if flags & 0x80 != 0 {
            let cch = u32at(buf, p)? as usize;
            p += 4 + 2 * cch;
        }
        let mut url: Option<String> = None;
        if flags & 0x01 != 0 && flags & 0x100 == 0 {
            let guid = slice(buf, p, 16)?;
            p += 16;
            if guid == [0xe0, 0xc9, 0xea, 0x79, 0xf9, 0xba, 0xce, 0x11, 0x8c, 0x82, 0x00, 0xaa, 0x00, 0x4b, 0xa9, 0x0b] {
                let ln = u32at(buf, p)? as usize;
                p += 4;
                let a = p.min(buf.len());
                let b = (p + ln).min(buf.len());
                let s = dec_u16le(&buf[a..b]);
                url = Some(s.split('\x00').next().unwrap_or("").to_string());
            }
        }
        Ok(url.filter(|u| !u.is_empty()).map(|u| ((r0, r1, c0, c1), u)))
    })();
    if let Ok(Some((k, u))) = r {
        match sh.links.iter_mut().find(|e| e.0 == k) {
            Some(e) => e.1 = u,
            None => sh.links.push((k, u)),
        }
    }
}

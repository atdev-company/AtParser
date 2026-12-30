// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use super::codecs;
use super::dm::*;
use crate::bail;
use crate::util::Bail;

fn u16le(b: &[u8], o: usize) -> Option<u16> {
    b.get(o..o + 2).map(|x| u16::from_le_bytes([x[0], x[1]]))
}
fn u32le(b: &[u8], o: usize) -> Option<u32> {
    b.get(o..o + 4).map(|x| u32::from_le_bytes([x[0], x[1], x[2], x[3]]))
}
fn u64le(b: &[u8], o: usize) -> Option<u64> {
    b.get(o..o + 8).map(|x| u64::from_le_bytes(x.try_into().unwrap()))
}
const FREE: u32 = 0xFFFF_FFFF;
const EOC: u32 = 0xFFFF_FFFE;
const NOSTREAM: u32 = 0xFFFF_FFFF;
#[derive(Clone)]
pub struct Dir {
    pub name: String,
    pub typ: u8,
    pub left: u32,
    pub right: u32,
    pub child: u32,
    pub start: u32,
    pub size: u64,
}
pub struct Cfb {
    data: Vec<u8>,
    ssz: usize,
    fat: Vec<u32>,
    minifat: Vec<u32>,
    pub dirs: Vec<Dir>,
    ministream: Vec<u8>,
    cutoff: u32,
    kcache: std::cell::RefCell<Vec<Option<std::rc::Rc<Vec<usize>>>>>,
}
impl Cfb {
    pub fn take_data(self) -> Vec<u8> { self.data }
    pub fn open(data: Vec<u8>) -> R<Cfb> {
        if data.len() < 512 || data[..8] != [0xD0, 0xCF, 0x11, 0xE0, 0xA1, 0xB1, 0x1A, 0xE1] {
            bail!("ole-sig");
        }
        let major = u16le(&data, 26).unwrap();
        let shift = u16le(&data, 30).unwrap();
        let mshift = u16le(&data, 32).unwrap();
        if !((major == 3 && shift == 9) || (major == 4 && shift == 12)) || mshift != 6 {
            bail!("ole-version");
        }
        if u16le(&data, 28).unwrap() != 0xFFFE {
            bail!("ole-byteorder");
        }
        let ssz = 1usize << shift;
        if major == 4 && data.len() < 4096 {
            bail!("ole-short");
        }
        let nfat = u32le(&data, 44).unwrap() as usize;
        let first_dir = u32le(&data, 48).unwrap();
        let cutoff = u32le(&data, 56).unwrap();
        let first_mini = u32le(&data, 60).unwrap();
        let nmini = u32le(&data, 64).unwrap() as usize;
        let first_difat = u32le(&data, 68).unwrap();
        let ndifat = u32le(&data, 72).unwrap() as usize;
        if cutoff != 4096 {
            bail!("ole-cutoff");
        }
        let nsec = (data.len() - ssz.min(data.len())) / ssz;
        let sec = |s: u32| -> R<&[u8]> {
            let s = s as usize;
            if s >= nsec {
                bail!("ole-sector-range");
            }
            Ok(&data[(s + 1) * ssz..(s + 2) * ssz])
        };
        let mut fat_secs: Vec<u32> = vec![];
        for i in 0..109 {
            let v = u32le(&data, 76 + 4 * i).unwrap();
            if v != FREE {
                fat_secs.push(v);
            }
        }
        let mut dif = first_difat;
        let mut seen = 0;
        while dif != EOC && dif != FREE && seen < ndifat {
            let s = sec(dif)?;
            let per = ssz / 4 - 1;
            for i in 0..per {
                let v = u32le(s, 4 * i).unwrap();
                if v != FREE {
                    fat_secs.push(v);
                }
            }
            dif = u32le(s, 4 * per).unwrap();
            seen += 1;
        }
        if fat_secs.len() != nfat {
            bail!("ole-fat-count");
        }
        let mut fat = Vec::with_capacity(fat_secs.len().min(nsec) * (ssz / 4));
        for s in &fat_secs {
            let b = sec(*s)?;
            fat.extend(b.chunks_exact(4).map(|v| u32::from_le_bytes(v.try_into().unwrap())));
        }
        let chain = |start: u32, fat: &Vec<u32>| -> R<Vec<u32>> {
            let mut out = vec![];
            let mut s = start;
            while s != EOC {
                if s >= fat.len() as u32 || out.len() > fat.len() || s as usize >= nsec {
                    bail!("ole-chain");
                }
                out.push(s);
                s = fat[s as usize];
                if s == FREE {
                    bail!("ole-chain-free");
                }
            }
            Ok(out)
        };
        let read_chain = |start: u32, fat: &Vec<u32>| -> R<Vec<u8>> {
            let c = chain(start, fat)?;
            let mut v = Vec::with_capacity(c.len() * ssz);
            for s in c {
                v.extend_from_slice(sec(s)?);
            }
            Ok(v)
        };
        let dirdata = read_chain(first_dir, &fat)?;
        let mut dirs = Vec::with_capacity(dirdata.len() / 128);
        for e in dirdata.chunks(128) {
            if e.len() < 128 {
                bail!("ole-dir-short");
            }
            let nl = u16le(e, 64).unwrap() as usize;
            let typ = e[66];
            if typ == 0 {
                dirs.push(Dir { name: String::new(), typ: 0, left: NOSTREAM, right: NOSTREAM, child: NOSTREAM, start: 0, size: 0 });
                continue;
            }
            if nl < 2 || nl > 64 || nl % 2 != 0 {
                bail!("ole-dir-name");
            }
            let raw = &e[..nl - 2];
            let mut units = [0u16; 31];
            for (unit, c) in units.iter_mut().zip(raw.chunks_exact(2)) {
                *unit = u16::from_le_bytes([c[0], c[1]]);
            }
            let name = match String::from_utf16(&units[..raw.len() / 2]) {
                Ok(s) => s,
                Err(_) => bail!("ole-dir-name-utf16"),
            };
            let (sizel, sizeh) = (u32le(e, 120).unwrap() as u64, u32le(e, 124).unwrap() as u64);
            let size = if ssz == 512 {
                sizel
            } else {
                sizel + (sizeh << 32)
            };
            if !(1..=5).contains(&typ) {
                bail!("ole-dir-type");
            }
            dirs.push(Dir { name, typ, left: u32le(e, 68).unwrap(), right: u32le(e, 72).unwrap(), child: u32le(e, 76).unwrap(), start: u32le(e, 116).unwrap(), size });
        }
        if dirs.is_empty() || dirs[0].typ != 5 {
            bail!("ole-root");
        }
        let mut minifat: Vec<u32> = vec![];
        if nmini > 0 && first_mini != EOC {
            let md = read_chain(first_mini, &fat)?;
            minifat.extend(md.chunks_exact(4).map(|v| u32::from_le_bytes(v.try_into().unwrap())));
        }
        let mut ministream = vec![];
        let root = dirs[0].clone();
        if root.start != EOC && root.size > 0 {
            ministream = read_chain(root.start, &fat)?;
            if (ministream.len() as u64) < root.size {
                bail!("ole-ministream-short");
            }
            ministream.truncate(root.size as usize);
        }
        let nd = dirs.len();
        Ok(Cfb { data, ssz, fat, minifat, dirs, ministream, cutoff, kcache: std::cell::RefCell::new(vec![None; nd]) })
    }
    fn secd(&self, s: u32) -> R<&[u8]> {
        let s = s as usize;
        let o = (s + 1) * self.ssz;
        if o + self.ssz > self.data.len() {
            bail!("ole-sector-range");
        }
        Ok(&self.data[o..o + self.ssz])
    }
    fn kids(&self, idx: usize) -> R<std::rc::Rc<Vec<usize>>> {
        if let Some(Some(k)) = self.kcache.borrow().get(idx) {
            return Ok(k.clone());
        }
        let k = std::rc::Rc::new(self.kids_raw(idx)?);
        self.kcache.borrow_mut()[idx] = Some(k.clone());
        Ok(k)
    }
    fn kids_raw(&self, idx: usize) -> R<Vec<usize>> {
        let mut out = vec![];
        let mut stack = 0usize;
        fn walk(c: &Cfb, sid: u32, out: &mut Vec<usize>, depth: usize) -> R<()> {
            if sid == NOSTREAM {
                return Ok(());
            }
            if depth > 2000 || sid as usize >= c.dirs.len() || out.len() > c.dirs.len() {
                bail!("ole-tree");
            }
            let d = &c.dirs[sid as usize];
            walk(c, d.left, out, depth + 1)?;
            out.push(sid as usize);
            walk(c, d.right, out, depth + 1)?;
            Ok(())
        }
        let _ = &mut stack;
        walk(self, self.dirs[idx].child, &mut out, 0)?;
        let mut names: Vec<String> = out.iter().map(|&i| self.dirs[i].name.to_lowercase()).collect();
        names.sort();
        if names.windows(2).any(|w| w[0] == w[1]) {
            bail!("ole-dup-name");
        }
        Ok(out)
    }
    pub fn detect_format(&self) -> R<Option<&'static str>> {
        fn scan(c: &Cfb, parent: usize, depth: usize, prefix_msg: bool, found: &mut u8) -> R<()> {
            if depth > 64 { bail!("ole-depth"); }
            for &i in c.kids(parent)?.iter() {
                let d = &c.dirs[i];
                let msg = prefix_msg || (depth == 0 && d.name.starts_with("__substg1.0_"));
                match d.typ {
                    1 => scan(c, i, depth + 1, msg, found)?,
                    2 if msg => *found |= 16,
                    2 if depth == 0 => *found |= match d.name.as_str() {
                        "FileHeader" => 1, "WordDocument" => 2, "PowerPoint Document" => 4,
                        "Workbook" | "Book" => 8, _ => 0,
                    },
                    2 => (),
                    _ => bail!("ole-entry-type"),
                }
            }
            Ok(())
        }
        let mut found = 0;
        scan(self, 0, 0, false, &mut found)?;
        Ok(["hwp", "doc", "ppt", "xls", "msg"].get(found.trailing_zeros() as usize).copied())
    }
    pub fn listdir(&self, streams: bool, storages: bool) -> R<Vec<Vec<String>>> {
        let mut files = vec![];
        fn rec(c: &Cfb, node: usize, prefix: &mut Vec<String>, files: &mut Vec<Vec<String>>, streams: bool, storages: bool, depth: usize) -> R<()> {
            if depth > 64 {
                bail!("ole-depth");
            }
            for &k in c.kids(node)?.iter() {
                let d = &c.dirs[k];
                match d.typ {
                    1 => {
                        if storages {
                            let mut p = prefix.clone();
                            p.push(d.name.clone());
                            files.push(p);
                        }
                        prefix.push(d.name.clone());
                        rec(c, k, prefix, files, streams, storages, depth + 1)?;
                        prefix.pop();
                    }
                    2 => {
                        if streams {
                            let mut p = prefix.clone();
                            p.push(d.name.clone());
                            files.push(p);
                        }
                    }
                    _ => bail!("ole-entry-type"),
                }
            }
            Ok(())
        }
        rec(self, 0, &mut vec![], &mut files, streams, storages, 0)?;
        Ok(files)
    }
    fn find(&self, path: &[String]) -> R<Option<usize>> {
        let mut node = 0usize;
        for (i, n) in path.iter().enumerate() {
            let mut hit = None;
            for &k in self.kids(node)?.iter() {
                if (self.dirs[k].name.is_ascii() && n.is_ascii() && self.dirs[k].name.eq_ignore_ascii_case(n)) || ((!self.dirs[k].name.is_ascii() || !n.is_ascii()) && self.dirs[k].name.to_lowercase() == n.to_lowercase()) {
                    hit = Some(k);
                    break;
                }
            }
            match hit {
                Some(k) => {
                    if i + 1 < path.len() && self.dirs[k].typ != 1 {
                        return Ok(None);
                    }
                    node = k;
                }
                None => return Ok(None),
            }
        }
        Ok(Some(node))
    }
    pub fn exists(&self, path: &[String]) -> R<bool> {
        Ok(self.find(path)?.is_some())
    }
    pub fn open_stream(&self, path: &[String]) -> R<Vec<u8>> {
        let k = match self.find(path)? {
            Some(k) if self.dirs[k].typ == 2 => k,
            _ => bail!("ole-no-stream"),
        };
        let d = &self.dirs[k];
        let size = d.size as usize;
        if d.size < self.cutoff as u64 {
            let mut out = vec![];
            let mut s = d.start;
            let mut n = 0;
            while s != EOC {
                if size == 0 {
                    break;
                }
                if s as usize >= self.minifat.len() || n > self.minifat.len() {
                    bail!("ole-mini-chain");
                }
                let o = s as usize * 64;
                if o + 64 > self.ministream.len() {
                    bail!("ole-mini-range");
                }
                out.extend_from_slice(&self.ministream[o..o + 64]);
                s = self.minifat[s as usize];
                n += 1;
                if out.len() >= size {
                    break;
                }
            }
            if out.len() < size {
                bail!("ole-stream-short");
            }
            out.truncate(size);
            return Ok(out);
        }
        let mut out = Vec::with_capacity(size);
        let mut s = d.start;
        let mut n = 0;
        while s != EOC {
            if s as usize >= self.fat.len() || n > self.fat.len() {
                bail!("ole-chain");
            }
            out.extend_from_slice(self.secd(s)?);
            s = self.fat[s as usize];
            n += 1;
            if s == FREE {
                bail!("ole-chain-free");
            }
        }
        if out.len() < size {
            bail!("ole-stream-short");
        }
        out.truncate(size);
        Ok(out)
    }
}

#[derive(Clone, Debug)]
pub enum PVal {
    None,
    Int(i64),
    Bool(bool),
    Float(f64),
    Str(String),
    Bytes(Vec<u8>),
    List(Vec<PVal>),
    Filetime(u64),
}
const FMTID_SUMMARY: &str = "f29f85e0-4ff9-1068-ab91-08002b27b3d9";
const FMTID_DOCSUM: &str = "d5cdd502-2e9c-101b-9397-08002b2cf9ae";
const FMTID_USER: &str = "d5cdd505-2e9c-101b-9397-08002b2cf9ae";
const FMTID_HWP: &str = "9fa2b660-1061-11d4-b4c6-006097c09d8c";
#[derive(Clone, Copy, PartialEq)]
enum Pcp {
    Cp1252,
    Cp949,
    Utf8,
    Utf16le,
    Utf16be,
    Other,
}
fn cp_name(cp: u32) -> Pcp {
    match cp & 0xFFFF {
        1252 => Pcp::Cp1252,
        949 | 51949 => Pcp::Cp949,
        65001 => Pcp::Utf8,
        1200 => Pcp::Utf16le,
        1201 => Pcp::Utf16be,
        _ => Pcp::Other,
    }
}
fn nul_cut(s: &str) -> &str {
    s.split('\0').next().unwrap_or("")
}
fn dec(b: &[u8], cp: Pcp) -> R<String> {
    if matches!(cp, Pcp::Utf16le | Pcp::Utf16be) {
        bail!("ole-dec-utf16");
    }
    let b = b.split(|c| *c == 0).next().unwrap_or(b);
    if b.is_ascii() {
        return Ok(String::from_utf8_lossy(b).into_owned());
    }
    let strict = match cp {
        Pcp::Cp1252 => codecs::cp1252(b),
        Pcp::Cp949 => codecs::cp949(b),
        Pcp::Utf8 => std::str::from_utf8(b).ok().map(|s| s.to_string()),
        _ => bail!("ole-codepage"),
    };
    if let Some(s) = strict {
        return Ok(nul_cut(&s).to_string());
    }
    if let Ok(s) = std::str::from_utf8(b) {
        return Ok(nul_cut(s).to_string());
    }
    bail!("ole-dec-replace")
}
fn guid(b: &[u8]) -> String {
    let a = u32::from_le_bytes([b[0], b[1], b[2], b[3]]);
    let b2 = u16::from_le_bytes([b[4], b[5]]);
    let c = u16::from_le_bytes([b[6], b[7]]);
    let hx = |x: &[u8]| x.iter().map(|v| format!("{:02x}", v)).collect::<String>();
    format!("{:08x}-{:04x}-{:04x}-{}-{}", a, b2, c, hx(&b[8..10]), hx(&b[10..16]))
}
fn pad4(n: usize) -> usize {
    (n + 3) & !3
}
type PR<T> = Result<T, ()>;
fn rd<'a>(buf: &'a [u8], o: usize, n: usize) -> PR<&'a [u8]> {
    buf.get(o..o + n).ok_or(())
}
fn ps_scalar(buf: &[u8], p: usize, end: usize, cp: Pcp, vt: u16) -> PR<Result<(PVal, usize), Bail>> {
    let g = |n: usize| rd(buf, p, n);
    Ok(Ok(match vt {
        0x02 => (PVal::Int(i16::from_le_bytes(g(2)?.try_into().unwrap()) as i64), p + 4),
        0x12 => (PVal::Int(u16::from_le_bytes(g(2)?.try_into().unwrap()) as i64), p + 4),
        0x0B => (PVal::Bool(i16::from_le_bytes(g(2)?.try_into().unwrap()) != 0), p + 4),
        0x03 | 0x16 => (PVal::Int(i32::from_le_bytes(g(4)?.try_into().unwrap()) as i64), p + 4),
        0x13 | 0x17 => (PVal::Int(u32::from_le_bytes(g(4)?.try_into().unwrap()) as i64), p + 4),
        0x04 => (PVal::Float(f32::from_le_bytes(g(4)?.try_into().unwrap()) as f64), p + 4),
        0x05 => (PVal::Float(f64::from_le_bytes(g(8)?.try_into().unwrap())), p + 8),
        0x14 => (PVal::Int(i64::from_le_bytes(g(8)?.try_into().unwrap())), p + 8),
        0x15 => {
            let v = u64::from_le_bytes(g(8)?.try_into().unwrap());
            if v > i64::MAX as u64 {
                return Ok(Err(Bail("ole-u64".into())));
            }
            (PVal::Int(v as i64), p + 8)
        }
        0x06 | 0x07 => return Ok(Err(Bail("ole-vt-cy-date".into()))),
        0x40 => (PVal::Filetime(u64::from_le_bytes(g(8)?.try_into().unwrap())), p + 8),
        0x1E => {
            let n = u32::from_le_bytes(g(4)?.try_into().unwrap()) as usize;
            let raw = buf.get(p + 4..(p + 4 + n).min(end).max(p + 4)).unwrap_or(&[]);
            let s = if cp == Pcp::Utf16le {
                let t = codecs::utf16(raw, true);
                nul_cut(&t).to_string()
            } else {
                match dec(raw, cp) {
                    Ok(s) => s,
                    Err(e) => return Ok(Err(e)),
                }
            };
            (PVal::Str(s), p + 4 + pad4(n))
        }
        0x1F => {
            let n = u32::from_le_bytes(g(4)?.try_into().unwrap()) as usize;
            let raw = buf.get(p + 4..(p + 4 + 2 * n).min(end).max(p + 4)).unwrap_or(&[]);
            let t = codecs::utf16(raw, true);
            (PVal::Str(nul_cut(&t).to_string()), p + 4 + pad4(2 * n))
        }
        0x41 => {
            let n = u32::from_le_bytes(g(4)?.try_into().unwrap()) as usize;
            let raw = buf.get(p + 4..(p + 4 + n).min(end).max(p + 4)).unwrap_or(&[]);
            (PVal::Bytes(raw.to_vec()), p + 4 + pad4(n))
        }
        _ => return Err(()),
    }))
}
fn ps_value(buf: &[u8], off: usize, end: usize, cp: Pcp) -> PR<Result<PVal, Bail>> {
    let vt = u16::from_le_bytes(rd(buf, off, 2)?.try_into().unwrap());
    let p = off + 4;
    if vt & 0x1000 != 0 {
        let base = vt & 0x0FFF;
        let n = u32::from_le_bytes(rd(buf, p, 4)?.try_into().unwrap()) as usize;
        let mut q = p + 4;
        let mut out = vec![];
        for _ in 0..n.min(4096) {
            if q + 4 > end {
                break;
            }
            let r = if base == 0x0C {
                let ivt = u16::from_le_bytes(rd(buf, q, 2)?.try_into().unwrap());
                ps_scalar(buf, q + 4, end, cp, ivt)
            } else {
                ps_scalar(buf, q, end, cp, base)
            };
            match r {
                Ok(Ok((v, nq))) => {
                    out.push(v);
                    q = nq;
                }
                Ok(Err(e)) => return Ok(Err(e)),
                Err(()) => break,
            }
        }
        return Ok(Ok(PVal::List(out)));
    }
    match ps_scalar(buf, p, end, cp, vt) {
        Ok(Ok((v, _))) => Ok(Ok(v)),
        Ok(Err(e)) => Ok(Err(e)),
        Err(()) => Ok(Ok(PVal::None)),
    }
}
struct Sec {
    fmtid: String,
    vals: Vec<(u32, PVal)>,
    dict: Vec<(u32, String)>,
}
fn parse_ps(buf: &[u8]) -> R<Vec<Sec>> {
    if buf.len() < 48 || buf[..2] != [0xFE, 0xFF] {
        return Ok(vec![]);
    }
    let nsec = u32le(buf, 24).unwrap() as usize;
    let mut secs = vec![];
    for i in 0..nsec.min(8) {
        if 44 + 20 * i + 4 > buf.len() || 28 + 20 * i + 16 > buf.len() {
            bail!("ole-ps-struct");
        }
        let fmtid = guid(&buf[28 + 20 * i..44 + 20 * i]);
        let so = u32le(buf, 44 + 20 * i).unwrap() as usize;
        if so + 8 > buf.len() {
            continue;
        }
        let size = u32le(buf, so).unwrap() as usize;
        let nprop = u32le(buf, so + 4).unwrap() as usize;
        let send = if size != 0 { (so + size).min(buf.len()) } else { buf.len() };
        let mut ents: Vec<(u32, usize)> = vec![];
        for j in 0..nprop.min(4096) {
            let q = so + 8 + 8 * j;
            if q + 8 > buf.len() {
                break;
            }
            let pid = u32le(buf, q).unwrap();
            let poff = u32le(buf, q + 4).unwrap() as usize;
            ents.push((pid, so + poff));
        }
        let mut bounds: Vec<usize> = ents.iter().map(|e| e.1).collect();
        bounds.push(send);
        bounds.sort();
        bounds.dedup();
        let mut cp: Option<Pcp> = None;
        for (pid, o) in &ents {
            if *pid == 1 && o + 6 <= buf.len() {
                cp = Some(cp_name(u16le(buf, o + 4).unwrap() as u32));
            }
        }
        let cp = cp.unwrap_or(Pcp::Cp1252);
        let mut vals: Vec<(u32, PVal)> = vec![];
        let mut dict: Vec<(u32, String)> = vec![];
        for (pid, o) in &ents {
            let nxt = bounds.iter().copied().find(|b| b > o).unwrap_or(send);
            if *pid == 1 {
                continue;
            }
            if *pid == 0 {
                match ps_dictionary(buf, *o, nxt, cp) {
                    Ok(Ok(d)) => dict = d,
                    Ok(Err(e)) => return Err(e),
                    Err(()) => {}
                }
                continue;
            }
            if *pid & 0x8000_0000 != 0 && (*pid == 0x8000_0000 || *pid == 0x8000_0003) {
                continue;
            }
            match ps_value(buf, *o, nxt, cp) {
                Ok(Ok(v)) => match vals.iter_mut().find(|x| x.0 == *pid) {
                    Some(x) => x.1 = v,
                    None => vals.push((*pid, v)),
                },
                Ok(Err(e)) => return Err(e),
                Err(()) => {}
            }
        }
        secs.push(Sec { fmtid, vals, dict });
    }
    Ok(secs)
}
fn ps_dictionary(buf: &[u8], off: usize, end: usize, cp: Pcp) -> PR<Result<Vec<(u32, String)>, Bail>> {
    let n = u32::from_le_bytes(rd(buf, off, 4)?.try_into().unwrap()) as usize;
    let mut q = off + 4;
    let mut out: Vec<(u32, String)> = vec![];
    for _ in 0..n.min(4096) {
        if q + 8 > end {
            break;
        }
        let pid = u32::from_le_bytes(rd(buf, q, 4)?.try_into().unwrap());
        let k = u32::from_le_bytes(rd(buf, q + 4, 4)?.try_into().unwrap()) as usize;
        q += 8;
        let name;
        if cp == Pcp::Utf16le {
            let raw = buf.get(q..(q + 2 * k).min(buf.len())).unwrap_or(&[]);
            let t = codecs::utf16(raw, true);
            name = nul_cut(&t).to_string();
            q += 2 * k;
            q += (4 - (q - off) % 4) % 4;
        } else {
            let raw = buf.get(q..(q + k).min(buf.len())).unwrap_or(&[]);
            name = match dec(raw, cp) {
                Ok(s) => s,
                Err(e) => return Ok(Err(e)),
            };
            q += k;
        }
        match out.iter_mut().find(|x| x.0 == pid) {
            Some(x) => x.1 = name,
            None => out.push((pid, name)),
        }
    }
    Ok(Ok(out))
}
pub fn filetime_pub(v: u64) -> Option<Dt> {
    filetime(v).map(|x| x.0)
}
fn filetime(v: u64) -> Option<(Dt, u32)> {
    if v == 0 || v < 100_000_000_000_000 {
        return None;
    }
    let us = (v / 10) as i128;
    let secs = (us / 1_000_000) as i64;
    let micro = (us % 1_000_000) as u32;
    let days = secs / 86400;
    let sod = secs % 86400;
    let z = days + 584_694 + 306_0 * 0;
    let _ = z;
    let (y, m, d) = civil_from_1601(days)?;
    if y > 9999 {
        return None;
    }
    Some((Dt { y, mo: m, d, h: sod / 3600, mi: (sod % 3600) / 60, s: sod % 60, tz: Some(0) }, micro))
}
fn civil_from_1601(days: i64) -> Option<(i64, i64, i64)> {
    let z = days - 134_774 + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    Some((if m <= 2 { y + 1 } else { y }, m, d))
}
fn iso_aware(d: &Dt, micro: u32) -> String {
    let mut s = format!("{:04}-{:02}-{:02}T{:02}:{:02}:{:02}", d.y, d.mo, d.d, d.h, d.mi, d.s);
    if micro != 0 {
        s += &format!(".{:06}", micro);
    }
    s + "+00:00"
}
fn str_of(v: &PVal) -> R<String> {
    match v {
        PVal::Str(s) => Ok(s.clone()),
        PVal::Int(i) => Ok(i.to_string()),
        _ => bail!("ole-put-type"),
    }
}
const SUMMARY_IDS: [(u32, &str); 12] = [
    (2, "title"),
    (3, "subject"),
    (4, "authors"),
    (5, "keywords"),
    (6, "description"),
    (7, "template"),
    (8, "last_modified_by"),
    (9, "revision"),
    (11, "printed"),
    (12, "created"),
    (13, "modified"),
    (18, "application"),
];
const SUMMARY_STAT: [(u32, &str); 4] = [(10, "edit_minutes"), (14, "pages"), (15, "words"), (16, "characters")];
const DOCSUM_IDS: [(u32, &str); 5] = [(2, "category"), (14, "manager"), (15, "company"), (27, "content_status"), (28, "language")];
const DOCSUM_STAT: [(u32, &str); 8] = [(4, "bytes"), (5, "lines"), (6, "paragraphs"), (7, "slides"), (8, "notes"), (9, "hidden_slides"), (10, "media_clips"), (17, "characters_with_spaces")];
const OLE_APP_CARRIERS: [&str; 9] = ["AppVersion", "PresentationFormat", "DocSecurity", "ScaleCrop", "LinksUpToDate", "SharedDoc", "HyperlinksChanged", "TotalTime", "Template"];
fn lcid(v: i64) -> Option<&'static str> {
    Some(match v & 0xFFFF {
        0x0412 => "ko-KR",
        0x0409 => "en-US",
        0x0809 => "en-GB",
        0x0411 => "ja-JP",
        0x0804 => "zh-CN",
        0x0404 => "zh-TW",
        0x0407 => "de-DE",
        0x040C => "fr-FR",
        0x0C0A => "es-ES",
        0x0410 => "it-IT",
        0x0419 => "ru-RU",
        0x0416 => "pt-BR",
        _ => return None,
    })
}
fn pv_raw(v: &PVal) -> R<MV> {
    Ok(match v {
        PVal::None => MV::N,
        PVal::Int(i) => MV::I(*i),
        PVal::Bool(b) => MV::B(*b),
        PVal::Float(f) => {
            if !f.is_finite() {
                bail!("ole-nonfinite");
            }
            MV::F(*f)
        }
        PVal::Str(s) => MV::S(s.clone()),
        PVal::Bytes(b) => MV::S(format!("<{} bytes>", b.len())),
        PVal::Filetime(_) | PVal::List(_) => bail!("ole-raw-type"),
    })
}
fn ole_stream(m: &mut Dm, buf: &[u8], std: &str, headingpairs: &mut Option<Vec<PVal>>, docparts: &mut Option<Vec<PVal>>) -> R<()> {
    let secs = parse_ps(buf)?;
    if secs.is_empty() {
        return Ok(());
    }
    m.std(std);
    for s in secs {
        let mut vals = s.vals.clone();
        vals.sort_by_key(|x| x.0);
        if s.fmtid == FMTID_SUMMARY || s.fmtid == FMTID_HWP {
            for (pid, v0) in &vals {
                let ft = if let PVal::Filetime(n) = v0 { Some(filetime(*n)) } else { None };
                match &ft {
                    Some(Some((d, micro))) => m.raw(std, &format!("pid{}", pid), MV::S(iso_aware(d, *micro))),
                    Some(None) => {}
                    None => m.raw(std, &format!("pid{}", pid), pv_raw(v0)?),
                }
                if let Some((_, f)) = SUMMARY_IDS.iter().find(|(p, _)| p == pid) {
                    let mut f = *f;
                    if f == "revision" && s.fmtid == FMTID_HWP {
                        f = "application";
                    }
                    match (&ft, v0) {
                        (Some(Some((d, _))), _) => {
                            if matches!(f, "created" | "modified" | "printed") {
                                m.put_dt(f, d);
                            } else {
                                bail!("ole-dt-in-str-field");
                            }
                        }
                        (Some(None), _) => {}
                        (None, PVal::None) => {}
                        (None, v) => {
                            let t = str_of(v)?;
                            match f {
                                "authors" => m.put_split("authors", Some(&t)),
                                "keywords" => m.put_split("keywords", Some(&t)),
                                "created" | "modified" | "printed" => m.put_date(f, Some(&t))?,
                                _ => m.put_str(f, Some(&t)),
                            }
                        }
                    }
                } else if *pid == 10 && matches!(v0, PVal::Int(_)) {
                    if let PVal::Int(i) = v0 {
                        m.stat("edit_minutes", i.div_euclid(600_000_000));
                    }
                } else if let Some((_, k)) = SUMMARY_STAT.iter().find(|(p, _)| p == pid) {
                    match (&ft, v0) {
                        (Some(_), _) => {}
                        (None, PVal::Int(i)) => m.stat(k, *i),
                        (None, PVal::None) => {}
                        (None, PVal::Str(t)) => m.stat_str(k, t)?,
                        _ => bail!("ole-stat-type"),
                    }
                }
            }
        } else if s.fmtid == FMTID_DOCSUM {
            for (pid, v0) in &vals {
                if matches!(v0, PVal::Filetime(_)) {
                    bail!("ole-docsum-filetime");
                }
                let rawv = match v0 {
                    PVal::List(l) => {
                        let mut parts = vec![];
                        for x in l {
                            parts.push(str_of(x)?);
                        }
                        MV::S(parts.join("; "))
                    }
                    x => pv_raw(x)?,
                };
                m.raw(std, &format!("pid{}", pid), rawv);
                if let Some((_, f)) = DOCSUM_IDS.iter().find(|(p, _)| p == pid) {
                    let mut v = v0.clone();
                    if *pid == 28 {
                        if let PVal::Int(i) = v0 {
                            v = match lcid(*i) {
                                Some(s) => PVal::Str(s.to_string()),
                                None => PVal::None,
                            };
                        }
                    }
                    match &v {
                        PVal::None => {}
                        PVal::List(_) => bail!("ole-list-in-str"),
                        x => {
                            let t = str_of(x)?;
                            m.put_str(f, Some(&t));
                        }
                    }
                } else if let Some((_, k)) = DOCSUM_STAT.iter().find(|(p, _)| p == pid) {
                    match v0 {
                        PVal::Int(i) => m.stat(k, *i),
                        PVal::None => {}
                        PVal::Str(t) => m.stat_str(k, t)?,
                        _ => bail!("ole-stat-type"),
                    }
                } else if *pid == 12 {
                    if let PVal::List(l) = v0 {
                        if headingpairs.is_none() {
                            *headingpairs = Some(l.clone());
                        }
                    }
                } else if *pid == 13 {
                    if let PVal::List(l) = v0 {
                        if docparts.is_none() {
                            *docparts = Some(l.clone());
                        }
                    }
                }
            }
        } else if s.fmtid == FMTID_USER {
            for (pid, v0) in &vals {
                let n = match s.dict.iter().find(|(p, _)| p == pid) {
                    Some((_, n)) => n.clone(),
                    None => continue,
                };
                if matches!(v0, PVal::Filetime(_)) {
                    bail!("ole-user-filetime");
                }
                if OLE_APP_CARRIERS.contains(&n.as_str()) || n.starts_with("_PID_") {
                    match v0 {
                        PVal::Bytes(_) => {}
                        x => m.raw(std, &format!("app:{}", n), pv_raw(x)?),
                    }
                    continue;
                }
                let mv = match v0 {
                    PVal::Str(t) => MV::os(clean(t)),
                    PVal::List(_) | PVal::Bytes(_) => bail!("ole-user-type"),
                    x => pv_raw(x)?,
                };
                m.raw(std, &format!("user:{}", n), mv.clone());
                m.custom(Some(&n), mv);
            }
        }
    }
    Ok(())
}
fn biff_sheets(ole: &Cfb, names: &[String]) -> R<Option<Vec<String>>> {
    let name = if names.iter().any(|n| n == "Workbook") { "Workbook" } else if names.iter().any(|n| n == "Book") { "Book" } else { return Ok(None) };
    let data = ole.open_stream(&[name.to_string()])?;
    let mut out = vec![];
    let mut p = 0;
    while p + 4 <= data.len() {
        let rt = u16le(&data, p).unwrap();
        let rl = u16le(&data, p + 2).unwrap() as usize;
        let body = &data[p + 4..(p + 4 + rl).min(data.len())];
        if rt == 0x0085 && body.len() >= 8 {
            let dt = body[5];
            let cch = body[6] as usize;
            let flags = body[7];
            let nm = if flags & 1 != 0 {
                codecs::utf16(&body[8.min(body.len())..(8 + 2 * cch).min(body.len())], true)
            } else {
                codecs::latin1(&body[8.min(body.len())..(8 + cch).min(body.len())])
            };
            if dt == 0 {
                out.push(nm);
            }
        } else if rt == 0x000A && !out.is_empty() {
            break;
        }
        p += 4 + rl;
    }
    Ok(Some(out))
}
fn ppt_slides(ole: &Cfb, names: &[String]) -> R<Option<i64>> {
    if !names.iter().any(|n| n == "PowerPoint Document") {
        return Ok(None);
    }
    let data = ole.open_stream(&["PowerPoint Document".to_string()])?;
    let mut last: Option<(usize, usize)> = None;
    let mut p = 0usize;
    while p + 8 <= data.len() {
        let vi = u16le(&data, p).unwrap();
        let rt = u16le(&data, p + 2).unwrap();
        let rl = u32le(&data, p + 4).unwrap() as usize;
        if rt == 0x03E8 && (vi & 0xF) == 0xF {
            last = Some((p + 8, (p + 8 + rl).min(data.len())));
        }
        p += 8 + rl;
    }
    let (mut q, end) = match last {
        Some(x) => x,
        None => return Ok(None),
    };
    while q + 8 <= end {
        let vi = u16le(&data, q).unwrap();
        let rt = u16le(&data, q + 2).unwrap();
        let rl = u32le(&data, q + 4).unwrap() as usize;
        if rt == 0x0FF0 && (vi >> 4) == 0 {
            let (mut r, e2, mut n) = (q + 8, (q + 8 + rl).min(end), 0i64);
            while r + 8 <= e2 {
                let rt2 = u16le(&data, r + 2).unwrap();
                let rl2 = u32le(&data, r + 4).unwrap() as usize;
                if rt2 == 0x03F3 {
                    n += 1;
                }
                r += 8 + rl2;
            }
            return Ok(Some(n));
        }
        q += 8 + rl;
    }
    Ok(Some(0))
}
pub fn ole2(path: &str, fmt: &str) -> R<Dm> {
    let data = crate::e2e::detect::metadata_bytes(path)?;
    let ole = Cfb::open(crate::e2e::detect::take_bytes(path, data))?;
    let lst = ole.listdir(true, false)?;
    let streams: Vec<(String, Vec<String>)> = lst.iter().map(|e| (e.join("/"), e.clone())).collect();
    let names: Vec<String> = streams.iter().map(|x| x.0.clone()).collect();
    let mut m = Dm::new();
    let (mut hp, mut parts): (Option<Vec<PVal>>, Option<Vec<PVal>>) = (None, None);
    for (name, std) in [("\u{5}HwpSummaryInformation", "ole2-hwpsummary"), ("\u{5}SummaryInformation", "ole2-summary"), ("\u{5}DocumentSummaryInformation", "ole2-docsummary")] {
        if let Some((_, path)) = streams.iter().find(|x| x.0 == name) {
            let buf = ole.open_stream(path)?;
            ole_stream(&mut m, &buf, std, &mut hp, &mut parts)?;
        }
    }
    if fmt == "xls" {
        let sn = biff_sheets(&ole, &names)?;
        match sn {
            Some(names) => {
                m.put_count("sheet_count", Some(names.len() as i64), true);
                m.sheet_names = Some(names);
            }
            None => {
                if hp.is_some() && parts.is_some() {
                    bail!("ole-xls-heading-pairs");
                }
            }
        }
    } else if fmt == "ppt" {
        match ppt_slides(&ole, &names)? {
            Some(n) => {
                m.raw("ole2-structure", "slide_persist_atoms", MV::I(n));
                m.put_count("slide_count", Some(n), true);
            }
            None => {
                if let Some((_, v)) = m.stated.iter().find(|(k, _)| k == "slides") {
                    let v = *v;
                    m.put_count("slide_count", Some(v), false);
                }
            }
        }
    } else if fmt == "doc" || fmt == "hwp" {
        if let Some((_, v)) = m.stated.iter().find(|(k, _)| k == "pages") {
            let v = *v;
            m.put_count("page_count", Some(v), false);
        }
    }
    Ok(m)
}

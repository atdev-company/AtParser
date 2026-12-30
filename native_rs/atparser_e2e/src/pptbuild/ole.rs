// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use super::model::*;
use super::num::*;
use super::shapes::*;
use super::text::*;
use crate::docbuild::{er, i32le, u16le, u32le, utf16_replace, Er, R};

const ENDOFCHAIN: u32 = 0xFFFF_FFFE;
const MAGIC: [u8; 8] = [0xd0, 0xcf, 0x11, 0xe0, 0xa1, 0xb1, 0x1a, 0xe1];

struct Ent {
    name: String,
    ty: u8,
    left: u32,
    right: u32,
    child: u32,
    clsid: [u8; 16],
    start: u32,
    size: u64,
}
#[derive(Clone)]
pub struct Node {
    pub ty: u8,
    pub name: String,
    pub start: u32,
    pub size: u64,
    pub kids: Vec<Node>,
}
pub struct Ole {
    d: Vec<u8>,
    ss: usize,
    fat: Vec<u32>,
    dir: Vec<u8>,
    root: Ent,
    pub kids: Vec<(u8, String, u32, u64)>,
    pub tree: Vec<Node>,
    minifat: Option<Vec<u32>>,
    ministream: Option<Vec<u8>>,
}
impl Ole {
    fn sector(&self, i: u32) -> R<&[u8]> {
        let o = (i as usize + 1) * self.ss;
        self.d.get(o..o + self.ss).ok_or(B!())
    }
    fn fat_stream(&self, start: u32, size: Option<u64>) -> R<Vec<u8>> {
        let mut out = Vec::new();
        let mut s = start;
        match size {
            None => {
                let mut n = 0;
                while s != ENDOFCHAIN {
                    if s as usize >= self.fat.len() || n >= self.fat.len() {
                        return Err(B!());
                    }
                    out.extend_from_slice(self.sector(s)?);
                    s = self.fat[s as usize];
                    n += 1;
                }
            }
            Some(sz) => {
                if sz == 0 {
                    return Ok(out);
                }
                let nb = ((sz + self.ss as u64 - 1) / self.ss as u64) as usize;
                if nb > self.fat.len() {
                    return Err(B!());
                }
                for _ in 0..nb {
                    if s as usize >= self.fat.len() {
                        return Err(B!());
                    }
                    out.extend_from_slice(self.sector(s)?);
                    s = self.fat[s as usize];
                }
                out.truncate(sz as usize);
            }
        }
        Ok(out)
    }
    fn mini_stream(&mut self, start: u32, size: u64) -> R<Vec<u8>> {
        if self.minifat.is_none() {
            let d = &self.d;
            let nmfat = u32le(d, 0x40)? as u64;
            let mfat0 = u32le(d, 0x3C)?;
            let stream_size = nmfat * self.ss as u64;
            let nbm = (self.root.size + 63) / 64;
            if nbm * 4 > stream_size {
                return Err(B!());
            }
            let s = self.fat_stream(mfat0, Some(stream_size))?;
            let mut mf: Vec<u32> = (0..s.len() / 4).map(|i| u32::from_le_bytes([s[4 * i], s[4 * i + 1], s[4 * i + 2], s[4 * i + 3]])).collect();
            mf.truncate(nbm as usize);
            let ms = self.fat_stream(self.root.start, Some(self.root.size))?;
            self.minifat = Some(mf);
            self.ministream = Some(ms);
        }
        let mf = self.minifat.as_ref().unwrap();
        let ms = self.ministream.as_ref().unwrap();
        if size == 0 {
            return Ok(vec![]);
        }
        let nb = ((size + 63) / 64) as usize;
        if nb > mf.len() {
            return Err(B!());
        }
        let mut out = Vec::new();
        let mut s = start;
        for _ in 0..nb {
            if s as usize >= mf.len() {
                return Err(B!());
            }
            let o = s as usize * 64;
            out.extend_from_slice(ms.get(o..o + 64).ok_or(B!())?);
            s = mf[s as usize];
        }
        out.truncate(size as usize);
        Ok(out)
    }
    pub fn read_stream(&mut self, start: u32, size: u64) -> R<Vec<u8>> {
        if size < 0x1000 {
            self.mini_stream(start, size)
        } else {
            self.fat_stream(start, Some(size))
        }
    }
    fn entry(&self, sid: usize) -> R<Ent> {
        let e = self.dir.get(128 * sid..128 * sid + 128).ok_or(B!())?;
        let nl = u16le(e, 0x40)? as usize;
        let ty = e[0x42];
        if nl > 64 || nl < 2 || nl % 2 != 0 || !matches!(ty, 0 | 1 | 2 | 5) {
            return Err(B!());
        }
        if (sid == 0) != (ty == 5) {
            return Err(B!());
        }
        let mut clsid = [0u8; 16];
        clsid.copy_from_slice(&e[0x50..0x60]);
        let lo = u32le(e, 0x78)? as u64;
        let hi = u32le(e, 0x7C)? as u64;
        let size = if self.ss == 512 { lo } else { lo + (hi << 32) };
        Ok(Ent { name: utf16_replace(&e[..nl - 2]), ty, left: u32le(e, 0x44)?, right: u32le(e, 0x48)?, child: u32le(e, 0x4C)?, clsid, start: u32le(e, 0x74)?, size })
    }
    pub fn parse(data: Vec<u8>) -> R<Ole> {
        let d = &data;
        if d.len() < 512 || d[..8] != MAGIC {
            return Err(B!());
        }
        let (dll, bo, ssh, mssh) = (u16le(d, 0x1A)?, u16le(d, 0x1C)?, u16le(d, 0x1E)?, u16le(d, 0x20)?);
        if d[8..24] != [0u8; 16] || !(dll == 3 || dll == 4) || bo != 0xFFFE || mssh != 6 || u16le(d, 0x22)? != 0 || u32le(d, 0x24)? != 0 {
            return Err(B!());
        }
        let ss = match ssh {
            9 if dll == 3 => 512usize,
            12 if dll == 4 => 4096usize,
            _ => return Err(B!()),
        };
        if (ss == 512 && u32le(d, 0x28)? != 0) || u32le(d, 0x34)? != 0 || u32le(d, 0x38)? != 0x1000 || u32le(d, 0x48)? != 0 {
            return Err(B!());
        }
        let dir0 = u32le(d, 0x30)?;
        let nb_sect = (d.len() + ss - 1) / ss - 1;
        let mut fat: Vec<u32> = Vec::new();
        for k in 0..109 {
            let isect = u32le(d, 76 + 4 * k)?;
            if isect == ENDOFCHAIN || isect == 0xFFFF_FFFF {
                break;
            }
            let o = (isect as usize + 1) * ss;
            let s = d.get(o..o + ss).ok_or(B!())?;
            for i in 0..ss / 4 {
                fat.push(u32::from_le_bytes([s[4 * i], s[4 * i + 1], s[4 * i + 2], s[4 * i + 3]]));
            }
        }
        fat.truncate(nb_sect);
        let mut o = Ole {
            d: Vec::new(),
            ss,
            fat,
            dir: Vec::new(),
            root: Ent { name: String::new(), ty: 5, left: 0, right: 0, child: 0, clsid: [0; 16], start: 0, size: 0 },
            kids: Vec::new(),
            tree: Vec::new(),
            minifat: None,
            ministream: None,
        };
        o.d = data;
        o.dir = o.fat_stream(dir0, None)?;
        if o.dir.len() < 128 {
            return Err(B!());
        }
        o.root = o.entry(0)?;
        let nent = o.dir.len() / 128;
        let mut used = vec![false; nent];
        used[0] = true;
        fn siblings(o: &Ole, sid: u32, used: &mut Vec<bool>, depth: u32, out: &mut Vec<Node>) -> R<()> {
            if sid == 0xFFFF_FFFF {
                return Ok(());
            }
            if depth > 120 || sid as usize >= used.len() || used[sid as usize] {
                return Err(B!());
            }
            used[sid as usize] = true;
            let e = o.entry(sid as usize)?;
            if e.ty != 1 && e.ty != 2 {
                return Err(B!());
            }
            siblings(o, e.left, used, depth + 1, out)?;
            let mut kids = Vec::new();
            if e.child != 0xFFFF_FFFF {
                siblings(o, e.child, used, depth + 1, &mut kids)?;
                kids.sort_by(|a, b| a.name.cmp(&b.name));
                let mut names: Vec<String> = kids.iter().map(|x| x.name.to_lowercase()).collect();
                names.sort();
                if names.windows(2).any(|w| w[0] == w[1]) {
                    return Err(B!());
                }
            }
            out.push(Node { ty: e.ty, name: e.name, start: e.start, size: e.size, kids });
            siblings(o, e.right, used, depth + 1, out)?;
            Ok(())
        }
        let mut nodes: Vec<Node> = Vec::new();
        if o.root.child != 0xFFFF_FFFF {
            siblings(&o, o.root.child, &mut used, 0, &mut nodes)?;
        }
        nodes.sort_by(|a, b| a.name.cmp(&b.name));
        let mut names: Vec<String> = nodes.iter().map(|x| x.name.to_lowercase()).collect();
        names.sort();
        if names.windows(2).any(|w| w[0] == w[1]) {
            return Err(B!());
        }
        let kids: Vec<(u8, String, u32, u64)> = nodes.iter().map(|n| (n.ty, n.name.clone(), n.start, n.size)).collect();
        o.tree = nodes;
        o.kids = kids;
        Ok(o)
    }
    pub fn has_stream(&self, name: &str) -> bool {
        self.kids.iter().any(|k| k.0 == 2 && k.1 == name)
    }
    pub fn find(&self, name: &str) -> Option<&(u8, String, u32, u64)> {
        let l = name.to_ascii_lowercase();
        self.kids.iter().find(|k| k.1.to_lowercase() == l)
    }
    pub fn clsid8(&self) -> String {
        let c = &self.root.clsid;
        if c.iter().all(|&b| b == 0) {
            return String::new();
        }
        format!("{:08X}", u32::from_le_bytes([c[0], c[1], c[2], c[3]]))
    }
}

fn zinflate(raw: &[u8]) -> R<Option<Vec<u8>>> {
    if raw.len() < 2 {
        return Ok(None);
    }
    let (b0, b1) = (raw[0] as u32, raw[1] as u32);
    if (b0 & 0x0f) != 8 || (b0 >> 4) > 7 || ((b0 << 8) | b1) % 31 != 0 || b1 & 0x20 != 0 {
        return Ok(None);
    }
    let mut cap = (raw.len() * 4).max(1024);
    loop {
        if cap > 300 * 1024 * 1024 {
            return Err(B!());
        }
        let mut v = vec![0u8; cap];
        let (n, rc) = {
            let (o, rc) = zlib_rs::decompress_slice(&mut v, raw, zlib_rs::InflateConfig { window_bits: 15 });
            (o.len(), rc)
        };
        match rc {
            zlib_rs::ReturnCode::Ok => {
                v.truncate(n);
                return Ok(Some(v));
            }
            zlib_rs::ReturnCode::BufError if n >= cap => cap *= 4,
            _ => return Err(B!()),
        }
    }
}
fn ole_storage(cx: &Cx, ex: &ExObj) -> R<Option<(Ole, Vec<u8>)>> {
    let d = cx.d;
    let r = match cx.m.deck.record_at_persist(ex.persist) {
        Ok(r) => r,
        Err(Er::U) => return Ok(None),
        Err(e) => return Err(e),
    };
    if r.ty != 4113 {
        return Ok(None);
    }
    let mut data: Vec<u8> = r.data(d).to_vec();
    if r.inst == 1 {
        if data.len() < 4 {
            return Ok(None);
        }
        match zinflate(&data[4..])? {
            Some(v) if v.len() <= (256 << 20) => data = v,
            Some(_) => return Err(B!()),
            None => return Ok(None),
        }
    }
    if data.len() < 8 || data[..8] != MAGIC {
        return Ok(None);
    }
    let ole = Ole::parse(data.clone())?;
    Ok(Some((ole, data)))
}

const NS_CHART: &str = "urn:oasis:names:tc:opendocument:xmlns:chart:1.0";
const NS_TABLE: &str = "urn:oasis:names:tc:opendocument:xmlns:table:1.0";
const NS_TEXT: &str = "urn:oasis:names:tc:opendocument:xmlns:text:1.0";
const NS_OFFICE: &str = "urn:oasis:names:tc:opendocument:xmlns:office:1.0";
type N<'a> = roxmltree::Node<'a, 'a>;
fn is(n: N, ns: &str, name: &str) -> bool {
    n.is_element() && n.tag_name().namespace() == Some(ns) && n.tag_name().name() == name
}
fn attr<'a>(n: N<'a>, ns: &str, name: &str) -> Option<&'a str> {
    n.attributes().find(|a| a.namespace() == Some(ns) && a.name() == name).map(|a| a.value())
}
fn itertext(n: N) -> String {
    let mut s = String::new();
    fn go(n: N, s: &mut String) {
        for c in n.children() {
            if c.is_text() {
                s.push_str(c.text().unwrap_or(""));
            } else if c.is_element() {
                go(c, s);
            }
        }
    }
    go(n, &mut s);
    s
}
fn txt(el: N) -> String {
    let mut parts = Vec::new();
    for x in el.descendants() {
        if is(x, NS_TEXT, "p") {
            let t = itertext(x);
            let t = crate::util::strip(&t);
            if !t.is_empty() {
                parts.push(t.to_string());
            }
        }
    }
    parts.join(" ")
}
fn cell_range(addr: &str) -> R<Vec<(i64, i64)>> {
    if crate::util::has_exotic_digit(addr) {
        return Err(B!());
    }
    let b = addr.as_bytes();
    let mut pts: Vec<(i64, i64)> = Vec::new();
    let mut i = 0;
    while i < b.len() {
        let mut j = i;
        if b[j] == b'$' {
            j += 1;
        }
        let ls = j;
        while j < b.len() && b[j].is_ascii_uppercase() {
            j += 1;
        }
        if j > ls {
            let le = j;
            let mut k = j;
            if k < b.len() && b[k] == b'$' {
                k += 1;
            }
            let ds = k;
            while k < b.len() && b[k].is_ascii_digit() {
                k += 1;
            }
            if k > ds {
                if le - ls > 6 || k - ds > 9 {
                    return Err(B!());
                }
                let mut c = 0i64;
                for &ch in &b[ls..le] {
                    c = c * 26 + (ch as i64 - 64);
                }
                let row: i64 = addr[ds..k].parse().map_err(|_| B!())?;
                pts.push((row - 1, c - 1));
                i = k;
                continue;
            }
        }
        i += 1;
    }
    if pts.is_empty() {
        return Ok(vec![]);
    }
    if pts.len() == 1 {
        return Ok(pts);
    }
    let (r0, c0) = pts[0];
    let (r1, c1) = *pts.last().unwrap();
    let nr = (r1 - r0 + 1).max(0);
    let nc = (c1 - c0 + 1).max(0);
    if nr * nc > 1_000_000 {
        return Err(B!());
    }
    let mut out = Vec::new();
    for r in r0..=r1 {
        for c in c0..=c1 {
            out.push((r, c));
        }
    }
    Ok(out)
}
fn rep_attr(n: N, name: &str) -> R<usize> {
    match attr(n, NS_TABLE, name) {
        None => Ok(1),
        Some("") => Ok(1),
        Some(s) => {
            if s.len() > 9 || !s.bytes().all(|c| c.is_ascii_digit()) {
                return Err(B!());
            }
            let v: usize = s.parse().map_err(|_| B!())?;
            Ok(v.min(1000))
        }
    }
}
fn name_start(c: char) -> bool {
    let u = c as u32;
    matches!(u, 0x41..=0x5A | 0x5F | 0x61..=0x7A | 0xC0..=0xD6 | 0xD8..=0xF6 | 0xF8..=0x2FF | 0x370..=0x37D | 0x37F..=0x1FFF | 0x200C..=0x200D | 0x2070..=0x218F | 0x2C00..=0x2FEF | 0x3001..=0xD7FF | 0xF900..=0xFDCF | 0xFDF0..=0xFFFD | 0x10000..=0xEFFFF)
}
fn name_char(c: char) -> bool {
    let u = c as u32;
    name_start(c) || matches!(u, 0x2D | 0x2E | 0x30..=0x39 | 0xB7 | 0x300..=0x36F | 0x203F..=0x2040)
}
fn ncname(s: &str) -> bool {
    let mut it = s.chars();
    match it.next() {
        Some(c) if name_start(c) => it.all(name_char),
        _ => false,
    }
}
fn qname(s: &str) -> bool {
    match s.split_once(':') {
        None => ncname(s),
        Some((a, b)) => ncname(a) && ncname(b),
    }
}
fn xml_decl_ok(d: &str) -> bool {
    let b = d.as_bytes();
    let mut i = 0;
    let mut names: Vec<&str> = Vec::new();
    loop {
        while i < b.len() && matches!(b[i], b' ' | b'\t' | b'\n' | b'\r') {
            i += 1;
        }
        if i >= b.len() {
            break;
        }
        let ns = i;
        while i < b.len() && b[i].is_ascii_alphabetic() {
            i += 1;
        }
        let name = &d[ns..i];
        while i < b.len() && matches!(b[i], b' ' | b'\t' | b'\n' | b'\r') {
            i += 1;
        }
        if b.get(i) != Some(&b'=') {
            return false;
        }
        i += 1;
        while i < b.len() && matches!(b[i], b' ' | b'\t' | b'\n' | b'\r') {
            i += 1;
        }
        let q = match b.get(i) {
            Some(&q) if q == b'"' || q == b'\'' => q,
            _ => return false,
        };
        i += 1;
        let vs = i;
        while i < b.len() && b[i] != q {
            i += 1;
        }
        if i >= b.len() {
            return false;
        }
        let v = &d[vs..i];
        i += 1;
        let ok = match name {
            "version" => v == "1.0",
            "encoding" => v.len() > 0 && v.as_bytes()[0].is_ascii_alphabetic() && v.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'.' || c == b'_' || c == b'-'),
            "standalone" => v == "yes" || v == "no",
            _ => false,
        };
        if !ok {
            return false;
        }
        names.push(name);
    }
    !names.is_empty() && names[0] == "version"
}
fn xml_names_ok(s: &str) -> bool {
    let b = s.as_bytes();
    if s.chars().any(|c| (c as u32) < 0x20 && !matches!(c, '\t' | '\n' | '\r') || matches!(c as u32, 0xFFFE | 0xFFFF)) || s.contains("]]>") {
        return false;
    }
    let n = b.len();
    let mut i = 0;
    if s.starts_with("<?") {
        if !(s.starts_with("<?xml ") || s.starts_with("<?xml?>") || s.starts_with("<?xml\t") || s.starts_with("<?xml\n") || s.starts_with("<?xml\r")) {
            return false;
        }
        match s.find("?>") {
            Some(e) => {
                if !xml_decl_ok(&s[5..e]) {
                    return false;
                }
                i = e + 2
            }
            None => return false,
        }
    }
    while i < n {
        let p = match s[i..].find('<') {
            Some(o) => i + o,
            None => break,
        };
        let mut j = p + 1;
        let end_tag = b.get(j) == Some(&b'/');
        if end_tag {
            j += 1;
        }
        let ns = j;
        while j < n && !matches!(b[j], b' ' | b'\t' | b'\n' | b'\r' | b'/' | b'>') {
            j += 1;
        }
        if !qname(&s[ns..j]) {
            return false;
        }
        if end_tag {
            i = j;
            continue;
        }
        loop {
            while j < n && matches!(b[j], b' ' | b'\t' | b'\n' | b'\r') {
                j += 1;
            }
            if j >= n {
                return false;
            }
            if b[j] == b'>' {
                j += 1;
                break;
            }
            if b[j] == b'/' {
                j += 1;
                if b.get(j) != Some(&b'>') {
                    return false;
                }
                j += 1;
                break;
            }
            let as_ = j;
            while j < n && !matches!(b[j], b' ' | b'\t' | b'\n' | b'\r' | b'=' | b'/' | b'>') {
                j += 1;
            }
            if !qname(&s[as_..j]) {
                return false;
            }
            while j < n && matches!(b[j], b' ' | b'\t' | b'\n' | b'\r') {
                j += 1;
            }
            if b.get(j) != Some(&b'=') {
                return false;
            }
            j += 1;
            while j < n && matches!(b[j], b' ' | b'\t' | b'\n' | b'\r') {
                j += 1;
            }
            let q = match b.get(j) {
                Some(&q) if q == b'"' || q == b'\'' => q,
                _ => return false,
            };
            j += 1;
            let vs = j;
            match s[j..].find(q as char) {
                Some(o) => j += o + 1,
                None => return false,
            }
            let val = &s[vs..j - 1];
            if val.contains('<') {
                return false;
            }
            let an = &s[as_..as_ + (s[as_..].find(|c: char| c == '=' || c == ' ' || c == '\t' || c == '\n' || c == '\r').unwrap_or(0))];
            if an == "xmlns" || an.starts_with("xmlns:") {
                let vb = val.as_bytes();
                if vb.is_empty() || !vb[0].is_ascii_alphabetic() {
                    return false;
                }
                match vb.iter().position(|&c| !(c.is_ascii_alphanumeric() || c == b'+' || c == b'-' || c == b'.')) {
                    Some(p) if vb[p] == b':' => {
                        let rest = &vb[p + 1..];
                        if rest.starts_with(b"//") {
                            let a = &rest[2..];
                            let e = a.iter().position(|&c| c == b'/' || c == b'?' || c == b'#').unwrap_or(a.len());
                            let auth = &a[..e];
                            let (host, port) = match auth.iter().rposition(|&c| c == b':') {
                                Some(q) => (&auth[..q], &auth[q + 1..]),
                                None => (auth, &auth[..0]),
                            };
                            if !port.iter().all(|c| c.is_ascii_digit()) || host.is_empty() || !host.iter().all(|&c| c.is_ascii_alphanumeric() || c == b'-' || c == b'.') {
                                return false;
                            }
                        }
                    }
                    _ => return false,
                }
                let mut k = 0;
                while k < vb.len() {
                    let c = vb[k];
                    let ok = c.is_ascii_alphanumeric() || b"-_.!~*'();/?:@&=+$,#".contains(&c);
                    if c == b'%' {
                        if k + 2 >= vb.len() + 0 && k + 2 > vb.len() - 1 || !vb[k + 1].is_ascii_hexdigit() || !vb[k + 2].is_ascii_hexdigit() {
                            return false;
                        }
                        k += 3;
                        continue;
                    }
                    if !ok {
                        return false;
                    }
                    k += 1;
                }
            }
        }
        i = j;
    }
    true
}
fn odf_num_code(root: N) -> R<std::collections::HashMap<String, String>> {
    const NS_NUM: &str = "urn:oasis:names:tc:opendocument:xmlns:datastyle:1.0";
    const NS_STYLE: &str = "urn:oasis:names:tc:opendocument:xmlns:style:1.0";
    let small = |v: Option<&str>| -> R<usize> {
        match v {
            None | Some("") => Ok(0),
            Some(s) if s.len() <= 2 && s.bytes().all(|c| c.is_ascii_digit()) => s.parse().map_err(|_| B!()),
            _ => Err(B!()),
        }
    };
    let mut codes: std::collections::HashMap<String, String> = Default::default();
    for st in root.descendants().filter(|n| n.is_element()) {
        let tag = st.tag_name();
        if tag.namespace() != Some(NS_NUM) || !tag.name().ends_with("-style") {
            continue;
        }
        let name = match attr(st, NS_STYLE, "name") {
            Some(n) if !n.is_empty() => n,
            _ => continue,
        };
        let date = matches!(tag.name(), "date-style" | "time-style");
        let mut general = true;
        if date {
            general = true;
        }
        let mut out = String::new();
        for x in st.children().filter(|c| !c.is_text()) {
            let n = if x.is_element() && x.tag_name().namespace() == Some(NS_NUM) { x.tag_name().name() } else { "" };
            let text = x.first_child().filter(|c| c.is_text()).and_then(|c| c.text()).unwrap_or("");
            let long = attr(x, NS_NUM, "style") == Some("long");
            if n == "number" {
                let d = attr(x, NS_NUM, "decimal-places");
                let grp = attr(x, NS_NUM, "grouping") == Some("true");
                if d.is_none() && !grp {
                    out.push_str("General");
                } else {
                    let dmin = attr(x, NS_NUM, "min-decimal-places");
                    let k = small(d)?;
                    let m = match dmin {
                        None => k,
                        Some(v) => k.min(small(Some(v))?),
                    };
                    out.push_str(if grp { "#,##0" } else { "0" });
                    if k != 0 {
                        out.push('.');
                        out.push_str(&"0".repeat(m));
                        out.push_str(&"#".repeat(k - m));
                    }
                    general = false;
                }
            } else if n == "text" && !text.is_empty() {
                if matches!(crate::util::strip(text), "%" | "-" | "/" | "." | ":" | "") {
                    out.push_str(text);
                } else {
                    out.push('"');
                    out.push_str(&text.replace('"', ""));
                    out.push('"');
                }
                general = general && date;
            } else if n == "currency-symbol" && !text.is_empty() {
                out.push('"');
                out.push_str(&text.replace('"', ""));
                out.push('"');
                general = false;
            } else if date && matches!(n, "year" | "month" | "day" | "hours" | "minutes" | "seconds") {
                out.push_str(match n {
                    "year" => if long { "yyyy" } else { "yy" },
                    "month" => {
                        if attr(x, NS_NUM, "textual") == Some("true") {
                            if long { "mmmm" } else { "mmm" }
                        } else if long { "mm" } else { "m" }
                    }
                    "day" => if long { "dd" } else { "d" },
                    "hours" => if long { "hh" } else { "h" },
                    "minutes" => if long { "mm" } else { "m" },
                    _ => if long { "ss" } else { "s" },
                });
                general = false;
            }
        }
        codes.insert(name.to_string(), if general { String::new() } else { out });
    }
    let mut res = std::collections::HashMap::new();
    for st in root.descendants().filter(|n| is(*n, NS_STYLE, "style")) {
        if let (Some(ds), Some(nm)) = (attr(st, NS_STYLE, "data-style-name"), attr(st, NS_STYLE, "name")) {
            if !ds.is_empty() && !nm.is_empty() {
                res.insert(nm.to_string(), codes.get(ds).cloned().unwrap_or_default());
            }
        }
    }
    Ok(res)
}

pub(crate) fn odf_chart_ooxml(content: &[u8]) -> crate::util::R<Option<Vec<u8>>> {
    match odf_chart_to_ooxml(content) {
        Ok(x) => Ok(x),
        Err(Er::U) | Err(Er::F) => Ok(None),
        Err(e) => Err(crate::util::Bail(format!("odf chart {:?}", e))),
    }
}
fn odf_chart_to_ooxml(content: &[u8]) -> R<Option<Vec<u8>>> {
    let s = match crate::xmlt::decode(content) {
        Ok(s) => s,
        Err(_) => return Err(B!()),
    };
    if !xml_names_ok(s) {
        return Err(B!());
    }
    let doc = match crate::xmlt::parse(s) {
        Ok(d) => d,
        Err(_) => return Err(B!()),
    };
    let root = doc.root_element();
    let ch = match root.descendants().find(|n| is(*n, NS_CHART, "chart")) {
        Some(c) => c,
        None => return Err(U!()),
    };
    let codes = odf_num_code(root)?;
    let code_of = |n: N| -> String { attr(n, NS_CHART, "style-name").and_then(|s| codes.get(s)).cloned().unwrap_or_default() };
    let mut title = String::new();
    if let Some(t) = ch.children().find(|c| is(*c, NS_CHART, "title")) {
        title = txt(t);
    }
    let mut grid: Vec<Vec<(Option<String>, String)>> = Vec::new();
    if let Some(tbl) = ch.descendants().find(|n| is(*n, NS_TABLE, "table")) {
        for row in tbl.descendants().filter(|n| is(*n, NS_TABLE, "table-row")) {
            let mut r: Vec<(Option<String>, String)> = Vec::new();
            for cell in row.children() {
                if !is(cell, NS_TABLE, "table-cell") {
                    continue;
                }
                let vt = attr(cell, NS_OFFICE, "value-type");
                let numeric = matches!(vt, Some("float") | Some("percentage") | Some("currency"));
                let mut v: String = if numeric { attr(cell, NS_OFFICE, "value").unwrap_or("").to_string() } else { txt(cell) };
                if numeric {
                    if matches!(v.to_lowercase().as_str(), "nan" | "inf" | "-inf" | "1.#nan") {
                        v.clear();
                    }
                } else if let Some(own) = cell.children().find(|c| is(*c, NS_TEXT, "p")) {
                    if cell.children().any(|c| is(c, NS_TEXT, "list")) {
                        v = crate::util::strip(&itertext(own)).to_string();
                    }
                }
                let rep = rep_attr(cell, "number-columns-repeated")?;
                for _ in 0..rep {
                    r.push((vt.map(|x| x.to_string()), v.clone()));
                }
            }
            let rep = rep_attr(row, "number-rows-repeated")?;
            for _ in 0..rep {
                grid.push(r.clone());
            }
        }
    }
    let cells = |addr: Option<&str>| -> R<Vec<(Option<String>, String)>> {
        let mut out = Vec::new();
        for (r, c) in cell_range(addr.unwrap_or(""))? {
            if r < 0 || c < 0 {
                return Err(B!());
            }
            let (r, c) = (r as usize, c as usize);
            out.push(if r < grid.len() && c < grid[r].len() { grid[r][c].clone() } else { (Some("string".to_string()), String::new()) });
        }
        Ok(out)
    };
    let mut cats: Vec<String> = Vec::new();
    let mut cat_code = String::new();
    let mut axt: std::collections::HashMap<Option<String>, String> = std::collections::HashMap::new();
    for ax in ch.descendants().filter(|n| is(*n, NS_CHART, "axis")) {
        let cr = ax.descendants().find(|n| is(*n, NS_CHART, "categories"));
        if let Some(cr) = cr {
            if cats.is_empty() {
                let cv = cells(attr(cr, NS_TABLE, "cell-range-address"))?;
                cats = cv.iter().map(|x| x.1.clone()).collect();
                if ax.attributes().any(|a| a.namespace().is_some() && a.name() == "axis-type" && a.value() == "date") && !cv.is_empty() && cv.iter().all(|x| x.0.as_deref() == Some("float")) {
                    cat_code = code_of(ax);
                }
            }
        }
        if let Some(at) = ax.children().find(|c| is(*c, NS_CHART, "title")) {
            let t = txt(at);
            if !t.is_empty() {
                axt.insert(attr(ax, NS_CHART, "dimension").map(|x| x.to_string()), t);
            }
        }
    }
    let mut sers: Vec<(String, Vec<String>)> = Vec::new();
    let mut scode: Vec<String> = Vec::new();
    for s in ch.descendants().filter(|n| is(*n, NS_CHART, "series")) {
        let lab = cells(attr(s, NS_CHART, "label-cell-address"))?;
        let name = lab.first().map(|x| x.1.clone()).unwrap_or_default();
        let mut vals = cells(attr(s, NS_CHART, "values-cell-range-address"))?;
        let cls = attr(s, NS_CHART, "class").filter(|x| !x.is_empty()).or_else(|| attr(ch, NS_CHART, "class")).unwrap_or("");
        let mut dom = Vec::new();
        for x in s.children().filter(|x| is(*x, NS_CHART, "domain")) {
            dom.push(cells(attr(x, NS_TABLE, "cell-range-address"))?);
        }
        if (cls.ends_with(":scatter") || cls.ends_with(":bubble")) && dom.last().map_or(false, |d| !d.is_empty()) {
            if cls.ends_with(":bubble") && dom.len() >= 2 {
                vals = dom[0].clone();
            }
            if cats.is_empty() {
                cats = dom.last().map(|d| d.iter().map(|x| x.1.clone()).collect()).unwrap_or_default();
            }
        }
        let vals: Vec<String> = vals.into_iter().map(|x| x.1).collect();
        let mut code = code_of(s);
        if code.contains('%') {
            for v in &vals {
                if crate::xlsx::fmt::py_float(v).map_err(|_| B!())?.map_or(false, |x| x.abs() > 1.0) {
                    code.clear();
                    break;
                }
            }
        }
        scode.push(code);
        sers.push((name, vals));
    }
    if sers.is_empty() {
        return Err(U!());
    }
    let pts = |vals: &[String], num: bool| -> String {
        let mut o = String::new();
        for (i, v) in vals.iter().enumerate() {
            if !v.is_empty() || !num {
                o.push_str(&format!("<c:pt idx=\"{}\"><c:v>{}</c:v></c:pt>", i, esc(v, false)));
            }
        }
        o
    };
    let mut body = String::new();
    for (i, (name, vals)) in sers.iter().enumerate() {
        let sc = if !cats.is_empty() && !cat_code.is_empty() {
            format!("<c:cat><c:numRef><c:f>categories</c:f><c:numCache><c:formatCode>{}</c:formatCode><c:ptCount val=\"{}\"/>{}</c:numCache></c:numRef></c:cat>", esc(&cat_code, false), cats.len(), pts(&cats, false))
        } else if !cats.is_empty() {
            format!("<c:cat><c:strRef><c:f>categories</c:f><c:strCache><c:ptCount val=\"{}\"/>{}</c:strCache></c:strRef></c:cat>", cats.len(), pts(&cats, false))
        } else {
            String::new()
        };
        body.push_str(&format!(
            "<c:ser><c:idx val=\"{i}\"/><c:order val=\"{i}\"/><c:tx><c:strRef><c:f>label {i}</c:f><c:strCache><c:ptCount val=\"1\"/><c:pt idx=\"0\"><c:v>{}</c:v></c:pt></c:strCache></c:strRef></c:tx>{}<c:val><c:numRef><c:f>{i}</c:f><c:numCache><c:formatCode>{}</c:formatCode><c:ptCount val=\"{}\"/>{}</c:numCache></c:numRef></c:val></c:ser>",
            esc(name, false),
            sc,
            esc(if scode[i].is_empty() { "General" } else { &scode[i] }, false),
            vals.len(),
            pts(vals, true),
            i = i
        ));
    }
    let title_xml = |x: &str| format!("<c:title><c:tx><c:rich><a:bodyPr/><a:p><a:r><a:t>{}</a:t></a:r></a:p></c:rich></c:tx></c:title>", esc(x, false));
    let mut axes = String::new();
    if let Some(x) = axt.get(&Some("x".to_string())).filter(|t| !t.is_empty()) {
        axes.push_str(&format!("<c:catAx><c:delete val=\"0\"/>{}</c:catAx>", title_xml(x)));
    }
    if let Some(y) = axt.get(&Some("y".to_string())).filter(|t| !t.is_empty()) {
        axes.push_str(&format!("<c:valAx><c:delete val=\"0\"/>{}</c:valAx>", title_xml(y)));
    }
    const C_NS: &str = "xmlns:c=\"http://schemas.openxmlformats.org/drawingml/2006/chart\" xmlns:a=\"http://schemas.openxmlformats.org/drawingml/2006/main\" xmlns:r=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships\"";
    Ok(Some(
        format!(
            "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?><c:chartSpace {}><c:chart>{}<c:plotArea><c:barChart>{}</c:barChart>{}</c:plotArea></c:chart></c:chartSpace>",
            C_NS,
            if !title.is_empty() { title_xml(&title) } else { String::new() },
            body,
            axes
        )
        .into_bytes(),
    ))
}

const EMB_PROG: [(&str, &str); 6] = [
    ("Workbook", "Excel.Sheet.8"),
    ("Book", "Excel.Sheet.5"),
    ("1Table", "Word.Document.8"),
    ("0Table", "Word.Document.8"),
    ("WordDocument", "Word.Document.8"),
    ("PowerPoint Document", "PowerPoint.Show.8"),
];
const OLE_URI: &str = "http://schemas.openxmlformats.org/presentationml/2006/ole";

pub fn ole_xml(cx: &Cx, sh: &Shape, sid: i64, pk: &mut Pkg, sctx: &mut SlideCtx, t: &[Num; 4], exref: &Rec) -> R<String> {
    let d = cx.d;
    let anchor = anchor_of(sh).ok_or(U!())?;
    let (x, y, w, h) = anchor_emu(&xform(t, &ints(&anchor))?, false, false)?;
    let frame = |uri: &str, inner: &str| -> String {
        format!(
            "<p:graphicFrame><p:nvGraphicFramePr><p:cNvPr id=\"{}\" name=\"{}\"/><p:cNvGraphicFramePr/><p:nvPr/></p:nvGraphicFramePr><p:xfrm><a:off x=\"{}\" y=\"{}\"/><a:ext cx=\"{}\" cy=\"{}\"/></p:xfrm><a:graphic><a:graphicData uri=\"{}\">{}</a:graphicData></a:graphic></p:graphicFrame>",
            sid,
            esc(&shape_name(sh), true),
            x,
            y,
            w,
            h,
            uri,
            inner
        )
    };
    let rf: Option<u32> = if exref.len >= 4 { Some(u32le(d, exref.body)?) } else { None };
    let ex = rf.and_then(|r| cx.m.exobjs.get(&r)).copied();
    let st = match &ex {
        Some(e) if e.kind == 4044 => ole_storage(cx, e)?,
        _ => None,
    };
    if let Some(e) = &ex {
        if e.sub == 6 {
            return Err(U!());
        }
    }
    if let (Some(ex), Some((mut ole, raw))) = (ex, st) {
        let mut cd: Vec<u8> = Vec::new();
        if let Some(k) = ole.find("\x01CompObj") {
            if k.0 == 2 {
                let (s, z) = (k.2, k.3);
                cd = ole.read_stream(s, z)?.to_ascii_lowercase();
            }
        }
        let has = |h: &[u8], n: &[u8]| h.windows(n.len()).any(|w| w == n);
        let c8 = ole.clsid8();
        if ole.has_stream("Equation Native") || has(&cd, b"equation") || has(&cd, b"mathtype") || has(&cd, b"math") || ["0002CE02", "0003000B", "0003000C"].contains(&c8.as_str()) {
            return Err(U!());
        }
        if ole.has_stream("package_stream") {
            let (s, z) = {
                let k = ole.find("package_stream").ok_or(B!())?;
                if k.0 != 2 {
                    return Err(B!());
                }
                (k.2, k.3)
            };
            let pkg = ole.read_stream(s, z)?;
            let lo = pkg.len().saturating_sub(65536 + 22);
            let has_eocd = pkg.len() >= 22 && pkg[lo..].windows(4).any(|w| w == b"PK\x05\x06");
            if has_eocd {
                let z = crate::zipr::Zip::open(std::rc::Rc::new(pkg)).map_err(|_| B!())?;
                let mime = if z.has("mimetype") { z.read("mimetype").map_err(|_| B!())? } else { vec![] };
                let hv = |n: &[u8]| mime.windows(n.len()).any(|w| w == n);
                if hv(b"formula") || hv(b"math") {
                    return Err(U!());
                }
                if hv(b"chart") {
                    if !z.has("content.xml") {
                    } else {
                        let content = z.read("content.xml").map_err(|_| B!())?;
                        match odf_chart_to_ooxml(&content) {
                            Ok(Some(chart)) => {
                                let part = format!("ppt/charts/chart{}.xml", pk.count_prefix("ppt/charts/chart") + 1);
                                pk.set(&part, chart);
                                let rid = sctx.rel("chart", &format!("../charts/{}", part.rsplit('/').next().unwrap()));
                                return Ok(frame("http://schemas.openxmlformats.org/drawingml/2006/chart", &format!("<c:chart xmlns:c=\"http://schemas.openxmlformats.org/drawingml/2006/chart\" r:id=\"{}\"/>", rid)));
                            }
                            Ok(None) => {}
                            Err(e) => return Err(e),
                        }
                    }
                }
            }
        }
        let mut prog: Option<String> = None;
        for (stream, p) in EMB_PROG {
            if ole.has_stream(stream) {
                prog = Some(p.to_string());
                break;
            }
        }
        if let Some(p) = &prog {
            if p.starts_with("Excel.Sheet") && (ex.sub == 4 || ex.sub == 14) {
                prog = Some(p.replace("Sheet", "Chart"));
            }
        }
        if prog.is_none() && ex.sub == 1 && sh.props.contains_key(&0x104) {
            if let Some(px) = pic_xml(cx, sh, sid, pk, sctx, t)? {
                return Ok(px);
            }
        }
        if ole.has_stream("Package") {
            prog = Some("Excel.Sheet.12".to_string());
            let (s, z) = {
                let k = ole.find("Package").ok_or(B!())?;
                if k.0 != 2 {
                    return Err(B!());
                }
                (k.2, k.3)
            };
            ole.read_stream(s, z)?;
        }
        if let Some(prog) = prog {
            (cx.emb)(&prog, &raw)?;
            let part = format!("ppt/embeddings/oleObject{}.bin", pk.count_prefix("ppt/embeddings/") + 1);
            pk.set(&part, raw);
            let rid = sctx.rel("oleObject", &format!("../embeddings/{}", part.rsplit('/').next().unwrap()));
            return Ok(frame(OLE_URI, &format!("<p:oleObj progId=\"{}\" r:id=\"{}\"/>", prog, rid)));
        }
    }
    Ok(frame(OLE_URI, "<p:oleObj/>"))
}
#[allow(dead_code)]
fn _u() {
    let _ = i32le;
}

pub fn ole_probe(raw: &[u8]) -> Option<(Vec<(u8, String, Option<Vec<u8>>)>, String)> {
    let mut o = Ole::parse(raw.to_vec()).ok()?;
    let kids = o.kids.clone();
    let mut out = Vec::new();
    for (ty, name, start, size) in kids {
        let data = if ty == 2 { Some(o.read_stream(start, size).ok()?) } else { None };
        out.push((ty, name, data));
    }
    Some((out, o.clsid8()))
}
pub fn odf_probe(content: &[u8]) -> Option<(u8, Vec<u8>)> {
    match odf_chart_to_ooxml(content) {
        Ok(Some(v)) => Some((0, v)),
        Ok(None) => Some((2, vec![])),
        Err(Er::U) => Some((1, vec![])),
        Err(_) => None,
    }
}

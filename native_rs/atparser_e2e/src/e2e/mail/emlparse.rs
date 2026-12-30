// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-FileCopyrightText: Copyright (c) 2001-2023 Python Software Foundation
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0 AND PSF-2.0
// Ported or generated from CPython 3.12 (PSF-2.0, (c) Python Software Foundation); changed: rewritten in Rust, reduced to the cases used. See THIRD_PARTY_NOTICES.
use super::hdrval::*;
use crate::bail;
use crate::util::R;

pub struct Hdr {
    pub name: Vec<u8>,
    pub lname: String,
    pub val: Vec<u8>,
}
pub struct Msg {
    pub hdrs: Vec<Hdr>,
    pub payload: Vec<u8>,
    pub parts: Vec<Msg>,
    pub multipart: bool,
    pub ctype_is_message: bool,
    pub raw: Vec<u8>,
}
impl Msg {
    pub fn get(&self, lname: &str) -> Option<&Hdr> {
        self.hdrs.iter().find(|h| h.lname == lname)
    }
    pub fn count(&self, lname: &str) -> usize {
        self.hdrs.iter().filter(|h| h.lname == lname).count()
    }
    pub fn uval(&self, lname: &str) -> Option<Vec<u8>> {
        self.get(lname).map(|h| unfold(&h.val))
    }
    pub fn content_type(&self) -> R<String> {
        match self.uval("content-type") {
            None => Ok("text/plain".to_string()),
            Some(v) => {
                let ct = parse_ct(&v, true).or_else(|_| parse_ct(&v, false))?;
                let c = ct.main.to_ascii_lowercase();
                if c.matches('/').count() != 1 {
                    return Ok("text/plain".to_string());
                }
                Ok(c)
            }
        }
    }
    pub fn maintype(&self) -> R<String> {
        Ok(self.content_type()?.split('/').next().unwrap().to_string())
    }
    pub fn ct_params(&self) -> R<Option<Ct>> {
        match self.uval("content-type") {
            None => Ok(None),
            Some(v) => Ok(Some(parse_ct(&v, true).or_else(|_| parse_ct(&v, false))?)),
        }
    }
    pub fn ct_param(&self, name: &str) -> R<Option<String>> {
        Ok(self.ct_params()?.and_then(|c| c.param(name)))
    }
    pub fn disposition(&self) -> R<Option<String>> {
        match self.uval("content-disposition") {
            None => Ok(None),
            Some(v) => Ok(Some(parse_ct(&v, false)?.main.to_ascii_lowercase())),
        }
    }
    pub fn filename(&self) -> R<Option<String>> {
        let mut found: Option<String> = None;
        if let Some(v) = self.uval("content-disposition") {
            let cd = parse_ct(&v, false)?;
            found = cd.param("filename");
        }
        if found.is_none() {
            if let Some(ct) = self.ct_params()? {
                found = ct.param("name");
            }
        }
        Ok(found.map(|f| super::pystr::strip(&unquote(&f)).to_string()))
    }
    pub fn surely_nonempty(&self) -> R<bool> {
        if !self.cte()?.eq_ignore_ascii_case("base64") {
            return Ok(false);
        }
        let mut it = self.payload.iter().filter(|&&c| c != b'\r' && c != b'\n');
        Ok((0..4).all(|_| it.next().map_or(false, |&c| c.is_ascii_alphanumeric() || c == b'+' || c == b'/')))
    }
    fn cte(&self) -> R<String> {
        let cte = match self.uval("content-transfer-encoding") {
            None => String::new(),
            Some(v) => {
                if !v.is_ascii() {
                    bail!("cte-nonascii");
                }
                String::from_utf8(v).unwrap()
            }
        };
        Ok(cte)
    }
    pub fn payload_decoded(&self) -> R<Vec<u8>> {
        let cte = self.cte()?;
        let l = cte.to_ascii_lowercase();
        if !l.is_empty() && !l.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'-' || c == b'_' || c == b'.') {
            bail!("cte-shape");
        }
        match l.as_str() {
            "quoted-printable" => Ok(super::cs::a2b_qp(&self.payload)),
            "base64" => Ok(match super::cs::decode_b64_lines(&self.payload) {
                Some(v) => v,
                None => {
                    let joined: Vec<u8> = self.payload.iter().copied().filter(|&c| c != b'\r' && c != b'\n').collect();
                    super::cs::decode_b(&joined)
                }
            }),
            "x-uuencode" | "uuencode" | "uue" | "x-uue" => bail!("cte-uu"),
            _ => Ok(self.payload.clone()),
        }
    }
}
pub fn split_lines_keepends(d: &[u8]) -> Vec<&[u8]> {
    let mut out = vec![];
    let mut s = 0;
    let mut i = 0;
    while i < d.len() {
        match d[i] {
            b'\n' => {
                out.push(&d[s..=i]);
                i += 1;
                s = i;
            }
            b'\r' => {
                if i + 1 < d.len() && d[i + 1] == b'\n' {
                    out.push(&d[s..=i + 1]);
                    i += 2;
                } else {
                    out.push(&d[s..=i]);
                    i += 1;
                }
                s = i;
            }
            _ => i += 1,
        }
    }
    if s < d.len() {
        out.push(&d[s..]);
    }
    out
}
fn header_re(l: &[u8]) -> bool {
    if l.starts_with(b"From ") {
        return true;
    }
    if l.first().map_or(false, |c| *c == b'\t' || *c == b' ') {
        return true;
    }
    for &c in l {
        if c == b':' {
            return true;
        }
        if !((0x21..=0x39).contains(&c) || (0x3b..=0x7e).contains(&c)) {
            return false;
        }
    }
    false
}
fn starts_nl(l: &[u8]) -> bool {
    matches!(l.first(), Some(b'\n') | Some(b'\r'))
}
fn boundary_match(line: &[u8], sep: &[u8]) -> Option<bool> {
    if !line.starts_with(sep) {
        return None;
    }
    let mut r = &line[sep.len()..];
    let mut end = false;
    if r.starts_with(b"--") {
        let r2 = &r[2..];
        if tail_ok(r2) {
            return Some(true);
        }
    }
    if tail_ok(r) {
        return Some(false);
    }
    let _ = (&mut r, &mut end);
    None
}
fn tail_ok(r: &[u8]) -> bool {
    let mut i = 0;
    while i < r.len() && (r[i] == b' ' || r[i] == b'\t') {
        i += 1;
    }
    let t = &r[i..];
    t.is_empty() || t == b"\r\n" || t == b"\r" || t == b"\n"
}
struct Src<'a> {
    lines: Vec<&'a [u8]>,
    pos: usize,
    stack: Vec<Vec<u8>>,
}

impl<'a> Src<'a> {
    fn readline(&mut self) -> Option<&'a [u8]> {
        if self.pos >= self.lines.len() {
            return None;
        }
        let l = self.lines[self.pos];
        for sep in self.stack.iter().rev() {
            if sep.is_empty() {
                if starts_nl(l) {
                    return None;
                }
            } else if boundary_match(l, sep).is_some() {
                return None;
            }
        }
        self.pos += 1;
        Some(l)
    }
    fn unread(&mut self) {
        self.pos -= 1;
    }
}
fn strip_last(m: &mut Msg) {
    if !m.multipart {
        strip_one_eol(&mut m.payload);
    } else if m.ctype_is_message {
        if let Some(l) = m.parts.last_mut() {
            strip_last(l);
        }
    }
}
fn strip_one_eol(p: &mut Vec<u8>) {
    if p.ends_with(b"\r\n") {
        p.truncate(p.len() - 2);
    } else if p.ends_with(b"\n") || p.ends_with(b"\r") {
        p.truncate(p.len() - 1);
    }
}
fn parse_headers(lines: &[&[u8]]) -> R<Vec<Hdr>> {
    let mut hdrs: Vec<Hdr> = vec![];
    let mut lastheader: Option<Vec<u8>> = None;
    let mut lastvalue: Vec<&[u8]> = vec![];
    let flush = |hdrs: &mut Vec<Hdr>, name: Vec<u8>, lv: &Vec<&[u8]>| {
        let first = lv[0];
        let c = first.iter().position(|c| *c == b':').unwrap();
        let mut value: Vec<u8> = first[c + 1..].to_vec();
        let st = value.iter().position(|c| *c != b' ' && *c != b'\t').unwrap_or(value.len());
        value.drain(..st);
        for l in &lv[1..] {
            value.extend_from_slice(l);
        }
        while value.last().map_or(false, |c| *c == b'\r' || *c == b'\n') {
            value.pop();
        }
        let lname = String::from_utf8_lossy(&name).to_ascii_lowercase();
        hdrs.push(Hdr { name, lname, val: value });
    };
    for (lineno, line) in lines.iter().enumerate() {
        let line = *line;
        if line[0] == b' ' || line[0] == b'\t' {
            if lastheader.is_none() {
                continue;
            }
            lastvalue.push(line);
            continue;
        }
        if let Some(n) = lastheader.take() {
            flush(&mut hdrs, n, &lastvalue);
            lastvalue.clear();
        }
        if line.starts_with(b"From ") {
            if lineno == 0 {
                continue;
            }
            bail!("eml-misplaced-unixfrom");
        }
        let i = line.iter().position(|c| *c == b':').unwrap();
        if i == 0 {
            continue;
        }
        lastheader = Some(line[..i].to_vec());
        lastvalue = vec![line];
    }
    if let Some(n) = lastheader.take() {
        flush(&mut hdrs, n, &lastvalue);
    }
    Ok(hdrs)
}
fn parse_msg(src: &mut Src, depth: usize) -> R<Msg> {
    if depth > 20 {
        bail!("eml-deep");
    }
    let mut hl: Vec<&[u8]> = vec![];
    loop {
        match src.readline() {
            None => break,
            Some(l) => {
                if !header_re(l) {
                    if !starts_nl(l) {
                        src.unread();
                    }
                    break;
                }
                hl.push(l);
            }
        }
    }
    let hdrs = parse_headers(&hl)?;
    let mut m = Msg { hdrs, payload: vec![], parts: vec![], multipart: false, ctype_is_message: false, raw: vec![] };
    let ct = m.content_type()?;
    let main = ct.split('/').next().unwrap();
    if ct == "message/delivery-status" {
        m.multipart = true;
        loop {
            src.stack.push(vec![]);
            let sub = parse_msg(src, depth + 1)?;
            src.stack.pop();
            m.parts.push(sub);
            let _ = src.readline();
            match src.readline() {
                None => break,
                Some(_) => src.unread(),
            }
        }
        return Ok(m);
    }
    if main == "message" {
        m.multipart = true;
        m.ctype_is_message = true;
        let start = src.pos;
        let sub = parse_msg(src, depth + 1)?;
        if ct == "message/rfc822" || ct == "message/global" {
            for l in &src.lines[start..src.pos] {
                m.raw.extend_from_slice(l);
            }
            strip_one_eol(&mut m.raw);
        }
        m.parts.push(sub);
        return Ok(m);
    }
    if ct == "multipart/digest" {
        bail!("eml-digest");
    }
    if main == "multipart" {
        let boundary = match m.ct_param("boundary")? {
            Some(b) => b,
            None => bail!("eml-multipart-noboundary"),
        };
        let boundary = super::pystr::rstrip(&unquote(&boundary)).to_string();
        if !boundary.is_ascii() {
            bail!("eml-boundary-nonascii");
        }
        let mut sep = b"--".to_vec();
        sep.extend_from_slice(boundary.as_bytes());
        let mut capturing_preamble = true;
        let mut close_seen = false;
        m.multipart = true;
        loop {
            let line = match src.readline() {
                None => break,
                Some(l) => l,
            };
            match boundary_match(line, &sep) {
                Some(is_end) => {
                    if is_end {
                        close_seen = true;
                        break;
                    }
                    if capturing_preamble {
                        capturing_preamble = false;
                        src.unread();
                        continue;
                    }
                    loop {
                        match src.readline() {
                            Some(l) => {
                                if boundary_match(l, &sep).is_none() {
                                    src.unread();
                                    break;
                                }
                            }
                            None => break,
                        }
                    }
                    src.stack.push(sep.clone());
                    let mut sub = parse_msg(src, depth + 1)?;
                    strip_last(&mut sub);
                    src.stack.pop();
                    m.parts.push(sub);
                }
                None => {
                    if !capturing_preamble {
                        bail!("eml-multipart-state");
                    }
                }
            }
        }
        if capturing_preamble {
            m.multipart = false;
            m.parts.clear();
            return Ok(m);
        }
        if close_seen {
            while src.readline().is_some() {}
        }
        return Ok(m);
    }
    let mut payload = vec![];
    while let Some(l) = src.readline() {
        payload.extend_from_slice(l);
    }
    m.payload = payload;
    Ok(m)
}
pub fn parse(data: &[u8]) -> R<Msg> {
    let mut src = Src { lines: split_lines_keepends(data), pos: 0, stack: vec![] };
    let m = parse_msg(&mut src, 0)?;
    Ok(m)
}
impl Msg {
    pub fn walk<'a>(&'a self, out: &mut Vec<&'a Msg>) {
        out.push(self);
        for p in &self.parts {
            p.walk(out);
        }
    }
}

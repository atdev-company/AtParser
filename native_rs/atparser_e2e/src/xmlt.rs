// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use crate::bail;
use crate::util::R;
use roxmltree::{Document, Node};

pub type N<'a> = Node<'a, 'a>;

pub fn tag_end(b: &[u8], from: usize) -> usize {
    let n = b.len();
    if let Some(o) = memchr::memchr(b'>', &b[from..]) {
        let g = from + o;
        let mut dq = 0usize;
        let mut sq = false;
        for &c in &b[from..g] {
            dq += (c == b'"') as usize;
            sq |= c == b'\'';
        }
        if !sq && dq % 2 == 0 {
            return g;
        }
    }
    let mut j = from;
    let mut q = 0u8;
    while j < n {
        if q != 0 {
            match memchr::memchr(q, &b[j..]) {
                Some(o) => {
                    j += o;
                    q = 0;
                }
                None => return n,
            }
        } else {
            match memchr::memchr3(b'"', b'\'', b'>', &b[j..]) {
                Some(o) => {
                    j += o;
                    let c = b[j];
                    if c == b'>' {
                        return j;
                    }
                    q = c;
                }
                None => return n,
            }
        }
        j += 1;
    }
    n
}

pub fn parse(text: &str) -> R<Document<'_>> {
    let b = text.as_bytes();
    if memchr::memmem::find(b, b"<!").is_some() {
        bail!("xml-markup");
    }
    if let Some(p) = memchr::memmem::find(b, b"<?") {
        if p != 0 || memchr::memmem::find(&b[2..], b"<?").is_some() {
            bail!("xml-pi");
        }
    }
    let d = match Document::parse(text) {
        Ok(d) => d,
        Err(_) => bail!("xml-parse"),
    };
    let nn = d.descendants().count();
    let mut depth: Vec<u16> = vec![0; nn + 1];
    for n in d.descendants() {
        if n.is_element() {
            let dp = match n.parent() {
                Some(p) => depth[p.id().get_usize()],
                None => 0,
            } + 1;
            depth[n.id().get_usize()] = dp;
            if dp > 200 {
                bail!("xml-deep");
            }
        }
    }
    Ok(d)
}
pub fn parse_commented(text: &str) -> R<Document<'_>> {
    if text.contains("<!DOCTYPE") {
        bail!("xml-doctype");
    }
    let b = text.as_bytes();
    let mut depth = 0usize;
    let mut i = 0;
    while let Some(k) = memchr::memchr(b'<', &b[i..]) {
        let at = i + k;
        match b.get(at + 1) {
            Some(b'/') => depth = depth.saturating_sub(1),
            Some(b'!') | Some(b'?') => {}
            _ => {
                let end = memchr::memchr(b'>', &b[at..]).map_or(b.len(), |e| at + e);
                if end == 0 || b.get(end.wrapping_sub(1)) != Some(&b'/') {
                    depth += 1;
                    if depth > 200 {
                        bail!("xml-deep");
                    }
                }
            }
        }
        i = at + 1;
    }
    match Document::parse(text) {
        Ok(d) => Ok(d),
        Err(_) => bail!("xml-parse"),
    }
}
pub fn decode(bytes: &[u8]) -> R<&str> {
    let b = if bytes.starts_with(&[0xEF, 0xBB, 0xBF]) { &bytes[3..] } else { bytes };
    let s = match std::str::from_utf8(b) {
        Ok(s) => s,
        Err(_) => bail!("xml-utf8"),
    };
    if s.starts_with("<?xml") {
        if let Some(e) = s.find("?>") {
            let decl = &s[..e];
            if let Some(k) = decl.find("encoding") {
                let rest = &decl[k + 8..];
                let rest = rest.trim_start().trim_start_matches('=').trim_start();
                let q = rest.chars().next().unwrap_or('"');
                let body: String = rest.chars().skip(1).take_while(|&c| c != q).collect();
                let l = body.to_ascii_lowercase();
                if l != "utf-8" && l != "utf8" {
                    bail!("xml-encoding");
                }
            }
        }
    }
    Ok(s)
}
pub fn ln<'a>(n: N<'a>) -> &'a str {
    n.tag_name().name()
}
pub fn child<'a>(n: Option<N<'a>>, name: &str) -> Option<N<'a>> {
    let n = n?;
    n.children().find(|c| c.is_element() && ln(*c) == name)
}
pub fn children<'a>(n: Option<N<'a>>, name: &str) -> Vec<N<'a>> {
    match n {
        None => vec![],
        Some(n) => n.children().filter(|c| c.is_element() && ln(*c) == name).collect(),
    }
}
pub fn elems<'a>(n: Option<N<'a>>) -> Vec<N<'a>> {
    match n {
        None => vec![],
        Some(n) => n.children().filter(|c| c.is_element()).collect(),
    }
}
pub fn attr<'a>(n: Option<N<'a>>, name: &str) -> Option<&'a str> {
    let n = n?;
    for a in n.attributes() {
        if a.name() == name {
            return Some(a.value());
        }
    }
    None
}
pub fn attr_or<'a>(n: Option<N<'a>>, name: &str, d: &'a str) -> &'a str {
    attr(n, name).unwrap_or(d)
}
pub fn plain_attr<'a>(n: N<'a>, name: &str) -> Option<&'a str> {
    for a in n.attributes() {
        if a.namespace().is_none() && a.name() == name {
            return Some(a.value());
        }
    }
    None
}
pub fn desc<'a>(n: Option<N<'a>>, name: &str) -> Option<N<'a>> {
    let n = n?;
    n.descendants().find(|c| c.is_element() && ln(*c) == name)
}
pub fn iter_named<'a>(n: N<'a>, name: &str) -> Vec<N<'a>> {
    n.descendants().filter(|c| c.is_element() && ln(*c) == name).collect()
}
pub fn text<'a>(n: N<'a>) -> String {
    let mut s = String::new();
    for c in n.children() {
        if c.is_text() {
            s.push_str(c.text().unwrap_or(""));
        } else {
            break;
        }
    }
    s
}
pub fn same(a: N, b: N) -> bool {
    a.id() == b.id()
}

// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use super::rg::*;
use crate::bail;
use crate::structure::re::Mode;
use crate::util::R;

pub(super) fn find_ci(h: &[u8], from: usize, needle: &[u8]) -> Option<usize> {
    if h.len() < needle.len() {
        return None;
    }
    let mut i = from;
    while i + needle.len() <= h.len() {
        if h[i].to_ascii_lowercase() == needle[0] && h[i..i + needle.len()].iter().zip(needle).all(|(a, b)| a.to_ascii_lowercase() == *b) {
            return Some(i);
        }
        i += 1;
    }
    None
}
fn line_starts(t: &str) -> impl Iterator<Item = usize> + '_ {
    let b = t.as_bytes();
    std::iter::once(0usize).chain(b.iter().enumerate().filter(|(_, &c)| c == b'\n').map(|(i, _)| i + 1)).filter(move |&p| p <= b.len())
}
fn fence_blocks(t: &str) -> Vec<(usize, usize)> {
    let b = t.as_bytes();
    let is_fence_line = |p: usize| -> Option<usize> {
        let mut q = p;
        while q < b.len() && (b[q] == b' ' || b[q] == b'\t') {
            q += 1;
        }
        if q + 3 <= b.len() && (&b[q..q + 3] == b"```" || &b[q..q + 3] == b"~~~") {
            Some(q + 3)
        } else {
            None
        }
    };
    let starts: Vec<usize> = line_starts(t).collect();
    let mut out = vec![];
    let mut i = 0;
    while i < starts.len() {
        if is_fence_line(starts[i]).is_some() {
            let mut j = i + 1;
            while j < starts.len() && is_fence_line(starts[j]).is_none() {
                j += 1;
            }
            if j >= starts.len() {
                break;
            }
            let end = match b[starts[j]..].iter().position(|&c| c == b'\n') {
                Some(p) => starts[j] + p,
                None => b.len(),
            };
            out.push((starts[i], end));
            let mut k = j + 1;
            while k < starts.len() && starts[k] < end {
                k += 1;
            }
            i = k;
            continue;
        }
        i += 1;
    }
    out
}
fn is_w(c: char) -> bool {
    crate::pyuni::isalnum(c) || c == '_'
}

pub fn compact(txt: &str) -> R<String> {
    if find_ci(txt.as_bytes(), 0, b"<table").is_none() {
        return Ok(txt.to_string());
    }
    let fb = fence_blocks(txt);
    let mut out = String::with_capacity(txt.len());
    let mut pos = 0usize;
    for (a, b) in fb {
        out.push_str(&parts(&txt[pos..a])?);
        out.push_str(&txt[a..b]);
        pos = b;
    }
    out.push_str(&parts(&txt[pos..])?);
    Ok(out)
}
fn parts(t: &str) -> R<String> {
    let b = t.as_bytes();
    if find_ci(b, 0, b"<table").is_none() {
        return Ok(t.to_string());
    }
    let mut out = String::with_capacity(t.len());
    let mut last = 0usize;
    let mut i = 0usize;
    let starts: Vec<usize> = line_starts(t).collect();
    while i < starts.len() {
        let p = starts[i];
        if p < last {
            i += 1;
            continue;
        }
        if p + 6 <= b.len() && find_ci(&b[p..p + 6], 0, b"<table") == Some(0) {
            let after = &t[p + 6..];
            let ok_b = match after.chars().next() {
                None => true,
                Some(c) => !is_w(c),
            };
            if ok_b {
                if let Some(gt) = b[p + 6..].iter().position(|&c| c == b'>') {
                    let body = p + 6 + gt + 1;
                    let mut q = body;
                    let mut m_end = None;
                    while let Some(r) = find_ci(b, q, b"</table>") {
                        let mut e = r + 8;
                        while e < b.len() && (b[e] == b' ' || b[e] == b'\t') {
                            e += 1;
                        }
                        if e == b.len() || b[e] == b'\n' {
                            m_end = Some(e);
                            break;
                        }
                        q = r + 1;
                    }
                    if let Some(e) = m_end {
                        out.push_str(&t[last..p]);
                        out.push_str(&fix(&t[p..e])?);
                        last = e;
                        i += 1;
                        continue;
                    }
                }
            }
        }
        i += 1;
    }
    out.push_str(&t[last..]);
    Ok(out)
}

#[derive(Default)]
struct P {
    rows: Vec<Vec<String>>,
    row: Option<Vec<String>>,
    cell: Option<String>,
    attrs: String,
    depth: i64,
    bad: bool,
    href: Option<String>,
    text: String,
}
enum Pe {
    Err,
}
impl P {
    fn start(&mut self, tag: &str, a: &[(String, Option<String>)]) -> R<()> {
        let get = |k: &str| -> Option<&Option<String>> { a.iter().rev().find(|x| x.0 == k).map(|x| &x.1) };
        match tag {
            "table" => {
                self.depth += 1;
                if self.depth > 1 {
                    self.bad = true;
                }
            }
            "tr" => self.row = Some(vec![]),
            "td" | "th" => {
                if self.row.is_none() {
                    self.bad = true;
                    return Ok(());
                }
                self.cell = Some(String::new());
                let mut at = String::new();
                for k in ["rowspan", "colspan"] {
                    if let Some(v) = get(k) {
                        let v = v.clone().unwrap_or_default();
                        if v.contains('&') {
                            bail!("md table: entity in span attribute");
                        }
                        let re = get_rx(r"\d+")?;
                        let ch = chars(&v);
                        if exec(&re, &ch, 0, Mode::Full, false)?.is_some() {
                            at.push_str(&format!(" {}=\"{}\"", k, v));
                        }
                    }
                }
                self.attrs = at;
            }
            _ => {
                if self.cell.is_some() {
                    match tag {
                        "a" => {
                            if let Some(Some(h)) = get("href") {
                                if !h.is_empty() {
                                    if h.contains('&') {
                                        bail!("md table: entity in href");
                                    }
                                    self.href = Some(h.clone());
                                    self.cell.as_mut().unwrap().push('[');
                                }
                            }
                        }
                        "br" => self.cell.as_mut().unwrap().push_str("<br>"),
                        "img" => self.cell.as_mut().unwrap().push_str(&self.text),
                        "sub" => self.cell.as_mut().unwrap().push_str("<sub>"),
                        "sup" => self.cell.as_mut().unwrap().push_str("<sup>"),
                        _ if a.is_empty() && !super::INLINE.contains(&tag) && !super::VOID.contains(&tag) && !tag.contains('-') => self.cell.as_mut().unwrap().push_str(&super::lt(&self.text)),
                        "code" => self.cell.as_mut().unwrap().push('`'),
                        _ if BLOCKS.contains(&tag) => self.cell.as_mut().unwrap().push('\x01'),
                        "strong" | "b" => self.cell.as_mut().unwrap().push_str("**"),
                        "em" | "i" => self.cell.as_mut().unwrap().push('_'),
                        _ => {}
                    }
                }
            }
        }
        Ok(())
    }
    fn end(&mut self, tag: &str) -> Result<(), Pe> {
        if (tag == "td" || tag == "th") && self.cell.is_some() {
            let c = self.cell.take().unwrap();
            let mut t = pstrip(&ws1(&c).map_err(|_| Pe::Err)?).to_string();
            if t.contains('\x01') {
                t = t.split('\x01').map(pstrip).filter(|x| !x.is_empty()).collect::<Vec<_>>().join("<br>");
            }
            match self.row.as_mut() {
                Some(r) => r.push(format!("<td{}>{}</td>", self.attrs, t)),
                None => return Err(Pe::Err),
            }
        } else if tag == "tr" && self.row.is_some() {
            let r = self.row.take().unwrap();
            self.rows.push(r);
        } else if let Some(c) = self.cell.as_mut() {
            match tag {
                "a" => {
                    if let Some(h) = self.href.take() {
                        c.push_str(&format!("]({})", h));
                    }
                }
                "code" => c.push('`'),
                "strong" | "b" => c.push_str("**"),
                "em" | "i" => c.push('_'),
                "sub" => c.push_str("</sub>"),
                "sup" => c.push_str("</sup>"),
                _ if BLOCKS.contains(&tag) => c.push('\x01'),
                _ => {}
            }
        }
        if tag == "table" {
            self.depth -= 1;
        }
        Ok(())
    }
    fn data(&mut self, d: &str) {
        if let Some(c) = self.cell.as_mut() {
            c.push_str(&d.replace('<', "&lt;"));
        }
    }
}
const BLOCKS: &[&str] = &["p", "div", "ul", "ol", "li", "dl", "dt", "dd", "h1", "h2", "h3", "h4", "h5", "h6", "blockquote", "pre", "figure"];
fn get_rx(p: &'static str) -> R<std::rc::Rc<crate::structure::re::Regex>> {
    get(p, 0)
}
fn ws1(s: &str) -> R<String> {
    let re = get(r"\s+", 0)?;
    sub_const(&re, s, " ")
}

fn fix(raw: &str) -> R<String> {
    let rb = raw.as_bytes();
    let mut n = 0;
    let mut f = 0;
    while let Some(p) = find_ci(rb, f, b"<table") {
        n += 1;
        f = p + 1;
    }
    if n != 1 {
        return Ok(raw.to_string());
    }
    let mut p = P::default();
    let fixed = stray_amp(raw)?;
    match feed(&mut p, &fixed)? {
        Ok(()) => {}
        Err(Pe::Err) => return Ok(raw.to_string()),
    }
    if p.bad || p.rows.is_empty() || p.cell.is_some() || p.row.is_some() || p.rows.iter().any(|r| r.iter().any(|c| c.contains("{{") || c.contains("{%"))) {
        return Ok(raw.to_string());
    }
    let mut s = String::from("<table>\n");
    for (i, r) in p.rows.iter().enumerate() {
        if i > 0 {
            s.push('\n');
        }
        s.push_str("<tr>");
        for c in r {
            s.push_str(c);
        }
        s.push_str("</tr>");
    }
    s.push_str("\n</table>");
    Ok(s)
}
fn stray_amp(raw: &str) -> R<std::borrow::Cow<'_, str>> {
    if !raw.contains('&') {
        return Ok(raw.into());
    }
    let re = get(r"&(?=[A-Za-z#])(?!(?:[A-Za-z][A-Za-z0-9]*|#[0-9]+|#[xX][0-9A-Fa-f]+);)", 0)?;
    Ok(sub_const(&re, raw, "&amp;")?.into())
}
fn wsl(raw: &str, k: usize) -> usize {
    let b = raw.as_bytes();
    if k >= b.len() {
        return 0;
    }
    if b[k] < 0x80 {
        return if matches!(b[k], b' ' | b'\t' | b'\n' | b'\r' | 0x0b | 0x0c | 0x1c..=0x1f) { 1 } else { 0 };
    }
    match raw[k..].chars().next() {
        Some(c) if crate::util::is_space(c) => c.len_utf8(),
        _ => 0,
    }
}
fn is_hws(c: u8) -> bool {
    matches!(c, b' ' | b'\t' | b'\n' | b'\r' | 0x0c | 0x0b)
}
fn feed(p: &mut P, raw: &str) -> R<Result<(), Pe>> {
    let b = raw.as_bytes();
    let n = b.len();
    let mut i = 0usize;
    while i < n {
        let j = b[i..].iter().position(|&c| c == b'<' || c == b'&').map_or(n, |q| i + q);
        if i < j {
            p.data(&raw[i..j]);
        }
        i = j;
        if i >= n {
            break;
        }
        if b[i] == b'<' {
            if i + 1 < n && b[i + 1].is_ascii_alphabetic() {
                let mut k = i + 1;
                while k < n && !matches!(b[k], b' ' | b'\t' | b'\n' | b'\r' | 0x0c | b'>' | b'/' | 0) {
                    k += 1;
                }
                let tag = raw[i + 1..k].to_ascii_lowercase();
                if k >= n {
                    bail!("md table: unterminated tag name");
                }

                if tag == "script" || tag == "style" {
                    bail!("md table: cdata element");
                }
                let mut attrs: Vec<(String, Option<String>)> = vec![];
                let startend;
                loop {
                    loop {
                        let w = wsl(raw, k);
                        if w == 0 {
                            break;
                        }
                        k += w;
                    }
                    if k >= n {
                        bail!("md table: unterminated tag");
                    }
                    if b[k] == b'>' {
                        k += 1;
                        startend = false;
                        break;
                    }
                    if b[k] == b'/' {
                        if k + 1 < n && b[k + 1] == b'>' {
                            k += 2;
                            startend = true;
                            break;
                        }
                        k += 1;
                        continue;
                    }
                    if b[k] == b'=' {
                        bail!("md table: attribute name");
                    }
                    let s0 = k;
                    k += raw[k..].chars().next().map_or(1, |c| c.len_utf8());
                    while k < n && wsl(raw, k) == 0 && !matches!(b[k], b'/' | b'=' | b'>') {
                        k += raw[k..].chars().next().map_or(1, |c| c.len_utf8());
                    }
                    let name = raw[s0..k].to_ascii_lowercase();
                    let mut m = k;
                    loop {
                        let w = wsl(raw, m);
                        if w == 0 {
                            break;
                        }
                        m += w;
                    }
                    let mut val: Option<String> = None;
                    if m < n && b[m] == b'=' {
                        m += 1;
                        if m < n && b[m] == b'=' {
                            bail!("md table: ==");
                        }
                        loop {
                            let w = wsl(raw, m);
                            if w == 0 {
                                break;
                            }
                            m += w;
                        }
                        if m >= n {
                            bail!("md table: eof in attribute");
                        }
                        let q = b[m];
                        if q == b'"' || q == b'\'' {
                            let e = match b[m + 1..].iter().position(|&c| c == q) {
                                Some(e) => m + 1 + e,
                                None => bail!("md table: unterminated quote"),
                            };
                            val = Some(raw[m + 1..e].to_string());
                            k = e + 1;
                        } else {
                            let s1 = m;
                            while m < n && b[m] != b'>' && wsl(raw, m) == 0 {
                                m += raw[m..].chars().next().map_or(1, |c| c.len_utf8());
                            }
                            val = Some(raw[s1..m].to_string());
                            k = m;
                        }
                        if let Some(v) = &val {
                            if v.contains('&') && matches!(name.as_str(), "href" | "rowspan" | "colspan") {
                                bail!("md table: entity in attribute");
                            }
                        }
                    }
                    attrs.push((name, val));
                }
                p.text = raw[i..k].to_string();
                p.start(&tag, &attrs)?;
                if startend {
                    if let Err(e) = p.end(&tag) {
                        return Ok(Err(e));
                    }
                }
                i = k;
            } else if i + 2 < n && b[i + 1] == b'/' && b[i + 2].is_ascii_alphabetic() {
                let mut k = i + 2;
                while k < n && (b[k].is_ascii_alphanumeric() || matches!(b[k], b'-' | b'.' | b':' | b'_')) {
                    k += 1;
                }
                let tag = raw[i + 2..k].to_ascii_lowercase();
                loop {
                    let w = wsl(raw, k);
                    if w == 0 {
                        break;
                    }
                    k += w;
                }
                if k >= n || b[k] != b'>' {
                    bail!("md table: odd end tag");
                }
                if let Err(e) = p.end(&tag) {
                    return Ok(Err(e));
                }
                i = k + 1;
            } else if raw[i..].starts_with("</") {
                if raw[i..].starts_with("</>") {
                    i += 3;
                } else {
                    match b[i + 2..].iter().position(|&c| c == b'>') {
                        Some(q) => i = i + 2 + q + 1,
                        None => bail!("md table: unterminated end tag"),
                    }
                }
            } else if raw[i..].starts_with("<!--") {
                let mut k = i + 4;
                let mut end = None;
                while k + 1 < n {
                    if b[k] == b'-' && b[k + 1] == b'-' {
                        let mut m = k + 2;
                        while m < n && is_hws(b[m]) {
                            m += 1;
                        }
                        if m < n && b[m] >= 0x80 {
                            bail!("md table: non-ascii after comment dashes");
                        }
                        if m < n && b[m] == b'>' {
                            end = Some(m + 1);
                            break;
                        }
                    }
                    k += 1;
                }
                match end {
                    Some(e) => i = e,
                    None => bail!("md table: unterminated comment"),
                }
            } else if raw[i..].starts_with("<?") {
                match b[i + 2..].iter().position(|&c| c == b'>') {
                    Some(q) => i = i + 2 + q + 1,
                    None => bail!("md table: unterminated pi"),
                }
            } else if raw[i..].starts_with("<![") {
                bail!("md table: marked section");
            } else if raw[i..].starts_with("<!") {
                let is_doctype = raw.len() >= i + 9 && raw[i..i + 9].eq_ignore_ascii_case("<!doctype");
                let from = if is_doctype { i + 9 } else { i + 2 };
                match b[from..].iter().position(|&c| c == b'>') {
                    Some(q) => i = from + q + 1,
                    None => bail!("md table: unterminated declaration"),
                }
            } else if i + 1 < n {
                p.data("<");
                i += 1;
            } else {
                bail!("md table: lone <");
            }
        } else {
            if i + 1 < n && b[i + 1] == b'#' {
                let mut k = i + 2;
                let hex = k < n && (b[k] == b'x' || b[k] == b'X');
                if hex {
                    k += 1;
                }
                let s0 = k;
                while k < n && (if hex { b[k].is_ascii_hexdigit() } else { b[k].is_ascii_digit() }) {
                    k += 1;
                }
                if k == s0 || k >= n || b[k].is_ascii_hexdigit() {
                    bail!("md table: charref form");
                }
                let name = &raw[i + 2..k];
                p.data_ref("&#", name);
                i = if b[k] == b';' { k + 1 } else { k };
            } else if i + 1 < n && b[i + 1].is_ascii_alphabetic() {
                let mut k = i + 1;
                while k < n && (b[k].is_ascii_alphanumeric() || b[k] == b'-' || b[k] == b'.') {
                    k += 1;
                }
                if k >= n {
                    bail!("md table: entity at end");
                }
                let name = &raw[i + 1..k];
                p.data_ref("&", name);
                i = if b[k] == b';' { k + 1 } else { k };
            } else if i + 1 < n {
                p.data("&");
                i += 1;
            } else {
                bail!("md table: lone &");
            }
        }
    }
    Ok(Ok(()))
}
impl P {
    fn data_ref(&mut self, pre: &str, name: &str) {
        if let Some(c) = self.cell.as_mut() {
            c.push_str(pre);
            c.push_str(name);
            c.push(';');
        }
    }
}

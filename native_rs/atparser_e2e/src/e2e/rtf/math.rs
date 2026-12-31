// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use super::codec;
use super::omml::Om;
use crate::bail;
use crate::util::R;
use memchr::memmem;

fn digits_at(d: &[u8], i: usize) -> usize {
    let mut j = i;
    while j < d.len() && d[j].is_ascii_digit() {
        j += 1;
    }
    j
}
fn pint(b: &[u8]) -> R<i64> {
    if b.len() > 17 {
        bail!("rtf: huge number");
    }
    Ok(b.iter().fold(0i64, |a, &c| a * 10 + (c - b'0') as i64))
}

enum Kid {
    S(String),
    G(Group),
}
struct Group {
    name: Option<String>,
    kids: Vec<Kid>,
}
fn cs_name(n: i64) -> Option<&'static str> {
    Some(match n {
        161 => "cp1253",
        162 => "cp1254",
        163 => "cp1258",
        177 => "cp1255",
        178 => "cp1256",
        186 => "cp1257",
        204 => "cp1251",
        238 => "cp1250",
        222 => "cp874",
        128 => "cp932",
        129 => "cp949",
        134 => "cp936",
        136 => "cp950",
        _ => return None,
    })
}
fn font_cps(d: &[u8]) -> R<Vec<(i64, &'static str)>> {
    let f = &d[..d.len().min(200000)];
    let mut out: Vec<(i64, &'static str)> = vec![];
    let mut last = 0usize;
    for p in memmem::find_iter(f, b"\\f") {
        if p < last {
            continue;
        }
        let de = digits_at(f, p + 2);
        if de == p + 2 {
            continue;
        }
        let mut q = de;
        let mut found = None;
        while q < f.len() {
            if f[q..].starts_with(b"\\fcharset") {
                let ce = digits_at(f, q + 9);
                if ce > q + 9 {
                    found = Some((q + 9, ce));
                    break;
                }
            }
            if matches!(f[q], b'{' | b'}' | b';') {
                break;
            }
            q += 1;
        }
        if let Some((cs, ce)) = found {
            last = ce;
            let fnum = pint(&f[p + 2..de])?;
            if let Some(nm) = cs_name(pint(&f[cs..ce])?) {
                if let Some(e) = out.iter_mut().find(|e| e.0 == fnum) {
                    e.1 = nm;
                } else {
                    out.push((fnum, nm));
                }
            }
        }
    }
    Ok(out)
}

/// (position, N): the \ucN in force from each position on. N is scoped by group.
pub fn uc_index(d: &[u8]) -> Vec<(usize, i64)> {
    let mut idx: Vec<(usize, i64)> = vec![(0, 1)];
    if memmem::find(d, b"\\uc").is_none() {
        return idx;
    }
    let (mut cur, mut stack) = (1i64, Vec::new());
    let n = d.len();
    let mut i = 0;
    while i < n {
        match d[i] {
            b'\\' => {
                let mut e = i + 3;
                while e < n && e < i + 8 && d[e].is_ascii_digit() {
                    e += 1;
                }
                if d[i..].starts_with(b"\\uc") && e > i + 3 {
                    cur = d[i + 3..e].iter().fold(0, |a, &c| a * 10 + i64::from(c - b'0'));
                    i = e;
                } else {
                    i += 2;
                    continue;
                }
            }
            b'{' => {
                stack.push(cur);
                i += 1;
                continue;
            }
            b'}' => {
                cur = stack.pop().unwrap_or(1);
                i += 1;
            }
            _ => {
                i += 1;
                continue;
            }
        }
        if idx.last().map_or(true, |x| x.1 != cur) {
            idx.push((i, cur));
        }
    }
    idx
}

pub fn uc_at(idx: &[(usize, i64)], p: usize) -> i64 {
    idx[idx.partition_point(|x| x.0 <= p).saturating_sub(1)].1
}

fn parse(d: &[u8], i: usize, fcp: &[(i64, &'static str)], cur0: Option<i64>, depth: usize, uc0: i64) -> R<(Group, usize)> {
    if depth > 400 {
        bail!("rtf: math depth");
    }
    let mut kids: Vec<Kid> = vec![];
    let mut name: Option<String> = None;
    let mut j = i + 1;
    let mut uskip = 0i64;
    let mut uc = uc0;
    let mut cur = cur0;
    let n = d.len();
    while j < n {
        let c = d[j];
        let start = j;
        if c == b'\\' {
            let c1 = d.get(j + 1).copied();
            if c1 == Some(b'u') {
                let mut x = j + 2;
                if x < n && d[x] == b'-' {
                    x += 1;
                }
                let e = digits_at(d, x);
                if e > x {
                    let mag = pint(&d[x..e])?;
                    let v = if d[j + 2] == b'-' { -mag } else { mag };
                    let cp = v.rem_euclid(65536) as u32;
                    j = e;
                    if j < n && d[j] == b' ' {
                        j += 1;
                    }
                    match char::from_u32(cp) {
                        Some(ch) => kids.push(Kid::S(ch.to_string())),
                        None => bail!("rtf: math surrogate"),
                    }
                    uskip = uc;
                    continue;
                }
            }
            if c1 == Some(b'\'') && j + 3 < n && d[j + 2].is_ascii_hexdigit() && d[j + 3].is_ascii_hexdigit() {
                let h = |c: u8| match c {
                    b'0'..=b'9' => c - b'0',
                    b'a'..=b'f' => c - b'a' + 10,
                    _ => c - b'A' + 10,
                };
                let v = (h(d[j + 2]) << 4) | h(d[j + 3]);
                j += 4;
                if uskip > 0 {
                    uskip -= 1;
                } else {
                    let nm = cur.and_then(|c| fcp.iter().find(|e| e.0 == c)).map(|e| e.1).unwrap_or("cp1252");
                    let mut t = String::new();
                    if codec::decode(codec::lookup(nm), &[v], &mut t).is_ok() {
                        kids.push(Kid::S(t));
                    } else {
                        kids.push(Kid::S((v as char).to_string()));
                    }
                }
                continue;
            }
            match c1 {
                Some(l) if l.is_ascii_alphabetic() => {
                    let mut e = j + 2;
                    while e < n && d[e].is_ascii_alphabetic() {
                        e += 1;
                    }
                    let w = &d[j + 1..e];
                    let mut k = e;
                    if k < n && d[k] == b'-' {
                        k += 1;
                    }
                    let de = digits_at(d, k);
                    let mut num = None;
                    if de > k {
                        let mag = pint(&d[k..de])?;
                        num = Some(if d[e] == b'-' { -mag } else { mag });
                        e = de;
                    }
                    if e < n && d[e] == b' ' {
                        e += 1;
                    }
                    j = e;
                    if w == b"f" && num.is_some() {
                        cur = num;
                    }
                    if w == b"uc" && num.is_some() {
                        uc = num.unwrap_or(1);
                    } else if name.is_none() {
                        name = Some(String::from_utf8_lossy(w).into_owned());
                    }
                }
                Some(s) if s != b'\n' => {
                    j += 2;
                    if s == b'*' {
                        continue;
                    }
                    kids.push(Kid::S((s as char).to_string()));
                }
                _ => {
                    j += 1;
                }
            }
            continue;
        }
        if c == b'{' {
            let (g, e) = parse(d, start, fcp, cur, depth + 1, uc)?;
            kids.push(Kid::G(g));
            uskip = 0;
            j = e;
            continue;
        }
        if c == b'}' {
            return Ok((Group { name, kids }, j + 1));
        }
        if c == b'\r' || c == b'\n' {
            while j < n && (d[j] == b'\r' || d[j] == b'\n') {
                j += 1;
            }
            continue;
        }
        let mut e = j;
        while e < n && !matches!(d[e], b'\\' | b'{' | b'}' | b'\r' | b'\n') {
            e += 1;
        }
        let mut t = &d[j..e];
        if uskip > 0 {
            let k = (uskip as usize).min(t.len());
            t = &t[k..];
            uskip -= k as i64;
        }
        kids.push(Kid::S(t.iter().map(|&b| b as char).collect()));
        j = e;
    }
    Ok((Group { name, kids }, j))
}

struct El {
    tag: String,
    val: Option<String>,
    text: Option<String>,
    kids: Vec<El>,
}
const VALPROPS: &[&str] = &["chr", "begChr", "endChr", "sepChr", "type", "degHide", "limLoc", "subHide", "supHide", "pos", "vertJc", "grow", "noBar", "opEmu", "diff", "aln", "brk", "sty", "scr", "lit", "nor"];
struct Xb {
    bad: bool,
}
impl Xb {
    fn chk(&mut self, s: &str) {
        if s.chars().any(|c| (c as u32) < 0x20 && !matches!(c, '\t' | '\n' | '\r') || c == '\u{fffe}' || c == '\u{ffff}') {
            self.bad = true;
        }
    }
}
fn strs(g: &Group) -> String {
    let mut s = String::new();
    for k in &g.kids {
        if let Kid::S(x) = k {
            s.push_str(x);
        }
    }
    s
}
fn xml(x: &mut Xb, g: &Group, parent: &mut El, parent_is_root: bool) {
    let name = g.name.as_deref();
    if name == Some("mmathPict") {
        return;
    }
    if name.map_or(true, |n| !n.starts_with('m')) {
        let txt = strs(g);
        let t = crate::util::strip(&txt);
        if !t.is_empty() && !parent_is_root && !matches!(parent.tag.as_str(), "r" | "t") {
            x.chk(t);
            parent.kids.push(El { tag: "r".into(), val: None, text: None, kids: vec![El { tag: "t".into(), val: None, text: Some(t.to_string()), kids: vec![] }] });
        }
        for k in &g.kids {
            if let Kid::G(sub) = k {
                xml(x, sub, parent, parent_is_root);
            }
        }
        return;
    }
    let name = name.unwrap();
    let tag: String = if name.chars().count() > 1 {
        let mut cs = name.chars();
        cs.next();
        let c1 = cs.next().unwrap();
        format!("{}{}", c1.to_lowercase(), cs.as_str())
    } else {
        name.to_string()
    };
    if VALPROPS.contains(&tag.as_str()) {
        let v = strs(g);
        x.chk(&v);
        parent.kids.push(El { tag, val: Some(v), text: None, kids: vec![] });
        return;
    }
    let mut el = El { tag: tag.clone(), val: None, text: None, kids: vec![] };
    if tag == "r" {
        let t = strs(g);
        x.chk(&t);
        el.kids.push(El { tag: "t".into(), val: None, text: Some(t), kids: vec![] });
    }
    for k in &g.kids {
        if let Kid::G(sub) = k {
            xml(x, sub, &mut el, false);
        }
    }
    parent.kids.push(el);
}
fn esc(o: &mut String, s: &str, attr: bool) {
    for c in s.chars() {
        match c {
            '&' => o.push_str("&amp;"),
            '<' => o.push_str("&lt;"),
            '>' => o.push_str("&gt;"),
            '"' if attr => o.push_str("&quot;"),
            '\r' => o.push_str("&#13;"),
            '\n' if attr => o.push_str("&#10;"),
            '\t' if attr => o.push_str("&#9;"),
            c => o.push(c),
        }
    }
}
fn ser(e: &El, o: &mut String) {
    o.push_str("<m:");
    o.push_str(&e.tag);
    if let Some(v) = &e.val {
        o.push_str(" m:val=\"");
        esc(o, v, true);
        o.push('"');
    }
    o.push('>');
    if let Some(t) = &e.text {
        esc(o, t, false);
    }
    for k in &e.kids {
        ser(k, o);
    }
    o.push_str("</m:");
    o.push_str(&e.tag);
    o.push('>');
}

fn mmath_to_latex(group: &[u8], fcp: &[(i64, &'static str)], om: &Om, uc: i64) -> R<String> {
    let (g, _) = parse(group, 0, fcp, None, 0, uc)?;
    let mut x = Xb { bad: false };
    let mut root = El { tag: "root".into(), val: None, text: None, kids: vec![] };
    for k in &g.kids {
        if let Kid::G(sub) = k {
            if matches!(sub.name.as_deref(), Some("moMath") | Some("moMathPara")) {
                xml(&mut x, sub, &mut root, true);
            }
        }
    }
    if x.bad {
        return Ok(String::new());
    }
    let mut s = String::from("<m:root xmlns:m=\"http://schemas.openxmlformats.org/officeDocument/2006/math\">");
    for k in &root.kids {
        ser(k, &mut s);
    }
    s.push_str("</m:root>");
    let doc = match roxmltree::Document::parse(&s) {
        Ok(d) => d,
        Err(_) => bail!("rtf: math xml"),
    };
    let mut parts: Vec<String> = vec![];
    for c in doc.root_element().children().filter(|n| n.is_element()) {
        parts.push(om.latex(c)?);
    }
    Ok(crate::util::strip(&parts.join(" ")).to_string())
}

pub fn replace_mmath(data: &[u8], om: &Om) -> R<(Vec<u8>, Vec<String>)> {
    let mut out: Vec<u8> = Vec::with_capacity(data.len());
    let mut eqs: Vec<String> = vec![];
    let fcp = font_cps(data)?;
    let ucs = uc_index(data);
    let mut i = 0usize;
    loop {
        let k = match memmem::find(&data[i..], b"{\\mmath") {
            Some(x) => i + x,
            None => {
                out.extend_from_slice(&data[i..]);
                break;
            }
        };
        if data.get(k + 7).map_or(false, |c| c.is_ascii_alphabetic()) {
            out.extend_from_slice(&data[i..k + 7]);
            i = k + 7;
            continue;
        }
        let uc = uc_at(&ucs, k);
        let (_, end) = parse(data, k, &fcp, None, 0, uc)?;
        let eq = mmath_to_latex(&data[k..end], &fcp, om, uc)?;
        eqs.push(eq);
        out.extend_from_slice(&data[i..k]);
        out.extend_from_slice(format!("{{\\*\\atparsereq{}}}", eqs.len() - 1).as_bytes());
        i = end;
    }
    Ok((out, eqs))
}

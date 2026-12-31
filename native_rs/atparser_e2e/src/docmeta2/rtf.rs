// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use crate::e2e::rtf::math::{uc_at, uc_index};
use super::codecs;
use super::dm::*;
use crate::bail;
use crate::util::Bail;

#[derive(Clone, Copy, PartialEq, Debug)]
enum Cp {
    C1252,
    C949,
    Utf8,
    Ascii,
    Latin1,
    Other,
}
fn cp_of_number(n: i64) -> Option<Cp> {
    Some(match n {
        1252 => Cp::C1252,
        949 | 51949 => Cp::C949,
        65001 => Cp::Utf8,
        20127 => Cp::Ascii,
        28591 => Cp::Latin1,
        1200 | 1201 | 10000 => return None,
        _ => Cp::Other,
    })
}
fn decode_strict(cp: Cp, b: &[u8]) -> Option<String> {
    match cp {
        Cp::C1252 => codecs::cp1252(b),
        Cp::C949 => codecs::cp949(b),
        Cp::Utf8 => std::str::from_utf8(b).ok().map(|s| s.to_string()),
        Cp::Ascii => {
            if b.is_ascii() {
                Some(String::from_utf8_lossy(b).into_owned())
            } else {
                None
            }
        }
        Cp::Latin1 => Some(codecs::latin1(b)),
        Cp::Other => {
            if b.is_ascii() {
                Some(String::from_utf8_lossy(b).into_owned())
            } else {
                None
            }
        }
    }
}
fn cp1252_replace(b: &[u8]) -> String {
    let mut s = String::new();
    for &c in b {
        match codecs::cp1252(&[c]) {
            Some(x) => s.push_str(&x),
            None => s.push('\u{fffd}'),
        }
    }
    s
}
fn groups_end(data: &[u8], start: usize) -> usize {
    let (mut depth, mut i, n) = (0i64, start, data.len());
    while i < n {
        let c = data[i];
        if c == b'\\' {
            i += 2;
            continue;
        }
        if c == b'{' {
            depth += 1;
        } else if c == b'}' {
            depth -= 1;
            if depth == 0 {
                return i;
            }
        }
        i += 1;
    }
    n
}
fn find(h: &[u8], from: usize, pat: &[u8]) -> Option<usize> {
    if from > h.len() {
        return None;
    }
    h[from..].windows(pat.len()).position(|w| w == pat).map(|p| p + from)
}
fn digits(b: &[u8], i: usize) -> usize {
    let mut j = i;
    while j < b.len() && b[j].is_ascii_digit() {
        j += 1;
    }
    j
}
fn parse_i(b: &[u8]) -> R<i64> {
    std::str::from_utf8(b).unwrap().parse::<i64>().map_err(|_| Bail("rtf-int".into()))
}
fn fonts_of(data: &[u8], cpd: Cp) -> R<Vec<(i64, Cp)>> {
    let head = &data[..data.len().min(200000)];
    let mut m = None;
    let mut i = 0;
    while let Some(p) = find(head, i, b"{\\") {
        let mut q = p + 2;
        if q < head.len() && head[q] == b'*' {
            q += 1;
        }
        if q < head.len() && head[q] == b'\\' {
            q += 1;
        }
        if head[q.min(head.len())..].starts_with(b"fonttbl") {
            m = Some(p);
            break;
        }
        i = p + 1;
    }
    let st = match m {
        Some(s) => s,
        None => return Ok(vec![]),
    };
    let end = groups_end(data, st);
    let seg = &data[st..end.min(data.len())];
    let mut out: Vec<(i64, Cp)> = vec![];
    let mut i = 0;
    while let Some(p) = find(seg, i, b"\\f") {
        let d0 = p + 2;
        let d1 = digits(seg, d0);
        if d1 == d0 {
            i = p + 1;
            continue;
        }
        let mut j = d1;
        let mut got = None;
        while j <= seg.len() {
            if seg[j..].starts_with(b"\\fcharset") {
                let e = digits(seg, j + 9);
                if e > j + 9 {
                    got = Some((j, e));
                    break;
                }
            }
            if j >= seg.len() || matches!(seg[j], b';' | b'{' | b'}') {
                break;
            }
            j += 1;
        }
        match got {
            Some((j, e)) => {
                let fnum = parse_i(&seg[d0..d1])?;
                let cs = parse_i(&seg[j + 9..e])?;
                let cp = match cs {
                    0 => Cp::C1252,
                    129 => Cp::C949,
                    128 | 130 | 134 | 136 | 161 | 162 | 163 | 177 | 178 | 186 | 204 | 222 | 238 | 77 => Cp::Other,
                    _ => cpd,
                };
                match out.iter_mut().find(|x| x.0 == fnum) {
                    Some(x) => x.1 = cp,
                    None => out.push((fnum, cp)),
                }
                i = e;
            }
            None => i = p + 1,
        }
    }
    Ok(out)
}
enum Tok<'a> {
    Word(String, Option<i64>),
    Hex(u8),
    Sym(u8),
    Brace(bool),
    Text(&'a [u8]),
    Nl,
}
fn tokens(c: &[u8]) -> R<Vec<Tok<'_>>> {
    let n = c.len();
    let mut out = vec![];
    let mut i = 0;
    while i < n {
        let b = c[i];
        if b == b'\\' {
            let mut j = i + 1;
            while j < n && c[j].is_ascii_alphabetic() && j - (i + 1) < 32 {
                j += 1;
            }
            if j > i + 1 {
                let w = String::from_utf8_lossy(&c[i + 1..j]).into_owned();
                let mut k = j;
                let mut num = None;
                let neg = k < n && c[k] == b'-';
                let ds = if neg { k + 1 } else { k };
                let mut de = ds;
                while de < n && c[de].is_ascii_digit() && de - ds < 10 {
                    de += 1;
                }
                if de > ds {
                    let v = parse_i(&c[ds..de])?;
                    num = Some(if neg { -v } else { v });
                    k = de;
                }
                if k < n && c[k] == b' ' {
                    k += 1;
                }
                out.push(Tok::Word(w, num));
                i = k;
                continue;
            }
            if i + 3 < n + 0 && c[i + 1] == b'\'' && c[i + 2].is_ascii_hexdigit() && c[i + 3].is_ascii_hexdigit() {
                let h = std::str::from_utf8(&c[i + 2..i + 4]).unwrap();
                out.push(Tok::Hex(u8::from_str_radix(h, 16).unwrap()));
                i += 4;
                continue;
            }
            if i + 1 < n {
                out.push(Tok::Sym(c[i + 1]));
                i += 2;
                continue;
            }
            i += 1;
            continue;
        }
        if b == b'{' || b == b'}' {
            out.push(Tok::Brace(b == b'{'));
            i += 1;
            continue;
        }
        if b == b'\r' || b == b'\n' {
            while i < n && (c[i] == b'\r' || c[i] == b'\n') {
                i += 1;
            }
            out.push(Tok::Nl);
            continue;
        }
        let mut j = i;
        while j < n && !matches!(c[j], b'\\' | b'{' | b'}' | b'\r' | b'\n') {
            j += 1;
        }
        out.push(Tok::Text(&c[i..j]));
        i = j;
    }
    Ok(out)
}
/// The \ucN written directly in this group (not in its subgroups), else the inherited one.
fn uc_top(grp: &[u8], mut uc: i64) -> R<i64> {
    let mut depth = 0i64;
    for t in tokens(grp)? {
        match t {
            Tok::Brace(open) => depth += if open { 1 } else { -1 },
            Tok::Word(w, Some(n)) if depth == 1 && w == "uc" => uc = n,
            _ => {}
        }
    }
    Ok(uc)
}

fn rtf_text(chunk: &[u8], cp: Cp, fonts: &[(i64, Cp)], uc0: i64) -> R<String> {
    let mut out = String::new();
    let mut pend: Vec<u8> = vec![];
    let (mut uc, mut skip) = (uc0, 0i64);
    let mut stack: Vec<i64> = vec![];
    let mut cur = cp;
    fn flush(out: &mut String, pend: &mut Vec<u8>, cur: Cp) -> R<()> {
        if !pend.is_empty() {
            match decode_strict(cur, pend) {
                Some(s) => out.push_str(&s),
                None => {
                    if cur == Cp::Other {
                        bail!("rtf-other-codepage");
                    }
                    out.push_str(&cp1252_replace(pend))
                }
            }
            pend.clear();
        }
        Ok(())
    }
    for t in tokens(chunk)? {
        match t {
            Tok::Hex(h) => {
                if skip > 0 {
                    skip -= 1;
                    continue;
                }
                pend.push(h);
            }
            Tok::Word(w, num) => match (w.as_str(), num) {
                ("u", Some(n)) => {
                    flush(&mut out, &mut pend, cur)?;
                    let v = if n < 0 { n + 65536 } else { n };
                    match u32::try_from(v).ok().and_then(char::from_u32) {
                        Some(c) => out.push(c),
                        None => bail!("rtf-chr"),
                    }
                    skip = uc;
                }
                ("uc", Some(n)) => uc = n,
                ("f", Some(n)) => {
                    flush(&mut out, &mut pend, cur)?;
                    cur = fonts.iter().find(|x| x.0 == n).map_or(cp, |x| x.1);
                }
                ("par", _) | ("line", _) => {
                    flush(&mut out, &mut pend, cur)?;
                    out.push('\n');
                }
                ("tab", _) => {
                    flush(&mut out, &mut pend, cur)?;
                    out.push('\t');
                }
                _ => {}
            },
            Tok::Sym(s) => {
                flush(&mut out, &mut pend, cur)?;
                if skip > 0 {
                    skip -= 1;
                    continue;
                }
                match s {
                    b'~' => out.push('\u{a0}'),
                    b'-' => {}
                    b'_' => out.push('\u{2011}'),
                    b'\\' | b'{' | b'}' => out.push(s as char),
                    _ => {}
                }
            }
            Tok::Nl => flush(&mut out, &mut pend, cur)?,
            Tok::Brace(open) => {
                flush(&mut out, &mut pend, cur)?;
                skip = 0;
                if open {
                    stack.push(uc);
                } else if let Some(u) = stack.pop() {
                    uc = u;
                }
            }
            Tok::Text(txt) => {
                flush(&mut out, &mut pend, cur)?;
                let mut t: &[u8] = txt;
                if skip > 0 {
                    let k = (skip as usize).min(t.len());
                    t = &t[k..];
                    skip -= k as i64;
                }
                if !t.is_empty() {
                    match decode_strict(cur, t) {
                        Some(s) => out.push_str(&s),
                        None => {
                            if cur == Cp::C1252 {
                                out.push_str(&cp1252_replace(t));
                            } else {
                                bail!("rtf-replace-decode");
                            }
                        }
                    }
                }
            }
        }
    }
    flush(&mut out, &mut pend, cur)?;
    Ok(out)
}
fn children(grp: &[u8]) -> Vec<(String, Vec<u8>, usize)> {
    let mut out = vec![];
    let (mut i, n) = (1usize, grp.len().saturating_sub(1));
    while i < n {
        if grp[i] == b'\\' {
            i += 2;
            continue;
        }
        if grp[i] != b'{' {
            i += 1;
            continue;
        }
        let j = groups_end(grp, i);
        let sub = &grp[i..(j + 1).min(grp.len())];
        let mut q = 1;
        let mut word = String::new();
        let mut hdr = 1;
        if q < sub.len() && sub[q] == b'\\' {
            q += 1;
            if q < sub.len() && sub[q] == b'*' {
                q += 1;
                if q < sub.len() && sub[q] == b'\\' {
                    q += 1;
                }
            }
            let ws = q;
            while q < sub.len() && sub[q].is_ascii_alphabetic() {
                q += 1;
            }
            if q > ws {
                word = String::from_utf8_lossy(&sub[ws..q]).into_owned();
                let mut k = q;
                if k < sub.len() && sub[k] == b'-' {
                    k += 1;
                }
                let d = digits(sub, k);
                if d > k {
                    q = d;
                } else if k > q {
                }
                if q < sub.len() && sub[q] == b' ' {
                    q += 1;
                }
                hdr = q;
            }
        }
        out.push((word, sub.to_vec(), hdr));
        i = j + 1;
    }
    out
}
const RTF_STR: [(&str, &str); 11] = [
    ("title", "title"),
    ("subject", "subject"),
    ("author", "authors"),
    ("manager", "manager"),
    ("company", "company"),
    ("operator", "last_modified_by"),
    ("category", "category"),
    ("keywords", "keywords"),
    ("doccomm", "description"),
    ("comment", "_comment"),
    ("hlinkbase", "_hlinkbase"),
];
const RTF_DATE: [(&str, &str); 4] = [("creatim", "created"), ("revtim", "modified"), ("printim", "printed"), ("buptim", "_backup")];
const RTF_NUM: [(&str, &str); 8] = [
    ("nofpages", "pages"),
    ("nofwords", "words"),
    ("nofchars", "characters"),
    ("nofcharsws", "characters_with_spaces"),
    ("edmins", "edit_minutes"),
    ("version", "_version"),
    ("vern", "_vern"),
    ("id", "_id"),
];
enum Got {
    S(String),
    D(Dt),
}
fn info(m: &mut Dm, grp: &[u8], cp: Cp, fonts: &[(i64, Cp)], uc: i64) -> R<()> {
    m.std("rtf-info");
    let mut got: Vec<(String, Got)> = vec![];
    fn walk(m: &mut Dm, g: &[u8], cp: Cp, fonts: &[(i64, Cp)], got: &mut Vec<(String, Got)>, uc: i64) -> R<()> {
        let uc = uc_top(g, uc)?;
        for (w, sub, hdr) in children(g) {
            if w == "upr" {
                let kids = children(&sub);
                let mut inner = vec![b'{'];
                for k in kids.iter().filter(|k| k.0 != "ud") {
                    inner.extend_from_slice(&k.1);
                }
                inner.push(b'}');
                walk(m, &inner, cp, fonts, got, uc_top(&sub, uc)?)?;
                for k in kids.iter().filter(|k| k.0 == "ud") {
                    walk(m, &k.1, cp, fonts, got, uc_top(&sub, uc)?)?;
                }
                continue;
            }
            if w == "ud" {
                walk(m, &sub, cp, fonts, got, uc)?;
                continue;
            }
            let body = &sub[hdr.min(sub.len())..sub.len().saturating_sub(1).max(hdr.min(sub.len()))];
            if let Some((_, f)) = RTF_STR.iter().find(|(a, _)| *a == w) {
                let v = clean(&rtf_text(body, cp, fonts, uc_top(&sub, uc)?)?);
                m.raw("rtf-info", &w, MV::os(v.clone()));
                if !f.starts_with('_') {
                    if let Some(v) = v {
                        match got.iter_mut().find(|x| x.0 == *f) {
                            Some(x) => x.1 = Got::S(v),
                            None => got.push((f.to_string(), Got::S(v))),
                        }
                    }
                }
            } else if let Some((_, f)) = RTF_DATE.iter().find(|(a, _)| *a == w) {
                let mut parts: Vec<(String, i64)> = vec![];
                let mut i = 0;
                while i < sub.len() {
                    if sub[i] == b'\\' {
                        let rest = &sub[i + 1..];
                        let mut matched = None;
                        for name in ["yr", "mo", "dy", "hr", "min", "sec"] {
                            if rest.starts_with(name.as_bytes()) {
                                let q = name.len();
                                let neg = rest.get(q) == Some(&b'-');
                                let ds = if neg { q + 1 } else { q };
                                let de = digits(rest, ds);
                                if de > ds {
                                    matched = Some((name, parse_i(&rest[ds..de])? * if neg { -1 } else { 1 }, 1 + de));
                                    break;
                                }
                            }
                        }
                        if let Some((name, v, len)) = matched {
                            match parts.iter_mut().find(|x| x.0 == name) {
                                Some(x) => x.1 = v,
                                None => parts.push((name.to_string(), v)),
                            }
                            i += len;
                            continue;
                        }
                    }
                    i += 1;
                }
                let g = |k: &str| parts.iter().find(|x| x.0 == k).map(|x| x.1);
                let mut d: Option<Dt> = None;
                if g("yr").map_or(false, |y| y != 0) {
                    let mo = g("mo").filter(|x| *x != 0).unwrap_or(1);
                    let dy = g("dy").filter(|x| *x != 0).unwrap_or(1);
                    d = mk(g("yr").unwrap(), mo, dy, g("hr").unwrap_or(0), g("min").unwrap_or(0), g("sec").unwrap_or(0), None);
                }
                m.raw("rtf-info", &w, match &d {
                    Some(d) => MV::S(format!("{:04}-{:02}-{:02}T{:02}:{:02}:{:02}", d.y, d.mo, d.d, d.h, d.mi, d.s)),
                    None => MV::N,
                });
                if let Some(d) = d {
                    if !f.starts_with('_') {
                        match got.iter_mut().find(|x| x.0 == *f) {
                            Some(x) => x.1 = Got::D(d),
                            None => got.push((f.to_string(), Got::D(d))),
                        }
                    }
                }
            }
        }
        Ok(())
    }
    walk(m, grp, cp, fonts, &mut got, uc)?;
    for (f, v) in got {
        match v {
            Got::S(s) => match f.as_str() {
                "authors" => m.put_split("authors", Some(&s)),
                "keywords" => m.put_split("keywords", Some(&s)),
                _ => m.put_str(&f, Some(&s)),
            },
            Got::D(d) => m.put_dt(&f, &d),
        }
    }
    let mut i = 0;
    while i < grp.len() {
        if grp[i] == b'\\' {
            let rest = &grp[i + 1..];
            let mut hit = None;
            for name in ["nofpages", "nofwords", "nofchars", "nofcharsws", "edmins", "version", "vern", "id"] {
                if rest.starts_with(name.as_bytes()) {
                    let q = name.len();
                    let neg = rest.get(q) == Some(&b'-');
                    let ds = if neg { q + 1 } else { q };
                    let de = digits(rest, ds);
                    if de > ds {
                        hit = Some((name, String::from_utf8_lossy(&rest[q..de]).into_owned(), 1 + de));
                        break;
                    }
                }
            }
            if let Some((name, vs, len)) = hit {
                let v: i64 = vs.parse().map_err(|_| Bail("rtf-int".into()))?;
                m.raw("rtf-info", name, MV::I(v));
                let f = RTF_NUM.iter().find(|x| x.0 == name).unwrap().1;
                if !f.starts_with('_') {
                    m.stat(f, v);
                } else if name == "version" {
                    m.put_str("revision", Some(&vs));
                }
                i += len;
                continue;
            }
        }
        i += 1;
    }
    if let Some((_, v)) = m.stated.iter().find(|(k, _)| k == "pages") {
        let v = *v;
        m.put_count("page_count", Some(v), false);
    }
    Ok(())
}
fn userprops(m: &mut Dm, grp: &[u8], cp: Cp, fonts: &[(i64, Cp)], uc: i64) -> R<()> {
    let uc = uc_top(grp, uc)?;
    m.std("rtf-userprops");
    let pat = b"{\\propname ";
    let mut names: Vec<(usize, Vec<u8>)> = vec![];
    let mut i = 0;
    while let Some(p) = find(grp, i, pat) {
        let s = p + pat.len();
        let mut e = s;
        while e < grp.len() && grp[e] != b'{' && grp[e] != b'}' {
            e += 1;
        }
        if e < grp.len() && grp[e] == b'}' {
            names.push((p, grp[s..e].to_vec()));
            i = e + 1;
        } else {
            i = p + 1;
        }
    }
    for idx in 0..names.len() {
        let pos = names[idx].0;
        let nxt = if idx + 1 < names.len() { names[idx + 1].0 } else { grp.len() };
        let seg = &grp[pos..nxt];
        let name = rtf_text(&names[idx].1, cp, fonts, uc)?;
        let tm = {
            let mut r = None;
            let mut j = 0;
            while let Some(p) = find(seg, j, b"\\proptype") {
                let d = digits(seg, p + 9);
                if d > p + 9 {
                    r = Some(parse_i(&seg[p + 9..d]));
                    break;
                }
                j = p + 1;
            }
            r
        };
        let mut vm: Option<Vec<u8>> = None;
        let mut j = 0;
        while let Some(p) = find(seg, j, b"{\\staticval") {
            let mut s = p + 11;
            if s < seg.len() && seg[s] == b' ' {
                s += 1;
            }
            let mut e = s;
            while e < seg.len() && seg[e] != b'{' && seg[e] != b'}' {
                e += 1;
            }
            if e < seg.len() && seg[e] == b'}' {
                vm = Some(seg[s..e].to_vec());
                break;
            }
            j = p + 1;
        }
        let vm = match vm {
            Some(v) => v,
            None => continue,
        };
        let t = match tm {
            Some(r) => match r? {
                3 => "i4",
                5 => "r8",
                11 => "bool",
                30 => "string",
                64 => "date",
                _ => "string",
            },
            None => "string",
        };
        let sval = rtf_text(&vm, cp, fonts, uc)?;
        let v = typed(&sval, t)?;
        m.raw("rtf-userprops", &name, v.clone());
        m.custom(Some(&name), v);
    }
    Ok(())
}
pub fn rtf(path: &str) -> R<Dm> {
    let data = crate::e2e::detect::metadata_bytes(path)?;
    let head = &data[..data.len().min(4096)];
    let mut cp = Cp::C1252;
    if let Some(p) = find(head, 0, b"\\ansicpg") {
        let d = digits(head, p + 8);
        if d > p + 8 {
            let n = parse_i(&head[p + 8..d])?;
            cp = cp_of_number(n).ok_or_else(|| Bail("rtf-codepage".into()))?;
        }
    }
    let fonts = fonts_of(&data, cp)?;
    let mut m = Dm::new();
    let mut i = 0;
    while let Some(p) = find(&data, i, b"{\\info") {
        if matches!(data.get(p + 6), Some(b' ' | b'\t' | b'\n' | b'\r' | 0x0b | 0x0c | b'\\' | b'{')) {
            let e = groups_end(&data, p);
            info(&mut m, &data[p..(e + 1).min(data.len())], cp, &fonts, uc_at(&uc_index(&data), p))?;
            break;
        }
        i = p + 1;
    }
    if let Some(p) = find(&data, 0, b"{\\*\\userprops") {
        let e = groups_end(&data, p);
        userprops(&mut m, &data[p..(e + 1).min(data.len())], cp, &fonts, uc_at(&uc_index(&data), p))?;
    }
    let head8 = &data[..data.len().min(8192)];
    if let Some(p) = find(head8, 0, b"\\deflang") {
        let d = digits(head8, p + 8);
        if d > p + 8 {
            m.raw("rtf-info", "deflang", MV::I(parse_i(&head8[p + 8..d])?));
        }
    }
    Ok(m)
}

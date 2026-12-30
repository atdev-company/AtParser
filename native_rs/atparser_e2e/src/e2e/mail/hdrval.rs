// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-FileCopyrightText: Copyright (c) 2001-2023 Python Software Foundation
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0 AND PSF-2.0
// Ported or generated from CPython 3.12 (PSF-2.0, (c) Python Software Foundation); changed: rewritten in Rust, reduced to the cases used. See THIRD_PARTY_NOTICES.
use super::cs;
use crate::bail;
use crate::util::R;

pub fn unfold(v: &[u8]) -> Vec<u8> {
    v.iter().copied().filter(|c| *c != b'\n' && *c != b'\r').collect()
}
fn is_token_char(c: u8) -> bool {
    c.is_ascii_alphanumeric() || b"!#$%&'*+-.^_`{|}~".contains(&c)
}
fn is_ws(c: u8) -> bool {
    c == b' ' || c == b'\t'
}
pub fn unquote(s: &str) -> String {
    let n = s.chars().count();
    if n > 1 {
        if s.starts_with('"') && s.ends_with('"') {
            let inner: String = s.chars().skip(1).take(n - 2).collect();
            return inner.replace("\\\\", "\\").replace("\\\"", "\"");
        }
        if s.starts_with('<') && s.ends_with('>') {
            return s.chars().skip(1).take(n - 2).collect();
        }
    }
    s.to_string()
}
pub struct Ct {
    pub main: String,
    pub params: Vec<(String, String)>,
}
pub fn parse_ct(v: &[u8], need_slash: bool) -> R<Ct> {
    if !v.is_ascii() {
        bail!("ct-nonascii");
    }
    if v.iter().any(|c| *c < 0x20 && *c != b'\t') || v.contains(&0x7f) {
        bail!("ct-ctl");
    }
    let s = std::str::from_utf8(v).unwrap();
    let b = s.as_bytes();
    let mut i = 0;
    while i < b.len() && is_ws(b[i]) {
        i += 1;
    }
    let st = i;
    while i < b.len() && is_token_char(b[i]) {
        i += 1;
    }
    if i == st {
        bail!("ct-empty-main");
    }
    if need_slash {
        if i >= b.len() || b[i] != b'/' {
            bail!("ct-noslash");
        }
        i += 1;
        let s2 = i;
        while i < b.len() && is_token_char(b[i]) {
            i += 1;
        }
        if i == s2 {
            bail!("ct-nosub");
        }
    }
    let main = s[st..i].to_string();
    let mut params = vec![];
    let mut cont: Vec<(String, Option<u32>, String, bool)> = vec![];
    loop {
        while i < b.len() && is_ws(b[i]) {
            i += 1;
        }
        if i >= b.len() {
            break;
        }
        if b[i] != b';' {
            bail!("ct-junk");
        }
        i += 1;
        while i < b.len() && is_ws(b[i]) {
            i += 1;
        }
        if i >= b.len() {
            break;
        }
        let ns = i;
        while i < b.len() && is_token_char(b[i]) && b[i] != b'*' {
            i += 1;
        }
        if i == ns {
            bail!("ct-param-name");
        }
        let name = s[ns..i].to_ascii_lowercase();
        while i < b.len() && is_ws(b[i]) {
            i += 1;
        }
        let mut star = None;
        if i < b.len() && b[i] == b'*' && ns + name.len() == i {
            i += 1;
            let ds = i;
            while i < b.len() && b[i].is_ascii_digit() {
                i += 1;
            }
            let num: Option<u32> = if i > ds { Some(s[ds..i].parse().map_err(|_| crate::util::Bail("ct-2231-num".into()))?) } else { None };
            let mut enc = num.is_none();
            if num.is_some() && i < b.len() && b[i] == b'*' {
                i += 1;
                enc = true;
            }
            star = Some((num, enc));
        }
        if i >= b.len() || b[i] != b'=' {
            bail!("ct-param-noeq");
        }
        i += 1;
        if let Some((num, enc)) = star {
            while i < b.len() && is_ws(b[i]) {
                i += 1;
            }
            let val = if i < b.len() && b[i] == b'"' {
                let vs = i + 1;
                let mut e = vs;
                while e < b.len() && b[e] != b'"' {
                    e += 1;
                }
                if e >= b.len() {
                    bail!("ct-unterminated");
                }
                i = e + 1;
                &s[vs..e]
            } else {
                let vs = i;
                while i < b.len() && b[i] != b';' {
                    i += 1;
                }
                let v = s[vs..i].trim_end_matches(|c| c == ' ' || c == '\t');
                if v.is_empty() || v.bytes().any(|c| is_ws(c) || matches!(c, b'"' | b'(' | b')' | b'<' | b'>' | b'@' | b',' | b':' | b'[' | b']')) {
                    bail!("ct-2231-val");
                }
                v
            };
            if val.contains('\\') || val.contains("=?") {
                bail!("ct-2231-val");
            }
            cont.push((name, num, val.to_string(), enc));
            continue;
        }
        while i < b.len() && is_ws(b[i]) {
            i += 1;
        }
        let val: String;
        if i < b.len() && b[i] == b'"' {
            let vs = i + 1;
            let mut e = vs;
            while e < b.len() && b[e] != b'"' {
                if b[e] == b'\\' {
                    bail!("ct-backslash");
                }
                e += 1;
            }
            if e >= b.len() {
                bail!("ct-unterminated");
            }
            let raw = &s[vs..e];
            if raw.contains("=?") {
                match get_encoded_word(raw.as_bytes())? {
                    EwRes::Ok(text, rest) if rest.is_empty() && raw.starts_with("=?") => {
                        let mut t = vec![];
                        ew_phrase_tokens(&text, &mut t);
                        val = t.into_iter().map(|x| x.1).collect::<String>();
                    }
                    _ => bail!("ct-quoted-ew"),
                }
            } else {
                val = raw.to_string();
            }
            i = e + 1;
        } else {
            let vs = i;
            while i < b.len() && is_token_char(b[i]) {
                i += 1;
            }
            if i == vs {
                bail!("ct-param-val");
            }
            val = s[vs..i].to_string();
            let mut e = i;
            while e < b.len() && is_ws(b[e]) {
                e += 1;
            }
            if e < b.len() && b[e] != b';' {
                while e < b.len() && b[e] != b';' {
                    if matches!(b[e], b'"' | b'(' | b'\\') {
                        bail!("ct-trailing-complex");
                    }
                    e += 1;
                }
                i = e;
            }
        }
        params.push((name, val));
    }
    let mut names: Vec<String> = vec![];
    for c in &cont {
        if !names.contains(&c.0) {
            names.push(c.0.clone());
        }
    }
    for n in names {
        let mut segs: Vec<&(String, Option<u32>, String, bool)> = cont.iter().filter(|c| c.0 == n).collect();
        if segs.len() > 1 && segs.iter().any(|c| c.1.is_none()) {
            bail!("ct-2231-mixed");
        }
        segs.sort_by_key(|c| c.1);
        if segs.windows(2).any(|w| w[0].1 == w[1].1) || segs[0].1.map_or(false, |x| x != 0) {
            bail!("ct-2231-order");
        }
        let extended = segs.iter().any(|c| c.3);
        let mut v = String::new();
        for c in &segs {
            if c.3 {
                let t = c.2.as_bytes();
                let mut k = 0;
                while k < t.len() {
                    if t[k] == b'%' && k + 2 < t.len() && t[k + 1].is_ascii_hexdigit() && t[k + 2].is_ascii_hexdigit() {
                        let h = |c: u8| (c as char).to_digit(16).unwrap_or(0) as u8;
                        v.push((h(t[k + 1]) * 16 + h(t[k + 2])) as char);
                        k += 3;
                    } else {
                        v.push(t[k] as char);
                        k += 1;
                    }
                }
            } else {
                v.push_str(&c.2);
            }
        }
        if extended {
            let p: Vec<&str> = v.splitn(3, '\'').collect();
            let (cset, text) = if p.len() == 3 { (p[0].to_string(), p[2].to_string()) } else { ("us-ascii".to_string(), v.clone()) };
            let raw: Vec<u8> = text.chars().map(|c| c as u32 as u8).collect();
            let cs_ = match cs::lookup(&cset) {
                Some(c) => c,
                None => bail!("ct-2231-charset"),
            };
            v = cs::decode_replace(cs_, &raw)?;
        }
        if v.starts_with('"') || v.starts_with('<') {
            bail!("ct-2231-quoted");
        }
        params.push((n, v));
    }
    Ok(Ct { main, params })
}
impl Ct {
    pub fn param(&self, name: &str) -> Option<String> {
        self.params.iter().find(|p| p.0 == name).map(|p| unquote(&p.1))
    }
}

fn is_hexd(c: u8) -> bool {
    c.is_ascii_hexdigit()
}
#[derive(PartialEq)]
enum Tk {
    Fws,
    Ew,
    EwFws,
    Vtext,
}
fn ew_decode(ew: &[u8]) -> R<Option<String>> {
    let parts: Vec<&[u8]> = ew.split(|c| *c == b'?').collect();
    if parts.len() != 5 {
        return Ok(None);
    }
    let charset0 = parts[1];
    let cte = parts[2].to_ascii_lowercase();
    let text = parts[3];
    let charset = match charset0.iter().position(|c| *c == b'*') {
        Some(p) => &charset0[..p],
        None => charset0,
    };
    let bstring: Vec<u8> = match cte.as_slice() {
        b"q" => {
            let t: Vec<u8> = text.iter().map(|c| if *c == b'_' { b' ' } else { *c }).collect();
            let mut out = Vec::with_capacity(t.len());
            let mut i = 0;
            while i < t.len() {
                if t[i] == b'=' && i + 2 < t.len() && is_hexd(t[i + 1]) && is_hexd(t[i + 2]) {
                    out.push(u8::from_str_radix(std::str::from_utf8(&t[i + 1..i + 3]).unwrap(), 16).unwrap());
                    i += 3;
                } else {
                    out.push(t[i]);
                    i += 1;
                }
            }
            out
        }
        b"b" => cs::decode_b(text),
        _ => return Ok(None),
    };
    if !charset.is_ascii() {
        bail!("ew-charset");
    }
    let name = std::str::from_utf8(charset).unwrap();
    let c = match cs::lookup(name) {
        Some(c) => c,
        None => bail!("ew-charset-unknown"),
    };
    match cs::decode_strict(c, &bstring) {
        Some(s) => Ok(Some(s)),
        None => bail!("ew-undecodable"),
    }
}
enum EwRes {
    Ok(String, Vec<u8>),
    Invalid,
    Parse,
}
fn get_encoded_word(value: &[u8]) -> R<EwRes> {
    let rest0 = &value[2..];
    let pos = rest0.windows(2).position(|w| w == b"?=");
    let (mut tok, remainder): (Vec<u8>, Vec<u8>) = match pos {
        Some(p) => (rest0[..p].to_vec(), rest0[p + 2..].to_vec()),
        None => return Ok(EwRes::Parse),
    };
    let remstr = remainder.clone();
    let mut remainder = remainder;
    if remstr.len() > 1 && is_hexd(remstr[0]) && is_hexd(remstr[1]) && tok.iter().filter(|c| **c == b'?').count() < 2 {
        let p2 = remstr.windows(2).position(|w| w == b"?=");
        let (rest, rem2) = match p2 {
            Some(p) => (remstr[..p].to_vec(), remstr[p + 2..].to_vec()),
            None => (remstr.clone(), vec![]),
        };
        tok.extend_from_slice(b"?=");
        tok.extend_from_slice(&rest);
        remainder = rem2;
    }
    let mut full = b"=?".to_vec();
    full.extend_from_slice(&tok);
    full.extend_from_slice(b"?=");
    match ew_decode(&full)? {
        Some(t) => Ok(EwRes::Ok(t, remainder)),
        None => Ok(EwRes::Invalid),
    }
}
fn ascii_lstrip_len(v: &[u8]) -> usize {
    let mut i = 0;
    while i < v.len() && matches!(v[i], b' ' | b'\t' | b'\n' | 0x0b | 0x0c | b'\r' | 0x1c..=0x1f) {
        i += 1;
    }
    i
}
pub fn unstructured(value: &[u8]) -> R<Vec<u8>> {
    let mut toks: Vec<(Tk, Vec<u8>)> = vec![];
    let mut value: Vec<u8> = value.to_vec();
    let mut guard = 0usize;
    while !value.is_empty() {
        guard += 1;
        if guard > 200000 {
            bail!("unstructured-loop");
        }
        if is_ws(value[0]) {
            let n = ascii_lstrip_len(&value);
            let t = value[..n].to_vec();
            value = value[n..].to_vec();
            toks.push((Tk::Fws, t));
            continue;
        }
        let mut valid_ew = true;
        if value.starts_with(b"=?") {
            match get_encoded_word(&value)? {
                EwRes::Ok(text, rest) => {
                    let mut have_ws = true;
                    if !toks.is_empty() && toks.last().unwrap().0 != Tk::Fws {
                        have_ws = false;
                    }
                    if have_ws && toks.len() > 1 && toks[toks.len() - 2].0 == Tk::Ew {
                        let l = toks.len() - 1;
                        toks[l].0 = Tk::EwFws;
                    }
                    toks.push((Tk::Ew, text.into_bytes()));
                    value = rest;
                    continue;
                }
                EwRes::Invalid => valid_ew = false,
                EwRes::Parse => {}
            }
        }
        let p = value.iter().position(|c| is_ws(*c));
        let (mut tok, mut remainder): (Vec<u8>, Vec<u8>) = match p {
            Some(p) => {
                let mut e = p;
                while e < value.len() && is_ws(value[e]) {
                    e += 1;
                }
                (value[..p].to_vec(), value[p..].to_vec())
            }
            None => (value.clone(), vec![]),
        };
        if valid_ew && rfc2047_search(&tok) {
            let q = value.windows(2).position(|w| w == b"=?");
            match q {
                Some(q) => {
                    tok = value[..q].to_vec();
                    remainder = value[q..].to_vec();
                }
                None => {
                    tok = value.clone();
                    remainder = vec![];
                }
            }
        }
        toks.push((Tk::Vtext, tok));
        value = remainder;
    }
    let mut out = vec![];
    for (k, t) in toks {
        if k != Tk::EwFws {
            out.extend_from_slice(&t);
        }
    }
    Ok(out)
}
fn rfc2047_search(tok: &[u8]) -> bool {
    let n = tok.len();
    let mut i = 0;
    while i + 1 < n {
        if tok[i] == b'=' && tok[i + 1] == b'?' {
            let mut j = i + 2;
            while j < n && tok[j] != b'?' {
                j += 1;
            }
            if j + 2 < n && tok[j] == b'?' && matches!(tok[j + 1], b'q' | b'Q' | b'b' | b'B') && tok[j + 2] == b'?' {
                let mut k = j + 3;
                while k + 1 < n {
                    if tok[k] == b'?' && tok[k + 1] == b'=' {
                        return true;
                    }
                    k += 1;
                }
            }
        }
        i += 1;
    }
    false
}
pub fn sanitize(b: &[u8]) -> String {
    String::from_utf8_lossy(b).into_owned()
}

const SPECIALS: &str = "()<>@,:;.\\\"[]";
fn is_special(c: char) -> bool {
    SPECIALS.contains(c)
}
fn is_atext_char(c: char) -> bool {
    !is_special(c) && c != ' ' && c != '\t'
}
#[derive(PartialEq, Clone, Copy)]
enum K {
    Cfws,
    Text,
}
pub fn quote_string(s: &str) -> String {
    format!("\"{}\"", s.replace('\\', "\\\\").replace('"', "\\\""))
}
fn ew_phrase_tokens(text: &str, out: &mut Vec<(K, String)>) {
    let mut s = text;
    while !s.is_empty() {
        if s.starts_with(' ') || s.starts_with('\t') {
            let t = s.trim_start_matches(crate::util::is_space);
            out.push((K::Text, " ".to_string()));
            s = t;
        } else {
            let e = s.find([' ', '\t']).unwrap_or(s.len());
            out.push((K::Text, s[..e].to_string()));
            s = &s[e..];
        }
    }
}
fn parse_phrase(s: &str, mut i: usize) -> R<(String, usize)> {
    let b = s.as_bytes();
    let mut toks: Vec<(K, String)> = vec![];
    while i < b.len() {
        let c = b[i] as char;
        match c {
            ' ' | '\t' => {
                while i < b.len() && (b[i] == b' ' || b[i] == b'\t') {
                    i += 1;
                }
                toks.push((K::Cfws, " ".to_string()));
            }
            '"' => {
                let st = i + 1;
                let mut e = st;
                while e < b.len() && b[e] != b'"' {
                    if b[e] == b'\\' {
                        bail!("addr-quoted-backslash");
                    }
                    e += 1;
                }
                if e >= b.len() {
                    bail!("addr-quoted-open");
                }
                let content = &s[st..e];
                if content.contains("=?") {
                    match get_encoded_word(content.as_bytes())? {
                        EwRes::Ok(text, rest) if rest.is_empty() && content.starts_with("=?") => {
                            let mut t = vec![];
                            ew_phrase_tokens(&text, &mut t);
                            toks.push((K::Text, t.into_iter().map(|x| x.1).collect::<String>()));
                        }
                        EwRes::Invalid | EwRes::Parse if content.starts_with("=?") && false => {}
                        _ => bail!("addr-quoted-ew"),
                    }
                } else {
                    toks.push((K::Text, content.to_string()));
                }
                i = e + 1;
            }
            '.' => {
                toks.push((K::Text, ".".to_string()));
                i += 1;
            }
            '(' if s[..i].contains('@') => break,
            '(' => bail!("addr-comment"),
            ')' | '<' | '>' | '@' | ',' | ':' | ';' | '[' | ']' | '\\' => break,
            _ => {
                if s[i..].starts_with("=?") {
                    match get_encoded_word(&b[i..])? {
                        EwRes::Ok(text, rest) => {
                            ew_phrase_tokens(&text, &mut toks);
                            i = b.len() - rest.len();
                            continue;
                        }
                        _ => {}
                    }
                }
                let mut e = i;
                while e < b.len() && is_atext_char(b[e] as char) {
                    e += 1;
                }
                if e == i {
                    bail!("addr-atext");
                }
                toks.push((K::Text, s[i..e].to_string()));
                i = e;
            }
        }
    }
    if toks.first().map_or(false, |t| t.0 == K::Cfws) {
        toks.remove(0);
    }
    if toks.last().map_or(false, |t| t.0 == K::Cfws) {
        toks.pop();
    }
    Ok((toks.into_iter().map(|t| t.1).collect(), i))
}
fn dot_atom(s: &str, mut i: usize) -> R<(String, usize)> {
    let b = s.as_bytes();
    let st = i;
    loop {
        let a = i;
        while i < b.len() && is_atext_char(b[i] as char) {
            i += 1;
        }
        if i == a {
            bail!("addr-dotatom-empty");
        }
        if i < b.len() && b[i] == b'.' {
            i += 1;
            continue;
        }
        break;
    }
    Ok((s[st..i].to_string(), i))
}
fn addr_spec(s: &str, i: usize) -> R<(String, String, usize)> {
    let b = s.as_bytes();
    let (local, mut j);
    if i < b.len() && b[i] == b'"' {
        let st = i + 1;
        let mut e = st;
        while e < b.len() && b[e] != b'"' {
            if b[e] == b'\\' {
                bail!("addr-local-backslash");
            }
            e += 1;
        }
        if e >= b.len() {
            bail!("addr-local-open");
        }
        local = s[st..e].to_string();
        j = e + 1;
    } else {
        let (l, k) = dot_atom(s, i)?;
        local = l;
        j = k;
    }
    if j >= b.len() || b[j] != b'@' {
        if j >= b.len() || b[j] == b',' || b[j] == b'>' || b[j] == b' ' || b[j] == b'\t' {
            return Ok((local, String::new(), j));
        }
        bail!("addr-noat");
    }
    j += 1;
    let (dom, k) = dot_atom(s, j)?;
    if local.contains("=?") || dom.contains("=?") {
        bail!("addr-ew");
    }
    Ok((local, dom, k))
}
fn skip_ws(b: &[u8], mut i: usize) -> usize {
    while i < b.len() && (b[i] == b' ' || b[i] == b'\t') {
        i += 1;
    }
    i
}
fn skip_comments(b: &[u8], i: usize) -> R<usize> {
    let mut j = skip_ws(b, i);
    let mut any = false;
    while j < b.len() && b[j] == b'(' {
        let mut depth = 0;
        loop {
            if j >= b.len() {
                bail!("addr-comment-open");
            }
            match b[j] {
                b'(' => depth += 1,
                b')' => depth -= 1,
                b'\\' => bail!("addr-comment-backslash"),
                c if c >= 0x80 => bail!("addr-comment-8bit"),
                _ => {}
            }
            j += 1;
            if depth == 0 {
                break;
            }
        }
        j = skip_ws(b, j);
        any = true;
    }
    Ok(if any { j } else { i })
}
fn fmt_addr(disp: String, local: String, dom: String) -> String {
    let mut lp = local;
    if lp.chars().any(|c| is_special(c) && c != '.' || c == ' ' || c == '\t') {
        lp = quote_string(&lp);
    }
    let addr_spec = if !dom.is_empty() { format!("{}@{}", lp, dom) } else if lp.is_empty() { "<>".to_string() } else { lp };
    let mut d = disp;
    if d.chars().any(is_special) {
        d = quote_string(&d);
    }
    if !d.is_empty() { format!("{} <{}>", d, if addr_spec == "<>" { "" } else { &addr_spec }) } else { addr_spec }
}
fn parse_mailbox(s: &str, i: usize) -> R<(String, usize)> {
    let b = s.as_bytes();
    if i < b.len() && b[i] == b'<' {
        let j = skip_ws(b, i + 1);
        let (l, d, k) = addr_spec(s, j)?;
        let k = skip_ws(b, k);
        if k >= b.len() || b[k] != b'>' {
            bail!("addr-angle-close");
        }
        return Ok((fmt_addr(String::new(), l, d), skip_comments(b, k + 1)?));
    }
    let (dn, j) = parse_phrase(s, i)?;
    if j < b.len() && b[j] == b'<' {
        let k0 = skip_ws(b, j + 1);
        let (l, d, k) = addr_spec(s, k0)?;
        let k = skip_ws(b, k);
        if k >= b.len() || b[k] != b'>' {
            bail!("addr-angle-close");
        }
        return Ok((fmt_addr(dn, l, d), skip_comments(b, k + 1)?));
    }
    let (l, d, k) = addr_spec(s, i)?;
    if l.contains("=?") || d.contains("=?") {
        bail!("addr-bare-ew");
    }
    Ok((fmt_addr(String::new(), l, d), skip_comments(b, k)?))
}
fn bare_words(s: &str, mut i: usize) -> Option<(String, usize)> {
    let b = s.as_bytes();
    let mut out = String::new();
    let (mut words, mut dot) = (0, false);
    while i < b.len() && b[i] != b',' {
        match b[i] {
            b' ' | b'\t' => i += 1,
            b'(' => {
                let mut depth = 0;
                loop {
                    match *b.get(i)? {
                        b'(' => depth += 1,
                        b')' => depth -= 1,
                        b'\\' => i += 1,
                        _ => {}
                    }
                    i += 1;
                    if depth == 0 {
                        break;
                    }
                }
            }
            b'.' => {
                if words == 0 || dot {
                    return None;
                }
                dot = true;
                out.push('.');
                i += 1;
            }
            c if is_atext_char(c as char) && c.is_ascii() => {
                let st = i;
                while i < b.len() && b[i].is_ascii() && is_atext_char(b[i] as char) {
                    i += 1;
                }
                if s[st..i].contains("=?") {
                    return None;
                }
                if words > 0 && !dot {
                    out.push(' ');
                }
                out.push_str(&s[st..i]);
                words += 1;
                dot = false;
            }
            _ => return None,
        }
    }
    if words == 0 || dot {
        return None;
    }
    Some((out, i))
}
pub fn address_list(value: &[u8]) -> R<String> {
    if value.iter().any(|c| *c < 0x20 && *c != b'\t') || value.contains(&0x7f) {
        bail!("addr-ctl");
    }
    let s = match std::str::from_utf8(value) {
        Ok(s) => s,
        Err(_) => bail!("addr-nonutf8"),
    };
    let b = s.as_bytes();
    let mut i = 0;
    let mut items: Vec<String> = vec![];
    loop {
        i = skip_ws(b, i);
        if i >= b.len() {
            break;
        }
        if b[i] == b',' {
            i += 1;
            continue;
        }
        let mut group: Option<(String, usize)> = None;
        if b[i] != b'<' {
            if let Ok((dn, j)) = parse_phrase(s, i) {
                if j < b.len() && b[j] == b':' && !dn.is_empty() {
                    if b[i] == b'.' || s[i..j].contains("..") {
                        bail!("addr-group-dot");
                    }
                    group = Some((dn, j + 1));
                }
            }
        }
        if let Some((dn, mut k)) = group {
            let mut members: Vec<String> = vec![];
            loop {
                k = skip_ws(b, k);
                if k >= b.len() {
                    bail!("addr-group-open");
                }
                if b[k] == b';' {
                    k += 1;
                    break;
                }
                if b[k] == b',' {
                    k += 1;
                    continue;
                }
                let (m, nk) = parse_mailbox(s, k)?;
                members.push(m);
                k = nk;
            }
            let mut d = dn;
            if d.chars().any(is_special) {
                d = quote_string(&d);
            }
            let adr = members.join(", ");
            items.push(format!("{}:{};", d, if adr.is_empty() { String::new() } else { format!(" {}", adr) }));
            i = k;
        } else {
            let (m, k) = match bare_words(s, i) {
                Some((l, k)) => (fmt_addr(String::new(), l, String::new()), k),
                None => parse_mailbox(s, i)?,
            };
            items.push(m);
            i = k;
        }
        i = skip_ws(b, i);
        if i >= b.len() {
            break;
        }
        if b[i] == b',' {
            i += 1;
            continue;
        }
        bail!("addr-junk");
    }
    Ok(items.join(", "))
}

fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146097 + doe - 719468
}
fn dim(y: i64, m: i64) -> i64 {
    match m {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        _ => {
            if (y % 4 == 0 && y % 100 != 0) || y % 400 == 0 {
                29
            } else {
                28
            }
        }
    }
}
const MONTHS: [&str; 24] = ["jan", "feb", "mar", "apr", "may", "jun", "jul", "aug", "sep", "oct", "nov", "dec", "january", "february", "march", "april", "may", "june", "july", "august", "september", "october", "november", "december"];
const DAYS: [&str; 7] = ["mon", "tue", "wed", "thu", "fri", "sat", "sun"];
fn tzname(tz: &str) -> Option<i64> {
    Some(match tz {
        "UT" | "UTC" | "GMT" | "Z" => 0,
        "AST" => -400,
        "ADT" => -300,
        "EST" => -500,
        "EDT" => -400,
        "CST" => -600,
        "CDT" => -500,
        "MST" => -700,
        "MDT" => -600,
        "PST" => -800,
        "PDT" => -700,
        _ => return None,
    })
}
pub fn date_header(value: &str) -> R<String> {
    if value.is_empty() {
        return Ok(String::new());
    }
    if !value.is_ascii() {
        bail!("date-nonascii");
    }
    match parsedate_to_datetime(value)? {
        None => Ok(value.to_string()),
        Some((y, mo, d, h, mi, s, tz)) => {
            let wd = (days_from_civil(y, mo, d) + 3).rem_euclid(7) as usize;
            let zone = match tz {
                None => "-0000".to_string(),
                Some(t) => {
                    let sign = if t < 0 { '-' } else { '+' };
                    let a = t.abs();
                    format!("{}{:02}{:02}", sign, a / 3600, (a % 3600) / 60)
                }
            };
            let mn = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
            let dn = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];
            Ok(format!("{}, {:02} {} {:04} {:02}:{:02}:{:02} {}", dn[wd], d, mn[(mo - 1) as usize], y, h, mi, s, zone))
        }
    }
}
pub type Dt = (i64, i64, i64, i64, i64, i64, Option<i64>);
pub fn parsedate_to_datetime(data: &str) -> R<Option<Dt>> {
    let mut d: Vec<String> = data.split(crate::util::is_space).filter(|x| !x.is_empty()).map(|x| x.to_string()).collect();
    if d.is_empty() {
        return Ok(None);
    }
    if d[0].ends_with(',') || DAYS.contains(&d[0].to_lowercase().as_str()) {
        d.remove(0);
    } else if let Some(i) = d[0].rfind(',') {
        d[0] = d[0][i + 1..].to_string();
    }
    if d.len() == 3 {
        let stuff: Vec<String> = d[0].split('-').map(|x| x.to_string()).collect();
        if stuff.len() == 3 {
            let mut n = stuff;
            n.extend(d[1..].iter().cloned());
            d = n;
        }
    }
    if d.len() == 4 {
        let s = d[3].clone();
        let mut i = s.find('+');
        if i.is_none() {
            i = s.find('-');
        }
        match i {
            Some(i) if i > 0 => {
                d.truncate(3);
                d.push(s[..i].to_string());
                d.push(s[i..].to_string());
            }
            _ => d.push(String::new()),
        }
    }
    if d.len() < 5 {
        return Ok(None);
    }
    d.truncate(5);
    let (mut dd, mut mm, mut yy, mut tm, mut tz) = (d[0].clone(), d[1].clone(), d[2].clone(), d[3].clone(), d[4].clone());
    if dd.is_empty() || mm.is_empty() || yy.is_empty() {
        return Ok(None);
    }
    mm = mm.to_lowercase();
    if !MONTHS.contains(&mm.as_str()) {
        let t = dd.clone();
        dd = mm.clone();
        mm = t.to_lowercase();
        if !MONTHS.contains(&mm.as_str()) {
            return Ok(None);
        }
    }
    let mut mi = MONTHS.iter().position(|m| *m == mm).unwrap() as i64 + 1;
    if mi > 12 {
        mi -= 12;
    }
    if dd.ends_with(',') {
        dd.pop();
    }
    if let Some(i) = yy.find(':') {
        if i > 0 {
            std::mem::swap(&mut yy, &mut tm);
        }
    }
    if yy.ends_with(',') {
        yy.pop();
        if yy.is_empty() {
            return Ok(None);
        }
    }
    if tm.is_empty() {
        bail!("date-index");
    }
    let y0 = yy.chars().next().unwrap();
    if !super::pystr::isdigit(y0) {
        std::mem::swap(&mut yy, &mut tz);
    }
    if tm.ends_with(',') {
        tm.pop();
    }
    let parts: Vec<&str> = tm.split(':').collect();
    let (thh, tmm, tss): (String, String, String);
    if parts.len() == 2 {
        thh = parts[0].to_string();
        tmm = parts[1].to_string();
        tss = "0".to_string();
    } else if parts.len() == 3 {
        thh = parts[0].to_string();
        tmm = parts[1].to_string();
        tss = parts[2].to_string();
    } else if parts.len() == 1 && parts[0].contains('.') {
        let p2: Vec<&str> = parts[0].split('.').collect();
        if p2.len() == 2 {
            thh = p2[0].to_string();
            tmm = p2[1].to_string();
            tss = "0".to_string();
        } else if p2.len() == 3 {
            thh = p2[0].to_string();
            tmm = p2[1].to_string();
            tss = p2[2].to_string();
        } else {
            return Ok(None);
        }
    } else {
        return Ok(None);
    }
    let pi = |s: &str| -> R<Option<i64>> { crate::util::py_int(s) };
    let (yv, dv, hv, mv, sv) = match (pi(&yy)?, pi(&dd)?, pi(&thh)?, pi(&tmm)?, pi(&tss)?) {
        (Some(a), Some(b), Some(c), Some(d), Some(e)) => (a, b, c, d, e),
        _ => return Ok(None),
    };
    let mut yv = yv;
    if yv < 100 {
        yv += if yv > 68 { 1900 } else { 2000 };
    }
    let tzu = tz.to_uppercase();
    let mut tzoffset: Option<i64> = tzname(&tzu);
    if tzoffset.is_none() {
        tzoffset = pi(&tzu)?;
        if tzoffset == Some(0) && tzu.starts_with('-') {
            tzoffset = None;
        }
    }
    if let Some(t) = tzoffset {
        if !(-1_000_000_000_000..=1_000_000_000_000).contains(&t) {
            bail!("date-tz-overflow");
        }
        if t != 0 {
            let (sign, a) = if t < 0 { (-1, -t) } else { (1, t) };
            tzoffset = Some(sign * ((a / 100) * 3600 + (a % 100) * 60));
        }
    }
    if let Some(t) = tzoffset {
        if t.unsigned_abs() >= 86_400_000_000_000 {
            bail!("date-tz-overflow");
        }
        if t <= -86400 || t >= 86400 {
            return Ok(None);
        }
    }
    if [yv, dv, hv, mv, sv].iter().any(|&x| x < i32::MIN as i64 || x > i32::MAX as i64) {
        bail!("date-int-overflow");
    }
    if !(1..=9999).contains(&yv) || !(1..=12).contains(&mi) || dv < 1 || dv > dim(yv, mi) || !(0..=23).contains(&hv) || !(0..=59).contains(&mv) || !(0..=59).contains(&sv) {
        return Ok(None);
    }
    Ok(Some((yv, mi, dv, hv, mv, sv, tzoffset)))
}

pub fn decode_header_str(s: &str) -> R<String> {
    if !s.is_ascii() {
        bail!("dh-nonascii");
    }
    let b = s.as_bytes();
    let mut words: Vec<(Vec<u8>, Option<u8>, Option<String>)> = vec![];
    let mut i = 0;
    let mut last = 0;
    let mut first = true;
    let mut push_plain = |words: &mut Vec<(Vec<u8>, Option<u8>, Option<String>)>, seg: &[u8], first: &mut bool| {
        let mut seg = seg;
        if *first {
            let n = seg.iter().take_while(|c| c.is_ascii_whitespace() || **c == 0x0b).count();
            seg = &seg[n..];
            *first = false;
        }
        if !seg.is_empty() {
            words.push((seg.to_vec(), None, None));
        }
    };
    while i + 1 < b.len() {
        if b[i] == b'=' && b[i + 1] == b'?' {
            let mut j = i + 2;
            while j < b.len() && b[j] != b'?' {
                j += 1;
            }
            if j + 2 < b.len() && matches!(b[j + 1], b'q' | b'Q' | b'b' | b'B') && b[j + 2] == b'?' {
                if let Some(e) = b[j + 3..].windows(2).position(|w| w == b"?=") {
                    let e = j + 3 + e;
                    push_plain(&mut words, &b[last..i], &mut first);
                    words.push((b[j + 3..e].to_vec(), Some(b[j + 1].to_ascii_lowercase()), Some(s[i + 2..j].to_ascii_lowercase())));
                    i = e + 2;
                    last = i;
                    continue;
                }
            }
        }
        i += 1;
    }
    if words.is_empty() && last == 0 {
        return Ok(s.to_string());
    }
    push_plain(&mut words, &b[last..], &mut first);
    let mut drop = vec![];
    for n in 2..words.len() {
        if words[n].1.is_some() && words[n - 2].1.is_some() && !words[n - 1].0.is_empty() && words[n - 1].0.iter().all(|c| c.is_ascii_whitespace()) {
            drop.push(n - 1);
        }
    }
    for d in drop.iter().rev() {
        words.remove(*d);
    }
    let mut coll: Vec<(Vec<u8>, Option<String>)> = vec![];
    for (w, enc, cs_) in words {
        let (bytes, charset) = match enc {
            None => (w, None),
            Some(b'q') => {
                let t: Vec<u8> = w.iter().map(|c| if *c == b'_' { b' ' } else { *c }).collect();
                let mut out = vec![];
                let mut k = 0;
                while k < t.len() {
                    if t[k] == b'=' && k + 2 < t.len() + 0 && t[k + 1].is_ascii_hexdigit() && t[k + 2].is_ascii_hexdigit() {
                        out.push(u8::from_str_radix(std::str::from_utf8(&t[k + 1..k + 3]).unwrap(), 16).unwrap());
                        k += 3;
                    } else {
                        out.push(t[k]);
                        k += 1;
                    }
                }
                (out, cs_)
            }
            Some(_) => {
                let mut w2 = w.clone();
                let pe = w2.len() % 4;
                if pe != 0 {
                    w2.extend_from_slice(&b"==="[..4 - pe]);
                }
                match cs::a2b_base64(&w2, false) {
                    Some(v) => (v, cs_),
                    None => bail!("dh-b64"),
                }
            }
        };
        match coll.last_mut() {
            Some(l) if l.1 == charset => {
                if charset.is_none() {
                    l.0.push(b' ');
                }
                l.0.extend_from_slice(&bytes);
            }
            _ => coll.push((bytes, charset)),
        }
    }
    let mut chunks: Vec<(String, Option<String>)> = vec![];
    for (bytes, charset) in coll {
        match &charset {
            None => {
                if !bytes.is_ascii() {
                    bail!("dh-ascii");
                }
                chunks.push((String::from_utf8(bytes).unwrap(), None));
            }
            Some(c) => {
                let cc = match cs::lookup(c) {
                    Some(x) => x,
                    None => bail!("dh-charset"),
                };
                if cc == cs::Cs::Ascii {
                    bail!("dh-us-ascii-ew");
                }
                let t = match cs::decode_strict(cc, &bytes) {
                    Some(t) => t,
                    None => bail!("dh-undecodable"),
                };
                chunks.push((t, Some("x".to_string())));
            }
        }
    }
    let nonctext = |c: char| crate::util::is_space(c) || c == '(' || c == ')' || c == '\\';
    let mut out = String::new();
    let mut lastcs: Option<()> = None;
    let mut lastspace = false;
    let mut any = false;
    for (string, charset) in chunks {
        let mut nextcs = charset.is_some();
        if any {
            let hasspace = string.chars().next().map_or(false, nonctext);
            if lastcs.is_some() {
                if !nextcs && !hasspace {
                    out.push(' ');
                    nextcs = false;
                }
            } else if nextcs && !lastspace {
                out.push(' ');
            }
        }
        lastspace = string.chars().last().map_or(false, nonctext);
        lastcs = if nextcs { Some(()) } else { None };
        out.push_str(&string);
        any = true;
    }
    Ok(out)
}

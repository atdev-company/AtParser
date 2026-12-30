// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use super::codecs;
use super::dm::*;
use crate::bail;
use crate::util::{is_space, strip, Bail};

fn find_ci(h: &str, from: usize, pat: &str) -> Option<usize> {
    let hb = h.as_bytes();
    let pb = pat.as_bytes();
    if from > hb.len() || pb.is_empty() {
        return None;
    }
    hb[from..].windows(pb.len()).position(|w| w.iter().zip(pb).all(|(a, b)| a.to_ascii_lowercase() == *b)).map(|p| p + from)
}
fn decode_text(data: &[u8]) -> R<String> {
    let off = std::env::var("ATPARSER_HCONV").unwrap_or_default();
    if off.contains("-html_enccompare") {
        bail!("html: enccompare off");
    }
    crate::e2e::web::read::decode(data, !off.contains("-html_enccp1252"))
}
const CP1252_80: [u32; 32] = [
    0x20AC, 0x81, 0x201A, 0x0192, 0x201E, 0x2026, 0x2020, 0x2021, 0x02C6, 0x2030, 0x0160, 0x2039, 0x0152, 0x8D, 0x017D, 0x8F, 0x90, 0x2018, 0x2019, 0x201C, 0x201D, 0x2022, 0x2013, 0x2014,
    0x02DC, 0x2122, 0x0161, 0x203A, 0x0153, 0x9D, 0x017E, 0x0178,
];
pub fn entities(s: &str, attr: bool) -> R<String> {
    use super::html5ent::ENT5;
    if !s.contains('&') {
        return Ok(s.to_string());
    }
    let c: Vec<char> = s.chars().collect();
    let mut out = String::with_capacity(s.len());
    let mut i = 0;
    while i < c.len() {
        if c[i] != '&' {
            out.push(c[i]);
            i += 1;
            continue;
        }
        let n = c.get(i + 1).copied();
        match n {
            Some('#') => {
                let mut j = i + 2;
                let hex = matches!(c.get(j), Some('x') | Some('X'));
                if hex {
                    j += 1;
                }
                let s0 = j;
                let mut v: u64 = 0;
                while j < c.len() && (if hex { c[j].is_ascii_hexdigit() } else { c[j].is_ascii_digit() }) {
                    v = (v * if hex { 16 } else { 10 } + c[j].to_digit(16).unwrap() as u64).min(0x1FFFFF);
                    j += 1;
                }
                if j == s0 {
                    out.extend(&c[i..s0]);
                    i = s0;
                    continue;
                }
                if c.get(j) == Some(&';') {
                    j += 1;
                }
                let v = v as u32;
                let ch = if v == 0 || v > 0x10FFFF || (0xD800..=0xDFFF).contains(&v) {
                    '\u{FFFD}'
                } else if (0x80..=0x9F).contains(&v) {
                    char::from_u32(CP1252_80[(v - 0x80) as usize]).unwrap()
                } else {
                    char::from_u32(v).unwrap()
                };
                out.push(ch);
                i = j;
            }
            Some(a) if a.is_ascii_alphanumeric() => {
                let maxl = (c.len() - i - 1).min(33);
                let mut hit: Option<(usize, &str)> = None;
                for l in (1..=maxl).rev() {
                    let cand: String = c[i + 1..i + 1 + l].iter().collect();
                    if let Ok(k) = ENT5.binary_search_by(|e| e.0.cmp(cand.as_str())) {
                        hit = Some((l, ENT5[k].1));
                        break;
                    }
                }
                match hit {
                    Some((l, v)) => {
                        let semi = c[i + l] == ';';
                        let nx = c.get(i + 1 + l).copied();
                        if !semi && attr && matches!(nx, Some(x) if x == '=' || x.is_ascii_alphanumeric()) {
                            out.push('&');
                            i += 1;
                        } else {
                            out.push_str(v);
                            i += 1 + l;
                        }
                    }
                    None => {
                        out.push('&');
                        i += 1;
                    }
                }
            }
            _ => {
                out.push('&');
                i += 1;
            }
        }
    }
    Ok(out)
}
struct Tag {
    name: String,
    attrs: Vec<(String, Option<String>)>,
    self_close: bool,
}
fn get<'a>(t: &'a Tag, k: &str) -> Option<&'a Option<String>> {
    t.attrs.iter().find(|(a, _)| a == k).map(|x| &x.1)
}
fn parse_tag(s: &str, start: usize) -> R<(Tag, usize)> {
    let b = s.as_bytes();
    let n = b.len();
    let mut i = start + 1;
    let ns = i;
    while i < n && !(is_space(b[i] as char) || b[i] == b'>' || b[i] == b'/') {
        if !b[i].is_ascii() || b[i] == b'<' || b[i] == b'"' || b[i] == b'\'' || b[i] == b'=' {
            bail!("html-tagname");
        }
        i += 1;
    }
    let name = s[ns..i].to_ascii_lowercase();
    let mut attrs: Vec<(String, Option<String>)> = vec![];
    let mut self_close = false;
    loop {
        while i < n && is_space(b[i] as char) {
            i += 1;
        }
        if i >= n {
            bail!("html-tag-eof");
        }
        if b[i] == b'>' {
            i += 1;
            break;
        }
        if b[i] == b'/' {
            if i + 1 < n && b[i + 1] == b'>' {
                self_close = true;
                i += 2;
                break;
            }
            bail!("html-slash");
        }
        let a0 = i;
        while i < n && !(is_space(b[i] as char) || b[i] == b'=' || b[i] == b'>' || b[i] == b'/') {
            if !b[i].is_ascii() || b[i] == b'<' || b[i] == b'"' || b[i] == b'\'' {
                bail!("html-attrname");
            }
            i += 1;
        }
        if i == a0 {
            bail!("html-attr-empty");
        }
        let an = s[a0..i].to_ascii_lowercase();
        while i < n && is_space(b[i] as char) {
            i += 1;
        }
        let mut val: Option<String> = None;
        if i < n && b[i] == b'=' {
            i += 1;
            while i < n && is_space(b[i] as char) {
                i += 1;
            }
            if i >= n {
                bail!("html-tag-eof");
            }
            if b[i] == b'"' || b[i] == b'\'' {
                let q = b[i];
                let v0 = i + 1;
                let e = match b[v0..].iter().position(|c| *c == q) {
                    Some(p) => v0 + p,
                    None => bail!("html-quote"),
                };
                let raw = &s[v0..e];
                if raw.contains('\0') {
                    bail!("html-attr-chars");
                }
                val = Some(entities(raw, true)?);
                i = e + 1;
            } else {
                let v0 = i;
                while i < n && !(is_space(b[i] as char) || b[i] == b'>') {
                    if b[i] == b'<' || b[i] == b'"' || b[i] == b'\'' || b[i] == b'`' || b[i] == b'=' {
                        bail!("html-unquoted");
                    }
                    i += 1;
                }
                if s[v0..i].ends_with('/') {
                    bail!("html-unquoted-slash");
                }
                val = Some(entities(&s[v0..i], true)?);
            }
        }
        if !attrs.iter().any(|(a, _)| *a == an) {
            attrs.push((an, val));
        }
    }
    Ok((Tag { name, attrs, self_close }, i))
}
const HTML_NAME: [(&str, &str); 55] = [
    ("author", "authors"),
    ("description", "description"),
    ("keywords", "keywords"),
    ("generator", "application"),
    ("dc.title", "title"),
    ("dcterms.title", "title"),
    ("dc.creator", "authors"),
    ("dcterms.creator", "authors"),
    ("dc.subject", "keywords"),
    ("dcterms.subject", "keywords"),
    ("dc.description", "description"),
    ("dcterms.description", "description"),
    ("dc.publisher", "publisher"),
    ("dcterms.publisher", "publisher"),
    ("dc.language", "language"),
    ("dcterms.language", "language"),
    ("dc.date", "created"),
    ("dcterms.created", "created"),
    ("dcterms.issued", "created"),
    ("dcterms.modified", "modified"),
    ("dc.date.created", "created"),
    ("dc.date.modified", "modified"),
    ("dc.rights", "rights"),
    ("dcterms.rights", "rights"),
    ("dc.identifier", "identifier"),
    ("dcterms.identifier", "identifier"),
    ("dc.type", "category"),
    ("copyright", "rights"),
    ("date", "created"),
    ("last-modified", "modified"),
    ("subject", "subject"),
    ("category", "category"),
    ("language", "language"),
    ("og:title", "title"),
    ("og:description", "description"),
    ("og:locale", "language"),
    ("og:site_name", "publisher"),
    ("article:author", "authors"),
    ("article:published_time", "created"),
    ("article:modified_time", "modified"),
    ("article:section", "category"),
    ("article:tag", "keywords"),
    ("citation_title", "title"),
    ("citation_author", "authors"),
    ("citation_publication_date", "created"),
    ("citation_date", "created"),
    ("citation_publisher", "publisher"),
    ("citation_keywords", "keywords"),
    ("citation_language", "language"),
    ("twitter:title", "title"),
    ("twitter:description", "description"),
    ("~", "~"),
    ("~", "~"),
    ("~", "~"),
    ("~", "~"),
];
pub fn html(path: &str) -> R<Dm> {
    let data = crate::e2e::detect::metadata_bytes(path)?;
    let mut text = decode_text(&data)?;
    {
        let t = text.trim_start_matches(is_space);
        if t.starts_with("<?xml") {
            if let Some(e) = t.find('>') {
                if t[..e].ends_with('?') && !t[5..e].contains('>') {
                    text = t[e + 1..].to_string();
                }
            }
        }
    }
    let mut m = Dm::new();
    if strip(&text).is_empty() {
        return Ok(m);
    }
    if text.contains('\r') {
        text = text.replace("\r\n", "\n").replace('\r', "\n");
    }
    if text.contains('\0') {
        bail!("html-nul");
    }
    let s = text.as_str();
    let b = s.as_bytes();
    let n = b.len();
    let mut i = 0;
    let mut tags_seen = 0usize;
    let mut root_lang: Option<Option<String>> = None;
    let mut html_attrs: Option<Vec<(String, Option<String>)>> = None;
    let mut title: Option<Option<String>> = None;
    let mut metas: Vec<Vec<(String, Option<String>)>> = vec![];
    let mut any_element = false;
    let mut seen_content = false;
    while i < n {
        if b[i] != b'<' {
            if !is_space(b[i] as char) && html_attrs.is_none() && tags_seen == 0 {
                seen_content = true;
            }
            i += 1;
            continue;
        }
        if s[i..].starts_with("<!--") {
            match s[i + 4..].find("-->") {
                Some(e) => {
                    i = i + 4 + e + 3;
                    continue;
                }
                None => bail!("html-comment-unclosed"),
            }
        }
        if s[i..].starts_with("<!") {
            if find_ci(s, i, "<!doctype") == Some(i) {
                match s[i..].find('>') {
                    Some(e) => {
                        i += e + 1;
                        continue;
                    }
                    None => bail!("html-doctype"),
                }
            }
            if s[i..].starts_with("<![CDATA[") {
                bail!("html-bang");
            }
            match s[i..].find('>') {
                Some(e) => {
                    i += e + 1;
                    continue;
                }
                None => bail!("html-bang"),
            }
        }
        if i + 1 < n && b[i + 1] == b'/' {
            let mut j = i + 2;
            if j < n && b[j].is_ascii_alphabetic() {
                while j < n && b[j] != b'>' {
                    j += 1;
                }
                if j >= n {
                    bail!("html-endtag");
                }
                i = j + 1;
                continue;
            }
            bail!("html-endtag-odd");
        }
        if i + 1 < n && b[i + 1].is_ascii_alphabetic() {
            let (tag, e) = parse_tag(s, i)?;
            tags_seen += 1;
            match tag.name.as_str() {
                "html" => {
                    if tags_seen != 1 || html_attrs.is_some() || seen_content {
                        bail!("html-html-not-first");
                    }
                    html_attrs = Some(tag.attrs.clone());
                    root_lang = Some(None);
                }
                "title" => {
                    if tag.self_close {
                        bail!("html-title-selfclose");
                    }
                    let mut from = e;
                    let close = loop {
                        match find_ci(s, from, "</title") {
                            Some(c) => {
                                let nx = s.as_bytes().get(c + 7).copied();
                                if matches!(nx, Some(b' ') | Some(b'\t') | Some(b'\n') | Some(b'/') | Some(b'>')) {
                                    break c;
                                }
                                if nx.is_none() {
                                    bail!("html-title-unclosed");
                                }
                                from = c + 7;
                            }
                            None => bail!("html-title-unclosed"),
                        }
                    };
                    let inner = &s[e..close];
                    if title.is_none() {
                        let t = entities(inner, false)?;
                        title = Some(clean(&t));
                    }
                    match s[close..].find('>') {
                        Some(x) => i = close + x + 1,
                        None => bail!("html-title-endtag"),
                    }
                    any_element = true;
                    continue;
                }
                "meta" => {
                    if tag.attrs.iter().any(|(k, v)| matches!(k.as_str(), "name" | "property" | "itemprop" | "http-equiv" | "content") && v.is_none()) {
                        bail!("html-meta-valueless");
                    }
                    metas.push(tag.attrs.clone());
                }
                "script" | "style" => {
                    if !tag.self_close {
                        let pat = format!("</{}", tag.name);
                        match find_ci(s, e, &pat) {
                            Some(c) => match s[c..].find('>') {
                                Some(x) => {
                                    i = c + x + 1;
                                    any_element = true;
                                    continue;
                                }
                                None => bail!("html-script-end"),
                            },
                            None => bail!("html-script-unclosed"),
                        }
                    }
                }
                "xmp" | "plaintext" | "listing" => bail!("html-special-element"),
                _ => {}
            }
            any_element = true;
            i = e;
            continue;
        }
        bail!("html-lt");
    }
    if !any_element {
        bail!("html-no-element");
    }
    m.std("html-head");
    let lang: Option<String> = match &html_attrs {
        Some(a) => {
            let g = |k: &str| a.iter().find(|(x, _)| x == k).and_then(|x| x.1.clone()).filter(|v| !v.is_empty());
            g("lang").or_else(|| g("xml:lang"))
        }
        None => None,
    };
    let _ = root_lang;
    m.raw("html-head", "html@lang", MV::os(lang.clone()));
    let t = title.clone().flatten();
    m.raw("html-head", "title", MV::os(t.clone()));
    m.put_str("title", t.as_deref());
    let mut multi: Vec<(String, Vec<(String, Vec<String>)>)> = vec![];
    for el in &metas {
        let g = |k: &str| el.iter().find(|(x, _)| x == k).and_then(|x| x.1.clone());
        let nm = [g("name"), g("property"), g("itemprop")].into_iter().flatten().find(|x| !x.is_empty()).unwrap_or_default();
        let nm = strip(&nm);
        if !nm.is_ascii() {
            bail!("html-name-unicode");
        }
        let name = nm.to_lowercase();
        let heq = g("http-equiv").unwrap_or_default();
        let heq = strip(&heq);
        if !heq.is_ascii() {
            bail!("html-heq-unicode");
        }
        let heq = heq.to_lowercase();
        let content = g("content");
        if !heq.is_empty() {
            m.raw("html-head", &format!("http-equiv:{}", heq), MV::os(content.clone()));
            if heq == "content-language" {
                let c = content.clone().unwrap_or_default();
                m.put_str("language", Some(c.split(',').next().unwrap_or("")));
            } else if heq == "last-modified" {
                m.put_date("modified", content.as_deref())?;
            }
            continue;
        }
        let content = match (name.is_empty(), content) {
            (false, Some(c)) => c,
            _ => continue,
        };
        let key = match multi.iter().find(|(f, _)| *f == name) {
            Some((_, d)) => format!("{}#{}", name, d.len()),
            None => name.clone(),
        };
        m.raw("html-head", &key, MV::s(&content));
        let f = HTML_NAME.iter().find(|(a, _)| *a == name && *a != "~").map(|x| x.1);
        match f {
            Some(f @ ("authors" | "keywords")) => {
                let pos = match multi.iter().position(|(a, _)| a == f) {
                    Some(p) => p,
                    None => {
                        multi.push((f.to_string(), vec![]));
                        multi.len() - 1
                    }
                };
                let d = &mut multi[pos].1;
                match d.iter_mut().find(|(a, _)| *a == name) {
                    Some(e) => e.1.push(content),
                    None => d.push((name.clone(), vec![content])),
                }
            }
            Some(f) => match f {
                "created" | "modified" => m.put_date(f, Some(&content))?,
                _ => m.put_str(f, Some(&content)),
            },
            None => {
                let pre = ["dc", "dcterms", "og", "article", "citation_"].iter().any(|p| {
                    name.starts_with(p) && name[p.len()..].chars().next().map_or(false, |c| matches!(c, '.' | ':' | '_'))
                });
                if !pre && !matches!(name.as_str(), "viewport" | "robots" | "theme-color" | "format-detection" | "referrer" | "google-site-verification") {
                    m.custom(Some(&name), MV::os(clean(&content)));
                }
            }
        }
    }
    for f in ["authors", "keywords"] {
        let src: Vec<(String, Vec<String>)> = multi.iter().find(|(a, _)| a == f).map(|x| x.1.clone()).unwrap_or_default();
        let order: &[&str] = if f == "authors" { &["author", "dc.creator", "dcterms.creator", "citation_author", "article:author"] } else { &["keywords", "dc.subject", "dcterms.subject", "citation_keywords", "article:tag"] };
        for k in order {
            if let Some((_, vals)) = src.iter().find(|(a, _)| a == k) {
                if !vals.is_empty() {
                    let lst: Vec<String> = if f == "authors" {
                        let mut v = vec![];
                        for x in vals {
                            v.extend(split_list(&[x], true));
                        }
                        v
                    } else {
                        let it: Vec<&str> = vals.iter().map(|x| x.as_str()).collect();
                        split_list(&it, false)
                    };
                    let it: Vec<&str> = lst.iter().map(|x| x.as_str()).collect();
                    m.put_items(f, &it);
                    break;
                }
            }
        }
    }
    if let Some(l) = &lang {
        if let Some(c) = clean(l) {
            m.set_str("language", Some(c), true);
        }
    }
    Ok(m)
}

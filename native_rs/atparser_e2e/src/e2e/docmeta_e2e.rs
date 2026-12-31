// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use super::chrome::Chrome;
use crate::bail;
use crate::docmeta::{self, Meta as OMeta, PV};
use crate::docmeta2::dm::{clean, Dm, DATE_FIELDS, MV, STR_FIELDS};
use crate::docmeta2::{self, mdstruct};
use crate::emit::intern_pub;
use crate::util::R;
use crate::val::{dict, list, s as vs, V};
use std::collections::HashSet;

pub static TOC: std::sync::RwLock<Option<HashSet<String>>> = std::sync::RwLock::new(None);
pub fn set_toc(w: HashSet<String>) {
    *TOC.write().unwrap() = Some(w);
}
pub const STANDARDS: &[(&str, &str)] = &[
    ("docx", "ooxml"), ("docm", "ooxml"), ("dotx", "ooxml"), ("xlsx", "ooxml"), ("xlsm", "ooxml"), ("pptx", "ooxml"), ("pptm", "ooxml"),
    ("odt", "odf"), ("ods", "odf"), ("odp", "odf"), ("ott", "odf"), ("ots", "odf"), ("otp", "odf"), ("doc", "ole2"), ("xls", "ole2"),
    ("ppt", "ole2"), ("hwp", "ole2"), ("hwpx", "hwpx"), ("rtf", "rtf"), ("pdf", "pdf"), ("epub", "epub"), ("eml", "mail"), ("msg", "mail"),
    ("html", "html"), ("htm", "html"), ("xhtml", "html"), ("png", "image"), ("jpg", "image"), ("jpeg", "image"), ("tif", "image"),
    ("tiff", "image"), ("gif", "image"), ("bmp", "image"), ("webp", "image"), ("csv", "text"), ("tsv", "text"), ("txt", "text"), ("md", "text"),
];
fn pv_mv(p: &PV) -> MV {
    match p {
        PV::S(s) => MV::S(s.clone()),
        PV::I(i) => MV::I(*i),
        PV::B(b) => MV::B(*b),
        PV::F(f) => MV::F(*f),
    }
}
fn from_meta(m: &OMeta, slide: Option<i64>, sheet: Option<i64>, names: Option<Vec<String>>) -> Dm {
    let mut d = Dm::new();
    for (k, v) in m.strs.iter() {
        if let Some(i) = STR_FIELDS.iter().position(|x| x == k) {
            d.strs[i] = v.clone();
        }
    }
    for (k, v) in m.dates.iter() {
        if let Some(i) = DATE_FIELDS.iter().position(|x| x == k) {
            d.dates[i] = v.clone();
        }
    }
    d.authors = m.authors.clone();
    d.keywords = m.keywords.clone();
    d.page_count = m.page_count;
    d.slide_count = slide;
    d.sheet_count = sheet;
    d.sheet_names = names;
    d.stated = m.stated.iter().map(|(k, v)| (k.to_string(), *v)).collect();
    d.custom = m.custom.iter().map(|(k, v)| (k.clone(), pv_mv(v))).collect();
    d.raw = m.raw.iter().map(|(s, kv)| (s.to_string(), kv.iter().map(|(k, v)| (k.clone(), pv_mv(v))).collect())).collect();
    d.standards = m.standards.iter().map(|s| s.to_string()).collect();
    d
}
const CUSTOM_PLAIN: &[&str] = &["company", "manager", "category"];
fn custom_field(k: &str) -> Option<&'static str> {
    Some(match k {
        "company" => "company",
        "manager" => "manager",
        "category" => "category",
        "contentstatus" => "content_status",
        "identifier" => "identifier",
        "language" => "language",
        "version" | "revision" => "revision",
        "lastprinted" => "printed",
        "subject" => "subject",
        "title" => "title",
        "keywords" => "keywords",
        "creator" => "authors",
        "description" => "description",
        "lastmodifiedby" => "last_modified_by",
        "publisher" => "publisher",
        "rights" => "rights",
        _ => return None,
    })
}
fn is_word(c: char) -> bool {
    crate::unitab2::is_w(c)
}
fn custom_to_fields(m: &mut Dm) -> R<()> {
    let names: Vec<String> = m.custom.iter().map(|e| e.0.clone()).collect();
    for name in names {
        let pre = "OOXMLCoreProperty";
        let tail = name.strip_prefix(pre).filter(|t| !t.is_empty() && t.chars().all(is_word));
        let mm = tail.is_some();
        let key = tail.unwrap_or(&name).to_lowercase();
        if !mm && !CUSTOM_PLAIN.contains(&key.as_str()) {
            continue;
        }
        let f = match custom_field(&key) {
            Some(f) => f,
            None => continue,
        };
        let v = m.custom.iter().find(|e| e.0 == name).unwrap().1.clone();
        let cur_truthy = match f {
            "authors" | "keywords" => true,
            "printed" | "created" | "modified" => DATE_FIELDS.iter().position(|x| *x == f).map_or(false, |i| m.dates[i].as_ref().map_or(false, |s| !s.is_empty())),
            "page_count" => false,
            _ => m.get_str(f).map_or(false, |s| !s.is_empty()),
        };
        if cur_truthy && f != "authors" && f != "keywords" {
            m.custom.retain(|e| e.0 != name);
            continue;
        }
        let val: MV = match v {
            MV::I(i) => MV::S(i.to_string()),
            MV::B(b) => MV::S(if b { "True" } else { "False" }.to_string()),
            MV::F(_) => bail!("custom float"),
            x => x,
        };
        match f {
            "authors" | "keywords" => match &val {
                MV::S(s) => m.put_split(f, Some(s)),
                MV::L(l) => {
                    let mut items: Vec<String> = vec![];
                    for x in l {
                        match x {
                            MV::S(s) => items.push(s.clone()),
                            _ => bail!("custom list item"),
                        }
                    }
                    let r: Vec<&str> = items.iter().map(|s| s.as_str()).collect();
                    m.put_items(f, &r);
                }
                _ => bail!("custom author type"),
            },
            "printed" => match &val {
                MV::S(s) => m.put_date(f, Some(s))?,
                _ => bail!("custom date type"),
            },
            _ => match &val {
                MV::S(s) => m.put_str(f, Some(s)),
                _ => bail!("custom str type"),
            },
        }
        m.custom.retain(|e| e.0 != name);
    }
    Ok(())
}
thread_local! {
    static STYLES_LANG: std::cell::RefCell<Option<(String, Option<Option<String>>)>> = std::cell::RefCell::new(None);
}
pub fn set_styles_lang(v: Option<(String, Option<Option<String>>)>) {
    STYLES_LANG.with(|c| *c.borrow_mut() = v);
}
fn styles_lang_of(path: &str) -> Option<Option<String>> {
    STYLES_LANG.with(|c| c.borrow().as_ref().filter(|e| e.0 == path).and_then(|e| e.1.clone()))
}
fn lcid(n: u32) -> Option<&'static str> {
    Some(match n {
        0x0412 => "ko-KR", 0x0409 => "en-US", 0x0809 => "en-GB", 0x0411 => "ja-JP", 0x0804 => "zh-CN", 0x0404 => "zh-TW", 0x0407 => "de-DE",
        0x040C => "fr-FR", 0x0C0A => "es-ES", 0x0410 => "it-IT", 0x0419 => "ru-RU", 0x0416 => "pt-BR",
        _ => return None,
    })
}
fn default_styles(t: &str) -> Option<String> {
    let tag_end = |from: usize| -> Option<usize> {
        let mut q = 0u8;
        for (i, &c) in t.as_bytes().iter().enumerate().skip(from) {
            if q != 0 {
                if c == q {
                    q = 0;
                }
            } else if c == b'"' || c == b'\'' {
                q = c;
            } else if c == b'>' {
                return Some(i + 1);
            }
        }
        None
    };
    if t.contains("<![CDATA[") || t.contains("<!DOCTYPE") {
        return None;
    }
    let mut root = t.find('<')?;
    while matches!(t.as_bytes().get(root + 1), Some(b'?') | Some(b'!')) {
        root += 1 + t[root + 1..].find('<')?;
    }
    let root_end = tag_end(root)?;
    let name = t[root + 1..root_end - 1].split(|c: char| c.is_ascii_whitespace() || c == '/').next()?;
    let mut out = t[root..root_end].to_string();
    if out.ends_with("/>") {
        return Some(out);
    }
    let mut at = root_end;
    while let Some(k) = memchr::memmem::find(t[at..].as_bytes(), b"default-style") {
        let k = at + k;
        at = k + "default-style".len();
        let open = t[..k].rfind('<')?;
        let prefix = &t[open + 1..k];
        let is_start = (prefix.is_empty() || (prefix.ends_with(':') && !prefix.contains(|c: char| c.is_ascii_whitespace() || c == '/' || c == '>')))
            && matches!(t.as_bytes().get(at), Some(b'>') | Some(b'/') | Some(b' ') | Some(b'\t') | Some(b'\r') | Some(b'\n'));
        if !is_start {
            continue;
        }
        let mut end = tag_end(open)?;
        if !t[..end].ends_with("/>") {
            let close = format!("</{}default-style", prefix);
            let c = end + t[end..].find(&close)?;
            end = tag_end(c)?;
        }
        out.push_str(&t[open..end]);
        at = end;
    }
    out.push_str("</");
    out.push_str(name);
    out.push('>');
    Some(out)
}
fn odf_lang(path: &str) -> R<Option<String>> {
    use crate::xmlt::*;
    let z = super::detect::zip(path)?;
    for part in ["styles.xml", "content.xml"] {
        if !z.has(part) {
            continue;
        }
        let raw = z.read(part)?;
        if memchr::memmem::find(&raw, b"default-style").is_none() {
            continue;
        }
        let t = match String::from_utf8(raw) {
            Ok(t) => t,
            Err(_) => bail!("odf styles non-utf8"),
        };
        let t = super::odtr::rd::no_comments(&t);
        let small = default_styles(&t);
        let doc = match small.as_deref().map(parse) {
            Some(Ok(d)) => d,
            _ => parse(&t)?,
        };
        for ds in doc.root().descendants().filter(|e| e.is_element() && ln(*e) == "default-style") {
            if matches!(attr(Some(ds), "family"), Some("paragraph") | Some("text") | Some("graphic")) {
                let tp = ds.children().find(|e| e.is_element() && ln(*e) == "text-properties");
                if let Some(tp) = tp {
                    let (lang, ctry) = (attr(Some(tp), "language"), attr(Some(tp), "country"));
                    let v = match (lang, ctry) {
                        (Some(l), Some(c)) if !l.is_empty() && !c.is_empty() && c.to_lowercase() != "none" => docmeta::lang_ok(Some(&format!("{}-{}", l, c)))?,
                        (l, _) => docmeta::lang_ok(l)?,
                    };
                    if v.is_some() {
                        return Ok(v);
                    }
                }
            }
        }
    }
    Ok(None)
}
fn rtf_lang(path: &str) -> R<Option<String>> {
    let data = super::detect::metadata_prefix(path, 8192)?;
    let buf = &data[..data.len().min(8192)];
    if let Some(p) = memchr::memmem::find(&buf, b"\\deflang") {
        let d: Vec<u8> = buf[p + 8..].iter().take_while(|b| b.is_ascii_digit()).copied().collect();
        if !d.is_empty() {
            let n: u64 = std::str::from_utf8(&d).unwrap().parse().map_err(|_| crate::util::Bail("deflang".into()))?;
            return Ok(lcid((n & 0xFFFF) as u32).map(|s| s.to_string()));
        }
    }
    Ok(None)
}

pub fn mv_v(m: &MV) -> V {
    match m {
        MV::N => V::None,
        MV::B(b) => V::Bool(*b),
        MV::I(i) => V::Int(*i),
        MV::F(f) => V::Float(*f),
        MV::S(s) => vs(s),
        MV::L(l) => list(l.iter().map(mv_v).collect()),
        MV::D(d) => dict(d.iter().map(|(k, v)| (intern_pub(k), mv_v(v))).collect()),
    }
}
fn ostr(o: &Option<String>) -> V {
    match o {
        Some(s) => vs(s),
        None => V::None,
    }
}
pub fn title(path: &str, fmt: &str) -> R<Option<String>> {
    let mut m: Dm = match fmt {
        "xlsx" => {
            let z = super::detect::zip(path)?;
            let x = docmeta2::ooxml_x(&z, fmt)?;
            from_meta(&x.m, x.slide_count, x.sheet_count, x.sheet_names)
        }
        "ods" => docmeta2::odf::odf_meta(path)?,
        "xls" => docmeta2::ole::ole2(path, fmt)?,
        _ => bail!("title: format"),
    };
    if !m.errors.is_empty() {
        bail!("docmeta reader errors");
    }
    if m.get_str("title").map_or(true, |t| t.is_empty()) {
        custom_to_fields(&mut m)?;
    }
    Ok(m.get_str("title").cloned())
}
pub fn extract(path: &str, fmt: &str, md: &str, n_pages: Option<i64>, chrome: Option<(Option<Vec<String>>, Option<Vec<String>>)>) -> R<V> {
    let fmt = fmt.to_lowercase();
    let std = match STANDARDS.iter().find(|e| e.0 == fmt) {
        Some(e) => e.1,
        None => bail!("no metadata standard"),
    };
    let mut lang_from_reader: Option<Option<String>> = None;
    let mut m: Dm = match std {
        "ooxml" if fmt == "docx" => {
            let z = super::detect::zip(path)?;
            let om = docmeta::ooxml_docx(&z, &fmt)?;
            lang_from_reader = Some(docmeta::lang_docx(&z, styles_lang_of(path))?);
            from_meta(&om, None, None, None)
        }
        "ooxml" if matches!(fmt.as_str(), "pptx" | "pptm" | "xlsx" | "xlsm") => {
            let z = super::detect::zip(path)?;
            let x = docmeta2::ooxml_x(&z, &fmt)?;
            if fmt.starts_with("ppt") {
                lang_from_reader = Some(docmeta2::lang_pptx(&z)?);
            } else {
                lang_from_reader = Some(None);
            }
            from_meta(&x.m, x.slide_count, x.sheet_count, x.sheet_names)
        }
        "hwpx" => {
            let z = super::detect::zip(path)?;
            let x = docmeta2::hwpx_x(&z)?;
            from_meta(&x.m, x.slide_count, x.sheet_count, x.sheet_names)
        }
        "odf" => docmeta2::odf::odf(path, &fmt)?,
        "text" => docmeta2::text::text(path, &fmt)?,
        "epub" => docmeta2::epub::epub(path)?,
        "rtf" => docmeta2::rtf::rtf(path)?,
        "pdf" => docmeta2::pdf::pdf(path)?,
        "ole2" => docmeta2::ole::ole2(path, &fmt)?,
        "html" => docmeta2::html::html(path)?,
        "mail" => {
            if fmt == "msg" {
                docmeta2::mail::msg(path)?
            } else {
                docmeta2::mail::eml(path)?
            }
        }
        _ => bail!("docmeta std not ported"),
    };
    if m.errors.iter().any(|e| !e.starts_with(docmeta2::epub::COMMENT_ERROR)) {
        bail!("docmeta reader errors");
    }
    custom_to_fields(&mut m)?;
    if m.get_str("language").is_none() && matches!(std, "ooxml" | "odf" | "rtf") {
        match std {
            "rtf" => {
                if let Some(v) = rtf_lang(path)? {
                    m.put_str("language", Some(&v));
                    m.std("rtf-deflang");
                }
            }
            "ooxml" => {
                let v = match lang_from_reader {
                    Some(v) => v,
                    None => bail!("ooxml lang"),
                };
                if let Some(v) = v {
                    if !v.is_empty() {
                        m.put_str("language", Some(&v));
                        m.std("ooxml-lang");
                    }
                }
            }
            _ => {
                if let Some(v) = odf_lang(path)? {
                    m.put_str("language", Some(&v));
                    m.std("odf-lang");
                }
            }
        }
    }
    let structure = {
        let g = TOC.read().unwrap();
        match g.as_ref() {
            Some(t) => mdstruct::md_structure(md, n_pages, t, true)?,
            None => bail!("toc words not installed"),
        }
    };
    let mut sheet_count = m.sheet_count;
    if m.sheet_names.is_some() && sheet_count.is_none() {
        sheet_count = Some(m.sheet_names.as_ref().unwrap().len() as i64);
    }
    let sl = |l: &Vec<String>| list(l.iter().map(|s| vs(s)).collect());
    let io = |o: Option<i64>| o.map_or(V::None, V::Int);
    let sidx = |f: &str| STR_FIELDS.iter().position(|x| *x == f).unwrap();
    let didx = |f: &str| DATE_FIELDS.iter().position(|x| *x == f).unwrap();
    let st = |f: &str| ostr(&m.strs[sidx(f)]);
    let dt = |f: &str| ostr(&m.dates[didx(f)]);
    let (ph, pf) = match &chrome {
        Some((h, f)) => (h.clone(), f.clone()),
        None => (None, None),
    };
    let ol = |o: &Option<Vec<String>>| o.as_ref().map_or(V::None, |l| sl(l));
    let out: Vec<(&'static str, V)> = vec![
        ("schema", vs("atparser.metadata/2")),
        ("standards", sl(&m.standards)),
        ("title", st("title")),
        ("subject", st("subject")),
        ("description", st("description")),
        ("authors", sl(&m.authors)),
        ("keywords", sl(&m.keywords)),
        ("language", st("language")),
        ("created", dt("created")),
        ("modified", dt("modified")),
        ("printed", dt("printed")),
        ("last_modified_by", st("last_modified_by")),
        ("category", st("category")),
        ("revision", st("revision")),
        ("content_status", st("content_status")),
        ("identifier", st("identifier")),
        ("publisher", st("publisher")),
        ("rights", st("rights")),
        ("template", st("template")),
        ("application", st("application")),
        ("producer", st("producer")),
        ("company", st("company")),
        ("manager", st("manager")),
        ("page_count", io(m.page_count)),
        ("slide_count", io(m.slide_count)),
        ("sheet_count", io(sheet_count)),
        ("sheet_names", m.sheet_names.as_ref().map_or(V::None, |l| sl(l))),
        ("stated", dict(m.stated.iter().map(|(k, v)| (intern_pub(k), V::Int(*v))).collect())),
        ("structure", structure),
        ("page_header", ol(&ph)),
        ("page_footer", ol(&pf)),
        ("email", mv_v(&m.email)),
        ("image", mv_v(&m.image)),
        ("text", mv_v(&m.text)),
        ("custom", dict(m.custom.iter().map(|(k, v)| (intern_pub(k), mv_v(v))).collect())),
        ("raw", dict(m.raw.iter().map(|(s, kv)| (intern_pub(s), dict(kv.iter().map(|(k, v)| (intern_pub(k), mv_v(v))).collect()))).collect())),
        ("errors", sl(&m.errors)),
    ];
    let _ = clean;
    Ok(dict(out))
}
pub fn legacy_fill(doc: &V, md: &V) {
    for (k, f) in [("title", "title"), ("author", "authors"), ("creation date", "created"), ("modification date", "modified")] {
        let empty = match doc.get(k) {
            None | Some(V::None) => true,
            Some(V::Str(s)) => s.is_empty(),
            _ => false,
        };
        if empty {
            let v = md.get(f);
            let s = match v {
                Some(V::List(l)) => {
                    let l = l.borrow();
                    if l.is_empty() {
                        None
                    } else {
                        Some(l.iter().map(|x| if let V::Str(s) = x { s.to_string() } else { String::new() }).collect::<Vec<_>>().join("; "))
                    }
                }
                Some(V::Str(s)) if !s.is_empty() => Some(s.to_string()),
                _ => None,
            };
            if let Some(s) = s {
                doc.set(intern_pub(k), vs(&s));
            }
        }
    }
}
#[allow(dead_code)]
fn _u() {
    let _ = list;
}

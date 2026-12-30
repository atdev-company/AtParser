// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use crate::bail;
use crate::util::*;
use crate::xmlt::*;
use crate::zipr::Zip;
use std::collections::HashSet;
use std::rc::Rc;

#[derive(Clone, Debug)]
pub enum PV {
    S(String),
    I(i64),
    B(bool),
    F(f64),
}

#[derive(Default)]
pub struct Meta {
    pub strs: Vec<(&'static str, Option<String>)>,
    pub dates: Vec<(&'static str, Option<String>)>,
    pub authors: Vec<String>,
    pub keywords: Vec<String>,
    pub page_count: Option<i64>,
    pub stated: Vec<(&'static str, i64)>,
    pub custom: Vec<(String, PV)>,
    pub raw: Vec<(&'static str, Vec<(String, PV)>)>,
    pub standards: Vec<&'static str>,
}

const STR_FIELDS: [&str; 16] = [
    "title", "subject", "description", "language", "last_modified_by", "category", "revision", "content_status", "identifier", "publisher", "rights",
    "template", "application", "producer", "company", "manager",
];
const DATE_FIELDS: [&str; 3] = ["created", "modified", "printed"];

impl Meta {
    pub fn new() -> Meta {
        Meta {
            strs: STR_FIELDS.iter().map(|k| (*k, None)).collect(),
            dates: DATE_FIELDS.iter().map(|k| (*k, None)).collect(),
            ..Default::default()
        }
    }
    pub(crate) fn str_slot(&mut self, f: &str) -> Option<&mut Option<String>> {
        self.strs.iter_mut().find(|(k, _)| *k == f).map(|x| &mut x.1)
    }
    pub(crate) fn get_str(&self, f: &str) -> Option<&String> {
        self.strs.iter().find(|(k, _)| *k == f).and_then(|x| x.1.as_ref())
    }
    pub(crate) fn put(&mut self, field: &str, value: Option<String>) -> R<()> {
        match field {
            "created" | "modified" | "printed" => {
                let v = match value {
                    None => None,
                    Some(s) => norm_date(&s)?,
                };
                if let Some(v) = v {
                    let sl = self.dates.iter_mut().find(|(k, _)| *k == field).unwrap();
                    if sl.1.is_none() {
                        sl.1 = Some(v);
                    }
                }
            }
            "authors" | "keywords" => {
                let lst = split_list(value.as_deref(), field == "authors");
                self.put_list(field, lst);
            }
            "page_count" => {
                let v = match value {
                    None => None,
                    Some(s) => int_f(&s)?,
                };
                if let Some(v) = v {
                    if v > 0 && self.page_count.is_none() {
                        self.page_count = Some(v);
                    }
                }
            }
            _ => {
                if let Some(v) = value {
                    if let Some(sl) = self.str_slot(field) {
                        if sl.is_none() {
                            *sl = Some(v);
                        }
                    }
                }
            }
        }
        Ok(())
    }
    pub(crate) fn put_list(&mut self, field: &str, lst: Vec<String>) {
        if lst.is_empty() {
            return;
        }
        let tgt = if field == "authors" { &mut self.authors } else { &mut self.keywords };
        if tgt.is_empty() {
            let mut out: Vec<String> = Vec::new();
            for x in lst {
                if !out.contains(&x) {
                    out.push(x);
                }
            }
            *tgt = out;
        }
    }
    pub(crate) fn stat(&mut self, key: &'static str, value: &str) -> R<()> {
        let v = int_f(value)?;
        if let Some(v) = v {
            if v >= 0 && !self.stated.iter().any(|(k, _)| *k == key) {
                self.stated.push((key, v));
            }
        }
        Ok(())
    }
    pub(crate) fn raw(&mut self, std: &'static str, key: &str, value: Option<PV>) {
        let value = match value {
            None => return,
            Some(PV::S(s)) => {
                if s.chars().count() > 2000 {
                    let mut t: String = s.chars().take(2000).collect();
                    t.push_str("...");
                    PV::S(t)
                } else {
                    PV::S(s)
                }
            }
            Some(x) => x,
        };
        let pos = match self.raw.iter().position(|(k, _)| *k == std) {
            Some(p) => p,
            None => {
                self.raw.push((std, Vec::new()));
                self.raw.len() - 1
            }
        };
        let m = &mut self.raw[pos].1;
        if let Some(e) = m.iter_mut().find(|(k, _)| k == key) {
            e.1 = value;
        } else {
            m.push((key.to_string(), value));
        }
    }
    pub(crate) fn std(&mut self, n: &'static str) {
        if !self.standards.contains(&n) {
            self.standards.push(n);
        }
    }
}

pub fn clean(v: &str) -> R<Option<String>> {
    if v.contains('\0') {
        bail!("dm-nul");
    }
    let mut s = String::with_capacity(v.len());
    for c in v.chars() {
        if matches!(c, '\x00'..='\x08' | '\x0b' | '\x0c' | '\x0e'..='\x1f' | '\x7f') {
            s.push(' ');
        } else {
            s.push(c);
        }
    }
    let t = strip(&s);
    if t.is_empty() {
        Ok(None)
    } else {
        Ok(Some(t.to_string()))
    }
}

pub(crate) fn split_list(v: Option<&str>, authors: bool) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let it = match v.and_then(|s| clean(s).ok().flatten()) {
        Some(x) => x,
        None => return out,
    };
    let is_sep = |c: char| -> bool {
        if authors {
            matches!(c, ';' | '\u{ff1b}' | '\n' | '\r')
        } else {
            matches!(c, ',' | ';' | '\u{ff0c}' | '\u{ff1b}' | '\u{3001}' | '\n' | '\r')
        }
    };
    for p in it.split(is_sep) {
        if let Ok(Some(p)) = clean(p) {
            if !out.contains(&p) {
                out.push(p);
            }
        }
    }
    out
}

pub(crate) fn int_f(s: &str) -> R<Option<i64>> {
    let t = strip(s);
    if t.is_empty() {
        return Ok(None);
    }
    let low = t.to_ascii_lowercase();
    if t.is_ascii() && (low.contains("inf") || low.contains('e')) {
        bail!("dm-int-exotic");
    }
    let r = py_int_via_float(t, i64::MIN)?;
    if r == i64::MIN {
        Ok(None)
    } else {
        Ok(Some(r))
    }
}

fn is_leap(y: i64) -> bool {
    (y % 4 == 0 && y % 100 != 0) || y % 400 == 0
}
fn dim(y: i64, m: i64) -> i64 {
    match m {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        _ => {
            if is_leap(y) {
                29
            } else {
                28
            }
        }
    }
}

pub(crate) fn norm_date(s0: &str) -> R<Option<String>> {
    let s = match clean(s0)? {
        Some(x) => x,
        None => return Ok(None),
    };
    let b = s.as_bytes();
    if !s.is_ascii() {
        bail!("dm-date-exotic");
    }
    let dg = |i: usize, n: usize| -> Option<i64> {
        if i + n > b.len() {
            return None;
        }
        let mut v = 0i64;
        for k in 0..n {
            if !b[i + k].is_ascii_digit() {
                return None;
            }
            v = v * 10 + (b[i + k] - b'0') as i64;
        }
        Some(v)
    };
    let y = match dg(0, 4) {
        Some(y) => y,
        None => bail!("dm-date-form"),
    };
    let n = b.len();
    let mut mo = None;
    let mut d = None;
    if n > 4 {
        if b[4] != b'-' {
            bail!("dm-date-form");
        }
        mo = dg(5, 2);
        if mo.is_none() {
            bail!("dm-date-form");
        }
        if n > 7 {
            if b[7] != b'-' {
                bail!("dm-date-form");
            }
            d = dg(8, 2);
            if d.is_none() {
                bail!("dm-date-form");
            }
        }
    }
    if y < 1602 {
        return Ok(None);
    }
    let mo = match mo {
        None => {
            if n != 4 {
                bail!("dm-date-form");
            }
            return Ok(Some(format!("{:04}", y)));
        }
        Some(m) => m,
    };
    if !(1..=12).contains(&mo) {
        return Ok(None);
    }
    let d = match d {
        None => {
            if n != 7 {
                bail!("dm-date-form");
            }
            return Ok(Some(format!("{:04}-{:02}", y, mo)));
        }
        Some(d) => d,
    };
    if n == 10 {
        if d < 1 || d > dim(y, mo) {
            return Ok(None);
        }
        return Ok(Some(format!("{:04}-{:02}-{:02}", y, mo, d)));
    }
    if b[10] != b'T' && b[10] != b' ' {
        bail!("dm-date-form");
    }
    let h = dg(11, 2);
    let mi = dg(14, 2);
    let sec = dg(17, 2);
    if h.is_none() || mi.is_none() || sec.is_none() || n < 19 || b[13] != b':' || b[16] != b':' {
        bail!("dm-date-form");
    }
    let (h, mi, sec) = (h.unwrap(), mi.unwrap(), sec.unwrap());
    let mut p = 19;
    if p < n && b[p] == b'.' {
        p += 1;
        let s0 = p;
        while p < n && b[p].is_ascii_digit() {
            p += 1;
        }
        if p == s0 {
            bail!("dm-date-form");
        }
    }
    let mut off_min: Option<i64> = None;
    let mut utc = false;
    if p < n {
        if b[p] == b'Z' && p + 1 == n {
            utc = true;
        } else if (b[p] == b'+' || b[p] == b'-') && p + 6 == n && b[p + 3] == b':' {
            let hh = dg(p + 1, 2);
            let mm = dg(p + 4, 2);
            if hh.is_none() || mm.is_none() {
                bail!("dm-date-form");
            }
            let (hh, mm) = (hh.unwrap(), mm.unwrap());
            if hh > 14 || mm > 59 {
                off_min = None;
            } else {
                let sign = if b[p] == b'-' { -1 } else { 1 };
                off_min = Some(sign * (hh * 60 + mm));
            }
        } else {
            bail!("dm-date-form");
        }
    }
    if d < 1 || d > dim(y, mo) || h > 23 || mi > 59 || sec > 59 {
        return Ok(None);
    }
    if y > 9000 {
        return Ok(None);
    }
    let base = format!("{:04}-{:02}-{:02}T{:02}:{:02}:{:02}", y, mo, d, h, mi, sec);
    if utc {
        return Ok(Some(base + "Z"));
    }
    match off_min {
        None => Ok(Some(base)),
        Some(0) => Ok(Some(base + "Z")),
        Some(t) => {
            let sign = if t >= 0 { '+' } else { '-' };
            let a = t.abs();
            Ok(Some(format!("{}{}{:02}:{:02}", base, sign, a / 60, a % 60)))
        }
    }
}

pub(crate) fn itertext(n: N) -> String {
    let mut s = String::new();
    for d in n.descendants() {
        if d.is_text() {
            s.push_str(d.text().unwrap_or(""));
        }
    }
    s
}
pub(crate) fn text_clean(n: N) -> R<Option<String>> {
    clean(&itertext(n))
}

pub(crate) fn read_part<'a>(z: &Zip, name: &str) -> R<Option<String>> {
    let b = z.read(name)?;
    if b.is_empty() {
        return Ok(None);
    }
    let t = decode(&b)?;
    Ok(Some(t.to_string()))
}

pub(crate) fn nchild(n: N) -> usize {
    n.children().filter(|c| c.is_element()).count()
}

fn bad_nonelement_children(n: N) -> bool {
    n.children().any(|c| !(c.is_element() || c.is_text()))
}

const CORE_MAP: [(&str, &str); 14] = [
    ("title", "title"),
    ("subject", "subject"),
    ("creator", "authors"),
    ("keywords", "keywords"),
    ("description", "description"),
    ("lastModifiedBy", "last_modified_by"),
    ("revision", "revision"),
    ("created", "created"),
    ("modified", "modified"),
    ("lastPrinted", "printed"),
    ("category", "category"),
    ("contentStatus", "content_status"),
    ("language", "language"),
    ("identifier", "identifier"),
];
const APP_STAT: [(&str, &str); 11] = [
    ("Pages", "pages"),
    ("Words", "words"),
    ("Characters", "characters"),
    ("CharactersWithSpaces", "characters_with_spaces"),
    ("Lines", "lines"),
    ("Paragraphs", "paragraphs"),
    ("Slides", "slides"),
    ("Notes", "notes"),
    ("HiddenSlides", "hidden_slides"),
    ("MMClips", "media_clips"),
    ("TotalTime", "edit_minutes"),
];

pub(crate) fn opc_parts(z: &Zip) -> R<Vec<(String, String)>> {
    let mut found: Vec<(String, String)> = Vec::new();
    if z.has("_rels/.rels") {
        if let Some(t) = read_part(z, "_rels/.rels")? {
            let doc = parse(&t)?;
            for r in doc.root_element().descendants().filter(|c| c.is_element()) {
                if ln(r) != "Relationship" {
                    continue;
                }
                let typ = plain_attr(r, "Type").unwrap_or("").rsplit('/').next().unwrap_or("").to_string();
                let tgt = plain_attr(r, "Target").unwrap_or("").trim_start_matches('/').to_string();
                if z.has(&tgt) && !found.iter().any(|(k, _)| *k == typ) {
                    found.push((typ, tgt));
                }
            }
        }
    }
    for (t, dflt) in [("core-properties", "docProps/core.xml"), ("extended-properties", "docProps/app.xml"), ("custom-properties", "docProps/custom.xml")] {
        if !found.iter().any(|(k, _)| k == t) && z.has(dflt) {
            found.push((t.to_string(), dflt.to_string()));
        }
    }
    Ok(found)
}

pub(crate) fn core(m: &mut Meta, z: &Zip, name: &str) -> R<()> {
    let t = match read_part(z, name)? {
        Some(t) => t,
        None => return Ok(()),
    };
    let doc = parse(&t)?;
    let root = doc.root_element();
    m.std("ooxml-core");
    for el in root.children().filter(|c| c.is_element()) {
        if bad_nonelement_children(el) {
            bail!("dm-node");
        }
        let k = ln(el);
        let (v, vl): (Option<String>, Option<Vec<String>>) = if k == "keywords" && nchild(el) > 0 {
            let lst: Vec<String> = el
                .descendants()
                .filter(|x| x.is_element() && ln(*x) == "value")
                .filter_map(|x| {
                    let t = text(x);
                    if t.is_empty() {
                        None
                    } else {
                        Some(t)
                    }
                })
                .collect();
            if lst.is_empty() {
                (text_clean(el)?, None)
            } else {
                (None, Some(lst))
            }
        } else {
            (text_clean(el)?, None)
        };
        match &vl {
            Some(l) => m.raw("ooxml-core", k, Some(PV::S(l.join("; ")))),
            None => m.raw("ooxml-core", k, v.clone().map(PV::S)),
        }
        let field = CORE_MAP.iter().find(|(a, _)| *a == k).map(|x| x.1);
        if let Some(f) = field {
            match vl {
                Some(l) => {
                    let mut out = Vec::new();
                    for x in l {
                        if let Some(c) = clean(&x)? {
                            out.push(c);
                        }
                    }
                    m.put_list(f, out);
                }
                None => m.put(f, v)?,
            }
        } else if k == "version" {
            m.put("revision", v)?;
        }
    }
    Ok(())
}

fn app(m: &mut Meta, z: &Zip, name: &str, fmt: &str) -> R<()> {
    let t = match read_part(z, name)? {
        Some(t) => t,
        None => return Ok(()),
    };
    let doc = parse(&t)?;
    let root = doc.root_element();
    m.std("ooxml-app");
    let mut heading_pairs: Vec<(Option<String>, Option<i64>)> = Vec::new();
    let mut titles: Vec<String> = Vec::new();
    let mut have_titles = false;
    for el in root.children().filter(|c| c.is_element()) {
        let k = ln(el);
        if k == "HeadingPairs" {
            let vals: Vec<N> = el.descendants().filter(|x| x.is_element() && matches!(ln(*x), "lpstr" | "lpwstr" | "i4")).collect();
            let mut i = 0;
            while i + 1 < vals.len() {
                let a = clean(&text(vals[i]))?;
                let bt = text(vals[i + 1]);
                let nn = if bt.is_empty() && vals[i + 1].first_child().is_none() { None } else { int_f(&bt)? };
                heading_pairs.push((a, nn));
                i += 2;
            }
            continue;
        }
        if k == "TitlesOfParts" {
            have_titles = true;
            titles = Vec::new();
            for x in el.descendants().filter(|x| x.is_element() && matches!(ln(*x), "lpstr" | "lpwstr")) {
                titles.push(clean(&text(x))?.unwrap_or_default());
            }
            continue;
        }
        let v = text_clean(el)?;
        m.raw("ooxml-app", k, v.clone().map(PV::S));
        match k {
            "Application" => m.put("application", v)?,
            "Company" => m.put("company", v)?,
            "Manager" => m.put("manager", v)?,
            "Template" => m.put("template", v)?,
            _ => {
                if let Some((_, sk)) = APP_STAT.iter().find(|(a, _)| *a == k) {
                    match &v {
                        Some(s) => m.stat(sk, s)?,
                        None => {}
                    }
                }
            }
        }
    }
    if !heading_pairs.is_empty() {
        let s: Vec<String> = heading_pairs
            .iter()
            .map(|(a, n)| format!("{}={}", a.clone().unwrap_or_else(|| "None".into()), n.map(|x| x.to_string()).unwrap_or_else(|| "None".into())))
            .collect();
        m.raw("ooxml-app", "HeadingPairs", Some(PV::S(s.join("; "))));
        if fmt.starts_with("xls") {
            bail!("dm-xls");
        }
    }
    if have_titles && !titles.is_empty() {
        m.raw("ooxml-app", "TitlesOfParts", Some(PV::S(titles.join("; "))));
    }
    Ok(())
}

pub(crate) fn custom(m: &mut Meta, z: &Zip, name: &str) -> R<()> {
    let t = match read_part(z, name)? {
        Some(t) => t,
        None => return Ok(()),
    };
    let doc = parse(&t)?;
    m.std("ooxml-custom");
    for p in doc.root_element().children().filter(|c| c.is_element()) {
        if ln(p) != "property" {
            continue;
        }
        let n = match plain_attr(p, "name") {
            Some(n) => n,
            None => bail!("dm-custom-noname"),
        };
        let first = match p.children().find(|c| c.is_element()) {
            Some(f) => f,
            None => continue,
        };
        let ty = ln(first);
        if matches!(ty, "vector" | "array") {
            bail!("dm-custom-list");
        }
        let val = text(first);
        let tl = ty.to_lowercase();
        let v: PV = match tl.as_str() {
            "bool" | "boolean" => {
                let s = strip(&val).to_lowercase();
                if !s.is_ascii() {
                    bail!("dm-custom-lower");
                }
                PV::B(matches!(s.trim(), "true" | "1" | "-1" | "yes"))
            }
            "i1" | "i2" | "i4" | "i8" | "int" | "ui1" | "ui2" | "ui4" | "ui8" | "uint" | "integer" => match py_int(strip(&val))? {
                Some(v) => PV::I(v),
                None => match clean(strip(&val))? {
                    Some(s) => PV::S(s),
                    None => continue_none(),
                },
            },
            "r4" | "r8" | "decimal" | "float" | "double" | "number" | "percentage" | "currency" | "cy" => {
                let sv = strip(&val);
                let b = sv.as_bytes();
                let mut i = 0;
                if i < b.len() && (b[i] == b'+' || b[i] == b'-') {
                    i += 1;
                }
                let ds = i;
                while i < b.len() && b[i].is_ascii_digit() {
                    i += 1;
                }
                let nd = i - ds;
                let mut nf = 0;
                if i < b.len() && b[i] == b'.' {
                    i += 1;
                    let fs = i;
                    while i < b.len() && b[i].is_ascii_digit() {
                        i += 1;
                    }
                    nf = i - fs;
                }
                if i != b.len() || nd == 0 || nd > 15 || nf > 6 || !sv.is_ascii() {
                    bail!("dm-custom-num");
                }
                let f: f64 = sv.parse().map_err(|_| Bail("dm-custom-num".into()))?;
                if f != 0.0 && f.abs() < 1e-3 {
                    bail!("dm-custom-num");
                }
                if f.fract() == 0.0 && !matches!(tl.as_str(), "r4" | "r8" | "float" | "double") {
                    PV::I(f as i64)
                } else {
                    PV::F(f)
                }
            }
            "filetime" | "date" | "datetime" | "time" => {
                let sv = strip(&val);
                match norm_date(sv)? {
                    Some(d) => PV::S(d),
                    None => match clean(sv)? {
                        Some(s) => PV::S(s),
                        None => continue_none(),
                    },
                }
            }
            _ => match clean(strip(&val))? {
                Some(s) => PV::S(s),
                None => continue_none(),
            },
        };
        if let PV::S(s) = &v {
            if s == "\u{0}none" {
                continue;
            }
        }
        let key = clean(n)?;
        m.raw("ooxml-custom", n, Some(v.clone()));
        if let Some(k) = key {
            if !m.custom.iter().any(|(a, _)| *a == k) {
                m.custom.push((k, v));
            }
        }
    }
    Ok(())
}
fn continue_none() -> PV {
    PV::S("\u{0}none".to_string())
}

pub fn ooxml_docx(z: &Zip, fmt: &str) -> R<Meta> {
    let mut m = Meta::new();
    let parts = opc_parts(z)?;
    let get = |t: &str| parts.iter().find(|(k, _)| k == t).map(|x| x.1.clone());
    if let Some(p) = get("core-properties") {
        core(&mut m, z, &p)?;
    }
    if let Some(p) = get("extended-properties") {
        app(&mut m, z, &p, fmt)?;
    }
    if let Some(p) = get("custom-properties") {
        custom(&mut m, z, &p)?;
    }
    if fmt.starts_with("doc") {
        if let Some((_, v)) = m.stated.iter().find(|(k, _)| *k == "pages").map(|x| (x.0, x.1)) {
            m.put("page_count", Some(v.to_string()))?;
        }
    }
    Ok(m)
}

pub(crate) fn lang_ok(v: Option<&str>) -> R<Option<String>> {
    let v = match v {
        Some(x) => x,
        None => return Ok(None),
    };
    let c = match clean(v)? {
        Some(c) => c,
        None => return Ok(None),
    };
    if !c.is_ascii() {
        bail!("dm-lang-exotic");
    }
    let nolang = ["zxx", "none", "und", "x-none", "no-proofing", "x-nil", ""];
    let first = c.split('-').next().unwrap_or("").to_ascii_lowercase();
    if nolang.contains(&first.as_str()) || nolang.contains(&c.to_ascii_lowercase().as_str()) {
        return Ok(None);
    }
    Ok(Some(c))
}

pub fn lang_from_styles(root: N) -> R<Option<String>> {
    let dd = root.descendants().find(|e| e.is_element() && ln(*e) == "docDefaults");
    let el = dd.and_then(|d| d.descendants().find(|e| e.is_element() && ln(*e) == "lang"));
    match el {
        Some(el) => lang_ok(attr(Some(el), "val")),
        None => Ok(None),
    }
}

pub fn lang_docx(z: &Zip, pre: Option<Option<String>>) -> R<Option<String>> {
    for (part, tag) in [("word/styles.xml", "lang"), ("word/settings.xml", "themeFontLang")] {
        if part.ends_with("styles.xml") {
            if let Some(v) = &pre {
                if v.is_some() {
                    return Ok(v.clone());
                }
                continue;
            }
        }
        if !z.has(part) {
            continue;
        }
        let t = match read_part(z, part)? {
            Some(t) => t,
            None => continue,
        };
        let doc = parse(&t)?;
        let root = doc.root_element();
        if part.ends_with("styles.xml") {
            if let Some(v) = lang_from_styles(root)? {
                return Ok(Some(v));
            }
            continue;
        }
        let el = root.descendants().find(|e| e.is_element() && ln(*e) == tag);
        if let Some(el) = el {
            if let Some(v) = lang_ok(attr(Some(el), "val"))? {
                return Ok(Some(v));
            }
        }
    }
    Ok(None)
}

pub fn open_data(data: Rc<Vec<u8>>) -> R<Zip> {
    Zip::open(data)
}

#[allow(dead_code)]
pub fn names_of(z: &Zip) -> HashSet<&str> {
    z.entries.iter().map(|e| e.name.as_str()).collect()
}

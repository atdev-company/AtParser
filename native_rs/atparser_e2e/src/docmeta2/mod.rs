// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
pub mod mdstruct;
pub mod html5ent;
mod inert;
pub mod dm;
pub mod odf;
pub mod codecs;
pub mod text;
pub mod epub;
pub mod rtf;
pub mod pdf;
pub mod ole;
pub mod html;
pub mod mail;
mod htmlent;
mod pdfdoc;
use crate::bail;
use crate::docmeta::*;
use crate::util::*;
use crate::xmlt::*;
use crate::zipr::Zip;
use pyo3::prelude::*;
use pyo3::types::{PyDict, PyList};
use std::cell::RefCell;

pub struct XMeta {
    pub m: Meta,
    pub slide_count: Option<i64>,
    pub sheet_count: Option<i64>,
    pub sheet_names: Option<Vec<String>>,
}

thread_local! {
    static LANG: RefCell<Option<(String, String)>> = RefCell::new(None);
    pub static LAST: RefCell<String> = RefCell::new(String::new());
}

fn has_exotic_fold(s: &str) -> bool {
    s.chars().any(|c| matches!(c, '\u{130}' | '\u{131}' | '\u{17f}' | '\u{212a}'))
}

fn rx9(label: &str) -> R<bool> {
    if has_exotic_fold(label) {
        bail!("dm-rx9-fold");
    }
    if label.contains("워크시트") || label.contains('表') {
        return Ok(true);
    }
    let l = label.to_ascii_lowercase();
    Ok(["sheet", "feuille", "blatt", "hoja"].iter().any(|w| l.contains(w)))
}

fn app_x(m: &mut Meta, z: &Zip, name: &str, fmt: &str, sheet_names: &mut Option<Vec<String>>) -> R<()> {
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
                if let Some((_, sk)) = APP_STAT.iter().find(|(a, _)| *a == k) {
                    if let Some(s) = &v {
                        m.stat(sk, s)?;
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
        let mut pos: usize = 0;
        for (label, n) in heading_pairs.iter() {
            let n = n.unwrap_or(0);
            if n < 0 {
                bail!("dm-neg-count");
            }
            if fmt.starts_with("xls") {
                if let Some(l) = label {
                    if rx9(l)? && sheet_names.is_none() {
                        let end = pos.saturating_add(n as usize).min(titles.len());
                        let st = pos.min(titles.len());
                        *sheet_names = Some(titles[st..end].to_vec());
                    }
                }
            }
            pos = pos.saturating_add(n as usize);
        }
    }
    if have_titles && !titles.is_empty() {
        m.raw("ooxml-app", "TitlesOfParts", Some(PV::S(titles.join("; "))));
    }
    Ok(())
}

pub fn ooxml_x(z: &Zip, fmt: &str) -> R<XMeta> {
    let mut x = XMeta { m: Meta::new(), slide_count: None, sheet_count: None, sheet_names: None };
    let parts = opc_parts(z)?;
    let get = |t: &str| parts.iter().find(|(k, _)| k == t).map(|p| p.1.clone());
    if let Some(p) = get("core-properties") {
        core(&mut x.m, z, &p)?;
    }
    if let Some(p) = get("extended-properties") {
        let mut sn = x.sheet_names.take();
        app_x(&mut x.m, z, &p, fmt, &mut sn)?;
        x.sheet_names = sn;
    }
    if let Some(p) = get("custom-properties") {
        custom(&mut x.m, z, &p)?;
    }
    if fmt.starts_with("xls") && z.has("xl/workbook.xml") {
        if let Some(t) = read_part(z, "xl/workbook.xml")? {
            let doc = parse(&t)?;
            let mut sheets: Vec<String> = Vec::new();
            for s in doc.root_element().descendants().filter(|e| e.is_element() && ln(*e) == "sheet") {
                if let Some(nm) = plain_attr(s, "name") {
                    sheets.push(clean(nm)?.unwrap_or_default());
                }
            }
            x.sheet_count = Some(sheets.len() as i64);
            x.sheet_names = Some(sheets);
        }
    }
    if fmt.starts_with("ppt") && z.has("ppt/presentation.xml") {
        if let Some(t) = read_part(z, "ppt/presentation.xml")? {
            let doc = parse(&t)?;
            let lst = doc.root_element().descendants().find(|e| e.is_element() && ln(*e) == "sldIdLst");
            let n = match lst {
                Some(l) => l.children().filter(|c| c.is_element() && ln(*c) == "sldId").count() as i64,
                None => 0,
            };
            x.slide_count = Some(n);
        }
    }
    if fmt.starts_with("ppt") && x.slide_count.is_none() {
        if let Some((_, v)) = x.m.stated.iter().find(|(k, _)| *k == "slides").map(|p| (p.0, p.1)) {
            if v > 0 {
                x.slide_count = Some(v);
            }
        }
    }
    Ok(x)
}

fn hpf_field(k: &str) -> Option<&'static str> {
    Some(match k {
        "creator" => "authors",
        "subject" => "subject",
        "description" => "description",
        "lastsaveby" => "last_modified_by",
        "createddate" => "created",
        "modifieddate" => "modified",
        "keyword" | "keywords" => "keywords",
        "title" => "title",
        "language" => "language",
        _ => return None,
    })
}

fn custom_put(m: &mut Meta, name: &str, value: &str) -> R<()> {
    let n = clean(name)?;
    let v = clean(value)?;
    if let (Some(n), Some(v)) = (n, v) {
        if !m.custom.iter().any(|(a, _)| *a == n) {
            m.custom.push((n, PV::S(v)));
        }
    }
    Ok(())
}

pub fn hwpx_x(z: &Zip) -> R<XMeta> {
    let mut x = XMeta { m: Meta::new(), slide_count: None, sheet_count: None, sheet_names: None };
    let m = &mut x.m;
    let mut hpf: Option<String> = None;
    if z.has("META-INF/container.xml") {
        if let Some(t) = read_part(z, "META-INF/container.xml")? {
            let doc = parse(&t)?;
            for rf in doc.root_element().descendants().filter(|e| e.is_element()) {
                if ln(rf) == "rootfile" {
                    let fp = attr(Some(rf), "full-path").unwrap_or("");
                    if fp.ends_with(".hpf") {
                        hpf = Some(fp.to_string());
                        break;
                    }
                }
            }
        }
    }
    let ok = hpf.as_ref().map(|h| z.has(h)).unwrap_or(false);
    if !ok {
        if z.has("Contents/content.hpf") {
            hpf = Some("Contents/content.hpf".into());
        } else {
            let c: Vec<&str> = z.entries.iter().map(|e| e.name.as_str()).filter(|n| n.ends_with(".hpf")).collect();
            if c.len() > 1 {
                bail!("dm-hpf-multi");
            }
            hpf = c.first().map(|s| s.to_string());
        }
    }
    if let Some(h) = hpf {
        if let Some(t) = read_part(z, &h)? {
            let doc = parse(&t)?;
            let md = doc.root_element().descendants().find(|e| e.is_element() && ln(*e) == "metadata");
            if let Some(md) = md {
                m.std("hwpx-opf");
                for el in md.children() {
                    if !el.is_element() {
                        if el.is_text() {
                            continue;
                        }
                        bail!("dm-node");
                    }
                    let k = ln(el);
                    if k == "meta" {
                        let nraw = attr(Some(el), "name").unwrap_or("");
                        let n = strip(nraw);
                        let v = text_clean(el)?;
                        if !n.is_ascii() {
                            bail!("dm-hpf-name");
                        }
                        m.raw("hwpx-opf", &format!("meta:{}", n), v.clone().map(PV::S));
                        let nl = n.to_ascii_lowercase();
                        if let Some(f) = hpf_field(&nl) {
                            m.put(f, v)?;
                        } else if nl != "date" {
                            if let Some(v) = &v {
                                custom_put(m, n, v)?;
                            }
                        }
                    } else {
                        let v = text_clean(el)?;
                        m.raw("hwpx-opf", k, v.clone().map(PV::S));
                        if let Some(f) = hpf_field(k) {
                            m.put(f, v)?;
                        }
                    }
                }
            }
        }
    }
    if z.has("version.xml") {
        if let Some(t) = read_part(z, "version.xml")? {
            let doc = parse(&t)?;
            m.std("hwpx-version");
            let root = doc.root_element();
            let app = attr(Some(root), "application");
            let ver = attr(Some(root), "appVersion");
            m.raw("hwpx-version", "application", app.map(|s| PV::S(s.to_string())));
            m.raw("hwpx-version", "appVersion", ver.map(|s| PV::S(s.to_string())));
            let tr = |o: Option<&str>| o.map(|s| !s.is_empty()).unwrap_or(false);
            if tr(app) || tr(ver) {
                let mut parts: Vec<String> = Vec::new();
                for o in [app, ver] {
                    if let Some(s) = o {
                        if let Some(c) = clean(s)? {
                            parts.push(c);
                        }
                    }
                }
                m.put("application", Some(parts.join(" ")).filter(|s| !strip(s).is_empty()))?;
            }
        }
    }
    Ok(x)
}

fn is_word(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_'
}

fn lang_attrs(d: &[u8], out: &mut Vec<String>) -> R<()> {
    let n = d.len();
    let mut i = 0;
    while i + 3 <= n {
        if &d[i..i + 3] != b"<a:" {
            i += 1;
            continue;
        }
        let rest = &d[i + 3..];
        let tl = if rest.starts_with(b"rPr") {
            3
        } else if rest.starts_with(b"endParaRPr") {
            10
        } else if rest.starts_with(b"defRPr") {
            6
        } else {
            i += 1;
            continue;
        };
        let mut p = i + 3 + tl;
        if p < n && is_word(d[p]) {
            i += 1;
            continue;
        }
        let mut found: Option<(usize, usize)> = None;
        loop {
            if p + 6 <= n && &d[p..p + 6] == b"lang=\"" && p > 0 && !is_word(d[p - 1]) {
                let s = p + 6;
                let mut q = s;
                while q < n && d[q] != b'"' {
                    q += 1;
                }
                if q < n && q > s {
                    found = Some((s, q));
                    break;
                }
            }
            if p >= n || d[p] == b'>' {
                break;
            }
            p += 1;
        }
        match found {
            Some((s, q)) => {
                let v = match std::str::from_utf8(&d[s..q]) {
                    Ok(v) => v,
                    Err(_) => bail!("dm-lang-utf8"),
                };
                out.push(v.to_string());
                i = q + 1;
            }
            None => {
                i += 1;
            }
        }
    }
    Ok(())
}

pub fn lang_pptx(z: &Zip) -> R<Option<String>> {
    let mut names: Vec<&str> = Vec::new();
    for e in z.entries.iter() {
        let n = e.name.as_str();
        if let Some(r) = n.strip_prefix("ppt/slides/slide") {
            let ok = r.ends_with(".xml") && r.len() > 4 && r[..r.len() - 4].bytes().all(|b| b.is_ascii_digit());
            if ok {
                names.push(n);
            } else if !r.is_ascii() || r.contains('\n') {
                bail!("dm-slide-name");
            }
        }
    }
    names.sort();
    names.truncate(30);
    let mut counts: Vec<(String, usize)> = Vec::new();
    for n in names {
        let d = z.read(n)?;
        let mut vals = Vec::new();
        lang_attrs(&d, &mut vals)?;
        for g in vals {
            if let Some(v) = lang_ok(Some(&g))? {
                if let Some(e) = counts.iter_mut().find(|(k, _)| *k == v) {
                    e.1 += 1;
                } else {
                    counts.push((v, 1));
                }
            }
        }
    }
    let mut best: Option<&(String, usize)> = None;
    for c in counts.iter() {
        if best.map(|b| c.1 > b.1).unwrap_or(true) {
            best = Some(c);
        }
    }
    Ok(best.map(|b| b.0.clone()))
}

fn open_zip(path: &str) -> R<Zip> {
    crate::zipx::open_lazy(path)
}

fn set_last(s: &str) {
    LAST.with(|l| *l.borrow_mut() = s.to_string());
}

fn to_py<'py>(py: Python<'py>, x: &XMeta) -> PyResult<Bound<'py, PyDict>> {
    let m = &x.m;
    let d = PyDict::new(py);
    for (k, v) in m.strs.iter().chain(m.dates.iter()) {
        match v {
            Some(s) => d.set_item(*k, s.as_str())?,
            None => d.set_item(*k, py.None())?,
        }
    }
    d.set_item("authors", PyList::new(py, m.authors.iter().map(|s| s.as_str()))?)?;
    d.set_item("keywords", PyList::new(py, m.keywords.iter().map(|s| s.as_str()))?)?;
    match m.page_count {
        Some(v) => d.set_item("page_count", v)?,
        None => d.set_item("page_count", py.None())?,
    }
    match x.slide_count {
        Some(v) => d.set_item("slide_count", v)?,
        None => d.set_item("slide_count", py.None())?,
    }
    match x.sheet_count {
        Some(v) => d.set_item("sheet_count", v)?,
        None => d.set_item("sheet_count", py.None())?,
    }
    match &x.sheet_names {
        Some(v) => d.set_item("sheet_names", PyList::new(py, v.iter().map(|s| s.as_str()))?)?,
        None => d.set_item("sheet_names", py.None())?,
    }
    let st = PyDict::new(py);
    for (k, v) in m.stated.iter() {
        st.set_item(*k, *v)?;
    }
    d.set_item("stated", st)?;
    let cu = PyDict::new(py);
    for (k, v) in m.custom.iter() {
        cu.set_item(k.as_str(), pv_py(py, v)?)?;
    }
    d.set_item("custom", cu)?;
    let raw = PyDict::new(py);
    for (std, kv) in m.raw.iter() {
        let sub = PyDict::new(py);
        for (k, v) in kv.iter() {
            sub.set_item(k.as_str(), pv_py(py, v)?)?;
        }
        raw.set_item(*std, sub)?;
    }
    d.set_item("raw", raw)?;
    d.set_item("standards", PyList::new(py, m.standards.iter().copied())?)?;
    d.set_item("errors", PyList::empty(py))?;
    d.set_item("email", py.None())?;
    d.set_item("image", py.None())?;
    d.set_item("text", py.None())?;
    Ok(d)
}

fn pv_py<'py>(py: Python<'py>, v: &PV) -> PyResult<Bound<'py, PyAny>> {
    Ok(match v {
        PV::S(s) => s.as_str().into_pyobject(py)?.into_any(),
        PV::I(i) => i.into_pyobject(py)?.into_any(),
        PV::F(f) => f.into_pyobject(py)?.into_any(),
        PV::B(b) => pyo3::types::PyBool::new(py, *b).to_owned().into_any(),
    })
}

#[pyfunction]
fn docmeta_x<'py>(py: Python<'py>, path: &str, fmt: &str) -> PyResult<Option<Bound<'py, PyDict>>> {
    LANG.with(|l| *l.borrow_mut() = None);
    let res = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| -> R<(XMeta, Option<String>)> {
        match fmt {
            "pptx" | "pptm" | "xlsx" | "xlsm" => {
                let z = open_zip(path)?;
                let x = ooxml_x(&z, fmt)?;
                let lang = if fmt.starts_with("ppt") {
                    if x.m.get_str("language").is_none() { lang_pptx(&z)? } else { None }
                } else {
                    None
                };
                Ok((x, lang))
            }
            "hwpx" => {
                let z = open_zip(path)?;
                Ok((hwpx_x(&z)?, None))
            }
            _ => bail!("fmt"),
        }
    }));
    match res {
        Ok(Ok((x, lang))) => {
            if fmt.starts_with("ppt") {
                LANG.with(|l| *l.borrow_mut() = Some((path.to_string(), lang.unwrap_or_default())));
            }
            Ok(Some(to_py(py, &x)?))
        }
        Ok(Err(b)) => {
            set_last(&b.0);
            Ok(None)
        }
        Err(_) => {
            set_last("panic");
            Ok(None)
        }
    }
}

#[pyfunction]
fn docmeta_lang_x(path: &str, fmt: &str) -> Option<String> {
    match fmt {
        "xlsx" | "xlsm" => return Some(String::new()),
        "pptx" | "pptm" => {}
        _ => return None,
    }
    let got = LANG.with(|l| {
        let mut b = l.borrow_mut();
        match b.as_ref() {
            Some((p, _)) if p == path => b.take().map(|x| x.1),
            _ => None,
        }
    });
    if let Some(v) = got {
        return Some(v);
    }
    let res = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| -> R<Option<String>> {
        let z = open_zip(path)?;
        lang_pptx(&z)
    }));
    match res {
        Ok(Ok(v)) => Some(v.unwrap_or_default()),
        _ => None,
    }
}

#[pyfunction]
fn last_bail_x() -> String {
    LAST.with(|l| l.borrow().clone())
}

thread_local! {
    static TOCSET: RefCell<(usize, usize, std::collections::HashSet<String>)> = RefCell::new((0, 0, Default::default()));
}
#[pyfunction]
fn dm_md_structure<'py>(py: Python<'py>, md: &str, n_pages: Option<i64>, toc: &Bound<'py, PyAny>, std: bool) -> PyResult<Option<Bound<'py, PyAny>>> {
    let res = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| -> Result<crate::val::V, Bail> {
        let key = (toc.as_ptr() as usize, toc.len().map_err(|_| Bail("toc".into()))?);
        TOCSET.with(|t| -> Result<(), Bail> {
            let mut t = t.borrow_mut();
            if t.0 != key.0 || t.1 != key.1 || t.2.is_empty() {
                let mut h = std::collections::HashSet::new();
                for w in toc.try_iter().map_err(|_| Bail("toc".into()))? {
                    let w = w.map_err(|_| Bail("toc".into()))?;
                    h.insert(w.extract::<String>().map_err(|_| Bail("toc".into()))?);
                }
                *t = (key.0, key.1, h);
            }
            Ok(())
        })?;
        TOCSET.with(|t| mdstruct::md_structure(md, n_pages, &t.borrow().2, std))
    }));
    match res {
        Ok(Ok(v)) => {
            let mut memo = std::collections::HashMap::new();
            Ok(Some(crate::to_py(py, &v, &mut memo)?))
        }
        _ => Ok(None),
    }
}
#[pyfunction]
fn dm_read<'py>(py: Python<'py>, path: &str, fmt: &str, std: &str) -> PyResult<Option<Bound<'py, PyDict>>> {
    let res = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| -> Result<dm::Dm, Bail> {
        match std {
            "odf" => odf::odf(path, fmt),
            "text" => text::text(path, fmt),
            "epub" => epub::epub(path),
            "rtf" => rtf::rtf(path),
            "pdf" => pdf::pdf(path),
            "ole2" => ole::ole2(path, fmt),
            "html" => html::html(path),
            "mail" => if fmt == "msg" { mail::msg(path) } else { mail::eml(path) },
            _ => Err(Bail("dm-std".into())),
        }
    }));
    match res {
        Ok(Ok(m)) => Ok(Some(m.to_py(py)?)),
        Ok(Err(b)) => {
            LAST.with(|l| *l.borrow_mut() = b.0);
            Ok(None)
        }
        Err(_) => {
            LAST.with(|l| *l.borrow_mut() = "panic".into());
            Ok(None)
        }
    }
}
#[pyfunction]
fn docmeta_last() -> String {
    LAST.with(|l| l.borrow().clone())
}
pub fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(docmeta_last, m)?)?;
    m.add_function(wrap_pyfunction!(dm_read, m)?)?;
    m.add_function(wrap_pyfunction!(dm_md_structure, m)?)?;
    m.add_function(wrap_pyfunction!(docmeta_x, m)?)?;
    m.add_function(wrap_pyfunction!(docmeta_lang_x, m)?)?;
    m.add_function(wrap_pyfunction!(last_bail_x, m)?)?;
    Ok(())
}

// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use super::tree::*;
use super::{decode, pjoin, pnormpath, pdirname, xattr, xln, xml_doc};
use crate::bail;
use crate::e2e::web::dom::*;
use crate::util::R;
use crate::zipr::Zip;
use std::collections::{HashMap, HashSet};

#[derive(Clone)]
pub struct Item {
    pub name: Option<String>,
    pub mt: String,
    pub props: Vec<String>,
}
pub struct Entry {
    pub label: String,
    pub depth: i64,
    pub name: Option<String>,
    pub anchor: String,
}
pub struct Package {
    pub z: std::rc::Rc<Zip>,
    names: Vec<String>,
    exact: HashSet<String>,
    folded: HashMap<String, String>,
    last: HashMap<String, Vec<String>>,
    ascii: bool,
    pub warnings: Vec<String>,
    pub opf: Option<String>,
    pub base: String,
    pub nav: Option<String>,
    ncx: Option<String>,
    pub order: Vec<Item>,
    pub listed: HashSet<String>,
    pub title: Option<String>,
    pub author: Option<String>,
    pub date: Option<String>,
    pub titles: Vec<String>,
    pub toc: Vec<Entry>,
    pub pages: Vec<(String, String, String)>,
    pub marks: HashMap<String, HashSet<String>>,
    pub navtitle: String,
}

fn fold(name: &str) -> R<String> {
    if name.chars().any(|c| matches!(c as u32, 0x300..=0x36f | 0x1100..=0x11ff | 0xf900..=0xfaff | 0x3099..=0x309a)) {
        bail!("epub: name needs NFC");
    }
    casefold(name)
}
fn basename(p: &str) -> &str {
    p.rsplit('/').next().unwrap_or("")
}
pub fn unquote(s: &str) -> R<String> {
    if !s.contains('%') {
        return Ok(s.to_string());
    }
    let b = s.as_bytes();
    let mut out: Vec<u8> = Vec::with_capacity(b.len());
    let mut i = 0;
    let hex = |c: u8| (c as char).to_digit(16);
    while i < b.len() {
        if b[i] == b'%' && i + 2 < b.len() {
            if let (Some(h), Some(l)) = (hex(b[i + 1]), hex(b[i + 2])) {
                out.push((h * 16 + l) as u8);
                i += 3;
                continue;
            }
        }
        out.push(b[i]);
        i += 1;
    }
    match String::from_utf8(out) {
        Ok(s) => Ok(s),
        Err(_) => bail!("epub: unquote not utf-8"),
    }
}
fn xtext_of(n: Option<roxmltree::Node>) -> R<String> {
    let n = match n {
        Some(n) if n.is_element() => n,
        _ => return Ok(String::new()),
    };
    let mut s = String::new();
    for d in n.descendants() {
        if d.is_comment() || d.is_pi() {
            bail!("epub: comment inside xml text");
        }
        if d.is_text() {
            s.push_str(d.text().unwrap_or(""));
        }
    }
    Ok(norm(&s))
}
fn desc<'a, 'i>(root: roxmltree::Node<'a, 'i>, name: &str) -> Option<roxmltree::Node<'a, 'i>> {
    root.descendants().find(|n| n.is_element() && n.tag_name().name() == name)
}
fn children<'a, 'i>(n: Option<roxmltree::Node<'a, 'i>>, name: &'static str) -> Vec<roxmltree::Node<'a, 'i>> {
    n.map(|n| n.children().filter(|c| xln(*c) == name).collect()).unwrap_or_default()
}

fn is_page_type(mt: &str) -> R<bool> {
    search(r#"xhtml\+xml|html|x-oeb1-document|x-dtbook\+xml"#, 2, mt)
}
fn page_name(n: &str) -> R<bool> {
    search(r#"\.(?:x?html?|xht)$"#, 2, n)
}
pub fn is_page(it: &Item) -> R<bool> {
    let name = match &it.name {
        Some(n) if !n.is_empty() => n,
        _ => return Ok(false),
    };
    Ok(is_page_type(&it.mt)? || !matches(r#"^(?:image|font|audio|video|text/css|application/(?:x-)?(?:font|dtbncx|vnd\.ms-opentype|javascript|ecmascript|smil|pls|epub))"#, 2, &it.mt)? && page_name(name)?)
}

fn source(text: &str) -> R<String> {
    let mut text = sub(r#"^\s*<\?xml[^>]*\?>"#, 0, "", text)?;
    if text.contains("<![CDATA[") {
        let mut out = String::with_capacity(text.len());
        let mut rest = text.as_str();
        while let Some(p) = rest.find("<![CDATA[") {
            let inner = &rest[p + 9..];
            let q = match inner.find("]]>") {
                Some(q) => q,
                None => break,
            };
            out.push_str(&rest[..p]);
            let after = &inner[q + 3..];
            let head: String = after.chars().take(40).collect();
            if head.contains("</style") || head.contains("</script") {
                out.push_str(&rest[p..p + 9 + q + 3]);
            } else {
                out.push_str(&inner[..q].replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;"));
            }
            rest = after;
        }
        out.push_str(rest);
        text = out;
    }
    let head: String = text.chars().take(4000).collect();
    if let Some(g) = search_g(r#"\bxmlns:([\w\-]+)\s*=\s*["']http://www\.w3\.org/1999/xhtml["']"#, 0, &head)? {
        let p = g[1].clone().unwrap_or_default();
        text = text.replace(&format!("</{}:", p), "</").replace(&format!("<{}:", p), "<");
    }
    Ok(text)
}

pub fn parse_page(data: &[u8], cp1252: bool) -> R<(Dom, Id)> {
    let text = source(&decode(data, cp1252)?)?;
    if text.chars().any(|c| (c < ' ' && !matches!(c, '\t' | '\n' | '\r')) || matches!(c, '\u{e000}'..='\u{e003}' | '\u{e00b}' | '\u{2063}' | '\u{7f}' | '\u{fffe}' | '\u{ffff}')) {
        bail!("epub: control / private-use chars");
    }
    let p = crate::e2e::web::parse::parse_document(&text)?;
    let (mut x, mut n) = (p.root, 1);
    while let Some(k) = p.dom.el_kids(x).last() {
        x = k;
        n += 1;
    }
    if n >= 250 {
        bail!("epub: deep page");
    }
    Ok((p.dom, p.root))
}

impl Package {
    pub fn open(z: std::rc::Rc<Zip>, cp1252: bool) -> R<Package> {
        let names: Vec<String> = z.entries.iter().map(|e| e.name.clone()).filter(|n| !n.ends_with('/')).collect();
        let exact: HashSet<String> = names.iter().cloned().collect();
        let mut folded = HashMap::new();
        let mut last: HashMap<String, Vec<String>> = HashMap::new();
        let mut ascii = true;
        for n in &names {
            ascii &= n.is_ascii();
            folded.entry(fold(n)?).or_insert_with(|| n.clone());
            last.entry(fold(basename(n))?).or_default().push(n.clone());
        }
        let mut s = Package { z, names, exact, folded, last, ascii, warnings: vec![], opf: None, base: String::new(), nav: None, ncx: None, order: vec![], listed: HashSet::new(), title: None, author: None, date: None, titles: vec![], toc: vec![], pages: vec![], marks: HashMap::new(), navtitle: String::new() };
        s.opf = s.package_document()?;
        s.base = pdirname(s.opf.as_deref().unwrap_or(""));
        let bytes = match &s.opf {
            Some(o) => Some(s.z.read(o)?),
            None => None,
        };
        let doc = match &bytes {
            Some(b) => Some(xml_part(b)?),
            None => None,
        };
        let root = doc.as_ref().map(|d| d.root_element());
        let mut keys: Vec<String> = vec![];
        let mut manifest: HashMap<String, Item> = HashMap::new();
        let mut fallback: HashMap<String, String> = HashMap::new();
        for (k, it) in children(root.and_then(|r| desc(r, "manifest")), "item").into_iter().enumerate() {
            let key = xattr(it, "id").filter(|x| !x.is_empty()).map(|x| x.to_string()).unwrap_or_else(|| format!("#{}", k));
            if !manifest.contains_key(&key) {
                let name = s.find(xattr(it, "href").unwrap_or(""), &s.base.clone())?;
                let item = Item { name, mt: strip(xattr(it, "media-type").unwrap_or("")).to_string(), props: words_ws(xattr(it, "properties").unwrap_or("")).map(|x| x.to_string()).collect() };
                keys.push(key.clone());
                manifest.insert(key.clone(), item);
            }
            if let Some(f) = xattr(it, "fallback").filter(|x| !x.is_empty()) {
                fallback.insert(key, f.to_string());
            }
        }
        let spine = root.and_then(|r| desc(r, "spine"));
        let values: Vec<&Item> = keys.iter().map(|k| &manifest[k]).collect();
        s.nav = values.iter().find(|i| i.props.iter().any(|p| p == "nav") && i.name.is_some()).and_then(|i| i.name.clone());
        s.ncx = {
            let r = manifest.get(spine.and_then(|x| xattr(x, "toc")).unwrap_or(""));
            match r {
                Some(Item { name: Some(n), mt, .. }) if lower(&format!("{}{}", mt, n))?.contains("ncx") => Some(n.clone()),
                _ => {
                    let mut got = None;
                    for i in &values {
                        if let Some(n) = &i.name {
                            if i.mt == "application/x-dtbncx+xml" || lower(n)?.ends_with(".ncx") {
                                got = Some(n.clone());
                                break;
                            }
                        }
                    }
                    got
                }
            }
        };
        if manifest.is_empty() {
            s.nav = None;
            for n in &s.names {
                if search(r#"(?:^|/)(?:nav|toc)\.x?html?$"#, 2, n)? {
                    s.nav = Some(n.clone());
                    break;
                }
            }
            s.ncx = None;
            for n in &s.names {
                if lower(n)?.ends_with(".ncx") {
                    s.ncx = Some(n.clone());
                    break;
                }
            }
        }
        let mut first: Vec<Item> = vec![];
        let mut later: Vec<Item> = vec![];
        let mut seen: HashSet<String> = HashSet::new();
        for r in children(spine, "itemref") {
            let mut key = xattr(r, "idref").map(|x| x.to_string());
            let mut hops = 0;
            while let Some(k) = &key {
                match (manifest.get(k), fallback.get(k)) {
                    (Some(it), Some(f)) if !is_page(it)? && hops < 9 => {
                        key = Some(f.clone());
                        hops += 1;
                    }
                    _ => break,
                }
            }
            let label = key.clone().unwrap_or_else(|| "None".to_string());
            match key.as_ref().and_then(|k| manifest.get(k)) {
                None => s.warnings.push(format!("spine names an unknown file: {}", label)),
                Some(it) => match &it.name {
                    None => s.warnings.push(format!("missing file: {}", label)),
                    Some(n) if !seen.contains(n) => {
                        seen.insert(n.clone());
                        if lower(strip(xattr(r, "linear").unwrap_or("")))? == "no" {
                            later.push(it.clone());
                        } else {
                            first.push(it.clone());
                        }
                    }
                    _ => {}
                },
            }
        }
        let mut any = false;
        for i in first.iter().chain(later.iter()) {
            if is_page(i)? {
                any = true;
                break;
            }
        }
        if !any {
            first = vec![];
            later = vec![];
            for i in &values {
                if is_page(i)? && !i.props.iter().any(|p| p == "nav") {
                    first.push((*i).clone());
                }
            }
            if first.is_empty() {
                let mut ns = vec![];
                for n in &s.names {
                    if page_name(n)? && !search(r#"(?:^|/)(?:nav|toc)\.\w+$"#, 2, n)? {
                        ns.push(n.clone());
                    }
                }
                if !ns.is_empty() {
                    bail!("epub: reading order from file names");
                }
            }
            if !first.is_empty() {
                s.warnings.push(format!("no usable reading order: {} files read in the order of the package", first.len()));
            }
        }
        s.listed = first.iter().filter_map(|i| i.name.clone()).collect();
        first.extend(later);
        s.order = first;
        s.metadata(root)?;
        s.navigation(root, cp1252)?;
        if manifest.is_empty() {
            let mut rank: HashMap<Option<String>, i64> = HashMap::new();
            for (k, e) in s.toc.iter().enumerate() {
                rank.entry(e.name.clone()).or_insert(k as i64);
            }
            let mut last = -1;
            for it in &s.order {
                last = *rank.entry(it.name.clone()).or_insert(last);
            }
            s.order.sort_by_key(|it| rank[&it.name]);
        }
        Ok(s)
    }

    pub fn find(&self, href: &str, base: &str) -> R<Option<String>> {
        let href = strip(href).split('#').next().unwrap_or("").replace('\\', "/");
        if href.is_empty() || matches(r#"[a-z][a-z0-9+.\-]+:"#, 2, &href)? {
            return Ok(None);
        }
        let mut forms = vec![href.clone(), unquote(&href)?];
        if href.contains('?') {
            forms.push(unquote(href.split('?').next().unwrap_or(""))?);
        }
        for h in &forms {
            for b in [base, ""] {
                let p = pnormpath(&pjoin(b, h));
                let p = p.trim_start_matches('/');
                if self.exact.contains(p) {
                    return Ok(Some(p.to_string()));
                }
                if let Some(n) = self.folded.get(&fold(p)?) {
                    return Ok(Some(n.clone()));
                }
            }
        }
        if !self.ascii {
            bail!("epub: unfound address among non-ascii names");
        }
        let same = self.last.get(&fold(basename(forms.last().unwrap()))?);
        Ok(same.filter(|v| v.len() == 1).map(|v| v[0].clone()))
    }

    fn package_document(&self) -> R<Option<String>> {
        if let Some(c) = self.find("META-INF/container.xml", "")? {
            let b = self.z.read(&c)?;
            let doc = xml_part(&b)?;
            for rf in doc.root_element().descendants() {
                if xln(rf) == "rootfile" && strip(xattr(rf, "media-type").filter(|m| !m.is_empty()).unwrap_or("application/oebps-package+xml")) == "application/oebps-package+xml" {
                    if let Some(n) = self.find(xattr(rf, "full-path").unwrap_or(""), "")? {
                        return Ok(Some(n));
                    }
                }
            }
        }
        for n in &self.names {
            if lower(n)?.ends_with(".opf") {
                return Ok(Some(n.clone()));
            }
        }
        Ok(None)
    }

    fn metadata(&mut self, root: Option<roxmltree::Node>) -> R<()> {
        let mut kinds: HashMap<String, String> = HashMap::new();
        let mut found: Vec<(Option<String>, String)> = vec![];
        if let Some(md) = root.and_then(|r| desc(r, "metadata")) {
            for m in md.descendants().filter(|x| x.is_element()) {
                let n = xln(m);
                let t = if matches!(n, "meta" | "title" | "creator" | "date") { xtext_of(Some(m))? } else { String::new() };
                let refines = xattr(m, "refines").unwrap_or("");
                if n == "meta" && xattr(m, "property") == Some("title-type") && !refines.is_empty() {
                    kinds.insert(refines.trim_start_matches('#').to_string(), lower(&t)?);
                } else if n == "title" && !t.is_empty() {
                    found.push((xattr(m, "id").map(|x| x.to_string()), t));
                } else if n == "creator" && !t.is_empty() && self.author.is_none() {
                    self.author = Some(t);
                } else if n == "date" && !t.is_empty() {
                    self.date = Some(t);
                }
            }
        }
        let kind = |i: &Option<String>| i.as_ref().and_then(|i| kinds.get(i)).map(|s| s.as_str());
        let main = found.iter().find(|(i, _)| kind(i) == Some("main")).or_else(|| found.first()).map(|x| x.1.clone());
        self.title = main.clone();
        if let Some(main) = main {
            self.titles = vec![main.clone()];
            self.titles.extend(found.iter().filter(|(i, t)| *t != main && matches!(kind(i).unwrap_or("main"), "main" | "expanded" | "short")).map(|x| x.1.clone()));
        }
        Ok(())
    }

    pub fn place(&self, href: &str, at: &str) -> R<(Option<String>, String)> {
        let s = strip(href);
        let (path, anchor) = match s.find('#') {
            Some(i) => (&s[..i], &s[i + 1..]),
            None => (s, ""),
        };
        let name = if path.is_empty() { Some(at.to_string()) } else { self.find(path, &pdirname(at))? };
        Ok((name, unquote(anchor)?))
    }

    fn navigation(&mut self, root: Option<roxmltree::Node>, cp1252: bool) -> R<()> {
        if let Some(n) = self.nav.clone() {
            let (d, r) = parse_page(&self.z.read(&n)?, cp1252)?;
            self.read_nav(&d, r, &n)?;
        }
        if let Some(n) = self.ncx.clone() {
            let b = self.z.read(&n)?;
            let doc = xml_part(&b)?;
            self.ncx_text(doc.root_element(), &n)?;
        }
        let guide = root.and_then(|r| desc(r, "guide"));
        for g in children(guide, "reference") {
            let opf = self.opf.clone().unwrap_or_default();
            let (name, anchor) = self.place(xattr(g, "href").unwrap_or(""), &opf)?;
            if let Some(name) = name.filter(|n| !n.is_empty() && anchor.is_empty()) {
                let k = lower(xattr(g, "type").unwrap_or(""))?;
                let k = if k == "title-page" { "titlepage".to_string() } else { k };
                self.marks.entry(name).or_default().insert(k);
            }
        }
        Ok(())
    }

    fn read_nav(&mut self, d: &Dom, root: Id, nav: &str) -> R<()> {
        let mut lists: Vec<(Id, Vec<String>)> = vec![];
        for n in tagged(d, root, &["nav"]) {
            lists.push((n, types(d, n)?));
        }
        let mut toc = lists.iter().find(|(_, t)| t.iter().any(|x| x == "toc")).map(|x| x.0);
        if toc.is_none() {
            toc = lists.iter().find(|(n, t)| !has_type(t, &["landmarks", "page-list", "pagelist", "loi", "lot", "loa", "lov"]) && first(d, *n, &["ol"]).is_some()).map(|x| x.0);
            if toc.is_none() && lists.is_empty() {
                toc = Some(root);
            }
        }
        let items = toc.map(|t| tagged(d, t, &["li"])).unwrap_or_default();
        for li in items {
            let own: Vec<Id> = d.el_kids(li).filter(|&c| !matches!(tag(d, c), "ol" | "ul")).collect();
            let mut parts = vec![d.text(li).to_string()];
            for &c in &own {
                parts.push(format!("{} {}", norm(&said(d, c)), d.tail(c)));
            }
            let label = norm(&parts.join(" "));
            if label.is_empty() {
                continue;
            }
            let link = own.iter().flat_map(|&c| if tag(d, c) == "a" { vec![c] } else { tagged(d, c, &["a"]) }).find(|&a| !get(d, a, "href").is_empty());
            let (name, anchor) = match link {
                Some(a) => self.place(get(d, a, "href"), nav)?,
                None => (None, String::new()),
            };
            let depth = d.ancestors(li).filter(|&x| matches!(tag(d, x), "ol" | "ul")).count() as i64;
            self.toc.push(Entry { label, depth: depth.max(1), name, anchor });
        }
        for (n, t) in &lists {
            if !has_type(t, &["page-list", "pagelist", "landmarks"]) {
                continue;
            }
            for a in tagged(d, *n, &["a"]) {
                let (name, anchor) = self.place(get(d, a, "href"), nav)?;
                let landmarks = t.iter().any(|x| x == "landmarks");
                if let Some(name) = name.filter(|n| !n.is_empty()) {
                    if !landmarks {
                        self.pages.push((norm(&said(d, a)), name, anchor));
                    } else if anchor.is_empty() {
                        self.marks.entry(name).or_default().extend(types(d, a)?);
                    }
                }
            }
        }
        Ok(())
    }

    fn ncx_text(&mut self, root: roxmltree::Node, ncx: &str) -> R<()> {
        self.navtitle = xtext_of(desc(root, "docTitle"))?;
        let want_points = self.toc.is_empty();
        let want_pages = self.pages.is_empty();
        for p in root.descendants().filter(|x| x.is_element()) {
            let kind = xln(p);
            if !(kind == "navPoint" && want_points || kind == "pageTarget" && want_pages) {
                continue;
            }
            let label = xtext_of(p.children().find(|c| xln(*c) == "navLabel"))?;
            let place = p.children().find(|c| xln(*c) == "content");
            let (name, anchor) = match place {
                Some(c) => self.place(xattr(c, "src").unwrap_or(""), ncx)?,
                None => (None, String::new()),
            };
            if kind == "pageTarget" {
                if let Some(name) = name.filter(|n| !n.is_empty()) {
                    let label = if label.is_empty() { xattr(p, "value").unwrap_or("").to_string() } else { label };
                    self.pages.push((label, name, anchor));
                }
            } else if !label.is_empty() {
                let depth = p.ancestors().skip(1).filter(|a| xln(*a) == "navPoint").count() as i64 + 1;
                self.toc.push(Entry { label, depth, name, anchor });
            }
        }
        Ok(())
    }
}

fn xml_part(data: &[u8]) -> R<roxmltree::Document<'_>> {
    let mut i = 0;
    while let Some(p) = memchr::memchr(b'&', &data[i..]) {
        let s = &data[i + p + 1..];
        let n = s.iter().take(32).take_while(|c| c.is_ascii_alphanumeric()).count();
        if (2..=31).contains(&n) && s[0].is_ascii_alphabetic() && s.get(n) == Some(&b';') && !matches!(&s[..n], b"amp" | b"lt" | b"gt" | b"quot" | b"apos") {
            bail!("epub: html entity in xml");
        }
        i += p + 1;
    }
    xml_doc(data)
}

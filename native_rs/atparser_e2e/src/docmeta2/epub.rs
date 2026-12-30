// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use super::dm::*;
use crate::util::Bail;
use crate::xmlt::*;

fn itertext(n: N) -> String {
    let mut s = String::new();
    for d in n.descendants() {
        if d.is_text() {
            s.push_str(d.text().unwrap_or(""));
        }
    }
    s
}
fn tx(n: N) -> Option<String> {
    clean(&itertext(n))
}
pub const COMMENT_ERROR: &str = "epub-opf: ValueError: Input object is not an XML element: lxml.etree.";
fn opf_part(m: &mut Dm, data: &[u8]) -> R<()> {
    if data.is_empty() {
        return Ok(());
    }
    let t = decode(data)?;
    let doc = parse_commented(t)?;
    let root = doc.root_element();
    let md = match root.descendants().find(|e| e.is_element() && ln(*e) == "metadata") {
        Some(x) => x,
        None => return Ok(()),
    };
    m.std("epub-opf");
    let mut refines: Vec<(String, Vec<(String, Option<String>)>)> = vec![];
    for el in md.descendants().filter(|e| e.is_element()) {
        if ln(el) == "meta" {
            if let Some(r) = plain_attr(el, "refines").filter(|x| !x.is_empty()) {
                let key = r.trim_start_matches('#').to_string();
                let prop = plain_attr(el, "property").unwrap_or("").to_string();
                let v = tx(el);
                let pos = match refines.iter().position(|(k, _)| *k == key) {
                    Some(p) => p,
                    None => {
                        refines.push((key, vec![]));
                        refines.len() - 1
                    }
                };
                let e = &mut refines[pos].1;
                match e.iter_mut().find(|(k, _)| *k == prop) {
                    Some(x) => x.1 = v,
                    None => e.push((prop, v)),
                }
            }
        }
    }
    let refget = |id: &str, p: &str| -> Option<String> {
        refines.iter().find(|(k, _)| k == id).and_then(|(_, v)| v.iter().find(|(k, _)| k == p)).and_then(|x| x.1.clone())
    };
    let (mut creators, mut contributors, mut subjects): (Vec<String>, Vec<String>, Vec<String>) = (vec![], vec![], vec![]);
    let mut titles: Vec<(i32, String)> = vec![];
    for el in md.descendants().filter(|e| e.is_element() || e.is_comment() || e.is_pi()) {
        if !el.is_element() {
            let what = if el.is_comment() { "_Comment" } else { "_ProcessingInstruction" };
            m.errors.push(format!("{}{}", COMMENT_ERROR, what));
            return Ok(());
        }
        let k = ln(el);
        let v = tx(el);
        if k == "meta" {
            if plain_attr(el, "refines").map_or(false, |x| !x.is_empty()) {
                continue;
            }
            let prop = plain_attr(el, "property").filter(|x| !x.is_empty());
            let name = plain_attr(el, "name").filter(|x| !x.is_empty());
            if let Some(prop) = prop {
                m.raw("epub-opf", prop, MV::os(v.clone()));
                if prop == "dcterms:modified" {
                    m.put_date("modified", v.as_deref())?;
                } else if prop == "dcterms:created" {
                    m.put_date("created", v.as_deref())?;
                } else if !matches!(prop, "rendition:layout" | "rendition:spread" | "rendition:orientation") && v.is_some() {
                    m.custom(Some(prop), MV::os(v.clone()));
                }
            } else if let Some(name) = name {
                let c = plain_attr(el, "content");
                m.raw("epub-opf", &format!("name:{}", name), MV::os(c.map(|x| x.to_string())));
                if name == "generator" {
                    m.put_str("application", c);
                } else if name != "cover" && clean_o(c).is_some() {
                    m.custom(Some(name), MV::os(clean_o(c)));
                }
            }
            continue;
        }
        if el.id() == md.id() || matches!(k, "metadata" | "dc-metadata" | "x-metadata") || v.is_none() {
            continue;
        }
        let v = v.unwrap();
        let id = plain_attr(el, "id").unwrap_or("");
        let role: Option<String> = attr(Some(el), "role").filter(|x| !x.is_empty()).map(|x| x.to_string()).or_else(|| refget(id, "role"));
        match k {
            "title" => {
                let tt = refget(id, "title-type");
                titles.push((if tt.is_none() || tt.as_deref() == Some("main") { 0 } else { 1 }, v.clone()));
            }
            "creator" => {
                if role.is_none() || role.as_deref() == Some("aut") {
                    creators.push(v.clone());
                } else {
                    contributors.push(v.clone());
                }
            }
            "contributor" => contributors.push(v.clone()),
            "subject" => subjects.push(v.clone()),
            "description" => m.put_str("description", Some(&v)),
            "publisher" => m.put_str("publisher", Some(&v)),
            "language" => m.put_str("language", Some(&v)),
            "identifier" => m.put_str("identifier", Some(&v)),
            "rights" => m.put_str("rights", Some(&v)),
            "date" => {
                let ev = attr(Some(el), "event").unwrap_or("").to_lowercase();
                m.put_date(if ev == "modification" { "modified" } else { "created" }, Some(&v))?;
            }
            _ => {}
        }
        let suffix = if matches!(k, "creator" | "subject" | "title" | "contributor") { (creators.len() + subjects.len() + titles.len() + contributors.len()).to_string() } else { String::new() };
        m.raw("epub-opf", &format!("{}{}", k, suffix), MV::S(v));
    }
    if !titles.is_empty() {
        let mut t = titles.clone();
        t.sort_by_key(|x| x.0);
        m.put_str("title", Some(&t[0].1));
    }
    let mut authors: Vec<String> = vec![];
    for c in &creators {
        authors.extend(split_list(&[c], true));
    }
    let a: Vec<&str> = authors.iter().map(|x| x.as_str()).collect();
    m.put_items("authors", &a);
    let ss: Vec<&str> = subjects.iter().map(|x| x.as_str()).collect();
    let kw = split_list(&ss, false);
    m.put_items("keywords", &kw.iter().map(|x| x.as_str()).collect::<Vec<_>>());
    if !contributors.is_empty() {
        let items: Vec<MV> = contributors.iter().filter_map(|x| clean(x)).map(MV::S).collect();
        m.custom(Some("contributors"), MV::L(items));
    }
    Ok(())
}
pub fn epub(path: &str) -> R<Dm> {
    let z = crate::e2e::detect::metadata_zip(path)?;
    let mut opf: Option<String> = None;
    if z.has("META-INF/container.xml") {
        let b = z.read("META-INF/container.xml")?;
        if !b.is_empty() {
            let t = decode(&b)?;
            let doc = parse_commented(t)?;
            for rf in doc.root_element().descendants().filter(|e| e.is_element()) {
                if ln(rf) == "rootfile" {
                    opf = attr(Some(rf), "full-path").map(|x| x.to_string());
                    break;
                }
            }
        }
    }
    let have = opf.as_deref().map_or(false, |o| z.has(o));
    if !have {
        let mut names: Vec<&str> = z.entries.iter().map(|e| e.name.as_str()).filter(|n| n.ends_with(".opf")).collect();
        names.sort();
        opf = names.first().map(|x| x.to_string());
    }
    let mut m = Dm::new();
    if let Some(o) = opf {
        opf_part(&mut m, &z.read(&o)?)?;
    }
    Ok(m)
}
#[allow(dead_code)]
fn _b(_: Bail) {}

// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use super::dm::*;
use crate::bail;
use crate::xmlt::*;
use crate::zipr::Zip;

const ODF_STAT: [(&str, &str); 15] = [
    ("page-count", "pages"),
    ("word-count", "words"),
    ("character-count", "characters"),
    ("non-whitespace-character-count", "characters_no_spaces"),
    ("paragraph-count", "paragraphs"),
    ("table-count", "tables"),
    ("image-count", "images"),
    ("object-count", "objects"),
    ("cell-count", "cells"),
    ("sentence-count", "sentences"),
    ("syllable-count", "syllables"),
    ("row-count", "rows"),
    ("draw-count", "drawings"),
    ("frame-count", "frames"),
    ("ole-object-count", "ole_objects"),
];
fn itertext(n: N) -> String {
    let mut s = String::new();
    for d in n.descendants() {
        if d.is_text() {
            s.push_str(d.text().unwrap_or(""));
        }
    }
    s
}
pub fn round_half_even(x: f64) -> f64 {
    let r = x.round();
    if (x - x.trunc()).abs() == 0.5 {
        2.0 * (x / 2.0).round()
    } else {
        r
    }
}
fn duration_minutes(s: &str) -> R<Option<i64>> {
    let b = s.as_bytes();
    let mut i = 0;
    if i < b.len() && b[i] == b'-' {
        i += 1;
    }
    if !(i < b.len() && b[i] == b'P') {
        return Ok(None);
    }
    i += 1;
    let num = |i: usize, set: &dyn Fn(u8) -> bool, suf: u8| -> Option<(usize, usize)> {
        let mut j = i;
        while j < b.len() && set(b[j]) {
            j += 1;
        }
        if j > i && j < b.len() && b[j] == suf {
            Some((j, j + 1))
        } else {
            None
        }
    };
    let dg = |c: u8| c.is_ascii_digit();
    let dd = |c: u8| c.is_ascii_digit() || c == b'.';
    let mut vals = [0f64; 4];
    let mut p = i;
    if let Some((e, n)) = num(p, &dg, b'D') {
        vals[0] = s[p..e].parse::<f64>().map_err(|_| crate::util::Bail("dur".into()))?;
        p = n;
    }
    if p < b.len() && b[p] == b'T' {
        p += 1;
    }
    if let Some((e, n)) = num(p, &dg, b'H') {
        vals[1] = s[p..e].parse::<f64>().map_err(|_| crate::util::Bail("dur".into()))?;
        p = n;
    }
    if let Some((e, n)) = num(p, &dg, b'M') {
        vals[2] = s[p..e].parse::<f64>().map_err(|_| crate::util::Bail("dur".into()))?;
        p = n;
    }
    if let Some((e, n)) = num(p, &dd, b'S') {
        match s[p..e].parse::<f64>() {
            Ok(v) => vals[3] = v,
            Err(_) => bail!("dur-float"),
        }
        p = n;
    }
    if p != b.len() || s.bytes().any(|c| !c.is_ascii()) {
        return Ok(None);
    }
    let x = vals[0] * 1440.0 + vals[1] * 60.0 + vals[2] + vals[3] / 60.0;
    if !x.is_finite() || x.abs() > 9e15 {
        bail!("dur-big");
    }
    Ok(Some(round_half_even(x) as i64))
}
fn meta_part(m: &mut Dm, data: &[u8]) -> R<()> {
    if data.is_empty() {
        return Ok(());
    }
    let t = decode(data)?;
    let doc = parse(t)?;
    let root = doc.root_element();
    let meta = match root.descendants().find(|e| e.is_element() && ln(*e) == "meta") {
        Some(x) => x,
        None => return Ok(()),
    };
    m.std("odf-meta");
    let mut kws: Vec<Option<String>> = vec![];
    let (mut initial, mut creator): (Option<String>, Option<String>) = (None, None);
    for el in meta.children().filter(|c| c.is_element()) {
        let k = ln(el);
        let v = clean(&itertext(el));
        if k == "user-defined" {
            let n = attr(Some(el), "name");
            let t = attr(Some(el), "value-type").filter(|x| !x.is_empty()).unwrap_or("string");
            let val = typed(&itertext(el), t)?;
            m.raw("odf-meta", &format!("user:{}", n.unwrap_or("None")), val.clone());
            m.custom(n, val);
            continue;
        }
        if k == "document-statistic" {
            for a in el.attributes() {
                let an = a.name();
                m.raw("odf-meta", &format!("stat:{}", an), MV::s(a.value()));
                if let Some((_, sk)) = ODF_STAT.iter().find(|(x, _)| *x == an) {
                    m.stat_str(sk, a.value())?;
                }
            }
            continue;
        }
        if k == "template" {
            let v = attr(Some(el), "title").filter(|x| !x.is_empty()).or_else(|| attr(Some(el), "href"));
            m.put_str("template", v);
            m.raw("odf-meta", k, MV::os(v.map(|x| x.to_string())));
            continue;
        }
        let rk = if k != "keyword" { k.to_string() } else { format!("keyword{}", kws.len()) };
        m.raw("odf-meta", &rk, MV::os(v.clone()));
        match k {
            "title" => m.put_str("title", v.as_deref()),
            "subject" => m.put_str("subject", v.as_deref()),
            "description" => m.put_str("description", v.as_deref()),
            "keyword" => kws.push(v),
            "initial-creator" => initial = v,
            "creator" => creator = v,
            "creation-date" => m.put_date("created", v.as_deref())?,
            "date" => m.put_date("modified", v.as_deref())?,
            "print-date" => m.put_date("printed", v.as_deref())?,
            "language" => m.put_str("language", v.as_deref()),
            "editing-cycles" => m.put_str("revision", v.as_deref()),
            "generator" => m.put_str("application", v.as_deref()),
            "editing-duration" => {
                if let Some(mins) = duration_minutes(v.as_deref().unwrap_or(""))? {
                    m.stat("edit_minutes", mins);
                }
            }
            _ => {}
        }
    }
    let items: Vec<&str> = kws.iter().filter_map(|x| x.as_deref()).collect();
    let l = split_list(&items, false);
    m.put_items("keywords", &l.iter().map(|x| x.as_str()).collect::<Vec<_>>());
    m.put_split("authors", initial.as_deref());
    m.put_str("last_modified_by", creator.as_deref());
    Ok(())
}
fn struct_part(m: &mut Dm, z: &Zip, fmt: &str) -> R<()> {
    let full = matches!(fmt, "ods" | "ots" | "odp" | "otp");
    let data = z.read("content.xml")?;
    let t = decode(&data)?;
    if data.is_empty() {
        bail!("odf-empty-content");
    }
    if matches!(fmt, "odp" | "otp") && !t.contains("<!--") && !t.contains("<![CDATA[") && !t.contains("<!DOCTYPE") && t.contains("urn:oasis:names:tc:opendocument:xmlns:drawing:1.0") {
        let b = t.as_bytes();
        let n = memchr::memmem::find_iter(b, b"<draw:page").filter(|i| matches!(b.get(i + 10), Some(b' ') | Some(b'>') | Some(b'/') | Some(b'\t') | Some(b'\r') | Some(b'\n'))).count();
        if n > 0 {
            m.put_count("slide_count", Some(n as i64), true);
            return Ok(());
        }
    }
    let doc = parse(t)?;
    let mut tables: Vec<String> = vec![];
    let mut linked: Vec<usize> = vec![];
    let mut pages = 0i64;
    if full {
        for el in doc.root_element().descendants().filter(|e| e.is_element()) {
            let t = ln(el);
            let pn = el.parent().filter(|p| p.is_element()).map(|p| ln(p));
            match t {
                "table" => {
                    if pn == Some("spreadsheet") {
                        let nm = el.attributes().find(|a| a.namespace().is_some() && a.name() == "name").map(|a| a.value());
                        tables.push(clean_o(nm).unwrap_or_default());
                    }
                }
                "table-source" => {
                    if pn == Some("table") {
                        let gp = el.parent().and_then(|p| p.parent()).filter(|p| p.is_element()).map(|p| ln(p));
                        if gp == Some("spreadsheet") {
                            linked.push(tables.len().wrapping_sub(1));
                        }
                    }
                }
                "page" => {
                    if pn == Some("presentation") {
                        pages += 1;
                    }
                }
                _ => {}
            }
        }
    }
    if matches!(fmt, "ods" | "ots") {
        let mut lset: Vec<usize> = linked.clone();
        lset.sort();
        lset.dedup();
        if !lset.is_empty() {
            m.raw("odf-structure", "linked_tables", MV::I(lset.len() as i64));
        }
        let kept: Vec<String> = tables.iter().enumerate().filter(|(i, _)| !lset.contains(i)).map(|(_, t)| t.clone()).collect();
        m.put_count("sheet_count", Some(kept.len() as i64), true);
        m.sheet_names = Some(kept);
    }
    if matches!(fmt, "odp" | "otp") {
        m.put_count("slide_count", Some(pages), true);
    }
    if matches!(fmt, "odt" | "ott") {
        if let Some((_, v)) = m.stated.iter().find(|(k, _)| k == "pages") {
            let v = *v;
            m.put_count("page_count", Some(v), false);
        }
    }
    Ok(())
}
/// meta.xml alone: all a title needs, without parsing the content a second time
pub fn odf_meta(path: &str) -> R<Dm> {
    let z = crate::e2e::detect::metadata_zip(path)?;
    let mut m = Dm::new();
    if z.has("meta.xml") {
        meta_part(&mut m, &z.read("meta.xml")?)?;
    }
    Ok(m)
}
pub fn odf(path: &str, fmt: &str) -> R<Dm> {
    let z = crate::e2e::detect::metadata_zip(path)?;
    let mut m = Dm::new();
    if z.has("meta.xml") {
        meta_part(&mut m, &z.read("meta.xml")?)?;
    }
    if z.has("content.xml") {
        struct_part(&mut m, &z, fmt)?;
    }
    Ok(m)
}

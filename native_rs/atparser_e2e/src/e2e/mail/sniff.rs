// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use super::pats_gen::*;
use super::pystr::*;
use crate::bail;
use crate::docmeta2::codecs;
use crate::pre;
use crate::util::R;

const SNIFF_N: usize = 65536;
fn is_ctrl(c: char) -> bool {
    matches!(c as u32, 0..=8 | 0x0e..=0x1f | 0x7f..=0x84 | 0x86..=0x9f)
}
pub fn txt_head(data: &[u8], enccompare: bool) -> R<Option<(String, bool)>> {
    let trunc = data.len() > SNIFF_N;
    let raw = &data[..data.len().min(SNIFF_N)];
    if raw.is_empty() {
        return Ok(Some((String::new(), false)));
    }
    if raw.starts_with(&[0xff, 0xfe]) || raw.starts_with(&[0xfe, 0xff]) {
        bail!("sniff-utf16-bom");
    }
    if enccompare {
        if let Some(t) = crate::e2e::marks::py_head(raw, trunc)? {
            return Ok(Some((t, trunc)));
        }
    }
    if raw.contains(&0u8) {
        let ne = raw.iter().step_by(2).filter(|b| **b == 0).count();
        let no = raw.iter().skip(1).step_by(2).filter(|b| **b == 0).count();
        let lev = raw.len().div_ceil(2);
        if raw.len() >= 4 && std::cmp::max(ne, no) as f64 >= 0.3 * lev as f64 && std::cmp::min(ne, no) as f64 <= 0.02 * lev as f64 {
            bail!("sniff-utf16-nobom");
        }
        return Ok(None);
    }
    let mut raw = raw;
    if raw.starts_with(&[0xef, 0xbb, 0xbf]) {
        raw = &raw[3..];
    }
    let mut text: Option<String> = None;
    for enc in ["utf-8", "cp949"] {
        for cut in 0..4usize {
            let b = if trunc && cut > 0 { &raw[..raw.len().saturating_sub(cut)] } else { raw };
            let r = if enc == "utf-8" { std::str::from_utf8(b).ok().map(|s| s.to_string()) } else { codecs::cp949(b) };
            if let Some(t) = r {
                text = Some(t);
                break;
            }
            if !trunc {
                break;
            }
        }
        if text.is_some() {
            break;
        }
    }
    let text = match text {
        Some(t) => t,
        None => {
            let hi = raw.iter().filter(|x| **x >= 0x80).count();
            if hi as f64 > 0.3 * raw.len() as f64 {
                return Ok(None);
            }
            codecs::latin1(raw)
        }
    };
    let ctrl = text.chars().filter(|c| is_ctrl(*c)).count();
    if ctrl as f64 > 0.02 * std::cmp::max(clen(&text), 1) as f64 {
        return Ok(None);
    }
    Ok(Some((text, trunc)))
}
const EML_STD: &[&str] = &["received", "message-id", "mime-version", "return-path", "from", "to", "cc", "bcc", "subject", "date", "content-type", "content-transfer-encoding", "reply-to", "sender", "in-reply-to", "references", "delivered-to", "x-mailer", "user-agent", "content-disposition", "list-id", "x-originating-ip"];
const EML_STRONG: &[&str] = &["received", "message-id", "mime-version", "return-path"];
const EML_PREFIX: &[&str] = &["x-", "arc-", "dkim-", "authentication-", "list-", "resent-", "thread-", "content-", "mime-", "original-", "received-", "return-", "disposition-", "errors-", "precedence", "importance", "priority", "organization", "newsgroups", "path", "lines", "xref", "message-", "in-reply", "sender", "envelope-", "delivered-", "auto-submitted", "keywords", "comments"];
fn is_eml(text: &str) -> bool {
    let text = text.trim_start_matches(['\u{feff}', ' ', '\t', '\r', '\n']);
    let mut names: Vec<String> = vec![];
    let mut n = 0;
    let mut prev = false;
    let mut broke = false;
    for line in text.split('\n').take(200) {
        let line = line.trim_end_matches('\r');
        if line.is_empty() {
            broke = true;
            break;
        }
        if line.starts_with(' ') || line.starts_with('\t') {
            if !prev {
                return false;
            }
            continue;
        }
        if line.starts_with("From ") && n == 0 {
            prev = false;
            continue;
        }
        match pre!(CV1).mc(line) {
            None => return false,
            Some(m) => {
                let nm = lower(&m.gs(1));
                if !names.contains(&nm) {
                    names.push(nm);
                }
                n += 1;
                prev = true;
            }
        }
    }
    if !broke {
        return false;
    }
    let std_: Vec<&String> = names.iter().filter(|x| EML_STD.contains(&x.as_str())).collect();
    let mailish = names.iter().filter(|nm| EML_STD.contains(&nm.as_str()) || EML_PREFIX.iter().any(|p| nm.starts_with(p))).count();
    if (mailish as f64) < 0.8 * names.len() as f64 {
        return false;
    }
    let has = |k: &str| std_.iter().any(|x| x.as_str() == k);
    std_.len() >= 3 && (EML_STRONG.iter().any(|k| has(k)) || (has("from") && has("date")))
}
fn splitlines(s: &str) -> Vec<&str> {
    crate::docmeta2::text::splitlines(s)
}
fn csv_delim(text: &str, trunc: bool) -> R<Option<char>> {
    let mut text = text;
    if trunc {
        if let Some(p) = text.rfind('\n') {
            text = &text[..p + 1];
        }
    }
    let lines: Vec<&str> = splitlines(text).into_iter().filter(|l| !is_blank(l)).collect();
    if lines.len() < 2 {
        return Ok(None);
    }
    if text.contains('"') {
        bail!("sniff-csv-quote");
    }
    let mut best: Option<((usize, f64), char)> = None;
    for d in [',', '\t', ';', '|'] {
        if d == '|' {
            if lines.iter().filter(|l| lstrip(l).starts_with('|')).count() as f64 > 0.5 * lines.len() as f64 {
                continue;
            }
            if lines.iter().any(|l| pre!(CV2).m(l)) {
                continue;
            }
        }
        let mut rows: Vec<usize> = vec![];
        let tn = text;
        for l in tn.split(['\n', '\r']) {
            let fields: Vec<&str> = l.split(d).collect();
            if l.is_empty() {
                continue;
            }
            if fields.iter().any(|c| !is_blank(c)) {
                rows.push(fields.len());
            }
        }
        if rows.len() < 2 {
            continue;
        }
        let mut cnt: std::collections::BTreeMap<usize, usize> = Default::default();
        let mut order: Vec<usize> = vec![];
        for r in &rows {
            if !cnt.contains_key(r) {
                order.push(*r);
            }
            *cnt.entry(*r).or_insert(0) += 1;
        }
        let mut mode = order[0];
        let mut mc = cnt[&mode];
        for k in &order {
            if cnt[k] > mc {
                mc = cnt[k];
                mode = *k;
            }
        }
        if mode < 2 || (mc as f64) < 0.9 * rows.len() as f64 {
            continue;
        }
        let key = (mode, mc as f64 / rows.len() as f64);
        if best.map_or(true, |b| key > b.0) {
            best = Some((key, d));
        }
    }
    Ok(best.map(|b| b.1))
}
fn is_md(text: &str) -> bool {
    let lines = splitlines(text);
    let mut kinds: std::collections::BTreeSet<char> = Default::default();
    let (mut hl, mut fence) = (0, 0);
    for (i, ln) in lines.iter().enumerate() {
        if pre!(CV5).m(ln) {
            fence += 1;
        } else if pre!(CV3).m(ln) {
            kinds.insert('h');
            hl += 1;
        } else if pre!(CV4).m(ln) {
            kinds.insert('l');
            hl += 1;
        } else if pre!(CV8).m(ln) && i > 0 && lines[i - 1].contains('|') {
            kinds.insert('t');
        } else if pre!(CV9).m(ln) && i > 0 && !is_blank(lines[i - 1]) && !(lines[i - 1].starts_with('-') || lines[i - 1].starts_with('=') || lines[i - 1].starts_with('|')) && clen(lines[i - 1]) < 120 {
            kinds.insert('s');
        } else if pre!(CV10).m(ln) {
            kinds.insert('q');
        }
        if pre!(CV6).s(ln) {
            kinds.insert('a');
        }
        if pre!(CV7).s(ln) {
            kinds.insert('e');
        }
    }
    if fence >= 2 {
        kinds.insert('f');
    }
    kinds.len() >= 2 || hl >= 3
}
pub fn sniff_text(data: &[u8], enccompare: bool) -> R<Option<&'static str>> {
    let (text, trunc) = match txt_head(data, enccompare)? {
        None => return Ok(None),
        Some(x) => x,
    };
    if is_eml(&text) {
        return Ok(Some("eml"));
    }
    let low: String = lower(&text.chars().take(4096).collect::<String>());
    if low.contains("<html") || low.contains("<!doctype html") {
        return Ok(Some("html"));
    }
    if let Some(d) = csv_delim(&text, trunc)? {
        return Ok(Some(if d == '\t' { "tsv" } else { "csv" }));
    }
    if is_md(&text) {
        return Ok(Some("md"));
    }
    Ok(Some("txt"))
}

// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use crate::util::{Bail, R};
use regex::Regex;
use std::cell::RefCell;
use std::sync::OnceLock;

pub const CAPTION_LIMIT: usize = 600;

thread_local! {
    pub static FORM: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    pub static PIPES: RefCell<Vec<(String, String)>> = const { RefCell::new(Vec::new()) };
    pub static META_MD: RefCell<Option<String>> = const { RefCell::new(None) };
}

macro_rules! re {
    ($name:ident, $p:expr) => {
        fn $name() -> &'static Regex {
            static R: OnceLock<Regex> = OnceLock::new();
            R.get_or_init(|| Regex::new(&$p).unwrap())
        }
    };
}
const WS: &str = r"\t\n\x0B\x0C\r\x1C-\x1F \x{85}\x{A0}\x{1680}\x{2000}-\x{200A}\x{2028}\x{2029}\x{202F}\x{205F}\x{3000}";
fn py_space(c: char) -> bool {
    matches!(c, '\t'..='\r' | '\u{1c}'..='\u{20}' | '\u{85}' | '\u{a0}' | '\u{1680}' | '\u{2000}'..='\u{200a}' | '\u{2028}' | '\u{2029}' | '\u{202f}' | '\u{205f}' | '\u{3000}')
}
re!(value_rx, format!(r"^(?:[{w}(△▲▼$€£¥₩+−-]*\d[\d.,:/{w}-]*(?:%|[a-zA-Z가-힣]{{1,3}})?[)%]*|\d{{1,4}}[-./년][{w}]?\d{{1,2}}(?:[-./월][{w}]?\d{{1,4}}일?)?.{{0,6}}|\d{{1,2}}[ -][A-Za-z]{{3,9}}[ -]\d{{2,4}})$", w = WS));
re!(tagged_rx, r"<[^>]*>".to_string());
re!(anytag_rx, r"<(!--|/?[A-Za-z][A-Za-z0-9-]*)".to_string());
re!(mathbar_rx, r"\$[^$]*\|[^$]*\$".to_string());
re!(dashrow_rx, r"^:?--+:?$".to_string());
re!(struct_rx, r"</?(?:table|thead|tbody|tfoot|tr|td|th|caption)(?-u:\b)[^<>]*>".to_string());

const INLINE: &[&str] = &["br", "sup", "sub", "b", "i", "u", "s", "em", "strong", "code", "a", "span", "img", "figure", "del", "ins", "mark", "small"];

fn squeeze(t: &str) -> String {
    t.split(py_space).filter(|x| !x.is_empty()).collect::<Vec<_>>().join(" ")
}

fn can_head(row: &[String], width: usize) -> bool {
    let x: Vec<String> = row.iter().map(|c| squeeze(&tagged_rx().replace_all(c, " "))).filter(|t| !t.is_empty()).collect();
    width > 2 && x.len() >= 2 && x.iter().all(|t| crate::xlsx::join::is_word(t)) && !x.iter().any(|t| value_rx().is_match(t) || t.ends_with(':') || t.ends_with('：') || t.chars().count() > 80)
}

fn blank(c: &str) -> bool {
    c.chars().all(py_space)
}

fn header(heads: &[Option<Vec<bool>>], texts: &[Vec<String>]) -> Option<Vec<usize>> {
    let (first, h0) = (&texts[0], &heads[0]);
    if first.iter().filter(|c| !blank(c)).count() < 2 {
        return None;
    }
    if !heads[1..].iter().any(|h| h.is_some()) {
        return match h0 {
            None => can_head(first, texts.iter().map(|r| r.len()).max().unwrap_or(0)).then(Vec::new),
            Some(h) => h.iter().zip(first).all(|(&h, c)| h || blank(c)).then(Vec::new),
        };
    }
    let marks: Vec<Vec<bool>> = heads
        .iter()
        .zip(texts)
        .map(|(hs, r)| match hs {
            Some(hs) => hs.iter().zip(r).map(|(&h, c)| h || blank(c)).collect(),
            None => r.iter().map(|c| blank(c)).collect(),
        })
        .collect();
    if marks.iter().all(|r| r.iter().all(|&m| m)) {
        return Some(vec![]);
    }
    if !marks[0].iter().all(|&m| m) {
        return None;
    }
    let mut cols: Vec<usize> = vec![];
    for hs in heads[1..].iter().flatten() {
        for (j, &h) in hs.iter().enumerate() {
            if h && !cols.contains(&j) {
                cols.push(j);
            }
        }
    }
    marks[1..].iter().all(|r| cols.iter().all(|&j| j >= r.len() || r[j])).then_some(cols)
}

fn plain(c: &str) -> String {
    if !c.contains('&') {
        return c.to_string();
    }
    let c = c.replace("&gt;", ">");
    let mut out = String::with_capacity(c.len());
    let mut rest = c.as_str();
    while let Some(i) = rest.find("&amp;") {
        let after = &rest[i + 5..];
        let b = after.as_bytes();
        let entity = b.first().map_or(false, |&x| x.is_ascii_alphabetic() || x == b'#') && {
            let n = b[1..].iter().take_while(|x| x.is_ascii_alphanumeric()).count();
            b.get(1 + n) == Some(&b';')
        };
        out.push_str(&rest[..i]);
        out.push_str(if entity { "&amp;" } else { "&" });
        rest = after;
    }
    out.push_str(rest);
    out
}

fn code_spans(c: &str) -> R<String> {
    use pyo3::prelude::*;
    Python::attach(|py| -> PyResult<String> {
        let m = py.import("atparser.compactmd")?;
        m.getattr("_CODESPAN")?.call_method1("sub", (m.getattr("_code")?, c))?.extract()
    })
    .map_err(|e| Bail(format!("codespan: {}", e).chars().take(60).collect()))
}

fn cell(c: &str) -> R<Option<String>> {
    if c.contains('<') && anytag_rx().captures_iter(c).any(|m| !INLINE.contains(&m[1].trim_start_matches('/').to_ascii_lowercase().as_str())) {
        return Ok(None);
    }
    let joined = c.replace('\n', " ");
    let p = plain(&joined);
    let mut c = p.trim_matches(|x| x == ' ' || x == '\t').to_string();
    if c.contains('`') && c.contains('&') {
        c = code_spans(&c)?;
    }
    if c.contains('|') {
        if c.contains("\\|") || (c.contains('$') && mathbar_rx().is_match(&c)) {
            return Ok(None);
        }
        c = c.replace('|', "\\|");
    }
    Ok(Some(c))
}

pub fn pipe_rows(heads: &[Option<Vec<bool>>], texts: &[Vec<String>]) -> R<Option<String>> {
    let labels = match header(heads, texts) {
        Some(l) => l,
        None => return Ok(None),
    };
    let w = texts.iter().map(|r| r.len()).max().unwrap_or(0);
    let mut lines: Vec<String> = vec![];
    for row in texts {
        let special = row.iter().any(|x| x.bytes().any(|b| matches!(b, b'<' | b'|' | b'&' | b'\n')));
        let mut r: Vec<String> = Vec::with_capacity(row.len());
        for c in row {
            if special {
                match cell(c)? {
                    Some(c) => r.push(c),
                    None => return Ok(None),
                }
            } else {
                r.push(c.trim_matches(|x| x == ' ' || x == '\t').to_string());
            }
        }
        if row.iter().any(|c| c.contains("--")) && r.iter().all(|c| dashrow_rx().is_match(c)) {
            return Ok(None);
        }
        let mut line = String::from("|");
        for c in &r {
            if c.is_empty() {
                line.push_str(" |");
            } else {
                line.push(' ');
                line.push_str(c);
                line.push_str(" |");
            }
        }
        if lines.is_empty() {
            for _ in r.len()..w {
                line.push_str(" |");
            }
        }
        if r.is_empty() && w == 0 {
            line = "|".to_string();
        }
        lines.push(line);
    }
    let mut sep = String::from("|");
    for j in 0..w {
        sep.push_str(if labels.contains(&j) { ":--|" } else { "---|" });
    }
    lines.insert(1.min(lines.len()), sep);
    Ok(Some(lines.join("\n")))
}

pub fn tight(t: &str) -> String {
    let mut s = String::with_capacity(t.len());
    let (mut pos, mut prev_end) = (0, None);
    for m in struct_rx().find_iter(t) {
        if let Some(e) = prev_end {
            let gap = &t[e..m.start()];
            if !gap.is_empty() && blank(gap) {
                s.push_str(&t[pos..e]);
                pos = m.start();
            }
        }
        prev_end = Some(m.end());
    }
    s.push_str(&t[pos..]);
    let mut out = String::with_capacity(s.len() + 64);
    let (mut pos, mut depth) = (0, 0i64);
    for m in struct_rx().find_iter(&s) {
        let g = m.as_str();
        if g.starts_with("<table") {
            depth += 1;
        } else if depth == 1 && (g.starts_with("<tr") || g.starts_with("</table")) {
            out.push_str(&s[pos..m.start()]);
            out.push('\n');
            pos = m.start();
        }
        if g.starts_with("</table") {
            depth -= 1;
        }
    }
    out.push_str(&s[pos..]);
    out
}

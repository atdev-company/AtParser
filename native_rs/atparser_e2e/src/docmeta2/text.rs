// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use super::codecs;
use super::dm::*;
use crate::bail;
use crate::unitab2::is_w;
use crate::util::{is_space, strip};

pub fn splitlines(s: &str) -> Vec<&str> {
    let mut out = vec![];
    let b = s.as_bytes();
    let mut start = 0;
    let mut it = s.char_indices().peekable();
    while let Some((i, c)) = it.next() {
        let brk = matches!(c, '\n' | '\r' | '\x0b' | '\x0c' | '\x1c' | '\x1d' | '\x1e' | '\u{85}' | '\u{2028}' | '\u{2029}');
        if brk {
            out.push(&s[start..i]);
            let mut next = i + c.len_utf8();
            if c == '\r' && next < b.len() && b[next] == b'\n' {
                it.next();
                next += 1;
            }
            start = next;
        }
    }
    if start < s.len() {
        out.push(&s[start..]);
    }
    out
}
fn decode(data: &[u8]) -> R<(String, &'static str, bool)> {
    if data.starts_with(b"\xef\xbb\xbf") {
        let body = &data[3..];
        return match std::str::from_utf8(body) {
            Ok(s) => Ok((s.to_string(), "utf-8", true)),
            Err(_) => bail!("text-bom-utf8-invalid"),
        };
    }
    if data.starts_with(b"\xff\xfe") {
        return Ok((codecs::utf16(&data[2..], true), "utf-16", true));
    }
    if data.starts_with(b"\xfe\xff") {
        return Ok((codecs::utf16(&data[2..], false), "utf-16", true));
    }
    match std::str::from_utf8(data) {
        Ok(s) => return Ok((s.to_string(), "utf-8", false)),
        Err(e) => {
            let st = e.valid_up_to();
            if st >= data.len().saturating_sub(3) {
                if let Ok(s) = std::str::from_utf8(&data[..st]) {
                    return Ok((s.to_string(), "utf-8", false));
                }
            }
        }
    }
    if !std::env::var("ATPARSER_HCONV").map_or(false, |v| v.contains("-enccompare")) {
        let (s, enc, bom) = crate::e2e::marks::py_text_decode(data)?;
        const NAMES: [&str; 12] = ["cp949", "utf-8", "cp1252", "gb18030", "cp932", "big5hkscs", "euc_jp", "utf-16-le", "utf-16-be", "latin-1", "utf-16", "big5"];
        return match NAMES.iter().find(|n| **n == enc) {
            Some(n) => Ok((s, n, bom)),
            None => bail!("text-encoding-name"),
        };
    }
    if let Some(s) = codecs::cp949(data) {
        let hi: Vec<char> = s.chars().filter(|c| (*c as u32) >= 0x80).collect();
        let han = hi.iter().filter(|c| ('\u{ac00}'..='\u{d7a3}').contains(c)).count();
        if !hi.is_empty() && han as f64 >= 0.6 * hi.len() as f64 {
            return Ok((s, "cp949", false));
        }
    }
    if let Some(s) = codecs::cp1252(data) {
        return Ok((s, "cp1252", false));
    }
    Ok((codecs::latin1(data), "latin-1", false))
}
fn csv_rows(s: &str, delim: char) -> R<Vec<Vec<String>>> {
    #[derive(PartialEq, Clone, Copy)]
    enum St {
        StartRecord,
        StartField,
        InField,
        InQuoted,
        QuoteInQuoted,
        EatCrnl,
    }
    let mut lines: Vec<&str> = vec![];
    let mut st0 = 0;
    for (i, c) in s.char_indices() {
        if c == '\n' {
            lines.push(&s[st0..i + 1]);
            st0 = i + 1;
        }
    }
    if st0 < s.len() {
        lines.push(&s[st0..]);
    }
    let mut rows = vec![];
    let mut li = 0;
    while li < lines.len() {
        let mut state = St::StartRecord;
        let mut fields: Vec<String> = vec![];
        let mut cur = String::new();
        let mut cur_len = 0usize;
        loop {
            if li >= lines.len() {
                if cur_len != 0 || state == St::InQuoted {
                    fields.push(std::mem::take(&mut cur));
                }
                break;
            }
            let line = lines[li];
            li += 1;
            let chars: Vec<char> = line.chars().collect();
            let total = chars.len() + 1;
            for k in 0..total {
                let c = if k < chars.len() {
                    if chars[k] == '\0' {
                        bail!("csv-nul");
                    }
                    chars[k]
                } else {
                    '\0'
                };
                match state {
                    St::StartRecord => {
                        if c == '\0' {
                            continue;
                        } else if c == '\n' || c == '\r' {
                            state = St::EatCrnl;
                            continue;
                        }
                        state = St::StartField;
                        if c == '\n' || c == '\r' || c == '\0' {
                            unreachable!();
                        } else if c == '"' {
                            state = St::InQuoted;
                        } else if c == delim {
                            fields.push(std::mem::take(&mut cur));
                            cur_len = 0;
                        } else {
                            cur.push(c);
                            cur_len += 1;
                            state = St::InField;
                        }
                    }
                    St::StartField => {
                        if c == '\n' || c == '\r' || c == '\0' {
                            fields.push(std::mem::take(&mut cur));
                            cur_len = 0;
                            state = if c == '\0' { St::StartRecord } else { St::EatCrnl };
                        } else if c == '"' {
                            state = St::InQuoted;
                        } else if c == delim {
                            fields.push(std::mem::take(&mut cur));
                            cur_len = 0;
                        } else {
                            cur.push(c);
                            cur_len += 1;
                            state = St::InField;
                        }
                    }
                    St::InField => {
                        if c == '\n' || c == '\r' || c == '\0' {
                            fields.push(std::mem::take(&mut cur));
                            cur_len = 0;
                            state = if c == '\0' { St::StartRecord } else { St::EatCrnl };
                        } else if c == delim {
                            fields.push(std::mem::take(&mut cur));
                            cur_len = 0;
                            state = St::StartField;
                        } else {
                            cur.push(c);
                            cur_len += 1;
                        }
                    }
                    St::InQuoted => {
                        if c == '\0' {
                        } else if c == '"' {
                            state = St::QuoteInQuoted;
                        } else {
                            cur.push(c);
                            cur_len += 1;
                        }
                    }
                    St::QuoteInQuoted => {
                        if c == '"' {
                            cur.push(c);
                            cur_len += 1;
                            state = St::InQuoted;
                        } else if c == delim {
                            fields.push(std::mem::take(&mut cur));
                            cur_len = 0;
                            state = St::StartField;
                        } else if c == '\n' || c == '\r' || c == '\0' {
                            fields.push(std::mem::take(&mut cur));
                            cur_len = 0;
                            state = if c == '\0' { St::StartRecord } else { St::EatCrnl };
                        } else {
                            cur.push(c);
                            cur_len += 1;
                            state = St::InField;
                        }
                    }
                    St::EatCrnl => {
                        if c == '\n' || c == '\r' {
                        } else if c == '\0' {
                            state = St::StartRecord;
                        } else {
                            bail!("csv-newline-in-field");
                        }
                    }
                }
                if cur_len > 131072 {
                    bail!("csv-field-limit");
                }
            }
            if state == St::StartRecord {
                break;
            }
        }
        rows.push(fields);
    }
    Ok(rows)
}
const FM_MAP: [(&str, &str); 21] = [
    ("title", "title"),
    ("author", "authors"),
    ("authors", "authors"),
    ("creator", "authors"),
    ("date", "created"),
    ("created", "created"),
    ("updated", "modified"),
    ("modified", "modified"),
    ("lastmod", "modified"),
    ("tags", "keywords"),
    ("keywords", "keywords"),
    ("description", "description"),
    ("summary", "description"),
    ("subject", "subject"),
    ("lang", "language"),
    ("language", "language"),
    ("category", "category"),
    ("categories", "category"),
    ("publisher", "publisher"),
    ("rights", "rights"),
    ("license", "rights"),
];
#[derive(Clone)]
enum FV {
    S(String),
    L(Vec<String>),
}
fn front_matter(s: &str) -> Option<&str> {
    if !s.starts_with("---") {
        return None;
    }
    let c: Vec<(usize, char)> = s.char_indices().collect();
    let n = c.len();
    let at = |i: usize| -> usize { if i < n { c[i].0 } else { s.len() } };
    let mut run_end = 3;
    while run_end < n && is_space(c[run_end].1) {
        run_end += 1;
    }
    let mut e = run_end;
    while e > 3 {
        if c[e - 1].1 == '\n' {
            let mut q = e;
            while q < n {
                if c[q].1 == '\n' {
                    let t = [q + 1, q + 2, q + 3];
                    let dash = t.iter().all(|&i| i < n && c[i].1 == '-');
                    let dots = t.iter().all(|&i| i < n && c[i].1 == '.');
                    if dash || dots {
                        let mut w = q + 4;
                        let mut nl = false;
                        while w < n && is_space(c[w].1) {
                            if c[w].1 == '\n' {
                                nl = true;
                            }
                            w += 1;
                        }
                        if nl || w >= n {
                            return Some(&s[at(e)..at(q)]);
                        }
                    }
                }
                q += 1;
            }
        }
        e -= 1;
    }
    None
}
fn fm_key(line: &str) -> Option<(String, &str)> {
    let mut it = line.char_indices();
    let (_, c0) = it.next()?;
    if !(c0.is_ascii_alphabetic() || c0 == '_') {
        return None;
    }
    let mut end = c0.len_utf8();
    for (i, c) in line.char_indices().skip(1) {
        if is_w(c) || c == '-' {
            end = i + c.len_utf8();
        } else {
            break;
        }
    }
    let rest = line[end..].trim_start_matches(is_space);
    let rest = rest.strip_prefix(':')?;
    let val = rest.trim_start_matches(is_space);
    Some((line[..end].to_string(), val))
}
fn front(m: &mut Dm, body: &str) -> R<()> {
    m.std("yaml-front-matter");
    let mut cur: Option<String> = None;
    let mut data: Vec<(String, FV)> = vec![];
    let setv = |data: &mut Vec<(String, FV)>, k: &str, v: FV| {
        if let Some(e) = data.iter_mut().find(|e| e.0 == k) {
            e.1 = v;
        } else {
            data.push((k.to_string(), v));
        }
    };
    for line in splitlines(body) {
        if let Some((k, v0)) = fm_key(line) {
            let k = k.to_lowercase();
            if !k.is_ascii() {
                bail!("fm-key-unicode");
            }
            let v = strip(v0);
            let fv = if v.starts_with('[') && v.ends_with(']') && v.len() >= 2 {
                let inner = &v[1..v.len() - 1];
                FV::L(inner.split(',').filter(|x| !strip(x).is_empty()).map(|x| strip(x).trim_matches(|c| c == '\'' || c == '"').to_string()).collect())
            } else if v.is_empty() {
                FV::L(vec![])
            } else {
                FV::S(v.trim_matches(|c| c == '\'' || c == '"').to_string())
            };
            setv(&mut data, &k, fv);
            cur = Some(k);
            continue;
        }
        let t = line.trim_start_matches(is_space);
        if let Some(r) = t.strip_prefix('-') {
            if r.starts_with(is_space) && !r.is_empty() {
                let val = r.trim_start_matches(is_space);
                if let Some(k) = &cur {
                    if let Some(e) = data.iter_mut().find(|e| &e.0 == k) {
                        if let FV::L(l) = &mut e.1 {
                            l.push(strip(val).trim_matches(|c| c == '\'' || c == '"').to_string());
                        }
                    }
                }
            }
        }
    }
    for (k, v) in data {
        let rv = match &v {
            FV::S(s) => MV::S(s.clone()),
            FV::L(l) => MV::S(l.join("; ")),
        };
        m.raw("yaml-front-matter", &k, rv);
        let f = FM_MAP.iter().find(|(a, _)| *a == k).map(|x| x.1);
        let mut v = v;
        if f == Some("category") {
            if let FV::L(l) = &v {
                v = FV::S(l.join(", "));
            }
        }
        if let Some(f) = f {
            match (&v, f) {
                (FV::S(s), "authors") => m.put_split("authors", Some(s)),
                (FV::S(s), "keywords") => m.put_split("keywords", Some(s)),
                (FV::L(l), "authors") | (FV::L(l), "keywords") => {
                    let items: Vec<&str> = l.iter().map(|x| x.as_str()).collect();
                    m.put_items(f, &items);
                }
                (FV::S(s), "created") | (FV::S(s), "modified") => m.put_date(f, Some(s))?,
                (FV::S(s), _) => m.put_str(f, Some(s)),
                (FV::L(_), _) => bail!("fm-list-in-str-field"),
            }
        } else {
            match &v {
                FV::S(s) => {
                    if !s.is_empty() {
                        m.custom(Some(&k), MV::S(s.clone()));
                    }
                }
                FV::L(l) => {
                    if !l.is_empty() {
                        let items: Vec<MV> = l.iter().filter_map(|x| clean(x)).map(MV::S).collect();
                        m.custom(Some(&k), MV::L(items));
                    }
                }
            }
        }
    }
    Ok(())
}
pub fn text(path: &str, fmt: &str) -> R<Dm> {
    const LIMIT: usize = 8 * 1024 * 1024;
    let data = crate::e2e::detect::metadata_prefix(path, LIMIT)?;
    let (s, enc, bom) = decode(&data[..data.len().min(LIMIT)])?;
    let mut m = Dm::new();
    m.std("text");
    let head: String = s.chars().take(65536).collect();
    let le = if head.contains("\r\n") {
        MV::s("crlf")
    } else if head.contains('\r') {
        MV::s("cr")
    } else if s.contains('\n') {
        MV::s("lf")
    } else {
        MV::N
    };
    let lines = splitlines(&s);
    let mut info: Vec<(String, MV)> = vec![
        ("encoding".into(), MV::s(enc)),
        ("bom".into(), MV::B(bom)),
        ("line_ending".into(), le),
        ("n_lines".into(), MV::I(lines.len() as i64)),
        ("delimiter".into(), MV::N),
        ("n_rows".into(), MV::N),
        ("n_cols".into(), MV::N),
    ];
    if fmt == "csv" || fmt == "tsv" {
        let mut delim: Option<char> = if fmt == "tsv" { Some('\t') } else { None };
        if delim.is_none() {
            let mut best: Option<char> = None;
            let mut score = -1.0f64;
            for d in [',', '\t', ';', '|'] {
                let cs: Vec<usize> = lines.iter().take(200).filter(|l| !strip(l).is_empty()).map(|l| l.matches(d).count()).collect();
                if cs.is_empty() || *cs.iter().max().unwrap() == 0 {
                    continue;
                }
                let mut cnt: std::collections::BTreeMap<usize, usize> = Default::default();
                for c in &cs {
                    *cnt.entry(*c).or_insert(0) += 1;
                }
                let mx = *cnt.values().max().unwrap();
                let order = pyset_order(&cs);
                let mode = *order.iter().find(|k| cnt[*k] == mx).unwrap();
                let sc = (mx * if mode != 0 { 1 } else { 0 }) as f64 + if d == ',' { 0.5 } else { 0.0 };
                if mode != 0 && sc > score {
                    best = Some(d);
                    score = sc;
                }
            }
            if best.is_none() {
                let sample: String = lines.iter().take(200).cloned().collect::<Vec<_>>().join("\n");
                if sample.contains(|c| matches!(c, ',' | '\t' | ';' | '|')) {
                    bail!("csv-sniffer-needed");
                }
            }
            delim = Some(best.unwrap_or(','));
        }
        let d = delim.unwrap();
        let rows: Vec<Vec<String>> = csv_rows(&s, d)?.into_iter().filter(|r| r.iter().any(|c| !strip(c).is_empty())).collect();
        info[4].1 = MV::S(d.to_string());
        info[5].1 = MV::I(rows.len() as i64);
        if !rows.is_empty() {
            info[6].1 = MV::I(rows.iter().map(|r| r.len()).max().unwrap() as i64);
        }
    }
    m.text = MV::D(info);
    if fmt == "md" {
        if let Some(b) = front_matter(&s) {
            front(&mut m, b)?;
        }
    }
    Ok(m)
}

fn pyset_order(items: &[usize]) -> Vec<usize> {
    const PROBES: usize = 9;
    fn insert(tab: &mut Vec<Option<usize>>, key: usize) -> bool {
        let mask = tab.len() - 1;
        let mut perturb = key;
        let mut i = key & mask;
        loop {
            if i + PROBES <= mask {
                for j in 0..=PROBES {
                    match tab[i + j] {
                        None => {
                            tab[i + j] = Some(key);
                            return true;
                        }
                        Some(k) if k == key => return false,
                        _ => {}
                    }
                }
            } else {
                match tab[i] {
                    None => {
                        tab[i] = Some(key);
                        return true;
                    }
                    Some(k) if k == key => return false,
                    _ => {}
                }
            }
            perturb >>= 5;
            i = (i.wrapping_mul(5).wrapping_add(1).wrapping_add(perturb)) & mask;
        }
    }
    let mut tab: Vec<Option<usize>> = vec![None; 8];
    let mut used = 0usize;
    for &k in items {
        if insert(&mut tab, k) {
            used += 1;
            if used * 5 >= (tab.len() - 1) * 3 {
                let newsize = if used > 50000 { used * 2 } else { used * 4 };
                let mut n = 8;
                while n <= newsize {
                    n <<= 1;
                }
                let mut nt: Vec<Option<usize>> = vec![None; n];
                for e in tab.iter().flatten() {
                    insert(&mut nt, *e);
                }
                tab = nt;
            }
        }
    }
    tab.into_iter().flatten().collect()
}

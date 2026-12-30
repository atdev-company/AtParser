// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use super::csvgrid;
use crate::tir::hc::Hc;
use crate::bail;
use crate::util::{is_space, strip, R};
use crate::val::*;
use crate::xlsx::layout::{note_tail, Cells, LFlags};

const DELIMS: &str = ",\t;|";

fn guess_delimiter(sample: &str) -> Option<char> {
    let data: Vec<&str> = sample.split('\n').filter(|l| !l.is_empty()).collect();
    let chunk = std::cmp::min(10, data.len());
    let mut iteration = 0usize;
    let mut cf: Vec<Vec<(u32, i64)>> = vec![Vec::new(); 127];
    let mut modes: Vec<Option<(u32, i64)>> = vec![None; 127];
    let mut mode_order: Vec<usize> = Vec::new();
    let mut delims: Vec<(usize, (u32, i64))> = Vec::new();
    let (mut start, mut end) = (0usize, chunk);
    while start < data.len() {
        iteration += 1;
        for line in &data[start..std::cmp::min(end, data.len())] {
            let mut cnt = [0u32; 127];
            for b in line.bytes() {
                if b < 127 {
                    cnt[b as usize] += 1;
                }
            }
            for ch in 0..127usize {
                let f = cnt[ch];
                match cf[ch].iter_mut().find(|e| e.0 == f) {
                    Some(e) => e.1 += 1,
                    None => cf[ch].push((f, 1)),
                }
            }
        }
        for ch in 0..127usize {
            let items = &cf[ch];
            if items.is_empty() {
                continue;
            }
            if items.len() == 1 && items[0].0 == 0 {
                continue;
            }
            let m = if items.len() > 1 {
                let mut best = 0usize;
                for (i, it) in items.iter().enumerate() {
                    if it.1 > items[best].1 {
                        best = i;
                    }
                }
                let rest: i64 = items.iter().enumerate().filter(|(i, _)| *i != best).map(|(_, x)| x.1).sum();
                (items[best].0, items[best].1 - rest)
            } else {
                items[0]
            };
            if modes[ch].is_none() {
                mode_order.push(ch);
            }
            modes[ch] = Some(m);
        }
        let total = std::cmp::min(chunk * iteration, data.len()) as f64;
        let mut consistency = 1.0f64;
        let threshold = 0.9f64;
        while delims.is_empty() && consistency >= threshold {
            for &k in &mode_order {
                let v = modes[k].unwrap();
                if v.0 > 0 && v.1 > 0 && (v.1 as f64 / total) >= consistency && DELIMS.as_bytes().contains(&(k as u8)) {
                    match delims.iter_mut().find(|e| e.0 == k) {
                        Some(e) => e.1 = v,
                        None => delims.push((k, v)),
                    }
                }
            }
            consistency -= 0.01;
        }
        if delims.len() == 1 {
            return Some(delims[0].0 as u8 as char);
        }
        start = end;
        end += chunk;
    }
    if delims.is_empty() {
        return None;
    }
    for d in [b',', b'\t', b';', b' ', b':'] {
        if delims.iter().any(|e| e.0 == d as usize) {
            return Some(d as char);
        }
    }
    let mut items: Vec<((u32, i64), usize)> = delims.iter().map(|e| (e.1, e.0)).collect();
    items.sort();
    Some(items.last().unwrap().1 as u8 as char)
}

fn guess_quote_delim(sample: &str) -> Option<char> {
    let s: Vec<char> = sample.chars().collect();
    let n = s.len();
    let isq = |c: char| c == '"' || c == '\'';
    let delim_ok = |c: char| !crate::unitab2::is_w(c) && c != '\n' && !isq(c);
    #[derive(Clone, Copy, PartialEq)]
    enum K {
        DelimQuoteDelim,
        QuoteDelim,
        DelimQuoteEnd,
        QuoteEnd,
    }
    let lead_delim = |kind: K| matches!(kind, K::DelimQuoteDelim | K::DelimQuoteEnd);
    for kind in [K::DelimQuoteDelim, K::QuoteDelim, K::DelimQuoteEnd, K::QuoteEnd] {
        let mut matches: Vec<(Option<char>, char)> = Vec::new();
        let mut i = 0usize;
        while i <= n {
            let mut found: Option<(Option<char>, char, usize)> = None;
            let (mut p, mut dl): (usize, Option<char>) = (i, None);
            let mut ok = false;
            if lead_delim(kind) {
                if i < n && delim_ok(s[i]) {
                    dl = Some(s[i]);
                    p = i + 1;
                    if p < n && s[p] == ' ' {
                        p += 1;
                    }
                    ok = true;
                }
            } else if i == 0 || (i > 0 && s[i - 1] == '\n') {
                ok = true;
            }
            let mut try_nl = false;
            if !lead_delim(kind) && !ok && i < n && s[i] == '\n' {
                try_nl = true;
                p = i + 1;
            }
            if !lead_delim(kind) && ok && !(p < n && isq(s[p])) && i < n && s[i] == '\n' {
                try_nl = true;
                p = i + 1;
            }
            if ok || try_nl {
                if p < n && isq(s[p]) {
                    let q = s[p];
                    let mut k = p + 1;
                    while k < n {
                        if s[k] == q {
                            match kind {
                                K::DelimQuoteDelim => {
                                    if k + 1 < n && Some(s[k + 1]) == dl {
                                        found = Some((dl, q, k + 2));
                                        break;
                                    }
                                }
                                K::QuoteDelim => {
                                    if k + 1 < n && delim_ok(s[k + 1]) {
                                        let d = s[k + 1];
                                        let mut e = k + 2;
                                        if e < n && s[e] == ' ' {
                                            e += 1;
                                        }
                                        found = Some((Some(d), q, e));
                                        break;
                                    }
                                }
                                K::DelimQuoteEnd | K::QuoteEnd => {
                                    let e = k + 1;
                                    if e == n || s[e] == '\n' {
                                        found = Some((dl, q, e));
                                        break;
                                    }
                                }
                            }
                        }
                        k += 1;
                    }
                }
            }
            match found {
                Some((d, q, e)) => {
                    matches.push((d, q));
                    i = if e > i { e } else { i + 1 };
                }
                None => i += 1,
            }
        }
        if !matches.is_empty() {
            let mut delims: Vec<(char, usize)> = Vec::new();
            for (d, _q) in &matches {
                if let Some(d) = d {
                    if DELIMS.contains(*d) {
                        match delims.iter_mut().find(|e| e.0 == *d) {
                            Some(e) => e.1 += 1,
                            None => delims.push((*d, 1)),
                        }
                    }
                }
            }
            if delims.is_empty() {
                return None;
            }
            let mut best = 0;
            for (i, e) in delims.iter().enumerate() {
                if e.1 > delims[best].1 {
                    best = i;
                }
            }
            return Some(delims[best].0);
        }
    }
    None
}

fn parse_rows(text: &str, d: char) -> R<Vec<Vec<String>>> {
    #[derive(PartialEq, Clone, Copy)]
    enum St {
        StartRecord,
        StartField,
        InField,
        InQuoted,
        QuoteInQuoted,
        EatCrnl,
    }
    const EOL: i64 = -2;
    let mut rows: Vec<Vec<String>> = Vec::new();
    let mut fields: Vec<String> = Vec::new();
    let mut field = String::new();
    let mut flen = 0usize;
    let mut st = St::StartRecord;
    let dl = d as i64;
    let mut rest = text;
    macro_rules! save {
        () => {{
            fields.push(std::mem::take(&mut field));
            flen = 0;
        }};
    }
    while !rest.is_empty() {
        let (line, nx) = match rest.find('\n') {
            Some(i) => (&rest[..i + 1], &rest[i + 1..]),
            None => (rest, ""),
        };
        rest = nx;
        let mut process = |c: i64, ch: char, st: &mut St, fields: &mut Vec<String>, field: &mut String, flen: &mut usize| -> R<()> {
            let (nl, cr) = (c == '\n' as i64, c == '\r' as i64);
            match *st {
                St::StartRecord | St::StartField => {
                    if *st == St::StartRecord {
                        if c == EOL {
                            return Ok(());
                        } else if nl || cr {
                            *st = St::EatCrnl;
                            return Ok(());
                        }
                        *st = St::StartField;
                    }
                    if nl || cr || c == EOL {
                        fields.push(std::mem::take(field));
                        *flen = 0;
                        *st = if c == EOL { St::StartRecord } else { St::EatCrnl };
                    } else if c == '"' as i64 {
                        *st = St::InQuoted;
                    } else if c == dl {
                        fields.push(std::mem::take(field));
                        *flen = 0;
                    } else {
                        if *flen >= 131072 {
                            bail!("csv: field limit");
                        }
                        field.push(ch);
                        *flen += 1;
                        *st = St::InField;
                    }
                }
                St::InField => {
                    if nl || cr || c == EOL {
                        fields.push(std::mem::take(field));
                        *flen = 0;
                        *st = if c == EOL { St::StartRecord } else { St::EatCrnl };
                    } else if c == dl {
                        fields.push(std::mem::take(field));
                        *flen = 0;
                        *st = St::StartField;
                    } else {
                        if *flen >= 131072 {
                            bail!("csv: field limit");
                        }
                        field.push(ch);
                        *flen += 1;
                    }
                }
                St::InQuoted => {
                    if c == EOL {
                    } else if c == '"' as i64 {
                        *st = St::QuoteInQuoted;
                    } else {
                        if *flen >= 131072 {
                            bail!("csv: field limit");
                        }
                        field.push(ch);
                        *flen += 1;
                    }
                }
                St::QuoteInQuoted => {
                    if c == '"' as i64 {
                        if *flen >= 131072 {
                            bail!("csv: field limit");
                        }
                        field.push('"');
                        *flen += 1;
                        *st = St::InQuoted;
                    } else if c == dl {
                        fields.push(std::mem::take(field));
                        *flen = 0;
                        *st = St::StartField;
                    } else if nl || cr || c == EOL {
                        fields.push(std::mem::take(field));
                        *flen = 0;
                        *st = if c == EOL { St::StartRecord } else { St::EatCrnl };
                    } else {
                        if *flen >= 131072 {
                            bail!("csv: field limit");
                        }
                        field.push(ch);
                        *flen += 1;
                        *st = St::InField;
                    }
                }
                St::EatCrnl => {
                    if nl || cr {
                    } else if c == EOL {
                        *st = St::StartRecord;
                    } else {
                        bail!("csv: new-line in unquoted field");
                    }
                }
            }
            Ok(())
        };
        for ch in line.chars() {
            process(ch as i64, ch, &mut st, &mut fields, &mut field, &mut flen)?;
        }
        process(EOL, '\0', &mut st, &mut fields, &mut field, &mut flen)?;
        if st == St::StartRecord {
            rows.push(std::mem::take(&mut fields));
        }
    }
    if flen != 0 || st == St::InQuoted {
        save!();
        rows.push(std::mem::take(&mut fields));
    }
    Ok(rows)
}

fn s(x: &str) -> V {
    V::Str(std::rc::Rc::from(x))
}

pub fn read_csv(hc: &mut Hc, path: &str) -> R<V> {
    if !hc.on("encfix")? {
        bail!("csv: encfix off");
    }
    let data = crate::e2e::detect::file_bytes(path)?;
    if data.contains(&0) {
        bail!("csv: NUL");
    }
    let body: &[u8] = if data.starts_with(b"\xef\xbb\xbf") { &data[3..] } else { &data[..] };
    let owned: String;
    let plain = if hc.on("enccompare")? && crate::e2e::marks::textenc_case(&data) { None } else { std::str::from_utf8(body).ok() };
    let text: &str = match plain {
        Some(t) => t,
        None => {
            if data.starts_with(b"\xef\xbb\xbf") || data.starts_with(b"\xff\xfe") || data.starts_with(b"\xfe\xff") {
                bail!("csv: bom");
            }
            owned = if hc.on("enccompare")? { crate::e2e::marks::py_decode(&data, None)? } else { decode_legacy(hc, &data)? };
            &owned
        }
    };
    let csvhead = hc.on("csvhead")?;
    let (said, text) = if csvhead { csvgrid::said_delimiter(text)? } else { (None, text) };
    let delim = match said {
        Some(d) => d,
        None => {
            let sample: &str = match text.char_indices().nth(20000) {
                Some((i, _)) => &text[..i],
                None => text,
            };
            let qd = if sample.contains('"') || sample.contains('\'') { guess_quote_delim(sample) } else { None };
            match qd.or_else(|| guess_delimiter(sample)) {
                Some(d) => d,
                None => {
                    if path.to_lowercase().ends_with(".tsv") {
                        '\t'
                    } else {
                        ','
                    }
                }
            }
        }
    };
    let dialects = hc.on("csvdialect")?;
    let sheet = hc.on("csvsheet")?;
    let delim = if sheet && said.is_none() { csvgrid::delimiter(text, delim, dialects) } else { delim };
    if sheet {
        let mut rows = csvgrid::records(text, delim, dialects);
        for r in rows.iter_mut() {
            for x in r.iter_mut() {
                if x.chars().next().map_or(false, is_space) || x.chars().next_back().map_or(false, is_space) {
                    *x = strip(x).to_string();
                }
            }
        }
        if let Some(got) = csvgrid::blocks(rows, csvhead)? {
            return Ok(result(got));
        }
    }
    let rows_all = if sheet && dialects { csvgrid::records(text, delim, true) } else { parse_rows(text, delim)? };
    let rows: Vec<Vec<String>> = rows_all.into_iter().filter(|r| r.iter().any(|x| !strip(x).is_empty())).collect();
    let mut grid: Vec<V> = Vec::with_capacity(rows.len());
    for (i, r) in rows.iter().enumerate() {
        let mut row = Vec::with_capacity(r.len());
        for (j, x) in r.iter().enumerate() {
            let t = strip(x);
            let kids = if !t.is_empty() { list(vec![dict(vec![("t", s("p")), ("text", s(t)), ("role", s("paragraph")), ("style", dict(vec![]))])]) } else { list(vec![]) };
            row.push(dict(vec![("r", V::Int(i as i64)), ("c", V::Int(j as i64)), ("rs", V::Int(1)), ("cs", V::Int(1)), ("header", V::Bool(i == 0)), ("kids", kids)]));
        }
        grid.push(list(row));
    }
    let w = rows.iter().map(|r| r.len()).max().unwrap_or(0);
    let mut blocks: Vec<V> = Vec::new();
    if !grid.is_empty() && hc.on("csvnoterows")? {
        let nf: Vec<usize> = rows.iter().map(|r| r.iter().filter(|x| !strip(x).is_empty()).count()).collect();
        let mut r0 = 0usize;
        let title_rows = hc.on("csvtitlerows")?;
        while r0 + 1 < rows.len() && nf[r0] == 1 && lead_ok(&nf, r0) && title_rows {
            let t = rows[r0].iter().find(|x| !strip(x).is_empty()).unwrap();
            blocks.push(dict(vec![
                ("t", s("p")),
                ("text", s(strip(t))),
                ("role", s("paragraph")),
                ("page", V::Int(1)),
                ("style", dict(vec![("bold", V::Bool(false))])),
                ("sheet_title", V::Bool(true)),
                ("row0", V::Int(r0 as i64)),
            ]));
            r0 += 1;
        }
        let mut used: Vec<i64> = (r0 as i64..rows.len() as i64).collect();
        let mut tail: Vec<V> = Vec::new();
        if used.len() >= 2 && w >= 2 {
            let mut cells: Cells = crate::xlsx::layout::pmap();
            for (i, r) in rows.iter().enumerate() {
                for (j, x) in r.iter().enumerate() {
                    let t = strip(x);
                    if !t.is_empty() {
                        cells.insert((i as i64, j as i64), (std::rc::Rc::from(t), b's'));
                    }
                }
            }
            let cols: Vec<i64> = (0..w as i64).collect();
            let fl: LFlags = super::lflags(hc)?;
            let (u, t) = note_tail(&fl, &cells, &used, &cols, 1, false, true)?;
            used = u;
            tail = t;
        }
        if !used.is_empty() {
            let sub = &grid[used[0] as usize..=*used.last().unwrap() as usize];
            for (k, g) in sub.iter().enumerate() {
                if let V::List(gl) = g {
                    for c in gl.borrow().iter() {
                        c.set("r", V::Int(k as i64));
                        c.set("header", V::Bool(k == 0));
                    }
                }
            }
            blocks.push(dict(vec![("t", s("table")), ("rows", list(sub.to_vec())), ("ncols", V::Int(w as i64)), ("kind", s("sheet")), ("page", V::Int(1))]));
        }
        blocks.extend(tail);
    } else if !grid.is_empty() {
        blocks = vec![dict(vec![("t", s("table")), ("rows", list(grid)), ("ncols", V::Int(w as i64)), ("kind", s("sheet")), ("page", V::Int(1))])];
    }
    Ok(result(blocks))
}

fn result(blocks: Vec<V>) -> V {
    dict(vec![
        ("blocks", list(blocks)),
        ("meta", dict(vec![("title", V::None), ("author", V::None), ("creation date", V::None), ("modification date", V::None)])),
        ("n_pages", V::Int(1)),
        ("page_wh", V::None),
        ("comments", list(vec![])),
        ("warnings", list(vec![])),
        ("cfg", dict(vec![("implicit_headings", V::Bool(false)), ("no_degen", V::Bool(true))])),
    ])
}

fn lead_ok(nf: &[usize], r0: usize) -> bool {
    let mut k = 0;
    for &n in &nf[r0 + 1..] {
        if n >= 2 {
            return true;
        }
        if n == 1 {
            k += 1;
            if k >= 4 {
                return false;
            }
        }
    }
    false
}
#[allow(dead_code)]
fn _u() {
    let _ = is_space;
}

fn decode_legacy(hc: &mut Hc, data: &[u8]) -> R<String> {
    let head = &data[..data.len().min(4096)];
    if head.windows(7).any(|w| w.eq_ignore_ascii_case(b"charset")) || head.windows(8).any(|w| w == b"encoding") {
        bail!("csv: charset declaration");
    }
    let ws = data.iter().take_while(|b| matches!(**b, b' ' | b'\t' | b'\n' | b'\r' | 0x0b | 0x0c)).count();
    if data[ws..].starts_with(b"<?xml") {
        bail!("csv: xml declaration");
    }
    if let Some(t) = encoding_rs::EUC_KR.decode_without_bom_handling_and_without_replacement(data) {
        if hangul_ok(&t) {
            return Ok(t.into_owned());
        }
    }
    if hc.on("enccp1252")? {
        let mut o = String::with_capacity(data.len());
        const C1: [char; 32] = [
            '\u{20ac}', '\0', '\u{201a}', '\u{192}', '\u{201e}', '\u{2026}', '\u{2020}', '\u{2021}', '\u{2c6}', '\u{2030}', '\u{160}', '\u{2039}', '\u{152}', '\0', '\u{17d}', '\0', '\0', '\u{2018}', '\u{2019}', '\u{201c}', '\u{201d}',
            '\u{2022}', '\u{2013}', '\u{2014}', '\u{2dc}', '\u{2122}', '\u{161}', '\u{203a}', '\u{153}', '\0', '\u{17e}', '\u{178}',
        ];
        let mut bad = false;
        for &b in data {
            if (0x80..0xa0).contains(&b) {
                let c = C1[(b - 0x80) as usize];
                if c == '\0' {
                    bad = true;
                    break;
                }
                o.push(c);
            } else {
                o.push(b as char);
            }
        }
        if !bad {
            return Ok(o);
        }
    }
    Ok(data.iter().map(|&b| b as char).collect())
}

fn hangul_ok(t: &str) -> bool {
    let is_h = |c: char| ('\u{ac00}'..='\u{d7a3}').contains(&c);
    let h = t.chars().filter(|c| is_h(*c)).count();
    let o = t.chars().filter(|c| *c > '\x7f' && crate::xtab::isalpha(*c) && !is_h(*c)).count();
    if h < o {
        return false;
    }
    if h == 0 {
        return true;
    }
    let mut h2 = 0usize;
    let mut run = 0usize;
    for c in t.chars() {
        if is_h(c) {
            run += 1;
        } else {
            if run >= 2 {
                h2 += run;
            }
            run = 0;
        }
    }
    if run >= 2 {
        h2 += run;
    }
    h2 as f64 >= 0.6 * h as f64
}

// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use super::csvpats as P;
use crate::bail;
use crate::e2e::md::rg;
use crate::structure::re::Mode;
use crate::util::{is_space, strip, Bail, R};
use crate::val::*;
use crate::xlsx::layout::{Cells, Merge};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

#[derive(Clone, Copy)]
pub struct Dialect {
    pub d: char,
    pub q: char,
    pub esc: Option<char>,
    pub skip: bool,
    pub noquote: bool,
}
impl Dialect {
    pub fn excel(d: char) -> Self {
        Dialect { d, q: '"', esc: None, skip: false, noquote: false }
    }
}
fn lines_of(text: &str) -> Vec<&str> {
    let b = text.as_bytes();
    let (mut out, mut a, mut i) = (vec![], 0, 0);
    while i < b.len() {
        if b[i] == b'\n' {
            out.push(&text[a..i + 1]);
            a = i + 1;
        } else if b[i] == b'\r' {
            let k = if i + 1 < b.len() && b[i + 1] == b'\n' { 2 } else { 1 };
            out.push(&text[a..i + k]);
            i += k - 1;
            a = i + 1;
        }
        i += 1;
    }
    if a < b.len() {
        out.push(&text[a..]);
    }
    out
}
pub type Rec = (Vec<String>, usize, usize);
pub fn read(lines: &[&str], p: Dialect) -> Vec<Rec> {
    #[derive(PartialEq)]
    enum S {
        Record,
        Field,
        Escaped,
        AfterEscaped,
        In,
        Quoted,
        EscQuoted,
        QuoteQuoted,
        Eat,
    }
    let mut out = vec![];
    let mut fields: Vec<String> = vec![];
    let mut field = String::new();
    let mut st = S::Record;
    let mut a = 0;
    macro_rules! save {
        () => {
            fields.push(std::mem::take(&mut field))
        };
    }
    for (n, line) in lines.iter().enumerate() {
        for c in line.chars().map(Some).chain(std::iter::once(None)) {
            let nl = matches!(c, Some('\n') | Some('\r'));
            let end = c.is_none();
            if st == S::Record {
                if end {
                    continue;
                }
                if nl {
                    st = S::Eat;
                    continue;
                }
                st = S::Field;
            }
            if st == S::AfterEscaped {
                if end {
                    continue;
                }
                st = S::In;
            }
            match st {
                S::Field => {
                    if nl || end {
                        save!();
                        st = if end { S::Record } else { S::Eat };
                    } else if !p.noquote && c == Some(p.q) {
                        st = S::Quoted;
                    } else if c == p.esc {
                        st = S::Escaped;
                    } else if c == Some(' ') && p.skip {
                    } else if c == Some(p.d) {
                        save!();
                    } else {
                        field.push(c.unwrap());
                        st = S::In;
                    }
                }
                S::Escaped => {
                    if nl {
                        field.push(c.unwrap());
                        st = S::AfterEscaped;
                    } else {
                        field.push(c.unwrap_or('\n'));
                        st = S::In;
                    }
                }
                S::In => {
                    if nl || end {
                        save!();
                        st = if end { S::Record } else { S::Eat };
                    } else if c == p.esc {
                        st = S::Escaped;
                    } else if c == Some(p.d) {
                        save!();
                        st = S::Field;
                    } else {
                        field.push(c.unwrap());
                    }
                }
                S::Quoted => {
                    if end {
                    } else if !p.noquote && c == Some(p.q) {
                        st = S::QuoteQuoted;
                    } else if c == p.esc {
                        st = S::EscQuoted;
                    } else {
                        field.push(c.unwrap());
                    }
                }
                S::EscQuoted => {
                    field.push(c.unwrap_or('\n'));
                    st = S::Quoted;
                }
                S::QuoteQuoted => {
                    if !p.noquote && c == Some(p.q) {
                        field.push(p.q);
                        st = S::Quoted;
                    } else if c == Some(p.d) {
                        save!();
                        st = S::Field;
                    } else if nl || end {
                        save!();
                        st = if end { S::Record } else { S::Eat };
                    } else {
                        field.push(c.unwrap());
                        st = S::In;
                    }
                }
                S::Eat => {
                    if end {
                        st = S::Record;
                    }
                }
                _ => {}
            }
        }
        if st == S::Record {
            out.push((std::mem::take(&mut fields), a, n + 1));
            a = n + 1;
        }
    }
    if st != S::Record && (!field.is_empty() || st == S::Quoted) {
        save!();
        out.push((fields, a, lines.len()));
    }
    out
}
fn nonblank(r: &[String]) -> bool {
    r.iter().any(|x| !strip(x).is_empty())
}
fn usual<'a>(rows: impl Iterator<Item = &'a Vec<String>>) -> (usize, usize) {
    let mut n: BTreeMap<usize, usize> = Default::default();
    for r in rows {
        if nonblank(r) {
            *n.entry(r.len()).or_insert(0) += 1;
        }
    }
    n.into_iter().filter(|x| x.0 > 1).map(|(w, k)| (k, w)).max().unwrap_or((0, 0))
}
fn quoted_end(b: &[u8], mut i: usize, d: u8) -> Option<usize> {
    while i < b.len() {
        if b[i] != b'"' {
            i += 1;
        } else if i + 1 < b.len() && b[i + 1] == b'"' {
            i += 2;
        } else {
            let mut j = i + 1;
            loop {
                if j < b.len() && (b[j] == b' ' || b[j] == b'\t') {
                    j += 1;
                } else {
                    break;
                }
            }
            loop {
                if j == b.len() || b[j] == d || b[j] == b'\r' || b[j] == b'\n' {
                    return Some(j);
                }
                if j == i + 1 {
                    return None;
                }
                j -= 1;
            }
        }
    }
    None
}
fn spaced_quotes(text: &str, d: u8) -> bool {
    let b = text.as_bytes();
    let open = |i: usize| -> Option<usize> {
        if b[i] != d {
            return None;
        }
        let mut j = i + 1;
        while j < b.len() && b[j] == b' ' {
            j += 1;
        }
        if j > i + 1 && j < b.len() && b[j] == b'"' {
            Some(j + 1)
        } else {
            None
        }
    };
    let (mut plain, mut i) = (0usize, 0usize);
    while i < b.len() {
        match open(i) {
            Some(j) => {
                plain += 1;
                i = j;
            }
            None => i += 1,
        }
    }
    if plain == 0 {
        return false;
    }
    let (mut whole, mut i) = (0usize, 0usize);
    while i < b.len() {
        match open(i).and_then(|j| quoted_end(b, j, d)) {
            Some(e) => {
                whole += 1;
                i = e.max(i + 1);
            }
            None => i += 1,
        }
    }
    plain == whole
}
fn escaped_quotes(text: &str, d: char) -> bool {
    text.match_indices("\\\"").any(|(i, _)| {
        let mut rest = text[i + 2..].chars();
        loop {
            match rest.next() {
                None => return false,
                Some(c) if c == d || c == '\r' || c == '\n' => return false,
                Some(c) if is_space(c) => {}
                Some(_) => return true,
            }
        }
    })
}
fn single_quotes(text: &str, d: char, pair: bool) -> bool {
    let c: Vec<char> = text.chars().collect();
    let n = c.len();
    let next = |from: usize| -> Option<usize> { (from..n).take_while(|&k| c[k] != '\n').find(|&k| c[k] == '\'') };
    let ahead = |k: usize| k == n || c[k] == d || c[k] == '\n' || c[k] == '\r' && (k + 1 == n || c[k + 1] == '\n');
    for q in 0..n {
        if c[q] != '\'' || !(q == 0 || c[q - 1] == '\n' || c[q - 1] == d) {
            continue;
        }
        let a = match next(q + 1) {
            Some(a) => a,
            None => continue,
        };
        if pair {
            if a + 1 < n && c[a + 1] == '\'' {
                if let Some(b) = next(a + 2) {
                    if ahead(b + 1) {
                        return true;
                    }
                }
            }
        } else if c[q + 1..a].contains(&d) && ahead(a + 1) {
            return true;
        }
    }
    false
}
pub fn records(text: &str, delim: char, dialects: bool) -> Vec<Vec<String>> {
    let lines = lines_of(text);
    let mut got = read(&lines, Dialect::excel(delim));
    if !dialects {
        return got.into_iter().map(|x| x.0).collect();
    }
    let mut use_: Option<Dialect> = None;
    let base = Dialect::excel(delim);
    for way in 0..4 {
        let (kw, more, seen) = match way {
            0 => (Dialect { skip: true, ..base }, 0, delim.is_ascii() && spaced_quotes(text, delim as u8)),
            1 => (Dialect { esc: Some('\\'), ..base }, 0, escaped_quotes(text, delim)),
            2 => (Dialect { q: '\'', ..base }, 0, !text.contains('"') && text.contains("''") && single_quotes(text, delim, true)),
            _ => (Dialect { q: '\'', ..base }, 1, !text.contains('"') && text.contains('\'') && single_quotes(text, delim, false)),
        };
        if seen {
            let other = read(&lines, kw);
            if usual(other.iter().map(|x| &x.0)).0 >= usual(got.iter().map(|x| &x.0)).0 + more {
                got = other;
                use_ = Some(kw);
            }
        }
    }
    let full: Vec<&Vec<String>> = got.iter().map(|x| &x.0).filter(|r| r.iter().any(|x| !x.is_empty())).collect();
    if full.len() > 1 && full.iter().all(|r| r.len() == 1) {
        let nfull = full.len();
        let inner = got.iter().map(|x| x.0.first().map_or("", |s| s.as_str())).collect::<Vec<_>>().join("\n");
        let rows: Vec<Vec<String>> = read(&lines_of(&inner), Dialect::excel(delimiter(&inner, delim, dialects))).into_iter().map(|x| x.0).collect();
        let (k, w) = usual(rows.iter());
        return if w > 2 && k == nfull { rows } else { got.into_iter().map(|x| x.0).collect() };
    }
    let q = use_.map_or('"', |u| u.q);
    let count = |x: &str| x.matches(q).count();
    let alone = |x: &str| -> Vec<String> {
        let p = if count(x) % 2 == 1 { Dialect { noquote: true, ..base } } else { use_.unwrap_or(base) };
        read(&[x], p).into_iter().next().map_or_else(Vec::new, |r| r.0)
    };
    let mut width = usual(got.iter().filter(|x| x.2 - x.1 == 1).map(|x| &x.0)).1;
    if width == 0 {
        let all: Vec<Vec<String>> = lines.iter().map(|x| alone(x)).collect();
        width = usual(all.iter()).1;
    }
    let mut out = vec![];
    for (r, a, b) in got {
        if r.len() != width && (b - a > 1 || count(lines[a]) % 2 == 1) || b - a > 1 && lines[a..b].iter().map(|x| count(x)).sum::<usize>() % 2 == 1 {
            let each: Vec<Vec<String>> = lines[a..b].iter().map(|x| alone(x)).collect();
            let some = each.iter().filter(|x| x.iter().any(|s| !s.is_empty())).count();
            let right = each.iter().filter(|x| x.iter().any(|s| !s.is_empty()) && x.len() == width).count();
            if some > 0 && right as f64 >= 0.8 * some as f64 {
                out.extend(each);
                continue;
            }
        }
        out.push(r);
    }
    out
}
fn splitlines(s: &str) -> impl Iterator<Item = &str> {
    s.split(|c| matches!(c, '\n' | '\r' | '\x0b' | '\x0c' | '\x1c' | '\x1d' | '\x1e' | '\u{85}' | '\u{2028}' | '\u{2029}'))
}
pub fn delimiter(text: &str, first: char, dialects: bool) -> char {
    let mut head = match text.char_indices().nth(200000) {
        Some((i, _)) => &text[..i],
        None => text,
    };
    if text.len() > head.len() {
        head = &head[..head.rfind('\n').map_or(0, |i| i + 1)];
    }
    let lines = lines_of(head);
    let mut score: Vec<(char, f64)> = vec![];
    for d in std::iter::once(first).chain(",\t;|".chars()) {
        if score.iter().any(|x| x.0 == d) {
            continue;
        }
        let mut n: Vec<(usize, usize)> = vec![];
        let mut at: HashMap<usize, usize> = HashMap::new();
        for (r, _, _) in read(&lines, Dialect::excel(d)) {
            if nonblank(&r) {
                let k = *at.entry(r.len()).or_insert_with(|| {
                    n.push((r.len(), 0));
                    n.len() - 1
                });
                n[k].1 += 1;
            }
        }
        if d == first && n.len() == 1 && n[0].0 > 1 {
            return first;
        }
        let mut top: Vec<(usize, usize)> = n.into_iter().filter(|x| x.0 > 1).collect();
        top.sort_by_key(|x| std::cmp::Reverse(x.1));
        score.push((d, top.iter().take(2).map(|&(w, k)| k as f64 * (w as f64).log2()).sum()));
    }
    if dialects {
        for d in ['^', '~', '\x01', '\x1f'] {
            if !head.contains(d) {
                continue;
            }
            let n: BTreeSet<usize> = splitlines(head).filter(|x| !strip(x).is_empty()).map(|x| x.matches(d).count()).collect();
            if n.len() == 1 && *n.iter().next().unwrap() > 1 {
                return d;
            }
        }
    }
    let mut best: Option<(char, f64)> = None;
    for &(d, s) in &score {
        if best.map_or(true, |b| s > b.1) {
            best = Some((d, s));
        }
    }
    match best {
        Some((d, _)) if score.iter().any(|x| x.1 != 0.0) => d,
        _ => first,
    }
}

fn matched(p: (&str, u32), t: &str, mode: Mode) -> R<bool> {
    let re = rg::get(p.0, p.1)?;
    let c: Vec<char> = t.chars().collect();
    Ok(rg::exec(&re, &c, 0, mode, false)?.is_some())
}
fn sub_all(p: (&str, u32), t: &str, with: &str, count: usize) -> R<String> {
    let re = rg::get(p.0, p.1)?;
    let c: Vec<char> = t.chars().collect();
    let (mut out, mut i, mut n) = (String::new(), 0, 0);
    while i <= c.len() {
        let m = match rg::exec(&re, &c, i, Mode::Search, false)? {
            Some(m) => m,
            None => break,
        };
        let (a, b) = (m[0] as usize, m[1] as usize);
        if b == a {
            bail!("csv: empty match");
        }
        out.extend(&c[i..a]);
        out.push_str(with);
        i = b;
        n += 1;
        if count > 0 && n >= count {
            break;
        }
    }
    out.extend(&c[i.min(c.len())..]);
    Ok(out)
}
pub fn said_delimiter(text: &str) -> R<(Option<char>, &str)> {
    let head: Vec<char> = text.chars().take(200).collect();
    if !head.iter().collect::<String>().to_lowercase().contains("sep=") {
        return Ok((None, text));
    }
    let re = rg::get(P::SEP.0, P::SEP.1)?;
    let c: Vec<char> = text.chars().collect();
    Ok(match rg::exec(&re, &c, 0, Mode::Match, false)? {
        Some(m) => {
            let skip: usize = c[..m[1] as usize].iter().map(|x| x.len_utf8()).sum();
            (Some(c[m[2] as usize]), &text[skip..])
        }
        None => (None, text),
    })
}

const MOST: usize = 400000;

fn plain(rows: &[Vec<String>]) -> bool {
    let f: Vec<Vec<usize>> = rows.iter().map(|r| r.iter().enumerate().filter(|x| !x.1.is_empty()).map(|x| x.0).collect()).collect();
    if f.iter().any(|x| x.is_empty()) || f[0].len() < 2 && f.iter().any(|x| x.len() > 1) {
        return false;
    }
    let used: BTreeSet<usize> = f.iter().flatten().copied().collect();
    used.len() == used.iter().next_back().unwrap() - used.iter().next().unwrap() + 1
}
fn kind_of(x: &str) -> R<u8> {
    Ok(if x.chars().any(|c| c.is_ascii_digit() || crate::unitab::is_digit_char(c)) && matched(P::NUM, x, Mode::Match)? {
        b'n'
    } else if x.chars().any(|c| c.is_ascii_digit() || crate::unitab::is_nd(c)) && matched(P::DATE, x, Mode::Full)? {
        b'd'
    } else {
        b's'
    })
}
fn items(v: &V) -> Vec<V> {
    match v {
        V::List(l) => l.borrow().clone(),
        V::Tuple(t) => t.iter().cloned().collect(),
        _ => vec![],
    }
}
fn cell_texts(b: &V) -> Vec<Vec<String>> {
    items(&b.get("rows").unwrap_or(V::None))
        .iter()
        .map(|r| {
            items(r)
                .iter()
                .map(|c| items(&c.get("kids").unwrap_or(V::None)).iter().filter(|k| &*k.text("t") == "p").map(|k| k.text("text").to_string()).collect::<Vec<_>>().join(" "))
                .collect()
        })
        .collect()
}
fn head_cell(b: &V) -> bool {
    items(&b.get("rows").unwrap_or(V::None)).first().map_or(false, |r| items(r).first().map_or(false, |c| c.get("header").map_or(false, |h| h.truthy())))
}
fn header_of(rows: &[Vec<String>]) -> R<bool> {
    if rows.is_empty() {
        bail!("csv: empty table");
    }
    let mut first: Vec<crate::xlsx::layout::Cell> = vec![];
    for x in &rows[0] {
        if !x.is_empty() {
            first.push((std::rc::Rc::from(x.as_str()), kind_of(x)?));
        }
    }
    let refs: Vec<&crate::xlsx::layout::Cell> = first.iter().collect();
    if first.len() < 2 || crate::xlsx::join::value_row(&refs) {
        return Ok(false);
    }
    if rows.iter().map(|r| r.iter().filter(|x| !x.is_empty()).count()).max().unwrap() <= 2 {
        if rows.len() < 2 {
            bail!("csv: header of one row");
        }
        let mut other = false;
        for x in &rows[1] {
            if !x.is_empty() {
                other |= kind_of(x)? != b's';
            }
        }
        return Ok(other && first.iter().all(|(x, k)| *k == b's' && crate::xlsx::join::is_word(x)));
    }
    Ok(true)
}
fn squeeze_key(v: &[String]) -> Vec<char> {
    let mut c: Vec<char> = v.iter().flat_map(|x| x.chars()).filter(|&c| c != ' ').collect();
    c.sort_unstable();
    c
}
pub fn blocks(mut rows: Vec<Vec<String>>, csvhead: bool) -> R<Option<Vec<V>>> {
    while rows.last().map_or(false, |r| r.iter().all(|x| x.is_empty())) {
        rows.pop();
    }
    let lead = rows.iter().position(|r| r.iter().any(|x| !x.is_empty())).unwrap_or(0);
    rows.drain(..lead);
    if rows.is_empty() || plain(&rows) || rows.iter().map(|r| r.len()).sum::<usize>() > MOST || rows.iter().filter(|r| r.first().map_or(false, |x| x.starts_with('@'))).count() >= 3 {
        return Ok(None);
    }
    let mut cells: Cells = crate::xlsx::layout::pmap();
    for (i, r) in rows.iter().enumerate() {
        for (j, x) in r.iter().enumerate() {
            if !x.is_empty() {
                cells.insert((i as i64, j as i64), (std::rc::Rc::from(x.as_str()), kind_of(x)?));
            }
        }
    }
    let empty = crate::xlsx::layout::pset();
    let cx = crate::xlsx::regions::Ctx { from_xls: false, grid: false, bordered: &empty, csv: true };
    let merges: Vec<Merge> = vec![];
    let bold = Default::default();
    let links = Vec::new();
    let out = crate::xlsx::regions::regions(&cx, &cells, &merges, &bold, &links, 1, &HashSet::new(), &HashSet::new(), &BTreeSet::new(), &empty)?;
    let tables: Vec<V> = out.iter().filter(|b| &*b.text("t") == "table").cloned().collect();
    let texts: Vec<Vec<Vec<String>>> = tables.iter().map(cell_texts).collect();
    let mut got: Vec<String> = out.iter().filter(|b| &*b.text("t") == "p").map(|b| b.text("text").to_string()).collect();
    got.extend(texts.iter().flatten().flatten().filter(|x| !x.is_empty()).cloned());
    let mut want: Vec<String> = cells.values().map(|c| c.0.to_string()).collect();
    got.sort();
    want.sort();
    if tables.is_empty() || got != want && squeeze_key(&got) != squeeze_key(&want) {
        return Ok(None);
    }
    for (b, t) in tables.iter().zip(&texts) {
        let h = header_of(t)?;
        for (i, r) in items(&b.get("rows").unwrap_or(V::None)).iter().enumerate() {
            for c in items(r) {
                c.set("header", V::Bool(h && i == 0));
            }
        }
    }
    let has_lines = out.iter().any(|b| &*b.text("t") == "p" && !b.get("sheet_note").map_or(false, |v| v.truthy()));
    if tables.len() == 1 && !has_lines {
        return Ok(None);
    }
    let row0 = |b: &V| matches!(b.get("row0"), Some(V::Int(r)) if r > 0);
    if rows[0].iter().filter(|x| !x.is_empty()).count() >= 2 && !tables.iter().any(|b| row0(b) && head_cell(b)) || tables.len() > 1 && !has_lines && !tables[1..].iter().all(head_cell) {
        return Ok(None);
    }
    if csvhead {
        headings(&out)?;
    }
    Ok(Some(out))
}

fn words_of(t: &str) -> R<Vec<String>> {
    let re = rg::get(r"[^\W\d_]+", 0)?;
    let c: Vec<char> = t.chars().collect();
    Ok(rg::finditer(&re, &c)?.into_iter().map(|m| c[m[0] as usize..m[1] as usize].iter().collect()).collect())
}
fn nwords_of(t: &str) -> R<f64> {
    Ok(words_of(t)?
        .iter()
        .map(|w| {
            let n = w.chars().count();
            if w.chars().any(|c| matches!(c, '\u{3040}'..='\u{30ff}' | '\u{4e00}'..='\u{9fff}')) {
                n as f64 / 2.0
            } else if n > 1 {
                1.0
            } else {
                0.0
            }
        })
        .sum())
}
fn collapse(t: &str) -> String {
    t.split(is_space).filter(|x| !x.is_empty()).collect::<Vec<_>>().join(" ")
}
fn title(b: &V) -> R<bool> {
    let t = sub_all(P::MARK, strip(&b.text("text")), "", 1)?;
    if matched(P::NUMBERED, &t, Mode::Match)? && crate::xlsx::join::title_like(&t) {
        return Ok(true);
    }
    if !crate::xlsx::join::title_like(&t)
        || crate::xlsx::join::is_fact(&t)
        || matched(P::FIELD, &t, Mode::Match)?
        || matched(P::WHEN, &t, Mode::Search)?
        || matched((r"[\w-]+(?:[._/\\][\w-]+)+", 0), &t, Mode::Full)?
    {
        return Ok(false);
    }
    let rest = sub_all(P::COUNT, &sub_all(P::DAY, &t, " ", 0)?, " ", 0)?;
    let exact = rest != t;
    let rest = collapse(&sub_all(P::OTHER, &rest, " ", 0)?);
    if rest.is_empty() || crate::xlsx::join::between(&rest) {
        return Ok(false);
    }
    if exact {
        return Ok(nwords_of(&rest)? >= 3.0);
    }
    let words = words_of(&rest)?;
    if words.is_empty() {
        bail!("csv: title without a word");
    }
    let size = words.iter().map(|w| w.chars().count() * if w.chars().next().map_or(false, |c| c > '\u{2e80}') { 2 } else { 1 }).max().unwrap_or(0);
    if rest != collapse(&t) {
        return Ok(nwords_of(&rest)? >= 2.0 || size >= 8);
    }
    Ok(nwords_of(&rest)? >= 2.0 || size >= 4 && !t.chars().next().map_or(false, |c| crate::pyuni::islower(c)))
}
fn first_text(out: &[V]) -> R<Option<String>> {
    for b in out {
        if &*b.text("t") == "table" {
            return Ok(None);
        }
        let on = |k: &str| b.get(k).map_or(false, |v| v.truthy());
        let t = if &*b.text("t") == "p" && !on("sheet_card") { collapse(&b.text("text")) } else { String::new() };
        if !t.is_empty()
            && !(matched(P::PAREN, &t, Mode::Match)? && t.chars().count() <= 40
                || matched(P::FORMNO, &t, Mode::Match)?
                || matched(P::STATUS, &t, Mode::Search)?
                || on("textbox") && t.split(is_space).filter(|x| !x.is_empty()).count() <= 3 && t.chars().filter(|&c| c > '\u{2e80}').count() < 8)
        {
            return Ok(Some(t));
        }
    }
    Ok(None)
}
fn names_workbook(t: &str) -> R<bool> {
    let n = t.chars().count();
    if !(4..=200).contains(&n) || !crate::xlsx::join::title_like(t) || matched(P::MNUMBERED, t, Mode::Match)? || matched(P::DATED, t, Mode::Match)? || matched(P::ASIDE, t, Mode::Search)? {
        return Ok(false);
    }
    let w = words_of(&t.to_lowercase())?;
    let cjk = t.chars().filter(|&c| c > '\u{2e80}').count();
    if cjk < 5 && (w.len() < 2 || t.chars().next().map_or(false, |c| crate::pyuni::islower(c))) || w.iter().all(|x| P::GENERIC.contains(&x.as_str())) {
        return Ok(false);
    }
    let (a, b) = t.split_once(':').unwrap_or((t, ""));
    let nw = |x: &str| x.split(is_space).filter(|y| !y.is_empty()).count();
    let cased = crate::xlsx::join::is_upper_str(t);
    let b = strip(b);
    Ok(!(!b.is_empty() && nw(a) <= 2 && (nw(b) <= 2 || b.chars().next().map_or(false, |c| c.is_ascii_digit() || crate::unitab::is_digit_char(c))) && !cased))
}
fn cap_key(b: &V, k: &str) -> Option<i64> {
    match b.get(k) {
        Some(V::Int(i)) => Some(i),
        _ => None,
    }
}
fn headings(out: &[V]) -> R<()> {
    let tables: Vec<&V> = out.iter().filter(|b| &*b.text("t") == "table").collect();
    let first = out.iter().position(|b| &*b.text("t") == "table").unwrap_or(0);
    let mut of: Vec<Vec<usize>> = vec![];
    for t in &tables {
        let id = t.get("cap_id");
        let mut v = vec![];
        for (i, b) in out.iter().enumerate() {
            if let Some(c) = cap_key(b, "cap_of") {
                if matches!(id, Some(V::Int(x)) if x == c) && title(b)? {
                    v.push(i);
                }
            }
        }
        of.push(v);
    }
    let mut name: Option<usize> = None;
    if let Some(n) = first_text(out)? {
        if names_workbook(&sub_all(P::MARK, &n, "", 1)?)? {
            for (i, b) in out[..first].iter().enumerate() {
                if collapse(&b.text("text")) == n && !b.get("sheet_note").map_or(false, |v| v.truthy()) && title(b)? {
                    name = Some(i);
                    break;
                }
            }
        }
    }
    let mut level: HashMap<usize, i64> = HashMap::new();
    if let Some(i) = name {
        if !of[0].contains(&i) {
            level.insert(i, 1);
        }
    }
    let top = 1 + level.len() as i64;
    for v in &of {
        for (k, &i) in v.iter().enumerate() {
            level.insert(i, top + (k > 0) as i64);
        }
    }
    for (i, b) in out.iter().enumerate() {
        if &*b.text("t") == "p" {
            if let Some(&l) = level.get(&i) {
                let t = sub_all(P::MARK, strip(&b.text("text")), "", 1)?;
                b.set("text", V::Str(std::rc::Rc::from(t.as_str())));
                b.set("outline", V::Int(l));
                b.set("style", dict(vec![("bold", V::Bool(true))]));
                b.set("csv_head", V::Bool(true));
            } else if matched((r"\s*#{1,6}\s", 0), &b.text("text"), Mode::Match)? {
                b.set("sharp", V::Bool(true));
            }
        }
        if !level.is_empty() {
            b.pop("cap_of");
            b.pop("cap_id");
        }
    }
    let _: Option<Bail> = None;
    Ok(())
}

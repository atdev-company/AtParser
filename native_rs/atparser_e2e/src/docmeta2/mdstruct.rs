// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use crate::bail;
use crate::emit::prx::{cs, d, is_alpha};
use crate::unitab2::is_w;
use crate::util::{is_space, Bail};
use crate::val::{dict, list, s as vs, V};
use std::collections::{BTreeMap, HashSet};

type R<T> = Result<T, Bail>;

fn ws_run(c: &[char], mut i: usize) -> usize {
    while i < c.len() && is_space(c[i]) {
        i += 1;
    }
    i
}
fn strip_comments(md: &str) -> String {
    if !md.contains("<!--") {
        return md.to_string();
    }
    let mut out = String::with_capacity(md.len());
    let mut rest = md;
    loop {
        match rest.find("<!--") {
            None => {
                out.push_str(rest);
                break;
            }
            Some(i) => {
                match rest[i + 4..].find("-->") {
                    None => {
                        out.push_str(rest);
                        break;
                    }
                    Some(j) => {
                        out.push_str(&rest[..i]);
                        rest = &rest[i + 4 + j + 3..];
                    }
                }
            }
        }
    }
    out
}
fn heading(line: &str) -> Option<(usize, String)> {
    let c = cs(line);
    let mut m = 0;
    while m < c.len() && c[m] == '#' {
        m += 1;
    }
    if !(1..=6).contains(&m) || m >= c.len() || !is_space(c[m]) {
        return None;
    }
    let s = ws_run(&c, m);
    let mut e = c.len();
    while e > s && is_space(c[e - 1]) {
        e -= 1;
    }
    while e > s && c[e - 1] == '#' {
        e -= 1;
    }
    while e > s && is_space(c[e - 1]) {
        e -= 1;
    }
    let g: String = c[s..e].iter().collect();
    Some((m, crate::util::strip(&g).to_string()))
}
fn list_item(line: &str) -> bool {
    let c = cs(line);
    let n = c.len();
    let p = ws_run(&c, 0);
    if p >= n {
        return false;
    }
    let after = |q: usize| -> bool {
        let w = ws_run(&c, q);
        w > q && w < n
    };
    let x = c[p];
    if matches!(x, '-' | '*' | '+' | '\u{2022}') && after(p + 1) {
        return true;
    }
    if d(x) {
        let mut e = p;
        while e < n && d(c[e]) {
            e += 1;
        }
        if e - p <= 4 && e < n && (c[e] == '.' || c[e] == ')') && after(e + 1) {
            return true;
        }
    }
    if x.is_ascii_alphabetic() && p + 1 < n && (c[p + 1] == '.' || c[p + 1] == ')') && after(p + 2) {
        return true;
    }
    if x == '(' {
        let mut e = p + 1;
        while e < n && d(c[e]) {
            e += 1;
        }
        if (1..=3).contains(&(e - (p + 1))) && e < n && c[e] == ')' && after(e + 1) {
            return true;
        }
    }
    false
}
fn sep_cell(c: &[char], q: usize) -> Option<usize> {
    let n = c.len();
    let mut i = q;
    if i < n && c[i] == ':' {
        i += 1;
    }
    let s = i;
    while i < n && c[i] == '-' {
        i += 1;
    }
    if i - s < 3 {
        return None;
    }
    if i < n && c[i] == ':' {
        i += 1;
    }
    Some(ws_run(c, i))
}
fn md_sep(line: &str) -> bool {
    let c = cs(line);
    let n = c.len();
    let mut p = ws_run(&c, 0);
    if p < n && c[p] == '|' {
        p += 1;
    }
    p = ws_run(&c, p);
    let mut q = match sep_cell(&c, p) {
        Some(q) => q,
        None => return false,
    };
    let mut groups = 0;
    while q < n && c[q] == '|' {
        let w = ws_run(&c, q + 1);
        match sep_cell(&c, w) {
            Some(e) => {
                q = e;
                groups += 1;
            }
            None => break,
        }
    }
    if groups == 0 {
        return false;
    }
    if q < n && c[q] == '|' {
        q += 1;
    }
    ws_run(&c, q) >= n
}
fn count_tag(low: &[char], tag: &str) -> usize {
    let t: Vec<char> = tag.chars().collect();
    let mut n = 0;
    let mut i = 0;
    while i + t.len() <= low.len() {
        if low[i] == '<' && (1..t.len()).all(|k| low[i + k].to_ascii_lowercase() == t[k]) && (i + t.len() >= low.len() || !is_w(low[i + t.len()])) {
            n += 1;
            i += t.len();
        } else {
            i += 1;
        }
    }
    n
}
fn count_md_img(c: &[char]) -> usize {
    let mut n = 0;
    let mut i = 0;
    while i + 1 < c.len() {
        if c[i] == '!' && c[i + 1] == '[' {
            let mut j = i + 2;
            while j < c.len() && c[j] != ']' {
                j += 1;
            }
            if j + 1 < c.len() && c[j] == ']' && c[j + 1] == '(' {
                n += 1;
                i = j + 2;
                continue;
            }
        }
        i += 1;
    }
    n
}
fn strip_tags(s: &str) -> String {
    let c = cs(s);
    let mut out = String::with_capacity(s.len());
    let mut i = 0;
    while i < c.len() {
        if c[i] == '<' {
            let mut j = i + 1;
            while j < c.len() && c[j] != '>' {
                j += 1;
            }
            if j < c.len() && j > i + 1 {
                i = j + 1;
                continue;
            }
        }
        out.push(c[i]);
        i += 1;
    }
    out
}
fn inert(c: char) -> bool {
    let cp = c as u32;
    super::inert::INERT
        .binary_search_by(|&(lo, hi)| if cp < lo { std::cmp::Ordering::Greater } else if cp > hi { std::cmp::Ordering::Less } else { std::cmp::Ordering::Equal })
        .is_ok()
}
fn toc_safe(c: char) -> bool {
    if c.is_ascii() {
        return true;
    }
    let u = c as u32;
    is_space(c)
        || inert(c)
        || (0xAC00..=0xD7A3).contains(&u)
        || (0x3131..=0x318E).contains(&u)
        || (0x4E00..=0x9FFF).contains(&u)
        || (0x3400..=0x4DBF).contains(&u)
        || (0x3041..=0x30FF).contains(&u) && u != 0x3099 && u != 0x309A
        || (0xC0..=0xFF).contains(&u)
        || (0x2010..=0x2027).contains(&u)
        || u == 0xB7
        || (0x3001..=0x3003).contains(&u)
}
fn lower_safe(c: char) -> char {
    let u = c as u32;
    if c.is_ascii() {
        c.to_ascii_lowercase()
    } else if (0xC0..=0xDE).contains(&u) && u != 0xD7 {
        char::from_u32(u + 0x20).unwrap()
    } else {
        c
    }
}
fn toc_word(t0: &str, toc: &HashSet<String>) -> R<bool> {
    let low: Vec<char> = if t0.chars().all(toc_safe) {
        crate::util::strip(t0).chars().map(lower_safe).collect()
    } else {
        crate::util::strip(&crate::e2e::epub::tree::nfc(t0)?).to_lowercase().chars().collect()
    };
    let mut e = low.len();
    while e > 0 && (is_space(low[e - 1]) || matches!(low[e - 1], ':' | '.' | '-' | '\u{2013}' | '\u{2014}' | '\u{b7}')) {
        e -= 1;
    }
    let t: String = low[..e].iter().collect();
    let compact: String = t.chars().filter(|&x| !is_space(x) && x != ' ').collect();
    Ok(!t.is_empty() && toc.contains(&compact))
}
pub fn script(md: &str) -> R<Option<&'static str>> {
    let c = cs(md);
    let n = c.len();
    let mut cnt = [0usize; 6];
    let mut i = 0;
    let mut classify = |ch: char| {
        let o = ch as u32;
        if (0xAC00..=0xD7A3).contains(&o) || (0x1100..=0x11FF).contains(&o) || (0x3130..=0x318F).contains(&o) {
            cnt[0] += 1;
        } else if (0x3040..=0x30FF).contains(&o) {
            cnt[1] += 1;
        } else if (0x4E00..=0x9FFF).contains(&o) || (0x3400..=0x4DBF).contains(&o) {
            cnt[2] += 1;
        } else if is_alpha(ch) && o < 0x250 {
            cnt[3] += 1;
        } else if (0x400..=0x4FF).contains(&o) {
            cnt[4] += 1;
        } else if is_alpha(ch) {
            cnt[5] += 1;
        }
    };
    while i < n {
        if c[i] == '<' {
            let mut j = i + 1;
            while j < n && c[j] != '>' {
                j += 1;
            }
            if j < n && j > i + 1 {
                i = j + 1;
                continue;
            }
        }
        if c[i] == ']' && i + 1 < n && c[i + 1] == '(' {
            let mut j = i + 2;
            while j < n && c[j] != ')' {
                j += 1;
            }
            if j < n {
                i = j + 1;
                continue;
            }
        }
        classify(c[i]);
        i += 1;
    }
    let tot: usize = cnt.iter().sum();
    if tot == 0 {
        return Ok(None);
    }
    let t = tot as f64;
    if cnt[0] as f64 >= 0.15 * t {
        return Ok(Some("ko"));
    }
    if cnt[1] as f64 >= 0.05 * t {
        return Ok(Some("ja"));
    }
    if cnt[2] as f64 >= 0.3 * t {
        return Ok(Some("zh"));
    }
    let mut best = 0;
    for k in 1..6 {
        if cnt[k] > cnt[best] {
            best = k;
        }
    }
    Ok(Some(["ko", "ja", "zh", "latin", "cyrillic", "other"][best]))
}
pub fn md_structure(md0: &str, n_pages: Option<i64>, toc: &HashSet<String>, std: bool) -> R<V> {
    if md0.contains('\u{130}') {
        bail!("lower-i-dot");
    }
    let md = strip_comments(md0);
    let lines: Vec<&str> = md.split('\n').collect();
    let mut heads: Vec<(usize, String)> = vec![];
    let mut levels: BTreeMap<usize, i64> = BTreeMap::new();
    let (mut n_lists, mut n_items, mut n_formula) = (0i64, 0i64, 0i64);
    let (mut in_list, mut in_code, mut in_formula) = (false, false, false);
    let mut tocf = false;
    for line in &lines {
        let st = crate::util::strip(line);
        if st.starts_with("```") {
            in_code = !in_code;
            in_list = false;
            continue;
        }
        if in_code {
            continue;
        }
        let stn = st.chars().count();
        if st == "$$" || (st.starts_with("$$") && !(stn > 2 && st.ends_with("$$"))) {
            if !in_formula {
                n_formula += 1;
            }
            in_formula = !in_formula;
            continue;
        }
        if st.starts_with("$$") && st.ends_with("$$") && stn > 4 {
            n_formula += 1;
            continue;
        }
        if in_formula {
            continue;
        }
        if let Some((lv, t)) = heading(line) {
            *levels.entry(lv).or_insert(0) += 1;
            if toc_word(&t, toc)? {
                tocf = true;
            }
            heads.push((lv, t));
            in_list = false;
            continue;
        }
        if list_item(line) {
            n_items += 1;
            if !in_list {
                n_lists += 1;
                in_list = true;
            }
            continue;
        }
        if st.is_empty() {
            continue;
        }
        if in_list && (line.starts_with("  ") || line.starts_with('\t')) {
            continue;
        }
        in_list = false;
        let t1 = strip_tags(st);
        let t3 = t1.trim_matches(|c| c == '*' || c == '_' || c == ' ');
        if toc_word(t3, toc)? {
            tocf = true;
        }
    }
    let mc = cs(&md);
    let low: Vec<char> = mc.iter().map(|x| x.to_ascii_lowercase()).collect();
    let n_tables = count_tag(&low, "<table") as i64;
    let mut pipe = 0i64;
    let mut prev_pipe = false;
    for line in &lines {
        let is_sep = md_sep(line);
        if is_sep && prev_pipe {
            pipe += 1;
        }
        prev_pipe = crate::util::strip(line).starts_with('|') || (line.contains('|') && !is_sep);
    }
    let mut n_images = (count_tag(&low, "<img") + count_md_img(&mc)) as i64;
    if std {
        n_images = count_tag(&low, "<figure") as i64;
        pipe = 0;
    }
    let top = levels.keys().next().copied();
    let outline: Vec<V> = heads.iter().filter(|(lv, _)| Some(*lv) == top).take(100).map(|(_, t)| vs(&t.chars().take(200).collect::<String>())).collect();
    let hl: Vec<(&'static str, V)> = levels
        .iter()
        .map(|(k, v)| (leak_num(*k), V::Int(*v)))
        .collect();
    let nchars = {
        let t = strip_tags(&md);
        t.chars().filter(|&x| !is_space(x)).count() as i64
    };
    let sc = script(&md)?;
    Ok(dict(vec![
        ("n_pages", n_pages.map_or(V::None, V::Int)),
        ("n_headings", V::Int(heads.len() as i64)),
        ("heading_levels", dict(hl)),
        ("outline", list(outline)),
        ("n_tables", V::Int(n_tables + pipe)),
        ("n_images", V::Int(n_images)),
        ("n_lists", V::Int(n_lists)),
        ("n_list_items", V::Int(n_items)),
        ("n_formulas", V::Int(n_formula)),
        ("has_toc", V::Bool(tocf)),
        ("n_chars", V::Int(nchars)),
        ("script", sc.map_or(V::None, vs)),
    ]))
}
fn leak_num(k: usize) -> &'static str {
    match k {
        1 => "1",
        2 => "2",
        3 => "3",
        4 => "4",
        5 => "5",
        _ => "6",
    }
}

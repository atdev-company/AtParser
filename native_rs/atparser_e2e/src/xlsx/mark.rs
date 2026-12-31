// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use super::join::{between_rx, factkey_rx, is_note, numbered_rx, title_like};
use super::mkutil::*;
use super::who;
use crate::rxe::is_digit_re;
use crate::util::*;
use crate::val::V;
use std::collections::{HashMap, HashSet};

rx!(junk_rx, r"^(?:untitled|no title|title|workbook\s*\d*|book\s*\d*|microsoft (?:excel|office).*|통합\s*문서\s*\d*|제목\s*없음|(?:work)?sheet\s*\d*|시트\s*\d*|.*\.(?:xlsx?|xlsm|xlsb|xltx?|ods|csv|docx?|pdf))$".to_string(), 2);
rx!(dated_rx, r"^\s*[(\[（<＜]?\s*(?:단\s*위|units?|기준일|작성일|작성자|작성부서|담당부서|부서|작성|담당|기간|as (?:of|at)|dated?|prepared by|updated|author|version|ver\.?|project|period|status|issue|ref|page|to|from)\s*(?:[:：]|\d|$)".to_string(), 2);
rx!(paren_rx, r"^\s*[(\[（【].*[)\]）】]\s*$".to_string(), 0);
rx!(formno_rx, r"^\s*[(\[<【]?\s*(?:붙임|별지|별첨|별표|서식|첨부|annex|appendix|attachment|form)\s*(?:제?\s*\d+\s*호?.{0,8}|no\.?\s*\d+)?\s*[)\]>】]?\s*$".to_string(), 2);
rx!(aside_rx, r"\b(?:open government|creative commons) licen[cs]e\b|\b(?:notes|assumptions|instructions?|definitions|glossary|understanding|how to|terms used)\b|작성\s*요령|유의\s*사항|작성\s*방법|용어".to_string(), 2);
rx!(cover_rx, r"notes?|content|index|front|cover|intro|guid|about|read.?me|info|summary|overview|home|instruction|title|표지|개요|요약|총괄|목차|안내|현황|집계".to_string(), 2);
const MONTH: &str = r"(?:jan|feb|mar|apr|may|june?|july?|aug|sep|sept|oct|nov|dec|january|february|march|april|august|september|october|november|december)";
rx!(plain_en_rx, format!(r"(?:{}|q[1-4]|fy|quarter(?:ly|s)?|year(?:ly|s)?|month(?:ly|s)?|week(?:ly|s)?|daily|annual|half|first|second|third|fourth|[a-z]|datas?|summar(?:y|ies)|lists?|tables?|sheets?|worksheets?|figures?|details?|totals?|overview|results?|reports?|statistics|stats|numbers|values|information|info|notes?|index|contents?|new|old|final|draft|all|other|general|main|the|and|of|for|by|in|on|to|per|with|from|at|as)", MONTH), 2);
rx!(plain_ko_rx, r"(?:\d+|제|년도?|월|일|분기|반기|상반기|하반기|상|하|주|차|월별|분기별|연도별|일별|별|연간|월간|주간|전체|총|총괄|종합|요약|개요|목록|리스트|일람|현황|자료|데이터|집계|통계|결과|내역|보고|서|표|시트|기타|참고|비고|및|의|정보|상세|세부|안내)+".to_string(), 0);
rx!(numbered_head_rx, r"^\s*[\[<(]?\s*(?:tables?|figures?|charts?|표|그림)\s*[\dA-Z][\w.\-]*\s*[\]>)]?\s*[:.]?".to_string(), 2);
rx!(person_rx, r"(?:[A-Z]\.?\s?){1,3}[A-Z][a-z'\u2019-]+(?:[A-Z][a-z]+)?|(?:Mrs?|Ms|Dr|Prof)\.?\s.*|[가-힣]{1,2}(?![팀과부실처국원청시도군구])[가-힣]".to_string(), 0);
rx!(place_rx, r"\b[A-Z]{1,2}\d[A-Z\d]? ?\d[A-Z]{2}\b|\b\d+[,\s][^,]*\b(?:street|road|avenue|lane)\b|@|https?:|www\.|\d{2,4}[-) ]\d{3,4}[- ]\d{4}".to_string(), 2);
rx!(column_rx, r"authors?|names?|owners?|details?|values?|description|comments?|changes?|status|signed?|signature|작성자|담당자|성명|이름|내용|비고|값|서명".to_string(), 2);
rx!(legend_rx, r"[A-Z]{1,6}\s*[\u2013\u2014=-]\s".to_string(), 0);
rx!(when_rx, format!(r"\s*[(\[\uff08](?:[^()\[\]\uff08\uff09]*[^()\[\]\uff08\uff09\d])?(?:19|20)\d{{2}}(?!\d)[^()\[\]\uff08\uff09]*[)\]\uff09]|(?:\b(?:Q[1-4]|H[12]|{})\.?\s+)?(?:19|20)\d{{2}}(?!\d).*", MONTH), 2);
rx!(fact_split_rx, r"\s*[|\u00b7]\s*|\s+(?=[(\[]\s*(?:단위|[uU][nN][iIİı][tT][sSſ]?)\b)".to_string(), 0);
rx!(fact_pair_rx, r"\s*[(\[]?([^:\uff1a()\[\]]{1,24}?)\s*[:\uff1a]\s*(\S.*?)[)\]]?\s*$".to_string(), 0);
rx!(fact_date_rx, r"\s*\(?[^()]*(?:현재|기준)\)?\s*".to_string(), 0);
rx!(fact_asof_rx, r"\s*(?:as (?:of|at)|published|released|updated|version)\b.{4,40}".to_string(), 2);
rx!(lead_no_rx, r"^\W*\d{1,2}(?:[.\-]\d{1,2})*\W+".to_string(), 0);
rx!(before_no_rx, r"^\W*\d{1,2}(?:[.\-]\d{1,2})*\W+|\W*\(\d+\)$".to_string(), 0);

super::pre::need!(aside_pre, r"(?i)licen|notes|assumptions|instruction|definitions|glossary|understanding|how to|terms used|작성|유의|용어");

pub const MAX_COST: f64 = 40.0;
pub const BLOCK_COST: f64 = 70.0;
pub const PIECE: f64 = 512.0;

fn generic(x: &str) -> bool {
    static S: std::sync::OnceLock<HashSet<&'static str>> = std::sync::OnceLock::new();
    S.get_or_init(|| {
        "contents content index notes note introduction intro instructions instruction summary home cover sheet data table tables list lists title version overview read me readme guide guidance help menu \
         information info details general main page front back start test tests example examples sample samples template form results result report total totals chart charts figure figures \
         document control requirements the a an of and for to in on by with"
            .split_whitespace()
            .chain(["목차", "표지", "차례", "안내", "작성요령", "유의사항", "참고", "비고", "요약", "총괄", "개요", "목록", "현황", "자료"])
            .collect()
    })
    .contains(x)
}
pub(crate) fn linking(x: &str) -> bool {
    "a an and as at by for from in of on or the to with - – — : , / & | ·".split(' ').any(|y| y == x)
}

fn years(t: &str) -> Vec<String> {
    let c: Vec<char> = t.chars().collect();
    let mut out = vec![];
    let mut i = 0;
    while i + 4 <= c.len() {
        let head = (c[i] == '1' && c[i + 1] == '9') || (c[i] == '2' && c[i + 1] == '0');
        if head && is_digit_re(c[i + 2]) && is_digit_re(c[i + 3]) && (i == 0 || !is_digit_re(c[i - 1])) && !(i + 4 < c.len() && is_digit_re(c[i + 4])) {
            out.push(c[i..i + 4].iter().collect());
            i += 4;
        } else {
            i += 1;
        }
    }
    out
}
fn when_search(t: &str, pos: usize) -> Option<&str> {
    let mut p = pos;
    loop {
        if let Some(m) = when_rx().match_at(t, p) {
            let (a, b) = m[0].unwrap();
            let digit_start = t[a..].chars().next().map_or(false, |c| c == '1' || c == '2');
            if !(digit_start && t[..a].chars().next_back().map_or(false, is_digit_re)) {
                return Some(&t[a..b]);
            }
        }
        p += t[p..].chars().next()?.len_utf8();
    }
}

fn cost(t: &str) -> f64 {
    pysum(t.chars().map(|c| if wide(c) { 0.7 } else { 0.25 }))
}

pub fn clip(t: &str, most: f64) -> String {
    let mut t = collapse(t);
    if cost(&t) > most {
        let mut acc = 0.0;
        for (i, ch) in t.char_indices() {
            acc += if wide(ch) { 0.7 } else { 0.25 };
            if acc > most - 1.0 {
                let head = &t[..i];
                let cut = match head.rfind(' ') {
                    Some(k) => &head[..k],
                    None => head,
                };
                t = format!("{}\u{2026}", rstrip_c(cut, " ,;:-–"));
                break;
            }
        }
    }
    let t = t.replace('<', "\u{2039}").replace('>', "\u{203a}");
    let mut o = String::with_capacity(t.len());
    let mut it = t.chars().peekable();
    while let Some(c) = it.next() {
        o.push(c);
        if c == '-' && it.peek() == Some(&'-') {
            o.push(' ');
        }
    }
    strip(&o).to_string()
}

pub fn first_text(blocks: &[Blk]) -> Option<String> {
    for b in blocks {
        if b.t == T::Table {
            return None;
        }
        if b.t != T::P || b.sheet_card {
            continue;
        }
        let t = collapse(&b.text);
        if !t.is_empty() && !(paren_rx().is_match(&t) && n(&t) <= 40 || formno_rx().is_match(&t) || super::pre::status_hit(&t) || b.textbox && split(&t).len() <= 3 && wide_count(&t) < 8) {
            return Some(t);
        }
    }
    None
}

pub fn names_workbook(t: Option<&str>) -> bool {
    let Some(t) = t else { return false };
    if t.is_empty() || !(4..=200).contains(&n(t)) || !title_like(t) || numbered_rx().is_match(t) || dated_rx().is_match(t) || (aside_pre(t) && aside_rx().is_search(t)) {
        return false;
    }
    let l = lower(t);
    let w = letter_runs(&l);
    let cjk = wide_count(t);
    if cjk < 5 && (w.len() < 2 || t.chars().next().map_or(false, char::is_lowercase)) || w.iter().all(|x| generic(x)) {
        return false;
    }
    let (a, b) = match t.find(':') {
        Some(i) => (&t[..i], &t[i + 1..]),
        None => (t, ""),
    };
    !(!strip(b).is_empty() && split(a).len() <= 2 && (split(b).len() <= 2 || digit0(strip(b))) && !is_upper(t))
}

pub(crate) fn texts<'a>(blocks: impl Iterator<Item = &'a Blk>) -> Vec<&'a str> {
    let mut out = vec![];
    for b in blocks {
        if b.t == T::P {
            out.push(b.text.as_str());
        } else if b.t == T::Table {
            for row in &b.rows {
                for c in row {
                    out.extend(c.kids.iter().filter(|k| k.0).map(|k| k.1.as_str()));
                }
            }
        }
    }
    out
}

pub type Prop<'a> = dyn FnMut() -> R<String> + 'a;

fn property(prop: &mut Prop, parts: &[&[Blk]]) -> R<Option<String>> {
    let t = collapse(&prop()?);
    let l = lower(&t);
    if n(&t) < 4 || junk_rx().is_match(&t) || letter_runs(&l).iter().all(|x| generic(x)) {
        return Ok(None);
    }
    let y = years(&t);
    let found = y.is_empty() || texts(parts.iter().flat_map(|p| p.iter())).iter().any(|x| y.iter().any(|z| x.contains(z.as_str())));
    Ok(if found { Some(t) } else { None })
}

fn related(a: &str, b: &str) -> bool {
    let f = |t: &str| -> HashSet<String> {
        let l = lower(t);
        letter_runs(&l)
            .into_iter()
            .filter(|x| n(x) >= 2 && !generic(x) && (x.chars().next().map_or(false, wide) || n(x) > 3))
            .map(|x| x.chars().take(if x.chars().next().map_or(false, |c| (c as u32) < 0x2E80) { 5 } else { 2 }).collect())
            .collect()
    };
    !f(a).is_disjoint(&f(b))
}

fn shared(lines: &[Option<String>]) -> R<Option<String>> {
    let mut found: Option<String> = None;
    let ls: Vec<Vec<&str>> = lines.iter().flatten().filter(|x| !x.is_empty() && title_like(x)).map(|x| split(x)).collect();
    let mut seen = HashSet::new();
    for first in ls.iter().filter_map(|x| x.first().copied()) {
        if !seen.insert(first) {
            continue;
        }
        let g: Vec<&Vec<&str>> = ls.iter().filter(|x| x[0] == first).collect();
        if g.len() < 2 || 2 * g.len() < ls.len() {
            continue;
        }
        let mut k = 0;
        while g.iter().all(|x| x.len() > k) && g.iter().all(|x| strip_c(x[k], ":,") == strip_c(g[0][k], ":,")) {
            k += 1;
        }
        let mut w = &g[0][..k];
        while let Some(last) = w.last() {
            if !linking(strip_c(&lower(last), ":,")) {
                break;
            }
            w = &w[..w.len() - 1];
        }
        let joined = w.join(" ");
        let t = rstrip_c(&joined, " :,;-–—");
        if w.len() >= 2 && n(t) >= 8 && names_workbook(Some(t)) {
            if found.as_deref().is_some_and(|f| f != t) {
                return Err(crate::util::Bail("sheet mark: shared title tie".into()));
            }
            found = Some(t.to_string());
        }
    }
    Ok(found)
}

pub(crate) fn tokens(t: &str) -> f64 {
    pysum(t.chars().map(|c| if wide(c) { 0.7 } else if crate::infer::is_alpha(c) { 0.26 } else if !is_space(c) { 0.35 } else { 0.0 }))
}

pub(crate) fn size(blocks: &[Blk]) -> f64 {
    let mut acc = 0.0f64;
    for b in blocks {
        if b.t != T::Table {
            acc += tokens(&b.text);
            continue;
        }
        let cells: Vec<Vec<&str>> = b.rows.iter().flatten().map(|c| c.kids.iter().filter(|k| k.0).map(|k| k.1.as_str()).collect()).collect();
        let small = cells.iter().map(|c| c.iter().map(|x| n(x)).sum::<usize>() + 3).sum::<usize>() <= 600;
        acc += cells.len() as f64 * if small { 2.7 } else { 7.0 } + if small { 0.0 } else { 10.0 * b.rows.len() as f64 };
        for c in &cells {
            if acc > PIECE {
                return acc;
            }
            acc += pysum(c.iter().map(|x| tokens(x)));
        }
    }
    acc
}

fn specific(t: &str) -> bool {
    let w: Vec<&str> = alnum_runs(t)
        .into_iter()
        .filter(|x| !digit0(x) && (if has_wide(x) { plain_ko_rx() } else { plain_en_rx() }).fullmatch(x).is_none() && !x.ends_with('별') && !x.ends_with("담당자"))
        .collect();
    w.len() >= 2 || w.iter().any(|x| n(x) >= if x.chars().next().map_or(false, wide) { 5 } else { 8 })
}

pub(crate) fn before_name(title: &str, name: &str) -> Option<String> {
    let nk = key(&before_no_rx().sub("", name));
    let w = split(title);
    if n(&nk) < 2 {
        return Some(title.to_string());
    }
    for i in 0..w.len() {
        let rest = key(&w[i..].concat());
        if rest.starts_with(&nk) || n(&rest) >= 2 && nk.starts_with(&rest) {
            let joined = w[..i].join(" ");
            let mut t = rstrip_c(&joined, " :,;-–—(").to_string();
            while !t.is_empty() {
                let parts = split(&t);
                let Some(last) = parts.last() else { break };
                if !linking(strip_c(&lower(last), ":,")) {
                    break;
                }
                t = parts[..parts.len() - 1].join(" ");
            }
            return if names_workbook(Some(&t)) && specific(&t) { Some(t) } else { None };
        }
    }
    Some(title.to_string())
}

fn with_period(short: String, title: &str, parts: &[&[Blk]]) -> String {
    if !years(&short).is_empty() {
        return short;
    }
    let Some(m) = when_search(title, byte_at(title, n(&short))) else { return short };
    if n(m) > 40 {
        return short;
    }
    let y: HashSet<String> = years(m).into_iter().collect();
    for q in &parts[1..] {
        let other = format!("{} {}", q[0].text, first_text(&q[1..]).unwrap_or_default());
        if years(&other).iter().any(|x| !y.contains(x)) {
            return short;
        }
    }
    let sep = if lstrip(m).starts_with('\u{ff08}') { "" } else { " " };
    format!("{}{}{}", short, sep, strip(m))
}

pub(crate) fn names_itself(blocks: &[Blk]) -> bool {
    let Some(t) = first_text(blocks) else { return false };
    if !title_like(&t) {
        return false;
    }
    let t = numbered_head_rx().sub("", &t);
    let r = alnum_runs(&t).into_iter().any(|x| !x.chars().all(crate::headtree::is_digit_py) && (if has_wide(x) { plain_ko_rx() } else { plain_en_rx() }).fullmatch(x).is_none());
    r
}

pub(crate) fn workbook_name(parts: &[&[Blk]], prop: &mut Prop) -> R<(Option<String>, Option<i64>)> {
    let name = parts[0][0].text.as_str();
    let rest = &parts[0][1..];
    let mut title = first_text(rest);
    if names_workbook(title.as_deref()) {
        let t = title.clone().unwrap_or_default();
        if facts(parts[0], &t, false)?.len() < 2 && split(&t).len() <= 3 && wide_count(&t) < 10 && years(&t).is_empty() && !cover_rx().is_search(name) && !related(&t, &prop()?) {
            let taken = parts[1..].iter().any(|q| related(&t, &format!("{} {}", q[0].text, first_text(&q[1..]).unwrap_or_default())));
            if !taken {
                title = None;
            }
        }
    }
    let tab = parts[0].iter().position(|b| b.t == T::Table).unwrap_or(parts[0].len());
    if let Some(t) = title.clone() {
        if split(&t).len() > 2 {
            let lt = lower(&t);
            let head: Vec<&str> = split(&lt).into_iter().take(2).collect();
            let kt = key(&t);
            let kind = parts[0].iter().enumerate().any(|(i, b)| {
                i > tab && b.t == T::P && title_like(&b.text) && {
                    let lb = lower(&b.text);
                    split(&lb).into_iter().take(2).eq(head.iter().copied())
                } && key(&b.text) != kt
                    && parts[0][i..].iter().any(|x| x.t == T::Table)
            });
            if kind {
                title = None;
            }
        }
    }
    let others = |from: usize| -> Vec<Option<String>> { parts[from..].iter().map(|p| first_text(&p[1..])).collect() };
    if names_workbook(title.as_deref()) {
        let t = title.clone().unwrap_or_default();
        if key(&t) != key(name) {
            if let Some(common) = shared(&others(0))? {
                if split(&common).len() >= 3 && t.starts_with(&common) && !t[common.len()..].chars().any(is_digit_re) && parts[1..].iter().filter(|p| first_text(&p[1..]).unwrap_or_default().starts_with(&common)).count() >= 2 {
                    return Ok((Some(common), Some(0)));
                }
            }
            if let Some(short) = before_name(&t, name) {
                if !short.is_empty() {
                    return Ok((Some(if short == t { short } else { with_period(short, &t, parts) }), Some(0)));
                }
            }
        }
    }
    if let Some(t) = shared(&others(0))? {
        return Ok((Some(t), Some(-1)));
    }
    Ok((property(prop, parts)?, None))
}

pub(crate) fn facts(part: &[Blk], title: &str, once: bool) -> R<Vec<String>> {
    let mut lines: Vec<(Option<bool>, String, usize)> = vec![];
    let mut row: Option<i64> = None;
    let mut stop: Option<usize> = None;
    let kt = key(title);
    for (bi, b) in part.iter().enumerate().skip(1) {
        let t = if b.t == T::P { collapse(&b.text) } else { String::new() };
        if b.t == T::Table {
            stop = Some(bi);
            break;
        }
        if t.is_empty() || b.sheet_note || b.textbox && key(&t) != kt {
            continue;
        }
        let r = b.row0;
        if b.sheet_card || matches!((r, row), (Some(r), Some(q)) if r - q > 4) {
            break;
        }
        if r.is_some() {
            row = r;
        }
        let mut bad = false;
        for u in if t.contains(['|', '\u{b7}', '(', '[']) { fact_split_rx().split_all(&t) } else { vec![t.as_str()] } {
            if u.len() > 6000 {
                return Err(Bail("sheet mark: very long line".into()));
            }
            let m = fact_pair_rx().match_(u);
            let ku = key(u);
            if let Some(m) = m.filter(|_| !kt.contains(&ku)) {
                let g = |i: usize| crate::rxe::grp(&m, u, i).unwrap_or("");
                let (lab, val) = (strip(g(1)), g(2));
                if factkey_rx().fullmatch(lab).is_some() && n(val) <= 60 {
                    lines.push((Some(true), format!("{}: {}", lab, val), bi));
                } else if n(val) > 60 {
                    bad = true;
                }
            } else if has_digits4(u) && (between_rx().is_match(u) || fact_date_rx().fullmatch(u).is_some() || fact_asof_rx().fullmatch(u).is_some()) {
                let u = strip(u);
                let bracketed = first_char(u).map_or(false, |c| "([".contains(c)) && last_char(u).map_or(false, |c| ")]".contains(c));
                lines.push((Some(true), if bracketed { u[1..u.len() - 1].to_string() } else { u.to_string() }, bi));
            } else if person_rx().fullmatch(strip(u)).is_some() || between_rx().is_match(u) || n(u) <= 80 && place_rx().is_search(u) {
                continue;
            } else if title_like(u) && split(u).len() <= 12 && n(u) <= 80 && !numbered_rx().is_match(u) && !legend_rx().is_match(u) && !is_note(u) {
                let lu = lower(u);
                let w = letter_runs(&lu);
                lines.push((if !w.is_empty() && w.iter().all(|x| generic(x)) { None } else { Some(false) }, strip(u).to_string(), bi));
            } else if !kt.contains(&ku) {
                bad = true;
            }
        }
        if bad {
            stop = Some(bi);
            break;
        }
    }
    if stop.map_or(false, |s| part[s].t == T::P) && lines.last().map_or(false, |x| x.0 != Some(true)) {
        lines.pop();
    }
    let mut pairs: Vec<String> = vec![];
    if let Some(s) = stop {
        let b = &part[s];
        if b.t == T::Table && b.rows.len() <= 12 {
            for r in &b.rows {
                let c: Vec<String> = r.iter().map(|c| strip(&c.joined()).to_string()).collect();
                if c.len() != 2 && c.len() != 4 {
                    continue;
                }
                for p in c.chunks(2) {
                    let (a, v) = (strip_c(&p[0], " :\u{ff1a}"), &p[1]);
                    if !v.is_empty() && n(v) <= 60 && factkey_rx().fullmatch(a).is_some() && column_rx().fullmatch(v).is_none() {
                        pairs.push(format!("{}: {}", a, v));
                    }
                }
            }
        }
    }
    let here = key(&lead_no_rx().sub("", &part[0].text));
    lines.retain(|x| {
        x.0.is_some() && {
            let k = key(&x.1);
            !kt.contains(&k) && (x.0 == Some(true) || k != here)
        }
    });
    let last: i64 = if pairs.is_empty() { lines.iter().enumerate().filter(|(_, x)| x.0 == Some(true)).map(|(i, _)| i as i64).max().unwrap_or(-1) } else { lines.len() as i64 };
    let few = lines.iter().skip((last + 1) as usize).filter(|x| x.0 != Some(true) && part[x.2].cap_of.is_none()).count() <= 2;
    let alone = split(title).len() <= 2 && wide_count(title) < 16;
    let mut out: Vec<String> = vec![];
    let all = lines.iter().map(|x| (x.0 == Some(true), x.1.as_str(), Some(x.2))).chain(pairs.iter().map(|t| (true, t.as_str(), None)));
    for (i, (fact, t, b)) in all.enumerate() {
        let nocap = b.map_or(true, |b| part[b].cap_of.is_none());
        let kk = key(t);
        if (fact || (i as i64) < last || few && nocap || alone && out.is_empty()) && !out.iter().any(|x| key(x).contains(&kk)) {
            if once {
                let v = key(&strip_label(t));
                if factkey_rx().fullmatch(strip(t)).is_some() || fact && n(&v) >= 6 && out.iter().any(|x| key(x).contains(&v)) {
                    continue;
                }
            }
            out.push(t.to_string());
        }
    }
    out.truncate(6);
    Ok(out)
}
fn strip_label(t: &str) -> String {
    for (k, (i, c)) in t.char_indices().enumerate() {
        if c == ':' || c == '\u{ff1a}' {
            return if (1..=24).contains(&k) { t[i + c.len_utf8()..].to_string() } else { t.to_string() };
        }
    }
    t.to_string()
}
fn has_digits4(u: &str) -> bool {
    let mut k = 0;
    for c in u.chars() {
        if is_digit_re(c) {
            k += 1;
            if k == 4 {
                return true;
            }
        } else {
            k = 0;
        }
    }
    false
}

#[derive(Default)]
pub struct Marks {
    pub out: Vec<(usize, &'static str, V)>,
}
impl Marks {
    fn set(&mut self, i: usize, k: &'static str, v: V) {
        match self.out.iter_mut().find(|e| e.0 == i && e.1 == k) {
            Some(e) => e.2 = v,
            None => self.out.push((i, k, v)),
        }
    }
    fn text(&mut self, i: usize, k: &'static str, t: &str) {
        self.set(i, k, V::Str(t.into()));
    }
}
pub struct Opts {
    pub title_only: bool,
    pub in_long: bool,
    pub issuer: bool,
    pub single: bool,
    pub line: bool,
}

fn captions(p: &[Blk]) -> HashMap<i64, Vec<&str>> {
    let mut cap: HashMap<i64, Vec<&str>> = HashMap::new();
    for b in &p[1..] {
        if let (T::P, Some(id)) = (b.t, b.cap_of) {
            cap.entry(id).or_default().push(&b.text);
        }
    }
    cap
}
fn line_of(cap: &HashMap<i64, Vec<&str>>, b: &Blk) -> String {
    b.cap_id.and_then(|i| cap.get(&i)).map_or(String::new(), |x| x.join(" "))
}
fn has_content(p: &[Blk]) -> bool {
    p[1..].iter().any(|b| matches!(b.t, T::P | T::Table | T::Figure))
}
fn lead(p: &[Blk]) -> Option<usize> {
    (1..p.len()).find(|&i| p[i].t == T::Table || p[i].t == T::P && p[i].cap_of.is_none())
}

/// the lines below a table (notes, sentences about it) get the comment too, after every table: a splitter may begin a piece there,
/// and the name of the workbook stands nowhere else in it. tag(line) is empty when the line says it itself
fn after_marks(p: &[Blk], base: usize, tag: &dyn Fn(&str) -> String, out: &mut Marks) {
    let mut below = false;
    for (i, b) in p.iter().enumerate().skip(1) {
        if b.t == T::Table {
            below = true;
        } else if below && b.t == T::P && b.cap_of.is_none() {
            below = false;
            let plain = match b.v.get("role") {
                None => true,
                Some(V::Str(x)) => &*x == "paragraph",
                _ => false,
            };
            if b.text.is_empty() || !plain || b.v.get("list").map_or(false, |v| v.truthy()) || out.out.iter().any(|e| e.0 == base + i && e.1 == "ctx_before") {
                continue;
            }
            let t = tag(&b.text);
            if !t.is_empty() {
                out.text(base + i, "ctx_before", &t);
                out.set(base + i, "ctx_glue", V::Bool(true));
            }
        }
    }
}
fn long_marks(p: &[Blk], base: usize, text: &str, said: &dyn Fn(&str) -> bool, out: &mut Marks) -> Vec<usize> {
    let cap = captions(p);
    let tt = tokens(text);
    let long: Vec<usize> = (1..p.len()).filter(|&i| p[i].t == T::Table && size(&p[i..=i]) + tokens(&line_of(&cap, &p[i])) + tt + 40.0 > PIECE).collect();
    for &i in &long {
        if !said(&line_of(&cap, &p[i])) {
            out.text(base + i, "ctx_cap", text);
        }
    }
    if let Some(&z) = long.last() {
        if let Some(q) = (z + 1..p.len()).find(|&i| p[i].t == T::P) {
            if !said(&p[q].text) {
                out.text(base + q, "ctx_before", text);
            }
        }
    }
    long
}

pub fn mark(blocks: &[Blk], prop: &mut Prop, o: &Opts) -> R<Marks> {
    let mut out = Marks::default();
    let heads: Vec<usize> = (0..blocks.len()).filter(|&i| blocks[i].sheet_name).collect();
    let parts: Vec<&[Blk]> = heads.iter().enumerate().map(|(k, &a)| &blocks[a..heads.get(k + 1).copied().unwrap_or(blocks.len())]).collect();
    if (o.issuer || o.single) && !o.title_only && o.in_long && !heads.is_empty() {
        mark_who(&parts, &heads, prop, o, &mut out)?;
        return Ok(out);
    }
    if heads.len() < 2 {
        return Ok(out);
    }
    let name = parts[0][0].text.as_str();
    let (title, src) = workbook_name(&parts, prop)?;
    let Some(title) = title.filter(|t| !t.is_empty()) else { return Ok(out) };
    let (k, w) = (key(&title), words(&title));
    let f = if src == Some(0) { facts(parts[0], &first_text(&parts[0][1..]).unwrap_or_else(|| title.clone()), false)? } else { vec![] };
    let text = if !f.is_empty() && !o.title_only {
        let mut l = vec![title.clone()];
        l.extend(f);
        clip(&l.join(" \u{b7} "), BLOCK_COST)
    } else {
        clip(&title, MAX_COST)
    };
    let enough = 0.6 * w.len() as f64;
    let shares = |t: &str| words(t).intersection(&w).count() as f64 >= enough;
    let said = |t: &str| key(t).contains(&k) || shares(t);
    for (i, p) in parts.iter().enumerate() {
        if !has_content(p) {
            continue;
        }
        let long = if o.in_long { long_marks(p, heads[i], &text, &said, &mut out) } else { vec![] };
        if o.in_long {
            after_marks(p, heads[i], &|l| if said(l) { String::new() } else { text.clone() }, &mut out);
        }
        if src == Some(i as i64) || lead(p).map_or(false, |l| long.contains(&l)) {
            continue;
        }
        let near: String = p[1..p.len().min(12)].iter().filter(|b| b.t == T::P).map(|b| key(&b.text) + "\n").collect();
        if near.contains(&k) || shares(&first_text(&p[1..]).unwrap_or_default()) {
            continue;
        }
        if !o.in_long {
            let line = first_text(&p[1..]).unwrap_or_default();
            if names_itself(&p[1..]) && size(p) > PIECE {
                continue;
            }
            if src.map_or(false, |s| s < 0 || !cover_rx().is_search(name)) && title_like(&line) && (split(&line).len() >= 5 || wide_count(&line) >= 15) && !related(&title, &line) {
                continue;
            }
        }
        out.text(heads[i], "ctx_mark", &text);
    }
    Ok(out)
}

fn mark_who(parts: &[&[Blk]], heads: &[usize], prop: &mut Prop, o: &Opts, out: &mut Marks) -> R<()> {
    if parts.len() < 2 && !o.single {
        return Ok(());
    }
    let titles: Vec<Option<String>> = parts.iter().map(|p| first_text(&p[1..])).collect();
    let t0 = titles[0].clone();
    let (mut title, mut src) = if parts.len() > 1 { workbook_name(parts, prop)? } else { (if names_workbook(t0.as_deref()) { t0.clone() } else { None }, Some(0)) };
    title = title.filter(|t| !t.is_empty());
    let (mut org, mut proj) = if o.issuer { who::who(parts, &titles)? } else { (None, None) };
    org = org.filter(|x| !x.is_empty());
    proj = proj.filter(|x| !x.is_empty());
    if let (None, Some(t), Some(g)) = (&title, &t0, &org) {
        if n(t) <= 100 && key(t).contains(&key(g)) {
            title = Some(t.clone());
            src = Some(0);
        }
    }
    if o.line && title.is_none() && org.is_some() && names_workbook(t0.as_deref()) {
        let t = t0.clone().unwrap_or_default();
        if before_name(&t, &parts[0][0].text).as_deref() == Some(t.as_str()) && names_itself(&parts[0][1..]) {
            title = Some(t);
            src = Some(0);
        }
    }
    let mut f = match &title {
        Some(t) if src == Some(0) => facts(parts[0], t0.as_deref().unwrap_or(t), true)?,
        _ => vec![],
    };
    let k0 = key(title.as_deref().unwrap_or(""));
    let own: Option<String> = match (&title, &org) {
        (Some(t), Some(g)) if key(t).contains(&key(g)) => Some(g.clone()),
        _ => None,
    };
    org = org.filter(|x| !k0.contains(&key(x)));
    proj = proj.filter(|x| !k0.contains(&key(x)));
    if let Some(g) = org.clone() {
        let kg = key(&g);
        if let Some(x) = f.iter().find(|x| key(x).contains(&kg) && n(x) <= 60 && !x.contains([':', '\u{ff1a}'])) {
            org = Some(x.clone());
        }
    }
    let ys: Vec<String> = [&org, &proj].iter().filter_map(|y| y.as_ref()).filter(|y| !y.is_empty()).map(|y| key(y)).collect();
    f.retain(|x| {
        let kx = key(x);
        !ys.iter().any(|ky| kx.contains(ky) || ky.contains(&kx))
    });
    if title.is_none() && org.is_none() && proj.is_none() {
        return Ok(());
    }
    let w = words(title.as_deref().unwrap_or(""));
    let more: Vec<(String, bool)> = [org, proj].into_iter().flatten().filter(|x| !x.is_empty()).map(|x| (x, true)).chain(f.into_iter().filter(|x| !x.is_empty()).map(|x| (x, false))).collect();
    let mut all: Vec<&str> = title.iter().map(String::as_str).collect();
    all.extend(more.iter().map(|x| x.0.as_str()));
    let whole_tokens = tokens(&clip(&all.join(" \u{b7} "), BLOCK_COST));
    let missing = |t: &str, line: &str| -> String {
        let k = key(t);
        let said = title.is_none() || k.contains(&k0) || words(line).intersection(&w).count() as f64 >= 0.6 * w.len() as f64;
        let mut ls: Vec<&str> = if !said {
            title.iter().map(String::as_str).collect()
        } else {
            match &own {
                Some(x) if !k.contains(&key(x)) => vec![x.as_str()],
                _ => vec![],
            }
        };
        ls.extend(more.iter().filter(|x| (x.1 || !said) && !k.contains(&key(&x.0))).map(|x| x.0.as_str()));
        if ls.is_empty() {
            String::new()
        } else {
            clip(&ls.join(" \u{b7} "), if ls.len() > 1 { BLOCK_COST } else { MAX_COST })
        }
    };
    for (i, p) in parts.iter().enumerate() {
        if !has_content(p) {
            continue;
        }
        let base = heads[i];
        let cap = captions(p);
        let long: Vec<usize> = (1..p.len()).filter(|&j| p[j].t == T::Table && size(&p[j..=j]) + tokens(&line_of(&cap, &p[j])) + whole_tokens + 40.0 > PIECE).collect();
        for &j in &long {
            let l = line_of(&cap, &p[j]);
            let t = missing(&l, &l);
            if !t.is_empty() {
                out.text(base + j, "ctx_cap", &t);
            }
        }
        if let Some(&z) = long.last() {
            if let Some(q) = (z + 1..p.len()).find(|&j| p[j].t == T::P) {
                let t = missing(&p[q].text, &p[q].text);
                if !t.is_empty() {
                    out.text(base + q, "ctx_before", &t);
                    out.set(base + q, "ctx_glue", V::Bool(p[q].cap_of.is_none()));
                }
            }
        }
        if o.in_long && (parts.len() > 1 || size(&p[1..]) > PIECE) {
            after_marks(p, base, &|l| missing(l, l), out);
        }
        if lead(p).map_or(false, |l| long.contains(&l)) || parts.len() < 2 && size(&p[1..]) <= PIECE {
            continue;
        }
        let mut near: Vec<&str> = vec![];
        let mut acc = 0.0;
        for j in 1..p.len() {
            acc += size(&p[j..=j]);
            if !near.is_empty() && acc > PIECE - 40.0 {
                break;
            }
            near.extend(texts(p[j..=j].iter()));
        }
        let t = missing(&near.join("\n"), &first_text(&p[1..]).unwrap_or_default());
        if !t.is_empty() {
            out.text(base, "ctx_mark", &t);
        }
    }
    Ok(())
}

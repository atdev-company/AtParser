// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use super::hdrval::parsedate_to_datetime;
use super::pyre::Re;
use crate::bail;
use crate::e2e::msg::body;
use crate::e2e::read::*;
use crate::tir::hc::Hc;
use crate::tir::ir::*;
use crate::tir::sym::*;
use crate::util::{is_space, strip, R};
use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

thread_local! {
    static RXS: RefCell<HashMap<(&'static str, u32), Rc<Re>>> = RefCell::new(HashMap::new());
}
pub fn rx(p: &'static str, f: u32) -> Rc<Re> {
    RXS.with(|c| c.borrow_mut().entry((p, f)).or_insert_with(|| Rc::new(Re::new(&(p, f)))).clone())
}

pub fn check_env() -> R<()> {
    for k in ["ATPARSER_MAIL_OFF", "ATPARSER_MAIL_LABELS", "ATPARSER_MAIL_NESTED", "ATPARSER_MAIL_MDOVR", "ATPARSER_MAIL_ADDR", "ATPARSER_MAIL_EMBNAME", "ATPARSER_MSG_RTF_OVER_TEXT"] {
        if std::env::var_os(k).is_some() {
            bail!("mail-env");
        }
    }
    Ok(())
}

pub fn set_key(ir: &mut Ir, n: NId, k: Sym, v: Val) {
    let items = &mut ir.nodes[n as usize].items;
    match items.iter_mut().find(|e| e.0 == k) {
        Some(e) => e.1 = v,
        None => items.push((k, v)),
    }
}
fn sget(ir: &Ir, n: NId, k: Sym) -> Option<Rc<str>> {
    match ir.get(n, k) {
        Some(Val::Str(s)) => Some((&**s).into()),
        _ => None,
    }
}
pub fn ws_collapse(v: &str) -> String {
    let mut o = String::with_capacity(v.len());
    let mut ws = false;
    for c in v.chars() {
        if is_space(c) {
            if !ws {
                o.push(' ');
            }
            ws = true;
        } else {
            ws = false;
            o.push(c);
        }
    }
    o
}

const LABELS: [&str; 4] = ["보낸 사람", "받는 사람", "참조", "날짜"];
const FIELD_OF_LABEL: [&str; 4] = ["from", "to", "cc", "date"];
pub fn hdr_blocks(ir: &mut Ir, subject: &str, vals: [&str; 4]) -> Vec<NId> {
    let st = ir.new_node(vec![]);
    let s = strip(subject);
    let s = if s.is_empty() { "(제목 없음)" } else { s };
    let mut out = vec![ir.new_node(vec![(T, vstr("p")), (TEXT, vstr(s)), (ROLE, vstr("paragraph")), (OUTLINE, Val::Int(1)), (STYLE, Val::Node(st)), (MAIL_HEAD, Val::Bool(true))])];
    for (k, v) in LABELS.iter().zip(vals) {
        if !v.is_empty() {
            let st = ir.new_node(vec![]);
            let t = format!("{}: {}", k, strip(&ws_collapse(v)));
            out.push(ir.new_node(vec![(T, vstr("p")), (TEXT, vstr(&t)), (ROLE, vstr("paragraph")), (STYLE, Val::Node(st)), (sym("mail_header"), Val::Bool(true))]));
        }
    }
    out
}

fn br_run(html: &str) -> String {
    let b = html.as_bytes();
    if !b.windows(3).any(|w| w.eq_ignore_ascii_case(b"<br")) {
        return html.to_string();
    }
    let unit = |i: usize| -> Option<usize> {
        if !(i + 3 <= b.len() && b[i..i + 3].eq_ignore_ascii_case(b"<br")) {
            return None;
        }
        let skip = |mut j: usize| {
            while let Some(c) = html[j..].chars().next() {
                if !is_space(c) {
                    break;
                }
                j += c.len_utf8();
            }
            j
        };
        let mut j = skip(i + 3);
        if b.get(j) == Some(&b'/') {
            j += 1;
        }
        if b.get(j) != Some(&b'>') {
            return None;
        }
        j += 1;
        loop {
            let k = skip(j);
            if k + 6 <= b.len() && b[k..k + 6].eq_ignore_ascii_case(b"&nbsp;") {
                j = k + 6;
            } else {
                return Some(k);
            }
        }
    };
    let mut out = String::with_capacity(html.len());
    let (mut i, mut last) = (0, 0);
    while i < b.len() {
        if b[i] == b'<' {
            if let Some(mut e) = unit(i) {
                let mut n = 1;
                while let Some(f) = unit(e) {
                    e = f;
                    n += 1;
                }
                if n >= 2 {
                    out.push_str(&html[last..i]);
                    out.push('\u{e000}');
                    last = e;
                }
                i = e;
                continue;
            }
        }
        i += 1;
    }
    out.push_str(&html[last..]);
    out
}
fn unmark(ir: &mut Ir, v: &Val) -> Val {
    if !has_mark(ir, v) {
        return v.clone();
    }
    match v {
        Val::Str(s) => vstr(&s.replace('\u{e000}', " ")),
        Val::Node(n) => {
            let items: Vec<(Sym, Val)> = ir.nodes[*n as usize].items.clone();
            let new: Vec<(Sym, Val)> = items.iter().map(|(k, x)| (*k, unmark(ir, x))).collect();
            Val::Node(ir.new_node(new))
        }
        Val::List(l) => {
            let items: Vec<Val> = ir.list(*l).clone();
            let new: Vec<Val> = items.iter().map(|x| unmark(ir, x)).collect();
            Val::List(ir.new_list(new))
        }
        Val::Tuple(t) => Val::Tuple(t.iter().map(|x| unmark(ir, x)).collect::<Vec<_>>().into()),
        o => o.clone(),
    }
}
fn has_mark(ir: &Ir, v: &Val) -> bool {
    match v {
        Val::Str(s) => s.contains('\u{e000}'),
        Val::Node(n) => ir.nodes[*n as usize].items.iter().any(|e| has_mark(ir, &e.1)),
        Val::List(l) => ir.list(*l).iter().any(|x| has_mark(ir, x)),
        Val::Tuple(t) => t.iter().any(|x| has_mark(ir, x)),
        _ => false,
    }
}
fn link_texts(ir: &Ir, n: NId) -> R<Vec<(Rc<str>, Val)>> {
    let l = match ir.get(n, sym("links")) {
        None | Some(Val::None) => return Ok(vec![]),
        Some(Val::List(l)) => ir.list(*l).clone(),
        Some(Val::Tuple(t)) => t.to_vec(),
        _ => bail!("mail-links-type"),
    };
    let mut out = vec![];
    for x in l {
        let first = match &x {
            Val::Tuple(t) => t.first().cloned(),
            Val::List(li) => ir.list(*li).first().cloned(),
            _ => bail!("mail-link-type"),
        };
        match first {
            Some(Val::Str(s)) => out.push(((&*s).into(), x)),
            _ => bail!("mail-link-text"),
        }
    }
    Ok(out)
}
fn split_brpara(ir: &mut Ir, bl: Vec<NId>) -> R<Vec<NId>> {
    let mut out = vec![];
    for b in bl {
        let tx = sget(ir, b, TEXT);
        let split = sget(ir, b, T).as_deref() == Some("p")
            && !ir.gtruthy(b, LIST)
            && tx.as_deref().map_or(false, |t| t.contains('\u{e000}'))
            && !link_texts(ir, b)?.iter().any(|(t, _)| t.contains('\u{e000}'));
        if !split {
            match unmark(ir, &Val::Node(b)) {
                Val::Node(n) => out.push(n),
                _ => bail!("mail-unmark"),
            }
            continue;
        }
        let links = link_texts(ir, b)?;
        let has_links = ir.gtruthy(b, sym("links"));
        for piece in tx.unwrap().split('\u{e000}') {
            let piece = strip(piece);
            if piece.is_empty() {
                continue;
            }
            let items = ir.nodes[b as usize].items.clone();
            let nb = ir.new_node(items);
            set_key(ir, nb, TEXT, vstr(piece));
            if has_links {
                let kept: Vec<Val> = links.iter().filter(|(t, _)| piece.contains(&**t)).map(|(_, x)| x.clone()).collect();
                let v = if kept.is_empty() { Val::None } else { Val::List(ir.new_list(kept)) };
                set_key(ir, nb, sym("links"), v);
            }
            out.push(nb);
        }
    }
    Ok(out)
}
pub fn body_blocks(ir: &mut Ir, html: Option<&str>, text: &str, hc: &mut Hc) -> R<Vec<NId>> {
    match html {
        Some(h) if !h.is_empty() => {
            if h.contains('\u{feff}') {
                bail!("html-bom");
            }
            let h = br_run(h);
            let ids = crate::e2e::msg::html_hook::html_blocks(&h, hc, ir)?;
            let ids = split_brpara(ir, ids)?;
            node_ids(body::html_post(ir, ids)?)
        }
        _ => {
            let para_end = hc.on("mailquotepara")?;
            node_ids(body::text_blocks(ir, text, para_end)?)
        }
    }
}
pub fn node_ids(v: Vec<Val>) -> R<Vec<NId>> {
    v.into_iter()
        .map(|x| match x {
            Val::Node(n) => Ok(n),
            _ => Err(crate::util::Bail("mail-block-type".into())),
        })
        .collect()
}

const FIELD_LABELS: &[(&str, &[&str])] = &[
    ("subject", &["subject", "제목", "主题", "主題", "件名", "betreff", "objet", "asunto", "oggetto", "onderwerp", "assunto", "тема", "konu", "ämne"]),
    ("from", &["from", "sender", "보낸 사람", "보낸사람", "보낸이", "发件人", "寄件者", "寄件人", "差出人", "送信者", "von", "de", "da", "van", "från", "от", "от кого", "expéditeur", "absender", "remitente", "mittente", "afsender", "gönderen"]),
    ("to", &["to", "recipient", "recipients", "받는 사람", "받는사람", "받는이", "收件人", "收件者", "宛先", "宛名", "an", "à", "para", "a", "aan", "till", "кому", "empfänger", "destinataire", "destinatario", "til"]),
    ("cc", &["cc", "참조", "抄送", "副本", "kopie", "copia", "копия"]),
    ("date", &["date", "sent", "날짜", "보낸 날짜", "보낸 시간", "발송일", "일시", "日期", "发送时间", "發送時間", "寄件日期", "日付", "送信日時", "datum", "gesendet", "fecha", "enviado", "envoyé", "data", "inviato", "дата", "отправлено", "skickat", "verzonden"]),
];
pub fn newer_case(c: char) -> bool {
    matches!(c as u32, 0x1c89 | 0xa7cb | 0xa7cc | 0xa7ce | 0xa7d2 | 0xa7d4 | 0xa7da | 0xa7dc | 0xa7dd | 0xa7e2 | 0xab6c | 0xab6d | 0x10d50..=0x10d65 | 0x16ea0..=0x16eb8 | 0x1df40..=0x1df7e)
}
fn casefold(s: &str) -> R<String> {
    let mut o = String::with_capacity(s.len());
    let mut from = 0;
    for (i, c) in s.char_indices().filter(|&(_, c)| newer_case(c)) {
        o.push_str(&crate::e2e::epub::tree::casefold(&s[from..i])?);
        o.push(c);
        from = i + c.len_utf8();
    }
    o.push_str(&crate::e2e::epub::tree::casefold(&s[from..])?);
    Ok(o)
}
pub(crate) fn html_unescape(s: &str) -> R<String> {
    use crate::e2e::web::ents::ENTS;
    if !s.contains('&') {
        return Ok(s.to_string());
    }
    let get = |n: &str| ENTS.binary_search_by(|e| e.0.cmp(n)).ok().map(|i| ENTS[i].1);
    let c: Vec<char> = s.chars().collect();
    let mut o = String::with_capacity(s.len());
    let mut i = 0;
    while i < c.len() {
        if c[i] != '&' {
            o.push(c[i]);
            i += 1;
            continue;
        }
        let mut j = i + 1;
        if j < c.len() && c[j] == '#' {
            j += 1;
            let hex = j < c.len() && (c[j] == 'x' || c[j] == 'X');
            if hex {
                j += 1;
            }
            let st = j;
            while j < c.len() && (if hex { c[j].is_ascii_hexdigit() } else { c[j].is_ascii_digit() }) {
                j += 1;
            }
            if j == st {
                if !hex && j < c.len() && c[j].is_numeric() {
                    bail!("mail-charref");
                }
                o.push('&');
                i += 1;
                continue;
            }
            let digits: String = c[st..j].iter().collect();
            let v = u32::from_str_radix(&digits, if hex { 16 } else { 10 }).unwrap_or(0x110000);
            if j < c.len() && c[j] == ';' {
                j += 1;
            }
            match char::from_u32(v) {
                Some(ch) if v == 9 || v == 10 || (32..127).contains(&v) || (v >= 0xa0 && v < 0xfdd0) || (0x10000..0x1fffe).contains(&v) => o.push(ch),
                _ => bail!("mail-charref"),
            }
            i = j;
            continue;
        }
        let mut n = 0;
        while j < c.len() && n < 32 && !matches!(c[j], '\t' | '\n' | '\u{c}' | ' ' | '<' | '&' | '#' | ';') {
            j += 1;
            n += 1;
        }
        if n == 0 {
            o.push('&');
            i += 1;
            continue;
        }
        if j < c.len() && c[j] == ';' {
            j += 1;
        }
        let name: String = c[i + 1..j].iter().collect();
        if let Some(v) = get(&name) {
            o.push_str(v);
        } else {
            let nc: Vec<char> = name.chars().collect();
            let mut done = false;
            for x in (2..nc.len()).rev() {
                let p: String = nc[..x].iter().collect();
                if let Some(v) = get(&p) {
                    o.push_str(v);
                    o.extend(&nc[x..]);
                    done = true;
                    break;
                }
            }
            if !done {
                o.push('&');
                o.push_str(&name);
            }
        }
        i = j;
    }
    Ok(o)
}
fn flat(t: &str) -> R<String> {
    let t: String = t.chars().filter(|c| !matches!(c, '*' | '_' | '`' | '\\')).collect();
    casefold(strip(&ws_collapse(&html_unescape(&t)?)))
}
fn same_subject(a: &str, b: &str) -> R<bool> {
    let key = |t: &str| -> R<String> { Ok(flat(t)?.chars().filter(|&c| crate::unitab2::isalnum(c)).collect()) };
    let (x, y) = (key(a)?, key(b)?);
    if x.is_empty() || y.is_empty() {
        return Ok(false);
    }
    Ok(x == y || (x.chars().count().min(y.chars().count()) >= 6 && crate::headtree::sm::ratio(&x, &y) >= 0.85))
}
fn hdr_split(line: &str) -> R<Option<(&'static str, String)>> {
    let m = match rx("^\\s*([^\\W\\d_][^:\\uff1a\\n]{0,23}?)\\s*[:\\uff1a]\\s*(.*?)\\s*$", 16).mc(line) {
        Some(m) => m,
        None => return Ok(None),
    };
    let lab = casefold(strip(&ws_collapse(&m.gs(1))))?;
    Ok(FIELD_LABELS.iter().find(|(_, l)| l.contains(&lab.as_str())).map(|(f, _)| (*f, m.gs(2))))
}
fn people(v: &str) -> R<Vec<(Vec<String>, String)>> {
    let f = flat(v)?;
    let mut out = vec![];
    for it in f.split(|c| c == ';' || c == ',' || c == '\n') {
        let it = strip(it);
        if it.is_empty() {
            continue;
        }
        let addrs = if it.contains('@') { rx("[\\w.+%-]+@[\\w.-]+\\.\\w+", 0).all(it).iter().map(|m| m.gs(0)).collect() } else { vec![] };
        let name = rx("<[^<>]*>", 0).sub("", it);
        let name = strip(&name).trim_matches(|c| matches!(c, ' ' | '"' | '\'' | '(' | ')')).to_string();
        out.push((addrs, name));
    }
    Ok(out)
}
fn same_people(mime: &str, body: &str) -> R<bool> {
    let pm = people(mime)?;
    let bb = flat(body)?;
    if pm.is_empty() {
        return Ok(false);
    }
    Ok(pm.iter().all(|(a, n)| (!a.is_empty() && a.iter().all(|x| bb.contains(x.as_str()))) || (!n.is_empty() && bb.contains(n.as_str()))))
}
fn days(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + d - 1;
    era * 146097 + yoe * 365 + yoe / 4 - yoe / 100 + doy - 719468
}
pub fn to_utc(v: &str) -> R<Option<i64>> {
    let v = strip(v);
    if v.is_empty() {
        return Ok(None);
    }
    if v.chars().any(|c| !c.is_ascii() && c.is_numeric()) {
        bail!("mail-date-digits");
    }
    let range = days(1, 1, 1) * 86400..(days(9999, 12, 31) + 1) * 86400;
    if let Some((y, mo, d, h, mi, s, tz)) = parsedate_to_datetime(v)? {
        let t = days(y, mo, d) * 86400 + h * 3600 + mi * 60 + s - tz.unwrap_or(0);
        if range.contains(&t) {
            return Ok(Some(t));
        }
    }
    let m = match rx("(\\d{4})\\s*[-./년]\\s*(\\d{1,2})\\s*[-./월]\\s*(\\d{1,2})", 0).sc(v) {
        Some(m) => m,
        None => return Ok(None),
    };
    let n = |s: String| s.parse::<i64>().unwrap_or(-1);
    let (y, mo, d) = (n(m.gs(1)), n(m.gs(2)), n(m.gs(3)));
    let rest = m.sl(m.end(0), m.chars.len());
    let (h, mi) = match rx("(\\d{1,2}):(\\d{2})", 0).sc(&rest) {
        Some(t) => (n(t.gs(1)), n(t.gs(2))),
        None => (0, 0),
    };
    let leap = (y % 4 == 0 && y % 100 != 0) || y % 400 == 0;
    let dim = [31, if leap { 29 } else { 28 }, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];
    if y < 1 || !(1..=12).contains(&mo) || d < 1 || d > dim[(mo - 1) as usize] || h > 23 || mi > 59 {
        return Ok(None);
    }
    Ok(Some(days(y, mo, d) * 86400 + h * 3600 + mi * 60))
}
fn same_date(mime: &str, body: &str) -> R<bool> {
    let (a, b) = match (to_utc(mime)?, to_utc(body)?) {
        (Some(a), Some(b)) => (a, b),
        _ => return Ok(false),
    };
    let d = (a - b).abs();
    if rx("(\\d{1,2}):(\\d{2})", 0).s(body) {
        return Ok(d <= 120 || (d <= 15 * 3600 && !rx("[+-]\\d{2}:?\\d{2}\\s*$|\\b(?:GMT|UTC|Z)\\b", 0).s(body)));
    }
    Ok(a.div_euclid(86400) == b.div_euclid(86400) || d <= 24 * 3600)
}
fn body_header_copy(ir: &Ir, subject: &str, fields: [&str; 4], body: &[NId]) -> R<Option<(usize, [bool; 4], bool)>> {
    let subj = flat(subject)?;
    let (mut i, mut title, mut subj_hdr, mut covered, mut bad) = (0usize, false, false, [false; 4], 0);
    while i < body.len() && i < 12 {
        let b = body[i];
        if sget(ir, b, T).as_deref() != Some("p") || ir.gtruthy(b, LIST) || ir.gtruthy(b, sym("quoted")) || ir.gtruthy(b, sym("in_cell")) {
            break;
        }
        let tx = sget(ir, b, TEXT).unwrap_or_else(|| "".into());
        let lines: Vec<&str> = tx.split('\n').filter(|x| !strip(x).is_empty()).collect();
        if lines.is_empty() {
            break;
        }
        if i == 0 && !subj.is_empty() && lines.len() == 1 && hdr_split(lines[0])?.is_none() && same_subject(lines[0], &subj)? {
            title = true;
            i += 1;
            continue;
        }
        let mut parts = vec![];
        for x in &lines {
            match hdr_split(x)? {
                Some(p) => parts.push(p),
                None => break,
            }
        }
        if parts.len() < lines.len() {
            break;
        }
        for (f, v) in parts {
            if f == "subject" {
                if !subj.is_empty() && same_subject(&v, &subj)? {
                    subj_hdr = true;
                } else {
                    bad += 1;
                }
            } else {
                let k = FIELD_OF_LABEL.iter().position(|x| *x == f).unwrap_or(0);
                let ok = !fields[k].is_empty() && if f == "date" { same_date(fields[k], &v)? } else { same_people(fields[k], &v)? };
                if ok {
                    covered[k] = true;
                } else {
                    bad += 1;
                }
            }
        }
        i += 1;
    }
    let n = covered.iter().filter(|x| **x).count();
    if i == 0 || bad > 0 || n == 0 || (!(title || subj_hdr) && n < 2) {
        return Ok(None);
    }
    Ok(Some((i, covered, title)))
}
pub fn join_header(ir: &Ir, hdr: Vec<NId>, body: Vec<NId>, subject: &str, fields: [&str; 4]) -> R<Vec<NId>> {
    let mut head_has_colon = false;
    for &b in body.iter().take(2) {
        head_has_colon |= sget(ir, b, TEXT).map_or(false, |t| t.contains(':') || t.contains('\u{ff1a}'));
    }
    let cp = if head_has_colon { body_header_copy(ir, subject, fields, &body)? } else { None };
    let (n, covered, title) = match cp {
        Some(x) => x,
        None => {
            let mut out = hdr;
            out.extend(body);
            return Ok(out);
        }
    };
    let keep: Vec<NId> = hdr[1..]
        .iter()
        .copied()
        .filter(|&h| {
            let t = sget(ir, h, TEXT).unwrap_or_else(|| "".into());
            let lab = t.split(':').next().unwrap_or("");
            !LABELS.iter().position(|l| *l == lab).map_or(false, |k| covered[k])
        })
        .collect();
    let mut out = vec![];
    if !title {
        out.push(hdr[0]);
    }
    out.extend_from_slice(&body[..n]);
    out.extend(keep);
    out.extend_from_slice(&body[n..]);
    Ok(out)
}

pub fn norm_cid(c: &str) -> R<String> {
    let c = crate::e2e::msg::unquote(strip(c));
    let c = if crate::e2e::web::utl::lower(&c)?.starts_with("cid:") { c.chars().skip(4).collect::<String>() } else { c };
    let c = strip(&c).trim_matches(|x| x == '<' || x == '>');
    crate::e2e::web::utl::lower(strip(c))
}
fn rendered_cids(ir: &Ir, blocks: &[NId]) -> R<HashSet<String>> {
    fn walk(ir: &Ir, v: &Val, out: &mut HashSet<String>, depth: u32) -> R<()> {
        if depth > 300 {
            bail!("deep");
        }
        match v {
            Val::Node(n) => {
                if matches!(ir.get(*n, T), Some(Val::Str(t)) if &**t == "figure") {
                    match ir.get(*n, SRC) {
                        Some(Val::Str(s)) if !s.is_empty() => {
                            let l = crate::e2e::web::utl::lower(s)?;
                            if l.starts_with("cid:") {
                                out.insert(norm_cid(s)?);
                            } else if !l.starts_with("att:") && !l.starts_with("data:") {
                                out.insert(format!("loc:{}", norm_cid(s)?));
                            }
                        }
                        Some(Val::Str(_)) | None | Some(Val::None) => {}
                        _ => bail!("mail-fig-src"),
                    }
                }
                for (_, x) in ir.nodes[*n as usize].items.iter() {
                    walk(ir, x, out, depth + 1)?;
                }
            }
            Val::List(l) => {
                for x in ir.list(*l) {
                    walk(ir, x, out, depth + 1)?;
                }
            }
            Val::Tuple(t) => {
                for x in t.iter() {
                    walk(ir, x, out, depth + 1)?;
                }
            }
            _ => {}
        }
        Ok(())
    }
    let mut out = HashSet::new();
    for &b in blocks {
        walk(ir, &Val::Node(b), &mut out, 0)?;
    }
    Ok(out)
}
pub fn html_cid_refs(html: Option<&str>) -> R<HashSet<String>> {
    let mut out = HashSet::new();
    let h = match html {
        Some(h) if h.as_bytes().windows(4).any(|w| w.eq_ignore_ascii_case(b"cid:")) => h,
        _ => return Ok(out),
    };
    for m in rx("<img\\b[^>]*?\\bsrc\\s*=\\s*[\\\"']?\\s*cid:([^\\\"'\\s>]+)", 2).all(h) {
        out.insert(norm_cid(&m.gs(1))?);
    }
    Ok(out)
}

pub enum Src {
    Data(Vec<u8>),
    Picture,
    Embedded(String),
}
pub struct Att {
    pub name: String,
    pub src: Src,
    pub cid: Option<String>,
    pub loc: Option<String>,
    pub mail: bool,
}
impl Att {
    fn has_data(&self) -> bool {
        matches!(&self.src, Src::Data(d) if !d.is_empty()) || matches!(self.src, Src::Picture)
    }
}
pub const IMG_EXT: &[&str] = &[".png", ".jpg", ".jpeg", ".gif", ".bmp", ".webp", ".tif", ".tiff", ".ico", ".svg"];
pub fn splitext_lower(name: &str) -> R<String> {
    let base_start = name.rfind('/').map_or(0, |i| i + 1);
    let base = &name[base_start..];
    let lead = base.len() - base.trim_start_matches('.').len();
    match base[lead..].rfind('.') {
        Some(i) => crate::e2e::web::utl::lower(&base[lead + i..]),
        None => Ok(String::new()),
    }
}
#[allow(clippy::too_many_arguments)]
pub fn attachments(ir: &mut Ir, blocks: &mut Vec<NId>, atts: Vec<Att>, depth: usize, refs: &HashSet<String>, hc: &mut Hc, chrome: &mut Vec<(String, String)>, ole: Option<&crate::docmeta2::ole::Cfb>) -> R<()> {
    let (inl, nn, asrc) = (hc.on("attinline")?, hc.on("attnoname")?, hc.on("attsrc")?);
    let rend = if inl && !atts.is_empty() { rendered_cids(ir, blocks)? } else { HashSet::new() };
    for a in atts {
        let cid = match a.cid.as_deref().filter(|c| !c.is_empty()) {
            Some(c) => Some(norm_cid(c)?),
            None => None,
        };
        if inl && a.has_data() {
            if cid.as_ref().map_or(false, |c| rend.contains(c)) || match a.loc.as_deref() { Some(l) if !l.is_empty() => rend.contains(&format!("loc:{}", norm_cid(l)?)), _ => false } {
                continue;
            }
            if cid.as_ref().map_or(false, |c| refs.contains(c)) {
                let src = if asrc { vstr(&format!("att:{}", a.name)) } else { Val::None };
                blocks.push(ir.new_node(vec![(T, vstr("figure")), (KIND, vstr("image")), (ALT, vstr("")), (SRC, src)]));
                continue;
            }
        }
        let loader = matches!(a.src, Src::Embedded(_));
        if nn && !a.has_data() && !loader {
            continue;
        }
        let st = ir.new_node(vec![]);
        blocks.push(ir.new_node(vec![(T, vstr("p")), (TEXT, vstr(&format!("첨부: {}", a.name))), (ROLE, vstr("paragraph")), (OUTLINE, Val::Int(2)), (STYLE, Val::Node(st)), (MAIL_HEAD, Val::Bool(true))]));
        if depth >= 2 || !(a.has_data() || loader) {
            continue;
        }
        let ext = splitext_lower(&a.name)?;
        if !loader && IMG_EXT.contains(&ext.as_str()) {
            let src = if asrc { vstr(&format!("att:{}", a.name)) } else { Val::None };
            blocks.push(ir.new_node(vec![(T, vstr("figure")), (KIND, vstr("image")), (ALT, vstr("")), (SRC, src)]));
            continue;
        }
        match a.src {
            Src::Embedded(st) => {
                let ole = match ole {
                    Some(o) => o,
                    None => bail!("mail-embedded"),
                };
                let sub = crate::e2e::msg::msg_result(ole, &st, hc, depth + 1, ir, chrome)?.blocks;
                walk_embedded(ir, &sub, 2, 0)?;
                blocks.extend(sub);
            }
            Src::Picture => bail!("mail-picture-src"),
            Src::Data(d) => blocks.extend(content(ir, d, &ext, depth, chrome)?),
        }
    }
    Ok(())
}
fn walk_embedded(ir: &mut Ir, blocks: &[NId], shift: i64, deep: u32) -> R<()> {
    if deep > 100 {
        bail!("deep");
    }
    for &n in blocks {
        let t = sget(ir, n, T);
        let t = t.as_deref();
        if t == Some("box") {
            if let Some(Val::List(l)) = ir.get(n, KIDS).cloned() {
                let kids = node_ids(ir.list(l).clone())?;
                walk_embedded(ir, &kids, shift, deep + 1)?;
            }
            continue;
        }
        if t != Some("p") {
            continue;
        }
        let heading = sget(ir, n, ROLE).as_deref() == Some("heading") && ir.gtruthy(n, LEVEL);
        let key = if heading { LEVEL } else { OUTLINE };
        if heading || ir.gtruthy(n, OUTLINE) {
            let o = match ir.get(n, key) {
                Some(Val::Int(i)) => *i,
                _ => bail!("att-level-type"),
            };
            if heading {
                ir.nodes[n as usize].items.retain(|e| e.0 != LEVEL);
            }
            set_key(ir, n, OUTLINE, Val::Int((o + shift).min(6)));
            if heading {
                set_key(ir, n, ROLE, vstr("paragraph"));
            }
            set_key(ir, n, MAIL_HEAD, Val::Bool(true));
        }
        let au = sym("_authlv");
        ir.nodes[n as usize].items.retain(|e| e.0 != au);
    }
    Ok(())
}
pub type Memo = (HashMap<NId, NId>, HashMap<LId, LId>);
pub fn copy_val(src: &Ir, dst: &mut Ir, v: &Val, memo: &mut Memo) -> Val {
    match v {
        Val::Node(n) => {
            if let Some(x) = memo.0.get(n) {
                return Val::Node(*x);
            }
            let items: Vec<(Sym, Val)> = src.nodes[*n as usize].items.clone();
            let id = dst.new_node(vec![]);
            memo.0.insert(*n, id);
            let new: Vec<(Sym, Val)> = items.iter().map(|(k, x)| (*k, copy_val(src, dst, x, memo))).collect();
            dst.nodes[id as usize].items = new;
            Val::Node(id)
        }
        Val::List(l) => {
            if let Some(x) = memo.1.get(l) {
                return Val::List(*x);
            }
            let items: Vec<Val> = src.lists[*l as usize].v.clone();
            let id = dst.new_list(vec![]);
            memo.1.insert(*l, id);
            let new: Vec<Val> = items.iter().map(|x| copy_val(src, dst, x, memo)).collect();
            dst.lists[id as usize].v = new;
            Val::List(id)
        }
        Val::Tuple(t) => Val::Tuple(t.iter().map(|x| copy_val(src, dst, x, memo)).collect::<Vec<_>>().into()),
        o => o.clone(),
    }
}
const KNOWN: &[&str] = &["png", "jpg", "jpeg", "tif", "tiff", "bmp", "gif", "webp", "pdf", "eml", "msg", "hwpx", "hwp", "docx", "pptx", "xlsx", "xlsm", "doc", "ppt", "xls", "hwp3", "epub", "rtf", "odt", "ods", "odp", "ott", "ots", "otp", "html", "htm", "xhtml", "md", "txt", "csv", "tsv", "image"];
fn content(ir: &mut Ir, data: Vec<u8>, ext: &str, depth: usize, chrome: &mut Vec<(String, String)>) -> R<Vec<NId>> {
    let path = format!("att{}", ext);
    let mut h2 = Hc::native(crate::e2e::pipeline::nat_pub()?, None);
    let res = crate::e2e::detect::detect_attachment(&path, &data, &mut h2);
    let fmt = match res {
        Ok(f) => f,
        Err(b) if b.0 == "content sniff of unknown extension" => match super::sniff::sniff_text(&data, h2.on("enccompare")?)? {
            Some(f) => f.to_string(),
            None => {
                let hb: Vec<u8> = data[..data.len().min(4096)].to_ascii_lowercase();
                if hb.windows(5).any(|w| w == b"<html") || hb.windows(14).any(|w| w == b"<!doctype html") {
                    "html".to_string()
                } else if ext.is_empty() {
                    "unknown".to_string()
                } else {
                    ext.trim_start_matches('.').to_string()
                }
            }
        },
        Err(b) => return Err(b),
    };
    if !KNOWN.contains(&fmt.as_str()) {
        let st = ir.new_node(vec![]);
        return Ok(vec![ir.new_node(vec![(T, vstr("p")), (TEXT, vstr("(첨부 해석 불가: UnsupportedFormat)")), (ROLE, vstr("paragraph")), (STYLE, Val::Node(st))])]);
    }
    if !matches!(fmt.as_str(), "txt" | "md" | "csv" | "eml" | "msg") {
        bail!(format!("att-unchecked-{}", fmt));
    }
    content_as(ir, data, &path, fmt, depth, 2, chrome)
}
pub fn content_as(ir: &mut Ir, data: Vec<u8>, path: &str, fmt: String, depth: usize, shift: i64, chrome: &mut Vec<(String, String)>) -> R<Vec<NId>> {
    if std::env::var("ATPARSER_ATT_INFER").map_or(false, |v| v == "0") {
        bail!("att-infer-off");
    }
    let nat = crate::e2e::pipeline::nat_pub()?;
    if fmt == "msg" {
        let mut hm = Hc::native(nat, Some(fmt));
        let sub = crate::e2e::msg::msg_file(&mut hm, data, depth + 1, ir, chrome)?;
        walk_embedded(ir, &sub.blocks, shift, 0)?;
        return Ok(sub.blocks);
    }
    let (mut air, bl, cfg_items, infer) = if fmt == "eml" {
        let ro = super::eml::read_depth(&data, depth + 1, &mut Hc::native(nat.clone(), Some("eml".to_string())))?;
        chrome.extend(ro.chrome);
        let bl = ro.blocks;
        (ro.ir, bl, vec![], false)
    } else {
        if matches!(fmt.as_str(), "pdf" | "odp") {
            bail!("att-reader-special");
        }
        let rd = match crate::e2e::readers::reader(&fmt) {
            Some(r) => r,
            None => bail!(format!("eml-attachment-{}", fmt)),
        };
        let mut hcr = Hc::native(nat.clone(), Some(fmt.clone()));
        let ucfg = UserCfg::default();
        let mut ctx = ReadCtx { path, fmt: &fmt, bytes: Some(Rc::new(data)), cfg_user: &ucfg, hc: &mut hcr, want_blocks: true, prev_fmt: None };
        let ro = rd(&mut ctx)?;
        if ro.passthrough.is_some() || ro.fmt.is_some() || ro.zip_events > 0 {
            bail!("att-reader-special");
        }
        chrome.extend(ro.chrome);
        (ro.ir, ro.blocks, ro.cfg, true)
    };
    let blocks: Vec<NId>;
    let out_ir;
    if infer {
        let mut items: Vec<(Sym, Val)> = cfg_items.iter().map(|(k, v)| (sym(k), v.clone())).collect();
        for (k, v) in [("_fmt", vstr(&fmt)), ("slides", Val::Bool(matches!(fmt.as_str(), "pptx" | "ppt" | "odp" | "xlsx" | "xls" | "ods" | "csv")))] {
            let ks = sym(k);
            match items.iter_mut().find(|e| e.0 == ks) {
                Some(e) => e.1 = v,
                None => items.push((ks, v)),
            }
        }
        let cfgn = air.new_node(items);
        let mut cx = crate::tir::api::Cx { ir: air, hc: Hc::native(nat, Some(fmt.clone())) };
        let (rb, _fl) = crate::tir::f7_infer::infer(&mut cx, bl, cfgn)?;
        blocks = node_ids(cx.ir.list(rb).clone())?;
        out_ir = cx.ir;
    } else {
        blocks = node_ids(air.list(bl).clone())?;
        out_ir = air;
    }
    let mut out_ir = out_ir;
    walk_embedded(&mut out_ir, &blocks, shift, 0)?;
    let mut memo: Memo = Default::default();
    node_ids(blocks.iter().map(|&b| copy_val(&out_ir, ir, &Val::Node(b), &mut memo)).collect())
}
pub fn set_pages(ir: &mut Ir, blocks: &[NId], hc: &mut Hc) -> R<()> {
    let p1 = hc.on("attpage1")?;
    for &n in blocks {
        if p1 {
            set_key(ir, n, PAGE, Val::Int(1));
        } else {
            ir.setdefault(n, PAGE, Val::Int(1));
        }
    }
    Ok(())
}

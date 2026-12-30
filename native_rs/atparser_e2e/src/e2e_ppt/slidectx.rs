// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use super::px::*;
use crate::bail;
use crate::pptx::core::Item;
use crate::rxp;
use crate::structure::re::Mode;
use crate::util::*;
use crate::val::*;
use std::collections::HashSet;

const BUDGET: f64 = 34.0;
const MAX_REST: usize = 400;
const S: u32 = 16;

pub(crate) const DATE: &str = r"(?<!\d)(?<!\w\w, )(?<!\w\w,)(?:19|20)\d\d(?!\d)|\d{1,2}\s*[./]\s*\d{1,2}\s*[./]\s*\d{2,4}|\d{1,2}\s*\uc6d4|(?:jan(?:uary)?|feb(?:ruary)?|mar(?:ch)?|apr(?:il)?|may|june?|july?|aug(?:ust)?|sept?(?:ember)?|oct(?:ober)?|nov(?:ember)?|dec(?:ember)?)\.?,?\s+\d|\d\s*(?:st|nd|rd|th)?\s+(?:of\s+)?(?:january|february|march|april|may|june|july|august|september|october|november|december)\b";
pub(crate) const ISSUER: &str = r"\b(?:universit\w*|college|school|institut\w*|academy|department|dept|ministry|office|agency|authority|council|commission|committee|board|bureau|division|directorate|service[s]?|government|consortium|foundation|association|society|cent(?:er|re)|laborator\w*|hospital|clinic|bank|group|team|inc|ltd|llc|gmbh|plc|corp\w*|company|conference|congress|workshop|symposium|seminar|webinar|meeting|forum|summit|course|lecture|colloquium|convention)\b|[A-Z]{2,}[\- ]?\d{2,4}[\-/]\d+|(?:\ub300\ud559\uad50|\ud559\uad50|\ubcd1\uc6d0|\uc704\uc6d0\ud68c|\ud611\ud68c|\ud559\ud68c|\uc7ac\ub2e8|\uacf5\uc0ac|\uacf5\ub2e8|\uc13c\ud130|\uc5f0\uad6c\uc18c|\uc5f0\uad6c\uc6d0|\uc8fc\uc2dd\ud68c\uc0ac|\(\uc8fc\)|[\uac00-\ud7a3]{2,}(?:\uc2dc\uccad|\ub3c4\uccad|\uad6c\uccad|\uad70\uccad|\uad50\uc721\uccad|\ubd80|\ucc98|\uacfc|\ud300|\uc2e4|\uad6d|\ubcf8\ubd80|\ud68c\uc758|\uc138\ubbf8\ub098|\uc6cc\ud06c\uc20d|\uc124\uba85\ud68c)(?=$|[\s\u00b7,|/)]))";
pub(crate) const URL: &str = r"(?:https?://|www\.|doi\b|10\.\d{4,}/)\S*";
pub(crate) const PERSON: &str = r"@\w|\w@";
const BLANK: &str = "name surname firstname lastname first last your presenter presenters speaker speakers author authors date place venue location organisation organization affiliation institution title subtitle details detail other and or of the a s email e mail position here insert click tap to add edit enter type text event company logo month year day dd mm yy yyyy xx xxx \u{c774}\u{b984} \u{c131}\u{ba85} \u{bc1c}\u{d45c}\u{c790} \u{c18c}\u{c18d} \u{b0a0}\u{c9dc} \u{c77c}\u{c790} \u{bd80}\u{c11c} \u{c9c1}\u{c704} \u{c81c}\u{baa9} \u{bd80}\u{c81c}\u{baa9} \u{bd80}\u{c81c} \u{c785}\u{b825} \u{c785}\u{b825}\u{d558}\u{c138}\u{c694} \u{b9c8}\u{c2a4}\u{d130} \u{d3b8}\u{c9d1} \u{d074}\u{b9ad}\u{d558}\u{c5ec} \u{d14d}\u{c2a4}\u{d2b8}\u{b97c} \u{c5ec}\u{ae30}\u{c5d0}";
const REF: &str = r"(?:[^\W\d_][\w'\u2019&.\- ]{1,40},? ?(?:et al\.?)?, ?\(?(?:1[5-9]|20)\d\d[a-z]?\)?\s*(?:;\s*|$)){2,}|[^\W\d_][\w'\u2019\-]+(?: [\w'\u2019&.\-]+)?, ?\(?(?:1[5-9]|20)\d\d[a-z]?\)?\s*";
pub(crate) const CAPT: &str = r"\s*(?:fig(?:ure|\.)?|image|photo|picture|source|sources|abb(?:ildung|\.)?|bild|foto|quelle|tab(?:le|\.)?|\uadf8\ub9bc|\uc0ac\uc9c4|\ud45c|\ucd9c\ucc98|\uc790\ub8cc)\b";
const SENT: &str = r"[.!?\u3002]\s*$";
const NUM: &str = r"[-\u2013\u2014\s|]*(?:slide|page|p\.|pagina|p\u00e1gina|p\u00e1g\.?|seite|folie|diapositiv[ae]|\uc2ac\ub77c\uc774\ub4dc|\ud398\uc774\uc9c0)?\s*(\d{1,3})(?:\s*(?:/|of)\s*\d{1,3})?[-\u2013\u2014\s|]*";
const FIELD: &str = r"(?:(?:slide|page|p\.|pagina|p\u00e1gina|p\u00e1g\.?|seite|folie|diapositiv[ae]|\uc2ac\ub77c\uc774\ub4dc|\ud398\uc774\uc9c0)\s*)?[<\u2039]\s*(?:#|number|\ubc88\ud638|\uc22b\uc790)\s*[>\u203a][\s|/\u00b7\-\u2013\u2014]*";
const ADDRESS: &str = r"\s*(?:https?://\S+|(?:[\w\-]+\.)+[a-z]{2,}(?:/\S*)?)\s*";

pub fn casefold(s: &str) -> R<String> {
    crate::e2e::epub::tree::casefold(s)
}
pub(crate) fn words(t: &str) -> R<Vec<String>> {
    let c: Vec<char> = t.chars().collect();
    let mut out = vec![];
    let mut i = 0;
    while i < c.len() {
        if isalnum_c(c[i]) {
            let a = i;
            while i < c.len() && isalnum_c(c[i]) {
                i += 1;
            }
            out.push(casefold(&c[a..i].iter().collect::<String>())?);
        } else {
            i += 1;
        }
    }
    Ok(out)
}
fn has_alpha(s: &str) -> bool {
    s.chars().any(crate::xtab::isalpha)
}
const HIGH: &str = "\u{2e7f}";
pub(crate) fn tok(t: &str) -> f64 {
    let c = t.chars().filter(|&x| x > '\u{2e7f}').count();
    0.65 * c as f64 + (clen(t) - c) as f64 / 3.5
}
fn find_b(rx: Rx, s: &str) -> R<Option<(usize, usize)>> {
    Ok(rx.find(s)?.map(|(a, b)| {
        let byte = |n: usize| s.char_indices().nth(n).map_or(s.len(), |x| x.0);
        (byte(a), byte(b))
    }))
}
pub(crate) fn sub_all(rx: Rx, s: &str) -> R<String> {
    let c: Vec<char> = s.chars().collect();
    let mut o = String::with_capacity(s.len());
    let mut pos = 0;
    while pos < c.len() {
        match rx.ex(&c, pos, Mode::Search)? {
            Some(m) => {
                let (a, b) = (m[0] as usize, m[1] as usize);
                if b == a {
                    bail!("empty match in sub");
                }
                o.extend(&c[pos..a]);
                pos = b;
            }
            None => break,
        }
    }
    o.extend(&c[pos.min(c.len())..]);
    Ok(o)
}
fn has_date_nourl(t: &str) -> R<bool> {
    rxp!(DATE, I).search(&sub_all(rxp!(URL, I), t)?)
}

fn good_title(t: &str) -> R<bool> {
    let w: Vec<String> = words(t)?.into_iter().filter(|x| has_alpha(x)).collect();
    Ok(w.len() >= 2 || (!w.is_empty() && clen(&w[0]) >= if w[0].chars().any(|c| c > '\u{2e7f}') { 3 } else { 6 }))
}
pub(crate) fn template(t: &str) -> R<bool> {
    let w = words(t)?;
    Ok(rxp!(r"\s*(?:\[.*\]|<.*>|\{.*\}|\u2039.*\u203a)\s*").full(t)? || (!w.is_empty() && w.iter().all(|x| BLANK.split(' ').any(|b| b == x))))
}
pub(crate) fn content_line(t: &str, title: &str) -> R<bool> {
    if rxp!(PERSON).search(t)? || template(t)? || rxp!(CAPT, I).is_match(t)? || (rxp!(REF).full(strip(t))? && !rxp!(DATE, I).search(t)?) {
        return Ok(false);
    }
    let t = sub_all(rxp!(URL, I), t)?;
    let t = strip(&t);
    let w = words(t)?;
    let date = rxp!(DATE, I).search(t)?;
    if t.ends_with(':') || t.ends_with('\u{ff1a}') || (!w.iter().any(|x| has_alpha(x)) && !date) {
        return Ok(false);
    }
    if w.len() >= 4 && w.iter().filter(|x| clen(x) == 1 && x.as_str() < HIGH).count() as f64 >= 0.6 * w.len() as f64 {
        return Ok(false);
    }
    if w.iter().filter(|x| has_alpha(x)).count() < 2 && !date && !(w.len() == 1 && clen(&w[0]) >= 4 && w[0].as_str() > HIGH) {
        return Ok(false);
    }
    let tw: HashSet<String> = words(title)?.into_iter().collect();
    let big: HashSet<String> = w.into_iter().filter(|x| clen(x) > 2 || x.as_str() > HIGH).collect();
    Ok(big.is_empty() || (big.iter().filter(|x| tw.contains(*x)).count() as f64) < 0.6 * big.len() as f64)
}
fn style_size(b: &V) -> f64 {
    gn(&sty(b), "size")
}
fn size(b: &V) -> f64 {
    let v = gn(b, "_vsize");
    if v != 0.0 {
        v
    } else {
        style_size(b)
    }
}
fn long(t: &str) -> R<bool> {
    let n = clen(t);
    let sent = rxp!(SENT).search(t)?;
    Ok(n > 200 || (n > 100 && sent) || (sent && nsplit(t) > 12))
}
fn page_of(b: &V) -> i64 {
    match b.get("page") {
        Some(V::Int(i)) => i,
        _ => 1,
    }
}

type Line = (String, V);
struct Front {
    title: String,
    ts: f64,
    rest: Vec<Line>,
}

fn front(blocks: &[V]) -> R<Option<Front>> {
    let first = match blocks.iter().filter(|b| &*b.text("t") != "break").map(page_of).min() {
        Some(p) => p,
        None => return Ok(None),
    };
    let mut title = String::new();
    let mut tb: Option<V> = None;
    let mut rest: Vec<Line> = vec![];
    let mut more: Vec<Line> = vec![];
    for b in blocks {
        let bt = b.text("t");
        if &*bt == "break" || page_of(b) != first {
            continue;
        }
        if &*bt == "figure" || &*bt == "eq" {
            if gt(b, "data") {
                return Ok(None);
            }
            continue;
        }
        if &*bt != "p" {
            return Ok(None);
        }
        let t = norm(&b.text("text"));
        if t.is_empty() || matches!(&*b.text("role"), "header" | "footer") || gt(b, "_unseen") {
            continue;
        }
        if gt(b, "slide_title") && title.is_empty() {
            let u = match find_b(rxp!(URL, I), &t)? {
                Some((a, _)) => strip(&t[..a]).to_string(),
                None => t.clone(),
            };
            let good = good_title(&u)?;
            if (good && !(&*b.text("role") == "paragraph" && long(&u)?)) || !long(&t)? {
                title = if good { u } else { t.clone() };
                tb = Some(b.clone());
                continue;
            }
        }
        if (gt(b, "list") && !gt(b, "_lone")) || long(&t)? {
            more.push((t, b.clone()));
        } else {
            rest.push((t, b.clone()));
        }
    }
    if more.iter().any(|x| gt(&x.1, "list")) || rest.iter().chain(&more).map(|x| clen(&x.0)).sum::<usize>() > MAX_REST {
        let mut any = false;
        for (t, _) in rest.iter().chain(&more) {
            if !long(t)? && (has_date_nourl(t)? || rxp!(ISSUER, I).search(t)?) {
                any = true;
                break;
            }
        }
        if !any {
            return Ok(None);
        }
    }
    let ts;
    if !title.is_empty() && good_title(&title)? {
        let mut s = size(tb.as_ref().unwrap());
        if s != 0.0 && !more.is_empty() {
            for (t, b) in &more {
                if size(b) >= s / 1.1 && long(t)? {
                    return Ok(None);
                }
            }
        }
        let mut big: Vec<Line> = vec![];
        for (t, b) in &rest {
            if s != 0.0 && size(b) >= 1.2 * s && clen(t) <= 100 && !(rxp!(SENT).search(t)? && nsplit(t) > 12) && words(t)?.iter().filter(|w| has_alpha(w)).count() >= 2 {
                big.push((t.clone(), b.clone()));
            }
        }
        if !big.is_empty() {
            let top = big.iter().map(|x| size(&x.1)).fold(f64::MIN, f64::max);
            big.retain(|x| size(&x.1) >= top - 0.5);
            let mut nr: Vec<Line> = vec![(title.clone(), tb.clone().unwrap())];
            nr.extend(rest.iter().filter(|x| !big.iter().any(|y| same(&x.1, &y.1))).cloned());
            title = big.iter().map(|x| x.0.as_str()).collect::<Vec<_>>().join(" ");
            s = top;
            rest = nr;
        }
        ts = s;
    } else if !title.is_empty() {
        let s = size(tb.as_ref().unwrap());
        let big: Vec<Line> = rest.iter().filter(|(t, b)| s != 0.0 && size(b) >= 0.85 * s && clen(t) <= 100).cloned().collect();
        if big.is_empty() {
            return Ok(None);
        }
        for x in &big {
            title.push(' ');
            title.push_str(&x.0);
        }
        rest.retain(|x| !big.iter().any(|y| same(&x.1, &y.1)));
        ts = s;
    } else {
        let (t, r) = untitled(&rest)?;
        title = t;
        rest = r;
        ts = rest.iter().map(|x| size(&x.1)).chain([0.0]).fold(f64::MIN, f64::max);
    }
    if title.is_empty() || !good_title(&title)? || template(&title)? {
        return Ok(None);
    }
    Ok(Some(Front { title, ts, rest }))
}

fn untitled(lines: &[Line]) -> R<(String, Vec<Line>)> {
    let mut ln: Vec<Line> = vec![];
    for x in lines {
        if !words(&x.0)?.is_empty() {
            ln.push(x.clone());
        }
    }
    if !(1..=8).contains(&ln.len()) {
        return Ok((String::new(), vec![]));
    }
    for (t, b) in &ln {
        if clen(t) > 200 || (rxp!(SENT).search(t)? && nsplit(t) > 6 && style_size(b) >= 10.0) {
            return Ok((String::new(), vec![]));
        }
    }
    let sz: Vec<f64> = ln.iter().map(|x| size(&x.1)).collect();
    let top = sz.iter().cloned().fold(f64::MIN, f64::max);
    let mut big: Vec<usize> = (0..sz.len()).filter(|&k| sz[k] >= top - 0.5).collect();
    let bold: Vec<usize> = big.iter().cloned().filter(|&k| gt(&sty(&ln[k].1), "bold")).collect();
    if !bold.is_empty() && bold.len() < big.len() {
        big = bold;
    }
    if big.len() == ln.len() || big.iter().enumerate().any(|(i, &k)| k != big[0] + i) {
        big.truncate(1);
    }
    let title = big.iter().map(|&k| ln[k].0.as_str()).collect::<Vec<_>>().join(" ");
    let rest = ln.iter().enumerate().filter(|(k, _)| !big.contains(k)).map(|x| x.1.clone()).collect();
    Ok((title, rest))
}

pub(crate) fn cut(t: &str, n: f64) -> String {
    if tok(t) <= n {
        return t.to_string();
    }
    let mut out = String::new();
    for w in t.split(' ') {
        if tok(&format!("{} {}", out, w)) > n {
            break;
        }
        out = strip(&format!("{} {}", out, w)).to_string();
    }
    if out.is_empty() {
        let mut t = t.to_string();
        while !t.is_empty() && tok(&t) > n {
            t.pop();
        }
        out = t;
    }
    out + "\u{2026}"
}

fn norm_key(t: &str) -> R<String> {
    casefold(&t.chars().filter(|&c| isalnum_c(c)).collect::<String>())
}

pub fn comment_text(t: &str) -> String {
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

pub fn mark(blocks: &[V], cover: bool) -> R<String> {
    let pages: HashSet<i64> = blocks.iter().filter(|b| &*b.text("t") != "break").map(page_of).collect();
    if pages.len() < 3 {
        return Ok(String::new());
    }
    let c = match front(blocks)? {
        Some(c) => c,
        None => return Ok(String::new()),
    };
    let mut lines: Vec<&str> = vec![&c.title];
    lines.extend(c.rest.iter().map(|x| x.0.as_str()));
    let title = cut(lines[0], BUDGET);
    let mut n = tok(&title);
    let mut take: Vec<usize> = vec![];
    if cover {
        let mut rest: Vec<(usize, &str)> = vec![];
        for (k, t) in lines.iter().enumerate().skip(1) {
            if !(rxp!(SENT).search(t)? && nsplit(t) > 4) && content_line(t, lines[0])? {
                rest.push((k, t));
            }
        }
        let mut when = None;
        for (k, t) in &rest {
            if has_date_nourl(t)? {
                when = Some(*k);
                break;
            }
        }
        let mut ranked: Vec<(u8, usize, &str)> = vec![];
        for &(k, t) in &rest {
            let r = if Some(k) == when { 0 } else if has_date_nourl(t)? || rxp!(ISSUER, I).search(t)? { 1 } else { 2 };
            ranked.push((r, k, t));
        }
        let face = |k: usize| (size(&c.rest[k - 1].1), gt(&sty(&c.rest[k - 1].1), "bold"));
        let alike: Vec<(f64, bool)> = ranked.iter().filter(|x| x.0 == 2).map(|x| face(x.1)).collect();
        ranked.retain(|&(r, k, _)| r < 2 || alike.iter().filter(|f| **f == face(k)).count() < 3 || (face(k).0 >= c.ts && c.ts > 0.0));
        ranked.sort_by_key(|x| (x.0, x.1));
        let mut seen: Vec<String> = vec![];
        for (_, k, t) in ranked {
            let key = norm_key(t)?;
            if !seen.contains(&key) && n + tok(t) + 1.0 <= BUDGET {
                take.push(k);
                seen.push(key);
                n += tok(t) + 1.0;
            }
        }
    }
    take.sort();
    let mut parts: Vec<&str> = vec![&title];
    parts.extend(take.iter().map(|&k| lines[k]));
    Ok(format!("<!-- document: {} -->", comment_text(&parts.join(" \u{b7} "))))
}

pub fn deck_tag(bv: &V, cfg_value: Option<V>, later: bool, hc: &mut crate::tir::hc::Hc) -> R<String> {
    if later {
        bail!("context mark written by the page merge");
    }
    let cover = match cfg_value {
        Some(v) if !v.is_none() => {
            if !v.truthy() || matches!(&v, V::Str(x) if &**x == "off") {
                return Ok(String::new());
            }
            !matches!(&v, V::Str(x) if &**x == "title")
        }
        _ => {
            if !hc.on_cfg("context_marks")? {
                return Ok(String::new());
            }
            true
        }
    };
    match bv {
        V::List(l) => mark(&l.borrow(), cover),
        _ => bail!("blocks-type"),
    }
}

fn is_head(x: &str) -> bool {
    let h = x.bytes().take_while(|&c| c == b'#').count();
    if !(1..=6).contains(&h) || x.as_bytes().get(h) != Some(&b' ') {
        return false;
    }
    let r = &x[h + 1..];
    !r.strip_suffix('\n').unwrap_or(r).contains('\n')
}

pub fn put(page_mds: Vec<(i64, String)>, tag: &str) -> Vec<(i64, String)> {
    if tag.is_empty() {
        return page_mds;
    }
    let first = page_mds.iter().find(|x| !x.1.is_empty()).map(|x| x.0);
    page_mds
        .into_iter()
        .map(|(p, m)| {
            if m.is_empty() || Some(p) == first {
                return (p, m);
            }
            let bl: Vec<&str> = m.split("\n\n").collect();
            let mut hd = Vec::with_capacity(bl.len());
            let mut deep = 0i64;
            for x in &bl {
                hd.push(deep == 0 && is_head(x));
                if x.contains("figure") {
                    deep = (deep + x.matches("<figure").count() as i64 - x.matches("</figure>").count() as i64).max(0);
                }
            }
            let mut new: Vec<&str> = vec![];
            if !hd[0] {
                new.push(tag);
            }
            for (k, x) in bl.iter().enumerate() {
                new.push(x);
                if hd[k] && !(k + 1 < bl.len() && hd[k + 1]) {
                    new.push(tag);
                }
            }
            (p, new.join("\n\n"))
        })
        .collect()
}

fn box_text(it: &Item) -> Option<(String, f64, f64)> {
    let bb = it.bb?;
    if it.kind != "text" || !(1..=2).contains(&it.bl.len()) {
        return None;
    }
    let bl = it.bl.items();
    if bl.iter().any(|b| &*b.text("t") != "p" || gt(b, "list") || gt(b, "slide_title")) {
        return None;
    }
    let t = norm(&bl.iter().map(|b| b.text("text")).collect::<Vec<_>>().join(" "));
    if (1..=120).contains(&clen(&t)) {
        Some((t, bb[0], bb[1]))
    } else {
        None
    }
}
fn places(hits: &[(i64, f64, f64)], n: usize, h: f64) -> Vec<(f64, f64)> {
    let mut out = vec![];
    let mut left: Vec<(i64, f64, f64)> = hits.to_vec();
    while !left.is_empty() {
        let (_, x, y) = left[0];
        let (near, far): (Vec<_>, Vec<_>) = left.into_iter().partition(|q| (q.1 - x).abs() <= 0.02 * h && (q.2 - y).abs() <= 0.02 * h);
        left = far;
        if near.iter().map(|q| q.0).collect::<HashSet<_>>().len() as f64 >= f64::max(3.0, n as f64 / 3.0) {
            out.push((x, y));
        }
    }
    out
}
pub struct Footers {
    texts: Vec<(String, Vec<(f64, f64)>)>,
    shifts: HashSet<i64>,
    fields: HashSet<(i64, i64)>,
}
fn num_match(t: &str) -> R<Option<i64>> {
    let c: Vec<char> = t.chars().collect();
    match rxp!(NUM, I).ex(&c, 0, Mode::Full)? {
        Some(m) => {
            let mut v = 0i64;
            for &d in &c[m[2] as usize..m[3] as usize] {
                v = v * 10 + crate::infer::decimal(d).ok_or_else(|| Bail("footer number".into()))? as i64;
            }
            Ok(Some(v))
        }
        None => Ok(None),
    }
}
fn grid(v: f64, h: f64) -> i64 {
    (v / (0.02 * h)).round_ties_even() as i64
}
pub fn footers(slides: &[Vec<Item>], h: f64) -> R<Footers> {
    let mut texts: Vec<(String, Vec<(i64, f64, f64)>)> = vec![];
    let mut nums: Vec<(i64, HashSet<i64>)> = vec![];
    let mut fld: Vec<((i64, i64), HashSet<i64>)> = vec![];
    for (k0, its) in slides.iter().enumerate() {
        let k = k0 as i64 + 1;
        for it in its {
            let (t, x, y) = match box_text(it) {
                Some(r) => r,
                None => continue,
            };
            if rxp!(FIELD, I).search(&t)? {
                let key = (grid(x, h), grid(y, h));
                match fld.iter_mut().find(|e| e.0 == key) {
                    Some(e) => {
                        e.1.insert(k);
                    }
                    None => fld.push((key, [k].into())),
                }
            }
            if let Some(v) = num_match(&t)? {
                if y >= 0.85 * h {
                    match nums.iter_mut().find(|e| e.0 == v - k) {
                        Some(e) => {
                            e.1.insert(k);
                        }
                        None => nums.push((v - k, [k].into())),
                    }
                }
            } else if y >= 0.9 * h {
                let key = norm_key(&t)?;
                if clen(&key) >= 4 && !rxp!(CAPT, I).is_match(&t)? {
                    match texts.iter_mut().find(|e| e.0 == key) {
                        Some(e) => e.1.push((k, x, y)),
                        None => texts.push((key, vec![(k, x, y)])),
                    }
                }
            }
        }
    }
    let n = slides.len();
    Ok(Footers {
        texts: texts.into_iter().map(|(t, q)| (t, places(&q, n, h))).filter(|x| !x.1.is_empty()).collect(),
        shifts: nums.into_iter().filter(|x| x.1.len() >= 3).map(|x| x.0).collect(),
        fields: fld.into_iter().filter(|x| x.1.len() >= 3).map(|x| x.0).collect(),
    })
}
pub fn is_footer(it: &Item, k: i64, h: f64, run: &Footers) -> R<bool> {
    let (t, x, y) = match box_text(it) {
        Some(r) => r,
        None => return Ok(false),
    };
    if clen(&t) <= 20 && rxp!(FIELD, I).search(&t)? {
        let r = sub_all(rxp!(FIELD, I), &t)?;
        if r.trim_matches(|c| matches!(c, ' ' | '|' | '/' | '-' | '\u{2013}' | '\u{2014}' | '\u{b7}')).is_empty() {
            return Ok(true);
        }
    }
    if let Some(v) = num_match(&t)? {
        let d = v - k;
        return Ok((d == 0 && y >= 0.9 * h) || (run.shifts.contains(&d) && y >= 0.85 * h));
    }
    if y < 0.9 * h {
        return Ok(false);
    }
    let key = norm_key(&t)?;
    Ok(run.texts.iter().find(|e| e.0 == key).map_or(false, |e| e.1.iter().any(|&(a, b)| (x - a).abs() <= 0.02 * h && (y - b).abs() <= 0.02 * h)))
}
pub fn strip_field(it: &Item, h: f64, run: &Footers) -> R<()> {
    if run.fields.is_empty() {
        return Ok(());
    }
    let (t, x, y) = match box_text(it) {
        Some(r) => r,
        None => return Ok(()),
    };
    if !rxp!(FIELD, I).search(&t)? {
        return Ok(());
    }
    let (px, py) = (grid(x, h), grid(y, h));
    if run.fields.iter().any(|&(a, b)| (px - a).abs() <= 1 && (py - b).abs() <= 1) {
        for b in it.bl.items() {
            let r = sub_all(rxp!(FIELD, I), &b.text("text"))?;
            b.set("text", s(strip(&r)));
        }
    }
    Ok(())
}

fn bx(b: &V) -> Option<[f64; 4]> {
    let v = b.get("_bx")?;
    if !v.truthy() {
        return None;
    }
    Some([nth_num(&v, 0), nth_num(&v, 1), nth_num(&v, 2), nth_num(&v, 3)])
}
fn it_of(b: &V) -> Option<i64> {
    match b.get("_it") {
        Some(V::Int(i)) => Some(i),
        _ => None,
    }
}
fn no_title(t: &V, after: &[V]) -> R<bool> {
    if rxp!(ADDRESS, I).full(&t.text("text"))? {
        return Ok(true);
    }
    let n = match after.iter().find(|b| &*b.text("t") == "p" && !blank(&b.text("text"))) {
        Some(n) => n,
        None => return Ok(false),
    };
    if gt(n, "list") || clen(&norm(&n.text("text"))) > 80 || it_of(n) == it_of(t) {
        return Ok(false);
    }
    let (p, q) = match (bx(t), bx(n)) {
        (Some(p), Some(q)) => (p, q),
        _ => return Ok(false),
    };
    let (a, b) = (sty(t), sty(n));
    let sz = |x: &V| x.get("size").and_then(|v| if v.is_none() { None } else { Some(num_of(&Some(v))) });
    Ok(sz(&a) == sz(&b) && gt(&a, "bold") == gt(&b, "bold") && f64::min((p[0] - q[0]).abs(), (p[1] - q[1]).abs()) <= 3.0)
}
fn smaller_above(b: &V, t: &V, h: f64) -> bool {
    let (x, y) = (bx(b), bx(t));
    let (sb, st) = (style_size(b), style_size(t));
    let (x, y) = match (x, y) {
        (Some(x), Some(y)) if sb != 0.0 && st != 0.0 && sb < st - 0.01 => (x, y),
        _ => return false,
    };
    gt(b, "list")
        || st >= 1.8 * sb
        || (f64::min(x[0] + x[2], y[0] + y[2]) - f64::max(x[0], y[0]) >= 0.5 * f64::min(x[2], y[2]) && (y[1] - x[1] - x[3] <= 1.2 * st || y[1] <= 0.2 * h))
}
fn passable(part: &[V], k: usize, h: f64) -> R<bool> {
    let t = &part[k];
    let top = t.get("_top").filter(|v| !v.is_none()).map(|v| num_of(&Some(v)));
    let bx_ = it_of(t);
    let mut lines = 0;
    let guess = gt(t, "implicit_title");
    if guess && no_title(t, &part[k + 1..])? {
        return Ok(false);
    }
    for b in &part[..k] {
        if &*b.text("t") == "figure" || gt(b, "chart_lbl") {
            continue;
        }
        if guess && clen(&norm_key(&b.text("text"))?) > 3 && !smaller_above(b, t, h) {
            return Ok(false);
        }
        let x = norm(&b.text("text"));
        if &*b.text("t") != "p" || gt(b, "outline") || (bx_.is_some() && it_of(b) == bx_) {
            return Ok(false);
        }
        if x.is_empty() {
            continue;
        }
        if gt(b, "list") {
            let bt = b.get("_top").filter(|v| !v.is_none()).map(|v| num_of(&Some(v)));
            match (top, bt) {
                (Some(a), Some(c)) if !(a > c + 2.0) => {}
                _ => return Ok(false),
            }
            continue;
        }
        lines += 1;
        if lines > 1 || clen(&x) > 80 || (rxp!(SENT).search(&x)? && nsplit(&x) > 6) {
            return Ok(false);
        }
    }
    Ok(true)
}
pub fn title_first(blocks: Vec<V>, h: f64) -> R<Vec<V>> {
    let mut out = Vec::with_capacity(blocks.len());
    let (mut i, n) = (0, blocks.len());
    while i < n {
        let pg = page_of(&blocks[i]);
        let mut j = i;
        while j < n && page_of(&blocks[j]) == pg {
            j += 1;
        }
        let part = &blocks[i..j];
        let k = part.iter().position(|b| gt(b, "slide_title") && matches!(b.get("outline"), Some(V::Int(1))));
        match k {
            Some(k) if k > 0 && passable(part, k, h)? => {
                out.push(part[k].clone());
                out.extend_from_slice(&part[..k]);
                out.extend_from_slice(&part[k + 1..]);
            }
            _ => out.extend_from_slice(part),
        }
        i = j;
    }
    clean(&out);
    Ok(out)
}
pub fn number_boxes(items: &[Item]) {
    for (n, it) in items.iter().enumerate() {
        let bl = it.bl.items();
        if bl.len() == 1 && gt(&bl[0], "list") {
            bl[0].set("_lone", V::Bool(true));
        }
        for b in bl {
            b.set("_it", V::Int(n as i64));
            b.set("_top", it.bb.map_or(V::None, |bb| V::Float(bb[1] / 12700.0)));
            b.set("_bx", it.bb.map_or(V::None, |bb| list(bb.iter().map(|v| V::Float(v / 12700.0)).collect())));
        }
    }
}
pub fn clean(blocks: &[V]) {
    for b in blocks {
        for k in ["_top", "_it", "_bx", "_arrow", "_body"] {
            b.pop(k);
        }
    }
}

pub(crate) fn nsplit_(s: &str) -> usize {
    nsplit(s)
}

// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use super::doc_a::*;
use super::doc_b::*;
use super::geom::*;
use super::h::*;
use super::pyre;
use super::st::*;

#[derive(PartialEq, Clone, Debug)]
pub struct Style(pub i64, pub bool, pub String, pub String);
fn vs(l: &V, k: &str) -> String {
    match l.get(k) {
        Some(V::Str(s)) => s.to_string(),
        _ => String::new(),
    }
}
pub fn style(l: &V) -> Style {
    Style(round0(l.fo("size", 0.0)), l.fo("weight", 400.0) >= 600.0, vs(l, "font"), vs(l, "color"))
}
fn body_color() -> Option<String> {
    with(|s| s.body_color.clone())
}
fn prev_tail() -> Vec<V> {
    with(|s| s.prev_tail.clone())
}
fn first_size(e: &V) -> f64 {
    e.gl("lines")[0].f("size")
}
fn light_opt(v: Option<V>) -> bool {
    match v {
        Some(V::Str(s)) => light(&s),
        _ => false,
    }
}
pub fn mkind_of_text(t: &str) -> Option<String> {
    list_marker(t).and_then(|m| marker_kind(&m))
}
fn in_elems(elems: &[V], pv: &V) -> bool {
    elems.iter().any(|x| veq(x, pv))
}

pub fn prev_sibling(elems: &[V], i: usize, e: &V, mkind: &str) -> Option<V> {
    let lo = if i >= 20 { i - 20 } else { 0 };
    let mut ctx: Vec<V> = elems[lo..i].to_vec();
    if i < 20 {
        let mut c = prev_tail();
        c.extend(ctx);
        ctx = c;
    }
    let sz = first_size(e);
    let eb = e.bx("bbox");
    for pv in ctx.iter().rev() {
        let t = ty(pv);
        if t == "table" || t == "figure" {
            continue;
        }
        if t != "text" {
            break;
        }
        let pb = pv.bx("bbox");
        if pb[3] > eb[1] + 1.0 && in_elems(elems, pv) {
            continue;
        }
        if pb[0] > eb[0] + 0.8 * sz {
            continue;
        }
        let r = role(pv);
        let mk = match pv.get("mkind") {
            Some(V::Str(s)) => Some(s.to_string()),
            Some(_) => None,
            None => mkind_of_text(strip(&lines_join(pv))),
        };
        if (r == "list item" || r == "heading") && mk.as_deref() == Some(mkind) && (pb[0] - eb[0]).abs() <= 1.5 * sz {
            return Some(pv.clone());
        }
        return None;
    }
    None
}
pub fn list_sibling_before(elems: &[V], i: usize, e: &V, mkind: &str) -> bool {
    prev_sibling(elems, i, e, mkind).map_or(false, |p| role(&p) == "list item")
}
pub fn heads_a_series(elems: &[V], i: usize, e: &V, mkind: &str) -> bool {
    if let Some(pv) = prev_sibling(elems, i, e, mkind) {
        return role(&pv) == "heading";
    }
    let lo = if i >= 3 { i - 3 } else { 0 };
    let mut ctx: Vec<V> = elems[lo..i].to_vec();
    if i < 3 {
        let pt = prev_tail();
        let s = if pt.len() > 3 { pt.len() - 3 } else { 0 };
        let mut c = pt[s..].to_vec();
        c.extend(ctx);
        ctx = c;
    }
    for q in ctx.iter().rev() {
        if ty(q) != "text" {
            continue;
        }
        return role(q) == "heading" && q.bx("bbox")[0] <= e.bx("bbox")[0] + 0.5 * first_size(e);
    }
    false
}
pub fn lines_same_style(a: &V, b: &V) -> bool {
    style(&a.gl("lines")[0]) == style(&b.gl("lines")[0])
}
pub fn fragment_children(elems: &[V], i: usize, e: &V) -> bool {
    let sz = first_size(e);
    let mut kids = vec![];
    for x in &elems[i + 1..] {
        if ty(x) != "text" {
            break;
        }
        if x.bx("bbox")[0] < e.bx("bbox")[0] + 0.5 * sz {
            break;
        }
        kids.push(x.clone());
    }
    if kids.len() < (if hc("pdffragkids") { 1 } else { 2 }) {
        return false;
    }
    for x in &kids {
        let t = strip(&lines_join(x)).to_string();
        if x.gl("lines").len() != 1 || sent_end(&t) || clen(&t) > 40 {
            return false;
        }
    }
    true
}
pub fn marker_is_initial(mk: &str) -> bool {
    if mk.is_empty() {
        return false;
    }
    let c0 = mk.chars().next().unwrap();
    if is_bullet_char(c0) {
        return true;
    }
    if let Some(m) = pyre::m_groups(r"^\(?(\d+)", mk) {
        return dec_int(m[1].as_ref().unwrap()) == 1;
    }
    if c0 == '①' || c0 == '⑴' || c0 == '㉮' || c0 == '㈀' {
        return true;
    }
    pyre::is_match(r"^\(?(가|a|A|Ⅰ|ⅰ|i|I)(?![가-힣a-zA-Z])", mk)
}
pub fn label_with_children(elems: &[V], i: usize, e: &V, text: &str, mk: &str) -> bool {
    if e.gl("lines").len() != 1 || clen(text) > 40 || marker_kind(mk).is_none() {
        return false;
    }
    let mkk = marker_kind(mk).unwrap();
    let paren = mkk.ends_with(')');
    if ["bullet", "circ", "pnum", "phan", "plat"].iter().any(|p| mkk.starts_with(p)) {
        return false;
    }
    if paren && !heads_a_series(elems, i, e, &mkk) {
        return false;
    }
    let body = csl(text, clen(mk) as i64, None);
    if body.chars().any(|c| ":;,".contains(c)) || sent_end(text) || rstrip(&body).ends_with('.') {
        return false;
    }
    let sz = first_size(e);
    let eb = e.bx("bbox");
    if mkk == "num." && hc("pdfrestart1") {
        let is_h = |x: &V| ty(x) == "text" && role(x) == "heading";
        let from = if i > 40 { i - 40 } else { 0 };
        let mut ph = elems[from..i].iter().rev().find(|x| is_h(x)).cloned();
        if ph.is_none() && i < 20 {
            ph = with(|s| s.prev_tail.iter().rev().find(|x| is_h(x)).cloned());
        }
        if let Some(ph) = ph {
            let hi = ph.get("hinfo").unwrap_or(V::None);
            let knk = if hi.is_dict() { nk_of(&hi) } else { None };
            if matches!(knk.as_deref(), Some("d1") | Some("d2") | Some("d3")) {
                let hs = hi.fo("size", 0.0);
                let hw = ph.gl("lines").iter().map(|l| l.fo("weight", 400.0)).fold(f64::NEG_INFINITY, pmax);
                if hs >= sz + 0.8 || hw >= e.gl("lines")[0].fo("weight", 400.0) + 150.0 {
                    return false;
                }
            }
        }
    }
    let mut nxt: Option<V> = None;
    for j in i + 1..std::cmp::min(elems.len(), i + 4) {
        let x = &elems[j];
        let t = ty(x);
        if t != "text" {
            if t == "table" || t == "figure" || t == "box" {
                return false;
            }
            continue;
        }
        if x.bx("bbox")[1] < eb[3] - 1.0 {
            continue;
        }
        nxt = Some(x.clone());
        break;
    }
    let pv = prev_sibling(elems, i, e, &mkk);
    let Some(nxt) = nxt else {
        return i == elems.len() - 1 && pv.as_ref().map_or(false, |p| role(p) == "heading");
    };
    let nm = list_marker(strip(&lines_join(&nxt)));
    let Some(nm) = nm else { return false };
    if marker_kind(&nm) == marker_kind(mk) || !marker_is_initial(&nm) {
        return false;
    }
    if nxt.bx("bbox")[0] < eb[0] + 0.5 * sz {
        return false;
    }
    if (paren || hc("pdffragkids")) && lines_same_style(e, &nxt) && fragment_children(elems, i, e) {
        return false;
    }
    if is_bullet_char(nm.chars().next().unwrap()) && lines_same_style(e, &nxt) {
        return false;
    }
    for j in i + 1..std::cmp::min(elems.len(), i + 14) {
        let x = &elems[j];
        if ty(x) != "text" || x.bx("bbox")[1] < eb[3] - 1.0 {
            continue;
        }
        let xt = strip(&lines_join(x)).to_string();
        let xm = list_marker(&xt);
        if role(x) == "heading" || xm.is_none() || marker_kind(xm.as_ref().unwrap()) != marker_kind(mk) || (x.bx("bbox")[0] - eb[0]).abs() > 0.5 * sz {
            continue;
        }
        if sent_end(&xt) || x.gl("lines").len() > 1 || clen(&xt) as i64 - clen(xm.as_ref().unwrap()) as i64 > 40 {
            return false;
        }
    }
    if let Some(p) = &pv {
        if role(p) != "heading" {
            return false;
        }
    }
    let lo = if i >= 6 { i - 6 } else { 0 };
    let mut ctx: Vec<V> = elems[lo..i].to_vec();
    if i < 6 {
        let pt = prev_tail();
        let s = if pt.len() > 6 { pt.len() - 6 } else { 0 };
        let mut c = pt[s..].to_vec();
        c.extend(ctx);
        ctx = c;
    }
    for pv in ctx.iter().rev() {
        if ty(pv) != "text" {
            continue;
        }
        let pb = pv.bx("bbox");
        if pb[1] < eb[3] - 1.0 && pb[3] > eb[1] {
            continue;
        }
        if role(pv) == "list item" && pb[0] < eb[0] - 0.5 * sz {
            return false;
        }
        break;
    }
    true
}

fn max_size(lines: &[V]) -> V {
    let mut best = lines[0].g("size");
    for l in lines {
        if num(&l.g("size")) > num(&best) {
            best = l.g("size");
        }
    }
    best
}
fn unit_note(t: &str) -> bool {
    pyre::is_match(r"^\s*[\(\[<＜]?\s*단\s*위\s*[:：]", t)
}
pub fn numbered_title(elems: &[V], i: usize, e: &V, body_size: f64, body_weight: f64, page_body: Option<f64>) -> Option<V> {
    let lines = e.gl("lines");
    let text = strip(&lines_join(e)).to_string();
    let mk = list_marker(&text);
    let nk = numbering_kind(&text);
    let Some(mk) = mk else { return None };
    if is_bullet_char(mk.chars().next().unwrap()) || lines.len() > 2 || clen(&text) > 60 || sent_end(&text) {
        return None;
    }
    let mut body_size = body_size;
    if let Some(pb) = page_body {
        if pb != 0.0 {
            body_size = pb;
        }
    }
    let mkk = marker_kind(&mk);
    let eb = e.bx("bbox");
    let nkv = |opt: Option<String>| opt.map_or(V::None, |s| st(&s));
    if label_with_children(elems, i, e, &text, &mk) {
        let mk_s = mkk.clone().unwrap();
        let nkx = if mk_s.ends_with(')') { None } else { Some(nk.map(|s| s.to_string()).unwrap_or(mk_s)) };
        return Some(dd(vec![("size", max_size(&lines)), ("bold", V::Bool(lines[0].fo("weight", 400.0) >= 600.0)), ("nk", nkv(nkx))]));
    }
    let mut q = i as i64 - 1;
    let lo = std::cmp::max(-1, i as i64 - 7);
    while q > lo {
        let pe = &elems[q as usize];
        q -= 1;
        if ty(pe) != "text" {
            continue;
        }
        let r = role(pe);
        if r == "heading" {
            break;
        }
        if r == "list item" && matches!(pe.get("mkind"), Some(V::Str(s)) if Some(s.to_string()) == mkk) {
            return None;
        }
        if r == "list item" {
            break;
        }
    }
    if list_sibling_before(elems, i, e, mkk.as_deref().unwrap_or("")) {
        return None;
    }
    let mut nxt: Option<V> = None;
    let mut j = i;
    let mut jj = i + 1;
    let jend = std::cmp::min(elems.len(), i + 7);
    while jj < jend {
        j = jj;
        let x = &elems[jj];
        jj += 1;
        if ty(x) == "text" {
            if x.bx("bbox")[1] < eb[3] - 1.0 {
                continue;
            }
            if hc("pdfunit") && x.gl("lines").len() == 1 && unit_note(&x.gl("lines")[0].st("text")) {
                continue;
            }
            nxt = Some(x.clone());
            break;
        }
        let t = ty(x);
        if t == "table" || t == "figure" || t == "box" {
            if x.bx("bbox")[3] <= eb[1] {
                continue;
            }
            break;
        }
    }
    let mut chip = false;
    if let Some(n) = &nxt {
        if light_opt(n.gl("lines")[0].get("color")) {
            nxt = None;
            chip = true;
        }
    }
    let nk_s = nk.map(|s| s.to_string());
    let bc = body_color();
    let has_bc = bc.as_ref().map_or(false, |b| !b.is_empty());
    let mk_after = csl(&text, clen(&mk) as i64, None);
    let Some(nxt) = nxt else {
        let l0 = &lines[0];
        let right = elems.iter().filter(|x| ["text", "table", "box", "figure"].contains(&ty(x).as_str())).map(|x| x.bx("bbox")[2]).fold(f64::NEG_INFINITY, pmax);
        let mkk_s = mkk.clone().unwrap();
        let last = i == elems.len() - 1
            && lines.len() == 1
            && !mk_after.chars().any(|c| ":.,;".contains(c))
            && !["circ", "pnum", "phan", "plat"].iter().any(|p| mkk_s.starts_with(p))
            && (eb[2] <= eb[0] + 0.8 * (right - eb[0]) || l0.fo("size", 0.0) >= body_size * 1.1);
        let jtype = ty(&elems[std::cmp::min(j, elems.len() - 1)]);
        if (j > i || i == elems.len() - 1)
            && (last || chip || jtype == "table" || jtype == "figure" || jtype == "box")
            && (l0.fo("weight", 400.0) >= body_weight + 150.0
                || l0.fo("size", 0.0) >= body_size * 1.1
                || (has_bc && vs(l0, "color") != *bc.as_ref().unwrap() && l0.fo("size", 0.0) >= body_size)
                || (i + 1 < elems.len() && jtype == "table" && lines.len() == 1 && clen(&text) <= 24 && !mk_after.chars().any(|c| ":.,;".contains(c))))
        {
            return Some(dd(vec![("size", max_size(&lines)), ("bold", V::Bool(l0.fo("weight", 400.0) >= 600.0)), ("nk", nkv(Some(nk_s.unwrap_or(mkk_s))))]));
        }
        return None;
    };
    let nl0 = nxt.gl("lines")[0].clone();
    let nt = nl0.st("text").to_string();
    if mkind_of_text(&nt) == mkk {
        return None;
    }
    let (s0, s1) = (style(&lines[0]), style(&nl0));
    let mut chain = false;
    let m0 = pyre::m_groups(r"^\(?(\d+)", &text);
    if let Some(m0) = &m0 {
        if s0 == s1 && has_bc && s0.3 != *bc.as_ref().unwrap() && s0.0 >= round0(body_size) {
            chain = pyre::is_match(&format!(r"^\(?{}\s*[-.]\s*\d", m0[1].as_ref().unwrap()), &nt);
        }
    }
    if !chain && (s0 == s1 || s0.0 < s1.0) {
        return None;
    }
    if s0.0 == s1.0 && s0.1 == s1.1 && s0.2 == s1.2 && has_bc && s0.3 == *bc.as_ref().unwrap() {
        return None;
    }
    let accent = has_bc && s0.3 != *bc.as_ref().unwrap() && s1.3 == *bc.as_ref().unwrap() && s0.0 >= s1.0;
    if clen(&lines_join(&nxt)) < clen(&text) && !accent && !chain {
        return None;
    }
    Some(dd(vec![("size", max_size(&lines)), ("bold", V::Bool(s0.1)), ("nk", nkv(Some(nk_s.unwrap_or(mkk.unwrap()))))]))
}

pub fn leads_content(elems: &[V], i: usize, e: &V, after: &[V]) -> bool {
    let n = texts_len(&e.gl("lines"));
    let mut seq: Vec<V> = elems[std::cmp::min(i + 1, elems.len())..std::cmp::min(i + 3, elems.len())].to_vec();
    let eb = e.bx("bbox");
    if seq.len() < 2 {
        let h = eb[3] - eb[1];
        let need = 2 - seq.len();
        for x in after.iter().take(need) {
            let xb = x.bx("bbox");
            if 0.0 <= xb[1] - eb[3] && xb[1] - eb[3] <= 2.0 * h + 1.0 {
                seq.push(x.clone());
            }
        }
    }
    for (jj, x) in seq.iter().enumerate() {
        let t = ty(x);
        if t == "table" || t == "figure" || t == "box" {
            return true;
        }
        if t == "text" {
            if x.bx("bbox")[1] < eb[3] - 1.0 {
                continue;
            }
            let m = texts_len(&x.gl("lines"));
            if m as f64 >= 1.5 * n as f64 || x.gl("lines").len() >= 2 {
                return true;
            }
            return jj + 1 < seq.len() && ["table", "figure", "box"].contains(&ty(&seq[jj + 1]).as_str());
        }
    }
    false
}
pub fn beside_value(elems: &[V], i: usize, e: &V) -> bool {
    let n = texts_len(&e.gl("lines"));
    let b = e.bx("bbox");
    for j in (if i >= 2 { i - 2 } else { 0 })..std::cmp::min(elems.len(), i + 3) {
        let x = &elems[j];
        let t = ty(x);
        if j == i || !(t == "text" || t == "box") {
            continue;
        }
        let xb = x.bx("bbox");
        if xb[0] >= b[2] && pmin(b[3], xb[3]) - pmax(b[1], xb[1]) > 0.5 * (b[3] - b[1]) {
            let m = if t == "text" { texts_len(&x.gl("lines")) } else { 99 };
            if m >= n {
                return true;
            }
        }
    }
    false
}
pub fn field_row(elems: &[V], i: usize, e: &V) -> bool {
    let b = e.bx("bbox");
    let mut vals = vec![];
    for j in (if i >= 3 { i - 3 } else { 0 })..std::cmp::min(elems.len(), i + 4) {
        let x = &elems[j];
        if j == i || ty(x) != "text" {
            continue;
        }
        let xb = x.bx("bbox");
        if xb[0] >= b[2] && pmin(b[3], xb[3]) - pmax(b[1], xb[1]) > 0.5 * (b[3] - b[1]) {
            vals.push(x.clone());
        }
    }
    if vals.is_empty() || !vals.iter().all(|x| x.gl("lines").len() == 1 && clen(strip(&x.gl("lines")[0].st("text"))) <= 25) {
        return false;
    }
    clen(strip(&lines_join(e))) <= vals.iter().map(|x| clen(strip(&x.gl("lines")[0].st("text")))).max().unwrap()
}
pub fn colour_run(elems: &[V], i: usize, e: &V) -> bool {
    let col = e.gl("lines")[0].get("color");
    let eb = e.bx("bbox");
    for j in [i as i64 - 1, i as i64 + 1] {
        if 0 <= j && (j as usize) < elems.len() {
            let x = &elems[j as usize];
            if ty(x) == "text" && x.tr("lines") {
                let xl = x.gl("lines");
                let xb = x.bx("bbox");
                let c2 = xl[0].get("color");
                let same = match (&col, &c2) {
                    (None, None) => true,
                    (Some(a), Some(b)) => veq(a, b),
                    (None, Some(V::None)) | (Some(V::None), None) => true,
                    _ => false,
                };
                if same
                    && !(xb[1] < eb[3] - 1.0 && xb[3] > eb[1] + 1.0)
                    && (xl.len() >= 2 || texts_len(&xl) > 50 || pmin((xb[1] - eb[3]).abs(), (eb[1] - xb[3]).abs()) <= eb[3] - eb[1])
                {
                    return true;
                }
            }
        }
    }
    false
}
pub fn is_first_marker(mk: Option<&str>) -> bool {
    let s = pyre::sub(r"[^\w①-⓿㈀-㋿Ⅰ-ⅿ]", "", mk.unwrap_or(""));
    let c = csl(&s, 0, Some(1));
    if c.is_empty() {
        return true;
    }
    let ch = c.chars().next().unwrap();
    "1aA가ㄱⅠⅰ①⑴".contains(ch) || !(isalnum(ch) || ('\u{2460}'..='\u{32ff}').contains(&ch))
}
fn nl_count(x: &V) -> usize {
    if ty(x) == "text" {
        return match x.get("lines") { Some(l) => l.ll(), None => 0 };
    }
    match x.get("kids") {
        Some(k) => k.seq().iter().filter(|k| ty(k) == "text" || ty(k) == "box").map(nl_count).sum(),
        None => 0,
    }
}
pub fn tab_label(elems: &[V], i: usize, e: &V, after: &[V]) -> bool {
    let b = e.bx("bbox");
    let h = b[3] - b[1];
    let w = b[2] - b[0];
    let u: V = if i + 1 < elems.len() {
        elems[i + 1].clone()
    } else if !after.is_empty() {
        after[0].clone()
    } else {
        return false;
    };
    let ut = ty(&u);
    if !(ut == "box" || ut == "text") || !u.tr("bbox") {
        return false;
    }
    let ub = u.bx("bbox");
    if ub[1] < b[1] - 0.5 * h || ub[1] > b[3] + 1.5 * h {
        return false;
    }
    if (ub[0] - b[0]).abs() > 1.5 * h && !(ut == "text" && ub[0] > b[0]) {
        return false;
    }
    if ub[0] > b[2] {
        return false;
    }
    if (ub[2] - ub[0]) < 1.25 * w + 3.0 * h {
        return false;
    }
    nl_count(&u) >= 4 || (ut == "text" && i + 2 < elems.len() && ty(&elems[i + 2]) == "text" && nl_count(&u) + nl_count(&elems[i + 2]) >= 4)
}
pub fn on_tab(frame: Option<Bb>, i: usize, e: &V) -> bool {
    let Some(frame) = frame else { return false };
    if i != 0 || e.gl("lines").len() != 1 {
        return false;
    }
    let b = e.bx("bbox");
    let h = b[3] - b[1];
    (b[1] - frame[1]).abs() <= 0.35 * h && b[0] <= frame[0] + 3.0 * h
}
pub fn scoped_label(elems: &[V], i: usize, e: &V, body_size: f64, body_bold: f64, page_body: Option<f64>, before: Option<&V>) -> bool {
    if i + 1 >= elems.len() || !["box", "text"].contains(&ty(&elems[i + 1]).as_str()) {
        return false;
    }
    let u = &elems[i + 1];
    let eb = e.bx("bbox");
    let ub = u.bx("bbox");
    if ub[1] < eb[3] - 1.0 && ub[0] >= eb[2] {
        return false;
    }
    let pv: Option<V> = if i > 0 { Some(elems[i - 1].clone()) } else { before.cloned() };
    if let Some(pv) = &pv {
        let pl = match pv.get("lines") { Some(l) => l.ll(), None => 0 };
        let pb = pv.bx("bbox");
        if ty(pv) == "text" && pl <= 2 && 0.0 <= eb[1] - pb[3] && eb[1] - pb[3] <= 4.0 * (eb[3] - eb[1]) {
            let nz = |t: &str| pyre::sub(r"[\s\W_]+", "", t);
            let lt = nz(&lines_join(e));
            if !lt.is_empty() && nz(&lines_join(pv)).contains(&lt) {
                return false;
            }
        }
    }
    if nl_count(u) < 4 {
        return false;
    }
    let mut k = i + 2;
    let mut u0 = String::new();
    if ty(u) == "text" && u.tr("lines") {
        u0 = u.gl("lines")[0].st("text").to_string();
    } else if ty(u) == "box" {
        let t: Vec<V> = u.get("kids").map_or(vec![], |k| k.seq()).into_iter().filter(|x| ty(x) == "text" && x.tr("lines")).collect();
        u0 = if t.is_empty() { String::new() } else { t[0].gl("lines")[0].st("text").to_string() };
    }
    let mut uk: Vec<Option<String>> = if list_marker(&u0).is_some() { vec![mkind_of_text(&u0)] } else { vec![] };
    let mut own = |x: &V, uk: &mut Vec<Option<String>>| -> bool {
        let mk = list_marker(&x.gl("lines")[0].st("text"));
        let mkd = mk.as_ref().and_then(|m| marker_kind(m));
        if uk.contains(&mkd) || is_first_marker(mk.as_deref()) {
            if !uk.contains(&mkd) {
                uk.push(mkd);
            }
            return true;
        }
        false
    };
    while k < elems.len()
        && ty(&elems[k]) == "text"
        && elems[k].tr("lines")
        && list_marker(&elems[k].gl("lines")[0].st("text")).is_some()
        && elems[k].bx("bbox")[0] >= eb[0] - 1.0
        && own(&elems[k], &mut uk)
        && heading_candidate(&elems[k], body_size, body_bold, page_body).is_none()
    {
        k += 1;
    }
    if k >= elems.len() {
        return true;
    }
    let n = &elems[k];
    if ty(n) != "text" {
        return true;
    }
    if !n.tr("lines") {
        return true;
    }
    let nlines = n.gl("lines");
    if nlines.len() == 1 && list_marker(&nlines[0].st("text")).is_none() && n.bx("bbox")[0] >= eb[0] - 1.0 {
        return true;
    }
    let c = nlines[0].get("color");
    if let Some(V::Str(cs)) = &c {
        if !cs.is_empty() && light(cs) && nlines.len() == 1 {
            return true;
        }
    }
    heading_candidate(n, body_size, body_bold, page_body).is_some() || numbered_title(elems, k, n, body_size, body_bold, page_body).is_some()
}

pub fn join_toc_rows(elems: &V) {
    let mut i = 1;
    while i < elems.ll() {
        let s = elems.seq();
        let (e, p) = (s[i].clone(), s[i - 1].clone());
        if ty(&e) == "box" {
            join_toc_rows(&e.g("kids"));
        }
        if ty(&e) == "text" && ty(&p) == "text" && e.tr("toc") && p.tr("toc") && e.gl("lines").len() == 1 && p.gl("lines").len() == 1 {
            let el0 = e.gl("lines")[0].clone();
            let pl0 = p.gl("lines")[0].clone();
            let (eb, pb) = (e.bx("bbox"), p.bx("bbox"));
            if pyre::is_match(r"^\d{1,4}$", strip(&el0.st("text"))) && !pyre::is_match(r"^\d{1,4}$", strip(&pl0.st("text"))) && pmin(eb[3], pb[3]) - pmax(eb[1], pb[1]) > 0.5 * (eb[3] - eb[1]) {
                let nt = format!("{}  {}", rstrip(&pl0.st("text")), strip(&el0.st("text")));
                let ub = union_all(&[pl0.bx("bbox"), el0.bx("bbox")]).unwrap();
                let nl = pl0.with(vec![("text", st(&nt)), ("bbox", bbt(ub))]);
                p.setk("lines", list(vec![nl]));
                p.setk("bbox", bbt(union_all(&[pb, eb]).unwrap()));
                list_del(elems, i);
                continue;
            }
        }
        i += 1;
    }
}
pub fn mark_bands(elems: &[V]) {
    let mut flat: Vec<V> = vec![];
    for x in elems {
        let mut x = x.clone();
        if ty(&x) == "box" && x.get("kids").map_or(0, |k| k.ll()) == 1 {
            x = x.gl("kids")[0].clone();
        }
        if ty(&x) == "text" && x.gl("lines").len() == 1 && clen(strip(&x.gl("lines")[0].st("text"))) <= 20 {
            flat.push(x);
        }
    }
    for e in &flat {
        let a = e.bx("bbox");
        let s = style(&e.gl("lines")[0]);
        let mut n = 0;
        for x in &flat {
            if x.ptr_eq(e) {
                continue;
            }
            let b = x.bx("bbox");
            if pmin(a[3], b[3]) - pmax(a[1], b[1]) >= 0.7 * pmin(a[3] - a[1], b[3] - b[1]) && style(&x.gl("lines")[0]) == s {
                n += 1;
            }
        }
        if n >= 2 {
            e.setk("band", V::Bool(true));
        }
    }
}
const VAL_WORDS: &str = "january february march april may june july august september october november december jan feb mar apr jun jul aug sep sept oct nov dec monday tuesday wednesday thursday friday saturday sunday mon tue tues wed thu thur thurs fri sat sun st nd rd th at to and m bn k mn million billion thousand trillion pct percent per cent";
pub fn r162_value_line(text: &str) -> bool {
    if !pyre::is_search(r"\d", text) {
        return false;
    }
    let toks = pyre::findall(r"[^\W\d_]+", &lower(text));
    toks.iter().all(|t| split_ws(VAL_WORDS).contains(&t.as_str())) && clen(text) <= 60
}
pub fn r162_filter(elems: &[V], i: usize, e: &V, info: &V, body_size: f64, body_bold: f64, page_body: Option<f64>, after: &[V]) -> Option<V> {
    let lines = e.gl("lines");
    let text = strip(&lines_join(e)).to_string();
    let size = lines.iter().map(|l| l.f("size")).fold(f64::NEG_INFINITY, pmax);
    if hc("pdfvalueline") && r162_value_line(&text) {
        return None;
    }
    if info.tr("accent") || info.tr("itlabel") || info.tr("nk") || e.tr("band") {
        return Some(info.clone());
    }
    if info.tr("fb") || !info.tr("bold") || numbering_kind(&text).is_some() {
        return Some(info.clone());
    }
    if hc("pdfsmallbold") && lines.len() == 1 && size < 0.95 * body_size {
        return None;
    }
    if hc("pdfleadbold") && lines.len() == 1 && size < 1.12 * body_size && clen(&text) <= 70 && !leads_content(elems, i, e, after) {
        let nx = elems.get(i + 1);
        let ok = match nx {
            Some(nx) => ty(nx) == "text" && nx.bx("bbox")[1] >= e.bx("bbox")[3] - 1.0 && heading_candidate(nx, body_size, body_bold, page_body).is_some(),
            None => false,
        };
        if !ok {
            return None;
        }
    }
    Some(info.clone())
}
pub fn r165_flat(elems: &[V], out: &mut Vec<V>) {
    for e in elems {
        if ty(e) == "box" {
            r165_flat(&e.gl("kids"), out);
        } else {
            out.push(e.clone());
        }
    }
}
fn hinfo(e: &V) -> V {
    match e.get("hinfo") {
        Some(h) if h.truthy() => h,
        _ => dd(vec![]),
    }
}
pub fn r165_label_cluster(elems: &[V], cands: &mut Cands, body_size: f64, page_body: Option<f64>) {
    let mut flat = vec![];
    r165_flat(elems, &mut flat);
    let mut groups: Vec<((i64, bool), Vec<V>)> = vec![];
    for k in 0..flat.len() {
        let e = &flat[k];
        if ty(e) != "text" || role(e) != "heading" || e.gl("lines").len() != 1 {
            continue;
        }
        let h = hinfo(e);
        if h.tr("nk") || h.tr("accent") || h.tr("tab") || h.tr("itlabel") || e.tr("band") {
            continue;
        }
        let l0 = e.gl("lines")[0].clone();
        let t = strip(&l0.st("text")).to_string();
        if numbering_kind(&t).is_some() || clen(&t) > 60 || t.chars().any(wide) || t.is_empty() || "□■○●◆◇▶▷※ㅇ-•".contains(t.chars().next().unwrap()) {
            continue;
        }
        let n = clen(&t);
        let mut lead = false;
        let mut soft = false;
        let eb = e.bx("bbox");
        for x in flat.iter().skip(k + 1).take(3) {
            let xt = ty(x);
            if xt == "table" || xt == "figure" {
                lead = true;
                soft = hc("pdflabelbody") && xt == "figure";
                break;
            }
            if xt != "text" {
                continue;
            }
            if x.bx("bbox")[1] < eb[3] - 1.0 {
                continue;
            }
            let xl = x.gl("lines");
            let m = texts_len(&xl);
            let xrole = role(x);
            let a_cond = hc("pdflabelform") && xrole != "heading" && l0.f("size") >= 1.05 * xl[0].f("size");
            let e_cond = xrole == "heading" && hinfo(x).fo("size", 0.0) < h.fo("size", 0.0) - 0.4;
            lead = a_cond || m as f64 >= 1.5 * n as f64 || xl.len() >= 2 || list_marker(&xl[0].st("text")).is_some() || e_cond;
            if lead && hc("pdflabelbody") && !a_cond && xrole != "heading" && list_marker(&xl[0].st("text")).is_none() && m < 60 && xl.len() <= 3 {
                if hc("pdflabelindent") && x.bx("bbox")[0] >= eb[0] + 2.0 * l0.f("size") && l0.fo("weight", 400.0) >= 600.0 && xl[0].fo("weight", 400.0) < 600.0 {
                    break;
                }
                soft = true;
            }
            break;
        }
        let pbv = match page_body { Some(p) if p != 0.0 => p, _ => if body_size != 0.0 { body_size } else { 0.0 } };
        if lead && !(soft && !l0.tr("italic") && l0.f("size") <= 1.03 * pbv) {
            continue;
        }
        let key = (round0(l0.f("size") * 2.0), l0.fo("weight", 400.0) >= 600.0);
        match groups.iter_mut().find(|g| g.0 == key) {
            Some(g) => g.1.push(e.clone()),
            None => groups.push((key, vec![e.clone()])),
        }
    }
    for (_, g) in &groups {
        if g.len() >= 3 {
            for e in g {
                e.setk("role", st("paragraph"));
                e.pop("hinfo");
                cands.retain(|c| !c.0.ptr_eq(e));
            }
        }
    }
}
pub fn r176_axis(elems: &[V], cands: &mut Cands) {
    let mut flat = vec![];
    r165_flat(elems, &mut flat);
    for k in 0..flat.len() {
        let e = &flat[k];
        if ty(e) != "text" || role(e) != "heading" || e.gl("lines").len() != 1 {
            continue;
        }
        let h = hinfo(e);
        if h.tr("nk") || h.tr("accent") || h.tr("tab") || h.tr("itlabel") || e.tr("band") {
            continue;
        }
        let t = strip(&e.gl("lines")[0].st("text")).to_string();
        if numbering_kind(&t).is_some() || clen(&t) > 40 || pyre::is_search(r"\d", &t) {
            continue;
        }
        let mut hit = false;
        for x in flat.iter().skip(k + 1).take(3) {
            if ty(x) != "text" {
                break;
            }
            let xt = lines_join(x);
            let toks = split_ws(&xt);
            if toks.len() >= 3 && toks.iter().all(|w| pyre::is_match(r"^[-−+]?\$?\d+(?:[.,]\d+)*%?$", w)) {
                hit = true;
                break;
            }
            if !(x.gl("lines").len() == 1 && toks.len() <= 4) {
                break;
            }
        }
        if hit {
            e.setk("role", st("paragraph"));
            e.pop("hinfo");
            cands.retain(|c| !c.0.ptr_eq(e));
        }
    }
}
pub fn r165_capsub(elems: &[V], i: usize, e: &V, _body_size: f64) -> Option<V> {
    let el = e.gl("lines");
    if el.len() != 1 || i + 1 >= elems.len() {
        return None;
    }
    let l = &el[0];
    let t = strip(&l.st("text")).to_string();
    let letters = t.chars().filter(|c| isalpha(*c)).count();
    if !(3 <= clen(&t) && clen(&t) <= 40 && split_ws(&t).len() <= 5 && letters >= 3 && t == upper(&t) && !pyre::is_search(r"\d|[.:;!?,]$", &t)) {
        return None;
    }
    let wt = l.fo("weight", 400.0);
    if wt < 600.0 || numbering_kind(&t).is_some() || list_marker(&t).is_some() {
        return None;
    }
    let nx = &elems[i + 1];
    let (eb, nb) = (e.bx("bbox"), nx.bx("bbox"));
    if ty(nx) != "text" || nb[1] < eb[3] - 1.0 || nb[1] - eb[3] > 1.5 * l.f("size") {
        return None;
    }
    let nxl = nx.gl("lines");
    let nl = &nxl[0];
    if nl.fo("weight", 400.0) >= wt || l.f("size") < 0.5 * nl.f("size") || (nb[0] - eb[0]).abs() > 0.5 * l.f("size") {
        return None;
    }
    let nt = strip(&nxl.iter().map(|x| x.st("text").to_string()).collect::<Vec<_>>().join(" ")).to_string();
    if !(nxl.len() >= 2 || clen(&nt) >= 25 || list_marker(&nt).is_some()) {
        return None;
    }
    Some(dd(vec![("size", l.g("size")), ("bold", V::Bool(true)), ("nk", V::None)]))
}
const R168: &str = "❍❏❐❒▣◽◾";
pub fn r168_glyph_parent(elems: &[V], i: usize, e: &V) -> bool {
    let el = e.gl("lines");
    let t0 = el[0].st("text");
    if strip(&csl(strip(&t0), 1, None)).is_empty() {
        return false;
    }
    let g = t0.chars().next().unwrap();
    let pg = char::from_u32(0xF0F0 + R168.chars().position(|c| c == g).unwrap() as u32).unwrap();
    let sz = el.iter().map(|l| l.f("size")).fold(f64::NEG_INFINITY, pmax);
    let eb = e.bx("bbox");
    for j in i + 1..std::cmp::min(elems.len(), i + 4) {
        let n = &elems[j];
        if ty(n) != "text" {
            continue;
        }
        let nt = n.gl("lines")[0].st("text");
        if nt.chars().next() == Some(g) {
            return true;
        }
        if list_marker(&nt).is_some() && n.bx("bbox")[0] >= eb[0] + 0.4 * sz {
            return true;
        }
        break;
    }
    let mut j = i as i64 - 1;
    while j > std::cmp::max(-1, i as i64 - 4) {
        let p = &elems[j as usize];
        j -= 1;
        if ty(p) != "text" {
            continue;
        }
        let c0 = p.gl("lines")[0].st("text").chars().next();
        if c0 == Some(g) || c0 == Some(pg) {
            return true;
        }
        break;
    }
    false
}

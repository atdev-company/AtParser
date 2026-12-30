// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use super::dom::*;
use super::pyx::*;
use crate::util::{is_space, py_int, strip, Bail, R};
use std::collections::HashSet;

pub enum Outcome {
    Done,
    Raised,
}
enum TE {
    Exc,
    Bail(Bail),
}
impl From<Bail> for TE {
    fn from(b: Bail) -> TE {
        TE::Bail(b)
    }
}
type TR<T> = Result<T, TE>;

static TITLE_RE: Pat = Pat("^\\W*(?:(?:detailed|condensed|brief|short|full|abridged|complete)\\s+)?(?:table\\s+of\\s+contents|contents|목\\s*차|차\\s*례|目\\s*次|目\\s*录|目\\s*錄)\\W*$", 2);
static ROMAN_RE: Pat = Pat("^(?:[ivxlcdm]{1,8}|[IVXLCDM]{1,8})$", 0);
static HDR_CELL: Pat = Pat("^\\W*(?:page|pages|p|pg|pp|쪽|면|페이지|頁|页|seite)\\.?\\W*$", 2);
static NUMBERED: Pat = Pat("^\\s*(\\d{1,3}(?:\\.\\d{1,3}){0,4})(?:[.)]|\\s)\\s*\\S", 0);
static ALPHA4: Pat = Pat("[A-Za-z]{4,}", 0);
static ARAB_FULL: Pat = Pat("\\d{1,4}(?:\\s*[-–]\\s*\\d{1,4})?", 0);
static P1: Pat = Pat("^(.*?)(\\s*(?:\\.{3,}|…+|·{3,}|(?:\\.\\s){3,}|_{3,}|‥+|⋯+|-{4,}|∙{3,}|•{3,})\\s*)(\\d{1,4}(?:\\s*[-–]\\s*\\d{1,4})?|[ivxlcdm]{1,8}|[IVXLCDM]{1,8})\\s*$", 16);
static P2: Pat = Pat("^(.*?)[\\s\u{a0}\u{2003}\u{3000}\u{2002}\u{2007}\u{2008}.…·_\\-–]*(\\d{1,4}(?:\\s*[-–]\\s*\\d{1,4})?|[ivxlcdmIVXLCDM]{1,8})\\s*$", 16);
static P3: Pat = Pat("^(.*?\\S)(?:[\u{a0}\u{2003}\u{3000}\u{2002}\u{2007}\u{2008}]{2,}|\\t+|[\u{a0}\u{2003}\u{3000}\u{2002}\u{2007}\u{2008}]\\s+[\u{a0}\u{2003}\u{3000}\u{2002}\u{2007}\u{2008}])\\s*(\\d{1,4}(?:\\s*[-–]\\s*\\d{1,4})?)\\s*$", 16);
static RX14: Pat = Pat("^(.{0,24}?)\\s+(\\S+)\\s*$", 0);
static RX15: Pat = Pat("\\d", 0);
static RX16: Pat = Pat("[.!?。]\\s*$", 0);
static RX17: Pat = Pat("\\d+", 0);
static RX18: Pat = Pat("^[(\\[（].*[)\\]）]$", 0);
static RX13: Pat = Pat("(?:^|[\\s_-])(?:mso)?(?:toc|level|lvl|lev|depth|indent|ind|entry|item|contents?)[-_]?(\\d)(?:$|\\s)", 0);
static CSSL_SEL: Pat = Pat("(?:[a-z0-9]+)?(?:\\.[\\w-]+)?", 0);
static LEN_PX: Pat = Pat("^\\s*(-?[\\d.]+)\\s*(px|pt|em|rem|ex|ch|in|cm|mm|%)?\\s*$", 0);
static PX_MARGIN: Pat = Pat("(?<![-\\w])margin\\s*:\\s*([^;]+)", 0);
static PX_MARGIN_LEFT: Pat = Pat("(?<![-\\w])margin-left\\s*:", 0);
static PX_ML: Pat = Pat("(?<![-\\w])margin-left\\s*:\\s*([^;]+)", 0);
static PX_PL: Pat = Pat("(?<![-\\w])padding-left\\s*:\\s*([^;]+)", 0);
static PX_MIS: Pat = Pat("(?<![-\\w])margin-inline-start\\s*:\\s*([^;]+)", 0);
static PX_PIS: Pat = Pat("(?<![-\\w])padding-inline-start\\s*:\\s*([^;]+)", 0);
static PX_TI: Pat = Pat("(?<![-\\w])text-indent\\s*:\\s*([^;]+)", 0);

const BLOCKS: &[&str] = &["p", "div", "ul", "ol", "li", "table", "tr", "section", "nav", "article", "aside", "blockquote", "dl", "dt", "dd", "pre", "figure", "header", "footer", "hr", "h1", "h2", "h3", "h4", "h5", "h6"];
const HEADS: &[&str] = &["h1", "h2", "h3", "h4", "h5", "h6"];
const SP2: &str = "\u{a0}\u{2003}\u{3000}\u{2002}\u{2007}\u{2008}";

fn txt(d: &Dom, el: Id) -> String {
    d.itertext(el)
}
fn txt_lt(d: &Dom, el: Id, n: usize) -> String {
    let mut parts: Vec<&str> = Vec::new();
    let mut len = 0usize;
    fn rec<'a>(d: &'a Dom, e: Id, parts: &mut Vec<&'a str>, len: &mut usize, n: usize) {
        let nd = &d.n[e as usize];
        if *len >= n { return; }
        if let Some(t) = &nd.text { *len += t.chars().count(); parts.push(t); }
        let mut c = nd.first;
        while c != NIL && *len < n {
            if d.is_elem(c) { rec(d, c, parts, len, n); }
            if let Some(t) = &d.n[c as usize].tail { *len += t.chars().count(); parts.push(t); }
            c = d.n[c as usize].next;
        }
    }
    rec(d, el, &mut parts, &mut len, n);
    parts.concat()
}
fn norm(s: &str) -> String {
    strip(&collapse_ws(&s.replace('\u{a0}', " "))).to_string()
}
fn is_toc_container(d: &Dom, el: Id) -> bool {
    let a = d.get(el, "epub:type");
    let c = d.get(el, "role");
    if a.is_none() && c.is_none() {
        return false;
    }
    let v = format!("{}  {}", a.unwrap_or(""), c.unwrap_or("")).to_lowercase();
    let has = split_ws(&v).any(|x| x == "toc" || x == "doc-toc");
    has && matches!(d.tag(el), "section" | "div" | "aside" | "article" | "ol" | "ul")
}
fn has_block(d: &Dom, el: Id) -> bool {
    d.has_desc_tag(el, BLOCKS)
}

trait DomMut {
    fn unlink(&mut self, el: Id);
    fn remove(&mut self, el: Id);
    fn insert_before(&mut self, anchor: Id, new: Id);
    fn move_append(&mut self, p: Id, c: Id);
    fn set_text(&mut self, el: Id, s: String);
    fn set_tail(&mut self, el: Id, s: String);
    fn text_of(&self, el: Id) -> &str;
    fn tail_of(&self, el: Id) -> &str;
    fn nchildren(&self, el: Id) -> usize;
}
impl DomMut for Dom {
    fn unlink(&mut self, el: Id) {
        let (p, pr, nx) = {
            let n = &self.n[el as usize];
            (n.parent, n.prev, n.next)
        };
        if p == NIL {
            return;
        }
        if pr != NIL {
            self.n[pr as usize].next = nx;
        } else {
            self.n[p as usize].first = nx;
        }
        if nx != NIL {
            self.n[nx as usize].prev = pr;
        } else {
            self.n[p as usize].last = pr;
        }
        let e = &mut self.n[el as usize];
        e.parent = NIL;
        e.prev = NIL;
        e.next = NIL;
    }
    fn remove(&mut self, el: Id) {
        self.unlink(el);
    }
    fn insert_before(&mut self, anchor: Id, new: Id) {
        self.unlink(new);
        let p = self.n[anchor as usize].parent;
        let pr = self.n[anchor as usize].prev;
        self.n[new as usize].parent = p;
        self.n[new as usize].prev = pr;
        self.n[new as usize].next = anchor;
        self.n[anchor as usize].prev = new;
        if pr != NIL {
            self.n[pr as usize].next = new;
        } else {
            self.n[p as usize].first = new;
        }
    }
    fn move_append(&mut self, p: Id, c: Id) {
        self.unlink(c);
        self.append(p, c);
    }
    fn set_text(&mut self, el: Id, s: String) {
        self.n[el as usize].text = Some(s);
    }
    fn set_tail(&mut self, el: Id, s: String) {
        self.n[el as usize].tail = Some(s);
    }
    fn text_of(&self, el: Id) -> &str {
        self.n[el as usize].text.as_deref().unwrap_or("")
    }
    fn tail_of(&self, el: Id) -> &str {
        self.n[el as usize].tail.as_deref().unwrap_or("")
    }
    fn nchildren(&self, el: Id) -> usize {
        self.children(el).count()
    }
}
fn move_tail(d: &mut Dom, el: Id, par: Id) {
    let tail = d.tail_of(el).to_string();
    let prev = d.n[el as usize].prev;
    if prev != NIL {
        let t = format!("{}{}", d.tail_of(prev), tail);
        d.set_tail(prev, t);
    } else {
        let t = format!("{}{}", d.text_of(par), tail);
        d.set_text(par, t);
    }
}

#[derive(Clone, Default)]
struct Row {
    el: Id,
    kind: u8,
    depth: i64,
    title: String,
    page: Option<String>,
    paged: bool,
    level: i64,
    cells: Vec<Id>,
    hdr: bool,
    src_list: Option<Id>,
}
const K_LI: u8 = 0;
const K_TR: u8 = 1;
const K_P: u8 = 2;

type Slot = (Id, bool, String);

fn slots(d: &Dom, el: Id) -> Vec<Slot> {
    let mut out = Vec::new();
    fn rec(d: &Dom, e: Id, out: &mut Vec<Slot>) {
        out.push((e, true, d.text_of(e).to_string()));
        let mut c = d.n[e as usize].first;
        while c != NIL {
            if d.is_elem(c) {
                rec(d, c, out);
            }
            out.push((c, false, d.tail_of(c).to_string()));
            c = d.n[c as usize].next;
        }
    }
    rec(d, el, &mut out);
    out
}

fn is_arab(s: &str) -> R<bool> {
    is_full(&ARAB_FULL, s)
}
fn is_roman_page(s: &str) -> R<bool> {
    Ok(is_match(&ROMAN_RE, s)? && !is_full(&ALPHA4, s)?)
}

fn split_page(d: &Dom, el: Id) -> R<(usize, Option<String>, bool, Vec<Slot>)> {
    let sl = slots(d, el);
    let mut skip: HashSet<Id> = HashSet::new();
    for sub in d.descendants(el) {
        if d.is_elem(sub) && matches!(d.tag(sub), "ul" | "ol") {
            skip.insert(sub);
        }
    }
    let keep: Vec<Slot> = if !skip.is_empty() {
        let inside = |o: Id, is_text: bool| -> bool {
            let mut n = if is_text { Some(o) } else { d.parent(o) };
            while let Some(x) = n {
                if x == el {
                    break;
                }
                if skip.contains(&x) {
                    return true;
                }
                n = d.parent(x);
            }
            false
        };
        sl.into_iter().filter(|(o, t, _)| !(inside(*o, *t) || (!*t && skip.contains(o)))).collect()
    } else {
        sl
    };
    let full: String = keep.iter().map(|s| s.2.as_str()).collect();
    let f = crate::util::rstrip(&full).to_string();
    if strip(&f).is_empty() {
        return Ok((0, None, false, keep));
    }
    let nz: Vec<&Slot> = keep.iter().filter(|s| !strip(&s.2).is_empty()).collect();
    let mut own = false;
    if nz.len() >= 2 && nz[nz.len() - 1].1 && nz[nz.len() - 1].0 != el {
        let last = strip(&nz[nz.len() - 1].2).to_string();
        if is_arab(&last)? || is_roman_page(&last)? {
            own = true;
        }
    }
    if let Some(m) = match_(&P1, &f)? {
        let pn = m.group(3).unwrap();
        let isd = !pn.is_empty() && pn.chars().all(|c| c.is_ascii_digit());
        if isd || is_arab(&pn)? || is_match(&ROMAN_RE, &pn)? {
            let t = crate::util::rstrip(&m.group(1).unwrap()).to_string();
            if !t.is_empty() {
                return Ok((char_len(&t), Some(pn), true, keep));
            }
        }
    }
    if own {
        if let Some(m) = match_(&P2, &f)? {
            let t = m.group(1).unwrap();
            if !strip(&t).is_empty() {
                return Ok((char_len(crate::util::rstrip(&t)), Some(m.group(2).unwrap()), true, keep));
            }
        }
    }
    if let Some(m) = match_(&P3, &f)? {
        let t = m.group(1).unwrap();
        return Ok((char_len(crate::util::rstrip(&t)), Some(m.group(2).unwrap()), true, keep));
    }
    Ok((char_len(&f), None, false, keep))
}

fn trim(d: &mut Dom, keep: &[Slot], n: usize) {
    let mut pos = 0usize;
    for (o, is_text, s) in keep {
        let l = char_len(s);
        let new: String = if pos >= n {
            String::new()
        } else if pos + l <= n {
            s.clone()
        } else {
            s.chars().take(n - pos).collect()
        };
        pos += l;
        if &new != s {
            if *is_text {
                d.set_text(*o, new);
            } else {
                d.set_tail(*o, new);
            }
        }
    }
    for (o, is_text, _) in keep.iter().rev() {
        let cur = if *is_text { d.text_of(*o).to_string() } else { d.tail_of(*o).to_string() };
        if !cur.is_empty() && !strip(&cur).is_empty() {
            let ns = crate::util::rstrip(&cur).to_string();
            if *is_text {
                d.set_text(*o, ns);
            } else {
                d.set_tail(*o, ns);
            }
            break;
        }
    }
}

fn drop_empty(d: &mut Dom, row_el: Id) {
    let subs = d.descendants(row_el);
    for sub in subs {
        if !d.is_elem(sub) || !matches!(d.tag(sub), "span" | "a" | "b" | "i" | "em" | "strong" | "small" | "u" | "sup" | "sub" | "font") {
            continue;
        }
        if !txt(d, sub).is_empty() {
            continue;
        }
        if d.iter_tags(sub, &["img", "svg", "image", "object"]).len() > 0 {
            continue;
        }
        let par = match d.parent(sub) {
            Some(p) => p,
            None => continue,
        };
        move_tail(d, sub, par);
        d.remove(sub);
    }
}

fn len_px(x: &str) -> TR<Option<f64>> {
    let m = match match_(&LEN_PX, x)? {
        Some(m) => m,
        None => return Ok(None),
    };
    let g = m.group(1).unwrap();
    let v = match pyfloat_digits(&g) {
        Ok(v) => v,
        Err(e) => {
            return if e.0.contains("ValueError") { Err(TE::Exc) } else { Err(TE::Bail(e)) };
        }
    };
    let u = m.group(2).unwrap_or_else(|| "px".to_string());
    if u == "%" {
        return Ok(Some(v * 4.0));
    }
    let f = match u.as_str() {
        "px" => 1.0,
        "pt" => 1.333,
        "em" | "rem" => 16.0,
        "ex" | "ch" => 8.0,
        "in" => 96.0,
        "cm" => 37.8,
        "mm" => 3.78,
        _ => 1.0,
    };
    Ok(Some(v * f))
}
fn px_of(body: &str) -> TR<Option<f64>> {
    let mut tot: Option<f64> = None;
    for p in [&PX_ML, &PX_PL, &PX_MIS, &PX_PIS, &PX_TI] {
        if let Some(m) = search(p, body)? {
            if let Some(v) = len_px(&m.group(1).unwrap())? {
                tot = Some(tot.unwrap_or(0.0) + v);
            }
        }
    }
    if let Some(m) = search(&PX_MARGIN, body)? {
        if search(&PX_MARGIN_LEFT, body)?.is_none() {
            let g = m.group(1).unwrap();
            let parts: Vec<&str> = split_ws(&g).collect();
            let k = match parts.len() {
                1 => Some(0),
                2 | 3 => Some(1),
                4 => Some(3),
                _ => None,
            };
            if let Some(k) = k {
                if let Some(v) = len_px(parts[k])? {
                    tot = Some(tot.unwrap_or(0.0) + v);
                }
            }
        }
    }
    Ok(tot)
}
thread_local! {
    static CSSL: std::cell::RefCell<Vec<(String, std::rc::Rc<std::collections::HashMap<String, f64>>)>> = std::cell::RefCell::new(Vec::new());
}
fn css_levels(css_text: &str) -> TR<std::rc::Rc<std::collections::HashMap<String, f64>>> {
    if let Some(r) = CSSL.with(|c| c.borrow().iter().find(|e| e.0 == css_text).map(|e| e.1.clone())) {
        return Ok(r);
    }
    let r = std::rc::Rc::new(css_levels0(css_text)?);
    CSSL.with(|c| {
        let mut c = c.borrow_mut();
        if c.len() > 256 { c.clear(); }
        c.push((css_text.to_string(), r.clone()));
    });
    Ok(r)
}
fn css_levels0(css_text: &str) -> TR<std::collections::HashMap<String, f64>> {
    let mut out = std::collections::HashMap::new();
    let txt = super::css::strip_comments_pub(css_text);
    for (sel, body) in super::css::rules_pub(&txt) {
        if let Some(v) = px_of(body)? {
            for one in sel.split(',') {
                let one = strip(one);
                if !one.is_empty() && is_full(&CSSL_SEL, one)? {
                    out.insert(one.to_string(), v);
                }
            }
        }
    }
    Ok(out)
}
fn own_px(d: &Dom, el: Id, cssmap: &std::collections::HashMap<String, f64>) -> TR<Option<f64>> {
    let mut v: Option<f64> = None;
    if let Some(c) = d.get(el, "class") {
        for cls in split_ws(c) {
            for key in [format!(".{}", cls), format!("{}.{}", d.tag(el), cls)] {
                if let Some(x) = cssmap.get(&key) {
                    v = Some(*x);
                }
            }
        }
    }
    if let Some(st) = px_of(d.get(el, "style").unwrap_or(""))? {
        v = Some(st);
    }
    if v.is_none() {
        if let Some(x) = cssmap.get(d.tag(el)) {
            v = Some(*x);
        }
    }
    Ok(v)
}
fn class_level(d: &Dom, el: Id) -> R<Option<i64>> {
    let c = d.get(el, "class").unwrap_or("").to_lowercase();
    match search(&RX13, &c)? {
        Some(m) => Ok(py_int(&m.group(1).unwrap())?),
        None => Ok(None),
    }
}
fn round_half_even(x: f64) -> i64 {
    let r = x.round();
    if (x - x.trunc()).abs() == 0.5 {
        let t = x.trunc();
        if (t as i64) % 2 == 0 { t as i64 } else { (t + x.signum()) as i64 }
    } else {
        r as i64
    }
}

struct State {
    stop: bool,
}

fn flatten(d: &Dom, els: &[Id], rows: &mut Vec<Row>, st: &mut State, depth: i64) {
    for &el in els {
        if st.stop {
            return;
        }
        if !d.is_elem(el) {
            continue;
        }
        let tag = d.tag(el).to_string();
        let tag = tag.as_str();
        if tag == "ul" || tag == "ol" {
            for li in d.children(el).collect::<Vec<_>>() {
                if !d.is_elem(li) {
                    continue;
                }
                if d.tag(li) == "li" {
                    rows.push(Row { el: li, kind: K_LI, depth, src_list: Some(el), ..Default::default() });
                    for sub in d.children(li).collect::<Vec<_>>() {
                        if d.is_elem(sub) && matches!(d.tag(sub), "ul" | "ol") {
                            flatten(d, &[sub], rows, st, depth + 1);
                        }
                    }
                } else if matches!(d.tag(li), "ul" | "ol") {
                    flatten(d, &[li], rows, st, depth + 1);
                }
            }
        } else if tag == "table" {
            for tr in d.iter_tags(el, &["tr"]) {
                rows.push(Row { el: tr, kind: K_TR, depth, ..Default::default() });
            }
        } else if HEADS.contains(&tag) {
            if rows.iter().any(|r| !strip(&txt(d, r.el)).is_empty()) {
                st.stop = true;
                return;
            }
        } else if matches!(tag, "p" | "dd" | "dt" | "li") || (tag == "div" && !has_block(d, el)) {
            if strip(&txt(d, el)).is_empty() && d.iter_tags(el, &["img", "svg"]).is_empty() {
                continue;
            }
            rows.push(Row { el, kind: K_P, depth, ..Default::default() });
        } else if matches!(tag, "div" | "section" | "nav" | "article" | "aside" | "header") && strip(d.text_of(el)).is_empty() {
            let kids: Vec<Id> = d.children(el).collect();
            flatten(d, &kids, rows, st, depth);
        } else if matches!(tag, "hr" | "br" | "a" | "span") && strip(&txt(d, el)).is_empty() {
            continue;
        } else {
            st.stop = true;
            return;
        }
    }
}

fn parse_row(d: &Dom, r: &mut Row) -> R<()> {
    let el = r.el;
    if r.kind == K_TR {
        let cells: Vec<Id> = d.children(el).filter(|c| d.is_elem(*c) && matches!(d.tag(*c), "td" | "th")).collect();
        r.cells = cells.clone();
        let texts: Vec<String> = cells.iter().map(|c| norm(&txt(d, *c))).collect();
        let nonempty: Vec<&String> = texts.iter().filter(|t| !t.is_empty()).collect();
        if nonempty.is_empty() {
            r.title = String::new();
            return Ok(());
        }
        let mut allhdr = true;
        for t in &nonempty {
            if !is_match(&HDR_CELL, t)? {
                allhdr = false;
                break;
            }
        }
        if !cells.is_empty() && (cells.len() >= 2 || nonempty.len() == 1) && allhdr {
            r.hdr = true;
            return Ok(());
        }
        if cells.len() >= 2 {
            let mut all_ok = true;
            for (c, t) in cells.iter().zip(texts.iter()) {
                if !(d.tag(*c) == "th" || t.is_empty() || is_match(&HDR_CELL, t)?) {
                    all_ok = false;
                    break;
                }
            }
            let mut any_h = false;
            for t in &texts {
                if is_match(&HDR_CELL, t)? {
                    any_h = true;
                    break;
                }
            }
            if (all_ok && any_h) || is_match(&HDR_CELL, texts.last().unwrap())? {
                r.hdr = true;
                return Ok(());
            }
        }
        let last = texts.last().unwrap().clone();
        let join = |v: &[String]| -> String { v.iter().filter(|t| !t.is_empty()).cloned().collect::<Vec<_>>().join(" ") };
        if cells.len() >= 2 && !last.is_empty() && (is_arab(&last)? || is_roman_page(&last)?) {
            r.page = Some(last);
            r.paged = true;
            r.title = join(&texts[..texts.len() - 1]);
        } else if cells.len() >= 2 && last.is_empty() && !texts[1..].iter().any(|t| !t.is_empty()) {
            r.title = join(&texts);
        } else {
            r.title = join(&texts);
            r.paged = false;
        }
        return Ok(());
    }
    let (n, pg, ok, keep) = split_page(d, el)?;
    let full: String = keep.iter().map(|s| s.2.as_str()).collect();
    let nf = norm(&full);
    let hm = match_(&RX14, &nf)?;
    if !ok && is_match(&HDR_CELL, &nf)? {
        r.hdr = true;
        return Ok(());
    }
    if let Some(m) = &hm {
        if is_match(&HDR_CELL, &m.group(2).unwrap())? && !is_search(&RX15, &m.group(1).unwrap())? && !ok {
            r.hdr = true;
            return Ok(());
        }
    }
    r.title = if ok { norm(&full.chars().take(n).collect::<String>()) } else { nf };
    r.page = pg;
    r.paged = ok;
    Ok(())
}

fn depth_of_number(t: &str) -> R<Option<i64>> {
    Ok(match match_(&NUMBERED, t)? {
        Some(m) => Some(m.group(1).unwrap().matches('.').count() as i64),
        None => None,
    })
}

fn levels(d: &Dom, rows: &mut Vec<Row>, cssmap: &std::collections::HashMap<String, f64>, mode_src: bool) -> TR<()> {
    if mode_src {
        for r in rows.iter_mut() {
            r.level = r.depth;
        }
        return Ok(());
    }
    let mut px: Vec<Option<f64>> = Vec::new();
    for r in rows.iter() {
        let mut v = own_px(d, r.el, cssmap)?;
        if v.is_none() && r.kind == K_TR && !r.cells.is_empty() {
            v = own_px(d, r.cells[0], cssmap)?;
        }
        px.push(v);
    }
    let keyv = |v: &Option<f64>| round_half_even(v.unwrap_or(0.0) / 6.0);
    let mut steps: Vec<i64> = px.iter().map(|v| keyv(v)).collect();
    steps.sort();
    steps.dedup();
    if steps.len() >= 2 {
        for (r, v) in rows.iter_mut().zip(px.iter()) {
            r.level = steps.iter().position(|x| *x == keyv(v)).unwrap() as i64;
        }
        return Ok(());
    }
    let mut cl: Vec<Option<i64>> = Vec::new();
    for r in rows.iter() {
        cl.push(class_level(d, r.el)?);
    }
    let mut cs: Vec<i64> = cl.iter().flatten().copied().collect();
    cs.sort();
    cs.dedup();
    if cs.len() >= 2 && cl.iter().filter(|c| c.is_some()).count() as f64 >= 0.8 * rows.len() as f64 {
        for (r, c) in rows.iter_mut().zip(cl.iter()) {
            r.level = match c {
                Some(c) => cs.iter().position(|x| x == c).unwrap() as i64,
                None => 0,
            };
        }
        return Ok(());
    }
    let mut nd: Vec<Option<i64>> = Vec::new();
    for r in rows.iter() {
        nd.push(depth_of_number(&r.title)?);
    }
    let mut ds: Vec<i64> = nd.iter().flatten().copied().collect();
    ds.sort();
    ds.dedup();
    if ds.len() >= 2 && nd.iter().filter(|c| c.is_some()).count() as f64 >= 0.6 * rows.len() as f64 {
        for (r, dd) in rows.iter_mut().zip(nd.iter()) {
            r.level = dd.unwrap_or(0);
        }
        return Ok(());
    }
    let heads: Vec<usize> = rows.iter().enumerate().filter(|(_, r)| !r.paged && !r.title.is_empty()).map(|(i, _)| i).collect();
    if heads.len() >= 2 && heads.len() * 3 <= rows.len() && heads.iter().all(|&i| i + 1 < rows.len() && rows[i + 1].paged) {
        let mut seen = false;
        for r in rows.iter_mut() {
            if !r.paged && !r.title.is_empty() {
                r.level = 0;
                seen = true;
            } else {
                r.level = if seen { 1 } else { 0 };
            }
        }
    } else {
        for r in rows.iter_mut() {
            r.level = 0;
        }
    }
    Ok(())
}

fn sentence(t: &str) -> R<bool> {
    Ok(is_search(&RX16, t)? && split_ws(t).count() >= 8)
}

fn monotonic(rows: &[Row]) -> R<bool> {
    let mut nums: Vec<i64> = Vec::new();
    for r in rows {
        if r.paged {
            if let Some(p) = &r.page {
                if let Some(c0) = p.chars().next() {
                    if crate::unitab::is_digit_char(c0) || crate::unitab::is_nd(c0) {
                        return Err(Bail("epub: exotic digit page".into()));
                    }
                    if c0.is_ascii_digit() {
                        let m = match_(&RX17, p)?.unwrap();
                        nums.push(py_int(&m.group(0).unwrap())?.unwrap_or(0));
                    }
                }
            }
        }
    }
    let npaged = rows.iter().filter(|r| r.paged).count();
    if nums.len() < 3 {
        return Ok(nums.len() == npaged);
    }
    let ok = nums.windows(2).filter(|w| w[1] >= w[0]).count();
    Ok(ok as f64 >= 0.75 * (nums.len() - 1) as f64)
}

fn cleanup(d: &mut Dom, mut el: Id) {
    loop {
        let tg = d.tag(el).to_string();
        if tg == "body" || tg == "html" {
            break;
        }
        let par = match d.parent(el) {
            Some(p) => p,
            None => break,
        };
        if d.is_elem(el) && BLOCKS.contains(&tg.as_str()) && strip(&txt(d, el)).is_empty() && d.iter_tags(el, &["img", "svg", "image", "object", "hr"]).is_empty() {
            move_tail(d, el, par);
            d.remove(el);
            el = par;
        } else {
            break;
        }
    }
}

fn rewrite(d: &mut Dom, rows: &mut Vec<Row>, first_el: Id, src_in_place: bool) -> R<()> {
    for i in 0..rows.len() {
        if rows[i].hdr {
            continue;
        }
        if rows[i].kind == K_TR {
            if rows[i].paged && !rows[i].cells.is_empty() {
                let last = *rows[i].cells.last().unwrap();
                d.remove(last);
                rows[i].cells.pop();
            }
            continue;
        }
        if rows[i].paged {
            let (n, _pg, _ok, keep) = split_page(d, rows[i].el)?;
            trim(d, &keep, n);
            drop_empty(d, rows[i].el);
        }
    }
    if src_in_place {
        for r in rows.iter() {
            if r.kind == K_LI {
                d.set_attr(r.el, "data-atparser-toc", "1");
            }
        }
        return Ok(());
    }
    let ul = d.alloc(Kind::Elem, "ul".to_string());
    let mut stack: Vec<Id> = vec![ul];
    let items: Vec<usize> = (0..rows.len()).filter(|&i| !rows[i].hdr && !rows[i].title.is_empty()).collect();
    let mut prev: i64 = -1;
    for i in items {
        let r = rows[i].clone();
        let mut lv = r.level.max(0).min(prev + 1);
        lv = lv.max(0);
        prev = lv;
        while stack.len() as i64 > lv + 1 {
            stack.pop();
        }
        let li = d.alloc(Kind::Elem, "li".to_string());
        d.append(*stack.last().unwrap(), li);
        d.set_attr(li, "data-atparser-toc", "1");
        if r.kind == K_TR {
            let cs: Vec<Id> = r.cells.iter().copied().filter(|c| !norm(&txt(d, *c)).is_empty()).collect();
            let mut first = true;
            for c in cs {
                if !first {
                    let last = d.n[li as usize].last;
                    if last != NIL {
                        let t = format!("{} ", d.tail_of(last));
                        d.set_tail(last, t);
                    } else {
                        let t = format!("{} ", d.text_of(li));
                        d.set_text(li, t);
                    }
                }
                first = false;
                if !d.text_of(c).is_empty() {
                    let ct = d.text_of(c).to_string();
                    let last = d.n[li as usize].last;
                    if last != NIL {
                        let t = format!("{}{}", d.tail_of(last), ct);
                        d.set_tail(last, t);
                    } else {
                        let t = format!("{}{}", d.text_of(li), ct);
                        d.set_text(li, t);
                    }
                }
                let kids: Vec<Id> = d.children(c).collect();
                for ch in kids {
                    d.move_append(li, ch);
                }
            }
        } else {
            if !d.text_of(r.el).is_empty() {
                let t = d.text_of(r.el).to_string();
                d.set_text(li, t);
            }
            let kids: Vec<Id> = d.children(r.el).collect();
            for ch in kids {
                if d.is_elem(ch) && matches!(d.tag(ch), "ul" | "ol") {
                    continue;
                }
                d.move_append(li, ch);
            }
        }
        let nxt = d.alloc(Kind::Elem, "ul".to_string());
        d.append(li, nxt);
        stack.truncate((lv + 1) as usize);
        stack.push(nxt);
    }
    for u in d.iter_tags(ul, &["ul"]) {
        if d.nchildren(u) == 0 && u != ul {
            d.remove(u);
        }
    }
    let mut anchor = first_el;
    while let Some(p) = d.parent(anchor) {
        if matches!(d.tag(p), "tbody" | "thead" | "tfoot" | "table" | "ul" | "ol" | "li" | "tr") {
            anchor = p;
        } else {
            break;
        }
    }
    if d.parent(anchor).is_none() {
        return Err(Bail("epub: tocnest anchor without parent".into()));
    }
    d.insert_before(anchor, ul);
    for r in rows.iter() {
        let e = r.el;
        let p = match d.parent(e) {
            Some(p) => p,
            None => continue,
        };
        move_tail(d, e, p);
        d.remove(e);
        cleanup(d, p);
    }
    Ok(())
}

fn region_from(d: &Dom, title_el: Id) -> Vec<Id> {
    let mut el = title_el;
    for _ in 0..3 {
        let mut sibs = Vec::new();
        let mut n = d.n[el as usize].next;
        while n != NIL {
            sibs.push(n);
            n = d.n[n as usize].next;
        }
        let par = d.parent(el);
        if !sibs.is_empty() || par.is_none() || matches!(d.tag(par.unwrap()), "body" | "html") {
            return sibs;
        }
        el = par.unwrap();
    }
    Vec::new()
}

fn single_source_list(rows: &[Row]) -> bool {
    let tops: HashSet<Id> = rows.iter().filter(|r| r.src_list.is_some() && r.depth == 0).map(|r| r.src_list.unwrap()).collect();
    rows.iter().all(|r| r.kind == K_LI) && tops.len() == 1
}

fn transform_inner(d: &mut Dom, body: Id, css_text: &str) -> TR<()> {
    let cssmap = css_levels(css_text)?;
    let mut consumed: HashSet<Id> = HashSet::new();
    let mut cands: Vec<(bool, Id)> = Vec::new();
    let mut order = vec![body];
    order.extend(d.descendants(body));
    for el in order {
        if !d.is_elem(el) {
            continue;
        }
        let tag = d.tag(el).to_string();
        if is_toc_container(d, el) {
            cands.push((true, el));
        } else if matches!(tag.as_str(), "h1" | "h2" | "h3" | "h4" | "h5" | "h6" | "p" | "div" | "span" | "b" | "strong" | "dt" | "header") {
            let t = txt_lt(d, el, 60);
            if char_len(&t) < 60 && is_match(&TITLE_RE, &norm(&t))? {
                if matches!(tag.as_str(), "div" | "header" | "span" | "b" | "strong") && has_block(d, el) && tag != "header" {
                    continue;
                }
                cands.push((false, el));
            }
        }
    }
    for (is_cont, el) in cands {
        let els: Vec<Id> = if is_cont {
            vec![el]
        } else {
            let mut t = el;
            loop {
                if !matches!(d.tag(t), "b" | "strong" | "span") {
                    break;
                }
                let p = match d.parent(t) {
                    Some(p) => p,
                    None => break,
                };
                if matches!(d.tag(p), "p" | "div") && char_len(&norm(&txt(d, p))) < 70 {
                    t = p;
                } else {
                    break;
                }
            }
            region_from(d, t)
        };
        let mut rows: Vec<Row> = Vec::new();
        let mut st = State { stop: false };
        flatten(d, &els, &mut rows, &mut st, 0);
        for r in rows.iter_mut() {
            parse_row(d, r)?;
        }
        let mut first = rows.iter().position(|r| r.paged);
        match first {
            None => continue,
            Some(f) if f > 2 + if is_cont { 6 } else { 0 } => continue,
            _ => {}
        }
        for i in 0..first.unwrap() {
            if rows[i].kind == K_P && (char_len(&rows[i].title) > 80 || sentence(&rows[i].title)?) {
                first = None;
                break;
            }
        }
        let first = match first {
            Some(f) => f,
            None => continue,
        };
        let mut run: Vec<Row> = Vec::new();
        let mut gap = 0;
        for r in &rows[..first] {
            if r.hdr || (!r.title.is_empty() && !is_match(&RX18, &r.title)?) {
                run.push(r.clone());
            }
        }
        for r in &rows[first..] {
            if r.hdr {
                run.push(r.clone());
                continue;
            }
            if r.paged {
                run.push(r.clone());
                gap = 0;
            } else if !r.title.is_empty() && char_len(&r.title) <= 80 && !sentence(&r.title)? && gap < 2 {
                run.push(r.clone());
                gap += 1;
            } else if r.title.is_empty() {
                run.push(r.clone());
            } else {
                break;
            }
        }
        while run.last().map(|r| !r.paged).unwrap_or(false) {
            run.pop();
        }
        let npaged = run.iter().filter(|r| r.paged).count();
        let ntitled = run.iter().filter(|r| !r.title.is_empty()).count();
        if npaged < 3 || (npaged as f64) < 0.6 * ntitled as f64 {
            continue;
        }
        if !monotonic(&run)? {
            continue;
        }
        if run.iter().any(|r| consumed.contains(&r.el)) {
            continue;
        }
        let src_only = single_source_list(&run);
        let mode_src = run.iter().filter(|r| !r.hdr).all(|r| r.kind == K_LI);
        let sel: Vec<usize> = (0..run.len()).filter(|&i| !run[i].hdr).collect();
        let mut sub: Vec<Row> = sel.iter().map(|&i| run[i].clone()).collect();
        levels(d, &mut sub, &cssmap, mode_src)?;
        for (k, &i) in sel.iter().enumerate() {
            run[i].level = sub[k].level;
        }
        let first_el = run[0].el;
        CHANGED.with(|c| c.set(true));
        rewrite(d, &mut run, first_el, src_only)?;
        for r in &run {
            consumed.insert(r.el);
        }
    }
    Ok(())
}

thread_local! {
    pub static CHANGED: std::cell::Cell<bool> = std::cell::Cell::new(false);
}
pub fn transform(d: &mut Dom, body: Id, css_text: &str) -> R<Outcome> {
    match transform_inner(d, body, css_text) {
        Ok(()) => Ok(Outcome::Done),
        Err(TE::Exc) => Ok(Outcome::Raised),
        Err(TE::Bail(b)) => Err(b),
    }
}

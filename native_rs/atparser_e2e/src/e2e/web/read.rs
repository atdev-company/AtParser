// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use super::css::{parse_css, CssMap};
use super::dom::*;
use super::parse::parse_document;
use super::prune::{dedupe_blocks, style_text};
use super::rd::*;
use super::rxs;
use super::tables::t;
use super::utl::*;
use crate::bail;
use crate::e2e::read::*;
use crate::tir::ir::*;
use crate::tir::sym::*;
use crate::util::{is_space, R};
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

fn hangul_ok(t: &str) -> bool {
    let hs = |c: char| ('\u{ac00}'..='\u{d7a3}').contains(&c);
    let h = t.chars().filter(|&c| hs(c)).count();
    let o = t.chars().filter(|&c| c > '\u{7f}' && crate::tir::fam_f2a::is_alpha_py(c) && !hs(c)).count();
    if h < o {
        return false;
    }
    if h == 0 {
        return true;
    }
    let (mut h2, mut run) = (0usize, 0usize);
    for c in t.chars().chain(std::iter::once('\0')) {
        if hs(c) {
            run += 1;
        } else {
            if run >= 2 {
                h2 += run;
            }
            run = 0;
        }
    }
    h2 as f64 >= 0.6 * h as f64
}
fn label_of(data: &[u8]) -> Option<String> {
    let h = &data[..data.len().min(4096)];
    let ws = |c: u8| matches!(c, b' ' | b'\t' | b'\n' | b'\r' | 0x0b | 0x0c);
    let mut from = 0;
    while let Some(p) = memchr::memmem::find(&h[from..], b"charset") {
        let mut i = from + p + 7;
        while i < h.len() && ws(h[i]) {
            i += 1;
        }
        if i < h.len() && h[i] == b'=' {
            i += 1;
            while i < h.len() && ws(h[i]) {
                i += 1;
            }
            if i < h.len() && (h[i] == b'"' || h[i] == b'\'') {
                i += 1;
            }
            let st = i;
            while i < h.len() && (h[i].is_ascii_alphanumeric() || h[i] == b'_' || h[i] == b'-') {
                i += 1;
            }
            if i > st {
                return Some(String::from_utf8_lossy(&h[st..i]).into_owned());
            }
        }
        from += p + 1;
    }
    let mut i = 0;
    while i < data.len() && ws(data[i]) {
        i += 1;
    }
    if data[i..].starts_with(b"<?xml") {
        let mut j = i + 5;
        while j < data.len() && data[j] != b'>' {
            if data[j..].starts_with(b"encoding") {
                let mut k = j + 8;
                while k < data.len() && ws(data[k]) {
                    k += 1;
                }
                if k < data.len() && data[k] == b'=' {
                    k += 1;
                    while k < data.len() && ws(data[k]) {
                        k += 1;
                    }
                    if k < data.len() && (data[k] == b'"' || data[k] == b'\'') {
                        k += 1;
                        let st = k;
                        while k < data.len() && (data[k].is_ascii_alphanumeric() || data[k] == b'_' || data[k] == b'-') {
                            k += 1;
                        }
                        if k > st {
                            return Some(String::from_utf8_lossy(&data[st..k]).into_owned());
                        }
                    }
                }
            }
            j += 1;
        }
    }
    None
}
fn utf16_nobom(data: &[u8]) -> Option<bool> {
    let s = &data[..data.len().min(8192)];
    if s.len() < 8 {
        return None;
    }
    let ev = s.iter().step_by(2).filter(|&&c| c == 0).count();
    let od = s.iter().skip(1).step_by(2).filter(|&&c| c == 0).count();
    if od >= 4 && ev * 10 <= od {
        return Some(true);
    }
    if ev >= 4 && od * 10 <= ev {
        return Some(false);
    }
    None
}
pub fn decode(data: &[u8], cp1252: bool) -> R<String> {
    let orig = data;
    use encoding_rs::*;
    if data.starts_with(&[0xef, 0xbb, 0xbf]) {
        return Ok(String::from_utf8_lossy(&data[3..]).into_owned());
    }
    if data.starts_with(&[0xff, 0xfe, 0, 0]) || data.starts_with(&[0, 0, 0xfe, 0xff]) {
        return crate::e2e::marks::py_decode(orig, None);
    }
    if data.starts_with(&[0xff, 0xfe]) {
        return Ok(UTF_16LE.decode_without_bom_handling(&data[2..]).0.into_owned());
    }
    if data.starts_with(&[0xfe, 0xff]) {
        return Ok(UTF_16BE.decode_without_bom_handling(&data[2..]).0.into_owned());
    }
    let compare = !std::env::var("ATPARSER_HCONV").unwrap_or_default().contains("-html_enccompare");
    if let Some(le) = utf16_nobom(data) {
        if compare {
            return crate::e2e::marks::py_decode(orig, None);
        }
        let t = (if le { UTF_16LE } else { UTF_16BE }).decode_without_bom_handling(data).0.into_owned();
        return Ok(t.trim_start_matches('\u{feff}').to_string());
    }
    if compare && crate::e2e::marks::textenc_case(data) && std::str::from_utf8(data).is_ok() {
        {
            return crate::e2e::marks::py_decode(orig, None);
        }
    }
    if let Ok(s) = std::str::from_utf8(data) {
        return Ok(s.to_string());
    }
    let label = label_of(data).map(|l| l.trim().to_ascii_lowercase()).unwrap_or_default();
    let mut cs: &str = &label;
    match cs {
        "utf-8" | "utf8" | "unicode-1-1-utf-8" | "x-unicode20utf8" => cs = "utf-8",
        _ if ["utf-16", "utf-32", "ucs-2", "unicode", "utf16", "utf32"].iter().any(|p| cs.starts_with(p)) => cs = "utf-8",
        _ => {}
    }
    cs = match cs {
        "iso-8859-1" | "iso8859-1" | "latin1" | "latin-1" | "l1" | "us-ascii" | "ascii" | "ansi_x3.4-1968" | "windows-1252" => "cp1252",
        "ks_c_5601-1987" | "ks_c_5601" | "ksc5601" | "ksc_5601" | "ks_c_5601-1989" | "euc-kr" | "euckr" | "x-euc-kr" | "korean" | "x-windows-949" | "windows-949" | "uhc" => "cp949",
        "" | "utf-8" | "cp949" => cs,
        _ => return crate::e2e::marks::py_decode(orig, None),
    };
    let cs = if cs == "cp1252" && !cp1252 { "latin-1" } else { cs };
    let latin1 = |d: &[u8]| -> String { d.iter().map(|&c| c as char).collect() };
    let cp949 = |d: &[u8]| -> Option<String> { EUC_KR.decode_without_bom_handling_and_without_replacement(d).map(|c| c.into_owned()) };
    let cp1252d = |d: &[u8]| -> Option<String> {
        if d.iter().any(|&c| matches!(c, 0x81 | 0x8d | 0x8f | 0x90 | 0x9d)) {
            None
        } else {
            Some(WINDOWS_1252.decode_without_bom_handling(d).0.into_owned())
        }
    };
    if compare {
        return crate::e2e::marks::py_decode(orig, None);
    }
    if !cs.is_empty() && cs != "utf-8" {
        let t = match cs {
            "latin-1" => Some(latin1(data)),
            "cp1252" => cp1252d(data),
            _ => cp949(data),
        };
        if let Some(t) = t {
            if cs != "cp949" || hangul_ok(&t) {
                return Ok(t);
            }
        }
    }
    if let Some(t) = cp949(data) {
        if hangul_ok(&t) {
            return Ok(t);
        }
    }
    if cs == "cp1252" || cs == "latin-1" {
        return Ok(latin1(data));
    }
    if cs == "utf-8" {
        return Ok(String::from_utf8_lossy(data).into_owned());
    }
    if cs == "cp949" {
        return crate::e2e::marks::py_decode(orig, None);
    }
    if cp1252 {
        if let Some(t) = cp1252d(data) {
            return Ok(t);
        }
    }
    Ok(latin1(data))
}

struct One {
    rd: Rd,
    blocks: Vec<NId>,
    title: Option<String>,
    page_chrome: Option<Vec<String>>,
}

const UNSEEN: &str = r"[\u00ad\u200b\u2060\ufeff]|&(?:shy|ZeroWidthSpace|NoBreak);|&#0*(?:173|8203|8288|65279)(?!\d);?|&#x0*(?:ad|200b|2060|feff)(?![0-9a-f]);?";
const CONTROL: &str = r"[\x00-\x08\x0b\x0c\x0e-\x1f\x7f\ufffe\uffff]|&#0*(?:[1-8]|1[124-9]|2\d|3[01]|127|6553[45])(?!\d);?|&#x0*(?:[1-8bcef]|1[0-9a-f]|7f|fff[ef])(?![0-9a-f]);?";
fn is_control(c: char) -> bool {
    matches!(c, '\x00'..='\x08' | '\x0b' | '\x0c' | '\x0e'..='\x1f' | '\x7f' | '\u{fffe}' | '\u{ffff}')
}
fn is_unseen_char(c: char) -> bool {
    matches!(c, '\u{ad}' | '\u{200b}' | '\u{2060}' | '\u{feff}')
}

fn bad_char(c: char) -> bool {
    (0xe000..=0xe003).contains(&(c as u32)) || c == '\u{2063}'
}

pub(crate) fn new_rd(hf: &Hf, hh: &Hh, env: &str, flat: bool, widen: bool) -> Rd {
    let sig = ((widen && hf.mainwide) as u8) | ((hh.cardfoot as u8) << 1) | ((hh.topmod as u8) << 2) | ((hf.metachrome as u8) << 3);
    let (hint_c, neg_c, pos_c, hch_c) = hint_caches(sig);
    Rd {
        dom: Dom::new(),
        ir: Ir::new(),
        hf: hf.clone(),
        hh: hh.clone(),
        env: env.to_string(),
        css: CssMap::new(),
        css_on: false,
        base: None,
        st_on: widen,
        epub: false,
        navdoc: false,
        flat,
        bqd: 0,
        brm: false,
        msent: false,
        hint_c,
        neg_c,
        pos_c,
        hch_c,
        mlabs: vec![],
        cas: None,
        labels: None,
        cssind: HashMap::new(),
        hidsel: None,
        panels: HashSet::new(),
        inwalk: false,
        bqn: 0,
        root: 0,
        faces: HashMap::new(),
        gc: HashMap::new(),
        vl: HashMap::new(),
        terms: HashSet::new(),
        soft: false,
        softfoot: false,
        icss: HashMap::new(),
        clsinfo: clsinfo_cache(),
        exp_ms: std::env::var("EXP_MS").ok().and_then(|v| v.parse::<f64>().ok()).unwrap_or(0.5),
        exp_ld: std::env::var("EXP_LD").map_or(false, |v| !v.is_empty()),
    }
}

fn fix_source(rd: &mut Rd, root: Id) -> R<()> {
    if rd.hh.tblhoist {
        let tabs: Vec<Id> = rd.dom.iter_tags(root, &[t::TABLE]).collect();
        for tb in tabs {
            let kids: Vec<Id> = rd.dom.kids(tb).collect();
            for c in kids {
                if !rd.dom.is_el(c) {
                    continue;
                }
                let cand: Vec<Id> = if rd.tg(c) == t::TABLE {
                    vec![c]
                } else if matches!(rd.tg(c), t::THEAD | t::TBODY | t::TFOOT | t::TR) {
                    rd.dom.kids(c).collect()
                } else {
                    vec![]
                };
                for k in cand {
                    if rd.dom.is_el(k) && rd.tg(k) == t::TABLE {
                        if let Some(p) = rd.dom.par(k) {
                            if rd.tg(p) != t::TD {
                                let tail = std::mem::take(&mut rd.dom.n[k as usize].tail);
                                rd.dom.unlink(k);
                                if rd.dom.par(tb).is_none() {
                                    bail!("html: tblhoist at root");
                                }
                                rd.dom.insert_after(tb, k);
                                rd.dom.n[k as usize].tail = tail;
                            }
                        }
                    }
                }
            }
        }
    }
    if rd.hc("loosecell") {
        rd.loose_cells(root)?;
    }
    if rd.hc("prefence") {
        rd.divide_listings(root)?;
    }
    if rd.hc("looselist") {
        rd.loose_lists(root)?;
    }
    if rd.hc("latesrc") {
        rd.late_pictures(root)?;
        rd.quotes(root);
    }
    if rd.hc("inlineicon") {
        rd.inline_icons(root)?;
    }
    if rd.hc("brwrap") {
        rd.lift_breaks(root)?;
        if rd.hc("boldline") {
            rd.title_lines(root)?;
        }
        rd.divide_paragraphs(root)?;
    }
    if rd.hc("labelgap") {
        rd.label_gaps(root)?;
    }
    if rd.hc("legend") {
        let v: Vec<Id> = rd.dom.iter(root).filter(|&x| rd.dom.is_el(x) && rd.dom.tag_str(x) == "legend").collect();
        for x in v {
            rd.set_tag(x, "p");
        }
    }
    if rd.hh.rotext {
        let tas: Vec<Id> = rd.dom.iter_tags(root, &[t::TEXTAREA]).collect();
        for ta in tas {
            if rd.dom.attr(ta, "readonly").is_none() && rd.dom.attr(ta, "disabled").is_none() {
                continue;
            }
            let txt = rd.dom.text(ta).to_string();
            let lines: Vec<String> = splitlines(&txt).into_iter().map(|l| strip(l).to_string()).filter(|l| !l.is_empty()).collect();
            if len_nows(&txt) < 60 || lines.is_empty() {
                continue;
            }
            let div = rd.dom.new_el(t::DIV, vec![]);
            for l in lines {
                let p = rd.dom.new_el(t::P, vec![]);
                rd.dom.n[p as usize].text = l;
                rd.dom.append(div, p);
            }
            rd.dom.n[div as usize].tail = rd.dom.tail(ta).to_string();
            let par = match rd.dom.par(ta) {
                Some(p) => p,
                None => bail!("html: rotext at root"),
            };
            let _ = par;
            rd.dom.insert_after(ta, div);
            rd.dom.unlink(ta);
        }
    }
    Ok(())
}

thread_local! {
    pub static WT: std::cell::RefCell<[f64; 24]> = std::cell::RefCell::new([0.0; 24]);
}
pub fn lap(i: usize, t: &mut std::time::Instant) {
    let n = std::time::Instant::now();
    WT.with(|x| x.borrow_mut()[i] += (n - *t).as_secs_f64());
    *t = n;
}

fn refs_to(s: &str, f: fn(u32) -> bool) -> bool {
    let b = s.as_bytes();
    memchr::memmem::find_iter(b, b"&#").any(|p| {
        let mut i = p + 2;
        let hex = matches!(b.get(i), Some(b'x') | Some(b'X'));
        if hex {
            i += 1;
        }
        let (start, mut v) = (i, 0u32);
        while let Some(d) = b.get(i).and_then(|&c| (c as char).to_digit(if hex { 16 } else { 10 })) {
            v = v.saturating_mul(if hex { 16 } else { 10 }).saturating_add(d);
            i += 1;
        }
        b.get(i).map_or(false, |&c| c >= 0x80) || (i > start && f(v))
    })
}

fn read_one(text: &str, select_main: bool, flat: bool, widen: bool, soft: bool, softfoot: bool, hf: &Hf, hh: &Hh, env: &str) -> R<One> {
    let mut tl = std::time::Instant::now();
    let mut rd = new_rd(hf, hh, env, flat, widen);
    rd.soft = soft;
    rd.softfoot = softfoot;
    let t0: &str = {
        let s = text.trim_start_matches(is_space);
        if s.starts_with("<?xml") {
            match s.find('>') {
                Some(p) if p >= 6 && s.as_bytes()[p - 1] == b'?' => &s[p + 1..],
                _ => text,
            }
        } else {
            text
        }
    };
    let mut t1 = std::borrow::Cow::Borrowed(t0);
    if rd.onh("unseen") && (t1.chars().any(is_unseen_char) || refs_to(&t1, |v| matches!(v, 173 | 8203 | 8288 | 65279)) || t1.contains("&shy;") || t1.contains("&ZeroWidthSpace;") || t1.contains("&NoBreak;")) {
        t1 = std::borrow::Cow::Owned(rxs::p_sub(UNSEEN, 2, "", &t1)?);
    }
    if t1.chars().any(is_control) || refs_to(&t1, |v| matches!(v, 1..=8 | 11 | 12 | 14..=31 | 127 | 65534 | 65535)) {
        t1 = std::borrow::Cow::Owned(rxs::p_sub(CONTROL, 2, " ", &t1)?);
    }
    let parsed = parse_document(&t1)?;
    lap(2, &mut tl);
    rd.dom = parsed.dom;
    let root = parsed.root;
    let body = match rd.dom.kids(root).find(|&k| rd.dom.is_el(k) && rd.tg(k) == t::BODY) {
        Some(b) => b,
        None => root,
    };
    rd.root = root;
    if rd.wh("deeppage") {
        let (mut x, mut n) = (root, 1);
        while let Some(k) = rd.dom.el_kids(x).last() {
            x = k;
            n += 1;
        }
        if n >= 250 {
            bail!("html: deep page");
        }
    }
    if rd.hc("postable") {
        super::postable::take(&mut rd, root)?;
    }
    if rd.hc("countnum") && rd.dom.iter_tags(root, &[t::STYLE]).next().is_some() {
        let st = style_text(&rd, root)?;
        super::csscount::take(&mut rd.dom, root, &st)?;
    }
    if rd.on() {
        fix_source(&mut rd, root)?;
    }
    lap(3, &mut tl);
    let mut base: Option<String> = None;
    for (tag, key, val) in [("base", "href", None), ("link", "rel", Some("canonical")), ("meta", "property", Some("og:url"))] {
        let el = rd.dom.desc(root).find(|&x| {
            rd.dom.is_el(x)
                && rd.dom.tag_str(x) == tag
                && match val {
                    None => rd.dom.attr(x, key).is_some(),
                    Some(v) => rd.dom.attr(x, key) == Some(v),
                }
        });
        if let Some(e) = el {
            let b = match rd.dom.attr(e, "href") {
                Some(h) if !h.is_empty() => Some(h.to_string()),
                _ => rd.dom.attr(e, "content").filter(|c| !c.is_empty()).map(|c| c.to_string()),
            };
            match b {
                Some(b) if b.starts_with("http") => {
                    base = Some(b);
                    break;
                }
                _ => base = None,
            }
        }
    }
    rd.base = base;
    lap(10, &mut tl);
    let mut css: Option<CssMap> = None;
    if rd.on() && !flat && hh.css {
        let st = style_text(&rd, root)?;
        let m = parse_css(&st, 12.0)?;
        css = Some(if m.is_empty() { let mut x = CssMap::new(); x.insert("*".to_string(), Default::default()); x } else { m });
    }
    lap(11, &mut tl);
    rd.css_on = css.is_some();
    rd.css = css.clone().unwrap_or_default();
    if rd.wh("hidcss") || rd.wh("edgedepth") || rd.wh("listlabel") || !flat {
        let st = if rd.dom.iter_tags(root, &[t::STYLE]).next().is_some() { style_text(&rd, root)? } else { String::new() };
        if rd.wh("hidcss") {
            rd.hidsel = Some(super::webwalk::parse_hidden(&st)?);
        }
        if !flat {
            rd.cssind = super::webwalk::parse_indents(&st)?;
        }
        if rd.wh("edgedepth") {
            rd.cas = Some(super::cssbox::Cascade::new(&st)?);
        }
        if rd.wh("listlabel") {
            rd.labels = Some(super::cssbox::Labels::new(&st, &rd.dom, root)?);
        }
    }
    let full = rd.on() && !flat;
    if full && rd.hc("address") {
        rd.section_addresses(body)?;
    }
    if full && rd.hc("tablabel") {
        rd.tab_labels(body)?;
    }
    if full && rd.hc("togglepanel") {
        rd.panels = rd.toggled_panels(body)?;
    }
    if full && rd.hc("spoken") {
        rd.spoken_words(body)?;
    }
    if full && rd.hc("rolehead") {
        rd.declared_titles(body)?;
    }
    if full && rd.hc("headctl") {
        rd.head_controls(body)?;
    }
    if full && rd.hc("titlelink") {
        rd.own_title(root, body)?;
    }
    if full && rd.hc("notemark") {
        rd.note_marks(body)?;
    }
    if full && rd.hc("prefence") {
        rd.line_listings(body)?;
        rd.bare_listings(body)?;
    }
    if full && rd.hc("hdrtitle") {
        rd.header_titles(body)?;
    }
    if full && rd.hc("selfmark") {
        rd.self_marks(body);
    }
    let mut trail = None;
    if full && !rd.soft && rd.hc("twinbar") {
        let tr = rd.trail(body)?;
        rd.twin_tables(body, &tr)?;
        trail = Some(tr);
    }
    if full && rd.hc("landmark") {
        rd.landmarks(body)?;
    }
    let mut w = Wk::default();
    let mut main: Option<Id> = rd.dom.find_desc(body, t::MAIN);
    let mut union = false;
    if main.is_some() && rd.on() && hh.multimain {
        let mains: Vec<Id> = rd.dom.iter_tags(body, &[t::MAIN]).filter(|&m| !rd.dom.ancestors(m).any(|a| rd.tg(a) == t::MAIN)).collect();
        if mains.len() > 1 {
            let mut best = mains[0];
            let mut bv = {
                let (a, b) = rd.node_text_len(best);
                a - b
            };
            for &m in &mains[1..] {
                let (a, b) = rd.node_text_len(m);
                if a - b > bv {
                    best = m;
                    bv = a - b;
                }
            }
            main = Some(best);
            let sig = |rd: &Rd, m: Id| -> Vec<String> {
                let mut v: Vec<String> = match rd.dom.par(m) {
                    Some(p) => rd.dom.attr(p, "class").unwrap_or("").split(is_space).filter(|x| !x.is_empty()).filter(|x| !x.chars().any(|c| crate::unitab::is_nd(c) || c.is_ascii_digit())).map(|x| x.to_string()).collect(),
                    None => vec![],
                };
                v.sort();
                v.dedup();
                v
            };
            let sm = sig(&rd, best);
            let grp: Vec<Id> = mains.iter().copied().filter(|&m| sig(&rd, m) == sm && !sm.is_empty()).collect();
            if grp.len() > 1 {
                let wrap = rd.dom.new_el(t::DIV, vec![]);
                for m in grp {
                    let c = rd.dom.deepcopy(m);
                    rd.dom.append(wrap, c);
                }
                main = Some(wrap);
            } else if hh.mainunion {
                let tx: Vec<i64> = mains.iter().map(|&m| { let (a, b) = rd.node_text_len(m); a - b }).collect();
                let sum: i64 = tx.iter().sum();
                let mx = *tx.iter().max().unwrap();
                if sum > 0 && (mx as f64) < 0.6 * sum as f64 && tx.iter().filter(|&&x| x as f64 >= 0.1 * mx as f64).count() >= 3 {
                    let wrap = rd.dom.new_el(t::DIV, vec![]);
                    for &m in &mains {
                        let c = rd.dom.deepcopy(m);
                        rd.dom.append(wrap, c);
                    }
                    main = Some(wrap);
                    union = true;
                }
            }
        }
    }
    if main.is_none() {
        main = rd.dom.desc(body).find(|&x| rd.dom.is_el(x) && rd.dom.attr(x, "role") == Some("main"));
    }
    if main.is_none() {
        let arts: Vec<Id> = rd.dom.desc(body).filter(|&x| rd.dom.is_el(x) && rd.tg(x) == t::ARTICLE).collect();
        main = if arts.len() == 1 { Some(arts[0]) } else { None };
    }
    let mut mc = false;
    if main.is_none() && select_main {
        main = rd.main_content(body)?;
        mc = main.is_some();
    } else if main.is_some() && select_main && widen && !flat && rd.hf.mainwide {
        main = Some(rd.widen_main(body, main.unwrap())?);
    }
    if rd.soft {
        main = None;
    }
    let mut root_el = main.unwrap_or(body);
    if mc && rd.on() && !flat && !rd.soft && rd.hc("celljoin") && root_el != body {
        root_el = rd.table_region(root_el, body)?;
    }
    if mc && rd.on() && !flat && !rd.soft && rd.hf.htmlrootexp {
        root_el = rd.expand_root(root_el, body)?;
    }
    if mc && rd.on() && !flat && !rd.soft && rd.hc("rootwide") && root_el != body {
        let r0 = root_el;
        root_el = rd.text_beside(root_el, body)?;
        mc = root_el == r0;
    }
    if mc && rd.on() && !flat && !rd.soft && rd.hf.mainsib && root_el != body {
        root_el = rd.add_sibling_sections(root_el, body)?;
    }
    lap(4, &mut tl);
    rd.prune_nav(root_el)?;
    if rd.on() && !flat && rd.wh("tablenav") {
        rd.prune_tablenav(root_el)?;
    }
    lap(5, &mut tl);
    if rd.on() {
        rd.prune_footer(root_el)?;
    }
    lap(14, &mut tl);
    if hh.controls {
        rd.prune_controls(root_el)?;
    }
    lap(15, &mut tl);
    if rd.on() && !flat && hh.responsive {
        rd.prune_responsive(root_el)?;
    }
    if rd.on() && !flat && !rd.soft {
        if rd.hc("noprint") {
            rd.prune_noprint(root_el)?;
        }
        if rd.hc("emptied") {
            rd.emptied_by_nav(root_el)?;
        }
        if rd.hc("smallform") {
            rd.prune_smallform(root_el)?;
        }
        if rd.hc("relbar") {
            rd.rel_bars(root_el)?;
        }
        if rd.hc("webtail") {
            rd.prune_tail(root_el)?;
        }
        if rd.hc("toplink") {
            rd.prune_toplinks(root_el, body)?;
        }
    }
    lap(16, &mut tl);
    if rd.on() && !flat && hh.prehead && root_el != body {
        let ph = rd.preroot_heads(body, root_el)?;
        if !ph.is_empty() {
            let wrap = rd.dom.new_el(t::DIV, vec![]);
            for h in ph {
                let c2 = rd.dom.deepcopy(h);
                rd.dom.n[c2 as usize].tail.clear();
                rd.dom.append(wrap, c2);
            }
            rd.walk(&mut w, wrap, 0)?;
        }
    }
    lap(6, &mut tl);
    rd.walk(&mut w, root_el, 0)?;
    lap(7, &mut tl);
    if rd.on() && !flat && rd.hc("linkline") {
        rd.links_over_lines(&w.blocks, 0)?;
    }
    if let Some(tr) = trail.as_ref() {
        rd.twin_bars(&mut w.blocks, tr)?;
    }
    if rd.on() && !flat && hh.dedupe {
        dedupe_blocks(&rd, &mut w.blocks, union)?;
    }
    if css.is_some() {
        let cssm = rd.css.clone();
        let blocks = w.blocks.clone();
        for &b in &blocks {
            if rd.blk_t(b) != "p" {
                continue;
            }
            let outline = match rd.ir.get(b, OUTLINE) {
                Some(Val::Int(i)) => *i,
                _ => 0,
            };
            if outline != 0 {
                let key = format!("h{}", outline);
                let cs = cssm.get(&key).copied().unwrap_or_default();
                let dflt = 12.0 * [0.0, 2.0, 1.5, 1.17, 1.0, 0.83, 0.67][outline as usize];
                let size = match cs.size {
                    Some(s) if s != 0.0 => s,
                    _ => dflt,
                };
                let sn = rd.ir.new_node(vec![(SIZE, Val::Float(size)), (BOLD, Val::Bool(cs.bold.unwrap_or(true)))]);
                rd.ir.set(b, STYLE, Val::Node(sn));
            } else {
                let (sz, bold, items) = style_get(&rd, b);
                let role_para = match rd.ir.get(b, ROLE) {
                    None => true,
                    Some(Val::Str(s)) => &**s == "paragraph",
                    _ => false,
                };
                if !(sz.is_some() && sz != Some(0.0)) && role_para {
                    let mut it: Vec<(Sym, Val)> = items.into_iter().filter(|(k, _)| *k != SIZE && *k != BOLD).collect();
                    let _ = &mut it;
                    let mut out: Vec<(Sym, Val)> = vec![];
                    let orig = style_items(&rd, b);
                    let mut have_size = false;
                    let mut have_bold = false;
                    for (k, v) in orig {
                        if k == SIZE {
                            out.push((SIZE, Val::Float(12.0)));
                            have_size = true;
                        } else if k == BOLD {
                            out.push((BOLD, Val::Bool(bold)));
                            have_bold = true;
                        } else {
                            out.push((k, v));
                        }
                    }
                    if !have_size {
                        out.push((SIZE, Val::Float(12.0)));
                    }
                    if !have_bold {
                        out.push((BOLD, Val::Bool(bold)));
                    }
                    let sn = rd.ir.new_node(out);
                    rd.ir.set(b, STYLE, Val::Node(sn));
                }
            }
        }
        if rd.hc("cellsize") {
            rd.size_in_cells(&blocks, 0)?;
        }
        let mut seen: HashSet<String> = HashSet::new();
        for &b in &blocks {
            if rd.blk_t(b) != "p" {
                continue;
            }
            let text = rd.blk_text(b).to_string();
            let f: String = text.chars().filter(|&c| is_word(c)).collect();
            let key = py_lower(&f)?;
            let has_outline = rd.ir.gtruthy(b, OUTLINE);
            let (sz, bold, _) = style_get(&rd, b);
            if (!has_outline && bold) || sz.unwrap_or(12.0) > 12.5 {
                let mut lk = 0usize;
                if let Some(Val::List(l)) = rd.ir.get(b, LINKS) {
                    for x in rd.ir.list(*l) {
                        if let Val::Tuple(tp) = x {
                            if let Val::Str(s) = &tp[0] {
                                lk += clen(s);
                            }
                        }
                    }
                }
                if !has_outline && ((!key.is_empty() && seen.contains(&key)) || (lk != 0 && lk as f64 >= 0.9 * clen(&text) as f64) || rxs::fullmatch(77, &text)?) {
                    let sn = rd.ir.new_node(vec![(SIZE, Val::Float(12.0)), (BOLD, Val::Bool(false))]);
                    rd.ir.set(b, STYLE, Val::Node(sn));
                }
            }
            if !key.is_empty() && has_outline {
                seen.insert(key);
            }
        }
    }
    lap(8, &mut tl);
    let title_el = rd.dom.desc(root).find(|&x| rd.dom.is_el(x) && rd.tg(x) == t::TITLE);
    let title = title_el.and_then(|e| {
        let tx = rd.dom.text(e);
        if tx.is_empty() {
            None
        } else {
            Some(strip(tx).to_string())
        }
    });
    let mut page_chrome = None;
    let blocks: Vec<NId>;
    if main.is_some() && hh.chrome {
        page_chrome = Some(w.chrome.iter().map(|&b| rd.blk_text(b).to_string()).collect());
        blocks = w.blocks.clone();
    } else {
        let mut v = w.chrome.clone();
        v.extend(w.blocks.iter().copied());
        blocks = v;
    }
    Ok(One { rd, blocks, title, page_chrome })
}
fn style_items(rd: &Rd, b: NId) -> Vec<(Sym, Val)> {
    match rd.ir.get(b, STYLE) {
        Some(Val::Node(n)) => rd.ir.nodes[*n as usize].items.clone(),
        _ => vec![],
    }
}
fn style_get(rd: &Rd, b: NId) -> (Option<f64>, bool, Vec<(Sym, Val)>) {
    let items = style_items(rd, b);
    let mut sz = None;
    let mut bold = false;
    for (k, v) in &items {
        if *k == SIZE {
            if let Val::Float(f) = v {
                sz = Some(*f);
            }
        }
        if *k == BOLD {
            if let Val::Bool(x) = v {
                bold = *x;
            }
        }
    }
    (sz, bold, items)
}

fn blocks_chars(o: &One) -> (usize, bool) {
    let mut n = 0;
    let mut tab = false;
    for &b in &o.blocks {
        if let Some(Val::Str(r)) = o.rd.ir.get(b, ROLE) {
            if &**r == "header" || &**r == "footer" {
                continue;
            }
        }
        match o.rd.blk_t(b) {
            "p" => n += len_nows(o.rd.blk_text(b)),
            "table" => tab = true,
            _ => {}
        }
    }
    (n, tab)
}

fn title_c(o: &mut One) -> R<()> {
    let t0 = norm_ws(o.title.as_deref().unwrap_or(""));
    let segs: Vec<String> = rxs::split(80, &t0)?.into_iter().filter(|x| !x.is_empty() && !strip(x).is_empty()).map(|x| strip(&x).to_string()).collect();
    if segs.is_empty() {
        return Ok(());
    }
    let key = |x: &str| -> R<String> { py_lower(&rxs::sub(81, "", x)?) };
    let k = key(&segs[0])?;
    if k.is_empty() {
        return Ok(());
    }
    for &b in &o.blocks.clone() {
        if o.rd.blk_t(b) != "p" {
            continue;
        }
        let role = match o.rd.ir.get(b, ROLE) {
            Some(Val::Str(s)) => Some(s.to_string()),
            _ => None,
        };
        let ol = o.rd.ir.gtruthy(b, OUTLINE);
        if (ol || matches!(role.as_deref(), Some("heading") | Some("title"))) && !matches!(role.as_deref(), Some("header") | Some("footer")) && key(o.rd.blk_text(b))? == k {
            o.rd.ir.set(b, OUTLINE, Val::Int(1));
            return Ok(());
        }
    }
    Ok(())
}
fn title_heading(o: &mut One, hh: &Hh) -> R<()> {
    let mut hd: Vec<NId> = vec![];
    for &b in &o.blocks {
        if o.rd.blk_t(b) != "p" {
            continue;
        }
        let role = match o.rd.ir.get(b, ROLE) {
            Some(Val::Str(s)) => s.to_string(),
            _ => String::new(),
        };
        if o.rd.ir.gtruthy(b, OUTLINE) || role == "heading" || role == "title" {
            hd.push(b);
        }
    }
    let mut t2 = false;
    if !hd.is_empty() {
        let all2 = hd.iter().all(|&b| matches!(o.rd.ir.get(b, OUTLINE), Some(Val::Int(i)) if *i >= 2));
        if !(hh.title2 && all2) {
            return Ok(());
        }
        t2 = true;
    }
    let any = o.blocks.iter().any(|&b| {
        let tt = o.rd.blk_t(b);
        (tt == "p" || tt == "table") && !matches!(o.rd.ir.get(b, ROLE), Some(Val::Str(s)) if &**s == "header" || &**s == "footer")
    });
    if !any {
        return Ok(());
    }
    let t0 = norm_ws(o.title.as_deref().unwrap_or(""));
    if t0.is_empty() {
        return Ok(());
    }
    let segs: Vec<String> = rxs::split(78, &t0)?.into_iter().filter(|x| !x.is_empty() && !strip(x).is_empty()).map(|x| strip(&x).to_string()).collect();
    if segs.is_empty() {
        return Ok(());
    }
    let longest = |s: &Vec<String>| -> String {
        let mut b = &s[0];
        for x in s {
            if clen(x) > clen(b) {
                b = x;
            }
        }
        b.clone()
    };
    let seg = if t2 {
        if clen(&segs[0]) >= 4 {
            segs[0].clone()
        } else {
            longest(&segs)
        }
    } else if segs.len() > 1 {
        longest(&segs)
    } else {
        segs[0].clone()
    };
    if t2 && rxs::search(82, &t0)? {
        return Ok(());
    }
    if t2 {
        let ls = py_lower(strip(&seg))?;
        let mut set = false;
        for &b in &hd {
            if py_lower(strip(o.rd.blk_text(b)))? == ls {
                set = true;
                break;
            }
        }
        if set {
            return Ok(());
        }
    }
    if t2 {
        if clen(&seg) < 2 || clen(&seg) > 160 || rxs::fullmatch(83, &seg)? {
            return Ok(());
        }
    } else if clen(&seg) < 6 || clen(&seg) > 160 || rxs::fullmatch(84, &seg)? {
        return Ok(());
    }
    if !rxs::search(85, &seg)? || rxs::search(86, &seg)? {
        return Ok(());
    }
    let st = o.rd.ir.new_node(vec![]);
    let n = o.rd.ir.new_node(vec![(T, vstr("p")), (TEXT, vstr(&seg)), (ROLE, vstr("paragraph")), (OUTLINE, Val::Int(1)), (STYLE, Val::Node(st))]);
    o.blocks.insert(0, n);
    Ok(())
}
fn has_h1(data: &[u8]) -> R<bool> {
    let mut out: Vec<u8> = Vec::with_capacity(data.len());
    let n = data.len();
    let mut i = 0;
    while i < n {
        if data[i] == b'<' {
            if data[i..].starts_with(b"<!--") {
                if let Some(p) = memchr::memmem::find(&data[i + 4..], b"-->") {
                    i = i + 4 + p + 3;
                    continue;
                }
            } else if data[i..].starts_with(b"<script") {
                if let Some(p) = memchr::memmem::find(&data[i + 7..], b"</script>") {
                    i = i + 7 + p + 9;
                    continue;
                }
            }
        }
        out.push(data[i]);
        i += 1;
    }
    let m = out.len();
    let mut k = 0;
    while k + 3 < m + 0 {
        if out[k] == b'<' && (out[k + 1] == b'h' || out[k + 1] == b'H') && out[k + 2] == b'1' {
            let c = out[k + 3];
            if c == b'>' || c == b'/' || is_space(c as char) {
                return Ok(true);
            }
        }
        k += 1;
    }
    Ok(false)
}

pub(crate) fn flags(hc: &mut crate::tir::hc::Hc) -> R<(Hf, Hh, String)> {
    let env = std::env::var("ATPARSER_HCONV").unwrap_or_default();
    let hf = Hf {
        keeprel: hc.on("keeprel")?,
        relnobase: hc.on("relnobase")?,
        mainwide: hc.on("mainwide")?,
        linksp: hc.on("linksp")?,
        inlsp: hc.on("inlsp")?,
        htmlmail0: hc.on("htmlmail0")?,
        mathtex: hc.on("mathtex")? && matches!(hc.fmt.as_deref(), Some("html" | "htm" | "xhtml" | "epub")),
        mainsib: hc.on("mainsib")?,
        htmlrootexpnt: hc.on("htmlrootexpnt")?,
        htmlrootexp: hc.on("htmlrootexp")?,
        htmlmobdup: hc.on("htmlmobdup")?,
        htmlir: hc.on("htmlir")?,
        htmlfilebtn: hc.on("htmlfilebtn")?,
        htmlbr: hc.on("htmlbr")?,
        hlinkonly: hc.on("hlinkonly")?,
        dtsib: hc.on("dtsib")?,
        dtplain: hc.on("dtplain")?,
        crumbcard: hc.on("crumbcard")?,
        alink: hc.on("alink")?,
        navfile: hc.on("navfile")?,
        metachrome: hc.on("metachrome")?,
        mailsplit: hc.on("mailsplit")?,
        emlbrlist: hc.on("emlbrlist")?,
        epubspan: hc.on("epubspan")?,
        epublabel: hc.on("epublabel")?,
        epubbare: hc.on("epubbare")?,
        epubbare2: hc.on("epubbare2")?,
        epubtoclink: hc.on("epubtoclink")?,
        epubhang: hc.on("epubhang")?,
        epubnotes: hc.on("epubnotes")?,
        epubnote: hc.on("epubnote")?,
        epubreflist: hc.on("epubreflist")?,
        epubnum1: hc.on("epubnum1")?,
        epubtabsplit: hc.on("epubtabsplit")?,
        epubdt: hc.on("epubdt")?,
        epubpb: hc.on("epubpb")?,
    };
    let hh = Hh::from_env(&env);
    Ok((hf, hh, env))
}
fn read_text(text: &str, select_main: bool, flat: bool, widen: bool, hf: &Hf, hh: &Hh, env: &str) -> R<One> {
    if text.chars().any(|c| bad_char(c) && !(flat && c == '\u{e000}')) {
        bail!("html: control / private-use chars");
    }
    let mut res = read_one(text, select_main, flat, widen, false, false, hf, hh, env)?;
    if hh.soft && !flat && select_main && widen {
        let (n, tab) = blocks_chars(&res);
        if !tab && n < 50 {
            let mut res2: Option<One> = None;
            if hh.softfoot {
                let r = read_one(text, false, flat, widen, true, true, hf, hh, env)?;
                let (n2, tab2) = blocks_chars(&r);
                if n2 != 0 || tab2 {
                    res2 = Some(r);
                }
            }
            if res2.is_none() {
                res2 = Some(read_one(text, false, flat, widen, true, false, hf, hh, env)?);
            }
            let r2 = res2.unwrap();
            let (n2, tab2) = blocks_chars(&r2);
            if tab2 || n2 > n {
                res = r2;
            }
        }
    }
    Ok(res)
}
pub fn read_html_text_arena(text: &str, select_main: bool, flat: bool, widen: bool, hc: &mut crate::tir::hc::Hc) -> R<(Ir, Vec<NId>)> {
    let (hf, hh, env) = flags(hc)?;
    let res = read_text(text, select_main, flat, widen, &hf, &hh, &env)?;
    Ok((res.rd.ir, res.blocks))
}

pub fn read(cx: &mut ReadCtx) -> R<ReadOut> {
    if !cx.hc.on("encfix")? {
        bail!("html: encfix off");
    }
    let mut t7 = std::time::Instant::now();
    let (hf, hh, env) = flags(cx.hc)?;
    lap(12, &mut t7);
    let data: Rc<Vec<u8>> = match &cx.bytes {
        Some(b) => b.clone(),
        None => match crate::e2e::detect::cached(cx.path) {
            Some(d) => d,
            None => match std::fs::read(cx.path) {
                Ok(d) => Rc::new(d),
                Err(_) => bail!("html: io"),
            },
        },
    };
    lap(0, &mut t7);
    let mut t0 = std::time::Instant::now();
    let text = decode(&data, cx.hc.on("enccp1252")?)?;
    lap(1, &mut t0);
    let mut res = read_text(&text, true, false, true, &hf, &hh, &env)?;
    let mut t6 = std::time::Instant::now();
    let title = res.title.clone().unwrap_or_default();
    if hh.titlec && !has_h1(&data)? {
        title_c(&mut res)?;
        if res.rd.hc("titletop") {
            res.rd.lift_title(&res.blocks, &title)?;
        }
        if res.rd.hc("titleline") {
            res.rd.title_line(&res.blocks, &title)?;
        }
    } else if res.rd.hc("titletop") && res.rd.lift_title(&res.blocks, &title)? {
    } else if hh.title {
        title_heading(&mut res, &hh)?;
    }
    let One { mut rd, mut blocks, title, page_chrome } = res;
    if rd.hc("headfam") {
        rd.section_lines(&blocks)?;
    }
    if rd.hc("toppic") {
        rd.pictures_below_title(&mut blocks);
    }
    if rd.hc("signword") {
        rd.sign_words(&blocks)?;
    }
    for &b in &blocks {
        rd.ir.set(b, PAGE, Val::Int(1));
    }
    let bl = rd.ir.node_list(&blocks);
    let mut meta: Vec<(String, Val)> = vec![
        ("title".to_string(), title.as_deref().map_or(Val::None, vstr)),
        ("author".to_string(), Val::None),
        ("creation date".to_string(), Val::None),
        ("modification date".to_string(), Val::None),
    ];
    if let Some(pc) = page_chrome {
        let v: Vec<Val> = pc.iter().map(|s| vstr(s)).collect();
        let l = rd.ir.new_list(v);
        meta.push(("page chrome".to_string(), Val::List(l)));
    }
    let mut ro = ReadOut::new(rd.ir, bl);
    ro.meta = meta;
    ro.n_pages = Some(1);
    lap(9, &mut t6);
    Ok(ro)
}

pub fn read_html_for_md(text: &str, hc: &mut crate::tir::hc::Hc) -> R<ReadOut> {
    let (hf, hh, env) = flags(hc)?;
    let res = read_text(text, true, false, false, &hf, &hh, &env)?;
    let One { mut rd, blocks, title, page_chrome } = res;
    for &b in &blocks {
        rd.ir.set(b, PAGE, Val::Int(1));
    }
    let bl = rd.ir.node_list(&blocks);
    let mut meta: Vec<(String, Val)> = vec![
        ("title".to_string(), title.as_deref().map_or(Val::None, vstr)),
        ("author".to_string(), Val::None),
        ("creation date".to_string(), Val::None),
        ("modification date".to_string(), Val::None),
    ];
    if let Some(pc) = page_chrome {
        let v: Vec<Val> = pc.iter().map(|s| vstr(s)).collect();
        let l = rd.ir.new_list(v);
        meta.push(("page chrome".to_string(), Val::List(l)));
    }
    let mut ro = ReadOut::new(rd.ir, bl);
    ro.meta = meta;
    ro.n_pages = Some(1);
    Ok(ro)
}

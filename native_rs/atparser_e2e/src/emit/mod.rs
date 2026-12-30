// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
pub mod sheet;
pub mod json;
pub mod tir;
pub(crate) mod hnc;
pub mod md;
pub mod prx;
mod unialpha;

use crate::bail;
use crate::util::{is_space, strip, Bail};
use crate::val::V;
use md::{gint, gt, kids_of, Em, S};
use pyo3::prelude::*;
use pyo3::types::{PyBool, PyDict, PyFloat, PyInt, PyList, PyString, PyTuple};
use std::cell::RefCell;
use std::collections::{BTreeMap, HashMap};
use std::rc::Rc;

pub type R<T> = Result<T, Bail>;

macro_rules! flags {
    ($($f:ident = $n:expr),* $(,)?) => {
        #[derive(Default, Clone)]
        pub struct Flags { $(pub $f: bool),* }
        pub const FLAG_NAMES: &[&str] = &[$($n),*];
        impl Flags {
            pub fn from_vals(v: &[bool]) -> Flags {
                let mut i = 0;
                Flags { $($f: { let x = v.get(i).copied().unwrap_or(false); i += 1; x }),* }
            }
        }
    };
}
flags! {
    alphanest = "alphanest", ampbare = "ampbare", arrowbu = "arrowbu", capfold = "capfold", clauselist = "clauselist", csvcompact = "csvcompact",
    dldotlist = "dldotlist", dldotparent = "dldotparent", dotitem = "dotitem", dotparent = "dotparent", dxrowline = "dxrowline", edgeblank = "edgeblank",
    epubpre = "epubpre", figlegacyid = "figlegacyid", figstd = "figstd", glyphbu = "glyphbu", hlit = "hlit", hwampbare = "hwampbare", hwcompact = "hwcompact",
    hwfig = "hwfig", hwformnote = "hwformnote", hwkeepgrid = "hwkeepgrid", hwkeeptail = "hwkeeptail", hwpcovrow = "hwpcovrow", hwpemptycol = "hwpemptycol",
    hwpemptyrow = "hwpemptyrow", hwpsplit = "hwpsplit", hwpsplit2 = "hwpsplit2", hwunwrap = "hwunwrap", hwunwrapnest = "hwunwrapnest",
    hwxkeepecol = "hwxkeepecol", hwxsplitedge = "hwxsplitedge", lbsplit = "lbsplit", lbsplit2 = "lbsplit2", lbsplit3 = "lbsplit3", leadnest = "leadnest",
    linklabelplain = "linklabelplain", linkmerge = "linkmerge", ltlit = "ltlit", ltmailat = "ltmailat", mailtoplain = "mailtoplain", mathtex = "mathtex",
    obullet = "obullet", odpcompact = "odpcompact", odpfig = "odpfig", odtescsharp = "odtescsharp", odtnodot = "odtnodot", odtpgtab = "odtpgtab",
    onerowtext = "onerowtext", pdfcompact = "pdfcompact", puabu = "puabu", puacell = "puacell", puacirc = "puacirc", r153bnosq = "r153Bnosq",
    ragchart = "ragchart", ragchartnodata = "ragchartnodata", ragcompact = "ragcompact", ragfig = "ragfig", ragkeepalt = "ragkeepalt",
    ragkeepkind = "ragkeepkind", ragnochart = "ragnochart", ragnofig = "ragnofig", rtfcompact = "rtfcompact", subhead = "subhead",
    subheadall = "subheadall", subheadtrail = "subheadtrail", subshort = "subshort", sumdash = "sumdash", wrapcomma = "wrapcomma",
    xlscaption = "xlscaption", xlscompact = "xlscompact", xlsxcaption = "xlsxcaption", hwpmempty = "hwpmempty", hwpmlead = "hwpmlead",
    odpmempty = "odpmempty", odpmlead = "odpmlead", pptmempty = "pptmempty", pptmlead = "pptmlead",
    webamp = "webamp", wordampbare = "wordampbare", linkword = "linkword", celllist = "celllist", fieldrowgrid = "fieldrowgrid", quoteprefix = "quoteprefix",
    lbsplit4 = "lbsplit4", lbexpl = "lbexpl", lbexpl2 = "lbexpl2", listcode = "listcode", csvpagemark = "csvpagemark", hncsym = "hncsym", odscaption = "odscaption",
    slidedash = "slidedash",
}

pub struct Ctx {
    pub fl: Flags,
    pub fmt: Option<String>,
    pub page_size: HashMap<i64, (f64, f64)>,
    pub lettered: bool,
    pub tform: bool,
}

fn pua_str(s: &str) -> Option<String> {
    if !s.chars().any(|c| ('\u{f02b1}'..='\u{f02c4}').contains(&c)) {
        return None;
    }
    Some(s.chars().map(|c| if ('\u{f02b1}'..='\u{f02c4}').contains(&c) { char::from_u32(0x2460 + c as u32 - 0xF02B1).unwrap() } else { c }).collect())
}
fn has_pua(v: &V) -> bool {
    match v {
        V::Str(s) => memchr::memchr(0xF3, s.as_bytes()).is_some() && s.chars().any(|c| ('\u{f02b1}'..='\u{f02c4}').contains(&c)),
        V::List(l) => l.borrow().iter().any(has_pua),
        V::Tuple(t) => t.iter().any(has_pua),
        V::Dict(d) => d.borrow().iter().any(|(_, x)| has_pua(x)),
        _ => false,
    }
}
fn pua_map(v: &V) -> V {
    match v {
        V::Str(s) => match pua_str(s) {
            Some(n) => crate::val::s(&n),
            None => v.clone(),
        },
        V::List(l) => crate::val::list(l.borrow().iter().map(pua_map).collect()),
        V::Tuple(t) => crate::val::tuple(t.iter().map(pua_map).collect()),
        V::Dict(d) => crate::val::dict(d.borrow().iter().map(|(k, x)| (*k, pua_map(x))).collect()),
        _ => v.clone(),
    }
}

#[derive(Clone)]
struct NItem {
    lvl: i64,
    tx: String,
    kind: u8,
}
const K_ALPHA: u8 = 0;
const K_NUM: u8 = 2;
const K_BUL: u8 = 3;
fn ns_kind(t: &str, mk: &str) -> u8 {
    let t = strip(t);
    if prx::ns_alpha(t) {
        K_ALPHA
    } else if prx::ns_dot(t) {
        1
    } else if prx::ns_num(t) || prx::starts_digit(mk) {
        K_NUM
    } else if prx::mk_alpha(mk) {
        K_ALPHA
    } else {
        K_BUL
    }
}
fn ns_lead(t: &str) -> bool {
    let t = t.trim_end_matches(is_space);
    (t.ends_with(':') || t.ends_with('\u{ff1a}')) && crate::util::split_ws_count(t) >= 3
}
fn nest_items(items: &mut Vec<NItem>, lead: bool, alpha: bool) {
    let n = items.len();
    let bump = |items: &mut Vec<NItem>, a: usize, b: usize| {
        for k in a..b {
            items[k].lvl += 1;
        }
    };
    if alpha {
        let mut i = 0;
        while i + 1 < n {
            if items[i].kind == K_NUM {
                let l = items[i].lvl;
                let j = i + 1;
                if items[j].lvl == l && items[j].kind == K_ALPHA && prx::alpha_a(strip(&items[j].tx)) {
                    let mut k = j;
                    while k < n && (items[k].lvl > l || (items[k].lvl == l && items[k].kind == K_ALPHA)) {
                        k += 1;
                    }
                    bump(items, j, k);
                    i = j;
                    continue;
                }
            }
            i += 1;
        }
    }
    if lead {
        let mut i = 0;
        while i + 1 < n {
            if ns_lead(&items[i].tx) && items[i].kind == K_NUM && items[i + 1].lvl < items[i].lvl {
                let tg = items[i + 1].lvl;
                let mut ok = !(i > 0 && items[i - 1].kind == K_NUM && items[i - 1].lvl != tg);
                let mut j = i + 1;
                while ok && j < n && items[j].lvl == tg && items[j].kind != K_NUM {
                    j += 1;
                }
                if ok && j < n && (items[j].kind == K_NUM || items[j].kind == items[i + 1].kind) && items[j].kind != K_BUL && items[j].lvl != tg {
                    ok = false;
                }
                if ok {
                    items[i].lvl = tg;
                }
            }
            let nx_colon = {
                let t = items[i + 1].tx.trim_end_matches(is_space);
                (t.ends_with(':') || t.ends_with('\u{ff1a}')) && !ns_lead(&items[i + 1].tx)
            };
            if ns_lead(&items[i].tx) && items[i + 1].lvl == items[i].lvl && !nx_colon {
                let l = items[i].lvl;
                let kk = items[i].kind;
                let fk = items[i + 1].kind;
                let mut k = i + 1;
                while k < n && items[k].lvl >= l {
                    if kk != K_BUL && items[k].kind == kk {
                        break;
                    }
                    if items[k].lvl == l {
                        if fk != K_BUL && items[k].kind != fk {
                            break;
                        }
                        if kk != K_BUL && items[k].kind == kk {
                            break;
                        }
                        if ns_lead(&items[k].tx) && (fk == K_BUL || items[k].kind != fk) {
                            break;
                        }
                    }
                    k += 1;
                }
                if k < n && items[k].lvl != l && ((kk != K_BUL && items[k].kind == kk) || (fk != K_BUL && items[k].kind == fk)) {
                    i += 1;
                    continue;
                }
                if k > i + 1 {
                    bump(items, i + 1, k);
                }
            }
            i += 1;
        }
    }
}
fn nest_pages(pages: &mut BTreeMap<i64, Vec<String>>, lead: bool, alpha: bool) {
    let order: Vec<i64> = pages.keys().copied().collect();
    let mut seq: Vec<(i64, usize)> = vec![];
    for p in &order {
        for k in 0..pages[p].len() {
            seq.push((*p, k));
        }
    }
    let mut run: Vec<(i64, usize, Vec<String>)> = vec![];
    fn flush(pages: &mut BTreeMap<i64, Vec<String>>, run: &mut Vec<(i64, usize, Vec<String>)>, lead: bool, alpha: bool) {
        if run.len() >= 2 || (run.len() == 1 && pages[&run[0].0][run[0].1].contains('\n')) {
            let mut its: Vec<NItem> = vec![];
            let mut meta: Vec<(i64, usize, String, usize)> = vec![];
            for (p, k, lines) in run.iter() {
                for ln in lines {
                    let (ind, mk, tx) = prx::ns_item(ln).unwrap();
                    its.push(NItem { lvl: (ind / 2) as i64, tx: tx.to_string(), kind: ns_kind(tx, mk) });
                    meta.push((*p, *k, ln.clone(), ind));
                }
            }
            let old: Vec<i64> = its.iter().map(|x| x.lvl).collect();
            nest_items(&mut its, lead, alpha);
            if its.iter().map(|x| x.lvl).collect::<Vec<_>>() != old {
                let mut by: Vec<((i64, usize), Vec<String>)> = vec![];
                for (x, (p, k, ln, ind)) in its.iter().zip(meta.iter()) {
                    let s = if x.lvl != (*ind / 2) as i64 { format!("{}{}", "  ".repeat(x.lvl.max(0) as usize), ln.trim_start_matches(' ')) } else { ln.clone() };
                    match by.iter_mut().find(|e| e.0 == (*p, *k)) {
                        Some(e) => e.1.push(s),
                        None => by.push(((*p, *k), vec![s])),
                    }
                }
                for ((p, k), ls) in by {
                    pages.get_mut(&p).unwrap()[k] = ls.join("\n");
                }
            }
        }
        run.clear();
    }
    for (p, k) in seq {
        let t = &pages[&p][k];
        if !strip(t).is_empty() && !prx::lstrip_ws(t).starts_with('<') && t.split('\n').all(|l| prx::ns_item(l).is_some()) {
            run.push((p, k, t.split('\n').map(str::to_owned).collect()));
        } else {
            flush(pages, &mut run, lead, alpha);
        }
    }
    flush(pages, &mut run, lead, alpha);
}

fn starts_hash_lt_pipe(b: &str) -> bool {
    let t = prx::lstrip_ws(b);
    t.starts_with('#') || t.starts_with('<') || t.starts_with('|')
}
fn clause_split(mds: &[String]) -> Vec<String> {
    let mut res: Vec<String> = vec![];
    for b in mds {
        if !b.contains('\n') || starts_hash_lt_pipe(b) {
            res.push(b.clone());
            continue;
        }
        let lines: Vec<&str> = b.split('\n').collect();
        let mut done = false;
        for k in 1..lines.len() {
            if let Some((ind, _)) = prx::cl_circ(lines[k]) {
                if ind >= 2 && prx::cl_circ(lines[k - 1]).is_none() && (prx::cl_num(lines[k - 1]) || prx::cl_han(lines[k - 1]) || prx::lstrip_ws(lines[k - 1]).starts_with("- ")) {
                    let n = ind;
                    res.push(lines[..k].join("\n"));
                    let pre = " ".repeat(n);
                    let rest: Vec<String> = lines[k..].iter().map(|x| if x.starts_with(&pre) { x[n..].to_string() } else { x.to_string() }).collect();
                    res.extend(clause_split(&[rest.join("\n")]));
                    done = true;
                    break;
                }
            }
        }
        if !done {
            res.push(b.clone());
        }
    }
    res
}
fn clause_pages(pages: &BTreeMap<i64, Vec<String>>) -> BTreeMap<i64, Vec<String>> {
    let order: Vec<i64> = pages.keys().copied().collect();
    let mut mds: Vec<String> = vec![];
    let mut pgs: Vec<i64> = vec![];
    for p in &order {
        for b in &pages[p] {
            let parts = clause_split(std::slice::from_ref(b));
            for x in parts {
                mds.push(x);
                pgs.push(*p);
            }
        }
    }
    enum O {
        T(String),
        Run(Vec<String>),
    }
    let mut out: Vec<O> = vec![];
    let mut outp: Vec<i64> = vec![];
    let mut run: Option<usize> = None;
    let mut seen_num = false;
    for (bi, b) in mds.iter().enumerate() {
        let pg = pgs[bi];
        let lines: Vec<&str> = b.split('\n').collect();
        if strip(b).is_empty() || starts_hash_lt_pipe(b) {
            run = None;
            out.push(O::T(b.clone()));
            outp.push(pg);
            continue;
        }
        if prx::cl_circ(lines[0]).is_some() && !prx::lstrip_ws(lines[0]).starts_with('#') {
            let mut nl: Vec<String> = vec![];
            for ln in &lines {
                match prx::cl_circ(ln) {
                    Some((ind, c)) => nl.push(format!("{}{}", " ".repeat(ind), c)),
                    None => nl.push(ln.to_string()),
                }
            }
            if run.is_none() {
                out.push(O::Run(vec![]));
                outp.push(pg);
                run = Some(out.len() - 1);
            }
            seen_num = nl.iter().any(|x| prx::cl_num(x) && x.starts_with(' '));
            if let O::Run(r) = &mut out[run.unwrap()] {
                r.extend(nl);
            }
            continue;
        }
        if run.is_some()
            && lines.iter().all(|x| prx::cl_num(x) || prx::cl_han(x) || x.starts_with("  "))
            && (prx::cl_num(lines[0]) || prx::cl_han(lines[0]))
        {
            let ri = run.unwrap();
            for ln in &lines {
                let s = if ln.starts_with(' ') {
                    format!("  {}", ln)
                } else if prx::cl_num(ln) {
                    seen_num = true;
                    format!("  {}", ln)
                } else {
                    format!("{}{}", if seen_num { "    " } else { "  " }, ln)
                };
                if let O::Run(r) = &mut out[ri] {
                    r.push(s);
                }
            }
            continue;
        }
        run = None;
        out.push(O::T(b.clone()));
        outp.push(pg);
    }
    let mut res: BTreeMap<i64, Vec<String>> = order.iter().map(|p| (*p, vec![])).collect();
    for (o, p) in out.into_iter().zip(outp) {
        let s = match o {
            O::T(s) => s,
            O::Run(r) => r.join("\n"),
        };
        res.get_mut(&p).unwrap().push(s);
    }
    res
}

fn is_word(c: char) -> bool {
    crate::unitab2::is_w(c)
}
fn find_b(c: &[char], needle: &[char], from: usize) -> Option<usize> {
    let n = needle.len();
    let mut i = from;
    while i + n <= c.len() {
        if c[i..i + n] == *needle && (i == 0 || !is_word(c[i - 1])) {
            return Some(i);
        }
        i += 1;
    }
    None
}
fn add_ids(text: &str, fmt: &str, counters: &mut Vec<(String, i64)>, legacy: bool) -> R<String> {
    if !text.contains('<') {
        return Ok(text.to_string());
    }
    if text.contains('\u{130}') || text.contains('\u{131}') {
        bail!("ci-exotic");
    }
    {
        let tb = text.as_bytes();
        let mut any = false;
        let mut p = 0usize;
        while let Some(o) = memchr::memchr(b'<', &tb[p..]) {
            let q = p + o;
            if q + 7 <= tb.len() && tb[q + 1..q + 7].eq_ignore_ascii_case(b"figure") {
                any = true;
                break;
            }
            p = q + 1;
        }
        if !any {
            return Ok(text.to_string());
        }
    }
    let c: Vec<char> = text.chars().collect();
    let n = c.len();
    let fig: Vec<char> = "<figure".chars().collect();
    let kind_pat: Vec<char> = "data-kind=\"".chars().collect();
    let src_pat: Vec<char> = "data-src=\"".chars().collect();
    let mut out = String::with_capacity(text.len() + 64);
    let mut i = 0;
    let mut last = 0;
    while i < n {
        if c[i] == '<' && i + 7 <= n && (0..7).all(|k| c[i + k].to_ascii_lowercase() == fig[k]) && (i + 7 >= n || !is_word(c[i + 7])) {
            let mut j = i + 7;
            while j < n && c[j] != '<' && c[j] != '>' {
                j += 1;
            }
            if j < n && c[j] == '>' && j - (i + 7) <= 3000 {
                let a_chars: Vec<char> = c[i + 7..j].to_vec();
                let mut a: String = a_chars.iter().collect();
                let km = find_b(&a_chars, &kind_pat, 0).and_then(|p| {
                    let s = p + kind_pat.len();
                    a_chars[s..].iter().position(|&x| x == '"').map(|e| a_chars[s..s + e].iter().collect::<String>())
                });
                let kind = km.clone().unwrap_or_else(|| "image".to_string());
                let cnt = match counters.iter_mut().find(|e| e.0 == kind) {
                    Some(e) => {
                        e.1 += 1;
                        e.1
                    }
                    None => {
                        counters.push((kind.clone(), 1));
                        1
                    }
                };
                if km.is_none() {
                    a = format!(" data-kind=\"image\"{}", a);
                }
                if legacy && (fmt == "doc" || fmt == "xls" || fmt == "ppt") {
                    let ac: Vec<char> = a.chars().collect();
                    if lo_path_find(&ac, 0).is_some() {
                        let mut o = String::new();
                        let mut p = 0;
                        while let Some((s, e)) = lo_path_find(&ac, p) {
                            o.extend(ac[p..s].iter());
                            p = e;
                        }
                        o.extend(ac[p..].iter());
                        a = o.trim_end_matches(is_space).to_string();
                    }
                }
                let ac: Vec<char> = a.chars().collect();
                let rep = if find_b(&ac, &src_pat, 0).is_some() || (fmt == "pdf" && a.contains("data-bbox")) {
                    format!("<figure{}>", a)
                } else {
                    format!("<figure{} data-src=\"{}:{}/{}\">", a.trim_end_matches(is_space), fmt, kind, cnt)
                };
                out.extend(c[last..i].iter());
                out.push_str(&rep);
                i = j + 1;
                last = i;
                continue;
            }
        }
        i += 1;
    }
    out.extend(c[last..].iter());
    Ok(out)
}
fn lo_path_find(c: &[char], from: usize) -> Option<(usize, usize)> {
    let pat: Vec<char> = "data-src=\"".chars().collect();
    let mut f = from;
    while let Some(p) = find_b(c, &pat, f) {
        let mut q = p + pat.len();
        let rest: String = c[q..].iter().take(40).collect();
        let mut ok = false;
        for w in ["word/", "xl/", "ppt/"] {
            if let Some(r1) = rest.strip_prefix(w) {
                for m in ["media/", "charts/", "embeddings/", "drawings/"] {
                    if r1.starts_with(m) {
                        q += w.chars().count() + m.chars().count();
                        ok = true;
                        break;
                    }
                }
                if ok {
                    break;
                }
            }
        }
        if ok {
            if let Some(e) = c[q..].iter().position(|&x| x == '"') {
                return Some((p, q + e + 1));
            }
        }
        f = p + 1;
    }
    None
}

pub fn md_text(page_mds: &[(i64, String)]) -> String {
    let mut s = page_mds.iter().filter(|(_, m)| !m.is_empty()).map(|(_, m)| m.as_str()).collect::<Vec<_>>().join("\n\n");
    s.push('\n');
    s
}
fn csv_page(p: i64, m: &str) -> String {
    let bl: Vec<&str> = m.split("\n\n").collect();
    let head = |x: &str| {
        let n = x.len() - x.trim_start_matches('#').len();
        (1..=6).contains(&n) && x[n..].starts_with(' ') && x[n + 1..].chars().next().map_or(false, |c| !is_space(c)) && !x.contains('\n')
    };
    let mut k = 0;
    while k + 1 < bl.len() && head(bl[k]) {
        k += 1;
    }
    let rest = bl[k..].join("\n\n");
    let lead: String = bl[..k].iter().map(|x| format!("{}\n\n", x)).collect();
    format!("{}<!-- page {} -->\n{}{}", lead, p, if rest.starts_with('|') { "\n" } else { "" }, rest)
}
pub fn page_md_text(cx: &Ctx, page_mds: &[(i64, String)]) -> R<String> {
    let f = &cx.fl;
    let fm = cx.fmt.as_deref();
    if fm == Some("odt") && f.odtpgtab {
        bail!("odtpgtab");
    }
    let (ke, kl): (Option<bool>, bool) = match fm {
        Some("hwp") | Some("hwpx") => (Some(f.hwpmempty), f.hwpmlead),
        Some("odp") => (Some(f.odpmempty), f.odpmlead),
        Some("ppt") | Some("pptx") => (Some(f.pptmempty), f.pptmlead),
        _ => (None, false),
    };
    let ke = match ke {
        None => {
            let csv = matches!(fm, Some("csv" | "tsv")) && f.csvpagemark;
            let mut s = page_mds.iter().map(|(p, m)| if csv { csv_page(*p, m) } else { format!("<!-- page {} -->\n{}", p, m) }).collect::<Vec<_>>().join("\n\n");
            s.push('\n');
            return Ok(s);
        }
        Some(k) => k,
    };
    let mut out: Vec<String> = vec![];
    for (p, m) in page_mds {
        if strip(m).is_empty() {
            if !ke {
                out.push(format!("<!-- page {} -->\n{}", p, m));
            }
            continue;
        }
        if kl {
            let bl: Vec<&str> = m.split("\n\n").collect();
            let mut k = 0;
            while k < bl.len() && head_line(bl[k]) && !bl[k].contains('\n') {
                k += 1;
            }
            if 0 < k && k < bl.len() {
                out.push(format!("{}\n\n<!-- page {} -->\n{}", bl[..k].join("\n\n"), p, bl[k..].join("\n\n")));
                continue;
            }
            if k == bl.len() {
                out.push(m.clone());
                continue;
            }
        }
        out.push(format!("<!-- page {} -->\n{}", p, m));
    }
    let mut s = out.join("\n\n");
    s.push('\n');
    Ok(s)
}
fn head_line(b: &str) -> bool {
    let mut it = b.chars();
    let mut k = 0;
    let mut nx = it.next();
    while nx == Some('#') && k < 7 {
        k += 1;
        nx = it.next();
    }
    (1..=6).contains(&k) && nx == Some(' ') && matches!(it.next(), Some(c) if !is_space(c))
}

pub fn md_pages(blocks: &V, cx: &Ctx, do_pua: bool) -> R<(i64, Vec<(i64, String)>)> {
    emit_pages_inner(blocks, cx, do_pua, None)
}
pub fn emit_pages_inner(blocks_in: &V, cx: &Ctx, do_pua: bool, n_pages: Option<i64>) -> R<(i64, Vec<(i64, String)>)> {
    let f = &cx.fl;
    let blocks_v: V = if do_pua { out_chars(cx, blocks_in) } else { blocks_in.clone() };
    let blocks: Vec<V> = match &blocks_v {
        V::List(l) => l.borrow().clone(),
        _ => bail!("blocks-type"),
    };
    let mut em = Em::new(cx);
    if f.dotitem && matches!(cx.fmt.as_deref(), Some("hwp" | "hwpx" | "docx" | "odt" | "rtf" | "doc")) {
        let mut ds: Vec<i64> = vec![];
        for b in &blocks {
            if &*gt(b)? == "p" && &*md::role_of(b) == "paragraph" && !md::gtruthy(b, "list") {
                let tx = match b.get("text") {
                    None | Some(V::None) => None,
                    Some(V::Str(x)) => Some(x),
                    _ => bail!("text-type"),
                };
                if let Some(d) = md::dotted(tx.as_deref()) {
                    ds.push(d);
                }
            }
        }
        if ds.len() >= 2 {
            em.dot_min = ds.iter().min().copied();
        }
        em.dot_list = true;
    }
    let mut order: Vec<(i64, Vec<V>)> = vec![];
    for b in &blocks {
        if &*gt(b)? == "break" {
            continue;
        }
        let p = gint(b, "page", 1)?;
        match order.last_mut() {
            Some(l) if l.0 == p => l.1.push(b.clone()),
            _ => order.push((p, vec![b.clone()])),
        }
    }
    let mut pages: BTreeMap<i64, Vec<String>> = BTreeMap::new();
    sheet::PIPES.with(|v| v.borrow_mut().clear());
    sheet::META_MD.with(|v| *v.borrow_mut() = None);
    for (p, bl) in &order {
        let r = em.blocks_md(bl)?;
        pages.entry(*p).or_default().extend(r.iter().map(|x| x.to_string()));
    }
    let fm = cx.fmt.as_deref();
    if matches!(fm, Some("odt" | "docx" | "rtf" | "doc" | "pptx")) && (f.leadnest || f.alphanest) {
        nest_pages(&mut pages, f.leadnest, f.alphanest);
    }
    if matches!(fm, Some("hwp" | "hwpx" | "docx" | "doc" | "txt")) && f.clauselist {
        if pages.values().flatten().any(|b| memchr::memchr2(0xe2, 0xe3, b.as_bytes()).is_some()) {
            pages = clause_pages(&pages);
        }
    }
    let npg = match n_pages {
        Some(n) if n != 0 => n,
        _ => pages.keys().next_back().copied().unwrap_or(1),
    };
    let pipes: HashMap<String, String> = sheet::PIPES.with(|v| v.borrow_mut().drain(..).collect());
    if pages.values().flatten().any(|b| pipes.contains_key(b)) {
        let all: Vec<String> = (1..=npg)
            .filter_map(|p| pages.get(&p))
            .map(|v| v.iter().filter(|x| !strip(x).is_empty()).map(|x| pipes.get(x).unwrap_or(x).as_str()).collect::<Vec<_>>().join("\n\n"))
            .filter(|m| !m.is_empty())
            .collect();
        sheet::META_MD.with(|v| *v.borrow_mut() = Some(all.join("\n\n") + "\n"));
    }
    let mut page_mds: Vec<(i64, String)> = vec![];
    let mut p = 1;
    while p <= npg {
        let m = match pages.get(&p) {
            Some(v) => v.iter().filter(|x| !strip(x).is_empty()).map(|x| x.as_str()).collect::<Vec<_>>().join("\n\n"),
            None => String::new(),
        };
        page_mds.push((p, m));
        p += 1;
    }
    if f.figstd {
        let mut cnt: Vec<(String, i64)> = vec![];
        let fmt = fm.unwrap_or("doc");
        let mut np = vec![];
        for (p, m) in page_mds {
            let r = add_ids(&m, fmt, &mut cnt, f.figlegacyid)?;
            np.push((p, r));
        }
        page_mds = np;
    }
    Ok((npg, page_mds))
}

thread_local! {
    pub static TIMES: RefCell<(f64, f64)> = RefCell::new((0.0, 0.0));
    static KEYS: RefCell<HashMap<String, &'static str>> = RefCell::new(HashMap::new());
    static LAST: RefCell<String> = RefCell::new(String::new());
}
pub const KEEP_PUB: &[&str] = KEEP;
pub fn intern_pub(k: &str) -> &'static str {
    intern(k)
}
pub fn out_chars(cx: &Ctx, v: &V) -> V {
    if cx.fl.hncsym && matches!(cx.fmt.as_deref(), Some("hwp" | "hwpx")) {
        if has_hnc(v) { hnc_map(v) } else { v.clone() }
    } else if cx.fl.puacirc {
        pua_pub(v)
    } else {
        v.clone()
    }
}
fn has_hnc(v: &V) -> bool {
    match v {
        V::Str(s) => hnc::candidate(s),
        V::List(l) => l.borrow().iter().any(has_hnc),
        V::Tuple(t) => t.iter().any(has_hnc),
        V::Dict(d) => d.borrow().iter().any(|(_, x)| has_hnc(x)),
        _ => false,
    }
}
fn hnc_map(v: &V) -> V {
    match v {
        V::Str(s) => match hnc::text(s) {
            Some(t) => V::Str(std::rc::Rc::from(t)),
            None => v.clone(),
        },
        V::List(l) => crate::val::list(l.borrow().iter().map(hnc_map).collect()),
        V::Tuple(t) => V::Tuple(std::rc::Rc::new(t.iter().map(hnc_map).collect())),
        V::Dict(d) => {
            let out = dict_copy(v);
            for (k, x) in d.borrow().iter() {
                out.set(k, hnc_map(x));
            }
            out
        }
        _ => v.clone(),
    }
}
fn dict_copy(v: &V) -> V {
    v.copy()
}
pub fn pua_pub(v: &V) -> V {
    if has_pua(v) { pua_map(v) } else { v.clone() }
}
const KEEP: &[&str] = &[
    "_dem", "_dupvis", "_keepcols", "_slv", "_srcrows", "_tight", "alt", "bbox", "c", "caption", "cont", "cs", "dashsub", "data", "display", "explicit", "header", "kids",
    "kind", "latex", "level", "links", "list", "marker", "note", "ordered", "page", "pre", "r", "role", "row0", "rows", "rs", "script", "sheet_title", "src", "t", "text", "w",
];
thread_local! {
    static ALLOW: HashMap<&'static str, &'static str> = KEEP.iter().map(|k| (*k, *k)).collect();
    static PKEYS: RefCell<HashMap<usize, (Py<PyAny>, Option<&'static str>)>> = RefCell::new(HashMap::new());
}
fn key_of(ks: &Bound<'_, PyString>) -> R<Option<&'static str>> {
    let addr = ks.as_ptr() as usize;
    if let Some(r) = PKEYS.with(|m| m.borrow().get(&addr).map(|e| e.1)) {
        return Ok(r);
    }
    let kc = ks.to_cow().map_err(|_| Bail("key-surrogate".into()))?;
    let r = ALLOW.with(|a| a.get(&*kc).copied());
    PKEYS.with(|m| {
        let mut m = m.borrow_mut();
        if m.len() < 4096 {
            m.insert(addr, (ks.clone().into_any().unbind(), r));
        }
    });
    Ok(r)
}
fn intern(k: &str) -> &'static str {
    KEYS.with(|m| {
        let mut m = m.borrow_mut();
        if let Some(x) = m.get(k) {
            return *x;
        }
        let l: &'static str = Box::leak(k.to_string().into_boxed_str());
        m.insert(k.to_string(), l);
        l
    })
}
fn panic_msg(e: Box<dyn std::any::Any + Send>) -> String {
    let m = if let Some(s) = e.downcast_ref::<&str>() { s.to_string() } else if let Some(s) = e.downcast_ref::<String>() { s.clone() } else { String::new() };
    format!("panic: {}", m)
}
fn set_last(s: &str) {
    LAST.with(|l| *l.borrow_mut() = s.to_string());
}
fn from_py(o: &Bound<'_, PyAny>, depth: u32) -> R<V> {
    from_py_m(o, depth, false)
}
fn from_py_m(o: &Bound<'_, PyAny>, depth: u32, full: bool) -> R<V> {
    if depth > 300 {
        bail!("deep");
    }
    if o.is_none() {
        return Ok(V::None);
    }
    if let Ok(b) = o.cast::<PyBool>() {
        return Ok(V::Bool(b.is_true()));
    }
    if o.is_instance_of::<PyInt>() {
        return match o.extract::<i64>() {
            Ok(i) => Ok(V::Int(i)),
            Err(_) => Ok(V::Py(Rc::new(o.clone().unbind()))),
        };
    }
    if o.is_instance_of::<PyFloat>() {
        return match o.extract::<f64>() {
            Ok(f) => Ok(V::Float(f)),
            Err(_) => bail!("float"),
        };
    }
    if let Ok(s) = o.cast::<PyString>() {
        return match s.to_cow() {
            Ok(c) => Ok(V::Str(Rc::from(&*c))),
            Err(_) => bail!("surrogate"),
        };
    }
    if o.is_exact_instance_of::<PyList>() {
        let l = o.cast::<PyList>().map_err(|_| Bail("cast".into()))?;
        let mut v = Vec::with_capacity(l.len());
        for x in l.iter() {
            v.push(from_py_m(&x, depth + 1, full)?);
        }
        return Ok(crate::val::list(v));
    }
    if o.is_exact_instance_of::<PyTuple>() {
        let l = o.cast::<PyTuple>().map_err(|_| Bail("cast".into()))?;
        let mut v = Vec::with_capacity(l.len());
        for x in l.iter() {
            v.push(from_py_m(&x, depth + 1, full)?);
        }
        return Ok(crate::val::tuple(v));
    }
    if o.is_exact_instance_of::<PyDict>() {
        let d = o.cast::<PyDict>().map_err(|_| Bail("cast".into()))?;
        let mut v: Vec<(&'static str, V)> = Vec::with_capacity(d.len());
        for (k, x) in d.iter() {
            let ks = match k.cast::<PyString>() {
                Ok(s) => s,
                Err(_) => bail!("dict-key"),
            };
            if full {
                let kc = ks.to_cow().map_err(|_| Bail("key-surrogate".into()))?;
                v.push((intern(&kc), from_py_m(&x, depth + 1, true)?));
            } else if let Some(kk) = key_of(ks)? {
                v.push((kk, from_py_m(&x, depth + 1, false)?));
            }
        }
        if !full && v.is_empty() && d.len() > 0 {
            v.push(("\u{0}x", V::Bool(true)));
        }
        return Ok(crate::val::dict(v));
    }
    Ok(V::Py(Rc::new(o.clone().unbind())))
}
fn mk_ctx(flags: Vec<bool>, fmt: Option<String>, page_size: &Bound<'_, PyAny>, lettered: bool) -> R<Ctx> {
    let mut ps: HashMap<i64, (f64, f64)> = HashMap::new();
    if !page_size.is_none() {
        let d = match page_size.cast::<PyDict>() {
            Ok(d) => d,
            Err(_) => bail!("page-size"),
        };
        for (k, v) in d.iter() {
            let k: i64 = k.extract().map_err(|_| Bail("ps-key".into()))?;
            let (w, h): (f64, f64) = v.extract().map_err(|_| Bail("ps-val".into()))?;
            ps.insert(k, (w, h));
        }
    }
    Ok(Ctx { fl: Flags::from_vals(&flags), fmt, page_size: ps, lettered, tform: false })
}

#[pyfunction]
pub fn emit_flag_names() -> Vec<&'static str> {
    FLAG_NAMES.to_vec()
}
#[pyfunction]
pub fn emit_times() -> (f64, f64) {
    TIMES.with(|t| *t.borrow())
}
#[pyfunction]
pub fn emit_last() -> String {
    LAST.with(|l| l.borrow().clone())
}

#[pyfunction]
#[pyo3(signature = (blocks, fmt, flags, page_size, n_pages, lettered, do_pua, want_page_md))]
#[allow(clippy::too_many_arguments)]
pub fn emit_pages<'py>(
    py: Python<'py>,
    blocks: &Bound<'py, PyAny>,
    fmt: Option<String>,
    flags: Vec<bool>,
    page_size: &Bound<'py, PyAny>,
    n_pages: Option<i64>,
    lettered: bool,
    do_pua: bool,
    want_page_md: bool,
) -> PyResult<Option<Bound<'py, PyAny>>> {
    let res = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| -> R<(i64, Vec<(i64, String)>, Option<String>)> {
        let cx = mk_ctx(flags, fmt, page_size, lettered)?;
        let bv = from_py(blocks, 0)?;
        let (npg, pm) = emit_pages_inner(&bv, &cx, do_pua, n_pages)?;
        let pmt = if want_page_md { Some(page_md_text(&cx, &pm)?) } else { None };
        Ok((npg, pm, pmt))
    }));
    match res {
        Ok(Ok((npg, pm, pmt))) => {
            let lst = PyList::empty(py);
            for (p, m) in pm {
                lst.append((p, m))?;
            }
            Ok(Some((npg, lst, pmt).into_pyobject(py)?.into_any()))
        }
        Ok(Err(b)) => {
            set_last(&b.0);
            Ok(None)
        }
        Err(e) => {
            set_last(&panic_msg(e));
            Ok(None)
        }
    }
}
#[pyfunction]
#[pyo3(signature = (blocks, fmt, flags, page_size, n_pages, lettered, do_pua))]
pub fn emit_md(
    blocks: &Bound<'_, PyAny>,
    fmt: Option<String>,
    flags: Vec<bool>,
    page_size: &Bound<'_, PyAny>,
    n_pages: Option<i64>,
    lettered: bool,
    do_pua: bool,
) -> Option<String> {
    let res = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| -> R<String> {
        let t0 = std::time::Instant::now();
        let cx = mk_ctx(flags, fmt, page_size, lettered)?;
        let bv = from_py(blocks, 0)?;
        let t1 = std::time::Instant::now();
        let (_n, pm) = emit_pages_inner(&bv, &cx, do_pua, n_pages)?;
        let r = md_text(&pm);
        TIMES.with(|t| *t.borrow_mut() = ((t1 - t0).as_secs_f64(), t1.elapsed().as_secs_f64()));
        Ok(r)
    }));
    match res {
        Ok(Ok(s)) => Some(s),
        Ok(Err(b)) => {
            set_last(&b.0);
            None
        }
        Err(e) => {
            set_last(&panic_msg(e));
            None
        }
    }
}
#[pyfunction]
fn emit_dump_doc<'py>(py: Python<'py>, doc: &Bound<'py, PyAny>) -> Option<Bound<'py, pyo3::types::PyBytes>> {
    let res = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| -> R<String> {
        let v = from_py_m(doc, 0, true)?;
        json::dump_doc(&v)
    }));
    match res {
        Ok(Ok(s)) => Some(pyo3::types::PyBytes::new(py, s.as_bytes())),
        Ok(Err(b)) => {
            set_last(&b.0);
            None
        }
        Err(e) => {
            set_last(&panic_msg(e));
            None
        }
    }
}
#[pyfunction]
fn emit_kids<'py>(py: Python<'py>, blocks: &Bound<'py, PyAny>, pua: bool, next_id: i64) -> Option<Bound<'py, PyAny>> {
    let res = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| -> R<(V, i64)> {
        let mut v = from_py_m(blocks, 0, true)?;
        if pua && has_pua(&v) {
            v = pua_map(&v);
        }
        json::json_kids(&v, next_id)
    }));
    match res {
        Ok(Ok((k, n))) => {
            let mut memo = HashMap::new();
            let o = crate::to_py(py, &k, &mut memo).ok()?;
            Some((o, n).into_pyobject(py).ok()?.into_any())
        }
        Ok(Err(b)) => {
            set_last(&b.0);
            None
        }
        Err(e) => {
            set_last(&panic_msg(e));
            None
        }
    }
}
#[pyfunction]
#[pyo3(signature = (blocks, fmt, flags, page_size, n_pages, lettered, do_pua))]
fn emit_md_tir_py(blocks: &Bound<'_, PyAny>, fmt: Option<String>, flags: Vec<bool>, page_size: &Bound<'_, PyAny>, n_pages: Option<i64>, lettered: bool, do_pua: bool) -> Option<String> {
    let res = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| -> R<String> {
        let cx = mk_ctx(flags, fmt, page_size, lettered)?;
        let mut ir = crate::tir::ir::Ir::new();
        let v = crate::tir::conv::Conv::new(&mut ir).val(blocks)?;
        let l = match v {
            crate::tir::ir::Val::List(l) => l,
            _ => bail!("blocks-type"),
        };
        tir::emit_md_tir(&ir, l, &cx, do_pua, n_pages)
    }));
    match res {
        Ok(Ok(s)) => Some(s),
        Ok(Err(b)) => {
            set_last(&b.0);
            None
        }
        Err(e) => {
            set_last(&panic_msg(e));
            None
        }
    }
}
pub fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(emit_md_tir_py, m)?)?;
    m.add_function(wrap_pyfunction!(emit_dump_doc, m)?)?;
    m.add_function(wrap_pyfunction!(emit_kids, m)?)?;
    m.add_function(wrap_pyfunction!(emit_flag_names, m)?)?;
    m.add_function(wrap_pyfunction!(emit_last, m)?)?;
    m.add_function(wrap_pyfunction!(emit_times, m)?)?;
    m.add_function(wrap_pyfunction!(emit_pages, m)?)?;
    m.add_function(wrap_pyfunction!(emit_md, m)?)?;
    Ok(())
}
#[allow(dead_code)]
fn _unused(_: S, _: &V) {
    let _ = kids_of;
}

pub fn from_py_pub(o: &Bound<'_, PyAny>) -> R<V> {
    from_py_m(o, 0, true)
}

pub(crate) fn clause_pages_pub(pages: &BTreeMap<i64, Vec<String>>) -> BTreeMap<i64, Vec<String>> {
    clause_pages(pages)
}

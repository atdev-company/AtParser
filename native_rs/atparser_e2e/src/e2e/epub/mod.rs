// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
pub mod chap;
pub mod css;
pub mod dom;
pub mod marks;
pub mod metatitle;
pub mod notes;
pub mod page;
pub mod pkg;
pub mod pyx;
pub mod toc;
pub mod tocnest2;
pub mod tree;
mod unitab;

use crate::bail;
use crate::e2e::read::*;
use crate::e2e::web;
use crate::e2e::web::dom as wdom;
use crate::e2e::web::rd::{Rd, Wk};
use crate::tir::ir::*;
use crate::tir::sym::*;
use crate::util::{is_space, strip, R};
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

pub(crate) use crate::e2e::web::read::decode;
pub(crate) use pyx::{pdirname, pjoin, pnormpath};

pub(crate) fn xml_doc(data: &[u8]) -> R<roxmltree::Document<'_>> {
    let s = match std::str::from_utf8(data) {
        Ok(s) => s,
        Err(_) => bail!("epub: xml not utf-8"),
    };
    let s = s.strip_prefix('\u{feff}').unwrap_or(s);
    let mut allow_dtd = false;
    if let Some(p) = s.find("<!DOCTYPE") {
        let e = s[p..].find('>').unwrap_or(0);
        if s[p..p + e].contains('[') || s.contains("<!ENTITY") {
            bail!("epub: xml internal subset");
        }
        allow_dtd = true;
    }
    if s.contains("<!doctype") {
        bail!("epub: xml doctype lowercase");
    }
    if let Some(p) = s.find("<?xml") {
        if p < 8 {
            if let Some(e) = s[p..].find("?>") {
                let decl = s[p..p + e].to_ascii_lowercase();
                if let Some(k) = decl.find("encoding") {
                    let rest = &decl[k + 8..];
                    if !(rest.contains("utf-8") || rest.contains("utf8")) {
                        bail!("epub: xml encoding");
                    }
                }
            }
        }
    }
    let opt = roxmltree::ParsingOptions { allow_dtd, ..Default::default() };
    match roxmltree::Document::parse_with_options(s, opt) {
        Ok(d) => Ok(d),
        Err(_) => bail!("epub: xml parse error"),
    }
}
pub(crate) fn xln<'a>(n: roxmltree::Node<'a, '_>) -> &'a str {
    if n.is_element() { n.tag_name().name() } else { "" }
}
pub(crate) fn xattr<'a>(n: roxmltree::Node<'a, '_>, name: &str) -> Option<&'a str> {
    n.attributes().find(|a| a.name() == name).map(|a| a.value())
}
const WHOLE: usize = 20 << 20;

fn rules_of(book: &pkg::Package, name: &str, d: &wdom::Dom, root: wdom::Id, cp: bool, cache: &mut HashMap<String, String>) -> R<String> {
    let mut css = String::new();
    let dir = pdirname(name);
    for e in tree::tagged(d, root, &["link"]) {
        let sheet = book.find(tree::get(d, e, "href"), &dir)?;
        if let Some(sheet) = sheet.filter(|s| !s.is_empty()) {
            if tree::lower(tree::get(d, e, "rel"))? == "stylesheet" {
                if !cache.contains_key(&sheet) {
                    let t = decode(&book.z.read(&sheet)?, cp)?;
                    cache.insert(sheet.clone(), t);
                }
                css.push_str(&cache[&sheet]);
                css.push('\n');
            }
        }
    }
    for e in tree::tagged(d, root, &["style"]) {
        css.push_str(d.text(e));
        css.push('\n');
    }
    Ok(css)
}

struct Env {
    postable: bool,
    countnum: bool,
    edgedepth: bool,
    listlabel: bool,
    hidcss: bool,
    epubrel: bool,
    booktoccount: bool,
    tocnest: bool,
    bookbeside: bool,
}

/// What a page takes from its style sheet text alone. The pages of a book mostly share one sheet, so it is parsed once per book.
struct Sheet {
    css: web::css::CssMap,
    indents: HashMap<String, f64>,
    hidden: Option<(HashMap<String, bool>, HashSet<String>)>,
}

fn walk_page(rd: &mut Rd, root: wdom::Id, css: &str, name: &str, navdoc: bool, on: &Env, sheets: &mut HashMap<String, Sheet>, warnings: &mut Vec<String>) -> R<Wk> {
    let body = tree::body(&rd.dom, root);
    if on.postable {
        web::postable::take(rd, root)?;
    }
    if on.countnum {
        web::csscount::take(&mut rd.dom, root, css)?;
    }
    if !sheets.contains_key(css) {
        let sheet = Sheet {
            css: web::css::parse_css(css, 12.0)?,
            indents: web::webwalk::parse_indents(css)?,
            hidden: if on.hidcss { Some(web::webwalk::parse_hidden(css)?) } else { None },
        };
        sheets.insert(css.to_string(), sheet);
    }
    let sheet = &sheets[css];
    rd.css = sheet.css.clone();
    rd.css_on = !rd.css.is_empty();
    rd.cssind = sheet.indents.clone();
    rd.cas = if on.edgedepth { Some(web::cssbox::Cascade::new(css)?) } else { None };
    rd.labels = if on.listlabel { Some(web::cssbox::Labels::new(css, &rd.dom, root)?) } else { None };
    rd.hidsel = sheet.hidden.clone();
    rd.panels = Default::default();
    rd.faces.clear();
    rd.gc.clear();
    rd.vl.clear();
    rd.terms.clear();
    rd.mlabs.clear();
    rd.inwalk = false;
    rd.bqn = 0;
    rd.bqd = 0;
    rd.root = root;
    rd.epub = true;
    rd.base = if on.epubrel { Some(name.to_string()) } else { None };
    rd.navdoc = navdoc;
    let top = body.unwrap_or(root);
    if navdoc {
        for a in tree::tagged(&rd.dom, top, &["a"]) {
            tree::pop_attr(&mut rd.dom, a, "href");
        }
    }
    if navdoc && on.booktoccount {
        chap::uncount(&mut rd.dom, root)?;
    }
    if let Some(b) = body {
        if on.tocnest && !toc::transform(&mut rd.dom, root, b, css)? {
            warnings.push(format!("tocnest failed {}", name));
        }
    }
    if on.bookbeside {
        page::beside(&mut rd.dom, root, css)?;
    }
    let mut wk = Wk::default();
    rd.walk(&mut wk, top, 0)?;
    Ok(wk)
}

pub fn read(ctx: &mut ReadCtx) -> R<ReadOut> {
    if !ctx.hc.on("encfix")? {
        bail!("epub: encfix off");
    }
    let cp = ctx.hc.on("enccp1252")?;
    let z = super::detect::zip(ctx.path)?;
    let book = pkg::Package::open(z.clone(), cp)?;
    let mut warnings = book.warnings.clone();
    let mut locked: HashSet<String> = HashSet::new();
    if z.has("META-INF/encryption.xml") {
        let b = z.read("META-INF/encryption.xml")?;
        let d = xml_doc(&b)?;
        for c in d.root().descendants() {
            if xln(c) == "CipherReference" {
                if let Some(u) = xattr(c, "URI") {
                    locked.insert(u.to_string());
                }
            }
        }
    }
    let (hf, hh, env) = crate::e2e::web::read::flags(ctx.hc)?;
    let henv = |n: &str| !env.contains(&format!("-html_{}", n));
    let navspine = henv("navspine");
    let on = Env {
        postable: henv("postable"),
        countnum: henv("countnum"),
        edgedepth: henv("edgedepth"),
        listlabel: henv("listlabel"),
        hidcss: henv("hidcss"),
        epubrel: henv("epubrel"),
        booktoccount: ctx.hc.on("booktoccount")?,
        tocnest: ctx.hc.on("tocnest")?,
        bookbeside: ctx.hc.on("bookbeside")?,
    };
    let ready = page::Rules { ruby: ctx.hc.on("bookruby")?, pagemark: ctx.hc.on("bookpagemark")?, picture: ctx.hc.on("bookpicture")? };

    let mut names: Vec<String> = vec![];
    let mut navs: HashSet<String> = HashSet::new();
    for item in &book.order {
        if !pkg::is_page(item)? {
            continue;
        }
        let name = item.name.clone().unwrap_or_default();
        if item.props.iter().any(|p| p == "nav") {
            if !(navspine && book.listed.contains(&name)) {
                continue;
            }
            navs.insert(name.clone());
        }
        let rel = if book.base.is_empty() { name.replace('/', "") } else { name.replace(&format!("{}/", book.base), "") };
        if locked.contains(&name) || locked.contains(&rel) {
            warnings.push(format!("encrypted resource skipped: {}", name));
            continue;
        }
        if names.contains(&name) {
            bail!("epub: page listed twice");
        }
        names.push(name);
    }

    let mut closed: HashSet<(Option<String>, String)> = book.toc.iter().map(|e| (e.name.clone(), e.anchor.clone())).collect();
    closed.extend(book.pages.iter().map(|p| (Some(p.1.clone()), p.2.clone())));
    let mut entries: marks::Entries = HashMap::new();
    for (k, e) in book.toc.iter().enumerate() {
        if let Some(n) = &e.name {
            entries.entry(n.clone()).or_default().push(k);
        }
    }
    let mut listed: HashMap<&str, HashMap<String, String>> = HashMap::new();
    for (number, n, a) in &book.pages {
        listed.entry(n.as_str()).or_default().insert(a.clone(), number.clone());
    }
    let mut total = 0usize;
    for n in &names {
        total += z.idx.get(n).map_or(0, |&k| z.entries[k].usize_);
    }
    if total > WHOLE {
        bail!("epub: very large book");
    }
    let mut docs: Vec<(wdom::Dom, wdom::Id)> = Vec::with_capacity(names.len());
    for n in &names {
        docs.push(pkg::parse_page(&z.read(n)?, cp)?);
    }
    for (n, (d, root)) in names.iter().zip(docs.iter_mut()) {
        let es: Vec<(String, String)> = entries.get(n).map(|v| v.iter().map(|&k| (book.toc[k].label.clone(), book.toc[k].anchor.clone())).collect()).unwrap_or_default();
        page::ready(d, *root, &ready, &es, listed.get(n.as_str()))?;
    }
    if ctx.hc.on("bookbox")? {
        page::boxes(&mut docs)?;
    }
    if ctx.hc.on("bookopening")? {
        let es: Vec<chap::NavEntry> = book.toc.iter().filter_map(|e| {
            let name = e.name.as_deref()?;
            if navs.contains(name) {
                return None;
            }
            let doc = names.iter().position(|n| n == name)?;
            Some(chap::NavEntry { doc, name, anchor: &e.anchor, label: &e.label, depth: e.depth })
        }).collect();
        chap::openings(&mut docs, &es, &book.titles)?;
    }
    if ctx.hc.on("booknotes")? {
        let near = ctx.hc.on("booknotenear")?;
        notes::link(&mut docs, &names, &book, &navs, &closed, near)?;
    }
    if ctx.hc.on("bookline")? {
        for (d, root) in docs.iter_mut() {
            page::lines(d, *root)?;
        }
    }

    let bookpoint = ctx.hc.on("bookpoint")?;
    let booksection = ctx.hc.on("booksection")?;
    let mut rd = crate::e2e::web::read::new_rd(&hf, &hh, &env, false, false);
    let mut blocks: Vec<NId> = vec![];
    let mut css_files: HashMap<String, String> = HashMap::new();
    let mut sheets: HashMap<String, Sheet> = HashMap::new();
    for (k, (d, root)) in docs.into_iter().enumerate() {
        let name = &names[k];
        let page_no = k as i64 + 1;
        let navdoc = navs.contains(name);
        let css = rules_of(&book, name, &d, root, cp, &mut css_files)?;
        rd.dom = d;
        let wk = walk_page(&mut rd, root, &css, name, navdoc, &on, &mut sheets, &mut warnings)?;
        let dir = pdirname(name);
        for &b in &wk.blocks {
            rd.ir.set(b, PAGE, Val::Int(page_no));
            let is_p = rd.blk_t(b) == "p";
            let is_fig = rd.blk_t(b) == "figure";
            let outline = match rd.ir.get(b, OUTLINE) {
                Some(Val::Int(o)) if *o != 0 => Some(*o),
                _ => None,
            };
            if let (true, Some(o)) = (is_p, outline) {
                let cs = rd.css.get(&format!("h{}", o)).copied().unwrap_or_default();
                let dflt = match o {
                    1 => 2.0,
                    2 => 1.5,
                    3 => 1.17,
                    4 => 1.0,
                    5 => 0.83,
                    6 => 0.67,
                    _ => bail!("epub: outline level"),
                };
                let size = match cs.size {
                    Some(s) if s != 0.0 => s,
                    _ => 12.0 * dflt,
                };
                let sn = rd.ir.new_node(vec![(SIZE, Val::Float(size)), (BOLD, Val::Bool(cs.bold.unwrap_or(true)))]);
                rd.ir.set(b, STYLE, Val::Node(sn));
            } else if is_p {
                let role_par = match rd.ir.get(b, ROLE) {
                    Some(Val::Str(s)) => &**s == "paragraph",
                    None => true,
                    _ => false,
                };
                let (has_size, st) = match rd.ir.get(b, STYLE) {
                    Some(Val::Node(sn)) => (rd.ir.get(*sn, SIZE).map_or(false, |v| rd.ir.truthy(v)), Some(*sn)),
                    _ => (false, None),
                };
                if !has_size && role_par {
                    let bold = st.map_or(false, |sn| rd.ir.get(sn, BOLD).map_or(false, |v| rd.ir.truthy(v)));
                    let nn = match st {
                        Some(sn) => rd.ir.dict_copy(sn),
                        None => rd.ir.new_node(vec![]),
                    };
                    rd.ir.set(nn, SIZE, Val::Float(12.0));
                    rd.ir.set(nn, BOLD, Val::Bool(bold));
                    rd.ir.set(b, STYLE, Val::Node(nn));
                }
            }
            if is_fig {
                if let Some(Val::Str(src)) = rd.ir.get(b, SRC).cloned() {
                    if !src.is_empty() && !src.starts_with("svg:") {
                        let ns = pnormpath(&pjoin(&dir, &src));
                        rd.ir.set(b, SRC, crate::e2e::web::rd::vs(&ns));
                    }
                }
            }
        }
        let mut ls = vec![];
        marks::lines(&rd.ir, &wk.blocks, &mut ls)?;
        for &b in &ls {
            if !rd.blk_text(b).contains(page::KEPT) {
                continue;
            }
            let flat = rd.ir.get(b, OUTLINE).map_or(false, |v| rd.ir.truthy(v)) || rd.ir.get(b, LIST).map_or(false, |v| rd.ir.truthy(v)) || matches!(rd.ir.get(b, ROLE), Some(Val::Str(s)) if &**s == "footnote");
            let to = if flat { " " } else { "\n" };
            let clean = |t: &str| {
                let parts: Vec<&str> = t.split(page::KEPT).collect();
                let n = parts.len();
                let parts: Vec<&str> = parts.iter().enumerate().map(|(i, &p)| {
                    let p = if i > 0 { p.trim_start_matches(is_space) } else { p };
                    if i + 1 < n { p.trim_end_matches(is_space) } else { p }
                }).collect();
                parts.join(to)
            };
            let t = strip(&clean(rd.blk_text(b))).to_string();
            rd.ir.set(b, TEXT, crate::e2e::web::rd::vs(&t));
            if let Some(Val::List(l)) = rd.ir.get(b, LINKS).cloned() {
                let v: Vec<Val> = rd.ir.list(l).iter().map(|k| match k {
                    Val::Tuple(t) if !t.is_empty() => {
                        let mut x = (**t).clone();
                        if let Val::Str(s) = &x[0] {
                            x[0] = crate::e2e::web::rd::vs(&clean(s));
                        }
                        Val::Tuple(Rc::new(x))
                    }
                    o => o.clone(),
                }).collect();
                if !v.is_empty() {
                    let nl = rd.ir.new_list(v);
                    rd.ir.set(b, LINKS, Val::List(nl));
                }
            }
        }
        if navdoc && bookpoint {
            let tocl = sym("_tocl");
            let mut ls = vec![];
            marks::lines(&rd.ir, &wk.blocks, &mut ls)?;
            for b in ls {
                if rd.ir.get(b, LIST).map_or(false, |v| rd.ir.truthy(v)) {
                    rd.ir.set(b, tocl, Val::Bool(true));
                }
            }
        }
        if !entries.is_empty() && bookpoint {
            marks::pointers(&mut rd.ir, &wk.blocks, name, &entries, &book.toc, &book)?;
        }
        let heads: Vec<(wdom::Id, usize, i64)> = wk.heads.iter().filter_map(|&(h, rank)| wk.hidx.get(&h).filter(|&&n| n < wk.blocks.len()).map(|&n| (h, n, rank))).collect();
        if let Some(es) = entries.get(name) {
            let hb: Vec<(wdom::Id, NId)> = heads.iter().map(|&(h, n, _)| (h, wk.blocks[n])).collect();
            marks::locate(&mut rd.ir, es, &book.toc, &hb, &rd.dom, root)?;
        }
        if booksection {
            marks::sections(&mut rd.ir, &wk.blocks, &heads, blocks.len(), &rd.dom);
        }
        blocks.extend_from_slice(&wk.blocks);
    }

    let mut ir = std::mem::replace(&mut rd.ir, Ir::new());
    let blocks_l = ir.new_list(blocks.iter().map(|b| Val::Node(*b)).collect());
    if ctx.hc.on("epubmetatitle")? {
        metatitle::metatitle(&mut ir, &blocks, book.title.as_deref())?;
    }
    use crate::e2e::web::rd::vs;
    let ov = |x: &Option<String>| match x {
        Some(s) => vs(s),
        None => Val::None,
    };
    let meta = vec![("title".to_string(), ov(&book.title)), ("author".to_string(), ov(&book.author)), ("creation date".to_string(), ov(&book.date)), ("modification date".to_string(), Val::None)];
    let number = |n: &str| names.iter().position(|x| x == n).map(|k| Val::Int(k as i64 + 1));
    let pair = |e: &pkg::Entry| Val::Tuple(Rc::new(vec![vs(&e.label), Val::Int(e.depth)]));
    let titles: Vec<Val> = book.titles.iter().chain([&book.navtitle]).filter(|t| !t.is_empty()).map(|t| vs(t)).collect();
    let titles = ir.new_list(titles);
    let all: Vec<Val> = book.toc.iter().map(pair).collect();
    let all = ir.new_list(all);
    let mut tp: Vec<i64> = book.marks.iter().filter(|(_, k)| k.contains("titlepage")).filter_map(|(n, _)| names.iter().position(|x| x == n).map(|k| k as i64 + 1)).collect();
    tp.sort_unstable();
    let titlepages = ir.new_list(tp.into_iter().map(Val::Int).collect());
    let contents: Vec<Val> = names.iter().filter(|n| book.nav.as_ref() == Some(n) || book.marks.get(n.as_str()).map_or(false, |k| k.contains("toc"))).filter_map(|n| number(n)).collect();
    let contents = ir.new_list(contents);
    let info = ir.new_node(vec![(sym("titles"), Val::List(titles)), (sym("toc"), Val::List(all)), (sym("titlepages"), Val::List(titlepages)), (sym("contents"), Val::List(contents))]);
    let mut cfg = vec![("_book".to_string(), Val::Node(info))];
    if !book.toc.is_empty() {
        let v: Vec<Val> = book.toc.iter().take(500).map(pair).collect();
        let l = ir.new_list(v);
        cfg.push(("toc".to_string(), Val::List(l)));
    }
    let labels: Vec<Val> = book.toc.iter().take(500).map(|e| vs(&e.label)).collect();
    let labels = ir.new_list(labels);
    let mut out = ReadOut::new(ir, blocks_l);
    out.meta = meta;
    out.n_pages = Some(names.len().max(1) as i64);
    out.page_wh = None;
    out.warnings = warnings;
    out.toc = Some(Val::List(labels));
    out.cfg = cfg;
    Ok(out)
}

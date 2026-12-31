// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use super::styles::*;
use super::OFl;
use crate::bail;
use crate::e2e_ppt::px::*;
use crate::pptx::core::{load_part, py_eq, PyHooks};
use crate::rxp;
use crate::util::*;
use crate::val::*;
use crate::zipr::Zip;
use std::collections::{HashMap, HashSet};

type Key = Option<String>;

pub struct Ctx {
    pub page: i64,
    pub notes: Vec<V>,
    pub endnotes: Vec<V>,
    pub fn_: i64,
    pub en: i64,
    pub counters: HashMap<(Key, i64), i64>,
    pub nonum: i64,
    pub sigmap: Vec<(Vec<(i64, Lvl)>, Key)>,
    pub begun: bool,
    pub turned: u8,
    pub numrun: std::collections::BTreeMap<i64, ((String, String, String, i64), i64, i64)>,
}
impl Ctx {
    pub fn new() -> Ctx {
        Ctx { page: 1, notes: vec![], endnotes: vec![], fn_: 0, en: 0, counters: HashMap::new(), nonum: 0, sigmap: vec![], begun: false, turned: 0, numrun: Default::default() }
    }
}

pub struct Rdr<'a> {
    pub z: &'a Zip,
    pub st: Styles,
    pub f: OFl,
    pub comments: Vec<(String, i64)>,
    pub warnings: Vec<String>,
    pub lb: Vec<[i64; 2]>,
    pub runs: Vec<(bool, bool)>,
    pub ul: [i64; 2],
    pub chk: bool,
    pub fonts: Vec<(String, i64)>,
    pub enum_tail: bool,
    pub npara: i64,
    pub hooks: Option<&'a crate::e2e_ppt::chart::RsHooks>,
    pub styles_root: Option<N<'a>>,
    pub content: N<'a>,
}

pub const SOFT: u8 = 1;
pub const HARD: u8 = 2;
impl Ctx {
    pub fn turn(&mut self, kind: u8, on: bool) -> bool {
        if !on {
            self.page += 1;
            return true;
        }
        let new = self.begun && (self.turned == 0 || self.turned & kind != 0);
        if new {
            self.page += 1;
            self.turned = kind;
        } else if self.begun {
            self.turned |= kind;
        }
        new
    }
    pub fn printed(&mut self) {
        self.begun = true;
        self.turned = 0;
    }
}

type Sizes = Vec<((f64, bool), i64)>;
type Objs = Vec<(usize, V)>;

fn numfmt_name(f: &str) -> &'static str {
    match f {
        "1" => "DIGIT",
        "a" => "LATIN_SMALL",
        "A" => "LATIN_CAPITAL",
        "i" => "ROMAN_SMALL",
        "I" => "ROMAN_CAPITAL",
        "가, 나, 다, ..." => "HANGUL_SYLLABLE",
        "①, ②, ③, ..." => "CIRCLED_DIGIT",
        "ㄱ, ㄴ, ㄷ, ..." => "HANGUL_JAMO",
        _ => "DIGIT",
    }
}
fn numfmt(n: i64, f: &str) -> R<String> {
    if n > 100000 || n < -100000000 {
        bail!("numfmt range");
    }
    crate::styles::numfmt_fmt(n, f)
}
fn py_upper(s: &str) -> R<String> {
    crate::pptx::rx::upper_safe(s)
}
fn sup_wrap(s: &str) -> String {
    let core = strip(s);
    let lead = &s[..s.len() - lstrip(s).len()];
    let trail = &s[rstrip(s).len()..];
    let mut o = String::new();
    o.push_str(lead);
    o.push('\u{fff9}');
    o.push_str(core.trim_end_matches(')'));
    if core.ends_with(')') {
        o.push('\u{fffa}');
        o.push(')');
    }
    o.push('\u{fffb}');
    o.push_str(trail);
    o
}
fn clean(s: &str) -> String {
    crate::docx::clean(s)
}
fn pstr(s: &str) -> V {
    V::Str(std::rc::Rc::from(s))
}
fn is_t(b: &V, t: &str) -> bool {
    &*b.text("t") == t
}
fn has_text(x: &V) -> bool {
    match x.get("text") {
        Some(V::Str(s)) => !blank(&s),
        _ => false,
    }
}
fn cell_i(c: &V, k: &str) -> i64 {
    match c.get(k) {
        Some(V::Int(i)) => i,
        _ => 0,
    }
}
fn bv_get(c: &V) -> Option<[bool; 4]> {
    match c.get("bv") {
        Some(V::Tuple(t)) => {
            let mut o = [false; 4];
            for (i, x) in t.iter().enumerate().take(4) {
                o[i] = matches!(x, V::Bool(true));
            }
            Some(o)
        }
        _ => None,
    }
}
fn kids_of(c: &V) -> Vec<V> {
    match c.get("kids") {
        Some(l @ V::List(_)) => l.items(),
        _ => vec![],
    }
}
fn cell_has_content(cell: &V) -> bool {
    for k in kids_of(cell) {
        let t = k.text("t");
        let role_comment = k.str_of("role").map_or(false, |r| &*r == "comment");
        if &*t == "p" && !blank(&k.text("text")) && !role_comment {
            return true;
        }
        if matches!(&*t, "table" | "figure" | "eq") {
            return true;
        }
        if &*t == "box" && cell_has_content(&k) {
            return true;
        }
    }
    false
}
fn cell_empty(c: &V) -> bool {
    kids_of(c).iter().all(|k| blank(&k.text("text")) && is_t(k, "p"))
}
fn row_empty(g: &[V]) -> bool {
    g.iter().all(cell_empty)
}

impl<'a> Rdr<'a> {
    fn add(&mut self, s: String, buf: &mut Vec<String>, sizes: &mut Sizes, pstyle: &Key, span: Option<&Vec<String>>) -> R<()> {
        if s.is_empty() {
            return Ok(());
        }
        buf.push(s.clone());
        let mut st = self.st.resolve(pstyle);
        if let Some(sp) = span {
            for sn in sp {
                if !sn.is_empty() && Some(sn) != pstyle.as_ref() {
                    let o = self.st.overlay(&Some(sn.clone()));
                    if let Some(v) = o.size {
                        st.size = v;
                    }
                    if let Some(v) = o.bold {
                        st.bold = v;
                    }
                    if let Some(v) = o.italic {
                        st.italic = v;
                    }
                    if let Some(v) = &o.font {
                        st.font = v.clone();
                    }
                    if let Some(v) = &o.fonta {
                        st.fonta = v.clone();
                    }
                    if o.hidden {
                        st.hidden = true;
                    }
                    if let Some(v) = o.underline {
                        st.underline = v;
                    }
                    if let Some(v) = o.caps {
                        st.caps = v;
                    }
                    if let Some(v) = o.sup {
                        st.sup = v;
                    }
                }
            }
        }
        if st.hidden {
            buf.pop();
            return Ok(());
        }
        let mut s = s;
        if st.sup && self.f.pseudofn && rxp!(r"\d{1,3}").full(strip(&s))? {
            s = sup_wrap(&s);
            *buf.last_mut().unwrap() = s.clone();
        }
        if st.caps && self.f.caps {
            let up = py_upper(&s)?;
            if s != up && !self.f.odpnocaps {
                s = up;
                *buf.last_mut().unwrap() = s.clone();
            }
        }
        let n = clen(strip(&s)) as i64;
        let k = (st.size, st.bold);
        {
            let cjk = s.chars().filter(|c| is_cjk(*c)).count() as i64;
            let f = if 2 * cjk >= n && !st.fonta.is_empty() { st.fonta.clone() } else { st.font.clone() };
            match self.fonts.iter_mut().find(|e| e.0 == f) {
                Some(e) => e.1 += n,
                None => self.fonts.push((f, n)),
            }
        }
        match sizes.iter_mut().find(|e| e.0 == k) {
            Some(e) => e.1 += n,
            None => sizes.push((k, n)),
        }
        let li = if st.bold { 0 } else { 1 };
        self.lb.last_mut().unwrap()[li] += n;
        if n > 0 {
            let l = rxp!(r"[^\W\d_]").search(&s)?;
            self.runs.push((st.bold, l));
        }
        self.ul[1] += n;
        if st.underline {
            self.ul[0] += n;
        }
        Ok(())
    }

    fn inline(&mut self, el: N<'_>, ctx: &mut Ctx, buf: &mut Vec<String>, links: &mut Vec<V>, sizes: &mut Sizes, objs: &mut Objs, pstyle: &Key, span: Option<&Vec<String>>) -> R<()> {
        let t = text_of(el);
        if !t.is_empty() {
            self.add(t, buf, sizes, pstyle, span)?;
        }
        for c in kids(el) {
            let n = ln(c);
            if n == "span" {
                let mut sub = vec![];
                let sn = att(c, "style-name");
                let mut chain: Vec<String> = span.cloned().unwrap_or_default();
                if let Some(s) = sn {
                    chain.push(s.to_string());
                }
                self.inline(c, ctx, &mut sub, links, sizes, objs, pstyle, if chain.is_empty() { None } else { Some(&chain) })?;
                buf.push(sub.concat());
            } else if n == "a" {
                let mut sub = vec![];
                self.inline(c, ctx, &mut sub, links, sizes, objs, pstyle, span)?;
                let t = sub.concat();
                buf.push(t.clone());
                let href = atd(c, "href", "");
                if (href.starts_with("http") || href.starts_with("mailto")) && !blank(&t) {
                    links.push(tuple(vec![pstr(strip(&t)), pstr(href)]));
                }
            } else if n == "s" {
                let k = oint(c, "c")?;
                if k > 1_000_000 {
                    bail!("s count");
                }
                let sp = if k > 0 { " ".repeat(k as usize) } else { String::new() };
                self.add(sp, buf, sizes, pstyle, span)?;
            } else if n == "tab" {
                self.add("\t".into(), buf, sizes, pstyle, span)?;
            } else if n == "line-break" {
                self.add("\n".into(), buf, sizes, pstyle, span)?;
                self.lb.push([0, 0]);
            } else if n == "soft-page-break" {
                if !self.runs.is_empty() {
                    ctx.printed();
                }
                ctx.turn(SOFT, self.f.odtturn);
            } else if n == "note" {
                let cls = atd(c, "note-class", "footnote");
                let mark;
                if cls == "footnote" {
                    ctx.fn_ += 1;
                    mark = format!("[^{}]", ctx.fn_);
                } else {
                    ctx.en += 1;
                    mark = format!("[^e{}]", ctx.en);
                }
                buf.push(mark.clone());
                let mut tmp: Vec<V> = vec![];
                let nb = child(c, "note-body");
                let mut c2 = Ctx::new();
                self.container(nb, &mut c2, &mut tmp)?;
                let txt: Vec<String> = tmp.iter().filter(|b| is_t(b, "p")).map(|b| b.text("text").to_string()).collect();
                let txt = strip(&txt.join(" ")).to_string();
                let nbk = dict(vec![
                    ("t", s("p")),
                    ("text", pstr(&format!("{}: {}", mark, txt))),
                    ("role", s(if cls == "footnote" { "footnote" } else { "endnote" })),
                    ("style", dict(vec![])),
                ]);
                if cls == "footnote" {
                    ctx.notes.push(nbk);
                } else {
                    ctx.endnotes.push(nbk);
                }
            } else if n == "annotation" {
                let mut parts: Vec<String> = vec![];
                for x in iter_el(c) {
                    if matches!(ln(x), "p" | "span") {
                        let t = text_of(x);
                        if !t.is_empty() {
                            parts.push(t);
                        }
                    }
                }
                let t = strip(&parts.join(" ")).to_string();
                if !t.is_empty() {
                    self.comments.push((t, ctx.page));
                }
            } else if n == "frame" {
                for b in self.frame(c, ctx)? {
                    objs.push((clen(&buf.concat()), b));
                }
            } else if matches!(n, "custom-shape" | "rect") && std::env::var("ATPARSER_ODF_CHK").map_or(true, |v| v != "0") && self.ul[1] == 0 && checkbox_shape(c)? {
                self.chk = true;
            } else if n == "drop-down" && kids(c).iter().any(|x| ln(*x) == "label") {
                let labs: Vec<N> = kids(c).into_iter().filter(|x| ln(*x) == "label").collect();
                let sel = labs.iter().find(|x| at(**x, "current-selected") == Some("true")).copied().unwrap_or(labs[0]);
                let v = att(sel, "value").unwrap_or("").to_string();
                self.add(v, buf, sizes, pstyle, span)?;
            } else if matches!(n, "change" | "change-start" | "change-end" | "bookmark" | "bookmark-start" | "bookmark-end" | "reference-mark" | "annotation-end" | "soft-page-break") {
            } else if n == "ruby-text" {
            } else {
                let mut sub = vec![];
                self.inline(c, ctx, &mut sub, links, sizes, objs, pstyle, None)?;
                buf.push(sub.concat());
            }
            let tl = tail_of(c);
            if !tl.is_empty() {
                self.add(tl, buf, sizes, pstyle, span)?;
            }
        }
        Ok(())
    }

    fn named_parent(&self, sname: &Key) -> String {
        let mut seen: HashSet<String> = HashSet::new();
        let mut cur = sname.clone();
        loop {
            let n = match &cur {
                Some(n) if !n.is_empty() => n.clone(),
                _ => break,
            };
            let d = match self.st.st.get(&Some(n.clone())) {
                Some(d) => d,
                None => break,
            };
            if !seen.insert(n) {
                break;
            }
            if !d.auto {
                return d.display.clone().unwrap_or_default();
            }
            cur = d.parent.clone();
        }
        String::new()
    }

    fn body_like(&self, sname: &Key, text: &str) -> bool {
        let st = self.st.resolve(sname);
        (st.size - self.st.default_size).abs() < 0.6 && !st.bold && clen(text) > 80
    }

    fn outline_lvl(&self, sname: &Key) -> R<Option<i64>> {
        if let Some(io) = self.st.p_outline(sname) {
            if isdigit(&io)? {
                let v = match py_int(&io)? {
                    Some(v) => v,
                    None => bail!("outline int"),
                };
                if (1..=6).contains(&v) {
                    return Ok(Some(v));
                }
            }
        }
        Ok(None)
    }

    pub(super) fn place_at(&self, sh: N<'_>) -> R<Option<V>> {
        let v = [at(sh, "x"), at(sh, "y"), at(sh, "width"), at(sh, "height")];
        if v.iter().any(|x| x.is_none()) {
            return Ok(None);
        }
        let mut top = sh;
        let mut p = sh.parent();
        while let Some(g) = p {
            if g.is_element() && ln(g) == "g" {
                top = g;
            }
            p = g.parent();
        }
        let mut o = vec![tuple(vec![V::Int(self.npara), ostr(at(top, "anchor-type"))])];
        for x in v {
            o.push(V::Float(length_pt(x)?));
        }
        Ok(Some(tuple(o)))
    }

    pub fn para(&mut self, p: N<'_>, ctx: &mut Ctx, list_info: Option<V>) -> R<Vec<V>> {
        self.npara += 1;
        let sname: Key = at(p, "style-name").map(String::from);
        if self.st.p_break(&sname) || (self.st.prop(&sname, |s| if s.master { Some(true) } else { None }).is_some() && self.f.odtturn) {
            ctx.turn(HARD, self.f.odtturn);
        }
        let outer = (self.ul, std::mem::take(&mut self.runs), std::mem::take(&mut self.lb), self.chk, std::mem::take(&mut self.fonts));
        let mut buf: Vec<String> = vec![];
        let mut links: Vec<V> = vec![];
        let mut sizes: Sizes = vec![];
        let mut objs: Objs = vec![];
        self.ul = [0, 0];
        self.runs = vec![];
        self.lb = vec![[0, 0]];
        self.chk = false;
        self.fonts = vec![];
        self.inline(p, ctx, &mut buf, &mut links, &mut sizes, &mut objs, &sname, None)?;
        ctx.printed();
        let is_h = ln(p) == "h";
        let is_p = ln(p) == "p";
        let mut list_info = list_info;
        if self.chk && list_info.is_none() && !is_h {
            list_info = Some(dict(vec![("level", V::Int(0)), ("ordered", V::Bool(false)), ("marker", s("•")), ("explicit", V::Bool(true))]));
        }
        let raw = buf.concat();
        let text = clean(&raw);
        let mut st = self.st.resolve(&sname);
        if !sizes.is_empty() {
            let mut best = 0;
            for (i, e) in sizes.iter().enumerate() {
                if e.1 > sizes[best].1 {
                    best = i;
                }
            }
            let (sz, mut b) = sizes[best].0;
            if b && self.f.odtmixbold && !is_h {
                let rb = &self.runs;
                let fb = rb.iter().position(|r| r.0);
                let lb_ = rb.iter().rposition(|r| r.0);
                if let (Some(fbv), Some(lbv)) = (fb, lb_) {
                    if fbv == 0 && lbv == rb.len() - 1 && rb[fbv..=lbv].iter().any(|r| !r.0 && r.1) {
                        b = false;
                    }
                }
            }
            st.size = sz;
            st.bold = b;
        }
        if self.f.odtrunfont && self.fonts.iter().any(|e| e.1 != 0) {
            let mut best = 0;
            for (i, e) in self.fonts.iter().enumerate() {
                if e.1 > self.fonts[best].1 {
                    best = i;
                }
            }
            st.font = self.fonts[best].0.clone();
        }
        let mut res: Vec<V> = vec![];
        if !blank(&text) {
            let en = std::mem::replace(&mut self.enum_tail, rxp!(r"[;,]\s*(?:and/or|and|or)\s*$", I).search(&text)?);
            let links_v = if links.is_empty() { V::None } else { list(links) };
            let left = {
                let v = self.st.p_left(&sname).filter(|v| *v != 0.0);
                if self.f.odtfirstline {
                    let ind = self.st.p_indent(&sname).filter(|v| *v != 0.0).unwrap_or(0.0).min(0.0);
                    match v {
                        Some(v) => V::Float(v + ind),
                        None if ind != 0.0 => V::Float(ind),
                        None => V::Float(0.0),
                    }
                } else {
                    match v {
                        Some(v) => V::Float(v),
                        None => V::Int(0),
                    }
                }
            };
            let align = py_upper(&self.st.p_align(&sname).unwrap_or_default())?;
            let mut blk = dict(vec![
                ("t", s("p")),
                ("text", pstr(&text)),
                ("role", s("paragraph")),
                ("page", V::Int(ctx.page)),
                ("links", links_v),
                (
                    "style",
                    dict(vec![
                        ("size", V::Float(st.size)),
                        ("bold", V::Bool(st.bold)),
                        ("italic", V::Bool(st.italic)),
                        ("font", pstr(&st.font)),
                        ("underline", V::Bool(self.ul[1] > 0 && (self.ul[0] as f64) >= 0.9 * (self.ul[1] as f64))),
                    ]),
                ),
                ("pinfo", dict(vec![("left", left), ("align", pstr(&align)), ("style_name", pstr(&if self.f.odtstyname { self.named_parent(&sname) } else { self.st.p_display(&sname).unwrap_or_default() })), ("pstyle", pstr(&self.named_parent(&sname))), ("auto", pstr(&self.st.p_display(&sname).unwrap_or_default()))])),
            ]);
            let mut blk_opt: Option<V> = None;
            let raw_t = raw.trim_matches(|c| c == '\t' || c == ' ');
            let _ = raw_t;
            if raw.trim_end_matches(|c| c == '\t' || c == ' ').contains('\t') && !is_h && list_info.is_none() {
                let rs = strip(&raw);
                if raw.trim_matches(|c| c == '\t' || c == ' ').contains('\t') {
                    let cols: Vec<V> = split_tabs(rs).iter().map(|x| pstr(&clean(x))).collect();
                    blk.set("cols", list(cols));
                }
                let start = self.st.p_indent(&sname).unwrap_or(0.0);
                let gaps: Vec<V> = tab_gaps(rs).into_iter().map(V::Int).collect();
                let lead = raw.chars().take_while(|c| is_space(*c)).filter(|c| *c == '\t').count() as i64;
                let mut stops = self.st.prop(&sname, |s| s.tabs.clone()).unwrap_or_default();
                if start < 0.0 && 0.0 > start && !stops.contains(&(0.0, 'l')) {
                    stops.push((0.0, 'l'));
                }
                stops.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
                let stops: Vec<V> = stops.into_iter().map(|(p, k)| tuple(vec![V::Float(p), s(&k.to_string())])).collect();
                blk.set("tabs", dict(vec![("gaps", list(gaps)), ("lead", V::Int(lead)), ("stops", list(stops)), ("every", V::Float(self.st.tab_every)), ("start", V::Float(start)), ("face", pstr(&st.font))]));
            }
            if is_h && self.body_like(&sname, &text) {
                blk.set("_hbody", V::Int(oint(p, "outline-level")?.min(6)));
            }
            let mut chain_done = false;
            if is_h && !self.body_like(&sname, &text) {
                let lvl = oint(p, "outline-level")?.min(6);
                blk.set("outline", V::Int(lvl));
                blk.set("_authlv", V::Int(lvl));
                let parts: Vec<&str> = text.split('\n').map(strip).collect();
                if 1 < parts.len() && parts.len() <= 3 && parts.iter().all(|x| !x.is_empty()) && !parts[1..].iter().any(|x| x.chars().next().map_or(false, |c| crate::pyuni::islower(c))) {
                    if self.f.lbjoin && parts.iter().map(|x| clen(x)).sum::<usize>() <= 160 && parts.iter().all(|x| clen(x) <= 100) {
                        let j: Vec<String> = parts.iter().map(|x| norm(x)).collect();
                        blk.set("text", pstr(&j.join(" ")));
                    } else {
                        for x in &parts {
                            res.push(blk.with(vec![("text", pstr(x))]));
                        }
                        blk_opt = None;
                        chain_done = true;
                    }
                }
                if !chain_done {
                    blk_opt = Some(blk.clone());
                }
            } else if list_info.as_ref().map_or(false, |l| gt(l, "ordered")) && is_p && self.f.odtlisth && self.list_heading_lvl(&sname, &text)?.is_some() && !(en && self.f.lbexpl2) {
                let lvl = self.list_heading_lvl(&sname, &text)?.unwrap();
                blk.set("outline", V::Int(lvl));
                let li = list_info.as_ref().unwrap();
                blk.set("text", pstr(&format!("{} {}", li.text("marker"), text)));
                blk_opt = Some(blk.clone());
            } else if let Some(li) = &list_info {
                blk.set("list", li.clone());
                if gt(li, "ordered") {
                    blk.set("text", pstr(&format!("{} {}", li.text("marker"), text)));
                }
                blk_opt = Some(blk.clone());
            } else if is_p && self.f.bflead && strip(&text).contains('\n') && !blk.has("cols") {
                let lb: Vec<[i64; 2]> = self.lb.iter().filter(|x| x[0] + x[1] != 0).cloned().collect();
                let lines: Vec<&str> = text.split('\n').map(strip).filter(|x| !x.is_empty()).collect();
                let mut cur = blk.clone();
                if lb.len() == lines.len() && lines.len() >= 2 && lb[0][0] != 0 && lb[0][1] == 0 && !lb[1..].iter().any(|x| x[0] != 0) && clen(lines[0]) <= 80 && !(lines[0].ends_with('.') || lines[0].ends_with(',') || lines[0].ends_with(';')) {
                    let sty = blk.get("style").unwrap();
                    let head = blk.with(vec![("text", pstr(lines[0])), ("style", sty.with(vec![("bold", V::Bool(true))]))]);
                    cur = blk.with(vec![("text", pstr(&lines[1..].join("\n"))), ("style", sty.with(vec![("bold", V::Bool(false))]))]);
                    res.push(head);
                }
                blk_opt = Some(cur);
            } else {
                blk_opt = Some(blk.clone());
            }
            let mut blk = blk_opt;
            if blk.is_some() && res.is_empty() && self.f.lnsplit && is_p && !blk.as_ref().unwrap().has("outline") && !blk.as_ref().unwrap().has("list") && !blk.as_ref().unwrap().has("cols") && strip(&text).contains('\n') {
                let b0 = blk.clone().unwrap();
                let rl: Vec<&str> = raw.split('\n').collect();
                if rl.len() == self.lb.len() {
                    let n_ = rl.len();
                    let mut cand: Vec<usize> = vec![];
                    for k in 0..n_ {
                        let t_ = strip(rl[k]);
                        let lbk = self.lb[k];
                        let own = self.f.odtlongline && k + 1 < n_ && blank(rl[k + 1]);
                        let ok = lbk[0] > 0
                            && lbk[1] == 0
                            && (2..=if own { 250 } else { 80 }).contains(&clen(t_))
                            && (own || nsplit(t_) <= 12)
                            && !(t_.ends_with('.') || t_.ends_with(',') || t_.ends_with(';') || t_.ends_with(':'))
                            && !t_.chars().next().map_or(false, |c| crate::pyuni::islower(c));
                        if !ok {
                            continue;
                        }
                        if k > 0 && !blank(rl[k - 1]) {
                            continue;
                        }
                        if k + 1 < n_ && !blank(rl[k + 1]) && self.lb[k + 1][0] > 0 {
                            continue;
                        }
                        if k == 0 && !rl[1..].iter().any(|x| !blank(x)) {
                            continue;
                        }
                        cand.push(k);
                    }
                    if !cand.is_empty() {
                        let sty = b0.get("style").unwrap();
                        let mut pieces: Vec<V> = vec![];
                        let mut a = 0usize;
                        let mut ks = cand.clone();
                        ks.push(n_);
                        for k in ks {
                            if k > a {
                                let body: Vec<&str> = rl[a..k].iter().map(|x| strip(x)).collect();
                                let body = strip(&body.join("\n")).to_string();
                                if !body.is_empty() {
                                    pieces.push(b0.with(vec![("text", pstr(&clean(&body))), ("style", sty.with(vec![("bold", V::Bool(false))]))]));
                                }
                            }
                            if k < n_ {
                                pieces.push(b0.with(vec![("text", pstr(&clean(rl[k]))), ("style", sty.with(vec![("bold", V::Bool(true))]))]));
                            }
                            a = k + 1;
                        }
                        res.extend(pieces);
                        blk = None;
                    }
                }
            }
            let sdef = self.st.st.get(&sname);
            if let Some(b) = &blk {
                if !b.has("outline") && is_p {
                    if let Some(sd) = sdef {
                        if !sd.auto && sd.outline.is_none() {
                            if let Some(io) = self.outline_lvl(&sname)? {
                                b.set("inh_outline", V::Int(io));
                                b.set("_authlv", V::Int(io));
                            }
                        }
                    }
                }
            }
            if let Some(b) = &blk {
                if is_p && !b.has("outline") && !b.has("inh_outline") {
                    if let Some(sd) = sdef {
                        if sd.auto {
                            if let Some(io) = self.outline_lvl(&sname)? {
                                b.set("xf_outline", V::Int(io));
                                b.set("_authlv", V::Int(io));
                            }
                        }
                    }
                }
            }
            if let Some(b) = &blk {
                if is_p && !b.has("_authlv") && sdef.is_some() {
                    if let Some(io) = self.outline_lvl(&sname)? {
                        b.set("_authlv", V::Int(io));
                    }
                }
            }
            let disp = self.st.p_display(&sname).unwrap_or_default().to_lowercase();
            if disp == "title" {
                match &blk {
                    None => bail!("TypeError: None in outline test"),
                    Some(b) => {
                        if !b.has("outline") {
                            b.set("outline", V::Int(1));
                        }
                    }
                }
            }
            if let Some(b) = &blk {
                if is_p && !b.has("outline") && self.f.odtuntitle {
                    let mut seen: HashSet<String> = HashSet::new();
                    let mut cur = sname.clone();
                    loop {
                        let sn = match &cur {
                            Some(n) if !n.is_empty() => n.clone(),
                            _ => break,
                        };
                        let d = match self.st.st.get(&Some(sn.clone())) {
                            Some(d) => d,
                            None => break,
                        };
                        if !seen.insert(sn.clone()) {
                            break;
                        }
                        let dsp = if d.auto { String::new() } else { d.display.clone().unwrap_or_default() };
                        let nm = [norm_style(&sn), norm_style(&dsp)];
                        if nm.iter().any(|x| x == "title" || x == "titletext") {
                            b.set("title_style", V::Bool(true));
                        }
                        if strip(&sn).to_lowercase() == "title" || (!d.auto && strip(&d.display.clone().unwrap_or_default()).to_lowercase() == "title") {
                            b.set("title_builtin", V::Bool(true));
                            break;
                        }
                        cur = d.parent.clone();
                    }
                }
            }
            if let Some(b) = blk {
                res.push(b);
            }
        }
        let mut out: Vec<V> = objs.iter().filter(|(pos, _)| *pos == 0).map(|(_, o)| o.clone()).collect();
        out.extend(res);
        out.extend(objs.iter().filter(|(pos, _)| *pos > 0).map(|(_, o)| o.clone()));
        self.ul = outer.0;
        self.runs = outer.1;
        self.lb = outer.2;
        self.chk = outer.3;
        self.fonts = outer.4;
        Ok(out)
    }

    fn list_heading_lvl(&self, sname: &Key, text: &str) -> R<Option<i64>> {
        if self.f.lbexpl2 && rxp!(r"[;,]\s*(?:and/or|and|or)\s*$", I).search(text)? {
            return Ok(None);
        }
        if let Some(io) = self.outline_lvl(sname)? {
            let rs = rstrip(text);
            if clen(text) <= 120 && !(rs.ends_with('.') || rs.ends_with(',') || rs.ends_with(';') || rs.ends_with(':')) && !strip(text).contains('\n') {
                return Ok(Some(io));
            }
        }
        Ok(None)
    }

    fn num_run(ctx: &mut Ctx, key: &(Key, i64), sig: (String, String, String, i64), start: i64, sv: Option<&str>) -> R<()> {
        let level = key.1;
        let deeper: Vec<i64> = ctx.numrun.keys().copied().filter(|d| *d > level).collect();
        for d in deeper {
            ctx.numrun.remove(&d);
        }
        let st: Option<i64> = match sv {
            Some(v) if !v.is_empty() && isdigit(v)? => Some(py_int(v)?.ok_or_else(|| Bail("list start int".into()))?),
            _ => None,
        };
        let (n, first) = match ctx.numrun.get(&level) {
            Some(cur) if cur.0 == sig && st.map_or(true, |x| x == cur.1) => (cur.2 + 1, cur.1),
            _ => {
                let n = st.unwrap_or(start);
                (n, n)
            }
        };
        ctx.numrun.insert(level, (sig, first, n));
        ctx.counters.insert(key.clone(), n);
        Ok(())
    }

    pub fn list(&mut self, el: N<'_>, ctx: &mut Ctx, out: &mut Vec<V>, level: i64, lstyle: Key) -> R<()> {
        let mut lstyle: Key = match att(el, "style-name") {
            Some(s) => Some(s.to_string()),
            None => lstyle,
        };
        let cont_num = at(el, "continue-numbering");
        let cont_list = at(el, "continue-list");
        if level == 0 && cont_num == Some("true") && cont_list.is_none() && lstyle.as_deref().map_or(false, |x| !x.is_empty()) {
            let empty = HashMap::new();
            let lvs = self.st.lists.get(&lstyle).unwrap_or(&empty);
            if self.f.odfsig && lvs.values().any(|v| matches!(v, Lvl::Num { .. })) {
                let mut sig: Vec<(i64, Lvl)> = lvs.iter().filter(|(_, v)| matches!(v, Lvl::Num { .. })).map(|(k, v)| (*k, v.clone())).collect();
                sig.sort_by_key(|x| x.0);
                let canon = match ctx.sigmap.iter().find(|(s, _)| *s == sig) {
                    Some((_, c)) => c.clone(),
                    None => {
                        ctx.sigmap.push((sig, lstyle.clone()));
                        lstyle.clone()
                    }
                };
                if list_depth(el, 0) >= 1 {
                    lstyle = canon;
                }
            }
        }
        let lv: Lvl = self.st.lists.get(&lstyle).and_then(|m| m.get(&(level + 1))).cloned().unwrap_or(Lvl::Bullet("•".into()));
        let key = (lstyle.clone(), level);
        if cont_num != Some("true") && level == 0 && cont_list.is_none() {
            ctx.counters.retain(|k, _| k.0 != lstyle);
        }
        for item in kids(el) {
            if !matches!(ln(item), "list-item" | "list-header") {
                continue;
            }
            let mut first = true;
            for c in kids(item) {
                let n = ln(c);
                if n == "p" || n == "h" {
                    let mut info: Option<V> = None;
                    let mut run0 = None;
                    if first && ln(item) == "list-item" {
                        if matches!(lv, Lvl::Num { .. }) && self.f.odpnumrun {
                            run0 = Some((ctx.numrun.clone(), ctx.counters.clone()));
                        }
                        match &lv {
                            Lvl::Num { .. } if self.f.odpnofmt && self.st.nofmt.contains(&(lstyle.clone(), level + 1)) => {
                                ctx.counters.retain(|k, _| !(k.0 == lstyle && k.1 > level));
                                info = Some(dict(vec![("level", V::Int(level)), ("ordered", V::Bool(false)), ("marker", s("•")), ("explicit", V::Bool(true))]));
                            }
                            Lvl::Num { fmt, prefix, suffix, start, disp } => {
                                if self.f.odpnumrun {
                                    Self::num_run(ctx, &key, (fmt.clone(), prefix.clone(), suffix.clone(), *disp), *start, at(item, "start-value"))?;
                                } else {
                                    let cur = *ctx.counters.get(&key).unwrap_or(&(start - 1)) + 1;
                                    ctx.counters.insert(key.clone(), cur);
                                }
                                ctx.counters.retain(|k, _| !(k.0 == lstyle && k.1 > level));
                                let mut nums: Vec<String> = vec![];
                                if *disp > 100000 {
                                    bail!("display-levels huge");
                                }
                                let mut d = level - disp + 1;
                                while d < level + 1 {
                                    let lvd = self.st.lists.get(&lstyle).and_then(|m| m.get(&(d + 1))).unwrap_or(&lv);
                                    let f = match lvd {
                                        Lvl::Num { fmt, .. } => numfmt_name(fmt),
                                        _ => "DIGIT",
                                    };
                                    let cnt = *ctx.counters.get(&(lstyle.clone(), d)).unwrap_or(&1);
                                    nums.push(numfmt(cnt, f)?);
                                    d += 1;
                                }
                                let mark = format!("{}{}{}", prefix, nums.join("."), suffix);
                                info = Some(dict(vec![("level", V::Int(level)), ("ordered", V::Bool(true)), ("marker", pstr(&mark)), ("explicit", V::Bool(true))]));
                            }
                            Lvl::Bullet(ch) => {
                                info = Some(dict(vec![("level", V::Int(level)), ("ordered", V::Bool(false)), ("marker", pstr(ch)), ("explicit", V::Bool(true))]));
                                let gone: Vec<i64> = ctx.numrun.keys().copied().filter(|d| *d >= level).collect();
                                for d in gone {
                                    ctx.numrun.remove(&d);
                                }
                            }
                        }
                    }
                    let has_info = info.is_some();
                    let i0 = out.len();
                    let r = self.para(c, ctx, info)?;
                    out.extend(r);
                    if out.len() == i0 {
                        if let Some((nr, cn)) = run0 {
                            ctx.numrun = nr;
                            ctx.counters = cn;
                        }
                    }
                    if has_info && self.f.odpedge {
                        if let Some(&edge) = self.st.listedge.get(&(lstyle.clone(), level + 1)) {
                            let ps: Key = at(c, "style-name").map(String::from);
                            let pl = if ps.as_deref().map_or(false, |x| !x.is_empty()) { self.st.p_left(&ps).unwrap_or(0.0) } else { 0.0 };
                            for b in &out[i0..] {
                                if b.get("list").map_or(false, |l| !l.is_none()) && !b.has("_vl") {
                                    b.set("_vl", V::Float(edge + pl));
                                    break;
                                }
                            }
                        }
                    }
                    first = false;
                } else if n == "list" {
                    self.list(c, ctx, out, level + 1, lstyle.clone())?;
                } else if n == "table" {
                    if let Some(t) = self.table(c, ctx)? {
                        push_table(out, t);
                    }
                }
            }
        }
        Ok(())
    }

    pub fn container(&mut self, el: Option<N<'_>>, ctx: &mut Ctx, out: &mut Vec<V>) -> R<()> {
        let el = match el {
            Some(e) => e,
            None => return Ok(()),
        };
        let mut gap: (usize, i64, f64) = (out.len(), 0, 0.0);
        for c in kids(el) {
            let n = ln(c);
            if n == "p" || n == "h" {
                let i0 = out.len();
                let r = self.para(c, ctx, None)?;
                let sname: Key = at(c, "style-name").map(String::from);
                if r.is_empty() {
                    gap = (i0, if gap.0 == i0 { gap.1 + 1 } else { 1 }, 0.0);
                    continue;
                }
                if gap.0 == i0 {
                    let size = r[0].get("style").map(|s| gn(&s, "size")).filter(|x| *x != 0.0).unwrap_or(12.0);
                    let above = self.st.prop(&sname, |s| s.above).unwrap_or(0.0);
                    let g = gap.1 + ((gap.2.max(0.0) + above.max(0.0)) / (0.9 * size)) as i64;
                    r[0].set("gap", V::Int(g));
                }
                out.extend(r);
                gap = (out.len(), 0, self.st.prop(&sname, |s| s.below).unwrap_or(0.0));
            } else if n == "list" {
                self.list(c, ctx, out, 0, None)?;
            } else if n == "table" {
                if let Some(t) = self.table(c, ctx)? {
                    push_table(out, t);
                }
            } else if matches!(n, "section" | "index-body" | "table-of-content" | "illustration-index" | "alphabetical-index" | "user-index" | "bibliography" | "deletion") {
                if n == "deletion" {
                    continue;
                }
                self.container(Some(c), ctx, out)?;
            } else if n == "soft-page-break" {
                ctx.turn(SOFT, self.f.odtturn);
            } else if n == "frame" {
                let r = self.frame(c, ctx)?;
                out.extend(r);
            }
        }
        Ok(())
    }

    fn drop_slivers(&self, tbl: N<'_>, grid: &mut Vec<Vec<V>>, ncols: i64) -> R<i64> {
        let mut widths: Vec<f64> = vec![];
        for el in iter_el(tbl) {
            if ln(el) == "table-column" && nearest_table(el) == Some(tbl.id()) {
                let w = self.st.p_colw(&at(el, "style-name").map(String::from)).filter(|v| *v != 0.0).unwrap_or(0.0);
                let rep = oint(el, "number-columns-repeated")?.min(1024);
                for _ in 0..rep.max(0) {
                    widths.push(w);
                }
            }
        }
        if widths.len() as i64 != ncols || widths.iter().fold(0.0, |a, b| a + b) <= 0.0 {
            return Ok(ncols);
        }
        let tot = widths.iter().fold(0.0, |a, b| a + b);
        let mut full: HashSet<i64> = HashSet::new();
        for g in grid.iter() {
            for c in g {
                if cell_i(c, "cs") == 1 && !kids_of(c).is_empty() {
                    full.insert(cell_i(c, "c"));
                }
            }
        }
        let thr = if self.f.sliver24o { 0.01 } else { 0.015 };
        let drop: HashSet<i64> = widths.iter().enumerate().filter(|(j, w)| **w < thr * tot && !full.contains(&(*j as i64))).map(|(j, _)| j as i64).collect();
        if drop.is_empty() || drop.len() as i64 >= ncols {
            return Ok(ncols);
        }
        let mut newc: HashMap<i64, i64> = HashMap::new();
        let mut k = 0;
        for j in 0..ncols {
            newc.insert(j, k);
            if !drop.contains(&j) {
                k += 1;
            }
        }
        for g in grid.iter_mut() {
            let snapshot = g.clone();
            for c in snapshot {
                let c0 = cell_i(&c, "c");
                let cs = cell_i(&c, "cs");
                let covered: Vec<i64> = (c0..c0 + cs).filter(|j| !drop.contains(j)).collect();
                if covered.is_empty() {
                    if let Some(pos) = g.iter().position(|x| x.ptr_eq(&c) || py_eq(x, &c)) {
                        g.remove(pos);
                    }
                    continue;
                }
                c.set("cs", V::Int(covered.len() as i64));
                match newc.get(&covered[0]) {
                    Some(v) => c.set("c", V::Int(*v)),
                    None => bail!("sliver KeyError"),
                }
            }
        }
        Ok(ncols - drop.len() as i64)
    }

    pub fn table(&mut self, tbl: N<'_>, ctx: &mut Ctx) -> R<Option<V>> {
        let page0 = ctx.page;
        let mut rows: Vec<N<'_>> = vec![];
        for el in iter_el(tbl) {
            if ln(el) == "table-row" && nearest_table(el) == Some(tbl.id()) {
                rows.push(el);
            }
        }
        let keep = self.f.odpgridkeep;
        if keep {
            let mut o = vec![];
            for tr in rows {
                let n = oint(tr, "number-rows-repeated")?.clamp(1, 200);
                o.extend(std::iter::repeat(tr).take(n as usize));
                if o.len() > 5000 {
                    bail!("odp table rows");
                }
            }
            rows = o;
        }
        let is_hdr = |tr: N| tr.parent().map_or(false, |p| p.is_element() && ln(p) == "table-header-rows");
        let mut grid: Vec<Vec<V>> = vec![];
        let mut occ: HashSet<(i64, i64)> = HashSet::new();
        for (r, tr) in rows.iter().enumerate() {
            let r = r as i64;
            let mut c: i64 = 0;
            let mut row: Vec<V> = vec![];
            let mut cells_in: Vec<N<'_>> = vec![];
            for tc in kids(*tr) {
                let n = if keep && matches!(ln(tc), "table-cell" | "covered-table-cell") { oint(tc, "number-columns-repeated")?.clamp(1, 200) } else { 1 };
                cells_in.extend(std::iter::repeat(tc).take(n as usize));
                if cells_in.len() > 5000 {
                    bail!("odp table cells");
                }
            }
            for tc in cells_in {
                let n = ln(tc);
                if n == "covered-table-cell" {
                    continue;
                }
                if n != "table-cell" {
                    continue;
                }
                while occ.contains(&(r, c)) {
                    c += 1;
                }
                let cs = oint(tc, "number-columns-spanned")?;
                let rs = oint(tc, "number-rows-spanned")?;
                let mut kds: Vec<V> = vec![];
                ctx.nonum += 1;
                let nr = std::mem::take(&mut ctx.numrun);
                self.container(Some(tc), ctx, &mut kds)?;
                ctx.numrun = nr;
                ctx.nonum -= 1;
                if kds.is_empty() && self.f.odfval {
                    let vt = atd(tc, "value-type", "");
                    let an = match vt {
                        "date" => "date-value",
                        "time" => "time-value",
                        "boolean" => "boolean-value",
                        _ => "value",
                    };
                    let v = atd(tc, an, "");
                    if !v.is_empty() {
                        kds = vec![dict(vec![("t", s("p")), ("text", pstr(v)), ("role", s("paragraph")), ("page", V::Int(ctx.page))])];
                    }
                }
                let sn: Key = at(tc, "style-name").map(String::from);
                let bv = match self.st.p_bv(&sn) {
                    Some(b) => tuple(b.iter().map(|x| V::Bool(*x)).collect()),
                    None => V::None,
                };
                let cell = dict(vec![("r", V::Int(r)), ("c", V::Int(c)), ("rs", V::Int(rs)), ("cs", V::Int(cs)), ("header", V::Bool(is_hdr(*tr))), ("kids", list(kds)), ("bv", bv)]);
                if let Some(sh) = self.st.p_shade(&sn).filter(|x| !x.is_empty()) {
                    cell.set("shade", pstr(&sh));
                }
                if rs.max(0) * cs.max(0) > 2_000_000 {
                    bail!("huge span");
                }
                for a in 0..rs.max(0) {
                    for b in 0..cs.max(0) {
                        occ.insert((r + a, c + b));
                    }
                }
                row.push(cell);
                c += cs;
            }
            grid.push(row);
        }
        if !grid.iter().any(|g| !g.is_empty()) {
            return Ok(None);
        }
        let mut ncols = grid.iter().flat_map(|g| g.iter()).map(|x| cell_i(x, "c") + cell_i(x, "cs")).max().unwrap_or(0);
        if self.f.odfsliver && !keep {
            ncols = self.drop_slivers(tbl, &mut grid, ncols)?;
        }
        let has_spb = iter_el(tbl).any(|x| ln(x) == "soft-page-break");
        let any_rs = grid.iter().flat_map(|g| g.iter()).any(|c| cell_i(c, "rs") > 1);
        if !keep && !any_rs && !has_spb {
            let mut keep: Vec<Vec<V>> = vec![];
            for g in &grid {
                let empty = row_empty(g);
                let borderless = g.iter().all(|c| bv_get(c).map_or(false, |b| !b[2] && !b[3]) && !matches!(c.get("bv"), Some(V::None) | None));
                if !g.is_empty() && empty && borderless && grid.len() > 2 && !g.iter().any(|c| cell_i(c, "rs") > 1) {
                    continue;
                }
                keep.push(g.clone());
            }
            if keep.len() != grid.len() {
                grid = keep;
                for (ri, g) in grid.iter().enumerate() {
                    for c in g {
                        c.set("r", V::Int(ri as i64));
                    }
                }
            }
        }
        if self.f.odttailrows && !keep && grid.len() > 2 && !grid.iter().flat_map(|g| g.iter()).any(|c| cell_i(c, "rs") > 1) && !has_spb {
            let mut n = grid.len();
            while n > 1 && row_empty(&grid[n - 1]) {
                n -= 1;
            }
            if n < grid.len() && !row_empty(&grid[0]) {
                grid.truncate(n);
            }
        }
        let mut breaks: Vec<usize> = vec![];
        for (k, tr) in rows.iter().enumerate() {
            if k > 0 {
                if let Some(pv) = tr.prev_sibling_element() {
                    if ln(pv) == "soft-page-break" {
                        breaks.push(k);
                    }
                }
            }
        }
        breaks.retain(|&k| !grid.iter().flat_map(|g| g.iter()).any(|c| cell_i(c, "r") < k as i64 && (k as i64) < cell_i(c, "r") + cell_i(c, "rs")));
        if !breaks.is_empty() {
            breaks = self.page_cut_keep(&grid, &breaks)?;
        }
        if !breaks.is_empty() {
            let mut nh = rows.iter().filter(|tr| is_hdr(**tr)).count();
            if self.f.tbhdrall && nh >= breaks[0] {
                nh = 0;
            }
            let mut parts: Vec<V> = vec![];
            let mut last = 0usize;
            let mut ks = breaks.clone();
            ks.push(grid.len());
            for k in ks {
                if k > grid.len() || last > k {
                    bail!("slice order");
                }
                let mut seg: Vec<Vec<V>> = grid[last..k].to_vec();
                if last > 0 && nh > 0 && !self.f.tabhdr24 {
                    let mut hs: Vec<Vec<V>> = grid[..nh.min(grid.len())].iter().map(|g| g.iter().map(|c| c.copy()).collect()).collect();
                    hs.extend(seg);
                    seg = hs;
                }
                for (ri, g) in seg.iter().enumerate() {
                    for c in g {
                        c.set("r", V::Int(ri as i64));
                    }
                }
                let rows_v = list(seg.into_iter().map(|g| list(g)).collect());
                parts.push(dict(vec![("t", s("table")), ("rows", rows_v), ("ncols", V::Int(ncols)), ("kind", s("native")), ("page", V::Int(ctx.page)), ("cont", V::Bool(last > 0))]));
                ctx.page += if k < grid.len() { 1 } else { 0 };
                last = k;
            }
            return Ok(Some(dict(vec![("t", s("multi")), ("items", list(parts))])));
        }
        if self.f.odttitlebox && grid.len() == 1 && grid[0].len() == 1 && cell_i(&grid[0][0], "rs") == 1 && cell_i(&grid[0][0], "cs") == 1 {
            let ks = kids_of(&grid[0][0]);
            let ne: Vec<V> = ks.iter().filter(|x| is_t(x, "p") && has_text(x)).cloned().collect();
            if ne.len() == 1 && ks.iter().all(|x| x.ptr_eq(&ne[0]) || (is_t(x, "p") && !has_text(x))) {
                ne[0].set("_bxn", V::Int(1));
            }
        }
        let page = if self.f.tabpage0 { page0 } else { ctx.page };
        let grid_n = grid.len();
        let rows_v = list(grid.into_iter().map(|g| list(g)).collect());
        let out = dict(vec![("t", s("table")), ("rows", rows_v), ("ncols", V::Int(ncols)), ("kind", s("native")), ("page", V::Int(page))]);
        if keep && grid_n > 1 && ncols > 1 {
            out.set("slide_grid", V::Bool(true));
        }
        Ok(Some(out))
    }

    fn page_cut_keep(&self, grid: &[Vec<V>], cuts: &[usize]) -> R<Vec<usize>> {
        if !self.f.pgmerge {
            return Ok(cuts.to_vec());
        }
        let sig = |row: &Vec<V>| -> std::collections::BTreeSet<i64> {
            let mut st = std::collections::BTreeSet::new();
            for c in row {
                st.insert(cell_i(c, "c"));
                st.insert(cell_i(c, "c") + cell_i(c, "cs"));
            }
            st
        };
        let mut out = vec![];
        for &k in cuts {
            if k == 0 || k >= grid.len() {
                bail!("page_cut_keep index");
            }
            let prose = grid[k..].iter().all(|row| row.iter().filter(|c| cell_has_content(c)).count() <= 1);
            let cont = !grid[k - 1].is_empty() && !grid[k].is_empty() && sig(&grid[k - 1]) == sig(&grid[k]);
            if prose || !cont {
                out.push(k);
            }
        }
        Ok(out)
    }

    pub fn frame(&mut self, fr: N<'_>, ctx: &mut Ctx) -> R<Vec<V>> {
        let mut out = vec![];
        let tparts: Vec<String> = kids(fr).into_iter().filter(|x| matches!(ln(*x), "title" | "desc")).map(|x| text_of(x)).filter(|t| !t.is_empty()).collect();
        let title = strip(&tparts.join(" ")).to_string();
        let tb = child(fr, "text-box");
        if let Some(tb) = tb {
            let mut kds: Vec<V> = vec![];
            ctx.nonum += 1;
            self.container(Some(tb), ctx, &mut kds)?;
            ctx.nonum -= 1;
            let ne: Vec<V> = kds.iter().filter(|x| is_t(x, "p") && has_text(x)).cloned().collect();
            if ne.len() == 1 && kds.iter().all(|x| x.ptr_eq(&ne[0]) || (is_t(x, "p") && !has_text(x))) && self.f.odttitlebox {
                ne[0].set("_bxn", V::Int(1));
            }
            if !kds.is_empty() {
                let b = dict(vec![("t", s("box")), ("kids", list(kds)), ("shape", s("textbox")), ("page", V::Int(ctx.page))]);
                if let Some(a) = self.place_at(fr)? {
                    b.set("at", a);
                }
                out.push(b);
            }
            return Ok(out);
        }
        if let Some(obj) = child(fr, "object") {
            let href0 = atd(obj, "href", "");
            let href = href0.trim_start_matches(|c| c == '.' || c == '/').trim_end_matches('/').to_string();
            let cp = format!("{}/content.xml", href);
            let sub = if self.z.has(&cp) {
                let raw = self.z.read(&cp)?;
                match load_part(&raw) {
                    Ok(d) => Some(d),
                    Err(_) => bail!("object content.xml parse"),
                }
            } else {
                None
            };
            if let Some(sd) = &sub {
                let sroot: N = sd.doc.root_element();
                if desc(sroot, "chart").is_some() {
                    let b = dict(vec![("t", s("figure")), ("kind", s("chart")), ("alt", pstr(&title)), ("src", pstr(&href)), ("page", V::Int(ctx.page))]);
                    if self.f.odpchart {
                        if let Some(hooks) = self.hooks {
                            let raw = self.z.read(&cp)?;
                            if let Some(cx) = crate::pptbuild::ole::odf_chart_ooxml(&raw)? {
                                let (tab, _ttl) = hooks.chart_table(&cx)?;
                                if let Some(tab) = tab {
                                    b.set("data", tab);
                                    if self.f.odpcharttl {
                                        for x in hooks.chart_labels(&cx)? {
                                            out.push(dict(vec![("t", s("p")), ("text", pstr(&x)), ("role", s("paragraph")), ("in_diagram", V::Bool(true)), ("chart_lbl", V::Bool(true)), ("page", V::Int(ctx.page))]));
                                        }
                                    }
                                    out.push(b);
                                    return Ok(out);
                                }
                            }
                        }
                    }
                    if let Some(t) = desc(sroot, "table") {
                        let mut c2 = Ctx::new();
                        if let Some(tab) = self.table(t, &mut c2)? {
                            tab.set("kind", s("chart data"));
                            b.set("data", tab);
                        }
                    }
                    if let Some(ttl) = desc(sroot, "title") {
                        if title.is_empty() {
                            let parts: Vec<String> = iter_el(ttl).map(|x| text_of(x)).filter(|t| !t.is_empty()).collect();
                            b.set("alt", pstr(strip(&parts.join(" "))));
                        }
                    }
                    out.push(b);
                    return Ok(out);
                } else if let Some(mt) = desc(sroot, "math") {
                    let latex = norm(&mathml_conv(mt));
                    out.push(dict(vec![("t", s("eq")), ("latex", pstr(&latex)), ("display", V::Bool(true)), ("page", V::Int(ctx.page))]));
                    return Ok(out);
                }
            }
            out.push(dict(vec![("t", s("figure")), ("kind", s("ole")), ("alt", pstr(&title)), ("src", if href.is_empty() { V::None } else { pstr(&href) }), ("page", V::Int(ctx.page))]));
            return Ok(out);
        }
        if let Some(img) = child(fr, "image") {
            let b = dict(vec![("t", s("figure")), ("kind", s("image")), ("alt", pstr(&title)), ("src", ostr(at(img, "href"))), ("page", V::Int(ctx.page))]);
            let wh: Vec<Option<(f64, String)>> = ["width", "height"].iter().map(|k| {
                let v = atd(fr, k, "");
                let n: String = v.chars().take_while(|c| c.is_ascii_digit() || *c == '.').collect();
                let rest = v[n.len()..].trim_start_matches(is_space);
                let u: String = rest.chars().take_while(|c| c.is_ascii_lowercase()).collect();
                match (n.parse::<f64>(), u.is_empty()) {
                    (Ok(x), false) => Some((x, u)),
                    _ => None,
                }
            }).collect();
            if let (Some(w), Some(h)) = (&wh[0], &wh[1]) {
                if w.1 == h.1 && 0.0 < 10.0 * h.0 && 10.0 * h.0 <= w.0 {
                    b.set("_bar", V::Bool(true));
                }
            }
            out.push(b);
        }
        Ok(out)
    }
}

fn norm_style(x: &str) -> String {
    let cs: Vec<char> = x.chars().collect();
    let mut o = String::new();
    let mut i = 0;
    while i < cs.len() {
        let c = cs[i];
        if is_space(c) || c == '_' || c == '-' {
            i += 1;
        } else if c == '2' && i + 1 < cs.len() && cs[i + 1] == '0' {
            i += 2;
        } else {
            o.push(c);
            i += 1;
        }
    }
    o.to_lowercase()
}

fn tab_gaps(s: &str) -> Vec<i64> {
    let mut out = vec![];
    let mut n = 0;
    for c in s.chars() {
        if c == '\t' {
            n += 1;
        } else if n > 0 {
            out.push(n);
            n = 0;
        }
    }
    if n > 0 {
        out.push(n);
    }
    out
}

fn is_cjk(c: char) -> bool {
    matches!(c as u32, 0x1100..=0x11ff | 0x2e80..=0x9fff | 0xa960..=0xa97f | 0xac00..=0xd7ff | 0xf900..=0xfaff | 0xff00..=0xffef)
}

fn split_tabs(s: &str) -> Vec<&str> {
    let mut out = vec![];
    let mut start = 0;
    let b = s.as_bytes();
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'\t' {
            out.push(&s[start..i]);
            while i < b.len() && b[i] == b'\t' {
                i += 1;
            }
            start = i;
        } else {
            i += 1;
        }
    }
    out.push(&s[start..]);
    out
}

fn push_table(out: &mut Vec<V>, t: V) {
    if is_t(&t, "multi") {
        if let Some(it) = t.get("items") {
            out.extend(it.items());
        }
    } else {
        out.push(t);
    }
}

fn nearest_table(el: N) -> Option<roxmltree::NodeId> {
    let mut p = el.parent();
    while let Some(x) = p {
        if x.is_element() && ln(x) == "table" {
            return Some(x.id());
        }
        p = x.parent();
    }
    None
}

fn list_depth(x: N, d: i64) -> i64 {
    let its: Vec<N> = kids(x).into_iter().filter(|c| matches!(ln(*c), "list-item" | "list-header")).collect();
    if its.is_empty() || kids(its[0]).iter().any(|c| matches!(ln(*c), "p" | "h")) {
        return d;
    }
    let sub: Vec<N> = kids(its[0]).into_iter().filter(|c| ln(*c) == "list").collect();
    if sub.is_empty() {
        d
    } else {
        list_depth(sub[0], d + 1)
    }
}

fn checkbox_shape(el: N) -> R<bool> {
    if iter_el(el).any(|x| !blank(&text_of(x))) {
        return Ok(false);
    }
    let w = length_pt(Some(atd(el, "width", "")))?;
    let h = length_pt(Some(atd(el, "height", "")))?;
    Ok(w != 0.0 && h != 0.0 && 6.0 <= w && w <= 30.0 && 6.0 <= h && h <= 30.0 && (w - h).abs() <= 0.25 * w.max(h))
}

fn lk(t: &[(&str, &str)], k: &str) -> Option<String> {
    t.iter().find(|(a, _)| *a == k).map(|(_, b)| b.to_string())
}
fn mathml_conv(el: N) -> String {
    use crate::docbuild::omml_tab::{NARY, UNI};
    let n = ln(el);
    let kd: Vec<N> = kids(el).into_iter().filter(|c| !matches!(ln(*c), "annotation" | "annotation-xml")).collect();
    let t = strip(&text_of(el)).to_string();
    let join = |v: &[N], sep: &str| -> String { v.iter().map(|c| mathml_conv(*c)).collect::<Vec<_>>().join(sep) };
    if matches!(n, "math" | "mrow" | "mstyle" | "semantics" | "mpadded" | "mphantom" | "menclose") {
        return join(&kd, " ");
    }
    if matches!(n, "mi" | "mn" | "mtext" | "ms") {
        let sx: String = t.chars().map(|ch| lk(UNI, &ch.to_string()).unwrap_or_else(|| ch.to_string())).collect();
        return if n == "mtext" && clen(&t) > 1 { format!("\\text{{{}}}", t) } else { sx };
    }
    if n == "mo" {
        return lk(NARY, &t).or_else(|| lk(UNI, &t)).unwrap_or(t);
    }
    let c = |i: usize| mathml_conv(kd[i]);
    if n == "msup" && kd.len() == 2 {
        return format!("{}^{{{}}}", c(0), c(1));
    }
    if n == "msub" && kd.len() == 2 {
        return format!("{}_{{{}}}", c(0), c(1));
    }
    if matches!(n, "msubsup" | "munderover") && kd.len() == 3 {
        return format!("{}_{{{}}}^{{{}}}", c(0), c(1), c(2));
    }
    if n == "munder" && kd.len() == 2 {
        return format!("{}_{{{}}}", c(0), c(1));
    }
    if n == "mover" && kd.len() == 2 {
        return format!("{}^{{{}}}", c(0), c(1));
    }
    if n == "mfrac" && kd.len() == 2 {
        return format!("\\frac{{{}}}{{{}}}", c(0), c(1));
    }
    if n == "msqrt" {
        return format!("\\sqrt{{{}}}", join(&kd, " "));
    }
    if n == "mroot" && kd.len() == 2 {
        return format!("\\sqrt[{}]{{{}}}", c(1), c(0));
    }
    if n == "mfenced" {
        let plain = |name: &str| -> Option<&str> {
            for a in el.attributes() {
                if a.namespace().is_none() && a.name() == name {
                    return Some(a.value());
                }
            }
            None
        };
        return format!("\\left{} {} \\right{}", plain("open").unwrap_or("("), join(&kd, ", "), plain("close").unwrap_or(")"));
    }
    if n == "mtable" {
        let rows: Vec<String> = kd.iter().map(|tr| kids(*tr).iter().map(|td| mathml_conv(*td)).collect::<Vec<_>>().join(" & ")).collect();
        return format!("\\begin{{matrix}} {} \\end{{matrix}}", rows.join(" \\\\ "));
    }
    if n == "mspace" {
        return " ".to_string();
    }
    let j = join(&kd, " ");
    if j.is_empty() {
        t
    } else {
        j
    }
}

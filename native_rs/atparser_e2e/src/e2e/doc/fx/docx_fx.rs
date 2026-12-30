// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use crate::bail;
use crate::rx;
use crate::docbuild::build::{PlainRun, ReaderRuns, script_pieces};
use super::styles_fx::*;
use crate::util::*;
use crate::val::*;
use super::fxml::*;
use crate::xmlt::decode;
use crate::zipr::Zip;
use std::collections::{HashMap, HashSet};

#[derive(Clone, Copy, Default, Debug)]
pub struct Flags {
    pub anchorabove: bool,
    pub caps: bool,
    pub charttl: bool,
    pub dochf: bool,
    pub dochfend: bool,
    pub docxfloat: bool,
    pub docxscaps: bool,
    pub docxtoclist: bool,
    pub dxemptycol: bool,
    pub dxtail: bool,
    pub fhdr: bool,
    pub lnsplitx: bool,
    pub pgcut25: bool,
    pub pseudofn: bool,
    pub pseudoraise: bool,
    pub sliver24: bool,
    pub sliver3: bool,
    pub smallcaps: bool,
    pub tabhdr24: bool,
    pub tabsep24: bool,
    pub pgmerge: bool,
    pub legacy: bool,
    pub omml: bool,
    pub mathparen: bool,
    pub mathfn: bool,
    pub hfpage: bool,
    pub hiderow: bool,
    pub fldbutton: bool,
    pub hftab: bool,
}

#[derive(Clone)]
pub struct Rel {
    pub tgt: String,
    pub typ: String,
    pub ext: bool,
}
#[derive(Clone, Default)]
pub struct Rels {
    pub order: Vec<Option<String>>,
    pub map: HashMap<Option<String>, Rel>,
}
impl Rels {
    pub fn get(&self, id: Option<&str>) -> Option<&Rel> {
        self.map.get(&id.map(|x| x.to_string()))
    }
}
pub(crate) fn normpath(p: &str) -> String {
    let mut st: Vec<&str> = Vec::new();
    for c in p.split('/') {
        if c.is_empty() || c == "." {
            continue;
        }
        if c == ".." {
            if matches!(st.last(), Some(l) if *l != "..") {
                st.pop();
            } else {
                st.push("..");
            }
        } else {
            st.push(c);
        }
    }
    if st.is_empty() { ".".to_string() } else { st.join("/") }
}
pub(crate) fn rels_of(z: &Zip, part: &str) -> R<Rels> {
    let (d, f) = match part.rfind('/') {
        Some(i) => (&part[..i], &part[i + 1..]),
        None => ("", part),
    };
    let rp = if d.is_empty() { format!("_rels/{}.rels", f) } else { format!("{}/_rels/{}.rels", d, f) };
    let mut out = Rels::default();
    if !z.has(&rp) {
        return Ok(out);
    }
    let bytes = z.read(&rp)?;
    let txt = decode(&bytes)?;
    let doc = parse(txt)?;
    for r in doc.root_element().children().filter(|c| c.is_element()) {
        let mut tgt = plain_attr(r, "Target").unwrap_or("").to_string();
        let ext = plain_attr(r, "TargetMode") == Some("External");
        if !ext {
            tgt = if tgt.starts_with('/') {
                tgt.trim_start_matches('/').to_string()
            } else {
                normpath(&if d.is_empty() { tgt.clone() } else { format!("{}/{}", d, tgt) })
            };
        }
        let typ = plain_attr(r, "Type").unwrap_or("");
        let typ = typ.rsplit('/').next().unwrap_or("").to_string();
        let id = plain_attr(r, "Id").map(|x| x.to_string());
        if !out.map.contains_key(&id) {
            out.order.push(id.clone());
        }
        out.map.insert(id, Rel { tgt, typ, ext });
    }
    Ok(out)
}

pub struct Ctx {
    pub page: i64,
    pub notes: Vec<V>,
    pub endnotes: Vec<V>,
    pub fn_: i64,
    pub en: i64,
}
impl Ctx {
    fn new() -> Ctx {
        Ctx { page: 1, notes: vec![], endnotes: vec![], fn_: 0, en: 0 }
    }
}
#[derive(PartialEq, Clone)]
struct SKey {
    size: f64,
    bold: bool,
    italic: bool,
    font: Rc<str>,
    color: Rc<str>,
}
struct Field {
    instr: String,
    start: Option<usize>,
}
#[derive(Default)]
struct PState {
    instr_mode: bool,
    fstack: Vec<Field>,
    page_breaks: i64,
    lb: Option<Vec<[usize; 2]>>,
    flinks: Vec<(String, String)>,
}
struct Buf {
    s: String,
    n: usize,
}
impl Buf {
    fn new() -> Buf {
        Buf { s: String::new(), n: 0 }
    }
}

pub struct Parts<'a> {
    pub styles: Option<N<'a>>,
    pub numbering: Option<N<'a>>,
    pub footnotes: Option<N<'a>>,
    pub endnotes: Option<N<'a>>,
    pub comments: Option<N<'a>>,
    pub main_root: N<'a>,
    pub hf: HashMap<String, N<'a>>,
}

pub trait ChartHooks {
    fn chart_table(&self, bytes: &[u8]) -> R<(Option<V>, String)>;
    fn chart_labels(&self, bytes: &[u8]) -> R<Vec<String>>;
}
thread_local! {
    pub static CHART_HOOKS: std::cell::RefCell<Option<std::rc::Rc<dyn ChartHooks>>> = std::cell::RefCell::new(None);
}

#[derive(Clone)]
struct ParaStyle<'a> {
    name: Rc<str>,
    heading: Option<i64>,
    outline: Option<N<'a>>,
    numbering: Option<N<'a>>,
}
pub struct Rd<'a> {
    z: &'a Zip,
    names: HashSet<&'a str>,
    fl: Flags,
    rels: Rels,
    styles: Styles<'a>,
    indexed_runs: Vec<N<'a>>,
    paragraphs: &'a [Vec<PlainRun>],
    para_styles: crate::tir::rx::FxMap<Option<String>, ParaStyle<'a>>,
    resolved: crate::tir::rx::FxMap<usize, crate::tir::rx::FxMap<Option<String>, RS>>,
    numbering: Numbering,
    fn_parts: HashMap<Option<String>, N<'a>>,
    en_parts: HashMap<Option<String>, N<'a>>,
    comment_parts: HashMap<Option<String>, N<'a>>,
    comments: Vec<V>,
    has_lrpb: bool,
    page_wh: Option<(f64, f64)>,
    header_titles: Vec<V>,
    footer_keep: Vec<V>,
    hf: HashMap<String, N<'a>>,
    gap: Option<(i64, bool)>,
    depth: usize,
    npara: i64,
    ndraw: i64,
    hf_said: HashSet<String>,
    sectail: Vec<(u32, Vec<V>)>,
}

fn blk_t(b: &V) -> Rc<str> {
    b.text("t")
}
use std::rc::Rc;

pub(crate) use crate::docx::clean;
fn sup_wrap(s: &str) -> String {
    let core = strip(s);
    let lead = &s[..s.len() - lstrip(s).len()];
    let trail = &s[rstrip(s).len()..];
    let suf = if core.ends_with(')') { ")" } else { "" };
    let mut o = String::new();
    o.push_str(lead);
    o.push('\u{fff9}');
    o.push_str(core.trim_end_matches(')'));
    if !suf.is_empty() {
        o.push('\u{fffa}');
        o.push_str(suf);
    }
    o.push('\u{fffb}');
    o.push_str(trail);
    o
}
fn sym_map(v: i64) -> Option<&'static str> {
    Some(match v {
        0xF0A8 => "☐",
        0xF06F => "☐",
        0xF071 => "❑",
        0xF0FE => "☑",
        0xF0FD => "☒",
        0xF078 => "☒",
        0xF0FC => "✓",
        0xF0FB => "✗",
        0xF0A7 => "▪",
        0xF0B7 => "•",
        0xF06E => "■",
        0xF076 => "❖",
        0xF0D8 => "➢",
        0xF0E0 => "→",
        0xF0A1 => "○",
        0xF06C => "●",
        _ => return None,
    })
}
fn placeholder(sdt: N) -> bool {
    let pr = child(Some(sdt), "sdtPr");
    let e = child(pr, "showingPlcHdr");
    pr.is_some() && e.is_some() && !matches!(attr(e, "val"), Some("0") | Some("false") | Some("off"))
}
fn unwrap_<'a>(el: Option<N<'a>>, name: &str, out: &mut Vec<N<'a>>) {
    for c in element_iter(el) {
        let n = ln(c);
        if n == name {
            out.push(c);
        } else if n == "sdt" {
            unwrap_(child(Some(c), "sdtContent"), name, out);
        } else if n == "customXml" || n == "sdtContent" {
            unwrap_(Some(c), name, out);
        }
    }
}
fn unwrap_v<'a>(el: Option<N<'a>>, name: &str) -> Vec<N<'a>> {
    let mut v = Vec::new();
    unwrap_(el, name, &mut v);
    v
}
fn is_p(b: &V) -> bool {
    &*blk_t(b) == "p"
}

impl<'a> Rd<'a> {
    pub fn new(z: &'a Zip, fl: Flags, parts: &Parts<'a>, rels: Rels, has_lrpb: bool) -> R<Rd<'a>> {
        let styles = Styles::new(parts.styles)?;
        let numbering = Numbering::new(parts.numbering, fl.docxfloat)?;
        let notes = |root: Option<N<'a>>, tag: &str| -> HashMap<Option<String>, N<'a>> {
            let mut m = HashMap::new();
            for n in children(root, tag) {
                m.insert(attr(Some(n), "id").map(|x| x.to_string()), n);
            }
            m
        };
        let fn_parts = notes(parts.footnotes, "footnote");
        let en_parts = notes(parts.endnotes, "endnote");
        let comment_parts = notes(parts.comments, "comment");
        let names: HashSet<&str> = z.entries.iter().map(|e| e.name.as_str()).collect();
        Ok(Rd { z, names, fl, rels, styles, indexed_runs: vec![], paragraphs: &[], para_styles: Default::default(), resolved: Default::default(), numbering, fn_parts, en_parts, comment_parts, comments: vec![], has_lrpb, page_wh: None, header_titles: vec![], footer_keep: vec![], hf: parts.hf.clone(), gap: None, depth: 0, npara: 0, ndraw: 0, hf_said: HashSet::new(), sectail: vec![] })
    }

    pub fn read(&mut self, parts: &Parts<'a>) -> R<(Vec<V>, Ctx)> {
        let root = parts.main_root;
        let body = desc(Some(root), "body");
        let mut ctx = Ctx::new();
        let mut blocks: Vec<V> = Vec::new();
        let sp = if body.is_some() { child(body, "sectPr") } else { None };
        let pg = child(sp, "pgSz");
        if pg.is_some() && attr(pg, "w").map_or(false, |x| !x.is_empty()) {
            let w = n_int(attr(pg, "w").unwrap(), 0, self.fl.docxfloat)? as f64 / 20.0;
            let h = n_int(attr_or(pg, "h", "16838"), 16838, self.fl.docxfloat)? as f64 / 20.0;
            self.page_wh = Some((w, h));
        }
        self.header_titles = vec![];
        self.footer_keep = vec![];
        self.hf_said.clear();
        self.sectail.clear();
        self.chrome(body, &mut ctx, &mut blocks)?;
        for h in self.header_titles.clone() {
            blocks.push(h);
        }
        self.container(body, &mut ctx, &mut blocks, true)?;
        for e in ctx.endnotes.clone() {
            blocks.push(e);
        }
        for (_, v) in std::mem::take(&mut self.sectail) {
            self.footer_keep.extend(v);
        }
        if !self.footer_keep.is_empty() {
            for b in self.footer_keep.iter() {
                b.set("page", V::Int(ctx.page));
            }
            for b in self.footer_keep.clone() {
                blocks.push(b);
            }
        }
        Ok((blocks, ctx))
    }

    fn chrome(&mut self, body: Option<N<'a>>, ctx: &mut Ctx, blocks: &mut Vec<V>) -> R<()> {
        let body = match body {
            None => return Ok(()),
            Some(b) => b,
        };
        let mut seen: HashSet<String> = HashSet::new();
        let pages = self.hf_pages(body)?;
        let sps = iter_named(body, "sectPr");
        let first_sp = sps.first().copied();
        for sp in sps.iter().copied() {
            for rf in element_iter(Some(sp)) {
                let rn = ln(rf);
                if rn != "headerReference" && rn != "footerReference" {
                    continue;
                }
                let tgt = match self.rels.get(attr(Some(rf), "id")) {
                    Some(t) => t.clone(),
                    None => continue,
                };
                if !self.names.contains(tgt.tgt.as_str()) || seen.contains(&tgt.tgt) {
                    continue;
                }
                seen.insert(tgt.tgt.clone());
                let root = match self.hf.get(&tgt.tgt) {
                    Some(r) => *r,
                    None => bail!("hf-not-loaded"),
                };
                let mut tmp: Vec<V> = Vec::new();
                let cand = rn == "headerReference"
                    && attr(Some(rf), "type") == Some("first")
                    && self.fl.fhdr
                    && element_iter(Some(sp)).any(|x| ln(x) == "titlePg")
                    && first_sp.map_or(false, |f| same(f, sp));
                let keep = self.rels.clone();
                if cand {
                    self.rels = rels_of(self.z, &tgt.tgt)?;
                }
                let res = self.container(Some(root), ctx, &mut tmp, false);
                self.rels = keep;
                res?;
                if let Some((_, at)) = pages.iter().find(|e| e.0 == tgt.tgt) {
                    let at = *at;
                    let v: Vec<V> = tmp.into_iter().filter(|b| !is_p(b) || !strip(&b.text("text")).is_empty()).collect();
                    match self.sectail.iter_mut().find(|e| e.0 == at) {
                        Some(e) => e.1.extend(v),
                        None => self.sectail.push((at, v)),
                    }
                    continue;
                }
                if self.fl.legacy && self.fl.hftab {
                    let footer = rn == "footerReference";
                    let dest = if footer { &mut self.footer_keep } else { &mut *blocks };
                    hf_tables(&mut self.hf_said, &tmp, dest, footer)?;
                }
                let txt = tmp.iter().filter(|b| is_p(b)).map(|b| b.text("text").to_string()).collect::<Vec<_>>().join("\n");
                if rn == "headerReference" && self.header_titles.is_empty() {
                    let bsize = self.styles.run_style(&self.styles.default_para, &None)?.size;
                    for b in tmp.iter() {
                        if is_p(b) {
                            let sz = match b.get("style") {
                                Some(st) if st.truthy() => match st.get("size") {
                                    Some(V::Float(f)) => f,
                                    Some(V::Int(i)) => i as f64,
                                    _ => 0.0,
                                },
                                _ => 0.0,
                            };
                            let t = b.text("text");
                            if sz >= 1.5 * bsize && char_len(&t) <= 150 && !strip(&t).is_empty() {
                                self.header_titles.push(b.with(vec![("outline", V::Int(1)), ("page", V::Int(1)), ("role", s("paragraph")), ("hdrtitle", V::Bool(true))]));
                            }
                        }
                    }
                }
                if cand {
                    let paras = tmp.iter().filter(|b| is_p(b) && !strip(&b.text("text")).is_empty()).count();
                    if paras >= 3 {
                        for b in tmp.iter() {
                            if is_p(b) && strip(&b.text("text")).is_empty() {
                                continue;
                            }
                            blocks.push(b.with(vec![("role", s("paragraph")), ("page", V::Int(1)), ("fhdr", V::Bool(true))]));
                        }
                        continue;
                    }
                }
                let mut txt = txt;
                if self.fl.legacy && self.fl.dochf {
                    let mut keep_ix: Vec<usize> = Vec::new();
                    for (i, b) in tmp.iter().enumerate() {
                        if !is_p(b) {
                            continue;
                        }
                        let t = b.text("text");
                        if crate::rx::exotic_fold(&t) || has_exotic_digit(&t) {
                            bail!("dochf-exotic");
                        }
                        if hf_sent(strip(&t)) && letters_ge12(&t) && !hf_furn(&t) {
                            keep_ix.push(i);
                        }
                    }
                    if !keep_ix.is_empty() {
                        for &i in &keep_ix {
                            let nb = tmp[i].with(vec![("role", s("paragraph")), ("page", V::Int(1)), ("hfsent", V::Bool(true))]);
                            if rn == "footerReference" && self.fl.dochfend {
                                self.footer_keep.push(nb);
                            } else {
                                blocks.push(nb);
                            }
                        }
                        let kept: Vec<V> = keep_ix.iter().map(|&i| tmp[i].clone()).collect();
                        tmp = tmp.into_iter().filter(|b| !kept.iter().any(|k| v_eq(k, b))).collect();
                        txt = tmp.iter().filter(|b| is_p(b)).map(|b| b.text("text").to_string()).collect::<Vec<_>>().join("\n");
                    }
                }
                let t = strip(&txt);
                if !t.is_empty() {
                    blocks.push(dict(vec![("t", s("p")), ("text", s(t)), ("role", s(if rn == "headerReference" { "header" } else { "footer" })), ("style", dict(vec![])), ("page", V::Int(1))]));
                }
            }
        }
        Ok(())
    }

    fn container(&mut self, el: Option<N<'a>>, ctx: &mut Ctx, out: &mut Vec<V>, top: bool) -> R<()> {
        self.depth += 1;
        if self.depth > 48 {
            bail!("deep-nesting");
        }
        let r = self.container0(el, ctx, out, top);
        self.depth -= 1;
        r
    }
    fn container0(&mut self, el: Option<N<'a>>, ctx: &mut Ctx, out: &mut Vec<V>, top: bool) -> R<()> {
        for c in element_iter(el) {
            let n = ln(c);
            if n == "p" {
                let start = ctx.page;
                let res = self.para(c, ctx, top)?;
                for b in res.iter() {
                    b.setdefault("page", V::Int(start));
                }
                if top && self.fl.tabsep24 {
                    if !res.is_empty() {
                        self.gap = Some((0, false));
                    } else {
                        let g = self.gap.unwrap_or((0, false));
                        self.gap = Some((g.0 + 1, g.1 || ctx.page > start));
                    }
                }
                out.extend(res);
                if top && !ctx.notes.is_empty() {
                    for nb in ctx.notes.iter() {
                        nb.set("page", V::Int(ctx.page));
                    }
                    out.extend(ctx.notes.drain(..));
                }
                if top && !self.sectail.is_empty() {
                    for sp in iter_named(c, "sectPr") {
                        if let Some(i) = self.sectail.iter().position(|e| e.0 == sp.id()) {
                            let (_, v) = self.sectail.remove(i);
                            out.extend(v.iter().map(|b| b.with(vec![("page", V::Int(ctx.page))])));
                        }
                    }
                }
            } else if n == "tbl" {
                let t = self.table(c, ctx)?;
                if let Some(t) = t {
                    let items: Vec<V> = if &*t.text("t") == "multi" { t.get("items").unwrap().items() } else { vec![t.clone()] };
                    for x in items {
                        x.set("page", V::Int(ctx.page));
                        if top && self.fl.tabsep24 {
                            let g = self.gap.unwrap_or((0, false));
                            x.set("gapn", V::Int(g.0));
                            x.set("gappb", V::Bool(g.1));
                            self.gap = Some((0, false));
                        }
                        out.push(x);
                    }
                }
            } else if n == "sdt" {
                if placeholder(c) {
                    continue;
                }
                self.container(child(Some(c), "sdtContent"), ctx, out, top)?;
            } else if matches!(n, "customXml" | "smartTag" | "ins" | "moveTo") {
                self.container(Some(c), ctx, out, top)?;
            } else if n == "oMathPara" {
                if !self.fl.omml {
                    bail!("omml");
                }
                let om = super::omml_fx::Om { mathparen: self.fl.mathparen, mathfn: self.fl.mathfn };
                let l = om.latex(c)?;
                out.push(dict(vec![("t", s("eq")), ("latex", s(&l)), ("display", V::Bool(true)), ("page", V::Int(ctx.page))]));
            }
        }
        Ok(())
    }

    fn psid_of(&self, ppr: Option<N<'a>>) -> Option<String> {
        match attr(child(ppr, "pStyle"), "val") {
            Some(v) if !v.is_empty() => Some(v.to_string()),
            _ => self.styles.default_para.clone(),
        }
    }

    fn para(&mut self, p: N<'a>, ctx: &mut Ctx, top: bool) -> R<Vec<V>> {
        let ppr = child(Some(p), "pPr");
        let psid = self.psid_of(ppr);
        let inherited = if let Some(prev) = self.para_styles.get(&psid) {
            prev.clone()
        } else {
            let name: Rc<str> = Rc::from(self.styles.name(&psid));
            let props = ParaStyle {
                heading: rx::heading_name(&name)?,
                name,
                outline: self.styles.para_prop(&psid, "outlineLvl"),
                numbering: self.styles.para_prop(&psid, "numPr"),
            };
            self.para_styles.insert(psid.clone(), props.clone());
            props
        };
        let sname = inherited.name;
        self.npara += 1;
        let mut out_objs: Vec<(usize, V)> = Vec::new();
        let mut buf = Buf::new();
        let mut sizes: Vec<(SKey, usize)> = Vec::new();
        let mut links: Vec<(String, String)> = Vec::new();
        let mut state = PState::default();
        self.runs(Some(p), ctx, &psid, &mut buf, &mut sizes, &mut links, &mut out_objs, &mut state)?;
        links.extend(state.flinks.iter().cloned());
        let text = buf.s;
        let mut outline: Option<i64> = None;
        let mut olv = if ppr.is_some() { child(ppr, "outlineLvl") } else { None };
        if olv.is_none() {
            olv = inherited.outline;
        }
        let mh = inherited.heading;
        if let Some(d) = mh {
            outline = Some(d);
        } else if let Some(o) = olv {
            let v = attr_or(Some(o), "val", "9");
            if isdigit(v)? {
                let iv = match py_int(attr(Some(o), "val").unwrap_or(""))? {
                    Some(x) => x,
                    None => bail!("outline-int"),
                };
                if iv < 9 {
                    outline = Some(iv + 1);
                }
            }
        }
        let lname = sname.as_ref();
        let is_title = (lname.eq_ignore_ascii_case("title") || lname == "제목") && outline.is_none();
        let mut npr = if ppr.is_some() { child(ppr, "numPr") } else { None };
        if npr.is_none() {
            npr = inherited.numbering;
        }
        let mut prefix = String::new();
        let mut lst: Option<V> = None;
        let mut num_id: Option<String> = None;
        let mut ilvl: i64 = 0;
        if let Some(np) = npr {
            num_id = attr(child(Some(np), "numId"), "val").map(|x| x.to_string());
            let iv = attr(child(Some(np), "ilvl"), "val").unwrap_or("0");
            ilvl = if iv.is_empty() { 0 } else { n_int(iv, 0, self.fl.docxfloat)? };
            if let Some(nid) = &num_id {
                if !nid.is_empty() && nid != "0" {
                    let (lab, bullet, _left) = self.numbering.label(nid, ilvl)?;
                    prefix = lab.clone();
                    if outline.is_none() {
                        lst = Some(dict(vec![("level", V::Int(ilvl)), ("ordered", V::Bool(!bullet)), ("marker", s(&lab)), ("explicit", V::Bool(true))]));
                    }
                }
            }
        }
        let ind = if ppr.is_some() { child(ppr, "ind") } else { None };
        let left = if ind.is_some() {
            let v = match attr(ind, "left") {
                Some(x) => x,
                None => attr_or(ind, "start", "0"),
            };
            if v.is_empty() { 0 } else { n_int(v, 0, self.fl.docxfloat)? }
        } else {
            0
        };
        let jc = if ppr.is_some() { attr_or(child(ppr, "jc"), "val", "") } else { "" };
        let st = if sizes.is_empty() {
            self.styles.run_style(&psid, &None)?
        } else {
            let mut bi = 0;
            for (i, e) in sizes.iter().enumerate() {
                if e.1 > sizes[bi].1 {
                    bi = i;
                }
            }
            let (k, _) = sizes.swap_remove(bi);
            RS { size: k.size, bold: k.bold, italic: k.italic, color: k.color, font: k.font, valign: None, raise: 0, hidden: false, caps: false, small_caps: false }
        };
        let style = dict(vec![("size", V::Float(st.size)), ("bold", V::Bool(st.bold)), ("italic", V::Bool(st.italic)), ("font", V::Str(st.font)), ("color", V::Str(st.color))]);
        let mut res: Vec<V> = Vec::new();
        let mut body = std::borrow::Cow::Borrowed(text.trim_matches(|c| c == '\r' || c == '\n'));
        if lst.is_none() && outline.is_none() && !is_title && strip(&prefix).is_empty() && !strip(&body).is_empty() && self.fl.docxtoclist {
            if let Some(lv) = rx::toc_name(&sname)? {
                let tb_ = toc_clean(&body)?;
                if !tb_.is_empty() {
                    body = std::borrow::Cow::Owned(tb_.clone());
                    let mo = toc_ord(&tb_)?;
                    let marker = match &mo {
                        Some((d, _)) => format!("{}.", d),
                        None => "\u{2022}".to_string(),
                    };
                    lst = Some(dict(vec![("level", V::Int(lv - 1)), ("ordered", V::Bool(mo.is_some())), ("marker", s(&marker)), ("explicit", V::Bool(true))]));
                    prefix = marker;
                    if let Some((_, end)) = &mo {
                        body = std::borrow::Cow::Owned(tb_[*end..].to_string());
                    }
                    npr = None;
                }
            }
        }
        let bstrip = strip(&body);
        if !bstrip.is_empty() || (!strip(&prefix).is_empty() && lst.is_none()) {
            let full = if !strip(&prefix).is_empty() && !bstrip.is_empty() { std::borrow::Cow::Owned(format!("{} {}", prefix, lstrip(&body))) } else { std::borrow::Cow::Borrowed(body.as_ref()) };
            let align = match jc {
                "center" => "CENTER".to_string(),
                "both" => "JUSTIFY".to_string(),
                "right" => "RIGHT".to_string(),
                o => py_upper_ascii_only(o)?,
            };
            let links_v = if links.is_empty() { V::None } else { list(links.iter().map(|(a, b)| tuple(vec![s(a), s(b)])).collect()) };
            let blk = dict(vec![
                ("t", s("p")),
                ("text", s(&clean(&full))),
                ("style", style.clone()),
                ("role", s("paragraph")),
                ("links", links_v),
                ("pinfo", dict(vec![("left", V::Int(left)), ("align", s(&align)), ("style_name", V::Str(sname)), ("nchars", V::Int(char_len(&bstrip) as i64))])),
            ]);
            if body.trim_matches(|c| c == '\t' || c == ' ').contains('\t') && outline.is_none() && lst.is_none() {
                let parts: Vec<V> = split_tabs(&bstrip).iter().map(|x| s(&clean(x))).collect();
                blk.set("cols", list(parts));
            }
            if let Some(o) = outline {
                blk.set("outline", V::Int(o.min(6)));
                blk.set("_authlv", V::Int(o.min(6)));
            }
            if is_title {
                blk.set("outline", V::Int(1));
                blk.set("is_title", V::Bool(true));
            }
            if let Some(l) = &lst {
                blk.set("list", l.clone());
            }
            if npr.is_some() {
                if let Some(nid) = &num_id {
                    if !nid.is_empty() && nid != "0" {
                        blk.set("nkey", tuple(vec![s(nid), V::Int(ilvl)]));
                    }
                }
            }
            let mut pcs: Vec<V> = Vec::new();
            if self.fl.lnsplitx && outline.is_none() && lst.is_none() && !is_title && !blk.has("cols") && strip(&text).contains('\n') && strip(&prefix).is_empty() && out_objs.is_empty() {
                let rl: Vec<&str> = text.split('\n').collect();
                let lbs = state.lb.clone().unwrap_or_default();
                if rl.len() == lbs.len() {
                    let n_ = rl.len();
                    let mut cand: Vec<usize> = Vec::new();
                    for k in 0..n_ {
                        let t_ = strip(rl[k]);
                        let lbk = lbs[k];
                        let nlen = char_len(t_);
                        let first_lower = t_.chars().next().map_or(false, |c| crate::pyuni::islower(c));
                        if !(lbk[0] > 0 && lbk[1] == 0 && (2..=80).contains(&nlen) && split_ws_count(t_) <= 12 && !(t_.ends_with('.') || t_.ends_with(',') || t_.ends_with(';') || t_.ends_with(':')) && !first_lower) {
                            continue;
                        }
                        if k == 0 || !strip(rl[k - 1]).is_empty() || !rl[..k].iter().any(|x| !strip(x).is_empty()) {
                            continue;
                        }
                        if k + 1 < n_ && !strip(rl[k + 1]).is_empty() && lbs[k + 1][0] > 0 {
                            continue;
                        }
                        cand.push(k);
                    }
                    if !cand.is_empty() {
                        let mut a = 0usize;
                        let mut ks = cand.clone();
                        ks.push(n_);
                        for k in ks {
                            if k > a {
                                let bd = rl[a..k].iter().map(|x| strip(x)).collect::<Vec<_>>().join("\n");
                                let bd = strip(&bd).to_string();
                                if !bd.is_empty() {
                                    pcs.push(blk.with(vec![("text", s(&clean(&bd))), ("style", style.with(vec![("bold", V::Bool(false))]))]));
                                }
                            }
                            if k < n_ {
                                pcs.push(blk.with(vec![("text", s(&clean(strip(rl[k])))), ("style", style.with(vec![("bold", V::Bool(true))]))]));
                            }
                            a = k + 1;
                        }
                    }
                }
            }
            if !pcs.is_empty() {
                res.extend(pcs);
            } else {
                res.push(blk);
            }
        }
        if out_objs.is_empty() {
            if state.page_breaks != 0 && top { ctx.page += state.page_breaks; }
            return Ok(res);
        }
        let pre: Vec<V> = out_objs.iter().filter(|(pos, o)| *pos == 0 || o.has("above")).map(|(_, o)| o.clone()).collect();
        let post: Vec<V> = out_objs.iter().filter(|(pos, o)| *pos > 0 && !o.has("above")).map(|(_, o)| o.clone()).collect();
        let mut all = pre;
        all.extend(res);
        all.extend(post);
        if state.page_breaks != 0 && top {
            ctx.page += state.page_breaks;
        }
        Ok(all)
    }

    #[allow(clippy::too_many_arguments)]
    fn runs(&mut self, el: Option<N<'a>>, ctx: &mut Ctx, psid: &Option<String>, buf: &mut Buf, sizes: &mut Vec<(SKey, usize)>, links: &mut Vec<(String, String)>, objs: &mut Vec<(usize, V)>, state: &mut PState) -> R<()> {
        self.depth += 1;
        if self.depth > 48 {
            bail!("deep-nesting");
        }
        let r = self.runs0(el, ctx, psid, buf, sizes, links, objs, state);
        self.depth -= 1;
        r
    }
    #[allow(clippy::too_many_arguments)]
    fn runs0(&mut self, el: Option<N<'a>>, ctx: &mut Ctx, psid: &Option<String>, buf: &mut Buf, sizes: &mut Vec<(SKey, usize)>, links: &mut Vec<(String, String)>, objs: &mut Vec<(usize, V)>, state: &mut PState) -> R<()> {
        for r in element_iter(el) {
            let n = ln(r);
            if n == "r" {
                self.run(r, None, ctx, psid, buf, sizes, objs, state)?;
            } else if n == "plain" && !self.paragraphs.is_empty() {
                let idx = attr(Some(r), "i").and_then(|i| i.parse::<usize>().ok()).ok_or_else(|| Bail("plain index".into()))?;
                let runs = self.paragraphs.get(idx).ok_or_else(|| Bail("missing plain runs".into()))?;
                for plain in runs {
                    self.run(r, Some(plain), ctx, psid, buf, sizes, objs, state)?;
                }
            } else if n == "hyperlink" {
                let start = buf.s.len();
                self.runs(Some(r), ctx, psid, buf, sizes, links, objs, state)?;
                let rid = attr(Some(r), "id");
                let url = match rid {
                    Some(x) if !x.is_empty() => self.rels.get(Some(x)).map(|t| t.tgt.clone()).unwrap_or_default(),
                    _ => String::new(),
                };
                let lt = strip(&buf.s[start..]).to_string();
                if !url.is_empty() && !lt.is_empty() {
                    links.push((lt, url));
                }
            } else if matches!(n, "ins" | "moveTo" | "smartTag" | "customXml" | "sdt" | "fldSimple" | "sdtContent" | "dir" | "bdo") {
                if n == "sdt" {
                    if placeholder(r) {
                        continue;
                    }
                    self.runs(child(Some(r), "sdtContent"), ctx, psid, buf, sizes, links, objs, state)?;
                    continue;
                }
                let start = buf.s.len();
                self.runs(Some(r), ctx, psid, buf, sizes, links, objs, state)?;
                if n == "fldSimple" {
                    let m = rx::hyperlink(attr_or(Some(r), "instr", ""));
                    let lt = strip(&buf.s[start..]).to_string();
                    if let Some(u) = m {
                        if !lt.is_empty() {
                            links.push((lt, u));
                        }
                    }
                }
            } else if n == "oMath" || n == "oMathPara" {
                if !self.fl.omml {
                    bail!("omml");
                }
                let om = super::omml_fx::Om { mathparen: self.fl.mathparen, mathfn: self.fl.mathfn };
                let l = om.latex(r)?;
                if n == "oMath" {
                    let t = format!(" ${}$ ", l);
                    buf.s.push_str(&t);
                    buf.n += t.chars().count();
                } else {
                    objs.push((buf.n, dict(vec![("t", s("eq")), ("latex", s(&l)), ("display", V::Bool(true))])));
                }
            }
        }
        Ok(())
    }

    #[allow(clippy::too_many_arguments)]
    fn run(&mut self, r: N<'a>, direct: Option<&PlainRun>, ctx: &mut Ctx, psid: &Option<String>, buf: &mut Buf, sizes: &mut Vec<(SKey, usize)>, objs: &mut Vec<(usize, V)>, state: &mut PState) -> R<()> {
        let resolve = |rp| -> R<RS> {
            let rsid = attr(child(rp, "rStyle"), "val").map(str::to_owned);
            let mut st = self.styles.run_style(psid, &rsid)?;
            rpr(rp, &mut st)?;
            Ok(st)
        };
        let index = match direct {
            Some(value) => value.style,
            None => attr(Some(r), "runIndex").filter(|_| !self.indexed_runs.is_empty())
                .map(|idx| idx.parse::<usize>()).transpose().map_err(|_| Bail("run index".into()))?,
        };
        let st = if let Some(idx) = index {
            let entry = self.resolved.entry(idx).or_default();
            if let Some(st) = entry.get(psid) {
                st.clone()
            } else {
                let rp = self.indexed_runs.get(idx).copied().ok_or_else(|| Bail("missing run style".into()))?;
                let st = resolve(Some(rp))?;
                entry.insert(psid.clone(), st.clone());
                st
            }
        } else {
            resolve(child(Some(r), "rPr"))?
        };
        if st.hidden {
            return Ok(());
        }
        let key = SKey { size: st.size, bold: st.bold, italic: st.italic, font: st.font, color: st.color };
        let up = {
            if st.small_caps && !st.caps && self.fl.docxscaps {
                false
            } else {
                (st.caps && self.fl.caps) || (st.small_caps && self.fl.smallcaps)
            }
        };
        macro_rules! add {
            ($sv:expr) => {{
                let sv: &str = $sv;
                if !state.instr_mode {
                    buf.s.push_str(sv);
                    buf.n += sv.chars().count();
                    let l = char_len(strip(sv));
                    match sizes.iter_mut().find(|e| e.0 == key) {
                        Some(e) => e.1 += l,
                        None => sizes.push((key.clone(), l)),
                    }
                    let lb = state.lb.get_or_insert_with(|| vec![[0, 0]]);
                    if sv == "\n" {
                        lb.push([0, 0]);
                    } else {
                        let last = lb.last_mut().unwrap();
                        last[if st.bold { 0 } else { 1 }] += l;
                    }
                }
            }};
        }
        macro_rules! add_text {
            ($text:expr) => {{
                    let t: std::borrow::Cow<'_, str> = $text;
                    let t = if up { std::borrow::Cow::Owned(t.to_uppercase()) } else { t };
                    let sup = st.valign.as_deref() == Some("superscript") || (st.raise > 0 && self.fl.pseudoraise);
                    if sup && sup_chars_fullmatch(&{
                        let x = strip(&t);
                        if x.is_empty() { "x".to_string() } else { x.to_string() }
                    })? {
                        if self.fl.pseudofn && digits_1_3(strip(&t))? {
                            let w = sup_wrap(&t);
                            add!(&w);
                        } else {
                            add!(&t);
                        }
                    } else {
                        add!(&t);
                    }
            }};
        }
        if let Some(value) = direct {
            return script_pieces(&value.text, |part| {
                add_text!(std::borrow::Cow::Borrowed(part));
                Ok(())
            });
        }
        for c in element_iter(Some(r)) {
            let n = ln(c);
            match n {
                "t" => add_text!(text_cow(c)),
                "tab" | "ptab" => add!("\t"),
                "br" => {
                    let ty = attr(Some(c), "type");
                    if ty == Some("page") {
                        if !self.has_lrpb {
                            state.page_breaks += 1;
                        }
                    } else if ty == Some("column") {
                    } else {
                        add!("\n");
                    }
                }
                "cr" => add!("\n"),
                "lastRenderedPageBreak" => state.page_breaks += 1,
                "noBreakHyphen" => add!("-"),
                "sym" => {
                    let ch = attr_or(Some(c), "char", "");
                    if let Some(v) = py_int16(ch)? {
                        let font = attr_or(Some(c), "font", "").to_lowercase();
                        let piece: String = if v >= 0xF000 || font.starts_with("wingdings") || font.starts_with("symbol") {
                            sym_map(v | 0xF000).unwrap_or("•").to_string()
                        } else {
                            if v < 0 || v > 0x10FFFF || (0xD800..=0xDFFF).contains(&v) {
                                bail!("sym-chr");
                            }
                            char::from_u32(v as u32).unwrap().to_string()
                        };
                        add!(&piece);
                    }
                }
                "fldChar" => {
                    let t = attr(Some(c), "fldCharType");
                    if t == Some("begin") {
                        state.fstack.push(Field { instr: String::new(), start: None });
                        state.instr_mode = true;
                        let cb = desc(child(Some(c), "ffData"), "checkBox");
                        if let Some(cb) = cb {
                            let chk = child(Some(cb), "checked");
                            let on = (chk.is_some() && !matches!(attr_or(chk, "val", "1"), "0" | "false")) || (chk.is_none() && matches!(attr_or(child(Some(cb), "default"), "val", "0"), "1" | "true"));
                            state.instr_mode = false;
                            add!(if on { "☒" } else { "☐" });
                            state.instr_mode = true;
                        }
                    } else if t == Some("separate") {
                        if let Some(f) = state.fstack.last_mut() {
                            f.start = Some(buf.s.len());
                        }
                        state.instr_mode = false;
                    } else if t == Some("end") {
                        let mut pending_button: Option<String> = None;
                        if let Some(f) = state.fstack.pop() {
                            if f.start.is_none() {
                                pending_button = Some(f.instr.clone());
                            }
                            let m = rx::hyperlink(&f.instr);
                            if let (Some(u), Some(st0)) = (m, f.start) {
                                let lt = strip(&buf.s[st0..]).to_string();
                                if !lt.is_empty() {
                                    state.flinks.push((lt, u));
                                }
                            }
                        }
                        state.instr_mode = state.fstack.last().map_or(false, |f| f.start.is_none());
                        if let Some(instr) = pending_button {
                            let bt = if self.fl.fldbutton { button_text(&instr)? } else { String::new() };
                            add!(&bt);
                        }
                    }
                }
                "instrText" => {
                    if let Some(f) = state.fstack.last_mut() {
                        f.instr.push_str(&text(c));
                    }
                }
                "footnoteReference" | "endnoteReference" => {
                    let fnb = n == "footnoteReference";
                    let nid = attr(Some(c), "id").map(|x| x.to_string());
                    let part = if fnb { self.fn_parts.get(&nid).copied() } else { self.en_parts.get(&nid).copied() };
                    let mark = if fnb {
                        ctx.fn_ += 1;
                        format!("[^{}]", ctx.fn_)
                    } else {
                        ctx.en += 1;
                        format!("[^e{}]", ctx.en)
                    };
                    add!(&mark);
                    let mut txt = String::new();
                    if let Some(pt) = part {
                        let mut tmp = Vec::new();
                        let mut c2 = Ctx::new();
                        self.container(Some(pt), &mut c2, &mut tmp, false)?;
                        txt = strip(&tmp.iter().filter(|b| is_p(b)).map(|b| b.text("text").to_string()).collect::<Vec<_>>().join(" ")).to_string();
                    }
                    let nb = dict(vec![("t", s("p")), ("text", s(&format!("{}: {}", mark, txt))), ("role", s(if fnb { "footnote" } else { "endnote" })), ("style", dict(vec![]))]);
                    if fnb {
                        ctx.notes.push(nb);
                    } else {
                        ctx.endnotes.push(nb);
                    }
                }
                "commentReference" => {
                    let cid = attr(Some(c), "id").map(|x| x.to_string());
                    if let Some(pt) = self.comment_parts.get(&cid).copied() {
                        let mut tmp = Vec::new();
                        let mut c2 = Ctx::new();
                        self.container(Some(pt), &mut c2, &mut tmp, false)?;
                        let txt = strip(&tmp.iter().filter(|b| is_p(b)).map(|b| b.text("text").to_string()).collect::<Vec<_>>().join(" ")).to_string();
                        if !txt.is_empty() {
                            self.comments.push(dict(vec![("author", s(attr_or(Some(pt), "author", ""))), ("text", s(&txt)), ("page", V::Int(ctx.page))]));
                        }
                    }
                }
                "drawing" => {
                    for b in self.drawing(c, ctx)? {
                        objs.push((buf.n, b));
                    }
                }
                "pict" | "object" => {
                    for b in self.vml(c, ctx)? {
                        objs.push((buf.n, b));
                    }
                }
                "AlternateContent" => {
                    let ch = child(Some(c), "Choice");
                    let fb = child(Some(c), "Fallback");
                    let use_ = if ch.is_some() && desc(ch, "drawing").is_some() { ch } else { fb };
                    for x in element_iter(use_) {
                        let xn = ln(x);
                        if xn == "drawing" {
                            for b in self.drawing(x, ctx)? {
                                objs.push((buf.n, b));
                            }
                        } else if xn == "pict" || xn == "object" {
                            for b in self.vml(x, ctx)? {
                                objs.push((buf.n, b));
                            }
                        }
                    }
                }
                _ => {}
            }
        }
        Ok(())
    }
}

fn sup_chars_fullmatch(t: &str) -> R<bool> {
    if has_exotic_digit(t) {
        bail!("rx-exotic");
    }
    Ok(!t.is_empty() && t.chars().all(|c| c.is_ascii_digit() || matches!(c, '*' | '†' | '‡')))
}
fn digits_1_3(t: &str) -> R<bool> {
    if has_exotic_digit(t) {
        bail!("rx-exotic");
    }
    Ok((1..=3).contains(&t.chars().count()) && t.chars().all(|c| c.is_ascii_digit()))
}
fn split_tabs(s_: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let mut last = 0;
    let b = s_.as_bytes();
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'\t' {
            let mut j = i;
            while j < b.len() && b[j] == b'\t' {
                j += 1;
            }
            out.push(&s_[last..i]);
            last = j;
            i = j;
        } else {
            i += 1;
        }
    }
    out.push(&s_[last..]);
    out
}
fn toc_ord(t: &str) -> R<Option<(String, usize)>> {
    if has_exotic_digit(t) {
        bail!("rx-exotic");
    }
    let nd = t.chars().take_while(|c| c.is_ascii_digit()).count();
    if nd == 0 || nd > 3 {
        return Ok(None);
    }
    let rest = &t[nd..];
    if !rest.starts_with('.') {
        return Ok(None);
    }
    let r2 = &rest[1..];
    let r3 = r2.trim_start_matches(is_space);
    if r3.len() == r2.len() {
        return Ok(None);
    }
    if r3.is_empty() {
        return Ok(None);
    }
    Ok(Some((t[..nd].to_string(), t.len() - r3.len())))
}
fn toc_clean(body: &str) -> R<String> {
    let mut t = strip(body).to_string();
    if t.contains('\t') {
        let mut parts: Vec<String> = t.split('\t').map(|x| strip(x).to_string()).collect();
        while parts.len() > 1 {
            let last = parts.last().unwrap();
            let trimmed = last.trim_matches(|c| c == ' ' || c == '.' || c == '\u{2026}' || c == '\u{b7}');
            if last.is_empty() || rx::toc_page(trimmed)? {
                parts.pop();
            } else {
                break;
            }
        }
        t = parts.iter().filter(|x| !x.is_empty()).cloned().collect::<Vec<_>>().join(" ");
    }
    let r = rx::toc_leader_sub(&t)?;
    Ok(strip(&r).to_string())
}

struct RowCell {
    c: i64,
    cs: i64,
    vm: Option<String>,
    kids: V,
    fill: Option<String>,
    bv: V,
}
fn gi(c: &V, k: &str) -> i64 {
    match c.get(k) {
        Some(V::Int(i)) => i,
        _ => panic!("gi {}", k),
    }
}
fn cell_empty(c: &V) -> bool {
    let kids = c.get("kids").map(|k| k.items()).unwrap_or_default();
    !kids.iter().any(|k| &*k.text("t") != "p" || !strip(&k.text("text")).is_empty())
}
fn same_cell(a: &V, b: &V) -> bool {
    a.ptr_eq(b)
}
fn bv_get(bv: &V, i: usize) -> Option<bool> {
    if let V::Tuple(t) = bv {
        if let V::Bool(b) = t[i] {
            return Some(b);
        }
    }
    None
}
impl<'a> Rd<'a> {
    fn drop_slivers(&self, grid: Vec<Vec<V>>, widths: &[i64], ncols: i64) -> R<(Vec<Vec<V>>, i64)> {
        let tot: i64 = widths.iter().sum();
        if widths.is_empty() || widths.len() as i64 != ncols || tot <= 0 {
            return Ok((grid, ncols));
        }
        let mut alone: HashSet<i64> = HashSet::new();
        for g in &grid {
            for c in g {
                if gi(c, "cs") == 1 {
                    alone.insert(gi(c, "c"));
                }
            }
        }
        let thr = if self.fl.sliver24 { 0.01 } else if self.fl.sliver3 { 0.03 } else { 0.015 };
        let mut drop: HashSet<i64> = HashSet::new();
        for (j, w) in widths.iter().enumerate() {
            if (*w as f64) < thr * (tot as f64) && !alone.contains(&(j as i64)) {
                drop.insert(j as i64);
            }
        }
        if drop.is_empty() {
            return Ok((grid, ncols));
        }
        let mut newc: HashMap<i64, i64> = HashMap::new();
        let mut k = 0;
        for j in 0..ncols {
            newc.insert(j, k);
            if !drop.contains(&j) {
                k += 1;
            }
        }
        for g in &grid {
            for c in g {
                let c0 = gi(c, "c");
                let end = c0 + gi(c, "cs");
                let covered: Vec<i64> = (c0..end).filter(|j| !drop.contains(j)).collect();
                c.set("cs", V::Int(std::cmp::max(1, covered.len() as i64)));
                let key = if !covered.is_empty() { covered[0] } else { c0 };
                match newc.get(&key) {
                    Some(v) => c.set("c", V::Int(*v)),
                    None => bail!("sliver-keyerror"),
                }
            }
        }
        Ok((grid, ncols - drop.len() as i64))
    }
    fn drop_empty_last_col(&self, grid: Vec<Vec<V>>, ncols: i64) -> (Vec<Vec<V>>, i64) {
        if ncols < 2 || grid.is_empty() {
            return (grid, ncols);
        }
        let mut last: Vec<V> = Vec::new();
        for row in &grid {
            let cs: Vec<&V> = row.iter().filter(|c| gi(c, "c") + gi(c, "cs") == ncols).collect();
            if cs.is_empty() {
                continue;
            }
            let c = cs[0];
            if gi(c, "cs") != 1 || !cell_empty(c) {
                return (grid, ncols);
            }
            last.push(c.clone());
        }
        if last.is_empty() {
            return (grid, ncols);
        }
        let g2: Vec<Vec<V>> = grid.into_iter().map(|row| row.into_iter().filter(|c| !last.iter().any(|l| same_cell(l, c))).collect()).collect();
        (g2, ncols - 1)
    }
    fn min_grid(&self, grid: Vec<Vec<V>>, ncols: i64) -> (Vec<Vec<V>>, i64) {
        let cells: Vec<&V> = grid.iter().flat_map(|g| g.iter()).collect();
        if cells.is_empty() {
            return (grid.clone(), ncols);
        }
        let mut used: Vec<i64> = Vec::new();
        for c in &cells {
            used.push(gi(c, "c"));
            used.push(gi(c, "c") + gi(c, "cs"));
        }
        used.sort_unstable();
        used.dedup();
        if used.len() as i64 - 1 == ncols && used[0] == 0 {
            return (grid.clone(), ncols);
        }
        for c in &cells {
            let a = used.iter().position(|x| *x == gi(c, "c")).unwrap() as i64;
            let b = used.iter().position(|x| *x == gi(c, "c") + gi(c, "cs")).unwrap() as i64;
            c.set("c", V::Int(a));
            c.set("cs", V::Int(b - a));
        }
        let n = used.len() as i64 - 1;
        (grid.clone(), n)
    }
    fn drop_spacer_rows(&self, grid: Vec<Vec<V>>) -> Vec<Vec<V>> {
        let n = grid.len();
        let mut out: Vec<Vec<V>> = Vec::new();
        for g in grid {
            let empty = g.iter().all(|c| {
                let kids = c.get("kids").unwrap().items();
                !kids.iter().any(|k| !strip(&k.text("text")).is_empty() || &*k.text("t") != "p")
            });
            let borderless = g.iter().all(|c| {
                let bv = c.get("bv").unwrap();
                !bv.is_none() && bv_get(&bv, 2) == Some(false) && bv_get(&bv, 3) == Some(false)
            });
            if !g.is_empty() && empty && borderless && n > 2 && !g.iter().any(|c| gi(c, "rs") > 1) {
                continue;
            }
            out.push(g);
        }
        for (i, g) in out.iter().enumerate() {
            for c in g {
                c.set("r", V::Int(i as i64));
            }
        }
        out
    }
    fn degen_tail(&self, grid: &[Vec<V>], k: usize, ncols: i64) -> R<bool> {
        let mut j = k as i64 - 1;
        while j >= 0 {
            let row = &grid[j as usize];
            if row.len() != 1 || gi(&row[0], "cs") < ncols || gi(&row[0], "rs") != 1 {
                return Ok(false);
            }
            let ks: Vec<V> = row[0].get("kids").unwrap().items().into_iter().filter(|x| &*x.text("t") != "p" || !strip(&x.text("text")).is_empty()).collect();
            if ks.len() == 1 && &*ks[0].text("t") == "p" {
                let outline = ks[0].get("outline").map_or(false, |o| o.truthy());
                let shade = row[0].get("shade").map_or(false, |o| o.truthy());
                let sn = match ks[0].get("pinfo") {
                    Some(pi) if pi.truthy() => pi.text("style_name").to_string(),
                    _ => String::new(),
                };
                if rx::exotic_fold(&sn) {
                    bail!("rx-exotic");
                }
                let low = sn.to_lowercase();
                if outline || shade || low.contains("heading") || low.contains("headline") || sn.contains("제목") || sn.contains("개요") {
                    return Ok(true);
                }
            }
            j -= 1;
        }
        Ok(true)
    }
    fn has_content(cell: &V) -> bool {
        for k in cell.get("kids").map(|x| x.items()).unwrap_or_default() {
            let t = k.text("t");
            let role_comment = k.str_of("role").map_or(false, |r| &*r == "comment");
            if &*t == "p" && !strip(&k.text("text")).is_empty() && !role_comment {
                return true;
            }
            if matches!(&*t, "table" | "figure" | "eq") {
                return true;
            }
            if &*t == "box" && Self::has_content(&k) {
                return true;
            }
        }
        false
    }
    fn page_cut_keep(&self, grid: &[Vec<V>], cuts: &[usize]) -> Vec<usize> {
        if !self.fl.pgmerge {
            return cuts.to_vec();
        }
        let sig = |row: &Vec<V>| -> std::collections::BTreeSet<i64> {
            let mut st = std::collections::BTreeSet::new();
            for c in row {
                st.insert(gi(c, "c"));
                st.insert(gi(c, "c") + gi(c, "cs"));
            }
            st
        };
        let mut out = Vec::new();
        for &k in cuts {
            let prose = grid[k..].iter().all(|row| row.iter().filter(|c| Self::has_content(c)).count() <= 1);
            let cont = !grid[k - 1].is_empty() && !grid[k].is_empty() && sig(&grid[k - 1]) == sig(&grid[k]);
            if prose || !cont {
                out.push(k);
            }
        }
        out
    }
    fn fw_cell(&self, row: &[V], ncols: i64) -> Option<V> {
        let full: Vec<&V> = row.iter().filter(|c| !cell_empty(c)).collect();
        if full.len() != 1 || gi(full[0], "rs") != 1 {
            return None;
        }
        let c = full[0];
        if gi(c, "cs") < std::cmp::max(2, ncols - 1) || row.iter().any(|x| gi(x, "rs") != 1) {
            return None;
        }
        Some(c.clone())
    }
    fn split_fullwidth_tail(&self, grid: &[Vec<V>], ncols: i64) -> Option<Vec<V>> {
        if ncols < 2 || grid.len() < 4 {
            return None;
        }
        let fw: Vec<Option<V>> = grid.iter().map(|r| self.fw_cell(r, ncols)).collect();
        let mut runs: Vec<(usize, usize)> = Vec::new();
        let mut k = 0;
        while k < grid.len() {
            if fw[k].is_some() {
                let mut j = k;
                while j < grid.len() && fw[j].is_some() {
                    j += 1;
                }
                let mut txt = 0;
                for i in k..j {
                    for x in fw[i].as_ref().unwrap().get("kids").unwrap().items() {
                        if &*x.text("t") == "p" {
                            txt += char_len(&x.text("text"));
                        }
                    }
                }
                if j - k >= 2 && txt >= 60 {
                    runs.push((k, j));
                }
                k = j;
            } else {
                k += 1;
            }
        }
        if runs.is_empty() {
            return None;
        }
        let multi = grid.iter().enumerate().filter(|(i, row)| fw[*i].is_none() && row.iter().filter(|c| !cell_empty(c)).count() >= 2).count();
        if multi < 2 {
            return None;
        }
        for (a, b) in &runs {
            for cut in [*a as i64, *b as i64] {
                if grid.iter().any(|row| row.iter().any(|c| gi(c, "r") < cut && cut < gi(c, "r") + gi(c, "rs"))) {
                    return None;
                }
            }
        }
        let mut items: Vec<V> = Vec::new();
        let mut last = 0usize;
        let mut rr = runs.clone();
        rr.push((grid.len(), grid.len()));
        for (a, b) in rr {
            let seg_src = &grid[last..a];
            if !seg_src.is_empty() {
                let mut seg: Vec<Vec<V>> = seg_src.iter().map(|g| g.iter().map(|c| c.copy()).collect()).collect();
                for (ri, g) in seg.iter().enumerate() {
                    for c in g {
                        c.set("r", V::Int(ri as i64));
                    }
                }
                let (s2, mut nc2) = self.min_grid(std::mem::take(&mut seg), ncols);
                let mut s2 = s2;
                if self.fl.dxemptycol {
                    let (s3, n3) = self.drop_empty_last_col(s2, nc2);
                    let (s4, n4) = self.min_grid(s3, n3);
                    s2 = s4;
                    nc2 = n4;
                }
                items.push(dict(vec![("t", s("table")), ("rows", rows_v(&s2)), ("ncols", V::Int(nc2)), ("kind", s("native"))]));
            }
            for i in a..b {
                for x in fw[i].as_ref().unwrap().get("kids").unwrap().items() {
                    x.pop("in_cell");
                    items.push(x);
                }
            }
            last = b;
        }
        Some(items)
    }

    fn toc_table(&mut self, tbl: N<'a>, ctx: &mut Ctx) -> R<Option<V>> {
        if iter_named(tbl, "tbl").len() != 1 {
            return Ok(None);
        }
        let mut n_toc = 0;
        for p in iter_named(tbl, "p") {
            let t: String = iter_named(p, "t").iter().map(|x| text(*x)).collect::<Vec<_>>().concat();
            let t = strip(&t).to_string();
            if t.is_empty() {
                continue;
            }
            let ppr = child(Some(p), "pPr");
            let nm = self.styles.name(&self.psid_of(ppr));
            if rx::toc_name(&nm)?.is_some() {
                n_toc += 1;
            } else if !rx::toc_page(&t)? {
                return Ok(None);
            }
        }
        if n_toc < 2 {
            return Ok(None);
        }
        let mut out: Vec<V> = Vec::new();
        for tr in unwrap_v(Some(tbl), "tr") {
            for tc in unwrap_v(Some(tr), "tc") {
                self.container(Some(tc), ctx, &mut out, false)?;
            }
        }
        let mut keep: Vec<V> = Vec::new();
        for b in out {
            let has_list = b.get("list").map_or(false, |l| l.truthy());
            if has_list || !rx::toc_page(strip(&b.text("text")))? {
                keep.push(b);
            }
        }
        if keep.is_empty() {
            return Ok(None);
        }
        Ok(Some(dict(vec![("t", s("multi")), ("items", list(keep))])))
    }

    fn table(&mut self, tbl: N<'a>, ctx: &mut Ctx) -> R<Option<V>> {
        if self.fl.docxtoclist {
            if let Some(tt) = self.toc_table(tbl, ctx)? {
                return Ok(Some(tt));
            }
        }
        let tblpr = child(Some(tbl), "tblPr");
        let mut tb = if tblpr.is_some() { child(tblpr, "tblBorders") } else { None };
        if tb.is_none() && tblpr.is_some() {
            let sid = attr(child(tblpr, "tblStyle"), "val").map(|x| x.to_string());
            tb = self.styles.table_borders(&sid);
        }
        let vis = |el: Option<N<'a>>, side: &str| -> Option<bool> {
            let el = el?;
            let mut e = child(Some(el), side);
            if e.is_none() && (side == "left" || side == "right") {
                e = child(Some(el), if side == "left" { "start" } else { "end" });
            }
            let e = e?;
            Some(!matches!(attr_or(Some(e), "val", "nil"), "nil" | "none"))
        };
        let mut trs = unwrap_v(Some(tbl), "tr");
        if self.fl.hiderow {
            let kept: Vec<N<'a>> = trs.iter().copied().filter(|tr| !no_height(*tr)).collect();
            if !kept.is_empty() {
                trs = kept;
            }
        }
        let mut grid_rows: Vec<Vec<RowCell>> = Vec::new();
        let mut page_rows: Vec<bool> = Vec::new();
        for tr in trs.iter().copied() {
            let mut row: Vec<RowCell> = Vec::new();
            let trpr0 = child(Some(tr), "trPr");
            let gb = if trpr0.is_some() { attr(child(trpr0, "gridBefore"), "val") } else { None };
            let mut col: i64 = match gb {
                Some(g) if !g.is_empty() && isdigit(g)? => match py_int(g)? {
                    Some(v) => v,
                    None => bail!("gridbefore"),
                },
                _ => 0,
            };
            for tc in unwrap_v(Some(tr), "tc") {
                let tcpr = child(Some(tc), "tcPr");
                let span = if tcpr.is_some() {
                    let v = attr_or(child(tcpr, "gridSpan"), "val", "1");
                    if v.is_empty() {
                        1
                    } else {
                        match py_int(v)? {
                            Some(x) => x,
                            None => bail!("gridspan"),
                        }
                    }
                } else {
                    1
                };
                let vm = if tcpr.is_some() { child(tcpr, "vMerge") } else { None };
                let vmode = vm.map(|v| match attr(Some(v), "val") {
                    Some(x) if !x.is_empty() => x.to_string(),
                    _ => "continue".to_string(),
                });
                let mut kids: Vec<V> = Vec::new();
                self.container(Some(tc), ctx, &mut kids, false)?;
                let tcb = if tcpr.is_some() { child(tcpr, "tcBorders") } else { None };
                let mut bv: Vec<Option<bool>> = Vec::new();
                for (side, inner) in [("left", "insideV"), ("right", "insideV"), ("top", "insideH"), ("bottom", "insideH")] {
                    let mut v = vis(tcb, side);
                    if v.is_none() && tb.is_some() {
                        v = vis(tb, inner);
                        if v.is_none() {
                            v = vis(tb, side);
                        }
                        if v.is_none() {
                            v = Some(false);
                        }
                    }
                    bv.push(v);
                }
                let shd = if tcpr.is_some() { child(tcpr, "shd") } else { None };
                let fill = if shd.is_some() { attr(shd, "fill") } else { None };
                let f2 = match fill {
                    Some(f) if !f.is_empty() => f,
                    _ => "auto",
                };
                let fill_v = if matches!(f2.to_lowercase().as_str(), "auto" | "ffffff") { None } else { Some(f2.to_lowercase()) };
                let bvv = if bv.iter().all(|x| x.is_some()) { tuple(bv.iter().map(|x| V::Bool(x.unwrap())).collect()) } else { V::None };
                row.push(RowCell { c: col, cs: span, vm: vmode, kids: list(kids), fill: fill_v, bv: bvv });
                col += span;
            }
            grid_rows.push(row);
            let first_tc = unwrap_v(Some(tr), "tc").into_iter().next();
            let fp = if first_tc.is_some() { desc(first_tc, "p") } else { None };
            page_rows.push(fp.map_or(false, |p| desc(Some(p), "lastRenderedPageBreak").is_some()));
        }
        if grid_rows.is_empty() {
            return Ok(None);
        }
        let mut widths: Vec<i64> = Vec::new();
        for g in children(child(Some(tbl), "tblGrid"), "gridCol") {
            let w = attr_or(Some(g), "w", "0");
            widths.push(if w.is_empty() { 0 } else { n_int(w, 0, self.fl.docxfloat)? });
        }
        let mut cells: Vec<V> = Vec::new();
        let mut open_at: HashMap<i64, V> = HashMap::new();
        for (r, row) in grid_rows.iter().enumerate() {
            for c in row {
                if c.vm.as_deref() == Some("continue") {
                    if let Some(top) = open_at.get(&c.c) {
                        top.set("rs", V::Int(gi(top, "rs") + 1));
                        let tk = top.get("kids").unwrap();
                        for k in c.kids.items() {
                            if !(&*k.text("t") == "p" && strip(&k.text("text")).is_empty()) {
                                tk.push(k);
                            }
                        }
                        continue;
                    }
                }
                let fill_v = match &c.fill {
                    Some(f) => s(f),
                    None => V::None,
                };
                let cell = dict(vec![
                    ("r", V::Int(r as i64)),
                    ("c", V::Int(c.c)),
                    ("rs", V::Int(1)),
                    ("cs", V::Int(c.cs)),
                    ("header", V::Bool(false)),
                    ("kids", c.kids.clone()),
                    ("bv", c.bv.clone()),
                    ("fill", fill_v.clone()),
                    ("shade", fill_v),
                ]);
                cells.push(cell.clone());
                if c.vm.as_deref() == Some("restart") {
                    open_at.insert(c.c, cell);
                } else {
                    open_at.remove(&c.c);
                }
            }
        }
        let nrows = grid_rows.len();
        let mut grid: Vec<Vec<V>> = vec![Vec::new(); nrows];
        for c in cells.iter() {
            grid[gi(c, "r") as usize].push(c.clone());
        }
        for rc in grid.iter_mut() {
            rc.sort_by_key(|c| gi(c, "c"));
        }
        for (i, tr) in trs.iter().enumerate() {
            let trpr = child(Some(*tr), "trPr");
            if trpr.is_some() && child(trpr, "tblHeader").is_some() && i < grid.len() {
                for c in &grid[i] {
                    c.set("header", V::Bool(true));
                }
            }
        }
        let mut ncols = cells.iter().map(|c| gi(c, "c") + gi(c, "cs")).max().unwrap_or(0);
        let (g1, n1) = self.drop_slivers(grid, &widths, ncols)?;
        ncols = n1;
        let grid = self.drop_spacer_rows(g1);
        let mut cuts: Vec<usize> = Vec::new();
        for (k, pr) in page_rows.iter().enumerate() {
            if *pr && 0 < k && k < grid.len() {
                let ki = k as i64;
                if !grid.iter().any(|g| g.iter().any(|c| gi(c, "r") < ki && ki < gi(c, "r") + gi(c, "rs"))) {
                    cuts.push(k);
                }
            }
        }
        if !cuts.is_empty() && self.fl.pgcut25 {
            let mut keep = Vec::new();
            for k in cuts.iter().copied() {
                if self.degen_tail(&grid, k, ncols)? {
                    keep.push(k);
                }
            }
            cuts = keep;
        }
        if !cuts.is_empty() {
            cuts = self.page_cut_keep(&grid, &cuts);
        }
        if !cuts.is_empty() {
            let mut nh = 0;
            while nh < grid.len() && !grid[nh].is_empty() && grid[nh].iter().all(|c| matches!(c.get("header"), Some(V::Bool(true)))) {
                nh += 1;
            }
            let mut parts: Vec<V> = Vec::new();
            let mut last = 0usize;
            let mut ks = cuts.clone();
            ks.push(grid.len());
            for k in ks {
                let mut seg: Vec<Vec<V>> = grid[last..k].to_vec();
                if last != 0 && nh != 0 && !self.fl.tabhdr24 {
                    let mut pre: Vec<Vec<V>> = grid[..nh].iter().map(|g| g.iter().map(|c| c.copy()).collect()).collect();
                    pre.extend(seg);
                    seg = pre;
                }
                for (ri, g) in seg.iter().enumerate() {
                    for c in g {
                        c.set("r", V::Int(ri as i64));
                    }
                }
                let (seg2, nc_part) = self.min_grid(seg, ncols);
                parts.push(dict(vec![("t", s("table")), ("rows", rows_v(&seg2)), ("ncols", V::Int(nc_part)), ("kind", s("native"))]));
                last = k;
            }
            return Ok(Some(dict(vec![("t", s("multi")), ("items", list(parts))])));
        }
        let mut grid = grid;
        if self.fl.dxemptycol {
            let (g, n) = self.drop_empty_last_col(grid, ncols);
            grid = g;
            ncols = n;
        }
        if self.fl.dxtail {
            if let Some(items) = self.split_fullwidth_tail(&grid, ncols) {
                return Ok(Some(dict(vec![("t", s("multi")), ("items", list(items))])));
            }
        }
        Ok(Some(dict(vec![("t", s("table")), ("rows", rows_v(&grid)), ("ncols", V::Int(ncols)), ("kind", s("native"))])))
    }

    fn geom_of(&self, ext: Option<N<'a>>) -> R<V> {
        if ext.is_some() {
            if let Some(cx) = attr(ext, "cx") {
                if !cx.is_empty() {
                    let w = match py_int(cx)? {
                        Some(x) => x,
                        None => bail!("extent-cx"),
                    };
                    let h = match py_int(attr_or(ext, "cy", "0"))? {
                        Some(x) => x,
                        None => bail!("extent-cy"),
                    };
                    return Ok(dict(vec![("w_pt", V::Float(w as f64 / 12700.0)), ("h_pt", V::Float(h as f64 / 12700.0))]));
                }
            }
        }
        Ok(V::None)
    }

    fn drawing(&mut self, d: N<'a>, ctx: &mut Ctx) -> R<Vec<V>> {
        let mut out: Vec<V> = Vec::new();
        let dp = desc(Some(d), "docPr");
        let alt = if dp.is_some() {
            let descr = attr(dp, "descr").unwrap_or("");
            let title = attr(dp, "title").filter(|x| !x.is_empty());
            let t = match title {
                Some(t) => format!(" {}", t),
                None => String::new(),
            };
            strip(&format!("{}{}", descr, t)).to_string()
        } else {
            String::new()
        };
        let ext = desc(Some(d), "extent");
        let geom = self.geom_of(ext)?;
        let txbx = iter_named(d, "txbxContent");
        let grp = desc(Some(d), "wgp");
        if grp.is_some() && txbx.len() >= 6 {
            let g = grp.unwrap();
            let mut items: Vec<([i64; 4], Vec<V>)> = Vec::new();
            for sp in iter_named(g, "wsp") {
                let tb = desc(Some(sp), "txbxContent");
                let off = desc(Some(sp), "off");
                let ex = desc(Some(sp), "ext");
                if tb.is_none() || off.is_none() || ex.is_none() {
                    continue;
                }
                let mut kids: Vec<V> = Vec::new();
                self.container(tb, ctx, &mut kids, false)?;
                let gi = |n: Option<N<'a>>, k: &str| -> R<i64> {
                    match py_int(attr_or(n, k, "0"))? {
                        Some(v) => Ok(v),
                        None => bail!("shape-int"),
                    }
                };
                let bb = [gi(off, "x")?, gi(off, "y")?, gi(ex, "cx")?, gi(ex, "cy")?];
                items.push((bb, kids));
            }
            let gx = desc(Some(g), "ext");
            let res = if gx.is_some() && !items.is_empty() {
                let c = attr_or(gx, "cx", "0");
                let cxv = if c.is_empty() {
                    0
                } else {
                    match py_int(c)? {
                        Some(v) => v,
                        None => bail!("shape-int"),
                    }
                };
                shape_grid(&items, 0.05 * cxv as f64)
            } else {
                None
            };
            if let Some((mut tab, used)) = res {
                let mut order: Vec<usize> = (0..items.len()).collect();
                order.sort_by_key(|&i| (items[i].0[1], items[i].0[0]));
                let mut tab_o = Some(tab.clone());
                let _ = &mut tab;
                for i in order {
                    if used[i] {
                        if let Some(t) = tab_o.take() {
                            out.push(t);
                        }
                    } else if !items[i].1.is_empty() {
                        out.push(dict(vec![("t", s("box")), ("kids", list(items[i].1.clone())), ("shape", s("textbox"))]));
                    }
                }
                return Ok(out);
            }
        }
        if !txbx.is_empty() {
            let mut above = false;
            if self.fl.anchorabove {
                let an = child(Some(d), "anchor");
                let pv = if an.is_some() { child(an, "positionV") } else { None };
                let po = if pv.is_some() { child(pv, "posOffset") } else { None };
                if pv.is_some() && po.is_some() && matches!(attr(pv, "relativeFrom"), Some("paragraph") | Some("line")) {
                    let pt = text(po.unwrap());
                    let a = py_int(&pt)?;
                    let cy = attr_or(ext, "cy", "0");
                    let cyv = if cy.is_empty() { Some(0) } else { py_int(cy)? };
                    above = match (a, cyv) {
                        (Some(a), Some(cyv)) => (a as f64) <= -0.5 * (cyv as f64) && a < 0,
                        _ => false,
                    };
                }
            }
            let here = self.npara;
            self.ndraw += 1;
            let ndraw = self.ndraw;
            for tb in txbx {
                let mut kids: Vec<V> = Vec::new();
                self.container(Some(tb), ctx, &mut kids, false)?;
                self.npara = here;
                if !kids.is_empty() {
                    let b = dict(vec![("t", s("box")), ("kids", list(kids)), ("shape", s("textbox"))]);
                    if above {
                        b.set("above", V::Bool(true));
                    }
                    if let Some(at) = shape_at(d, tb, here, ndraw)? {
                        b.set("at", at);
                    }
                    out.push(b);
                }
            }
            return Ok(out);
        }
        let gd = desc(Some(d), "graphicData");
        let uri = if gd.is_some() { attr_or(gd, "uri", "") } else { "" };
        if uri.ends_with("/chart") {
            let c = desc(gd, "chart");
            let tgt = self.rels.get(attr(c, "id")).map(|r| r.tgt.clone()).unwrap_or_default();
            let b = dict(vec![("t", s("figure")), ("kind", s("chart")), ("alt", s(&alt)), ("src", if tgt.is_empty() { V::None } else { s(&tgt) }), ("geom", geom)]);
            if self.names.contains(tgt.as_str()) {
                let hooks = match CHART_HOOKS.with(|h| h.borrow().clone()) {
                    Some(h) => h,
                    None => bail!("chart"),
                };
                let bytes = self.z.read(&tgt)?;
                let (tab, title) = hooks.chart_table(&bytes)?;
                if let Some(tab) = tab {
                    if tab.truthy() {
                        b.set("data", tab);
                        b.set("alt", s(if !alt.is_empty() { &alt } else if self.fl.charttl { "" } else { &title }));
                    }
                }
                if self.fl.charttl {
                    let bytes2 = self.z.read(&tgt)?;
                    for x in hooks.chart_labels(&bytes2)? {
                        out.push(dict(vec![("t", s("p")), ("text", s(&x)), ("role", s("paragraph")), ("chart_lbl", V::Bool(true))]));
                    }
                }
            }
            out.push(b);
            return Ok(out);
        }
        let blips = iter_named(d, "blip");
        if !blips.is_empty() {
            let b0 = Some(blips[0]);
            let emb = attr(b0, "embed").filter(|x| !x.is_empty());
            let key = match emb {
                Some(e) => Some(e),
                None => attr(b0, "link"),
            };
            let src = self.rels.get(key).map(|r| r.tgt.clone()).unwrap_or_default();
            out.push(dict(vec![("t", s("figure")), ("kind", s("image")), ("alt", s(&alt)), ("src", if src.is_empty() { V::None } else { s(&src) }), ("geom", geom)]));
            return Ok(out);
        }
        if uri.ends_with("/diagram") {
            out.push(dict(vec![("t", s("figure")), ("kind", s("diagram")), ("alt", s(&alt)), ("src", V::None), ("geom", geom)]));
        }
        Ok(out)
    }

    fn vml(&mut self, p: N<'a>, ctx: &mut Ctx) -> R<Vec<V>> {
        let mut out: Vec<V> = Vec::new();
        let tb = iter_named(p, "txbxContent");
        let here = self.npara;
        for t in tb.iter().copied() {
            let mut kids: Vec<V> = Vec::new();
            self.container(Some(t), ctx, &mut kids, false)?;
            self.npara = here;
            if !kids.is_empty() {
                let b = dict(vec![("t", s("box")), ("kids", list(kids)), ("shape", s("vml-textbox"))]);
                if let Some(at) = vml_at(t, here)? {
                    b.set("at", at);
                }
                out.push(b);
            }
        }
        if !tb.is_empty() {
            return Ok(out);
        }
        let im = desc(Some(p), "imagedata");
        if im.is_some() {
            let src = self.rels.get(attr(im, "id")).map(|r| r.tgt.clone()).unwrap_or_default();
            let shape = desc(Some(p), "shape");
            let alt = if shape.is_some() { attr_or(shape, "alt", "") } else { "" };
            out.push(dict(vec![("t", s("figure")), ("kind", s(if ln(p) == "pict" { "image" } else { "ole" })), ("alt", s(alt)), ("src", if src.is_empty() { V::None } else { s(&src) })]));
        }
        Ok(out)
    }
}
impl<'a> Rd<'a> {
    fn hf_pages(&mut self, body: N<'a>) -> R<Vec<(String, u32)>> {
        let sps = iter_named(body, "sectPr");
        if sps.len() < 2 || !self.fl.hfpage {
            return Ok(vec![]);
        }
        let mut parts: Vec<Vec<((&str, String), String)>> = vec![];
        for sp in &sps {
            let mut q: Vec<((&str, String), String)> = vec![];
            for r in elems(Some(*sp)) {
                let rn = ln(r);
                if rn != "headerReference" && rn != "footerReference" {
                    continue;
                }
                if let Some(t) = self.rels.get(attr(Some(r), "id")) {
                    let key = (rn, attr_or(Some(r), "type", "default").to_string());
                    match q.iter_mut().find(|e| e.0 == key) {
                        Some(e) => e.1 = t.tgt.clone(),
                        None => q.push((key, t.tgt.clone())),
                    }
                }
            }
            parts.push(q);
        }
        let used: Vec<String> = parts.iter().flat_map(|q| q.iter().map(|e| e.1.clone())).collect();
        let mut own = vec![0usize; sps.len()];
        let mut k = 0usize;
        for c in elems(Some(body)) {
            let i = k.min(sps.len() - 1);
            own[i] += iter_named(c, "t").iter().map(|x| split_ws_count(&text(*x))).sum::<usize>();
            for p in iter_named(c, "plain") {
                let runs = attr(Some(p), "i").and_then(|i| i.parse::<usize>().ok()).and_then(|i| self.paragraphs.get(i));
                for r in runs.ok_or_else(|| Bail("missing plain runs".into()))? {
                    let _: Result<(), ()> = script_pieces(&r.text, |piece| {
                        own[i] += split_ws_count(piece);
                        Ok(())
                    });
                }
            }
            k += iter_named(c, "sectPr").len();
        }
        let mut out: Vec<(String, u32)> = vec![];
        let mut said: Vec<String> = vec![];
        for (i, q) in parts.iter().enumerate() {
            let mut keys: Vec<&((&str, String), String)> = q.iter().collect();
            keys.sort_by_key(|e| (e.0 .0, e.0 .1 == "even"));
            for (key, n) in keys {
                if out.iter().any(|e| &e.0 == n) || used.iter().filter(|x| *x == n).count() > 1 || !self.names.contains(n.as_str()) || !hf_prose(&self.z.read(n)?) {
                    continue;
                }
                let root = match self.hf.get(n) {
                    Some(r) => *r,
                    None => bail!("hf-not-loaded"),
                };
                let t: Vec<String> = iter_named(root, "p")
                    .into_iter()
                    .filter(|p| !p.ancestors_of().any(|a| a.is_element() && ln(a) == "Fallback"))
                    .map(|p| {
                        let joined: String = iter_named(p, "t").iter().map(|x| text(*x)).collect();
                        joined.split(crate::util::is_space).filter(|x| !x.is_empty()).collect::<Vec<_>>().join(" ")
                    })
                    .collect();
                let e = (i + 1..sps.len()).find(|&j| parts[j].iter().any(|x| &x.0 == key)).unwrap_or(sps.len());
                let words: usize = t.iter().map(|x| split_ws_count(x)).sum();
                if t.iter().filter(|x| split_ws_count(x) >= 12).count() < 3 || own[i..e].iter().sum::<usize>() >= words {
                    continue;
                }
                if t.iter().filter(|x| said.contains(x)).count() * 2 < t.len() {
                    out.push((n.clone(), sps[i].id()));
                    said.extend(t);
                }
            }
        }
        Ok(out)
    }
}

fn hf_prose(d: &[u8]) -> bool {
    fn ws(b: u8) -> bool {
        matches!(b, b' ' | b'\t' | b'\n' | b'\r' | 0x0b | 0x0c)
    }
    fn find(h: &[u8], n: &[u8]) -> Option<usize> {
        h.windows(n.len()).position(|w| w == n)
    }
    if d.len() <= 300 {
        return false;
    }
    let mut count = 0;
    let mut rest = d;
    loop {
        let (p, next) = match find(rest, b"</w:p>") {
            Some(i) => (&rest[..i], Some(&rest[i + 6..])),
            None => (rest, None),
        };
        let mut joined: Vec<u8> = vec![];
        let mut at = 0usize;
        while let Some(i) = find(&p[at..], b"<w:t") {
            let start = at + i;
            let mut j = start + 4;
            at = start + 1;
            if j >= p.len() {
                break;
            }
            if ws(p[j]) {
                match p[j + 1..].iter().position(|&c| c == b'>') {
                    Some(k) => j += 1 + k,
                    None => continue,
                }
            }
            if p[j] != b'>' {
                continue;
            }
            match p[j + 1..].iter().position(|&c| c == b'<') {
                Some(k) => {
                    joined.extend_from_slice(&p[j + 1..j + 1 + k]);
                    at = j + 2 + k;
                }
                None => continue,
            }
        }
        if joined.split(|&c| ws(c)).filter(|x| !x.is_empty()).count() >= 12 {
            count += 1;
        }
        match next {
            Some(n) => rest = n,
            None => break,
        }
    }
    count >= 3
}

pub(crate) fn button_text(instr: &str) -> R<String> {
    use crate::structure::re::{Mode, Regex};
    if !instr.contains("BUTTON") {
        return Ok(String::new());
    }
    let re = Regex::compile("^\\s*(?:MACROBUTTON|GOTOBUTTON)\\s+\\S+\\s+(\\S.*?)\\s*$", 16).map_err(|_| Bail("button regex".into()))?;
    let c: Vec<char> = instr.chars().collect();
    let caps = match re.exec(&c, 0, Mode::Match, false) {
        Ok(Some(m)) => m,
        Ok(None) => return Ok(String::new()),
        Err(_) => bail!("regex step limit"),
    };
    let t = &c[caps[2] as usize..caps[3] as usize];
    let t = if t.len() > 2 && t[0] == '"' && t[t.len() - 1] == '"' { &t[1..t.len() - 1] } else { t };
    Ok(t.iter().collect())
}

fn says(t: &str) -> R<bool> {
    use crate::structure::re::{Mode, Regex};
    let e: &str = t.trim_end_matches(['"', '\'', '\u{201d}', '\u{2019}', ')', '\u{300d}', '\u{300f}', '\u{ff09}', ' ']);
    if e.ends_with('\u{3002}') {
        return Ok(true);
    }
    if !(e.ends_with('.') && split_ws_count(e) > 5) {
        return Ok(false);
    }
    let found = |pat: &str, x: &str| -> R<bool> {
        let re = Regex::compile(pat, 2).map_err(|_| Bail("says regex".into()))?;
        let c: Vec<char> = x.chars().collect();
        match re.exec(&c, 0, Mode::Search, false) {
            Ok(m) => Ok(m.is_some()),
            Err(_) => bail!("regex step limit"),
        }
    };
    let date = "(?<!\\d)(?<!\\w\\w, )(?<!\\w\\w,)(?:19|20)\\d\\d(?!\\d)|\\d{1,2}\\s*[./]\\s*\\d{1,2}\\s*[./]\\s*\\d{2,4}|\\d{1,2}\\s*\u{c6d4}|(?:jan(?:uary)?|feb(?:ruary)?|mar(?:ch)?|apr(?:il)?|may|june?|july?|aug(?:ust)?|sept?(?:ember)?|oct(?:ober)?|nov(?:ember)?|dec(?:ember)?)\\.?,?\\s+\\d|\\d\\s*(?:st|nd|rd|th)?\\s+(?:of\\s+)?(?:january|february|march|april|may|june|july|august|september|october|november|december)\\b";
    let short = "\\b(?:[A-Z]|co|corp|inc|ltd|dept|univ|et al|etc|jr|sr|st|no|vol|eds?)\\.$";
    Ok(!found(date, t)? && !found(short, e)?)
}

fn hf_tables(said: &mut HashSet<String>, tmp: &[V], out: &mut Vec<V>, footer: bool) -> R<()> {
    for b in tmp {
        if &*blk_t(b) != "table" {
            continue;
        }
        let mut lines: Vec<V> = vec![];
        for row in b.get("rows").map(|r| r.items()).unwrap_or_default() {
            for c in row.items() {
                for k in c.get("kids").map(|x| x.items()).unwrap_or_default() {
                    if is_p(&k) && !strip(&k.text("text")).is_empty() {
                        lines.push(k);
                    }
                }
            }
        }
        let mut found = false;
        for k in &lines {
            let t = k.text("text");
            if says(strip(&t))? {
                if crate::rx::exotic_fold(&t) || has_exotic_digit(&t) {
                    bail!("hftab-exotic");
                }
                if !hf_furn(&t) {
                    found = true;
                    break;
                }
            }
        }
        if found && 2 * lines.iter().filter(|k| said.contains(&*k.text("text"))).count() < lines.len() {
            for k in &lines {
                said.insert(k.text("text").to_string());
            }
            out.extend(lines.iter().map(|k| k.with(vec![("role", s("paragraph")), ("page", V::Int(1)), ("hfsent", V::Bool(true)), ("aside", s(if footer { "tail" } else { "head" }))])));
        }
    }
    Ok(())
}

fn no_height(tr: N) -> bool {
    let tcs = unwrap_v(Some(tr), "tc");
    if tcs.is_empty() || child(child(Some(tr), "trPr"), "trHeight").is_some() {
        return false;
    }
    for tc in tcs {
        let pr = child(Some(tc), "tcPr");
        let hm = child(pr, "hideMark");
        let on = hm.is_some() && !matches!(attr(hm, "val"), Some("0") | Some("false") | Some("off"));
        if !on || child(pr, "vMerge").is_some() {
            return false;
        }
        for x in tc.descendants().filter(|x| x.is_element()) {
            let n = ln(x);
            if matches!(n, "drawing" | "pict" | "object" | "sym" | "tbl" | "numPr" | "fldChar" | "footnoteReference" | "endnoteReference") || (n == "t" && !strip(&text(x)).is_empty()) {
                return false;
            }
        }
    }
    true
}

enum Num {
    I(i64),
    F(f64),
}
impl Num {
    fn v(&self) -> V {
        match self {
            Num::I(i) => V::Int(*i),
            Num::F(f) => V::Float(*f),
        }
    }
}
fn int_of(x: Option<&str>) -> R<Option<i64>> {
    match x {
        Some(t) => {
            let v = py_int(t)?;
            if v.map_or(false, |v| v.unsigned_abs() > 1 << 50) {
                bail!("shape offset large");
            }
            Ok(v)
        }
        None => Ok(None),
    }
}
fn xfrm(e: Option<N>, names: &[&str]) -> R<Option<Vec<i64>>> {
    let xf = child(e, "xfrm");
    let mut out = vec![];
    for n in names {
        let ab: [&str; 2] = if n.to_ascii_lowercase().ends_with("off") { ["x", "y"] } else { ["cx", "cy"] };
        for a in ab {
            match int_of(attr(child(xf, n), a))? {
                Some(v) => out.push(v),
                None => return Ok(None),
            }
        }
    }
    Ok(Some(out))
}
fn shape_at(d: N, tb: N, npara: i64, ndraw: i64) -> R<Option<V>> {
    let res = |from: Vec<V>, x: Num, y: Num, w: Num, h: Num| Some(tuple(vec![tuple(from), x.v(), y.v(), w.v(), h.v()]));
    if desc(Some(d), "wgp").is_some() || desc(Some(d), "wpc").is_some() {
        let sp = match tb.ancestors_of().find(|a| a.is_element() && ln(*a) == "wsp") {
            Some(x) => x,
            None => return Ok(None),
        };
        let v = match xfrm(child(Some(sp), "spPr"), &["off", "ext"])? {
            Some(v) => v,
            None => return Ok(None),
        };
        let (mut x, mut y, mut w, mut h) = (v[0] as f64, v[1] as f64, v[2] as f64, v[3] as f64);
        let mut grouped = false;
        for g in sp.ancestors_of().filter(|a| a.is_element() && ln(*a) == "grpSp") {
            let q = match xfrm(child(Some(g), "grpSpPr"), &["off", "ext", "chOff", "chExt"])? {
                Some(v) => v,
                None => return Ok(None),
            };
            let kx = q[2] as f64 / (if q[6] != 0 { q[6] } else { 1 }) as f64;
            let ky = q[3] as f64 / (if q[7] != 0 { q[7] } else { 1 }) as f64;
            x = q[0] as f64 + (x - q[4] as f64) * kx;
            y = q[1] as f64 + (y - q[5] as f64) * ky;
            w *= kx;
            h *= ky;
            grouped = true;
        }
        let n = |i: usize, f: f64| if grouped { Num::F(f) } else { Num::I(v[i]) };
        return Ok(res(vec![s("group"), V::Int(ndraw)], n(0, x), n(1, y), n(2, w), n(3, h)));
    }
    let an = child(Some(d), "anchor");
    if let Some(at) = attr(an, "at").filter(|a| !a.is_empty()) {
        let mut v = vec![];
        for p in at.split(crate::util::is_space).filter(|x| !x.is_empty()) {
            match int_of(Some(p))? {
                Some(i) => v.push(i),
                None => return Ok(None),
            }
        }
        if v.len() != 5 {
            return Ok(None);
        }
        return Ok(res(vec![s("group"), V::Int(npara), V::Int(v[0])], Num::I(v[1]), Num::I(v[2]), Num::I(v[3] - v[1]), Num::I(v[4] - v[2])));
    }
    let (ph, pv, ext) = (child(an, "positionH"), child(an, "positionV"), child(an, "extent"));
    let off = |p: Option<N>| -> R<Option<i64>> {
        match child(p, "posOffset") {
            Some(o) => int_of(Some(&text(o))),
            None => Ok(None),
        }
    };
    let rel = |p: Option<N>| attr(p, "relativeFrom").map_or(V::None, s);
    let x = match off(ph)? {
        Some(v) => v,
        None => return Ok(None),
    };
    let y = match off(pv)? {
        Some(v) => v,
        None => return Ok(None),
    };
    let (w, h) = match (int_of(attr(ext, "cx"))?, int_of(attr(ext, "cy"))?) {
        (Some(a), Some(b)) => (a, b),
        _ => return Ok(None),
    };
    Ok(res(vec![s("anchor"), V::Int(npara), rel(ph), rel(pv)], Num::I(x), Num::I(y), Num::I(w), Num::I(h)))
}
fn vml_at(tb: N, npara: i64) -> R<Option<V>> {
    let is = |a: &N, n: &str| a.is_element() && ln(*a) == n;
    let sp = match tb.ancestors_of().find(|a| is(a, "shape") || is(a, "rect") || is(a, "roundrect") || is(a, "oval")) {
        Some(x) => x,
        None => return Ok(None),
    };
    let style = attr_or(Some(sp), "style", "");
    const NAMES: [&str; 6] = ["margin-left", "margin-top", "left", "top", "width", "height"];
    let mut vals: [Option<f64>; 6] = [None; 6];
    let sp_ = crate::util::is_space;
    for seg in style.split(';') {
        let t = seg.trim_start_matches(sp_);
        let (i, rest) = match NAMES.iter().enumerate().find(|(_, n)| t.starts_with(**n)) {
            Some((i, n)) => (i, t[n.len()..].trim_start_matches(sp_)),
            None => continue,
        };
        let rest = match rest.strip_prefix(':') {
            Some(r) => r.trim_start_matches(sp_),
            None => continue,
        };
        if has_exotic_digit(rest) {
            bail!("vml style digits");
        }
        let body = rest.strip_prefix('-').unwrap_or(rest);
        let nd = body.find(|c: char| !(c.is_ascii_digit() || c == '.')).unwrap_or(body.len());
        if nd == 0 {
            continue;
        }
        let num = &rest[..rest.len() - body.len() + nd];
        let unit = body[nd..].trim_matches(sp_);
        let k = match unit {
            "pt" => 1.0,
            "in" => 72.0,
            "cm" => 28.35,
            "mm" => 2.835,
            "px" => 0.75,
            "" => 1.0,
            _ => continue,
        };
        match num.parse::<f64>() {
            Ok(v) => vals[i] = Some(v * k),
            Err(_) => bail!("vml style float"),
        }
    }
    let groups = sp.ancestors_of().filter(|a| is(a, "group")).count();
    let v = [vals[2].or(vals[0]), vals[3].or(vals[1]), vals[4], vals[5]];
    if v.iter().any(|x| x.is_none()) || groups > 1 {
        return Ok(None);
    }
    let mut out = vec![tuple(vec![s("vml"), V::Int(npara), V::Int(groups as i64)])];
    out.extend(v.iter().map(|x| V::Float(x.unwrap_or(0.0))));
    Ok(Some(tuple(out)))
}

fn rows_v(grid: &[Vec<V>]) -> V {
    list(grid.iter().map(|g| list(g.clone())).collect())
}

pub struct DocxResult {
    pub blocks: Vec<V>,
    pub meta: V,
    pub n_pages: i64,
    pub page_wh: Option<(f64, f64)>,
    pub comments: Vec<V>,
    pub styles_lang: Option<Option<String>>,
}

thread_local! {
    pub static TIMES: std::cell::RefCell<Vec<(&'static str, f64)>> = std::cell::RefCell::new(Vec::new());
}
fn tick(t: &mut std::time::Instant, name: &'static str) {
    let n = std::time::Instant::now();
    TIMES.with(|x| x.borrow_mut().push((name, (n - *t).as_secs_f64() * 1000.0)));
    *t = n;
}
pub fn read_docx(data: std::rc::Rc<Vec<u8>>, fl: Flags) -> R<DocxResult> {
    let z = Zip::open(data)?;
    read_docx_z(&z, fl)
}
pub fn read_docx_z(z: &Zip, fl: Flags) -> R<DocxResult> {
    read_generated(z, fl, None)
}

pub(crate) fn read_generated(z: &Zip, fl: Flags, run_table: Option<&ReaderRuns>) -> R<DocxResult> {
    let mut tm = std::time::Instant::now();
    TIMES.with(|x| x.borrow_mut().clear());
    let z = z;
    tick(&mut tm, "zip_open");
    let names: HashSet<&str> = z.entries.iter().map(|e| e.name.as_str()).collect();
    let mut main = "word/document.xml".to_string();
    if names.contains("[Content_Types].xml") {
        let b = z.read("[Content_Types].xml")?;
        let t = decode(&b)?;
        let doc = parse(t)?;
        for o in doc.root_element().children().filter(|c| c.is_element()) {
            if plain_attr(o, "ContentType").unwrap_or("").ends_with("document.main+xml") {
                main = plain_attr(o, "PartName").unwrap_or("/word/document.xml").trim_start_matches('/').to_string();
            }
        }
    }
    if !names.contains(main.as_str()) {
        bail!("main-missing");
    }
    let rels = rels_of(&z, &main)?;
    let main_bytes = z.read_cow(&main)?;
    let has_lrpb = memchr::memmem::find(&main_bytes, b"lastRenderedPageBreak").is_some();
    let part_by_type = |typ: &str| -> R<Option<std::borrow::Cow<'_, [u8]>>> {
        for id in rels.order.iter() {
            let r = &rels.map[id];
            if r.typ == typ && !r.ext && names.contains(r.tgt.as_str()) {
                return Ok(Some(z.read_cow(&r.tgt)?));
            }
        }
        Ok(None)
    };
    let styles_name: Option<String> = rels.order.iter().map(|id| &rels.map[id]).find(|r| r.typ == "styles" && !r.ext && names.contains(r.tgt.as_str())).map(|r| r.tgt.clone());
    let b_styles = part_by_type("styles")?;
    let b_num = part_by_type("numbering")?;
    let b_fn = part_by_type("footnotes")?;
    let b_en = part_by_type("endnotes")?;
    let b_cm = part_by_type("comments")?;
    let b_core = if names.contains("docProps/core.xml") { Some(z.read_cow("docProps/core.xml")?) } else { None };
    fn dec<'x>(b: &'x Option<std::borrow::Cow<'_, [u8]>>) -> R<Option<&'x str>> {
        match b {
            None => Ok(None),
            Some(x) => Ok(Some(decode(x)?)),
        }
    }
    let t_main: &str = decode(&main_bytes)?;
    let t_styles = dec(&b_styles)?;
    let t_num = dec(&b_num)?;
    let t_fn = dec(&b_fn)?;
    let t_en = dec(&b_en)?;
    let t_cm = dec(&b_cm)?;
    let t_core = dec(&b_core)?;
    fn pd<'x>(t: &Option<&'x str>) -> R<Option<Doc<'x>>> {
        match t {
            None => Ok(None),
            Some(x) => Ok(Some(parse(x)?)),
        }
    }
    fn root<'x>(d: &'x Option<Doc<'x>>) -> Option<N<'x>> {
        d.as_ref().map(|x| x.root_element())
    }
    tick(&mut tm, "inflate_decode");
    let d_main = parse(t_main)?;
    let d_styles = pd(&t_styles)?;
    let d_num = pd(&t_num)?;
    let d_fn = pd(&t_fn)?;
    let d_en = pd(&t_en)?;
    let d_cm = pd(&t_cm)?;
    let d_core = pd(&t_core)?;
    let main_root = d_main.root_element();
    tick(&mut tm, "xml_parse_all");
    let body = desc(Some(main_root), "body");
    let mut hf_names: Vec<String> = Vec::new();
    if let Some(bd) = body {
        for sp in iter_named(bd, "sectPr") {
            for rf in element_iter(Some(sp)) {
                let rn = ln(rf);
                if rn != "headerReference" && rn != "footerReference" {
                    continue;
                }
                if let Some(t) = rels.get(attr(Some(rf), "id")) {
                    if names.contains(t.tgt.as_str()) && !hf_names.contains(&t.tgt) {
                        hf_names.push(t.tgt.clone());
                    }
                }
            }
        }
    }
    let mut hf_texts: Vec<String> = Vec::new();
    for n in &hf_names {
        let b = z.read(n)?;
        hf_texts.push(decode(&b)?.to_string());
    }
    let mut hf_docs: Vec<Doc<'_>> = Vec::new();
    for t in &hf_texts {
        hf_docs.push(parse(t)?);
    }
    let mut hf: HashMap<String, N<'_>> = HashMap::new();
    for (n, d) in hf_names.iter().zip(hf_docs.iter()) {
        hf.insert(n.clone(), d.root_element());
    }
    let parts = Parts { styles: root(&d_styles), numbering: root(&d_num), footnotes: root(&d_fn), endnotes: root(&d_en), comments: root(&d_cm), main_root, hf };
    let indexed = run_table.map(|t| parse(&t.xml)).transpose()?;
    let mut rd = Rd::new(&z, fl, &parts, rels, has_lrpb)?;
    if let Some(data) = run_table { rd.paragraphs = &data.paragraphs; }
    if let Some(table) = &indexed {
        rd.indexed_runs = children(Some(table.root_element()), "rPr");
    }
    tick(&mut tm, "hf_init");
    let (blocks, ctx) = rd.read(&parts)?;
    tick(&mut tm, "read");
    let mut title = V::None;
    let mut author = V::None;
    let mut created = V::None;
    let mut modified = V::None;
    if let Some(r) = root(&d_core) {
        for c in element_iter(Some(r)) {
            let t = text(c);
            if t.is_empty() {
                continue;
            }
            match ln(c) {
                "title" => title = s(strip(&t)),
                "creator" => author = s(strip(&t)),
                "created" => created = s(strip(&t)),
                "modified" => modified = s(strip(&t)),
                _ => {}
            }
        }
    }
    let meta = dict(vec![("title", title), ("author", author), ("creation date", created), ("modification date", modified)]);
    let styles_lang = match (&styles_name, root(&d_styles)) {
        (Some(n), Some(r)) if n == "word/styles.xml" => lang_from_styles_fx(r).ok(),
        _ => None,
    };
    Ok(DocxResult { blocks, meta, n_pages: ctx.page, page_wh: rd.page_wh, comments: rd.comments.clone(), styles_lang })
}

fn shape_grid(items: &[([i64; 4], Vec<V>)], tol: f64) -> Option<(V, Vec<bool>)> {
    let ok = |it: &([i64; 4], Vec<V>)| -> bool {
        let (bb, bl) = (&it.0, &it.1);
        if bb[2] <= 0 || bb[3] <= 0 {
            return false;
        }
        if bl.is_empty() || bl.len() > 3 {
            return false;
        }
        for b in bl {
            match b.get("t") {
                None => {}
                Some(V::Str(t)) if &*t == "p" => {}
                _ => return false,
            }
        }
        let mut n = 0usize;
        for b in bl {
            n += match b.get("text") {
                Some(V::Str(t)) => char_len(&t),
                Some(_) => return false,
                None => 0,
            };
        }
        n <= 90 && !bl.iter().any(|b| b.get("list").map_or(false, |l| l.truthy()))
    };
    let cand: Vec<usize> = (0..items.len()).filter(|&i| ok(&items[i])).collect();
    if cand.len() < 6 {
        return None;
    }
    let mut sorted = cand.clone();
    sorted.sort_by_key(|&i| (items[i].0[1], items[i].0[0]));
    let mut rows: Vec<Vec<usize>> = Vec::new();
    for &it in &sorted {
        let mut placed = false;
        for r in rows.iter_mut() {
            let h = std::cmp::min(items[it].0[3], items[r[0]].0[3]);
            if ((items[it].0[1] - items[r[0]].0[1]).abs() as f64) <= 0.35 * (h as f64) {
                r.push(it);
                placed = true;
                break;
            }
        }
        if !placed {
            rows.push(vec![it]);
        }
    }
    for r in rows.iter_mut() {
        r.sort_by_key(|&i| items[i].0[0]);
    }
    let mut best: Option<(usize, usize)> = None;
    let mut i = 0;
    while i < rows.len() {
        let n = rows[i].len();
        let mut j = i;
        while j + 1 < rows.len() && rows[j + 1].len() == n {
            j += 1;
        }
        let grid = &rows[i..=j];
        let mut good = n >= 2 && grid.len() >= 3;
        if good {
            'a: for r in grid {
                for c in 0..n {
                    if ((items[r[c]].0[0] - items[grid[0][c]].0[0]).abs() as f64) > tol {
                        good = false;
                        break 'a;
                    }
                }
            }
        }
        if good {
            for k in 0..grid.len() - 1 {
                let (a, b) = (&items[grid[k][0]].0, &items[grid[k + 1][0]].0);
                if !((a[1] as f64) + (a[3] as f64) * 0.5 < (b[1] + b[3]) as f64) {
                    good = false;
                    break;
                }
            }
        }
        if good {
            let bw = best.map(|(a, b)| (b - a + 1) * rows[a].len());
            if bw.map_or(true, |w| grid.len() * n > w) {
                best = Some((i, j));
            }
        }
        i = j + 1;
    }
    let (b0, b1) = best?;
    let grid = &rows[b0..=b1];
    let mut used = vec![false; items.len()];
    let mut trows: Vec<V> = Vec::new();
    for (r_i, r) in grid.iter().enumerate() {
        let mut row: Vec<V> = Vec::new();
        for (c_i, &it) in r.iter().enumerate() {
            used[it] = true;
            let mut kids: Vec<V> = Vec::new();
            for b in &items[it].1 {
                let k = b.copy();
                k.pop("list");
                kids.push(k);
            }
            row.push(dict(vec![("r", V::Int(r_i as i64)), ("c", V::Int(c_i as i64)), ("rs", V::Int(1)), ("cs", V::Int(1)), ("header", V::Bool(false)), ("kids", list(kids))]));
        }
        trows.push(list(row));
    }
    Some((dict(vec![("t", s("table")), ("rows", list(trows)), ("ncols", V::Int(grid[0].len() as i64)), ("kind", s("native"))]), used))
}

fn lang_from_styles_fx(root: N) -> R<Option<String>> {
    let dd = root.descendants().find(|e| e.is_element() && ln(*e) == "docDefaults");
    let el = dd.and_then(|d| d.descendants().find(|e| e.is_element() && ln(*e) == "lang"));
    match el {
        Some(el) => crate::docmeta::lang_ok(attr(Some(el), "val")),
        None => Ok(None),
    }
}

fn hf_sent(t: &str) -> bool {
    crate::xlsx::fmt::rx!(r"[.\x{3002}][\t\n\x0b\x0c\r\x1c-\x1f \x{85}\x{a0}\x{1680}\x{2000}-\x{200a}\x{2028}\x{2029}\x{202f}\x{205f}\x{3000}]*(?:\n?\z)").is_match(t)
}
fn hf_furn(t: &str) -> bool {
    crate::xlsx::fmt::rx!(r"(?i)\x{a9}|copyright|\x08page\x08|[0-9]+[\t\n\x0b\x0c\r\x1c-\x1f \x{85}\x{a0}\x{1680}\x{2000}-\x{200a}\x{2028}\x{2029}\x{202f}\x{205f}\x{3000}]*(?:/|of)[\t\n\x0b\x0c\r\x1c-\x1f \x{85}\x{a0}\x{1680}\x{2000}-\x{200a}\x{2028}\x{2029}\x{202f}\x{205f}\x{3000}]*[0-9]+|\x08all rights\x08|confidential|\x{d398}\x{c774}\x{c9c0}").is_match(t)
}
fn letters_ge12(t: &str) -> bool {
    t.chars().filter(|c| crate::unitab2::is_w(*c) && *c != '_' && !c.is_ascii_digit() && !crate::unitab::is_nd(*c)).count() >= 12
}
fn v_eq(a: &V, b: &V) -> bool {
    match (a, b) {
        (V::None, V::None) => true,
        (V::Bool(x), V::Bool(y)) => x == y,
        (V::Int(x), V::Int(y)) => x == y,
        (V::Float(x), V::Float(y)) => x == y,
        (V::Int(x), V::Float(y)) | (V::Float(y), V::Int(x)) => (*x as f64) == *y,
        (V::Bool(x), V::Int(y)) | (V::Int(y), V::Bool(x)) => (*x as i64) == *y,
        (V::Str(x), V::Str(y)) => x == y,
        (V::List(x), V::List(y)) => {
            let (x, y) = (x.borrow(), y.borrow());
            x.len() == y.len() && x.iter().zip(y.iter()).all(|(p, q)| v_eq(p, q))
        }
        (V::Tuple(x), V::Tuple(y)) => x.len() == y.len() && x.iter().zip(y.iter()).all(|(p, q)| v_eq(p, q)),
        (V::Dict(x), V::Dict(y)) => {
            let (x, y) = (x.borrow(), y.borrow());
            x.len() == y.len() && x.iter().all(|(k, v)| y.iter().any(|(k2, v2)| k == k2 && v_eq(v, v2)))
        }
        _ => false,
    }
}

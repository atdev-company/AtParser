// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use crate::bail;
use crate::rx;
use crate::styles::*;
use crate::util::*;
use crate::val::*;
use crate::xmlt::*;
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
    font: String,
    color: String,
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

pub struct Rd<'a> {
    z: &'a Zip,
    names: HashSet<&'a str>,
    fl: Flags,
    rels: Rels,
    styles: Styles<'a>,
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
}

fn blk_t(b: &V) -> Rc<str> {
    b.text("t")
}
use std::rc::Rc;

pub(crate) fn clean(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut pending = None;
    for c in s.chars() {
        match c {
            '\0'..='\x08' | '\x0b' | '\x0c' | '\x0e'..='\x1f' | '\u{fffe}' | '\u{ffff}' => (),
            ' ' | '\t' | '\u{a0}' => {
                pending = Some(if pending.is_none() && c == '\u{a0}' { c } else { ' ' });
            }
            _ => {
                if let Some(space) = pending.take() {
                    if !out.is_empty() || space != ' ' { out.push(space); }
                }
                out.push(c);
            }
        }
    }
    if pending == Some('\u{a0}') { out.push('\u{a0}'); }
    out
}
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
    pr.is_some() && child(pr, "showingPlcHdr").is_some()
}
fn unwrap_<'a>(el: Option<N<'a>>, name: &str, out: &mut Vec<N<'a>>) {
    for c in elems(el) {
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
        Ok(Rd { z, names, fl, rels, styles, numbering, fn_parts, en_parts, comment_parts, comments: vec![], has_lrpb, page_wh: None, header_titles: vec![], footer_keep: vec![], hf: parts.hf.clone(), gap: None, depth: 0 })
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
        self.chrome(body, &mut ctx, &mut blocks)?;
        for h in self.header_titles.clone() {
            blocks.push(h);
        }
        self.container(body, &mut ctx, &mut blocks, true)?;
        for e in ctx.endnotes.clone() {
            blocks.push(e);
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
        let sps = iter_named(body, "sectPr");
        let first_sp = sps.first().copied();
        for sp in sps.iter().copied() {
            for rf in elems(Some(sp)) {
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
                    && elems(Some(sp)).iter().any(|x| ln(*x) == "titlePg")
                    && first_sp.map_or(false, |f| same(f, sp));
                let keep = self.rels.clone();
                if cand {
                    self.rels = rels_of(self.z, &tgt.tgt)?;
                }
                let res = self.container(Some(root), ctx, &mut tmp, false);
                self.rels = keep;
                res?;
                let txt = tmp.iter().filter(|b| is_p(b)).map(|b| b.text("text").to_string()).collect::<Vec<_>>().join("\n");
                if rn == "headerReference" && self.header_titles.is_empty() {
                    let bsize = self.styles.run_style(&self.styles.default_para.clone(), &None)?.size;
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
        for c in elems(el) {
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
                let om = crate::omml::Om { mathparen: self.fl.mathparen, mathfn: self.fl.mathfn };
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
        let sname = self.styles.name(&psid);
        let mut out_objs: Vec<(usize, V)> = Vec::new();
        let mut buf = Buf::new();
        let mut sizes: Vec<(SKey, usize)> = Vec::new();
        let mut links: Vec<(String, String)> = Vec::new();
        let mut state = PState::default();
        self.runs(Some(p), ctx, &psid, &mut buf, &mut sizes, &mut links, &mut out_objs, &mut state)?;
        links.extend(state.flinks.iter().cloned());
        let text = buf.s.clone();
        let mut outline: Option<i64> = None;
        let mut olv = if ppr.is_some() { child(ppr, "outlineLvl") } else { None };
        if olv.is_none() {
            olv = self.styles.para_prop(&psid, "outlineLvl");
        }
        let mh = rx::heading_name(&sname)?;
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
        let lname = sname.as_str();
        let is_title = (lname.eq_ignore_ascii_case("title") || lname == "제목") && outline.is_none();
        let mut npr = if ppr.is_some() { child(ppr, "numPr") } else { None };
        if npr.is_none() {
            npr = self.styles.para_prop(&psid, "numPr");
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
        let mut st = self.styles.run_style(&psid, &None)?;
        if !sizes.is_empty() {
            let mut bi = 0;
            for (i, e) in sizes.iter().enumerate() {
                if e.1 > sizes[bi].1 {
                    bi = i;
                }
            }
            let k = &sizes[bi].0;
            st = RS { size: k.size, bold: k.bold, italic: k.italic, color: k.color.clone(), font: k.font.clone(), valign: None, raise: 0, hidden: false, caps: false, small_caps: false };
        }
        let style = dict(vec![("size", V::Float(st.size)), ("bold", V::Bool(st.bold)), ("italic", V::Bool(st.italic)), ("font", s(&st.font)), ("color", s(&st.color))]);
        let mut res: Vec<V> = Vec::new();
        let mut body: String = text.trim_matches(|c| c == '\r' || c == '\n').to_string();
        if lst.is_none() && outline.is_none() && !is_title && strip(&prefix).is_empty() && !strip(&body).is_empty() && self.fl.docxtoclist {
            if let Some(lv) = rx::toc_name(&sname)? {
                let tb_ = toc_clean(&body)?;
                if !tb_.is_empty() {
                    body = tb_.clone();
                    let mo = toc_ord(&tb_)?;
                    let marker = match &mo {
                        Some((d, _)) => format!("{}.", d),
                        None => "\u{2022}".to_string(),
                    };
                    lst = Some(dict(vec![("level", V::Int(lv - 1)), ("ordered", V::Bool(mo.is_some())), ("marker", s(&marker)), ("explicit", V::Bool(true))]));
                    prefix = marker;
                    if let Some((_, end)) = &mo {
                        body = tb_[*end..].to_string();
                    }
                    npr = None;
                }
            }
        }
        let bstrip = strip(&body).to_string();
        if !bstrip.is_empty() || (!strip(&prefix).is_empty() && lst.is_none()) {
            let full = if !strip(&prefix).is_empty() && !bstrip.is_empty() { format!("{} {}", prefix, lstrip(&body)) } else { body.clone() };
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
                ("pinfo", dict(vec![("left", V::Int(left)), ("align", s(&align)), ("style_name", s(&sname)), ("nchars", V::Int(char_len(&bstrip) as i64))])),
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
        for r in elems(el) {
            let n = ln(r);
            if n == "r" {
                self.run(r, ctx, psid, buf, sizes, objs, state)?;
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
                let om = crate::omml::Om { mathparen: self.fl.mathparen, mathfn: self.fl.mathfn };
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
    fn run(&mut self, r: N<'a>, ctx: &mut Ctx, psid: &Option<String>, buf: &mut Buf, sizes: &mut Vec<(SKey, usize)>, objs: &mut Vec<(usize, V)>, state: &mut PState) -> R<()> {
        let rp = child(Some(r), "rPr");
        let rsid = if rp.is_some() { attr(child(rp, "rStyle"), "val").map(|x| x.to_string()) } else { None };
        let mut st = self.styles.run_style(psid, &rsid)?;
        rpr(rp, &mut st)?;
        if st.hidden {
            return Ok(());
        }
        let key = SKey { size: st.size, bold: st.bold, italic: st.italic, font: st.font.clone(), color: st.color.clone() };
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
        for c in elems(Some(r)) {
            let n = ln(c);
            match n {
                "t" => {
                    let mut t = text(c);
                    if up {
                        t = t.to_uppercase();
                    }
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
                }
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
                        if let Some(f) = state.fstack.pop() {
                            let m = rx::hyperlink(&f.instr);
                            if let (Some(u), Some(st0)) = (m, f.start) {
                                let lt = strip(&buf.s[st0..]).to_string();
                                if !lt.is_empty() {
                                    state.flinks.push((lt, u));
                                }
                            }
                        }
                        state.instr_mode = state.fstack.last().map_or(false, |f| f.start.is_none());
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
                    for x in elems(use_) {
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
        let trs = unwrap_v(Some(tbl), "tr");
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
            bail!("shapegrid");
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
            for tb in txbx {
                let mut kids: Vec<V> = Vec::new();
                self.container(Some(tb), ctx, &mut kids, false)?;
                if !kids.is_empty() {
                    let b = dict(vec![("t", s("box")), ("kids", list(kids)), ("shape", s("textbox"))]);
                    if above {
                        b.set("above", V::Bool(true));
                    }
                    out.push(b);
                }
            }
            return Ok(out);
        }
        let gd = desc(Some(d), "graphicData");
        let uri = if gd.is_some() { attr_or(gd, "uri", "") } else { "" };
        if uri.ends_with("/chart") {
            bail!("chart");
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
        for t in tb.iter().copied() {
            let mut kids: Vec<V> = Vec::new();
            self.container(Some(t), ctx, &mut kids, false)?;
            if !kids.is_empty() {
                out.push(dict(vec![("t", s("box")), ("kids", list(kids)), ("shape", s("vml-textbox"))]));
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
    let mut tm = std::time::Instant::now();
    TIMES.with(|x| x.borrow_mut().clear());
    let z = Zip::open(data)?;
    tick(&mut tm, "zip_open");
    read_docx_z(z, fl, tm)
}
pub fn read_docx_z(z: Zip, fl: Flags, mut tm: std::time::Instant) -> R<DocxResult> {
    let mut tm0 = std::time::Instant::now();
    let names: HashSet<&str> = z.entries.iter().map(|e| e.name.as_str()).collect();
    let mut main = "word/document.xml".to_string();
    if names.contains("[Content_Types].xml") {
        let b = z.read_cow("[Content_Types].xml")?;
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
    let has_lrpb = main_bytes.windows(21).any(|w| w == b"lastRenderedPageBreak");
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
    fn dec<'x>(b: &'x Option<std::borrow::Cow<'x, [u8]>>) -> R<Option<&'x str>> {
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
    fn pd<'x>(t: Option<&'x str>) -> R<Option<roxmltree::Document<'x>>> {
        match t {
            None => Ok(None),
            Some(x) => Ok(Some(parse(x)?)),
        }
    }
    fn root<'x>(d: &'x Option<roxmltree::Document<'x>>) -> Option<N<'x>> {
        d.as_ref().map(|x| x.root_element())
    }
    tick(&mut tm, "inflate_decode");
    let d_main = parse(t_main)?;
    let d_styles = pd(t_styles)?;
    let d_num = pd(t_num)?;
    let d_fn = pd(t_fn)?;
    let d_en = pd(t_en)?;
    let d_cm = pd(t_cm)?;
    let d_core = pd(t_core)?;
    let main_root = d_main.root_element();
    tick(&mut tm, "xml_parse_all");
    let body = desc(Some(main_root), "body");
    let mut hf_names: Vec<String> = Vec::new();
    if let Some(bd) = body {
        for sp in iter_named(bd, "sectPr") {
            for rf in elems(Some(sp)) {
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
    let mut hf_docs: Vec<roxmltree::Document<'_>> = Vec::new();
    for t in &hf_texts {
        hf_docs.push(parse(t)?);
    }
    let mut hf: HashMap<String, N<'_>> = HashMap::new();
    for (n, d) in hf_names.iter().zip(hf_docs.iter()) {
        hf.insert(n.clone(), d.root_element());
    }
    let parts = Parts { styles: root(&d_styles), numbering: root(&d_num), footnotes: root(&d_fn), endnotes: root(&d_en), comments: root(&d_cm), main_root, hf };
    let mut rd = Rd::new(&z, fl, &parts, rels, has_lrpb)?;
    tick(&mut tm, "hf_init");
    let (blocks, ctx) = rd.read(&parts)?;
    tick(&mut tm, "read");
    let mut title = V::None;
    let mut author = V::None;
    let mut created = V::None;
    let mut modified = V::None;
    if let Some(r) = root(&d_core) {
        for c in elems(Some(r)) {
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
        (Some(n), Some(r)) if n == "word/styles.xml" => crate::docmeta::lang_from_styles(r).ok(),
        _ => None,
    };
    tick(&mut tm, "meta");
    let ret = DocxResult { blocks, meta, n_pages: ctx.page, page_wh: rd.page_wh, comments: rd.comments.clone(), styles_lang };
    crate::e2e::pipeline::tick(&mut tm0, 31);
    Ok(ret)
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

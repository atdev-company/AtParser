// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
// “본 제품은 한글과컴퓨터의 ᄒᆞᆫ글 문서 파일(.hwp) 공개 문서를 참고하여 개발하였습니다.”
use super::blocks::*;
use super::cellgap;
use super::look;
use crate::tir::sym::sym;
use super::common::*;
use super::eqn::hwp_eqn_to_latex;
use crate::bail;
use crate::structure::re::Mode;
use crate::tir::ir::*;
use crate::util::R;
use crate::xmlt::{self, ln, plain_attr, N};
use crate::zipr::Zip;
use std::collections::HashMap;
use std::rc::Rc;

type OS = Option<String>;

fn attr<'a>(n: N<'a>, name: &str) -> Option<&'a str> {
    plain_attr(n, name)
}
fn kid<'a>(n: N<'a>, name: &str) -> Option<N<'a>> {
    xmlt::child(Some(n), name)
}
fn kids<'a>(n: N<'a>, name: &str) -> Vec<N<'a>> {
    xmlt::children(Some(n), name)
}
fn all_kids<'a>(n: N<'a>) -> Vec<N<'a>> {
    n.children().filter(|c| c.is_element()).collect()
}
fn fdesc<'a>(n: N<'a>, name: &str) -> Option<N<'a>> {
    xmlt::desc(Some(n), name)
}
fn tail<'a>(n: N<'a>) -> Option<&'a str> {
    match n.next_sibling() {
        Some(x) if x.is_text() => x.text(),
        _ => None,
    }
}
fn itertext(n: N) -> String {
    let mut s = String::new();
    for d in n.descendants() {
        if d.is_text() {
            s.push_str(d.text().unwrap_or(""));
        }
    }
    s
}
fn os(x: Option<&str>) -> OS {
    x.map(|y| y.to_string())
}

#[derive(Clone, Default)]
struct CharD {
    size: f64,
    color: String,
    bold: bool,
    italic: bool,
    font: Option<String>,
    underline: bool,
    sup: bool,
    ratio: i64,
    spc: i64,
    ground: bool,
}
#[derive(Clone)]
struct ParaD {
    head: String,
    head_id: OS,
    head_level: i64,
    align: String,
    left: i64,
    right: i64,
    indent: i64,
    pbb: bool,
    ground: bool,
}
struct NumD {
    levels: Vec<(i64, (String, String, i64))>,
}
impl NumD {
    fn get(&self, lv: i64) -> Option<&(String, String, i64)> {
        self.levels.iter().find(|e| e.0 == lv).map(|e| &e.1)
    }
}
#[derive(Default)]
struct Header {
    fonts: HashMap<(String, OS), String>,
    chars: HashMap<OS, CharD>,
    paras: HashMap<OS, ParaD>,
    styles: HashMap<OS, (String, String)>,
    numbering: HashMap<OS, NumD>,
    bullet: HashMap<OS, String>,
    border: HashMap<OS, [bool; 4]>,
    fill: HashMap<OS, bool>,
    tint: HashMap<OS, Option<String>>,
}

fn parse_header(root: N) -> R<Header> {
    let mut h = Header::default();
    for ff in root.descendants().filter(|c| c.is_element()) {
        let n = ln(ff);
        match n {
            "fontface" => {
                let lang = attr(ff, "lang").unwrap_or("").to_string();
                for f in kids(ff, "font") {
                    h.fonts.insert((lang.clone(), os(attr(f, "id"))), attr(f, "face").unwrap_or("").to_string());
                }
            }
            "charPr" => {
                let fc = first_kids(ff);
                let size = int_attr_or1000(attr(ff, "height"))? as f64 / 100.0;
                let color = attr(ff, "textColor").unwrap_or("#000000").to_string();
                let fr = fc.iter().find(|e| e.0 == "fontRef").map(|e| e.1);
                let font = match fr {
                    Some(f) => h.fonts.get(&("HANGUL".to_string(), os(attr(f, "hangul")))).cloned(),
                    None => Some(String::new()),
                };
                let ul = fc.iter().find(|e| e.0 == "underline").map(|e| e.1);
                let underline = match ul {
                    Some(u) => attr(u, "type").unwrap_or("NONE") != "NONE",
                    None => false,
                };
                let has = |nm: &str| fc.iter().any(|e| e.0 == nm);
                let pct = |nm: &str| -> R<i64> {
                    match fc.iter().find(|e| e.0 == nm) {
                        Some(e) => int_attr_or0(attr(e.1, "hangul"), "0"),
                        None => Ok(0),
                    }
                };
                let (ratio, spc) = (pct("ratio")?, pct("spacing")?);
                let shade = attr(ff, "shadeColor").filter(|v| !v.is_empty()).unwrap_or("none");
                if !shade.is_ascii() {
                    bail!("shadeColor non-ascii");
                }
                let shade = shade.to_ascii_uppercase();
                let ground = !(shade == "NONE" || shade == "#FFFFFF") || h.fill.get(&os(attr(ff, "borderFillIDRef"))).copied().unwrap_or(false);
                h.chars.insert(os(attr(ff, "id")), CharD { size, color, bold: has("bold"), italic: has("italic"), font, underline, sup: has("supscript"), ratio, spc, ground });
            }
            "paraPr" => {
                let fc = first_kids(ff);
                let hd = fc.iter().find(|e| e.0 == "heading").map(|e| e.1);
                let al = fc.iter().find(|e| e.0 == "align").map(|e| e.1);
                let (mut left, mut right, mut indent) = (0i64, 0i64, 0i64);
                if let Some(mg) = fdesc(ff, "margin") {
                    for m in all_kids(mg) {
                        if ln(m) == "left" {
                            left = int_float_attr(attr(m, "value"), "0")?;
                        } else if ln(m) == "intent" {
                            indent = int_float_attr(attr(m, "value"), "0")?;
                        } else if ln(m) == "right" {
                            right = int_float_attr(attr(m, "value"), "0")?;
                        }
                    }
                }
                let bs = fc.iter().find(|e| e.0 == "breakSetting").map(|e| e.1);
                let (head, head_id, head_level) = match hd {
                    Some(x) => (attr(x, "type").unwrap_or("NONE").to_string(), os(attr(x, "idRef")), int_attr_or0(attr(x, "level"), "0")?),
                    None => ("NONE".to_string(), None, 0),
                };
                h.paras.insert(
                    os(attr(ff, "id")),
                    ParaD {
                        head,
                        head_id,
                        head_level,
                        align: match al {
                            Some(a) => attr(a, "horizontal").unwrap_or("").to_string(),
                            None => String::new(),
                        },
                        left,
                        right,
                        indent,
                        ground: match fc.iter().find(|e| e.0 == "border") {
                            Some(e) => h.fill.get(&os(attr(e.1, "borderFillIDRef"))).copied().unwrap_or(false),
                            None => false,
                        },
                        pbb: match bs {
                            Some(b) => attr(b, "pageBreakBefore") == Some("1"),
                            None => false,
                        },
                    },
                );
            }
            "style" => {
                h.styles.insert(os(attr(ff, "id")), (attr(ff, "name").unwrap_or("").to_string(), attr(ff, "engName").unwrap_or("").to_string()));
            }
            "numbering" => {
                let mut lv: Vec<(i64, (String, String, i64))> = vec![];
                for ph in kids(ff, "paraHead") {
                    let level = req_int(attr(ph, "level").unwrap_or("1"))?;
                    let ent = (attr(ph, "numFormat").unwrap_or("DIGIT").to_string(), xmlt::text(ph), int_attr_or_dflt(attr(ph, "start"), 1)?);
                    match lv.iter_mut().find(|e| e.0 == level) {
                        Some(e) => e.1 = ent,
                        None => lv.push((level, ent)),
                    }
                }
                let _ = int_attr_or0(attr(ff, "start"), "0")?;
                h.numbering.insert(os(attr(ff, "id")), NumD { levels: lv });
            }
            "bullet" => {
                h.bullet.insert(os(attr(ff, "id")), attr(ff, "char").unwrap_or("•").to_string());
            }
            "borderFill" => {
                let fc = first_kids(ff);
                let mut vis = [false; 4];
                for (i, side) in ["leftBorder", "rightBorder", "topBorder", "bottomBorder"].iter().enumerate() {
                    let e = fc.iter().find(|x| x.0 == *side).map(|x| x.1);
                    vis[i] = match e {
                        Some(e) => {
                            let w = attr(e, "width").unwrap_or("").split(' ').next().unwrap_or("");
                            attr(e, "type").unwrap_or("NONE") != "NONE" && w != "0" && w != "0.0"
                        }
                        None => false,
                    };
                }
                h.border.insert(os(attr(ff, "id")), vis);
                let mut filled = false;
                let mut tint: Option<String> = None;
                for x in ff.descendants().filter(|c| c.is_element()) {
                    let nx = ln(x);
                    if nx == "winBrush" {
                        let fcol = attr(x, "faceColor").filter(|v| !v.is_empty()).unwrap_or("none");
                        if !fcol.is_ascii() {
                            bail!("faceColor non-ascii");
                        }
                        let fcol = fcol.to_ascii_uppercase();
                        filled = !(fcol == "NONE" || fcol == "#FFFFFF" || fcol.is_empty());
                        tint = if filled { Some(fcol) } else { None };
                    } else if nx == "imgBrush" || nx == "gradation" {
                        filled = true;
                        tint = Some("*".to_string());
                    }
                }
                h.fill.insert(os(attr(ff, "id")), filled);
                h.tint.insert(os(attr(ff, "id")), tint);
            }
            _ => {}
        }
    }
    Ok(h)
}
fn pad_of(el: Option<N>) -> (i64, i64) {
    let el = match el {
        Some(e) => e,
        None => return (0, 0),
    };
    let get = |n: &str| -> Option<i64> {
        let t = attr(el, n).filter(|v| !v.is_empty()).unwrap_or("0");
        crate::util::py_int(t).ok().flatten()
    };
    match (get("left"), get("right")) {
        (Some(a), Some(b)) => (a, b),
        _ => (0, 0),
    }
}
fn shape_ground(el: N, around: bool) -> R<bool> {
    if let Some(fb) = kid(el, "fillBrush") {
        for x in all_kids(fb) {
            if ln(x) != "winBrush" {
                return Ok(true);
            }
            let col = attr(x, "faceColor").filter(|v| !v.is_empty()).unwrap_or("none");
            if !col.is_ascii() {
                bail!("faceColor non-ascii");
            }
            let col = col.to_ascii_uppercase();
            if col != "NONE" {
                return Ok(col != "#FFFFFF");
            }
        }
    }
    Ok(around)
}
fn int_attr_or1000(v: Option<&str>) -> R<i64> {
    let t = v.unwrap_or("1000");
    if t.is_empty() {
        return Ok(1000);
    }
    req_int(t)
}
fn first_kids<'a>(n: N<'a>) -> Vec<(String, N<'a>)> {
    let mut out: Vec<(String, N<'a>)> = vec![];
    for c in all_kids(n) {
        let nm = ln(c);
        if !out.iter().any(|e| e.0 == nm) {
            out.push((nm.to_string(), c));
        }
    }
    out
}

fn splitext_stem(p: &str) -> String {
    let base = p.rsplit('/').next().unwrap_or(p);
    if let Some(d) = base.rfind('.') {
        if base[..d].chars().any(|c| c != '.') {
            return base[..d].to_string();
        }
    }
    base.to_string()
}
fn basename(p: &str) -> &str {
    p.rsplit('/').next().unwrap_or(p)
}

pub struct Out {
    pub blocks: Vec<NId>,
    pub meta: [Option<String>; 4],
    pub n_pages: i64,
    pub page_wh: Option<(f64, f64)>,
    pub comments: Vec<NId>,
    pub warnings: Vec<String>,
}

enum Tbl {
    None,
    Flow(Vec<NId>),
    Table(NId),
}
enum Obj {
    Blk(NId),
    Flow(Vec<NId>),
}
struct Pending<'x> {
    obj: Option<Obj>,
    pos: usize,
    el: Option<N<'x>>,
    len4: bool,
}
#[derive(Default)]
struct PS {
    buf: String,
    n: usize,
    sizes: Vec<(OS, i64)>,
    rsegs: Vec<(String, Option<f64>, Option<bool>)>,
    rcid: Vec<OS>,
    links: Vec<(String, String)>,
    out: Vec<NId>,
    ground: bool,
}
impl PS {
    fn push_raw(&mut self, x: &str) {
        self.buf.push_str(x);
        self.n += nchars(x);
    }
}

pub struct Hx<'a> {
    pub ir: &'a mut Ir,
    ctx: Ctx,
    h: Header,
    hf: Hf,
    bin: HashMap<OS, String>,
    names: std::collections::HashSet<String>,
    zip: Zip,
    outline_num: OS,
    comments: Vec<NId>,
}

impl<'a> Hx<'a> {
    fn char_style(&mut self, cid: Option<&OS>) -> NId {
        let kk = k();
        let c = cid.and_then(|c| self.h.chars.get(c)).cloned();
        let (size, bold, italic, font, color) = match &c {
            Some(c) => (c.size, c.bold, c.italic, c.font.clone().unwrap_or_default(), c.color.clone()),
            None => (10.0, false, false, String::new(), "#000000".to_string()),
        };
        self.ir.new_node(vec![(kk.size, Val::Float(size)), (kk.bold, Val::Bool(bold)), (kk.italic, Val::Bool(italic)), (kk.font, vstr(&font)), (kk.color, vstr(&color))])
    }

    fn auto_number(&mut self, num_id: &OS, level: i64) -> R<String> {
        let nb = match self.h.numbering.get(num_id) {
            Some(n) => n,
            None => return Ok(String::new()),
        };
        let key = format!("{:?}", num_id);
        let level = level.clamp(1, 10);
        let lvl_start = nb.get(level).map(|e| e.2).unwrap_or(1);
        let text = match nb.get(level) {
            Some(e) => e.1.clone(),
            None => format!("^{}.", level),
        };
        let nbl: Vec<(i64, (String, String, i64))> = nb.levels.clone();
        let get = move |lv: i64| nbl.iter().find(|e| e.0 == lv).map(|e| e.1.clone());
        let cnt = {
            let c = self.ctx.counter(&key);
            if c[level as usize] == 0 {
                c[level as usize] = lvl_start - 1;
            }
            c[level as usize] += 1;
            for kx in (level as usize + 1)..11 {
                c[kx] = 0;
            }
            *c
        };
        let cs: Vec<char> = text.chars().collect();
        let mut out = String::new();
        let mut i = 0;
        while i < cs.len() {
            if cs[i] == '^' {
                let mut j = i + 1;
                while j < cs.len() && (cs[j].is_ascii_digit() || (!cs[j].is_ascii() && crate::unitab::is_nd(cs[j]))) {
                    j += 1;
                }
                if j > i + 1 {
                    let ds: String = cs[i + 1..j].iter().collect();
                    if !ds.is_ascii() {
                        bail!("non-ascii digit in numbering");
                    }
                    let kn: usize = ds.parse().map_err(|_| crate::util::Bail("int".into()))?;
                    if kn > 10 {
                        bail!("numbering level > 10");
                    }
                    let (f, st) = match get(kn as i64) {
                        Some(e) => (e.0, e.2),
                        None => ("DIGIT".to_string(), 1),
                    };
                    let st_cmp = match get(kn as i64) {
                        Some(e) => e.2,
                        None => 1,
                    };
                    let _ = st;
                    out.push_str(&numfmt(cnt[kn].max(st_cmp), &f)?);
                    i = j;
                    continue;
                }
            }
            out.push(cs[i]);
            i += 1;
        }
        Ok(out)
    }

    fn para_info(&self, p: N) -> R<(Option<ParaD>, String, Option<i64>, Option<(i64, bool, OS, &'static str)>)> {
        let key = os(attr(p, "paraPrIDRef"));
        let pp = self.h.paras.get(&key).cloned();
        let skey = os(attr(p, "styleIDRef"));
        let (nm, eng) = self.h.styles.get(&skey).cloned().unwrap_or((String::new(), String::new()));
        let reh = rx("^(?:heading|제목)\\s*(\\d+)$", 2);
        let mh = match rmatch(&reh, &nm, Mode::Match)? {
            Some(m) => Some(m),
            None => rmatch(&reh, &eng, Mode::Match)?,
        };
        let head = pp.as_ref().map(|x| x.head.clone()).unwrap_or_else(|| "NONE".to_string());
        let mut outline = None;
        let mut lst = None;
        if head == "OUTLINE" {
            outline = Some(pp.as_ref().map(|x| x.head_level).unwrap_or(0) + 1);
        } else if let Some(m) = mh {
            outline = Some(int_ascii(&m.group(1).unwrap())?);
        } else if head == "NUMBER" || head == "BULLET" {
            let x = pp.as_ref().unwrap();
            lst = Some((x.head_level, head == "NUMBER", x.head_id.clone(), if head == "NUMBER" { "NUMBER" } else { "BULLET" }));
        }
        Ok((pp, nm, outline, lst))
    }

    fn add_text(&mut self, ps: &mut PS, sx: &str, cid: &OS) -> R<()> {
        let ground = ps.ground;
        if sx.is_empty() {
            return Ok(());
        }
        if self.ctx.deleting != 0 {
            return Ok(());
        }
        let c = self.h.chars.get(cid);
        let col = c.map(|c| c.color.clone()).unwrap_or_else(|| "#000000".to_string());
        if !col.is_empty() {
            if !col.is_ascii() {
                bail!("color non-ascii");
            }
            let u = col.to_ascii_uppercase();
            if (u == "#FFFFFF" || u == "#FEFEFE") && !*self.ctx.fill_stack.last().unwrap() && !c.map_or(false, |c| c.ground) && !ground && !pystrip(sx).is_empty() {
                return Ok(());
            }
        }
        let mut sx = sx.to_string();
        if c.map(|c| c.sup).unwrap_or(false) && risch(&rx("\\s*\\d{1,3}\\)?\\s*", 0), &sx, Mode::Full)? && self.hf.pseudofn {
            sx = super::hwp5::sup_wrap(&sx);
        }
        ps.push_raw(&sx);
        let c = self.h.chars.get(cid);
        ps.rsegs.push((sx.clone(), c.map(|c| c.size), c.map(|c| c.bold)));
        ps.rcid.push(cid.clone());
        let add = nchars(pystrip(&sx)) as i64;
        match ps.sizes.iter_mut().find(|e| &e.0 == cid) {
            Some(e) => e.1 += add,
            None => ps.sizes.push((cid.clone(), add)),
        }
        Ok(())
    }

    fn text_el(&mut self, t: N, cid: &OS, ps: &mut PS) -> R<()> {
        let tx = xmlt::text(t);
        if !tx.is_empty() {
            self.add_text(ps, &tx, cid)?;
        }
        for c in all_kids(t) {
            match ln(c) {
                "tab" => self.add_text(ps, "\t", cid)?,
                "lineBreak" => self.add_text(ps, "\n", cid)?,
                "nbSpace" | "fwSpace" => self.add_text(ps, " ", cid)?,
                "hyphen" => self.add_text(ps, "-", cid)?,
                "deleteBegin" => self.ctx.deleting += 1,
                "deleteEnd" => self.ctx.deleting = (self.ctx.deleting - 1).max(0),
                _ => {}
            }
            if let Some(tl) = tail(c) {
                if !tl.is_empty() {
                    self.add_text(ps, tl, cid)?;
                }
            }
        }
        Ok(())
    }

    fn new_p(&mut self, text: &str, role: &str) -> NId {
        let kk = k();
        let st = self.ir.new_node(vec![]);
        self.ir.new_node(vec![(kk.t, s("p")), (kk.text, vstr(text)), (kk.role, s(role)), (kk.style, Val::Node(st))])
    }

    fn ctrl(&mut self, ctrl: N, ps: &mut PS) -> R<()> {
        let kk = k();
        for c in all_kids(ctrl) {
            let n = ln(c);
            match n {
                "header" | "footer" => {
                    let sub = kid(c, "subList");
                    let txt = self.sublist_text(sub)?;
                    if !pystrip(&txt).is_empty() && !self.ctx.chrome_seen.iter().any(|e| e.0 == n && e.1 == txt) {
                        self.ctx.chrome_seen.push((n.to_string(), txt.clone()));
                        let st = self.ir.new_node(vec![]);
                        let b = self.ir.new_node(vec![(kk.t, s("p")), (kk.text, vstr(&txt)), (kk.role, s(n)), (kk.style, Val::Node(st)), (kk.page, Val::Int(self.ctx.page))]);
                        ps.out.push(b);
                    }
                }
                "footNote" | "endNote" => {
                    let (no, mark) = if n == "footNote" {
                        self.ctx.fn_no += 1;
                        (self.ctx.fn_no, format!("[^{}]", self.ctx.fn_no))
                    } else {
                        self.ctx.en_no += 1;
                        (self.ctx.en_no, format!("[^e{}]", self.ctx.en_no))
                    };
                    ps.push_raw(&mark);
                    let sub = kid(c, "subList");
                    let txt = self.sublist_text(sub)?;
                    let txt = pystrip(&txt).to_string();
                    let st = self.ir.new_node(vec![]);
                    let nb = self.ir.new_node(vec![
                        (kk.t, s("p")),
                        (kk.text, vstr(&format!("{}: {}", mark, txt))),
                        (kk.role, s(if n == "footNote" { "footnote" } else { "endnote" })),
                        (kk.style, Val::Node(st)),
                        (kk.note_no, Val::Int(no)),
                    ]);
                    if n == "footNote" {
                        self.ctx.notes.push(nb);
                    } else {
                        self.ctx.endnotes.push(nb);
                    }
                }
                "fieldBegin" => {
                    let ftype = attr(c, "type").unwrap_or("").to_string();
                    let id = os(attr(c, "id"));
                    if ftype == "HYPERLINK" {
                        let mut url = String::new();
                        for sp in c.descendants().filter(|x| x.is_element()) {
                            if ln(sp) == "stringParam" && attr(sp, "name") == Some("Path") {
                                url = pystrip(&xmlt::text(sp)).to_string();
                            } else if ln(sp) == "stringParam" && attr(sp, "name") == Some("Command") && url.is_empty() {
                                let t = xmlt::text(sp);
                                let first = t.split(';').next().unwrap_or("");
                                url = pystrip(&first.replace("\\:", ":")).to_string();
                            }
                        }
                        self.ctx.fields.push((id, ftype, url, ps.n));
                    } else if ftype == "MEMO" {
                        let sub = kid(c, "subList");
                        let txt = self.sublist_text(sub)?;
                        let txt = pystrip(&txt).to_string();
                        let mut author = String::new();
                        for sp in c.descendants().filter(|x| x.is_element()) {
                            if ln(sp) == "stringParam" && attr(sp, "name") == Some("Author") {
                                author = xmlt::text(sp);
                            }
                        }
                        if !txt.is_empty() {
                            let cm = self.ir.new_node(vec![(kk.author, vstr(&author)), (kk.text, vstr(&txt)), (kk.page, Val::Int(self.ctx.page))]);
                            self.comments.push(cm);
                            let b = self.new_p(&txt, "comment");
                            self.ir.set(b, kk.author, vstr(&author));
                            ps.out.push(b);
                        }
                        self.ctx.fields.push((id, ftype, String::new(), ps.n));
                    } else {
                        self.ctx.fields.push((id, ftype, String::new(), ps.n));
                    }
                }
                "fieldEnd" => {
                    let bid = os(attr(c, "beginIDRef"));
                    for i in (0..self.ctx.fields.len()).rev() {
                        if self.ctx.fields[i].0 == bid {
                            let (_, ftype, url, start) = self.ctx.fields.remove(i);
                            if ftype == "HYPERLINK" && !url.is_empty() {
                                let lt: String = ps.buf.chars().skip(start).collect();
                                let lt = pystrip(&lt).to_string();
                                if !lt.is_empty() {
                                    ps.links.push((lt, url));
                                }
                            }
                            break;
                        }
                    }
                }
                "hiddenComment" => {
                    let sub = kid(c, "subList");
                    let txt = self.sublist_text(sub)?;
                    let txt = pystrip(&txt).to_string();
                    if !txt.is_empty() {
                        let cm = self.ir.new_node(vec![(kk.author, s("")), (kk.text, vstr(&txt)), (kk.page, Val::Int(self.ctx.page)), (kk.hidden, Val::Bool(true))]);
                        self.comments.push(cm);
                        let b = self.new_p(&txt, "comment");
                        ps.out.push(b);
                    }
                }
                _ => {}
            }
        }
        Ok(())
    }

    fn sublist_text(&mut self, sub: Option<N>) -> R<String> {
        let sub = match sub {
            Some(s) => s,
            None => return Ok(String::new()),
        };
        let mut parts: Vec<String> = vec![];
        let save = std::mem::take(&mut self.ctx.notes);
        for p in kids(sub, "p") {
            let bs = self.para(p, true)?;
            for b in bs {
                parts.push(block_text(self.ir, b)?);
            }
        }
        let mut merged = save;
        merged.extend(std::mem::take(&mut self.ctx.notes));
        self.ctx.notes = merged;
        Ok(parts.into_iter().filter(|x| !x.is_empty()).collect::<Vec<_>>().join("\n"))
    }
    fn sublist_blocks(&mut self, sub: Option<N>) -> R<Vec<NId>> {
        let sub = match sub {
            Some(s) => s,
            None => return Ok(vec![]),
        };
        let mut out = vec![];
        for p in kids(sub, "p") {
            out.extend(self.para(p, true)?);
        }
        if !self.ctx.notes.is_empty() {
            out.extend(std::mem::take(&mut self.ctx.notes));
        }
        Ok(out)
    }

    fn caption(&mut self, obj: N, fig: bool) -> R<Option<NId>> {
        let kk = k();
        let cap = match kid(obj, "caption") {
            Some(c) => c,
            None => return Ok(None),
        };
        let t = self.sublist_text(kid(cap, "subList"))?;
        let t = pystrip(&t).to_string();
        if !t.is_empty() && fig && self.hf.hwpxautocap {
            let re = rx("^[\\s<〈\\[(]*(그림|사진|도표|차트|표|Figure|Fig\\.?|Image|Photo|Picture|Chart|Table)[\\s\\d.\\-:)>〉\\]]*$", 2);
            if risch(&re, &t, Mode::Match)? && (fdesc(cap, "autoNum").is_some() || self.hf.hwpxautocaplit) {
                return Ok(None);
            }
        }
        if t.is_empty() {
            return Ok(None);
        }
        let side = attr(cap, "side").unwrap_or("BOTTOM");
        Ok(Some(self.ir.new_node(vec![(kk.text, vstr(&t)), (kk.side, vstr(side))])))
    }

    fn table(&mut self, tbl: N) -> R<Tbl> {
        let kk = k();
        let mut rows: Vec<(i64, Vec<NId>)> = vec![];
        let mut nrows_seen = 0usize;
        let tpad = pad_of(kid(tbl, "inMargin"));
        for tr in kids(tbl, "tr") {
            for tc in kids(tr, "tc") {
                let ad = kid(tc, "cellAddr");
                let sp = kid(tc, "cellSpan");
                let r = match ad {
                    Some(a) => req_int(attr(a, "rowAddr").unwrap_or("0"))?,
                    None => rows.len() as i64,
                };
                let c = match ad {
                    Some(a) => req_int(attr(a, "colAddr").unwrap_or("0"))?,
                    None => 0,
                };
                let rs = match sp {
                    Some(a) => req_int(attr(a, "rowSpan").unwrap_or("1"))?,
                    None => 1,
                };
                let cs = match sp {
                    Some(a) => req_int(attr(a, "colSpan").unwrap_or("1"))?,
                    None => 1,
                };
                let bfk = os(attr(tc, "borderFillIDRef"));
                let top = *self.ctx.fill_stack.last().unwrap();
                let f = self.h.fill.get(&bfk).copied().unwrap_or(false) || top;
                self.ctx.fill_stack.push(f);
                let cw = match kid(tc, "cellSz") {
                    Some(sz) => match attr(sz, "width") {
                        Some(v) => match crate::util::py_int(v)? {
                            Some(x) => Val::Int(x),
                            None => Val::None,
                        },
                        None => Val::None,
                    },
                    None => Val::None,
                };
                self.ctx.tdepth += 1;
                let kids_r = self.sublist_blocks(kid(tc, "subList"));
                self.ctx.tdepth -= 1;
                let kids_v = kids_r?;
                let kl = self.ir.node_list(&kids_v);
                let bv = match self.h.border.get(&bfk) {
                    Some(b) => Val::Tuple(Rc::new(b.iter().map(|x| Val::Bool(*x)).collect())),
                    None => Val::None,
                };
                let tint = self.h.tint.get(&bfk).cloned().flatten().map_or(Val::None, |x| vstr(&x));
                let pad = if attr(tc, "hasMargin") == Some("1") { pad_of(kid(tc, "cellMargin")) } else { tpad };
                let cell = self.ir.new_node(vec![
                    (kk.r, Val::Int(r)),
                    (kk.c, Val::Int(c)),
                    (kk.rs, Val::Int(rs.max(1))),
                    (kk.cs, Val::Int(cs.max(1))),
                    (kk.header, Val::Bool(attr(tc, "header") == Some("1"))),
                    (kk.w, cw),
                    (kk.kids, Val::List(kl)),
                    (kk.bv, bv),
                    (sym("tint"), tint),
                    (sym("pad"), Val::Tuple(Rc::new(vec![Val::Int(pad.0), Val::Int(pad.1)]))),
                ]);
                self.ctx.fill_stack.pop();
                match rows.iter_mut().find(|e| e.0 == r) {
                    Some(e) => e.1.push(cell),
                    None => rows.push((r, vec![cell])),
                }
                nrows_seen = rows.len();
            }
        }
        let _ = nrows_seen;
        if rows.is_empty() {
            return Ok(Tbl::None);
        }
        rows.sort_by_key(|e| e.0);
        let mut grid: Vec<Vec<NId>> = vec![];
        for (_, mut cells) in rows.iter().cloned() {
            let mut keyed: Vec<(i64, NId)> = vec![];
            for &c in &cells {
                keyed.push((self.ir.req_int(c, kk.c)?, c));
            }
            keyed.sort_by_key(|e| e.0);
            cells = keyed.into_iter().map(|e| e.1).collect();
            grid.push(cells);
        }
        for (i, row) in grid.iter().enumerate() {
            for &c in row {
                self.ir.set(c, kk.r, Val::Int(i as i64));
            }
        }
        let mut ncols = {
            let cc = attr(tbl, "colCnt").unwrap_or("0");
            if cc.is_empty() {
                0
            } else {
                req_int(cc)?
            }
        };
        if ncols == 0 {
            let mut m = i64::MIN;
            for row in &grid {
                for &c in row {
                    m = m.max(self.ir.req_int(c, kk.c)? + self.ir.req_int(c, kk.cs)?);
                }
            }
            ncols = m;
        }
        let n0 = ncols;
        if self.hf.hwpslv26 {
            ncols = drop_slivers_w(self.ir, &grid, ncols, self.hf.hwxsliv0)?;
        }
        cellgap::share_edges(self.ir, &grid)?;
        {
            let chars = &self.h.chars;
            let shape = |v: &Val| -> (Option<i64>, Option<i64>) {
                let key: OS = match v {
                    Val::Str(x) => Some(x.to_string()),
                    _ => None,
                };
                chars.get(&key).map_or((None, None), |c| (Some(c.ratio), Some(c.spc)))
            };
            cellgap::mark(self.ir, &grid, &shape, 1.0)?;
        }
        if self.hf.hwlaytbl && self.ctx.tdepth == 0 && self.layout_table(tbl, &grid)? {
            let mut bl = vec![];
            for row in &grid {
                for &c in row {
                    let kl = self.ir.req_list(c, kk.kids)?;
                    bl.extend(self.ir.nodes_of(kl)?);
                }
            }
            return Ok(Tbl::Flow(bl));
        }
        let rows_l: Vec<Val> = grid.iter().map(|row| Val::List(self.ir.new_list(row.iter().map(|c| Val::Node(*c)).collect()))).collect();
        let rl = self.ir.new_list(rows_l);
        let t = self.ir.new_node(vec![(kk.t, s("table")), (kk.rows, Val::List(rl)), (kk.ncols, Val::Int(ncols)), (kk.kind, s("native"))]);
        if self.hf.hwpslv26 && self.hf.hwpslv26n && ncols != n0 {
            self.ir.set(t, kk.slv, Val::Bool(true));
        }
        if let Some(cap) = self.caption(tbl, false)? {
            self.ir.set(t, kk.caption, Val::Node(cap));
        }
        Ok(Tbl::Table(t))
    }

    fn layout_table(&mut self, tbl: N, grid: &[Vec<NId>]) -> R<bool> {
        let kk = k();
        let cells: Vec<NId> = grid.iter().flat_map(|r| r.iter().copied()).collect();
        let tb = self.h.border.get(&os(attr(tbl, "borderFillIDRef"))).copied();
        let tb = match tb {
            Some(t) if !t.iter().any(|x| *x) => t,
            _ => return Ok(false),
        };
        let _ = tb;
        for &c in &cells {
            match self.ir.get(c, kk.bv) {
                Some(Val::Tuple(t)) => {
                    if t.iter().any(|x| matches!(x, Val::Bool(true))) {
                        return Ok(false);
                    }
                }
                _ => return Ok(false),
            }
        }
        if kid(tbl, "caption").is_some() {
            return Ok(false);
        }
        let mut ne = 0;
        for &c in &cells {
            let kl = self.ir.req_list(c, kk.kids)?;
            let ks = self.ir.nodes_of(kl)?;
            if ks.is_empty() {
                continue;
            }
            for &x in &ks {
                if !matches!(self.ir.get(x, kk.t), Some(Val::Str(t)) if &**t == "p") {
                    return Ok(false);
                }
            }
            let mut txs = vec![];
            for &x in &ks {
                let t = block_text(self.ir, x)?;
                let t = pystrip(&t).to_string();
                if !t.is_empty() {
                    txs.push(t);
                }
            }
            if txs.is_empty() {
                continue;
            }
            if txs.iter().any(|x| nchars(x) < 20 || crate::util::split_ws_count(x) < 4) {
                return Ok(false);
            }
            ne += 1;
        }
        Ok(ne >= 2)
    }

    fn group_child_size(&self, obj: N, w: i64, h: i64) -> R<(i64, i64)> {
        let org = match kid(obj, "orgSz") {
            Some(o) => o,
            None => return Ok((w, h)),
        };
        let ow = int_attr_or0(attr(org, "width"), "0")?;
        let oh = int_attr_or0(attr(org, "height"), "0")?;
        let (mut sx, mut sy) = (1.0f64, 1.0f64);
        if let Some(ri) = kid(obj, "renderingInfo") {
            for m in all_kids(ri) {
                if ln(m) == "scaMatrix" {
                    match py_float(attr(m, "e1").unwrap_or("1"))? {
                        Some(f) => sx *= f,
                        None => continue,
                    }
                    match py_float(attr(m, "e5").unwrap_or("1"))? {
                        Some(f) => sy *= f,
                        None => continue,
                    }
                }
            }
        }
        Ok((pyround(ow as f64 * sx), pyround(oh as f64 * sy)))
    }

    fn pos_bbox(&mut self, obj: N) -> R<Option<NId>> {
        let kk = k();
        let sz0 = kid(obj, "sz");
        let sz = match sz0 {
            Some(s) => s,
            None => match kid(obj, "curSz") {
                Some(s) => s,
                None => return Ok(None),
            },
        };
        let pos = kid(obj, "pos");
        let mut w = int_attr_or0(attr(sz, "width"), "0")?;
        let mut h = int_attr_or0(attr(sz, "height"), "0")?;
        if (w <= 0 || h <= 0) && sz0.is_none() {
            let (a, b) = self.group_child_size(obj, w, h)?;
            w = a;
            h = b;
        }
        let mut items = vec![(kk.w_pt, Val::Float(w as f64 / 100.0)), (kk.h_pt, Val::Float(h as f64 / 100.0))];
        if let Some(p) = pos {
            items.push((kk.inline, Val::Bool(attr(p, "treatAsChar") == Some("1"))));
            items.push((kk.vrel, match attr(p, "vertRelTo") {
                Some(x) => vstr(x),
                None => Val::None,
            }));
            items.push((kk.hrel, match attr(p, "horzRelTo") {
                Some(x) => vstr(x),
                None => Val::None,
            }));
            items.push((kk.voff, Val::Float(int_attr_or0(attr(p, "vertOffset"), "0")? as f64 / 100.0)));
            items.push((kk.hoff, Val::Float(int_attr_or0(attr(p, "horzOffset"), "0")? as f64 / 100.0)));
        }
        Ok(Some(self.ir.new_node(items)))
    }

    fn picture(&mut self, pic: N) -> R<Option<NId>> {
        let kk = k();
        let img = fdesc(pic, "img");
        let rf = img.and_then(|i| attr(i, "binaryItemIDRef")).map(|x| x.to_string());
        let mut src: Option<String> = match &rf {
            Some(r) if !r.is_empty() => self.bin.get(&Some(r.clone())).cloned(),
            _ => None,
        };
        if let Some(sv) = &src {
            if !sv.is_empty() && !sv.starts_with("BinData/") && self.names.contains(&format!("BinData/{}", basename(sv))) {
                src = Some(format!("BinData/{}", basename(sv)));
            }
        }
        let sc = kid(pic, "shapeComment");
        let mut alt = match sc {
            Some(c) => pystrip(&xmlt::text(c)).to_string(),
            None => String::new(),
        };
        if !alt.is_empty() && boilerplate_alt(&alt)? {
            alt = String::new();
        }
        let info = self.pos_bbox(pic)?;
        let b = self.ir.new_node(vec![
            (kk.t, s("figure")),
            (kk.kind, s("image")),
            (kk.alt, vstr(&alt)),
            (kk.src, match &src {
                Some(x) => vstr(x),
                None => Val::None,
            }),
            (kk.geom, match info {
                Some(i) => Val::Node(i),
                None => Val::None,
            }),
        ]);
        if let Some(cap) = self.caption(pic, true)? {
            self.ir.set(b, kk.caption, Val::Node(cap));
        } else if alt.is_empty() {
            if let Some(i) = info {
                let w = match self.ir.get(i, kk.w_pt) {
                    Some(Val::Float(f)) => *f,
                    _ => 0.0,
                };
                let hh = match self.ir.get(i, kk.h_pt) {
                    Some(Val::Float(f)) => *f,
                    _ => 0.0,
                };
                if self.hf.hwtinypic && (w <= 0.0 || hh <= 0.0 || hh <= 40.0) {
                    return Ok(None);
                }
            }
        }
        Ok(Some(b))
    }

    fn ole(&mut self, el: N, en: &str) -> R<Option<NId>> {
        let kk = k();
        let info = self.pos_bbox(el)?;
        let b = self.ir.new_node(vec![
            (kk.t, s("figure")),
            (kk.kind, s(if en == "chart" { "chart" } else { "ole" })),
            (kk.alt, s("")),
            (kk.src, Val::None),
            (kk.geom, match info {
                Some(i) => Val::Node(i),
                None => Val::None,
            }),
        ]);
        let rf = attr(el, "chartIDRef").filter(|x| !x.is_empty()).or(attr(el, "binaryItemIDRef")).filter(|x| !x.is_empty());
        if let Some(r) = rf {
            let href = self.bin.get(&Some(r.to_string())).cloned().unwrap_or_else(|| r.to_string());
            let c2 = format!("Chart/{}", basename(&href));
            let cand: Vec<String> = [href.clone(), c2].into_iter().filter(|n| self.names.contains(n)).collect();
            if let Some(c0) = cand.first() {
                if c0.to_lowercase().ends_with(".xml") {
                    bail!("hwpx chart xml (chart_xml_to_table not ported)");
                }
            }
            self.ir.set(b, kk.src, match cand.first() {
                Some(x) => vstr(x),
                None => Val::None,
            });
        }
        if let Some(sc) = kid(el, "shapeComment") {
            let tx = xmlt::text(sc);
            if !tx.is_empty() && !self.ir.gtruthy(b, kk.alt) && !boilerplate_alt(pystrip(&tx))? {
                self.ir.set(b, kk.alt, vstr(pystrip(&tx)));
            }
        }
        if let Some(cap) = self.caption(el, true)? {
            self.ir.set(b, kk.caption, Val::Node(cap));
        }
        Ok(Some(b))
    }

    fn equation(&mut self, el: N) -> R<Option<NId>> {
        let kk = k();
        let script = match kid(el, "script") {
            Some(sc) => itertext(sc),
            None => String::new(),
        };
        if pystrip(&script).is_empty() {
            return Ok(None);
        }
        let latex = hwp_eqn_to_latex(&script)?;
        Ok(Some(self.ir.new_node(vec![(kk.t, s("eq")), (kk.latex, vstr(&latex)), (kk.script, vstr(&script)), (kk.display, Val::Bool(true))])))
    }

    fn bullet_glyph(&mut self, el: N) -> R<Option<&'static str>> {
        let kk = k();
        let info = match self.pos_bbox(el)? {
            Some(i) => i,
            None => return Ok(None),
        };
        let inline = self.ir.gtruthy(info, kk.inline);
        let w = match self.ir.get(info, kk.w_pt) {
            Some(Val::Float(f)) => *f,
            _ => 0.0,
        };
        let hh = match self.ir.get(info, kk.h_pt) {
            Some(Val::Float(f)) => *f,
            _ => 0.0,
        };
        if !inline || w > 24.0 || hh > 24.0 || w <= 0.0 {
            return Ok(None);
        }
        let kinds: Vec<&str> = el.descendants().filter(|x| x.is_element()).map(ln).collect();
        if kinds.contains(&"ellipse") {
            return Ok(Some("○"));
        }
        if kinds.contains(&"rect") || kinds.contains(&"polygon") {
            return Ok(Some("□"));
        }
        Ok(Some("•"))
    }

    fn shape(&mut self, el: N) -> R<Option<NId>> {
        let kk = k();
        let en = ln(el);
        let mut kids_out: Vec<NId> = vec![];
        if en == "container" {
            let mut ground = *self.ctx.fill_stack.last().unwrap();
            for c in all_kids(el) {
                if ground {
                    break;
                }
                ground = ln(c) == "pic" || shape_ground(c, false)?;
            }
            self.ctx.fill_stack.push(ground);
            for c in all_kids(el) {
                let cn = ln(c);
                if matches!(cn, "rect" | "ellipse" | "polygon" | "curve" | "arc" | "line" | "connectLine" | "container" | "pic") {
                    let b = if cn == "pic" { self.picture(c)? } else { self.shape(c)? };
                    if let Some(b) = b {
                        kids_out.push(b);
                    }
                }
            }
            self.ctx.fill_stack.pop();
        } else if let Some(dt) = kid(el, "drawText") {
            let ground = shape_ground(el, *self.ctx.fill_stack.last().unwrap())?;
            self.ctx.fill_stack.push(ground);
            kids_out = self.sublist_blocks(kid(dt, "subList"))?;
            self.ctx.fill_stack.pop();
        }
        if kids_out.is_empty() {
            return Ok(None);
        }
        let info = self.pos_bbox(el)?;
        let kl = self.ir.node_list(&kids_out);
        let inl = match info {
            Some(i) => self.ir.gtruthy(i, kk.inline) && matches!(self.ir.get(i, kk.h_pt), Some(Val::Float(h)) if *h <= 24.0),
            None => false,
        };
        Ok(Some(self.ir.new_node(vec![
            (kk.t, s("box")),
            (kk.kids, Val::List(kl)),
            (kk.geom, match info {
                Some(i) => Val::Node(i),
                None => Val::None,
            }),
            (kk.shape, vstr(en)),
            (sym("_inline"), Val::Bool(inl)),
        ])))
    }

    fn below(&mut self, o: &Pending, p: N, have_blk: bool) -> R<bool> {
        if !o.len4 || !have_blk {
            return Ok(false);
        }
        if !self.hf.floatbelow {
            return Ok(false);
        }
        let el = match o.el {
            Some(e) => e,
            None => return Ok(false),
        };
        let pos = match all_kids(el).into_iter().find(|c| ln(*c) == "pos") {
            Some(p) => p,
            None => return Ok(false),
        };
        if attr(pos, "treatAsChar") == Some("1") || attr(pos, "vertRelTo") != Some("PARA") {
            return Ok(false);
        }
        let vo = {
            let t = attr(pos, "vertOffset").unwrap_or("0");
            if t.is_empty() {
                0
            } else {
                match crate::util::py_int(t)? {
                    Some(v) => v,
                    None => return Ok(false),
                }
            }
        };
        let lsa = all_kids(p).into_iter().find(|c| ln(*c) == "linesegarray");
        let ls = match lsa {
            Some(l) => all_kids(l).into_iter().find(|c| ln(*c) == "lineseg"),
            None => None,
        };
        let lh = match ls {
            Some(l) => int_attr_or0(attr(l, "vertsize"), "0")?,
            None => 0,
        };
        Ok(0 < vo && vo < (1i64 << 31) && vo >= lh.max(1000))
    }

    fn para<'x>(&mut self, p: N<'x>, in_cell: bool) -> R<Vec<NId>> {
        let kk = k();
        let (pp, st_name, outline, lst) = self.para_info(p)?;
        let mut ps = PS::default();
        ps.ground = pp.as_ref().map_or(false, |x| x.ground);
        let mut pending: Vec<Pending<'x>> = vec![];
        for run in all_kids(p) {
            if ln(run) != "run" {
                continue;
            }
            let cid: OS = os(attr(run, "charPrIDRef"));
            for el in all_kids(run) {
                let en = ln(el);
                match en {
                    "t" => self.text_el(el, &cid, &mut ps)?,
                    "ctrl" => self.ctrl(el, &mut ps)?,
                    "tbl" => {
                        let t = self.table(el)?;
                        let pos = ps.n;
                        pending.push(Pending {
                            obj: match t {
                                Tbl::None => None,
                                Tbl::Flow(v) => Some(Obj::Flow(v)),
                                Tbl::Table(n) => Some(Obj::Blk(n)),
                            },
                            pos,
                            el: Some(el),
                            len4: true,
                        });
                    }
                    "pic" | "ole" | "chart" => {
                        let b = if en == "pic" { self.picture(el)? } else { self.ole(el, en)? };
                        if let Some(b) = b {
                            pending.push(Pending { obj: Some(Obj::Blk(b)), pos: ps.n, el: Some(el), len4: true });
                        }
                    }
                    "equation" => {
                        if let Some(b) = self.equation(el)? {
                            let inline = fdesc(el, "pos").map(|x| attr(x, "treatAsChar") == Some("1")).unwrap_or(false);
                            if inline {
                                let latex = match self.ir.get(b, kk.latex) {
                                    Some(Val::Str(x)) => x.to_string(),
                                    _ => String::new(),
                                };
                                let t = if !latex.is_empty() { format!(" ${}$ ", latex) } else { String::new() };
                                self.add_text(&mut ps, &t, &cid)?;
                            } else {
                                pending.push(Pending { obj: Some(Obj::Blk(b)), pos: ps.n, el: None, len4: false });
                            }
                        }
                    }
                    "rect" | "ellipse" | "polygon" | "curve" | "arc" | "line" | "connectLine" | "container" | "textart" | "compose" | "dutmal" => {
                        if en == "compose" {
                            let t = attr(el, "composeText").unwrap_or("").to_string();
                            self.add_text(&mut ps, &t, &cid)?;
                            continue;
                        }
                        if en == "dutmal" {
                            let mt = attr(el, "mainText").filter(|x| !x.is_empty()).map(|x| x.to_string()).unwrap_or_else(|| itertext(el));
                            self.add_text(&mut ps, &mt, &cid)?;
                            continue;
                        }
                        if en == "textart" {
                            let t = attr(el, "text").unwrap_or("").to_string();
                            self.add_text(&mut ps, &t, &cid)?;
                            continue;
                        }
                        let b = self.shape(el)?;
                        if let Some(b) = b {
                            pending.push(Pending { obj: Some(Obj::Blk(b)), pos: ps.n, el: Some(el), len4: true });
                        } else if pystrip(&ps.buf).is_empty() {
                            if let Some(g) = self.bullet_glyph(el)? {
                                self.add_text(&mut ps, &format!("{} ", g), &cid)?;
                            }
                        }
                    }
                    "btn" | "radioBtn" | "checkBtn" | "comboBox" | "edit" | "listBox" | "scrollBar" => {
                        let cap = attr(el, "caption").unwrap_or("");
                        if !cap.is_empty() && self.hf.hwpxnoform {
                        } else if !cap.is_empty() {
                            let c = cap.to_string();
                            self.add_text(&mut ps, &c, &cid)?;
                        }
                    }
                    "deleteBegin" => self.ctx.deleting += 1,
                    "deleteEnd" => self.ctx.deleting = (self.ctx.deleting - 1).max(0),
                    _ => {}
                }
            }
        }
        let mut text = std::mem::take(&mut ps.buf);
        {
            let objs: Vec<(Option<NId>, usize)> = pending
                .iter()
                .map(|p| (match &p.obj {
                    Some(Obj::Blk(b)) => Some(*b),
                    _ => None,
                }, p.pos))
                .collect();
            let gone = look::words_in_line(self.ir, &mut text, &objs)?;
            if !gone.is_empty() {
                let mut i = 0;
                pending.retain(|_| {
                    i += 1;
                    !gone.contains(&(i - 1))
                });
            }
        }
        let main = {
            let texts: Vec<&str> = ps.rsegs.iter().map(|r| r.0.as_str()).collect();
            let looks: Vec<(Option<f64>, bool)> = ps.rsegs.iter().map(|r| (r.1, r.2.unwrap_or(false))).collect();
            look::of_runs(&texts, &looks, &ps.rcid, self.hf.hwpmainlook, self.hf.notelook)?
        };
        let key: Option<OS> = main.map(|i| ps.rcid[i].clone());
        let mut style = self.char_style(key.as_ref());
        look::weight(self.ir, style, self.hf.heavyface)?;
        if !ps.sizes.is_empty() && self.hf.hwpxul {
            let tot: i64 = ps.sizes.iter().map(|e| e.1).sum();
            let ul: i64 = ps.sizes.iter().filter(|e| self.h.chars.get(&e.0).map(|c| c.underline).unwrap_or(false)).map(|e| e.1).sum();
            if tot != 0 && ul as f64 >= 0.9 * tot as f64 {
                let ns = self.ir.dict_copy(style);
                self.ir.set(ns, kk.underline, Val::Bool(true));
                style = ns;
            }
        }
        let mut prefix = String::new();
        let head_outline = pp.as_ref().map(|x| x.head == "OUTLINE").unwrap_or(false);
        if outline.is_some() && head_outline {
            let hid = pp.as_ref().unwrap().head_id.clone();
            let nid: OS = match &hid {
                Some(h) if !h.is_empty() && h != "0" => Some(h.clone()),
                _ => self.outline_num.clone(),
            };
            if let Some(n) = &nid {
                if !n.is_empty() && n != "0" {
                    prefix = self.auto_number(&nid, outline.unwrap())?;
                }
            }
        } else if let Some((lvl, _ord, hid, kind)) = &lst {
            if *kind == "BULLET" {
                prefix = self.h.bullet.get(hid).cloned().unwrap_or_else(|| "•".to_string());
            } else {
                prefix = self.auto_number(hid, lvl + 1)?;
            }
        }
        let body = strip_crlf(&text);
        let body_s = pystrip(body);
        let mut blk: Option<NId> = None;
        if !body_s.is_empty() || !pystrip(&prefix).is_empty() {
            let full = if !pystrip(&prefix).is_empty() && !body_s.is_empty() { format!("{} {}", prefix, crate::util::lstrip(body)) } else { format!("{}{}", prefix, body) };
            let rseg_vals: Vec<Val> = ps
                .rsegs
                .iter()
                .map(|(t, sz, bd)| {
                    Val::Tuple(Rc::new(vec![
                        vstr(t),
                        match sz {
                            Some(x) => Val::Float(*x),
                            None => Val::None,
                        },
                        match bd {
                            Some(x) => Val::Bool(*x),
                            None => Val::None,
                        },
                    ]))
                })
                .collect();
            let rl = self.ir.new_list(rseg_vals);
            let (left, right, indent, align) = match &pp {
                Some(x) => (x.left, x.right, x.indent, x.align.clone()),
                None => (0, 0, 0, String::new()),
            };
            let ids: Vec<Val> = ps.rcid.iter().map(|c| c.as_ref().map_or(Val::None, |c| vstr(c))).collect();
            let idl = self.ir.new_list(ids);
            let pinfo = self.ir.new_node(vec![
                (kk.left, Val::Int(left)),
                (sym("right"), Val::Int(right)),
                (kk.indent, Val::Int(indent)),
                (kk.align, vstr(&align)),
                (kk.style_name, vstr(&st_name)),
                (kk.outline_style, match outline {
                    Some(o) => Val::Int(o),
                    None => Val::None,
                }),
                (kk.nchars, Val::Int(nchars(body_s) as i64)),
                (kk.rsegs, Val::List(rl)),
                (sym("rcid"), Val::List(idl)),
            ]);
            let links_v = if ps.links.is_empty() {
                Val::None
            } else {
                let l: Vec<Val> = ps.links.iter().map(|(a, b)| Val::Tuple(Rc::new(vec![vstr(a), vstr(b)]))).collect();
                Val::List(self.ir.new_list(l))
            };
            let b = self.ir.new_node(vec![
                (kk.t, s("p")),
                (kk.text, vstr(&clean(&full))),
                (kk.style, Val::Node(style)),
                (kk.role, s("paragraph")),
                (kk.links, links_v),
                (kk.pinfo, Val::Node(pinfo)),
            ]);
            if let Some(o) = outline {
                self.ir.set(b, kk.outline, if o <= 7 { Val::Int(o.min(6)) } else { Val::None });
                if o <= 7 {
                    self.ir.set(b, sym("_authlv"), Val::Int(o.min(6)));
                }
                if o > 7 {
                    let ln_ = self.ir.new_node(vec![(kk.level, Val::Int(o - 8)), (kk.ordered, Val::Bool(true)), (kk.marker, vstr(&prefix))]);
                    self.ir.set(b, kk.list, Val::Node(ln_));
                }
            }
            if let Some((lvl, ordered, _, _)) = &lst {
                let ln_ = self.ir.new_node(vec![(kk.level, Val::Int(*lvl)), (kk.ordered, Val::Bool(*ordered)), (kk.marker, vstr(&prefix)), (kk.explicit, Val::Bool(true))]);
                self.ir.set(b, kk.list, Val::Node(ln_));
            }
            if in_cell {
                self.ir.set(b, kk.in_cell, Val::Bool(true));
            }
            blk = Some(b);
        }
        let have_blk = blk.is_some();
        let mut before: Vec<Obj> = vec![];
        let mut after: Vec<Obj> = vec![];
        for o in pending.into_iter() {
            let truthy = match &o.obj {
                None => false,
                Some(Obj::Blk(_)) => true,
                Some(Obj::Flow(_)) => true,
            };
            if !truthy {
                continue;
            }
            let bl = if o.pos == 0 { self.below(&o, p, have_blk)? } else { false };
            if o.pos == 0 && !bl {
                before.push(o.obj.unwrap());
            } else if o.pos > 0 || (o.pos == 0 && bl) {
                after.push(o.obj.unwrap());
            }
        }
        let mut res = std::mem::take(&mut ps.out);
        let flat = |v: Vec<Obj>, res: &mut Vec<NId>| {
            for x in v {
                match x {
                    Obj::Blk(b) => res.push(b),
                    Obj::Flow(bl) => res.extend(bl),
                }
            }
        };
        flat(before, &mut res);
        if let Some(b) = blk {
            res.push(b);
        }
        flat(after, &mut res);
        Ok(res)
    }

    fn top_para<'x>(&mut self, p: N<'x>, blocks: &mut Vec<NId>) -> R<()> {
        let kk = k();
        let pbb = self.h.paras.get(&os(attr(p, "paraPrIDRef"))).map(|x| x.pbb).unwrap_or(false);
        if attr(p, "pageBreak") == Some("1") || pbb {
            if !blocks.is_empty() {
                self.ctx.page += 1;
                self.ctx.last_vert = -1;
            }
        }
        let segs: Vec<N<'x>> = match kid(p, "linesegarray") {
            Some(l) => kids(l, "lineseg"),
            None => vec![],
        };
        if !segs.is_empty() {
            let v0 = int_attr_or0(attr(segs[0], "vertpos"), "0")?;
            if self.ctx.last_vert >= 0 && v0 < self.ctx.last_vert - 100 && !blocks.is_empty() {
                self.ctx.page += 1;
            }
            self.ctx.last_vert = v0;
        }
        let start_page = self.ctx.page;
        let mut out = self.para(p, false)?;
        let mut splits: Vec<i64> = vec![];
        if !segs.is_empty() {
            let mut prev: Option<i64> = None;
            for ls in &segs {
                let v = int_attr_or0(attr(*ls, "vertpos"), "0")?;
                if let Some(pv) = prev {
                    if v < pv - 100 {
                        self.ctx.page += 1;
                        splits.push(int_attr_or0(attr(*ls, "textpos"), "0")?);
                    }
                }
                prev = Some(v);
            }
            if let Some(pv) = prev {
                self.ctx.last_vert = pv;
            }
        }
        for &b in &out {
            self.ir.setdefault(b, kk.page, Val::Int(start_page));
        }
        if !splits.is_empty() {
            let mut mx = i64::MIN;
            for ls in &segs {
                mx = mx.max(int_attr_or0(attr(*ls, "textpos"), "0")?);
            }
            out = split_pages(self.ir, out, &splits, start_page, mx + 1)?;
        }
        if out.is_empty() {
            gap_after(self.ir, blocks);
        }
        blocks.extend(out);
        if !self.ctx.notes.is_empty() {
            let notes = std::mem::take(&mut self.ctx.notes);
            for &n in &notes {
                self.ir.set(n, kk.page, Val::Int(self.ctx.page));
            }
            blocks.extend(notes);
        }
        Ok(())
    }
}

fn xml_text<'a>(z: &'a Zip, name: &str) -> R<Option<String>> {
    if !z.has(name) {
        return Ok(None);
    }
    let b = z.read(name)?;
    let t = xmlt::decode(&b)?.to_string();
    Ok(Some(t))
}

pub fn read(ir: &mut Ir, path: &str, bytes: Option<Rc<Vec<u8>>>, hf: &Hf) -> R<Out> {
    let t_zip = cpu_now();
    let zip = match bytes {
        Some(b) => Zip::open(b)?,
        None => crate::zipx::open_lazy(path)?,
    };
    let names: std::collections::HashSet<String> = zip.entries.iter().map(|e| e.name.clone()).collect();
    prof_add("hx.zipopen", t_zip);
    let t_hr = cpu_now();
    let hdr_txt = xml_text(&zip, "Contents/header.xml")?;
    prof_add("hx.hdrread", t_hr);
    let t_hdr = cpu_now();
    let h = match &hdr_txt {
        Some(t) => {
            let doc = xmlt::parse(t)?;
            parse_header(doc.root_element())?
        }
        None => Header::default(),
    };
    prof_add("hx.header", t_hdr);
    let t_hpf = cpu_now();
    let hpf_txt = xml_text(&zip, "Contents/content.hpf")?;
    let mut bin: HashMap<OS, String> = HashMap::new();
    let mut order: Vec<String> = vec![];
    let mut meta: [Option<String>; 4] = [None, None, None, None];
    if let Some(t) = &hpf_txt {
        let doc = xmlt::parse(t)?;
        let root = doc.root_element();
        let mut items: HashMap<OS, Option<String>> = HashMap::new();
        for it in root.descendants().filter(|x| x.is_element()) {
            if ln(it) == "item" {
                let href = attr(it, "href");
                if let Some(hr) = href {
                    if !hr.is_empty() {
                        bin.insert(os(attr(it, "id")), hr.to_string());
                    }
                }
                items.insert(os(attr(it, "id")), os(href));
            }
        }
        for ir_ in root.descendants().filter(|x| x.is_element()) {
            if ln(ir_) == "itemref" {
                if let Some(Some(hh)) = items.get(&os(attr(ir_, "idref"))) {
                    if !hh.is_empty() {
                        if hh.contains('\n') {
                            bail!("href newline");
                        }
                        let re = rx("section\\d+\\.xml$", 0);
                        if risch(&re, hh, Mode::Search)? {
                            order.push(if hh.starts_with("Contents/") {
                                hh.clone()
                            } else if hh.starts_with('/') {
                                hh.clone()
                            } else {
                                format!("Contents/{}", hh)
                            });
                        }
                    }
                }
            }
        }
        for m in root.descendants().filter(|x| x.is_element()) {
            let n = ln(m);
            let tx = xmlt::text(m);
            if n == "title" && !tx.is_empty() {
                let t2 = pystrip(&tx);
                meta[0] = if t2.is_empty() { None } else { Some(t2.to_string()) };
            } else if n == "meta" {
                let nm = attr(m, "name").unwrap_or("");
                if !nm.is_ascii() {
                    bail!("meta name non-ascii");
                }
                let kn = nm.to_ascii_lowercase();
                if kn == "creator" && !tx.is_empty() {
                    meta[1] = Some(pystrip(&tx).to_string());
                } else if kn == "createddate" && !tx.is_empty() {
                    meta[2] = Some(pystrip(&tx).to_string());
                } else if kn == "modifieddate" && !tx.is_empty() {
                    meta[3] = Some(pystrip(&tx).to_string());
                }
            }
        }
    }
    {
        let mut seen: Vec<String> = vec![];
        for e in zip.entries.iter() {
            if e.name.starts_with("BinData/") {
                let stem = splitext_stem(&e.name);
                if seen.contains(&stem) {
                    bail!("BinData stem collision");
                }
                seen.push(stem.clone());
                bin.entry(Some(stem)).or_insert_with(|| e.name.clone());
            }
        }
    }
    if order.is_empty() {
        let re = rx("Contents/section\\d+\\.xml$", 0);
        let mut v: Vec<(i64, String)> = vec![];
        for n in names.iter() {
            if risch(&re, n, Mode::Match)? {
                if n.contains('\n') {
                    bail!("section newline");
                }
                let digits: Vec<&str> = n.split(|c: char| !c.is_ascii_digit()).filter(|x| !x.is_empty()).collect();
                let last = digits.last().ok_or_else(|| crate::util::Bail("digits".into()))?;
                if last.len() > 15 {
                    bail!("section number");
                }
                v.push((last.parse().unwrap(), n.clone()));
            }
        }
        v.sort();
        order = v.into_iter().map(|e| e.1).collect();
    }
    prof_add("hx.hpf+names", t_hpf);
    let sections: Vec<String> = order.into_iter().filter(|n| names.contains(n)).collect();
    let mut rd = Hx { ir, ctx: Ctx::new(), h, hf: hf.clone(), bin, names, zip, outline_num: None, comments: vec![] };
    let mut blocks: Vec<NId> = vec![];
    let mut page_wh: Option<(f64, f64)> = None;
    let mut sec_texts: Vec<String> = vec![];
    for sname in &sections {
        match xml_text(&rd.zip, sname)? {
            Some(t) => sec_texts.push(t),
            None => bail!("section gone"),
        }
    }
    for (si, t) in sec_texts.iter().enumerate() {
        let t_sp = cpu_now();
        let doc = xmlt::parse(t)?;
        prof_add("hx.secparse", t_sp);
        let t_sw = cpu_now();
        let root = doc.root_element();
        if si > 0 {
            rd.ctx.page += 1;
            rd.ctx.last_vert = -1;
        } else {
            if let Some(pp) = fdesc(root, "pagePr") {
                let w = req_int(attr(pp, "width").unwrap_or("59528"))? as f64 / 100.0;
                let hh = req_int(attr(pp, "height").unwrap_or("84186"))? as f64 / 100.0;
                let (w, hh) = if attr(pp, "landscape") == Some("NARROWLY") { (hh, w) } else { (w, hh) };
                if w != 0.0 {
                    page_wh = Some((w, hh));
                }
            }
        }
        if let Some(sp) = fdesc(root, "secPr") {
            if let Some(o) = attr(sp, "outlineShapeIDRef") {
                if !o.is_empty() {
                    rd.outline_num = Some(o.to_string());
                }
            }
        }
        for p in kids(root, "p") {
            rd.top_para(p, &mut blocks)?;
        }
        prof_add("hx.secwalk", t_sw);
    }
    if !rd.ctx.endnotes.is_empty() {
        let e = std::mem::take(&mut rd.ctx.endnotes);
        blocks.extend(e);
    }
    if sections.is_empty() {
        page_wh = None;
    }
    Ok(Out { blocks, meta, n_pages: rd.ctx.page, page_wh, comments: rd.comments, warnings: vec![] })
}

fn int_attr_or_dflt(v: Option<&str>, dflt: i64) -> R<i64> {
    match v {
        None => Ok(dflt),
        Some("") => Ok(dflt),
        Some(t) => req_int(t),
    }
}

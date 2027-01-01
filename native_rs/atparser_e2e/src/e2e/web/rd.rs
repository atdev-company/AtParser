// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use super::css::{parse_css, Css, CssMap};
use super::dom::*;
use super::rxs;
use super::tables::t;
use super::utl::*;
use crate::bail;
use crate::tir::ir::*;
use crate::tir::sym::*;
use crate::util::{is_space, R};
use std::collections::{HashMap, HashSet};

pub const BRMARK: &str = "\u{2063}BR\u{2063}";
pub type Lk = (String, String);

#[derive(Default, Clone)]
pub struct Hf {
    pub keeprel: bool,
    pub relnobase: bool,
    pub mainwide: bool,
    pub linksp: bool,
    pub inlsp: bool,
    pub htmlmail0: bool,
    pub mathtex: bool,
    pub mainsib: bool,
    pub htmlrootexpnt: bool,
    pub htmlrootexp: bool,
    pub htmlmobdup: bool,
    pub htmlir: bool,
    pub htmlfilebtn: bool,
    pub htmlbr: bool,
    pub hlinkonly: bool,
    pub dtsib: bool,
    pub dtplain: bool,
    pub crumbcard: bool,
    pub alink: bool,
    pub navfile: bool,
    pub metachrome: bool,
    pub mailsplit: bool,
    pub emlbrlist: bool,
    pub epubspan: bool,
    pub epublabel: bool,
    pub epubbare: bool,
    pub epubbare2: bool,
    pub epubtoclink: bool,
    pub epubhang: bool,
    pub epubnotes: bool,
    pub epubnote: bool,
    pub epubreflist: bool,
    pub epubnum1: bool,
    pub epubtabsplit: bool,
    pub epubdt: bool,
    pub epubpb: bool,
}
#[derive(Default, Clone)]
pub struct Hh {
    pub arthead: bool,
    pub brlist: bool,
    pub btnhead: bool,
    pub btntext: bool,
    pub btntoggle: bool,
    pub capvis: bool,
    pub cardfoot: bool,
    pub chrome: bool,
    pub controls: bool,
    pub crumbhead: bool,
    pub css: bool,
    pub dedupe: bool,
    pub dl: bool,
    pub emptycol: bool,
    pub emptyrow: bool,
    pub figcap: bool,
    pub hang: bool,
    pub hdrhead: bool,
    pub hdrkeep: bool,
    pub hdrmeta: bool,
    pub hdrnav: bool,
    pub jslink: bool,
    pub lihead: bool,
    pub mainshare: bool,
    pub mainunion: bool,
    pub modal: bool,
    pub multimain: bool,
    pub prehead: bool,
    pub relkeep: bool,
    pub responsive: bool,
    pub rotext: bool,
    pub soft: bool,
    pub softfoot: bool,
    pub tblhoist: bool,
    pub title: bool,
    pub title2: bool,
    pub titlec: bool,
    pub topmod: bool,
}
impl Hh {
    pub fn from_env(env: &str) -> Hh {
        let on = |n: &str| !env.contains(&format!("-html_{}", n));
        Hh {
            arthead: on("arthead"),
            brlist: on("brlist"),
            btnhead: on("btnhead"),
            btntext: on("btntext"),
            btntoggle: on("btntoggle"),
            capvis: on("capvis"),
            cardfoot: on("cardfoot"),
            chrome: on("chrome"),
            controls: on("controls"),
            crumbhead: on("crumbhead"),
            css: on("css"),
            dedupe: on("dedupe"),
            dl: on("dl"),
            emptycol: on("emptycol"),
            emptyrow: on("emptyrow"),
            figcap: on("figcap"),
            hang: on("hang"),
            hdrhead: on("hdrhead"),
            hdrkeep: on("hdrkeep"),
            hdrmeta: on("hdrmeta"),
            hdrnav: on("hdrnav"),
            jslink: on("jslink"),
            lihead: on("lihead"),
            mainshare: on("mainshare"),
            mainunion: on("mainunion"),
            modal: on("modal"),
            multimain: on("multimain"),
            prehead: on("prehead"),
            relkeep: on("relkeep"),
            responsive: on("responsive"),
            rotext: on("rotext"),
            soft: on("soft"),
            softfoot: on("softfoot"),
            tblhoist: on("tblhoist"),
            title: on("title"),
            title2: on("title2"),
            titlec: on("titlec"),
            topmod: on("topmod"),
        }
    }
}

pub struct Cell {
    pub r: i64,
    pub c: i64,
    pub rs: i64,
    pub cs: i64,
    pub header: bool,
    pub kids: Vec<NId>,
    pub hrow: bool,
}
#[derive(Default)]
pub struct Wk {
    pub blocks: Vec<NId>,
    pub chrome: Vec<NId>,
    pub hidx: HashMap<Id, usize>,
    pub heads: Vec<(Id, i64)>,
    pub in_cell: bool,
    pub notes: Vec<(String, String)>,
}

pub type HintCaches = (std::rc::Rc<std::cell::RefCell<HashMap<String, String>>>, std::rc::Rc<std::cell::RefCell<HashMap<String, bool>>>, std::rc::Rc<std::cell::RefCell<HashMap<String, bool>>>, std::rc::Rc<std::cell::RefCell<HashMap<String, bool>>>);
thread_local! {
    static HINT_CACHES: std::cell::RefCell<HashMap<u8, HintCaches>> = std::cell::RefCell::new(HashMap::new());
}
thread_local! {
    static CLSINFO: std::rc::Rc<std::cell::RefCell<HashMap<String, ClsInfo>>> = Default::default();
}
pub fn clsinfo_cache() -> std::rc::Rc<std::cell::RefCell<HashMap<String, ClsInfo>>> {
    CLSINFO.with(|c| {
        if c.borrow().len() > 50000 {
            c.borrow_mut().clear();
        }
        c.clone()
    })
}
pub fn hint_caches(sig: u8) -> HintCaches {
    HINT_CACHES.with(|m| {
        let mut m = m.borrow_mut();
        let e = m.entry(sig).or_insert_with(Default::default);
        if e.0.borrow().len() > 50000 || e.1.borrow().len() > 50000 || e.2.borrow().len() > 50000 || e.3.borrow().len() > 50000 {
            e.0.borrow_mut().clear();
            e.1.borrow_mut().clear();
            e.2.borrow_mut().clear();
            e.3.borrow_mut().clear();
        }
        (e.0.clone(), e.1.clone(), e.2.clone(), e.3.clone())
    })
}
pub struct Rd {
    pub dom: Dom,
    pub ir: Ir,
    pub hf: Hf,
    pub hh: Hh,
    pub env: String,
    pub css: CssMap,
    pub css_on: bool,
    pub base: Option<String>,
    pub st_on: bool,
    pub epub: bool,
    pub navdoc: bool,
    pub soft: bool,
    pub softfoot: bool,
    pub icss: HashMap<String, Css>,
    pub clsinfo: std::rc::Rc<std::cell::RefCell<HashMap<String, ClsInfo>>>,
    pub exp_ms: f64,
    pub exp_ld: bool,
    pub flat: bool,
    pub bqd: i32,
    pub brm: bool,
    pub msent: bool,
    pub hint_c: std::rc::Rc<std::cell::RefCell<HashMap<String, String>>>,
    pub neg_c: std::rc::Rc<std::cell::RefCell<HashMap<String, bool>>>,
    pub pos_c: std::rc::Rc<std::cell::RefCell<HashMap<String, bool>>>,
    pub hch_c: std::rc::Rc<std::cell::RefCell<HashMap<String, bool>>>,
    pub mlabs: Vec<String>,
    pub cas: Option<super::cssbox::Cascade>,
    pub labels: Option<super::cssbox::Labels>,
    pub cssind: HashMap<String, f64>,
    pub hidsel: Option<(HashMap<String, bool>, HashSet<String>)>,
    pub panels: HashSet<Id>,
    pub inwalk: bool,
    pub bqn: i64,
    pub root: Id,
    pub faces: HashMap<NId, (String, f64, String, bool)>,
    pub gc: HashMap<NId, Gc>,
    pub vl: HashMap<NId, (f64, i64)>,
    pub terms: HashSet<NId>,
}
pub struct Gc {
    pub sure: bool,
    pub text: String,
    pub ordered: bool,
    pub marker: String,
    pub vl: (f64, i64),
    pub letter: Option<i64>,
}
#[derive(Clone, Copy, Default)]
pub struct ClsInfo {
    pub hidden_cls: bool,
    pub a11y: bool,
    pub sr_only: bool,
    pub overlay: bool,
    pub ir9: bool,
    pub ir10: bool,
}

const BUILDER_PRE: &[&str] = &["elementor", "wpb", "vc", "et", "fusion", "fl", "brxe", "uagb", "uael", "avia", "av", "kc", "tve", "tcb", "jet", "qodef", "cmsmasters", "themify", "sow", "siteorigin"];
const MODIFIER_W: &[&str] = &["no", "without", "has", "with", "hide", "hidden", "show", "is", "not", "disable", "disabled", "remove"];

pub fn is_drop(tg: u16) -> bool {
    matches!(
        tg,
        t::SCRIPT | t::STYLE | t::NOSCRIPT | t::TEMPLATE | t::SVG | t::CANVAS | t::IFRAME | t::OBJECT | t::EMBED | t::BUTTON | t::SELECT | t::INPUT | t::TEXTAREA | t::OPTION | t::HEAD | t::TITLE | t::META | t::LINK
    )
}
pub fn is_hn(tg: u16) -> bool {
    matches!(tg, t::H1 | t::H2 | t::H3 | t::H4 | t::H5 | t::H6)
}
pub const HN: [u16; 6] = [t::H1, t::H2, t::H3, t::H4, t::H5, t::H6];
fn is_block(tg: u16) -> bool {
    matches!(
        tg,
        t::P | t::DIV | t::SECTION | t::ARTICLE | t::MAIN | t::BODY | t::CENTER | t::ADDRESS | t::DETAILS | t::SUMMARY | t::FIELDSET | t::FORM | t::BLOCKQUOTE | t::DL | t::DD | t::DT | t::HGROUP | t::HTML
    )
}
fn chrome_role(tg: u16) -> Option<&'static str> {
    match tg {
        t::NAV | t::HEADER => Some("header"),
        t::FOOTER | t::ASIDE => Some("footer"),
        _ => None,
    }
}

pub fn vs(s: &str) -> Val {
    vstr(s)
}

impl Rd {
    #[inline]
    pub fn cls(&self, e: Id) -> &str {
        self.dom.attr(e, "class").unwrap_or("")
    }
    #[inline]
    pub fn idattr(&self, e: Id) -> &str {
        self.dom.attr(e, "id").unwrap_or("")
    }
    pub fn hc(&self, name: &str) -> bool {
        !self.env.contains("-html_") || !self.env.contains(&format!("-html_{}", name))
    }
    pub fn wh(&self, name: &str) -> bool {
        (self.st_on || self.flat || self.epub) && self.hc(name)
    }
    pub fn onh(&self, name: &str) -> bool {
        self.on() && self.hc(name)
    }
    pub fn tg(&self, e: Id) -> u16 {
        self.dom.tag(e)
    }
    pub fn on(&self) -> bool {
        self.st_on && self.hf.mainwide
    }
    pub fn tag_is(&self, e: Id, tg: u16) -> bool {
        self.dom.tag(e) == tg
    }
    fn getroot(&self, e: Id) -> Id {
        let mut c = e;
        while let Some(p) = self.dom.par(c) {
            c = p;
        }
        c
    }
    pub fn text_stripped_len(&self, s: &str) -> usize {
        clen(strip(s))
    }

    pub fn sem(&self, e: Id) -> R<Vec<String>> {
        let a = self.dom.attr(e, "epub:type");
        let c = self.dom.attr(e, "role");
        if a.is_none() && c.is_none() {
            return Ok(vec![]);
        }
        let mut c = c.unwrap_or("").to_string();
        if !c.is_empty() && self.onh("rolenote") {
            let mut keep = vec![];
            for x in c.split(is_space).filter(|x| !x.is_empty()) {
                if py_lower(x)?.starts_with("doc-") {
                    keep.push(x);
                }
            }
            c = keep.join(" ");
        }
        let v = format!("{} {} {}", a.unwrap_or(""), "", c);
        let l = py_lower(&v)?;
        let mut out: Vec<String> = vec![];
        for x in l.split(is_space).filter(|x| !x.is_empty()) {
            let y = x.strip_prefix("doc-").unwrap_or(x).to_string();
            if !out.contains(&y) {
                out.push(y);
            }
        }
        Ok(out)
    }
    fn clsinfo(&mut self, cl: &str) -> R<ClsInfo> {
        let hit = self.clsinfo.borrow().get(cl).copied();
        if let Some(i) = hit {
            return Ok(i);
        }
        let i = ClsInfo {
            hidden_cls: rxs::search(2, cl)?,
            a11y: rxs::search(4, cl)?,
            sr_only: rxs::search(5, cl)?,
            overlay: rxs::search(8, cl)?,
            ir9: rxs::search(9, cl)?,
            ir10: rxs::search(10, cl)?,
        };
        self.clsinfo.borrow_mut().insert(cl.to_string(), i);
        Ok(i)
    }
    fn ir_content(&self, e: Id) -> bool {
        if self.dom.desc(e).any(|d| self.dom.is_el(d) && is_hn(self.tg(d)) || (self.dom.is_el(d) && matches!(self.tg(d), t::P | t::UL | t::OL | t::TABLE | t::DL))) {
            return true;
        }
        let mut pieces = vec![];
        self.dom.itertext_pieces(e, &mut pieces);
        let j: String = pieces.concat();
        let words = j.split(is_space).filter(|x| !x.is_empty()).count();
        let mut w2 = 0;
        for p in &pieces {
            w2 += p.split(is_space).filter(|x| !x.is_empty()).count();
        }
        let _ = words;
        w2 >= 10 && clen(strip(&j)) >= 60
    }
    fn overlay(&mut self, e: Id) -> R<bool> {
        let tg = self.tg(e);
        if tg == t::DIALOG {
            return Ok(self.dom.attr(e, "open").is_none());
        }
        if let Some(r) = self.dom.attr(e, "role") {
            let role = py_lower(r)?;
            if role == "dialog" || role == "alertdialog" {
                return Ok(true);
            }
        }
        if let Some(a) = self.dom.attr(e, "aria-modal") {
            if py_lower(a)? == "true" {
                return Ok(true);
            }
        }
        let cl0 = self.cls(e);
        if !cl0.is_empty() {
            let cached = self.clsinfo.borrow().get(cl0).map(|i| i.overlay);
            let ov = match cached {
                Some(v) => v,
                None => {
                    let cl = cl0.to_string();
                    self.clsinfo(&cl)?.overlay
                }
            };
            if ov {
                return Ok(true);
            }
        }
        let id0 = self.idattr(e);
        if id0.is_empty() {
            return Ok(false);
        }
        let id = py_lower(id0)?;
        Ok(matches!(id.as_str(), "cookie-law-info-bar" | "cookie-notice" | "cookiebanner" | "cookie-banner" | "onetrust-consent-sdk" | "cmplz-cookiebanner"))
    }
    pub fn hidden(&mut self, e: Id) -> R<bool> {
        if !self.panels.is_empty() && self.panels.contains(&e) {
            return Ok(false);
        }
        let info = {
            let cl0 = self.dom.attr(e, "class").unwrap_or("");
            if cl0.is_empty() {
                ClsInfo::default()
            } else {
                let hit = self.clsinfo.borrow().get(cl0).copied();
                match hit {
                    Some(i) => i,
                    None => {
                        let cl = cl0.to_string();
                        self.clsinfo(&cl)?
                    }
                }
            }
        };
        if self.epub && self.hf.epubpb && self.sem(e)?.iter().any(|x| x == "pagebreak") {
            return Ok(true);
        }
        if self.soft {
            if self.softfoot && info.a11y {
                return Ok(true);
            }
        } else if info.hidden_cls {
            if self.on() && self.hf.htmlir && info.ir9 && !info.ir10 && self.ir_content(e) {
            } else {
                return Ok(true);
            }
        } else if self.env.contains("+html_hidpre") && rxs::search(3, self.cls(e))? {
            return Ok(true);
        }
        if self.on() && info.sr_only {
            return Ok(true);
        }
        if self.on() && self.hh.modal && self.overlay(e)? {
            return Ok(true);
        }
        let n = &self.dom.n[e as usize];
        let mut hidden_attr = false;
        let mut aria = false;
        let mut style: Option<&str> = None;
        for (k, v) in &n.attrs {
            match k.as_str() {
                "hidden" => hidden_attr = true,
                "aria-hidden" => aria = v == "true",
                "style" => style = Some(v),
                _ => {}
            }
        }
        let span_div = matches!(n.tag, t::SPAN | t::DIV);
        let st = match style {
            Some(s) => py_lower(&s.replace(' ', ""))?,
            None => String::new(),
        };
        if (self.st_on || self.flat || self.epub)
            && (st.contains("visibility:hidden") || st.contains("visibility:collapse") || (!st.contains("display:") && self.hidsel.is_some() && self.css_hidden(e)?))
            && self.hc("hidcss")
        {
            return Ok(true);
        }
        Ok(hidden_attr || st.contains("display:none") || (aria && span_div))
    }

    pub fn inline_css(&mut self, style: &str) -> R<Css> {
        if style.is_empty() {
            return Ok(Css::default());
        }
        if let Some(c) = self.icss.get(style) {
            return Ok(*c);
        }
        let m = parse_css(&format!("x{{{}}}", style), 12.0)?;
        let c = m.get("x").copied().unwrap_or_default();
        self.icss.insert(style.to_string(), c);
        Ok(c)
    }
    fn style_of(&mut self, el: Id) -> R<Css> {
        let mut st = Css::default();
        let mut spans: Vec<Id> = vec![];
        for x in self.dom.iter(el) {
            if self.dom.is_el(x) && matches!(self.tg(x), t::SPAN | t::B | t::STRONG) {
                spans.push(x);
                if spans.len() == 3 {
                    break;
                }
            }
        }
        let mut list = vec![el];
        list.extend(spans);
        for e in list {
            let tgs = self.dom.tag_str(e).to_string();
            let cl = self.cls(e).to_string();
            for c in cl.split(is_space).filter(|x| !x.is_empty()) {
                if let Some(d) = self.css.get(&format!(".{}", c)) {
                    st.update(d);
                }
                if let Some(d) = self.css.get(&format!("{}.{}", tgs, c)) {
                    st.update(d);
                }
            }
            let style = self.dom.attr(e, "style").unwrap_or("").to_string();
            let ic = self.inline_css(&style)?;
            st.update(&ic);
            if matches!(self.tg(e), t::B | t::STRONG) {
                let a = clen(strip(&self.dom.itertext(e)));
                let tot = strip(&self.dom.itertext(el)).to_string();
                let b = if tot.is_empty() { 1 } else { clen(&tot) };
                if a as f64 >= 0.8 * b as f64 {
                    st.bold = Some(true);
                }
            }
        }
        Ok(st)
    }

    pub fn style_node(&mut self, items: Vec<(Sym, Val)>) -> NId {
        self.ir.new_node(items)
    }
    pub fn links_val(&mut self, links: &[Lk]) -> Val {
        if links.is_empty() {
            return Val::None;
        }
        let v: Vec<Val> = links.iter().map(|(a, b)| Val::Tuple(std::rc::Rc::new(vec![vs(a), vs(b)]))).collect();
        Val::List(self.ir.new_list(v))
    }
    pub fn para(&mut self, wk: &mut Wk, text: &str, links: &[Lk], role: &str, outline: Option<i64>) {
        let t = clean(text);
        if t.is_empty() {
            return;
        }
        let st = self.ir.new_node(vec![]);
        let lv = self.links_val(links);
        let mut items = vec![(T, vs("p")), (TEXT, vs(&t)), (ROLE, vs(role)), (STYLE, Val::Node(st)), (LINKS, lv)];
        if let Some(o) = outline {
            items.push((OUTLINE, Val::Int(o)));
        }
        if role == "paragraph" && self.bqn != 0 && self.wh("bq") {
            items.push((sym("quoted"), Val::Int(self.bqn)));
        }
        let n = self.ir.new_node(items);
        wk.blocks.push(n);
    }
    pub fn list_info(&mut self, level: i64, ordered: bool, marker: &str) -> Val {
        let n = self.ir.new_node(vec![(LEVEL, Val::Int(level)), (ORDERED, Val::Bool(ordered)), (MARKER, vs(marker)), (EXPLICIT, Val::Bool(true))]);
        Val::Node(n)
    }
    pub fn list_item(&mut self, wk: &mut Wk, text: &str, links: &[Lk], level: i64, ordered: bool, marker: &str) {
        let st = self.ir.new_node(vec![]);
        let lv = self.links_val(links);
        let li = self.list_info(level, ordered, marker);
        let n = self.ir.new_node(vec![(T, vs("p")), (TEXT, vs(text)), (ROLE, vs("paragraph")), (STYLE, Val::Node(st)), (LINKS, lv), (LIST, li)]);
        wk.blocks.push(n);
    }
    pub fn figure_block(&mut self, kind: &str, alt: &str, src: Option<&str>) -> NId {
        self.ir.new_node(vec![(T, vs("figure")), (KIND, vs(kind)), (ALT, vs(alt)), (SRC, src.map_or(Val::None, vs))])
    }
    pub fn blk_text(&self, b: NId) -> &str {
        match self.ir.get(b, TEXT) {
            Some(Val::Str(s)) => s,
            _ => "",
        }
    }
    pub fn blk_t(&self, b: NId) -> &str {
        match self.ir.get(b, T) {
            Some(Val::Str(s)) => s,
            _ => "",
        }
    }

    pub fn inline_text(&mut self, wk: &mut Wk, el: Id, links: &mut Vec<Lk>) -> R<String> {
        let mut out = String::new();
        if self.dom.is_el(el) && self.dom.tag_str(el).rsplit(':').next() == Some("math") && self.mt() {
            let mr = self.math_run(el, None, false)?;
            if !mr.is_empty() {
                return Ok(mr);
            }
        }
        if self.book(wk) && self.dom.is_el(el) && self.dom.tag_str(el) == "math" {
            let mut tex = self.dom.attr(el, "alttext").unwrap_or("").to_string();
            if tex.is_empty() {
                for x in self.dom.iter(el) {
                    if self.dom.is_el(x) && self.dom.tag_str(x).ends_with("annotation") {
                        tex.push_str(self.dom.text(x));
                    }
                }
            }
            if !strip(&tex).is_empty() {
                return Ok(format!("${}$", strip(&tex)));
            }
        }
        if self.on() && self.dom.is_el(el) && self.tg(el) == t::A && self.sem(el)?.iter().any(|x| x == "noteref") && self.hc("rolenote") {
            let lab = self.note_label(wk, el);
            return Ok(format!("[^{}]", lab));
        }
        let keepbtn = self.on() && self.hh.btntext && (is_hn(self.tg(el)) || matches!(self.tg(el), t::DT | t::SUMMARY));
        let mut inbtn = 0i32;
        let (txt, _) = (self.dom.text(el).to_string(), 0);
        if !txt.is_empty() {
            out.push_str(&txt);
        }
        let kids: Vec<Id> = self.dom.kids(el).collect();
        for c in kids {
            self.rec(wk, c, &mut out, links, keepbtn, &mut inbtn)?;
        }
        if self.hf.alink && self.dom.is_el(el) && self.tg(el) == t::A && !self.sem(el)?.iter().any(|x| x == "noteref") {
            let href = strip(self.dom.attr(el, "href").unwrap_or("")).to_string();
            if !href.is_empty() && !href.starts_with('#') && !href.starts_with("javascript:") {
                let mut href = href;
                if !href.starts_with("http") && !href.starts_with("mailto") && !href.starts_with("tel:") && self.base.as_deref().map_or(false, |b| !b.is_empty()) && !self.hf.keeprel {
                    href = super::urljoin::urljoin(self.base.as_deref().unwrap(), &href).ok_or_else(|| crate::util::Bail("html: urljoin".into()))?;
                }
                let mut lt = strip(&out).to_string();
                if self.hf.linksp {
                    lt = wsnorm(&lt);
                }
                if self.on() && self.hf.htmlmail0 && rxs::fullmatch(25, &href)? {
                    lt = String::new();
                }
                if !lt.is_empty() && self.link_ok(&href) {
                    let _ = &mut href;
                    links.push((lt, href));
                }
            }
        }
        let s = ws_inline(&out);
        let s = nl_trim(&s);
        Ok(strip(&s).to_string())
    }
    fn link_ok(&self, href: &str) -> bool {
        href.starts_with("http")
            || href.starts_with("mailto")
            || (self.hf.keeprel && (self.base.as_deref().map_or(false, |b| !b.is_empty()) || (self.on() && self.hf.relnobase && href.starts_with('/') && !href.starts_with("//"))) && !rxs::matches(66, href).unwrap_or(true))
    }
    fn rec(&mut self, wk: &mut Wk, e: Id, out: &mut String, links: &mut Vec<Lk>, keepbtn: bool, inbtn: &mut i32) -> R<()> {
        if !self.dom.is_el(e) {
            let tl = self.dom.tail(e);
            if !tl.is_empty() {
                out.push_str(tl);
            }
            return Ok(());
        }
        let tg = self.tg(e);
        if tg == t::INPUT && self.is_checkbox(e)? && !wk.in_cell && !self.in_cell_anc(e) {
            out.push_str(self.check_mark(e));
            out.push_str(self.dom.tail(e));
            return Ok(());
        }
        let mathscript = tg == t::SCRIPT && self.mt() && self.dom.attr(e, "type").map_or(false, |v| v.to_lowercase().starts_with("math/tex"));
        let skip = (is_drop(tg) && !(tg == t::BUTTON && keepbtn) && !mathscript) || self.hidden(e)? || (*inbtn > 0 && !any_alnum(&self.dom.itertext(e)));
        if skip {
            let tl = self.dom.tail(e);
            if !tl.is_empty() {
                out.push_str(tl);
            }
            return Ok(());
        }
        let is_math = self.dom.tag_str(e).rsplit(':').next() == Some("math");
        if tg == t::BR {
            out.push_str(if self.brm { BRMARK } else { "\n" });
        } else if is_math && self.mt() && !self.math_run(e, None, false)?.is_empty() {
            let r = self.math_run(e, None, false)?;
            out.push(' ');
            out.push_str(&r);
            out.push(' ');
        } else if mathscript && !strip(&self.dom.itertext(e)).is_empty() {
            let tx = strip(&self.dom.itertext(e)).to_string();
            let disp = self.dom.attr(e, "type").unwrap_or("").contains("mode=display");
            let r = self.math_run(e, Some(tx), disp)?;
            out.push(' ');
            out.push_str(&r);
            out.push(' ');
        } else if tg == t::MATH {
            let tex: String = match self.dom.attr(e, "alttext") {
                Some(a) if !a.is_empty() => a.to_string(),
                _ => {
                    let mut o = String::new();
                    for x in self.dom.iter(e) {
                        if self.dom.is_el(x) && self.dom.tag_str(x).ends_with("annotation") {
                            o.push_str(self.dom.text(x));
                        }
                    }
                    o
                }
            };
            if !strip(&tex).is_empty() {
                out.push_str(&format!(" ${}$ ", strip(&tex)));
            } else {
                let mut p = vec![];
                self.dom.itertext_pieces(e, &mut p);
                out.push_str(&p.join(" "));
            }
        } else if tg == t::IMG {
        } else if tg == t::A && self.sem(e)?.iter().any(|x| x == "noteref") {
            let lab = self.note_label(wk, e);
            out.push_str(&format!("[^{}]", lab));
        } else {
            let start = out.len();
            if tg == t::BUTTON {
                *inbtn += 1;
            }
            let tx = self.dom.text(e);
            if !tx.is_empty() {
                out.push_str(tx);
            }
            let kids: Vec<Id> = self.dom.kids(e).collect();
            for c in kids {
                self.rec(wk, c, out, links, keepbtn, inbtn)?;
            }
            if tg == t::BUTTON {
                *inbtn -= 1;
            }
            if tg == t::SPAN && self.book(wk) && self.hf.epublabel && self.dom.tail(e).chars().next().map_or(false, |c| !is_space(c)) {
                let tx = self.dom.itertext(e);
                if rxs::matches(21, strip(&tx))? && !tx.chars().next_back().map_or(false, is_space) {
                    out.push(' ');
                }
            }
            let mut href = strip(self.dom.attr(e, "href").unwrap_or("")).to_string();
            if tg == t::A && !href.is_empty() && !href.starts_with('#') && !href.starts_with("javascript:") {
                if !href.starts_with("http") && !href.starts_with("mailto") && !href.starts_with("tel:") && self.base.as_deref().map_or(false, |b| !b.is_empty()) && !self.hf.keeprel {
                    href = super::urljoin::urljoin(self.base.as_deref().unwrap(), &href).ok_or_else(|| crate::util::Bail("html: urljoin".into()))?;
                }
                let mut lt = strip(&out[start..]).to_string();
                if self.hf.linksp {
                    lt = wsnorm(&lt);
                }
                if self.on() && self.hf.htmlmail0 && rxs::fullmatch(25, &href)? {
                    lt = String::new();
                }
                if !lt.is_empty() && self.link_ok(&href) {
                    links.push((lt, href));
                }
            }
        }
        let tl = self.dom.tail(e);
        if !tl.is_empty() {
            out.push_str(tl);
        }
        Ok(())
    }
    fn note_label(&mut self, wk: &mut Wk, a: Id) -> String {
        let j = self.dom.itertext(a);
        let mut lab: String = j.chars().filter(|&c| !(is_space(c) || matches!(c, '[' | ']' | '(' | ')'))).collect();
        if lab.is_empty() {
            lab = (wk.notes.len() + 1).to_string();
        }
        let href = self.dom.attr(a, "href").unwrap_or("");
        let href = href.rsplit('#').next().unwrap_or("").to_string();
        if !href.is_empty() {
            if let Some(x) = wk.notes.iter_mut().find(|x| x.0 == href) {
                x.1 = lab.clone();
            } else {
                wk.notes.push((href, lab.clone()));
            }
        }
        lab
    }
    fn notes(&mut self, wk: &mut Wk, el: Id) -> R<()> {
        let nb = |s: &Vec<String>| s.iter().any(|x| matches!(x.as_str(), "footnote" | "endnote" | "rearnote" | "note"));
        if !nb(&self.sem(el)?) {
            let all: Vec<Id> = self.dom.iter(el).collect();
            let mut kids = vec![];
            for c in all {
                if self.dom.is_el(c) && c != el && nb(&self.sem(c)?) {
                    kids.push(c);
                }
            }
            if kids.is_empty() {
                kids = self.dom.iter_tags(el, &[t::LI]).collect();
            }
            for c in kids {
                self.notes_one(wk, c)?;
            }
            return Ok(());
        }
        self.notes_one(wk, el)
    }
    fn notes_one(&mut self, wk: &mut Wk, el: Id) -> R<()> {
        if self.book(wk) {
            if let Some(label) = self.dom.attr(el, "data-note").map(|s| s.to_string()) {
                let mut lk = vec![];
                let it = self.inline_text(wk, el, &mut lk)?;
                let text = it.split(is_space).filter(|w| !w.is_empty()).collect::<Vec<_>>().join(" ");
                self.para(wk, &format!("[^{}]: {}", label, text), &lk, "footnote", None);
                return Ok(());
            }
        }
        let mut lk = vec![];
        let it = self.inline_text(wk, el, &mut lk)?;
        let mut txt = strip(&collapse_ws(&it)).to_string();
        let mut lab: Option<String> = wk.notes.iter().find(|x| x.0 == self.dom.attr(el, "id").unwrap_or("")).map(|x| x.1.clone());
        let mut m = rxs::match_g(28, &txt)?;
        if lab.is_none() && self.onh("rolenote") {
            let keep = match &m {
                Some((g, _)) => {
                    let g1 = g[1].clone().unwrap_or_default();
                    let g0 = strip(g[0].as_deref().unwrap_or(""));
                    crate::util::isdigit(&g1)? || g0.chars().next_back().map_or(false, |c| !crate::unitab2::isalnum(c))
                }
                None => false,
            };
            if !keep {
                m = None;
                if self.tg(el) == t::LI {
                    if let Some(p) = self.dom.par(el) {
                        if self.tg(p) == t::OL {
                            let at = self.dom.kids(p).filter(|&x| self.dom.is_el(x) && self.tg(x) == t::LI).position(|x| x == el);
                            lab = at.map(|i| (i + 1).to_string());
                        }
                    }
                }
            }
        }
        if let Some((g, end)) = m {
            let g1 = g[1].clone().unwrap_or_default();
            if lab.is_none() || lab.as_deref() == Some(g1.as_str()) {
                lab = Some(g1);
                txt = txt.chars().skip(end).collect();
            }
        }
        if !txt.is_empty() {
            let l = match &lab {
                Some(l) if !l.is_empty() => l.clone(),
                _ => {
                    let n = wk.notes.len();
                    (if n == 0 { 1 } else { n }).to_string()
                }
            };
            self.para(wk, &format!("[^{}]: {}", l, txt), &lk, "footnote", None);
        }
        Ok(())
    }

    fn own_tags_any(&self, el: Id, tags: &[u16]) -> bool {
        self.dom.has_desc_tag(el, tags)
    }
    pub fn node_text_len(&self, el: Id) -> (i64, i64) {
        let mut tt: i64 = 0;
        let mut lk: i64 = 0;
        for x in self.dom.iter(el) {
            if !self.dom.is_el(x) {
                continue;
            }
            let tg = self.tg(x);
            if is_drop(tg) {
                continue;
            }
            tt += clen(strip(self.dom.text(x))) as i64;
            if tg == t::A {
                let mut p = vec![];
                self.dom.itertext_pieces(x, &mut p);
                lk += super::prune::jlen_pieces(&p) as i64;
            }
            tt += clen(strip(self.dom.tail(x))) as i64;
        }
        (tt, lk.min(tt))
    }
    fn flush(&mut self, wk: &mut Wk, el: Id, buf: &mut Vec<String>, links: &mut Vec<Lk>, pend: &mut Vec<NId>, runel: &mut Vec<Id>) -> R<()> {
        if !buf.is_empty() {
            let mut txt: String = buf.concat();
            if txt.contains('\u{e001}') {
                let m = rxs::fullmatch_g(31, &txt)?;
                let ml: Option<(String, String)> = match rxs::fullmatch_g(32, &txt)? {
                    Some(g) => Some((g[1].clone().unwrap_or_default(), g[2].clone().unwrap_or_default())),
                    None => rxs::fullmatch_g(33, &txt)?.map(|g| (g[2].clone().unwrap_or_default(), g[1].clone().unwrap_or_default())),
                };
                let eq = if ml.is_some() && m.is_none() && !wk.in_cell {
                    let (f, n) = ml.unwrap();
                    Some(format!("{} \\quad {}", f, drop_ws(&n)))
                } else if m.is_some() && !wk.in_cell {
                    Some(m.unwrap()[1].clone().unwrap_or_default())
                } else {
                    None
                };
                if let Some(latex) = eq {
                    let n = self.ir.new_node(vec![(T, vs("eq")), (sym("latex"), vs(&latex)), (sym("display"), Val::Bool(true))]);
                    wk.blocks.push(n);
                    buf.clear();
                    links.clear();
                    runel.clear();
                    if !pend.is_empty() {
                        wk.blocks.extend(pend.drain(..));
                    }
                    return Ok(());
                }
                let ch: Vec<char> = txt.chars().collect();
                let mut o = String::new();
                let mut last = 0usize;
                for c in rxs::finditer(34, &txt)? {
                    o.extend(&ch[last..c[0] as usize]);
                    o.push('$');
                    o.extend(&ch[c[2] as usize..c[3] as usize]);
                    o.push('$');
                    last = c[1] as usize;
                }
                o.extend(&ch[last..]);
                txt = o;
                *buf = vec![txt.clone()];
            }
            let n0 = wk.blocks.len();
            if self.hf.htmlbr {
                let raw = txt.clone();
                let txt = collapse_ws(&txt);
                if self.on() && links.is_empty() && !wk.in_cell && self.hh.brlist && self.brlist(wk, &txt, &raw)? {
                } else if self.flat && !wk.in_cell && self.hf.emlbrlist && self.brlist_mail(wk, &txt, links)? {
                } else if self.split_lines(wk, &txt, links)? {
                } else {
                    let rep = if wk.in_cell { "\n" } else { " " };
                    let mut o = String::with_capacity(txt.len());
                    let mut rest = txt.as_str();
                    while let Some(p) = rest.find(BRMARK) {
                        o.push_str(rest[..p].trim_end_matches(' '));
                        o.push_str(rep);
                        rest = rest[p + BRMARK.len()..].trim_start_matches(' ');
                    }
                    o.push_str(rest);
                    let o2 = nl_collapse(&o);
                    let lks = links.clone();
                    self.para(wk, strip(&o2), &lks, "paragraph", None);
                }
            } else {
                let lks = links.clone();
                self.para(wk, &collapse_ws(&txt), &lks, "paragraph", None);
            }
            if self.cas.is_some() && wk.blocks.len() == n0 + 1 && matches!(self.tg(el), t::P | t::DIV) {
                let last = *wk.blocks.last().unwrap();
                if !self.ir.gtruthy(last, LIST) && self.blk_t(last) == "p" && self.blk_role(last) == Some("paragraph") {
                    self.glyph_item(wk, el, last)?;
                }
            }
            if self.on() && wk.blocks.len() == n0 + 1 && !self.flat && !wk.in_cell && matches!(self.dom.tag_str(el), "p" | "div" | "center" | "font" | "b" | "strong" | "span" | "td") && self.hc("headfam") {
                let last = *wk.blocks.last().unwrap();
                let a = drop_ws(&self.dom.itertext(el));
                if a == drop_ws(self.blk_text(last)) {
                    if let Some(f) = self.line_face(el)? {
                        self.faces.insert(last, f);
                    }
                }
            }
            if wk.blocks.len() > n0 && !self.css.is_empty() {
                let mut st = if self.book(wk) {
                    let tot = wk.blocks.last().map_or(0, |&b| len_nows(self.blk_text(b)));
                    self.style_of_run(el, runel, tot)?
                } else {
                    self.style_of(el)?
                };
                if let Some(f) = wk.blocks.last().and_then(|b| self.faces.get(b)) {
                    if f.1 != 0.0 && st.size.map_or(true, |s| s == 0.0) {
                        st.size = Some(f.1);
                        st.bold = Some(st.bold.unwrap_or(false) || f.3);
                    }
                }
                if !st.is_empty() {
                    let last = *wk.blocks.last().unwrap();
                    let sn = self.ir.new_node(vec![(SIZE, Val::Float(st.size.unwrap_or(12.0))), (BOLD, Val::Bool(st.bold.unwrap_or(false)))]);
                    self.ir.set(last, STYLE, Val::Node(sn));
                }
                if self.book(wk) && !runel.is_empty() {
                    let last = *wk.blocks.last().unwrap();
                    if self.hf.epubbare {
                        self.bare_label(el, last, &st, runel)?;
                    }
                    if self.hf.epubtoclink {
                        self.toc_link(last, runel)?;
                    }
                }
                let indent = st.indent.unwrap_or(0.0);
                let mleft = st.mleft.unwrap_or(0.0);
                if !st.is_empty() && indent < 0.0 && mleft > 0.0 && self.tg(el) == t::P && self.hh.hang {
                    let last = *wk.blocks.last().unwrap();
                    let near = self.book(wk) && self.hf.epubhang && (mleft + indent).abs() <= 3.0 && !rxs::matches(38, self.blk_text(last))?;
                    if !self.ir.gtruthy(last, LIST) && !near {
                        let mut ms: Vec<f64> = vec![];
                        for v in self.css.values() {
                            if v.indent.unwrap_or(0.0) < 0.0 && v.mleft.unwrap_or(0.0) > 0.0 {
                                let r = round1(v.mleft.unwrap());
                                if !ms.contains(&r) {
                                    ms.push(r);
                                }
                            }
                        }
                        ms.sort_by(|a, b| a.partial_cmp(b).unwrap());
                        let r = round1(st.mleft.unwrap());
                        let lv = ms.iter().position(|x| *x == r).unwrap_or(0) as i64;
                        let text = self.blk_text(last).to_string();
                        let mo = rxs::match_g(39, &text)?;
                        let (ordered, marker) = match &mo {
                            Some((g, _)) => (true, g[1].clone().unwrap_or_default()),
                            None => (false, "\u{2022}".to_string()),
                        };
                        let li = self.list_info(lv, ordered, &marker);
                        self.ir.set(last, LIST, li);
                    }
                }
            }
            buf.clear();
            links.clear();
            runel.clear();
        }
        if !pend.is_empty() {
            wk.blocks.extend(pend.drain(..));
        }
        Ok(())
    }
    fn brlist(&mut self, wk: &mut Wk, txt: &str, raw: &str) -> R<bool> {
        let mut lines: Vec<String> = split_brmark(txt).into_iter().map(|x| strip(&x).to_string()).filter(|x| !x.is_empty()).collect();
        if self.on() && !lines.is_empty() && rxs::matches(29, &lines[0])? && self.hc("brhang") {
            lines = vec![];
            for x in raw.split(BRMARK) {
                let y = x.split(is_space).filter(|w| !w.is_empty()).collect::<Vec<_>>().join(" ");
                if !lines.is_empty() && !y.is_empty() && !rxs::matches(29, &y)? && rxs::p_match("\\s*\u{00a0}\\s*\u{00a0}|\\s*\u{3000}", 0, x)? {
                    let l = lines.last_mut().unwrap();
                    l.push(' ');
                    l.push_str(&y);
                } else if !y.is_empty() {
                    lines.push(y);
                }
            }
        }
        if lines.len() < 2 {
            return Ok(false);
        }
        for x in &lines {
            if !rxs::matches(29, x)? {
                return Ok(false);
            }
        }
        for x in &lines {
            let t2 = rxs::sub(29, "", x)?;
            let st = self.ir.new_node(vec![]);
            let li = self.list_info(0, false, "\u{2022}");
            let n = self.ir.new_node(vec![(T, vs("p")), (TEXT, vs(&t2)), (ROLE, vs("paragraph")), (STYLE, Val::Node(st)), (LINKS, Val::None), (LIST, li)]);
            wk.blocks.push(n);
        }
        Ok(true)
    }
    pub fn walk(&mut self, wk: &mut Wk, el: Id, list_level: i64) -> R<()> {
        let top = !self.inwalk;
        self.inwalk = true;
        let r = self.walk0(wk, el, list_level);
        if top {
            self.inwalk = false;
            r?;
            if self.cas.is_some() {
                self.rank_runs(wk)?;
            }
            return Ok(());
        }
        r
    }
    fn walk0(&mut self, wk: &mut Wk, el: Id, list_level: i64) -> R<()> {
        if self.ancestors_over(el, 400) {
            crate::bail!("html: deep tree");
        }
        let mut buf: Vec<String> = vec![];
        let mut links: Vec<Lk> = vec![];
        let mut pend: Vec<NId> = vec![];
        let mut runel: Vec<Id> = vec![];
        let on = self.on();
        {
            let tx = self.dom.text(el);
            if !tx.is_empty() && !strip(tx).is_empty() {
                buf.push(tx.to_string());
            }
        }
        let mut cur = self.dom.n[el as usize].first;
        let mut onecell: Option<Vec<Id>> = None;
        let mut reflist: Option<Vec<(i64, Id)>> = None;
        while cur != NONE {
            let c = cur;
            if !self.dom.is_el(c) {
                let tl = self.dom.tail(c);
                if !strip(tl).is_empty() {
                    buf.push(tl.to_string());
                }
                cur = self.dom.n[c as usize].next;
                continue;
            }
            let tg = self.tg(c);
            if tg == t::BUTTON && on && self.hh.btnhead && !self.hidden(c)? && self.dom.iter_tags(c, &HN).next().is_some() {
                self.flush(wk, el, &mut buf, &mut links, &mut pend, &mut runel)?;
                let hs: Vec<Id> = self.dom.iter_tags(c, &HN).collect();
                for hh in hs {
                    let mut lk = vec![];
                    let n0 = wk.blocks.len();
                    let it = self.inline_text(wk, hh, &mut lk)?;
                    let o = (self.tg(hh) - t::H1 + 1) as i64;
                    self.para(wk, &it.replace('\n', " "), &lk, "paragraph", Some(o));
                    if wk.blocks.len() > n0 {
                        wk.heads.push((hh, o));
                        wk.hidx.insert(hh, n0);
                    }
                }
            } else if tg == t::BUTTON && on && self.hh.btntoggle && !self.flat && !self.hidden(c)? && self.toggle_label(c) {
                self.flush(wk, el, &mut buf, &mut links, &mut pend, &mut runel)?;
                let mut lk = vec![];
                let it = self.inline_text(wk, c, &mut lk)?;
                let lab = rxs::sub(40, "", strip(&it.replace('\n', " ")))?;
                self.para(wk, &lab, &lk, "paragraph", None);
            } else if tg == t::INPUT && !self.flat && !wk.in_cell && self.is_checkbox(c)? && !self.in_cell_anc(c) {
                buf.push(self.check_mark(c).to_string());
            } else if is_drop(tg) || self.hidden(c)? {
            } else if {
                let s = self.sem(c)?;
                s.iter().any(|x| matches!(x.as_str(), "footnote" | "endnote" | "rearnote" | "note" | "footnotes" | "endnotes" | "rearnotes"))
            } && !(self.book(wk) && self.rear_section(c)?) {
                self.flush(wk, el, &mut buf, &mut links, &mut pend, &mut runel)?;
                self.notes(wk, c)?;
            } else if chrome_role(tg).is_some() && !(tg == t::NAV && self.navdoc && !wk.in_cell) && !(self.book(wk) && self.book_box(tg, el)) && !(self.soft && tg == t::FOOTER && !self.softfoot) && !(tg == t::HEADER && self.content_header(c, el)?) && !(tg == t::ASIDE && self.content_aside(c, el)?) && !(tg == t::FOOTER && self.content_footer(c)?) {
                self.flush(wk, el, &mut buf, &mut links, &mut pend, &mut runel)?;
                let mut pcs = vec![];
                self.dom.itertext_pieces(c, &mut pcs);
                let parts: Vec<&str> = pcs.iter().map(|x| strip(x)).filter(|x| !x.is_empty()).collect();
                let txt = parts.join(" ");
                if !txt.is_empty() {
                    let t2: String = txt.chars().take(2000).collect();
                    let st = self.ir.new_node(vec![]);
                    let n = self.ir.new_node(vec![(T, vs("p")), (TEXT, vs(&t2)), (ROLE, vs(chrome_role(tg).unwrap())), (STYLE, Val::Node(st))]);
                    wk.chrome.push(n);
                }
            } else if tg == t::P && rxs::search(42, self.dom.attr(c, "style").unwrap_or(""))? && (self.flat || self.wh("msolist")) {
                self.flush(wk, el, &mut buf, &mut links, &mut pend, &mut runel)?;
                self.mso_item(wk, c)?;
            } else if is_hn(tg) {
                self.flush(wk, el, &mut buf, &mut links, &mut pend, &mut runel)?;
                let mut lk = vec![];
                let n0 = wk.blocks.len();
                if self.wh("permalink") {
                    let pas: Vec<Id> = self.dom.iter_tags(c, &[t::A]).collect();
                    for pa in pas {
                        if self.dom.attr(pa, "href").map_or(false, |h| h.starts_with('#')) {
                            let tx = self.dom.itertext(pa);
                            if !strip(&tx).is_empty() && !tx.chars().any(crate::unitab2::isalnum) {
                                self.dom.drop_tree(pa);
                            }
                        }
                    }
                }
                let it = self.inline_text(wk, c, &mut lk)?;
                let ht = it.replace('\n', " ");
                let lksum: usize = lk.iter().map(|x| clen(&x.0)).sum();
                if on && self.hh.crumbhead && lk.len() >= 2 && lksum as f64 >= 0.9 * clen(strip(&ht)) as f64 && !(self.hf.crumbcard && !self.crumb_like(c, &lk, &ht)?) {
                    self.para(wk, &ht, &lk, "paragraph", None);
                    cur = self.dom.n[c as usize].next;
                    continue;
                }
                if lk.len() == 1 && !self.book(wk) && self.hf.hlinkonly && lksum as f64 >= 0.9 * clen(strip(&ht)) as f64 && self.in_nav(c)? {
                    self.para(wk, &ht, &lk, "paragraph", None);
                    cur = self.dom.n[c as usize].next;
                    continue;
                }
                let o = (tg - t::H1 + 1) as i64;
                self.para(wk, &ht, &lk, "paragraph", Some(o));
                if wk.blocks.len() > n0 {
                    wk.heads.push((c, o));
                    wk.hidx.insert(c, n0);
                }
            } else if tg == t::DL && self.hh.dl {
                self.flush(wk, el, &mut buf, &mut links, &mut pend, &mut runel)?;
                self.dl(wk, c, list_level)?;
            } else if matches!(tg, t::UL | t::OL | t::MENU) {
                self.flush(wk, el, &mut buf, &mut links, &mut pend, &mut runel)?;
                if self.book(wk) && self.hf.epubnote && tg != t::MENU && (self.note_items(c)? || self.dom.attr(c, "data-atparser-rear").map_or(false, |v| !v.is_empty())) {
                    self.notes(wk, c)?;
                } else {
                    self.list(wk, c, list_level)?;
                }
            } else if tg == t::TABLE && self.book(wk) && self.hf.epubreflist && {
                reflist = self.numbered_table(c)?;
                reflist.is_some()
            } {
                self.flush(wk, el, &mut buf, &mut links, &mut pend, &mut runel)?;
                for (num, td) in reflist.take().unwrap_or_default() {
                    let mut lk = vec![];
                    let it = self.inline_text(wk, td, &mut lk)?;
                    let txt = strip(&it.replace('\n', " ")).to_string();
                    if !txt.is_empty() {
                        let mark = format!("{}.", num);
                        let st = self.ir.new_node(vec![]);
                        let lv = self.links_val(&lk);
                        let li = self.list_info(list_level, true, &mark);
                        let n = self.ir.new_node(vec![(T, vs("p")), (TEXT, vs(&format!("{} {}", mark, txt))), (ROLE, vs("paragraph")), (STYLE, Val::Node(st)), (LINKS, lv), (LIST, li)]);
                        wk.blocks.push(n);
                    }
                }
            } else if tg == t::TABLE && self.on() && !self.flat && !wk.in_cell && self.hc("onecell") && {
                onecell = self.stacked_cells(c)?;
                onecell.is_some()
            } {
                self.flush(wk, el, &mut buf, &mut links, &mut pend, &mut runel)?;
                for td in onecell.take().unwrap_or_default() {
                    self.walk(wk, td, list_level)?;
                }
            } else if tg == t::TABLE && self.flat && self.layout_table(c)? {
                self.flush(wk, el, &mut buf, &mut links, &mut pend, &mut runel)?;
                for td in self.own_cells(c) {
                    self.walk(wk, td, list_level)?;
                    self.flush(wk, el, &mut buf, &mut links, &mut pend, &mut runel)?;
                }
            } else if tg == t::TABLE && self.flat && self.mail_split(c)? {
                self.flush(wk, el, &mut buf, &mut links, &mut pend, &mut runel)?;
                self.mail_split_walk(wk, el, c, list_level, &mut buf, &mut links, &mut pend)?;
            } else if tg == t::TABLE && self.mt() && !wk.in_cell && self.math_table(c)?.is_some() {
                self.flush(wk, el, &mut buf, &mut links, &mut pend, &mut runel)?;
                let mut mtx = self.math_table(c)?.unwrap();
                let labs = std::mem::take(&mut self.mlabs);
                let mut labs = labs;
                if labs.len() == 1 && rxs::fullmatch(43, &labs[0])? {
                    mtx.push_str(&format!(" \\quad {}", collapse_drop(&labs[0])));
                    labs.clear();
                }
                let n = self.ir.new_node(vec![(T, vs("eq")), (sym("latex"), vs(&mtx)), (sym("display"), Val::Bool(true))]);
                wk.blocks.push(n);
                for lb in labs {
                    self.para(wk, &lb, &[], "paragraph", None);
                }
            } else if tg == t::TABLE {
                self.flush(wk, el, &mut buf, &mut links, &mut pend, &mut runel)?;
                let parts = if self.book(wk) && self.hf.epubtabsplit { self.split_spacer_table(c)? } else { vec![c] };
                for c1 in parts {
                    if let Some(tb) = self.table(wk, c1)? {
                        wk.blocks.push(tb);
                    }
                }
            } else if tg == t::FIGURE && self.wh("figplain") && self.dom.attr(c, "data-kind").is_none() && !self.dom.desc(c).any(|d| d != c && self.dom.is_el(d) && matches!(self.dom.tag_str(d), "img" | "svg" | "picture" | "video" | "audio" | "canvas" | "object" | "embed" | "iframe" | "image" | "math")) {
                self.flush(wk, el, &mut buf, &mut links, &mut pend, &mut runel)?;
                self.walk(wk, c, list_level)?;
            } else if tg == t::FIGURE {
                self.flush(wk, el, &mut buf, &mut links, &mut pend, &mut runel)?;
                self.figure(wk, c)?;
            } else if tg == t::IMG {
                self.flush(wk, el, &mut buf, &mut links, &mut pend, &mut runel)?;
                let alt = self.img_alt_title(c);
                let alt2 = if rxs::matches(20, &alt)? { String::new() } else { alt };
                let src = self.dom.attr(c, "src").map(|s| s.to_string());
                let b = self.figure_block("image", &alt2, src.as_deref());
                wk.blocks.push(b);
            } else if tg == t::FIGCAPTION {
                self.flush(wk, el, &mut buf, &mut links, &mut pend, &mut runel)?;
                let mut lk = vec![];
                let it = self.inline_text(wk, c, &mut lk)?;
                self.para(wk, &it, &lk, "caption", None);
            } else if tg == t::PRE {
                self.flush(wk, el, &mut buf, &mut links, &mut pend, &mut runel)?;
                let fenced = self.onh("prefence");
                let j = if fenced { self.pre_text(c)? } else { self.dom.itertext(c) };
                let mut txt = j.trim_matches('\n');
                if fenced {
                    txt = crate::util::rstrip(txt);
                }
                if !strip(txt).is_empty() {
                    let font = self.ir.new_node(vec![(FONT, vs("monospace"))]);
                    let mut items = vec![(T, vs("p")), (TEXT, vs(txt)), (ROLE, vs("paragraph")), (STYLE, Val::Node(font)), (PRE, Val::Bool(true))];
                    if fenced && !wk.in_cell {
                        if let Some(lg) = self.code_language(c)? {
                            items.push((sym("fence"), vs(&lg)));
                            if self.bqn != 0 {
                                items.push((sym("quoted"), Val::Int(self.bqn)));
                            }
                        }
                    }
                    let n = self.ir.new_node(items);
                    wk.blocks.push(n);
                }
            } else if tg == t::HR {
                self.flush(wk, el, &mut buf, &mut links, &mut pend, &mut runel)?;
            } else if is_block(tg) || tg == t::LI || (tg == t::HEADER && self.content_header(c, el)?) || (tg == t::ASIDE && self.content_aside(c, el)?) || (tg == t::FOOTER && self.content_footer(c)?) || (tg == t::NAV && self.navdoc && !wk.in_cell) || (self.book(wk) && self.book_box(tg, el)) {
                self.flush(wk, el, &mut buf, &mut links, &mut pend, &mut runel)?;
                if tg == t::BLOCKQUOTE && self.flat {
                    self.bqd += 1;
                }
                if tg == t::BLOCKQUOTE {
                    self.bqn += 1;
                }
                let r = self.walk(wk, c, list_level);
                if tg == t::BLOCKQUOTE && self.flat {
                    self.bqd -= 1;
                }
                if tg == t::BLOCKQUOTE {
                    self.bqn -= 1;
                }
                r?;
            } else if !self.flat && self.wraps_blocks(c) {
                self.flush(wk, el, &mut buf, &mut links, &mut pend, &mut runel)?;
                self.walk(wk, c, list_level)?;
            } else if tg == t::BR && self.hf.htmlbr {
                buf.push(BRMARK.to_string());
            } else {
                let mut lk = vec![];
                runel.push(c);
                let mdisp = self.mt() && self.dom.tag_str(c).rsplit(':').next() == Some("math") && self.dom.attr(c, "display").map_or(false, |v| v.to_lowercase() == "block") && !wk.in_cell;
                if mdisp {
                    self.flush(wk, el, &mut buf, &mut links, &mut pend, &mut runel)?;
                }
                self.msent = self.mt();
                let sr = self.inline_text(wk, c, &mut lk);
                self.msent = false;
                let s = sr?;
                let mut s = s;
                let mailbr = self.hc("mailbr");
                if self.flat && !wk.in_cell && s.contains('\n') && (self.hf.emlbrlist || mailbr) {
                    self.brm = true;
                    let mut lk2 = vec![];
                    let r2 = self.inline_text(wk, c, &mut lk2);
                    self.brm = false;
                    let s2 = r2?;
                    if mailbr {
                        s = s2;
                        lk = lk2.into_iter().map(|x| (strip(&x.0.replace(BRMARK, " ")).to_string(), x.1)).collect();
                    } else if !self.bullet_runs(&split_brmark(&s2))?.is_empty() {
                        s = s2;
                        lk = lk2;
                    }
                }
                if !s.is_empty() && self.hf.inlsp {
                    let raw = self.dom.itertext(c);
                    let lead = raw.chars().next().map_or(false, is_space);
                    let mut tail_sp = raw.chars().next_back().map_or(false, is_space);
                    if !tail_sp && self.book(wk) && self.hf.epublabel && tg == t::SPAN && self.dom.tail(c).chars().next().map_or(false, |x| !is_space(x)) && rxs::matches(21, strip(&raw))? {
                        tail_sp = true;
                    }
                    let prefix = if lead && buf.last().map_or(false, |b| !(b.ends_with(' ') || b.ends_with('\n'))) { " " } else { "" };
                    buf.push(format!("{}{}{}", prefix, s, if tail_sp { " " } else { "" }));
                    links.extend(lk);
                } else if !s.is_empty() {
                    let prefix = if buf.last().map_or(false, |b| !(b.ends_with(' ') || b.ends_with('\n'))) { " " } else { "" };
                    buf.push(format!("{}{} ", prefix, s));
                    links.extend(lk);
                }
                if mdisp {
                    self.flush(wk, el, &mut buf, &mut links, &mut pend, &mut runel)?;
                }
                let imgs: Vec<Id> = self.dom.iter_tags(c, &[t::IMG]).collect();
                for im in imgs {
                    let alt = strip(self.dom.attr(im, "alt").unwrap_or("")).to_string();
                    let alt2 = if rxs::matches(20, &alt)? { String::new() } else { alt };
                    let src = self.dom.attr(im, "src").map(|s| s.to_string());
                    let b = self.figure_block("image", &alt2, src.as_deref());
                    pend.push(b);
                }
                if !pend.is_empty() && s.is_empty() {
                    self.flush(wk, el, &mut buf, &mut links, &mut pend, &mut runel)?;
                }
            }
            let tl = self.dom.tail(c).to_string();
            if !strip(&tl).is_empty() {
                buf.push(tl);
            } else if !tl.is_empty() && !buf.is_empty() && self.hf.inlsp {
                buf.push(" ".to_string());
            }
            cur = self.dom.n[c as usize].next;
        }
        self.flush(wk, el, &mut buf, &mut links, &mut pend, &mut runel)?;
        Ok(())
    }
    fn img_alt_title(&self, c: Id) -> String {
        let a = self.dom.attr(c, "alt").unwrap_or("");
        let v = if !a.is_empty() { a } else { self.dom.attr(c, "title").unwrap_or("") };
        strip(v).to_string()
    }
    fn figure(&mut self, wk: &mut Wk, c: Id) -> R<()> {
        let imgs: Vec<Id> = self.dom.iter_tags(c, &[t::IMG]).collect();
        let cap = self.dom.kids(c).find(|&k| self.dom.is_el(k) && self.tg(k) == t::FIGCAPTION);
        let alt0: String = imgs.first().map(|&i| self.dom.attr(i, "alt").unwrap_or("").to_string()).unwrap_or_default();
        let figcapp = !imgs.is_empty() && cap.is_some() && self.wh("figcapp");
        let alt = if !alt0.is_empty() {
            alt0
        } else if figcapp {
            String::new()
        } else {
            let a1 = match cap {
                Some(cp) => self.dom.itertext(cp),
                None => String::new(),
            };
            if !a1.is_empty() {
                a1
            } else {
                let mut p = vec![];
                self.dom.itertext_pieces(c, &mut p);
                let v: Vec<&str> = p.iter().map(|x| strip(x)).filter(|x| !x.is_empty()).collect();
                v.join(" ")
            }
        };
        let kind = match self.dom.attr(c, "data-kind") {
            Some(k) if !k.is_empty() => k.to_string(),
            _ => "image".to_string(),
        };
        let src = imgs.first().and_then(|&i| self.dom.attr(i, "src").map(|s| s.to_string()));
        let b = self.figure_block(&kind, strip(&alt), src.as_deref());
        wk.blocks.push(b);
        let tbs: Vec<Id> = self.dom.desc(c).filter(|&x| self.dom.is_el(x) && self.tg(x) == t::TABLE).collect();
        for tb in tbs {
            if let Some(t2) = self.table(wk, tb)? {
                wk.blocks.push(t2);
            }
        }
        if let (Some(cp), false) = (cap, imgs.is_empty()) {
            let noalt = strip(self.dom.attr(imgs[0], "alt").unwrap_or("")).is_empty();
            if (figcapp && noalt) || (!noalt && self.wh("figcap")) {
                let mut lk = vec![];
                let ct = self.inline_text(wk, cp, &mut lk)?;
                if !ct.is_empty() && !strip(&ct).is_empty() {
                    self.para(wk, strip(&ct), &lk, "caption", None);
                }
            }
        }
        Ok(())
    }

    fn dl(&mut self, wk: &mut Wk, el: Id, level: i64) -> R<()> {
        let kids: Vec<Id> = self.dom.kids(el).collect();
        for c in kids {
            if !self.dom.is_el(c) {
                continue;
            }
            let tg = self.tg(c);
            if is_drop(tg) || self.hidden(c)? {
                continue;
            }
            if tg == t::DIV {
                self.dl(wk, c, level)?;
            } else if tg == t::DT {
                let mut lk = vec![];
                let it = self.inline_text(wk, c, &mut lk)?;
                let txt = it.replace('\n', " ");
                if strip(&txt).is_empty() {
                    continue;
                }
                if (!self.flat || self.wh("maildtplain")) && (self.on() || self.flat || self.book(wk) && self.hc("epubdtplain")) && self.hf.dtplain && self.kv_label_new(c, &txt)? {
                    self.para(wk, &txt, &lk, "paragraph", None);
                    if self.on() {
                        if let Some(&b) = wk.blocks.last() {
                            self.terms.insert(b);
                        }
                    }
                    continue;
                }
                if self.book(wk) && self.hf.epubdt {
                    let (tt, lkn) = self.node_text_len(c);
                    if tt > 0 && lkn as f64 >= 0.5 * tt as f64 && clen(strip(&txt)) <= 120 {
                        self.para(wk, &txt, &lk, "paragraph", None);
                        continue;
                    }
                }
                let anc: Vec<Id> = self.dom.ancestors(c).collect();
                let book = self.book(wk) && self.hf.epubdt;
                let peer = if !book && self.onh("dtpeer") { self.dom.par(c) } else { None };
                let ph = wk.heads.iter().rev().find(|(h, _)| self.dom.par(*h).map_or(false, |p| anc.contains(&p)) && !(peer.is_some() && self.tg(*h) == t::DT && self.dom.par(*h) == peer) && !(book && self.dom.par(*h) == self.dom.par(c))).copied();
                let mut par = ph.map(|x| x.1);
                if par.is_none() {
                    par = Some(wk.heads.iter().map(|x| x.1).min().unwrap_or(0));
                }
                let mut lv = (par.unwrap() + 1).min(6);
                if let Some((h, hl)) = ph {
                    if self.hf.dtsib {
                        if let Some(&i) = wk.hidx.get(&h) {
                            if i > 0 && self.ir.get(wk.blocks[i - 1], OUTLINE).map_or(false, |v| matches!(v, Val::Int(x) if *x == hl - 1)) {
                                lv = hl;
                            }
                        }
                    }
                }
                let n0 = wk.blocks.len();
                self.para(wk, &txt, &lk, "paragraph", Some(lv));
                if wk.blocks.len() > n0 {
                    wk.heads.push((c, lv));
                }
            } else if tg == t::DD {
                let (tot, lkn) = self.node_text_len(c);
                if tot > 0 && lkn as f64 >= 0.5 * tot as f64 {
                    let mut ks: Vec<Id> = vec![];
                    for k in self.dom.kids(c).collect::<Vec<_>>() {
                        if self.dom.is_el(k) && matches!(self.tg(k), t::P | t::DIV | t::LI) && !self.hidden(k)? {
                            ks.push(k);
                        }
                    }
                    if ks.is_empty() {
                        ks.push(c);
                    }
                    for it in ks {
                        let mut lk = vec![];
                        let s = self.inline_text(wk, it, &mut lk)?;
                        let txt = s.replace('\n', " ");
                        if !strip(&txt).is_empty() {
                            self.list_item(wk, &txt, &lk, level, false, "\u{2022}");
                        }
                    }
                } else {
                    self.walk(wk, c, level)?;
                }
            } else {
                self.walk(wk, c, level)?;
            }
        }
        Ok(())
    }
    pub(super) fn own_table(&self, tr: Id) -> Option<Id> {
        let mut p = self.dom.par(tr);
        while let Some(x) = p {
            if self.dom.is_el(x) && self.tg(x) == t::TABLE {
                return Some(x);
            }
            p = self.dom.par(x);
        }
        None
    }
    pub fn table(&mut self, wk: &mut Wk, tbl: Id) -> R<Option<NId>> {
        if self.on() && !self.flat && self.hf.htmlmobdup {
            self.drop_mobdup(tbl)?;
        }
        let rows: Vec<Id> = self.dom.iter_tags(tbl, &[t::TR]).filter(|&tr| self.own_table(tr) == Some(tbl)).collect();
        let mut grid: Vec<Vec<Cell>> = vec![];
        let mut occ: std::collections::HashSet<(i64, i64)> = std::collections::HashSet::new();
        let nrows = rows.len() as i64;
        for (r, &tr) in rows.iter().enumerate() {
            let r = r as i64;
            let mut c: i64 = 0;
            let mut row: Vec<Cell> = vec![];
            let kids: Vec<Id> = self.dom.kids(tr).collect();
            for td in kids {
                if !self.dom.is_el(td) || !matches!(self.tg(td), t::TD | t::TH) {
                    continue;
                }
                while occ.contains(&(r, c)) {
                    c += 1;
                }
                let rsv = self.dom.attr(td, "rowspan").unwrap_or("1");
                let csv = self.dom.attr(td, "colspan").unwrap_or("1");
                let rsv = if rsv.is_empty() { "1" } else { rsv };
                let csv = if csv.is_empty() { "1" } else { csv };
                let (mut rs, mut cs) = match (crate::util::py_int(rsv)?, crate::util::py_int(csv)?) {
                    (Some(a), Some(b)) => (a.max(1), b.max(1)),
                    _ => (1, 1),
                };
                if cs > 100000 || rs > 100000 {
                    bail!("html: huge span");
                }
                rs = rs.min(nrows - r);
                let mut w2 = Wk::default();
                w2.in_cell = true;
                let saved = (self.bqn, self.bqd, self.inwalk);
                self.bqn = 0;
                self.inwalk = false;
                let r2 = self.walk(&mut w2, td, 0);
                (self.bqn, self.bqd, self.inwalk) = saved;
                r2?;
                let hrow = {
                    let mut h = self.hidden(tr)?;
                    if !h {
                        if let Some(p) = self.dom.par(tr) {
                            if p != tbl && self.hidden(p)? {
                                h = true;
                            }
                        }
                    }
                    h
                };
                row.push(Cell { r, c, rs, cs, header: self.tg(td) == t::TH, kids: w2.blocks, hrow });
                for a in 0..rs {
                    for b in 0..cs {
                        occ.insert((r + a, c + b));
                    }
                }
                c += cs;
            }
            grid.push(row);
        }
        if !grid.iter().any(|r| !r.is_empty()) {
            return Ok(None);
        }
        if self.on() && !self.flat && self.hh.emptyrow {
            grid = self.drop_empty_rows(grid);
            if !grid.iter().any(|r| !r.is_empty()) {
                return Ok(None);
            }
        }
        if self.on() && !self.flat && self.hh.emptycol {
            grid = self.drop_empty_cols(grid);
        }
        let mut cap = self.dom.kids(tbl).find(|&k| self.dom.is_el(k) && self.tg(k) == t::CAPTION);
        if let Some(cp) = cap {
            if self.on() && !self.flat && self.hh.capvis {
                let same = match wk.blocks.last() {
                    Some(&b) if self.blk_t(b) == "p" => {
                        let a: String = self.blk_text(b).chars().filter(|&c| is_word(c)).collect();
                        let bb: String = self.dom.itertext(cp).chars().filter(|&c| is_word(c)).collect();
                        py_lower(&a)? == py_lower(&bb)?
                    }
                    _ => false,
                };
                if self.hidden(cp)? || self.cap_hidden_style(cp)? || same {
                    cap = None;
                }
            }
        }
        let ncols = grid.iter().flat_map(|g| g.iter().map(|x| x.c + x.cs)).max().unwrap_or(0);
        let mut rows_v: Vec<Val> = vec![];
        for g in grid {
            let mut cells: Vec<Val> = vec![];
            for cell in g {
                let kids = self.ir.node_list(&cell.kids);
                let mut items = vec![(R, Val::Int(cell.r)), (C, Val::Int(cell.c)), (RS, Val::Int(cell.rs)), (CS, Val::Int(cell.cs)), (HEADER, Val::Bool(cell.header)), (KIDS, Val::List(kids))];
                if cell.hrow {
                    items.push((HROW, Val::Bool(true)));
                }
                cells.push(Val::Node(self.ir.new_node(items)));
            }
            rows_v.push(Val::List(self.ir.new_list(cells)));
        }
        let rl = self.ir.new_list(rows_v);
        let mut items = vec![(T, vs("table")), (ROWS, Val::List(rl)), (NCOLS, Val::Int(ncols)), (KIND, vs("html"))];
        if let Some(cp) = cap {
            let j = self.dom.itertext(cp);
            if !strip(&j).is_empty() {
                let text = norm_ws(&j);
                let cn = self.ir.new_node(vec![(TEXT, vs(&text)), (sym("side"), vs("TOP"))]);
                items.push((CAPTION, Val::Node(cn)));
            }
        }
        if self.wh("ruledtab") && self.ruled(tbl)? {
            items.push((sym("ruled"), Val::Bool(true)));
        }
        Ok(Some(self.ir.new_node(items)))
    }
    fn cap_hidden_style(&self, cap: Id) -> R<bool> {
        let st = py_lower(&self.dom.attr(cap, "style").unwrap_or("").replace(' ', ""))?;
        Ok(st.contains("display:none") || st.contains("visibility:hidden") || st.contains("font-size:0") || st.contains("clip:rect") || st.contains("text-indent:-"))
    }
    fn cell_empty(&self, cell: &Cell) -> bool {
        !cell.kids.iter().any(|&k| {
            let t0 = self.blk_t(k);
            (t0 == "p" && !strip(self.blk_text(k)).is_empty()) || t0 == "figure" || t0 == "table"
        })
    }
    fn drop_empty_rows(&self, grid: Vec<Vec<Cell>>) -> Vec<Vec<Cell>> {
        let n = grid.len();
        let mut spanned = vec![false; n];
        for g in &grid {
            for c in &g.iter().collect::<Vec<_>>() {
                let lo = (c.r + 1).max(0);
                let hi = (c.r + c.rs).min(n as i64);
                let mut x = lo;
                while x < hi {
                    spanned[x as usize] = true;
                    x += 1;
                }
            }
        }
        let mut keep_idx: Vec<usize> = vec![];
        for (ri, row) in grid.iter().enumerate() {
            if !row.is_empty() && row.iter().all(|c| self.cell_empty(c) && c.rs == 1) && !spanned[ri] {
                continue;
            }
            keep_idx.push(ri);
        }
        if keep_idx.len() == n || keep_idx.len() < 2 {
            return grid;
        }
        let mut new: Vec<Vec<Cell>> = vec![];
        let mut gi = grid.into_iter().enumerate();
        let mut ki = keep_idx.into_iter().peekable();
        while let Some((i, row)) = gi.next() {
            if ki.peek() == Some(&i) {
                ki.next();
                let nr = new.len() as i64;
                let mut row = row;
                for c in row.iter_mut() {
                    c.r = nr;
                }
                new.push(row);
            }
        }
        new
    }
    fn drop_empty_cols(&self, grid: Vec<Vec<Cell>>) -> Vec<Vec<Cell>> {
        if grid.len() < 3 {
            return grid;
        }
        let ncol = grid.iter().flat_map(|g| g.iter().map(|c| c.c + c.cs)).max().unwrap_or(0);
        let mut drop: Vec<i64> = vec![];
        for ci in 0..ncol {
            let col: Vec<&Cell> = grid.iter().flat_map(|g| g.iter()).filter(|c| c.c <= ci && ci < c.c + c.cs).collect();
            if col.len() == grid.len() && col.iter().all(|c| c.c == ci && c.cs == 1 && c.rs == 1 && self.cell_empty(c)) {
                drop.push(ci);
            }
        }
        if drop.is_empty() || ncol - (drop.len() as i64) < 2 {
            return grid;
        }
        let mut new = vec![];
        for g in grid {
            let mut row = vec![];
            for mut c in g {
                if drop.contains(&c.c) {
                    continue;
                }
                let sh = drop.iter().filter(|&&d| d < c.c).count() as i64;
                c.c -= sh;
                row.push(c);
            }
            new.push(row);
        }
        new
    }
    fn drop_mobdup(&mut self, tbl: Id) -> R<()> {
        let trs: Vec<Id> = self.dom.iter_tags(tbl, &[t::TR]).collect();
        for tr in trs {
            let tds: Vec<Id> = self.dom.kids(tr).filter(|&c| self.dom.is_el(c) && matches!(self.tg(c), t::TD | t::TH)).collect();
            if tds.len() < 3 {
                continue;
            }
            for &td in &tds {
                let xs: Vec<Id> = self.dom.iter_tags(td, &[t::DIV, t::SPAN, t::P, t::UL]).collect();
                for x in xs {
                    if self.dom.par(x).is_none() || !rxs::search(49, self.cls(x))? {
                        continue;
                    }
                    let mut others: Vec<String> = vec![];
                    for &o in &tds {
                        if o != td {
                            let s = py_lower(&drop_ws(&self.dom.itertext(o)))?;
                            if !s.is_empty() && !others.contains(&s) {
                                others.push(s);
                            }
                        }
                    }
                    let mut pcs = vec![];
                    self.dom.itertext_pieces(x, &mut pcs);
                    let joined: Vec<&str> = pcs.iter().map(|t| strip(t)).filter(|t| !t.is_empty()).collect();
                    let joined = joined.join("|");
                    let mut parts: Vec<String> = vec![];
                    for p in joined.split(|c| c == '|' || c == '\n') {
                        let p2 = py_lower(&drop_ws(p))?;
                        if !p2.is_empty() && !p2.chars().all(|c| !is_word(c)) {
                            parts.push(p2);
                        }
                    }
                    if parts.len() < 2 {
                        continue;
                    }
                    let hit = parts.iter().filter(|p| others.contains(p) || others.iter().any(|o| p.ends_with(o.as_str()) && !o.is_empty())).count();
                    if hit >= 2 && hit as f64 >= 0.6 * parts.len() as f64 {
                        self.dom.drop_tree(x);
                    }
                }
            }
        }
        Ok(())
    }
}

impl Rd {
    fn style_of_run(&mut self, el: Id, run: &[Id], tot: usize) -> R<Css> {
        if !self.hf.epubspan {
            return self.style_of(el);
        }
        let face = |x: Id, d: &super::dom::Dom| matches!(d.tag(x), t::SPAN | t::B | t::STRONG);
        let mut spans: Vec<Id> = vec![];
        for &rc in run {
            if !self.dom.is_el(rc) {
                continue;
            }
            if face(rc, &self.dom) {
                spans.push(rc);
            }
            spans.extend(self.dom.iter(rc).filter(|&x| x != rc && face(x, &self.dom)));
        }
        spans.truncate(24);
        let tot = tot.max(1);
        let mut grp: Vec<(u8, f64, usize)> = vec![];
        let mut seen: Vec<Id> = vec![];
        for &x in &spans {
            if self.dom.ancestors(x).any(|a| seen.contains(&a)) {
                continue;
            }
            seen.push(x);
            let s1 = self.own_style(x)?;
            let n = len_nows(&self.dom.itertext(x));
            for (a, v) in [(0u8, s1.size), (1u8, s1.bold.map(|b| b as u8 as f64))] {
                if let Some(v) = v {
                    match grp.iter_mut().find(|g| g.0 == a && g.1 == v) {
                        Some(g) => g.2 += n,
                        None => grp.push((a, v, n)),
                    }
                }
            }
        }
        let mut ok: Vec<(u8, f64)> = vec![];
        for a in 0u8..2 {
            let mut best: Option<(usize, f64)> = None;
            for &(aa, v, n) in &grp {
                if aa == a && best.map_or(true, |b| n > b.0) {
                    best = Some((n, v));
                }
            }
            if let Some((n, v)) = best {
                if n as f64 >= (if a == 1 { 0.5 } else { 0.25 }) * tot as f64 {
                    ok.push((a, v));
                }
            }
        }
        let mut st = Css::default();
        let mut list = vec![el];
        list.extend(spans);
        for e in list {
            if !self.dom.is_el(e) {
                continue;
            }
            let s1 = self.own_style(e)?;
            if e != el {
                if s1.size.map_or(false, |v| ok.contains(&(0, v))) {
                    st.size = s1.size;
                }
                if s1.bold.map_or(false, |v| ok.contains(&(1, v as u8 as f64))) {
                    st.bold = s1.bold;
                }
                if s1.indent.is_some() {
                    st.indent = s1.indent;
                }
                if s1.mleft.is_some() {
                    st.mleft = s1.mleft;
                }
            } else {
                st.update(&s1);
            }
            if matches!(self.tg(e), t::B | t::STRONG) && len_nows(&self.dom.itertext(e)) as f64 >= 0.8 * tot as f64 {
                st.bold = Some(true);
            }
        }
        Ok(st)
    }
    fn bare_label(&mut self, el: Id, b: NId, st: &Css, runel: &[Id]) -> R<()> {
        let size = st.size.unwrap_or(0.0);
        if !(size == 0.0 || self.hf.epubbare2 && size > 12.5) || st.bold == Some(true) {
            return Ok(());
        }
        let text = self.blk_text(b).to_string();
        if !matches!(self.tg(el), t::DIV | t::SECTION | t::ARTICLE | t::BODY | t::MAIN) || clen(&text) > 80 {
            return Ok(());
        }
        if !runel.iter().all(|&rc| self.dom.is_el(rc) && self.tg(rc) == t::SPAN && !self.cls(rc).is_empty()) || rxs::search(36, &text)? {
            return Ok(());
        }
        let mut nx = self.dom.next_sib(*runel.last().unwrap());
        while let Some(x) = nx {
            if self.dom.is_el(x) {
                break;
            }
            nx = self.dom.next_sib(x);
        }
        if let Some(x) = nx {
            if matches!(self.dom.tag_str(x), "p" | "div" | "ul" | "ol" | "table" | "blockquote") && !strip(&self.dom.itertext(x)).is_empty() && !(self.dom.prev_sib(runel[0]).is_none() && !strip(self.dom.text(el)).is_empty()) {
                let sn = self.ir.new_node(vec![(SIZE, Val::Float(st.size.unwrap_or(12.0))), (BOLD, Val::Bool(true))]);
                self.ir.set(b, STYLE, Val::Node(sn));
            }
        }
        Ok(())
    }
    fn toc_link(&mut self, b: NId, runel: &[Id]) -> R<()> {
        let mut lt = 0;
        for &rc in runel {
            let links: Vec<Id> = if self.dom.tag_str(rc) == "a" { vec![rc] } else { self.dom.iter(rc).filter(|&x| x != rc && self.dom.is_el(x) && self.dom.tag_str(x) == "a").collect() };
            for a in links {
                let hr = py_lower(strip(self.dom.attr(a, "href").unwrap_or("")))?;
                if !hr.is_empty() && !rxs::matches(37, &hr)? {
                    lt += len_nows(&self.dom.itertext(a));
                }
            }
        }
        if lt > 0 && lt as f64 >= 0.9 * len_nows(self.blk_text(b)) as f64 {
            self.ir.set(b, sym("_toclink"), Val::Bool(true));
        }
        Ok(())
    }
    pub(crate) fn book(&self, wk: &Wk) -> bool {
        self.epub && !wk.in_cell
    }
    fn book_box(&self, tg: u16, el: Id) -> bool {
        matches!(tg, t::HEADER | t::FOOTER) && self.dom.tag(el) != t::BODY && self.hc("epubsect")
    }
    fn rear_section(&mut self, c: Id) -> R<bool> {
        if !(self.hf.epubnotes && matches!(self.tg(c), t::SECTION | t::DIV)) {
            return Ok(false);
        }
        if self.sem(c)?.iter().any(|x| matches!(x.as_str(), "footnote" | "endnote" | "rearnote" | "note")) || !self.dom.desc(c).any(|x| x != c && self.dom.is_el(x) && is_hn(self.tg(x))) {
            return Ok(false);
        }
        let lists: Vec<Id> = self.dom.iter_tags(c, &[t::OL, t::UL]).collect();
        for l in lists {
            self.dom.set_attr(l, "data-atparser-rear", "1");
        }
        Ok(true)
    }
    fn note_items(&mut self, lst: Id) -> R<bool> {
        let lis: Vec<Id> = self.dom.kids(lst).filter(|&x| self.dom.is_el(x) && self.tg(x) == t::LI).collect();
        let mut n = 0;
        for &x in &lis {
            if self.sem(x)?.iter().any(|x| matches!(x.as_str(), "footnote" | "endnote" | "rearnote" | "note")) {
                n += 1;
            }
        }
        Ok(!lis.is_empty() && n * 2 >= lis.len())
    }
    fn table_rows(&self, tbl: Id) -> Vec<Id> {
        self.dom.iter_tags(tbl, &[t::TR]).filter(|&tr| self.own_table(tr) == Some(tbl)).collect()
    }
    fn cell_kids(&self, tr: Id) -> Vec<Id> {
        self.dom.kids(tr).filter(|&x| self.dom.is_el(x) && matches!(self.tg(x), t::TD | t::TH)).collect()
    }
    fn numbered_table(&mut self, tbl: Id) -> R<Option<Vec<(i64, Id)>>> {
        let mut out: Vec<(i64, Id)> = vec![];
        for tr in self.table_rows(tbl) {
            let cells = self.cell_kids(tr);
            let txt: Vec<String> = cells.iter().map(|&td| strip(&self.dom.itertext(td)).to_string()).collect();
            if txt.iter().all(|x| x.is_empty()) {
                continue;
            }
            if cells.len() != 2 || self.tg(cells[0]) == t::TH || self.tg(cells[1]) == t::TH {
                return Ok(None);
            }
            let m = match rxs::match_g(22, &txt[0])? {
                Some(m) if !txt[1].is_empty() => m,
                _ => return Ok(None),
            };
            if self.dom.desc(cells[1]).any(|x| x != cells[1] && self.dom.is_el(x) && matches!(self.tg(x), t::TABLE | t::UL | t::OL)) {
                return Ok(None);
            }
            let num = match crate::util::py_int(m.0[1].as_deref().unwrap_or(""))? {
                Some(v) => v,
                None => bail!("epub: entry number"),
            };
            out.push((num, cells[1]));
        }
        let least = if self.hf.epubnum1 { 1 } else { 2 };
        if out.len() < least || out.windows(2).any(|w| w[1].0 <= w[0].0) {
            return Ok(None);
        }
        Ok(Some(out))
    }
    fn split_spacer_table(&mut self, tbl: Id) -> R<Vec<Id>> {
        let trs = self.table_rows(tbl);
        let n = trs.len();
        if n < 5 {
            return Ok(vec![tbl]);
        }
        let empty = |rd: &Rd, tr: Id| {
            let cs = rd.cell_kids(tr);
            !cs.is_empty()
                && cs.iter().all(|&td| {
                    let x = rd.dom.itertext(td).replace('\u{a0}', "").replace('\u{3000}', "");
                    strip(&x).is_empty() && !rd.dom.desc(td).any(|d| d != td && rd.dom.is_el(d) && matches!(rd.tg(d), t::IMG | t::TABLE))
                })
        };
        let all_th = |rd: &Rd, tr: Id| {
            let cs = rd.cell_kids(tr);
            cs.len() >= 2 && cs.iter().all(|&td| rd.tg(td) == t::TH)
        };
        let mut reach = vec![0usize; n];
        for i in 0..n {
            let mut out = i;
            for td in self.cell_kids(trs[i]) {
                let v = self.dom.attr(td, "rowspan").unwrap_or("1");
                let v = if strip(v).is_empty() { "1" } else { strip(v) };
                match crate::util::py_int(v)? {
                    Some(v) => {
                        let r = (i as i64).saturating_add(v).saturating_sub(1);
                        if r > out as i64 {
                            out = (r as usize).min(n + 1);
                        }
                    }
                    None => {
                        out = n;
                        break;
                    }
                }
            }
            reach[i] = out;
        }
        let cuts: Vec<usize> = (2..n - 1).filter(|&i| empty(self, trs[i]) && all_th(self, trs[i + 1]) && reach[..=i].iter().all(|&r| r <= i)).collect();
        if cuts.is_empty() {
            return Ok(vec![tbl]);
        }
        let mut out = vec![];
        let mut a = 0;
        for (k, b) in cuts.iter().copied().chain([n]).enumerate() {
            if b - a < 2 {
                return Ok(vec![tbl]);
            }
            let nt = self.dom.new_el(t::TABLE, self.dom.n[tbl as usize].attrs.clone());
            if k == 0 {
                let caps: Vec<Id> = self.dom.kids(tbl).filter(|&x| self.dom.is_el(x) && self.dom.tag_str(x) == "caption").collect();
                for ch in caps {
                    let cp = self.dom.deepcopy(ch);
                    self.dom.append(nt, cp);
                }
            }
            for &tr in &trs[a..b] {
                let cp = self.dom.deepcopy(tr);
                self.dom.append(nt, cp);
            }
            out.push(nt);
            a = b + 1;
        }
        Ok(out)
    }
}

pub fn split_brmark(s: &str) -> Vec<String> {
    let mut out = vec![];
    let mut rest = s;
    while let Some(p) = rest.find(BRMARK) {
        out.push(rest[..p].trim_end_matches(is_space).to_string());
        rest = rest[p + BRMARK.len()..].trim_start_matches(is_space);
    }
    out.push(rest.to_string());
    out
}
pub fn numfmt(n: i64, f: &str) -> String {
    fn roman(mut n: i64) -> String {
        let vals = [(1000, "M"), (900, "CM"), (500, "D"), (400, "CD"), (100, "C"), (90, "XC"), (50, "L"), (40, "XL"), (10, "X"), (9, "IX"), (5, "V"), (4, "IV"), (1, "I")];
        let mut s = String::new();
        for (v, r) in vals {
            while n >= v {
                s.push_str(r);
                n -= v;
            }
        }
        s
    }
    fn latin(mut n: i64, upper: bool) -> String {
        let mut s = String::new();
        while n > 0 {
            n -= 1;
            let c = (b'A' + (n % 26) as u8) as char;
            s.insert(0, c);
            n /= 26;
        }
        if upper {
            s
        } else {
            s.to_ascii_lowercase()
        }
    }
    match f {
        "ROMAN_CAPITAL" => roman(n),
        "ROMAN_SMALL" => roman(n).to_ascii_lowercase(),
        "LATIN_CAPITAL" => latin(n, true),
        "LATIN_SMALL" => latin(n, false),
        _ => n.to_string(),
    }
}

impl Rd {
    pub fn own_cells(&self, tbl: Id) -> Vec<Id> {
        let mut out = vec![];
        for tr in self.dom.iter_tags(tbl, &[t::TR]) {
            if self.own_table(tr) == Some(tbl) {
                out.extend(self.dom.kids(tr).filter(|&c| self.dom.is_el(c) && matches!(self.tg(c), t::TD | t::TH)));
            }
        }
        out
    }
    fn span_n(&self, td: Id) -> Option<i64> {
        let v = self.dom.attr(td, "colspan").unwrap_or("1");
        let v = if v.is_empty() { "1" } else { v };
        if v.is_ascii() && v.bytes().all(|c| c.is_ascii_digit()) { v.parse::<i64>().ok().or(Some(i64::MAX)) } else { None }
    }
    pub fn layout_table(&mut self, tbl: Id) -> R<bool> {
        let cells = self.own_cells(tbl);
        if cells.is_empty() {
            return Ok(true);
        }
        let mut rows: Vec<Id> = vec![];
        for &td in &cells {
            let p = self.dom.par(td).unwrap();
            if !rows.contains(&p) {
                rows.push(p);
            }
        }
        let mut ncols: i64 = 0;
        for tr in self.dom.iter_tags(tbl, &[t::TR]) {
            let mut sum = 0i64;
            for td in self.dom.kids(tr).filter(|&c| self.dom.is_el(c) && matches!(self.tg(c), t::TD | t::TH)) {
                let raw = self.dom.attr(td, "colspan").unwrap_or("1");
                let raw = if raw.is_empty() { "1" } else { raw };
                sum += if crate::util::isdigit(raw)? {
                    if raw.is_ascii() {
                        raw.parse::<i64>().unwrap_or(i64::MAX / 8).max(1)
                    } else {
                        crate::util::py_int(raw)?.ok_or_else(|| crate::util::Bail("html: colspan int".into()))?.max(1)
                    }
                } else {
                    1
                };
            }
            ncols = ncols.max(sum);
        }
        let nested = cells.iter().filter(|&&td| self.dom.find_desc(td, t::TABLE).is_some()).count();
        if nested > 0 && nested as f64 >= 0.34 * cells.len() as f64 {
            return Ok(true);
        }
        let own_text = |td: Id| -> String {
            let n = self.dom.ancestors(td).filter(|&a| self.tg(a) == t::TABLE).count();
            let mut out = String::new();
            let mut stack: Vec<(Id, usize)> = vec![];
            let _ = &mut stack;
            self.own_text_rec(td, n, &mut out, true);
            out
        };
        let full = cells.iter().filter(|&&td| !strip(&own_text(td)).is_empty()).count();
        if cells.len() >= 3 && full * 2 < cells.len() && (nested > 0 || cells.iter().any(|&td| self.dom.find_desc(td, t::IMG).is_some())) {
            return Ok(true);
        }
        if ncols >= 2 && rows.len() >= 2 && self.wh("griddata") {
            let b = self.dom.attr(tbl, "border").unwrap_or("");
            let b = strip(if b.is_empty() { "0" } else { b });
            if crate::util::isdigit(b)? && !b.is_ascii() {
                crate::bail!("html: border non-ascii digit");
            }
            if crate::util::isdigit(b)? && b.chars().any(|c| c != '0') {
                return Ok(false);
            }
        }
        if full >= 2 && self.wh("ruledtab") && self.ruled(tbl)? {
            return Ok(false);
        }
        for &td in &cells {
            if self.dom.find_desc(td, t::UL).is_some() || self.dom.find_desc(td, t::OL).is_some() || self.dom.find_desc(td, t::HR).is_some() || HN.iter().any(|&h| self.dom.find_desc(td, h).is_some()) {
                return Ok(true);
            }
        }
        Ok(rows.len() == 1 || ncols == 1)
    }
    fn own_text_rec(&self, e: Id, n: usize, out: &mut String, top: bool) {
        let cnt = |x: Id| -> usize { self.dom.ancestors(x).filter(|&a| self.tg(a) == t::TABLE).count() + if self.tg(x) == t::TABLE { 1 } else { 0 } };
        let _ = top;
        if self.dom.is_el(e) && cnt(e) == n && !self.dom.text(e).is_empty() {
            out.push_str(self.dom.text(e));
        }
        for c in self.dom.kids(e) {
            if self.dom.is_el(c) {
                self.own_text_rec(c, n, out, false);
            }
            if cnt(e) == n && !self.dom.tail(c).is_empty() {
                out.push_str(self.dom.tail(c));
            }
        }
    }
    pub fn mail_split(&mut self, tbl: Id) -> R<bool> {
        if !self.hf.mailsplit {
            return Ok(false);
        }
        let (mut full, mut multi) = (0, 0);
        let mut first: Option<bool> = None;
        for tr in self.dom.iter_tags(tbl, &[t::TR]) {
            if self.own_table(tr) != Some(tbl) {
                continue;
            }
            let tds: Vec<Id> = self.dom.kids(tr).filter(|&c| self.dom.is_el(c) && matches!(self.tg(c), t::TD | t::TH)).collect();
            if tds.is_empty() {
                continue;
            }
            let cs = self.dom.attr(tds[0], "colspan").unwrap_or("1");
            let cs = if cs.is_empty() { "1" } else { cs };
            if !cs.is_ascii() {
                crate::bail!("html: colspan non-ascii");
            }
            let wide = tds.len() == 1 && cs.bytes().all(|c| c.is_ascii_digit()) && cs.parse::<i64>().unwrap_or(i64::MAX) >= 2;
            if first.is_none() {
                first = Some(wide);
            }
            if wide {
                full += 1;
            } else if tds.len() >= 2 {
                multi += 1;
            }
        }
        if first == Some(true) && full == 1 && multi >= 2 && self.wh("mailtitle") {
            let c0 = self.own_cells(tbl)[0];
            let tx = strip(&collapse_ws(&self.dom.itertext(c0))).to_string();
            if clen(&tx) <= 80 && !rxs::search(36, &tx)? && (self.ruled(tbl)? || self.own_cells(tbl).iter().any(|&c| self.tg(c) == t::TH)) {
                return Ok(false);
            }
        }
        Ok(first == Some(true) && full >= 1 && multi >= 2)
    }
    fn mail_split_walk(&mut self, wk: &mut Wk, el: Id, c: Id, list_level: i64, buf: &mut Vec<String>, links: &mut Vec<Lk>, pend: &mut Vec<NId>) -> R<()> {
        let trs: Vec<Id> = self.dom.iter_tags(c, &[t::TR]).filter(|&tr| self.own_table(tr) == Some(c)).collect();
        let mut run: Vec<Id> = vec![];
        for tr in trs {
            let tds: Vec<Id> = self.dom.kids(tr).filter(|&x| self.dom.is_el(x) && matches!(self.tg(x), t::TD | t::TH)).collect();
            if tds.is_empty() {
                continue;
            }
            let cs = self.dom.attr(tds[0], "colspan").unwrap_or("1");
            let cs = if cs.is_empty() { "1" } else { cs };
            if tds.len() == 1 && cs.bytes().all(|c| c.is_ascii_digit()) && cs.parse::<i64>().unwrap_or(i64::MAX) >= 2 {
                self.emit_run(wk, &mut run)?;
                self.walk(wk, tds[0], list_level)?;
                self.flush(wk, el, buf, links, pend, &mut vec![])?;
            } else {
                run.push(tr);
            }
        }
        self.emit_run(wk, &mut run)
    }
    fn emit_run(&mut self, wk: &mut Wk, run: &mut Vec<Id>) -> R<()> {
        if run.is_empty() {
            return Ok(());
        }
        let nt = self.dom.new_el(t::TABLE, vec![]);
        for &tr in run.iter() {
            let c = self.dom.deepcopy(tr);
            self.dom.append(nt, c);
        }
        if let Some(tb) = self.table(wk, nt)? {
            wk.blocks.push(tb);
        }
        run.clear();
        Ok(())
    }
    fn mso_item(&mut self, wk: &mut Wk, c: Id) -> R<()> {
        if wk.in_cell && self.cas.is_some() {
            let clone = self.dom.deepcopy(c);
            self.dom.n[clone as usize].tail.clear();
            self.serialize_roundtrip(clone)?;
            let mut lk = vec![];
            let it = self.inline_text(wk, clone, &mut lk)?;
            let txt = strip(&collapse_ws(&it).replace('\u{a0}', " ")).to_string();
            if !txt.is_empty() {
                let st = self.ir.new_node(vec![]);
                let lv = self.links_val(&lk);
                let n = self.ir.new_node(vec![(T, vs("p")), (TEXT, vs(&txt)), (ROLE, vs("paragraph")), (STYLE, Val::Node(st)), (LINKS, lv)]);
                wk.blocks.push(n);
            }
            return Ok(());
        }
        let style = self.dom.attr(c, "style").unwrap_or("").to_string();
        let (g, _) = match rxs::search_g(45, &style)? {
            Some(g) => (g, 0),
            None => crate::bail!("html: mso"),
        };
        let lv = (crate::util::py_int(g[2].as_deref().unwrap_or("0"))?.unwrap_or(0).max(1) - 1) as i64;
        let clone = self.dom.deepcopy(c);
        self.dom.n[clone as usize].tail.clear();
        self.serialize_roundtrip(clone)?;
        let mut marker = String::new();
        let spans: Vec<Id> = self.dom.iter_tags(clone, &[t::SPAN]).collect();
        for sp in spans {
            if rxs::search(46, self.dom.attr(sp, "style").unwrap_or(""))? {
                marker = strip(&self.dom.itertext(sp).replace('\u{a0}', " ")).to_string();
                self.dom.drop_tree(sp);
                break;
            }
        }
        let mut lk = vec![];
        let it = self.inline_text(wk, clone, &mut lk)?;
        let mut txt = strip(&it.replace('\n', " ")).to_string();
        if marker.is_empty() {
            if let Some((g, end)) = rxs::match_g(47, &txt)? {
                marker = g[1].clone().unwrap_or_default();
                txt = txt.chars().skip(end).collect();
            }
        }
        if txt.is_empty() {
            return Ok(());
        }
        let ordered = rxs::fullmatch(48, &marker)? && clen(&marker) > 1;
        let mark = if ordered { marker.clone() } else { "\u{2022}".to_string() };
        let text = if ordered { format!("{} {}", mark, txt) } else { txt };
        self.list_item(wk, &text, &lk, lv, ordered, &mark);
        if let Some(&b) = wk.blocks.last() {
            self.vl_mark(b, c, lv)?;
        }
        Ok(())
    }
    pub fn bullet_runs(&self, lines: &[String]) -> R<HashSet<usize>> {
        let lines: Vec<&str> = lines.iter().map(|x| strip(x)).filter(|x| !x.is_empty()).collect();
        let mut runs = HashSet::new();
        if self.bqd > 0 {
            return Ok(runs);
        }
        let mut k = 0;
        while k < lines.len() {
            if rxs::matches(30, lines[k])? {
                let mut e = k;
                while e < lines.len() && rxs::matches(30, lines[e])? {
                    e += 1;
                }
                if e - k >= 2 {
                    runs.extend(k..e);
                }
                k = e;
            } else {
                k += 1;
            }
        }
        Ok(runs)
    }
    fn brlist_mail(&mut self, wk: &mut Wk, txt: &str, links: &[Lk]) -> R<bool> {
        let lines: Vec<String> = split_brmark(txt).into_iter().map(|x| strip(&x).to_string()).filter(|x| !x.is_empty()).collect();
        let runs = self.bullet_runs(&lines)?;
        if runs.is_empty() {
            return Ok(false);
        }
        let mut groups: Vec<(bool, String)> = vec![];
        for (k, x) in lines.iter().enumerate() {
            if runs.contains(&k) {
                groups.push((true, rxs::sub(30, "", x)?));
            } else if matches!(groups.last(), Some((false, _))) {
                groups.last_mut().unwrap().1.push_str(&format!(" {}", x));
            } else {
                groups.push((false, x.clone()));
            }
        }
        let mut left: Vec<Lk> = links.to_vec();
        let mut out: Vec<(bool, String, Vec<Lk>)> = vec![];
        for (it, x) in groups {
            let mut mine = vec![];
            for l in left.clone() {
                if !l.0.is_empty() && x.contains(l.0.as_str()) {
                    if let Some(p) = left.iter().position(|y| *y == l) {
                        left.remove(p);
                    }
                    mine.push(l);
                }
            }
            out.push((it, x, mine));
        }
        if !left.is_empty() {
            return Ok(false);
        }
        for (it, x, mine) in out {
            if it {
                self.list_item(wk, &x, &mine, 0, false, "\u{2022}");
            } else {
                self.para(wk, &x, &mine, "paragraph", None);
            }
        }
        Ok(true)
    }
}

fn c1_map(c: char) -> char {
    match c as u32 {
        0x80 => '\u{20AC}', 0x82 => '\u{201A}', 0x83 => '\u{0192}', 0x84 => '\u{201E}', 0x85 => '\u{2026}', 0x86 => '\u{2020}', 0x87 => '\u{2021}',
        0x88 => '\u{02C6}', 0x89 => '\u{2030}', 0x8A => '\u{0160}', 0x8B => '\u{2039}', 0x8C => '\u{0152}', 0x8E => '\u{017D}', 0x91 => '\u{2018}',
        0x92 => '\u{2019}', 0x93 => '\u{201C}', 0x94 => '\u{201D}', 0x95 => '\u{2022}', 0x96 => '\u{2013}', 0x97 => '\u{2014}', 0x98 => '\u{02DC}',
        0x99 => '\u{2122}', 0x9A => '\u{0161}', 0x9B => '\u{203A}', 0x9C => '\u{0153}', 0x9E => '\u{017E}', 0x9F => '\u{0178}',
        _ => c,
    }
}
fn c1_str(s: &mut String) {
    if s.chars().any(|c| ('\u{80}'..='\u{9f}').contains(&c)) {
        *s = s.chars().map(c1_map).collect();
    }
}
impl Rd {
    pub fn serialize_roundtrip(&mut self, root: Id) -> R<()> {
        let all: Vec<Id> = self.dom.iter(root).collect();
        for x in all {
            let n = &mut self.dom.n[x as usize];
            if n.tag == super::dom::COMMENT {
                if n.text.chars().any(|c| ('\u{80}'..='\u{9f}').contains(&c)) {
                    crate::bail!("html: C1 char in comment");
                }
            } else {
                c1_str(&mut n.text);
                for a in n.attrs.iter_mut() {
                    c1_str(&mut a.1);
                }
            }
            if x != root {
                c1_str(&mut self.dom.n[x as usize].tail);
            }
        }
        Ok(())
    }
}

fn collapse_drop(s: &str) -> String {
    drop_ws(s)
}
impl Rd {
    pub fn mt(&self) -> bool {
        !self.flat && self.hf.mathtex
    }
    fn math_run(&mut self, e: Id, tex: Option<String>, disp: bool) -> R<String> {
        let (tex, disp) = match tex {
            Some(t0) => (t0, disp),
            None => (super::math::math_tex(&self.dom, e)?, self.dom.attr(e, "display").map_or(false, |v| v.to_lowercase() == "block")),
        };
        let tex: String = tex.chars().filter(|&c| !matches!(c, '\u{e000}' | '\u{e001}' | '\u{e003}')).collect();
        let tex = strip(&tex).to_string();
        if tex.is_empty() {
            return Ok(String::new());
        }
        if self.msent {
            return Ok(format!("{}{}{}", if disp { '\u{e003}' } else { '\u{e000}' }, tex, '\u{e001}'));
        }
        Ok(format!("${}$", tex))
    }
    fn math_table(&mut self, tbl: Id) -> R<Option<String>> {
        let trs: Vec<Id> = self.dom.iter_tags(tbl, &[t::TR]).collect();
        if trs.len() != 1 || self.dom.iter_tags(tbl, &[t::TABLE]).any(|x| x != tbl) {
            return Ok(None);
        }
        let tr = trs[0];
        let cells: Vec<Id> = self.dom.kids(tr).filter(|&c| self.dom.is_el(c) && matches!(self.tg(c), t::TD | t::TH)).collect();
        let is_math = |d: &Dom, x: Id| d.is_el(x) && d.tag_str(x).rsplit(':').next() == Some("math");
        let full: Vec<Id> = cells.iter().copied().filter(|&td| !strip(&self.dom.itertext(td)).is_empty()).collect();
        let mut maths: Vec<(Id, Id)> = vec![];
        for &td in &full {
            if let Some(m) = self.dom.iter(td).find(|&x| is_math(&self.dom, x)) {
                maths.push((td, m));
            }
        }
        if maths.len() != 1 {
            return Ok(None);
        }
        let (full0, m0) = maths[0];
        let mut labs: Vec<String> = vec![];
        for &td in &cells {
            if td != full0 {
                let lt = strip(&collapse_ws(&self.dom.itertext(td))).to_string();
                if !lt.is_empty() && !rxs::fullmatch(24, &lt)? {
                    return Ok(None);
                }
                if !lt.is_empty() {
                    labs.push(lt);
                }
            }
        }
        if drop_ws(&self.dom.itertext(full0)) != drop_ws(&self.dom.itertext(m0)) {
            return Ok(None);
        }
        let tex = super::math::math_tex(&self.dom, m0)?;
        if tex.is_empty() {
            return Ok(None);
        }
        self.mlabs = labs;
        Ok(Some(tex))
    }
}

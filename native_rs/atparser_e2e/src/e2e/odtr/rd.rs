// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use super::styles::*;
use crate::bail;
use crate::e2e::read::*;
use crate::tir::hc::Hc;
use crate::tir::ir::*;
use crate::tir::sym::*;
use crate::util::{is_space, lstrip, py_int, rstrip, strip, R};
use super::fxml::{self as xmlt, attr, child, ln, N};
use crate::zipr::Zip;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::rc::Rc;

pub struct K {
    t: Sym, text: Sym, role: Sym, page: Sym, links: Sym, style: Sym, pinfo: Sym, size: Sym, bold: Sym, italic: Sym, font: Sym, underline: Sym,
    left: Sym, align: Sym, style_name: Sym, pstyle: Sym, cols: Sym, outline: Sym, authlv: Sym, list: Sym, inh_outline: Sym, xf_outline: Sym,
    title_style: Sym, title_builtin: Sym, titled: Sym, level: Sym, ordered: Sym, marker: Sym, explicit: Sym, pbrk: Sym, gapn: Sym, gappb: Sym, rows: Sym,
    ncols: Sym, kind: Sym, r: Sym, c: Sym, rs: Sym, cs: Sym, header: Sym, kids: Sym, bv: Sym, shade: Sym, cont: Sym, shape: Sym, alt: Sym,
    src: Sym, hdr_rep: Sym, first_hf: Sym, mp_cand: Sym, bxn: Sym,
}
impl K {
    fn new() -> K {
        K {
            t: sym("t"), text: sym("text"), role: sym("role"), page: sym("page"), links: sym("links"), style: sym("style"), pinfo: sym("pinfo"),
            size: sym("size"), bold: sym("bold"), italic: sym("italic"), font: sym("font"), underline: sym("underline"), left: sym("left"),
            align: sym("align"), style_name: sym("style_name"), pstyle: sym("pstyle"), cols: sym("cols"), outline: sym("outline"),
            authlv: sym("_authlv"), list: sym("list"), inh_outline: sym("inh_outline"), xf_outline: sym("xf_outline"), title_style: sym("title_style"),
            title_builtin: sym("title_builtin"), titled: sym("_titled"), level: sym("level"), ordered: sym("ordered"), marker: sym("marker"), explicit: sym("explicit"),
            pbrk: sym("pbrk"), gapn: sym("gapn"), gappb: sym("gappb"), rows: sym("rows"), ncols: sym("ncols"), kind: sym("kind"), r: sym("r"),
            c: sym("c"), rs: sym("rs"), cs: sym("cs"), header: sym("header"), kids: sym("kids"), bv: sym("bv"), shade: sym("shade"), cont: sym("cont"),
            shape: sym("shape"), alt: sym("alt"), src: sym("src"), hdr_rep: sym("hdr_rep"), first_hf: sym("first_hf"), mp_cand: sym("mp_cand"),
            bxn: sym("_bxn"),
        }
    }
}

#[derive(Default, Clone, Copy)]
pub struct Fl {
    odtbodyns: bool, odtmixbold: bool, odtoutl: bool, odtauth: bool, odtlisth: bool, bflead: bool, lbjoin: bool, lnsplit: bool, odtshapep: bool,
    odfsig: bool, tabsep24: bool, odfval: bool, odfsliver: bool, sliver24o: bool, odttailrows: bool, tbhdrall: bool, tabhdr24: bool, odttitlebox: bool,
    tabpage0: bool, odtrunhdr: bool, odtmaster: bool, odtfirst: bool, odtbrk0: bool, odtuntitle: bool, pgmerge: bool, odtcut: bool, pseudofn: bool,
    caps: bool,
    odtturn: bool, odtrunfont: bool, odtoutl2: bool, odtstyname: bool, odtfirstline: bool, lbexpl2: bool, odtlongline: bool, odtnofmt: bool,
    odtstart: bool, odtfirstnum: bool,
}

struct Ctx {
    page: i64,
    notes: Vec<Val>,
    endnotes: Vec<Val>,
    fn_: i64,
    en: i64,
    counters: HashMap<(Option<Rc<str>>, i64), i64>,
    main: bool,
    nonum: i64,
    pbflag: bool,
    gapn: i64,
    gappb: bool,
    outl_cnt: BTreeMap<i64, i64>,
    sigmap: HashMap<String, Option<Rc<str>>>,
    begun: bool,
    turned: u8,
}
impl Ctx {
    fn new() -> Ctx {
        Ctx { page: 1, notes: vec![], endnotes: vec![], fn_: 0, en: 0, counters: HashMap::new(), main: false, nonum: 0, pbflag: false, gapn: 0, gappb: false, outl_cnt: BTreeMap::new(), sigmap: HashMap::new(), begun: false, turned: 0 }
    }
}

impl Ctx {
    fn turn(&mut self, kind: u8, on: bool) -> bool {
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
    fn printed(&mut self) {
        self.begun = true;
        self.turned = 0;
    }
}

#[derive(Clone)]
struct LInfo {
    level: i64,
    ordered: bool,
    marker: Rc<str>,
}

#[derive(Clone)]
struct Cell {
    r: i64,
    c: i64,
    rs: i64,
    cs: i64,
    header: bool,
    kids: LId,
    bv: Option<[bool; 4]>,
    shade: Option<Rc<str>>,
}

enum Tbl {
    None,
    One(NId),
    Multi(Vec<NId>),
}

pub struct Rd<'a> {
    ir: Ir,
    k: K,
    fl: Fl,
    z: &'a Zip,
    st: Styles,
    content: N<'a>,
    styles_root: Option<N<'a>>,
    comments: Vec<Val>,
    lb: Vec<[usize; 2]>,
    runs: Vec<(bool, bool)>,
    ul: [usize; 2],
    chk: bool,
    rep_tb: HashSet<String>,
    chrome_out: Vec<(String, String)>,
    odf_chk: bool,
    page_w: Option<f64>,
    page_h: Option<f64>,
    depth: usize,
    fonts: Vec<(Rc<str>, usize)>,
    npara: i64,
    enum_: bool,
    outnum: Option<super::outline::OutlineNumbers>,
    objs: HashMap<String, N<'a>>,
}

fn is_cjk(c: char) -> bool {
    matches!(c as u32, 0x1100..=0x11ff | 0x2e80..=0x9fff | 0xa960..=0xa97f | 0xac00..=0xd7ff | 0xf900..=0xfaff | 0xff00..=0xffef)
}
fn enum_tail(t: &str) -> bool {
    let t = t.trim_end_matches(is_space);
    ["and/or", "and", "or"].iter().any(|w| {
        let n = t.len().wrapping_sub(w.len());
        t.len() >= w.len() && t.is_char_boundary(n) && t[n..].eq_ignore_ascii_case(w) && t[..n].trim_end_matches(is_space).ends_with([';', ','])
    })
}
fn size_unit(s: &str) -> R<Option<(f64, &str)>> {
    if s.chars().any(|c| !c.is_ascii() && crate::unitab::is_nd(c)) {
        bail!("odt: unicode digit size");
    }
    let n = s.len() - s.trim_start_matches(|c: char| c.is_ascii_digit() || c == '.').len();
    let rest = s[n..].trim_start_matches(is_space);
    let u = rest.len() - rest.trim_start_matches(|c: char| c.is_ascii_lowercase()).len();
    if n == 0 || u == 0 {
        return Ok(None);
    }
    Ok(Some((pyfloat(&s[..n])?, &rest[..u])))
}
fn a<'x>(n: N<'x>, name: &str) -> Option<&'x str> {
    attr(Some(n), name)
}
fn is_ws_str(s: &str) -> bool {
    s.chars().all(is_space)
}
fn py_split_ws(s: &str) -> impl Iterator<Item = &str> {
    s.split(is_space).filter(|x| !x.is_empty())
}
fn clen(s: &str) -> usize {
    s.chars().count()
}
fn rd_(c: char) -> bool {
    c.is_ascii_digit() || crate::unitab::is_nd(c)
}
fn rx5_full(s: &str) -> bool {
    let n = s.chars().count();
    (1..=3).contains(&n) && s.chars().all(rd_)
}
fn rx6_search(s: &str) -> bool {
    s.chars().any(|c| crate::unitab2::isalnum(c) && !rd_(c))
}
fn py_upper(s: &str) -> String {
    if s.is_ascii() {
        return s.to_ascii_uppercase();
    }
    let mut o = String::with_capacity(s.len());
    for c in s.chars() {
        if c.is_ascii() {
            o.push(c.to_ascii_uppercase());
        } else {
            match crate::unitab2::upper_of(c) {
                Some(u) => o.push_str(u),
                None => o.push(c),
            }
        }
    }
    o
}
fn sup_wrap(s: &str) -> String {
    let core = strip(s);
    let lead = &s[..s.len() - lstrip(s).len()];
    let trail = &s[rstrip(s).len()..];
    let suf = core.ends_with(')');
    let mut o = String::new();
    o.push_str(lead);
    o.push('\u{fff9}');
    o.push_str(core.trim_end_matches(')'));
    if suf {
        o.push('\u{fffa}');
        o.push(')');
    }
    o.push('\u{fffb}');
    o.push_str(trail);
    o
}
fn first_lower(x: &str) -> bool {
    x.chars().next().map_or(false, |c| crate::pyuni::islower(c))
}
fn has_ci_special(s: &str) -> bool {
    s.chars().any(|c| matches!(c, '\u{17f}' | '\u{212a}' | '\u{130}' | '\u{131}'))
}
fn mark_search(t: &str) -> R<bool> {
    if has_ci_special(t) {
        bail!("odt: ci special");
    }
    let l = t.to_ascii_lowercase();
    Ok(["official", "sensitive", "confidential", "secret", "restricted", "internal", "protect", "classif", "draft", "unclassified", "public"].iter().any(|w| l.contains(w)))
}
fn rx10_full(t: &str) -> R<bool> {
    if has_ci_special(t) {
        bail!("odt: ci special");
    }
    let l: Vec<char> = t.to_lowercase().chars().collect();
    let l = if t.is_ascii() { t.to_ascii_lowercase().chars().collect() } else { l };
    let pre: [&[char]; 6] = [&[], &['p', 'a', 'g', 'e'], &['p', '.'], &['p'], &['s', 'e', 'i', 't', 'e'], &['페', '이', '지']];
    let rest = |mut i: usize| -> bool {
        let skip_ws = |i: &mut usize| {
            while *i < l.len() && is_space(l[*i]) {
                *i += 1;
            }
        };
        skip_ws(&mut i);
        let d0 = i;
        while i < l.len() && rd_(l[i]) {
            i += 1;
        }
        if i == d0 {
            return false;
        }
        skip_ws(&mut i);
        if i == l.len() {
            return true;
        }
        if l[i] == 'o' && i + 1 < l.len() && l[i + 1] == 'f' {
            i += 2;
        } else if l[i] == '/' || l[i] == '的' {
            i += 1;
        } else {
            return false;
        }
        skip_ws(&mut i);
        let d0 = i;
        while i < l.len() && rd_(l[i]) {
            i += 1;
        }
        if i == d0 {
            return false;
        }
        skip_ws(&mut i);
        i == l.len()
    };
    for p in pre.iter() {
        if l.len() >= p.len() && l[..p.len()] == **p && rest(p.len()) {
            return Ok(true);
        }
    }
    Ok(false)
}
fn rx11_full(t: &str) -> R<bool> {
    if has_ci_special(t) {
        bail!("odt: ci special");
    }
    let l: Vec<char> = t.to_lowercase().chars().collect();
    let mut i = 0;
    let lit = |i: &mut usize, w: &str| -> bool {
        for ch in w.chars() {
            if *i < l.len() && l[*i] == ch {
                *i += 1;
            } else {
                return false;
            }
        }
        true
    };
    let ws = |i: &mut usize| {
        while *i < l.len() && is_space(l[*i]) {
            *i += 1;
        }
    };
    let dg = |i: &mut usize| -> bool {
        let d0 = *i;
        while *i < l.len() && rd_(l[*i]) {
            *i += 1;
        }
        *i > d0
    };
    if !lit(&mut i, "page") {
        return Ok(false);
    }
    ws(&mut i);
    if !dg(&mut i) {
        return Ok(false);
    }
    ws(&mut i);
    if !lit(&mut i, "of") {
        return Ok(false);
    }
    ws(&mut i);
    if !dg(&mut i) {
        return Ok(false);
    }
    Ok(i == l.len())
}
fn rx12_search(t: &str) -> bool {
    let mut run = 0;
    for c in t.chars() {
        if crate::unitab2::isalnum(c) && !rd_(c) {
            run += 1;
            if run >= 3 {
                return true;
            }
        } else {
            run = 0;
        }
    }
    false
}
fn strip_ws_lower(t: &str) -> String {
    let s: String = t.chars().filter(|c| !is_space(*c)).collect();
    s.to_lowercase()
}
fn rx8_clean(x: &str) -> String {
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
fn clean(s: &str) -> String {
    crate::docx::clean(s)
}
fn ptype_s(v: &Val) -> Option<&Rc<str>> {
    match v {
        Val::Str(s) => Some(s),
        _ => None,
    }
}
fn body_of<'a>(content: N<'a>, odtbodyns: bool) -> Option<N<'a>> {
    if odtbodyns {
        for b in content.descendants().filter(|x| x.is_element()) {
            if ln(b) == "body" {
                for c in b.children().filter(|x| x.is_element()) {
                    if ln(c) == "text" {
                        return Some(c);
                    }
                }
                break;
            }
        }
    }
    xmlt::desc(Some(content), "text")
}
fn kids_of<'a>(n: N<'a>, name: &str) -> Vec<N<'a>> {
    xmlt::children(Some(n), name)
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

pub fn read_z(hc: &mut Hc, z: &Zip) -> R<ReadOut> {
    let mut tm = std::time::Instant::now();
    let mut f = Fl::default();
    macro_rules! flg {
        ($($n:ident),*) => { $( f.$n = hc.on(stringify!($n))?; )* };
    }
    flg!(odtbodyns, odtmixbold, odtoutl, odtauth, odtlisth, bflead, lbjoin, lnsplit, odtshapep, odfsig, tabsep24, odfval, odfsliver, sliver24o, odttailrows, tbhdrall, tabhdr24,
        odttitlebox, tabpage0, odtrunhdr, odtmaster, odtfirst, odtbrk0, odtuntitle, pgmerge, odtcut, pseudofn, caps);
    flg!(odtturn, odtrunfont, odtoutl2, odtstyname, odtfirstline, lbexpl2, odtlongline, odtnofmt, odtstart, odtfirstnum);
    let mut is_text_mime = false;
    let mut sf = Flags { caps: f.caps, odtscaps: hc.on("odtscaps")?, defbold: hc.on("defbold")?, inherit: hc.on("odtinherit")?, builtin: false };
    f.odtcut = f.odtcut && hc.fmt_is("odt");
    crate::e2e::pipeline::tick(&mut tm, 14);
    if !z.has("content.xml") {
        bail!("odt: no content.xml");
    }
    if z.has("mimetype") {
        let mt = z.read("mimetype")?;
        let mts = String::from_utf8_lossy(&mt);
        if mts.contains("spreadsheet") || mts.contains("presentation") {
            bail!("odt: not a text document");
        }
        is_text_mime = mts.contains("opendocument.text");
    }
    sf.builtin = is_text_mime && hc.on("odtbuiltin")?;
    let cb = z.read("content.xml")?;
    let sb;
    let sbytes = if z.has("styles.xml") { sb = z.read("styles.xml")?; Some(&sb) } else { None };
    crate::e2e::pipeline::tick(&mut tm, 7);
    let ctext = crate::xmlt::decode(&cb)?;
    let cdoc = xmlt::parse(ctext)?;
    let stext;
    let sdoc;
    let styles_root = match sbytes {
        Some(b) => {
            stext = no_comments(crate::xmlt::decode(b)?);
            sdoc = xmlt::parse(&stext)?;
            Some(sdoc.root_element())
        }
        None => None,
    };
    crate::e2e::pipeline::tick(&mut tm, 12);
    let content = cdoc.root_element();
    let mut obj_texts: Vec<(String, String)> = vec![];
    for o in content.descendants().filter(|x| x.is_element() && ln(*x) == "object").chain(styles_root.into_iter().flat_map(|r| r.descendants()).filter(|x| x.is_element() && ln(*x) == "object")) {
        let href = object_href(o);
        let cn = format!("{}/content.xml", href);
        if z.has(&cn) && !obj_texts.iter().any(|e| e.0 == href) {
            if obj_texts.len() >= 200 {
                bail!("odt: many objects");
            }
            let b = z.read(&cn)?;
            obj_texts.push((href, crate::xmlt::decode(&b)?.to_string()));
        }
    }
    let mut obj_docs = Vec::with_capacity(obj_texts.len());
    for (_, t) in &obj_texts {
        obj_docs.push(xmlt::parse(t)?);
    }
    let st = Styles::build(&[styles_root, Some(content)], &sf)?;
    crate::e2e::pipeline::tick(&mut tm, 13);
    let mut rd = Rd {
        ir: Ir::new(),
        k: K::new(),
        fl: f,
        z,
        st,
        content,
        styles_root,
        comments: vec![],
        lb: vec![[0, 0]],
        runs: vec![],
        ul: [0, 0],
        chk: false,
        rep_tb: HashSet::new(),
        chrome_out: vec![],
        odf_chk: std::env::var("ATPARSER_ODF_CHK").map_or(true, |v| v != "0"),
        page_w: None,
        page_h: None,
        depth: 0,
        fonts: vec![],
        npara: 0,
        enum_: false,
        outnum: None,
        objs: obj_texts.iter().zip(obj_docs.iter()).map(|(t, d)| (t.0.clone(), d.root_element())).collect(),
    };
    let (blocks, page) = rd.read_text(hc)?;
    crate::e2e::pipeline::tick(&mut tm, 15);
    let mut title: Option<String> = None;
    let mut author: Option<String> = None;
    let mut writer = false;
    if z.has("meta.xml") {
        let mb = z.read("meta.xml")?;
        let md = xmlt::parse(crate::xmlt::decode(&mb)?)?;
        for x in md.root_element().descendants().filter(|x| x.is_element()) {
            let n = ln(x);
            if n == "generator" {
                let g = strip(&xmlt::text(x)).to_ascii_lowercase();
                writer |= ["hwp", "hancom", "haansoft"].iter().any(|p| g.starts_with(p));
            }
            if n == "title" {
                let t = xmlt::text(x);
                if !t.is_empty() {
                    title = Some(strip(&t).to_string());
                }
            } else if n == "initial-creator" || n == "creator" {
                let t = xmlt::text(x);
                if !t.is_empty() && author.as_deref().map_or(true, |s| s.is_empty()) {
                    author = Some(strip(&t).to_string());
                }
            }
        }
    }
    let mut ir = std::mem::take(&mut rd.ir);
    let bl = ir.new_list(blocks);
    let mut out = ReadOut::new(ir, bl);
    out.meta = vec![
        ("title".into(), title.map_or(Val::None, |s| vstr(&s))),
        ("author".into(), author.map_or(Val::None, |s| vstr(&s))),
        ("creation date".into(), Val::None),
        ("modification date".into(), Val::None),
    ];
    out.n_pages = Some(page);
    if writer {
        out.cfg.push(("_writer".into(), vstr("hwp")));
    }
    out.comments = std::mem::take(&mut rd.comments);
    out.chrome = std::mem::take(&mut rd.chrome_out);
    Ok(out)
}

impl<'a> Rd<'a> {
    fn bv_val(bv: Option<[bool; 4]>) -> Val {
        match bv {
            None => Val::None,
            Some(b) => Val::Tuple(Rc::new(b.iter().map(|x| Val::Bool(*x)).collect())),
        }
    }
    fn node(&mut self, items: Vec<(Sym, Val)>) -> NId {
        self.ir.new_node(items)
    }
    fn tstr(&self, n: NId) -> &str {
        match self.ir.get(n, self.k.text) {
            Some(Val::Str(s)) => s,
            _ => "",
        }
    }
    fn is_t(&self, n: NId, t: &str) -> bool {
        matches!(self.ir.get(n, self.k.t), Some(Val::Str(s)) if &**s == t)
    }
    fn nid(v: &Val) -> NId {
        match v {
            Val::Node(n) => *n,
            _ => u32::MAX,
        }
    }
    fn page_of(&self, n: NId) -> i64 {
        match self.ir.get(n, self.k.page) {
            Some(Val::Int(i)) => *i,
            None => 1,
            _ => 1,
        }
    }
    fn kids_nonempty(&self, kids: LId) -> bool {
        self.ir.list(kids).iter().any(|v| {
            let n = Self::nid(v);
            !self.is_t(n, "p") || !strip(self.tstr(n)).is_empty()
        })
    }

    fn add(&mut self, s: &str, buf: &mut String, sizes: &mut Vec<((f64, bool), usize)>, pstyle: Option<&'a str>, span: &[&'a str]) -> R<()> {
        if s.is_empty() {
            return Ok(());
        }
        let start = buf.len();
        buf.push_str(s);
        let base = self.st.resolve(pstyle);
        let (mut size, mut bold, mut hidden, mut caps, mut sup, mut underline) = (base.size, base.bold, base.hidden, base.caps, base.sup, base.underline);
        let (mut font, mut fonta) = (base.font.clone(), base.fonta.clone());
        for sn in span {
            if !sn.is_empty() && Some(*sn) != pstyle {
                let o = self.st.overlay(sn);
                if let Some(v) = &o.font {
                    font = v.clone();
                }
                if let Some(v) = &o.fonta {
                    fonta = Some(v.clone());
                }
                if let Some(v) = o.size {
                    size = v;
                }
                if let Some(v) = o.bold {
                    bold = v;
                }
                if let Some(v) = o.hidden {
                    hidden = v;
                }
                if let Some(v) = o.underline {
                    underline = v;
                }
                if let Some(v) = o.caps {
                    caps = v;
                }
                if let Some(v) = o.sup {
                    sup = v;
                }
            }
        }
        if hidden {
            buf.truncate(start);
            return Ok(());
        }
        let mut sw: Option<String> = None;
        if sup && self.fl.pseudofn && rx5_full(strip(s)) {
            let w = sup_wrap(s);
            buf.truncate(start);
            buf.push_str(&w);
            sw = Some(w);
        }
        if caps && self.fl.caps {
            let cur: &str = sw.as_deref().unwrap_or(s);
            let up = py_upper(cur);
            if up != cur {
                buf.truncate(start);
                buf.push_str(&up);
                sw = Some(up);
            }
        }
        let cur: &str = sw.as_deref().unwrap_or(s);
        let n = clen(strip(cur));
        match sizes.iter_mut().find(|e| e.0 .0 == size && e.0 .1 == bold) {
            Some(e) => e.1 += n,
            None => sizes.push(((size, bold), n)),
        }
        let li = self.lb.len() - 1;
        self.lb[li][if bold { 0 } else { 1 }] += n;
        if n > 0 {
            self.runs.push((bold, rx6_search(cur)));
        }
        {
            let cjk = cur.chars().filter(|c| is_cjk(*c)).count();
            let f: Rc<str> = match fonta {
                Some(a) if 2 * cjk >= n && !a.is_empty() => a,
                _ => font,
            };
            match self.fonts.iter_mut().find(|e| e.0 == f) {
                Some(e) => e.1 += n,
                None => {
                    if self.fonts.len() >= 64 {
                        bail!("odt: many fonts");
                    }
                    self.fonts.push((f, n));
                }
            }
        }
        self.ul[1] += n;
        if underline {
            self.ul[0] += n;
        }
        Ok(())
    }

    fn inline(&mut self, el: N<'a>, ctx: &mut Ctx, buf: &mut String, links: &mut Vec<(String, String)>, sizes: &mut Vec<((f64, bool), usize)>, objs: &mut Vec<(bool, Val)>, pstyle: Option<&'a str>, span: &[&'a str]) -> R<()> {
        self.depth += 1;
        if self.depth > 150 {
            bail!("odt: deep");
        }
        let r = self.inline0(el, ctx, buf, links, sizes, objs, pstyle, span);
        self.depth -= 1;
        r
    }

    fn inline0(&mut self, el: N<'a>, ctx: &mut Ctx, buf: &mut String, links: &mut Vec<(String, String)>, sizes: &mut Vec<((f64, bool), usize)>, objs: &mut Vec<(bool, Val)>, pstyle: Option<&'a str>, span: &[&'a str]) -> R<()> {
        for node in el.children() {
            if node.is_text() {
                let t = node.text().unwrap_or("");
                self.add(t, buf, sizes, pstyle, span)?;
                continue;
            }
            if !node.is_element() {
                continue;
            }
            let c = node;
            match ln(c) {
                "span" => {
                    let mut sub = String::new();
                    let mut chain: Vec<&'a str> = span.to_vec();
                    if let Some(sn) = a(c, "style-name") {
                        if !sn.is_empty() {
                            chain.push(sn);
                        }
                    }
                    self.inline(c, ctx, &mut sub, links, sizes, objs, pstyle, &chain)?;
                    buf.push_str(&sub);
                }
                "a" => {
                    let mut sub = String::new();
                    self.inline(c, ctx, &mut sub, links, sizes, objs, pstyle, span)?;
                    buf.push_str(&sub);
                    let href = a(c, "href").unwrap_or("");
                    let t = strip(&sub);
                    if (href.starts_with("http") || href.starts_with("mailto")) && !t.is_empty() {
                        links.push((t.to_string(), href.to_string()));
                    }
                }
                "s" => {
                    let n = pint(a(c, "c"), 1)?;
                    if n > 1_000_000 {
                        bail!("odt: huge s");
                    }
                    if n > 0 {
                        let sp = " ".repeat(n as usize);
                        self.add(&sp, buf, sizes, pstyle, span)?;
                    }
                }
                "tab" => self.add("\t", buf, sizes, pstyle, span)?,
                "line-break" => {
                    self.add("\n", buf, sizes, pstyle, span)?;
                    self.lb.push([0, 0]);
                }
                "soft-page-break" => {
                    if !self.runs.is_empty() {
                        ctx.printed();
                    }
                    ctx.turn(1, self.fl.odtturn);
                }
                "note" => {
                    let cls = a(c, "note-class").unwrap_or("footnote");
                    let mark = if cls == "footnote" {
                        ctx.fn_ += 1;
                        format!("[^{}]", ctx.fn_)
                    } else {
                        ctx.en += 1;
                        format!("[^e{}]", ctx.en)
                    };
                    buf.push_str(&mark);
                    let mut tmp: Vec<Val> = vec![];
                    let mut c2 = Ctx::new();
                    self.container(child(Some(c), "note-body"), &mut c2, &mut tmp, false)?;
                    let mut parts: Vec<&str> = vec![];
                    for b in &tmp {
                        let n = Self::nid(b);
                        if self.is_t(n, "p") {
                            parts.push(self.tstr(n));
                        }
                    }
                    let txt = strip(&parts.join(" ")).to_string();
                    let st = self.node(vec![]);
                    let nb = self.node(vec![
                        (self.k.t, vstr("p")),
                        (self.k.text, vstr(&format!("{}: {}", mark, txt))),
                        (self.k.role, vstr(if cls == "footnote" { "footnote" } else { "endnote" })),
                        (self.k.style, Val::Node(st)),
                    ]);
                    if cls == "footnote" {
                        ctx.notes.push(Val::Node(nb));
                    } else {
                        ctx.endnotes.push(Val::Node(nb));
                    }
                }
                "annotation" => {
                    let mut parts: Vec<String> = vec![];
                    for x in c.descendants().filter(|x| x.is_element()) {
                        let n = ln(x);
                        if n == "p" || n == "span" {
                            let t = xmlt::text(x);
                            if !t.is_empty() {
                                parts.push(t);
                            }
                        }
                    }
                    let t = strip(&parts.join(" ")).to_string();
                    if !t.is_empty() {
                        let n = self.node(vec![(self.k.text, vstr(&t)), (self.k.page, Val::Int(ctx.page))]);
                        self.comments.push(Val::Node(n));
                    }
                }
                "frame" => {
                    let bs = self.frame(c, ctx)?;
                    for b in bs {
                        objs.push((buf.is_empty(), b));
                    }
                }
                n @ ("custom-shape" | "rect" | "ellipse" | "polygon") => {
                    if (n == "custom-shape" || n == "rect") && self.odf_chk && self.ul[1] == 0 && self.checkbox_shape(c)? {
                        self.chk = true;
                    } else if ctx.main && self.fl.odtshapep && c.children().filter(|x| x.is_element()).any(|x| matches!(ln(x), "p" | "list")) {
                        let mut kids: Vec<Val> = vec![];
                        let at = self.place(c)?;
                        let here = self.npara;
                        ctx.nonum += 1;
                        self.container(Some(c), ctx, &mut kids, false)?;
                        self.npara = here;
                        ctx.nonum -= 1;
                        let kl = self.ir.new_list(kids);
                        if self.kids_nonempty(kl) {
                            let y = length_pt(a(c, "y"))?;
                            let mut zero = buf.is_empty();
                            if zero && y >= 18.0 {
                                zero = false;
                            }
                            let b = self.node(vec![(self.k.t, vstr("box")), (self.k.kids, Val::List(kl)), (self.k.shape, vstr("textbox")), (self.k.page, Val::Int(ctx.page))]);
                            if let Some(at) = at {
                                self.ir.set(b, sym("at"), at);
                            }
                            objs.push((zero, Val::Node(b)));
                        }
                    } else {
                        let mut sub = String::new();
                        self.inline(c, ctx, &mut sub, links, sizes, objs, pstyle, &[])?;
                        buf.push_str(&sub);
                    }
                }
                "drop-down" if c.children().any(|x| x.is_element() && ln(x) == "label") => {
                    let labs: Vec<N> = c.children().filter(|x| x.is_element() && ln(*x) == "label").collect();
                    let sel = labs.iter().find(|x| a(**x, "current-selected") == Some("true")).copied().unwrap_or(labs[0]);
                    let v = a(sel, "value").unwrap_or("").to_string();
                    self.add(&v, buf, sizes, pstyle, span)?;
                }
                "change" | "change-start" | "change-end" | "bookmark" | "bookmark-start" | "bookmark-end" | "reference-mark" | "annotation-end" | "ruby-text" => {}
                _ => {
                    let mut sub = String::new();
                    self.inline(c, ctx, &mut sub, links, sizes, objs, pstyle, &[])?;
                    buf.push_str(&sub);
                }
            }
        }
        Ok(())
    }

    fn place(&mut self, sh: N<'a>) -> R<Option<Val>> {
        let v = [a(sh, "x"), a(sh, "y"), a(sh, "width"), a(sh, "height")];
        if v.iter().any(|x| x.is_none()) {
            return Ok(None);
        }
        let mut top = sh;
        let mut p = sh.parent();
        while let Some(x) = p {
            if x.is_element() && ln(x) == "g" {
                top = x;
            }
            p = x.parent();
        }
        let from = Val::Tuple(Rc::new(vec![Val::Int(self.npara), a(top, "anchor-type").map_or(Val::None, vstr)]));
        let mut out = vec![from];
        for x in v {
            out.push(Val::Float(length_pt(x)?));
        }
        Ok(Some(Val::Tuple(Rc::new(out))))
    }
    fn checkbox_shape(&self, el: N<'a>) -> R<bool> {
        for x in el.descendants().filter(|x| x.is_element()) {
            if !strip(&xmlt::text(x)).is_empty() {
                return Ok(false);
            }
        }
        let w = length_pt(Some(a(el, "width").unwrap_or("")))?;
        let h = length_pt(Some(a(el, "height").unwrap_or("")))?;
        Ok(w != 0.0 && h != 0.0 && (6.0..=30.0).contains(&w) && (6.0..=30.0).contains(&h) && (w - h).abs() <= 0.25 * w.max(h))
    }

    fn named_parent(&self, sname: Option<&str>) -> Rc<str> {
        let mut seen: Vec<&str> = vec![];
        let mut cur = sname;
        loop {
            let n = match cur {
                Some(n) if !n.is_empty() => n,
                _ => return Rc::from(""),
            };
            let d = match self.st.st.get(n) {
                Some(d) => d,
                None => return Rc::from(""),
            };
            if seen.contains(&n) {
                return Rc::from("");
            }
            seen.push(n);
            if !d.auto {
                return d.display.clone().unwrap_or_else(|| Rc::from(""));
            }
            cur = d.parent.as_deref();
        }
    }

    fn outline_label(&mut self, p: N<'a>, sname: Option<&str>, ctx: &mut Ctx) -> R<String> {
        if self.st.outline.is_empty() || ctx.nonum != 0 || !ctx.main {
            return Ok(String::new());
        }
        let mut s = sname;
        let mut seen: Vec<&str> = vec![];
        while let Some(n) = s {
            if n.is_empty() || seen.contains(&n) {
                break;
            }
            if self.st.lsn.contains(n) {
                return Ok(String::new());
            }
            seen.push(n);
            s = self.st.st.get(n).and_then(|d| d.parent.as_deref());
        }
        let lvl = pint(a(p, "outline-level"), 1)?.min(10);
        let ol = &self.st.outline;
        let o = match ol.get(&lvl) {
            Some(o) => o.clone(),
            None => return Ok(String::new()),
        };
        let cn = &mut ctx.outl_cnt;
        let v = cn.get(&lvl).copied().unwrap_or(o.3 - 1) + 1;
        cn.insert(lvl, v);
        let ks: Vec<i64> = cn.keys().copied().filter(|k| *k > lvl).collect();
        for k in ks {
            cn.remove(&k);
        }
        let mut nums: Vec<String> = vec![];
        let mut d = lvl - o.4 + 1;
        while d <= lvl {
            if let Some(od) = ol.get(&d) {
                nums.push(Styles::fmt_num(cn.get(&d).copied().unwrap_or(od.3), &od.0)?);
            }
            d += 1;
        }
        if nums.is_empty() {
            Ok(String::new())
        } else {
            Ok(format!("{}{}{}", o.1, nums.join("."), o.2))
        }
    }

    fn io_level(&self, sname: Option<&str>) -> R<Option<i64>> {
        match self.st.prop(sname, |s| s.outline.clone()) {
            None => Ok(None),
            Some(io) => {
                if crate::util::isdigit(&io)? {
                    match py_int(&io)? {
                        None => crate::bail!("odt: outline int"),
                        Some(v) if (1..=6).contains(&v) => Ok(Some(v)),
                        _ => Ok(None),
                    }
                } else {
                    Ok(None)
                }
            }
        }
    }

    fn list_heading_lvl(&self, sname: Option<&str>, text: &str) -> R<i64> {
        if self.fl.lbexpl2 && enum_tail(text) {
            return Ok(0);
        }
        if let Some(v) = self.io_level(sname)? {
            let t = rstrip(text);
            if clen(text) <= 120 && !(t.ends_with('.') || t.ends_with(',') || t.ends_with(';') || t.ends_with(':')) && !strip(text).contains('\n') {
                return Ok(v);
            }
        }
        Ok(0)
    }

    fn body_like(&mut self, sname: Option<&str>, text: &str) -> bool {
        let st = self.st.resolve(sname);
        (st.size - self.st.default_size).abs() < 0.6 && !st.bold && clen(text) > 80
    }

    fn copy_blk(&mut self, blk: NId, text: Option<&str>, bold: Option<bool>) -> NId {
        let n = self.ir.dict_copy(blk);
        if let Some(t) = text {
            self.ir.set(n, self.k.text, vstr(t));
        }
        if let Some(b) = bold {
            if let Some(Val::Node(s)) = self.ir.get(blk, self.k.style).cloned() {
                let s2 = self.ir.dict_copy(s);
                self.ir.set(s2, self.k.bold, Val::Bool(b));
                self.ir.set(n, self.k.style, Val::Node(s2));
            }
        }
        n
    }

    fn linfo_node(&mut self, li: &LInfo) -> NId {
        self.node(vec![(self.k.level, Val::Int(li.level)), (self.k.ordered, Val::Bool(li.ordered)), (self.k.marker, vstr(&li.marker)), (self.k.explicit, Val::Bool(true))])
    }

    fn para(&mut self, p: N<'a>, ctx: &mut Ctx, list_info: Option<LInfo>) -> R<Vec<Val>> {
        let k = &self.k as *const K;
        let k: &K = unsafe { &*k };
        self.npara += 1;
        let sname = a(p, "style-name");
        if self.st.prop(sname, |s| s.brk) == Some(true) || (self.fl.odtturn && self.st.prop(sname, |s| s.master.then_some(true)) == Some(true)) {
            if ctx.turn(2, self.fl.odtturn) || ctx.begun {
                ctx.pbflag = true;
            }
        }
        let mut buf = String::new();
        let mut links: Vec<(String, String)> = vec![];
        let mut sizes: Vec<((f64, bool), usize)> = vec![];
        let mut objs: Vec<(bool, Val)> = vec![];
        let outer = (std::mem::replace(&mut self.ul, [0, 0]), std::mem::take(&mut self.runs), std::mem::replace(&mut self.lb, vec![[0, 0]]), std::mem::replace(&mut self.chk, false), std::mem::take(&mut self.fonts));
        self.inline(p, ctx, &mut buf, &mut links, &mut sizes, &mut objs, sname, &[])?;
        ctx.printed();
        let is_h = ln(p) == "h";
        let mut list_info = list_info;
        if self.chk && list_info.is_none() && !is_h {
            list_info = Some(LInfo { level: 0, ordered: false, marker: Rc::from("•") });
        }
        let raw = buf;
        let mut text = clean(&raw);
        let st = self.st.resolve(sname);
        let (mut sz, mut bd) = (st.size, st.bold);
        if !sizes.is_empty() {
            let mut best = 0;
            for (i, e) in sizes.iter().enumerate() {
                if e.1 > sizes[best].1 {
                    best = i;
                }
            }
            sz = sizes[best].0 .0;
            bd = sizes[best].0 .1;
            if bd && self.fl.odtmixbold && !is_h {
                let rb = &self.runs;
                let fb = rb.iter().position(|r| r.0);
                let lb_ = rb.iter().rposition(|r| r.0);
                if fb == Some(0) && lb_ == Some(rb.len().wrapping_sub(1)) && rb[fb.unwrap()..=lb_.unwrap()].iter().any(|r| !r.0 && r.1) {
                    bd = false;
                }
            }
        }
        let mut res: Vec<Val> = vec![];
        let mut blk_opt: Option<NId> = None;
        let mut title_bail = false;
        let mut font = st.font.clone();
        if self.fl.odtrunfont && self.fonts.iter().any(|e| e.1 != 0) {
            let mut best = 0;
            for (i, e) in self.fonts.iter().enumerate() {
                if e.1 > self.fonts[best].1 {
                    best = i;
                }
            }
            font = self.fonts[best].0.clone();
        }
        if is_h && list_info.is_none() && self.fl.odtoutl2 && ctx.main {
            if self.outnum.is_none() {
                self.outnum = Some(super::outline::OutlineNumbers::new(self.content, self.styles_root)?);
            }
            let lab = self.outnum.as_mut().unwrap().label(p, &text)?;
            if !lab.is_empty() {
                text = format!("{} {}", lab, text);
            }
        }
        if !strip(&text).is_empty() {
            let enum_ = std::mem::replace(&mut self.enum_, enum_tail(&text));
            let lnk = if links.is_empty() {
                Val::None
            } else {
                let v: Vec<Val> = links.iter().map(|(t, h)| Val::Tuple(Rc::new(vec![vstr(t), vstr(h)]))).collect();
                Val::List(self.ir.new_list(v))
            };
            let sty = self.node(vec![
                (k.size, Val::Float(sz)),
                (k.bold, Val::Bool(bd)),
                (k.italic, Val::Bool(st.italic)),
                (k.font, Val::Str(font.clone())),
                (k.underline, Val::Bool(self.ul[1] > 0 && (self.ul[0] as f64) >= 0.9 * (self.ul[1] as f64))),
            ]);
            let left = match self.st.prop(sname, |s| s.left) {
                Some(l) if l != 0.0 => Val::Float(l),
                _ => Val::Int(0),
            };
            let left = if self.fl.odtfirstline {
                let l = match left {
                    Val::Float(l) => l,
                    _ => 0.0,
                };
                let ind = self.st.prop(sname, |s| s.indent).unwrap_or(0.0);
                Val::Float(l + if ind < 0.0 { ind } else { 0.0 })
            } else {
                left
            };
            let al = self.st.prop(sname, |s| s.align.clone()).unwrap_or_else(|| Rc::from(""));
            if !al.is_ascii() {
                bail!("odt: align non-ascii");
            }
            let disp = self.st.prop(sname, |s| s.display.clone());
            let np = self.named_parent(sname);
            let pinfo = self.node(vec![
                (k.left, left),
                (k.align, vstr(&al.to_ascii_uppercase())),
                (k.style_name, Val::Str(if self.fl.odtstyname { np.clone() } else { disp.clone().filter(|d| !d.is_empty()).unwrap_or_else(|| Rc::from("")) })),
                (k.pstyle, Val::Str(np)),
                (sym("auto"), Val::Str(disp.clone().filter(|d| !d.is_empty()).unwrap_or_else(|| Rc::from("")))),
            ]);
            let blk = self.node(vec![
                (k.t, vstr("p")),
                (k.text, vstr(&text)),
                (k.role, vstr("paragraph")),
                (k.page, Val::Int(ctx.page)),
                (k.links, lnk),
                (k.style, Val::Node(sty)),
                (k.pinfo, Val::Node(pinfo)),
            ]);
            let mut blk_o: Option<NId> = Some(blk);
            if raw.trim_end_matches(['\t', ' ']).contains('\t') && !is_h && list_info.is_none() {
                if raw.trim_matches(|c| c == '\t' || c == ' ').contains('\t') {
                    let cols: Vec<Val> = strip(&raw).split('\t').filter(|x| !x.is_empty()).map(|x| vstr(&clean(x))).collect();
                    let cl = self.ir.new_list(cols);
                    self.ir.set(blk, k.cols, Val::List(cl));
                }
                let f = self.st.prop(sname, |s| s.indent).unwrap_or(0.0);
                let stops = self.st.prop(sname, |s| s.tabs.clone()).unwrap_or_default();
                let t = crate::e2e::rtf::model::stated(&raw, &stops, self.st.tab_every, f, if f < 0.0 { Some(0.0) } else { None }, font.to_string());
                let v = crate::e2e::rtf::model::tabs_val(&mut self.ir, &t);
                self.ir.set(blk, sym("tabs"), v);
            }
            if is_h && list_info.is_none() && self.fl.odtoutl && !self.fl.odtauth {
                let lab = self.outline_label(p, sname, ctx)?;
                if !lab.is_empty() {
                    text = format!("{} {}", lab, text);
                    self.ir.set(blk, k.text, vstr(&text));
                }
            }
            if is_h && self.body_like(sname, &text) {
                let ol = pint(a(p, "outline-level"), 1)?.min(6);
                self.ir.set(blk, sym("_hbody"), Val::Int(ol));
            }
            if is_h && !self.body_like(sname, &text) {
                let ol = pint(a(p, "outline-level"), 1)?.min(6);
                self.ir.set(blk, k.outline, Val::Int(ol));
                self.ir.set(blk, k.authlv, Val::Int(ol));
                let parts: Vec<&str> = text.split('\n').map(strip).collect();
                if 1 < parts.len() && parts.len() <= 3 && parts.iter().all(|x| !x.is_empty()) && !parts[1..].iter().any(|x| first_lower(x)) {
                    let tot: usize = parts.iter().map(|x| clen(x)).sum();
                    if self.fl.lbjoin && tot <= 160 && parts.iter().all(|x| clen(x) <= 100) {
                        let j: Vec<String> = parts.iter().map(|x| py_split_ws(x).collect::<Vec<_>>().join(" ")).collect();
                        self.ir.set(blk, k.text, vstr(&j.join(" ")));
                    } else {
                        let ps: Vec<String> = parts.iter().map(|x| x.to_string()).collect();
                        for x in ps {
                            let n = self.copy_blk(blk, Some(&x), None);
                            res.push(Val::Node(n));
                        }
                        blk_o = None;
                    }
                }
            } else if list_info.as_ref().map_or(false, |l| l.ordered) && !is_h && self.fl.odtlisth && self.list_heading_lvl(sname, &text)? != 0 && !(enum_ && self.fl.lbexpl2) {
                let lvl = self.list_heading_lvl(sname, &text)?;
                self.ir.set(blk, k.outline, Val::Int(lvl));
                let li = list_info.as_ref().unwrap();
                if li.ordered {
                    self.ir.set(blk, k.text, vstr(&format!("{} {}", li.marker, text)));
                }
            } else if let Some(li) = list_info.clone() {
                let ln_ = self.linfo_node(&li);
                self.ir.set(blk, k.list, Val::Node(ln_));
                if li.ordered {
                    self.ir.set(blk, k.text, vstr(&format!("{} {}", li.marker, text)));
                }
            } else if !is_h && self.fl.bflead && strip(&text).contains('\n') && !self.ir.has(blk, k.cols) {
                let lbv: Vec<[usize; 2]> = self.lb.iter().filter(|x| x[0] + x[1] > 0).copied().collect();
                let lines: Vec<&str> = text.split('\n').map(strip).filter(|x| !x.is_empty()).collect();
                if lbv.len() == lines.len() && lines.len() >= 2 && lbv[0][0] > 0 && lbv[0][1] == 0 && !lbv[1..].iter().any(|x| x[0] > 0) && clen(lines[0]) <= 80 && !(lines[0].ends_with('.') || lines[0].ends_with(',') || lines[0].ends_with(';')) {
                    let l0 = lines[0].to_string();
                    let rest = lines[1..].join("\n");
                    let head = self.copy_blk(blk, Some(&l0), Some(true));
                    let nb = self.copy_blk(blk, Some(&rest), Some(false));
                    res.push(Val::Node(head));
                    blk_o = Some(nb);
                }
            }
            if let Some(b) = blk_o {
                if res.is_empty() && self.fl.lnsplit && !is_h && !self.ir.has(b, k.outline) && !self.ir.has(b, k.list) && !self.ir.has(b, k.cols) && strip(&text).contains('\n') {
                    let rl: Vec<&str> = raw.split('\n').collect();
                    if rl.len() == self.lb.len() {
                        let n_ = rl.len();
                        let mut cand: Vec<usize> = vec![];
                        for kk in 0..n_ {
                            let t_ = strip(rl[kk]);
                            let lbk = self.lb[kk];
                            let nw = py_split_ws(t_).count();
                            let own = self.fl.odtlongline && kk + 1 < n_ && strip(rl[kk + 1]).is_empty();
                            if !(lbk[0] > 0 && lbk[1] == 0 && (2..=if own { 250 } else { 80 }).contains(&clen(t_)) && (own || nw <= 12) && !(t_.ends_with('.') || t_.ends_with(',') || t_.ends_with(';') || t_.ends_with(':')) && !first_lower(t_)) {
                                continue;
                            }
                            if kk > 0 && !strip(rl[kk - 1]).is_empty() {
                                continue;
                            }
                            if kk + 1 < n_ && !strip(rl[kk + 1]).is_empty() && self.lb[kk + 1][0] > 0 {
                                continue;
                            }
                            if kk == 0 && !rl[1..].iter().any(|x| !strip(x).is_empty()) {
                                continue;
                            }
                            cand.push(kk);
                        }
                        if !cand.is_empty() {
                            let mut pieces: Vec<Val> = vec![];
                            let mut aa = 0usize;
                            let mut ks = cand.clone();
                            ks.push(n_);
                            for kk in ks {
                                if kk > aa {
                                    let body = strip(&rl[aa..kk].iter().map(|x| strip(x)).collect::<Vec<_>>().join("\n")).to_string();
                                    if !body.is_empty() {
                                        let n = self.copy_blk(b, Some(&clean(&body)), Some(false));
                                        pieces.push(Val::Node(n));
                                    }
                                }
                                if kk < n_ {
                                    let n = self.copy_blk(b, Some(&clean(rl[kk])), Some(true));
                                    pieces.push(Val::Node(n));
                                }
                                aa = kk + 1;
                            }
                            res.extend(pieces);
                            blk_o = None;
                        }
                    }
                }
            }
            if let Some(b) = blk_o {
                let sty_ = self.st.get(sname).cloned();
                if !is_h && !self.ir.has(b, k.outline) {
                    if let Some(sd) = &sty_ {
                        if !sd.auto && sd.outline.is_none() {
                            if let Some(io) = self.io_level(sname)? {
                                self.ir.set(b, k.inh_outline, Val::Int(io));
                                self.ir.set(b, k.authlv, Val::Int(io));
                            }
                        }
                    }
                }
                if !is_h && !self.ir.has(b, k.outline) && !self.ir.has(b, k.inh_outline) {
                    if let Some(sd) = &sty_ {
                        if sd.auto {
                            if let Some(io) = self.io_level(sname)? {
                                self.ir.set(b, k.xf_outline, Val::Int(io));
                                self.ir.set(b, k.authlv, Val::Int(io));
                            }
                        }
                    }
                }
                if !is_h && !self.ir.has(b, k.authlv) && sty_.is_some() {
                    if let Some(io) = self.io_level(sname)? {
                        self.ir.set(b, k.authlv, Val::Int(io));
                    }
                }
            } else {
                title_bail = true;
            }
            let disp_l = self.st.prop(sname, |s| s.display.clone()).map(|d| d.to_lowercase()).unwrap_or_default();
            if disp_l == "title" {
                match blk_o {
                    None => bail!("odt: title with blk None (TypeError in Python)"),
                    Some(b) => {
                        if !self.ir.has(b, k.outline) {
                            self.ir.set(b, k.outline, Val::Int(1));
                            self.ir.set(b, k.titled, Val::Bool(true));
                        }
                    }
                }
            }
            let _ = title_bail;
            if let Some(b) = blk_o {
                if !is_h && !self.ir.has(b, k.outline) && self.fl.odtuntitle {
                    let mut s_: Option<Rc<str>> = sname.map(Rc::from);
                    let mut seen: Vec<Rc<str>> = vec![];
                    while let Some(sn) = s_.clone() {
                        if sn.is_empty() || seen.contains(&sn) {
                            break;
                        }
                        let d = match self.st.st.get(&*sn) {
                            Some(d) => d.clone(),
                            None => break,
                        };
                        seen.push(sn.clone());
                        let nm = [rx8_clean(&sn), rx8_clean(if d.auto { "" } else { d.display.as_deref().unwrap_or("") })];
                        if nm.iter().any(|x| x == "title" || x == "titletext") {
                            self.ir.set(b, k.title_style, Val::Bool(true));
                        }
                        if strip(&sn).to_lowercase() == "title" || (!d.auto && strip(d.display.as_deref().unwrap_or("")).to_lowercase() == "title") {
                            self.ir.set(b, k.title_builtin, Val::Bool(true));
                            break;
                        }
                        s_ = d.parent.clone();
                    }
                }
                res.push(Val::Node(b));
            }
        }
        (self.ul, self.runs, self.lb, self.chk, self.fonts) = outer;
        let mut pre: Vec<Val> = vec![];
        let mut post: Vec<Val> = vec![];
        for (z, o) in objs {
            if z {
                pre.push(o);
            } else {
                post.push(o);
            }
        }
        if pre.is_empty() && post.is_empty() {
            return Ok(res);
        }
        pre.extend(res);
        pre.extend(post);
        Ok(pre)
    }
}

fn owner_table<'x>(el: N<'x>) -> Option<N<'x>> {
    let mut p = el.parent();
    while let Some(x) = p {
        if x.is_element() && ln(x) == "table" {
            return Some(x);
        }
        p = x.parent();
    }
    None
}

impl<'a> Rd<'a> {
    fn set_true(&mut self, n: NId, k: Sym) {
        self.ir.set(n, k, Val::Bool(true));
    }

    fn container(&mut self, el: Option<N<'a>>, ctx: &mut Ctx, out: &mut Vec<Val>, top: bool) -> R<()> {
        let el = match el {
            Some(e) => e,
            None => return Ok(()),
        };
        self.depth += 1;
        if self.depth > 150 {
            bail!("odt: deep");
        }
        let r = self.container0(el, ctx, out, top);
        self.depth -= 1;
        r
    }

    fn container0(&mut self, el: N<'a>, ctx: &mut Ctx, out: &mut Vec<Val>, top: bool) -> R<()> {
        let kp = self.k.pbrk;
        let mut gap: (usize, i64, f64) = (out.len(), 0, 0.0);
        for c in el.children().filter(|x| x.is_element()) {
            match ln(c) {
                "p" | "h" => {
                    let i0 = out.len();
                    let res_ = self.para(c, ctx, None)?;
                    let nres = res_.len();
                    let first = res_.first().map(Self::nid);
                    out.extend(res_);
                    let sname = a(c, "style-name");
                    match first {
                        None => gap = (i0, if gap.0 == i0 { gap.1 + 1 } else { 1 }, 0.0),
                        Some(n) => {
                            if gap.0 == i0 {
                                let size = match self.ir.get(n, self.k.style) {
                                    Some(Val::Node(s)) => match self.ir.get(*s, self.k.size) {
                                        Some(Val::Float(x)) if *x != 0.0 => *x,
                                        _ => 12.0,
                                    },
                                    _ => 12.0,
                                };
                                let above = self.st.prop(sname, |s| s.above).unwrap_or(0.0);
                                let v = (gap.2.max(0.0) + above.max(0.0)) / (0.9 * size);
                                if !(v > -1e9 && v < 1e9) {
                                    bail!("odt: gap");
                                }
                                self.ir.set(n, sym("gap"), Val::Int(gap.1 + v as i64));
                            }
                            gap = (out.len(), 0, self.st.prop(sname, |s| s.below).unwrap_or(0.0));
                        }
                    }
                    if top && ctx.pbflag {
                        for b in &out[i0..] {
                            if let Val::Node(n) = b {
                                self.ir.set(*n, kp, Val::Bool(true));
                            }
                        }
                        if nres == 0 && self.fl.tabsep24 {
                            ctx.gappb = true;
                        }
                        ctx.pbflag = false;
                    }
                    if top && self.fl.tabsep24 {
                        if nres > 0 {
                            ctx.gapn = 0;
                            ctx.gappb = false;
                        } else {
                            ctx.gapn += 1;
                        }
                    }
                    if top && !ctx.notes.is_empty() {
                        let notes = std::mem::take(&mut ctx.notes);
                        for nb in &notes {
                            if let Val::Node(n) = nb {
                                self.ir.set(*n, self.k.page, Val::Int(ctx.page));
                            }
                        }
                        out.extend(notes);
                    }
                }
                "list" => {
                    self.list(c, ctx, out, 0, None, None)?;
                    ctx.pbflag = false;
                }
                "table" => {
                    let pb0 = ctx.pbflag;
                    ctx.pbflag = false;
                    let t = self.table(c, ctx)?;
                    let items: Vec<NId> = match t {
                        Tbl::None => vec![],
                        Tbl::One(n) => vec![n],
                        Tbl::Multi(v) => v,
                    };
                    if !items.is_empty() {
                        if top && pb0 {
                            self.ir.set(items[0], kp, Val::Bool(true));
                        }
                        if top && self.fl.tabsep24 {
                            self.ir.set(items[0], self.k.gapn, Val::Int(ctx.gapn));
                            self.ir.set(items[0], self.k.gappb, Val::Bool(ctx.gappb));
                            ctx.gapn = 0;
                            ctx.gappb = false;
                        }
                        out.extend(items.into_iter().map(Val::Node));
                    }
                    ctx.pbflag = false;
                }
                "section" | "index-body" | "table-of-content" | "illustration-index" | "alphabetical-index" | "user-index" | "bibliography" => {
                    self.container(Some(c), ctx, out, top)?;
                }
                "soft-page-break" => {
                    ctx.turn(1, self.fl.odtturn);
                    if top {
                        ctx.pbflag = true;
                    }
                }
                "frame" => {
                    let b = self.frame(c, ctx)?;
                    out.extend(b);
                }
                _ => {}
            }
        }
        Ok(())
    }

    fn list_depth(x: N<'a>, d: i64) -> i64 {
        let its: Vec<N> = x.children().filter(|c| c.is_element() && matches!(ln(*c), "list-item" | "list-header")).collect();
        if its.is_empty() || its[0].children().any(|c| c.is_element() && matches!(ln(c), "p" | "h")) {
            return d;
        }
        match its[0].children().find(|c| c.is_element() && ln(*c) == "list") {
            Some(s) => Self::list_depth(s, d + 1),
            None => d,
        }
    }

    fn list(&mut self, el: N<'a>, ctx: &mut Ctx, out: &mut Vec<Val>, level: i64, lstyle: Option<Rc<str>>, above: Option<&'a str>) -> R<()> {
        self.depth += 1;
        if self.depth > 150 {
            bail!("odt: deep");
        }
        let r = self.list0(el, ctx, out, level, lstyle, above);
        self.depth -= 1;
        r
    }

    fn list0(&mut self, el: N<'a>, ctx: &mut Ctx, out: &mut Vec<Val>, level: i64, lstyle: Option<Rc<str>>, above: Option<&'a str>) -> R<()> {
        let mut lstyle: Option<Rc<str>> = match a(el, "style-name") {
            Some(s) if !s.is_empty() => Some(Rc::from(s)),
            _ => lstyle,
        };
        let cont_num = a(el, "continue-numbering");
        let cont_list = a(el, "continue-list");
        if level == 0 && cont_num == Some("true") && cont_list.is_none() && lstyle.as_ref().map_or(false, |s| !s.is_empty()) {
            let lvs = self.st.lists.get(&lstyle);
            if self.fl.odfsig && lvs.map_or(false, |l| l.values().any(|v| matches!(v, LvS::Num { .. }))) {
                let lvs = lvs.unwrap();
                let mut ks: Vec<(&i64, &LvS)> = lvs.iter().filter(|(_, v)| matches!(v, LvS::Num { .. })).collect();
                ks.sort_by_key(|e| *e.0);
                let sig: String = ks.iter().map(|(k, v)| format!("{}:{};", k, v.key())).collect();
                let canon = ctx.sigmap.entry(sig).or_insert_with(|| lstyle.clone()).clone();
                if Self::list_depth(el, 0) >= 1 {
                    lstyle = canon;
                }
            }
        }
        let lv: LvS = self.st.lists.get(&lstyle).and_then(|m| m.get(&(level + 1))).cloned().unwrap_or_else(|| LvS::Bullet(Rc::from("•")));
        let key = (lstyle.clone(), level);
        if cont_num != Some("true") && level == 0 && cont_list.is_none() {
            ctx.counters.retain(|k, _| k.0 != lstyle);
        }
        for item in el.children().filter(|x| x.is_element()) {
            let iname = ln(item);
            if iname != "list-item" && iname != "list-header" {
                continue;
            }
            let sv = a(item, "start-value");
            if let (Some(v), LvS::Num { .. }) = (sv, &lv) {
                if self.fl.odtstart && !v.is_empty() && v.chars().all(|c| c.is_ascii_digit() || crate::unitab::is_nd(c)) {
                    let own = item.children().any(|c| c.is_element() && matches!(ln(c), "p" | "h"));
                    ctx.counters.retain(|k, _| k.0 != lstyle || k.1 <= level);
                    let n = if sv == above {
                        1
                    } else {
                        match v.parse::<i64>() {
                            Ok(n) if n < 1_000_000_000 => n,
                            _ => bail!("odt: start value"),
                        }
                    };
                    ctx.counters.insert(key.clone(), n - if own { 1 } else { 0 });
                }
            }
            let mut first = true;
            for c in item.children().filter(|x| x.is_element()) {
                match ln(c) {
                    "p" | "h" => {
                        let mut info: Option<LInfo> = None;
                        if first && iname == "list-item" {
                            match &lv {
                                LvS::Num { prefix, suffix, start, disp, .. } => {
                                    let cur = ctx.counters.get(&key).copied().unwrap_or(*start - 1) + 1;
                                    ctx.counters.insert(key.clone(), cur);
                                    if self.fl.odtstart {
                                        for d in 0..level {
                                            if let Some(LvS::Num { start, .. }) = self.st.lists.get(&lstyle).and_then(|m| m.get(&(d + 1))) {
                                                ctx.counters.entry((lstyle.clone(), d)).or_insert(*start);
                                            }
                                        }
                                    }
                                    ctx.counters.retain(|k, _| !(k.0 == lstyle && k.1 > level));
                                    let mut nums: Vec<String> = vec![];
                                    let mut d = level - *disp + 1;
                                    while d <= level {
                                        if self.fl.odtnofmt && self.st.nodigit.contains(&(lstyle.clone(), d + 1)) {
                                            d += 1;
                                            continue;
                                        }
                                        let lvd = self.st.lists.get(&lstyle).and_then(|m| m.get(&(d + 1))).cloned().unwrap_or_else(|| lv.clone());
                                        let f = match &lvd {
                                            LvS::Num { fmt, .. } => fmt.to_string(),
                                            _ => "1".to_string(),
                                        };
                                        nums.push(Styles::fmt_num(ctx.counters.get(&(lstyle.clone(), d)).copied().unwrap_or(1), &f)?);
                                        d += 1;
                                    }
                                    let mark = format!("{}{}{}", prefix, nums.join("."), suffix);
                                    if !mark.is_empty() || !self.fl.odtnofmt {
                                        info = Some(LInfo { level, ordered: true, marker: Rc::from(mark.as_str()) });
                                    }
                                }
                                LvS::Bullet(ch) => {
                                    info = Some(LInfo { level, ordered: false, marker: ch.clone() });
                                }
                            }
                        }
                        let r = self.para(c, ctx, info)?;
                        out.extend(r);
                        first = false;
                    }
                    "list" => self.list(c, ctx, out, level + 1, lstyle.clone(), sv)?,
                    "table" => {
                        let t = self.table(c, ctx)?;
                        match t {
                            Tbl::None => {}
                            Tbl::One(n) => out.push(Val::Node(n)),
                            Tbl::Multi(v) => out.extend(v.into_iter().map(Val::Node)),
                        }
                    }
                    _ => {}
                }
            }
        }
        Ok(())
    }

    fn cell_empty(&self, c: &Cell) -> bool {
        !self.kids_nonempty(c.kids)
    }
    fn has_content(&self, kids: LId) -> bool {
        for v in self.ir.list(kids) {
            let n = Self::nid(v);
            let t = match self.ir.get(n, self.k.t) {
                Some(Val::Str(s)) => s.clone(),
                _ => continue,
            };
            if &*t == "p" {
                let role_comment = matches!(self.ir.get(n, self.k.role), Some(Val::Str(r)) if &**r == "comment");
                if !strip(self.tstr(n)).is_empty() && !role_comment {
                    return true;
                }
            } else if matches!(&*t, "table" | "figure" | "eq") {
                return true;
            } else if &*t == "box" {
                if let Some(Val::List(l)) = self.ir.get(n, self.k.kids) {
                    if self.has_content(*l) {
                        return true;
                    }
                }
            }
        }
        false
    }

    fn page_cut_keep(&self, grid: &[Vec<Cell>], cuts: &[usize]) -> R<Vec<usize>> {
        if !self.fl.pgmerge {
            return Ok(cuts.to_vec());
        }
        let sig = |row: &Vec<Cell>| -> std::collections::BTreeSet<i64> {
            let mut s = std::collections::BTreeSet::new();
            for c in row {
                s.insert(c.c);
                s.insert(c.c + c.cs);
            }
            s
        };
        let odt = self.fl.odtcut;
        let nc = grid.iter().flatten().map(|x| x.c + x.cs).max().unwrap_or(0);
        let band = |row: &Vec<Cell>| nc > 1 && row.len() == 1 && row[0].cs >= nc;
        let mut out = vec![];
        for &k in cuts {
            if k >= grid.len() || k == 0 {
                bail!("odt: cut index");
            }
            let prose_tail = grid[k..].iter().all(|row| {
                let n = row.iter().filter(|c| self.has_content(c.kids)).count();
                if odt {
                    n <= 1 && (row.len() == 1 || nc <= 1)
                } else {
                    n <= 1
                }
            });
            let mut j = k - 1;
            if odt {
                while j > 0 && !grid[j].is_empty() && band(&grid[j]) {
                    j -= 1;
                }
            }
            let above = &grid[j];
            let cont = !grid[k - 1].is_empty() && !grid[k].is_empty() && !above.is_empty() && sig(above) == sig(&grid[k]);
            if prose_tail || !cont {
                out.push(k);
            }
        }
        Ok(out)
    }

    fn mk_cell(&mut self, c: &Cell) -> NId {
        let k = &self.k;
        let mut items = vec![
            (k.r, Val::Int(c.r)),
            (k.c, Val::Int(c.c)),
            (k.rs, Val::Int(c.rs)),
            (k.cs, Val::Int(c.cs)),
            (k.header, Val::Bool(c.header)),
            (k.kids, Val::List(c.kids)),
            (k.bv, Self::bv_val(c.bv)),
        ];
        if let Some(s) = &c.shade {
            items.push((k.shade, Val::Str(s.clone())));
        }
        self.ir.new_node(items)
    }
    fn mk_table(&mut self, grid: &[Vec<Cell>], ncols: i64, page: i64, cont: Option<bool>) -> NId {
        let mut rows: Vec<Val> = Vec::with_capacity(grid.len());
        for g in grid {
            let mut r: Vec<Val> = Vec::with_capacity(g.len());
            for c in g {
                let n = self.mk_cell(c);
                r.push(Val::Node(n));
            }
            rows.push(Val::List(self.ir.new_list(r)));
        }
        let rl = self.ir.new_list(rows);
        let k = &self.k;
        let mut items = vec![(k.t, vstr("table")), (k.rows, Val::List(rl)), (k.ncols, Val::Int(ncols)), (k.kind, vstr("native")), (k.page, Val::Int(page))];
        if let Some(c) = cont {
            items.push((k.cont, Val::Bool(c)));
        }
        self.ir.new_node(items)
    }

    fn drop_spacer_rows(&self, grid: Vec<Vec<Cell>>) -> Vec<Vec<Cell>> {
        let n = grid.len();
        let mut out = vec![];
        for g in grid {
            let empty = g.iter().all(|c| self.cell_empty(c));
            let borderless = g.iter().all(|c| c.bv.map_or(false, |b| !b[2] && !b[3]));
            if !g.is_empty() && empty && borderless && n > 2 && !g.iter().any(|c| c.rs > 1) {
                continue;
            }
            out.push(g);
        }
        out
    }

    fn drop_slivers(&mut self, tbl: N<'a>, grid: &mut Vec<Vec<Cell>>, ncols: i64) -> R<i64> {
        let mut widths: Vec<f64> = vec![];
        for el in tbl.descendants().filter(|x| x.is_element() && ln(*x) == "table-column") {
            if owner_table(el).map_or(false, |p| p.id() == tbl.id()) {
                let w = self.st.prop(a(el, "style-name"), |s| s.colw).unwrap_or(0.0);
                let n = pint(a(el, "number-columns-repeated"), 1)?.min(1024);
                for _ in 0..n.max(0) {
                    widths.push(w);
                }
            }
        }
        let tot: f64 = widths.iter().sum();
        if widths.len() as i64 != ncols || tot <= 0.0 {
            return Ok(ncols);
        }
        let mut full: HashSet<i64> = HashSet::new();
        for g in grid.iter() {
            for c in g {
                if c.cs == 1 && !self.ir.list(c.kids).is_empty() {
                    full.insert(c.c);
                }
            }
        }
        let thr = if self.fl.sliver24o { 0.01 } else { 0.015 };
        let drop: HashSet<i64> = widths.iter().enumerate().filter(|(j, w)| **w < thr * tot && !full.contains(&(*j as i64))).map(|(j, _)| j as i64).collect();
        if drop.is_empty() || drop.len() as i64 >= ncols {
            return Ok(ncols);
        }
        let mut newc: HashMap<i64, i64> = HashMap::new();
        let mut kk = 0;
        for j in 0..ncols {
            newc.insert(j, kk);
            if !drop.contains(&j) {
                kk += 1;
            }
        }
        for g in grid.iter_mut() {
            let mut keep: Vec<Cell> = vec![];
            for mut c in g.drain(..) {
                let covered: Vec<i64> = (c.c..c.c + c.cs).filter(|j| !drop.contains(j)).collect();
                if covered.is_empty() {
                    continue;
                }
                c.cs = covered.len() as i64;
                c.c = newc[&covered[0]];
                keep.push(c);
            }
            *g = keep;
        }
        Ok(ncols - drop.len() as i64)
    }

    fn table(&mut self, tbl: N<'a>, ctx: &mut Ctx) -> R<Tbl> {
        self.depth += 1;
        if self.depth > 150 {
            bail!("odt: deep");
        }
        let r = self.table0(tbl, ctx);
        self.depth -= 1;
        r
    }

    fn table0(&mut self, tbl: N<'a>, ctx: &mut Ctx) -> R<Tbl> {
        let page0 = ctx.page;
        let mut rows: Vec<N<'a>> = vec![];
        let mut hdr: HashSet<u32> = HashSet::new();
        let mut has_spb = false;
        for el in tbl.descendants().filter(|x| x.is_element()) {
            match ln(el) {
                "table-row" => {
                    if owner_table(el).map_or(false, |p| p.id() == tbl.id()) {
                        rows.push(el);
                    }
                }
                "table-header-rows" => {
                    for r in el.children().filter(|x| x.is_element()) {
                        hdr.insert(r.id());
                    }
                }
                "soft-page-break" => has_spb = true,
                _ => {}
            }
        }
        let mut grid: Vec<Vec<Cell>> = vec![];
        let mut occ: HashSet<(i64, i64)> = HashSet::new();
        for (r, tr) in rows.iter().enumerate() {
            let r = r as i64;
            let mut c = 0i64;
            let mut row: Vec<Cell> = vec![];
            for tc in tr.children().filter(|x| x.is_element()) {
                if ln(tc) != "table-cell" {
                    continue;
                }
                while occ.contains(&(r, c)) {
                    c += 1;
                }
                let cs = pint(a(tc, "number-columns-spanned"), 1)?;
                let rs = pint(a(tc, "number-rows-spanned"), 1)?;
                let mut kids: Vec<Val> = vec![];
                ctx.nonum += 1;
                self.container(Some(tc), ctx, &mut kids, false)?;
                ctx.nonum -= 1;
                if kids.is_empty() && self.fl.odfval {
                    let vt = a(tc, "value-type").unwrap_or("");
                    let an = match vt {
                        "date" => "date-value",
                        "time" => "time-value",
                        "boolean" => "boolean-value",
                        _ => "value",
                    };
                    let v = a(tc, an).unwrap_or("");
                    if !v.is_empty() {
                        let p = self.node(vec![(self.k.t, vstr("p")), (self.k.text, vstr(v)), (self.k.role, vstr("paragraph")), (self.k.page, Val::Int(ctx.page))]);
                        kids = vec![Val::Node(p)];
                    }
                }
                let sn = a(tc, "style-name");
                let bv = self.st.prop(sn, |s| s.bv);
                let shade = self.st.prop(sn, |s| s.shade.clone()).filter(|s| !s.is_empty());
                let kl = self.ir.new_list(kids);
                row.push(Cell { r, c, rs, cs, header: hdr.contains(&tr.id()), kids: kl, bv, shade });
                for aa in 0..rs {
                    for bb in 0..cs {
                        occ.insert((r + aa, c + bb));
                    }
                }
                c += cs;
            }
            grid.push(row);
        }
        if !grid.iter().any(|g| !g.is_empty()) {
            return Ok(Tbl::None);
        }
        let mut ncols = grid.iter().flatten().map(|x| x.c + x.cs).max().unwrap_or(0);
        if self.fl.odfsliver {
            ncols = self.drop_slivers(tbl, &mut grid, ncols)?;
        }
        let any_rs = |g: &Vec<Vec<Cell>>| g.iter().flatten().any(|c| c.rs > 1);
        if !any_rs(&grid) && !has_spb {
            let n0 = grid.len();
            let keep = self.drop_spacer_rows(std::mem::take(&mut grid));
            grid = keep;
            if grid.len() != n0 {
                for (ri, g) in grid.iter_mut().enumerate() {
                    for c in g.iter_mut() {
                        c.r = ri as i64;
                    }
                }
            }
        }
        if self.fl.odttailrows && grid.len() > 2 && !any_rs(&grid) && !has_spb {
            let mut n = grid.len();
            while n > 1 && grid[n - 1].iter().all(|c| self.cell_empty(c)) {
                n -= 1;
            }
            if n < grid.len() && !grid[0].iter().all(|c| self.cell_empty(c)) {
                grid.truncate(n);
            }
        }
        let mut breaks: Vec<usize> = vec![];
        if has_spb {
            for (k, tr) in rows.iter().enumerate() {
                if k > 0 {
                    if let Some(p) = tr.prev_sibling_element() {
                        if ln(p) == "soft-page-break" {
                            breaks.push(k);
                        }
                    }
                }
            }
        }
        breaks.retain(|&k| !grid.iter().flatten().any(|c| c.r < k as i64 && (k as i64) < c.r + c.rs));
        if !breaks.is_empty() {
            breaks = self.page_cut_keep(&grid, &breaks)?;
        }
        if !breaks.is_empty() {
            let mut nh = rows.iter().filter(|tr| hdr.contains(&tr.id())).count();
            if self.fl.tbhdrall && nh >= breaks[0] {
                nh = 0;
            }
            let mut parts: Vec<NId> = vec![];
            let mut last = 0usize;
            let n = grid.len();
            let mut ks = breaks.clone();
            ks.push(n);
            for k in ks {
                let k = k.min(n);
                let lo = last.min(k);
                let mut seg: Vec<Vec<Cell>> = Vec::new();
                if last != 0 && nh != 0 && !self.fl.tabhdr24 {
                    for g in grid.iter().take(nh) {
                        seg.push(g.clone());
                    }
                }
                for g in grid[lo..k].iter() {
                    seg.push(g.clone());
                }
                for (ri, g) in seg.iter_mut().enumerate() {
                    for c in g.iter_mut() {
                        c.r = ri as i64;
                    }
                }
                let t = self.mk_table(&seg, ncols, ctx.page, Some(last != 0));
                parts.push(t);
                if k < n {
                    ctx.page += 1;
                }
                last = k;
            }
            return Ok(Tbl::Multi(parts));
        }
        if self.fl.odttitlebox && grid.len() == 1 && grid[0].len() == 1 && grid[0][0].rs == 1 && grid[0][0].cs == 1 {
            let kl = grid[0][0].kids;
            let vs: Vec<Val> = self.ir.list(kl).clone();
            let ne: Vec<NId> = vs.iter().map(Self::nid).filter(|n| self.is_t(*n, "p") && !strip(self.tstr(*n)).is_empty()).collect();
            if ne.len() == 1 && vs.iter().map(Self::nid).all(|n| n == ne[0] || (self.is_t(n, "p") && strip(self.tstr(n)).is_empty())) {
                self.ir.set(ne[0], self.k.bxn, Val::Int(1));
            }
        }
        let page = if self.fl.tabpage0 { page0 } else { ctx.page };
        Ok(Tbl::One(self.mk_table(&grid, ncols, page, None)))
    }

    fn page_dim(&mut self, which: &str) -> R<f64> {
        let cache = if which == "page-width" { self.page_w } else { self.page_h };
        if let Some(v) = cache {
            return Ok(v);
        }
        let mut res = 0.0;
        'o: for root in [self.styles_root, Some(self.content)].iter().flatten() {
            for e in root.descendants().filter(|x| x.is_element() && ln(*x) == "page-layout-properties") {
                if let Some(v) = a(e, which) {
                    if !v.is_empty() {
                        res = length_pt(Some(v))?;
                        break 'o;
                    }
                }
            }
        }
        if which == "page-width" {
            self.page_w = Some(res);
        } else {
            self.page_h = Some(res);
        }
        Ok(res)
    }

    fn tb_sig(&mut self, tb: N<'a>, fr: Option<N<'a>>) -> R<Option<String>> {
        if let Some(fr) = fr {
            let w = length_pt(a(fr, "width"))?;
            let h = length_pt(a(fr, "height"))?;
            let x = length_pt(a(fr, "x"))?;
            let pw = self.page_dim("page-width")?;
            if w == 0.0 || h == 0.0 || pw == 0.0 || h < 3.0 * w || !(x >= 0.85 * pw || x + w <= 0.1 * pw) {
                return Ok(None);
            }
        }
        let mut ps: Vec<N> = vec![];
        for x in tb.descendants().filter(|x| x.is_element()) {
            if matches!(ln(x), "p" | "h") {
                ps.push(x);
            }
            if x.id() != tb.id() && matches!(ln(x), "table" | "frame" | "list") {
                return Ok(None);
            }
        }
        if ps.len() != 1 {
            return Ok(None);
        }
        let tx = py_split_ws(&itertext(ps[0])).collect::<Vec<_>>().join(" ");
        let l = clen(&tx);
        Ok(if (3..=90).contains(&l) { Some(tx.to_lowercase()) } else { None })
    }

    fn scan_rep_tb(&mut self, body: N<'a>) -> R<()> {
        let mut cnt: HashMap<String, HashSet<i64>> = HashMap::new();
        let mut pg = 1i64;
        for fr in body.descendants().filter(|x| x.is_element()) {
            let n = ln(fr);
            if n == "soft-page-break" || (matches!(n, "p" | "h") && self.st.prop(a(fr, "style-name"), |s| s.brk) == Some(true)) {
                pg += 1;
            } else if n == "frame" {
                if let Some(tb) = child(Some(fr), "text-box") {
                    if let Some(sg) = self.tb_sig(tb, Some(fr))? {
                        cnt.entry(sg).or_default().insert(pg);
                    }
                }
            }
        }
        self.rep_tb = cnt.into_iter().filter(|(_, v)| v.len() >= 3).map(|(k, _)| k).collect();
        Ok(())
    }

    fn frame(&mut self, fr: N<'a>, ctx: &mut Ctx) -> R<Vec<Val>> {
        let mut out: Vec<Val> = vec![];
        let mut tparts: Vec<String> = vec![];
        for x in fr.children().filter(|x| x.is_element()) {
            if matches!(ln(x), "title" | "desc") {
                let t = xmlt::text(x);
                if !t.is_empty() {
                    tparts.push(t);
                }
            }
        }
        let title = strip(&tparts.join(" ")).to_string();
        let tb = child(Some(fr), "text-box");
        if let Some(tb) = tb {
            if !self.rep_tb.is_empty() {
                if let Some(sg) = self.tb_sig(tb, Some(fr))? {
                    if self.rep_tb.contains(&sg) {
                        let y = length_pt(a(fr, "y"))?;
                        let ph = self.page_dim("page-height")?;
                        let kind = if ph != 0.0 && y != 0.0 && y >= ph / 2.0 { "footer" } else { "header" };
                        let t = py_split_ws(&itertext(tb)).collect::<Vec<_>>().join(" ");
                        self.chrome_out.push((kind.to_string(), t));
                        return Ok(out);
                    }
                }
            }
        }
        if let Some(tb) = tb {
            let mut kids: Vec<Val> = vec![];
            let at = self.place(fr)?;
            let here = self.npara;
            ctx.nonum += 1;
            self.container(Some(tb), ctx, &mut kids, false)?;
            self.npara = here;
            ctx.nonum -= 1;
            let ne: Vec<NId> = kids.iter().map(Self::nid).filter(|n| self.is_t(*n, "p") && !strip(self.tstr(*n)).is_empty()).collect();
            if ne.len() == 1 && kids.iter().map(Self::nid).all(|n| n == ne[0] || (self.is_t(n, "p") && strip(self.tstr(n)).is_empty())) && self.fl.odttitlebox {
                self.ir.set(ne[0], self.k.bxn, Val::Int(1));
            }
            if !kids.is_empty() {
                let kl = self.ir.new_list(kids);
                let b = self.node(vec![(self.k.t, vstr("box")), (self.k.kids, Val::List(kl)), (self.k.shape, vstr("textbox")), (self.k.page, Val::Int(ctx.page))]);
                if let Some(at) = at {
                    self.ir.set(b, sym("at"), at);
                }
                out.push(Val::Node(b));
            }
            return Ok(out);
        }
        if let Some(obj) = child(Some(fr), "object") {
            let href = object_href(obj);
            if let Some(&sub) = self.objs.get(&href) {
                if xmlt::desc(Some(sub), "chart").is_some() {
                    let src = if href.is_empty() { Val::None } else { vstr(&href) };
                    let mut alt = title.clone();
                    let mut data: Option<NId> = None;
                    if let Some(t) = xmlt::desc(Some(sub), "table") {
                        match self.table(t, &mut Ctx::new())? {
                            Tbl::None => {}
                            Tbl::One(n) => {
                                self.ir.set(n, self.k.kind, vstr("chart data"));
                                data = Some(n);
                            }
                            Tbl::Multi(_) => bail!("odt: chart table in pieces"),
                        }
                    }
                    if let Some(ttl) = xmlt::desc(Some(sub), "title") {
                        if alt.is_empty() {
                            let parts: Vec<String> = ttl.descendants().filter(|x| x.is_element()).map(|x| xmlt::text(x)).filter(|x| !x.is_empty()).collect();
                            alt = strip(&parts.join(" ")).to_string();
                        }
                    }
                    let f = self.node(vec![(self.k.t, vstr("figure")), (self.k.kind, vstr("chart")), (self.k.alt, vstr(&alt)), (self.k.src, src), (self.k.page, Val::Int(ctx.page))]);
                    if let Some(n) = data {
                        self.ir.set(f, sym("data"), Val::Node(n));
                    }
                    out.push(Val::Node(f));
                    return Ok(out);
                }
                if xmlt::desc(Some(sub), "math").is_some() {
                    bail!("odt: embedded formula object");
                }
            }
            let src = if href.is_empty() { Val::None } else { vstr(&href) };
            let f = self.node(vec![(self.k.t, vstr("figure")), (self.k.kind, vstr("ole")), (self.k.alt, vstr(&title)), (self.k.src, src), (self.k.page, Val::Int(ctx.page))]);
            out.push(Val::Node(f));
            return Ok(out);
        }
        if let Some(img) = child(Some(fr), "image") {
            let src = a(img, "href").map_or(Val::None, vstr);
            let f = self.node(vec![(self.k.t, vstr("figure")), (self.k.kind, vstr("image")), (self.k.alt, vstr(&title)), (self.k.src, src), (self.k.page, Val::Int(ctx.page))]);
            if let (Some(w), Some(h)) = (size_unit(a(fr, "width").unwrap_or(""))?, size_unit(a(fr, "height").unwrap_or(""))?) {
                if w.1 == h.1 && 0.0 < 10.0 * h.0 && 10.0 * h.0 <= w.0 {
                    self.set_true(f, sym("_bar"));
                }
            }
            out.push(Val::Node(f));
        }
        Ok(out)
    }

    fn tmp_text(&self, tmp: &[Val]) -> String {
        let mut parts: Vec<&str> = vec![];
        for b in tmp {
            let n = Self::nid(b);
            if self.is_t(n, "p") {
                parts.push(self.tstr(n));
            }
        }
        strip(&parts.join("\n")).to_string()
    }

    fn first_is_content(&mut self, mp: N<'a>, part: N<'a>, txt: &str) -> R<bool> {
        let lines = txt.split('\n').filter(|x| !strip(x).is_empty()).count();
        if lines <= 2 && mark_search(txt)? && clen(txt) < 60 {
            return Ok(false);
        }
        if rx10_full(txt)? || rx11_full(txt)? {
            return Ok(false);
        }
        if !rx12_search(txt) {
            return Ok(false);
        }
        let base = ln(part).split('-').next().unwrap_or("");
        for o in mp.children().filter(|x| x.is_element()) {
            if ln(o) == base {
                let mut tmp = vec![];
                self.container(Some(o), &mut Ctx::new(), &mut tmp, false)?;
                let t2 = self.tmp_text(&tmp);
                let same_num = |x: &str| {
                    let mut o = String::with_capacity(x.len());
                    let mut run = false;
                    for c in x.chars() {
                        let d = rd_(c);
                        if !d {
                            o.push(c);
                        } else if !run {
                            o.push('0');
                        }
                        run = d;
                    }
                    o
                };
                if !t2.is_empty() && (t2 == txt || self.fl.odtfirstnum && same_num(&t2) == same_num(txt)) {
                    return Ok(false);
                }
            }
        }
        Ok(true)
    }

    fn first_master(&mut self, mps: &[N<'a>]) -> R<Option<N<'a>>> {
        if mps.len() < 2 {
            return Ok(None);
        }
        let mut names: HashMap<Option<&'a str>, &'a str> = HashMap::new();
        for src in [Some(self.content), self.styles_root].iter().flatten() {
            for st in src.descendants().filter(|x| x.is_element()) {
                if ln(st) == "style" {
                    if let Some(m) = a(st, "master-page-name") {
                        if !m.is_empty() {
                            names.insert(a(st, "name"), m);
                        }
                    }
                }
            }
        }
        let body = body_of(self.content, self.fl.odtbodyns);
        if let Some(body) = body {
            for el in body.descendants().filter(|x| x.is_element()) {
                if matches!(ln(el), "p" | "h" | "table") {
                    if let Some(mn) = names.get(&a(el, "style-name")) {
                        for m in mps {
                            if a(*m, "name") == Some(*mn) {
                                return Ok(Some(*m));
                            }
                        }
                    }
                    break;
                }
            }
        }
        Ok(None)
    }

    fn mp_title_ok(&mut self, mps: &[N<'a>], mp: N<'a>, txt: &str) -> R<bool> {
        if clen(txt) < 40 || mark_search(txt)? || !rx12_search(txt) {
            return Ok(false);
        }
        let norm = |t: &str| -> String { strip_ws_lower(t) };
        for o in mps {
            if o.id() == mp.id() {
                continue;
            }
            let h = match child(Some(*o), "header") {
                Some(h) => h,
                None => continue,
            };
            let mut tmp = vec![];
            self.container(Some(h), &mut Ctx::new(), &mut tmp, false)?;
            let mut s = String::new();
            for b in &tmp {
                let n = Self::nid(b);
                if self.is_t(n, "p") {
                    s.push_str(self.tstr(n));
                }
            }
            if norm(&s) == norm(txt) {
                return Ok(false);
            }
        }
        Ok(true)
    }

    fn chrome(&mut self) -> R<Vec<Val>> {
        let mut out: Vec<Val> = vec![];
        let sr = match self.styles_root {
            Some(s) => s,
            None => return Ok(out),
        };
        let mps: Vec<N<'a>> = sr.descendants().filter(|x| x.is_element() && ln(*x) == "master-page").collect();
        let fmp = if self.fl.odtmaster { self.first_master(&mps)? } else { None };
        if mps.is_empty() {
            return Ok(out);
        }
        let mp = fmp.unwrap_or(mps[0]);
        for part in mp.children().filter(|x| x.is_element()) {
            let pn = ln(part);
            if !matches!(pn, "header" | "footer" | "header-first" | "footer-first") {
                continue;
            }
            let mut tmp = vec![];
            self.container(Some(part), &mut Ctx::new(), &mut tmp, false)?;
            let txt = self.tmp_text(&tmp);
            let role = if pn.starts_with("header") { "header" } else { "footer" };
            if !txt.is_empty() {
                let st = self.node(vec![]);
                let blk = self.node(vec![(self.k.t, vstr("p")), (self.k.text, vstr(&txt)), (self.k.role, vstr(role)), (self.k.style, Val::Node(st)), (self.k.page, Val::Int(1))]);
                let mut first_hf = false;
                if self.fl.odtfirst && pn.ends_with("-first") && self.first_is_content(mp, part, &txt)? {
                    self.ir.set(blk, self.k.role, vstr("paragraph"));
                    self.ir.set(blk, self.k.first_hf, vstr(role));
                    first_hf = true;
                }
                if fmp.is_some() && pn == "header" && !first_hf && self.mp_title_ok(&mps, mp, &txt)? {
                    self.set_true(blk, self.k.mp_cand);
                }
                out.push(Val::Node(blk));
            }
            for fr in part.descendants().filter(|x| x.is_element() && ln(*x) == "frame") {
                if child(Some(fr), "image").is_some() && role == "header" {
                    let bs = self.frame(fr, &mut Ctx::new())?;
                    for b in bs {
                        if let Val::Node(n) = b {
                            let n2 = self.ir.dict_copy(n);
                            self.ir.set(n2, self.k.page, Val::Int(1));
                            self.ir.set(n2, self.k.hdr_rep, Val::Bool(pn == "header"));
                            out.push(Val::Node(n2));
                        }
                    }
                }
            }
        }
        Ok(out)
    }

    fn read_text(&mut self, _hc: &mut Hc) -> R<(Vec<Val>, i64)> {
        let mut ctx = Ctx::new();
        ctx.main = true;
        let body = body_of(self.content, self.fl.odtbodyns);
        if self.fl.odtrunhdr {
            if let Some(b) = body {
                self.scan_rep_tb(b)?;
            }
        }
        let mut blocks = self.chrome()?;
        let kf = self.k.first_hf;
        let is_ff = |s: &Self, v: &Val| -> bool { matches!(s.ir.get(Self::nid(v), kf), Some(Val::Str(x)) if &**x == "footer") };
        let ff: Vec<Val> = blocks.iter().filter(|b| is_ff(self, b)).cloned().collect();
        if !ff.is_empty() {
            blocks.retain(|b| !is_ff(self, b));
        }
        let n_chrome = blocks.len();
        self.container(body, &mut ctx, &mut blocks, true)?;
        for i in 0..n_chrome {
            let n = Self::nid(&blocks[i]);
            if self.ir.gtruthy(n, self.k.mp_cand) {
                let b = body.ok_or_else(|| crate::util::Bail("odt: body".into()))?;
                let bt = strip_ws_lower(&itertext(b));
                let tt = strip_ws_lower(self.tstr(n));
                let tc: Vec<char> = tt.chars().collect();
                let h = tc.len() / 2;
                let s2: String = tc[h..].iter().collect();
                let s1: String = tc[..h].iter().collect();
                if !bt.contains(&s2) && !bt.contains(&s1) {
                    self.ir.set(n, self.k.role, vstr("heading"));
                    self.ir.set(n, self.k.level, Val::Int(1));
                    self.ir.set(n, self.k.first_hf, vstr("header"));
                }
            }
        }
        for b in ff {
            let at = (n_chrome..blocks.len()).find(|&i| self.page_of(Self::nid(&blocks[i])) >= 2).unwrap_or(blocks.len());
            blocks.insert(at, b);
        }
        if self.fl.odtbrk0 && !self.fl.odtturn {
            let all2 = blocks.len() > n_chrome && blocks[n_chrome..].iter().all(|b| self.page_of(Self::nid(b)) >= 2);
            if all2 {
                for i in n_chrome..blocks.len() {
                    let n = Self::nid(&blocks[i]);
                    let p = self.page_of(n);
                    self.ir.set(n, self.k.page, Val::Int(p - 1));
                }
                ctx.page = (ctx.page - 1).max(1);
            }
        }
        blocks.extend(std::mem::take(&mut ctx.endnotes));
        let hbs: Vec<Val> = blocks[..n_chrome].iter().filter(|b| self.ir.gtruthy(Self::nid(b), self.k.hdr_rep)).cloned().collect();
        for hb in hbs {
            for pg in 2..=ctx.page {
                let at = (n_chrome..blocks.len()).find(|&i| self.page_of(Self::nid(&blocks[i])) >= pg).unwrap_or(blocks.len());
                let n2 = self.ir.dict_copy(Self::nid(&hb));
                self.ir.set(n2, self.k.page, Val::Int(pg));
                blocks.insert(at, Val::Node(n2));
            }
        }
        Ok((blocks, ctx.page))
    }
}

pub(crate) fn no_comments(t: &str) -> std::borrow::Cow<'_, str> {
    if !t.contains("<!--") || t.contains("<![CDATA[") || t.contains("<!DOCTYPE") {
        return t.into();
    }
    let mut out = String::with_capacity(t.len());
    let mut rest = t;
    while let Some(a) = rest.find("<!--") {
        let Some(e) = rest[a + 4..].find("-->") else { return t.into() };
        let after = &rest[a + 4 + e + 3..];
        if !(a == 0 && out.ends_with('>') || rest[..a].ends_with('>')) || !after.starts_with('<') {
            return t.into();
        }
        out.push_str(&rest[..a]);
        rest = after;
    }
    out.push_str(rest);
    out.into()
}

fn object_href(obj: N) -> String {
    a(obj, "href").unwrap_or("").trim_start_matches(|c| c == '.' || c == '/').trim_end_matches('/').to_string()
}

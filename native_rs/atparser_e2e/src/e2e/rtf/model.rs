// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use crate::tir::ir::*;
use crate::tir::sym::*;
use std::rc::Rc;

pub struct PInfo {
    pub left: i64,
    pub align: &'static str,
    pub style_name: Option<String>,
}
pub struct ListInfo {
    pub level: i64,
    pub ordered: bool,
    pub marker: String,
}
pub struct Tabs {
    pub gaps: Vec<i64>,
    pub lead: i64,
    pub stops: Vec<(f64, char)>,
    pub every: f64,
    pub start: f64,
    pub face: String,
}
pub fn stated(raw: &str, stops: &[(f64, char)], every: f64, start: f64, hang: Option<f64>, face: String) -> Tabs {
    let body = crate::util::strip(raw);
    let head = &raw[..raw.len() - crate::util::lstrip(raw).len()];
    let mut gaps: Vec<i64> = vec![];
    let mut run = 0i64;
    for ch in body.chars() {
        if ch == '\t' {
            run += 1;
        } else if run > 0 {
            gaps.push(run);
            run = 0;
        }
    }
    if run > 0 {
        gaps.push(run);
    }
    let mut stops = stops.to_vec();
    if let Some(h) = hang {
        if h > start {
            stops.push((h, 'l'));
        }
    }
    stops.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal).then(a.1.cmp(&b.1)));
    stops.dedup();
    Tabs { gaps, lead: head.matches('\t').count() as i64, stops, every, start, face }
}
pub fn tabs_val(ir: &mut Ir, t: &Tabs) -> Val {
    let gaps = ir.new_list(t.gaps.iter().map(|&g| Val::Int(g)).collect());
    let stops = ir.new_list(t.stops.iter().map(|&(a, k)| Val::Tuple(Rc::new(vec![Val::Float(a), vstr(k.encode_utf8(&mut [0u8; 4]))]))).collect());
    let n = ir.new_node(vec![(sym("gaps"), Val::List(gaps)), (sym("lead"), Val::Int(t.lead)), (sym("stops"), Val::List(stops)), (sym("every"), Val::Float(t.every)), (sym("start"), Val::Float(t.start)), (sym("face"), vstr(&t.face))]);
    Val::Node(n)
}
#[derive(Clone, Default)]
pub struct PBlk {
    pub text: String,
    pub role: &'static str,
    pub style: Option<(f64, bool)>,
    pub page: i64,
    pub full: bool,
    pub links: Option<Rc<Vec<(String, String)>>>,
    pub pinfo: Option<Rc<PInfo>>,
    pub cols: Option<Vec<String>>,
    pub is_title: bool,
    pub outline: Option<i64>,
    pub list: Option<Rc<ListInfo>>,
    pub nkey: Option<(i64, i64)>,
    pub outline_last: bool,
    pub face: Option<(bool, bool, bool)>,
    pub tabs: Option<Rc<Tabs>>,
    pub authlv: Option<i64>,
    pub gap: Option<i64>,
    pub shp: Option<i64>,
    pub at: Option<Rc<((i64, Vec<String>), [i64; 4])>>,
    pub shp_line: Option<i64>,
}
pub struct Cell {
    pub r: i64,
    pub c: i64,
    pub rs: i64,
    pub cs: i64,
    pub kids: Vec<Blk>,
    pub bv: Option<[bool; 4]>,
    pub shade: Option<String>,
    pub fill: Option<String>,
}
pub struct TBlk {
    pub rows: Vec<Vec<Cell>>,
    pub ncols: i64,
    pub page: i64,
    pub gapafter: i64,
}
pub struct Fig {
    pub alt: String,
    pub src: Option<String>,
    pub page: i64,
    pub bar: bool,
}
pub struct Eq {
    pub latex: String,
    pub page: i64,
}
pub enum Blk {
    E(Eq),
    P(PBlk),
    T(TBlk),
    F(Fig),
}

pub struct Em<'a> {
    pub ir: &'a mut Ir,
    pinfo: Vec<(*const PInfo, Val)>,
    links: Vec<(*const Vec<(String, String)>, Val)>,
    list: Vec<(*const ListInfo, Val)>,
    k_is_title: Sym,
    s_p: Val,
    s_paragraph: Val,
}
fn s(x: &str) -> Val {
    vstr(x)
}
impl<'a> Em<'a> {
    pub fn new(ir: &'a mut Ir) -> Em<'a> {
        Em { ir, pinfo: vec![], links: vec![], list: vec![], k_is_title: sym("is_title"), s_p: vstr("p"), s_paragraph: vstr("paragraph") }
    }
    fn pinfo_val(&mut self, p: &Rc<PInfo>) -> Val {
        let key = Rc::as_ptr(p);
        let shared = Rc::strong_count(p) > 1;
        if shared {
            if let Some(e) = self.pinfo.iter().find(|e| e.0 == key) {
                return e.1.clone();
            }
        }
        let mut it = vec![(LEFT, Val::Int(p.left)), (ALIGN, s(p.align))];
        if let Some(n) = &p.style_name {
            it.push((STYLE_NAME, s(n)));
        }
        let v = Val::Node(self.ir.new_node(it));
        if shared {
            self.pinfo.push((key, v.clone()));
        }
        v
    }
    fn links_val(&mut self, l: &Rc<Vec<(String, String)>>) -> Val {
        let key = Rc::as_ptr(l);
        let shared = Rc::strong_count(l) > 1;
        if shared {
            if let Some(e) = self.links.iter().find(|e| e.0 == key) {
                return e.1.clone();
            }
        }
        let items: Vec<Val> = l.iter().map(|(a, b)| Val::Tuple(Rc::new(vec![s(a), s(b)]))).collect();
        let v = Val::List(self.ir.new_list(items));
        if shared {
            self.links.push((key, v.clone()));
        }
        v
    }
    fn list_val(&mut self, l: &Rc<ListInfo>) -> Val {
        let key = Rc::as_ptr(l);
        let shared = Rc::strong_count(l) > 1;
        if shared {
            if let Some(e) = self.list.iter().find(|e| e.0 == key) {
                return e.1.clone();
            }
        }
        let v = Val::Node(self.ir.new_node(vec![(LEVEL, Val::Int(l.level)), (ORDERED, Val::Bool(l.ordered)), (MARKER, s(&l.marker)), (EXPLICIT, Val::Bool(true))]));
        if shared {
            self.list.push((key, v.clone()));
        }
        v
    }
    pub fn blk(&mut self, b: &Blk) -> Val {
        match b {
            Blk::P(p) => {
                let mut it: Vec<(Sym, Val)> = Vec::with_capacity(12);
                it.push((T, self.s_p.clone()));
                it.push((TEXT, s(&p.text)));
                it.push((ROLE, if p.role == "paragraph" { self.s_paragraph.clone() } else { s(p.role) }));
                let st = match p.style {
                    Some((sz, bd)) => {
                        let mut v = vec![(SIZE, Val::Float(sz)), (BOLD, Val::Bool(bd))];
                        if let Some((it_, ul, ub)) = p.face {
                            v.push((sym("italic"), Val::Bool(it_)));
                            v.push((sym("underline"), Val::Bool(ul)));
                            if ub {
                                v.push((sym("ulbold"), Val::Bool(true)));
                            }
                        }
                        self.ir.new_node(v)
                    }
                    None => self.ir.new_node(vec![]),
                };
                it.push((STYLE, Val::Node(st)));
                it.push((PAGE, Val::Int(p.page)));
                if p.full {
                    let lv = match &p.links {
                        Some(l) => self.links_val(l),
                        None => Val::None,
                    };
                    it.push((LINKS, lv));
                    let pv = match &p.pinfo {
                        Some(pi) => self.pinfo_val(pi),
                        None => Val::None,
                    };
                    it.push((PINFO, pv));
                    if let Some(c) = &p.cols {
                        let l = self.ir.new_list(c.iter().map(|x| s(x)).collect());
                        it.push((COLS, Val::List(l)));
                    }
                    if let Some(t) = &p.tabs {
                        let v = tabs_val(self.ir, t);
                        it.push((sym("tabs"), v));
                    }
                    if p.is_title {
                        it.push((self.k_is_title, Val::Bool(true)));
                    }
                    if !p.outline_last {
                        if let Some(o) = p.outline {
                            it.push((OUTLINE, Val::Int(o)));
                        }
                    }
                    if let Some(a) = p.authlv {
                        it.push((sym("_authlv"), Val::Int(a)));
                    }
                    if let Some(l) = &p.list {
                        let v = self.list_val(l);
                        it.push((LIST, v));
                    }
                    if let Some((a, b)) = p.nkey {
                        it.push((NKEY, Val::Tuple(Rc::new(vec![Val::Int(a), Val::Int(b)]))));
                    }
                    if let Some(g) = p.gap {
                        it.push((sym("gap"), Val::Int(g)));
                    }
                    if let Some(n) = p.shp {
                        it.push((sym("shp"), Val::Int(n)));
                    }
                    if let Some(a) = &p.at {
                        let mut from = vec![Val::Int((a.0).0)];
                        from.extend((a.0).1.iter().map(|x| s(x)));
                        let mut v = vec![Val::Tuple(Rc::new(from))];
                        v.extend(a.1.iter().map(|&x| Val::Int(x)));
                        it.push((sym("at"), Val::Tuple(Rc::new(v))));
                    }
                    if let Some(n) = p.shp_line {
                        it.push((sym("_shp"), Val::Int(n)));
                    }
                    if p.outline_last {
                        if let Some(o) = p.outline {
                            it.push((OUTLINE, Val::Int(o)));
                        }
                    }
                }
                Val::Node(self.ir.new_node(it))
            }
            Blk::E(e) => {
                let it = vec![(T, s("eq")), (sym("latex"), s(&e.latex)), (sym("display"), Val::Bool(true)), (PAGE, Val::Int(e.page))];
                Val::Node(self.ir.new_node(it))
            }
            Blk::F(f) => {
                let mut it = vec![
                    (T, s("figure")),
                    (KIND, s("image")),
                    (ALT, s(&f.alt)),
                    (SRC, match &f.src {
                        Some(x) => s(x),
                        None => Val::None,
                    }),
                    (PAGE, Val::Int(f.page)),
                ];
                if f.bar {
                    it.push((sym("_bar"), Val::Bool(true)));
                }
                Val::Node(self.ir.new_node(it))
            }
            Blk::T(t) => {
                let mut rows: Vec<Val> = Vec::with_capacity(t.rows.len());
                for row in &t.rows {
                    let mut cells: Vec<Val> = Vec::with_capacity(row.len());
                    for c in row {
                        let kids = self.list(&c.kids);
                        let mut it = vec![(R, Val::Int(c.r)), (C, Val::Int(c.c)), (RS, Val::Int(c.rs)), (CS, Val::Int(c.cs)), (HEADER, Val::Bool(false)), (KIDS, Val::List(kids))];
                        if let Some(b) = c.bv {
                            it.push((BV, Val::Tuple(Rc::new(b.iter().map(|x| Val::Bool(*x)).collect()))));
                        }
                        if let Some(x) = &c.shade {
                            it.push((SHADE, s(x)));
                        }
                        if let Some(x) = &c.fill {
                            it.push((FILL, s(x)));
                        }
                        cells.push(Val::Node(self.ir.new_node(it)));
                    }
                    rows.push(Val::List(self.ir.new_list(cells)));
                }
                let rl = self.ir.new_list(rows);
                let mut it = vec![(T, s("table")), (ROWS, Val::List(rl)), (NCOLS, Val::Int(t.ncols)), (KIND, s("native")), (PAGE, Val::Int(t.page))];
                if t.gapafter != 0 {
                    it.push((sym("_gapafter"), Val::Int(t.gapafter)));
                }
                Val::Node(self.ir.new_node(it))
            }
        }
    }
    pub fn list(&mut self, bs: &[Blk]) -> LId {
        let v: Vec<Val> = bs.iter().map(|b| self.blk(b)).collect();
        self.ir.new_list(v)
    }
}

pub fn jstr(o: &mut String, s: &str) {
    o.push('"');
    for c in s.chars() {
        match c {
            '"' => o.push_str("\\\""),
            '\\' => o.push_str("\\\\"),
            '\n' => o.push_str("\\n"),
            '\r' => o.push_str("\\r"),
            '\t' => o.push_str("\\t"),
            '\u{8}' => o.push_str("\\b"),
            '\u{c}' => o.push_str("\\f"),
            c if (c as u32) < 0x20 => o.push_str(&format!("\\u{:04x}", c as u32)),
            c => o.push(c),
        }
    }
    o.push('"');
}
fn jf(o: &mut String, f: f64) {
    o.push_str(&format!("{:?}", f));
}
pub fn dump(b: &Blk, o: &mut String) {
    match b {
        Blk::P(p) => {
            o.push_str("{\"t\":\"p\",\"text\":");
            jstr(o, &p.text);
            o.push_str(",\"role\":");
            jstr(o, p.role);
            o.push_str(",\"style\":");
            match p.style {
                Some((sz, bd)) => {
                    o.push_str("{\"size\":");
                    jf(o, sz);
                    o.push_str(&format!(",\"bold\":{}}}", if bd { "true" } else { "false" }));
                }
                None => o.push_str("{}"),
            }
            o.push_str(&format!(",\"page\":{}", p.page));
            if p.full {
                o.push_str(",\"links\":");
                match &p.links {
                    Some(l) => {
                        o.push('[');
                        for (i, (a, b)) in l.iter().enumerate() {
                            if i > 0 {
                                o.push(',');
                            }
                            o.push('[');
                            jstr(o, a);
                            o.push(',');
                            jstr(o, b);
                            o.push(']');
                        }
                        o.push(']');
                    }
                    None => o.push_str("null"),
                }
                o.push_str(",\"pinfo\":");
                let pi = p.pinfo.as_ref().unwrap();
                o.push_str(&format!("{{\"left\":{},\"align\":\"{}\"", pi.left, pi.align));
                if let Some(n) = &pi.style_name {
                    o.push_str(",\"style_name\":");
                    jstr(o, n);
                }
                o.push('}');
                if let Some(c) = &p.cols {
                    o.push_str(",\"cols\":[");
                    for (i, x) in c.iter().enumerate() {
                        if i > 0 {
                            o.push(',');
                        }
                        jstr(o, x);
                    }
                    o.push(']');
                }
                if p.is_title {
                    o.push_str(",\"is_title\":true");
                }
                if !p.outline_last {
                    if let Some(x) = p.outline {
                        o.push_str(&format!(",\"outline\":{}", x));
                    }
                }
                if let Some(l) = &p.list {
                    o.push_str(&format!(",\"list\":{{\"level\":{},\"ordered\":{},\"marker\":", l.level, if l.ordered { "true" } else { "false" }));
                    jstr(o, &l.marker);
                    o.push_str(",\"explicit\":true}");
                }
                if let Some((a, b)) = p.nkey {
                    o.push_str(&format!(",\"nkey\":[{},{}]", a, b));
                }
                if p.outline_last {
                    if let Some(x) = p.outline {
                        o.push_str(&format!(",\"outline\":{}", x));
                    }
                }
            }
            o.push('}');
        }
        Blk::E(e) => {
            o.push_str("{\"t\":\"eq\",\"latex\":");
            jstr(o, &e.latex);
            o.push_str(&format!(",\"display\":true,\"page\":{}}}", e.page));
        }
        Blk::F(f) => {
            o.push_str("{\"t\":\"figure\",\"kind\":\"image\",\"alt\":");
            jstr(o, &f.alt);
            o.push_str(",\"src\":");
            match &f.src {
                Some(s) => jstr(o, s),
                None => o.push_str("null"),
            }
            o.push_str(&format!(",\"page\":{}}}", f.page));
        }
        Blk::T(t) => {
            o.push_str("{\"t\":\"table\",\"rows\":[");
            for (i, r) in t.rows.iter().enumerate() {
                if i > 0 {
                    o.push(',');
                }
                o.push('[');
                for (j, c) in r.iter().enumerate() {
                    if j > 0 {
                        o.push(',');
                    }
                    o.push_str(&format!("{{\"r\":{},\"c\":{},\"rs\":{},\"cs\":{},\"header\":false,\"kids\":[", c.r, c.c, c.rs, c.cs));
                    for (k, x) in c.kids.iter().enumerate() {
                        if k > 0 {
                            o.push(',');
                        }
                        dump(x, o);
                    }
                    o.push(']');
                    if let Some(b) = c.bv {
                        let f = |x: bool| if x { "true" } else { "false" };
                        o.push_str(&format!(",\"bv\":[{},{},{},{}]", f(b[0]), f(b[1]), f(b[2]), f(b[3])));
                    }
                    if let Some(x) = &c.shade {
                        o.push_str(",\"shade\":");
                        jstr(o, x);
                    }
                    if let Some(x) = &c.fill {
                        o.push_str(",\"fill\":");
                        jstr(o, x);
                    }
                    o.push('}');
                }
                o.push(']');
            }
            o.push_str(&format!("],\"ncols\":{},\"kind\":\"native\",\"page\":{}}}", t.ncols, t.page));
        }
    }
}

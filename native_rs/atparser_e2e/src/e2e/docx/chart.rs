// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use crate::bail;
use crate::structure::re::{Mode, Regex};
use crate::util::*;
use crate::val::*;
use crate::xlsx::fmt::{fmt_g, fmt_number, is_date_fmt, py_float, FmtCache, FmtFlags};
use crate::xmlt::{attr, decode, ln, parse};
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

thread_local! {
    static RXC: RefCell<HashMap<(usize, u32), Rc<Regex>>> = RefCell::new(HashMap::new());
}
fn rx_get(p: &'static str, fl: u32) -> R<Rc<Regex>> {
    let key = (p.as_ptr() as usize ^ (p.len() << 48), fl);
    RXC.with(|c| {
        if let Some(x) = c.borrow().get(&key) {
            return Ok(x.clone());
        }
        let re = Rc::new(Regex::compile(p, fl).map_err(|e| Bail(format!("re.compile {}", e)))?);
        c.borrow_mut().insert(key, re.clone());
        Ok(re)
    })
}
const I: u32 = 2;
struct Rx(&'static str, u32);
impl Rx {
    fn ex_ma(&self, s: &[char], from: usize, ma: bool) -> R<Option<Vec<i64>>> {
        let re = rx_get(self.0, self.1)?;
        re.exec(s, from, Mode::Search, ma).map_err(|_| Bail("regex step limit".into()))
    }
    fn ex(&self, s: &[char], from: usize, m: Mode) -> R<Option<Vec<i64>>> {
        let re = rx_get(self.0, self.1)?;
        re.exec(s, from, m, false).map_err(|_| Bail("regex step limit".into()))
    }
    fn search(&self, s: &str) -> R<bool> {
        let c: Vec<char> = s.chars().collect();
        Ok(self.ex(&c, 0, Mode::Search)?.is_some())
    }
}
macro_rules! rxp {
    ($p:expr) => {
        Rx($p, 0)
    };
    ($p:expr, $f:expr) => {
        Rx($p, $f)
    };
}
fn blank(s: &str) -> bool {
    s.chars().all(is_space)
}
fn clen(s: &str) -> usize {
    s.chars().count()
}
pub fn py_repr(x: f64) -> String {
    if x == 0.0 {
        return if x.is_sign_negative() { "-0.0".into() } else { "0.0".into() };
    }
    let e = format!("{:e}", x.abs());
    let (mant, exp) = e.split_once('e').unwrap();
    let ex: i64 = exp.parse().unwrap();
    let digits: String = mant.chars().filter(|c| *c != '.').collect();
    let mut o = String::new();
    if x < 0.0 {
        o.push('-');
    }
    if ex < -4 || ex >= 16 {
        o.push_str(&digits[..1]);
        if digits.len() > 1 {
            o.push('.');
            o.push_str(&digits[1..]);
        }
        o.push('e');
        o.push(if ex < 0 { '-' } else { '+' });
        o.push_str(&format!("{:02}", ex.abs()));
    } else if ex >= 0 {
        let ip = (ex + 1) as usize;
        if digits.len() <= ip {
            o.push_str(&digits);
            o.push_str(&"0".repeat(ip - digits.len()));
            o.push_str(".0");
        } else {
            o.push_str(&digits[..ip]);
            o.push('.');
            o.push_str(&digits[ip..]);
        }
    } else {
        o.push_str("0.");
        o.push_str(&"0".repeat((-ex - 1) as usize));
        o.push_str(&digits);
    }
    o
}

type N<'a> = roxmltree::Node<'a, 'a>;

#[derive(Clone, Default)]
pub struct HookFlags {
    pub chartfmt: bool,
    pub chartraw: bool,
    pub chartcat: bool,
    pub robust97: bool,
    pub fmtsect: bool,
    pub fmtzero: bool,
    pub fmtesc: bool,
    pub mathparen: bool,
    pub mathfn: bool,
}
pub struct RsHooks {
    pub fl: HookFlags,
    fc: RefCell<FmtCache>,
}
impl RsHooks {
    pub fn new(fl: HookFlags) -> RsHooks {
        RsHooks { fl, fc: RefCell::new(FmtCache::default()) }
    }
}

struct Exc;
type E<T> = Result<T, Result<Exc, Bail>>;
fn exc<T>() -> E<T> {
    Err(Ok(Exc))
}
fn bl<T>(m: &str) -> E<T> {
    Err(Err(Bail(m.to_string())))
}
fn lift<T>(r: R<T>) -> E<T> {
    r.map_err(Err)
}

fn elems<'a>(n: N<'a>) -> impl Iterator<Item = N<'a>> {
    n.descendants().filter(|x| x.is_element())
}
fn child<'a>(n: N<'a>, name: &str) -> Option<N<'a>> {
    n.children().find(|c| c.is_element() && ln(*c) == name)
}
fn text_of<'a>(n: N<'a>) -> &'a str {
    n.first_child().filter(|c| c.is_text()).and_then(|c| c.text()).unwrap_or("")
}
fn has_comment(raw: &[u8]) -> bool {
    raw.windows(4).any(|w| w == b"<!--") || raw.windows(2).any(|w| w == b"<?") && !raw.starts_with(b"<?xml")
}

impl RsHooks {
    fn cache(&self, el: Option<N>) -> E<(Vec<String>, Vec<String>)> {
        let el = match el {
            Some(e) => e,
            None => return Ok((vec![], vec![])),
        };
        let mut pts: Vec<(i64, String)> = vec![];
        let mut pfc: Vec<(i64, String)> = vec![];
        let mut code = String::new();
        for c in elems(el) {
            let n = ln(c);
            if n == "formatCode" && code.is_empty() {
                code = strip(text_of(c)).to_string();
            }
            if n == "pt" {
                let idx = match attr_plain(c, "idx") {
                    None => 0,
                    Some(s) => match lift(py_int(s))? {
                        Some(v) => v,
                        None => {
                            if self.fl.robust97 {
                                continue;
                            }
                            return exc();
                        }
                    },
                };
                if self.fl.robust97 && !(0 <= idx && idx < 100000) {
                    continue;
                }
                if !self.fl.robust97 && idx >= 100000 {
                    return bl("idx huge");
                }
                let v = c.children().find(|x| x.is_element() && ln(*x) == "v").map(text_of).unwrap_or("").to_string();
                match pts.iter_mut().find(|e| e.0 == idx) {
                    Some(e) => e.1 = v,
                    None => pts.push((idx, v)),
                }
                if let Some(f) = attr_plain(c, "formatCode") {
                    if !f.is_empty() {
                        match pfc.iter_mut().find(|e| e.0 == idx) {
                            Some(e) => e.1 = f.to_string(),
                            None => pfc.push((idx, f.to_string())),
                        }
                    }
                }
            }
        }
        if pts.is_empty() {
            return Ok((vec![], vec![]));
        }
        let mx = pts.iter().map(|e| e.0).max().unwrap();
        let n = if mx + 1 > 0 { (mx + 1) as usize } else { 0 };
        let vals: Vec<String> = (0..n).map(|i| pts.iter().find(|e| e.0 == i as i64).map(|e| e.1.clone()).unwrap_or_default()).collect();
        let fcs: Vec<String> = (0..n).map(|i| pfc.iter().find(|e| e.0 == i as i64).map(|e| e.1.clone()).unwrap_or_else(|| code.clone())).collect();
        Ok((vals, fcs))
    }

    fn short(f: f64) -> String {
        if f == f.trunc() && f.abs() < 1e15 {
            format!("{}", f as i64)
        } else {
            py_repr(f)
        }
    }

    fn disp(&self, v: &str, code: &str) -> E<String> {
        let x0 = match lift(py_float(v))? {
            Some(x) => x,
            None => return Ok(v.to_string()),
        };
        if !x0.is_finite() {
            return Ok(v.to_string());
        }
        let mut x = x0;
        let code = strip(code);
        let secs: Vec<&str> = code.split(';').collect();
        let rx1 = rxp!(r#""[^"]*"|\[[^\]]*\]|\\.|_.|\*."#);
        let strip_rx1 = |s: &str| -> E<String> { lift(sub_empty(&rx1, s)) };
        let lits = |f: &str| -> E<String> {
            let rx3 = rxp!(r#""([^"]*)"|\\(.)"#);
            let ch: Vec<char> = f.chars().collect();
            let mut out = String::new();
            let mut pos = 0usize;
            while pos <= ch.len() {
                match lift(rx3.ex(&ch, pos, Mode::Search))? {
                    Some(m) => {
                        let (a, b) = (m[0] as usize, m[1] as usize);
                        let g = |i: usize| -> Option<String> { if m[2 * i] < 0 { None } else { Some(ch[m[2 * i] as usize..m[2 * i + 1] as usize].iter().collect()) } };
                        let (g1, g2) = (g(1), g(2));
                        let piece = match g1 {
                            Some(s) if !s.is_empty() => s,
                            _ => g2.unwrap_or_default(),
                        };
                        out.push_str(&piece);
                        pos = if b == a { b + 1 } else { b };
                    }
                    None => break,
                }
            }
            Ok(strip(&out).to_string())
        };
        let f: String;
        if x < 0.0 && secs.len() > 1 && !blank(secs[1]) {
            f = secs[1].to_string();
            x = x.abs();
        } else if x == 0.0 && secs.len() > 2 && !blank(secs[2]) {
            f = secs[2].to_string();
            if !lift(rxp!("[0#]").search(&strip_rx1(&f)?))? {
                let lit = lits(&f)?;
                if !lit.is_empty() {
                    return Ok(lit);
                }
            }
        } else {
            f = secs[0].to_string();
        }
        let core = strip_rx1(&f)?;
        let rx4 = rxp!("[0#?]");
        let ft = strip(&f);
        let general = ft.is_empty() || ft == "General" || ft == "@";
        if general || (!lift(rx4.search(&core))? && !lift(rxp!("[dmyhs]", I).search(&core))?) {
            if !lift(rx4.search(&core))? && !general {
                let lit = lits(&f)?;
                if !lit.is_empty() {
                    return Ok(lit);
                }
            }
            let fv = x0;
            let mut y = if fv < 0.0 && 0.0 < x { -x } else { x };
            if ft == "General" {
                y = fmt_g(y, 15).parse::<f64>().unwrap_or(y);
            }
            return Ok(Self::short(y));
        }
        let fl = FmtFlags { fmtsect: self.fl.fmtsect, fmtzero: self.fl.fmtzero, fmtesc: self.fl.fmtesc };
        let xs = py_repr(x);
        let fc = &mut *self.fc.borrow_mut();
        let cur = lift(rxp!(r"\[\$([^\]-]*)[^\]]*\]").ex(&f.chars().collect::<Vec<_>>(), 0, Mode::Search))?;
        let fch: Vec<char> = f.chars().collect();
        let isdate = is_date_fmt(&f);
        let mut s: String;
        match cur {
            Some(m) if !isdate => {
                let d0 = lift(rx4.ex(&fch, 0, Mode::Search))?;
                let (cs, ce) = (m[0] as usize, m[1] as usize);
                let f2: String = fch[..cs].iter().chain(fch[ce..].iter()).collect();
                s = lift(fmt_number(fc, &fl, &xs, &f2, false))?;
                let g1: String = fch[m[2] as usize..m[3] as usize].iter().collect();
                s = if d0.as_ref().map_or(false, |d| cs < d[0] as usize) { format!("{}{}", g1, s) } else { format!("{}{}", s, g1) };
            }
            _ => s = lift(fmt_number(fc, &fl, &xs, &f, false))?,
        }
        if isdate {
            return Ok(s);
        }
        let corech: Vec<char> = core.chars().collect();
        if let Some(m) = lift(rxp!(r"\.([0#?]+)").ex(&corech, 0, Mode::Search))? {
            let g1: String = corech[m[2] as usize..m[3] as usize].iter().collect();
            let req = clen(g1.trim_end_matches(|c| c == '#' || c == '?'));
            let sch: Vec<char> = s.chars().collect();
            if let Some(mm) = lift(rxp!(r"(\d)\.(\d+)").ex(&sch, 0, Mode::Search))? {
                let dec: String = sch[mm[4] as usize..mm[5] as usize].iter().collect();
                let keep0 = dec.trim_end_matches('0').to_string();
                let keep = if clen(&keep0) >= req { keep0 } else { dec.chars().take(req).collect() };
                let mut o: String = sch[..(mm[4] as usize - 1)].iter().collect();
                if !keep.is_empty() {
                    o.push('.');
                    o.push_str(&keep);
                }
                o.extend(sch[mm[5] as usize..].iter());
                s = o;
            }
        }
        Ok(strip(&s).to_string())
    }

    fn num(&self, v: &str, code: Option<&str>) -> E<String> {
        if let Some(c) = code {
            if self.fl.chartfmt {
                return self.disp(v, c);
            }
        }
        let f = match lift(py_float(v))? {
            Some(f) => f,
            None => return Ok(v.to_string()),
        };
        if !f.is_finite() {
            return Ok(v.to_string());
        }
        if f == f.trunc() && f.abs() < 1e15 {
            return Ok(format!("{}", f as i64));
        }
        Ok(if self.fl.chartraw { py_repr(f) } else { fmt_g(f, 6) })
    }

    fn table(&self, bytes: &[u8]) -> E<(Option<V>, String)> {
        if has_comment(bytes) {
            return bl("chart comment");
        }
        let txt = match decode(bytes) {
            Ok(t) => t,
            Err(_) => return bl("chart xml"),
        };
        let doc = match parse(txt) {
            Ok(d) => d,
            Err(_) => return bl("chart xml"),
        };
        let root = doc.root_element();
        let disp = self.fl.chartfmt;
        let mut title = String::new();
        for t in elems(root) {
            if ln(t) == "title" {
                let parts: Vec<&str> = elems(t).filter(|x| ln(*x) == "t").map(text_of).filter(|s| !s.is_empty()).collect();
                title = strip(&parts.join(" ")).to_string();
                break;
            }
        }
        let mut series: Vec<(String, Vec<(String, String)>)> = vec![];
        let mut cats: Vec<String> = vec![];
        for s in elems(root) {
            if ln(s) != "ser" {
                continue;
            }
            let tx = child(s, "tx");
            let mut name = if tx.is_some() { self.cache(tx)?.0.join(" ") } else { String::new() };
            if name.is_empty() {
                if let Some(tx) = tx {
                    name = elems(tx).filter(|x| ln(*x) == "v").map(text_of).filter(|s| !s.is_empty()).collect::<Vec<_>>().join(" ");
                }
            }
            let (mut cat, mut cfc) = self.cache(child(s, "cat"))?;
            if cat.is_empty() {
                let r = self.cache(child(s, "xVal"))?;
                cat = r.0;
                cfc = r.1;
            }
            if disp && cfc.iter().any(|f| !f.is_empty()) {
                let mut nc = vec![];
                for (c, f) in cat.iter().zip(cfc.iter()) {
                    nc.push(if !f.is_empty() { self.num(c, Some(f))? } else { c.clone() });
                }
                cat = nc;
            }
            let (mut val, mut vfc) = self.cache(child(s, "val"))?;
            if val.is_empty() {
                let r = self.cache(child(s, "yVal"))?;
                val = r.0;
                vfc = r.1;
            }
            let vz: Vec<(String, String)> = val.into_iter().zip(vfc.into_iter()).collect();
            if cat.len() > cats.len() {
                cats = cat;
            }
            let nm = if !name.is_empty() {
                name
            } else if self.fl.chartcat {
                String::new()
            } else {
                format!("계열{}", series.len() + 1)
            };
            series.push((nm, vz));
        }
        if series.is_empty() {
            return Ok((None, title));
        }
        let n = std::cmp::max(cats.len(), series.iter().map(|s| s.1.len()).max().unwrap());
        let cell = |r: i64, c: i64, header: bool, kids: Vec<V>| dict(vec![("r", V::Int(r)), ("c", V::Int(c)), ("rs", V::Int(1)), ("cs", V::Int(1)), ("header", V::Bool(header)), ("kids", list(kids))]);
        let para = |t: &str| dict(vec![("t", s("p")), ("text", s(t)), ("role", s("paragraph"))]);
        let mut rows: Vec<V> = vec![];
        let mut hdr = vec![cell(0, 0, true, vec![])];
        for (j, (nm, _)) in series.iter().enumerate() {
            hdr.push(cell(0, j as i64 + 1, true, vec![para(nm)]));
        }
        rows.push(list(hdr));
        for i in 0..n {
            let ct = if i < cats.len() { cats[i].clone() } else if self.fl.chartcat { String::new() } else { format!("{}", i + 1) };
            let mut row = vec![cell(i as i64 + 1, 0, false, vec![para(&ct)])];
            for (j, (_, v)) in series.iter().enumerate() {
                let t = if i < v.len() { self.num(&v[i].0, if disp { Some(&v[i].1) } else { None })? } else { String::new() };
                row.push(cell(i as i64 + 1, j as i64 + 1, false, vec![para(&t)]));
            }
            rows.push(list(row));
        }
        let tab = dict(vec![("t", s("table")), ("rows", list(rows)), ("ncols", V::Int(series.len() as i64 + 1)), ("kind", s("chart data"))]);
        Ok((Some(tab), title))
    }

    fn ttext(t: N) -> String {
        let rich: Vec<&str> = elems(t).filter(|x| ln(*x) == "t").map(text_of).filter(|s| !s.is_empty()).collect();
        if !rich.is_empty() {
            let mut out: Vec<String> = vec![];
            for p in elems(t).filter(|x| ln(*x) == "p") {
                let cur: String = elems(p).filter(|x| ln(*x) == "t").map(text_of).collect::<Vec<_>>().join("");
                let cur = strip(&cur).to_string();
                if !cur.is_empty() {
                    out.push(cur);
                }
            }
            return strip(&out.join(" ")).to_string();
        }
        strip(&elems(t).filter(|x| ln(*x) == "v").map(text_of).filter(|s| !s.is_empty()).collect::<Vec<_>>().join(" ")).to_string()
    }

    fn labels(&self, bytes: &[u8]) -> E<Vec<String>> {
        if has_comment(bytes) {
            return bl("chart comment");
        }
        let txt = match decode(bytes) {
            Ok(t) => t,
            Err(_) => return bl("chart xml"),
        };
        let doc = match parse(txt) {
            Ok(d) => d,
            Err(_) => return bl("chart xml"),
        };
        let root = doc.root_element();
        let ch = match elems(root).find(|c| ln(*c) == "chart") {
            Some(c) => c,
            None => return Ok(vec![]),
        };
        let mut out: Vec<String> = vec![];
        if let Some(t) = child(ch, "title") {
            let x = Self::ttext(t);
            if !x.is_empty() {
                out.push(x);
            }
        }
        if let Some(pa) = child(ch, "plotArea") {
            for ax in pa.children().filter(|c| c.is_element()) {
                if !matches!(ln(ax), "catAx" | "valAx" | "dateAx" | "serAx") {
                    continue;
                }
                if let Some(dl) = child(ax, "delete") {
                    if matches!(attr_plain(dl, "val").unwrap_or("1"), "1" | "true") {
                        continue;
                    }
                }
                if let Some(at) = child(ax, "title") {
                    let x = Self::ttext(at);
                    if !x.is_empty() && !out.contains(&x) {
                        out.push(x);
                    }
                }
            }
        }
        Ok(out)
    }
}

fn attr_plain<'a>(n: N<'a>, name: &str) -> Option<&'a str> {
    crate::xmlt::plain_attr(n, name)
}

fn sub_empty(rx: &Rx, s: &str) -> R<String> {
    let ch: Vec<char> = s.chars().collect();
    let mut out = String::new();
    let (mut pos, mut last) = (0usize, 0usize);
    let mut ma = false;
    while pos <= ch.len() {
        match rx.ex_ma(&ch, pos, ma)? {
            Some(m) => {
                let (a, b) = (m[0] as usize, m[1] as usize);
                out.extend(ch[last..a].iter());
                last = b;
                ma = b == a;
                pos = b;
                if b == a {
                    if a < ch.len() {
                        out.push(ch[a]);
                        last = a + 1;
                    }
                    pos = a + 1;
                    ma = false;
                }
            }
            None => break,
        }
    }
    if last < ch.len() {
        out.extend(ch[last..].iter());
    }
    Ok(out)
}

impl RsHooks {
    pub fn chart_table(&self, bytes: &[u8]) -> R<(Option<V>, String)> {
        match self.table(bytes) {
            Ok(r) => Ok(r),
            Err(Ok(Exc)) => Ok((None, String::new())),
            Err(Err(b)) => Err(b),
        }
    }
    pub fn chart_labels(&self, bytes: &[u8]) -> R<Vec<String>> {
        match self.labels(bytes) {
            Ok(r) => Ok(r),
            Err(Ok(Exc)) => Ok(vec![]),
            Err(Err(b)) => Err(b),
        }
    }
}

impl crate::e2e::doc::fx::docx_fx::ChartHooks for RsHooks {
    fn chart_table(&self, bytes: &[u8]) -> R<(Option<V>, String)> {
        RsHooks::chart_table(self, bytes)
    }
    fn chart_labels(&self, bytes: &[u8]) -> R<Vec<String>> {
        RsHooks::chart_labels(self, bytes)
    }
}

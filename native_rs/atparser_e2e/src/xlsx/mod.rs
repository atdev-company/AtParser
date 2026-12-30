// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
pub mod fmt;
pub mod join;
pub mod layout;
pub mod mark;
pub(crate) mod mkutil;
pub(crate) mod pre;
pub mod who;
pub mod numfmt;
pub mod regions;
pub mod sect;
pub mod rxs;

use crate::bail;
use crate::docx::{clean, rels_of, Rels};
use crate::util::*;
use crate::val::*;
use crate::xmlt::{self, attr, child, children, decode, desc, ln, parse, text, N};
use crate::zipr::Zip;
use fmt::{exotic, py_float, py_float_fin};
use layout::*;
use std::collections::{BTreeSet, HashMap, HashSet};
use std::rc::Rc;

const R_NS: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships";

pub struct Flags {
    pub l: LFlags,
    pub fmtsect: bool,
    pub fmtzero: bool,
    pub fmtesc: bool,
    pub fmtgenfit: bool,
}
pub fn flag_names() -> Vec<&'static str> {
    let mut v: Vec<&'static str> = LFLAG_NAMES.to_vec();
    v.extend(["fmtsect", "fmtzero", "fmtesc", "fmtgenfit"]);
    v
}
impl Flags {
    pub fn from_slice(v: &[bool]) -> Flags {
        Flags { l: LFlags::from_slice(&v[..23]), fmtsect: v[23], fmtzero: v[24], fmtesc: v[25], fmtgenfit: v[26] }
    }
}
pub trait Hooks {
    fn cell_text_budget(&self) -> usize { usize::MAX }
    fn chart_table(&self, bytes: &[u8]) -> R<(Option<V>, String)>;
    fn formulas_filled(&self) -> bool { false }
}

const BUILTIN: [(i64, &str); 31] = [
    (0, "General"), (1, "0"), (2, "0.00"), (3, "#,##0"), (4, "#,##0.00"), (9, "0%"), (10, "0.00%"), (11, "0.00E+00"), (12, "# ?/?"), (13, "# ??/??"), (14, "yyyy-mm-dd"), (15, "d-mmm-yy"), (16, "d-mmm"),
    (17, "mmm-yy"), (18, "h:mm AM/PM"), (19, "h:mm:ss AM/PM"), (20, "h:mm"), (21, "h:mm:ss"), (22, "yyyy-mm-dd h:mm"), (37, "#,##0 ;(#,##0)"), (38, "#,##0 ;[Red](#,##0)"), (39, "#,##0.00;(#,##0.00)"),
    (40, "#,##0.00;[Red](#,##0.00)"), (45, "mm:ss"), (46, "[h]:mm:ss"), (47, "mm:ss.0"), (48, "##0.0E+0"), (49, "@"), (0, ""), (0, ""), (0, ""),
];
fn builtin(id: i64) -> Option<&'static str> {
    BUILTIN.iter().take(28).find(|x| x.0 == id).map(|x| x.1)
}

fn pyidx(i: i64, len: usize) -> R<Option<usize>> {
    if i >= len as i64 {
        return Ok(None);
    }
    if i >= 0 {
        return Ok(Some(i as usize));
    }
    if -i <= len as i64 {
        return Ok(Some((len as i64 + i) as usize));
    }
    bail!("index-error")
}
fn int_attr(v: Option<&str>, dflt: &str, or_zero: bool) -> R<Option<i64>> {
    let s = v.unwrap_or(dflt);
    if or_zero && s.is_empty() {
        return Ok(Some(0));
    }
    py_int(s)
}
fn must_int(v: Option<&str>, dflt: &str, or_zero: bool) -> R<i64> {
    match int_attr(v, dflt, or_zero)? {
        Some(i) => Ok(i),
        None => bail!("valueerror"),
    }
}

pub fn rid<'a>(n: N<'a>, name: &str) -> Option<&'a str> {
    for a in n.attributes() {
        if a.namespace() == Some(R_NS) && a.name() == name {
            return Some(a.value());
        }
    }
    for a in n.attributes() {
        if let Some(ns) = a.namespace() {
            if a.name() == name && ns.contains("relationships") {
                return Some(a.value());
            }
        }
    }
    None
}

pub fn col_index(r: Option<&str>) -> R<Option<(i64, i64)>> {
    let s = r.unwrap_or("");
    let b = s.as_bytes();
    let mut i = 0;
    while i < b.len() && b[i].is_ascii_uppercase() {
        i += 1;
    }
    if i == 0 {
        return Ok(None);
    }
    let mut j = i;
    while j < b.len() && b[j].is_ascii_digit() {
        j += 1;
    }
    if j == i {
        if s[i..].chars().next().map_or(false, crate::unitab::is_nd) {
            bail!("digit-unicode");
        }
        return Ok(None);
    }
    if i > 12 || j - i > 17 {
        bail!("colindex-big");
    }
    if s[j..].chars().next().map_or(false, crate::unitab::is_nd) {
        bail!("digit-unicode");
    }
    let mut c: i64 = 0;
    for &ch in &b[..i] {
        c = c * 26 + (ch as i64 - 64);
    }
    let r: i64 = s[i..j].parse().unwrap();
    Ok(Some((r - 1, c - 1)))
}

fn el_text<'a>(n: N<'a>) -> String {
    text(n)
}
fn nonempty_attr(a: Option<&str>) -> bool {
    a.map_or(false, |x| !x.is_empty())
}

struct Rd<'a> {
    z: &'a Zip,
    fl: &'a Flags,
    hooks: &'a dyn Hooks,
    wrels: Rels,
    sheets: Vec<(String, String)>,
    warnings: Vec<String>,
    date1904: bool,
    strings: Vec<Rc<str>>,
    xf_fmt: Vec<String>,
    xf_bold: Vec<Bold>,
    xf_bord: Vec<(bool, bool)>,
    xf_bord4: Vec<[bool; 4]>,
    comments: Vec<V>,
    fnm: HashMap<(i64, String), (String, u8)>,
    sst_clean: Vec<Option<(Rc<str>, bool)>>,
    remaining_text: usize,
}

fn read_part<'z>(z: &'z Zip, name: &str) -> R<Vec<u8>> {
    z.read(name)
}

impl<'a> Rd<'a> {
    fn new(z: &'a Zip, fl: &'a Flags, hooks: &'a dyn Hooks) -> R<Rd<'a>> {
        let wb = "xl/workbook.xml";
        if !z.has(wb) {
            bail!("no-workbook");
        }
        let wrels = rels_of(z, wb)?;
        let bytes = read_part(z, wb)?;
        let txt = decode(&bytes)?;
        let doc = parse(txt)?;
        let root = doc.root_element();
        let pr = desc(Some(root), "workbookPr");
        let date1904 = matches!(attr(pr, "date1904"), Some("1") | Some("true"));
        let mut sheets = Vec::new();
        let mut warnings = Vec::new();
        for s in children(desc(Some(root), "sheets"), "sheet") {
            let tgt = wrels.get(rid(s, "id"));
            let st = attr(Some(s), "state").unwrap_or("visible");
            if st != "visible" {
                warnings.push(format!("hidden sheet skipped: {}", attr(Some(s), "name").unwrap_or("None")));
                continue;
            }
            if let Some(t) = tgt {
                if !t.tgt.is_empty() && z.has(&t.tgt) {
                    sheets.push((attr(Some(s), "name").unwrap_or("").to_string(), t.tgt.clone()));
                }
            }
        }
        let mut strings: Vec<Rc<str>> = Vec::new();
        let mut rel_vals: Vec<&crate::docx::Rel> = Vec::new();
        for k in wrels.order.iter() {
            rel_vals.push(&wrels.map[k]);
        }
        for r in &rel_vals {
            if r.typ == "sharedStrings" && z.has(&r.tgt) {
                let b = read_part(z, &r.tgt)?;
                if has_superscript(&b) {
                    bail!("xlsx: superscript runs");
                }
                let t = decode(&b)?;
                let d = parse(t)?;
                for si in children(Some(d.root_element()), "si") {
                    let mut s = String::new();
                    for t in si.descendants().filter(|x| x.is_element() && ln(*x) == "t") {
                        let par = t.parent().filter(|p| p.is_element());
                        if par.map_or(true, |p| ln(p) != "rPh") {
                            s.push_str(&el_text(t));
                        }
                    }
                    strings.push(Rc::from(s.as_str()));
                }
            }
        }
        numfmt::set_lang(numfmt::script_of(strings.iter().map(|x| &**x)));
        let mut xf_fmt = Vec::new();
        let mut xf_bold = Vec::new();
        let mut xf_bord = Vec::new();
        let mut xf_bord4 = Vec::new();
        let mut fmts: HashMap<i64, String> = HashMap::new();
        let mut fmt_ids: Vec<i64> = Vec::new();
        let mut fonts_bold: Vec<bool> = Vec::new();
        let mut fonts_sz: Vec<Option<f64>> = Vec::new();
        for r in &rel_vals {
            if r.typ == "styles" && z.has(&r.tgt) {
                let b = read_part(z, &r.tgt)?;
                let t = decode(&b)?;
                let d = parse(t)?;
                let st = d.root_element();
                for nf in children(desc(Some(st), "numFmts"), "numFmt") {
                    let id = must_int(attr(Some(nf), "numFmtId"), "0", false)?;
                    if fmts.insert(id, attr(Some(nf), "formatCode").unwrap_or("General").to_string()).is_none() {
                        fmt_ids.push(id);
                    }
                }
                let mut bord: Vec<(bool, bool)> = Vec::new();
                let mut bord4: Vec<[bool; 4]> = Vec::new();
                for bd in children(desc(Some(st), "borders"), "border") {
                    let mut sides = [false; 4];
                    for (k, side) in ["left", "right", "top", "bottom"].iter().enumerate() {
                        let e = child(Some(bd), side);
                        sides[k] = e.is_some() && { let v = attr(e, "style").unwrap_or(""); !(v.is_empty() || v == "none") };
                    }
                    bord.push((sides[0] || sides[1], sides[2] || sides[3]));
                    bord4.push(sides);
                }
                for f in children(desc(Some(st), "fonts"), "font") {
                    let b = child(Some(f), "b");
                    fonts_bold.push(b.is_some() && { let v = attr(b, "val").unwrap_or("1"); !(v == "0" || v == "false") });
                    let sz = child(Some(f), "sz");
                    fonts_sz.push(match sz {
                        Some(_) => {
                            let v = attr(sz, "val").unwrap_or("0");
                            match py_float(v)? {
                                Some(x) => {
                                    if !x.is_finite() {
                                        bail!("fontsize-nonfinite");
                                    }
                                    Some(x)
                                }
                                None => None,
                            }
                        }
                        None => None,
                    });
                }
                let mut charsets: Vec<i64> = Vec::new();
                if let Some(f) = children(desc(Some(st), "fonts"), "font").into_iter().next() {
                    if let Some(cs) = child(Some(f), "charset") {
                        charsets.push(must_int(attr(Some(cs), "val"), "0", true)?);
                    }
                }
                let codes: Vec<&str> = fmt_ids.iter().map(|i| fmts[i].as_str()).collect();
                numfmt::set_lang(numfmt::edition(&codes, &charsets, numfmt::lang())?);
                for xf in children(desc(Some(st), "cellXfs"), "xf") {
                    let nid = must_int(attr(Some(xf), "numFmtId"), "0", true)?;
                    let code: &str = fmts.get(&nid).map(|x| x.as_str()).or_else(|| builtin(nid)).unwrap_or("");
                    let code = if code.is_empty() { numfmt::of_id(nid, numfmt::lang()).unwrap_or("General") } else { code };
                    xf_fmt.push(code.to_string());
                    let fid = must_int(attr(Some(xf), "fontId"), "0", true)?;
                    xf_bold.push(match pyidx(fid, fonts_bold.len())? {
                        Some(i) => Bold { b: fonts_bold[i], size: fonts_sz[i] },
                        None => Bold::default(),
                    });
                    let bid = must_int(attr(Some(xf), "borderId"), "0", true)?;
                    match pyidx(bid, bord.len())? {
                        Some(i) => {
                            xf_bord.push(bord[i]);
                            xf_bord4.push(bord4[i]);
                        }
                        None => {
                            xf_bord.push((false, false));
                            xf_bord4.push([false; 4]);
                        }
                    }
                }
            }
        }
        Ok(Rd { z, fl, hooks, wrels, sheets, warnings, date1904, strings, xf_fmt, xf_bold, xf_bord, xf_bord4, comments: Vec::new(), fnm: HashMap::new(), sst_clean: vec![None; 0], remaining_text: hooks.cell_text_budget() })
    }

    fn cell_text2(&mut self, t: Option<&str>, s: i64, val: Option<&str>, inl: Option<String>) -> R<(Rc<str>, u8, Option<usize>)> {
        let t = t.unwrap_or("n");
        if t == "s" || t == "inlineStr" || t == "str" {
            let (x, k): (Rc<str>, Option<usize>) = if t == "s" {
                let idx = match val {
                    None => return Ok((Rc::from(""), b's', None)),
                    Some(v) => py_int(v)?,
                };
                match idx {
                    None => return Ok((Rc::from(""), b's', None)),
                    Some(i) => match pyidx(i, self.strings.len()) {
                        Ok(Some(k)) => (self.strings[k].clone(), Some(k)),
                        _ => return Ok((Rc::from(""), b's', None)),
                    },
                }
            } else if t == "inlineStr" {
                (Rc::from(inl.unwrap_or_default().as_str()), None)
            } else {
                (Rc::from(val.unwrap_or("")), None)
            };
            if s != 0 && s < self.xf_fmt.len() as i64 && !x.is_empty() {
                let Some(i) = pyidx(s, self.xf_fmt.len())? else { bail!("index-error") };
                if let Some((a, b)) = numfmt::around(&self.xf_fmt[i])? {
                    return Ok((Rc::from(format!("{}{}{}", a, x, b).as_str()), b's', None));
                }
            }
            return Ok((x, b's', k));
        }
        if t == "b" {
            return Ok((Rc::from(if val == Some("1") { "TRUE" } else { "FALSE" }), b'b', None));
        }
        if t == "e" {
            return Ok((Rc::from(val.unwrap_or("")), b'e', None));
        }
        let val = match val {
            None => return Ok((Rc::from(""), b'n', None)),
            Some(v) => v,
        };
        let f: String = match pyidx(s, self.xf_fmt.len()) {
            Ok(Some(i)) if s < self.xf_fmt.len() as i64 => self.xf_fmt[i].clone(),
            _ if s < self.xf_fmt.len() as i64 => bail!("index-error"),
            _ => "General".to_string(),
        };
        let key = (s, val.to_string());
        let r = match self.fnm.get(&key) {
            Some(r) => r.clone(),
            None => {
                let txt = match py_float(val)? {
                    Some(x) => numfmt::show(x, &f, self.date1904)?,
                    None => val.to_string(),
                };
                let kind = if numfmt::is_date(&f)? { b'd' } else { b'n' };
                self.fnm.insert(key, (txt.clone(), kind));
                (txt, kind)
            }
        };
        Ok((Rc::from(r.0.as_str()), r.1, None))
    }

    fn sst_cleaned(&mut self, k: usize) -> (Rc<str>, bool) {
        if self.sst_clean.len() != self.strings.len() {
            self.sst_clean = vec![None; self.strings.len()];
        }
        if let Some(c) = &self.sst_clean[k] {
            return c.clone();
        }
        let raw = self.strings[k].clone();
        let r: (Rc<str>, bool) = if raw.is_empty() {
            (raw.clone(), false)
        } else {
            let c = clean(&raw.replace('\r', ""));
            let exo = !c.is_ascii() && exotic(&c);
            if c == *raw {
                (raw.clone(), exo)
            } else {
                (Rc::from(c.as_str()), exo)
            }
        };
        self.sst_clean[k] = Some(r.clone());
        r
    }

    fn sheet(&mut self, name: &str, part: &str, page: i64) -> R<Vec<V>> {
        let z = self.z;
        let raw = read_part(z, part)?;
        if has_superscript(&raw) {
            bail!("xlsx: superscript runs");
        }
        let txt = decode(&raw)?;
        let doc = parse(txt)?;
        let root = doc.root_element();
        let srels = rels_of(z, part)?;
        let fl = self.fl;
        let mut hidden_rows: HashSet<i64> = HashSet::new();
        let mut hidden_cols: HashSet<i64> = HashSet::new();
        let mut colw: HashMap<i64, f64> = HashMap::new();
        for col in children(desc(Some(root), "cols"), "col") {
            let wv = attr(Some(col), "width").unwrap_or("0");
            let w = if wv.is_empty() { Some(0.0) } else { py_float(wv)? };
            if let Some(w) = w {
                if w > 0.0 && fl.fmtgenfit {
                    if !w.is_finite() {
                        bail!("colw-nonfinite");
                    }
                    let mn = int_attr(attr(Some(col), "min"), "1", false)?;
                    let mx = int_attr(attr(Some(col), "max"), "1", false)?;
                    if let (Some(mn), Some(mx)) = (mn, mx) {
                        for k in (mn - 1)..(mx.min(2000)) {
                            colw.insert(k, w);
                        }
                    }
                }
            }
            if matches!(attr(Some(col), "hidden"), Some("1") | Some("true")) {
                let mn = must_int(attr(Some(col), "min"), "1", false)?;
                let mx = must_int(attr(Some(col), "max"), "1", false)?;
                if mx - mn > 2_000_000 {
                    bail!("hidden-cols-huge");
                }
                for k in (mn - 1)..mx {
                    hidden_cols.insert(k);
                }
            }
        }
        let mut cells: Cells = pmap();
        let mut bold: BoldMap = pmap();
        let mut rowh: HashMap<i64, f64> = HashMap::new();
        let mut ghost = pset();
        let mut bordered = pset();
        let mut sides: Sides = pmap();
        let dflt_h = {
            let fp = desc(Some(root), "sheetFormatPr");
            match fp {
                Some(_) => {
                    let v = attr(fp, "defaultRowHeight").unwrap_or("15");
                    let v = if v.is_empty() { "15" } else { v };
                    match py_float(v)? {
                        Some(x) => {
                            if !x.is_finite() {
                                bail!("dflt-nonfinite");
                            }
                            x
                        }
                        None => 15.0,
                    }
                }
                None => 15.0,
            }
        };
        let sd = desc(Some(root), "sheetData");
        let mut any_exotic = false;
        let mut prev_r: i64 = -1;
        for row in children(sd, "row") {
            let (mut r_a, mut ht_a, mut hid_a): (Option<&str>, Option<&str>, Option<&str>) = (None, None, None);
            for a in row.attributes() {
                match a.name() {
                    "r" if r_a.is_none() => r_a = Some(a.value()),
                    "ht" if ht_a.is_none() => ht_a = Some(a.value()),
                    "hidden" if hid_a.is_none() => hid_a = Some(a.value()),
                    _ => {}
                }
            }
            let r = match r_a {
                Some(v) if !v.is_empty() => must_int(Some(v), "0", true)? - 1,
                _ => match row.children().find(|x| x.is_element() && ln(*x) == "c") {
                    Some(c) => match col_index(attr(Some(c), "r"))? {
                        Some(p) => p.0,
                        None => prev_r + 1,
                    },
                    None => prev_r + 1,
                },
            };
            prev_r = r;
            let hidden = matches!(hid_a, Some("1") | Some("true"));
            if nonempty_attr(ht_a) && !hidden {
                match py_float_fin(ht_a.unwrap())? {
                    Some(h) => {
                        rowh.insert(r, h);
                    }
                    None => {}
                }
            }
            if hidden {
                hidden_rows.insert(r);
            }
            let mut ci: i64 = 0;
            for c in row.children().filter(|x| x.is_element() && ln(*x) == "c") {
                let (mut r_a, mut s_a, mut t_a): (Option<&str>, Option<&str>, Option<&str>) = (None, None, None);
                for a in c.attributes() {
                    match a.name() {
                        "r" if r_a.is_none() => r_a = Some(a.value()),
                        "s" if s_a.is_none() => s_a = Some(a.value()),
                        "t" if t_a.is_none() => t_a = Some(a.value()),
                        _ => {}
                    }
                }
                let vtext: Option<String> = child(Some(c), "v").map(el_text);
                if !self.hooks.formulas_filled() && vtext.as_deref().map_or(true, |v| v.is_empty()) && child(Some(c), "f").map_or(false, |f| !el_text(f).is_empty()) {
                    bail!("xlsx: formula without a cached value");
                }
                let inl: Option<String> = if t_a.unwrap_or("n") == "inlineStr" {
                    let mut s = String::new();
                    for x in c.descendants().filter(|x| x.is_element() && ln(*x) == "t") {
                        s.push_str(&el_text(x));
                    }
                    Some(s)
                } else {
                    None
                };
                let (rr, cc) = match col_index(r_a)? {
                    Some(p) => p,
                    None => (r, ci),
                };
                ci = cc + 1;
                let sidx = must_int(s_a, "0", true)?;
                let (txt0, mut kind, sst_i) = self.cell_text2(t_a, sidx, vtext.as_deref(), inl)?;
                let mut txt: Rc<str> = match sst_i {
                    Some(k) => {
                        let (c, exo) = self.sst_cleaned(k);
                        if exo {
                            any_exotic = true;
                        }
                        c
                    }
                    None => {
                        let t: String = if txt0.is_empty() {
                            String::new()
                        } else if txt0.bytes().all(|b| b >= 0x20 && b != b'\r' && b < 0x7f && b != b' ') {
                            txt0.to_string()
                        } else {
                            clean(&txt0.replace('\r', ""))
                        };
                        if !t.is_ascii() && exotic(&t) {
                            any_exotic = true;
                        }
                        Rc::from(t.as_str())
                    }
                };
                if kind == b'n' && !colw.is_empty() && t_a.unwrap_or("n") == "n" && is_long_fraction(&txt) {
                    let f = match pyidx(sidx, self.xf_fmt.len())? {
                        Some(i) if sidx < self.xf_fmt.len() as i64 => self.xf_fmt[i].as_str(),
                        _ => "General",
                    };
                    if f == "General" || f == "GENERAL" || f.is_empty() {
                        let mc = colw.get(&cc).map_or(0.0, |w| *w).trunc() as i64 - 1;
                        let ip = txt.split('.').next().unwrap().chars().count() as i64;
                        if mc >= 4 && txt.chars().count() as i64 > mc && mc > ip {
                            let x: f64 = txt.parse().map_err(|_| Bail("float".into()))?;
                            let mut t2 = format!("{:.*}", (mc - ip - 1) as usize, x);
                            while t2.ends_with('0') {
                                t2.pop();
                            }
                            if t2.ends_with('.') {
                                t2.pop();
                            }
                            txt = Rc::from(t2.as_str());
                        }
                    }
                }
                let s_i = sidx;
                let in_bord = s_i < self.xf_bord.len() as i64;
                let bi = if in_bord { pyidx(s_i, self.xf_bord.len())? } else { None };
                if let Some(i) = bi {
                    let bd = self.xf_bord[i];
                    if bd.0 || bd.1 {
                        bordered.insert((rr, cc));
                        if s_i < self.xf_bord4.len() as i64 {
                            if let Some(j) = pyidx(s_i, self.xf_bord4.len())? {
                                sides.insert((rr, cc), self.xf_bord4[j]);
                            }
                        }
                    }
                }
                let _ = &mut kind;
                if !strip(&txt).is_empty() {
                    if txt.len() > self.remaining_text {
                        bail!("xlsx: expanded cell text budget");
                    }
                    self.remaining_text -= txt.len();
                    cells.insert((rr, cc), (txt.clone(), kind));
                    let b = match pyidx(s_i, self.xf_bold.len())? {
                        Some(i) if s_i < self.xf_bold.len() as i64 => self.xf_bold[i],
                        _ => Bold::default(),
                    };
                    bold.insert((rr, cc), b);
                } else if let Some(i) = bi {
                    let bd = self.xf_bord[i];
                    if bd.0 && bd.1 {
                        ghost.insert((rr, cc));
                    }
                }
            }
        }
        if any_exotic {
            bail!("exotic-text");
        }
        let mut merges: Vec<Merge> = Vec::new();
        for mc in children(desc(Some(root), "mergeCells"), "mergeCell") {
            let rf = attr(Some(mc), "ref").unwrap_or("");
            let mut parts = rf.split(':');
            let a = parts.next().unwrap_or("");
            let b = parts.next().unwrap_or("");
            let p0 = col_index(Some(a))?;
            let p1 = col_index(Some(if b.is_empty() { a } else { b }))?;
            if let (Some((r0, c0)), Some((r1, c1))) = (p0, p1) {
                merges.push((r0, c0, r1, c1));
            }
        }
        let mut links: Links = Vec::new();
        for h in children(desc(Some(root), "hyperlinks"), "hyperlink") {
            let p = col_index(Some(attr(Some(h), "ref").unwrap_or("")))?;
            if let Some((r0, c0)) = p {
                if let Some(t) = srels.get(rid(h, "id")) {
                    if t.ext {
                        let v: Rc<str> = Rc::from(t.tgt.as_str());
                        match links.iter_mut().find(|e| e.0 == (r0, c0)) {
                            Some(e) => e.1 = v,
                            None => links.push(((r0, c0), v)),
                        }
                    }
                }
            }
        }
        if exotic(name) {
            bail!("exotic-name");
        }
        let mut blocks: Vec<V> = vec![dict(vec![
            ("t", s("p")),
            ("text", s(name)),
            ("role", s("paragraph")),
            ("outline", V::Int(1)),
            ("style", dict(vec![("bold", V::Bool(true))])),
            ("page", V::Int(page)),
            ("sheet_name", V::Bool(true)),
        ])];
        let gaps = spacer_rows(&fl.l, &rowh, &cells, dflt_h);
        let cx = regions::Ctx { from_xls: false, grid: false, bordered: &bordered, csv: false };
        blocks.extend(regions::regions(&cx, &cells, &merges, &bold, &links, page, &hidden_rows, &hidden_cols, &gaps, &ghost)?);
        let dr_blocks = self.drawings(&srels, page)?;
        let (tb, rest): (Vec<V>, Vec<V>) = dr_blocks.into_iter().partition(|b| b.get("textbox").map_or(false, |v| v.truthy()));
        insert_textboxes(&mut blocks, tb)?;
        blocks.extend(rest);
        for k in srels.order.iter() {
            let r = &srels.map[k];
            if r.typ == "comments" && z.has(&r.tgt) {
                let b = read_part(z, &r.tgt)?;
                let t = decode(&b)?;
                let d = parse(t)?;
                for cm in children(desc(Some(d.root_element()), "commentList"), "comment") {
                    let mut tt = String::new();
                    for x in cm.descendants().filter(|x| x.is_element() && ln(*x) == "t") {
                        tt.push_str(&el_text(x));
                    }
                    let t = strip(&tt).to_string();
                    if !t.is_empty() {
                        self.comments.push(dict(vec![("sheet", s(name)), ("cell", ostr(attr(Some(cm), "ref"))), ("text", s(&t)), ("page", V::Int(page))]));
                    }
                }
            }
        }
        Ok(blocks)
    }

    fn drawings(&self, srels: &Rels, page: i64) -> R<Vec<V>> {
        let z = self.z;
        let mut out = Vec::new();
        for k in srels.order.iter() {
            let r = &srels.map[k];
            if r.typ != "drawing" || !z.has(&r.tgt) {
                continue;
            }
            let b = read_part(z, &r.tgt)?;
            let t = decode(&b)?;
            let d = parse(t)?;
            let drels = rels_of(z, &r.tgt)?;
            for anchor in xmlt::elems(Some(d.root_element())) {
                let an = ln(anchor);
                if matches!(an, "twoCellAnchor" | "oneCellAnchor" | "absoluteAnchor" | "AlternateContent") && self.fl.l.sheettextbox {
                    shape_text(anchor, page, &mut out)?;
                }
                let cnv = desc(Some(anchor), "cNvPr");
                let descr = attr(cnv, "descr").unwrap_or("");
                let title = attr(cnv, "title").unwrap_or("");
                let alt = strip(&format!("{}{}", descr, if !title.is_empty() { format!(" {}", title) } else { String::new() })).to_string();
                if let Some(ch) = desc(Some(anchor), "chart") {
                    let ctgt: String = drels.get(rid(ch, "id")).map(|r| r.tgt.clone()).unwrap_or_default();
                    let b = dict(vec![("t", s("figure")), ("kind", s("chart")), ("alt", s(&alt)), ("src", if ctgt.is_empty() { V::None } else { s(&ctgt) }), ("page", V::Int(page))]);
                    if z.has(&ctgt) {
                        let bytes = read_part(z, &ctgt)?;
                        let (tab, ttl) = self.hooks.chart_table(&bytes)?;
                        if let Some(tab) = tab {
                            b.set("data", tab);
                            b.set("alt", s(if alt.is_empty() { &ttl } else { &alt }));
                        }
                    }
                    out.push(b);
                    continue;
                }
                if let Some(blip) = desc(Some(anchor), "blip") {
                    let src = drels.get(rid(blip, "embed")).map(|r| r.tgt.clone()).unwrap_or_default();
                    out.push(dict(vec![("t", s("figure")), ("kind", s("image")), ("alt", s(&alt)), ("page", V::Int(page)), ("src", if src.is_empty() { V::None } else { s(&src) })]));
                }
            }
        }
        Ok(out)
    }
}

fn is_long_fraction(t: &str) -> bool {
    let b = t.as_bytes();
    let mut i = 0;
    if i < b.len() && b[i] == b'-' {
        i += 1;
    }
    let s = i;
    while i < b.len() && b[i].is_ascii_digit() {
        i += 1;
    }
    if i == s || i >= b.len() || b[i] != b'.' {
        return false;
    }
    i += 1;
    let f = i;
    while i < b.len() && b[i].is_ascii_digit() {
        i += 1;
    }
    i == b.len() && i - f >= 7
}

pub fn strip_nonword(s: &str) -> String {
    s.chars().filter(|c| crate::unitab2::is_w(*c)).collect()
}

fn shape_text(anchor: N, page: i64, out: &mut Vec<V>) -> R<()> {
    let fr = desc(Some(anchor), "from");
    let mut row0: Option<i64> = None;
    if let Some(f) = fr {
        if let Some(r) = child(Some(f), "row") {
            let has_text = r.first_child().map_or(false, |c| c.is_text());
            if has_text {
                row0 = py_int(&el_text(r))?;
            }
        }
    }
    fn walk(el: N, page: i64, row0: Option<i64>, out: &mut Vec<V>) -> R<()> {
        for x in el.children().filter(|c| c.is_element()) {
            let n = ln(x);
            if n == "Fallback" {
                continue;
            }
            if n == "txBody" {
                for p in children(Some(x), "p") {
                    let mut t = String::new();
                    for r in p.children().filter(|c| c.is_element()) {
                        match ln(r) {
                            "r" | "fld" => {
                                for y in r.children().filter(|c| c.is_element() && ln(*c) == "t") {
                                    t.push_str(&el_text(y));
                                }
                            }
                            "br" => t.push('\n'),
                            _ => {}
                        }
                    }
                    let t = strip(&clean(&t)).to_string();
                    if !t.is_empty() {
                        out.push(para(&t, page, false, vec![("row0", V::Int(row0.unwrap_or(1_000_000_000))), ("textbox", V::Bool(true))]));
                    }
                }
            } else {
                walk(x, page, row0, out)?;
            }
        }
        Ok(())
    }
    walk(anchor, page, row0, out)
}

pub struct XlOut {
    pub v: V,
}

pub fn read_xlsx(z: &Zip, fl: &Flags, hooks: &dyn Hooks) -> R<V> {
    let mut rd = Rd::new(z, fl, hooks)?;
    let sheets = rd.sheets.clone();
    let mut per: Vec<Vec<V>> = Vec::new();
    for (k, (name, part)) in sheets.iter().enumerate() {
        per.push(rd.sheet(name, part, k as i64 + 1)?);
    }
    let per = generic_sheet_title(&fl.l, drop_blank_sheets(&fl.l, per, false), false);
    let mut blocks: Vec<V> = Vec::new();
    for bl in per {
        blocks.extend(bl);
    }
    regions::note_rows(&mut blocks);
    numfmt::set_lang(None);
    let meta = dict(vec![("title", V::None), ("author", V::None), ("creation date", V::None), ("modification date", V::None)]);
    Ok(dict(vec![
        ("blocks", list(blocks)),
        ("meta", meta),
        ("n_pages", V::Int(std::cmp::max(1, rd.sheets.len() as i64))),
        ("page_wh", V::None),
        ("comments", list(rd.comments.clone())),
        ("warnings", list(rd.warnings.iter().map(|w| s(w)).collect())),
        ("cfg", dict(vec![("implicit_headings", V::Bool(false)), ("no_degen", V::Bool(true)), ("hc_pseudofn", V::Bool(false))])),
    ]))
}

#[allow(dead_code)]
fn _u(_: BTreeSet<i64>) {}

pub fn insert_textboxes(blocks: &mut Vec<V>, tb: Vec<V>) -> R<()> {
    for b in tb {
        let brow = match b.get("row0") {
            Some(V::Int(i)) => i,
            _ => bail!("row0"),
        };
        let mut at = blocks.len();
        for (i, x) in blocks.iter().enumerate() {
            if i == 0 {
                continue;
            }
            let xr = match x.get("row0") {
                None => 1_000_000_000,
                Some(V::Int(v)) => v,
                Some(V::None) => continue,
                _ => bail!("row0-type"),
            };
            if xr > brow && !x.get("textbox").map_or(false, |v| v.truthy()) {
                at = i;
                break;
            }
        }
        blocks.insert(at, b);
    }
    Ok(())
}

pub fn dbg_rss(tag: &str) {
    if std::env::var("XL_DBG").is_ok() {
        let s = std::fs::read_to_string("/proc/self/statm").unwrap_or_default();
        let rss: u64 = s.split_whitespace().nth(1).and_then(|x| x.parse().ok()).unwrap_or(0);
        eprintln!("[xl] {} rss {} MB", tag, rss * 4096 / 1048576);
    }
}

pub mod py;

fn has_superscript(b: &[u8]) -> bool {
    b.windows(13).any(|w| w == b"\"superscript\"")
}

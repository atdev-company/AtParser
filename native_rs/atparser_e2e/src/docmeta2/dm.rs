// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use crate::bail;
use crate::util::{is_space, strip, Bail};
use crate::unitab::is_nd;
use pyo3::prelude::*;
use pyo3::types::{PyBool, PyDict, PyList};

pub type R<T> = Result<T, Bail>;

#[derive(Clone, Debug, PartialEq)]
pub enum MV {
    N,
    B(bool),
    I(i64),
    F(f64),
    S(String),
    L(Vec<MV>),
    D(Vec<(String, MV)>),
}
impl MV {
    pub fn s(x: &str) -> MV {
        MV::S(x.to_string())
    }
    pub fn os(x: Option<String>) -> MV {
        match x {
            Some(s) => MV::S(s),
            None => MV::N,
        }
    }
    pub fn to_py<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        Ok(match self {
            MV::N => py.None().into_bound(py),
            MV::B(b) => PyBool::new(py, *b).to_owned().into_any(),
            MV::I(i) => i.into_pyobject(py)?.into_any(),
            MV::F(f) => f.into_pyobject(py)?.into_any(),
            MV::S(s) => s.as_str().into_pyobject(py)?.into_any(),
            MV::L(l) => {
                let o = PyList::empty(py);
                for x in l {
                    o.append(x.to_py(py)?)?;
                }
                o.into_any()
            }
            MV::D(d) => {
                let o = PyDict::new(py);
                for (k, v) in d {
                    o.set_item(k.as_str(), v.to_py(py)?)?;
                }
                o.into_any()
            }
        })
    }
}

pub const STR_FIELDS: [&str; 16] = [
    "title", "subject", "description", "language", "last_modified_by", "category", "revision", "content_status", "identifier", "publisher", "rights",
    "template", "application", "producer", "company", "manager",
];
pub const DATE_FIELDS: [&str; 3] = ["created", "modified", "printed"];

#[derive(Default)]
pub struct Dm {
    pub strs: Vec<Option<String>>,
    pub dates: Vec<Option<String>>,
    pub authors: Vec<String>,
    pub keywords: Vec<String>,
    pub page_count: Option<i64>,
    pub slide_count: Option<i64>,
    pub sheet_count: Option<i64>,
    pub sheet_names: Option<Vec<String>>,
    pub stated: Vec<(String, i64)>,
    pub custom: Vec<(String, MV)>,
    pub raw: Vec<(String, Vec<(String, MV)>)>,
    pub standards: Vec<String>,
    pub errors: Vec<String>,
    pub email: MV,
    pub image: MV,
    pub text: MV,
}
impl Default for MV {
    fn default() -> MV {
        MV::N
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Dt {
    pub y: i64,
    pub mo: i64,
    pub d: i64,
    pub h: i64,
    pub mi: i64,
    pub s: i64,
    pub tz: Option<i64>,
}
pub fn is_leap(y: i64) -> bool {
    (y % 4 == 0 && y % 100 != 0) || y % 400 == 0
}
pub fn dim(y: i64, m: i64) -> i64 {
    match m {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        _ => {
            if is_leap(y) {
                29
            } else {
                28
            }
        }
    }
}
pub fn mk(y: i64, mo: i64, d: i64, h: i64, mi: i64, s: i64, tz: Option<i64>) -> Option<Dt> {
    if !(1..=9999).contains(&y) || !(1..=12).contains(&mo) || d < 1 || d > dim(y, mo) || !(0..=23).contains(&h) || !(0..=59).contains(&mi) || !(0..=59).contains(&s) {
        return None;
    }
    Some(Dt { y, mo, d, h, mi, s, tz })
}
pub fn fmt_dt(d: &Dt) -> Option<String> {
    if d.y < 1602 || d.y > 9000 {
        return None;
    }
    let base = format!("{:04}-{:02}-{:02}T{:02}:{:02}:{:02}", d.y, d.mo, d.d, d.h, d.mi, d.s);
    Some(match d.tz {
        None => base,
        Some(0) => base + "Z",
        Some(t) => {
            let sign = if t >= 0 { '+' } else { '-' };
            let a = t.abs();
            format!("{}{}{:02}:{:02}", base, sign, a / 60, a % 60)
        }
    })
}
fn tzf(s: Option<&str>) -> Option<i64> {
    let s = s?;
    if s.is_empty() {
        return None;
    }
    if s.eq_ignore_ascii_case("z") {
        return Some(0);
    }
    let t: String = s.chars().filter(|c| *c != '\'' && *c != ':').collect();
    let b = t.as_bytes();
    let sign = if b[0] == b'-' { -1 } else { 1 };
    let hh: i64 = t.get(1..3)?.parse().ok()?;
    let mm: i64 = if t.len() >= 5 { t.get(3..5)?.parse().ok()? } else { 0 };
    if hh > 14 || mm > 59 {
        return None;
    }
    Some(sign * (hh * 60 + mm))
}

pub fn clean(v: &str) -> Option<String> {
    let t = v.trim_matches('\0');
    let v = if t.contains('\0') { v.split('\0').next().unwrap_or("") } else { t };
    let mut s = String::with_capacity(v.len());
    for c in v.chars() {
        if matches!(c, '\x00'..='\x08' | '\x0b' | '\x0c' | '\x0e'..='\x1f' | '\x7f') {
            s.push(' ');
        } else {
            s.push(c);
        }
    }
    let t = strip(&s);
    if t.is_empty() {
        None
    } else {
        Some(t.to_string())
    }
}
pub fn clean_o(v: Option<&str>) -> Option<String> {
    v.and_then(clean)
}
fn ad(c: u8) -> bool {
    c.is_ascii_digit()
}
fn dnum(b: &[u8], i: usize, n: usize) -> Option<i64> {
    if i + n > b.len() || !b[i..i + n].iter().all(|c| ad(*c)) {
        return None;
    }
    std::str::from_utf8(&b[i..i + n]).ok()?.parse().ok()
}
fn drun(b: &[u8], i: usize) -> usize {
    let mut j = i;
    while j < b.len() && ad(b[j]) {
        j += 1;
    }
    j
}
fn wsb(b: &[u8], mut i: usize) -> usize {
    while i < b.len() {
        if b[i] == b' ' || (9..=13).contains(&b[i]) || (28..=31).contains(&b[i]) {
            i += 1;
            continue;
        }
        if b[i] < 0x80 {
            break;
        }
        let n = if b[i] >= 0xf0 { 4 } else if b[i] >= 0xe0 { 3 } else { 2 };
        match b.get(i..i + n).and_then(|x| std::str::from_utf8(x).ok()).and_then(|x| x.chars().next()) {
            Some(c) if is_space(c) => i += n,
            _ => break,
        }
    }
    i
}
struct Iso<'a> {
    y: &'a [u8],
    mo: Option<&'a [u8]>,
    d: Option<&'a [u8]>,
    h: Option<&'a [u8]>,
    mi: Option<&'a [u8]>,
    sec: Option<&'a [u8]>,
    tz: Option<&'a [u8]>,
}
fn iso_tail(b: &[u8], p: usize) -> Option<Option<&[u8]>> {
    let q = wsb(b, p);
    if q == b.len() {
        return Some(None);
    }
    if (b[q] == b'Z' || b[q] == b'z') && q + 1 == b.len() {
        return Some(Some(&b[q..q + 1]));
    }
    if (b[q] == b'+' || b[q] == b'-') && dnum(b, q + 1, 2).is_some() {
        let e = q + 3;
        if e < b.len() {
            if b[e] == b':' && dnum(b, e + 1, 2).is_some() && e + 3 == b.len() {
                return Some(Some(&b[q..e + 3]));
            }
            if dnum(b, e, 2).is_some() && e + 2 == b.len() {
                return Some(Some(&b[q..e + 2]));
            }
            return None;
        }
        return Some(Some(&b[q..e]));
    }
    None
}
fn iso_match(b: &[u8]) -> Option<Iso<'_>> {
    dnum(b, 0, 4)?;
    let y = &b[0..4];
    let tail_only = |p: usize, mo, d, h, mi, sec| -> Option<Iso<'_>> {
        let tz = iso_tail(b, p)?;
        Some(Iso { y, mo, d, h, mi, sec, tz })
    };
    if b.len() > 4 && b[4] == b'-' {
        let r = drun(b, 5) - 5;
        let mut ml = r.min(2);
        while ml >= 1 {
            let mo = &b[5..5 + ml];
            let p = 5 + ml;
            if p < b.len() && b[p] == b'-' {
                let r2 = drun(b, p + 1) - (p + 1);
                let mut dl = r2.min(2);
                while dl >= 1 {
                    let d = &b[p + 1..p + 1 + dl];
                    let p2 = p + 1 + dl;
                    if p2 < b.len() && (b[p2] == b'T' || b[p2] == b't' || b[p2] == b' ') {
                        let r3 = drun(b, p2 + 1) - (p2 + 1);
                        let mut hl = r3.min(2);
                        while hl >= 1 {
                            let h = &b[p2 + 1..p2 + 1 + hl];
                            let p3 = p2 + 1 + hl;
                            if p3 < b.len() && b[p3] == b':' && dnum(b, p3 + 1, 2).is_some() {
                                let mi = &b[p3 + 1..p3 + 3];
                                let p4 = p3 + 3;
                                if p4 < b.len() && b[p4] == b':' && dnum(b, p4 + 1, 2).is_some() {
                                    let sec = &b[p4 + 1..p4 + 3];
                                    let mut p5 = p4 + 3;
                                    if p5 < b.len() && (b[p5] == b'.' || b[p5] == b',') && drun(b, p5 + 1) > p5 + 1 {
                                        p5 = drun(b, p5 + 1);
                                    }
                                    if let Some(m) = tail_only(p5, Some(mo), Some(d), Some(h), Some(mi), Some(sec)) {
                                        return Some(m);
                                    }
                                    if p5 != p4 + 3 {
                                        if let Some(m) = tail_only(p4 + 3, Some(mo), Some(d), Some(h), Some(mi), Some(sec)) {
                                            return Some(m);
                                        }
                                    }
                                }
                                if let Some(m) = tail_only(p4, Some(mo), Some(d), Some(h), Some(mi), None) {
                                    return Some(m);
                                }
                            }
                            hl -= 1;
                        }
                    }
                    if let Some(m) = tail_only(p2, Some(mo), Some(d), None, None, None) {
                        return Some(m);
                    }
                    dl -= 1;
                }
            }
            if let Some(m) = tail_only(p, Some(mo), None, None, None, None) {
                return Some(m);
            }
            ml -= 1;
        }
    }
    tail_only(4, None, None, None, None, None)
}
fn pnum(b: &[u8]) -> i64 {
    std::str::from_utf8(b).unwrap().parse().unwrap()
}
fn date_iso(y: i64, m: i64, d: i64) -> Option<String> {
    if !(1..=9999).contains(&y) || !(1..=12).contains(&m) || d < 1 || d > dim(y, m) {
        return None;
    }
    Some(format!("{:04}-{:02}-{:02}", y, m, d))
}
fn locale_match(s: &str) -> Option<(i64, i64, i64)> {
    let c: Vec<char> = s.chars().collect();
    let n = c.len();
    let dg = |i: usize| i < n && c[i].is_ascii_digit();
    for i in 0..4 {
        if !dg(i) {
            return None;
        }
    }
    let ws = |mut i: usize| {
        while i < n && is_space(c[i]) {
            i += 1;
        }
        i
    };
    let y: i64 = c[0..4].iter().collect::<String>().parse().ok()?;
    let p = ws(4);
    if !(p < n && matches!(c[p], '.' | '/' | '년')) {
        return None;
    }
    let p = ws(p + 1);
    let mut r = 0;
    while dg(p + r) {
        r += 1;
    }
    let mut ml = r.min(2);
    while ml >= 1 {
        let m: i64 = c[p..p + ml].iter().collect::<String>().parse().ok()?;
        let q = ws(p + ml);
        if q < n && matches!(c[q], '.' | '/' | '월') {
            let q = ws(q + 1);
            let mut r2 = 0;
            while dg(q + r2) {
                r2 += 1;
            }
            let mut dl = r2.min(2);
            while dl >= 1 {
                let d: i64 = c[q..q + dl].iter().collect::<String>().parse().ok()?;
                let e = ws(q + dl);
                if e == n || (e < n && matches!(c[e], '.' | '일') && ws(e + 1) == n) {
                    return Some((y, m, d));
                }
                dl -= 1;
            }
        }
        ml -= 1;
    }
    None
}
fn exif_match(b: &[u8]) -> Option<(i64, i64, i64, i64, i64, i64, Option<String>)> {
    let y = dnum(b, 0, 4)?;
    if b.get(4) != Some(&b':') {
        return None;
    }
    let mo = dnum(b, 5, 2)?;
    if b.get(7) != Some(&b':') {
        return None;
    }
    let d = dnum(b, 8, 2)?;
    if !matches!(b.get(10), Some(b' ') | Some(b'T')) {
        return None;
    }
    let h = dnum(b, 11, 2)?;
    if b.get(13) != Some(&b':') {
        return None;
    }
    let mi = dnum(b, 14, 2)?;
    let p0 = 16;
    let tails = |p: usize| -> Option<Option<String>> {
        let mut q = p;
        if q < b.len() && b[q] == b'.' && drun(b, q + 1) > q + 1 {
            q = drun(b, q + 1);
        }
        let q = wsb(b, q);
        if q == b.len() {
            return Some(None);
        }
        if b[q] == b'Z' && q + 1 == b.len() {
            return Some(Some("Z".into()));
        }
        if (b[q] == b'+' || b[q] == b'-') && dnum(b, q + 1, 2).is_some() {
            let e = q + 3;
            if e < b.len() && b[e] == b':' && dnum(b, e + 1, 2).is_some() && e + 3 == b.len() {
                return Some(Some(String::from_utf8_lossy(&b[q..]).into()));
            }
            if dnum(b, e, 2).is_some() && e + 2 == b.len() {
                return Some(Some(String::from_utf8_lossy(&b[q..]).into()));
            }
        }
        None
    };
    if p0 < b.len() && b[p0] == b':' && dnum(b, p0 + 1, 2).is_some() {
        let sec = dnum(b, p0 + 1, 2)?;
        if let Some(tz) = tails(p0 + 3) {
            return Some((y, mo, d, h, mi, sec, tz));
        }
    }
    let tz = tails(p0)?;
    Some((y, mo, d, h, mi, 0, tz))
}
type Pdfd = (String, Option<String>, Option<String>, Option<String>, Option<String>, Option<String>, Option<String>);
fn pdfd_match(s: &str) -> Option<Pdfd> {
    let b = s.as_bytes();
    let mut p = 0;
    if b.len() >= 2 && (b[0] == b'D' || b[0] == b'd') && b[1] == b':' {
        p = 2;
    }
    dnum(b, p, 4)?;
    let y = s[p..p + 4].to_string();
    p += 4;
    let mut g: Vec<Option<String>> = vec![];
    for _ in 0..5 {
        if dnum(b, p, 2).is_some() {
            g.push(Some(s[p..p + 2].to_string()));
            p += 2;
        } else {
            g.push(None);
        }
    }
    let mut seen_none = false;
    for x in g.iter_mut() {
        if x.is_none() {
            seen_none = true;
        } else if seen_none {
            return None;
        }
    }
    let q = wsb(b, p);
    let mut tz = None;
    if q < b.len() {
        if b[q] == b'Z' || b[q] == b'z' {
            tz = Some(s[q..q + 1].to_string());
        } else if (b[q] == b'+' || b[q] == b'-') && dnum(b, q + 1, 2).is_some() {
            let mut e = q + 3;
            if e < b.len() && b[e] == b'\'' {
                e += 1;
            }
            if dnum(b, e, 2).is_some() {
                e += 2;
                if e < b.len() && b[e] == b'\'' {
                    e += 1;
                }
            }
            tz = Some(s[q..e].to_string());
        }
    }
    Some((y, g[0].clone(), g[1].clone(), g[2].clone(), g[3].clone(), g[4].clone(), tz))
}
pub fn norm_date_str(v: &str) -> R<Option<String>> {
    let s = match clean(v) {
        Some(x) => x,
        None => return Ok(None),
    };
    if s.chars().any(|c| !c.is_ascii() && is_nd(c)) {
        bail!("dm-date-unicode-digit");
    }
    let b = s.as_bytes();
    if let Some(m) = iso_match(b) {
        let y = pnum(m.y);
        if y < 1602 {
            return Ok(None);
        }
        let mo = match m.mo {
            None => return Ok(Some(format!("{:04}", y))),
            Some(x) => pnum(x),
        };
        if !(1..=12).contains(&mo) {
            return Ok(None);
        }
        let d = match m.d {
            None => return Ok(Some(format!("{:04}-{:02}", y, mo))),
            Some(x) => pnum(x),
        };
        let h = match m.h {
            None => return Ok(date_iso(y, mo, d)),
            Some(x) => pnum(x),
        };
        let mi = pnum(m.mi.unwrap());
        let sec = m.sec.map_or(0, pnum);
        let tz = tzf(m.tz.map(|x| std::str::from_utf8(x).unwrap()));
        return Ok(mk(y, mo, d, h, mi, sec, tz).and_then(|dd| fmt_dt(&dd)));
    }
    if let Some((y, m, d)) = locale_match(&s) {
        return Ok(date_iso(y, m, d));
    }
    if let Some((y, mo, d, h, mi, sec, tz)) = exif_match(b) {
        return Ok(mk(y, mo, d, h, mi, sec, tzf(tz.as_deref())).and_then(|dd| fmt_dt(&dd)));
    }
    if let Some((y, mo, d, h, mi, sec, tz)) = pdfd_match(&s) {
        let digits8 = {
            let mut n = 0;
            while n < b.len() && b[n].is_ascii_digit() {
                n += 1;
            }
            n >= 8
        };
        if s.starts_with("D:") || digits8 {
            let yi: i64 = y.parse().unwrap();
            let mo = match mo {
                None => return Ok(if yi > 1601 { Some(y) } else { None }),
                Some(x) => x,
            };
            let d = match d {
                None => {
                    let mi_: i64 = mo.parse().unwrap();
                    return Ok(if (1..=12).contains(&mi_) { Some(format!("{}-{}", y, mo)) } else { None });
                }
                Some(x) => x,
            };
            let p = |x: &Option<String>| -> i64 { x.as_deref().map_or(0, |t| t.parse().unwrap()) };
            let dd = mk(yi, mo.parse().unwrap(), d.parse().unwrap(), p(&h), p(&mi), p(&sec), tzf(tz.as_deref()));
            let dd = match dd {
                None => return Ok(None),
                Some(x) => x,
            };
            if h.is_none() {
                return Ok(date_iso(dd.y, dd.mo, dd.d));
            }
            return Ok(fmt_dt(&dd));
        }
    }
    Ok(crate::e2e::mail::hdrval::parsedate_to_datetime(&s)?.and_then(|(y, mo, d, h, mi, sec, tz)| fmt_dt(&Dt { y, mo, d, h, mi, s: sec, tz: tz.map(|t| t.div_euclid(60)) })))
}
pub fn norm_dt(d: &Dt) -> Option<String> {
    fmt_dt(d)
}

pub fn split_ws(s: &str) -> usize {
    s.split(is_space).filter(|x| !x.is_empty()).count()
}
pub fn split_list(items: &[&str], authors: bool) -> Vec<String> {
    let is_sep = |c: char| -> bool {
        if authors {
            matches!(c, ';' | '\u{ff1b}' | '\n' | '\r')
        } else {
            matches!(c, ',' | ';' | '\u{ff0c}' | '\u{ff1b}' | '\u{3001}' | '\n' | '\r')
        }
    };
    let mut out: Vec<String> = vec![];
    for it in items {
        let it = match clean(it) {
            Some(x) => x,
            None => continue,
        };
        for p in it.split(is_sep) {
            if let Some(p) = clean(p) {
                if !out.contains(&p) {
                    out.push(p);
                }
            }
        }
    }
    out
}
pub fn int_of(s: &str) -> R<Option<i64>> {
    let t = strip(s);
    if t.is_empty() {
        return Ok(None);
    }
    if !t.is_ascii() {
        bail!("dm-int-unicode");
    }
    let low = t.to_ascii_lowercase();
    if low.contains('_') {
        bail!("dm-int-underscore");
    }
    if low.contains("inf") {
        bail!("dm-int-inf");
    }
    if low.contains("nan") {
        return Ok(None);
    }
    match low.parse::<f64>() {
        Ok(f) => {
            if !f.is_finite() || f.abs() >= 9.0e15 {
                bail!("dm-int-big");
            }
            Ok(Some(f.trunc() as i64))
        }
        Err(_) => Ok(None),
    }
}

impl Dm {
    pub fn new() -> Dm {
        Dm { strs: vec![None; 16], dates: vec![None; 3], ..Default::default() }
    }
    fn si(f: &str) -> Option<usize> {
        STR_FIELDS.iter().position(|x| *x == f)
    }
    pub fn get_str(&self, f: &str) -> Option<&String> {
        Self::si(f).and_then(|i| self.strs[i].as_ref())
    }
    pub fn put_str(&mut self, field: &str, value: Option<&str>) {
        let v = clean_o(value);
        self.set_str(field, v, false)
    }
    pub fn set_str(&mut self, field: &str, v: Option<String>, force: bool) {
        if let (Some(v), Some(i)) = (v, Self::si(field)) {
            if force || self.strs[i].is_none() {
                self.strs[i] = Some(v);
            }
        }
    }
    pub fn put_date(&mut self, field: &str, value: Option<&str>) -> R<()> {
        let v = match value {
            None => None,
            Some(s) => norm_date_str(s)?,
        };
        self.set_date(field, v);
        Ok(())
    }
    pub fn set_date(&mut self, field: &str, v: Option<String>) {
        if let (Some(v), Some(i)) = (v, DATE_FIELDS.iter().position(|x| *x == field)) {
            if self.dates[i].is_none() {
                self.dates[i] = Some(v);
            }
        }
    }
    pub fn put_dt(&mut self, field: &str, d: &Dt) {
        self.set_date(field, fmt_dt(d));
    }
    pub fn put_list(&mut self, field: &str, lst: Vec<String>, force: bool) {
        if lst.is_empty() {
            return;
        }
        let tgt = if field == "authors" { &mut self.authors } else { &mut self.keywords };
        if force || tgt.is_empty() {
            let mut out: Vec<String> = vec![];
            for x in lst {
                if !out.contains(&x) {
                    out.push(x);
                }
            }
            *tgt = out;
        }
    }
    pub fn put_split(&mut self, field: &str, value: Option<&str>) {
        if let Some(v) = value {
            let l = split_list(&[v], field == "authors");
            self.put_list(field, l, false);
        }
    }
    pub fn put_items(&mut self, field: &str, items: &[&str]) {
        let l: Vec<String> = items.iter().filter_map(|x| clean(x)).collect();
        self.put_list(field, l, false);
    }
    pub fn put_count(&mut self, field: &str, value: Option<i64>, force: bool) {
        let v = match value {
            Some(v) if v < 0 || (v == 0 && !force) => None,
            x => x,
        };
        if let Some(v) = v {
            let slot = match field {
                "page_count" => &mut self.page_count,
                "slide_count" => &mut self.slide_count,
                _ => &mut self.sheet_count,
            };
            if force || slot.is_none() {
                *slot = Some(v);
            }
        }
    }
    pub fn put_count_str(&mut self, field: &str, value: Option<&str>, force: bool) -> R<()> {
        let v = match value {
            None => None,
            Some(s) => int_of(s)?,
        };
        self.put_count(field, v, force);
        Ok(())
    }
    pub fn stat(&mut self, key: &str, value: i64) {
        if value >= 0 && !self.stated.iter().any(|(k, _)| k == key) {
            self.stated.push((key.to_string(), value));
        }
    }
    pub fn stat_str(&mut self, key: &str, value: &str) -> R<()> {
        if let Some(v) = int_of(value)? {
            self.stat(key, v);
        }
        Ok(())
    }
    pub fn raw(&mut self, std: &str, key: &str, value: MV) {
        let value = match value {
            MV::N => return,
            MV::S(s) if s.chars().count() > 2000 => {
                let mut t: String = s.chars().take(2000).collect();
                t.push_str("...");
                MV::S(t)
            }
            x => x,
        };
        let pos = match self.raw.iter().position(|(k, _)| k == std) {
            Some(p) => p,
            None => {
                self.raw.push((std.to_string(), vec![]));
                self.raw.len() - 1
            }
        };
        let m = &mut self.raw[pos].1;
        if let Some(e) = m.iter_mut().find(|(k, _)| k == key) {
            e.1 = value;
        } else {
            m.push((key.to_string(), value));
        }
    }
    pub fn raw_s(&mut self, std: &str, key: &str, v: Option<&str>) {
        if let Some(v) = v {
            self.raw(std, key, MV::s(v));
        }
    }
    pub fn custom(&mut self, name: Option<&str>, value: MV) {
        let name = match clean_o(name) {
            Some(n) => n,
            None => return,
        };
        let value = match value {
            MV::S(s) => match clean(&s) {
                Some(x) => MV::S(x),
                None => return,
            },
            MV::N => return,
            MV::L(l) if l.is_empty() => return,
            x => x,
        };
        if !self.custom.iter().any(|(k, _)| *k == name) {
            self.custom.push((name, value));
        }
    }
    pub fn std(&mut self, n: &str) {
        if !self.standards.iter().any(|x| x == n) {
            self.standards.push(n.to_string());
        }
    }
    pub fn to_py<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyDict>> {
        let d = PyDict::new(py);
        for (i, k) in STR_FIELDS.iter().enumerate() {
            match &self.strs[i] {
                Some(s) => d.set_item(*k, s.as_str())?,
                None => d.set_item(*k, py.None())?,
            }
        }
        for (i, k) in DATE_FIELDS.iter().enumerate() {
            match &self.dates[i] {
                Some(s) => d.set_item(*k, s.as_str())?,
                None => d.set_item(*k, py.None())?,
            }
        }
        d.set_item("authors", PyList::new(py, self.authors.iter().map(|s| s.as_str()))?)?;
        d.set_item("keywords", PyList::new(py, self.keywords.iter().map(|s| s.as_str()))?)?;
        d.set_item("page_count", self.page_count)?;
        d.set_item("slide_count", self.slide_count)?;
        d.set_item("sheet_count", self.sheet_count)?;
        match &self.sheet_names {
            Some(l) => d.set_item("sheet_names", PyList::new(py, l.iter().map(|s| s.as_str()))?)?,
            None => d.set_item("sheet_names", py.None())?,
        }
        let st = PyDict::new(py);
        for (k, v) in &self.stated {
            st.set_item(k.as_str(), *v)?;
        }
        d.set_item("stated", st)?;
        let cu = PyDict::new(py);
        for (k, v) in &self.custom {
            cu.set_item(k.as_str(), v.to_py(py)?)?;
        }
        d.set_item("custom", cu)?;
        let raw = PyDict::new(py);
        for (std, kv) in &self.raw {
            let sub = PyDict::new(py);
            for (k, v) in kv {
                sub.set_item(k.as_str(), v.to_py(py)?)?;
            }
            raw.set_item(std.as_str(), sub)?;
        }
        d.set_item("raw", raw)?;
        d.set_item("standards", PyList::new(py, self.standards.iter().map(|s| s.as_str()))?)?;
        d.set_item("errors", PyList::new(py, self.errors.iter().map(|s| s.as_str()))?)?;
        d.set_item("email", self.email.to_py(py)?)?;
        d.set_item("image", self.image.to_py(py)?)?;
        d.set_item("text", self.text.to_py(py)?)?;
        Ok(d)
    }
}

pub fn typed(value: &str, vtype: &str) -> R<MV> {
    let t = vtype.to_lowercase();
    let t = t.as_str();
    if !vtype.is_ascii() {
        bail!("dm-typed-unicode");
    }
    let s = strip(value);
    match t {
        "bool" | "boolean" => {
            let l = s.to_lowercase();
            if !s.is_ascii() {
                bail!("dm-typed-unicode");
            }
            return Ok(MV::B(matches!(l.trim(), "true" | "1" | "-1" | "yes")));
        }
        "i1" | "i2" | "i4" | "i8" | "int" | "ui1" | "ui2" | "ui4" | "ui8" | "uint" | "integer" => {
            if !s.is_ascii() || s.contains('_') {
                bail!("dm-typed-exotic");
            }
            let body = s.trim_start_matches(['+', '-']);
            if s.len() - body.len() <= 1 && !body.is_empty() && body.bytes().all(|c| c.is_ascii_digit()) {
                match s.parse::<i64>() {
                    Ok(v) => return Ok(MV::I(v)),
                    Err(_) => bail!("dm-typed-big"),
                }
            }
        }
        "r4" | "r8" | "decimal" | "float" | "double" | "number" | "percentage" | "currency" | "cy" => {
            if !s.is_ascii() || s.contains('_') {
                bail!("dm-typed-exotic");
            }
            if let Ok(f) = s.parse::<f64>() {
                if !f.is_finite() {
                    bail!("dm-typed-nonfinite");
                }
                if !s.is_empty() && !s.eq_ignore_ascii_case("nan") && !f.is_nan() {
                    if f.is_finite() && f == f.trunc() && !matches!(t, "r4" | "r8" | "float" | "double") {
                        if f.abs() >= 9.0e15 {
                            bail!("dm-typed-big");
                        }
                        return Ok(MV::I(f as i64));
                    }
                    return Ok(MV::F(f));
                }
                bail!("dm-typed-nan");
            }
        }
        "filetime" | "date" | "datetime" | "time" => {
            if let Some(d) = norm_date_str(s)? {
                return Ok(MV::S(d));
            }
            return Ok(MV::os(clean(s)));
        }
        _ => {}
    }
    Ok(MV::os(clean(s)))
}

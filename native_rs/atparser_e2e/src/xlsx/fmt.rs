// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use crate::bail;
use crate::util::*;
use regex::Regex;
use std::collections::HashMap;

macro_rules! rx {
    ($p:expr) => {{
        static R: std::sync::OnceLock<::regex::Regex> = std::sync::OnceLock::new();
        R.get_or_init(|| ::regex::Regex::new($p).unwrap())
    }};
}
pub(crate) use rx;
#[macro_export]
macro_rules! ws {
    () => {
        r"\t\n\x0b\x0c\r\x1c-\x1f \x{85}\x{a0}\x{1680}\x{2000}-\x{200a}\x{2028}\x{2029}\x{202f}\x{205f}\x{3000}"
    };
}

pub fn exotic(s: &str) -> bool {
    crate::rx::exotic_fold(s) || has_exotic_digit(s)
}

pub fn py_float(s: &str) -> R<Option<f64>> {
    let t = strip(s);
    if t.is_empty() {
        return Ok(None);
    }
    let mapped: String;
    let t = if t.is_ascii() {
        t
    } else {
        let mut o = String::with_capacity(t.len());
        for ch in t.chars() {
            if ch.is_ascii() {
                o.push(ch);
            } else if let Some(d) = crate::unitab::nd_value(ch) {
                o.push((b'0' + d) as char);
            } else if crate::unitab::is_digit_char(ch) {
                bail!("float-unicode-digit");
            } else {
                return Ok(None);
            }
        }
        mapped = o;
        &mapped
    };
    let cleaned: String;
    let t = if t.contains('_') {
        let cs: Vec<char> = t.chars().collect();
        let mut o = String::with_capacity(t.len());
        for (i, &ch) in cs.iter().enumerate() {
            if ch == '_' {
                let prev = i > 0 && cs[i - 1].is_ascii_digit();
                let next = i + 1 < cs.len() && cs[i + 1].is_ascii_digit();
                if !(prev && next) {
                    return Ok(None);
                }
            } else {
                o.push(ch);
            }
        }
        cleaned = o;
        &cleaned
    } else {
        t
    };
    let low = t.to_ascii_lowercase();
    let b = low.as_bytes();
    let mut i = 0;
    if b[i] == b'+' || b[i] == b'-' {
        i += 1;
    }
    let rest = &low[i..];
    if rest == "inf" || rest == "infinity" || rest == "nan" {
        return Ok(low.parse::<f64>().ok());
    }
    let ds = i;
    while i < b.len() && b[i].is_ascii_digit() {
        i += 1;
    }
    let mut nd = i - ds;
    if i < b.len() && b[i] == b'.' {
        i += 1;
        let fs = i;
        while i < b.len() && b[i].is_ascii_digit() {
            i += 1;
        }
        nd += i - fs;
    }
    if nd == 0 {
        return Ok(None);
    }
    if i < b.len() && b[i] == b'e' {
        i += 1;
        if i < b.len() && (b[i] == b'+' || b[i] == b'-') {
            i += 1;
        }
        let es = i;
        while i < b.len() && b[i].is_ascii_digit() {
            i += 1;
        }
        if i == es {
            return Ok(None);
        }
    }
    if i != b.len() {
        return Ok(None);
    }
    match low.parse::<f64>() {
        Ok(f) => Ok(Some(f)),
        Err(_) => bail!("float-parse"),
    }
}
pub fn py_float_fin(s: &str) -> R<Option<f64>> {
    match py_float(s)? {
        Some(f) if !f.is_finite() => bail!("float-nonfinite"),
        o => Ok(o),
    }
}

pub fn fmt_g(x: f64, prec: usize) -> String {
    if x == 0.0 {
        return if x.is_sign_negative() { "-0".into() } else { "0".into() };
    }
    let neg = x < 0.0;
    let ax = x.abs();
    let e = format!("{:.*e}", prec - 1, ax);
    let (mant, exp) = e.split_once('e').unwrap();
    let xx: i32 = exp.parse().unwrap();
    let mut out = String::new();
    if neg {
        out.push('-');
    }
    if xx < -4 || xx >= prec as i32 {
        let mut m = mant.to_string();
        if m.contains('.') {
            while m.ends_with('0') {
                m.pop();
            }
            if m.ends_with('.') {
                m.pop();
            }
        }
        out.push_str(&m);
        out.push('e');
        out.push(if xx < 0 { '-' } else { '+' });
        out.push_str(&format!("{:02}", xx.abs()));
    } else {
        let mut s = format!("{:.*}", (prec as i32 - 1 - xx) as usize, ax);
        if s.contains('.') {
            while s.ends_with('0') {
                s.pop();
            }
            if s.ends_with('.') {
                s.pop();
            }
        }
        out.push_str(&s);
    }
    out
}
pub fn fmt_upper_e(x: f64, d: usize) -> String {
    let e = format!("{:.*e}", d, x);
    let (mant, exp) = e.split_once('e').unwrap();
    let xx: i32 = exp.parse().unwrap();
    format!("{}E{}{:02}", mant, if xx < 0 { '-' } else { '+' }, xx.abs())
}
fn group3(int: &str) -> String {
    let b = int.as_bytes();
    let mut out = String::with_capacity(b.len() + b.len() / 3);
    for (i, c) in b.iter().enumerate() {
        if i > 0 && (b.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(*c as char);
    }
    out
}
pub fn fmt_f(x: f64, d: usize, comma: bool) -> String {
    let s = format!("{:.*}", d, x);
    if !comma {
        return s;
    }
    let (neg, body) = match s.strip_prefix('-') {
        Some(b) => (true, b),
        None => (false, s.as_str()),
    };
    let (i, f) = match body.split_once('.') {
        Some((i, f)) => (i, Some(f)),
        None => (body, None),
    };
    let mut o = String::new();
    if neg {
        o.push('-');
    }
    o.push_str(&group3(i));
    if let Some(f) = f {
        o.push('.');
        o.push_str(f);
    }
    o
}

const MONTHS: [&str; 12] = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];
const DAYS: [&str; 7] = ["Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday", "Sunday"];

pub struct Dt {
    pub year: i64,
    pub month: usize,
    pub day: i64,
    pub hour: i64,
    pub minute: i64,
    pub second: i64,
    pub wday: usize,
}
fn civil_from_days(z: i64) -> (i64, usize, i64) {
    let z = z + 719468;
    let era = z.div_euclid(146097);
    let doe = z.rem_euclid(146097);
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    (if m <= 2 { y + 1 } else { y }, m as usize, d)
}
fn modf(x: f64) -> (f64, f64) {
    let ip = x.trunc();
    (x - ip, ip)
}
pub fn add_days(date1904: bool, x: f64) -> R<Option<Dt>> {
    if !x.is_finite() {
        bail!("date-nonfinite");
    }
    if x.abs() >= 1.0e9 {
        return Ok(None);
    }
    let (frac, ip) = modf(x);
    let mut us: i128 = (ip as i128) * 86_400_000_000i128;
    if frac != 0.0 {
        let dnum = 86_400_000_000.0f64 * frac;
        let (f2, i2) = modf(dnum);
        us += i2 as i128;
        let leftover = f2;
        if leftover != 0.0 {
            let mut whole = leftover.round();
            if (whole - leftover).abs() == 0.5 {
                let odd = (us & 1) as f64;
                whole = 2.0 * ((leftover + odd) * 0.5).round() - odd;
            }
            us += whole as i128;
        }
    }
    let base_days: i64 = if date1904 { -24107 } else { -25569 };
    let days_td = us.div_euclid(86_400_000_000i128);
    if days_td.abs() > 999_999_999 {
        return Ok(None);
    }
    let tot_days = base_days as i128 + days_td;
    let rem_us = us.rem_euclid(86_400_000_000i128);
    if tot_days < -719162 || tot_days > 2932896 {
        return Ok(None);
    }
    let (y, m, d) = civil_from_days(tot_days as i64);
    if !(1..=9999).contains(&y) {
        return Ok(None);
    }
    let secs = (rem_us / 1_000_000) as i64;
    Ok(Some(Dt { year: y, month: m, day: d, hour: secs / 3600, minute: (secs / 60) % 60, second: secs % 60, wday: (tot_days as i64 + 3).rem_euclid(7) as usize }))
}

pub fn is_date_fmt(f: &str) -> bool {
    let f2 = rx!(r#""[^"]*"|\[[^\]]*\]|\\."#).replace_all(f, "");
    rx!(r"(?i)[ymdhs]").is_match(&f2) && !rx!(r"[0#?]").is_match(&f2.replace("0.0", ""))
}

pub fn excel_date(d: &Dt, f: &str) -> String {
    let f = rx!(r"\[[^\]]*\]").replace_all(f, "").into_owned();
    let f = rx!(r#""([^"]*)""#).replace_all(&f, "$1").replace('\\', "");
    let ampm = rx!(r"(?i)AM/PM|A/P").is_match(&f);
    let f = rx!(r"(?i)AM/PM|A/P").replace_all(&f, "\x00").into_owned();
    let toks: Vec<&str> = rx!(r"(?i)y+|m+|d+|h+|s+|\x00|.").find_iter(&f).map(|m| m.as_str()).collect();
    let mut out = String::new();
    for (i, t) in toks.iter().enumerate() {
        let lt = t.to_lowercase();
        let n = t.chars().count();
        if lt.starts_with('y') {
            if n > 2 {
                out.push_str(&d.year.to_string());
            } else {
                out.push_str(&format!("{:02}", d.year % 100));
            }
        } else if lt.starts_with('m') {
            let skip = |x: &str| !strip(x).is_empty() && !":/-. ".contains(x);
            let prev = toks[..i].iter().rev().find(|x| skip(x)).map(|x| x.to_lowercase()).unwrap_or_default();
            let nxt = toks[i + 1..].iter().find(|x| skip(x)).map(|x| x.to_lowercase()).unwrap_or_default();
            let minute = n <= 2 && (prev.starts_with('h') || nxt.starts_with('s'));
            if minute {
                if n == 2 {
                    out.push_str(&format!("{:02}", d.minute));
                } else {
                    out.push_str(&d.minute.to_string());
                }
            } else if n >= 4 {
                out.push_str(MONTHS[d.month - 1]);
            } else if n == 3 {
                out.push_str(&MONTHS[d.month - 1][..3]);
            } else if n == 2 {
                out.push_str(&format!("{:02}", d.month));
            } else {
                out.push_str(&d.month.to_string());
            }
        } else if lt.starts_with('d') {
            if n >= 4 {
                out.push_str(DAYS[d.wday]);
            } else if n == 3 {
                out.push_str(&DAYS[d.wday][..3]);
            } else if n == 2 {
                out.push_str(&format!("{:02}", d.day));
            } else {
                out.push_str(&d.day.to_string());
            }
        } else if lt.starts_with('h') {
            let h = if ampm { let h = d.hour % 12; if h == 0 { 12 } else { h } } else { d.hour };
            if n >= 2 {
                out.push_str(&format!("{:02}", h));
            } else {
                out.push_str(&h.to_string());
            }
        } else if lt.starts_with('s') {
            if n >= 2 {
                out.push_str(&format!("{:02}", d.second));
            } else {
                out.push_str(&d.second.to_string());
            }
        } else if *t == "\x00" {
            out.push_str(if d.hour < 12 { "AM" } else { "PM" });
        } else {
            out.push_str(t);
        }
    }
    strip(&out).to_string()
}

pub fn fmt_sections(f: &str) -> Vec<String> {
    fmt_sections0(f)
}
fn fmt_sections0(f: &str) -> Vec<String> {
    let cs: Vec<char> = f.chars().collect();
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut q = false;
    let mut i = 0;
    while i < cs.len() {
        let ch = cs[i];
        if ch == '"' {
            q = !q;
        } else if ch == '\\' && !q && i + 1 < cs.len() {
            cur.push(ch);
            cur.push(cs[i + 1]);
            i += 2;
            continue;
        }
        if ch == ';' && !q {
            out.push(std::mem::take(&mut cur));
        } else {
            cur.push(ch);
        }
        i += 1;
    }
    out.push(cur);
    out
}

#[derive(Clone, Copy, PartialEq)]
pub enum TK {
    L,
    P,
    D,
    C,
    Pct,
}
pub type Toks = Vec<(TK, String)>;
const TOK_RX: &str = r#"(?s)"([^"]*)"|\\(.)|_(.)|\*(.)|\[(\$[^\]-]*)[^\]]*\]|\[[^\]]*\]|([0#?])|(.)"#;

fn sec_toks(sec: &str) -> Option<Toks> {
    if rx!(r"\[[<>=]").is_match(sec)
        || rx!(r#""[^"]*"|\\."#).replace_all(sec, "").contains('/')
        || rx!(r"[Ee][+-]").is_match(sec)
        || rx!(r"[A-Za-z]").is_match(&rx!(r#""[^"]*"|\\.|\[[^\]]*\]|_."#).replace_all(sec, ""))
    {
        return None;
    }
    let mut toks: Toks = Vec::new();
    for m in rx!(TOK_RX).captures_iter(sec) {
        if let Some(q) = m.get(1) {
            toks.push((TK::L, q.as_str().to_string()));
        } else if let Some(e) = m.get(2) {
            toks.push((TK::L, e.as_str().to_string()));
        } else if m.get(3).is_some() || m.get(4).is_some() {
            continue;
        } else if let Some(cu) = m.get(5) {
            toks.push((TK::L, cu.as_str()[1..].to_string()));
        } else if let Some(ph) = m.get(6) {
            toks.push((TK::P, ph.as_str().to_string()));
        } else if let Some(o) = m.get(7) {
            let o = o.as_str();
            toks.push((if o == "." { TK::D } else if o == "," { TK::C } else if o == "%" { TK::Pct } else { TK::L }, o.to_string()));
        }
    }
    if !toks.iter().any(|t| t.0 == TK::P) {
        return None;
    }
    Some(toks)
}

#[derive(Default)]
pub struct FmtCache {
    sect: HashMap<String, std::rc::Rc<Vec<String>>>,
    toks: HashMap<String, Option<std::rc::Rc<Toks>>>,
    date: HashMap<String, bool>,
}
impl FmtCache {
    pub fn sections(&mut self, f: &str) -> std::rc::Rc<Vec<String>> {
        if let Some(r) = self.sect.get(f) {
            return r.clone();
        }
        let r = std::rc::Rc::new(fmt_sections0(f));
        self.sect.insert(f.to_string(), r.clone());
        r
    }
    pub fn is_date(&mut self, f: &str) -> bool {
        if let Some(r) = self.date.get(f) {
            return *r;
        }
        let r = is_date_fmt(f);
        self.date.insert(f.to_string(), r);
        r
    }
    fn toks(&mut self, sec: &str) -> Option<std::rc::Rc<Toks>> {
        if let Some(r) = self.toks.get(sec) {
            return r.clone();
        }
        let r = sec_toks(sec).map(std::rc::Rc::new);
        self.toks.insert(sec.to_string(), r.clone());
        r
    }
}

pub struct FmtFlags {
    pub fmtsect: bool,
    pub fmtzero: bool,
    pub fmtesc: bool,
}

pub fn quantize_half_up(ax: f64, nd: usize) -> R<String> {
    let e = format!("{:e}", ax);
    let (mant, exp) = e.split_once('e').unwrap();
    let mut exp10: i64 = exp.parse().unwrap();
    let digits: String = mant.chars().filter(|c| *c != '.').collect();
    exp10 -= digits.len() as i64 - 1;
    let mut coef: Vec<u8> = digits.bytes().map(|b| b - b'0').collect();
    let target = -(nd as i64);
    if exp10 >= target {
        for _ in 0..(exp10 - target) {
            coef.push(0);
        }
    } else {
        let drop = (target - exp10) as usize;
        if drop > coef.len() {
            coef = vec![0];
        } else {
            let round_up = coef[coef.len() - drop] >= 5;
            coef.truncate(coef.len() - drop);
            if coef.is_empty() {
                coef.push(0);
            }
            if round_up {
                let mut i = coef.len();
                loop {
                    if i == 0 {
                        coef.insert(0, 1);
                        break;
                    }
                    i -= 1;
                    if coef[i] == 9 {
                        coef[i] = 0;
                    } else {
                        coef[i] += 1;
                        break;
                    }
                }
            }
        }
    }
    while coef.len() > 1 && coef[0] == 0 {
        coef.remove(0);
    }
    if coef.len() > 28 {
        bail!("decimal-prec");
    }
    let s: String = coef.iter().map(|d| (b'0' + d) as char).collect();
    if nd == 0 {
        return Ok(s);
    }
    let s = if s.len() <= nd { format!("{}{}", "0".repeat(nd + 1 - s.len()), s) } else { s };
    let (i, f) = s.split_at(s.len() - nd);
    Ok(format!("{}.{}", i, f))
}

fn int_commas(s: &str) -> String {
    let t = s.trim_start_matches('0');
    group3(if t.is_empty() { "0" } else { t })
}

pub fn fmt_number2(c: &mut FmtCache, fl: &FmtFlags, v: &str, f: &str) -> R<Option<String>> {
    let x = match py_float_fin(v)? {
        Some(x) => x,
        None => return Ok(None),
    };
    let secs = c.sections(if f.is_empty() { "General" } else { f });
    let (sec, neg);
    if secs.len() == 1 || x >= 0.0 {
        sec = secs[0].clone();
        neg = x < 0.0 && secs.len() == 1;
    } else {
        sec = secs[1].clone();
        neg = false;
    }
    let mut sec = sec;
    if x == 0.0 && secs.len() >= 3 && rx!(r"[0#]").is_match(&rx!(r#""[^"]*"|\\.|_.|\*.|\[[^\]]*\]"#).replace_all(&secs[2], "")) {
        sec = secs[2].clone();
    } else if x == 0.0 && secs.len() >= 3 {
        if fl.fmtzero && !rx!(r"[0#?]").is_match(&rx!(r#""[^"]*"|\\.|_.|\*.|\[[^\]]*\]"#).replace_all(&secs[2], "")) {
            let mut lit = String::new();
            for m in rx!(TOK_RX).captures_iter(&secs[2]) {
                if let Some(g) = m.get(1) {
                    lit.push_str(g.as_str());
                } else if let Some(g) = m.get(2) {
                    lit.push_str(g.as_str());
                }
            }
            if !strip(&lit).is_empty() {
                return Ok(Some(strip(&lit).to_string()));
            }
        }
    }
    let toks = match c.toks(&sec) {
        Some(t) => t,
        None => return Ok(None),
    };
    let pct = toks.iter().any(|t| t.0 == TK::Pct);
    let ax = x.abs() * if pct { 100.0 } else { 1.0 };
    let pidx: Vec<usize> = toks.iter().enumerate().filter(|(_, t)| t.0 == TK::P).map(|(i, _)| i).collect();
    let (first, last) = (pidx[0], *pidx.last().unwrap());
    let dot = (first..=last).find(|&i| toks[i].0 == TK::D);
    let ints: Vec<usize> = pidx.iter().copied().filter(|&i| dot.map_or(true, |d| i < d)).collect();
    let decs: Vec<usize> = pidx.iter().copied().filter(|&i| dot.map_or(false, |d| i > d)).collect();
    if last + 1 < toks.len() && toks[last + 1].0 == TK::C {
        return Ok(None);
    }
    let comma = (first..=dot.unwrap_or(last)).any(|i| toks[i].0 == TK::C);
    if decs.len() > 15 {
        bail!("decimal-exact");
    }
    let dd = quantize_half_up(ax, decs.len())?;
    let (istr0, dstr0) = match dd.split_once('.') {
        Some((a, b)) => (a.to_string(), b.to_string()),
        None => (dd.clone(), String::new()),
    };
    let mut istr = istr0;
    let mut dstr = dstr0;
    if !dstr.is_empty() && !decs.is_empty() {
        let mut keep = dstr.len();
        while keep > 0 && (toks[decs[keep - 1]].1 == "#" || toks[decs[keep - 1]].1 == "?") && dstr.as_bytes()[keep - 1] == b'0' {
            keep -= 1;
        }
        dstr.truncate(keep);
    } else {
        dstr.clear();
    }
    let last_int = ints.last().copied().unwrap_or(first);
    let inter = (first..=last_int).any(|i| toks[i].0 == TK::L);
    let negs = if neg { "-" } else { "" };
    if inter && dot.is_none() && !comma {
        let mut digs: Vec<char> = istr.chars().collect();
        let mut out_i: HashMap<usize, String> = HashMap::new();
        for &i in ints.iter().rev() {
            if let Some(d) = digs.pop() {
                out_i.insert(i, d.to_string());
            } else {
                out_i.insert(i, if toks[i].1 == "0" { "0".into() } else if toks[i].1 == "?" { " ".into() } else { String::new() });
            }
        }
        if !digs.is_empty() {
            let s: String = digs.iter().collect();
            let e = out_i.get_mut(&ints[0]).unwrap();
            *e = format!("{}{}", s, e);
        }
        let mut res = String::new();
        for (i, (t, c)) in toks.iter().enumerate() {
            match t {
                TK::P => res.push_str(out_i.get(&i).map(|s| s.as_str()).unwrap_or("")),
                TK::L => res.push_str(c),
                TK::Pct => res.push('%'),
                _ => {}
            }
        }
        return Ok(Some(format!("{}{}", negs, res)));
    }
    let mn = ints.iter().filter(|&&i| toks[i].1 == "0").count();
    let t = istr.trim_start_matches('0').to_string();
    istr = t;
    while istr.chars().count() < mn {
        istr.insert(0, '0');
    }
    if comma && !istr.is_empty() {
        istr = int_commas(&istr);
    } else if istr.is_empty() && dstr.is_empty() {
        istr = "0".to_string();
    }
    let mut res = String::new();
    let mut seen_int = false;
    for (i, (t, c)) in toks.iter().enumerate() {
        match t {
            TK::P => {
                if dot.map_or(false, |d| i > d) {
                    continue;
                }
                if !seen_int {
                    res.push_str(&istr);
                    seen_int = true;
                }
            }
            TK::D => {
                if !dstr.is_empty() {
                    res.push('.');
                    res.push_str(&dstr);
                }
            }
            TK::C => continue,
            TK::L => res.push_str(c),
            TK::Pct => res.push('%'),
        }
    }
    Ok(Some(format!("{}{}", negs, res.replace('\x00', ""))))
}

pub fn fmt_number(c: &mut FmtCache, fl: &FmtFlags, v: &str, f: &str, date1904: bool) -> R<String> {
    let x = match py_float(v)? {
        Some(x) => x,
        None => return Ok(v.to_string()),
    };
    if !x.is_finite() {
        bail!("num-nonfinite");
    }
    if exotic(f) {
        bail!("fmt-exotic");
    }
    if fl.fmtsect && !f.is_empty() && f != "General" && f != "GENERAL" && f != "@" {
        let secs = c.sections(f);
        let s0 = if x >= 0.0 || secs.len() < 2 { secs[0].clone() } else { secs[1].clone() };
        if !c.is_date(&s0) {
            if let Some(r) = fmt_number2(c, fl, v, f)? {
                return Ok(r);
            }
        }
    }
    let f: &str = if f.is_empty() { "General" } else { f };
    let f: String = if x >= 0.0 || !f.contains(';') { f.split(';').next().unwrap().to_string() } else { f.split(';').nth(1).unwrap().to_string() };
    if f == "General" || f == "@" || f.is_empty() {
        if x == x.trunc() && x.abs() < 1e15 {
            return Ok(format!("{}", x as i64));
        }
        return Ok(fmt_g(x, 10));
    }
    if c.is_date(&f) {
        return match add_days(date1904, x)? {
            None => Ok(v.to_string()),
            Some(d) => Ok(excel_date(&d, &f)),
        };
    }
    let pct = f.contains('%');
    let x = if pct { x * 100.0 } else { x };
    let core = rx!(r#""[^"]*"|\[[^\]]*\]|\\.|_.|\*."#).replace_all(&f, "").into_owned();
    let mut dec = 0usize;
    if let Some(m) = rx!(r"\.([0#?]+)").captures(&core) {
        dec = m.get(1).unwrap().as_str().chars().count();
    }
    let s;
    if core.to_uppercase().contains("E+") {
        s = fmt_upper_e(x, dec);
    } else {
        let t = fmt_f(x.abs(), dec, core.contains(','));
        s = if x < 0.0 { format!("-{}", t) } else { t };
    }
    let lit = if fl.fmtesc { rx!(r#""([^"]*)"|\\(.)"#) } else { rx!(r#""([^"]*)""#) };
    let join = |t: &str| -> String {
        let mut o = String::new();
        for m in lit.captures_iter(t) {
            let a = m.get(1).map(|g| g.as_str()).unwrap_or("");
            let b = m.get(2).map(|g| g.as_str()).unwrap_or("");
            o.push_str(if !a.is_empty() { a } else { b });
        }
        o
    };
    let mut pre = join(if f.contains('0') { f.split('0').next().unwrap() } else { "" });
    let cur: Vec<String> = rx!(r"\[\$([^\]-]+)").captures_iter(&f).map(|m| m.get(1).unwrap().as_str().to_string()).collect();
    if !cur.is_empty() {
        pre = format!("{}{}", cur[0], pre);
    } else {
        let ft = strip(&f);
        if let Some(ch) = ft.chars().next() {
            if matches!(ch, '$' | '£' | '€' | '₩' | '¥') {
                pre = format!("{}{}", ch, pre);
            }
        }
    }
    let suf = if f.contains('0') { join(f.split('0').last().unwrap()) } else { String::new() };
    Ok(format!("{}{}{}{}", pre, s, if pct { "%" } else { "" }, suf))
}

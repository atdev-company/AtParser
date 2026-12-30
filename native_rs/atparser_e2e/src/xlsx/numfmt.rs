// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use crate::bail;
use crate::rxe::{Caps, Rx};
use crate::util::*;
use std::cell::{Cell as SCell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Lang {
    Zh, De, En, Es, Fr, It, Ja, Ko, Nl, Pt, Tw,
}
use Lang::*;

thread_local! {
    static LANG: SCell<Option<Lang>> = SCell::new(None);
    static SECS: RefCell<HashMap<String, Rc<Vec<(Option<(u8, f64)>, Rc<Section>)>>>> = RefCell::new(HashMap::new());
}
pub fn set_lang(l: Option<Lang>) {
    LANG.with(|x| x.set(l))
}
pub fn lang() -> Option<Lang> {
    LANG.with(|x| x.get())
}

macro_rules! re {
    ($f:ident, $p:expr, $fl:expr) => {
        fn $f() -> &'static Rx {
            static R: std::sync::OnceLock<Rx> = std::sync::OnceLock::new();
            R.get_or_init(|| Rx::new($p, $fl))
        }
    };
}
re!(tok, r##""([^"]*)"?|\\(.)|_(.)|\*(.)|\[(h+|m+|s+)\]|\[(\$[^\]]*)\]|\[(?:DB|Nat)Num(\d+)[^\]]*\]|\[[^\]]*\]|(General|G/(?:표준|標準|通用格式))|(AM/PM|A/P|上午/下午|午前/午後|오전/오후)|(y+|m+|d+|h+|s+|a{3,4}|g+|e+)|([0#?])|(.)"##, 2 | 16);
re!(code_rx, r"\[(?:h+|m+|s+)\]|AM/PM|A/P|上午/下午|午前/午後|오전/오후|[ymdhsge]|a{3,4}", 2);
re!(bare_rx, r##""[^"]*"?|\\.|_.|\*.|\[(?!(?:h+|m+|s+)\])[^\]]*\]"##, 2 | 16);
re!(general_rx, r"General|G/", 2);
re!(ph_rx, r"[0#?]", 0);
re!(sdot_rx, r"(s\]?)\.0+", 2);
re!(letter_rx, r"[^\W\d_]", 0);
re!(lit_mask, r##""[^"]*"|\\[^ ]|\[[^\]]*\]"##, 0);
re!(frac_rx, r"(?:([#0?][#0?,]*)(\s+|\\ ))?([#0?]+)\s*/\s*([#0?]+|\d+)", 0);
re!(cond_rx, r"\[(<=|>=|<>|<|>|=)\s*(-?[\d.]+)\]", 0);
re!(lcid_rx, r"\[\$[^\]\-]*-([^\]]+)\]", 0);
re!(hex_rx, r"[0-9a-f]+", 0);
re!(lit_tok, r##""([^"]*)"|\\(.)|_.|\*.|\[(\$[^\]-]*)[^\]]*\]|\[[^\]]*\]|(.)"##, 16);
re!(numeral_rx, r"\d[\d,]*", 0);

pub fn finditer(r: &Rx, s: &str) -> Vec<Caps> {
    let mut out = vec![];
    let mut pos = 0;
    while pos <= s.len() {
        match r.search_from(s, pos) {
            None => break,
            Some(c) => {
                let (a, b) = c[0].unwrap();
                out.push(c);
                if b == a {
                    match s[b..].chars().next() {
                        Some(ch) => pos = b + ch.len_utf8(),
                        None => break,
                    }
                } else {
                    pos = b;
                }
            }
        }
    }
    out
}
fn g<'a>(c: &Caps, s: &'a str, i: usize) -> Option<&'a str> {
    c.get(i).copied().flatten().map(|(a, b)| &s[a..b])
}

#[derive(Clone, Debug)]
pub struct Dec {
    d: Vec<u8>,
    exp: i32,
}
impl Dec {
    pub fn exact(x: f64) -> Dec {
        let s = format!("{:.14e}", x.abs());
        Dec::parse_e(&s)
    }
    pub fn repr(x: f64) -> Dec {
        Dec::parse_e(&format!("{:e}", x.abs()))
    }
    fn parse_e(s: &str) -> Dec {
        let (m, e) = s.split_once('e').unwrap();
        let e: i32 = e.parse().unwrap();
        let mut d: Vec<u8> = vec![];
        let mut frac = 0i32;
        let mut after = false;
        for c in m.bytes() {
            if c == b'.' {
                after = true;
                continue;
            }
            if after {
                frac += 1;
            }
            d.push(c - b'0');
        }
        let mut exp = e - frac;
        while d.last() == Some(&0) {
            d.pop();
            exp += 1;
        }
        let z = d.iter().take_while(|&&x| x == 0).count();
        d.drain(..z);
        if d.is_empty() {
            exp = 0;
        }
        Dec { d, exp }
    }
    pub fn scaleb(&self, n: i32) -> Dec {
        Dec { d: self.d.clone(), exp: self.exp + n }
    }
    pub fn is_zero(&self) -> bool {
        self.d.is_empty()
    }
    pub fn adjusted(&self) -> i32 {
        self.exp + self.d.len() as i32 - 1
    }
    pub fn quantize(&self, places: i32) -> Dec {
        let want = -places;
        let mut d = self.d.clone();
        if self.exp >= want {
            if !d.is_empty() {
                d.extend(std::iter::repeat(0).take((self.exp - want) as usize));
            }
            return Dec { d, exp: want };
        }
        let drop = (want - self.exp) as usize;
        if drop > d.len() {
            return Dec { d: vec![], exp: want };
        }
        let keep = d.len() - drop;
        let up = d[keep] >= 5;
        d.truncate(keep);
        if up {
            let mut i = d.len();
            loop {
                if i == 0 {
                    d.insert(0, 1);
                    break;
                }
                i -= 1;
                if d[i] == 9 {
                    d[i] = 0;
                } else {
                    d[i] += 1;
                    break;
                }
            }
        }
        Dec { d, exp: want }
    }
    pub fn parts(&self) -> (String, String) {
        let ds: String = self.d.iter().map(|x| (b'0' + x) as char).collect();
        if self.exp >= 0 {
            let mut w = if ds.is_empty() { "0".to_string() } else { ds };
            if !self.d.is_empty() {
                w.push_str(&"0".repeat(self.exp as usize));
            }
            return (w, String::new());
        }
        let f = (-self.exp) as usize;
        if ds.len() > f {
            (ds[..ds.len() - f].to_string(), ds[ds.len() - f..].to_string())
        } else {
            ("0".to_string(), "0".repeat(f - ds.len()) + &ds)
        }
    }
    pub fn to_f64(&self) -> f64 {
        if self.d.is_empty() {
            return 0.0;
        }
        let ds: String = self.d.iter().map(|x| (b'0' + x) as char).collect();
        format!("{}e{}", ds, self.exp).parse().unwrap()
    }
}

pub fn fmt_g(x: f64, p: usize) -> String {
    if x == 0.0 {
        return if x.is_sign_negative() { "-0".into() } else { "0".into() };
    }
    let s = format!("{:.*e}", p - 1, x);
    let (m, e) = s.split_once('e').unwrap();
    let e: i32 = e.parse().unwrap();
    let strip0 = |t: &str| -> String { if t.contains('.') { t.trim_end_matches('0').trim_end_matches('.').to_string() } else { t.to_string() } };
    if e < -4 || e >= p as i32 {
        format!("{}e{}{:02}", strip0(m), if e < 0 { '-' } else { '+' }, e.abs())
    } else {
        strip0(&format!("{:.*}", (p as i32 - 1 - e).max(0) as usize, x))
    }
}

pub fn general(x: f64) -> String {
    if x.abs() < 1e15 && x == x.trunc() {
        return format!("{}", x as i64);
    }
    let mut t = fmt_g(x, 10);
    if t.contains("e-") {
        let (m, e) = t.split_once('e').unwrap();
        let e: i32 = e.parse().unwrap();
        let neg = m.starts_with('-');
        let digits: String = m.chars().filter(|c| c.is_ascii_digit()).collect();
        let p = format!("{}0.{}{}", if neg { "-" } else { "" }, "0".repeat((-e - 1) as usize), digits);
        t = if p.len() <= 11 + (x < 0.0) as usize { p } else { t };
    }
    t.replace('e', "E")
}

fn cjk_key(l: Option<Lang>, n: i64) -> Option<(&'static str, &'static str, &'static str, bool)> {
    Some(match (l?, n) {
        (Ko, 4) => ("영일이삼사오육칠팔구", "십백천", "만억조", true),
        (Ko, 1) => ("〇一二三四五六七八九", "十百千", "萬億兆", true),
        (Zh, 1) => ("〇一二三四五六七八九", "十百千", "万亿兆", true),
        (Zh, 2) => ("零壹贰叁肆伍陆柒捌玖", "拾佰仟", "万亿兆", true),
        (Tw, 1) => ("〇一二三四五六七八九", "十百千", "萬億兆", true),
        (Tw, 2) => ("零壹貳參肆伍陸柒捌玖", "拾佰仟", "萬億兆", true),
        (Ja, 1) => ("〇一二三四五六七八九", "十百千", "万億兆", false),
        _ => return None,
    })
}
fn numeral(t: &str, l: Option<Lang>, n: i64) -> R<String> {
    let (digit, unit, group, one) = cjk_key(l, n).ok_or_else(|| Bail("numfmt: numeral".into()))?;
    let digit: Vec<char> = digit.chars().collect();
    let unit: Vec<char> = unit.chars().collect();
    let group: Vec<char> = group.chars().collect();
    let zhtw = matches!(l, Some(Zh) | Some(Tw));
    let whole = |m: &str| -> String {
        let s: String = m.chars().filter(|&c| c != ',').collect();
        if s.chars().all(|c| c.to_digit(10) == Some(0)) {
            return digit[0].to_string();
        }
        let s = s.trim_start_matches('0').to_string();
        if s.len() > 16 || !s.is_ascii() {
            return s;
        }
        let mut out = String::new();
        let mut zero = false;
        let cs: Vec<char> = s.chars().collect();
        for (i, &ch) in cs.iter().enumerate() {
            let p = cs.len() - 1 - i;
            if ch == '0' {
                zero = true;
            } else {
                if zero && !out.is_empty() && zhtw {
                    out.push(digit[0]);
                }
                zero = false;
                if !(ch == '1' && (p % 4 == 1 || p % 4 == 2) && !one) {
                    out.push(digit[ch.to_digit(10).unwrap() as usize]);
                }
                if p % 4 != 0 {
                    out.push(unit[p % 4 - 1]);
                }
            }
            if p != 0 && p % 4 == 0 && s[i.saturating_sub(3)..i + 1].parse::<u64>().unwrap() != 0 {
                out.push(group[p / 4 - 1]);
                zero = false;
            }
        }
        out
    };
    let (head, dot, tail) = match t.find('.') {
        Some(i) => (&t[..i], ".", &t[i + 1..]),
        None => (t, "", ""),
    };
    let mut out = String::new();
    let mut last = 0;
    for c in finditer(numeral_rx(), head) {
        let (a, b) = c[0].unwrap();
        out.push_str(&head[last..a]);
        out.push_str(&whole(&head[a..b]));
        last = b;
    }
    out.push_str(&head[last..]);
    out.push_str(dot);
    for c in tail.chars() {
        match c.to_digit(10) {
            Some(d) if c.is_ascii() => out.push(digit[d as usize]),
            _ if c.is_numeric() => bail!("numfmt: digit"),
            _ => out.push(c),
        }
    }
    Ok(out)
}
fn small(v: &str, l: Option<Lang>, n: i64) -> R<String> {
    if !(!v.is_empty() && v.bytes().all(|b| b.is_ascii_digit())) {
        return Ok(v.to_string());
    }
    let x: i64 = v.parse().map_err(|_| Bail("int".into()))?;
    let t = numeral(&x.to_string(), l, n)?;
    let ten = cjk_key(l, n).unwrap().1.chars().next().unwrap();
    Ok(if t.chars().count() > 1 && (10..20).contains(&x) && t.chars().next() == Some(ten) { t.chars().skip(1).collect() } else { t })
}

fn lang_of_id(n: i64) -> Option<Lang> {
    Some(match n {
        0x04 => Zh, 0x07 => De, 0x09 => En, 0x0A => Es, 0x0C => Fr, 0x10 => It, 0x11 => Ja, 0x12 => Ko, 0x13 => Nl, 0x16 => Pt,
        _ => return None,
    })
}
fn lang_code(s: &str) -> Option<Lang> {
    Some(match s {
        "zh" => Zh, "de" => De, "en" => En, "es" => Es, "fr" => Fr, "it" => It, "ja" => Ja, "ko" => Ko, "nl" => Nl, "pt" => Pt,
        _ => return None,
    })
}
#[derive(Clone, Copy, PartialEq)]
enum Sys {
    Date,
    Time,
}
fn language(tag: &str) -> R<(Option<Lang>, Option<Sys>)> {
    let tag = match tag.find('-') {
        Some(i) => &tag[i + 1..],
        None => "",
    };
    let tag = tag.split(',').next().unwrap();
    if !tag.is_ascii() {
        bail!("numfmt: tag");
    }
    let low = tag.to_ascii_lowercase();
    if matches!(low.as_str(), "f800" | "x-sysdate" | "f400" | "x-systime") {
        return Ok((None, Some(if low.contains('8') || low.contains("date") { Sys::Date } else { Sys::Time })));
    }
    if hex_rx().fullmatch(&low).is_some() && low != "de" && low != "da" {
        let t = &low[low.len().saturating_sub(4)..];
        let n = i64::from_str_radix(t, 16).map_err(|_| Bail("hex".into()))?;
        return Ok((if matches!(n, 0x404 | 0xC04 | 0x1404 | 0x7C04) { Some(Tw) } else { lang_of_id(n & 0x3FF) }, None));
    }
    Ok((if matches!(low.as_str(), "zh-tw" | "zh-hk" | "zh-mo") { Some(Tw) } else { low.get(..2).and_then(lang_code) }, None))
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum K {
    L, Pad, T, G, N, C, E, P, Dot, Comma, Pct,
}
#[derive(Clone, Copy, PartialEq)]
enum Kind {
    General, Date, Number, Fraction, Text,
}
pub struct Section {
    code: String,
    toks: Vec<(K, String)>,
    lang: Option<Lang>,
    system: Option<Sys>,
    numerals: i64,
    kind: Kind,
    signed: bool,
    power: Option<(String, usize)>,
    after: Vec<(K, String)>,
    frac: Option<Caps>,
    dot: Option<usize>,
    ints: Vec<usize>,
    decs: Vec<usize>,
    comma: bool,
    shift: i32,
    least: usize,
}
const MINUS: &str = "-\u{2212}(△▲▼";

impl Section {
    fn new(code: &str) -> R<Section> {
        let mut s = Section { code: code.to_string(), toks: vec![], lang: None, system: None, numerals: 0, kind: Kind::Text, signed: false, power: None, after: vec![], frac: None, dot: None, ints: vec![], decs: vec![], comma: false, shift: 0, least: 0 };
        let bare = bare_rx().sub("", code);
        let date = code_rx().is_search(&bare) && !general_rx().is_search(&bare) && !ph_rx().is_search(&{
            let mut out = String::new();
            let mut last = 0;
            for c in finditer(sdot_rx(), &bare) {
                let (a, b) = c[0].unwrap();
                out.push_str(&bare[last..a]);
                out.push_str(g(&c, &bare, 1).unwrap());
                last = b;
            }
            out.push_str(&bare[last..]);
            out
        });
        for m in finditer(tok(), code) {
            let gr = |i: usize| g(&m, code, i);
            let (mstart, mend) = m[0].unwrap();
            let quoted = gr(1);
            let esc = gr(2);
            let pad = gr(3);
            let fill = gr(4);
            let elapsed = gr(5);
            let tag = gr(6);
            let num = gr(7);
            let gen = gr(8);
            let noon = gr(9);
            let letters = gr(10);
            let ph = gr(11);
            let other = gr(12);
            let _ = fill;
            if quoted.is_some() || esc.is_some() {
                s.toks.push((K::L, match quoted { Some(q) => q.to_string(), None => esc.unwrap().to_string() }));
            } else if pad.is_some() {
                s.toks.push((K::Pad, String::new()));
            } else if elapsed.is_some() && date {
                s.toks.push((K::T, elapsed.unwrap().to_ascii_lowercase()));
            } else if let Some(tg) = tag {
                s.toks.push((K::L, tg[1..].split('-').next().unwrap().to_string()));
                if tg.contains('-') {
                    let (l, y) = language(tg)?;
                    s.lang = l;
                    s.system = y;
                }
            } else if let Some(n) = num.filter(|n| !n.is_empty()) {
                let c = code[mstart..].chars().nth(1);
                s.numerals = if matches!(c, Some('d') | Some('D')) {
                    if !n.is_ascii() || n.len() > 6 {
                        bail!("numfmt: dbnum");
                    }
                    n.parse().map_err(|_| Bail("int".into()))?
                } else {
                    0
                };
            } else if gen.is_some() || other == Some("@") {
                s.toks.push((K::G, String::new()));
            } else if noon.is_some() && date {
                s.toks.push((K::N, noon.unwrap().to_string()));
            } else if letters.is_some() && date {
                let l = letters.unwrap();
                if !l.is_ascii() {
                    bail!("numfmt: exotic letter");
                }
                s.toks.push((K::C, l.to_ascii_lowercase()));
            } else if letters.map_or(false, |l| "eE".contains(l)) && matches!(code[mend..].chars().next(), Some('+') | Some('-')) && s.toks.iter().any(|(k, _)| *k == K::P) {
                s.toks.push((K::E, code[mend..].chars().next().unwrap().to_string()));
            } else if letters.is_some() || noon.is_some() {
                s.toks.push((K::L, letters.or(noon).unwrap().to_string()));
            } else if let Some(p) = ph {
                s.toks.push((K::P, p.to_string()));
            } else if let Some(o) = other {
                if !((o == "+" || o == "-") && s.toks.last().map_or(false, |t| t.0 == K::E && t.1 == o)) {
                    let k = match o {
                        "." => K::Dot,
                        "," => K::Comma,
                        "%" => K::Pct,
                        _ => K::L,
                    };
                    s.toks.push((k, o.to_string()));
                }
            }
        }
        let has = |k: K| s.toks.iter().any(|t| t.0 == k);
        s.kind = if date { Kind::Date } else if has(K::G) { Kind::General } else if has(K::P) { Kind::Number } else { Kind::Text };
        if s.kind == Kind::Text && letter_rx().is_search(&bare_rx().sub("", code)) {
            s.kind = Kind::General;
            s.toks = vec![(K::G, String::new())];
        }
        let first = s.toks.iter().position(|t| matches!(t.0, K::P | K::G)).unwrap_or(0);
        s.signed = s.toks[..first].iter().any(|(k, t)| *k == K::L && t.chars().next().map_or(false, |c| MINUS.contains(c)));
        if s.kind == Kind::Number {
            s.figures()?;
        }
        Ok(s)
    }

    fn figures(&mut self) -> R<()> {
        let exp = self.toks.iter().position(|t| t.0 == K::E);
        if let Some(e) = exp {
            let n = (e + 1..self.toks.len()).find(|&i| self.toks[i].0 != K::P).unwrap_or(self.toks.len());
            self.power = Some((self.toks[e].1.clone(), n - e - 1));
            self.after = self.toks[n..].to_vec();
            self.toks.truncate(e);
        } else if self.toks.iter().any(|(k, t)| *k == K::L && t == "/") {
            let mut lit = String::new();
            let mut last = 0;
            for c in finditer(lit_mask(), &self.code) {
                let (a, b) = c[0].unwrap();
                lit.push_str(&self.code[last..a]);
                for _ in self.code[a..b].chars() {
                    lit.push('\0');
                }
                last = b;
            }
            lit.push_str(&self.code[last..]);
            self.frac = frac_rx().search(&lit).map(|c| {
                let conv = |b: usize| -> usize {
                    let n = lit[..b].chars().count();
                    self.code.char_indices().nth(n).map_or(self.code.len(), |x| x.0)
                };
                c.iter().map(|x| x.map(|(a, b)| (conv(a), conv(b)))).collect()
            });
            if self.frac.is_some() {
                self.kind = Kind::Fraction;
                return Ok(());
            }
        }
        let toks = &self.toks;
        let ph: Vec<usize> = (0..toks.len()).filter(|&i| toks[i].0 == K::P).collect();
        if ph.is_empty() {
            bail!("numfmt: no placeholder");
        }
        let dot = (0..toks.len()).find(|&i| toks[i].0 == K::Dot);
        self.dot = dot.filter(|&d| d < *ph.last().unwrap());
        self.ints = ph.iter().copied().filter(|&i| self.dot.map_or(true, |d| i < d)).collect();
        self.decs = ph.iter().copied().filter(|&i| self.dot.map_or(false, |d| i > d)).collect();
        let end: i64 = self.ints.last().map_or(-1, |&x| x as i64);
        self.comma = !self.ints.is_empty() && (self.ints[0]..end as usize).any(|i| toks[i].0 == K::Comma);
        let mut k = 0i32;
        let mut i = ph.last().unwrap() + 1;
        while i < toks.len() && toks[i].0 == K::Comma {
            k += 1;
            i += 1;
        }
        if let Some(d) = self.dot {
            if !self.ints.is_empty() {
                k += ((end + 1) as usize..d).filter(|&i| toks[i].0 == K::Comma).count() as i32;
            }
        }
        let pct = toks.iter().chain(self.after.iter()).any(|(_, t)| t == "%");
        self.shift = (if pct { 2 } else { 0 }) - 3 * k;
        let first0 = (0..self.ints.len()).find(|&n| toks[self.ints[n]].1 == "0").unwrap_or(self.ints.len());
        self.least = self.ints.len() - first0;
        Ok(())
    }

    fn number(&self, a: Dec) -> R<(String, bool)> {
        let a = a.scaleb(self.shift);
        if a.adjusted() > 390 {
            bail!("numfmt: huge");
        }
        let places = self.decs.len() as i32;
        if places > 30 {
            bail!("numfmt: decimals");
        }
        let mut power = String::new();
        let q;
        if let Some((sign, wide)) = &self.power {
            let n = self.ints.len().max(1) as i32;
            let mut e = if !a.is_zero() { a.adjusted().div_euclid(n) * n } else { 0 };
            let mut v = a.scaleb(-e).quantize(places);
            if !v.is_zero() && v.adjusted() >= n {
                e += n;
                v = a.scaleb(-e).quantize(places);
            }
            q = v;
            let es = e.abs().to_string();
            power = format!("E{}{}{}", if e < 0 { "-" } else if sign == "+" { "+" } else { "" }, "0".repeat(wide.saturating_sub(es.len())) + &es, joined(&self.after));
        } else {
            q = a.quantize(places);
        }
        let (whole, part) = q.parts();
        let mut whole = whole.trim_start_matches('0').to_string();
        let w = self.least.max(if self.power.is_some() && q.is_zero() { 1 } else { 0 });
        if whole.len() < w {
            whole = "0".repeat(w - whole.len()) + &whole;
        }
        let part: Vec<char> = part.chars().collect();
        let mut put: HashMap<usize, String> = HashMap::new();
        let mut keep = self.decs.len();
        while keep > 0 && matches!(self.toks[self.decs[keep - 1]].1.as_str(), "#" | "?") && part[keep - 1] == '0' {
            keep -= 1;
        }
        for (n, &i) in self.decs[..keep].iter().enumerate() {
            put.insert(i, part[n].to_string());
        }
        let mut lead = String::new();
        for (p, ch) in whole.chars().rev().enumerate() {
            let mut c = ch.to_string();
            if self.comma && p != 0 && p % 3 == 0 {
                c.push(',');
            }
            if self.ints.is_empty() {
                lead = c + &lead;
            } else {
                let i = self.ints[self.ints.len() - 1 - p.min(self.ints.len() - 1)];
                let e = put.entry(i).or_default();
                *e = c + e;
            }
        }
        let mut out = String::new();
        let mut seen = false;
        for (i, (k, t)) in self.toks.iter().enumerate() {
            match k {
                K::P => {
                    if let Some(x) = put.get(&i) {
                        out.push_str(x);
                    }
                    seen = true;
                }
                K::Dot => {
                    if Some(i) == self.dot {
                        out.push_str(&lead);
                        if keep > 0 {
                            out.push('.');
                        }
                        seen = true;
                    } else if self.dot.map_or(false, |d| i > d) && keep > 0 {
                        out.push('.');
                    }
                }
                K::Pad => {
                    if seen {
                        out.push(' ');
                    }
                }
                K::L | K::Pct => out.push_str(t),
                _ => {}
            }
        }
        Ok((out + &power, !q.is_zero()))
    }

    fn date(&self, x: f64, date1904: bool, lang_: Option<Lang>) -> R<String> {
        let toks = &self.toks;
        let own = self.lang;
        let lang = self.lang.or(lang_);
        let mut digits = 0usize;
        for i in 0..toks.len().saturating_sub(1) {
            let (k, t) = &toks[i];
            if t.starts_with('s') && matches!(k, K::C | K::T) && toks[i + 1].0 == K::Dot {
                let j = (i + 2..toks.len()).find(|&j| toks[j].0 != K::P).unwrap_or(toks.len());
                digits = j - i - 2;
            }
        }
        let elapsed: Option<&String> = toks.iter().find(|t| t.0 == K::T).map(|t| &t.1);
        if x < 0.0 && elapsed.is_none() || !date1904 && x >= 2958466.0 {
            return Ok(general(x));
        }
        if !x.is_finite() || x.abs() > 1e9 {
            bail!("numfmt: date range");
        }
        let unit: i64 = 10i64.pow(digits.min(6) as u32);
        let mut day: i64 = if elapsed.is_none() { x.abs() as i64 } else { 0 };
        let mut sec = (x.abs() - day as f64) * 86400.0;
        if sec > 86399.9995 && elapsed.is_none() {
            day += 1;
            sec = 0.0;
        }
        let mut n: i64 = (sec * unit as f64 + 0.5 + 1e-6) as i64;
        if elapsed.is_none() {
            n = n.min(86400 * unit - 1);
        }
        let (s, frac) = (n / unit, n % unit);
        let (ch, cm, cs) = match elapsed {
            Some(e) => {
                let lead = e.chars().next().unwrap();
                (s / 3600, if lead == 'm' { s / 60 } else { s / 60 % 60 }, if lead == 's' { s } else { s % 60 })
            }
            None => (s / 3600, s / 60 % 60, s % 60),
        };
        let clock = |c: char| -> R<i64> {
            Ok(match c {
                'h' => ch,
                'm' => cm,
                's' => cs,
                _ => bail!("numfmt: clock"),
            })
        };
        let (y, mo, d, wd) = day_of(day, date1904)?;
        let noon = toks.iter().any(|t| t.0 == K::N);
        let mut out = String::new();
        let mut count = 0usize;
        let codes: Vec<(usize, &str)> = toks.iter().enumerate().filter(|(_, t)| matches!(t.0, K::C | K::T)).map(|(i, t)| (i, t.1.as_str())).collect();
        let order: HashMap<usize, usize> = codes.iter().enumerate().map(|(n, (i, _))| (*i, n)).collect();
        let num = if self.numerals != 0 { cjk_key(lang, self.numerals) } else { None };
        let nl = self.numerals;
        let mut i = 0;
        let pad0 = |v: i64, w: usize| -> String {
            format!("{:01$}", v, w)
        };
        while i < toks.len() {
            let (k, t) = &toks[i];
            let w = t.chars().count();
            match k {
                K::T => {
                    let v = clock(t.chars().next().unwrap())?.to_string();
                    if v.len() < w {
                        out.push_str(&"0".repeat(w - v.len()));
                    }
                    out.push_str(&v);
                    count += 1;
                }
                K::C => {
                    let mut c = t.chars().next().unwrap();
                    if c == 'm' && w <= 2 {
                        let j = order[&i];
                        if j > 0 && codes[j - 1].1.starts_with('h') || j + 1 < codes.len() && codes[j + 1].1.starts_with('s') {
                            c = 'M';
                        }
                    }
                    if c == 'y' {
                        let v = if w > 2 { format!("{:0>4}", y) } else { pad0(y % 100, 2) };
                        match num {
                            Some((digit, ..)) => {
                                let dg: Vec<char> = digit.chars().collect();
                                for q in v.chars() {
                                    out.push(dg[q.to_digit(10).ok_or_else(|| Bail("numfmt: year".into()))? as usize]);
                                }
                            }
                            None => out.push_str(&v),
                        }
                    } else if c == 'm' {
                        let v = if w > 2 { month(mo, w, own)? } else { pad0(mo, w) };
                        if num.is_some() {
                            out.push_str(&small(&v, lang, nl)?);
                        } else {
                            out.push_str(&v);
                        }
                    } else if c == 'd' && w < 3 {
                        let v = pad0(d, w);
                        if num.is_some() {
                            out.push_str(&small(&v, lang, nl)?);
                        } else {
                            out.push_str(&v);
                        }
                    } else if c == 'd' || c == 'a' {
                        out.push_str(&weekday(wd, w, if c == 'a' { lang } else { own }));
                    } else if c == 'g' || c == 'e' {
                        out.push_str(&era(c, w, y, mo, d.max(1), lang)?);
                    } else if c == 'h' {
                        let v = clock('h')?;
                        out.push_str(&pad0(if noon { if v % 12 == 0 { 12 } else { v % 12 } } else { v }, w.min(2)));
                    } else {
                        out.push_str(&pad0(clock(c.to_ascii_lowercase())?, w.min(2)));
                    }
                    count += 1;
                }
                K::N => {
                    let tc: Vec<char> = t.chars().collect();
                    let (a, b): (String, String) = if tc.len() == 3 {
                        (tc[0].to_string(), tc[2].to_string())
                    } else {
                        let key = match tc[0] {
                            '上' => Some(Zh),
                            '午' => Some(Ja),
                            '오' => Some(Ko),
                            _ => None,
                        };
                        let key = key.or(if own == Some(Tw) { Some(Zh) } else { own });
                        let (a, b) = match key {
                            Some(Ko) => ("오전", "오후"),
                            Some(Ja) => ("午前", "午後"),
                            Some(Zh) => ("上午", "下午"),
                            _ => ("AM", "PM"),
                        };
                        (a.to_string(), b.to_string())
                    };
                    out.push_str(if ch % 24 >= 12 { &b } else { &a });
                    count += 1;
                }
                K::Dot if digits > 0 && i > 0 && toks[i - 1].1.starts_with('s') && matches!(toks[i - 1].0, K::C | K::T) => {
                    let v = frac.to_string();
                    let width = digits.min(6);
                    out.push('.');
                    if v.len() < width {
                        out.push_str(&"0".repeat(width - v.len()));
                    }
                    out.push_str(&v);
                    count += 1;
                    i += digits;
                }
                K::Pad => {
                    if count > 0 {
                        out.push(' ');
                    }
                    count += 1;
                }
                K::L | K::Dot | K::Comma | K::Pct | K::P => {
                    out.push_str(t);
                    count += 1;
                }
                _ => {}
            }
            i += 1;
        }
        Ok(if x < 0.0 && n != 0 { format!("-{}", out) } else { out })
    }

    fn show(&self, x: f64, date1904: bool, lang_: Option<Lang>, sign: bool) -> R<String> {
        if let Some(sys) = self.system {
            if lang_ != Some(Tw) {
                let l = lang_.unwrap_or(En);
                let code = match (sys, l) {
                    (Sys::Date, Ko) => Some("yyyy\"년\" m\"월\" d\"일\" aaaa"),
                    (Sys::Date, Ja) | (Sys::Date, Zh) => Some("yyyy\"年\"m\"月\"d\"日\""),
                    (Sys::Date, En) => Some("dddd, mmmm d, yyyy"),
                    (Sys::Time, Ko) => Some("[$-412]AM/PM h:mm:ss"),
                    (Sys::Time, Ja) | (Sys::Time, Zh) => Some("h:mm:ss"),
                    (Sys::Time, En) => Some("h:mm:ss AM/PM"),
                    _ => None,
                };
                if let Some(c) = code {
                    return Section::new(c)?.date(x, date1904, lang_);
                }
            }
        }
        if self.kind == Kind::Date {
            return self.date(x, date1904, lang_);
        }
        if self.kind == Kind::Text {
            return Ok(joined(&self.toks));
        }
        let a = x.abs();
        let mut shown = true;
        let mut t: String = match self.kind {
            Kind::General => {
                let pct = self.toks.iter().any(|t| t.0 == K::Pct);
                let v = general(if pct { Dec::exact(a).scaleb(2).to_f64() } else { a });
                let mut o = String::new();
                for (k, t) in &self.toks {
                    match k {
                        K::G => o.push_str(&v),
                        K::L | K::Pct | K::Dot | K::Comma => o.push_str(t),
                        K::Pad => o.push(' '),
                        _ => {}
                    }
                }
                o
            }
            Kind::Fraction => {
                let t = fraction(a, &self.code, self.frac.as_ref().unwrap())?;
                shown = t.chars().any(|c| "123456789".contains(c));
                t
            }
            _ => {
                let (t, s) = self.number(Dec::exact(a))?;
                shown = s;
                t
            }
        };
        if self.numerals != 0 {
            let l = self.lang.or(lang_);
            if cjk_key(l, self.numerals).is_some() {
                t = numeral(&t, l, self.numerals)?;
            }
        }
        Ok(if sign && x < 0.0 && shown { format!("-{}", t) } else { t })
    }
}

fn joined(toks: &[(K, String)]) -> String {
    let mut o = String::new();
    for (k, t) in toks {
        match k {
            K::L | K::G | K::C | K::N | K::T | K::Dot | K::Comma | K::Pct => o.push_str(t),
            K::Pad => o.push(' '),
            _ => {}
        }
    }
    o
}

fn literals(sec: &str) -> String {
    let mut o = String::new();
    for c in finditer(lit_tok(), sec) {
        if let Some(q) = g(&c, sec, 1) {
            o.push_str(q);
        } else if let Some(e) = g(&c, sec, 2) {
            o.push_str(e);
        } else if let Some(cu) = g(&c, sec, 3).filter(|x| !x.is_empty()) {
            o.push_str(&cu[1..]);
        } else if let Some(ch) = g(&c, sec, 4) {
            if !"0#?.,".contains(ch) {
                o.push_str(ch);
            }
        }
    }
    strip(&o).to_string()
}
fn fraction(a: f64, sec: &str, m: &Caps) -> R<String> {
    let whole = g(m, sec, 1).is_some_and(|w| !w.is_empty());
    let den = g(m, sec, 4).ok_or_else(|| Bail("numfmt: den".into()))?;
    let (mut n, d): (i128, i128);
    if a > 1e15 {
        bail!("numfmt: fraction range");
    }
    if !den.is_empty() && den.chars().all(|c| c.is_ascii_digit()) && den.bytes().any(|c| c != b'0') {
        if den.len() > 9 {
            bail!("numfmt: den");
        }
        let dd: i128 = den.parse().unwrap();
        let q = Dec::repr(a * dd as f64).quantize(0);
        let (w, _) = q.parts();
        n = w.parse().map_err(|_| Bail("int".into()))?;
        d = dd;
    } else {
        if !den.is_ascii() && den.chars().all(|c| c.is_numeric()) {
            bail!("numfmt: den");
        }
        let maxd: i128 = 10i128.pow(den.len().min(6) as u32) - 1;
        let r = Dec::repr(a);
        if r.exp < -30 || r.adjusted() > 30 {
            bail!("numfmt: fraction range");
        }
        let mant: i128 = r.d.iter().fold(0i128, |x, &y| x * 10 + y as i128);
        let (num, dn) = if r.exp >= 0 { (mant * 10i128.pow(r.exp as u32), 1) } else { (mant, 10i128.pow((-r.exp) as u32)) };
        let (p, q) = limit_denominator(num, dn, maxd)?;
        n = p;
        d = q;
    }
    let body;
    let mut i = 0;
    if whole {
        i = n / d;
        n %= d;
        let mut parts = vec![];
        if i != 0 || n == 0 {
            parts.push(i.to_string());
        }
        if n != 0 {
            parts.push(format!("{}/{}", n, d));
        }
        body = parts.join(" ");
    } else {
        body = format!("{}/{}", n, d);
    }
    let _ = i;
    let (ms, me) = m[0].unwrap();
    Ok(literals(&sec[..ms]) + &body + &literals(&sec[me..]))
}
fn gcd(a: i128, b: i128) -> i128 {
    if b == 0 {
        a
    } else {
        gcd(b, a % b)
    }
}
fn limit_denominator(n: i128, d: i128, maxd: i128) -> R<(i128, i128)> {
    let g0 = gcd(n, d).max(1);
    let (n, d) = (n / g0, d / g0);
    if d <= maxd {
        return Ok((n, d));
    }
    let (mut p0, mut q0, mut p1, mut q1) = (0i128, 1i128, 1i128, 0i128);
    let (mut nn, mut dd) = (n, d);
    loop {
        let a = nn / dd;
        let q2 = a.checked_mul(q1).and_then(|x| x.checked_add(q0)).ok_or_else(|| Bail("frac".into()))?;
        if q2 > maxd {
            break;
        }
        let p2 = a * p1 + p0;
        p0 = p1;
        q0 = q1;
        p1 = p2;
        q1 = q2;
        let t = nn - a * dd;
        nn = dd;
        dd = t;
        if dd == 0 {
            bail!("frac");
        }
    }
    let k = (maxd - q0) / q1;
    if 2 * dd * (q0 + k * q1) <= d {
        Ok((p1, q1))
    } else {
        let (a, b) = (p0 + k * p1, q0 + k * q1);
        let g1 = gcd(a, b).max(1);
        Ok((a / g1, b / g1))
    }
}

fn civil(z: i64) -> (i64, i64, i64) {
    let z = z + 719468;
    let era = z.div_euclid(146097);
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    (if m <= 2 { y + 1 } else { y }, m, d)
}
fn days_from(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let mp = (m + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146097 + doe - 719468
}
fn day_of(n: i64, date1904: bool) -> R<(i64, i64, i64, i64)> {
    let z = if date1904 {
        days_from(1904, 1, 1) + n
    } else if n == 0 {
        return Ok((1900, 1, 0, 5));
    } else if n == 60 {
        return Ok((1900, 2, 29, 2));
    } else {
        days_from(1899, 12, if n < 60 { 31 } else { 30 }) + n
    };
    let (y, m, d) = civil(z);
    if y > 9999 || y < 1 {
        bail!("numfmt: year range");
    }
    let wd = (z + 3).rem_euclid(7);
    Ok((y, m, d, (wd - if n < 60 && !date1904 { 1 } else { 0 }).rem_euclid(7)))
}
fn month(m: i64, w: usize, l: Option<Lang>) -> R<String> {
    if matches!(l, Some(Ko) | Some(Ja) | Some(Zh) | Some(Tw)) {
        return Ok(if w != 4 || matches!(l, Some(Ko) | Some(Ja)) {
            if l == Some(Ko) { format!("{}월", m) } else { format!("{}月", m) }
        } else {
            small(&m.to_string(), Some(Zh), 1)? + "月"
        });
    }
    let names = match l {
        Some(De) => "Januar Februar März April Mai Juni Juli August September Oktober November Dezember",
        Some(Fr) => "janvier février mars avril mai juin juillet août septembre octobre novembre décembre",
        Some(Es) => "enero febrero marzo abril mayo junio julio agosto septiembre octubre noviembre diciembre",
        Some(It) => "gennaio febbraio marzo aprile maggio giugno luglio agosto settembre ottobre novembre dicembre",
        Some(Nl) => "januari februari maart april mei juni juli augustus september oktober november december",
        Some(Pt) => "janeiro fevereiro março abril maio junho julho agosto setembro outubro novembro dezembro",
        _ => "January February March April May June July August September October November December",
    };
    let name = names.split(' ').nth((m - 1) as usize).ok_or_else(|| Bail("month".into()))?;
    Ok(if w == 5 {
        name.chars().take(1).collect()
    } else if w >= 4 {
        name.to_string()
    } else if l == Some(Fr) {
        "janv. févr. mars avr. mai juin juil. août sept. oct. nov. déc.".split(' ').nth((m - 1) as usize).unwrap().to_string()
    } else if l == Some(Nl) {
        "jan feb mrt apr mei jun jul aug sep okt nov dec".split(' ').nth((m - 1) as usize).unwrap().to_string()
    } else {
        name.chars().take(3).collect()
    })
}
fn weekday(d: i64, w: usize, l: Option<Lang>) -> String {
    let key = if l == Some(Tw) { Some(Zh) } else { l };
    let wdk = match key {
        Some(Ko) => Some(("월화수목금토일", "", "요일")),
        Some(Ja) => Some(("月火水木金土日", "", "曜日")),
        Some(Zh) => Some(("一二三四五六日", "星期", "")),
        _ => None,
    };
    if let Some((s, pre, post)) = wdk {
        let c = s.chars().nth(d as usize).unwrap();
        return if w >= 4 { format!("{}{}{}", pre, c, post) } else if l == Some(Zh) { format!("周{}", c) } else { c.to_string() };
    }
    let names = match l {
        Some(De) => "Montag Dienstag Mittwoch Donnerstag Freitag Samstag Sonntag",
        Some(Fr) => "lundi mardi mercredi jeudi vendredi samedi dimanche",
        Some(Es) => "lunes martes miércoles jueves viernes sábado domingo",
        Some(It) => "lunedì martedì mercoledì giovedì venerdì sabato domenica",
        Some(Nl) => "maandag dinsdag woensdag donderdag vrijdag zaterdag zondag",
        Some(Pt) => "segunda-feira terça-feira quarta-feira quinta-feira sexta-feira sábado domingo",
        _ => "Monday Tuesday Wednesday Thursday Friday Saturday Sunday",
    };
    let name = names.split(' ').nth(d as usize).unwrap();
    if w >= 4 {
        return name.to_string();
    }
    let n = if matches!(l, Some(De) | Some(Nl)) { 2 } else { 3 };
    let mut o: String = name.chars().take(n).collect();
    if l == Some(Fr) {
        o.push('.');
    }
    o
}
fn era(c: char, w: usize, y: i64, m: i64, d: i64, l: Option<Lang>) -> R<String> {
    if l == Some(Ja) {
        const ERAS: [((i64, i64, i64), &str, &str); 5] = [((2019, 5, 1), "R", "令和"), ((1989, 1, 8), "H", "平成"), ((1926, 12, 25), "S", "昭和"), ((1912, 7, 30), "T", "大正"), ((1868, 1, 25), "M", "明治")];
        if m == 2 && d == 29 && y == 1900 {
            bail!("numfmt: era of 1900-02-29");
        }
        if let Some(e) = ERAS.iter().find(|e| (y, m, d) >= e.0) {
            return Ok(if c == 'e' {
                format!("{:01$}", y - (e.0).0 + 1, w.min(2))
            } else if w == 1 {
                e.1.to_string()
            } else if w == 2 {
                e.2.chars().take(1).collect()
            } else {
                e.2.to_string()
            });
        }
    }
    if l == Some(Tw) && y > 1911 {
        return Ok(if c == 'e' { (y - 1911).to_string() } else if w == 1 { String::new() } else if w == 2 { "民國".into() } else { "中華民國".into() });
    }
    Ok(if c == 'e' { y.to_string() } else { String::new() })
}

fn sections(f: &str) -> R<Rc<Vec<(Option<(u8, f64)>, Rc<Section>)>>> {
    if let Some(x) = SECS.with(|s| s.borrow().get(f).cloned()) {
        return Ok(x);
    }
    let parts = super::fmt::fmt_sections(f);
    let mut out: Vec<(Option<(u8, f64)>, Rc<Section>)> = vec![];
    for s in parts.iter().take(4) {
        let c = match cond_rx().search(s) {
            Some(c) => {
                let op = match g(&c, s, 1).unwrap() {
                    "<" => 0,
                    ">" => 1,
                    "<=" => 2,
                    ">=" => 3,
                    "=" => 4,
                    _ => 5,
                };
                let v = g(&c, s, 2).unwrap();
                if !v.is_ascii() {
                    bail!("numfmt: cond");
                }
                Some((op, v.parse::<f64>().map_err(|_| Bail("numfmt: cond".into()))?))
            }
            None => None,
        };
        out.push((c, Rc::new(Section::new(&cond_rx().sub("", s))?)));
    }
    let has_at = |c: &str| bare_rx().sub("", c).contains('@');
    if out.len() == 4 || out.len() > 1 && has_at(&out.last().unwrap().1.code) {
        out.pop();
    } else if out.len() == 1 && has_at(&out[0].1.code) {
        out = vec![(None, Rc::new(Section::new("General")?))];
    }
    if out.is_empty() {
        bail!("numfmt: no section");
    }
    let r = Rc::new(out);
    SECS.with(|s| {
        let mut s = s.borrow_mut();
        if s.len() >= 4096 {
            s.clear();
        }
        s.insert(f.to_string(), r.clone())
    });
    Ok(r)
}

pub fn around(f: &str) -> R<Option<(String, String)>> {
    if f.is_empty() || f == "@" || !f.contains('@') {
        return Ok(None);
    }
    let parts = super::fmt::fmt_sections(f);
    let last = parts.iter().take(4).last().ok_or_else(|| Bail("numfmt: no section".into()))?;
    let t = Section::new(last)?.toks;
    if t.iter().filter(|t| t.0 == K::G).count() != 1 {
        return Ok(None);
    }
    let i = t.iter().position(|t| t.0 == K::G).unwrap();
    let lit = |p: &[(K, String)]| -> String { p.iter().filter(|t| t.0 == K::L).map(|t| t.1.as_str()).collect() };
    let (a, b) = (lit(&t[..i]), lit(&t[i + 1..]));
    Ok(if !strip(&a).is_empty() || !strip(&b).is_empty() { Some((a, b)) } else { None })
}

pub fn show(x: f64, f: &str, date1904: bool) -> R<String> {
    if x != x || x.is_infinite() {
        return Ok("#NUM!".into());
    }
    if f.is_empty() || f == "General" || f == "GENERAL" || f == "@" {
        return Ok(general(x));
    }
    let secs = sections(f)?;
    let lang_ = lang();
    if secs.iter().any(|s| s.0.is_some()) {
        for (i, (c, s)) in secs.iter().enumerate() {
            let hit = match c {
                Some((op, v)) => match op {
                    0 => x < *v,
                    1 => x > *v,
                    2 => x <= *v,
                    3 => x >= *v,
                    4 => x == *v,
                    _ => x != *v,
                },
                None => i == 2 || i == secs.len() - 1 || i == 0 && x > 0.0 || i == 1 && x < 0.0,
            };
            if hit {
                return Ok(strip(&s.show(x, date1904, lang_, !s.signed)?).to_string());
            }
        }
        return Ok(general(x));
    }
    let i = if x == 0.0 && secs.len() > 2 { 2 } else if x < 0.0 && secs.len() > 1 { 1 } else { 0 };
    Ok(strip(&secs[i].1.show(x, date1904, lang_, i == 0)?).to_string())
}

pub fn is_date(f: &str) -> R<bool> {
    Ok(!f.is_empty() && f != "General" && sections(f)?[0].1.kind == Kind::Date)
}

pub fn is_ids(n: i64) -> bool {
    matches!(n, 5..=8 | 41..=44)
}
const YMD: &str = "yyyy\"年\"m\"月\"d\"日\"";
const YM: &str = "yyyy\"年\"m\"月\"";
const MD: &str = "m\"月\"d\"日\"";
const HM: &str = "h\"时\"mm\"分\"";
const HMS: &str = "h\"时\"mm\"分\"ss\"秒\"";
const JHM: &str = "h\"時\"mm\"分\"";
const JHMS: &str = "h\"時\"mm\"分\"ss\"秒\"";
const ERA_: &str = "[$-411]ge.m.d";
const ERAL: &str = "[$-411]ggge\"年\"m\"月\"d\"日\"";
const TWD: &str = "[$-404]e/m/d";
const TWL: &str = "[$-404]e\"年\"m\"月\"d\"日\"";
const THM: &str = "上午/下午hh\"時\"mm\"分\"";
const THMS: &str = "上午/下午hh\"時\"mm\"分\"ss\"秒\"";
const HANJA: &str = "yyyy\"年\" mm\"月\" dd\"日\"";

pub fn of_id(n: i64, l: Option<Lang>) -> Option<&'static str> {
    match n {
        5 => return Some("\"$\"#,##0_);\\(\"$\"#,##0\\)"),
        6 => return Some("\"$\"#,##0_);[Red]\\(\"$\"#,##0\\)"),
        7 => return Some("\"$\"#,##0.00_);\\(\"$\"#,##0.00\\)"),
        8 => return Some("\"$\"#,##0.00_);[Red]\\(\"$\"#,##0.00\\)"),
        41 => return Some("_(* #,##0_);_(* \\(#,##0\\);_(* \"-\"_);_(@_)"),
        42 => return Some("_(\"$\"* #,##0_);_(\"$\"* \\(#,##0\\);_(\"$\"* \"-\"_);_(@_)"),
        43 => return Some("_(* #,##0.00_);_(* \\(#,##0.00\\);_(* \"-\"??_);_(@_)"),
        44 => return Some("_(\"$\"* #,##0.00_);_(\"$\"* \\(#,##0.00\\);_(\"$\"* \"-\"??_);_(@_)"),
        _ => {}
    }
    let k = if (27..=36).contains(&n) {
        (n - 27) as usize
    } else if (50..=58).contains(&n) {
        (n - 40) as usize
    } else {
        return None;
    };
    Some(match l {
        Some(Ko) => [HANJA, "mm-dd", "mm-dd", "mm-dd-yy", "yyyy\"년\" mm\"월\" dd\"일\"", "h\"시\" mm\"분\"", "h\"시\" mm\"분\" ss\"초\"", "yyyy/mm/dd", "yyyy-mm-dd", HANJA, HANJA, "mm-dd", "yyyy-mm-dd", "yyyy-mm-dd", "mm-dd", "yyyy-mm-dd", "yyyy-mm-dd", HANJA, "mm-dd"][k],
        Some(Ja) => [ERA_, ERAL, ERAL, "m/d/yy", YMD, JHM, JHMS, YM, MD, ERA_, ERA_, ERAL, YM, MD, ERAL, YM, MD, ERA_, ERAL][k],
        Some(Zh) => [YM, MD, MD, "m-d-yy", YMD, HM, HMS, "上午/下午h\"时\"mm\"分\"", "上午/下午h\"时\"mm\"分\"ss\"秒\"", YM, YM, MD, YM, MD, MD, "上午/下午h\"时\"mm\"分\"", "上午/下午h\"时\"mm\"分\"ss\"秒\"", YM, MD][k],
        Some(Tw) => [TWD, TWL, TWL, "m/d/yy", YMD, "hh\"時\"mm\"分\"", "hh\"時\"mm\"分\"ss\"秒\"", THM, THMS, TWD, TWD, TWL, THM, THMS, TWL, THM, THMS, TWD, TWL][k],
        _ => {
            if (5..9).contains(&k) {
                "h:mm:ss"
            } else {
                "yyyy-mm-dd"
            }
        }
    })
}
fn charset_lang(c: i64) -> Option<Lang> {
    Some(match c {
        128 => Ja,
        129 => Ko,
        134 => Zh,
        136 => Tw,
        _ => return None,
    })
}
pub fn edition(codes: &[&str], charsets: &[i64], script: Option<Lang>) -> R<Option<Lang>> {
    for c in codes {
        for m in finditer(lcid_rx(), c) {
            let tag = format!("$-{}", g(&m, c, 1).unwrap());
            let l = language(&tag)?.0;
            if matches!(l, Some(Ko) | Some(Ja) | Some(Zh) | Some(Tw)) {
                return Ok(l);
            }
        }
    }
    Ok(charsets.first().and_then(|&c| charset_lang(c)).or(script))
}

pub fn script_of<'a>(texts: impl Iterator<Item = &'a str>) -> Option<Lang> {
    let ts: Vec<&str> = texts.take(401).collect();
    let chars = || ts.iter().flat_map(|x| x.chars().take(80));
    if chars().all(|c| c.is_ascii()) {
        return None;
    }
    if chars().any(|c| ('\u{ac00}'..='\u{d7a3}').contains(&c)) {
        return Some(Ko);
    }
    if chars().any(|c| ('\u{3040}'..='\u{30ff}').contains(&c)) {
        return Some(Ja);
    }
    if chars().any(|c| ('\u{4e00}'..='\u{9fff}').contains(&c)) {
        return Some(Zh);
    }
    None
}

pub fn raised(t: &str) -> String {
    static R: std::sync::OnceLock<Rx> = std::sync::OnceLock::new();
    let r = R.get_or_init(|| Rx::new("\\s*[+\\-\u{2212}]?\\d+(?:\\s*[,;]\\s*\\d+)*[\\s,;]*", 0));
    if r.fullmatch(t).is_none() {
        return t.to_string();
    }
    t.chars()
        .map(|c| match c {
            '0' => '\u{2070}',
            '1' => '\u{b9}',
            '2' => '\u{b2}',
            '3' => '\u{b3}',
            '4' => '\u{2074}',
            '5' => '\u{2075}',
            '6' => '\u{2076}',
            '7' => '\u{2077}',
            '8' => '\u{2078}',
            '9' => '\u{2079}',
            '+' => '\u{207a}',
            '-' | '\u{2212}' => '\u{207b}',
            c => c,
        })
        .collect()
}

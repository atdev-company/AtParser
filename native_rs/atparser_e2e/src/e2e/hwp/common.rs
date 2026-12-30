// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
// “본 제품은 한글과컴퓨터의 ᄒᆞᆫ글 문서 파일(.hwp) 공개 문서를 참고하여 개발하였습니다.”
use crate::bail;
use crate::structure::re::{Mode, Regex};
use crate::tir::ir::*;
use crate::tir::sym::*;
use crate::util::{is_space, R};
use std::cell::RefCell;
use std::rc::Rc;

macro_rules! ks {
    ($($f:ident = $s:expr),* $(,)?) => {
        pub struct Ks { $(pub $f: Sym),* }
        impl Ks { fn new() -> Ks { Ks { $($f: sym($s)),* } } }
    };
}
ks! {
    t = "t", text = "text", style = "style", role = "role", links = "links", pinfo = "pinfo", left = "left", indent = "indent", align = "align",
    style_name = "style_name", outline_style = "outline_style", nchars = "nchars", rsegs = "rsegs", outline = "outline", list = "list", level = "level",
    ordered = "ordered", marker = "marker", explicit = "explicit", in_cell = "in_cell", page = "page", size = "size", bold = "bold", italic = "italic",
    font = "font", color = "color", underline = "underline", rows = "rows", ncols = "ncols", kind = "kind", caption = "caption", side = "side",
    r = "r", c = "c", rs = "rs", cs = "cs", header = "header", kids = "kids", w = "w", bv = "bv", filled = "_filled", slv = "_slv", alt = "alt", src = "src",
    geom = "geom", data = "data", shape = "shape", latex = "latex", script = "script", display = "display", note_no = "note_no", continued = "continued",
    cover = "_cover", grp = "_grp", author = "author", hidden = "hidden", comment_page = "page", blocks = "blocks", _flow = "_flow",
    w_pt = "w_pt", h_pt = "h_pt", inline = "inline", vrel = "vrel", hrel = "hrel", voff = "voff", hoff = "hoff",
    slides = "slides", semantic_outline = "semantic_outline", _fmt = "_fmt", no_heading_cleanup = "no_heading_cleanup",
    p = "p", box_ = "box", table = "table", figure = "figure", eq = "eq",
}
thread_local! {
    static KS: &'static Ks = Box::leak(Box::new(Ks::new()));
    static RXC: RefCell<Vec<(usize, u32, Rc<Regex>)>> = RefCell::new(Vec::new());
}
pub fn k() -> &'static Ks {
    KS.with(|x| *x)
}

pub fn s(x: &str) -> Val {
    vstr(x)
}

pub fn rx(pat: &'static str, fl: u32) -> Rc<Regex> {
    let key = pat.as_ptr() as usize;
    RXC.with(|c| {
        if let Some(e) = c.borrow().iter().find(|e| e.0 == key && e.1 == fl) {
            return e.2.clone();
        }
        let re = Rc::new(Regex::compile(pat, fl & !32).expect("regex"));
        c.borrow_mut().push((key, fl, re.clone()));
        re
    })
}
pub struct Mt {
    pub chars: Vec<char>,
    pub caps: Vec<i64>,
}
impl Mt {
    pub fn group(&self, g: usize) -> Option<String> {
        let (a, b) = (self.caps[2 * g], self.caps[2 * g + 1]);
        if a < 0 {
            None
        } else {
            Some(self.chars[a as usize..b as usize].iter().collect())
        }
    }
}
pub fn rmatch(re: &Regex, text: &str, mode: Mode) -> R<Option<Mt>> {
    let chars: Vec<char> = text.chars().collect();
    match re.exec(&chars, 0, mode, false) {
        Ok(Some(caps)) => Ok(Some(Mt { chars, caps })),
        Ok(None) => Ok(None),
        Err(_) => bail!("regex step limit"),
    }
}
pub fn risch(re: &Regex, text: &str, mode: Mode) -> R<bool> {
    Ok(rmatch(re, text, mode)?.is_some())
}

pub fn pystrip(x: &str) -> &str {
    crate::util::strip(x)
}
pub fn strip_crlf(x: &str) -> &str {
    x.trim_matches(|c| c == '\r' || c == '\n')
}
pub fn nchars(x: &str) -> usize {
    if x.is_ascii() {
        x.len()
    } else {
        x.chars().count()
    }
}
pub fn splitlines(x: &str) -> Vec<&str> {
    let mut out = vec![];
    let b = x.as_bytes();
    let mut start = 0;
    let mut it = x.char_indices().peekable();
    while let Some((i, c)) = it.next() {
        let brk = matches!(c, '\n' | '\r' | '\x0b' | '\x0c' | '\x1c' | '\x1d' | '\x1e' | '\u{85}' | '\u{2028}' | '\u{2029}');
        if brk {
            out.push(&x[start..i]);
            let mut end = i + c.len_utf8();
            if c == '\r' && b.get(end) == Some(&b'\n') {
                end += 1;
                it.next();
            }
            start = end;
        }
    }
    if start < x.len() {
        out.push(&x[start..]);
    }
    out
}
pub fn pyround(x: f64) -> i64 {
    x.round_ties_even() as i64
}
pub fn dec16(b: &[u8]) -> String {
    let n = b.len() / 2;
    let units: Vec<u16> = (0..n).map(|i| u16::from_le_bytes([b[2 * i], b[2 * i + 1]])).collect();
    let mut s = String::from_utf16_lossy(&units);
    if b.len() % 2 == 1 {
        s.push('\u{fffd}');
    }
    s
}
pub fn hwpstr(b: &[u8], off: usize) -> (String, usize) {
    if off + 2 > b.len() {
        return (String::new(), off);
    }
    let n = u16::from_le_bytes([b[off], b[off + 1]]) as usize;
    let a = (off + 2).min(b.len());
    let e = (off + 2 + 2 * n).min(b.len());
    (dec16(&b[a..e]), off + 2 + 2 * n)
}
pub fn u16at(b: &[u8], o: usize) -> R<u16> {
    match b.get(o..o + 2) {
        Some(x) => Ok(u16::from_le_bytes([x[0], x[1]])),
        None => bail!("struct.error"),
    }
}
pub fn u32at(b: &[u8], o: usize) -> R<u32> {
    match b.get(o..o + 4) {
        Some(x) => Ok(u32::from_le_bytes([x[0], x[1], x[2], x[3]])),
        None => bail!("struct.error"),
    }
}
pub fn i32at(b: &[u8], o: usize) -> R<i32> {
    Ok(u32at(b, o)? as i32)
}

const HANGUL: &str = "가나다라마바사아자차카타파하";
const JAMO: &str = "ㄱㄴㄷㄹㅁㅂㅅㅇㅈㅊㅋㅌㅍㅎ";
const IDEO: &str = "一二三四五六七八九十";
const CIRCLED: &str = "①②③④⑤⑥⑦⑧⑨⑩⑪⑫⑬⑭⑮⑯⑰⑱⑲⑳";
const CIRCLED_HANGUL: &str = "㉮㉯㉰㉱㉲㉳㉴㉵㉶㉷㉸㉹㉺㉻";
const CIRCLED_JAMO: &str = "㉠㉡㉢㉣㉤㉥㉦㉧㉨㉩㉪㉫㉬㉭";
const CIRCLED_LATIN_SMALL: &str = "ⓐⓑⓒⓓⓔⓕⓖⓗⓘⓙⓚⓛⓜⓝⓞⓟⓠⓡⓢⓣⓤⓥⓦⓧⓨⓩ";
const CIRCLED_LATIN_CAP: &str = "ⒶⒷⒸⒹⒺⒻⒼⒽⒾⒿⓀⓁⓂⓃⓄⓅⓆⓇⓈⓉⓊⓋⓌⓍⓎⓏ";
fn roman(mut n: i64) -> R<String> {
    if n > 20000 {
        bail!("roman-large");
    }
    let vals = [(1000, "M"), (900, "CM"), (500, "D"), (400, "CD"), (100, "C"), (90, "XC"), (50, "L"), (40, "XL"), (10, "X"), (9, "IX"), (5, "V"), (4, "IV"), (1, "I")];
    let mut out = String::new();
    for (v, t) in vals {
        while n >= v {
            out.push_str(t);
            n -= v;
        }
    }
    Ok(out)
}
fn cyc(n: i64, alpha: &str) -> String {
    if n <= 0 {
        return n.to_string();
    }
    let cs: Vec<char> = alpha.chars().collect();
    cs[((n - 1) as usize) % cs.len()].to_string()
}
fn latin(mut n: i64, upper: bool) -> String {
    let mut st = String::new();
    while n > 0 {
        n -= 1;
        st.insert(0, (b'A' + (n % 26) as u8) as char);
        n /= 26;
    }
    if upper {
        st
    } else {
        st.to_ascii_lowercase()
    }
}
fn ideo(n: i64) -> String {
    let id: Vec<char> = IDEO.chars().collect();
    if (1..=10).contains(&n) {
        return id[(n - 1) as usize].to_string();
    }
    if n < 100 {
        let (t, o) = (n.div_euclid(10), n.rem_euclid(10));
        let mut r = String::new();
        if t > 1 {
            r.push(id[(t - 1) as usize]);
        }
        r.push('十');
        if o != 0 {
            r.push(id[(o - 1) as usize]);
        }
        return r;
    }
    n.to_string()
}
pub fn numfmt(n: i64, f: &str) -> R<String> {
    if !f.is_ascii() {
        bail!("numfmt non-ascii");
    }
    let f = if f.is_empty() { "DIGIT".to_string() } else { f.to_ascii_uppercase() };
    let nth = |a: &str, i: i64| -> String { a.chars().nth((i - 1) as usize).unwrap().to_string() };
    Ok(match f.as_str() {
        "DIGIT" | "DECIMAL" => n.to_string(),
        "CIRCLED_DIGIT" | "DECIMAL_ENCLOSED_CIRCLE" => {
            if (1..=20).contains(&n) {
                nth(CIRCLED, n)
            } else {
                n.to_string()
            }
        }
        "ROMAN_CAPITAL" | "UPPER_ROMAN" | "UPPERROMAN" => roman(n)?,
        "ROMAN_SMALL" | "LOWER_ROMAN" | "LOWERROMAN" => roman(n)?.to_ascii_lowercase(),
        "LATIN_CAPITAL" | "UPPER_LETTER" | "UPPERLETTER" => latin(n, true),
        "LATIN_SMALL" | "LOWER_LETTER" | "LOWERLETTER" => latin(n, false),
        "CIRCLED_LATIN_CAPITAL" => cyc(n, CIRCLED_LATIN_CAP),
        "CIRCLED_LATIN_SMALL" => cyc(n, CIRCLED_LATIN_SMALL),
        "HANGUL_SYLLABLE" | "GANADA" => cyc(n, HANGUL),
        "CIRCLED_HANGUL_SYLLABLE" => cyc(n, CIRCLED_HANGUL),
        "HANGUL_JAMO" | "CHOSUNG" => cyc(n, JAMO),
        "CIRCLED_HANGUL_JAMO" => cyc(n, CIRCLED_JAMO),
        "KOREAN_DIGITAL" | "HANGUL_PHONETIC" => {
            if n < 10 {
                if n < 0 {
                    bail!("numfmt int('-')");
                }
                nth("영일이삼사오육칠팔구", n + 1)
            } else {
                n.to_string()
            }
        }
        "KOREAN_COUNTING" => {
            let v = ["하나", "둘", "셋", "넷", "다섯", "여섯", "일곱", "여덟", "아홉", "열"];
            if (1..=10).contains(&n) {
                v[(n - 1) as usize].to_string()
            } else {
                n.to_string()
            }
        }
        "IDEOGRAPH" | "IDEOGRAPH_TRADITIONAL" | "CHINESE_COUNTING" | "IDEOGRAPH_DIGITAL" | "CIRCLED_IDEOGRAPH" => ideo(n),
        "NONE" => String::new(),
        _ => n.to_string(),
    })
}

pub fn clean(x: &str) -> String {
    let mut out = String::with_capacity(x.len());
    let mut run = 0usize;
    let mut run_first = ' ';
    let flush = |out: &mut String, run: &mut usize, first: char| {
        if *run == 1 {
            out.push(first);
        } else if *run >= 2 {
            out.push(' ');
        }
        *run = 0;
    };
    for c in x.chars() {
        let bad = matches!(c, '\x00'..='\x08' | '\x0b' | '\x0c' | '\x0e'..='\x1f' | '\u{fffe}' | '\u{ffff}');
        if bad {
            continue;
        }
        let c = if c == '\t' { ' ' } else { c };
        if c == ' ' || c == '\u{a0}' {
            if run == 0 {
                run_first = c;
            }
            run += 1;
        } else {
            flush(&mut out, &mut run, run_first);
            out.push(c);
        }
    }
    flush(&mut out, &mut run, run_first);
    out.trim_matches(' ').to_string()
}

pub fn boilerplate_alt(x: &str) -> R<bool> {
    let lines: Vec<&str> = splitlines(x).into_iter().map(pystrip).filter(|l| !l.is_empty()).collect();
    if lines.is_empty() {
        return Ok(true);
    }
    let boiler = rx("^(그림입니다\\.?|사각형입니다\\.?|수식입니다\\.?|표입니다\\.?|타원입니다\\.?|선입니다\\.?|원본 그림의 (이름|크기).*|묶음 개체입니다\\.?|글상자입니다\\.?|OLE 개체입니다\\.?|차트입니다\\.?)$", 0);
    let prop = rx("^[^:]{1,20}\\s?:\\s?.*$", 0);
    if !risch(&boiler, lines[0], Mode::Match)? {
        return Ok(false);
    }
    for l in lines {
        if !(risch(&boiler, l, Mode::Match)? || risch(&prop, l, Mode::Match)?) {
            return Ok(false);
        }
    }
    Ok(true)
}

pub fn int_ascii(x: &str) -> R<i64> {
    let t = pystrip(x);
    let (neg, d) = match t.strip_prefix('-') {
        Some(r) => (true, r),
        None => (false, t.strip_prefix('+').unwrap_or(t)),
    };
    if d.is_empty() || !d.bytes().all(|c| c.is_ascii_digit()) || d.len() > 17 {
        bail!("int()");
    }
    let v: i64 = d.parse().map_err(|_| crate::util::Bail("int".into()))?;
    Ok(if neg { -v } else { v })
}
pub fn _unused() {
    let _ = is_space(' ');
}

pub fn py_float(x: &str) -> R<Option<f64>> {
    let t = pystrip(x);
    if t.is_empty() {
        return Ok(None);
    }
    if !t.is_ascii() {
        if crate::util::has_exotic_digit(t) {
            bail!("float-unicode");
        }
        return Ok(None);
    }
    if t.contains('_') {
        bail!("float-underscore");
    }
    let low = t.to_ascii_lowercase();
    let body = low.trim_start_matches(['+', '-']);
    if body == "inf" || body == "infinity" || body == "nan" {
        bail!("float-inf-nan");
    }
    let b = low.as_bytes();
    let mut i = 0;
    if b[i] == b'+' || b[i] == b'-' {
        i += 1;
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
        Ok(f) => {
            if !f.is_finite() {
                bail!("float-overflow");
            }
            Ok(Some(f))
        }
        Err(_) => bail!("float-parse"),
    }
}
pub fn req_int(x: &str) -> R<i64> {
    match crate::util::py_int(x)? {
        Some(v) => Ok(v),
        None => bail!("int() ValueError"),
    }
}
pub fn int_attr_or0(v: Option<&str>, dflt: &str) -> R<i64> {
    let t = v.unwrap_or(dflt);
    if t.is_empty() {
        return Ok(0);
    }
    req_int(t)
}
pub fn int_float_attr(v: Option<&str>, dflt: &str) -> R<i64> {
    let t = v.unwrap_or(dflt);
    if t.is_empty() {
        return Ok(0);
    }
    match py_float(t)? {
        Some(f) => {
            if f.abs() >= 9.0e15 {
                bail!("int(float) big");
            }
            Ok(f.trunc() as i64)
        }
        None => bail!("float() ValueError"),
    }
}

thread_local! {
    pub static PROF: RefCell<Vec<(&'static str, f64)>> = RefCell::new(Vec::new());
}
#[repr(C)]
struct Timespec {
    sec: i64,
    nsec: i64,
}
extern "C" {
    fn clock_gettime(clk: i32, ts: *mut Timespec) -> i32;
}
pub fn cpu_now() -> f64 {
    let mut t = Timespec { sec: 0, nsec: 0 };
    unsafe {
        clock_gettime(3, &mut t);
    }
    t.sec as f64 + t.nsec as f64 * 1e-9
}
pub fn prof_add(name: &'static str, t0: f64) {
    let dt = cpu_now() - t0;
    PROF.with(|p| {
        let mut p = p.borrow_mut();
        match p.iter_mut().find(|e| e.0 == name) {
            Some(e) => e.1 += dt,
            None => p.push((name, dt)),
        }
    });
}

pub fn prewarm() {
    let _ = rx("^(?:heading|제목)\\s*(\\d+)$", 2);
    let _ = rx("\\s*\\d{1,3}\\)?\\s*", 0);
    let _ = rx("^(그림입니다\\.?|사각형입니다\\.?|수식입니다\\.?|표입니다\\.?|타원입니다\\.?|선입니다\\.?|원본 그림의 (이름|크기).*|묶음 개체입니다\\.?|글상자입니다\\.?|OLE 개체입니다\\.?|차트입니다\\.?)$", 0);
    let _ = rx("^[^:]{1,20}\\s?:\\s?.*$", 0);
    let _ = rx("^[\\s<〈\\[(]*(그림|사진|도표|차트|표|Figure|Fig\\.?|Image|Photo|Picture|Chart|Table)[\\s\\d.\\-:)>〉\\]]*$", 2);
    let _ = rx("section\\d+\\.xml$", 0);
    let _ = rx("Contents/section\\d+\\.xml$", 0);
    let _ = k();
}

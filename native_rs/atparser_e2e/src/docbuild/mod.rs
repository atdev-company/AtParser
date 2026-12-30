// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
pub mod build;
pub mod cptab;
pub mod cfb;
pub mod escher;
pub mod mtef;
pub mod ms;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Er {
    U,
    F,
    B,
}
pub type R<T> = Result<T, Er>;

#[inline]
pub fn u16le(b: &[u8], o: usize) -> R<u16> {
    match b.get(o..o.wrapping_add(2)) {
        Some(s) if o.checked_add(2).is_some() => Ok(u16::from_le_bytes([s[0], s[1]])),
        _ => Err(Er::F),
    }
}
#[inline]
pub fn i16le(b: &[u8], o: usize) -> R<i16> {
    u16le(b, o).map(|x| x as i16)
}
#[inline]
pub fn u32le(b: &[u8], o: usize) -> R<u32> {
    match o.checked_add(4).and_then(|e| b.get(o..e)) {
        Some(s) => Ok(u32::from_le_bytes([s[0], s[1], s[2], s[3]])),
        _ => Err(Er::F),
    }
}
#[inline]
pub fn i32le(b: &[u8], o: usize) -> R<i32> {
    u32le(b, o).map(|x| x as i32)
}
#[inline]
pub fn at(b: &[u8], i: usize) -> R<u8> {
    b.get(i).copied().ok_or(Er::F)
}
#[inline]
pub fn sl(b: &[u8], a: usize, e: usize) -> &[u8] {
    let n = b.len();
    let a = a.min(n);
    let e = e.min(n).max(a);
    &b[a..e]
}

pub fn xesc(s: &str) -> String {
    let mut o = String::with_capacity(s.len() + 8);
    xesc_into(s, &mut o);
    o
}
pub fn xesc_into(s: &str, o: &mut String) {
    let mut start = 0;
    for (i, byte) in s.bytes().enumerate() {
        let escaped = match byte {
            b'&' => "&amp;",
            b'<' => "&lt;",
            b'>' => "&gt;",
            b'"' => "&quot;",
            _ => continue,
        };
        o.push_str(&s[start..i]);
        o.push_str(escaped);
        start = i + 1;
    }
    o.push_str(&s[start..]);
}
pub fn is_bad_xml(c: u32) -> bool {
    matches!(c, 0..=8 | 0xb | 0xc | 0xe..=0x1f | 0xfffe | 0xffff | 0xd800..=0xdfff)
}
pub fn bad_xml_sub(s: &str) -> String {
    s.chars().filter(|&c| !is_bad_xml(c as u32)).collect()
}
pub fn has_bad_xml(s: &str) -> bool {
    s.chars().any(|c| is_bad_xml(c as u32))
}
pub fn utf16_replace(b: &[u8]) -> String {
    let n = b.len() / 2;
    let units: Vec<u16> = (0..n).map(|i| u16::from_le_bytes([b[2 * i], b[2 * i + 1]])).collect();
    let mut s = String::from_utf16_lossy(&units);
    if b.len() % 2 == 1 {
        s.push('\u{FFFD}');
    }
    s
}
pub fn utf16_replace_chars(b: &[u8]) -> Vec<char> {
    utf16_replace(b).chars().collect()
}
pub fn utf16_surrogatepass(b: &[u8]) -> Vec<u32> {
    let n = b.len() / 2;
    let mut out = Vec::with_capacity(n);
    let mut i = 0;
    while i < n {
        let u = u16::from_le_bytes([b[2 * i], b[2 * i + 1]]) as u32;
        if (0xd800..0xdc00).contains(&u) && i + 1 < n {
            let v = u16::from_le_bytes([b[2 * i + 2], b[2 * i + 3]]) as u32;
            if (0xdc00..0xe000).contains(&v) {
                out.push(0x10000 + ((u - 0xd800) << 10) + (v - 0xdc00));
                i += 2;
                continue;
            }
        }
        out.push(u);
        i += 1;
    }
    if b.len() % 2 == 1 {
    }
    out
}
pub fn s32(t: &[u32]) -> String {
    t.iter().map(|&c| char::from_u32(c).unwrap_or('\u{FFFD}')).collect()
}
pub fn has_sur(t: &[u32]) -> bool {
    t.iter().any(|&c| (0xd800..0xe000).contains(&c))
}
pub fn upto_nul(s: &str) -> &str {
    match s.find('\0') {
        Some(i) => &s[..i],
        None => s,
    }
}
pub fn lower_ascii_eq(s: &str, lit: &str) -> bool {
    s.len() == lit.len() && s.is_ascii() && s.eq_ignore_ascii_case(lit)
}
#[path = "sti_names.rs"]
mod sti_names;
pub use sti_names::STI_NAMES;
#[path = "omml_tab.rs"]
pub mod omml_tab;

thread_local! {
    pub static LASTERR: std::cell::RefCell<String> = std::cell::RefCell::new(String::new());
}
pub fn er(e: Er, file: &str, line: u32) -> Er {
    LASTERR.with(|l| *l.borrow_mut() = format!("{:?}@{}:{}", e, file.rsplit('/').next().unwrap_or(file), line));
    e
}

pub mod py;

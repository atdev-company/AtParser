// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-FileCopyrightText: Copyright (c) 2004-2016 Yusuke Shinyama
// SPDX-FileCopyrightText: Copyright (c) 2015 Jeremy Singer-Vine
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0 AND MIT
// Derived from pdfminer.six (MIT, (c) Yusuke Shinyama) and pdfplumber (MIT, (c) Jeremy Singer-Vine), translated to Rust. See THIRD_PARTY_NOTICES.
use super::data::*;
use std::collections::HashMap;

pub enum N2U {
    Ok(String),
    Key,
    Value,
}

pub fn glyph(name: &str) -> Option<&'static str> {
    GLYPHS.binary_search_by(|(k, _)| k.as_bytes().cmp(name.as_bytes())).ok().map(|i| GLYPHS[i].1)
}

fn hex_prefix(s: &str) -> bool {
    s.chars().next().map_or(false, |c| c.is_ascii_hexdigit())
}

pub fn name2unicode(name: &str) -> N2U {
    let name = name.split('.').next().unwrap();
    let comps: Vec<&str> = name.split('_').collect();
    if comps.len() > 1 {
        let mut out = String::new();
        for c in comps {
            match name2unicode(c) {
                N2U::Ok(s) => out.push_str(&s),
                e => return e,
            }
        }
        return N2U::Ok(out);
    }
    if let Some(g) = glyph(name) {
        return N2U::Ok(g.to_string());
    }
    if name.starts_with("uni") {
        let w = name.trim_matches(|c| c == 'u' || c == 'n' || c == 'i');
        if hex_prefix(w) && w.chars().count() % 4 == 0 {
            let cs: Vec<char> = w.chars().collect();
            let mut digits = vec![];
            for ch in cs.chunks(4) {
                let t: String = ch.iter().collect();
                match u32::from_str_radix(&t, 16) {
                    Ok(v) if t.chars().all(|c| c.is_ascii_hexdigit()) => digits.push(v),
                    _ => return N2U::Value,
                }
            }
            for &d in &digits {
                if 55295 < d && d < 57344 {
                    return N2U::Key;
                }
            }
            let mut out = String::new();
            for d in digits {
                match char::from_u32(d) {
                    Some(c) => out.push(c),
                    None => return N2U::Value,
                }
            }
            return N2U::Ok(out);
        }
    } else if name.starts_with('u') {
        let w = name.trim_matches('u');
        let n = w.chars().count();
        if hex_prefix(w) && (4..=6).contains(&n) {
            if !w.chars().all(|c| c.is_ascii_hexdigit()) {
                return N2U::Value;
            }
            let d = u32::from_str_radix(w, 16).unwrap();
            if 55295 < d && d < 57344 {
                return N2U::Key;
            }
            return match char::from_u32(d) {
                Some(c) => N2U::Ok(c.to_string()),
                None => N2U::Value,
            };
        }
    }
    N2U::Key
}

#[derive(Clone)]
pub struct Enc {
    pub base: &'static [&'static str; 256],
    pub over: HashMap<i64, String>,
}
impl Enc {
    pub fn get(&self, cid: i64) -> Option<&str> {
        if let Some(s) = self.over.get(&cid) {
            return Some(s);
        }
        if (0..256).contains(&cid) {
            let s = self.base[cid as usize];
            if !s.is_empty() {
                return Some(s);
            }
        }
        None
    }
}
pub fn base_encoding(name: &str) -> &'static [&'static str; 256] {
    match name {
        "StandardEncoding" => &ENC_STD,
        "MacRomanEncoding" => &ENC_MAC,
        "WinAnsiEncoding" => &ENC_WIN,
        "PDFDocEncoding" => &ENC_PDF,
        _ => &ENC_STD,
    }
}

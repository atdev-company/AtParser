// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use super::utl;
use crate::bail;
use crate::util::R;
use std::collections::HashMap;

#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct Css {
    pub size: Option<f64>,
    pub indent: Option<f64>,
    pub mleft: Option<f64>,
    pub bold: Option<bool>,
}
impl Css {
    pub fn is_empty(&self) -> bool {
        self.size.is_none() && self.indent.is_none() && self.mleft.is_none() && self.bold.is_none()
    }
    pub fn update(&mut self, o: &Css) {
        if o.size.is_some() {
            self.size = o.size;
        }
        if o.indent.is_some() {
            self.indent = o.indent;
        }
        if o.mleft.is_some() {
            self.mleft = o.mleft;
        }
        if o.bold.is_some() {
            self.bold = o.bold;
        }
    }
}
pub type CssMap = HashMap<String, Css>;

fn strip_comments(t: &str) -> String {
    if !t.contains("/*") {
        return t.to_string();
    }
    let mut o = String::with_capacity(t.len());
    let mut i = 0;
    while let Some(a) = t[i..].find("/*") {
        let a = i + a;
        match t[a + 2..].find("*/") {
            Some(b) => {
                o.push_str(&t[i..a]);
                i = a + 2 + b + 2;
            }
            None => {
                break;
            }
        }
    }
    o.push_str(&t[i..]);
    o
}
fn is_brace(c: u8) -> bool {
    c == b'{' || c == b'}'
}
fn pyfloat(s: &str) -> R<f64> {
    if !s.is_ascii() {
        bail!("css: non-ascii digits");
    }
    match s.parse::<f64>() {
        Ok(v) => Ok(v),
        Err(_) => bail!("css: float()"),
    }
}
fn after_key(body: &str, key: &str) -> Vec<usize> {
    let mut out = vec![];
    let mut from = 0;
    while let Some(p) = body[from..].find(key) {
        let a = from + p + key.len();
        let b = body.as_bytes();
        let mut i = a;
        while i < b.len() && utl::strip(&body[i..i + 1]).is_empty() && b[i] < 0x80 {
            i += 1;
        }
        let rest = &body[a..];
        let t = rest.trim_start_matches(crate::util::is_space);
        if t.starts_with(':') {
            let t2 = &t[1..];
            let t3 = t2.trim_start_matches(crate::util::is_space);
            out.push(body.len() - t3.len());
        }
        let _ = i;
        from += p + 1;
    }
    out
}
fn num_len(s: &str) -> usize {
    s.bytes().take_while(|c| c.is_ascii_digit() || *c == b'.').count()
}
fn css_len(x: &str, base: f64) -> R<Option<f64>> {
    let s = utl::strip(x);
    let b = s.as_bytes();
    let mut i = 0;
    if i < b.len() && b[i] == b'-' {
        i += 1;
    }
    let n = num_len(&s[i..]);
    if n == 0 {
        if s.chars().any(|c| !c.is_ascii() && crate::unitab::is_nd(c)) {
            bail!("css: unicode digit");
        }
        return Ok(None);
    }
    let numend = i + n;
    let rest = &s[numend..];
    let r2 = rest.trim_start_matches(crate::util::is_space);
    let unit: Option<&str> = match r2 {
        "" => None,
        "in" | "pt" | "px" | "em" | "rem" | "cm" | "mm" => Some(r2),
        _ => {
            return Ok(None);
        }
    };
    let v = pyfloat(&s[..numend])?;
    let u = unit.unwrap_or("px");
    Ok(Some(
        v * match u {
            "in" => 72.0,
            "pt" => 1.0,
            "px" => 0.75,
            "em" => base,
            "rem" => base,
            "cm" => 28.35,
            "mm" => 2.835,
            _ => unreachable!(),
        },
    ))
}
pub fn parse_css(text: &str, base: f64) -> R<CssMap> {
    let t = strip_comments(text);
    let b = t.as_bytes();
    let n = b.len();
    let mut out: CssMap = HashMap::new();
    let mut i = 0;
    while i < n {
        if is_brace(b[i]) {
            i += 1;
            continue;
        }
        let mut j = i;
        while j < n && !is_brace(b[j]) {
            j += 1;
        }
        if j < n && b[j] == b'{' {
            let mut k = j + 1;
            while k < n && !is_brace(b[k]) {
                k += 1;
            }
            if k < n && b[k] == b'}' {
                let sel = &t[i..j];
                let body = &t[j + 1..k];
                let d = parse_body(body, base)?;
                if !d.is_empty() {
                    for one in sel.split(',') {
                        let key = utl::strip(one).to_string();
                        let e = out.entry(key).or_default();
                        e.update(&d);
                    }
                }
                i = k + 1;
                continue;
            }
        }
        i = j + 1;
    }
    Ok(out)
}
fn parse_body(body: &str, base: f64) -> R<Css> {
    let mut d = Css::default();
    if body.contains("font-size") {
        let mut done = false;
        for vs in after_key(body, "font-size") {
            let rest = &body[vs..];
            let n = num_len(rest);
            if n > 0 {
                let v = pyfloat(&rest[..n])?;
                let r2 = rest[n..].trim_start_matches(crate::util::is_space);
                let unit = ["rem", "pt", "px", "em", "%"].iter().find(|u| r2.starts_with(**u)).copied().unwrap_or("px");
                d.size = Some(match unit {
                    "pt" => v,
                    "px" => v * 0.75,
                    "em" | "rem" => v * base,
                    _ => v * base / 100.0,
                });
                done = true;
                break;
            }
        }
        if !done {
            for vs in after_key(body, "font-size") {
                let rest = &body[vs..];
                for (kw, f) in [("xx-large", 2.0), ("x-large", 1.5), ("large", 1.2), ("larger", 1.2), ("medium", 1.0), ("small", 0.85), ("x-small", 0.7)] {
                    if rest.starts_with(kw) {
                        d.size = Some(base * f);
                        done = true;
                        break;
                    }
                }
                if done {
                    break;
                }
            }
        }
        let _ = done;
    }
    if body.contains("text-indent") {
        for vs in after_key_noskip(body, "text-indent") {
            let v: &str = body[vs..].split(';').next().unwrap_or("");
            if v.is_empty() {
                continue;
            }
            if let Some(x) = css_len(v, base)? {
                d.indent = Some(x);
            }
            break;
        }
    }
    let mut got_ml = false;
    if body.contains("margin-left") {
        for vs in after_key_noskip(body, "margin-left") {
            let v: &str = body[vs..].split(';').next().unwrap_or("");
            if v.is_empty() {
                continue;
            }
            if let Some(x) = css_len(v, base)? {
                d.mleft = Some(x);
                got_ml = true;
            }
            break;
        }
    }
    if !got_ml && body.contains("margin") {
        let mut from = 0;
        while let Some(p) = body[from..].find("margin") {
            let a = from + p;
            let prev = body[..a].chars().next_back();
            let ok_prev = match prev {
                None => true,
                Some(c) => c != '-' && !utl::is_word(c),
            };
            if ok_prev {
                let rest = &body[a + 6..];
                let t = rest.trim_start_matches(crate::util::is_space);
                if let Some(t2) = t.strip_prefix(':') {
                    let t3 = t2.trim_start_matches(crate::util::is_space);
                    let v: &str = t3.split(';').next().unwrap_or("");
                    if !v.is_empty() {
                        let parts: Vec<&str> = v.split(crate::util::is_space).filter(|x| !x.is_empty()).collect();
                        let k = match parts.len() {
                            1 => Some(0),
                            2 | 3 => Some(1),
                            4 => Some(3),
                            _ => None,
                        };
                        if let Some(k) = k {
                            if let Some(x) = css_len(parts[k], base)? {
                                d.mleft = Some(x);
                            }
                        }
                        break;
                    }
                }
            }
            from = a + 1;
        }
    }
    if body.contains("font-weight") {
        for vs in after_key(body, "font-weight") {
            let rest = &body[vs..];
            let w: &str = if rest.starts_with("bolder") {
                "bolder"
            } else if rest.starts_with("bold") {
                "bold"
            } else {
                let n = rest.bytes().take_while(|c| c.is_ascii_digit()).count();
                if n == 0 {
                    if rest.chars().next().map_or(false, |c| !c.is_ascii() && crate::unitab::is_nd(c)) {
                        bail!("css: unicode digit");
                    }
                    continue;
                }
                &rest[..n]
            };
            let bold = w == "bold" || w == "bolder" || w.parse::<u64>().map_or(w.len() > 18, |x| x >= 600);
            d.bold = Some(bold);
            break;
        }
    }
    Ok(d)
}
fn after_key_noskip(body: &str, key: &str) -> Vec<usize> {
    after_key(body, key)
}

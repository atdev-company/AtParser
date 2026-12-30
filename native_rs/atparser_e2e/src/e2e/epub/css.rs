// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use super::pyx::*;
use crate::util::{strip, R};
use std::collections::HashMap;

#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct Style {
    pub size: Option<f64>,
    pub bold: Option<bool>,
    pub indent: Option<f64>,
    pub mleft: Option<f64>,
}
impl Style {
    pub fn is_empty(&self) -> bool {
        self.size.is_none() && self.bold.is_none() && self.indent.is_none() && self.mleft.is_none()
    }
    pub fn update(&mut self, o: &Style) {
        if o.size.is_some() {
            self.size = o.size;
        }
        if o.bold.is_some() {
            self.bold = o.bold;
        }
        if o.indent.is_some() {
            self.indent = o.indent;
        }
        if o.mleft.is_some() {
            self.mleft = o.mleft;
        }
    }
}

static CSS_COMMENT: Pat = Pat("/\\*.*?\\*/", 16);
static CSS_SIZE: Pat = Pat("font-size\\s*:\\s*([\\d.]+)\\s*(pt|px|em|rem|%)?", 0);
static CSS_SIZE_KW: Pat = Pat("font-size\\s*:\\s*(xx-large|x-large|large|larger|medium|small|x-small)", 0);
static CSS_LEN: Pat = Pat("^(-?[\\d.]+)\\s*(in|pt|px|em|rem|cm|mm)?$", 0);
static CSS_INDENT: Pat = Pat("text-indent\\s*:\\s*([^;]+)", 0);
static CSS_MLEFT: Pat = Pat("margin-left\\s*:\\s*([^;]+)", 0);
static CSS_MARGIN: Pat = Pat("(?<![-\\w])margin\\s*:\\s*([^;]+)", 0);
static CSS_WEIGHT: Pat = Pat("font-weight\\s*:\\s*(bold|bolder|\\d+)", 0);

fn css_len(x: &str, base: f64) -> R<Option<f64>> {
    let mm = match fullmatch_dollar(x)? {
        Some(m) => m,
        None => return Ok(None),
    };
    let v = pyfloat_digits(&mm.group(1).unwrap())?;
    let u = mm.group(2).unwrap_or_else(|| "px".to_string());
    let f = match u.as_str() {
        "in" => 72.0,
        "pt" => 1.0,
        "px" => 0.75,
        "em" | "rem" => base,
        "cm" => 28.35,
        "mm" => 2.835,
        _ => 1.0,
    };
    Ok(Some(v * f))
}
fn fullmatch_dollar(x: &str) -> R<Option<Mt>> {
    match_(&CSS_LEN, strip(x))
}

pub fn strip_comments_pub(t: &str) -> String {
    if t.contains("/*") { strip_comments(t) } else { t.to_string() }
}
fn strip_comments(t: &str) -> String {
    let mut o = String::with_capacity(t.len());
    let mut i = 0;
    while let Some(p) = t[i..].find("/*") {
        o.push_str(&t[i..i + p]);
        match t[i + p + 2..].find("*/") {
            Some(e) => i = i + p + 2 + e + 2,
            None => {
                o.push_str(&t[i + p..]);
                return o;
            }
        }
    }
    o.push_str(&t[i..]);
    o
}
pub fn rules_pub(t: &str) -> Vec<(&str, &str)> {
    rules(t)
}
fn rules(t: &str) -> Vec<(&str, &str)> {
    let b = t.as_bytes();
    let mut out = Vec::new();
    let mut p = 0;
    let next_brace = |from: usize| b[from..].iter().position(|c| *c == b'{' || *c == b'}').map(|x| x + from);
    while p < b.len() {
        let q = match next_brace(p) {
            Some(q) => q,
            None => break,
        };
        if b[q] == b'{' && q > p {
            if let Some(r) = next_brace(q + 1) {
                if b[r] == b'}' {
                    out.push((&t[p..q], &t[q + 1..r]));
                    p = r + 1;
                    continue;
                }
            }
        }
        p = q + 1;
    }
    out
}

pub fn parse_css0(text: &str, base: f64) -> R<HashMap<String, Style>> {
    let mut out: HashMap<String, Style> = HashMap::new();
    let txt = if text.contains("/*") { strip_comments(text) } else { text.to_string() };
    let _ = &CSS_COMMENT;
    for (sel, body) in rules(&txt) {
        let mut d = Style::default();
        if let Some(m) = search(&CSS_SIZE, body)? {
            let v = pyfloat_digits(&m.group(1).unwrap())?;
            let u = m.group(2).unwrap_or_else(|| "px".to_string());
            d.size = Some(match u.as_str() {
                "pt" => v,
                "px" => v * 0.75,
                "em" | "rem" => v * base,
                "%" => v * base / 100.0,
                _ => v,
            });
        } else if let Some(m) = search(&CSS_SIZE_KW, body)? {
            let k = m.group(1).unwrap();
            let f = match k.as_str() {
                "xx-large" => 2.0,
                "x-large" => 1.5,
                "large" | "larger" => 1.2,
                "medium" => 1.0,
                "small" => 0.85,
                _ => 0.7,
            };
            d.size = Some(base * f);
        }
        if let Some(m) = search(&CSS_INDENT, body)? {
            if let Some(v) = css_len(&m.group(1).unwrap(), base)? {
                d.indent = Some(v);
            }
        }
        let mut done = false;
        if let Some(m) = search(&CSS_MLEFT, body)? {
            if let Some(v) = css_len(&m.group(1).unwrap(), base)? {
                d.mleft = Some(v);
                done = true;
            }
        }
        if !done {
            if let Some(m) = search(&CSS_MARGIN, body)? {
                let g = m.group(1).unwrap();
                let parts: Vec<&str> = split_ws(&g).collect();
                let k = match parts.len() {
                    1 => Some(0),
                    2 | 3 => Some(1),
                    4 => Some(3),
                    _ => None,
                };
                if let Some(k) = k {
                    if let Some(v) = css_len(parts[k], base)? {
                        d.mleft = Some(v);
                    }
                }
            }
        }
        if let Some(m) = search(&CSS_WEIGHT, body)? {
            let g = m.group(1).unwrap();
            if g == "bold" || g == "bolder" {
                d.bold = Some(true);
            } else {
                if !g.is_ascii() {
                    return Err(crate::util::Bail("css weight unicode digit".into()));
                }
                let n: u64 = g.parse().unwrap_or(u64::MAX);
                d.bold = Some(n >= 600);
            }
        }
        if !d.is_empty() {
            for one in sel.split(',') {
                let k = strip(one).to_string();
                let mut cur = out.get(&k).copied().unwrap_or_default();
                cur.update(&d);
                out.insert(k, cur);
            }
        }
    }
    Ok(out)
}

pub struct Css {
    pub map: HashMap<String, Style>,
    inline: HashMap<String, Style>,
    pub base: f64,
}
impl Css {
    pub fn new(map: HashMap<String, Style>) -> Css {
        Css { map, inline: HashMap::new(), base: 12.0 }
    }
    pub fn is_empty(&self) -> bool {
        self.map.is_empty()
    }
    pub fn get(&self, k: &str) -> Option<&Style> {
        self.map.get(k)
    }
    pub fn inline(&mut self, style: &str) -> R<Style> {
        if style.is_empty() {
            return Ok(Style::default());
        }
        if let Some(s) = self.inline.get(style) {
            return Ok(*s);
        }
        let r = parse_css0(&format!("x{{{}}}", style), 12.0)?;
        let s = r.get("x").copied().unwrap_or_default();
        self.inline.insert(style.to_string(), s);
        Ok(s)
    }
}

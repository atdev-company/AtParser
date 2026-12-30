// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use super::dom::*;
use super::mathtab::*;
use super::rxs;
use super::tables::t;
use super::utl::*;
use crate::util::{is_space, Bail, R};

pub enum Ex {
    Py,
    B(Bail),
}
impl From<Bail> for Ex {
    fn from(b: Bail) -> Ex {
        Ex::B(b)
    }
}
type M = Result<String, Ex>;

const P_AZ: &str = "[A-Za-z]";
fn is_az1(s: &str) -> bool {
    let mut c = s.chars();
    matches!((c.next(), c.next()), (Some(x), None) if x.is_ascii_alphabetic())
}
fn is_az_plus(s: &str) -> bool {
    !s.is_empty() && s.chars().all(|c| c.is_ascii_alphabetic())
}
fn is_alnum1(s: &str) -> bool {
    let mut c = s.chars();
    matches!((c.next(), c.next()), (Some(x), None) if x.is_ascii_alphanumeric())
}
fn is_rx2(s: &str) -> bool {
    !s.is_empty() && s.chars().all(|c| c.is_ascii_alphanumeric() || c == '.')
}
fn greek(c: char) -> Option<&'static str> {
    GREEK.binary_search_by(|e| e.0.cmp(&c)).ok().map(|i| GREEK[i].1)
}
fn sym(c: char) -> Option<&'static str> {
    SYM.binary_search_by(|e| e.0.cmp(&c)).ok().map(|i| SYM[i].1)
}
fn in_list(l: &[&str], s: &str) -> bool {
    l.contains(&s)
}
fn is_func(s: &str) -> bool {
    in_list(FUNCS, s)
}
fn nfkc1(c: char) -> String {
    let cp = c as u32;
    match crate::pdf2::nfkc::NFKC1.binary_search_by(|e| e.0.cmp(&cp)) {
        Ok(i) => crate::pdf2::nfkc::NFKC1[i].1.to_string(),
        Err(_) => c.to_string(),
    }
}
pub fn mapch(s: &str) -> String {
    let mut out = String::new();
    for ch in s.chars() {
        let o = ch as u32;
        if let Some(g) = greek(ch) {
            out.push_str(g);
            out.push(' ');
        } else if let Some(v) = sym(ch) {
            out.push_str(v);
            if v.starts_with('\\') && v.chars().last().map_or(false, |c| crate::tir::fam_f2a::is_alpha_py(c)) {
                out.push(' ');
            }
        } else if (0x1D400..=0x1D7FF).contains(&o) || (0x2100..=0x214F).contains(&o) {
            out.push_str(&nfkc1(ch));
        } else {
            out.push(ch);
        }
    }
    out
}

pub struct Mx<'a> {
    pub d: &'a Dom,
}
impl<'a> Mx<'a> {
    fn ln(&self, e: Id) -> &str {
        let s = self.d.tag_str(e);
        s.rsplit('}').next().unwrap().rsplit(':').next().unwrap()
    }
    fn kids(&self, e: Id) -> Vec<Id> {
        self.d.el_kids(e).collect()
    }
    fn txt(&self, e: Id) -> String {
        strip(&self.d.itertext(e)).to_string()
    }
    fn attr(&self, e: Id, k: &str) -> Option<&str> {
        self.d.attr(e, k)
    }
    fn idx(&self, ks: &[Id], i: usize) -> Result<Id, Ex> {
        ks.get(i).copied().ok_or(Ex::Py)
    }
    pub fn conv(&self, e: Id, env: Option<&str>) -> M {
        let tn = self.ln(e).to_string();
        let ks = self.kids(e);
        if env.is_some() && tn == "mtable" {
            return self.c_mtable(e, &ks, env);
        }
        match tn.as_str() {
            "math" | "mrow" | "mstyle" | "mpadded" | "merror" | "mtd" => self.seq(&ks),
            "mphantom" | "annotation" | "none" | "mprescripts" => Ok(String::new()),
            "semantics" => {
                for &k in &ks {
                    let l = self.ln(k);
                    if l != "annotation" && l != "annotation-xml" {
                        return self.conv(k, None);
                    }
                }
                Ok(String::new())
            }
            "mn" => Ok(mapch(&self.txt(e))),
            "mtext" => self.c_mtext(e),
            "mspace" => Ok("\\,".to_string()),
            "ms" => Ok(format!("\\text{{{}}}", self.txt(e))),
            "mi" => self.c_mi(e),
            "mo" => self.c_mo(e),
            "mfrac" => {
                if ks.len() < 2 {
                    return self.seq(&ks);
                }
                let (a, b) = (self.conv(ks[0], None)?, self.conv(ks[1], None)?);
                if matches!(self.attr(e, "linethickness"), Some("0") | Some("0pt")) {
                    return Ok(format!("\\binom{{{}}}{{{}}}", a, b));
                }
                Ok(format!("\\frac{{{}}}{{{}}}", a, b))
            }
            "msqrt" => Ok(format!("\\sqrt{{{}}}", self.seq(&ks)?)),
            "mroot" => {
                if ks.len() > 1 {
                    let a = self.conv(ks[1], None)?;
                    let b = self.conv(ks[0], None)?;
                    Ok(format!("\\sqrt[{}]{{{}}}", a, b))
                } else {
                    self.seq(&ks)
                }
            }
            "msub" => {
                if ks.len() > 1 {
                    Ok(format!("{}_{}", self.base(ks[0])?, self.grp(ks[1])?))
                } else {
                    self.seq(&ks)
                }
            }
            "msup" => {
                if ks.len() < 2 {
                    return self.seq(&ks);
                }
                let t1 = self.txt(ks[1]);
                if !t1.is_empty() && t1.chars().all(|c| matches!(c, '\u{2032}' | '\u{2033}' | '\u{2034}' | '\'')) {
                    let n = match t1.as_str() {
                        "\u{2032}" => 1,
                        "\u{2033}" => 2,
                        "\u{2034}" => 3,
                        _ => clen(&t1),
                    };
                    return Ok(format!("{}{}", self.base(ks[0])?, "'".repeat(n)));
                }
                Ok(format!("{}^{}", self.base(ks[0])?, self.grp(ks[1])?))
            }
            "msubsup" => {
                if ks.len() > 2 {
                    Ok(format!("{}_{}^{}", self.base(ks[0])?, self.grp(ks[1])?, self.grp(ks[2])?))
                } else {
                    self.seq(&ks)
                }
            }
            "munder" => self.c_munder(&ks),
            "mover" => self.c_mover(&ks),
            "munderover" => {
                let b = strip(&self.conv(self.idx(&ks, 0)?, None)?).to_string();
                let (k1, k2) = (self.idx(&ks, 1)?, self.idx(&ks, 2)?);
                if in_list(BIG, &b) || b.starts_with("\\lim") {
                    return Ok(format!("{}_{}^{}", b, self.grp(k1)?, self.grp(k2)?));
                }
                let (c2, c1) = (self.conv(k2, None)?, self.conv(k1, None)?);
                Ok(format!("\\overset{{{}}}{{\\underset{{{}}}{{{}}}}}", c2, c1, b))
            }
            "mmultiscripts" => self.c_mmultiscripts(&ks),
            "mfenced" => self.c_mfenced(e, &ks),
            "menclose" => {
                let n = self.attr(e, "notation").unwrap_or("longdiv");
                let s = self.seq(&ks)?;
                if n.contains("box") || n.contains("roundedbox") {
                    return Ok(format!("\\boxed{{{}}}", s));
                }
                if n.contains("updiagonalstrike") || n.contains("horizontalstrike") {
                    return Ok(format!("\\cancel{{{}}}", s));
                }
                if n.contains("top") {
                    return Ok(format!("\\overline{{{}}}", s));
                }
                Ok(if !n.contains("circle") { format!("\\boxed{{{}}}", s) } else { s })
            }
            "mtable" => self.c_mtable(e, &ks, None),
            "mtr" => {
                let mut v = vec![];
                for &k in &ks {
                    v.push(self.conv(k, None)?);
                }
                Ok(v.join(" & "))
            }
            "maction" => {
                if ks.is_empty() {
                    Ok(String::new())
                } else {
                    self.conv(ks[0], None)
                }
            }
            _ => {
                if !ks.is_empty() {
                    let mut o = String::new();
                    for &k in &ks {
                        o.push_str(&self.conv(k, None)?);
                    }
                    Ok(o)
                } else {
                    Ok(mapch(&self.txt(e)))
                }
            }
        }
    }
    fn seq(&self, ks: &[Id]) -> M {
        let mut out: Vec<String> = vec![];
        let mut i = 0;
        while i < ks.len() {
            let k = ks[i];
            let normal = |x: Id| self.ln(x) == "mi" && self.attr(x, "mathvariant") == Some("normal") && is_az1(&self.txt(x));
            if normal(k) {
                let mut j = i;
                let mut w = String::new();
                while j < ks.len() && normal(ks[j]) {
                    w.push_str(&self.txt(ks[j]));
                    j += 1;
                }
                if clen(&w) > 1 {
                    out.push(if is_func(&w) && !matches!(w.as_str(), "mod" | "Pr" | "deg" | "lg") { format!("\\{}", w) } else { format!("\\mathrm{{{}}}", w) });
                    i = j;
                    continue;
                }
            }
            if self.ln(k) == "mo" && self.txt(k) == "{" && i + 1 < ks.len() {
                if let Some(tb) = self.only_table(ks[i + 1]) {
                    out.push(self.conv(tb, Some("cases"))?);
                    i += 2;
                    continue;
                }
            }
            let c = self.conv(k, None)?;
            if !c.is_empty() {
                out.push(c);
            }
            i += 1;
        }
        Ok(join(&out))
    }
    fn only_table(&self, k: Id) -> Option<Id> {
        if self.ln(k) == "mtable" {
            return Some(k);
        }
        let ks = self.kids(k);
        if matches!(self.ln(k), "mrow" | "mstyle") && ks.len() == 1 {
            return self.only_table(ks[0]);
        }
        None
    }
    fn grp(&self, e: Id) -> M {
        let s = strip(&self.conv(e, None)?).to_string();
        Ok(if is_alnum1(&s) { s } else { format!("{{{}}}", s) })
    }
    fn c_mtext(&self, e: Id) -> M {
        let tt = self.txt(e);
        if tt.is_empty() {
            return Ok(String::new());
        }
        let joined = self.d.itertext(e);
        if !joined.is_empty() && joined.chars().all(|c| is_space(c) || c == '\u{a0}') {
            return Ok("\\ ".to_string());
        }
        if is_func(&tt) && !matches!(tt.as_str(), "mod" | "Pr" | "deg" | "lg") {
            return Ok(format!("\\{}", tt));
        }
        let raw0 = collapse_ws(&joined.replace('\u{a0}', " "));
        let raw = format!("{}{}{}", if raw0.starts_with(' ') { " " } else { "" }, tt, if raw0.ends_with(' ') { " " } else { "" });
        let n = clen(&tt);
        if (1..=6).contains(&n) && tt.chars().all(|c| c.is_ascii_alphanumeric()) && raw == tt {
            return Ok(tt);
        }
        Ok(format!("\\text{{{}}}", mapch(&raw).replace("\\ldots", "...")))
    }
    fn c_mi(&self, e: Id) -> M {
        let tt = self.txt(e);
        if tt.is_empty() {
            return Ok(String::new());
        }
        if tt.chars().any(|c| matches!(c as u32, 0x1100..=0x11ff | 0x3130..=0x318f | 0xac00..=0xd7af | 0x3040..=0x30ff | 0x4e00..=0x9fff)) {
            return Ok(format!("\\text{{{}}}", tt));
        }
        if clen(&tt) > 1 && is_func(&tt) {
            return Ok(if !matches!(tt.as_str(), "mod" | "Pr" | "deg") && tt != "lg" { format!("\\{}", tt) } else { format!("\\operatorname{{{}}}", tt) });
        }
        if clen(&tt) > 1 && is_az_plus(&tt) {
            return Ok(format!("\\mathrm{{{}}}", tt));
        }
        let s = mapch(&tt);
        match self.attr(e, "mathvariant") {
            Some("bold") | Some("bold-italic") => Ok(format!("\\mathbf{{{}}}", s)),
            Some("double-struck") => Ok(format!("\\mathbb{{{}}}", s)),
            Some("script") => Ok(format!("\\mathcal{{{}}}", s)),
            _ => Ok(s),
        }
    }
    fn c_mo(&self, e: Id) -> M {
        let tt = self.txt(e);
        if clen(&tt) > 1 && is_func(&tt) && !matches!(tt.as_str(), "mod" | "Pr" | "deg" | "lg") {
            return Ok(format!("\\{}", tt));
        }
        if matches!(tt.as_str(), "\u{2211}" | "\u{220f}" | "\u{222b}") {
            return Ok(sym(tt.chars().next().unwrap()).unwrap().to_string());
        }
        if matches!(tt.as_str(), "{" | "}" | "(" | ")" | "[" | "]" | "|") {
            return Ok(match tt.as_str() {
                "{" => "\\{".to_string(),
                "}" => "\\}".to_string(),
                x => x.to_string(),
            });
        }
        if tt == "\u{2016}" {
            return Ok("\\|".to_string());
        }
        Ok(if tt.is_empty() { String::new() } else { strip(&mapch(&tt)).to_string() })
    }
    fn base(&self, k: Id) -> M {
        let s = self.conv(k, None)?;
        if self.kids(k).len() > 1 && self.ln(k) == "mrow" && !(clen(&s) == 1 && !is_space(s.chars().next().unwrap())) && !self.fenced(&s)? && !rxs::p_full(r"\\[A-Za-z]+(\{[^{}]*\})?", 0, strip(&s))? {
            return Ok(format!("{{{}}}", s));
        }
        Ok(s)
    }
    fn fenced(&self, s: &str) -> R<bool> {
        let s = strip(s);
        Ok(rxs::p_full(r"(\\left)?\s*\((?:[^()]|\([^()]*\))*\)|(\\left)?\s*\[(?:[^\[\]])*\]", 0, s)? || (s.starts_with("\\left") && (s.ends_with("\\right)") || s.ends_with("\\right]") || s.ends_with("\\right|"))))
    }
    fn c_munder(&self, ks: &[Id]) -> M {
        let b = strip(&self.conv(self.idx(ks, 0)?, None)?).to_string();
        let k1 = self.idx(ks, 1)?;
        if in_list(BIG, &b) || b.starts_with("\\lim") || b.starts_with("\\max") || b.starts_with("\\min") || b == "\\sup" || b == "\\inf" {
            return Ok(format!("{}_{}", b, self.grp(k1)?));
        }
        let t1 = self.txt(k1);
        if !matches!(t1.as_str(), "_" | "\u{af}" | "\u{203e}") {
            Ok(format!("\\underset{{{}}}{{{}}}", self.conv(k1, None)?, b))
        } else {
            Ok(format!("\\underline{{{}}}", b))
        }
    }
    fn c_mover(&self, ks: &[Id]) -> M {
        let k0 = self.idx(ks, 0)?;
        let b = strip(&self.conv(k0, None)?).to_string();
        let k1 = self.idx(ks, 1)?;
        let a = self.txt(k1);
        let len0 = clen(&self.txt(k0));
        if clen(&a) == 1 && "\u{af}\u{203e}\u{2c9}\u{2015}\u{2014}\u{2212}-_".contains(a.as_str()) {
            return Ok(format!("{}{}}}", if len0 > 1 { "\\overline{" } else { "\\bar{" }, b));
        }
        let cmd = match a.as_str() {
            "\u{203e}" => Some("\\overline"),
            "^" | "\u{2c6}" => Some("\\hat"),
            "~" | "\u{2dc}" => Some("\\tilde"),
            "\u{2192}" | "\u{20d7}" => Some("\\vec"),
            "\u{2d9}" | "." => Some("\\dot"),
            "\u{a8}" => Some("\\ddot"),
            "\u{2c9}" | "\u{af}" => Some("\\bar"),
            "\u{223c}" => Some("\\tilde"),
            "\u{23de}" => Some("\\overbrace"),
            _ => None,
        };
        if let Some(mut cmd) = cmd {
            if cmd == "\\bar" && len0 > 1 {
                cmd = "\\overline";
            }
            return Ok(format!("{}{{{}}}", cmd, b));
        }
        if in_list(BIG, &b) {
            return Ok(format!("{}^{}", b, self.grp(k1)?));
        }
        Ok(format!("\\overset{{{}}}{{{}}}", self.conv(k1, None)?, b))
    }
    fn c_mmultiscripts(&self, ks: &[Id]) -> M {
        if ks.is_empty() {
            return Ok(String::new());
        }
        let out = self.conv(ks[0], None)?;
        let mut post: Vec<Id> = ks[1..].to_vec();
        let mut pre: Vec<Id> = vec![];
        for i in 0..post.len() {
            if self.ln(post[i]) == "mprescripts" {
                pre = post[i + 1..].to_vec();
                post.truncate(i);
                break;
            }
        }
        let mut pr = String::new();
        let mut i = 0;
        while i + 1 < pre.len() {
            pr.push_str(&format!("{{}}_{{{}}}^{{{}}}", self.conv(pre[i], None)?, self.conv(pre[i + 1], None)?));
            i += 2;
        }
        let mut po = String::new();
        let mut i = 0;
        while i + 1 < post.len() {
            let (s, p) = (post[i], post[i + 1]);
            if self.ln(s) != "none" {
                po.push_str(&format!("_{}", self.grp(s)?));
            }
            if self.ln(p) != "none" {
                po.push_str(&format!("^{}", self.grp(p)?));
            }
            i += 2;
        }
        Ok(format!("{}{}{}", pr, out, po))
    }
    fn c_mfenced(&self, e: Id, ks: &[Id]) -> M {
        let o = self.attr(e, "open").unwrap_or("(");
        let c = self.attr(e, "close").unwrap_or(")");
        let sep = self.attr(e, "separators").unwrap_or(",");
        if o == "{" && c.is_empty() && ks.len() == 1 {
            if let Some(tb) = self.only_table(ks[0]) {
                return self.conv(tb, Some("cases"));
            }
        }
        let mut seps: Vec<String> = sep.chars().filter(|&x| !is_space(x)).map(|x| x.to_string()).collect();
        if seps.is_empty() {
            seps.push(String::new());
        }
        let mut parts = vec![];
        for &k in ks {
            parts.push(self.conv(k, None)?);
        }
        let mut body = parts.first().cloned().unwrap_or_default();
        for (n_, p) in parts.iter().enumerate().skip(1) {
            let sp = &seps[(n_ - 1).min(seps.len() - 1)];
            body.push_str(&if sp.is_empty() { " ".to_string() } else { format!("{} ", sp) });
            body.push_str(p);
        }
        let big = rxs::p_search(r"\\frac|\\sum|\\int|\\prod|\\begin|\\sqrt|\\binom|\\lim", 0, &body)?;
        let esc = |x: &str| -> String {
            if !"{}".contains(x) {
                x.to_string()
            } else if !x.is_empty() {
                format!("\\{}", x)
            } else {
                String::new()
            }
        };
        let (od, cd) = (esc(o), esc(c));
        if big || o == "{" || c == "}" {
            return Ok(format!("\\left{} {} \\right{}", if od.is_empty() { "." } else { &od }, body, if cd.is_empty() { "." } else { &cd }));
        }
        Ok(format!("{}{}{}", od, body, cd))
    }
    fn c_mtable(&self, e: Id, ks: &[Id], env: Option<&str>) -> M {
        let rows: Vec<Id> = ks.iter().copied().filter(|&r| matches!(self.ln(r), "mtr" | "mlabeledtr")).collect();
        let mut rs = vec![];
        for &r in &rows {
            let rk = self.kids(r);
            let skip = if self.ln(r) == "mlabeledtr" { 1 } else { 0 };
            let mut cs = vec![];
            for &c in rk.iter().skip(skip) {
                if self.ln(c) == "mtd" {
                    cs.push(self.conv(c, None)?);
                }
            }
            rs.push(cs.join(" & "));
        }
        let body = rs.join(" \\\\ ");
        let ncol = rows.iter().map(|&r| self.kids(r).iter().filter(|&&c| self.ln(c) == "mtd").count()).max().unwrap_or(1);
        let ca: Vec<&str> = self.attr(e, "columnalign").unwrap_or("").split(is_space).filter(|x| !x.is_empty()).collect();
        let env = match env {
            Some(x) if !x.is_empty() => x.to_string(),
            _ => if ncol == 2 && ca.len() >= 2 && ca[0] == "right" && ca[1] == "left" { "aligned".to_string() } else { "matrix".to_string() },
        };
        Ok(format!("\\begin{{{}}} {} \\end{{{}}}", env, body, env))
    }
}
const UNARY_PREV: &[&str] = &["=", "+", "-", "(", "[", ",", "\\pm", "\\mp", "\\cdot", "\\times", "<", ">", "\\leq", "\\geq", "\\neq", "\\approx", "\\rightarrow", "\\{", "|", "\\in"];
fn join(out: &[String]) -> String {
    let mut res = String::new();
    let mut prev: Option<&String> = None;
    let mut unary = false;
    for tok in out {
        match prev {
            None => res = tok.clone(),
            Some(p) => {
                if unary {
                    res.push_str(tok);
                } else if is_rx2(p) && is_rx2(tok) {
                    res.push_str(tok);
                } else {
                    res.push(' ');
                    res.push_str(tok);
                }
            }
        }
        unary = tok == "-" && (prev.is_none() || UNARY_PREV.contains(&prev.unwrap().as_str()));
        prev = Some(tok);
    }
    res
}

fn clean_tex(s: &str) -> R<String> {
    let t = strip(s).to_string();
    let t = match rxs::p_full_g(r"\{\s*\\(?:displaystyle|textstyle)\s*(.*)\}", 16, &t)? {
        Some(g) => strip(g[1].as_deref().unwrap_or("")).to_string(),
        None => t,
    };
    let t = rxs::p_sub(r"^\\(?:displaystyle|textstyle)\s+", 0, "", &t)?;
    Ok(strip(&collapse_ws(&t)).to_string())
}
fn given_tex(d: &Dom, el: Id) -> R<String> {
    let mx = Mx { d };
    for x in d.iter(el) {
        if d.is_el(x) && mx.ln(x) == "annotation" && rxs::p_search("tex|latex", 2, d.attr(x, "encoding").unwrap_or(""))? {
            let t = clean_tex(&d.itertext(x))?;
            if !t.is_empty() {
                return Ok(t);
            }
        }
    }
    let a = clean_tex(d.attr(el, "alttext").unwrap_or(""))?;
    if !a.is_empty() && rxs::p_search(r"\\[A-Za-z]+|[\^_]\{|\^\w|_\w", 0, &a)? {
        return Ok(a);
    }
    Ok(String::new())
}
pub fn math_tex(d: &Dom, el: Id) -> R<String> {
    let t = given_tex(d, el)?;
    if !t.is_empty() {
        return Ok(t);
    }
    let mx = Mx { d };
    let mut t = match mx.conv(el, None) {
        Ok(s) => strip(&collapse_ws(&s)).to_string(),
        Err(Ex::Py) => String::new(),
        Err(Ex::B(b)) => return Err(b),
    };
    if t.is_empty() {
        t = clean_tex(d.attr(el, "alttext").unwrap_or(""))?;
    }
    Ok(t)
}
#[allow(dead_code)]
fn _u() -> u16 {
    t::A + P_AZ.len() as u16
}

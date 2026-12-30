// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use crate::bail;
use crate::docbuild::omml_tab::{ACC, NARY, UNI};
use crate::util::{is_space, strip, R};
use crate::xmlt::{attr, child, elems, ln, text, N};

const FUNCS: [&str; 19] = ["sin", "cos", "tan", "log", "ln", "exp", "lim", "max", "min", "det", "sec", "csc", "cot", "sinh", "cosh", "tanh", "arcsin", "arccos", "arctan"];

pub struct Om {
    pub mathparen: bool,
    pub mathfn: bool,
}

fn lookup(t: &[(&'static str, &'static str)], k: &str) -> Option<&'static str> {
    t.iter().find(|(a, _)| *a == k).map(|(_, b)| *b)
}
fn pr_val<'a>(el: N<'a>, pr: &str, prop: &str, default: &'a str) -> &'a str {
    let p = match child(Some(el), pr) {
        Some(p) => p,
        None => return default,
    };
    let c = match child(Some(p), prop) {
        Some(c) => c,
        None => return default,
    };
    attr(Some(c), "val").unwrap_or(default)
}
fn nobar(f: Option<N>) -> bool {
    match f {
        Some(f) => ln(f) == "f" && pr_val(f, "fPr", "type", "") == "noBar" && attr(child(child(Some(f), "fPr"), "type"), "val").is_some(),
        None => false,
    }
}
fn balanced(t: &str) -> bool {
    let cs: Vec<char> = t.chars().collect();
    let mut d: i64 = 0;
    for (i, ch) in cs.iter().enumerate() {
        if *ch == '(' {
            d += 1;
        }
        if *ch == ')' {
            d -= 1;
        }
        if d == 0 && i + 1 < cs.len() {
            return false;
        }
        if d < 0 {
            return false;
        }
    }
    d == 0
}
fn tall(s: &str) -> bool {
    const W: [&str; 17] = ["frac", "sum", "prod", "int", "iint", "iiint", "oint", "sqrt", "binom", "begin", "left", "underbrace", "overline", "underline", "bigcup", "bigcap", ""];
    let mut rest = s;
    while let Some(i) = rest.find('\\') {
        let after = &rest[i + 1..];
        for w in W.iter().filter(|w| !w.is_empty()) {
            if after.starts_with(w) {
                let nx = after[w.len()..].chars().next();
                let wordc = match nx {
                    None => false,
                    Some(c) => c == '_' || crate::unitab2::isalnum(c),
                };
                if !wordc {
                    return true;
                }
            }
        }
        rest = after;
    }
    false
}
fn rx2_full(t: &str) -> bool {
    t.len() >= 2 && t.starts_with('\\') && t[1..].chars().all(|c| c.is_ascii_alphabetic())
}
fn rx3_full(t: &str) -> bool {
    t.len() >= 2 && t.starts_with('{') && t.ends_with('}') && !t.contains('\n')
}

impl Om {
    pub fn latex(&self, el: N) -> R<String> {
        let s = self.conv(Some(el))?;
        let mut o = String::with_capacity(s.len());
        let mut ws = false;
        for c in s.chars() {
            if is_space(c) {
                if !ws {
                    o.push(' ');
                }
                ws = true;
            } else {
                ws = false;
                o.push(c);
            }
        }
        Ok(strip(&o).to_string())
    }
    fn base(&self, s: &str) -> String {
        let t = strip(s);
        if self.mathparen && t.starts_with('(') && t.ends_with(')') && balanced(t) {
            return t.to_string();
        }
        if t.chars().count() == 1 || rx2_full(t) || rx3_full(t) {
            return t.to_string();
        }
        format!("{{{}}}", t)
    }
    fn join(&self, el: N) -> R<String> {
        let mut o = String::new();
        for c in elems(Some(el)) {
            o.push_str(&self.conv(Some(c))?);
        }
        Ok(o)
    }
    fn cv(&self, el: Option<N>) -> R<String> {
        match el {
            Some(_) => self.conv(el),
            None => bail!("omml-none"),
        }
    }
    fn conv(&self, el: Option<N>) -> R<String> {
        let el = match el {
            Some(e) => e,
            None => bail!("omml-none"),
        };
        let n = ln(el);
        if matches!(n, "oMath" | "e" | "num" | "den" | "deg" | "sub" | "sup" | "fName" | "lim" | "oMathPara") {
            return self.join(el);
        }
        if n == "r" {
            let mut t = String::new();
            for x in elems(Some(el)) {
                if ln(x) == "t" {
                    t.push_str(&text(x));
                }
            }
            let mut s = String::new();
            for ch in t.chars() {
                let k = ch.to_string();
                match lookup(UNI, &k) {
                    Some(u) => {
                        s.push_str(u);
                        if u.starts_with('\\') {
                            s.push(' ');
                        }
                    }
                    None => s.push(ch),
                }
            }
            if FUNCS.contains(&strip(&t)) {
                return Ok(if self.mathfn { format!("\\{} ", strip(&s)) } else { format!("\\mathrm{{{}}}", s) });
            }
            return Ok(s);
        }
        match n {
            "f" => {
                let a = self.cv(child(Some(el), "num"))?;
                let b = self.cv(child(Some(el), "den"))?;
                Ok(format!("\\frac{{{}}}{{{}}}", a, b))
            }
            "sSup" => {
                let b = self.base(&self.cv(child(Some(el), "e"))?);
                Ok(format!("{}^{{{}}}", b, self.cv(child(Some(el), "sup"))?))
            }
            "sSub" => {
                let b = self.base(&self.cv(child(Some(el), "e"))?);
                Ok(format!("{}_{{{}}}", b, self.cv(child(Some(el), "sub"))?))
            }
            "sSubSup" => {
                let b = self.base(&self.cv(child(Some(el), "e"))?);
                let s1 = self.cv(child(Some(el), "sub"))?;
                let s2 = self.cv(child(Some(el), "sup"))?;
                Ok(format!("{}_{{{}}}^{{{}}}", b, s1, s2))
            }
            "sPre" => {
                let s1 = self.cv(child(Some(el), "sub"))?;
                let s2 = self.cv(child(Some(el), "sup"))?;
                let e = self.cv(child(Some(el), "e"))?;
                Ok(format!("{{}}_{{{}}}^{{{}}}{{{}}}", s1, s2, e))
            }
            "rad" => {
                let d = child(Some(el), "deg");
                let ds = match d {
                    Some(_) => self.conv(d)?,
                    None => String::new(),
                };
                if !strip(&ds).is_empty() {
                    let e = self.cv(child(Some(el), "e"))?;
                    Ok(format!("\\sqrt[{}]{{{}}}", ds, e))
                } else {
                    Ok(format!("\\sqrt{{{}}}", self.cv(child(Some(el), "e"))?))
                }
            }
            "nary" => {
                let ch = pr_val(el, "naryPr", "chr", "\u{222b}");
                let op = lookup(NARY, ch).unwrap_or(ch);
                let mut s = op.to_string();
                let (sub, sup) = (child(Some(el), "sub"), child(Some(el), "sup"));
                if sub.is_some() && !strip(&self.conv(sub)?).is_empty() {
                    s.push_str(&format!("_{{{}}}", self.conv(sub)?));
                }
                if sup.is_some() && !strip(&self.conv(sup)?).is_empty() {
                    s.push_str(&format!("^{{{}}}", self.conv(sup)?));
                }
                let e = self.cv(child(Some(el), "e"))?;
                Ok(format!("{} {}", s, e))
            }
            "d" => {
                let beg = pr_val(el, "dPr", "begChr", "(");
                let end = pr_val(el, "dPr", "endChr", ")");
                let sep = pr_val(el, "dPr", "sepChr", ",");
                let es: Vec<N> = elems(Some(el)).into_iter().filter(|c| ln(*c) == "e").collect();
                if self.mathparen && beg == "(" && end == ")" && es.len() == 1 {
                    let mut kids: Vec<N> = Vec::new();
                    for c in elems(Some(es[0])) {
                        if ln(c) != "ctrlPr" && !strip(&self.conv(Some(c))?).is_empty() {
                            kids.push(c);
                        }
                    }
                    if kids.len() == 1 && nobar(Some(kids[0])) {
                        let a = self.cv(child(Some(kids[0]), "num"))?;
                        let b = self.cv(child(Some(kids[0]), "den"))?;
                        return Ok(format!("\\binom{{{}}}{{{}}}", a, b));
                    }
                }
                let mut parts: Vec<String> = Vec::new();
                for c in &es {
                    parts.push(self.conv(Some(*c))?);
                }
                let inner = parts.join(sep);
                if self.mathparen && matches!((beg, end), ("(", ")") | ("[", "]") | ("|", "|")) && es.len() == 1 && !tall(&inner) {
                    return Ok(format!("{}{}{}", beg, strip(&inner), end));
                }
                let b = |x: &str| -> String {
                    match x {
                        "{" => "\\{".into(),
                        "}" => "\\}".into(),
                        "" => ".".into(),
                        "|" => "|".into(),
                        "\u{2016}" => "\\|".into(),
                        "\u{27e8}" => "\\langle".into(),
                        "\u{27e9}" => "\\rangle".into(),
                        o => o.to_string(),
                    }
                };
                Ok(format!("\\left{} {} \\right{}", b(beg), inner, b(end)))
            }
            "func" => {
                if self.mathfn {
                    let a = strip(&self.cv(child(Some(el), "e"))?).to_string();
                    let f = strip(&self.cv(child(Some(el), "fName"))?).to_string();
                    Ok(format!("{} {}", f, a))
                } else {
                    let f = self.cv(child(Some(el), "fName"))?;
                    let e = self.cv(child(Some(el), "e"))?;
                    Ok(format!("{}{{{}}}", f, e))
                }
            }
            "acc" => {
                let ch = pr_val(el, "accPr", "chr", "\u{302}");
                let a = lookup(ACC, ch).unwrap_or("\\hat");
                Ok(format!("{}{{{}}}", a, self.cv(child(Some(el), "e"))?))
            }
            "bar" => {
                let pos = pr_val(el, "barPr", "pos", "top");
                let e = self.cv(child(Some(el), "e"))?;
                Ok(if pos == "top" { format!("\\overline{{{}}}", e) } else { format!("\\underline{{{}}}", e) })
            }
            "limLow" | "limUpp" => {
                let e = self.cv(child(Some(el), "e"))?;
                let lim = self.cv(child(Some(el), "lim"))?;
                Ok(if n == "limLow" { format!("{}_{{{}}}", e, lim) } else { format!("{}^{{{}}}", e, lim) })
            }
            "groupChr" => Ok(format!("\\underbrace{{{}}}", self.cv(child(Some(el), "e"))?)),
            "m" => {
                let mut rows: Vec<String> = Vec::new();
                for mr in elems(Some(el)) {
                    if ln(mr) == "mr" {
                        let mut cells: Vec<String> = Vec::new();
                        for e in elems(Some(mr)) {
                            if ln(e) == "e" {
                                cells.push(self.conv(Some(e))?);
                            }
                        }
                        rows.push(cells.join(" & "));
                    }
                }
                Ok(format!("\\begin{{matrix}} {} \\end{{matrix}}", rows.join(" \\\\ ")))
            }
            "eqArr" => {
                let mut rows: Vec<String> = Vec::new();
                for e in elems(Some(el)) {
                    if ln(e) == "e" {
                        rows.push(self.conv(Some(e))?);
                    }
                }
                Ok(format!("\\begin{{aligned}} {} \\end{{aligned}}", rows.join(" \\\\ ")))
            }
            "box" | "borderBox" | "phant" => match child(Some(el), "e") {
                Some(e) => self.conv(Some(e)),
                None => Ok(String::new()),
            },
            _ => {
                if n.ends_with("Pr") || n == "ctrlPr" {
                    return Ok(String::new());
                }
                self.join(el)
            }
        }
    }
}

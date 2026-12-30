// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
// “본 제품은 한글과컴퓨터의 ᄒᆞᆫ글 문서 파일(.hwp) 공개 문서를 참고하여 개발하였습니다.”
use crate::bail;
use crate::util::{is_space, R};

const GREEK: [&str; 24] = ["alpha", "beta", "gamma", "delta", "epsilon", "zeta", "eta", "theta", "iota", "kappa", "lambda", "mu", "nu", "xi", "omicron", "pi", "rho", "sigma", "tau", "upsilon", "phi", "chi", "psi", "omega"];
const UPPER_SAME: [&str; 12] = ["alpha", "beta", "epsilon", "zeta", "eta", "iota", "kappa", "mu", "nu", "omicron", "rho", "tau"];
fn sym_get(k: &str) -> Option<&'static str> {
    Some(match k {
        "times" => r"\times", "cdot" => r"\cdot", "div" => r"\div", "pm" => r"\pm", "mp" => r"\mp", "+-" => r"\pm", "-+" => r"\mp",
        "leq" => r"\leq", "le" => r"\leq", "geq" => r"\geq", "ge" => r"\geq", "neq" => r"\neq", "ne" => r"\neq", "!=" => r"\neq",
        "<=" => r"\leq", ">=" => r"\geq", "approx" => r"\approx", "sim" => r"\sim", "simeq" => r"\simeq", "equiv" => r"\equiv",
        "cong" => r"\cong", "propto" => r"\propto", "inf" => r"\infty", "infinity" => r"\infty", "infty" => r"\infty",
        "partial" => r"\partial", "nabla" => r"\nabla", "deg" => r"^{\circ}", "angle" => r"\angle", "therefore" => r"\therefore",
        "because" => r"\because", "in" => r"\in", "notin" => r"\notin", "subset" => r"\subset", "supset" => r"\supset",
        "subseteq" => r"\subseteq", "supseteq" => r"\supseteq", "cup" => r"\cup", "cap" => r"\cap", "emptyset" => r"\emptyset",
        "forall" => r"\forall", "exist" => r"\exists", "exists" => r"\exists", "rarrow" => r"\rightarrow", "larrow" => r"\leftarrow",
        "->" => r"\rightarrow", "<-" => r"\leftarrow", "=>" => r"\Rightarrow", "<=>" => r"\Leftrightarrow",
        "lrarrow" => r"\leftrightarrow", "uparrow" => r"\uparrow", "downarrow" => r"\downarrow", "cdots" => r"\cdots",
        "ldots" => r"\ldots", "vdots" => r"\vdots", "ddots" => r"\ddots", "prime" => r"'", "hbar" => r"\hbar", "ell" => r"\ell",
        "circ" => r"\circ", "bullet" => r"\bullet", "star" => r"\star", "oplus" => r"\oplus", "otimes" => r"\otimes",
        "perp" => r"\perp", "vee" => r"\vee", "wedge" => r"\wedge", "neg" => r"\neg", "dagger" => r"\dagger", "triangle" => r"\triangle",
        "<<" => r"\ll", ">>" => r"\gg", "aleph" => r"\aleph", "le_" => r"\leq", "smallsum" => r"\sum", "sim_" => r"\sim",
        _ => return None,
    })
}
fn big_get(k: &str) -> Option<&'static str> {
    Some(match k {
        "sum" => r"\sum", "prod" => r"\prod", "coprod" => r"\coprod", "int" => r"\int", "oint" => r"\oint", "dint" => r"\iint",
        "tint" => r"\iiint", "odint" => r"\oiint", "lim" => r"\lim", "Lim" => r"\lim", "union" => r"\bigcup", "inter" => r"\bigcap",
        "bigcup" => r"\bigcup", "bigcap" => r"\bigcap", "max" => r"\max", "min" => r"\min", "sup" => r"\sup", "inf_" => r"\inf",
        _ => return None,
    })
}
fn is_func(k: &str) -> bool {
    matches!(k, "sin" | "cos" | "tan" | "cot" | "sec" | "csc" | "arcsin" | "arccos" | "arctan" | "sinh" | "cosh" | "tanh" | "log" | "ln" | "exp" | "det" | "gcd" | "mod" | "lg" | "Pr" | "arg" | "dim" | "ker" | "deg_")
}
fn accent_get(k: &str) -> Option<&'static str> {
    Some(match k {
        "hat" => r"\hat", "bar" => r"\overline", "vec" => r"\vec", "dot" => r"\dot", "ddot" => r"\ddot", "tilde" => r"\tilde",
        "acute" => r"\acute", "grave" => r"\grave", "check" => r"\check", "under" => r"\underline", "dyad" => r"\overleftrightarrow",
        "arch" => r"\overset{\frown}",
        _ => return None,
    })
}
fn matrix_get(k: &str) -> Option<&'static str> {
    Some(match k {
        "matrix" => "matrix", "pmatrix" => "pmatrix", "bmatrix" => "bmatrix", "dmatrix" => "vmatrix", "cases" => "cases", "pile" => "matrix",
        "lpile" => "matrix", "rpile" => "matrix", "eqalign" => "aligned",
        _ => return None,
    })
}
fn delim(d: &str) -> String {
    match d {
        "(" | ")" | "[" | "]" | "|" | "." => d.to_string(),
        "{" => r"\{".into(),
        "}" => r"\}".into(),
        "<" => r"\langle".into(),
        ">" => r"\rangle".into(),
        "lceil" => r"\lceil".into(),
        "rceil" => r"\rceil".into(),
        "lfloor" => r"\lfloor".into(),
        "rfloor" => r"\rfloor".into(),
        _ => d.to_string(),
    }
}

fn tokenize(src: &str) -> R<Vec<String>> {
    let cs: Vec<char> = src.chars().map(|c| if c == '`' || c == '~' { ' ' } else { c }).collect();
    let n = cs.len();
    let mut out = vec![];
    let mut i = 0;
    while i < n {
        let c = cs[i];
        if is_space(c) {
            i += 1;
            continue;
        }
        if c == '"' {
            if let Some(j) = cs[i + 1..].iter().position(|&x| x == '"') {
                out.push(cs[i..i + 1 + j + 1].iter().collect());
                i += j + 2;
                continue;
            }
        }
        if c.is_ascii_alphabetic() {
            let mut j = i;
            while j < n && cs[j].is_ascii_alphabetic() {
                j += 1;
            }
            out.push(cs[i..j].iter().collect());
            i = j;
            continue;
        }
        if c.is_ascii_digit() || (!c.is_ascii() && crate::unitab::is_nd(c)) {
            if !c.is_ascii() {
                bail!("eqn non-ascii digit");
            }
            let mut j = i;
            while j < n && cs[j].is_ascii_digit() {
                j += 1;
            }
            if j + 1 < n && cs[j] == '.' && cs[j + 1].is_ascii_digit() {
                j += 1;
                while j < n && cs[j].is_ascii_digit() {
                    j += 1;
                }
            }
            out.push(cs[i..j].iter().collect());
            i = j;
            continue;
        }
        let two: String = cs[i..(i + 2).min(n)].iter().collect();
        let three: String = cs[i..(i + 3).min(n)].iter().collect();
        if three == "<=>" {
            out.push(three);
            i += 3;
        } else if matches!(two.as_str(), "->" | "<-" | "=>" | "<=" | ">=" | "!=" | "+-" | "-+" | "<<" | ">>") {
            out.push(two);
            i += 2;
        } else {
            out.push(c.to_string());
            i += 1;
        }
    }
    Ok(out)
}

struct P {
    t: Vec<String>,
    i: usize,
    depth: usize,
}
fn lower(w: &str) -> String {
    if w.is_ascii() {
        w.to_ascii_lowercase()
    } else {
        w.to_string()
    }
}
impl P {
    fn peek(&self) -> Option<&str> {
        self.t.get(self.i).map(|x| x.as_str())
    }
    fn nxt(&mut self) -> Option<String> {
        let x = self.t.get(self.i).cloned();
        self.i += 1;
        x
    }
    fn enter(&mut self) -> R<()> {
        self.depth += 1;
        if self.depth > 300 {
            bail!("eqn depth");
        }
        Ok(())
    }
    fn seq(&mut self, stop: &[&str]) -> R<String> {
        self.enter()?;
        let mut items: Vec<String> = vec![];
        loop {
            let w = match self.peek() {
                Some(w) if !stop.contains(&w) => w.to_string(),
                _ => break,
            };
            let lw = lower(&w);
            if lw == "over" || lw == "atop" {
                self.nxt();
                let num = items.join(" ");
                let den = self.seq(stop)?;
                self.depth -= 1;
                let cmd = if lw == "over" { r"\frac" } else { r"\genfrac{}{}{0pt}{}" };
                return Ok(format!("{}{{{}}}{{{}}}", cmd, num, den));
            }
            let a = self.atom(true)?;
            items.push(a);
        }
        self.depth -= 1;
        Ok(items.into_iter().filter(|x| !x.is_empty()).collect::<Vec<_>>().join(" "))
    }
    fn group(&mut self) -> R<String> {
        self.enter()?;
        let r = if self.peek() == Some("{") {
            self.nxt();
            let s = self.seq(&["}"])?;
            if self.peek() == Some("}") {
                self.nxt();
            }
            s
        } else {
            self.atom(false)?
        };
        self.depth -= 1;
        Ok(r)
    }
    fn scripts(&mut self, mut base: String) -> R<String> {
        self.enter()?;
        loop {
            let p = self.peek().map(lower);
            let go = match &p {
                Some(x) => x == "^" || x == "_" || x == "sup" || x == "sub",
                None => false,
            };
            let raw_ok = matches!(self.peek(), Some("^") | Some("_"));
            let lw_ok = matches!(p.as_deref(), Some("sup") | Some("sub"));
            if !(go && (raw_ok || lw_ok)) {
                break;
            }
            let op = lower(&self.nxt().unwrap());
            let arg = self.group()?;
            base = format!("{}{}{{{}}}", base, if op == "^" || op == "sup" { "^" } else { "_" }, arg);
        }
        self.depth -= 1;
        Ok(base)
    }
    fn atom(&mut self, script: bool) -> R<String> {
        self.enter()?;
        let w = match self.nxt() {
            None => {
                self.depth -= 1;
                return Ok(String::new());
            }
            Some(w) => w,
        };
        let lw = lower(&w);
        let out: String;
        if w == "{" {
            let s = self.seq(&["}"])?;
            if self.peek() == Some("}") {
                self.nxt();
            }
            out = format!("{{{}}}", s);
        } else if w.starts_with('"') {
            out = format!(r"\text{{{}}}", w.trim_matches('"'));
        } else if lw == "sqrt" {
            out = format!(r"\sqrt{{{}}}", self.group()?);
        } else if lw == "root" {
            let n = self.group()?;
            if self.peek().map(lower).as_deref() == Some("of") {
                self.nxt();
            }
            out = format!(r"\sqrt[{}]{{{}}}", n, self.group()?);
        } else if big_get(&w).is_some() || matches!(lw.as_str(), "sum" | "prod" | "int" | "oint" | "lim" | "union" | "inter") {
            let mut o = match big_get(&w) {
                Some(x) => x.to_string(),
                None => match big_get(&lw) {
                    Some(x) => x.to_string(),
                    None => format!("\\{}", lw),
                },
            };
            if self.peek().map(lower).as_deref() == Some("from") {
                self.nxt();
                o += &format!("_{{{}}}", self.group()?);
            }
            if self.peek().map(lower).as_deref() == Some("to") {
                self.nxt();
                o += &format!("^{{{}}}", self.group()?);
            }
            out = o;
        } else if lw == "left" {
            let d = self.nxt().unwrap_or_else(|| ".".into());
            let body = self.seq(&["RIGHT", "right"])?;
            let mut r = ".".to_string();
            if self.peek().map(lower).as_deref() == Some("right") {
                self.nxt();
                r = self.nxt().unwrap_or_else(|| ".".into());
            }
            out = format!(r"\left{} {} \right{}", delim(&d), body, delim(&r));
        } else if let Some(env) = matrix_get(&lw) {
            let body = if self.peek() == Some("{") { self.group()? } else { String::new() };
            let body = body.replace('#', r" \\ ");
            out = format!(r"\begin{{{}}} {} \end{{{}}}", env, body, env);
        } else if let Some(a) = accent_get(&lw) {
            out = format!("{}{{{}}}", a, self.group()?);
        } else if matches!(lw.as_str(), "rm" | "it" | "bold" | "bf") {
            let arg = self.group()?;
            out = match lw.as_str() {
                "rm" => format!(r"\mathrm{{{}}}", arg),
                "it" => format!(r"\mathit{{{}}}", arg),
                _ => format!(r"\mathbf{{{}}}", arg),
            };
        } else if GREEK.contains(&lw.as_str()) {
            let c0 = w.chars().next().unwrap();
            let rest: String = w.chars().skip(1).collect();
            let mut o = if crate::pyuni::islower(c0) { format!("\\{}", w) } else { format!("\\{}{}", c0, rest.to_ascii_lowercase()) };
            let isupper = w.chars().any(|c| crate::pyuni::isupper(c)) && !w.chars().any(|c| crate::pyuni::islower(c));
            if isupper && UPPER_SAME.contains(&lw.as_str()) | matches!(lw.as_str(), "chi") {
                o = c0.to_string();
            } else if isupper {
                o = format!("\\{}{}", c0, rest.to_ascii_lowercase());
            }
            out = o;
        } else if sym_get(&w).is_some() || sym_get(&lw).is_some() {
            out = sym_get(&w).or_else(|| sym_get(&lw)).unwrap().to_string();
        } else if is_func(&lw) {
            out = format!("\\{}", lw);
        } else if w == "#" {
            out = r"\\".to_string();
        } else if w == "&" {
            out = "&".to_string();
        } else if w == "{" || w == "}" {
            out = String::new();
        } else if w == "%" || w == "$" {
            out = format!("\\{}", w);
        } else {
            out = w.clone();
        }
        let r = if script { self.scripts(out)? } else { out };
        self.depth -= 1;
        Ok(r)
    }
}

pub fn hwp_eqn_to_latex(script: &str) -> R<String> {
    let st = crate::util::strip(script);
    if st.is_empty() {
        return Ok(String::new());
    }
    let mut p = P { t: tokenize(st)?, i: 0, depth: 0 };
    let mut out: Vec<String> = vec![];
    while p.peek().is_some() {
        out.push(p.seq(&["}"])?);
        if p.peek() == Some("}") {
            p.nxt();
        }
    }
    let j = out.join(" ");
    let mut r = String::with_capacity(j.len());
    let mut inws = false;
    for c in j.chars() {
        if is_space(c) {
            if !inws {
                r.push(' ');
            }
            inws = true;
        } else {
            inws = false;
            r.push(c);
        }
    }
    Ok(crate::util::strip(&r).to_string())
}

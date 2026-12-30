// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use super::biff::*;
use crate::bail;
use crate::util::*;
use crate::xlsx::fmt::{fmt_g, quantize_half_up};
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

#[derive(Clone, Debug)]
pub enum Node {
    Exp(u16, u16),
    Op(u8, Box<Node>, Box<Node>),
    Range(Box<Node>, Box<Node>),
    Un(u8, Box<Node>),
    Miss,
    Str(String),
    Err(u8),
    Bool(bool),
    Num(f64),
    Func(u16, Vec<Node>),
    Ref { ix: Option<u16>, row: u16, col: u16, rrel: bool, crel: bool, n: bool },
    Area { ix: Option<u16>, r0: u16, c0: u16, r1: u16, c1: u16, r0rel: bool, c0rel: bool, r1rel: bool, c1rel: bool, n: bool },
    Name,
}

fn fixed_arity(fid: u16) -> Option<usize> {
    Some(match fid {
        2 | 3 | 15 | 16 | 17 | 18 | 20 | 21 | 22 | 23 | 24 | 25 | 26 | 32 | 33 | 38 | 67 | 68 | 69 | 76 | 77 | 98 | 99 | 111 | 112 | 113 | 114 | 118 | 121 | 126 | 127 | 128 | 129 | 130 | 131 | 190 | 198 | 347 | 105 | 184 | 342 | 343 => 1,
        10 | 19 | 34 | 35 => 0,
        27 | 30 | 39 | 97 | 117 | 212 | 213 | 337 | 346 | 48 => 2,
        31 | 65 => 3,
        119 => 4,
        _ => return None,
    })
}

pub fn parse_tree(r: &[u8]) -> R<Node> {
    let mut st: Vec<Node> = Vec::new();
    let (mut i, n) = (0usize, r.len());
    macro_rules! pop {
        () => {
            match st.pop() {
                Some(x) => x,
                None => bail!("bad rgce"),
            }
        };
    }
    while i < n {
        let t = r[i];
        if t == 0x01 || t == 0x02 {
            if !st.is_empty() || i + 5 != n {
                bail!("ptgExp / ptgTbl inside expression");
            }
            st.push(Node::Exp(u16at(r, i + 1)?, u16at(r, i + 3)?));
            i += 5;
        } else if t == 0x03 || (0x04..=0x0E).contains(&t) {
            let b = pop!();
            let a = pop!();
            st.push(Node::Op(t, Box::new(a), Box::new(b)));
            i += 1;
        } else if t == 0x0F || t == 0x10 {
            bail!("intersection / union");
        } else if t == 0x11 {
            let b = pop!();
            let a = pop!();
            st.push(Node::Range(Box::new(a), Box::new(b)));
            i += 1;
        } else if t == 0x12 || t == 0x13 || t == 0x14 {
            let a = pop!();
            st.push(Node::Un(t, Box::new(a)));
            i += 1;
        } else if t == 0x15 {
            i += 1;
        } else if t == 0x16 {
            st.push(Node::Miss);
            i += 1;
        } else if t == 0x17 {
            let cch = u8at(r, i + 1)? as usize;
            let fl = u8at(r, i + 2)?;
            if fl & 1 != 0 {
                let a = (i + 3).min(r.len());
                let b = (i + 3 + 2 * cch).min(r.len());
                st.push(Node::Str(dec_u16le(&r[a..b])));
                i += 3 + 2 * cch;
            } else {
                let a = (i + 3).min(r.len());
                let b = (i + 3 + cch).min(r.len());
                st.push(Node::Str(r[a..b].iter().map(|&c| c as char).collect()));
                i += 3 + cch;
            }
        } else if t == 0x19 {
            let ty = u8at(r, i + 1)?;
            if ty & 4 != 0 {
                let nn = u16at(r, i + 2)? as usize;
                i += 4 + (nn + 1) * 2;
            } else if ty & 0x10 != 0 {
                let a = pop!();
                st.push(Node::Func(4, vec![a]));
                i += 4;
            } else {
                i += 4;
            }
        } else if t == 0x1C {
            st.push(Node::Err(u8at(r, i + 1)?));
            i += 2;
        } else if t == 0x1D {
            st.push(Node::Bool(u8at(r, i + 1)? != 0));
            i += 2;
        } else if t == 0x1E {
            st.push(Node::Num(u16at(r, i + 1)? as f64));
            i += 3;
        } else if t == 0x1F {
            st.push(Node::Num(f64at(r, i + 1)?));
            i += 9;
        } else if t >= 0x20 {
            let b = (t & 0x1F) | 0x20;
            match b {
                0x21 => {
                    let fid = u16at(r, i + 1)?;
                    let k = match fixed_arity(fid) {
                        Some(k) => k,
                        None => bail!(format!("function {}", fid)),
                    };
                    let mut args = Vec::new();
                    for _ in 0..k {
                        args.push(pop!());
                    }
                    args.reverse();
                    st.push(Node::Func(fid, args));
                    i += 3;
                }
                0x22 => {
                    let k = (u8at(r, i + 1)? & 0x7F) as usize;
                    let fid = u16at(r, i + 2)? & 0x7FFF;
                    let mut args = Vec::new();
                    for _ in 0..k {
                        args.push(pop!());
                    }
                    args.reverse();
                    st.push(Node::Func(fid, args));
                    i += 4;
                }
                0x23 => {
                    u16at(r, i + 1)?;
                    st.push(Node::Name);
                    i += 5;
                }
                0x24 | 0x2C => {
                    let (row, col) = (u16at(r, i + 1)?, u16at(r, i + 3)?);
                    st.push(Node::Ref { ix: None, row, col: col & 0xFF, rrel: col & 0x8000 != 0, crel: col & 0x4000 != 0, n: b == 0x2C });
                    i += 5;
                }
                0x25 | 0x2D => {
                    let (r0, r1, c0, c1) = (u16at(r, i + 1)?, u16at(r, i + 3)?, u16at(r, i + 5)?, u16at(r, i + 7)?);
                    st.push(Node::Area { ix: None, r0, c0: c0 & 0xFF, r1, c1: c1 & 0xFF, r0rel: c0 & 0x8000 != 0, c0rel: c0 & 0x4000 != 0, r1rel: c1 & 0x8000 != 0, c1rel: c1 & 0x4000 != 0, n: b == 0x2D });
                    i += 9;
                }
                0x3A => {
                    let ix = u16at(r, i + 1)?;
                    let (row, col) = (u16at(r, i + 3)?, u16at(r, i + 5)?);
                    st.push(Node::Ref { ix: Some(ix), row, col: col & 0xFF, rrel: col & 0x8000 != 0, crel: col & 0x4000 != 0, n: false });
                    i += 7;
                }
                0x3B => {
                    let ix = u16at(r, i + 1)?;
                    let (r0, r1, c0, c1) = (u16at(r, i + 3)?, u16at(r, i + 5)?, u16at(r, i + 7)?, u16at(r, i + 9)?);
                    st.push(Node::Area { ix: Some(ix), r0, c0: c0 & 0xFF, r1, c1: c1 & 0xFF, r0rel: c0 & 0x8000 != 0, c0rel: c0 & 0x4000 != 0, r1rel: c1 & 0x8000 != 0, c1rel: c1 & 0x4000 != 0, n: false });
                    i += 11;
                }
                0x2A | 0x3C => {
                    st.push(Node::Err(0x17));
                    i += if b == 0x2A { 5 } else { 7 };
                }
                0x2B | 0x3D => {
                    st.push(Node::Err(0x17));
                    i += if b == 0x2B { 9 } else { 11 };
                }
                0x29 => i += 3,
                0x26 | 0x27 | 0x28 => i += 7,
                _ => bail!("token"),
            }
        } else {
            bail!("token");
        }
    }
    if st.len() != 1 {
        bail!("stack");
    }
    Ok(st.pop().unwrap())
}

#[derive(Clone, Debug)]
pub enum Val {
    Blank,
    Num(f64),
    Str(Rc<str>),
    Bool(bool),
    Err(u8),
    Rng(usize, i64, i64, i64, i64),
}
fn err(code: u8) -> Val {
    Val::Err(match code {
        0x00 | 0x07 | 0x0F | 0x17 | 0x1D | 0x24 | 0x2A => code,
        _ => 0x0F,
    })
}
const E_VALUE: Val = Val::Err(0x0F);
const E_DIV0: Val = Val::Err(0x07);
const E_NUM: Val = Val::Err(0x24);

const E48: f64 = 1.0 / (16777216.0 * 16777216.0);
fn approx_equal(a: f64, b: f64) -> bool {
    if a == b {
        return true;
    }
    (a - b).abs() < a.abs() * E48
}
fn approx_value(x: f64) -> f64 {
    if x == 0.0 || !x.is_finite() {
        return x;
    }
    fmt_g(x, 15).parse::<f64>().unwrap()
}

fn num_text(x: f64) -> R<String> {
    if !x.is_finite() {
        bail!("nonfinite");
    }
    if x == x.trunc() && x.abs() < 1e15 {
        return Ok(format!("{}", x as i64));
    }
    let s = fmt_g(x, 15);
    if let Some((m, e)) = s.split_once('e') {
        let ex: i64 = e.parse().unwrap();
        if -11 < ex && ex < 0 {
            let neg = m.starts_with('-');
            let mm = m.trim_start_matches('-');
            let digits: String = mm.chars().filter(|c| *c != '.').collect();
            let int_len = mm.find('.').unwrap_or(mm.len()) as i64;
            let pos = int_len + ex;
            let mut o = String::new();
            if neg {
                o.push('-');
            }
            if pos <= 0 {
                o.push_str("0.");
                o.push_str(&"0".repeat((-pos) as usize));
                o.push_str(&digits);
            } else {
                o.push_str(&digits[..pos as usize]);
                if (pos as usize) < digits.len() {
                    o.push('.');
                    o.push_str(&digits[pos as usize..]);
                }
            }
            return Ok(o);
        }
        let sign = if ex < 0 { '-' } else { '+' };
        return Ok(format!("{}E{}{:02}", m, sign, ex.abs()));
    }
    Ok(s)
}

fn num_re(v: &str) -> R<Option<f64>> {
    if !v.is_ascii() {
        if !v.chars().any(|c| c.is_numeric()) {
            return Ok(None);
        }
        bail!("nonascii-num");
    }
    let t = v.trim_matches(is_space);
    let b = t.as_bytes();
    let mut i = 0;
    if i < b.len() && (b[i] == b'+' || b[i] == b'-') {
        i += 1;
    }
    let ds = i;
    while i < b.len() && b[i].is_ascii_digit() {
        i += 1;
    }
    let nd = i - ds;
    let mut ok = false;
    if nd > 0 {
        ok = true;
        if i < b.len() && b[i] == b'.' {
            i += 1;
            while i < b.len() && b[i].is_ascii_digit() {
                i += 1;
            }
        }
    } else if i < b.len() && b[i] == b'.' {
        i += 1;
        let fs = i;
        while i < b.len() && b[i].is_ascii_digit() {
            i += 1;
        }
        ok = i > fs;
    }
    if !ok {
        return Ok(None);
    }
    if i < b.len() && (b[i] == b'e' || b[i] == b'E') {
        let mut j = i + 1;
        if j < b.len() && (b[j] == b'+' || b[j] == b'-') {
            j += 1;
        }
        let es = j;
        while j < b.len() && b[j].is_ascii_digit() {
            j += 1;
        }
        if j > es {
            i = j;
        }
    }
    if i != b.len() {
        return Ok(None);
    }
    match t.parse::<f64>() {
        Ok(f) => Ok(Some(f)),
        Err(_) => bail!("float-parse"),
    }
}

pub struct Ev<'a> {
    md_only: bool,
    bk: &'a Book,
    memo: HashMap<(usize, i64, i64), Val>,
    busy: HashSet<(usize, i64, i64)>,
    used: HashMap<usize, (i64, i64)>,
    trees: HashMap<Vec<u8>, Rc<Node>>,
    depth: usize,
}

enum Crit {
    Same(f64),
    Num(u8, f64),
    Wild(bool, Vec<char>),
    Text(bool, String),
}
impl Crit {
    fn new(v: &Val) -> R<Crit> {
        let text = match v {
            Val::Num(x) => return Ok(Crit::Same(*x)),
            Val::Str(s) => s,
            _ => bail!("criterion"),
        };
        let (op, rest) = [("<>", 1u8), ("<=", 3), (">=", 5), ("=", 0), ("<", 2), (">", 4)]
            .iter()
            .find_map(|(p, k)| text.strip_prefix(p).map(|r| (*k, r)))
            .unwrap_or((0, &**text));
        if let Some(x) = num_re(rest)? {
            return Ok(Crit::Num(op, x));
        }
        if op >= 2 {
            bail!("text ordering criterion");
        }
        if rest.contains('~') {
            bail!("wildcard escape");
        }
        if rest.contains('*') || rest.contains('?') {
            if rest.chars().any(|c| !c.is_ascii() && (crate::pyuni::islower(c) || crate::pyuni::isupper(c))) {
                bail!("wildcard non-ascii case");
            }
            return Ok(Crit::Wild(op == 0, rest.chars().map(|c| c.to_ascii_lowercase()).collect()));
        }
        Ok(Crit::Text(op == 0, rest.to_lowercase()))
    }
    fn is(&self, v: &Val) -> R<bool> {
        Ok(match self {
            Crit::Same(x) => matches!(v, Val::Num(y) if y == x),
            Crit::Num(op, x) => match v {
                Val::Num(y) => match op {
                    0 => y == x,
                    1 => y != x,
                    2 => y < x,
                    3 => y <= x,
                    4 => y > x,
                    _ => y >= x,
                },
                _ => *op == 1,
            },
            Crit::Wild(eq, p) => {
                let hit = match v {
                    Val::Str(s) => {
                        if s.chars().count() > 2000 {
                            bail!("wildcard long text");
                        }
                        let t: Vec<char> = s.chars().map(|c| c.to_ascii_lowercase()).collect();
                        wild(p, &t) || (t.last() == Some(&'\n') && wild(p, &t[..t.len() - 1]))
                    }
                    _ => false,
                };
                hit == *eq
            }
            Crit::Text(eq, low) => {
                if *eq && low.is_empty() {
                    matches!(v, Val::Blank) || matches!(v, Val::Str(s) if s.is_empty())
                } else {
                    matches!(v, Val::Str(s) if s.to_lowercase() == *low) == *eq
                }
            }
        })
    }
}
fn wild(p: &[char], t: &[char]) -> bool {
    let (mut i, mut j, mut star, mut mark) = (0, 0, None, 0);
    while j < t.len() {
        if i < p.len() && p[i] == '*' {
            star = Some(i);
            mark = j;
            i += 1;
        } else if i < p.len() && (p[i] == '?' || p[i] == t[j]) {
            i += 1;
            j += 1;
        } else if let Some(st) = star {
            i = st + 1;
            mark += 1;
            j = mark;
        } else {
            return false;
        }
    }
    p[i..].iter().all(|c| *c == '*')
}

fn kahan(xs: &[f64]) -> f64 {
    let (mut s, mut comp) = (0.0f64, 0.0f64);
    for &x in xs {
        let t = s + x;
        if s.abs() >= x.abs() {
            comp += (s - t) + x;
        } else {
            comp += (x - t) + s;
        }
        s = t;
    }
    s + comp
}

type RV = R<Val>;

impl<'a> Ev<'a> {
    pub fn new(bk: &'a Book, md_only: bool) -> Ev<'a> {
        Ev { bk, md_only, memo: HashMap::new(), busy: HashSet::new(), used: HashMap::new(), trees: HashMap::new(), depth: 0 }
    }
    fn tree(&mut self, rg: &[u8]) -> R<Rc<Node>> {
        if let Some(t) = self.trees.get(rg) {
            return Ok(t.clone());
        }
        let t = Rc::new(parse_tree(rg)?);
        self.trees.insert(rg.to_vec(), t.clone());
        Ok(t)
    }
    fn used(&mut self, si: usize) -> (i64, i64) {
        if let Some(u) = self.used.get(&si) {
            return *u;
        }
        let sh = &self.bk.sheets[si];
        let mr = sh.cells.keys().map(|k| k.0 as i64).max().unwrap_or(0);
        let mc = sh.cells.keys().map(|k| k.1 as i64).max().unwrap_or(0);
        self.used.insert(si, (mr, mc));
        (mr, mc)
    }
    fn cell(&mut self, si: usize, r: i64, c: i64) -> RV {
        if r < 0 || c < 0 || r > 65535 || c > 65535 {
            return Ok(Val::Blank);
        }
        if let Some(v) = self.memo.get(&(si, r, c)) {
            return Ok(v.clone());
        }
        let sh = &self.bk.sheets[si];
        let cv = match sh.cells.get(&(r as u16, c as u16)) {
            None => return Ok(Val::Blank),
            Some(cv) => cv,
        };
        if sh.fcells.iter().any(|e| e.0 == (r as u16, c as u16)) {
            return self.formula_cell(si, r, c);
        }
        Ok(match &cv.k {
            XK::N(v) => Val::Num(*v),
            XK::S(s) => Val::Str(s.clone()),
            XK::B(b) => Val::Bool(*b),
            XK::E(e) => err(*e),
            XK::Z => Val::Blank,
        })
    }
    pub fn formula_cell(&mut self, si: usize, r: i64, c: i64) -> RV {
        let key = (si, r, c);
        if let Some(v) = self.memo.get(&key) {
            return Ok(v.clone());
        }
        if self.busy.contains(&key) {
            bail!("circular reference");
        }
        self.busy.insert(key);
        let res = (|| -> RV {
            let sh = &self.bk.sheets[si];
            let (_, rgce, cont) = match sh.fcells.iter().find(|e| e.0 == (r as u16, c as u16)) {
                Some(e) => e.1.clone(),
                None => bail!("no fcell"),
            };
            if cont {
                bail!("formula continues");
            }
            self.eval_rgce(si, r, c, &rgce)
        })();
        self.busy.remove(&key);
        let val = res?;
        self.memo.insert(key, val.clone());
        Ok(val)
    }
    fn eval_rgce(&mut self, si: usize, r: i64, c: i64, rgce: &[u8]) -> RV {
        let mut tree = self.tree(rgce)?;
        if let Node::Exp(er, ec) = &*tree {
            let sh = &self.bk.sheets[si];
            let mut m = sh.shr.iter().find(|e| e.0 == (*er, *ec)).map(|e| e.1.clone());
            if m.is_none() {
                for (_, mm) in sh.shr.iter() {
                    if mm.0 <= *er && *er <= mm.1 && mm.2 <= *ec && *ec <= mm.3 && (mm.0 as i64) <= r && r <= mm.1 as i64 && (mm.2 as i64) <= c && c <= mm.3 as i64 {
                        m = Some(mm.clone());
                        break;
                    }
                }
            }
            let m = match m {
                Some(m) => m,
                None => {
                    if sh.arr.iter().any(|e| e.0 == (*er, *ec)) {
                        bail!("array formula");
                    }
                    bail!("shared formula master missing");
                }
            };
            tree = self.tree(&m.4)?;
            if let Node::Exp(..) = &*tree {
                bail!("nested ptgExp");
            }
        }
        let mut v = self.ev(&tree, si, r, c)?;
        if let Val::Rng(..) = v {
            v = self.scalar(v, r, c)?;
        }
        if let Val::Blank = v {
            v = Val::Num(0.0);
        }
        Ok(v)
    }
    fn scalar(&mut self, v: Val, r: i64, c: i64) -> RV {
        if let Val::Rng(s, r0, c0, r1, c1) = v {
            if r0 == r1 && c0 == c1 {
                return self.cell(s, r0, c0);
            }
            if r0 == r1 && c0 <= c && c <= c1 {
                return self.cell(s, r0, c);
            }
            if c0 == c1 && r0 <= r && r <= r1 {
                return self.cell(s, r, c0);
            }
            return Ok(E_VALUE);
        }
        Ok(v)
    }
    fn num(&self, v: &Val) -> R<Result<f64, Val>> {
        Ok(match v {
            Val::Blank => Ok(0.0),
            Val::Bool(b) => Ok(if *b { 1.0 } else { 0.0 }),
            Val::Num(x) => Ok(*x),
            Val::Err(_) => Err(v.clone()),
            Val::Str(s) => match num_re(s)? {
                Some(x) => Ok(x),
                None => bail!("text to number"),
            },
            Val::Rng(..) => bail!("operand"),
        })
    }
    fn text(&self, v: &Val) -> R<String> {
        Ok(match v {
            Val::Blank => String::new(),
            Val::Bool(b) => (if *b { "1" } else { "0" }).to_string(),
            Val::Num(x) => num_text(*x)?,
            Val::Str(s) => s.to_string(),
            _ => bail!("text-of"),
        })
    }
    fn ref_pos(&self, row: u16, col: u16, rrel: bool, crel: bool, n: bool, r: i64, c: i64) -> (i64, i64) {
        let (mut row, mut col) = (row as i64, col as i64);
        if n {
            if rrel {
                row = (r + if row >= 0x8000 { row - 0x10000 } else { row }) & 0xFFFF;
            }
            if crel {
                col = (c + if col >= 0x80 { col - 0x100 } else { col }) & 0xFF;
            }
        }
        (row, col)
    }
    fn sheet_of(&self, ix: Option<u16>, si: usize) -> R<usize> {
        let ix = match ix {
            None => return Ok(si),
            Some(i) => i as usize,
        };
        if ix >= self.bk.xti.len() {
            bail!("bad xti");
        }
        let (isup, a, b) = self.bk.xti[ix];
        if isup as usize >= self.bk.supbooks.len() || self.bk.supbooks[isup as usize] != 0x0401 || a != b || a < 0 || a as usize >= self.bk.sheets.len() {
            bail!("external / multi-sheet reference");
        }
        Ok(a as usize)
    }
    fn range_rows(&mut self, rg: &Val) -> R<Vec<Vec<Val>>> {
        let (s, r0, c0, r1, c1) = match rg {
            Val::Rng(s, a, b, c, d) => (*s, *a, *b, *c, *d),
            _ => bail!("range"),
        };
        let (mr, mc) = self.used(s);
        let r1 = if r1 >= 0xFFFF { r1.min(mr) } else { r1 };
        let c1 = if c1 >= 0xFF { c1.min(mc) } else { c1 };
        if (r1 - r0 + 1).max(0) * (c1 - c0 + 1).max(0) > 4_000_000 {
            bail!("range-huge");
        }
        let mut out = Vec::new();
        for rr in r0..=r1 {
            let mut row = Vec::new();
            for cc in c0..=c1 {
                row.push(self.cell(s, rr, cc)?);
            }
            out.push(row);
        }
        Ok(out)
    }
    fn flat(&mut self, args: &[Node], si: usize, r: i64, c: i64) -> R<Result<Vec<f64>, Val>> {
        let mut out = Vec::new();
        for a in args {
            let v = self.ev(a, si, r, c)?;
            if let Val::Rng(..) = v {
                let rows = self.range_rows(&v)?;
                let ncols = rows.iter().map(|x| x.len()).min().unwrap_or(0);
                for j in 0..ncols {
                    for row in &rows {
                        match &row[j] {
                            Val::Err(_) => return Ok(Err(row[j].clone())),
                            Val::Num(x) => out.push(*x),
                            _ => {}
                        }
                    }
                }
            } else {
                match &v {
                    Val::Err(_) => return Ok(Err(v)),
                    Val::Blank => continue,
                    Val::Str(s) => match num_re(s)? {
                        Some(x) => out.push(x),
                        None => return Ok(Err(E_VALUE)),
                    },
                    Val::Bool(b) => out.push(if *b { 1.0 } else { 0.0 }),
                    Val::Num(x) => out.push(*x),
                    Val::Rng(..) => {}
                }
            }
        }
        Ok(Ok(out))
    }
    pub fn ev(&mut self, n: &Node, si: usize, r: i64, c: i64) -> RV {
        self.depth += 1;
        if self.depth > 48 {
            self.depth -= 1;
            bail!("depth");
        }
        let r_ = self.ev0(n, si, r, c);
        self.depth -= 1;
        r_
    }
    fn ev0(&mut self, n: &Node, si: usize, r: i64, c: i64) -> RV {
        Ok(match n {
            Node::Num(x) => Val::Num(*x),
            Node::Str(s) => Val::Str(Rc::from(s.as_str())),
            Node::Bool(b) => Val::Bool(*b),
            Node::Ref { ix, row, col, rrel, crel, n } => {
                let (rw, cl) = self.ref_pos(*row, *col, *rrel, *crel, *n, r, c);
                let s = self.sheet_of(*ix, si)?;
                Val::Rng(s, rw, cl, rw, cl)
            }
            Node::Area { ix, r0, c0, r1, c1, r0rel, c0rel, r1rel, c1rel, n } => {
                let (mut a0, mut b0, mut a1, mut b1) = (*r0 as i64, *c0 as i64, *r1 as i64, *c1 as i64);
                if *n {
                    if *r0rel {
                        a0 = (r + if a0 >= 0x8000 { a0 - 0x10000 } else { a0 }) & 0xFFFF;
                    }
                    if *r1rel {
                        a1 = (r + if a1 >= 0x8000 { a1 - 0x10000 } else { a1 }) & 0xFFFF;
                    }
                    if *c0rel {
                        b0 = (c + if b0 >= 0x80 { b0 - 0x100 } else { b0 }) & 0xFF;
                    }
                    if *c1rel {
                        b1 = (c + if b1 >= 0x80 { b1 - 0x100 } else { b1 }) & 0xFF;
                    }
                }
                let s = self.sheet_of(*ix, si)?;
                Val::Rng(s, a0.min(a1), b0.min(b1), a0.max(a1), b0.max(b1))
            }
            Node::Err(e) => err(*e),
            Node::Miss => Val::Blank,
            Node::Op(op, a, b) => return self.binop(*op, a, b, si, r, c),
            Node::Un(op, a) => {
                let v0 = self.ev(a, si, r, c)?;
                let v = self.scalar(v0, r, c)?;
                if let Val::Err(_) = v {
                    return Ok(v);
                }
                let x = match self.num(&v)? {
                    Ok(x) => x,
                    Err(e) => return Ok(e),
                };
                if *op == 0x14 {
                    Val::Num(x / 100.0)
                } else if *op == 0x13 {
                    Val::Num(-x)
                } else {
                    Val::Num(x)
                }
            }
            Node::Range(a, b) => {
                let av = self.ev(a, si, r, c)?;
                let bv = self.ev(b, si, r, c)?;
                match (av, bv) {
                    (Val::Rng(s, a0, b0, a1, b1), Val::Rng(s2, c0, d0, c1, d1)) if s == s2 => Val::Rng(s, a0.min(c0), b0.min(d0), a1.max(c1), b1.max(d1)),
                    _ => bail!("range operator"),
                }
            }
            Node::Func(fid, args) => return self.func(*fid, args, si, r, c),
            Node::Name | Node::Exp(..) => bail!("node"),
        })
    }
    fn binop(&mut self, op: u8, a: &Node, b: &Node, si: usize, r: i64, c: i64) -> RV {
        let av = self.ev(a, si, r, c)?;
        let a = self.scalar(av, r, c)?;
        let bv = self.ev(b, si, r, c)?;
        let b = self.scalar(bv, r, c)?;
        if let Val::Err(_) = a {
            return Ok(a);
        }
        if let Val::Err(_) = b {
            return Ok(b);
        }
        if op == 0x08 {
            return Ok(Val::Str(Rc::from((self.text(&a)? + &self.text(&b)?).as_str())));
        }
        if op >= 0x09 {
            return self.compare(op, &a, &b);
        }
        let x = match self.num(&a)? {
            Ok(x) => x,
            Err(e) => return Ok(e),
        };
        let y = match self.num(&b)? {
            Ok(y) => y,
            Err(e) => return Ok(e),
        };
        Ok(match op {
            0x03 => {
                if ((x < 0.0 && 0.0 < y) || (y < 0.0 && 0.0 < x)) && approx_equal(x, -y) {
                    Val::Num(0.0)
                } else {
                    Val::Num(x + y)
                }
            }
            0x04 => {
                if approx_equal(x, y) {
                    Val::Num(0.0)
                } else {
                    Val::Num(x - y)
                }
            }
            0x05 => Val::Num(x * y),
            0x06 => {
                if y != 0.0 {
                    Val::Num(x / y)
                } else {
                    E_DIV0
                }
            }
            0x07 => {
                if !x.is_finite() || !y.is_finite() {
                    bail!("pow-nonfinite");
                }
                if x == 0.0 && y == 0.0 {
                    E_NUM
                } else if x == 0.0 && y < 0.0 {
                    E_DIV0
                } else if x < 0.0 && y != y.trunc() {
                    E_NUM
                } else {
                    let p = x.powf(y);
                    if p.is_infinite() {
                        E_NUM
                    } else {
                        Val::Num(p)
                    }
                }
            }
            _ => bail!("operator"),
        })
    }
    fn compare(&self, op: u8, a: &Val, b: &Val) -> RV {
        let a2 = match (a, b) {
            (Val::Blank, Val::Str(_)) => Val::Str(Rc::from("")),
            (Val::Blank, _) => Val::Num(0.0),
            _ => a.clone(),
        };
        let b2 = match (&a2, b) {
            (Val::Str(_), Val::Blank) => Val::Str(Rc::from("")),
            (_, Val::Blank) => Val::Num(0.0),
            _ => b.clone(),
        };
        enum K {
            N(f64),
            S(String),
        }
        let key = |v: &Val| -> R<K> {
            Ok(match v {
                Val::Bool(x) => K::N(if *x { 1.0 } else { 0.0 }),
                Val::Num(x) => K::N(*x),
                Val::Str(s) => K::S(s.to_lowercase()),
                _ => bail!("cmpkey"),
            })
        };
        let (ka, kb) = (key(&a2)?, key(&b2)?);
        let cmp: i32 = match (&ka, &kb) {
            (K::N(x), K::N(y)) => {
                if !x.is_finite() || !y.is_finite() {
                    bail!("cmp-nonfinite");
                }
                if approx_equal(*x, *y) {
                    0
                } else if x > y {
                    1
                } else if x < y {
                    -1
                } else {
                    0
                }
            }
            (K::S(x), K::S(y)) => {
                if x > y {
                    1
                } else if x < y {
                    -1
                } else {
                    0
                }
            }
            (K::N(_), K::S(_)) => -1,
            (K::S(_), K::N(_)) => 1,
        };
        let t = match op {
            0x09 => cmp < 0,
            0x0A => cmp <= 0,
            0x0B => cmp == 0,
            0x0C => cmp >= 0,
            0x0D => cmp > 0,
            0x0E => cmp != 0,
            _ => bail!("cmp-op"),
        };
        Ok(Val::Num(if t { 1.0 } else { 0.0 }))
    }
    fn argv(&mut self, a: &Node, si: usize, r: i64, c: i64) -> RV {
        let v = self.ev(a, si, r, c)?;
        self.scalar(v, r, c)
    }
    fn func(&mut self, fid: u16, args: &[Node], si: usize, r: i64, c: i64) -> RV {
        match fid {
            4 | 5 | 6 | 7 => {
                let xs = match self.flat(args, si, r, c)? {
                    Ok(x) => x,
                    Err(e) => return Ok(e),
                };
                if xs.iter().any(|x| !x.is_finite()) {
                    bail!("agg-nonfinite");
                }
                Ok(match fid {
                    4 => Val::Num(kahan(&xs)),
                    5 => {
                        if xs.is_empty() {
                            E_DIV0
                        } else {
                            Val::Num(kahan(&xs) / xs.len() as f64)
                        }
                    }
                    6 => Val::Num(if xs.is_empty() { 0.0 } else { xs.iter().cloned().fold(f64::INFINITY, f64::min) }),
                    _ => Val::Num(if xs.is_empty() { 0.0 } else { xs.iter().cloned().fold(f64::NEG_INFINITY, f64::max) }),
                })
            }
            0 => {
                let mut n = 0u64;
                for a in args {
                    let v = self.ev(a, si, r, c)?;
                    match &v {
                        Val::Rng(..) => {
                            for row in self.range_rows(&v)? {
                                for x in row {
                                    if let Val::Num(_) = x {
                                        n += 1;
                                    }
                                }
                            }
                        }
                        Val::Num(_) => n += 1,
                        Val::Str(s) => {
                            if num_re(s)?.is_some() {
                                n += 1;
                            }
                        }
                        _ => {}
                    }
                }
                Ok(Val::Num(n as f64))
            }
            169 => {
                let mut n = 0u64;
                for a in args {
                    let v = self.ev(a, si, r, c)?;
                    match &v {
                        Val::Rng(..) => {
                            for row in self.range_rows(&v)? {
                                n += row.iter().filter(|x| !matches!(x, Val::Blank)).count() as u64;
                            }
                        }
                        Val::Blank => {}
                        _ => n += 1,
                    }
                }
                Ok(Val::Num(n as f64))
            }
            1 => {
                if args.len() < 2 || args.len() > 3 {
                    bail!("IF arity");
                }
                let cond = self.argv(&args[0], si, r, c)?;
                let t = match &cond {
                    Val::Err(_) => return Ok(cond),
                    Val::Str(_) => bail!("IF text condition"),
                    Val::Blank => false,
                    Val::Bool(b) => *b,
                    Val::Num(x) => *x != 0.0,
                    Val::Rng(..) => bail!("IF range"),
                };
                let v = if t {
                    self.ev(&args[1], si, r, c)?
                } else if args.len() == 3 {
                    self.ev(&args[2], si, r, c)?
                } else {
                    return Ok(Val::Bool(false));
                };
                let v = if let Val::Rng(..) = v { self.scalar(v, r, c)? } else { v };
                Ok(if let Val::Blank = v { Val::Num(0.0) } else { v })
            }
            27 => {
                let a0 = self.argv(&args[0], si, r, c)?;
                let x = match self.num(&a0)? {
                    Ok(x) => x,
                    Err(e) => return Ok(e),
                };
                let a1 = self.argv(&args[1], si, r, c)?;
                let d = match self.num(&a1)? {
                    Ok(x) => x,
                    Err(e) => return Ok(e),
                };
                if !d.is_finite() || !x.is_finite() || d.abs() > 1e9 {
                    bail!("round-nonfinite");
                }
                let d = d.trunc() as i64;
                if d >= 0 {
                    Ok(Val::Num(round_half_away(x, d)?))
                } else {
                    let m = 10.0f64.powi((-d) as i32);
                    if !m.is_finite() {
                        bail!("round-pow");
                    }
                    Ok(Val::Num(round_half_away(x / m, 0)? * m))
                }
            }
            34..=38 | 183 if !self.md_only => bail!(format!("unimpl {}", fid)),
            183 => {
                let xs = match self.flat(args, si, r, c)? {
                    Ok(x) => x,
                    Err(e) => return Ok(e),
                };
                if xs.iter().any(|x| !x.is_finite()) {
                    bail!("agg-nonfinite");
                }
                let mut p = 1.0f64;
                for x in xs {
                    p *= x;
                }
                if !p.is_finite() {
                    bail!("agg-nonfinite");
                }
                Ok(Val::Num(p))
            }
            34 => Ok(Val::Bool(true)),
            35 => Ok(Val::Bool(false)),
            36 | 37 => {
                let mut out: Vec<bool> = Vec::new();
                for a in args {
                    if let Node::Miss = a {
                        out.push(false);
                        continue;
                    }
                    let v = self.ev(a, si, r, c)?;
                    if let Val::Rng(..) = v {
                        for row in self.range_rows(&v)? {
                            for x in row {
                                match x {
                                    Val::Err(_) => return Ok(x),
                                    Val::Bool(b) => out.push(b),
                                    Val::Num(n) => out.push(n != 0.0),
                                    _ => {}
                                }
                            }
                        }
                    } else {
                        match v {
                            Val::Err(_) => return Ok(v),
                            Val::Blank => continue,
                            Val::Str(_) => return Ok(E_VALUE),
                            Val::Bool(b) => out.push(b),
                            Val::Num(n) => out.push(n != 0.0),
                            Val::Rng(..) => {}
                        }
                    }
                }
                if out.is_empty() {
                    return Ok(E_VALUE);
                }
                Ok(Val::Bool(if fid == 36 { out.iter().all(|x| *x) } else { out.iter().any(|x| *x) }))
            }
            38 => {
                let v = self.argv(&args[0], si, r, c)?;
                Ok(match v {
                    Val::Err(_) => v,
                    Val::Str(_) => E_VALUE,
                    Val::Blank => Val::Bool(true),
                    Val::Bool(b) => Val::Bool(!b),
                    Val::Num(n) => Val::Bool(n == 0.0),
                    Val::Rng(..) => bail!("NOT range"),
                })
            }
            345 | 346 => {
                let rg = self.ev(&args[0], si, r, c)?;
                if !matches!(rg, Val::Rng(..)) {
                    return Ok(E_VALUE);
                }
                let crit = self.argv(&args[1], si, r, c)?;
                if matches!(crit, Val::Err(_)) {
                    return Ok(crit);
                }
                let pred = Crit::new(&crit)?;
                if fid == 346 {
                    let mut n = 0u64;
                    for row in self.range_rows(&rg)? {
                        for x in row {
                            n += pred.is(&x)? as u64;
                        }
                    }
                    return Ok(Val::Num(n as f64));
                }
                let mut sr = rg.clone();
                if args.len() > 2 {
                    let v = self.ev(&args[2], si, r, c)?;
                    let (Val::Rng(s, r0, c0, _, _), Val::Rng(_, a0, b0, a1, b1)) = (&v, &rg) else { return Ok(E_VALUE) };
                    sr = Val::Rng(*s, *r0, *c0, r0 + (a1 - a0), c0 + (b1 - b0));
                }
                let a = self.range_rows(&rg)?;
                let b = self.range_rows(&sr)?;
                let mut tot = Vec::new();
                for (ra, rb) in a.iter().zip(&b) {
                    for (x, y) in ra.iter().zip(rb) {
                        if pred.is(x)? {
                            match y {
                                Val::Err(_) => return Ok(y.clone()),
                                Val::Num(n) => tot.push(*n),
                                _ => {}
                            }
                        }
                    }
                }
                Ok(Val::Num(kahan(&tot)))
            }
            347 => {
                let rg = self.ev(&args[0], si, r, c)?;
                if !matches!(rg, Val::Rng(..)) {
                    return Ok(E_VALUE);
                }
                let mut n = 0u64;
                for row in self.range_rows(&rg)? {
                    for x in row {
                        if matches!(&x, Val::Blank) || matches!(&x, Val::Str(s) if s.is_empty()) {
                            n += 1;
                        }
                    }
                }
                Ok(Val::Num(n as f64))
            }
            _ => {
                if PY_FUNCS.contains(&fid) {
                    bail!(format!("unimpl {}", fid));
                }
                if VOLATILE.contains(&fid) {
                    bail!(format!("volatile function {}", fid));
                }
                bail!(format!("function {}", fid))
            }
        }
    }
}

const PY_FUNCS: &[u16] = &[2, 3, 8, 9, 10, 12, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 29, 30, 31, 32, 33, 39, 64, 65, 67, 68, 69, 76, 77, 100, 101, 102, 112, 113, 115, 116, 117, 118, 120, 124, 126, 127, 128, 129, 130, 131, 190, 197, 198, 212, 213, 227, 228, 321, 325, 326, 336, 337, 342, 343, 345, 346, 347, 359];
const VOLATILE: [u16; 7] = [74, 221, 78, 148, 63, 141, 140];
const HARD: [u16; 24] = [74, 221, 78, 148, 63, 141, 140, 60, 61, 62, 49, 50, 51, 52, 83, 164, 165, 252, 255, 121, 163, 358, 14, 353];
pub fn is_soft(reason: &str) -> bool {
    if let Some(n) = reason.strip_prefix("function ") {
        return match n.parse::<u16>() {
            Ok(id) => !HARD.contains(&id),
            Err(_) => false,
        };
    }
    ["formula continues", "criterion", "text ordering criterion", "shared formula master missing"].iter().any(|p| reason.starts_with(p))
}

fn round_half_away(x: f64, d: i64) -> R<f64> {
    if !(d < 30) {
        bail!("round-exact");
    }
    let ax = approx_value(x.abs());
    let s = quantize_half_up(ax, d as usize)?;
    let res: f64 = s.parse().map_err(|_| Bail("float".into()))?;
    Ok(if x < 0.0 { -res } else { res })
}

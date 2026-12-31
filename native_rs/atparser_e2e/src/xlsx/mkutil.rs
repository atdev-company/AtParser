// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use crate::headtree::is_digit_py;
use crate::rxe::{is_alnum, is_digit_re, is_word};
use crate::structure::pylower::lower_full;
use crate::util::*;
use crate::tir::ir::{Ir, LId, NId, Val};
use crate::tir::sym::sym;
use crate::val::V;

macro_rules! rx {
    ($f:ident, $p:expr, $fl:expr) => {
        pub(crate) fn $f() -> &'static crate::rxe::Rx {
            static R: std::sync::OnceLock<crate::rxe::Rx> = std::sync::OnceLock::new();
            R.get_or_init(|| crate::rxe::Rx::new(&$p, $fl))
        }
    };
}
pub(crate) use rx;

pub fn n(s: &str) -> usize {
    s.chars().count()
}
pub fn split(s: &str) -> Vec<&str> {
    s.split(is_space).filter(|x| !x.is_empty()).collect()
}
pub fn collapse(s: &str) -> String {
    split(s).join(" ")
}
pub fn lower(s: &str) -> String {
    lower_full(s)
}
pub fn strip_c<'a>(s: &'a str, set: &str) -> &'a str {
    s.trim_matches(|c| set.contains(c))
}
pub fn rstrip_c<'a>(s: &'a str, set: &str) -> &'a str {
    s.trim_end_matches(|c| set.contains(c))
}
pub fn key(t: &str) -> String {
    lower(&t.chars().filter(|&c| is_alnum(c)).collect::<String>())
}
pub fn runs(t: &str, f: impl Fn(char) -> bool) -> Vec<&str> {
    t.split(|c| !f(c)).filter(|x| !x.is_empty()).collect()
}
pub fn letter_runs(t: &str) -> Vec<&str> {
    runs(t, |c| is_alnum(c) && !is_digit_re(c))
}
pub fn alnum_runs(t: &str) -> Vec<&str> {
    runs(t, is_alnum)
}
pub fn words(t: &str) -> std::collections::HashSet<String> {
    let l = lower(t);
    runs(&l, is_word).into_iter().filter(|x| n(x) >= 2).map(str::to_string).collect()
}
pub fn wide(c: char) -> bool {
    c as u32 > 0x2E80
}
pub fn has_wide(t: &str) -> bool {
    t.chars().any(wide)
}
pub fn wide_count(t: &str) -> usize {
    t.chars().filter(|&c| wide(c)).count()
}
pub fn digit0(s: &str) -> bool {
    s.chars().next().map_or(false, is_digit_py)
}
pub fn upper0(s: &str) -> bool {
    s.chars().next().map_or(false, char::is_uppercase)
}
pub fn is_upper(t: &str) -> bool {
    let mut cased = false;
    for c in t.chars() {
        if c.is_lowercase() || matches!(c, '\u{1c5}' | '\u{1c8}' | '\u{1cb}' | '\u{1f2}' | '\u{1f88}'..='\u{1f8f}' | '\u{1f98}'..='\u{1f9f}' | '\u{1fa8}'..='\u{1faf}' | '\u{1fbc}' | '\u{1fcc}' | '\u{1ffc}') {
            return false;
        }
        if c.is_uppercase() {
            cased = true;
        }
    }
    cased
}
pub fn first_char(s: &str) -> Option<char> {
    s.chars().next()
}
pub fn last_char(s: &str) -> Option<char> {
    s.chars().next_back()
}
pub fn capitalize(s: &str) -> String {
    let mut it = s.chars();
    match it.next() {
        None => String::new(),
        Some(c) => {
            let mut o: String = if c.is_uppercase() { c.to_string() } else { c.to_uppercase().collect() };
            o.push_str(&lower(it.as_str()));
            o
        }
    }
}
pub fn byte_at(s: &str, i: usize) -> usize {
    s.char_indices().nth(i).map_or(s.len(), |x| x.0)
}

pub fn pysum(it: impl Iterator<Item = f64>) -> f64 {
    let (mut s, mut c) = (0.0f64, 0.0f64);
    for x in it {
        let t = s + x;
        if s.abs() >= x.abs() {
            c += (s - t) + x;
        } else {
            c += (x - t) + s;
        }
        s = t;
    }
    if c != 0.0 && c.is_finite() {
        s += c;
    }
    s
}

#[derive(Clone, Copy, PartialEq)]
pub enum T {
    P,
    Table,
    Figure,
    Other,
}
pub struct Cell {
    pub c: Option<i64>,
    pub rs: i64,
    pub header: bool,
    pub kids: Vec<(bool, String)>,
}
impl Cell {
    pub fn joined(&self) -> String {
        self.kids.iter().filter(|k| k.0).map(|k| k.1.as_str()).collect::<Vec<_>>().join(" ")
    }
}
pub struct Blk {
    pub t: T,
    pub text: String,
    pub sheet_name: bool,
    pub sheet_card: bool,
    pub sheet_note: bool,
    pub textbox: bool,
    pub cap_of: Option<i64>,
    pub cap_id: Option<i64>,
    pub row0: Option<i64>,
    pub rows: Vec<Vec<Cell>>,
    pub v: V,
}

fn seq(v: &V) -> R<Vec<V>> {
    Ok(match v {
        V::List(l) => l.borrow().clone(),
        V::Tuple(t) => (**t).clone(),
        V::None => vec![],
        _ => return Err(Bail("sheet mark: sequence".into())),
    })
}
fn text_of(v: &V, k: &str) -> R<String> {
    Ok(match v.get(k) {
        None | Some(V::None) => String::new(),
        Some(V::Str(s)) => s.to_string(),
        Some(_) => return Err(Bail("sheet mark: text".into())),
    })
}
fn int_of(v: &V, k: &str) -> R<Option<i64>> {
    Ok(match v.get(k) {
        None | Some(V::None) => None,
        Some(V::Int(i)) => Some(i),
        Some(_) => return Err(Bail("sheet mark: number".into())),
    })
}
fn flag(v: &V, k: &str) -> bool {
    v.get(k).map_or(false, |x| x.truthy())
}
fn kind(v: &V) -> T {
    match v.str_of("t").as_deref() {
        Some("p") => T::P,
        Some("table") => T::Table,
        Some("figure") => T::Figure,
        _ => T::Other,
    }
}
pub fn blocks(v: &V) -> R<Vec<Blk>> {
    let V::List(_) = v else { return Err(Bail("sheet mark: blocks".into())) };
    let mut out = vec![];
    for b in seq(v)? {
        let V::Dict(_) = b else { return Err(Bail("sheet mark: block".into())) };
        let t = kind(&b);
        let mut rows = vec![];
        if t == T::Table {
            for r in seq(&b.get("rows").unwrap_or(V::None))? {
                let mut row = vec![];
                for c in seq(&r)? {
                    let V::Dict(_) = c else { return Err(Bail("sheet mark: cell".into())) };
                    let mut kids = vec![];
                    for k in seq(&c.get("kids").unwrap_or(V::None))? {
                        let V::Dict(_) = k else { return Err(Bail("sheet mark: kid".into())) };
                        kids.push((kind(&k) == T::P, text_of(&k, "text")?));
                    }
                    row.push(Cell { c: int_of(&c, "c")?, rs: int_of(&c, "rs")?.filter(|x| *x != 0).unwrap_or(1), header: flag(&c, "header"), kids });
                }
                rows.push(row);
            }
        }
        out.push(Blk {
            t,
            text: text_of(&b, "text")?,
            sheet_name: flag(&b, "sheet_name"),
            sheet_card: flag(&b, "sheet_card"),
            sheet_note: flag(&b, "sheet_note"),
            textbox: flag(&b, "textbox"),
            cap_of: int_of(&b, "cap_of")?,
            cap_id: int_of(&b, "cap_id")?,
            row0: int_of(&b, "row0")?,
            rows,
            v: b,
        });
    }
    Ok(out)
}
/// The same blocks read straight from the tree, without copying the tables out of it first. Only a paragraph keeps its
/// dict (`v`): the marks look at nothing else of a block, and a paragraph can only equal a paragraph.
/// Err for anything `blocks` would refuse or that is not a plain tree: the caller then copies and uses `blocks`.
pub fn blocks_ir(ir: &Ir, list: LId, mut dict_of: impl FnMut(&Val) -> R<V>) -> R<Vec<Blk>> {
    fn node(v: &Val) -> R<NId> {
        match v {
            Val::Node(n) => Ok(*n),
            _ => Err(Bail("sheet mark: not a dict".into())),
        }
    }
    fn seq<'a>(ir: &'a Ir, v: Option<&'a Val>) -> R<&'a [Val]> {
        Ok(match v {
            Some(Val::List(l)) => ir.list(*l),
            Some(Val::Tuple(t)) => t,
            None | Some(Val::None) => &[],
            _ => return Err(Bail("sheet mark: sequence".into())),
        })
    }
    let text_of = |n: NId| -> R<String> {
        Ok(match ir.get(n, sym("text")) {
            None | Some(Val::None) => String::new(),
            Some(Val::Str(s)) => s.to_string(),
            Some(_) => return Err(Bail("sheet mark: text".into())),
        })
    };
    let int_of = |n: NId, k| -> R<Option<i64>> {
        Ok(match ir.get(n, k) {
            None | Some(Val::None) => None,
            Some(Val::Int(i)) => Some(*i),
            Some(_) => return Err(Bail("sheet mark: number".into())),
        })
    };
    let flag = |n: NId, k| ir.get(n, k).is_some_and(|x| ir.truthy(x));
    let kind = |n: NId| match ir.get(n, sym("t")) {
        Some(Val::Str(s)) if &**s == "p" => T::P,
        Some(Val::Str(s)) if &**s == "table" => T::Table,
        Some(Val::Str(s)) if &**s == "figure" => T::Figure,
        _ => T::Other,
    };
    let (rows_k, kids_k, c_k, rs_k, header_k) = (sym("rows"), sym("kids"), sym("c"), sym("rs"), sym("header"));
    let (name_k, card_k, note_k, box_k) = (sym("sheet_name"), sym("sheet_card"), sym("sheet_note"), sym("textbox"));
    let (of_k, id_k, row0_k) = (sym("cap_of"), sym("cap_id"), sym("row0"));
    let mut out = Vec::with_capacity(ir.list(list).len());
    for x in ir.list(list) {
        let b = node(x)?;
        let t = kind(b);
        let mut rows = vec![];
        if t == T::Table {
            for r in seq(ir, ir.get(b, rows_k))? {
                let cells = seq(ir, Some(r))?;
                let mut row = Vec::with_capacity(cells.len());
                for c in cells {
                    let c = node(c)?;
                    let mut kids = vec![];
                    for k in seq(ir, ir.get(c, kids_k))? {
                        let k = node(k)?;
                        kids.push((kind(k) == T::P, text_of(k)?));
                    }
                    row.push(Cell { c: int_of(c, c_k)?, rs: int_of(c, rs_k)?.filter(|x| *x != 0).unwrap_or(1), header: flag(c, header_k), kids });
                }
                rows.push(row);
            }
        }
        out.push(Blk {
            t,
            text: text_of(b)?,
            sheet_name: flag(b, name_k),
            sheet_card: flag(b, card_k),
            sheet_note: flag(b, note_k),
            textbox: flag(b, box_k),
            cap_of: int_of(b, of_k)?,
            cap_id: int_of(b, id_k)?,
            row0: int_of(b, row0_k)?,
            rows,
            v: if t == T::P { dict_of(x)? } else { V::None },
        });
    }
    Ok(out)
}
pub fn veq(a: &V, b: &V) -> bool {
    match (a, b) {
        (V::None, V::None) => true,
        (V::Str(x), V::Str(y)) => x == y,
        (V::Bool(_) | V::Int(_) | V::Float(_), V::Bool(_) | V::Int(_) | V::Float(_)) => num(a) == num(b),
        (V::List(x), V::List(y)) => std::rc::Rc::ptr_eq(x, y) || (x.borrow().len() == y.borrow().len() && x.borrow().iter().zip(y.borrow().iter()).all(|(p, q)| veq(p, q))),
        (V::Tuple(x), V::Tuple(y)) => x.len() == y.len() && x.iter().zip(y.iter()).all(|(p, q)| veq(p, q)),
        (V::Dict(x), V::Dict(y)) => {
            std::rc::Rc::ptr_eq(x, y) || {
                let (x, y) = (x.borrow(), y.borrow());
                x.len() == y.len() && x.iter().all(|(k, p)| y.iter().find(|e| e.0 == *k).map_or(false, |e| veq(p, &e.1)))
            }
        }
        _ => false,
    }
}
fn num(v: &V) -> f64 {
    match v {
        V::Bool(b) => *b as i64 as f64,
        V::Int(i) => *i as f64,
        V::Float(f) => *f,
        _ => f64::NAN,
    }
}

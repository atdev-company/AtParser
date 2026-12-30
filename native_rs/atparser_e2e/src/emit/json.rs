// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use super::md::{canon_rows, gt, kids_of};
use super::R;
use crate::bail;
use crate::util::Bail;
use crate::val::{dict, list, s as vs, V};
use std::rc::Rc;

pub struct JEm {
    pub next_id: i64,
}
fn nid(e: &mut JEm) -> V {
    let i = e.next_id;
    e.next_id += 1;
    V::Int(i)
}
fn getd(b: &V, k: &str, d: V) -> V {
    b.get(k).unwrap_or(d)
}
fn py_or(a: Option<V>, b: V) -> V {
    match a {
        Some(v) if v.truthy() => v,
        _ => b,
    }
}
fn text_el(e: &mut JEm, b: &V, typ: V) -> R<V> {
    let st = match b.get("style") {
        Some(v) if v.truthy() => v,
        _ => dict(vec![]),
    };
    let id = nid(e);
    let mut items: Vec<(&'static str, V)> = vec![
        ("type", typ),
        ("id", id),
        ("page number", getd(b, "page", V::Int(1))),
        ("bounding box", getd(b, "bbox", V::None)),
        ("font", getd(&st, "font", vs(""))),
        ("font size", getd(&st, "size", V::Int(0))),
        ("text color", getd(&st, "color", vs("[0.0]"))),
        ("content", getd(b, "text", vs(""))),
    ];
    if st.get("bold").map_or(false, |v| v.truthy()) {
        items.push(("bold", V::Bool(true)));
    }
    if let Some(l) = b.get("links") {
        if l.truthy() {
            let mut o = vec![];
            let seq: Vec<V> = match &l {
                V::List(x) => x.borrow().clone(),
                V::Tuple(x) => x.as_ref().clone(),
                _ => bail!("links"),
            };
            for p in seq {
                let pr: Vec<V> = match &p {
                    V::List(x) => x.borrow().clone(),
                    V::Tuple(x) => x.as_ref().clone(),
                    _ => bail!("link-pair"),
                };
                if pr.len() != 2 {
                    bail!("link-pair");
                }
                o.push(dict(vec![("text", pr[0].clone()), ("uri", pr[1].clone())]));
            }
            items.push(("links", list(o)));
        }
    }
    Ok(dict(items))
}
fn gi(c: &V, k: &str, d: i64) -> R<i64> {
    match c.get(k) {
        None => Ok(d),
        Some(V::Int(i)) => Ok(i),
        Some(V::Bool(b)) => Ok(b as i64),
        _ => bail!("int"),
    }
}
fn table_el(e: &mut JEm, t0: &V) -> R<V> {
    let rows0 = t0.get("rows").ok_or_else(|| Bail("no-rows".into()))?;
    let rows = canon_rows(&rows0, false)?;
    let t = t0.with(vec![("rows", rows.clone())]);
    let rseq: Vec<V> = match &rows {
        V::List(x) => x.borrow().clone(),
        _ => bail!("rows"),
    };
    let mut jrows: Vec<V> = vec![];
    let mut ncols = 0i64;
    for (ri, row) in rseq.iter().enumerate() {
        let cells: Vec<V> = match row {
            V::List(x) => x.borrow().clone(),
            _ => bail!("row"),
        };
        let mut jcells: Vec<V> = vec![];
        for c in &cells {
            let cc = match c.get("c") {
                Some(V::Int(i)) => i,
                _ => bail!("cell-c"),
            };
            ncols = ncols.max(cc + gi(c, "cs", 1)?);
            let id = nid(e);
            let rn = match c.get("r") {
                Some(V::Int(i)) => i,
                _ => bail!("cell-r"),
            };
            let kids = {
                let mut ks: Vec<V> = vec![];
                for k in kids_of(c)? {
                    ks.extend(block_json(e, &k)?);
                }
                list(ks)
            };
            jcells.push(dict(vec![
                ("type", vs("table cell")),
                ("id", id),
                ("page number", getd(&t, "page", V::Int(1))),
                ("bounding box", getd(c, "bbox", V::None)),
                ("row number", V::Int(rn + 1)),
                ("column number", V::Int(cc + 1)),
                ("row span", getd(c, "rs", V::Int(1))),
                ("column span", getd(c, "cs", V::Int(1))),
                ("is_header", V::Bool(c.get("header").map_or(false, |v| v.truthy()))),
                ("kids", kids),
            ]));
        }
        let id = nid(e);
        jrows.push(dict(vec![("type", vs("table row")), ("row number", V::Int(ri as i64 + 1)), ("id", id), ("cells", list(jcells))]));
    }
    let id = nid(e);
    let nc = py_or(t.get("ncols"), V::Int(ncols));
    Ok(dict(vec![
        ("type", vs("table")),
        ("id", id),
        ("page number", getd(&t, "page", V::Int(1))),
        ("bounding box", getd(&t, "bbox", V::None)),
        ("number of rows", V::Int(rseq.len() as i64)),
        ("number of columns", nc),
        ("table kind", getd(&t, "kind", vs("native"))),
        ("rows", list(jrows)),
    ]))
}
pub fn block_json(e: &mut JEm, b: &V) -> R<Vec<V>> {
    let t = gt(b)?;
    match &*t {
        "p" => {
            let role = b.get("role").unwrap_or_else(|| vs("paragraph"));
            let is = |x: &str| matches!(&role, V::Str(s) if &**s == x);
            if is("heading") {
                let el = text_el(e, b, vs("heading"))?;
                let lv = match b.get("level") {
                    Some(V::Int(i)) => i,
                    _ => bail!("level"),
                };
                el.set("heading level", V::Int(lv));
                el.set("level", vs(&format!("H{}", lv)));
                return Ok(vec![el]);
            }
            if b.get("list").map_or(false, |v| v.truthy()) {
                let el = text_el(e, b, vs("list item"))?;
                el.set("kids", list(vec![]));
                return Ok(vec![el]);
            }
            let ty = if is("title") { vs("heading") } else { role };
            Ok(vec![text_el(e, b, ty)?])
        }
        "table" => Ok(vec![table_el(e, b)?]),
        "figure" => {
            let id = nid(e);
            let mut items: Vec<(&'static str, V)> = vec![
                ("type", vs("image")),
                ("id", id),
                ("page number", getd(b, "page", V::Int(1))),
                ("bounding box", getd(b, "bbox", V::None)),
                ("image kind", getd(b, "kind", vs("image"))),
                ("content", getd(b, "alt", vs(""))),
            ];
            if let Some(s) = b.get("src") {
                if s.truthy() {
                    items.push(("source", s));
                }
            }
            let mut out = vec![dict(items)];
            if let Some(d) = b.get("data") {
                if d.truthy() {
                    let dd = d.copy();
                    dd.setdefault("page", getd(b, "page", V::Int(1)));
                    dd.setdefault("kind", vs("chart data"));
                    out.push(table_el(e, &dd)?);
                }
            }
            Ok(out)
        }
        "eq" => {
            let id = nid(e);
            let content = py_or(b.get("latex"), getd(b, "script", vs("")));
            Ok(vec![dict(vec![
                ("type", vs("formula")),
                ("id", id),
                ("page number", getd(b, "page", V::Int(1))),
                ("bounding box", getd(b, "bbox", V::None)),
                ("content", content),
            ])])
        }
        "box" => {
            let mut kids: Vec<V> = vec![];
            for k in kids_of(b)? {
                kids.extend(block_json(e, &k)?);
            }
            let id = nid(e);
            Ok(vec![dict(vec![
                ("type", vs("text block")),
                ("id", id),
                ("page number", getd(b, "page", V::Int(1))),
                ("bounding box", getd(b, "bbox", V::None)),
                ("kids", list(kids)),
            ])])
        }
        _ => Ok(vec![]),
    }
}
pub fn json_kids(blocks: &V, next_id: i64) -> R<(V, i64)> {
    let mut e = JEm { next_id };
    let mut kids = vec![];
    let bl: Vec<V> = match blocks {
        V::List(l) => l.borrow().clone(),
        _ => bail!("blocks"),
    };
    for b in &bl {
        if &*gt(b)? == "break" {
            continue;
        }
        kids.extend(block_json(&mut e, b)?);
    }
    Ok((list(kids), e.next_id))
}

fn nl(out: &mut String, lv: usize) {
    const SP: &str = "                                                                ";
    out.push('\n');
    if lv <= SP.len() {
        out.push_str(&SP[..lv]);
    } else {
        out.extend(std::iter::repeat(' ').take(lv));
    }
}
pub fn esc_str(out: &mut String, s: &str) {
    out.push('"');
    let mut from = 0;
    for (i, &c) in s.as_bytes().iter().enumerate() {
        if c >= 0x20 && c != b'"' && c != b'\\' {
            continue;
        }
        out.push_str(&s[from..i]);
        from = i + 1;
        match c {
            b'"' => out.push_str("\\\""),
            b'\\' => out.push_str("\\\\"),
            b'\n' => out.push_str("\\n"),
            b'\r' => out.push_str("\\r"),
            b'\t' => out.push_str("\\t"),
            8 => out.push_str("\\b"),
            12 => out.push_str("\\f"),
            _ => out.push_str(&format!("\\u{:04x}", c)),
        }
    }
    out.push_str(&s[from..]);
    out.push('"');
}
pub fn float_repr(f: f64) -> String {
    if f == 0.0 {
        return if f.is_sign_negative() { "-0.0".into() } else { "0.0".into() };
    }
    let s = format!("{:e}", f.abs());
    let (m, e) = s.split_once('e').unwrap();
    let exp: i32 = e.parse().unwrap();
    let digits: String = m.chars().filter(|c| *c != '.').collect();
    let nd = digits.len() as i32;
    let decpt = exp + 1;
    let mut o = String::new();
    if f < 0.0 {
        o.push('-');
    }
    if decpt <= -4 || decpt > 16 {
        o.push_str(&digits[..1]);
        if nd > 1 {
            o.push('.');
            o.push_str(&digits[1..]);
        }
        o.push('e');
        let x = decpt - 1;
        o.push(if x < 0 { '-' } else { '+' });
        o.push_str(&format!("{:02}", x.abs()));
    } else if decpt <= 0 {
        o.push_str("0.");
        for _ in 0..(-decpt) {
            o.push('0');
        }
        o.push_str(&digits);
    } else if decpt >= nd {
        o.push_str(&digits);
        for _ in 0..(decpt - nd) {
            o.push('0');
        }
        o.push_str(".0");
    } else {
        o.push_str(&digits[..decpt as usize]);
        o.push('.');
        o.push_str(&digits[decpt as usize..]);
    }
    o
}
fn round3(v: f64) -> f64 {
    format!("{:.3}", v).parse::<f64>().unwrap_or(v)
}
fn dump(o: &V, lv: usize, out: &mut String, jj: bool, top: bool) -> R<()> {
    match o {
        V::Dict(d) => {
            let d = d.borrow();
            let mut opened = false;
            for (k, v) in d.iter() {
                if jj && k.starts_with('_') && !(top && *k == "metadata") {
                    continue;
                }
                if !opened {
                    if jj {
                        out.push('{');
                    } else {
                        if d.is_empty() {
                            out.push_str("{}");
                            return Ok(());
                        }
                        out.push('{');
                    }
                    opened = true;
                    nl(out, lv + 1);
                } else {
                    out.push(',');
                    nl(out, lv + 1);
                }
                esc_str(out, k);
                out.push_str(": ");
                if jj && top && *k == "metadata" {
                    dump(v, lv + 1, out, false, false)?;
                } else {
                    dump(v, lv + 1, out, jj, false)?;
                }
            }
            if opened {
                nl(out, lv);
                out.push('}');
            } else {
                out.push_str("{}");
            }
        }
        V::List(_) | V::Tuple(_) => {
            let items: Vec<V> = match o {
                V::List(l) => l.borrow().clone(),
                V::Tuple(t) => t.as_ref().clone(),
                _ => unreachable!(),
            };
            if items.is_empty() {
                out.push_str("[]");
                return Ok(());
            }
            out.push('[');
            for (i, v) in items.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                nl(out, lv + 1);
                dump(v, lv + 1, out, jj, false)?;
            }
            nl(out, lv);
            out.push(']');
        }
        V::Str(s) => esc_str(out, s),
        V::None => out.push_str("null"),
        V::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
        V::Int(i) => out.push_str(&i.to_string()),
        V::Float(f) => {
            let v = if jj { round3(*f) } else { *f };
            if !v.is_finite() {
                bail!("nonfinite");
            }
            out.push_str(&float_repr(v));
        }
        V::Py(_) => bail!("py-object"),
    }
    Ok(())
}
pub fn dump_doc(doc: &V) -> R<String> {
    let mut out = String::new();
    dump(doc, 0, &mut out, true, true)?;
    Ok(out)
}
pub fn dump_plain(obj: &V) -> R<String> {
    let mut out = String::new();
    dump(obj, 0, &mut out, false, false)?;
    Ok(out)
}
#[allow(dead_code)]
fn _u(_: Rc<str>) {}

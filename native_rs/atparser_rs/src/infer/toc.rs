// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use super::*;
use pyo3::intern;
use pyo3::types::{PySet, PyTuple};

fn is_sep(c: char) -> bool {
    matches!(c, '.' | '\u{b7}' | '\u{2026}' | '_' | '-' | '\u{2013}') || is_space(c)
}

pub fn norm(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let cs: Vec<char> = s.chars().collect();
    let mut i = 0;
    while i < cs.len() {
        if is_space(cs[i]) {
            let mut j = i;
            let mut nl = false;
            while j < cs.len() && is_space(cs[j]) {
                nl |= cs[j] == '\n';
                j += 1;
            }
            if nl {
                out.push(' ');
            } else {
                for &c in &cs[i..j] {
                    out.push(c);
                }
            }
            i = j;
        } else {
            out.push(cs[i]);
            i += 1;
        }
    }
    crate::util::strip(&out).to_string()
}

pub fn tail(t: &str) -> Option<Option<i64>> {
    let c: Vec<char> = t.chars().collect();
    let n = c.len();
    if c.iter().any(|&x| x == '\n') {
        return None;
    }
    let mut p = n;
    while p > 0 && decimal(c[p - 1]).is_some() {
        p -= 1;
    }
    let d = n - p;
    if d == 0 || d > 3 {
        return Some(None);
    }
    let mut q = p;
    while q > 0 && is_sep(c[q - 1]) {
        q -= 1;
    }
    let lmin = std::cmp::max(4, q);
    if lmin > 120 || lmin >= p {
        return Some(None);
    }
    let k = p - lmin;
    if !(k >= 2 || (k == 1 && is_space(c[lmin]))) {
        return Some(None);
    }
    let mut v: i64 = 0;
    for &x in &c[p..] {
        v = v * 10 + decimal(x)? as i64;
    }
    Some(Some(v))
}

fn collect<'py>(py: Python<'py>, seq: &B<'py>, out: &mut Vec<B<'py>>, depth: usize) -> Option<()> {
    if depth > 60 {
        return None;
    }
    let l = exact_list(seq)?;
    let (kt, kkids, krows) = (intern!(py, "t"), intern!(py, "kids"), intern!(py, "rows"));
    for b in l.iter() {
        let d = exact_dict(&b)?;
        let t = exact_str(&dget(d, kt)??)?;
        match t.as_str() {
            "p" => out.push(b.clone()),
            "box" => collect(py, &dget(d, kkids)??, out, depth + 1)?,
            "table" => {
                let rows = dget(d, krows)??;
                for row in exact_list(&rows)?.iter() {
                    for c in exact_list(&row)?.iter() {
                        let cd = exact_dict(&c)?;
                        collect(py, &dget(cd, kkids)??, out, depth + 1)?;
                    }
                }
            }
            _ => {}
        }
    }
    Some(())
}

pub fn run(py: Python<'_>, args: &Bound<'_, PyTuple>) -> Option<Py<PyAny>> {
    if args.len() != 1 {
        return None;
    }
    let seq = args.get_item(0).ok()?;
    let mut flat = Vec::new();
    collect(py, &seq, &mut flat, 0)?;
    let (ktext, klist) = (intern!(py, "text"), intern!(py, "list"));
    let mut hit: Vec<Option<i64>> = Vec::with_capacity(flat.len());
    for b in &flat {
        let d = exact_dict(b)?;
        let txt = match dget(d, ktext)? {
            None => String::new(),
            Some(v) => exact_str(&v)?,
        };
        let t = norm(&txt);
        if t.is_empty() {
            hit.push(None);
            continue;
        }
        let li = match dget(d, klist)? {
            None => false,
            Some(v) => truthy(&v)?,
        };
        if li {
            hit.push(None);
            continue;
        }
        hit.push(tail(&t)?);
    }
    let mut i = 0;
    while i < hit.len() {
        if hit[i].is_some() {
            let mut j = i;
            while j < hit.len() && hit[j].is_some() {
                j += 1;
            }
            if j - i >= 4 {
                let mut ns: Vec<i64> = hit[i..j].iter().map(|x| x.unwrap()).collect();
                ns.sort();
                ns.dedup();
                if ns.len() >= 3 {
                    return None;
                }
            }
            i = j;
        } else {
            i += 1;
        }
    }
    Some(PySet::empty(py).ok()?.into_any().unbind())
}

// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use super::*;
use pyo3::intern;
use pyo3::types::PyTuple;

pub fn bullet(s: &str) -> Option<char> {
    let mut it = s.chars().skip_while(|&c| is_space(c));
    let c = it.next()?;
    if c == 'o' {
        return match it.next() {
            Some(n) if is_space(n) => Some('o'),
            _ => None,
        };
    }
    if is_bullet_char(c) {
        Some(c)
    } else {
        None
    }
}

pub fn run(py: Python<'_>, args: &Bound<'_, PyTuple>) -> Option<Py<PyAny>> {
    if args.len() != 1 {
        return None;
    }
    let seq = args.get_item(0).ok()?;
    let l = exact_list(&seq)?;
    let (kt, ktext, kpinfo, kleft) = (intern!(py, "t"), intern!(py, "text"), intern!(py, "pinfo"), intern!(py, "left"));
    let mut info: Vec<(char, i64, usize)> = Vec::new();
    for (i, b) in l.iter().enumerate() {
        let d = exact_dict(&b)?;
        let t = exact_str(&dget(d, kt)??)?;
        if t != "p" {
            continue;
        }
        let txt = match dget(d, ktext)? {
            None => String::new(),
            Some(v) => exact_str(&v)?,
        };
        let mk = match bullet(&txt) {
            Some(m) => m,
            None => continue,
        };
        let left = match dget(d, kpinfo)? {
            None => 0,
            Some(p) => {
                if !truthy(&p)? {
                    0
                } else {
                    let pd = exact_dict(&p)?;
                    match dget(pd, kleft)? {
                        None => 0,
                        Some(v) => {
                            if !v.is_exact_instance_of::<pyo3::types::PyInt>() {
                                return None;
                            }
                            v.extract::<i64>().ok()?
                        }
                    }
                }
            }
        };
        match info.iter_mut().find(|x| x.0 == mk) {
            None => info.push((mk, left, i)),
            Some(x) => {
                if left < x.1 {
                    x.1 = left
                }
            }
        }
    }
    info.sort_by(|a, b| (a.1, a.2).cmp(&(b.1, b.2)));
    let out = PyDict::new(py);
    for (r, x) in info.iter().enumerate() {
        out.set_item(x.0.to_string(), r as i64).ok()?;
    }
    Some(out.into_any().unbind())
}

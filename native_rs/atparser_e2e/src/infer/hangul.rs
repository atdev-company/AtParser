// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use super::*;
use pyo3::intern;
use pyo3::types::PyFloat;

struct St {
    n: u64,
    h: u64,
}

fn is_hangul(c: char) -> bool {
    matches!(c, '\u{ac00}'..='\u{d7a3}' | '\u{3131}'..='\u{318e}')
}

fn count(v: &B<'_>, st: &mut St) -> Option<()> {
    if v.is_none() {
        return Some(());
    }
    if v.is_exact_instance_of::<PyString>() {
        let sc = v.cast::<PyString>().ok()?.to_cow().ok()?; let s: &str = &sc;
        if s.is_empty() {
            return Some(());
        }
        for c in s.chars() {
            if is_alpha(c) {
                st.n += 1;
            }
            if is_hangul(c) {
                st.h += 1;
            }
        }
        return Some(());
    }
    if truthy(v)? {
        return None;
    }
    Some(())
}

fn walk(py: Python<'_>, bl: &B<'_>, st: &mut St, depth: usize) -> Option<()> {
    if depth > 60 {
        return None;
    }
    let l = exact_list(bl)?;
    let (kt, kkids, krows, ktext) = (intern!(py, "t"), intern!(py, "kids"), intern!(py, "rows"), intern!(py, "text"));
    for b in l.iter() {
        let d = exact_dict(&b)?;
        let t = dget(d, kt)?;
        let (is_box, is_table) = match &t {
            None => (false, false),
            Some(v) if v.is_none() => (false, false),
            Some(v) => {
                let s = exact_str(v)?;
                (s == "box", s == "table")
            }
        };
        if is_box {
            match dget(d, kkids)? {
                None => {}
                Some(k) => walk(py, &k, st, depth + 1)?,
            }
        } else if is_table {
            let rows = dget(d, krows)?;
            let rows_v = match rows {
                None => None,
                Some(r) => {
                    if truthy(&r)? {
                        Some(r)
                    } else {
                        None
                    }
                }
            };
            if let Some(r) = rows_v {
                let rl = exact_list(&r)?;
                for row in rl.iter() {
                    let rr = exact_list(&row)?;
                    for c in rr.iter() {
                        if let Some(cd) = exact_dict(&c) {
                            let kids = dget(cd, kkids)?;
                            let kv = match kids {
                                None => None,
                                Some(k) => {
                                    if truthy(&k)? {
                                        Some(k)
                                    } else {
                                        None
                                    }
                                }
                            };
                            match kv {
                                Some(k) => walk(py, &k, st, depth + 1)?,
                                None => {
                                    if let Some(tv) = dget(cd, ktext)? {
                                        count(&tv, st)?;
                                    }
                                    if st.n > 20000 {
                                    }
                                }
                            }
                        } else if !(c.is_none() || c.is_exact_instance_of::<PyString>() || c.is_exact_instance_of::<pyo3::types::PyInt>() || c.is_exact_instance_of::<PyList>()) {
                            return None;
                        }
                    }
                }
            }
        }
        if let Some(tv) = dget(d, ktext)? {
            count(&tv, st)?;
        }
        if st.n > 20000 {
            return Some(());
        }
    }
    Some(())
}

pub fn run(py: Python<'_>, args: &Bound<'_, pyo3::types::PyTuple>) -> Option<Py<PyAny>> {
    if args.len() != 1 {
        return None;
    }
    let blocks = args.get_item(0).ok()?;
    let mut st = St { n: 0, h: 0 };
    walk(py, &blocks, &mut st, 0)?;
    let r = if st.n > 0 { st.h as f64 / st.n as f64 } else { 0.0 };
    if st.n >= (1u64 << 52) {
        return None;
    }
    Some(PyFloat::new(py, r).into_any().unbind())
}

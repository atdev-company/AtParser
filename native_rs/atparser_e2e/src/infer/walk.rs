// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use super::*;
use pyo3::intern;
use pyo3::types::PyTuple;

fn walk_into<'py>(py: Python<'py>, bl: &B<'py>, out: &mut Vec<B<'py>>, depth: usize) -> Option<()> {
    if depth > 60 {
        return None;
    }
    let l = exact_list(bl)?;
    let (kkids, kblocks, kcells) = (intern!(py, "kids"), intern!(py, "blocks"), intern!(py, "cells"));
    for b in l.iter() {
        let d = exact_dict(&b)?;
        out.push(b.clone());
        for k in [kkids, kblocks] {
            if let Some(v) = dget(d, k)? {
                if v.is_instance_of::<PyList>() {
                    walk_into(py, &v, out, depth + 1)?;
                }
            }
        }
        if let Some(cells) = dget(d, kcells)? {
            if truthy(&cells)? {
                for c in exact_list(&cells)?.iter() {
                    if c.is_instance_of::<PyDict>() {
                        let cd = exact_dict(&c)?;
                        if let Some(kv) = dget(cd, kkids)? {
                            if kv.is_instance_of::<PyList>() {
                                walk_into(py, &kv, out, depth + 1)?;
                            }
                        }
                    }
                }
            }
        }
    }
    Some(())
}

pub fn run_walk(py: Python<'_>, args: &Bound<'_, PyTuple>) -> Option<Py<PyAny>> {
    if args.len() != 1 {
        return None;
    }
    let bl = args.get_item(0).ok()?;
    let mut out = Vec::new();
    walk_into(py, &bl, &mut out, 0)?;
    let l = PyList::new(py, out).ok()?;
    Some(l.call_method0("__iter__").ok()?.unbind())
}

fn prop<'py>(py: Python<'py>, bl: &B<'py>, page: &B<'py>, depth: usize) -> Option<()> {
    if depth > 60 {
        return None;
    }
    let l = exact_list(bl)?;
    let (kpage, kt, krows, kkids) = (intern!(py, "page"), intern!(py, "t"), intern!(py, "rows"), intern!(py, "kids"));
    let mut page = page.clone();
    for b in l.iter() {
        let d = exact_dict(&b)?;
        let cur = dget(d, kpage)?;
        match cur {
            Some(v) if !v.is_none() => {}
            _ => {
                d.set_item(kpage, &page).ok()?;
            }
        }
        page = d.get_item(kpage).ok()??;
        let t = exact_str(&dget(d, kt)??)?;
        if t == "table" {
            let rows = dget(d, krows)??;
            for row in exact_list(&rows)?.iter() {
                for c in exact_list(&row)?.iter() {
                    let cd = exact_dict(&c)?;
                    prop(py, &dget(cd, kkids)??, &page, depth + 1)?;
                }
            }
        } else if t == "box" {
            prop(py, &dget(d, kkids)??, &page, depth + 1)?;
        }
    }
    Some(())
}

pub fn run_prop(py: Python<'_>, args: &Bound<'_, PyTuple>) -> Option<Py<PyAny>> {
    if args.len() != 1 {
        return None;
    }
    let bl = args.get_item(0).ok()?;
    let one = 1i64.into_pyobject(py).ok()?.into_any();
    prop(py, &bl, &one, 0)?;
    Some(bl.unbind())
}

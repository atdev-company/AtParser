// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
pub mod api;
pub mod catpsc;
pub mod conv;
pub mod ext_f2b;
pub mod ext_f3;
pub mod e2e_circsent;
pub mod f5c_ab;
pub mod f5c_base;
pub mod f5c_circ;
pub mod f5c_cleanup;
pub mod f5c_rules;
pub mod fam_f1h;
pub mod fam_f2a;
pub mod fam_f2b;
pub mod fam_f3;
pub mod fam_f4;
pub mod fam_f4_data;
pub mod fam_f5a;
pub mod fam_f5b;
pub mod fam_f5b_b;
pub mod f7_infer;
pub mod p1_decl;
pub mod p1_layout;
pub mod p1_tabs;
pub mod p1_misc;
pub mod p1_guess;
pub mod p1_hwp;
pub mod p1_title;
pub mod p1_pats;
pub mod f7_prof;
pub mod f7_py;
pub mod fam_f6;
pub mod fam_tables;
pub mod hc;
pub mod ir;
pub mod rx;
pub mod rxdata;
pub mod sym;

use api::Cx;
use ir::*;
use pyo3::prelude::*;
use pyo3::types::{PyDict, PyTuple};
use std::cell::RefCell;
use std::collections::HashMap;

use crate::util::R;
pub type F = fn(&mut Cx, &[Val]) -> R<Val>;

fn registry() -> Vec<(&'static str, F)> {
    let mut v = vec![];
    v.extend_from_slice(fam_tables::FNS);
    v.extend_from_slice(f5c_cleanup::FNS);
    v.extend_from_slice(fam_f2a::FNS);
    v.extend_from_slice(fam_f2b::FNS);
    v.extend_from_slice(fam_f3::FNS);
    v.extend_from_slice(fam_f4::FNS);
    v.extend_from_slice(fam_f6::FNS);
    v.extend_from_slice(fam_f1h::FNS);
    v
}

#[derive(Default)]
struct Stat {
    ok: u64,
    bail: u64,
    panic: u64,
    reasons: HashMap<String, u64>,
    t: [f64; 3],
}
thread_local! {
    static STATS: RefCell<HashMap<String, Stat>> = RefCell::new(HashMap::new());
}

#[pyfunction]
pub fn tir_names() -> Vec<String> {
    registry().iter().map(|x| x.0.to_string()).collect()
}

#[pyfunction]
pub fn tir_stats(py: Python<'_>) -> PyResult<Py<PyDict>> {
    let d = PyDict::new(py);
    STATS.with(|s| -> PyResult<()> {
        for (k, v) in s.borrow().iter() {
            d.set_item(k, (v.ok, v.bail, v.panic, v.reasons.clone(), (v.t[0], v.t[1], v.t[2])))?;
        }
        Ok(())
    })?;
    Ok(d.unbind())
}
#[pyfunction]
pub fn tir_stage_times() -> Vec<(String, f64)> {
    fam_tables::STAGE.with(|s| s.borrow().iter().map(|e| (e.0.to_string(), e.1)).collect())
}
#[pyfunction]
pub fn tir_stats_reset() {
    STATS.with(|s| s.borrow_mut().clear());
}

#[pyfunction]
#[pyo3(signature = (name, args, hconv=None, fmt=None, gl=None, cfg=None))]
pub fn tir_call(py: Python<'_>, name: &str, args: &Bound<'_, PyTuple>, hconv: Option<Py<PyAny>>, fmt: Option<String>, gl: Option<(bool, bool, bool, bool, bool)>, cfg: Option<Py<PyAny>>) -> PyResult<Py<PyAny>> {
    let reg = registry();
    let f = match reg.iter().find(|x| x.0 == name) {
        Some(x) => x.1,
        None => return Ok(py.NotImplemented()),
    };
    let rec = |ok: bool, why: Option<String>, panic: bool| {
        STATS.with(|s| {
            let mut s = s.borrow_mut();
            let e = s.entry(name.to_string()).or_default();
            if panic {
                e.panic += 1;
            } else if ok {
                e.ok += 1;
            } else {
                e.bail += 1;
                if let Some(w) = why {
                    *e.reasons.entry(w).or_insert(0) += 1;
                }
            }
        })
    };
    let t0 = std::time::Instant::now();
    let mut cx = Cx { ir: Ir::new(), hc: hc::Hc::new(hconv, fmt) };
    cx.hc.cfg = cfg;
    if let Some((a, b, c, d, e)) = gl {
        cx.hc.ts24 = a;
        cx.hc.odtsep = b;
        cx.hc.ts = c;
        cx.hc.hm2 = d;
        cx.hc.co = e;
    }
    let mut vals = Vec::with_capacity(args.len());
    {
        let mut cv = conv::Conv::new(&mut cx.ir);
        for a in args.iter() {
            match cv.val(&a) {
                Ok(v) => vals.push(v),
                Err(e) => {
                    rec(false, Some(format!("envelope: {}", e.0)), false);
                    return Ok(py.NotImplemented());
                }
            }
        }
    }
    let t1 = std::time::Instant::now();
    let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| f(&mut cx, &vals)));
    let res = match r {
        Ok(Ok(v)) => v,
        Ok(Err(e)) => {
            rec(false, Some(e.0), false);
            return Ok(py.NotImplemented());
        }
        Err(_) => {
            rec(false, None, true);
            return Ok(py.NotImplemented());
        }
    };
    let t2 = std::time::Instant::now();
    cx.ir.flush(py)?;
    let out = cx.ir.to_py(py, &res)?;
    let t3 = std::time::Instant::now();
    STATS.with(|s| {
        let mut s = s.borrow_mut();
        let e = s.entry(name.to_string()).or_default();
        e.t[0] += (t1 - t0).as_secs_f64();
        e.t[1] += (t2 - t1).as_secs_f64();
        e.t[2] += (t3 - t2).as_secs_f64();
    });
    rec(true, None, false);
    Ok(out.unbind())
}

pub fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(tir_call, m)?)?;
    m.add_function(wrap_pyfunction!(tir_names, m)?)?;
    m.add_function(wrap_pyfunction!(tir_stats, m)?)?;
    m.add_function(wrap_pyfunction!(tir_stats_reset, m)?)?;
    m.add_function(wrap_pyfunction!(tir_stage_times, m)?)?;
    f7_prof::register(m)?;
    m.add_class::<f7_py::TirInfer>()?;
    m.add_function(wrap_pyfunction!(f7_py::tir_infer_wrap, m)?)?;
    m.add_function(wrap_pyfunction!(f7_py::tir_infer_stats, m)?)?;
    m.add_function(wrap_pyfunction!(f7_py::tir_infer_stages, m)?)?;
    m.add_function(wrap_pyfunction!(f7_py::tir_infer_stats_reset, m)?)?;
    Ok(())
}

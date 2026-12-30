// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use super::*;
use crate::tir::conv::Conv;
use crate::tir::hc::Hc;
use pyo3::prelude::*;
use pyo3::types::{PyDict, PyTuple};
use std::cell::RefCell;

thread_local! {
    static ACC: RefCell<Vec<(&'static str, f64)>> = RefCell::new(Vec::new());
    static LAST: RefCell<String> = RefCell::new(String::new());
}

#[pyfunction]
#[pyo3(signature = (path, flags, cfg=None, hconv=None, fmt=None))]
pub fn e2e_docx_front(py: Python<'_>, path: &str, flags: &Bound<'_, PyTuple>, cfg: Option<&Bound<'_, PyDict>>, hconv: Option<Py<PyAny>>, fmt: Option<String>) -> PyResult<Option<Py<PyAny>>> {
    let fl: Vec<bool> = flags.iter().map(|x| x.is_truthy().unwrap_or(false)).collect();
    let pf = PreFlags::from_bools(&fl);
    let data = match std::fs::read(path) {
        Ok(d) => Rc::new(d),
        Err(_) => {
            LAST.with(|l| *l.borrow_mut() = "io".into());
            return Ok(None);
        }
    };
    let mut cx = Cx { ir: Ir::new(), hc: Hc::new(hconv, fmt) };
    let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| -> R<(Front, Option<NId>)> {
        let ucfg = match cfg {
            Some(d) => match Conv::new(&mut cx.ir).val(d.as_any())? {
                Val::Node(n) => Some(n),
                _ => return bail_s("cfg"),
            },
            None => None,
        };
        let f = front(&mut cx, data, path, ucfg, &pf)?;
        Ok((f, ucfg))
    }));
    let f = match r {
        Ok(Ok((f, _))) => f,
        Ok(Err(e)) => {
            LAST.with(|l| *l.borrow_mut() = e.0);
            return Ok(None);
        }
        Err(_) => {
            LAST.with(|l| *l.borrow_mut() = "panic".into());
            return Ok(None);
        }
    };
    let ir = &mut cx.ir;
    let b = ir.to_py(py, &Val::List(f.blocks))?;
    let c = ir.to_py(py, &Val::Node(f.cfg))?;
    let m = ir.to_py(py, &Val::Node(f.meta))?;
    let cm = ir.to_py(py, &Val::List(f.comments))?;
    let wh = match f.page_wh {
        Some((w, h)) => (w, h).into_pyobject(py)?.into_any().unbind(),
        None => py.None(),
    };
    Ok(Some((b, c, m, f.n_pages, wh, cm).into_pyobject(py)?.into_any().unbind()))
}

#[pyfunction]
#[pyo3(signature = (path, flags, hconv=None, fmt=None, reps=1))]
pub fn e2e_docx_bench(path: &str, flags: &Bound<'_, PyTuple>, hconv: Option<Py<PyAny>>, fmt: Option<String>, reps: usize) -> PyResult<Vec<(String, f64)>> {
    let fl: Vec<bool> = flags.iter().map(|x| x.is_truthy().unwrap_or(false)).collect();
    let pf = PreFlags::from_bools(&fl);
    TM.with(|s| s.borrow_mut().clear());
    FM.with(|m| *m.borrow_mut() = (minflt(), Vec::new()));
    let mut tinf = 0.0;
    let mut temit = 0.0;
    let mut tread = 0.0;
    let mut mdlen = 0;
    for _ in 0..reps {
        mark("pre");
        let t0 = std::time::Instant::now();
        let data = Rc::new(std::fs::read(path).map_err(|e| pyo3::exceptions::PyOSError::new_err(e.to_string()))?);
        tread += t0.elapsed().as_secs_f64();
        mark("fs_read");
        let mut cx = Cx { ir: Ir::new(), hc: Hc::new(hconv.as_ref().map(|h| Python::attach(|py| h.clone_ref(py))), fmt.clone()) };
        let f = front(&mut cx, data, path, None, &pf).map_err(|e| pyo3::exceptions::PyValueError::new_err(e.0))?;
        let t1 = std::time::Instant::now();
        let (blocks, _fl) = crate::tir::f7_infer::infer(&mut cx, f.blocks, f.cfg).map_err(|e| pyo3::exceptions::PyValueError::new_err(e.0))?;
        tinf += t1.elapsed().as_secs_f64();
        mark("infer");
        let t2 = std::time::Instant::now();
        cx.hc.fmt = Some(Rc::from("docx"));
        let ec = crate::emit::tir::ctx_from_hc(&mut cx.hc, Default::default(), true).map_err(|e| pyo3::exceptions::PyValueError::new_err(e.0))?;
        let md = crate::emit::tir::emit_md_tir(&cx.ir, blocks, &ec, true, Some(f.n_pages)).map_err(|e| pyo3::exceptions::PyValueError::new_err(e.0))?;
        mdlen += md.len();
        crate::e2e::doc::fx::docx_fx::TIMES.with(|x| {
            let mut a = ACC.with(|a| std::mem::take(&mut *a.borrow_mut()));
            for (k, v) in x.borrow().iter() {
                match a.iter_mut().find(|e| e.0 == *k) {
                    Some(e) => e.1 += *v,
                    None => a.push((k, *v)),
                }
            }
            ACC.with(|b| *b.borrow_mut() = a);
        });
        temit += t2.elapsed().as_secs_f64();
        mark("emit");
    }
    let n = reps as f64;
    let mut out: Vec<(String, f64)> = TM.with(|s| s.borrow().iter().map(|e| (e.0.to_string(), e.1 * 1000.0 / n)).collect());
    out.push(("fs_read".into(), tread * 1000.0 / n));
    out.push(("infer".into(), tinf * 1000.0 / n));
    out.push(("emit_md".into(), temit * 1000.0 / n));
    out.push(("mdlen".into(), mdlen as f64 / n));
    for (k, v) in FM.with(|m| m.borrow().1.clone()) {
        out.push((format!("flt:{}", k), v as f64 / n));
    }
    for (k, v) in ACC.with(|a| std::mem::take(&mut *a.borrow_mut())) {
        out.push((format!("rd:{}", k), v / n));
    }
    Ok(out)
}

#[pyfunction]
pub fn e2e_docx_xmlbench(path: &str, reps: usize) -> PyResult<(usize, f64, f64, f64)> {
    let data = Rc::new(std::fs::read(path).map_err(|e| pyo3::exceptions::PyOSError::new_err(e.to_string()))?);
    let z = Zip::open(data).map_err(|e| pyo3::exceptions::PyValueError::new_err(e.0))?;
    let mut parts: Vec<Vec<u8>> = vec![];
    for n in ["word/document.xml", "word/styles.xml", "word/numbering.xml"] {
        if z.has(n) {
            parts.push(z.read(n).map_err(|e| pyo3::exceptions::PyValueError::new_err(e.0))?);
        }
    }
    let texts: Vec<&str> = parts.iter().map(|b| crate::xmlt::decode(b).unwrap_or("")).collect();
    let tot: usize = texts.iter().map(|t| t.len()).sum();
    let t0 = std::time::Instant::now();
    for _ in 0..reps {
        for t in &texts {
            let _ = std::hint::black_box(roxmltree::Document::parse(t).map(|d| d.root_element().children().count()));
        }
    }
    let t_parse = t0.elapsed().as_secs_f64() * 1000.0 / reps as f64;
    let t0 = std::time::Instant::now();
    for _ in 0..reps {
        for t in &texts {
            let _ = std::hint::black_box(crate::e2e::doc::fx::fxml::parse(t).map(|d| d.root_element().children().count()));
        }
    }
    let t_both = t0.elapsed().as_secs_f64() * 1000.0 / reps as f64;
    Ok((tot, t_both - t_parse, t_parse, t_both))
}

#[pyfunction]
pub fn rx_prof(on: bool) {
    crate::structure::re::RXPROF.store(on, std::sync::atomic::Ordering::Relaxed);
}
#[pyfunction]
pub fn rx_prof_dump() -> Vec<(String, u64, u64, u64)> {
    let mut v: Vec<(String, u64, u64, u64)> = crate::structure::re::RXSTAT.with(|m| m.borrow().iter().map(|(k, e)| (k.clone(), e.0, e.1, e.2)).collect());
    v.sort_by_key(|e| std::cmp::Reverse(e.2));
    v.truncate(40);
    v
}

#[pyfunction]
pub fn arena_begin(populate: usize) {
    crate::GLOBAL.begin_conversion(populate);
}
#[pyfunction]
pub fn alloc_stress(py: Python<'_>, threads: usize, iters: usize) -> usize {
    py.detach(|| super::alloc::stress(threads, iters))
}
#[pyfunction]
pub fn arena_populate_state() -> (bool, usize) {
    super::alloc::populate_state()
}
#[pyfunction]
pub fn arena_used() -> usize {
    crate::GLOBAL.used()
}

#[pyfunction]
pub fn e2e_docx_last() -> String {
    LAST.with(|l| l.borrow().clone())
}

pub fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(e2e_docx_front, m)?)?;
    m.add_function(wrap_pyfunction!(e2e_docx_last, m)?)?;
    m.add_function(wrap_pyfunction!(arena_begin, m)?)?;
    m.add_function(wrap_pyfunction!(arena_used, m)?)?;
    m.add_function(wrap_pyfunction!(arena_populate_state, m)?)?;
    m.add_function(wrap_pyfunction!(alloc_stress, m)?)?;
    m.add_function(wrap_pyfunction!(rx_prof, m)?)?;
    m.add_function(wrap_pyfunction!(rx_prof_dump, m)?)?;
    m.add_function(wrap_pyfunction!(e2e_docx_bench, m)?)?;
    m.add_function(wrap_pyfunction!(e2e_docx_xmlbench, m)?)?;
    Ok(())
}

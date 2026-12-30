// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use super::api::Cx;
use super::conv;
use super::f7_infer;
use super::hc::Hc;
use super::ir::*;
use pyo3::prelude::*;
use pyo3::types::{PyDict, PyList};
use std::cell::RefCell;
use std::collections::HashMap;

#[derive(Default)]
struct St {
    ok: u64,
    bail: u64,
    panic: u64,
    off: u64,
    reasons: HashMap<String, u64>,
    t: [f64; 4],
}
thread_local! {
    static ST: RefCell<St> = RefCell::new(St::default());
}

#[pyclass(unsendable)]
pub struct TirInfer {
    orig: Py<PyAny>,
    g: Py<PyDict>,
    trace: Py<PyAny>,
    ht: Py<PyAny>,
}

#[pymethods]
impl TirInfer {
    #[pyo3(signature = (blocks, cfg=None))]
    fn __call__(&self, py: Python<'_>, blocks: &Bound<'_, PyAny>, cfg: Option<&Bound<'_, PyAny>>) -> PyResult<Py<PyAny>> {
        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| self.run(py, blocks, cfg)));
        match r {
            Ok(Ok(Some(o))) => return Ok(o),
            Ok(Ok(None)) => {}
            Ok(Err(e)) => {
                return Err(e);
            }
            Err(_) => ST.with(|s| s.borrow_mut().panic += 1),
        }
        match cfg {
            Some(c) => self.orig.bind(py).call1((blocks, c)).map(|x| x.unbind()),
            None => self.orig.bind(py).call1((blocks,)).map(|x| x.unbind()),
        }
    }
}

fn why(w: &str) {
    ST.with(|s| {
        let mut s = s.borrow_mut();
        s.bail += 1;
        *s.reasons.entry(w.chars().take(80).collect()).or_insert(0) += 1;
    });
}

impl TirInfer {
    fn run(&self, py: Python<'_>, blocks: &Bound<'_, PyAny>, cfg: Option<&Bound<'_, PyAny>>) -> PyResult<Option<Py<PyAny>>> {
        if self.trace.bind(py).getattr("ON")?.is_truthy()? {
            ST.with(|s| s.borrow_mut().off += 1);
            return Ok(None);
        }
        let t0 = std::time::Instant::now();
        let g = self.g.bind(py);
        let (cfgd, cfg_empty): (Option<Bound<'_, PyDict>>, bool) = match cfg {
            None => (None, true),
            Some(c) if c.is_none() => (None, true),
            Some(c) => match c.cast_exact::<PyDict>() {
                Ok(d) => {
                    let e = d.is_empty();
                    (Some(d.clone()), e)
                }
                Err(_) => {
                    why("cfg type");
                    return Ok(None);
                }
            },
        };
        if !blocks.is_exact_instance_of::<PyList>() {
            why("blocks type");
            return Ok(None);
        }
        let fmt: Option<String> = match &cfgd {
            Some(d) if !cfg_empty => match d.get_item("_fmt")? {
                None => None,
                Some(v) if v.is_none() => None,
                Some(v) => match v.cast_exact::<pyo3::types::PyString>() {
                    Ok(s) => match s.extract::<String>() {
                        Ok(x) => Some(x),
                        Err(_) => {
                            why("fmt str");
                            return Ok(None);
                        }
                    },
                    Err(_) => {
                        why("fmt type");
                        return Ok(None);
                    }
                },
            },
            _ => None,
        };
        let hconv = match g.get_item("hconv")? {
            Some(h) => h.unbind(),
            None => return Ok(None),
        };
        let mut cx = Cx { ir: Ir::new(), hc: Hc::new(Some(hconv), fmt.clone()) };
        if !cfg_empty {
            cx.hc.cfg = cfgd.as_ref().map(|d| d.clone().into_any().unbind());
        }
        let (bl, cfgn) = {
            let mut cv = conv::Conv::new(&mut cx.ir);
            let b = match cv.val(blocks) {
                Ok(Val::List(l)) => l,
                Ok(_) => {
                    why("blocks");
                    return Ok(None);
                }
                Err(e) => {
                    why(&format!("envelope: {}", e.0));
                    return Ok(None);
                }
            };
            let c = match (&cfgd, cfg_empty) {
                (Some(d), false) => match cv.val(d.as_any()) {
                    Ok(Val::Node(n)) => Some(n),
                    Ok(_) => {
                        why("cfg");
                        return Ok(None);
                    }
                    Err(e) => {
                        why(&format!("envelope cfg: {}", e.0));
                        return Ok(None);
                    }
                },
                _ => None,
            };
            (b, c)
        };
        let cfgn = match cfgn {
            Some(n) => n,
            None => cx.ir.new_node(vec![]),
        };
        let fl = g.get_item("_FMT")?.ok_or_else(|| pyo3::exceptions::PyKeyError::new_err("_FMT"))?;
        fl.set_item(0, match &fmt {
            Some(s) => s.into_pyobject(py)?.into_any(),
            None => py.None().into_bound(py),
        })?;
        let t1 = std::time::Instant::now();
        let res = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| f7_infer::infer(&mut cx, bl, cfgn)));
        let (rb, flags) = match res {
            Ok(Ok(x)) => x,
            Ok(Err(e)) => {
                why(&e.0);
                return Ok(None);
            }
            Err(_) => {
                ST.with(|s| s.borrow_mut().panic += 1);
                return Ok(None);
            }
        };
        let t2 = std::time::Instant::now();
        cx.ir.flush(py)?;
        let out = cx.ir.to_py(py, &Val::List(rb))?;
        for (nm, v) in [("_TS24", flags.ts24), ("_ODTSEP", flags.odtsep), ("_TS", flags.ts), ("_HM2", flags.hm2), ("_CO", flags.co), ("_FAQ", flags.faq)] {
            g.get_item(nm)?.ok_or_else(|| pyo3::exceptions::PyKeyError::new_err(nm))?.set_item(0, v)?;
        }
        let ht = self.ht.bind(py);
        ht.getattr("_ATT_BARE")?.set_item(0, flags.att_bare)?;
        if let Some((pua, hwp)) = flags.puanum_hwpfam {
            ht.getattr("_PUANUM")?.set_item(0, pua)?;
            ht.getattr("_HWPFAM")?.set_item(0, hwp)?;
        }
        let t3 = std::time::Instant::now();
        ST.with(|s| {
            let mut s = s.borrow_mut();
            s.ok += 1;
            s.t[0] += (t1 - t0).as_secs_f64();
            s.t[1] += (t2 - t1).as_secs_f64();
            s.t[2] += (t3 - t2).as_secs_f64();
        });
        Ok(Some(out.unbind()))
    }
}

#[pyfunction]
pub fn tir_infer_wrap(py: Python<'_>, orig: Py<PyAny>, g: Py<PyDict>) -> PyResult<TirInfer> {
    let pkg: String = g.bind(py).get_item("__package__")?.ok_or_else(|| pyo3::exceptions::PyKeyError::new_err("__package__"))?.extract()?;
    let trace = py.import(format!("{}.trace", pkg))?.into_any().unbind();
    let ht = py.import(format!("{}.headtree", pkg))?.into_any().unbind();
    Ok(TirInfer { orig, g, trace, ht })
}

#[pyfunction]
pub fn tir_infer_stages() -> (Vec<(String, f64)>, (u64, f64)) {
    (super::f7_infer::STG.with(|s| s.borrow().iter().map(|e| (e.0.to_string(), e.1)).collect()), super::hc::HCSTAT.with(|h| *h.borrow()))
}

#[pyfunction]
pub fn tir_infer_stats(py: Python<'_>) -> PyResult<Py<PyAny>> {
    ST.with(|s| {
        let s = s.borrow();
        let d = PyDict::new(py);
        for (k, v) in s.reasons.iter() {
            d.set_item(k, v)?;
        }
        Ok((s.ok, s.bail, s.panic, s.off, d, (s.t[0], s.t[1], s.t[2])).into_pyobject(py)?.into_any().unbind())
    })
}
#[pyfunction]
pub fn tir_infer_stats_reset() {
    ST.with(|s| *s.borrow_mut() = St::default());
}

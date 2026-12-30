// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
pub mod tabs;
mod bullet;
mod fastrx;
mod hangul;
mod lists;
mod numkey;
mod toc;
mod walk;

use pyo3::prelude::*;
use pyo3::types::{PyBool, PyDict, PyList, PyString, PyTuple};

pub type B<'py> = Bound<'py, PyAny>;

#[inline]
pub fn is_space(c: char) -> bool {
    crate::util::is_space(c)
}
fn in_ranges(t: &[(u32, u32)], c: u32) -> bool {
    let (mut lo, mut hi) = (0usize, t.len());
    while lo < hi {
        let m = (lo + hi) / 2;
        if c < t[m].0 {
            hi = m
        } else if c > t[m].1 {
            lo = m + 1
        } else {
            return true;
        }
    }
    false
}
pub fn is_alpha(c: char) -> bool {
    if c.is_ascii() {
        return c.is_ascii_alphabetic();
    }
    in_ranges(tabs::ALPHA, c as u32)
}
pub fn is_bullet_char(c: char) -> bool {
    in_ranges(tabs::BULLET, c as u32)
}
pub fn decimal(c: char) -> Option<u32> {
    if c.is_ascii_digit() {
        return Some(c as u32 - '0' as u32);
    }
    if c.is_ascii() {
        return None;
    }
    let u = c as u32;
    let z = tabs::DECZ;
    let i = z.partition_point(|&s| s <= u);
    if i == 0 {
        return None;
    }
    let s = z[i - 1];
    if u - s <= 9 {
        Some(u - s)
    } else {
        None
    }
}

pub fn exact_dict<'a, 'py>(o: &'a B<'py>) -> Option<&'a Bound<'py, PyDict>> {
    if o.is_exact_instance_of::<PyDict>() {
        o.cast::<PyDict>().ok()
    } else {
        None
    }
}
pub fn exact_list<'a, 'py>(o: &'a B<'py>) -> Option<&'a Bound<'py, PyList>> {
    if o.is_exact_instance_of::<PyList>() {
        o.cast::<PyList>().ok()
    } else {
        None
    }
}
pub fn dget<'py>(d: &Bound<'py, PyDict>, k: &Bound<'py, PyString>) -> Option<Option<B<'py>>> {
    d.get_item(k).ok()
}
pub fn exact_str<'a>(o: &'a B<'_>) -> Option<String> {
    if o.is_exact_instance_of::<PyString>() {
        let s = o.cast::<PyString>().ok()?;
        Some(s.to_cow().ok()?.into_owned())
    } else {
        None
    }
}
pub fn truthy(o: &B<'_>) -> Option<bool> {
    if o.is_none() {
        return Some(false);
    }
    if o.is_exact_instance_of::<PyBool>()
        || o.is_exact_instance_of::<pyo3::types::PyInt>()
        || o.is_exact_instance_of::<PyString>()
        || o.is_exact_instance_of::<PyList>()
        || o.is_exact_instance_of::<PyDict>()
        || o.is_exact_instance_of::<PyTuple>()
    {
        return o.is_truthy().ok();
    }
    None
}

use std::sync::atomic::{AtomicU64, Ordering};
pub static STATS: [(AtomicU64, AtomicU64); 8] = [(AtomicU64::new(0), AtomicU64::new(0)), (AtomicU64::new(0), AtomicU64::new(0)), (AtomicU64::new(0), AtomicU64::new(0)), (AtomicU64::new(0), AtomicU64::new(0)), (AtomicU64::new(0), AtomicU64::new(0)), (AtomicU64::new(0), AtomicU64::new(0)), (AtomicU64::new(0), AtomicU64::new(0)), (AtomicU64::new(0), AtomicU64::new(0))];

#[pyfunction]
fn inf_stats() -> Vec<(u64, u64)> {
    STATS.iter().map(|x| (x.0.load(Ordering::Relaxed), x.1.load(Ordering::Relaxed))).collect()
}

#[derive(Clone, Copy)]
pub enum Kind {
    NumKey,
    Hangul,
    TocEmpty,
    BulletRanks,
    OdtWalk,
    PropPage,
    Lists,
}

#[pyclass(name = "InferKernel", module = "atparser_rs")]
pub struct Disp {
    #[pyo3(get)]
    orig: Py<PyAny>,
    kind: Kind,
    a: Option<Py<PyAny>>,
    b: Option<Py<PyAny>>,
}

#[pymethods]
impl Disp {
    #[pyo3(signature = (*args, **kwargs))]
    fn __call__(&self, py: Python<'_>, args: &Bound<'_, PyTuple>, kwargs: Option<&Bound<'_, PyDict>>) -> PyResult<Py<PyAny>> {
        if kwargs.map_or(true, |k| k.is_empty()) {
            let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| self.run(py, args)));
            if let Ok(Some(o)) = r {
                STATS[self.kind as usize].0.fetch_add(1, Ordering::Relaxed);
                return Ok(o);
            }
            STATS[self.kind as usize].1.fetch_add(1, Ordering::Relaxed);
        }
        self.orig.call(py, args, kwargs)
    }
}

impl Disp {
    fn run(&self, py: Python<'_>, args: &Bound<'_, PyTuple>) -> Option<Py<PyAny>> {
        match self.kind {
            Kind::NumKey => numkey::run(py, args, self.a.as_ref()?, self.b.as_ref()?),
            Kind::Hangul => hangul::run(py, args),
            Kind::TocEmpty => toc::run(py, args),
            Kind::BulletRanks => bullet::run(py, args),
            Kind::OdtWalk => walk::run_walk(py, args),
            Kind::PropPage => walk::run_prop(py, args),
            Kind::Lists => lists::run(py, args),
        }
    }
}

#[pyfunction]
fn inf_toc_probe(t: &str) -> (String, Option<i64>, bool) {
    let n = toc::norm(t);
    match toc::tail(&n) {
        Some(v) => (n, v, true),
        None => (n, None, false),
    }
}

#[pyfunction]
fn inf_liststart_probe(t: &str) -> bool {
    lists::probe(t)
}

#[pyfunction]
#[pyo3(signature = (kind, orig, a=None, b=None))]
fn inf_wrap(kind: &str, orig: Py<PyAny>, a: Option<Py<PyAny>>, b: Option<Py<PyAny>>) -> PyResult<Disp> {
    let k = match kind {
        "numkey" => Kind::NumKey,
        "hangul" => Kind::Hangul,
        "toc" => Kind::TocEmpty,
        "bullet" => Kind::BulletRanks,
        "odtwalk" => Kind::OdtWalk,
        "proppage" => Kind::PropPage,
        "lists" => Kind::Lists,
        _ => return Err(pyo3::exceptions::PyValueError::new_err("kind")),
    };
    Ok(Disp { orig, kind: k, a, b })
}

pub fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<Disp>()?;
    m.add_class::<fastrx::FastRx>()?;
    m.add_function(wrap_pyfunction!(fastrx::inf_fastrx, m)?)?;
    m.add_function(wrap_pyfunction!(inf_wrap, m)?)?;
    m.add_function(wrap_pyfunction!(inf_stats, m)?)?;
    m.add_function(wrap_pyfunction!(inf_toc_probe, m)?)?;
    m.add_function(wrap_pyfunction!(inf_liststart_probe, m)?)?;
    Ok(())
}

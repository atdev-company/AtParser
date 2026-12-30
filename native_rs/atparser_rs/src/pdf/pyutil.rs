// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use pyo3::prelude::*;
use pyo3::types::{PyBool, PyDict, PyFloat, PyInt, PyList, PyTuple};

pub fn num(o: &Bound<'_, PyAny>) -> Option<f64> {
    if o.is_exact_instance_of::<PyFloat>() {
        let v: f64 = o.extract().ok()?;
        return if v.is_finite() { Some(v) } else { None };
    }
    if o.is_exact_instance_of::<PyInt>() {
        let v: i64 = o.extract().ok()?;
        if v.unsigned_abs() > (1u64 << 52) {
            return None;
        }
        return Some(v as f64);
    }
    None
}

pub fn is_bool(o: &Bound<'_, PyAny>) -> bool {
    o.is_exact_instance_of::<PyBool>()
}

pub fn dget<'py>(d: &Bound<'py, PyDict>, k: &str) -> Option<Bound<'py, PyAny>> {
    d.get_item(k).ok().flatten()
}

pub fn dnum(d: &Bound<'_, PyDict>, k: &str) -> Option<f64> {
    num(&dget(d, k)?)
}

pub fn box4(o: &Bound<'_, PyAny>) -> Option<[f64; 4]> {
    if let Ok(t) = o.cast::<PyTuple>() {
        if t.len() != 4 {
            return None;
        }
        return Some([num(&t.get_item(0).ok()?)?, num(&t.get_item(1).ok()?)?, num(&t.get_item(2).ok()?)?, num(&t.get_item(3).ok()?)?]);
    }
    if let Ok(t) = o.cast::<PyList>() {
        if t.len() != 4 {
            return None;
        }
        return Some([num(&t.get_item(0).ok()?)?, num(&t.get_item(1).ok()?)?, num(&t.get_item(2).ok()?)?, num(&t.get_item(3).ok()?)?]);
    }
    None
}

#[inline]
pub fn pmax(a: f64, b: f64) -> f64 {
    if b > a { b } else { a }
}
#[inline]
pub fn pmin(a: f64, b: f64) -> f64 {
    if b < a { b } else { a }
}

pub fn pround(x: f64, nd: usize) -> Option<f64> {
    if !x.is_finite() || x.abs() > 1e15 {
        return None;
    }
    let s = format!("{:.*}", nd, x);
    s.parse::<f64>().ok()
}

pub fn bisect_left(a: &[f64], x: f64, lo: usize) -> usize {
    let (mut lo, mut hi) = (lo, a.len());
    while lo < hi {
        let mid = (lo + hi) / 2;
        if a[mid] < x { lo = mid + 1 } else { hi = mid }
    }
    lo
}
pub fn bisect_right(a: &[f64], x: f64) -> usize {
    let (mut lo, mut hi) = (0usize, a.len());
    while lo < hi {
        let mid = (lo + hi) / 2;
        if x < a[mid] { hi = mid } else { lo = mid + 1 }
    }
    lo
}

pub fn median(xs: &[f64]) -> f64 {
    let mut v = xs.to_vec();
    v.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let n = v.len();
    if n % 2 == 1 { v[n / 2] } else { (v[n / 2 - 1] + v[n / 2]) / 2.0 }
}

pub fn area(b: &[f64; 4]) -> f64 {
    let w = b[2] - b[0];
    let h = b[3] - b[1];
    (if w > 0.0 { w } else { 0.0 }) * (if h > 0.0 { h } else { 0.0 })
}

pub fn frac_inside(inner: &[f64; 4], outer: &[f64; 4]) -> f64 {
    let w = inner[2] - inner[0];
    let h = inner[3] - inner[1];
    let a = (if w > 0.0 { w } else { 0.0 }) * (if h > 0.0 { h } else { 0.0 });
    if a <= 0.0 {
        let cx = (inner[0] + inner[2]) / 2.0;
        let cy = (inner[1] + inner[3]) / 2.0;
        let ok = outer[0] - 0.0 <= cx && cx <= outer[2] + 0.0 && outer[1] - 0.0 <= cy && cy <= outer[3] + 0.0;
        return if ok { 1.0 } else { 0.0 };
    }
    let w = (if outer[2] < inner[2] { outer[2] } else { inner[2] }) - (if outer[0] > inner[0] { outer[0] } else { inner[0] });
    let h = (if outer[3] < inner[3] { outer[3] } else { inner[3] }) - (if outer[1] > inner[1] { outer[1] } else { inner[1] });
    (if w > 0.0 { w } else { 0.0 }) * (if h > 0.0 { h } else { 0.0 }) / a
}

#[pyfunction]
pub fn pdf_round_test(x: f64, nd: usize) -> Option<f64> {
    pround(x, nd)
}

pub fn psum(xs: &[f64]) -> f64 {
    if xs.is_empty() {
        return 0.0;
    }
    let mut f = 0.0 + xs[0];
    let mut c = 0.0f64;
    for &x in &xs[1..] {
        let t = f + x;
        if f.abs() >= x.abs() {
            c += (f - t) + x;
        } else {
            c += (x - t) + f;
        }
        f = t;
    }
    if c != 0.0 && c.is_finite() {
        f += c;
    }
    f
}

#[inline]
pub fn nk(x: f64) -> u64 {
    if x == 0.0 { 0u64 } else { x.to_bits() }
}

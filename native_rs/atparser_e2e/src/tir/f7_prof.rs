// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use pyo3::prelude::*;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};

const N: usize = 1 << 21;
static BUF: [AtomicU64; N] = [const { AtomicU64::new(0) }; N];
static IDX: AtomicUsize = AtomicUsize::new(0);
static ACTIVE: AtomicUsize = AtomicUsize::new(0);

#[repr(C)]
struct SigAction {
    sa_sigaction: usize,
    sa_mask: [u64; 16],
    sa_flags: i32,
    sa_restorer: usize,
}
#[repr(C)]
struct Timeval {
    sec: i64,
    usec: i64,
}
#[repr(C)]
struct Itimerval {
    interval: Timeval,
    value: Timeval,
}
extern "C" {
    fn sigaction(sig: i32, act: *const SigAction, old: *mut SigAction) -> i32;
    fn setitimer(which: i32, new: *const Itimerval, old: *mut Itimerval) -> i32;
}
extern "C" fn handler(_sig: i32, _info: *mut u8, uc: *mut u8) {
    let rip = unsafe { *(uc.add(40 + 16 * 8) as *const u64) };
    if ACTIVE.load(Ordering::Relaxed) == 0 {
        return;
    }
    let i = IDX.fetch_add(1, Ordering::Relaxed);
    if i < N {
        BUF[i].store(rip, Ordering::Relaxed);
    }
}

#[pyfunction]
pub fn tir_prof_start(interval_us: i64) {
    IDX.store(0, Ordering::Relaxed);
    ACTIVE.store(0, Ordering::Relaxed);
    unsafe {
        let act = SigAction { sa_sigaction: handler as usize, sa_mask: [0; 16], sa_flags: 4 | 0x10000000, sa_restorer: 0 };
        sigaction(14, &act, std::ptr::null_mut());
        let it = Itimerval { interval: Timeval { sec: 0, usec: interval_us }, value: Timeval { sec: 0, usec: interval_us } };
        setitimer(0, &it, std::ptr::null_mut());
    }
}
#[pyfunction]
pub fn tir_prof_on() {
    ACTIVE.store(1, Ordering::Relaxed);
}
#[pyfunction]
pub fn tir_prof_off() {
    ACTIVE.store(0, Ordering::Relaxed);
}
#[pyfunction]
pub fn tir_prof_take() -> Vec<u64> {
    let n = IDX.load(Ordering::Relaxed).min(N);
    (0..n).map(|i| BUF[i].load(Ordering::Relaxed)).collect()
}
#[pyfunction]
pub fn tir_prof_stop() -> Vec<u64> {
    ACTIVE.store(0, Ordering::Relaxed);
    let n = IDX.load(Ordering::Relaxed).min(N);
    (0..n).map(|i| BUF[i].load(Ordering::Relaxed)).collect()
}
pub fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(tir_prof_start, m)?)?;
    m.add_function(wrap_pyfunction!(tir_prof_stop, m)?)?;
    m.add_function(wrap_pyfunction!(tir_prof_on, m)?)?;
    m.add_function(wrap_pyfunction!(tir_prof_off, m)?)?;
    m.add_function(wrap_pyfunction!(tir_prof_take, m)?)?;
    Ok(())
}

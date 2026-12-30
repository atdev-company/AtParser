// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use std::sync::atomic::{AtomicI32, AtomicUsize, Ordering};
use std::sync::OnceLock;

extern "C" {
    fn madvise(addr: *mut u8, len: usize, advice: i32) -> i32;
    fn getpid() -> i32;
}
static PID: AtomicI32 = AtomicI32::new(0);
static OK: AtomicUsize = AtomicUsize::new(1);
static RANGES: OnceLock<Vec<(usize, usize)>> = OnceLock::new();

fn ranges() -> Vec<(usize, usize)> {
    let me = ranges as usize;
    let maps = match std::fs::read_to_string("/proc/self/maps") {
        Ok(m) => m,
        Err(_) => return vec![],
    };
    let mut path = String::new();
    for l in maps.lines() {
        let mut it = l.split_whitespace();
        let (rng, perm) = (it.next().unwrap_or(""), it.next().unwrap_or(""));
        if let Some((a, b)) = rng.split_once('-') {
            if let (Ok(a), Ok(b)) = (usize::from_str_radix(a, 16), usize::from_str_radix(b, 16)) {
                if a <= me && me < b && perm.starts_with("r") {
                    path = l.split_whitespace().nth(5).unwrap_or("").to_string();
                }
            }
        }
    }
    if path.is_empty() {
        return vec![];
    }
    let mut out = vec![];
    for l in maps.lines() {
        let f: Vec<&str> = l.split_whitespace().collect();
        if f.len() >= 6 && f[5] == path && (f[1] == "r-xp" || f[1] == "r--p") {
            if let Some((a, b)) = f[0].split_once('-') {
                if let (Ok(a), Ok(b)) = (usize::from_str_radix(a, 16), usize::from_str_radix(b, 16)) {
                    out.push((a, b - a));
                }
            }
        }
    }
    out
}

pub fn on_conversion() {
    let me = unsafe { getpid() };
    let prev = PID.swap(me, Ordering::Relaxed);
    if prev == me {
        return;
    }
    if prev == 0 {
        if std::env::var("ATPARSER_RS_PREFAULT").map_or(false, |v| v == "0") {
            OK.store(0, Ordering::Relaxed);
        } else {
            let _ = RANGES.get_or_init(ranges);
        }
        return;
    }
    if OK.load(Ordering::Relaxed) == 0 {
        return;
    }
    if let Some(r) = RANGES.get() {
        for (a, l) in r {
            if unsafe { madvise(*a as *mut u8, *l, 22) } != 0 {
                OK.store(0, Ordering::Relaxed);
                break;
            }
        }
    }
}

// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::UnsafeCell;
use std::sync::atomic::{AtomicBool, AtomicI32, AtomicU32, AtomicU8, AtomicUsize, Ordering};
use std::sync::Once;

const SMALL: usize = 1024;
const NSMALL: usize = SMALL / 16;
const NBIG: usize = 9;
const NCLS: usize = NSMALL + NBIG;
const MAXSZ: usize = 512 * 1024;
const CHUNK: usize = 256 * 1024;
const ARENA: usize = 192 << 20;
extern "C" {
    fn mmap(addr: *mut u8, len: usize, prot: i32, flags: i32, fd: i32, off: i64) -> *mut u8;
    fn madvise(addr: *mut u8, len: usize, adv: i32) -> i32;
    fn getpid() -> i32;
    fn getenv(name: *const u8) -> *const u8;
    fn pthread_atfork(prepare: Option<extern "C" fn()>, parent: Option<extern "C" fn()>, child: Option<extern "C" fn()>) -> i32;
    fn sched_yield() -> i32;
    fn pthread_key_create(key: *mut u32, dtor: Option<extern "C" fn(*mut u8)>) -> i32;
    fn pthread_setspecific(key: u32, val: *const u8) -> i32;
}
static KEY: AtomicU32 = AtomicU32::new(u32::MAX);
static POOL_FULL: AtomicBool = AtomicBool::new(false);
extern "C" fn thread_exit(p: *mut u8) {
    let t = p as *mut Tls;
    unsafe { crate::GLOBAL.give_back(t) }
}
static MODE: AtomicU8 = AtomicU8::new(0);
static INIT: Once = Once::new();
static ARENA_BYTES: AtomicUsize = AtomicUsize::new(ARENA);
static POPULATE_OK: AtomicBool = AtomicBool::new(true);
static POPULATE_ADV: AtomicUsize = AtomicUsize::new(23);
static POPULATE_FAILS: AtomicUsize = AtomicUsize::new(0);
extern "C" fn fork_prepare() {
    crate::GLOBAL.acquire();
}
extern "C" fn fork_after() {
    crate::GLOBAL.release();
}
#[cold]
fn init_mode() -> u8 {
    INIT.call_once(|| unsafe {
        let v = getenv(b"ATPARSER_RS_ALLOC\0".as_ptr());
        let off = !v.is_null() && *v == b'0' && *v.add(1) == 0;
        let mut mb = 0usize;
        let a = getenv(b"ATPARSER_RS_ARENA_MB\0".as_ptr());
        if !a.is_null() {
            let mut i = 0;
            while *a.add(i) >= b'0' && *a.add(i) <= b'9' {
                mb = mb * 10 + (*a.add(i) - b'0') as usize;
                i += 1;
            }
        }
        let pa = getenv(b"ATPARSER_RS_POPULATE_ADV\0".as_ptr());
        if !pa.is_null() {
            let mut v = 0usize;
            let mut i = 0;
            while *pa.add(i) >= b'0' && *pa.add(i) <= b'9' {
                v = v * 10 + (*pa.add(i) - b'0') as usize;
                i += 1;
            }
            POPULATE_ADV.store(v, Ordering::Relaxed);
        }
        if mb > 0 {
            ARENA_BYTES.store(mb << 20, Ordering::Relaxed);
        }
        if !off {
            let mut k = 0u32;
            if pthread_key_create(&mut k, Some(thread_exit)) == 0 {
                KEY.store(k, Ordering::Relaxed);
            }
            pthread_atfork(Some(fork_prepare), Some(fork_after), Some(fork_after));
        }
        MODE.store(if off { 2 } else { 1 }, Ordering::Release);
    });
    MODE.load(Ordering::Acquire)
}
#[inline(always)]
fn mode() -> u8 {
    let m = MODE.load(Ordering::Relaxed);
    if m != 0 {
        m
    } else {
        init_mode()
    }
}

struct Tls {
    free: [*mut u8; NCLS],
    cur: *mut u8,
    end: *mut u8,
    epoch: u32,
}
static EPOCH: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(1);
thread_local! {
    static TL: UnsafeCell<Tls> = const { UnsafeCell::new(Tls { free: [std::ptr::null_mut(); NCLS], cur: std::ptr::null_mut(), end: std::ptr::null_mut(), epoch: 0 }) };
}
#[inline(always)]
fn tls() -> *mut Tls {
    TL.with(|t| {
        let p = t.get();
        let e = EPOCH.load(Ordering::Relaxed);
        unsafe {
            if (*p).epoch != e {
                (*p).free = [std::ptr::null_mut(); NCLS];
                (*p).cur = std::ptr::null_mut();
                (*p).end = std::ptr::null_mut();
                if (*p).epoch == 0 {
                    let k = KEY.load(Ordering::Relaxed);
                    if k != u32::MAX {
                        pthread_setspecific(k, p as *const u8);
                    }
                }
                (*p).epoch = e;
            }
        }
        p
    })
}

struct St {
    free: [*mut u8; NCLS],
    spare_cur: *mut u8,
    spare_end: *mut u8,
    cur: *mut u8,
    end: *mut u8,
    base: *mut u8,
    arena_end: *mut u8,
    acur: *mut u8,
}
pub struct Fast {
    lock: AtomicBool,
    st: UnsafeCell<St>,
    pid: AtomicI32,
}
unsafe impl Sync for Fast {}
#[inline(always)]
fn class_of(sz: usize) -> (usize, usize) {
    if sz <= SMALL {
        let c = (sz + 15) / 16 - 1;
        (c, (c + 1) * 16)
    } else {
        let p = sz.next_power_of_two();
        (NSMALL + (p.trailing_zeros() as usize - 11), p)
    }
}
impl Fast {
    pub const fn new() -> Fast {
        Fast {
            lock: AtomicBool::new(false),
            st: UnsafeCell::new(St { free: [std::ptr::null_mut(); NCLS], spare_cur: std::ptr::null_mut(), spare_end: std::ptr::null_mut(), cur: std::ptr::null_mut(), end: std::ptr::null_mut(), base: std::ptr::null_mut(), arena_end: std::ptr::null_mut(), acur: std::ptr::null_mut() }),
            pid: AtomicI32::new(0),
        }
    }
    #[inline(always)]
    fn acquire(&self) {
        let mut n = 0u32;
        while self.lock.compare_exchange_weak(false, true, Ordering::Acquire, Ordering::Relaxed).is_err() {
            n += 1;
            if n < 64 {
                std::hint::spin_loop();
            } else {
                unsafe { sched_yield() };
            }
        }
    }
    #[inline(always)]
    fn release(&self) {
        self.lock.store(false, Ordering::Release);
    }
    unsafe fn chunk(&self, want: usize) -> (*mut u8, usize) {
        self.acquire();
        let st = &mut *self.st.get();
        if st.base.is_null() {
            let ab = ARENA_BYTES.load(Ordering::Relaxed);
            let a = mmap(std::ptr::null_mut(), ab, 3, 0x2 | 0x20 | 0x4000, -1, 0);
            if a as isize != -1 {
                st.base = a;
                st.arena_end = a.add(ab);
                st.acur = a;
            }
        }
        let want = want.max(32 * 1024);
        if (st.spare_end as usize) - (st.spare_cur as usize) >= want {
            let p = st.spare_cur;
            let n = st.spare_end as usize - p as usize;
            st.spare_cur = st.spare_end;
            self.release();
            return (p, n);
        }
        let r = if !st.base.is_null() && (st.arena_end as usize) - (st.acur as usize) >= want {
            let p = st.acur;
            st.acur = p.add(want);
            (p, want)
        } else {
            (System.alloc(Layout::from_size_align_unchecked(want, 16)), want)
        };
        self.release();
        r
    }
    unsafe fn give_back(&self, t: *mut Tls) {
        if (*t).epoch != EPOCH.load(Ordering::Relaxed) {
            return;
        }
        self.acquire();
        let st = &mut *self.st.get();
        for c in 0..NCLS {
            let h = (*t).free[c];
            if h.is_null() {
                continue;
            }
            let mut tail = h;
            while !(*(tail as *mut *mut u8)).is_null() {
                tail = *(tail as *mut *mut u8);
            }
            *(tail as *mut *mut u8) = st.free[c];
            st.free[c] = h;
            (*t).free[c] = std::ptr::null_mut();
            POOL_FULL.store(true, Ordering::Relaxed);
        }
        let rem = (*t).end as usize - (*t).cur as usize;
        if rem > (st.spare_end as usize - st.spare_cur as usize) {
            st.spare_cur = (*t).cur;
            st.spare_end = (*t).end;
        }
        (*t).cur = std::ptr::null_mut();
        (*t).end = std::ptr::null_mut();
        self.release();
    }
    #[cold]
    unsafe fn refill(&self, c: usize) -> *mut u8 {
        self.acquire();
        let st = &mut *self.st.get();
        let h = st.free[c];
        st.free[c] = std::ptr::null_mut();
        self.release();
        h
    }
    #[inline]
    unsafe fn carve(&self, t: *mut Tls, bsz: usize) -> *mut u8 {
        if (*t).end as usize - (*t).cur as usize >= bsz {
            let p = (*t).cur;
            (*t).cur = p.add(bsz);
            return p;
        }
        let first = (*t).end.is_null();
        let (p, n) = self.chunk(if first { bsz } else { bsz.max(CHUNK) });
        if p.is_null() {
            return p;
        }
        (*t).cur = p.add(bsz);
        (*t).end = p.add(n);
        p
    }
    pub fn begin_conversion(&self, populate: usize) {
        if mode() != 1 {
            return;
        }
        let me = unsafe { getpid() };
        if self.pid.load(Ordering::Relaxed) == me {
            return;
        }
        let first = self.pid.swap(me, Ordering::Relaxed) == 0;
        if first {
            return;
        }
        EPOCH.fetch_add(1, Ordering::Relaxed);
        self.acquire();
        let st = unsafe { &mut *self.st.get() };
        if !st.base.is_null() {
            let n = populate & !4095;
            if n > 0 && POPULATE_OK.load(Ordering::Relaxed) && (st.arena_end as usize) - (st.acur as usize) > n + CHUNK {
                if unsafe { madvise(st.acur, n, POPULATE_ADV.load(Ordering::Relaxed) as i32) } != 0 {
                    POPULATE_FAILS.fetch_add(1, Ordering::Relaxed);
                    POPULATE_OK.store(false, Ordering::Relaxed);
                }
            }
        }
        self.release();
    }
    pub fn used(&self) -> usize {
        self.acquire();
        let st = unsafe { &*self.st.get() };
        let n = if st.base.is_null() { 0 } else { (st.acur as usize).saturating_sub(st.base as usize) };
        self.release();
        n
    }
}
unsafe impl GlobalAlloc for Fast {
    #[inline]
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        let sz = l.size();
        if mode() == 2 {
            return System.alloc(l);
        }
        if sz <= MAXSZ && l.align() <= 16 && sz != 0 {
            let (c, bsz) = class_of(sz);
            let t = tls();
            let h = (*t).free[c];
            if !h.is_null() {
                (*t).free[c] = *(h as *mut *mut u8);
                return h;
            }
            if POOL_FULL.load(Ordering::Relaxed) {
                let h = self.refill(c);
                if !h.is_null() {
                    (*t).free[c] = *(h as *mut *mut u8);
                    return h;
                }
            }
            return self.carve(t, bsz);
        }
        System.alloc(l)
    }
    #[inline]
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        let sz = l.size();
        if MODE.load(Ordering::Relaxed) == 2 {
            return System.dealloc(p, l);
        }
        if sz <= MAXSZ && l.align() <= 16 && sz != 0 {
            let (c, _) = class_of(sz);
            let t = tls();
            *(p as *mut *mut u8) = (*t).free[c];
            (*t).free[c] = p;
            return;
        }
        System.dealloc(p, l)
    }
    #[inline]
    unsafe fn realloc(&self, p: *mut u8, l: Layout, new: usize) -> *mut u8 {
        if MODE.load(Ordering::Relaxed) == 2 {
            return System.realloc(p, l, new);
        }
        let old = l.size();
        let small_old = old <= MAXSZ && l.align() <= 16 && old != 0;
        let small_new = new <= MAXSZ && l.align() <= 16 && new != 0;
        if !small_old && !small_new {
            return System.realloc(p, l, new);
        }
        if small_old && small_new && class_of(old).0 == class_of(new).0 {
            return p;
        }
        let nl = Layout::from_size_align_unchecked(new, l.align());
        let np = self.alloc(nl);
        if !np.is_null() {
            std::ptr::copy_nonoverlapping(p, np, old.min(new));
            self.dealloc(p, l);
        }
        np
    }
}

pub fn stress(threads: usize, iters: usize) -> usize {
    let bad = std::sync::Arc::new(AtomicUsize::new(0));
    let mut hs = vec![];
    for t in 0..threads {
        let bad = bad.clone();
        hs.push(std::thread::spawn(move || {
            let mut seed = 0x9E3779B97F4A7C15u64 ^ (t as u64 + 1).wrapping_mul(0x1234567);
            let mut rnd = move || {
                seed ^= seed << 13;
                seed ^= seed >> 7;
                seed ^= seed << 17;
                seed
            };
            let sizes = [1usize, 15, 16, 17, 100, 512, 1000, 1024, 1025, 2047, 4096, 70000, 300000, 524288, 524289, 900000];
            let mut live: Vec<(Vec<u8>, u8)> = vec![];
            for i in 0..iters {
                let r = rnd();
                match r % 4 {
                    0 | 1 => {
                        let n = sizes[(r >> 8) as usize % sizes.len()] + (r >> 20) as usize % 7;
                        let tag = (i as u8) ^ (t as u8);
                        live.push((vec![tag; n], tag));
                    }
                    2 if !live.is_empty() => {
                        let k = (r >> 8) as usize % live.len();
                        let (mut v, tag) = live.swap_remove(k);
                        if v.iter().any(|&b| b != tag) {
                            bad.fetch_add(1, Ordering::Relaxed);
                        }
                        let n = sizes[(r >> 24) as usize % sizes.len()] + 3;
                        v.resize(n, tag);
                        live.push((v, tag));
                    }
                    _ if !live.is_empty() => {
                        let k = (r >> 8) as usize % live.len();
                        let (v, tag) = live.swap_remove(k);
                        if v.iter().any(|&b| b != tag) {
                            bad.fetch_add(1, Ordering::Relaxed);
                        }
                    }
                    _ => {}
                }
                if live.len() > 200 {
                    for (v, tag) in live.drain(..100) {
                        if v.iter().any(|&b| b != tag) {
                            bad.fetch_add(1, Ordering::Relaxed);
                        }
                    }
                }
            }
            for (v, tag) in live {
                if v.iter().any(|&b| b != tag) {
                    bad.fetch_add(1, Ordering::Relaxed);
                }
            }
        }));
    }
    for h in hs {
        h.join().unwrap();
    }
    bad.load(Ordering::Relaxed)
}

pub fn populate_state() -> (bool, usize) {
    (POPULATE_OK.load(Ordering::Relaxed), POPULATE_FAILS.load(Ordering::Relaxed))
}

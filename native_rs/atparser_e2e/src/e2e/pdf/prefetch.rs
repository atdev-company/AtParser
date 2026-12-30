// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use super::pdfium::{self, GrayBuf};
use std::collections::{HashMap, VecDeque};
use std::sync::{Arc, Condvar, Mutex};
use std::thread::JoinHandle;

#[derive(Default)]
struct St {
    jobs: VecDeque<(usize, i64)>,
    done: HashMap<(usize, i64), Option<Arc<GrayBuf>>>,
    busy: Option<(usize, i64)>,
    stop: bool,
}
pub struct Prefetch {
    sh: Arc<(Mutex<St>, Condvar)>,
    th: Option<JoinHandle<()>>,
}
pub enum Take {
    Got(Option<Arc<GrayBuf>>),
    NotPending,
}

impl Prefetch {
    pub fn start(lib: &'static pdfium::Lib, data: Arc<Vec<u8>>) -> Option<Prefetch> {
        let sh: Arc<(Mutex<St>, Condvar)> = Arc::new((Mutex::new(St::default()), Condvar::new()));
        let sh2 = sh.clone();
        let th = std::thread::Builder::new()
            .name("e2e-render".into())
            .spawn(move || {
                let mut doc: Option<Option<pdfium::Doc>> = None;
                loop {
                    let job = {
                        let (m, cv) = &*sh2;
                        let mut g = m.lock().unwrap_or_else(|e| e.into_inner());
                        loop {
                            if g.stop {
                                return;
                            }
                            if let Some(j) = g.jobs.pop_front() {
                                g.busy = Some(j);
                                break j;
                            }
                            g = cv.wait(g).unwrap_or_else(|e| e.into_inner());
                        }
                    };
                    let d = doc.get_or_insert_with(|| pdfium::Doc::open(lib, data.clone()));
                    let r = match d {
                        Some(d) => std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| d.gray(job.0, job.1 as f64))).ok().flatten().map(Arc::new),
                        None => None,
                    };
                    let (m, cv) = &*sh2;
                    let mut g = m.lock().unwrap_or_else(|e| e.into_inner());
                    g.done.insert(job, r);
                    g.busy = None;
                    cv.notify_all();
                }
            })
            .ok()?;
        Some(Prefetch { sh, th: Some(th) })
    }
    pub fn submit(&self, ix: usize, dpi: i64) {
        let (m, cv) = &*self.sh;
        let mut g = m.lock().unwrap_or_else(|e| e.into_inner());
        let k = (ix, dpi);
        if g.done.contains_key(&k) || g.busy == Some(k) || g.jobs.contains(&k) {
            return;
        }
        g.jobs.push_back(k);
        cv.notify_all();
    }
    pub fn has(&self, ix: usize, dpi: i64) -> bool {
        let g = self.sh.0.lock().unwrap_or_else(|e| e.into_inner());
        let k = (ix, dpi);
        g.done.contains_key(&k) || g.busy == Some(k) || g.jobs.contains(&k)
    }
    pub fn take(&self, ix: usize, dpi: i64) -> Take {
        let (m, cv) = &*self.sh;
        let mut g = m.lock().unwrap_or_else(|e| e.into_inner());
        let k = (ix, dpi);
        if let Some(pos) = g.jobs.iter().position(|j| *j == k) {
            let j = g.jobs.remove(pos).unwrap();
            g.jobs.push_front(j);
        }
        loop {
            if let Some(r) = g.done.remove(&k) {
                return Take::Got(r);
            }
            if g.busy == Some(k) || g.jobs.contains(&k) {
                g = cv.wait(g).unwrap_or_else(|e| e.into_inner());
            } else {
                return Take::NotPending;
            }
        }
    }
}
impl Drop for Prefetch {
    fn drop(&mut self) {
        {
            let (m, cv) = &*self.sh;
            let mut g = m.lock().unwrap_or_else(|e| e.into_inner());
            g.stop = true;
            g.jobs.clear();
            cv.notify_all();
        }
        if let Some(t) = self.th.take() {
            let _ = t.join();
        }
    }
}

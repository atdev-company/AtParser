// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use crate::util::{Bail, R};
use pyo3::prelude::*;
use super::rx::FxMap;
use std::collections::HashMap;
use std::rc::Rc;

thread_local! {
    pub static HCSTAT: std::cell::RefCell<(u64, f64)> = std::cell::RefCell::new((0, 0.0));
}
pub struct Hc {
    f: Option<Py<PyAny>>,
    pub cfg: Option<Py<PyAny>>,
    cache_cfg: FxMap<String, bool>,
    pub fmt: Option<Rc<str>>,
    cache: FxMap<String, bool>,
    pub ts24: bool,
    pub odtsep: bool,
    pub ts: bool,
    pub hm2: bool,
    pub co: bool,
    pub nat: Option<Rc<HcNat>>,
    resolved: Option<Rc<FxMap<String, bool>>>,
    pub nat_cfg: HashMap<String, bool>,
}
pub struct HcNat {
    pub tab: FxMap<String, bool>,
    pub fmt_off: FxMap<String, Vec<String>>,
    pub env: Vec<String>,
    pub resolved: std::cell::RefCell<FxMap<String, Rc<FxMap<String, bool>>>>,
}
impl HcNat {
    fn for_fmt(&self, fmt: Option<&str>) -> Option<Rc<FxMap<String, bool>>> {
        if !self.env.is_empty() { return None; }
        let key = fmt.filter(|f| self.fmt_off.contains_key(*f)).unwrap_or("");
        let mut cache = self.resolved.borrow_mut();
        if let Some(map) = cache.get(key) { return Some(map.clone()); }
        let mut flags = self.tab.clone();
        if let Some(disabled) = self.fmt_off.get(key) {
            for name in disabled { flags.remove(name); }
        }
        let map = Rc::new(flags);
        cache.insert(key.to_owned(), map.clone());
        Some(map)
    }
    pub fn resolve(&self, name: &str, fk: Option<&str>) -> bool {
        let mut v = self.tab.get(name).copied().unwrap_or(false);
        if v {
            if let Some(f) = fk {
                if let Some(l) = self.fmt_off.get(f) {
                    if l.iter().any(|x| x == name) {
                        v = false;
                    }
                }
            }
        }
        for tok in &self.env {
            if tok.strip_prefix('-') == Some(name) || tok == "-all" {
                v = false;
            } else if tok.strip_prefix('+') == Some(name) || tok == "+all" {
                v = true;
            }
        }
        v
    }
}
impl Hc {
    pub fn native(nat: Rc<HcNat>, fmt: Option<String>) -> Hc {
        let mut h = Hc::new(None, fmt);
        h.resolved = nat.for_fmt(h.fmt.as_deref());
        h.nat = Some(nat);
        h
    }
    pub fn set_fmt(&mut self, fmt: Option<&str>) {
        self.fmt = fmt.map(Rc::from);
        self.resolved = self.nat.as_ref().and_then(|n| n.for_fmt(fmt));
        self.cache.clear();
        self.cache_cfg.clear();
    }
    pub fn new(f: Option<Py<PyAny>>, fmt: Option<String>) -> Hc {
        Hc { f, cfg: None, cache_cfg: FxMap::default(), fmt: fmt.map(|s| Rc::from(s.as_str())), cache: FxMap::default(), ts24: false, odtsep: false, ts: false, hm2: false, co: false, nat: None, resolved: None, nat_cfg: HashMap::new() }
    }
    #[inline]
    pub(crate) fn native_flag(&self, name: &str) -> bool {
        if self.word_only(name) {
            return false;
        }
        if let Some(map) = &self.resolved {
            return map.get(name).copied().unwrap_or(false);
        }
        self.nat.as_ref().is_some_and(|n| n.resolve(name, self.fmt.as_deref()))
    }
    #[inline]
    fn word_only(&self, name: &str) -> bool {
        // a match is compiled to a test of length and bytes; asked for every flag, so no search through a list
        matches!(name, "addrline" | "amountline" | "anglekind" | "asidehead" | "boxcopies" | "brunface" | "brungap" | "coverlines" | "dashitem" | "dashwrap" | "declpeer" | "declshow" | "decltitle" | "declvote" | "drawlabel" | "drawtext" | "farline" | "listtitle" | "lookkin" | "mastown" | "midtitle" | "numrow" | "peervote" | "plusnum" | "remarkline" | "tabenum" | "tabshort" | "titleblock" | "titleell" | "titlefar" | "titletoc" | "tocstyle" | "toctabs" | "twoparts" | "uncuednum" | "uncuedstand" | "wordseries") && !matches!(self.fmt.as_deref(), Some("docx" | "doc" | "rtf" | "odt" | "hwp" | "hwpx"))
    }
    #[inline]
    pub fn on(&mut self, name: &str) -> R<bool> {
        if let Some(map) = &self.resolved {
            return Ok(map.get(name).copied().unwrap_or(false) && !self.word_only(name));
        }
        if self.word_only(name) {
            return Ok(false);
        }
        if let Some(b) = self.cache.get(name) {
            return Ok(*b);
        }
        if let Some(n) = &self.nat {
            let r = n.resolve(name, self.fmt.as_deref());
            self.cache.insert(name.to_string(), r);
            return Ok(r);
        }
        let f = self.f.as_ref().ok_or_else(|| Bail("no hconv".into()))?;
        let t0 = std::time::Instant::now();
        let r = Python::attach(|py| -> PyResult<bool> { f.call1(py, (py.None(), name))?.bind(py).is_truthy() }).map_err(|_| Bail("hconv".into()))?;
        HCSTAT.with(|h| {
            let mut h = h.borrow_mut();
            h.0 += 1;
            h.1 += t0.elapsed().as_secs_f64();
        });
        self.cache.insert(name.to_string(), r);
        Ok(r)
    }
    pub fn on_cfg(&mut self, name: &str) -> R<bool> {
        if let Some(map) = &self.resolved {
            return Ok(self.nat_cfg.get(name).or_else(|| map.get(name)).copied().unwrap_or(false) && !self.word_only(name));
        }
        if self.word_only(name) {
            return Ok(false);
        }
        if let Some(b) = self.cache_cfg.get(name) {
            return Ok(*b);
        }
        if let Some(n) = &self.nat {
            let r = match self.nat_cfg.get(name) {
                Some(b) => *b,
                None => n.resolve(name, self.fmt.as_deref()),
            };
            self.cache_cfg.insert(name.to_string(), r);
            return Ok(r);
        }
        let f = self.f.as_ref().ok_or_else(|| Bail("no hconv".into()))?;
        let t0 = std::time::Instant::now();
        let r = Python::attach(|py| -> PyResult<bool> {
            let cfg = match &self.cfg {
                Some(c) => c.clone_ref(py),
                None => py.None(),
            };
            f.call1(py, (cfg, name))?.bind(py).is_truthy()
        })
        .map_err(|_| Bail("hconv".into()))?;
        HCSTAT.with(|h| {
            let mut h = h.borrow_mut();
            h.0 += 1;
            h.1 += t0.elapsed().as_secs_f64();
        });
        self.cache_cfg.insert(name.to_string(), r);
        Ok(r)
    }
    pub fn fmt_is(&self, s: &str) -> bool {
        self.fmt.as_deref() == Some(s)
    }
    pub fn fmt_in(&self, ss: &[&str]) -> bool {
        match self.fmt.as_deref() {
            Some(f) => ss.contains(&f),
            None => false,
        }
    }
}

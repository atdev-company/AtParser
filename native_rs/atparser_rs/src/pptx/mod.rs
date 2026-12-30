// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
pub mod core;
pub mod rx;

use crate::val::V;
use crate::zipr::Zip;
use core::*;
use pyo3::prelude::*;
use pyo3::exceptions::PyException;
use pyo3::types::{PyBytes, PyDict, PyList, PyTuple};
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

thread_local! {
    pub static TIMES: RefCell<Vec<(&'static str, f64)>> = RefCell::new(Vec::new());
}
pub fn tick(name: &'static str, t: &mut std::time::Instant) {
    let e = t.elapsed().as_secs_f64() * 1000.0;
    TIMES.with(|x| {
        let mut v = x.borrow_mut();
        match v.iter_mut().find(|e| e.0 == name) {
            Some(en) => en.1 += e,
            None => v.push((name, e)),
        }
    });
    *t = std::time::Instant::now();
}
#[pyfunction]
pub fn pptx_times() -> Vec<(String, f64)> {
    TIMES.with(|x| x.borrow().iter().map(|(a, b)| (a.to_string(), *b)).collect())
}
#[pyfunction]
pub fn pptx_times_reset() {
    TIMES.with(|x| x.borrow_mut().clear());
}
thread_local! {
    pub static LAST_PPTX: RefCell<String> = RefCell::new(String::new());
    pub static STATS: RefCell<HashMap<String, u64>> = RefCell::new(HashMap::new());
}
fn note(s: &str) {
    LAST_PPTX.with(|l| *l.borrow_mut() = s.to_string());
    STATS.with(|m| *m.borrow_mut().entry(s.to_string()).or_insert(0) += 1);
}

struct Memo {
    ftr_dep: bool,
    pre: bool,
    ftr: Vec<(String, i64)>,
    out: Rc<SlideOut>,
}
#[pyclass(unsendable, name = "PptxHolder", module = "atparser_rs")]
pub struct Holder {
    filename: String,
    zip: Option<Rc<Zip>>,
    cache: RefCell<Cache>,
    flags: RefCell<Option<Flags>>,
    memo: RefCell<HashMap<String, Memo>>,
}

#[pyclass(name = "PptxSlideItems", module = "atparser_rs")]
pub struct SlideWrap {
    orig: Py<PyAny>,
    hooks: Py<PyTuple>,
}
#[pyclass(name = "PptxSlideItemsBound", module = "atparser_rs")]
pub struct BoundSlide {
    w: Py<SlideWrap>,
    obj: Py<PyAny>,
}

#[pymethods]
impl SlideWrap {
    fn __get__(slf: Py<Self>, py: Python<'_>, instance: &Bound<'_, PyAny>, _owner: &Bound<'_, PyAny>) -> PyResult<Py<PyAny>> {
        if instance.is_none() {
            return Ok(slf.into_any());
        }
        Ok(Py::new(py, BoundSlide { w: slf, obj: instance.clone().unbind() })?.into_any())
    }
    #[pyo3(signature = (*args, **kwargs))]
    fn __call__(&self, py: Python<'_>, args: &Bound<'_, PyTuple>, kwargs: Option<&Bound<'_, PyDict>>) -> PyResult<Py<PyAny>> {
        self.orig.call(py, args, kwargs)
    }
}
#[pymethods]
impl BoundSlide {
    fn __call__(&self, py: Python<'_>, part: &Bound<'_, PyAny>) -> PyResult<Py<PyAny>> {
        let w = self.w.borrow(py);
        let obj = self.obj.bind(py);
        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| try_fast(py, &w, obj, part))) {
            Ok(Ok(Some(r))) => Ok(r),
            _ => w.orig.call1(py, (obj, part)),
        }
    }
}

fn try_fast(py: Python<'_>, w: &SlideWrap, obj: &Bound<'_, PyAny>, part: &Bound<'_, PyAny>) -> PyResult<Option<Py<PyAny>>> {
    let mut tt = std::time::Instant::now();
    let hooks = w.hooks.bind(py);
    let hconv = hooks.get_item(0)?;
    let r6 = hooks.get_item(1)?;
    let trace = hooks.get_item(2)?;
    let chrome = hooks.get_item(3)?;
    let legacy = hooks.get_item(4)?;
    if trace.getattr("ON")?.is_truthy()? {
        note("py-state");
        return Ok(None);
    }
    let is_legacy = legacy.get_item(0)?.is_truthy()?;
    let part: String = match part.extract() {
        Ok(p) => p,
        Err(_) => return Ok(None),
    };
    let z = obj.getattr("z")?;
    let (filename, mem_parts): (String, Option<Bound<'_, PyDict>>) = match z.getattr("filename").and_then(|f| f.extract::<String>()) {
        Ok(f) => (f, None),
        Err(_) => {
            match z.getattr("parts").ok().and_then(|p| p.cast_into::<PyDict>().ok()) {
                Some(p) if z.get_type().name().map_or(false, |n| n.to_string() == "DictZip") => (format!("mem:{:p}", z.as_ptr()), Some(p)),
                _ => {
                    note("no-file");
                    return Ok(None);
                }
            }
        }
    };
    let dict = obj.getattr("__dict__")?;
    let dict = dict.cast::<PyDict>().map_err(|e| PyErr::from(e))?;
    let hol: Py<Holder> = match dict.get_item("_rsx")? {
        Some(h) => match h.extract::<Py<Holder>>() {
            Ok(h) if h.borrow(py).filename == filename => h,
            _ => new_holder(py, dict, &filename, mem_parts.as_ref())?,
        },
        None => new_holder(py, dict, &filename, mem_parts.as_ref())?,
    };
    let holb = hol.borrow(py);
    let zip = match &holb.zip {
        Some(z) => z.clone(),
        None => return Ok(None),
    };
    let wd: f64 = obj.getattr("W")?.extract()?;
    let hd: f64 = obj.getattr("H")?.extract()?;
    let pre: bool = match obj.getattr("_pre") {
        Ok(v) => v.is_truthy()?,
        Err(_) => false,
    };
    let mut ftr: HashMap<String, i64> = HashMap::new();
    if let Ok(fc) = obj.getattr("_ftr_cnt") {
        if let Ok(d) = fc.cast::<PyDict>() {
            for (k, v) in d.iter() {
                match (k.extract::<String>(), v.extract::<i64>()) {
                    (Ok(k), Ok(v)) => {
                        ftr.insert(k, v);
                    }
                    _ => return Ok(None),
                }
            }
        }
    }
    let cached = holb.flags.borrow().clone();
    let fl = match cached {
        Some(f) => f,
        None => {
            let mut hv = Vec::with_capacity(FLAG_NAMES.len());
            for n in FLAG_NAMES {
                hv.push(hconv.call1((py.None(), *n))?.is_truthy()?);
            }
            let numsp = r6.call1(("numsp",))?.is_truthy()?;
            let tblrow1 = r6.call1(("tblrow1",))?.is_truthy()?;
            let mut f = Flags::from_slice(&hv, numsp, tblrow1);
            if is_legacy {
                let mut lv = [false; 6];
                for (i, n) in ["pptnestnote", "pptnestind", "pptstarsp", "pptlead", "pptlead2", "pptleadtab"].iter().enumerate() {
                    lv[i] = hconv.call1((py.None(), *n))?.is_truthy()?;
                }
                f = f.legacy(lv[0], lv[1], lv[2], lv[3], lv[4], lv[5]);
            }
            *holb.flags.borrow_mut() = Some(f.clone());
            f
        }
    };
    let row_top = fl.pptxxy;
    let modname: String = match hooks.get_item(5).and_then(|x| x.extract()) {
        Ok(n) => n,
        Err(_) => return Ok(None),
    };
    let base: String = match hooks.get_item(6).and_then(|x| x.extract()) {
        Ok(n) => n,
        Err(_) => return Ok(None),
    };
    let depth: i64 = match obj.getattr("_depth") {
        Ok(v) => v.extract().unwrap_or(0),
        Err(_) => 0,
    };
    let ph = PyH { py, modname, base, module: RefCell::new(None) };
    let mut ftr_key: Vec<(String, i64)> = ftr.iter().map(|(k, v)| (k.clone(), *v)).collect();
    ftr_key.sort();
    let hit: Option<Rc<SlideOut>> = holb.memo.borrow().get(&part).and_then(|m| if !m.ftr_dep || (m.pre == pre && m.ftr == ftr_key) { Some(m.out.clone()) } else { None });
    let out: Rc<SlideOut> = match hit {
        Some(o) => {
            note("memo");
            o
        }
        None => {
            let res = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| slide_items(&zip, &holb.cache, &part, &fl, wd, hd, pre, ftr, row_top, Some(&ph), depth)));
            tick("rust", &mut tt);
            let o = match res {
                Ok(Ok(o)) => Rc::new(o),
                Ok(Err(b)) => {
                    note(&b.0);
                    return Ok(None);
                }
                Err(_) => {
                    note("panic");
                    return Ok(None);
                }
            };
            holb.memo.borrow_mut().insert(part.clone(), Memo { ftr_dep: o.ftr_dep, pre, ftr: ftr_key, out: o.clone() });
            o
        }
    };
    let mut memo: HashMap<usize, Py<PyAny>> = HashMap::new();
    let items_v = items_to_v(&out.items);
    let items = crate::to_py(py, &items_v, &mut memo)?;
    let srels = PyDict::new(py);
    for k in out.srels.order.iter() {
        let r = out.srels.map.get(k).unwrap();
        let key: Py<PyAny> = match k {
            Some(s) => s.as_str().into_pyobject(py)?.into_any().unbind(),
            None => py.None(),
        };
        srels.set_item(key, (r.tgt.as_str(), r.typ.as_str(), r.ext))?;
    }
    let conts = PyList::empty(py);
    for c in &out.conts {
        conts.append(PyList::new(py, c.iter().copied())?)?;
    }
    let shpinfo = PyDict::new(py);
    for (bl, info) in &out.shpinfo {
        let pybl = crate::to_py(py, bl, &mut memo)?;
        let pyinfo = crate::to_py(py, info, &mut memo)?;
        let id = pybl.as_ptr() as usize;
        shpinfo.set_item(id, PyTuple::new(py, [pybl, pyinfo])?)?;
    }
    tick("to_py", &mut tt);
    obj.setattr("_layout_part", out.layout.as_deref())?;
    obj.setattr("_master_part", out.master.as_deref())?;
    obj.setattr("_conts", conts)?;
    obj.setattr("_tblgeo", PyDict::new(py))?;
    obj.setattr("_shpinfo", shpinfo)?;
    let empties = PyList::empty(py);
    for c in &out.empties {
        empties.append(PyList::new(py, c.iter().copied())?)?;
    }
    obj.setattr("_empties", empties)?;
    obj.setattr("_row_top", out.row_top)?;
    if pre {
        if let Ok(fc) = obj.getattr("_ftr_cnt") {
            for k in &out.ftr_inc {
                let cur: i64 = match fc.call_method1("get", (k.as_str(), 0))?.extract() {
                    Ok(v) => v,
                    Err(_) => 0,
                };
                fc.set_item(k.as_str(), cur + 1)?;
            }
        }
    }
    for (kind, text) in &out.chrome {
        chrome.call_method1("add", (*kind, text.as_str()))?;
    }
    tick("post", &mut tt);
    note("ok");
    Ok(Some(PyTuple::new(py, [srels.into_any(), items])?.into_any().unbind()))
}

struct TickGuard(&'static str, std::time::Instant);
impl Drop for TickGuard {
    fn drop(&mut self) {
        let mut t = self.1;
        tick(self.0, &mut t);
    }
}
struct PyH<'py> {
    py: Python<'py>,
    modname: String,
    base: String,
    module: RefCell<Option<Bound<'py, PyAny>>>,
}
fn bl(s: &str) -> crate::util::Bail {
    crate::util::Bail(s.to_string())
}
impl<'py> PyH<'py> {
    fn func(&self, name: &str) -> crate::util::R<Bound<'py, PyAny>> {
        if self.module.borrow().is_none() {
            let m = self.py.import(self.modname.as_str()).map_err(|_| bl("chart-import"))?;
            *self.module.borrow_mut() = Some(m.into_any());
        }
        let m = self.module.borrow().as_ref().unwrap().clone();
        m.getattr(name).map_err(|_| bl("chart-attr"))
    }
}
impl<'py> PyHooks for PyH<'py> {
    fn omml(&self, wrapped: &str) -> crate::util::R<String> {
        let py = self.py;
        let xu = py.import(format!("{}.xmlutil", self.base).as_str()).map_err(|_| bl("omml-import"))?;
        let om = py.import(format!("{}.omml", self.base).as_str()).map_err(|_| bl("omml-import"))?;
        let parser = xu.getattr("PARSER").map_err(|_| bl("omml-parser"))?;
        let etree = py.import("lxml.etree").map_err(|_| bl("omml-lxml"))?;
        let root = etree.call_method1("fromstring", (PyBytes::new(py, wrapped.as_bytes()), parser)).map_err(|_| bl("omml-parse"))?;
        let first = root.get_item(0).map_err(|_| bl("omml-child"))?;
        let r = om.call_method1("omml_to_latex", (first,)).map_err(|_| bl("omml-exc"))?;
        r.extract::<String>().map_err(|_| bl("omml-ret"))
    }
    fn chart_table(&self, bytes: &[u8]) -> crate::util::R<(Option<V>, String)> {
        let py = self.py;
        let _g = TickGuard("chart", std::time::Instant::now());
        let f = self.func("chart_xml_to_table")?;
        let kw = PyDict::new(py);
        kw.set_item("display", true).map_err(|_| bl("chart-kw"))?;
        match f.call((PyBytes::new(py, bytes),), Some(&kw)) {
            Ok(r) => {
                let (tab, title): (Bound<'py, PyAny>, Bound<'py, PyAny>) = if let Ok(t) = r.cast::<PyTuple>() {
                    if t.len() != 2 {
                        return Err(bl("chart-ret"));
                    }
                    (t.get_item(0).map_err(|_| bl("chart-ret"))?, t.get_item(1).map_err(|_| bl("chart-ret"))?)
                } else {
                    return Err(bl("chart-ret"));
                };
                if !tab.is_truthy().map_err(|_| bl("chart-truthy"))? {
                    return Ok((None, String::new()));
                }
                let title: String = title.extract().map_err(|_| bl("chart-title"))?;
                Ok((Some(V::Py(Rc::new(tab.unbind()))), title))
            }
            Err(e) => {
                if e.is_instance_of::<PyException>(py) {
                    Ok((None, String::new()))
                } else {
                    Err(bl("chart-baseexc"))
                }
            }
        }
    }
    fn chart_labels(&self, bytes: &[u8]) -> crate::util::R<Vec<String>> {
        let py = self.py;
        let _g = TickGuard("chart", std::time::Instant::now());
        let f = self.func("chart_label_lines")?;
        match f.call1((PyBytes::new(py, bytes),)) {
            Ok(r) => {
                let it = match r.try_iter() {
                    Ok(i) => i,
                    Err(e) => {
                        return if e.is_instance_of::<PyException>(py) { Ok(vec![]) } else { Err(bl("chart-baseexc")) };
                    }
                };
                let mut out = Vec::new();
                for x in it {
                    match x {
                        Ok(x) => out.push(x.extract::<String>().map_err(|_| bl("chart-lbl"))?),
                        Err(e) => {
                            return if e.is_instance_of::<PyException>(py) { Ok(vec![]) } else { Err(bl("chart-baseexc")) };
                        }
                    }
                }
                Ok(out)
            }
            Err(e) => {
                if e.is_instance_of::<PyException>(py) {
                    Ok(vec![])
                } else {
                    Err(bl("chart-baseexc"))
                }
            }
        }
    }
}

fn zip_from_parts(parts: &[(String, Vec<u8>)]) -> Vec<u8> {
    let mut out: Vec<u8> = Vec::new();
    let mut cd: Vec<u8> = Vec::new();
    for (name, data) in parts {
        let off = out.len() as u32;
        let crc = crc32fast::hash(data);
        out.extend_from_slice(&0x04034b50u32.to_le_bytes());
        out.extend_from_slice(&[20, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
        out.extend_from_slice(&crc.to_le_bytes());
        out.extend_from_slice(&(data.len() as u32).to_le_bytes());
        out.extend_from_slice(&(data.len() as u32).to_le_bytes());
        out.extend_from_slice(&(name.len() as u16).to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(name.as_bytes());
        out.extend_from_slice(data);
        cd.extend_from_slice(&0x02014b50u32.to_le_bytes());
        cd.extend_from_slice(&[20, 0, 20, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
        cd.extend_from_slice(&crc.to_le_bytes());
        cd.extend_from_slice(&(data.len() as u32).to_le_bytes());
        cd.extend_from_slice(&(data.len() as u32).to_le_bytes());
        cd.extend_from_slice(&(name.len() as u16).to_le_bytes());
        cd.extend_from_slice(&[0u8; 12]);
        cd.extend_from_slice(&off.to_le_bytes());
        cd.extend_from_slice(name.as_bytes());
    }
    let cdoff = out.len() as u32;
    let n = parts.len() as u16;
    out.extend_from_slice(&cd);
    out.extend_from_slice(&0x06054b50u32.to_le_bytes());
    out.extend_from_slice(&[0, 0, 0, 0]);
    out.extend_from_slice(&n.to_le_bytes());
    out.extend_from_slice(&n.to_le_bytes());
    out.extend_from_slice(&(cd.len() as u32).to_le_bytes());
    out.extend_from_slice(&cdoff.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());
    out
}

fn new_holder(py: Python<'_>, dict: &Bound<'_, PyDict>, filename: &str, mem: Option<&Bound<'_, PyDict>>) -> PyResult<Py<Holder>> {
    let zres = match mem {
        None => crate::zipx::open_lazy(filename),
        Some(p) => {
            let mut parts: Vec<(String, Vec<u8>)> = Vec::new();
            for (k, v) in p.iter() {
                match (k.extract::<String>(), v.extract::<Vec<u8>>()) {
                    (Ok(k), Ok(v)) => parts.push((k, v)),
                    _ => {
                        parts.clear();
                        break;
                    }
                }
            }
            if parts.len() != p.len() {
                Err(crate::util::Bail("mem-parts".into()))
            } else {
                crate::zipr::Zip::open(Rc::new(zip_from_parts(&parts)))
            }
        }
    };
    let zip = match zres {
        Ok(z) => Some(Rc::new(z)),
        Err(b) => {
            note(&b.0);
            None
        }
    };
    let h = Py::new(py, Holder { filename: filename.to_string(), zip, cache: RefCell::new(Cache::new()), flags: RefCell::new(None), memo: RefCell::new(HashMap::new()) })?;
    dict.set_item("_rsx", h.clone_ref(py))?;
    Ok(h)
}

#[pyfunction]
pub fn pptx_install(py: Python<'_>, cls: &Bound<'_, PyAny>, hooks: &Bound<'_, PyTuple>) -> PyResult<()> {
    let orig = cls.getattr("_slide_items")?;
    let w = Py::new(py, SlideWrap { orig: orig.unbind(), hooks: hooks.clone().unbind() })?;
    cls.setattr("_slide_items", w)?;
    Ok(())
}
#[pyfunction]
pub fn pptx_last() -> String {
    LAST_PPTX.with(|l| l.borrow().clone())
}
#[pyfunction]
pub fn pptx_stats() -> Vec<(String, u64)> {
    STATS.with(|m| {
        let mut v: Vec<(String, u64)> = m.borrow().iter().map(|(k, v)| (k.clone(), *v)).collect();
        v.sort();
        v
    })
}
#[pyfunction]
pub fn pptx_stats_reset() {
    STATS.with(|m| m.borrow_mut().clear());
}
#[allow(dead_code)]
fn _t(_: V) {}

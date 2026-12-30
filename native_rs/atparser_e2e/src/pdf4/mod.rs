// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-FileCopyrightText: Copyright (c) 2004-2016 Yusuke Shinyama
// SPDX-FileCopyrightText: Copyright (c) 2015 Jeremy Singer-Vine
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0 AND MIT
// Derived from pdfminer.six (MIT, (c) Yusuke Shinyama) and pdfplumber (MIT, (c) Jeremy Singer-Vine), translated to Rust. See THIRD_PARTY_NOTICES.
pub mod actualtext;
pub mod cmap;
pub mod crypt;
pub mod jpegprobe;
pub mod data;
pub mod doc;
pub mod enc;
pub mod filt;
pub mod font;
pub mod interp;
pub mod lex;
pub mod md5;
pub mod meta;
pub mod obj;
pub mod page;

use crate::pdf2::{geom, xf, xmain};
use obj::*;
use pyo3::prelude::*;
use pyo3::types::{PyDict, PyList, PyTuple};
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;

thread_local! {
    static LAST_BAIL: RefCell<String> = RefCell::new(String::new());
}
fn note(e: &PErr) {
    let m = match e {
        PErr::Eof => "EOF".to_string(),
        PErr::Bail(m) => m.clone(),
    };
    LAST_BAIL.with(|l| *l.borrow_mut() = m);
}

fn mv_py<'py>(py: Python<'py>, v: &meta::MV) -> PyResult<Bound<'py, PyAny>> {
    Ok(match v {
        meta::MV::Null => py.None().into_bound(py),
        meta::MV::Bool(b) => pyo3::types::PyBool::new(py, *b).to_owned().into_any(),
        meta::MV::Int(i) => i.into_pyobject(py)?.into_any(),
        meta::MV::Real(f) => f.into_pyobject(py)?.into_any(),
        meta::MV::Str(s) => s.as_str().into_pyobject(py)?.into_any(),
        meta::MV::List(l) => {
            let o = PyList::empty(py);
            for x in l {
                o.append(mv_py(py, x)?)?;
            }
            o.into_any()
        }
        meta::MV::Dict(l) => {
            let o = PyDict::new(py);
            for (k, x) in l {
                o.set_item(k, mv_py(py, x)?)?;
            }
            o.into_any()
        }
    })
}

#[pyclass(unsendable)]
pub struct RsDoc {
    doc: Rc<doc::Doc>,
    fm: font::FontMgr,
    pages: Vec<page::PageInfo>,
    decoded_imgs: RefCell<Vec<u32>>,
    #[allow(dead_code)]
    sticky: Cell<bool>,
    actual_on: Cell<bool>,
    actual: std::cell::OnceCell<Rc<actualtext::Learned>>,
}

fn new_interp<'a>(d: &'a RsDoc, pi: &page::PageInfo) -> interp::Interp<'a> {
    let geom = interp::PageGeom { h: pi.height(), mb_x0: pi.mediabox[0], mb_top: pi.mediabox[1] };
    interp::Interp::new(&d.doc, &d.fm, geom)
}

fn learn_spans(d: &RsDoc) -> actualtext::Learned {
    let named = |pi: &page::PageInfo| {
        pi.contents.iter().any(|o| match d.doc.stream_value(o) {
            Ok(Some(s)) => d.doc.stream_data(&s).map_or(false, |b| memchr::memmem::find(&b, b"ActualText").is_some()),
            _ => false,
        })
    };
    let mut spans = vec![];
    for pi in d.pages.iter().filter(|p| named(p)) {
        let mut it = new_interp(d, pi);
        it.actual = Some(Default::default());
        it.collect = Some(vec![]);
        if it.process_page(pi.pm_mediabox, pi.pm_rotate, pi.resources.clone(), pi.contents.clone()).is_ok() {
            spans.extend(it.collect.take().unwrap_or_default());
        }
    }
    actualtext::learn(&spans)
}

fn run_page(d: &RsDoc, i: usize) -> R<(interp::Out, &page::PageInfo)> {
    let pi = d.pages.get(i).ok_or(PErr::Bail("page index".into()))?;
    let mut it = new_interp(d, pi);
    if d.actual_on.get() {
        it.actual = Some(d.actual.get_or_init(|| Rc::new(learn_spans(d))).clone());
    }
    it.process_page(pi.pm_mediabox, pi.pm_rotate, pi.resources.clone(), pi.contents.clone())?;
    Ok((it.out, pi))
}

struct Host4<'a, 'py> {
    gray: Bound<'py, PyAny>,
    dct: Bound<'py, PyAny>,
    py: Python<'py>,
    doc: &'a doc::Doc,
    refs: &'a [page::ImgRef],
    decoded: &'a RefCell<Vec<u32>>,
}
fn filter_has(o: Option<&Obj>, pat: &str) -> bool {
    match o {
        Some(Obj::Name(n)) => String::from_utf8_lossy(n).contains(pat),
        Some(Obj::Arr(a)) => a.iter().any(|x| filter_has(Some(x), pat)),
        Some(Obj::Ref(_)) | None => false,
        Some(_) => panic!("odd Filter object"),
    }
}
fn truthy(o: &Obj) -> bool {
    match o {
        Obj::Null => false,
        Obj::Bool(b) => *b,
        Obj::Int(i) => *i != 0,
        Obj::Real(f) => *f != 0.0,
        Obj::Str(s) => !s.is_empty(),
        Obj::Arr(a) => !a.is_empty(),
        Obj::Dict(d) => d.len() > 0,
        _ => true,
    }
}
impl<'a, 'py> xf::Host for Host4<'a, 'py> {
    fn gray(&self, dpi: i64) -> Option<xf::Gray> {
        let o = self.gray.call1((dpi,)).ok()?;
        if o.is_none() {
            return None;
        }
        let t = o.cast::<PyTuple>().ok()?;
        let hh: usize = t.get_item(0).ok()?.extract().ok()?;
        let ww: usize = t.get_item(1).ok()?.extract().ok()?;
        let addr: usize = t.get_item(2).ok()?.extract().ok()?;
        if addr == 0 || hh == 0 || ww == 0 {
            return None;
        }
        let _ = self.py;
        Some(xf::Gray { h: hh, w: ww, ptr: addr as *const u8, keep: Some(o.unbind()), own: None })
    }
    fn blank_raster(&self, i: usize) -> bool {
        let r = &self.refs[i];
        let st = &r.stream;
        let (w, h) = r.srcsize;
        if w * h < 1024.0 {
            return false;
        }
        if st.attrs.has("SMask") || st.attrs.has("Mask") {
            return false;
        }
        if let Some(im) = st.attrs.get("ImageMask") {
            if truthy(im) {
                return false;
            }
        }
        if st.data.get().is_some() {
            return false;
        }
        let raw = &st.raw;
        if raw.len() as f64 > 0.02 * w * h {
            return false;
        }
        let flt = st.attrs.get("Filter");
        if filter_has(flt, "DCT") {
            return match self.dct.call1((pyo3::types::PyBytes::new(self.py, raw),)) {
                Ok(v) => v.is_truthy().unwrap_or(false),
                Err(_) => false,
            };
        }
        if filter_has(flt, "Flate") || filter_has(flt, "LZW") {
            let data = match self.doc.stream_data(st) {
                Ok(d) => d,
                Err(_) => panic!("blank_raster decode"),
            };
            if let Some(id) = st.objid {
                self.decoded.borrow_mut().push(id);
            }
            return data.len() >= 64 && data.iter().all(|&b| b == data[0]);
        }
        false
    }
    fn flat_masked(&self, i: usize) -> bool {
        let r = &self.refs[i];
        let st = &r.stream;
        let (w, h) = r.srcsize;
        if w * h < 1024.0 || !st.attrs.has("SMask") || st.attrs.get("ImageMask").is_some_and(|im| truthy(im)) {
            return false;
        }
        let loaded = st.data.get().is_some();
        if !loaded && st.raw.len() as f64 > 0.02 * w * h {
            return false;
        }
        let flt = st.attrs.get("Filter");
        if filter_has(flt, "DCT") {
            return !loaded && self.dct.call1((pyo3::types::PyBytes::new(self.py, &st.raw),)).ok().and_then(|v| v.is_truthy().ok()).unwrap_or(false);
        }
        if filter_has(flt, "Flate") || filter_has(flt, "LZW") {
            let data = match self.doc.stream_data(st) {
                Ok(d) => d,
                Err(_) => return false,
            };
            if let Some(id) = st.objid {
                self.decoded.borrow_mut().push(id);
            }
            let px = (w * h) as usize;
            let n = data.len() / px.max(1);
            let n = if (1..=4).contains(&n) && data.len() == n * px { n } else { 1 };
            return data.len() >= 64 && data.chunks(n).all(|c| c == &data[..n]);
        }
        false
    }
    fn img_sig(&self, i: usize) -> Option<String> {
        let r = &self.refs[i];
        if r.stream.data.get().is_some() {
            return None;
        }
        let fmt = |o: &Obj| -> String {
            match o {
                Obj::Int(i) => i.to_string(),
                Obj::Real(f) => crate::pdf2::xt::pyfloat_repr(*f),
                _ => panic!("srcsize"),
            }
        };
        Some(format!("{}:{}x{}", md5::hex16(&r.stream.raw), fmt(&r.srcsize_o.0), fmt(&r.srcsize_o.1)))
    }
}

#[pyfunction]
pub fn pdf4_open(path: &str, cmap_dir: &str) -> PyResult<Option<RsDoc>> {
    let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| -> R<RsDoc> {
        cmap::CMAP_DIR.with(|d| *d.borrow_mut() = cmap_dir.to_string());
        let data = std::fs::read(path).map_err(|_| PErr::Bail("read".into()))?;
        let doc = doc::Doc::open(Rc::new(data))?;
        let pages = page::build_pages(&doc)?;
        Ok(RsDoc { doc, fm: font::FontMgr::new(), pages, decoded_imgs: RefCell::new(vec![]), sticky: Cell::new(false), actual_on: Cell::new(false), actual: Default::default() })
    }));
    match r {
        Ok(Ok(d)) => Ok(Some(d)),
        Ok(Err(e)) => {
            note(&e);
            Ok(None)
        }
        Err(_) => {
            LAST_BAIL.with(|l| *l.borrow_mut() = "panic".to_string());
            Ok(None)
        }
    }
}

#[pyfunction]
pub fn pdf4_last_bail() -> String {
    LAST_BAIL.with(|l| l.borrow().clone())
}

fn tup<'py>(py: Python<'py>, v: &[f64]) -> PyResult<Bound<'py, PyAny>> {
    Ok(PyTuple::new(py, v.iter().copied())?.into_any())
}

#[pymethods]
impl RsDoc {
    fn set_actualtext(&self) {
        self.actual_on.set(true);
    }
    fn npages(&self) -> usize {
        self.pages.len()
    }
    fn page_geom<'py>(&self, py: Python<'py>, i: usize) -> PyResult<Bound<'py, PyAny>> {
        let p = &self.pages[i];
        let t = PyTuple::new(py, [p.width().into_pyobject(py)?.into_any(), p.height().into_pyobject(py)?.into_any(), tup(py, &p.mediabox)?, tup(py, &p.cropbox)?, p.rotation.into_pyobject(py)?.into_any(), p.initial_doctop.into_pyobject(py)?.into_any()])?;
        Ok(t.into_any())
    }
    fn metadata<'py>(&self, py: Python<'py>) -> PyResult<Option<Bound<'py, PyAny>>> {
        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| meta::metadata(&self.doc)));
        match r {
            Ok(Ok(v)) => {
                let d = PyDict::new(py);
                for (k, x) in v.iter() {
                    d.set_item(k, mv_py(py, x)?)?;
                }
                Ok(Some(d.into_any()))
            }
            Ok(Err(e)) => {
                note(&e);
                Ok(None)
            }
            Err(_) => Ok(None),
        }
    }
    fn outline<'py>(&self, py: Python<'py>) -> PyResult<Option<Bound<'py, PyAny>>> {
        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| meta::outline(&self.doc, &self.pages)));
        match r {
            Ok(Ok(v)) => {
                let l = PyList::empty(py);
                for (a, b, c) in v {
                    l.append((a, b, c))?;
                }
                Ok(Some(l.into_any()))
            }
            Ok(Err(e)) => {
                note(&e);
                Ok(None)
            }
            Err(_) => Ok(None),
        }
    }
    fn decoded_image_ids(&self) -> Vec<u32> {
        self.decoded_imgs.borrow().clone()
    }
    fn dump<'py>(&self, py: Python<'py>, i: usize, dedupe: bool) -> PyResult<Option<Bound<'py, PyAny>>> {
        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| -> R<page::KernelIn> {
            let (out, pi) = run_page(self, i)?;
            page::build_kernel_in(&self.doc, pi, &out, dedupe, false)
        }));
        let ki = match r {
            Ok(Ok(k)) => k,
            Ok(Err(e)) => {
                note(&e);
                return Ok(None);
            }
            Err(_) => {
                LAST_BAIL.with(|l| *l.borrow_mut() = "panic".to_string());
                return Ok(None);
            }
        };
        let pi = &self.pages[i];
        let chars = PyList::empty(py);
        for c in ki.chars.iter() {
            use crate::pdf2::xm::Col;
            let col: Bound<'py, PyAny> = match &c.col {
                Col::None => py.None().into_bound(py),
                Col::N(f) => f.into_pyobject(py)?.into_any(),
                Col::Seq(v) => tup(py, v)?,
                Col::Bad => "BAD".into_pyobject(py)?.into_any(),
            };
            let m: Bound<'py, PyAny> = match &c.matrix {
                Some(m) => tup(py, m)?,
                None => py.None().into_bound(py),
            };
            let t = PyTuple::new(py, [c.x0.into_pyobject(py)?.into_any(), c.x1.into_pyobject(py)?.into_any(), c.top.into_pyobject(py)?.into_any(), c.bottom.into_pyobject(py)?.into_any(), c.size.into_pyobject(py)?.into_any(), (&*c.text).into_pyobject(py)?.into_any(), (&*c.font).into_pyobject(py)?.into_any(), pyo3::types::PyBool::new(py, c.upright).to_owned().into_any(), m, c.render.into_pyobject(py)?.into_any(), col])?;
            chars.append(t)?;
        }
        let objs = PyList::empty(py);
        for o in ki.objs.iter() {
            let pts = PyList::empty(py);
            for &(x, y) in o.pts.iter() {
                pts.append(tup(py, &[x, y])?)?;
            }
            let t = PyTuple::new(py, [(o.kind as i64).into_pyobject(py)?.into_any(), tup(py, &o.b)?, pts.into_any(), pyo3::types::PyBool::new(py, o.stroke).to_owned().into_any(), pyo3::types::PyBool::new(py, o.fill).to_owned().into_any(), pyo3::types::PyBool::new(py, o.white).to_owned().into_any(), o.col.as_str().into_pyobject(py)?.into_any()])?;
            objs.append(t)?;
        }
        let imgs = PyList::empty(py);
        for (im, rf) in ki.imgs.iter().zip(ki.img_refs.iter()) {
            let (sw, sh) = im.src.unwrap();
            let t = PyTuple::new(py, [tup(py, &im.b)?, sw.into_pyobject(py)?.into_any(), sh.into_pyobject(py)?.into_any(), (rf.stream.objid.unwrap_or(0) as i64).into_pyobject(py)?.into_any(), (rf.stream.raw.len() as i64).into_pyobject(py)?.into_any()])?;
            imgs.append(t)?;
        }
        let fw = PyDict::new(py);
        let wm = match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| page::page_font_weights(&self.doc, pi, true))) {
            Ok(Ok(m)) => m,
            _ => return Ok(None),
        };
        for (k, v) in wm.iter() {
            fw.set_item(k, v)?;
        }
        let t = PyTuple::new(py, [chars.into_any(), objs.into_any(), imgs.into_any(), fw.into_any(), ki.w.into_pyobject(py)?.into_any(), ki.h.into_pyobject(py)?.into_any()])?;
        Ok(Some(t.into_any()))
    }

    #[allow(clippy::too_many_arguments)]
    fn extract<'py>(&self, py: Python<'py>, i: usize, flags: &Bound<'py, PyDict>, flagsx: &Bound<'py, PyDict>, bullet: &str, jamo: bool, list_pat: &str, gray: Bound<'py, PyAny>, dct: Bound<'py, PyAny>) -> PyResult<Option<Bound<'py, PyAny>>> {
        let mut fl: HashMap<String, bool> = HashMap::new();
        for (key, v) in flags.iter() {
            fl.insert(key.extract()?, v.is_truthy()?);
        }
        let mut flx: HashMap<String, bool> = HashMap::new();
        for (key, v) in flagsx.iter() {
            flx.insert(key.extract()?, v.is_truthy()?);
        }
        let (bullet, list_pat) = (bullet.to_string(), list_pat.to_string());
        let res = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| -> R<crate::val::V> {
            let t0 = std::time::Instant::now();
            let (out, pi) = run_page(self, i)?;
            xmain::add_time("p4_interp", t0.elapsed().as_secs_f64());
            let t1 = std::time::Instant::now();
            let ki = page::build_kernel_in(&self.doc, pi, &out, true, flx.get("pdfbasebox").copied().unwrap_or(false))?;
            let fw = page::page_font_weights(&self.doc, pi, flx.get("pdfstemv").copied().unwrap_or(true))?;
            xmain::add_time("p4_build", t1.elapsed().as_secs_f64());
            let host = Host4 { gray, dct, py, doc: &self.doc, refs: &ki.img_refs, decoded: &self.decoded_imgs };
            geom::set_cfg(fl, HashMap::new(), bullet, jamo, &list_pat);
            xmain::set_hcx(flx);
            Ok(xmain::extract_page(xmain::PageIn { chars: ki.chars, objs: ki.objs, imgs: ki.imgs, w: ki.w, h: ki.h, fw, pno: pi.pno }, &host))
        }));
        match res {
            Ok(Ok(v)) => {
                let mut pm = HashMap::new();
                Ok(Some(crate::to_py(py, &v, &mut pm)?))
            }
            Ok(Err(e)) => {
                note(&e);
                Ok(None)
            }
            Err(_) => {
                LAST_BAIL.with(|l| *l.borrow_mut() = "panic".to_string());
                Ok(None)
            }
        }
    }
}

pub fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<RsDoc>()?;
    m.add_function(wrap_pyfunction!(pdf4_open, m)?)?;
    m.add_function(wrap_pyfunction!(pdf4_last_bail, m)?)?;
    Ok(())
}

pub mod e2e_glue;

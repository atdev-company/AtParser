// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
pub mod doc_a;
pub mod doc_b;
pub mod doc_c;
pub mod doc_d;
pub mod doc_e;
pub mod doc_f;
pub mod doc_main;
pub mod geom;
pub mod h;
pub mod layout;
pub mod lex;
pub mod nfkc;
pub mod pyre;
pub mod st;
pub mod typeset;
pub mod unitab3;
pub mod xf;
pub mod xf2;
pub mod xg;
pub mod xg2;
pub mod xp;
pub mod xq;
pub mod xm;
pub mod xmain;
pub mod xt;

use crate::val::V;
use pyo3::prelude::*;
use pyo3::types::{PyBool, PyDict, PyFloat, PyInt, PyList, PyString, PyTuple};
use std::collections::HashMap;

struct Bail;
fn from_py(o: &Bound<'_, PyAny>, memo: &mut HashMap<usize, V>) -> Result<V, Bail> {
    if o.is_none() {
        return Ok(V::None);
    }
    if o.is_exact_instance_of::<PyBool>() {
        return Ok(V::Bool(o.extract::<bool>().map_err(|_| Bail)?));
    }
    if o.is_exact_instance_of::<PyInt>() {
        return Ok(V::Int(o.extract::<i64>().map_err(|_| Bail)?));
    }
    if o.is_instance_of::<PyFloat>() {
        return Ok(V::Float(o.extract::<f64>().map_err(|_| Bail)?));
    }
    if o.is_exact_instance_of::<PyString>() {
        let s: String = o.extract().map_err(|_| Bail)?;
        return Ok(V::Str(std::rc::Rc::from(s.as_str())));
    }
    let id = o.as_ptr() as usize;
    if let Some(v) = memo.get(&id) {
        return Ok(v.clone());
    }
    if let Ok(d) = o.cast_exact::<PyDict>() {
        let out = crate::val::dict(vec![]);
        memo.insert(id, out.clone());
        for (k, v) in d.iter() {
            if !k.is_exact_instance_of::<PyString>() {
                return Err(Bail);
            }
            let ks: String = k.extract().map_err(|_| Bail)?;
            let vv = from_py(&v, memo)?;
            if let V::Dict(m) = &out {
                m.borrow_mut().push((h::key(&ks), vv));
            }
        }
        return Ok(out);
    }
    if let Ok(l) = o.cast_exact::<PyList>() {
        let out = crate::val::list(vec![]);
        memo.insert(id, out.clone());
        for x in l.iter() {
            let xv = from_py(&x, memo)?;
            out.push(xv);
        }
        return Ok(out);
    }
    if let Ok(t) = o.cast_exact::<PyTuple>() {
        let mut items = vec![];
        for x in t.iter() {
            items.push(from_py(&x, memo)?);
        }
        let v = crate::val::tuple(items);
        memo.insert(id, v.clone());
        return Ok(v);
    }
    Err(Bail)
}
pub use h::*;

#[pyfunction]
#[allow(clippy::too_many_arguments)]
pub fn pdf_doc_stage<'py>(
    py: Python<'py>,
    raw: &Bound<'py, PyList>,
    n: i64,
    file_name: &str,
    outline: &Bound<'py, PyList>,
    flags: &Bound<'py, PyDict>,
    flags163: &Bound<'py, PyDict>,
    bullet: &str,
    jamo: bool,
    list_pat: &str,
    iconfig_area: f64,
    figvlm: bool,
) -> PyResult<Option<Bound<'py, PyAny>>> {
    let mut memo: HashMap<usize, V> = HashMap::new();
    let rawv = match from_py(raw.as_any(), &mut memo) {
        Ok(v) => v,
        Err(_) => return Ok(None),
    };
    let mut ol: Vec<(i64, String, Option<i64>)> = vec![];
    for t in outline.iter() {
        let tt = t.cast::<PyTuple>()?;
        let lvl: i64 = tt.get_item(0)?.extract()?;
        let title: String = tt.get_item(1)?.extract()?;
        let pg = tt.get_item(2)?;
        ol.push((lvl, title, if pg.is_none() { None } else { Some(pg.extract()?) }));
    }
    let mut fl: HashMap<String, bool> = HashMap::new();
    for (k, v) in flags.iter() {
        fl.insert(k.extract()?, v.is_truthy()?);
    }
    let mut fl163: HashMap<String, bool> = HashMap::new();
    for (k, v) in flags163.iter() {
        fl163.insert(k.extract()?, v.is_truthy()?);
    }
    let bullet = bullet.to_string();
    let list_pat = list_pat.to_string();
    let file_name = file_name.to_string();
    let res = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
        geom::set_cfg(fl, fl163, bullet, jamo, &list_pat);
        let raw_pages = rawv.seq();
        doc_main::build(doc_main::Inp { raw: raw_pages, n, file_name, outline: ol, iconfig_area, figvlm })
    }));
    let out = match res {
        Ok(o) => o,
        Err(e) => {
            if std::env::var("ATPARSER_RS_PANICMSG").is_ok() {
                let m = e.downcast_ref::<&str>().map(|s| s.to_string()).or_else(|| e.downcast_ref::<String>().cloned()).unwrap_or_default();
                eprintln!("pdf_doc_stage panic: {} @ {}", m, LASTPANIC.with(|l| l.borrow().clone()));
            }
            return Ok(None);
        }
    };
    let mut pm = HashMap::new();
    let doc = crate::to_py(py, &out.doc, &mut pm)?;
    let mk = |v: &Vec<(i64, String)>| -> PyResult<Bound<'py, PyAny>> {
        let l = PyList::empty(py);
        for (p, s) in v {
            l.append(PyTuple::new(py, [p.into_pyobject(py)?.into_any(), s.as_str().into_pyobject(py)?.into_any()])?)?;
        }
        Ok(l.into_any())
    };
    let soft = PyList::empty(py);
    for p in &out.soft {
        soft.append(*p)?;
    }
    let r = PyTuple::new(py, [doc, mk(&out.page_mds)?, mk(&out.page_mds_x)?, soft.into_any()])?;
    Ok(Some(r.into_any()))
}

thread_local! {
    static LASTPANIC: std::cell::RefCell<String> = std::cell::RefCell::new(String::new());
}

fn fnum(o: &Bound<'_, PyAny>) -> Option<f64> {
    if o.is_exact_instance_of::<PyFloat>() {
        return o.extract::<f64>().ok();
    }
    if o.is_exact_instance_of::<PyInt>() && !o.is_exact_instance_of::<PyBool>() {
        return o.extract::<i64>().ok().map(|i| i as f64);
    }
    if o.is_instance_of::<PyFloat>() {
        return o.extract::<f64>().ok();
    }
    None
}
fn dkey<'py>(d: &Bound<'py, PyDict>, k: &Bound<'py, PyString>) -> Option<Bound<'py, PyAny>> {
    d.get_item(k).ok().flatten()
}
fn read_col(o: &Bound<'_, PyAny>) -> xm::Col {
    if o.is_none() {
        return xm::Col::None;
    }
    if let Some(f) = fnum(o) {
        return xm::Col::N(f);
    }
    if let Ok(t) = o.cast::<PyTuple>() {
        let mut v = vec![];
        for x in t.iter() {
            match fnum(&x) {
                Some(f) => v.push(f),
                None => return xm::Col::Bad,
            }
        }
        return xm::Col::Seq(v);
    }
    if let Ok(t) = o.cast::<PyList>() {
        let mut v = vec![];
        for x in t.iter() {
            match fnum(&x) {
                Some(f) => v.push(f),
                None => return xm::Col::Bad,
            }
        }
        return xm::Col::Seq(v);
    }
    xm::Col::Bad
}
struct PyHost<'py> {
    py: Python<'py>,
    gray: Bound<'py, PyAny>,
    blank: Bound<'py, PyAny>,
    sig: Bound<'py, PyAny>,
}
impl<'py> xf::Host for PyHost<'py> {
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
        self.blank.call1((i,)).ok().and_then(|r| r.is_truthy().ok()).unwrap_or(false)
    }
    fn flat_masked(&self, i: usize) -> bool {
        self.blank.call1((i, true)).ok().and_then(|r| r.is_truthy().ok()).unwrap_or(false)
    }
    fn img_sig(&self, i: usize) -> Option<String> {
        let r = self.sig.call1((i,)).ok()?;
        if r.is_none() { None } else { r.extract::<String>().ok() }
    }
}
#[pyfunction]
#[allow(clippy::too_many_arguments)]
pub fn pdf_extract_page<'py>(
    py: Python<'py>,
    chars: &Bound<'py, PyList>,
    objs: &Bound<'py, PyList>,
    images: &Bound<'py, PyList>,
    w: f64,
    h: f64,
    fw: &Bound<'py, PyDict>,
    pno: i64,
    flags: &Bound<'py, PyDict>,
    flagsx: &Bound<'py, PyDict>,
    bullet: &str,
    jamo: bool,
    list_pat: &str,
    gray: Bound<'py, PyAny>,
    blank: Bound<'py, PyAny>,
    sig: Bound<'py, PyAny>,
) -> PyResult<Option<Bound<'py, PyAny>>> {
    let t_start = std::time::Instant::now();
    if !(w.is_finite() && h.is_finite() && w > 0.0 && h > 0.0) {
        return Ok(None);
    }
    let k = |s: &str| PyString::new(py, s);
    let (kx0, kx1, ktop, kbottom, ksize, ktext, kfont, kup, kmat, krender, kcol) = (k("x0"), k("x1"), k("top"), k("bottom"), k("size"), k("text"), k("fontname"), k("upright"), k("matrix"), k("render"), k("non_stroking_color"));
    let mut cv: Vec<xm::Ch> = Vec::with_capacity(chars.len());
    for c in chars.iter() {
        let d = match c.cast_exact::<PyDict>() {
            Ok(d) => d,
            Err(_) => return Ok(None),
        };
        let g = |key: &Bound<'py, PyString>| -> Option<f64> { fnum(&dkey(d, key)?) };
        let (Some(x0), Some(x1), Some(top), Some(bottom), Some(size)) = (g(&kx0), g(&kx1), g(&ktop), g(&kbottom), g(&ksize)) else { return Ok(None) };
        if !(x0.is_finite() && x1.is_finite() && top.is_finite() && bottom.is_finite() && size.is_finite()) {
            return Ok(None);
        }
        let text = match dkey(d, &ktext) {
            Some(t) if t.is_exact_instance_of::<PyString>() => t.extract::<String>()?,
            _ => return Ok(None),
        };
        let font = match dkey(d, &kfont) {
            Some(t) if t.is_exact_instance_of::<PyString>() => t.extract::<String>()?,
            _ => return Ok(None),
        };
        let upright = match dkey(d, &kup) {
            Some(u) => u.is_truthy()?,
            None => true,
        };
        let matrix = match dkey(d, &kmat) {
            Some(m) if !m.is_none() => {
                let seq: Vec<Bound<'py, PyAny>> = if let Ok(t) = m.cast::<PyTuple>() { t.iter().collect() } else if let Ok(l) = m.cast::<PyList>() { l.iter().collect() } else { return Ok(None) };
                if seq.is_empty() {
                    None
                } else if seq.len() == 6 {
                    let mut a = [0.0; 6];
                    for (i, x) in seq.iter().enumerate() {
                        match fnum(x) {
                            Some(f) => a[i] = f,
                            None => return Ok(None),
                        }
                    }
                    Some(a)
                } else {
                    return Ok(None);
                }
            }
            _ => None,
        };
        let render = match dkey(d, &krender) {
            Some(r) if !r.is_none() => match fnum(&r) {
                Some(f) if f == f.trunc() => Some(f as i64),
                _ => return Ok(None),
            },
            _ => None,
        };
        let col = match dkey(d, &kcol) {
            Some(c) => read_col(&c),
            None => xm::Col::None,
        };
        cv.push(xm::Ch { x0, x1, top, bottom, size, text: std::rc::Rc::from(text.as_str()), font: std::rc::Rc::from(font.as_str()), upright, matrix, render, col, weight: None });
    }
    let (kkind, kbbox, kpts, kstroke, kfill, kwhite, kcolr) = (k("kind"), k("bbox"), k("pts"), k("stroke"), k("fill"), k("white_fill"), k("col"));
    let mut ov: Vec<xg::Obj> = vec![];
    for o in objs.iter() {
        let Ok(d) = o.cast_exact::<PyDict>() else { return Ok(None) };
        let kind = match dkey(d, &kkind).and_then(|x| x.extract::<String>().ok()).as_deref() {
            Some("rect") => 0u8,
            Some("line") => 1,
            Some("curve") => 2,
            _ => return Ok(None),
        };
        let Some(bb) = dkey(d, &kbbox) else { return Ok(None) };
        let bs: Vec<Bound<'py, PyAny>> = if let Ok(t) = bb.cast::<PyTuple>() { t.iter().collect() } else { return Ok(None) };
        if bs.len() != 4 {
            return Ok(None);
        }
        let mut b = [0.0; 4];
        for i in 0..4 {
            match fnum(&bs[i]) {
                Some(f) => b[i] = f,
                None => return Ok(None),
            }
        }
        let mut pts = vec![];
        if let Some(p) = dkey(d, &kpts) {
            for q in p.try_iter()? {
                let q = q?;
                let t = q.cast::<PyTuple>()?;
                if t.len() != 2 {
                    return Ok(None);
                }
                match (fnum(&t.get_item(0)?), fnum(&t.get_item(1)?)) {
                    (Some(a), Some(b2)) => pts.push((a, b2)),
                    _ => return Ok(None),
                }
            }
        }
        let flag = |key: &Bound<'py, PyString>| -> bool { dkey(d, key).map_or(false, |v| v.is_truthy().unwrap_or(false)) };
        let col = dkey(d, &kcolr).and_then(|x| x.extract::<String>().ok()).unwrap_or_default();
        if !b.iter().all(|v| v.is_finite()) || !pts.iter().all(|p| p.0.is_finite() && p.1.is_finite()) {
            return Ok(None);
        }
        ov.push(xg::Obj { kind, b, pts, stroke: flag(&kstroke), fill: flag(&kfill), white: flag(&kwhite), col });
    }
    let (ksr, kx0i) = (k("srcsize"), k("x0"));
    let _ = kx0i;
    let mut imgs: Vec<xf::Img> = vec![];
    for im in images.iter() {
        let Ok(d) = im.cast_exact::<PyDict>() else { return Ok(None) };
        let g = |key: &str| -> Option<f64> { fnum(&dkey(d, &k(key))?) };
        let (Some(a), Some(b), Some(c), Some(e)) = (g("x0"), g("top"), g("x1"), g("bottom")) else { return Ok(None) };
        let src = match dkey(d, &ksr) {
            Some(s) if s.is_truthy()? => {
                let v: Vec<Bound<'py, PyAny>> = if let Ok(t) = s.cast::<PyTuple>() { t.iter().collect() } else if let Ok(l) = s.cast::<PyList>() { l.iter().collect() } else { return Ok(None) };
                if v.len() != 2 {
                    return Ok(None);
                }
                match (fnum(&v[0]), fnum(&v[1])) {
                    (Some(p), Some(q)) => Some((p, q)),
                    _ => return Ok(None),
                }
            }
            _ => None,
        };
        if !(a.is_finite() && b.is_finite() && c.is_finite() && e.is_finite()) || src.map_or(false, |s| !(s.0.is_finite() && s.1.is_finite())) {
            return Ok(None);
        }
        imgs.push(xf::Img { b: [a, b, c, e], src });
    }
    let mut fwm: HashMap<String, f64> = HashMap::new();
    for (key, v) in fw.iter() {
        match (key.extract::<String>(), fnum(&v)) {
            (Ok(a), Some(b)) => {
                fwm.insert(a, b);
            }
            _ => return Ok(None),
        }
    }
    let mut fl: HashMap<String, bool> = HashMap::new();
    for (key, v) in flags.iter() {
        fl.insert(key.extract()?, v.is_truthy()?);
    }
    let mut flx: HashMap<String, bool> = HashMap::new();
    for (key, v) in flagsx.iter() {
        flx.insert(key.extract()?, v.is_truthy()?);
    }
    xmain::add_time("convert_in", t_start.elapsed().as_secs_f64());
    let t_k = std::time::Instant::now();
    let host = PyHost { py, gray, blank, sig };
    let (bullet, list_pat) = (bullet.to_string(), list_pat.to_string());
    let res = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        geom::set_cfg(fl, HashMap::new(), bullet, jamo, &list_pat);
        xmain::set_hcx(flx);
        xmain::extract_page(xmain::PageIn { chars: cv, objs: ov, imgs, w, h, fw: fwm, pno }, &host)
    }));
    let out = match res {
        Ok(o) => o,
        Err(e) => {
            if std::env::var("ATPARSER_RS_PANICMSG").is_ok() {
                let m = e.downcast_ref::<&str>().map(|s| s.to_string()).or_else(|| e.downcast_ref::<String>().cloned()).unwrap_or_default();
                eprintln!("pdf_extract_page panic: {} @ {}", m, LASTPANIC.with(|l| l.borrow().clone()));
            }
            return Ok(None);
        }
    };
    xmain::add_time("kernel_total", t_k.elapsed().as_secs_f64());
    let t_o = std::time::Instant::now();
    let mut pm = HashMap::new();
    let r = crate::to_py(py, &out, &mut pm)?;
    xmain::add_time("convert_out", t_o.elapsed().as_secs_f64());
    Ok(Some(r))
}
#[pyfunction]
pub fn pdf_x_times(py: Python<'_>) -> PyResult<Py<PyAny>> {
    let d = PyDict::new(py);
    xmain::TM.with(|m| {
        for (k, v) in m.borrow().iter() {
            let _ = d.set_item(k, v);
        }
    });
    xmain::TM.with(|m| m.borrow_mut().clear());
    Ok(d.into_any().unbind())
}
pub fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(pdf_x_times, m)?)?;
    m.add_function(wrap_pyfunction!(pdf_extract_page, m)?)?;
    std::panic::set_hook(Box::new(|info| {
        let loc = info.location().map(|l| format!("{}:{}", l.file(), l.line())).unwrap_or_default();
        let bt = if std::env::var("ATPARSER_RS_PANICMSG").map_or(false, |v| v == "bt") { format!(" {}", std::backtrace::Backtrace::force_capture()) } else { String::new() };
        LASTPANIC.with(|x| *x.borrow_mut() = format!("{}{}", loc, bt));
    }));
    m.add_function(wrap_pyfunction!(pdf_doc_stage, m)?)?;
    Ok(())
}

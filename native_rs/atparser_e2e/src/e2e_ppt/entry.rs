// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use super::rd::*;
use super::toir::ToIr;
use crate::bail;
use crate::tir::ir::*;
use crate::tir::sym::sym;
use crate::util::*;
use crate::zipr::Zip;
use pyo3::prelude::*;
use pyo3::types::{PyDict, PyList};
use std::collections::HashMap;
use std::rc::Rc;

pub struct HcMap(pub HashMap<String, bool>);

pub struct PptOut {
    pub ir: Ir,
    pub blocks: LId,
    pub meta: Vec<(String, Option<String>)>,
    pub n_pages: i64,
    pub page_wh: (f64, f64),
    pub warnings: Vec<String>,
    pub notes: LId,
    pub cfg_slides: bool,
    pub chrome: Vec<(String, String)>,
}

fn finish(rd: Read, extra_warning: Option<&str>) -> R<PptOut> {
    let mut ir = Ir::new();
    let (blocks, notes) = {
        let mut t = ToIr::new(&mut ir);
        let mut bv = Vec::with_capacity(rd.blocks.len());
        for b in &rd.blocks {
            bv.push(t.val(b)?);
        }
        let blocks = t.ir.new_list(bv);
        let mut nv = vec![];
        for (pg, tx) in &rd.notes {
            let n = t.ir.new_node(vec![(sym("page"), Val::Int(*pg)), (sym("text"), vstr(tx))]);
            nv.push(Val::Node(n));
        }
        let notes = t.ir.new_list(nv);
        (blocks, notes)
    };
    let mut warnings = rd.warnings;
    if let Some(w) = extra_warning {
        warnings.push(w.to_string());
    }
    Ok(PptOut {
        ir,
        blocks,
        meta: vec![("title".into(), rd.title), ("author".into(), rd.author), ("creation date".into(), None), ("modification date".into(), None)],
        n_pages: std::cmp::max(1, rd.n_slides as i64),
        page_wh: (rd.w, rd.h),
        warnings,
        notes,
        cfg_slides: true,
        chrome: rd.chrome,
    })
}

pub fn read_pptx_file(path: &str, hc: &dyn Hc) -> R<PptOut> {
    read_pptx_z(path, None, hc)
}
pub fn read_pptx_z(path: &str, zip: Option<Rc<Zip>>, hc: &dyn Hc) -> R<PptOut> {
    let mut tt = std::time::Instant::now();
    let z = match zip {
        Some(z) => z,
        None => Rc::new(crate::zipx::open_lazy(path)?),
    };
    crate::pptx::tick("e.zip", &mut tt);
    let mut rd = Rd::from_deck(z, hc, None)?;
    crate::pptx::tick("e.init", &mut tt);
    let r = rd.read()?;
    crate::pptx::tick("e.read", &mut tt);
    let o = finish(r, None);
    crate::pptx::tick("e.toir", &mut tt);
    o
}

pub fn read_ppt(path: &str, hc: &dyn Hc) -> R<PptOut> {
    read_ppt_b(path, None, hc, true)
}

pub fn read_ppt_b(path: &str, bytes: Option<Rc<Vec<u8>>>, hc: &dyn Hc, want_notes: bool) -> R<PptOut> {
    for k in ["ATPARSER_PPT_EMB", "ATPARSER_PPT_AF_TOL", "ATPARSER_LEGACY_NATIVE"] {
        if std::env::var_os(k).map_or(false, |v| !v.is_empty()) {
            bail!("ppt env switch");
        }
    }
    if crate::util::figvlm_on() {
        bail!("ppt env switch");
    }
    if !(hc.on("pptown") && hc.on("ppttabflag") && hc.on("odfchartfmt")) {
        bail!("ppt rule switched off");
    }
    if std::env::var("ATPARSER_PPT_NATIVE").map_or(false, |v| v == "0") {
        bail!("ppt native off");
    }
    let raw: Rc<Vec<u8>> = match bytes {
        Some(b) => b,
        None => match std::fs::read(path) {
            Ok(r) => Rc::new(r),
            Err(_) => bail!("io"),
        },
    };
    crate::pptbuild::build::set_autofit_native(std::env::var("ATPARSER_PPT_AUTOFIT").map_or(false, |v| v == "native" || v == "grow" || v == "lo2"));
    crate::pptbuild::build::set_lo_mode_enabled(std::env::var("ATPARSER_PPT_AUTOFIT").map_or(false, |v| v == "lo2"));
    crate::pptbuild::build::enable_autofit_grow(std::env::var("ATPARSER_PPT_AUTOFIT").map_or(false, |v| v == "grow"));
    crate::docbuild::LASTERR.with(|l| l.borrow_mut().clear());
    let emb = |_p: &str, _r: &[u8]| -> crate::docbuild::R<()> { Err(crate::docbuild::er(crate::docbuild::Er::B, file!(), line!())) };
    let mut tt = std::time::Instant::now();
    let (parts, deck) = match crate::pptbuild::build::ppt_for_reader(&raw, &emb, want_notes) {
        Ok(p) => p,
        Err(e) => bail!(format!("ppt build {:?} {}", e, crate::docbuild::LASTERR.with(|l| l.borrow().clone()))),
    };
    crate::pptx::tick("p.build", &mut tt);
    let z = Rc::new(Zip::from_parts(parts));
    crate::pptx::tick("p.zip", &mut tt);
    let mut rd = Rd::from_deck(z, hc, Some(deck))?;
    crate::pptx::tick("p.init", &mut tt);
    let r = rd.read()?;
    crate::pptx::tick("p.read", &mut tt);
    let o = finish(r, Some("native PowerPoint reader (ppt)"));
    crate::pptx::tick("p.toir", &mut tt);
    o
}

thread_local! {
    static LAST: std::cell::RefCell<String> = std::cell::RefCell::new(String::new());
}
#[pyfunction]
pub fn e2e_ppt_last() -> String {
    LAST.with(|l| l.borrow().clone())
}
#[pyfunction]
pub fn e2e_ppt_flag_names() -> Vec<String> {
    let mut v: Vec<String> = crate::pptx::core::FLAG_NAMES.iter().map(|x| x.to_string()).collect();
    v.extend(TAIL_FLAG_NAMES.iter().map(|x| x.to_string()));
    for n in ["pptnestnote", "pptnestind", "pptstarsp", "pptlead", "pptlead2", "pptleadtab"] {
        v.push(n.to_string());
    }
    v
}

#[pyfunction]
pub fn e2e_ppt_read_py<'py>(py: Python<'py>, path: &str, fmt: &str, flags: &Bound<'py, PyDict>) -> PyResult<Option<Bound<'py, PyAny>>> {
    let mut m = HashMap::new();
    for (k, v) in flags.iter() {
        m.insert(k.extract::<String>()?, v.extract::<bool>()?);
    }
    let hc = HcMap(m);
    let res = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match fmt {
        "pptx" => read_pptx_file(path, &hc),
        "ppt" => read_ppt(path, &hc),
        _ => Err(Bail("fmt".into())),
    }));
    let mut o = match res {
        Ok(Ok(o)) => o,
        Ok(Err(e)) => {
            LAST.with(|l| *l.borrow_mut() = e.0);
            return Ok(None);
        }
        Err(_) => {
            LAST.with(|l| *l.borrow_mut() = "panic".into());
            return Ok(None);
        }
    };
    LAST.with(|l| l.borrow_mut().clear());
    let d = PyDict::new(py);
    let bl = o.ir.to_py(py, &Val::List(o.blocks))?;
    d.set_item("blocks", bl)?;
    let meta = PyDict::new(py);
    for (k, v) in &o.meta {
        meta.set_item(k, v)?;
    }
    d.set_item("meta", meta)?;
    d.set_item("n_pages", o.n_pages)?;
    d.set_item("page_wh", o.page_wh)?;
    d.set_item("comments", PyList::empty(py))?;
    d.set_item("warnings", PyList::new(py, &o.warnings)?)?;
    let notes = o.ir.to_py(py, &Val::List(o.notes))?;
    d.set_item("notes", notes)?;
    let cfg = PyDict::new(py);
    cfg.set_item("implicit_headings", false)?;
    cfg.set_item("slides", o.cfg_slides)?;
    d.set_item("cfg", cfg)?;
    d.set_item("chrome", PyList::new(py, o.chrome.iter().map(|(a, b)| (a.clone(), b.clone())).collect::<Vec<_>>())?)?;
    Ok(Some(d.into_any()))
}

#[pyfunction]
pub fn e2e_ppt_time(path: &str, fmt: &str, flags: &Bound<'_, PyDict>, reps: usize) -> PyResult<(f64, f64)> {
    let mut m = HashMap::new();
    for (k, v) in flags.iter() {
        m.insert(k.extract::<String>()?, v.extract::<bool>()?);
    }
    let hc = HcMap(m);
    let mut best = f64::MAX;
    let mut tot = 0.0;
    for _ in 0..reps {
        let t = std::time::Instant::now();
        let r = match fmt {
            "pptx" => read_pptx_file(path, &hc),
            _ => read_ppt(path, &hc),
        };
        let e = t.elapsed().as_secs_f64();
        if r.is_err() {
            return Ok((-1.0, -1.0));
        }
        best = best.min(e);
        tot += e;
    }
    Ok((best, tot / reps as f64))
}

pub fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(e2e_ppt_read_py, m)?)?;
    m.add_function(wrap_pyfunction!(e2e_ppt_last, m)?)?;
    m.add_function(wrap_pyfunction!(e2e_ppt_time, m)?)?;
    m.add_function(wrap_pyfunction!(e2e_ppt_flag_names, m)?)?;
    Ok(())
}

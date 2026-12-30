// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-FileCopyrightText: Copyright (c) 2004-2016 Yusuke Shinyama
// SPDX-FileCopyrightText: Copyright (c) 2015 Jeremy Singer-Vine
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0 AND MIT
// Derived from pdfminer.six (MIT, (c) Yusuke Shinyama) and pdfplumber (MIT, (c) Jeremy Singer-Vine), translated to Rust. See THIRD_PARTY_NOTICES.
use super::*;
use crate::e2e::pdf::pdfium;
use crate::e2e::pdf::prefetch::{Prefetch, Take};
use std::sync::Arc;
use crate::val::V;

thread_local! {
    static PROBE: Cell<u32> = const { Cell::new(0) };
}

pub struct HostR<'a> {
    pub probed: &'a RefCell<std::collections::HashMap<u32, u8>>,
    pub worker: u8,
    pub doc: &'a doc::Doc,
    pub refs: &'a [page::ImgRef],
    pub pdfium: &'a RefCell<Option<pdfium::Doc>>,
    pub pdfium_lib: &'static pdfium::Lib,
    pub data: &'a Arc<Vec<u8>>,
    pub pre: Option<&'a Prefetch>,
    pub ix: usize,
    pub box_ok: bool,
    pub bail: &'a Cell<bool>,
    pub cache: RefCell<Option<(i64, Arc<pdfium::GrayBuf>)>>,
    pub lazy: RefCell<Option<(i64, Arc<pdfium::GrayBuf>, *mut u8)>>,
}

impl<'a> HostR<'a> {
    fn loaded(&self, st: &super::obj::Stream) -> bool {
        match st.objid.and_then(|id| self.probed.borrow().get(&id).copied()) {
            Some(bits) => bits & (1 << self.worker) != 0,
            None => st.data.get().is_some(),
        }
    }
    fn decoded(&self, st: &super::obj::Stream) {
        if let Some(id) = st.objid {
            *self.probed.borrow_mut().entry(id).or_insert(0) |= 1 << self.worker;
        }
    }
}

impl<'a> xf::Host for HostR<'a> {
    fn gray(&self, dpi: i64) -> Option<xf::Gray> {
        if !self.box_ok {
            { PROBE.with(|p| p.set(line!())); self.bail.set(true) };
            return None;
        }
        if dpi == 0 {
            { PROBE.with(|p| p.set(line!())); self.bail.set(true) };
            return None;
        }
        if let Some((d, g)) = &*self.cache.borrow() {
            if *d == dpi {
                return Some(xf::Gray { h: g.h, w: g.w, ptr: g.px.as_ptr(), keep: None, own: Some(g.clone()) });
            }
        }
        if let Some(pre) = self.pre {
            let tw = std::time::Instant::now();
            let tk = pre.take(self.ix, dpi);
            crate::e2e::pdf::prof("wait", tw);
            if let Take::Got(r) = tk {
                return match r {
                    Some(g) if g.w > 0 && g.h > 0 => {
                        *self.cache.borrow_mut() = Some((dpi, g.clone()));
                        Some(xf::Gray { h: g.h, w: g.w, ptr: g.px.as_ptr(), keep: None, own: Some(g) })
                    }
                    _ => {
                        { PROBE.with(|p| p.set(line!())); self.bail.set(true) };
                        None
                    }
                };
            }
        }
        if self.pdfium.borrow().is_none() {
            match pdfium::Doc::open(self.pdfium_lib, self.data.clone()) {
                Some(d) => *self.pdfium.borrow_mut() = Some(d),
                None => {
                    { PROBE.with(|p| p.set(line!())); self.bail.set(true) };
                    return None;
                }
            }
        }
        let t0 = std::time::Instant::now();
        let g = self.pdfium.borrow().as_ref().unwrap().gray(self.ix, dpi as f64);
        crate::e2e::pdf::prof("render", t0);
        match g {
            Some(g) if g.w > 0 && g.h > 0 => {
                let g = Arc::new(g);
                *self.cache.borrow_mut() = Some((dpi, g.clone()));
                Some(xf::Gray { h: g.h, w: g.w, ptr: g.px.as_ptr(), keep: None, own: Some(g) })
            }
            _ => {
                { PROBE.with(|p| p.set(line!())); self.bail.set(true) };
                None
            }
        }
    }
    fn gray_lazy(&self, dpi: i64) -> Option<xf::Gray> {
        if !self.box_ok || dpi == 0 || std::env::var_os("ATPARSER_E2E_NOLAZY").is_some() {
            return self.gray(dpi);
        }
        if let Some((d, _)) = &*self.cache.borrow() {
            if *d == dpi {
                return self.gray(dpi);
            }
        }
        if let Some(pre) = self.pre {
            if pre.has(self.ix, dpi) {
                return self.gray(dpi);
            }
        }
        if self.pdfium.borrow().is_none() {
            match pdfium::Doc::open(self.pdfium_lib, self.data.clone()) {
                Some(d) => *self.pdfium.borrow_mut() = Some(d),
                None => {
                    { PROBE.with(|p| p.set(line!())); self.bail.set(true) };
                    return None;
                }
            }
        }
        let t0 = std::time::Instant::now();
        let g = self.pdfium.borrow().as_ref().unwrap().gray_lazy(self.ix, dpi as f64);
        crate::e2e::pdf::prof("lazy", t0);
        match g {
            Some(mut g) if g.w > 0 && g.h > 0 => {
                let wp = g.px.as_mut_ptr();
                let g = Arc::new(g);
                *self.lazy.borrow_mut() = Some((dpi, g.clone(), wp));
                Some(xf::Gray { h: g.h, w: g.w, ptr: g.px.as_ptr(), keep: None, own: Some(g) })
            }
            _ => {
                { PROBE.with(|p| p.set(line!())); self.bail.set(true) };
                None
            }
        }
    }
    fn need_rows(&self, g: &xf::Gray, rows: &[(usize, usize)]) {
        let lz = self.lazy.borrow();
        let Some((dpi, buf, wp)) = &*lz else { return };
        if buf.px.as_ptr() != g.ptr || rows.is_empty() {
            return;
        }
        let h = buf.h;
        let mut r: Vec<(usize, usize)> = rows.iter().copied().filter(|&(a, b)| a < b).collect();
        r.sort();
        let gap: usize = std::env::var("ATPARSER_E2E_GAP").ok().and_then(|s| s.parse().ok()).unwrap_or(16);
        let mut m: Vec<(usize, usize)> = vec![];
        for (a, b) in r {
            match m.last_mut() {
                Some(l) if a <= l.1 + gap => l.1 = l.1.max(b),
                _ => m.push((a, b)),
            }
        }
        let tot: usize = m.iter().map(|e| e.1 - e.0).sum();
        let full = tot * 10 > h * 7;
        if std::env::var_os("ATPARSER_E2E_PROF").is_some() {
            eprintln!("lazy rows: {} strips cover {}/{} rows ({}%) full={}", m.len(), tot, h, tot * 100 / h, full);
        }
        if full {
            m = vec![(0, h)];
        }
        let t0 = std::time::Instant::now();
        let ok = self.pdfium.borrow().as_ref().unwrap().render_rows(self.ix, *dpi as f64, *wp, &m);
        crate::e2e::pdf::prof("render", t0);
        if !ok {
            { PROBE.with(|p| p.set(line!())); self.bail.set(true) };
        } else if full {
            *self.cache.borrow_mut() = Some((*dpi, buf.clone()));
        }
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
        if self.loaded(st) {
            return false;
        }
        let raw = &st.raw;
        if raw.len() as f64 > 0.02 * w * h {
            return false;
        }
        let flt = st.attrs.get("Filter");
        if filter_has(flt, "DCT") {
            if self.doc.crypt.borrow().is_some() {
                return false;
            }
            return match super::jpegprobe::jpeg_blank(raw) {
                Ok(b) => b,
                Err(_) => {
                    { PROBE.with(|p| p.set(line!())); self.bail.set(true) };
                    false
                }
            };
        }
        if filter_has(flt, "Flate") || filter_has(flt, "LZW") {
            let data = match self.doc.stream_data(st) {
                Ok(d) => d,
                Err(_) => {
                    { PROBE.with(|p| p.set(line!())); self.bail.set(true) };
                    return false;
                }
            };
            self.decoded(st);
            return data.len() >= 64 && data.iter().all(|&b| b == data[0]);
        }
        false
    }
    fn flat_masked(&self, i: usize) -> bool {
        let r = &self.refs[i];
        let st = &r.stream;
        let (w, h) = r.srcsize;
        if w * h < 1024.0 || st.attrs.get("SMask").is_none() || st.attrs.get("ImageMask").map_or(false, truthy) {
            return false;
        }
        let loaded = self.loaded(st);
        let raw = &st.raw;
        if !loaded && raw.len() as f64 > 0.02 * w * h {
            return false;
        }
        let flt = st.attrs.get("Filter");
        if filter_has(flt, "DCT") {
            if loaded {
                return false;
            }
            if self.doc.crypt.borrow().is_some() {
                { PROBE.with(|p| p.set(line!())); self.bail.set(true) };
                return false;
            }
            return match super::jpegprobe::jpeg_blank(raw) {
                Ok(b) => b,
                Err(_) => {
                    { PROBE.with(|p| p.set(line!())); self.bail.set(true) };
                    false
                }
            };
        }
        if filter_has(flt, "Flate") || filter_has(flt, "LZW") {
            let Ok(data) = self.doc.stream_data(st) else {
                { PROBE.with(|p| p.set(line!())); self.bail.set(true) };
                return false;
            };
            self.decoded(st);
            let px = (w * h) as usize;
            let mut n = data.len() / px;
            if !(1..=4).contains(&n) || data.len() != n * px {
                n = 1;
            }
            return data.len() >= 64 && data.len() % n == 0 && data.chunks(n).all(|c| c == &data[..n]);
        }
        false
    }
    fn img_sig(&self, i: usize) -> Option<String> {
        let r = &self.refs[i];
        if self.loaded(&r.stream) {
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

pub struct PdfCtx {
    pub rd: RsDoc,
    pub data: Arc<Vec<u8>>,
    pub pdfium: RefCell<Option<pdfium::Doc>>,
    pub pre: RefCell<Option<Prefetch>>,
    pub lib: &'static pdfium::Lib,
    probed: RefCell<std::collections::HashMap<u32, u8>>,
    pub workers: Cell<usize>,
}

pub fn open_bytes(bytes: Rc<Vec<u8>>, cmap_dir: &str, lib: &'static pdfium::Lib) -> R<PdfCtx> {
    cmap::CMAP_DIR.with(|d| {
        let mut d = d.borrow_mut();
        if *d != cmap_dir {
            *d = cmap_dir.to_string();
        }
    });
    let data = Arc::new((*bytes).clone());
    let doc = doc::Doc::open(bytes)?;
    let pages = page::build_pages(&doc)?;
    Ok(PdfCtx { rd: RsDoc { doc, fm: font::FontMgr::new(), pages, decoded_imgs: RefCell::new(vec![]), sticky: Cell::new(false), actual_on: Cell::new(false), actual: Default::default() }, data, pdfium: RefCell::new(None), pre: RefCell::new(None), lib, probed: Default::default(), workers: Cell::new(2) })
}

pub struct Prep {
    i: usize,
    pno: i64,
    ki: page::KernelIn,
    fw: HashMap<String, f64>,
    box_ok: bool,
    pred: Vec<i64>,
}

impl PdfCtx {
    pub fn npages(&self) -> usize {
        self.rd.pages.len()
    }
    pub fn metadata(&self) -> R<Vec<(String, meta::MV)>> {
        meta::metadata(&self.rd.doc)
    }
    pub fn outline(&self) -> R<Vec<(i64, String, Option<i64>)>> {
        meta::outline(&self.rd.doc, &self.rd.pages)
    }
    pub fn encrypted(&self) -> bool {
        self.rd.doc.crypt.borrow().is_some()
    }
    pub fn set_actualtext(&self) {
        self.rd.actual_on.set(true);
    }
    pub fn prepare(&self, i: usize, prefetch: bool, level: bool, stemv: bool) -> R<Prep> {
        let t0 = std::time::Instant::now();
        let (out, pi) = run_page(&self.rd, i)?;
        crate::e2e::pdf::prof("interp", t0);
        let t0 = std::time::Instant::now();
        let ki = page::build_kernel_in(&self.rd.doc, pi, &out, true, level)?;
        crate::e2e::pdf::prof("build", t0);
        let t0 = std::time::Instant::now();
        let fw = page::page_font_weights(&self.rd.doc, pi, stemv)?;
        crate::e2e::pdf::prof("fweights", t0);
        let t0 = std::time::Instant::now();
        let box_ok = pi.mediabox == pi.cropbox && pi.cropbox[2] - pi.cropbox[0] != 0.0;
        let pred = if box_ok && prefetch && std::env::var_os("ATPARSER_E2E_NOPRE").is_none() { predict(&ki) } else { vec![] };
        if !pred.is_empty() {
            let mut pre = self.pre.borrow_mut();
            if pre.is_none() {
                *pre = Prefetch::start(self.lib, self.data.clone());
            }
            if let Some(p) = pre.as_ref() {
                for &d in &pred {
                    p.submit(i, d);
                }
            }
        }
        crate::e2e::pdf::prof("prep2", t0);
        Ok(Prep { i, pno: pi.pno, ki, fw, box_ok, pred })
    }
    #[allow(clippy::too_many_arguments)]
    pub fn finish(&self, p: Prep, fl: HashMap<String, bool>, flx: HashMap<String, bool>, bullet: &str, jamo: bool, list_pat: &str, typeset: (bool, bool, bool), bail: &Cell<bool>) -> R<V> {
        let Prep { i, pno, ki, fw, box_ok, pred } = p;
        let _ = pred;
        let pre = self.pre.borrow();
        let worker = if self.workers.get() > 1 && self.rd.pages.len() >= 4 { (i % self.workers.get()) as u8 } else { 0 };
        let host = HostR { probed: &self.probed, worker, doc: &self.rd.doc, refs: &ki.img_refs, pdfium: &self.pdfium, pdfium_lib: self.lib, data: &self.data, pre: pre.as_ref(), ix: i, box_ok, bail, cache: RefCell::new(None), lazy: RefCell::new(None) };
        geom::set_cfg(fl, HashMap::new(), bullet.to_string(), jamo, list_pat);
        let rows = flx.get("pdffieldrows").copied().unwrap_or(false);
        xmain::set_hcx(flx);
        let tf = std::time::Instant::now();
        let chars = if typeset.0 || typeset.1 || typeset.2 { ki.chars.clone() } else { vec![] };
        let v = xmain::extract_page(xmain::PageIn { chars: ki.chars, objs: ki.objs, imgs: ki.imgs, w: ki.w, h: ki.h, fw, pno }, &host);
        crate::e2e::pdf::prof("kernel", tf);
        if bail.get() {
            return bl(&format!("probe l{}", PROBE.with(|p| p.get())));
        }
        if rows && std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| crate::e2e::pdfglue::rows::read_rows(&v))).is_err() {
            return bl("e2e: fieldrows");
        }
        if typeset.0 || typeset.1 || typeset.2 {
            let tf = std::time::Instant::now();
            let r = crate::pdf2::typeset::plan(&v, typeset.0, typeset.1, typeset.2).and_then(|p| if p.is_empty() { Ok(()) } else { p.apply(&chars) });
            if r.is_err() {
                return bl("e2e: typeset");
            }
            crate::e2e::pdf::prof("typeset", tf);
        }
        Ok(v)
    }
    pub fn end(&self) {
        *self.pre.borrow_mut() = None;
    }
}
pub fn predict(ki: &page::KernelIn) -> Vec<i64> {
    let mut v = vec![];
    if ki.objs.len() >= 40 {
        v.push(108);
    }
    v
}

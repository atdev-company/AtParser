// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use std::cell::RefCell;
use std::ffi::{c_char, c_int, c_void, CString};
use std::sync::{Arc, Mutex, OnceLock};

pub static LOCK: Mutex<()> = Mutex::new(());

#[link(name = "dl")]
extern "C" {
    fn dlopen(path: *const c_char, flags: c_int) -> *mut c_void;
    fn dlsym(h: *mut c_void, name: *const c_char) -> *mut c_void;
}

#[repr(C)]
struct LibConfig {
    version: c_int,
    user_font_paths: *const *const c_char,
    isolate: *mut c_void,
    v8_slot: u32,
}

#[allow(non_snake_case)]
pub struct Lib {
    init: unsafe extern "C" fn(*const LibConfig),
    load_mem64: unsafe extern "C" fn(*const c_void, usize, *const c_char) -> *mut c_void,
    page_count: unsafe extern "C" fn(*mut c_void) -> c_int,
    load_page: unsafe extern "C" fn(*mut c_void, c_int) -> *mut c_void,
    page_w: unsafe extern "C" fn(*mut c_void) -> f32,
    page_h: unsafe extern "C" fn(*mut c_void) -> f32,
    bm_create: unsafe extern "C" fn(c_int, c_int, c_int, *mut c_void, c_int) -> *mut c_void,
    bm_fill: unsafe extern "C" fn(*mut c_void, c_int, c_int, c_int, c_int, u32) -> c_int,
    bm_destroy: unsafe extern "C" fn(*mut c_void),
    render: unsafe extern "C" fn(*mut c_void, *mut c_void, c_int, c_int, c_int, c_int, c_int, c_int),
    close_page: unsafe extern "C" fn(*mut c_void),
    close_doc: unsafe extern "C" fn(*mut c_void),
}

static LIB: OnceLock<Option<Lib>> = OnceLock::new();

pub fn lib(path: &str) -> Option<&'static Lib> {
    LIB.get_or_init(|| unsafe {
        let p = CString::new(path).ok()?;
        let h = dlopen(p.as_ptr(), 2  );
        if h.is_null() {
            return None;
        }
        macro_rules! sym {
            ($n:expr) => {{
                let s = CString::new($n).unwrap();
                let f = dlsym(h, s.as_ptr());
                if f.is_null() {
                    return None;
                }
                std::mem::transmute(f)
            }};
        }
        let l = Lib {
            init: sym!("FPDF_InitLibraryWithConfig"),
            load_mem64: sym!("FPDF_LoadMemDocument64"),
            page_count: sym!("FPDF_GetPageCount"),
            load_page: sym!("FPDF_LoadPage"),
            page_w: sym!("FPDF_GetPageWidthF"),
            page_h: sym!("FPDF_GetPageHeightF"),
            bm_create: sym!("FPDFBitmap_CreateEx"),
            bm_fill: sym!("FPDFBitmap_FillRect"),
            bm_destroy: sym!("FPDFBitmap_Destroy"),
            render: sym!("FPDF_RenderPageBitmap"),
            close_page: sym!("FPDF_ClosePage"),
            close_doc: sym!("FPDF_CloseDocument"),
        };
        let cfg = LibConfig { version: 2, user_font_paths: std::ptr::null(), isolate: std::ptr::null_mut(), v8_slot: 0 };
        (l.init)(&cfg);
        Some(l)
    })
    .as_ref()
}

thread_local! {
    static BUF: RefCell<Vec<u8>> = RefCell::new(Vec::new());
}

pub struct Doc {
    lib: &'static Lib,
    doc: *mut c_void,
    _data: Arc<Vec<u8>>,
    pages: RefCell<Vec<(usize, *mut c_void)>>,
}
impl Drop for Doc {
    fn drop(&mut self) {
        let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
        unsafe {
            for (_, p) in self.pages.borrow().iter() {
                (self.lib.close_page)(*p);
            }
            (self.lib.close_doc)(self.doc);
        }
    }
}

pub struct GrayBuf {
    pub w: usize,
    pub h: usize,
    pub px: Vec<u8>,
}

impl Doc {
    pub fn open(lib: &'static Lib, data: Arc<Vec<u8>>) -> Option<Doc> {
        let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let _t = std::time::Instant::now();
        unsafe {
            let d = (lib.load_mem64)(data.as_ptr() as *const c_void, data.len(), std::ptr::null());
            if d.is_null() {
                return None;
            }
            if (lib.page_count)(d) < 1 {
                (lib.close_doc)(d);
                return None;
            }
            Some(Doc { lib, doc: d, _data: data, pages: RefCell::new(vec![]) })
        }
    }
    fn page(&self, ix: usize) -> Option<*mut c_void> {
        for (i, p) in self.pages.borrow().iter() {
            if *i == ix {
                return Some(*p);
            }
        }
        let p = unsafe { (self.lib.load_page)(self.doc, ix as c_int) };
        if p.is_null() {
            return None;
        }
        self.pages.borrow_mut().push((ix, p));
        Some(p)
    }

    fn dims(&self, ix: usize, resolution: f64) -> Option<(usize, usize, *mut c_void)> {
        let pg = self.page(ix)?;
        let scale = resolution / 72.0;
        let (pw, ph) = unsafe { ((self.lib.page_w)(pg) as f64, (self.lib.page_h)(pg) as f64) };
        let sw = (pw * scale).ceil();
        let sh = (ph * scale).ceil();
        if !(sw >= 1.0 && sh >= 1.0 && sw < 1.0e5 && sh < 1.0e5) {
            return None;
        }
        Some((sw as usize, sh as usize, pg))
    }
    pub fn gray_lazy(&self, ix: usize, resolution: f64) -> Option<GrayBuf> {
        let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let (w, h, _) = self.dims(ix, resolution)?;
        w.checked_mul(h)?.checked_mul(4)?;
        Some(GrayBuf { w, h, px: vec![0u8; w * h] })
    }
    pub fn render_rows(&self, ix: usize, resolution: f64, dst: *mut u8, rows: &[(usize, usize)]) -> bool {
        let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let Some((w, h, pg)) = self.dims(ix, resolution) else { return false };
        BUF.with(|b| {
            let mut b = b.borrow_mut();
            for &(y0, y1) in rows {
                if y1 <= y0 || y1 > h {
                    return false;
                }
                let sh = y1 - y0;
                let need = w * sh * 4;
                if b.len() < need {
                    *b = Vec::with_capacity(need);
                    unsafe { b.set_len(need) };
                }
                unsafe {
                    let bm = (self.lib.bm_create)(w as c_int, sh as c_int, 4, b.as_mut_ptr() as *mut c_void, (w * 4) as c_int);
                    if bm.is_null() {
                        return false;
                    }
                    if (self.lib.bm_fill)(bm, 0, 0, w as c_int, sh as c_int, 0xFFFF_FFFF) == 0 {
                        (self.lib.bm_destroy)(bm);
                        return false;
                    }
                    (self.lib.render)(bm, pg, 0, -(y0 as c_int), w as c_int, h as c_int, 0, 0x1 | 0x1000 | 0x2000 | 0x4000);
                    (self.lib.bm_destroy)(bm);
                    let out = std::slice::from_raw_parts_mut(dst.add(y0 * w), w * sh);
                    to_gray(&b[..need], out);
                }
            }
            true
        })
    }
    pub fn gray(&self, ix: usize, resolution: f64) -> Option<GrayBuf> {
        let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let tl = std::time::Instant::now();
        let pg = self.page(ix)?;
        let t_load = tl.elapsed().as_secs_f64() * 1000.0;
        super::prof("p_load", tl);
        let scale = resolution / 72.0;
        let (pw, ph) = unsafe { ((self.lib.page_w)(pg) as f64, (self.lib.page_h)(pg) as f64) };
        let sw = (pw * scale).ceil();
        let sh = (ph * scale).ceil();
        if !(sw >= 1.0 && sh >= 1.0 && sw < 1.0e5 && sh < 1.0e5) {
            return None;
        }
        let (w, h) = (sw as usize, sh as usize);
        let need = w.checked_mul(h)?.checked_mul(4)?;
        BUF.with(|b| {
            let mut b = b.borrow_mut();
            if b.len() < need {
                *b = Vec::with_capacity(need);
                unsafe { b.set_len(need) };
            }
            unsafe {
                let bm = (self.lib.bm_create)(w as c_int, h as c_int, 4, b.as_mut_ptr() as *mut c_void, (w * 4) as c_int);
                if bm.is_null() {
                    return None;
                }
                if (self.lib.bm_fill)(bm, 0, 0, w as c_int, h as c_int, 0xFFFF_FFFF) == 0 {
                    (self.lib.bm_destroy)(bm);
                    return None;
                }
                let t0 = std::time::Instant::now();
                (self.lib.render)(bm, pg, 0, 0, w as c_int, h as c_int, 0, 0x1 | 0x1000 | 0x2000 | 0x4000);
                super::prof("p_render", t0);
                if std::env::var_os("ATPARSER_E2E_PROF").is_some() { eprintln!("render ix={} {}x{} dpi={} pdfium {:.1}ms", ix, w, h, resolution, t0.elapsed().as_secs_f64()*1000.0); }
                (self.lib.bm_destroy)(bm);
            }
            let tg = std::time::Instant::now();
            let n = w * h;
            let mut px: Vec<u8> = Vec::with_capacity(n);
            unsafe { px.set_len(n) };
            let src = &b[..need];
            to_gray(src, &mut px);
            super::prof("p_gray", tg);
            if std::env::var_os("ATPARSER_E2E_PROF").is_some() { eprintln!("  load {:.1}ms gray {:.1}ms", t_load, tg.elapsed().as_secs_f64()*1000.0); }
            Some(GrayBuf { w, h, px })
        })
    }
}

pub fn prime(lib: &'static Lib) {
    static ONCE: OnceLock<()> = OnceLock::new();
    ONCE.get_or_init(|| {
        let objs: [&[u8]; 5] = [
            b"<</Type/Catalog/Pages 2 0 R>>",
            b"<</Type/Pages/Kids[3 0 R]/Count 1>>",
            b"<</Type/Page/Parent 2 0 R/MediaBox[0 0 20 20]/Contents 4 0 R/Resources<</Font<</F1 5 0 R>>>>>>",
            b"<</Length 29>>\nstream\nBT /F1 8 Tf 2 2 Td (Hg) Tj ET\nendstream",
            b"<</Type/Font/Subtype/Type1/BaseFont/Helvetica>>",
        ];
        let mut out: Vec<u8> = b"%PDF-1.4\n".to_vec();
        let mut offs = vec![];
        for (i, o) in objs.iter().enumerate() {
            offs.push(out.len());
            out.extend_from_slice(format!("{} 0 obj\n", i + 1).as_bytes());
            out.extend_from_slice(o);
            out.extend_from_slice(b"\nendobj\n");
        }
        let x = out.len();
        out.extend_from_slice(format!("xref\n0 {}\n0000000000 65535 f \n", objs.len() + 1).as_bytes());
        for o in &offs {
            out.extend_from_slice(format!("{:010} 00000 n \n", o).as_bytes());
        }
        out.extend_from_slice(format!("trailer\n<</Size {}/Root 1 0 R>>\nstartxref\n{}\n%%EOF\n", objs.len() + 1, x).as_bytes());
        if let Some(d) = Doc::open(lib, Arc::new(out)) {
            let _ = d.gray(0, 108.0);
        }
    });
}

#[inline(always)]
fn to_gray_body(src: &[u8], px: &mut [u8]) {
    for (o, s) in px.iter_mut().zip(src.chunks_exact(4)) {
        let v = (s[2] as u32) * 19595 + (s[1] as u32) * 38470 + (s[0] as u32) * 7471 + 0x8000;
        *o = (v >> 16) as u8;
    }
}
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
unsafe fn to_gray_avx2(src: &[u8], px: &mut [u8]) {
    to_gray_body(src, px)
}
fn to_gray(src: &[u8], px: &mut [u8]) {
    #[cfg(target_arch = "x86_64")]
    {
        if std::is_x86_feature_detected!("avx2") {
            unsafe { to_gray_avx2(src, px) };
            return;
        }
    }
    to_gray_body(src, px)
}

unsafe impl Send for Doc {}

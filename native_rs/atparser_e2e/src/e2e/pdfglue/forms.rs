// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use crate::e2e::pdf::pdfium;
use std::ffi::{c_char, c_int, c_void, CString};
use std::sync::OnceLock;

#[link(name = "dl")]
extern "C" {
    fn dlopen(path: *const c_char, flags: c_int) -> *mut c_void;
    fn dlsym(h: *mut c_void, name: *const c_char) -> *mut c_void;
}

struct Api {
    load: unsafe extern "C" fn(*const c_void, usize, *const c_char) -> *mut c_void,
    form_type: unsafe extern "C" fn(*mut c_void) -> c_int,
    close: unsafe extern "C" fn(*mut c_void),
}
static API: OnceLock<Option<Api>> = OnceLock::new();

fn api(path: &str) -> Option<&'static Api> {
    API.get_or_init(|| unsafe {
        let p = CString::new(path).ok()?;
        let h = dlopen(p.as_ptr(), 2  );
        if h.is_null() {
            return None;
        }
        macro_rules! sym {
            ($n:expr) => {{
                let f = dlsym(h, CString::new($n).ok()?.as_ptr());
                if f.is_null() {
                    return None;
                }
                std::mem::transmute(f)
            }};
        }
        Some(Api { load: sym!("FPDF_LoadMemDocument64"), form_type: sym!("FPDF_GetFormType"), close: sym!("FPDF_CloseDocument") })
    })
    .as_ref()
}

pub fn has_forms(pdfium_path: &str, data: &[u8]) -> bool {
    let a = match api(pdfium_path) {
        Some(a) => a,
        None => return true,
    };
    let _g = pdfium::LOCK.lock().unwrap_or_else(|e| e.into_inner());
    unsafe {
        let d = (a.load)(data.as_ptr() as *const c_void, data.len(), std::ptr::null());
        if d.is_null() {
            return false;
        }
        let t = (a.form_type)(d);
        (a.close)(d);
        t != 0
    }
}

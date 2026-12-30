// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
pub mod compact;
pub mod mail;
pub mod docx;
pub mod doc;
pub mod xls;
pub mod pdf;
pub mod pdfglue;
pub mod hwp;
pub mod web;
pub mod md;
pub mod epub;
pub mod msg;
pub mod odtr;
pub mod rtf;
pub mod read;
pub mod readers;
pub mod pats;
pub mod pre;
pub mod pre_fn;
pub mod heading;
pub mod p1_declv;
pub mod p1_late;
pub mod p1_look;
pub mod tail;
pub mod chrome;
pub mod docmeta_e2e;
pub mod odt;
pub mod odtpats;
pub mod pipeline_pt;
pub mod detect;
mod input_file;
pub mod odt_glue;
pub mod marks;
pub mod pipeline;
pub mod py;
pub use read::*;
pub use pipeline::{e2e_convert, E2e, E2eOpts, E2eOut, ModFlags};
use pyo3::prelude::*;
pub fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    docx::register(m)?;
    pdf::register(m)?;
    pdfglue::register(m)?;
    hwp::register(m)?;
    web::register(m)?;
    md::register(m)?;
    msg::register(m)?;
    mail::py::register(m)?;
    py::register(m)
}
pub mod docmark;
mod docmark_pats;
mod draw;
pub mod booktree_run;

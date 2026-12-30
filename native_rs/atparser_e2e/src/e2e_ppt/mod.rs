// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
pub mod adapt;
pub mod odf;
pub mod chart;
pub mod entry;
pub mod fxml;
pub mod prefault;
pub mod px;
pub mod rd;
pub mod rules1;
pub mod rules2;
pub mod rules3;
pub mod shapegrid;
pub mod slidectx;
pub mod titles;
pub mod toir;
pub mod ucat;

use pyo3::prelude::*;
pub fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    entry::register(m)?;
    odf::register(m)
}

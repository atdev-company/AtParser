// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
pub mod css;
pub mod csscount;
pub mod postable;
pub mod cssbox;
pub mod dom;
pub mod ents;
pub mod math;
pub mod mathtab;
pub mod parse;
pub mod prune;
pub mod rd;
pub mod py;
pub mod read;
pub mod rxs;
pub mod rxtab;
pub mod tables;
pub mod urljoin;
pub mod utl;
pub mod webctl;
pub mod webfix;
pub mod webreg;
pub mod webwalk;
use pyo3::prelude::*;
pub fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    py::register(m)
}

// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
pub mod pyutil;
pub mod gfx;
pub mod tables;
pub mod objs;
pub mod tok;

use pyo3::prelude::*;

pub fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(gfx::pdf_collect_graphics, m)?)?;
    m.add_function(wrap_pyfunction!(gfx::pdf_line_frames, m)?)?;
    m.add_function(wrap_pyfunction!(tables::pdf_ruled_edges, m)?)?;
    m.add_function(wrap_pyfunction!(objs::pdf_parse_objects, m)?)?;
    m.add_function(wrap_pyfunction!(tok::pdf_nextobject, m)?)?;
    m.add_function(wrap_pyfunction!(pyutil::pdf_round_test, m)?)?;
    m.add("PanicException", m.py().get_type::<pyo3::panic::PanicException>())?;
    Ok(())
}

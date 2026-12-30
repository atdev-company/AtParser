// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
pub mod csv;
mod csvgrid;
mod csvpats;
pub mod ods;
pub mod vconv;
pub mod reader;

use crate::tir::api::Cx;
use crate::tir::hc::Hc;
use crate::tir::ir::*;
use crate::util::{Bail, R};
use crate::val::V;
use crate::xlsx::{flag_names, Flags, Hooks};

struct NoChart(crate::e2e_ppt::chart::RsHooks, std::cell::Cell<bool>);
impl Hooks for NoChart {
    fn cell_text_budget(&self) -> usize { 256 << 20 }

    fn chart_table(&self, bytes: &[u8]) -> R<(Option<V>, String)> {
        use crate::pptx::core::PyHooks;
        self.0.chart_table(bytes)
    }

    fn formulas_filled(&self) -> bool { self.1.get() }
}

fn calc_fill(path: &str) -> R<Option<Vec<u8>>> {
    use pyo3::prelude::*;
    Python::attach(|py| -> PyResult<Option<Vec<u8>>> {
        let r = py.import("atparser.formats.xlsx_calc")?.getattr("fill")?.call1((path,))?;
        if r.is_none() {
            return Ok(None);
        }
        Ok(Some(r.cast::<pyo3::types::PyBytes>()?.as_bytes().to_vec()))
    })
    .map_err(|e| Bail(format!("xlsx_calc: {}", e).chars().take(60).collect()))
}

pub fn flags(hc: &mut Hc) -> R<Flags> {
    let names = flag_names();
    let mut hv = Vec::with_capacity(names.len());
    for n in &names {
        hv.push(hc.on(n)?);
    }
    for (n, d) in crate::xlsx::regions::DEFAULTS.iter() {
        if hc.on(n)? != *d {
            return Err(Bail("e2e: sheet flag not at its default".into()));
        }
    }
    Ok(Flags::from_slice(&hv))
}

pub fn lflags(hc: &mut Hc) -> R<crate::xlsx::layout::LFlags> {
    let mut hv = Vec::with_capacity(23);
    for n in crate::xlsx::layout::LFLAG_NAMES.iter() {
        hv.push(hc.on(n)?);
    }
    Ok(crate::xlsx::layout::LFlags::from_slice(&hv))
}

pub fn read_v(hc: &mut Hc, path: &str, fmt: &str, md_only: bool) -> R<V> {
    match fmt {
        "xlsx" | "xlsm" => {
            {
                let p = std::path::Path::new(path);
                let abs = std::fs::canonicalize(p).ok();
                let from_xls = abs.as_ref().map_or(true, |a| {
                    let d = a.parent().and_then(|x| x.file_name()).map(|x| x.to_string_lossy().to_string()).unwrap_or_default();
                    let f = a.file_name().map(|x| x.to_string_lossy().to_string()).unwrap_or_default();
                    d.starts_with("atparser_lo_") && f.starts_with("in.")
                });
                if from_xls {
                    return Err(Bail("e2e: from-xls".into()));
                }
            }
            let zip = crate::e2e::detect::zip(path)?;
            let fl = flags(hc)?;
            let mut hf = crate::e2e_ppt::chart::HookFlags::default();
            hf.chartraw = hc.on("chartraw")?;
            hf.chartcat = hc.on("chartcat")?;
            hf.chartmulti = hc.on("chartmulti")?;
            hf.robust97 = hc.on("robust97")?;
            hf.fmtsect = hc.on("fmtsect")?;
            hf.fmtzero = hc.on("fmtzero")?;
            hf.fmtesc = hc.on("fmtesc")?;
            let calc = hc.on("sheetcalc")?;
            let hooks = NoChart(crate::e2e_ppt::chart::RsHooks::new(hf), std::cell::Cell::new(!calc));
            match crate::xlsx::read_xlsx(&zip, &fl, &hooks) {
                Err(Bail(m)) if m.starts_with("xlsx: formula without") => {
                    let zip = match calc_fill(path)? {
                        Some(data) => std::rc::Rc::new(crate::zipr::Zip::open(std::rc::Rc::new(data))?),
                        None => zip,
                    };
                    hooks.1.set(true);
                    crate::xlsx::read_xlsx(&zip, &fl, &hooks)
                }
                other => other,
            }
        }
        "xls" => {
            let raw = crate::e2e::detect::file_bytes(path)?;
            let fl = flags(hc)?;
            crate::xls::native::read_xls(&raw, &fl, md_only)
        }
        "ods" | "ots" => ods::read_ods(hc, path),
        "csv" | "tsv" => csv::read_csv(hc, path),
        _ => Err(Bail(format!("e2e_xls: format {}", fmt))),
    }
}

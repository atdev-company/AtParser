// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use crate::tir::conv::Conv;
use crate::tir::ir::{Ir, NId, Val};
use crate::util::{Bail, R};
use pyo3::prelude::*;
use pyo3::types::PyDict;

pub fn html_blocks(html: &str, hc: &mut crate::tir::hc::Hc, ir: &mut Ir) -> R<Vec<NId>> {
    if std::env::var("ATPARSER_MSG_PYHTML").is_ok() {
        return py_bridge(ir, html);
    }
    let (src, ids) = crate::e2e::web::read::read_html_text_arena(html, false, true, false, hc)?;
    let mut memo = Default::default();
    ids.iter()
        .map(|&n| match crate::e2e::mail::common::copy_val(&src, ir, &Val::Node(n), &mut memo) {
            Val::Node(m) => Ok(m),
            _ => Err(Bail("html block type".into())),
        })
        .collect()
}

fn py_bridge(ir: &mut Ir, html: &str) -> R<Vec<NId>> {
    Python::attach(|py| -> R<Vec<NId>> {
        let e = |_: PyErr| Bail("pyhtml".into());
        let st = py.import("atparser.structure").map_err(e)?;
        let rf = st.getattr("_RFMT").map_err(e)?;
        rf.call_method1("append", ("msg",)).map_err(e)?;
        let res = (|| -> PyResult<Bound<'_, PyAny>> {
            let m = py.import("atparser.formats.html")?;
            let kw = PyDict::new(py);
            kw.set_item("select_main", false)?;
            kw.set_item("flat", true)?;
            m.getattr("read_html_text")?.call((html,), Some(&kw))
        })();
        let _ = rf.call_method0("pop");
        let res = res.map_err(e)?;
        let blocks = res.get_item(0).map_err(e)?;
        let mut cv = Conv::new(ir);
        let mut out = vec![];
        for b in blocks.try_iter().map_err(e)? {
            let b = b.map_err(e)?;
            match cv.val(&b)? {
                Val::Node(n) => match fresh(cv.ir, &Val::Node(n)) {
                    Val::Node(m) => out.push(m),
                    _ => return Err(Bail("html block type".into())),
                },
                _ => return Err(Bail("html block type".into())),
            }
        }
        Ok(out)
    })
}
fn fresh(ir: &mut Ir, v: &Val) -> Val {
    match v {
        Val::Node(n) => {
            let items = ir.nodes[*n as usize].items.clone();
            let new: Vec<_> = items.iter().map(|(k, x)| (*k, fresh(ir, x))).collect();
            Val::Node(ir.new_node(new))
        }
        Val::List(l) => {
            let items = ir.list(*l).clone();
            let new: Vec<_> = items.iter().map(|x| fresh(ir, x)).collect();
            Val::List(ir.new_list(new))
        }
        Val::Tuple(t) => Val::Tuple(t.iter().map(|x| fresh(ir, x)).collect::<Vec<_>>().into()),
        o => o.clone(),
    }
}

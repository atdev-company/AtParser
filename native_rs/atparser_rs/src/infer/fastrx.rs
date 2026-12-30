// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use super::*;
use pyo3::types::PyTuple;

#[pyclass(name = "FastRx", module = "atparser_rs")]
pub struct FastRx {
    orig: Py<PyAny>,
    nl: bool,
}

#[pymethods]
impl FastRx {
    #[pyo3(signature = (*args, **kwargs))]
    fn sub(&self, py: Python<'_>, args: &Bound<'_, PyTuple>, kwargs: Option<&Bound<'_, PyDict>>) -> PyResult<Py<PyAny>> {
        if kwargs.map_or(true, |k| k.is_empty()) && args.len() == 2 {
            let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| self.fast(py, args)));
            if let Ok(Some(o)) = r {
                return Ok(o);
            }
        }
        self.orig.bind(py).call_method("sub", args, kwargs).map(|x| x.unbind())
    }
    fn __getattr__(&self, py: Python<'_>, name: &str) -> PyResult<Py<PyAny>> {
        self.orig.bind(py).getattr(name).map(|x| x.unbind())
    }
    #[getter]
    fn orig(&self, py: Python<'_>) -> Py<PyAny> {
        self.orig.clone_ref(py)
    }
}

impl FastRx {
    fn fast(&self, py: Python<'_>, args: &Bound<'_, PyTuple>) -> Option<Py<PyAny>> {
        let repl_o = args.get_item(0).ok()?;
        let s_o = args.get_item(1).ok()?;
        let repl = exact_str(&repl_o)?;
        if repl.contains('\\') {
            return None;
        }
        let s = exact_str(&s_o)?;
        let mut out = String::with_capacity(s.len());
        let mut changed = false;
        let mut it = s.char_indices().peekable();
        while let Some((i, c)) = it.next() {
            if is_space(c) {
                let mut j = i + c.len_utf8();
                let mut nl = c == '\n';
                while let Some(&(k, d)) = it.peek() {
                    if is_space(d) {
                        nl |= d == '\n';
                        j = k + d.len_utf8();
                        it.next();
                    } else {
                        break;
                    }
                }
                if !self.nl || nl {
                    out.push_str(&repl);
                    changed = true;
                } else {
                    out.push_str(&s[i..j]);
                }
            } else {
                out.push(c);
            }
        }
        if !changed {
            return Some(s_o.unbind());
        }
        Some(PyString::new(py, &out).into_any().unbind())
    }
}

#[pyfunction]
pub fn inf_fastrx(orig: Py<PyAny>, nl: bool) -> FastRx {
    FastRx { orig, nl }
}

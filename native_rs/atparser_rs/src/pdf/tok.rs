// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-FileCopyrightText: Copyright (c) 2004-2016 Yusuke Shinyama
// SPDX-FileCopyrightText: Copyright (c) 2015 Jeremy Singer-Vine
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0 AND MIT
// Contains parts derived from pdfplumber (MIT, (c) Jeremy Singer-Vine) and pdfminer.six (MIT, (c) Yusuke Shinyama). See THIRD_PARTY_NOTICES.
use pyo3::intern;
use pyo3::prelude::*;
use pyo3::types::{PyBool, PyBytes, PyFloat, PyInt, PyList, PyString, PyTuple, PyType};

#[inline]
fn is_ws(c: u8) -> bool {
    c == b' ' || (9..=13).contains(&c)
}
#[inline]
fn is_delim(c: u8) -> bool {
    matches!(c, b'#' | b'/' | b'%' | b'[' | b']' | b'(' | b')' | b'<' | b'>' | b'{' | b'}') || is_ws(c)
}
#[inline]
fn is_digit(c: u8) -> bool {
    c.is_ascii_digit()
}

fn fast_match(buf: &[u8], cp: usize) -> Option<(u8, usize, usize)> {
    let n = buf.len();
    let mut i = cp;
    while i < n && is_ws(buf[i]) {
        i += 1;
    }
    if i >= n {
        return None;
    }
    let c = buf[i];
    let j = i;
    if c == b'-' || c == b'+' || is_digit(c) {
        let mut k = j + 1;
        while k < n && is_digit(buf[k]) {
            k += 1;
        }
        if k < n && buf[k] == b'.' {
            let mut m = k + 1;
            while m < n && is_digit(buf[m]) {
                m += 1;
            }
            if m < n {
                return Some((1, j, m));
            }
        } else if k < n && buf[k] != b'.' {
            return Some((2, j, k));
        }
        return None;
    }
    if c == b'.' {
        let mut m = j + 1;
        while m < n && is_digit(buf[m]) {
            m += 1;
        }
        if m < n {
            return Some((1, j, m));
        }
        return None;
    }
    if c.is_ascii_alphabetic() {
        let mut k = j + 1;
        while k < n && !is_delim(buf[k]) {
            k += 1;
        }
        if k < n {
            return Some((3, j, k));
        }
        return None;
    }
    if c == b'/' {
        let mut k = j + 1;
        while k < n && !is_delim(buf[k]) {
            k += 1;
        }
        if k < n && buf[k] != b'#' {
            return Some((4, j, k));
        }
        return None;
    }
    if c == b'(' {
        let mut k = j + 1;
        while k < n && !matches!(buf[k], b'(' | b')' | b'\\') {
            k += 1;
        }
        if k < n && buf[k] == b')' {
            return Some((5, j, k + 1));
        }
        return None;
    }
    if c == b'<' {
        let mut k = j + 1;
        while k < n && (buf[k].is_ascii_hexdigit() || is_ws(buf[k])) {
            k += 1;
        }
        if k < n && buf[k] == b'>' && k + 1 < n && buf[k + 1] != b'>' {
            return Some((6, j, k + 1));
        }
        if j + 1 < n && buf[j + 1] == b'<' {
            return Some((8, j, j + 2));
        }
        return None;
    }
    if matches!(c, b'[' | b']' | b'{' | b'}') {
        return Some((7, j, j + 1));
    }
    if c == b'>' && j + 1 < n && buf[j + 1] == b'>' {
        return Some((9, j, j + 2));
    }
    None
}

enum Cut<'py> {
    No,
    Skip(usize),
    Tok(Bound<'py, PyAny>, usize, usize, u8),
}

struct K<'py> {
    main: Bound<'py, PyAny>,
    kwd: Bound<'py, PyAny>,
    lit: Bound<'py, PyAny>,
    kab: Bound<'py, PyAny>,
    kae: Bound<'py, PyAny>,
    kdb: Bound<'py, PyAny>,
    kde: Bound<'py, PyAny>,
    kpb: Bound<'py, PyAny>,
    kpe: Bound<'py, PyAny>,
    kbi: Bound<'py, PyAny>,
    kid: Bound<'py, PyAny>,
    pslit: Bound<'py, PyAny>,
    pskw: Bound<'py, PyAny>,
    special: Bound<'py, PyAny>,
}

fn cut<'py>(py: Python<'py>, k: &K<'py>, buf: &[u8], pyb: &Bound<'py, PyBytes>, cp: usize) -> PyResult<Cut<'py>> {
    let _ = pyb;
    let (g, j, e) = match fast_match(buf, cp) {
        Some(x) => x,
        None => return Ok(Cut::No),
    };
    let s = &buf[j..e];
    let tok: Bound<'py, PyAny> = match g {
        1 => match std::str::from_utf8(s).ok().and_then(|t| t.parse::<f64>().ok()) {
            Some(v) => PyFloat::new(py, v).into_any(),
            None => return Ok(Cut::Skip(e)),
        },
        2 => {
            let digits = if s[0] == b'-' || s[0] == b'+' { &s[1..] } else { s };
            if digits.is_empty() {
                return Ok(Cut::Skip(e));
            }
            if digits.len() > 18 {
                return Ok(Cut::No);
            }
            let mut v: i64 = 0;
            for &d in digits {
                v = v * 10 + (d - b'0') as i64;
            }
            if s[0] == b'-' {
                v = -v;
            }
            v.into_pyobject(py)?.into_any()
        }
        3 => {
            if s == b"true" {
                PyBool::new(py, true).to_owned().into_any()
            } else if s == b"false" {
                PyBool::new(py, false).to_owned().into_any()
            } else {
                k.kwd.call1((PyBytes::new(py, s),))?
            }
        }
        4 => {
            let raw = &s[1..];
            match std::str::from_utf8(raw) {
                Ok(t) => k.lit.call1((PyString::new(py, t),))?,
                Err(_) => k.lit.call1((PyBytes::new(py, raw),))?,
            }
        }
        5 => PyBytes::new(py, &s[1..s.len() - 1]).into_any(),
        6 => {
            let mut hx: Vec<u8> = Vec::with_capacity(s.len());
            for &c in &s[1..s.len() - 1] {
                if !is_ws(c) {
                    hx.push(c);
                }
            }
            if hx.len() % 2 == 1 {
                return Ok(Cut::No);
            }
            let hv = |c: u8| -> u8 { match c { b'0'..=b'9' => c - b'0', b'a'..=b'f' => c - b'a' + 10, _ => c - b'A' + 10 } };
            let out: Vec<u8> = hx.chunks(2).map(|p| hv(p[0]) * 16 + hv(p[1])).collect();
            PyBytes::new(py, &out).into_any()
        }
        7 => k.kwd.call1((PyBytes::new(py, s),))?,
        8 => k.kdb.clone(),
        _ => k.kde.clone(),
    };
    Ok(Cut::Tok(tok, e, j, g))
}

#[pyfunction]
pub fn pdf_nextobject<'py>(py: Python<'py>, parser: &Bound<'py, PyAny>, c: &Bound<'py, PyTuple>) -> PyResult<Bound<'py, PyAny>> {
    let results = parser.getattr(intern!(py, "results"))?;
    let results = results.cast::<PyList>()?;
    if results.len() > 0 {
        return results.call_method1(intern!(py, "pop"), (0,));
    }
    let g = |i: usize| c.get_item(i);
    let k = K { main: g(0)?, kwd: g(1)?, lit: g(2)?, kab: g(3)?, kae: g(4)?, kdb: g(5)?, kde: g(6)?, kpb: g(7)?, kpe: g(8)?, kbi: g(9)?, kid: g(10)?, pslit: g(11)?, pskw: g(12)?, special: g(13)? };
    let pskw_t = k.pskw.cast::<PyType>()?;
    let pslit_t = k.pslit.cast::<PyType>()?;
    let a_eof = intern!(py, "eof");
    let a_tokens = intern!(py, "_tokens");
    let a_buf = intern!(py, "buf");
    let a_cp = intern!(py, "charpos");
    let a_bp = intern!(py, "bufpos");
    let a_ctp = intern!(py, "_curtokenpos");
    let a_p1 = intern!(py, "_parse1");
    let a_func = intern!(py, "__func__");
    let a_cur = intern!(py, "curstack");
    let a_ctx = intern!(py, "context");
    struct St<'py> {
        fast: bool,
        buf: Option<Bound<'py, PyBytes>>,
        cp: usize,
        bufpos: usize,
        dirty: bool,
        last_ctp: usize,
    }
    let load = |py: Python<'py>| -> PyResult<St<'py>> {
        let mut st = St { fast: false, buf: None, cp: 0, bufpos: 0, dirty: false, last_ctp: 0 };
        if parser.getattr(a_eof)?.is_truthy()? {
            return Ok(st);
        }
        if parser.getattr(a_tokens)?.len()? != 0 {
            return Ok(st);
        }
        let bufo = parser.getattr(a_buf)?;
        let pyb = match bufo.cast_into::<PyBytes>() {
            Ok(b) => b,
            Err(_) => return Ok(st),
        };
        let cpo = parser.getattr(a_cp)?;
        if !cpo.is_exact_instance_of::<PyInt>() {
            return Ok(st);
        }
        let cp: usize = cpo.extract().unwrap_or(usize::MAX);
        if cp >= pyb.as_bytes().len() {
            return Ok(st);
        }
        let f = match parser.getattr(a_p1)?.getattr(a_func) {
            Ok(f) => f,
            Err(_) => return Ok(st),
        };
        if !f.is(&k.main) {
            return Ok(st);
        }
        st.bufpos = parser.getattr(a_bp)?.extract()?;
        st.cp = cp;
        st.buf = Some(pyb);
        st.fast = true;
        let _ = py;
        Ok(st)
    };
    let flush = |st: &mut St<'py>| -> PyResult<()> {
        if st.dirty {
            parser.setattr(a_cp, st.cp)?;
            parser.setattr(a_ctp, st.last_ctp)?;
            st.dirty = false;
        }
        Ok(())
    };
    let mut st = load(py)?;
    let mut curstack = parser.getattr(a_cur)?.cast_into::<PyList>()?;
    let mut context = parser.getattr(a_ctx)?;
    while results.len() == 0 {
        let mut got: Option<(Bound<'py, PyAny>, Bound<'py, PyAny>)> = None;
        while st.fast {
            let pyb = st.buf.clone().unwrap();
            let buf = pyb.as_bytes();
            match cut(py, &k, buf, &pyb, st.cp)? {
                Cut::Skip(e) => {
                    st.cp = e;
                    st.dirty = true;
                    if e >= buf.len() {
                        st.fast = false;
                    } else {
                    }
                }
                Cut::Tok(tok, e, j, _g) => {
                    let ctp = st.bufpos + j;
                    st.cp = e;
                    st.last_ctp = ctp;
                    st.dirty = true;
                    got = Some((ctp.into_pyobject(py)?.into_any(), tok));
                    break;
                }
                Cut::No => {
                    st.fast = false;
                }
            }
        }
        let (pos, tok, delegated) = match got {
            Some((p, t)) => (p, t, false),
            None => {
                flush(&mut st)?;
                let r = parser.call_method0(intern!(py, "nexttoken"))?;
                let t = r.cast::<PyTuple>()?;
                (t.get_item(0)?, t.get_item(1)?, true)
            }
        };
        let tt = tok.get_type();
        let simple = tok.is_exact_instance_of::<PyInt>()
            || tok.is_exact_instance_of::<PyFloat>()
            || tok.is_exact_instance_of::<PyString>()
            || tok.is_exact_instance_of::<PyBytes>()
            || tok.is_exact_instance_of::<PyBool>()
            || tt.is(pslit_t);
        let mut called = delegated;
        if simple {
            curstack.append(PyTuple::new(py, [pos, tok])?)?;
        } else if tt.is(pskw_t) {
            if tok.is(&k.kab) || tok.is(&k.kae) || tok.is(&k.kdb) || tok.is(&k.kde) || tok.is(&k.kpb) || tok.is(&k.kpe) || tok.is(&k.kbi) || tok.is(&k.kid) {
                flush(&mut st)?;
                k.special.call1((parser, &pos, &tok))?;
                called = true;
            } else {
                curstack.append(PyTuple::new(py, [pos, tok])?)?;
            }
        } else {
            flush(&mut st)?;
            k.special.call1((parser, &pos, &tok))?;
            called = true;
        }
        if called {
            curstack = parser.getattr(a_cur)?.cast_into::<PyList>()?;
            context = parser.getattr(a_ctx)?;
            st = load(py)?;
        }
        if context.is_truthy()? {
            continue;
        }
        let objs = curstack.clone();
        curstack = PyList::empty(py);
        parser.setattr(a_cur, &curstack)?;
        results.call_method1(intern!(py, "extend"), (objs,))?;
    }
    flush(&mut st)?;
    results.call_method1(intern!(py, "pop"), (0,))
}

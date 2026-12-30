// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use super::*;
use pyo3::types::PyTuple;

const HANGUL: &str = "가나다라마바사아자차카타파하";

fn is_ws(c: char) -> bool {
    is_space(c)
}
fn skip_ws(c: &[char], mut i: usize) -> usize {
    while i < c.len() && is_ws(c[i]) {
        i += 1;
    }
    i
}
fn digs(c: &[char], i: usize) -> Option<usize> {
    let mut j = i;
    while j < c.len() && decimal(c[j]).is_some() {
        j += 1;
    }
    if j > i {
        Some(j)
    } else {
        None
    }
}
fn sp(c: &[char], i: usize) -> bool {
    i < c.len() && is_ws(c[i])
}
fn ch(c: &[char], i: usize, x: char) -> bool {
    i < c.len() && c[i] == x
}
fn hg(x: char) -> bool {
    ('\u{ac00}'..='\u{d558}').contains(&x)
}

enum G {
    D(usize, usize),
    C(char),
    R(usize, usize),
}

fn matchfam(c: &[char], hwp: bool) -> Option<(usize, Vec<G>)> {
    if ch(c, 0, '제') {
        let i = skip_ws(c, 1);
        if let Some(j) = digs(c, i) {
            let k = skip_ws(c, j);
            for (fi, t) in ['편', '장', '절', '관', '조'].iter().enumerate() {
                if ch(c, k, *t) {
                    return Some((fi, vec![G::D(i, j)]));
                }
            }
        }
    }
    if let Some(a1) = digs(c, 0) {
        if ch(c, a1, '.') {
            if let Some(b1) = digs(c, a1 + 1) {
                if ch(c, b1, '.') {
                    if let Some(c1) = digs(c, b1 + 1) {
                        let k = if ch(c, c1, '.') { c1 + 1 } else { c1 };
                        if sp(c, k) || (k != c1 && sp(c, c1)) {
                            return Some((5, vec![G::D(0, a1), G::D(a1 + 1, b1), G::D(b1 + 1, c1)]));
                        }
                    }
                }
            }
            if let Some(b1) = digs(c, a1 + 1) {
                let k = if ch(c, b1, '.') { b1 + 1 } else { b1 };
                if sp(c, k) || (k != b1 && sp(c, b1)) {
                    return Some((6, vec![G::D(0, a1), G::D(a1 + 1, b1)]));
                }
            }
            if sp(c, a1 + 1) {
                return Some((7, vec![G::D(0, a1)]));
            }
        }
    }
    if ch(c, 0, '(') {
        if let Some(a1) = digs(c, 1) {
            if ch(c, a1, ')') {
                return Some((8, vec![G::D(1, a1)]));
            }
        }
    }
    if let Some(a1) = digs(c, 0) {
        if ch(c, a1, ')') && sp(c, a1 + 1) {
            return Some((9, vec![G::D(0, a1)]));
        }
    }
    if !c.is_empty() && hg(c[0]) && ch(c, 1, '.') && sp(c, 2) {
        return Some((10, vec![G::C(c[0])]));
    }
    if ch(c, 0, '(') && c.len() > 1 && hg(c[1]) && ch(c, 2, ')') {
        return Some((11, vec![G::C(c[1])]));
    }
    if !c.is_empty() && c[0].is_ascii_uppercase() && ch(c, 1, '.') && sp(c, 2) {
        return Some((12, vec![G::C(c[0])]));
    }
    if !c.is_empty() {
        let rom = |x: char| ('Ⅰ'..='Ⅹ').contains(&x);
        let mut j = 0;
        while j < c.len() && rom(c[j]) {
            j += 1;
        }
        let mut found = None;
        if j > 0 {
            let k = skip_ws(c, j);
            if ch(c, k, '.') {
                found = Some(j);
            }
        }
        if found.is_none() {
            let mut j2 = 0;
            while j2 < c.len() && matches!(c[j2], 'I' | 'V' | 'X') {
                j2 += 1;
            }
            if j2 > 0 {
                let k = skip_ws(c, j2);
                if ch(c, k, '.') {
                    found = Some(j2);
                }
            }
        }
        if let Some(j) = found {
            return Some((13, vec![G::R(0, j)]));
        }
    }
    if !c.is_empty() && ('\u{2460}'..='\u{2473}').contains(&c[0]) {
        return Some((14, vec![G::C(c[0])]));
    }
    for p in ["부표", "별표", "별첨", "부록", "Appendix", "Annex"] {
        let pc: Vec<char> = p.chars().collect();
        if c.len() >= pc.len() && c[..pc.len()] == pc[..] {
            let i = skip_ws(c, pc.len());
            if let Some(j) = digs(c, i) {
                return Some((15, vec![G::D(i, j)]));
            }
        }
    }
    if hwp {
        if !c.is_empty() && hg(c[0]) && ch(c, 1, ')') && sp(c, 2) {
            return Some((16, vec![G::C(c[0])]));
        }
        if !c.is_empty() && ('\u{2474}'..='\u{2487}').contains(&c[0]) {
            return Some((17, vec![G::C(c[0])]));
        }
        if !c.is_empty() && ('\u{326e}'..='\u{327b}').contains(&c[0]) {
            return Some((18, vec![G::C(c[0])]));
        }
    }
    None
}

const KEYS: [&str; 19] = [
    "제N편", "제N장", "제N절", "제N관", "제N조", "N.N.N", "N.N", "N.", "(N)", "N)", "가.", "(가)", "A.", "R.", "①", "부표N", "가)", "⑴", "㉮",
];

fn roman(g: &[char]) -> Option<i64> {
    let s: String = g.iter().collect();
    Some(match s.as_str() {
        "Ⅰ" | "I" => 1,
        "Ⅱ" | "II" => 2,
        "Ⅲ" | "III" => 3,
        "Ⅳ" | "IV" => 4,
        "Ⅴ" | "V" => 5,
        "Ⅵ" | "VI" => 6,
        "Ⅶ" | "VII" => 7,
        "Ⅷ" | "VIII" => 8,
        "Ⅸ" | "IX" => 9,
        "Ⅹ" | "X" => 10,
        _ => return None,
    })
}

fn conv(g: &[char]) -> Result<Option<i64>, ()> {
    if g.len() == 1 {
        let x = g[0] as u32;
        if (0x2474..=0x2487).contains(&x) {
            return Ok(Some((x - 0x2474 + 1) as i64));
        }
        if (0x326e..=0x327b).contains(&x) {
            return Ok(Some((x - 0x326e + 1) as i64));
        }
        if (0x2460..=0x2473).contains(&x) {
            return Ok(Some((x - 0x2460 + 1) as i64));
        }
    }
    if !g.is_empty() && g.iter().all(|&x| decimal(x).is_some()) {
        if g.len() > 18 {
            return Err(());
        }
        let mut v: i64 = 0;
        for &x in g {
            v = v * 10 + decimal(x).unwrap() as i64;
        }
        return Ok(Some(v));
    }
    if let Some(v) = roman(g) {
        return Ok(Some(v));
    }
    if g.len() == 1 {
        if let Some(p) = HANGUL.chars().position(|y| y == g[0]) {
            return Ok(Some(p as i64 + 1));
        }
        if is_alpha(g[0]) {
            let u = g[0];
            if u.is_ascii_uppercase() || hg(u) {
                return Ok(Some(u as i64 - 64));
            }
            return Err(());
        }
    }
    Ok(None)
}

pub fn run(py: Python<'_>, args: &Bound<'_, PyTuple>, puanum: &Py<PyAny>, hwpfam: &Py<PyAny>) -> Option<Py<PyAny>> {
    let n = args.len();
    if n == 0 || n > 2 {
        return None;
    }
    let text = args.get_item(0).ok()?;
    let pua = if n == 2 {
        let p = args.get_item(1).ok()?;
        if !p.is_exact_instance_of::<pyo3::types::PyBool>() {
            return None;
        }
        p.is_truthy().ok()?
    } else {
        false
    };
    let s0 = if text.is_none() { String::new() } else { exact_str(&text)? };
    let flag = |l: &Py<PyAny>| -> Option<bool> {
        let b = l.bind(py);
        let l = exact_list(b)?;
        let v = l.get_item(0).ok()?;
        if !v.is_exact_instance_of::<pyo3::types::PyBool>() {
            return None;
        }
        v.is_truthy().ok()
    };
    let mut s = String::with_capacity(s0.len());
    for w in s0.split(is_space).filter(|x| !x.is_empty()) {
        if !s.is_empty() {
            s.push(' ');
        }
        s.push_str(w);
    }
    let c: Vec<char> = s.chars().collect();
    if pua && flag(puanum)? && !c.is_empty() && ('\u{F02B1}'..='\u{F02BF}').contains(&c[0]) {
        let t = PyTuple::new(py, [(c[0] as i64) - 0xF02B0]).ok()?;
        return Some(PyTuple::new(py, [PyString::new(py, "①").into_any(), t.into_any()]).ok()?.into_any().unbind());
    }
    let hwp = flag(hwpfam)?;
    match matchfam(&c, hwp) {
        None => Some(PyTuple::new(py, [py.None(), py.None()]).ok()?.into_any().unbind()),
        Some((fi, gs)) => {
            let mut nums: Vec<i64> = Vec::new();
            for g in &gs {
                let gv: Vec<char> = match g {
                    G::D(a, b) | G::R(a, b) => c[*a..*b].to_vec(),
                    G::C(x) => vec![*x],
                };
                match conv(&gv) {
                    Ok(Some(v)) => nums.push(v),
                    Ok(None) => {}
                    Err(()) => return None,
                }
            }
            let t = PyTuple::new(py, nums.iter().map(|v| v.into_pyobject(py).unwrap())).ok()?;
            Some(PyTuple::new(py, [PyString::new(py, KEYS[fi]).into_any(), t.into_any()]).ok()?.into_any().unbind())
        }
    }
}

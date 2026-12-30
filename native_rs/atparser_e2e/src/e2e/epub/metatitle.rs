// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use crate::tir::ir::*;
use crate::tir::sym::*;
use crate::util::{is_space, strip, R};
use std::collections::HashMap;

fn matches_total(a: &[char], b: &[char]) -> usize {
    let mut b2j: HashMap<char, Vec<usize>> = HashMap::new();
    for (i, c) in b.iter().enumerate() {
        b2j.entry(*c).or_default().push(i);
    }
    if b.len() >= 200 {
        let ntest = b.len() / 100 + 1;
        b2j.retain(|_, v| v.len() <= ntest);
    }
    let find = |alo: usize, ahi: usize, blo: usize, bhi: usize| -> (usize, usize, usize) {
        let (mut besti, mut bestj, mut bestsize) = (alo, blo, 0usize);
        let mut j2len: HashMap<usize, usize> = HashMap::new();
        for i in alo..ahi {
            let mut newj2len: HashMap<usize, usize> = HashMap::new();
            if let Some(js) = b2j.get(&a[i]) {
                for &j in js {
                    if j < blo {
                        continue;
                    }
                    if j >= bhi {
                        break;
                    }
                    let k = j2len.get(&(j.wrapping_sub(1))).copied().unwrap_or(0) + 1;
                    newj2len.insert(j, k);
                    if k > bestsize {
                        besti = i + 1 - k;
                        bestj = j + 1 - k;
                        bestsize = k;
                    }
                }
            }
            j2len = newj2len;
        }
        while besti > alo && bestj > blo && a[besti - 1] == b[bestj - 1] {
            besti -= 1;
            bestj -= 1;
            bestsize += 1;
        }
        while besti + bestsize < ahi && bestj + bestsize < bhi && a[besti + bestsize] == b[bestj + bestsize] {
            bestsize += 1;
        }
        (besti, bestj, bestsize)
    };
    let mut queue = vec![(0usize, a.len(), 0usize, b.len())];
    let mut total = 0usize;
    while let Some((alo, ahi, blo, bhi)) = queue.pop() {
        let (i, j, k) = find(alo, ahi, blo, bhi);
        if k > 0 {
            total += k;
            if alo < i && blo < j {
                queue.push((alo, i, blo, j));
            }
            if i + k < ahi && j + k < bhi {
                queue.push((i + k, ahi, j + k, bhi));
            }
        }
    }
    total
}

fn ratio(m: usize, len: usize) -> f64 {
    if len > 0 { 2.0 * m as f64 / len as f64 } else { 1.0 }
}

pub fn similar92(a: &str, b: &str) -> bool {
    let ac: Vec<char> = a.chars().collect();
    let bc: Vec<char> = b.chars().collect();
    let (la, lb) = (ac.len(), bc.len());
    if ratio(la.min(lb), la + lb) < 0.92 {
        return false;
    }
    let mut avail: HashMap<char, i64> = HashMap::new();
    for c in &bc {
        *avail.entry(*c).or_insert(0) += 1;
    }
    let mut m = 0usize;
    let mut av: HashMap<char, i64> = HashMap::new();
    for c in &ac {
        let n = match av.get(c) {
            Some(x) => *x,
            None => *avail.get(c).unwrap_or(&0),
        };
        av.insert(*c, n - 1);
        if n > 0 {
            m += 1;
        }
    }
    if ratio(m, la + lb) < 0.92 {
        return false;
    }
    ratio(matches_total(&ac, &bc), la + lb) >= 0.92
}

fn key(t: &str) -> R<String> {
    let mut s = String::with_capacity(t.len());
    let cs: Vec<char> = t.chars().collect();
    let mut i = 0;
    while i < cs.len() {
        if cs[i] == '<' {
            let mut j = i + 1;
            while j < cs.len() && cs[j] != '>' {
                j += 1;
            }
            if j < cs.len() && j > i + 1 {
                i = j + 1;
                continue;
            }
        }
        s.push(cs[i]);
        i += 1;
    }
    let mut o = String::new();
    for c in s.chars() {
        if c == '_' {
            continue;
        }
        if is_word_char(c) {
            o.push(c);
        }
    }
    Ok(o.to_lowercase())
}
fn is_word_char(c: char) -> bool {
    crate::unitab2::is_w(c)
}

pub fn metatitle(ir: &mut Ir, blocks: &[NId], title: Option<&str>) -> R<()> {
    let title = match title {
        Some(t) => t,
        None => return Ok(()),
    };
    let k = key(title)?;
    if k.chars().count() < 8 {
        return Ok(());
    }
    fn flat(ir: &Ir, bl: &[Val], depth: usize, out: &mut Vec<NId>) {
        for v in bl {
            if let Val::Node(n) = v {
                match ir.get(*n, T) {
                    Some(Val::Str(t)) if &**t == "table" && depth < 2 => {
                        if let Some(Val::List(rows)) = ir.get(*n, ROWS) {
                            for row in ir.list(*rows) {
                                if let Val::List(r) = row {
                                    for cell in ir.list(*r) {
                                        if let Val::Node(c) = cell {
                                            if let Some(Val::List(kids)) = ir.get(*c, KIDS) {
                                                flat(ir, ir.list(*kids), depth + 1, out);
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                    Some(Val::Str(t)) if &**t == "p" => out.push(*n),
                    _ => {}
                }
            }
        }
    }
    let top: Vec<Val> = blocks.iter().map(|b| Val::Node(*b)).collect();
    let mut allp: Vec<NId> = Vec::new();
    flat(ir, &top, 0, &mut allp);
    let gstr = |ir: &Ir, b: NId, k: Sym| -> Option<String> {
        match ir.get(b, k) {
            Some(Val::Str(s)) => Some(s.to_string()),
            _ => None,
        }
    };
    let size_of = |ir: &Ir, b: NId| -> f64 {
        if let Some(Val::Node(st)) = ir.get(b, STYLE) {
            match ir.get(*st, SIZE) {
                Some(Val::Float(f)) => return *f,
                Some(Val::Int(i)) => return *i as f64,
                _ => {}
            }
        }
        0.0
    };
    let bold_of = |ir: &Ir, b: NId| -> bool {
        if let Some(Val::Node(st)) = ir.get(b, STYLE) {
            return ir.get(*st, BOLD).map(|v| ir.truthy(v)).unwrap_or(false);
        }
        false
    };
    let mut seen = 0;
    for idx in 0..allp.len() {
        let b = allp[idx];
        seen += 1;
        if seen > 60 {
            return Ok(());
        }
        let tx = gstr(ir, b, TEXT).unwrap_or_default();
        let listed = ir.gtruthy(b, LIST);
        let in_cell = ir.gtruthy(b, IN_CELL);
        let role_ok = match ir.get(b, ROLE) {
            Some(Val::Str(r)) => &**r == "paragraph",
            None => true,
            _ => false,
        };
        if listed || in_cell || !role_ok || strip(&tx).contains('\n') || tx.chars().count() > 300 {
            continue;
        }
        let kb = key(&tx)?;
        if kb.chars().count() >= 8 && (kb == k || similar92(&kb, &k)) {
            if ir.gtruthy(b, OUTLINE) {
                return Ok(());
            }
            let i = idx;
            let later = allp[i + 1..].iter().map(|x| size_of(ir, *x)).fold(0.0f64, |a, b| a.max(b));
            let mut rivals: Vec<NId> = Vec::new();
            for &x in &allp[..i] {
                if !ir.gtruthy(x, OUTLINE) && bold_of(ir, x) && size_of(ir, x) > later && later > 0.0 && !ir.gtruthy(x, LIST) {
                    let rok = match ir.get(x, ROLE) {
                        Some(Val::Str(r)) => &**r == "paragraph",
                        None => true,
                        _ => false,
                    };
                    if rok {
                        rivals.push(x);
                    }
                }
            }
            let mkstyle = |ir: &mut Ir, sz: f64, bold: bool| -> Val { Val::Node(ir.new_node(vec![(SIZE, Val::Float(sz)), (BOLD, Val::Bool(bold))])) };
            if rivals.is_empty() {
                let any_outline = allp.iter().any(|x| ir.gtruthy(*x, OUTLINE));
                let any_face = allp[..i].iter().any(|x| bold_of(ir, *x) || size_of(ir, *x) > 12.5);
                if any_outline || any_face {
                    return Ok(());
                }
                ir.set(b, OUTLINE, Val::Int(1));
                let s = mkstyle(ir, 24.0, true);
                ir.set(b, STYLE, s);
                return Ok(());
            }
            for x in rivals {
                let s = mkstyle(ir, 12.0, false);
                ir.set(x, STYLE, s);
            }
            ir.set(b, OUTLINE, Val::Int(1));
            let s = mkstyle(ir, 24.0, true);
            ir.set(b, STYLE, s);
            return Ok(());
        }
    }
    Ok(())
}

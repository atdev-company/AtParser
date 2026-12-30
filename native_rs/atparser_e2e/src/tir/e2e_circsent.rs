// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use super::api::*;
use super::f5c_base::circ_fam;
use super::fam_f4::{doc_bullet_ranks, marker_kind};
use super::ir::*;
use super::rx;
use super::rxdata::structure as S;
use super::sym::*;
use crate::util::{strip, Bail, R};

fn srx(i: usize) -> rx::Rx {
    rx::Rx(S::PATS, i)
}
fn bl_nodes(ir: &Ir, bl: LId) -> R<Vec<NId>> {
    let mut out = Vec::with_capacity(ir.list(bl).len());
    for v in ir.list(bl) {
        match v {
            Val::Node(n) => out.push(*n),
            _ => return bail("circsent: block not dict"),
        }
    }
    Ok(out)
}
fn t_is(ir: &Ir, b: NId, s: &str) -> R<bool> {
    match ir.get(b, T) {
        Some(Val::Str(x)) => Ok(&**x == s),
        Some(_) => Ok(false),
        None => bail("KeyError t"),
    }
}
fn list_of(ir: &Ir, x: NId) -> R<Option<NId>> {
    match ir.get(x, LIST) {
        None | Some(Val::None) => Ok(None),
        Some(Val::Node(n)) => Ok(Some(*n)),
        _ => bail("circsent: list not dict"),
    }
}
fn level_of(ir: &Ir, l: NId) -> R<i64> {
    ir.int_or(l, LEVEL, 0)
}
fn text_or(ir: &Ir, x: NId) -> R<std::rc::Rc<str>> {
    match ir.get(x, TEXT) {
        None | Some(Val::None) => Ok(std::rc::Rc::from("")),
        Some(Val::Str(s)) => Ok(s.clone()),
        Some(v) => {
            if ir.truthy(v) {
                bail("text or: not str")
            } else {
                Ok(std::rc::Rc::from(""))
            }
        }
    }
}
fn blank(ir: &Ir, x: NId) -> R<bool> {
    Ok(strip(&text_or(ir, x)?).is_empty())
}
fn csrun(ir: &Ir, x: NId) -> R<Option<i64>> {
    match ir.get(x, _CSRUN) {
        None => Ok(None),
        Some(v) => {
            if !ir.truthy(v) {
                return Ok(None);
            }
            match v {
                Val::Int(i) => Ok(Some(*i)),
                _ => bail("_csrun not int"),
            }
        }
    }
}
fn is_head(ir: &Ir, x: NId) -> bool {
    matches!(ir.get(x, ROLE), Some(Val::Str(s)) if &**s == "heading")
}
fn same_circ_series(a: &str, b: &str) -> R<bool> {
    Ok(rx::is_match(srx(S::_CIRC_PFX), a)? && rx::is_match(srx(S::_CIRC_PFX), b)? && circ_fam(a) == circ_fam(b))
}
fn is_run_item(ir: &Ir, b: NId) -> R<bool> {
    Ok(t_is(ir, b, "p")? && list_of(ir, b)?.is_some() && csrun(ir, b)?.is_some())
}

pub fn circsent_depth(cx: &mut Cx, blocks: LId) -> R<()> {
    let bs = bl_nodes(&cx.ir, blocks)?;
    for &b in &bs {
        if t_is(&cx.ir, b, "box")? {
            match cx.ir.get(b, KIDS) {
                None => {}
                Some(Val::List(l)) => {
                    let l = *l;
                    circsent_depth(cx, l)?;
                }
                _ => return bail("box kids type"),
            }
        }
    }
    let n = bs.len();
    if cx.hc.on("circsent2")? {
        for k in 0..n {
            let b = bs[k];
            if !is_run_item(&cx.ir, b)? {
                continue;
            }
            let mut c0: Option<i64> = None;
            for &x in &bs[k + 1..] {
                if !t_is(&cx.ir, x, "p")? {
                    break;
                }
                if blank(&cx.ir, x)? && list_of(&cx.ir, x)?.is_none() {
                    continue;
                }
                if list_of(&cx.ir, x)?.is_none() || csrun(&cx.ir, x)?.is_some() || is_head(&cx.ir, x) {
                    break;
                }
                c0 = Some(level_of(&cx.ir, list_of(&cx.ir, x)?.unwrap())?);
                break;
            }
            let bl = list_of(&cx.ir, b)?.unwrap();
            let d = level_of(&cx.ir, bl)?;
            if c0 == Some(0) && d > 0 && cx.hc.on("r156Adep")? {
                cx.ir.set(bl, LEVEL, Val::Int(0));
                for &x in &bs[k + 1..] {
                    if !t_is(&cx.ir, x, "p")? {
                        break;
                    }
                    if blank(&cx.ir, x)? && list_of(&cx.ir, x)?.is_none() {
                        continue;
                    }
                    if list_of(&cx.ir, x)?.is_none() || csrun(&cx.ir, x)?.is_some() || is_head(&cx.ir, x) {
                        break;
                    }
                    let xl = list_of(&cx.ir, x)?.unwrap();
                    let lv = level_of(&cx.ir, xl)?;
                    cx.ir.set(xl, LEVEL, Val::Int(5.min(lv + 1)));
                }
            } else if matches!(c0, Some(c) if 1 <= c && c <= d) {
                cx.ir.set(bl, LEVEL, Val::Int(c0.unwrap() - 1));
            } else if matches!(c0, Some(c) if c > d + 1) {
                let c0 = c0.unwrap();
                for &x in &bs[k + 1..] {
                    if !t_is(&cx.ir, x, "p")? {
                        break;
                    }
                    if blank(&cx.ir, x)? && list_of(&cx.ir, x)?.is_none() {
                        continue;
                    }
                    if list_of(&cx.ir, x)?.is_none() || csrun(&cx.ir, x)?.is_some() || is_head(&cx.ir, x) {
                        break;
                    }
                    let xl = list_of(&cx.ir, x)?.unwrap();
                    let lv = level_of(&cx.ir, xl)?;
                    if lv < c0 {
                        break;
                    }
                    let cur = cx.ir.req_int(xl, LEVEL)?;
                    cx.ir.set(xl, LEVEL, Val::Int(cur - (c0 - d - 1)));
                }
            }
        }
    }
    let mut runs: Vec<(i64, Vec<usize>)> = vec![];
    for k in 0..n {
        let b = bs[k];
        if is_run_item(&cx.ir, b)? {
            let key = csrun(&cx.ir, b)?.unwrap();
            match runs.iter_mut().find(|r| r.0 == key) {
                Some(r) => r.1.push(k),
                None => runs.push((key, vec![k])),
            }
        }
    }
    for (_, ks) in runs.iter() {
        let mut d = i64::MAX;
        for &k in ks {
            let l = list_of(&cx.ir, bs[k])?.ok_or_else(|| Bail("list gone".into()))?;
            d = d.min(level_of(&cx.ir, l)?);
        }
        if cx.hc.on("r156Adep")? {
            let t0 = text_or(&cx.ir, bs[ks[0]])?;
            for &x in bs[..ks[0]].iter().rev() {
                if !t_is(&cx.ir, x, "p")? {
                    continue;
                }
                let xt = text_or(&cx.ir, x)?;
                if !t0.is_empty() && !xt.is_empty() && same_circ_series(&t0, &xt)? {
                    if is_head(&cx.ir, x) {
                        d = 0;
                    }
                    break;
                }
                if is_head(&cx.ir, x) && !rx::is_match(srx(S::_CIRC_PFX), &xt)? && !rx::is_match(srx(226), &xt)? {
                    break;
                }
            }
        }
        if cx.hc.on("circsent2")? {
            let mut pv: Option<NId> = None;
            for &x in bs[..ks[0]].iter().rev() {
                if !t_is(&cx.ir, x, "p")? || !blank(&cx.ir, x)? || list_of(&cx.ir, x)?.is_some() {
                    pv = Some(x);
                    break;
                }
            }
            if let Some(p) = pv {
                if t_is(&cx.ir, p, "p")? && is_head(&cx.ir, p) {
                    d = 0;
                }
            }
        }
        for &k in ks {
            let bl = list_of(&cx.ir, bs[k])?.ok_or_else(|| Bail("list gone".into()))?;
            let old = level_of(&cx.ir, bl)?;
            if old == d {
                continue;
            }
            let delta = d - old;
            cx.ir.set(bl, LEVEL, Val::Int(d));
            for &x in &bs[k + 1..] {
                if !t_is(&cx.ir, x, "p")? || csrun(&cx.ir, x)?.is_some() {
                    break;
                }
                let xl = list_of(&cx.ir, x)?;
                let lv = match xl {
                    Some(l) => Some(level_of(&cx.ir, l)?),
                    None => None,
                };
                if lv.is_none() || lv.unwrap() <= old {
                    if !blank(&cx.ir, x)? || xl.is_some() {
                        break;
                    }
                    continue;
                }
                let xl = xl.unwrap();
                cx.ir.set(xl, LEVEL, Val::Int((d + 1).max(5.min(lv.unwrap() + delta))));
            }
        }
    }
    Ok(())
}

pub fn r151_kid(cx: &mut Cx, blocks: LId) -> R<()> {
    let bs = bl_nodes(&cx.ir, blocks)?;
    for &b in &bs {
        if t_is(&cx.ir, b, "box")? {
            match cx.ir.get(b, KIDS) {
                None => {}
                Some(Val::List(l)) => {
                    let l = *l;
                    r151_kid(cx, l)?;
                }
                _ => return bail("box kids type"),
            }
        }
    }
    let mut rk: Option<Vec<(String, usize)>> = None;
    let n = bs.len();
    let truthy_key = |ir: &Ir, x: NId, k: Sym| ir.gtruthy(x, k);
    for k in 0..n {
        let b = bs[k];
        if !is_run_item(&cx.ir, b)? {
            continue;
        }
        let d = level_of(&cx.ir, list_of(&cx.ir, b)?.unwrap())?;
        let mut j = k + 1;
        while j < n {
            let x = bs[j];
            if !t_is(&cx.ir, x, "p")? || is_head(&cx.ir, x) {
                break;
            }
            let xl = list_of(&cx.ir, x)?;
            let xl = match xl {
                None => {
                    let tx = text_or(&cx.ir, x)?;
                    let tx = strip(&tx);
                    if !tx.is_empty() && !rx::is_match(srx(S::NOTE_RE), tx)? {
                        break;
                    }
                    j += 1;
                    continue;
                }
                Some(l) => l,
            };
            if csrun(&cx.ir, x)?.is_some() {
                break;
            }
            if truthy_key(&cx.ir, xl, EXPLICIT) {
                j += 1;
                continue;
            }
            let lv = level_of(&cx.ir, xl)?;
            let note = truthy_key(&cx.ir, xl, NOTE);
            if lv < d && !note {
                break;
            }
            if lv == d && !note {
                if rk.is_none() {
                    rk = Some(doc_bullet_ranks(&cx.ir, blocks)?);
                }
                let mk = marker_kind(&cx.ir, x)?;
                if mk.starts_with("b:") {
                    let key = &mk[2..];
                    if rk.as_ref().unwrap().iter().any(|e| e.0 == key && e.1 == 0) {
                        break;
                    }
                }
                let delta = d + 1 - lv;
                let mut m = j;
                while m < n && t_is(&cx.ir, bs[m], "p")? {
                    let y = bs[m];
                    let yl = list_of(&cx.ir, y)?;
                    let ylv = match yl {
                        Some(l) => Some(level_of(&cx.ir, l)?),
                        None => None,
                    };
                    if m > j && (yl.is_none() || ylv.unwrap() <= lv || csrun(&cx.ir, y)?.is_some()) {
                        if yl.is_none() && blank(&cx.ir, y)? {
                            m += 1;
                            continue;
                        }
                        if yl.is_none() {
                            let yt = text_or(&cx.ir, y)?;
                            if rx::is_match(srx(S::NOTE_RE), strip(&yt))? {
                                m += 1;
                                continue;
                            }
                        }
                        break;
                    }
                    if let Some(l) = yl {
                        if !truthy_key(&cx.ir, l, EXPLICIT) {
                            cx.ir.set(l, LEVEL, Val::Int(5.min(ylv.unwrap() + delta)));
                        }
                    }
                    m += 1;
                }
                j = m;
                continue;
            }
            j += 1;
        }
    }
    Ok(())
}

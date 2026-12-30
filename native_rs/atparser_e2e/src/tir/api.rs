// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use super::ir::*;
use super::sym::*;
use crate::util::{is_space, strip, Bail, R};

pub struct Cx {
    pub ir: Ir,
    pub hc: super::hc::Hc,
}

pub fn node(v: &Val) -> R<NId> {
    match v {
        Val::Node(n) => Ok(*n),
        _ => bail("expected dict"),
    }
}
pub fn list_id(v: &Val) -> R<LId> {
    match v {
        Val::List(l) => Ok(*l),
        _ => bail("expected list"),
    }
}
pub fn t_eq(ir: &Ir, b: &Val, s: &str) -> R<bool> {
    match b {
        Val::Node(n) => match ir.get(*n, T) {
            Some(Val::Str(x)) => Ok(&**x == s),
            Some(_) => Ok(false),
            None => bail("KeyError t"),
        },
        _ => bail("t_eq: not a dict"),
    }
}
pub fn t_in(ir: &Ir, b: &Val, ss: &[&str]) -> R<bool> {
    match b {
        Val::Node(n) => match ir.get(*n, T) {
            Some(Val::Str(x)) => Ok(ss.contains(&&**x)),
            Some(_) => Ok(false),
            None => bail("KeyError t"),
        },
        _ => bail("t_in: not a dict"),
    }
}
pub fn text_nonblank(ir: &Ir, n: NId) -> R<bool> {
    Ok(!strip(ir.str_or(n, TEXT, "")?).is_empty())
}
pub fn clen(s: &str) -> usize {
    if s.is_ascii() {
        s.len()
    } else {
        s.chars().count()
    }
}
pub fn head(s: &str, n: usize) -> &str {
    if s.is_ascii() {
        return &s[..n.min(s.len())];
    }
    match s.char_indices().nth(n) {
        Some((i, _)) => &s[..i],
        None => s,
    }
}
pub fn isspace_all(s: &str) -> bool {
    !s.is_empty() && s.chars().all(is_space)
}
pub fn numf(v: &Val) -> R<f64> {
    match v {
        Val::Int(i) => Ok(*i as f64),
        Val::Float(f) if !f.is_nan() => Ok(*f),
        _ => bail("numf"),
    }
}
pub fn ci(ir: &Ir, c: NId, k: Sym) -> R<i64> {
    ir.req_int(c, k)
}
pub fn dict_or_empty(ir: &mut Ir, n: NId, k: Sym) -> R<NId> {
    match ir.get(n, k) {
        None | Some(Val::None) => Ok(ir.new_node(vec![])),
        Some(Val::Node(x)) => {
            let x = *x;
            if ir.len(x) == 0 {
                Ok(ir.new_node(vec![]))
            } else {
                Ok(x)
            }
        }
        _ => bail("dict_or_empty"),
    }
}
pub fn cells_of(ir: &Ir, t: NId) -> R<Vec<NId>> {
    let rows = ir.req_list(t, ROWS)?;
    let mut out = vec![];
    for r in ir.list(rows) {
        let rl = list_id(r)?;
        for c in ir.list(rl) {
            out.push(node(c)?);
        }
    }
    Ok(out)
}
pub fn deepcopy(ir: &mut Ir, v: &Val) -> Val {
    fn go(ir: &mut Ir, v: &Val, mn: &mut std::collections::HashMap<NId, NId>, ml: &mut std::collections::HashMap<LId, LId>) -> Val {
        match v {
            Val::Node(n) => {
                if let Some(x) = mn.get(n) {
                    return Val::Node(*x);
                }
                let nn = ir.new_node(vec![]);
                mn.insert(*n, nn);
                let items = ir.nodes[*n as usize].items.clone();
                let mut out = Vec::with_capacity(items.len());
                for (k, x) in items.iter() {
                    let y = if *k == crate::tir::sym::sym("_underix") { Val::Int(-1) } else { go(ir, x, mn, ml) };
                    out.push((*k, y));
                }
                ir.nodes[nn as usize].items = out;
                Val::Node(nn)
            }
            Val::List(l) => {
                if let Some(x) = ml.get(l) {
                    return Val::List(*x);
                }
                let nl = ir.new_list(vec![]);
                ml.insert(*l, nl);
                let vs = ir.lists[*l as usize].v.clone();
                let mut out = Vec::with_capacity(vs.len());
                for x in vs.iter() {
                    out.push(go(ir, x, mn, ml));
                }
                ir.lists[nl as usize].v = out;
                Val::List(nl)
            }
            Val::Tuple(t) => Val::Tuple(std::rc::Rc::new(t.iter().map(|x| go(ir, x, mn, ml)).collect())),
            x => x.clone(),
        }
    }
    go(ir, v, &mut Default::default(), &mut Default::default())
}
pub fn unused(_: Bail) {}

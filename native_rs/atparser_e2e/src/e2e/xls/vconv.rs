// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use crate::tir::ir::*;
use crate::tir::rx::FxMap;
use crate::tir::sym::*;
use crate::util::{Bail, R};
use crate::val::V;
use std::rc::Rc;

pub struct VConv<'a> {
    pub ir: &'a mut Ir,
    /// lists and dicts met before, kept only for those that have more than one owner
    memo: FxMap<usize, Val>,
    /// the few key names, found by the address of their literal
    keys: Vec<(*const u8, usize, Sym)>,
}
impl<'a> VConv<'a> {
    pub fn new(ir: &'a mut Ir) -> VConv<'a> {
        VConv { ir, memo: FxMap::default(), keys: Vec::new() }
    }
    fn key(&mut self, k: &'static str) -> Sym {
        if let Some(e) = self.keys.iter().find(|e| e.0 == k.as_ptr() && e.1 == k.len()) {
            return e.2;
        }
        let s = sym(k);
        self.keys.push((k.as_ptr(), k.len(), s));
        s
    }
    pub fn val(&mut self, v: &V) -> R<Val> {
        Ok(match v {
            V::None => Val::None,
            V::Bool(b) => Val::Bool(*b),
            V::Int(i) => Val::Int(*i),
            V::Float(f) => Val::Float(*f),
            V::Str(s) => Val::Str(s.clone()),
            V::Tuple(t) => {
                let mut o = Vec::with_capacity(t.len());
                for x in t.iter() {
                    o.push(self.val(x)?);
                }
                Val::Tuple(Rc::new(o))
            }
            V::List(l) => {
                // one owner: the value can be reached in one way only, so it cannot come again
                let p = (Rc::strong_count(l) > 1).then(|| Rc::as_ptr(l) as usize);
                if let Some(x) = p.and_then(|p| self.memo.get(&p)) {
                    return Ok(x.clone());
                }
                let id = self.ir.new_list(vec![]);
                if let Some(p) = p {
                    self.memo.insert(p, Val::List(id));
                }
                let src = l.borrow();
                let mut o = Vec::with_capacity(src.len());
                for x in src.iter() {
                    o.push(self.val(x)?);
                }
                self.ir.lists[id as usize].v = o;
                Val::List(id)
            }
            V::Dict(d) => {
                let p = (Rc::strong_count(d) > 1).then(|| Rc::as_ptr(d) as usize);
                if let Some(x) = p.and_then(|p| self.memo.get(&p)) {
                    return Ok(x.clone());
                }
                let id = self.ir.new_node(vec![]);
                if let Some(p) = p {
                    self.memo.insert(p, Val::Node(id));
                }
                let src = d.borrow();
                let mut o = Vec::with_capacity(src.len());
                for (k, x) in src.iter() {
                    let ks = self.key(k);
                    o.push((ks, self.val(x)?));
                }
                self.ir.nodes[id as usize].items = o;
                Val::Node(id)
            }
            V::Py(_) => return Err(Bail("e2e: python object in reader value".into())),
        })
    }
}

// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use crate::tir::ir::*;
use crate::tir::sym::*;
use crate::util::{Bail, R};
use crate::val::V;
use std::collections::HashMap;
use std::rc::Rc;

pub struct VConv<'a> {
    pub ir: &'a mut Ir,
    memo: HashMap<usize, Val>,
    keys: HashMap<&'static str, Sym>,
}
impl<'a> VConv<'a> {
    pub fn new(ir: &'a mut Ir) -> VConv<'a> {
        VConv { ir, memo: HashMap::new(), keys: HashMap::new() }
    }
    fn key(&mut self, k: &'static str) -> Sym {
        if let Some(s) = self.keys.get(k) {
            return *s;
        }
        let s = sym(k);
        self.keys.insert(k, s);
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
                let p = Rc::as_ptr(l) as usize;
                if let Some(x) = self.memo.get(&p) {
                    return Ok(x.clone());
                }
                let id = self.ir.new_list(vec![]);
                self.memo.insert(p, Val::List(id));
                let src = l.borrow();
                let mut o = Vec::with_capacity(src.len());
                for x in src.iter() {
                    o.push(self.val(x)?);
                }
                self.ir.lists[id as usize].v = o;
                Val::List(id)
            }
            V::Dict(d) => {
                let p = Rc::as_ptr(d) as usize;
                if let Some(x) = self.memo.get(&p) {
                    return Ok(x.clone());
                }
                let id = self.ir.new_node(vec![]);
                self.memo.insert(p, Val::Node(id));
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

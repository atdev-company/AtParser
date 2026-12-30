// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use crate::tir::ir::*;
use crate::tir::rx::FxMap;
use crate::tir::sym::*;
use crate::util::R;
use crate::val::V;
use std::rc::Rc;

pub struct VConv<'a> {
    pub ir: &'a mut Ir,
    md: FxMap<usize, NId>,
    ml: FxMap<usize, LId>,
    keys: FxMap<(usize, usize), Sym>,
}
impl<'a> VConv<'a> {
    pub fn new(ir: &'a mut Ir) -> VConv<'a> {
        VConv { ir, md: FxMap::default(), ml: FxMap::default(), keys: FxMap::default() }
    }
    fn key(&mut self, k: &'static str) -> Sym {
        let kk = (k.as_ptr() as usize, k.len());
        if let Some(s) = self.keys.get(&kk) {
            return *s;
        }
        let s = sym(k);
        self.keys.insert(kk, s);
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
                let shared = Rc::strong_count(l) > 1;
                let key = Rc::as_ptr(l) as *const u8 as usize;
                if shared {
                    if let Some(id) = self.ml.get(&key) {
                        return Ok(Val::List(*id));
                    }
                }
                let src = l.borrow();
                let mut o = Vec::with_capacity(src.len());
                for x in src.iter() {
                    o.push(self.val(x)?);
                }
                let id = self.ir.new_list(o);
                if shared {
                    self.ml.insert(key, id);
                }
                Val::List(id)
            }
            V::Dict(d) => {
                let shared = Rc::strong_count(d) > 1;
                let key = Rc::as_ptr(d) as *const u8 as usize;
                if shared {
                    if let Some(id) = self.md.get(&key) {
                        return Ok(Val::Node(*id));
                    }
                }
                let src = d.borrow();
                let mut o = Vec::with_capacity(src.len());
                for (k, x) in src.iter() {
                    let ks = self.key(k);
                    o.push((ks, self.val(x)?));
                }
                let id = self.ir.new_node(o);
                if shared {
                    self.md.insert(key, id);
                }
                Val::Node(id)
            }
            V::Py(_) => return Err(crate::util::Bail("vconv: py object".into())),
        })
    }
}

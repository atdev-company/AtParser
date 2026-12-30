// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use crate::tir::ir::*;
use crate::tir::sym::{self, Sym};
use crate::util::{Bail, R};
use crate::val::V;
use crate::tir::rx::FxMap as HashMap;

#[inline]
fn key(k: &str) -> Sym {
    match k {
        "t" => sym::T, "text" => sym::TEXT, "style" => sym::STYLE,
        "size" => sym::SIZE, "bold" => sym::BOLD, "page" => sym::PAGE,
        "role" => sym::ROLE, "links" => sym::LINKS, "pinfo" => sym::PINFO,
        "left" => sym::LEFT, "align" => sym::ALIGN, "box" => sym::BOX,
        "list" => sym::LIST, "kind" => sym::KIND, "geom" => sym::GEOM,
        _ => sym::sym(k),
    }
}

pub struct ToIr<'a> {
    pub ir: &'a mut Ir,
    memo: HashMap<usize, Val>,
}
impl<'a> ToIr<'a> {
    pub fn new(ir: &'a mut Ir) -> ToIr<'a> {
        ToIr { ir, memo: HashMap::default() }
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
                Val::Tuple(std::rc::Rc::new(o))
            }
            V::List(l) => {
                let k = std::rc::Rc::as_ptr(l) as *const u8 as usize;
                let shared = std::rc::Rc::strong_count(l) > 1;
                if let Some(x) = shared.then(|| self.memo.get(&k)).flatten() {
                    return Ok(x.clone());
                }
                let id = self.ir.new_list(vec![]);
                if shared { self.memo.insert(k, Val::List(id)); }
                let items = l.borrow();
                let mut o = Vec::with_capacity(items.len());
                for x in items.iter() {
                    o.push(self.val(x)?);
                }
                self.ir.lists[id as usize].v = o;
                Val::List(id)
            }
            V::Dict(d) => {
                let k = std::rc::Rc::as_ptr(d) as *const u8 as usize;
                let shared = std::rc::Rc::strong_count(d) > 1;
                if let Some(x) = shared.then(|| self.memo.get(&k)).flatten() {
                    return Ok(x.clone());
                }
                let id = self.ir.new_node(vec![]);
                if shared { self.memo.insert(k, Val::Node(id)); }
                let items = d.borrow();
                let mut o = Vec::with_capacity(items.len());
                for (kn, x) in items.iter() {
                    o.push((key(kn), self.val(x)?));
                }
                self.ir.nodes[id as usize].items = o;
                Val::Node(id)
            }
            V::Py(_) => return Err(Bail("python object in IR".into())),
        })
    }
}

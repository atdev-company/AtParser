// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use crate::tir::ir::*;
use crate::tir::sym::*;
use crate::util::{Bail, R};
use crate::val::V;
use crate::tir::rx::FxMap as HashMap;
use std::rc::Rc;

#[derive(Default)]
pub struct V2I {
    md: HashMap<usize, NId>,
    ml: HashMap<usize, LId>,
    keys: HashMap<(usize, usize), Sym>,
    pub aliased: bool,
}
impl V2I {
    pub fn new() -> V2I {
        V2I::default()
    }
    fn key(&mut self, k: &'static str) -> Sym {
        match k {
            "t" => return T, "text" => return TEXT, "style" => return STYLE,
            "role" => return ROLE, "page" => return PAGE, "pinfo" => return PINFO,
            "size" => return SIZE, "font" => return FONT, "bold" => return BOLD,
            "italic" => return ITALIC, "color" => return COLOR, "left" => return LEFT,
            "align" => return ALIGN, "links" => return LINKS, "style_name" => return STYLE_NAME,
            "nchars" => return NCHARS, _ => (),
        }
        let id = (k.as_ptr() as usize, k.len());
        if let Some(s) = self.keys.get(&id) {
            return *s;
        }
        let s = sym(k);
        self.keys.insert(id, s);
        s
    }
    pub fn go(&mut self, ir: &mut Ir, v: &V) -> R<Val> {
        Ok(match v {
            V::None => Val::None,
            V::Bool(b) => Val::Bool(*b),
            V::Int(i) => Val::Int(*i),
            V::Float(f) => Val::Float(*f),
            V::Str(s) => Val::Str(s.clone()),
            V::Tuple(t) => {
                let mut o = Vec::with_capacity(t.len());
                for x in t.iter() {
                    o.push(self.go(ir, x)?);
                }
                Val::Tuple(Rc::new(o))
            }
            V::List(l) => {
                let p = Rc::as_ptr(l) as *const u8 as usize;
                let shared = Rc::strong_count(l) > 1;
                if let Some(id) = shared.then(|| self.ml.get(&p)).flatten() {
                    self.aliased = true;
                    return Ok(Val::List(*id));
                }
                let id = ir.new_list(vec![]);
                if shared { self.ml.insert(p, id); }
                let src = l.borrow();
                let mut o = Vec::with_capacity(src.len());
                for x in src.iter() {
                    o.push(self.go(ir, x)?);
                }
                ir.lists[id as usize].v = o;
                Val::List(id)
            }
            V::Dict(d) => {
                let p = Rc::as_ptr(d) as *const u8 as usize;
                let shared = Rc::strong_count(d) > 1;
                if let Some(id) = shared.then(|| self.md.get(&p)).flatten() {
                    self.aliased = true;
                    return Ok(Val::Node(*id));
                }
                let id = ir.new_node(vec![]);
                if shared { self.md.insert(p, id); }
                let src = d.borrow();
                let mut o = Vec::with_capacity(src.len());
                for (k, x) in src.iter() {
                    let ks = self.key(k);
                    o.push((ks, self.go(ir, x)?));
                }
                ir.nodes[id as usize].items = o;
                Val::Node(id)
            }
            V::Py(_) => return Err(Bail("v2ir: Py".into())),
        })
    }
}

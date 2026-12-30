// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use super::ir::*;
use super::sym::*;
use crate::util::{Bail, R};
use pyo3::prelude::*;
use pyo3::types::{PyBool, PyDict, PyFloat, PyInt, PyList, PyString, PyTuple};
use std::collections::HashMap;

const MAX_DEPTH: usize = 300;

pub struct Conv<'a> {
    pub ir: &'a mut Ir,
    memo: HashMap<usize, Val>,
    keys: HashMap<usize, Sym>,
    stack: Vec<usize>,
}
impl<'a> Conv<'a> {
    pub fn new(ir: &'a mut Ir) -> Conv<'a> {
        Conv { ir, memo: HashMap::new(), keys: HashMap::new(), stack: vec![] }
    }
    pub fn val(&mut self, o: &Bound<'_, PyAny>) -> R<Val> {
        self.go(o, 0)
    }
    fn go(&mut self, o: &Bound<'_, PyAny>, depth: usize) -> R<Val> {
        if o.is_none() {
            return Ok(Val::None);
        }
        if let Ok(b) = o.cast_exact::<PyBool>() {
            return Ok(Val::Bool(b.is_true()));
        }
        if o.is_exact_instance_of::<PyInt>() {
            return o.extract::<i64>().map(Val::Int).map_err(|_| Bail("big int".into()));
        }
        if o.is_exact_instance_of::<PyFloat>() {
            return o.extract::<f64>().map(Val::Float).map_err(|_| Bail("float".into()));
        }
        if let Ok(s) = o.cast_exact::<PyString>() {
            return match s.extract::<String>() {
                Ok(t) => Ok(Val::Str(t.as_str().into())),
                Err(_) => Err(Bail("surrogate str".into())),
            };
        }
        if depth > MAX_DEPTH {
            return Err(Bail("depth".into()));
        }
        let key = o.as_ptr() as usize;
        if let Ok(l) = o.cast_exact::<PyList>() {
            if let Some(v) = self.memo.get(&key) {
                return Ok(v.clone());
            }
            if self.stack.contains(&key) {
                return Err(Bail("cycle".into()));
            }
            let id = self.ir.add_orig_list(o.clone().unbind());
            self.memo.insert(key, Val::List(id));
            self.stack.push(key);
            let mut vs = Vec::with_capacity(l.len());
            for x in l.iter() {
                vs.push(self.go(&x, depth + 1)?);
            }
            self.stack.pop();
            self.ir.lists[id as usize].v = vs;
            return Ok(Val::List(id));
        }
        if let Ok(d) = o.cast_exact::<PyDict>() {
            if let Some(v) = self.memo.get(&key) {
                return Ok(v.clone());
            }
            if self.stack.contains(&key) {
                return Err(Bail("cycle".into()));
            }
            let id = self.ir.add_orig_node(o.clone().unbind());
            self.memo.insert(key, Val::Node(id));
            self.stack.push(key);
            let mut items = Vec::with_capacity(d.len());
            for (k, v) in d.iter() {
                let kp = k.as_ptr() as usize;
                let ks = match self.keys.get(&kp) {
                    Some(s) => *s,
                    None => {
                        let ksr = k.cast_exact::<PyString>().map_err(|_| Bail("non-str key".into()))?;
                        let t: String = ksr.extract().map_err(|_| Bail("key surrogate".into()))?;
                        let s = sym(&t);
                        self.keys.insert(kp, s);
                        s
                    }
                };
                items.push((ks, self.go(&v, depth + 1)?));
            }
            self.stack.pop();
            self.ir.finish_node(id, items);
            return Ok(Val::Node(id));
        }
        if let Ok(t) = o.cast_exact::<PyTuple>() {
            let mut vs = Vec::with_capacity(t.len());
            for x in t.iter() {
                vs.push(self.go(&x, depth + 1)?);
            }
            return Ok(Val::Tuple(std::rc::Rc::new(vs)));
        }
        Err(Bail("unsupported type".into()))
    }
}

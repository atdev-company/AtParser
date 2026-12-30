// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use super::sym::*;
use crate::util::{Bail, R};
use pyo3::prelude::*;
use std::rc::Rc;

pub type NId = u32;
pub type LId = u32;

#[derive(Clone, Debug)]
pub enum Val {
    None,
    Bool(bool),
    Int(i64),
    Float(f64),
    Str(Rc<str>),
    Tuple(Rc<Vec<Val>>),
    Node(NId),
    List(LId),
}
pub fn vstr(s: &str) -> Val {
    Val::Str(Rc::from(s))
}

pub struct Node {
    pub py: Option<Py<PyAny>>,
    pub orig: bool,
    pub items: Vec<(Sym, Val)>,
    stable: u32,
    dirty: Vec<Sym>,
    queued: bool,
}
pub struct PList {
    pub py: Option<Py<PyAny>>,
    pub orig: bool,
    pub v: Vec<Val>,
    queued: bool,
}

#[derive(Default)]
pub struct Ir {
    pub nodes: Vec<Node>,
    pub lists: Vec<PList>,
    pub queue: Vec<(bool, u32)>,
}

impl Val {
    #[inline]
    pub fn is_none(&self) -> bool {
        matches!(self, Val::None)
    }
}

pub fn bail<T>(m: &str) -> R<T> {
    Err(Bail(m.to_string()))
}

impl Ir {
    pub fn new() -> Ir {
        Ir::default()
    }
    pub fn new_node(&mut self, items: Vec<(Sym, Val)>) -> NId {
        self.nodes.push(Node { py: None, orig: false, items, stable: 0, dirty: vec![], queued: false });
        (self.nodes.len() - 1) as u32
    }
    pub fn new_list(&mut self, v: Vec<Val>) -> LId {
        self.lists.push(PList { py: None, orig: false, v, queued: false });
        (self.lists.len() - 1) as u32
    }
    pub(super) fn add_orig_node(&mut self, py: Py<PyAny>) -> NId {
        self.nodes.push(Node { py: Some(py), orig: true, items: vec![], stable: 0, dirty: vec![], queued: false });
        (self.nodes.len() - 1) as u32
    }
    pub(super) fn add_orig_list(&mut self, py: Py<PyAny>) -> LId {
        self.lists.push(PList { py: Some(py), orig: true, v: vec![], queued: false });
        (self.lists.len() - 1) as u32
    }
    pub(super) fn finish_node(&mut self, n: NId, items: Vec<(Sym, Val)>) {
        let nd = &mut self.nodes[n as usize];
        nd.stable = items.len() as u32;
        nd.items = items;
    }
    pub fn dict_copy(&mut self, n: NId) -> NId {
        let items = self.nodes[n as usize].items.clone();
        self.new_node(items)
    }
    pub fn list_copy(&mut self, l: LId) -> LId {
        let v = self.lists[l as usize].v.clone();
        self.new_list(v)
    }
    #[inline]
    pub fn get(&self, n: NId, k: Sym) -> Option<&Val> {
        for e in &self.nodes[n as usize].items {
            if e.0 == k {
                return Some(&e.1);
            }
        }
        None
    }
    #[inline]
    pub fn has(&self, n: NId, k: Sym) -> bool {
        self.get(n, k).is_some()
    }
    #[inline]
    pub fn len(&self, n: NId) -> usize {
        self.nodes[n as usize].items.len()
    }
    #[inline]
    pub fn list(&self, l: LId) -> &Vec<Val> {
        &self.lists[l as usize].v
    }
    #[inline]
    pub fn truthy(&self, v: &Val) -> bool {
        match v {
            Val::None => false,
            Val::Bool(b) => *b,
            Val::Int(i) => *i != 0,
            Val::Float(f) => *f != 0.0,
            Val::Str(s) => !s.is_empty(),
            Val::Tuple(t) => !t.is_empty(),
            Val::Node(n) => !self.nodes[*n as usize].items.is_empty(),
            Val::List(l) => !self.lists[*l as usize].v.is_empty(),
        }
    }
    #[inline]
    pub fn gtruthy(&self, n: NId, k: Sym) -> bool {
        match self.get(n, k) {
            Some(v) => self.truthy(v),
            None => false,
        }
    }
    pub fn req(&self, n: NId, k: Sym) -> R<&Val> {
        self.get(n, k).ok_or_else(|| Bail(format!("KeyError {}", name(k))))
    }
    #[inline]
    pub fn req_str(&self, n: NId, k: Sym) -> R<&str> {
        match self.get(n, k) {
            Some(Val::Str(s)) => Ok(s),
            _ => bail("req_str"),
        }
    }
    #[inline]
    pub fn str_or<'a>(&'a self, n: NId, k: Sym, dflt: &'a str) -> R<&'a str> {
        match self.get(n, k) {
            None => Ok(dflt),
            Some(Val::Str(s)) => Ok(s),
            _ => bail("str_or: not a str"),
        }
    }
    pub fn req_int(&self, n: NId, k: Sym) -> R<i64> {
        match self.get(n, k) {
            Some(Val::Int(i)) => Ok(*i),
            _ => bail("req_int"),
        }
    }
    #[inline]
    pub fn int_or(&self, n: NId, k: Sym, dflt: i64) -> R<i64> {
        match self.get(n, k) {
            None => Ok(dflt),
            Some(Val::Int(i)) => Ok(*i),
            Some(Val::Bool(b)) => Ok(*b as i64),
            _ => bail("int_or"),
        }
    }
    pub fn req_list(&self, n: NId, k: Sym) -> R<LId> {
        match self.get(n, k) {
            Some(Val::List(l)) => Ok(*l),
            _ => bail("req_list"),
        }
    }
    pub fn req_node(&self, n: NId, k: Sym) -> R<NId> {
        match self.get(n, k) {
            Some(Val::Node(x)) => Ok(*x),
            _ => bail("req_node"),
        }
    }
    pub fn nodes_of(&self, l: LId) -> R<Vec<NId>> {
        let mut out = Vec::with_capacity(self.lists[l as usize].v.len());
        for v in &self.lists[l as usize].v {
            match v {
                Val::Node(n) => out.push(*n),
                _ => return bail("nodes_of"),
            }
        }
        Ok(out)
    }
    pub fn node_list(&mut self, ns: &[NId]) -> LId {
        self.new_list(ns.iter().map(|n| Val::Node(*n)).collect())
    }
    fn touch_node(&mut self, n: NId) {
        let nd = &mut self.nodes[n as usize];
        if nd.orig && !nd.queued {
            nd.queued = true;
            self.queue.push((false, n));
        }
    }
    pub fn touch_list(&mut self, l: LId) {
        let pl = &mut self.lists[l as usize];
        if pl.orig && !pl.queued {
            pl.queued = true;
            self.queue.push((true, l));
        }
    }
    pub fn set(&mut self, n: NId, k: Sym, v: Val) {
        self.touch_node(n);
        let nd = &mut self.nodes[n as usize];
        for e in nd.items.iter_mut() {
            if e.0 == k {
                e.1 = v;
                if nd.orig && !nd.dirty.contains(&k) {
                    nd.dirty.push(k);
                }
                return;
            }
        }
        nd.items.push((k, v));
    }
    pub fn pop(&mut self, n: NId, k: Sym) -> Option<Val> {
        let nd = &mut self.nodes[n as usize];
        let i = nd.items.iter().position(|e| e.0 == k)?;
        self.touch_node(n);
        let nd = &mut self.nodes[n as usize];
        let (_, v) = nd.items.remove(i);
        if (i as u32) < nd.stable {
            nd.stable = i as u32;
        }
        Some(v)
    }
    pub fn setdefault(&mut self, n: NId, k: Sym, v: Val) {
        if !self.has(n, k) {
            self.set(n, k, v);
        }
    }
    pub fn list_push(&mut self, l: LId, v: Val) {
        self.touch_list(l);
        self.lists[l as usize].v.push(v);
    }
    pub fn list_set(&mut self, l: LId, i: usize, v: Val) {
        self.touch_list(l);
        self.lists[l as usize].v[i] = v;
    }
    pub fn list_extend(&mut self, l: LId, it: Vec<Val>) {
        self.touch_list(l);
        self.lists[l as usize].v.extend(it);
    }
    pub fn to_py<'py>(&mut self, py: Python<'py>, v: &Val) -> PyResult<Bound<'py, PyAny>> {
        use pyo3::types::{PyBool, PyDict, PyList, PyString, PyTuple};
        Ok(match v {
            Val::None => py.None().into_bound(py),
            Val::Bool(b) => PyBool::new(py, *b).to_owned().into_any(),
            Val::Int(i) => i.into_pyobject(py)?.into_any(),
            Val::Float(f) => f.into_pyobject(py)?.into_any(),
            Val::Str(s) => PyString::new(py, s).into_any(),
            Val::Tuple(t) => {
                let mut xs = Vec::with_capacity(t.len());
                for x in t.iter() {
                    xs.push(self.to_py(py, x)?);
                }
                PyTuple::new(py, xs)?.into_any()
            }
            Val::Node(n) => {
                if let Some(p) = &self.nodes[*n as usize].py {
                    return Ok(p.bind(py).clone());
                }
                let d = PyDict::new(py);
                self.nodes[*n as usize].py = Some(d.clone().into_any().unbind());
                let items = self.nodes[*n as usize].items.clone();
                for (k, x) in items.iter() {
                    let kn = name(*k);
                    d.set_item(&*kn, self.to_py(py, x)?)?;
                }
                d.into_any()
            }
            Val::List(l) => {
                if let Some(p) = &self.lists[*l as usize].py {
                    return Ok(p.bind(py).clone());
                }
                let o = PyList::empty(py);
                self.lists[*l as usize].py = Some(o.clone().into_any().unbind());
                let vs = self.lists[*l as usize].v.clone();
                for x in vs.iter() {
                    o.append(self.to_py(py, x)?)?;
                }
                o.into_any()
            }
        })
    }
    pub fn flush(&mut self, py: Python<'_>) -> PyResult<()> {
        use pyo3::types::{PyDict, PyList};
        let q = std::mem::take(&mut self.queue);
        for (is_list, id) in q {
            if is_list {
                let (p, vs) = {
                    let pl = &self.lists[id as usize];
                    (pl.py.as_ref().unwrap().clone_ref(py), pl.v.clone())
                };
                let l = p.bind(py).cast::<PyList>()?.clone();
                let old = l.len();
                let mut same = 0;
                while same < old && same < vs.len() {
                    let cur = l.get_item(same)?;
                    let eq = match &vs[same] {
                        Val::Node(n) => self.nodes[*n as usize].py.as_ref().map(|p| p.as_ptr() == cur.as_ptr()).unwrap_or(false),
                        Val::List(x) => self.lists[*x as usize].py.as_ref().map(|p| p.as_ptr() == cur.as_ptr()).unwrap_or(false),
                        _ => false,
                    };
                    if !eq {
                        break;
                    }
                    same += 1;
                }
                if same == old && same == vs.len() {
                    continue;
                }
                let tail = pyo3::types::PyList::empty(py);
                for x in &vs[same..] {
                    tail.append(self.to_py(py, x)?)?;
                }
                l.set_slice(same, old, &tail)?;
            } else {
                let (p, items, stable, dirty) = {
                    let nd = &self.nodes[id as usize];
                    (nd.py.as_ref().unwrap().clone_ref(py), nd.items.clone(), nd.stable as usize, nd.dirty.clone())
                };
                let d = p.bind(py).cast::<PyDict>()?.clone();
                let cur: Vec<String> = d.keys().iter().map(|k| k.extract::<String>()).collect::<PyResult<_>>()?;
                for k in cur.iter().skip(stable) {
                    d.del_item(k)?;
                }
                for (k, x) in items.iter().skip(stable) {
                    let kn = name(*k);
                    d.set_item(&*kn, self.to_py(py, x)?)?;
                }
                for k in dirty {
                    if let Some(i) = items.iter().position(|e| e.0 == k) {
                        if i < stable {
                            let kn = name(k);
                            d.set_item(&*kn, self.to_py(py, &items[i].1)?)?;
                        }
                    }
                }
            }
        }
        Ok(())
    }
}

impl Ir {
    fn num(v: &Val) -> Option<f64> {
        match v {
            Val::Bool(b) => Some(*b as i64 as f64),
            Val::Int(i) => Some(*i as f64),
            Val::Float(f) => Some(*f),
            _ => None,
        }
    }
    pub fn eq(&self, a: &Val, b: &Val) -> bool {
        match (a, b) {
            (Val::None, Val::None) => true,
            (Val::Str(x), Val::Str(y)) => x == y,
            (Val::Int(x), Val::Int(y)) => x == y,
            (Val::Tuple(x), Val::Tuple(y)) => x.len() == y.len() && x.iter().zip(y.iter()).all(|(p, q)| self.eq(p, q)),
            (Val::List(x), Val::List(y)) => {
                x == y || {
                    let (p, q) = (&self.lists[*x as usize].v, &self.lists[*y as usize].v);
                    p.len() == q.len() && p.iter().zip(q.iter()).all(|(p, q)| self.eq(p, q))
                }
            }
            (Val::Node(x), Val::Node(y)) => {
                x == y || {
                    let (p, q) = (&self.nodes[*x as usize].items, &self.nodes[*y as usize].items);
                    p.len() == q.len() && p.iter().all(|(k, v)| self.get(*y, *k).map(|w| self.eq(v, w)).unwrap_or(false))
                }
            }
            _ => match (Ir::num(a), Ir::num(b)) {
                (Some(x), Some(y)) => {
                    x == y
                }
                _ => false,
            },
        }
    }
}

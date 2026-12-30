// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use std::cell::RefCell;
use std::rc::Rc;

pub type Dict = Rc<RefCell<Vec<(&'static str, V)>>>;
pub type List = Rc<RefCell<Vec<V>>>;

#[derive(Clone)]
pub enum V {
    None,
    Bool(bool),
    Int(i64),
    Float(f64),
    Str(Rc<str>),
    List(List),
    Dict(Dict),
    Tuple(Rc<Vec<V>>),
    Py(Rc<pyo3::Py<pyo3::PyAny>>),
}
pub fn s(x: &str) -> V {
    V::Str(Rc::from(x))
}
pub fn ostr(x: Option<&str>) -> V {
    match x {
        Some(t) => s(t),
        None => V::None,
    }
}
pub fn dict(items: Vec<(&'static str, V)>) -> V {
    V::Dict(Rc::new(RefCell::new(items)))
}
pub fn list(items: Vec<V>) -> V {
    V::List(Rc::new(RefCell::new(items)))
}
pub fn tuple(items: Vec<V>) -> V {
    V::Tuple(Rc::new(items))
}
impl V {
    #[inline]
    pub fn get(&self, k: &str) -> Option<V> {
        if let V::Dict(d) = self {
            for (kk, v) in d.borrow().iter() {
                if *kk == k {
                    return Some(v.clone());
                }
            }
        }
        None
    }
    #[inline]
    pub fn has(&self, k: &str) -> bool {
        matches!(self, V::Dict(d) if d.borrow().iter().any(|(key, _)| *key == k))
    }
    pub fn set(&self, k: &'static str, v: V) {
        if let V::Dict(d) = self {
            let mut m = d.borrow_mut();
            for e in m.iter_mut() {
                if e.0 == k {
                    e.1 = v;
                    return;
                }
            }
            m.push((k, v));
        } else {
            panic!("set on non-dict");
        }
    }
    pub fn setdefault(&self, k: &'static str, v: V) {
        if !self.has(k) {
            self.set(k, v);
        }
    }
    pub fn pop(&self, k: &str) {
        if let V::Dict(d) = self {
            d.borrow_mut().retain(|e| e.0 != k);
        }
    }
    pub fn with(&self, ups: Vec<(&'static str, V)>) -> V {
        let n = match self {
            V::Dict(d) => dict(d.borrow().clone()),
            _ => panic!("with on non-dict"),
        };
        for (k, v) in ups {
            n.set(k, v);
        }
        n
    }
    pub fn copy(&self) -> V {
        self.with(vec![])
    }
    #[inline]
    pub fn str_of(&self, k: &str) -> Option<Rc<str>> {
        let V::Dict(d) = self else { return None };
        for (key, val) in d.borrow().iter() {
            if *key == k {
                return if let V::Str(text) = val { Some(text.clone()) } else { None };
            }
        }
        None
    }
    #[inline]
    pub fn text(&self, k: &str) -> Rc<str> {
        self.str_of(k).unwrap_or_else(|| Rc::from(""))
    }
    #[inline]
    pub fn is_none(&self) -> bool {
        matches!(self, V::None)
    }
    #[inline]
    pub fn truthy(&self) -> bool {
        match self {
            V::None => false,
            V::Bool(b) => *b,
            V::Int(i) => *i != 0,
            V::Float(f) => *f != 0.0,
            V::Str(x) => !x.is_empty(),
            V::List(l) => !l.borrow().is_empty(),
            V::Dict(d) => !d.borrow().is_empty(),
            V::Tuple(t) => !t.is_empty(),
            V::Py(o) => pyo3::Python::attach(|py| pyo3::types::PyAnyMethods::is_truthy(o.bind(py)).unwrap_or(true)),
        }
    }
    pub fn push(&self, v: V) {
        if let V::List(l) = self {
            l.borrow_mut().push(v);
        } else {
            panic!("push on non-list");
        }
    }
    pub fn items(&self) -> Vec<V> {
        if let V::List(l) = self {
            l.borrow().clone()
        } else {
            panic!("items on non-list")
        }
    }
    #[inline]
    pub fn len(&self) -> usize {
        if let V::List(l) = self {
            l.borrow().len()
        } else {
            0
        }
    }
    #[inline]
    pub fn int(&self) -> i64 {
        if let V::Int(i) = self {
            *i
        } else {
            panic!("not int")
        }
    }
    pub fn ptr_eq(&self, o: &V) -> bool {
        match (self, o) {
            (V::Dict(a), V::Dict(b)) => Rc::ptr_eq(a, b),
            (V::List(a), V::List(b)) => Rc::ptr_eq(a, b),
            _ => false,
        }
    }
}

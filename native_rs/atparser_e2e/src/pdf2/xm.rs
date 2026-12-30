// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-FileCopyrightText: Copyright (c) 2004-2016 Yusuke Shinyama
// SPDX-FileCopyrightText: Copyright (c) 2015 Jeremy Singer-Vine
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0 AND MIT
// Contains parts derived from pdfplumber (MIT, (c) Jeremy Singer-Vine) and pdfminer.six (MIT, (c) Yusuke Shinyama). See THIRD_PARTY_NOTICES.
use super::h::*;
use std::rc::Rc;

#[derive(Clone, Copy, Debug)]
pub enum Num {
    I(i64),
    F(f64),
}
impl Num {
    pub fn f(&self) -> f64 {
        match self {
            Num::I(i) => *i as f64,
            Num::F(f) => *f,
        }
    }
    pub fn v(&self) -> V {
        match self {
            Num::I(i) => V::Int(*i),
            Num::F(f) => V::Float(*f),
        }
    }
}
pub fn median_num(xs: &[Num], default: Num) -> Num {
    if xs.is_empty() {
        return default;
    }
    let mut v = xs.to_vec();
    v.sort_by(|a, b| a.f().partial_cmp(&b.f()).unwrap());
    let n = v.len();
    if n % 2 == 1 {
        v[n / 2]
    } else {
        let (a, b) = (v[n / 2 - 1], v[n / 2]);
        match (a, b) {
            (Num::I(x), Num::I(y)) => Num::F((x + y) as f64 / 2.0),
            _ => Num::F((a.f() + b.f()) / 2.0),
        }
    }
}
#[derive(Clone, Debug)]
pub enum Col {
    None,
    N(f64),
    Seq(Vec<f64>),
    Bad,
}
#[derive(Clone)]
pub struct Ch {
    pub x0: f64,
    pub x1: f64,
    pub top: f64,
    pub bottom: f64,
    pub size: f64,
    pub text: Rc<str>,
    pub font: Rc<str>,
    pub upright: bool,
    pub matrix: Option<[f64; 6]>,
    pub render: Option<i64>,
    pub col: Col,
    pub weight: Option<Num>,
}
impl Ch {
    pub fn solid(&self) -> bool {
        !self.text.chars().all(crate::util::is_space)
    }
    pub fn weight_or(&self, d: i64) -> Num {
        self.weight.unwrap_or(Num::I(d))
    }
    pub fn bbox(&self) -> Bb {
        [self.x0, self.top, self.x1, self.bottom]
    }
}
#[derive(Default)]
pub struct Ctx {
    pub chars: Vec<Ch>,
    pub flagsx: std::collections::HashMap<String, bool>,
}
impl Ctx {
    pub fn push(&mut self, c: Ch) -> usize {
        self.chars.push(c);
        self.chars.len() - 1
    }
    pub fn c(&self, i: usize) -> &Ch {
        &self.chars[i]
    }
    pub fn hcx(&self, k: &str) -> bool {
        *self.flagsx.get(k).unwrap_or_else(|| panic!("hcx {}", k))
    }
}
pub fn seg_chars(s: &V) -> Vec<usize> {
    match s.get("_chars") {
        Some(l) if l.truthy() => l.seq().iter().map(|x| match x { V::Int(i) => *i as usize, _ => panic!() }).collect(),
        _ => vec![],
    }
}
pub fn idx_list(v: &[usize]) -> V {
    lst(v.iter().map(|&i| V::Int(i as i64)).collect())
}

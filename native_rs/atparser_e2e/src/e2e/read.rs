// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use crate::tir::hc::Hc;
use crate::tir::ir::{Ir, LId, Val};
use crate::util::R;
use crate::val::V;
use std::rc::Rc;

#[derive(Clone, Default, Debug)]
pub struct UserCfg {
    pub items: Vec<(String, CfgVal)>,
}
#[derive(Clone, Debug, PartialEq)]
pub enum CfgVal {
    None,
    Bool(bool),
    Int(i64),
    Float(f64),
    Str(String),
}
impl UserCfg {
    pub fn get(&self, k: &str) -> Option<&CfgVal> {
        self.items.iter().find(|e| e.0 == k).map(|e| &e.1)
    }
    pub fn truthy(&self, k: &str) -> bool {
        match self.get(k) {
            None | Some(CfgVal::None) => false,
            Some(CfgVal::Bool(b)) => *b,
            Some(CfgVal::Int(i)) => *i != 0,
            Some(CfgVal::Float(f)) => *f != 0.0,
            Some(CfgVal::Str(s)) => !s.is_empty(),
        }
    }
}
#[derive(Clone, Debug)]
pub enum MetaVal {
    None,
    Bool(bool),
    Int(i64),
    Float(f64),
    Str(String),
}

pub struct ReadCtx<'a> {
    pub path: &'a str,
    pub fmt: &'a str,
    pub bytes: Option<Rc<Vec<u8>>>,
    pub cfg_user: &'a UserCfg,
    pub hc: &'a mut Hc,
    pub want_blocks: bool,
    pub prev_fmt: Option<String>,
}
pub struct Passthrough {
    pub md: String,
    pub page_md: String,
    pub json: V,
    pub info: V,
    pub route: String,
}
pub struct ReadOut {
    pub ir: Ir,
    pub blocks: LId,
    pub fmt: Option<String>,
    pub meta: Vec<(String, Val)>,
    pub n_pages: Option<i64>,
    pub page_wh: Option<(f64, f64)>,
    pub comments: Vec<Val>,
    pub warnings: Vec<String>,
    pub notes: Option<Val>,
    pub toc: Option<Val>,
    pub cfg: Vec<(String, Val)>,
    pub md_override: Option<String>,
    pub passthrough: Option<Passthrough>,
    pub zip_events: usize,
    pub chrome: Vec<(String, String)>,
    pub md_only: bool,
    pub no_retry_alt: bool,
    /// the reader raised superscript runs itself: they are not footnote marks to resolve
    pub keep_sup: bool,
}
impl ReadOut {
    pub fn new(ir: Ir, blocks: LId) -> ReadOut {
        ReadOut { ir, blocks, fmt: None, meta: vec![], n_pages: None, page_wh: None, comments: vec![], warnings: vec![], notes: None, toc: None, cfg: vec![], md_override: None, passthrough: None, zip_events: 0, chrome: vec![], md_only: false, no_retry_alt: false, keep_sup: false }
    }
}
pub type Reader = fn(&mut ReadCtx) -> R<ReadOut>;

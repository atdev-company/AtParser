// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use crate::headtree::{Cfg, Ctx};
use crate::tir::hc::Hc;
use crate::util::{Bail, R};
use crate::val::V;
use std::cell::RefCell;
use std::rc::Rc;
pub fn stage1(c: &mut Ctx, blocks: V, cfg: &Cfg, _hc: &Rc<RefCell<Hc>>) -> R<V> {
    super::odt::odt_stage1(c, blocks, cfg)
}
pub fn stage3(c: &mut Ctx, blocks: V, cfg: &Cfg, _hc: &Rc<RefCell<Hc>>, _slides: bool) -> R<V> {
    let env = std::panic::catch_unwind(super::odt::OdtEnv::from_env).map_err(|_| Bail("odtprec env".into()))?;
    super::odt::odt_stage3(c, blocks, cfg, &env)
}

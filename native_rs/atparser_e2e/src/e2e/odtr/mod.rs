// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
pub mod fxml;
pub mod outline;
pub mod rd;
pub mod styles;

use crate::bail;
use crate::e2e::read::*;
use crate::util::R;
use crate::zipr::Zip;
use std::rc::Rc;

pub fn read(ctx: &mut ReadCtx) -> R<ReadOut> {
    if let Some(z) = super::detect::cached_zip(ctx.path) {
        return rd::read_z(ctx.hc, &z);
    }
    let data = match ctx.bytes.clone() {
        Some(b) => b,
        None => match std::fs::read(ctx.path) {
            Ok(d) => Rc::new(d),
            Err(_) => bail!("odt: io"),
        },
    };
    let z = Zip::open(data)?;
    rd::read_z(ctx.hc, &z)
}

// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use crate::tir::rx::Rx;
pub const PATS: &[(&str, u32)] = &[
    (r"^\s*\(?([a-z])[.)]+[\s ]+\S", 0),
    (r"(and|or|and/or)[.;]?", 2),
    (r"[:,]\s*$", 0),
    (r"\s*\(?\d+[.)]\s", 0),
    (r"\s*\(?\d+[.)]", 0),
];
pub const ALPHA: Rx = Rx(PATS, 0);
pub const AND_OR: Rx = Rx(PATS, 1);
pub const LEADIN1: Rx = Rx(PATS, 2);
pub const LEADIN2: Rx = Rx(PATS, 3);
pub const LEADIN3: Rx = Rx(PATS, 4);

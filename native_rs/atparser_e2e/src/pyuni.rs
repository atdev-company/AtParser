// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-FileCopyrightText: Copyright (c) 1991-present Unicode, Inc.
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0 AND Unicode-3.0
// Tables derived from the Unicode Character Database (Unicode License v3, (c) Unicode, Inc.), as exposed by CPython. See THIRD_PARTY_NOTICES.
use std::borrow::Borrow;

pub fn isdigit<C: Borrow<char>>(c: C) -> bool {
    let c = *c.borrow();
    c.is_ascii_digit() || crate::unitab::is_digit_char(c)
}
pub fn re_digit<C: Borrow<char>>(c: C) -> bool {
    let c = *c.borrow();
    c.is_ascii_digit() || crate::unitab::is_nd(c)
}
pub fn isalpha<C: Borrow<char>>(c: C) -> bool {
    crate::xtab::isalpha(*c.borrow())
}
pub fn isalnum<C: Borrow<char>>(c: C) -> bool {
    crate::unitab2::isalnum(*c.borrow())
}
pub fn islower<C: Borrow<char>>(c: C) -> bool {
    crate::e2e::mail::pystr::islower(*c.borrow())
}
pub fn isupper<C: Borrow<char>>(c: C) -> bool {
    crate::e2e::mail::pystr::isupper(*c.borrow())
}
pub fn istitle<C: Borrow<char>>(c: C) -> bool {
    matches!(*c.borrow(), '\u{1c5}' | '\u{1c8}' | '\u{1cb}' | '\u{1f2}' | '\u{1f88}'..='\u{1f8f}' | '\u{1f98}'..='\u{1f9f}' | '\u{1fa8}'..='\u{1faf}' | '\u{1fbc}' | '\u{1fcc}' | '\u{1ffc}')
}

// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
pub static CV: &[(u32, &str, u32)] = &[
    (11, "\\W+", 0),
    (12, "\\s+", 0),
    (13, "[^\\W\\d_]", 0),
    (14, "^\\s*(?:\\(?\\d+[.)\\-]|\\(?[A-Za-z][.)]\\s|\\(?[ivxIVX]{1,4}[.)]\\s|(?:section|part|chapter|appendix|\u{c81c})\\s*\\d)", 2),
    (15, "[:\\uff1a?\\uff1f\\u2026]\\s*$", 0),
    (16, "^\\s*[\\[(\\uff08\\u3010<]", 0),
    (17, "^\\s*\\(?([a-z])[.)]+[\\s\\u00a0]+\\S", 0),
    (18, "(and|or|and/or)[.;]?", 2),
    (19, "[:,]\\s*$", 0),
    (20, "\\s*\\(?\\d+[.)]\\s", 0),
    (21, "\\s*\\(?\\d+[.)]", 0),
];
pub static STX: &[(u32, &str, u32)] = &[
    (28, "^\\s*(\\*{1,3}|\u{203b}|\u{c8fc}\\s*\\d*\\))\\s*\\S", 0),
    (115, "^[^\\W\\d_]{1,4}(?:\\s[^\\W\\d_]{1,4})?\\s*[:\u{ff1a}]\\s*\\S", 0),
];

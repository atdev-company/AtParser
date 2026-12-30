// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use crate::{pyuni, unitab, unitab2, xtab};

const PY: &str = r#"
import re, sys, unicodedata
assert unicodedata.unidata_version == '15.0.0', unicodedata.unidata_version
na = lambda f: (lambda c: not c.isascii() and f(c))
P = {
 'isdigit': str.isdigit, 'isdecimal': str.isdecimal, 'isalpha': str.isalpha, 'isalnum': str.isalnum, 'islower': str.islower, 'isupper': str.isupper,
 'isspace': str.isspace, 'lt': lambda c: unicodedata.category(c) == 'Lt', 'w': lambda c: re.match(r'\w', c) is not None, 'd': lambda c: re.match(r'\d', c) is not None,
 'na_digit': na(str.isdigit), 'na_d': na(lambda c: re.match(r'\d', c) is not None),
}
cs = [chr(i) for i in range(0x110000) if not 0xd800 <= i < 0xe000]
for k, f in P.items():
    print(k, ','.join(str(ord(c)) for c in cs if f(c)))
"#;

#[test]
fn pyuni_helpers_match_python() {
    let py = std::env::var("PYTHON").unwrap_or_else(|_| "python3".into());
    let out = std::process::Command::new(py).args(["-I", "-c", PY]).output().expect("python");
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    let text = String::from_utf8(out.stdout).unwrap();
    let want: std::collections::HashMap<&str, std::collections::HashSet<u32>> = text
        .lines()
        .map(|l| {
            let (k, v) = l.split_once(' ').unwrap();
            (k, v.split(',').map(|x| x.parse().unwrap()).collect())
        })
        .collect();
    type F = fn(char) -> bool;
    let got: &[(&str, &str, F)] = &[
        ("pyuni::isdigit", "isdigit", |c| pyuni::isdigit(c)),
        ("pyuni::re_digit", "d", |c| pyuni::re_digit(c)),
        ("pyuni::isalpha", "isalpha", |c| pyuni::isalpha(c)),
        ("pyuni::isalnum", "isalnum", |c| pyuni::isalnum(c)),
        ("pyuni::islower", "islower", |c| pyuni::islower(c)),
        ("pyuni::isupper", "isupper", |c| pyuni::isupper(c)),
        ("pyuni::istitle (Lt)", "lt", |c| pyuni::istitle(c)),
        ("unitab::is_nd (non-ASCII only)", "na_d", unitab::is_nd),
        ("unitab::is_digit_char (non-ASCII only)", "na_digit", unitab::is_digit_char),
        ("unitab::nd_value", "na_d", |c| unitab::nd_value(c).is_some()),
        ("unitab2::isalnum", "isalnum", unitab2::isalnum),
        ("unitab2::is_w", "w", unitab2::is_w),
        ("xtab::isalpha", "isalpha", xtab::isalpha),
        ("util::is_space", "isspace", crate::util::is_space),
        ("rxe::is_alnum", "isalnum", crate::rxe::is_alnum),
        ("rxe::is_word", "w", crate::rxe::is_word),
        ("rxe::is_digit_re", "d", crate::rxe::is_digit_re),
        ("infer::is_alpha", "isalpha", crate::infer::is_alpha),
        ("tir::ext_f2b::isalpha", "isalpha", crate::tir::ext_f2b::isalpha),
        ("emit::prx::is_alpha", "isalpha", crate::emit::prx::is_alpha),
        ("mail::pystr::isalpha", "isalpha", crate::e2e::mail::pystr::isalpha),
        ("mail::pystr::isdigit", "isdigit", crate::e2e::mail::pystr::isdigit),
        ("mail::pystr::isalnum", "isalnum", crate::e2e::mail::pystr::isalnum),
        ("pdf2::h::isalpha", "isalpha", crate::pdf2::h::isalpha),
        ("pdf2::h::isalnum", "isalnum", crate::pdf2::h::isalnum),
        ("pdf2::h::isdigit_c", "isdigit", crate::pdf2::h::isdigit_c),
        ("pdf2::h::isdecimal_c", "d", crate::pdf2::h::isdecimal_c),
        ("pdf2::h::isspace", "isspace", crate::pdf2::h::isspace),
        ("pdf2::pyre::is_space", "isspace", crate::pdf2::pyre::is_space),
        ("pdf2::pyre::is_word", "w", crate::pdf2::pyre::is_word),
        ("pdf2::pyre::is_digit", "d", crate::pdf2::pyre::is_digit),
        ("pptx::rx::is_d", "d", crate::pptx::rx::is_d),
    ];
    let mut bad = vec![];
    for (name, key, f) in got {
        let w = &want[key];
        let diff: Vec<String> = (0u32..0x110000).filter_map(char::from_u32).filter(|&c| f(c) != w.contains(&(c as u32))).map(|c| format!("U+{:04X}", c as u32)).collect();
        if !diff.is_empty() {
            bad.push(format!("{}: {} differ, e.g. {:?}", name, diff.len(), &diff[..diff.len().min(8)]));
        }
    }
    assert!(bad.is_empty(), "\n{}", bad.join("\n"));
}

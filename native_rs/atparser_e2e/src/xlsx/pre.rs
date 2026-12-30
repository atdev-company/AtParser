// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use regex::Regex;

pub fn odd(t: &str) -> bool {
    t.chars().any(|c| matches!(c, '\u{130}' | '\u{131}' | '\u{17f}' | '\u{212a}' | '\u{1c}'..='\u{1f}'))
}
pub fn re(p: &str) -> Regex {
    let p = p.replace(r"\s", r"[\t-\r\x1c-\x20\x85\xa0\x{1680}\x{2000}-\x{200a}\x{2028}\x{2029}\x{202f}\x{205f}\x{3000}]").replace(r"\d", r"\p{Nd}");
    Regex::new(&p).expect("prefilter")
}
macro_rules! need {
    ($f:ident, $p:expr) => {
        pub fn $f(t: &str) -> bool {
            static R: std::sync::OnceLock<regex::Regex> = std::sync::OnceLock::new();
            $crate::xlsx::pre::odd(t) || R.get_or_init(|| $crate::xlsx::pre::re(&$p)).is_match(t)
        }
    };
}
pub(crate) use need;

need!(status, r"(?i)©|\(c\)|copyright|all rights reserved|저작권|무단|statistics|draft|provisional|final|revised|confidential|restricted|unofficial|official|not protectively marked|internal use only|for |대외비|잠정|초안|freeze|screen|turned o|click|scroll|drop|hyperlink|filter|blank cell|hidden|end of|(?:cells?|at|in|from|to) [a-z]{1,2}\d|accessibility");
need!(verb, r"(?i)(?:can|should|must|may|will|shall|have|has|is|are|was|were) ");
need!(url, r"\.|://");

pub fn url_hit(t: &str) -> bool {
    url(t) && super::join::url_rx().is_search(t)
}
pub fn verb_hit(t: &str) -> bool {
    verb(t) && super::join::verb_rx().is_search(t)
}
pub fn status_hit(t: &str) -> bool {
    status(t) && super::join::status_rx().is_search(t)
}
pub fn unitword(t: &str) -> bool {
    if odd(t) || t.ends_with('\n') {
        return super::join::unitword_rx().is_match(t);
    }
    static R: std::sync::OnceLock<Regex> = std::sync::OnceLock::new();
    R.get_or_init(|| re(&format!("(?i)\\A(?:{})", super::join::unitword_rx().pattern().trim_start_matches('^')))).is_match(t)
}

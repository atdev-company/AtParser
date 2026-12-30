// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use crate::pdf2::pyre;
use crate::util::{lstrip, strip};

const GM_LAB: &str = r"^(?:\(?\s*(?:수\s*신\s*자?|참\s*조|경\s*유|제\s*목)\s*\)?\s*)+$";
const GM_SIG: &str = r"^[가-힣()·\s]{3,30}(?:장|대표|대표이사)$";
const GM_END: &str = r"(?:끝\.?$|\d{4}\s*[.년]\s*\d{1,2}\s*[.월]\s*\d{1,2}\s*[.일]?\s*$)";
const GM_H: &str = r"^(#{1,6})\s+(.*\S)\s*$";

fn txt(line: &str) -> String {
    pyre::sub(r"^#{1,6}\s+", "", strip(line))
}
fn ws1(s: &str) -> String {
    pyre::sub(r"\s+", " ", s)
}

pub fn gongmun(md: &str) -> String {
    if md.is_empty() {
        return String::new();
    }
    let mut lines: Vec<String> = md.split('\n').map(|s| s.to_string()).collect();
    let para: Vec<usize> = lines.iter().enumerate().filter(|(_, ln)| !strip(ln).is_empty() && !lstrip(ln).starts_with(['<', '|'])).map(|(i, _)| i).collect();
    let first: Vec<usize> = para.iter().copied().take(16).collect();
    let has_sin = first.iter().take(10).any(|&i| pyre::is_match(r"^수\s*신", &txt(&lines[i])));
    if !has_sin {
        for (k, &i) in para.iter().enumerate() {
            if k > 1 {
                if let Some(m) = pyre::m_groups(GM_H, &lines[i]) {
                    let g2 = m[2].clone().unwrap_or_default();
                    if pyre::is_match(GM_SIG, &ws1(&g2)) && pyre::is_search(GM_END, &txt(&lines[para[k - 1]])) && pyre::is_match(r"^위와\s*같이", &txt(&lines[para[k - 2]])) {
                        lines[i] = g2;
                    }
                }
            }
        }
        return lines.join("\n");
    }
    let mut subj: Option<usize> = None;
    for &i in &first {
        if let Some(m) = pyre::m_groups(GM_H, &lines[i]) {
            let t = ws1(&m[2].clone().unwrap_or_default());
            if pyre::is_match(r"^제\s*목\b", &t) || (!pyre::is_match(GM_LAB, &t) && t.replace(' ', "").chars().count() >= 20) {
                subj = Some(i);
                break;
            }
        }
    }
    let subj = subj.unwrap_or(0);
    for (k, &i) in para.iter().enumerate() {
        let Some(m) = pyre::m_groups(GM_H, &lines[i]) else { continue };
        let g2 = m[2].clone().unwrap_or_default();
        let t = ws1(&g2);
        let n = t.replace(' ', "").chars().count();
        if (k < 16 && pyre::is_match(GM_LAB, &t)) || (i < subj && n < 20) {
            lines[i] = g2;
        } else if k > 0 && pyre::is_match(GM_SIG, &t) && pyre::is_search(GM_END, &txt(&lines[para[k - 1]])) {
            lines[i] = g2;
        }
    }
    lines.join("\n")
}

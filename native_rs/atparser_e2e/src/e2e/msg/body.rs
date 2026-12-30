// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use super::pats_gen::*;
use super::rxl;
use crate::tir::ir::{vstr, Ir, NId, Val};
use crate::tir::sym::*;
use crate::util::{is_space, lstrip, rstrip, strip, R};

fn isupper_first(s: &str) -> bool {
    match strip(s).chars().next() {
        Some(c) => {
            if c.is_ascii() {
                c.is_ascii_uppercase()
            } else {
                crate::pyuni::isupper(c) && !crate::e2e::mail::common::newer_case(c)
            }
        }
        None => false,
    }
}

fn codeish_count(x: &str) -> usize {
    let c: Vec<char> = x.chars().collect();
    let (mut i, mut n) = (0, 0);
    while i < c.len() {
        let ch = c[i];
        if "{}();=<>[]".contains(ch) {
            n += 1;
            i += 1;
        } else if (ch == '-' && c.get(i + 1) == Some(&'>')) || (ch == ':' && c.get(i + 1) == Some(&':')) || (ch == '/' && c.get(i + 1) == Some(&'/')) {
            n += 1;
            i += 2;
        } else {
            i += 1;
        }
    }
    n
}

fn code_run(lines: &[String], is_item: &[bool]) -> bool {
    let items: Vec<&str> = lines.iter().zip(is_item).filter(|(_, it)| **it).map(|(x, _)| strip(x)).collect();
    if lines.iter().any(|x| x.starts_with("@@") || x.starts_with("diff --git")) {
        return true;
    }
    let mut plus = false;
    let mut minus = false;
    for x in &items {
        match x.chars().next() {
            Some('+') => plus = true,
            Some('-') => minus = true,
            _ => {}
        }
    }
    if plus && minus {
        return true;
    }
    items.len() >= 2 && items.iter().filter(|x| codeish_count(x) >= 2).count() * 2 >= items.len()
}

fn letters_ok(lines: &[String], is_item: &[bool]) -> R<(Vec<char>, bool)> {
    let mut ls: Vec<char> = vec![];
    for (x, &it) in lines.iter().zip(is_item) {
        if it {
            let c = rxl::chars(x);
            if let Some(m) = rxl::m(P_L5, &c)? {
                ls.push(c[m[2] as usize]);
            }
        }
    }
    let ok = ls.windows(2).all(|w| (w[1].to_ascii_lowercase() as i64) - (w[0].to_ascii_lowercase() as i64) == 1) && ls.len() >= 2;
    Ok((ls, ok))
}

struct Spec {
    text: String,
    quoted: bool,
    nolist: bool,
    list: Option<(i64, bool, String)>,
}

fn quote_prefix(line: &str) -> (usize, usize) {
    let (mut n, mut end) = (0, 0);
    for (i, c) in line.char_indices() {
        if c == '>' {
            n += 1;
            end = i + 1;
        } else if !is_space(c) {
            break;
        }
    }
    (n, end)
}
fn quote_depth(line: &str) -> usize {
    quote_prefix(line).0
}
fn quote_rest_blank(line: &str) -> bool {
    strip(&line[quote_prefix(line).1..]).is_empty()
}

pub fn text_blocks(ir: &mut Ir, text: &str, para_end: bool) -> R<Vec<Val>> {
    let text = text.replace("\r\n", "\n");
    let tc: Vec<char> = text.chars().collect();
    let mut chunks: Vec<String> = vec![];
    let mut start = 0usize;
    let mut i = 0usize;
    while i < tc.len() {
        if tc[i] == '\n' {
            let mut j = i + 1;
            while j < tc.len() && is_space(tc[j]) {
                j += 1;
            }
            let mut p = None;
            let mut k = j;
            while k > i + 1 {
                k -= 1;
                if tc[k] == '\n' {
                    p = Some(k);
                    break;
                }
            }
            if let Some(p) = p {
                chunks.push(tc[start..i].iter().collect());
                start = p + 1;
                i = p + 1;
                continue;
            }
        }
        i += 1;
    }
    chunks.push(tc[start..].iter().collect());
    let mut runs: Vec<Vec<String>> = vec![];
    for chunk in &chunks {
        let lines: Vec<String> = chunk.split('\n').filter(|x| !strip(x).is_empty()).map(|x| rstrip(x).to_string()).collect();
        let mut cur: Vec<(bool, String)> = vec![];
        for x in lines {
            let q = lstrip(&x).starts_with('>');
            if q && para_end && quote_rest_blank(&x) {
                if !cur.is_empty() {
                    runs.push(cur.drain(..).map(|e| e.1).collect());
                }
                continue;
            }
            if let Some(l) = cur.last() {
                if l.0 != q || (q && para_end && quote_depth(&l.1) != quote_depth(&x)) {
                    runs.push(cur.drain(..).map(|e| e.1).collect());
                }
            }
            cur.push((q, x));
        }
        if !cur.is_empty() {
            runs.push(cur.into_iter().map(|e| e.1).collect());
        }
    }
    let mut lets: Vec<Option<(char, char)>> = vec![];
    for lines in &runs {
        let mut ml: Vec<char> = vec![];
        for x in lines {
            let c = rxl::chars(x);
            if let Some(m) = rxl::m(P_LET11, &c)? {
                ml.push(c[m[2] as usize].to_ascii_lowercase());
            }
        }
        lets.push(if ml.is_empty() { None } else { Some((ml[0], *ml.last().unwrap())) });
    }
    let mut specs: Vec<Spec> = vec![];
    for ri in 0..runs.len() {
        let mut lines: Vec<String> = runs[ri].clone();
        if lines.is_empty() {
            continue;
        }
        let quoted = lines.iter().all(|x| lstrip(x).starts_with('>'));
        if quoted {
            let mut nl = vec![];
            for x in &lines {
                let c = rxl::chars(x);
                let s: String = match rxl::m(P_QUOTE, &c)? {
                    Some(m) => c[m[1] as usize..].iter().collect(),
                    None => x.clone(),
                };
                nl.push(rstrip(&s).to_string());
            }
            lines = nl.into_iter().filter(|x| !strip(x).is_empty()).collect();
            if lines.is_empty() {
                continue;
            }
        }
        let mut is_item: Vec<bool> = Vec::with_capacity(lines.len());
        for x in &lines {
            let c = rxl::chars(x);
            let it = rxl::m(P_ITEM, &c)?.is_some() && rxl::m(P_NOT_ITEM, &c)?.is_none();
            is_item.push(it);
        }
        let (lt, mut lok) = letters_ok(&lines, &is_item)?;
        if !lt.is_empty() && !lok && lt.len() == 1 {
            let pv = if ri > 0 { lets[ri - 1] } else { None };
            let nx = if ri + 1 < lets.len() { lets[ri + 1] } else { None };
            let c = lt[0].to_ascii_lowercase() as i64;
            lok = (pv.is_some() && c - (pv.unwrap().1 as i64) == 1) || (nx.is_some() && (nx.unwrap().0 as i64) - c == 1);
        }
        if !lt.is_empty() && !lok {
            let mut ni = vec![];
            for (x, &it) in lines.iter().zip(&is_item) {
                let c = rxl::chars(x);
                ni.push(it && rxl::m(P_L13, &c)?.is_none());
            }
            is_item = ni;
        }
        let nitem = is_item.iter().filter(|b| **b).count();
        if nitem > 0 && code_run(&lines, &is_item) {
            is_item = vec![false; lines.len()];
        }
        let nitem = is_item.iter().filter(|b| **b).count();
        if nitem >= 1 && (nitem >= 2 || lines.len() == 1 || is_item[0]) {
            let mut para: Vec<String> = vec![];
            let mut items: Vec<(Option<usize>, String)> = vec![];
            for (x, &it) in lines.iter().zip(&is_item) {
                let lead = x.chars().count() - lstrip(x).chars().count();
                if it {
                    items.push((Some(lead), strip(x).to_string()));
                } else if let Some(last) = items.last() {
                    let cont = match last.0 {
                        Some(ll) => {
                            let c = rxl::chars(x);
                            rxl::m(P_NOT_ITEM, &c)?.is_none() && {
                                let lc = rxl::chars(&last.1);
                                lead > ll || rxl::search(P_ENDP, &lc)?.is_none() || !isupper_first(x)
                            }
                        }
                        None => false,
                    };
                    if cont {
                        let l = items.last_mut().unwrap();
                        l.1.push(' ');
                        l.1.push_str(strip(x));
                    } else {
                        items.push((None, strip(x).to_string()));
                    }
                } else {
                    para.push(strip(x).to_string());
                }
            }
            if !para.is_empty() {
                specs.push(Spec { text: para.join("\n"), quoted, nolist: true, list: None });
            }
            let mut stack: Vec<usize> = vec![];
            for (lead, t) in items {
                let mut sp = Spec { text: t.clone(), quoted, nolist: false, list: None };
                match lead {
                    None => sp.nolist = true,
                    Some(lead) => {
                        while stack.last().map_or(false, |&s| s > lead) {
                            stack.pop();
                        }
                        if stack.last().map_or(true, |&s| s < lead) {
                            stack.push(lead);
                        }
                        let c = rxl::chars(&t);
                        let mo = rxl::m(P_ITEM, &c)?;
                        let g2 = mo.as_ref().and_then(|m| rxl::grp(&c, m, 2));
                        match g2 {
                            Some(mk) if !mk.is_empty() => {
                                sp.list = Some((stack.len() as i64 - 1, true, mk));
                            }
                            _ => {
                                sp.text = match &mo {
                                    Some(m) => strip(&c[m[3] as usize..].iter().collect::<String>()).to_string(),
                                    None => t.clone(),
                                };
                                sp.list = Some((stack.len() as i64 - 1, false, "\u{2022}".to_string()));
                            }
                        }
                    }
                }
                specs.push(sp);
            }
            continue;
        }
        let t = if quoted {
            lines.iter().map(|x| strip(strip(x).trim_start_matches('>')).to_string()).collect::<Vec<_>>().join(" ")
        } else {
            lines.iter().map(|x| strip(x).to_string()).collect::<Vec<_>>().join("\n")
        };
        specs.push(Spec { text: t, quoted, nolist: true, list: None });
    }
    let qs = sym("quoted");
    let mut out = Vec::with_capacity(specs.len());
    for sp in specs {
        let style = ir.new_node(vec![]);
        let mut items = vec![(T, vstr("p")), (TEXT, vstr(&sp.text)), (ROLE, vstr("paragraph")), (STYLE, Val::Node(style)), (qs, if sp.quoted { Val::Bool(true) } else { Val::None })];
        if sp.nolist {
            items.push((MAIL_NOLIST, Val::Bool(true)));
        }
        if let Some((lv, ord, mk)) = sp.list {
            let l = if ord {
                ir.new_node(vec![(LEVEL, Val::Int(lv)), (ORDERED, Val::Bool(true)), (MARKER, vstr(&mk)), (EXPLICIT, Val::Bool(true))])
            } else {
                ir.new_node(vec![(LEVEL, Val::Int(lv)), (ORDERED, Val::Bool(false)), (MARKER, vstr(&mk)), (EXPLICIT, Val::Bool(true))])
            };
            items.push((LIST, Val::Node(l)));
        }
        out.push(Val::Node(ir.new_node(items)));
    }
    Ok(out)
}

pub fn html_post(ir: &mut Ir, blocks: Vec<NId>) -> R<Vec<Val>> {
    let mut out: Vec<NId> = Vec::with_capacity(blocks.len());
    for b in blocks {
        if let Some(Val::Str(r)) = ir.get(b, ROLE) {
            if &**r == "header" || &**r == "footer" {
                continue;
            }
        }
        out.push(b);
    }
    let mut out2: Vec<NId> = Vec::with_capacity(out.len());
    for b in out {
        let is_fig = matches!(ir.get(b, T), Some(Val::Str(t)) if &**t == "figure");
        if is_fig {
            let alt_empty = match ir.get(b, ALT) {
                None | Some(Val::None) => true,
                Some(Val::Str(s)) => strip(s).is_empty(),
                _ => return Err(crate::util::Bail("alt type".into())),
            };
            if alt_empty {
                let src = match ir.get(b, SRC) {
                    None | Some(Val::None) => String::new(),
                    Some(Val::Str(s)) => s.to_string(),
                    _ => return Err(crate::util::Bail("src type".into())),
                };
                let c = rxl::chars(&src);
                if rxl::m(P_HTTP, &c)?.is_some() {
                    continue;
                }
            }
        }
        out2.push(b);
    }
    for &b in &out2 {
        let is_p = matches!(ir.get(b, T), Some(Val::Str(t)) if &**t == "p");
        if !is_p {
            continue;
        }
        let ls = match ir.get(b, LIST) {
            Some(Val::Node(n)) if ir.truthy(&Val::Node(*n)) => Some(*n),
            Some(Val::None) | None => None,
            Some(v) => {
                if ir.truthy(v) {
                    return Err(crate::util::Bail("list type".into()));
                }
                None
            }
        };
        if let Some(ls) = ls {
            let tx: String = match ir.get(b, TEXT) {
                Some(Val::Str(s)) => s.to_string(),
                None | Some(Val::None) => String::new(),
                _ => return Err(crate::util::Bail("text type".into())),
            };
            let ordered = ir.gtruthy(ls, ORDERED);
            let c = rxl::chars(&tx);
            let mut tx2: String = tx.clone();
            if ordered {
                if let Some(m) = rxl::m(P_DUP_ORD, &c)? {
                    let g1: String = c[m[2] as usize..m[3] as usize].iter().collect();
                    tx2 = g1 + &c[m[1] as usize..].iter().collect::<String>();
                }
            } else if let Some(m) = rxl::m(P_BULLET, &c)? {
                tx2 = c[m[1] as usize..].iter().collect();
            }
            if ordered {
                let c2 = rxl::chars(&tx2);
                if let Some(m) = rxl::m(P_DUP_LET, &c2)? {
                    let g1: String = c2[m[2] as usize..m[3] as usize].iter().collect();
                    tx2 = g1 + &c2[m[1] as usize..].iter().collect::<String>();
                }
            }
            if tx2 != tx {
                ir.set(b, TEXT, vstr(&tx2));
            }
        } else if !ir.gtruthy(b, LIST) {
            let tx: String = match ir.get(b, TEXT) {
                Some(Val::Str(s)) => s.to_string(),
                None | Some(Val::None) => String::new(),
                _ => return Err(crate::util::Bail("text type".into())),
            };
            let c = rxl::chars(&tx);
            if rxl::m(P_NOT_ITEM, &c)?.is_some() {
                ir.set(b, MAIL_NOLIST, Val::Bool(true));
            }
        }
    }
    Ok(out2.into_iter().map(Val::Node).collect())
}

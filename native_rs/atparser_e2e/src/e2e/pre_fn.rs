// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use crate::bail;
use crate::tir::api::{numf, Cx};
use crate::tir::fam_tables::body_style;
use crate::tir::ir::*;
use crate::tir::sym::*;
use crate::util::{is_space, strip, R};

const SUP_A: char = '\u{fff9}';
const SUP_B: char = '\u{fffb}';
const SUP_S: char = '\u{fffa}';
const USUP: &[char] = &['\u{2070}', '\u{b9}', '\u{b2}', '\u{b3}', '\u{2074}', '\u{2075}', '\u{2076}', '\u{2077}', '\u{2078}', '\u{2079}'];

fn is_usup(c: char) -> bool {
    USUP.contains(&c)
}
fn usup_digit(c: char) -> u32 {
    USUP.iter().position(|x| *x == c).unwrap() as u32
}
fn is_d(c: char) -> bool {
    c.is_ascii_digit() || (!c.is_ascii() && crate::unitab::is_nd(c))
}
fn t_of<'a>(ir: &'a Ir, b: NId) -> R<&'a str> {
    match ir.get(b, T) {
        Some(Val::Str(s)) => Ok(s),
        Some(_) => Ok(""),
        None => bail!("KeyError t"),
    }
}
fn text_of(ir: &Ir, b: NId) -> R<String> {
    match ir.get(b, TEXT) {
        None | Some(Val::None) => Ok(String::new()),
        Some(Val::Str(s)) => Ok(s.to_string()),
        Some(v) if !ir.truthy(v) => Ok(String::new()),
        Some(_) => bail!("text type"),
    }
}
fn role_is_para(ir: &Ir, b: NId) -> bool {
    match ir.get(b, ROLE) {
        None => true,
        Some(Val::Str(s)) => &**s == "paragraph",
        _ => false,
    }
}

fn ref_at(ch: &[char], i: usize) -> R<Option<(usize, String, Option<String>)>> {
    let mut j = i + 1;
    let mut d = String::new();
    while j < ch.len() && is_d(ch[j]) {
        if !ch[j].is_ascii() {
            bail!("unicode digit in footnote ref");
        }
        d.push(ch[j]);
        j += 1;
    }
    if d.is_empty() || d.len() > 3 {
        return Ok(None);
    }
    if j < ch.len() && ch[j] == SUP_B {
        return Ok(Some((j + 1, d, None)));
    }
    if j < ch.len() && ch[j] == SUP_S {
        let mut k = j + 1;
        let mut suf = String::new();
        while k < ch.len() && ch[k] != SUP_B {
            suf.push(ch[k]);
            k += 1;
        }
        if k < ch.len() {
            return Ok(Some((k + 1, d, Some(suf))));
        }
    }
    Ok(None)
}
fn sup_refs(ch: &[char]) -> R<Vec<(usize, usize, String, Option<String>)>> {
    let mut out = vec![];
    let mut i = 0;
    while i < ch.len() {
        if ch[i] == SUP_A {
            if let Some((e, d, s)) = ref_at(ch, i)? {
                out.push((i, e, d, s));
                i = e;
                continue;
            }
        }
        i += 1;
    }
    Ok(out)
}
fn uref(ch: &[char]) -> Vec<(usize, usize)> {
    let mut out = vec![];
    let mut i = 0;
    while i < ch.len() {
        if is_usup(ch[i]) && i > 0 && !(is_space(ch[i - 1]) || is_d(ch[i - 1]) || is_usup(ch[i - 1])) {
            let mut n = 1;
            if i + 1 < ch.len() && is_usup(ch[i + 1]) {
                n = 2;
            }
            let ok = |len: usize| -> bool { i + len >= ch.len() || !(is_usup(ch[i + len]) || is_d(ch[i + len])) };
            if ok(n) {
                out.push((i, i + n));
                i += n;
                continue;
            } else if n == 2 && ok(1) {
                out.push((i, i + 1));
                i += 1;
                continue;
            }
        }
        i += 1;
    }
    out
}
fn unit_sup(ch: &[char], pos: usize, g: &[char]) -> bool {
    pos > 0 && (ch[pos - 1] == 'm' || ch[pos - 1] == 'M') && g.iter().all(|c| *c == '\u{b2}' || *c == '\u{b3}') && !g.is_empty()
}
fn unit_sup_s(ch: &[char], pos: usize, g: &[char]) -> bool {
    if !(pos > 0 && (ch[pos - 1] == 'm' || ch[pos - 1] == 'M')) {
        return false;
    }
    matches!(g, ['\u{b2}'] | ['\u{b3}'] | ['\u{b2}', '\u{b3}'])
}

#[derive(Clone, Debug)]
struct Note {
    kind: char,
    n: i64,
    rest: String,
}
fn note_match(text: &str) -> R<Option<Note>> {
    let ch: Vec<char> = text.chars().collect();
    let mut i = 0;
    while i < ch.len() && is_space(ch[i]) {
        i += 1;
    }
    let rest_ok = |j: usize| -> Option<String> {
        let mut k = j;
        while k < ch.len() && is_space(ch[k]) {
            k += 1;
        }
        if k < ch.len() { Some(ch[k..].iter().collect()) } else { None }
    };
    let rest_ok_strict = |j: usize| -> Option<String> {
        let mut k = j;
        while k < ch.len() && is_space(ch[k]) {
            k += 1;
        }
        if k > j && k < ch.len() { Some(ch[k..].iter().collect()) } else { None }
    };
    if i < ch.len() && !ch[i].is_ascii() && crate::unitab::is_nd(ch[i]) {
        bail!("unicode digit note");
    }
    if i < ch.len() && ch[i] == SUP_A {
        if let Some((e, d, _)) = ref_at(&ch, i)? {
            if let Some(r) = rest_ok(e) {
                return Ok(Some(Note { kind: 's', n: d.parse().unwrap(), rest: r }));
            }
        }
    }
    if i < ch.len() && is_usup(ch[i]) {
        let mut j = i;
        while j < ch.len() && j < i + 3 && is_usup(ch[j]) {
            j += 1;
        }
        let mut l = j - i;
        while l >= 1 {
            if let Some(r) = rest_ok(i + l) {
                let n: i64 = ch[i..i + l].iter().map(|c| usup_digit(*c).to_string()).collect::<String>().parse().unwrap();
                return Ok(Some(Note { kind: 'u', n, rest: r }));
            }
            l -= 1;
        }
    }
    let digits = |start: usize| -> (usize, String) {
        let mut j = start;
        let mut d = String::new();
        while j < ch.len() && ch[j].is_ascii_digit() && d.len() < 3 {
            d.push(ch[j]);
            j += 1;
        }
        (j, d)
    };
    if i < ch.len() && ch[i] == '(' {
        let (j, d) = digits(i + 1);
        if !d.is_empty() && j < ch.len() && ch[j] == ')' {
            if let Some(r) = rest_ok_strict(j + 1) {
                return Ok(Some(Note { kind: 'p', n: d.parse().unwrap(), rest: r }));
            }
        }
    }
    if i < ch.len() && ch[i] == '[' {
        let (j, d) = digits(i + 1);
        if !d.is_empty() && j < ch.len() && ch[j] == ']' {
            if let Some(r) = rest_ok_strict(j + 1) {
                return Ok(Some(Note { kind: 'b', n: d.parse().unwrap(), rest: r }));
            }
        }
    }
    if i < ch.len() && ch[i].is_ascii_digit() {
        let (j, d) = digits(i);
        if j < ch.len() && ch[j] == ')' {
            if let Some(r) = rest_ok(j + 1) {
                return Ok(Some(Note { kind: 'r', n: d.parse().unwrap(), rest: r }));
            }
        }
        if j < ch.len() && is_space(ch[j]) {
            if let Some(r) = rest_ok_strict(j) {
                return Ok(Some(Note { kind: 'd', n: d.parse().unwrap(), rest: r }));
            }
        }
    }
    Ok(None)
}

fn paras_in_order(ir: &Ir, bl: LId, in_tab: bool, out: &mut Vec<(NId, bool)>) -> R<()> {
    for v in ir.list(bl).clone() {
        let b = match v {
            Val::Node(n) => n,
            _ => bail!("block type"),
        };
        match t_of(ir, b)? {
            "p" => out.push((b, in_tab)),
            "box" => {
                if let Some(Val::List(k)) = ir.get(b, KIDS) {
                    paras_in_order(ir, *k, in_tab, out)?;
                } else if ir.has(b, KIDS) {
                    bail!("box kids type");
                }
            }
            "table" => {
                let rows = match ir.get(b, ROWS) {
                    Some(Val::List(l)) => *l,
                    None => continue,
                    _ => bail!("rows type"),
                };
                for rv in ir.list(rows).clone() {
                    let row = match rv {
                        Val::List(l) => l,
                        _ => bail!("row type"),
                    };
                    for cv in ir.list(row).clone() {
                        let c = match cv {
                            Val::Node(n) => n,
                            _ => bail!("cell type"),
                        };
                        match ir.get(c, KIDS) {
                            Some(Val::List(k)) => paras_in_order(ir, *k, true, out)?,
                            None => {}
                            _ => bail!("cell kids type"),
                        }
                    }
                }
            }
            _ => {}
        }
    }
    Ok(())
}

fn lift_table_notes(ir: &mut Ir, bl: LId) -> R<Vec<Val>> {
    let mut out: Vec<Val> = vec![];
    for v in ir.list(bl).clone() {
        out.push(v.clone());
        let b = match v {
            Val::Node(n) => n,
            _ => bail!("block type"),
        };
        let t = t_of(ir, b)?.to_string();
        if t == "box" {
            let k = match ir.get(b, KIDS) {
                Some(Val::List(l)) => *l,
                None => ir.new_list(vec![]),
                _ => bail!("box kids"),
            };
            let nk = lift_table_notes(ir, k)?;
            let nl = ir.new_list(nk);
            ir.set(b, KIDS, Val::List(nl));
            continue;
        }
        if t != "table" {
            continue;
        }
        let rows = match ir.get(b, ROWS) {
            Some(Val::List(l)) => *l,
            None => ir.new_list(vec![]),
            _ => bail!("rows type"),
        };
        if ir.list(rows).len() < 2 {
            continue;
        }
        for rv in ir.list(rows).clone() {
            let row = match rv {
                Val::List(l) => l,
                _ => bail!("row type"),
            };
            for cv in ir.list(row).clone() {
                let c = match cv {
                    Val::Node(n) => n,
                    _ => bail!("cell type"),
                };
                let k = match ir.get(c, KIDS) {
                    Some(Val::List(l)) => *l,
                    None => ir.new_list(vec![]),
                    _ => bail!("cell kids"),
                };
                let nk = lift_table_notes(ir, k)?;
                let nl = ir.new_list(nk);
                ir.set(c, KIDS, Val::List(nl));
            }
        }
        let rowsv = ir.list(rows).clone();
        let last = match rowsv.last() {
            Some(Val::List(l)) => *l,
            _ => bail!("last row"),
        };
        if ir.list(last).len() != 1 {
            continue;
        }
        let c = match &ir.list(last)[0] {
            Val::Node(n) => *n,
            _ => bail!("cell type"),
        };
        let nc: i64 = match ir.get(b, NCOLS) {
            Some(v) if ir.truthy(v) => match v {
                Val::Int(i) => *i,
                _ => bail!("ncols type"),
            },
            _ => {
                let mut m: Option<i64> = None;
                for rv in &rowsv {
                    if let Val::List(row) = rv {
                        for xv in ir.list(*row) {
                            if let Val::Node(x) = xv {
                                let cc = ir.req_int(*x, C)?;
                                let cs = ir.int_or(*x, CS, 1)?;
                                m = Some(m.map_or(cc + cs, |q| q.max(cc + cs)));
                            }
                        }
                    }
                }
                m.unwrap_or(1)
            }
        };
        let lr = ir.int_or(c, R, rowsv.len() as i64 - 1)?;
        let kids = match ir.get(c, KIDS) {
            Some(Val::List(l)) => Some(*l),
            _ => None,
        };
        let cs = ir.int_or(c, CS, 1)?;
        let kids = match kids {
            Some(k) if !ir.list(k).is_empty() => k,
            _ => continue,
        };
        let mut skip = cs < nc;
        if !skip {
            for kv in ir.list(kids) {
                let k = match kv {
                    Val::Node(n) => *n,
                    _ => bail!("kid type"),
                };
                if t_of(ir, k)? != "p" {
                    skip = true;
                    break;
                }
            }
        }
        if !skip {
            'o: for rv in &rowsv[..rowsv.len() - 1] {
                if let Val::List(row) = rv {
                    for xv in ir.list(*row) {
                        if let Val::Node(x) = xv {
                            if ir.int_or(*x, R, 0)? + ir.int_or(*x, RS, 1)? > lr {
                                skip = true;
                                break 'o;
                            }
                        }
                    }
                }
            }
        }
        if skip {
            continue;
        }
        let mut refs: Vec<i64> = vec![];
        for rv in &rowsv[..rowsv.len() - 1] {
            if let Val::List(row) = rv {
                for xv in ir.list(*row).clone() {
                    let x = match xv {
                        Val::Node(n) => n,
                        _ => bail!("cell type"),
                    };
                    if let Some(Val::List(kl)) = ir.get(x, KIDS) {
                        let mut ps = vec![];
                        paras_in_order(ir, *kl, false, &mut ps)?;
                        for (k, _) in ps {
                            let t = text_of(ir, k)?;
                            let ch: Vec<char> = t.chars().collect();
                            for (s, _, d, _) in sup_refs(&ch)? {
                                if s > 0 && !is_space(ch[s - 1]) {
                                    refs.push(d.parse().unwrap());
                                }
                            }
                        }
                    }
                }
            }
        }
        let mut hits = 0;
        for kv in ir.list(kids).clone() {
            let k = match kv {
                Val::Node(n) => n,
                _ => bail!("kid type"),
            };
            let t = text_of(ir, k)?;
            if let Some(nm) = note_match(&t)? {
                if nm.kind != 'u' && refs.contains(&nm.n) {
                    hits += 1;
                }
            }
        }
        if hits == 0 {
            continue;
        }
        let newrows = ir.new_list(rowsv[..rowsv.len() - 1].to_vec());
        ir.set(b, ROWS, Val::List(newrows));
        let page = ir.get(b, PAGE).cloned();
        for kv in ir.list(kids).clone() {
            let k = match kv {
                Val::Node(n) => n,
                _ => bail!("kid type"),
            };
            let nk = ir.dict_copy(k);
            ir.set(nk, sym("_tabnote"), Val::Bool(true));
            if let Some(p) = &page {
                if !matches!(p, Val::None) && !ir.has(nk, PAGE) {
                    ir.set(nk, PAGE, p.clone());
                }
            }
            out.push(Val::Node(nk));
        }
    }
    Ok(out)
}

fn plain_s(s: &str) -> R<String> {
    if !s.contains(SUP_A) {
        return Ok(s.to_string());
    }
    let ch: Vec<char> = s.chars().collect();
    let mut out = String::new();
    let mut i = 0;
    while i < ch.len() {
        if ch[i] == SUP_A {
            if let Some((e, d, suf)) = ref_at(&ch, i)? {
                out.push_str(&d);
                if let Some(x) = suf {
                    out.push_str(&x);
                }
                i = e;
                continue;
            }
        }
        out.push(ch[i]);
        i += 1;
    }
    Ok(out)
}
fn walk_strings(ir: &mut Ir, v: &Val, f: &dyn Fn(&str) -> R<String>, seen: &mut std::collections::HashSet<(bool, u32)>, depth: u32) -> R<Option<Val>> {
    if depth > 300 {
        bail!("deep");
    }
    match v {
        Val::Str(s) => Ok(Some(Val::Str(f(s)?.as_str().into()))),
        Val::Tuple(t) => {
            let mut o = Vec::with_capacity(t.len());
            for x in t.iter() {
                match x {
                    Val::Str(s) => o.push(Val::Str(f(s)?.as_str().into())),
                    Val::Node(_) | Val::List(_) | Val::Tuple(_) => {
                        let r = walk_strings(ir, x, f, seen, depth + 1)?;
                        o.push(r.unwrap_or_else(|| x.clone()));
                    }
                    _ => o.push(x.clone()),
                }
            }
            Ok(Some(Val::Tuple(std::rc::Rc::new(o))))
        }
        Val::List(l) => {
            if !seen.insert((true, *l)) {
                return Ok(None);
            }
            let items = ir.list(*l).clone();
            for (i, x) in items.iter().enumerate() {
                match x {
                    Val::Str(s) => {
                        let n = f(s)?;
                        if n != **s {
                            ir.list_set(*l, i, Val::Str(n.as_str().into()));
                        }
                    }
                    Val::Node(_) | Val::List(_) | Val::Tuple(_) => {
                        if let Some(nv) = walk_strings(ir, x, f, seen, depth + 1)? {
                            if matches!(x, Val::Tuple(_)) {
                                ir.list_set(*l, i, nv);
                            }
                        }
                    }
                    _ => {}
                }
            }
            Ok(None)
        }
        Val::Node(n) => {
            if !seen.insert((false, *n)) {
                return Ok(None);
            }
            let items = ir.nodes[*n as usize].items.clone();
            for (k, x) in items {
                match &x {
                    Val::Str(s) => {
                        let nn = f(s)?;
                        if nn != **s {
                            ir.set(*n, k, Val::Str(nn.as_str().into()));
                        }
                    }
                    Val::Node(_) | Val::List(_) | Val::Tuple(_) => {
                        if let Some(nv) = walk_strings(ir, &x, f, seen, depth + 1)? {
                            if matches!(x, Val::Tuple(_)) {
                                ir.set(*n, k, nv);
                            }
                        }
                    }
                    _ => {}
                }
            }
            Ok(None)
        }
        _ => Ok(None),
    }
}
fn has_char(ir: &Ir, v: &Val, ch: char, depth: u32) -> R<bool> {
    if depth > 300 {
        bail!("deep");
    }
    Ok(match v {
        Val::Str(s) => s.contains(ch),
        Val::Tuple(t) => {
            for x in t.iter() {
                if has_char(ir, x, ch, depth + 1)? {
                    return Ok(true);
                }
            }
            false
        }
        Val::List(l) => {
            for x in ir.list(*l) {
                if has_char(ir, x, ch, depth + 1)? {
                    return Ok(true);
                }
            }
            false
        }
        Val::Node(n) => {
            for (_, x) in &ir.nodes[*n as usize].items {
                if has_char(ir, x, ch, depth + 1)? {
                    return Ok(true);
                }
            }
            false
        }
        _ => false,
    })
}
fn size_of(ir: &Ir, b: NId, dflt: f64) -> R<f64> {
    match ir.get(b, STYLE) {
        Some(Val::Node(s)) if ir.len(*s) > 0 => match ir.get(*s, SIZE) {
            None => Ok(dflt),
            Some(v) => numf(v),
        },
        Some(v) if !ir.truthy(v) => Ok(dflt),
        None | Some(Val::None) => Ok(dflt),
        _ => bail!("style type"),
    }
}

pub fn resolve_pseudofn(cx: &mut Cx, blocks: LId) -> R<()> {
    if cx.hc.on("tabfn")? {
        let nb = lift_table_notes(&mut cx.ir, blocks)?;
        cx.ir.lists[blocks as usize].v = nb;
    }
    let mut seq: Vec<(NId, bool)> = vec![];
    paras_in_order(&cx.ir, blocks, false, &mut seq)?;
    let mut any = false;
    for (b, _) in &seq {
        let t = text_of(&cx.ir, *b)?;
        if t.contains(SUP_A) || t.contains(USUP) {
            any = true;
            break;
        }
    }
    if !any {
        if has_char(&cx.ir, &Val::List(blocks), SUP_A, 0)? {
            let mut seen = Default::default();
            walk_strings(&mut cx.ir, &Val::List(blocks), &|s| plain_s(s), &mut seen, 0)?;
        }
        return Ok(());
    }
    let body_sz = body_style(cx, blocks)?.0;
    let mut events: Vec<(usize, i64, String)> = vec![];
    for (k, (b, _)) in seq.iter().enumerate() {
        let t = text_of(&cx.ir, *b)?;
        let ch: Vec<char> = t.chars().collect();
        for (s, _, d, suf) in sup_refs(&ch)? {
            if s > 0 && !is_space(ch[s - 1]) {
                events.push((k, d.parse().unwrap(), suf.unwrap_or_default()));
            }
        }
        for (s, e) in uref(&ch) {
            if !unit_sup_s(&ch, s, &ch[s..e]) {
                let n: i64 = ch[s..e].iter().map(|c| usup_digit(*c).to_string()).collect::<String>().parse().unwrap();
                events.push((k, n, String::new()));
            }
        }
    }
    let mut refs: Vec<(i64, Vec<(usize, String)>)> = vec![];
    for (k, n, suf) in &events {
        match refs.iter_mut().find(|e| e.0 == *n) {
            Some(e) => e.1.push((*k, suf.clone())),
            None => refs.push((*n, vec![(*k, suf.clone())])),
        }
    }
    let mut cand: Vec<(NId, i64, String, char, bool)> = vec![];
    let mut used_refs: Vec<(usize, i64)> = vec![];
    for (k, (b, in_tab)) in seq.iter().enumerate() {
        if *in_tab || !role_is_para(&cx.ir, *b) || cx.ir.gtruthy(*b, OUTLINE) {
            continue;
        }
        let t = text_of(&cx.ir, *b)?;
        let m = match note_match(&t)? {
            Some(m) => m,
            None => continue,
        };
        let sup = m.kind == 's' || m.kind == 'u';
        let g = m.kind;
        let n = m.n;
        let suf = if g == 'r' { ")" } else { "" };
        let ref_ = refs.iter().find(|e| e.0 == n).and_then(|e| e.1.iter().find(|r| r.0 < k && !used_refs.contains(&(r.0, n)) && (sup || r.1 == suf)).cloned());
        let ref_ = match ref_ {
            Some(r) => r,
            None => continue,
        };
        let sz = size_of(&cx.ir, *b, body_sz)?;
        let rsz = size_of(&cx.ir, seq[ref_.0].0, body_sz)?;
        if !sup && sz > rsz + 0.01 {
            continue;
        }
        let tabnote = cx.ir.gtruthy(*b, sym("_tabnote"));
        let strong = sup || sz < body_sz - 0.25 || sz < rsz - 0.25 || tabnote;
        if tabnote && sz > rsz + 0.01 {
            continue;
        }
        used_refs.push((ref_.0, n));
        cand.push((*b, n, m.rest, if sup { 's' } else { g }, strong));
    }
    let kinds: Vec<char> = cand.iter().filter(|c| c.4).map(|c| c.3).collect();
    let mut notes: Vec<(NId, i64, String)> = vec![];
    for (bid, n, rest, kind, strong) in &cand {
        if *strong || kinds.contains(kind) {
            notes.retain(|e| e.0 != *bid);
            notes.push((*bid, *n, rest.clone()));
        }
    }
    let used: Vec<i64> = notes.iter().map(|e| e.1).collect();
    for (b, _) in &seq {
        if let Some(e) = notes.iter().find(|e| e.0 == *b) {
            cx.ir.set(*b, TEXT, vstr(&format!("[^{}]: {}", e.1, e.2)));
            cx.ir.set(*b, ROLE, vstr("footnote"));
            cx.ir.pop(*b, LIST);
            cx.ir.pop(*b, COLS);
        }
    }
    if !used.is_empty() {
        for (b, _) in &seq {
            if notes.iter().any(|e| e.0 == *b) {
                continue;
            }
            let t = text_of(&cx.ir, *b)?;
            let ch: Vec<char> = t.chars().collect();
            let mut out: Vec<char> = vec![];
            let mut i = 0;
            while i < ch.len() {
                if ch[i] == SUP_A && i > 0 && !is_space(ch[i - 1]) {
                    if let Some((e, d, suf)) = ref_at(&ch, i)? {
                        let n: i64 = d.parse().unwrap();
                        if used.contains(&n) {
                            out.extend(format!("[^{}]", d).chars());
                        } else {
                            out.extend(d.chars());
                            if let Some(s) = suf {
                                out.extend(s.chars());
                            }
                        }
                        i = e;
                        continue;
                    }
                }
                out.push(ch[i]);
                i += 1;
            }
            let ch2 = out;
            let mut out2: Vec<char> = vec![];
            let mut cur = 0usize;
            for (s, e) in uref(&ch2) {
                out2.extend(&ch2[cur..s]);
                let g = &ch2[s..e];
                let n: i64 = g.iter().map(|c| usup_digit(*c).to_string()).collect::<String>().parse().unwrap();
                if used.contains(&n) && !unit_sup_s(&ch2, s, g) {
                    out2.extend(format!("[^{}]", n).chars());
                } else {
                    out2.extend(g);
                }
                cur = e;
            }
            out2.extend(&ch2[cur..]);
            let s: String = out2.into_iter().collect();
            cx.ir.set(*b, TEXT, vstr(&s));
        }
    }
    if has_char(&cx.ir, &Val::List(blocks), SUP_A, 0)? {
        let mut seen = Default::default();
        walk_strings(&mut cx.ir, &Val::List(blocks), &|s| plain_s(s), &mut seen, 0)?;
    }
    Ok(())
}

fn markw_at(ch: &[char], i: usize) -> Option<(usize, String)> {
    if ch.get(i) != Some(&SUP_A) {
        return None;
    }
    let mut j = i + 1;
    let mut m = String::new();
    while j < ch.len() && m.chars().count() < 3 && matches!(ch[j], '*' | '†' | '‡' | '§') {
        m.push(ch[j]);
        j += 1;
    }
    if !m.is_empty() && ch.get(j) == Some(&SUP_B) {
        Some((j + 1, m))
    } else {
        None
    }
}
fn blocks_lists(ir: &Ir, bl: LId, out: &mut Vec<LId>) -> R<()> {
    out.push(bl);
    for v in ir.list(bl) {
        let b = match v {
            Val::Node(n) => *n,
            _ => bail!("block type"),
        };
        if t_of(ir, b)? == "box" {
            match ir.get(b, KIDS) {
                Some(Val::List(k)) => blocks_lists(ir, *k, out)?,
                None => {}
                _ => bail!("box kids type"),
            }
        }
    }
    Ok(())
}
pub fn resolve_markfn(cx: &mut Cx, blocks: LId) -> R<()> {
    let mut lists = vec![];
    blocks_lists(&cx.ir, blocks, &mut lists)?;
    let mut pages: Vec<(Val, Vec<NId>)> = vec![];
    for bl in lists {
        for v in cx.ir.list(bl).clone() {
            let b = match v {
                Val::Node(n) => n,
                _ => bail!("block type"),
            };
            if t_of(&cx.ir, b)? == "p" {
                let pg = cx.ir.get(b, PAGE).cloned().unwrap_or(Val::None);
                match pages.iter_mut().find(|e| cx.ir.eq(&e.0, &pg)) {
                    Some(e) => e.1.push(b),
                    None => pages.push((pg, vec![b])),
                }
            }
        }
    }
    for (_, seq) in &pages {
        let mut refs: Vec<(String, Vec<usize>)> = vec![];
        for (k, b) in seq.iter().enumerate() {
            let t = text_of(&cx.ir, *b)?;
            if cx.ir.gtruthy(*b, OUTLINE) || !role_is_para(&cx.ir, *b) || cx.ir.gtruthy(*b, LIST) {
                continue;
            }
            let ch: Vec<char> = t.chars().collect();
            let mut i = 0;
            while i < ch.len() {
                if let Some((e, m)) = markw_at(&ch, i) {
                    let pre: String = ch[..i].iter().collect();
                    if !strip(&pre).is_empty() {
                        match refs.iter_mut().find(|r| r.0 == m) {
                            Some(r) => r.1.push(k),
                            None => refs.push((m, vec![k])),
                        }
                    }
                    i = e;
                } else {
                    i += 1;
                }
            }
        }
        let mut used: Vec<(usize, String)> = vec![];
        for (k, b) in seq.iter().enumerate() {
            let t = text_of(&cx.ir, *b)?;
            let ch: Vec<char> = t.chars().collect();
            let mut i = 0;
            while i < ch.len() && is_space(ch[i]) {
                i += 1;
            }
            let (e, mk) = match markw_at(&ch, i) {
                Some(x) => x,
                None => continue,
            };
            let mut j = e;
            while j < ch.len() && is_space(ch[j]) {
                j += 1;
            }
            if j >= ch.len() {
                continue;
            }
            let rest: String = ch[j..].iter().collect();
            if cx.ir.gtruthy(*b, OUTLINE) || !role_is_para(&cx.ir, *b) {
                continue;
            }
            let r = refs.iter().find(|r| r.0 == mk).and_then(|r| r.1.iter().find(|x| **x < k && !used.contains(&(**x, mk.clone()))).copied());
            let r = match r {
                Some(r) => r,
                None => continue,
            };
            used.push((r, mk.clone()));
            cx.ir.set(*b, TEXT, vstr(&format!("[^{}]: {}", mk, strip(&rest))));
            cx.ir.set(*b, ROLE, vstr("footnote"));
            cx.ir.pop(*b, LIST);
            cx.ir.pop(*b, COLS);
        }
        for (r, mk) in &used {
            let b = seq[*r];
            let t = text_of(&cx.ir, b)?;
            let ch: Vec<char> = t.chars().collect();
            let mut out = String::new();
            let mut i = 0;
            while i < ch.len() {
                if let Some((e, m)) = markw_at(&ch, i) {
                    if &m == mk {
                        out.push_str(&format!("[^{}]", mk));
                    } else {
                        out.extend(ch[i..e].iter());
                    }
                    i = e;
                } else {
                    out.push(ch[i]);
                    i += 1;
                }
            }
            cx.ir.set(b, TEXT, vstr(&out));
        }
    }
    if has_char(&cx.ir, &Val::List(blocks), SUP_A, 0)? {
        let mut seen = Default::default();
        walk_strings(
            &mut cx.ir,
            &Val::List(blocks),
            &|x| {
                if !x.contains(SUP_A) {
                    return Ok(x.to_string());
                }
                let ch: Vec<char> = x.chars().collect();
                let mut out = String::new();
                let mut i = 0;
                while i < ch.len() {
                    if let Some((e, m)) = markw_at(&ch, i) {
                        out.push_str(&m);
                        i = e;
                    } else {
                        out.push(ch[i]);
                        i += 1;
                    }
                }
                Ok(out)
            },
            &mut seen,
            0,
        )?;
    }
    Ok(())
}
#[allow(dead_code)]
fn _u() {
    let _ = unit_sup;
}

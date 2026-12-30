// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
// “본 제품은 한글과컴퓨터의 ᄒᆞᆫ글 문서 파일(.hwp) 공개 문서를 참고하여 개발하였습니다.”
use super::common::*;
use crate::bail;
use crate::structure::re::{Mode, Regex};
use crate::tir::api::Cx;
use crate::tir::fam_tables::body_style;
use crate::tir::ir::*;
use crate::util::{is_space, strip, R};
use std::cell::RefCell;
use std::rc::Rc;

const SUP_A: char = '\u{fff9}';
const USUP: &str = "\u{2070}\u{00b9}\u{00b2}\u{00b3}\u{2074}\u{2075}\u{2076}\u{2077}\u{2078}\u{2079}";

struct Rxs {
    sup: Regex,
    rx249: Regex,
    note: Regex,
    uref: Regex,
}
thread_local! {
    static RXS: Rc<Rxs> = Rc::new(Rxs {
        sup: Regex::compile("\u{fff9}(\\d{1,3})(?:\u{fffa}([^\u{fffb}]*))?\u{fffb}", 0).unwrap(),
        rx249: Regex::compile("(?<=\\S)\u{fff9}(\\d{1,3})(?:\u{fffa}([^\u{fffb}]*))?\u{fffb}", 0).unwrap(),
        note: Regex::compile(&format!("^\\s*(?:\u{fff9}(?P<s>\\d{{1,3}})(?:\u{fffa}[^\u{fffb}]*)?\u{fffb}\\s*|(?P<u>[{u}]{{1,3}})\\s*|\\((?P<p>\\d{{1,3}})\\)\\s+|\\[(?P<b>\\d{{1,3}})\\]\\s+|(?P<r>\\d{{1,3}})\\)\\s*|(?P<d>\\d{{1,3}})\\s+)(?P<rest>\\S.*)$", u = USUP), 16).unwrap(),
        uref: Regex::compile(&format!("(?<=[^\\s\\d{u}])([{u}]{{1,2}})(?![{u}\\d])", u = USUP), 0).unwrap(),
    });
}
fn rxs() -> Rc<Rxs> {
    RXS.with(|r| r.clone())
}

fn finditer(re: &Regex, text: &str) -> R<(Vec<char>, Vec<Vec<i64>>)> {
    let chars: Vec<char> = text.chars().collect();
    let mut out = vec![];
    let mut pos = 0usize;
    let mut ma = false;
    while pos <= chars.len() {
        match re.exec(&chars, pos, Mode::Search, ma) {
            Ok(Some(c)) => {
                let (a, b) = (c[0] as usize, c[1] as usize);
                ma = b == a;
                pos = b;
                out.push(c);
            }
            Ok(None) => break,
            Err(_) => bail!("regex step limit"),
        }
    }
    Ok((chars, out))
}
fn grp(chars: &[char], c: &[i64], g: usize) -> Option<String> {
    let (a, b) = (c[2 * g], c[2 * g + 1]);
    if a < 0 {
        None
    } else {
        Some(chars[a as usize..b as usize].iter().collect())
    }
}
fn to_int(sx: &str) -> R<i64> {
    if !sx.is_ascii() {
        bail!("non-ascii digit");
    }
    Ok(sx.parse::<i64>().map_err(|_| crate::util::Bail("int".into()))?)
}
fn usup_digit(c: char) -> char {
    match c {
        '\u{2070}' => '0',
        '\u{00b9}' => '1',
        '\u{00b2}' => '2',
        '\u{00b3}' => '3',
        '\u{2074}' => '4',
        '\u{2075}' => '5',
        '\u{2076}' => '6',
        '\u{2077}' => '7',
        '\u{2078}' => '8',
        '\u{2079}' => '9',
        x => x,
    }
}
fn usup_int(sx: &str) -> R<i64> {
    to_int(&sx.chars().map(usup_digit).collect::<String>())
}

fn text_or(ir: &Ir, b: NId) -> R<Rc<str>> {
    match ir.get(b, TEXT_K()) {
        None | Some(Val::None) => Ok(Rc::from("")),
        Some(Val::Str(s)) => Ok(s.clone()),
        Some(v) => {
            if ir.truthy(v) {
                bail!("text or: not str")
            } else {
                Ok(Rc::from(""))
            }
        }
    }
}
#[allow(non_snake_case)]
fn TEXT_K() -> crate::tir::sym::Sym {
    k().text
}
fn t_of(ir: &Ir, b: NId) -> Option<Rc<str>> {
    match ir.get(b, k().t) {
        Some(Val::Str(s)) => Some(s.clone()),
        _ => None,
    }
}
fn role_is_par(ir: &Ir, b: NId) -> bool {
    match ir.get(b, k().role) {
        None => true,
        Some(Val::Str(s)) => &**s == "paragraph",
        _ => false,
    }
}
fn nd(v: &Val) -> R<NId> {
    match v {
        Val::Node(n) => Ok(*n),
        _ => bail!("expected dict"),
    }
}

fn paras_in_order(ir: &Ir, bl: LId, in_tab: bool, out: &mut Vec<(NId, bool)>) -> R<()> {
    let kk = k();
    for v in ir.list(bl).clone() {
        let b = nd(&v)?;
        match t_of(ir, b).as_deref() {
            Some("p") => out.push((b, in_tab)),
            Some("box") => {
                if let Some(Val::List(l)) = ir.get(b, kk.kids) {
                    let l = *l;
                    paras_in_order(ir, l, in_tab, out)?;
                } else if ir.get(b, kk.kids).is_some() {
                    bail!("kids type");
                }
            }
            Some("table") => {
                if let Some(rv) = ir.get(b, kk.rows) {
                    let rl = match rv {
                        Val::List(l) => *l,
                        _ => bail!("rows type"),
                    };
                    for row in ir.list(rl).clone() {
                        let rr = match row {
                            Val::List(l) => l,
                            _ => bail!("row type"),
                        };
                        for c in ir.list(rr).clone() {
                            let cn = nd(&c)?;
                            if let Some(kv) = ir.get(cn, kk.kids) {
                                match kv {
                                    Val::List(l) => {
                                        let l = *l;
                                        paras_in_order(ir, l, true, out)?;
                                    }
                                    _ => bail!("kids type"),
                                }
                            }
                        }
                    }
                }
            }
            _ => {}
        }
    }
    Ok(())
}

fn has_char_val(ir: &Ir, v: &Val, ch: char) -> bool {
    match v {
        Val::Str(s) => s.contains(ch),
        Val::Node(n) => ir.nodes[*n as usize].items.iter().any(|e| has_char_val(ir, &e.1, ch)),
        Val::List(l) => ir.lists[*l as usize].v.iter().any(|e| has_char_val(ir, e, ch)),
        Val::Tuple(t) => t.iter().any(|e| has_char_val(ir, e, ch)),
        _ => false,
    }
}
fn plain(sx: &str) -> R<Option<String>> {
    if !sx.contains(SUP_A) {
        return Ok(None);
    }
    let rx = rxs();
    let (chars, ms) = finditer(&rx.sup, sx)?;
    let mut out = String::new();
    let mut last = 0usize;
    for c in &ms {
        let (a, b) = (c[0] as usize, c[1] as usize);
        out.extend(chars[last..a].iter());
        out.push_str(&grp(&chars, c, 1).unwrap());
        if let Some(g2) = grp(&chars, c, 2) {
            out.push_str(&g2);
        }
        last = b;
    }
    out.extend(chars[last..].iter());
    Ok(Some(out))
}
fn ws_tuple(ir: &mut Ir, t: &Rc<Vec<Val>>) -> R<Option<Val>> {
    let mut changed = false;
    let mut out = Vec::with_capacity(t.len());
    for e in t.iter() {
        match e {
            Val::Str(s) => match plain(s)? {
                Some(n) => {
                    changed = true;
                    out.push(vstr(&n));
                }
                None => out.push(e.clone()),
            },
            Val::Tuple(x) => match ws_tuple(ir, x)? {
                Some(n) => {
                    changed = true;
                    out.push(n);
                }
                None => out.push(e.clone()),
            },
            Val::Node(n) => {
                ws_node(ir, *n)?;
                out.push(e.clone());
            }
            Val::List(l) => {
                ws_list(ir, *l)?;
                out.push(e.clone());
            }
            _ => out.push(e.clone()),
        }
    }
    Ok(if changed { Some(Val::Tuple(Rc::new(out))) } else { None })
}
fn ws_node(ir: &mut Ir, n: NId) -> R<()> {
    let items = ir.nodes[n as usize].items.clone();
    for (key, v) in items {
        match &v {
            Val::Str(s) => {
                if let Some(nv) = plain(s)? {
                    ir.set(n, key, vstr(&nv));
                }
            }
            Val::Node(x) => ws_node(ir, *x)?,
            Val::List(l) => ws_list(ir, *l)?,
            Val::Tuple(t) => {
                if let Some(nv) = ws_tuple(ir, t)? {
                    ir.set(n, key, nv);
                }
            }
            _ => {}
        }
    }
    Ok(())
}
fn ws_list(ir: &mut Ir, l: LId) -> R<()> {
    let vs = ir.lists[l as usize].v.clone();
    for (i, v) in vs.iter().enumerate() {
        match v {
            Val::Str(s) => {
                if let Some(nv) = plain(s)? {
                    ir.list_set(l, i, vstr(&nv));
                }
            }
            Val::Node(x) => ws_node(ir, *x)?,
            Val::List(x) => ws_list(ir, *x)?,
            Val::Tuple(t) => {
                if let Some(nv) = ws_tuple(ir, t)? {
                    ir.list_set(l, i, nv);
                }
            }
            _ => {}
        }
    }
    Ok(())
}
fn walk_plain(ir: &mut Ir, blocks: LId) -> R<()> {
    if has_char_val(ir, &Val::List(blocks), SUP_A) {
        ws_list(ir, blocks)?;
    }
    Ok(())
}

fn lift_table_notes(ir: &mut Ir, bl: &[Val]) -> R<Vec<Val>> {
    let kk = k();
    let rx = rxs();
    let mut out: Vec<Val> = vec![];
    for v in bl {
        out.push(v.clone());
        let b = nd(v)?;
        let t = t_of(ir, b);
        if t.as_deref() == Some("box") {
            let kids = match ir.get(b, kk.kids) {
                None => vec![],
                Some(Val::List(l)) => ir.list(*l).clone(),
                _ => bail!("kids type"),
            };
            let nk = lift_table_notes(ir, &kids)?;
            let nl = ir.new_list(nk);
            ir.set(b, kk.kids, Val::List(nl));
            continue;
        }
        if t.as_deref() != Some("table") {
            continue;
        }
        let rows_l = match ir.get(b, kk.rows) {
            None => continue,
            Some(Val::List(l)) => *l,
            _ => bail!("rows type"),
        };
        if ir.list(rows_l).len() < 2 {
            continue;
        }
        let rows: Vec<Vec<NId>> = {
            let mut rs = vec![];
            for r in ir.list(rows_l).clone() {
                let rl = match r {
                    Val::List(l) => l,
                    _ => bail!("row type"),
                };
                let mut cs = vec![];
                for c in ir.list(rl).clone() {
                    cs.push(nd(&c)?);
                }
                rs.push(cs);
            }
            rs
        };
        for row in &rows {
            for &c in row {
                let kids = match ir.get(c, kk.kids) {
                    None => vec![],
                    Some(Val::List(l)) => ir.list(*l).clone(),
                    _ => bail!("kids type"),
                };
                let nk = lift_table_notes(ir, &kids)?;
                let nl = ir.new_list(nk);
                ir.set(c, kk.kids, Val::List(nl));
            }
        }
        let last = rows.last().unwrap();
        if last.len() != 1 {
            continue;
        }
        let c = last[0];
        let geti = |ir: &Ir, n: NId, key: crate::tir::sym::Sym, d: i64| -> R<i64> { ir.int_or(n, key, d) };
        let nc = {
            let v = ir.get(b, kk.ncols).cloned();
            match v {
                Some(ref x) if ir.truthy(x) => match x {
                    Val::Int(i) => *i,
                    _ => bail!("ncols type"),
                },
                _ => {
                    let mut m: Option<i64> = None;
                    for row in &rows {
                        for &x in row {
                            let e = geti(ir, x, kk.c, i64::MIN)? ;
                            if e == i64::MIN {
                                bail!("KeyError c");
                            }
                            let e = e + geti(ir, x, kk.cs, 1)?;
                            m = Some(m.map_or(e, |q| q.max(e)));
                        }
                    }
                    m.unwrap_or(1)
                }
            }
        };
        let lr = geti(ir, c, kk.r, rows.len() as i64 - 1)?;
        let ckids: Vec<Val> = match ir.get(c, kk.kids) {
            Some(Val::List(l)) => ir.list(*l).clone(),
            None => vec![],
            _ => bail!("kids type"),
        };
        if geti(ir, c, kk.cs, 1)? < nc || ckids.is_empty() {
            continue;
        }
        let mut allp = true;
        for x in &ckids {
            if t_of(ir, nd(x)?).as_deref() != Some("p") {
                allp = false;
            }
        }
        if !allp {
            continue;
        }
        let mut over = false;
        for row in &rows[..rows.len() - 1] {
            for &x in row {
                if geti(ir, x, kk.r, 0)? + geti(ir, x, kk.rs, 1)? > lr {
                    over = true;
                }
            }
        }
        if over {
            continue;
        }
        let mut refs: Vec<i64> = vec![];
        for row in &rows[..rows.len() - 1] {
            for &x in row {
                let kl = match ir.get(x, kk.kids) {
                    None => continue,
                    Some(Val::List(l)) => *l,
                    _ => bail!("kids type"),
                };
                let mut ps = vec![];
                paras_in_order(ir, kl, false, &mut ps)?;
                for (kb, _) in ps {
                    let tx = text_or(ir, kb)?;
                    let (chars, ms) = finditer(&rx.sup, &tx)?;
                    for m in ms {
                        let st = m[0] as usize;
                        if st > 0 && !is_space(chars[st - 1]) {
                            refs.push(to_int(&grp(&chars, &m, 1).unwrap())?);
                        }
                    }
                }
            }
        }
        let mut hits = 0;
        for x in &ckids {
            let kb = nd(x)?;
            let tx = text_or(ir, kb)?;
            let chars: Vec<char> = tx.chars().collect();
            let m = match rx.note.exec(&chars, 0, Mode::Match, false) {
                Ok(m) => m,
                Err(_) => bail!("regex step limit"),
            };
            if let Some(c) = m {
                if grp(&chars, &c, 2).map_or(false, |g| !g.is_empty()) {
                    continue;
                }
                let mut num = None;
                for g in [1usize, 3, 5, 4, 6] {
                    if let Some(sv) = grp(&chars, &c, g) {
                        if !sv.is_empty() {
                            num = Some(to_int(&sv)?);
                            break;
                        }
                    }
                }
                match num {
                    Some(nv) => {
                        if refs.contains(&nv) {
                            hits += 1;
                        }
                    }
                    None => bail!("StopIteration"),
                }
            }
        }
        if hits == 0 {
            continue;
        }
        let nrows: Vec<Val> = ir.list(rows_l)[..rows.len() - 1].to_vec();
        let nl = ir.new_list(nrows);
        ir.set(b, kk.rows, Val::List(nl));
        let page = ir.get(b, kk.page).cloned();
        for x in &ckids {
            let kb = nd(x)?;
            let nk = ir.dict_copy(kb);
            ir.set(nk, crate::tir::sym::sym("_tabnote"), Val::Bool(true));
            if let Some(p) = &page {
                if !p.is_none() {
                    ir.setdefault(nk, kk.page, p.clone());
                }
            }
            out.push(Val::Node(nk));
        }
    }
    Ok(out)
}

fn unit_sup(chars: &[char], pos: usize, g: &str) -> bool {
    pos > 0 && matches!(chars[pos - 1], 'm' | 'M') && (g == "\u{b2}" || g == "\u{b3}" || g == "\u{b2}\u{b3}")
}

pub fn resolve_pseudofn(cx: &mut Cx, blocks: LId) -> R<()> {
    let kk = k();
    let rx = rxs();
    if cx.hc.on("tabfn")? {
        let cur = cx.ir.list(blocks).clone();
        let nv = lift_table_notes(&mut cx.ir, &cur)?;
        cx.ir.touch_list(blocks);
        cx.ir.lists[blocks as usize].v = nv;
    }
    let mut seq: Vec<(NId, bool)> = vec![];
    paras_in_order(&cx.ir, blocks, false, &mut seq)?;
    let mut any = false;
    for (b, _) in &seq {
        let t = text_or(&cx.ir, *b)?;
        if t.contains(SUP_A) || t.chars().any(|c| USUP.contains(c)) {
            any = true;
            break;
        }
    }
    if !any {
        walk_plain(&mut cx.ir, blocks)?;
        return Ok(());
    }
    let (body_sz, _bb) = body_style(cx, blocks)?;
    let mut events: Vec<(usize, i64, String)> = vec![];
    for (kx, (b, _)) in seq.iter().enumerate() {
        let t = text_or(&cx.ir, *b)?;
        let (chars, ms) = finditer(&rx.sup, &t)?;
        for m in ms {
            let st = m[0] as usize;
            if st > 0 && !is_space(chars[st - 1]) {
                events.push((kx, to_int(&grp(&chars, &m, 1).unwrap())?, grp(&chars, &m, 2).unwrap_or_default()));
            }
        }
        let (chars, ms) = finditer(&rx.uref, &t)?;
        for m in ms {
            let g = grp(&chars, &m, 1).unwrap();
            if !unit_sup(&chars, m[0] as usize, &g) {
                events.push((kx, usup_int(&g)?, String::new()));
            }
        }
    }
    let mut refs: Vec<(i64, Vec<(usize, String)>)> = vec![];
    for (kx, n, suf) in events {
        match refs.iter_mut().find(|e| e.0 == n) {
            Some(e) => e.1.push((kx, suf)),
            None => refs.push((n, vec![(kx, suf)])),
        }
    }
    struct Cand {
        b: NId,
        n: i64,
        rest: String,
        kind: String,
        strong: bool,
    }
    let mut cand: Vec<Cand> = vec![];
    let mut used_refs: Vec<(usize, i64)> = vec![];
    let tabnote = crate::tir::sym::sym("_tabnote");
    for (kx, (b, in_tab)) in seq.iter().enumerate() {
        if *in_tab || !role_is_par(&cx.ir, *b) || cx.ir.gtruthy(*b, kk.outline) {
            continue;
        }
        let t = text_or(&cx.ir, *b)?;
        let chars: Vec<char> = t.chars().collect();
        let m = match rx.note.exec(&chars, 0, Mode::Match, false) {
            Ok(Some(c)) => c,
            Ok(None) => continue,
            Err(_) => bail!("regex step limit"),
        };
        let gs = |g: usize| grp(&chars, &m, g).filter(|x| !x.is_empty());
        let sup = gs(1).or_else(|| gs(2));
        let g = if gs(2).is_none() {
            let mut f = None;
            for (nm, gi) in [("s", 1usize), ("p", 3), ("b", 4), ("r", 5), ("d", 6)] {
                if gs(gi).is_some() {
                    f = Some((nm, gi));
                    break;
                }
            }
            match f {
                Some(x) => x,
                None => bail!("StopIteration"),
            }
        } else {
            ("u", 2)
        };
        let n = if g.0 == "u" { usup_int(&gs(2).unwrap())? } else { to_int(&gs(g.1).unwrap())? };
        let suf = if g.0 == "r" { ")" } else { "" };
        let rf = refs.iter().find(|e| e.0 == n).and_then(|e| e.1.iter().find(|r| r.0 < kx && !used_refs.contains(&(r.0, n)) && (sup.is_some() || r.1 == suf)).cloned());
        let rf = match rf {
            Some(r) => r,
            None => continue,
        };
        let size_of = |ir: &Ir, bb: NId| -> R<f64> {
            match ir.get(bb, kk.style) {
                Some(Val::Node(st)) => match ir.get(*st, kk.size) {
                    None => Ok(body_sz),
                    Some(v) => numf_v(v),
                },
                None | Some(Val::None) => Ok(body_sz),
                Some(v) => {
                    if ir.truthy(v) {
                        bail!("style type")
                    } else {
                        Ok(body_sz)
                    }
                }
            }
        };
        let sz = size_of(&cx.ir, *b)?;
        let rsz = size_of(&cx.ir, seq[rf.0].0)?;
        if sup.is_none() && sz > rsz + 0.01 {
            continue;
        }
        let tn = cx.ir.gtruthy(*b, tabnote);
        let strong = sup.is_some() || sz < body_sz - 0.25 || sz < rsz - 0.25 || tn;
        if tn && sz > rsz + 0.01 {
            continue;
        }
        used_refs.push((rf.0, n));
        let rest = grp(&chars, &m, 7).unwrap_or_default();
        cand.push(Cand { b: *b, n, rest, kind: if sup.is_some() { "s".to_string() } else { g.0.to_string() }, strong });
    }
    let kinds: Vec<String> = cand.iter().filter(|c| c.strong).map(|c| c.kind.clone()).collect();
    let notes: Vec<&Cand> = cand.iter().filter(|c| c.strong || kinds.contains(&c.kind)).collect();
    let used: Vec<i64> = notes.iter().map(|c| c.n).collect();
    for (b, _) in &seq {
        if let Some(c) = notes.iter().find(|c| c.b == *b) {
            cx.ir.set(*b, kk.text, vstr(&format!("[^{}]: {}", c.n, c.rest)));
            cx.ir.set(*b, kk.role, s("footnote"));
            cx.ir.pop(*b, kk.list);
            cx.ir.pop(*b, crate::tir::sym::sym("cols"));
        }
    }
    if !used.is_empty() {
        for (b, _) in &seq {
            if notes.iter().any(|c| c.b == *b) {
                continue;
            }
            let t = text_or(&cx.ir, *b)?;
            let (chars, ms) = finditer(&rx.rx249, &t)?;
            let mut o = String::new();
            let mut last = 0usize;
            for m in &ms {
                o.extend(chars[last..m[0] as usize].iter());
                let g1 = grp(&chars, m, 1).unwrap();
                if used.contains(&to_int(&g1)?) {
                    o.push_str(&format!("[^{}]", g1));
                } else {
                    o.push_str(&g1);
                    o.push_str(&grp(&chars, m, 2).unwrap_or_default());
                }
                last = m[1] as usize;
            }
            o.extend(chars[last..].iter());
            let (chars, ms) = finditer(&rx.uref, &o)?;
            let mut o2 = String::new();
            let mut last = 0usize;
            for m in &ms {
                o2.extend(chars[last..m[0] as usize].iter());
                let g = grp(&chars, m, 1).unwrap();
                let v = usup_int(&g)?;
                if used.contains(&v) && !unit_sup(&chars, m[0] as usize, &g) {
                    o2.push_str(&format!("[^{}]", v));
                } else {
                    o2.push_str(&g);
                }
                last = m[1] as usize;
            }
            o2.extend(chars[last..].iter());
            cx.ir.set(*b, kk.text, vstr(&o2));
        }
    }
    walk_plain(&mut cx.ir, blocks)?;
    Ok(())
}
fn numf_v(v: &Val) -> R<f64> {
    match v {
        Val::Int(i) => Ok(*i as f64),
        Val::Float(f) => Ok(*f),
        _ => bail!("size type"),
    }
}

pub fn expand_captions(ir: &mut Ir, blocks: LId) -> R<LId> {
    let kk = k();
    let mut out: Vec<Val> = vec![];
    for v in ir.list(blocks).clone() {
        let b = nd(&v)?;
        let t = match t_of(ir, b) {
            Some(t) => t,
            None => bail!("KeyError t"),
        };
        let cap = if matches!(&*t, "table" | "figure" | "box") { ir.pop(b, kk.caption) } else { None };
        if &*t == "table" {
            let rl = ir.req_list(b, kk.rows)?;
            for row in ir.list(rl).clone() {
                let rr = match row {
                    Val::List(l) => l,
                    _ => bail!("row"),
                };
                for c in ir.list(rr).clone() {
                    let cn = nd(&c)?;
                    let kl = ir.req_list(cn, kk.kids)?;
                    let nl = expand_captions(ir, kl)?;
                    ir.set(cn, kk.kids, Val::List(nl));
                }
            }
        } else if &*t == "box" {
            let kl = ir.req_list(b, kk.kids)?;
            let nl = expand_captions(ir, kl)?;
            ir.set(b, kk.kids, Val::List(nl));
        }
        match cap {
            Some(c) if ir.truthy(&c) => {
                let (text, side_top) = match &c {
                    Val::Node(cn) => {
                        let tx = match ir.get(*cn, kk.text) {
                            Some(x) => x.clone(),
                            None => bail!("KeyError text"),
                        };
                        (tx, matches!(ir.get(*cn, kk.side), Some(Val::Str(s)) if &**s == "TOP"))
                    }
                    other => (other.clone(), false),
                };
                let st = ir.new_node(vec![]);
                let page = ir.get(b, kk.page).cloned().unwrap_or(Val::None);
                let cb = ir.new_node(vec![(kk.t, s("p")), (kk.text, text), (kk.role, s("caption")), (kk.style, Val::Node(st)), (kk.page, page)]);
                if side_top {
                    out.push(Val::Node(cb));
                    out.push(Val::Node(b));
                } else {
                    out.push(Val::Node(b));
                    out.push(Val::Node(cb));
                }
            }
            _ => out.push(Val::Node(b)),
        }
    }
    Ok(ir.new_list(out))
}
pub fn propagate_page(ir: &mut Ir, blocks: LId, mut page: i64) -> R<()> {
    let kk = k();
    for v in ir.list(blocks).clone() {
        let b = nd(&v)?;
        match ir.get(b, kk.page) {
            None | Some(Val::None) => ir.set(b, kk.page, Val::Int(page)),
            _ => {}
        }
        page = match ir.get(b, kk.page) {
            Some(Val::Int(p)) => *p,
            _ => bail!("page type"),
        };
        match t_of(ir, b).as_deref() {
            Some("table") => {
                let rl = ir.req_list(b, kk.rows)?;
                for row in ir.list(rl).clone() {
                    let rr = match row {
                        Val::List(l) => l,
                        _ => bail!("row"),
                    };
                    for c in ir.list(rr).clone() {
                        let cn = nd(&c)?;
                        let kl = ir.req_list(cn, kk.kids)?;
                        propagate_page(ir, kl, page)?;
                    }
                }
            }
            Some("box") => {
                let kl = ir.req_list(b, kk.kids)?;
                propagate_page(ir, kl, page)?;
            }
            _ => {}
        }
    }
    Ok(())
}

pub fn has_text(ir: &Ir, v: &Val) -> bool {
    match v {
        Val::Node(n) => {
            for (key, x) in ir.nodes[*n as usize].items.iter() {
                if *key == k().text {
                    if let Val::Str(s) = x {
                        if !strip(s).is_empty() {
                            return true;
                        }
                        continue;
                    }
                }
                if matches!(x, Val::Node(_) | Val::List(_)) && has_text(ir, x) {
                    return true;
                }
            }
            false
        }
        Val::List(l) => ir.lists[*l as usize].v.iter().any(|x| has_text(ir, x)),
        _ => false,
    }
}
pub fn _u(_: &RefCell<u8>) {}

pub fn prewarm() {
    let _ = rxs();
}

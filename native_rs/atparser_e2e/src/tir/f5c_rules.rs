// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use super::f5c_base::lim;
use super::api::*;
use super::f5c_base::*;
use super::ir::*;
use super::rx;
use super::sym::*;
use crate::util::{isdigit, py_int, split_ws_count, strip, R};
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

fn cfg_get_truthy(cx: &Cx, cfg: NId, k: Sym) -> bool {
    cx.ir.gtruthy(cfg, k)
}
fn has_outline(ir: &Ir, b: NId) -> bool {
    matches!(ir.get(b, OUTLINE), Some(v) if !v.is_none())
}
fn has_inh_outline(ir: &Ir, b: NId) -> bool {
    matches!(ir.get(b, INH_OUTLINE), Some(v) if !v.is_none())
}
fn has_list(ir: &Ir, b: NId) -> bool {
    ir.gtruthy(b, LIST)
}
fn nk_first(t: &str) -> R<bool> {
    Ok(num_key(t, false)?.is_some())
}
fn bullet(t: &str) -> R<bool> {
    rx::is_match(sx(20), t)
}
fn demote(cx: &mut Cx, b: NId) -> R<()> {
    set_lv(cx, b, 0)?;
    cx.ir.set(b, _PARENP, Val::Bool(true));
    Ok(())
}

fn att_any(t: &str, wide: bool) -> R<bool> {
    if rx::is_match(hx(36), t)? {
        return Ok(true);
    }
    if !wide {
        return Ok(false);
    }
    if att_bare() && rx::is_match(hx(38), t)? {
        return Ok(true);
    }
    match match_(hx(37), t)? {
        Some(m) => match m.group(4) {
            Some(g) if !g.is_empty() => {
                let c = g.chars().next().unwrap();
                let cs = c.to_string();
                Ok(!":：-~)]>】〉".contains(c) && !isdigit(&cs)?)
            }
            _ => Ok(false),
        },
        None => Ok(false),
    }
}
fn att_mark(t: &str) -> R<bool> {
    Ok(rx::is_match(hx(36), t)? || rx::is_match(hx(37), t)? || (att_bare() && rx::is_match(hx(38), t)?))
}

pub fn rule_attkid(cx: &mut Cx, heads: &[NId]) -> R<()> {
    let n = heads.len();
    let mut i = 0;
    while i < n {
        let a = heads[i];
        let t = text_get(&cx.ir, a)?;
        let l = lvl(&cx.ir, a)?;
        if l >= 2 && att_any(&t, true)? && i + 1 < n && lvl(&cx.ir, heads[i + 1])? == l && !att_mark(&text_get(&cx.ir, heads[i + 1])?)? {
            let mut j = i + 1;
            while j < n && lvl(&cx.ir, heads[j])? >= l && !(lvl(&cx.ir, heads[j])? == l && att_mark(&text_get(&cx.ir, heads[j])?)?) {
                j += 1;
            }
            let mut all = true;
            for k in i + 1..j {
                if lvl(&cx.ir, heads[k])? >= lim() {
                    all = false;
                    break;
                }
            }
            if all {
                for k in i + 1..j {
                    let v = lvl(&cx.ir, heads[k])? + 1;
                    set_lv(cx, heads[k], v)?;
                }
            }
            i = j;
            continue;
        }
        i += 1;
    }
    Ok(())
}

pub fn rule_circkid(cx: &mut Cx, heads: &[NId]) -> R<()> {
    let n = heads.len();
    let mut i = 1;
    while i < n {
        let t = strip(&text_get(&cx.ir, heads[i])?).to_string();
        let banded = |b: NId| -> R<bool> { Ok(cx.ir.str_or(b, super::sym::sym("_band"), "")? == "title") };
        if circ_h(&t) && !circ_h(strip(&text_get(&cx.ir, heads[i - 1])?)) && !(banded(heads[i])? && !banded(heads[i - 1])?) {
            let p = heads[i - 1];
            let l = lvl(&cx.ir, heads[i])?;
            if lvl(&cx.ir, p)? == l && l < lim() && rx::is_match(hx(41), strip(&text_get(&cx.ir, p)?))? {
                let mut j = i;
                while j < n {
                    let lj = lvl(&cx.ir, heads[j])?;
                    if lj > l || (lj == l && circ_h(strip(&text_get(&cx.ir, heads[j])?))) {
                        j += 1;
                    } else {
                        break;
                    }
                }
                let mut all = true;
                for k in i..j {
                    if lvl(&cx.ir, heads[k])? >= lim() {
                        all = false;
                        break;
                    }
                }
                if all {
                    for k in i..j {
                        let v = lvl(&cx.ir, heads[k])? + 1;
                        set_lv(cx, heads[k], v)?;
                    }
                }
                i = j;
                continue;
            }
        }
        i += 1;
    }
    Ok(())
}

pub fn rule_hwponetitle(cx: &mut Cx, heads: &[NId], cfg: Option<NId>) -> R<()> {
    if cfg_truthy(&cx.ir, cfg, SLIDES) || heads.len() < 3 {
        return Ok(());
    }
    let t = heads[0];
    if lvl(&cx.ir, t)? != 1 || num_key(&text_get(&cx.ir, t)?, false)?.is_some() {
        return Ok(());
    }
    let mut top = vec![];
    for b in &heads[1..] {
        if lvl(&cx.ir, *b)? == 1 {
            top.push(*b);
        }
    }
    if top.len() < 2 {
        return Ok(());
    }
    let mut fams: Vec<(&'static str, usize)> = vec![];
    for b in &top {
        if let Some((k, _)) = num_key(&text_get(&cx.ir, *b)?, false)? {
            match fams.iter_mut().find(|e| e.0 == k) {
                Some(e) => e.1 += 1,
                None => fams.push((k, 1)),
            }
        }
    }
    let mx = fams.iter().map(|e| e.1).max();
    match mx {
        None => return Ok(()),
        Some(m) => {
            if m < 2 || m * 3 < top.len() * 2 {
                return Ok(());
            }
        }
    }
    if parallel_part(&cx.ir, t, &top)? {
        return Ok(());
    }
    let tn = py_lower(strip(&sub_all(hx(5), &text_get(&cx.ir, t)?, " ")?))?;
    for b in &top {
        if py_lower(strip(&sub_all(hx(5), &text_get(&cx.ir, *b)?, " ")?))? == tn {
            return Ok(());
        }
    }
    let ttl: String = text_get(&cx.ir, t)?.chars().take(40).collect();
    let _ = ttl;
    let mut on = false;
    for b in &heads[1..] {
        if lvl(&cx.ir, *b)? == 1 {
            on = true;
        }
        if on {
            let v = lim().min(lvl(&cx.ir, *b)? + 1);
            set_lv(cx, *b, v)?;
        }
    }
    Ok(())
}

pub fn rule_noticetitle(cx: &mut Cx, paras: &[NId]) -> R<()> {
    let upto = paras.len().min(8);
    for i in 0..upto {
        let b = paras[i];
        let t = strip(&text_or(&cx.ir, b)?).to_string();
        if clen(&t) > 70 || !rx::is_search(hx(22), &t)? || (is_head(&cx.ir, b) && (has_outline(&cx.ir, b) || nk_first(&t)?)) {
            continue;
        }
        let mut rest = vec![];
        for x in &paras[(i + 1).min(paras.len())..(i + 6).min(paras.len())] {
            if !strip(&text_or(&cx.ir, *x)?).is_empty() {
                rest.push(*x);
            }
        }
        if rest.is_empty() {
            return Ok(());
        }
        let p = rest[0];
        let pt = strip(&text_or(&cx.ir, p)?).to_string();
        if clen(&pt) > 80 || rx::is_search(hx(23), &pt)? || pt.contains("함에 있어") || pt.contains('\n') || nk_first(&pt)? || bullet(&pt)? || rx::is_full(hx(24), &pt)? {
            return Ok(());
        }
        if is_head(&cx.ir, p) && (has_outline(&cx.ir, p) || has_inh_outline(&cx.ir, p)) {
            return Ok(());
        }
        let was_h1 = is_head(&cx.ir, p) && matches!(cx.ir.get(p, LEVEL), Some(Val::Int(1)));
        if is_head(&cx.ir, b) {
            set_lv(cx, b, 0)?;
            cx.ir.set(b, _PARENP, Val::Bool(true));
        }
        set_lv(cx, p, 1)?;
        if was_h1 {
            return Ok(());
        }
        if rest.len() > 1 {
            let q = rest[1];
            let qt = strip(&text_or(&cx.ir, q)?).to_string();
            if is_head(&cx.ir, q) && matches!(cx.ir.get(q, LEVEL), Some(Val::Int(1))) && !has_outline(&cx.ir, q) && !has_inh_outline(&cx.ir, q) && !nk_first(&qt)? && !bullet(&qt)? {
                set_lv(cx, q, 0)?;
            }
        }
        return Ok(());
    }
    Ok(())
}
pub fn rule_hwpprecover(cx: &mut Cx, heads: &[NId], cfg: Option<NId>, paras: &[NId]) -> R<()> {
    if cfg_truthy(&cx.ir, cfg, SLIDES) || heads.len() < 2 {
        return Ok(());
    }
    let seg = &heads[..heads.len().min(6)];
    let mut m = i64::MAX;
    for b in seg {
        m = m.min(lvl(&cx.ir, *b)?);
    }
    let mut j = None;
    for (i, b) in seg.iter().enumerate() {
        if lvl(&cx.ir, *b)? == m {
            j = Some(i);
            break;
        }
    }
    let j = j.ok_or_else(|| crate::util::Bail("StopIteration".into()))?;
    let pos: HashMap<NId, usize> = paras.iter().enumerate().map(|(n, b)| (*b, n)).collect();
    if j > 3 || (!paras.is_empty() && pos.get(&heads[j]).copied().unwrap_or(99) > 12) {
        return Ok(());
    }
    for b in &heads[..j] {
        let t = strip(&text_or(&cx.ir, *b)?).to_string();
        if has_outline(&cx.ir, *b) || has_inh_outline(&cx.ir, *b) {
            continue;
        }
        if nk_first(&t)? || bullet(&t)? || rx::is_match(hx(25), &t)? || cx.ir.gtruthy(*b, crate::tir::sym::sym("_tabtitle")) && cx.hc.on("titlebox")? {
            continue;
        }
        set_lv(cx, *b, 0)?;
        cx.ir.set(*b, _PARENP, Val::Bool(true));
    }
    let live = heads_of(&cx.ir, heads);
    if live.is_empty() || lvl(&cx.ir, live[0])? <= 1 {
        return Ok(());
    }
    let f = live[0];
    let fl = lvl(&cx.ir, f)?;
    let mut end = live.len();
    for (i, b) in live.iter().enumerate().skip(1) {
        if lvl(&cx.ir, *b)? < fl {
            end = i;
            break;
        }
    }
    let mut anyeq = false;
    for b in live.iter().take(end).skip(1) {
        if lvl(&cx.ir, *b)? == fl {
            anyeq = true;
            break;
        }
    }
    if anyeq || end < 2 {
        return Ok(());
    }
    let d = fl - 1;
    for b in &live[..end] {
        let v = 1.max(lvl(&cx.ir, *b)? - d);
        set_lv(cx, *b, v)?;
    }
    Ok(())
}

pub fn rule_hwpchain(cx: &mut Cx, heads: &[NId], cfg: Option<NId>) -> R<()> {
    if cfg_truthy(&cx.ir, cfg, SLIDES) || heads.len() < 3 {
        return Ok(());
    }
    let mut keys = vec![];
    for b in heads {
        keys.push(num_key(&text_get(&cx.ir, *b)?, false)?);
    }
    let n = heads.len();
    let mut i = 0;
    let mut done: HashSet<usize> = HashSet::new();
    while i < n {
        let (k, nums) = match &keys[i] {
            Some((k, nums)) if !nums.is_empty() && !done.contains(&i) => (*k, nums.clone()),
            _ => {
                i += 1;
                continue;
            }
        };
        let _ = nums;
        let mut chain = vec![i];
        let mut j = i + 1;
        while j < n {
            if let Some((kj, nj)) = &keys[j] {
                if *kj == k && !nj.is_empty() {
                    let last = &keys[*chain.last().unwrap()].as_ref().unwrap().1;
                    if nj[..nj.len() - 1] == last[..last.len() - 1] && nj[nj.len() - 1] == last[last.len() - 1] + 1 {
                        chain.push(j);
                        j += 1;
                        continue;
                    }
                }
                if *kj == k {
                    break;
                }
            }
            if lvl(&cx.ir, heads[j])? > 6.min(lvl(&cx.ir, heads[*chain.last().unwrap()])?) {
                j += 1;
                continue;
            }
            break;
        }
        for c in &chain {
            done.insert(*c);
        }
        let mut anyout = false;
        for c in &chain {
            if has_outline(&cx.ir, heads[*c]) {
                anyout = true;
            }
        }
        if chain.len() >= 2 && !anyout {
            let mut lv: Vec<(i64, usize)> = vec![];
            for c in &chain {
                let l = lvl(&cx.ir, heads[*c])?;
                match lv.iter_mut().find(|e| e.0 == l) {
                    Some(e) => e.1 += 1,
                    None => lv.push((l, 1)),
                }
            }
            if lv.len() > 1 {
                let top = lv.iter().map(|e| e.1).max().unwrap();
                let target = lv.iter().filter(|e| e.1 == top).map(|e| e.0).min().unwrap();
                let mut moves: Vec<(usize, i64, Vec<usize>)> = vec![];
                for (pos, c) in chain.iter().enumerate() {
                    let d = target - lvl(&cx.ir, heads[*c])?;
                    if d == 0 {
                        continue;
                    }
                    let end = if pos + 1 < chain.len() { chain[pos + 1] } else { n };
                    let cl = lvl(&cx.ir, heads[*c])?;
                    let mut run = vec![];
                    for x in c + 1..end {
                        if lvl(&cx.ir, heads[x])? > cl {
                            run.push(x);
                        } else {
                            break;
                        }
                    }
                    moves.push((*c, d, run));
                }
                for (c, d, run) in moves {
                    let v = 1.max(lim().min(lvl(&cx.ir, heads[c])? + d));
                    set_lv(cx, heads[c], v)?;
                    for x in run {
                        let v = 1.max(lim().min(lvl(&cx.ir, heads[x])? + d));
                        set_lv(cx, heads[x], v)?;
                    }
                }
            }
        }
        i = if chain.len() > 1 { (i + 1).max(chain[chain.len() - 1] + 1) } else { i + 1 };
    }
    Ok(())
}

fn size_num(v: &Val) -> R<f64> {
    match v {
        Val::Int(i) => Ok(*i as f64),
        Val::Float(f) if !f.is_nan() => Ok(*f),
        _ => bail("size type"),
    }
}
fn style_size_truthy(ir: &Ir, b: NId) -> R<Option<f64>> {
    match style_size(ir, b)? {
        Some(x) if x != 0.0 => Ok(Some(x)),
        _ => Ok(None),
    }
}
fn pinfo_style_name(ir: &Ir, b: NId) -> R<Rc<str>> {
    let p = match ir.get(b, PINFO) {
        None | Some(Val::None) => return Ok(Rc::from("")),
        Some(Val::Node(p)) => *p,
        Some(v) => {
            if ir.truthy(v) {
                return bail("pinfo type");
            }
            return Ok(Rc::from(""));
        }
    };
    match ir.get(p, STYLE_NAME) {
        None | Some(Val::None) => Ok(Rc::from("")),
        Some(Val::Str(s)) => Ok(s.clone()),
        Some(v) => {
            if ir.truthy(v) {
                bail("style_name type")
            } else {
                Ok(Rc::from(""))
            }
        }
    }
}

pub fn rule_rtfdemote(cx: &mut Cx, paras: &[NId]) -> R<()> {
    let mut szs: Vec<(f64, i64)> = vec![];
    let bump = |szs: &mut Vec<(f64, i64)>, s: f64| match szs.iter_mut().find(|e| e.0 == s) {
        Some(e) => e.1 += 1,
        None => szs.push((s, 1)),
    };
    for b in paras {
        if !is_head(&cx.ir, *b) && clen(strip(&text_or(&cx.ir, *b)?)) >= 50 {
            if let Some(s) = style_size_truthy(&cx.ir, *b)? {
                bump(&mut szs, s);
            }
        }
    }
    if szs.is_empty() {
        for b in paras {
            if let Some(s) = style_size_truthy(&cx.ir, *b)? {
                bump(&mut szs, s);
            }
        }
    }
    let body = if szs.is_empty() {
        0.0
    } else {
        let mut best = szs[0];
        for e in &szs[1..] {
            if e.1 > best.1 {
                best = *e;
            }
        }
        best.0
    };
    let heads = heads_of(&cx.ir, paras);
    let first = heads.first().copied();
    let idx: HashMap<NId, usize> = paras.iter().enumerate().map(|(i, b)| (*b, i)).collect();
    for b in &heads {
        let b = *b;
        let t = strip(&text_or(&cx.ir, b)?).to_string();
        let sz = style_size_truthy(&cx.ir, b)?.unwrap_or(0.0);
        let sn = strip(&pinfo_style_name(&cx.ir, b)?).to_string();
        if rx::is_full(hx(90), &sn)? {
            demote(cx, b)?;
            continue;
        }
        if cx.ir.gtruthy(b, OUTLINE) || rx::is_search(sx(161), &sn)? {
            continue;
        }
        let small = sz == 0.0 || body == 0.0 || sz <= body + 0.5;
        let m = rx::fullmatch(hx(91), &t)?;
        if let Some(m) = &m {
            let g1 = m.group(1).unwrap_or_default();
            let g2 = m.group(2).unwrap_or_default();
            if small && Some(b) != first && split_ws_count(&g1) <= 5 && !rx::is_match(hx(87), &g1)? && !rx::is_search(hx(30), &g1)? && !g2.trim_end_matches(crate::util::is_space).ends_with(':') && !rx::is_match(hx(92), &t)? && !(cx.hc.on_cfg("wordlabel")? && super::p1_decl::count_label(&t)?) {
                demote(cx, b)?;
                continue;
            }
        }
        let i: i64 = idx.get(&b).map(|x| *x as i64).unwrap_or(-1);
        let nxt = if 0 <= i + 1 && ((i + 1) as usize) < paras.len() { Some(paras[(i + 1) as usize]) } else { None };
        if small && nxt.is_some() {
            let nt = strip(&text_or(&cx.ir, nxt.unwrap())?).to_string();
            if rx::is_match(hx(89), &nt)? && split_ws_count(&t) <= 8 && !rx::is_search(hx(93), &t)? {
                demote(cx, b)?;
                continue;
            }
        }
        if small && t.ends_with('?') && nxt.is_some() {
            let raw = text_or(&cx.ir, nxt.unwrap())?;
            if split_ws_count(&raw) <= 14 && rx::is_match(hx(88), strip(&raw))? {
                demote(cx, b)?;
                continue;
            }
        }
        if rx::is_search(hx(94), &t)? {
            demote(cx, b)?;
            continue;
        }
    }
    Ok(())
}

pub fn rule_hcompact(cx: &mut Cx, heads: &[NId]) -> R<()> {
    let mut stack: Vec<(i64, i64)> = vec![];
    for b in heads {
        let o = lvl(&cx.ir, *b)?;
        while !stack.is_empty() && stack[stack.len() - 1].0 >= o {
            stack.pop();
        }
        let n = if stack.is_empty() { o } else { lim().min(stack[stack.len() - 1].1 + 1) };
        stack.push((o, n));
        if n != o {
            set_lv(cx, *b, n)?;
        }
    }
    Ok(())
}

fn pos_map(allb: &[NId]) -> HashMap<NId, usize> {
    let mut m = HashMap::new();
    for (i, b) in allb.iter().enumerate() {
        m.insert(*b, i);
    }
    m
}
fn in_top(s: &str, top: &str) -> bool {
    match s.chars().next() {
        None => true,
        Some(c) => top.contains(c),
    }
}
fn first1(s: &str) -> String {
    s.chars().take(1).collect()
}
fn list_level(ir: &Ir, x: NId) -> R<i64> {
    let l = ir.req_node(x, LIST)?;
    ir.req_int(l, LEVEL)
}

pub fn rule_clausecirc(cx: &mut Cx, paras: &[NId], allb: &[NId]) -> R<()> {
    let pos = pos_map(allb);
    for b in paras {
        let b = *b;
        let i = match pos.get(&b) {
            Some(i) => *i,
            None => continue,
        };
        if !t_is(&cx.ir, b, "p")? || !is_head(&cx.ir, b) {
            continue;
        }
        let t = text_or(&cx.ir, b)?;
        let n = match circ_num(&t) {
            Some(n) if n >= 2 => n,
            _ => continue,
        };
        if circ_fam(&t) != Some(1) || t.trim_matches(crate::util::is_space).contains('\n') || circ_multi_n(&t) >= 2 {
            continue;
        }
        if !circ_sentform(cx, &t)? || circ_field(&t)? || !rx::is_search(hx(71), &t)? || !rx::is_search(hx(72), strip(&t))? {
            continue;
        }
        let mut found: Option<NId> = None;
        let lo = i.saturating_sub(12);
        for k in (lo..i).rev() {
            let x = allb[k];
            if !t_is(&cx.ir, x, "p")? {
                continue;
            }
            let xt = text_or(&cx.ir, x)?;
            if strip(&xt).is_empty() {
                continue;
            }
            if is_head(&cx.ir, x) {
                if circ_num(&xt).is_none() || circ_num(&xt) == Some(n - 1) {
                    break;
                }
                continue;
            }
            let mm = circ_multi_chars(&xt);
            if mm.iter().any(|c| circ_num_c(*c) == Some(n - 1)) {
                found = Some(x);
                break;
            }
        }
        let found = match found {
            Some(f) => f,
            None => continue,
        };
        make_para(&mut cx.ir, b);
        let lv = if has_list(&cx.ir, found) { list_level(&cx.ir, found)? } else { 0 };
        let l = new_list_dict(&mut cx.ir, lv, false);
        cx.ir.set(b, LIST, Val::Node(l));
    }
    Ok(())
}

pub fn rule_sumcirc(cx: &mut Cx, _paras: &[NId], allb: &[NId]) -> R<()> {
    const TOP: &str = "◈◇■□◆";
    let mut seen_title = false;
    let mut on: Option<i64> = None;
    for i in 0..allb.len() {
        let m = allb[i];
        if t_is(&cx.ir, m, "p")? && is_head(&cx.ir, m) && matches!(cx.ir.get(m, LEVEL), Some(Val::Int(1))) {
            if seen_title && cx.hc.on("itemrun")? {
                return Ok(());
            }
            seen_title = true;
            on = page_of(&cx.ir, m)?;
            continue;
        }
        if !t_is(&cx.ir, m, "p")? || strip(&text_or(&cx.ir, m)?).is_empty() {
            continue;
        }
        if seen_title {
            if let Some(o) = on {
                let p = match page_of(&cx.ir, m)? {
                    Some(p) if p != 0 => p,
                    _ => o,
                };
                if p > o && cx.hc.on("itemrun")? {
                    return Ok(());
                }
            }
        }
        let t = text_or(&cx.ir, m)?;
        let t = t.trim_start_matches(crate::util::is_space);
        if !(seen_title && in_top(t, TOP)) {
            if is_head(&cx.ir, m) || has_list(&cx.ir, m) {
                return Ok(());
            }
            continue;
        }
        for x in &allb[..i] {
            if t_is(&cx.ir, *x, "p")? && has_list(&cx.ir, *x) && in_top(text_or(&cx.ir, *x)?.trim_start_matches(crate::util::is_space), TOP) {
                return Ok(());
            }
        }
        let boxv = container_get(m);
        if !boxv.map(|v| v != 0).unwrap_or(false) {
            return Ok(());
        }
        let ml = left(&cx.ir, m)?;
        let mut run: Vec<NId> = vec![];
        let mut circ: Vec<NId> = vec![];
        for x in &allb[i + 1..] {
            let x = *x;
            if !t_is(&cx.ir, x, "p")? {
                break;
            }
            let xt = strip(&text_or(&cx.ir, x)?).to_string();
            if xt.is_empty() {
                continue;
            }
            if container_get(x) != boxv || left(&cx.ir, x)? < ml || in_top(&xt, TOP) {
                break;
            }
            run.push(x);
            if circ_any(&xt).is_some() && circ_multi_n(&xt) < 2 && !xt.contains('\n') {
                circ.push(x);
            }
        }
        if circ.len() < 2 {
            return Ok(());
        }
        if !has_list(&cx.ir, m) {
            let l = new_list_dict_noexp(&mut cx.ir, 0);
            cx.ir.set(m, LIST, Val::Node(l));
        }
        let ml_node = match cx.ir.get(m, LIST) {
            Some(Val::Node(l)) => *l,
            _ => return bail("list type"),
        };
        let base = cx.ir.int_or(ml_node, LEVEL, 0)?;
        let f0 = circ_fam(strip(&text_or(&cx.ir, circ[0])?));
        for x in &run {
            let x = *x;
            let xt = strip(&text_or(&cx.ir, x)?).to_string();
            let in_circ = circ.iter().any(|c| *c == x || cx.ir.eq(&Val::Node(*c), &Val::Node(x)));
            let lv;
            if in_circ && circ_fam(&xt) == f0 {
                lv = base + 1;
            } else if rx::is_match(hx(73), &xt)? {
                lv = base + 2;
                let old = cx.ir.req_str(x, TEXT)?.to_string();
                let nt = sub_all(hx(74), &old, "")?;
                cx.ir.set(x, TEXT, vstr(&nt));
            } else {
                lv = base + 2;
            }
            if is_head(&cx.ir, x) {
                make_para(&mut cx.ir, x);
            }
            let l = new_list_dict(&mut cx.ir, lv, true);
            cx.ir.set(x, LIST, Val::Node(l));
        }
        return Ok(());
    }
    Ok(())
}
fn new_list_dict_noexp(ir: &mut Ir, lv: i64) -> NId {
    new_list_dict(ir, lv, false)
}

fn parent_lv(ir: &Ir, allb: &[NId], i: usize) -> R<Option<i64>> {
    for x in allb[..i].iter().rev() {
        if t_is(ir, *x, "p")? && is_head(ir, *x) {
            return Ok(Some(lvl(ir, *x)?));
        }
    }
    Ok(None)
}
fn blank_plain(ir: &Ir, x: NId) -> R<bool> {
    Ok(strip(&text_or(ir, x)?).is_empty() && !has_list(ir, x))
}

pub fn rule_numrole(cx: &mut Cx, paras: &[NId], allb: &[NId], v2: bool, lead: bool) -> R<()> {
    let pos = pos_map(allb);
    let mut cs: Vec<NId> = vec![];
    for b in paras {
        if !pos.contains_key(b) {
            continue;
        }
        let t = text_or(&cx.ir, *b)?;
        if t_is(&cx.ir, *b, "p")? && role_eq(&cx.ir, *b, "paragraph") && !has_list(&cx.ir, *b) && rx::is_match(hx(75), &t)? && !strip(&t).contains('\n') {
            cs.push(*b);
        }
    }
    type Item = (NId, i64, String, usize, Option<i64>);
    let mut runs: Vec<Vec<Item>> = vec![];
    let mut cur: Vec<Item> = vec![];
    for b in &cs {
        let b = *b;
        let text = cx.ir.req_str(b, TEXT)?.to_string();
        let m = match_(hx(75), &text)?.ok_or_else(|| crate::util::Bail("numrole match".into()))?;
        let n = py_int(&m.group(1).unwrap_or_default())?.ok_or_else(|| crate::util::Bail("int".into()))?;
        let st = m.group(2).unwrap_or_default();
        let i = pos[&b];
        if !cur.is_empty() {
            let (_, pn, pst, pi, plv) = cur[cur.len() - 1].clone();
            let mut brk = st != pst || n != pn + 1;
            if !brk {
                for x in &allb[pi + 1..i] {
                    if t_is(&cx.ir, *x, "p")? && is_head(&cx.ir, *x) && (plv.is_none() || lvl(&cx.ir, *x)? <= plv.unwrap()) {
                        brk = true;
                        break;
                    }
                }
            }
            if brk {
                runs.push(std::mem::take(&mut cur));
            }
        }
        if cur.is_empty() {
            let pl = parent_lv(&cx.ir, allb, i)?;
            cur.push((b, n, st, i, pl));
        } else {
            let pl = cur[cur.len() - 1].4;
            cur.push((b, n, st, i, pl));
        }
    }
    if !cur.is_empty() {
        runs.push(cur);
    }
    let toc_ids: HashSet<NId> = if cx.hc.on("numrolelist")? {
        let tocline = cx.hc.on("tocline")?;
        let mut t = super::p1_guess::contents_ids(&cx.ir, allb, tocline)?;
        t.extend(allb.iter().copied().filter(|&b| cx.ir.gtruthy(b, sym("_tocl"))));
        t
    } else {
        HashSet::new()
    };
    for run in &runs {
        if run.len() < 2 {
            continue;
        }
        let sibs: HashSet<NId> = run.iter().map(|x| x.0).collect();
        let mut gov: Vec<bool> = vec![];
        if v2 {
            let mut lens: Vec<usize> = vec![];
            for x in run {
                let tx = cx.ir.req_str(x.0, TEXT)?.to_string();
                lens.push(clen(strip(&sub_all(hx(76), &tx, "")?)));
            }
            lens.sort();
            if lens[lens.len() / 2] > 70 || lens[lens.len() - 1] > 110 {
                continue;
            }
        }
        for (_b, _n, _st, i, plv) in run {
            let mut child = false;
            let mut first = true;
            for x in &allb[*i + 1..] {
                let x = *x;
                if t_is(&cx.ir, x, "break")? || (t_is(&cx.ir, x, "p")? && blank_plain(&cx.ir, x)?) {
                    continue;
                }
                if sibs.contains(&x) {
                    break;
                }
                if t_is(&cx.ir, x, "p")? && is_head(&cx.ir, x) && (plv.is_none() || lvl(&cx.ir, x)? <= plv.unwrap()) {
                    break;
                }
                if t_in(&cx.ir, &Val::Node(x), &["table", "figure"])? {
                    child = true;
                } else if t_is(&cx.ir, x, "p")? {
                    let xt = text_or(&cx.ir, x)?;
                    if rx::is_match(hx(77), &xt)? {
                        continue;
                    }
                    child = true;
                    if v2 && first && rx::is_match(hx(78), &xt)? {
                        child = false;
                        break;
                    }
                }
                first = false;
            }
            gov.push(child);
        }
        let body = &gov[..gov.len() - 1];
        let sumb = body.iter().filter(|x| **x).count() as f64;
        if body.is_empty() || sumb < 0.6 * body.len() as f64 {
            continue;
        }
        if cx.hc.on("numrolelist")? {
            if run.iter().any(|x| toc_ids.contains(&x.0)) {
                continue;
            }
            let r: Vec<(NId, usize)> = run.iter().map(|x| (x.0, x.3)).collect();
            if super::p1_title::short_sublist_run(cx, &r, allb, &sibs)? {
                continue;
            }
        }
        let mut toc = 0;
        for x in run {
            let tx = cx.ir.req_str(x.0, TEXT)?.to_string();
            if rx::is_search(hx(79), &tx)? {
                toc += 1;
            }
        }
        if toc * 2 >= run.len() {
            continue;
        }
        let mut ph: Option<NId> = None;
        for x in allb[..run[0].3].iter().rev() {
            if t_is(&cx.ir, *x, "p")? && is_head(&cx.ir, *x) {
                ph = Some(*x);
                break;
            }
        }
        if let Some(ph) = ph {
            let s = sub_all(hx(5), &text_or(&cx.ir, ph)?, "")?;
            if ["목차", "차례", "contents", "tableofcontents", "목록"].contains(&s.as_str()) {
                continue;
            }
        }
        let mut off = 0;
        if v2 && lead {
            let mut j = run[0].3 as i64 - 1;
            while (j >= 0 && t_is(&cx.ir, allb[j as usize], "break")?) || (j >= 0 && t_is(&cx.ir, allb[j as usize], "p")? && blank_plain(&cx.ir, allb[j as usize])?) {
                j -= 1;
            }
            let ld = if j >= 0 { Some(allb[j as usize]) } else { None };
            let lt: String = match ld {
                Some(l) if t_is(&cx.ir, l, "p")? => strip(&text_or(&cx.ir, l)?).to_string(),
                _ => String::new(),
            };
            if let Some(ld) = ld {
                if t_is(&cx.ir, ld, "p")?
                    && role_eq(&cx.ir, ld, "paragraph")
                    && !has_list(&cx.ir, ld)
                    && 0 < clen(&lt)
                    && clen(&lt) <= 20
                    && !lt.contains('\n')
                    && !rx::is_search(hx(80), &lt)?
                    && !rx::is_match(hx(81), &lt)?
                    && pos.contains_key(&ld)
                {
                    let plv0 = run[0].4;
                    let llv = 5.min(match plv0 {
                        Some(p) if p != 0 => p + 1,
                        _ => 2,
                    });
                    make_heading(&mut cx.ir, ld, llv);
                    hinfo_default(&mut cx.ir, ld, "numrole");
                    off = 1;
                }
            }
        }
        for (b, _n, _st, i, plv) in run {
            let base = match plv {
                Some(p) if *p != 0 => p + 1,
                _ => 2,
            };
            let lv = lim().min(lim().min(base) + off);
            make_heading(&mut cx.ir, *b, lv);
            hinfo_default(&mut cx.ir, *b, "numrole");
            let mut kids: Vec<NId> = vec![];
            for x in &allb[*i + 1..] {
                let x = *x;
                if sibs.contains(&x) {
                    break;
                }
                if t_is(&cx.ir, x, "p")? && is_head(&cx.ir, x) {
                    if plv.is_some() && lvl(&cx.ir, x)? <= plv.unwrap() + off {
                        break;
                    }
                    if cx.hc.on("numroleatt")? && matches!(cx.ir.get(x, HINFO), Some(Val::Node(h)) if matches!(cx.ir.get(*h, SRC), Some(Val::Str(v)) if &**v == "attach")) {
                        break;
                    }
                    kids.push(x);
                }
            }
            if !kids.is_empty() {
                let mut m = i64::MAX;
                for x in &kids {
                    m = m.min(lvl(&cx.ir, *x)?);
                }
                if m <= lv {
                    for x in &kids {
                        let v = lim().min(lvl(&cx.ir, *x)? + lv + 1 - m);
                        cx.ir.set(*x, LEVEL, Val::Int(v));
                    }
                }
            }
        }
    }
    Ok(())
}

pub fn rule_numrun(cx: &mut Cx, _paras: &[NId], allb: &[NId]) -> R<()> {
    let mut seq: Vec<NId> = vec![];
    for b in allb {
        if t_is(&cx.ir, *b, "p")? && !strip(&text_or(&cx.ir, *b)?).is_empty() {
            seq.push(*b);
        } else if !t_is(&cx.ir, *b, "p")? && !t_is(&cx.ir, *b, "break")? {
            seq.push(*b);
        }
    }
    let mut i = 0;
    while i < seq.len() {
        let mut run: Vec<NId> = vec![];
        let mut n0 = 0i64;
        let mut j = i;
        while j < seq.len() {
            let x = seq[j];
            if !t_is(&cx.ir, x, "p")? {
                break;
            }
            let t = text_or(&cx.ir, x)?;
            let m = match match_(hx(75), &t)? {
                Some(m) if !strip(&t).contains('\n') => m,
                _ => break,
            };
            let n = py_int(&m.group(1).unwrap_or_default())?.ok_or_else(|| crate::util::Bail("int".into()))?;
            if !run.is_empty() && n != n0 + 1 {
                break;
            }
            if run.is_empty() && n != 1 {
                break;
            }
            run.push(x);
            n0 = n;
            j += 1;
        }
        if run.len() >= 3 {
            let mut plain = false;
            let mut heads: Vec<NId> = vec![];
            for x in &run {
                if !is_head(&cx.ir, *x) && !has_list(&cx.ir, *x) {
                    plain = true;
                }
                if is_head(&cx.ir, *x) {
                    heads.push(*x);
                }
            }
            if plain && !heads.is_empty() {
                let mut all = true;
                for x in &heads {
                    let s = src_of_hinfo(&cx.ir, *x)?;
                    if !(s.is_none() || s.as_deref() == Some("style")) {
                        all = false;
                        break;
                    }
                }
                if all {
                    for x in &heads {
                        make_para(&mut cx.ir, *x);
                    }
                }
            }
        }
        i = j.max(i + 1);
    }
    Ok(())
}
fn src_of_hinfo(ir: &Ir, b: NId) -> R<Option<Rc<str>>> {
    src_of(ir, b)
}

pub fn rule_leafrun(cx: &mut Cx, allb: &[NId], minrun: usize) -> R<i64> {
    let mut seq: Vec<NId> = vec![];
    for b in allb {
        let isp = t_is(&cx.ir, *b, "p")?;
        if (isp && !strip(&text_or(&cx.ir, *b)?).is_empty()) || (!isp && !t_is(&cx.ir, *b, "break")?) {
            seq.push(*b);
        }
    }
    let (mut n, mut i) = (0i64, 0usize);
    let ish = |ir: &Ir, x: NId| -> R<bool> { Ok(t_is(ir, x, "p")? && is_head(ir, x)) };
    while i < seq.len() {
        let b = seq[i];
        if !ish(&cx.ir, b)? {
            i += 1;
            continue;
        }
        let l = lvl(&cx.ir, b)?;
        let mut j = i;
        while j + 1 < seq.len() && ish(&cx.ir, seq[j + 1])? && lvl(&cx.ir, seq[j + 1])? == l {
            j += 1;
        }
        let run: Vec<NId> = seq[i..=j].to_vec();
        let nxt = if j + 1 < seq.len() { Some(seq[j + 1]) } else { None };
        let mut ok = run.len() >= minrun
            && match nxt {
                None => true,
                Some(x) => ish(&cx.ir, x)? && lvl(&cx.ir, x)? < l,
            };
        if ok {
            for x in &run {
                let t = text_or(&cx.ir, *x)?;
                let ts = strip(&t);
                if !(clen(ts) <= 200 && !ts.contains('\n') && !cx.ir.gtruthy(*x, _PARENP) && src_of(&cx.ir, *x)?.as_deref() != Some("outline")) {
                    ok = false;
                    break;
                }
            }
        }
        if ok {
            let mut k = i as i64 - 1;
            while k >= 0 {
                let y = seq[k as usize];
                if ish(&cx.ir, y)? {
                    let yl = lvl(&cx.ir, y)?;
                    if yl < l {
                        break;
                    }
                    if yl == l {
                        ok = false;
                        break;
                    }
                }
                k -= 1;
            }
        }
        if ok {
            for x in &run {
                make_para(&mut cx.ir, *x);
                n += 1;
            }
        }
        i = j + 1;
    }
    Ok(n)
}

fn circ_h2(ir: &Ir, x: NId) -> R<bool> {
    let t = text_or(ir, x)?;
    Ok(circ_any(&t).is_some() && circ_multi_n(&t) < 2)
}

pub fn rule_circbox(cx: &mut Cx, paras: &[NId]) -> R<()> {
    let mut orig: HashMap<NId, i64> = HashMap::new();
    for x in paras {
        if is_head(&cx.ir, *x) {
            orig.insert(*x, lvl(&cx.ir, *x)?);
        }
    }
    let mut res: HashMap<NId, Option<NId>> = HashMap::new();
    let mut hit: Vec<(usize, NId, NId, i64)> = vec![];
    for (i, c) in paras.iter().enumerate() {
        let c = *c;
        if !(is_head(&cx.ir, c) && circ_h2(&cx.ir, c)?) {
            continue;
        }
        res.insert(c, None);
        let boxv = container_get(c);
        if !boxv.map(|v| v != 0).unwrap_or(false) {
            continue;
        }
        let mut bb: Option<NId> = None;
        for j in (0..i).rev() {
            let x = paras[j];
            if !is_head(&cx.ir, x) || orig[&x] > orig[&c] {
                continue;
            }
            if circ_h2(&cx.ir, x)? {
                bb = res.get(&x).copied().flatten();
            } else {
                bb = Some(x);
            }
            break;
        }
        let bn = match bb {
            Some(b) => b,
            None => continue,
        };
        let src = src_of(&cx.ir, bn)?;
        let sr = src.as_deref();
        let ok = matches!(sr, Some("bracket") | Some("box")) || (matches!(sr, Some("style") | Some("bold")) && rx::is_match(sx(5), &text_or(&cx.ir, bn)?)?);
        if !ok || container_get(bn) != boxv || lvl(&cx.ir, c)? > lvl(&cx.ir, bn)? {
            continue;
        }
        res.insert(c, Some(bn));
        hit.push((i, c, bn, boxv.unwrap()));
    }
    let mut cnt: HashMap<NId, usize> = HashMap::new();
    for h in &hit {
        *cnt.entry(h.2).or_insert(0) += 1;
    }
    for (i, c, bn, boxv) in hit {
        if cnt[&bn] < 2 {
            continue;
        }
        let old = lvl(&cx.ir, c)?;
        let lv = lim().min(lvl(&cx.ir, bn)? + 1);
        let d = lv - old;
        let mut sub: Vec<NId> = vec![];
        for j in i + 1..paras.len() {
            let x = paras[j];
            if is_head(&cx.ir, x) {
                if lvl(&cx.ir, x)? <= old || container_get(x) != Some(boxv) {
                    break;
                }
                sub.push(x);
            }
        }
        set_lv(cx, c, lv)?;
        for x in sub {
            let v = lim().min(lvl(&cx.ir, x)? + d);
            set_lv(cx, x, v)?;
        }
    }
    Ok(())
}

fn sz_f(ir: &Ir, x: NId) -> R<f64> {
    Ok(style_size(ir, x)?.unwrap_or(0.0))
}

pub fn rule_brkcirc(cx: &mut Cx, paras: &[NId], allb: &[NId]) -> R<()> {
    let pos = pos_map(allb);
    let sq = cx.hc.on("brkcirc2")?;
    let isbrk = |cx: &Cx, x: NId| -> R<bool> {
        let t = text_or(&cx.ir, x)?;
        if !rx::is_match(if sq { ex(19) } else { ex(20) }, &t)? {
            return Ok(false);
        }
        if sq && !rx::is_match(hx(82), &t)? {
            if rx::is_match(sx(114), &t)? || rx::is_match(hx(83), &t)? {
                return Ok(false);
            }
            let k = match pos.get(&x) {
                Some(k) => *k,
                None => return Ok(false),
            };
            if k > 0 && t_in(&cx.ir, &Val::Node(allb[k - 1]), &["table", "figure"])? {
                return Ok(false);
            }
        }
        Ok(true)
    };
    let heads = heads_of(&cx.ir, paras);
    let mut orig: HashMap<NId, i64> = HashMap::new();
    for x in &heads {
        orig.insert(*x, lvl(&cx.ir, *x)?);
    }
    let b3 = cx.hc.on("brkcirc3")?;
    let mut moved_b3: HashSet<NId> = HashSet::new();
    let mut hit: Vec<(usize, NId, NId)> = vec![];
    for (k, c) in heads.iter().enumerate() {
        let c = *c;
        if !circ_h2(&cx.ir, c)? || k == 0 {
            continue;
        }
        let bn = heads[k - 1];
        if circ_h2(&cx.ir, bn)? || !isbrk(cx, bn)? {
            continue;
        }
        if lvl(&cx.ir, bn)? > lvl(&cx.ir, c)? && !(b3 && sz_f(&cx.ir, bn)? >= sz_f(&cx.ir, c)? && sz_f(&cx.ir, c)? > 0.0) {
            continue;
        }
        if !pos.contains_key(&bn) || !pos.contains_key(&c) {
            continue;
        }
        let (pb, pc) = (pos[&bn], pos[&c]);
        let mut anyt = false;
        if pb + 1 < pc {
            for x in &allb[pb + 1..pc] {
                if t_in(&cx.ir, &Val::Node(*x), &["table", "figure"])? {
                    anyt = true;
                    break;
                }
            }
        }
        if anyt {
            continue;
        }
        hit.push((k, c, bn));
    }
    for (k, c, bn) in hit {
        let bhigher = lvl(&cx.ir, bn)? > lvl(&cx.ir, c)?;
        if b3 && bhigher {
            let mut j = k as i64 - 2;
            while j >= 0 && orig[&heads[j as usize]] > orig[&c] {
                j -= 1;
            }
            if j >= 0 && circ_h2(&cx.ir, heads[j as usize])? && orig[&heads[j as usize]] == orig[&c] && !moved_b3.contains(&heads[j as usize]) {
                continue;
            }
        }
        let mut run = vec![c];
        let b3small = b3 && bhigher;
        let bsz = sz_f(&cx.ir, bn)?;
        let nn = !b3small && cx.hc.on("nextnumber")?;
        let deepest = orig[&c];
        let brk = |cx: &Cx, x: NId| -> R<bool> {
            if b3small {
                Ok(isbrk(cx, x)? && sz_f(&cx.ir, x)? >= bsz - 0.5)
            } else if nn {
                Ok(isbrk(cx, x)? && orig[&x] <= deepest)
            } else {
                isbrk(cx, x)
            }
        };
        for x in &heads[k + 1..] {
            let x = *x;
            if brk(cx, x)? {
                break;
            }
            if circ_h2(&cx.ir, x)? && orig[&x] == orig[&c] {
                run.push(x);
            } else if orig[&x] <= orig[&c] {
                break;
            }
        }
        if run.len() < 2 {
            continue;
        }
        let old = lvl(&cx.ir, c)?;
        let lv = lim().min(lvl(&cx.ir, bn)? + 1);
        let d = lv - old;
        for x in &heads[k..] {
            let x = *x;
            if orig[&x] < old || (x != c && orig[&x] == old && !circ_h2(&cx.ir, x)?) || (x != c && brk(cx, x)?) {
                break;
            }
            set_lv(cx, x, lim().min(orig[&x] + d))?;
            moved_b3.insert(x);
        }
    }
    Ok(())
}

pub fn rule_angchild(cx: &mut Cx, paras: &[NId]) -> R<()> {
    let ang = |ir: &Ir, x: NId| -> R<bool> { rx::is_match(sx(4), &text_or(ir, x)?) };
    let plain = |ir: &Ir, x: NId| -> R<bool> {
        let t = text_or(ir, x)?;
        Ok(rx::is_match(ex(21), t.trim_start_matches(crate::util::is_space))? && !ang(ir, x)?)
    };
    let hs = heads_of(&cx.ir, paras);
    let mut orig: HashMap<NId, i64> = HashMap::new();
    for x in &hs {
        orig.insert(*x, lvl(&cx.ir, *x)?);
    }
    let mut run: Option<(i64, i64)> = None;
    for (k, h) in hs.iter().enumerate() {
        let h = *h;
        if !ang(&cx.ir, h)? {
            if let Some(r) = run {
                if orig[&h] <= r.0 {
                    run = None;
                }
            }
            continue;
        }
        let new;
        if run.is_some() && orig[&h] == run.unwrap().0 {
            new = run.unwrap().1;
        } else if k > 0 && plain(&cx.ir, hs[k - 1])? && orig[&hs[k - 1]] == orig[&h] {
            new = lim().min(lvl(&cx.ir, h)? + 1);
            run = Some((orig[&h], new));
        } else {
            run = None;
            continue;
        }
        let d = new - orig[&h];
        let old = orig[&h];
        set_lv(cx, h, new)?;
        for x in &hs[k + 1..] {
            if orig[x] <= old {
                break;
            }
            set_lv(cx, *x, lim().min(orig[x] + d))?;
        }
    }
    Ok(())
}

fn page_of(ir: &Ir, b: NId) -> R<Option<i64>> {
    match ir.get(b, crate::tir::sym::sym("page")) {
        None | Some(Val::None) => Ok(None),
        Some(Val::Int(p)) => Ok(Some(*p)),
        _ => bail("page type"),
    }
}

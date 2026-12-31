// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use crate::headtree::{is_head, set, tr, tx, Ctx};
use crate::tir::p1_decl::family;
use crate::tir::p1_guess::px;
use crate::tir::p1_pats as P;
use crate::tir::rx;
use crate::util::{strip, Bail, R};
use crate::val::{s, V};
use std::collections::{HashMap, HashSet};

fn id(v: &V) -> usize {
    crate::headtree::id(v)
}
fn lv(b: &V) -> R<i64> {
    match b.get("level") {
        Some(V::Int(i)) => Ok(i),
        _ => Err(Bail("level type".into())),
    }
}
fn authlv(b: &V) -> R<i64> {
    match b.get("_authlv") {
        Some(V::Int(i)) => Ok(i),
        _ => Err(Bail("_authlv type".into())),
    }
}
fn num(v: Option<V>, d: f64) -> R<f64> {
    match v {
        None => Ok(d),
        Some(V::Int(i)) => Ok(if i == 0 { d } else { i as f64 }),
        Some(V::Float(f)) => Ok(if f == 0.0 { d } else { f }),
        Some(V::None) => Ok(d),
        _ => Err(Bail("size type".into())),
    }
}
type Look = (i64, bool, bool, bool);
fn look(b: &V, body: f64) -> R<Look> {
    let st = b.get("style").filter(|v| v.truthy());
    let sz = num(st.as_ref().and_then(|x| x.get("size")), body)?;
    let f = |k: &str| st.as_ref().map_or(false, |x| tr(x, k));
    Ok(((sz * 2.0).round_ties_even() as i64, f("bold"), f("italic"), f("underline")))
}
fn lsz(l: Look) -> f64 {
    l.0 as f64 / 2.0
}
fn align(b: &V) -> char {
    let a = b.get("pinfo").filter(|v| v.truthy()).and_then(|p| p.get("align"));
    match a {
        Some(V::Str(s)) => match &*s {
            "CENTER" => 'C',
            "RIGHT" | "END" => 'R',
            _ => 'L',
        },
        _ => 'L',
    }
}
fn stronger(a: Look, b: Look) -> bool {
    if (lsz(a) - lsz(b)).abs() >= 0.6 {
        return a.0 > b.0;
    }
    if a.1 != b.1 {
        return a.1;
    }
    a.2 != b.2 && b.2
}
fn caps(t: &str) -> R<bool> {
    Ok(t.to_uppercase() == t && rx::findall_count(px(P::NOTNUMALPHA), t)? >= 4 && !rx::is_search(px(P::DP_CJK), t)?)
}
fn sub(i: usize, t: &str, repl: &str) -> R<String> {
    crate::tir::ext_f2b::sub_const(px(i), t, repl)
}
fn norm(t: &str) -> R<String> {
    let u = sub(P::DP_MARK, strip(t), "")?;
    crate::tir::ext_f2b::py_lower(&u.chars().filter(|&c| crate::unitab2::is_w(c)).collect::<String>())
}
fn text(b: &V) -> String {
    tx(b).to_string()
}
fn tcl_head(b: &V) -> R<bool> {
    rx::is_match(px(P::TCL_HEAD), &text(b))
}

fn levels(c: &mut Ctx, heads: &[V], body: f64, limit: i64) -> R<()> {
    let fam = |b: &V| -> R<Option<(&'static str, String)>> { family(&text(b)) };
    let mut of: HashMap<Look, Vec<(i64, bool, char, Option<(&'static str, String)>)>> = HashMap::new();
    let mut fams: HashMap<Look, Vec<bool>> = HashMap::new();
    for b in heads {
        if tr(b, "_authlv") {
            let k = look(b, body)?;
            of.entry(k).or_default().push((lv(b)?, caps(&text(b))?, align(b), fam(b)?));
            fams.entry(k).or_default().push(fam(b)?.is_some());
        }
    }
    let numbered: HashMap<Look, bool> = fams.iter().map(|(k, v)| (*k, v.len() >= 3 && v.iter().filter(|x| **x).count() as f64 >= 0.8 * v.len() as f64)).collect();
    let mut top = 1;
    let mut first_top = None;
    for b in heads {
        if tr(b, "_authlv") {
            let l = lv(b)?;
            first_top = Some(first_top.map_or(l, |x: i64| x.min(l)));
        }
    }
    if let Some(t) = first_top {
        top = t;
    }
    let heads: Vec<V> = heads.iter().filter(|b| tr(b, "_authlv") || !tr(b, "is_title")).cloned().collect();
    let mut path: Vec<(i64, Look)> = vec![];
    let mut near: HashMap<(Look, bool, char), i64> = HashMap::new();
    let mut number: HashMap<Look, i64> = HashMap::new();
    for b in &heads {
        let k = look(b, body)?;
        if tr(b, "_authlv") {
            near.insert((k, caps(&text(b))?, align(b)), lv(b)?);
            if fam(b)?.is_some() {
                number.insert(k, lv(b)?);
            }
        }
        if tr(b, "_peer") && !tr(b, "_authlv") && !tr(b, "_titled") {
            let floor = path.iter().rev().find(|p| stronger(p.1, k)).map_or(top, |p| p.0 + 1);
            let mut n_lv;
            let fb = fam(b)?;
            if numbered.get(&k).copied().unwrap_or(false) && number.contains_key(&k) && fb.is_none() {
                n_lv = number[&k] + 1;
            } else if let Some(o) = of.get(&k) {
                let (cb, ab) = (caps(&text(b))?, align(b));
                let fit = |c: bool, a: char| 2 * (c == cb) as i64 + (a == ab) as i64;
                let best = o.iter().map(|x| fit(x.1, x.2)).max().unwrap();
                let like: HashSet<(bool, char)> = o.iter().filter(|x| fit(x.1, x.2) == best).map(|x| (x.1, x.2)).collect();
                let mut n: Vec<(i64, usize)> = vec![];
                for x in o.iter().filter(|x| like.contains(&(x.1, x.2))) {
                    match n.iter_mut().find(|e| e.0 == x.0) {
                        Some(e) => e.1 += 1,
                        None => n.push((x.0, 1)),
                    }
                }
                let last = like.iter().map(|&(c, a)| near.get(&(k, c, a)).copied().unwrap_or(0)).max().unwrap_or(0);
                let deep: Vec<i64> = n.iter().map(|x| x.0).filter(|&x| x >= floor).collect();
                let kinds: HashSet<Option<(&'static str, String)>> = o.iter().filter(|x| like.contains(&(x.1, x.2))).map(|x| x.3.clone()).collect();
                if last < floor && deep.is_empty() && kinds.len() == 1 && !kinds.contains(&None) && !kinds.contains(&fb) {
                    n_lv = floor;
                } else if last >= floor {
                    n_lv = last;
                } else {
                    let pool: Vec<i64> = if deep.is_empty() { n.iter().map(|x| x.0).collect() } else { deep };
                    let count = |x: i64| n.iter().find(|e| e.0 == x).map_or(0, |e| e.1);
                    n_lv = pool.into_iter().max_by_key(|&x| (count(x), -x)).ok_or_else(|| Bail("empty max".into()))?;
                }
            } else {
                n_lv = floor;
            }
            n_lv = n_lv.min(limit);
            if lv(b)? != n_lv {
                b.set("level", V::Int(n_lv));
            }
        }
        let l = lv(b)?;
        while path.last().map_or(false, |p| p.0 >= l) {
            path.pop();
        }
        path.push((l, k));
    }
    let mut most = 0.0f64;
    for b in &heads {
        if tr(b, "_authlv") && lv(b)? == top {
            most = most.max(lsz(look(b, body)?));
        }
    }
    let mut big = HashSet::new();
    for b in &heads {
        if tr(b, "_peer") && !tr(b, "_authlv") && most != 0.0 && lsz(look(b, body)?) >= 1.12 * most {
            big.insert(id(b));
        }
    }
    let mut first = heads.len();
    for (i, b) in heads.iter().enumerate() {
        if tr(b, "_authlv") && lv(b)? == top {
            first = i;
            break;
        }
    }
    if big.len() > 1 && !heads[first..].iter().any(|b| big.contains(&id(b))) {
        big.clear();
    }
    let (mut seen, mut down) = (false, false);
    if !big.is_empty() {
        for b in &heads {
            if big.contains(&id(b)) {
                seen = true;
                down = false;
            } else if seen {
                down = down || lv(b)? <= top;
                if down {
                    let n = (lv(b)? + 1).min(limit);
                    b.set("level", V::Int(n));
                }
            }
        }
    }
    let _ = c;
    Ok(())
}
fn contents(paras: &[V], heads: &[V]) -> R<HashSet<usize>> {
    let mut names = HashSet::new();
    for b in heads {
        names.insert(norm(&text(b))?);
    }
    let txts: Vec<V> = paras.iter().filter(|b| !strip(&text(b)).is_empty()).cloned().collect();
    let at: HashMap<usize, usize> = txts.iter().enumerate().map(|(i, b)| (id(b), i)).collect();
    let mut out = HashSet::new();
    for h in heads {
        if !tcl_head(h)? {
            continue;
        }
        let Some(&i) = at.get(&id(h)) else { continue };
        let Some(nx) = txts.get(i + 1) else { continue };
        let page = |b: &V| match b.get("page") {
            Some(V::Int(i)) => Some(i),
            _ => None,
        };
        if page(nx) != page(h) || matches!(nx.get("role"), Some(V::Str(ref r)) if &**r == "heading") {
            continue;
        }
        let t = sub(P::DP_MARK, strip(&text(nx)), "")?;
        let m = rx::fullmatch(px(P::DP_PAGE_END), &t)?;
        let hit = match &m {
            Some(m) => names.contains(&norm(&m.group(1).unwrap_or_default())?),
            None => false,
        };
        if tr(nx, "_tocl") || names.contains(&norm(&t)?) || hit {
            out.insert(id(h));
        }
    }
    Ok(out)
}
fn again(b: &V, lines: &[V]) -> R<bool> {
    let t = norm(&text(b))?;
    let mut names = vec![];
    for x in lines {
        names.push(norm(&text(x))?);
    }
    let whole = names.concat();
    let n = t.chars().count();
    Ok(n >= 4 && whole.contains(&t) && (names.contains(&t) || n as f64 >= (15.0f64).min(0.6 * whole.chars().count() as f64)))
}
fn title_over(paras: &[V], heads: &[V], body: f64, cont: &HashSet<usize>) -> R<Option<Vec<V>>> {
    if heads.len() < 3 {
        return Ok(None);
    }
    let pos: HashMap<usize, usize> = paras.iter().enumerate().map(|(i, b)| (id(b), i)).collect();
    let mut start = paras.len();
    for (i, b) in paras.iter().enumerate() {
        let t = text(b);
        if t.chars().count() >= if rx::is_search(px(P::DP_SENT), &t)? { 60 } else { 150 } {
            start = i;
            break;
        }
    }
    let p = |b: &V| pos.get(&id(b)).copied().ok_or_else(|| Bail("KeyError pos".into()));
    let run = |k: usize| -> R<Vec<V>> {
        let mut r = vec![heads[k].clone()];
        for b in &heads[k + 1..] {
            let last = r.last().unwrap().clone();
            let (a, z) = (p(&last)? + 1, p(b)?);
            let between = a < z && paras[a..z].iter().any(|x| !strip(&text(x)).is_empty());
            if between || look(b, body)? != look(&last, body)? || align(b) != align(&last) || rx::is_search(px(P::DP_MARK), &text(b))? || caps(&text(b))? != caps(&text(&last))? {
                break;
            }
            r.push(b.clone());
        }
        Ok(r)
    };
    let mut sizes = vec![];
    for b in heads {
        sizes.push(look(b, body)?.0);
    }
    let mx = *sizes.iter().max().unwrap();
    let k = sizes.iter().position(|&x| x == mx).unwrap();
    let r = run(k)?;
    let rest: Vec<i64> = heads.iter().zip(&sizes).filter(|(b, _)| !r.iter().any(|x| id(x) == id(b))).map(|(_, &s)| s).collect();
    if !rest.is_empty() && mx as f64 / 2.0 >= 1.12 * (*rest.iter().max().unwrap() as f64 / 2.0) && p(&heads[k])? <= start && !cont.contains(&id(r.last().unwrap())) {
        return Ok(Some(r));
    }
    let h = heads[0].clone();
    let r = run(0)?;
    let mut after = vec![];
    for b in &heads[r.len()..] {
        if !again(b, &r)? {
            after.push(b.clone());
        }
    }
    let mut top = 9;
    for (i, b) in after.iter().enumerate() {
        let l = lv(b)?;
        top = if i == 0 { l } else { top.min(l) };
    }
    if lv(&h)? < top || p(&h)? > start || cont.contains(&id(r.last().unwrap())) {
        return Ok(None);
    }
    let mut tops = vec![];
    for b in &after {
        if lv(b)? == top {
            tops.push(b.clone());
        }
    }
    let mut best: Option<Look> = None;
    for b in &tops {
        let f = look(b, body)?;
        if best.map_or(true, |x| (f.0, f.1, !f.2) > (x.0, x.1, !x.2)) {
            best = Some(f);
        }
    }
    let best = best.ok_or_else(|| Bail("empty max".into()))?;
    if stronger(best, look(&h, body)?) {
        return Ok(None);
    }
    let face = |b: &V| -> R<(Look, char, bool)> { Ok((look(b, body)?, align(b), caps(&text(b))?)) };
    if tr(&h, "_peer") && !tr(&h, "_authlv") {
        let mut same = false;
        for b in &after {
            if tr(b, "_authlv") && face(b)? == face(&h)? {
                same = true;
                break;
            }
        }
        if !same {
            return Ok(Some(r));
        }
    }
    if caps(&text(&h))? {
        let mut any = false;
        for b in &tops {
            if caps(&text(b))? {
                any = true;
                break;
            }
        }
        if !any {
            return Ok(Some(r));
        }
    }
    Ok(None)
}
fn order_top(c: &mut Ctx, paras: &[V], heads: &[V], body: f64, limit: i64) -> R<()> {
    let cont = contents(paras, heads)?;
    for (i, b) in heads.iter().enumerate() {
        if !cont.contains(&id(b)) {
            continue;
        }
        let mut nx = None;
        for x in &heads[i + 1..] {
            if !tcl_head(x)? {
                nx = Some(x.clone());
                break;
            }
        }
        if let Some(nx) = nx {
            let l = lv(&nx)?;
            set(c, b, l, "s-decltop");
        }
    }
    let lines = match heads.iter().find(|b| tr(b, "is_title") || tr(b, "_titled")) {
        Some(t) => {
            if tr(t, "_authlv") {
                return Ok(());
            }
            vec![t.clone()]
        }
        None => match title_over(paras, heads, body, &cont)? {
            Some(l) => l,
            None => return Ok(()),
        },
    };
    let a = heads.iter().position(|b| id(b) == id(&lines[0])).ok_or_else(|| Bail("title index".into()))?;
    for b in &heads[..a] {
        let l = lv(b)?.min(2);
        set(c, b, l, "s-decltop");
    }
    for b in &lines {
        set(c, b, 1, "s-decltop");
    }
    let mut rest = vec![];
    for b in &heads[(a + lines.len()).min(heads.len())..] {
        if !again(b, &lines)? {
            rest.push(b.clone());
        }
    }
    let mut first = rest.len();
    for (i, b) in rest.iter().enumerate() {
        if lv(b)? <= 1 {
            first = i;
            break;
        }
    }
    for b in &rest[first..] {
        let l = (lv(b)? + 1).min(limit);
        set(c, b, l, "s-decltop");
    }
    Ok(())
}
pub fn rule_declared(c: &mut Ctx, paras: &[V], fmt: &str) -> R<()> {
    if !paras.iter().any(|b| tr(b, "_decl")) {
        return Ok(());
    }
    let limit = crate::tir::f5c_base::lim();
    let decl = c.h("decl");
    if decl {
        let maxlen = if c.h("declall") { 300 } else { 150 };
        for b in paras {
            let role = match b.get("role") {
                None => true,
                Some(V::Str(r)) => &*r == "paragraph",
                _ => false,
            };
            if role && tr(b, "_authlv") && tr(b, "hinfo") && !tr(b, "_parenp") && !tr(b, "in_cell") && !tr(b, "list") {
                let t = text(b);
                let t = strip(&t);
                let n = t.chars().count();
                if 0 < n && n <= maxlen && !t.contains('\n') {
                    let l = authlv(b)?.min(limit);
                    set(c, b, l, "s-declared-keep");
                }
            }
        }
    }
    let declared: Vec<V> = paras.iter().filter(|b| tr(b, "_authlv") && is_head(b) && !strip(&text(b)).is_empty() && !tr(b, "in_cell")).cloned().collect();
    if declared.len() < 2 {
        return Ok(());
    }
    for b in paras {
        if is_head(b) && !tr(b, "_authlv") && !tr(b, "is_title") && !tr(b, "_peer") && decl {
            set(c, b, 0, "s-declared");
            b.set("_parenp", V::Bool(true));
        }
    }
    if c.h("decllit") {
        for b in &declared {
            if is_head(b) {
                let l = authlv(b)?.min(limit);
                set(c, b, l, "s-declared-level");
            }
        }
        let heads = || paras.iter().filter(|b| is_head(b)).cloned().collect::<Vec<V>>();
        if paras.iter().any(|b| tr(b, "_peer")) {
            levels(c, &heads(), 10.0, limit)?;
        }
        if matches!(fmt, "docx" | "doc" | "rtf" | "odt") && c.h("decltop") {
            return order_top(c, paras, &heads(), 10.0, limit);
        }
        let t = paras.iter().position(|b| is_head(b) && tr(b, "is_title"));
        if let Some(t) = t {
            if !tr(&paras[t], "_authlv") && c.h("decltitover") {
                let mut min = i64::MAX;
                for b in &declared {
                    min = min.min(authlv(b)?);
                }
                if min == 1 {
                    for b in &paras[t + 1..] {
                        if is_head(b) {
                            let l = (lv(b)? + 1).min(limit);
                            set(c, b, l, "s-decltitover");
                        }
                    }
                }
            }
        }
    }
    let _ = s;
    Ok(())
}

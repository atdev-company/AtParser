// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use super::p1_look::{caps, look};
use crate::headtree::{set, tr, tx, Ctx};
use crate::tir::p1_decl::{family, title_words};
use crate::tir::p1_guess::{contents_core, px};
use crate::tir::p1_pats as P;
use crate::tir::rx::{self, Rx};
use crate::tir::rxdata::structure as S;
use crate::util::{is_space, strip, Bail, R};
use crate::val::{s as vs, V};
use std::collections::{HashMap, HashSet};

fn id(v: &V) -> usize {
    crate::headtree::id(v)
}
fn text(b: &V) -> String {
    match b.get("text") {
        Some(V::Str(_)) => tx(b).to_string(),
        _ => String::new(),
    }
}
fn st(v: Option<V>) -> String {
    match v {
        Some(V::Str(t)) => t.to_string(),
        _ => String::new(),
    }
}
fn bt(b: &V) -> String {
    st(b.get("t"))
}
fn role(b: &V) -> String {
    st(b.get("role"))
}
fn role_in(b: &V, ok: &[&str]) -> bool {
    match b.get("role") {
        None => ok.contains(&"paragraph"),
        Some(V::Str(r)) => ok.contains(&&*r),
        _ => false,
    }
}
fn num(v: Option<V>) -> f64 {
    match v {
        Some(V::Int(i)) => i as f64,
        Some(V::Float(f)) => f,
        _ => 0.0,
    }
}
fn level(b: &V) -> i64 {
    num(b.get("level")) as i64
}
fn head(b: &V) -> bool {
    role(b) == "heading" && tr(b, "level")
}
fn clen(t: &str) -> usize {
    t.chars().count()
}
fn is(p: usize, t: &str) -> R<bool> {
    rx::is_match(px(p), t)
}
fn has(p: usize, t: &str) -> R<bool> {
    rx::is_search(px(p), t)
}
fn full(p: usize, t: &str) -> R<bool> {
    rx::is_full(px(p), t)
}
fn at_start(p: usize, n: usize, t: &str) -> R<Option<Vec<String>>> {
    Ok(match rx::match_at_start(px(p), t)? {
        Some(m) => Some((0..=n).map(|i| m.group(i).map(|g| g.to_string()).unwrap_or_default()).collect()),
        None => None,
    })
}
fn unref(t: &str) -> R<String> {
    crate::tir::ext_f2b::sub_const(px(P::LR_REF), t, "")
}
fn bold_style(b: &V) -> bool {
    b.get("style").map_or(false, |x| x.get("bold").map_or(false, |v| v.truthy()))
}
fn to_head(b: &V, lv: i64) {
    b.set("role", vs("heading"));
    b.set("level", V::Int(lv));
}
fn to_par(b: &V) {
    b.set("role", vs("paragraph"));
    b.pop("level");
}

pub fn dates(c: &mut Ctx, blocks: &[V]) -> R<()> {
    for (i, b) in blocks.iter().enumerate() {
        if bt(b) != "p" || role(b) != "heading" || !tr(b, "level") || tr(b, "_authlv") || !full(P::LT2_DATE, strip(&text(b)))? {
            continue;
        }
        let nx = blocks[i + 1..].iter().find(|x| bt(x) != "p" || !strip(&text(x)).is_empty());
        if nx.map_or(true, |x| tr(x, "pbrk") || bt(x) == "figure" || role(x) == "heading") {
            c.fire("s-dateline", &text(b));
            to_par(b);
        }
    }
    Ok(())
}
pub fn fields(c: &mut Ctx, heads: &[V]) -> R<()> {
    let mut at: Vec<(String, Vec<V>)> = vec![];
    for b in heads {
        let Some(m) = at_start(P::LT2_LABELLED, 1, &text(b))? else { continue };
        let last = match rx::search(px(P::LT2_NONWORD), &m[1])? {
            None => clen(&m[1]),
            Some(_) => clen(m[1].rsplit(|ch: char| !(crate::unitab2::is_w(ch) && ch != '_')).next().unwrap_or("")),
        };
        if !tr(b, "_authlv") && last >= 2 && !has(P::LT2_ROMANEND, &m[1])? {
            let k = crate::tir::ext_f2b::py_lower(&m[1])?;
            match at.iter_mut().find(|e| e.0 == k) {
                Some(e) => e.1.push(b.clone()),
                None => at.push((k, vec![b.clone()])),
            }
        }
    }
    for (_, bs) in &at {
        if bs.len() >= 3 {
            for b in bs {
                c.fire("s-fieldrun", &text(b));
                to_par(b);
            }
        }
    }
    Ok(())
}

pub fn tocline(c: &mut Ctx, paras: &[V]) {
    for b in paras {
        if tr(b, "_tocl") && head(b) {
            set(c, b, 0, "s-tocline");
        }
    }
}
fn bold_title(b: &V) -> R<bool> {
    let t = text(b);
    let t = strip(&t);
    Ok(bold_style(b) && clen(t) <= 80 && !t.contains('\n') && !has(P::LT2_TITLEEND, t)?)
}
fn let_next(a: &str, b: &str) -> bool {
    const KO: &str = "\u{ac00}\u{b098}\u{b2e4}\u{b77c}\u{b9c8}\u{bc14}\u{c0ac}\u{c544}\u{c790}\u{cc28}\u{ce74}\u{d0c0}\u{d30c}\u{d558}";
    const ROMAN: [&str; 20] = ["i", "ii", "iii", "iv", "v", "vi", "vii", "viii", "ix", "x", "xi", "xii", "xiii", "xiv", "xv", "xvi", "xvii", "xviii", "xix", "xx"];
    let one = |x: &str| if x.chars().count() == 1 { x.chars().next() } else { None };
    if let (Some(x), Some(y)) = (one(a), one(b)) {
        let k: Vec<char> = KO.chars().collect();
        if let (Some(i), Some(j)) = (k.iter().position(|&c| c == x), k.iter().position(|&c| c == y)) {
            return j == i + 1;
        }
        if x.is_ascii() && y.is_ascii() && y as u32 == x as u32 + 1 {
            return true;
        }
    }
    matches!((ROMAN.iter().position(|&r| r == a), ROMAN.iter().position(|&r| r == b)), (Some(i), Some(j)) if j == i + 1)
}
type Mark = (String, char, String);
fn follows(a: &Mark, b: &Mark) -> R<bool> {
    if a.0 != b.0 || a.1 != b.1 {
        return Ok(false);
    }
    Ok(if a.1 == '0' {
        let p = |x: &str| x.parse::<i64>().map_err(|_| Bail("series number".into()));
        p(&b.2)? == p(&a.2)? + 1
    } else {
        let_next(&a.2.to_lowercase(), &b.2.to_lowercase())
    })
}
pub fn series(c: &mut Ctx, paras: &[V]) -> R<()> {
    let paras: Vec<V> = paras.iter().filter(|b| !tr(b, "in_cell")).cloned().collect();
    if !paras.iter().any(head) {
        return Ok(());
    }
    let mut ms: Vec<Option<Mark>> = vec![];
    for b in &paras {
        ms.push(at_start(P::LT2_SERIES, 3, strip(&text(b)))?.map(|m| {
            let n = m[2].clone();
            let digit = !n.is_empty() && n.chars().all(crate::pyuni::isdigit::<char>);
            let upper = n.chars().any(|c| crate::pyuni::isupper(c)) && !n.chars().any(|c| crate::pyuni::islower(c));
            (format!("{}{}", m[1], m[3]), if digit { '0' } else if upper { 'A' } else { 'a' }, n)
        }));
    }
    for i in 0..paras.len() {
        let b = &paras[i];
        let Some(m) = ms[i].clone() else { continue };
        let li = b.get("list").unwrap_or(V::None);
        let para = match b.get("role") {
            None => true,
            Some(V::Str(r)) => &*r == "paragraph",
            _ => false,
        };
        if head(b) || tr(b, "_tocl") || !li.get("explicit").map_or(false, |v| v.truthy()) || !li.get("ordered").map_or(false, |v| v.truthy()) || !para || !bold_title(b)? {
            continue;
        }
        let mut near: Vec<(Option<usize>, i64)> = vec![];
        for back in [true, false] {
            let ks: Vec<usize> = if back { (0..i).rev().collect() } else { (i + 1..paras.len()).collect() };
            let (mut top, mut j) = (9i64, None);
            for k in ks {
                if let Some(mk) = &ms[k] {
                    if if k < i { follows(mk, &m)? } else { follows(&m, mk)? } {
                        j = Some(k);
                        break;
                    }
                    if mk.0 == m.0 && mk.1 == m.1 && mk.2 == m.2 {
                        break;
                    }
                }
                if head(&paras[k]) {
                    top = top.min(level(&paras[k]));
                }
            }
            near.push((j, top));
        }
        let low = m.2.to_lowercase();
        let (j, top) = if near[0].0.is_some() || !["1", "a", "i", "\u{ac00}"].contains(&low.as_str()) { near[0] } else { near[1] };
        match j {
            Some(j) if head(&paras[j]) && !(j > i && top < level(&paras[j])) => {
                b.pop("list");
                to_head(b, level(&paras[j]));
                c.fire("s-series", &text(b));
            }
            _ => {
                if !near.iter().any(|(k, _)| k.map_or(false, |k| paras[k].get("list").map_or(false, |v| v.truthy()))) {
                    b.set("_notitem", V::Bool(true));
                }
            }
        }
    }
    Ok(())
}

fn contents_ids(seq: &[V], tocline: bool) -> R<HashSet<usize>> {
    let texts: Vec<Option<String>> = seq.iter().map(|b| if bt(b) == "p" { Some(strip(&text(b)).to_string()) } else { None }).collect();
    let items: Vec<(usize, Option<&str>, bool)> = seq.iter().zip(&texts).map(|(b, t)| (id(b), t.as_deref(), bt(b) == "break")).collect();
    contents_core(&items, tocline)
}
type Fam = Option<(&'static str, String)>;
type Kind = ((i64, bool, bool, bool), bool, Fam, Option<bool>);
fn lsize(k: &(i64, bool, bool, bool)) -> f64 {
    k.0 as f64 / 2.0
}
fn bare(t: &str) -> R<String> {
    let u = unref(t)?;
    crate::tir::ext_f2b::py_lower(&u.chars().filter(|&c| crate::unitab2::is_w(c) && c != '_').collect::<String>())
}
fn kind(b: &V, body: f64) -> R<Option<Kind>> {
    let t = unref(&text(b))?;
    let t = strip(&t).to_string();
    let f = family(&t)?;
    let Some(f) = f else { return Ok(None) };
    if f.0 == "g" || tr(b, "_drawn") || !title_words(&t, false)? && !is(P::LT2_SIBLABEL, &t)? {
        return Ok(None);
    }
    let dot = if f.0 == "dec" {
        at_start(P::LT2_DEC, 0, &t)?.map(|m| strip(&m[0]).trim_end_matches([')', ']']).ends_with('.'))
    } else {
        None
    };
    Ok(Some((look(b, body)?, caps(&text(b))?, Some((f.0, f.1.to_string())), dot)))
}

pub fn siblings(c: &mut Ctx, paras: &[V], body: f64, body_bold: bool) -> R<()> {
    let paras: Vec<V> = paras.iter().filter(|b| !strip(&text(b)).is_empty() && role_in(b, &["paragraph", "heading"]) && !tr(b, "in_cell")).cloned().collect();
    let mut group: Vec<(Kind, Vec<usize>)> = vec![];
    for (n, b) in paras.iter().enumerate() {
        if let Some(k) = kind(b, body)? {
            if k.0 .1 && !body_bold || lsize(&k.0) >= 1.15 * body {
                match group.iter_mut().find(|e| e.0 == k) {
                    Some(e) => e.1.push(n),
                    None => group.push((k, vec![n])),
                }
            }
        }
    }
    let tl = c.h0("tocline");
    let toc = contents_ids(&paras, tl)?;
    let mut words = HashSet::new();
    for b in &paras {
        if head(b) {
            words.insert(bare(&text(b))?);
        }
    }
    let entry = |b: &V| -> R<bool> {
        let t = text(b);
        let t = strip(&t);
        let li = b.get("list").filter(|v| v.truthy());
        let style = b.get("pinfo").and_then(|p| p.get("style_name"));
        Ok(toc.contains(&id(b))
            || tr(b, "_tocl")
            || li.map_or(false, |l| !l.get("ordered").map_or(false, |v| v.truthy()))
            || is(P::LT2_TOCSTYLE, &st(style))?
            || words.contains(&bare(t)?)
            || !is(P::LT2_SIBLABEL, t)? && words.contains(&bare(&crate::tir::ext_f2b::sub_const(px(P::LT2_TRAILNUM), t, "")?)?))
    };
    for (k, v) in &group {
        let up: Vec<usize> = v.iter().copied().filter(|&n| head(&paras[n])).collect();
        let mut low = vec![];
        for &n in v {
            if !head(&paras[n]) && !entry(&paras[n])? {
                low.push(n);
            }
        }
        if up.is_empty() || low.is_empty() || k.2.as_ref().map_or(true, |f| f.0 != "annex") && up.len() < low.len() {
            continue;
        }
        for n in low {
            let Some(nx) = paras.get(n + 1) else { continue };
            if kind(nx, body)?.as_ref() == Some(k) {
                continue;
            }
            let b = &paras[n];
            let near = *up.iter().min_by_key(|&&i| (i as i64 - n as i64).abs()).unwrap();
            let lv = level(&paras[near]);
            for x in ["list", "_notitem", "_parenp"] {
                b.pop(x);
            }
            to_head(b, lv);
            c.fire("s-sibhead", &text(b));
            if is(P::LT2_SIBLABEL, strip(&text(b)))? && !head(nx) && look(nx, body)? == k.0 && !nx.get("list").map_or(false, |v| v.truthy()) && family(&text(nx))?.is_none() && title_words(&text(nx), false)? {
                to_head(nx, (lv + 1).min(6));
                c.fire("s-sibname", &text(nx));
            }
        }
    }
    if c.h0("gapnum") {
        type Series = ((i64, bool, bool, bool), Fam);
        let mut series: Vec<(Series, Vec<(V, Vec<i64>)>)> = vec![];
        for b in &paras {
            let f = family(&text(b))?.map(|f| (f.0, f.1.to_string()));
            let k = look(b, body)?;
            if f.as_ref().map_or(false, |f| f.0 == "dec") && (k.1 && !body_bold || lsize(&k) >= 1.15 * body) {
                let u = unref(&text(b))?;
                let head_ = format!("{} ", strip(&u));
                let Some(m) = at_start(P::LT2_DEC, 0, &head_)? else { return Err(Bail("gapnum number".into())) };
                let mut ns = vec![];
                let mut cur = String::new();
                for ch in m[0].chars().chain(std::iter::once(' ')) {
                    if ch.is_ascii_digit() {
                        cur.push(ch);
                    } else if ch.is_numeric() {
                        return Err(Bail("gapnum digit".into()));
                    } else if !cur.is_empty() {
                        ns.push(cur.parse::<i64>().map_err(|_| Bail("gapnum int".into()))?);
                        cur.clear();
                    }
                }
                let key = (k, f);
                match series.iter_mut().find(|e| e.0 == key) {
                    Some(e) => e.1.push((b.clone(), ns)),
                    None => series.push((key, vec![(b.clone(), ns)])),
                }
            }
        }
        for (_, v) in &series {
            for w in v.windows(3) {
                let ((a, na), (b, nb), (cc, nc)) = (&w[0], &w[1], &w[2]);
                if !(head(a) && head(cc) && !head(b) && level(a) == level(cc)) || na.is_empty() || nb.is_empty() || nc.is_empty() {
                    continue;
                }
                let (x, y, z) = (na.len() - 1, nb.len() - 1, nc.len() - 1);
                if na[..x] == nb[..y] && nb[..y] == nc[..z] && na[x] + 1 == nb[y] && nb[y] == nc[z] - 1 && has(P::LT2_ALNUM2, &text(b))? && clen(&text(b)) <= 300 && !entry(b)? {
                    for k in ["list", "_notitem", "_parenp"] {
                        b.pop(k);
                    }
                    to_head(b, level(a));
                    c.fire("s-gapnum", &text(b));
                }
            }
        }
    }
    Ok(())
}

fn containers(blocks: &V, label: &mut HashSet<usize>) {
    let full_ = |b: &V| bt(b) != "break" && (bt(b) != "p" || !strip(&text(b)).is_empty());
    let items = blocks.items();
    let mut rows: Vec<(bool, Vec<V>)> = vec![];
    for b in items.iter().filter(|b| full_(b)) {
        if bt(b) == "box" && tr(b, "shape") {
            rows.push((true, b.get("kids").map_or(vec![], |k| k.items()).into_iter().filter(|k| full_(k)).collect()));
        } else if tr(b, "_shp") && rows.last().map_or(false, |r| r.0 && r.1.last().map_or(false, |x| x.get("_shp").map(|v| v.int()) == b.get("_shp").map(|v| v.int()))) {
            rows.last_mut().unwrap().1.push(b.clone());
        } else {
            rows.push((tr(b, "_shp"), vec![b.clone()]));
        }
    }
    for (is_list, r) in &rows {
        if *is_list {
            if let Some(last) = r.last() {
                label.insert(id(last));
            }
        }
    }
    for b in &items {
        for k in ["kids", "items"] {
            if let Some(x @ V::List(_)) = b.get(k) {
                containers(&x, label);
            }
        }
        for r in b.get("rows").map_or(vec![], |r| r.items()) {
            for cell in r.items() {
                if let Some(x @ V::List(_)) = cell.get("kids") {
                    containers(&x, label);
                }
            }
        }
    }
}
pub fn owned(c: &mut Ctx, blocks: &[V], body: f64, body_bold: bool, tree: &V) -> R<()> {
    let rows: Vec<V> = blocks
        .iter()
        .filter(|b| matches!(bt(b).as_str(), "table" | "figure") && !tr(b, "in_cell") || bt(b) == "p" && !tr(b, "in_cell") && !strip(&text(b)).is_empty() && role_in(b, &["paragraph", "heading"]))
        .cloned()
        .collect();
    let tl = c.h0("tocline");
    let toc = contents_ids(&rows, tl)?;
    let mut label = HashSet::new();
    containers(tree, &mut label);
    let mut group: Vec<((i64, bool, bool, bool), Vec<usize>)> = vec![];
    for (n, b) in rows.iter().enumerate() {
        if bt(b) == "p" && !toc.contains(&id(b)) && !tr(b, "_tocl") && (head(b) || !label.contains(&id(b))) {
            let k = look(b, body)?;
            if k.1 && !body_bold || lsize(&k) >= 1.15 * body {
                match group.iter_mut().find(|e| e.0 == k) {
                    Some(e) => e.1.push(n),
                    None => group.push((k, vec![n])),
                }
            }
        }
    }
    for (k, v) in &group {
        let up: Vec<usize> = v.iter().copied().filter(|&n| head(&rows[n])).collect();
        if up.len() < 5 || (up.len() as f64) < 0.8 * v.len() as f64 {
            continue;
        }
        let low: std::collections::BTreeSet<usize> = v.iter().copied().filter(|&n| !head(&rows[n])).collect();
        for &n in &low {
            let b = &rows[n];
            let nx = rows.get(n + 1);
            let u = unref(&text(b))?;
            let t = strip(&u);
            if b.get("list").map_or(false, |x| x.truthy()) || n > 0 && low.contains(&(n - 1)) || low.contains(&(n + 1)) {
                continue;
            }
            let Some(nx) = nx else { continue };
            if head(nx) && lsize(&look(nx, body)?) >= lsize(k) && !(caps(t)? && !caps(&text(nx))?) {
                continue;
            }
            if !title_words(t, lsize(k) < 1.15 * body)?
                || rx::is_match(Rx(S::PATS, S::BULLET_RE), t)?
                || is(P::LT2_DATELINE, t)?
                || is(P::LT2_WHEN, t)?
                || rx::is_match(Rx(S::PATS, S::caption()), t)?
                || is(P::LT2_RX201, t)?
            {
                continue;
            }
            let near = *up.iter().min_by_key(|&&i| (i as i64 - n as i64).abs()).unwrap();
            to_head(b, level(&rows[near]));
            for x in ["_notitem", "_parenp"] {
                b.pop(x);
            }
            c.fire("s-lookhead", &text(b));
        }
    }
    Ok(())
}

pub fn continued(c: &mut Ctx, paras: &[V], body: f64, body_bold: bool) -> R<()> {
    let phead = |b: &V| bt(b) == "p" && role(b) == "heading" && tr(b, "level");
    let small = |t: &str| -> R<bool> { Ok(is(P::LT2_SMALL, t)? && !is(P::LT2_SHORTNUM, t)? && family(t)?.is_none()) };
    let clear = |b: &V| -> R<bool> {
        let k = look(b, body)?;
        Ok(k.1 && !body_bold || lsize(&k) >= 1.15 * body)
    };
    let lk = |b: &V| -> (i64, bool) { (num(b.get("style").and_then(|s| s.get("size"))).round_ties_even() as i64, bold_style(b)) };
    let hs: Vec<&V> = paras.iter().filter(|b| phead(b) && !strip(&text(b)).is_empty()).collect();
    let mut n_small = 0;
    for b in &hs {
        n_small += small(strip(&text(b)))? as usize;
    }
    let few = n_small * 2 < hs.len().max(6);
    let mut sizes: Vec<i64> = hs.iter().map(|b| lk(b).0).collect();
    sizes.sort_by(|a, b| b.cmp(a));
    let alone = |b: &V| lk(b).0 == sizes[0] && lk(b).0 as f64 >= 1.15 * body && !(sizes.len() > 1 && sizes[1] == sizes[0]);
    let mut last: Option<V> = None;
    for b in paras {
        let t = if bt(b) == "p" { strip(&text(b)).to_string() } else { String::new() };
        if bt(b) == "break" || bt(b) == "p" && (t.is_empty() || matches!(role(b).as_str(), "header" | "footer" | "footnote" | "endnote")) {
            continue;
        }
        if phead(b) && !tr(b, "is_title") {
            let decl = |x: &V| -> Option<i64> { x.get("_authlv").filter(|v| v.truthy()).or_else(|| x.get("outline").filter(|v| v.truthy())).map(|v| v.int()) };
            let d = decl(b);
            if full(P::LT2_ADDRESS, &t)? && d.is_none() {
                to_par(b);
                c.fire("s-address", &t);
            } else if few && small(&t)? {
                if let Some(a) = &last {
                    let at = text(a);
                    if phead(a) && lk(a) == lk(b) && clear(b)? && decl(a) == d && has(P::LT2_WS, &t)? && !strip(&at).chars().last().map_or(false, |ch| ".:;!?".contains(ch)) && clen(&at) + clen(&t) <= 300 {
                        a.set("text", vs(&format!("{} {}", at.trim_end_matches(is_space), t)));
                        let m = a.get("merged_lines").map_or(1, |v| v.int());
                        a.set("merged_lines", V::Int(m + 1));
                        if tr(b, "links") {
                            let mut l = a.get("links").filter(|v| v.truthy()).map_or(vec![], |v| v.items());
                            l.extend(b.get("links").unwrap().items());
                            a.set("links", crate::val::list(l));
                        }
                        b.set("text", vs(""));
                        to_par(b);
                        c.fire("s-smalljoin", &text(a));
                        continue;
                    }
                }
                if d.is_none() && last.is_some() && !alone(b) {
                    to_par(b);
                    c.fire("s-smallstart", &t);
                }
            }
        }
        last = Some(b.clone());
    }
    Ok(())
}

fn hsize(b: &V) -> f64 {
    num(b.get("style").and_then(|s| s.get("size")))
}
fn outline_title(paras: &[V], heads: &[V]) -> R<Option<(usize, usize)>> {
    let lv: Vec<i64> = heads.iter().map(level).collect();
    let top = *lv.iter().min().unwrap();
    let k = lv.iter().position(|&l| l == top).unwrap();
    if !(1..=4).contains(&k) || lv.iter().filter(|&&l| l == top).count() < 2 && !is(P::LT2_USUAL, strip(&text(&heads[k])))? {
        return Ok(None);
    }
    let (first, section) = (&heads[0], &heads[k]);
    let long_plain = |b: &V| role(b) != "heading" && !tr(b, "in_cell") && clen(strip(&text(b))) > 80;
    for b in paras {
        if b.ptr_eq(first) {
            break;
        }
        if long_plain(b) {
            return Ok(None);
        }
    }
    let mut seen = false;
    for b in paras {
        if b.ptr_eq(section) {
            break;
        }
        seen = seen || b.ptr_eq(first);
        if seen && k > 1 && long_plain(b) {
            return Ok(None);
        }
    }
    let mut at = 0;
    for i in 1..k {
        if hsize(&heads[i]) > hsize(&heads[at]) {
            at = i;
        }
    }
    let t = text(&heads[at]);
    let t = strip(&t);
    if is(P::LT2_USUAL, t)? || family(t)?.is_some() || t.ends_with([':', '.']) || clen(t) < 4 {
        return Ok(None);
    }
    if hsize(&heads[at]) != 0.0 && hsize(section) != 0.0 && hsize(&heads[at]) < hsize(section) - 0.4 {
        return Ok(None);
    }
    Ok(Some((at, k)))
}
fn outline_series(heads: &[V]) -> R<Vec<Vec<(usize, i64)>>> {
    let mut out = vec![];
    for (p, k) in [(P::LT2_WORDNO, "w"), (P::LT2_DECNO, "dec")] {
        let mut s: Vec<((&'static str, String), Vec<(usize, i64)>)> = vec![];
        for (i, b) in heads.iter().enumerate() {
            let t = text(b);
            let Some(m) = at_start(p, 1, &format!("{} ", t))? else { continue };
            let Some(f) = family(&t)?.map(|f| (f.0, f.1.to_string())) else { continue };
            if f.0 == k && (k == "w" || f.1 == "0") {
                let n: i64 = m[1].parse().map_err(|_| Bail("series int".into()))?;
                match s.iter_mut().find(|e| e.0 == f) {
                    Some(e) => e.1.push((i, n)),
                    None => s.push((f, vec![(i, n)])),
                }
            }
        }
        for (_, v) in s {
            if v.len() >= 3 && v.windows(2).all(|w| w[0].1 < w[1].1 && w[1].1 <= w[0].1 + 3) && v[0].1 <= 2 {
                out.push(v);
            }
        }
    }
    Ok(out)
}
pub fn repair(c: &mut Ctx, paras: &[V]) -> R<()> {
    let heads: Vec<V> = paras.iter().filter(|b| role(b) == "heading" && tr(b, "level") && !strip(&text(b)).is_empty()).cloned().collect();
    if heads.len() < 3 {
        return Ok(());
    }
    if c.h("numpeers") {
        for v in outline_series(&heads)? {
            let mut lv: Vec<(i64, usize)> = vec![];
            for &(i, _) in &v {
                let l = level(&heads[i]);
                match lv.iter_mut().find(|e| e.0 == l) {
                    Some(e) => e.1 += 1,
                    None => lv.push((l, 1)),
                }
            }
            if lv.len() < 2 {
                continue;
            }
            let mut want = level(&heads[v[0].0]);
            let cnt = lv.iter().find(|e| e.0 == want).map_or(0, |e| e.1);
            if cnt < 2 && want != lv.iter().map(|e| e.0).min().unwrap() {
                let mut best = lv[0];
                for &e in &lv[1..] {
                    if (e.1, -e.0) > (best.1, -best.0) {
                        best = e;
                    }
                }
                want = best.0;
            }
            let members: HashSet<usize> = v.iter().map(|x| x.0).collect();
            for &(i, _) in &v {
                let old = level(&heads[i]);
                if old == want {
                    continue;
                }
                let mut j = i + 1;
                while j < heads.len() && level(&heads[j]) > old && !members.contains(&j) {
                    let nl = (want + 1).max((level(&heads[j]) + want - old).min(6));
                    heads[j].set("level", V::Int(nl));
                    j += 1;
                }
                c.fire("s-numpeers", &text(&heads[i]));
                heads[i].set("level", V::Int(want));
            }
        }
    }
    if c.h("titledeep") {
        if let Some((at, k)) = outline_title(paras, &heads)? {
            let shift = 2 - heads[k..].iter().map(level).min().unwrap();
            c.fire("s-titledeep", &text(&heads[at]));
            for (i, b) in heads.iter().enumerate() {
                let nl = if i == at { 1 } else if i < k { 2 } else { 2.max((level(b) + shift).min(6)) };
                b.set("level", V::Int(nl));
            }
        }
    }
    Ok(())
}

type LKind = (String, String, String, usize);
type Read = (Option<LKind>, String, Option<i64>);
fn roman(s: &str) -> Option<i64> {
    let v: Vec<i64> = s.to_lowercase().chars().map(|c| match c { 'i' => 1, 'v' => 5, 'x' => 10, 'l' => 50, 'c' => 100, _ => 0 }).collect();
    if v.is_empty() || v.contains(&0) {
        return None;
    }
    Some((0..v.len()).map(|n| if v[n] < v.get(n + 1).copied().unwrap_or(0) { -v[n] } else { v[n] }).sum())
}
fn read(markers: &[String]) -> R<Vec<Read>> {
    let mut out = vec![];
    let mut last: HashMap<LKind, (String, i64)> = HashMap::new();
    let bullet: Read = (None, String::new(), None);
    for t in markers {
        let Some(m) = at_start(P::LT2_LSNUM, 4, strip(t))? else {
            out.push(bullet.clone());
            continue;
        };
        let (pre, up, sn, post) = (m[1].clone(), m[2].clone(), m[3].clone(), m[4].clone());
        let way: Vec<(String, i64)> = if !sn.is_empty() && sn.chars().all(crate::pyuni::isdigit::<char>) {
            vec![("1".into(), sn.parse().map_err(|_| Bail("marker int".into()))?)]
        } else {
            let r = roman(&sn);
            let low = if sn.chars().any(|c| crate::pyuni::islower(c)) && !sn.chars().any(|c| crate::pyuni::isupper(c)) { "" } else { "A" };
            let mut w = vec![];
            if clen(&sn) == 1 {
                w.push((format!("{low}a"), sn.to_lowercase().chars().next().unwrap() as i64 - 96));
            }
            if let Some(r) = r.filter(|r| *r != 0) {
                w.push((format!("{low}i"), r));
            }
            w
        };
        if way.is_empty() {
            out.push(bullet.clone());
            continue;
        }
        let ks: Vec<(LKind, i64)> = way.into_iter().map(|(w, v)| ((pre.clone(), post.clone(), w, up.matches('.').count()), v)).collect();
        let (k, v) = ks
            .iter()
            .find(|(k, v)| last.get(k).map_or(false, |x| x.0 == up && x.1 == v - 1))
            .or_else(|| ks.iter().find(|(_, v)| *v == 1))
            .unwrap_or(&ks[0])
            .clone();
        last.insert(k.clone(), (up.clone(), v));
        out.push((Some(k), up, Some(v)));
    }
    Ok(out)
}
struct Item {
    b: V,
    k: Read,
}
fn list_of(b: &V) -> V {
    b.get("list").unwrap_or(V::None)
}
fn ilv(it: &Item) -> i64 {
    num(list_of(&it.b).get("level")) as i64
}
fn left(it: &Item) -> f64 {
    num(it.b.get("pinfo").and_then(|p| p.get("left")))
}
fn deeper(it: &Item) {
    let nl = (ilv(it) + 1).min(5);
    list_of(&it.b).set("level", V::Int(nl));
}
fn run_(c: &mut Ctx, run: &[Item]) {
    let mut i = 0;
    let mut held: HashMap<i64, HashSet<Option<LKind>>> = HashMap::new();
    while i < run.len() {
        let d = ilv(&run[i]);
        let (kd, up, val) = run[i].k.clone();
        held.retain(|k, _| *k <= d);
        let mut j = i + 1;
        let mut end: Option<usize> = None;
        while let Some(v) = val {
            if !(j < run.len() && ilv(&run[j]) >= d) {
                break;
            }
            if ilv(&run[j]) == d {
                let r = &run[j].k;
                if r.0 == kd && r.1 == up && r.2 == Some(v + 1) {
                    end = Some(j);
                    break;
                }
                if r.0 == kd || left(&run[i]) != 0.0 && 0.0 < left(&run[j]) && left(&run[j]) < left(&run[i]) - 100.0 {
                    break;
                }
            }
            j += 1;
        }
        if let (Some(v), None) = (val, end) {
            let sub = format!("{up}{v}.");
            let mut e = i + 1;
            while e < run.len() && (ilv(&run[e]) > d || held.get(&d).map_or(false, |h| h.contains(&run[e].k.0)) || run[e].k.1 == sub) {
                e += 1;
            }
            end = Some(e);
        }
        let inner: Vec<usize> = (i + 1..end.unwrap_or(i + 1)).filter(|&n| ilv(&run[n]) == d).collect();
        if inner.is_empty() {
            i += 1;
            continue;
        }
        let end = end.unwrap();
        let h = held.entry(d).or_default();
        h.extend(inner.iter().map(|&n| run[n].k.0.clone()));
        c.fire("s-itemnest", &text(&run[inner[0]].b));
        let own: HashSet<(i64, Option<LKind>)> = (i + 1..inner[0]).map(|n| (ilv(&run[n]), run[n].k.0.clone())).collect();
        for n in inner[0]..end {
            if !own.contains(&(ilv(&run[n]), run[n].k.0.clone())) {
                deeper(&run[n]);
            }
        }
        run_(c, &run[i + 1..end]);
        i = end;
    }
}
fn alike(c: &mut Ctx, run: &[Item], holds: &HashMap<(Option<LKind>, Option<LKind>), i64>) {
    let mut i = 1;
    while i < run.len() {
        let (a, va) = (run[i - 1].k.0.clone(), run[i - 1].k.2);
        let (b, vb) = (run[i].k.0.clone(), run[i].k.2);
        let d = ilv(&run[i]);
        let h = |x: &Option<LKind>, y: &Option<LKind>| holds.get(&(x.clone(), y.clone())).copied().unwrap_or(0);
        if a == b || va.is_none() || ilv(&run[i - 1]) != d || !matches!(vb, None | Some(1)) || h(&a, &b) < 2 || h(&b, &a) != 0 || left(&run[i - 1]) != 0.0 && 0.0 < left(&run[i]) && left(&run[i]) < left(&run[i - 1]) - 100.0 {
            i += 1;
            continue;
        }
        let mut end = i;
        while end < run.len() && (ilv(&run[end]) > d || ilv(&run[end]) == d && run[end].k.0 == b) {
            end += 1;
        }
        c.fire("s-itemnest", &text(&run[i].b));
        for n in i..end {
            deeper(&run[n]);
        }
        i = end;
    }
}
fn runs_of(blocks: &[V], out: &mut Vec<Vec<V>>) -> R<()> {
    let mut run: Vec<V> = vec![];
    for b in blocks {
        let li = b.get("list").filter(|v| v.truthy());
        if bt(b) == "p" && li.as_ref().map_or(false, |l| !l.get("note").map_or(false, |v| v.truthy())) && role_in(b, &["paragraph"]) && !tr(b, "_tocl") && !is(P::LT2_LSTOC, &st(b.get("pinfo").and_then(|p| p.get("style_name"))))? {
            run.push(b.clone());
            continue;
        }
        if bt(b) == "p" && strip(&text(b)).is_empty() || bt(b) == "break" {
            continue;
        }
        out.push(std::mem::take(&mut run));
        for k in ["kids", "blocks", "items"] {
            if let Some(x @ V::List(_)) = b.get(k) {
                runs_of(&x.items(), out)?;
            }
        }
        for r in b.get("rows").map_or(vec![], |r| r.items()) {
            for cell in r.items() {
                if let Some(x @ V::List(_)) = cell.get("kids") {
                    runs_of(&x.items(), out)?;
                }
            }
        }
    }
    out.push(run);
    Ok(())
}
pub fn nest(c: &mut Ctx, blocks: &V) -> R<()> {
    let mut all = vec![];
    runs_of(&blocks.items(), &mut all)?;
    let mut runs: Vec<Vec<Item>> = vec![];
    for r in all.into_iter().filter(|r| r.len() > 1) {
        let markers: Vec<String> = r.iter().map(|b| st(list_of(b).get("marker"))).collect();
        let kinds = read(&markers)?;
        runs.push(r.into_iter().zip(kinds).map(|(b, k)| Item { b, k }).collect());
    }
    for r in &runs {
        run_(c, r);
    }
    let mut holds: HashMap<(Option<LKind>, Option<LKind>), i64> = HashMap::new();
    for r in &runs {
        for w in r.windows(2) {
            if ilv(&w[1]) == ilv(&w[0]) + 1 {
                *holds.entry((w[0].k.0.clone(), w[1].k.0.clone())).or_insert(0) += 1;
            }
        }
    }
    for r in &runs {
        alike(c, r, &holds);
    }
    Ok(())
}

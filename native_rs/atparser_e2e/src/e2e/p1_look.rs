// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use crate::headtree::{tr, tx, vi, Ctx};
use crate::tir::p1_decl::family;
use crate::tir::p1_guess::px;
use crate::tir::p1_pats as P;
use crate::tir::rx::{self, Rx};
use crate::tir::rxdata::structure as S;
use crate::util::{strip, Bail, R};
use crate::val::V;
use std::collections::{HashMap, HashSet};

fn id(v: &V) -> usize {
    crate::headtree::id(v)
}
type Fam = Option<(&'static str, String)>;
type Look = (i64, bool, bool, bool);
type K = (Look, Option<bool>, Fam);

fn text(b: &V) -> String {
    match b.get("text") {
        Some(V::Str(_)) => tx(b).to_string(),
        _ => String::new(),
    }
}
fn bt(b: &V) -> String {
    match b.get("t") {
        Some(V::Str(t)) => t.to_string(),
        _ => String::new(),
    }
}
fn role(b: &V) -> String {
    match b.get("role") {
        Some(V::Str(t)) => t.to_string(),
        _ => String::new(),
    }
}
fn level(b: &V) -> R<i64> {
    match b.get("level") {
        Some(V::Int(i)) => Ok(i),
        _ => Err(Bail("level type".into())),
    }
}
fn style(b: &V) -> Option<V> {
    b.get("style").filter(|v| v.truthy())
}
pub fn look(b: &V, body: f64) -> R<Look> {
    let st = style(b);
    let sz = match st.as_ref().and_then(|x| x.get("size")) {
        None | Some(V::None) => body,
        Some(V::Int(i)) => {
            if i == 0 {
                body
            } else {
                i as f64
            }
        }
        Some(V::Float(f)) => {
            if f == 0.0 {
                body
            } else {
                f
            }
        }
        _ => return Err(Bail("size type".into())),
    };
    let f = |k: &str| st.as_ref().map_or(false, |x| tr(x, k));
    Ok(((sz * 2.0).round_ties_even() as i64, f("bold") && !f("ulbold"), f("italic"), f("underline")))
}
fn sz(l: Look) -> f64 {
    l.0 as f64 / 2.0
}
fn align(b: &V) -> String {
    match b.get("pinfo").filter(|v| v.truthy()).and_then(|p| p.get("align")) {
        Some(V::Str(a)) => a.to_uppercase(),
        _ => String::new(),
    }
}
fn unref(t: &str) -> R<String> {
    crate::tir::ext_f2b::sub_const(px(P::LR_REF), t, "")
}
fn letters(t: &str) -> usize {
    t.chars().filter(|&c| crate::unitab2::is_w(c) && c != '_' && !crate::pyuni::re_digit(c)).count()
}
fn capsline(t: &str) -> R<bool> {
    let t = unref(t)?;
    Ok(t.to_uppercase() == t && letters(&t) >= 4 && t.to_lowercase() != t)
}
pub fn caps(t: &str) -> R<bool> {
    let a: Vec<char> = unref(t)?.chars().filter(|&c| crate::pyuni::isalpha(c) && c.to_lowercase().to_string() != c.to_uppercase().to_string()).collect();
    Ok(a.len() >= 4 && a.iter().all(|c| crate::pyuni::isupper(c)))
}
fn face(b: &V, body: f64) -> R<(Look, String, bool)> {
    let a = align(b);
    let a = if a == "CENTER" || a == "RIGHT" { a } else { String::new() };
    Ok((look(b, body)?, a, caps(&text(b))?))
}
fn number(t: &str) -> R<i64> {
    let s = format!("{} ", strip(&unref(t)?));
    match rx::match_at_start(px(P::LR_DEC), &s)? {
        Some(m) => m.group(1).unwrap_or_default().parse().map_err(|_| Bail("number".into())),
        None => Ok(0),
    }
}
fn plain(t: &str) -> R<String> {
    let u = unref(t)?;
    crate::tir::ext_f2b::py_lower(&u.chars().filter(|&c| crate::unitab2::is_w(c) && c != '_').collect::<String>())
}
fn depth(f: &(&'static str, String)) -> i64 {
    f.1.parse().unwrap_or(0)
}
fn above(p: &K, q: &K) -> Option<bool> {
    let (ps, pb, pi, pu) = p.0;
    let (_, qb, qi, qu) = q.0;
    let (pc, qc, fp, fq) = (p.1, q.1, &p.2, &q.2);
    let diff = (sz(p.0) - sz(q.0)).abs();
    if let (Some(a), Some(b)) = (fp, fq) {
        if (a.0 == "over" || b.0 == "over") && diff < 0.6 && pb == qb {
            return Some(a.0 == "over");
        }
        if a.0 == "dec" && b.0 == "dec" && depth(a) != depth(b) {
            return Some(depth(a) < depth(b));
        }
    }
    let _ = (ps, pi);
    if diff >= 0.6 {
        return Some(sz(p.0) > sz(q.0));
    }
    if pu != qu {
        return Some(true);
    }
    if pb != qb {
        return Some(pb);
    }
    if pc != qc {
        if let Some(c) = pc {
            if (if c { fq } else { fp }).is_none() {
                return Some(c);
            }
        }
    }
    if fp.is_some() != fq.is_some() {
        let f = if fp.is_some() { fp } else { fq };
        return match f {
            Some((n, _)) if *n == "par" || *n == "low" => Some(fp.is_none()),
            _ => None,
        };
    }
    if pi != qi {
        return Some(qi);
    }
    Some(true)
}
fn holds(level: &[K], k: &K) -> Option<bool> {
    if let Some(kf) = &k.2 {
        for p in level {
            let Some(pf) = &p.2 else { continue };
            if !(pf.0 == kf.0 || !level.iter().any(|q| q.2.as_ref().map_or(false, |x| x.0 == kf.0))) {
                continue;
            }
            if p.0 == k.0 && p.1 == k.1 || (pf.0 == "dec" && kf.0 == "dec") {
                return above(p, k);
            }
        }
    }
    above(&level[0], k)
}
fn contents(heads: &[V], paras: &[V]) -> R<HashSet<usize>> {
    let mut out = HashSet::new();
    for b in paras {
        if rx::is_match(px(P::TCL_HEAD), &text(b))? {
            out.insert(id(b));
        }
    }
    let mut names = vec![];
    for b in heads {
        names.push(plain(&text(b))?);
    }
    let at: HashMap<usize, usize> = paras.iter().enumerate().map(|(n, b)| (id(b), n)).collect();
    for (i, h) in heads.iter().take(3).enumerate() {
        let later: HashSet<&String> = names[i + 1..].iter().filter(|x| x.chars().count() >= 5).collect();
        let n = at.get(&id(h)).copied().unwrap_or(paras.len());
        let end = (n + 1..paras.len()).find(|&m| role(&paras[m]) == "heading").unwrap_or(paras.len());
        let mut hits = 0;
        for b in paras.iter().take(end).skip(n + 1) {
            let t = plain(&text(b))?;
            if t.is_empty() {
                continue;
            }
            if later.iter().any(|x| t.starts_with(x.as_str()) && (t == **x || t.chars().count() - x.chars().count() <= 10 && t.chars().last().map_or(false, |c| crate::pyuni::isdigit(c)))) {
                hits += 1;
            }
        }
        if hits >= 3 {
            out.insert(id(h));
        }
    }
    Ok(out)
}
fn over_all(heads: &[V], looks: &[K], paras: &[V]) -> R<bool> {
    if heads.len() < 2 || tr(&heads[0], "is_title") {
        return Ok(heads.len() >= 2);
    }
    let lists = contents(heads, paras)?;
    let main = (1..looks.len()).find(|&n| looks[n].2.as_ref().map_or(false, |f| f.0 == "annex")).unwrap_or(heads.len());
    let main = if main > 2 { main } else { heads.len() };
    let rest: Vec<(&V, &K)> = (1..main.min(heads.len())).filter(|&i| !lists.contains(&id(&heads[i]))).map(|i| (&heads[i], &looks[i])).collect();
    let fam = &looks[0].2;
    let alone = fam.as_ref().map_or(false, |f| f.0 == "w" && !looks[1..].iter().any(|k| k.2.as_ref() == Some(f)));
    if fam.is_some() && !alone || rest.is_empty() || lists.contains(&id(&heads[0])) {
        return Ok(false);
    }
    let mx = rest.iter().map(|r| sz(r.1 .0)).fold(f64::MIN, f64::max);
    if sz(looks[0].0) >= 1.12 * mx {
        return Ok(true);
    }
    let l0 = (looks[0].0, looks[0].1);
    if rest.len() < 2 || rest.iter().any(|(_, k)| (k.0, k.1) != l0 && above(&(k.0, k.1, None), &(l0.0, l0.1, None)) == Some(true)) {
        return Ok(false);
    }
    if alone {
        return Ok(true);
    }
    let marks = |b: &V| -> R<[bool; 3]> { Ok([align(b) == "CENTER", capsline(&text(b))?, style(b).map_or(false, |x| tr(&x, "underline"))]) };
    let same: Vec<&(&V, &K)> = rest.iter().filter(|(_, k)| (k.0, k.1) == l0).collect();
    let fams: Vec<&Fam> = same.iter().map(|(_, k)| &k.2).collect();
    if !same.is_empty() && fams.iter().all(|f| f.is_some()) && fams.iter().any(|f| f.as_ref().map_or(false, |x| x.0 != "annex") && fams.iter().filter(|g| *g == f).count() >= 2) {
        return Ok(true);
    }
    if !same.is_empty() {
        let m0 = marks(&heads[0])?;
        let mut others = vec![];
        for (b, _) in &same {
            others.push(marks(b)?);
        }
        if (0..3).any(|n| m0[n] && !others.iter().any(|o| o[n])) {
            return Ok(true);
        }
    }
    let after = paras.iter().position(|b| id(b) == id(&heads[0])).map_or(paras.len(), |n| n + 1);
    let end = (after..paras.len()).find(|&n| id(&paras[n]) == id(&heads[1])).unwrap_or(after);
    if paras.iter().take(end + 1).skip(after).any(|b| lists.contains(&id(b))) {
        return Ok(true);
    }
    let name = plain(&text(&heads[0]))?;
    let mut more = vec![];
    for (b, _) in &same {
        more.push(plain(&text(b))?);
    }
    more.push(String::new());
    let len = |x: &str| x.chars().count() as f64;
    for w in more.windows(2) {
        for x in [w[0].clone(), format!("{}{}", w[0], w[1])] {
            if name.starts_with(&x) && len(&x) >= f64::max(8.0, 0.6 * len(&name)) || x.starts_with(&name) && len(&name) >= f64::max(8.0, 0.6 * len(&x)) {
                return Ok(true);
            }
        }
    }
    Ok(false)
}
fn keys(heads: &[V], body: f64, series: &HashSet<usize>) -> R<Vec<K>> {
    let mut out = vec![];
    for (i, b) in heads.iter().enumerate() {
        let f = if series.contains(&i) { Some(("over", "0".to_string())) } else { family(&text(b))? };
        out.push((look(b, body)?, None, f));
    }
    Ok(out)
}
fn sure(heads: &[V], body: f64, paras: &[V]) -> R<bool> {
    let looks = keys(heads, body, &HashSet::new())?;
    if over_all(heads, &looks, paras)? || looks[0].2.is_some() || looks.iter().any(|k| k.0 != looks[0].0 && above(&(k.0, None, None), &(looks[0].0, None, None)) == Some(true)) {
        return Ok(true);
    }
    Ok(looks[1].0 != looks[0].0)
}
fn levels(c: &mut Ctx, heads: &[V], body: f64, paras: Option<&[V]>, over: Option<usize>, series: &HashSet<usize>) -> R<Vec<i64>> {
    let mut looks = keys(heads, body, series)?;
    let n = looks.len();
    let mut cnt: HashMap<Look, usize> = HashMap::new();
    for k in &looks {
        *cnt.entry(k.0).or_insert(0) += 1;
    }
    for k in looks.iter_mut() {
        let other = (k.0 .0, k.0 .1, k.0 .2, !k.0 .3);
        if cnt.get(&other).copied() == Some(1) && cnt[&k.0] == 1 {
            k.0 .3 = false;
        }
    }
    let title: usize;
    if let Some(paras) = paras {
        title = match over {
            Some(o) => o,
            None => over_all(heads, &looks, paras)? as usize,
        };
        let mut big = vec![];
        for b in heads {
            big.push(capsline(&text(b))?);
        }
        let mut fam: HashMap<(Look, Fam), Vec<bool>> = HashMap::new();
        for (k, &cp) in looks.iter().zip(&big) {
            if k.2.is_some() {
                fam.entry((k.0, k.2.clone())).or_default().push(cp);
            }
        }
        for (k, cp) in looks.iter().zip(big.iter_mut()) {
            if k.2.is_some() {
                let v = &fam[&(k.0, k.2.clone())];
                *cp = 2 * v.iter().filter(|x| **x).count() > v.len();
            }
        }
        let mut num: HashMap<Look, [usize; 2]> = HashMap::new();
        for (k, &cp) in looks.iter().zip(&big) {
            num.entry(k.0).or_insert([0, 0])[cp as usize] += 1;
        }
        for (k, &cp) in looks.iter_mut().zip(&big) {
            let m = num[&k.0];
            k.1 = Some(cp && m[0].min(m[1]) >= 3);
        }
    } else if let Some(o) = over {
        title = o;
    } else {
        title = (n >= 2 && (tr(&heads[0], "is_title") || family(&text(&heads[0]))?.is_none() && sz(looks[0].0) >= 1.12 * looks[1..].iter().map(|k| sz(k.0)).fold(f64::MIN, f64::max))) as usize;
    }
    let base: usize = if title > 0 { 1 } else { 0 };
    let annexlevel = c.h0("annexlevel");
    let mut out: Vec<i64> = vec![];
    let mut stack: Vec<Vec<K>> = vec![];
    let mut main: Option<(Vec<Vec<K>>, Vec<(K, i64)>)> = None;
    let mut last: Vec<(K, i64)> = vec![];
    let get = |v: &[(K, i64)], k: &K| v.iter().find(|e| &e.0 == k).map(|e| e.1);
    for (i, k) in looks.iter().enumerate() {
        let num = if k.2.as_ref().map_or(false, |f| f.0 == "dec" && f.1 == "0") { number(&text(&heads[i]))? } else { 0 };
        if main.is_some() && num > 1 && num == get(&main.as_ref().unwrap().1, k).unwrap_or(0) + 1 && get(&last, k).unwrap_or(0) != num - 1 {
            let (s, l) = main.take().unwrap();
            stack = s;
            last = l;
        }
        if num != 0 {
            match last.iter_mut().find(|e| &e.0 == k) {
                Some(e) => e.1 = num,
                None => last.push((k.clone(), num)),
            }
        }
        if i < title {
            stack = vec![vec![k.clone()]];
            out.push(1);
            continue;
        }
        let annex = k.2.as_ref().map_or(false, |f| f.0 == "annex");
        let at = if stack.len() <= base {
            Some(base)
        } else if annex {
            (base..if annexlevel { stack.len() } else { base + 1 }).find(|&j| sz(stack[j][0].0) - sz(k.0) < 0.6)
        } else {
            None
        };
        if annex {
            if let Some(at) = at {
                if main.is_none() {
                    main = Some((stack.clone(), last.clone()));
                }
                last = vec![];
                stack.truncate(at);
                stack.push(vec![k.clone()]);
                out.push(stack.len() as i64);
                continue;
            }
        }
        let mut floor = (base..stack.len()).rev().find(|&j| stack[j][0].2.as_ref().map_or(false, |f| f.0 == "annex")).map_or(base, |j| j + 1);
        if floor > base + 1 && sz(k.0) - sz(stack[floor - 1][0].0) >= 0.6 {
            floor = base;
        }
        if let Some(at) = (floor..stack.len()).find(|&j| stack[j].contains(k)) {
            stack.truncate(at + 1);
            out.push(at as i64 + 1);
            continue;
        }
        let mut beside = false;
        while stack.len() > floor {
            match holds(&stack[stack.len() - 1], k) {
                Some(true) => break,
                None => {
                    beside = true;
                    break;
                }
                Some(false) => {
                    stack.pop();
                }
            }
        }
        if beside {
            let l = stack.len() - 1;
            stack[l].push(k.clone());
        } else {
            stack.push(vec![k.clone()]);
        }
        out.push(stack.len() as i64);
    }
    Ok(out.into_iter().map(|x| x.min(6)).collect())
}
fn is_head_line(b: &V) -> bool {
    role(b) == "heading" && tr(b, "level") && !strip(&text(b)).is_empty()
}
pub fn run(c: &mut Ctx, paras: &[V], fmt: &str, body: f64) -> R<()> {
    let heads: Vec<V> = paras.iter().filter(|b| is_head_line(b)).cloned().collect();
    if heads.len() < 3 {
        return Ok(());
    }
    let mut over = None;
    if fmt == "rtf" && !sure(&heads, body, paras)? {
        let mut mn = i64::MAX;
        for b in &heads[1..] {
            mn = mn.min(level(b)?);
        }
        over = Some((level(&heads[0])? < mn) as usize);
    }
    let lookcaps = c.h("lookcaps");
    let new = levels(c, &heads, body, if lookcaps { Some(paras) } else { None }, over, &HashSet::new())?;
    for (b, lv) in heads.iter().zip(new) {
        if level(b)? != lv {
            b.set("level", vi(lv));
        }
    }
    Ok(())
}
fn followers(paras: &[V]) -> HashMap<usize, usize> {
    let mut after = HashMap::new();
    let mut last = 0usize;
    for b in paras {
        let t = bt(b);
        if t != "break" && (t != "p" || !strip(&text(b)).is_empty()) {
            after.insert(last, id(b));
            last = id(b);
        }
    }
    after
}
pub fn run_word(c: &mut Ctx, paras: &[V], fmt: &str, body: f64, path: &str) -> R<()> {
    let heads: Vec<V> = paras.iter().filter(|b| bt(b) == "p" && is_head_line(b)).cloned().collect();
    if heads.len() < 3 {
        return Ok(());
    }
    let mut cur = vec![];
    for b in &heads {
        cur.push(level(b)?);
    }
    let count = |v: &[i64], x: i64| v.iter().filter(|&&y| y == x).count();
    let mut over = cur[0] == *cur.iter().min().unwrap() && count(&cur[1..], cur[0]) * 4 <= count(&cur, cur[0] + 1);
    if over && peers(paras, &heads, body, fmt, path)? {
        over = false;
    }
    let top = if c.h0("overseries") { series_titles(paras, &heads, body)? } else { HashSet::new() };
    let o = if over { Some(title_lines(paras, &heads, body)?) } else { None };
    let new = levels(c, &heads, body, None, o, &top)?;
    for (b, lv) in heads.iter().zip(new) {
        if level(b)? != lv {
            b.set("level", vi(lv));
        }
    }
    Ok(())
}
fn peers(paras: &[V], heads: &[V], body: f64, fmt: &str, path: &str) -> R<bool> {
    let f = face(&heads[0], body)?;
    let fam0 = family(&text(&heads[0]))?.is_some();
    let mut same: Vec<&V> = vec![];
    for b in &heads[1..] {
        if face(b, body)? == f && family(&text(b))?.is_some() == fam0 {
            same.push(b);
        }
    }
    let mut mx = f64::MIN;
    for b in heads {
        mx = mx.max(sz(look(b, body)?));
    }
    if same.is_empty() || tr(&heads[0], "is_title") || mx - sz(f.0) >= 0.6 {
        return Ok(false);
    }
    if look(&heads[1], body)? == f.0 && rx::is_match(px(P::OL_USUAL), strip(&text(&heads[1])))? && !rx::is_match(px(P::OL_USUAL), strip(&text(&heads[0])))? {
        return Ok(false);
    }
    let ids: HashSet<usize> = same.iter().map(|b| id(b)).collect();
    let mut own = vec![];
    for h in std::iter::once(&heads[0]).chain(same.iter().copied()) {
        let i = paras.iter().position(|b| id(b) == id(h)).ok_or_else(|| Bail("peers position".into()))?;
        let mut n = 0;
        for b in &paras[i + 1..] {
            if ids.contains(&id(b)) {
                break;
            }
            n += match bt(b).as_str() {
                "p" => strip(&text(b)).chars().count(),
                "table" => 200,
                _ => 0,
            };
        }
        own.push(n >= 200);
    }
    if !own[0] || own[1..].iter().filter(|x| **x).count() * 2 < own.len() - 1 {
        return Ok(false);
    }
    if fmt != "docx" {
        return Ok(true);
    }
    let marks = docx_marks(path)?;
    let mark = |b: &V| -> Option<(bool, bool)> {
        let t = text(b);
        let t = strip(&t);
        marks.iter().find(|(k, _)| k.chars().count() >= 4 && t.starts_with(k.as_str())).map(|x| x.1)
    };
    let first = mark(&heads[0]);
    Ok(same.iter().any(|b| mark(b) == first))
}
fn docx_marks(path: &str) -> R<Vec<(String, (bool, bool))>> {
    use crate::xmlt::{attr, child, children, decode, desc, iter_named, parse, text as el_text};
    let mut out: Vec<(String, (bool, bool))> = vec![];
    let bytes = std::fs::read(path).map_err(|_| Bail("marks: read".into()))?;
    let z = crate::zipr::Zip::open(std::rc::Rc::new(bytes))?;
    let part = z.read_cow("word/document.xml")?;
    let doc = parse(decode(&part)?)?;
    let Some(body) = desc(Some(doc.root_element()), "body") else { return Ok(out) };
    let styles = if z.entries.iter().any(|e| e.name == "word/styles.xml") { Some(z.read_cow("word/styles.xml")?) } else { None };
    let sdoc = match &styles {
        Some(b) => Some(parse(decode(b)?)?),
        None => None,
    };
    let mut sty: std::collections::HashMap<Option<&str>, bool> = std::collections::HashMap::new();
    if let Some(d) = &sdoc {
        for st in iter_named(d.root_element(), "style") {
            sty.insert(attr(Some(st), "styleId"), child(child(Some(st), "rPr"), "u").is_some());
        }
    }
    let mut seen: HashSet<String> = HashSet::new();
    for p in iter_named(body, "p") {
        let mut t = String::new();
        for x in iter_named(p, "t") {
            t.push_str(&el_text(x));
        }
        let t = strip(&t).to_string();
        if t.is_empty() || t.chars().count() > 200 || seen.contains(&t) {
            continue;
        }
        let ppr = child(Some(p), "pPr");
        let ind = child(ppr, "ind");
        let (mut any, mut all) = (false, true);
        for r in iter_named(p, "r") {
            if !children(Some(r), "t").into_iter().any(|x| !strip(&el_text(x)).is_empty()) {
                continue;
            }
            let v = match attr(child(child(Some(r), "rPr"), "u"), "val").filter(|v| !v.is_empty()) {
                Some(v) => v,
                None => {
                    if sty.get(&attr(child(ppr, "pStyle"), "val")).copied().unwrap_or(false) {
                        "single"
                    } else {
                        "none"
                    }
                }
            };
            any = true;
            all &= v != "none";
        }
        let mut moved = false;
        if ind.is_some() {
            let mut sum = 0i64;
            for k in ["left", "start", "firstLine"] {
                let Some(v) = attr(ind, k).filter(|v| !v.is_empty()) else { continue };
                if !v.is_ascii() || v.contains('_') {
                    return Err(Bail("marks: odd number".into()));
                }
                let v = v.trim();
                sum += match v.parse::<i64>() {
                    Ok(n) => n,
                    Err(_) => v.parse::<f64>().ok().filter(|f| f.is_finite() && f.abs() < 1e15).map_or(0, |f| f as i64),
                };
            }
            moved = sum >= 1440;
        }
        seen.insert(t.clone());
        out.push((t, (any && all, moved)));
    }
    Ok(out)
}
fn series_titles(paras: &[V], heads: &[V], body: f64) -> R<HashSet<usize>> {
    let after = followers(paras);
    type F = (Look, String, bool);
    let key = |b: &V| -> R<F> {
        Ok(if caps(&text(b))? { (look(b, body)?, "\u{1}".to_string(), true) } else { face(b, body)? })
    };
    let mut group: Vec<(F, Vec<usize>)> = vec![];
    let mut hit: Vec<(F, Vec<bool>)> = vec![];
    for (n, b) in heads.iter().enumerate() {
        if family(&text(b))?.is_none() {
            let k = key(b)?;
            match group.iter_mut().find(|e| e.0 == k) {
                Some(e) => e.1.push(n),
                None => group.push((k, vec![n])),
            }
        }
    }
    for w in heads.windows(2) {
        let (a, b) = (&w[0], &w[1]);
        let (x, y) = (look(a, body)?, look(b, body)?);
        let f = family(&text(b))?;
        if family(&text(a))?.is_none()
            && !rx::is_match(px(P::OL_USUAL), strip(&text(a)))?
            && f.as_ref().map_or(false, |f| f.0 != "annex" && f.0 != "g")
            && rx::is_match(px(P::LR_FIRSTNO), strip(&text(b)))?
            && (sz(x) - sz(y)).abs() < 0.6
            && x.1 == y.1
        {
            let k = key(a)?;
            let v = after.get(&id(a)) == Some(&id(b));
            match hit.iter_mut().find(|e| e.0 == k) {
                Some(e) => e.1.push(v),
                None => hit.push((k, vec![v])),
            }
        }
    }
    let mut out = HashSet::new();
    for (k, m) in &hit {
        let s = m.iter().filter(|x| **x).count();
        let g = group.iter().find(|e| &e.0 == k);
        if s * 2 > m.len() && (!k.1.is_empty() && k.1 != "\u{1}" || k.2 || s * 2 >= g.map_or(0, |e| e.1.len())) {
            if let Some(e) = g {
                out.extend(e.1.iter().copied());
            }
        }
    }
    Ok(out)
}
fn title_lines(paras: &[V], heads: &[V], body: f64) -> R<usize> {
    let k = look(&heads[0], body)?;
    let after = followers(paras);
    let mut n = 1;
    while n < heads.len() && after.get(&id(&heads[n - 1])) == Some(&id(&heads[n])) && look(&heads[n], body)? == k && family(&text(&heads[n]))?.is_none() {
        n += 1;
    }
    let mut later = false;
    for b in &heads[n..] {
        later |= look(b, body)? == k;
    }
    Ok(if family(&text(&heads[0]))?.is_none() && !later { n } else { 1 })
}

// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use super::api::*;
use super::f5c_base::{is_head, lvl, set_lv};
use super::ir::*;
use super::p1_guess::{px, sub, text};
use super::p1_pats as P;
use super::rx::{self, Rx};
use super::rxdata::structure as S;
use super::sym::*;
use crate::util::{strip, Bail, R};
use std::collections::{HashMap, HashSet};

const PRINTED: usize = 45;
const TOPS: &str = "\u{25a1}\u{25a0}\u{25c6}\u{25c7}\u{25a3}\u{274f}\u{2751}\u{25fc}\u{25fb}";
const DIVISION: [&str; 4] = ["part", "chapter", "section", "article"];
const KO: &str = "\u{ac00}\u{b098}\u{b2e4}\u{b77c}\u{b9c8}\u{bc14}\u{c0ac}\u{c544}\u{c790}\u{cc28}\u{ce74}\u{d0c0}\u{d30c}\u{d558}";
const FAMS: [&str; 21] = ["part", "chapter", "section", "article", "1.1.1", "1.1", "1.", "1)", "(1)", "1", "ga.", "ga)", "(ga)", "rom", "ROM", "\u{2460}", "\u{2776}", "\u{2780}", "\u{278a}", "hnc", "ga"];

fn m(i: usize, t: &str) -> R<bool> {
    rx::is_match(px(i), t)
}
fn f(i: usize, t: &str) -> R<bool> {
    rx::is_full(px(i), t)
}
fn se(i: usize, t: &str) -> R<bool> {
    rx::is_search(px(i), t)
}
fn mat(i: usize, t: &str) -> R<Option<rx::M>> {
    Ok(rx::match_at_start(px(i), t)?)
}
fn join(t: &str) -> String {
    t.split(crate::util::is_space).filter(|x| !x.is_empty()).collect::<Vec<_>>().join(" ")
}
fn t_of<'a>(ir: &'a Ir, b: NId) -> R<&'a str> {
    match ir.get(b, T) {
        Some(Val::Str(s)) => Ok(s),
        _ => bail("t type"),
    }
}
fn isp(ir: &Ir, b: NId) -> bool {
    matches!(ir.get(b, T), Some(Val::Str(s)) if &**s == "p")
}
fn ct(ir: &Ir, b: NId) -> R<String> {
    Ok(if isp(ir, b) { join(text(ir, b)?) } else { String::new() })
}
fn size(ir: &Ir, b: NId) -> R<f64> {
    Ok(match sub(ir, b, STYLE)? {
        None => 0.0,
        Some(n) => match ir.get(n, SIZE) {
            Some(v) if ir.truthy(v) => numf(v)?,
            _ => 0.0,
        },
    })
}
fn flag(ir: &Ir, b: NId, k: &str) -> R<bool> {
    Ok(sub(ir, b, STYLE)?.map_or(false, |n| ir.gtruthy(n, sym(k))))
}
fn font(ir: &Ir, b: NId) -> R<Option<String>> {
    Ok(match sub(ir, b, STYLE)? {
        None => None,
        Some(n) => match ir.get(n, FONT) {
            None | Some(Val::None) => None,
            Some(Val::Str(s)) => Some(s.to_string()),
            Some(_) => return bail("font type"),
        },
    })
}
type Memo<T> = std::cell::RefCell<rx::FxMap<String, T>>;
thread_local! {
    static MARKERS: Memo<(Option<String>, Option<i64>)> = Default::default();
    static LABELS: Memo<Option<(String, i64)>> = Default::default();
}
fn memo<T: Clone>(m: &'static std::thread::LocalKey<Memo<T>>, t: &str, make: fn(&str) -> R<T>) -> R<T> {
    if let Some(v) = m.with(|c| c.borrow().get(t).cloned()) {
        return Ok(v);
    }
    let v = make(t)?;
    if t.len() <= 4096 {
        m.with(|c| {
            let mut c = c.borrow_mut();
            if c.len() >= 2048 {
                c.clear();
            }
            c.insert(t.to_string(), v.clone());
        });
    }
    Ok(v)
}
pub fn marker(t: &str) -> R<(Option<String>, Option<i64>)> {
    memo(&MARKERS, t, marker0)
}
fn marker0(t: &str) -> R<(Option<String>, Option<i64>)> {
    let t = join(t);
    if let Some(g) = mat(P::HL_ANNEX, &t)? {
        let first = t.chars().next().map_or(false, |c| crate::pyuni::isalnum(c));
        let n = match g.group(1) {
            Some(x) if !x.is_empty() => Some(x.parse::<i64>().map_err(|_| Bail("annex number".into()))?),
            _ => None,
        };
        return Ok((Some(if first { "annex" } else { "annex<" }.to_string()), n));
    }
    for (k, name) in FAMS.iter().enumerate() {
        let Some(g) = mat(P::HL_FAM0 + k, &t)? else { continue };
        let g = g.group(1).unwrap_or_default();
        let fam = Some(name.to_string());
        if g.is_ascii() && !g.is_empty() && g.chars().all(|c| c.is_ascii_digit()) {
            return Ok((fam, Some(g.parse().map_err(|_| Bail("number int".into()))?)));
        }
        const ROM: [&str; 12] = ["I", "II", "III", "IV", "V", "VI", "VII", "VIII", "IX", "X", "XI", "XII"];
        if let Some(i) = ROM.iter().position(|r| *r == g) {
            return Ok((fam, Some(i as i64 + 1)));
        }
        let mut cs = g.chars();
        let (c0, c1) = (cs.next(), cs.next());
        if let (Some(c), None) = (c0, c1) {
            if ('\u{ac00}'..='\u{d7a3}').contains(&c) {
                match KO.chars().position(|x| x == c) {
                    Some(i) => return Ok((fam, Some(i as i64 + 1))),
                    None => continue,
                }
            }
        }
        let base: Option<i64> = match *name {
            "rom" => Some(0x2160),
            "\u{2460}" => Some(0x2460),
            "\u{2776}" => Some(0x2776),
            "\u{2780}" => Some(0x2780),
            "\u{278a}" => Some(0x278a),
            "hnc" => Some(0xf02b1),
            _ => None,
        };
        if let Some(base) = base {
            let c = c0.ok_or_else(|| Bail("ord".into()))?;
            if c1.is_some() {
                return bail("ord of a string");
            }
            return Ok((fam, Some(c as i64 - base + 1)));
        }
    }
    let head: String = t.chars().take(1).collect();
    let t2 = format!("{}{}", crate::emit::hnc::text(&head).unwrap_or(head), t.chars().skip(1).collect::<String>());
    if let Some(g) = mat(P::HL_BRACKET, &t2)? {
        let x = g.group(1).unwrap_or_default();
        let ang = matches!(x.as_str(), "<" | "\u{3008}" | "\u{ff1c}" | "\u{300a}" | "\u{226a}");
        return Ok((Some(if ang { "<" } else { "[" }.to_string()), None));
    }
    if let Some(c) = t2.chars().next() {
        if !crate::pyuni::isalnum(c) && !"\"'\u{2018}\u{2019}\u{201c}\u{201d}(\u{ff62}\u{300c}\u{300e}".contains(c) {
            return Ok((Some(c.to_string()), None));
        }
    }
    Ok((None, None))
}
fn label(t: &str) -> R<Option<(String, i64)>> {
    memo(&LABELS, t, label0)
}
fn label0(t: &str) -> R<Option<(String, i64)>> {
    let t = join(t);
    let g = mat(P::HL_LABEL, &t)?;
    let fam = marker(&t)?.0;
    let Some(g) = g else { return Ok(None) };
    if let Some(f) = &fam {
        if !(f.starts_with("annex") || f == "<" || f == "[") {
            return Ok(None);
        }
    }
    let word: String = g.group(1).unwrap_or_default().chars().filter(|&c| !crate::util::is_space(c)).collect();
    let n = g.group(2).unwrap_or_default().parse::<i64>().map_err(|_| Bail("label number".into()))?;
    Ok(if word.chars().count() >= 2 { Some((word, n)) } else { None })
}
#[derive(Clone, PartialEq, Eq, Hash)]
struct Kind {
    fam: Option<String>,
    sz: i64,
    bold: bool,
    italic: bool,
    font: Option<String>,
}
fn kind(ir: &Ir, b: NId) -> R<Option<Kind>> {
    let s = size(ir, b)?;
    if s == 0.0 {
        return Ok(None);
    }
    let t = text(ir, b)?;
    let word = label(t)?;
    let fam = marker(t)?.0.or_else(|| word.map(|w| format!("#{}", w.0)));
    Ok(Some(Kind { fam, sz: (s * 2.0).round_ties_even() as i64, bold: flag(ir, b, "bold")?, italic: flag(ir, b, "italic")?, font: font(ir, b)? }))
}
fn number(ir: &Ir, b: NId) -> R<Option<i64>> {
    let t = text(ir, b)?;
    Ok(match marker(t)?.1 {
        Some(n) if n != 0 => Some(n),
        _ => label(t)?.map(|w| w.1),
    })
}
fn goes_on(ir: &Ir, a: NId, b: NId) -> R<bool> {
    Ok(match (number(ir, a)?, number(ir, b)?) {
        (Some(x), Some(y)) => y > x,
        _ => true,
    })
}
fn larger(ir: &Ir, a: NId, b: NId) -> R<bool> {
    Ok(size(ir, a)? > 1.1 * size(ir, b)?)
}
fn annex_kind(k: &Option<Kind>) -> bool {
    k.as_ref().map_or(false, |k| k.fam.as_deref().map_or(false, |f| f.starts_with("annex")))
}
fn add(cx: &mut Cx, b: NId, d: i64) -> R<()> {
    let l = lvl(&cx.ir, b)? + d;
    set_lv(cx, b, l)
}
pub fn rule_samelook(cx: &mut Cx, heads: &[NId]) -> R<()> {
    let n = heads.len();
    let mut opened: Vec<NId> = vec![];
    let mut before: HashMap<i64, NId> = HashMap::new();
    for (i, &b) in heads.iter().enumerate() {
        let lv = lvl(&cx.ir, b)?;
        while let Some(&x) = opened.last() {
            if lvl(&cx.ir, x)? >= lv {
                opened.pop();
            } else {
                break;
            }
        }
        let k = kind(&cx.ir, b)?;
        let annex = annex_kind(&k);
        let p = before.get(&lv).copied();
        if k.is_some() {
            let cont = match p {
                Some(p) => kind(&cx.ir, p)? == k && number(&cx.ir, p)?.is_some() && goes_on(&cx.ir, p, b)?,
                None => false,
            };
            if !cont {
                for j in (0..opened.len()).rev() {
                    let a = opened[j];
                    let ka = kind(&cx.ir, a)?;
                    if ka == k && goes_on(&cx.ir, a, b)? {
                        let mut big = false;
                        for &x in &opened[j + 1..] {
                            if larger(&cx.ir, x, a)? {
                                big = true;
                                break;
                            }
                        }
                        if big {
                            break;
                        }
                        let up = lv - lvl(&cx.ir, a)?;
                        let mut e = i + 1;
                        while e < n && lvl(&cx.ir, heads[e])? > lv {
                            e += 1;
                        }
                        for &x in &heads[i..e] {
                            add(cx, x, -up)?;
                        }
                        opened.truncate(j);
                        break;
                    }
                    if annex_kind(&ka) && !annex {
                        break;
                    }
                }
            }
        }
        opened.push(b);
        let bl = lvl(&cx.ir, b)?;
        before.retain(|&l, _| l <= bl);
        before.insert(bl, b);
    }
    Ok(())
}
fn rule_contents(cx: &mut Cx, heads: &[NId]) -> R<()> {
    for (i, &b) in heads.iter().enumerate() {
        if !f(P::TOC_LABEL, strip(text(&cx.ir, b)?))? {
            continue;
        }
        let bl = lvl(&cx.ir, b)?;
        let mut run = vec![];
        for &x in &heads[i + 1..] {
            if lvl(&cx.ir, x)? <= bl {
                break;
            }
            run.push(x);
        }
        if !run.is_empty() {
            let mut min = i64::MAX;
            for &x in &run {
                min = min.min(lvl(&cx.ir, x)?);
            }
            let up = min - lvl(&cx.ir, b)?;
            for x in run {
                add(cx, x, -up)?;
            }
        }
    }
    Ok(())
}
fn came_first(ir: &Ir, heads: &[NId], kinds: &[Option<Kind>], i: usize, y: &Option<Kind>) -> R<bool> {
    let mut seen = false;
    let il = lvl(ir, heads[i])?;
    for j in (0..i).rev() {
        let jl = lvl(ir, heads[j])?;
        if jl < il && kinds[j] != *y {
            break;
        }
        if kinds[j] == *y {
            seen = true;
        } else if kinds[j] == kinds[i] {
            seen = false;
        }
        if jl < il {
            break;
        }
    }
    Ok(seen)
}
fn skipped(ir: &Ir, b: NId) -> R<bool> {
    Ok((isp(ir, b) && strip(text(ir, b)?).is_empty()) || matches!(ir.get(b, ROLE), Some(Val::Str(r)) if matches!(&**r, "header" | "footer" | "comment" | "note")))
}
fn rule_holds(cx: &mut Cx, heads: &[NId], blocks: &[NId]) -> R<()> {
    let ids: HashMap<NId, usize> = heads.iter().enumerate().map(|(i, &b)| (b, i)).collect();
    let mut kinds = Vec::with_capacity(heads.len());
    for &b in heads {
        kinds.push(kind(&cx.ir, b)?);
    }
    let mut prev: Option<usize> = None;
    let mut direct: HashSet<usize> = HashSet::new();
    let mut pairs: HashSet<(Option<Kind>, Option<Kind>)> = HashSet::new();
    for &b in blocks {
        if skipped(&cx.ir, b)? {
            continue;
        }
        let i = ids.get(&b).copied();
        if let (Some(i), Some(pv)) = (i, prev) {
            if i == pv + 1 {
                let (x, y) = (&kinds[pv], &kinds[i]);
                if let (Some(kx), Some(ky)) = (x, y) {
                    let ir = &cx.ir;
                    if kx != ky && kx.fam.is_some() && (ky.fam.is_some() || number(ir, heads[pv])?.is_some()) && !annex_kind(y) && !larger(ir, b, heads[pv])?
                        && !f(P::TOC_LABEL, strip(text(ir, heads[pv])?))? && !pairs.contains(&(y.clone(), x.clone())) && !came_first(ir, heads, &kinds, pv, y)?
                    {
                        direct.insert(pv);
                        pairs.insert((x.clone(), y.clone()));
                    }
                }
            }
        }
        prev = i;
    }
    let n = heads.len();
    let mut beside: HashMap<i64, HashSet<Option<Kind>>> = HashMap::new();
    for i in 0..n {
        let lv = lvl(&cx.ir, heads[i])?;
        let ka = kinds[i].clone();
        beside.retain(|&l, _| l <= lv);
        let mut held = false;
        if i + 1 < n {
            let l1 = lvl(&cx.ir, heads[i + 1])?;
            held = (l1 == lv || l1 == lv + 1) && (direct.contains(&i) || pairs.contains(&(ka.clone(), kinds[i + 1].clone())));
        }
        if held {
            let kb = kinds[i + 1].clone();
            let down = lvl(&cx.ir, heads[i + 1])? == lv;
            let mut j = i + 1;
            while j < n {
                let xl = lvl(&cx.ir, heads[j])?;
                let kx = &kinds[j];
                if xl < lv || *kx == ka || annex_kind(kx) || (xl == lv && *kx != kb && (!down || beside.get(&lv).map_or(false, |s| s.contains(kx)))) {
                    break;
                }
                if xl == lv || down {
                    let mut e = j + 1;
                    while !down && e < n && lvl(&cx.ir, heads[e])? > lv {
                        e += 1;
                    }
                    for &y in &heads[j..e] {
                        add(cx, y, 1)?;
                    }
                    j = e;
                } else {
                    j += 1;
                }
            }
        }
        beside.entry(lv).or_default().insert(ka);
    }
    Ok(())
}
fn shift(cx: &mut Cx, heads: &[NId], i: usize, by: i64) -> R<()> {
    let mut e = i + 1;
    let lv = lvl(&cx.ir, heads[i])?;
    while e < heads.len() && lvl(&cx.ir, heads[e])? > lv {
        e += 1;
    }
    for &x in &heads[i..e] {
        add(cx, x, by)?;
    }
    Ok(())
}
fn rule_nextnumber(cx: &mut Cx, heads: &[NId]) -> R<()> {
    let mut last: HashMap<Kind, usize> = HashMap::new();
    for (i, &b) in heads.iter().enumerate() {
        let (Some(k), Some(num)) = (kind(&cx.ir, b)?, number(&cx.ir, b)?) else { continue };
        let lv = lvl(&cx.ir, b)?;
        if let Some(&j) = last.get(&k) {
            let nj = number(&cx.ir, heads[j])?;
            let jl = lvl(&cx.ir, heads[j])?;
            let under = |ir: &Ir, from: usize, to: usize, lim: i64| -> R<bool> {
                for &x in heads.get(from..to).unwrap_or(&[]) {
                    if lvl(ir, x)? < lim {
                        return Ok(false);
                    }
                }
                Ok(true)
            };
            if nj == Some(num - 1) && jl > lv && under(&cx.ir, j + 1, i, jl)? {
                let down = jl - lv;
                let mut e = i + 1;
                let mut above: HashMap<i64, Option<Kind>> = HashMap::new();
                for &x in &heads[..j] {
                    let xl = lvl(&cx.ir, x)?;
                    above.retain(|&l, _| l < xl);
                    above.insert(xl, kind(&cx.ir, x)?);
                }
                while e < heads.len() && lvl(&cx.ir, heads[e])? > lv {
                    let same = match above.get(&lvl(&cx.ir, heads[e])?) {
                        Some(v) => *v == kind(&cx.ir, heads[e])?,
                        None => false,
                    };
                    if same {
                        break;
                    }
                    e += 1;
                }
                for &x in &heads[i..e] {
                    add(cx, x, down)?;
                }
            } else if nj == Some(num - 1) && jl < lv && under(&cx.ir, j + 1, i, jl)? {
                shift(cx, heads, i, jl - lv)?;
            } else if nj == Some(num - 2) && jl == lv && k.fam.as_deref().map_or(false, |f| !f.is_empty()) {
                let mut ms = vec![];
                for q in j + 1..i {
                    if marker(text(&cx.ir, heads[q])?)? == (k.fam.clone(), Some(num - 1)) {
                        ms.push(q);
                    }
                }
                if ms.len() == 1 {
                    let q0 = ms[0];
                    let ql = lvl(&cx.ir, heads[q0])?;
                    let mut ok = ql != lv && under(&cx.ir, j + 1, q0, lv)?;
                    if ok {
                        for &x in &heads[q0 + 1..i] {
                            if lvl(&cx.ir, x)? <= lv.min(ql) {
                                ok = false;
                                break;
                            }
                        }
                    }
                    if ok {
                        shift(cx, &heads[..i], q0, lv - ql)?;
                    }
                }
            }
        }
        last.insert(k, i);
    }
    Ok(())
}
fn rule_labels(cx: &mut Cx, heads: &[NId]) -> R<()> {
    let mut last: HashMap<String, usize> = HashMap::new();
    for (i, &b) in heads.iter().enumerate() {
        let Some(k) = label(text(&cx.ir, b)?)? else { continue };
        let lv = lvl(&cx.ir, b)?;
        if let Some(&j) = last.get(&k.0) {
            let lj = label(text(&cx.ir, heads[j])?)?.ok_or_else(|| Bail("label None".into()))?;
            let jl = lvl(&cx.ir, heads[j])?;
            if lj.1 == k.1 - 1 && jl < lv {
                let up = lv - jl;
                let mut e = i + 1;
                while e < heads.len() && lvl(&cx.ir, heads[e])? > lv {
                    e += 1;
                }
                for &x in &heads[i..e] {
                    add(cx, x, -up)?;
                }
            }
        }
        last.insert(k.0, i);
    }
    Ok(())
}
fn rule_tablenames(cx: &mut Cx, heads: &[NId], blocks: &[NId]) -> R<()> {
    let at: HashMap<NId, usize> = heads.iter().enumerate().map(|(i, &b)| (b, i)).collect();
    let mut over = vec![];
    let mut prev: Option<usize> = None;
    for &b in blocks {
        let t = if isp(&cx.ir, b) { join(text(&cx.ir, b)?) } else { String::new() };
        if isp(&cx.ir, b)
            && (t.is_empty() || matches!(cx.ir.get(b, ROLE), Some(Val::Str(r)) if matches!(&**r, "header" | "footer" | "comment" | "note")) || (prev.is_some() && !at.contains_key(&b) && f(P::HL_UNIT, &t)?))
        {
            continue;
        }
        if matches!(t_of(&cx.ir, b)?, "table" | "multi" | "figure") {
            if let Some(p) = prev {
                over.push(p);
            }
        }
        prev = at.get(&b).copied();
    }
    for i in over {
        let a = heads[i];
        let (k, no) = marker(text(&cx.ir, a)?)?;
        if i + 1 == heads.len() || no.is_some() || !matches!(k.as_deref(), None | Some("<") | Some("[")) || cx.ir.gtruthy(a, sym("_tabtitle")) {
            continue;
        }
        let sa = size(&cx.ir, a)?;
        if sa == 0.0 || size(&cx.ir, heads[i + 1])? < sa + 0.4 {
            continue;
        }
        let up = lvl(&cx.ir, heads[i + 1])? - lvl(&cx.ir, a)?;
        let mut e = i + 1;
        while up > 0 && e < heads.len() && lvl(&cx.ir, heads[e])? > lvl(&cx.ir, a)? {
            let l = lvl(&cx.ir, a)?.max(lvl(&cx.ir, heads[e])? - up);
            set_lv(cx, heads[e], l)?;
            e += 1;
        }
    }
    Ok(())
}
pub fn settle(cx: &mut Cx, heads: &[NId], blocks: &[NId]) -> R<()> {
    rule_contents(cx, heads)?;
    for _ in 0..4 {
        let old: Vec<i64> = heads.iter().map(|&b| lvl(&cx.ir, b)).collect::<R<_>>()?;
        rule_holds(cx, heads, blocks)?;
        rule_samelook(cx, heads)?;
        if cx.hc.on("tabnames")? {
            rule_tablenames(cx, heads, blocks)?;
        }
        if cx.hc.on("nextnumber")? {
            rule_nextnumber(cx, heads)?;
        }
        if cx.hc.on("labelrow")? {
            rule_labels(cx, heads)?;
        }
        let new: Vec<i64> = heads.iter().map(|&b| lvl(&cx.ir, b)).collect::<R<_>>()?;
        if old == new {
            break;
        }
    }
    Ok(())
}
pub fn rule_titlebox(cx: &mut Cx, heads: &[NId]) -> R<()> {
    let Some(t) = heads.iter().take(3).position(|&b| cx.ir.gtruthy(b, sym("_tabtitle"))) else { return Ok(()) };
    for &b in &heads[..t] {
        if lvl(&cx.ir, b)? == 1 {
            set_lv(cx, b, 2)?;
        }
    }
    if lvl(&cx.ir, heads[t])? != 1 {
        let up = lvl(&cx.ir, heads[t])? - 1;
        for &b in &heads[t + 1..] {
            if lvl(&cx.ir, b)? <= up + 1 {
                break;
            }
            add(cx, b, -up)?;
        }
        set_lv(cx, heads[t], 1)?;
    }
    let mut first = heads.len();
    for i in t + 1..heads.len() {
        if lvl(&cx.ir, heads[i])? == 1 {
            first = i;
            break;
        }
    }
    for &b in &heads[first..] {
        add(cx, b, 1)?;
    }
    Ok(())
}
pub fn rule_lastannex(cx: &mut Cx, heads: &[NId], blocks: &[NId]) -> R<()> {
    let mut page: Option<i64> = None;
    let mut opens: HashSet<NId> = HashSet::new();
    for &b in blocks {
        if skipped(&cx.ir, b)? {
            continue;
        }
        match cx.ir.get(b, PAGE) {
            None | Some(Val::None) => {}
            Some(Val::Int(p)) => {
                if page.map_or(false, |q| *p > q) {
                    opens.insert(b);
                }
                page = Some(*p);
            }
            Some(_) => return bail("page type"),
        }
    }
    let mut is_annex = vec![];
    for &b in heads {
        let f0 = marker(text(&cx.ir, b)?)?.0.unwrap_or_default();
        is_annex.push(f0 == "annex" || (f0 == "annex<" && m(P::HL_ANNEX_ALONE, strip(text(&cx.ir, b)?))?));
    }
    let mut last: Option<NId> = None;
    for (&a, &b) in is_annex.iter().zip(heads) {
        if a {
            let no = marker(text(&cx.ir, b)?)?.1;
            if let (Some(l), Some(no)) = (last, no) {
                if marker(text(&cx.ir, l)?)?.1 == Some(no - 1) && lvl(&cx.ir, l)? == lvl(&cx.ir, b)? && !opens.contains(&l) {
                    opens.remove(&b);
                }
            }
            last = Some(b);
        }
    }
    let mut ends = vec![];
    for (i, &b) in heads.iter().enumerate() {
        if lvl(&cx.ir, b)? == 1 {
            ends.push(i);
        }
    }
    ends.push(heads.len());
    for w in 0..ends.len().saturating_sub(1) {
        let (top, mut end) = (ends[w], ends[w + 1]);
        let fin = end;
        let _ = fin;
        let mut i = end as i64 - 1;
        while i > top as i64 {
            let u = i as usize;
            i -= 1;
            let lv = lvl(&cx.ir, heads[u])?;
            if !is_annex[u] || (lv > 2 && !opens.contains(&heads[u])) {
                continue;
            }
            let mut under = false;
            for &b in &heads[u + 1..end] {
                if lvl(&cx.ir, b)? <= lv {
                    under = true;
                    break;
                }
            }
            if under {
                break;
            }
            if lv > 2 {
                for &b in &heads[u..end] {
                    add(cx, b, 2 - lv)?;
                }
            }
            end = u;
        }
    }
    Ok(())
}

fn bul(t: &str) -> R<Option<String>> {
    Ok(rx::match_at_start(Rx(S::PATS, S::BULLET_RE), t)?.map(|x| x.group(1).unwrap_or_default()))
}
fn bare(t: &str) -> R<String> {
    let mut at = t.len();
    if let Some(g) = rx::search(px(P::HK_NOTE), t)? {
        let start: String = g.chars[..g.start(0) as usize].iter().collect();
        let u = super::ext_f2b::sub_const(px(P::HK_ASIDE), &start, "")?;
        if rx::findall_count(px(P::HK_LETTER), &u)? >= 2 {
            at = start.len();
        }
    }
    let out = super::ext_f2b::sub_const(px(P::HK_ASIDE), &t[..at], "")?;
    Ok(if out.is_empty() { t.to_string() } else { out })
}
fn marker_ranks(ir: &Ir, seq: &[NId]) -> R<HashMap<String, usize>> {
    let mut order: Vec<String> = vec![];
    let mut left: HashMap<String, Vec<f64>> = HashMap::new();
    let mut first: HashMap<String, usize> = HashMap::new();
    for (i, &b) in seq.iter().enumerate() {
        if !isp(ir, b) {
            continue;
        }
        let Some(g) = bul(text(ir, b)?)? else { continue };
        if !first.contains_key(&g) {
            first.insert(g.clone(), i);
            order.push(g.clone());
        }
        let l = match sub(ir, b, PINFO)? {
            Some(n) => match ir.get(n, LEFT) {
                Some(v) if ir.truthy(v) => numf(v)?,
                _ => 0.0,
            },
            None => 0.0,
        };
        left.entry(g).or_default().push(l);
    }
    let mut usual: HashMap<String, f64> = HashMap::new();
    for (k, v) in &left {
        let mut s = v.clone();
        s.sort_by(|a, b| a.total_cmp(b));
        s.dedup();
        let mut best = (0usize, 0.0);
        for x in s {
            let c = v.iter().filter(|&&y| y == x).count();
            if c > best.0 {
                best = (c, x);
            }
        }
        usual.insert(k.clone(), best.1);
    }
    order.sort_by(|a, b| usual[a].total_cmp(&usual[b]).then(first[a].cmp(&first[b])));
    Ok(order.into_iter().enumerate().map(|(r, k)| (k, r)).collect())
}
fn flow(ir: &Ir, blocks: &[NId]) -> R<Vec<NId>> {
    let mut out = vec![];
    for &b in blocks {
        if !isp(ir, b) || (!ct(ir, b)?.is_empty() && matches!(ir.get(b, ROLE), None | Some(Val::Str(_))) && match ir.get(b, ROLE) {
            None => true,
            Some(Val::Str(r)) => matches!(&**r, "paragraph" | "heading"),
            _ => false,
        }) {
            out.push(b);
        }
    }
    Ok(out)
}
fn head(ir: &Ir, b: NId) -> bool {
    isp(ir, b) && is_head(ir, b)
}
fn glyph(ir: &Ir, b: NId) -> R<Option<String>> {
    if isp(ir, b) {
        bul(&ct(ir, b)?)
    } else {
        Ok(None)
    }
}
fn set_bullet(cx: &mut Cx, b: NId, lv: i64) -> R<()> {
    let h = cx.ir.new_node(vec![(SRC, vstr("bullet")), (sym("fam"), Val::None), (sym("plain"), Val::Bool(false)), (LEVEL, Val::Int(lv))]);
    cx.ir.set(b, HINFO, Val::Node(h));
    cx.ir.pop(b, LIST);
    set_lv(cx, b, lv)
}
pub fn same_class(cx: &mut Cx, blocks: &[NId], cont: &HashMap<NId, i64>) -> R<usize> {
    let l = flow(&cx.ir, blocks)?;
    let ranks = marker_ranks(&cx.ir, &l)?;
    let boxof = |b: NId| cont.get(&b).copied().unwrap_or(0);
    let tops = |g: &str| TOPS.contains(g);
    let holds = |ir: &Ir, j: usize, lv: i64| -> R<bool> {
        let mut n = j + 1;
        while n < l.len() && isp(ir, l[n]) && !head(ir, l[n]) && f(P::HC_UNIT, &ct(ir, l[n])?)? && clen(&ct(ir, l[n])?) <= PRINTED {
            n += 1;
        }
        if n >= l.len() || !isp(ir, l[n]) {
            return Ok(n < l.len());
        }
        let (x, b) = (l[j], l[n]);
        if head(ir, b) {
            return Ok(lvl(ir, b)? > lv);
        }
        if let Some(g) = glyph(ir, b)? {
            let gx = glyph(ir, x)?;
            return Ok(!"*\u{203b}".contains(g.as_str()) && (!tops(&g) || ranks.get(&g).copied().unwrap_or(0) > gx.and_then(|x| ranks.get(&x).copied()).unwrap_or(0)));
        }
        Ok(marker(&ct(ir, b)?)?.0.is_some() || size(ir, x)? >= size(ir, b)? + 0.5 || (flag(ir, x, "bold")? && !flag(ir, b, "bold")?))
    };
    let short = |ir: &Ir, b: NId| -> R<bool> {
        let t = bare(&ct(ir, b)?)?;
        Ok(clen(&t) <= PRINTED && !strip(text(ir, b)?).contains('\n') && !se(P::HC_SENT, &t)?)
    };
    let mut seen: HashSet<usize> = HashSet::new();
    let mut found = 0;
    for i in 0..l.len() {
        let y = l[i];
        let Some(g) = glyph(&cx.ir, y)? else { continue };
        if !tops(&g) || !head(&cx.ir, y) || seen.contains(&i) {
            continue;
        }
        let lv = lvl(&cx.ir, y)?;
        let shut = |ir: &Ir, b: NId| -> R<bool> { Ok(head(ir, b) && (lvl(ir, b)? < lv || (lvl(ir, b)? == lv && glyph(ir, b)?.as_deref() != Some(g.as_str())))) };
        let (mut a, mut e) = (i, i);
        while a > 0 && !shut(&cx.ir, l[a - 1])? {
            a -= 1;
        }
        while e + 1 < l.len() && !shut(&cx.ir, l[e + 1])? {
            e += 1;
        }
        let (sy, by) = (size(&cx.ir, y)?, boxof(y));
        let mut run = vec![];
        for j in a..=e {
            if glyph(&cx.ir, l[j])?.as_deref() == Some(g.as_str()) && (size(&cx.ir, l[j])? - sy).abs() < 0.3 && boxof(l[j]) == by {
                run.push(j);
            }
        }
        seen.extend(run.iter().copied());
        let mut new = vec![];
        for &j in &run {
            let b = l[j];
            if !head(&cx.ir, b) && !cx.ir.gtruthy(b, OUTLINE) && !cx.ir.gtruthy(b, IN_CELL) && short(&cx.ir, b)? && holds(&cx.ir, j, lv)? {
                new.push(j);
            }
        }
        let mut heads = 0;
        let mut same = true;
        for &j in &run {
            if head(&cx.ir, l[j]) {
                heads += 1;
                same &= lvl(&cx.ir, l[j])? == lv;
            }
        }
        if !new.is_empty() && same && 2 * (new.len() + heads) > run.len() {
            for &j in &new {
                set_bullet(cx, l[j], lv)?;
            }
            found += new.len();
        }
    }
    Ok(found)
}
pub fn same_number(cx: &mut Cx, blocks: &[NId], cont: &HashMap<NId, i64>) -> R<usize> {
    let l = flow(&cx.ir, blocks)?;
    let boxof = |b: NId| cont.get(&b).copied().unwrap_or(0);
    let mut runs: Vec<Vec<usize>> = vec![];
    type Key = (String, bool, i64);
    let mut going: Vec<(Key, usize)> = vec![];
    for i in 0..l.len() {
        let b = l[i];
        if !isp(&cx.ir, b) {
            continue;
        }
        let (k, no) = marker(&ct(&cx.ir, b)?)?;
        let mut key = None;
        if let Some(no) = no {
            let k = k.ok_or_else(|| Bail("marker family None".into()))?;
            if !k.starts_with("annex") && !DIVISION.contains(&k.as_str()) {
                let bd = flag(&cx.ir, b, "bold")?;
                key = Some(((k, bd, boxof(b)), no));
            }
        }
        if head(&cx.ir, b) {
            let bl = lvl(&cx.ir, b)?;
            let mut keep = vec![];
            for e in going {
                let other = key.as_ref().map_or(true, |x| x.0 != e.0);
                let mut over = false;
                if other {
                    for &j in &runs[e.1] {
                        if head(&cx.ir, l[j]) && lvl(&cx.ir, l[j])? >= bl {
                            over = true;
                            break;
                        }
                    }
                }
                if !over {
                    keep.push(e);
                }
            }
            going = keep;
        }
        let Some((key, no)) = key else { continue };
        let pos = going.iter().position(|e| e.0 == key);
        let mut run = pos.map(|p| going[p].1);
        if let Some(r) = run {
            let last = l[*runs[r].last().ok_or_else(|| Bail("run empty".into()))?];
            let sl = size(&cx.ir, last)?;
            let ratio = size(&cx.ir, b)? / if sl == 0.0 { 1.0 } else { sl };
            if marker(&ct(&cx.ir, last)?)?.1 != Some(no - 1) || !(0.9 < ratio && ratio < 1.1) {
                run = None;
            }
        }
        let r = match run {
            Some(r) => r,
            None => {
                runs.push(vec![]);
                let r = runs.len() - 1;
                match pos {
                    Some(p) => going[p].1 = r,
                    None => going.push((key, r)),
                }
                r
            }
        };
        runs[r].push(i);
    }
    let mut found = 0;
    for run in &runs {
        let yes: Vec<usize> = run.iter().copied().filter(|&j| head(&cx.ir, l[j])).collect();
        if yes.len() < 2 || 2 * yes.len() < run.len() {
            continue;
        }
        let mut lvs = HashSet::new();
        for &j in &yes {
            lvs.insert(lvl(&cx.ir, l[j])?);
        }
        if lvs.len() > 1 {
            continue;
        }
        let lv = lvl(&cx.ir, l[yes[0]])?;
        for &j in run {
            let b = l[j];
            let Some(&n) = l.get(j + 1) else { continue };
            if head(&cx.ir, b) || cx.ir.gtruthy(b, OUTLINE) || cx.ir.gtruthy(b, IN_CELL) || run.contains(&(j + 1)) {
                continue;
            }
            let t = bare(&ct(&cx.ir, b)?)?;
            if clen(&t) > 3 * PRINTED || se(P::HC_SENT, &t)? {
                continue;
            }
            if head(&cx.ir, n) && lvl(&cx.ir, n)? <= lv {
                let k = marker(&ct(&cx.ir, n)?)?;
                let top = lvl(&cx.ir, n)?;
                if k.1 != Some(1) {
                    continue;
                }
                for e in j + 1..l.len() {
                    if head(&cx.ir, l[e]) {
                        let el = lvl(&cx.ir, l[e])?;
                        if run.contains(&e) || el < top || (el == top && marker(&ct(&cx.ir, l[e])?)?.0 != k.0) {
                            break;
                        }
                        set_lv(cx, l[e], el + lv + 1 - top)?;
                    }
                }
            }
            set_bullet(cx, b, lv)?;
            found += 1;
        }
    }
    Ok(found)
}
pub fn raised(cx: &mut Cx, blocks: &[NId]) -> R<usize> {
    let l = flow(&cx.ir, blocks)?;
    let ranks = marker_ranks(&cx.ir, &l)?;
    let mut mark: Vec<Option<String>> = vec![];
    for &b in &l {
        mark.push(glyph(&cx.ir, b)?);
    }
    let mut at: Vec<(String, Vec<usize>)> = vec![];
    for (i, g) in mark.iter().enumerate() {
        if let Some(g) = g {
            if !TOPS.contains(g.as_str()) && !"-*\u{203b}".contains(g.as_str()) {
                match at.iter_mut().find(|e| e.0 == *g) {
                    Some(e) => e.1.push(i),
                    None => at.push((g.clone(), vec![i])),
                }
            }
        }
    }
    let mut new: HashSet<NId> = HashSet::new();
    for (g, lines) in &at {
        let mut thin = vec![];
        for &i in lines {
            if !flag(&cx.ir, l[i], "bold")? {
                thin.push(size(&cx.ir, l[i])?);
            }
        }
        if thin.len() <= 1 {
            continue;
        }
        let mx = thin.iter().copied().fold(f64::MIN, f64::max);
        for &i in lines {
            let b = l[i];
            let full = ct(&cx.ir, b)?;
            let t = match rx::search(Rx(S::PATS, S::BULLET_RE), &full)? {
                Some(x) => {
                    let s: String = x.chars[..x.start(0) as usize].iter().chain(x.chars[x.end(0) as usize..].iter()).collect();
                    strip(&s).to_string()
                }
                None => strip(&full).to_string(),
            };
            let low = mark.get(i + 1).cloned().flatten();
            if head(&cx.ir, b) || cx.ir.gtruthy(b, IN_CELL) || !flag(&cx.ir, b, "bold")? || size(&cx.ir, b)? < mx + 0.3 || 2 * clen(&t) > PRINTED || se(P::HC_SENT, &t)? || se(P::RAISEDBAD, &t)? {
                continue;
            }
            let Some(low) = low else { continue };
            if TOPS.contains(low.as_str()) || *ranks.get(&low).ok_or_else(|| Bail("KeyError ranks".into()))? <= *ranks.get(g).ok_or_else(|| Bail("KeyError ranks".into()))? {
                continue;
            }
            let sb = size(&cx.ir, b)?;
            let mut over = None;
            for &x in l[..i].iter().rev() {
                if head(&cx.ir, x) && !new.contains(&x) && size(&cx.ir, x)? >= sb {
                    over = Some(x);
                    break;
                }
            }
            let Some(over) = over else { continue };
            let lv = lvl(&cx.ir, over)? + 1;
            for e in i + 1..l.len() {
                if mark[e].as_deref() == Some(g.as_str()) || (head(&cx.ir, l[e]) && (lvl(&cx.ir, l[e])? < lv || size(&cx.ir, l[e])? >= sb)) {
                    break;
                }
                if head(&cx.ir, l[e]) {
                    add(cx, l[e], 1)?;
                }
            }
            set_bullet(cx, b, lv)?;
            new.insert(b);
        }
    }
    Ok(new.len())
}

pub fn cand_filters(cx: &mut Cx, seq: &[NId], paras: &[NId], mut cands: Vec<NId>, box_of: &HashMap<NId, NId>, branks: &HashMap<String, usize>, body: f64) -> R<Vec<NId>> {
    if !cx.hc.fmt_in(&["hwp", "hwpx"]) {
        return Ok(cands);
    }
    if cx.hc.on_cfg("runtype")? {
        let inside = cx.hc.on_cfg("handlines")?;
        let d = running(&cx.ir, seq, &cands, box_of, inside)?;
        drop_cands(cx, &mut cands, &d);
    }
    if cx.hc.on_cfg("itemrun")? {
        let d = items(&cx.ir, seq, &cands, box_of)?;
        drop_cands(cx, &mut cands, &d);
    }
    if cx.hc.on_cfg("closing")? {
        for c in closing(&cx.ir, seq, &cands)? {
            drop_cands(cx, &mut cands, &[c].into_iter().collect());
        }
    }
    if cx.hc.on_cfg("tabnames")? {
        let angle = cx.hc.on_cfg("tabnames2")?;
        let d = captions(&cx.ir, seq, &cands, body, angle)?;
        for &b in paras {
            if cx.ir.gtruthy(b, _RULEA_H) && in_middle(&cx.ir, b, body)? && names_table(&cx.ir, b, angle)? {
                cx.ir.set(b, sym("_tabname"), Val::Bool(true));
            }
        }
        drop_cands(cx, &mut cands, &d);
    }
    if cx.hc.on_cfg("subtitles")? {
        let d = subtitles(&cx.ir, &cands, seq, box_of, body)?;
        drop_cands(cx, &mut cands, &d);
    }
    if cx.hc.on_cfg("sibtitle")? {
        cands = sibling_titles(cx, cands, seq, branks)?;
    }
    Ok(cands)
}
fn drop_cands(cx: &mut Cx, cands: &mut Vec<NId>, d: &HashSet<NId>) {
    if d.is_empty() {
        return;
    }
    for &c in cands.iter() {
        if d.contains(&c) {
            cx.ir.pop(c, HINFO);
        }
    }
    cands.retain(|c| !d.contains(c));
}
type Type = (i64, bool, Option<String>);
fn ty(ir: &Ir, b: NId) -> R<Type> {
    Ok(((size(ir, b)? * 2.0).round_ties_even() as i64, flag(ir, b, "bold")?, font(ir, b)?))
}
fn running(ir: &Ir, seq: &[NId], cands: &[NId], box_of: &HashMap<NId, NId>, inside: bool) -> R<HashSet<NId>> {
    let boxof = |b: NId| box_of.get(&b).copied();
    let free = |b: NId| -> R<bool> {
        Ok(isp(ir, b) && marker(&ct(ir, b)?)?.0.is_none() && !m(P::HC_ASKED, &ct(ir, b)?)? && !ir.gtruthy(b, OUTLINE) && !ir.gtruthy(b, sym("_tabtitle")) && !ir.gtruthy(b, sym("is_title")))
    };
    let mut rows: Vec<Vec<NId>> = vec![];
    let mut row: Vec<NId> = vec![];
    let mut n: HashMap<Type, usize> = HashMap::new();
    let mut inner: HashMap<Type, HashSet<NId>> = HashMap::new();
    let mut above: Option<NId> = None;
    for &b in seq {
        if isp(ir, b) && ct(ir, b)?.is_empty() {
            continue;
        }
        let ok = free(b)?;
        if ok {
            *n.entry(ty(ir, b)?).or_insert(0) += 1;
            let mut inr = se(P::HC_ENDS, &ct(ir, b)?)?;
            if !inr {
                if let Some(a) = above {
                    inr = boxof(a) == boxof(b) && (size(ir, a)? - size(ir, b)?).abs() < 0.3 && !se(P::HC_STOP, &ct(ir, a)?)?;
                }
            }
            if inr {
                inner.entry(ty(ir, b)?).or_default().insert(b);
            }
        }
        above = if ok { Some(b) } else { None };
        if ok && !row.is_empty() {
            let l = row[row.len() - 1];
            if ty(ir, l)? == ty(ir, b)? && boxof(l) == boxof(b) {
                row.push(b);
                continue;
            }
        }
        rows.push(std::mem::take(&mut row));
        if ok {
            row.push(b);
        }
    }
    rows.push(row);
    rows.retain(|r| r.len() >= 4);
    let lines: HashSet<NId> = rows.iter().flatten().copied().collect();
    let mut in_rows: HashMap<Type, usize> = HashMap::new();
    for r in &rows {
        *in_rows.entry(ty(ir, r[0])?).or_insert(0) += r.len();
    }
    let mut txt: HashSet<Type> = n.iter().filter(|(k, v)| 2 * in_rows.get(*k).copied().unwrap_or(0) > **v).map(|(k, _)| k.clone()).collect();
    if inside {
        for (k, v) in &inner {
            let mut mine = vec![];
            for &c in cands {
                if free(c)? && ty(ir, c)? == *k {
                    mine.push(v.contains(&c));
                }
            }
            if v.len() >= 4 && 2 * v.len() > n[k] && 2 * mine.iter().filter(|x| **x).count() >= mine.len() {
                txt.insert(k.clone());
            }
        }
    }
    let mut out = HashSet::new();
    for &c in cands {
        if lines.contains(&c) || (free(c)? && txt.contains(&ty(ir, c)?)) {
            out.insert(c);
        }
    }
    Ok(out)
}
fn names_table(ir: &Ir, b: NId, angle: bool) -> R<bool> {
    let (k, no) = marker(&ct(ir, b)?)?;
    Ok(no.is_none() && !m(P::HC_ANNEXED, &ct(ir, b)?)? && !k.as_deref().map_or(false, |k| k.starts_with("annex")) && (k.as_deref() != Some("<") || angle))
}
fn align_is(ir: &Ir, b: NId, want: &[&str]) -> R<bool> {
    Ok(match sub(ir, b, PINFO)? {
        Some(n) => matches!(ir.get(n, ALIGN), Some(Val::Str(a)) if want.contains(&&**a)),
        None => false,
    })
}
fn in_middle(ir: &Ir, b: NId, body: f64) -> R<bool> {
    let s = size(ir, b)?;
    Ok(align_is(ir, b, &["CENTER"])? && (if s == 0.0 { body } else { s }) <= body + 0.3)
}
fn captions(ir: &Ir, seq: &[NId], cands: &[NId], body: f64, angle: bool) -> R<HashSet<NId>> {
    let mut out = HashSet::new();
    let have: HashSet<NId> = cands.iter().skip(1).copied().collect();
    for (i, &b) in seq.iter().enumerate() {
        if !have.contains(&b) || ir.gtruthy(b, OUTLINE) || ir.gtruthy(b, sym("_tabtitle")) || ir.gtruthy(b, sym("_tsz")) || !in_middle(ir, b, body)? {
            continue;
        }
        let mut n = i + 1;
        while n < seq.len() && isp(ir, seq[n]) {
            let t = ct(ir, seq[n])?;
            if !(t.is_empty() || (f(P::HC_UNIT, &t)? && clen(&t) <= PRINTED && !have.contains(&seq[n]))) {
                break;
            }
            n += 1;
        }
        if n < seq.len() && matches!(t_of(ir, seq[n])?, "table" | "multi" | "figure") && names_table(ir, b, angle)? {
            out.insert(b);
        }
    }
    Ok(out)
}
fn closing(ir: &Ir, seq: &[NId], cands: &[NId]) -> R<Vec<NId>> {
    let have: HashSet<NId> = cands.iter().skip(1).copied().collect();
    let mut l = vec![];
    for &b in seq {
        if !isp(ir, b)
            || (!ct(ir, b)?.is_empty() && match ir.get(b, ROLE) {
                None => true,
                Some(Val::Str(r)) => &**r == "paragraph",
                _ => false,
            })
        {
            l.push(b);
        }
    }
    let n = l.len() as i64;
    let mut i = n - 2;
    while i > (-1).max(n - 6) {
        let u = i as usize;
        i -= 1;
        if !isp(ir, l[u + 1]) || clen(&ct(ir, l[u + 1])?) > PRINTED {
            break;
        }
        if have.contains(&l[u]) && !ir.gtruthy(l[u], OUTLINE) && f(P::HF_DATE, &ct(ir, l[u + 1])?)? {
            return Ok(vec![l[u]]);
        }
    }
    Ok(vec![])
}
fn items(ir: &Ir, seq: &[NId], cands: &[NId], box_of: &HashMap<NId, NId>) -> R<HashSet<NId>> {
    let boxof = |b: NId| box_of.get(&b).copied();
    let have: HashSet<NId> = cands.iter().copied().collect();
    let mut rest = vec![];
    for &b in seq {
        if !isp(ir, b) || !ct(ir, b)?.is_empty() {
            rest.push(b);
        }
    }
    let entry = |b: NId| -> R<(Option<String>, Option<i64>)> {
        let t = ct(ir, b)?;
        if let Some(g) = mat(P::HC_FIRST, &t)? {
            return Ok((Some("1.".into()), Some(g.group(1).unwrap_or_default().parse().map_err(|_| Bail("first number".into()))?)));
        }
        marker(&t)
    };
    let none = |v: Option<&Val>| matches!(v, None | Some(Val::None));
    let near = |a: NId, b: NId| -> bool {
        let (x, y) = (ir.get(a, PAGE), ir.get(b, PAGE));
        none(x) || none(y) || matches!((x, y), (Some(Val::Int(p)), Some(Val::Int(q))) if p == q)
    };
    let mut drop = HashSet::new();
    let mut runs: Vec<Vec<(NId, i64, bool)>> = vec![];
    let mut last: HashMap<(String, i64, Option<NId>), usize> = HashMap::new();
    for (i, &b) in rest.iter().enumerate() {
        let (k, no) = if isp(ir, b) { entry(b)? } else { (None, None) };
        let Some(k) = k else { continue };
        if ir.gtruthy(b, OUTLINE) {
            continue;
        }
        let mut twin = false;
        if let Some(&n) = rest.get(i + 1) {
            twin = isp(ir, n) && boxof(n) == boxof(b) && entry(n)?.0.as_deref() == Some(k.as_str()) && (size(ir, n)? - size(ir, b)?).abs() < 0.3 && near(b, n);
        }
        if k.chars().count() == 1 && TOPS.contains(k.as_str()) {
            if twin && have.contains(&b) {
                drop.insert(b);
            }
        } else if let Some(no) = no {
            if DIVISION.contains(&k.as_str()) {
                continue;
            }
            let key = (k, (size(ir, b)? * 2.0).round_ties_even() as i64, boxof(b));
            let r = match last.get(&key) {
                Some(&r) if no == runs[r][runs[r].len() - 1].1 + 1 => r,
                _ => {
                    runs.push(vec![]);
                    last.insert(key, runs.len() - 1);
                    runs.len() - 1
                }
            };
            let bare = twin && entry(rest[i + 1])?.1 == Some(no + 1);
            runs[r].push((b, no, bare));
        }
    }
    for run in &runs {
        if run.len() > 1 && 2 * run.iter().filter(|x| x.2).count() >= run.len() {
            drop.extend(run.iter().map(|x| x.0).filter(|b| have.contains(b)));
        }
    }
    Ok(drop)
}
fn subtitles(ir: &Ir, cands: &[NId], seq: &[NId], box_of: &HashMap<NId, NId>, body: f64) -> R<HashSet<NId>> {
    let none = HashSet::new();
    if cands.len() < 2 {
        return Ok(none);
    }
    let top = cands[0];
    let have: HashSet<NId> = cands.iter().copied().collect();
    let sz = |b: NId| -> R<f64> {
        let s = size(ir, b)?;
        Ok(if s == 0.0 { body } else { s })
    };
    let face = |b: NId| -> R<(u64, bool, Option<String>)> { Ok((sz(b)?.to_bits(), flag(ir, b, "bold")?, font(ir, b)?)) };
    let align = |b: NId| -> R<Option<String>> {
        Ok(match sub(ir, b, PINFO)? {
            Some(n) => match ir.get(n, ALIGN) {
                Some(Val::Str(a)) => Some(a.to_string()),
                _ => None,
            },
            None => None,
        })
    };
    let mk = |t: &str| -> R<Option<String>> { Ok(marker(t)?.0) };
    let look = |b: NId| -> R<(Option<String>, bool, (u64, bool, Option<String>), Option<String>)> { Ok((mk(text(ir, b)?)?, box_of.contains_key(&b), face(b)?, align(b)?)) };
    let middle = |b: NId| align_is(ir, b, &["CENTER", "RIGHT"]);
    let whole = |b: NId| -> R<bool> {
        let t = join(text(ir, b)?);
        Ok(t.chars().last().map_or(true, |c| ">\u{3009}\u{ff1e}\u{300b}\u{226b}]\u{ff3d}\u{3011}".contains(c)))
    };
    let Some(at) = seq.iter().position(|&b| b == top) else { return Ok(none) };
    let bx = box_of.get(&top).copied();
    let pg = |b: NId| -> Option<i64> {
        match ir.get(b, PAGE) {
            Some(Val::Int(p)) => Some(*p),
            _ => None,
        }
    };
    let page = match bx {
        Some(x) if pg(top).is_none() => pg(x),
        _ => pg(top),
    };
    let k = mk(text(ir, top)?)?;
    let first = k.is_none() || (matches!(k.as_deref(), Some("<") | Some("[")) && !whole(top)?);
    if !first || !(middle(top)? || bx.is_some()) || sz(top)? < 1.15 * body {
        return Ok(none);
    }
    let mut out = vec![];
    let mut wait: Vec<NId> = vec![];
    for &b in &seq[at + 1..] {
        if !isp(ir, b) {
            break;
        }
        let t = join(text(ir, b)?);
        if t.is_empty() {
            continue;
        }
        let own = box_of.get(&b).copied();
        let inside = own.is_some() && own == bx;
        if (!inside && (own.is_some() || pg(b) != page)) || f(P::TOC_LABEL, &t)? || ir.gtruthy(b, sym("_tabtitle")) {
            break;
        }
        if have.contains(&b) {
            let k = mk(&t)?;
            let ok = k.is_none() || (inside && matches!(k.as_deref(), Some("\u{25c7}") | Some("\u{25c6}")));
            if sz(b)? >= sz(top)? || !ok || ir.gtruthy(b, OUTLINE) {
                break;
            }
            wait.push(b);
            if inside || middle(b)? {
                let mut all = inside;
                if !all {
                    all = true;
                    for &x in &wait {
                        all &= face(x)? == face(b)?;
                    }
                }
                if all {
                    out.append(&mut wait);
                }
                wait.clear();
            }
        } else if !(inside || middle(b)?) || clen(&t) > 100 {
            break;
        }
    }
    let ids: HashSet<NId> = out.iter().copied().collect();
    let mut others = HashSet::new();
    for &c in &cands[1..] {
        if !ids.contains(&c) {
            others.insert(look(c)?);
        }
    }
    let mut res = HashSet::new();
    for b in out {
        if !others.contains(&look(b)?) {
            res.insert(b);
        }
    }
    Ok(res)
}
fn sibling_titles(cx: &mut Cx, cands: Vec<NId>, seq: &[NId], ranks: &HashMap<String, usize>) -> R<Vec<NId>> {
    type Look = (String, i64, bool, Option<String>);
    let have: HashSet<NId> = cands.iter().copied().collect();
    let mut yes: HashMap<Look, usize> = HashMap::new();
    let mut no: Vec<(Look, Vec<(usize, NId)>)> = vec![];
    for (i, &b) in seq.iter().enumerate() {
        let ir = &cx.ir;
        let ok = isp(ir, b)
            && !ir.gtruthy(b, IN_CELL)
            && match ir.get(b, ROLE) {
                None => true,
                Some(Val::Str(r)) => &**r == "paragraph",
                _ => false,
            };
        if !ok {
            continue;
        }
        let Some(g) = bul(text(ir, b)?)? else { continue };
        let s = size(ir, b)?;
        if s == 0.0 {
            continue;
        }
        let k = (g, (s * 2.0).round_ties_even() as i64, flag(ir, b, "bold")?, font(ir, b)?);
        if have.contains(&b) {
            *yes.entry(k).or_insert(0) += 1;
        } else {
            match no.iter_mut().find(|e| e.0 == k) {
                Some(e) => e.1.push((i, b)),
                None => no.push((k, vec![(i, b)])),
            }
        }
    }
    let mut add = vec![];
    for (k, lines) in &no {
        let ny = yes.get(k).copied().unwrap_or(0);
        if ny < 2 {
            continue;
        }
        let mut good = vec![];
        for &(i, b) in lines {
            let t = strip(text(&cx.ir, b)?).to_string();
            if clen(&t) > PRINTED || t.contains('\n') {
                continue;
            }
            let full = text(&cx.ir, b)?.to_string();
            let body = match rx::search(Rx(S::PATS, S::BULLET_RE), &full)? {
                Some(x) => x.chars[..x.start(0) as usize].iter().chain(x.chars[x.end(0) as usize..].iter()).collect::<String>(),
                None => full.clone(),
            };
            let body = strip(&body).to_string();
            let srx = |i| Rx(S::PATS, i);
            if rx::is_search(srx(109), &body)?
                || rx::is_match(srx(159), &body)?
                || rx::is_search(srx(S::_TOPIC_CLAUSE), &body)?
                || rx::is_search(srx(S::SENT_END), &body)?
                || rx::is_search(srx(S::NOMINAL_END), &body)?
                || super::fam_f2b::label_colon(&body)?
                || super::fam_f2b::bhead_kv(cx, &body)?
            {
                continue;
            }
            let ir = &cx.ir;
            let child = match super::fam_f2b::next_content(ir, seq, i)? {
                None => false,
                Some(n) if !isp(ir, n) => true,
                Some(n) => match bul(text(ir, n)?)? {
                    Some(g2) => {
                        let g1 = bul(text(ir, seq[i])?)?.ok_or_else(|| Bail("no bullet".into()))?;
                        ranks.get(&g2).copied().unwrap_or(0) > ranks.get(&g1).copied().unwrap_or(0)
                    }
                    None => rx::is_match(srx(S::_CIRC_ENUM), text(ir, n)?)?,
                },
            };
            if child {
                good.push(b);
            }
        }
        if ny + good.len() > lines.len() {
            add.extend(good);
        }
    }
    add.retain(|&b| {
        let ir = &cx.ir;
        !ir.gtruthy(b, OUTLINE) && matches!(text(ir, b).ok().and_then(|t| bul(t).ok().flatten()), Some(g) if TOPS.contains(g.as_str()))
    });
    if add.is_empty() {
        return Ok(cands);
    }
    for &b in &add {
        let t = text(&cx.ir, b)?;
        let t = super::ext_f2b::sub_const(Rx(S::PATS, 58), t, " ")?;
        let t = strip(&t).to_string();
        cx.ir.set(b, TEXT, vstr(&t));
        let h = cx.ir.new_node(vec![(SRC, vstr("bullet")), (sym("fam"), Val::None), (sym("plain"), Val::Bool(false))]);
        cx.ir.set(b, HINFO, Val::Node(h));
    }
    let order: HashMap<NId, usize> = seq.iter().enumerate().map(|(n, &b)| (b, n)).collect();
    let mut all = cands;
    all.extend(add);
    all.sort_by_key(|c| order.get(c).copied().unwrap_or(0));
    Ok(all)
}
pub fn ranks_vec(ir: &Ir, seq: &[NId]) -> R<Vec<(String, usize)>> {
    let mut v: Vec<(String, usize)> = marker_ranks(ir, seq)?.into_iter().collect();
    v.sort_by_key(|e| e.1);
    Ok(v)
}

type Line = (NId, Option<i64>, bool);
fn lines_of(ir: &Ir, bl: LId) -> R<Vec<Line>> {
    fn walk(ir: &Ir, bl: LId, page: Option<i64>, tab: bool, out: &mut Vec<Line>) -> R<()> {
        for v in ir.list(bl) {
            let Val::Node(b) = v else { return bail("block type") };
            let b = *b;
            let pg = match ir.get(b, PAGE) {
                Some(Val::Int(p)) => Some(*p),
                None | Some(Val::None) => page,
                Some(_) => return bail("page type"),
            };
            match t_of(ir, b)? {
                "p" => {
                    if !strip(text(ir, b)?).is_empty() && !matches!(ir.get(b, ROLE), Some(Val::Str(r)) if matches!(&**r, "header" | "footer" | "comment" | "note")) {
                        out.push((b, pg, tab));
                    }
                }
                "box" => {
                    if let Some(Val::List(k)) = ir.get(b, KIDS) {
                        walk(ir, *k, pg, tab, out)?;
                    }
                }
                "table" => {
                    let Some(Val::List(rows)) = ir.get(b, ROWS) else { return bail("table rows") };
                    for row in ir.list(*rows) {
                        let Val::List(row) = row else { return bail("row type") };
                        for c in ir.list(*row) {
                            let Val::Node(c) = c else { return bail("cell type") };
                            if let Some(Val::List(k)) = ir.get(*c, KIDS) {
                                walk(ir, *k, pg, true, out)?;
                            }
                        }
                    }
                }
                _ => {}
            }
        }
        Ok(())
    }
    let mut out = vec![];
    walk(ir, bl, None, false, &mut out)?;
    Ok(out)
}
fn norm(t: &str) -> String {
    t.chars().filter(|c| crate::pyuni::isalnum(c)).flat_map(|c| c.to_lowercase()).collect()
}
fn cut_tail(t: &str) -> R<(String, String, bool)> {
    let s = join(t);
    let cut = super::ext_f2b::sub_const(px(P::HF_TAIL), &s, "")?;
    let named = cut != s && clen(&norm(&cut)) >= 2;
    Ok((s, cut, named))
}
fn names_page(ir: &Ir, l: &Line) -> R<bool> {
    let (s, _, named) = cut_tail(text(ir, l.0)?)?;
    Ok(!l.2 && clen(&s) <= 90 && named)
}
fn contents(cx: &mut Cx, lines: &[Line]) -> R<()> {
    let mut keys = vec![];
    for l in lines {
        keys.push(norm(text(&cx.ir, l.0)?));
    }
    let last: HashMap<&str, usize> = keys.iter().enumerate().filter(|(_, k)| !k.is_empty()).map(|(i, k)| (k.as_str(), i)).collect();
    for (i, &(b, mut page, tab)) in lines.iter().enumerate() {
        if tab || !f(P::TOC_LABEL, strip(text(&cx.ir, b)?))? {
            continue;
        }
        let mut run = vec![];
        let mut seen: HashSet<String> = HashSet::new();
        for j in i + 1..lines.len() {
            let (p, pg, t) = lines[j];
            let (s, cut, named) = cut_tail(text(&cx.ir, p)?)?;
            let key = if named { norm(&cut) } else { keys[j].clone() };
            let mut over = false;
            for x in lines.iter().take((j + 3).min(lines.len())).skip(j + 1) {
                if x.1 == pg && names_page(&cx.ir, x)? {
                    over = true;
                    break;
                }
            }
            if t || clen(&s) > 90 || !(named || over || last.get(key.as_str()).map_or(false, |&v| v > j)) {
                break;
            }
            if !named && (seen.contains(&key) || (!over && !run.is_empty() && pg.is_some() && page.is_some() && pg != page)) {
                break;
            }
            run.push(p);
            seen.insert(key);
            page = pg;
        }
        if run.len() >= 2 {
            for p in run {
                cx.ir.set(p, _TOCTAB, Val::Bool(true));
                cx.ir.set(p, TOC_LINE, Val::Bool(true));
            }
        }
    }
    Ok(())
}
fn covers(cx: &mut Cx, lines: &[Line], body: f64) -> R<()> {
    let mut pages: std::collections::BTreeMap<i64, Vec<NId>> = Default::default();
    for &(b, pg, _) in lines {
        if let Some(pg) = pg {
            pages.entry(pg).or_default().push(b);
        }
    }
    for ls in pages.values() {
        let sz = |ir: &Ir, b: NId| -> R<f64> {
            let s = size(ir, b)?;
            Ok(if s == 0.0 { body } else { s })
        };
        let mut free = vec![];
        for &b in ls {
            let t = text(&cx.ir, b)?;
            if !m(P::HF_ANNEX, t)? && !m(P::HF_NUMBERED, strip(t))? && !f(P::TOC_LABEL, strip(t))? {
                free.push(b);
            }
        }
        if ls.len() > 12 || free.len() < 2 {
            continue;
        }
        let ir = &cx.ir;
        let mut long = false;
        let mut toc = false;
        let mut small = 0;
        for &b in ls {
            long |= clen(&join(text(ir, b)?)) > 80;
            toc |= ir.gtruthy(b, TOC_LINE);
            small += (sz(ir, b)? <= 1.05 * body) as usize;
        }
        let mut sizes = vec![];
        for &b in &free {
            sizes.push(sz(ir, b)?);
        }
        let mx = |v: &[f64]| v.iter().copied().fold(f64::MIN, f64::max);
        if long || mx(&sizes) < 1.6 * body || toc || small * 2 >= ls.len() {
            continue;
        }
        let mut day = None;
        for (i, &b) in free.iter().enumerate() {
            if f(P::HF_DATE, &join(text(ir, b)?))? {
                day = Some(i);
                break;
            }
        }
        let zlen = match day {
            Some(d) if d > 0 && mx(&sizes[..d]) >= 1.4 * body => d,
            _ => free.len(),
        };
        let top = mx(&sizes[..zlen]);
        let at = sizes[..zlen].iter().position(|&s| s == top).ok_or_else(|| Bail("no top".into()))?;
        let dayt = day.map_or(false, |d| d != 0);
        let mut mark = vec![];
        for (i, &b) in free.iter().enumerate() {
            if (i >= zlen || sizes[i] < if i < at || dayt { 0.8 * top } else { top - 0.5 }) && !ir.gtruthy(b, OUTLINE) {
                mark.push(b);
            }
        }
        for b in mark {
            cx.ir.set(b, sym("_cover"), Val::Bool(true));
        }
    }
    Ok(())
}
fn letter(cx: &mut Cx, lines: &[Line]) -> R<()> {
    let mut a = None;
    for (i, l) in lines.iter().take(12).enumerate() {
        if !l.2 && m(P::LT_ADDRESSEE, text(&cx.ir, l.0)?)? {
            a = Some(i);
            break;
        }
    }
    let Some(a) = a else { return Ok(()) };
    let mut s = None;
    for i in a + 1..(a + 5).min(lines.len()) {
        if !lines[i].2 && m(P::LT_SUBJECT, text(&cx.ir, lines[i].0)?)? {
            s = Some(i);
            break;
        }
    }
    let Some(s) = s else { return Ok(()) };
    if clen(&join(text(&cx.ir, lines[s].0)?)) > 200 {
        return Ok(());
    }
    cx.ir.set(lines[s].0, sym("_tabtitle"), Val::Bool(true));
    cx.ir.set(lines[s].0, sym("_subject"), Val::Bool(true));
    let mut names: Vec<NId> = lines[..a].iter().filter(|l| !l.2).map(|l| l.0).collect();
    let mut ok = lines.len();
    for i in s + 1..lines.len() {
        if m(P::LT_APPROVAL, text(&cx.ir, lines[i].0)?)? {
            ok = i;
            break;
        }
    }
    let mut end = None;
    let mut i = ok as i64 - 1;
    while i > s as i64 {
        if se(P::LT_END, text(&cx.ir, lines[i as usize].0)?)? {
            end = Some(i as usize);
            break;
        }
        i -= 1;
    }
    let part: &[Line] = if let Some(e) = end {
        let p = &lines[(e + 1).min(ok)..ok];
        &p[..p.len().min(if ok < lines.len() { 4 } else { 1 })]
    } else if ok < lines.len() {
        &lines[ok - 1..ok]
    } else {
        &[]
    };
    for l in part {
        if !l.2 && clen(&join(text(&cx.ir, l.0)?)) <= 40 {
            names.push(l.0);
        }
    }
    for b in names {
        cx.ir.set(b, sym("_cover"), Val::Bool(true));
        cx.ir.set(b, sym("_office"), Val::Bool(true));
    }
    Ok(())
}
pub fn front_mark(cx: &mut Cx, blocks: LId, body: f64) -> R<()> {
    if cx.hc.on_cfg("hwpfront")? && cx.hc.fmt_in(&["hwp", "hwpx"]) {
        let lines = lines_of(&cx.ir, blocks)?;
        if cx.hc.on_cfg("letter")? {
            letter(cx, &lines)?;
        }
        contents(cx, &lines)?;
        covers(cx, &lines, body)?;
    }
    if cx.hc.on_cfg("letterx")? && cx.hc.fmt_in(&["docx", "doc", "odt"]) {
        let lines = lines_of(&cx.ir, blocks)?;
        letter(cx, &lines)?;
    }
    Ok(())
}

const DRAWN_FROM: &str = "\u{2610}\u{25a2}\u{2b1c}\u{25ca}\u{2662}\u{2b26}\u{2b1b}\u{25fe}\u{ffed}\u{25fd}\u{25b4}\u{25be}\u{25b5}\u{25bf}\u{2024}\u{2027}\u{318d}\u{30fb}\u{22c5}";
const DRAWN_TO: &str = "\u{25a1}\u{25a1}\u{25a1}\u{25c7}\u{25c7}\u{25c7}\u{25a0}\u{25aa}\u{25aa}\u{25ab}\u{25b8}\u{25b8}\u{25b8}\u{25b8}\u{b7}\u{b7}\u{b7}\u{b7}\u{b7}";
fn drawn(c: char) -> Option<char> {
    DRAWN_FROM.chars().position(|x| x == c).and_then(|i| DRAWN_TO.chars().nth(i))
}
fn glyph_flow(ir: &crate::tir::ir::Ir, l: crate::tir::ir::LId, out: &mut Vec<crate::tir::ir::NId>) -> crate::util::R<()> {
    use crate::tir::ir::Val;
    for v in ir.list(l) {
        let Val::Node(b) = v else { return crate::tir::ir::bail("block type") };
        match ir.get(*b, crate::tir::sym::T) {
            Some(Val::Str(t)) if &**t == "box" => match ir.get(*b, crate::tir::sym::KIDS) {
                Some(Val::List(k)) => glyph_flow(ir, *k, out)?,
                None => {}
                _ => return crate::tir::ir::bail("kids type"),
            },
            Some(Val::Str(t)) if &**t == "p" => out.push(*b),
            _ => {}
        }
    }
    Ok(())
}
pub fn read_glyphs(ir: &mut crate::tir::ir::Ir, l: crate::tir::ir::LId) -> crate::util::R<()> {
    use crate::tir::ir::Val;
    let mut ps = vec![];
    glyph_flow(ir, l, &mut ps)?;
    for b in ps {
        let t = match ir.get(b, crate::tir::sym::TEXT) {
            Some(Val::Str(s)) => s.to_string(),
            _ => continue,
        };
        let Some(c) = t.trim_start_matches(crate::util::is_space).chars().next() else { continue };
        if let Some(to) = drawn(c) {
            if t.chars().filter(|&x| x == c).count() == 1 && crate::util::strip(&t).chars().count() > 1 {
                ir.set(b, crate::tir::sym::sym("_glyph"), Val::Str(c.to_string().as_str().into()));
                ir.set(b, crate::tir::sym::TEXT, Val::Str(t.replacen(c, &to.to_string(), 1).as_str().into()));
            }
        }
    }
    Ok(())
}
pub fn write_glyphs(ir: &mut crate::tir::ir::Ir, l: crate::tir::ir::LId) -> crate::util::R<()> {
    use crate::tir::ir::Val;
    let mut ps = vec![];
    glyph_flow(ir, l, &mut ps)?;
    for b in ps {
        let Some(Val::Str(c)) = ir.pop(b, crate::tir::sym::sym("_glyph")) else { continue };
        let t = match ir.get(b, crate::tir::sym::TEXT) {
            Some(Val::Str(s)) => s.to_string(),
            _ => continue,
        };
        let Some(c) = c.chars().next() else { continue };
        let Some(to) = drawn(c) else { continue };
        if !ir.gtruthy(b, crate::tir::sym::LIST) && t.trim_start_matches(crate::util::is_space).starts_with(to) {
            ir.set(b, crate::tir::sym::TEXT, Val::Str(t.replacen(to, &c.to_string(), 1).as_str().into()));
        }
    }
    Ok(())
}

fn is_alnum_or_open(k: &str) -> bool {
    k.chars().next().map_or(false, |c| crate::pyuni::isalnum(c) || "(\u{2460}\u{2776}\u{2780}\u{278a}".contains(c))
}
fn band_numbered(t: &str) -> crate::util::R<bool> {
    let k = marker(t)?.0;
    Ok(match k.as_deref() {
        None | Some("annex") | Some("annex<") | Some("<") | Some("[") => false,
        Some(k) => is_alnum_or_open(k),
    })
}
fn band_len(t: &str) -> crate::util::R<usize> {
    Ok(crate::tir::ext_f2b::sub_const(px(P::HB_ASIDE), t, "")?.chars().count())
}
fn band_full(p: usize, t: &str) -> crate::util::R<bool> {
    rx::is_full(px(p), t)
}
fn band_of_box(text: &str) -> crate::util::R<bool> {
    let mut lines = vec![];
    for x in crate::util::strip(text).split('\n') {
        if !crate::util::strip(x).is_empty() {
            let a = crate::tir::ext_f2b::sub_const(px(P::HB_ASIDE), x, "")?;
            lines.push(crate::util::strip(&a).chars().count());
        }
    }
    Ok(band_numbered(text)? && (lines.len() == 1 && lines[0] <= 60 || lines.len() == 2 && lines[0].max(lines[1]) <= 45))
}
fn band_of_row(cells: &[String]) -> crate::util::R<Option<&'static str>> {
    let first = crate::util::strip(&cells[0]).to_string();
    let k = marker(&cells[0])?.0;
    if first.is_empty() || band_full(P::HB_GLYPH, &first)? || matches!(k.as_deref(), Some("annex") | Some("annex<")) {
        return Ok(None);
    }
    if cells.len() == 1 {
        return Ok(band_of_box(&first)?.then_some("title"));
    }
    if band_full(P::HB_ORD, &first)? || band_numbered(&first)? {
        return Ok((cells.len() == 2 && band_len(&cells.join(" "))? <= 60).then_some("title"));
    }
    Ok(Some(if cells.len() == 2 { "label" } else { "row" }))
}
pub fn band_class(cx: &mut Cx, kids: &[crate::tir::ir::Val], full: &[NId], kind: &str) -> crate::util::R<()> {
    use crate::tir::ir::{bail, Val};
    let mut ps: Vec<NId> = vec![];
    let mut isp: Vec<bool> = vec![];
    for k in kids {
        let Val::Node(n) = k else { return bail("band kid") };
        let p = matches!(cx.ir.get(*n, crate::tir::sym::T), Some(Val::Str(t)) if &**t == "p");
        if !p || !crate::util::strip(cx.ir.str_or(*n, crate::tir::sym::TEXT, "")?).is_empty() {
            ps.push(*n);
            isp.push(p);
        }
    }
    let mut cells = vec![];
    for &c in full {
        cells.push(crate::tir::fam_tables::cell_text(&cx.ir, c)?);
    }
    let key = crate::tir::sym::sym("_band");
    if full.len() == 3 && !crate::util::strip(&cells[1]).is_empty() && crate::util::strip(&cells[0]).is_empty() && crate::util::strip(&cells[2]).is_empty() {
        if isp.iter().filter(|&&p| p).count() >= 2 {
            for (i, &p) in ps.iter().enumerate() {
                if isp[i] {
                    cx.ir.set(p, key, Val::Str("card".into()));
                }
            }
        }
        return Ok(());
    }
    if ps.is_empty() || isp.iter().any(|&p| !p) || ps.iter().any(|&n| cx.ir.gtruthy(n, crate::tir::sym::LIST) || cx.ir.gtruthy(n, crate::tir::sym::sym("masthead"))) {
        return Ok(());
    }
    if cells.is_empty() {
        return bail("band without cells");
    }
    let k = if kind == "row1" || ps.len() == 1 {
        if full.len() > 1 {
            band_of_row(&cells)?
        } else {
            band_of_box(cx.ir.str_or(ps[0], crate::tir::sym::TEXT, "")?)?.then_some("title")
        }
    } else {
        let k = if full.len() == 2 && cells[0].chars().count() <= 12 { band_of_row(&cells)? } else { None };
        k.filter(|k| *k == "label")
    };
    if let Some(k) = k {
        for &p in &ps {
            cx.ir.set(p, key, Val::Str(k.into()));
        }
    }
    Ok(())
}
pub fn ends_page(ir: &crate::tir::ir::Ir, seq: &[NId], i: usize, later: bool) -> crate::util::R<bool> {
    use crate::tir::ir::Val;
    let page = |x: NId| match ir.get(x, crate::tir::sym::PAGE) {
        Some(Val::Int(p)) => Some(*p),
        _ => None,
    };
    let start = page(seq[i]);
    for &x in &seq[i..] {
        if later {
            if let (Some(a), Some(b)) = (start, page(x)) {
                if b > a {
                    return Ok(true);
                }
            }
        }
        let t = match ir.get(x, crate::tir::sym::T) {
            Some(Val::Str(t)) => t.to_string(),
            _ => String::new(),
        };
        let ok = t == "figure" || t == "p" && (ir.str_or(x, crate::tir::sym::sym("_band"), "")? == "card" || crate::util::strip(ir.str_or(x, crate::tir::sym::TEXT, "")?).is_empty());
        if !ok {
            return Ok(false);
        }
    }
    Ok(true)
}

// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use super::cssbox::*;
use super::dom::*;
use super::rxs;
use crate::util::{is_space, strip, Bail, R};
use std::collections::HashMap;

const LONGEST: usize = 24;
const MEDIA: &str = r"@media[^{]*\{(?:[^{}]*\{[^{}]*\})*[^{}]*\}";
const PSEUDO: &str = r"::?(before|after)\s*$";
const HANGUL: &str = "\u{ac00}\u{b098}\u{b2e4}\u{b77c}\u{b9c8}\u{bc14}\u{c0ac}\u{c544}\u{c790}\u{cc28}\u{ce74}\u{d0c0}\u{d30c}\u{d558}";

fn prop(p: &str) -> bool {
    matches!(p, "content" | "counter-reset" | "counter-increment" | "counter-set" | "display" | "visibility")
}
fn written(n: i64, style: Option<&str>) -> R<String> {
    let style = super::utl::lower(style.filter(|s| !s.is_empty()).unwrap_or("decimal"))?;
    if n.abs() > 1_000_000 {
        return Err(Bail("csscount: huge number".into()));
    }
    if style == "decimal-leading-zero" {
        return Ok(format!("{:02}", n));
    }
    let upper = style.starts_with("upper");
    if n > 0 && (style.ends_with("-alpha") || style.ends_with("-latin")) {
        let (mut s, mut n) = (String::new(), n);
        while n > 0 {
            let k = (n - 1) % 26;
            n = (n - 1) / 26;
            s.insert(0, (b'a' + k as u8) as char);
        }
        return Ok(if upper { s.to_ascii_uppercase() } else { s });
    }
    if 0 < n && n < 4000 && style.ends_with("-roman") {
        let (mut s, mut n) = (String::new(), n);
        for (v, c) in [(1000, "m"), (900, "cm"), (500, "d"), (400, "cd"), (100, "c"), (90, "xc"), (50, "l"), (40, "xl"), (10, "x"), (9, "ix"), (5, "v"), (4, "iv"), (1, "i")] {
            for _ in 0..n / v {
                s.push_str(c);
            }
            n %= v;
        }
        return Ok(if upper { s.to_ascii_uppercase() } else { s });
    }
    if style == "hangul" && 0 < n && n <= 14 {
        return Ok(HANGUL.chars().nth(n as usize - 1).unwrap().to_string());
    }
    Ok(n.to_string())
}
fn names(v: Option<&String>, default: i64) -> R<Vec<(String, i64)>> {
    let mut out: Vec<(String, i64)> = vec![];
    for w in v.map_or("", |s| s.as_str()).split(is_space).filter(|w| !w.is_empty()) {
        if rxs::p_full(r"[+-]?\d+", 0, w)? {
            if let Some(x) = out.last_mut() {
                x.1 = w.parse::<i64>().map_err(|_| Bail("csscount: int".into()))?;
            }
        } else if super::utl::lower(w)? != "none" {
            out.push((w.to_string(), default));
        }
    }
    Ok(out)
}
type Props = HashMap<String, String>;
struct Rule {
    spec: (usize, usize, usize),
    chain: Chain,
    pseudo: Option<String>,
    decls: Vec<(String, String, bool)>,
}
fn of(rules: &[Rule], d: &Dom, el: Id, pseudo: Option<&str>) -> R<Props> {
    let mut out = Props::new();
    let mut strong: std::collections::HashSet<String> = Default::default();
    let mut apply = |decls: &[(String, String, bool)], out: &mut Props| {
        for (p, v, imp) in decls {
            if *imp || !strong.contains(p) {
                out.insert(p.clone(), v.clone());
                if *imp {
                    strong.insert(p.clone());
                }
            }
        }
    };
    for r in rules {
        if r.pseudo.as_deref() == pseudo && matches(d, el, &r.chain)? {
            apply(&r.decls, &mut out);
        }
    }
    if pseudo.is_none() {
        let st = d.attr(el, "style").unwrap_or("");
        if !st.is_empty() {
            let own: Vec<_> = parse_decls(st)?.into_iter().filter(|x| prop(&x.0)).collect();
            apply(&own, &mut out);
        }
    }
    Ok(out)
}
type Scopes = Vec<(String, Vec<(Id, i64, Id)>)>;
fn scope<'a>(s: &'a mut Scopes, name: &str) -> R<&'a mut Vec<(Id, i64, Id)>> {
    let i = match s.iter().position(|x| x.0 == name) {
        Some(i) => i,
        None => {
            if s.len() > 100 {
                return Err(Bail("csscount: many counters".into()));
            }
            s.push((name.to_string(), vec![]));
            s.len() - 1
        }
    };
    Ok(&mut s[i].1)
}
fn count(props: &Props, el: Id, home: Id, scopes: &mut Scopes) -> R<()> {
    for (name, v) in names(props.get("counter-reset"), 0)? {
        let have = scope(scopes, &name)?;
        if have.last().map_or(false, |h| h.0 == home) {
            have.pop();
        }
        have.push((home, v, el));
        if have.len() > 300 {
            return Err(Bail("csscount: deep".into()));
        }
    }
    for (p, default) in [("counter-increment", 1), ("counter-set", 0)] {
        for (name, v) in names(props.get(p), default)? {
            let have = scope(scopes, &name)?;
            if have.is_empty() {
                have.push((home, 0, el));
            }
            let last = have.last_mut().unwrap();
            last.1 = if p == "counter-increment" { last.1.checked_add(v).ok_or_else(|| Bail("csscount: overflow".into()))? } else { v };
        }
    }
    Ok(())
}
fn label(content: &str, scopes: &Scopes) -> R<Option<(String, bool)>> {
    const PIECE: &str = r#""((?:[^"\\]|\\.)*)"|'((?:[^'\\]|\\.)*)'|(counters?)\(\s*([\w-]+)\s*(?:,\s*(?:"([^"]*)"|'([^']*)')\s*)?(?:,\s*([\w-]+)\s*)?\)|(\S+)"#;
    let re = rxs::pat(PIECE, 0)?;
    let ch = rxs::chars(content);
    let (mut out, mut counted, mut pos) = (String::new(), false, 0usize);
    while pos <= ch.len() {
        let m = match re.exec(&ch, pos, crate::structure::re::Mode::Search, false).map_err(|_| Bail("regex step limit".into()))? {
            Some(m) => m,
            None => break,
        };
        pos = (m[1] as usize).max(pos + 1);
        let g = |i| rxs::sub_chars(&ch, &m, i);
        if let Some(s) = g(1).or_else(|| g(2)) {
            out.push_str(&unesc(&s)?);
        } else if let Some(kind) = g(3) {
            let name = g(4).unwrap_or_default();
            let mut have: Vec<i64> = scopes.iter().find(|x| x.0 == name).map_or(vec![], |x| x.1.iter().map(|h| h.1).collect());
            if have.is_empty() {
                have.push(0);
            }
            counted = true;
            let style = g(7);
            if kind == "counters" {
                let sep = g(5).filter(|s| !s.is_empty()).or_else(|| g(6)).unwrap_or_default();
                let mut v = vec![];
                for n in have {
                    v.push(written(n, style.as_deref())?);
                }
                out.push_str(&v.join(&sep));
            } else {
                out.push_str(&written(*have.last().unwrap(), style.as_deref())?);
            }
        } else {
            return Ok(None);
        }
        if out.len() > 2000 {
            break;
        }
    }
    Ok(Some((out.chars().filter(|&c| !('\u{e000}'..='\u{f8ff}').contains(&c)).collect(), counted)))
}
fn head(t: &str) -> bool {
    matches!(t, "h1" | "h2" | "h3" | "h4" | "h5" | "h6" | "caption" | "figcaption")
}
fn spelled(t: &str) -> bool {
    matches!(t, "p" | "div" | "dt" | "summary")
}

pub fn take(d: &mut Dom, root: Id, css: &str) -> R<()> {
    if !css.contains("counter") || !css.contains("content") {
        return Ok(());
    }
    let mut rules_: Vec<Rule> = vec![];
    let mut sure = true;
    let s = strip_comments(css);
    let s = rxs::p_sub(MEDIA, 0, "", &s)?;
    let pre = rxs::pat(PSEUDO, 2)?;
    for (sel, body) in rules(&s) {
        let decls: Vec<_> = parse_decls(body)?.into_iter().filter(|x| prop(&x.0)).collect();
        if sel.contains('@') || decls.is_empty() {
            continue;
        }
        for one in sel.split(',') {
            let one = strip(one);
            let ch = rxs::chars(one);
            let m = pre.exec(&ch, 0, crate::structure::re::Mode::Search, false).map_err(|_| Bail("regex step limit".into()))?;
            let (base, pseudo) = match &m {
                Some(m) => (ch[..m[0] as usize].iter().collect::<String>(), rxs::sub_chars(&ch, m, 1)),
                None => (one.to_string(), None),
            };
            let pseudo = match pseudo {
                Some(p) => Some(super::utl::lower(&p)?),
                None => None,
            };
            let base = if base.is_empty() { "*".to_string() } else { base };
            let base = rxs::p_sub(r"^:root\b", 0, "html", &base)?;
            match parse_selector(&base)? {
                Some(chain) => {
                    rules_.push(Rule { spec: spec(&chain), chain, pseudo, decls: decls.clone() });
                    if rules_.len() > 3000 {
                        return Err(Bail("csscount: many rules".into()));
                    }
                }
                None => {
                    if decls.iter().any(|x| x.0.starts_with("counter")) {
                        sure = false;
                    }
                }
            }
        }
    }
    rules_.sort_by_key(|r| r.spec);
    if !sure {
        return Ok(());
    }
    let cand: Vec<Id> = d.iter(root).filter(|&e| d.is_el(e) && (head(d.tag_str(e)) || spelled(d.tag_str(e)))).collect();
    let mut printed = false;
    'found: for r in rules_.iter().filter(|r| r.pseudo.as_deref() == Some("before") && r.decls.iter().any(|x| x.0 == "content" && x.1.contains("counter"))) {
        for &e in &cand {
            if matches(d, e, &r.chain)? {
                printed = true;
                break 'found;
            }
        }
    }
    if !printed {
        return Ok(());
    }
    if d.iter(root).count() > 4000 {
        return Err(Bail("csscount: huge page".into()));
    }
    let mut scopes: Scopes = vec![];
    let mut todo: Vec<(Id, bool)> = vec![(root, false)];
    while let Some((el, left)) = todo.pop() {
        if left {
            for (_, have) in scopes.iter_mut() {
                while have.last().map_or(false, |h| h.0 == el || (h.2 == el && have.len() > 1)) {
                    have.pop();
                }
            }
            continue;
        }
        if !d.is_el(el) {
            continue;
        }
        let props = of(&rules_, d, el, None)?;
        if props.get("display").map_or(false, |v| v.eq_ignore_ascii_case("none")) || matches!(d.tag_str(el), "head" | "script" | "style" | "template") {
            continue;
        }
        let home = d.par(el).unwrap_or(NONE);
        count(&props, el, home, &mut scopes)?;
        let before = of(&rules_, d, el, Some("before"))?;
        let content = before.get("content").cloned().unwrap_or_default();
        if !content.is_empty() && !before.get("display").map_or(false, |v| v.eq_ignore_ascii_case("none")) {
            count(&before, el, el, &mut scopes)?;
            let (lab, counted) = label(&content, &scopes)?.unwrap_or((String::new(), false));
            let words = lab.split(is_space).filter(|w| !w.is_empty()).collect::<Vec<_>>().join(" ");
            let n = words.chars().count();
            let t = d.tag_str(el);
            if counted
                && 0 < n
                && n <= LONGEST
                && !before.get("visibility").map_or(false, |v| v.eq_ignore_ascii_case("hidden"))
                && (head(t) || (spelled(t) && words.chars().any(super::webctl::alpha)))
                && !strip(&d.itertext(el)).is_empty()
            {
                let gap = if words.ends_with(['(', '[', '{']) { "" } else { " " };
                let v = format!("{}{}{}", words, gap, crate::util::lstrip(d.text(el)));
                d.n[el as usize].text = v;
            }
        }
        todo.push((el, true));
        let kids: Vec<Id> = d.kids(el).collect();
        todo.extend(kids.into_iter().rev().map(|k| (k, false)));
    }
    Ok(())
}

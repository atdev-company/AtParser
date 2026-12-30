#![allow(dead_code)]
// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use crate::headtree::*;
use crate::rxe::grp;

const VARIANT_SETS: &[(&str, &str)] = &[("o", "○◦ㅇ°⚬❍"), ("dash", "-–—ㅡ―‒−"), ("dot", "·∙•‧⋅●・"), ("note", "※＊*"), ("tri", "▶►▸▷▹➤➢"), ("box", "□■◻◼▢▪▫☐❏❑"), ("diamond", "◇◆◈❖"), ("check", "✓✔☑√"), ("arrow", "→⇒⇨➔➜➙➛➝➞☞↳"), ("star", "★☆✱"), ("tri_up", "△▲"), ("circle2", "◎◉")];
fn variant(c: char) -> Option<&'static str> {
    VARIANT_SETS.iter().find(|(_, s)| s.contains(c)).map(|x| x.0)
}
const PROSE_PUNCT: &str = "([{<«‹「『【〔〈《“‘\"'.,:;!?…~/%&@#$^_=|\\`";
const HANGUL_SEQ: &str = "가나다라마바사아자차카타파하";
const JAMO_SEQ: &str = "ㄱㄴㄷㄹㅁㅂㅅㅇㅈㅊㅋㅌㅍㅎ";
const SELF_ENUM: &[(&str, &str)] = &[
    ("circ_num", "①②③④⑤⑥⑦⑧⑨⑩⑪⑫⑬⑭⑮⑯⑰⑱⑲⑳㉑㉒㉓㉔㉕㉖㉗㉘㉙㉚㉛㉜㉝㉞㉟"), ("circ_neg", "❶❷❸❹❺❻❼❽❾❿"), ("circ_sans", "➀➁➂➃➄➅➆➇➈➉"), ("circ_sans_neg", "➊➋➌➍➎➏➐➑➒➓"),
    ("circ_jamo", "㉠㉡㉢㉣㉤㉥㉦㉧㉨㉩㉪㉫㉬㉭"), ("circ_hangul", "㉮㉯㉰㉱㉲㉳㉴㉵㉶㉷㉸㉹㉺㉻"), ("paren_num", "⑴⑵⑶⑷⑸⑹⑺⑻⑼⑽⑾⑿⒀⒁⒂⒃⒄⒅⒆⒇"), ("paren_lat", "⒜⒝⒞⒟⒠⒡⒢⒣⒤⒥⒦⒧⒨⒩⒪⒫⒬⒭⒮⒯⒰⒱⒲⒳⒴⒵"),
    ("paren_jamo", "㈀㈁㈂㈃㈄㈅㈆㈇㈈㈉㈊㈋㈌㈍"), ("paren_hangul", "㈎㈏㈐㈑㈒㈓㈔㈕㈖㈗㈘㈙㈚㈛"), ("circ_lat_u", "ⒶⒷⒸⒹⒺⒻⒼⒽⒾⒿⓀⓁⓂⓃⓄⓅⓆⓇⓈⓉⓊⓋⓌⓍⓎⓏ"),
    ("circ_lat_l", "ⓐⓑⓒⓓⓔⓕⓖⓗⓘⓙⓚⓛⓜⓝⓞⓟⓠⓡⓢⓣⓤⓥⓦⓧⓨⓩ"), ("roman_u", "ⅠⅡⅢⅣⅤⅥⅦⅧⅨⅩⅪⅫ"), ("roman_l", "ⅰⅱⅲⅳⅴⅵⅶⅷⅸⅹⅺⅻ"),
];
fn self_map(c: char) -> Option<(&'static str, i64)> {
    let mut r = None;
    for (cls, s_) in SELF_ENUM {
        if let Some(p) = s_.chars().position(|x| x == c) {
            r = Some((*cls, p as i64 + 1));
        }
    }
    r
}
const OPEN: &str = "([（［〔【<〈";
const CLOSE: &str = ")]）］〕】>〉";
const SUFFIX: &str = ".．:)）]";

pub fn roman_val(s_: &str) -> Option<i64> {
    let s_ = s_.to_uppercase();
    let val = |c: char| -> Option<i64> {
        Some(match c {
            'I' => 1,
            'V' => 5,
            'X' => 10,
            'L' => 50,
            'C' => 100,
            _ => return None,
        })
    };
    let cs: Vec<char> = s_.chars().collect();
    if cs.is_empty() || cs.iter().any(|&c| val(c).is_none()) {
        return None;
    }
    let mut tot = 0;
    for i in 0..cs.len() {
        let v = val(cs[i]).unwrap();
        if i + 1 < cs.len() && val(cs[i + 1]).unwrap() > v {
            tot -= v;
        } else {
            tot += v;
        }
    }
    const CANON: &[&str] = &["", "I", "II", "III", "IV", "V", "VI", "VII", "VIII", "IX", "X", "XI", "XII", "XIII", "XIV", "XV", "XVI", "XVII", "XVIII", "XIX", "XX"];
    if tot >= 1 && (tot as usize) < CANON.len() && CANON[tot as usize] == s_ {
        Some(tot)
    } else {
        None
    }
}
#[derive(Clone, Default)]
pub struct Prefix {
    pub kind: &'static str,
    pub cls: Option<String>,
    pub raw: String,
    pub val: Option<i64>,
    pub style: Option<String>,
    pub types: Vec<(String, i64)>,
}
fn enum_core(core: &str) -> Vec<(String, i64)> {
    let mut out = vec![];
    if let Some(m) = ld(2).match_(core) {
        return vec![(format!("je_{}", grp(&m, core, 2).unwrap()), crate::headtree::a::pyint(grp(&m, core, 1).unwrap()))];
    }
    if ld(3).match_(core).is_some() {
        let parts: Vec<&str> = core.split('.').collect();
        return vec![(format!("dec{}", parts.len()), crate::headtree::a::pyint(parts.last().unwrap()))];
    }
    if !core.is_empty() && core.chars().all(is_digit_py) {
        return vec![("dec".to_string(), crate::headtree::a::pyint(core))];
    }
    let cs: Vec<char> = core.chars().collect();
    if cs.len() == 1 && HANGUL_SEQ.contains(cs[0]) {
        return vec![("hangul".to_string(), HANGUL_SEQ.chars().position(|x| x == cs[0]).unwrap() as i64 + 1)];
    }
    if cs.len() == 1 && JAMO_SEQ.contains(cs[0]) {
        return vec![("jamo".to_string(), JAMO_SEQ.chars().position(|x| x == cs[0]).unwrap() as i64 + 1)];
    }
    if ld(4).match_(core).is_some() {
        let up = core.chars().any(|c| crate::pyuni::isupper(c)) && !core.chars().any(|c| crate::pyuni::islower(c));
        if let Some(rv) = roman_val(core) {
            out.push((if up { "roman_u" } else { "roman_l" }.to_string(), rv));
        }
        if cs.len() == 1 {
            out.push((if up { "lat_u" } else { "lat_l" }.to_string(), cs[0].to_ascii_lowercase() as i64 - 96));
        }
    }
    out
}
fn is_ws3(c: char) -> bool {
    c == ' ' || c == '\t' || c == '\u{3000}'
}
fn lstrip3(t: &str) -> &str {
    t.trim_start_matches(|c| c == ' ' || c == '\t' || c == '\u{3000}' || c == '\u{feff}')
}
fn in_ranges(t: &[(u32, u32)], c: u32) -> bool {
    t.binary_search_by(|&(lo, hi)| if c < lo { std::cmp::Ordering::Greater } else if c > hi { std::cmp::Ordering::Less } else { std::cmp::Ordering::Equal }).is_ok()
}
pub fn parse_prefix(text: &str) -> Option<Prefix> {
    let t = lstrip3(text);
    if t.is_empty() {
        return None;
    }
    let one = strip(&ld(5).sub(" ", t)).to_string();
    if let Some(m) = ld(6).match_(&one) {
        let (g1, g2) = (grp(&m, &one, 1).unwrap(), grp(&m, &one, 2).unwrap());
        let pairs = "<>＜＞〈〉[]【】《》≪≫";
        let both = format!("{}{}", g1, g2);
        if let Some(p) = pairs.find(&both) {
            let ci = pairs[..p].chars().count();
            if ci % 2 == 0 {
                return Some(Prefix { kind: "wrap", cls: Some(format!("wrap{}", both)), raw: g1.to_string(), ..Default::default() });
            }
        }
    }
    let tc: Vec<char> = t.chars().collect();
    let c0 = tc[0];
    if (c0 == 'ㅇ' || c0 == 'ㅡ') && tc.get(1).map_or(false, |&c| is_ws3(c)) {
        return Some(Prefix { kind: "glyph", cls: Some(variant(c0).unwrap().to_string()), raw: c0.to_string(), ..Default::default() });
    }
    if let Some((cls, v)) = self_map(c0) {
        return Some(Prefix { kind: "enum", cls: Some(cls.to_string()), raw: c0.to_string(), val: Some(v), types: vec![(cls.to_string(), v)], ..Default::default() });
    }
    if let Some(m) = ld(1).match_(t) {
        let (gi_open, gi_core, gi_close, gi_sep) = (ld(1).group_index("open"), ld(1).group_index("core"), ld(1).group_index("close"), ld(1).group_index("sep"));
        let op = grp(&m, t, gi_open).unwrap_or("");
        let core = grp(&m, t, gi_core).unwrap();
        let cl = grp(&m, t, gi_close).unwrap_or("");
        let sep = grp(&m, t, gi_sep);
        let cands = enum_core(core);
        if !cands.is_empty() {
            let mend = m[0].unwrap().1;
            let c_first = &cands[0].0;
            let next_ch = t[mend..].chars().next();
            let mut ok = false;
            let sep_t = sep.map_or(false, |x| !x.is_empty());
            let cl1: Option<char> = cl.chars().next();
            if !op.is_empty() && !cl.is_empty() && OPEN.find(op).map(|p| OPEN[..p].chars().count() as i64).unwrap_or(-1) == CLOSE.find(cl1.unwrap()).map(|p| CLOSE[..p].chars().count() as i64).unwrap_or(-1) && OPEN.contains(op) {
                ok = true;
            } else if op.is_empty() && !cl.is_empty() && SUFFIX.contains(cl1.unwrap()) {
                ok = true;
            } else if op.is_empty() && cl.is_empty() && c_first.starts_with("je_") {
                ok = true;
            } else if op.is_empty() && cl.is_empty() && (c_first.starts_with("dec2") || c_first.starts_with("dec3") || c_first.starts_with("dec4")) && sep_t {
                ok = true;
            } else if op.is_empty() && cl.is_empty() && c_first == "dec" && sep_t && next_ch.is_some() && crate::infer::is_alpha(next_ch.unwrap()) {
                return Some(Prefix { kind: "enum", cls: None, style: Some("%s_".to_string()), raw: strip(&t[..mend]).to_string(), types: cands.clone(), val: Some(cands[0].1), ..Default::default() });
            }
            if ok && (sep.is_some() || c_first.starts_with("je_")) {
                if sep.is_none() && next_ch.map_or(false, |c| crate::rxe::is_alnum(c)) && !c_first.starts_with("je_") {
                    ok = false;
                }
            }
            if ok {
                let style = format!("{}%s{}", op, cl1.map_or(String::new(), |c| c.to_string()));
                return Some(Prefix { kind: "enum", cls: None, style: Some(style), raw: strip(&t[..mend]).to_string(), types: cands.clone(), val: Some(cands[0].1), ..Default::default() });
            }
        }
    }
    if !(crate::rxe::is_alnum(c0) || crate::util::is_space(c0)) && !PROSE_PUNCT.contains(c0) {
        let mut run = c0.to_string();
        let mut k = 1;
        while k < tc.len() && tc[k] == c0 && k < 3 {
            run.push(tc[k]);
            k += 1;
        }
        let _sep = k >= tc.len() || is_ws3(tc[k]);
        if c0 == '-' && k < tc.len() && is_digit_py(tc[k]) {
            return None;
        }
        let cls = match variant(c0) {
            Some(v) => v.to_string(),
            None => {
                let u = c0 as u32;
                if in_ranges(crate::htuni::PSC, u) || (0xe000..=0xf8ff).contains(&u) || u >= 0xf0000 {
                    format!("g:{}", c0)
                } else {
                    return None;
                }
            }
        };
        return Some(Prefix { kind: "glyph", cls: Some(cls), raw: run, ..Default::default() });
    }
    if tc.len() > 2 && tc[0] == 'o' && (tc[1] == ' ' || tc[1] == '\t') && !crate::pyuni::islower(tc[2]) {
        return Some(Prefix { kind: "glyph", cls: Some("o".into()), raw: "o".into(), ..Default::default() });
    }
    None
}
fn fmt_style(style: &str, typ: &str) -> String {
    style.replacen("%s", typ, 1)
}
pub fn item_class(c: &mut Ctx, text: &str, marker: &str) -> (Option<String>, Option<i64>) {
    let t = lstrip3(text);
    if let Some(f) = t.chars().next() {
        if f >= '\u{F0000}' {
            if let Some((series, n)) = crate::emit::hnc::number(t) {
                return (Some(format!("pua:{series}")), Some(n));
            }
        }
    }
    let p = parse_prefix(t);
    if let Some(p) = &p {
        if p.kind == "glyph" {
            return (Some(format!("g:{}", p.raw.chars().next().unwrap())), None);
        }
        if p.kind == "enum" {
            if let Some(cls) = &p.cls {
                if cls == "circ_sans_neg" && c.h0("circsent") {
                    return (Some("e:circ_neg".into()), p.val);
                }
                return (Some(format!("e:{}", cls)), p.val);
            }
            let (typ, v) = &p.types[0];
            return (Some(format!("e:{}", fmt_style(p.style.as_deref().unwrap_or("%s"), typ))), Some(*v));
        }
    }
    let mk = strip(marker);
    if !mk.is_empty() {
        let q = parse_prefix(&format!("{} x", mk));
        if let Some(q) = &q {
            if q.kind == "glyph" {
                return (Some(format!("g:{}", q.raw.chars().next().unwrap())), None);
            }
            if q.kind == "enum" {
                let (typ, v) = &q.types[0];
                return (Some(format!("e:{}", fmt_style(q.style.as_deref().unwrap_or("%s"), typ))), Some(*v));
            }
        }
        return (Some(format!("m:{}", mk)), None);
    }
    (None, None)
}
fn sections(blocks: &V) -> Vec<Vec<V>> {
    let mut secs: Vec<Vec<V>> = vec![vec![]];
    fn walk(bl: &V, cur: usize, secs: &mut Vec<Vec<V>>) {
        for b in lst(bl) {
            if t_is(&b, "box") {
                secs[cur].push(b.clone());
                secs.push(vec![]);
                let ni = secs.len() - 1;
                let k = match b.get("kids") {
                    Some(v @ V::List(_)) => v,
                    _ => list(vec![]),
                };
                walk(&k, ni, secs);
            } else {
                secs[cur].push(b);
            }
        }
    }
    walk(blocks, 0, &mut secs);
    secs
}
struct Item {
    b: V,
    cls: String,
    val: Option<i64>,
    scope: i64,
    depth: usize,
    run: i64,
    lv0: i64,
    hang: bool,
    pcls: Option<String>,
    pid: Option<usize>,
    plv0: Option<i64>,
    phang: bool,
}
struct Rung {
    cls: String,
    rid: usize,
    lv0: Option<i64>,
    hang: bool,
}
fn level_of(li: &V) -> i64 {
    match li.get("level") {
        None => 0,
        Some(v) => fnum(&v).unwrap_or_else(|| panic!("level type")) as i64,
    }
}
fn scan(c: &mut Ctx, sec: &[V], flat: bool, pm: Option<&HashMap<String, Option<String>>>) -> Vec<Item> {
    let (mut items, mut scope, mut run): (Vec<Item>, i64, i64) = (vec![], 0, 0);
    let mut stack: Vec<Rung> = vec![];
    let mut next_rid = 1usize;
    for b in sec {
        if t_is(b, "p") && matches!(b.get("role"), Some(V::Str(ref s_)) if &**s_ == "heading") {
            scope += 1;
            run += 1;
            stack.clear();
            continue;
        }
        let li = if t_is(b, "p") && &*role(b) == "paragraph" { getv(b, "list") } else { V::None };
        if !li.truthy() {
            if t_is(b, "box") {
                stack.clear();
            }
            if !t_is(b, "p") || !strip(&tx(b)).is_empty() {
                run += 1;
            }
            continue;
        }
        if tr(&li, "explicit") || tr(&li, "note") {
            continue;
        }
        if tr(b, "_csflip") {
            continue;
        }
        if flat && matches!(pinfo_get(b, "align"), V::Str(ref s_) if &**s_ == "CENTER") {
            continue;
        }
        let mk = match getv(&li, "marker") {
            V::Str(s_) => s_.to_string(),
            _ => String::new(),
        };
        let (cls, val) = item_class(c, &tx(b), &mk);
        let cls = match cls {
            Some(x) => x,
            None => continue,
        };
        if let (Some(pm), true) = (pm, stack.is_empty()) {
            let mut chain: Vec<String> = vec![];
            let mut cur = pm.get(&cls).cloned().flatten();
            while let Some(x) = cur {
                if chain.contains(&x) || x == cls {
                    break;
                }
                chain.push(x.clone());
                cur = pm.get(&x).cloned().flatten();
            }
            for x in chain.into_iter().rev() {
                stack.push(Rung { cls: x, rid: next_rid, lv0: None, hang: false });
                next_rid += 1;
            }
        }
        if let Some(k) = stack.iter().position(|r| r.cls == cls) {
            stack.truncate(k);
        }
        let indent = pinfo_get(b, "indent");
        let hang = indent.truthy() && fnum(&indent).unwrap_or(0.0) < 0.0;
        let lv0 = level_of(&li);
        let top = stack.last();
        let it = Item { b: b.clone(), cls: cls.clone(), val, scope, depth: stack.len(), run, lv0, hang, pcls: top.map(|r| r.cls.clone()), pid: top.map(|r| r.rid), plv0: top.and_then(|r| r.lv0), phang: top.map_or(false, |r| r.hang) };
        let rid = next_rid;
        next_rid += 1;
        stack.push(Rung { cls, rid, lv0: Some(lv0), hang });
        let _ = rid;
        items.push(it);
    }
    items
}
fn regular(items: &[Item]) -> (f64, f64, f64, f64, usize, usize) {
    let mut by: Vec<(String, Vec<&Item>)> = vec![];
    for a in items {
        if let Some(e) = by.iter_mut().find(|e| e.0 == a.cls) {
            e.1.push(a);
        } else {
            by.push((a.cls.clone(), vec![a]));
        }
    }
    let n = items.len();
    let (mut d, mut p, mut e) = (0.0f64, 0.0f64, 0.0f64);
    let mut ne = 0usize;
    for (_, xs) in &by {
        let mut dc: Cnt<usize> = Cnt::new();
        let mut pc: Cnt<Option<String>> = Cnt::new();
        for a in xs {
            dc.add(a.depth, 1);
            pc.add(a.pcls.clone(), 1);
        }
        d += dc.most_common1().unwrap().1 as f64;
        p += pc.most_common1().unwrap().1 as f64;
        if xs[0].val.is_some() {
            let mut last: HashMap<(i64, Option<usize>), Option<i64>> = HashMap::default();
            let mut ok = 0usize;
            for a in xs {
                let key = (a.scope, a.pid);
                let pv = last.get(&key).copied().flatten();
                if pv.is_none() || a.val == Some(pv.unwrap() + 1) {
                    ok += 1;
                }
                last.insert(key, a.val);
            }
            e += ok as f64;
            ne += xs.len();
        }
    }
    let (d, p) = (d / n as f64, p / n as f64);
    let e = if ne > 0 { e / ne as f64 } else { 1.0 };
    (d.min(p).min(e), d, p, e, n, by.len())
}
pub fn ladder_depth(c: &mut Ctx, blocks: &V, flat: bool) -> i64 {
    let mut changed = 0i64;
    for sec in sections(blocks) {
        let mut items = scan(c, &sec, flat, None);
        if flat && !items.is_empty() {
            let mut votes: Vec<(String, Cnt<Option<String>>)> = vec![];
            for a in &items {
                if let Some(e) = votes.iter_mut().find(|e| e.0 == a.cls) {
                    e.1.add(a.pcls.clone(), 1);
                } else {
                    let mut cn = Cnt::new();
                    cn.add(a.pcls.clone(), 1);
                    votes.push((a.cls.clone(), cn));
                }
            }
            let pm: HashMap<String, Option<String>> = votes.iter().map(|(k, v)| (k.clone(), v.most_common1().unwrap().0)).collect();
            if pm.values().any(|x| x.is_some()) {
                items = scan(c, &sec, flat, Some(&pm));
            }
        }
        if items.len() < 3 {
            continue;
        }
        let (r, _, _, _, _, k) = regular(&items);
        if k < 2 || r < 0.90 {
            continue;
        }
        let inv: std::collections::HashSet<i64> = items.iter().filter(|a| a.plv0.is_some() && (a.lv0 < a.plv0.unwrap() || (flat && a.lv0 == a.plv0.unwrap())) && (a.hang || a.phang)).map(|a| a.run).collect();
        let mut sec_changed = 0i64;
        for a in &items {
            if !inv.contains(&a.run) {
                continue;
            }
            if tr(&a.b, "_csrun") && c.h0("circsent2") {
                continue;
            }
            let li = getv(&a.b, "list");
            let lv = (a.depth as i64).min(5);
            if level_of(&li) != lv {
                li.set("level", vi(lv));
                sec_changed += 1;
            }
        }
        changed += sec_changed;
        let mut last = 0i64;
        for b in &sec {
            let li = if t_is(b, "p") { getv(b, "list") } else { V::None };
            if t_is(b, "p") && matches!(b.get("role"), Some(V::Str(ref s_)) if &**s_ == "heading") {
                last = -1;
            } else if li.truthy() && tr(&li, "note") && sec_changed > 0 {
                li.set("level", vi((last + 1).min(5)));
            } else if li.truthy() {
                last = level_of(&li);
            }
        }
    }
    changed
}

#![allow(dead_code)]
// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use crate::headtree::{self, bodystyle::*, *};
use crate::rxe::grp;

pub fn odt_walk(blocks: &V) -> Vec<V> {
    let mut out = vec![];
    walk_in(blocks, &mut out);
    out
}
fn walk_in(bl: &V, out: &mut Vec<V>) {
    for b in lst(bl) {
        out.push(b.clone());
        for k in ["kids", "blocks"] {
            if let Some(v @ V::List(_)) = b.get(k) {
                walk_in(&v, out);
            }
        }
        if let Some(cells) = b.get("cells") {
            if cells.truthy() {
                if let V::List(l) = &cells {
                    for c in l.borrow().clone() {
                        if let V::Dict(_) = &c {
                            if let Some(v @ V::List(_)) = c.get("kids") {
                                walk_in(&v, out);
                            }
                        }
                    }
                } else {
                    panic!("cells not list");
                }
            }
        }
    }
}

const ROM: &[(&str, i64)] = &[("i", 1), ("ii", 2), ("iii", 3), ("iv", 4), ("v", 5), ("vi", 6), ("vii", 7), ("viii", 8), ("ix", 9), ("x", 10), ("xi", 11), ("xii", 12)];
const UROM: &[(&str, i64)] = &[("Ⅰ", 1), ("Ⅱ", 2), ("Ⅲ", 3), ("Ⅳ", 4), ("Ⅴ", 5), ("Ⅵ", 6), ("Ⅶ", 7), ("Ⅷ", 8), ("Ⅸ", 9), ("Ⅹ", 10)];
const HAN: &str = "가나다라마바사아자차카타파하";
const CIRC: &str = "①②③④⑤⑥⑦⑧⑨⑩⑪⑫⑬⑭⑮⑯⑰⑱⑲⑳";
fn rank(f: &str) -> Option<i64> {
    Some(match f {
        "pyeon" => 1, "jang" => 2, "jeol" => 3, "gwan" => 4, "jo" => 5, "roman" => 10, "upper" => 11, "dec" => 12, "dec2" => 13, "dec3" => 14,
        "han" => 15, "paren" => 16, "parenp" => 17, "hanparen" => 18, "hanparenp" => 19, "lower" => 20, "lroman" => 21, "circ" => 22,
        _ => return None,
    })
}
const PATS: &[(&str, u32)] = &[("pyeon", 8), ("jang", 9), ("jeol", 10), ("jo", 11), ("roman", 12), ("dec3", 13), ("dec2", 14), ("dec", 15), ("han", 16), ("paren", 17), ("parenp", 18), ("hanparen", 19), ("hanparenp", 20), ("upper", 21), ("lroman", 22), ("lower", 23), ("circ", 24), ("box", 25)];

pub type Parsed = (&'static str, Option<i64>, String);
pub fn parse(one: &str) -> Option<Parsed> {
    let first = one.chars().next()?;
    let decimal = crate::rxe::is_digit_re(first);
    for (fam, n) in PATS {
        let possible = match n {
            8..=11 => first == '제',
            12 => matches!(first, 'I' | 'V' | 'X' | 'Ⅰ'..='Ⅹ'),
            13..=15 | 17 => decimal,
            16 | 19 => HAN.contains(first),
            18 | 20 => first == '(',
            21 => first.is_ascii_uppercase(),
            22 => matches!(first, 'i' | 'v' | 'x'),
            23 => first.is_ascii_lowercase(),
            24 => CIRC.contains(first),
            _ => true,
        };
        if !possible { continue; }
        let m = match dx(*n).match_(one) {
            Some(m) => m,
            None => continue,
        };
        let tok = grp(&m, one, 1).unwrap();
        let rest = strip(grp(&m, one, 2).unwrap()).to_string();
        let ord: Option<i64> = match *fam {
            "roman" => UROM.iter().find(|x| x.0 == tok).map(|x| x.1).or_else(|| ROM.iter().find(|x| x.0 == tok.to_lowercase()).map(|x| x.1)),
            "han" | "hanparen" | "hanparenp" => Some(HAN.chars().position(|c| tok.starts_with(c)).unwrap() as i64 + 1),
            "upper" => Some(tok.chars().next().unwrap() as i64 - 64),
            "lower" => Some(tok.chars().next().unwrap() as i64 - 96),
            "lroman" => ROM.iter().find(|x| x.0 == tok).map(|x| x.1),
            "circ" => Some(CIRC.chars().position(|c| tok.starts_with(c)).unwrap() as i64 + 1),
            "box" => None,
            _ => Some(headtree::a::pyint(tok)),
        };
        if *fam == "roman" && rest.chars().next().map_or(false, |c| crate::pyuni::islower(c)) && tok.is_ascii() {
            continue;
        }
        return Some((fam, ord, rest));
    }
    None
}
fn one(b: &V) -> String {
    crate::tir::fam_f5a::nsp(&tx(b))
}
fn ko(t: &str) -> bool {
    t.chars().filter(|c| ('가'..='힣').contains(c)).count() >= 1.max(clen(t) / 4)
}
pub fn title_like(rest: &str, strict: bool) -> bool {
    let t = strip(rest);
    if t.is_empty() || clen(t) > (if strict { 40 } else { 56 }) || (strict && !ko(t) && nwords(t) > 8) {
        return false;
    }
    if dx(4).is_search(t) {
        return false;
    }
    let body = t.trim_end_matches(|c| c == ':' || c == ' ' || c == '：');
    let blen = clen(body);
    let last3: String = body.chars().rev().take(3).collect::<Vec<_>>().into_iter().rev().collect();
    if (dx(1).is_search(body) && !((body.ends_with('요') || body.ends_with('까')) && blen <= 8 && !last3.contains(' '))) || (dx(2).is_search(body) && blen > 14) {
        return false;
    }
    if dx(3).is_search(t) {
        return false;
    }
    if !ko(t) && nwords(t) > 10 {
        return false;
    }
    true
}
fn is_cell(b: &V) -> bool {
    tr(b, "in_cell")
}
fn size_def(st: &V, d: f64) -> f64 {
    match st.get("size") {
        None => d,
        Some(V::None) => panic!("size None"),
        Some(v) => fnum(&v).unwrap_or_else(|| panic!("size type")),
    }
}
fn r05(x: f64) -> i64 {
    (x * 2.0).round_ties_even() as i64
}
type Face = (i64, bool, bool);
fn norm_face(b: &V, body_sz: f64) -> Face {
    let st_ = style(b);
    (r05(size_def(&st_, body_sz)), bold(&st_), matches!(pinfo_get(b, "align"), V::Str(ref s_) if &**s_ == "CENTER"))
}
#[derive(Clone)]
pub struct Key {
    fam: String,
    a1: V,
    a2: V,
    short: bool,
}
impl Key {
    fn new(f: &str, a1: V, a2: V) -> Key {
        Key { fam: f.to_string(), a1, a2, short: false }
    }
    fn ctr() -> Key {
        Key { fam: "ctr".into(), a1: vi(0), a2: V::None, short: true }
    }
    fn a2(&self) -> &V {
        if self.short {
            panic!("IndexError key[2]");
        }
        &self.a2
    }
    fn eq(&self, o: &Key) -> bool {
        self.short == o.short && self.fam == o.fam && veq(&self.a1, &o.a1) && (self.short || veq(&self.a2, &o.a2))
    }
}
fn key_of(b: &V, fam: &str) -> Key {
    let ls = dd(b, "list");
    if !fam.is_empty() && tr(b, "nkey") && (tr(&ls, "explicit") || !ls.truthy()) {
        let nk = getv(b, "nkey");
        let (k0, k1) = match &nk {
            V::Tuple(t) => (t[0].clone(), t[1].clone()),
            V::List(l) => (l.borrow()[0].clone(), l.borrow()[1].clone()),
            _ => panic!("nkey"),
        };
        return Key::new(fam, k1, k0);
    }
    Key::new(fam, vi(0), V::None)
}
fn num(v: &V) -> i64 {
    match v {
        V::Int(i) => *i,
        V::Bool(b) => *b as i64,
        _ => panic!("key number type"),
    }
}
fn cmp(a: &Key, b: &Key) -> Option<i64> {
    if !a.a2().is_none() && veq(a.a2(), b.a2()) {
        return Some(num(&a.a1) - num(&b.a1));
    }
    let (ra, rb) = (rank(&a.fam), rank(&b.fam));
    if ra.is_none() || rb.is_none() {
        return None;
    }
    if a.fam == b.fam {
        return Some(num(&a.a1) - num(&b.a1));
    }
    Some(ra.unwrap() - rb.unwrap())
}
fn is_h(b: &V) -> bool {
    &*role(b) == "heading" && tr(b, "level")
}
fn prose_next(items: &[V], idx: &HashMap<usize, usize>, b: &V) -> bool {
    let k = idx[&id(b)];
    for x in &items[k + 1..items.len().min(k + 4)] {
        if !t_is(x, "p") {
            return true;
        }
        let t = one(x);
        if !t.is_empty() {
            return clen(&t) >= 25 && !tr(&dd(x, "list"), "marker");
        }
    }
    false
}
struct Stk {
    key: Key,
    lv: i64,
    face: Face,
    ix: i64,
}
pub fn run(blocks: &V, body_sz: f64, body_bold: bool, numrolelist: bool) -> i64 {
    let items: Vec<V> = odt_walk(blocks).into_iter().filter(|b| matches!(b.get("t"), Some(V::Str(ref s_)) if matches!(&**s_, "p" | "table" | "figure" | "multi"))).collect();
    let paras: Vec<V> = items.iter().filter(|b| t_is(b, "p") && !is_cell(b)).cloned().collect();
    if paras.iter().filter(|b| tr(b, "_authlv")).count() >= 3 {
        return 0;
    }
    let idx: HashMap<usize, usize> = items.iter().enumerate().map(|(k, b)| (id(b), k)).collect();
    let first = paras.iter().find(|b| is_h(b)).cloned();
    let center = |b: &V| matches!(pinfo_get(b, "align"), V::Str(ref s_) if &**s_ == "CENTER");
    for b in &paras {
        let st_ = style(b);
        if first.as_ref().map_or(false, |f| same(f, b)) || !is_h(b) || tr(b, "_authlv") || tr(b, "is_title") || strip(&tx(b)).contains('\n') || (tr(&st_, "bold") && !body_bold) || size_def(&st_, body_sz) >= body_sz + 0.9 || center(b) {
            continue;
        }
        let o = one(b);
        let pr = parse(&o);
        let rest = strip(pr.as_ref().map_or(o.as_str(), |p| p.2.as_str()));
        let k = ko(&rest);
        let hit = if k { clen(&rest) >= 22 && dx(27).is_search(&rest) } else { clen(&rest) >= 40 && dx(28).is_search(&rest) && nwords(&rest) >= 7 };
        if hit {
            to_para(b);
        }
    }
    let exist: Vec<V> = paras.iter().filter(|b| is_h(b)).cloned().collect();
    let mut info: HashMap<usize, Parsed> = HashMap::default();
    for b in &paras {
        if (&*role(b) != "paragraph" && !is_h(b)) || tr(b, "_cover") || tr(b, "_mast") || tr(b, "_authlv") || tr(b, "_tocl") {
            continue;
        }
        let text = tx(b);
        if strip(&text).contains('\n') { continue; }
        let o = crate::tir::fam_f5a::nsp(&text);
        if o.is_empty() {
            continue;
        }
        if let Some(pr) = parse(&o) {
            info.insert(id(b), pr);
        }
    }
    let has_content = |b: &V| -> bool {
        let k = idx[&id(b)];
        let pf: Option<&str> = info.get(&id(b)).map(|x| x.0);
        let lenient = pf == Some("box") || { let o = one(b); let o = crate::util::rstrip(&o); o.ends_with(':') || o.ends_with('：') };
        let mut n = 0;
        for x in &items[k + 1..items.len().min(k + 10)] {
            if !t_is(x, "p") {
                return true;
            }
            if is_cell(x) {
                continue;
            }
            let t = one(x);
            if t.is_empty() {
                continue;
            }
            let xf = info.get(&id(x)).map(|v| v.0);
            if let Some(xf) = xf {
                let rpf = pf.and_then(rank).unwrap_or(50);
                if Some(xf) == pf || rank(xf).unwrap_or(50) <= rpf {
                    return n > 0;
                }
                return n > 0 || lenient || rpf <= 10 || title_like(&info[&id(x)].2, false);
            }
            if is_h(x) {
                return n > 0;
            }
            let lm = dd(x, "list").get("marker").map_or(false, |v| v.truthy()) || dx(6).is_match(&t);
            if lm && clen(&t) < 90 {
                return n > 0 || lenient;
            }
            n += 1;
            if clen(&t) >= 18 || n >= 2 {
                return true;
            }
        }
        false
    };
    let cue = |b: &V| -> bool {
        let st_ = style(b);
        (tr(&st_, "bold") && !body_bold) || size_def(&st_, body_sz) >= body_sz + 0.9 || center(b)
    };
    let cue2 = |b: &V| -> bool {
        let st_ = style(b);
        (tr(&st_, "bold") && !body_bold) || size_def(&st_, body_sz) >= body_sz + 1.6 || center(b)
    };
    let mut groups: Vec<(Key, Vec<V>)> = vec![];
    for b in &paras {
        if info.contains_key(&id(b)) && !tr(b, "_lp") {
            let k = key_of(b, info[&id(b)].0);
            if let Some(g) = groups.iter_mut().find(|g| g.0.eq(&k)) {
                g.1.push(b.clone());
            } else {
                groups.push((k, vec![b.clone()]));
            }
        }
    }
    let mut new: HashMap<usize, (V, Key)> = HashMap::default();
    for (key, bs) in &groups {
        let fam = key.fam.as_str();
        let mut runs: Vec<Vec<V>> = vec![];
        let mut cur: Vec<V> = vec![];
        let mut prev: Option<i64> = None;
        for b in bs {
            let n = info[&id(b)].1;
            if !cur.is_empty() && n.is_some() && prev.is_some() && n.unwrap() <= prev.unwrap() {
                runs.push(std::mem::take(&mut cur));
            }
            cur.push(b.clone());
            prev = n;
        }
        if !cur.is_empty() {
            runs.push(cur);
        }
        let mut accepted_any = bs.iter().any(|b| is_h(b));
        let mut deferred: Vec<V> = vec![];
        for r in &runs {
            let kept: Vec<V>;
            let r: &[V] = if numrolelist {
                let mut segs: Vec<Vec<V>> = vec![vec![]];
                for b in r {
                    if is_h(b) {
                        segs.push(vec![]);
                    } else {
                        segs.last_mut().unwrap().push(b.clone());
                    }
                }
                let mut lst: Vec<usize> = vec![];
                for sg in &segs {
                    if sg.len() >= 2 && short_sublist_run(blocks, sg, &items, &idx) {
                        lst.extend(sg.iter().map(id));
                    }
                }
                kept = r.iter().filter(|b| !lst.contains(&id(b))).cloned().collect();
                if !lst.is_empty() && kept.is_empty() {
                    continue;
                }
                &kept
            } else {
                r
            };
            let mut good: Vec<(V, bool)> = vec![];
            for b in r {
                let rest = &info[&id(b)].2;
                if is_h(b) {
                    good.push((b.clone(), true));
                    continue;
                }
                let mut ok = title_like(rest, !cue(b));
                if ok && fam != "jo" && !cue2(b) && match pinfo_get(b, "style_name") { V::Str(s_) => s_.to_lowercase().contains("list"), _ => false } {
                    ok = false;
                }
                if ok && tr(&dd(b, "list"), "explicit") && !cue(b) {
                    ok = prose_next(&items, &idx, b);
                }
                let v = ok && (if fam == "jo" { true } else { cue(b) || has_content(b) });
                good.push((b.clone(), v));
            }
            let ng = good.iter().filter(|x| x.1).count();
            if r.len() >= 2 && ng >= 2 && ng as f64 >= 0.6 * r.len() as f64 && good.iter().filter(|(b, o)| *o && (is_h(b) || has_content(b))).count() as f64 >= 0.6 * ng as f64 {
                for (b, o) in &good {
                    if *o && !is_h(b) {
                        new.insert(id(b), (b.clone(), key.clone()));
                    }
                }
                accepted_any = true;
            } else if r.len() == 1 && good[0].1 && !is_h(&good[0].0) {
                deferred.push(good[0].0.clone());
            } else if r.len() >= 2 && r.iter().any(|b| is_h(b)) {
                for (b, o) in &good {
                    if *o && !is_h(b) {
                        new.insert(id(b), (b.clone(), key.clone()));
                    }
                }
            }
        }
        if accepted_any || deferred.len() >= 2 {
            for b in &deferred {
                if cue(b) || has_content(b) {
                    new.insert(id(b), (b.clone(), key.clone()));
                }
            }
        }
    }
    let mut ctr: Vec<V> = vec![];
    let nonempty: Vec<&V> = paras.iter().filter(|b| !strip(&tx(b)).is_empty()).collect();
    if nonempty.len() >= 8 {
        let first_body = nonempty.iter().position(|b| clen(&one(b)) >= 40 && !center(b)).unwrap_or(0);
        for (k, b) in nonempty.iter().enumerate() {
            if k == 0 || (k as i64) < first_body as i64 - 1 || (k as i64 == first_body as i64 - 1 && first_body < 3) || &*role(b) != "paragraph" || new.contains_key(&id(b)) || tr(b, "list") || tr(b, "_cover") || tr(b, "_mast") || info.contains_key(&id(b)) {
                continue;
            }
            if !center(b) { continue; }
            let o = one(b);
            if clen(&o) > 34 || dx(1).is_search(&o) || dx(5).is_match(&o) || dx(7).is_search(&o) || dx(3).is_search(&o) || dx(29).fullmatch(&o).is_some() || strip(&tx(b)).contains('\n') {
                continue;
            }
            let nx = nonempty.get(k + 1);
            if nx.is_none() || is_cell(nx.unwrap()) || (center(nx.unwrap()) && clen(&one(nx.unwrap())) < 40) || clen(&one(nx.unwrap())) < 12 {
                continue;
            }
            ctr.push((*b).clone());
        }
        if ctr.len() < 2 || ctr.len() as f64 > 0.45 * nonempty.len() as f64 {
            ctr.clear();
        }
    }
    for b in &ctr {
        new.insert(id(b), (b.clone(), Key::ctr()));
    }
    if new.is_empty() && !exist.iter().any(|b| info.contains_key(&id(b))) {
        return 0;
    }
    let cand: Vec<V> = paras.iter().filter(|b| new.contains_key(&id(b)) || is_h(b)).cloned().collect();
    let title: Option<V> = if !exist.is_empty() && veq(&getv(&exist[0], "level"), &vi(1)) && !exist[1..].iter().any(|e| veq(&getv(e, "level"), &vi(1))) && !cand.is_empty() && same(&cand[0], &exist[0]) { Some(exist[0].clone()) } else { None };
    let base = if title.is_some() { 2 } else { 1 };
    let mut stack: Vec<Stk> = vec![];
    let mut lvl_: HashMap<usize, i64> = HashMap::default();
    let mut face_lv: HashMap<Face, i64> = HashMap::default();
    let mut ranks: Vec<Option<i64>> = new.values().map(|v| rank(&v.1.fam)).collect();
    for b in &exist {
        if let Some(pr) = info.get(&id(b)) {
            ranks.push(rank(&key_of(b, pr.0).fam));
        }
    }
    let top_rank: Option<i64> = ranks.into_iter().flatten().min();
    const SUB: i64 = 15;
    for b in &cand {
        let face = norm_face(b, body_sz);
        if title.as_ref().map_or(false, |t| same(t, b)) {
            stack = vec![Stk { key: Key::new("T", vi(0), V::None), lv: 1, face, ix: -1 }];
            continue;
        }
        let isnew = new.contains_key(&id(b));
        let key = if isnew {
            new[&id(b)].1.clone()
        } else if let Some(pr) = info.get(&id(b)) {
            key_of(b, pr.0)
        } else {
            Key::new("L", vi(0), V::None)
        };
        let rk = rank(&key.fam);
        if rk.is_none() && key.fam == "ctr" && face_lv.contains_key(&face) && !tr(b, "_authlv") {
            let lv = face_lv[&face];
            while !stack.is_empty() && stack.last().unwrap().lv >= lv {
                stack.pop();
            }
            stack.push(Stk { key, lv, face, ix: idx[&id(b)] as i64 });
            lvl_.insert(id(b), 6.min(lv));
            continue;
        }
        if !isnew {
            let cur = lvl(b);
            let mut lv;
            if tr(b, "_authlv") {
                lv = cur;
            } else {
                lv = cur;
                if rk.is_some() {
                    let same_ = stack.iter().find(|s| s.key.eq(&key));
                    if let Some(sm) = same_ {
                        lv = sm.lv;
                    } else {
                        let mut par: Option<usize> = None;
                        for si in (0..stack.len()).rev() {
                            let s_ = &stack[si];
                            let c_ = cmp(&s_.key, &key);
                            if c_.map_or(false, |v| v < 0) {
                                par = Some(si);
                                break;
                            }
                            if s_.key.fam == "L" && rk.unwrap() >= SUB && s_.lv >= cur && !stack[si + 1..].iter().any(|x| rank(&x.key.fam).is_some())
                                && items[(s_.ix + 1) as usize..idx[&id(b)]].iter().filter(|x| !(t_is(x, "p") && is_cell(x))).any(|x| !t_is(x, "p") || (!one(x).is_empty() && !is_h(x) && !is_cell(x)))
                            {
                                par = Some(si);
                                break;
                            }
                        }
                        if let Some(pi) = par {
                            if cur <= stack[pi].lv {
                                lv = stack[pi].lv + 1;
                            }
                        }
                    }
                }
            }
            while !stack.is_empty() && stack.last().unwrap().lv >= lv {
                stack.pop();
            }
            stack.push(Stk { key, lv, face, ix: idx[&id(b)] as i64 });
            lvl_.insert(id(b), 6.min(lv));
            if rk.is_none() {
                face_lv.entry(face).or_insert(lv);
            }
            continue;
        }
        let same_: Option<(i64, usize)> = if key.fam == "ctr" {
            stack.iter().position(|s| s.face == face && s.key.fam != "T").map(|p| (stack[p].lv, p))
        } else {
            stack.iter().position(|s| s.key.eq(&key)).map(|p| (stack[p].lv, p))
        };
        let lv;
        if let Some((slv, _)) = same_ {
            lv = slv;
            while !stack.is_empty() && stack.last().unwrap().lv > lv {
                stack.pop();
            }
            if !stack.is_empty() && stack.last().unwrap().lv == lv {
                stack.pop();
            }
        } else {
            while !stack.is_empty() && cmp(&stack.last().unwrap().key, &key).map_or(false, |v| v > 0) {
                stack.pop();
            }
            if rk.map_or(false, |r| r <= 10) && top_rank.is_some() && rk.unwrap() <= top_rank.unwrap() {
                while !stack.is_empty() && stack.last().unwrap().key.fam != "T" {
                    stack.pop();
                }
            } else if !stack.is_empty() && stack.last().unwrap().key.fam == "ctr" && stack.last().unwrap().face == face && rk.is_some() {
                stack.pop();
            }
            lv = if let Some(l) = stack.last() { l.lv + 1 } else { base };
        }
        stack.push(Stk { key, lv, face, ix: idx[&id(b)] as i64 });
        lvl_.insert(id(b), 6.min(lv));
        if rk.is_none() {
            face_lv.entry(face).or_insert(lv);
        }
    }
    let mut n_new = 0;
    for b in &cand {
        let l = match lvl_.get(&id(b)) {
            Some(l) => *l,
            None => continue,
        };
        let was = if is_h(b) { lvl(b) } else { 0 };
        if was != l {
            if new.contains_key(&id(b)) {
                b.pop("list");
                n_new += 1;
            }
            set_head(b, l);
        }
    }
    n_new
}
pub fn title_lead(blocks: &V, body_sz: f64, body_bold: bool) -> i64 {
    let walk = odt_walk(blocks);
    let paras: Vec<V> = walk.iter().filter(|b| t_is(b, "p") && !is_cell(b)).cloned().collect();
    let heads: Vec<V> = paras.iter().filter(|b| &*role(b) == "heading" && tr(b, "level")).cloned().collect();
    if heads.len() < 2 || heads.iter().any(|b| tr(b, "is_title")) {
        return 0;
    }
    if heads.iter().any(|b| tr(b, "_authlv")) && heads.iter().map(|b| lvl(b)).min().unwrap() > 1 {
        return 0;
    }
    let h1 = heads.iter().filter(|b| lvl(b) == 1).count();
    if h1 < 2 || heads.iter().map(|b| lvl(b)).min().unwrap() != 1 {
        return 0;
    }
    let first_h = &heads[0];
    let items: Vec<V> = walk.iter().filter(|b| matches!(b.get("t"), Some(V::Str(ref s_)) if matches!(&**s_, "p" | "table" | "figure" | "multi"))).cloned().collect();
    let mut cand: Option<V> = None;
    for b in &items {
        if same(b, first_h) {
            return 0;
        }
        if !t_is(b, "p") {
            continue;
        }
        if is_cell(b) || one(b).is_empty() {
            continue;
        }
        cand = Some(b.clone());
        break;
    }
    let cand = match cand {
        Some(c) => c,
        None => return 0,
    };
    if &*role(&cand) != "paragraph" || tr(&cand, "list") || tr(&cand, "_cover") || tr(&cand, "_mast") {
        return 0;
    }
    let o = one(&cand);
    let st_ = style(&cand);
    let center = matches!(pinfo_get(&cand, "align"), V::Str(ref s_) if &**s_ == "CENTER");
    let cue_ = (tr(&st_, "bold") && !body_bold) || size_def(&st_, body_sz) >= body_sz + 0.9 || center;
    if !cue_ || strip(&tx(&cand)).contains('\n') || clen(&o) > 120 || clen(&o) < 2 {
        return 0;
    }
    if dx(1).is_search(&o) || (dx(5).is_match(&o) && clen(&o) <= 30) || dx(7).is_search(&o) || dx(3).is_search(&o) || dx(4).is_search(&o) || parse(&o).is_some() {
        return 0;
    }
    for b in &heads {
        b.set("level", vi(6.min(lvl(b) + 1)));
    }
    set_head(&cand, 1);
    1
}
pub fn peer_runs(blocks: &V, minrun: usize) -> i64 {
    let items: Vec<V> = odt_walk(blocks).into_iter().filter(|b| matches!(b.get("t"), Some(V::Str(ref s_)) if matches!(&**s_, "p" | "table" | "figure" | "multi")) && !(t_is(b, "p") && one(b).is_empty() && !tr(b, "in_cell"))).collect();
    let is_hh = |b: &V| t_is(b, "p") && &*role(b) == "heading" && tr(b, "level") && !is_cell(b);
    let (mut n, mut k) = (0i64, 0usize);
    while k < items.len() {
        if !is_hh(&items[k]) {
            k += 1;
            continue;
        }
        let mut j = k;
        while j + 1 < items.len() && is_hh(&items[j + 1]) && lvl(&items[j + 1]) == lvl(&items[k]) {
            j += 1;
        }
        let run = &items[k..j + 1];
        if run.len() >= minrun && !run.iter().any(|b| tr(b, "_authlv")) && run.iter().filter(|b| parse(&one(b)).is_some()).count() as f64 >= 0.6 * run.len() as f64 {
            for b in run {
                to_para(b);
                n += 1;
            }
        }
        k = j + 1;
    }
    n
}

fn short_sublist_run(blocks: &V, run: &[V], items: &[V], idx: &HashMap<usize, usize>) -> bool {
    use crate::tir::p1_guess::{is_question, px};
    use crate::tir::p1_pats as P;
    use crate::tir::rx::{self, Rx};
    use crate::tir::rxdata::structure as S;
    let look = |b: &V| -> (f64, bool) { let st = style(b); (size_def(&st, 0.0), tr(&st, "bold")) };
    let sz = run.iter().map(|b| look(b).0).fold(f64::MIN, f64::max);
    if run.iter().any(|b| look(b).1 || clen(&strip(&tx(b))) > 60) {
        return false;
    }
    let sibs: Vec<usize> = run.iter().map(id).collect();
    if !run.iter().all(|b| tr(b, "_tocl")) {
        let q = run.iter().filter(|b| is_question(&tx(b)).unwrap_or(false)).count();
        let mut boxed: Vec<usize> = vec![];
        fn walk(bl: &V, inbox: bool, out: &mut Vec<usize>) {
            let V::List(l) = bl else { return };
            for b in l.borrow().iter() {
                match b.get("t") {
                    Some(V::Str(t)) if &*t == "box" => {
                        if let Some(k) = b.get("kids") {
                            walk(&k, true, out);
                        }
                    }
                    Some(V::Str(t)) if &*t == "p" && inbox => out.push(id(b)),
                    _ => {}
                }
            }
        }
        walk(blocks, false, &mut boxed);
        if q >= 2 || run.iter().filter(|b| boxed.contains(&id(b))).count() * 2 > run.len() {
            return false;
        }
        let mut count: Vec<(u64, usize)> = vec![];
        for x in items {
            if t_is(x, "p") && !sibs.contains(&id(x)) && !is_h(x) && !strip(&tx(x)).is_empty() {
                let s = look(x).0;
                if s != 0.0 {
                    match count.iter_mut().find(|e| e.0 == s.to_bits()) {
                        Some(e) => e.1 += 1,
                        None => count.push((s.to_bits(), 1)),
                    }
                }
            }
        }
        let mut best: Option<(u64, usize)> = None;
        for e in count {
            if best.map_or(true, |b| e.1 > b.1) {
                best = Some(e);
            }
        }
        if let Some((under, _)) = best {
            if run.iter().map(|b| look(b).0).fold(f64::MAX, f64::min) >= f64::from_bits(under) + 1.0 {
                return false;
            }
        }
    }
    let n = items.iter().filter(|x| t_is(x, "p") && is_h(x) && !sibs.contains(&id(x)) && (tr(x, "_authlv") || look(x).1 || look(x).0 >= sz + 1.0)).count();
    if n < 2 {
        return false;
    }
    for (k, b) in run.iter().enumerate() {
        let Some(&i) = idx.get(&id(b)) else { return false };
        for x in &items[i + 1..] {
            if sibs.contains(&id(x)) {
                break;
            }
            let p = t_is(x, "p");
            let t = if p { strip(&tx(x)).to_string() } else { String::new() };
            if t_is(x, "break") || (p && t.is_empty()) {
                continue;
            }
            let ok = p && !is_h(x) && clen(&t) <= 60 && !rx::is_search(Rx(crate::tir::rxdata::headtree::PATS, crate::tir::rxdata::headtree::SENT_END), &t).unwrap_or(true) && (tr(x, "list") || rx::is_match(px(P::HT_MARKED), &t).unwrap_or(false));
            if !ok {
                if k == run.len() - 1 {
                    break;
                }
                return false;
            }
        }
    }
    true
}

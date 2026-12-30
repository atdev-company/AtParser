// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use super::a::*;
use super::b::*;
use super::*;
use crate::rxe::grp;
use std::collections::HashSet;

fn circ_glyph(t: &str) -> Option<u32> {
    let m = ht(54).match_(t)?;
    let (a, b) = m[0].unwrap();
    strip(&t[a..b]).chars().next().map(|c| c as u32)
}
pub fn circ_fam(t: &str) -> Option<i64> {
    let c = circ_glyph(t)?;
    Some(if (0x2460..=0x2473).contains(&c) {
        1
    } else if (0x2776..=0x277F).contains(&c) || (0x24EB..=0x24F4).contains(&c) {
        2
    } else if (0x2780..=0x2789).contains(&c) {
        3
    } else if (0x278A..=0x2793).contains(&c) {
        4
    } else {
        5
    })
}
pub fn circ_num(t: &str) -> Option<i64> {
    let c = circ_glyph(t)?;
    for (lo, hi, base) in [(0x2460u32, 0x2473u32, 1i64), (0x2776, 0x277F, 1), (0x24EB, 0x24F4, 11), (0x2780, 0x2789, 1), (0x278A, 0x2793, 1), (0xF02B1, 0xF02C4, 1)] {
        if lo <= c && c <= hi {
            return Some((c - lo) as i64 + base);
        }
    }
    None
}
fn circ_body(t: &str) -> String {
    match ht(54).match_(t) {
        Some(m) => strip(&t[m[0].unwrap().1..]).to_string(),
        None => strip(t).to_string(),
    }
}
fn circ_field(t: &str) -> bool {
    let body = match ht(54).match_(t) {
        Some(m) => strip(&t[m[0].unwrap().1..]).to_string(),
        None => strip(t).to_string(),
    };
    ht(57).is_match(&body) || ht(58).is_match(&body)
}
fn sentend_rx(c2: bool) -> &'static Rx {
    static A: OnceLock<Rx> = OnceLock::new();
    if c2 {
        ht(65)
    } else {
        A.get_or_init(|| Rx::new(r"(다|함|음|임|됨|있음|없음)[\.\)]?$", 0))
    }
}
fn circ_sentform(c: &mut Ctx, t: &str) -> bool {
    let m = ht(54).match_(t);
    let mut body = match &m {
        Some(m) => strip(&t[m[0].unwrap().1..]).to_string(),
        None => strip(t).to_string(),
    };
    let c2 = c.h0("circsent2");
    if c2 {
        body = strip(ht(59).split_first(&body)).to_string();
    }
    let flat0 = if c2 { Some(ht(60).sub("", &body)) } else { None };
    if clen(&ht(60).sub("", &body)) >= 40 {
        body = ht(61).sub("", &body);
    }
    let mut flat = match &m {
        Some(m) => ht(60).sub("", &t[m[0].unwrap().1..]),
        None => ht(60).sub("", t),
    };
    if c2 {
        flat = flat0.unwrap();
    }
    if sentend_rx(c2).is_search(crate::util::rstrip(&body)) {
        return true;
    }
    if clen(&flat) >= 40 {
        return true;
    }
    if c2 {
        body = ht(62).sub("", &body);
        if clen(&ht(60).sub("", &body)) < 25 {
            return false;
        }
    }
    ht(63).is_search(&body)
}
fn circ_sentstrong(t: &str) -> bool {
    let body = circ_body(t);
    let body = strip(ht(59).split_first(&body)).to_string();
    ht(65).is_search(crate::util::rstrip(&body))
}
fn left(b: &V) -> f64 {
    let v = pinfo_get(b, "left");
    if v.truthy() { fnum(&v).unwrap_or(0.0) } else { 0.0 }
}
fn circ_f(c: &mut Ctx, b: &V, cs0: bool, cs2: bool, csf: &[i64]) -> bool {
    let t = tx(b);
    if !(t_is(b, "p") && matches!(&*role(b), "paragraph" | "heading") && ht(54).is_match(&t) && ht(56).find_all(&t).len() < 2) {
        return false;
    }
    if !strip(&t).contains('\n') {
        return true;
    }
    if !(cs0 && circ_fam(&t).map_or(false, |f| csf.contains(&f)) && !ht(66).is_search(&t)) {
        return false;
    }
    let first = t.split('\n').next().unwrap().to_string();
    if circ_sentform(c, &first) {
        return true;
    }
    cs2 && circ_sentform(c, &ht(67).sub(" ", strip(&t)))
}
fn empty_nolist(x: &V) -> bool {
    t_is(x, "p") && strip(&tx(x)).is_empty() && !tr(x, "list")
}
fn hinfo_default(b: &V, srcn: &str) {
    if !b.has("hinfo") {
        b.set("hinfo", dict(vec![("src", s(srcn)), ("fam", V::None)]));
    }
}
fn bump_id() -> i64 {
    use std::sync::atomic::{AtomicI64, Ordering};
    static N: AtomicI64 = AtomicI64::new(1 << 40);
    N.fetch_add(1, Ordering::Relaxed)
}
pub fn rule_circrole(c: &mut Ctx, paras: &[V], allb: &[V], fam: bool, last: bool, seq: bool, restart: bool) {
    let cs0 = c.h0("circsent");
    let cs2 = c.h0("circsent2");
    let csf: Vec<i64> = if cs2 { vec![1, 2, 3, 4, 5] } else { vec![2, 4] };
    let pos: HashMap<usize, usize> = allb.iter().enumerate().map(|(i, b)| (id(b), i)).collect();
    let mut cands: Vec<V> = vec![];
    for b in paras {
        if pos.contains_key(&id(b)) && circ_f(c, b, cs0, cs2, &csf) {
            cands.push(b.clone());
        }
    }
    let cf2 = c.h0("circfam2");
    let hconv_cs = cs0;
    let mut first_seen: HashMap<Option<i64>, usize> = HashMap::default();
    for b in &cands {
        first_seen.entry(circ_fam(&tx(b))).or_insert(pos[&id(b)]);
    }
    const BIG: usize = 1 << 30;
    let fs = |first_seen: &HashMap<Option<i64>, usize>, g: Option<i64>| -> usize { first_seen.get(&g).copied().unwrap_or(BIG) };
    let same_or_anc = |first_seen: &HashMap<Option<i64>, usize>, x: &V, f: Option<i64>| -> bool {
        let g = circ_fam(&tx(x));
        g.is_some() && (!fam || g == f || fs(first_seen, g) < fs(first_seen, f))
    };
    let mut parent_of: HashMap<usize, Option<i64>> = HashMap::default();
    let mut kidlv_of: HashMap<usize, Option<i64>> = HashMap::default();
    let mut hinted: HashSet<usize> = HashSet::new();
    let mut dec: HashMap<usize, (bool, bool, Option<i64>, usize)> = HashMap::default();
    let mut order: Vec<V> = vec![];
    for b in &cands {
        let i = pos[&id(b)];
        let mut plv: Option<i64> = None;
        let mut plv_hint: Option<i64> = None;
        let mut plv_kid0: Option<i64> = None;
        let f = circ_fam(&tx(b));
        let prev_c: Option<V> = order.iter().rev().find(|x| pos[&id(x)] < i && (!fam || circ_fam(&tx(x)) == f)).cloned();
        if let Some(pc) = &prev_c {
            let clv = if is_head(pc) { lvl(pc) } else { parent_of[&id(pc)].filter(|v| *v != 0).unwrap_or(1) + 1 };
            let between: Vec<&V> = allb[pos[&id(pc)] + 1..i].iter().filter(|x| t_is(x, "p") && is_head(x) && !ht(55).is_match(&tx(x))).collect();
            let sib = c.h0("r156Asib") && dec[&id(pc)].0;
            if between.iter().all(|x| lvl(x) > clv || (sib && lvl(x) >= clv && ht(68).is_match(&tx(x)))) {
                plv = parent_of[&id(pc)];
                plv_kid0 = kidlv_of.get(&id(pc)).copied().flatten();
            }
        }
        if plv.is_none() && fam && cf2 {
            let mut a: Option<V> = order.iter().rev().find(|x| pos[&id(x)] < i && circ_fam(&tx(x)) != f && fs(&first_seen, circ_fam(&tx(x))) < fs(&first_seen, f)).cloned();
            if let Some(av) = &a {
                if cs2 && circ_sentform(c, &tx(av)) && !circ_field(&tx(av)) {
                    a = None;
                }
            }
            if let Some(av) = &a {
                if dec[&id(av)].0 && (circ_num(&tx(b)) == Some(1) || (prev_c.is_some() && hinted.contains(&id(prev_c.as_ref().unwrap())))) {
                    let po = parent_of[&id(av)];
                    let alv = if po.map_or(false, |v| v != 0) { po.unwrap() + 1 } else { 2 };
                    let between: Vec<&V> = allb[pos[&id(av)] + 1..i].iter().filter(|x| t_is(x, "p") && is_head(x) && !ht(55).is_match(&tx(x))).collect();
                    if between.is_empty() {
                        plv_hint = Some(alv);
                        hinted.insert(id(b));
                        let tt = tx(b);
                        c.fire("s-circfam2", &tt);
                    }
                }
            }
        }
        if plv.is_none() {
            let hs: Vec<&V> = allb[..i].iter().rev().filter(|x| {
                t_is(x, "p") && is_head(x) && !(ht(54).is_match(&tx(x)) && (!fam || !(fs(&first_seen, circ_fam(&tx(x))) < fs(&first_seen, f))))
            }).collect();
            let nb: Vec<&&V> = hs.iter().filter(|x| !ht(55).is_match(&tx(x))).collect();
            if !nb.is_empty() || !hs.is_empty() {
                plv = Some(if !nb.is_empty() { lvl(nb[0]) } else { lvl(hs[0]) });
            }
        }
        let plv_kid = if plv_kid0.is_none() { plv } else { plv_kid0 };
        if plv_hint.is_some() {
            plv = plv_hint;
        }
        parent_of.insert(id(b), plv);
        kidlv_of.insert(id(b), plv_kid);
        order.push(b.clone());
        let seq_a = c.h0("r156Aseq");
        let scan = |c: &mut Ctx, skipbrk: bool, first_seen: &HashMap<Option<i64>, usize>| -> (Vec<V>, bool, bool) {
            let (mut kids_, mut end_run, mut seq_cut) = (vec![], true, false);
            for x in &allb[i + 1..] {
                if &*bt(x) == "break" || empty_nolist(x) {
                    continue;
                }
                if t_is(x, "p") && circ_f(c, x, cs0, cs2, &csf) {
                    if same_or_anc(first_seen, x, f) {
                        end_run = false;
                        if (seq || seq_a) && circ_fam(&tx(x)) == f && circ_num(&tx(x)) != Some(circ_num(&tx(b)).unwrap_or(0) + 1) {
                            end_run = true;
                            seq_cut = true;
                        }
                        break;
                    }
                    kids_.push(x.clone());
                    continue;
                }
                if t_is(x, "p") && is_head(x) && (plv_kid.is_none() || lvl(x) <= plv_kid.unwrap()) {
                    if skipbrk && ht(55).is_match(&tx(x)) {
                        kids_.push(x.clone());
                        continue;
                    }
                    break;
                }
                kids_.push(x.clone());
            }
            (kids_, end_run, seq_cut)
        };
        let (mut kids_, mut end_run, mut seq_cut) = scan(c, false, &first_seen);
        if c.h0("r156Abrk") && end_run {
            let (k2, e2, s2) = scan(c, true, &first_seen);
            if !e2 {
                kids_ = k2;
                end_run = e2;
                seq_cut = s2;
                let tt = tx(b);
                c.fire("s-r156Abrk", &tt);
            }
        }
        let mut child = false;
        for x in &kids_ {
            if matches!(&*bt(x), "table" | "figure") || (t_is(x, "p") && (is_head(x) || (fam && circ_f(c, x, cs0, cs2, &csf)))) {
                child = true;
            } else if t_is(x, "p") && ht(69).is_match(&tx(x)) {
                continue;
            } else if t_is(x, "p") && (tr(x, "list") || left(x) > left(b) || !end_run || (seq_cut && ht(70).is_match(&tx(x)))) {
                child = true;
            }
        }
        if last && !child && end_run && order.len() > 1 {
            let prev_sib = order[..order.len() - 1].iter().rev().find(|x| !fam || circ_fam(&tx(x)) == f).cloned();
            if let Some(ps) = prev_sib {
                if dec[&id(&ps)].0 && !dec[&id(&ps)].1 && parent_of[&id(&ps)] == plv && kids_.iter().any(|x| t_is(x, "p") && !strip(&tx(x)).is_empty() && !ht(69).is_match(&tx(x))) {
                    child = true;
                }
            }
        }
        if child {
            let nonnote: Vec<&V> = kids_.iter().filter(|x| !(t_is(x, "p") && (ht(69).is_match(&tx(x)) || (strip(&tx(x)).is_empty() && !tr(x, "list"))))).collect();
            let single = nonnote.len() == 1 && t_is(nonnote[0], "p") && !is_head(nonnote[0]) && !circ_f(c, nonnote[0], cs0, cs2, &csf);
            let txb = tx(b).to_string();
            let mut ev: Option<&str> = None;
            if c.h0("r156Afld") && circ_field(&txb) {
                ev = Some("fld");
            } else if c.h0("r156Alab") && ht(64).is_match(&circ_body(&txb)) {
                ev = Some("lab");
            } else if c.h0("r156Asent") && circ_sentstrong(&txb) {
                ev = Some("sent");
            } else if c.h0("r156Aone") && single {
                ev = Some("one");
            }
            if let Some(ev) = ev {
                child = false;
                b.set("_pilist", s(ev));
                c.fire("s-r156Aitem", &txb);
            } else if c.h0("r156Aprot") && (nonnote.len() >= 2 || nonnote.iter().any(|x| matches!(&*bt(x), "table" | "figure") || is_head(x))) {
                if !end_run {
                    b.set("_pihead", V::Bool(true));
                } else {
                    let ps = order[..order.len() - 1].iter().rev().find(|x| circ_fam(&tx(x)) == f).cloned();
                    if let Some(ps) = ps {
                        if tr(&ps, "_pihead") {
                            b.set("_pihead", V::Bool(true));
                        }
                    }
                }
            }
        }
        if plv_hint.is_some() && !child {
            plv = plv_kid;
            parent_of.insert(id(b), plv_kid);
            hinted.remove(&id(b));
        }
        dec.insert(id(b), (child, end_run, plv, i));
    }
    let mut runs: Vec<Vec<V>> = vec![];
    let mut cur: Vec<V> = vec![];
    for b in &cands {
        cur.push(b.clone());
        if dec[&id(b)].1 {
            runs.push(std::mem::take(&mut cur));
        }
    }
    if !cur.is_empty() {
        runs.push(cur);
    }
    let mut sibrun: HashMap<usize, Rc<Vec<V>>> = HashMap::default();
    let mut sublv: HashMap<usize, i64> = HashMap::default();
    if hconv_cs {
        for run in &runs {
            let ded: Vec<V> = run.iter().filter(|b| circ_fam(&tx(b)).map_or(false, |f| csf.contains(&f)) && !circ_field(&tx(b))).cloned().collect();
            let mut subs: Vec<Vec<V>> = vec![];
            let groups: Vec<Vec<V>> = if !cs2 {
                vec![ded.clone()]
            } else {
                let mut fams: Vec<Option<i64>> = ded.iter().map(|b| circ_fam(&tx(b))).collect();
                fams.sort();
                fams.dedup();
                fams.iter().map(|f| ded.iter().filter(|b| circ_fam(&tx(b)) == *f).cloned().collect()).collect()
            };
            for dedf in groups {
                let mut cur: Vec<V> = vec![];
                for b in &dedf {
                    let n1 = circ_num(&tx(b));
                    let n0 = cur.last().and_then(|x| circ_num(&tx(x)));
                    if !cur.is_empty() && n0.is_some() && n1.is_some() && n1.unwrap() <= n0.unwrap() {
                        subs.push(std::mem::take(&mut cur));
                    }
                    cur.push(b.clone());
                }
                if !cur.is_empty() {
                    subs.push(cur);
                }
            }
            for sub in subs {
                let mut ns = 0;
                for b in &sub {
                    if circ_sentform(c, &tx(b)) || !dec[&id(b)].0 {
                        ns += 1;
                    }
                }
                if ns * 2 > sub.len() {
                    let rc = Rc::new(sub.clone());
                    let key = bump_id();
                    for b in &sub {
                        if tr(b, "_pihead") {
                            continue;
                        }
                        sibrun.insert(id(b), rc.clone());
                        b.set("_csrun", vi(key));
                        sublv.remove(&(key as usize));
                        if dec[&id(b)].0 {
                            let d = dec[&id(b)];
                            dec.insert(id(b), (false, d.1, d.2, d.3));
                            if cs2 {
                                b.set("_csflip", V::Bool(true));
                            }
                            let tt = tx(b);
                            c.fire("s-circsent", &tt);
                        }
                    }
                }
            }
        }
    }
    if c.h0("r156Afld") || c.h0("r156Alab") || c.h0("r156Asent") || c.h0("r156Aone") {
        for run in &runs {
            let forced: Vec<&V> = run.iter().filter(|b| tr(b, "_pilist") && !sibrun.contains_key(&id(b))).collect();
            let mut fams: Vec<Option<i64>> = forced.iter().map(|b| circ_fam(&tx(b))).collect();
            fams.sort();
            fams.dedup();
            for ff in fams {
                let grp_: Vec<V> = forced.iter().filter(|b| circ_fam(&tx(b)) == ff).map(|b| (*b).clone()).collect();
                let rc = Rc::new(grp_.clone());
                let key = bump_id();
                for b in &grp_ {
                    sibrun.insert(id(b), rc.clone());
                    b.set("_csrun", vi(key));
                    if is_head(b) {
                        b.set("_csflip", V::Bool(true));
                    }
                }
            }
        }
    }
    if restart {
        let mut sub: Vec<Vec<V>> = vec![];
        for run in &runs {
            let mut byf: Vec<(Option<i64>, Vec<V>)> = vec![];
            for b in run {
                let f = circ_fam(&tx(b));
                if let Some(e) = byf.iter_mut().find(|e| e.0 == f) {
                    e.1.push(b.clone());
                } else {
                    byf.push((f, vec![b.clone()]));
                }
            }
            for (_, xs) in byf {
                let mut cur = vec![xs[0].clone()];
                for w in xs.windows(2) {
                    let (n0, n1) = (circ_num(&tx(&w[0])), circ_num(&tx(&w[1])));
                    if n0.is_some() && n1.is_some() && n1.unwrap() <= n0.unwrap() {
                        sub.push(std::mem::take(&mut cur));
                    }
                    cur.push(w[1].clone());
                }
                if cur.len() < run.len() {
                    sub.push(cur);
                }
            }
        }
        runs.extend(sub.into_iter().filter(|r| !r.is_empty()));
    }
    for run in &runs {
        if run.len() >= 3 && dec[&id(run.last().unwrap())].0 != false && run[..run.len() - 1].iter().all(|x| !dec[&id(x)].0) {
            let t = dec[&id(run.last().unwrap())];
            dec.insert(id(run.last().unwrap()), (false, t.1, t.2, t.3));
        }
    }
    for b in &cands {
        let (child, _end_run, plv, i) = dec[&id(b)];
        if child {
            let lv = 6.min(if plv.map_or(false, |v| v != 0) { plv.unwrap() + 1 } else { 2 });
            if tr(b, "list") {
                b.pop("list");
            }
            if !is_head(b) || lvl(b) != lv {
                set_head(b, lv);
                hinfo_default(b, "circ");
                let tt = tx(b);
                c.fire("s-circrole", &tt);
            }
        } else {
            if is_head(b) {
                to_para(b);
            }
            if !tr(b, "list") {
                let prev = allb[..i].iter().rev().find(|p| t_is(p, "p") && !strip(&tx(p)).is_empty() && !circ_f(c, p, cs0, cs2, &csf)).cloned();
                let mut lv = match &prev {
                    Some(p) if tr(p, "list") && left(b) > left(p) => list_level(p) + 1,
                    _ => 0,
                };
                if let Some(sr) = sibrun.get(&id(b)) {
                    let key = fnum(&getv(b, "_csrun")).unwrap() as usize;
                    if !sublv.contains_key(&key) {
                        let mut lvs: Vec<i64> = vec![];
                        for m in sr.iter() {
                            if tr(m, "list") {
                                continue;
                            }
                            let mi = dec[&id(m)].3;
                            let pm = allb[..mi].iter().rev().find(|p| t_is(p, "p") && !strip(&tx(p)).is_empty() && !circ_f(c, p, cs0, cs2, &csf)).cloned();
                            lvs.push(match &pm {
                                Some(p) if tr(p, "list") && left(m) > left(p) => list_level(p) + 1,
                                _ => 0,
                            });
                        }
                        sublv.insert(key, lvs.iter().copied().min().unwrap_or(lv));
                    }
                    lv = sublv[&key];
                }
                b.set("list", dict(vec![("level", vi(lv)), ("ordered", V::Bool(false)), ("marker", s(""))]));
                let tt = tx(b);
                c.fire("s-circrole", &tt);
            }
        }
    }
}
fn list_level(p: &V) -> i64 {
    match getv(&getv(p, "list"), "level") {
        V::Int(i) => i,
        _ => panic!("list level"),
    }
}

pub fn rule_clausecirc(c: &mut Ctx, paras: &[V], allb: &[V]) {
    let pos: HashMap<usize, usize> = allb.iter().enumerate().map(|(i, b)| (id(b), i)).collect();
    for b in paras {
        let i = match pos.get(&id(b)) {
            Some(i) if t_is(b, "p") && is_head(b) => *i,
            _ => continue,
        };
        let t = tx(b);
        let n = match circ_num(&t) {
            Some(n) if n >= 2 => n,
            _ => continue,
        };
        if circ_fam(&t) != Some(1) || strip(&t).contains('\n') || ht(56).find_all(&t).len() >= 2 {
            continue;
        }
        if !circ_sentform(c, &t) || circ_field(&t) || !ht(71).is_search(&t) || !ht(72).is_search(strip(&t)) {
            continue;
        }
        let mut found: Option<V> = None;
        let lo = i.saturating_sub(12).max(0);
        for x in allb[lo..i].iter().rev() {
            if !t_is(x, "p") {
                continue;
            }
            let xt = tx(x);
            if strip(&xt).is_empty() {
                continue;
            }
            if is_head(x) {
                if circ_num(&xt).is_none() || circ_num(&xt) == Some(n - 1) {
                    break;
                }
                continue;
            }
            let mm: Vec<Option<i64>> = ht(56).find_all(&xt).iter().map(|g| circ_num(g)).collect();
            if mm.iter().any(|k| *k == Some(n - 1)) {
                found = Some(x.clone());
                break;
            }
        }
        let found = match found {
            Some(f) => f,
            None => continue,
        };
        to_para(b);
        let lv = if tr(&found, "list") { list_level(&found) } else { 0 };
        b.set("list", dict(vec![("level", vi(lv)), ("ordered", V::Bool(false)), ("marker", s(""))]));
        c.fire("s-clausecirc", &t);
    }
}

pub fn rule_sumcirc(c: &mut Ctx, _paras: &[V], allb: &[V]) {
    const TOP: &str = "◈◇■□◆";
    let first_in = |t: &str| -> bool { match t.chars().next() { None => true, Some(f) => TOP.contains(f) } };
    let mut seen_title = false;
    for (i, m) in allb.iter().enumerate() {
        if t_is(m, "p") && is_head(m) && veq(&getv(m, "level"), &vi(1)) {
            seen_title = true;
            continue;
        }
        if !t_is(m, "p") || strip(&tx(m)).is_empty() {
            continue;
        }
        let t = crate::util::lstrip(&tx(m)).to_string();
        if !(seen_title && first_in(&t)) {
            if is_head(m) || tr(m, "list") {
                return;
            }
            continue;
        }
        if allb[..i].iter().any(|x| t_is(x, "p") && tr(x, "list") && first_in(crate::util::lstrip(&tx(x)))) {
            return;
        }
        let boxid = c.cont(m).unwrap_or(0);
        if boxid == 0 {
            return;
        }
        let ml = left(m);
        let (mut run, mut circ): (Vec<V>, Vec<V>) = (vec![], vec![]);
        for x in &allb[i + 1..] {
            if !t_is(x, "p") {
                break;
            }
            let xt = strip(&tx(x)).to_string();
            if xt.is_empty() {
                continue;
            }
            if c.cont(x).unwrap_or(usize::MAX) != boxid || left(x) < ml || first_in(&xt) {
                break;
            }
            run.push(x.clone());
            if ht(54).is_match(&xt) && ht(56).find_all(&xt).len() < 2 && !xt.contains('\n') {
                circ.push(x.clone());
            }
        }
        if circ.len() < 2 {
            return;
        }
        if !tr(m, "list") {
            m.set("list", dict(vec![("level", vi(0)), ("ordered", V::Bool(false)), ("marker", s(""))]));
        }
        let base = match getv(&getv(m, "list"), "level") {
            V::Int(i) => i,
            V::None => panic!("level"),
            _ => 0,
        };
        let f0 = circ_fam(strip(&tx(&circ[0])));
        for x in &run {
            let xt = strip(&tx(x)).to_string();
            let lv;
            if contains(&circ, x) && circ_fam(&xt) == f0 {
                lv = base + 1;
            } else if ht(73).is_match(&xt) {
                lv = base + 2;
                x.set("text", s(&ht(74).sub("", &tx(x))));
            } else {
                lv = base + 2;
            }
            if is_head(x) {
                to_para(x);
            }
            x.set("list", dict(vec![("level", vi(lv)), ("ordered", V::Bool(false)), ("marker", s("")), ("explicit", V::Bool(true))]));
            let tt = tx(x);
            c.fire("s-sumcirc", &tt);
        }
        return;
    }
}

pub fn rule_numrole(c: &mut Ctx, paras: &[V], allb: &[V], last: bool, v2: bool, lead: bool) {
    let _ = last;
    let pos: HashMap<usize, usize> = allb.iter().enumerate().map(|(i, b)| (id(b), i)).collect();
    let cand = |b: &V| -> bool {
        let t = tx(b);
        t_is(b, "p") && &*role(b) == "paragraph" && !tr(b, "list") && ht(75).is_match(&t) && !strip(&t).contains('\n')
    };
    let cs: Vec<V> = paras.iter().filter(|b| pos.contains_key(&id(b)) && cand(b)).cloned().collect();
    let mut runs: Vec<Vec<(V, i64, String, usize, Option<i64>)>> = vec![];
    let mut cur: Vec<(V, i64, String, usize, Option<i64>)> = vec![];
    let parent_lv = |i: usize| -> Option<i64> { allb[..i].iter().rev().find(|x| t_is(x, "p") && is_head(x)).map(|x| lvl(x)) };
    for b in &cs {
        let t = tx(b);
        let m = ht(75).match_(&t).unwrap();
        let n = pyint(grp(&m, &t, 1).unwrap());
        let st_ = grp(&m, &t, 2).unwrap().to_string();
        let i = pos[&id(b)];
        if let Some((_, pn, pst, pi, plv)) = cur.last().cloned() {
            let mut brk = st_ != pst || n != pn + 1;
            if !brk {
                brk = allb[pi + 1..i].iter().any(|x| t_is(x, "p") && is_head(x) && (plv.is_none() || lvl(x) <= plv.unwrap()));
            }
            if brk {
                runs.push(std::mem::take(&mut cur));
            }
        }
        if cur.is_empty() {
            cur.push((b.clone(), n, st_, i, parent_lv(i)));
        } else {
            let plv = cur.last().unwrap().4;
            cur.push((b.clone(), n, st_, i, plv));
        }
    }
    if !cur.is_empty() {
        runs.push(cur);
    }
    for run in &runs {
        if run.len() < 2 {
            continue;
        }
        let sibs: HashSet<usize> = run.iter().map(|x| id(&x.0)).collect();
        let mut gov: Vec<bool> = vec![];
        if v2 {
            let mut lens: Vec<usize> = run.iter().map(|x| clen(strip(&ht(76).sub("", &tx(&x.0))))).collect();
            lens.sort();
            if lens[lens.len() / 2] > 70 || *lens.last().unwrap() > 110 {
                continue;
            }
        }
        for (_b, _n, _st, i, plv) in run {
            let mut child = false;
            let mut first = true;
            for x in &allb[*i + 1..] {
                if &*bt(x) == "break" || empty_nolist(x) {
                    continue;
                }
                if sibs.contains(&id(x)) {
                    break;
                }
                if t_is(x, "p") && is_head(x) && (plv.is_none() || lvl(x) <= plv.unwrap()) {
                    break;
                }
                if matches!(&*bt(x), "table" | "figure") {
                    child = true;
                } else if t_is(x, "p") {
                    if ht(77).is_match(&tx(x)) {
                        continue;
                    }
                    child = true;
                    if v2 && first && ht(78).is_match(&tx(x)) {
                        child = false;
                        break;
                    }
                }
                first = false;
            }
            gov.push(child);
        }
        let body = &gov[..gov.len() - 1];
        if body.is_empty() || (body.iter().filter(|&&x| x).count() as f64) < 0.6 * body.len() as f64 {
            continue;
        }
        if run.iter().filter(|x| ht(79).is_search(&tx(&x.0))).count() * 2 >= run.len() {
            continue;
        }
        let ph = allb[..run[0].3].iter().rev().find(|x| t_is(x, "p") && is_head(x));
        if let Some(ph) = ph {
            if ["목차", "차례", "contents", "tableofcontents", "목록"].contains(&ht(5).sub("", &tx(ph)).as_str()) {
                continue;
            }
        }
        let mut off = 0i64;
        if v2 && lead {
            let mut j = run[0].3 as i64 - 1;
            while (j >= 0 && &*bt(&allb[j as usize]) == "break") || (j >= 0 && empty_nolist(&allb[j as usize])) {
                j -= 1;
            }
            let ld = if j >= 0 { Some(allb[j as usize].clone()) } else { None };
            if let Some(ld) = ld {
                let lt = if t_is(&ld, "p") { strip(&tx(&ld)).to_string() } else { String::new() };
                if t_is(&ld, "p") && &*role(&ld) == "paragraph" && !tr(&ld, "list") && 0 < clen(&lt) && clen(&lt) <= 20 && !lt.contains('\n') && !ht(80).is_search(&lt) && !ht(81).is_match(&lt) && pos.contains_key(&id(&ld)) {
                    let plv0 = run[0].4;
                    let llv = 5.min(if plv0.map_or(false, |v| v != 0) { plv0.unwrap() + 1 } else { 2 });
                    set_head(&ld, llv);
                    hinfo_default(&ld, "numrole");
                    c.fire("s-numrole", &lt);
                    off = 1;
                }
            }
        }
        for (b, _n, _st, i, plv) in run {
            let lv = 6.min(6.min(if plv.map_or(false, |v| v != 0) { plv.unwrap() + 1 } else { 2 }) + off);
            set_head(b, lv);
            hinfo_default(b, "numrole");
            let tt = tx(b);
            c.fire("s-numrole", &tt);
            let mut kids_: Vec<V> = vec![];
            for x in &allb[*i + 1..] {
                if sibs.contains(&id(x)) {
                    break;
                }
                if t_is(x, "p") && is_head(x) {
                    if plv.is_some() && lvl(x) <= plv.unwrap() + off {
                        break;
                    }
                    kids_.push(x.clone());
                }
            }
            if !kids_.is_empty() {
                let m = kids_.iter().map(|x| lvl(x)).min().unwrap();
                if m <= lv {
                    for x in &kids_ {
                        x.set("level", vi(6.min(lvl(x) + lv + 1 - m)));
                    }
                }
            }
        }
    }
}

pub fn rule_numrun(c: &mut Ctx, _paras: &[V], allb: &[V]) {
    let mut seq: Vec<V> = vec![];
    for b in allb {
        if t_is(b, "p") && !strip(&tx(b)).is_empty() {
            seq.push(b.clone());
        } else if !t_is(b, "p") && &*bt(b) != "break" {
            seq.push(b.clone());
        }
    }
    let mut i = 0;
    while i < seq.len() {
        let mut run: Vec<V> = vec![];
        let mut n0: i64 = 0;
        let mut j = i;
        while j < seq.len() {
            let x = &seq[j];
            if !t_is(x, "p") {
                break;
            }
            let t = tx(x);
            let m = match ht(75).match_(&t) {
                Some(m) if !strip(&t).contains('\n') => m,
                _ => break,
            };
            let n = pyint(grp(&m, &t, 1).unwrap());
            if !run.is_empty() && n != n0 + 1 {
                break;
            }
            if run.is_empty() && n != 1 {
                break;
            }
            run.push(x.clone());
            n0 = n;
            j += 1;
        }
        if run.len() >= 3 {
            let plain = run.iter().any(|x| !is_head(x) && !tr(x, "list"));
            let hs: Vec<&V> = run.iter().filter(|x| is_head(x)).collect();
            if plain && !hs.is_empty() && hs.iter().all(|x| match src(x) { None => true, Some(s_) => &*s_ == "style" }) {
                for x in hs {
                    to_para(x);
                    let tt = tx(x);
                    c.fire("s-numrun", &tt);
                }
            }
        }
        i = j.max(i + 1);
    }
}

pub fn rule_leafrun(c: &mut Ctx, allb: &[V], minrun: usize) -> usize {
    let seq: Vec<V> = allb.iter().filter(|b| (t_is(b, "p") && !strip(&tx(b)).is_empty()) || !(matches!(&*bt(b), "p" | "break"))).cloned().collect();
    let (mut n, mut i) = (0usize, 0usize);
    while i < seq.len() {
        let b = &seq[i];
        if !(t_is(b, "p") && is_head(b)) {
            i += 1;
            continue;
        }
        let l = lvl(b);
        let mut j = i;
        while j + 1 < seq.len() && t_is(&seq[j + 1], "p") && is_head(&seq[j + 1]) && lvl(&seq[j + 1]) == l {
            j += 1;
        }
        let run: Vec<V> = seq[i..j + 1].to_vec();
        let nxt = seq.get(j + 1);
        let mut ok = run.len() >= minrun && (nxt.is_none() || (t_is(nxt.unwrap(), "p") && is_head(nxt.unwrap()) && lvl(nxt.unwrap()) < l));
        if ok {
            ok = run.iter().all(|x| clen(strip(&tx(x))) <= 200 && !strip(&tx(x)).contains('\n') && !tr(x, "_parenp") && !src_is(x, "outline"));
        }
        if ok {
            let mut k = i as i64 - 1;
            while k >= 0 {
                let y = &seq[k as usize];
                if t_is(y, "p") && is_head(y) {
                    if lvl(y) < l {
                        break;
                    }
                    if lvl(y) == l {
                        ok = false;
                        break;
                    }
                }
                k -= 1;
            }
        }
        if ok {
            for x in &run {
                to_para(x);
                let tt = tx(x);
                c.fire("s-hwpleafrun", &tt);
                n += 1;
            }
        }
        i = j + 1;
    }
    n
}

pub fn rule_circbox(c: &mut Ctx, paras: &[V]) {
    let orig: HashMap<usize, i64> = paras.iter().filter(|x| is_head(x)).map(|x| (id(x), lvl(x))).collect();
    let mut res: HashMap<usize, Option<V>> = HashMap::default();
    let circ = |x: &V| -> bool {
        let t = tx(x);
        ht(54).is_match(&t) && ht(56).find_all(&t).len() < 2
    };
    let mut hit: Vec<(usize, V, V, usize)> = vec![];
    for (i, cc) in paras.iter().enumerate() {
        if !(is_head(cc) && circ(cc)) {
            continue;
        }
        res.insert(id(cc), None);
        let bx = c.cont(cc).unwrap_or(0);
        if bx == 0 {
            continue;
        }
        let mut bb: Option<V> = None;
        for j in (0..i).rev() {
            let x = &paras[j];
            if !is_head(x) || orig[&id(x)] > orig[&id(cc)] {
                continue;
            }
            if circ(x) {
                bb = res.get(&id(x)).cloned().flatten();
            } else {
                bb = Some(x.clone());
            }
            break;
        }
        let bb = match bb {
            Some(b) => b,
            None => continue,
        };
        if !(src_in(&bb, &["bracket", "box"]) || (src_in(&bb, &["style", "bold"]) && st(5).is_match(&tx(&bb)))) || c.cont(&bb).unwrap_or(0) != bx || lvl(cc) > lvl(&bb) {
            continue;
        }
        res.insert(id(cc), Some(bb.clone()));
        hit.push((i, cc.clone(), bb, bx));
    }
    let mut cnt: HashMap<usize, usize> = HashMap::default();
    for h in &hit {
        *cnt.entry(id(&h.2)).or_insert(0) += 1;
    }
    for (i, cc, bb, bx) in &hit {
        if cnt[&id(bb)] < 2 {
            continue;
        }
        let (old, lv) = (lvl(cc), 6.min(lvl(bb) + 1));
        let d = lv - old;
        let mut sub: Vec<V> = vec![];
        for j in i + 1..paras.len() {
            let x = &paras[j];
            if is_head(x) {
                if lvl(x) <= old || c.cont(x).unwrap_or(usize::MAX) != *bx {
                    break;
                }
                sub.push(x.clone());
            }
        }
        set(c, cc, lv, "s-circbox");
        for x in &sub {
            set(c, x, 6.min(lvl(x) + d), "s-circbox");
        }
    }
}

fn brk_rx(sq: bool) -> &'static Rx {
    static A: OnceLock<Rx> = OnceLock::new();
    static B: OnceLock<Rx> = OnceLock::new();
    if sq {
        B.get_or_init(|| Rx::new(r"^\s*([<＜〈《≪].*[>＞〉》≫]|\[[^\[\]]*\]|【[^【】]*】)\s*$", 0))
    } else {
        A.get_or_init(|| Rx::new(r"^\s*[<＜〈《≪].*[>＞〉》≫]\s*$", 0))
    }
}
pub fn rule_brkcirc(c: &mut Ctx, paras: &[V], allb: &[V]) {
    let pos: HashMap<usize, usize> = allb.iter().enumerate().map(|(i, b)| (id(b), i)).collect();
    let sq = c.h0("brkcirc2");
    let isbrk = |x: &V| -> bool {
        let t = tx(x);
        if !brk_rx(sq).is_match(&t) {
            return false;
        }
        if sq && !ht(82).is_match(&t) {
            if st(114).is_match(&t) || ht(83).is_match(&t) {
                return false;
            }
            match pos.get(&id(x)) {
                None => return false,
                Some(&k) => {
                    if k > 0 && matches!(&*bt(&allb[k - 1]), "table" | "figure") {
                        return false;
                    }
                }
            }
        }
        true
    };
    let heads: Vec<V> = paras.iter().filter(|x| is_head(x)).cloned().collect();
    let orig: HashMap<usize, i64> = heads.iter().map(|x| (id(x), lvl(x))).collect();
    let b3 = c.h0("brkcirc3");
    let mut moved: HashSet<usize> = HashSet::new();
    let sz = |x: &V| -> f64 { size(&style(x)) };
    let circ = |x: &V| -> bool {
        let t = tx(x);
        ht(54).is_match(&t) && ht(56).find_all(&t).len() < 2
    };
    let mut hit: Vec<(usize, V, V)> = vec![];
    for (k, cc) in heads.iter().enumerate() {
        if !circ(cc) || k == 0 {
            continue;
        }
        let bb = &heads[k - 1];
        if circ(bb) || !isbrk(bb) {
            continue;
        }
        if lvl(bb) > lvl(cc) {
            if !(b3 && sz(bb) >= sz(cc) && sz(cc) > 0.0) {
                continue;
            }
        }
        if !pos.contains_key(&id(bb)) || !pos.contains_key(&id(cc)) {
            continue;
        }
        let (a, z) = (pos[&id(bb)] + 1, pos[&id(cc)]);
        if a < z && allb[a..z].iter().any(|x| matches!(&*bt(x), "table" | "figure")) {
            continue;
        }
        hit.push((k, cc.clone(), bb.clone()));
    }
    for (k, cc, bb) in &hit {
        let k = *k;
        if b3 && lvl(bb) > lvl(cc) {
            let mut j = k as i64 - 2;
            while j >= 0 && orig[&id(&heads[j as usize])] > orig[&id(cc)] {
                j -= 1;
            }
            if j >= 0 && circ(&heads[j as usize]) && orig[&id(&heads[j as usize])] == orig[&id(cc)] && !moved.contains(&id(&heads[j as usize])) {
                continue;
            }
        }
        let small_brk = b3 && lvl(bb) > lvl(cc);
        let brk = |x: &V| -> bool {
            if small_brk {
                isbrk(x) && sz(x) >= sz(bb) - 0.5
            } else {
                isbrk(x)
            }
        };
        let mut run = vec![cc.clone()];
        for x in &heads[k + 1..] {
            if brk(x) {
                break;
            }
            if circ(x) && orig[&id(x)] == orig[&id(cc)] {
                run.push(x.clone());
            } else if orig[&id(x)] <= orig[&id(cc)] {
                break;
            }
        }
        if run.len() < 2 {
            continue;
        }
        let (old, lv) = (lvl(cc), 6.min(lvl(bb) + 1));
        let d = lv - old;
        for x in &heads[k..] {
            if orig[&id(x)] < old || (!same(x, cc) && orig[&id(x)] == old && !circ(x)) || (!same(x, cc) && brk(x)) {
                break;
            }
            set(c, x, 6.min(orig[&id(x)] + d), "s-brkcirc");
            moved.insert(id(x));
        }
    }
}

pub fn rule_angchild(c: &mut Ctx, paras: &[V]) {
    let ang = |x: &V| st(4).is_match(&tx(x));
    let plain = |x: &V| -> bool {
        let t = tx(x);
        let t = crate::util::lstrip(&t);
        match t.chars().next() {
            Some(f) => (f.is_ascii_digit() || f.is_ascii_alphabetic() || ('가'..='힣').contains(&f) || f == '(') && !ang(x),
            None => false,
        }
    };
    let hs: Vec<V> = paras.iter().filter(|x| is_head(x)).cloned().collect();
    let orig: HashMap<usize, i64> = hs.iter().map(|x| (id(x), lvl(x))).collect();
    let mut run: Option<(i64, i64)> = None;
    for (k, h) in hs.iter().enumerate() {
        if !ang(h) {
            if run.map_or(false, |r| orig[&id(h)] <= r.0) {
                run = None;
            }
            continue;
        }
        let new;
        if run.is_some() && orig[&id(h)] == run.unwrap().0 {
            new = run.unwrap().1;
        } else if k > 0 && plain(&hs[k - 1]) && orig[&id(&hs[k - 1])] == orig[&id(h)] {
            new = 6.min(lvl(h) + 1);
            run = Some((orig[&id(h)], new));
        } else {
            run = None;
            continue;
        }
        let d = new - orig[&id(h)];
        let old = orig[&id(h)];
        set(c, h, new, "s-angchild");
        for j in k + 1..hs.len() {
            let x = &hs[j];
            if orig[&id(x)] <= old {
                break;
            }
            set(c, x, 6.min(orig[&id(x)] + d), "s-angchild");
        }
    }
}

pub fn rule_bandsib(c: &mut Ctx, heads: &[V], _cfg: &Cfg) {
    let mut last_b: Option<V> = None;
    let mut last_nb: Option<V> = None;
    for b in heads {
        if !tr(b, "_banner") {
            last_nb = Some(b.clone());
            last_b = None;
            continue;
        }
        let l = lvl(b);
        let tgt: i64;
        if let Some(lb) = &last_b {
            tgt = lvl(lb);
        } else if last_nb.is_some() && lvl(last_nb.as_ref().unwrap()) >= 2 {
            let p = last_nb.as_ref().unwrap();
            let (psz, bsz) = (size(&style(p)), size(&style(b)));
            if nk0(c, b).is_some() {
                tgt = l;
            } else if nk0(c, p).is_some() || (c.h("bandroman") && ht(86).is_match(&tx(p))) {
                tgt = lvl(p) + 1;
            } else if psz > bsz + 0.4 && src_in(p, &["style", "bold"]) {
                tgt = lvl(p);
            } else {
                tgt = l;
            }
        } else {
            tgt = l;
        }
        if tgt != l && 1 < tgt && tgt <= 6 {
            set(c, b, tgt, "s-bandsib");
        }
        last_b = Some(b.clone());
    }
    let fc = |x: &V| -> (i64, bool, Option<String>) {
        let st_ = style(x);
        (r1(size(&st_)), bold(&st_), src(x).map(|s_| s_.to_string()))
    };
    let mut lv_by: Vec<((i64, bool, Option<String>), Vec<i64>)> = vec![];
    for b in heads {
        if tr(b, "_banner") {
            let f = fc(b);
            let l = lvl(b);
            if let Some(e) = lv_by.iter_mut().find(|e| e.0 == f) {
                if !e.1.contains(&l) {
                    e.1.push(l);
                }
            } else {
                lv_by.push((f, vec![l]));
            }
        }
    }
    for b in heads {
        let f = fc(b);
        if !tr(b, "_banner") && f.0 != 0 {
            if let Some(e) = lv_by.iter().find(|e| e.0 == f) {
                if e.1.len() == 1 {
                    let t = e.1[0];
                    if lvl(b) > t && t >= 2 {
                        set(c, b, t, "s-bandsib");
                    }
                }
            }
        }
    }
}

pub fn rule_optnest(c: &mut Ctx, heads: &[V]) {
    let n = heads.len();
    let mut i = 1;
    while i < n {
        let q = &heads[i - 1];
        let l = lvl(q);
        if !(ht(84).is_match(&tx(q)) && lvl(&heads[i]) == l && l < 6) {
            i += 1;
            continue;
        }
        let mut run: Vec<usize> = vec![];
        let mut j = i;
        let mut exp = 'A';
        while j < n {
            let h = &heads[j];
            if lvl(h) > l {
                j += 1;
                continue;
            }
            let m = if lvl(h) == l { ht(85).match_(&tx(h)).map(|m| (tx(h), m)) } else { None };
            match m {
                Some((t, m)) if grp(&m, &t, 1) == Some(&exp.to_string()) => {
                    run.push(j);
                    exp = char::from_u32(exp as u32 + 1).unwrap();
                    j += 1;
                }
                _ => break,
            }
        }
        if run.len() < 3 || run[0] != i {
            i += 1;
            continue;
        }
        let mut end = j;
        let last = *run.last().unwrap();
        if end < n && lvl(&heads[end]) == l && !ht(84).is_match(&tx(&heads[end])) && !ht(85).is_match(&tx(&heads[end])) && nn_face(&heads[end], &heads[last]) && (end + 1 >= n || lvl(&heads[end + 1]) < l || ht(84).is_match(&tx(&heads[end + 1]))) {
            end += 1;
            while end < n && lvl(&heads[end]) > l {
                end += 1;
            }
        }
        for k in i..end {
            set(c, &heads[k], 6.min(lvl(&heads[k]) + 1), "s-optnest");
        }
        i = end;
    }
}

pub fn rule_rtfdemote(c: &mut Ctx, paras: &[V], _cfg: &Cfg) {
    let mut szs: Cnt<u64> = Cnt::new();
    for b in paras {
        if !is_head(b) && clen(strip(&tx(b))) >= 50 && size(&style(b)) != 0.0 {
            szs.add(size(&style(b)).to_bits(), 1);
        }
    }
    if szs.len() == 0 {
        for b in paras {
            if size(&style(b)) != 0.0 {
                szs.add(size(&style(b)).to_bits(), 1);
            }
        }
    }
    let body = szs.most_common1().map_or(0.0, |x| f64::from_bits(x.0));
    let heads: Vec<V> = paras.iter().filter(|b| is_head(b)).cloned().collect();
    let first = heads.first().cloned();
    let idx: HashMap<usize, usize> = paras.iter().enumerate().map(|(i, b)| (id(b), i)).collect();
    let demote = |c: &mut Ctx, b: &V, rule: &str| {
        set(c, b, 0, rule);
        b.set("_parenp", V::Bool(true));
    };
    for b in &heads {
        let t = strip(&tx(b)).to_string();
        let sz = size(&style(b));
        let sn = match pinfo_get(b, "style_name") {
            V::Str(s_) => strip(&s_).to_string(),
            _ => String::new(),
        };
        if ht(90).fullmatch(&sn).is_some() {
            demote(c, b, "s-rtftoc");
            continue;
        }
        if tr(b, "outline") || st(161).is_search(&sn) {
            continue;
        }
        let small = sz == 0.0 || body == 0.0 || sz <= body + 0.5;
        if let Some(m) = ht(91).fullmatch(&t) {
            let g1 = grp(&m, &t, 1).unwrap();
            let g2 = grp(&m, &t, 2).unwrap();
            if small && !first.as_ref().map_or(false, |f| same(b, f)) && nwords(g1) <= 5 && !ht(87).is_match(g1) && !ht(30).is_search(g1) && !crate::util::rstrip(g2).ends_with(':') && !ht(92).is_match(&t) {
                demote(c, b, "s-rtflabelval");
                continue;
            }
        }
        let i = idx.get(&id(b)).map_or(-1i64, |x| *x as i64);
        let nxt = if 0 <= i + 1 && ((i + 1) as usize) < paras.len() { Some(&paras[(i + 1) as usize]) } else { None };
        if small && nxt.map_or(false, |n| ht(89).is_match(strip(&tx(n)))) && nwords(&t) <= 8 && !ht(93).is_search(&t) {
            demote(c, b, "s-rtfsignparty");
            continue;
        }
        if small && t.ends_with('?') && nxt.map_or(false, |n| nwords(&tx(n)) <= 14 && ht(88).is_match(strip(&tx(n)))) {
            demote(c, b, "s-rtfformq");
            continue;
        }
        if ht(94).is_search(&t) {
            demote(c, b, "s-rtfpagechrome");
            continue;
        }
    }
}

pub fn rule_hcompact(c: &mut Ctx, heads: &[V]) {
    let mut stack: Vec<(i64, i64)> = vec![];
    for b in heads {
        let o = lvl(b);
        while !stack.is_empty() && stack.last().unwrap().0 >= o {
            stack.pop();
        }
        let n = if stack.is_empty() { o } else { 6.min(stack.last().unwrap().1 + 1) };
        stack.push((o, n));
        if n != o {
            set(c, b, n, "s-hcompact");
        }
    }
}
pub fn rule_dxfield(c: &mut Ctx, heads: &[V]) {
    for b in heads {
        if tr(b, "_authlv") || !is_head(b) {
            continue;
        }
        if ht(96).is_match(strip(&tx(b))) {
            set(c, b, 0, "s-dxfield");
        }
    }
}
pub fn rule_dxlabel(c: &mut Ctx, heads: &[V]) {
    for b in heads {
        if !is_head(b) {
            continue;
        }
        let sn = match pinfo_get(b, "style_name") {
            V::Str(s_) => s_.to_string(),
            _ => String::new(),
        };
        if tr(b, "_authlv") && ht(98).is_search(&sn) {
            continue;
        }
        let t = strip(&tx(b)).to_string();
        if !t.contains('\n') && ht(97).is_match(&t) && (ht(99).is_search(&t) || ht(100).is_search(&t)) {
            set(c, b, 0, "s-dxlabel");
        }
    }
}
pub fn rule_dxchrome(c: &mut Ctx, heads: &[V]) {
    for b in heads {
        if tr(b, "_authlv") || !is_head(b) {
            continue;
        }
        if ht(95).is_search(strip(&tx(b))) {
            set(c, b, 0, "s-dxchrome");
        }
    }
}
pub fn rule_authored(c: &mut Ctx, heads0: &[V], cfg: &Cfg, first_text: Option<&V>) {
    let mut heads: Vec<V> = heads0.iter().filter(|b| is_head(b)).cloned().collect();
    let auth: Vec<V> = heads.iter().filter(|b| tr(b, "_authlv")).cloned().collect();
    if auth.len() < 2 || auth.len() * 3 < heads.len() {
        return;
    }
    let al = |b: &V| -> i64 { fnum(&getv(b, "_authlv")).expect("_authlv") as i64 };
    let base = auth.iter().map(|b| al(b)).min().unwrap();
    let mut new: HashMap<usize, i64> = HashMap::default();
    let mut stack: Vec<(i64, i64)> = vec![];
    for b in &auth {
        let o = al(b) - base + 1;
        while !stack.is_empty() && stack.last().unwrap().0 >= o {
            stack.pop();
        }
        let n = if stack.is_empty() { 1 } else { 6.min(stack.last().unwrap().1 + 1) };
        stack.push((o, n));
        new.insert(id(b), n);
    }
    let dx = cfg.fmt_in(&["docx", "doc"]);
    let thr = if !dx && c.h("odtauthonly3") { if c.h("odtauthonly2") { 2 } else { 3 } } else { 5 };
    if auth.len() >= thr && c.h(if dx { "dxauthonly" } else { "odtauthonly" }) && (dx || !c.h("odtlooksty")) {
        let mut sel: Vec<V> = vec![];
        for x in &heads {
            if new.contains_key(&id(x)) {
                continue;
            }
            if !dx && c.h("odtauthonlyk") && (tr(x, "outline") || tr(x, "inh_outline") || src_is(x, "outline")) {
                continue;
            }
            if !dx && tr(x, "title_builtin") && c.h("odttitlex") {
                continue;
            }
            sel.push(x.clone());
        }
        for b in &sel {
            set(c, b, 0, "s-odtauthonly");
            if !dx {
                b.set("_dem", V::Bool(true));
            }
        }
        heads = heads.into_iter().filter(|b| new.contains_key(&id(b)) || (&*role(b) == "heading" && tr(b, "level"))).collect();
    }
    let mut ds: Vec<Option<i64>> = vec![];
    let mut cur: Option<i64> = None;
    for b in &heads {
        if let Some(n) = new.get(&id(b)) {
            cur = Some(n - lvl(b));
        }
        ds.push(cur);
    }
    let mut nxt: Option<i64> = None;
    for k in (0..heads.len()).rev() {
        if ds[k].is_none() {
            ds[k] = nxt;
        } else if let Some(n) = new.get(&id(&heads[k])) {
            nxt = Some(n - lvl(&heads[k]));
        }
    }
    for (b, d) in heads.iter().zip(ds.iter()) {
        if let Some(n) = new.get(&id(b)) {
            set(c, b, *n, "s-odtauth");
        } else if let Some(d) = d {
            set(c, b, 1.max(6.min(lvl(b) + d)), "s-odtauth");
        }
    }
    if let Some(ft) = first_text {
        if c.h(if dx { "dxauthtitle" } else { "odtauthtitle" }) {
            let hs: Vec<&V> = heads.iter().filter(|b| is_head(b)).collect();
            if !hs.is_empty() && same(hs[0], ft) && lvl(hs[0]) == 1 && hs[1..].iter().filter(|b| lvl(b) == 1).count() >= 2 {
                for b in &hs[1..] {
                    set(c, b, 6.min(lvl(b) + 1), "s-odtauthtitle");
                }
            }
        }
    }
}

fn all_blocks(bl: &V, out: &mut Vec<V>) {
    for b in lst(bl) {
        if t_is(&b, "box") {
            let k = match b.get("kids") {
                Some(v @ V::List(_)) => v,
                _ => list(vec![]),
            };
            all_blocks(&k, out);
        } else {
            out.push(b);
        }
    }
}
pub fn cleanup(c: &mut Ctx, blocks: &V, cfg0: &Cfg) {
    let fmt0 = cfg0.fmt();
    c.att_bare = c.h("attdiv") && cfg0.fmt_in(&["hwp", "hwpx"]);
    let _ = fmt0;
    if tr(&cfg0.d, "no_heading_cleanup") {
        return;
    }
    let on: HashSet<String> = match cfg0.d.get("heading_rules") {
        Some(V::Str(s_)) if !s_.is_empty() => s_.split(',').map(|x| x.to_string()).collect(),
        _ => "toc,hfake,sib,hfix".split(',').map(|x| x.to_string()).collect(),
    };
    let paras = flat(c, blocks);
    c.seq.clear();
    c.seqpos.clear();
    if cfg0.fmt_is("odt") && c.h("odttmgap") || ["docx", "doc", "odt", "rtf", "hwp", "hwpx"].iter().any(|f| cfg0.fmt_is(f)) && c.h("tablegap") {
        seqflat(c, blocks);
    }
    let mut allb: Vec<V> = vec![];
    all_blocks(blocks, &mut allb);
    let cfgd = cfg0.d.copy();
    cfgd.set("_all_blocks", list(allb.clone()));
    let cfg = Cfg { d: cfgd };
    c.puanum = c.h("puanum");
    c.hwpfam = c.h("hwpfam") && cfg.fmt_in(&["hwp", "hwpx"]);
    c.flags_set = true;
    let heads_of_ = |ps: &[V]| -> Vec<V> { ps.iter().filter(|b| is_head(b)).cloned().collect() };
    if on.contains("toc") {
        tmk("rule_toc", || rule_toc(c, &paras, &cfg));
    }
    if on.contains("hfake") {
        let h = heads_of_(&paras);
        tmk("rule_hfake", || rule_hfake(c, &paras, &h, &cfg));
    }
    if c.h("odtparen") && cfg.fmt_in(&["odt", "docx", "doc", "rtf"]) {
        for b in &paras {
            if is_head(b) && ht(101).fullmatch(strip(&tx(b))).is_some() {
                if c.h("subpara") && cfg.fmt_is("odt") && (!isnone(b, "outline") || !isnone(b, "inh_outline")) {
                    let ib = index_eq(&paras, b);
                    if paras.iter().filter(|x| is_head(x) && index_eq(&paras, x) < ib).count() == 1 {
                        continue;
                    }
                }
                set(c, b, 0, "s-odtparen");
                b.set("_parenp", V::Bool(true));
            }
        }
    }
    if c.h("labelpara") && cfg.fmt_in(&["docx", "doc", "rtf"]) {
        const LBL: &[&str] = &["subject", "to", "from", "cc", "date", "ref", "reference", "your ref", "our ref"];
        for b in &paras {
            if !is_head(b) {
                continue;
            }
            let t = strip(&tx(b)).to_string();
            let m = ht(102).fullmatch(&t);
            if cfg.fmt_is("rtf") && !tr(b, "outline") && c.h("rtflblval") && ht(103).fullmatch(&t).is_some() {
                set(c, b, 0, "s-rtflblval");
                b.set("_parenp", V::Bool(true));
                continue;
            }
            let hit = ht(104).fullmatch(&t).is_some() || m.as_ref().map_or(false, |m| ht(105).fullmatch(grp(m, &t, 2).unwrap()).is_some() || LBL.contains(&grp(m, &t, 1).unwrap().to_lowercase().as_str()));
            if hit {
                set(c, b, 0, "s-labelpara");
                b.set("_parenp", V::Bool(true));
                continue;
            }
            if c.h("labelpara2") && cfg.fmt_in(&["docx", "doc"]) && isnone(b, "outline") && isnone(b, "inh_outline") && !ht(106).is_search(&t) {
                let ib = index_eq(&paras, b);
                if paras[..ib].iter().any(|x| is_head(x)) {
                    if let Some(m2) = ht(107).fullmatch(&t) {
                        if clen(grp(&m2, &t, 1).unwrap()) <= 30 {
                            set(c, b, 0, "s-labelpara2");
                            b.set("_parenp", V::Bool(true));
                        }
                    }
                }
            }
        }
    }
    if c.h("pleasepara") && cfg.fmt_in(&["docx", "doc", "rtf", "odt"]) {
        for b in &paras {
            if !is_head(b) {
                continue;
            }
            let t = strip(&tx(b)).to_string();
            if ht(108).is_match(&t) && !t.ends_with(':') {
                set(c, b, 0, "s-pleasepara");
                b.set("_parenp", V::Bool(true));
            }
        }
    }
    if cfg.fmt_is("rtf") && c.h("rtfdemote") {
        tmk("rule_rtfdemote", || rule_rtfdemote(c, &paras, &cfg));
    }
    if on.contains("anchor") {
        let h = heads_of_(&paras);
        tmk("rule_anchor", || rule_anchor(c, &h, &cfg));
    }
    if c.h("fieldtitle") {
        let cb = cfg.d.copy();
        cb.set("_blocks", blocks.clone());
        tmk("rule_fieldtitle", || rule_fieldtitle(c, &paras, &Cfg { d: cb }));
    }
    if c.h("masthead") {
        let h = heads_of_(&paras);
        tmk("rule_masthead", || rule_masthead(c, &paras, &h, &cfg));
    }
    if c.h("titlelead") {
        let h = heads_of_(&paras);
        tmk("rule_titlelead", || rule_titlelead(c, &h, &cfg));
    }
    if c.h("titlemerge") {
        let h = heads_of_(&paras);
        tmk("rule_titlemerge", || rule_titlemerge(c, &h, &paras, &cfg));
    }
    if c.h("leadtitle2") {
        let h = heads_of_(&paras);
        tmk("rule_leadtitle", || rule_leadtitle(c, &h, &paras, &cfg));
    }
    if c.h("titleshift") {
        let h = heads_of_(&paras);
        tmk("rule_titleshift", || rule_titleshift(c, &h, &cfg, Some(&paras)));
    }
    if c.h("front") {
        let h = heads_of_(&paras);
        tmk("rule_front", || rule_front(c, &h, &cfg));
    }
    if c.h("nnfam") && !cfg.slides() {
        tmk("rule_nnfam", || rule_nnfam(c, &paras, false, "s-nnfam"));
    }
    if c.h("dotfam") && !cfg.slides() {
        tmk("rule_nnfam", || rule_nnfam(c, &paras, true, "s-dotfam"));
    }
    if on.contains("sib") {
        let h = heads_of_(&paras);
        tmk("rule_sib", || rule_sib(c, &h, "s-sib"));
    }
    if c.h("bigsec") && !cfg.slides() {
        tmk("rule_bigsec", || rule_bigsec(c, &paras, &allb));
    }
    if c.h("famfill") && !cfg.slides() {
        let fl = c.h("famlong") && cfg.fmt_in(&["docx", "doc", "odt", "rtf"]);
        tmk("rule_famfill", || rule_famfill(c, &paras, fl));
    }
    if c.h("famgap") && !cfg.slides() {
        tmk("rule_famgap", || rule_famgap(c, &paras));
    }
    if c.h("solohead") && !cfg.slides() && cfg.fmt_in(FLOW_FMTS) {
        let cb = cfg.d.copy();
        cb.set("_blocks", blocks.clone());
        tmk("rule_solohead", || rule_solohead(c, &paras, &Cfg { d: cb }));
    }
    if on.contains("hfix") {
        let h = heads_of_(&paras);
        tmk("rule_hfix", || rule_hfix(c, &h, &paras, &cfg));
    }
    if c.h("sizestack") {
        let h = heads_of_(&paras);
        tmk("rule_sizestack", || rule_sizestack(c, &h, &cfg));
        if c.h("sibpost") && on.contains("sib") && !cfg.slides() && cfg.fmt_in(FLOW_FMTS) {
            let h = heads_of_(&paras);
            tmk("rule_sib", || rule_sib(c, &h, "s-sibpost"));
        }
    }
    if c.h("onetitle") {
        let h = heads_of_(&paras);
        tmk("rule_onetitle", || rule_onetitle(c, &h, &cfg));
    }
    let hw = cfg.fmt_in(&["hwp", "hwpx"]);
    if c.h("attkid") && hw {
        let h = heads_of_(&paras);
        tmk("rule_attkid", || rule_attkid(c, &h));
    }
    if c.h("circkid") && hw {
        let h = heads_of_(&paras);
        tmk("rule_circkid", || rule_circkid(c, &h));
    }
    if c.h("circrole") && hw {
        let (fam, last, seq, restart) = (c.h("circfam"), c.h("circlast"), c.h("circseq"), c.h("circrestart"));
        tmk("rule_circrole", || rule_circrole(c, &paras, &allb, fam, last, seq, restart));
    }
    if c.h("clausecirc") && hw {
        tmk("rule_clausecirc", || rule_clausecirc(c, &paras, &allb));
    }
    if c.h("sumcirc") && hw {
        tmk("rule_sumcirc", || rule_sumcirc(c, &paras, &allb));
    }
    if c.h("capstier") {
        let h = heads_of_(&paras);
        tmk("rule_capstier", || rule_capstier(c, &h, &cfg));
    }
    if c.h("encl") {
        let bullets = c.h("encl_bullet");
        let circ = c.h("enclcirc");
        let e2 = c.h("enclbul2");
        let e3 = c.h("enclbul3");
        let bul = c.h("enclbul") || ((e2 || e3) && hw);
        let bul2 = (e2 || e3) && hw;
        let bul3 = e3 && hw;
        let samesib = c.h("odtsamesib") && cfg.fmt_is("odt");
        tmk("rule_encl", || rule_encl(c, &paras, bullets, circ, bul, samesib, bul2, bul3));
    }
    if c.h("circbox") && hw {
        tmk("rule_circbox", || rule_circbox(c, &paras));
    }
    if c.h("brkcirc") && hw {
        tmk("rule_brkcirc", || rule_brkcirc(c, &paras, &allb));
    }
    if c.h("angchild") && hw {
        tmk("rule_angchild", || rule_angchild(c, &paras));
    }
    if (c.h("numrole") || c.h("numrole2")) && hw {
        let (v2, lead) = (c.h("numrole2"), c.h("numlead"));
        tmk("rule_numrole", || rule_numrole(c, &paras, &allb, true, v2, lead));
    }
    if c.h("numrun") && hw {
        tmk("rule_numrun", || rule_numrun(c, &paras, &allb));
    }
    if c.h("lblsib") && !cfg.slides() {
        let h = heads_of_(&paras);
        tmk("rule_lblsib", || rule_lblsib(c, &h, &cfg));
    }
    if c.h("tiergap") {
        let h = heads_of_(&paras);
        tmk("rule_tiergap", || rule_tiergap(c, &h, &cfg));
    }
    if c.h("tocleaf") {
        let h = heads_of_(&paras);
        tmk("rule_tocleaf", || rule_tocleaf(c, &h));
    }
    if c.h("scriptmirror") {
        let h = heads_of_(&paras);
        tmk("rule_scriptmirror", || rule_scriptmirror(c, &h, &cfg, &paras));
    }
    if c.h("tocreflv") {
        let hs = heads_of_(&paras);
        if hs.iter().filter(|b| lvl(b) == 1).count() == 1 {
            for b in &hs {
                if tr(b, "_tocref") && lvl(b) > 2 {
                    set(c, b, 2, "s-tocreflv");
                }
            }
        }
    }
    let flow4 = cfg.fmt_in(&["odt", "docx", "doc", "rtf"]);
    if c.h("optnest") && flow4 {
        let h = heads_of_(&paras);
        tmk("rule_optnest", || rule_optnest(c, &h));
    }
    if c.h("bandsib") && flow4 {
        let h = heads_of_(&paras);
        tmk("rule_bandsib", || rule_bandsib(c, &h, &cfg));
    }
    if c.h("sibx") && flow4 {
        let h = heads_of_(&paras);
        tmk("rule_sibx", || rule_sibx(c, &h));
    }
    if c.h("r152Anumpeer") && flow4 {
        let h = heads_of_(&paras);
        tmk("rule_numpeer", || rule_numpeer(c, &h));
    }
    if c.h("noticetitle") && hw && !cfg.slides() {
        tmk("rule_noticetitle", || rule_noticetitle(c, &paras));
    }
    if c.h("hwpchain") && hw && !cfg.slides() {
        let h = heads_of_(&paras);
        tmk("rule_hwpchain", || rule_hwpchain(c, &h, &cfg));
    }
    if c.h("hwpprecover") && hw && !cfg.slides() {
        let h = heads_of_(&paras);
        tmk("rule_hwpprecover", || rule_hwpprecover(c, &h, &cfg, Some(&paras)));
    }
    if c.h("hwponetitle") && hw && !cfg.slides() {
        let h = heads_of_(&paras);
        tmk("rule_hwponetitle", || rule_hwponetitle(c, &h, &cfg));
    }
    if c.h("hwpleafrun") && hw && !cfg.slides() {
        tmk("rule_leafrun", || { rule_leafrun(c, &allb, 2); });
    }
    if c.h("r151Bcompact") && hw && !cfg.slides() {
        let h = heads_of_(&paras);
        tmk("rule_hcompact", || rule_hcompact(c, &h));
    }
    if c.h("hwxformrow") && cfg.fmt_is("hwpx") {
        let mut last = 0i64;
        for b in &paras {
            if is_head(b) && !tr(b, "_rulea_h") {
                last = lvl(b);
            } else if tr(b, "_rulea_h") && &*role(b) == "paragraph" {
                set(c, b, 6.min(last + 1), "s-hwxformrow-h");
            }
        }
    }
}

pub static RT_ON: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
thread_local! {
    pub static RT: std::cell::RefCell<Vec<(&'static str, u128)>> = std::cell::RefCell::new(vec![]);
}
pub fn tmk<F: FnOnce()>(name: &'static str, f: F) {
    if !RT_ON.load(std::sync::atomic::Ordering::Relaxed) {
        return f();
    }
    let t = std::time::Instant::now();
    f();
    let e = t.elapsed().as_nanos();
    RT.with(|r| {
        let mut r = r.borrow_mut();
        if let Some(x) = r.iter_mut().find(|x| x.0 == name) {
            x.1 += e;
        } else {
            r.push((name, e));
        }
    });
}

pub fn add_ns(name: &'static str, e: u128) {
    if !RT_ON.load(std::sync::atomic::Ordering::Relaxed) {
        return;
    }
    RT.with(|r| {
        let mut r = r.borrow_mut();
        if let Some(x) = r.iter_mut().find(|x| x.0 == name) {
            x.1 += e;
        } else {
            r.push((name, e));
        }
    });
}

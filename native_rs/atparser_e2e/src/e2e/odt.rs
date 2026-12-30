#![allow(dead_code)]
// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use super::odtpats::{CV, STX};
use crate::dxrecall::odt_walk;
use crate::headtree::{self, *};
use crate::util::Bail;
use std::collections::HashSet;
use std::panic::{catch_unwind, AssertUnwindSafe};

pub struct OdtEnv {
    pub odtprec_sz: f64,
}
impl OdtEnv {
    pub fn from_env() -> OdtEnv {
        OdtEnv { odtprec_sz: parse_float_env(std::env::var("ATPARSER_ODTPREC_SZ").ok().as_deref()) }
    }
}
pub fn parse_float_env(v: Option<&str>) -> f64 {
    match v {
        None => 1.2,
        Some(t) => {
            let t = strip(t);
            if t.contains('_') || t.is_empty() {
                if t.contains('_') {
                    panic!("float underscore");
                }
                return 1.2;
            }
            let low = t.to_ascii_lowercase();
            let body = low.trim_start_matches(['+', '-']);
            if matches!(body, "inf" | "infinity" | "nan") || body.starts_with(|c: char| c.is_ascii_digit() || c == '.') {
                t.parse::<f64>().unwrap_or(1.2)
            } else {
                1.2
            }
        }
    }
}

fn bail_of(p: Box<dyn std::any::Any + Send>) -> Bail {
    let m = if let Some(s) = p.downcast_ref::<&str>() { s.to_string() } else if let Some(s) = p.downcast_ref::<String>() { s.clone() } else { "panic".into() };
    Bail(format!("odt: {}", m))
}

fn cv(i: u32) -> &'static Rx {
    static C: [OnceLock<Rx>; 24] = [const { OnceLock::new() }; 24];
    C[i as usize].get_or_init(|| {
        let (_, p, f) = CV.iter().find(|x| x.0 == i).expect("cv pattern");
        Rx::new(p, *f)
    })
}
fn stx(i: u32) -> &'static Rx {
    static C: [OnceLock<Rx>; 2] = [const { OnceLock::new() }; 2];
    let k = if i == 28 { 0 } else { 1 };
    C[k].get_or_init(|| {
        let (_, p, f) = STX.iter().find(|x| x.0 == i).expect("stx pattern");
        Rx::new(p, *f)
    })
}

fn num(v: &V) -> f64 {
    match v {
        V::Int(i) => *i as f64,
        V::Float(f) => *f,
        V::Bool(b) => *b as i64 as f64,
        _ => panic!("num type"),
    }
}
fn sz0(b: &V) -> f64 {
    match style(b).get("size") {
        None | Some(V::None) => 0.0,
        Some(V::Str(s)) if s.is_empty() => 0.0,
        Some(v) => num(&v),
    }
}
fn round1(x: f64) -> f64 {
    if !x.is_finite() {
        panic!("round");
    }
    let r: f64 = format!("{:.1}", x).parse().unwrap();
    if r == 0.0 {
        0.0
    } else {
        r
    }
}
fn text_nb(b: &V) -> bool {
    !strip(&tx(b)).is_empty()
}
fn is_t(b: &V, k: &str) -> bool {
    t_is(b, k)
}
fn eq_int(b: &V, k: &str, n: i64) -> bool {
    match b.get(k) {
        Some(V::Int(i)) => i == n,
        Some(V::Bool(x)) => (x as i64) == n,
        Some(V::Float(f)) => f == n as f64,
        _ => false,
    }
}
fn sty_o(b: &V) -> bool {
    !isnone(b, "outline") || !isnone(b, "inh_outline")
}
fn role_is(b: &V, r: &str) -> bool {
    matches!(b.get("role"), Some(V::Str(ref x)) if &**x == r)
}
fn role_pht(b: &V) -> bool {
    matches!(&*role(b), "paragraph" | "heading" | "title")
}
fn walk_p(blocks: &V) -> Vec<V> {
    odt_walk(blocks).into_iter().filter(|b| is_t(b, "p")).collect()
}
fn heads(ps: &[V]) -> Vec<V> {
    ps.iter().filter(|b| is_t(b, "p") && is_head(b)).cloned().collect()
}
fn pos_eq(ps: &[V], x: &V) -> usize {
    index_eq(ps, x)
}
fn num_family(t: &str) -> Option<&'static str> {
    match crate::tir::fam_f2b::num_family_name(t) {
        Ok(v) => v,
        Err(e) => panic!("num_family {}", e.0),
    }
}
fn set_level(b: &V, l: i64) {
    b.set("level", vi(l));
}

fn odt_subpara(blocks: &V) {
    let ps = walk_p(blocks);
    let hs = heads(&ps);
    if hs.len() < 2 {
        return;
    }
    let (t, sb) = (hs[0].clone(), hs[1].clone());
    if lvl(&t) != 1 || lvl(&sb) != 2 || sty_o(&sb) || nwords(&tx(&sb)) > 20 {
        return;
    }
    let tz = sz0(&t);
    let sz = sz0(&sb);
    if tz == 0.0 || sz == 0.0 {
        return;
    }
    if !(sz >= 0.9 * tz || (sty_o(&t) && sz >= 0.8 * tz)) {
        return;
    }
    let mut cnt: Vec<(f64, i64)> = vec![];
    for h in &hs[2..] {
        let k = round1(sz0(h));
        match cnt.iter_mut().find(|e| e.0 == k) {
            Some(e) => e.1 += 1,
            None => cnt.push((k, 1)),
        }
    }
    cnt.retain(|e| e.0 != 0.0);
    if cnt.is_empty() {
        return;
    }
    let top = cnt.iter().map(|e| e.1).max().unwrap();
    let modal = cnt.iter().filter(|e| e.1 == top).map(|e| e.0).fold(f64::NEG_INFINITY, f64::max);
    if sz < modal + 0.4 {
        return;
    }
    let sbold = bold(&style(&sb));
    let need = if sty_o(&t) { 2 } else { 1 };
    let n = hs[2..].iter().filter(|h| lvl(h) == 2 && (sz0(h) - sz).abs() < 0.4 && bold(&style(h)) == sbold).count();
    if n >= need {
        return;
    }
    let i0 = pos_eq(&ps, &t);
    let i1 = pos_eq(&ps, &sb);
    if i0 + 1 < i1 {
        for b in &ps[i0 + 1..i1] {
            if text_nb(b) && matches!(&*role(b), "paragraph" | "heading" | "title" | "list") {
                return;
            }
        }
    }
    to_para(&sb);
    for h in &hs[2..] {
        if lvl(h) <= 2 {
            break;
        }
        set_level(h, lvl(h) - 1);
    }
}

fn odt_tstyle25(blocks: &V) {
    let ps = walk_p(blocks);
    let hs = heads(&ps);
    if hs.is_empty() || !eq_int(&hs[0], "level", 1) {
        return;
    }
    let t = hs[0].clone();
    let ts = style(&t);
    let i0 = pos_eq(&ps, &t);
    let end = (i0 + 3).min(ps.len());
    if i0 + 1 >= end {
        return;
    }
    for b in &ps[i0 + 1..end] {
        if !text_nb(b) {
            continue;
        }
        let st = style(b);
        if role_is(b, "paragraph") && tr(b, "title_style") && tr(&st, "size") && tr(&ts, "size") && (num(&st.get("size").unwrap()) - num(&ts.get("size").unwrap())).abs() <= 0.3 && bold(&st) == bold(&ts) && !tr(b, "list") {
            b.set("role", s("heading"));
            b.set("level", vi(2));
        }
        break;
    }
}

fn odt_oneoff(blocks: &V) {
    let ps = walk_p(blocks);
    let hs = heads(&ps);
    let any_sty = hs.iter().any(|h| sty_o(h));
    if !any_sty || hs.len() < 4 {
        return;
    }
    let face = |h: &V| (round1(sz0(h)), bold(&style(h)));
    for k in 0..hs.len() {
        let h = &hs[k];
        if k == 0 || sty_o(h) || nwords(&tx(h)) > 12 {
            continue;
        }
        let pst = match dd(h, "pinfo").get("pstyle") {
            Some(v) if v.truthy() => match v {
                V::Str(x) => x.to_string(),
                _ => panic!("pstyle type"),
            },
            _ => "Normal".to_string(),
        };
        let pl = strip(&pst).to_lowercase();
        if !matches!(pl.as_str(), "normal" | "standard" | "default" | "default paragraph style" | "default style" | "text body" | "body text") {
            continue;
        }
        let sz = sz0(h);
        let mut mx = f64::NEG_INFINITY;
        let mut any = false;
        for x in hs.iter() {
            if same(x, h) {
                continue;
            }
            any = true;
            let z = sz0(x);
            if z > mx {
                mx = z;
            }
        }
        if !any {
            panic!("max of empty");
        }
        if sz == 0.0 || sz < mx + 0.4 {
            continue;
        }
        let fh = face(h);
        if hs.iter().filter(|x| face(x) == fh).count() != 1 {
            continue;
        }
        if !(k + 1 < hs.len() && lvl(&hs[k + 1]) > lvl(h)) {
            continue;
        }
        let l = lvl(h);
        to_para(h);
        for x in &hs[k + 1..] {
            if lvl(x) <= l {
                break;
            }
            set_level(x, lvl(x) - 1);
        }
    }
}

fn odt_noh1(c: &mut Ctx, blocks: &V) {
    let ps = walk_p(blocks);
    let xfs = c.h("xfsty");
    if ps.iter().any(|b| eq_int(b, "outline", 1) || eq_int(b, "inh_outline", 1) || (xfs && eq_int(b, "xf_outline", 1))) {
        if c.h("odtuntitle") {
            let mut firstq: Option<V> = ps.iter().find(|b| text_nb(b) && role_pht(b)).cloned();
            if c.h("odtuntitle2") && firstq.as_ref().map_or(true, |f| !role_is(f, "heading")) {
                let mut pre: Vec<V> = vec![];
                for b in &ps {
                    if !text_nb(b) || !role_pht(b) {
                        continue;
                    }
                    if role_is(b, "heading") {
                        if pre.len() <= 2 && pre.iter().all(|x| nwords(&tx(x)) <= 6) {
                            firstq = Some(b.clone());
                        }
                        break;
                    }
                    pre.push(b.clone());
                }
            }
            if let Some(fq) = &firstq {
                let keys: &[&str] = if xfs { &["outline", "inh_outline", "title_style", "xf_outline"] } else { &["outline", "inh_outline", "title_style"] };
                if role_is(fq, "heading") && eq_int(fq, "level", 1) && keys.iter().all(|k| isnone(fq, k)) {
                    to_para(fq);
                }
            }
        }
        return;
    }
    let hs = heads(&ps);
    if hs.is_empty() {
        return;
    }
    let top = hs.iter().map(|b| lvl(b)).min().unwrap();
    let sty = |b: &V| !isnone(b, "outline") || !isnone(b, "inh_outline") || (xfs && !isnone(b, "xf_outline"));
    let ttx = c.h("odttitlex");
    let tsty = |b: &V| ttx && tr(b, "title_builtin");
    let first = hs.iter().find(|b| sty(b)).cloned();
    let mut lead: HashSet<usize> = HashSet::new();
    for b in &hs {
        if let Some(f) = &first {
            if same(b, f) {
                break;
            }
            if lvl(b) <= lvl(f) {
                lead.insert(id(b));
            }
        }
    }
    let one1 = c.h("odtnoh1one");
    let sec1 = c.h("odtnoh1sec");
    let firstp: Option<V> = ps.iter().find(|b| text_nb(b) && role_pht(b)).cloned();
    let lv0: std::collections::HashMap<usize, i64> = hs.iter().map(|b| (id(b), lvl(b))).collect();
    let mut dem: Vec<V> = vec![];
    for b in &hs {
        let is_firstp = firstp.as_ref().map_or(false, |f| same(b, f));
        if (lead.contains(&id(b)) || (is_firstp && lvl(b) == top)) && !sty(b) && !tsty(b) {
            to_para(b);
            dem.push(b.clone());
        }
    }
    if !dem.is_empty() && c.h("odtnoh1up") {
        let order: std::collections::HashMap<usize, usize> = hs.iter().enumerate().map(|(i, b)| (id(b), i)).collect();
        for h in &hs {
            if !role_is(h, "heading") || !tr(h, "level") {
                continue;
            }
            let mut k = 0i64;
            for d in &dem {
                if lv0[&id(d)] < 2 || order[&id(d)] > order[&id(h)] {
                    continue;
                }
                if hs.iter().any(|x| order[&id(x)] > order[&id(d)] && order[&id(x)] < order[&id(h)] && lv0[&id(x)] <= lv0[&id(d)]) {
                    continue;
                }
                if lv0[&id(h)] > lv0[&id(d)] {
                    k += 1;
                }
            }
            if k != 0 {
                set_level(h, std::cmp::max(1, lvl(h) - k));
            }
        }
    }
    if one1 || sec1 {
        let rest: Vec<V> = hs.iter().filter(|b| role_is(b, "heading") && eq_int(b, "level", 1) && !sty(b) && !tsty(b)).cloned().collect();
        for b in &rest {
            if rest.len() == 1 && one1 {
                to_para(b);
            } else if rest.len() > 1 && sec1 {
                set_level(b, 2);
            }
        }
    }
    if c.h("odtnoh1first") {
        if let Some(fp) = &firstp {
            if role_is(fp, "heading") && !sty(fp) && !tsty(fp) && !hs.iter().any(|b| sty(b)) {
                let others: Vec<V> = hs.iter().filter(|b| !same(b, fp) && role_is(b, "heading")).cloned().collect();
                if !others.is_empty() {
                    let raw = |b: &V| -> f64 {
                        match style(b).get("size") {
                            None => 0.0,
                            Some(V::None) => panic!("size None"),
                            Some(v) => num(&v),
                        }
                    };
                    let fsz = raw(fp);
                    let mx = others.iter().map(|b| raw(b)).fold(f64::NEG_INFINITY, f64::max);
                    if fsz > mx {
                        let mn = others.iter().map(|b| lvl(b)).min().unwrap();
                        if lvl(fp) <= mn {
                            to_para(fp);
                        }
                    }
                }
            }
        }
    }
}

fn odt_demoted_cover(c: &mut Ctx, blocks: &V, hs0: &HashSet<usize>) {
    let ps = walk_p(blocks);
    if !ps.iter().any(|b| hs0.contains(&id(b)) && !role_is(b, "heading")) {
        return;
    }
    let hs = heads(&ps);
    if c.h("r155Ademo2") {
        if hs.is_empty() || hs.iter().all(|b| lvl(b) >= 2) || (lvl(&hs[0]) >= 2 && hs.len() < 2) {
            return;
        }
        if lvl(&hs[0]) >= 2 && !hs.iter().any(|b| lvl(b) == 1) {
            return;
        }
    } else if hs.len() < 2 || lvl(&hs[0]) < 2 || hs.iter().all(|b| lvl(b) >= 2) {
        return;
    }
    let mut on = false;
    for b in &hs {
        if lvl(b) == 1 {
            if tr(b, "title_style") {
                break;
            }
            on = true;
        }
        if on {
            set_level(b, std::cmp::min(6, lvl(b) + 1));
        }
    }
}

fn size_tot(ps: &[V], with_p: bool) -> Vec<(f64, i64)> {
    let mut tot: Vec<(f64, i64)> = vec![];
    for b in ps {
        if &*role(b) == "paragraph" && !tr(b, "in_cell") && text_nb(b) {
            let z = round1(sz0(b));
            if z != 0.0 {
                let n = clen(&tx(b)) as i64;
                match tot.iter_mut().find(|e| e.0 == z) {
                    Some(e) => e.1 += n,
                    None => tot.push((z, n)),
                }
            }
        }
    }
    let _ = with_p;
    tot
}
fn first_max(tot: &[(f64, i64)]) -> f64 {
    let mut best = &tot[0];
    for e in &tot[1..] {
        if e.1 > best.1 {
            best = e;
        }
    }
    best.0
}
fn odt_prec(c: &mut Ctx, blocks: &V, env: &OdtEnv) {
    let walk = odt_walk(blocks);
    let ps: Vec<V> = walk.iter().filter(|b| is_t(b, "p")).cloned().collect();
    let seq: Vec<V> = walk.iter().filter(|b| matches!(&*bt(b), "p" | "table" | "figure")).cloned().collect();
    let hs = heads(&ps);
    if hs.is_empty() || hs.iter().filter(|b| tr(b, "_authlv")).count() >= 2 {
        return;
    }
    let tot = size_tot(&ps, true);
    if tot.is_empty() {
        return;
    }
    let body = first_max(&tot);
    let ratio = env.odtprec_sz;
    let pos: std::collections::HashMap<usize, usize> = seq.iter().enumerate().map(|(i, b)| (id(b), i)).collect();
    let titlex = c.h("odttitlex");
    let precstyle = c.h("odtprecstyle");
    let mut strong = |b: &V| -> bool {
        if tr(b, "_authlv") || headtree::src_is(b, "outline") || tr(b, "outline") || tr(b, "inh_outline") || (tr(b, "title_builtin") && titlex) {
            return true;
        }
        if tr(b, "in_cell") || tr(b, "list") {
            return false;
        }
        if headtree::src_is(b, "style") && precstyle {
            return match pos.get(&id(b)) {
                Some(i0) => i0 + 1 < seq.len(),
                None => false,
            };
        }
        let sz = {
            let z = sz0(b);
            if z == 0.0 {
                body
            } else {
                z
            }
        };
        if sz < body * ratio {
            return false;
        }
        match pos.get(&id(b)) {
            Some(i) => i + 1 < seq.len(),
            None => false,
        }
    };
    let mut keep: HashSet<usize> = HashSet::new();
    for b in &hs {
        if strong(b) {
            keep.insert(id(b));
        }
    }
    if c.h("odtnoauth") {
        keep = hs.iter().filter(|b| tr(b, "_authlv") || headtree::src_is(b, "outline") || tr(b, "outline") || tr(b, "inh_outline") || (tr(b, "title_builtin") && titlex)).map(|b| id(b)).collect();
    } else if c.h("odtprecnum") {
        let fams: Vec<(V, Option<&'static str>)> = hs.iter().map(|b| (b.clone(), num_family(strip(&tx(b))))).collect();
        let mut i = 0;
        while i < fams.len() {
            let (b, f) = (&fams[i].0, fams[i].1);
            if f.is_some() && !keep.contains(&id(b)) && !tr(b, "in_cell") && !tr(b, "list") && bold(&style(b)) {
                let mut j = i;
                let mut run: Vec<usize> = vec![];
                while j < fams.len() && fams[j].1 == f && !tr(&fams[j].0, "in_cell") && bold(&style(&fams[j].0)) {
                    run.push(id(&fams[j].0));
                    j += 1;
                }
                if run.len() >= 3 {
                    keep.extend(run);
                }
                i = std::cmp::max(j, i + 1);
            } else {
                i += 1;
            }
        }
    }
    let drop: Vec<V> = hs.iter().filter(|b| !keep.contains(&id(b))).cloned().collect();
    for b in &drop {
        headtree::set(c, b, 0, "s-odtprec");
        b.set("_dem", V::Bool(true));
    }
    let rest: Vec<V> = hs.iter().filter(|b| keep.contains(&id(b))).cloned().collect();
    if !drop.is_empty() && !rest.is_empty() {
        headtree::c::rule_hcompact(c, &rest);
    }
}

fn odt_precmid(c: &mut Ctx, blocks: &V) {
    let ps = walk_p(blocks);
    let hs = heads(&ps);
    if hs.is_empty() {
        return;
    }
    let norm = |t: &str| -> String { strip(&cv(11).sub(" ", &t.to_lowercase())).to_string() };
    let mut cnt: std::collections::HashMap<String, i64> = std::collections::HashMap::new();
    for b in &hs {
        *cnt.entry(norm(&tx(b))).or_insert(0) += 1;
    }
    let body_sz = size_tot(&ps, false);
    let body = if body_sz.is_empty() { 0.0 } else { first_max(&body_sz) };
    let look = |b: &V| -> (String, bool) { (format!("{:.1}", sz0(b) + 0.0), headtree::bold(&style(b))) };
    let mut plain: std::collections::HashMap<(String, bool), i64> = std::collections::HashMap::new();
    let mut first: Vec<V> = vec![];
    if c.h("hrepeatsub") {
        let mut at: std::collections::HashMap<String, Vec<usize>> = std::collections::HashMap::new();
        for (n, b) in hs.iter().enumerate() {
            at.entry(norm(&tx(b))).or_default().push(n);
        }
        for (k, v) in &at {
            if v.len() >= 2 && v.windows(2).filter(|w| w[1] - w[0] > 1).count() as f64 >= 0.8 * (v.len() - 1) as f64 {
                cnt.insert(k.clone(), 1);
            }
            first.push(hs[v[0]].clone());
        }
        for b in &hs {
            let t = tx(b);
            let t = t.trim_end_matches(crate::util::is_space);
            *plain.entry(look(b)).or_insert(0) += i64::from(!(t.ends_with(':') || t.ends_with('\u{ff1a}')));
        }
    }
    let mut drop: Vec<V> = vec![];
    for b in &hs {
        if tr(b, "_authlv") || tr(b, "outline") || tr(b, "inh_outline") || headtree::src_is(b, "outline") {
            continue;
        }
        let t = strip(&cv(12).sub(" ", &tx(b))).to_string();
        let sz = {
            let z = sz0(b);
            if z != 0.0 {
                z
            } else if body != 0.0 {
                body
            } else {
                0.0
            }
        };
        let big = body != 0.0 && (sz >= body * 1.2 || sz >= body * 1.1 && plain.get(&look(b)).copied().unwrap_or(0) >= 2);
        let lab = t.ends_with(':') || t.ends_with('\u{ff1a}') || *cnt.get(&norm(&t)).expect("cnt key") >= 2 && !first.iter().any(|f| headtree::id(f) == headtree::id(b));
        if lab && !big {
            drop.push(b.clone());
        }
    }
    for b in &drop {
        headtree::set(c, b, 0, "s-odtprecmid");
    }
    let rest: Vec<V> = hs.iter().filter(|b| is_head(b)).cloned().collect();
    if !drop.is_empty() && !rest.is_empty() {
        headtree::c::rule_hcompact(c, &rest);
    }
}

fn blank_p(b: &V) -> bool {
    is_t(b, "p") && !text_nb(b)
}
fn odt_titlebox(blocks: &V) {
    let bl = lst(blocks);
    let mut cnt: std::collections::HashMap<String, i64> = std::collections::HashMap::new();
    for bx in bl.iter().filter(|b| is_t(b, "box")) {
        for k in kids(bx) {
            if is_t(&k, "p") && text_nb(&k) {
                *cnt.entry(strip(&tx(&k)).to_string()).or_insert(0) += 1;
            }
        }
    }
    let mut seen_h = false;
    for i in 0..bl.len() {
        let b = &bl[i];
        if !seen_h && odt_walk(&list(vec![b.clone()])).iter().any(|x| is_t(x, "p") && is_head(x)) {
            seen_h = true;
        }
        if !is_t(b, "box") || seen_h {
            continue;
        }
        let ks: Vec<V> = kids(b).into_iter().filter(|k| !blank_p(k)).collect();
        if ks.len() != 1 || !is_t(&ks[0], "p") {
            continue;
        }
        let k = &ks[0];
        if !eq_int(k, "_bxn", 1) {
            continue;
        }
        let from_ok = matches!(b.get("from"), Some(V::Str(ref x)) if &**x == "table1x1") || (isnone(b, "from") && matches!(b.get("shape"), Some(V::Str(ref x)) if &**x == "textbox"));
        if !from_ok {
            continue;
        }
        let tx0 = strip(&tx(k)).to_string();
        let n = clen(&tx0);
        if !matches!(&*role(k), "paragraph" | "heading") || tr(k, "list") || tr(k, "in_cell") || tx0.contains('\n') || !(1..=80).contains(&n) || !cv(13).is_search(&tx0) {
            continue;
        }
        if ["outline", "inh_outline", "xf_outline", "title_style"].iter().any(|a| !isnone(k, a)) || tr(k, "_authlv") {
            continue;
        }
        if cv(14).is_match(&tx0) {
            continue;
        }
        if cv(15).is_search(&tx0) || cv(16).is_match(&tx0) || stx(115).is_match(&tx0) {
            continue;
        }
        if headtree::st(1).is_search(&tx0) || headtree::st(20).is_match(&tx0) || stx(28).is_match(&tx0) || cnt.get(&tx0).copied().unwrap_or(0) > 1 {
            continue;
        }
        if !bl[i + 1..].iter().any(|x| (is_t(x, "p") && text_nb(x)) || matches!(&*bt(x), "table" | "figure" | "box")) {
            continue;
        }
        let mut nb: Vec<V> = vec![];
        if let Some(x) = bl[..i].iter().rev().find(|x| !blank_p(x)) {
            nb.push(x.clone());
        }
        if let Some(x) = bl[i + 1..].iter().find(|x| !blank_p(x)) {
            nb.push(x.clone());
        }
        if nb.iter().any(|x| is_t(x, "box") && kids(x).iter().filter(|y| is_t(y, "p") && text_nb(y)).count() <= 1) {
            continue;
        }
        if role_is(k, "heading") {
            continue;
        }
        k.set("role", s("heading"));
        k.set("level", vi(1));
        k.set("text", s(&tx0));
        seen_h = true;
    }
}

pub fn odt_stage1(c: &mut Ctx, blocks: V, _cfg: &Cfg) -> Result<V, Bail> {
    catch_unwind(AssertUnwindSafe(|| {
        let looks = c.h("odtlooks");
        if !looks && c.h("subpara") {
            odt_subpara(&blocks);
        }
        if c.h("tstyle25") {
            odt_tstyle25(&blocks);
        }
        if !looks && c.h("oneoff") {
            odt_oneoff(&blocks);
        }
        if !looks && c.h("odtnoh1") {
            let hs0_keep: Vec<V> = odt_walk(&blocks).into_iter().filter(|b| is_t(b, "p") && is_head(b)).collect();
            let hs0: HashSet<usize> = hs0_keep.iter().map(|b| id(b)).collect();
            odt_noh1(c, &blocks);
            if c.h("r153Ademo") && !hs0.is_empty() {
                odt_demoted_cover(c, &blocks, &hs0);
            }
            drop(hs0_keep);
        }
        blocks.clone()
    }))
    .map_err(bail_of)
}

pub fn odt_stage3(c: &mut Ctx, blocks: V, cfg: &Cfg, env: &OdtEnv) -> Result<V, Bail> {
    catch_unwind(AssertUnwindSafe(|| {
        if !cfg.slides() {
            if !c.h("odtlooks") && c.h("odtprec") {
                odt_prec(c, &blocks, env);
            }
            if c.h("odtprecmid") {
                odt_precmid(c, &blocks);
            }
            if c.h("odttitlebox") {
                odt_titlebox(&blocks);
            }
        }
        blocks.clone()
    }))
    .map_err(bail_of)
}

pub fn run_odt_post(c: &mut Ctx, blocks: V, cfg: &Cfg, env: &OdtEnv) -> Result<V, Bail> {
    let b = odt_stage1(c, blocks, cfg)?;
    odt_stage3(c, b, cfg, env)
}

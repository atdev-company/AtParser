// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use super::f5c_base::lim;
use super::api::*;
use super::f5c_base::*;
use super::ir::*;
use super::rx;
use super::sym::*;
use crate::util::{strip, R};
use std::cell::Cell;
use std::collections::{HashMap, HashSet};

thread_local! {
    static RUN_CTR: Cell<i64> = Cell::new(0);
}
fn fresh_run_key() -> i64 {
    RUN_CTR.with(|c| {
        c.set(c.get() + 1);
        0x7f00_0000_0000 + c.get() * 64
    })
}

#[derive(Clone, Copy)]
struct Dec {
    child: bool,
    end_run: bool,
    plv: Option<i64>,
    i: usize,
}
struct Cc {
    cs0: bool,
    cs2: bool,
    csf: Vec<i64>,
    fam: bool,
}

fn first_line(t: &str) -> &str {
    t.split('\n').next().unwrap_or("")
}
fn circ(cx: &mut Cx, cc: &Cc, b: NId) -> R<bool> {
    let t = text_or(&cx.ir, b)?;
    if !(t_is(&cx.ir, b, "p")? && (role_eq(&cx.ir, b, "paragraph") || role_eq(&cx.ir, b, "heading"))) {
        return Ok(false);
    }
    if cx.ir.str_or(b, super::sym::sym("_band"), "")? == "title" && is_head(&cx.ir, b) {
        return Ok(false);
    }
    if circ_any(&t).is_none() || circ_multi_n(&t) >= 2 {
        return Ok(false);
    }
    if !strip(&t).contains('\n') {
        return Ok(true);
    }
    if !cc.cs0 {
        return Ok(false);
    }
    match circ_fam(&t) {
        Some(f) if cc.csf.contains(&f) => {}
        _ => return Ok(false),
    }
    if rx::is_search(hx(66), &t)? {
        return Ok(false);
    }
    if circ_sentform(cx, first_line(&t))? {
        return Ok(true);
    }
    if cc.cs2 {
        let flat = sub_all(hx(67), strip(&t), " ")?;
        return circ_sentform(cx, &flat);
    }
    Ok(false)
}
fn circ_own(cx: &mut Cx, b: NId, kids: Vec<NId>, allb: &[NId], first: usize, i: usize, end_run: bool) -> R<Vec<NId>> {
    let bt = text_or(&cx.ir, b)?;
    let f = circ_fam(&bt);
    if circ_body(&bt).chars().filter(|&c| !crate::util::is_space(c)).count() > 60 {
        return Ok(vec![]);
    }
    let mut kept = vec![];
    for x in kids {
        let xt = text_or(&cx.ir, x)?;
        if !(t_is(&cx.ir, x, "p")? && !is_head(&cx.ir, x) && circ_fam(&xt) == f && circ_multi_n(&xt) > 1) {
            kept.push(x);
        }
    }
    if !end_run {
        return Ok(kept);
    }
    let glyph = |ir: &Ir, x: NId| -> R<Option<String>> {
        if !t_is(ir, x, "p")? {
            return Ok(None);
        }
        let re = super::rx::Rx(super::rxdata::structure::PATS, super::rxdata::structure::BULLET_RE);
        Ok(super::rx::search(re, &text_or(ir, x)?)?.filter(|m| m.start(0) == 0).and_then(|m| m.group(1)))
    };
    let mut before: HashSet<Option<String>> = HashSet::new();
    for &x in allb[..first].iter().rev() {
        if t_is(&cx.ir, x, "p")? && is_head(&cx.ir, x) {
            break;
        }
        before.insert(glyph(&cx.ir, x)?);
    }
    for &x in allb.get(first + 1..i).unwrap_or(&[]) {
        before.remove(&glyph(&cx.ir, x)?);
    }
    before.remove(&None);
    let lb = left(&cx.ir, b)?;
    for (n, &x) in kept.iter().enumerate() {
        if t_is(&cx.ir, x, "p")? && !is_head(&cx.ir, x) {
            let g = glyph(&cx.ir, x)?;
            let outer = g.is_some() && before.contains(&g);
            let xt = text_or(&cx.ir, x)?;
            if outer || g.is_none() && !cx.ir.gtruthy(x, LIST) && circ_fam(&xt).is_none() && left(&cx.ir, x)? <= lb && !strip(&xt).is_empty() {
                kept.truncate(n);
                break;
            }
        }
    }
    Ok(kept)
}
fn tfam(ir: &Ir, b: NId) -> R<Option<i64>> {
    Ok(circ_fam(&text_or(ir, b)?))
}
fn tnum(ir: &Ir, b: NId) -> R<Option<i64>> {
    Ok(circ_num(&text_or(ir, b)?))
}
fn brk_t(ir: &Ir, x: NId) -> R<bool> {
    rx::is_match(hx(55), &text_or(ir, x)?)
}
fn is_blank_p(ir: &Ir, x: NId) -> R<bool> {
    Ok(t_is(ir, x, "p")? && strip(&text_or(ir, x)?).is_empty() && !ir.gtruthy(x, LIST))
}
const FAR: i64 = 1 << 30;

fn same_or_anc(ir: &Ir, cc: &Cc, first_seen: &HashMap<Option<i64>, i64>, x: NId, f: Option<i64>) -> R<bool> {
    let g = tfam(ir, x)?;
    if g.is_none() {
        return Ok(false);
    }
    Ok(!cc.fam || g == f || first_seen.get(&g).copied().unwrap_or(FAR) < first_seen.get(&f).copied().unwrap_or(FAR))
}

#[allow(clippy::too_many_arguments)]
fn scan(cx: &mut Cx, cc: &Cc, allb: &[NId], first_seen: &HashMap<Option<i64>, i64>, i: usize, b: NId, f: Option<i64>, plv_kid: Option<i64>, skipbrk: bool, seqf: bool) -> R<(Vec<NId>, bool, bool)> {
    let (mut kids, mut end_run, mut seq_cut) = (vec![], true, false);
    for x in &allb[i + 1..] {
        let x = *x;
        if t_is(&cx.ir, x, "break")? || is_blank_p(&cx.ir, x)? {
            continue;
        }
        if t_is(&cx.ir, x, "p")? && circ(cx, cc, x)? {
            if same_or_anc(&cx.ir, cc, first_seen, x, f)? {
                end_run = false;
                if seqf && tfam(&cx.ir, x)? == f && tnum(&cx.ir, x)? != Some(tnum(&cx.ir, b)?.unwrap_or(0) + 1) {
                    end_run = true;
                    seq_cut = true;
                }
                break;
            }
            kids.push(x);
            continue;
        }
        if t_is(&cx.ir, x, "p")? && is_head(&cx.ir, x) && (plv_kid.is_none() || lvl(&cx.ir, x)? <= plv_kid.unwrap()) {
            if skipbrk && brk_t(&cx.ir, x)? {
                kids.push(x);
                continue;
            }
            break;
        }
        kids.push(x);
    }
    Ok((kids, end_run, seq_cut))
}

fn prev_plain(cx: &mut Cx, cc: &Cc, allb: &[NId], i: usize) -> R<Option<NId>> {
    for p in allb[..i].iter().rev() {
        if t_is(&cx.ir, *p, "p")? && !strip(&text_or(&cx.ir, *p)?).is_empty() && !circ(cx, cc, *p)? {
            return Ok(Some(*p));
        }
    }
    Ok(None)
}
fn list_lv_under(cx: &Cx, prev: Option<NId>, b: NId) -> R<i64> {
    match prev {
        Some(p) if cx.ir.gtruthy(p, LIST) && left(&cx.ir, b)? > left(&cx.ir, p)? => {
            let l = cx.ir.req_node(p, LIST)?;
            Ok(cx.ir.req_int(l, LEVEL)? + 1)
        }
        _ => Ok(0),
    }
}

pub fn rule_circrole(cx: &mut Cx, paras: &[NId], allb: &[NId], fam: bool, last: bool, seq: bool, restart: bool) -> R<()> {
    let cs0 = cx.hc.on("circsent")?;
    let cs2 = cx.hc.on("circsent2")?;
    let csf: Vec<i64> = if cs2 { vec![1, 2, 3, 4, 5] } else { vec![2, 4] };
    let cc = Cc { cs0, cs2, csf, fam };
    let pos: HashMap<NId, usize> = allb.iter().enumerate().map(|(i, b)| (*b, i)).collect();
    let mut cands: Vec<NId> = vec![];
    for b in paras {
        if pos.contains_key(b) && circ(cx, &cc, *b)? {
            cands.push(*b);
        }
    }
    let mut nohead: std::collections::HashSet<NId> = Default::default();
    if cx.hc.on("numrolelist")? {
        nohead = super::p1_title::plain_list_circ(cx, &cands, allb)?;
        let tocline = cx.hc.on("tocline")?;
        let toc = super::p1_guess::contents_ids(&cx.ir, allb, tocline)?;
        nohead.extend(cands.iter().copied().filter(|b| toc.contains(b) || cx.ir.gtruthy(*b, super::sym::sym("_tocl"))));
    }
    let cf2 = cx.hc.on("circfam2")?;
    let hconv_cs = cx.hc.on("circsent")?;
    let mut first_seen: HashMap<Option<i64>, i64> = HashMap::new();
    for b in &cands {
        let f = tfam(&cx.ir, *b)?;
        first_seen.entry(f).or_insert(pos[b] as i64);
    }
    let mut parent_of: HashMap<NId, Option<i64>> = HashMap::new();
    let mut kidlv_of: HashMap<NId, Option<i64>> = HashMap::new();
    let mut hinted: HashSet<NId> = HashSet::new();
    let mut dec: HashMap<NId, Dec> = HashMap::new();
    let mut order: Vec<NId> = vec![];
    let mut first_of: HashMap<NId, NId> = HashMap::new();
    let own = cx.hc.on("circown")?;
    for b in &cands {
        let b = *b;
        let i = pos[&b];
        let mut plv: Option<i64> = None;
        let mut plv_hint: Option<i64> = None;
        let mut plv_kid0: Option<i64> = None;
        let f = tfam(&cx.ir, b)?;
        let mut prev_c: Option<NId> = None;
        for c in order.iter().rev() {
            if pos[c] < i && (!fam || tfam(&cx.ir, *c)? == f) {
                prev_c = Some(*c);
                break;
            }
        }
        if let Some(pc) = prev_c {
            let clv = if is_head(&cx.ir, pc) { lvl(&cx.ir, pc)? } else { parent_of[&pc].filter(|x| *x != 0).unwrap_or(1) + 1 };
            let mut between: Vec<NId> = vec![];
            for x in &allb[pos[&pc] + 1..i] {
                if t_is(&cx.ir, *x, "p")? && is_head(&cx.ir, *x) && !brk_t(&cx.ir, *x)? {
                    between.push(*x);
                }
            }
            let sib = cx.hc.on("r156Asib")? && dec[&pc].child;
            let mut all = true;
            for x in &between {
                let xl = lvl(&cx.ir, *x)?;
                if !(xl > clv || (sib && xl >= clv && rx::is_match(hx(68), &text_or(&cx.ir, *x)?)?)) {
                    all = false;
                    break;
                }
            }
            if all {
                plv = parent_of[&pc];
                plv_kid0 = kidlv_of.get(&pc).copied().flatten();
                if plv.is_some() {
                    first_of.insert(b, first_of[&pc]);
                }
            }
        }
        if plv.is_none() && fam && cf2 {
            let mut a: Option<NId> = None;
            for c in order.iter().rev() {
                if pos[c] < i {
                    let cf = tfam(&cx.ir, *c)?;
                    if cf != f && first_seen.get(&cf).copied().unwrap_or(FAR) < first_seen.get(&f).copied().unwrap_or(FAR) {
                        a = Some(*c);
                        break;
                    }
                }
            }
            if let Some(an) = a {
                if cs2 {
                    let at = text_or(&cx.ir, an)?;
                    if circ_sentform(cx, &at)? && !circ_field(&at)? {
                        a = None;
                    }
                }
            }
            if let Some(an) = a {
                if dec[&an].child && (tnum(&cx.ir, b)? == Some(1) || (prev_c.is_some() && hinted.contains(&prev_c.unwrap()))) {
                    let alv = match parent_of[&an] {
                        Some(p) if p != 0 => p + 1,
                        _ => 2,
                    };
                    let mut between_any = false;
                    for x in &allb[pos[&an] + 1..i] {
                        if t_is(&cx.ir, *x, "p")? && is_head(&cx.ir, *x) && !brk_t(&cx.ir, *x)? {
                            between_any = true;
                            break;
                        }
                    }
                    if !between_any {
                        plv_hint = Some(alv);
                        hinted.insert(b);
                    }
                }
            }
        }
        if plv.is_none() {
            let mut hs: Vec<NId> = vec![];
            for x in allb[..i].iter().rev() {
                if t_is(&cx.ir, *x, "p")? && is_head(&cx.ir, *x) {
                    let xt = text_or(&cx.ir, *x)?;
                    let drop = circ_any(&xt).is_some() && cx.ir.str_or(*x, super::sym::sym("_band"), "")? != "title" && (!fam || !(first_seen.get(&tfam(&cx.ir, *x)?).copied().unwrap_or(FAR) < first_seen.get(&f).copied().unwrap_or(FAR)));
                    if !drop {
                        hs.push(*x);
                    }
                }
            }
            let mut nb: Vec<NId> = vec![];
            for x in &hs {
                if !brk_t(&cx.ir, *x)? {
                    nb.push(*x);
                }
            }
            if !nb.is_empty() || !hs.is_empty() {
                let h0 = if !nb.is_empty() { nb[0] } else { hs[0] };
                plv = Some(lvl(&cx.ir, h0)?);
            }
        }
        let plv_kid = if plv_kid0.is_none() { plv } else { plv_kid0 };
        if plv_hint.is_some() {
            plv = plv_hint;
        }
        first_of.entry(b).or_insert(b);
        parent_of.insert(b, plv);
        kidlv_of.insert(b, plv_kid);
        order.push(b);
        let seqa = cx.hc.on("r156Aseq")?;
        let seqf = seq || seqa;
        let (mut kids, mut end_run, mut seq_cut) = scan(cx, &cc, allb, &first_seen, i, b, f, plv_kid, false, seqf)?;
        if cx.hc.on("r156Abrk")? && end_run {
            let (k2, e2, s2) = scan(cx, &cc, allb, &first_seen, i, b, f, plv_kid, true, seqf)?;
            if !e2 {
                kids = k2;
                end_run = e2;
                seq_cut = s2;
            }
        }
        let after = kids.clone();
        if own {
            kids = circ_own(cx, b, kids, allb, pos[&first_of[&b]], i, end_run)?;
        }
        let mut child = false;
        for x in &kids {
            let x = *x;
            if t_in(&cx.ir, &Val::Node(x), &["table", "figure"])? || (t_is(&cx.ir, x, "p")? && (is_head(&cx.ir, x) || (fam && circ(cx, &cc, x)?))) {
                child = true;
            } else if t_is(&cx.ir, x, "p")? && rx::is_match(hx(69), &text_or(&cx.ir, x)?)? {
                continue;
            } else if t_is(&cx.ir, x, "p")? && (cx.ir.gtruthy(x, LIST) || left(&cx.ir, x)? > left(&cx.ir, b)? || !end_run || (seq_cut && rx::is_match(hx(70), &text_or(&cx.ir, x)?)?)) {
                child = true;
            }
        }
        if last && !child && end_run && order.len() > 1 {
            let o1 = &order[..order.len() - 1];
            let mut prev_sib: Option<NId> = None;
            for c in o1.iter().rev() {
                if !fam || tfam(&cx.ir, *c)? == f {
                    prev_sib = Some(*c);
                    break;
                }
            }
            if let Some(ps) = prev_sib {
                if dec[&ps].child && !dec[&ps].end_run && parent_of[&ps] == plv {
                    let mut anyt = false;
                    for x in &after {
                        if t_is(&cx.ir, *x, "p")? {
                            let xt = text_or(&cx.ir, *x)?;
                            if !strip(&xt).is_empty() && !rx::is_match(hx(69), &xt)? {
                                anyt = true;
                                break;
                            }
                        }
                    }
                    if anyt {
                        child = true;
                    }
                }
            }
        }
        if child {
            let mut nonnote: Vec<NId> = vec![];
            for x in &kids {
                let xt = text_or(&cx.ir, *x)?;
                let note = t_is(&cx.ir, *x, "p")? && (rx::is_match(hx(69), &xt)? || (strip(&xt).is_empty() && !cx.ir.gtruthy(*x, LIST)));
                if !note {
                    nonnote.push(*x);
                }
            }
            let single = nonnote.len() == 1 && t_is(&cx.ir, nonnote[0], "p")? && !is_head(&cx.ir, nonnote[0]) && !circ(cx, &cc, nonnote[0])?;
            let tx = text_or(&cx.ir, b)?;
            let mut ev: Option<&str> = None;
            if cx.hc.on("r156Afld")? && circ_field(&tx)? {
                ev = Some("fld");
            } else if cx.hc.on("r156Alab")? && rx::is_match(hx(64), circ_body(&tx))? {
                ev = Some("lab");
            } else if cx.hc.on("r156Asent")? && circ_sentstrong(&tx)? {
                ev = Some("sent");
            } else if cx.hc.on("r156Aone")? && single {
                ev = Some("one");
            }
            if let Some(e) = ev {
                child = false;
                cx.ir.set(b, _PILIST, vstr(e));
            } else if cx.hc.on("r156Aprot")? && {
                let mut c = nonnote.len() >= 2;
                if !c {
                    for x in &nonnote {
                        if t_in(&cx.ir, &Val::Node(*x), &["table", "figure"])? || is_head(&cx.ir, *x) {
                            c = true;
                            break;
                        }
                    }
                }
                c
            } {
                if !end_run {
                    cx.ir.set(b, _PIHEAD, Val::Bool(true));
                } else {
                    let o1 = &order[..order.len() - 1];
                    let mut ps: Option<NId> = None;
                    for c in o1.iter().rev() {
                        if tfam(&cx.ir, *c)? == f {
                            ps = Some(*c);
                            break;
                        }
                    }
                    if let Some(ps) = ps {
                        if cx.ir.gtruthy(ps, _PIHEAD) {
                            cx.ir.set(b, _PIHEAD, Val::Bool(true));
                        }
                    }
                }
            }
        }
        if plv_hint.is_some() && !child {
            plv = plv_kid;
            parent_of.insert(b, plv_kid);
            hinted.remove(&b);
        }
        dec.insert(b, Dec { child, end_run, plv, i });
    }
    let mut runs: Vec<Vec<NId>> = vec![];
    let mut cur: Vec<NId> = vec![];
    for b in &cands {
        cur.push(*b);
        if dec[b].end_run {
            runs.push(std::mem::take(&mut cur));
        }
    }
    if !cur.is_empty() {
        runs.push(cur);
    }
    let mut sibrun: HashMap<NId, usize> = HashMap::new();
    let mut store: Vec<(Vec<NId>, i64)> = vec![];
    let mut sublv: HashMap<usize, i64> = HashMap::new();
    if hconv_cs {
        for run in &runs {
            let mut ded: Vec<NId> = vec![];
            for b in run {
                let f = tfam(&cx.ir, *b)?;
                let t = text_or(&cx.ir, *b)?;
                if f.map(|f| cc.csf.contains(&f)).unwrap_or(false) && !circ_field(&t)? {
                    ded.push(*b);
                }
            }
            let mut subs: Vec<Vec<NId>> = vec![];
            let dedfs: Vec<Vec<NId>> = if !cs2 {
                vec![ded.clone()]
            } else {
                let mut fams: Vec<i64> = vec![];
                for b in &ded {
                    if let Some(f) = tfam(&cx.ir, *b)? {
                        if !fams.contains(&f) {
                            fams.push(f);
                        }
                    }
                }
                fams.sort();
                let mut out = vec![];
                for f in fams {
                    let mut g = vec![];
                    for b in &ded {
                        if tfam(&cx.ir, *b)? == Some(f) {
                            g.push(*b);
                        }
                    }
                    out.push(g);
                }
                out
            };
            for dedf in dedfs {
                let mut cur: Vec<NId> = vec![];
                for b in dedf {
                    let n1 = tnum(&cx.ir, b)?;
                    let n0 = if !cur.is_empty() { tnum(&cx.ir, *cur.last().unwrap())? } else { None };
                    if !cur.is_empty() && n0.is_some() && n1.is_some() && n1.unwrap() <= n0.unwrap() {
                        subs.push(std::mem::take(&mut cur));
                    }
                    cur.push(b);
                }
                if !cur.is_empty() {
                    subs.push(cur);
                }
            }
            for sub in subs {
                let mut ns = 0;
                for b in &sub {
                    let t = text_or(&cx.ir, *b)?;
                    if circ_sentform(cx, &t)? || !dec[b].child {
                        ns += 1;
                    }
                }
                if ns * 2 > sub.len() {
                    let key = fresh_run_key();
                    store.push((sub.clone(), key));
                    let si = store.len() - 1;
                    for b in &sub {
                        if cx.ir.gtruthy(*b, _PIHEAD) {
                            continue;
                        }
                        sibrun.insert(*b, si);
                        cx.ir.set(*b, _CSRUN, Val::Int(key));
                        if dec[b].child {
                            dec.get_mut(b).unwrap().child = false;
                            if cs2 {
                                cx.ir.set(*b, _CSFLIP, Val::Bool(true));
                            }
                        }
                    }
                }
            }
        }
    }
    if !nohead.is_empty() {
        for run in &runs {
            let mut fams: Vec<Option<i64>> = vec![];
            for b in run {
                let f = tfam(&cx.ir, *b)?;
                if !fams.contains(&f) {
                    fams.push(f);
                }
            }
            fams.sort();
            for ff in fams {
                let mut grp: Vec<NId> = vec![];
                for b in run {
                    if tfam(&cx.ir, *b)? == ff {
                        grp.push(*b);
                    }
                }
                if !grp.iter().any(|b| nohead.contains(b) && dec[b].child) {
                    continue;
                }
                let key = fresh_run_key();
                store.push((grp.clone(), key));
                let si = store.len() - 1;
                for b in &grp {
                    if !nohead.contains(b) {
                        continue;
                    }
                    if !sibrun.contains_key(b) {
                        sibrun.insert(*b, si);
                        cx.ir.set(*b, _CSRUN, Val::Int(key));
                    }
                    if dec[b].child {
                        dec.get_mut(b).unwrap().child = false;
                        cx.ir.set(*b, _CSFLIP, Val::Bool(true));
                    }
                }
            }
        }
    }
    if cx.hc.on("r156Afld")? || cx.hc.on("r156Alab")? || cx.hc.on("r156Asent")? || cx.hc.on("r156Aone")? {
        for run in &runs {
            let mut forced: Vec<NId> = vec![];
            for b in run {
                if cx.ir.gtruthy(*b, _PILIST) && !sibrun.contains_key(b) {
                    forced.push(*b);
                }
            }
            let mut fams: Vec<i64> = vec![];
            for b in &forced {
                if let Some(f) = tfam(&cx.ir, *b)? {
                    if !fams.contains(&f) {
                        fams.push(f);
                    }
                }
            }
            fams.sort();
            for ff in fams {
                let mut grp: Vec<NId> = vec![];
                for b in &forced {
                    if tfam(&cx.ir, *b)? == Some(ff) {
                        grp.push(*b);
                    }
                }
                let key = fresh_run_key();
                store.push((grp.clone(), key));
                let si = store.len() - 1;
                for b in &grp {
                    sibrun.insert(*b, si);
                    cx.ir.set(*b, _CSRUN, Val::Int(key));
                    if is_head(&cx.ir, *b) {
                        cx.ir.set(*b, _CSFLIP, Val::Bool(true));
                    }
                }
            }
        }
    }
    if restart {
        let mut sub: Vec<Vec<NId>> = vec![];
        for run in &runs {
            let mut byf: Vec<(Option<i64>, Vec<NId>)> = vec![];
            for b in run {
                let f = tfam(&cx.ir, *b)?;
                match byf.iter_mut().find(|e| e.0 == f) {
                    Some(e) => e.1.push(*b),
                    None => byf.push((f, vec![*b])),
                }
            }
            for (_, xs) in &byf {
                let mut cur = vec![xs[0]];
                for w in 0..xs.len() - 1 {
                    let (prv, b) = (xs[w], xs[w + 1]);
                    let (n0, n1) = (tnum(&cx.ir, prv)?, tnum(&cx.ir, b)?);
                    if n0.is_some() && n1.is_some() && n1.unwrap() <= n0.unwrap() {
                        sub.push(std::mem::take(&mut cur));
                    }
                    cur.push(b);
                }
                if cur.len() < run.len() {
                    sub.push(cur);
                }
            }
        }
        for r in sub {
            if !r.is_empty() {
                runs.push(r);
            }
        }
    }
    for run in &runs {
        if run.len() >= 3 && dec[run.last().unwrap()].child && run[..run.len() - 1].iter().all(|x| !dec[x].child) {
            dec.get_mut(run.last().unwrap()).unwrap().child = false;
        }
    }
    if own {
        for run in &runs {
            let grp: Vec<NId> = run.iter().copied().filter(|b| !dec[b].child).collect();
            let Some(key) = grp.iter().find(|b| cx.ir.gtruthy(**b, _CSRUN)).and_then(|b| cx.ir.get(*b, _CSRUN).cloned()) else { continue };
            for &b in &grp {
                if !cx.ir.gtruthy(b, _CSRUN) {
                    cx.ir.set(b, _CSRUN, key.clone());
                    if !sibrun.contains_key(&b) {
                        let si = match grp.iter().find_map(|x| sibrun.get(x).copied()) {
                            Some(si) => si,
                            None => {
                                store.push((grp.clone(), 0));
                                store.len() - 1
                            }
                        };
                        sibrun.insert(b, si);
                    }
                }
            }
        }
    }
    for b in &cands {
        let b = *b;
        let d = dec[&b];
        if d.child {
            let lv = lim().min(match d.plv {
                Some(p) if p != 0 => p + 1,
                _ => 2,
            });
            if cx.ir.gtruthy(b, LIST) {
                cx.ir.pop(b, LIST);
            }
            if !is_head(&cx.ir, b) || lvl(&cx.ir, b)? != lv {
                make_heading(&mut cx.ir, b, lv);
                if !cx.ir.has(b, HINFO) {
                    let n = cx.ir.new_node(vec![(SRC, vstr("circ")), (FAM, Val::None)]);
                    cx.ir.set(b, HINFO, Val::Node(n));
                }
            }
        } else {
            if is_head(&cx.ir, b) {
                make_para(&mut cx.ir, b);
            }
            if !cx.ir.gtruthy(b, LIST) {
                let prev = prev_plain(cx, &cc, allb, d.i)?;
                let mut lv = list_lv_under(cx, prev, b)?;
                if let Some(si) = sibrun.get(&b).copied() {
                    if !sublv.contains_key(&si) {
                        let mut lvs: Vec<i64> = vec![];
                        let members = store[si].0.clone();
                        for m in &members {
                            if cx.ir.gtruthy(*m, LIST) {
                                continue;
                            }
                            let pm = prev_plain(cx, &cc, allb, dec[m].i)?;
                            lvs.push(list_lv_under(cx, pm, *m)?);
                        }
                        let v = if lvs.is_empty() { lv } else { *lvs.iter().min().unwrap() };
                        sublv.insert(si, v);
                    }
                    lv = sublv[&si];
                }
                let l = new_list_dict(&mut cx.ir, lv, false);
                cx.ir.set(b, LIST, Val::Node(l));
            }
        }
    }
    Ok(())
}

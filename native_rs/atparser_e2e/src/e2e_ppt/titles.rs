// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use super::px::*;
use super::rd::*;
use super::rules1::*;
use crate::rxp;
use crate::util::*;
use crate::val::*;

type Face = (Option<f64>, bool);

fn face_of(b: &V) -> Face {
    let st = sty(b);
    let sz = match st.get("size") {
        Some(V::Int(i)) => Some(i as f64),
        Some(V::Float(f)) => Some(f),
        _ => None,
    };
    (sz, gt(&st, "bold"))
}
fn page_of(b: &V) -> i64 {
    match b.get("page") {
        Some(V::Int(i)) => i,
        _ => -1,
    }
}
fn or0(f: Option<f64>) -> f64 {
    match f {
        Some(x) => x,
        None => 0.0,
    }
}
fn outline_none_or_2(b: &V) -> bool {
    matches!(b.get("outline"), None | Some(V::None) | Some(V::Int(2)))
}

impl Rd {
    pub fn solo_titles(&self, blocks: &[V]) -> R<()> {
        if self.slides.len() >= 3 {
            return Ok(());
        }
        let notab = self.f.solonotab;
        let mut pages: Vec<(i64, Vec<V>)> = vec![];
        for b in blocks {
            let pg = page_of(b);
            match pages.iter_mut().find(|e| e.0 == pg) {
                Some(e) => e.1.push(b.clone()),
                None => pages.push((pg, vec![b.clone()])),
            }
        }
        for (_, bl) in pages {
            if bl.iter().any(|b| gt(b, "slide_title") || gt(b, "outline")) {
                continue;
            }
            let mut ps: Vec<(V, bool)> = vec![];
            for b in &bl {
                if is_p(b) {
                    let wide = match b.get("bbox") {
                        Some(bb) if bb.truthy() => nth_num(&bb, 2) - nth_num(&bb, 0) >= 0.6 * self.w,
                        _ => false,
                    };
                    ps.push((b.clone(), wide));
                } else if &*tt(b) == "table" && !notab {
                    for rw in b.get("rows").map(|r| r.items()).unwrap_or_default() {
                        for c in rw.items() {
                            for k in c.get("kids").map(|x| x.items()).unwrap_or_default() {
                                if &*tt(&k) == "p" {
                                    ps.push((k, true));
                                }
                            }
                        }
                    }
                }
            }
            ps.retain(|(x, _)| !blank(&x.text("text")));
            if ps.len() != 1 {
                continue;
            }
            let (b, wide) = (&ps[0].0, ps[0].1);
            let t0 = b.text("text");
            if gt(b, "list") || clen(&t0) > 100 || strip(&t0).contains('\n') {
                continue;
            }
            if gn(&sty(b), "size") >= 24.0 && wide {
                let t = norm(&t0);
                if !has_letter(&t)? {
                    continue;
                }
                b.set("text", s(&t));
                b.set("outline", V::Int(1));
                b.set("slide_title", V::Bool(true));
                b.set("implicit_title", V::Bool(true));
            }
        }
        Ok(())
    }

    pub fn deck_titles(&self, blocks: &[V]) -> R<()> {
        let h = self.h;
        let top_of = |b: &V| -> Option<f64> {
            match b.get("bbox") {
                Some(bb) if bb.truthy() => Some((h - nth_num(&bb, 3)) / h),
                _ => None,
            }
        };
        let collect = || {
            let mut faces: Vec<(Face, Vec<i64>)> = vec![];
            let mut slots: Vec<(Face, Vec<(i64, f64)>)> = vec![];
            for b in blocks {
                if gt(b, "slide_title") && has_style(b) {
                    let k = face_of(b);
                    let pg = page_of(b);
                    match faces.iter_mut().find(|e| e.0 == k) {
                        Some(e) => {
                            if !e.1.contains(&pg) {
                                e.1.push(pg)
                            }
                        }
                        None => faces.push((k, vec![pg])),
                    }
                    if let Some(tp) = top_of(b) {
                        match slots.iter_mut().find(|e| e.0 == k) {
                            Some(e) => e.1.push((pg, tp)),
                            None => slots.push((k, vec![(pg, tp)])),
                        }
                    }
                }
            }
            (faces, slots)
        };
        let mut pages: Vec<(i64, Vec<V>)> = vec![];
        for b in blocks {
            let pg = page_of(b);
            match pages.iter_mut().find(|e| e.0 == pg) {
                Some(e) => e.1.push(b.clone()),
                None => pages.push((pg, vec![b.clone()])),
            }
        }
        let (slot, lone, find) = (self.f.r6("slotttl"), self.f.r6("lonettl"), self.f.r6("slotfind"));
        let nsl = self.slides.len();
        let sent = rxp!(r"[.。?？!:;]\s*$");
        let short_ok = |b: &V| -> bool {
            let t = b.text("text");
            let tn = clen(strip(&t));
            has_style(b) && is_p(b) && !gt(b, "list") && outline_none_or_2(b) && !gt(b, "in_cell") && !gt(b, "in_diagram") && 2 <= tn && tn <= 100 && !strip(&t).contains('\n')
        };
        let deco = |x: &V| -> bool {
            if &*tt(x) != "figure" {
                return false;
            }
            match x.get("bbox") {
                Some(bb) if bb.truthy() => {
                    let ar = (nth_num(&bb, 2) - nth_num(&bb, 0)) * (nth_num(&bb, 3) - nth_num(&bb, 1)) / (self.w * h);
                    ar <= 0.04 || ar >= 0.8
                }
                _ => false,
            }
        };
        let make = |b: &V| {
            b.set("text", s(&norm(&b.text("text"))));
            b.set("outline", V::Int(1));
            b.set("slide_title", V::Bool(true));
            b.set("implicit_title", V::Bool(true));
            b.set("_slottl", V::Bool(true));
        };
        let grand = |b: &V| -> bool {
            if !self.f.lonesize {
                return true;
            }
            let z = gn(&sty(b), "size");
            z >= 0.074 * h || (!gt(b, "_subph") && (z >= 0.036 * h || z >= 1.3 * if self.deck_ref != 0.0 { self.deck_ref } else { 1e9 }))
        };
        let face_pass = |second: bool| -> R<()> {
            let (faces, slots) = collect();
            for (pg, bl) in &pages {
                if bl.iter().any(|b| gt(b, "slide_title")) {
                    continue;
                }
                let ps: Vec<&V> = bl.iter().filter(|b| is_p(b) && has_style(b)).collect();
                if ps.len() < if slot { 1 } else { 2 } {
                    continue;
                }
                let b = ps[0];
                let k = face_of(b);
                let nfaces = faces.iter().find(|e| e.0 == k).map_or(0, |e| e.1.iter().filter(|q| **q != *pg).count());
                let t = b.text("text");
                if nfaces < 2 || gt(b, "list") || !outline_none_or_2(b) || gt(b, "in_cell") || gt(b, "in_diagram") || clen(&t) > 100 || strip(&t).contains('\n') {
                    continue;
                }
                let tp = top_of(b);
                let slot_hit = slot
                    && tp.map_or(false, |tp| {
                        tp <= 0.25 && slots.iter().find(|e| e.0 == k).map_or(0, |e| e.1.iter().filter(|(q, y)| *q != *pg && (y - tp).abs() <= 0.04).count()) >= 2
                    });
                if second && !slot_hit {
                    continue;
                }
                if ps[1..].iter().any(|z| gn(&sty(z), "size") >= or0(k.0)) && !slot_hit {
                    continue;
                }
                if ps.len() == 1 && !slot_hit {
                    continue;
                }
                make(b);
            }
            Ok(())
        };
        face_pass(false)?;
        if nsl < 3 {
            return Ok(());
        }
        for (pg, bl) in &pages {
            if bl.iter().any(|b| gt(b, "slide_title") || matches!(b.get("outline"), Some(V::Int(1)))) {
                continue;
            }
            let ps: Vec<&V> = bl.iter().filter(|b| is_p(b) && has_style(b) && !gt(b, "in_cell") && !blank(&b.text("text"))).collect();
            if ps.is_empty() || !short_ok(ps[0]) {
                continue;
            }
            let b = ps[0];
            let tp = top_of(b);
            let t = b.text("text");
            let ts = strip(&t);
            if let Some(tpv) = tp {
                if *pg == 1
                    && ps.len() == 1
                    && lone
                    && grand(b)
                    && gn(&sty(b), "size") >= self.deck_ref
                    && self.deck_ref > 0.0
                    && !sent.search(ts)?
                    && has_letter(&t)?
                    && tpv <= 0.7
                    && !bl.iter().any(|x| &*tt(x) == "table")
                {
                    make(b);
                    continue;
                }
            }
            if let Some(tpv) = tp {
                if tpv <= 0.7 && lone && grand(b) && ps.len() == 1 {
                    let others = bl.iter().any(|x| !x.ptr_eq(b) && !(is_p(x) && blank(&x.text("text"))) && !deco(x));
                    if !others && clen(ts) <= 60 && !sent.search(ts)? && rxp!(RX27).search(&t)? && !rxp!(r"@|https?:|www\.").search(&t)? {
                        make(b);
                        continue;
                    }
                }
            }
            let tpv = match tp {
                Some(x) if x <= 0.2 && !sent.search(ts)? && has_letter(&t)? => x,
                _ => continue,
            };
            let below = bl.iter().any(|x| {
                matches!(&*tt(x), "table" | "figure" | "chart") && x.get("bbox").map_or(false, |bb| bb.truthy() && (h - nth_num(&bb, 3)) / h >= tpv + 0.02)
            });
            if lone && ps.len() == 1 && below {
                make(b);
            }
        }
        if slot {
            face_pass(true)?;
        }
        if find {
            let mut slots: Vec<(Face, Vec<(i64, f64)>)> = vec![];
            for b in blocks {
                if gt(b, "slide_title") && has_style(b) {
                    if let Some(tp) = top_of(b) {
                        let k = face_of(b);
                        match slots.iter_mut().find(|e| e.0 == k) {
                            Some(e) => e.1.push((page_of(b), tp)),
                            None => slots.push((k, vec![(page_of(b), tp)])),
                        }
                    }
                }
            }
            let mut cand: Vec<(Face, f64, V)> = vec![];
            for (_, bl) in &pages {
                if bl.iter().any(|b| gt(b, "slide_title") || matches!(b.get("outline"), Some(V::Int(1)))) {
                    continue;
                }
                let ps: Vec<&V> = bl.iter().filter(|b| is_p(b) && has_style(b) && !gt(b, "in_cell") && !blank(&b.text("text"))).collect();
                if ps.is_empty() || !short_ok(ps[0]) {
                    continue;
                }
                let b = ps[0];
                let t = b.text("text");
                let tp = match top_of(b) {
                    Some(x) if x <= 0.18 && !sent.search(strip(&t))? && rxp!(RX27).search(&t)? => x,
                    _ => continue,
                };
                cand.push((face_of(b), tp, b.clone()));
            }
            for (k, tp, b) in &cand {
                let mates: Vec<&V> = cand.iter().filter(|(kk, t2, _)| kk == k && (t2 - tp).abs() <= 0.03).map(|c| &c.2).collect();
                let titled = slots.iter().find(|e| e.0 == *k).map_or(0, |e| e.1.iter().filter(|(_, y)| (y - tp).abs() <= 0.03).count());
                if mates.len() >= 3 && (mates.len() + titled) as f64 >= f64::max(4.0, 0.25 * nsl as f64) {
                    let mut set: Vec<String> = vec![];
                    for x in &mates {
                        let l = lower(&norm(&x.text("text")));
                        if !set.contains(&l) {
                            set.push(l);
                        }
                    }
                    if set.len() >= 2 || (self.f.slotsame && (mates.len() + titled) as f64 <= 0.6 * nsl as f64) {
                        b.set("_slotfind", V::Bool(true));
                    }
                }
            }
            for (_, _, b) in &cand {
                if gt(b, "_slotfind") {
                    make(b);
                }
            }
        }
        Ok(())
    }
}

fn s(x: &str) -> V {
    crate::val::s(x)
}

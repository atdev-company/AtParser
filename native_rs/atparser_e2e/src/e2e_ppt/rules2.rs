// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use super::px::*;
use super::rd::*;
use super::rules3::minl;
use super::rules1::*;
use super::ucat::is_glyph_cat;
use super::shapegrid::{join_heads, slide_table, SlideTab};
use crate::pptx::core::{order_opt, XyOpt, order, Item};
use crate::rxp;
use crate::util::*;
use crate::val::*;

type Bb = [f64; 4];

fn s(x: &str) -> V {
    crate::val::s(x)
}
fn mk_item(bb: Option<Bb>, kind: &'static str, bl: V) -> Item {
    Item { bb, kind, bl }
}
fn face2(b: &V) -> (i64, bool) {
    let st = sty(b);
    (round_i(gn(&st, "size")), gt(&st, "bold"))
}
fn list_marker(level: i64, marker: &str, own: bool) -> V {
    let mut d = vec![("level", V::Int(level)), ("ordered", V::Bool(false)), ("marker", s(marker)), ("explicit", V::Bool(true))];
    if own {
        d.push(("own", V::Bool(true)));
    }
    dict(d)
}

impl Rd {
    pub fn order_items(&self, items: Vec<Item>) -> R<Vec<Item>> {
        let opt = XyOpt { w: self.w * EMU, h: self.h * EMU, cardcols: self.f.cardcols, units: false, headcols: false };
        if let Some(u) = &self.units {
            return u.order(items);
        }
        order_opt(items, self.row_top, Some(&opt))
    }

    pub fn card_labels(&self, items: Vec<Item>, slide: i64) -> R<Vec<Item>> {
        if !self.f.cardlabel {
            return Ok(items);
        }
        let (ww, hh) = (self.emu_w(), self.emu_h());
        if slide == 1 && self.slides.len() >= 3 {
            return Ok(items);
        }
        let boxes: Vec<usize> = items.iter().enumerate().filter(|(_, it)| it.kind == "text" && it.bb.is_some() && it.bl.len() > 0).map(|(k, _)| k).collect();
        let icon_ok = self.f.clicon;
        let mut used: Vec<usize> = vec![];
        let mut pairs: Vec<(usize, usize)> = vec![];
        for &i in &boxes {
            let bl = &items[i].bl;
            if bl.len() != 1 || used.contains(&vid(bl)) {
                continue;
            }
            let b = list_get(bl, 0).unwrap();
            if !is_p(&b) || gt(&b, "list") || gt(&b, "slide_title") || gt(&b, "in_diagram") || gt(&b, "in_cell") || gt(&b, "outline") {
                continue;
            }
            let t = norm(&b.text("text"));
            let tn = clen(&t);
            let mut loose = false;
            if self.f.mathnotitle && rxp!(r"\$[^$]+\$").full(&t)? {
                continue;
            }
            let multi = strip(&b.text("text")).contains('\n');
            if !(minl(&t, self.f.boxtitles) <= tn && tn <= 45) || nsplit(&t) > 7 || multi || !has_letter(&t)? {
                if !(self.f.r6("labelq") && 3 <= tn && tn <= 80 && nsplit(&t) <= 12 && !multi && has_letter(&t)? && gt(&sty(&b), "bold")) {
                    continue;
                }
                loose = true;
            }
            if first_char(&t).map_or(false, islower_c) || rxp!(RX31).search(&t)? || rxp!(RX23).full(&t)? {
                continue;
            }
            if rxp!(r"[?？]\s*$").search(&t)? {
                if !(self.f.r6("labelq") && gt(&sty(&b), "bold") && nsplit(&t) <= 12) {
                    continue;
                }
                loose = true;
            }
            let [x, y, w, h] = items[i].bb.unwrap();
            if w < 0.1 * ww {
                continue;
            }
            let mut best: Option<(f64, usize)> = None;
            for &j in &boxes {
                if j == i {
                    continue;
                }
                let [x2, y2, _w2, _h2] = items[j].bb.unwrap();
                let gap = y2 - (y + h);
                if gap < -0.25 * h || gap > f64::max(h, 0.04 * hh) {
                    continue;
                }
                if (x2 - x).abs() > 0.02 * ww {
                    let ok = icon_ok
                        && -0.01 * ww <= x - x2
                        && x - x2 <= 0.1 * ww
                        && items.iter().enumerate().any(|(ik_i, ito)| {
                            ik_i != i
                                && ito.bb.map_or(false, |ib| {
                                    ib[0] + ib[2] <= x + 0.01 * ww
                                        && ib[0] >= x2 - 0.02 * ww
                                        && ib[0] + ib[2] >= x - 0.1 * ww
                                        && ib[1] < y + h
                                        && ib[1] + ib[3] > y
                                        && (ito.kind == "figure" || (ito.kind == "text" && ib[2] < 0.03 * ww))
                                })
                        });
                    if !ok {
                        continue;
                    }
                }
                if best.map_or(true, |bb| gap < bb.0) {
                    best = Some((gap, j));
                }
            }
            let (_, bj) = match best {
                Some(b) => b,
                None => continue,
            };
            if used.contains(&vid(&items[bj].bl)) {
                continue;
            }
            let n = list_get(&items[bj].bl, 0).unwrap();
            if !is_p(&n) || gt(&n, "slide_title") || gt(&n, "outline") || gt(&n, "in_diagram") {
                continue;
            }
            let (st, ns) = (sty(&b), sty(&n));
            if gt(&ns, "bold") || gn(&st, "size") < gn(&ns, "size") {
                continue;
            }
            if !(gt(&st, "bold") || gn(&st, "size") >= 1.15 * gn(&ns, "size")) {
                continue;
            }
            if loose && !(gt(&st, "bold") && gn(&st, "size") >= 1.5 * gn(&ns, "size") && 1.5 * gn(&ns, "size") > 0.0) {
                continue;
            }
            b.set("outline", V::Int(2));
            b.set("lead_label", V::Bool(true));
            used.push(vid(&items[bj].bl));
            pairs.push((i, bj));
        }
        let snapshot: Vec<(usize, usize)> = pairs.iter().filter(|x| used.contains(&vid(&items[x.0].bl))).cloned().collect();
        for x in snapshot {
            let b0 = list_get(&items[x.0].bl, 0).unwrap();
            b0.pop("outline");
            b0.pop("lead_label");
            let id3 = vid(&items[x.1].bl);
            if let Some(p) = used.iter().position(|u| *u == id3) {
                used.remove(p);
            }
            if let Some(p) = pairs.iter().position(|y| *y == x) {
                pairs.remove(p);
            }
        }
        if pairs.is_empty() {
            return Ok(items);
        }
        let drop: Vec<usize> = pairs.iter().map(|x| vid(&items[x.1].bl)).collect();
        let mut out: Vec<Item> = vec![];
        for (k, it) in items.iter().enumerate() {
            if drop.contains(&vid(&it.bl)) {
                continue;
            }
            if let Some(p) = pairs.iter().rev().find(|p| p.0 == k) {
                let [x, y, w, h] = it.bb.unwrap();
                let [x2, y2, w2, h2] = items[p.1].bb.unwrap();
                let (x0, y0) = (f64::min(x, x2), f64::min(y, y2));
                let mut all = it.bl.items();
                all.extend(items[p.1].bl.items());
                out.push(mk_item(Some([x0, y0, f64::max(x + w, x2 + w2) - x0, f64::max(y + h, y2 + h2) - y0]), "text", list(all)));
                continue;
            }
            out.push(it.clone());
        }
        if self.units.is_some() {
            return Ok(out);
        }
        self.order_items(out)
    }

    pub fn card_heads(&self, items: &[Item], slide: i64) -> R<()> {
        if !self.f.cardhead || self.conts.len() < 2 {
            return Ok(());
        }
        let (ww, hh) = (self.emu_w(), self.emu_h());
        if slide == 1 && self.slides.len() >= 3 {
            return Ok(());
        }
        let mut cards: Vec<Bb> = self.conts.iter().filter(|c| 0.12 * ww <= c[2] && c[2] <= 0.7 * ww && 0.08 * hh <= c[3] && c[3] <= 0.85 * hh).cloned().collect();
        cards.sort_by(|a, b| (-(a[2] * a[3])).partial_cmp(&(-(b[2] * b[3]))).unwrap());
        let mut done: Vec<usize> = vec![];
        let mut hits: Vec<V> = vec![];
        for c in cards {
            let (cx0, cy0, cx1, cy1) = (c[0], c[1], c[0] + c[2], c[1] + c[3]);
            let mut inside: Vec<&Item> = vec![];
            for it in items {
                let bb = match it.bb {
                    Some(b) if it.kind == "text" && it.bl.len() > 0 => b,
                    _ => continue,
                };
                let (mx, my) = (bb[0] + bb[2] / 2.0, bb[1] + bb[3] / 2.0);
                if cx0 <= mx && mx <= cx1 && cy0 <= my && my <= cy1 && bb[2] <= c[2] * 1.02 {
                    inside.push(it);
                }
            }
            if inside.len() < 3 || inside.iter().any(|it| done.contains(&vid(&it.bl))) {
                continue;
            }
            inside.sort_by(|a, b| {
                let (x, y) = (a.bb.unwrap(), b.bb.unwrap());
                x[1].partial_cmp(&y[1]).unwrap().then(x[0].partial_cmp(&y[0]).unwrap())
            });
            let top = inside[0];
            let tb = top.bb.unwrap();
            if inside[1].bb.unwrap()[1] < tb[1] + 0.5 * tb[3] || tb[1] > cy0 + 0.4 * c[3] {
                continue;
            }
            if top.bl.len() != 1 {
                continue;
            }
            let b = list_get(&top.bl, 0).unwrap();
            if !is_p(&b) || gt(&b, "list") || gt(&b, "slide_title") || gt(&b, "in_diagram") || gt(&b, "outline") || strip(&b.text("text")).contains('\n') {
                continue;
            }
            let t = norm(&b.text("text"));
            let tn = clen(&t);
            if !(minl(&t, self.f.boxtitles) <= tn && tn <= 45) || nsplit(&t) > 6 || !has_letter(&t)? || first_char(&t).map_or(false, islower_c) || rxp!(RX21).search(&t)? || rxp!(RX23).full(&t)? {
                continue;
            }
            let others: Vec<V> = inside[1..].iter().flat_map(|it| it.bl.items()).filter(|b2| is_p(b2)).collect();
            if others.is_empty() || others.iter().any(|o| gt(&sty(o), "bold")) {
                continue;
            }
            let st = sty(&b);
            let osz = others.iter().map(|o| gn(&sty(o), "size")).fold(f64::MIN, f64::max);
            if !(gn(&st, "size") >= 1.15 * osz || (gt(&st, "bold") && gn(&st, "size") >= osz)) {
                continue;
            }
            hits.push(b);
            for it in &inside {
                done.push(vid(&it.bl));
            }
        }
        if hits.len() < 2 {
            return Ok(());
        }
        for b in hits {
            b.set("outline", V::Int(2));
            b.set("lead_label", V::Bool(true));
        }
        Ok(())
    }

    pub fn card_groups(&self, items: &[Item], slide: i64) -> R<()> {
        if !self.card_groups1(items, slide, false)? && self.f.r6("cllong") {
            self.card_groups1(items, slide, true)?;
        }
        Ok(())
    }

    fn card_groups1(&self, items: &[Item], slide: i64, long_pass: bool) -> R<bool> {
        if !self.f.clgrp {
            return Ok(false);
        }
        if slide == 1 && self.slides.len() >= 3 {
            return Ok(false);
        }
        if !items.iter().any(|it| it.bl.items().iter().any(|b| gt(b, "slide_title"))) {
            return Ok(false);
        }
        let (ww, hh) = (self.emu_w(), self.emu_h());
        let boxes: Vec<&Item> = items.iter().filter(|it| it.kind == "text" && it.bb.is_some() && it.bl.len() > 0).collect();
        let mut cands: Vec<(Bb, V, String)> = vec![];
        for it in &boxes {
            if it.bl.len() != 1 {
                continue;
            }
            let bb = it.bb.unwrap();
            let b = list_get(&it.bl, 0).unwrap();
            if !is_p(&b) || gt(&b, "list") || gt(&b, "slide_title") || gt(&b, "in_diagram") || gt(&b, "in_cell") || gt(&b, "outline") || gt(&b, "lead_label") {
                continue;
            }
            let t = norm(&b.text("text"));
            let tn = clen(&t);
            let multi = strip(&b.text("text")).contains('\n');
            if !(minl(&t, self.f.boxtitles) <= tn && tn <= 45) || nsplit(&t) > 7 || multi || !has_letter(&t)? {
                if !(long_pass && 3 <= tn && tn <= 120 && nsplit(&t) <= 20 && !multi && has_letter(&t)?) {
                    continue;
                }
            }
            if first_char(&t).map_or(false, islower_c) || rxp!(RX21).search(&t)? || rxp!(RX23).full(&t)? || t.contains(':') {
                continue;
            }
            if bb[2] < 0.05 * ww || bb[1] > 0.7 * hh {
                continue;
            }
            cands.push((bb, b, t));
        }
        if cands.len() < 2 {
            return Ok(false);
        }
        let mut gov: Vec<Vec<Vec<V>>> = vec![vec![]; cands.len()];
        let mut par_row = false;
        if self.f.r6("clshort") {
            for c in &cands {
                let n = cands.iter().filter(|c2| (c2.0[1] - c.0[1]).abs() <= 0.02 * hh && face2(&c2.1) == face2(&c.1)).count();
                if n >= 3 {
                    par_row = true;
                }
            }
        }
        for it2 in &boxes {
            let bb2 = it2.bb.unwrap();
            let bl2 = it2.bl.items();
            if cands.iter().any(|c| bl2[0].ptr_eq(&c.1)) && bl2.len() == 1 {
                continue;
            }
            let ps: Vec<V> = bl2.iter().filter(|z| is_p(z)).cloned().collect();
            let txt2 = strip(&ps.iter().map(|z| z.text("text").to_string()).collect::<Vec<_>>().join(" ")).to_string();
            let nbold: usize = ps.iter().filter(|z| gt(&sty(z), "bold")).map(|z| clen(&z.text("text"))).sum();
            if nbold * 2 > clen(&txt2) {
                continue;
            }
            if clen(&txt2) < 40 || nsplit(&txt2) < 6 {
                let mut okc = 0;
                if self.f.r6("clshort") && par_row && clen(&txt2) >= 15 {
                    for w_ in txt2.split(is_space).filter(|x| !x.is_empty()) {
                        if rxp!(r"\W*[^\W\d_]{2,}\W*").full(w_)? {
                            okc += 1;
                        }
                    }
                }
                if !(self.f.r6("clshort") && par_row && clen(&txt2) >= 15 && okc >= 3) {
                    continue;
                }
            }
            let cx = bb2[0] + bb2[2] / 2.0;
            let mut best: Option<((i64, f64), usize)> = None;
            for (ci, (bb, _, _)) in cands.iter().enumerate() {
                if bb[1] + bb[3] > bb2[1] + 0.5 * bb[3] || bb2[1] - (bb[1] + bb[3]) > 0.6 * hh {
                    continue;
                }
                let d = (bb[0] + bb[2] / 2.0 - cx).abs();
                let ov = f64::min(bb[0] + bb[2], bb2[0] + bb2[2]) - f64::max(bb[0], bb2[0]);
                if d > 0.3 * ww || ov < 0.2 * f64::min(bb[2], bb2[2]) {
                    continue;
                }
                let key = (round_i((bb2[1] - (bb[1] + bb[3])) / (0.02 * hh)), d);
                if best.map_or(true, |b| key.0 < (b.0).0 || (key.0 == (b.0).0 && key.1 < (b.0).1)) {
                    best = Some((key, ci));
                }
            }
            if let Some((_, ci)) = best {
                if bb2[1] <= 0.85 * hh {
                    gov[ci].push(ps);
                }
            }
        }
        let mut good: Vec<usize> = vec![];
        for (ci, (_, b, t)) in cands.iter().enumerate() {
            let g = &gov[ci];
            if g.is_empty() {
                continue;
            }
            let gs: Vec<V> = g.iter().flat_map(|ps| ps.iter().map(|z| sty(z))).collect();
            let st = sty(b);
            if gs.is_empty() {
                return bail_py("max() of empty");
            }
            let gmax = gs.iter().map(|x| gn(x, "size")).fold(f64::MIN, f64::max);
            let allup = {
                let mut all = true;
                for ps in g {
                    for z in ps {
                        if !isupper(&norm(&z.text("text"))) {
                            all = false;
                        }
                    }
                }
                all
            };
            let caps = isupper(t) && rxp!(RX22).count(t)? >= 3 && !allup;
            if gs.iter().any(|x| gt(x, "bold")) && !gt(&st, "bold") {
                continue;
            }
            if !(gt(&st, "bold") || caps || gn(&st, "size") >= 1.15 * gmax) {
                continue;
            }
            if gn(&st, "size") < 0.7 * gmax {
                continue;
            }
            good.push(ci);
        }
        if good.len() < 2 {
            return Ok(false);
        }
        let f0 = face2(&cands[good[0]].1);
        if good.iter().any(|g| face2(&cands[*g].1) != f0) {
            return Ok(false);
        }
        if long_pass {
            let g2: Vec<usize> = good.iter().cloned().filter(|x| good.iter().filter(|y| (cands[**y].0[1] - cands[*x].0[1]).abs() <= 0.03 * hh).count() >= 2).collect();
            good = g2;
            if good.len() < 2 {
                return Ok(false);
            }
        }
        for g in good {
            let b = &cands[g].1;
            b.set("outline", V::Int(2));
            b.set("lead_label", V::Bool(true));
        }
        Ok(true)
    }

    pub fn step_nums(&self, items: &[Item], slide: i64) -> R<()> {
        if !self.f.stepnum {
            return Ok(());
        }
        if slide == 1 && self.slides.len() >= 3 {
            return Ok(());
        }
        if items.iter().any(|it| it.kind == "table") {
            return Ok(());
        }
        let (ww, hh) = (self.emu_w(), self.emu_h());
        let boxes: Vec<&Item> = items.iter().filter(|it| it.kind == "text" && it.bb.is_some() && it.bl.len() > 0).collect();
        let mut nums: Vec<(i64, &Item, V, String)> = vec![];
        let mut heads: Vec<(&Item, V, String)> = vec![];
        let mut other: Vec<&Item> = vec![];
        for it in &boxes {
            let bb = it.bb.unwrap();
            let bl = it.bl.items();
            let b0 = &bl[0];
            if is_p(b0) && !gt(b0, "list") && (!gt(b0, "slide_title") || gt(b0, "implicit_title")) && !gt(b0, "in_diagram") && !gt(b0, "in_cell") {
                let t = norm(&b0.text("text"));
                if bl.len() == 1 && rxp!(r"0?[1-9]|1[0-2]").full(&t)? && bb[2] <= 0.2 * ww && bb[1] <= 0.7 * hh {
                    nums.push((t.parse::<i64>().unwrap_or(0), it, b0.clone(), t));
                    continue;
                }
                let st = sty(b0);
                let tn = clen(&t);
                if 3 <= tn && tn <= 60 && nsplit(&t) <= 8 && !strip(&b0.text("text")).contains('\n') && has_letter(&t)? && !rxp!(RX26).search(&t)? && !matches!(b0.get("outline"), Some(V::Int(1)))
                    && (gt(&st, "bold") || gt(b0, "lead_label"))
                    && bl[1..].iter().all(|z| is_p(z))
                {
                    heads.push((it, b0.clone(), t));
                    continue;
                }
            }
            other.push(it);
        }
        if nums.len() < 2 {
            return Ok(());
        }
        let mut order_: Option<Vec<usize>> = None;
        for kf in 0..2 {
            let mut o: Vec<usize> = (0..nums.len()).collect();
            o.sort_by(|a, b| {
                let (x, y) = (nums[*a].1.bb.unwrap(), nums[*b].1.bb.unwrap());
                if kf == 0 {
                    x[0].partial_cmp(&y[0]).unwrap().then(x[1].partial_cmp(&y[1]).unwrap())
                } else {
                    x[1].partial_cmp(&y[1]).unwrap().then(x[0].partial_cmp(&y[0]).unwrap())
                }
            });
            if o.iter().enumerate().all(|(i, k)| nums[*k].0 == (i + 1) as i64) {
                order_ = Some(o);
                break;
            }
        }
        let order_ = match order_ {
            Some(o) => o,
            None => return Ok(()),
        };
        let mut used: Vec<usize> = vec![];
        let mut pairs: Vec<(usize, usize)> = vec![];
        for ni in order_ {
            let nbb = nums[ni].1.bb.unwrap();
            let mut best: Option<(f64, usize)> = None;
            for (hi, (hit, hb, _)) in heads.iter().enumerate() {
                if used.contains(&vid(hb)) {
                    continue;
                }
                let hbb = hit.bb.unwrap();
                let (ncx, hcx) = (nbb[0] + nbb[2] / 2.0, hbb[0] + hbb[2] / 2.0);
                let dy = hbb[1] - (nbb[1] + nbb[3]);
                let below = -0.1 * nbb[3] <= dy
                    && dy <= 0.12 * hh
                    && (ncx - hcx).abs() <= 0.6 * f64::max(nbb[2], hbb[2])
                    && f64::min(nbb[0] + nbb[2], hbb[0] + hbb[2]) - f64::max(nbb[0], hbb[0]) > 0.0;
                let dx = hbb[0] - (nbb[0] + nbb[2]);
                let left = 0.0 <= dx && dx <= 0.08 * ww && ((nbb[1] + nbb[3] / 2.0) - (hbb[1] + hbb[3] / 2.0)).abs() <= 0.5 * f64::max(nbb[3], hbb[3]);
                if !(below || left) {
                    continue;
                }
                let d = (hbb[1] - (nbb[1] + nbb[3])).abs() + (ncx - hcx).abs();
                if best.map_or(true, |b| d < b.0) {
                    best = Some((d, hi));
                }
            }
            match best {
                None => return Ok(()),
                Some((_, hi)) => {
                    used.push(vid(&heads[hi].1));
                    pairs.push((ni, hi));
                }
            }
        }
        for (_, hi) in &pairs {
            let hit = heads[*hi].0;
            let hbb = hit.bb.unwrap();
            let hl = hit.bl.items();
            if hl.len() >= 2 && hl[1..].iter().map(|z| clen(&z.text("text"))).sum::<usize>() >= 8 {
                continue;
            }
            let mut found = false;
            for o in &other {
                let ob = o.bb.unwrap();
                if ob[1] >= hbb[1] + 0.5 * hbb[3]
                    && ob[1] - (hbb[1] + hbb[3]) <= 0.5 * hh
                    && f64::min(ob[0] + ob[2], hbb[0] + hbb[2]) - f64::max(ob[0], hbb[0]) > 0.3 * f64::min(ob[2], hbb[2])
                    && o.bl.items().iter().any(|z| is_p(z) && clen(&norm(&z.text("text"))) >= 8)
                {
                    found = true;
                    break;
                }
            }
            if !found {
                return Ok(());
            }
        }
        for (ni, hi) in pairs {
            let (_, nit, nb, nt) = (&nums[ni].0, nums[ni].1, &nums[ni].2, &nums[ni].3);
            let (_, hb, ht) = (heads[hi].0, &heads[hi].1, &heads[hi].2);
            hb.set("text", s(&format!("{} {}", nt, ht)));
            hb.set("outline", V::Int(2));
            hb.set("lead_label", V::Bool(true));
            list_clear(&nit.bl);
            nb.pop("slide_title");
            nb.pop("implicit_title");
        }
        Ok(())
    }

    pub fn card_rowcol(&self, items: &[Item], slide: i64) -> R<()> {
        let (c1, c2) = (self.f.clrow, self.f.clcol);
        if !(c1 || c2) {
            return Ok(());
        }
        if slide == 1 && self.slides.len() >= 3 {
            return Ok(());
        }
        let (ww, hh) = (self.emu_w(), self.emu_h());
        let boxes: Vec<(usize, &Item)> = items.iter().enumerate().filter(|(_, it)| it.kind == "text" && it.bb.is_some() && it.bl.len() > 0).collect();
        let mut cands: Vec<(usize, Bb, V, String, (i64, bool, bool))> = vec![];
        for (ii, it) in &boxes {
            if it.bl.len() != 1 {
                continue;
            }
            let bb = it.bb.unwrap();
            let b = list_get(&it.bl, 0).unwrap();
            if !is_p(&b) || gt(&b, "list") || gt(&b, "slide_title") || gt(&b, "in_diagram") || gt(&b, "in_cell") || gt(&b, "outline") || gt(&b, "lead_label") {
                continue;
            }
            let t = norm(&b.text("text"));
            let tn = clen(&t);
            if !(minl(&t, self.f.boxtitles) <= tn && tn <= 45) || nsplit(&t) > 7 || strip(&b.text("text")).contains('\n') || !has_letter(&t)? {
                continue;
            }
            if first_char(&t).map_or(false, islower_c) || rxp!(RX21).search(&t)? || rxp!(RX23).full(&t)? || t.contains(':') || rxp!(r"(\d+|[a-zA-Z]|[ivxIVX]+)[.)]\s").is_match(&t)? {
                continue;
            }
            let st = sty(&b);
            let caps = isupper(&t) && rxp!(RX22).count(&t)? >= 5;
            if !(gt(&st, "bold") || caps) {
                continue;
            }
            if bb[2] < 0.04 * ww || bb[2] > 0.5 * ww {
                continue;
            }
            cands.push((*ii, bb, b.clone(), t, (round_i(gn(&st, "size")), gt(&st, "bold"), caps)));
        }
        if cands.len() < 3 {
            return Ok(());
        }
        let cid: Vec<usize> = cands.iter().map(|c| vid(&c.2)).collect();
        let content = |bl2: &V| !(bl2.len() == 1 && cid.contains(&vid(&list_get(bl2, 0).unwrap())));
        let mut hits: Vec<usize> = vec![];
        let mut faces: Vec<(i64, bool, bool)> = vec![];
        for c in &cands {
            if !faces.contains(&c.4) {
                faces.push(c.4);
            }
        }
        for fc in faces {
            let grp: Vec<usize> = (0..cands.len()).filter(|i| cands[*i].4 == fc).collect();
            if grp.len() < 3 {
                continue;
            }
            if c1 {
                let mut g = grp.clone();
                g.sort_by(|a, b| cands[*a].1[1].partial_cmp(&cands[*b].1[1]).unwrap());
                let mut rows: Vec<Vec<usize>> = vec![];
                let mut cur = vec![g[0]];
                for &c in &g[1..] {
                    if (cands[c].1[1] - cands[cur[0]].1[1]).abs() <= 0.015 * hh {
                        cur.push(c);
                    } else {
                        rows.push(cur);
                        cur = vec![c];
                    }
                }
                rows.push(cur);
                for mut row in rows {
                    if row.len() < 3 {
                        continue;
                    }
                    row.sort_by(|a, b| cands[*a].1[0].partial_cmp(&cands[*b].1[0]).unwrap());
                    if (0..row.len() - 1).any(|i| cands[row[i]].1[0] + cands[row[i]].1[2] > cands[row[i + 1]].1[0]) {
                        continue;
                    }
                    let cx: Vec<f64> = row.iter().map(|c| cands[*c].1[0] + cands[*c].1[2] / 2.0).collect();
                    let mut cuts = vec![-1e18];
                    for i in 0..cx.len() - 1 {
                        cuts.push((cx[i] + cx[i + 1]) / 2.0);
                    }
                    cuts.push(1e18);
                    let mut ok = 0;
                    for (i, &c) in row.iter().enumerate() {
                        let bb = cands[c].1;
                        let mut near: Option<(f64, &'static str)> = None;
                        for (ii2, it2) in items.iter().enumerate() {
                            let bb2 = match it2.bb {
                                Some(b) => b,
                                None => continue,
                            };
                            if ii2 == cands[c].0 || (it2.kind == "text" && !content(&it2.bl)) {
                                continue;
                            }
                            let m = bb2[0] + bb2[2] / 2.0;
                            let dy = bb2[1] - (bb[1] + bb[3]);
                            if cuts[i] <= m && m < cuts[i + 1] && 0.0 <= dy && dy <= 0.3 * hh && bb2[1] > bb[1] + 0.5 * bb[3] {
                                if near.map_or(true, |n| bb2[1] < n.0) {
                                    near = Some((bb2[1], it2.kind));
                                }
                            }
                        }
                        if near.map_or(false, |n| n.1 == "text") {
                            ok += 1;
                        }
                    }
                    if ok == row.len() {
                        hits.extend(row.iter());
                    }
                }
            }
            if c2 {
                let mut g = grp.clone();
                g.sort_by(|a, b| cands[*a].1[1].partial_cmp(&cands[*b].1[1]).unwrap());
                let mut cols: Vec<Vec<usize>> = vec![];
                for c in g {
                    let mut placed = false;
                    for col in cols.iter_mut() {
                        if (cands[col[0]].1[0] - cands[c].1[0]).abs() <= 0.03 * ww {
                            col.push(c);
                            placed = true;
                            break;
                        }
                    }
                    if !placed {
                        cols.push(vec![c]);
                    }
                }
                for col in cols {
                    if col.len() < 3 {
                        continue;
                    }
                    if (0..col.len() - 1).any(|i| cands[col[i]].1[1] + cands[col[i]].1[3] > cands[col[i + 1]].1[1] + 0.3 * cands[col[i]].1[3]) {
                        continue;
                    }
                    let mut ok = 0;
                    for &c in &col {
                        let bb = cands[c].1;
                        for (ii2, it2) in &boxes {
                            if *ii2 == cands[c].0 || !content(&it2.bl) {
                                continue;
                            }
                            let bb2 = it2.bb.unwrap();
                            let my = bb2[1] + bb2[3] / 2.0;
                            let dx = bb2[0] - (bb[0] + bb[2]);
                            if bb[1] - 0.3 * bb[3] <= my && my <= bb[1] + 1.3 * bb[3] && 0.0 <= dx && dx <= 0.3 * ww {
                                ok += 1;
                                break;
                            }
                        }
                    }
                    if ok == col.len() {
                        hits.extend(col.iter());
                    }
                }
            }
        }
        let mut seen: Vec<usize> = vec![];
        for h in hits {
            let b = &cands[h].2;
            if seen.contains(&vid(b)) {
                continue;
            }
            seen.push(vid(b));
            b.set("outline", V::Int(2));
            b.set("lead_label", V::Bool(true));
        }
        Ok(())
    }

    pub fn glyph_bullets(&self, items: Vec<Item>) -> R<Vec<Item>> {
        let (ww, hh) = (self.emu_w(), self.emu_h());
        let glyph = |it: &Item| -> Option<String> {
            let bb = it.bb?;
            let _ = bb;
            if it.kind != "text" || it.bl.len() != 1 {
                return None;
            }
            let b = list_get(&it.bl, 0)?;
            if &*tt(&b) != "p" || gt(&b, "list") || gt(&b, "slide_title") || gt(&b, "outline") {
                return None;
            }
            let t = strip(&b.text("text")).to_string();
            let n = clen(&t);
            if !(1 <= n && n <= 2) || t.chars().any(|c| "\u{203b}*#@%&\"'\u{201c}\u{201d}\u{2018}\u{2019}()[]{}<>\u{300c}\u{300d}".contains(c)) {
                return None;
            }
            if t.chars().all(is_glyph_cat) {
                return Some(t);
            }
            None
        };
        let gl: Vec<(usize, String)> = items.iter().enumerate().filter_map(|(k, it)| glyph(it).map(|g| (k, g))).collect();
        if gl.len() < 2 {
            return Ok(items);
        }
        let mut hits: Vec<(usize, String, usize)> = vec![];
        let mut taken: Vec<usize> = vec![];
        for (k, g) in &gl {
            let bb = items[*k].bb.unwrap();
            let (gr, gc) = (bb[0] + bb[2], bb[1] + bb[3] / 2.0);
            let mut best: Option<(f64, usize)> = None;
            for (ti, t_) in items.iter().enumerate() {
                let tb = match t_.bb {
                    Some(b) if t_.kind == "text" => b,
                    _ => continue,
                };
                if ti == *k || taken.contains(&ti) || gl.iter().any(|x| x.0 == ti) {
                    continue;
                }
                if t_.bl.items().iter().any(|b| &*tt(b) != "p" || gt(b, "list") || gt(b, "slide_title") || gt(b, "outline") || gt(b, "in_diagram") || gt(b, "in_cell")) || t_.bl.len() > 3 {
                    continue;
                }
                let gap = tb[0] - gr;
                if gap < -0.02 * ww || gap > 0.05 * ww {
                    continue;
                }
                if !(tb[1] - 0.02 * hh <= gc && gc <= tb[1] + f64::max(0.5 * tb[3], 0.04 * hh)) {
                    continue;
                }
                if best.map_or(true, |b| gap.abs() < b.0) {
                    best = Some((gap.abs(), ti));
                }
            }
            if let Some((_, ti)) = best {
                taken.push(ti);
                hits.push((*k, g.clone(), ti));
            }
        }
        let mut by: Vec<(String, Vec<usize>)> = vec![];
        for (i, h) in hits.iter().enumerate() {
            match by.iter_mut().find(|e| e.0 == h.1) {
                Some(e) => e.1.push(i),
                None => by.push((h.1.clone(), vec![i])),
            }
        }
        let mut ok: Vec<usize> = vec![];
        for (_, hs) in &by {
            if hs.len() >= 2 {
                ok.extend(hs.iter());
            }
        }
        if ok.is_empty() {
            return Ok(items);
        }
        let mut drop: Vec<usize> = vec![];
        for hi in ok {
            let (git, g, ti) = (&hits[hi].0, &hits[hi].1, &hits[hi].2);
            let bl = &items[*ti].bl;
            let b0 = list_get(bl, 0).unwrap();
            if bl.len() > 1 {
                let txt: Vec<String> = bl.items().iter().map(|b| norm(&b.text("text"))).collect();
                b0.set("text", s(&txt.join(" ")));
                list_del_from(bl, 1);
            }
            let m: String = g.chars().next().map(|c| c.to_string()).unwrap_or_default();
            b0.set("list", list_marker(0, &m, true));
            drop.push(vid(&items[*git].bl));
        }
        Ok(items.into_iter().filter(|it| !drop.contains(&vid(&it.bl))).collect())
    }

    pub fn stack_lists(&self, items: &[Item]) -> R<()> {
        let (ww, hh) = (self.emu_w(), self.emu_h());
        let mut cand: Vec<(V, Bb)> = vec![];
        for it in items {
            let bb = match it.bb {
                Some(b) if it.kind == "text" && it.bl.len() == 1 => b,
                _ => continue,
            };
            let b = list_get(&it.bl, 0).unwrap();
            if !is_p(&b) {
                continue;
            }
            if gt(&b, "list") || gt(&b, "slide_title") || gt(&b, "outline") || gt(&b, "in_diagram") || gt(&b, "in_cell") || gt(&b, "lead_label") || !has_style(&b) {
                continue;
            }
            let t = norm(&b.text("text"));
            let tn = clen(&t);
            if !(3 <= tn && tn <= 50) || nsplit(&t) > 8 || strip(&b.text("text")).contains('\n') || !has_letter(&t)? {
                continue;
            }
            if rxp!(r"[.。!?？,，;；:：]\s*$").search(&t)? || rxp!(r"[\d\s.,%:/()~-]+").full(&t)? {
                continue;
            }
            if bb[3] > 0.08 * hh || bb[2] < 0.04 * ww || bb[1] > 0.9 * hh {
                continue;
            }
            if !items.iter().any(|o| {
                o.kind == "figure"
                    && o.bb.map_or(false, |ib| {
                        ib[2] <= 0.035 * ww
                            && ib[3] <= 0.06 * hh
                            && -0.01 * ww <= bb[0] - (ib[0] + ib[2])
                            && bb[0] - (ib[0] + ib[2]) <= 0.04 * ww
                            && bb[1] - 0.5 * ib[3] <= ib[1] + ib[3] / 2.0
                            && ib[1] + ib[3] / 2.0 <= bb[1] + bb[3] + 0.5 * ib[3]
                    })
            }) {
                continue;
            }
            cand.push((b, bb));
        }
        let mut groups: Vec<((i64, i64, bool), Vec<usize>)> = vec![];
        for (i, (b, bb)) in cand.iter().enumerate() {
            let st = sty(b);
            let key = (round_i(bb[0] / (0.01 * ww)), round_i(gn(&st, "size")), gt(&st, "bold"));
            match groups.iter_mut().find(|e| e.0 == key) {
                Some(e) => e.1.push(i),
                None => groups.push((key, vec![i])),
            }
        }
        let mut keys: Vec<(i64, i64, bool)> = groups.iter().map(|g| g.0).collect();
        keys.sort();
        let mut merged: Vec<((i64, i64, bool), Vec<usize>)> = vec![];
        for k in keys {
            let gk = &groups.iter().find(|g| g.0 == k).unwrap().1;
            let mut placed = false;
            for k2 in [k, (k.0 - 1, k.1, k.2)] {
                if let Some(e) = merged.iter_mut().find(|e| e.0 == k2) {
                    e.1.extend(gk.iter());
                    placed = true;
                    break;
                }
            }
            if !placed {
                merged.push((k, gk.clone()));
            }
        }
        for (_, mut g) in merged {
            g.sort_by(|a, b| cand[*a].1[1].partial_cmp(&cand[*b].1[1]).unwrap());
            let mut run = vec![g[0]];
            let mut runs: Vec<Vec<usize>> = vec![];
            for &x in &g[1..] {
                let pr = cand[*run.last().unwrap()].1;
                let xb = cand[x].1;
                let ratio_ok = run.len() < 2 || {
                    let r2 = cand[run[run.len() - 2]].1;
                    let q = (xb[1] - pr[1]) / f64::max(1.0, pr[1] - r2[1]);
                    0.7 <= q && q <= 1.43
                };
                if xb[1] >= pr[1] + 0.8 * pr[3] && xb[1] - pr[1] <= 3.0 * f64::max(pr[3], xb[3]) + 0.02 * hh && ratio_ok {
                    run.push(x);
                } else {
                    runs.push(run);
                    run = vec![x];
                }
            }
            runs.push(run);
            for run in runs {
                if run.len() >= 3 && !run.iter().any(|x| cand[*x].0.has("slide_title")) {
                    for x in run {
                        cand[x].0.set("list", list_marker(0, "-", true));
                    }
                }
            }
        }
        Ok(())
    }

    fn repeat_header(a: &V, b: &V) -> R<bool> {
        let row0 = |t: &V| -> Vec<String> {
            let rows = t.get("rows");
            let r0 = match rows {
                Some(r) if r.truthy() => list_get(&r, 0).unwrap_or_else(|| list(vec![])),
                _ => list(vec![]),
            };
            r0.items()
                .iter()
                .map(|c| {
                    let kids = c.get("kids").map(|k| k.items()).unwrap_or_default();
                    let txt: Vec<String> = kids.iter().filter(|k| &*tt(k) == "p").map(|k| k.text("text").to_string()).collect();
                    strip_nonletters(&lower(&txt.join(" ")))
                })
                .collect()
        };
        let (ra, rb) = (row0(a), row0(b));
        let nb: Vec<&String> = rb.iter().filter(|x| !x.is_empty()).collect();
        if nb.len() < 3 || ra.len() != rb.len() {
            return Ok(false);
        }
        let same = ra.iter().zip(rb.iter()).filter(|(x, y)| !y.is_empty() && x == y).count();
        Ok(same as f64 >= 0.6 * nb.len() as f64)
    }

    fn stack_tables(&self, items: Vec<Item>) -> R<Vec<Item>> {
        let tol = 0.01 * self.emu_w();
        let hh = self.emu_h();
        let mut out: Vec<Item> = vec![];
        for it in items {
            let prev = out.last().cloned();
            if let (Some(bb), Some(prev)) = (it.bb, prev) {
                if let (true, Some(pb)) = (it.kind == "table" && prev.kind == "table", prev.bb) {
                    let (a, c) = (list_get(&prev.bl, 0), list_get(&it.bl, 0));
                    if let (Some(a), Some(c)) = (a, c) {
                        if &*c.text("kind") == "native" && &*a.text("kind") == "native" {
                            let (nc1, nc2) = (c.get("ncols"), a.get("ncols"));
                            let same_nc = match (&nc1, &nc2) {
                                (Some(V::Int(x)), Some(V::Int(y))) => x == y,
                                _ => bail_py("ncols")?,
                            };
                            if same_nc && (bb[0] - pb[0]).abs() <= tol && (bb[2] - pb[2]).abs() <= tol && -0.5 * pb[3] <= bb[1] - (pb[1] + pb[3]) && bb[1] - (pb[1] + pb[3]) <= 0.02 * hh {
                                if self.f.r6("stackhdr") && Self::repeat_header(&a, &c)? {
                                    out.push(it);
                                    continue;
                                }
                                let arows = a.get("rows").unwrap_or_else(|| list(vec![]));
                                let n0 = arows.len() as i64;
                                let mut rows = arows.items();
                                for rw in c.get("rows").map(|r| r.items()).unwrap_or_default() {
                                    let nr: Vec<V> = rw
                                        .items()
                                        .iter()
                                        .map(|cell| {
                                            let r = match cell.get("r") {
                                                Some(V::Int(i)) => i,
                                                _ => 0,
                                            };
                                            cell.with(vec![("r", V::Int(r + n0))])
                                        })
                                        .collect();
                                    rows.push(list(nr));
                                }
                                let m = a.with(vec![("rows", list(rows))]);
                                let n = out.len();
                                out[n - 1] = mk_item(Some([pb[0], pb[1], pb[2], bb[1] + bb[3] - pb[1]]), "table", list(vec![m]));
                                continue;
                            }
                        }
                    }
                }
            }
            out.push(it);
        }
        Ok(out)
    }

    pub fn grid_tables(&self, mut items: Vec<Item>) -> R<Vec<Item>> {
        if self.f.tablestack {
            items = self.stack_tables(items)?;
        }
        if self.f.slidegrid2 {
            return self.slide_grids(items);
        }
        let tol = 0.05 * self.emu_w();
        let mut cells: Vec<Vec<usize>> = vec![];
        let mut res = grid_try(&items, tol, 90, &mut cells)?;
        if res.is_none() && self.f.gridlong {
            res = grid_try(&items, tol, 400, &mut cells)?;
        }
        let (tab, used, bb) = match res {
            Some(r) => r,
            None => return Ok(items),
        };
        if self.f.gridvis {
            let inf: Vec<Option<V>> = cells.iter().flat_map(|r| r.iter()).map(|k| self.shp(&items[*k].bl)).collect();
            if inf.iter().any(|i| i.as_ref().map_or(false, |i| !(gt(i, "fill") || gt(i, "line")))) {
                let grp: Vec<Item> = cells.iter().flat_map(|r| r.iter()).map(|k| items[*k].clone()).collect();
                let mut new: Vec<Item> = vec![];
                let mut put = false;
                for it in &items {
                    if used.contains(&vid(&it.bl)) {
                        if !put {
                            new.push(mk_item(Some(bb), "grp", list(vec![])));
                            put = true;
                        }
                        continue;
                    }
                    new.push(it.clone());
                }
                let mut out = vec![];
                for it in self.order_items(new)? {
                    if it.kind == "grp" {
                        out.extend(grp.iter().cloned());
                    } else {
                        out.push(it);
                    }
                }
                return Ok(out);
            }
        }
        let mut new: Vec<Item> = vec![];
        let mut put = false;
        for it in &items {
            if used.contains(&vid(&it.bl)) {
                if !put {
                    new.push(mk_item(Some(bb), "table", list(vec![tab.clone()])));
                    put = true;
                }
                continue;
            }
            new.push(it.clone());
        }
        self.order_items(new)
    }
}

impl Rd {
    fn slide_grids(&self, mut items: Vec<Item>) -> R<Vec<Item>> {
        let mut made: Vec<V> = vec![];
        for _ in 0..8 {
            let info = |bl: &V| self.shp(bl);
            let res = slide_table(&items, &self.empties, self.emu_w(), self.f.gridlong, self.f.slidetile, if self.f.gridvis { Some(&info) } else { None })?;
            let (tab, used, bb, groups) = match res {
                None => break,
                Some(SlideTab::Table(t, u, bb)) => (Some(t), u, bb, None),
                Some(SlideTab::Cards(g, u, bb)) => (None, u, bb, Some(g)),
            };
            if let Some(t) = &tab {
                made.push(t.clone());
            }
            let mut new: Vec<Item> = vec![];
            let mut put = false;
            for it in &items {
                if used.contains(&vid(&it.bl)) {
                    if !put {
                        new.push(match &tab {
                            Some(t) => mk_item(Some(bb), "table", list(vec![t.clone()])),
                            None => mk_item(Some(bb), "grp", list(vec![])),
                        });
                        put = true;
                    }
                    continue;
                }
                new.push(it.clone());
            }
            items = self.order_items(new)?;
            if let Some(groups) = groups {
                let mut out = vec![];
                for it in items {
                    if it.kind == "grp" {
                        out.extend(groups.iter().flatten().cloned());
                    } else {
                        out.push(it);
                    }
                }
                return Ok(out);
            }
        }
        if made.len() > 1 {
            join_heads(items, self.emu_w(), &made, 0)
        } else {
            Ok(items)
        }
    }
}

pub fn bail_py<T>(m: &str) -> R<T> {
    Err(Bail(format!("python exception: {}", m)))
}

fn strip_nonletters(s: &str) -> String {
    s.chars().filter(|c| isalnum_c(*c) && !crate::pyuni::re_digit(c) && *c != '_').collect()
}

pub(crate) type GridRes = (V, Vec<usize>, Bb);
pub(crate) fn grid_try(items: &[Item], tol: f64, maxlen: usize, cells: &mut Vec<Vec<usize>>) -> R<Option<GridRes>> {
    let ok = |it: &Item| -> bool {
        let bb = match it.bb {
            Some(b) => b,
            None => return false,
        };
        if bb[2] <= 0.0 || bb[3] <= 0.0 {
            return false;
        }
        if it.kind != "text" || it.bl.len() == 0 || it.bl.len() > 3 {
            return false;
        }
        let bl = it.bl.items();
        bl.iter().all(|b| match b.get("t") {
            None => true,
            Some(V::Str(t)) => &*t == "p",
            _ => false,
        }) && bl.iter().map(|b| clen(&b.text("text"))).sum::<usize>() <= maxlen
            && (maxlen > 90 || !bl.iter().any(|b| gt(b, "list")))
    };
    let mut cand: Vec<usize> = (0..items.len()).filter(|k| ok(&items[*k])).collect();
    if cand.len() < 6 {
        return Ok(None);
    }
    cand.sort_by(|a, b| {
        let (x, y) = (items[*a].bb.unwrap(), items[*b].bb.unwrap());
        x[1].partial_cmp(&y[1]).unwrap().then(x[0].partial_cmp(&y[0]).unwrap())
    });
    let mut rows: Vec<Vec<usize>> = vec![];
    for it in cand {
        let ib = items[it].bb.unwrap();
        let mut placed = false;
        for r in rows.iter_mut() {
            let rb = items[r[0]].bb.unwrap();
            if (ib[1] - rb[1]).abs() <= 0.35 * f64::min(ib[3], rb[3]) {
                r.push(it);
                placed = true;
                break;
            }
        }
        if !placed {
            rows.push(vec![it]);
        }
    }
    for r in rows.iter_mut() {
        r.sort_by(|a, b| items[*a].bb.unwrap()[0].partial_cmp(&items[*b].bb.unwrap()[0]).unwrap());
    }
    let bbx = |k: usize| items[k].bb.unwrap();
    let mut best: Option<Vec<Vec<usize>>> = None;
    let mut i = 0;
    while i < rows.len() {
        let n = rows[i].len();
        let mut j = i;
        while j + 1 < rows.len() && rows[j + 1].len() == n {
            j += 1;
        }
        let grid: Vec<Vec<usize>> = rows[i..=j].to_vec();
        if n >= 2
            && grid.len() >= 3
            && grid.iter().all(|r| (0..n).all(|c| (bbx(r[c])[0] - bbx(grid[0][c])[0]).abs() <= tol))
            && (maxlen <= 90
                || (n == 2
                    && grid.iter().all(|r| {
                        let (a, b) = (bbx(r[0]), bbx(r[1]));
                        (a[1] - b[1]).abs() <= 0.1 * a[3] && (a[3] - b[3]).abs() <= 0.15 * a[3] && (a[2] - bbx(grid[0][0])[2]).abs() <= tol
                    })))
            && (0..grid.len() - 1).all(|k| {
                let (a, b) = (bbx(grid[k][0]), bbx(grid[k + 1][0]));
                a[1] + a[3] * 0.5 < b[1] + b[3]
            })
        {
            if best.as_ref().map_or(true, |b| grid.len() * n > b.len() * b[0].len()) {
                best = Some(grid);
            }
        }
        i = j + 1;
    }
    let best = match best {
        Some(b) => b,
        None => return Ok(None),
    };
    *cells = best.clone();
    let mut trows: Vec<V> = vec![];
    let mut used: Vec<usize> = vec![];
    for (r_i, r) in best.iter().enumerate() {
        let mut row: Vec<V> = vec![];
        for (c_i, k) in r.iter().enumerate() {
            used.push(vid(&items[*k].bl));
            let kids: Vec<V> = items[*k]
                .bl
                .items()
                .iter()
                .map(|b| {
                    let d = b.copy();
                    d.pop("list");
                    d
                })
                .collect();
            row.push(dict(vec![("r", V::Int(r_i as i64)), ("c", V::Int(c_i as i64)), ("rs", V::Int(1)), ("cs", V::Int(1)), ("header", V::Bool(false)), ("kids", list(kids))]));
        }
        trows.push(list(row));
    }
    let xs: Vec<Bb> = best.iter().flat_map(|r| r.iter().map(|k| bbx(*k))).collect();
    let x0 = xs.iter().map(|b| b[0]).fold(f64::MAX, f64::min);
    let y0 = xs.iter().map(|b| b[1]).fold(f64::MAX, f64::min);
    let x1 = xs.iter().map(|b| b[0] + b[2]).fold(f64::MIN, f64::max);
    let y1 = xs.iter().map(|b| b[1] + b[3]).fold(f64::MIN, f64::max);
    let tab = dict(vec![("t", s("table")), ("rows", list(trows)), ("ncols", V::Int(best[0].len() as i64)), ("kind", s("native"))]);
    Ok(Some((tab, used, [x0, y0, x1 - x0, y1 - y0])))
}

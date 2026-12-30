// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use super::px::*;
use super::rd::*;
use super::rules3::{is_value, minl};
use crate::bail;
use crate::pptx::core::{py_eq, Item};
use crate::rxp;
use crate::util::*;
use crate::val::*;
use std::rc::Rc;

pub const RX21: &str = r"[.。?？!,，;；:]\s*$";
pub const RX22: &str = r"[^\W\d_]";
pub const RX23: &str = r"[\d\s.,%:/()-]+";
pub const RX26: &str = r"[.。?？!,，;；]\s*$";
pub const RX27: &str = r"[^\W\d_]{2}";
pub const RX30: &str = r"@|://|www\.";
pub const RX31: &str = r"[.。!,，;；]\s*$";

pub fn has_letter(t: &str) -> R<bool> {
    rxp!(RX22).search(t)
}
pub fn first_text_p(x: &V) -> Option<V> {
    x.items().into_iter().find(|z| is_p(z) && !blank(&z.text("text")))
}
fn bb_of(items: &[Item], bl: &V) -> Option<[f64; 4]> {
    items.iter().find(|i| same(&i.bl, bl)).and_then(|i| i.bb)
}
pub fn index_eq(bl: &V, b: &V) -> Option<usize> {
    bl.items().iter().position(|x| x.ptr_eq(b) || py_eq(x, b))
}
fn style_eq(a: &V, b: &V) -> bool {
    match (a.get("style"), b.get("style")) {
        (None, None) => true,
        (Some(x), Some(y)) => py_eq(&x, &y),
        _ => false,
    }
}

impl Rd {
    pub fn emu_w(&self) -> f64 {
        self.w * EMU
    }
    pub fn emu_h(&self) -> f64 {
        self.h * EMU
    }

    pub fn subtitle_title(&mut self, items: &mut Vec<Item>, nsl: usize) -> R<()> {
        if !self.f.subtitleph || nsl > 1 {
            return Ok(());
        }
        let subs: Vec<usize> = items.iter().enumerate().filter(|(_, it)| it.bl.items().iter().any(|b| gt(b, "_subph"))).map(|(k, _)| k).collect();
        if subs.len() != 1 {
            return Ok(());
        }
        let bl: Vec<V> = items[subs[0]].bl.items().into_iter().filter(|b| is_p(b) && !blank(&b.text("text"))).collect();
        if bl.len() != 1 {
            return Ok(());
        }
        let b = &bl[0];
        let t = b.text("text");
        if clen(&t) > 100 || gt(b, "list") || strip(&t).contains('\n') {
            return Ok(());
        }
        b.set("text", s(&norm(&t)));
        b.set("outline", V::Int(1));
        b.set("slide_title", V::Bool(true));
        b.set("implicit_title", V::Bool(true));
        let it = items.remove(subs[0]);
        items.insert(0, it);
        Ok(())
    }

    pub fn colon_slide_title(&self, items: &[Item], bl: &V, b: &V) -> bool {
        if items.iter().any(|it| it.bl.items().iter().any(|b2| gt(b2, "slide_title") || gt(b2, "outline"))) || items.iter().any(|it| it.kind == "title") {
            return false;
        }
        let first = items.iter().find(|it| it.kind == "text" && it.bl.items().iter().any(|z| !is_p(z) || !blank(&z.text("text"))));
        match first {
            Some(f) if same(&f.bl, bl) => {}
            _ => return false,
        }
        let f = bl.items().into_iter().find(|z| !is_p(z) || !blank(&z.text("text")));
        match f {
            Some(f) => f.ptr_eq(b) && !gt(b, "list") && !gt(b, "in_cell") && !gt(b, "in_diagram"),
            None => false,
        }
    }

    pub fn parallel_lead(&self, items: &[Item], bl: &V, b: &V) -> bool {
        match list_get(bl, 0) {
            Some(f) if f.ptr_eq(b) => {}
            _ => return false,
        }
        let me = match bb_of(items, bl) {
            Some(m) => m,
            None => return false,
        };
        let st = sty(b);
        let hh = self.emu_h();
        for it in items {
            if same(&it.bl, bl) || it.kind != "text" {
                continue;
            }
            let bb = match it.bb {
                Some(x) => x,
                None => continue,
            };
            if it.bl.len() == 0 {
                continue;
            }
            let f = match first_text_p(&it.bl) {
                Some(f) => f,
                None => continue,
            };
            if gt(&f, "list") || gt(&f, "in_cell") {
                continue;
            }
            let fs = sty(&f);
            if (gn(&fs, "size") - gn(&st, "size")).abs() > 0.1 || gt(&fs, "bold") != gt(&st, "bold") {
                continue;
            }
            if (bb[2] - me[2]).abs() <= 0.1 * f64::max(me[2], 1.0) || (bb[1] - me[1]).abs() <= 0.03 * hh {
                return true;
            }
        }
        false
    }

    pub fn implicit_title(&mut self, items: &mut Vec<Item>, extra: &[Item], foot: &[Item]) -> R<()> {
        let (hh, ww) = (self.emu_h(), self.emu_w());
        let mut allp: Vec<(V, usize)> = vec![];
        for (k, it) in items.iter().enumerate() {
            if it.kind == "text" {
                for b in it.bl.items() {
                    if is_p(&b) && has_style(&b) && !gt(&b, "in_diagram") {
                        allp.push((b, k));
                    }
                }
            }
        }
        let mut paras: Vec<(V, usize)> = allp.iter().filter(|(b, _)| !gt(b, "list")).cloned().collect();
        if self.f.glyphtop {
            let mut o = vec![];
            for (b, k) in paras {
                let t = b.text("text");
                if !(clen(strip(&t)) <= 4 && rxp!(RX22).count(&t)? < 2) {
                    o.push((b, k));
                }
            }
            paras = o;
        }
        if self.f.valuehead {
            let mut o = vec![];
            for (b, k) in paras {
                if !is_value(&b.text("text"))? {
                    o.push((b, k));
                }
            }
            paras = o;
        }
        if self.f.capnotitle {
            let mut o = vec![];
            for (b, k) in paras {
                if !rxp!(r"\s*(?:figure|fig\.|table|chart)\s*\d+\b", I).is_match(&b.text("text"))? {
                    o.push((b, k));
                }
            }
            paras = o;
        }
        if self.f.mathnotitle {
            let mut o = vec![];
            for (b, k) in paras {
                if !rxp!(r"\s*\$[^$]+\$\s*").full(&b.text("text"))? {
                    o.push((b, k));
                }
            }
            paras = o;
        }
        if paras.is_empty() {
            return Ok(());
        }
        if self.f.lonesize
            && allp.len() == 1
            && gt(&allp[0].0, "_subph")
            && gn(&sty(&allp[0].0), "size") < 0.074 * self.h
            && !items.iter().any(|it| it.kind != "text" && it.bb.map_or(true, |b| b[2] * b[3] < 0.8 * self.w * self.h * EMU * EMU))
        {
            return Ok(());
        }
        let size = |b: &V| gn(&sty(b), "size");
        let mut top = paras.iter().map(|(b, _)| size(b)).fold(f64::MIN, f64::max);
        let mut others: Vec<f64> = allp.iter().map(|(b, _)| size(b)).filter(|s| *s < top).collect();
        let mut with_foot = false;
        if !foot.is_empty() {
            let same_: Vec<&(V, usize)> = allp.iter().filter(|(b, _)| size(b) == top).collect();
            let mut ks: Vec<usize> = same_.iter().map(|x| x.1).collect();
            ks.sort();
            ks.dedup();
            with_foot = ks.len() == 1 && same_.len() <= 3 && same_.iter().map(|x| clen(&x.0.text("text"))).sum::<usize>() <= 100 && (same_.len() < allp.len() || top >= 0.036 * self.h || !self.f.lonesize);
        }
        for it in extra.iter().chain(if with_foot { foot } else { &[] }) {
            if it.kind == "text" {
                for b in it.bl.items() {
                    if is_p(&b) && has_style(&b) && size(&b) < top {
                        others.push(size(&b));
                    }
                }
            }
        }
        others.sort_by(|a, b| a.partial_cmp(b).unwrap());
        let med = if !others.is_empty() { others[others.len() / 2] } else { self.deck_ref };
        let cov = self.f.covtitle && self.cur_slide == 0 && self.slides.len() >= 3 && self.deck_ref != 0.0 && top >= 2.0 * self.deck_ref;
        if med == 0.0 || (top < 1.15 * med && !cov) {
            return Ok(());
        }
        let tb = if self.f.titlebold { 1.2 } else { 1.3 };
        let quo = ['"', '\u{201c}', '\u{2018}', '\''];
        let mut mx = if self.f.longtitle { 170 } else { 100 };
        let tl: Vec<&(V, usize)> = paras.iter().filter(|x| size(&x.0) == top).collect();
        if self.f.longtitle && tl.iter().any(|x| clen(&x.0.text("text")) <= 100) {
            mx = 100;
        }
        if self.f.toptitle && !cov {
            let ok: Vec<&&(V, usize)> = tl.iter().filter(|x| items[x.1].bb.map_or(false, |bb| bb[1] <= 0.2 * hh)).collect();
            if ok.is_empty() {
                let cand: Vec<&(V, usize)> = paras
                    .iter()
                    .filter(|(b, k)| {
                        items[*k].bb.map_or(false, |bb| bb[1] <= 0.12 * hh) && size(b) >= 0.8 * top && size(b) >= 1.15 * med && clen(&b.text("text")) <= 100 && !strip(&b.text("text")).contains('\n')
                    })
                    .collect();
                if !cand.is_empty() {
                    top = cand.iter().map(|(b, _)| size(b)).fold(f64::MIN, f64::max);
                }
            }
        }
        let min_k = allp.iter().map(|x| x.1).min().unwrap_or(0);
        for (b, k) in paras.clone() {
            let t = b.text("text");
            let tn = clen(&t);
            if !(size(&b) == top && tn <= mx && !t.contains("\n\n") && !(tn > 100 && (matches!(rstrip(&t).chars().last(), Some('.') | Some(':') | Some(';')) || lstrip(&t).chars().next().map_or(false, |c| quo.contains(&c))))) {
                continue;
            }
            let bb = items[k].bb;
            let top_band = bb.map_or(false, |x| x[1] <= 0.2 * hh);
            if self.f.fillnot {
                let fi = self.shp(&items[k].bl).unwrap_or_else(|| dict(vec![]));
                let prst_ok = match fi.get("prst") {
                    None | Some(V::None) => true,
                    Some(V::Str(p)) => p.is_empty() || &*p == "rect",
                    _ => false,
                };
                if !prst_ok || (gt(&fi, "fill") && !top_band && self.cur_slide > 0) {
                    continue;
                }
            }
            let thr = if top_band {
                1.15
            } else if tb < 1.3 && gt(&sty(&b), "bold") && list_get(&items[k].bl, 0).map_or(false, |f| f.ptr_eq(&b)) && k == min_k {
                tb
            } else {
                1.3
            };
            if top < thr * med && !cov {
                break;
            }
            if self.f.colonlead && !(self.f.colontitle && self.colon_slide_title(items, &items[k].bl, &b)) && !(self.cur_slide == 1 && self.slides.len() >= 3) && rstrip(&t).ends_with(':') {
                let idx = index_eq(&items[k].bl, &b).ok_or_else(|| Bail("index".into()))?;
                if idx + 1 < items[k].bl.len() {
                    let nx = list_get(&items[k].bl, idx + 1).unwrap();
                    if is_p(&nx) && !blank(&nx.text("text")) && !style_eq(&nx, &b) {
                        break;
                    }
                }
            }
            let grp = items[k].bl.clone();
            let j = index_eq(&grp, &b).ok_or_else(|| Bail("index".into()))?;
            while !self.f.titlepar && j + 1 < grp.len() {
                let nx = list_get(&grp, j + 1).unwrap();
                if is_p(&nx) && !gt(&nx, "list") && style_eq(&nx, &b) && clen(&b.text("text")) + clen(&nx.text("text")) <= 120 {
                    let nt = format!("{} {}", rstrip(&b.text("text")), lstrip(&nx.text("text")));
                    b.set("text", s(&nt));
                    list_del(&grp, j + 1);
                } else {
                    break;
                }
            }
            b.set("text", s(&norm(&b.text("text"))));
            b.set("outline", V::Int(1));
            b.set("slide_title", V::Bool(true));
            b.set("implicit_title", V::Bool(true));
            if self.f.twintitle {
                if let Some(bbv) = bb {
                    for (b2, k2) in paras.iter() {
                        let bb2 = match items[*k2].bb {
                            Some(x) => x,
                            None => continue,
                        };
                        let t2 = b2.text("text");
                        if *k2 == k || b2.ptr_eq(&b) || gt(b2, "outline") || size(b2) != top || gt(&sty(b2), "bold") != gt(&sty(&b), "bold") || clen(&t2) > 100 {
                            continue;
                        }
                        let lim = if items[*k2].bl.len() == 1 { 45 } else { 100 };
                        if clen(&norm(&t2)) > lim || strip(&t2).contains('\n') || (bb2[1] - bbv[1]).abs() > 0.03 * hh {
                            continue;
                        }
                        if !list_get(&items[*k2].bl, 0).map_or(false, |f| f.ptr_eq(b2)) {
                            continue;
                        }
                        let g2 = items[*k2].bl.clone();
                        while g2.len() > 1 {
                            let n1 = list_get(&g2, 1).unwrap();
                            if is_p(&n1) && !gt(&n1, "list") && style_eq(&n1, b2) && clen(&b2.text("text")) + clen(&n1.text("text")) <= 120 {
                                let nt = format!("{} {}", rstrip(&b2.text("text")), lstrip(&n1.text("text")));
                                b2.set("text", s(&nt));
                                list_del(&g2, 1);
                            } else {
                                break;
                            }
                        }
                        b2.set("text", s(&norm(&b2.text("text"))));
                        b2.set("outline", V::Int(1));
                        b2.set("slide_title", V::Bool(true));
                        b2.set("implicit_title", V::Bool(true));
                    }
                }
            }
            break;
        }
        let _ = ww;
        Ok(())
    }

    pub fn lead_slide(&self, items: &[Item]) -> R<()> {
        if !self.f.leadslide || items.iter().any(|it| it.bl.items().iter().any(|b| gt(b, "slide_title"))) {
            return Ok(());
        }
        let first = match items.iter().find(|it| it.kind == "text" && it.bl.items().iter().any(|b| !is_p(b) || !blank(&b.text("text")))) {
            Some(f) => f,
            None => return Ok(()),
        };
        let b = match first.bl.items().into_iter().find(|x| !is_p(x) || !blank(&x.text("text"))) {
            Some(b) => b,
            None => return Ok(()),
        };
        if !is_p(&b) || !gt(&b, "lead_label") {
            return Ok(());
        }
        let n = items.iter().map(|it| it.bl.items().iter().filter(|x| gt(x, "lead_label") || gt(x, "outline")).count()).sum::<usize>();
        if n != 1 {
            return Ok(());
        }
        b.set("outline", V::Int(1));
        b.set("slide_title", V::Bool(true));
        b.set("implicit_title", V::Bool(true));
        b.pop("lead_label");
        Ok(())
    }

    pub fn lead_labels(&self, items: &[Item]) -> R<()> {
        if !self.f.leadlabel {
            return Ok(());
        }
        let (ww, hh) = (self.emu_w(), self.emu_h());
        for it in items {
            if it.kind != "text" || it.bl.len() < 2 {
                continue;
            }
            let bb = it.bb;
            if bb.map_or(false, |x| x[2] < 0.2 * ww) {
                continue;
            }
            let b = list_get(&it.bl, 0).unwrap();
            let nx = list_get(&it.bl, 1).unwrap();
            if !is_p(&b) || !is_p(&nx) || gt(&b, "list") || gt(&b, "slide_title") || gt(&b, "in_diagram") || gt(&b, "in_cell") {
                continue;
            }
            let bold_lead = self.f.boldlead
                && gt(&sty(&b), "bold")
                && !gt(&sty(&nx), "bold")
                && clen(strip(&nx.text("text"))) >= 25
                && !gt(&nx, "in_cell")
                && bb.map_or(false, |x| x[1] <= 0.5 * hh);
            if !(gt(&nx, "list") || bold_lead) {
                continue;
            }
            let t = norm(&b.text("text"));
            let tn = clen(&t);
            if !(minl(&t, self.f.boxtitles) <= tn && tn <= 45) || nsplit(&t) > 7 || strip(&b.text("text")).contains('\n') || !has_letter(&t)? {
                continue;
            }
            if first_char(&t).map_or(false, islower_c) || rxp!(RX26).search(&t)? || rxp!(RX23).full(&t)? {
                continue;
            }
            if self.f.colonlead && t.ends_with(':') && !self.parallel_lead(items, &it.bl, &b) && !(self.f.colontitle && self.colon_slide_title(items, &it.bl, &b)) {
                continue;
            }
            if self.f.leadplain {
                let (bs, ns0) = (sty(&b), sty(&nx));
                if !gt(&bs, "bold") && !gt(&bs, "uline") && gn(&bs, "size") <= gn(&ns0, "size") && bb.is_some() {
                    let labs = if self.f.leadbullet { self.frame_labels(&it.bl)? } else { vec![] };
                    if !labs.is_empty() && self.bullet_off(&b)? {
                        for x in labs {
                            x.set("outline", V::Int(2));
                            x.set("lead_label", V::Bool(true));
                        }
                    }
                    continue;
                }
            }
            b.set("outline", V::Int(2));
            b.set("lead_label", V::Bool(true));
        }
        if self.f.boldpara {
            self.bold_paras(items)?;
        }
        Ok(())
    }

    pub fn tbl_labels(&self, items: &[Item]) -> R<()> {
        if !self.f.tbllabel {
            return Ok(());
        }
        if !(items.iter().any(|it| it.kind == "title") || items.iter().any(|it| it.bl.items().iter().any(|b| gt(b, "slide_title")))) {
            return Ok(());
        }
        let tbls: Vec<(usize, [f64; 4])> = items.iter().enumerate().filter(|(_, it)| it.kind == "table").filter_map(|(k, it)| it.bb.map(|b| (k, b))).collect();
        if tbls.len() < 2 {
            return Ok(());
        }
        let hh = self.emu_h();
        let mut cand: Vec<(V, usize)> = vec![];
        for it in items {
            let bb = match it.bb {
                Some(b) if it.kind == "text" && it.bl.len() == 1 => b,
                _ => continue,
            };
            let b = list_get(&it.bl, 0).unwrap();
            if !is_p(&b) || gt(&b, "list") || gt(&b, "outline") || gt(&b, "slide_title") || gt(&b, "in_cell") || gt(&b, "in_diagram") {
                continue;
            }
            let t = norm(&b.text("text"));
            let tn = clen(&t);
            if !(4 <= tn && tn <= 60) || nsplit(&t) > 8 || strip(&b.text("text")).contains('\n') || !rxp!(RX27).search(&t)? {
                continue;
            }
            if rxp!(r"\s*[\d(\[]").is_match(&t)? || rxp!(r"[.。?？!,，;；:：]\s*$").search(&t)? || rxp!(RX30).search(&t)? || first_char(&t).map_or(false, islower_c) {
                continue;
            }
            let below: Vec<&(usize, [f64; 4])> = tbls
                .iter()
                .filter(|(_, tb)| {
                    let d = tb[1] - (bb[1] + bb[3]);
                    0.0 <= d && d <= 0.12 * hh + 0.0 && f64::min(bb[0] + bb[2], tb[0] + tb[2]) - f64::max(bb[0], tb[0]) > 0.3 * f64::min(bb[2], tb[2])
                })
                .collect();
            if below.is_empty() {
                continue;
            }
            let mut tb = below[0];
            for x in below.iter().skip(1) {
                if x.1[1] < tb.1[1] {
                    tb = x;
                }
            }
            if bb[3] > 0.1 * hh {
                continue;
            }
            cand.push((b, tb.0));
        }
        let mut ids: Vec<usize> = cand.iter().map(|c| c.1).collect();
        ids.sort();
        ids.dedup();
        if ids.len() < 2 || cand.len() < 2 {
            return Ok(());
        }
        for (b, _) in cand {
            b.set("outline", V::Int(2));
            b.set("lead_label", V::Bool(true));
        }
        Ok(())
    }

    pub fn ph_labels(&self, items: &[Item]) -> R<()> {
        if !self.f.phlabel {
            return Ok(());
        }
        if self.cur_slide == 1 && self.slides.len() >= 3 {
            return Ok(());
        }
        if !items.iter().any(|it| it.bl.items().iter().any(|b| gt(b, "slide_title"))) {
            return Ok(());
        }
        let hh = self.emu_h();
        for it in items {
            for b in it.bl.items() {
                if !gt(&b, "_phlab") || !is_p(&b) || gt(&b, "list") || gt(&b, "outline") || gt(&b, "slide_title") || gt(&b, "in_cell") {
                    continue;
                }
                if let Some(g) = b.get("_phgx") {
                    if g.truthy() && nth_num(&g, 1) > 0.7 * hh {
                        continue;
                    }
                }
                let t = norm(&b.text("text"));
                let tn = clen(&t);
                if !(minl(&t, self.f.boxtitles) <= tn && tn <= 45) || nsplit(&t) > 7 || strip(&b.text("text")).contains('\n') || !has_letter(&t)? || rxp!(RX30).search(&t)? {
                    continue;
                }
                if (first_char(&t).map_or(false, islower_c) && nsplit(&t) > 3) || rxp!(RX21).search(&t)? || rxp!(RX23).full(&t)? {
                    continue;
                }
                b.set("outline", V::Int(2));
                b.set("lead_label", V::Bool(true));
            }
        }
        Ok(())
    }

    pub fn bold_labels2(&self, items: &[Item]) -> R<()> {
        let (c1, c2) = (self.f.boldcolon, self.f.boldover);
        if !(c1 || c2) {
            return Ok(());
        }
        if self.cur_slide == 1 && self.slides.len() >= 3 {
            return Ok(());
        }
        if !items.iter().any(|it| it.bl.items().iter().any(|b| gt(b, "slide_title"))) {
            return Ok(());
        }
        let (ww, hh) = (self.emu_w(), self.emu_h());
        let mut flat: Vec<(usize, V)> = vec![];
        for (k, it) in items.iter().enumerate() {
            for b in it.bl.items() {
                flat.push((k, b));
            }
        }
        for j in 0..flat.len() {
            let (ki, b) = (flat[j].0, flat[j].1.clone());
            let it = &items[ki];
            let bb = it.bb;
            if it.kind != "text" || !is_p(&b) || gt(&b, "list") || gt(&b, "outline") || gt(&b, "slide_title") || gt(&b, "in_cell") || gt(&b, "in_diagram") || !gt(&sty(&b), "bold") {
                continue;
            }
            let t = norm(&b.text("text"));
            if strip(&b.text("text")).contains('\n') || !has_letter(&t)? || first_char(&t).map_or(true, |c| islower_c(c) || !isalnum_c(c)) {
                continue;
            }
            if bb.map_or(false, |x| x[2] < 0.1 * ww) {
                continue;
            }
            if c1 && t.ends_with(':') && nsplit(&t) <= 3 && clen(&t) <= 30 {
                if self.f.colonlead && !self.parallel_lead(items, &it.bl, &b) && j + 1 < flat.len() {
                    let (nk, nb) = (flat[j + 1].0, &flat[j + 1].1);
                    if !nb.ptr_eq(&b) && nk == ki && is_p(nb) && !blank(&nb.text("text")) {
                        continue;
                    }
                }
                b.set("outline", V::Int(2));
                b.set("lead_label", V::Bool(true));
                continue;
            }
            if c2 && !gt(&b, "bmix") && (2..=12).contains(&nsplit(&t)) && clen(&t) <= 60 && bb.is_some() && !rxp!(RX21).search(&t)? && j + 1 < flat.len() {
                let (nk, nx) = (flat[j + 1].0, flat[j + 1].1.clone());
                let (nit, ns) = (&items[nk], sty(&nx));
                if nit.kind == "text"
                    && nit.bb.is_some()
                    && is_p(&nx)
                    && !gt(&ns, "bold")
                    && !gt(&nx, "list")
                    && !gt(&nx, "outline")
                    && clen(strip(&nx.text("text"))) >= 40
                    && gn(&sty(&b), "size") > gn(&ns, "size")
                    && (nit.bb.unwrap()[0] - bb.unwrap()[0]).abs() < 0.12 * ww
                {
                    b.set("outline", V::Int(2));
                    b.set("lead_label", V::Bool(true));
                }
            }
        }
        Ok(())
    }

    pub fn bold_paras(&self, items: &[Item]) -> R<()> {
        if self.cur_slide == 1 && self.slides.len() >= 3 {
            return Ok(());
        }
        let ww = self.emu_w();
        for it in items {
            if it.kind != "text" || it.bl.len() < 2 {
                continue;
            }
            if it.bb.map_or(false, |x| x[2] < 0.2 * ww) {
                continue;
            }
            let bl = it.bl.items();
            let ps: Vec<&V> = bl.iter().filter(|b| is_p(b) && has_style(b)).collect();
            let nb: usize = ps.iter().filter(|b| gt(&sty(b), "bold")).map(|b| clen(&b.text("text"))).sum();
            let tot: usize = ps.iter().map(|b| clen(&b.text("text"))).sum();
            if nb * 2 > tot {
                continue;
            }
            for j in 0..bl.len() - 1 {
                let (b, nx) = (&bl[j], &bl[j + 1]);
                if !is_p(b) || !is_p(nx) || gt(b, "list") || gt(b, "slide_title") || gt(b, "outline") || gt(b, "in_diagram") || gt(b, "in_cell") || gt(nx, "outline") {
                    continue;
                }
                let (st, ns) = (sty(b), sty(nx));
                if !gt(&st, "bold") || gt(&ns, "bold") || gn(&st, "size") < gn(&ns, "size") {
                    continue;
                }
                let t = norm(&b.text("text"));
                let tn = clen(&t);
                if !(3 <= tn && tn <= 60) || nsplit(&t) > 9 || strip(&b.text("text")).contains('\n') || !has_letter(&t)? {
                    continue;
                }
                if first_char(&t).map_or(false, islower_c) || rxp!(RX31).search(&t)? || rxp!(RX23).full(&t)? {
                    continue;
                }
                if gt(b, "bmix") || rxp!(r"[.?!]\s+\S").search(&t)? {
                    continue;
                }
                let nt = strip(&nx.text("text")).to_string();
                if self.f.colonlead && t.ends_with(':') && !self.parallel_lead(items, &it.bl, b) && (self.f.colonlead2 || !bl[..j].iter().any(|z| gt(z, "slide_title") || gt(z, "outline"))) {
                    continue;
                }
                if t.ends_with(':') && first_char(&nt).map_or(false, islower_c) {
                    continue;
                }
                let (mut body, mut has_list) = (0usize, false);
                for z in &bl[j + 1..] {
                    if !is_p(z) || (gt(&sty(z), "bold") && !gt(z, "list")) {
                        break;
                    }
                    body += clen(strip(&z.text("text")));
                    has_list = has_list || gt(z, "list");
                }
                if !has_list && body < 30 {
                    continue;
                }
                b.set("outline", V::Int(2));
                b.set("lead_label", V::Bool(true));
            }
        }
        Ok(())
    }
}

fn s(x: &str) -> V {
    crate::val::s(x)
}
#[allow(dead_code)]
fn _unused(_: Rc<str>) {}

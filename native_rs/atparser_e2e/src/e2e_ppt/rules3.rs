// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use super::fxml::{attr, child, children, desc, elems, ln, rid, N};
use super::px::*;
use super::rd::*;
use super::rules1::{RX22, RX26};
use crate::bail;
use crate::docx::Rels;
use crate::pptx::core::{get_doc, get_rels, xfrm, FxPart, Item};
use crate::rxp;
use crate::util::*;
use crate::val::*;
use std::collections::HashSet;
use std::rc::Rc;

const VALUE: &str = r"[+\-\u2212\u00b1\u25b2\u25bc\u2191\u2193~\u2248<>\u2264\u2265]*\s*(?:\uc57d\s*)?[$\u20ac\u00a3\u00a5\u20a9]?\s*\d[\d,.]*(?:\s*/\s*\d[\d,.]*)?(?:\s*[^\d\sA-Za-z.)]{1,4}(?:\s[\uac00-\ud7a3\u4e00-\u9fff]){0,2}|(?!\s[A-Z][a-z]{2})\s?[A-Za-z%\u00b0/]{1,5}[23\u00b2\u00b3]?(?:/[A-Za-z]{1,5}[23\u00b2\u00b3]?)?|\s[a-z]{1,12}(?:\s[a-z]{1,8}){0,2})?\s*[+\u25b2\u25bc\u2191\u2193]?";
const STEPLBL: &str = r"(?:step|phase|stage|week|day|\ub2e8\uacc4|\uc81c)\s*\d{1,2}(?:\ub2e8\uacc4|\ucc28|\uae30)?|\d{1,2}\s*(?:\ub2e8\uacc4|\ucc28|\uc8fc\ucc28|\uc6d4)|(?:19|20)\d\d(?:\s*[.\-/\ub144]\s*\d{0,2}\s*(?:\uc6d4|[.])?)?|Q[1-4](?:\s*\d{4})?|\d{1,2}";
const LEADIN: &str = r"(?:\b(?:about|of|to|for|with|by|in|on|at|from|and|or|the|a|an|is|are|be|include|includes|including|that|which|following|as|\u00fcber|von|zu|f\u00fcr|mit|bei|und|oder|ist|sind|die|der|das|dass|sur|de|des|pour|avec|et|est|sont|sobre|para|con|por|y|que|com|e)|[,:;])\s*$";

pub fn is_value(t: &str) -> R<bool> {
    let t = norm(t);
    Ok(rxp!(VALUE).full(&t)? && !rxp!(r"(?:19|20)\d\d(?:\s|\ub144|[.\-/]\d)|\d{1,2}[.)]\s").is_match(&t)?)
}
pub fn minl(t: &str, boxtitles: bool) -> usize {
    if boxtitles && clen(t) == 2 && t.chars().all(|c| ('\u{3040}'..='\u{9fff}').contains(&c) || ('\u{ac00}'..='\u{d7a3}').contains(&c)) {
        2
    } else {
        3
    }
}
fn pstr(b: &V, k: &str) -> Rc<str> {
    b.text(k)
}
fn alltext(n: N, name: &str) -> String {
    let mut o = String::new();
    for x in n.descendants().filter(|c| c.is_element() && c.name() == name) {
        o.push_str(&super::fxml::text(x));
    }
    o
}
fn every<'a>(n: N<'a>, name: &str) -> Vec<N<'a>> {
    n.descendants().filter(|c| c.is_element() && c.name() == name).collect()
}
const FILLS: [&str; 4] = ["solidFill", "gradFill", "blipFill", "pattFill"];
fn has_fill(n: Option<N>) -> bool {
    FILLS.iter().any(|f| child(n, f).is_some())
}

impl Rd {
    pub fn frame_labels(&self, bl: &V) -> R<Vec<V>> {
        let v = bl.items();
        let mut labs = vec![];
        for w in v.windows(2) {
            let (b, n) = (&w[0], &w[1]);
            if is_p(b) && !gt(b, "list") && !blank(&pstr(b, "text")) && is_p(n) && gt(n, "list") {
                labs.push(b.clone());
            }
        }
        for b in &labs {
            let t = norm(&b.text("text"));
            let i = v.iter().position(|x| same(x, b)).unwrap_or(0);
            let n = match v.get(i + 1) {
                Some(n) => n,
                None => bail!("frame_labels"),
            };
            let first = match first_char(&t) {
                Some(c) => c,
                None => bail!("frame_labels: empty"),
            };
            let tn = clen(&t);
            if n.get("list").map_or(false, |l| gt(&l, "ordered"))
                || !crate::xtab::isalpha(first)
                || islower_c(first)
                || !(minl(&t, self.f.boxtitles) <= tn && tn <= 45)
                || nsplit(&t) > 7
                || strip(&b.text("text")).contains('\n')
                || rxp!(RX26).search(&t)?
                || rxp!(LEADIN, I).search(&t)?
                || gt(b, "outline")
            {
                return Ok(vec![]);
            }
        }
        Ok(labs)
    }
    pub fn bullet_off(&self, b: &V) -> R<bool> {
        if let Some(v) = b.get("_body") {
            return Ok(v.truthy());
        }
        if self.cur_part.is_empty() {
            return Ok(false);
        }
        let t = norm(&b.text("text"));
        let d = get_doc(&self.z, &self.cache, &self.cur_part)?;
        for sp in every(d.doc.root_element(), "sp") {
            let ph = desc(child(Some(sp), "nvSpPr"), "ph");
            if ph.is_some() && !matches!(attr(ph, "type").unwrap_or("body"), "body" | "obj") {
                continue;
            }
            let ps: Vec<(N, String)> = children(child(Some(sp), "txBody"), "p").into_iter().map(|p| (p, norm(&alltext(p, "t")))).filter(|x| !x.1.is_empty()).collect();
            if ps.len() >= 2 && ps[0].1 == t {
                let (a, n) = (child(Some(ps[0].0), "pPr"), child(Some(ps[1].0), "pPr"));
                if ph.is_some() && child(a, "buNone").is_some() {
                    return Ok(true);
                }
                let bul = elems(a).iter().any(|c| {
                    let l = ln(*c);
                    l.starts_with("bu") && !matches!(l, "buNone" | "buClr" | "buSzPct" | "buSzPts" | "buFont" | "buClrTx" | "buSzTx" | "buFontTx")
                });
                let pr = child(Some(sp), "spPr");
                let x = xfrm(sp)?;
                let plain = x.map_or(false, |x| x[2] as f64 >= 0.6 * self.w * EMU) && !["solidFill", "gradFill", "ln"].iter().any(|k| child(pr, k).is_some());
                return Ok(plain && !bul && attr(a, "indent").unwrap_or("").starts_with('-') && attr(a, "indent") == attr(n, "indent") && attr(a, "marL") == attr(n, "marL"));
            }
        }
        Ok(false)
    }

    pub fn no_diagram_labels(&self, items: &[Item]) -> R<()> {
        if !self.f.arrowlabel {
            return Ok(());
        }
        for it in items {
            if it.kind != "text" {
                continue;
            }
            let v = it.bl.items();
            for (i, b) in v.iter().enumerate() {
                if !gt(b, "_arrow") || !matches!(b.get("outline"), Some(V::Int(2))) || gt(b, "slide_title") {
                    continue;
                }
                let und: Vec<&V> = v[i + 1..].iter().take_while(|x| !gt(x, "outline") && is_p(x)).collect();
                if !und.is_empty() && !gt(und[0], "_arrow") {
                    continue;
                }
                let wide: Vec<usize> = und.iter().map(|x| strip(&x.text("text")).chars().map(|c| if c as u32 > 0x2e7f { 2 } else { 1 }).sum()).collect();
                if und.iter().filter(|x| gt(x, "list")).count() >= 2 || wide.iter().any(|&w| w >= 60) || (und.len() >= 3 && wide.iter().sum::<usize>() >= 100) {
                    continue;
                }
                b.pop("outline");
                b.pop("lead_label");
            }
        }
        Ok(())
    }

    pub fn box_titles(&self, items: &[Item]) -> R<()> {
        if !self.f.boxtitles || (self.cur_slide == 1 && self.slides.len() >= 3) {
            return Ok(());
        }
        let (w, h) = (self.emu_w(), self.emu_h());
        let mut boxes: Vec<([f64; 4], Vec<V>)> = vec![];
        for it in items {
            let bb = match it.bb {
                Some(b) if it.kind == "text" => b,
                _ => continue,
            };
            let bl = it.bl.items();
            let ps: Vec<V> = bl.iter().filter(|b| is_p(b) && !blank(&b.text("text"))).cloned().collect();
            if ps.len() >= 2
                && ps.len() == bl.iter().filter(|b| !is_p(b) || !blank(&b.text("text"))).count()
                && bb[2] >= 0.08 * w
                && !ps.iter().any(|b| gt(b, "slide_title") || gt(b, "in_diagram") || gt(b, "in_cell"))
            {
                boxes.push((bb, ps));
            }
        }
        type B = ([f64; 4], Vec<V>);
        let mates = |x: &B, y: &B| -> bool {
            let (a, b) = (x.0, y.0);
            if (a[1] - b[1]).abs() > 0.02 * h && (a[0] - b[0]).abs() > 0.02 * w {
                return false;
            }
            let (f, g) = (sty(&x.1[0]), sty(&y.1[0]));
            let sz = |s: &V| s.get("size").filter(|v| !v.is_none()).map(|v| num_of(&Some(v)));
            (a[2] - b[2]).abs() <= 0.02 * w || (f64::min(a[2], b[2]) >= 0.6 * f64::max(a[2], b[2]) && sz(&f) == sz(&g) && gt(&f, "bold") == gt(&g, "bold"))
        };
        let mut left = boxes;
        while left.len() >= 2 {
            let mut grp = vec![left.remove(0)];
            let mut k = 0;
            while k < grp.len() {
                let (new, rest): (Vec<B>, Vec<B>) = left.into_iter().partition(|x| mates(&grp[k], x));
                left = rest;
                grp.extend(new);
                k += 1;
            }
            if grp.len() < 2 {
                continue;
            }
            let mut steps = true;
            for (_, ps) in &grp {
                if !(ps.len() >= 3 && rxp!(STEPLBL, I).full(&norm(&ps[0].text("text")))?) {
                    steps = false;
                    break;
                }
            }
            if steps {
                for g in grp.iter_mut() {
                    g.1.remove(0);
                }
            }
            let mut ok = true;
            let mut wide: Vec<usize> = vec![];
            for (_, ps) in &grp {
                let b = &ps[0];
                let t = norm(&b.text("text"));
                let tn = clen(&t);
                let st = sty(b);
                if gt(b, "list") || gt(b, "bmix") || strip(&b.text("text")).contains('\n') || !(2 <= tn && tn <= 45) || nsplit(&t) > 7 || !rxp!(RX22).search(&t)? || rxp!(RX26).search(&t)? || first_char(&t).map_or(false, islower_c) || is_value(&t)? {
                    ok = false;
                    break;
                }
                let all = ps[1..].iter().all(|x| {
                    let r = sty(x);
                    let (sb, rb) = (gt(&st, "bold"), gt(&r, "bold"));
                    let (sz, rz) = (gn(&st, "size"), gn(&r, "size"));
                    (sb && !rb && sz >= rz) || (sz >= 1.15 * rz && 1.15 * rz > 0.0 && sb >= rb)
                });
                if !all {
                    ok = false;
                    break;
                }
                wide.push(ps[1..].iter().map(|x| x.text("text").chars().map(|c| if c as u32 > 0x2e7f { 2 } else { 1 }).sum::<usize>()).sum());
            }
            if !ok {
                continue;
            }
            wide.sort();
            if wide[wide.len() / 2] < 20 {
                continue;
            }
            for (_, ps) in &grp {
                if !gt(&ps[0], "outline") {
                    ps[0].set("outline", V::Int(2));
                    ps[0].set("lead_label", V::Bool(true));
                }
            }
        }
        Ok(())
    }

    fn part_root_of(&self, part: &str) -> R<Option<Rc<FxPart>>> {
        if part.is_empty() || !self.z.has(part) {
            return Ok(None);
        }
        Ok(Some(get_doc(&self.z, &self.cache, part)?))
    }
    fn rgb(&self, fill: Option<N>) -> R<Option<String>> {
        for c in elems(fill) {
            if !elems(Some(c)).is_empty() {
                return Ok(None);
            }
            if ln(c) == "srgbClr" {
                return Ok(Some(attr(Some(c), "val").unwrap_or("").to_ascii_uppercase()));
            }
            if ln(c) == "schemeClr" {
                let md = self.part_root_of(&self.master_part)?;
                let m = md.as_ref().and_then(|d| desc(Some(d.doc.root_element()), "clrMap"));
                let mut n = match attr(Some(c), "val") {
                    Some(n) => n,
                    None => bail!("schemeClr without val"),
                };
                if m.is_some() {
                    n = attr(m, n).filter(|x| !x.is_empty()).unwrap_or(n);
                }
                let mut th = None;
                if !self.master_part.is_empty() {
                    let r = get_rels(&self.z, &self.cache, &self.master_part)?;
                    th = r.order.iter().filter_map(|k| r.map.get(k)).find(|r| r.typ == "theme" && self.z.has(&r.tgt)).map(|r| r.tgt.clone());
                }
                let td = match &th {
                    Some(t) => self.part_root_of(t)?,
                    None => None,
                };
                let cs = td.as_ref().and_then(|d| desc(Some(d.doc.root_element()), "clrScheme"));
                let v = elems(cs).into_iter().find(|x| ln(*x) == n);
                return Ok(match elems(v).first() {
                    Some(&v) => {
                        let x = attr(Some(v), "lastClr").filter(|x| !x.is_empty()).or_else(|| attr(Some(v), "val")).unwrap_or("");
                        if x.is_empty() {
                            None
                        } else {
                            Some(x.to_ascii_uppercase())
                        }
                    }
                    None => None,
                });
            }
        }
        Ok(None)
    }
    pub fn mark_unseen(&self, part: &str, items: &[Item]) -> R<()> {
        let raw = self.z.read(part)?;
        let has = |p: &[u8]| raw.windows(p.len()).any(|w| w == p);
        if !has(b" rot=\"") && !has(b"solidFill") {
            return Ok(());
        }
        let d = get_doc(&self.z, &self.cache, part)?;
        let root = d.doc.root_element();
        let mut gone: HashSet<String> = HashSet::new();
        let mut back: Option<(Option<String>, Vec<(u32, [i64; 4])>)> = None;
        for sp in every(root, "sp") {
            let tb = match child(Some(sp), "txBody") {
                Some(t) => t,
                None => continue,
            };
            let xf = child(child(Some(sp), "spPr"), "xfrm");
            let turned = match xf {
                Some(_) => {
                    let r = attr(xf, "rot").unwrap_or("0");
                    let v = match crate::util::py_int(if r.is_empty() { "0" } else { r })? {
                        Some(v) => v,
                        None => bail!("rot"),
                    };
                    let a = (v as f64 / 60000.0).rem_euclid(180.0);
                    5.0 < a && a < 175.0
                }
                None => false,
            };
            for p in every(tb, "p") {
                let joined = alltext(p, "t");
                let t = strip(&joined);
                if t.is_empty() {
                    continue;
                }
                if !turned {
                    let mut cols: Vec<Option<String>> = vec![];
                    for r in every(p, "r") {
                        if !blank(&alltext(r, "t")) {
                            let c = self.rgb(child(child(Some(r), "rPr"), "solidFill"))?;
                            if !cols.contains(&c) {
                                cols.push(c);
                            }
                        }
                    }
                    if cols.len() != 1 || cols[0].is_none() || xf.is_none() {
                        continue;
                    }
                    if back.is_none() {
                        back = Some(self.back(root)?);
                    }
                    let bk = back.as_ref().unwrap();
                    if bk.0.is_none() || cols[0] != bk.0 || has_fill(child(Some(sp), "spPr")) {
                        continue;
                    }
                    let x = match xfrm(sp)? {
                        Some(x) => x,
                        None => continue,
                    };
                    let me = sp.id();
                    if bk.1.iter().any(|(o, b)| *o != me && i64::min(x[0].saturating_add(x[2]), b[0].saturating_add(b[2])) > x[0].max(b[0]) && i64::min(x[1].saturating_add(x[3]), b[1].saturating_add(b[3])) > x[1].max(b[1])) {
                        continue;
                    }
                }
                gone.insert(norm(t));
            }
        }
        if !gone.is_empty() {
            for it in items {
                if it.kind == "text" {
                    for b in it.bl.items() {
                        if gone.contains(&norm(&b.text("text"))) {
                            b.set("_unseen", V::Bool(true));
                        }
                    }
                }
            }
        }
        Ok(())
    }
    fn back(&self, root: N) -> R<(Option<String>, Vec<(u32, [i64; 4])>)> {
        let (mut col, mut got, mut over) = (None, false, vec![]);
        let ld = self.part_root_of(&self.layout_part)?;
        let md = self.part_root_of(&self.master_part)?;
        let roots = [Some((root, true)), ld.as_ref().map(|d| (d.doc.root_element(), false)), md.as_ref().map(|d| (d.doc.root_element(), false))];
        for (r, own) in roots.into_iter().flatten() {
            let bg = desc(Some(r), "bg");
            if bg.is_some() && !got {
                got = true;
                col = if child(bg, "bgPr").is_some() { self.rgb(child(child(bg, "bgPr"), "solidFill"))? } else { None };
            }
            for o in r.descendants().filter(|c| c.is_element() && (c.name() == "pic" || c.name() == "sp")) {
                if ln(o) == "pic" || has_fill(child(Some(o), "spPr")) || desc(child(Some(o), "style"), "fillRef").is_some() {
                    if let Some(b) = xfrm(o)? {
                        over.push((if own { o.id() } else { u32::MAX }, b));
                    }
                }
            }
        }
        Ok((if got { col } else { Some("FFFFFF".to_string()) }, over))
    }

    pub fn typed_date(&self) -> R<Option<(String, Item)>> {
        let mut found: Vec<(String, String)> = vec![];
        for part in &self.slides {
            let raw = self.z.read(part)?;
            if !raw.windows(4).any(|w| w == b"\"dt\"") {
                continue;
            }
            let d = get_doc(&self.z, &self.cache, part)?;
            let tree = desc(Some(d.doc.root_element()), "spTree");
            for sp in elems(tree) {
                let ph = if ln(sp) == "sp" { desc(child(Some(sp), "nvSpPr"), "ph") } else { None };
                let tb = if ph.is_some() && attr(ph, "type") == Some("dt") { child(Some(sp), "txBody") } else { None };
                if tb.is_none() || desc(tb, "fld").is_some() {
                    continue;
                }
                let cnv = desc(Some(sp), "cNvPr");
                if cnv.is_some() && matches!(attr(cnv, "hidden").unwrap_or("0"), "1" | "true") {
                    continue;
                }
                let joined = children(tb, "p").into_iter().map(|p| alltext(p, "t")).collect::<Vec<_>>().join(" ");
                let mut t = String::new();
                for c in joined.chars() {
                    match c {
                        '\t' | ' ' | '\u{a0}' => t.push(if c == '\t' { ' ' } else { c }),
                        '\0'..='\x08' | '\x0b' | '\x0c' | '\x0e'..='\x1f' | '\u{fffe}' | '\u{ffff}' => {}
                        c => t.push(c),
                    }
                }
                let mut o = String::new();
                let cs: Vec<char> = t.chars().collect();
                let mut i = 0;
                while i < cs.len() {
                    let sp_ = |c: char| c == ' ' || c == '\u{a0}';
                    if sp_(cs[i]) && i + 1 < cs.len() && sp_(cs[i + 1]) {
                        while i < cs.len() && sp_(cs[i]) {
                            i += 1;
                        }
                        o.push(' ');
                    } else {
                        o.push(cs[i]);
                        i += 1;
                    }
                }
                let text = strip(o.trim_matches(' ')).to_string();
                if !text.is_empty() {
                    found.push((part.clone(), text));
                }
            }
        }
        if found.len() != 1 {
            return Ok(None);
        }
        let (part, text) = found.pop().unwrap();
        let size = if self.deck_ref != 0.0 { self.deck_ref } else { 12.0 };
        let blk = dict(vec![
            ("t", s("p")),
            ("text", s(&text)),
            ("role", s("paragraph")),
            ("style", dict(vec![("size", V::Float(size)), ("bold", V::Bool(false))])),
            ("links", V::None),
            ("pinfo", dict(vec![("left", V::Int(0)), ("align", s(""))])),
        ]);
        Ok(Some((part, Item { bb: None, kind: "text", bl: list(vec![blk]) })))
    }
    pub fn fills(&self, part: &str, srels: &Rels) -> R<Vec<Item>> {
        let raw = self.z.read(part)?;
        let mut out = vec![];
        if !raw.windows(8).any(|w| w == b"blipFill") {
            return Ok(out);
        }
        let d = get_doc(&self.z, &self.cache, part)?;
        let root = d.doc.root_element();
        let own = |c: &N| c.name() == "blipFill";
        if !root.descendants().any(|c| c.is_element() && own(&c) && c.parent().map_or(false, |p| matches!(p.name(), "spPr" | "bgPr" | "tcPr"))) {
            return Ok(out);
        }
        fn walk<'a>(n: N<'a>, up: &mut Vec<N<'a>>, out: &mut Vec<(N<'a>, Vec<N<'a>>)>, depth: u32) {
            if depth > 200 {
                return;
            }
            if n.name() == "blipFill" {
                out.push((n, up.clone()));
            }
            up.push(n);
            for c in n.children().filter(|c| c.is_element()) {
                walk(c, up, out, depth + 1);
            }
            up.pop();
        }
        let mut hits = vec![];
        walk(root, &mut vec![], &mut hits, 0);
        for (fill, up) in hits {
            let above = match up.last() {
                Some(a) => ln(*a),
                None => continue,
            };
            if !matches!(above, "spPr" | "bgPr" | "tcPr") || up.iter().any(|a| ln(*a) == "Fallback") {
                continue;
            }
            let blip = desc(Some(fill), "blip");
            let sp = up.iter().rev().find(|a| ln(**a) == "sp").copied();
            let name = sp.and_then(|sp| desc(Some(sp), "cNvPr"));
            let src = blip.map(|b| srels.get(rid(Some(b), "embed")).map(|r| r.tgt.clone()).unwrap_or_default()).unwrap_or_default();
            if src.is_empty() || (name.is_some() && matches!(attr(name, "hidden").unwrap_or("0"), "1" | "true")) {
                continue;
            }
            let bx = if above == "bgPr" {
                Some([0.0, 0.0, self.w * EMU, self.h * EMU])
            } else {
                match sp {
                    Some(sp) if !up.iter().any(|a| ln(*a) == "grpSp") => {
                        let x = xfrm(sp)?;
                        if x.is_none() && desc(Some(sp), "ph").is_some() {
                            bail!("fill picture in a placeholder without xfrm");
                        }
                        x.map(|x| [x[0] as f64, x[1] as f64, x[2] as f64, x[3] as f64])
                    }
                    _ => None,
                }
            };
            let alt = if name.is_some() { strip(attr(name, "descr").unwrap_or("")).to_string() } else { String::new() };
            out.push(Item { bb: bx, kind: "figure", bl: list(vec![dict(vec![("t", s("figure")), ("kind", s("image")), ("alt", s(&alt)), ("src", s(&src))])]) });
        }
        Ok(out)
    }
}

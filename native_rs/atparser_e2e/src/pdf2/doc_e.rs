// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use super::doc_a::*;
use super::doc_b::*;
use super::doc_c::drop_head;
use super::doc_d::*;
use super::geom::*;
use super::h::*;
use super::lex::*;
use super::pyre;
use super::st::*;
use std::collections::{HashMap, HashSet};

pub fn formula_bit(body: &str) -> bool {
    let toks = split_ws(body);
    if toks.is_empty() || toks.len() > 12 {
        return false;
    }
    if hc("pdfcjkitem") && body.chars().filter(|c| ('\u{3040}'..='\u{30ff}').contains(c) || ('\u{4e00}'..='\u{9fff}').contains(c)).count() >= 2 {
        return false;
    }
    toks.iter().all(|t| clen(&pyre::sub(r"[^A-Za-zÀ-ɏͰ-Ͽ가-힣]", "", t)) <= 1)
}
fn maxsz(lines: &[V]) -> f64 {
    lines.iter().map(|l| l.f("size")).fold(f64::NEG_INFINITY, pmax)
}
fn minwt(lines: &[V]) -> f64 {
    lines.iter().map(|l| l.fo("weight", 400.0)).fold(f64::INFINITY, pmin)
}
pub fn is_item(e: &V) -> bool {
    ty(e) == "text" && role(e) == "list item"
}
fn light_v(v: Option<V>) -> bool {
    match v {
        Some(V::Str(s)) => light(&s),
        _ => false,
    }
}
const R168: &str = "❍❏❐❒▣◽◾";

#[allow(clippy::too_many_arguments)]
pub fn classify_blocks(
    elems: &V,
    body_size: f64,
    body_bold: f64,
    cands: &mut Cands,
    toc: &[(f64, f64)],
    page_body: Option<f64>,
    tstyles: Option<&[(f64, f64)]>,
    after: &[V],
    toc_labels: Option<&[(f64, f64)]>,
    top: bool,
    before: Option<V>,
    tab: Option<Bb>,
) {
    let es = elems.seq();
    mark_bands(&es);
    for i in 0..es.len() {
        let e = &es[i];
        let t = ty(e);
        if t == "box" {
            let mut aft: Vec<V> = es[std::cmp::min(i + 1, es.len())..std::cmp::min(i + 3, es.len())].to_vec();
            aft.extend(after.iter().cloned());
            let bef = if i > 0 { Some(es[i - 1].clone()) } else { before.clone() };
            classify_blocks(&e.g("kids"), body_size, body_bold, cands, toc, page_body, tstyles, &aft, toc_labels, false, bef, Some(e.bx("bbox")));
            continue;
        }
        if t != "text" {
            continue;
        }
        if e.tr("fnote") || e.tr("eq") {
            e.setk("role", st("paragraph"));
            continue;
        }
        let lines = e.gl("lines");
        let eb = e.bx("bbox");
        if !toc.is_empty() && lines.len() == 1 {
            let cy = (eb[1] + eb[3]) / 2.0;
            if toc.iter().any(|&(a, b)| a - 1.0 <= cy && cy <= b + 1.0) {
                e.setk("role", st("paragraph"));
                e.setk("toc", V::Bool(true));
                continue;
            }
        }
        if let Some(ts) = tstyles {
            if !ts.is_empty() && role(e) != "caption" {
                let tt = strip(&lines_join(e)).to_string();
                let sz = maxsz(&lines);
                let wt = minwt(&lines);
                if toc_re(&tt) || (lines.len() <= 2 && clen(&tt) <= 100 && (numbering_kind(&tt).is_some() || list_marker(&tt).is_some()) && ts.iter().any(|&(a, b)| (sz - a).abs() <= 0.6 && (wt - b).abs() <= 150.0)) {
                    e.setk("role", st("paragraph"));
                    e.setk("toc", V::Bool(true));
                    continue;
                }
            }
        }
        if let Some(tl) = toc_labels {
            if !tl.is_empty() && role(e) != "caption" && lines.len() <= 2 {
                let cy = (eb[1] + eb[3]) / 2.0;
                if tl.iter().any(|&(a, b)| a < cy && cy < b) {
                    e.setk("role", st("paragraph"));
                    e.setk("toc", V::Bool(true));
                    continue;
                }
            }
        }
        let mut text = lines[0].st("text").to_string();
        if role(e) == "caption" {
            let nb: Vec<V> = [i as i64 - 1, i as i64 + 1].iter().filter(|&&j| 0 <= j && (j as usize) < es.len() && ty(&es[j as usize]) == "figure").map(|&j| es[j as usize].clone()).collect();
            e.setk("link", if nb.is_empty() { V::None } else { nb[0].clone() });
            continue;
        }
        if is_caption_text(&text) && (clen(&lines_join(e)) <= 320 || lines.len() <= 12) {
            let nb: Vec<V> = [i as i64 - 1, i as i64 + 1].iter().filter(|&&j| 0 <= j && (j as usize) < es.len()).map(|&j| es[j as usize].clone()).collect();
            if nb.iter().any(|x| ty(x) == "table" || ty(x) == "figure") {
                e.setk("role", st("caption"));
                let mut tgt = V::None;
                if i + 1 < es.len() && (ty(&es[i + 1]) == "table" || ty(&es[i + 1]) == "figure") {
                    tgt = es[i + 1].clone();
                } else if i >= 1 && (ty(&es[i - 1]) == "table" || ty(&es[i - 1]) == "figure") {
                    tgt = es[i - 1].clone();
                }
                e.setk("link", tgt);
                continue;
            }
        }
        let mut info: Option<V> = heading_candidate(e, body_size, body_bold, page_body);
        if info.is_none() && hc("pdfcapsub") {
            info = r165_capsub(&es, i, e, body_size);
        }
        if let Some(inf) = &info {
            info = r162_filter(&es, i, e, inf, body_size, body_bold, page_body, after);
        }
        if let Some(inf) = &info {
            if !inf.tr("nk") && e.tr("band") && numbering_kind(strip(&lines_join(e))).is_none() {
                info = None;
            }
        }
        if let Some(inf) = &info {
            if inf.tr("itlabel") {
                let nx = es.get(i + 1);
                let nt = match nx {
                    Some(n) if ty(n) == "text" => strip(&lines_join(n)).to_string(),
                    _ => String::new(),
                };
                let short = hc("pdfitshort") && nx.is_some() && nx.unwrap().gl("lines").len() == 1 && 8 <= clen(&nt) && clen(&nt) < 40 && pyre::is_match(r"[A-ZÀ-Þ]", &nt) && split_ws(&nt).len() >= 2;
                if !(!nt.is_empty() && (clen(&nt) >= 40 || short) && pyre::is_search("[.!?][\"\u{201d}\u{2019})]?$", &nt) && list_marker(&nt).is_none()) {
                    info = None;
                }
            }
        }
        if let Some(inf) = &info {
            if inf.tr("fb") && !nk_of(inf).map_or(false, |k| ["part", "chapter", "section", "subsec", "article", "chapnum"].contains(&k.as_str())) && !leads_content(&es, i, e, after) {
                info = None;
            }
        }
        let col0 = lines[0].get("color");
        if let Some(inf) = &info {
            if inf.tr("accent") && !(on_tab(tab, i, e) && light_v(col0.clone())) && !(leads_content(&es, i, e, after) && !colour_run(&es, i, e)) {
                info = None;
            }
        }
        if let Some(inf) = &info {
            if inf.tr("accent") && light_v(col0.clone()) && !(beside_value(&es, i, e) || on_tab(tab, i, e) || tab_label(&es, i, e, after) || scoped_label(&es, i, e, body_size, body_bold, page_body, before.as_ref())) {
                info = None;
            }
        }
        if let Some(inf) = &info {
            if inf.tr("accent") && light_v(col0.clone()) && tab_label(&es, i, e, after) && !beside_value(&es, i, e) {
                inf.setk("tab", V::Bool(true));
            }
        }
        if info.is_none() {
            info = numbered_title(&es, i, e, body_size, body_bold, page_body);
        }
        if let Some(inf) = &info {
            let tt = strip(&lines_join(e)).to_string();
            let big = maxsz(&lines) >= body_size * 1.12;
            if not_title_text(&tt, big) {
                info = None;
            } else if hc("pdfcaphead") && !big && (is_caption_text(&tt) || pyre::is_match(r"^\s*(?:[图圖図表]|图表|図表|写真)\s*\d+(?:[.\-]\d+)*(?:\s*[.:：、)]|\s+\S)", &tt)) {
                info = None;
            } else if hc("pdfeqline") && !info.as_ref().unwrap().tr("nk") && !info.as_ref().unwrap().tr("bold") && pyre::is_search(r"(?:^|\s)[^\W\d_][\w']{0,2}(?:\([^()]{1,6}\))?\s*=\s", &tt) && numbering_kind(&tt).is_none() {
                info = None;
            } else if !big && !inf.tr("nk") && numbering_kind(&tt).is_none() && wraps_on(&es, i, e, body_size) {
                info = None;
            } else if pyre::is_match(r"^\s*(?:[*※]|ㅇ\s|-\s)", &tt) || (hc("pdfdotwrap") && tt.chars().next().map_or(false, |c| DOTS.contains(c))) {
                info = None;
            } else if (inf.tr("fb") || (!big && !inf.tr("nk") && numbering_kind(&tt).is_none())) && field_row(&es, i, e) {
                info = None;
            }
        }
        if let Some(inf) = &info {
            if !inf.tr("nk") && lines.len() == 1 && hc("pdftabcap") && lines[0].f("size") < 1.12 * body_size && pyre::is_match(r"^\s*[<〈＜].{2,60}[>〉＞]\s*$", &lines[0].st("text"))
                && es.get(i + 1).map_or(true, |x| ty(x) != "text") {
                e.setk("cap*", V::Bool(true));
            }
        }
        if let Some(inf) = &info {
            if !inf.tr("nk") && lines.len() == 1 && es.get(i + 1).map_or(false, |x| ty(x) == "table") && hc("pdftabcap") {
                let l = &lines[0];
                let (lb, tb, lsz) = (l.bx("bbox"), es[i + 1].bx("bbox"), l.f("size"));
                let d = tb[1] - lb[3];
                if lsz < 1.12 * body_size
                    && numbering_kind(&l.st("text")).is_none()
                    && 0.0 <= d
                    && d <= 1.5 * lsz
                    && ((lb[0] + lb[2]) - (tb[0] + tb[2])).abs() <= 0.06 * (tb[2] - tb[0])
                    && lb[0] >= tb[0] + 2.0 * lsz
                {
                    e.setk("cap*", V::Bool(true));
                }
            }
        }
        if let Some(inf) = info {
            e.setk("role", st("heading"));
            e.setk("hinfo", inf.clone());
            cands.push((e.clone(), inf));
            continue;
        }
        let mut mk = list_marker(&text);
        if mk.is_none() && hc("pdflistglyph2") && (text.is_empty() || R168.contains(text.chars().next().unwrap())) && r168_glyph_parent(&es, i, e) {
            let g0 = text.chars().next().unwrap();
            let pg = char::from_u32(0xF0F0 + R168.chars().position(|c| c == g0).unwrap() as u32).unwrap();
            let nt = format!("{}{}", pg, csl(&text, 1, None));
            lines[0].setk("text", st(&nt));
            text = nt;
            mk = list_marker(&text);
        }
        if mk.is_some() && lines.len() == 1 {
            mk = item_marker(&text);
        }
        if let Some(m) = &mk {
            if is_bullet_char(m.chars().next().unwrap()) && lines.len() == 1 && formula_bit(&csl(&text, clen(m) as i64, None)) {
                mk = None;
            }
        }
        if mk.as_deref() == Some("\u{203b}") && hc("pdfnotepar") {
            let note = |j: i64| 0 <= j && (j as usize) < es.len() && ty(&es[j as usize]) == "text" && lstrip(&es[j as usize].gl("lines")[0].st("text")).starts_with('\u{203b}');
            if !note(i as i64 - 1) && !note(i as i64 + 1) {
                mk = None;
            }
        }
        if let Some(m) = mk {
            e.setk("role", st("list item"));
            e.setk("mkind", marker_kind(&m).map_or(V::None, |s| st(&s)));
            if matches!(m.as_str(), "☐" | "☑" | "☒") && hc("pdfcheckbox") {
                e.setk("mkind", st("bullet:\u{2610}"));
            }
            continue;
        }
        e.setk("role", st("paragraph"));
    }
    if hc("pdflabelpair") {
        label_pairs(&es, cands);
    }
    if hc("pdfsigline") {
        signature_lines(&es, cands);
    }
    demote_lone_letter_items(&es);
    demote_heading_series(&es, cands);
    demote_bold_runs(&es, cands, body_size, page_body);
    promote_outdented_titles(&es, cands);
    figure_titles(&es, cands);
    list_heads(&es, cands, top);
    if hc("pdfboxhead") {
        r169_box_heads(&es, cands);
    }
    if hc("pdfsubhead") {
        subhead_labels(&es, cands);
    }
    if hc("pdfsecrun") {
        section_label_runs(&es, cands);
    }
}

const R169_TOP: &str = "□■◆◇▣❏❑◼◻";
const R169_LOW: &str = "○●◎ㅇ-•·∙▪▫‣*";
fn in_set(s: &str, set: &str) -> bool {
    match s.chars().next() {
        None => true,
        Some(c) => set.contains(c),
    }
}
fn r169_box_heads(elems: &[V], cands: &mut Cands) {
    for (i, e) in elems.iter().enumerate() {
        if ty(e) != "text" || role(e) != "list item" || e.gl("lines").len() != 1 {
            continue;
        }
        let el = e.gl("lines");
        let t = strip(&el[0].st("text")).to_string();
        if !in_set(&t, R169_TOP) {
            continue;
        }
        let body = strip(&csl(&t, 1, None)).to_string();
        if body.is_empty() || clen(&body) > 40 || sent_end(&t) || body.chars().any(|c| ":;,".contains(c)) || not_title_text(&t, false) {
            continue;
        }
        let Some(n) = elems.get(i + 1) else { continue };
        if ty(n) != "text" || role(n) != "list item" {
            continue;
        }
        let nt = strip(&n.gl("lines")[0].st("text")).to_string();
        let eb = e.bx("bbox");
        if !in_set(&nt, R169_LOW) || n.bx("bbox")[0] < eb[0] - 0.5 * el[0].f("size") {
            continue;
        }
        let mut nested = false;
        let mut q = i as i64 - 1;
        while q >= 0 {
            let pv = &elems[q as usize];
            if ty(pv) != "text" || role(pv) != "list item" {
                break;
            }
            if pv.bx("bbox")[0] < eb[0] - 0.5 * el[0].f("size") {
                nested = true;
                break;
            }
            q -= 1;
        }
        if nested {
            continue;
        }
        let info = dd(vec![("size", max_size_v(&el)), ("bold", V::Bool(el[0].fo("weight", 400.0) >= 600.0)), ("nk", e.get("mkind").unwrap_or(V::None)), ("boxlabel", V::Bool(true))]);
        e.setk("role", st("heading"));
        e.setk("hinfo", info.clone());
        cands.push((e.clone(), info));
    }
}
fn max_size_v(lines: &[V]) -> V {
    let mut best = lines[0].g("size");
    for l in lines {
        if num(&l.g("size")) > num(&best) {
            best = l.g("size");
        }
    }
    best
}
fn label_text(e: &V) -> String {
    strip(&lines_join(e)).to_string()
}
fn short_label(e: &V, mk: &str) -> bool {
    let t = label_text(e);
    let body = strip(&csl(&t, clen(mk) as i64, None)).to_string();
    if e.gl("lines").len() != 1 || body.is_empty() || clen(&body) > 40 || sent_end(&t) || body.chars().any(|c| ":;,".contains(c)) {
        return false;
    }
    !not_title_text(&t, false)
}
fn promote_label(e: &V, cands: &mut Cands) {
    let t = label_text(e);
    let el = e.gl("lines");
    let nk = match numbering_kind(&t) {
        Some(k) => st(k),
        None => match e.get("mkind") { Some(V::Str(s)) => V::Str(s), _ => V::None },
    };
    let info = dd(vec![("size", max_size_v(&el)), ("bold", V::Bool(el[0].fo("weight", 400.0) >= 600.0)), ("nk", nk)]);
    e.setk("role", st("heading"));
    e.setk("hinfo", info.clone());
    cands.push((e.clone(), info));
}
fn mkind_s(e: &V) -> Option<String> {
    match e.get("mkind") {
        Some(V::Str(s)) => Some(s.to_string()),
        _ => None,
    }
}
fn in_clause(elems: &[V], i: usize) -> bool {
    let mut q = i as i64 - 1;
    let lo = std::cmp::max(-1, i as i64 - 40);
    while q > lo {
        let mut p = elems[q as usize].clone();
        q -= 1;
        if ty(&p) == "box" && p.get("kids").map_or(0, |k| k.ll()) == 1 {
            p = p.gl("kids")[0].clone();
        }
        if ty(&p) != "text" {
            return false;
        }
        let t = label_text(&p);
        let mk = list_marker(&t);
        let k = mk.as_ref().and_then(|m| marker_kind(m));
        if matches!(k.as_deref(), Some("num.") | Some("han.") | Some("hanth") | Some("phan")) || k.clone().unwrap_or_default().starts_with("han") {
            continue;
        }
        return k.as_deref() == Some("circ");
    }
    false
}
fn subhead_labels(elems0: &[V], cands: &mut Cands) {
    let elems: Vec<V> = elems0
        .iter()
        .map(|x| if ty(x) == "box" && x.get("kids").map_or(0, |k| k.ll()) == 1 && ty(&x.gl("kids")[0]) == "text" { x.gl("kids")[0].clone() } else { x.clone() })
        .collect();
    for i in 0..elems.len() {
        let e = &elems[i];
        if !is_item(e) || mkind_s(e).as_deref() != Some("num.") {
            continue;
        }
        let t = label_text(e);
        let Some(mk) = list_marker(&t) else { continue };
        if !short_label(e, &mk) {
            continue;
        }
        if hc("pdfclauseitem") && in_clause(&elems, i) {
            continue;
        }
        let mut nxt: Option<V> = None;
        for x in elems.iter().skip(i + 1).take(2) {
            if ty(x) != "text" {
                break;
            }
            if x.bx("bbox")[1] < e.bx("bbox")[3] - 1.0 {
                continue;
            }
            nxt = Some(x.clone());
            break;
        }
        let Some(nxt) = nxt else { continue };
        if role(&nxt) != "heading" || !nxt.g("hinfo").tr("nk") {
            continue;
        }
        let nm = list_marker(&label_text(&nxt));
        let Some(nm) = nm else { continue };
        let nk_h = nk_of(&nxt.g("hinfo")).unwrap_or_default();
        if marker_kind(&nm) == mkind_s(e) || !marker_is_initial(&nm) || !nk_h.starts_with("han") {
            continue;
        }
        promote_label(e, cands);
        let sty = style(&e.gl("lines")[0]);
        let mut q = i as i64 - 1;
        while q >= 0 {
            let p = &elems[q as usize];
            q -= 1;
            if ty(p) != "text" {
                continue;
            }
            let pm = match p.get("mkind") { Some(V::Str(s)) => Some(s.to_string()), Some(_) => None, None => list_marker(&label_text(p)).and_then(|m| marker_kind(&m)) };
            if role(p) == "heading" && pm == mkind_s(e) {
                break;
            }
            if !is_item(p) || mkind_s(p) != mkind_s(e) {
                continue;
            }
            if (p.bx("bbox")[0] - e.bx("bbox")[0]).abs() > 1.5 * e.gl("lines")[0].f("size") {
                break;
            }
            if let Some(pm) = list_marker(&label_text(p)) {
                let ps = style(&p.gl("lines")[0]);
                if short_label(p, &pm) && ps.0 == sty.0 && ps.1 == sty.1 {
                    promote_label(p, cands);
                }
            }
        }
    }
}
pub fn marker_value(mk: &str) -> Option<i64> {
    if mk.is_empty() || cfg().bullet.contains(mk.chars().next().unwrap()) {
        return None;
    }
    if let Some(m) = pyre::s_groups(r"\d+", mk) {
        return Some(dec_int(m[0].as_ref().unwrap()));
    }
    let c = csl(mk.trim_matches(|c| "(). ".contains(c)), 0, Some(1));
    if let Some(ch) = c.chars().next() {
        if let Some(p) = "가나다라마바사아자차카타파하".chars().position(|x| x == ch) {
            return Some(p as i64 + 1);
        }
    }
    let o = mk.chars().next().unwrap() as i64;
    if (0x2460..=0x2473).contains(&o) {
        return Some(o - 0x2460 + 1);
    }
    if (0x3251..=0x325f).contains(&o) {
        return Some(o - 0x3251 + 21);
    }
    if (0x2474..=0x2487).contains(&o) {
        return Some(o - 0x2474 + 1);
    }
    None
}
fn section_label_runs(elems: &[V], cands: &mut Cands) {
    let mut groups: Vec<(String, Vec<usize>)> = vec![];
    for (i, e) in elems.iter().enumerate() {
        if is_item(e) {
            if let Some(k) = mkind_s(e) {
                if k == "num." || k == "han." {
                    match groups.iter_mut().find(|g| g.0 == k) {
                        Some(g) => g.1.push(i),
                        None => groups.push((k, vec![i])),
                    }
                }
            }
        }
    }
    for (_kind, idx) in &groups {
        let mut run: Vec<usize> = vec![];
        for &i in idx {
            let e = &elems[i];
            let t = label_text(e);
            let mk = list_marker(&t);
            let Some(mk) = mk else { continue };
            if !short_label(e, &mk) {
                continue;
            }
            if !run.is_empty() && (e.bx("bbox")[0] - elems[run[0]].bx("bbox")[0]).abs() > 1.5 * e.gl("lines")[0].f("size") {
                continue;
            }
            run.push(i);
        }
        if run.len() < 2 {
            continue;
        }
        let vals: Vec<Option<i64>> = run.iter().map(|&i| list_marker(&label_text(&elems[i])).and_then(|m| marker_value(&m))).collect();
        if vals.iter().any(|v| v.is_none()) || vals[0] != Some(1) || !vals.iter().enumerate().all(|(k, v)| *v == Some(k as i64 + 1)) {
            continue;
        }
        let mut ok = true;
        let mut ends: Vec<usize> = run[1..].to_vec();
        ends.push(elems.len());
        for (&a, &b) in run.iter().zip(ends.iter()) {
            let mut seg: Vec<V> = vec![];
            for x in &elems[a + 1..b] {
                if ty(x) != "text" {
                    if !seg.is_empty() {
                        break;
                    }
                    continue;
                }
                if role(x) == "heading" {
                    break;
                }
                if x.bx("bbox")[1] >= elems[a].bx("bbox")[3] - 1.0 {
                    seg.push(x.clone());
                }
            }
            if seg.is_empty() {
                ok = false;
                break;
            }
            let sent = seg.iter().any(|x| (sent_end(&label_text(x)) && clen(&label_text(x)) >= 20) || x.gl("lines").len() >= 2);
            if !sent {
                ok = false;
                break;
            }
            let la = &elems[a];
            let s0 = style(&la.gl("lines")[0]);
            let s1 = style(&seg[0].gl("lines")[0]);
            if !(seg[0].bx("bbox")[0] >= la.bx("bbox")[0] + 0.5 * la.gl("lines")[0].f("size") || !(s1.0 == s0.0 && s1.1 == s0.1)) {
                ok = false;
                break;
            }
        }
        if !ok {
            continue;
        }
        let sty: Vec<(i64, bool)> = run.iter().map(|&i| { let s = style(&elems[i].gl("lines")[0]); (s.0, s.1) }).collect();
        let mut uniq = sty.clone();
        uniq.dedup();
        let distinct: HashSet<(i64, bool)> = sty.iter().copied().collect();
        if distinct.len() != 1 {
            continue;
        }
        for &i in &run {
            if role(&elems[i]) != "heading" {
                promote_label(&elems[i], cands);
            }
        }
    }
}
const ITEM_KINDS: &[&str] = &["num.", "num)", "pnum", "han.", "han)", "phan", "circ", "circhan"];

fn figure_titles(elems: &[V], cands: &mut Cands) {
    let mut drop: HashSet<usize> = HashSet::new();
    let mut top = 0.0f64;
    let mut any_text = false;
    for x in elems {
        if ty(x) == "text" {
            for l in x.gl("lines") {
                let s = l.f("size");
                if !any_text || s > top {
                    top = s;
                }
                any_text = true;
            }
        }
    }
    for k in 0..elems.len().saturating_sub(1) {
        let (e, f) = (&elems[k], &elems[k + 1]);
        if ty(e) != "text" || role(e) != "heading" || ty(f) != "figure" || e.gl("lines").len() > 2 {
            continue;
        }
        let el = e.gl("lines");
        if maxsz(&el) >= top - 0.5 || !elems[..k].iter().any(|x| ty(x) == "text") {
            let fb = f.bx("bbox");
            let lab = elems.iter().filter(|x| ty(x) == "text" && !x.ptr_eq(e) && x.bx("bbox")[1] >= fb[1] - 2.0 && x.bx("bbox")[3] <= fb[3] + 2.0 && clen(&lines_join(x)) <= 24 && x.gl("lines").len() == 1).count();
            if lab < 3 {
                continue;
            }
        }
        let t = strip(&lines_join(e)).to_string();
        if numbering_kind(&t).is_some() || list_marker(&t).is_some() {
            continue;
        }
        let (eb, fb) = (e.bx("bbox"), f.bx("bbox"));
        let fw = fb[2] - fb[0];
        let ll = el.last().unwrap().bx("bbox");
        let lh = pmax(1.0, ll[3] - ll[1]);
        let (ce, cf) = ((eb[0] + eb[2]) / 2.0, (fb[0] + fb[2]) / 2.0);
        if fw > 0.0 && 0.0 <= fb[1] - eb[3] && fb[1] - eb[3] <= 2.5 * lh && eb[2] - eb[0] < 0.8 * fw && (ce - cf).abs() <= 0.1 * fw && eb[0] > fb[0] + 0.03 * fw {
            e.setk("role", st("caption"));
            e.setk("link", f.clone());
            e.pop("hinfo");
            drop.insert(pid(e));
        }
    }
    let figs: Vec<&V> = elems.iter().filter(|x| ty(x) == "figure").collect();
    for e in elems {
        if ty(e) != "text" || role(e) != "heading" || drop.contains(&pid(e)) {
            continue;
        }
        let t = strip(&lines_join(e)).to_string();
        if numbering_kind(&t).is_some() {
            continue;
        }
        let eb = e.bx("bbox");
        let el = e.gl("lines");
        let sz = maxsz(&el);
        for f in &figs {
            let fb = f.bx("bbox");
            let m = pmax(3.0 * sz, 0.25 * (fb[2] - fb[0]));
            if eb[1] >= fb[1] - 0.25 * sz && eb[3] <= fb[3] + 0.25 * sz && eb[0] >= fb[0] - m && eb[2] <= fb[2] + m && maxsz(&el) < top - 0.5 {
                e.setk("role", st("paragraph"));
                e.pop("hinfo");
                drop.insert(pid(e));
                break;
            }
        }
    }
    if !drop.is_empty() {
        cands.retain(|c| !drop.contains(&pid(&c.0)));
    }
}

fn promote_outdented_titles(elems: &[V], cands: &mut Cands) {
    let tx: Vec<usize> = elems.iter().enumerate().filter(|(_, e)| ty(e) == "text").map(|(k, _)| k).collect();
    for (n_, &k) in tx.iter().enumerate() {
        let e = &elems[k];
        if role(e) != "list item" || !mkind_s(e).map_or(false, |m| ITEM_KINDS.contains(&m.as_str())) || e.gl("lines").len() != 1 {
            continue;
        }
        let el = e.gl("lines");
        let t = strip(&el[0].st("text")).to_string();
        if clen(&t) > 60 || sent_end(&t) || t.ends_with([':', ',', ';']) {
            continue;
        }
        if n_ + 1 >= tx.len() || tx[n_ + 1] != k + 1 {
            continue;
        }
        let nx = &elems[k + 1];
        let pv = if n_ > 0 { Some(&elems[tx[n_ - 1]]) } else { None };
        if role(nx) != "paragraph" || pv.map_or(false, |p| role(p) == "list item") {
            continue;
        }
        let sz = el[0].f("size");
        let eb = e.bx("bbox");
        let nb = nx.bx("bbox");
        let lh = pmax(1.0, eb[3] - eb[1]);
        if !(nb[0] < eb[0] - 0.5 * sz && 0.0 <= nb[1] - eb[3] && nb[1] - eb[3] <= 2.5 * lh) {
            continue;
        }
        let nxl = nx.gl("lines");
        if nxl.len() < 2 && clen(&nxl[0].st("text")) < 2 * clen(&t) {
            continue;
        }
        let nk = match numbering_kind(&t) {
            Some(k) => st(k),
            None => e.g("mkind"),
        };
        let info = dd(vec![("size", el[0].g("size")), ("bold", V::Bool(el[0].fo("weight", 400.0) >= 600.0)), ("nk", nk)]);
        e.setk("role", st("heading"));
        e.setk("hinfo", info.clone());
        e.pop("mkind");
        cands.push((e.clone(), info));
    }
}

fn demote_to_item(e: &V, kind: Option<String>, drop: &mut HashSet<usize>) {
    e.setk("role", st("list item"));
    e.setk("mkind", kind.map_or(V::None, |s| st(&s)));
    e.pop("hinfo");
    drop.insert(pid(e));
}
fn demote_heading_series(elems: &[V], cands: &mut Cands) {
    let mut groups: Vec<Vec<(usize, String, i64)>> = vec![];
    let mut cur: Vec<(usize, String, i64)> = vec![];
    for (k, e) in elems.iter().enumerate() {
        if ty(e) != "text" {
            if cur.len() >= 2 {
                groups.push(std::mem::take(&mut cur));
            }
            cur.clear();
            continue;
        }
        let t = strip(&lines_join(e)).to_string();
        let mk = list_marker(&t);
        let kind = mk.as_ref().and_then(|m| marker_kind(m));
        let v = mk.as_ref().and_then(|m| marker_value(m));
        let r = role(e);
        if !kind.as_deref().map_or(false, |k| ITEM_KINDS.contains(&k)) || v.is_none() || !(r == "heading" || r == "list item") {
            if cur.len() >= 2 {
                groups.push(std::mem::take(&mut cur));
            }
            cur.clear();
            continue;
        }
        cur.push((k, kind.unwrap(), v.unwrap()));
    }
    if cur.len() >= 2 {
        groups.push(cur);
    }
    let mut drop: HashSet<usize> = HashSet::new();
    for g in &groups {
        let mut bykind: Vec<((String, i64, i64), Vec<(usize, i64)>)> = vec![];
        for (k, kind, v) in g {
            let e = &elems[*k];
            let l0 = &e.gl("lines")[0];
            let key = (kind.clone(), round0(l0.f("size")), round0(e.bx("bbox")[0] / pmax(1.0, 0.5 * l0.f("size"))));
            match bykind.iter_mut().find(|b| b.0 == key) {
                Some(b) => b.1.push((*k, *v)),
                None => bykind.push((key, vec![(*k, *v)])),
            }
        }
        for (key, seq) in &bykind {
            let kind = &key.0;
            if seq.len() < 2 {
                continue;
            }
            let heads: Vec<usize> = seq.iter().filter(|(k, _)| role(&elems[*k]) == "heading").map(|(k, _)| *k).collect();
            if heads.is_empty() {
                continue;
            }
            if !seq.windows(2).all(|w| w[1].1 == w[0].1 + 1) {
                continue;
            }
            let mut gaps_ok = true;
            for w in seq.windows(2) {
                let (ka, kb) = (w[0].0, w[1].0);
                let (a, b) = (&elems[ka], &elems[kb]);
                let al = a.gl("lines");
                let ll = al.last().unwrap().bx("bbox");
                let lh = pmax(1.0, ll[3] - ll[1]);
                let prev = if kb >= 1 { &elems[kb - 1] } else { a };
                let (bb, pb, ab) = (b.bx("bbox"), prev.bx("bbox"), a.bx("bbox"));
                if !(0.0 <= bb[1] - pb[3] && bb[1] - pb[3] <= 2.5 * lh) || bb[1] < ab[3] {
                    gaps_ok = false;
                    break;
                }
                for x in &elems[ka + 1..kb] {
                    let xl = x.gl("lines");
                    if x.bx("bbox")[0] < ab[0] + 0.5 * al[0].f("size") || xl.len() > 1 || clen(&xl[0].st("text")) > 80 {
                        gaps_ok = false;
                        break;
                    }
                }
                if !gaps_ok {
                    break;
                }
            }
            if !gaps_ok {
                continue;
            }
            for (k, _) in seq {
                let e = &elems[*k];
                if role(e) == "heading" {
                    demote_to_item(e, Some(kind.clone()), &mut drop);
                }
            }
            for (k, kd, _v) in g {
                let e = &elems[*k];
                if seq[0].0 < *k && *k < seq.last().unwrap().0 && role(e) == "heading" && e.bx("bbox")[0] > elems[seq[0].0].bx("bbox")[0] + 0.5 * e.gl("lines")[0].f("size") {
                    demote_to_item(e, Some(kd.clone()), &mut drop);
                }
            }
        }
    }
    for g in &groups {
        for w in g.windows(2) {
            let ((ka, kda, _), (kb, kdb, _)) = (&w[0], &w[1]);
            if *kb != ka + 1 || kda != kdb {
                continue;
            }
            let (a, b) = (&elems[*ka], &elems[*kb]);
            let al = a.gl("lines");
            let ll = al.last().unwrap().bx("bbox");
            let lh = pmax(1.0, ll[3] - ll[1]);
            let (ab, bb) = (a.bx("bbox"), b.bx("bbox"));
            if !(0.0 <= bb[1] - ab[3] && bb[1] - ab[3] <= 0.8 * lh) || bb[0] < ab[0] + 0.5 * al[0].f("size") {
                continue;
            }
            for e in [a, b] {
                if role(e) == "heading" {
                    let t = strip(&lines_join(e)).to_string();
                    demote_to_item(e, list_marker(&t).and_then(|m| marker_kind(&m)), &mut drop);
                }
            }
        }
    }
    let mut runs: Vec<Vec<V>> = vec![];
    let mut cur: Vec<V> = vec![];
    for e in elems {
        let t = if ty(e) == "text" { strip(&lines_join(e)).to_string() } else { String::new() };
        let r = role(e);
        if !t.is_empty() && "-–•·∙▪‣⁃".contains(t.chars().next().unwrap()) && list_marker(&t).is_some() && (r == "heading" || r == "list item") {
            if let Some(a) = cur.last() {
                let al = a.gl("lines");
                let ll = al.last().unwrap().bx("bbox");
                let lh = pmax(1.0, ll[3] - ll[1]);
                let eb = e.bx("bbox");
                if !(0.0 <= eb[1] - a.bx("bbox")[3] && eb[1] - a.bx("bbox")[3] <= 1.5 * lh) || (e.gl("lines")[0].f("size") - al[0].f("size")).abs() > 2.5 {
                    runs.push(std::mem::take(&mut cur));
                }
            }
            cur.push(e.clone());
        } else {
            runs.push(std::mem::take(&mut cur));
        }
    }
    runs.push(cur);
    for r in &runs {
        if r.len() < 2 {
            continue;
        }
        for e in r {
            if role(e) == "heading" {
                let t = strip(&lines_join(e)).to_string();
                demote_to_item(e, list_marker(&t).and_then(|m| marker_kind(&m)), &mut drop);
            }
        }
    }
    if !drop.is_empty() {
        cands.retain(|c| !drop.contains(&pid(&c.0)));
    }
}

fn demote_bold_runs(elems: &[V], cands: &mut Cands, body_size: f64, page_body: Option<f64>) {
    let rf = match page_body { Some(p) if p != 0.0 => p, _ => body_size };
    let plain = |e: &V| -> bool {
        if ty(e) != "text" || role(e) != "heading" || e.gl("lines").len() != 1 {
            return false;
        }
        let h = match e.get("hinfo") { Some(h) if h.truthy() => h, _ => dd(vec![]) };
        !h.tr("nk") && !h.tr("accent") && !h.tr("tab") && maxsz(&e.gl("lines")) < rf * 1.12
    };
    let mut i = 0;
    while i < elems.len() {
        if plain(&elems[i]) {
            let mut j = i;
            while j < elems.len() && plain(&elems[j]) {
                j += 1;
            }
            if j - i >= 3 {
                for e in &elems[i..j] {
                    e.setk("role", st("paragraph"));
                    e.pop("hinfo");
                    cands.retain(|c| !c.0.ptr_eq(e));
                }
            }
            i = j;
        } else {
            i += 1;
        }
    }
}

fn roman_val(s: &str) -> Option<i64> {
    ["i", "ii", "iii", "iv", "v", "vi", "vii", "viii", "ix", "x", "xi", "xii"].iter().position(|x| *x == s).map(|p| p as i64 + 1)
}
fn roman_step(m1: Option<&str>, m2: Option<&str>) -> bool {
    let (m1, m2) = roman_par(m1, m2);
    let a = roman_val(&lower(m1.unwrap_or("").trim_end_matches(['.', ')'])));
    let b = roman_val(&lower(m2.unwrap_or("").trim_end_matches(['.', ')'])));
    match (a, b) {
        (Some(a), Some(b)) => (a - b).abs() == 1 && s_islower(&csl(m1.unwrap(), 0, Some(1))) && s_islower(&csl(m2.unwrap(), 0, Some(1))),
        _ => false,
    }
}
pub fn roman_par<'a>(m1: Option<&'a str>, m2: Option<&'a str>) -> (Option<&'a str>, Option<&'a str>) {
    if let (Some(a), Some(b)) = (m1, m2) {
        if a.starts_with('(') && b.starts_with('(') && hc("pdfromanpar") {
            return (Some(&a[1..]), Some(&b[1..]));
        }
    }
    (m1, m2)
}
fn label_pairs(elems: &[V], cands: &mut Cands) {
    let lab = |e: &V| -> bool {
        if ty(e) != "text" || !(role(e) == "heading" || role(e) == "paragraph") {
            return false;
        }
        let ls = e.gl("lines");
        if ls.len() != 1 {
            return false;
        }
        let t = strip(&ls[0].st("text")).to_string();
        ls[0].fo("weight", 400.0) >= 600.0 && clen(&t) <= 24 && numbering_kind(&t).is_none() && list_marker(&t).is_none()
    };
    let val = |e: &V, p: &V| -> bool {
        if ty(e) != "text" || role(e) != "paragraph" {
            return false;
        }
        let ls = e.gl("lines");
        if ls.len() != 1 {
            return false;
        }
        let (l, a) = (&ls[0], &p.gl("lines")[0]);
        let t = strip(&l.st("text")).to_string();
        let (lb, ab, asz) = (l.bx("bbox"), a.bx("bbox"), a.f("size"));
        let d = lb[1] - ab[3];
        l.fo("weight", 400.0) < 600.0 && clen(&t) <= 60 && !sent_end(&t) && (l.f("size") - asz).abs() <= 0.12 * asz && (lb[0] - ab[0]).abs() <= 0.5 * asz && 0.0 <= d && d <= 1.2 * asz
    };
    let (mut i, n) = (0, elems.len());
    while i + 1 < n {
        let mut k = i;
        while k + 1 < n && lab(&elems[k]) && val(&elems[k + 1], &elems[k]) {
            k += 2;
        }
        if k - i >= 4 {
            for q in (i..k).step_by(2) {
                let e = &elems[q];
                if role(e) == "heading" {
                    e.setk("role", st("paragraph"));
                    e.pop("hinfo");
                    cands.retain(|c| !c.0.ptr_eq(e));
                }
            }
        }
        i = std::cmp::max(k, i + 1);
    }
}
pub fn issuer_line(laid: &Laid, cands: &mut Cands) {
    if laid.is_empty() || cands.is_empty() {
        return;
    }
    let flat: Vec<V> = laid[0].1.seq().into_iter().filter(|e| ty(e) != "figure").take(2).collect();
    if flat.len() < 2 || flat.iter().any(|e| ty(e) != "text" || role(e) != "heading" || e.get("hinfo").map_or(false, |h| h.is_dict() && h.tr("nk"))) {
        return;
    }
    let (al, bl) = (flat[0].gl("lines"), flat[1].gl("lines"));
    if al.len() == 1 && clen(strip(&al[0].st("text"))) <= 40 && maxsz(&bl) >= al[0].f("size") + 0.5 {
        let (sa, sb, p, q) = (al[0].f("size"), maxsz(&bl), flat[0].bx("bbox"), flat[1].bx("bbox"));
        if sa >= 0.85 * sb && 0.0 <= q[1] - p[3] && q[1] - p[3] <= sb && ((p[0] + p[2] - q[0] - q[2]).abs() <= sb || (p[0] - q[0]).abs() <= 0.3 * sb) {
            let mut ls = al.clone();
            ls.extend(bl);
            flat[1].setk("lines", lst(ls));
            flat[1].setk("bbox", bbt(union_all(&[p, q]).unwrap()));
            cands.retain(|c| !c.0.ptr_eq(&flat[0]));
            let k = laid[0].1.seq().iter().position(|e| e.ptr_eq(&flat[0])).unwrap();
            list_del(&laid[0].1, k);
            return;
        }
        flat[0].setk("role", st("paragraph"));
        flat[0].pop("hinfo");
        cands.retain(|c| !c.0.ptr_eq(&flat[0]));
    }
}
fn head_text(e: &V) -> String {
    strip(&lines_join(e)).to_string()
}
fn letter_head(t: &str) -> Option<char> {
    if pyre::is_match(r"^([A-Z])(?:\.\d{1,2})*\.?\s+[^\W\d_]", t) { t.chars().next() } else { None }
}
pub fn off_margin_heads(laid: &Laid, cands: &mut Cands) {
    let on: HashSet<usize> = cands.iter().map(|c| pid(&c.0)).collect();
    let (mut left, mut off, mut first): (Vec<(f64, String)>, Vec<(V, f64, bool, String, i64, bool)>, bool) = (vec![], vec![], true);
    let letters: HashSet<char> = cands.iter().filter_map(|c| letter_head(&head_text(&c.0))).collect();
    for (pg, es, _) in laid {
        let elems = es.seq();
        let tx: Vec<V> = elems.iter().filter(|e| ty(e) == "text").cloned().collect();
        if tx.is_empty() || pg.f("w") > pg.f("h") {
            continue;
        }
        let px0 = tx.iter().map(|e| e.bx("bbox")[0]).fold(f64::INFINITY, pmin);
        let px1 = tx.iter().map(|e| e.bx("bbox")[2]).fold(f64::NEG_INFINITY, pmax);
        let gut = pg.get("gutter").filter(|g| g.truthy()).map(|g| (num(&g.seq()[0]), num(&g.seq()[3])));
        let pno = match pg.get("pno") { Some(V::Int(i)) => i, _ => 0 };
        let mut above = false;
        for (k, e) in elems.iter().enumerate() {
            if ty(e) != "text" {
                continue;
            }
            if on.contains(&pid(e)) {
                let (b, ls, t) = (e.bx("bbox"), e.gl("lines"), head_text(e));
                let sz = maxsz(&ls);
                let (mut x0, mut x1) = (px0, px1);
                if let Some((gx, r0)) = gut {
                    if b[0] >= gx - 1.0 {
                        x0 = gx;
                    } else if b[2] <= r0 + 1.0 {
                        x1 = r0;
                    }
                }
                if b[0] - x0 <= 0.5 * sz {
                    left.push((sz, t));
                } else if !first && ls.len() == 1 && b[0] - x0 >= 3.0 * sz && !e.get("hinfo").map_or(false, |h| h.is_dict() && h.tr("nk"))
                    && !(letters.len() >= 2 && letter_head(&t).is_some())
                    && ((b[0] + b[2] - x0 - x1).abs() <= 2.0 * sz || (b[2] - x1).abs() <= 0.5 * sz) {
                    let nx = elems.get(k + 1).map_or(false, |x| ty(x) != "text");
                    let ok = above || (nx && (is_caption_text(&t) || pyre::is_search_i(r"^\s*[<〈＜《\[［【〔(（].*[>〉＞》\]］】〕)）]\s*$|[(（]\s*(?:단위|unit)\b[^)）]*[)）]\s*$", &t)));
                    off.push((e.clone(), sz, ls[0].fo("weight", 400.0) >= 600.0, t, pno, ok));
                }
                above = true;
            }
            first = false;
        }
    }
    if left.iter().map(|x| &x.1).collect::<HashSet<_>>().len() < 3 {
        return;
    }
    let top = left.iter().map(|x| x.0).fold(f64::NEG_INFINITY, pmax);
    for (e, sz, bold, t, pno, ok) in &off {
        let n = off.iter().filter(|o| (o.1 - sz).abs() <= 0.3 && o.2 == *bold).map(|o| &o.3).collect::<HashSet<_>>().len();
        let c0 = t.chars().next();
        let twin = !c0.map_or(false, isalnum) && off.iter().any(|o| (o.1 - sz).abs() <= 0.3 && o.2 == *bold && o.4 == *pno && o.3.chars().next() == c0 && !o.5);
        if *ok && !twin && ((n == 1 && *sz <= top + 0.1) || (n == 2 && *sz < top - 0.3)) {
            drop_head(e, cands);
        }
    }
}
pub fn end_heads(laid: &Laid, cands: &mut Cands) {
    if cands.iter().map(|c| head_text(&c.0)).collect::<HashSet<_>>().len() < 3 {
        return;
    }
    let on: HashSet<usize> = cands.iter().map(|c| pid(&c.0)).collect();
    let (mut tail, mut n): (Vec<V>, usize) = (vec![], 0);
    for (pg, elems, _) in laid.iter().rev() {
        let es: Vec<V> = elems.seq().into_iter().filter(|e| !e.tr("fnote")).collect();
        for e in es.iter().rev() {
            if pg.f("w") > pg.f("h") || ty(e) != "text" || e.gl("lines").len() > 2 || clen(&head_text(e)) > 80 || n > 5 {
                return;
            }
            n += 1;
            if !on.contains(&pid(e)) {
                tail.push(e.clone());
                continue;
            }
            let mut cols: Vec<f64> = pg.get("textcols").filter(|c| c.truthy()).map_or(vec![], |c| c.seq().iter().map(|x| num(&x.seq()[0])).collect());
            if cols.is_empty() {
                cols.extend(pg.get("gutter").filter(|g| g.truthy()).map(|g| num(&g.seq()[0])));
            }
            let b0 = e.bx("bbox")[0];
            let lim = cols.iter().copied().filter(|x| *x <= b0 + 3.0).fold(-1e9, pmax);
            let x0 = es.iter().filter(|o| ty(o) == "text").map(|o| o.bx("bbox")[0]).filter(|x| *x >= lim - 3.0).fold(f64::INFINITY, pmin);
            let nk = e.get("hinfo").map_or(false, |h| h.is_dict() && h.tr("nk"));
            if nk || tail.last().map_or(false, |t| b0 - x0 < 3.0 * e.gl("lines")[0].f("size") || (t.bx("bbox")[0] - b0).abs() <= 3.0) {
                return;
            }
            drop_head(e, cands);
            tail.push(e.clone());
        }
    }
}
pub fn drop_captions(cands: &mut Cands) {
    let all: Vec<V> = cands.iter().map(|c| c.0.clone()).collect();
    for e in &all {
        if e.tr("cap*") {
            e.pop("cap*");
            drop_head(e, cands);
        }
    }
}
pub fn lead_labels(laid: &Laid, cands: &mut Cands, body_size: f64) {
    if body_size == 0.0 || cands.iter().filter(|c| c.1.f("size") >= body_size + 1.5).map(|c| head_text(&c.0)).collect::<HashSet<_>>().len() < 3 {
        return;
    }
    let ids: HashSet<usize> = cands.iter().map(|c| pid(&c.0)).collect();
    let mut near: HashMap<usize, (Option<V>, Option<V>)> = HashMap::new();
    fn walk(es: &[V], ids: &HashSet<usize>, near: &mut HashMap<usize, (Option<V>, Option<V>)>) {
        for (k, e) in es.iter().enumerate() {
            if ty(e) == "box" {
                walk(&e.gl("kids"), ids, near);
            } else if ids.contains(&pid(e)) {
                near.insert(pid(e), (if k > 0 { Some(es[k - 1].clone()) } else { None }, es.get(k + 1).cloned()));
            }
        }
    }
    for (_, es, _) in laid {
        walk(&es.seq(), &ids, &mut near);
    }
    let style = |e: &V| -> (i64, bool) { let ls = e.gl("lines"); (round0(maxsz(&ls) * 2.0), ls[0].fo("weight", 400.0) >= 600.0) };
    let all: Vec<(V, V)> = cands.iter().cloned().collect();
    let label = |e: &V, i: &V| -> bool {
        if e.gl("lines").len() != 1 || i.tr("nk") || i.f("size") > body_size + 0.6 {
            return false;
        }
        let t = head_text(e);
        t.ends_with([':', '：']) || t.matches(" | ").count() >= 2 || (pyre::is_match(r"^[^\W\d_][^\d:：|]{0,23}[:：]\s*\S", &t) && split_ws(t.split([':', '：']).next().unwrap()).len() <= 2)
    };
    let (labs, others): (Vec<(V, V)>, Vec<(V, V)>) = all.into_iter().partition(|(e, i)| label(e, i));
    let looks: Vec<(i64, bool)> = others.iter().map(|x| style(&x.0)).collect();
    for (e, _) in &labs {
        let (up, dn) = near.get(&pid(e)).cloned().unwrap_or((None, None));
        let t = head_text(e);
        let text = dn.map_or(false, |d| {
            ty(&d) == "text" && role(&d) == "paragraph" && (d.gl("lines").len() >= 2 || clen(&head_text(&d)) >= 50) && list_marker(&t).map_or(true, |m| m.is_empty())
                && !lstrip(&d.gl("lines")[0].st("text")).chars().next().map_or(false, islower_c)
        });
        let s = style(e);
        if text && looks.iter().filter(|l| **l == s).count() >= 2 && up.map_or(true, |u| ty(&u) == "text") && t.matches(" | ").count() < 2 {
            continue;
        }
        drop_head(e, cands);
    }
}
pub fn page_break_items(laid: &Laid, cands: &mut Cands, body_size: f64) {
    type P = (Option<String>, Option<i64>, String);
    let plain = |e: &V| -> Option<P> {
        if ty(e) != "text" || !matches!(role(e).as_str(), "heading" | "list item") {
            return None;
        }
        let ls = e.gl("lines");
        if ls.len() != 1 {
            return None;
        }
        let mk = list_marker(strip(&ls[0].st("text")))?;
        if mk.is_empty() || ls[0].fo("weight", 400.0) >= 600.0 || ls[0].f("size") > body_size + 0.6 {
            return None;
        }
        Some((marker_kind(&mk), marker_value(&mk), mk))
    };
    let goes_on = |p: &V, e: &V, a: &P, b: &P| -> bool {
        let (pl, el) = (p.gl("lines"), e.gl("lines"));
        let es = el[0].f("size");
        a.0 == b.0 && a.1.is_some() && b.1 == a.1.map(|v| v + 1) && (p.bx("bbox")[0] - e.bx("bbox")[0]).abs() <= es && (pl[0].f("size") - es).abs() <= 0.3
    };
    fn item(e: &V, kind: &Option<String>, cands: &mut Cands) {
        if role(e) == "heading" {
            drop_head(e, cands);
            e.setk("role", st("list item"));
            e.setk("mkind", kind.as_ref().map_or(V::None, |k| st(k)));
        }
    }
    let mut prev: Vec<V> = vec![];
    for (_, es, _) in laid {
        let cur: Vec<V> = es.seq().into_iter().filter(|e| ty(e) != "figure" && !e.tr("fnote")).collect();
        if cur.is_empty() {
            continue;
        }
        if !prev.is_empty() && ty(&prev[prev.len() - 1]) == "text" {
            let last = prev[prev.len() - 1].clone();
            if let (Some(a), Some(b)) = (plain(&last), plain(&cur[0])) {
                if role(&last) == "heading" && goes_on(&last, &cur[0], &a, &b) {
                    item(&last, &a.0, cands);
                }
            }
            let mut tail: Vec<V> = prev[prev.len().saturating_sub(8)..].to_vec();
            for e in &cur {
                let Some(k) = plain(e) else { break };
                let lt = tail[tail.len() - 1].clone();
                if role(&lt) != "list item" {
                    break;
                }
                if role(e) == "heading" {
                    let on = tail.iter().any(|p| role(p) == "list item" && plain(p).map_or(false, |q| goes_on(p, e, &q, &k)));
                    if !on && !(marker_is_initial(&k.2) && e.bx("bbox")[0] > lt.bx("bbox")[0] + 0.8 * e.gl("lines")[0].f("size")) {
                        break;
                    }
                    item(e, &k.0, cands);
                }
                tail.remove(0);
                tail.push(e.clone());
            }
        }
        prev = cur;
    }
}
fn signature_lines(elems: &[V], cands: &mut Cands) {
    let flat: Vec<V> = elems.iter().filter(|x| ty(x) != "figure").cloned().collect();
    for i in 1..flat.len() {
        let e = &flat[i];
        if ty(e) != "text" || role(e) != "heading" || e.gl("lines").len() != 1 {
            continue;
        }
        if let Some(h) = e.get("hinfo") {
            if h.is_dict() && h.tr("nk") {
                continue;
            }
        }
        let p = &flat[i - 1];
        if ty(p) != "text" || p.gl("lines").len() != 1 || !date_only(&p.gl("lines")[0].st("text")) {
            continue;
        }
        let (a, b) = (p.bx("bbox"), e.bx("bbox"));
        let sz = maxsz(&e.gl("lines"));
        let d = b[1] - a[3];
        if !(0.0 <= d && d <= 4.0 * sz) || (((a[0] + a[2]) - (b[0] + b[2])).abs() > 2.0 * sz && (a[2] - b[2]).abs() > sz) {
            continue;
        }
        if let Some(n) = flat.get(i + 1) {
            if !(ty(n) == "text" && role(n) == "heading") {
                continue;
            }
        }
        e.setk("role", st("paragraph"));
        e.pop("hinfo");
        cands.retain(|c| !c.0.ptr_eq(e));
    }
}
fn demote_lone_letter_items(elems: &[V]) {
    let texts: Vec<V> = elems.iter().filter(|e| ty(e) == "text").cloned().collect();
    for k in 0..texts.len() {
        let e = &texts[k];
        let mkd = mkind_s(e);
        if role(e) != "list item" || mkd.is_none() || !mkd.as_ref().unwrap().starts_with("lat") {
            continue;
        }
        let mkd = mkd.unwrap();
        let mk = list_marker(&e.gl("lines")[0].st("text"));
        let letters = pyre::findall(r"[A-Za-z]", mk.as_deref().unwrap_or(""));
        if letters.is_empty() {
            continue;
        }
        let c = lower(&letters[0]).chars().next().unwrap() as i64;
        let mut ok = false;
        for j in (if k >= 3 { k - 3 } else { 0 })..std::cmp::min(texts.len(), k + 4) {
            if j == k || role(&texts[j]) != "list item" || mkind_s(&texts[j]).as_deref() != Some(&mkd) {
                continue;
            }
            let m2 = list_marker(&texts[j].gl("lines")[0].st("text"));
            let l2 = pyre::findall(r"[A-Za-z]", m2.as_deref().unwrap_or(""));
            if !l2.is_empty() && (lower(&l2[0]).chars().next().unwrap() as i64 - c).abs() == 1 {
                ok = true;
                break;
            }
            if hc("pdfroman") && roman_step(mk.as_deref(), m2.as_deref()) {
                ok = true;
                break;
            }
        }
        if !ok && hc("pdfroman") && k + 1 < texts.len() && role(&texts[k + 1]) == "list item" && mkind_s(&texts[k + 1]).map_or(false, |m| !m.is_empty() && m != mkd) && mk.as_deref().map_or(false, marker_is_initial) {
            ok = true;
            e.setk("keep163", V::Bool(true));
        }
        if !ok && k > 0 && hc("pdfletsub") && mk.as_deref().map_or(false, marker_is_initial) {
            let pv = &texts[k - 1];
            let (pb, eb) = (pv.bx("bbox"), e.bx("bbox"));
            ok = role(pv) == "list item" && mkind_s(pv).as_deref() != Some(&mkd) && eb[0] > pb[0] + 0.8 * e.gl("lines")[0].f("size") && pb[1] < eb[1];
        }
        if !ok && k < 3 && hc("pdfletsub") {
            let tail: Vec<V> = with(|s| s.prev_tail[if s.prev_tail.len() > 8 { s.prev_tail.len() - 8 } else { 0 }..].to_vec());
            for q in &tail {
                if let Some(m2) = list_marker(&q.gl("lines")[0].st("text")) {
                    if marker_kind(&m2).as_deref() == Some(&mkd) {
                        let l2 = pyre::findall(r"[A-Za-z]", &m2);
                        if lower(&l2[0]).chars().next().unwrap() as i64 == c - 1 {
                            ok = true;
                        }
                    }
                }
            }
        }
        if !ok {
            e.setk("role", st("paragraph"));
            e.pop("mkind");
        }
    }
}

pub fn heads_in_run(run: &[V], cands: &mut Cands, only: Option<usize>) {
    for p in 0..run.len() {
        if only.is_some() && Some(p) != only {
            continue;
        }
        let k0v = run[p].g("mkind");
        let sub = &run[p + 1..];
        let k0: Option<String> = match &k0v { V::Str(s) => Some(s.to_string()), _ => None };
        if sub.is_empty() || k0.is_none() || k0.as_ref().unwrap().is_empty() || k0.as_ref().unwrap().starts_with("bullet") {
            continue;
        }
        let k0 = k0.unwrap();
        if run[p].tr("keep163") {
            continue;
        }
        let kid_v = sub[0].g("mkind");
        let kid: Option<String> = match &kid_v { V::Str(s) => Some(s.to_string()), _ => None };
        if kid.as_deref() == Some(&k0) || kid.is_none() || kid.as_ref().unwrap().is_empty() || kid.as_ref().unwrap().starts_with("bullet") {
            continue;
        }
        let kid = kid.unwrap();
        let mut n_kid = 0;
        for x in sub {
            if mkind_s(x).as_deref() != Some(&kid) {
                break;
            }
            n_kid += 1;
        }
        let text = strip(&lines_join(&run[p])).to_string();
        let nt = lines_join(&sub[0]);
        let others_all: Vec<&V> = run[..p].iter().chain(sub[n_kid..].iter()).collect();
        let siblings = n_kid >= 2 && !others_all.iter().any(|x| mkind_s(x).as_deref() == Some(&k0));
        let peers = others_all.iter().any(|x| mkind_s(x).as_deref() == Some(&k0));
        let definition = if peers { nt.contains(':') } else { nt.contains(':') || sent_end(&nt) };
        if peers && !definition {
            continue;
        }
        if peers {
            let others: Vec<&&V> = others_all.iter().filter(|x| mkind_s(x).as_deref() == Some(&k0)).collect();
            if others.iter().any(|x| {
                let j = lines_join(x);
                j.contains(':') || sent_end(&j)
            }) {
                continue;
            }
        }
        let starts = list_marker(&nt).map_or(false, |m| marker_is_initial(&m));
        let rl = run[p].gl("lines");
        if starts
            && sub[0].bx("bbox")[0] >= run[p].bx("bbox")[0] - 0.5 * rl[0].f("size")
            && (siblings || definition)
            && clen(&text) <= 40
            && rl.len() == 1
            && !sent_end(&text)
            && !text.contains(':')
        {
            if not_title_text(&text, false) {
                continue;
            }
            let nk = match numbering_kind(&text) { Some(k) => st(k), None => st(&k0) };
            let info = dd(vec![("size", max_size_v(&rl)), ("bold", V::Bool(rl[0].fo("weight", 400.0) >= 600.0)), ("nk", nk)]);
            run[p].setk("role", st("heading"));
            run[p].setk("hinfo", info.clone());
            cands.push((run[p].clone(), info));
        }
    }
}
pub fn cross_page_heads(pages: &[V], cands: &mut Cands) {
    let mut run: Vec<V> = vec![];
    for elems in pages {
        for e in elems.seq() {
            if is_item(&e) {
                run.push(e);
            } else if ty(&e) == "text" && role(&e) == "paragraph" {
                continue;
            } else if !run.is_empty() {
                heads_in_run(&run, cands, None);
                run.clear();
            }
        }
    }
    if !run.is_empty() {
        heads_in_run(&run, cands, None);
    }
}
pub fn flat_leaves(es: &[V], out: &mut Vec<V>) {
    for e in es {
        if ty(e) == "box" {
            flat_leaves(&e.gl("kids"), out);
        } else if ty(e) == "text" && e.tr("lines") {
            out.push(e.clone());
        }
    }
}
pub fn has_heading(es: &[V]) -> bool {
    for e in es {
        if ty(e) == "box" {
            if has_heading(&e.gl("kids")) {
                return true;
            }
        } else if ty(e) == "text" && role(e) == "heading" {
            return true;
        }
    }
    false
}
pub fn centred_title(laid: &Laid, cands: &mut Cands) {
    for (pg, elems, _) in laid {
        let es = elems.seq();
        let leaves: Vec<&V> = es.iter().filter(|e| ["text", "table", "figure", "box"].contains(&ty(e).as_str())).collect();
        if leaves.is_empty() {
            continue;
        }
        let (w, h) = (pg.get("w").map(|v| num(&v)).unwrap_or(0.0), pg.get("h").map(|v| num(&v)).unwrap_or(0.0));
        for (k, e) in leaves.iter().take(3).enumerate() {
            if ty(e) != "text" || role(e) != "paragraph" || e.tr("toc") {
                return;
            }
            let el = e.gl("lines");
            let t = strip(&lines_join(e)).to_string();
            let b = e.bx("bbox");
            if w != 0.0 && h != 0.0 && el.len() == 1 && 2 <= clen(&t) && clen(&t) <= 60 && !sent_end(&t) && !":：,;".contains(t.chars().last().unwrap()) && list_marker(&t).is_none() && !is_caption_text(&t) && !not_title_text(&t, false) && numbering_kind(&t).is_none() && ((b[0] + b[2]) / 2.0 - w / 2.0).abs() <= 0.05 * w && b[1] <= 0.4 * h && (b[2] - b[0]) <= 0.8 * w {
                if let Some(nx) = leaves.get(k + 1) {
                    if ty(nx) == "text" && role(nx) == "paragraph" && (nx.bx("bbox")[0] - b[0]).abs() < 0.5 * el[0].f("size") {
                        return;
                    }
                }
                let info = dd(vec![("size", el[0].g("size")), ("bold", V::Bool(el[0].fo("weight", 400.0) >= 600.0)), ("nk", V::None)]);
                e.setk("role", st("heading"));
                e.setk("hinfo", info.clone());
                cands.push(((*e).clone(), info));
                return;
            }
            if clen(&t) > 40 || el.len() > 1 {
                return;
            }
        }
        return;
    }
}
pub fn continue_head_series(pages: &[V], cands: &mut Cands) {
    let mut leaves = vec![];
    for elems in pages {
        flat_leaves(&elems.seq(), &mut leaves);
    }
    let mut last: Vec<(String, (i64, f64, f64))> = vec![];
    for e in &leaves {
        let r = role(e);
        let t = strip(&lines_join(e)).to_string();
        let Some(mk) = list_marker(&t) else { continue };
        if is_bullet_char(mk.chars().next().unwrap()) {
            continue;
        }
        let kd = marker_kind(&mk).unwrap();
        let Some(v) = marker_value(&mk) else { continue };
        let el = e.gl("lines");
        let sz = maxsz(&el);
        let eb = e.bx("bbox");
        if r == "heading" {
            match last.iter_mut().find(|x| x.0 == kd) {
                Some(x) => x.1 = (v, sz, eb[0]),
                None => last.push((kd, (v, sz, eb[0]))),
            }
            continue;
        }
        if r != "list item" || !last.iter().any(|x| x.0 == kd) {
            continue;
        }
        let (pv, psz, px) = last.iter().find(|x| x.0 == kd).unwrap().1;
        if v == pv + 1 && (sz - psz).abs() <= 0.6 && (eb[0] - px).abs() <= 0.5 * sz && el.len() <= 2 && clen(&t) <= 60 && !sent_end(&t) && !t.contains(':') && !not_title_text(&t, false) {
            let nk = match numbering_kind(&t) { Some(k) => st(k), None => st(&kd) };
            let info = dd(vec![("size", V::Float(sz)), ("bold", V::Bool(el[0].fo("weight", 400.0) >= 600.0)), ("nk", nk)]);
            e.setk("role", st("heading"));
            e.setk("hinfo", info.clone());
            e.pop("mkind");
            cands.push((e.clone(), info));
            last.iter_mut().find(|x| x.0 == kd).unwrap().1 = (v, sz, eb[0]);
        } else {
            last.retain(|x| x.0 != kd);
        }
    }
}
const STOP_END: &str = ".?!。:;";
pub fn edge_leaf(elems: &[V], last: bool) -> Option<V> {
    let mut e: Option<V> = if elems.is_empty() { None } else { Some(if last { elems[elems.len() - 1].clone() } else { elems[0].clone() }) };
    while let Some(x) = &e {
        if ty(x) != "box" {
            break;
        }
        let kids = x.get("kids").map_or(vec![], |k| if k.truthy() { k.seq() } else { vec![] });
        e = if kids.is_empty() { None } else { Some(if last { kids[kids.len() - 1].clone() } else { kids[0].clone() }) };
    }
    e.filter(|x| ty(x) == "text")
}
pub fn leaf_lines(elems: &[V], out: &mut Vec<V>) {
    for e in elems {
        if ty(e) == "box" {
            if let Some(k) = e.get("kids") {
                if k.truthy() {
                    leaf_lines(&k.seq(), out);
                }
            }
        } else if ty(e) == "text" {
            out.extend(e.gl("lines"));
        }
    }
}
fn left_edge(elems: &[V], size: f64) -> f64 {
    let mut ls = vec![];
    leaf_lines(elems, &mut ls);
    let mut xs: Vec<f64> = ls.iter().filter(|l| (l.f("size") - size).abs() <= 0.5).map(|l| l.bx("bbox")[0]).collect();
    xs.sort_by(|a, b| a.partial_cmp(b).unwrap());
    if xs.is_empty() { 0.0 } else { xs[(0.1 * (xs.len() as f64 - 1.0)) as usize] }
}
fn drop_floats(elems: &[V], last: bool) -> Vec<V> {
    let mut i = if last { elems.len() } else { 0 };
    loop {
        let cond = if last { 0 < i } else { i < elems.len() };
        if !cond {
            break;
        }
        let e = if last { &elems[i - 1] } else { &elems[i] };
        if !(ty(e) == "figure" || (ty(e) == "text" && (role(e) == "caption" || e.tr("fnote")))) {
            break;
        }
        if last { i -= 1 } else { i += 1 }
    }
    if last { elems[..i].to_vec() } else { elems[i..].to_vec() }
}
fn flat_elems(elems: &[V], out: &mut Vec<V>) {
    for e in elems {
        out.push(e.clone());
        if ty(e) == "box" {
            if let Some(k) = e.get("kids") {
                if k.truthy() {
                    flat_elems(&k.seq(), out);
                }
            }
        }
    }
}
pub fn cross_page_paras(laid: &Laid, body_size: f64, lex: &mut Lexicon) {
    let mut rights: Vec<f64> = vec![];
    let mut tops: Vec<f64> = vec![];
    let mut widths: Vec<f64> = vec![];
    for (_, elems, _) in laid {
        let es = elems.seq();
        for e in es.iter().filter(|e| ty(e) == "text") {
            for l in e.gl("lines") {
                if (l.f("size") - body_size).abs() <= 0.5 {
                    let b = l.bx("bbox");
                    rights.push(b[2]);
                    widths.push(b[2] - b[0]);
                }
            }
        }
        if !es.is_empty() && ty(&es[0]) == "text" {
            tops.push(es[0].bx("bbox")[1]);
        }
    }
    if rights.len() < 50 || tops.is_empty() {
        return;
    }
    let srt = |v: &mut Vec<f64>| v.sort_by(|a, b| a.partial_cmp(b).unwrap());
    srt(&mut rights);
    let r = rights[(0.9 * (rights.len() as f64 - 1.0)) as usize];
    srt(&mut widths);
    let w = widths[(0.9 * (widths.len() as f64 - 1.0)) as usize];
    srt(&mut tops);
    let t_ = tops[tops.len() / 2];
    let mut out: Vec<(V, V)> = vec![];
    for k in 0..laid.len().saturating_sub(1) {
        let (ea, eb) = (laid[k].1.seq(), laid[k + 1].1.seq());
        if ea.is_empty() || eb.is_empty() {
            continue;
        }
        let a = edge_leaf(&drop_floats(&ea, true), true);
        let b = edge_leaf(&drop_floats(&eb, false), false);
        let (Some(a), Some(b)) = (a, b) else { continue };
        let ok_role = |x: &V| matches!(role(x).as_str(), "paragraph" | "list item");
        if !ok_role(&a) || !ok_role(&b) || a.tr("toc") || b.tr("toc") {
            continue;
        }
        let (al, bl) = (a.gl("lines"), b.gl("lines"));
        let (la, lb) = (al.last().unwrap(), &bl[0]);
        let ta = rstrip(&la.st("text")).to_string();
        let tb = lstrip(&lb.st("text")).to_string();
        if ta.is_empty() || tb.is_empty() || STOP_END.contains(ta.chars().last().unwrap()) {
            continue;
        }
        let sz = pmax(1.0, la.f("size"));
        if (la.f("size") - lb.f("size")).abs() > 0.5 || la.fo("weight", 400.0) != lb.fo("weight", 400.0) {
            continue;
        }
        if role(&b) == "list item" || item_marker(&tb).is_some() || in_set_nonempty(&tb, "※*#") || pyre::is_match(r"^제\s*\d+\s*조", &tb) {
            continue;
        }
        let lab = la.bx("bbox");
        let lbb = lb.bx("bbox");
        let same_col = |l: &V, rf: &V| -> bool {
            let (lb_, rb) = (l.bx("bbox"), rf.bx("bbox"));
            let ov = pmin(lb_[2], rb[2]) - pmax(lb_[0], rb[0]);
            ov > 0.5 * pmin(lb_[2] - lb_[0], rb[2] - rb[0])
        };
        let mut lls = vec![];
        leaf_lines(&ea, &mut lls);
        let cand_e: Vec<f64> = lls.iter().filter(|l| (l.f("size") - la.f("size")).abs() <= 0.5 && same_col(l, la)).map(|l| l.bx("bbox")[2]).collect();
        let mut edge = if cand_e.is_empty() { r } else { cand_e.iter().cloned().fold(f64::NEG_INFINITY, pmax) };
        let own: Vec<f64> = al[..al.len() - 1].iter().filter(|l| (l.f("size") - la.f("size")).abs() <= 0.5).map(|l| l.bx("bbox")[2]).collect();
        let own1: Vec<f64> = al[..al.len() - 1].iter().filter(|l| (l.f("size") - la.f("size")).abs() <= 0.5 && l.bx("bbox")[2] - l.bx("bbox")[0] >= 0.5 * w).map(|l| l.bx("bbox")[2]).collect();
        if own.len() >= 2 || !own1.is_empty() {
            edge = pmin(edge, own.iter().cloned().fold(f64::NEG_INFINITY, pmax));
        }
        let mut fe = vec![];
        flat_elems(&ea, &mut fe);
        for o in &fe {
            let t = ty(o);
            if t == "figure" || t == "table" || t == "box" {
                let ob = o.bx("bbox");
                if ob[0] >= lab[2] - 0.5 * sz && ob[1] < lab[3] && ob[3] > lab[1] && ob[0] < edge {
                    edge = ob[0];
                }
            }
        }
        if lab[2] < edge - 1.5 * sz {
            let w1 = split_ws(&tb).first().map_or(String::new(), |s| s.to_string());
            let cw = (lbb[2] - lbb[0]) / (std::cmp::max(1, clen(&tb)) as f64);
            if lab[2] + (clen(&w1) as f64 + 1.0) * cw < edge - 0.5 * sz {
                continue;
            }
        }
        let nfl = eb.len() - drop_floats(&eb, false).len();
        let mut tbv = t_;
        for o in &eb[..nfl] {
            tbv = pmax(tbv, o.bx("bbox")[3]);
        }
        if b.bx("bbox")[1] > tbv + 3.0 * sz {
            continue;
        }
        let a0 = al[0].bx("bbox");
        let d = [lbb[0] - a0[0], lbb[0] - lab[0]];
        let shift = left_edge(&eb, lb.f("size")) - left_edge(&ea, la.f("size"));
        let d2 = [d[0] - shift, d[1] - shift];
        let okf = |d: &[f64; 2]| !(pmax(d[0], d[1]) < -0.5 * sz || pmin(d[0], d[1]) > 2.5 * sz);
        let okk = okf(&d) || okf(&d2);
        if !okk {
            let mut lls2 = vec![];
            leaf_lines(&eb, &mut lls2);
            let cl: Vec<f64> = lls2.iter().filter(|l| (l.f("size") - lb.f("size")).abs() <= 0.5).map(|l| l.bx("bbox")[0]).collect();
            let left_b = if cl.is_empty() { 1e9 } else { cl.iter().cloned().fold(f64::INFINITY, pmin) };
            if !((lbb[0] - lab[0]).abs() > 3.0 * sz && lbb[0] <= left_b + 2.5 * sz && lab[0] > left_b + 3.0 * sz && lab[0] > left_b + 0.25 * (edge - left_b) && lab[2] - lab[0] >= 0.5 * w) {
                continue;
            }
        }
        out.push((a, b));
    }
    for (a, b) in out {
        a.setk("xnext", V::Bool(true));
        b.setk("xprev", V::Bool(true));
        let mut all = a.gl("lines");
        all.extend(b.gl("lines"));
        a.setk("xtext", st(&lex.join_lines_d(&all)));
    }
}
fn in_set_nonempty(s: &str, set: &str) -> bool {
    s.chars().next().map_or(true, |c| set.contains(c))
}
pub fn list_heads(elems: &[V], cands: &mut Cands, top: bool) {
    let mut i = 0;
    while i < elems.len() {
        if is_item(&elems[i]) {
            let mut j = i + 1;
            while j < elems.len() && is_item(&elems[j]) {
                j += 1;
            }
            if !top {
                heads_in_run(&elems[i..j], cands, None);
            }
            i = j;
            continue;
        }
        i += 1;
    }
}

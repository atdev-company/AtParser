// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use super::geom::*;
use super::h::*;
use super::st::pid;
use super::xf::*;
use super::xf2::*;
use super::xg::*;
use super::xg2::*;
use super::xm::*;
use super::xt::*;
use std::cell::RefCell;
use std::collections::{HashMap, HashSet};

thread_local! {
    static FLAGSX: RefCell<HashMap<String, bool>> = RefCell::new(HashMap::new());
}
pub fn set_hcx(m: HashMap<String, bool>) {
    FLAGSX.with(|f| *f.borrow_mut() = m);
}
pub fn hcx(k: &str) -> bool {
    FLAGSX.with(|f| *f.borrow().get(k).unwrap_or_else(|| panic!("hcx {}", k)))
}

pub fn name_style(fontname: &str) -> Option<i64> {
    use super::pyre;
    let n = pyre::sub(r"^[A-Z]{6}\+", "", fontname);
    let n: String = n.chars().filter(|&c| !('\u{80}'..='\u{ffff}').contains(&c)).collect();
    let nw: [(&str, i64); 7] = [
        (r"(thin|hairline)", 100),
        (r"(extralight|ultralight)", 200),
        (r"light", 300),
        (r"(extrabold|ultrabold|heavy|black)", 850),
        (r"(semibold|demibold|demi|medi(?!um))", 600),
        (r"bold|[-,_ ](bd|b)$", 700),
        (r"medium", 500),
    ];
    let cs: Vec<char> = n.chars().collect();
    for (rx, w) in nw {
        if pyre::get(rx, true).search_from(&cs, 0).is_some() {
            return Some(w);
        }
    }
    let first = n.split('-').next().unwrap_or("");
    if pyre::is_match_i(r"^(CM(BX|B|MIB|BSY|BXTI|SSBX)|(LM|SF)\w*?(BX|BOLD))\d*$", first) {
        return Some(700);
    }
    let base = pyre::sub_i(r"(OTF|TTF|PS|MT|Std|Pro|CID|Identity-?H|Identity)+$", "", &n);
    let has_sep = pyre::is_search(r"[-,_ ]", &base);
    let tok: String = if has_sep { base.split(|c| "-,_ ".contains(c)).last().unwrap().to_string() } else { String::new() };
    let mut cands: Vec<String> = vec![];
    if !tok.is_empty() {
        cands.push(pyre::sub(r"^[a-z](?=[A-Z])", "", &tok));
    }
    let mut m = pyre::s_groups(r"(?<=[a-z])(EB|EL|[BLRT])$", &base);
    if m.is_none() {
        m = pyre::s_groups(r"(?:OTF|TTF)(EB|EL|[BLRT])$", &n);
    }
    if let Some(m) = m {
        cands.push(m[1].clone().unwrap());
    }
    let abbr: &[(&str, i64)] = &[
        ("th", 100), ("t", 100), ("thin", 100), ("el", 200), ("exlt", 200), ("xlt", 200), ("ul", 200), ("l", 300), ("lt", 300), ("light", 300), ("dl", 300),
        ("r", 400), ("rg", 400), ("reg", 400), ("regu", 400), ("regular", 400), ("roman", 400), ("rm", 400), ("bk", 400), ("book", 400), ("normal", 400),
        ("m", 500), ("md", 500), ("med", 500), ("medium", 500), ("sm", 600), ("sb", 600), ("smbd", 600), ("semibold", 600), ("demibold", 600), ("demi", 600), ("medi", 600),
        ("b", 700), ("bd", 700), ("bold", 700), ("bx", 700), ("eb", 800), ("exbd", 800), ("xbd", 800), ("extrabold", 800), ("ultrabold", 800), ("hv", 850), ("heavy", 850), ("black", 850), ("blk", 850),
    ];
    for c in cands {
        let lc = lower(&c);
        if let Some(e) = abbr.iter().find(|e| e.0 == lc) {
            return Some(e.1);
        }
    }
    None
}
thread_local! {
    static NW: RefCell<HashMap<String, i64>> = RefCell::new(HashMap::new());
}
pub fn name_weight(fontname: &str) -> i64 {
    if let Some(v) = NW.with(|m| m.borrow().get(fontname).copied()) {
        return v;
    }
    let v = name_style(fontname).unwrap_or(400);
    NW.with(|m| {
        let mut m = m.borrow_mut();
        if m.len() < 5000 {
            m.insert(fontname.to_string(), v);
        }
    });
    v
}

pub struct PageIn {
    pub chars: Vec<Ch>,
    pub objs: Vec<Obj>,
    pub imgs: Vec<Img>,
    pub w: f64,
    pub h: f64,
    pub fw: HashMap<String, f64>,
    pub pno: i64,
}
fn ids_of(v: &[usize]) -> HashSet<usize> {
    v.iter().copied().collect()
}

thread_local! {
    pub static TM: RefCell<Vec<(&'static str, f64)>> = RefCell::new(vec![]);
}
fn tick(t: &mut std::time::Instant, name: &'static str) {
    let d = t.elapsed().as_secs_f64();
    *t = std::time::Instant::now();
    TM.with(|m| {
        let mut m = m.borrow_mut();
        match m.iter_mut().find(|e| e.0 == name) {
            Some(e) => e.1 += d,
            None => m.push((name, d)),
        }
    });
}
pub fn extract_page(pin: PageIn, host: &dyn Host) -> V {
    let mut tm = std::time::Instant::now();
    let (w, h) = (pin.w, pin.h);
    let mut cx = Ctx::default();
    cx.chars = pin.chars;
    let objs = pin.objs;
    let on_page: Vec<usize> = (0..cx.chars.len()).filter(|&i| { let c = cx.c(i); c.x1 > 0.0 && c.x0 < w && c.bottom > 0.0 && c.top < h }).collect();
    let allc = drop_offset_copies(&cx, &on_page);
    let is_up = |c: &Ch| -> bool {
        if !c.upright {
            return false;
        }
        match &c.matrix {
            Some(m) => !(m[0].abs() <= 0.25 * m[1].abs()),
            None => true,
        }
    };
    let ups: Vec<bool> = allc.iter().map(|&i| is_up(cx.c(i))).collect();
    let upright: Vec<usize> = allc.iter().zip(ups.iter()).filter(|(_, u)| **u).map(|(c, _)| *c).collect();
    let rotated: Vec<usize> = allc.iter().zip(ups.iter()).filter(|(c, u)| !**u && cx.c(**c).solid()).map(|(c, _)| *c).collect();
    for &i in &allc {
        let font = cx.c(i).font.to_string();
        let wv = match pin.fw.get(&font) {
            Some(&f) if f != 0.0 => Num::F(f),
            _ => Num::I(name_weight(&font)),
        };
        let c = &mut cx.chars[i];
        c.weight = Some(wv);
        if matches!(c.render, Some(1) | Some(2)) && wv.f() < 600.0 && c.solid() {
            c.weight = Some(Num::I(650));
        }
    }
    let solid: Vec<usize> = upright.iter().copied().filter(|&i| cx.c(i).solid()).collect();
    let body_size = median(&solid.iter().map(|&i| cx.c(i).size).collect::<Vec<_>>(), 10.0);
    tick(&mut tm, "pre");
    let img_bbs: Vec<Bb> = pin.imgs.iter().map(|im| im.b).collect();
    let ruled = find_ruled(&cx, &objs, &solid, &img_bbs, w, h);
    tick(&mut tm, "ruled");
    let mut tables: Vec<V> = ruled.tops.clone();
    let grid_boxes = ruled.boxes.clone();
    let (edges_h, edges_v, hdr_rows) = (ruled.edges_h.clone(), ruled.edges_v.clone(), ruled.headers.clone());
    let mut used: HashSet<usize> = HashSet::new();
    for t in &tables {
        used.extend(finalize_table(&cx, t, &upright));
    }
    tick(&mut tm, "finalize");
    let mut free_chars: Vec<usize> = upright.iter().copied().filter(|i| !used.contains(i)).collect();
    let hid = hidden_small_chars(&cx, host, &free_chars, body_size, w, h);
    if !hid.is_empty() {
        free_chars.retain(|c| !hid.contains(c));
    }
    tick(&mut tm, "hidden");
    let mut segs = chars_to_segs(&mut cx, &free_chars, true);
    if hcx("pdfgutter") {
        segs = super::xp::split_gutter(&cx, &segs, w);
    }
    let tgrid = hcx("pdftextgrid");
    if tgrid {
        segs = super::xq::split_cols(&cx, segs, w);
    }
    if !segs.is_empty() && hcx("pdfvecbullet") {
        vec_bullets(&segs, &objs);
    }
    if hcx("pdfrunin") {
        super::xp::mark_runin(&cx, &segs);
    }
    if hcx("pdffnote") {
        super::xp::mark_footnotes(&cx, &segs, body_size);
    }
    let mut rsegs = rotated_segs(&cx, &rotated);
    tick(&mut tm, "segs");
    let tb: Vec<Bb> = tables.iter().map(|t| t.bx("bbox")).collect();
    if !segs.is_empty() && objs.iter().filter(|o| !tb.iter().any(|b| frac_inside(&o.b, &expand(b, 2.0)) > 0.9)).count() >= 40 {
        if let Some(shot) = host.gray((72.0 * 1.5) as i64) {
            let all: Vec<V> = segs.iter().chain(rsegs.iter()).cloned().collect();
            let items: Vec<(Bb, i64)> = all.iter().map(|s| (s.bx("bbox"), gi(s, "nchar"))).collect();
            let gh = unpainted(&items, &shot, 1.5);
            if !gh.is_empty() && (gh.len() as f64) <= 0.25 * (segs.len() + rsegs.len()) as f64 {
                let gh_ids: HashSet<usize> = gh.iter().map(|&i| pid(&all[i])).collect();
                segs.retain(|x| !gh_ids.contains(&pid(x)));
                rsegs.retain(|x| !gh_ids.contains(&pid(x)));
            }
            let bad = unpainted_overdraw(&cx, &segs, &shot, 1.5);
            if !bad.is_empty() {
                free_chars.retain(|c| !bad.contains(c));
                segs = chars_to_segs(&mut cx, &free_chars, true);
            }
        }
    }
    tick(&mut tm, "unpainted");
    mark_checkboxes(&segs, &objs, &tables);
    if hcx("pdfsidecol") && super::xp::page_gutter(&segs, w).is_none() {
        for t in &tables {
            let su = super::xp::side_column(t, &segs);
            segs.retain(|s| !su.contains(&pid(s)));
        }
    }
    let ro = find_rule_tables(&cx, &segs, &edges_h, &edges_v, &tables, w, h, body_size, &objs);
    let (mut rtabs, mut rused, mut rabs) = (ro.tables, ro.used, ro.absorbed);
    let mut no_table: HashSet<u64> = HashSet::new();
    let art: Vec<super::xq::Art> = if tgrid { objs.iter().map(|o| (o.kind == 2, o.b, o.fill && !o.white)).chain(pin.imgs.iter().map(|i| (true, i.b, false))).collect() } else { vec![] };
    if tgrid {
        let skip: Vec<Bb> = tables.iter().map(|t| t.bx("bbox")).collect();
        let g = super::xq::find_tables(&mut cx, &segs, w, h, body_size, &objs, &edges_h, &edges_v, &art, &skip, &mut no_table);
        let (g, keep) = super::xq::referee(g, &rtabs);
        let gids: HashSet<usize> = g.iter().flat_map(|t| t.ids.iter().copied()).collect();
        if keep.contains(&false) {
            let rest: Vec<V> = segs.iter().filter(|s| !gids.contains(&pid(s))).cloned().collect();
            let ro = find_rule_tables(&cx, &rest, &edges_h, &edges_v, &tables, w, h, body_size, &objs);
            (rtabs, rused, rabs) = (ro.tables, ro.used, ro.absorbed);
        }
        rused.extend(gids);
        rtabs.extend(g.iter().map(|t| t.to_v()));
    }
    segs.retain(|s| !rused.contains(&pid(s)));
    tables.retain(|t| !rabs.iter().any(|a| a.ptr_eq(t)));
    let mut tables_all: Vec<V> = tables.clone();
    tables_all.extend(rtabs.iter().cloned());
    tick(&mut tm, "ruletab");
    let obj_boxes = find_boxes(&objs, &segs, &tables_all, w, h);
    let mut boxes: Vec<V> = grid_boxes.iter().filter(|b| !rtabs.iter().any(|t| frac_inside(&b.bx("bbox"), &t.bx("bbox")) > 0.8)).cloned().collect();
    boxes.extend(obj_boxes);
    let mut sorted_b = boxes.clone();
    sorted_b.sort_by(|a, b| (-area(&a.bx("bbox"))).partial_cmp(&(-area(&b.bx("bbox")))).unwrap());
    let mut ded: Vec<V> = vec![];
    for bx in sorted_b {
        let bb = bx.bx("bbox");
        if ded.iter().any(|o| inter_area(&bb, &o.bx("bbox")) > 0.9 * pmax(area(&bb), area(&o.bx("bbox")))) {
            continue;
        }
        ded.push(bx);
    }
    let mut boxes = ded;
    tick(&mut tm, "boxes");
    let figs0 = find_figures(&cx, host, &pin.imgs, &objs, &tables_all, &boxes, &segs, w, h, body_size);
    for f in &figs0 {
        if f.tr("as_box") {
            boxes.push(dd(vec![("bbox", f.g("bbox")), ("src", st("decor"))]));
        }
    }
    let figs: Vec<V> = figs0.into_iter().filter(|f| !f.tr("as_box")).collect();
    tick(&mut tm, "figures");
    let mut absorbed: HashSet<usize> = HashSet::new();
    for f in &figs {
        if let Some(a) = f.get("alt_segs") {
            for s in a.seq() {
                absorbed.insert(pid(&s));
            }
        }
    }
    let mut tick_segs: Vec<V> = vec![];
    for f in &figs {
        if f.tr("background") || f.tr("raster") {
            continue;
        }
        let fb = f.bx("bbox");
        for s in &segs {
            if absorbed.contains(&pid(s)) {
                continue;
            }
            let text = s.st("text");
            let toks = split_ws(&text);
            if toks.is_empty() || !toks.iter().all(|t| super::pyre::is_match(r"^[-+−]?[\d.,]+%?$", t)) {
                continue;
            }
            let sbx = s.bx("bbox");
            let pad = 2.0 * s.f("size");
            if !(sbx[0] >= fb[0] - pad && sbx[2] <= fb[2] + pad && sbx[1] >= fb[1] - 0.5 * s.f("size") && sbx[3] <= fb[3] + pad) {
                continue;
            }
            if tables_all.iter().any(|t| frac_inside(&sbx, &t.bx("bbox")) > 0.5) {
                continue;
            }
            absorbed.insert(pid(s));
            tick_segs.push(s.clone());
        }
    }
    boxes.retain(|b| !figs.iter().any(|f| contains(&f.bx("bbox"), &b.bx("bbox"), 2.0) && !f.tr("background")));
    let mut free_segs: Vec<V> = segs.iter().filter(|s| !absorbed.contains(&pid(s))).cloned().collect();
    let mut in_box: HashSet<usize> = HashSet::new();
    for b in &boxes {
        for s in &free_segs {
            if frac_inside(&s.bx("bbox"), &b.bx("bbox")) >= 0.85 {
                in_box.insert(pid(s));
            }
        }
    }
    let mut btabs: Vec<V> = vec![];
    let mut syn: Vec<V> = vec![];
    if hcx("pdfheadband") {
        let o: Vec<V> = free_segs.iter().filter(|s| !in_box.contains(&pid(s))).cloned().collect();
        let tb: Vec<Bb> = tables_all.iter().chain(figs.iter().filter(|f| !f.tr("background"))).map(|t| t.bx("bbox")).collect();
        syn = super::xp::head_bands(&objs, &edges_h, &free_segs, &tb, body_size, super::xp::page_gutter(&o, w).is_none());
    }
    if (!boxes.is_empty() || !syn.is_empty()) && hcx("pdfbandtab") {
        let mut bx2 = boxes.clone();
        bx2.extend(syn);
        let (bt, bused, bgone) = super::xp::find_band_tables(&cx, &bx2, &free_segs, w, body_size);
        if !bt.is_empty() {
            free_segs.retain(|s| !bused.contains(&pid(s)));
            boxes.retain(|b| !bgone.iter().any(|g| g.ptr_eq(b) || (matches!(g.get("src"), Some(V::Str(s)) if &*s == "cells") && frac_inside(&b.bx("bbox"), &g.bx("bbox")) > 0.9)));
        }
        btabs = bt;
    }
    let outside: Vec<V> = free_segs.iter().filter(|s| !in_box.contains(&pid(s))).cloned().collect();
    let gut = if hcx("pdfgutter") { super::xp::page_gutter(&outside, w) } else { None };
    let tcols = if tgrid { super::xq::page_cols_v(&segs.iter().filter(|s| !in_box.contains(&pid(s))).cloned().collect::<Vec<_>>(), w, true) } else { None };
    let gut = if tcols.as_ref().map_or(false, |c| c.len() == 3) { None } else { gut };
    let tblock = gut.filter(|_| pin.pno == 1).and_then(|g| super::xp::title_block(&outside, g, h));
    let tblock = tblock.filter(|(a, b)| !(tgrid && (b - a > 0.25 * h || tables_all.iter().any(|t| { let y = t.bx("bbox")[1]; a - 2.0 < y && y < *b }))));
    let outside: Vec<V> = match tblock {
        Some((t0, t1)) => outside.into_iter().filter(|s| { let b = s.bx("bbox"); let m = (b[1] + b[3]) / 2.0; !(t0 < m && m < t1) }).collect(),
        None => outside,
    };
    let (mut ttabs, mut tused) = match gut {
        None if tcols.is_some() => {
            let cols = tcols.as_ref().unwrap();
            let inc = |s: &V, c: &(f64, f64)| { let b = s.bx("bbox"); b[0] >= c.0 - 6.0 && b[2] <= c.1 + 6.0 };
            let mut parts: Vec<Vec<V>> = cols.iter().map(|c| outside.iter().filter(|s| inc(s, c)).cloned().collect()).collect();
            parts.push(outside.iter().filter(|s| !cols.iter().any(|c| inc(s, c))).cloned().collect());
            let (mut a, mut b) = (vec![], HashSet::new());
            for part in parts {
                let (tt, tu) = find_aligned_tables(&cx, &part, w, h, body_size, false);
                a.extend(tt);
                b.extend(tu);
            }
            (a, b)
        }
        None => find_aligned_tables(&cx, &outside, w, h, body_size, false),
        Some((gx, gy0, gy1, _)) => {
            let bbx = |s: &V| s.bx("bbox");
            let inb = |s: &V| bbx(s)[3] > gy0 && bbx(s)[1] < gy1;
            let l: Vec<V> = outside.iter().filter(|s| bbx(s)[2] <= gx && inb(s)).cloned().collect();
            let r: Vec<V> = outside.iter().filter(|s| bbx(s)[0] >= gx && inb(s)).cloned().collect();
            let band: HashSet<usize> = l.iter().chain(r.iter()).map(pid).collect();
            let o: Vec<V> = outside.iter().filter(|s| !band.contains(&pid(s))).cloned().collect();
            let (mut a, mut b) = (vec![], HashSet::new());
            for part in [l, r, o] {
                let (tt, tu) = find_aligned_tables(&cx, &part, w, h, body_size, false);
                a.extend(tt);
                b.extend(tu);
            }
            (a, b)
        }
    };
    for b in &boxes {
        let bb = b.bx("bbox");
        let bs: Vec<V> = free_segs.iter().filter(|s| in_box.contains(&pid(s)) && frac_inside(&s.bx("bbox"), &bb) >= 0.85 && !tused.contains(&pid(s))).cloned().collect();
        if bs.len() >= 6 {
            let (tt, tu) = find_aligned_tables(&cx, &bs, w, h, body_size, false);
            ttabs.extend(tt);
            tused.extend(tu);
        }
    }
    tick(&mut tm, "aligned");
    if tgrid {
        let bids: HashSet<usize> = boxes.iter().map(|b| b.bx("bbox")).filter(|b| b[3] - b[1] <= 5.0 * body_size).flat_map(|b| free_segs.iter().filter(move |s| frac_inside(&s.bx("bbox"), &b) >= 0.85).map(pid)).collect();
        let cand: Vec<V> = free_segs.iter().filter(|s| !in_box.contains(&pid(s)) || bids.contains(&pid(s))).cloned().collect();
        let g = super::xq::find_tables(&mut cx, &cand, w, h, body_size, &objs, &edges_h, &edges_v, &art, &[], &mut no_table);
        let old: Vec<V> = ttabs.iter().filter(|t| !t.has("eq")).cloned().collect();
        let (g, keep) = super::xq::referee(g, &old);
        if !g.is_empty() {
            let gone: Vec<&V> = old.iter().zip(&keep).filter(|(_, k)| !**k).map(|(t, _)| t).collect();
            for t in &gone {
                if let Some(o) = t.get("_oids") {
                    for i in o.seq() {
                        tused.remove(&(num(&i) as usize));
                    }
                }
            }
            tused.extend(g.iter().flat_map(|t| t.ids.iter().copied()));
            ttabs.retain(|t| !gone.iter().any(|x| x.ptr_eq(t)));
            ttabs.extend(g.iter().map(|t| t.to_v()));
            boxes.retain(|b| !g.iter().any(|t| contains(&t.b, &b.bx("bbox"), 6.0)));
        }
        tick(&mut tm, "textgrid");
    }
    let mut boxes_gone: Vec<Bb> = vec![];
    for (hb, _cols) in &hdr_rows {
        let hw = hb[2] - hb[0];
        let hs: Vec<V> = free_segs.iter().filter(|s| !tused.contains(&pid(s)) && frac_inside(&s.bx("bbox"), hb) >= 0.85).cloned().collect();
        let below: Vec<V> = free_segs
            .iter()
            .filter(|s| {
                let sb = s.bx("bbox");
                !tused.contains(&pid(s)) && sb[1] >= hb[3] - 1.0 && sb[0] >= hb[0] - 0.02 * hw && sb[2] <= hb[2] + 0.02 * hw
            })
            .cloned()
            .collect();
        if hs.is_empty() || below.len() < 4 {
            continue;
        }
        let (tt, tu) = find_aligned_tables(&cx, &below, w, h, body_size, true);
        for t in &tt {
            let tbx = t.bx("bbox");
            if 0.0 <= tbx[1] - hb[3] && tbx[1] - hb[3] <= 4.0 * body_size && gi(t, "nrows") >= 3 && gi(t, "ncols") >= 2 {
                let mut hs_s = hs.clone();
                hs_s.sort_by(|a, b| (a.bx("bbox")[1], a.bx("bbox")[0]).partial_cmp(&(b.bx("bbox")[1], b.bx("bbox")[0])).unwrap());
                let hrow = SRow { bbox: union_all(&hs.iter().map(|x| x.bx("bbox")).collect::<Vec<_>>()).unwrap(), segs: hs_s };
                let mut rows: Vec<SRow> = vec![hrow];
                rows.extend(t.gl("_run").iter().map(srow_from_v));
                let t2 = build_text_table(&rows, &bounds_from_v(&t.g("_bounds")), "aligned", None, None);
                if hcx("pdfgrid") {
                    super::xp::join_wrapped(&t2, body_size);
                }
                mark_header(&t2);
                ttabs.retain(|x| !x.ptr_eq(t));
                ttabs.push(t2.clone());
                tused.extend(tu.iter().copied());
                for s in &hs {
                    tused.insert(pid(s));
                }
                boxes_gone.push(t2.bx("bbox"));
                break;
            }
        }
    }
    let mut figs = figs;
    for (hb, cols) in &hdr_rows {
        if boxes_gone.iter().any(|g| contains(g, hb, 2.0)) || cols.len() < 2 {
            continue;
        }
        let hw = hb[2] - hb[0];
        let hfig: Vec<V> = figs.iter().filter(|f| !f.tr("raster") && contains(hb, &f.bx("bbox"), 2.0) && area(&f.bx("bbox")) >= 0.8 * area(hb)).cloned().collect();
        let mut pool: Vec<V> = free_segs.clone();
        for f in &hfig {
            if let Some(a) = f.get("alt_segs") {
                pool.extend(a.seq());
            }
        }
        let hs: Vec<V> = pool.iter().filter(|s| !tused.contains(&pid(s)) && frac_inside(&s.bx("bbox"), hb) >= 0.85).cloned().collect();
        if hs.is_empty() || cols.iter().any(|(a, b)| !hs.iter().any(|s| frac_inside(&s.bx("bbox"), &[a - 1.0, hb[1], b + 1.0, hb[3]]) >= 0.85)) {
            continue;
        }
        let mut cand: Vec<V> = free_segs
            .iter()
            .filter(|s| {
                let sb = s.bx("bbox");
                !tused.contains(&pid(s)) && sb[1] >= hb[3] - 1.0 && sb[0] >= hb[0] - 0.02 * hw && sb[2] <= hb[2] + 0.02 * hw
            })
            .cloned()
            .collect();
        cand.sort_by(|a, b| a.bx("bbox")[1].partial_cmp(&b.bx("bbox")[1]).unwrap());
        let rules: Vec<f64> = edges_h.iter().filter(|e| (e.x0 - hb[0]).abs() <= 0.03 * hw + 2.0 && (e.x1 - hb[2]).abs() <= 0.03 * hw + 2.0 && hb[3] + 1.0 < e.top && e.top <= hb[3] + 8.0 * body_size).map(|e| e.top).collect();
        if rules.is_empty() {
            continue;
        }
        let rl = rules.iter().cloned().fold(f64::INFINITY, pmin);
        let body: Vec<V> = cand.iter().filter(|s| s.bx("bbox")[3] <= rl + 1.0).cloned().collect();
        if cand.iter().any(|s| { let b = s.bx("bbox"); b[1] < rl && rl < b[3] - 1.0 }) {
            continue;
        }
        let bot = body.iter().map(|s| s.bx("bbox")[3]).fold(None, |a: Option<f64>, y| Some(a.map_or(y, |m| pmax(m, y)))).unwrap_or(hb[3]);
        if body.len() < cols.len() || rl - bot > 1.5 * body_size || body.is_empty() || body[0].bx("bbox")[1] - hb[3] > 1.5 * body_size {
            continue;
        }
        let colof = |s: &V| -> Option<usize> {
            let sb = s.bx("bbox");
            let m: Vec<usize> = cols.iter().enumerate().filter(|(_, (a, b))| sb[0] >= a - 0.5 * s.f("size") && sb[2] <= b + 0.5 * s.f("size")).map(|(i, _)| i).collect();
            if m.len() == 1 { Some(m[0]) } else { None }
        };
        let cs: Vec<Option<usize>> = body.iter().map(colof).collect();
        if cs.contains(&None) || cs.iter().map(|c| c.unwrap()).collect::<HashSet<_>>() != (0..cols.len()).collect::<HashSet<_>>() {
            continue;
        }
        let mut hs_s = hs.clone();
        hs_s.sort_by(|a, b| (a.bx("bbox")[1], a.bx("bbox")[0]).partial_cmp(&(b.bx("bbox")[1], b.bx("bbox")[0])).unwrap());
        let mut bs_s = body.clone();
        bs_s.sort_by(|a, b| (a.bx("bbox")[1], a.bx("bbox")[0]).partial_cmp(&(b.bx("bbox")[1], b.bx("bbox")[0])).unwrap());
        let hrow = SRow { bbox: union_all(&hs.iter().map(|x| x.bx("bbox")).collect::<Vec<_>>()).unwrap(), segs: hs_s };
        let brow = SRow { bbox: union_all(&body.iter().map(|x| x.bx("bbox")).collect::<Vec<_>>()).unwrap(), segs: bs_s };
        let bands = [(hb[1], hb[3]), (hb[3], bot)];
        let t2 = build_text_table(&[hrow, brow], cols, "aligned", Some(&bands), None);
        mark_header(&t2);
        ttabs.push(t2.clone());
        for s in &hs {
            tused.insert(pid(s));
        }
        for s in &body {
            tused.insert(pid(s));
        }
        boxes_gone.push(t2.bx("bbox"));
        figs.retain(|f| !hfig.iter().any(|x| super::st::veq(x, f)));
    }
    tick(&mut tm, "hdrtab");
    boxes.retain(|b| !boxes_gone.iter().any(|g| contains(g, &b.bx("bbox"), 2.0)));
    free_segs.retain(|s| !tused.contains(&pid(s)));
    if hcx("pdfheadless") && !free_segs.is_empty() && gut.is_none() {
        let ty = tables_all.iter().chain(btabs.iter()).chain(ttabs.iter()).map(|t| t.bx("bbox")[1]).fold(f64::INFINITY, pmin);
        let ty = if ty.is_infinite() { h } else { ty };
        let up = seg_rows(&free_segs.iter().filter(|s| s.bx("bbox")[3] <= ty && !s.has("note")).cloned().collect::<Vec<_>>());
        for (r, r2) in up.iter().zip(super::xp::split_aligned(&cx, &up)) {
            let have: HashSet<usize> = r2.segs.iter().map(pid).collect();
            for s in &r.segs {
                if !have.contains(&pid(s)) {
                    let b = s.bx("bbox");
                    let ps: Vec<V> = r2.segs.iter().filter(|p| { let q = p.bx("bbox"); q[0] >= b[0] - 0.1 && q[2] <= b[2] + 0.1 }).map(|p| { let c = p.copy(); c.pop("_chars"); c }).collect();
                    s.setk("parts", lst(ps));
                }
            }
        }
    }
    let all_tables = merge_continuations(&cx, { let mut v = tables_all.clone(); v.extend(btabs); v.extend(ttabs); v }, &free_segs);
    for t in &all_tables {
        t.pop("_run");
        t.pop("_bounds");
        t.pop("_oids");
    }
    tick(&mut tm, "merge");
    for f in &figs {
        if f.tr("background") || f.tr("raster") {
            continue;
        }
        let fb = expand(&f.bx("bbox"), 1.5);
        let mine: Vec<V> = rsegs.iter().filter(|x| frac_inside(&x.bx("bbox"), &fb) >= 0.7).cloned().collect();
        if !mine.is_empty() {
            let mut alt: Vec<V> = match f.get("alt_segs") { Some(a) => a.seq(), None => vec![] };
            if !f.has("alt_segs") {
                f.setk("alt_segs", lst(vec![]));
            }
            alt.extend(mine.iter().cloned());
            f.setk("alt_segs", lst(alt));
            rsegs.retain(|x| !mine.iter().any(|m| m.ptr_eq(x)));
        }
    }
    for f in &figs {
        let alt: Vec<V> = match f.get("alt_segs") { Some(a) => a.seq(), None => vec![] };
        f.pop("alt_segs");
        f.setk("alt", lst(order_figure_text(&alt).iter().map(|s| dd(vec![("text", s.g("text")), ("bbox", s.g("bbox"))])).collect()));
    }
    let mut segs_out: Vec<V> = free_segs.clone();
    segs_out.extend(rsegs.iter().cloned());
    for s in &segs_out {
        s.pop("_chars");
    }
    let ticks: Vec<V> = tick_segs.iter().map(|s| dd(vec![("size", s.g("size")), ("nchar", s.g("nchar")), ("weight", s.get("weight").unwrap_or(it(400))), ("color", s.get("color").unwrap_or(V::None))])).collect();
    let nchars = allc.iter().filter(|&&i| cx.c(i).solid()).count();
    let text_layer: String = allc.iter().filter(|&&i| cx.c(i).solid()).map(|&i| cx.c(i).text.to_string()).collect::<Vec<_>>().concat();
    let out = dd(vec![
        ("pno", it(pin.pno)),
        ("w", fl(w)),
        ("h", fl(h)),
        ("segs", lst(segs_out)),
        ("tables", lst(all_tables)),
        ("boxes", lst(boxes.iter().map(|b| dd(vec![("bbox", b.g("bbox")), ("src", b.g("src"))])).collect())),
        ("figures", lst(figs)),
        ("body_size", fl(body_size)),
        ("tick_stats", lst(ticks)),
        ("nchars", it(nchars as i64)),
        ("text_layer", st(&text_layer)),
    ]);
    if let (Some(c), None) = (&tcols, gut) {
        out.setk("textcols", lst(c.iter().map(|(a, b)| tuple(vec![fl(*a), fl(*b)])).collect()));
    }
    if let Some((gx, g0, g1, r0)) = gut {
        out.setk("gutter", tuple(vec![fl(gx), fl(g0), fl(g1), fl(r0)]));
        if let Some((t0, t1)) = tblock {
            out.setk("titleblock", tuple(vec![fl(t0), fl(t1)]));
        }
    }
    out
}

thread_local! {
    static T0: RefCell<std::time::Instant> = RefCell::new(std::time::Instant::now());
}
pub fn tick_pub(name: &'static str) {
    T0.with(|t| {
        let mut t = t.borrow_mut();
        tick(&mut t, name);
    });
}

pub fn add_time(name: &'static str, d: f64) {
    TM.with(|m| {
        let mut m = m.borrow_mut();
        match m.iter_mut().find(|e| e.0 == name) {
            Some(e) => e.1 += d,
            None => m.push((name, d)),
        }
    });
}

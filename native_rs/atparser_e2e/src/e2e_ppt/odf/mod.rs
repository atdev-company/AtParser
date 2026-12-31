// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
pub mod body;
pub mod styles;
pub mod units;
pub mod zip;

use super::entry::HcMap;
use super::shapegrid::{join_heads, slide_table, SlideTab};
use units::{seen_box, BoxInfo, Bx, Units};
use super::px::*;
use super::rd::*;
use crate::rxp;
use super::toir::ToIr;
use crate::bail;
use crate::pptx::core::{load_part, order, Item};
use crate::tir::ir::*;
use crate::util::*;
use crate::val::*;
use body::*;
use pyo3::prelude::*;
use pyo3::types::{PyDict, PyList};
use std::collections::{HashMap, HashSet};
use std::rc::Rc;
use styles::*;

macro_rules! oflags {
    ($($n:ident),*) => {
        #[derive(Clone, Default)]
        pub struct OFl { $(pub $n: bool),* }
        impl OFl {
            pub fn new(h: &dyn Hc) -> OFl { OFl { $($n: h.on(stringify!($n))),* } }
        }
        pub const ODF_FLAG_NAMES: &[&str] = &[$(stringify!($n)),*];
    };
}
oflags!(
    caps, odtscaps, defbold, pseudofn, odpnocaps, odpoutplain, odtmixbold, lbjoin, odtlisth, bflead, lnsplit, odtuntitle, odfsig, odpnofmt, odfval, odfsliver, sliver24o, odttailrows, tbhdrall, tabhdr24,
    odttitlebox, tabpage0, odpsizeunit, odpxy, odpgrid, odpchart, odpcharttl, odpedge, odpnumrun, odpgridkeep, odtturn, odtrunfont, odtinherit, odtstyname, odtfirstline, lbexpl2, odprepkeep, odtlongline, odpimpl, odplabels, odpcards, odpxmlorder, odpdeck, odpsolo, odprep, pgmerge
);

impl Rd {
    pub fn bare(w: f64, h: f64, n_slides: usize, hc: &dyn Hc) -> R<Rd> {
        let f = Fl::new(hc);
        let cf = core_flags(hc, &f.r6off, false);
        let hooks = super::chart::RsHooks::new(super::chart::HookFlags {
            chartfmt: f.chartfmt,
            chartraw: f.chartraw,
            chartcat: f.chartcat,
            chartmulti: f.chartmulti,
            robust97: f.robust97,
            fmtsect: f.fmtsect,
            fmtzero: f.fmtzero,
            fmtesc: f.fmtesc,
            mathparen: f.mathparen,
            mathfn: f.mathfn,
        });
        let z = Rc::new(crate::zipr::Zip::open(Rc::new(crate::pptx::zip_from_parts(&[])))?);
        Ok(Rd {
            z,
            cache: std::cell::RefCell::new(crate::pptx::core::Cache::new()),
            cf,
            f,
            w,
            h,
            slides: vec![String::new(); n_slides],
            warnings: vec![],
            notes: vec![],
            deck_ref: 0.0,
            cur_slide: 0,
            conts: vec![],
            empties: vec![],
            units: None,
            cur_part: String::new(),
            layout_part: String::new(),
            master_part: String::new(),
            shpinfo: vec![],
            row_top: false,
            memo: HashMap::new(),
            ftr_cnt: HashMap::new(),
            chrome: vec![],
            legacy: false,
            hooks,
        })
    }
}

pub struct OdpOut {
    pub ir: Ir,
    pub blocks: LId,
    pub meta: Vec<(String, Option<String>)>,
    pub n_pages: i64,
    pub warnings: Vec<String>,
    pub comments: Vec<(String, i64)>,
    pub chrome: Vec<(String, String)>,
}

fn page_wh(rd: &Rdr, pres: Option<N>) -> R<(f64, f64)> {
    let pg = pres.and_then(|p| kids_named(p, "page").into_iter().next());
    let mn: Option<&str> = pg.and_then(|p| at(p, "master-page-name"));
    let mut lay: Option<Option<&str>> = None;
    let roots: Vec<N> = rd.styles_root.iter().cloned().chain(std::iter::once(rd.content)).collect();
    for root in &roots {
        for x in iter_el(*root) {
            if ln(x) == "master-page" && at(x, "name") == mn {
                lay = Some(at(x, "page-layout-name"));
            }
        }
    }
    let layn: Option<&str> = lay.unwrap_or(None);
    for root in &roots {
        for x in iter_el(*root) {
            if ln(x) == "page-layout" && at(x, "name") == layn {
                if let Some(pp) = child(x, "page-layout-properties") {
                    if att(pp, "page-width").is_some() && att(pp, "page-height").is_some() {
                        return Ok((length_pt(att(pp, "page-width"))?, length_pt(att(pp, "page-height"))?));
                    }
                }
            }
        }
    }
    Ok((720.0, 540.0))
}

fn odp_passes(rd: &Rdr, hc: &dyn Hc, slide_items: &mut Vec<(i64, Vec<Item>)>, wh: (f64, f64), units: Option<Rc<Units>>, gone: &HashMap<i64, Vec<Item>>) -> R<()> {
    if !rd.f.odpimpl || slide_items.is_empty() {
        return Ok(());
    }
    let (w, h) = wh;
    let mut r = Rd::bare(w, h, slide_items.len(), hc)?;
    r.row_top = rd.f.odpxy;
    if r.row_top {
        r.units = units;
    }
    let mut sz: Vec<(f64, usize)> = vec![];
    for (_, its) in slide_items.iter() {
        for it in its {
            if it.kind == "text" {
                for b in it.bl.items() {
                    if is_p(&b) && has_style(&b) {
                        sz.push((gn(&sty(&b), "size"), clen(&b.text("text"))));
                    }
                }
            }
        }
    }
    sz.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal).then(a.1.cmp(&b.1)));
    let tot: usize = sz.iter().map(|x| x.1).sum();
    let mut acc = 0usize;
    r.deck_ref = 0.0;
    for (size, n) in &sz {
        acc += n;
        if acc * 2 >= tot {
            r.deck_ref = *size;
            break;
        }
    }
    let none: Vec<Item> = vec![];
    for (k, its) in slide_items.iter_mut() {
        r.cur_slide = *k - 1;
        let has_title = its.iter().any(|i| i.kind == "title") || its.iter().any(|i| i.bl.items().iter().any(|b| gt(b, "slide_title")));
        if !has_title {
            let foot = gone.get(k).unwrap_or(&none);
            if rd.f.odpxmlorder && !r.row_top {
                let mut o = order(its.clone(), false)?;
                r.implicit_title(&mut o, &[], foot)?;
            } else {
                r.implicit_title(its, &[], foot)?;
            }
        }
    }
    if rd.f.odplabels {
        for (k, its) in slide_items.iter() {
            r.cur_slide = *k;
            r.lead_labels(its)?;
            r.box_titles(its)?;
            r.tbl_labels(its)?;
            r.bold_labels2(its)?;
            r.lead_slide(its)?;
        }
    }
    if rd.f.odpcards {
        for n in 0..slide_items.len() {
            let k = slide_items[n].0;
            r.cur_slide = k;
            let its = std::mem::take(&mut slide_items[n].1);
            let its = r.card_labels(its, k)?;
            r.card_heads(&its, k)?;
            r.card_groups(&its, k)?;
            r.card_rowcol(&its, k)?;
            r.step_nums(&its, k)?;
            if r.f.valuehead {
                bail!("valuehead");
            }
            r.no_diagram_labels(&its)?;
            slide_items[n] = (k, its);
        }
    }
    let mut blocks: Vec<V> = vec![];
    for (k, its) in slide_items.iter() {
        for it in its {
            for b in it.bl.items() {
                b.set("page", V::Int(*k));
                if let Some(bb) = it.bb {
                    let (x, y, w2, h2) = (bb[0] / 12700.0, bb[1] / 12700.0, bb[2] / 12700.0, bb[3] / 12700.0);
                    b.set("bbox", list(vec![V::Float(round2(x)), V::Float(round2(r.h - y - h2)), V::Float(round2(x + w2)), V::Float(round2(r.h - y))]));
                    b.set("_tmpbb", V::Bool(true));
                }
                blocks.push(b);
            }
        }
    }
    if rd.f.odpdeck {
        r.deck_titles(&blocks)?;
    }
    if rd.f.odpsolo {
        r.solo_titles(&blocks)?;
    }
    for b in &blocks {
        if gt(b, "_tmpbb") {
            b.pop("_tmpbb");
            b.pop("bbox");
        } else {
            b.pop("_tmpbb");
        }
    }
    Ok(())
}

fn collect_shapes<'a>(parent: N<'a>, path: &[i64], gno: &mut i64, out: &mut Vec<(N<'a>, Vec<i64>)>, depth: u32) -> R<()> {
    if depth > 100 {
        bail!("odp group depth");
    }
    for x in kids(parent) {
        let n = ln(x);
        if n == "g" {
            *gno += 1;
            let mut p = path.to_vec();
            p.push(*gno);
            collect_shapes(x, &p, gno, out, depth + 1)?;
        } else if matches!(n, "frame" | "custom-shape" | "rect" | "ellipse" | "polygon") {
            out.push((x, path.to_vec()));
        }
    }
    Ok(())
}

fn place(el: N) -> R<(f64, f64, f64, f64, Option<bool>)> {
    let (sx, sy, t) = (att(el, "x"), att(el, "y"), att(el, "transform"));
    let (x, y, w, h) = (length_pt(at(el, "x"))?, length_pt(at(el, "y"))?, length_pt(at(el, "width"))?, length_pt(at(el, "height"))?);
    let t = match t {
        Some(t) => t,
        None => return Ok((x, y, w, h, if sx.is_some() || sy.is_some() { Some(false) } else { None })),
    };
    let mut pt = vec![(x, y), (x + w, y), (x, y + h), (x + w, y + h)];
    let mut turned = false;
    let ch: Vec<char> = t.chars().collect();
    let rx = rxp!(r"(rotate|translate|skewX|skewY|scale|matrix)\s*\(([^)]*)\)");
    let num = rxp!(r"[-+]?[\d.]+(?:[eE][-+]?\d+)?");
    let fl = |a: &str| -> R<Option<f64>> {
        let c: Vec<char> = a.chars().collect();
        Ok(match num.ex(&c, 0, crate::structure::re::Mode::Match)? {
            Some(m) => c[m[0] as usize..m[1] as usize].iter().collect::<String>().parse::<f64>().ok(),
            None => None,
        })
    };
    let mut pos = 0usize;
    let mut steps = 0;
    while let Some(m) = rx.ex(&ch, pos, crate::structure::re::Mode::Search)? {
        steps += 1;
        if steps > 50 {
            bail!("odp transform");
        }
        pos = m[1] as usize;
        let op: String = ch[m[2] as usize..m[3] as usize].iter().collect();
        let arg: String = ch[m[4] as usize..m[5] as usize].iter().collect();
        let v: Vec<&str> = arg.split(|c: char| is_space(c) || c == ',').filter(|a| !a.is_empty()).collect();
        if op == "translate" {
            if v.is_empty() {
                return Ok((x, y, w, h, None));
            }
            let dx = length_pt(Some(v[0]))?;
            let dy = if v.len() > 1 { length_pt(Some(v[1]))? } else { 0.0 };
            for p in pt.iter_mut() {
                *p = (p.0 + dx, p.1 + dy);
            }
            continue;
        }
        let take = if op == "matrix" { v.len().min(4) } else { v.len() };
        let mut n = vec![];
        for a in &v[..take] {
            match fl(a)? {
                Some(f) => n.push(f),
                None => return Ok((x, y, w, h, None)),
            }
        }
        if n.is_empty() {
            return Ok((x, y, w, h, None));
        }
        let ang = if matches!(op.as_str(), "rotate" | "skewX" | "skewY") { if v[0].ends_with("deg") { n[0].to_radians() } else { n[0] } } else { 0.0 };
        match op.as_str() {
            "rotate" => {
                let (c, s) = (ang.cos(), ang.sin());
                for p in pt.iter_mut() {
                    *p = (p.0 * c + p.1 * s, p.1 * c - p.0 * s);
                }
                turned = turned || s.abs() > 0.02 || c < 0.0;
            }
            "skewX" => {
                for p in pt.iter_mut() {
                    *p = (p.0 + p.1 * ang.tan(), p.1);
                }
            }
            "skewY" => {
                for p in pt.iter_mut() {
                    *p = (p.0, p.1 + p.0 * ang.tan());
                }
            }
            "scale" => {
                for p in pt.iter_mut() {
                    *p = (p.0 * n[0], p.1 * n[n.len() - 1]);
                }
            }
            _ => {
                if v.len() < 6 || n.len() < 4 {
                    return Ok((x, y, w, h, None));
                }
                let (e, f) = (length_pt(Some(v[4]))?, length_pt(Some(v[5]))?);
                for p in pt.iter_mut() {
                    *p = (p.0 * n[0] + p.1 * n[2] + e, p.0 * n[1] + p.1 * n[3] + f);
                }
            }
        }
    }
    let x0 = pt.iter().map(|p| p.0).fold(f64::INFINITY, f64::min);
    let x1 = pt.iter().map(|p| p.0).fold(f64::NEG_INFINITY, f64::max);
    let y0 = pt.iter().map(|p| p.1).fold(f64::INFINITY, f64::min);
    let y1 = pt.iter().map(|p| p.1).fold(f64::NEG_INFINITY, f64::max);
    if !(x0.is_finite() && x1.is_finite() && y0.is_finite() && y1.is_finite()) {
        bail!("odp transform nan");
    }
    Ok((x0, y0, x1 - x0, y1 - y0, Some(turned)))
}

type Filled = HashMap<(Option<String>, Option<String>), (Option<String>, Option<String>, Option<String>)>;

fn filled_styles(rd: &Rdr) -> Filled {
    let roots: Vec<N> = rd.styles_root.iter().cloned().chain(std::iter::once(rd.content)).collect();
    let mut files: HashMap<Option<&str>, Option<&str>> = HashMap::new();
    for r in &roots {
        for i in iter_el(*r).filter(|i| ln(*i) == "fill-image") {
            files.insert(at(i, "name"), at(i, "href"));
        }
    }
    let mut out = Filled::new();
    if files.is_empty() {
        return out;
    }
    for r in &roots {
        for st in iter_el(*r).filter(|i| ln(*i) == "style") {
            let x = kids(st).into_iter().find(|x| matches!(ln(*x), "graphic-properties" | "drawing-page-properties")).unwrap_or(st);
            let kind = at(x, "fill").map(String::from);
            let file = files.get(&at(x, "fill-image-name")).copied().flatten().map(String::from);
            out.insert((at(st, "family").map(String::from), at(st, "name").map(String::from)), (kind, file, at(st, "parent-style-name").map(String::from)));
        }
    }
    out
}
fn fill_of(f: &Filled, family: &str, name: Option<&str>) -> Option<String> {
    let mut name = name.map(String::from);
    for _ in 0..9 {
        let (kind, file, parent) = match f.get(&(Some(family.to_string()), name.clone())) {
            Some(x) => x.clone(),
            None => return None,
        };
        if let Some(k) = kind.filter(|k| !k.is_empty()) {
            return if k == "bitmap" { file } else { None };
        }
        name = parent;
    }
    None
}
fn page_fills(filled: &Filled, page: N, size: (f64, f64)) -> R<Vec<Item>> {
    let mut out = vec![];
    if filled.is_empty() {
        return Ok(out);
    }
    for el in iter_el(page) {
        let typ = ln(el);
        if !matches!(typ, "page" | "custom-shape" | "rect" | "ellipse" | "polygon" | "path" | "frame" | "table-cell") {
            continue;
        }
        let families: &[&str] = match typ {
            "page" => &["drawing-page"],
            "table-cell" => &["table-cell"],
            _ => &["graphic", "presentation"],
        };
        let src = families.iter().filter_map(|f| fill_of(filled, f, at(el, "style-name"))).next();
        let src = match src {
            Some(s) if !s.is_empty() && !el.ancestors().skip(1).any(|a| a.is_element() && ln(a) == "notes") => s,
            _ => continue,
        };
        let bx = match typ {
            "page" => Some([0.0, 0.0, size.0, size.1]),
            "table-cell" => None,
            _ => {
                let p = place(el)?;
                Some([p.0, p.1, p.2, p.3])
            }
        };
        let alt: Vec<String> = kids(el).into_iter().filter(|x| matches!(ln(*x), "title" | "desc")).map(|x| text_of(x)).filter(|t| !t.is_empty()).collect();
        let alt = strip(&alt.join(" ")).to_string();
        let bx = bx.map(|b| [b[0] * 12700.0, b[1] * 12700.0, b[2] * 12700.0, b[3] * 12700.0]);
        out.push(Item { bb: bx, kind: "figure", bl: list(vec![dict(vec![("t", s("figure")), ("kind", s("image")), ("alt", s(&alt)), ("src", s(&src))])]) });
    }
    Ok(out)
}

fn rank_edges(bl: &[V], depth: u32) -> R<()> {
    if depth > 20 {
        bail!("odp edges depth");
    }
    let has_vl = |b: &V| &*b.text("t") == "p" && gt(b, "list") && b.has("_vl");
    let mut i = 0;
    while i < bl.len() {
        match &*bl[i].text("t") {
            "table" => {
                for row in bl[i].get("rows").map(|r| r.items()).unwrap_or_default() {
                    for cell in row.items() {
                        rank_edges(&cell.get("kids").map(|k| k.items()).unwrap_or_default(), depth + 1)?;
                    }
                }
            }
            "multi" => rank_edges(&bl[i].get("items").map(|k| k.items()).unwrap_or_default(), depth + 1)?,
            _ => {}
        }
        if !has_vl(&bl[i]) {
            bl[i].pop("_vl");
            i += 1;
            continue;
        }
        let mut j = i;
        while j < bl.len() && has_vl(&bl[j]) {
            j += 1;
        }
        let xs: Vec<f64> = bl[i..j].iter().map(|b| format!("{:.3}", gn(b, "_vl")).parse::<f64>().unwrap_or(0.0)).collect();
        let mut srt = xs.clone();
        srt.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        srt.dedup();
        let mut cl: Vec<(f64, i64)> = vec![];
        let (mut cur, mut last) = (-1i64, None::<f64>);
        for x in srt {
            if last.map_or(true, |l| x - l > 1.0) {
                cur += 1;
            }
            cl.push((x, cur));
            last = Some(x);
        }
        for (b, x) in bl[i..j].iter().zip(xs) {
            let r = cl.iter().find(|c| c.0 == x).map_or(0, |c| c.1);
            if let Some(l) = b.get("list") {
                l.set("level", V::Int(r));
            }
            b.pop("_vl");
        }
        i = j;
    }
    Ok(())
}

struct Slides {
    blocks: Vec<V>,
    k: i64,
}

impl<'a> Rdr<'a> {
    fn look(&self, style: Option<&str>) -> (Option<String>, Option<String>, Option<String>) {
        let n = style.map(String::from);
        (self.st.prop(&n, |s| s.gfill.clone()), self.st.prop(&n, |s| s.gline.clone()), self.st.prop(&n, |s| s.ganchor.clone()))
    }
}

fn grid_tables(mut items: Vec<Item>, empties: &[[f64; 4]], w: f64, fl: &Fl, shp: &HashMap<usize, (bool, bool)>) -> R<Vec<Item>> {
    let mut made: Vec<V> = vec![];
    for _ in 0..8 {
        let info = |bl: &V| shp.get(&vid(bl)).map(|x| dict(vec![("fill", V::Bool(x.0)), ("line", V::Bool(x.1))]));
        let res = slide_table(&items, empties, w, fl.gridlong, fl.slidetile, if fl.gridvis { Some(&info) } else { None })?;
        let (tab, used, bb, cards) = match res {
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
                    match (&tab, &cards) {
                        (Some(t), _) => new.push(Item { bb: Some(bb), kind: "figure", bl: list(vec![t.clone()]) }),
                        (None, Some(g)) => new.extend(g.iter().flatten().cloned()),
                        _ => {}
                    }
                    put = true;
                }
                continue;
            }
            new.push(it.clone());
        }
        items = new;
        if cards.is_some() {
            break;
        }
    }
    if made.len() > 1 {
        join_heads(items, w, &made, 0)
    } else {
        Ok(items)
    }
}

fn read_slides(rd: &mut Rdr, hc: &dyn Hc, chrome: &mut Vec<(String, String)>, fl: &Fl) -> R<Slides> {
    let content = rd.content;
    let pres = desc(content, "presentation");
    let mut hid_st: HashSet<Option<String>> = HashSet::new();
    for st in iter_el(content) {
        if ln(st) == "style" && kids(st).iter().any(|x| ln(*x) == "drawing-page-properties" && at(*x, "visibility") == Some("hidden")) {
            hid_st.insert(at(st, "name").map(String::from));
        }
    }
    let wh = page_wh(rd, pres)?;
    let filled = filled_styles(rd);
    let mut units = Units { w: wh.0 * 12700.0, h: wh.1 * 12700.0, cardcols: fl.cardcols, ..Default::default() };
    let mut k: i64 = 0;
    let mut slide_items: Vec<(i64, Vec<Item>)> = vec![];
    let mut fills: HashMap<i64, Vec<Item>> = HashMap::new();
    let pages: Vec<N> = pres.map(|p| kids_named(p, "page")).unwrap_or_default();
    for pg in pages {
        if hid_st.contains(&at(pg, "style-name").map(String::from)) {
            rd.warnings.push(format!("hidden slide skipped: {}", att(pg, "name").unwrap_or("")));
            continue;
        }
        k += 1;
        let mut items: Vec<Item> = vec![];
        let mut shapes: Vec<(N, Vec<i64>)> = vec![];
        let mut empties: Vec<[f64; 4]> = vec![];
        fills.insert(k, page_fills(&filled, pg, wh)?);
        let mut drawn: Vec<([f64; 4], Vec<i64>)> = vec![];
        let mut unplaced = false;
        let mut oshp: HashMap<usize, (bool, bool)> = HashMap::new();
        let mut mine: Vec<(V, Bx, Bx)> = vec![];
        let mut gno = 0i64;
        collect_shapes(pg, &[], &mut gno, &mut shapes, 0)?;
        for (fr, grp) in &shapes {
            let fr = *fr;
            let cls = at(fr, "class");
            if matches!(cls, Some("footer" | "date-time" | "page-number" | "header" | "notes" | "handout")) {
                if matches!(cls, Some("footer" | "header")) {
                    chrome.push((cls.unwrap().to_string(), norm(&itertext(fr))));
                }
                continue;
            }
            let (x, y, w, h, turned) = if rd.f.odpxy {
                place(fr)?
            } else {
                (length_pt(at(fr, "x"))?, length_pt(at(fr, "y"))?, length_pt(at(fr, "width"))?, length_pt(at(fr, "height"))?, Some(false))
            };
            let mut ctx = Ctx::new();
            let mut bl: Vec<V> = vec![];
            let tb = child(fr, "text-box");
            if ln(fr) == "frame" && tb.is_none() {
                bl = rd.frame(fr, &mut ctx)?;
                if let Some(tblc) = child(fr, "table") {
                    bl = match rd.table(tblc, &mut ctx)? {
                        Some(t) => vec![t],
                        None => vec![],
                    };
                }
            } else {
                ctx.nonum += 1;
                rd.container(Some(tb.unwrap_or(fr)), &mut ctx, &mut bl)?;
                ctx.nonum -= 1;
            }
            if bl.is_empty() {
                if matches!(ln(fr), "custom-shape" | "rect") && w > 0.0 && h > 0.0 && fl.slidetile {
                    let e = [x * 12700.0, y * 12700.0, w * 12700.0, h * 12700.0];
                    empties.push(e);
                    let lk = rd.look(at(fr, "style-name"));
                    if [&lk.0, &lk.1].iter().any(|v| v.as_deref().map_or(false, |v| v != "none")) {
                        drawn.push((e, grp.clone()));
                    }
                }
                continue;
            }
            rank_edges(&bl, 0)?;
            let kind: &'static str;
            if cls == Some("title") {
                let t: Vec<String> = bl.iter().filter(|b| &*b.text("t") == "p").map(|b| b.text("text").replace('\n', " ")).collect();
                bl = vec![dict(vec![("t", s("p")), ("text", s(&t.join(" "))), ("role", s("paragraph")), ("outline", V::Int(1)), ("style", dict(vec![])), ("slide_title", V::Bool(true))])];
                kind = "title";
            } else if cls == Some("outline") {
                if !rd.f.odpoutplain {
                    for b in &bl {
                        if &*b.text("t") == "p" && !gt(b, "list") {
                            b.set("list", dict(vec![("level", V::Int(0)), ("ordered", V::Bool(false)), ("marker", s("•")), ("explicit", V::Bool(true))]));
                        }
                    }
                }
                kind = "text";
            } else {
                let t0 = bl[0].text("t");
                kind = if &*t0 == "figure" || &*t0 == "table" { "figure" } else { "text" };
            }
            let bx = [x * 12700.0, y * 12700.0, w * 12700.0, h * 12700.0];
            let blv = list(bl.clone());
            items.push(Item { bb: Some(bx), kind, bl: blv.clone() });
            if !grp.is_empty() {
                units.path.insert(vid(&bl[0]), (bl[0].clone(), grp.clone()));
            }
            let (gfill, gline, ganchor) = rd.look(at(fr, "style-name"));
            let mut vis = (false, false);
            if gfill.is_some() || gline.is_some() {
                vis = (gfill.as_deref().map_or(false, |v| v != "none"), gline.as_deref().map_or(false, |v| v != "none"));
                oshp.insert(vid(&blv), vis);
            }
            let anchor = ganchor.filter(|a| !a.is_empty()).or_else(|| if ln(fr) == "frame" { Some("top".to_string()) } else { None });
            let sb = seen_box(bx, kind, &bl, turned == Some(true) || vis.0 || vis.1, anchor.as_deref())?;
            unplaced = unplaced || (turned.is_none() && kind == "text");
            for b in &bl {
                mine.push((b.clone(), sb.0, sb.1));
            }
            let arrow = child(fr, "enhanced-geometry").map_or(false, |eg| is_arrow(att(eg, "type").unwrap_or("")));
            for b in &bl {
                b.set("_body", V::Bool(cls == Some("outline")));
                if arrow {
                    b.set("_arrow", V::Bool(true));
                }
                if cls == Some("subtitle") {
                    b.set("_subph", V::Bool(true));
                }
            }
            if k == 1 {
                let fs = if matches!(cls, Some("subtitle" | "outline")) { rd.st.p_size(&at(fr, "style-name").map(String::from)).filter(|v| *v != 0.0) } else { None };
                for b in &bl {
                    if turned == Some(true) {
                        b.set("_unseen", V::Bool(true));
                    }
                    if let Some(fs) = fs {
                        if &*b.text("t") == "p" && b.get("style").and_then(|s| s.get("size")).map_or(false, |v| num_of(&Some(v)) == rd.st.default_size) {
                            b.set("_vsize", V::Float(fs));
                        }
                    }
                }
            }
        }
        let drawn = if unplaced { None } else { Some(Rc::new(drawn)) };
        for (b, full, texth) in mine {
            units.boxes.insert(vid(&b), BoxInfo { _keep: b, full, texth, drawn: drawn.clone() });
        }
        if rd.f.odpgrid && items.len() >= 4 {
            if !fl.slidegrid2 {
                bail!("odp grid: slidegrid2 off");
            }
            items = grid_tables(items, &empties, if wh.0 != 0.0 { wh.0 } else { 720.0 } * 12700.0, fl, &oshp)?;
        }
        slide_items.push((k, items));
    }
    let units = Rc::new(units);
    for (_, items) in slide_items.iter_mut() {
        let its = std::mem::take(items);
        *items = if rd.f.odpxy {
            units.order(its)?
        } else if rd.f.odpxmlorder {
            let mut o: Vec<Item> = its.iter().filter(|i| i.kind == "title").cloned().collect();
            o.extend(its.iter().filter(|i| i.kind != "title").cloned());
            o
        } else {
            order(its, false)?
        };
    }
    let hh = wh.1 * 12700.0;
    let mut gone: HashMap<i64, Vec<Item>> = HashMap::new();
    if fl.footfew {
        let all: Vec<Vec<Item>> = slide_items.iter().map(|x| x.1.clone()).collect();
        let run = super::slidectx::footers(&all, hh)?;
        for (k, its) in slide_items.iter_mut() {
            let mut keep = vec![];
            let mut off = vec![];
            for it in std::mem::take(its) {
                if super::slidectx::is_footer(&it, *k, hh, &run)? {
                    off.push(it);
                } else {
                    keep.push(it);
                }
            }
            if !off.is_empty() {
                for it in &off {
                    for b in it.bl.items() {
                        chrome.push(("footer".to_string(), b.text("text").to_string()));
                    }
                }
                gone.insert(*k, off);
            }
            *its = keep;
            for it in its.iter() {
                super::slidectx::strip_field(it, hh, &run)?;
            }
        }
    }
    for (_, its) in &slide_items {
        super::slidectx::number_boxes(its);
    }
    odp_passes(rd, hc, &mut slide_items, wh, Some(units.clone()), &gone)?;
    let mut blocks: Vec<V> = vec![];
    let mut sigs: Vec<Option<(bool, String)>> = vec![];
    let mut rpos: Vec<Option<(i64, i64)>> = vec![];
    for (k, oitems) in &slide_items {
        let none: Vec<Item> = vec![];
        for it in oitems.iter().chain(fills.get(k).unwrap_or(&none)) {
            let bl = it.bl.items();
            let mut sig: Option<(bool, String)> = None;
            if rd.f.odprep && it.kind != "title" && 1 <= bl.len() && bl.len() <= 2 {
                if bl.iter().all(|b| &*b.text("t") == "p") {
                    let sg: Vec<String> = bl.iter().map(|b| lower(&norm(&b.text("text")))).collect();
                    let sg = sg.join(" ");
                    if 0 < clen(&sg) && clen(&sg) <= 80 {
                        sig = Some((false, sg));
                    }
                } else if bl.len() == 1 && &*bl[0].text("t") == "figure" && &*bl[0].text("kind") == "image" && gt(&bl[0], "src") {
                    sig = Some((true, bl[0].text("src").to_string()));
                }
            }
            let pos = it.bb.map(|b| {
                let d = if hh != 0.0 { hh } else { 1.0 };
                ((b[0] / d * 40.0).round_ties_even() as i64, (b[1] / d * 40.0).round_ties_even() as i64)
            });
            for b in bl {
                b.set("page", V::Int(*k));
                if &*b.text("t") == "table" {
                    for row in b.get("rows").map(|r| r.items()).unwrap_or_default() {
                        for c in row.items() {
                            for x in c.get("kids").map(|r| r.items()).unwrap_or_default() {
                                x.set("page", V::Int(*k));
                            }
                        }
                    }
                }
                blocks.push(b);
                sigs.push(sig.clone());
                rpos.push(pos);
            }
        }
    }
    if rd.f.odprep {
        let mut pg: HashMap<(bool, String), HashSet<i64>> = HashMap::new();
        for (b, sg) in blocks.iter().zip(sigs.iter()) {
            if let Some(sg) = sg {
                let p = match b.get("page") {
                    Some(V::Int(p)) => p,
                    _ => bail!("page"),
                };
                pg.entry(sg.clone()).or_default().insert(p);
            }
        }
        let thr = f64::max(4.0, 0.5 * k as f64);
        let run: HashSet<(bool, String)> = pg.iter().filter(|(_, v)| v.len() as f64 >= thr).map(|(s, _)| s.clone()).collect();
        if !run.is_empty() {
            let mut at_pos: HashMap<((bool, String), Option<(i64, i64)>), HashSet<i64>> = HashMap::new();
            if rd.f.odprepkeep {
                for ((b, sg), pos) in blocks.iter().zip(sigs.iter()).zip(rpos.iter()) {
                    if let Some(sg) = sg {
                        if run.contains(sg) {
                            let p = match b.get("page") {
                                Some(V::Int(p)) => p,
                                _ => bail!("page"),
                            };
                            at_pos.entry((sg.clone(), *pos)).or_default().insert(p);
                        }
                    }
                }
            }
            let mut nb = vec![];
            for ((b, sg), pos) in blocks.into_iter().zip(sigs.into_iter()).zip(rpos.into_iter()) {
                if let Some(s) = sg {
                    if run.contains(&s) && !(rd.f.odprepkeep && !s.0 && at_pos.get(&(s.clone(), pos)).map_or(0, |v| v.len()) < 2) {
                        continue;
                    }
                }
                nb.push(b);
            }
            blocks = nb;
        }
    }
    let blocks = if fl.titlefirst { super::slidectx::title_first(blocks, hh / 12700.0)? } else {
        super::slidectx::clean(&blocks);
        blocks
    };
    Ok(Slides { blocks, k })
}

pub fn read_odp(path: &str, hc: &dyn Hc) -> R<OdpOut> {
    let z = match crate::e2e::detect::cached_zip(path) {
        Some(z) => z,
        None => std::rc::Rc::new(zip::open_lazy_odf(path)?),
    };
    if !z.has("content.xml") {
        bail!("no content.xml");
    }
    let cb = z.read("content.xml")?;
    let content = match load_part(&cb) {
        Ok(d) => d,
        Err(e) => bail!(format!("content.xml {}", e.0)),
    };
    let styles_doc = if z.has("styles.xml") {
        let sb = z.read("styles.xml")?;
        match load_part(&sb) {
            Ok(d) => Some(d),
            Err(e) => bail!(format!("styles.xml {}", e.0)),
        }
    } else {
        None
    };
    let mt: Vec<u8> = if z.has("mimetype") { z.read("mimetype")? } else { vec![] };
    let has = |p: &[u8]| mt.windows(p.len()).any(|w| w == p);
    if has(b"spreadsheet") {
        bail!("ods");
    }
    if !has(b"presentation") {
        bail!("not presentation");
    }
    let f = OFl::new(hc);
    let croot: N = content.doc.root_element();
    let sroot: Option<N> = styles_doc.as_ref().map(|d| d.doc.root_element());
    let st = Styles::new(&[sroot, Some(croot)], f.odpsizeunit, &f)?;
    let base = Rd::bare(720.0, 540.0, 0, hc)?;
    let mut rd = Rdr { z: &z, st, f, comments: vec![], warnings: vec![], lb: vec![[0, 0]], runs: vec![], ul: [0, 0], chk: false, fonts: vec![], enum_tail: false, npara: 0, hooks: Some(&base.hooks), styles_root: sroot, content: croot };
    let mut chrome: Vec<(String, String)> = vec![];
    let sl = read_slides(&mut rd, hc, &mut chrome, &base.f)?;
    let (mut title, mut author): (Option<String>, Option<String>) = (None, None);
    if z.has("meta.xml") {
        let raw = z.read("meta.xml")?;
        let m = match load_part(&raw) {
            Ok(d) => d,
            Err(e) => bail!(format!("meta.xml {}", e.0)),
        };
        for x in iter_el(m.doc.root_element()) {
            let n = ln(x);
            if n == "title" {
                let t = text_of(x);
                if !t.is_empty() {
                    title = Some(strip(&t).to_string());
                    continue;
                }
            }
            if n == "initial-creator" || n == "creator" {
                let t = text_of(x);
                if !t.is_empty() && author.as_deref().map_or(true, |a| a.is_empty()) {
                    author = Some(strip(&t).to_string());
                }
            }
        }
    }
    let mut ir = Ir::new();
    let blocks = {
        let mut t = ToIr::new(&mut ir);
        let mut bv = Vec::with_capacity(sl.blocks.len());
        for b in &sl.blocks {
            bv.push(t.val(b)?);
        }
        t.ir.new_list(bv)
    };
    Ok(OdpOut {
        ir,
        blocks,
        meta: vec![("title".into(), title), ("author".into(), author), ("creation date".into(), None), ("modification date".into(), None)],
        n_pages: std::cmp::max(1, sl.k),
        warnings: rd.warnings,
        comments: rd.comments,
        chrome,
    })
}

/// The box block of a text box anchored in a spreadsheet (OdfReader.frame on a sheet). Only plain paragraphs: lists,
/// tables, nested frames and capital styles read differently outside a presentation, so those are not taken here.
/// `frame` is the frame's node in content.xml; this reader keeps its own parse of the two parts.
pub fn sheet_textbox(zip: &crate::zipr::Zip, frame: roxmltree::NodeId, hc: &dyn Hc) -> R<Option<V>> {
    let content = load_part(&zip.read("content.xml")?)?;
    let styles = if zip.has("styles.xml") { Some(load_part(&zip.read("styles.xml")?)?) } else { None };
    let croot: N = content.doc.root_element();
    let sroot: Option<N> = styles.as_ref().map(|d| d.doc.root_element());
    let Some(fr) = content.doc.get_node(frame) else { bail!("ods: frame text-box") };
    let Some(tb) = fr.children().find(|x| x.is_element() && x.tag_name().name() == "text-box") else { bail!("ods: frame text-box") };
    let plain = tb.children().filter(|x| x.is_element()).all(|x| x.tag_name().name() == "p")
        && tb.descendants().skip(1).filter(|x| x.is_element()).all(|x| matches!(x.tag_name().name(), "p" | "span" | "s" | "tab" | "line-break" | "a"));
    let caps = [Some(croot), sroot].into_iter().flatten().any(|r| r.descendants().any(|x| x.attributes().any(|a| matches!(a.name(), "text-transform" | "font-variant"))));
    if !plain || caps {
        bail!("ods: frame text-box");
    }
    let f = OFl::new(hc);
    let st = Styles::new(&[sroot, Some(croot)], false, &f)?;
    let mut rd = Rdr { z: zip, st, f, comments: vec![], warnings: vec![], lb: vec![[0, 0]], runs: vec![], ul: [0, 0], chk: false, fonts: vec![], enum_tail: false, npara: 0, hooks: None, styles_root: sroot, content: croot };
    let mut ctx = Ctx::new();
    ctx.nonum = 1;
    let mut kids: Vec<V> = vec![];
    rd.container(Some(tb), &mut ctx, &mut kids)?;
    if ctx.page != 1 || !ctx.notes.is_empty() || !rd.comments.is_empty() || !rd.warnings.is_empty() {
        bail!("ods: frame text-box");
    }
    if kids.is_empty() {
        return Ok(None);
    }
    let filled = |x: &V| x.get("text").is_some_and(|t| matches!(t, V::Str(ref s) if !strip(s).is_empty()));
    let para = |x: &V| x.get("t").is_some_and(|t| matches!(t, V::Str(ref s) if &**s == "p"));
    let ne: Vec<&V> = kids.iter().filter(|x| para(x) && filled(x)).collect();
    if ne.len() == 1 && kids.iter().all(|x| x.ptr_eq(ne[0]) || (para(x) && !filled(x))) && rd.f.odttitlebox {
        ne[0].set("_bxn", V::Int(1));
    }
    rd.npara = 0;
    let b = dict(vec![("t", V::Str("box".into())), ("kids", list(kids)), ("shape", V::Str("textbox".into())), ("page", V::Int(1))]);
    if let Some(a) = rd.place_at(fr)? {
        b.set("at", a);
    }
    Ok(Some(b))
}

thread_local! {
    static LAST: std::cell::RefCell<String> = std::cell::RefCell::new(String::new());
}
#[pyfunction]
pub fn e2e_odp_last() -> String {
    LAST.with(|l| l.borrow().clone())
}
#[pyfunction]
pub fn e2e_odp_flag_names() -> Vec<String> {
    let mut v: Vec<String> = crate::pptx::core::FLAG_NAMES.iter().map(|x| x.to_string()).collect();
    v.extend(TAIL_FLAG_NAMES.iter().map(|x| x.to_string()));
    v.extend(ODF_FLAG_NAMES.iter().map(|x| x.to_string()));
    v
}

#[pyfunction]
pub fn e2e_odp_read_py<'py>(py: Python<'py>, path: &str, flags: &Bound<'py, PyDict>) -> PyResult<Option<Bound<'py, PyAny>>> {
    let mut m = HashMap::new();
    for (k, v) in flags.iter() {
        m.insert(k.extract::<String>()?, v.extract::<bool>()?);
    }
    let hc = HcMap(m);
    let res = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| read_odp(path, &hc)));
    let mut o = match res {
        Ok(Ok(o)) => o,
        Ok(Err(e)) => {
            LAST.with(|l| *l.borrow_mut() = e.0);
            return Ok(None);
        }
        Err(_) => {
            LAST.with(|l| *l.borrow_mut() = "panic".into());
            return Ok(None);
        }
    };
    LAST.with(|l| l.borrow_mut().clear());
    let d = PyDict::new(py);
    let bl = o.ir.to_py(py, &Val::List(o.blocks))?;
    d.set_item("blocks", bl)?;
    let meta = PyDict::new(py);
    for (k, v) in &o.meta {
        meta.set_item(k, v)?;
    }
    d.set_item("meta", meta)?;
    d.set_item("n_pages", o.n_pages)?;
    d.set_item("page_wh", py.None())?;
    let cl = PyList::empty(py);
    for (t, p) in &o.comments {
        let c = PyDict::new(py);
        c.set_item("text", t)?;
        c.set_item("page", p)?;
        cl.append(c)?;
    }
    d.set_item("comments", cl)?;
    d.set_item("warnings", PyList::new(py, &o.warnings)?)?;
    let cfg = PyDict::new(py);
    cfg.set_item("implicit_headings", false)?;
    d.set_item("cfg", cfg)?;
    d.set_item("chrome", PyList::new(py, o.chrome.iter().map(|(a, b)| (a.clone(), b.clone())).collect::<Vec<_>>())?)?;
    Ok(Some(d.into_any()))
}

pub fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(e2e_odp_read_py, m)?)?;
    m.add_function(wrap_pyfunction!(e2e_odp_last, m)?)?;
    m.add_function(wrap_pyfunction!(e2e_odp_flag_names, m)?)?;
    Ok(())
}

pub fn chart_data_table(zip: &crate::zipr::Zip, object: &[u8], hc: &dyn Hc) -> R<Option<V>> {
    let sub = load_part(object)?;
    let f = OFl::new(hc);
    let load = |name: &str| -> R<Vec<u8>> { zip.read(name) };
    let content = load_part(&load("content.xml")?)?;
    let styles = if zip.has("styles.xml") { Some(load_part(&load("styles.xml")?)?) } else { None };
    let croot = content.doc.root_element();
    let sroot = styles.as_ref().map(|d| d.doc.root_element());
    let st = Styles::new(&[sroot, Some(croot)], f.odpsizeunit, &f)?;
    let mut rd = Rdr { z: zip, st, f, comments: vec![], warnings: vec![], lb: vec![[0, 0]], runs: vec![], ul: [0, 0], chk: false, fonts: vec![], enum_tail: false, npara: 0, hooks: None, styles_root: sroot, content: croot };
    let Some(tbl) = sub.doc.root_element().descendants().find(|x| x.is_element() && x.tag_name().name() == "table") else { return Ok(None) };
    rd.table(tbl, &mut Ctx::new())
}

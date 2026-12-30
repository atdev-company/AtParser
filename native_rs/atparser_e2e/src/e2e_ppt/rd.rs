// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use super::px::*;
use crate::bail;
use crate::docx::Rels;
use crate::pptx::core::*;
use crate::util::*;
use crate::val::*;
use crate::e2e_ppt::fxml::{attr, child, children, desc, ln};
use crate::zipr::Zip;
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

pub const EMU: f64 = 12700.0;

pub trait Hc {
    fn on(&self, name: &str) -> bool;
}

macro_rules! tail_flags {
    ($($n:ident),*) => {
        #[derive(Clone, Default)]
        pub struct Fl { $(pub $n: bool),*, pub r6off: Vec<String> }
        impl Fl {
            pub fn new(h: &dyn Hc) -> Fl {
                let off = std::env::var("ATPARSER_PPTX_OFF").unwrap_or_default();
                Fl { $($n: h.on(stringify!($n))),*, r6off: off.split(',').map(|x| x.to_string()).collect() }
            }
        }
        pub const TAIL_FLAG_NAMES: &[&str] = &[$(stringify!($n)),*];
    };
}
tail_flags!(
    smartgrid, dgmlead, dgmbul,
    boldcolon, boldlead, boldover, boldpara, capnotitle, cardhead, cardlabel, clcol, clgrp, clicon, clrow, colonlead, colonlead2, colontitle, covtitle, decktitle, fillnot,
    chartfmt, chartraw, chartcat, chartmulti, robust97, fmtsect, fmtzero, fmtesc, mathparen, mathfn,
    footfew, context_marks, slidegrid2, slidetile, cardcols, pptxdate, lonesize, slotsame, titlefirst, boxtitles, leadbullet, arrowlabel, valuehead,
    footlow, glyphtop, gridlong, gridvis, leadlabel, leadplain, leadslide, longtitle, mathnotitle, phlabel, repband, repband2, repfig, solonotab, solotitle, stepnum,
    subtitleph, tablestack, tbllabel, tblover2, titlebold, titlepar, toptitle, twintitle
);
impl Fl {
    pub fn r6(&self, n: &str) -> bool {
        !self.r6off.iter().any(|x| x == n)
    }
}

pub fn core_flags(h: &dyn Hc, r6off: &[String], legacy: bool) -> Flags {
    let hv: Vec<bool> = FLAG_NAMES.iter().map(|n| h.on(n)).collect();
    let numsp = !r6off.iter().any(|x| x == "numsp");
    let tblrow1 = !r6off.iter().any(|x| x == "tblrow1");
    let mut f = Flags::from_slice(&hv, numsp, tblrow1);
    f.smart = true;
    f.smartgrid = h.on("smartgrid");
    f.dgmlead = h.on("dgmlead");
    f.dgmbul = h.on("dgmbul");
    if legacy {
        let l: Vec<bool> = ["pptnestnote", "pptnestind", "pptstarsp", "pptlead", "pptlead2", "pptleadtab"].iter().map(|n| h.on(n)).collect();
        f = f.legacy(l[0], l[1], l[2], l[3], l[4], l[5]);
    }
    f
}

pub(crate) struct Memo {
    ftr_dep: bool,
    pre: bool,
    ftr: Vec<(String, i64)>,
    out: Rc<SlideOut>,
}

pub struct Rd {
    pub z: Rc<Zip>,
    pub cache: RefCell<Cache>,
    pub cf: Flags,
    pub f: Fl,
    pub w: f64,
    pub h: f64,
    pub slides: Vec<String>,
    pub warnings: Vec<String>,
    pub notes: Vec<(i64, String)>,
    pub deck_ref: f64,
    pub cur_slide: i64,
    pub conts: Vec<[f64; 4]>,
    pub empties: Vec<[f64; 4]>,
    pub units: Option<Rc<super::odf::units::Units>>,
    pub cur_part: String,
    pub layout_part: String,
    pub master_part: String,
    pub shpinfo: Vec<(V, V)>,
    pub row_top: bool,
    pub(crate) memo: HashMap<String, Memo>,
    pub(crate) ftr_cnt: HashMap<String, i64>,
    pub chrome: Vec<(String, String)>,
    pub legacy: bool,
    pub hooks: super::chart::RsHooks,
}

pub(crate) fn is_arrow(prst: &str) -> bool {
    let p = prst.to_ascii_lowercase();
    ["arrow", "chevron", "callout", "homeplate", "pentagon"].iter().any(|k| p.contains(k))
}

pub struct Read {
    pub blocks: Vec<V>,
    pub w: f64,
    pub h: f64,
    pub n_slides: usize,
    pub warnings: Vec<String>,
    pub notes: Vec<(i64, String)>,
    pub chrome: Vec<(String, String)>,
    pub title: Option<String>,
    pub author: Option<String>,
}

impl Rd {
    pub fn from_deck(z: Rc<Zip>, h: &dyn Hc, deck: Option<crate::pptbuild::build::Presentation>) -> R<Rd> {
        let legacy = deck.is_some();
        let f = Fl::new(h);
        let cf = core_flags(h, &f.r6off, legacy);
        let row_top = cf.pptxxy;
        let hooks = super::chart::RsHooks::new(super::chart::HookFlags { chartfmt: f.chartfmt, chartraw: f.chartraw, chartcat: f.chartcat, chartmulti: f.chartmulti, robust97: f.robust97, fmtsect: f.fmtsect, fmtzero: f.fmtzero, fmtesc: f.fmtesc, mathparen: f.mathparen, mathfn: f.mathfn });
        let mut rd = Rd {
            z,
            cache: RefCell::new(Cache::new()),
            cf,
            f,
            w: 720.0,
            h: 540.0,
            slides: vec![],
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
            row_top,
            memo: HashMap::new(),
            ftr_cnt: HashMap::new(),
            chrome: vec![],
            legacy,
            hooks,
        };
        if let Some(deck) = deck {
            rd.w = deck.width as f64 / EMU;
            rd.h = deck.height as f64 / EMU;
            rd.slides = deck.slides;
            if deck.hidden > 0 {
                rd.warnings.push(format!("{} hidden slide(s) skipped", deck.hidden));
            }
        } else {
            rd.init()?;
        }
        Ok(rd)
    }
    fn init(&mut self) -> R<()> {
        let pres = "ppt/presentation.xml";
        if !self.z.has(pres) {
            bail!("no presentation.xml");
        }
        let pd = get_doc(&self.z, &self.cache, pres)?;
        let root = pd.doc.root_element();
        let prels = get_rels(&self.z, &self.cache, pres)?;
        let sz = desc(Some(root), "sldSz");
        let pi = |s: Option<&str>, d: i64| -> R<i64> {
            match s {
                None => Ok(d),
                Some(x) => match py_int(x)? {
                    Some(v) => Ok(v),
                    None => bail!("valueerror"),
                },
            }
        };
        if let Some(s) = sz {
            self.w = pi(attr(Some(s), "cx"), 9144000)? as f64 / EMU;
            self.h = pi(attr(Some(s), "cy"), 6858000)? as f64 / EMU;
        }
        let lst = desc(Some(root), "sldIdLst");
        let mut hidden = 0;
        for s in children(lst, "sldId") {
            let tgt = match prels.get(rid(Some(s), "id")) {
                Some(r) => r.tgt.clone(),
                None => continue,
            };
            if tgt.is_empty() || !self.z.has(&tgt) {
                continue;
            }
            let raw = self.z.read(&tgt)?;
            let head = &raw[..raw.len().min(4096)];
            if hidden_show0(head) {
                hidden += 1;
                continue;
            }
            self.cache.borrow_mut().rawbuf.insert(tgt.clone(), raw);
            self.slides.push(tgt);
        }
        if hidden > 0 {
            self.warnings.push(format!("{} hidden slide(s) skipped", hidden));
        }
        Ok(())
    }

    pub fn slide_items(&mut self, part: &str, pre: bool, own: bool) -> R<(Rc<Rels>, Vec<Item>)> {
        let mut ftr_key: Vec<(String, i64)> = if self.memo.get(part).is_some_and(|m| !m.ftr_dep) {
            Vec::new()
        } else {
            self.ftr_cnt.iter().map(|(k, v)| (k.clone(), *v)).collect()
        };
        ftr_key.sort();
        let hit: Option<Rc<SlideOut>> = self.memo.get(part).and_then(|m| if !m.ftr_dep || (m.pre == pre && m.ftr == ftr_key) { Some(m.out.clone()) } else { None });
        let out: Rc<SlideOut> = match hit {
            Some(o) => o,
            None => {
                let o = Rc::new(slide_items(&self.z, &self.cache, part, &self.cf, self.w, self.h, pre, self.ftr_cnt.clone(), self.row_top, Some(&self.hooks), 0)?);
                self.memo.insert(part.to_string(), Memo { ftr_dep: o.ftr_dep, pre, ftr: ftr_key, out: o.clone() });
                o
            }
        };
        self.conts = out.conts.clone();
        self.empties = out.empties.clone();
        self.layout_part = out.layout.clone().unwrap_or_default();
        self.master_part = out.master.clone().unwrap_or_default();
        self.row_top = out.row_top;
        if pre {
            for k in &out.ftr_inc {
                *self.ftr_cnt.entry(k.clone()).or_insert(0) += 1;
            }
        }
        for (k, t) in &out.chrome {
            self.chrome.push((k.to_string(), t.clone()));
        }
        let out = if own && self.legacy {
            self.memo.remove(part);
            match Rc::try_unwrap(out) {
                Ok(out) => {
                    self.shpinfo = out.shpinfo;
                    return Ok((out.srels, out.items));
                }
                Err(shared) => shared,
            }
        } else { out };
        if own {
            let mut m: HashMap<usize, V> = HashMap::new();
            let items: Vec<Item> = out.items.iter().map(|it| Item { bb: it.bb, kind: it.kind, bl: dcopy(&it.bl, &mut m) }).collect();
            self.shpinfo = out.shpinfo.iter().map(|(bl, info)| (dcopy(bl, &mut m), dcopy(info, &mut m))).collect();
            Ok((out.srels.clone(), items))
        } else {
            self.shpinfo = out.shpinfo.clone();
            Ok((out.srels.clone(), out.items.clone()))
        }
    }
    pub fn shp(&self, bl: &V) -> Option<V> {
        self.shpinfo.iter().find(|(k, _)| same(k, bl)).map(|(_, v)| v.clone())
    }

    pub fn foot_sig(&self, it: &Item) -> Option<(i64, i64, i64)> {
        let bb = it.bb?;
        if it.kind != "text" {
            return None;
        }
        let bl = it.bl.items();
        if bl.len() != 1 || &*tt(&bl[0]) != "p" || gt(&bl[0], "list") {
            return None;
        }
        if clen(&bl[0].text("text")) > 60 || bb[1] < 0.91 * self.h * EMU {
            return None;
        }
        let r = |v: f64, d: f64| round_i(v / (d * EMU) * 100.0);
        Some((r(bb[0], self.w), r(bb[1], self.h), r(bb[2], self.w)))
    }
    pub fn cap_chrome(&mut self, its: &[Item]) {
        for it in its {
            let bb = match it.bb {
                Some(b) => b,
                None => continue,
            };
            let kd = if (bb[1] + bb[3] / 2.0) < self.h * EMU / 2.0 { "header" } else { "footer" };
            for b in it.bl.items() {
                if &*tt(&b) == "p" {
                    self.chrome.push((kd.to_string(), b.text("text").to_string()));
                }
            }
        }
    }
    pub fn rep_sig(&self, it: &Item) -> R<Option<String>> {
        let r2 = self.f.repband2;
        let bb = match it.bb {
            Some(b) if it.kind == "text" => b,
            _ => return Ok(None),
        };
        let bl = it.bl.items();
        if !(1 <= bl.len() && bl.len() <= if r2 { 3 } else { 1 }) {
            return Ok(None);
        }
        if bl.iter().any(|b| &*tt(b) != "p" || gt(b, "list") || gt(b, "outline")) {
            return Ok(None);
        }
        let parts: Vec<String> = bl.iter().map(|b| norm(&b.text("text"))).collect();
        let joined = parts.join(" ");
        let tx = strip(&joined);
        let n = clen(tx);
        if !(3 <= n && n <= if r2 { 400 } else { 90 }) {
            return Ok(None);
        }
        let (tb, bbn) = if r2 { (0.2, 0.8) } else { (0.15, 0.85) };
        if bb[3] <= 0.2 * self.h * EMU && (bb[1] + bb[3] <= tb * self.h * EMU || bb[1] >= bbn * self.h * EMU) {
            return Ok(Some(lower(tx)));
        }
        Ok(None)
    }

    pub fn read_blocks(&mut self) -> R<Vec<V>> {
        let mut tmr = std::time::Instant::now();
        let mut blocks: Vec<V> = vec![];
        let mut sz: Vec<(f64, usize)> = vec![];
        self.ftr_cnt = HashMap::new();
        let mut band: Vec<((i64, i64, i64), i64)> = vec![];
        let slides = self.slides.clone();
        let mut few: Vec<Vec<Item>> = vec![];
        for part in &slides {
            let (_, its) = self.slide_items(part, true, false)?;
            if self.f.footfew {
                few.push(its.clone());
            }
            let mut sigs: Vec<(i64, i64, i64)> = vec![];
            for it in &its {
                if let Some(s) = self.foot_sig(it) {
                    if !sigs.contains(&s) {
                        sigs.push(s);
                    }
                }
            }
            for sg in sigs {
                match band.iter_mut().find(|e| e.0 == sg) {
                    Some(e) => e.1 += 1,
                    None => band.push((sg, 1)),
                }
            }
            for it in &its {
                if it.kind == "text" {
                    for b in it.bl.items() {
                        if &*tt(&b) == "p" && has_style(&b) {
                            sz.push((gn(&sty(&b), "size"), clen(&b.text("text"))));
                        }
                    }
                }
            }
        }
        sz.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal).then(a.1.cmp(&b.1)));
        let tot: usize = sz.iter().map(|x| x.1).sum();
        let mut acc = 0usize;
        self.deck_ref = 0.0;
        for (size, n) in &sz {
            acc += n;
            if acc * 2 >= tot {
                self.deck_ref = *size;
                break;
            }
        }
        crate::pptx::tick("r.pre", &mut tmr);
        let nsl = slides.len();
        let fr = if self.f.footlow { 0.4 } else { 0.6 };
        let foot: Vec<i64> = band.iter().filter(|(_, c)| nsl >= 3 && (*c as f64) >= fr * nsl as f64 && *c as f64 >= 3.0).map(|(sg, _)| sg.1).collect();
        let mut rep: Vec<String> = vec![];
        if self.f.repband && nsl >= 6 {
            let mut rc: Vec<(String, i64)> = vec![];
            for part in &slides {
                let (_, its) = self.slide_items(part, false, false)?;
                let mut sigs: Vec<String> = vec![];
                for it in &its {
                    if let Some(s) = self.rep_sig(it)? {
                        if !sigs.contains(&s) {
                            sigs.push(s);
                        }
                    }
                }
                for s in sigs {
                    match rc.iter_mut().find(|e| e.0 == s) {
                        Some(e) => e.1 += 1,
                        None => rc.push((s, 1)),
                    }
                }
            }
            for (s, c) in rc {
                if (c as f64) >= f64::max(5.0, 0.6 * nsl as f64) {
                    rep.push(s);
                }
            }
        }
        let few = if self.f.footfew { Some(super::slidectx::footers(&few, self.h * EMU)?) } else { None };
        let dates = if self.f.pptxdate { self.typed_date()? } else { None };
        for (k0, part) in slides.iter().enumerate() {
            let k = (k0 + 1) as i64;
            crate::pptx::tick("r.rep", &mut tmr);
            let (srels, mut items) = self.slide_items(part, false, true)?;
            crate::pptx::tick("r.main_si", &mut tmr);
            if self.row_top && self.f.cardcols {
                items = self.order_items(items)?;
            }
            let mut off: Vec<Item> = vec![];
            if let Some(run) = &few {
                let hh = self.h * EMU;
                let mut keep = Vec::with_capacity(items.len());
                for it in items {
                    if super::slidectx::is_footer(&it, k, hh, run)? {
                        off.push(it);
                    } else {
                        keep.push(it);
                    }
                }
                items = keep;
                self.cap_chrome(&off);
                for it in &items {
                    super::slidectx::strip_field(it, hh, run)?;
                }
            }
            if !foot.is_empty() {
                let (hit, keep): (Vec<Item>, Vec<Item>) = items.into_iter().partition(|it| self.foot_sig(it).map_or(false, |s| foot.contains(&s.1)));
                self.cap_chrome(&hit);
                items = keep;
            }
            let mut dropped: Vec<Item> = vec![];
            if !rep.is_empty() {
                let mut keep = vec![];
                for it in items {
                    if self.rep_sig(&it)?.map_or(false, |s| rep.contains(&s)) {
                        dropped.push(it);
                    } else {
                        keep.push(it);
                    }
                }
                items = keep;
                self.cap_chrome(&dropped);
            }
            items = self.grid_tables(items)?;
            super::slidectx::number_boxes(&items);
            self.cur_part = part.clone();
            for it in &items {
                if self.shp(&it.bl).map_or(false, |i| is_arrow(&i.text("prst"))) {
                    for b in it.bl.items() {
                        b.set("_arrow", V::Bool(true));
                    }
                }
            }
            if k == 1 && slides.len() >= 3 && self.f.context_marks {
                self.mark_unseen(part, &items)?;
            }
            if self.f.r6("glyphbul") {
                items = self.glyph_bullets(items)?;
            }
            if !items.iter().any(|it| it.kind == "title") {
                self.subtitle_title(&mut items, nsl)?;
            }
            if !items.iter().any(|it| it.kind == "title") && !items.iter().any(|it| it.bl.items().iter().any(|b| gt(b, "slide_title"))) {
                let extra: Vec<Item> = if self.f.repband2 { dropped.clone() } else { vec![] };
                self.implicit_title(&mut items, &extra, &off)?;
            }
            self.cur_slide = k;
            self.ph_labels(&items)?;
            self.lead_labels(&items)?;
            self.box_titles(&items)?;
            self.tbl_labels(&items)?;
            self.bold_labels2(&items)?;
            self.lead_slide(&items)?;
            items = self.card_labels(items, k)?;
            self.card_heads(&items, k)?;
            self.card_groups(&items, k)?;
            self.card_rowcol(&items, k)?;
            self.step_nums(&mut items, k)?;
            if self.f.valuehead {
                bail!("valuehead");
            }
            self.no_diagram_labels(&items)?;
            if self.f.r6("stacklist") {
                self.stack_lists(&items)?;
            }
            crate::pptx::tick("r.rules", &mut tmr);
            let mut tail: Vec<Item> = vec![];
            if let Some((p, it)) = &dates {
                if p == part {
                    let mut memo = HashMap::new();
                    tail.push(Item { bb: it.bb, kind: it.kind, bl: dcopy(&it.bl, &mut memo) });
                }
            }
            tail.extend(self.fills(part, &srels)?);
            for it in items.iter().chain(&tail) {
                let bbox = it.bb.map(|bb| {
                    let (x, y, w, h) = (bb[0] / EMU, bb[1] / EMU, bb[2] / EMU, bb[3] / EMU);
                    [round2(x), round2(self.h - y - h), round2(x + w), round2(self.h - y)]
                });
                for b in it.bl.items() {
                    b.set("page", V::Int(k));
                    if let Some([x0, y0, x1, y1]) = bbox {
                        b.set("bbox", list(vec![V::Float(x0), V::Float(y0), V::Float(x1), V::Float(y1)]));
                    }
                    blocks.push(b);
                }
            }
            crate::pptx::tick("r.page", &mut tmr);
            for k2 in srels.order.iter() {
                let r = srels.map.get(k2).unwrap();
                if r.typ == "notesSlide" && self.z.has(&r.tgt) {
                    let raw = self.z.read(&r.tgt)?;
                    if raw.windows(4).any(|w| w == b"<!--") || raw.windows(2).any(|w| w == b"<?") && !raw.starts_with(b"<?xml") {
                        bail!("notes comment / pi");
                    }
                    let txt = match load_fx(raw) {
                        Ok(d) => notes_text(&d),
                        Err(_) => bail!("notes xml"),
                    };
                    if !txt.is_empty() {
                        self.notes.push((k, txt));
                    }
                }
            }
        }
        crate::pptx::tick("r.notes", &mut tmr);
        if self.f.repfig {
            blocks = self.rep_figs(blocks, nsl)?;
        }
        Ok(blocks)
    }

    fn rep_figs(&self, blocks: Vec<V>, nsl: usize) -> R<Vec<V>> {
        let mut pages: Vec<(Rc<str>, Vec<i64>)> = vec![];
        let isimg = |b: &V| &*tt(b) == "figure" && &*b.text("kind") == "image";
        for b in &blocks {
            if isimg(b) && gt(b, "src") {
                let src = b.text("src");
                let pg = match b.get("page") {
                    Some(V::Int(i)) => i,
                    _ => bail!("page"),
                };
                match pages.iter_mut().find(|e| e.0 == src) {
                    Some(e) => {
                        if !e.1.contains(&pg) {
                            e.1.push(pg)
                        }
                    }
                    None => pages.push((src, vec![pg])),
                }
            }
        }
        let thr = f64::max(4.0, 0.5 * nsl as f64);
        let run: Vec<Rc<str>> = pages.iter().filter(|(_, pg)| pg.len() as f64 >= thr).map(|(s, _)| s.clone()).collect();
        let area = self.w * self.h;
        let mut out = vec![];
        for b in blocks {
            if isimg(&b) {
                let tiny = match b.get("bbox") {
                    Some(bb @ V::List(_)) if bb.truthy() => (nth_num(&bb, 2) - nth_num(&bb, 0)) * (nth_num(&bb, 3) - nth_num(&bb, 1)) < 0.01 * area,
                    _ => false,
                };
                let inrun = match b.get("src") {
                    Some(V::Str(s)) => run.iter().any(|r| *r == s),
                    _ => false,
                };
                if inrun || tiny {
                    continue;
                }
            }
            out.push(b);
        }
        Ok(out)
    }

    pub fn read(&mut self) -> R<Read> {
        let mut blocks = self.read_blocks()?;
        if self.f.decktitle {
            self.deck_titles(&blocks)?;
        }
        if self.f.solotitle {
            self.solo_titles(&blocks)?;
        }
        let mut lv: Vec<i64> = vec![];
        for b in &blocks {
            if gt(b, "slide_title") && !gt(b, "implicit_title") {
                match b.get("outline") {
                    Some(V::Int(i)) => lv.push(i),
                    _ => bail!("outline kind"),
                }
            }
        }
        if !lv.is_empty() {
            let mut set: Vec<i64> = lv.clone();
            set.sort();
            set.dedup();
            let mut top = set[0];
            let mut best = lv.iter().filter(|x| **x == top).count();
            for s in set.iter().skip(1) {
                let c = lv.iter().filter(|x| *x == s).count();
                if c > best {
                    best = c;
                    top = *s;
                }
            }
            for b in &blocks {
                if gt(b, "implicit_title") {
                    b.set("outline", V::Int(top));
                }
            }
        }
        if !blocks.iter().any(|b| gt(b, "slide_title") && matches!(b.get("outline"), Some(V::Int(1)))) {
            for b in &blocks {
                if gt(b, "slide_title") {
                    b.set("outline", V::Int(1));
                }
            }
        }
        if self.f.titlefirst {
            blocks = super::slidectx::title_first(blocks, self.h)?;
        } else {
            super::slidectx::clean(&blocks);
        }
        let (title, author) = self.meta()?;
        Ok(Read { blocks, w: self.w, h: self.h, n_slides: self.slides.len(), warnings: self.warnings.clone(), notes: self.notes.clone(), chrome: self.chrome.clone(), title, author })
    }

    fn meta(&self) -> R<(Option<String>, Option<String>)> {
        let (mut title, mut author) = (None, None);
        if self.z.has("docProps/core.xml") {
            let raw = self.z.read("docProps/core.xml")?;
            if raw.windows(4).any(|w| w == b"<!--") {
                bail!("core.xml comment");
            }
            let d = match load_part(&raw) {
                Ok(d) => d,
                Err(_) => bail!("core.xml"),
            };
            for c in d.doc.root_element().children().filter(|c| c.is_element()) {
                let n = c.tag_name().name();
                let t = c.text().unwrap_or("");
                if n == "title" && !t.is_empty() {
                    title = Some(strip(t).to_string());
                } else if n == "creator" && !t.is_empty() {
                    author = Some(strip(t).to_string());
                }
            }
        }
        Ok((title, author))
    }
}

pub fn round2(x: f64) -> f64 {
    let scaled = x * 100.0;
    if scaled.abs() < (1u64 << 52) as f64 && scaled.fract().abs() != 0.5 {
        return scaled.round_ties_even() / 100.0;
    }
    format!("{:.2}", x).parse::<f64>().unwrap_or(x)
}

fn hidden_show0(h: &[u8]) -> bool {
    let n = h.len();
    let mut i = 0;
    while i < n {
        if h[i] != b'<' {
            i += 1;
            continue;
        }
        let mut j = i + 1;
        let mut k = j;
        while k < n && (h[k].is_ascii_alphanumeric() || h[k] == b'_') {
            k += 1;
        }
        if k > j && k < n && h[k] == b':' {
            j = k + 1;
        }
        if h[j..].starts_with(b"sld") {
            let e = j + 3;
            let wordnext = e < n && (h[e].is_ascii_alphanumeric() || h[e] == b'_');
            if !wordnext {
                let mut p = e;
                while p < n && h[p] != b'>' {
                    if matches!(h[p], b' ' | b'\t' | b'\n' | b'\r' | 0x0b | 0x0c) && h[p + 1..].starts_with(b"show=\"") {
                        let q = p + 1 + 6;
                        if h[q..].starts_with(b"0\"") || h[q..].starts_with(b"false\"") {
                            return true;
                        }
                    }
                    p += 1;
                }
            }
        }
        i += 1;
    }
    false
}

fn notes_text(d: &FxPart) -> String {
    let mut texts: Vec<String> = vec![];
    for sp in d.doc.root_element().descendants().filter(|n| n.is_element()) {
        if ln(sp) == "sp" {
            let ph = desc(Some(sp), "ph");
            if attr(ph, "type") == Some("body") {
                for p in sp.descendants().filter(|n| n.is_element() && ln(*n) == "p") {
                    let parts: Vec<&str> = p.descendants().filter(|n| n.is_element() && ln(*n) == "t").map(|x| x.text().unwrap_or("")).collect();
                    texts.push(parts.join(" "));
                }
            }
        }
    }
    texts.into_iter().filter(|x| !blank(x)).collect::<Vec<_>>().join("\n")
}

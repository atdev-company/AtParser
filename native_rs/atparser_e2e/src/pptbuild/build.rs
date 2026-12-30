// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use std::fmt::Write as _;
use super::model::*;
use super::num::*;
use super::shapes::*;
use super::text::*;
use crate::docbuild::{er, sl, u16le, u32le, utf16_replace, Er, R};

const NS: &str = "xmlns:a=\"http://schemas.openxmlformats.org/drawingml/2006/main\" xmlns:p=\"http://schemas.openxmlformats.org/presentationml/2006/main\" xmlns:r=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships\"";
const RELS_HEAD: &str = "<?xml version=\"1.0\" encoding=\"UTF-8\"?><Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\">";

fn hf_info(d: &[u8], h: &Rec) -> R<(u32, std::collections::HashMap<u16, String>)> {
    let kids = h.children(d)?;
    let at: Vec<&Rec> = kids.iter().filter(|y| y.ty == 4058).collect();
    if at.len() != 1 || at[0].len != 4 {
        return Err(U!());
    }
    let mut texts = std::collections::HashMap::new();
    for y in &kids {
        if y.ty == 4026 {
            texts.insert(y.inst, utf16_replace(y.data(d)));
        }
    }
    Ok((u16le(d, at[0].body + 2)? as u32, texts))
}
fn footer_text(m: &Model, slide: &Slide, master: &(Rec, Vec<TextObj>)) -> R<Option<String>> {
    let d = &m.deck.d;
    let doc = m.deck.record_at_persist(m.deck.doc_ref)?;
    let mut src: Vec<Rec> = slide.rec.children(d)?.into_iter().filter(|x| x.ty == 4057).collect();
    if src.is_empty() {
        src = master.0.children(d)?.into_iter().filter(|x| x.ty == 4057).collect();
    }
    if src.is_empty() {
        src = doc.children(d)?.into_iter().filter(|x| x.ty == 4057 && x.inst == 3).collect();
    }
    for h in src {
        let (flags, texts) = match hf_info(d, &h) {
            Ok(x) => x,
            Err(Er::U) => continue,
            Err(e) => return Err(e),
        };
        if flags & 0x20 != 0 {
            let t2 = texts.get(&2).cloned().unwrap_or_default();
            let ft = t2.trim_matches(|c| c == '\0' || c == ' ');
            if !ft.is_empty() {
                return Ok(Some(t2.split('\0').next().unwrap_or("").to_string()));
            }
        }
    }
    Ok(None)
}
fn notes_walk(cx: &Cx, sh: &Shape, texts: &[TextObj], out: &mut Vec<(String, Vec<(usize, u32, i64)>)>, depth: u32) -> R<()> {
    if depth > 150 {
        return Err(B!());
    }
    let d = cx.d;
    if sh.grp_kind {
        for k in &sh.kids {
            notes_walk(cx, k, texts, out, depth + 1)?;
        }
        return Ok(());
    }
    for c in &sh.clientdata {
        if c.ty == 3011 && *c.data(d).get(4).ok_or(F!())? == 12 && sh.text.is_some() {
            let recs = sh.text.unwrap().children(d)?;
            let rf = recs.iter().find(|r| r.ty == 3998);
            let owned;
            let t: &TextObj = if let Some(r) = rf {
                let idx = u32le(d, r.body)? as usize;
                if idx >= texts.len() {
                    continue;
                }
                &texts[idx]
            } else {
                owned = parse_text(d, &recs)?;
                &owned
            };
            let tcl;
            let t: &TextObj = if lo_mode() {
                let mut c = t.clone();
                if parse_styletext(d, &mut c).is_ok() {
                    tcl = c;
                    &tcl
                } else {
                    t
                }
            } else {
                t
            };
            let mut pos = 0usize;
            for para in t.text.split(|&c| c == '\r') {
                let p: String = para.iter().filter(|&&ch| ch == '\u{b}' || ch >= ' ').collect();
                if !crate::util::strip(&p).is_empty() {
                    let mut runs: Vec<(usize, u32, i64)> = Vec::new();
                    if let Some(cf) = &t.cf {
                        let mut a = 0i64;
                        for (i, ch) in para.iter().enumerate() {
                            if !(*ch == '\u{b}' || *ch >= ' ') {
                                continue;
                            }
                            let at = pos as i64 + i as i64;
                            let mut st = (0u32, 0i64);
                            a = 0;
                            for (l, c) in cf.iter() {
                                if a <= at && at < a + *l {
                                    st = (c.style.unwrap_or(0), c.size.map_or(0, |x| x as i64) + (c.font.map_or(0, |x| x as i64 + 1) << 20) + (c.pos.map_or(0, |x| x as i64) << 40));
                                    break;
                                }
                                a += *l;
                            }
                            let _ = a;
                            match runs.last_mut() {
                                Some(r) if r.1 == st.0 && r.2 == st.1 => r.0 += 1,
                                _ => runs.push((1, st.0, st.1)),
                            }
                        }
                    }
                    out.push((p, runs));
                }
                pos += para.len() + 1;
            }
        }
    }
    Ok(())
}
fn notes_text(cx: &Cx, slide: &Slide) -> R<Vec<(String, Vec<(usize, u32, i64)>)>> {
    let d = cx.d;
    let nr = match slide.notes_ref.and_then(|r| cx.m.notes.get(&r)) {
        Some(x) => x,
        None => return Ok(vec![]),
    };
    let dr: Vec<Rec> = nr.0.children(d)?.into_iter().filter(|k| k.ty == 1036).collect();
    if dr.is_empty() {
        return Ok(vec![]);
    }
    let root = parse_drawing(d, &dr[0])?;
    let mut out = Vec::new();
    notes_walk(cx, &root, &nr.1, &mut out, 0)?;
    Ok(out)
}
fn decode_summary(raw: &[u8], cp: u32) -> R<String> {
    if raw.is_ascii() {
        return Ok(String::from_utf8_lossy(raw).into_owned());
    }
    match cp {
        1252 => cp1252_strict(raw).map(|v| v.into_iter().collect()).ok_or(U!()),
        949 | 936 | 950 | 932 | 1250 | 1251 | 1253 | 1254 | 1255 | 1256 | 1257 | 1258 | 874 | 65001 | 10000 => crate::docbuild::ms::decode_cp_pub(raw, Some(cp as u16)),
        1361 | 10001 | 10002 | 10003 | 10008 | 10029 | 10079 | 10081 | 10082 => Err(B!()),
        _ => cp1252_strict(raw).map(|v| v.into_iter().collect()).ok_or(U!()),
    }
}
fn summary_info(m: &Model) -> R<(Option<String>, Option<String>)> {
    let d = match &m.deck.summary {
        None => return Ok((None, None)),
        Some(d) => d,
    };
    if d.len() < 48 || d[..2] != [0xfe, 0xff] {
        return Err(U!());
    }
    let nsets = u32le(d, 24)?;
    const GUID: [u8; 16] = [0xe0, 0x85, 0x9f, 0xf2, 0xf9, 0x4f, 0x68, 0x10, 0xab, 0x91, 0x08, 0x00, 0x2b, 0x27, 0xb3, 0xd9];
    if nsets != 1 || d[2..4] != [0, 0] || d[28..44] != GUID {
        return Err(U!());
    }
    let off = u32le(d, 44)? as usize;
    if off + 8 > d.len() {
        return Err(U!());
    }
    let size = u32le(d, off)? as usize;
    let nprops = u32le(d, off + 4)? as usize;
    if off + size > d.len() || nprops > 64 {
        return Err(U!());
    }
    let mut props: std::collections::HashMap<u32, usize> = std::collections::HashMap::new();
    for i in 0..nprops {
        let pid = u32le(d, off + 8 + 8 * i)?;
        let po = u32le(d, off + 8 + 8 * i + 4)? as usize;
        props.insert(pid, off + po);
    }
    let mut cp = 1252u32;
    if let Some(&p) = props.get(&1) {
        let t = u16le(d, p)?;
        let v = u16le(d, p + 4)?;
        if t != 2 {
            return Err(U!());
        }
        cp = v as u32;
    }
    let text = |pid: u32| -> R<Option<String>> {
        let o = match props.get(&pid) {
            None => return Ok(None),
            Some(&o) => o,
        };
        let t = u16le(d, o)?;
        let n = u32le(d, o + 4)? as usize;
        if t == 0x1E {
            let raw = sl(d, o + 8, o + 8 + n);
            if raw.len() != n {
                return Err(U!());
            }
            let raw = raw.split(|&c| c == 0).next().unwrap();
            Ok(Some(decode_summary(raw, cp)?))
        } else if t == 0x1F {
            let raw = sl(d, o + 8, o + 8 + 2 * n);
            if raw.len() != 2 * n {
                return Err(U!());
            }
            let ch = match utf16_strict(raw) {
                Ok(c) => c,
                Err(_) => return Err(B!()),
            };
            let s: String = ch.into_iter().collect();
            Ok(Some(s.split('\0').next().unwrap_or("").to_string()))
        } else {
            Err(U!())
        }
    };
    let a = text(2)?;
    let b = text(4)?;
    Ok((a, b))
}

fn master_shapes(cx: &Cx, master: &(Rec, Vec<TextObj>), pk: &mut Pkg, lctx: &mut SlideCtx) -> R<Vec<String>> {
    let d = cx.d;
    let dr: Vec<Rec> = master.0.children(d)?.into_iter().filter(|k| k.ty == 1036).collect();
    if dr.is_empty() {
        return Ok(vec![]);
    }
    let root = parse_drawing(d, &dr[0])?;
    let mut out = Vec::new();
    let mut sid = 100i64;
    fn walk(cx: &Cx, sh: &Shape, t: &[Num; 4], pk: &mut Pkg, lctx: &mut SlideCtx, out: &mut Vec<String>, sid: &mut i64, depth: u32) -> R<()> {
        if depth > 100 {
            return Err(B!());
        }
        if sh.grp_kind {
            if sh.kids.is_empty() || sh.kids[0].grp.as_ref().map_or(true, |x| x.len() != 16) {
                return Ok(());
            }
            let rect = match anchor_of(&sh.kids[0]) {
                Some(r) => r,
                None => return Ok(()),
            };
            let tc = group_transform(sh, &rect, t)?;
            for k in sh.kids.iter().skip(1) {
                walk(cx, k, &tc, pk, lctx, out, sid, depth + 1)?;
            }
            return Ok(());
        }
        if sh.sptype == 75 && sh.hasfsp && !sh.clientdata.iter().any(|c| c.ty == 3011 || c.ty == 3009) {
            *sid += 1;
            if let Some(x) = pic_xml(cx, sh, *sid, pk, lctx, t)? {
                out.push(x);
            }
        }
        Ok(())
    }
    for k in root.kids.iter().skip(1) {
        walk(cx, k, &IDENT, pk, lctx, &mut out, &mut sid, 0)?;
    }
    Ok(out)
}

#[derive(Default)]
pub struct Presentation {
    pub width: i64,
    pub height: i64,
    pub slides: Vec<String>,
    pub hidden: usize,
}

fn build_package(m: &Model, mut presentation: Option<&mut Presentation>, want_notes: bool, emb: &dyn Fn(&str, &[u8]) -> R<()>) -> R<Vec<(String, Vec<u8>)>> {
    let d = &m.deck.d;
    let cx = Cx { m, d, emb };
    let mut pk = Pkg::new();
    let (sx, sy) = m.slide_size;
    let mut slides = String::new();
    let mut rels = String::new();
    let mut layouts: std::collections::HashMap<u32, Option<String>> = std::collections::HashMap::new();
    LO_MODE.with(|c| c.set(false));
    if LO_EN.with(|c| c.get()) {
        let mut any = false;
        for s in m.slides.iter() {
            let mref = s.master_ref.ok_or(U!())?;
            let mfull = m.masters.get(&mref).ok_or(U!())?;
            let mut master = mfull;
            if mfull.0.ty == 1006 {
                for x in mfull.0.children(d)? {
                    if x.ty == 1007 {
                        if let Some(mm) = m.masters.get(&u32le(d, x.body + 12)?) {
                            if mm.0.ty == 1016 {
                                master = mm;
                            }
                        }
                        break;
                    }
                }
            }
            let styles = Styles::new(d, &m.env_styles, &master.0)?;
            let root = parse_drawing(d, s.drawing.as_ref().ok_or(F!())?)?;
            if autofit_risk(&cx, s, &root, &styles)? {
                any = true;
                break;
            }
        }
        LO_MODE.with(|c| c.set(any));
    }
    let mut masters = std::collections::HashMap::new();
    for (k0, s) in m.slides.iter().enumerate() {
        let k = k0 + 1;
        let mref = s.master_ref.ok_or(U!())?;
        let mfull = m.masters.get(&mref).ok_or(U!())?;
        let mut master = mfull;
        let mut swapped = false;
        if mfull.0.ty == 1006 {
            let mut mr: Option<u32> = None;
            for x in mfull.0.children(d)? {
                if x.ty == 1007 {
                    mr = Some(u32le(d, x.body + 12)?);
                    break;
                }
            }
            if let Some(mm) = mr.and_then(|r| m.masters.get(&r)) {
                if mm.0.ty == 1016 {
                    master = mm;
                    swapped = true;
                }
            }
        }
        let styles = match masters.entry(master.0.body) {
            std::collections::hash_map::Entry::Occupied(e) => e.into_mut(),
            std::collections::hash_map::Entry::Vacant(e) => e.insert(Styles::new(d, &m.env_styles, &master.0)?),
        };
        let mut sctx = SlideCtx::new();
        let mut tq = std::time::Instant::now();
        let root = parse_drawing(d, s.drawing.as_ref().ok_or(F!())?)?;
        crate::pptx::tick("b.drawing", &mut tq);
        let risk = autofit_risk(&cx, s, &root, &styles)?;
        if risk && !autofit_native() {
            return Err(U!());
        }
        set_autofit_grow(risk && AUTOFIT_GROW_ENABLED.with(|c| c.get()));
        let mut body = String::with_capacity(512 + 512 * root.kids.len().min(256));
        write!(body, "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?><p:sld {}{}><p:cSld><p:spTree><p:nvGrpSpPr><p:cNvPr id=\"1\" name=\"\"/><p:cNvGrpSpPr/><p:nvPr/></p:nvGrpSpPr><p:grpSpPr/>",
            NS, if s.hidden { " show=\"0\"" } else { "" }).unwrap();
        let mut sid = 1i64;
        if let Some(ft) = footer_text(m, s, mfull)? {
            if !ft.is_empty() {
                sid += 1;
                body.push_str(&format!(
                    "<p:sp><p:nvSpPr><p:cNvPr id=\"{}\" name=\"PlaceHolder {}\"/><p:cNvSpPr/><p:nvPr><p:ph type=\"ftr\" idx=\"2\"/></p:nvPr></p:nvSpPr><p:spPr/><p:txBody><a:bodyPr/><a:p><a:r><a:t>{}</a:t></a:r></a:p></p:txBody></p:sp>",
                    sid,
                    sid - 1,
                    esc(&ft, false)
                ));
            }
        }
        for sh in root.kids.iter().skip(1) {
            sid += 1;
            shape_xml_into(&mut body, &cx, &styles, s, sh, sid, &mut pk, &mut sctx, &IDENT, 0)?;
        }
        crate::pptx::tick("b.shapes", &mut tq);
        if s.satflags.ok_or(F!())? & 1 != 0 {
            if !layouts.contains_key(&mref) {
                let mut lctx = SlideCtx::new();
                let mut shapes = master_shapes(&cx, mfull, &mut pk, &mut lctx)?;
                if swapped {
                    let mut sa: Option<Rec> = None;
                    for x in mfull.0.children(d)? {
                        if x.ty == 1007 {
                            sa = Some(x);
                            break;
                        }
                    }
                    if let Some(sa) = sa {
                        if sa.len >= 22 && u16le(d, sa.body + 20)? & 1 != 0 {
                            let mut first = master_shapes(&cx, master, &mut pk, &mut lctx)?;
                            first.extend(shapes);
                            shapes = first;
                        }
                    }
                }
                if !shapes.is_empty() {
                    let ln = layouts.len() + 1;
                    pk.set(
                        &format!("ppt/slideLayouts/slideLayout{}.xml", ln),
                        format!("<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?><p:sldLayout {}><p:cSld><p:spTree><p:nvGrpSpPr><p:cNvPr id=\"1\" name=\"\"/><p:cNvGrpSpPr/><p:nvPr/></p:nvGrpSpPr><p:grpSpPr/>{}</p:spTree></p:cSld></p:sldLayout>", NS, shapes.concat()).into_bytes(),
                    );
                    let mut lrels = lctx.rels.clone();
                    lrels.push(format!("<Relationship Id=\"rId{}\" Type=\"{}slideMaster\" Target=\"../slideMasters/slideMaster1.xml\"/>", lctx.n + 1, REL));
                    pk.set(&format!("ppt/slideLayouts/_rels/slideLayout{}.xml.rels", ln), format!("{}{}</Relationships>", RELS_HEAD, lrels.concat()).into_bytes());
                    layouts.insert(mref, Some(format!("slideLayout{}.xml", ln)));
                } else {
                    layouts.insert(mref, None);
                }
            }
            if let Some(Some(l)) = layouts.get(&mref) {
                sctx.rels.push(format!("<Relationship Id=\"rId{}\" Type=\"{}slideLayout\" Target=\"../slideLayouts/{}\"/>", sctx.n + 1, REL, l));
                sctx.n += 1;
            }
        }
        body.push_str("</p:spTree></p:cSld></p:sld>");
        let part = format!("ppt/slides/slide{}.xml", k);
        pk.set(&part, body.into_bytes());
        let nt: Vec<(String, Vec<(usize, u32, i64)>)> = if (want_notes || sctx.n >= 9) && s.notes_ref.map_or(false, |r| r != 0) {
            match notes_text(&cx, s) {
                Ok(v) => v,
                Err(Er::U) => vec![],
                Err(e) => return Err(e),
            }
        } else {
            vec![]
        };
        if !nt.is_empty() {
            let paras: String = nt
                .iter()
                .map(|(x, runs)| {
                    if lo_mode() && !runs.is_empty() {
                        let cs: Vec<char> = x.chars().collect();
                        let mut o = String::from("<a:p>");
                        let mut at = 0usize;
                        for (n, st, sz) in runs {
                            let seg: String = cs[at..(at + n).min(cs.len())].iter().collect();
                            at += n;
                            let rpr = format!("<a:rPr{} b=\"{}\" u=\"{}\"/>", if sz & 0xFFFFF > 0 { format!(" sz=\"{}\"", (sz & 0xFFFFF) * 100) } else { String::new() }, st & 1, if st & 4 != 0 { "sng" } else { "none" });
                            let parts: Vec<&str> = seg.split('\u{b}').collect();
                            for (j, y) in parts.iter().enumerate() {
                                if j > 0 {
                                    o.push_str("<a:br/>");
                                }
                                if !y.is_empty() {
                                    write!(o, "<a:r>{}<a:t>{}</a:t></a:r>", rpr, esc(y, false)).expect("write to String");
                                }
                            }
                        }
                        o.push_str("</a:p>");
                        return o;
                    }
                    let inner: Vec<String> = x.split('\u{b}').filter(|y| !y.is_empty()).map(|y| format!("<a:r><a:t>{}</a:t></a:r>", esc(y, false))).collect();
                    format!("<a:p>{}</a:p>", inner.join("<a:br/>"))
                })
                .collect();
            let nx = format!(
                "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?><p:notes {}><p:cSld><p:spTree><p:nvGrpSpPr><p:cNvPr id=\"1\" name=\"\"/><p:cNvGrpSpPr/><p:nvPr/></p:nvGrpSpPr><p:grpSpPr/><p:sp><p:nvSpPr><p:cNvPr id=\"3\" name=\"PlaceHolder 2\"/><p:cNvSpPr/><p:nvPr><p:ph type=\"body\"/></p:nvPr></p:nvSpPr><p:spPr/><p:txBody><a:bodyPr/>{}</p:txBody></p:sp></p:spTree></p:cSld></p:notes>",
                NS, paras
            );
            pk.set(&format!("ppt/notesSlides/notesSlide{}.xml", k), nx.into_bytes());
            sctx.rels.push(format!("<Relationship Id=\"rId9\" Type=\"{}notesSlide\" Target=\"../notesSlides/notesSlide{}.xml\"/>", REL, k));
        }
        if !sctx.rels.is_empty() {
            pk.set(&format!("ppt/slides/_rels/slide{}.xml.rels", k), format!("{}{}</Relationships>", RELS_HEAD, sctx.rels.concat()).into_bytes());
        }
        if let Some(deck) = &mut presentation {
            if s.hidden {
                deck.hidden += 1;
            } else {
                deck.slides.push(part);
            }
        } else {
            write!(rels, "<Relationship Id=\"rId{}\" Type=\"{}slide\" Target=\"slides/slide{}.xml\"/>", k + 10, REL, k).expect("write to String");
            write!(slides, "<p:sldId id=\"{}\" r:id=\"rId{}\"/>", 255 + k, k + 10).expect("write to String");
        }
    }
    if !layouts.is_empty() && layouts.values().any(|v| v.is_some()) {
        pk.set(
            "ppt/slideMasters/slideMaster1.xml",
            format!("<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?><p:sldMaster {}><p:cSld><p:spTree><p:nvGrpSpPr><p:cNvPr id=\"1\" name=\"\"/><p:cNvGrpSpPr/><p:nvPr/></p:nvGrpSpPr><p:grpSpPr/></p:spTree></p:cSld></p:sldMaster>", NS).into_bytes(),
        );
    }
    let (title, author) = match summary_info(m) {
        Ok(x) => x,
        Err(Er::U) | Err(Er::F) => (None, None),
        Err(e) => return Err(e),
    };
    let mut core = String::new();
    if let Some(t) = title.filter(|t| !t.is_empty()) {
        write!(core, "<dc:title>{}</dc:title>", esc(&t, false)).expect("write to String");
    }
    if let Some(a) = author.filter(|t| !t.is_empty()) {
        write!(core, "<dc:creator>{}</dc:creator>", esc(&a, false)).expect("write to String");
    }
    if !core.is_empty() {
        pk.set(
            "docProps/core.xml",
            format!("<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?><cp:coreProperties xmlns:cp=\"http://schemas.openxmlformats.org/package/2006/metadata/core-properties\" xmlns:dc=\"http://purl.org/dc/elements/1.1/\">{}</cp:coreProperties>", core).into_bytes(),
        );
    }
    if sx <= 0 || sy <= 0 || sx > 100000 || sy > 100000 {
        return Err(U!());
    }
    let width = sx as i64 * 1587 + (sx as i64).div_euclid(2);
    let height = sy as i64 * 1587 + (sy as i64).div_euclid(2);
    if let Some(deck) = presentation {
        deck.width = width;
        deck.height = height;
        return Ok(pk.parts);
    }
    pk.set(
        "ppt/presentation.xml",
        format!(
            "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?><p:presentation {}><p:sldIdLst>{}</p:sldIdLst><p:sldSz cx=\"{}\" cy=\"{}\"/></p:presentation>",
            NS,
            slides,
            width,
            height
        )
        .into_bytes(),
    );
    pk.set("ppt/_rels/presentation.xml.rels", format!("{}{}</Relationships>", RELS_HEAD, rels).into_bytes());
    Ok(pk.parts)
}
pub fn ppt_for_reader(raw: &[u8], emb: &dyn Fn(&str, &[u8]) -> R<()>, want_notes: bool) -> R<(Vec<(String, Vec<u8>)>, Presentation)> {
    let mut t0 = std::time::Instant::now();
    let m = build_model(raw)?;
    crate::pptx::tick("b.model", &mut t0);
    let mut deck = Presentation::default();
    let parts = build_package(&m, Some(&mut deck), want_notes, emb)?;
    crate::pptx::tick("b.package", &mut t0);
    Ok((parts, deck))
}

pub fn ppt_to_parts(raw: &[u8], emb: &dyn Fn(&str, &[u8]) -> R<()>) -> R<Vec<(String, Vec<u8>)>> {
    ppt_to_parts_mode(raw, emb, true)
}
pub fn ppt_to_parts_mode(raw: &[u8], emb: &dyn Fn(&str, &[u8]) -> R<()>, want_notes: bool) -> R<Vec<(String, Vec<u8>)>> {
    let mut t0 = std::time::Instant::now();
    let m = build_model(raw)?;
    crate::pptx::tick("b.model", &mut t0);
    let r = build_package(&m, None, want_notes, emb);
    crate::pptx::tick("b.package", &mut t0);
    r
}

thread_local! {
    static AUTOFIT_NATIVE: std::cell::Cell<bool> = std::cell::Cell::new(false);
}
thread_local! {
    static LO_EN: std::cell::Cell<bool> = std::cell::Cell::new(false);
    static LO_MODE: std::cell::Cell<bool> = std::cell::Cell::new(false);
}
pub fn set_lo_mode_enabled(v: bool) {
    LO_EN.with(|c| c.set(v));
}
pub fn lo_mode() -> bool {
    LO_MODE.with(|c| c.get())
}
pub fn autofit_native() -> bool {
    AUTOFIT_NATIVE.with(|c| c.get())
}
pub fn set_autofit_native(v: bool) {
    AUTOFIT_NATIVE.with(|c| c.set(v));
}

thread_local! {
    static AUTOFIT_GROW_ENABLED: std::cell::Cell<bool> = std::cell::Cell::new(true);
}
pub fn enable_autofit_grow(v: bool) {
    AUTOFIT_GROW_ENABLED.with(|c| c.set(v));
}
thread_local! {
    static AUTOFIT_GROW: std::cell::Cell<bool> = std::cell::Cell::new(false);
}
pub fn autofit_grow() -> bool {
    AUTOFIT_GROW.with(|c| c.get())
}
pub fn set_autofit_grow(v: bool) {
    AUTOFIT_GROW.with(|c| c.set(v));
}

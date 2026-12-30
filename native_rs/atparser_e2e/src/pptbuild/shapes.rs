// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use std::fmt::Write as _;
use super::model::*;
use super::num::*;
use super::text::*;
use crate::docbuild::{er, utf16_replace, Er, R};
use std::borrow::Cow;

pub struct Pkg {
    pub parts: Vec<(String, Vec<u8>)>,
    idx: std::collections::HashMap<String, usize>,
    media: std::collections::HashMap<([u8; 16], &'static str), String>,
    nmedia: u32,
}
impl Pkg {
    pub fn new() -> Pkg {
        Pkg { parts: vec![], idx: Default::default(), media: Default::default(), nmedia: 0 }
    }
    pub fn set(&mut self, name: &str, data: Vec<u8>) {
        if let Some(&i) = self.idx.get(name) {
            self.parts[i].1 = data;
        } else {
            self.idx.insert(name.to_string(), self.parts.len());
            self.parts.push((name.to_string(), data));
        }
    }
    pub fn count_prefix(&self, p: &str) -> usize {
        self.parts.iter().filter(|(n, _)| n.starts_with(p)).count()
    }
    pub fn media_name(&mut self, m: &Model, pib: u32) -> Option<String> {
        let bl = &m.blips;
        if !(0 < pib && pib as usize <= bl.len()) {
            return None;
        }
        let (ext, uid) = bl[pib as usize - 1]?;
        let key = (uid, ext);
        if !self.media.contains_key(&key) {
            self.nmedia += 1;
            let name = format!("ppt/media/image{}.{}", self.nmedia, ext);
            self.media.insert(key, name.clone());
            self.set(&name, Vec::new());
        }
        Some(self.media[&key].clone())
    }
}

pub struct Cx<'a> {
    pub m: &'a Model<'a>,
    pub d: &'a [u8],
    pub emb: &'a dyn Fn(&str, &[u8]) -> R<()>,
}

pub fn shape_name(sh: &Shape) -> String {
    match sh.cplx.get(&0x380) {
        None => String::new(),
        Some(b) => utf16_replace(b).trim_end_matches('\0').to_string(),
    }
}
pub fn shape_descr(sh: &Shape) -> String {
    match sh.cplx.get(&0x381) {
        None => String::new(),
        Some(b) => utf16_replace(b).split('\0').next().unwrap_or("").to_string(),
    }
}
fn half(v: i128) -> i128 {
    if v < 0 {
        -((-v).div_euclid(2))
    } else {
        v.div_euclid(2)
    }
}
pub fn is_rotated(sh: &Shape) -> bool {
    match sh.props.get(&4) {
        Some(Prop::I(r)) => (*r as u64) % ((360u64) << 16) != 0,
        _ => false,
    }
}
pub fn anchor_emu(a: &Anchor, presobj: bool, rotated: bool) -> R<(i128, i128, i128, i128)> {
    let l = a[0].mu()?;
    let t = a[1].mu()?;
    let r = a[2].mu()?;
    let b = a[3].mu()?;
    let (w, h) = (r - l, b - t);
    let (x, y);
    if presobj {
        x = half(l + r) - (w + 1).div_euclid(2);
        y = half(t + b) - (h + 1).div_euclid(2);
    } else if rotated {
        x = a[0].add(a[2])?.half()?.mu()? - (w + 1).div_euclid(2);
        y = a[1].add(a[3])?.half()?.mu()? - (h + 1).div_euclid(2);
    } else {
        x = l;
        y = t;
    }
    Ok((x * 360, y * 360, w * 360, h * 360))
}
fn spt(t: u16) -> &'static str {
    match t {
        1 | 136 | 144 | 145 | 152 | 154 | 156 | 158 | 161 | 172 | 173 | 202 | 4095 => "rect",
        2 => "roundRect",
        3 => "ellipse",
        4 => "diamond",
        5 => "triangle",
        6 => "rtTriangle",
        7 => "parallelogram",
        9 => "hexagon",
        10 => "octagon",
        11 => "plus",
        12 => "star5",
        13 => "rightArrow",
        16 => "cube",
        20 => "line",
        22 => "can",
        23 => "donut",
        47 => "borderCallout1",
        56 => "pentagon",
        61 => "wedgeRectCallout",
        62 => "wedgeRoundRectCallout",
        63 => "wedgeEllipseCallout",
        66 => "leftArrow",
        67 => "downArrow",
        68 => "upArrow",
        69 => "leftRightArrow",
        70 => "upDownArrow",
        71 => "irregularSeal1",
        72 => "irregularSeal2",
        73 => "lightningBolt",
        77 => "leftArrowCallout",
        78 => "rightArrowCallout",
        79 => "upArrowCallout",
        84 => "bevel",
        95 => "blockArc",
        96 => "smileyFace",
        97 => "verticalScroll",
        98 => "horizontalScroll",
        106 => "cloudCallout",
        109 => "flowChartProcess",
        110 => "flowChartDecision",
        111 => "flowChartInputOutput",
        112 => "flowChartPredefinedProcess",
        114 => "flowChartDocument",
        115 => "flowChartMultidocument",
        116 => "flowChartTerminator",
        117 => "flowChartPreparation",
        120 => "flowChartConnector",
        125 => "flowChartCollate",
        128 => "flowChartMerge",
        132 => "flowChartMagneticDisk",
        134 => "flowChartDisplay",
        176 => "flowChartAlternateProcess",
        _ => "cust",
    }
}
pub fn is_connector(t: u16) -> bool {
    (32..42).contains(&t)
}
fn flag(p: Option<&Prop>, a: u32, b: u32) -> bool {
    match p {
        Some(Prop::I(v)) => v & a != 0 && (v >> 16) & b != 0,
        _ => false,
    }
}
fn fill_line(sh: &Shape) -> (bool, bool) {
    let ft = sh.props.get(&0x180).copied().unwrap_or(Prop::I(0));
    let solid = matches!(ft, Prop::I(0) | Prop::I(4) | Prop::I(5) | Prop::I(6) | Prop::I(7));
    let fill = solid && flag(sh.props.get(&0x1BF), 0x10, 0x10);
    let line = flag(sh.props.get(&0x1FF), 0x08, 0x08);
    (fill, line)
}
pub fn anchor_of(sh: &Shape) -> Option<[i32; 4]> {
    sh.anchor.or(sh.child_anchor)
}

pub fn pic_xml(cx: &Cx, sh: &Shape, sid: i64, pk: &mut Pkg, sctx: &mut SlideCtx, t: &[Num; 4]) -> R<Option<String>> {
    let anchor = anchor_of(sh).ok_or(U!())?;
    let pib = match sh.props.get(&0x104) {
        Some(Prop::B(v)) | Some(Prop::I(v)) => *v,
        _ => return Ok(None),
    };
    let name = match pk.media_name(cx.m, pib) {
        Some(n) => n,
        None => return Ok(None),
    };
    let rid = sctx.media(&name);
    let (x, y, w, h) = anchor_emu(&xform(t, &ints(&anchor))?, false, is_rotated(sh))?;
    let alt = shape_descr(sh);
    let hidden = flag(sh.props.get(&0x3BF), 2, 2);
    Ok(Some(format!(
        "<p:pic><p:nvPicPr><p:cNvPr id=\"{}\" name=\"{}\"{}{}/><p:cNvPicPr/><p:nvPr/></p:nvPicPr><p:blipFill><a:blip r:embed=\"{}\"/><a:stretch/></p:blipFill><p:spPr><a:xfrm><a:off x=\"{}\" y=\"{}\"/><a:ext cx=\"{}\" cy=\"{}\"/></a:xfrm><a:prstGeom prst=\"rect\"><a:avLst/></a:prstGeom></p:spPr></p:pic>",
        sid,
        esc(&shape_name(sh), true),
        if alt.is_empty() { String::new() } else { format!(" descr=\"{}\"", esc(&alt, true)) },
        if hidden { " hidden=\"1\"" } else { "" },
        rid,
        x,
        y,
        w,
        h
    )))
}

pub type ShapeText<'a> = (Option<Cow<'a, TextObj>>, Option<Ruler>, Option<Vec<Sp9>>);
pub fn shape_text<'a>(cx: &Cx, slide: &'a Slide, sh: &Shape) -> R<ShapeText<'a>> {
    let d = cx.d;
    let tx = match sh.text {
        None => return Ok((None, None, None)),
        Some(t) => t,
    };
    let mut pf9: Option<Vec<Sp9>> = None;
    let recs = tx.children(d)?;
    let rf = recs.iter().find(|r| r.ty == 3998);
    let t: Cow<TextObj>;
    if let Some(r) = rf {
        let idx = u32le_(d, r.body)? as usize;
        if idx >= slide.texts.len() {
            return Err(U!());
        }
        t = Cow::Borrowed(&slide.texts[idx]);
    } else {
        let mut x = parse_text(d, &recs)?;
        parse_styletext(d, &mut x)?;
        t = Cow::Owned(x);
    }
    let rr = recs.iter().find(|x| x.ty == 4006);
    let ruler = match rr {
        Some(r) => Some(parse_ruler(d, r)?),
        None => match &t.ruler {
            Some(r) => Some(parse_ruler(d, r)?),
            None => None,
        },
    };
    for c in &sh.clientdata {
        if c.ty == 5000 {
            let sps = tagged_records(d, c, 4012)?;
            if !sps.is_empty() {
                pf9 = match parse_sp9(d, &sps[0]) {
                    Ok(v) => Some(v),
                    Err(Er::U) => None,
                    Err(e) => return Err(e),
                };
            }
        }
    }
    if rf.is_some() {
        pf9 = cx.m.pf9.get(&(slide.slide_id, t.ttype.unwrap_or(u32::MAX))).cloned();
        if t.ttype.is_none() {
            pf9 = None;
        }
    }
    Ok((Some(t), ruler, pf9))
}
fn u32le_(d: &[u8], o: usize) -> R<u32> {
    crate::docbuild::u32le(d, o)
}

pub fn autofit_height(styles: &Styles, t: &TextObj, w_emu: i128) -> R<i64> {
    let n = t.text.len();
    let default_pf = vec![(n as i64 + 1, 0u32, Pf::default())];
    let default_cf = vec![(n as i64 + 1, Cf::default())];
    let pfr = t.pf.as_ref().unwrap_or(&default_pf);
    let cfr = t.cf.as_ref().unwrap_or(&default_cf);
    fn at<T>(runs: &[(i64, T)], i: i64) -> usize {
        let mut a = 0;
        for (k, r) in runs.iter().enumerate() {
            if a <= i && i < a + r.0 {
                return k;
            }
            a += r.0;
        }
        runs.len() - 1
    }
    let mut total = 0.0f64;
    let mut pos = 0usize;
    let avail0 = w_emu as f64 / 12700.0 - 14.4;
    let mut paras: Vec<&[char]> = t.text.split(|&c| c == '\r').collect();
    if paras.is_empty() {
        paras.push(&[]);
    }
    for para in paras {
        let mut a = 0i64;
        let mut pri = pfr.len() - 1;
        for (k, r) in pfr.iter().enumerate() {
            if a <= pos as i64 && (pos as i64) < a + r.0 {
                pri = k;
                break;
            }
            a += r.0;
        }
        let pr = &pfr[pri];
        let lvl = if t.pf.is_some() { pr.1 } else { 0 };
        let (pf0, cf0) = styles.level(t.ttype.unwrap_or(4), lvl);
        let mut pf = pf0;
        if t.pf.is_some() {
            merge_pf(&mut pf, &pr.2);
        }
        let mut cf = cf0;
        if t.cf.is_some() {
            let k = at(cfr, pos as i64);
            merge_cf(&mut cf, &cfr[k].1);
        }
        let size = cf.size.filter(|&x| x != 0).unwrap_or(18) as f64;
        let avail = (avail0 - pf.left.unwrap_or(0) as f64 / 8.0).max(10.0);
        let ws: Vec<f64> = para.iter().map(|&c| if (c as u32) < 0x250 { 0.4 } else { 0.8 }).collect();
        let wd = pysum(&ws) * size;
        let lines = ((wd / avail).ceil() as i64).max(1);
        let sp = pf.lsp.unwrap_or(100);
        let spb = pf.spb.unwrap_or(0);
        let a1 = lines as f64 * size * 1.2 * (if sp > 0 { sp as f64 / 100.0 } else { 1.0 });
        let a2 = if spb > 0 { spb as f64 / 100.0 * size } else { 0.0 };
        total += a1 + a2;
        pos += para.len() + 1;
    }
    Ok((total * 35.28 + 254.0) as i64)
}

pub fn autofit_risk(cx: &Cx, slide: &Slide, root: &Shape, styles: &Styles) -> R<bool> {
    struct It<'a> {
        sh: &'a Shape,
        a: [i32; 4],
        af: bool,
        txt: bool,
    }
    let mut items = Vec::new();
    for sh in root.kids.iter().skip(1) {
        if sh.grp_kind || !sh.hasfsp || is_connector(sh.sptype) {
            continue;
        }
        let a = match anchor_of(sh) {
            Some(a) => a,
            None => continue,
        };
        let af = sh.text.is_some() && flag(sh.props.get(&0xBF), 2, 2) && !sh.clientdata.iter().any(|c| c.ty == 3011);
        items.push(It { sh, a, af, txt: sh.text.is_some() || sh.sptype == 75 });
    }
    for it in &items {
        if !it.af {
            continue;
        }
        let r: R<Option<(i64, f64)>> = (|| {
            let (t, _r, _p) = shape_text(cx, slide, it.sh)?;
            let t = match t {
                Some(t) => t,
                None => return Ok(None),
            };
            let e = anchor_emu(&ints(&it.a), false, false)?;
            let est = autofit_height(styles, &t, e.2)?;
            Ok(Some((est, e.3 as f64 / 360.0)))
        })();
        let (est, st) = match r {
            Ok(Some(x)) => x,
            Ok(None) => continue,
            Err(Er::B) => return Err(B!()),
            Err(_) => continue,
        };
        let a = it.a;
        let tolm = if st < 1.0 { 1.0 } else { st };
        if ((est as f64) - st).abs() <= 0.25 * tolm {
            continue;
        }
        let lo = a[1] as f64;
        let h2 = est as f64 * 576.0 / 2540.0;
        let hd = (a[3] - a[1]) as f64;
        let hi = a[1] as f64 + if h2 > hd { h2 } else { hd };
        for o in &items {
            if std::ptr::eq(o.sh, it.sh) || !o.txt {
                continue;
            }
            let b = o.a;
            let hov = a[2].min(b[2]) as i64 - a[0].max(b[0]) as i64;
            if hov <= 0 && lo <= b[1] as f64 && (b[1] as f64) <= hi && b[1] != a[1] {
                return Ok(true);
            }
        }
    }
    Ok(false)
}

pub fn group_transform(g: &Shape, rect: &[i32; 4], t: &[Num; 4]) -> R<[Num; 4]> {
    let gs = &g.kids[0];
    let gb = gs.grp.as_ref().unwrap();
    let f: Vec<i64> = (0..4).map(|i| i32::from_le_bytes([gb[4 * i], gb[4 * i + 1], gb[4 * i + 2], gb[4 * i + 3]]) as i64).collect();
    let (fw, fh) = (f[2] - f[0], f[3] - f[1]);
    let (rw, rh) = ((rect[2] - rect[0]) as i64, (rect[3] - rect[1]) as i64);
    let sx = if fw == rw || fw == 0 { Num::I(1) } else { super::num::fr(rw as i128, fw as i128)? };
    let sy = if fh == rh || fh == 0 { Num::I(1) } else { super::num::fr(rh as i128, fh as i128)? };
    let ax = Num::I(rect[0] as i128).sub(Num::I(f[0] as i128).mul(sx)?)?;
    let ay = Num::I(rect[1] as i128).sub(Num::I(f[1] as i128).mul(sy)?)?;
    let (a, b, c, d) = (t[0], t[1], t[2], t[3]);
    let mut tc = [a.add(b.mul(ax)?)?, b.mul(sx)?, c.add(d.mul(ay)?)?, d.mul(sy)?];
    if tc[1].eq_int(1) && tc[3].eq_int(1) {
        let (i0, i2) = (tc[0].trunc()?, tc[2].trunc()?);
        if tc[0].eq_int(i0) && tc[2].eq_int(i2) {
            tc = [Num::I(i0), Num::I(1), Num::I(i2), Num::I(1)];
        }
    }
    Ok(tc)
}

fn table_cells(g: &Shape) -> Option<Vec<&Shape>> {
    let mut cells = Vec::new();
    let mut lines = 0;
    for k in g.kids.iter().skip(1) {
        if k.grp_kind || !k.hasfsp {
            return None;
        }
        if k.sptype == 1 {
            if k.clientdata.iter().any(|c| c.ty == 3011 || c.ty == 3009) {
                return None;
            }
            cells.push(k);
        } else if k.sptype == 20 {
            lines += 1;
        } else {
            return None;
        }
    }
    if cells.len() < 2 || (lines < 2 && !g.kids[0].tabflag) {
        return None;
    }
    Some(cells)
}
fn edges(vals: &[f64]) -> Vec<f64> {
    let mut v: Vec<f64> = vals.to_vec();
    v.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let mut out: Vec<Vec<f64>> = Vec::new();
    for x in v {
        if let Some(l) = out.last_mut() {
            if x - *l.last().unwrap() <= 3.0 {
                l.push(x);
                continue;
            }
        }
        out.push(vec![x]);
    }
    out.iter().map(|x| pysum(x) / x.len() as f64).collect()
}
fn snap(e: &[f64], v: f64) -> Option<usize> {
    let mut best = 0;
    let mut bd = (e[0] - v).abs();
    for i in 1..e.len() {
        let dd = (e[i] - v).abs();
        if dd < bd {
            bd = dd;
            best = i;
        }
    }
    if bd <= 3.0 {
        Some(best)
    } else {
        None
    }
}
#[allow(clippy::too_many_arguments)]
fn table_xml(cx: &Cx, styles: &Styles, slide: &Slide, g: &Shape, cells: &[&Shape], sid: i64, pk: &mut Pkg, sctx: &mut SlideCtx, t: &[Num; 4]) -> R<Option<String>> {
    let _ = pk;
    let gs = &g.kids[0];
    let rect = anchor_of(gs).ok_or(U!())?;
    let gb = gs.grp.as_ref().unwrap();
    let f: Vec<i64> = (0..4).map(|i| i32::from_le_bytes([gb[4 * i], gb[4 * i + 1], gb[4 * i + 2], gb[4 * i + 3]]) as i64).collect();
    let (fw, fh) = (f[2] - f[0], f[3] - f[1]);
    let (rw, rh) = ((rect[2] - rect[0]) as i64, (rect[3] - rect[1]) as i64);
    let sx = if fw != 0 { rw as f64 / fw as f64 } else { 1.0 };
    let sy = if fh != 0 { rh as f64 / fh as f64 } else { 1.0 };
    let to_parent = |a: [i32; 4]| -> Anchor {
        let r = rect;
        [
            Num::F(r[0] as f64 + (a[0] as i64 - f[0]) as f64 * sx),
            Num::F(r[1] as f64 + (a[1] as i64 - f[1]) as f64 * sy),
            Num::F(r[0] as f64 + (a[2] as i64 - f[0]) as f64 * sx),
            Num::F(r[1] as f64 + (a[3] as i64 - f[1]) as f64 * sy),
        ]
    };
    let mut rects: Vec<[f64; 4]> = Vec::new();
    for c in cells {
        let a = anchor_of(c).ok_or(U!())?;
        let x = xform(t, &to_parent(a))?;
        rects.push([x[0].to_f()?, x[1].to_f()?, x[2].to_f()?, x[3].to_f()?]);
    }
    let xs: Vec<f64> = rects.iter().map(|r| r[0]).chain(rects.iter().map(|r| r[2])).collect();
    let ys: Vec<f64> = rects.iter().map(|r| r[1]).chain(rects.iter().map(|r| r[3])).collect();
    if xs.iter().chain(ys.iter()).any(|v| !v.is_finite()) {
        return Err(B!());
    }
    let xe = edges(&xs);
    let ye = edges(&ys);
    let (nr, nc) = (ye.len() as i64 - 1, xe.len() as i64 - 1);
    if nr < 1 || nc < 1 || nr * nc > 4000 {
        return Ok(None);
    }
    let (nr, nc) = (nr as usize, nc as usize);
    let mut grid: Vec<Vec<Option<usize>>> = vec![vec![None; nc]; nr];
    let mut placed: Vec<(usize, usize, usize, usize)> = Vec::new();
    for (ci, r) in rects.iter().enumerate() {
        let (c0, c1, r0, r1) = (snap(&xe, r[0]), snap(&xe, r[2]), snap(&ye, r[1]), snap(&ye, r[3]));
        let (c0, c1, r0, r1) = match (c0, c1, r0, r1) {
            (Some(a), Some(b), Some(c), Some(d)) => (a, b, c, d),
            _ => return Ok(None),
        };
        if c1 <= c0 || r1 <= r0 {
            return Ok(None);
        }
        for i in r0..r1 {
            for j in c0..c1 {
                if grid[i][j].is_some() {
                    return Ok(None);
                }
            }
        }
        for i in r0..r1 {
            for j in c0..c1 {
                grid[i][j] = Some(ci);
            }
        }
        placed.push((r0, c0, r1, c1));
    }
    let mu = |v: f64| Num::F(v).mu();
    let mut cols = Vec::new();
    for i in 0..nc {
        cols.push((mu(xe[i + 1])? - mu(xe[i])?) * 360);
    }
    let mut rows_h = Vec::new();
    for i in 0..nr {
        rows_h.push((mu(ye[i + 1])? - mu(ye[i])?) * 360);
    }
    let pi = ParaIn { styles, fonts: &cx.m.fonts, d: cx.d, presobj: false, ruler: None };
    let mut trs = String::new();
    for i in 0..nr {
        let mut tcs = String::new();
        for j in 0..nc {
            let cell = match grid[i][j] {
                None => {
                    tcs.push_str("<a:tc><a:txBody><a:bodyPr/><a:p/></a:txBody><a:tcPr/></a:tc>");
                    continue;
                }
                Some(c) => c,
            };
            let (r0, c0, r1, c1) = placed[cell];
            if (i, j) == (r0, c0) {
                let (tt, ruler, pf9) = shape_text(cx, slide, cells[cell])?;
                let body = match tt {
                    Some(tt) => {
                        let pi2 = ParaIn { ruler: ruler.as_ref(), ..ParaIn { styles, fonts: &cx.m.fonts, d: cx.d, presobj: false, ruler: None } };
                        text_xml(&pi2, cx.m, &tt, pf9.as_ref(), sctx)?
                    }
                    None => "<p:txBody><a:bodyPr/><a:p/></p:txBody>".to_string(),
                };
                let body = body.replace("<p:txBody>", "<a:txBody>").replace("</p:txBody>", "</a:txBody>");
                let at = format!("{}{}", if c1 - c0 > 1 { format!(" gridSpan=\"{}\"", c1 - c0) } else { String::new() }, if r1 - r0 > 1 { format!(" rowSpan=\"{}\"", r1 - r0) } else { String::new() });
                write!(tcs, "<a:tc{}>{}<a:tcPr/></a:tc>", at, body).expect("write to String");
            } else {
                let at = format!("{}{}", if j > c0 { " hMerge=\"1\"" } else { "" }, if i > r0 { " vMerge=\"1\"" } else { "" });
                write!(tcs, "<a:tc{}><a:txBody><a:bodyPr/><a:p/></a:txBody><a:tcPr/></a:tc>", at).expect("write to String");
            }
        }
        write!(trs, "<a:tr h=\"{}\">{}</a:tr>", rows_h[i], tcs).expect("write to String");
    }
    let _ = pi;
    let (x0, y0) = (mu(xe[0])?, mu(ye[0])?);
    let (x1, y1) = (mu(*xe.last().unwrap())?, mu(*ye.last().unwrap())?);
    let grid_cols: String = cols.iter().map(|w| format!("<a:gridCol w=\"{}\"/>", w)).collect();
    Ok(Some(format!(
        "<p:graphicFrame><p:nvGraphicFramePr><p:cNvPr id=\"{}\" name=\"\"/><p:cNvGraphicFramePr/><p:nvPr/></p:nvGraphicFramePr><p:xfrm><a:off x=\"{}\" y=\"{}\"/><a:ext cx=\"{}\" cy=\"{}\"/></p:xfrm><a:graphic><a:graphicData uri=\"http://schemas.openxmlformats.org/drawingml/2006/table\"><a:tbl><a:tblPr/><a:tblGrid>{}</a:tblGrid>{}</a:tbl></a:graphicData></a:graphic></p:graphicFrame>",
        sid,
        x0 * 360,
        y0 * 360,
        (x1 - x0) * 360,
        (y1 - y0) * 360,
        grid_cols,
        trs
    )))
}

pub fn group_xml(cx: &Cx, styles: &Styles, slide: &Slide, g: &Shape, sid: i64, pk: &mut Pkg, sctx: &mut SlideCtx, t: &[Num; 4], depth: u32) -> R<String> {
    if depth > 100 {
        return Err(B!());
    }
    if g.kids.is_empty() || g.kids[0].grp.as_ref().map_or(true, |x| x.len() != 16) {
        return Err(U!());
    }
    let gs = &g.kids[0];
    let rect = anchor_of(gs).ok_or(U!())?;
    if let Some(cells) = table_cells(g) {
        if let Some(tx) = table_xml(cx, styles, slide, g, &cells, sid, pk, sctx, t)? {
            return Ok(tx);
        }
    }
    let tc = group_transform(g, &rect, t)?;
    let r2 = xform(t, &ints(&rect))?;
    let (l, tp, r, b) = (r2[0].mu()?, r2[1].mu()?, r2[2].mu()?, r2[3].mu()?);
    let (ox, oy, ex, ey) = (l * 360, tp * 360, (r - l) * 360, (b - tp) * 360);
    let xf = format!("<a:xfrm><a:off x=\"{}\" y=\"{}\"/><a:ext cx=\"{}\" cy=\"{}\"/><a:chOff x=\"{}\" y=\"{}\"/><a:chExt cx=\"{}\" cy=\"{}\"/></a:xfrm>", ox, oy, ex, ey, ox, oy, ex, ey);
    let mut sid = sid;
    let mut kids = String::new();
    for k in g.kids.iter().skip(1) {
        sid += 1;
        shape_xml_into(&mut kids, cx, styles, slide, k, sid, pk, sctx, &tc, depth + 1)?;
    }
    Ok(format!("<p:grpSp><p:nvGrpSpPr><p:cNvPr id=\"{}\" name=\"\"/><p:cNvGrpSpPr/><p:nvPr/></p:nvGrpSpPr><p:grpSpPr>{}</p:grpSpPr>{}</p:grpSp>", sid, xf, kids))
}

#[allow(clippy::too_many_arguments)]
pub fn shape_xml_into(sp: &mut String, cx: &Cx, styles: &Styles, slide: &Slide, sh: &Shape, sid: i64, pk: &mut Pkg, sctx: &mut SlideCtx, tt: &[Num; 4], depth: u32) -> R<()> {
    if sh.grp_kind {
        sp.push_str(&group_xml(cx, styles, slide, sh, sid, pk, sctx, tt, depth)?);
        return Ok(());
    }
    if !sh.hasfsp {
        return Err(U!());
    }
    if is_connector(sh.sptype) {
        return Ok(());
    }
    let d = cx.d;
    let mut ph: Option<Rec> = None;
    let mut exref: Option<Rec> = None;
    for c in &sh.clientdata {
        if c.ty == 3011 {
            ph = Some(*c);
        } else if c.ty == 3009 {
            exref = Some(*c);
        }
    }
    if sh.props.contains_key(&0x39F) || sh.props.contains_key(&0x3A0) {
        return Err(U!());
    }
    if sh.sptype == 75 {
        if let Some(ex) = exref {
            let rf: Option<u32> = if ex.len >= 4 { Some(u32le_(d, ex.body)?) } else { None };
            let known = rf.map_or(false, |r| cx.m.exobjs.contains_key(&r));
            if known || !sh.props.contains_key(&0x104) {
                sp.push_str(&super::ole::ole_xml(cx, sh, sid, pk, sctx, tt, &ex)?);
                return Ok(());
            }
        }
        if let Some(pic) = pic_xml(cx, sh, sid, pk, sctx, tt)? {
            sp.push_str(&pic);
        }
        return Ok(());
    }
    let hidden = flag(sh.props.get(&0x3BF), 2, 2);
    let (mut t, ruler, pf9) = shape_text(cx, slide, sh)?;
    if t.is_none() {
        if let Some(b) = sh.cplx.get(&0xC0) {
            if !b.is_empty() {
                let s = utf16_replace(b);
                let s = s.split('\0').next().unwrap_or("");
                let mut to = TextObj { ttype: Some(4), text: s.chars().collect(), ..Default::default() };
                if let Some(Prop::I(gs)) = sh.props.get(&0xC3) {
                    if (gs >> 16) > 0 {
                        let n = to.text.len() as i64 + 1;
                        to.pf = Some(vec![(n, 0, Pf::default())]);
                        to.cf = Some(vec![(n, Cf { size: Some((gs >> 16).min(999)), ..Default::default() })]);
                    }
                }
                t = Some(Cow::Owned(to));
            }
        }
    }
    let mut anchor = anchor_of(sh).ok_or(U!())?;
    if super::build::autofit_native() && super::build::autofit_grow() && sh.text.is_some() && flag(sh.props.get(&0xBF), 2, 2) && ph.map_or(true, |p| p.ty != 3011 || true) && !sh.clientdata.iter().any(|c| c.ty == 3011) {
        if let Some(tx) = &t {
            let e = anchor_emu(&ints(&anchor), false, false)?;
            if let Ok(est) = autofit_height(styles, tx, e.2) {
                let h2 = est as f64 * 576.0 / 2540.0;
                let hd = (anchor[3] - anchor[1]) as f64;
                if h2 > hd {
                    anchor[3] = anchor[1] + h2 as i32;
                }
            }
        }
    }
    let anchor = xform(tt, &ints(&anchor))?;
    let mut name = shape_name(sh);
    let mut phx = String::new();
    let mut presobj = false;
    let center = ph.is_some() && t.is_some();
    let mut cls = spt(sh.sptype);
    if let Some(p) = ph {
        let pd = p.data(d);
        let pid = *pd.get(4).ok_or(F!())?;
        match pid {
            13..=16 => {
                if t.is_none() {
                } else if cls != "rect" {
                    name = String::new();
                    cls = "rect";
                } else {
                    phx = match pid {
                        13 | 15 => "<p:ph type=\"title\"/>".to_string(),
                        16 => "<p:ph type=\"subTitle\"/>".to_string(),
                        _ => "<p:ph/>".to_string(),
                    };
                    presobj = true;
                    name = format!("PlaceHolder {}", sid);
                }
            }
            19 => {
                if t.is_some() {
                    let has_ref = match sh.text {
                        Some(tx) => tx.children(d)?.iter().any(|r| r.ty == 3998),
                        None => false,
                    };
                    if !(sh.text.is_some() && has_ref) {
                        name = String::new();
                    }
                }
            }
            7..=10 => {
                if t.is_some() {
                    let ty = match pid {
                        7 => "dt",
                        8 => "sldNum",
                        9 => "ftr",
                        _ => "hdr",
                    };
                    phx = format!("<p:ph type=\"{}\" idx=\"{}\"/>", ty, pid - 6);
                    name = format!("PlaceHolder {}", sid);
                }
            }
            _ => {}
        }
    }
    let (x, y, w, h) = anchor_emu(&anchor, center, is_rotated(sh) && !center)?;
    let (mut fill, mut line) = fill_line(sh);
    if presobj {
        fill = false;
        line = false;
    }
    write!(sp, "<p:sp><p:nvSpPr><p:cNvPr id=\"{}\" name=\"", sid).unwrap();
    esc_into(&name, true, sp);
    sp.push('"');
    if hidden { sp.push_str(" hidden=\"1\""); }
    sp.push_str("/><p:cNvSpPr/><p:nvPr>");
    sp.push_str(&phx);
    write!(sp, "</p:nvPr></p:nvSpPr><p:spPr><a:xfrm><a:off x=\"{}\" y=\"{}\"/><a:ext cx=\"{}\" cy=\"{}\"/></a:xfrm>", x, y, w, h).unwrap();
    if cls == "cust" {
        sp.push_str("<a:custGeom/>");
    } else {
        write!(sp, "<a:prstGeom prst=\"{}\"><a:avLst/></a:prstGeom>", cls).unwrap();
    }
    if fill {
        sp.push_str("<a:solidFill><a:srgbClr val=\"000000\"/></a:solidFill>");
    }
    if line {
        sp.push_str("<a:ln><a:solidFill><a:srgbClr val=\"000000\"/></a:solidFill></a:ln>");
    }
    sp.push_str("</p:spPr>");
    match &t {
        Some(tobj) => {
            let pi = ParaIn { styles, fonts: &cx.m.fonts, d, presobj, ruler: ruler.as_ref() };
            text_xml_into(sp, &pi, cx.m, tobj, pf9.as_ref(), sctx)?;
        }
        None => sp.push_str("<p:txBody><a:bodyPr/><a:p/></p:txBody>"),
    }
    sp.push_str("</p:sp>");
    Ok(())
}

// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-FileCopyrightText: Copyright (c) 2004-2016 Yusuke Shinyama
// SPDX-FileCopyrightText: Copyright (c) 2015 Jeremy Singer-Vine
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0 AND MIT
// Derived from pdfminer.six (MIT, (c) Yusuke Shinyama) and pdfplumber (MIT, (c) Jeremy Singer-Vine), translated to Rust. See THIRD_PARTY_NOTICES.
use super::doc::*;
use super::interp::*;
use super::obj::*;
use crate::pdf2::xf::Img;
use crate::pdf2::xg::Obj as GObj;
use crate::pdf2::xm::{Ch, Col};
use std::cmp::Ordering;
use std::collections::HashMap;
use std::rc::Rc;

pub struct PageInfo {
    pub pno: i64,
    pub objid: u32,
    pub attrs: Rc<Dict>,
    pub rotation: i64,
    pub mediabox: [f64; 4],
    pub cropbox: [f64; 4],
    pub initial_doctop: f64,
    pub pm_mediabox: [f64; 4],
    pub pm_rotate: i64,
    pub resources: Option<Rc<Dict>>,
    pub contents: Vec<Obj>,
}
impl PageInfo {
    pub fn width(&self) -> f64 {
        self.mediabox[2] - self.mediabox[0]
    }
    pub fn height(&self) -> f64 {
        self.mediabox[3] - self.mediabox[1]
    }
}

fn resolve_all(doc: &Doc, o: &Obj, depth: usize) -> R<Obj> {
    if depth > 20 {
        return bl("resolve_all depth");
    }
    let r = doc.resolve(o)?;
    Ok(match r {
        Obj::Arr(a) => {
            let mut v = Vec::with_capacity(a.len());
            for x in a.iter() {
                v.push(resolve_all(doc, x, depth + 1)?);
            }
            Obj::Arr(Rc::new(v))
        }
        o => o,
    })
}

fn normalize_box(doc: &Doc, o: Option<&Obj>, rotation: i64) -> R<[f64; 4]> {
    let b = match o {
        Some(o) => resolve_all(doc, o, 0)?,
        None => return bl("box missing"),
    };
    let a = match b {
        Obj::Arr(a) => a,
        _ => return bl("box not a list"),
    };
    let mut v = vec![];
    for x in a.iter() {
        match x {
            Obj::Int(i) => v.push(*i as f64),
            Obj::Real(f) => v.push(*f),
            _ => return bl("box element"),
        }
    }
    if v.len() < 4 {
        return bl("box short");
    }
    let (mut x0, mut x1) = (v[0], v[2]);
    if x0 > x1 {
        std::mem::swap(&mut x0, &mut x1);
    }
    let (mut y0, mut y1) = (v[1], v[3]);
    if y0 > y1 {
        std::mem::swap(&mut y0, &mut y1);
    }
    if rotation == 90 || rotation == 270 {
        Ok([y0, x0, y1, x1])
    } else {
        Ok([x0, y0, x1, y1])
    }
}
fn invert_box(b: [f64; 4], h: f64) -> [f64; 4] {
    [b[0], h - b[3], b[2], h - b[1]]
}

pub fn build_pages(doc: &Doc) -> R<Vec<PageInfo>> {
    let pages = doc.create_pages()?;
    let mut out = Vec::with_capacity(pages.len());
    let mut doctop = 0.0f64;
    for (i, p) in pages.iter().enumerate() {
        let attrs = p.attrs.clone();
        let rot = match attrs.get("Rotate") {
            None => 0,
            Some(o) => match resolve_all(doc, o, 0)? {
                Obj::Null => 0,
                Obj::Int(i) => i,
                _ => return bl("Rotate type"),
            },
        };
        let rotation = rot.rem_euclid(360);
        let mb_raw = normalize_box(doc, attrs.get("MediaBox"), rotation)?;
        let mb_height = mb_raw[3] - mb_raw[1];
        let mediabox = invert_box(mb_raw, mb_height);
        let mut cropbox = mediabox;
        for nm in ["CropBox", "TrimBox", "BleedBox", "ArtBox"] {
            if attrs.has(nm) {
                let b = invert_box(normalize_box(doc, attrs.get(nm), rotation)?, mb_height);
                if nm == "CropBox" {
                    cropbox = b;
                }
            }
        }
        let pm_mediabox: [f64; 4] = match attrs.get("MediaBox") {
            None => return bl("no MediaBox"),
            Some(v) => {
                let l = doc.resolve(v)?;
                match l {
                    Obj::Arr(a) if a.len() == 4 => {
                        let mut m = [0.0; 4];
                        for k in 0..4 {
                            m[k] = match doc.resolve(&a[k])? {
                                Obj::Int(i) => i as f64,
                                Obj::Real(f) => f,
                                _ => return bl("pdfminer MediaBox element"),
                            };
                        }
                        m
                    }
                    _ => return bl("pdfminer MediaBox shape"),
                }
            }
        };
        let pm_rotate = (doc.int_value(attrs.get("Rotate").unwrap_or(&Obj::Int(0)))? + 360).rem_euclid(360);
        let resources = match attrs.get("Resources") {
            Some(r) => match doc.resolve(r)? {
                Obj::Dict(d) => Some(d),
                _ => None,
            },
            None => None,
        };
        let contents: Vec<Obj> = match attrs.get("Contents") {
            None => vec![],
            Some(c) => match doc.resolve(c)? {
                Obj::Arr(a) => a.iter().cloned().collect(),
                Obj::Null => vec![Obj::Null],
                o => vec![o],
            },
        };
        let pi = PageInfo { pno: i as i64 + 1, objid: p.objid, attrs, rotation, mediabox, cropbox, initial_doctop: doctop, pm_mediabox, pm_rotate, resources, contents };
        doctop += pi.height();
        out.push(pi);
    }
    Ok(out)
}

fn col_of(c: &Color) -> Col {
    match c {
        Color::Int0 => Col::Seq(vec![0.0]),
        Color::Num(f) => Col::Seq(vec![*f]),
        Color::Seq(v) => Col::Seq(v.clone()),
        _ => Col::Bad,
    }
}

fn str_repr(s: &str) -> R<String> {
    if s.chars().all(|c| (' '..='~').contains(&c) && c != '\'' && c != '\\') {
        Ok(format!("'{}'", s))
    } else {
        bl("str repr")
    }
}
fn tuple_repr(v: &[f64]) -> String {
    use crate::pdf2::xt::pyfloat_repr;
    let parts: Vec<String> = v.iter().map(|x| pyfloat_repr(*x)).collect();
    if v.len() == 1 {
        format!("({},)", parts[0])
    } else {
        format!("({})", parts.join(", "))
    }
}
pub fn color_repr(c: &Color) -> R<String> {
    use crate::pdf2::xt::pyfloat_repr;
    Ok(match c {
        Color::Int0 => "0".to_string(),
        Color::Num(f) => pyfloat_repr(*f),
        Color::Seq(v) => tuple_repr(v),
        Color::Name(s) => str_repr(s)?,
        Color::Pat(b, n) => {
            if b.len() == 1 {
                format!("({}, {})", pyfloat_repr(b[0]), str_repr(n)?)
            } else {
                format!("({}, {})", tuple_repr(b), str_repr(n)?)
            }
        }
    })
}
fn is_white(c: &Color) -> R<bool> {
    let vals: Vec<f64> = match c {
        Color::Int0 => return Ok(false),
        Color::Num(f) => return Ok(*f >= 0.97),
        Color::Seq(v) => v.clone(),
        Color::Name(s) => {
            if s.chars().any(|c| c.is_ascii_digit()) && s.chars().all(|c| c.is_ascii_digit()) {
                return bl("numeric colour name");
            }
            return Ok(false);
        }
        Color::Pat(..) => return Ok(false),
    };
    Ok(match vals.len() {
        1 => vals[0] >= 0.97,
        3 => vals.iter().cloned().fold(f64::INFINITY, |a, b| if b < a { b } else { a }) >= 0.97,
        4 => vals.iter().cloned().fold(f64::NEG_INFINITY, |a, b| if b > a { b } else { a }) <= 0.03,
        _ => false,
    })
}

pub struct ImgRef {
    pub stream: Rc<Stream>,
    pub srcsize: (f64, f64),
    pub srcsize_o: (Obj, Obj),
}
pub struct KernelIn {
    pub chars: Vec<Ch>,
    pub objs: Vec<GObj>,
    pub imgs: Vec<Img>,
    pub img_refs: Vec<ImgRef>,
    pub w: f64,
    pub h: f64,
}

fn fin(x: f64) -> bool {
    x.is_finite()
}

struct PC {
    h: f64,
    mb_x0: f64,
    mb_top: f64,
    doctop0: f64,
}

fn dedupe(chars: &[(Ch, f64)]) -> Vec<usize> {
    #[inline]
    fn mix(h: u64, x: u64) -> u64 {
        (h.rotate_left(5) ^ x).wrapping_mul(0x517c_c1b7_2722_0a95)
    }
    fn bytes(mut h: u64, b: &[u8]) -> u64 {
        for &c in b {
            h = mix(h, c as u64);
        }
        mix(h, b.len() as u64)
    }
    let same = |a: usize, b: usize| {
        let (ca, cb) = (&chars[a].0, &chars[b].0);
        ca.upright == cb.upright && ca.size == cb.size && ca.text == cb.text && (Rc::ptr_eq(&ca.font, &cb.font) || ca.font == cb.font)
    };
    let cmp = |a: f64, b: f64| a.partial_cmp(&b).unwrap_or(Ordering::Equal);
    let mut font: (Option<&Rc<str>>, u64) = (None, 0);
    let mut v: Vec<(u64, f64, u32)> = Vec::with_capacity(chars.len());
    for (i, (c, doctop)) in chars.iter().enumerate() {
        if !font.0.is_some_and(|f| Rc::ptr_eq(f, &c.font)) {
            font = (Some(&c.font), bytes(0x51_7c_c1, c.font.as_bytes()));
        }
        let h = mix(mix(bytes(font.1, c.text.as_bytes()), (c.size + 0.0).to_bits()), c.upright as u64);
        v.push((h, *doctop, i as u32));
    }
    v.sort_unstable_by(|a, b| a.0.cmp(&b.0).then_with(|| cmp(a.1, b.1)).then_with(|| a.2.cmp(&b.2)));
    let mut drop = vec![false; chars.len()];
    let mut row: Vec<(f64, f64, u32)> = vec![];
    let mut i = 0;
    while i < v.len() {
        let mut j = i + 1;
        while j < v.len() && v[j].0 == v[i].0 {
            if !same(v[i].2 as usize, v[j].2 as usize) {
                return dedupe_plain(chars);
            }
            if !(v[j].1 <= v[j - 1].1 + 1.0) {
                break;
            }
            j += 1;
        }
        if j - i > 1 {
            row.clear();
            row.extend(v[i..j].iter().map(|e| (chars[e.2 as usize].0.x0, e.1, e.2)));
            row.sort_unstable_by(|a, b| cmp(a.0, b.0).then_with(|| a.2.cmp(&b.2)));
            let mut a = 0;
            while a < row.len() {
                let mut b = a + 1;
                while b < row.len() && row[b].0 <= row[b - 1].0 + 1.0 {
                    b += 1;
                }
                let mut best = row[a];
                for &e in &row[a + 1..b] {
                    let d = cmp(e.1, best.1).then_with(|| cmp(e.0, best.0)).then_with(|| e.2.cmp(&best.2));
                    drop[if d == Ordering::Less { std::mem::replace(&mut best, e).2 } else { e.2 } as usize] = true;
                }
                a = b;
            }
        }
        i = j;
    }
    (0..chars.len()).filter(|&k| !drop[k]).collect()
}

fn dedupe_plain(chars: &[(Ch, f64)]) -> Vec<usize> {
    let mut idx: Vec<usize> = (0..chars.len()).collect();
    idx.sort_by(|&a, &b| {
        let (ca, cb) = (&chars[a].0, &chars[b].0);
        ca.upright
            .cmp(&cb.upright)
            .then_with(|| ca.text.as_bytes().cmp(cb.text.as_bytes()))
            .then_with(|| ca.font.as_bytes().cmp(cb.font.as_bytes()))
            .then_with(|| ca.size.partial_cmp(&cb.size).unwrap_or(Ordering::Equal))
    });
    let mut keep: Vec<usize> = vec![];
    let mut i = 0;
    while i < idx.len() {
        let mut j = i + 1;
        while j < idx.len() {
            let (ca, cb) = (&chars[idx[i]].0, &chars[idx[j]].0);
            if ca.upright == cb.upright && ca.text == cb.text && ca.font == cb.font && ca.size == cb.size {
                j += 1;
            } else {
                break;
            }
        }
        let grp: Vec<usize> = idx[i..j].to_vec();
        if grp.len() == 1 {
            keep.push(grp[0]);
        } else {
            for yc in cluster_objects(&grp, &|k| chars[k].1) {
                for xc in cluster_objects(&yc, &|k| chars[k].0.x0) {
                    let mut best = xc[0];
                    for &k in &xc[1..] {
                        let (a, b) = ((chars[k].1, chars[k].0.x0), (chars[best].1, chars[best].0.x0));
                        if a.0 < b.0 || (a.0 == b.0 && a.1 < b.1) {
                            best = k;
                        }
                    }
                    keep.push(best);
                }
            }
        }
        i = j;
    }
    keep.sort_unstable();
    keep
}

fn cluster_objects(xs: &[usize], key: &dyn Fn(usize) -> f64) -> Vec<Vec<usize>> {
    let tol = 1.0;
    let mut vals: Vec<f64> = xs.iter().map(|&k| key(k)).collect();
    vals.sort_by(|a, b| a.partial_cmp(b).unwrap_or(Ordering::Equal));
    vals.dedup();
    let mut ids: Vec<(f64, usize)> = Vec::with_capacity(vals.len());
    let mut cid = 0usize;
    if !vals.is_empty() {
        let mut last = vals[0];
        ids.push((vals[0], 0));
        for &x in &vals[1..] {
            if !(x <= last + tol) {
                cid += 1;
            }
            ids.push((x, cid));
            last = x;
        }
    }
    let nclusters = cid + 1;
    let lookup = |v: f64| -> usize {
        let p = ids.partition_point(|&(x, _)| x < v);
        ids[p].1
    };
    let mut out: Vec<Vec<usize>> = vec![vec![]; if xs.is_empty() { 0 } else { nclusters }];
    for &k in xs {
        out[lookup(key(k))].push(k);
    }
    out.retain(|c| !c.is_empty());
    out
}

fn base_shift(out: &Out) -> Vec<f64> {
    let flat = |c: &super::interp::Char| c.upright && c.matrix[1].abs() < 1e-6 && c.matrix[2].abs() < 1e-6;
    let odd = |c: &super::interp::Char| c.matrix[3] > 0.0 && c.y0 - c.matrix[5] < -0.75 * c.size;
    let mut seen: Vec<(&str, bool)> = vec![];
    let mut last: Option<usize> = None;
    let mut sh = vec![0.0; out.chars.len()];
    let find = |seen: &Vec<(&str, bool)>, last: Option<usize>, n: &str| -> Option<usize> {
        if last.map_or(false, |k| seen[k].0 == n) { last } else { seen.iter().position(|s| s.0 == n) }
    };
    for c in out.chars.iter() {
        let k = find(&seen, last, &c.fontname);
        if k.is_some() {
            last = k;
        } else if flat(c) {
            seen.push((&c.fontname, odd(c)));
        }
    }
    if !seen.iter().any(|s| s.1) {
        return vec![];
    }
    for (i, c) in out.chars.iter().enumerate() {
        last = find(&seen, last, &c.fontname);
        if last.map_or(false, |k| seen[k].1) && flat(c) && odd(c) {
            let low = if "\u{2032}\u{2033}\u{2020}\u{2021}\u{2217}".contains(&*c.text) { 0.45 } else { 0.25 };
            sh[i] = c.matrix[5] - low * c.size - c.y0;
        }
    }
    sh
}

pub fn build_kernel_in(doc: &Doc, pi: &PageInfo, out: &Out, dedupe_on: bool, level: bool) -> R<KernelIn> {
    let w = pi.width();
    let h = pi.height();
    let pc = PC { h, mb_x0: pi.mediabox[0], mb_top: pi.mediabox[1], doctop0: pi.initial_doctop };
    let mb_y = pc.mb_top + pc.h;
    let mut chars: Vec<(Ch, f64)> = Vec::with_capacity(out.chars.len());
    let shift = if level { base_shift(out) } else { vec![] };
    for (k, c) in out.chars.iter().enumerate() {
        let d = shift.get(k).copied().unwrap_or(0.0);
        let top = (pc.h - c.y1) + pc.mb_top;
        let bottom = (pc.h - c.y0) + pc.mb_top;
        let (mut x0, mut x1) = (c.x0, c.x1);
        if pc.mb_x0 != 0.0 {
            x0 += pc.mb_x0;
            x1 += pc.mb_x0;
        }
        let doctop = pc.doctop0 + top - d;
        let (top, bottom) = (top - d, bottom - d);
        if !(fin(x0) && fin(x1) && fin(top) && fin(bottom) && fin(c.size) && fin(doctop)) {
            return bl("non-finite char");
        }
        chars.push((
            Ch { x0, x1, top, bottom, size: c.size, text: c.text.clone(), font: c.fontname.clone(), upright: c.upright, matrix: Some(c.matrix), render: Some(c.render), col: col_of(&c.ncolor), weight: None },
            doctop,
        ));
    }
    let chars: Vec<Ch> = if dedupe_on {
        let keep = dedupe(&chars);
        let mut slots: Vec<Option<Ch>> = chars.into_iter().map(|(c, _)| Some(c)).collect();
        keep.into_iter().map(|i| slots[i].take().unwrap()).collect()
    } else {
        chars.into_iter().map(|(c, _)| c).collect()
    };
    let pa = w * h;
    let mut objs: Vec<GObj> = vec![];
    for (kind, kcode) in [(PK::Rect, 0u8), (PK::Line, 1), (PK::Curve, 2)] {
        for p in out.paths.iter().filter(|p| p.kind == kind) {
            let top = (pc.h - p.y1) + pc.mb_top;
            let bottom = (pc.h - p.y0) + pc.mb_top;
            let (mut x0, mut x1) = (p.x0, p.x1);
            if pc.mb_x0 != 0.0 {
                x0 += pc.mb_x0;
                x1 += pc.mb_x0;
            }
            if !(fin(x0) && fin(x1) && fin(top) && fin(bottom)) {
                return bl("non-finite path");
            }
            let b = [if x0 > 0.0 { x0 } else { 0.0 }, if top > 0.0 { top } else { 0.0 }, if x1 < w { x1 } else { w }, if bottom < h { bottom } else { h }];
            if b[2] < b[0] || b[3] < b[1] {
                continue;
            }
            let white = is_white(&p.ncolor)?;
            if kcode != 1 {
                if !p.stroke && !p.fill {
                    continue;
                }
                if p.fill && !p.stroke && white {
                    continue;
                }
            }
            let wd = b[2] - b[0];
            let ht = b[3] - b[1];
            let area = (if wd > 0.0 { wd } else { 0.0 }) * (if ht > 0.0 { ht } else { 0.0 });
            if kcode != 1 && area > 0.6 * pa {
                continue;
            }
            let mut pts = Vec::with_capacity(p.pts.len());
            for &(px, py) in p.pts.iter() {
                let (qx, qy) = (pc.mb_x0 + px, mb_y - py);
                if !(fin(qx) && fin(qy)) {
                    return bl("non-finite pts");
                }
                pts.push((qx, qy));
            }
            objs.push(GObj { kind: kcode, b, pts, stroke: p.stroke || kcode == 1, fill: p.fill && kcode != 1, white, col: color_repr(&p.ncolor)? });
        }
    }
    let mut imgs = vec![];
    let mut img_refs = vec![];
    for im in out.images.iter() {
        let top = (pc.h - im.y1) + pc.mb_top;
        let bottom = (pc.h - im.y0) + pc.mb_top;
        let (mut x0, mut x1) = (im.x0, im.x1);
        if pc.mb_x0 != 0.0 {
            x0 += pc.mb_x0;
            x1 += pc.mb_x0;
        }
        let g = |a: &Obj| -> R<(f64, Obj)> {
            let r = doc.resolve(a)?;
            match &r {
                Obj::Int(i) => Ok((*i as f64, r.clone())),
                Obj::Real(f) => Ok((*f, r.clone())),
                _ => bl("image srcsize not numeric"),
            }
        };
        let wv = match im.stream.attrs.get("W") {
            Some(o) => o,
            None => match im.stream.attrs.get("Width") {
                Some(o) => o,
                None => return bl("image width missing"),
            },
        };
        let hv = match im.stream.attrs.get("H") {
            Some(o) => o,
            None => match im.stream.attrs.get("Height") {
                Some(o) => o,
                None => return bl("image height missing"),
            },
        };
        let (sw, swo) = g(wv)?;
        let (sh, sho) = g(hv)?;
        let src = (sw, sh);
        if !(fin(x0) && fin(x1) && fin(top) && fin(bottom) && fin(src.0) && fin(src.1)) {
            return bl("non-finite image");
        }
        imgs.push(Img { b: [x0, top, x1, bottom], src: Some(src) });
        img_refs.push(ImgRef { stream: im.stream.clone(), srcsize: src, srcsize_o: (swo, sho) });
    }
    Ok(KernelIn { chars, objs, imgs, img_refs, w, h })
}

fn py_name(doc: &Doc, o: Option<&Obj>) -> R<String> {
    let x = match o {
        Some(o) => doc.resolve(o)?,
        None => Obj::Null,
    };
    Ok(match x {
        Obj::Name(n) => match std::str::from_utf8(&n) {
            Ok(s) => s.to_string(),
            Err(_) => n.iter().map(|&c| c as char).collect(),
        },
        Obj::Str(b) => b.iter().map(|&c| c as char).collect(),
        Obj::Null => String::new(),
        Obj::Int(i) => i.to_string(),
        _ => return bl("_name of odd object"),
    })
}
fn desc_weight(doc: &Doc, fd: &Obj) -> R<Option<f64>> {
    let fd = doc.resolve(fd)?;
    let d = match fd {
        Obj::Dict(d) => d,
        _ => return Ok(None),
    };
    if let Some(w) = d.get("FontWeight") {
        match doc.resolve(w)? {
            Obj::Int(i) if (100..=1000).contains(&i) => return Ok(Some(i as f64)),
            Obj::Real(f) if (100.0..=1000.0).contains(&f) => return Ok(Some(f)),
            Obj::Bool(_) => return bl("bool weight"),
            _ => {}
        }
    }
    let flags = match d.get("Flags") {
        Some(f) => doc.resolve(f)?,
        None => Obj::Int(0),
    };
    if let Obj::Int(f) = flags {
        if f & (1 << 18) != 0 {
            return Ok(Some(700.0));
        }
    }
    Ok(None)
}
fn desc_stemv(doc: &Doc, fd: &Obj) -> R<Option<f64>> {
    let fd = doc.resolve(fd)?;
    let d = match fd {
        Obj::Dict(d) => d,
        _ => return Ok(None),
    };
    match d.get("StemV") {
        Some(v) => match doc.resolve(v)? {
            Obj::Int(i) if i > 0 => Ok(Some(i as f64)),
            Obj::Real(f) if f > 0.0 => Ok(Some(f)),
            Obj::Bool(_) => bl("bool stemv"),
            _ => Ok(None),
        },
        None => Ok(None),
    }
}

fn stem_guess(doc: &Doc, fd: &Obj, sv: f64) -> R<bool> {
    let d = match doc.resolve(fd)? {
        Obj::Dict(d) => d,
        _ => return Ok(false),
    };
    let bb = match d.get("FontBBox") {
        Some(b) => doc.resolve(b)?,
        None => return Ok(false),
    };
    if let Obj::Arr(a) = bb {
        if a.len() < 3 {
            return Ok(false);
        }
        let n = |o: &Obj| -> R<Option<f64>> {
            Ok(match doc.resolve(o)? {
                Obj::Int(i) => Some(i as f64),
                Obj::Real(f) => Some(f),
                _ => None,
            })
        };
        if let (Some(x0), Some(x1)) = (n(&a[0])?, n(&a[2])?) {
            let w = x1 - x0;
            return Ok(w > 0.0 && (sv - 0.15 * w).abs() <= 1.0);
        }
    }
    Ok(false)
}

pub fn page_font_weights(doc: &Doc, pi: &PageInfo, stem_on: bool) -> R<HashMap<String, f64>> {
    let mut stem: Vec<String> = vec![];
    let mut out = page_font_weights_raw(doc, pi, stem_on, &mut stem)?;
    if !stem.is_empty() && stem_on {
        let clean = |b: &str| -> String {
            let c: Vec<char> = b.chars().collect();
            if c.len() > 7 && c[6] == '+' && c[..6].iter().all(|x| x.is_ascii_uppercase()) { c[7..].iter().collect() } else { b.to_string() }
        };
        for b in &stem {
            let cb = clean(b);
            let hit = out.keys().any(|o| {
                let co = clean(o);
                o != b && co.chars().count() > cb.chars().count() && co.starts_with(&cb) && crate::pdf2::xmain::name_style(o).map_or(false, |w| w >= 600)
            });
            if hit {
                out.insert(b.clone(), 400.0);
            }
        }
    }
    Ok(out)
}
fn page_font_weights_raw(doc: &Doc, pi: &PageInfo, stem_on: bool, stem: &mut Vec<String>) -> R<HashMap<String, f64>> {
    use crate::pdf2::xmain::name_style;
    let mut out: HashMap<String, f64> = HashMap::new();
    let res = match &pi.resources {
        Some(r) => r.clone(),
        None => return Ok(out),
    };
    let fonts = match res.get("Font") {
        Some(f) => doc.resolve(f)?,
        None => Obj::Null,
    };
    let mut todo: Vec<Obj> = vec![fonts];
    let xo = match res.get("XObject") {
        Some(x) => doc.resolve(x)?,
        None => Obj::Null,
    };
    if let Obj::Dict(xd) = &xo {
        for (_, v) in xd.items.iter() {
            let st = doc.resolve(v)?;
            if let Obj::Stream(s) = st {
                if let Some(r) = s.attrs.get("Resources") {
                    let r = doc.resolve(r)?;
                    let truthy = match &r {
                        Obj::Dict(d) => d.len() > 0,
                        Obj::Null => false,
                        Obj::Arr(a) => !a.is_empty(),
                        _ => true,
                    };
                    if truthy {
                        match &r {
                            Obj::Dict(rd) => {
                                if let Some(f) = rd.get("Font") {
                                    let f = doc.resolve(f)?;
                                    let ft = match &f {
                                        Obj::Dict(d) => d.len() > 0,
                                        Obj::Null => false,
                                        Obj::Arr(a) => !a.is_empty(),
                                        _ => true,
                                    };
                                    if ft {
                                        todo.push(f);
                                    }
                                }
                            }
                            _ => {
                            }
                        }
                    }
                }
            }
        }
    } else if !matches!(xo, Obj::Null) {
        return Ok(out);
    }
    for fdict in todo {
        let fd = match fdict {
            Obj::Dict(d) => d,
            Obj::Null => continue,
            _ => return Ok(out),
        };
        for (_, rf) in fd.items.iter() {
            let f = doc.resolve(rf)?;
            let f = match f {
                Obj::Dict(d) => d,
                _ => continue,
            };
            let base = py_name(doc, f.get("BaseFont"))?;
            let mut w: Option<f64> = None;
            let mut fdo: Option<Obj> = f.get("FontDescriptor").cloned();
            let truthy_df = match f.get("DescendantFonts") {
                None => false,
                Some(Obj::Arr(a)) => !a.is_empty(),
                Some(_) => true,
            };
            if fdo.is_none() && truthy_df {
                let df = doc.resolve(f.get("DescendantFonts").unwrap())?;
                match df {
                    Obj::Arr(a) if !a.is_empty() => {
                        let d0 = doc.resolve(&a[0])?;
                        match d0 {
                            Obj::Dict(dd) => fdo = dd.get("FontDescriptor").cloned(),
                            _ => return Ok(out),
                        }
                    }
                    Obj::Arr(_) | Obj::Null => {}
                    _ => return Ok(out),
                }
            }
            if let Some(fdv) = &fdo {
                w = desc_weight(doc, fdv)?;
            }
            let nw = name_style(&base);
            if nw.is_none() && w.is_none() && fdo.is_some() {
                let sv = desc_stemv(doc, fdo.as_ref().unwrap())?;
                if let Some(s) = sv {
                    if s >= 120.0 && !(stem_on && stem_guess(doc, fdo.as_ref().unwrap(), s)?) {
                        stem.push(base.clone());
                        w = Some(700.0);
                    }
                }
            }
            let val = match nw {
                Some(n) => n as f64,
                None => w.unwrap_or(400.0),
            };
            out.insert(base, val);
        }
    }
    Ok(out)
}

// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
// “본 제품은 한글과컴퓨터의 ᄒᆞᆫ글 문서 파일(.hwp) 공개 문서를 참고하여 개발하였습니다.”
use super::blocks::*;
use super::cellgap;
use super::look;
use crate::tir::sym::sym;
use super::cfb::Cfb;
use super::common::*;
use super::eqn::hwp_eqn_to_latex;
use crate::bail;
use crate::structure::re::Mode;
use crate::tir::ir::*;
use crate::util::R;
use std::rc::Rc;

const T_FACE: u32 = 19;
const T_CHAR: u32 = 21;
const T_NUMBERING: u32 = 23;
const T_BULLET: u32 = 24;
const T_PARA: u32 = 25;
const T_STYLE: u32 = 26;
const T_BIN: u32 = 18;
const T_BORDER: u32 = 20;
const T_PARA_HEADER: u32 = 66;
const T_PARA_TEXT: u32 = 67;
const T_PARA_CHAR: u32 = 68;
const T_PARA_LINE: u32 = 69;
const T_CTRL_HEADER: u32 = 71;
const T_LIST_HEADER: u32 = 72;
const T_PAGE_DEF: u32 = 73;
const T_SHAPE_COMP: u32 = 76;
const T_TABLE: u32 = 77;
const T_SC_RECT: u32 = 79;
const T_SC_ELLIPSE: u32 = 80;
const T_SC_POLYGON: u32 = 82;
const T_SC_OLE: u32 = 84;
const T_SC_PICTURE: u32 = 85;
const T_SC_CONTAINER: u32 = 86;
const T_EQEDIT: u32 = 88;
const T_SC_TEXTART: u32 = 90;

const NUM_FORMATS: [&str; 15] = [
    "DIGIT", "CIRCLED_DIGIT", "ROMAN_CAPITAL", "ROMAN_SMALL", "LATIN_CAPITAL", "LATIN_SMALL", "CIRCLED_LATIN_CAPITAL", "CIRCLED_LATIN_SMALL", "HANGUL_SYLLABLE",
    "CIRCLED_HANGUL_SYLLABLE", "HANGUL_JAMO", "CIRCLED_HANGUL_JAMO", "HANGUL_PHONETIC", "IDEOGRAPH", "CIRCLED_IDEOGRAPH",
];
fn is_inline(c: u16) -> bool {
    matches!(c, 4..=9 | 19 | 20)
}
fn is_extended(c: u16) -> bool {
    matches!(c, 1..=3 | 11 | 12 | 14..=18 | 21..=23)
}

struct Rec {
    tag: u32,
    off: usize,
    len: usize,
    kids: Vec<usize>,
}
struct Sec {
    buf: Vec<u8>,
    recs: Vec<Rec>,
}
impl Sec {
    fn data(&self, r: usize) -> &[u8] {
        let x = &self.recs[r];
        &self.buf[x.off..x.off + x.len]
    }
    fn first(&self, r: usize, tag: u32) -> Option<usize> {
        self.recs[r].kids.iter().copied().find(|&k| self.recs[k].tag == tag)
    }
}
fn records(buf: Vec<u8>) -> Sec {
    let n = buf.len();
    let mut recs = vec![Rec { tag: u32::MAX, off: 0, len: 0, kids: vec![] }];
    let mut levels: Vec<i64> = vec![-1];
    let mut stack: Vec<usize> = vec![0];
    let mut i = 0usize;
    while i + 4 <= n {
        let h = u32::from_le_bytes([buf[i], buf[i + 1], buf[i + 2], buf[i + 3]]);
        i += 4;
        let (tag, level, mut size) = (h & 0x3FF, ((h >> 10) & 0x3FF) as i64, ((h >> 20) & 0xFFF) as usize);
        if size == 0xFFF {
            if i + 4 > n {
                break;
            }
            size = u32::from_le_bytes([buf[i], buf[i + 1], buf[i + 2], buf[i + 3]]) as usize;
            i += 4;
        }
        let end = (i + size).min(n);
        let id = recs.len();
        recs.push(Rec { tag, off: i.min(n), len: end - i.min(n), kids: vec![] });
        levels.push(level);
        while stack.len() > 1 && levels[*stack.last().unwrap()] >= level {
            stack.pop();
        }
        let p = *stack.last().unwrap();
        recs[p].kids.push(id);
        stack.push(id);
        i += size;
    }
    Sec { buf, recs }
}

#[derive(Clone, Default)]
struct CharI {
    size: f64,
    italic: bool,
    bold: bool,
    face: u16,
    sup: bool,
    color: String,
    ratio: i64,
    spc: i64,
    ground: bool,
}
#[derive(Clone)]
struct ParaI {
    head: &'static str,
    head_level: i64,
    head_id: i64,
    left: i64,
    right: i64,
    indent: i64,
    align: &'static str,
    page_break_before: bool,
    ground: bool,
}
struct StyleI {
    name: String,
    eng: String,
}
struct NumI {
    levels: Vec<(i64, String, String, i64)>,
}
struct Doc {
    faces: Vec<String>,
    chars: Vec<CharI>,
    paras: Vec<ParaI>,
    styles: Vec<StyleI>,
    numberings: Vec<NumI>,
    bullets: Vec<String>,
    borders: Vec<[bool; 4]>,
    fills: Vec<bool>,
    tints: Vec<Val>,
    bins: Vec<Option<String>>,
}

struct Pend {
    pos: usize,
    blk: NId,
    vo: Option<i64>,
    geo: Option<Option<(i32, i32)>>,
}
#[derive(Default)]
struct PS {
    buf: String,
    n: usize,
    out: Vec<NId>,
    pending: Vec<Pend>,
    fstack: Vec<(String, String, usize)>,
}
impl PS {
    fn push(&mut self, x: &str) {
        self.buf.push_str(x);
        self.n += nchars(x);
    }
}

pub struct Out {
    pub blocks: Vec<NId>,
    pub n_pages: i64,
    pub page_wh: Option<(f64, f64)>,
    pub comments: Vec<NId>,
    pub warnings: Vec<String>,
}

pub struct Hwp5<'a> {
    pub ir: &'a mut Ir,
    ctx: Ctx,
    d: Doc,
    hf: Hf,
    sec: Rc<Sec>,
    comments: Vec<NId>,
    page_wh: Option<(f64, f64)>,
    laid_out: bool,
}

fn float_vo(d: &[u8]) -> R<i64> {
    if d.len() < 12 {
        return Ok(0);
    }
    let attr = u32at(d, 4)?;
    if attr & 1 != 0 || ((attr >> 3) & 3) != 2 {
        return Ok(0);
    }
    let vo = i32at(d, 8)? as i64;
    Ok(if vo > 0 { vo } else { 0 })
}
fn abs_geo(d: &[u8]) -> R<Option<(i32, i32)>> {
    if d.len() < 16 {
        return Ok(None);
    }
    let attr = u32at(d, 4)?;
    if attr & 1 != 0 || ((attr >> 3) & 3) > 1 || ((attr >> 8) & 3) > 1 {
        return Ok(None);
    }
    Ok(Some((i32at(d, 8)?, i32at(d, 12)?)))
}
fn float_sorted(pending: Vec<Pend>) -> Vec<Pend> {
    let idx: Vec<usize> = pending.iter().enumerate().filter(|(_, pe)| matches!(pe.geo, Some(Some(_)))).map(|(i, _)| i).collect();
    if idx.len() < 2 {
        return pending;
    }
    let mut grp: Vec<(usize, Vec<usize>)> = vec![];
    for &i in &idx {
        match grp.iter_mut().find(|g| g.0 == pending[i].pos) {
            Some(g) => g.1.push(i),
            None => grp.push((pending[i].pos, vec![i])),
        }
    }
    let mut order: Vec<usize> = (0..pending.len()).collect();
    for (_, ii) in grp {
        if ii.len() < 2 {
            continue;
        }
        let geo = |i: usize| pending[i].geo.unwrap().unwrap();
        let mut srt = ii.clone();
        srt.sort_by_key(|&i| (pyround(geo(i).0 as f64 / 600.0), geo(i).1));
        for (slot, src) in ii.iter().zip(srt.iter()) {
            order[*slot] = *src;
        }
    }
    let mut taken: Vec<Option<Pend>> = pending.into_iter().map(Some).collect();
    let mut res = Vec::with_capacity(order.len());
    for &o in &order {
        res.push(taken[o].take().expect("perm"));
    }
    res
}

fn shape_ground(d: &[u8]) -> Option<bool> {
    let same = d.len() >= 8 && d[..4] == d[4..8];
    let mut p = (if same || d.is_empty() { 8 } else { 4 }) + 42;
    if d.len() < p + 2 {
        return None;
    }
    p += 2 + 48 + 96 * u16::from_le_bytes([d[p], d[p + 1]]) as usize + 13;
    if d.len() < p + 8 {
        return None;
    }
    let kind = u32::from_le_bytes([d[p], d[p + 1], d[p + 2], d[p + 3]]);
    let col = u32::from_le_bytes([d[p + 4], d[p + 5], d[p + 6], d[p + 7]]);
    if kind & 6 != 0 {
        return Some(true);
    }
    if kind & 1 != 0 {
        Some(col & 0xFFFFFF != 0xFFFFFF)
    } else {
        None
    }
}

fn banner_lines(ir: &Ir, bl: &[NId], at: Option<LId>, out: &mut Vec<(NId, Option<LId>)>, depth: usize) -> R<()> {
    let kk = k();
    if depth > 64 {
        bail!("group depth");
    }
    for &b in bl {
        let is_p = matches!(ir.get(b, kk.t), Some(Val::Str(t)) if &**t == "p");
        if is_p && matches!(ir.get(b, kk.text), Some(Val::Str(x)) if !pystrip(x).is_empty()) {
            out.push((b, at));
        } else if let Some(Val::List(l)) = ir.get(b, kk.kids) {
            let mut v = vec![];
            for x in ir.list(*l) {
                if let Val::Node(n) = x {
                    v.push(*n);
                }
            }
            banner_lines(ir, &v, Some(*l), out, depth + 1)?;
        }
    }
    Ok(())
}

fn strip_banner(ir: &mut Ir, d: &[u8], kids: &mut Vec<NId>, page_w: f64) -> R<bool> {
    let kk = k();
    let same = d.len() >= 8 && d[..4] == d[4..8];
    let p = if same || d.is_empty() { 8 } else { 4 };
    if d.len() < p + 28 || page_w == 0.0 {
        return Ok(false);
    }
    let (w, h) = (u32at(d, p + 20)? as f64 / 100.0, u32at(d, p + 24)? as f64 / 100.0);
    let mut t = vec![];
    banner_lines(ir, kids, None, &mut t, 0)?;
    if w < 0.75 * page_w || h > 60.0 || t.is_empty() || t.len() > 2 {
        return Ok(false);
    }
    let txt: Vec<String> = t.iter().map(|x| get_str(ir, x.0, kk.text).map(|v| pystrip(&v).to_string()).unwrap_or_default()).collect();
    if txt.iter().any(|x| x.contains('\n')) || (t.len() == 2 && nchars(&txt[0]) > 6) {
        return Ok(false);
    }
    if t.len() == 2 {
        let (a, around) = t[0];
        ir.set(t[1].0, kk.text, vstr(&format!("{} {}", txt[0], txt[1])));
        match around {
            None => kids.retain(|&x| x != a),
            Some(l) => {
                let v: Vec<Val> = ir.list(l).iter().filter(|x| !matches!(x, Val::Node(n) if *n == a)).cloned().collect();
                ir.lists[l as usize].v = v;
            }
        }
    }
    Ok(true)
}

fn dec_name(ext: &str) -> R<String> {
    if !ext.is_ascii() {
        bail!("bin ext non-ascii");
    }
    Ok(ext.to_ascii_lowercase())
}

impl<'a> Hwp5<'a> {
    fn docinfo(cfb: &mut Cfb, compressed: bool, hf: &Hf) -> R<Doc> {
        let raw = match cfb.read_path(&["DocInfo"])? {
            Some(r) => r,
            None => bail!("no DocInfo"),
        };
        let buf = if compressed { inflate(&raw)? } else { raw };
        let sec = records(buf);
        let mut d = Doc { faces: vec![], chars: vec![], paras: vec![], styles: vec![], numberings: vec![], bullets: vec![], borders: vec![], fills: vec![], tints: vec![], bins: vec![] };
        let mut bincand: Option<Vec<(String, String)>> = None;
        for r in 1..sec.recs.len() {
            let b = sec.data(r);
            match sec.recs[r].tag {
                T_FACE => {
                    let (name, _) = hwpstr(b, 1);
                    d.faces.push(name);
                }
                T_CHAR if b.len() >= 56 => {
                    let face = u16at(b, 0)?;
                    let size = i32at(b, 42)? as f64 / 100.0;
                    let pr = u32at(b, 46)?;
                    let color = u32at(b, 52)?;
                    let filled = |i: usize| i >= 1 && i <= d.fills.len() && d.fills[i - 1];
                    let ground = (b.len() >= 64 && u32at(b, 60)? & 0xFFFFFF != 0xFFFFFF) || (b.len() >= 70 && filled(u16at(b, 68)? as usize));
                    d.chars.push(CharI {
                        ratio: b[14] as i64,
                        spc: b[21] as i8 as i64,
                        ground,
                        size,
                        italic: pr & 1 != 0,
                        bold: pr & 2 != 0,
                        face,
                        sup: pr & (1 << 15) != 0,
                        color: format!("#{:02X}{:02X}{:02X}", color & 0xFF, (color >> 8) & 0xFF, (color >> 16) & 0xFF),
                    });
                }
                T_PARA if b.len() >= 42 => {
                    let p1 = u32at(b, 0)?;
                    let (left, right, indent) = (i32at(b, 4)? as i64, i32at(b, 8)? as i64, i32at(b, 12)? as i64);
                    let bf = u16at(b, 32)? as usize;
                    let ground = bf >= 1 && bf <= d.fills.len() && d.fills[bf - 1];
                    let head_id = u16at(b, 30)? as i64;
                    let head = match (p1 >> 23) & 3 {
                        1 => "OUTLINE",
                        2 => "NUMBER",
                        3 => "BULLET",
                        _ => "NONE",
                    };
                    let al = ((p1 >> 2) & 7) as usize;
                    let align = if al < 6 { ["JUSTIFY", "LEFT", "RIGHT", "CENTER", "DISTRIBUTE", "DIVIDE"][al] } else { "" };
                    d.paras.push(ParaI { head, head_level: ((p1 >> 25) & 7) as i64, head_id, left, right, indent, align, page_break_before: p1 & (1 << 19) != 0, ground });
                }
                T_STYLE => {
                    let (name, o) = hwpstr(b, 0);
                    let (eng, _o) = hwpstr(b, o);
                    d.styles.push(StyleI { name, eng });
                }
                T_NUMBERING => {
                    let mut levels: Vec<(i64, String, String, i64)> = vec![];
                    let mut o = 0usize;
                    for lv in 1..8i64 {
                        if o + 12 > b.len() {
                            break;
                        }
                        let pr = u32at(b, o)?;
                        o += 12;
                        let (fmt_s, o2) = hwpstr(b, o);
                        o = o2;
                        let nf = ((pr >> 5) & 0x1F) as usize;
                        levels.push((lv, if nf < NUM_FORMATS.len() { NUM_FORMATS[nf].to_string() } else { "DIGIT".to_string() }, fmt_s, 1));
                    }
                    o += 2;
                    for lv in 1..8i64 {
                        if o + 4 <= b.len() {
                            if let Some(e) = levels.iter_mut().find(|e| e.0 == lv) {
                                let v = u32at(b, o)? as i64;
                                e.3 = if v == 0 { 1 } else { v };
                            }
                        }
                        o += 4;
                    }
                    d.numberings.push(NumI { levels });
                }
                T_BORDER => {
                    let mut vis = [false; 4];
                    for kx in 0..4 {
                        let o = 2 + 6 * kx;
                        vis[kx] = b.len() > o && b[o] != 0;
                    }
                    d.borders.push(vis);
                    let mut filled = false;
                    let mut tint = Val::None;
                    if b.len() >= 36 {
                        let ftype = u32at(b, 32)?;
                        if ftype & 1 != 0 && b.len() >= 40 {
                            let col = u32at(b, 36)?;
                            filled = (col & 0xFFFFFF) != 0xFFFFFF;
                            if filled {
                                tint = Val::Int((col & 0xFFFFFF) as i64);
                            }
                        } else if ftype & 6 != 0 {
                            filled = true;
                            tint = vstr("*");
                        }
                    }
                    d.fills.push(filled);
                    d.tints.push(tint);
                }
                T_BULLET => {
                    let ch = if b.len() >= 14 { dec16(&b[12..14]) } else { "•".to_string() };
                    d.bullets.push(ch);
                }
                T_BIN => {
                    let pr = u16at(b, 0)?;
                    if pr & 0xF == 0 {
                        d.bins.push(None);
                    } else {
                        let bid = u16at(b, 2)?;
                        let (ext, _) = hwpstr(b, 4);
                        let nm = format!("BinData/BIN{:04X}.{}", bid, dec_name(&ext)?);
                        let mut name = nm.clone();
                        if hf.figstd {
                            if bincand.is_none() {
                                let mut v = vec![];
                                for e in cfb.listdir() {
                                    if !e.is_empty() && e[0] == "BinData" {
                                        let j = e.join("/");
                                        v.push((j.to_ascii_lowercase(), j));
                                    }
                                }
                                bincand = Some(v);
                            }
                            let lk = nm.to_ascii_lowercase();
                            name = match bincand.as_ref().unwrap().iter().find(|e| e.0 == lk) {
                                Some(e) => e.1.clone(),
                                None => format!("BinData/BIN{:04X}.{}", bid, ext),
                            };
                        }
                        d.bins.push(Some(name));
                    }
                }
                _ => {}
            }
        }
        Ok(d)
    }

    fn char_style(&mut self, cid: Option<u32>) -> NId {
        let kk = k();
        let c = cid.and_then(|c| self.d.chars.get(c as usize)).cloned();
        let (size, bold, italic, font, color) = match &c {
            Some(c) => (c.size, c.bold, c.italic, if (c.face as usize) < self.d.faces.len() { self.d.faces[c.face as usize].clone() } else { String::new() }, c.color.clone()),
            None => (10.0, false, false, String::new(), "#000000".to_string()),
        };
        self.ir.new_node(vec![(kk.size, Val::Float(size)), (kk.bold, Val::Bool(bold)), (kk.italic, Val::Bool(italic)), (kk.font, vstr(&font)), (kk.color, vstr(&color))])
    }

    fn auto_number(&mut self, num_idx: i64, level: i64) -> R<String> {
        if !(0 <= num_idx && (num_idx as usize) < self.d.numberings.len()) {
            return Ok(String::new());
        }
        let key = num_idx.to_string();
        let level = level.clamp(1, 7);
        let cnt = *{
            let c = self.ctx.counter(&key);
            c[level as usize] += 1;
            for kx in (level as usize + 1)..11 {
                c[kx] = 0;
            }
            c
        };
        let nb = &self.d.numberings[num_idx as usize];
        let get = |lv: i64| nb.levels.iter().find(|e| e.0 == lv);
        let text = match get(level) {
            Some(e) => e.2.clone(),
            None => format!("^{}.", level),
        };
        let cs: Vec<char> = text.chars().collect();
        let mut out = String::new();
        let mut i = 0;
        while i < cs.len() {
            if cs[i] == '^' {
                let mut j = i + 1;
                while j < cs.len() && (cs[j].is_ascii_digit() || (!cs[j].is_ascii() && crate::unitab::is_nd(cs[j]))) {
                    j += 1;
                }
                if j > i + 1 {
                    let ds: String = cs[i + 1..j].iter().collect();
                    if !ds.is_ascii() {
                        bail!("non-ascii digit in numbering");
                    }
                    let kn: usize = ds.parse().map_err(|_| crate::util::Bail("int".into()))?;
                    if kn > 10 {
                        bail!("numbering level > 10");
                    }
                    let (f, st) = match get(kn as i64) {
                        Some(e) => (e.1.clone(), e.3),
                        None => ("DIGIT".to_string(), 1),
                    };
                    out.push_str(&numfmt(cnt[kn].max(1) + (st - 1), &f)?);
                    i = j;
                    continue;
                }
            }
            out.push(cs[i]);
            i += 1;
        }
        Ok(out)
    }

    fn para_info(&self, ph: usize) -> R<(Option<ParaI>, String, Option<i64>, Option<(i64, bool, i64, &'static str)>)> {
        let sec = self.sec.clone();
        let d = sec.data(ph);
        let pidx = if d.len() >= 10 { u16at(d, 8)? as usize } else { 0 };
        let sidx = if d.len() > 10 { d[10] as usize } else { 0 };
        let pp = self.d.paras.get(pidx).cloned();
        let (sname, seng) = match self.d.styles.get(sidx) {
            Some(s) => (s.name.clone(), s.eng.clone()),
            None => (String::new(), String::new()),
        };
        let re = rx("^(?:heading|제목)\\s*(\\d+)$", 2);
        let mh = match rmatch(&re, &sname, Mode::Match)? {
            Some(m) => Some(m),
            None => rmatch(&re, &seng, Mode::Match)?,
        };
        let head = pp.as_ref().map(|p| p.head).unwrap_or("NONE");
        let mut outline = None;
        let mut lst = None;
        if head == "OUTLINE" {
            outline = Some(pp.as_ref().map(|p| p.head_level).unwrap_or(0) + 1);
        } else if let Some(m) = mh {
            outline = Some(int_ascii(&m.group(1).unwrap())?);
        } else if head == "NUMBER" || head == "BULLET" {
            let p = pp.as_ref().unwrap();
            lst = Some((p.head_level, head == "NUMBER", p.head_id, head));
        }
        Ok((pp, sname, outline, lst))
    }

    fn para(&mut self, ph: usize, in_cell: bool) -> R<Vec<NId>> {
        let kk = k();
        let sec = self.sec.clone();
        let (pp, st_name, outline, lst) = self.para_info(ph)?;
        let text_rec = sec.first(ph, T_PARA_TEXT);
        let char_rec = sec.first(ph, T_PARA_CHAR);
        let ctrls: Vec<usize> = sec.recs[ph].kids.iter().copied().filter(|&x| sec.recs[x].tag == T_CTRL_HEADER).collect();
        let mut runs: Vec<(u32, u32)> = vec![];
        if let Some(cr) = char_rec {
            let cd = sec.data(cr);
            let mut j = 0;
            while j + 8 <= cd.len() {
                runs.push((u32at(cd, j)?, u32at(cd, j + 4)?));
                j += 8;
            }
        }
        let mut ps = PS::default();
        let mut sizes: Vec<(Option<u32>, i64)> = vec![];
        let mut links: Vec<(String, String)> = vec![];
        let mut rsegs: Vec<(String, Option<f64>, Option<bool>)> = vec![];
        let mut rcid: Vec<Option<u32>> = vec![];
        let mut ci = 0usize;
        if let Some(tr) = text_rec {
            let w = sec.data(tr);
            let n = w.len() / 2;
            let wc = |i: usize| u16::from_le_bytes([w[2 * i], w[2 * i + 1]]);
            let mut i = 0usize;
            let mut ri = 0usize;
            let mut cur: Option<u32> = runs.first().map(|r| r.1);
            while i < n {
                while ri + 1 < runs.len() && (runs[ri + 1].0 as usize) <= i {
                    ri += 1;
                    cur = Some(runs[ri].1);
                }
                let c = wc(i);
                if c >= 32 {
                    let mut j = i;
                    while j < n && wc(j) >= 32 && !(ri + 1 < runs.len() && (runs[ri + 1].0 as usize) <= j) {
                        j += 1;
                    }
                    let sx = dec16(&w[2 * i..2 * j]);
                    let cc = cur.and_then(|c| self.d.chars.get(c as usize));
                    let hide = match cc {
                        Some(c) => (c.color == "#FFFFFF" || c.color == "#FEFEFE") && !*self.ctx.fill_stack.last().unwrap() && !c.ground && !pp.as_ref().map_or(false, |p| p.ground) && !pystrip(&sx).is_empty(),
                        None => false,
                    };
                    if hide {
                        i = j;
                        continue;
                    }
                    let mut sx = sx;
                    if cc.map(|c| c.sup).unwrap_or(false) && risch(&rx("\\s*\\d{1,3}\\)?\\s*", 0), &sx, Mode::Full)? && self.hf.pseudofn {
                        sx = sup_wrap(&sx);
                    }
                    ps.push(&sx);
                    rsegs.push((sx.clone(), cc.map(|c| c.size), cc.map(|c| c.bold)));
                    rcid.push(cur);
                    let add = nchars(pystrip(&sx)) as i64;
                    match sizes.iter_mut().find(|e| e.0 == cur) {
                        Some(e) => e.1 += add,
                        None => sizes.push((cur, add)),
                    }
                    i = j;
                    continue;
                }
                if is_inline(c) || is_extended(c) {
                    if c == 9 {
                        ps.push("\t");
                    } else if c == 4 {
                        if let Some((ftype, url, st0)) = ps.fstack.pop() {
                            if ftype == "%hlk" && !url.is_empty() {
                                let lt: String = ps.buf.chars().skip(st0).collect();
                                let lt = pystrip(&lt).to_string();
                                if !lt.is_empty() {
                                    links.push((lt, url));
                                }
                            }
                        }
                    } else if is_extended(c) && ci < ctrls.len() {
                        self.control(ctrls[ci], &mut ps)?;
                        ci += 1;
                    }
                    i += 8;
                    continue;
                }
                match c {
                    10 => ps.push("\n"),
                    13 => {}
                    24 => ps.push("-"),
                    30 | 31 => ps.push(" "),
                    _ => {}
                }
                i += 1;
            }
        }
        while ci < ctrls.len() {
            self.control(ctrls[ci], &mut ps)?;
            ci += 1;
        }
        let mut text = std::mem::take(&mut ps.buf);
        {
            let objs: Vec<(Option<NId>, usize)> = ps.pending.iter().map(|p| (Some(p.blk), p.pos)).collect();
            let gone = look::words_in_line(self.ir, &mut text, &objs)?;
            if !gone.is_empty() {
                let mut i = 0;
                ps.pending.retain(|_| {
                    i += 1;
                    !gone.contains(&(i - 1))
                });
            }
        }
        let main = {
            let texts: Vec<&str> = rsegs.iter().map(|r| r.0.as_str()).collect();
            let looks: Vec<(Option<f64>, bool)> = rsegs.iter().map(|r| (r.1, r.2.unwrap_or(false))).collect();
            look::of_runs(&texts, &looks, &rcid, self.hf.hwpmainlook, self.hf.notelook)?
        };
        let style = self.char_style(match main {
            Some(i) => rcid[i],
            None => runs.first().map(|r| r.1),
        });
        look::weight(self.ir, style, self.hf.heavyface)?;
        let mut prefix = String::new();
        let head_is_outline = pp.as_ref().map(|p| p.head == "OUTLINE").unwrap_or(false);
        if outline.is_some() && head_is_outline {
            let hid = pp.as_ref().map(|p| p.head_id).unwrap_or(0);
            let nid = if hid != 0 { hid - 1 } else { 0 };
            prefix = self.auto_number(nid, outline.unwrap())?;
        } else if let Some((lvl, _ordered, hid, kind)) = lst {
            if kind == "BULLET" {
                let bi = (if hid != 0 { hid } else { 1 }) - 1;
                prefix = if 0 <= bi && (bi as usize) < self.d.bullets.len() { self.d.bullets[bi as usize].clone() } else { "•".to_string() };
            } else {
                prefix = self.auto_number((if hid != 0 { hid } else { 1 }) - 1, lvl + 1)?;
            }
        }
        let body = strip_crlf(&text);
        let mut blk: Option<NId> = None;
        let body_s = pystrip(body);
        if !body_s.is_empty() || !pystrip(&prefix).is_empty() {
            let full = if !pystrip(&prefix).is_empty() && !body_s.is_empty() { format!("{} {}", prefix, crate::util::lstrip(body)) } else { format!("{}{}", prefix, body) };
            let rseg_vals: Vec<Val> = rsegs
                .iter()
                .map(|(t, sz, bd)| {
                    Val::Tuple(Rc::new(vec![
                        vstr(t),
                        match sz {
                            Some(x) => Val::Float(*x),
                            None => Val::None,
                        },
                        match bd {
                            Some(x) => Val::Bool(*x),
                            None => Val::None,
                        },
                    ]))
                })
                .collect();
            let rl = self.ir.new_list(rseg_vals);
            let (left, right, indent, align) = match &pp {
                Some(p) => (p.left, p.right, p.indent, p.align),
                None => (0, 0, 0, ""),
            };
            let ids: Vec<Val> = rcid.iter().map(|c| c.map_or(Val::None, |c| Val::Int(c as i64))).collect();
            let idl = self.ir.new_list(ids);
            let pinfo = self.ir.new_node(vec![
                (kk.left, Val::Int(left)),
                (sym("right"), Val::Int(right)),
                (kk.indent, Val::Int(indent)),
                (kk.align, vstr(align)),
                (kk.style_name, vstr(&st_name)),
                (kk.outline_style, match outline {
                    Some(o) => Val::Int(o),
                    None => Val::None,
                }),
                (kk.nchars, Val::Int(nchars(body_s) as i64)),
                (kk.rsegs, Val::List(rl)),
                (sym("rcid"), Val::List(idl)),
            ]);
            let links_v = if links.is_empty() {
                Val::None
            } else {
                let l: Vec<Val> = links.iter().map(|(a, b)| Val::Tuple(Rc::new(vec![vstr(a), vstr(b)]))).collect();
                Val::List(self.ir.new_list(l))
            };
            let b = self.ir.new_node(vec![
                (kk.t, s("p")),
                (kk.text, vstr(&clean(&full))),
                (kk.style, Val::Node(style)),
                (kk.role, s("paragraph")),
                (kk.links, links_v),
                (kk.pinfo, Val::Node(pinfo)),
            ]);
            if let Some(o) = outline {
                self.ir.set(b, kk.outline, if o <= 7 { Val::Int(o.min(6)) } else { Val::None });
                if o <= 7 {
                    self.ir.set(b, sym("_authlv"), Val::Int(o.min(6)));
                }
            }
            if let Some((lvl, ordered, _, _)) = lst {
                let ln = self.ir.new_node(vec![(kk.level, Val::Int(lvl)), (kk.ordered, Val::Bool(ordered)), (kk.marker, vstr(&prefix)), (kk.explicit, Val::Bool(true))]);
                self.ir.set(b, kk.list, Val::Node(ln));
            }
            if in_cell {
                self.ir.set(b, kk.in_cell, Val::Bool(true));
            }
            blk = Some(b);
        }
        let mut lh = 0i64;
        if let Some(lr) = sec.first(ph, T_PARA_LINE) {
            let ld = sec.data(lr);
            if ld.len() >= 12 {
                lh = i32at(ld, 8)? as i64;
            }
        }
        let floatbelow = self.hf.floatbelow;
        let below = |pe: &Pend| -> bool {
            match pe.vo {
                None => false,
                Some(vo) => {
                    if blk.is_none() || vo == 0 {
                        return false;
                    }
                    floatbelow && vo >= lh.max(1000)
                }
            }
        };
        let mut pending = std::mem::take(&mut ps.pending);
        if self.hf.hwfloatsort {
            pending = float_sorted(pending);
        }
        let before: Vec<NId> = pending.iter().filter(|pe| pe.pos == 0 && !below(pe)).map(|pe| pe.blk).collect();
        let after: Vec<NId> = pending.iter().filter(|pe| pe.pos > 0 || (pe.pos == 0 && below(pe))).map(|pe| pe.blk).collect();
        let mut res = std::mem::take(&mut ps.out);
        res.extend(before);
        if let Some(b) = blk {
            res.push(b);
        }
        res.extend(after);
        Ok(res)
    }

    fn list_paras(&mut self, rec: usize) -> R<Vec<NId>> {
        let sec = self.sec.clone();
        let mut out = vec![];
        for &kx in &sec.recs[rec].kids {
            if sec.recs[kx].tag == T_PARA_HEADER {
                let v = self.para(kx, true)?;
                out.extend(v);
            }
        }
        if !self.ctx.notes.is_empty() {
            let n = std::mem::take(&mut self.ctx.notes);
            out.extend(n);
        }
        Ok(out)
    }
    fn text_of(&self, blocks: &[NId]) -> R<String> {
        text_of(self.ir, blocks)
    }

    fn control(&mut self, ch: usize, ps: &mut PS) -> R<()> {
        let kk = k();
        let sec = self.sec.clone();
        let d = sec.data(ch);
        if d.len() < 4 {
            return Ok(());
        }
        let cid = &d[0..4];
        let cid: [u8; 4] = [d[3], d[2], d[1], d[0]];
        let cid_s = &cid[..];
        let pos = ps.n;
        if cid_s == b"secd" {
            for &kx in &sec.recs[ch].kids {
                if sec.recs[kx].tag == T_PAGE_DEF {
                    let kd = sec.data(kx);
                    if kd.len() >= 8 && self.page_wh.is_none() {
                        let (w, h) = (u32at(kd, 0)? as f64, u32at(kd, 4)? as f64);
                        let land = if kd.len() >= 40 { u32at(kd, 36)? & 1 } else { 0 };
                        let (a, b) = if land != 0 { (h, w) } else { (w, h) };
                        self.page_wh = Some((a / 100.0, b / 100.0));
                    }
                }
            }
            return Ok(());
        }
        if cid_s == b"head" || cid_s == b"foot" {
            let save = std::mem::take(&mut self.ctx.notes);
            let lp = self.list_paras(ch)?;
            let txt = self.text_of(&lp)?;
            self.ctx.notes = save;
            let role = if cid_s == b"head" { "header" } else { "footer" };
            if !pystrip(&txt).is_empty() && !self.ctx.chrome_seen.iter().any(|e| e.0 == role && e.1 == txt) {
                self.ctx.chrome_seen.push((role.to_string(), txt.clone()));
                let st = self.ir.new_node(vec![]);
                let b = self.ir.new_node(vec![(kk.t, s("p")), (kk.text, vstr(&txt)), (kk.role, s(role)), (kk.style, Val::Node(st)), (kk.page, Val::Int(self.ctx.page))]);
                ps.out.push(b);
            }
            return Ok(());
        }
        if cid_s == b"fn  " || cid_s == b"en  " {
            let is_fn = cid_s == b"fn  ";
            let mark = if is_fn {
                self.ctx.fn_no += 1;
                format!("[^{}]", self.ctx.fn_no)
            } else {
                self.ctx.en_no += 1;
                format!("[^e{}]", self.ctx.en_no)
            };
            ps.push(&mark);
            let save = std::mem::take(&mut self.ctx.notes);
            let lp = self.list_paras(ch)?;
            let txt = self.text_of(&lp)?;
            let txt = pystrip(&txt).to_string();
            self.ctx.notes = save;
            let st = self.ir.new_node(vec![]);
            let nb = self.ir.new_node(vec![
                (kk.t, s("p")),
                (kk.text, vstr(&format!("{}: {}", mark, txt))),
                (kk.role, s(if is_fn { "footnote" } else { "endnote" })),
                (kk.style, Val::Node(st)),
            ]);
            if is_fn {
                self.ctx.notes.push(nb);
            } else {
                self.ctx.endnotes.push(nb);
            }
            return Ok(());
        }
        if cid_s == b"tcmt" {
            let lp = self.list_paras(ch)?;
            let txt = self.text_of(&lp)?;
            let txt = pystrip(&txt).to_string();
            if !txt.is_empty() {
                let c = self.ir.new_node(vec![(kk.author, s("")), (kk.text, vstr(&txt)), (kk.page, Val::Int(self.ctx.page)), (kk.hidden, Val::Bool(true))]);
                self.comments.push(c);
                let st = self.ir.new_node(vec![]);
                let b = self.ir.new_node(vec![(kk.t, s("p")), (kk.text, vstr(&txt)), (kk.role, s("comment")), (kk.style, Val::Node(st))]);
                ps.out.push(b);
            }
            return Ok(());
        }
        if cid_s[0] == b'%' {
            let mut url = String::new();
            if cid_s == b"%hlk" {
                let (cmd, _) = hwpstr(d, 9);
                let first = cmd.split(';').next().unwrap_or("");
                url = pystrip(&first.replace("\\:", ":")).to_string();
            }
            ps.fstack.push((String::from_utf8_lossy(cid_s).to_string(), url, pos));
            return Ok(());
        }
        if cid_s == b"tbl " {
            if let Some(t) = self.table(ch)? {
                ps.pending.push(Pend { pos, blk: t, vo: Some(float_vo(d)?), geo: None });
            }
            return Ok(());
        }
        if cid_s == b"eqed" {
            for &kx in &sec.recs[ch].kids {
                if sec.recs[kx].tag == T_EQEDIT && sec.data(kx).len() >= 6 {
                    let (script, _) = hwpstr(sec.data(kx), 4);
                    if !pystrip(&script).is_empty() {
                        let latex = hwp_eqn_to_latex(&script)?;
                        let inline = if d.len() >= 8 { u32at(d, 4)? & 1 != 0 } else { false };
                        if inline {
                            ps.push(&format!(" ${}$ ", latex));
                        } else {
                            let b = self.ir.new_node(vec![(kk.t, s("eq")), (kk.latex, vstr(&latex)), (kk.script, vstr(&script)), (kk.display, Val::Bool(true))]);
                            ps.pending.push(Pend { pos, blk: b, vo: None, geo: None });
                        }
                    }
                }
            }
            return Ok(());
        }
        if cid_s == b"gso " {
            let b = self.gso(ch, d)?;
            if let Some(b) = b {
                if self.ir.gtruthy(b, sym_tiny()) {
                    return Ok(());
                }
                let kk = k();
                let inl = matches!(self.ir.get(b, kk.t), Some(Val::Str(t)) if &**t == "box") && d.len() >= 24 && u32at(d, 4)? & 1 != 0 && u32at(d, 20)? <= 2400;
                self.ir.set(b, sym("_inline"), Val::Bool(inl));
                ps.pending.push(Pend { pos, blk: b, vo: Some(float_vo(d)?), geo: Some(abs_geo(d)?) });
            } else if pystrip(&ps.buf).is_empty() && d.len() >= 24 {
                let props = u32at(d, 4)?;
                let (w, h) = (u32at(d, 16)?, u32at(d, 20)?);
                if props & 1 != 0 && 0 < w && w <= 2400 && 0 < h && h <= 2400 {
                    let mut tags: Vec<u32> = vec![];
                    if let Some(sc) = sec.first(ch, T_SHAPE_COMP) {
                        let mut stack = vec![sc];
                        while let Some(x) = stack.pop() {
                            tags.push(sec.recs[x].tag);
                            stack.extend(sec.recs[x].kids.iter().copied());
                        }
                    }
                    let g = if tags.contains(&T_SC_ELLIPSE) {
                        "○"
                    } else if tags.contains(&T_SC_RECT) || tags.contains(&T_SC_POLYGON) {
                        "□"
                    } else {
                        "•"
                    };
                    ps.push(&format!("{} ", g));
                }
            }
            return Ok(());
        }
        if cid_s == b"tdut" || cid_s == b"tcps" {
            let (sx, _) = hwpstr(d, 4);
            ps.push(&sx);
            return Ok(());
        }
        Ok(())
    }

    fn desc(&self, d: &[u8]) -> String {
        if d.len() < 46 {
            return String::new();
        }
        let (sx, _) = hwpstr(d, 44);
        pystrip(&sx).to_string()
    }

    fn table(&mut self, ch: usize) -> R<Option<NId>> {
        let kk = k();
        let sec = self.sec.clone();
        let trec = match sec.first(ch, T_TABLE) {
            Some(t) => t,
            None => return Ok(None),
        };
        let td = sec.data(trec);
        let tpad = if td.len() >= 14 { (u16at(td, 10)? as i64, u16at(td, 12)? as i64) } else { (0, 0) };
        let (_nrows, mut ncols) = if td.len() >= 8 { (u16at(td, 4)? as i64, u16at(td, 6)? as i64) } else { (0, 0) };
        let mut cells: Vec<NId> = vec![];
        let mut cur: Option<(bool, Option<NId>)> = None;
        let mut cur_filled = false;
        let mut cap_paras: Vec<NId> = vec![];
        let mut capdata: &[u8] = &[];
        let mut seen_table = false;
        for &kx in &sec.recs[ch].kids {
            let tag = sec.recs[kx].tag;
            if tag == T_TABLE {
                seen_table = true;
                continue;
            }
            if tag == T_LIST_HEADER {
                if !seen_table {
                    cur = Some((true, None));
                    capdata = sec.data(kx);
                    continue;
                }
                let dd = sec.data(kx);
                let (c, r, cs, rs, cw);
                if dd.len() >= 16 {
                    c = u16at(dd, 8)? as i64;
                    r = u16at(dd, 10)? as i64;
                    cs = u16at(dd, 12)? as i64;
                    rs = u16at(dd, 14)? as i64;
                    cw = if dd.len() >= 20 { Val::Int(u32at(dd, 16)? as i64) } else { Val::None };
                } else {
                    cw = Val::None;
                    c = 0;
                    r = 0;
                    cs = 1;
                    rs = 1;
                }
                let bfi = if dd.len() >= 34 { u16at(dd, 32)? as usize } else { 0 };
                if cur.is_some() && cur_filled {
                    self.ctx.fill_stack.pop();
                }
                let filled = bfi >= 1 && bfi <= self.d.fills.len() && self.d.fills[bfi - 1];
                let pad = if dd.len() >= 28 && u32at(dd, 4)? >> 16 & 1 != 0 { (u16at(dd, 24)? as i64, u16at(dd, 26)? as i64) } else { tpad };
                let tint = if bfi >= 1 && bfi <= self.d.tints.len() { self.d.tints[bfi - 1].clone() } else { Val::None };
                let base = *self.ctx.fill_stack.last().unwrap();
                self.ctx.fill_stack.push(filled || base);
                let bv = if bfi >= 1 && bfi <= self.d.borders.len() {
                    let b = self.d.borders[bfi - 1];
                    Val::Tuple(Rc::new(b.iter().map(|x| Val::Bool(*x)).collect()))
                } else {
                    Val::None
                };
                let title = dd.len() >= 8 && (u32::from_le_bytes([dd[4], dd[5], dd[6], dd[7]]) >> 18) & 1 == 1;
                let kids = self.ir.new_list(vec![]);
                let cn = self.ir.new_node(vec![
                    (kk.r, Val::Int(r)),
                    (kk.c, Val::Int(c)),
                    (kk.rs, Val::Int(rs.max(1))),
                    (kk.cs, Val::Int(cs.max(1))),
                    (kk.header, Val::Bool(title)),
                    (kk.kids, Val::List(kids)),
                    (kk.filled, Val::Bool(filled)),
                    (kk.w, cw),
                    (sym("pad"), Val::Tuple(Rc::new(vec![Val::Int(pad.0), Val::Int(pad.1)]))),
                    (kk.bv, bv),
                    (sym("tint"), tint),
                ]);
                cur = Some((false, Some(cn)));
                cur_filled = true;
                cells.push(cn);
                continue;
            }
            if tag == T_PARA_HEADER {
                if let Some((is_cap, cn)) = cur {
                    let v = self.para(kx, true)?;
                    if is_cap {
                        cap_paras.extend(v);
                    } else {
                        let kl = self.ir.req_list(cn.unwrap(), kk.kids)?;
                        self.ir.list_extend(kl, v.into_iter().map(Val::Node).collect());
                    }
                }
            }
        }
        if cur.is_some() && cur_filled {
            self.ctx.fill_stack.pop();
        }
        if cells.is_empty() {
            return Ok(None);
        }
        let mut rowkeys: Vec<i64> = vec![];
        for &c in &cells {
            let r = self.ir.req_int(c, kk.r)?;
            if !rowkeys.contains(&r) {
                rowkeys.push(r);
            }
        }
        rowkeys.sort();
        let mut grid: Vec<Vec<NId>> = vec![];
        for (i, &r) in rowkeys.iter().enumerate() {
            let mut row: Vec<NId> = vec![];
            for &c in &cells {
                if self.ir.req_int(c, kk.r)? == r {
                    row.push(c);
                }
            }
            row.sort_by_key(|&c| self.ir.req_int(c, kk.c).unwrap_or(0));
            grid.push(row);
            let _ = i;
        }
        for (i, row) in grid.iter().enumerate() {
            for &c in row {
                self.ir.set(c, kk.r, Val::Int(i as i64));
            }
        }
        if ncols == 0 {
            let mut m = 0;
            for &c in &cells {
                m = m.max(self.ir.req_int(c, kk.c)? + self.ir.req_int(c, kk.cs)?);
            }
            ncols = m;
        }
        let n0 = ncols;
        if self.hf.hwpslv26 {
            ncols = drop_slivers_w(self.ir, &grid, ncols, false)?;
        }
        cellgap::share_edges(self.ir, &grid)?;
        {
            let chars = &self.d.chars;
            let shape = |v: &Val| -> (Option<i64>, Option<i64>) {
                match v {
                    Val::Int(i) if *i >= 0 => chars.get(*i as usize).map_or((None, None), |c| (Some(c.ratio), Some(c.spc))),
                    _ => (None, None),
                }
            };
            cellgap::mark(self.ir, &grid, &shape, 0.5)?;
        }
        let rows_l: Vec<Val> = grid
            .iter()
            .map(|row| Val::List(self.ir.new_list(row.iter().map(|c| Val::Node(*c)).collect())))
            .collect();
        let rl = self.ir.new_list(rows_l);
        let t = self.ir.new_node(vec![(kk.t, s("table")), (kk.rows, Val::List(rl)), (kk.ncols, Val::Int(ncols)), (kk.kind, s("native"))]);
        if self.hf.hwpslv26 && self.hf.hwpslv26n && ncols != n0 {
            self.ir.set(t, kk.slv, Val::Bool(true));
        }
        let cap = self.text_of(&cap_paras)?;
        let cap = pystrip(&cap).to_string();
        if !cap.is_empty() {
            let mut side = "BOTTOM";
            if self.hf.hwpcapside && capdata.len() >= 12 && u32at(capdata, 8)? & 3 == 2 {
                side = "TOP";
            }
            let cn = self.ir.new_node(vec![(kk.text, vstr(&cap)), (kk.side, s(side))]);
            self.ir.set(t, kk.caption, Val::Node(cn));
        }
        Ok(Some(t))
    }

    fn gso(&mut self, ch: usize, d: &[u8]) -> R<Option<NId>> {
        let kk = k();
        let sec = self.sec.clone();
        let desc = self.desc(d);
        let sc = sec.first(ch, T_SHAPE_COMP);
        let mut cap_paras: Vec<NId> = vec![];
        let mut cur_cap = false;
        for &kx in &sec.recs[ch].kids {
            let tag = sec.recs[kx].tag;
            if tag == T_LIST_HEADER {
                cur_cap = true;
            } else if tag == T_PARA_HEADER && cur_cap {
                let v = self.para(kx, true)?;
                cap_paras.extend(v);
            } else if tag == T_SHAPE_COMP {
                break;
            }
        }
        let b = match sc {
            Some(sc) => self.shape(sc, &desc)?,
            None => None,
        };
        let cap = self.text_of(&cap_paras)?;
        let cap = pystrip(&cap).to_string();
        if let Some(b) = b {
            if d.len() >= 24 && matches!(self.ir.get(b, kk.t), Some(Val::Str(t)) if &**t == "figure") {
                let (w, h) = (u32at(d, 16)? as i64, u32at(d, 20)? as i64);
                if h > 0 && w >= 10 * h {
                    self.ir.set(b, sym("_bar"), Val::Bool(true));
                }
            }
            if !cap.is_empty() {
                let cn = self.ir.new_node(vec![(kk.text, vstr(&cap)), (kk.side, s("BOTTOM"))]);
                self.ir.set(b, kk.caption, Val::Node(cn));
            } else {
                let is_img = matches!(self.ir.get(b, kk.t), Some(Val::Str(t)) if &**t == "figure") && matches!(self.ir.get(b, kk.kind), Some(Val::Str(t)) if &**t == "image");
                if is_img && !self.ir.gtruthy(b, kk.alt) && d.len() >= 24 {
                    let (w, h) = (u32at(d, 16)? as i64, u32at(d, 20)? as i64);
                    if self.hf.hwtinypichwp && (w <= 0 || h <= 0 || h <= 4000) {
                        self.ir.set(b, sym_tiny(), Val::Bool(true));
                    }
                }
            }
        }
        Ok(b)
    }

    fn shape(&mut self, sc: usize, desc: &str) -> R<Option<NId>> {
        let kk = k();
        let sec = self.sec.clone();
        let kinds: Vec<u32> = sec.recs[sc].kids.iter().map(|&x| sec.recs[x].tag).collect();
        if kinds.contains(&T_SC_PICTURE) {
            let pr = sec.first(sc, T_SC_PICTURE).unwrap();
            let pd = sec.data(pr);
            let mut src: Option<String> = None;
            if pd.len() >= 73 {
                let bid = u16at(pd, 71)? as usize;
                if 1 <= bid && bid <= self.d.bins.len() {
                    src = self.d.bins[bid - 1].clone();
                }
            }
            let alt = if boilerplate_alt(desc)? { "" } else { desc };
            let b = self.ir.new_node(vec![
                (kk.t, s("figure")),
                (kk.kind, s("image")),
                (kk.alt, vstr(alt)),
                (kk.src, match src {
                    Some(x) => vstr(&x),
                    None => Val::None,
                }),
            ]);
            return Ok(Some(b));
        }
        let mut grp = false;
        if !kinds.contains(&T_SC_CONTAINER) && kinds.contains(&T_SHAPE_COMP) && !kinds.iter().any(|t| matches!(*t, T_SC_PICTURE | T_SC_OLE | T_LIST_HEADER)) {
            grp = self.hf.hwpgrp;
        }
        if kinds.contains(&T_SC_CONTAINER) || grp {
            let mut kids: Vec<NId> = vec![];
            let parts: Vec<usize> = sec.recs[sc].kids.iter().copied().filter(|&x| sec.recs[x].tag == T_SHAPE_COMP).collect();
            let mut ground = *self.ctx.fill_stack.last().unwrap();
            for &kx in &parts {
                if ground {
                    break;
                }
                ground = shape_ground(sec.data(kx)) == Some(true) || sec.recs[kx].kids.iter().any(|&x| sec.recs[x].tag == T_SC_PICTURE);
            }
            self.ctx.fill_stack.push(ground);
            for &kx in &parts {
                if let Some(b) = self.shape(kx, "")? {
                    kids.push(b);
                }
            }
            self.ctx.fill_stack.pop();
            if grp {
                fn mark(ir: &mut Ir, bl: &[NId], kk: &Ks) -> R<()> {
                    for &x in bl {
                        match ir.get(x, kk.t) {
                            Some(Val::Str(t)) if &**t == "p" => {
                                ir.set(x, kk.cover, Val::Bool(true));
                                ir.set(x, kk.grp, Val::Bool(true));
                            }
                            Some(Val::Str(t)) if &**t == "box" => {
                                let kl = ir.req_list(x, kk.kids)?;
                                let ks: Vec<NId> = ir.nodes_of(kl)?;
                                mark(ir, &ks, kk)?;
                            }
                            _ => {}
                        }
                    }
                    Ok(())
                }
                if !(self.hf.grpstrip && strip_banner(self.ir, sec.data(sc), &mut kids, self.page_wh.map_or(0.0, |p| p.0))?) {
                    mark(self.ir, &kids, kk)?;
                }
            }
            if kids.is_empty() {
                return Ok(None);
            }
            let kl = self.ir.node_list(&kids);
            let b = self.ir.new_node(vec![(kk.t, s("box")), (kk.kids, Val::List(kl)), (kk.shape, s("container"))]);
            return Ok(Some(b));
        }
        if kinds.contains(&T_SC_OLE) {
            let b = self.ir.new_node(vec![(kk.t, s("figure")), (kk.kind, s("ole")), (kk.alt, vstr(if boilerplate_alt(desc)? { "" } else { desc })), (kk.src, Val::None)]);
            return Ok(Some(b));
        }
        let mut paras: Vec<NId> = vec![];
        let mut has_list = false;
        let ground = shape_ground(sec.data(sc)).unwrap_or(*self.ctx.fill_stack.last().unwrap());
        self.ctx.fill_stack.push(ground);
        for &kx in &sec.recs[sc].kids {
            let tag = sec.recs[kx].tag;
            if tag == T_LIST_HEADER {
                has_list = true;
            } else if tag == T_PARA_HEADER && has_list {
                let v = self.para(kx, true)?;
                paras.extend(v);
            }
        }
        self.ctx.fill_stack.pop();
        if !paras.is_empty() {
            let kl = self.ir.node_list(&paras);
            let b = self.ir.new_node(vec![(kk.t, s("box")), (kk.kids, Val::List(kl)), (kk.shape, s("textbox"))]);
            return Ok(Some(b));
        }
        if kinds.contains(&T_SC_TEXTART) {
            let ta = sec.first(sc, T_SC_TEXTART).unwrap();
            let (sx, _) = hwpstr(sec.data(ta), 0);
            if !pystrip(&sx).is_empty() {
                let st = self.ir.new_node(vec![]);
                let p = self.ir.new_node(vec![(kk.t, s("p")), (kk.text, vstr(pystrip(&sx))), (kk.role, s("paragraph")), (kk.style, Val::Node(st))]);
                let kl = self.ir.node_list(&[p]);
                let b = self.ir.new_node(vec![(kk.t, s("box")), (kk.kids, Val::List(kl))]);
                return Ok(Some(b));
            }
        }
        Ok(None)
    }

    fn top_para(&mut self, ph: usize, blocks: &mut Vec<NId>) -> R<()> {
        let kk = k();
        let sec = self.sec.clone();
        let d = sec.data(ph);
        let brk = if d.len() > 11 { d[11] } else { 0 };
        let pidx = if d.len() >= 10 { u16at(d, 8)? as usize } else { 0 };
        let pbb = self.d.paras.get(pidx).map(|p| p.page_break_before).unwrap_or(false);
        if (brk & 0x04 != 0 || brk & 0x01 != 0 || pbb) && !blocks.is_empty() {
            self.ctx.page += 1;
            self.ctx.last_vert = -1;
        }
        let mut segs: Vec<i64> = vec![];
        let mut tps: Vec<i64> = vec![];
        for &kx in &sec.recs[ph].kids {
            if sec.recs[kx].tag == T_PARA_LINE {
                self.laid_out = true;
                let kd = sec.data(kx);
                let mut j = 0;
                while j + 36 <= kd.len() {
                    tps.push(u32at(kd, j)? as i64);
                    segs.push(i32at(kd, j + 4)? as i64);
                    j += 36;
                }
            }
        }
        if !segs.is_empty() {
            if self.ctx.last_vert >= 0 && segs[0] < self.ctx.last_vert - 100 && !blocks.is_empty() {
                self.ctx.page += 1;
            }
            self.ctx.last_vert = segs[0];
        }
        let start = self.ctx.page;
        let mut out = self.para(ph, false)?;
        let mut prev: Option<i64> = None;
        let mut splits: Vec<i64> = vec![];
        for (v, tp) in segs.iter().zip(tps.iter()) {
            if let Some(p) = prev {
                if *v < p - 100 {
                    self.ctx.page += 1;
                    splits.push(*tp);
                }
            }
            prev = Some(*v);
        }
        if let Some(p) = prev {
            self.ctx.last_vert = p;
        }
        for &b in &out {
            self.ir.setdefault(b, kk.page, Val::Int(start));
        }
        if !splits.is_empty() {
            let nchars_v = if d.len() >= 4 { (u32at(d, 0)? & 0x7FFFFFFF) as i64 } else { tps.iter().max().copied().unwrap_or(0) + 1 };
            let mx = tps.iter().max().copied().unwrap() + 1;
            out = split_pages(self.ir, out, &splits, start, nchars_v.max(mx))?;
        }
        if out.is_empty() {
            gap_after(self.ir, blocks);
        }
        blocks.extend(out);
        if !self.ctx.notes.is_empty() {
            let notes = std::mem::take(&mut self.ctx.notes);
            for &n in &notes {
                self.ir.set(n, kk.page, Val::Int(self.ctx.page));
            }
            blocks.extend(notes);
        }
        Ok(())
    }
}

fn sym_tiny() -> crate::tir::sym::Sym {
    crate::tir::sym::sym("_tiny")
}

pub fn sup_wrap(sx: &str) -> String {
    let core = pystrip(sx);
    let lead: String = sx.chars().take_while(|c| crate::util::is_space(*c)).collect();
    let trail_n = sx.chars().rev().take_while(|c| crate::util::is_space(*c)).count();
    let trail: String = sx.chars().skip(sx.chars().count() - trail_n).collect();
    let suf = if core.ends_with(')') { ")" } else { "" };
    let mut r = String::new();
    r.push_str(&lead);
    r.push('\u{fff9}');
    r.push_str(core.trim_end_matches(')'));
    if !suf.is_empty() {
        r.push('\u{fffa}');
        r.push_str(suf);
    }
    r.push('\u{fffb}');
    r.push_str(&trail);
    r
}

fn inflate(raw: &[u8]) -> R<Vec<u8>> {
    match miniz_oxide::inflate::decompress_to_vec_with_limit(raw, 512 * 1024 * 1024) {
        Ok(v) => Ok(v),
        Err(_) => bail!("zlib"),
    }
}

pub fn read(ir: &mut Ir, path: &str, bytes: Option<Rc<Vec<u8>>>, hf: &Hf) -> R<Out> {
    let data = match bytes {
        Some(b) => b,
        None => match std::fs::read(path) {
            Ok(d) => Rc::new(d),
            Err(_) => bail!("io"),
        },
    };
    let mut cfb = Cfb::open(data)?;
    let fh = match cfb.read_path(&["FileHeader"])? {
        Some(f) => f,
        None => bail!("no FileHeader"),
    };
    if !fh.starts_with(b"HWP Document File") || fh.len() < 40 {
        bail!("not hwp");
    }
    let props = u32at(&fh, 36)?;
    let compressed = props & 1 != 0;
    if props & 2 != 0 {
        bail!("password hwp");
    }
    let distribution = props & 4 != 0;
    if cfb.find(&["\u{5}SummaryInformation"]).is_some() || cfb.find(&["\u{5}DocumentSummaryInformation"]).is_some() {
        bail!("ole summary information");
    }
    let d = Hwp5::docinfo(&mut cfb, compressed, hf)?;
    let mut names: Vec<(i64, String)> = vec![];
    for e in cfb.listdir() {
        if e.len() == 2 && e[0] == (if distribution { "ViewText" } else { "BodyText" }) && e[1].starts_with("Section") {
            let digits: Vec<&str> = e[1].split(|c: char| !c.is_ascii_digit()).filter(|x| !x.is_empty()).collect();
            let last = match digits.last() {
                Some(x) => x,
                None => bail!("section name without digits"),
            };
            if last.len() > 15 {
                bail!("section number");
            }
            names.push((last.parse().unwrap(), e[1].clone()));
        }
    }
    names.sort_by_key(|e| e.0);
    let mut rd = Hwp5 { ir, ctx: Ctx::new(), d, hf: hf.clone(), sec: Rc::new(Sec { buf: vec![], recs: vec![] }), comments: vec![], page_wh: None, laid_out: false };
    let mut blocks: Vec<NId> = vec![];
    for (si, (_, nm)) in names.iter().enumerate() {
        let raw = match cfb.read_path(&[if distribution { "ViewText" } else { "BodyText" }, nm])? {
            Some(r) => r,
            None => bail!("section gone"),
        };
        let raw = if distribution { decrypt_view_text(&raw)? } else { raw };
        let buf = if compressed { inflate(&raw)? } else { raw };
        rd.sec = Rc::new(records(buf));
        if si > 0 {
            rd.ctx.page += 1;
            rd.ctx.last_vert = -1;
        }
        let sec = rd.sec.clone();
        for &r in &sec.recs[0].kids {
            if sec.recs[r].tag == T_PARA_HEADER {
                rd.top_para(r, &mut blocks)?;
            }
        }
    }
    if !rd.ctx.endnotes.is_empty() {
        let e = std::mem::take(&mut rd.ctx.endnotes);
        blocks.extend(e);
    }
    if !rd.laid_out {
        let kk = k();
        for &b in &blocks {
            if matches!(rd.ir.get(b, kk.role), Some(Val::Str(r)) if &**r == "header" || &**r == "footer") {
                rd.ir.set(b, sym("_nolayout"), Val::Bool(true));
            }
        }
    }
    let mut warnings: Vec<String> = vec![];
    if distribution {
        warnings.push("distribution document (ViewText decrypted)".to_string());
    }
    Ok(Out { blocks, n_pages: rd.ctx.page, page_wh: rd.page_wh, comments: rd.comments, warnings })
}

fn decrypt_view_text(raw: &[u8]) -> R<Vec<u8>> {
    let h = u32at(raw, 0)?;
    let mut size = ((h >> 20) & 0xFFF) as usize;
    let mut off = 4usize;
    if size == 0xFFF {
        size = u32at(raw, 4)? as usize;
        off = 8;
    }
    if raw.len() < off + 256 {
        bail!("distribution record short");
    }
    let mut data: Vec<u8> = raw[off..off + 256].to_vec();
    let seed = u32at(&data, 0)?;
    let mut s = seed;
    let mut rnd = || {
        s = s.wrapping_mul(214013).wrapping_add(2531011);
        (s >> 16) & 0x7FFF
    };
    let mut i = 0usize;
    while i < 256 {
        let val = (rnd() & 0xFF) as u8;
        let cnt = (rnd() & 0x0F) + 1;
        for _ in 0..cnt {
            if i >= 256 {
                break;
            }
            if i >= 4 {
                data[i] ^= val;
            }
            i += 1;
        }
    }
    let kk = 4 + (seed & 0x0F) as usize;
    let key = &data[kk..kk + 16];
    let body = &raw[(off + size).min(raw.len())..];
    let body = &body[..body.len() - body.len() % 16];
    Ok(super::aes::decrypt_ecb(key, body))
}

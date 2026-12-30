// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use std::fmt::Write as _;
use super::model::*;
use crate::docbuild::{er, Er, R};
use std::collections::HashMap;

pub fn is_bad(c: char) -> bool {
    matches!(c as u32, 0..=8 | 0xb | 0xc | 0xe..=0x1f | 0xfffe | 0xffff | 0xd800..=0xdfff)
}
pub fn esc_into(s: &str, attr: bool, o: &mut String) {
    if s.bytes().all(|b| b >= 0x20 && b != 0xef && !matches!(b, b'&' | b'<' | b'>') && (!attr || b != b'"')) {
        o.push_str(s);
        return;
    }
    for c in s.chars() {
        if is_bad(c) {
            continue;
        }
        match c {
            '&' => o.push_str("&amp;"),
            '<' => o.push_str("&lt;"),
            '>' => o.push_str("&gt;"),
            '"' if attr => o.push_str("&quot;"),
            '\n' if attr => o.push_str("&#10;"),
            '\r' if attr => o.push_str("&#13;"),
            '\t' if attr => o.push_str("&#9;"),
            _ => o.push(c),
        }
    }
}
pub fn esc(s: &str, attr: bool) -> String {
    let mut o = String::with_capacity(s.len() + 8);
    esc_into(s, attr, &mut o);
    o
}
fn run_text(seg: &[char], symbol: bool, rpr: &str, out: &mut String) {
    let mut open = false;
    for &c in seg {
        if c == '\u{b}' || c == '\t' {
            if open { out.push_str("</a:t></a:r>"); open = false; }
            if c == '\u{b}' {
                out.push_str("<a:br/>");
            } else {
                out.push_str("<a:r>");
                out.push_str(rpr);
                out.push_str("<a:t>\t</a:t></a:r>");
            }
            continue;
        }
        if !open {
            out.push_str("<a:r>");
            out.push_str(rpr);
            out.push_str("<a:t>");
            open = true;
        }
        match c {
            c if symbol && (0x20..0x100).contains(&(c as u32)) => out.push(char::from_u32(0xF000 + c as u32).unwrap()),
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            c if is_bad(c) => (),
            c => out.push(c),
        }
    }
    if open { out.push_str("</a:t></a:r>"); }
}

pub struct Styles<'a> {
    pub sty: HashMap<u16, Levels>,
    pub env: &'a HashMap<u16, Levels>,
}
impl<'a> Styles<'a> {
    pub fn new(d: &[u8], env: &'a HashMap<u16, Levels>, master: &Rec) -> R<Styles<'a>> {
        let mut sty = HashMap::new();
        for k in master.children(d)? {
            if k.ty == 4003 {
                sty.insert(k.inst, parse_master_style(d, &k)?);
            }
        }
        Ok(Styles { sty, env })
    }
    fn cum(&self, tt: u16, lvl: u32) -> (Pf, Cf) {
        let mut pf = Pf::default();
        let mut cf = Cf::default();
        let mut lv: Option<&Levels> = None;
        if tt == 4 {
            if let Some(e) = self.env.get(&4) {
                if !e.is_empty() {
                    lv = Some(e);
                }
            }
        }
        if lv.is_none() {
            lv = self.sty.get(&tt);
        }
        let lv = match lv {
            Some(l) => l,
            None => return (pf, cf),
        };
        if lv.is_empty() {
            return (pf, cf);
        }
        let top = (lvl as usize).min(lv.len() - 1);
        for i in 0..=top {
            merge_pf(&mut pf, &lv[i].0);
            merge_cf(&mut cf, &lv[i].1);
        }
        (pf, cf)
    }
    pub fn level(&self, ttype: u32, lvl: u32) -> (Pf, Cf) {
        let mut tt: u16 = if matches!(ttype, 0 | 1 | 2 | 4 | 5 | 6 | 7 | 8) { ttype as u16 } else { 4 };
        let (mut pf, mut cf) = (Pf::default(), Cf::default());
        let fb = match tt {
            5 => Some(1),
            6 => Some(0),
            7 => Some(1),
            8 => Some(1),
            _ => None,
        };
        if let Some(f) = fb {
            let (a, b) = self.cum(f, lvl);
            pf = a;
            cf = b;
        } else if !self.sty.contains_key(&tt) && !(tt == 4 && self.env.contains_key(&4)) {
            for alt in [4u16, 1, 0] {
                if self.sty.contains_key(&alt) || (alt == 4 && self.env.contains_key(&4)) {
                    tt = alt;
                    break;
                }
            }
        }
        let (p2, c2) = self.cum(tt, lvl);
        merge_pf(&mut pf, &p2);
        merge_cf(&mut cf, &c2);
        (pf, cf)
    }
}

pub const REL: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships/";
pub struct SlideCtx {
    pub rels: Vec<String>,
    pub n: u32,
    links: HashMap<String, String>,
    media: HashMap<String, String>,
}
impl SlideCtx {
    pub fn new() -> SlideCtx {
        SlideCtx { rels: vec![], n: 0, links: HashMap::new(), media: HashMap::new() }
    }
    fn rid(&mut self) -> String {
        self.n += 1;
        format!("rId{}", self.n)
    }
    pub fn link(&mut self, url: &str) -> String {
        if let Some(r) = self.links.get(url) {
            return r.clone();
        }
        let r = self.rid();
        self.links.insert(url.to_string(), r.clone());
        self.rels.push(format!("<Relationship Id=\"{}\" Type=\"{}hyperlink\" Target=\"{}\" TargetMode=\"External\"/>", r, REL, esc(url, true)));
        r
    }
    pub fn media(&mut self, target: &str) -> String {
        if let Some(r) = self.media.get(target) {
            return r.clone();
        }
        let r = self.rid();
        self.media.insert(target.to_string(), r.clone());
        self.rels.push(format!("<Relationship Id=\"{}\" Type=\"{}image\" Target=\"../media/{}\"/>", r, REL, target.rsplit('/').next().unwrap()));
        r
    }
    pub fn rel(&mut self, typ: &str, target: &str) -> String {
        let r = self.rid();
        self.rels.push(format!("<Relationship Id=\"{}\" Type=\"{}{}\" Target=\"{}\"/>", r, REL, typ, target));
        r
    }
}

fn autonum(a: u32) -> Option<&'static str> {
    Some(match a {
        0 => "alphaLcPeriod",
        1 => "alphaUcPeriod",
        2 => "arabicParenR",
        3 => "arabicPeriod",
        4 | 5 => "romanLcParenR",
        6 => "romanLcPeriod",
        7 => "romanUcPeriod",
        8 | 9 => "alphaLcParenR",
        10 | 11 => "alphaUcParenR",
        12 => "arabicParenR",
        13 => "arabicPlain",
        18..=20 => "circleNumDbPlain",
        _ => return None,
    })
}
fn algn(a: u32) -> &'static str {
    match a {
        1 => "ctr",
        2 => "r",
        3 => "just",
        _ => "l",
    }
}
pub fn symbol_font(d: &[u8], fonts: &[Rec], fi: Option<u32>) -> bool {
    match fi {
        Some(i) if (i as usize) < fonts.len() => fonts[i as usize].len >= 65 && d.get(fonts[i as usize].body + 64) == Some(&2),
        _ => false,
    }
}
fn mui(v: i64) -> i64 {
    (v * 5080 + 576).div_euclid(1152)
}

pub fn link_ranges(m: &Model, t: &TextObj) -> R<Vec<(usize, usize, String)>> {
    let mut out = Vec::new();
    if t.ilinks.is_empty() || t.ilinks.len() != t.iranges.len() {
        return Ok(out);
    }
    for (hid, rg) in t.ilinks.iter().zip(t.iranges.iter()) {
        let (hid, rg) = match (hid, rg) {
            (Some(h), Some(r)) => (*h, *r),
            _ => continue,
        };
        let strs = match m.hlinks.get(&hid) {
            Some(s) if !s.is_empty() => s,
            _ => continue,
        };
        let mut tgt: String = strs.get(&1).cloned().unwrap_or_default();
        if tgt.is_empty() {
            let s0 = strs.get(&0).cloned().unwrap_or_default();
            if ci_special(&s0) {
                return Err(B!());
            }
            let l = s0.to_ascii_lowercase();
            if l.starts_with("www.") || l.starts_with("http://") || l.starts_with("https://") || l.starts_with("mailto:") || l.starts_with("ftp://") {
                tgt = strs.get(&0).cloned().unwrap_or_default();
            }
        }
        if tgt.is_empty() {
            continue;
        }
        if ci_special(&tgt) || crate::util::has_exotic_digit(&tgt) {
            return Err(B!());
        }
        if is_slide_jump(&tgt) {
            continue;
        }
        let lt = tgt.to_ascii_lowercase();
        if lt.starts_with("www.") && !tgt[4..].contains('/') {
            if !tgt.is_ascii() {
                return Err(B!());
            }
            tgt = format!("http://{}/", lt);
        } else if lt.starts_with("www.") {
            tgt = format!("http://{}", tgt);
        }
        let n = t.text.len();
        let (a, mut b) = (rg.0 as usize, rg.1 as usize);
        let (sa, sb) = (a.min(n), b.min(n));
        let seg: &[char] = if sa < sb { &t.text[sa..sb] } else { &[] };
        let mut seglen = seg.len();
        if seg.last() == Some(&'\r') {
            seglen -= 1;
            b -= 1;
        }
        if seg[..seglen].contains(&'\r') || a >= b {
            continue;
        }
        out.push((a, b, tgt));
    }
    Ok(out)
}
fn ci_special(s: &str) -> bool {
    s.chars().any(|c| matches!(c, '\u{17f}' | '\u{131}' | '\u{130}' | '\u{212a}'))
}
fn is_slide_jump(s: &str) -> bool {
    let b = s.as_bytes();
    let mut i = 0;
    let digits = |i: &mut usize| -> bool {
        if *i < b.len() && b[*i] == b'-' {
            *i += 1;
        }
        let st = *i;
        while *i < b.len() && b[*i].is_ascii_digit() {
            *i += 1;
        }
        *i > st
    };
    if !digits(&mut i) {
        return false;
    }
    if i >= b.len() || b[i] != b',' {
        return false;
    }
    i += 1;
    if !digits(&mut i) {
        return false;
    }
    i == b.len() || b[i] == b','
}

pub struct ParaIn<'a> {
    pub styles: &'a Styles<'a>,
    pub fonts: &'a [Rec],
    pub d: &'a [u8],
    pub presobj: bool,
    pub ruler: Option<&'a Ruler>,
}
#[allow(clippy::too_many_arguments)]
fn paragraph_xml(
    out: &mut String,
    pi: &ParaIn,
    mut pf: Pf,
    p_text: &[char],
    p_start: usize,
    p_pf: &Pf,
    lvl: u32,
    cfruns: &[(usize, usize, Cf)],
    auto: Option<&Sp9>,
    sctx: &mut SlideCtx,
    links: &[(usize, usize, String)],
    fpos: &HashMap<i64, u16>,
) {
    merge_pf(&mut pf, p_pf);
    let mut left = pf.left.unwrap_or(0) as i64;
    let mut ind = pf.indent.unwrap_or(0) as i64;
    if let Some(r) = pi.ruler {
        if p_pf.left.is_none() {
            left = r.left.get(&lvl).map(|&v| v as i64).unwrap_or(left);
        }
        if p_pf.indent.is_none() {
            ind = r.indent.get(&lvl).map(|&v| v as i64).unwrap_or(ind);
        }
    }
    let bullet = pf.bflags.unwrap_or(0) & 1 != 0;
    if bullet && left == 0 && ind == 0 {
        left = 216;
    }
    let mar_l = mui(left);
    let indent = mui(ind) - mui(left);
    out.push_str("<a:p><a:pPr");
    let attrs_start = out.len();
    if mar_l != 0 {
        write!(out, " marL=\"{}\"", mar_l * 360).unwrap();
    }
    if lvl != 0 {
        write!(out, " lvl=\"{}\"", lvl).unwrap();
    }
    if pi.presobj || indent != 0 {
        write!(out, " indent=\"{}\"", indent * 360).unwrap();
    }
    let al = pf.align.unwrap_or(0);
    if pi.presobj || al != 0 {
        write!(out, " algn=\"{}\"", algn(al)).unwrap();
    }
    if out.len() == attrs_start { out.push(' '); }
    out.push('>');
    let auto_n = auto.filter(|a| a.auto.is_some());
    if bullet && auto_n.is_some() {
        let a = auto_n.unwrap();
        let ty = autonum(a.auto.unwrap()).unwrap_or("arabicPeriod");
        write!(out, "<a:buAutoNum type=\"{}\"{}/>", ty, if a.start != 1 { format!(" startAt=\"{}\"", a.start) } else { String::new() }).expect("write to String");
    } else if bullet && auto.map_or(false, |a| a.noscheme) {
        out.push_str("<a:buAutoNum type=\"arabicPeriod\"/>");
    } else if bullet {
        let mut ch = pf.bchar.unwrap_or(0x2022);
        if symbol_font(pi.d, pi.fonts, pf.bfont) && ch < 0x100 {
            ch += 0xF000;
        }
        let s = char::from_u32(ch).map(|c| c.to_string()).unwrap_or_default();
        write!(out, "<a:buChar char=\"{}\"/>", esc(&s, true)).expect("write to String");
    } else if pi.presobj {
        out.push_str("<a:buNone/>");
    }
    out.push_str("</a:pPr>");
    let mut rpr = String::new();
    let mut cuts = Vec::new();
    for (s, e, cf) in cfruns {
        let (s, e) = (*s, *e);
        if s >= e {
            continue;
        }
        let size = cf.size.filter(|&x| x != 0);
        let st = cf.style.unwrap_or(0);
        let sym = symbol_font(pi.d, pi.fonts, cf.font);
        let span = [s, e];
        cuts.clear();
        for (ls, le, _) in links {
            for c in [*ls, *le] {
                if s < c && c < e {
                    cuts.push(c);
                }
            }
        }
        for fp in fpos.keys() {
            for c in [*fp, *fp + 1] {
                if c >= 0 && s < c as usize && (c as usize) < e {
                    cuts.push(c as usize);
                }
            }
        }
        let boundaries: &[usize] = if cuts.is_empty() {
            &span
        } else {
            cuts.extend(span);
            cuts.sort_unstable();
            cuts.dedup();
            &cuts
        };
        for w in boundaries.windows(2) {
            let (a, b) = (w[0], w[1]);
            let seg = &p_text[a - p_start..b - p_start];
            if seg.is_empty() {
                continue;
            }
            let url = links.iter().find(|(ls, le, _)| *ls <= a && b <= *le).map(|x| x.2.as_str());
            rpr.clear();
            write!(rpr, "<a:rPr sz=\"{}\" b=\"{}\" u=\"{}\"", size.map_or(1800, |x| x * 100), st & 1, if st & 4 != 0 { "sng" } else { "none" }).unwrap();
            if let Some(pos) = cf.pos.filter(|&p| p != 0) {
                write!(rpr, " baseline=\"{}\"", pos as i64 * 1000).unwrap();
            }
            if let Some(u) = url {
                let r = sctx.link(u);
                write!(rpr, "><a:hlinkClick r:id=\"{}\"/></a:rPr>", r).expect("write to String");
            } else {
                rpr.push_str("/>");
            }
            if b - a == 1 && fpos.contains_key(&(a as i64)) {
                if fpos[&(a as i64)] == 4056 {
                    write!(out, "<a:fld id=\"{{00000000-0000-0000-0000-000000000000}}\" type=\"slidenum\">{}<a:t>&lt;number&gt;</a:t></a:fld>", rpr).expect("write to String");
                }
                continue;
            }
            run_text(seg, sym, &rpr, out);
        }
    }
    out.push_str("</a:p>");
}

pub fn text_xml(pi: &ParaIn, m: &Model, t: &TextObj, pf9_in: Option<&Vec<Sp9>>, sctx: &mut SlideCtx) -> R<String> {
    let mut body = String::new();
    text_xml_into(&mut body, pi, m, t, pf9_in, sctx)?;
    Ok(body)
}

pub fn text_xml_into(body: &mut String, pi: &ParaIn, m: &Model, t: &TextObj, pf9_in: Option<&Vec<Sp9>>, sctx: &mut SlideCtx) -> R<()> {
    let text = &t.text;
    let n = text.len();
    let default_pf = [(n as i64 + 1, 0u32, Pf::default())];
    let default_cf = [(n as i64 + 1, Cf::default())];
    let (pfruns, cfruns_all): (&[(i64, u32, Pf)], &[(i64, Cf)]) = match (&t.pf, &t.cf) {
        (Some(p), Some(c)) => (p, c),
        _ => (&default_pf, &default_cf),
    };
    let mut pf9: Option<Vec<Option<Sp9>>> = None;
    if let Some(p) = pf9_in {
        if !p.is_empty() {
            if p.iter().all(|e| e.auto.is_none() && !e.noscheme) {
            } else if p.len() != pfruns.len() {
                let e_list: Vec<&Sp9> = p.iter().filter(|e| e.auto.is_some() || e.noscheme).collect();
                let r_list: Vec<usize> = pfruns.iter().enumerate().filter(|(_, (_, _, d))| d.bflags.unwrap_or(0) & 1 != 0).map(|(k, _)| k).collect();
                let mut new: Vec<Option<Sp9>> = vec![None; pfruns.len()];
                for (j, &k) in r_list.iter().enumerate() {
                    if !e_list.is_empty() {
                        new[k] = Some(if j < e_list.len() { e_list[j].clone() } else { (*e_list.last().unwrap()).clone() });
                    }
                }
                pf9 = Some(new);
            } else {
                pf9 = Some(p.iter().cloned().map(Some).collect());
            }
        }
    }
    let links = link_ranges(m, t)?;
    let mut fpos: HashMap<i64, u16> = HashMap::new();
    for (ty, p) in &t.fields {
        if 0 <= *p && (*p as usize) < n {
            fpos.insert(*p, *ty);
        }
    }
    let (mut pk, mut p0) = (0, 0i64);
    let mut pf_at = |i: usize| -> (u32, &Pf, Option<&Sp9>) {
        while let Some((cnt, lvl, d)) = pfruns.get(pk) {
            if (i as i64) < p0 + cnt {
                let au = pf9.as_ref().and_then(|v| v.get(pk)).and_then(|x| x.as_ref());
                return (*lvl, d, au);
            }
            p0 += cnt;
            pk += 1;
        }
        let l = pfruns.last().unwrap();
        (l.1, &l.2, None)
    };
    body.push_str("<p:txBody><a:bodyPr/>");
    let mut runs: Vec<(usize, usize, Cf)> = Vec::new();
    let (mut ck, mut c0) = (0, 0i64);
    let mut s = 0;
    for para in text.split(|&c| c == '\r') {
        let e = s + para.len();
        let (lvl, pfd, auto) = pf_at(s);
        let (pf0, cf0) = pi.styles.level(t.ttype.unwrap_or(4), lvl);
        runs.clear();
        while ck < cfruns_all.len() && c0 + cfruns_all[ck].0 <= s as i64 {
            c0 += cfruns_all[ck].0;
            ck += 1;
        }
        let mut a = c0;
        for (cnt, d) in &cfruns_all[ck..] {
            if a >= e as i64 { break; }
            let lo = a.max(s as i64);
            let hi = (a + cnt).min(e as i64);
            if lo < hi {
                let mut cf = cf0.clone();
                merge_cf(&mut cf, d);
                runs.push((lo as usize, hi as usize, cf));
            }
            a += cnt;
        }
        paragraph_xml(body, pi, pf0, para, s, pfd, lvl, &runs, auto, sctx, &links, &fpos);
        s = e + 1;
    }
    body.push_str("</p:txBody>");
    Ok(())
}
#[allow(dead_code)]
fn _u(_: Er) {}

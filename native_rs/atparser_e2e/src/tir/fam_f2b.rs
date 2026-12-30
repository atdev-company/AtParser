// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use super::api::*;
use super::ext_f2b::*;
use super::ir::*;
use super::rx::{self, Rx};
use super::rxdata::structure as S;
use super::sym::*;
use super::F;
use crate::util::{is_space, lstrip, py_int, rstrip, split_ws_count, strip, Bail, R};
use std::collections::HashMap;
use std::rc::Rc;

fn srx(i: usize) -> Rx {
    Rx(S::PATS, i)
}
const TOP_BULLETS: &str = "□■◆◇▣❏❑◼◻";

#[derive(Clone, Copy)]
pub struct Ks {
    pub cover: Sym,
    pub mast: Sym,
    pub fwrow: Sym,
    pub formtitle: Sym,
    pub mail_head: Sym,
    pub lead_label: Sym,
    pub inh_outline: Sym,
    pub tocref: Sym,
    pub art: Sym,
    pub tsz: Sym,
    pub lp: Sym,
    pub attmark: Sym,
    pub attcont: Sym,
    pub italicsub: Sym,
    pub angletag: Sym,
    pub msent: Sym,
    pub plain_line: Sym,
    pub merged_lines: Sym,
    pub title_style: Sym,
    pub slide_title: Sym,
    pub implicit_title: Sym,
    pub sheet_name: Sym,
    pub xf_outline: Sym,
    pub pre: Sym,
    pub tocnest: Sym,
    pub toclink: Sym,
    pub bnd: Sym,
    pub fam: Sym,
    pub plain: Sym,
    pub titlelabel: Sym,
    pub underline: Sym,
    pub strip_: Sym,
    pub note: Sym,
    pub para: Sym,
    pub tabtitle: Sym,
}
thread_local! {
    static KS: &'static Ks = Box::leak(Box::new(Ks {
        cover: sym("_cover"), mast: sym("_mast"), fwrow: sym("_fwrow"), formtitle: sym("_formtitle"), mail_head: sym("mail_head"),
        lead_label: sym("lead_label"), inh_outline: sym("inh_outline"), tocref: sym("_tocref"), art: sym("_art"), tsz: sym("_tsz"),
        lp: sym("_lp"), attmark: sym("_attmark"), attcont: sym("_attcont"), italicsub: sym("_italicsub"), angletag: sym("_angletag"),
        msent: sym("_msent"), plain_line: sym("plain_line"), merged_lines: sym("merged_lines"), title_style: sym("title_style"),
        slide_title: sym("slide_title"), implicit_title: sym("implicit_title"), sheet_name: sym("sheet_name"), xf_outline: sym("xf_outline"),
        pre: sym("pre"), tocnest: sym("_tocnest"), toclink: sym("_toclink"), bnd: sym("_bnd"), fam: sym("fam"), plain: sym("plain"),
        titlelabel: sym("titlelabel"), underline: sym("underline"), strip_: sym("strip"), note: sym("note"), para: sym("para"), tabtitle: sym("_tabtitle"),
    }));
}
pub fn ks() -> &'static Ks {
    KS.with(|k| *k)
}

fn arg<'a>(a: &'a [Val], i: usize) -> R<&'a Val> {
    a.get(i).ok_or_else(|| Bail("missing arg".into()))
}
fn int_arg(v: &Val) -> R<i64> {
    match v {
        Val::Int(i) => Ok(*i),
        _ => bail("int arg"),
    }
}
fn str_arg(v: &Val) -> R<Rc<str>> {
    match v {
        Val::Str(s) => Ok(s.clone()),
        _ => bail("str arg"),
    }
}
fn seq_arg(ir: &Ir, v: &Val) -> R<Vec<NId>> {
    ir.nodes_of(list_id(v)?)
}
fn opt_node(n: Option<NId>) -> Val {
    match n {
        Some(x) => Val::Node(x),
        None => Val::None,
    }
}
fn teq(ir: &Ir, x: NId, s: &str) -> R<bool> {
    match ir.get(x, T) {
        Some(Val::Str(v)) => Ok(&**v == s),
        Some(_) => Ok(false),
        None => bail("KeyError t"),
    }
}
fn tin(ir: &Ir, x: NId, ss: &[&str]) -> R<bool> {
    match ir.get(x, T) {
        Some(Val::Str(v)) => Ok(ss.contains(&&**v)),
        Some(_) => Ok(false),
        None => bail("KeyError t"),
    }
}
fn ts(ir: &Ir, x: NId) -> R<&str> {
    ir.str_or(x, TEXT, "")
}
fn tor(ir: &Ir, x: NId) -> R<&str> {
    match ir.get(x, TEXT) {
        None | Some(Val::None) => Ok(""),
        Some(Val::Str(s)) => Ok(s),
        Some(v) => {
            if ir.truthy(v) {
                bail("text type")
            } else {
                Ok("")
            }
        }
    }
}
fn blank_p(ir: &Ir, x: NId) -> R<bool> {
    Ok(teq(ir, x, "p")? && strip(ts(ir, x)?).is_empty())
}
fn dict_or_empty_opt(ir: &Ir, b: NId, key: Sym) -> R<Option<NId>> {
    match ir.get(b, key) {
        None | Some(Val::None) => Ok(None),
        Some(Val::Node(s)) => Ok(Some(*s)),
        Some(v) => {
            if ir.truthy(v) {
                bail("dict type")
            } else {
                Ok(None)
            }
        }
    }
}
fn style_of(ir: &Ir, b: NId) -> R<Option<NId>> {
    dict_or_empty_opt(ir, b, STYLE)
}
fn pinfo_of(ir: &Ir, b: NId) -> R<Option<NId>> {
    dict_or_empty_opt(ir, b, PINFO)
}
fn dget<'a>(ir: &'a Ir, d: Option<NId>, k: Sym) -> Option<&'a Val> {
    d.and_then(|n| ir.get(n, k))
}
fn dtruthy(ir: &Ir, d: Option<NId>, k: Sym) -> bool {
    match dget(ir, d, k) {
        Some(v) => ir.truthy(v),
        None => false,
    }
}
fn size_f(ir: &Ir, st: Option<NId>, dflt: f64) -> R<f64> {
    match dget(ir, st, SIZE) {
        None => Ok(dflt),
        Some(v) => numf(v),
    }
}
fn num_val(v: &Val) -> R<f64> {
    numf(v)
}
fn role_not_paragraph(ir: &Ir, b: NId) -> bool {
    match ir.get(b, ROLE) {
        None => false,
        Some(Val::Str(x)) => &**x != "paragraph",
        _ => true,
    }
}
fn role_is(ir: &Ir, b: NId, s: &str) -> bool {
    matches!(ir.get(b, ROLE), Some(Val::Str(x)) if &**x == s)
}
fn align_is(ir: &Ir, b: NId, s: &str) -> R<bool> {
    let pi = pinfo_of(ir, b)?;
    Ok(matches!(dget(ir, pi, ALIGN), Some(Val::Str(x)) if &**x == s))
}
fn eq_int(ir: &Ir, v: &Val, n: i64) -> bool {
    ir.eq(v, &Val::Int(n))
}
fn str_in(needle: &str, hay: &str) -> bool {
    hay.contains(needle)
}
fn first_char(s: &str) -> &str {
    match s.char_indices().nth(1) {
        Some((i, _)) => &s[..i],
        None => s,
    }
}
fn clen_(s: &str) -> usize {
    clen(s)
}
fn tail_from(s: &str, n: usize) -> &str {
    if s.is_ascii() {
        return &s[n.min(s.len())..];
    }
    match s.char_indices().nth(n) {
        Some((i, _)) => &s[i..],
        None => "",
    }
}
fn ends_with_any(s: &str, ss: &[&str]) -> bool {
    ss.iter().any(|x| s.ends_with(x))
}

const NUM_FAMS: [&str; 14] = ["pyeon", "jang", "jeol", "gwan", "jo", "roman", "dec2", "dec3", "dec", "han", "paren", "hanparen", "circ", "circd"];
pub fn num_family_name(t: &str) -> R<Option<&'static str>> {
    let t = strip(t);
    for (k, f) in NUM_FAMS.iter().enumerate() {
        if rx::is_match(srx(6 + k), t)? {
            return Ok(Some(f));
        }
    }
    Ok(None)
}
fn fam_val(f: Option<&'static str>) -> Val {
    match f {
        Some(s) => vstr(s),
        None => Val::None,
    }
}

pub fn next_content(ir: &Ir, seq: &[NId], i: usize) -> R<Option<NId>> {
    for &x in seq.iter().skip(i + 1) {
        if !blank_p(ir, x)? {
            return Ok(Some(x));
        }
    }
    Ok(None)
}
pub fn next_is_table(ir: &Ir, seq: &[NId], i: usize) -> R<bool> {
    let mut j = i + 1;
    while j < seq.len() && blank_p(ir, seq[j])? {
        j += 1;
    }
    Ok(j < seq.len() && tin(ir, seq[j], &["table", "multi"])?)
}
pub fn pointing_led(t: &str) -> bool {
    matches!(lstrip(t).chars().next().map(|c| c as u32), Some(0x261a..=0x261f | 0x1f598..=0x1f59b | 0x1f59e | 0x1f59f | 0x1f5a0 | 0x1f5a1 | 0x1fbc1..=0x1fbc3))
}
pub fn arrow_led(t: &str) -> bool {
    match lstrip(t).chars().next() {
        Some(c) => arrow_name(c),
        None => false,
    }
}
fn secdot(cx: &mut Cx, t: &str) -> R<bool> {
    if !cx.hc.on("rtfsecdot")? {
        return Ok(false);
    }
    let Some(m) = rfull(srx(S::_SECDOT_RE), t)? else { return Ok(false) };
    let g1 = m.group(1).ok_or_else(|| Bail("secdot group".into()))?;
    let w: Vec<&str> = g1.split(is_space).filter(|x| !x.is_empty()).collect();
    let w: Vec<&&str> = w.iter().filter(|x| clen(x) > 3).collect();
    let nwords = split_ws_count(&g1);
    if !(nwords <= 9 && !w.is_empty()) {
        return Ok(false);
    }
    let up = w.iter().filter(|x| x.chars().next().map(isupper1).unwrap_or(false)).count();
    Ok(up as f64 >= 0.6 * w.len() as f64)
}
pub fn is_heading_text(cx: &mut Cx, text: &str, maxlen: usize, sent_ok: bool) -> R<bool> {
    let t = strip(text);
    if t.is_empty() || clen(t) > maxlen || t.contains('\n') {
        return Ok(false);
    }
    if rx::is_search(srx(109), t)? {
        return Ok(false);
    }
    if clen(t) > 30 && (rx::is_search(srx(S::SENT_END), t)? || rx::is_search(srx(S::NOMINAL_STMT), t)?) && !sent_ok && !(cx.hc.fmt_is("rtf") && secdot(cx, t)?) {
        return Ok(false);
    }
    if rx::is_full(srx(110), t)? {
        return Ok(false);
    }
    if rx::is_match(srx(S::KV_RE), t)? && !rx::is_match(srx(S::ATTACH_RE), t)? && !(cx.hc.fmt_in(&["docx", "doc", "rtf", "odt", "hwp", "hwpx"]) && cx.hc.on("wordlabel")? && super::p1_decl::count_label(t)?) {
        return Ok(false);
    }
    if rx::is_search(srx(S::PHONE_RE), t)? {
        return Ok(false);
    }
    if !rx::is_search(srx(111), t)? {
        return Ok(false);
    }
    Ok(true)
}
pub fn auth_ok(t: &str) -> R<bool> {
    let t = sub_ws(t);
    let t = strip(&t);
    Ok(!t.is_empty() && clen(t) <= 300 && rx::is_search(srx(111), t)?)
}
pub fn outkv2_ok(cx: &mut Cx, t: &str) -> R<bool> {
    let t = strip(t);
    let Some(m) = rmatch(srx(112), t)? else { return Ok(false) };
    let g1 = m.group(1).ok_or_else(|| Bail("outkv2 group".into()))?;
    if clen(t) > 100 || clen(&g1) < 12 || split_ws_count(&g1) < 2 {
        return Ok(false);
    }
    let t2 = t.replacen(':', " -", 1);
    let t2 = t2.replacen('：', " -", 1);
    is_heading_text(cx, &t2, 100, true)
}
pub fn tph_ok(cx: &mut Cx, b: NId, text: &str) -> R<bool> {
    let k = ks();
    if !cx.hc.fmt_is("pptx") || !cx.ir.gtruthy(b, k.slide_title) || cx.ir.gtruthy(b, k.implicit_title) {
        return Ok(false);
    }
    let t = strip(text);
    if t.is_empty() || clen(t) > 400 || t.contains('\n') || rx::is_search(srx(104), t)? || rx::is_match(srx(105), t)? {
        return Ok(false);
    }
    if rx::is_search(srx(106), t)? || !rx::is_search(srx(71), t)? {
        return Ok(false);
    }
    Ok(true)
}
pub fn ulsub_ok(ir: &Ir, b: NId, text: &str) -> R<bool> {
    let t: Vec<&str> = text.split(is_space).filter(|x| !x.is_empty()).collect();
    let t = t.join(" ");
    let st = style_of(ir, b)?;
    Ok(dtruthy(ir, st, k_underline()) && !ir.gtruthy(b, LIST) && !ir.gtruthy(b, LINKS) && !ends_with_any(&t, &[":", "\u{ff1a}"]) && !rx::is_search(srx(107), &t)?)
}
fn k_underline() -> Sym {
    ks().underline
}
pub fn label_colon(rest: &str) -> R<bool> {
    let r = sub_const(srx(125), rest, "")?;
    rx::is_match(srx(126), strip(&r))
}
pub fn bhead_kv(cx: &mut Cx, rest: &str) -> R<bool> {
    if !rx::is_search(srx(S::BHEAD_KV), rest)? {
        return Ok(false);
    }
    if !cx.hc.on_cfg("kvparen")? || rx::is_match(srx(120), rest)? {
        return Ok(true);
    }
    let r2 = sub_const(srx(119), rest, " ")?;
    if rx::is_search(srx(S::BHEAD_KV), &r2)? {
        return Ok(true);
    }
    rx::is_search(srx(121), rest)
}
pub fn kv_nested(cx: &mut Cx, rest: &str) -> R<bool> {
    Ok(cx.hc.on_cfg("kvparen")? && rx::is_search(srx(S::BHEAD_KV), rest)? && !bhead_kv(cx, rest)?)
}
pub fn blen(cx: &mut Cx, one: &str, bm_len: usize, bold: bool, wide: bool) -> R<usize> {
    let t = tail_from(one, bm_len);
    if cx.hc.on_cfg("bparen")? && !bold && !wide && cx.hc.fmt_in(&["hwp", "hwpx"]) {
        if !rx::is_match(srx(159), t)? {
            let rest = tail_from(t, 1);
            let sub = sub_const(srx(160), rest, "")?;
            return Ok(clen(first_char(t)) + clen(&sub));
        }
    }
    Ok(clen(t))
}
pub fn script_of(t: &str) -> u8 {
    let (mut rtl, mut lat) = (0usize, 0usize);
    for ch in t.chars() {
        if ('\u{590}'..='\u{8ff}').contains(&ch) {
            rtl += 1;
        }
        if ch.is_ascii_alphabetic() {
            lat += 1;
        }
    }
    if rtl + lat < 4 {
        return 0;
    }
    if rtl > 2 * lat {
        1
    } else if lat > 2 * rtl {
        2
    } else {
        0
    }
}
pub fn script_flip(a: &str, b: &str) -> bool {
    let (x, y) = (script_of(a), script_of(b));
    x != 0 && y != 0 && x != y
}
pub fn epub_nothead(one: &str) -> R<bool> {
    if rx::is_match(srx(S::caption()), one)? {
        return Ok(true);
    }
    if rx::is_match(srx(S::_EPUB_KW_RE), one)? {
        return Ok(true);
    }
    if rx::is_search(srx(S::_EPUB_EQ_RE), one)? {
        return Ok(true);
    }
    if split_ws_count(one) >= 4 && rx::is_search(srx(232), one)? {
        return Ok(true);
    }
    if rx::is_match(srx(S::_EPUB_BYLINE_RE), one)? && split_ws_count(one) <= 12 && !rx::is_search(srx(233), one)? {
        return Ok(true);
    }
    if rx::is_match(srx(S::_EPUB_CLAUSE_RE), one)? {
        return Ok(true);
    }
    Ok(false)
}

fn norm_text(s: &str) -> R<String> {
    let r = sub_const(srx(S::_NORM_W), s, "")?;
    py_lower(&r)
}
pub fn count_norm(ir: &Ir, paras: &[NId], key: &str, cap: i64) -> R<i64> {
    let k = ks();
    let mut n = 0i64;
    for &x in paras {
        if ir.gtruthy(x, k.tocnest) {
            continue;
        }
        let t = ts(ir, x)?;
        if norm_text(t)? == key {
            n += 1;
            if n >= cap {
                break;
            }
        }
    }
    Ok(n)
}

pub fn att_divider(ir: &Ir, seq: &[NId], i: usize, one: &str) -> R<bool> {
    let Some(m) = rmatch(srx(132), one)? else { return Ok(false) };
    let pg = match ir.get(seq[i], PAGE) {
        None | Some(Val::None) => return Ok(false),
        Some(v) => v.clone(),
    };
    let mut only_fig = true;
    for &x in seq.iter().skip(i + 1) {
        if blank_p(ir, x)? {
            continue;
        }
        let xp = match ir.get(x, PAGE) {
            None | Some(Val::None) => return Ok(false),
            Some(v) => v.clone(),
        };
        if ir.eq(&xp, &pg) {
            if !teq(ir, x, "figure")? {
                only_fig = false;
            }
            continue;
        }
        let (a, b) = (num_val(&xp)?, num_val(&pg)?);
        if a < b {
            return Ok(false);
        }
        let nt: String = if teq(ir, x, "p")? {
            ts(ir, x)?.to_string()
        } else if teq(ir, x, "table")? && ir.gtruthy(x, ROWS) {
            let rows = ir.req_list(x, ROWS)?;
            let r0 = match ir.list(rows).first() {
                Some(v) => list_id(v)?,
                None => return bail("rows[0]"),
            };
            let mut parts = vec![];
            for c in ir.nodes_of(r0)? {
                parts.push(super::fam_tables::cell_text(ir, c)?);
            }
            parts.join(" ")
        } else {
            return Ok(false);
        };
        let nt = sub_nl(&nt);
        let nt = strip(&nt);
        if !rx::is_match(srx(S::ATTACH_RE), nt)? {
            return Ok(false);
        }
        let g2 = m.group(2).ok_or_else(|| Bail("attdiv group".into()))?;
        let t1 = sub_const(srx(133), &g2, "")?;
        let n2 = sub_const(srx(133), nt, "")?;
        return Ok(only_fig || (clen(&t1) >= 6 && n2.contains(&t1)));
    }
    Ok(false)
}
pub fn att_listcont(ir: &Ir, seq: &[NId], i: usize, one: &str) -> R<bool> {
    let Some(m) = rmatch(srx(134), one)? else { return Ok(false) };
    let g1 = m.group(1).ok_or_else(|| Bail("attlist group".into()))?;
    let n1 = py_int(&g1)?.ok_or_else(|| Bail("int()".into()))?;
    if n1 < 2 {
        return Ok(false);
    }
    let mut want = n1 - 1;
    for &x in seq[..i].iter().rev() {
        if blank_p(ir, x)? {
            continue;
        }
        if !teq(ir, x, "p")? {
            return Ok(false);
        }
        let t = sub_nl(ts(ir, x)?);
        let t = strip(&t);
        if let Some(m2) = rmatch(srx(135), t)? {
            let g2 = m2.group(2).ok_or_else(|| Bail("attlist g2".into()))?;
            return Ok(py_int(&g2)?.ok_or_else(|| Bail("int()".into()))? == want);
        }
        if let Some(m3) = rmatch(srx(134), t)? {
            let g1 = m3.group(1).ok_or_else(|| Bail("attlist g3".into()))?;
            if py_int(&g1)?.ok_or_else(|| Bail("int()".into()))? == want && want >= 2 {
                want -= 1;
                continue;
            }
        }
        return Ok(false);
    }
    Ok(false)
}
pub fn toc_group(ir: &Ir, seq: &[NId], i: usize) -> R<bool> {
    let hi = (i + 6).min(seq.len());
    let lo = (i + 1).min(hi);
    let mut nxt = None;
    for &x in &seq[lo..hi] {
        if teq(ir, x, "p")? && !strip(ts(ir, x)?).is_empty() {
            nxt = Some(x);
            break;
        }
    }
    let Some(nxt) = nxt else { return Ok(false) };
    if !rx::is_match(srx(S::_TOC_ENTRY), strip(ts(ir, nxt)?))? {
        return Ok(false);
    }
    let mut n = 0;
    for &x in seq[..i].iter().rev() {
        if !teq(ir, x, "p")? {
            return Ok(false);
        }
        let t = strip(tor(ir, x)?);
        if t.is_empty() {
            continue;
        }
        if rx::is_match(srx(S::_TOC_HEAD), t)? {
            return Ok(true);
        }
        n += 1;
        if n > 40 || !(rx::is_match(srx(S::_TOC_ENTRY), t)? || rx::is_match(srx(S::ANGLE_T_RE), t.trim_start_matches(|c| c == '-' || c == ' '))?) {
            return Ok(false);
        }
    }
    Ok(false)
}
pub fn sumbox_run(ir: &Ir, seq: &[NId], i: usize, mk: &str, cands: &[NId]) -> R<bool> {
    let mut j = i as i64 - 1;
    let mut n = 0;
    while j >= 0 {
        let x = seq[j as usize];
        if blank_p(ir, x)? {
            j -= 1;
            continue;
        }
        let m = if teq(ir, x, "p")? { rmatch(srx(S::BULLET_RE), ts(ir, x)?)? } else { None };
        if let Some(m) = m {
            if m.group(1).as_deref() == Some(mk) {
                n += 1;
                j -= 1;
                continue;
            }
        }
        break;
    }
    if n < 1 || j < 0 || cands.is_empty() {
        return Ok(false);
    }
    let last = *cands.last().unwrap();
    if last != seq[j as usize] {
        return Ok(false);
    }
    let h = ir.req_node(last, HINFO)?;
    match ir.req(h, SRC)? {
        Val::Str(s) => Ok(&**s == "style" || &**s == "bold"),
        _ => Ok(false),
    }
}
pub fn in_note_block(ir: &Ir, seq: &[NId], i: usize) -> R<bool> {
    #[derive(PartialEq)]
    enum K {
        Stop,
        Skip,
        Top,
        Note,
        Sub,
    }
    let kind = |x: NId| -> R<K> {
        if !teq(ir, x, "p")? {
            return Ok(K::Stop);
        }
        let t = strip(tor(ir, x)?);
        if t.is_empty() {
            return Ok(K::Skip);
        }
        if ir.gtruthy(x, HINFO) || ir.gtruthy(x, OUTLINE) {
            return Ok(K::Stop);
        }
        let m = rmatch(srx(S::BULLET_RE), t)?;
        if let Some(m) = &m {
            let g = m.group(1).unwrap_or_default();
            if str_in(&g, TOP_BULLETS) {
                return Ok(K::Top);
            }
            if g == "※" {
                return Ok(K::Note);
            }
        }
        if m.is_some() && !rx::is_match(srx(S::_NOTE_SUB), t)? {
            return Ok(K::Stop);
        }
        if m.is_none() && rx::is_match(srx(139), t)? {
            return Ok(K::Stop);
        }
        Ok(K::Sub)
    };
    let mut j = i as i64 - 1;
    let mut n = 0;
    let mut broke = false;
    while j >= 0 && n < 400 {
        let k = kind(seq[j as usize])?;
        if k == K::Skip {
            j -= 1;
            continue;
        }
        n += 1;
        if k == K::Note {
            broke = true;
            break;
        }
        if k == K::Stop {
            return Ok(false);
        }
        j -= 1;
    }
    if !broke {
        return Ok(false);
    }
    if j < 0 {
        return Ok(false);
    }
    let lt = strip(tor(ir, seq[j as usize])?);
    let body = match rmatch(srx(S::BULLET_RE), lt)? {
        Some(m) => m.after(),
        None => lt.to_string(),
    };
    if rx::is_search(srx(S::SENT_END), lt)? || clen(&body) > 30 || rx::is_search(srx(140), &body)? {
        return Ok(false);
    }
    let (mut tops, mut q) = (0, (j + 1) as usize);
    while q < seq.len() && (q as i64 - j) < 400 {
        let k = kind(seq[q])?;
        if k == K::Top {
            tops += 1;
        } else if k == K::Stop || k == K::Note {
            break;
        }
        q += 1;
    }
    Ok(tops >= 2)
}
pub fn lstparent_dec(ir: &Ir, seq: &[NId], i: usize, one: &str, b: NId, lpchain: bool) -> R<bool> {
    let k = ks();
    let Some(m) = rmatch(srx(141), one)? else { return Ok(false) };
    if ir.gtruthy(b, OUTLINE) || ir.gtruthy(b, LIST) || ir.gtruthy(b, IN_CELL) || ir.gtruthy(b, k.inh_outline) || ir.gtruthy(b, k.title_style) {
        return Ok(false);
    }
    let g1 = m.group(1).ok_or_else(|| Bail("lstparent group".into()))?;
    let n = py_int(&g1)?.ok_or_else(|| Bail("int()".into()))?;
    let nx = next_content(ir, seq, i)?;
    let Some(nx) = nx else { return Ok(false) };
    if !teq(ir, nx, "p")? || ir.gtruthy(nx, OUTLINE) {
        return Ok(false);
    }
    let nt = strip(tor(ir, nx)?);
    let tx = tor(ir, nx)?;
    let kids = ir.gtruthy(nx, LIST)
        || dmatch(&format!("^{}\\.\\d{{1,3}}(?![\\d.])", n), 0, nt)?.is_some()
        || (rmatch(srx(S::BULLET_RE), tx)?.is_some() && (tx.starts_with(' ') || tx.starts_with('\t')));
    if !kids {
        return Ok(false);
    }
    let pat2 = format!("^\\s*{}\\.\\s*\\S", n + 1);
    for &x in seq.iter().skip(i + 1) {
        if teq(ir, x, "p")? && dmatch(&pat2, 0, tor(ir, x)?)?.is_some() {
            let st = style_of(ir, x)?;
            if !ir.gtruthy(x, OUTLINE) && !dtruthy(ir, st, BOLD) {
                return Ok(true);
            }
            break;
        }
    }
    let chain = if lpchain { Some(format!("^\\s*{}\\.(?!\\d)", n - 1)) } else { None };
    for &x in &seq[..i] {
        if teq(ir, x, "p")? {
            let mut yes = ir.gtruthy(x, k.lp);
            if !yes {
                if let Some(Val::Node(l)) = ir.get(x, LIST) {
                    let l = *l;
                    yes = ir.gtruthy(l, ORDERED) && matches!(ir.get(l, LEVEL), Some(v) if eq_int(ir, v, 0));
                }
            }
            if yes {
                if let Some(c) = &chain {
                    let marker = match ir.get(x, LIST) {
                        Some(Val::Node(l)) if ir.gtruthy(*l, sym("explicit")) => ir.str_or(*l, sym("marker"), "")?,
                        _ => ir.str_or(x, TEXT, "")?,
                    };
                    if dmatch(c, 0, marker)?.is_none() {
                        continue;
                    }
                }
                return Ok(true);
            }
        }
    }
    Ok(false)
}
pub fn tbl_sizes_le(ir: &Ir, t: NId, lim: f64) -> R<bool> {
    let mut szs: Vec<Option<Val>> = vec![];
    match ir.get(t, ROWS) {
        None => {}
        Some(Val::List(rows)) => {
            for rv in ir.list(*rows) {
                let row = list_id(rv)?;
                for cv in ir.list(row) {
                    let c = node(cv)?;
                    match ir.get(c, KIDS) {
                        None => {}
                        Some(Val::List(kl)) => {
                            for kv in ir.list(*kl) {
                                let kk = node(kv)?;
                                if teq(ir, kk, "p")? && !strip(tor(ir, kk)?).is_empty() {
                                    let st = style_of(ir, kk)?;
                                    szs.push(match dget(ir, st, SIZE) {
                                        None | Some(Val::None) => None,
                                        Some(v) => Some(v.clone()),
                                    });
                                }
                            }
                        }
                        _ => return bail("kids type"),
                    }
                }
            }
        }
        _ => return bail("rows type"),
    }
    if szs.is_empty() {
        return Ok(false);
    }
    for x in &szs {
        match x {
            None => return Ok(false),
            Some(v) => {
                if !(num_val(v)? <= lim) {
                    return Ok(false);
                }
            }
        }
    }
    Ok(true)
}
fn rows_cells(ir: &Ir, t: NId) -> R<Vec<NId>> {
    let mut out = vec![];
    match ir.get(t, ROWS) {
        None => {}
        Some(Val::List(rows)) => {
            for rv in ir.list(*rows) {
                let row = list_id(rv)?;
                for cv in ir.list(row) {
                    out.push(node(cv)?);
                }
            }
        }
        _ => return bail("rows type"),
    }
    Ok(out)
}
fn cell_kids(ir: &Ir, c: NId) -> R<Vec<NId>> {
    match ir.get(c, KIDS) {
        None => Ok(vec![]),
        Some(Val::List(l)) => ir.nodes_of(*l),
        _ => bail("kids type"),
    }
}
fn cell_blank(ir: &Ir, c: NId) -> R<bool> {
    let t = super::fam_tables::cell_text(ir, c)?;
    if !strip(&t).is_empty() {
        return Ok(false);
    }
    for k in cell_kids(ir, c)? {
        if !teq(ir, k, "p")? {
            return Ok(false);
        }
    }
    Ok(true)
}
pub fn empty_after(ir: &Ir, seq: &[NId], i: usize) -> R<bool> {
    let Some(nx) = next_content(ir, seq, i)? else { return Ok(true) };
    if !teq(ir, nx, "table")? {
        return Ok(false);
    }
    let cells = rows_cells(ir, nx)?;
    if cells.is_empty() {
        return Ok(false);
    }
    for &c in &cells {
        if !cell_blank(ir, c)? {
            return Ok(false);
        }
    }
    let mut idx = None;
    for (k, &x) in seq.iter().enumerate() {
        if x == nx || ir.eq(&Val::Node(x), &Val::Node(nx)) {
            idx = Some(k);
            break;
        }
    }
    let idx = idx.ok_or_else(|| Bail("index".into()))?;
    let n2 = next_content(ir, seq, idx)?;
    match n2 {
        None => Ok(true),
        Some(n2) => {
            if teq(ir, n2, "table")? {
                return Ok(true);
            }
            if teq(ir, n2, "p")? {
                let st = style_of(ir, n2)?;
                return Ok(dtruthy(ir, st, BOLD));
            }
            Ok(false)
        }
    }
}
pub fn angle_tag(ir: &Ir, seq: &[NId], i: usize, sz: f64, body_sz: f64) -> R<bool> {
    for &x in &seq[..i.min(seq.len())] {
        if !blank_p(ir, x)? {
            return Ok(false);
        }
    }
    let Some(nx) = next_content(ir, seq, i)? else { return Ok(false) };
    if !teq(ir, nx, "p")? {
        return Ok(false);
    }
    let t = sub_nl(ts(ir, nx)?);
    if rx::is_match(srx(S::ANGLE_T_RE), strip(&t))? {
        return Ok(false);
    }
    let st = style_of(ir, nx)?;
    Ok(size_f(ir, st, body_sz)? > sz * 1.05)
}
fn bold_run_member(cx: &mut Cx, x: NId, i_node: NId, body_bold: bool, body_sz: f64, sz0: f64) -> R<bool> {
    let st = style_of(&cx.ir, x)?;
    if !(teq(&cx.ir, x, "p")? && dtruthy(&cx.ir, st, BOLD) && !body_bold && (size_f(&cx.ir, st, body_sz)? - sz0).abs() < 0.3) {
        return Ok(false);
    }
    if cx.hc.on("brunlbl")? && clen(strip(&sub_ws(ts(&cx.ir, x)?))) > 80 {
        return Ok(false);
    }
    if cx.hc.fmt_in(&["docx", "doc", "rtf", "odt", "hwp", "hwpx"]) && cx.hc.on("brunface")? {
        let under = crate::tir::sym::sym("underline");
        let (u, u0) = (dtruthy(&cx.ir, style_of(&cx.ir, x)?, under), dtruthy(&cx.ir, style_of(&cx.ir, i_node)?, under));
        let auth = crate::tir::sym::sym("_authlv");
        if u != u0 || cx.ir.gtruthy(x, auth) && !cx.ir.gtruthy(i_node, auth) {
            return Ok(false);
        }
    }
    if cx.hc.fmt_is("rtf") && cx.hc.on("rtfboldalign")? {
        let (xa, ia) = (pinfo_of(&cx.ir, x)?, pinfo_of(&cx.ir, i_node)?);
        let (va, vb) = (dget(&cx.ir, xa, ALIGN).cloned().unwrap_or(Val::None), dget(&cx.ir, ia, ALIGN).cloned().unwrap_or(Val::None));
        if !cx.ir.eq(&va, &vb) {
            return Ok(false);
        }
    }
    if cx.hc.fmt_is("rtf") && cx.hc.on("rtfboldcolon")? && (rstrip(ts(&cx.ir, x)?).ends_with(':') && !rstrip(ts(&cx.ir, i_node)?).ends_with(':')) {
        return Ok(false);
    }
    Ok(true)
}
pub fn bold_run(cx: &mut Cx, seq: &[NId], i: usize, body_bold: bool, body_sz: f64) -> R<bool> {
    let st0 = style_of(&cx.ir, seq[i])?;
    let sz0 = size_f(&cx.ir, st0, body_sz)?;
    let (mut j, mut k) = (i, i);
    while j >= 1 && bold_run_member(cx, seq[j - 1], seq[i], body_bold, body_sz, sz0)? {
        j -= 1;
    }
    while k + 1 < seq.len() && bold_run_member(cx, seq[k + 1], seq[i], body_bold, body_sz, sz0)? {
        k += 1;
    }
    if k - j + 1 < 3 {
        return Ok(false);
    }
    let gap = crate::tir::sym::sym("gap");
    if cx.hc.fmt_in(&["docx", "doc", "rtf", "odt", "hwp", "hwpx"]) && cx.hc.on("brungap")? && seq[j + 1..k + 1].iter().any(|&x| cx.ir.gtruthy(x, gap)) {
        let part = (j + 1..k + 1).rev().find(|&n| cx.ir.gtruthy(seq[n], gap)).unwrap_or(0);
        if part <= i && k - part + 1 < 3 {
            if let Some(nx) = next_content(&cx.ir, seq, k)? {
                if !teq(&cx.ir, nx, "p")? || !dtruthy(&cx.ir, style_of(&cx.ir, nx)?, BOLD) {
                    return Ok(false);
                }
            }
        }
    }
    Ok(true)
}
pub fn repeat_title(ir: &Ir, seq: &[NId], i: usize) -> R<bool> {
    let key = py_lower(&sub_const(srx(S::_NORM_W), ts(ir, seq[i])?, "")?)?;
    if key.is_empty() || ir.gtruthy(seq[i], LIST) || ir.gtruthy(seq[i], COLS) {
        return Ok(false);
    }
    match rstrip(ts(ir, seq[i])?).chars().last() {
        Some(':' | '\u{ff1a}') => return Ok(false),
        Some(_) => {}
        None => return bail("repeat_title: blank"),
    }
    let (mut n, mut between) = (0, true);
    for (k, &x) in seq.iter().enumerate() {
        if !teq(ir, x, "p")? || !dtruthy(ir, style_of(ir, x)?, BOLD) {
            continue;
        }
        if py_lower(&sub_const(srx(S::_NORM_W), ts(ir, x)?, "")?)? != key {
            between = true;
            continue;
        }
        let ok = match next_content(ir, seq, k)? {
            Some(nx) => between && teq(ir, nx, "p")? && !(clen(strip(ts(ir, nx)?)) < 60 && !ir.gtruthy(nx, LIST)),
            None => false,
        };
        if !ok {
            return Ok(false);
        }
        n += 1;
        between = false;
    }
    let under = dtruthy(ir, style_of(ir, seq[i])?, crate::tir::sym::sym("underline"));
    Ok(n >= if under { 2 } else { 3 })
}
pub fn lbl_transp(ir: &Ir, x: NId) -> R<bool> {
    if teq(ir, x, "p")? {
        return Ok(strip(ts(ir, x)?).is_empty());
    }
    if teq(ir, x, "table")? {
        let cells = rows_cells(ir, x)?;
        if cells.is_empty() {
            return Ok(false);
        }
        for &c in &cells {
            if !cell_blank(ir, c)? {
                return Ok(false);
            }
        }
        return Ok(true);
    }
    Ok(false)
}
fn lbl_member(cx: &mut Cx, x: NId, i_node: NId, body_bold: bool, body_sz: f64, sz0: f64) -> R<bool> {
    let st = style_of(&cx.ir, x)?;
    if cx.hc.fmt_is("rtf") && cx.hc.on("rtfboldcolon")? && teq(&cx.ir, x, "p")? && (rstrip(ts(&cx.ir, x)?).ends_with(':') && !rstrip(ts(&cx.ir, i_node)?).ends_with(':')) {
        return Ok(false);
    }
    let k = ks();
    if !(teq(&cx.ir, x, "p")? && dtruthy(&cx.ir, st, BOLD) && !body_bold && (size_f(&cx.ir, st, body_sz)? - sz0).abs() < 0.3 && !cx.ir.gtruthy(x, LIST) && !cx.ir.gtruthy(x, IN_CELL)) {
        return Ok(false);
    }
    if cx.ir.gtruthy(x, OUTLINE) || cx.ir.gtruthy(x, k.inh_outline) || cx.ir.gtruthy(x, k.xf_outline) {
        return Ok(false);
    }
    let l = clen(strip(&sub_ws(ts(&cx.ir, x)?)));
    Ok(0 < l && l <= 80)
}
pub fn lbl_run(cx: &mut Cx, seq: &[NId], i: usize, body_bold: bool, body_sz: f64) -> R<Option<&'static str>> {
    let st0 = style_of(&cx.ir, seq[i])?;
    let sz0 = size_f(&cx.ir, st0, body_sz)?;
    let me = seq[i];
    if !lbl_member(cx, me, me, body_bold, body_sz, sz0)? {
        return Ok(None);
    }
    let (mut prev, mut nxt) = (0, 0);
    let mut j = i as i64 - 1;
    while j >= 0 {
        let x = seq[j as usize];
        if lbl_member(cx, x, me, body_bold, body_sz, sz0)? {
            prev += 1;
        } else if !lbl_transp(&cx.ir, x)? {
            break;
        }
        j -= 1;
    }
    let mut any = false;
    for &x in &seq[..((j + 1) as usize).min(seq.len())] {
        if (teq(&cx.ir, x, "p")? && !strip(ts(&cx.ir, x)?).is_empty()) || (teq(&cx.ir, x, "table")? && !lbl_transp(&cx.ir, x)?) {
            any = true;
            break;
        }
    }
    if !any {
        return Ok(None);
    }
    let mut j = i + 1;
    while j < seq.len() {
        let x = seq[j];
        if lbl_member(cx, x, me, body_bold, body_sz, sz0)? {
            nxt += 1;
        } else if !lbl_transp(&cx.ir, x)? {
            break;
        }
        j += 1;
    }
    if prev + nxt + 1 < 3 || prev + nxt + 1 > 4 {
        return Ok(None);
    }
    if j >= seq.len() {
        return Ok(None);
    }
    let e = seq[j];
    if !(teq(&cx.ir, e, "table")? || rx::is_match(srx(147), tor(&cx.ir, e)?)?) {
        return Ok(None);
    }
    Ok(Some(if nxt == 0 { "last" } else { "mid" }))
}
pub fn bold_run_numbered(cx: &mut Cx, seq: &[NId], i: usize, body_bold: bool, body_sz: f64) -> R<bool> {
    let st0 = style_of(&cx.ir, seq[i])?;
    let sz0 = size_f(&cx.ir, st0, body_sz)?;
    let bold = |cx: &Cx, x: NId| -> R<bool> {
        let st = style_of(&cx.ir, x)?;
        Ok(teq(&cx.ir, x, "p")? && dtruthy(&cx.ir, st, BOLD) && !body_bold && (size_f(&cx.ir, st, body_sz)? - sz0).abs() < 0.3)
    };
    let (mut j, mut k) = (i, i);
    while j >= 1 && bold(cx, seq[j - 1])? {
        j -= 1;
    }
    while k + 1 < seq.len() && bold(cx, seq[k + 1])? {
        k += 1;
    }
    let mut mem: Vec<String> = vec![];
    for &x in &seq[j..=k] {
        let t = ts(&cx.ir, x)?;
        if !strip(t).is_empty() {
            mem.push(strip(&sub_nl(t)).to_string());
        }
    }
    let mut ms = vec![];
    for x in &mem {
        ms.push(rmatch(srx(S::SECNUM_RE), x)?.is_some());
    }
    let mut toks: Vec<String> = vec![];
    for (x, m) in mem.iter().zip(ms.iter()) {
        if *m {
            let mm = rmatch(srx(149), x)?.ok_or_else(|| Bail("149 none".into()))?;
            toks.push(mm.group(1).unwrap_or_default());
        }
    }
    let me_t = sub_nl(ts(&cx.ir, seq[i])?);
    let me = strip(&me_t);
    let me5 = head(me, 5);
    let mut set = std::collections::HashSet::new();
    for t in &toks {
        set.insert(t.as_str());
    }
    Ok(rmatch(srx(S::SECNUM_RE), me)?.is_some()
        && rx::is_search(srx(150), me5)?
        && toks.len() as f64 >= 0.6 * mem.len() as f64
        && set.len() == toks.len()
        && toks.len() >= 3
        && mem.iter().all(|x| clen(x) <= 120))
}
pub fn bhead_style_ok(cx: &mut Cx, b: NId, seq: &[NId], i: usize, branks: &HashMap<String, i64>) -> R<bool> {
    let Some(nxt) = next_content(&cx.ir, seq, i)? else { return Ok(false) };
    if tin(&cx.ir, nxt, &["table", "figure", "eq"])? {
        return Ok(true);
    }
    if !teq(&cx.ir, nxt, "p")? {
        return Ok(false);
    }
    let (a, c) = (style_of(&cx.ir, b)?, style_of(&cx.ir, nxt)?);
    let asz = match dget(&cx.ir, a, SIZE) {
        None => 0.0,
        Some(v) => num_val(v)?,
    };
    let csz = match dget(&cx.ir, c, SIZE) {
        None => 0.0,
        Some(v) => num_val(v)?,
    };
    if asz >= csz + 0.5 || (dtruthy(&cx.ir, a, BOLD) && !dtruthy(&cx.ir, c, BOLD)) {
        return Ok(true);
    }
    if dtruthy(&cx.ir, a, FONT) && dtruthy(&cx.ir, c, FONT) {
        let fa = dget(&cx.ir, a, FONT).cloned().unwrap();
        let fc = dget(&cx.ir, c, FONT).cloned().unwrap();
        if !cx.ir.eq(&fa, &fc) && asz >= csz && nonws_len(ts(&cx.ir, b)?) <= 16 {
            return Ok(true);
        }
    }
    let m1 = rmatch(srx(S::BULLET_RE), ts(&cx.ir, b)?)?;
    let m2 = rmatch(srx(S::BULLET_RE), ts(&cx.ir, nxt)?)?;
    if cx.hc.on("tlhead")? && cx.hc.fmt_in(&["hwp", "hwpx"]) && m1.is_some() && m2.is_none() && rx::is_match(srx(S::_CIRC_ENUM), ts(&cx.ir, nxt)?)? {
        let m1r = m1.as_ref().unwrap();
        let bt = tor(&cx.ir, b)?;
        if !rx::is_search(srx(S::_TL_CLAUSE), tail_from(bt, m1r.end(0)))? {
            return Ok(true);
        }
    }
    if let (Some(m1), Some(m2)) = (&m1, &m2) {
        let (g1, g2) = (m1.group(1).unwrap_or_default(), m2.group(1).unwrap_or_default());
        if g1 != g2 {
            let r1 = branks.get(&g1).copied().unwrap_or(0);
            let r2 = branks.get(&g2).copied().unwrap_or(0);
            let (pa, pn) = (pinfo_of(&cx.ir, b)?, pinfo_of(&cx.ir, nxt)?);
            let l1 = match dget(&cx.ir, pa, LEFT) {
                None => 0.0,
                Some(v) => num_val(v)?,
            };
            let l2 = match dget(&cx.ir, pn, LEFT) {
                None => 0.0,
                Some(v) => num_val(v)?,
            };
            return Ok(r2 > r1 || l2 > l1);
        }
    }
    Ok(false)
}

fn f_next_content(cx: &mut Cx, a: &[Val]) -> R<Val> {
    let seq = seq_arg(&cx.ir, arg(a, 0)?)?;
    let i = int_arg(arg(a, 1)?)?;
    if i < 0 {
        return bail("neg i");
    }
    Ok(opt_node(next_content(&cx.ir, &seq, i as usize)?))
}
fn f_next_is_table(cx: &mut Cx, a: &[Val]) -> R<Val> {
    let seq = seq_arg(&cx.ir, arg(a, 0)?)?;
    let i = int_arg(arg(a, 1)?)?;
    if i < 0 {
        return bail("neg i");
    }
    Ok(Val::Bool(next_is_table(&cx.ir, &seq, i as usize)?))
}
fn f_arrow_led(cx: &mut Cx, a: &[Val]) -> R<Val> {
    let _ = cx;
    Ok(Val::Bool(arrow_led(&str_arg(arg(a, 0)?)?)))
}
fn f_is_heading_text(cx: &mut Cx, a: &[Val]) -> R<Val> {
    let t = str_arg(arg(a, 0)?)?;
    let maxlen = match a.get(1) {
        Some(v) => int_arg(v)?,
        None => 80,
    };
    let sent_ok = match a.get(2) {
        Some(Val::Bool(b)) => *b,
        None => false,
        _ => return bail("sent_ok type"),
    };
    if maxlen < 0 {
        return bail("maxlen");
    }
    Ok(Val::Bool(is_heading_text(cx, &t, maxlen as usize, sent_ok)?))
}
fn f_auth_ok(cx: &mut Cx, a: &[Val]) -> R<Val> {
    let _ = cx;
    let t = match arg(a, 0)? {
        Val::None => Rc::from(""),
        v => str_arg(v)?,
    };
    Ok(Val::Bool(auth_ok(&t)?))
}
fn f_outkv2_ok(cx: &mut Cx, a: &[Val]) -> R<Val> {
    let t = str_arg(arg(a, 0)?)?;
    Ok(Val::Bool(outkv2_ok(cx, &t)?))
}
fn f_tph_ok(cx: &mut Cx, a: &[Val]) -> R<Val> {
    let b = node(arg(a, 0)?)?;
    let t = str_arg(arg(a, 1)?)?;
    Ok(Val::Bool(tph_ok(cx, b, &t)?))
}
fn f_ulsub_ok(cx: &mut Cx, a: &[Val]) -> R<Val> {
    let b = node(arg(a, 0)?)?;
    let t = match arg(a, 1)? {
        Val::None => Rc::from(""),
        v => str_arg(v)?,
    };
    Ok(Val::Bool(ulsub_ok(&cx.ir, b, &t)?))
}
fn f_label_colon(cx: &mut Cx, a: &[Val]) -> R<Val> {
    let _ = cx;
    Ok(Val::Bool(label_colon(&str_arg(arg(a, 0)?)?)?))
}
fn f_bhead_kv(cx: &mut Cx, a: &[Val]) -> R<Val> {
    let r = str_arg(arg(a, 0)?)?;
    Ok(Val::Bool(bhead_kv(cx, &r)?))
}
fn f_kv_nested(cx: &mut Cx, a: &[Val]) -> R<Val> {
    let r = str_arg(arg(a, 0)?)?;
    Ok(Val::Bool(kv_nested(cx, &r)?))
}
fn f_count_norm(cx: &mut Cx, a: &[Val]) -> R<Val> {
    let paras = seq_arg(&cx.ir, arg(a, 0)?)?;
    let key = str_arg(arg(a, 1)?)?;
    let cap = int_arg(arg(a, 2)?)?;
    Ok(Val::Int(count_norm(&cx.ir, &paras, &key, cap)?))
}
fn f_att_divider(cx: &mut Cx, a: &[Val]) -> R<Val> {
    let seq = seq_arg(&cx.ir, arg(a, 0)?)?;
    let i = int_arg(arg(a, 1)?)?;
    let one = str_arg(arg(a, 2)?)?;
    if i < 0 || i as usize >= seq.len() {
        return bail("i range");
    }
    Ok(Val::Bool(att_divider(&cx.ir, &seq, i as usize, &one)?))
}
fn f_att_listcont(cx: &mut Cx, a: &[Val]) -> R<Val> {
    let seq = seq_arg(&cx.ir, arg(a, 0)?)?;
    let i = int_arg(arg(a, 1)?)?;
    let one = str_arg(arg(a, 2)?)?;
    if i < 0 || i as usize > seq.len() {
        return bail("i range");
    }
    Ok(Val::Bool(att_listcont(&cx.ir, &seq, i as usize, &one)?))
}
fn f_toc_group(cx: &mut Cx, a: &[Val]) -> R<Val> {
    let seq = seq_arg(&cx.ir, arg(a, 0)?)?;
    let i = int_arg(arg(a, 1)?)?;
    if i < 0 || i as usize > seq.len() {
        return bail("i range");
    }
    Ok(Val::Bool(toc_group(&cx.ir, &seq, i as usize)?))
}
fn f_sumbox_run(cx: &mut Cx, a: &[Val]) -> R<Val> {
    let seq = seq_arg(&cx.ir, arg(a, 0)?)?;
    let i = int_arg(arg(a, 1)?)?;
    let mk = str_arg(arg(a, 2)?)?;
    let cands = seq_arg(&cx.ir, arg(a, 3)?)?;
    if i < 0 || i as usize >= seq.len() {
        return bail("i range");
    }
    Ok(Val::Bool(sumbox_run(&cx.ir, &seq, i as usize, &mk, &cands)?))
}
fn f_in_note_block(cx: &mut Cx, a: &[Val]) -> R<Val> {
    let seq = seq_arg(&cx.ir, arg(a, 0)?)?;
    let i = int_arg(arg(a, 1)?)?;
    if i < 0 || i as usize >= seq.len() {
        return bail("i range");
    }
    Ok(Val::Bool(in_note_block(&cx.ir, &seq, i as usize)?))
}
fn f_lstparent_dec(cx: &mut Cx, a: &[Val]) -> R<Val> {
    let seq = seq_arg(&cx.ir, arg(a, 0)?)?;
    let i = int_arg(arg(a, 1)?)?;
    let one = str_arg(arg(a, 2)?)?;
    let b = node(arg(a, 3)?)?;
    if i < 0 || i as usize >= seq.len() {
        return bail("i range");
    }
    let chain = cx.hc.on("lpchain")?;
    Ok(Val::Bool(lstparent_dec(&cx.ir, &seq, i as usize, &one, b, chain)?))
}
fn f_tbl_sizes_le(cx: &mut Cx, a: &[Val]) -> R<Val> {
    let t = node(arg(a, 0)?)?;
    let lim = num_val(arg(a, 1)?)?;
    Ok(Val::Bool(tbl_sizes_le(&cx.ir, t, lim)?))
}
fn f_empty_after(cx: &mut Cx, a: &[Val]) -> R<Val> {
    let seq = seq_arg(&cx.ir, arg(a, 0)?)?;
    let i = int_arg(arg(a, 1)?)?;
    if i < 0 || i as usize >= seq.len() {
        return bail("i range");
    }
    Ok(Val::Bool(empty_after(&cx.ir, &seq, i as usize)?))
}
fn f_angle_tag(cx: &mut Cx, a: &[Val]) -> R<Val> {
    let seq = seq_arg(&cx.ir, arg(a, 0)?)?;
    let i = int_arg(arg(a, 1)?)?;
    let sz = num_val(arg(a, 2)?)?;
    let bsz = num_val(arg(a, 3)?)?;
    if i < 0 || i as usize > seq.len() {
        return bail("i range");
    }
    Ok(Val::Bool(angle_tag(&cx.ir, &seq, i as usize, sz, bsz)?))
}
fn bool_arg(v: &Val) -> R<bool> {
    match v {
        Val::Bool(b) => Ok(*b),
        _ => bail("bool arg"),
    }
}
fn f_bold_run(cx: &mut Cx, a: &[Val]) -> R<Val> {
    let seq = seq_arg(&cx.ir, arg(a, 0)?)?;
    let i = int_arg(arg(a, 1)?)?;
    let bb = bool_arg(arg(a, 2)?)?;
    let bsz = num_val(arg(a, 3)?)?;
    if i < 0 || i as usize >= seq.len() {
        return bail("i range");
    }
    Ok(Val::Bool(bold_run(cx, &seq, i as usize, bb, bsz)?))
}
fn f_lbl_transp(cx: &mut Cx, a: &[Val]) -> R<Val> {
    let x = node(arg(a, 0)?)?;
    Ok(Val::Bool(lbl_transp(&cx.ir, x)?))
}
fn f_lbl_run(cx: &mut Cx, a: &[Val]) -> R<Val> {
    let seq = seq_arg(&cx.ir, arg(a, 0)?)?;
    let i = int_arg(arg(a, 1)?)?;
    let bb = bool_arg(arg(a, 2)?)?;
    let bsz = num_val(arg(a, 3)?)?;
    if i < 0 || i as usize >= seq.len() {
        return bail("i range");
    }
    Ok(match lbl_run(cx, &seq, i as usize, bb, bsz)? {
        Some(s) => vstr(s),
        None => Val::None,
    })
}
fn f_bold_run_numbered(cx: &mut Cx, a: &[Val]) -> R<Val> {
    let seq = seq_arg(&cx.ir, arg(a, 0)?)?;
    let i = int_arg(arg(a, 1)?)?;
    let bb = bool_arg(arg(a, 2)?)?;
    let bsz = num_val(arg(a, 3)?)?;
    if i < 0 || i as usize >= seq.len() {
        return bail("i range");
    }
    Ok(Val::Bool(bold_run_numbered(cx, &seq, i as usize, bb, bsz)?))
}
fn branks_arg(ir: &Ir, v: Option<&Val>) -> R<HashMap<String, i64>> {
    let mut m = HashMap::new();
    match v {
        None | Some(Val::None) => {}
        Some(Val::Node(n)) => {
            for (k, x) in ir.nodes[*n as usize].items.iter() {
                match x {
                    Val::Int(r) => {
                        m.insert(name(*k).to_string(), *r);
                    }
                    _ => return bail("branks value"),
                }
            }
        }
        _ => return bail("branks type"),
    }
    Ok(m)
}
fn f_bhead_style_ok(cx: &mut Cx, a: &[Val]) -> R<Val> {
    let b = node(arg(a, 0)?)?;
    let seq = seq_arg(&cx.ir, arg(a, 1)?)?;
    let i = int_arg(arg(a, 2)?)?;
    let br = branks_arg(&cx.ir, a.get(3))?;
    if i < 0 || i as usize >= seq.len() {
        return bail("i range");
    }
    Ok(Val::Bool(bhead_style_ok(cx, b, &seq, i as usize, &br)?))
}
fn f_script_of(cx: &mut Cx, a: &[Val]) -> R<Val> {
    let _ = cx;
    Ok(match script_of(&str_arg(arg(a, 0)?)?) {
        1 => vstr("rtl"),
        2 => vstr("latin"),
        _ => Val::None,
    })
}
fn f_script_flip(cx: &mut Cx, a: &[Val]) -> R<Val> {
    let _ = cx;
    Ok(Val::Bool(script_flip(&str_arg(arg(a, 0)?)?, &str_arg(arg(a, 1)?)?)))
}
fn f_epub_nothead(cx: &mut Cx, a: &[Val]) -> R<Val> {
    let _ = cx;
    Ok(Val::Bool(epub_nothead(&str_arg(arg(a, 0)?)?)?))
}

#[path = "fam_f2b_loop.rs"]
pub mod cand_loop_mod;

pub const FNS: &[(&str, F)] = &[
    ("infer_cands_loop", cand_loop_mod::f_cand_loop),
    ("_next_content", f_next_content),
    ("_next_is_table", f_next_is_table),
    ("_arrow_led", f_arrow_led),
    ("_is_heading_text", f_is_heading_text),
    ("_auth_ok", f_auth_ok),
    ("_outkv2_ok", f_outkv2_ok),
    ("_tph_ok", f_tph_ok),
    ("_ulsub_ok", f_ulsub_ok),
    ("_label_colon", f_label_colon),
    ("_bhead_kv", f_bhead_kv),
    ("_kv_nested", f_kv_nested),
    ("_count_norm", f_count_norm),
    ("_count_norm0", f_count_norm),
    ("_att_divider", f_att_divider),
    ("_att_listcont", f_att_listcont),
    ("_toc_group", f_toc_group),
    ("_sumbox_run", f_sumbox_run),
    ("_in_note_block", f_in_note_block),
    ("_lstparent_dec", f_lstparent_dec),
    ("_tbl_sizes_le", f_tbl_sizes_le),
    ("_empty_after", f_empty_after),
    ("_angle_tag", f_angle_tag),
    ("_bold_run", f_bold_run),
    ("_lbl_transp", f_lbl_transp),
    ("_lbl_run", f_lbl_run),
    ("_bold_run_numbered", f_bold_run_numbered),
    ("_bhead_style_ok", f_bhead_style_ok),
    ("_script_of", f_script_of),
    ("_script_flip", f_script_flip),
    ("_epub_nothead", f_epub_nothead),
];

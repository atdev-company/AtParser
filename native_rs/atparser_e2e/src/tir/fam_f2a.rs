// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use super::api::*;
use super::ir::*;
use super::rx::{self, Rx};
use super::rxdata::structure as S;
use super::sym::*;
use super::F;
use crate::structure::rtm::arrow_name;
use crate::structure::tables::{ISLOWER, ISUPPER};
use crate::util::{is_space, lstrip, py_int, strip, Bail, R};
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

fn srx(i: usize) -> Rx {
    Rx(S::PATS, i)
}
const SZ_TITLE: f64 = 1.15;
const HNUM_FAMS: [&str; 6] = ["dec", "han", "roman", "circd", "jang", "jeol"];

#[derive(Clone, Copy, Debug)]
pub struct CandCfg {
    pub slides: bool,
    pub semantic_outline: bool,
    pub size_ratio: f64,
}

pub struct InferCx {
    pub blocks: LId,
    pub body_sz: f64,
    pub body_bold: bool,
    pub body_font: Val,
    pub cfg: CandCfg,
    pub seq: Vec<NId>,
    pub paras: Vec<NId>,
    pub branks: Vec<(String, usize)>,
    pub numsib: Vec<(NId, Val, String)>,
    pub numhead: Vec<(NId, String, String)>,
    pub inhhead: Vec<(NId, Val, String)>,
    pub claus: std::collections::HashSet<NId>,
    pub explicit: Vec<NId>,
    pub expl_ok: bool,
    pub tph: bool,
    pub eauth: bool,
    pub hauth: bool,
    pub lh_n: Vec<(Val, bool, [i64; 2])>,
    pub first_p: Option<NId>,
    pub title_p: Option<NId>,
    pub hc_boxtitle: bool,
    pub hc_boxhead: bool,
    pub hnum_fams: Vec<&'static str>,
    pub box_of: HashMap<NId, NId>,
    pub box_order: Vec<NId>,
    pub faq_ids: HashSet<NId>,
    pub faq: bool,
    pub epauth: bool,
    pub epfirst: usize,
}

pub fn ro_dict(ir: &Ir, b: NId, k: Sym) -> R<Option<NId>> {
    match ir.get(b, k) {
        None | Some(Val::None) => Ok(None),
        Some(Val::Node(s)) => {
            if ir.len(*s) == 0 {
                Ok(None)
            } else {
                Ok(Some(*s))
            }
        }
        Some(v) => {
            if ir.truthy(v) {
                bail("dict type")
            } else {
                Ok(None)
            }
        }
    }
}
pub fn dget<'a>(ir: &'a Ir, d: Option<NId>, k: Sym) -> Option<&'a Val> {
    d.and_then(|n| ir.get(n, k))
}
pub fn dtruthy(ir: &Ir, d: Option<NId>, k: Sym) -> bool {
    match dget(ir, d, k) {
        Some(v) => ir.truthy(v),
        None => false,
    }
}
pub fn size_of(ir: &Ir, d: Option<NId>, dflt: f64) -> R<f64> {
    match dget(ir, d, SIZE) {
        None => Ok(dflt),
        Some(v) => numf(v),
    }
}
pub fn numval(v: &Val) -> R<f64> {
    match v {
        Val::Bool(b) => Ok(*b as i64 as f64),
        Val::Int(i) if i.abs() <= (1i64 << 53) => Ok(*i as f64),
        Val::Float(f) if !f.is_nan() => Ok(*f),
        _ => bail("numval"),
    }
}
pub fn is_t(ir: &Ir, b: NId, s: &str) -> R<bool> {
    t_eq(ir, &Val::Node(b), s)
}
pub fn txt_or<'a>(ir: &'a Ir, b: NId) -> R<&'a str> {
    match ir.get(b, TEXT) {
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
pub fn list_info(ir: &Ir, b: NId) -> R<Option<NId>> {
    match ir.get(b, LIST) {
        None => Ok(None),
        Some(Val::Node(n)) => Ok(Some(*n)),
        _ => bail("list type"),
    }
}
pub fn sub58(s: &str) -> String {
    if !s.contains('\n') {
        return s.to_string();
    }
    let cs: Vec<char> = s.chars().collect();
    let mut out = String::with_capacity(s.len());
    let mut i = 0;
    while i < cs.len() {
        if is_space(cs[i]) {
            let mut j = i;
            let mut nl = false;
            while j < cs.len() && is_space(cs[j]) {
                nl |= cs[j] == '\n';
                j += 1;
            }
            if nl {
                out.push(' ');
            } else {
                out.extend(cs[i..j].iter());
            }
            i = j;
        } else {
            out.push(cs[i]);
            i += 1;
        }
    }
    out
}
pub fn one_of(s: &str) -> String {
    strip(&sub58(s)).to_string()
}
fn inr(t: &[(u32, u32)], u: u32) -> bool {
    t.binary_search_by(|&(a, b)| if u < a { std::cmp::Ordering::Greater } else if u > b { std::cmp::Ordering::Less } else { std::cmp::Ordering::Equal }).is_ok()
}
pub fn is_upper1(c: &str) -> bool {
    matches!(c.chars().next(), Some(ch) if c.chars().count() == 1 && inr(ISUPPER, ch as u32))
}
pub fn is_lower1(c: &str) -> bool {
    matches!(c.chars().next(), Some(ch) if c.chars().count() == 1 && inr(ISLOWER, ch as u32))
}
pub fn first_char_str(s: &str) -> &str {
    match s.char_indices().nth(1) {
        Some((i, _)) => &s[..i],
        None => s,
    }
}
pub fn first_islower(s: &str) -> bool {
    let f = first_char_str(s);
    !f.is_empty() && is_lower1(f)
}
pub fn num_family_name(t: &str) -> R<Option<&'static str>> {
    const FAMS: [&str; 14] = ["pyeon", "jang", "jeol", "gwan", "jo", "roman", "dec2", "dec3", "dec", "han", "paren", "hanparen", "circ", "circd"];
    let t = strip(t);
    for (k, f) in FAMS.iter().enumerate() {
        if rx::is_match(srx(6 + k), t)? {
            return Ok(Some(f));
        }
    }
    Ok(None)
}
pub fn hkey(v: &Val, out: &mut String) -> R<()> {
    use std::fmt::Write;
    match v {
        Val::None => out.push_str("N;"),
        Val::Bool(b) => out.push_str(if *b { "i1;" } else { "i0;" }),
        Val::Int(i) => {
            let _ = write!(out, "i{};", i);
        }
        Val::Float(f) => {
            if f.is_nan() {
                return bail("nan key");
            }
            if f.fract() == 0.0 && f.abs() < 9.0e15 {
                let _ = write!(out, "i{};", *f as i64);
            } else {
                let _ = write!(out, "f{};", f.to_bits());
            }
        }
        Val::Str(s) => {
            let _ = write!(out, "s{}:{};", s.len(), s);
        }
        Val::Tuple(t) => {
            out.push('(');
            for x in t.iter() {
                hkey(x, out)?;
            }
            out.push(')');
        }
        _ => return bail("unhashable"),
    }
    Ok(())
}
pub fn hk(v: &Val) -> R<String> {
    let mut s = String::new();
    hkey(v, &mut s)?;
    Ok(s)
}

pub fn seq_of(ir: &Ir, blocks: LId, out: &mut Vec<NId>) -> R<()> {
    for v in ir.list(blocks) {
        let b = node(v)?;
        if t_eq(ir, v, "box")? {
            let k = ir.req_list(b, KIDS)?;
            seq_of(ir, k, out)?;
        } else {
            out.push(b);
        }
    }
    Ok(())
}
pub fn next_content(ir: &Ir, seq: &[NId], i: usize) -> R<Option<NId>> {
    for &x in seq.iter().skip(i + 1) {
        if is_t(ir, x, "p")? && strip(ir.str_or(x, TEXT, "")?).is_empty() {
            continue;
        }
        return Ok(Some(x));
    }
    Ok(None)
}
pub fn bullet_ranks(ir: &Ir, seq: &[NId]) -> R<Vec<(String, usize)>> {
    let mut info: Vec<(String, f64, usize)> = vec![];
    for (i, &b) in seq.iter().enumerate() {
        if !is_t(ir, b, "p")? {
            continue;
        }
        let text = ir.str_or(b, TEXT, "")?;
        let Some(m) = rx::search(srx(S::BULLET_RE), text)? else { continue };
        if m.start(0) != 0 {
            return bail("bullet not anchored");
        }
        let mk = m.group(1).ok_or_else(|| Bail("group".into()))?;
        let pi = ro_dict(ir, b, PINFO)?;
        let left = match dget(ir, pi, LEFT) {
            None => 0.0,
            Some(v) => numf(v)?,
        };
        match info.iter().position(|e| e.0 == mk) {
            None => info.push((mk, left, i)),
            Some(k) => {
                if left < info[k].1 {
                    info[k].1 = left;
                }
            }
        }
    }
    let mut ord: Vec<usize> = (0..info.len()).collect();
    ord.sort_by(|&a, &b| info[a].1.partial_cmp(&info[b].1).unwrap().then(info[a].2.cmp(&info[b].2)));
    Ok(ord.iter().enumerate().map(|(r, &k)| (info[k].0.clone(), r)).collect())
}
pub fn tph_ok(cx: &mut Cx, b: NId, text: &str) -> R<bool> {
    if !cx.hc.fmt_is("pptx") || !cx.ir.gtruthy(b, SLIDE_TITLE) || cx.ir.gtruthy(b, IMPLICIT_TITLE) {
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
pub fn secdot(cx: &mut Cx, t: &str) -> R<bool> {
    if !cx.hc.on("rtfsecdot")? {
        return Ok(false);
    }
    let Some(m) = rx::fullmatch(srx(S::_SECDOT_RE), t)? else { return Ok(false) };
    let g = m.group(1).ok_or_else(|| Bail("group".into()))?;
    let words: Vec<&str> = g.split(is_space).filter(|x| !x.is_empty()).collect();
    let w: Vec<&&str> = words.iter().filter(|x| clen(x) > 3).collect();
    if !(words.len() <= 9 && !w.is_empty()) {
        return Ok(false);
    }
    let up = w.iter().filter(|x| is_upper1(first_char_str(x))).count();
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
pub fn outkv2_ok(cx: &mut Cx, t: &str) -> R<bool> {
    let t = strip(t);
    let Some(m) = rx::search(srx(112), t)? else { return Ok(false) };
    if m.start(0) != 0 {
        return bail("outkv2 not anchored");
    }
    let g = m.group(1).ok_or_else(|| Bail("group".into()))?;
    if clen(t) > 100 || clen(&g) < 12 || crate::util::split_ws_count(&g) < 2 {
        return Ok(false);
    }
    let t2 = t.replacen(':', " -", 1).replacen('：', " -", 1);
    is_heading_text(cx, &t2, 100, true)
}
pub fn arrow_led(t: &str) -> bool {
    let c = first_char_str(lstrip(t));
    match c.chars().next() {
        Some(ch) => arrow_name(ch),
        None => false,
    }
}

pub fn cued_of(ir: &Ir, b: NId, body_sz: f64, body_bold: bool) -> R<bool> {
    let st = ro_dict(ir, b, STYLE)?;
    if ir.gtruthy(b, MAIL_HEAD) || ir.gtruthy(b, LEAD_LABEL) {
        return Ok(true);
    }
    if size_of(ir, st, body_sz)? >= body_sz * 1.05 {
        return Ok(true);
    }
    Ok(dtruthy(ir, st, BOLD) && !body_bold)
}
fn faq_q(ir: &Ir, seq: &[NId], body_sz: f64, body_bold: bool, i: usize, b: NId) -> R<bool> {
    let st = ro_dict(ir, b, STYLE)?;
    let t = one_of(ir.str_or(b, TEXT, "")?);
    let nx = next_content(ir, seq, i)?;
    if !(dtruthy(ir, st, BOLD) && !body_bold) {
        return Ok(false);
    }
    let Some(nx) = nx else { return Ok(false) };
    if !is_t(ir, nx, "p")? {
        return Ok(false);
    }
    let ns = ro_dict(ir, nx, STYLE)?;
    let ssz = size_of(ir, st, body_sz)?;
    if !(ssz >= size_of(ir, ns, body_sz)? - 0.25) {
        return Ok(false);
    }
    let n = clen(&t);
    if !(8 <= n && n <= 200) || !rx::is_search(srx(193), &t)? || ir.gtruthy(b, LIST) || ir.gtruthy(b, IN_CELL) {
        return Ok(false);
    }
    if dtruthy(ir, ns, BOLD) {
        return Ok(false);
    }
    let nsz0 = size_of(ir, ns, 0.0)?;
    Ok(!(nsz0 > ssz + 0.25))
}

impl InferCx {
    pub fn cued(&self, ir: &Ir, b: NId) -> R<bool> {
        cued_of(ir, b, self.body_sz, self.body_bold)
    }
    pub fn odthk_ok(&self, ir: &Ir, b: NId) -> R<bool> {
        let t = strip(txt_or(ir, b)?);
        if rx::is_search(srx(190), t)? {
            return Ok(false);
        }
        let Some(j) = self.seq.iter().position(|x| *x == b) else { return Ok(false) };
        let Some(n) = next_content(ir, &self.seq, j)? else { return Ok(false) };
        Ok(is_t(ir, n, "p")? && !ir.gtruthy(n, OUTLINE) && !ir.gtruthy(n, INH_OUTLINE) && !ir.gtruthy(n, LIST) && clen(strip(txt_or(ir, n)?)) > clen(t))
    }
    pub fn snm(&self, cx: &mut Cx, b: NId) -> R<bool> {
        let t = strip(txt_or(&cx.ir, b)?).to_string();
        Ok(cx.ir.gtruthy(b, SHEET_NAME) && cx.hc.on_cfg("sheetnumname")? && cx.hc.fmt_in(&["xls", "xlsx", "ods"]) && !t.is_empty() && clen(&t) <= 60 && rx::is_search(srx(111), &t)?)
    }
    pub fn longh_ok(&self, cx: &mut Cx, b: NId) -> R<bool> {
        let t = one_of(cx.ir.req_str(b, TEXT)?);
        let st = ro_dict(&cx.ir, b, STYLE)?;
        let sz = dget(&cx.ir, st, SIZE).cloned().unwrap_or(Val::None);
        let bold = dtruthy(&cx.ir, st, BOLD);
        let Some(c) = self.lh_get(&cx.ir, &sz, bold)? else { return Ok(false) };
        let n = clen(&t);
        Ok(self.cued(&cx.ir, b)? && 150 < n && n <= 400 && c[0] >= 2 && c[1] <= c[0] && is_heading_text(cx, &t, 400, true)?)
    }
    fn lh_get(&self, ir: &Ir, sz: &Val, bold: bool) -> R<Option<[i64; 2]>> {
        for e in &self.lh_n {
            if lh_key_eq(ir, &e.0, sz)? && e.1 == bold {
                return Ok(Some(e.2));
            }
        }
        Ok(None)
    }
    pub fn box_title(&self, ir: &Ir, b: NId, i: usize, one: &str, st: Option<NId>, handled: bool) -> R<Option<&'static str>> {
        let Some(&box_) = self.box_of.get(&b) else { return Ok(None) };
        if clen(one) > 80
            || rx::is_search(srx(S::SENT_END), one)?
            || rx::is_match(srx(S::NOTE_RE), one)?
            || rx::is_match(srx(S::BULLET_RE), one)?
            || arrow_led(one) || super::fam_f2b::pointing_led(one) && handled
            || rx::is_match(srx(S::KV_RE), one)?
            || rx::is_search(srx(192), one)?
            || ir.gtruthy(b, BANNER)
        {
            return Ok(None);
        }
        let mut kids: Vec<NId> = vec![];
        for k in ir.nodes_of(ir.req_list(box_, KIDS)?)? {
            if is_t(ir, k, "p")? && strip(ir.str_or(k, TEXT, "")?).is_empty() {
                continue;
            }
            kids.push(k);
        }
        if kids.is_empty() || kids[0] != b {
            return Ok(None);
        }
        let sz = size_of(ir, st, self.body_sz)?;
        if kids.len() == 1 {
            let nx = next_content(ir, &self.seq, i)?;
            if self.hc_boxtitle && matches!(ir.get(box_, FROM), Some(Val::Str(s)) if &**s == "table1x1") {
                if let Some(nx) = nx {
                    if t_in(ir, &Val::Node(nx), &["p", "table", "figure"])? && sz >= self.body_sz - 1.0 && (!S::boxcue() || st.is_some_and(|s| ir.gtruthy(s, crate::tir::sym::sym("bold"))) || sz >= self.body_sz + 0.5) {
                        let mut other = false;
                        if is_t(ir, nx, "p")? {
                            if let Some(&nb) = self.box_of.get(&nx) {
                                other = matches!(ir.get(nb, FROM), Some(Val::Str(s)) if &**s == "table1x1") && ir.list(ir.req_list(nb, KIDS)?).len() == 1;
                            }
                        }
                        if !other {
                            return Ok(Some("s-boxtitle"));
                        }
                    }
                }
            }
            return Ok(None);
        }
        let nx = kids[1];
        if !self.hc_boxhead || !is_t(ir, nx, "p")? || one.chars().filter(|c| !is_space(*c)).count() > 30 {
            return Ok(None);
        }
        let ns = ro_dict(ir, nx, STYLE)?;
        let nsz = size_of(ir, ns, self.body_sz)?;
        if ((dtruthy(ir, st, BOLD) && !dtruthy(ir, ns, BOLD) && sz >= nsz - 0.25) || sz >= nsz + 0.9) && clen(ir.str_or(nx, TEXT, "")?) > clen(one) {
            return Ok(Some("s-boxhead"));
        }
        Ok(None)
    }
}
fn lh_key_eq(ir: &Ir, a: &Val, b: &Val) -> R<bool> {
    let ok = |v: &Val| matches!(v, Val::None | Val::Int(_) | Val::Float(_));
    if !ok(a) || !ok(b) {
        return bail("lh key type");
    }
    Ok(ir.eq(a, b))
}

fn env_phcue_off() -> R<bool> {
    match std::env::var_os("ATPARSER_PPTX_OFF") {
        None => Ok(false),
        Some(v) => match v.to_str() {
            Some(s) => Ok(s.split(',').any(|x| x == "phcue")),
            None => bail("env non-utf8"),
        },
    }
}

struct NsGroup {
    outlines: Vec<Val>,
    fams: Vec<Option<&'static str>>,
    n: i64,
}

pub fn infer_cands_pre(cx: &mut Cx, blocks: LId, body_sz: f64, body_bold: bool, body_font: Val, cc: CandCfg) -> R<InferCx> {
    let mut ic = InferCx {
        blocks,
        body_sz,
        body_bold,
        body_font,
        cfg: cc,
        seq: vec![],
        paras: vec![],
        branks: vec![],
        numsib: vec![],
        numhead: vec![],
        inhhead: vec![],
        claus: Default::default(),
        explicit: vec![],
        expl_ok: false,
        tph: false,
        eauth: false,
        hauth: false,
        lh_n: vec![],
        first_p: None,
        title_p: None,
        hc_boxtitle: false,
        hc_boxhead: false,
        hnum_fams: vec![],
        box_of: HashMap::new(),
        box_order: vec![],
        faq_ids: HashSet::new(),
        faq: false,
        epauth: false,
        epfirst: 0,
    };
    seq_of(&cx.ir, blocks, &mut ic.seq)?;
    for &b in &ic.seq {
        if is_t(&cx.ir, b, "p")? {
            ic.paras.push(b);
        }
    }
    ic.branks = if cx.hc.on_cfg("markrank")? && cx.hc.fmt_in(&["hwp", "hwpx"]) { super::p1_hwp::ranks_vec(&cx.ir, &ic.seq)? } else { bullet_ranks(&cx.ir, &ic.seq)? };

    if cx.hc.on_cfg("numsib")? && (cx.hc.fmt_is("docx") || (cx.hc.fmt_is("rtf") && cx.hc.on_cfg("rtfnum")?)) {
        let mut idx: HashMap<String, usize> = HashMap::new();
        let mut groups: Vec<NsGroup> = vec![];
        for &b in &ic.paras {
            let ir = &cx.ir;
            if ir.gtruthy(b, OUTLINE) && ir.gtruthy(b, NKEY) && !ir.gtruthy(b, LIST) {
                let ol = ir.get(b, OUTLINE).cloned().unwrap();
                if !(numval(&ol)? <= 3.0) {
                    continue;
                }
                let nk = ir.get(b, NKEY).cloned().unwrap();
                let key = hk(&nk)?;
                let fam = num_family_name(ir.str_or(b, TEXT, "")?)?;
                let gi = *idx.entry(key).or_insert_with(|| {
                    groups.push(NsGroup { outlines: vec![], fams: vec![], n: 0 });
                    groups.len() - 1
                });
                let g = &mut groups[gi];
                if !g.outlines.iter().any(|o| ir.eq(o, &ol)) {
                    g.outlines.push(ol);
                }
                if !g.fams.contains(&fam) {
                    g.fams.push(fam);
                }
                g.n += 1;
            }
        }
        for i in 0..ic.seq.len() {
            let b = ic.seq[i];
            let ir = &cx.ir;
            if !is_t(ir, b, "p")? {
                continue;
            }
            let Some(li) = list_info(ir, b)? else { continue };
            if !ir.gtruthy(li, EXPLICIT) {
                continue;
            }
            if !ir.gtruthy(li, ORDERED) {
                continue;
            }
            let nk = ir.get(b, NKEY).cloned().unwrap_or(Val::None);
            let key = hk(&nk)?;
            let Some(&gi) = idx.get(&key) else { continue };
            let g = &groups[gi];
            if !(g.outlines.len() == 1 && g.n >= 2 && !ir.gtruthy(b, IN_CELL) && !ir.gtruthy(b, OUTLINE)) {
                continue;
            }
            let text = ir.str_or(b, TEXT, "")?;
            let one = one_of(text);
            let nx = next_content(ir, &ic.seq, i)?;
            if clen(&one) <= 50 && !rx::is_search(srx(S::SENT_END), &one)? && !rx::is_search(srx(183), &one)? && !text.contains('\n') {
                let nf = num_family_name(&one)?;
                if g.fams.contains(&nf) {
                    let second = match &nk {
                        Val::Tuple(t) => match t.get(1) {
                            Some(v) => ir.eq(v, &Val::Int(0)),
                            None => return bail("nkey index"),
                        },
                        Val::Str(s) => {
                            if clen(s) < 2 {
                                return bail("nkey index");
                            }
                            false
                        }
                        _ => return bail("nkey type"),
                    };
                    if second && !rx::is_match(srx(184), &one)? {
                        if let Some(nx) = nx {
                            if t_in(ir, &Val::Node(nx), &["p", "table", "figure"])? && !(is_t(ir, nx, "p")? && first_islower(ir.str_or(nx, TEXT, "")?)) {
                                ic.numsib.push((b, g.outlines[0].clone(), one));
                            }
                        }
                    }
                }
            }
        }
    }

    if cx.hc.on_cfg("numhead")? {
        struct Chain {
            last: i64,
            nk: Val,
            items: Vec<(usize, NId)>,
        }
        let mut chains: Vec<Chain> = vec![];
        for i in 0..ic.seq.len() {
            let b = ic.seq[i];
            let ir = &cx.ir;
            if !is_t(ir, b, "p")? || ir.gtruthy(b, OUTLINE) || ir.gtruthy(b, IN_CELL) {
                continue;
            }
            let ls = ro_dict(ir, b, LIST)?;
            let marker = match dget(ir, ls, MARKER) {
                None | Some(Val::None) => "",
                Some(Val::Str(s)) => strip(s),
                Some(v) => {
                    if ir.truthy(v) {
                        return bail("marker type");
                    }
                    ""
                }
            };
            let mm = rx::search(srx(185), marker)?;
            let mm = match mm {
                Some(m) if m.start(0) == 0 => Some(m),
                Some(_) => return bail("185 not anchored"),
                None => None,
            };
            let level_zero = match dget(ir, ls, LEVEL) {
                None => true,
                Some(v) => ir.eq(v, &Val::Int(0)),
            };
            if !(dtruthy(ir, ls, EXPLICIT) && dtruthy(ir, ls, ORDERED) && level_zero && mm.is_some()) {
                continue;
            }
            let g1 = mm.unwrap().group(1).ok_or_else(|| Bail("group".into()))?;
            let n = match py_int(&g1)? {
                Some(n) => n,
                None => return bail("int()"),
            };
            let nk = ir.get(b, NKEY).cloned().unwrap_or(Val::None);
            let mut ci = chains.iter().position(|c| c.last == n - 1 && ir.eq(&c.nk, &nk));
            if ci.is_none() && n == 1 {
                chains.push(Chain { last: 0, nk: nk.clone(), items: vec![] });
                ci = Some(chains.len() - 1);
            }
            if let Some(ci) = ci {
                chains[ci].last = n;
                chains[ci].items.push((i, b));
            }
        }
        for ch in &chains {
            if ch.items.len() < 3 {
                continue;
            }
            let mut good: Vec<(NId, String, bool, String)> = vec![];
            for &(i, b) in &ch.items {
                let ir = &cx.ir;
                let text = ir.str_or(b, TEXT, "")?;
                let mut one = one_of(text);
                let ls = ro_dict(ir, b, LIST)?;
                let mk = match dget(ir, ls, MARKER) {
                    None | Some(Val::None) => String::new(),
                    Some(Val::Str(s)) => strip(s).to_string(),
                    Some(v) => {
                        if ir.truthy(v) {
                            return bail("marker type");
                        }
                        String::new()
                    }
                };
                if !mk.is_empty() && one.starts_with(&mk) {
                    let rest: String = one.chars().skip(clen(&mk)).collect();
                    one = strip(&rest).to_string();
                }
                let nx = next_content(ir, &ic.seq, i)?;
                let n1 = clen(&one);
                let mut ok = 0 < n1 && n1 <= 60 && !rx::is_search(srx(S::SENT_END), &one)? && !rx::is_search(srx(183), &one)? && !text.contains('\n');
                if ok {
                    ok = match nx {
                        None => false,
                        Some(nx) => {
                            let nt = txt_or(ir, nx)?;
                            let nts = strip(nt);
                            if !(is_t(ir, nx, "p")? && !ir.gtruthy(nx, LIST) && !ir.gtruthy(nx, OUTLINE) && clen(nts) >= 20) {
                                false
                            } else {
                                !first_islower(nts)
                                    && !rx::is_match(srx(186), &one)?
                                    && !rx::is_search(srx(187), nts)?
                                    && (nt.chars().filter(|c| is_alpha_py(*c)).count() as f64) >= 0.5 * clen(nts) as f64
                            }
                        }
                    };
                }
                good.push((b, one, ok, mk));
            }
            let nok = good.iter().filter(|g| g.2).count();
            if (nok as f64) >= f64::max(3.0, 0.8 * good.len() as f64) {
                for (b, one, ok, mk) in good {
                    if ok {
                        ic.numhead.push((b, one, mk));
                    }
                }
            }
        }
    }

    if cx.hc.on_cfg("inhhead")? && cx.hc.fmt_is("odt") {
        let mut idx: HashMap<String, usize> = HashMap::new();
        let mut grp: Vec<Vec<NId>> = vec![];
        for &b in &ic.paras {
            let ir = &cx.ir;
            if ir.gtruthy(b, INH_OUTLINE) && !ir.gtruthy(b, OUTLINE) && !ir.gtruthy(b, IN_CELL) {
                let pi = ro_dict(ir, b, PINFO)?;
                let sn = dget(ir, pi, STYLE_NAME).cloned().unwrap_or(Val::None);
                let key = hk(&sn)?;
                let gi = *idx.entry(key).or_insert_with(|| {
                    grp.push(vec![]);
                    grp.len() - 1
                });
                grp[gi].push(b);
            }
        }
        let okl = |ir: &Ir, b: NId| -> R<bool> {
            let text = ir.str_or(b, TEXT, "")?;
            let one = one_of(text);
            let n = clen(&one);
            Ok(0 < n && n <= 100 && !strip(text).contains('\n') && !rx::is_search(srx(188), &one)? && !rx::is_search(srx(189), &one)?)
        };
        for bs in &grp {
            if bs.len() >= 2 {
                let mut cnt = 0usize;
                for &b in bs {
                    if okl(&cx.ir, b)? {
                        cnt += 1;
                    }
                }
                if (cnt as f64) >= 0.8 * bs.len() as f64 {
                    for &b in bs {
                        if okl(&cx.ir, b)? {
                            let ir = &cx.ir;
                            let io = ir.req(b, INH_OUTLINE)?.clone();
                            let one = one_of(ir.req_str(b, TEXT)?);
                            ic.inhhead.push((b, io, one));
                        }
                    }
                }
            }
        }
    }

    let mut explicit: Vec<NId> = ic.paras.iter().copied().filter(|b| cx.ir.gtruthy(*b, OUTLINE)).collect();
    let (bsz, bbold) = (body_sz, body_bold);
    if !explicit.is_empty() && cx.hc.on("listtitle")? {
        let cued = |ir: &Ir, b: NId| cued_of(ir, b, bsz, bbold);
        let ls = super::p1_decl::listed_titles(cx, &ic.seq, &explicit, &cued, bsz)?;
        for &b in &ls {
            let v = cx.ir.get(b, _AUTHLV).cloned().unwrap_or(Val::None);
            cx.ir.set(b, OUTLINE, v);
            cx.ir.pop(b, LIST);
        }
        explicit = ic.paras.iter().copied().filter(|b| cx.ir.gtruthy(*b, OUTLINE)).collect();
    }
    if !explicit.is_empty() && !cc.semantic_outline {
        let mut any = false;
        for &b in &explicit {
            if cued_of(&cx.ir, b, bsz, bbold)? {
                any = true;
                break;
            }
        }
        if any {
            let mut kcl: Vec<f64> = vec![];
            for &x in &explicit {
                if cued_of(&cx.ir, x, bsz, bbold)? {
                    let ol = match cx.ir.get(x, OUTLINE) {
                        Some(v) if cx.ir.truthy(v) => numval(v)?,
                        _ => 9.0,
                    };
                    kcl.push(ol);
                }
            }
            let cued = |ir: &Ir, b: NId| cued_of(ir, b, bsz, bbold);
            let un = cx.hc.on("uncuednum")?;
            let ntit = if un { super::p1_decl::numbered_titles(cx, &explicit, &ic.seq, &cued)? } else { Default::default() };
            let stit = if cx.hc.on("uncuedstand")? { super::p1_decl::standing_titles(cx, &explicit, &ic.seq, &cued)? } else { Default::default() };
            let claus = if un { super::p1_decl::clauses(cx, &explicit, &ic.seq)? } else { Default::default() };
            ic.claus = claus.clone();
            for &b in &explicit {
                if (ntit.contains(&b) || stit.contains(&b)) && !cued_of(&cx.ir, b, bsz, bbold)? {
                    continue;
                }
                let keep_gate = (cx.hc.on_cfg("hstylekeep")? && cx.hc.fmt_in(&["docx", "doc"])) || (cx.hc.on_cfg("odthkeep")? && cx.hc.fmt_is("odt"));
                let mut kept = false;
                if keep_gate && !cued_of(&cx.ir, b, bsz, bbold)? {
                    let ir = &cx.ir;
                    let pi = ro_dict(ir, b, PINFO)?;
                    let sname: &str = match dget(ir, pi, STYLE_NAME) {
                        None | Some(Val::None) => "",
                        Some(Val::Str(s)) => s,
                        Some(v) => {
                            if ir.truthy(v) {
                                return bail("style_name type");
                            }
                            ""
                        }
                    };
                    let mut c1 = rx::is_match(srx(191), sname)?;
                    if !c1 {
                        c1 = cx.hc.fmt_is("odt") && ir.gtruthy(b, _AUTHLV) && ic.odthk_ok(ir, b)?;
                    }
                    if c1 && !ir.gtruthy(b, IN_CELL) && !ir.gtruthy(b, LIST) {
                        let t = strip(txt_or(ir, b)?);
                        let n = clen(t);
                        if 2 <= n && n <= 60 && !strip(txt_or(ir, b)?).contains('\n') && !rx::is_search(srx(S::SENT_END), t)? && !(t.ends_with(':') || t.ends_with('：')) && !kcl.is_empty() {
                            let ol = match ir.get(b, OUTLINE) {
                                Some(v) if ir.truthy(v) => numval(v)?,
                                _ => 0.0,
                            };
                            let mn = kcl.iter().cloned().fold(f64::INFINITY, f64::min);
                            if ol > mn {
                                kept = true;
                            }
                        }
                    }
                }
                if kept {
                    continue;
                }
                if !cued_of(&cx.ir, b, bsz, bbold)? {
                    let ir = &cx.ir;
                    let mut slide_exempt = false;
                    if cc.slides && cx.hc.fmt_in(&["pptx", "ppt"]) && ir.gtruthy(b, SLIDE_TITLE) && (!ir.gtruthy(b, IMPLICIT_TITLE) || ir.gtruthy(b, _SLOTTL)) {
                        slide_exempt = !env_phcue_off()?;
                    }
                    if !slide_exempt {
                        cx.ir.pop(b, OUTLINE);
                    }
                }
            }
            explicit = explicit.into_iter().filter(|b| cx.ir.gtruthy(*b, OUTLINE)).collect();
        }
    }
    ic.explicit = explicit;

    ic.tph = cx.hc.on_cfg("titleph")?;
    ic.eauth = cx.hc.on_cfg("epubauth")? && cx.hc.fmt_is("epub");
    ic.hauth = cx.hc.on_cfg("htmlauth")? && cx.hc.fmt_is("html");
    ic.expl_ok = !ic.explicit.is_empty() && (ic.eauth || ic.hauth || {
        let mut cnt = 0usize;
        let expl = ic.explicit.clone();
        for &b in &expl {
            let ok = if cx.ir.gtruthy(b, MAIL_HEAD) {
                true
            } else if ic.snm(cx, b)? {
                true
            } else {
                let s1 = sub58(cx.ir.req_str(b, TEXT)?);
                let cu = ic.cued(&cx.ir, b)?;
                if is_heading_text(cx, &s1, 150, cu)? {
                    true
                } else if ic.tph && {
                    let s2 = sub58(cx.ir.req_str(b, TEXT)?);
                    tph_ok(cx, b, &s2)?
                } {
                    true
                } else if cx.hc.on_cfg("outkv2")? && ic.cued(&cx.ir, b)? {
                    let s3 = sub58(cx.ir.req_str(b, TEXT)?);
                    outkv2_ok(cx, &s3)?
                } else {
                    false
                }
            };
            if ok {
                cnt += 1;
            }
        }
        cnt as f64 >= 0.7 * ic.explicit.len() as f64
    });

    if cx.hc.on_cfg("odtlongh")? && cx.hc.fmt_is("odt") {
        let expl = ic.explicit.clone();
        for &b in &expl {
            let t = one_of(cx.ir.req_str(b, TEXT)?);
            let st = ro_dict(&cx.ir, b, STYLE)?;
            let sz = dget(&cx.ir, st, SIZE).cloned().unwrap_or(Val::None);
            let bold = dtruthy(&cx.ir, st, BOLD);
            let pos = {
                let mut p = None;
                for (k, e) in ic.lh_n.iter().enumerate() {
                    if lh_key_eq(&cx.ir, &e.0, &sz)? && e.1 == bold {
                        p = Some(k);
                        break;
                    }
                }
                match p {
                    Some(p) => p,
                    None => {
                        if !matches!(sz, Val::None | Val::Int(_) | Val::Float(_)) {
                            return bail("lh key type");
                        }
                        ic.lh_n.push((sz, bold, [0, 0]));
                        ic.lh_n.len() - 1
                    }
                }
            };
            let cu = ic.cued(&cx.ir, b)?;
            if is_heading_text(cx, &t, 150, cu)? {
                ic.lh_n[pos].2[0] += 1;
            } else if 150 < clen(&t) && clen(&t) <= 400 {
                ic.lh_n[pos].2[1] += 1;
            }
        }
    }

    {
        let ir = &cx.ir;
        let mut fp = None;
        for &x in &ic.paras {
            let role_ok = match ir.get(x, ROLE) {
                None => true,
                Some(Val::Str(s)) => &**s == "paragraph",
                Some(_) => false,
            };
            if role_ok && !strip(ir.str_or(x, TEXT, "")?).is_empty() && !ir.gtruthy(x, _MAST) && !ir.gtruthy(x, crate::tir::sym::sym("_office")) {
                fp = Some(x);
                break;
            }
        }
        ic.first_p = fp;
    }
    if let Some(fp) = ic.first_p {
        let ir = &cx.ir;
        let fs = ro_dict(ir, fp, STYLE)?;
        let mut mx: Option<f64> = None;
        for &x in &ic.paras {
            let role_ok = match ir.get(x, ROLE) {
                None => true,
                Some(Val::Str(s)) => &**s == "paragraph",
                Some(_) => false,
            };
            if role_ok {
                let st = ro_dict(ir, x, STYLE)?;
                let s = size_of(ir, st, 0.0)?;
                mx = Some(match mx {
                    Some(m) if m >= s => m,
                    _ => s,
                });
            }
        }
        let mx = mx.unwrap_or(0.0);
        let fsz = size_of(ir, fs, 0.0)?;
        let center = |ir: &Ir| -> R<bool> {
            let pi = ro_dict(ir, fp, PINFO)?;
            Ok(matches!(dget(ir, pi, ALIGN), Some(Val::Str(s)) if &**s == "CENTER"))
        };
        if fsz >= SZ_TITLE * body_sz && fsz >= mx - 0.01 && (dtruthy(ir, fs, BOLD) || center(ir)?) {
            ic.title_p = Some(fp);
        } else if cx.hc.ts && cx.hc.fmt_in(&["docx", "doc", "odt", "rtf", "hwp", "hwpx"]) && !ir.gtruthy(fp, LIST) && fsz >= 1.1 * body_sz && fsz >= body_sz + 1.5 && fsz >= mx - 0.01 && ic.paras.len() >= 5 && {
            let mut n = 0;
            for &x in &ic.paras {
                let st = ro_dict(ir, x, STYLE)?;
                if size_of(ir, st, 0.0)? >= fsz - 0.3 && !strip(ir.str_or(x, TEXT, "")?).is_empty() {
                    n += 1;
                }
            }
            n <= 2
        } {
            ic.title_p = Some(fp);
            cx.ir.set(fp, _TSZ, Val::Bool(true));
            let _ = head(cx.ir.req_str(fp, TEXT)?, 60);
        } else if mx >= SZ_TITLE * body_sz && cx.hc.on("titlefar")? {
            for &x in &ic.paras {
                let ir = &cx.ir;
                let role_ok = match ir.get(x, ROLE) {
                    None => true,
                    Some(Val::Str(s)) => &**s == "paragraph",
                    Some(_) => false,
                };
                if !role_ok || strip(ir.str_or(x, TEXT, "")?).is_empty() {
                    continue;
                }
                let st = ro_dict(ir, x, STYLE)?;
                if size_of(ir, st, 0.0)? >= mx - 0.01 {
                    let pi = ro_dict(ir, x, PINFO)?;
                    let center = matches!(dget(ir, pi, ALIGN), Some(Val::Str(s)) if &**s == "CENTER");
                    if (dtruthy(ir, st, BOLD) || center) && !ir.gtruthy(x, LIST) && !ir.gtruthy(x, IN_CELL) {
                        let mut n = 0;
                        for &y in &ic.paras {
                            let sy = ro_dict(ir, y, STYLE)?;
                            if size_of(ir, sy, 0.0)? >= mx - 0.3 && !strip(ir.str_or(y, TEXT, "")?).is_empty() {
                                n += 1;
                            }
                        }
                        if n <= 2 {
                            ic.title_p = Some(x);
                        }
                    }
                    break;
                }
                if super::p1_decl::prose(ir.str_or(x, TEXT, "")?)? || ir.gtruthy(x, _AUTHLV) {
                    break;
                }
            }
        }
    }
    if ic.title_p.is_none() && cx.hc.on_cfg("hwptitletab")? {
        let ir = &cx.ir;
        let mut tp = None;
        for &x in &ic.paras {
            if ir.gtruthy(x, _TABTITLE) && !strip(ir.str_or(x, TEXT, "")?).is_empty() {
                tp = Some(x);
                break;
            }
        }
        ic.title_p = tp;
        if let Some(t) = tp {
            if cx.hc.on_cfg("titlebox")? && size_of(&cx.ir, ro_dict(&cx.ir, t, STYLE)?, 0.0)? >= body_sz - 0.3 {
                cx.ir.set(t, _TSZ, Val::Bool(true));
            }
        }
    }
    let subj = ic.paras.iter().copied().find(|&x| cx.ir.gtruthy(x, crate::tir::sym::sym("_subject")));
    if let Some(sj) = subj {
        if ic.title_p != Some(sj) {
            ic.title_p = Some(sj);
            if size_of(&cx.ir, ro_dict(&cx.ir, sj, STYLE)?, 0.0)? >= body_sz - 0.3 {
                cx.ir.set(sj, _TSZ, Val::Bool(true));
            }
        }
    }
    ic.hc_boxtitle = cx.hc.on_cfg("boxtitle")? && !cc.slides;
    ic.hc_boxhead = cx.hc.on_cfg("boxhead")? && !cc.slides;
    ic.hnum_fams = HNUM_FAMS.to_vec();
    if cx.hc.on_cfg("circfont")? {
        ic.hnum_fams.push("circ");
    }

    fn boxes(ir: &Ir, bl: LId, bx: Option<NId>, map: &mut HashMap<NId, NId>, order: &mut Vec<NId>) -> R<()> {
        for v in ir.list(bl) {
            let x = node(v)?;
            if t_eq(ir, v, "box")? {
                boxes(ir, ir.req_list(x, KIDS)?, Some(x), map, order)?;
            } else if t_eq(ir, v, "p")? {
                if let Some(b) = bx {
                    if map.insert(x, b).is_none() {
                        order.push(x);
                    }
                }
            }
        }
        Ok(())
    }
    boxes(&cx.ir, blocks, None, &mut ic.box_of, &mut ic.box_order)?;

    let mut faq: HashSet<NId> = HashSet::new();
    for i in 0..ic.seq.len() {
        let b = ic.seq[i];
        if is_t(&cx.ir, b, "p")? && faq_q(&cx.ir, &ic.seq, body_sz, body_bold, i, b)? {
            faq.insert(b);
        }
    }
    if cx.hc.fmt_is("epub") && cx.hc.on_cfg("epubplainsz")? {
        let ir = &cx.ir;
        let mut na = 0usize;
        let mut np = 0usize;
        for &x in &ic.seq {
            if is_t(ir, x, "p")? && ir.gtruthy(x, OUTLINE) {
                na += 1;
            }
        }
        for &x in &ic.seq {
            if is_t(ir, x, "p")? && !ir.gtruthy(x, OUTLINE) {
                let st = ro_dict(ir, x, STYLE)?;
                if !dtruthy(ir, st, BOLD) && !ir.gtruthy(x, LIST) && !ir.gtruthy(x, IN_CELL) && size_of(ir, st, body_sz)? >= body_sz * cc.size_ratio {
                    let t = ir.str_or(x, TEXT, "")?;
                    if !strip(t).is_empty() && clen(t) <= 160 {
                        np += 1;
                    }
                }
            }
        }
        ic.epauth = na >= 3 && np <= na;
        let mut ef = 0;
        for (j, &x) in ic.seq.iter().enumerate() {
            if is_t(ir, x, "p")? && ir.gtruthy(x, OUTLINE) {
                ef = j;
                break;
            }
        }
        ic.epfirst = ef;
    }
    if faq.len() < 3 || !cx.hc.on_cfg("boldfaq")? || !cx.hc.fmt_in(&["docx", "doc", "odt", "rtf"]) {
        faq.clear();
    }
    ic.faq = !faq.is_empty();
    ic.faq_ids = faq;
    Ok(ic)
}

pub fn is_alpha_py(c: char) -> bool {
    if c.is_ascii() {
        c.is_ascii_alphabetic()
    } else {
        let u = c as u32;
        crate::structure::tables::ALPHA.binary_search_by(|&(a, b)| if u < a { std::cmp::Ordering::Greater } else if u > b { std::cmp::Ordering::Less } else { std::cmp::Ordering::Equal }).is_ok()
    }
}

fn arg<'a>(a: &'a [Val], i: usize) -> R<&'a Val> {
    a.get(i).ok_or_else(|| Bail("missing arg".into()))
}
fn argstr<'a>(a: &'a [Val], i: usize) -> R<&'a str> {
    match arg(a, i)? {
        Val::Str(s) => Ok(s),
        _ => bail("expected str"),
    }
}
fn f_tph_ok(cx: &mut Cx, a: &[Val]) -> R<Val> {
    let b = node(arg(a, 0)?)?;
    let t = argstr(a, 1)?.to_string();
    Ok(Val::Bool(tph_ok(cx, b, &t)?))
}
fn f_secdot(cx: &mut Cx, a: &[Val]) -> R<Val> {
    let t = argstr(a, 0)?.to_string();
    Ok(Val::Bool(secdot(cx, &t)?))
}
fn f_is_heading_text(cx: &mut Cx, a: &[Val]) -> R<Val> {
    let t = argstr(a, 0)?.to_string();
    let maxlen = match a.get(1) {
        None => 80,
        Some(Val::Int(i)) if *i >= 0 => *i as usize,
        _ => return bail("maxlen"),
    };
    let sent_ok = match a.get(2) {
        None => false,
        Some(Val::Bool(b)) => *b,
        _ => return bail("sent_ok"),
    };
    Ok(Val::Bool(is_heading_text(cx, &t, maxlen, sent_ok)?))
}
fn f_outkv2_ok(cx: &mut Cx, a: &[Val]) -> R<Val> {
    let t = argstr(a, 0)?.to_string();
    Ok(Val::Bool(outkv2_ok(cx, &t)?))
}
fn f_arrow_led(_cx: &mut Cx, a: &[Val]) -> R<Val> {
    Ok(Val::Bool(arrow_led(argstr(a, 0)?)))
}
fn f_bullet_ranks(cx: &mut Cx, a: &[Val]) -> R<Val> {
    let seq = cx.ir.nodes_of(list_id(arg(a, 0)?)?)?;
    let r = bullet_ranks(&cx.ir, &seq)?;
    let items: Vec<(Sym, Val)> = r.iter().map(|(k, v)| (sym(k), Val::Int(*v as i64))).collect();
    Ok(Val::Node(cx.ir.new_node(items)))
}
fn f_next_content(cx: &mut Cx, a: &[Val]) -> R<Val> {
    let seq = cx.ir.nodes_of(list_id(arg(a, 0)?)?)?;
    let i = match arg(a, 1)? {
        Val::Int(i) if *i >= 0 => *i as usize,
        _ => return bail("i"),
    };
    Ok(match next_content(&cx.ir, &seq, i)? {
        Some(n) => Val::Node(n),
        None => Val::None,
    })
}

fn nodes_list(ir: &mut Ir, ns: &[NId]) -> Val {
    Val::List(ir.node_list(ns))
}
fn opt_node(n: Option<NId>) -> Val {
    match n {
        Some(x) => Val::Node(x),
        None => Val::None,
    }
}
fn tup(v: Vec<Val>) -> Val {
    Val::Tuple(Rc::new(v))
}

fn f_infer_cands_pre(cx: &mut Cx, a: &[Val]) -> R<Val> {
    let blocks = list_id(arg(a, 0)?)?;
    let body_sz = numf(arg(a, 1)?)?;
    let body_bold = matches!(arg(a, 2)?, Val::Bool(true));
    let cc = CandCfg { slides: matches!(arg(a, 3)?, Val::Bool(true)), semantic_outline: matches!(arg(a, 4)?, Val::Bool(true)), size_ratio: numf(arg(a, 5)?)? };
    let ic = infer_cands_pre(cx, blocks, body_sz, body_bold, Val::None, cc)?;
    Ok(probe(cx, &ic)?)
}
fn f_infer_cands_pre_t(cx: &mut Cx, a: &[Val]) -> R<Val> {
    let blocks = list_id(arg(a, 0)?)?;
    let body_sz = numf(arg(a, 1)?)?;
    let body_bold = matches!(arg(a, 2)?, Val::Bool(true));
    let cc = CandCfg { slides: matches!(arg(a, 3)?, Val::Bool(true)), semantic_outline: matches!(arg(a, 4)?, Val::Bool(true)), size_ratio: numf(arg(a, 5)?)? };
    let ic = infer_cands_pre(cx, blocks, body_sz, body_bold, Val::None, cc)?;
    Ok(tup(vec![Val::Int(ic.seq.len() as i64), Val::Int(ic.paras.len() as i64), Val::Bool(ic.faq)]))
}
fn probe(cx: &mut Cx, ic: &InferCx) -> R<Val> {
    let mut out: Vec<Val> = vec![];
    out.push(nodes_list(&mut cx.ir, &ic.seq));
    out.push(nodes_list(&mut cx.ir, &ic.paras));
    out.push(tup(ic.branks.iter().map(|(k, v)| tup(vec![vstr(k), Val::Int(*v as i64)])).collect()));
    out.push(tup(ic.numsib.iter().map(|(b, o, s)| tup(vec![Val::Node(*b), o.clone(), vstr(s)])).collect()));
    out.push(tup(ic.numhead.iter().map(|(b, s, m)| tup(vec![Val::Node(*b), vstr(s), vstr(m)])).collect()));
    out.push(tup(ic.inhhead.iter().map(|(b, o, s)| tup(vec![Val::Node(*b), o.clone(), vstr(s)])).collect()));
    out.push(nodes_list(&mut cx.ir, &ic.explicit));
    out.push(Val::Bool(ic.expl_ok));
    out.push(tup(ic.lh_n.iter().map(|(s, b, c)| tup(vec![s.clone(), Val::Bool(*b), Val::Int(c[0]), Val::Int(c[1])])).collect()));
    out.push(opt_node(ic.first_p));
    out.push(opt_node(ic.title_p));
    out.push(Val::Bool(ic.hc_boxtitle));
    out.push(Val::Bool(ic.hc_boxhead));
    out.push(tup(ic.hnum_fams.iter().map(|s| vstr(s)).collect()));
    out.push(tup(ic.box_order.iter().map(|x| tup(vec![Val::Node(*x), Val::Node(ic.box_of[x])])).collect()));
    let fq: Vec<NId> = ic.seq.iter().copied().filter(|b| ic.faq_ids.contains(b)).collect();
    out.push(nodes_list(&mut cx.ir, &fq));
    out.push(Val::Bool(ic.faq));
    out.push(Val::Bool(ic.epauth));
    out.push(Val::Int(ic.epfirst as i64));
    out.push(Val::Bool(ic.tph));
    out.push(Val::Bool(ic.eauth));
    out.push(Val::Bool(ic.hauth));
    let mut cued = vec![];
    let mut odthk = vec![];
    let mut snm = vec![];
    let mut longh = vec![];
    let mut bt = vec![];
    let mut fq_q = vec![];
    for (i, &b) in ic.seq.iter().enumerate() {
        if !is_t(&cx.ir, b, "p")? {
            continue;
        }
        cued.push(Val::Bool(ic.cued(&cx.ir, b)?));
        odthk.push(Val::Bool(ic.odthk_ok(&cx.ir, b)?));
        snm.push(Val::Bool(ic.snm(cx, b)?));
        if cx.ir.has(b, TEXT) && matches!(cx.ir.get(b, TEXT), Some(Val::Str(_))) {
            longh.push(Val::Bool(ic.longh_ok(cx, b)?));
        } else {
            longh.push(Val::None);
        }
        let text = cx.ir.str_or(b, TEXT, "")?.to_string();
        let one = one_of(&text);
        let st = ro_dict(&cx.ir, b, STYLE)?;
        let handled = cx.hc.on("handled")?;
        bt.push(match ic.box_title(&cx.ir, b, i, &one, st, handled)? {
            Some(s) => vstr(s),
            None => Val::None,
        });
        fq_q.push(Val::Bool(faq_q(&cx.ir, &ic.seq, ic.body_sz, ic.body_bold, i, b)?));
    }
    out.push(tup(cued));
    out.push(tup(odthk));
    out.push(tup(snm));
    out.push(tup(longh));
    out.push(tup(bt));
    out.push(tup(fq_q));
    Ok(tup(out))
}

pub const FNS: &[(&str, F)] = &[
    ("_tph_ok", f_tph_ok),
    ("_secdot", f_secdot),
    ("_is_heading_text", f_is_heading_text),
    ("_outkv2_ok", f_outkv2_ok),
    ("_arrow_led", f_arrow_led),
    ("_bullet_ranks", f_bullet_ranks),
    ("_next_content", f_next_content),
    ("infer_cands_pre", f_infer_cands_pre),
    ("infer_cands_pre_t", f_infer_cands_pre_t),
];

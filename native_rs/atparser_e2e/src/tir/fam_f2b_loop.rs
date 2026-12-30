// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use crate::tir::api::*;
use crate::tir::ext_f2b::*;
use crate::tir::fam_f2b::*;
use crate::tir::ir::*;
use crate::tir::rx::{self, Rx};
use crate::tir::rxdata::structure as S;
use crate::tir::sym::*;
use crate::util::{rstrip, strip, Bail, R};
use std::collections::{HashMap, HashSet};

fn srx(i: usize) -> Rx {
    Rx(S::PATS, i)
}
const TOP_BULLETS: &str = "□■◆◇▣❏❑◼◻";
const BRK: &str = "<>〈〉[]【】《》≪≫() ";
const BRK2: &str = "<>〈〉[]【】《》 ";

pub struct Pre {
    pub seq: Vec<NId>,
    pub paras: Vec<NId>,
    pub branks: HashMap<String, i64>,
    pub body_sz: f64,
    pub body_bold: bool,
    pub body_font: Val,
    pub sz_ratio: f64,
    pub implicit_false: bool,
    pub explicit: Vec<NId>,
    pub expl_ok: bool,
    pub eauth: bool,
    pub hauth: bool,
    pub tph: bool,
    pub lh_n: Vec<(Option<f64>, bool, [i64; 2])>,
    pub title_p: Option<NId>,
    pub hc_boxtitle: bool,
    pub hc_boxhead: bool,
    pub hnum_fams: Vec<String>,
    pub box_of: HashMap<NId, NId>,
    pub faq_ids: HashSet<NId>,
    pub epauth: bool,
    pub epfirst: usize,
}

#[derive(Default)]
struct Cn {
    built: bool,
    cnt: HashMap<String, i64>,
    cur: HashMap<NId, String>,
}

struct Lp<'a> {
    cx: &'a mut Cx,
    p: &'a Pre,
    k: &'static Ks,
    cands: Vec<NId>,
    cn: Cn,
}

fn hinfo(ir: &mut Ir, items: Vec<(Sym, Val)>) -> Val {
    Val::Node(ir.new_node(items))
}

impl<'a> Lp<'a> {
    fn hc(&mut self, name: &str) -> R<bool> {
        self.cx.hc.on_cfg(name)
    }
    fn ir(&self) -> &Ir {
        &self.cx.ir
    }
    fn set_text(&mut self, b: NId, s: &str) -> R<()> {
        if self.cn.built {
            if let Some(old) = self.cn.cur.get(&b).cloned() {
                let new = norm_text_(s)?;
                *self.cn.cnt.entry(old).or_insert(0) -= 1;
                *self.cn.cnt.entry(new.clone()).or_insert(0) += 1;
                self.cn.cur.insert(b, new);
            }
        }
        self.cx.ir.set(b, TEXT, vstr(s));
        Ok(())
    }
    fn count_norm2(&mut self, key: &str) -> R<i64> {
        if !self.cn.built {
            let k = self.k;
            let mut cnt: HashMap<String, i64> = HashMap::new();
            let mut cur = HashMap::new();
            for &x in &self.p.paras {
                if self.cx.ir.gtruthy(x, k.tocnest) {
                    continue;
                }
                let t = self.cx.ir.str_or(x, TEXT, "")?;
                let v = norm_text_(t)?;
                *cnt.entry(v.clone()).or_insert(0) += 1;
                cur.insert(x, v);
            }
            self.cn = Cn { built: true, cnt, cur };
        }
        Ok((*self.cn.cnt.get(key).unwrap_or(&0)).min(2))
    }
    fn set_hinfo(&mut self, b: NId, src: &str, fam: Val) {
        let k = self.k;
        let h = hinfo(&mut self.cx.ir, vec![(SRC, vstr(src)), (k.fam, fam)]);
        self.cx.ir.set(b, HINFO, h);
    }
    fn cued(&self, b: NId) -> R<bool> {
        let k = self.k;
        let ir = self.ir();
        if ir.gtruthy(b, k.mail_head) || ir.gtruthy(b, k.lead_label) {
            return Ok(true);
        }
        let st = style_of(ir, b)?;
        if size_f(ir, st, self.p.body_sz)? >= self.p.body_sz * 1.05 {
            return Ok(true);
        }
        Ok(dtruthy(ir, st, BOLD) && !self.p.body_bold)
    }
    fn snm(&mut self, b: NId) -> R<bool> {
        let k = self.k;
        let (has, t) = {
            let ir = self.ir();
            let t = strip(tor(ir, b)?).to_string();
            (ir.gtruthy(b, k.sheet_name), t)
        };
        if !has {
            return Ok(false);
        }
        if !(self.hc("sheetnumname")? && self.cx.hc.fmt_in(&["xls", "xlsx", "ods"]) && !t.is_empty() && clen(&t) <= 60) {
            return Ok(false);
        }
        rx::is_search(srx(111), &t)
    }
    fn longh_ok(&mut self, b: NId) -> R<bool> {
        let t = strip(&sub_nl(self.ir().str_or(b, TEXT, "")?)).to_string();
        let st = style_of(self.ir(), b)?;
        let sz = match dget(self.ir(), st, SIZE) {
            None | Some(Val::None) => None,
            Some(v) => Some(numf(v)?),
        };
        let bold = dtruthy(self.ir(), st, BOLD);
        let ent = self.p.lh_n.iter().find(|e| e.0 == sz && e.1 == bold).map(|e| e.2);
        let Some(c) = ent else { return Ok(false) };
        if !(self.cued(b)? && 150 < clen(&t) && clen(&t) <= 400 && c[0] >= 2 && c[1] <= c[0]) {
            return Ok(false);
        }
        is_heading_text(self.cx, &t, 400, true)
    }
    fn box_title(&mut self, b: NId, i: usize, one: &str, st: Option<NId>, sz: f64) -> R<bool> {
        let k = self.k;
        let _ = k;
        let Some(&bx) = self.p.box_of.get(&b) else { return Ok(false) };
        if clen(one) > 80
            || rx::is_search(srx(S::SENT_END), one)?
            || rx::is_match(srx(S::NOTE_RE), one)?
            || rx::is_match(srx(S::BULLET_RE), one)?
            || arrow_led(one) || crate::tir::fam_f2b::pointing_led(one) && self.hc("handled")?
            || rx::is_match(srx(S::KV_RE), one)?
            || rx::is_search(srx(192), one)?
            || self.ir().gtruthy(b, BANNER)
        {
            return Ok(false);
        }
        let kids_l = self.ir().req_list(bx, KIDS)?;
        let mut kids = vec![];
        for kv in self.ir().list(kids_l).clone() {
            let kn = node(&kv)?;
            if !blank_p_(self.ir(), kn)? {
                kids.push(kn);
            }
        }
        if kids.is_empty() || kids[0] != b {
            return Ok(false);
        }
        let body_sz = self.p.body_sz;
        if kids.len() == 1 {
            let nx = next_content(self.ir(), &self.p.seq, i)?;
            if self.p.hc_boxtitle && matches!(self.ir().get(bx, FROM), Some(Val::Str(s)) if &**s == "table1x1") {
                if let Some(nx) = nx {
                    if tin_(self.ir(), nx, &["p", "table", "figure"])? && sz >= body_sz - 1.0 && (!self.hc("boxcue")? || st.is_some_and(|s| self.ir().gtruthy(s, crate::tir::sym::sym("bold"))) || sz >= body_sz + 0.5) {
                        let mut blocked = false;
                        if teq_(self.ir(), nx, "p")? {
                            if let Some(&nb) = self.p.box_of.get(&nx) {
                                if matches!(self.ir().get(nb, FROM), Some(Val::Str(s)) if &**s == "table1x1") {
                                    let kl = self.ir().req_list(nb, KIDS)?;
                                    blocked = self.ir().list(kl).len() == 1;
                                }
                            }
                        }
                        if !blocked {
                            return Ok(true);
                        }
                    }
                }
            }
            return Ok(false);
        }
        let nx = kids[1];
        if !self.p.hc_boxhead || !teq_(self.ir(), nx, "p")? || nonws_len(one) > 30 {
            return Ok(false);
        }
        let ns = style_of(self.ir(), nx)?;
        let nsz = size_f(self.ir(), ns, body_sz)?;
        let ir = self.ir();
        if ((dtruthy(ir, st, BOLD) && !dtruthy(ir, ns, BOLD) && sz >= nsz - 0.25) || sz >= nsz + 0.9) && clen(ir.str_or(nx, TEXT, "")?) > clen(one) {
            return Ok(true);
        }
        Ok(false)
    }
}
fn norm_text_(s: &str) -> R<String> {
    let r = sub_const(srx(S::_NORM_W), s, "")?;
    py_lower(&r)
}
fn blank_p_(ir: &Ir, x: NId) -> R<bool> {
    match ir.get(x, T) {
        Some(Val::Str(v)) if &**v == "p" => Ok(strip(ir.str_or(x, TEXT, "")?).is_empty()),
        Some(_) => Ok(false),
        None => bail("KeyError t"),
    }
}
fn teq_(ir: &Ir, x: NId, s: &str) -> R<bool> {
    match ir.get(x, T) {
        Some(Val::Str(v)) => Ok(&**v == s),
        Some(_) => Ok(false),
        None => bail("KeyError t"),
    }
}
fn tin_(ir: &Ir, x: NId, ss: &[&str]) -> R<bool> {
    match ir.get(x, T) {
        Some(Val::Str(v)) => Ok(ss.contains(&&**v)),
        Some(_) => Ok(false),
        None => bail("KeyError t"),
    }
}
fn list_dict(ir: &Ir, b: NId) -> R<Option<NId>> {
    match ir.get(b, LIST) {
        None => Ok(None),
        Some(Val::Node(n)) => Ok(Some(*n)),
        _ => bail("list type"),
    }
}
fn bm_g1(m: &Option<Mt>) -> Option<String> {
    m.as_ref().and_then(|m| m.group(1))
}
fn is_top(g: &str) -> bool {
    TOP_BULLETS.contains(g)
}

pub fn cand_loop(cx: &mut Cx, p: &Pre) -> R<Vec<NId>> {
    let k = ks();
    let mut lp = Lp { cx, p, k, cands: vec![], cn: Cn::default() };
    let seq = &p.seq;
    let body_sz = p.body_sz;
    let body_bold = p.body_bold;
    let n = seq.len();
    for i in 0..n {
        let b = seq[i];
        if !teq_(lp.ir(), b, "p")? {
            continue;
        }
        if role_not_paragraph_(lp.ir(), b) {
            let cap = role_is_(lp.ir(), b, "caption") && rx::is_match(srx(S::BRACKET_RE), lp.ir().str_or(b, TEXT, "")?)? && next_is_table(lp.ir(), seq, i)?;
            if !cap {
                continue;
            }
        }
        if lp.ir().gtruthy(b, k.cover) || lp.ir().gtruthy(b, k.mast) || (lp.ir().gtruthy(b, k.fwrow) && lp.hc("hwfullrowblk")?) {
            continue;
        }
        if lp.ir().gtruthy(b, k.formtitle) && !lp.ir().gtruthy(b, OUTLINE) {
            let ft = strip(&sub_nl(lp.ir().str_or(b, TEXT, "")?)).to_string();
            lp.set_text(b, &ft)?;
            lp.set_hinfo(b, "style", Val::None);
            lp.cands.push(b);
            continue;
        }
        if lp.hc("r153Bfigcap")? && lp.cx.hc.fmt_in(&["hwp", "hwpx"]) && !lp.ir().gtruthy(b, OUTLINE) && !lp.ir().gtruthy(b, LIST) && !lp.ir().gtruthy(b, IN_CELL) && rx::is_match(srx(S::BRACKET_RE), lp.ir().str_or(b, TEXT, "")?)? && !lp.ir().str_or(b, TEXT, "")?.trim_matches(crate::util::is_space).contains('\n') {
            let ir = lp.ir();
            let mut pv = None;
            for &x in seq[..i].iter().rev() {
                if !blank_p_(ir, x)? {
                    pv = Some(x);
                    break;
                }
            }
            let nx = next_content(ir, seq, i)?;
            let mut n2 = vec![];
            for &x in seq.iter().skip(i + 1) {
                if !blank_p_(ir, x)? {
                    n2.push(x);
                }
            }
            n2.truncate(2);
            let nt: String = match nx {
                Some(nx) if teq_(ir, nx, "p")? => strip(&sub_ws(ir.str_or(nx, TEXT, "")?)).to_string(),
                _ => String::new(),
            };
            let body = match nx {
                Some(nx) if teq_(ir, nx, "p")? => ir.gtruthy(nx, LIST) || rx::is_match(srx(S::BULLET_RE), tor(ir, nx)?)? || clen(&nt) >= 30 || rx::is_search(srx(S::SENT_END), &nt)?,
                _ => false,
            };
            if let Some(pv) = pv {
                if teq_(ir, pv, "figure")? && body {
                    let mut any = false;
                    for &x in &n2 {
                        if tin_(ir, x, &["table", "figure", "multi"])? {
                            any = true;
                            break;
                        }
                    }
                    if !any && !rx::is_match(srx(S::BRACKET_RE), ir.str_or(nx.unwrap(), TEXT, "")?)? {
                        let pp = ir.get(pv, PAGE).cloned();
                        let bp = ir.get(b, PAGE).cloned();
                        let pn = matches!(pp, None | Some(Val::None));
                        let bn = matches!(bp, None | Some(Val::None));
                        if pn || bn || ir.eq(&pp.unwrap(), &bp.unwrap()) {
                            continue;
                        }
                    }
                }
            }
        }
        if lp.ir().gtruthy(b, OUTLINE) && lp.hc("bfaceh")? && lp.cx.hc.fmt_in(&["docx", "doc", "odt", "rtf"]) && !lp.ir().gtruthy(b, LIST) && !lp.ir().gtruthy(b, IN_CELL) {
            let bs = style_of(lp.ir(), b)?;
            if !dtruthy(lp.ir(), bs, BOLD) && !body_bold && !p.explicit.is_empty() && p.explicit[0] != b {
                let fc = |ir: &Ir, x: NId| -> R<(f64, bool)> {
                    let st = style_of(ir, x)?;
                    Ok((round1(size_f(ir, st, body_sz)?)?, dtruthy(ir, st, BOLD)))
                };
                let f0 = fc(lp.ir(), b)?;
                let oth: Vec<NId> = p.explicit.iter().copied().filter(|&x| x != b).collect();
                let mut any_eq = false;
                for &x in &oth {
                    if fc(lp.ir(), x)? == f0 {
                        any_eq = true;
                        break;
                    }
                }
                if !any_eq && oth.len() >= 2 {
                    let mut all = true;
                    for &x in &oth {
                        let f = fc(lp.ir(), x)?;
                        if !(f.1 || f.0 > f0.0 + 0.25) {
                            all = false;
                            break;
                        }
                    }
                    if all {
                        continue;
                    }
                }
            }
        }
        if lp.hc("headfrag")? && lp.cx.hc.fmt_in(&["docx", "doc", "odt", "rtf"]) {
            let ft = strip(&sub_ws(lp.ir().str_or(b, TEXT, "")?)).to_string();
            if ft.chars().next().map(islower1).unwrap_or(false) && split_ws_n(&ft) <= 2 && ft.ends_with('.') && !lp.ir().gtruthy(b, LIST) {
                let ir = lp.ir();
                let mut pv = None;
                for &x in seq[..i].iter().rev() {
                    if !blank_p_(ir, x)? {
                        pv = Some(x);
                        break;
                    }
                }
                if let Some(pv) = pv {
                    if teq_(ir, pv, "p")? && !strip(ir.str_or(pv, TEXT, "")?).is_empty() && !rx::is_search(srx(194), strip(ir.req_str(pv, TEXT)?))? {
                        continue;
                    }
                }
            }
        }
        if lp.hc("odtcols")? && lp.cx.hc.fmt_is("odt") {
            let cols: Option<Vec<Val>> = match lp.ir().get(b, COLS) {
                None | Some(Val::None) => None,
                Some(Val::List(l)) => {
                    if lp.ir().list(*l).is_empty() {
                        None
                    } else {
                        Some(lp.ir().list(*l).clone())
                    }
                }
                Some(v) => {
                    if lp.ir().truthy(v) {
                        return bail("cols type");
                    }
                    None
                }
            };
            if let Some(cols) = cols {
                let ir = lp.ir();
                if cols.len() >= 2 && !ir.gtruthy(b, OUTLINE) && !ir.gtruthy(b, k.inh_outline) && !ir.gtruthy(b, IN_CELL) {
                    let or_empty = |v: &Val| -> R<String> {
                        match v {
                            Val::None => Ok(String::new()),
                            Val::Str(s) => Ok(s.to_string()),
                            x => {
                                if ir.truthy(x) {
                                    bail("col type")
                                } else {
                                    Ok(String::new())
                                }
                            }
                        }
                    };
                    let c0 = or_empty(&cols[0])?;
                    if !rx::is_match(srx(195), strip(&c0))? && !rx::is_search(srx(150), &c0)? {
                        let cl = or_empty(cols.last().unwrap())?;
                        if rx::is_full(srx(196), &cl)? == false {
                            continue;
                        }
                    }
                }
            }
        }
        {
            let ir = lp.ir();
            let mut skip = ir.gtruthy(b, TOCTAB_());
            if !skip && rx::is_search(srx(197), ir.str_or(b, TEXT, "")?)? {
                for j in [i as i64 - 1, i as i64 + 1] {
                    if j >= 0 && (j as usize) < n && ir.gtruthy(seq[j as usize], TOCTAB_()) {
                        skip = true;
                        break;
                    }
                }
            }
            if skip {
                continue;
            }
        }
        if lp.ir().gtruthy(b, crate::tir::sym::sym("_band")) && !lp.ir().gtruthy(b, OUTLINE) && !lp.ir().gtruthy(b, LIST) && Some(b) != p.title_p {
            let bt: String = strip(&sub_const(srx(58), lp.ir().req_str(b, TEXT)?, " ")?).to_string();
            let band = lp.ir().str_or(b, crate::tir::sym::sym("_band"), "")?.to_string();
            if band == "row" || band == "card" && crate::tir::p1_hwp::ends_page(lp.ir(), seq, i, !lp.cands.is_empty())? {
                continue;
            }
            if band == "title" && is_heading_text(lp.cx, &bt, 150, !bt.ends_with('.'))? && next_content(lp.ir(), seq, i)?.is_some() {
                lp.cx.ir.set(b, TEXT, vstr(&bt));
                let f = num_family_name(&bt)?.map_or(Val::None, vstr);
                lp.set_hinfo(b, "style", f);
                lp.cands.push(b);
                continue;
            }
        }
        let st = style_of(lp.ir(), b)?;
        let sz = size_f(lp.ir(), st, body_sz)?;
        let txt: String = lp.ir().req_str(b, TEXT)?.to_string();
        if lp.hc("hwpamend")? && lp.cx.hc.fmt_in(&["hwp", "hwpx"]) && !lp.ir().gtruthy(b, OUTLINE) && rx::is_match(srx(S::HWP_AMEND_RE), strip(&txt))? {
            continue;
        }
        if lp.hc("hwpcapnum")? && lp.cx.hc.fmt_in(&["hwp", "hwpx"]) && !lp.ir().gtruthy(b, OUTLINE) && rx::is_match(srx(S::HWP_CAPNUM_RE), strip(&txt))? {
            continue;
        }
        if lp.hc("anglecap")? && !(lp.hc("angleh")? && lp.cx.hc.fmt_in(&["hwp", "hwpx"])) && !lp.ir().gtruthy(b, OUTLINE) && rx::is_match(srx(S::ANGLE_CAP_RE), strip(&txt))? && (next_is_table(lp.ir(), seq, i)? || (lp.hc("anglecap2")? && rx::is_match(srx(S::ANGLE_ASCII_RE), strip(&txt))? && !rx::is_match(srx(S::ATTACH_RE), strip(&txt))?)) {
            continue;
        }
        if lp.ir().gtruthy(b, k.art) {
            lp.set_hinfo(b, "bold", vstr("jo"));
            lp.cands.push(b);
            continue;
        }
        if lp.ir().gtruthy(b, k.tocref) {
            let one0 = strip(&sub_nl(&txt)).to_string();
            lp.set_text(b, &one0)?;
            let f = num_family_name(&one0)?;
            lp.set_hinfo(b, "bold", fam_val_(f));
            lp.cands.push(b);
            continue;
        }
        if lp.ir().gtruthy(b, OUTLINE) && p.expl_ok {
            let one = sub_nl(&txt);
            let mut ok = lp.ir().gtruthy(b, k.mail_head);
            if !ok {
                ok = lp.snm(b)?;
            }
            if !ok {
                ok = p.eauth && auth_ok(&txt)?;
            }
            if !ok {
                ok = p.hauth && auth_ok(&txt)? && !rx::is_full(srx(198), strip(&txt))?;
            }
            if !ok {
                let c = lp.cued(b)?;
                ok = is_heading_text(lp.cx, &one, 150, c)?;
            }
            if !ok {
                ok = lp.hc("outkv")? && lp.cued(b)? && rx::is_match(srx(199), &one)? && {
                    let t2 = one.replacen(':', " -", 1).replacen('：', " -", 1);
                    is_heading_text(lp.cx, &t2, 150, true)?
                };
            }
            if !ok {
                ok = lp.hc("outkv2")? && lp.cued(b)? && outkv2_ok(lp.cx, &one)?;
            }
            if !ok {
                ok = p.tph && tph_ok(lp.cx, b, &one)?;
            }
            if !ok {
                ok = !p.lh_n.is_empty() && lp.longh_ok(b)?;
            }
            if ok {
                lp.set_text(b, &one)?;
                let lv = lp.ir().req(b, OUTLINE)?.clone();
                let h = hinfo(&mut lp.cx.ir, vec![(SRC, vstr("outline")), (LEVEL, lv)]);
                lp.cx.ir.set(b, HINFO, h);
                lp.cands.push(b);
                continue;
            }
        }
        if p.implicit_false {
            continue;
        }
        if lp.cx.hc.fmt_is("epub") && !lp.ir().gtruthy(b, OUTLINE) && lp.ir().gtruthy(b, k.toclink) && lp.hc("epubtoclink")? {
            continue;
        }
        if lp.cx.hc.fmt_is("epub") && !lp.ir().gtruthy(b, OUTLINE) && lp.hc("epubcap")? && epub_nothead(strip(&sub_nl(&txt)))? {
            continue;
        }
        if let Some(li) = list_dict(lp.ir(), b)? {
            if lp.ir().gtruthy(li, EXPLICIT) {
                let one0 = sub_nl(&txt);
                let nx = next_content(lp.ir(), seq, i)?;
                let lvl0 = matches!(lp.ir().get(li, LEVEL), Some(v) if eq_int_(lp.ir(), v, 0));
                if lvl0 && lp.ir().gtruthy(li, ORDERED) && dtruthy(lp.ir(), st, BOLD) && !body_bold && sz >= body_sz - 0.25 && clen(&one0) <= 80 && is_heading_text(lp.cx, &one0, 80, false)? && nx.is_some() && !bold_run(lp.cx, seq, i, body_bold, body_sz)? {
                    lp.set_text(b, &one0)?;
                    let f = num_family_name(&one0)?;
                    lp.set_hinfo(b, "bold", fam_val_(f));
                    lp.cands.push(b);
                    continue;
                }
                let marker_first: String = match lp.ir().get(li, MARKER) {
                    None | Some(Val::None) => String::new(),
                    Some(Val::Str(s)) => head(s, 1).to_string(),
                    Some(v) => {
                        if lp.ir().truthy(v) {
                            return bail("marker type");
                        }
                        String::new()
                    }
                };
                let pass = lp.hc("bheadlist")? && lvl0 && !lp.ir().gtruthy(li, ORDERED) && TOP_BULLETS.contains(marker_first.as_str()) && rx::is_match(srx(S::BULLET_RE), &one0)?;
                if !pass {
                    continue;
                }
            }
        }
        let one: String = sub_nl(&txt);
        let big = sz >= body_sz * p.sz_ratio || lp.ir().gtruthy(b, k.tsz);
        if lp.hc("tocitem")? && !lp.ir().gtruthy(b, LIST) && rx::is_match(srx(S::ANGLE_T_RE), &one)? && !one.starts_with("- ") && toc_group(lp.ir(), seq, i)? {
            let nt = format!("- {}", one);
            lp.set_text(b, &nt)?;
            let li = lp.cx.ir.new_node(vec![(LEVEL, Val::Int(0)), (ORDERED, Val::Bool(false)), (MARKER, vstr("-")), (k.strip_, Val::Bool(false)), (EXPLICIT, Val::Bool(true)), (k.note, Val::Bool(true)), (k.para, Val::Bool(true))]);
            lp.cx.ir.set(b, LIST, Val::Node(li));
            continue;
        }
        if lp.cands.is_empty() && lp.hc("titlelabel")? && rx::is_match(srx(S::TITLE_LABEL_RE), &one)? && clen(&one) <= 200 && !lp.ir().gtruthy(b, LIST) && !lp.ir().gtruthy(b, IN_CELL) {
            lp.set_text(b, &one)?;
            let h = hinfo(&mut lp.cx.ir, vec![(SRC, vstr("style")), (k.fam, Val::None), (k.titlelabel, Val::Bool(true))]);
            lp.cx.ir.set(b, HINFO, h);
            lp.cands.push(b);
            continue;
        }
        if lp.hc("msent")? && lp.cx.hc.fmt_in(&["hwp", "hwpx"]) && Some(b) != p.title_p && !lp.ir().gtruthy(b, OUTLINE) && !rx::is_match(srx(S::ATTACH_RE), &one)? && sz < body_sz * 1.05 {
            let mm = dmatch(MSENT_PAT, 0, &one)?;
            if let Some(mm) = mm {
                let g = mm.group(1).unwrap_or_default();
                if clen(&g) >= 50 || rx::is_search(srx(200), &g)? {
                    lp.cx.ir.set(b, k.msent, Val::Bool(true));
                    continue;
                }
            }
        }
        let maxlen: usize = if Some(b) == p.title_p {
            200
        } else if lp.ir().gtruthy(b, BANNER_()) && lp.hc("tabpart")? {
            150
        } else if lp.ir().gtruthy(b, k.merged_lines) {
            100
        } else if p.faq_ids.contains(&b) {
            200
        } else if big && align_is_(lp.ir(), b, "CENTER")? {
            120
        } else if lp.hc("ulsub")? && ulsub_ok(lp.ir(), b, &one)? {
            150
        } else {
            80
        };
        let sent_ok = p.faq_ids.contains(&b)
            || lp.ir().gtruthy(b, k.bnd)
            || (lp.cx.hc.ts && Some(b) == p.title_p)
            || (big && (!rx::is_search(srx(99), &one)? || (sz >= 1.5 * body_sz && clen(&one) <= 60 && !one.contains(". "))));
        if !is_heading_text(lp.cx, &one, maxlen, sent_ok)? {
            if dtruthy(lp.ir(), st, BOLD) && !body_bold && clen(&one) > 30 && rx::is_search(srx(S::NOMINAL_STMT), &one)? && num_family_name(&one)?.is_some() {
                lp.cx.ir.set(b, k.plain_line, Val::Bool(true));
            }
            continue;
        }
        let fam = num_family_name(&one)?;
        if fam.is_none() && {
            let nw = sub_const(srx(S::_NORM_W), &one, "")?;
            clen(&nw) <= 12
        } && !big
            && !any_caseless_alpha(&one)
            && {
                let key = py_lower(&sub_const(srx(S::_NORM_W), &one, "")?)?;
                lp.count_norm2(&key)? >= 2
            }
            && !(lp.cx.hc.fmt_in(&["docx", "doc", "rtf", "odt", "hwp", "hwpx"]) && lp.hc("hrepeatsub")? && dtruthy(lp.ir(), st, BOLD) && !body_bold && crate::tir::fam_f2b::repeat_title(lp.ir(), seq, i)?)
        {
            continue;
        }
        let fam_t = fam.is_some();
        let mut boldish = dtruthy(lp.ir(), st, BOLD) && !body_bold && (sz >= body_sz - 0.25 || (fam.map(|f| matches!(f, "dec" | "han" | "roman" | "circd" | "jang" | "jeol")).unwrap_or(false) && sz >= 0.9 * body_sz));
        if boldish && lp.ir().str_or(b, crate::tir::sym::sym("_band"), "")? == "label" && !rx::is_match(srx(S::BULLET_RE), &one)? {
            boldish = false;
        }
        if !boldish && lp.hc("bandhead")? && lp.ir().gtruthy(b, BANNER_()) && dtruthy(lp.ir(), st, BOLD) && !body_bold && sz >= 0.8 * body_sz {
            boldish = true;
        }
        let bandbb = lp.hc("bandbb")? && lp.ir().gtruthy(b, DEGBAND_()) && dtruthy(lp.ir(), st, BOLD) && sz >= 0.8 * body_sz && !lp.ir().gtruthy(b, IN_CELL) && lp.cx.hc.fmt_in(&["docx", "doc", "odt", "rtf"]);
        if !boldish && bandbb {
            boldish = true;
        }
        if !boldish && lp.hc("localbold")? && dtruthy(lp.ir(), st, BOLD) && !body_bold && !lp.ir().gtruthy(b, IN_CELL) && lp.cx.hc.fmt_in(&["docx", "doc", "odt", "rtf"]) {
            let nx = next_content(lp.ir(), seq, i)?;
            let ns = match nx {
                Some(x) => style_of(lp.ir(), x)?,
                None => None,
            };
            let ns_size: Option<f64> = match dget(lp.ir(), ns, SIZE) {
                None => None,
                Some(v) => Some(num_val_(v)?),
            };
            let cond1 = match nx {
                Some(x) => teq_(lp.ir(), x, "p")? && !dtruthy(lp.ir(), ns, BOLD) && ns_size.unwrap_or(0.0) > 0.0 && sz >= ns_size.unwrap() - 0.25 && sz >= 0.8 * body_sz,
                None => false,
            };
            if cond1 {
                if !(lp.hc("r13guards")? && rx::is_match(srx(201), &one)?) {
                    boldish = true;
                }
            } else if lp.hc("lbtable")? && nx.is_some() && teq_(lp.ir(), nx.unwrap(), "table")? && sz >= 0.6 * body_sz && clen(&one) <= 60 && !lp.ir().gtruthy(b, LIST) && !rx::is_search(srx(S::SENT_END), &one)? && tbl_sizes_le(lp.ir(), nx.unwrap(), sz + 0.25)? {
                boldish = true;
            }
        }
        if !boldish && body_bold && dtruthy(lp.ir(), st, BOLD) && lp.hc("bbhead")? && !lp.ir().gtruthy(b, IN_CELL) && !lp.ir().gtruthy(b, LIST) && clen(&one) <= 80 && sz >= body_sz - 0.25 && !rx::is_search(srx(S::SENT_END), &one)? {
            let nx = next_content(lp.ir(), seq, i)?;
            let c1 = match nx {
                Some(x) => {
                    let ns = style_of(lp.ir(), x)?;
                    tin_(lp.ir(), x, &["table", "figure"])? || (teq_(lp.ir(), x, "p")? && !dtruthy(lp.ir(), ns, BOLD))
                }
                None => false,
            };
            if nx.is_some() && c1 && lp.cx.hc.fmt_in(&["docx", "doc", "odt", "rtf"]) && !bold_run(lp.cx, seq, i, false, body_sz)? {
                boldish = true;
            } else if nx.is_some() && lp.hc("numboldrun")? && lp.cx.hc.fmt_in(&["docx", "doc", "odt", "rtf"]) && bold_run_numbered(lp.cx, seq, i, false, body_sz)? {
                boldish = true;
            }
        }
        let htmlish = lp.cx.hc.fmt_is("html") || lp.cx.hc.fmt_is("epub") && lp.hc("epubsty")? && {
            let ir = lp.ir();
            let mut any = false;
            for &x in seq.iter() {
                if teq_(ir, x, "p")? && ir.gtruthy(x, OUTLINE) {
                    any = true;
                    break;
                }
            }
            any
        };
        if lp.hc("htmlsty")? && htmlish && (big || boldish) && !fam_t && !lp.ir().gtruthy(b, OUTLINE) && !lp.ir().gtruthy(b, BANNER) && !lp.ir().gtruthy(b, BANNER_()) && !lp.ir().gtruthy(b, LIST) && !lp.ir().gtruthy(b, IN_CELL) && !lp.ir().gtruthy(b, k.tsz) && !lp.ir().gtruthy(b, k.cover) && !lp.ir().gtruthy(b, k.mast) && Some(b) != p.title_p {
            let ir = lp.ir();
            let mut first = None;
            for &x in seq.iter() {
                if teq_(ir, x, "p")? && !ir.gtruthy(x, OUTLINE) && !strip(tor(ir, x)?).is_empty() {
                    first = Some(x);
                    break;
                }
            }
            if let Some(f) = first {
                let links: Vec<Val> = match ir.get(f, LINKS) {
                    None | Some(Val::None) => vec![],
                    Some(Val::List(l)) => ir.list(*l).clone(),
                    Some(v) => {
                        if ir.truthy(v) {
                            return bail("links type");
                        }
                        vec![]
                    }
                };
                let mut first_none = false;
                if links.len() >= 2 {
                    let mut tot = 0usize;
                    for y in &links {
                        match y {
                            Val::List(yl) => match ir.list(*yl).first() {
                                Some(Val::Str(s)) => tot += clen(s),
                                _ => return bail("link item"),
                            },
                            Val::Tuple(t) => match t.first() {
                                Some(Val::Str(s)) => tot += clen(s),
                                _ => return bail("link item"),
                            },
                            _ => return bail("link item"),
                        }
                    }
                    let ft = tor(ir, f)?;
                    let stripped_len = ft.chars().filter(|c| !crate::util::is_space(*c)).count();
                    if tot as f64 >= 0.7 * stripped_len as f64 {
                        first_none = true;
                    }
                }
                if !first_none && b != f {
                    continue;
                }
                if first_none {
                    continue;
                }
            } else {
                continue;
            }
        }
        if lp.hc("lstparent")? && (lp.cx.hc.fmt_is("docx") || (lp.cx.hc.fmt_is("doc") && lp.hc("dllstparent")?)) && fam == Some("dec") && !big && (boldish || (dtruthy(lp.ir(), st, BOLD) && !body_bold)) && { let chain = lp.hc("lpchain")?; lstparent_dec(lp.ir(), seq, i, &one, b, chain)? } {
            lp.cx.ir.set(b, k.lp, Val::Bool(true));
            continue;
        }
        let mut bm = rmatch(srx(S::BULLET_RE), &one)?;
        if let Some(m) = &bm {
            if rmatch(srx(202), &m.group(1).unwrap_or_default())?.is_some() && (big || boldish) {
                bm = None;
            }
        }
        let attach = rx::is_match(srx(S::ATTACH_RE), &one)? && !rx::is_search(srx(99), &one)? && rx::findall_count(srx(203), &one)? < 2;
        if attach && lp.hc("attdiv")? && lp.cx.hc.fmt_in(&["hwp", "hwpx"]) && att_divider(lp.ir(), seq, i, &one)? {
            continue;
        }
        let att_br = attach && rx::is_match(srx(204), &one)? && next_content(lp.ir(), seq, i)?.is_some();
        if attach && lp.hc("attmark")? && lp.cx.hc.fmt_in(&["hwp", "hwpx"]) && !lp.ir().gtruthy(b, OUTLINE) && !lp.ir().gtruthy(b, LIST) && rx::is_match(srx(S::ATT_TAG_RE), &one)? && next_content(lp.ir(), seq, i)?.is_some() {
            lp.cx.ir.set(b, k.attmark, Val::Bool(true));
            continue;
        }
        let bm_len = bm.as_ref().map(|m| m.end(0)).unwrap_or(0);
        let g1 = bm_g1(&bm);
        let bm_some = bm.is_some();
        'chain: {
            if (big || boldish || lp.ir().gtruthy(b, BANNER) || att_br || (attach && dtruthy(lp.ir(), st, BOLD))) && attach {
                lp.set_text(b, &one)?;
                lp.set_hinfo(b, "attach", Val::None);
                lp.cands.push(b);
                break 'chain;
            }
            if let Some(fm) = fam {
                if p.hnum_fams.iter().any(|x| x == fm) && !lp.ir().gtruthy(b, LIST) {
                    let bf = &p.body_font;
                    let font_ok = {
                        let ir = lp.ir();
                        let sf = dget(ir, st, FONT).cloned();
                        match sf {
                            Some(sf) => ir.truthy(&sf) && ir.truthy(bf) && !ir.eq(&sf, bf),
                            None => false,
                        }
                    };
                    let c = (fm == "circd" && sz >= body_sz - 0.25) || (sz >= body_sz + 0.75 && sz >= body_sz * 1.05) || (font_ok && (sz >= body_sz || (lp.ir().gtruthy(b, IN_CELL) && sz >= 0.9 * body_sz)));
                    if c && clen(&one) <= 45 && !rx::is_search(srx(S::SENT_END), &one)? && next_content(lp.ir(), seq, i)?.is_some() && !big && !rx::is_match(srx(205), &one)? && !rx::is_search(srx(206), &one)? {
                        lp.set_text(b, &one)?;
                        lp.set_hinfo(b, "style", fam_val_(fam));
                        if lp.hc("attdiv")? && lp.cx.hc.fmt_in(&["hwp", "hwpx"]) && att_listcont(lp.ir(), seq, i, &one)? {
                            lp.cx.ir.set(b, k.attcont, Val::Bool(true));
                        }
                        lp.cands.push(b);
                        break 'chain;
                    }
                }
            }
            if big && !bm_some && lp.hc("bigplain")? && !(Some(b) == p.title_p && lp.hc("titlefar")?) && {
                if lp.cx.hc.fmt_in(&["docx", "doc", "rtf"]) {
                    true
                } else if lp.cx.hc.fmt_is("odt") && lp.hc("bigplo25")? && !lp.ir().gtruthy(b, k.inh_outline) && !lp.ir().gtruthy(b, k.title_style) {
                    let ir = lp.ir();
                    let mut any = false;
                    for &x in &seq[..i] {
                        if teq_(ir, x, "p")? && !strip(tor(ir, x)?).is_empty() {
                            any = true;
                            break;
                        }
                    }
                    any && !rx::is_match(srx(207), &one)?
                } else {
                    false
                }
            } && !dtruthy(lp.ir(), st, BOLD)
                && !lp.ir().gtruthy(b, OUTLINE)
                && !lp.ir().gtruthy(b, k.tsz)
                && !lp.ir().gtruthy(b, BANNER)
                && !p.faq_ids.contains(&b)
                && sz < 1.2 * body_sz
            {
                if lp.cx.hc.fmt_is("odt") {
                    lp.cx.ir.set(b, k.italicsub, Val::Bool(true));
                }
                break 'chain;
            }
            if big && !bm_some && lp.hc("italicsub")? && lp.cx.hc.fmt_in(&["docx", "doc", "odt", "rtf"]) && dtruthy(lp.ir(), st, ITALIC) && !dtruthy(lp.ir(), st, BOLD) && !lp.ir().gtruthy(b, OUTLINE) && !lp.ir().gtruthy(b, BANNER) && fam.is_none() && {
                let pi = pinfo_of(lp.ir(), b)?;
                matches!(dget(lp.ir(), pi, ALIGN), Some(Val::Str(s)) if matches!(&**s, "CENTER" | "CENTRE" | "center" | "centre"))
            } && split_ws_n(&one) >= 4
            {
                lp.cx.ir.set(b, k.italicsub, Val::Bool(true));
                break 'chain;
            }
            if big && !bm_some && p.epauth && i < p.epfirst && !lp.ir().gtruthy(b, OUTLINE) && !dtruthy(lp.ir(), st, BOLD) {
                break 'chain;
            }
            if big && !bm_some {
                lp.set_text(b, &one)?;
                lp.set_hinfo(b, "style", fam_val_(fam));
                lp.cands.push(b);
                break 'chain;
            }
            if p.faq_ids.contains(&b) && !bm_some && !lp.ir().gtruthy(b, BANNER) {
                lp.set_hinfo(b, "bold", fam_val_(fam));
                lp.cands.push(b);
                break 'chain;
            }
            if boldish && fam.is_none() && (rstrip(&one).ends_with(':') || rstrip(&one).ends_with('：')) && !big && {
                let nx = next_content(lp.ir(), seq, i)?;
                nx.map(|x| lp.ir().gtruthy(x, LIST)).unwrap_or(false)
            } && !align_is_(lp.ir(), b, "CENTER")?
                && !(lp.hc("hintro0")? && lp.cx.hc.fmt_in(&["docx", "doc", "odt", "rtf"]) && {
                    let nx = next_content(lp.ir(), seq, i)?;
                    let t = match nx {
                        Some(x) => tor(lp.ir(), x)?.to_string(),
                        None => String::new(),
                    };
                    !rx::is_match(srx(208), &t)?
                })
            {
                break 'chain;
            }
            if boldish && lp.hc("lblrun")? && lp.cx.hc.fmt_in(&["docx", "doc", "odt", "rtf"]) && fam.is_none() && !bm_some && !lp.ir().gtruthy(b, BANNER_()) && !lp.ir().gtruthy(b, BANNER) && lbl_run(lp.cx, seq, i, body_bold, body_sz)? == Some("mid") {
                lp.cx.ir.set(b, k.italicsub, Val::Bool(true));
                break 'chain;
            }
            if boldish && (fam_t || clen(&one) <= 80) && !bm_some && !(arrow_led(&one) || crate::tir::fam_f2b::pointing_led(&one) && lp.hc("handled")?) && {
                !bold_run(lp.cx, seq, i, body_bold, body_sz)?
                    || bandbb
                    || (lp.hc("lblrun")? && lp.cx.hc.fmt_in(&["docx", "doc", "odt", "rtf"]) && fam.is_none() && lbl_run(lp.cx, seq, i, body_bold, body_sz)? == Some("last"))
                    || (lp.hc("numboldrun")? && lp.cx.hc.fmt_in(&["docx", "doc", "odt", "rtf"]) && bold_run_numbered(lp.cx, seq, i, body_bold, body_sz)?)
                    || (lp.hc("divrun")? && division_line(lp.ir(), seq, i, fam)?)
            } {
                if lp.hc("fieldlbl")? && lp.cx.hc.fmt_in(&["docx", "doc", "odt", "rtf"]) && fam.is_none() && !lp.ir().gtruthy(b, OUTLINE) && !lp.ir().gtruthy(b, BANNER_()) && !lp.ir().gtruthy(b, BANNER) && !lp.ir().gtruthy(b, IN_CELL) && !lp.ir().gtruthy(b, LIST) && clen(&one) <= 40 && !big && empty_after(lp.ir(), seq, i)? {
                    break 'chain;
                }
                lp.set_hinfo(b, "bold", fam_val_(fam));
                lp.cands.push(b);
                break 'chain;
            }
            if dtruthy(lp.ir(), st, k.underline) && !lp.ir().gtruthy(b, LINKS) && !bm_some && !lp.ir().gtruthy(b, LIST) && (clen(&one) <= 80 || (lp.hc("ulsub")? && clen(&one) <= 150 && ulsub_ok(lp.ir(), b, &one)?)) && !rx::is_search(srx(S::SENT_END), &one)? && (fam_t || {
                let nw = sub_const(srx(S::_NORM_W), &one, "")?;
                clen(&nw) >= 4
            }) && !(arrow_led(&one) || crate::tir::fam_f2b::pointing_led(&one) && lp.hc("handled")?)
                && next_content(lp.ir(), seq, i)?.is_some()
                && {
                    let mut cnt = 0usize;
                    for &x in &p.paras {
                        let sx = style_of(lp.ir(), x)?;
                        if dtruthy(lp.ir(), sx, k.underline) {
                            cnt += 1;
                        }
                    }
                    cnt <= 6usize.max(p.paras.len() / 10)
                }
                && !({
                    if i > 0 && teq_(lp.ir(), seq[i - 1], "p")? {
                        let ps = style_of(lp.ir(), seq[i - 1])?;
                        dtruthy(lp.ir(), ps, k.underline) && !(lp.hc("mirrorhead")? && script_flip(lp.ir().str_or(seq[i - 1], TEXT, "")?, &one))
                    } else {
                        false
                    }
                })
            {
                lp.set_hinfo(b, "bold", fam_val_(fam));
                lp.cands.push(b);
                break 'chain;
            }
            if lp.ir().gtruthy(b, BANNER) && sz >= body_sz * 1.05 && clen(&one) <= 45 && !rx::is_search(srx(S::SENT_END), &one)? && !bm_some && !lp.ir().gtruthy(b, LIST) && next_content(lp.ir(), seq, i)?.is_some() && !rx::is_full(srx(164), &one)? {
                lp.set_hinfo(b, "style", fam_val_(fam));
                lp.cands.push(b);
                break 'chain;
            }
            if lp.hc("angletag")? && lp.cx.hc.fmt_in(&["hwp", "hwpx"]) && rx::is_match(srx(S::ANGLE_T_RE), &one)? && !lp.ir().gtruthy(b, LIST) && !lp.ir().gtruthy(b, OUTLINE) && angle_tag(lp.ir(), seq, i, sz, body_sz)? {
                lp.cx.ir.set(b, k.angletag, Val::Bool(true));
                break 'chain;
            }
            if lp.hc("angleh")? && lp.cx.hc.fmt_in(&["hwp", "hwpx"]) && rx::is_match(srx(S::ANGLE_T_RE), &one)? && !lp.ir().gtruthy(b, LIST) && !rx::is_search(srx(209), &one)? && next_content(lp.ir(), seq, i)?.is_some() && !(lp.cx.hc.on("brksent")? && brk_sentence(&one)?) {
                lp.set_hinfo(b, "bracket", Val::None);
                lp.cands.push(b);
                break 'chain;
            }
            if lp.hc("brkhead")? && lp.cx.hc.fmt_in(&["hwp", "hwpx"]) && rx::is_match(srx(S::_BRKLEAD_RE), &one)? && !rx::is_match(srx(S::_BRKLEAD_NOT), &one)? && !lp.ir().req_str(b, TEXT)?.trim_matches(crate::util::is_space).contains('\n') && !rx::is_search(srx(S::_BRKLEAD_TOPIC), &one)? && !lp.ir().gtruthy(b, LIST) && !lp.ir().gtruthy(b, OUTLINE) && !rx::is_search(srx(S::SENT_END), &one)? && !(lp.cx.hc.on("brksent")? && brk_sentence(&one)?) && {
                match next_content(lp.ir(), seq, i)? {
                    Some(x) => tin_(lp.ir(), x, &["p", "table", "figure"])?,
                    None => false,
                }
            } {
                lp.set_hinfo(b, "bracket", Val::None);
                lp.cands.push(b);
                break 'chain;
            }
            if rx::is_match(srx(S::BRACKET_RE), &one)? && !(lp.cx.hc.fmt_in(&["hwp", "hwpx"]) && lp.cx.hc.on("brksent")? && brk_sentence(&one)?) && (big || boldish || lp.ir().gtruthy(b, BANNER) || any_caseless_alpha(&one)) && !rx::is_match(srx(S::UNIT_KV_RE), strip_chars(&one, BRK))? && !(rx::findall_count(srx(150), &one)? >= 3 && rx::findall_count(srx(210), &one)? <= 4) && !rx::is_match(srx(S::caption()), strip_chars(&one, BRK2))? && !rx::is_full(srx(211), strip_chars(&one, BRK2))? && {
                let nx = next_content(lp.ir(), seq, i)?;
                match nx {
                    None => false,
                    Some(x) => !(teq_(lp.ir(), x, "p")? && rx::is_match(srx(S::BRACKET_RE), lp.ir().str_or(x, TEXT, "")?)?),
                }
            } {
                lp.set_hinfo(b, "bracket", Val::None);
                lp.cands.push(b);
                break 'chain;
            }
            if let Some(g) = &g1 {
                if is_top(g) && rx::is_match(srx(S::ATTACH_RE), tail_from_(&one, bm_len))? && sz > body_sz {
                    lp.set_hinfo(b, "attach", Val::None);
                    lp.cands.push(b);
                    break 'chain;
                }
            }
            if bm_some && {
                let rest = tail_from_(&one, bm_len).to_string();
                let g = g1.clone().unwrap_or_default();
                let mut c = !(lp.hc("floatbelow")? && rx::is_full(srx(212), &rest)? && i > 0 && rx::is_match(srx(213), tor(lp.ir(), seq[i - 1])?)?);
                c = c && is_top(&g);
                c = c && !(lp.hc("notebox")? && lp.cx.hc.fmt_in(&["hwp", "hwpx"]) && in_note_block(lp.ir(), seq, i)?);
                if c {
                    let bold_v = dtruthy(lp.ir(), st, BOLD);
                    let wide = sz >= body_sz + 0.5 || kv_nested(lp.cx, &rest)?;
                    let bl = blen(lp.cx, &one, bm_len, bold_v, wide)?;
                    let lim = if bold_v { 60 } else if sz >= body_sz + 0.5 || kv_nested(lp.cx, &rest)? { 45 } else { 24 };
                    c = bl <= lim;
                }
                c = c && !rx::is_search(srx(S::SENT_END), &one)? && !rx::is_search(srx(S::NOMINAL_END), &one)?;
                c = c && !(lp.hc("enclbul3")? && lp.cx.hc.fmt_in(&["hwp", "hwpx"]) && label_colon(&rest)?);
                if c {
                    let kv = bhead_kv(lp.cx, &rest)?;
                    if kv {
                        let mut alt = lp.hc("attkv2")? && lp.cx.hc.fmt_in(&["hwp", "hwpx"]) && !rx::is_search(srx(214), &one)? && rx::is_match(srx(120), &rest)?;
                        if alt {
                            let nx = next_content(lp.ir(), seq, i)?;
                            alt = match nx {
                                Some(x) => tin_(lp.ir(), x, &["table", "figure"])?,
                                None => false,
                            };
                        }
                        if alt {
                            let mut any = false;
                            for &c2 in &lp.cands {
                                let h = lp.ir().req_node(c2, HINFO)?;
                                if matches!(lp.ir().get(h, SRC), Some(Val::Str(s)) if &**s == "attach") {
                                    any = true;
                                    break;
                                }
                            }
                            alt = any;
                        }
                        c = alt;
                    }
                }
                c = c && bhead_style_ok(lp.cx, b, seq, i, &p.branks)?;
                c
            } {
                let g = g1.clone().unwrap_or_default();
                let mut nxt = next_content(lp.ir(), seq, i)?;
                let sib = match nxt {
                    Some(x) if teq_(lp.ir(), x, "p")? => {
                        let m2 = rmatch(srx(S::BULLET_RE), lp.ir().str_or(x, TEXT, "")?)?;
                        match m2 {
                            Some(m2) => m2.group(1).as_deref() == Some(g.as_str()),
                            None => false,
                        }
                    }
                    _ => false,
                };
                if nxt.is_some() && !sib && lp.hc("sumbox")? && lp.cx.hc.fmt_in(&["hwp", "hwpx"]) && sumbox_run(lp.ir(), seq, i, &g, &lp.cands)? {
                    nxt = None;
                }
                if let Some(nx) = nxt {
                    if !sib {
                        let a_st = style_of(lp.ir(), b)?;
                        let n_st = if teq_(lp.ir(), nx, "p")? { style_of(lp.ir(), nx)? } else { None };
                        let plain = teq_(lp.ir(), nx, "p")? && {
                            let ir = lp.ir();
                            let asz = match dget(ir, a_st, SIZE) {
                                None => 0.0,
                                Some(v) => num_val_(v)?,
                            };
                            let nsz = match dget(ir, n_st, SIZE) {
                                None => 0.0,
                                Some(v) => num_val_(v)?,
                            };
                            let (fa, fb) = (dget(ir, a_st, FONT).cloned().unwrap_or(Val::None), dget(ir, n_st, FONT).cloned().unwrap_or(Val::None));
                            asz <= nsz && dtruthy(ir, a_st, BOLD) == dtruthy(ir, n_st, BOLD) && ir.eq(&fa, &fb)
                        };
                        let h = hinfo(&mut lp.cx.ir, vec![(SRC, vstr("bullet")), (k.fam, Val::None), (k.plain, Val::Bool(plain))]);
                        lp.cx.ir.set(b, HINFO, h);
                        lp.cands.push(b);
                    }
                }
                break 'chain;
            }
            if bm_some && is_top(g1.as_deref().unwrap_or("")) && lp.cx.hc.fmt_in(&["docx", "doc", "rtf", "odt", "hwp", "hwpx"]) && lp.hc("asidehead")? {
                let rest = tail_from_(&one, bm_len).to_string();
                if let Some(words) = aside_words(&rest) {
                    let g = g1.clone().unwrap_or_default();
                    if !rx::is_search(srx(S::SENT_END), &words)? && !rx::is_search(srx(S::NOMINAL_END), &words)? && !label_colon(&words)? && !bhead_kv(lp.cx, &words)? {
                        let same = match next_content(lp.ir(), seq, i)? {
                            Some(x) if teq_(lp.ir(), x, "p")? => match rmatch(srx(S::BULLET_RE), lp.ir().str_or(x, TEXT, "")?)? {
                                Some(m) => m.group(1).as_deref() == Some(g.as_str()),
                                None => false,
                            },
                            _ => false,
                        };
                        if !same && bhead_style_ok(lp.cx, b, seq, i, &p.branks)? {
                            let h = hinfo(&mut lp.cx.ir, vec![(SRC, vstr("bullet")), (k.fam, Val::None), (k.plain, Val::Bool(false))]);
                            lp.cx.ir.set(b, HINFO, h);
                            lp.cands.push(b);
                            break 'chain;
                        }
                    }
                }
            }
            if (p.hc_boxtitle || p.hc_boxhead) && lp.box_title(b, i, &one, st, sz)? {
                lp.set_text(b, &one)?;
                lp.set_hinfo(b, "box", fam_val_(fam));
                lp.cands.push(b);
                break 'chain;
            }
        }
    }
    Ok(lp.cands)
}
const MSENT_PAT: &str = "^\\s*[□■◆◇▣❏❑◼◻○●◎❍\u{F02B0}-\u{F02BF}\u{2460}-\u{2473}\u{2776}-\u{277F}\u{278A}-\u{2793}]\\s*(.*\\S)\\s*$";
fn aside_words(rest: &str) -> Option<String> {
    let c: Vec<char> = rest.chars().collect();
    let sp = |ch: char| crate::util::is_space(ch);
    if c.is_empty() || sp(c[0]) {
        return None;
    }
    for len in 1..=24usize.min(c.len()) {
        if len > 1 && c[len - 1] == '\n' {
            return None;
        }
        let mut j = len;
        while j < c.len() && sp(c[j]) {
            j += 1;
        }
        if j > len && j < c.len() && c[j] == '\u{203b}' {
            let mut k = j + 1;
            while k < c.len() && sp(c[k]) {
                k += 1;
            }
            if k < c.len() {
                return Some(c[..len].iter().collect());
            }
        }
    }
    None
}
fn TOCTAB_() -> Sym {
    _TOCTAB
}
fn BANNER_() -> Sym {
    _BANNER
}
fn DEGBAND_() -> Sym {
    _DEGBAND
}
fn fam_val_(f: Option<&'static str>) -> Val {
    match f {
        Some(s) => vstr(s),
        None => Val::None,
    }
}
fn eq_int_(ir: &Ir, v: &Val, n: i64) -> bool {
    ir.eq(v, &Val::Int(n))
}
fn split_ws_n(s: &str) -> usize {
    crate::util::split_ws_count(s)
}
fn num_val_(v: &Val) -> R<f64> {
    numf(v)
}
fn align_is_(ir: &Ir, b: NId, s: &str) -> R<bool> {
    let pi = pinfo_of(ir, b)?;
    Ok(matches!(dget(ir, pi, ALIGN), Some(Val::Str(x)) if &**x == s))
}
fn role_not_paragraph_(ir: &Ir, b: NId) -> bool {
    match ir.get(b, ROLE) {
        None => false,
        Some(Val::Str(x)) => &**x != "paragraph",
        _ => true,
    }
}
fn role_is_(ir: &Ir, b: NId, s: &str) -> bool {
    matches!(ir.get(b, ROLE), Some(Val::Str(x)) if &**x == s)
}
fn tail_from_(s: &str, n: usize) -> &str {
    if s.is_ascii() {
        return &s[n.min(s.len())..];
    }
    match s.char_indices().nth(n) {
        Some((i, _)) => &s[i..],
        None => "",
    }
}

fn arg<'a>(a: &'a [Val], i: usize) -> R<&'a Val> {
    a.get(i).ok_or_else(|| Bail("missing arg".into()))
}
fn bool_of(v: &Val) -> R<bool> {
    match v {
        Val::Bool(b) => Ok(*b),
        _ => bail("bool arg"),
    }
}
pub fn f_cand_loop(cx: &mut Cx, a: &[Val]) -> R<Val> {
    let ir = &cx.ir;
    let seq = ir.nodes_of(list_id(arg(a, 0)?)?)?;
    let paras = ir.nodes_of(list_id(arg(a, 1)?)?)?;
    let mut branks = HashMap::new();
    if let Val::Node(n) = arg(a, 2)? {
        for (k, x) in ir.nodes[*n as usize].items.iter() {
            match x {
                Val::Int(r) => {
                    branks.insert(name(*k).to_string(), *r);
                }
                _ => return bail("branks value"),
            }
        }
    } else {
        return bail("branks type");
    }
    let body_sz = numf(arg(a, 3)?)?;
    let body_bold = bool_of(arg(a, 4)?)?;
    let body_font = arg(a, 5)?.clone();
    let sz_ratio = numf(arg(a, 6)?)?;
    let implicit_false = bool_of(arg(a, 7)?)?;
    let explicit = ir.nodes_of(list_id(arg(a, 8)?)?)?;
    let expl_ok = bool_of(arg(a, 9)?)?;
    let (eauth, hauth, tph) = (bool_of(arg(a, 10)?)?, bool_of(arg(a, 11)?)?, bool_of(arg(a, 12)?)?);
    let mut lh_n = vec![];
    for rv in ir.list(list_id(arg(a, 13)?)?) {
        let r = ir.list(list_id(rv)?);
        let sz = match &r[0] {
            Val::None => None,
            v => Some(numf(v)?),
        };
        let bold = bool_of(&r[1])?;
        match (&r[2], &r[3]) {
            (Val::Int(x), Val::Int(y)) => lh_n.push((sz, bold, [*x, *y])),
            _ => return bail("lh_n counts"),
        }
    }
    let title_p = match arg(a, 14)? {
        Val::None => None,
        v => Some(node(v)?),
    };
    let (hc_boxtitle, hc_boxhead) = (bool_of(arg(a, 15)?)?, bool_of(arg(a, 16)?)?);
    let mut hnum_fams = vec![];
    for v in ir.list(list_id(arg(a, 17)?)?) {
        match v {
            Val::Str(s) => hnum_fams.push(s.to_string()),
            _ => return bail("hnum_fams"),
        }
    }
    let mut box_of = HashMap::new();
    for pv in ir.list(list_id(arg(a, 18)?)?) {
        let pr = ir.list(list_id(pv)?);
        box_of.insert(node(&pr[0])?, node(&pr[1])?);
    }
    let mut faq_ids = HashSet::new();
    for v in ir.list(list_id(arg(a, 19)?)?) {
        faq_ids.insert(node(v)?);
    }
    let epauth = bool_of(arg(a, 20)?)?;
    let epfirst = match arg(a, 21)? {
        Val::Int(i) if *i >= 0 => *i as usize,
        _ => return bail("epfirst"),
    };
    let pre = Pre { seq, paras, branks, body_sz, body_bold, body_font, sz_ratio, implicit_false, explicit, expl_ok, eauth, hauth, tph, lh_n, title_p, hc_boxtitle, hc_boxhead, hnum_fams, box_of, faq_ids, epauth, epfirst };
    let cands = cand_loop(cx, &pre)?;
    Ok(Val::List(cx.ir.node_list(&cands)))
}

fn division_line(ir: &Ir, seq: &[NId], i: usize, fam: Option<&str>) -> R<bool> {
    let Some(k) = ["pyeon", "jang", "jeol", "gwan"].iter().position(|f| fam == Some(f)) else { return Ok(false) };
    let other = |x: NId| -> R<bool> { Ok(!matches!(ir.get(x, crate::tir::sym::T), Some(Val::Str(s)) if &**s == "p") || !crate::util::strip(ir.str_or(x, TEXT, "")?).is_empty()) };
    let mut near = [None, None];
    for &x in seq[..i].iter().rev() {
        if other(x)? {
            near[0] = Some(x);
            break;
        }
    }
    for &x in seq.iter().skip(i + 1) {
        if other(x)? {
            near[1] = Some(x);
            break;
        }
    }
    for x in near.into_iter().flatten() {
        if matches!(ir.get(x, crate::tir::sym::T), Some(Val::Str(s)) if &**s == "p") && crate::tir::rx::is_match(crate::tir::rx::Rx(crate::tir::rxdata::structure::PATS, 6 + k), crate::util::strip(ir.req_str(x, TEXT)?))? {
            return Ok(false);
        }
    }
    Ok(true)
}

fn brk_sentence(t: &str) -> R<bool> {
    let t = t.trim_matches(|c| " \t\u{a0}<>\u{3008}\u{3009}\u{ff1c}\u{ff1e}\u{300a}\u{300b}\u{226a}\u{226b}[]\u{3010}\u{3011}\u{3014}\u{3015}".contains(c));
    rx::is_search(srx(S::SENT_END), t)
}

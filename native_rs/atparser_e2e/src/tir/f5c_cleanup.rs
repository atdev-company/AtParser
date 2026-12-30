// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use super::api::*;
use super::f5c_ab as ab;
use super::f5c_base::*;
use super::f5c_circ::rule_circrole;
use super::f5c_rules::*;
use super::ir::*;
use super::rx;
use super::sym::*;
use super::F;
use crate::util::{strip, Bail, R};
use std::collections::HashSet;
use std::rc::Rc;
use std::sync::OnceLock;

fn off_set() -> &'static HashSet<String> {
    static S: OnceLock<HashSet<String>> = OnceLock::new();
    S.get_or_init(|| std::env::var("F5C_OFF").unwrap_or_default().split(',').filter(|x| !x.is_empty()).map(|x| x.to_string()).collect())
}
pub fn off(name: &str) -> bool {
    off_set().contains(name)
}

fn fmt_of(ir: &Ir, cfg: NId) -> Option<Rc<str>> {
    match ir.get(cfg, _FMT) {
        Some(Val::Str(s)) => Some(s.clone()),
        _ => None,
    }
}
fn fmt_in(f: &Option<Rc<str>>, xs: &[&str]) -> bool {
    match f {
        Some(s) => xs.contains(&&**s),
        None => false,
    }
}
fn fmt_eq(f: &Option<Rc<str>>, x: &str) -> bool {
    matches!(f, Some(s) if &**s == x)
}

pub fn cleanup(cx: &mut Cx, blocks: LId, cfg_in: &Val) -> R<Val> {
    let cfg0: Option<NId> = match cfg_in {
        Val::None => None,
        Val::Node(n) => Some(*n),
        _ => return bail("cfg type"),
    };
    let cfg_empty = match cfg0 {
        None => true,
        Some(n) => cx.ir.len(n) == 0,
    };
    let fmt0: Option<Rc<str>> = match cfg0 {
        Some(n) => fmt_of(&cx.ir, n),
        None => None,
    };
    let attdiv = cx.hc.on_cfg("attdiv")?;
    HT.with(|h| h.borrow_mut().att_bare = attdiv && fmt_in(&fmt0, &["hwp", "hwpx"]));
    let cfg: NId = if cfg_empty { cx.ir.new_node(vec![]) } else { cfg0.unwrap() };
    let fmt = fmt0;
    let deep = fmt_in(&fmt, &["hwp", "hwpx"]) && cx.hc.on_cfg("deeplevels")?;
    super::f5c_base::set_lim(if deep { 12 } else { 6 });
    if cx.ir.gtruthy(cfg, NO_HEADING_CLEANUP) {
        return Ok(Val::List(blocks));
    }
    let on: HashSet<String> = {
        let hr = match cx.ir.get(cfg, HEADING_RULES) {
            Some(Val::Str(s)) if !s.is_empty() => Some(s.to_string()),
            Some(v) if !cx.ir.truthy(v) => None,
            None => None,
            _ => return bail("heading_rules type"),
        };
        let s = match hr {
            Some(s) => s,
            None => match std::env::var("ATPARSER_HT_RULES") {
                Ok(e) if !e.is_empty() => e,
                _ => "toc,hfake,sib,hfix".to_string(),
            },
        };
        s.split(',').map(|x| x.to_string()).collect()
    };
    let paras = flat(cx, blocks)?;
    HT.with(|h| {
        let mut h = h.borrow_mut();
        h.seq.clear();
        h.seqpos.clear();
    });
    if fmt_eq(&fmt, "odt") && cx.hc.on_cfg("odttmgap")? || ["docx", "doc", "odt", "rtf", "hwp", "hwpx"].iter().any(|f| fmt_eq(&fmt, f)) && cx.hc.on_cfg("tablegap")? {
        seqflat(cx, blocks)?;
    }
    let mut allb: Vec<NId> = vec![];
    let bl = cx.ir.list(blocks).clone();
    all_blocks(&cx.ir, &bl, &mut allb)?;
    let cfg_all_l = cx.ir.node_list(&allb);
    let cfg2 = cx.ir.dict_copy(cfg);
    cx.ir.set(cfg2, _ALL_BLOCKS, Val::List(cfg_all_l));
    let cfg = cfg2;
    let puanum = cx.hc.on_cfg("puanum")?;
    let hwpfam = cx.hc.on_cfg("hwpfam")? && fmt_in(&fmt, &["hwp", "hwpx"]);
    HT.with(|h| {
        let mut h = h.borrow_mut();
        h.puanum = puanum;
        h.hwpfam = hwpfam;
    });
    sync_foreign_state(cx, blocks, &fmt, attdiv)?;
    let slides = cx.ir.gtruthy(cfg, SLIDES);
    let flow = fmt_in(&fmt, &["docx", "doc", "odt", "rtf", "hwp", "hwpx"]);
    let hw = fmt_in(&fmt, &["hwp", "hwpx"]);
    let ofd = fmt_in(&fmt, &["odt", "docx", "doc", "rtf"]);

    if on.contains("toc") && !off("rule_toc") {
        ab::rule_toc(cx, &paras, cfg)?;
    }
    if on.contains("hfake") && !off("rule_hfake") {
        let h = heads_of(&cx.ir, &paras);
        ab::rule_hfake(cx, &paras, &h, cfg)?;
    }
    if cx.hc.on_cfg("odtparen")? && fmt_in(&fmt, &["odt", "docx", "doc", "rtf"]) {
        for b in &paras {
            let b = *b;
            if is_head(&cx.ir, b) && rx::is_full(hx(101), strip(&text_or(&cx.ir, b)?))? {
                if cx.hc.on_cfg("subpara")? && fmt_eq(&fmt, "odt") && (matches!(cx.ir.get(b, OUTLINE), Some(v) if !v.is_none()) || matches!(cx.ir.get(b, INH_OUTLINE), Some(v) if !v.is_none())) {
                    let ib = index_eq(&cx.ir, &paras, b).ok_or_else(|| Bail("index".into()))?;
                    let mut cnt = 0;
                    for x in &paras {
                        if is_head(&cx.ir, *x) {
                            let ix = index_eq(&cx.ir, &paras, *x).ok_or_else(|| Bail("index".into()))?;
                            if ix < ib {
                                cnt += 1;
                            }
                        }
                    }
                    if cnt == 1 {
                        continue;
                    }
                }
                set_lv(cx, b, 0)?;
                cx.ir.set(b, _PARENP, Val::Bool(true));
            }
        }
    }
    if cx.hc.on_cfg("labelpara")? && fmt_in(&fmt, &["docx", "doc", "rtf"]) {
        const LBL: [&str; 8] = ["subject", "to", "from", "cc", "date", "ref", "reference", "your ref"];
        let lbl2 = ["our ref"];
        for b in &paras {
            let b = *b;
            if !is_head(&cx.ir, b) {
                continue;
            }
            let t = strip(&text_or(&cx.ir, b)?).to_string();
            let m = rx::fullmatch(hx(102), &t)?;
            if fmt_eq(&fmt, "rtf") && !cx.ir.gtruthy(b, OUTLINE) && cx.hc.on_cfg("rtflblval")? && rx::is_full(hx(103), &t)? {
                set_lv(cx, b, 0)?;
                cx.ir.set(b, _PARENP, Val::Bool(true));
                continue;
            }
            let mut hit = rx::is_full(hx(104), &t)?;
            if !hit {
                if let Some(m) = &m {
                    let g2 = m.group(2).unwrap_or_default();
                    if rx::is_full(hx(105), &g2)? {
                        hit = true;
                    } else {
                        let g1 = py_lower(&m.group(1).unwrap_or_default())?;
                        hit = LBL.contains(&g1.as_str()) || lbl2.contains(&g1.as_str());
                    }
                }
            }
            if hit {
                set_lv(cx, b, 0)?;
                cx.ir.set(b, _PARENP, Val::Bool(true));
                continue;
            }
            if cx.hc.on_cfg("labelpara2")?
                && fmt_in(&fmt, &["docx", "doc"])
                && !matches!(cx.ir.get(b, OUTLINE), Some(v) if !v.is_none())
                && !matches!(cx.ir.get(b, INH_OUTLINE), Some(v) if !v.is_none())
                && !rx::is_search(hx(106), &t)?
            {
                let ib = index_eq(&cx.ir, &paras, b).ok_or_else(|| Bail("index".into()))?;
                let mut anyh = false;
                for x in &paras[..ib] {
                    if is_head(&cx.ir, *x) {
                        anyh = true;
                        break;
                    }
                }
                if anyh {
                    if let Some(m2) = rx::fullmatch(hx(107), &t)? {
                        if clen(&m2.group(1).unwrap_or_default()) <= 30 {
                            set_lv(cx, b, 0)?;
                            cx.ir.set(b, _PARENP, Val::Bool(true));
                        }
                    }
                }
            }
        }
    }
    if cx.hc.on_cfg("pleasepara")? && fmt_in(&fmt, &["docx", "doc", "rtf", "odt"]) {
        for b in &paras {
            let b = *b;
            if !is_head(&cx.ir, b) {
                continue;
            }
            let t = strip(&text_or(&cx.ir, b)?).to_string();
            if rx::is_match(hx(108), &t)? && !t.ends_with(':') {
                set_lv(cx, b, 0)?;
                cx.ir.set(b, _PARENP, Val::Bool(true));
            }
        }
    }
    if fmt_eq(&fmt, "rtf") && cx.hc.on_cfg("rtfdemote")? && !off("rule_rtfdemote") {
        rule_rtfdemote(cx, &paras)?;
    }
    if on.contains("anchor") && !off("rule_anchor") {
        let h = heads_of(&cx.ir, &paras);
        ab::rule_anchor(cx, &h, cfg)?;
    }
    if cx.hc.on_cfg("fieldtitle")? && !off("rule_fieldtitle") {
        let c2 = cx.ir.dict_copy(cfg);
        cx.ir.set(c2, _BLOCKS, Val::List(blocks));
        ab::rule_fieldtitle(cx, &paras, c2, blocks)?;
    }
    if cx.hc.on_cfg("masthead")? && !off("rule_masthead") {
        let h = heads_of(&cx.ir, &paras);
        ab::rule_masthead(cx, &paras, &h, cfg)?;
    }
    if cx.hc.on_cfg("titlelead")? && !off("rule_titlelead") {
        let h = heads_of(&cx.ir, &paras);
        ab::rule_titlelead(cx, &h, cfg)?;
    }
    if cx.hc.on_cfg("titlemerge")? && !off("rule_titlemerge") {
        let h = heads_of(&cx.ir, &paras);
        ab::rule_titlemerge(cx, &h, &paras, cfg)?;
    }
    if cx.hc.on_cfg("leadtitle2")? && !off("rule_leadtitle") {
        let h = heads_of(&cx.ir, &paras);
        ab::rule_leadtitle(cx, &h, &paras, cfg)?;
    }
    if cx.hc.on_cfg("titleshift")? && !off("rule_titleshift") {
        let h = heads_of(&cx.ir, &paras);
        ab::rule_titleshift(cx, &h, cfg, &paras)?;
    }
    if cx.hc.on_cfg("front")? && !off("rule_front") {
        let h = heads_of(&cx.ir, &paras);
        ab::rule_front(cx, &h, cfg)?;
    }
    if cx.hc.on_cfg("nnfam")? && !slides && !off("rule_nnfam") {
        ab::rule_nnfam(cx, &paras)?;
    }
    if cx.hc.on_cfg("dotfam")? && !slides && !off("rule_dotfam") {
        ab::rule_dotfam(cx, &paras)?;
    }
    if on.contains("sib") && !off("rule_sib") {
        let h = heads_of(&cx.ir, &paras);
        ab::rule_sib(cx, &h, false)?;
    }
    if cx.hc.on_cfg("bigsec")? && !slides && !off("rule_bigsec") {
        ab::rule_bigsec(cx, &paras, &allb)?;
    }
    if cx.hc.on_cfg("famfill")? && !slides && !off("rule_famfill") {
        let famlong = cx.hc.on_cfg("famlong")? && fmt_in(&fmt, &["docx", "doc", "odt", "rtf"]);
        ab::rule_famfill(cx, &paras, famlong)?;
    }
    if cx.hc.on_cfg("famgap")? && !slides && !off("rule_famgap") {
        ab::rule_famgap(cx, &paras)?;
    }
    if cx.hc.on_cfg("solohead")? && !slides && flow && !off("rule_solohead") {
        let c2 = cx.ir.dict_copy(cfg);
        cx.ir.set(c2, _BLOCKS, Val::List(blocks));
        ab::rule_solohead(cx, &paras, c2, blocks)?;
    }
    if on.contains("hfix") && !off("rule_hfix") {
        let h = heads_of(&cx.ir, &paras);
        ab::rule_hfix(cx, &h, &paras, cfg)?;
    }
    if cx.hc.on_cfg("sizestack")? {
        if !off("rule_sizestack") {
            let h = heads_of(&cx.ir, &paras);
            ab::rule_sizestack(cx, &h, cfg)?;
        }
        if cx.hc.on_cfg("sibpost")? && on.contains("sib") && !slides && flow && !off("rule_sib") {
            let h = heads_of(&cx.ir, &paras);
            ab::rule_sib(cx, &h, true)?;
        }
    }
    if cx.hc.on_cfg("onetitle")? && !off("rule_onetitle") {
        let h = heads_of(&cx.ir, &paras);
        ab::rule_onetitle(cx, &h, cfg)?;
    }
    if cx.hc.on_cfg("attkid")? && hw && !off("rule_attkid") {
        let h = heads_of(&cx.ir, &paras);
        rule_attkid(cx, &h)?;
    }
    if cx.hc.on_cfg("circkid")? && hw && !off("rule_circkid") {
        let h = heads_of(&cx.ir, &paras);
        rule_circkid(cx, &h)?;
    }
    if cx.hc.on_cfg("circrole")? && hw && !off("rule_circrole") {
        let fam = cx.hc.on_cfg("circfam")?;
        let last = cx.hc.on_cfg("circlast")?;
        let seq = cx.hc.on_cfg("circseq")?;
        let restart = cx.hc.on_cfg("circrestart")?;
        rule_circrole(cx, &paras, &allb, fam, last, seq, restart)?;
    }
    if cx.hc.on_cfg("clausecirc")? && hw && !off("rule_clausecirc") {
        rule_clausecirc(cx, &paras, &allb)?;
    }
    if cx.hc.on_cfg("sumcirc")? && hw && !off("rule_sumcirc") {
        rule_sumcirc(cx, &paras, &allb)?;
    }
    if cx.hc.on_cfg("capstier")? && !off("rule_capstier") {
        let h = heads_of(&cx.ir, &paras);
        ab::rule_capstier(cx, &h, cfg)?;
    }
    if cx.hc.on_cfg("encl")? && !off("rule_encl") {
        let bullets = cx.hc.on_cfg("encl_bullet")?;
        let circ = cx.hc.on_cfg("enclcirc")?;
        let bul = cx.hc.on_cfg("enclbul")? || ((cx.hc.on_cfg("enclbul2")? || cx.hc.on_cfg("enclbul3")?) && hw);
        let bul2 = (cx.hc.on_cfg("enclbul2")? || cx.hc.on_cfg("enclbul3")?) && hw;
        let bul3 = cx.hc.on_cfg("enclbul3")? && hw;
        let samesib = cx.hc.on_cfg("odtsamesib")? && fmt_eq(&fmt, "odt");
        ab::rule_encl(cx, &paras, bullets, circ, bul, samesib, bul2, bul3)?;
    }
    if cx.hc.on_cfg("circbox")? && hw && !off("rule_circbox") {
        rule_circbox(cx, &paras)?;
    }
    if cx.hc.on_cfg("brkcirc")? && hw && !off("rule_brkcirc") {
        rule_brkcirc(cx, &paras, &allb)?;
    }
    if cx.hc.on_cfg("angchild")? && hw && !off("rule_angchild") {
        rule_angchild(cx, &paras)?;
    }
    if (cx.hc.on_cfg("numrole")? || cx.hc.on_cfg("numrole2")?) && hw && !off("rule_numrole") {
        let v2 = cx.hc.on_cfg("numrole2")?;
        let lead = cx.hc.on_cfg("numlead")?;
        rule_numrole(cx, &paras, &allb, v2, lead)?;
    }
    if cx.hc.on_cfg("numrun")? && hw && !off("rule_numrun") {
        rule_numrun(cx, &paras, &allb)?;
    }
    if cx.hc.on_cfg("lblsib")? && !slides && !off("rule_lblsib") {
        let h = heads_of(&cx.ir, &paras);
        ab::rule_lblsib(cx, &h, cfg)?;
    }
    if cx.hc.on_cfg("tiergap")? && !off("rule_tiergap") {
        let h = heads_of(&cx.ir, &paras);
        ab::rule_tiergap(cx, &h, cfg)?;
    }
    if cx.hc.on_cfg("tocleaf")? && !off("rule_tocleaf") {
        let h = heads_of(&cx.ir, &paras);
        ab::rule_tocleaf(cx, &h, cfg)?;
    }
    if cx.hc.on_cfg("scriptmirror")? && !off("rule_scriptmirror") {
        let h = heads_of(&cx.ir, &paras);
        ab::rule_scriptmirror(cx, &h, cfg, &paras)?;
    }
    if cx.hc.on_cfg("tocreflv")? {
        let hs = heads_of(&cx.ir, &paras);
        let mut n1 = 0;
        for b in &hs {
            if lvl(&cx.ir, *b)? == 1 {
                n1 += 1;
            }
        }
        if n1 == 1 {
            for b in &hs {
                if cx.ir.gtruthy(*b, _TOCREF) && lvl(&cx.ir, *b)? > 2 {
                    set_lv(cx, *b, 2)?;
                }
            }
        }
    }
    if cx.hc.on_cfg("optnest")? && ofd && !off("rule_optnest") {
        let h = heads_of(&cx.ir, &paras);
        ab::rule_optnest(cx, &h)?;
    }
    if cx.hc.on_cfg("bandsib")? && ofd && !off("rule_bandsib") {
        let h = heads_of(&cx.ir, &paras);
        ab::rule_bandsib(cx, &h, cfg)?;
    }
    if cx.hc.on_cfg("sibx")? && ofd && !off("rule_sibx") {
        let h = heads_of(&cx.ir, &paras);
        ab::rule_sibx(cx, &h, cfg)?;
    }
    if cx.hc.on_cfg("r152Anumpeer")? && ofd && !off("rule_numpeer") {
        let h = heads_of(&cx.ir, &paras);
        ab::rule_numpeer(cx, &h, cfg)?;
    }
    if cx.hc.on_cfg("noticetitle")? && hw && !slides && !off("rule_noticetitle") {
        rule_noticetitle(cx, &paras)?;
    }
    if cx.hc.on_cfg("hwpchain")? && hw && !slides && !off("rule_hwpchain") {
        let h = heads_of(&cx.ir, &paras);
        rule_hwpchain(cx, &h, Some(cfg))?;
    }
    if cx.hc.on_cfg("hwpprecover")? && hw && !slides && !off("rule_hwpprecover") {
        let h = heads_of(&cx.ir, &paras);
        rule_hwpprecover(cx, &h, Some(cfg), &paras)?;
    }
    if cx.hc.on_cfg("hwponetitle")? && hw && !slides && !off("rule_hwponetitle") {
        let h = heads_of(&cx.ir, &paras);
        rule_hwponetitle(cx, &h, Some(cfg))?;
    }
    let samelook = hw && !slides && cx.hc.on_cfg("samelook")?;
    if samelook {
        let h = heads_of(&cx.ir, &paras);
        super::p1_hwp::rule_samelook(cx, &h)?;
    }
    if cx.hc.on_cfg("hwpleafrun")? && hw && !slides && !off("rule_leafrun") {
        rule_leafrun(cx, &allb, 2)?;
    }
    if cx.hc.on_cfg("r151Bcompact")? && hw && !slides && !off("rule_hcompact") {
        let h = heads_of(&cx.ir, &paras);
        rule_hcompact(cx, &h)?;
    }
    if samelook {
        let h = heads_of(&cx.ir, &paras);
        super::p1_hwp::settle(cx, &h, &allb)?;
    }
    if cx.hc.on_cfg("sameclass")? && hw && !slides {
        if cx.hc.on_cfg("famgap")? && cx.hc.on_cfg("famgap2")? {
            ab::rule_famgap(cx, &paras)?;
        }
        let cont = HT.with(|h| h.borrow().container.clone());
        let mut new = super::p1_hwp::same_class(cx, &allb, &cont)?;
        if cx.hc.on_cfg("samenumber")? {
            new += super::p1_hwp::same_number(cx, &allb, &cont)?;
        }
        if cx.hc.on_cfg("raised")? {
            new += super::p1_hwp::raised(cx, &allb)?;
        }
        if new > 0 && cx.hc.on_cfg("samelook")? {
            let h = heads_of(&cx.ir, &paras);
            super::p1_hwp::settle(cx, &h, &allb)?;
        }
    }
    if cx.hc.on_cfg("titlebox")? && hw && !slides {
        let h = heads_of(&cx.ir, &paras);
        super::p1_hwp::rule_titlebox(cx, &h)?;
    }
    if cx.hc.on_cfg("lastannex")? && hw && !slides {
        let h = heads_of(&cx.ir, &paras);
        super::p1_hwp::rule_lastannex(cx, &h, &allb)?;
    }
    if super::f5c_base::lim() > 6 {
        super::f5c_base::set_lim(6);
        for &b in &paras {
            if is_head(&cx.ir, b) && lvl(&cx.ir, b)? > 6 {
                set_lv(cx, b, 6)?;
            }
        }
    }
    if cx.hc.on_cfg("hwxformrow")? && fmt_eq(&fmt, "hwpx") {
        let mut last = 0i64;
        for b in &paras {
            let b = *b;
            if is_head(&cx.ir, b) && !cx.ir.gtruthy(b, _RULEA_H) {
                last = lvl(&cx.ir, b)?;
            } else if cx.ir.gtruthy(b, _RULEA_H) && role_eq(&cx.ir, b, "paragraph") {
                if last != 0 && cx.ir.gtruthy(b, sym("_tabname")) {
                    continue;
                }
                set_lv(cx, b, 6.min(last + 1))?;
            }
        }
    }
    Ok(Val::List(blocks))
}

pub fn candidates(cx: &mut Cx, paras: &[NId]) -> R<LId> {
    let n = paras.len();
    let mut out: Vec<Val> = vec![];
    let k = |s: &str| sym(s);
    for (i, b) in paras.iter().enumerate() {
        let b = *b;
        let st: Option<NId> = match cx.ir.get(b, STYLE) {
            None | Some(Val::None) => None,
            Some(Val::Node(s)) => Some(*s),
            Some(v) => {
                if cx.ir.truthy(v) {
                    return bail("style type");
                }
                None
            }
        };
        let g = |ir: &Ir, key: Sym| -> Val { st.and_then(|s| ir.get(s, key).cloned()).unwrap_or(Val::None) };
        let size = g(&cx.ir, SIZE);
        let bold = Val::Bool(st.map(|s| cx.ir.gtruthy(s, BOLD)).unwrap_or(false));
        let font = g(&cx.ir, FONT);
        let text = Val::Str(text_get(&cx.ir, b)?);
        let nk = num_key(&text_get(&cx.ir, b)?, false)?;
        let (fam, num) = match &nk {
            Some((k0, nums)) => (vstr(k0), if nums.is_empty() { Val::None } else { Val::List(cx.ir.new_list(nums.iter().map(|x| Val::Int(*x)).collect())) }),
            None => (Val::None, Val::None),
        };
        let ih = is_head(&cx.ir, b);
        let level = if ih { cx.ir.get(b, LEVEL).cloned().unwrap_or(Val::None) } else { Val::Int(0) };
        let pos = {
            let x = i as f64 / (1.max(n as i64 - 1)) as f64;
            let s = format!("{:.4}", x);
            Val::Float(s.parse::<f64>().unwrap())
        };
        let prev: Vec<Val> = {
            let mut v = vec![];
            for x in &paras[i.saturating_sub(2)..i] {
                v.push(vstr(head(&text_get(&cx.ir, *x)?, 200)));
            }
            v
        };
        let next: Vec<Val> = {
            let mut v = vec![];
            for x in &paras[(i + 1).min(n)..(i + 3).min(n)] {
                v.push(vstr(head(&text_get(&cx.ir, *x)?, 200)));
            }
            v
        };
        let pl = cx.ir.new_list(prev);
        let nl = cx.ir.new_list(next);
        let ctxn = cx.ir.new_node(vec![(k("prev"), Val::List(pl)), (k("next"), Val::List(nl))]);
        let stn = cx.ir.new_node(vec![(SIZE, size), (BOLD, bold), (FONT, font)]);
        let get_or = |ir: &Ir, key: Sym, d: Val| ir.get(b, key).cloned().unwrap_or(d);
        let items = vec![
            (k("i"), Val::Int(i as i64)),
            (TEXT, text),
            (k("is_heading"), Val::Bool(ih)),
            (LEVEL, level),
            (STYLE, Val::Node(stn)),
            (k("num_family"), fam),
            (k("num"), num),
            (k("outline_level"), get_or(&cx.ir, OUTLINE, Val::None)),
            (k("toc_level"), get_or(&cx.ir, k("toc_level"), Val::None)),
            (PAGE, get_or(&cx.ir, PAGE, Val::Int(1))),
            (k("position"), pos),
            (k("bbox"), get_or(&cx.ir, k("bbox"), Val::None)),
            (k("slide_title"), Val::Bool(cx.ir.gtruthy(b, k("slide_title")))),
            (k("context"), Val::Node(ctxn)),
        ];
        let n = cx.ir.new_node(items);
        out.push(Val::Node(n));
    }
    Ok(cx.ir.new_list(out))
}
fn sync_foreign_state(cx: &mut Cx, blocks: LId, fmt: &Option<Rc<str>>, attdiv: bool) -> R<()> {
    use super::{fam_f5a, fam_f5b};
    fam_f5a::flat(cx, blocks)?;
    let (puanum, hwpfam, seq, seqpos) = HT.with(|h| {
        let h = h.borrow();
        (h.puanum, h.hwpfam, h.seq.clone(), h.seqpos.clone())
    });
    fam_f5a::with_ht(|h| {
        h.seq = seq;
        h.seqpos = seqpos;
        h.puanum = puanum;
        h.hwpfam = hwpfam;
        h.att_bare = attdiv && fmt_in(fmt, &["hwp", "hwpx"]);
    });
    let cont = HT.with(|h| h.borrow().container.clone());
    fam_f5b::ST.with(|s| {
        let mut s = s.borrow_mut();
        s.cont = cont;
        s.hwpfam = hwpfam;
        s.att_bare = attdiv && fmt_in(fmt, &["hwp", "hwpx"]);
        s.puanum = puanum;
    });
    Ok(())
}

fn arg(a: &[Val], i: usize) -> R<&Val> {
    a.get(i).ok_or_else(|| Bail("missing arg".into()))
}
fn f_cleanup(cx: &mut Cx, a: &[Val]) -> R<Val> {
    let blocks = list_id(arg(a, 0)?)?;
    let none = Val::None;
    let cfg = if a.len() > 1 { &a[1] } else { &none };
    cleanup(cx, blocks, cfg)
}

pub const FNS: &[(&str, F)] = &[("cleanup", f_cleanup)];

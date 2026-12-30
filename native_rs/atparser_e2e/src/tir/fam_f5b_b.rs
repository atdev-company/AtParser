// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use super::f5c_base::lim;
use super::api::*;
use super::fam_f5b::*;
use super::fam_tables::body_style;
use super::ir::*;
use super::rx::{self};
use super::rxdata::structure as S;
use super::sym::*;
use super::F;
use crate::util::{strip, Bail, R};
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

const FAM_KEYS: [&str; 8] = ["N.", "N)", "(N)", "가.", "(가)", "①", "R.", "A."];
fn fam_key(k: Option<&'static str>) -> bool {
    k.map_or(false, |k| FAM_KEYS.contains(&k))
}
fn arg(a: &[Val], i: usize) -> R<&Val> {
    a.get(i).ok_or_else(|| Bail("arity".into()))
}
fn anode(a: &[Val], i: usize) -> R<NId> {
    node(arg(a, i)?)
}
fn aint(a: &[Val], i: usize) -> R<i64> {
    match arg(a, i)? {
        Val::Int(b) => Ok(*b),
        _ => bail("int arg"),
    }
}
fn abool(a: &[Val], i: usize) -> R<bool> {
    match arg(a, i)? {
        Val::Bool(b) => Ok(*b),
        _ => bail("bool arg"),
    }
}
fn nodes_vec(ir: &Ir, v: &Val) -> R<Vec<NId>> {
    ir.nodes_of(list_id(v)?)
}
fn cfg_of(v: &Val) -> R<Option<NId>> {
    match v {
        Val::None => Ok(None),
        Val::Node(n) => Ok(Some(*n)),
        _ => bail("cfg type"),
    }
}
fn cfg_get(ir: &Ir, cfg: Option<NId>, k: &str) -> Val {
    match cfg {
        Some(c) => ir.get(c, sym(k)).cloned().unwrap_or(Val::None),
        None => Val::None,
    }
}
fn cfg_fmt(ir: &Ir, cfg: Option<NId>) -> R<Option<Rc<str>>> {
    match cfg_get(ir, cfg, "_fmt") {
        Val::None => Ok(None),
        Val::Str(s) => Ok(Some(s)),
        v => {
            if ir.truthy(&v) {
                bail("fmt type")
            } else {
                Ok(None)
            }
        }
    }
}
fn fmt_in(f: &Option<Rc<str>>, ss: &[&str]) -> bool {
    f.as_deref().map_or(false, |x| ss.contains(&x))
}
fn non_flow(ir: &Ir, cfg: Option<NId>) -> R<bool> {
    if ir.truthy(&cfg_get(ir, cfg, "slides")) {
        return Ok(true);
    }
    let f = cfg_fmt(ir, cfg)?;
    Ok(match f {
        Some(x) => !x.is_empty() && !["docx", "doc", "odt", "rtf", "hwp", "hwpx"].contains(&&*x),
        None => false,
    })
}
fn txs(ir: &Ir, b: NId) -> R<String> {
    Ok(tx(ir, b)?.to_string())
}
fn nsp_text(ir: &Ir, b: NId) -> R<String> {
    Ok(nsp(txo(ir, b)?))
}
fn clen(s: &str) -> usize {
    s.chars().count()
}
fn src_str(ir: &Ir, b: NId) -> R<Option<Rc<str>>> {
    match sub(ir, b, HINFO, SRC)? {
        Val::Str(s) => Ok(Some(s)),
        _ => Ok(None),
    }
}
fn body_size_of(ir: &Ir, items: &[NId], skip_heads: bool) -> R<Option<f64>> {
    let mut keys: Vec<(u64, i64)> = vec![];
    for &c in items {
        let sv = sub(ir, c, STYLE, SIZE)?;
        if ir.truthy(&sv) && !(skip_heads && is_head(ir, c)) {
            let k = round1(numf(&sv)?)?.to_bits();
            let add = clen(tx(ir, c)?) as i64;
            match keys.iter_mut().find(|e| e.0 == k) {
                Some(e) => e.1 += add,
                None => keys.push((k, add)),
            }
        }
    }
    let mut best: Option<(u64, i64)> = None;
    for e in &keys {
        if best.map_or(true, |b| e.1 > b.1) {
            best = Some(*e);
        }
    }
    Ok(best.map(|b| f64::from_bits(b.0)))
}
fn eq_node(ir: &Ir, a: NId, b: NId) -> bool {
    ir.eq(&Val::Node(a), &Val::Node(b))
}

pub fn parent_score(ir: &Ir, c: NId, child: NId, first_after_prev: bool, adjacent: bool, body: Option<f64>) -> R<i64> {
    let t = nsp_text(ir, c)?;
    if t.is_empty() || clen(&t) > 80 || rx::is_search(hrx(2), &t)? || !rx::is_search(hrx(13), &t)? {
        return Ok(-1);
    }
    if ir.gtruthy(c, LIST) || ir.gtruthy(c, PLAIN_LINE) || ir.gtruthy(c, TOC_LINE) || ir.gtruthy(c, sym("_tocl")) || !role_para_pub(ir, c) || t.ends_with(':') || t.ends_with('：') || ir.gtruthy(c, COLS) || t.split(crate::util::is_space).filter(|x| !x.is_empty()).count() > 10 {
        return Ok(-1);
    }
    let mut sc = 0i64;
    let kc = num_key(txo_or_empty_get(ir, child)?, false)?.0;
    let kp = num_key(&t, false)?.0;
    let fam = kc.is_some() && kp.is_some() && fam_rank(kp.unwrap()) < fam_rank(kc.unwrap());
    let psz = sub(ir, c, STYLE, SIZE)?;
    let csz = sub(ir, child, STYLE, SIZE)?;
    let pbold = style_bold(ir, c)?;
    let face = fam
        || pbold
        || match body {
            Some(bd) if bd != 0.0 && ir.truthy(&psz) => numf(&psz)? > 1.05 * bd,
            _ => false,
        }
        || ir.gtruthy(c, TOC_LEVEL);
    if !face {
        return Ok(-1);
    }
    if fam {
        sc += 2;
    }
    if ir.truthy(&psz) && ir.truthy(&csz) && numf(&psz)? >= numf(&csz)? {
        sc += 1;
    }
    if pbold {
        sc += 1;
    }
    if first_after_prev {
        sc += 1;
    }
    if adjacent {
        sc += 1;
    }
    if ir.gtruthy(c, TOC_LEVEL) {
        sc += 3;
    }
    Ok(sc)
}
fn role_para_pub(ir: &Ir, b: NId) -> bool {
    match ir.get(b, ROLE) {
        None => true,
        Some(Val::Str(x)) => &**x == "paragraph",
        _ => false,
    }
}
fn txo_or_empty_get(ir: &Ir, b: NId) -> R<&str> {
    tx(ir, b)
}

pub fn rule_hfix(cx: &mut Cx, heads: &[NId], paras: Option<&[NId]>, cfg: Option<NId>) -> R<()> {
    let odt = cfg_fmt(&cx.ir, cfg)?.as_deref() == Some("odt");
    let peer = cx.hc.on_cfg("hfixpeer")?
        && (odt || fmt_in(&cfg_fmt(&cx.ir, cfg)?, &["docx", "doc", "rtf", "hwp", "hwpx"]) && cx.hc.on_cfg("hfixpeerw")?);
    let mut jumps: Vec<(NId, i64)> = vec![];
    let mut dotted: HashMap<Vec<i64>, NId> = HashMap::new();
    let pl: &[NId] = paras.unwrap_or(&[]);
    let pos: HashMap<NId, usize> = pl.iter().enumerate().map(|(n, b)| (*b, n)).collect();
    let body = body_size_of(&cx.ir, pl, true)?;
    let mut kl: HashMap<(Option<&'static str>, i64), i64> = HashMap::new();
    for &b in heads {
        let k = nk_text(&cx.ir, b)?.0;
        *kl.entry((k, lvl(&cx.ir, b)?)).or_insert(0) += 1;
    }
    let mut prev: Option<NId> = None;
    let hfmt_hw = {
        let f = cfg_fmt(&cx.ir, cfg)?;
        fmt_in(&f, &["hwp", "hwpx"])
    };
    for &b0 in heads {
        let mut b = b0;
        if !is_head(&cx.ir, b) {
            continue;
        }
        let (k, nums) = nk_text(&cx.ir, b)?;
        if matches!(k, Some("N.N") | Some("N.N.N")) && !nums.is_empty() {
            if let Some(&parent) = dotted.get(&nums[..nums.len() - 1].to_vec()) {
                if lvl(&cx.ir, b)? <= lvl(&cx.ir, parent)? {
                    let nl = (lvl(&cx.ir, parent)? + 1).min(lim());
                    set_(cx, b, nl)?;
                }
            }
        }
        if matches!(k, Some("N.") | Some("N.N") | Some("N.N.N")) && !nums.is_empty() {
            dotted.insert(nums.clone(), b);
        }
        let bracket = rx::is_match(hrx(44), tx(&cx.ir, b)?)?;
        if let Some(pv) = prev {
            let bl = lvl(&cx.ir, b)?;
            let pvl = lvl(&cx.ir, pv)?;
            let kc = match k {
                Some(_) => *kl.get(&(k, bl)).unwrap_or(&0),
                None => 0,
            };
            if bl > pvl + 1 && !(k.is_some() && kc >= 2) && !bracket {
                let mut best: Option<NId> = None;
                let mut bs = 1i64;
                if !pl.is_empty() && rx::findall_count(hrx(13), tx(&cx.ir, b)?)? >= 3 {
                    let lo = pos.get(&pv).map_or(-1i64, |x| *x as i64) + 1;
                    let hi = pos.get(&b).map_or(0i64, |x| *x as i64);
                    let mut n = lo;
                    while n < hi {
                        let pn = pl[n as usize];
                        let skip = cx.ir.gtruthy(pn, _ITALICSUB) || cx.ir.gtruthy(pn, _PARENP) || (cx.ir.gtruthy(pn, _CLOSER) && hfmt_hw);
                        if skip {
                            n += 1;
                            continue;
                        }
                        if cont_get(pn) != cont_get(b) {
                            n += 1;
                            continue;
                        }
                        let sc = parent_score(&cx.ir, pn, b, n == lo, n == hi - 1, body)?;
                        if sc > bs {
                            best = Some(pn);
                            bs = sc;
                        }
                        n += 1;
                    }
                }
                if let Some(bt) = best {
                    let nt = nsp(cx.ir.req_str(bt, TEXT)?);
                    cx.ir.set(bt, TEXT, vstr(&nt));
                    let nl = (lvl(&cx.ir, pv)? + 1).max(lvl(&cx.ir, b)? - 1);
                    set_(cx, bt, nl)?;
                    prev = Some(bt);
                    if lvl(&cx.ir, b)? > lvl(&cx.ir, bt)? + 1 {
                        let nl = lvl(&cx.ir, bt)? + 1;
                        set_(cx, b, nl)?;
                    }
                } else {
                    let old = lvl(&cx.ir, b)?;
                    let nl = lvl(&cx.ir, pv)? + 1;
                    set_(cx, b, nl)?;
                    if peer && lvl(&cx.ir, b)? < old {
                        jumps.push((b, old));
                    }
                }
            }
        }
        prev = Some(b);
        b = b0;
        let _ = b;
    }
    let hs2: Vec<NId> = heads.iter().copied().filter(|x| is_head(&cx.ir, *x)).collect();
    for (b, old) in jumps {
        let i = hs2.iter().position(|x| eq_node(&cx.ir, *x, b)).ok_or_else(|| Bail("index".into()))?;
        let mut run: Vec<NId> = vec![];
        for &h2 in &hs2[i + 1..] {
            let l2 = lvl(&cx.ir, h2)?;
            if l2 < old {
                break;
            }
            if l2 == old && same_face(&cx.ir, b, h2)? && {
                let (sa, sb) = (sub(&cx.ir, b, HINFO, SRC)?, sub(&cx.ir, h2, HINFO, SRC)?);
                cx.ir.eq(&sa, &sb)
            } && nk_text(&cx.ir, h2)?.0 == nk_text(&cx.ir, b)?.0
            {
                run.push(h2);
            }
        }
        if run.len() > 1 && !odt {
            for &h2 in &run {
                let nl = lvl(&cx.ir, b)?;
                set_(cx, h2, nl)?;
                cx.ir.set(h2, super::sym::sym("_peerfix"), Val::Bool(true));
            }
        }
        if run.len() == 1 {
            let nl = lvl(&cx.ir, b)?;
            set_(cx, run[0], nl)?;
            cx.ir.set(run[0], super::sym::sym("_peerfix"), Val::Bool(true));
        }
    }
    Ok(())
}
fn nk_text(ir: &Ir, b: NId) -> R<NK> {
    num_key(tx(ir, b)?, false)
}

pub fn rule_solohead(cx: &mut Cx, paras: &[NId], cfg: Option<NId>) -> R<()> {
    if paras.is_empty() {
        return Ok(());
    }
    if paras.iter().any(|b| is_head(&cx.ir, *b)) && !cx.hc.on_cfg("leadcaps")? {
        return Ok(());
    }
    let mut bsel: Option<NId> = None;
    for &x in paras {
        if !strip(txo(&cx.ir, x)?).is_empty() && !cx.ir.gtruthy(x, _MAST) {
            let ok = match cx.ir.get(x, ROLE) {
                None => true,
                Some(Val::Str(r)) => !["header", "footer", "comment", "footnote", "endnote"].contains(&&**r),
                _ => true,
            };
            if ok {
                bsel = Some(x);
                break;
            }
        }
    }
    let b = match bsel {
        Some(b) => b,
        None => return Ok(()),
    };
    if cont_truthy(b) || cx.ir.gtruthy(b, LIST) || !role_para_pub(&cx.ir, b) {
        return Ok(());
    }
    let btext = cx.ir.req_str(b, TEXT)?.to_string();
    let t = nsp(&btext);
    let st_bold = style_bold(&cx.ir, b)?;
    let st_size = style_size(&cx.ir, b)?;
    let mut plain = false;
    if !st_bold {
        let n_t = clen(&t);
        if !cx.hc.on_cfg("plainsolo")? || paras.iter().any(|x| is_head(&cx.ir, *x)) || !(15 <= n_t && n_t <= 150) || t.split(crate::util::is_space).filter(|x| !x.is_empty()).count() < 3 {
            return Ok(());
        }
        plain = true;
    }
    if clen(&t) > 200 || strip(&btext).contains('\n') || rx::is_search(hrx(50), &t)? || (t.ends_with('.') && !(is_caps(&t) == Some(true))) {
        return Ok(());
    }
    let mut body = body_size_of(&cx.ir, paras, false)?;
    let blocks_v = cfg_get(&cx.ir, cfg, "_blocks");
    if plain {
        if cfg.is_none() {
            return bail("cfg None");
        }
        if cx.ir.truthy(&blocks_v) {
            let l = list_id(&blocks_v)?;
            body = Some(body_style(cx, l)?.0);
        }
        match body {
            Some(bd) if bd != 0.0 && st_size >= 1.15 * bd - 0.01 => {}
            _ => return Ok(()),
        }
    } else {
        let big = match body {
            Some(bd) if bd != 0.0 => st_size > bd + 0.5,
            _ => false,
        };
        if !(is_caps(&t) == Some(true) || big) {
            return Ok(());
        }
    }
    if is_head(&cx.ir, b) {
        return Ok(());
    }
    if paras.len() < 3 {
        let mut any_table = false;
        if plain {
            if cfg.is_none() {
                return bail("cfg None");
            }
            if cx.ir.truthy(&blocks_v) {
                for x in cx.ir.nodes_of(list_id(&blocks_v)?)? {
                    if t_eq(&cx.ir, &Val::Node(x), "table")? {
                        any_table = true;
                        break;
                    }
                }
            }
        }
        if !(plain && any_table) {
            return Ok(());
        }
    }
    let hs: Vec<NId> = paras.iter().copied().filter(|x| is_head(&cx.ir, *x)).collect();
    if !hs.is_empty() {
        let pos: HashMap<NId, usize> = paras.iter().enumerate().map(|(n, x)| (*x, n)).collect();
        let (p0, pb) = (pos.get(&hs[0]).ok_or_else(|| Bail("pos".into()))?, pos.get(&b).ok_or_else(|| Bail("pos".into()))?);
        let mut mn = i64::MAX;
        for x in &hs {
            mn = mn.min(lvl(&cx.ir, *x)?);
        }
        if p0 < pb || mn != 1 || !(is_caps(&t) == Some(true)) || t.split(crate::util::is_space).filter(|x| !x.is_empty()).count() < 3 {
            return Ok(());
        }
        let mut h1: Vec<NId> = vec![];
        for x in &hs {
            if lvl(&cx.ir, *x)? == 1 {
                h1.push(*x);
            }
        }
        let ctr = |ir: &Ir, x: NId| -> R<bool> {
            let al = sub(ir, x, PINFO, ALIGN)?;
            if !ir.truthy(&al) {
                return Ok(false);
            }
            match al {
                Val::Str(s) => {
                    let u = s.to_uppercase();
                    Ok(u == "CENTER" || u == "CENTRE")
                }
                _ => bail("align type"),
            }
        };
        let lc2 = cx.hc.on_cfg("leadcaps2")? && ctr(&cx.ir, b)? && h1.len() >= 2 && {
            let mut all = true;
            for x in &h1 {
                let c1 = ctr(&cx.ir, *x)?;
                if c1 {
                    all = false;
                    break;
                }
                let xt = nsp_text(&cx.ir, *x)?;
                if is_caps(&xt) == Some(true) {
                    all = false;
                    break;
                }
                if !(style_size(&cx.ir, *x)? <= st_size + 0.1) {
                    all = false;
                    break;
                }
            }
            all
        };
        if !lc2 {
            for x in &hs {
                if lvl(&cx.ir, *x)? == 1 && num_key(tx(&cx.ir, *x)?, true)?.0.is_none() {
                    return Ok(());
                }
            }
        }
        for x in &hs {
            let nl = (lvl(&cx.ir, *x)? + 1).min(lim());
            set_(cx, *x, nl)?;
        }
    }
    cx.ir.set(b, TEXT, vstr(&t));
    set_(cx, b, 1)?;
    Ok(())
}

pub fn rule_famfill(cx: &mut Cx, paras: &[NId], famlong: bool) -> R<()> {
    let pos: HashMap<NId, usize> = paras.iter().enumerate().map(|(n, b)| (*b, n)).collect();
    let heads: Vec<NId> = paras.iter().copied().filter(|b| is_head(&cx.ir, *b)).collect();
    for &h in &heads {
        if !is_head(&cx.ir, h) {
            continue;
        }
        let (k, nums) = num_key(tx(&cx.ir, h)?, true)?;
        if !fam_key(k) || nums.is_empty() {
            continue;
        }
        for step in [1i64, -1i64] {
            let mut cur = h;
            let mut cn = nums.clone();
            let mut n = *pos.get(&h).ok_or_else(|| Bail("pos".into()))? as i64 + step;
            while 0 <= n && (n as usize) < paras.len() {
                let c = paras[n as usize];
                if is_head(&cx.ir, c) && lvl(&cx.ir, c)? <= lvl(&cx.ir, cur)? {
                    let (k2, n2) = num_key(tx(&cx.ir, c)?, true)?;
                    if k2 == k && !n2.is_empty() && n2[..n2.len() - 1] == cn[..cn.len() - 1] && n2[n2.len() - 1] == cn[cn.len() - 1] + step {
                        cur = c;
                        cn = n2;
                        n += step;
                        continue;
                    }
                    break;
                }
                let (k2, n2) = num_key(tx(&cx.ir, c)?, true)?;
                if k2 == k && !n2.is_empty() {
                    if n2[..n2.len() - 1] == cn[..cn.len() - 1]
                        && n2[n2.len() - 1] == cn[cn.len() - 1] + step
                        && !is_head(&cx.ir, c)
                        && (title_line(&cx.ir, c, 80, false)? || (famlong && matches!(sub(&cx.ir, h, HINFO, SRC)?, Val::Str(s) if &*s == "bold") && ir_truthy_val(&cx.ir, &bold_line_pub(&cx.ir, c, 300)?)))
                        && same_face(&cx.ir, c, h)?
                        && cont_get(c) == cont_get(h)
                    {
                        let nt = nsp(cx.ir.req_str(c, TEXT)?);
                        cx.ir.set(c, TEXT, vstr(&nt));
                        cx.ir.pop(c, LIST);
                        let hl = lvl(&cx.ir, h)?;
                        set_(cx, c, hl)?;
                        cur = c;
                        cn = n2;
                        n += step;
                        continue;
                    }
                    break;
                }
                n += step;
            }
        }
    }
    Ok(())
}
fn ir_truthy_val(ir: &Ir, v: &Val) -> bool {
    ir.truthy(v)
}
fn bold_line_pub(ir: &Ir, b: NId, maxlen: usize) -> R<Val> {
    bold_line_impl(ir, b, maxlen)
}
fn bold_line_impl(ir: &Ir, b: NId, maxlen: usize) -> R<Val> {
    let raw = txo(ir, b)?;
    let t = nsp(raw);
    if t.is_empty() || clen(&t) > maxlen || strip(raw).contains('\n') {
        return Ok(Val::Bool(false));
    }
    let bold = sub(ir, b, STYLE, BOLD)?;
    if !ir.truthy(&bold) {
        return Ok(bold);
    }
    Ok(Val::Bool(role_para_pub(ir, b) && !ir.gtruthy(b, PLAIN_LINE) && !ir.gtruthy(b, TOC_LINE) && !ir.gtruthy(b, COLS)))
}

pub fn rule_famgap(cx: &mut Cx, paras: &[NId]) -> R<()> {
    let heads: Vec<NId> = paras.iter().copied().filter(|b| is_head(&cx.ir, *b)).collect();
    let pos: HashMap<NId, usize> = paras.iter().enumerate().map(|(n, b)| (*b, n)).collect();
    let mut hk: Vec<(NId, &'static str, i64)> = vec![];
    for &h in &heads {
        let (k, nums) = num_key(tx(&cx.ir, h)?, true)?;
        if fam_key(k) && nums.len() == 1 {
            hk.push((h, k.unwrap(), nums[0]));
        }
    }
    for w in 0..hk.len().saturating_sub(1) {
        let (h, k, n) = hk[w];
        let (h2, k2, m) = hk[w + 1];
        if k2 != k || m - n < 2 || lvl(&cx.ir, h)? != lvl(&cx.ir, h2)? || cont_get(h) != cont_get(h2) {
            continue;
        }
        let (ph, ph2) = (*pos.get(&h).ok_or_else(|| Bail("pos".into()))?, *pos.get(&h2).ok_or_else(|| Bail("pos".into()))?);
        let seg: Vec<NId> = if ph + 1 <= ph2 { paras[ph + 1..ph2].to_vec() } else { vec![] };
        let hl = lvl(&cx.ir, h)?;
        let mut stop = false;
        for &c in &seg {
            if is_head(&cx.ir, c) && lvl(&cx.ir, c)? <= hl {
                stop = true;
                break;
            }
        }
        if stop {
            continue;
        }
        let mut mem: Vec<(NId, i64)> = vec![];
        for &c in &seg {
            let nk = num_key(tx(&cx.ir, c)?, true)?;
            if nk.0 == Some(k) && nk.1.len() == 1 {
                mem.push((c, nk.1[0]));
            }
        }
        let want: Vec<i64> = ((n + 1)..m).collect();
        if mem.iter().map(|x| x.1).collect::<Vec<_>>() != want {
            continue;
        }
        let mut all = true;
        for (c, _) in &mem {
            if !(title_line(&cx.ir, *c, 160, true)? && cont_get(*c) == cont_get(h) && !is_head(&cx.ir, *c)) {
                all = false;
                break;
            }
        }
        if !all {
            continue;
        }
        for (c, _) in &mem {
            let nt = nsp(cx.ir.req_str(*c, TEXT)?);
            cx.ir.set(*c, TEXT, vstr(&nt));
            cx.ir.pop(*c, LIST);
            let hl = lvl(&cx.ir, h)?;
            set_(cx, *c, hl)?;
            let sz = sub(&cx.ir, h, STYLE, SIZE)?;
            cx.ir.set(*c, _FAMSZ, sz);
        }
    }
    Ok(())
}

pub fn rule_bigsec(cx: &mut Cx, paras: &[NId], allb: &[NId]) -> R<()> {
    let idx: HashMap<NId, usize> = allb.iter().enumerate().map(|(n, b)| (*b, n)).collect();
    for (n, &b) in paras.iter().enumerate() {
        if is_head(&cx.ir, b) || cont_truthy(b) || !title_line(&cx.ir, b, 60, false)? {
            continue;
        }
        let (k, nums) = num_key(tx(&cx.ir, b)?, false)?;
        if !fam_key(k) || nums.is_empty() || nums[nums.len() - 1] != 1 {
            continue;
        }
        let mut prev: Option<NId> = None;
        for q in (0..n).rev() {
            if is_head(&cx.ir, paras[q]) {
                prev = Some(paras[q]);
                break;
            }
        }
        let mut mem = vec![b];
        let mut last = nums.clone();
        for &c in &paras[n + 1..] {
            if is_head(&cx.ir, c) {
                match prev {
                    None => break,
                    Some(p) => {
                        if lvl(&cx.ir, c)? <= lvl(&cx.ir, p)? {
                            break;
                        }
                    }
                }
            }
            let (k2, n2) = num_key(tx(&cx.ir, c)?, false)?;
            if k2 == k && !n2.is_empty() && n2[..n2.len() - 1] == last[..last.len() - 1] && n2[n2.len() - 1] == last[last.len() - 1] + 1 && !cont_truthy(c) {
                if !title_line(&cx.ir, c, 60, false)? || is_head(&cx.ir, c) || !same_face(&cx.ir, c, b)? {
                    break;
                }
                mem.push(c);
                last = n2;
            }
        }
        if mem.len() < 2 {
            continue;
        }
        let mut big = 0i64;
        for j in 0..mem.len() - 1 {
            let (a, z) = (idx.get(&mem[j]), idx.get(&mem[j + 1]));
            let (a, z) = match (a, z) {
                (Some(a), Some(z)) => (*a, *z),
                _ => break,
            };
            let (mut np, mut nh) = (0i64, 0i64);
            let mut objs: HashSet<(u8, i64)> = HashSet::new();
            if a + 1 < z {
                for &x in &allb[a + 1..z] {
                    let xt = cx.ir.req(x, T)?.clone();
                    if matches!(&xt, Val::Str(s) if &**s == "p") {
                        if let Some(bx) = cont_get(x).filter(|v| *v != 0) {
                            objs.insert((0, bx));
                        } else if is_head(&cx.ir, x) {
                            nh += 1;
                        } else if !strip(txo(&cx.ir, x)?).is_empty() {
                            np += 1;
                        }
                    } else if matches!(&xt, Val::Str(s) if ["table", "figure", "multi"].contains(&&**s)) {
                        objs.insert((1, x as i64));
                    }
                }
            }
            if (np >= 3 && !objs.is_empty()) || nh >= 2 {
                big += 1;
            }
        }
        if big < 1.max((mem.len() as i64 - 1 + 1) / 2) {
            continue;
        }
        let lv = (match prev {
            Some(p) => lvl(&cx.ir, p)?,
            None => 0,
        } + 1)
            .min(lim());
        for &m in &mem {
            let nt = nsp(cx.ir.req_str(m, TEXT)?);
            cx.ir.set(m, TEXT, vstr(&nt));
            cx.ir.pop(m, LIST);
            set_(cx, m, lv)?;
        }
    }
    Ok(())
}

pub fn rule_encl(cx: &mut Cx, paras: &[NId], bullets: bool, circ: bool, bul: bool, samesib: bool, bul2: bool, bul3: bool) -> R<()> {
    let mut anchor: Option<i64> = None;
    let mut anchor_b: Option<NId> = None;
    let mut base: Option<i64> = None;
    let mut stack: Vec<String> = vec![];
    let mut lastbr: i64 = 99;
    let mut pend: Vec<NId> = vec![];
    let mut seenshp: HashSet<String> = HashSet::new();
    let mut lastbul: Option<i64> = None;
    let mut faces: Vec<(String, NId)> = vec![];
    let bracket = |ir: &Ir, b: NId| -> R<bool> { rx::is_match(srx_(S::BRACKET_RE), txo(ir, b)?) };
    for &b in paras {
        if !is_head(&cx.ir, b) {
            continue;
        }
        let mut src = src_str(&cx.ir, b)?;
        let s_is = |s: &Option<Rc<str>>, x: &str| s.as_deref() == Some(x);
        let s_in = |s: &Option<Rc<str>>, xs: &[&str]| s.as_deref().map_or(false, |v| xs.contains(&v));
        if !pend.is_empty() && !(s_is(&src, "circ") && lvl(&cx.ir, b)? >= lastbr) {
            let nb = s_in(&src, &["bracket", "box"]) || (s_in(&src, &["style", "bold"]) && bracket(&cx.ir, b)?);
            if !(nb && pend.len() >= 2) {
                anchor = Some(lvl(&cx.ir, *pend.last().unwrap())?);
                base = None;
                stack = vec![];
            }
            pend = vec![];
        }
        if s_in(&src, &["style", "bold"]) && bracket(&cx.ir, b)? {
            src = Some(Rc::from("bracket"));
        }
        if s_in(&src, &["bracket", "box"]) {
            if anchor.is_none() && base.is_none() {
                continue;
            }
            if samesib && s_is(&src, "box") && anchor_b.is_some() && base.is_none() && stack.is_empty() && face_eq_pub(&cx.ir, b, anchor_b.unwrap())? {
                let al = lvl(&cx.ir, anchor_b.unwrap())?;
                set_(cx, b, al)?;
                anchor = Some(lvl(&cx.ir, b)?);
                anchor_b = Some(b);
                continue;
            }
            let t = lstrip_s(txo(&cx.ir, b)?).to_string();
            let first = t.chars().next();
            let mut kind = match first {
                None => return bail("t[0] IndexError"),
                Some(c) => {
                    if "<〈[【《≪".contains(c) {
                        format!("br{}", c)
                    } else {
                        "box".to_string()
                    }
                }
            };
            const ANGLES: [char; 5] = ['<', '\u{ff1c}', '\u{3008}', '\u{2329}', '\u{27e8}'];
            if first.map_or(false, |c| ANGLES.contains(&c)) && cx.hc.on("anglekind")? {
                let mut found = None;
                for k in &stack {
                    if k.chars().nth(2).map_or(false, |c| k.chars().count() == 3 && ANGLES.contains(&c)) {
                        if let Some((_, f)) = faces.iter().find(|(n, _)| n == k) {
                            if one_look(&cx.ir, b, *f)? {
                                found = Some(k.clone());
                                break;
                            }
                        }
                    }
                }
                if let Some(k) = found {
                    kind = k;
                }
                faces.retain(|(n, _)| *n != kind);
                faces.push((kind.clone(), b));
            }
            let rest: String = t.chars().skip(1).collect();
            let rest = strip(&rest);
            let tok = rest.split(crate::util::is_space).next().unwrap_or("");
            let mut shp = String::new();
            let mut inrun = false;
            for ch in tok.chars() {
                let isn = ch.is_ascii_digit() || ('\u{2460}'..='\u{2473}').contains(&ch) || ('\u{2776}'..='\u{2793}').contains(&ch) || ('\u{3260}'..='\u{327f}').contains(&ch);
                if isn {
                    if !inrun {
                        shp.push('N');
                    }
                    inrun = true;
                } else {
                    inrun = false;
                    shp.push(ch);
                }
            }
            let par = shp.contains('N') && seenshp.contains(&shp);
            if shp.contains('N') {
                seenshp.insert(shp.clone());
            }
            if bul3 && lastbul.is_some() && kind != "box" && !par && !rx::is_match(hrx(52), &t)? {
                let nl = (lastbul.unwrap() + 1).min(lim());
                set_(cx, b, nl)?;
                continue;
            }
            lastbul = None;
            let d: i64;
            if kind == "box" {
                d = 0;
            } else if let Some(p) = stack.iter().position(|x| *x == kind) {
                d = p as i64;
                stack.truncate(p + 1);
            } else {
                stack.push(kind.clone());
                d = stack.len() as i64 - 1;
            }
            let lv = (base.or(anchor).unwrap() + 1 + d).min(lim());
            set_(cx, b, lv)?;
            lastbr = lv;
        } else if circ && s_is(&src, "circ") && !stack.is_empty() && lvl(&cx.ir, b)? >= lastbr {
            pend.push(b);
            continue;
        } else if bul && s_is(&src, "bullet") && !stack.is_empty() && base.is_none() && lvl(&cx.ir, b)? >= lastbr {
            if (bullets || bul2) && anchor.is_some() {
                let nl = (anchor.unwrap() + 1 + stack.len() as i64).min(lim());
                set_(cx, b, nl)?;
                lastbul = Some(lvl(&cx.ir, b)?);
            }
            continue;
        } else if s_is(&src, "bullet") {
            let mut big = false;
            if bullets && anchor.is_some() && anchor_b.is_some() {
                let sb = sub(&cx.ir, b, STYLE, SIZE)?;
                let sa = sub(&cx.ir, anchor_b.unwrap(), STYLE, SIZE)?;
                big = ["hwp", "hwpx"].iter().any(|f| cx.hc.fmt_is(f)) && cx.hc.on("hwpbulbig")? && (cx.ir.truthy(&sb) && cx.ir.truthy(&sa)) && numf(&sb)? >= 1.15 * numf(&sa)?;
            }
            if bullets && anchor.is_some() && !big {
                let nl = (anchor.unwrap() + 1).min(lim());
                set_(cx, b, nl)?;
            }
            base = Some(lvl(&cx.ir, b)?);
            stack = vec![];
            lastbul = None;
        } else {
            anchor = Some(lvl(&cx.ir, b)?);
            anchor_b = Some(b);
            base = None;
            stack = vec![];
            lastbul = None;
        }
    }
    Ok(())
}
fn srx_(i: usize) -> super::rx::Rx {
    super::rx::Rx(S::PATS, i)
}
fn lstrip_s(s: &str) -> &str {
    crate::util::lstrip(s)
}
fn face_eq_pub(ir: &Ir, a: NId, b: NId) -> R<bool> {
    let (sa, sb) = (sub(ir, a, STYLE, SIZE)?, sub(ir, b, STYLE, SIZE)?);
    if !(ir.truthy(&sa) && ir.truthy(&sb)) {
        return Ok(false);
    }
    Ok((numf(&sa)? - numf(&sb)?).abs() < 0.3 && style_bold(ir, a)? == style_bold(ir, b)? && matches!(sub(ir, b, HINFO, SRC)?, Val::Str(s) if ["style", "bold", "outline"].contains(&&*s)))
}

fn szv(ir: &Ir, b: NId) -> R<f64> {
    let f = ir.get(b, _FAMSZ).cloned().unwrap_or(Val::None);
    if ir.truthy(&f) {
        return numf(&f);
    }
    style_size(ir, b)
}
fn szsib_ok(ir: &Ir, heads: &[NId], szs: &[f64], bi: usize, b: NId, top: NId) -> R<bool> {
    let szb = szs[bi];
    if lvl(ir, b)? != lvl(ir, top)? || szb <= 0.0 {
        return Ok(false);
    }
    let (ob, ot) = (ir.get(b, OUTLINE).cloned().unwrap_or(Val::None), ir.get(top, OUTLINE).cloned().unwrap_or(Val::None));
    if !matches!(ob, Val::None) && ir.eq(&ob, &ot) {
        return Ok(false);
    }
    let ti = heads.iter().position(|h| eq_node(ir, *h, top)).ok_or_else(|| Bail("index".into()))?;
    let bl = lvl(ir, b)?;
    let mut any = false;
    if ti + 1 < bi {
        for j in ti + 1..bi {
            if lvl(ir, heads[j])? > bl && 0.0 < szs[j] && szs[j] < szb - 0.4 {
                any = true;
                break;
            }
        }
    }
    if !any {
        return Ok(false);
    }
    let bold = style_bold(ir, b)?;
    for j in 0..ti {
        if szs[j] > 0.0 && lvl(ir, heads[j])? == bl && matches!(ir.get(heads[j], OUTLINE), None | Some(Val::None)) && (szs[j] - szb).abs() <= 0.4 && style_bold(ir, heads[j])? == bold {
            return Ok(true);
        }
    }
    Ok(false)
}
fn bounded_num(t: &str, mj: &str) -> bool {
    let is_d = |c: char| c.is_ascii_digit() || crate::unitab::is_nd(c);
    let tc: Vec<char> = t.chars().collect();
    let mc: Vec<char> = mj.chars().collect();
    if mc.is_empty() || tc.len() < mc.len() {
        return mc.is_empty();
    }
    for a in 0..=(tc.len() - mc.len()) {
        if tc[a..a + mc.len()] == mc[..] && (a == 0 || !is_d(tc[a - 1])) && (a + mc.len() == tc.len() || !is_d(tc[a + mc.len()])) {
            return true;
        }
    }
    false
}

pub fn rule_sizestack(cx: &mut Cx, heads: &[NId], cfg: Option<NId>) -> R<()> {
    if non_flow(&cx.ir, cfg)? {
        return Ok(());
    }
    let mut gap = false;
    for b in heads {
        if cx.ir.gtruthy(*b, OUTLINE) {
            gap = true;
            break;
        }
    }
    let gapmode_hybrid = match std::env::var("ATPARSER_SIZESTACK_GAP") {
        Ok(v) => v == "hybrid",
        Err(std::env::VarError::NotPresent) => true,
        Err(_) => false,
    };
    let olsame = cx.hc.on_cfg("olsame")?;
    let szsib = cx.hc.on_cfg("szsib")?;
    let n = heads.len();
    let mut szs: Vec<f64> = Vec::with_capacity(n);
    for b in heads {
        szs.push(szv(&cx.ir, *b)?);
    }
    let mut szcnt: Vec<((i64, u64), i64)> = vec![];
    for (i, b) in heads.iter().enumerate() {
        match cx.ir.get(*b, OUTLINE) {
            None | Some(Val::None) => {}
            Some(Val::Int(o)) => {
                let k = (*o, round1(szs[i])?.to_bits());
                match szcnt.iter_mut().find(|e| e.0 == k) {
                    Some(e) => e.1 += 1,
                    None => szcnt.push((k, 1)),
                }
            }
            _ => return bail("outline type"),
        }
    }
    let cnt = |m: &Vec<((i64, u64), i64)>, k: (i64, u64)| m.iter().find(|e| e.0 == k).map_or(0, |e| e.1);
    let numsib = cx.hc.on_cfg("numsibss")?;
    let fmt = cfg_fmt(&cx.ir, cfg)?;
    let tocleaf = cx.hc.on_cfg("tocleafss")? && fmt_in(&fmt, &["hwp", "hwpx"]);
    let attss = cx.hc.on_cfg("attachss")?;
    let attw = cx.hc.on_cfg("attsib")?;
    let mut bad: HashSet<NId> = HashSet::new();
    if attw {
        let mut seen: HashSet<&'static str> = HashSet::new();
        for (i, &b) in heads.iter().enumerate() {
            let k = nk_text_pub(&cx.ir, b)?.0;
            let t = tx(&cx.ir, b)?;
            if att_any(t, true)? && !rx::is_match(hrx(36), t)? {
                let mut found = false;
                for &h in &heads[i + 1..] {
                    let hk = nk_text_pub(&cx.ir, h)?.0;
                    if let Some(hk) = hk {
                        if seen.contains(hk) {
                            found = true;
                            break;
                        }
                    }
                }
                if found {
                    bad.insert(b);
                }
            }
            if let Some(k) = k {
                seen.insert(k);
            }
        }
    }
    let isatt = |cx: &Cx, x: NId| -> R<bool> { Ok(att_any(tx(&cx.ir, x)?, attw)? && !bad.contains(&x)) };
    let mut att_lv: Option<i64> = None;
    let mut att_seen = false;
    let mut lastnum: HashMap<&'static str, (Vec<i64>, usize)> = HashMap::new();
    let mut stack: Vec<usize> = vec![];
    let mut opened: Vec<usize> = vec![];
    for bi in 0..n {
        let b = heads[bi];
        while let Some(&s) = stack.last() {
            if !(szs[s] > szs[bi] + 0.4) {
                stack.pop();
            } else {
                break;
            }
        }
        while let Some(&o) = opened.last() {
            if lvl(&cx.ir, heads[o])? >= lvl(&cx.ir, b)? {
                opened.pop();
            } else {
                break;
            }
        }
        let (nk, nn) = if numsib { nk_text_pub(&cx.ir, b)? } else { (None, vec![]) };
        let mut sib_ok = false;
        if nk.is_some() && !nn.is_empty() && lastnum.contains_key(nk.unwrap()) {
            let (pn, pi) = lastnum.get(nk.unwrap()).unwrap().clone();
            let p = heads[pi];
            sib_ok = !pn.is_empty()
                && pn.len() == nn.len()
                && nn[nn.len() - 1] == pn[pn.len() - 1] + 1
                && nn[..nn.len() - 1] == pn[..pn.len() - 1]
                && lvl(&cx.ir, p)? == lvl(&cx.ir, b)?
                && !stack.is_empty()
                && heads[*stack.last().unwrap()] != p
                && {
                    let mut all = true;
                    if pi + 1 < bi {
                        for &h in &heads[pi + 1..bi] {
                            if !(lvl(&cx.ir, h)? > lvl(&cx.ir, p)?) {
                                all = false;
                                break;
                            }
                        }
                    }
                    all
                };
        }
        if nk.is_some() && !nn.is_empty() {
            lastnum.insert(nk.unwrap(), (nn.clone(), bi));
        }
        let bl = lvl(&cx.ir, b)?;
        let top = stack.last().copied();
        let topl = match top {
            Some(t) => Some(lvl(&cx.ir, heads[t])?),
            None => None,
        };
        if sib_ok && bl <= topl.unwrap() {
        } else if top.is_some() && cx.ir.gtruthy(b, _TSPEER) && bl <= topl.unwrap() {
        } else if top.is_some()
            && bl <= topl.unwrap()
            && olsame
            && !matches!(cx.ir.get(b, OUTLINE), None | Some(Val::None))
            && {
                let (ob, ot) = (cx.ir.get(b, OUTLINE).cloned().unwrap(), cx.ir.get(heads[top.unwrap()], OUTLINE).cloned().unwrap_or(Val::None));
                cx.ir.eq(&ob, &ot)
            }
            && bl == topl.unwrap()
            && {
                let o = match cx.ir.get(b, OUTLINE) {
                    Some(Val::Int(o)) => *o,
                    _ => return bail("outline type"),
                };
                cnt(&szcnt, (o, round1(szs[top.unwrap()])?.to_bits())) == 1 && cnt(&szcnt, (o, round1(szs[bi])?.to_bits())) >= 3
            }
        {
        } else if top.is_some()
            && attss
            && bl <= topl.unwrap()
            && isatt(cx, b)?
            && ((attw && att_lv.is_some() && isatt(cx, heads[top.unwrap()])?) || !isatt(cx, heads[top.unwrap()])?)
            && (att_lv.is_some() || (bl == topl.unwrap() && topl.unwrap() >= 2))
        {
            if att_lv.is_some() && bl != att_lv.unwrap() {
                set_(cx, b, att_lv.unwrap())?;
            }
        } else if top.is_some() && szsib && szsib_ok(&cx.ir, heads, &szs, bi, b, heads[top.unwrap()])? {
        } else if top.is_some() && bl <= topl.unwrap() {
            let old = bl;
            let nl = (topl.unwrap() + 1).min(lim());
            set_(cx, b, nl)?;
            if cx.hc.on_cfg("sssub")? && fmt_in(&fmt, &["odt", "docx"]) && lvl(&cx.ir, b)? > old {
                for hi in bi + 1..n {
                    let h = heads[hi];
                    let hl = lvl(&cx.ir, h)?;
                    if hl <= old {
                        break;
                    }
                    let ht = nsp(txo(&cx.ir, h)?);
                    let m = match super::fam_f5b::rmatch(hrx(10), &ht)? {
                        Some(m) => m,
                        None => break,
                    };
                    let mj = m.group(1).unwrap();
                    if let Some(t) = top {
                        if bounded_num(txo(&cx.ir, heads[t])?, &mj) {
                            break;
                        }
                    }
                    let mut dup = false;
                    for &x in &heads[..bi] {
                        let xt = nsp(txo(&cx.ir, x)?);
                        if super::fam_f5b::rmatch(hrx(10), &xt)?.is_some() && lvl(&cx.ir, x)? == hl {
                            dup = true;
                            break;
                        }
                    }
                    if dup {
                        break;
                    }
                    let nl = (hl + lvl(&cx.ir, b)? - old).min(lim());
                    set_(cx, h, nl)?;
                }
            }
        } else if gap && gapmode_hybrid && top.is_some() && bl > topl.unwrap() + 1 {
            let mut mid: Vec<usize> = vec![];
            for &o in &opened {
                let ol = lvl(&cx.ir, heads[o])?;
                if topl.unwrap() < ol && ol < bl {
                    mid.push(o);
                }
            }
            let gb = cx.hc.on_cfg("gapbold")? && super::fam_f5b::rmatch(hrx(10), &nsp(txo(&cx.ir, b)?))?.is_some() && {
                let mut any = false;
                for &h in &mid {
                    if (szs[h] - szs[bi]).abs() <= 0.4 && super::fam_f5b::rmatch(hrx(10), &nsp(txo(&cx.ir, heads[h])?))?.is_none() && !cx.ir.gtruthy(heads[h], OUTLINE) {
                        any = true;
                        break;
                    }
                }
                any
            };
            let skip1 = cx.ir.gtruthy(b, OUTLINE) && mid.iter().any(|&h| (szs[h] - szs[bi]).abs() <= 0.4);
            if !skip1 && !gb {
                set_(cx, b, topl.unwrap() + 1)?;
            }
        }
        let bl = lvl(&cx.ir, b)?;
        if attss && !att_seen && isatt(cx, b)? && (bl == 2 || rx::is_match(hrx(36), tx(&cx.ir, b)?)?) {
            att_seen = true;
            att_lv = if bl >= 2 { Some(bl) } else { None };
        }
        while let Some(&s) = stack.last() {
            if lvl(&cx.ir, heads[s])? >= bl {
                stack.pop();
            } else {
                break;
            }
        }
        if !(tocleaf && rx::is_match(hrx(35), strip(tx(&cx.ir, b)?))?) {
            stack.push(bi);
        }
        while let Some(&o) = opened.last() {
            if lvl(&cx.ir, heads[o])? >= bl {
                opened.pop();
            } else {
                break;
            }
        }
        opened.push(bi);
    }
    Ok(())
}
fn nk_text_pub(ir: &Ir, b: NId) -> R<NK> {
    num_key(tx(ir, b)?, false)
}

fn f_parent_score(cx: &mut Cx, a: &[Val]) -> R<Val> {
    let a = state_arg(cx, a, 5)?;
    let body = match arg(a, 4)? {
        Val::None => None,
        v => Some(numf(v)?),
    };
    Ok(Val::Int(parent_score(&cx.ir, anode(a, 0)?, anode(a, 1)?, abool(a, 2)?, abool(a, 3)?, body)?))
}
fn f_hfix(cx: &mut Cx, a: &[Val]) -> R<Val> {
    let a = state_arg(cx, a, 3)?;
    let h = nodes_vec(&cx.ir, arg(a, 0)?)?;
    let p = match arg(a, 1)? {
        Val::None => None,
        v => Some(nodes_vec(&cx.ir, v)?),
    };
    let c = cfg_of(arg(a, 2)?)?;
    rule_hfix(cx, &h, p.as_deref(), c)?;
    Ok(Val::None)
}
fn f_solohead(cx: &mut Cx, a: &[Val]) -> R<Val> {
    let a = state_arg(cx, a, 2)?;
    let p = nodes_vec(&cx.ir, arg(a, 0)?)?;
    let c = cfg_of(arg(a, 1)?)?;
    rule_solohead(cx, &p, c)?;
    Ok(Val::None)
}
fn f_famfill(cx: &mut Cx, a: &[Val]) -> R<Val> {
    let a = state_arg(cx, a, 2)?;
    let p = nodes_vec(&cx.ir, arg(a, 0)?)?;
    rule_famfill(cx, &p, abool(a, 1)?)?;
    Ok(Val::None)
}
fn f_famgap(cx: &mut Cx, a: &[Val]) -> R<Val> {
    let a = state_arg(cx, a, 1)?;
    let p = nodes_vec(&cx.ir, arg(a, 0)?)?;
    rule_famgap(cx, &p)?;
    Ok(Val::None)
}
fn f_bigsec(cx: &mut Cx, a: &[Val]) -> R<Val> {
    let a = state_arg(cx, a, 2)?;
    let p = nodes_vec(&cx.ir, arg(a, 0)?)?;
    let q = nodes_vec(&cx.ir, arg(a, 1)?)?;
    rule_bigsec(cx, &p, &q)?;
    Ok(Val::None)
}
fn f_encl(cx: &mut Cx, a: &[Val]) -> R<Val> {
    let a = state_arg(cx, a, 7)?;
    let p = nodes_vec(&cx.ir, arg(a, 0)?)?;
    rule_encl(cx, &p, abool(a, 1)?, abool(a, 2)?, abool(a, 3)?, abool(a, 4)?, abool(a, 5)?, abool(a, 6)?)?;
    Ok(Val::None)
}
fn f_sizestack(cx: &mut Cx, a: &[Val]) -> R<Val> {
    let a = state_arg(cx, a, 2)?;
    let h = nodes_vec(&cx.ir, arg(a, 0)?)?;
    let c = cfg_of(arg(a, 1)?)?;
    rule_sizestack(cx, &h, c)?;
    Ok(Val::None)
}
#[allow(dead_code)]
fn _unused(_: i64) {
    let _ = (aint, body_style as usize);
}

pub const FNS_B: &[(&str, F)] = &[
    ("_parent_score", f_parent_score),
    ("rule_hfix", f_hfix),
    ("rule_solohead", f_solohead),
    ("rule_famfill", f_famfill),
    ("rule_famgap", f_famgap),
    ("rule_bigsec", f_bigsec),
    ("rule_encl", f_encl),
    ("rule_sizestack", f_sizestack),
];

fn one_look(ir: &Ir, a: NId, b: NId) -> R<bool> {
    let (sa, sb) = (sub(ir, a, STYLE, SIZE)?, sub(ir, b, STYLE, SIZE)?);
    if !(ir.truthy(&sa) && ir.truthy(&sb)) {
        return Ok(false);
    }
    if !((numf(&sa)? - numf(&sb)?).abs() < 0.3) {
        return Ok(false);
    }
    let (ba, bb) = (sub(ir, a, STYLE, BOLD)?, sub(ir, b, STYLE, BOLD)?);
    Ok(ir.truthy(&ba) == ir.truthy(&bb))
}

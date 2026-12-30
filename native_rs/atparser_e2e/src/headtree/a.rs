// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use super::sm::Sm;
use super::*;
use crate::rxe::grp;

pub fn pyint(t: &str) -> i64 {
    let mut v: i64 = 0;
    for ch in t.chars() {
        v = v * 10 + crate::infer::decimal(ch).expect("digit") as i64;
    }
    v
}
fn is_alpha(c: char) -> bool {
    crate::infer::is_alpha(c)
}
pub fn t2p_ok(ta: &str, tb: &str) -> bool {
    let (ta, tb) = (strip(ta), strip(tb));
    if ta.is_empty() || tb.is_empty() || st(41).is_search(&format!("{}{}", ta, tb)) {
        return false;
    }
    if st(42).is_search(ta) || st(43).is_search(ta) {
        return false;
    }
    if st(43).is_search(tb) || st(44).is_search(tb) {
        return false;
    }
    if st(45).is_match(tb) {
        return false;
    }
    true
}
pub fn org_line(ta: &str, tb: &str) -> bool {
    let (ta, tb) = (strip(ta), strip(tb));
    if ta.is_empty() || ta.contains('\n') || clen(ta) > 40 || st(41).is_search(ta) {
        return false;
    }
    if nwords(ta) > 5 || st(46).is_search(ta) || st(47).is_match(ta) {
        return false;
    }
    tb.is_empty() || clen(tb) > clen(ta) + 8
}
fn script_of(t: &str) -> Option<&'static str> {
    let rtl = t.chars().filter(|&c| ('\u{590}'..='\u{8ff}').contains(&c)).count();
    let lat = t.chars().filter(|&c| c.is_ascii() && c.is_ascii_alphabetic()).count();
    if rtl + lat < 4 {
        return None;
    }
    if rtl > 2 * lat {
        Some("rtl")
    } else if lat > 2 * rtl {
        Some("latin")
    } else {
        None
    }
}
pub fn script_flip(a: &str, b: &str) -> bool {
    match (script_of(a), script_of(b)) {
        (Some(x), Some(y)) => x != y,
        _ => false,
    }
}

fn script(t: &str) -> Option<&'static str> {
    let mut c: Cnt<&'static str> = Cnt::new();
    for ch in t.chars().filter(|&c| is_alpha(c)) {
        let k = if ('\u{600}'..='\u{6ff}').contains(&ch) || ('\u{fb50}'..='\u{feff}').contains(&ch) {
            "arab"
        } else if ('\u{ac00}'..='\u{d7a3}').contains(&ch) {
            "hang"
        } else if ('\u{4e00}'..='\u{9fff}').contains(&ch) {
            "cjk"
        } else if ('\u{400}'..='\u{4ff}').contains(&ch) {
            "cyr"
        } else {
            "latn"
        };
        c.add(k, 1);
    }
    c.most_common1().map(|x| x.0)
}
pub fn rule_scriptmirror(c: &mut Ctx, heads: &[V], cfg: &Cfg, paras: &[V]) {
    if cfg.slides() || cfg.non_flow() || heads.len() < 8 {
        return;
    }
    let mut segs: Vec<(&'static str, Vec<V>)> = vec![];
    for h in heads {
        let sc = match script(&tx(h)) {
            Some(s) => s,
            None => continue,
        };
        if let Some(l) = segs.last_mut() {
            if l.0 == sc {
                l.1.push(h.clone());
                continue;
            }
        }
        segs.push((sc, vec![h.clone()]));
    }
    let mut uniq: Vec<&str> = segs.iter().map(|x| x.0).collect();
    uniq.sort();
    uniq.dedup();
    if segs.len() < 2 || uniq.len() != segs.len() || segs.iter().any(|x| x.1.len() < 3) {
        return;
    }
    let r = segs[0].1.clone();
    let l0 = lvl(&r[0]);
    if r[1..].iter().any(|h| lvl(h) <= l0) {
        return;
    }
    let mut cn: Cnt<i64> = Cnt::new();
    for h in &r[1..] {
        cn.add(lvl(h), 1);
    }
    let lc = cn.most_common1().unwrap().0;
    for (sc, g) in segs[1..].iter() {
        let mut lv: Vec<i64> = g.iter().map(|h| lvl(h)).collect();
        lv.sort();
        lv.dedup();
        if lv.len() != 1 || lvl(&g[0]) > l0 {
            continue;
        }
        let ratio = (g.len() - 1) as f64 / (1.max(r.len() - 1)) as f64;
        if !(0.7 <= ratio && ratio <= 1.3) {
            continue;
        }
        let mut kids: Vec<V> = g[1..].to_vec();
        let n0 = paras.iter().position(|x| same(x, &g[0])).map(|x| x as i64).unwrap_or(-1);
        let pv = if n0 > 0 { paras[..n0 as usize].iter().rev().find(|x| !strip(&tx(x)).is_empty()).cloned() } else { None };
        let st0 = style(&g[0]);
        if let Some(pv) = pv {
            let stp = style(&pv);
            if is_p(&pv) && !is_head(&pv) && !tr(&pv, "list") && script(&tx(&pv)) == Some(*sc) && clen(strip(&tx(&pv))) <= 100 && size(&stp) != 0.0 && (size(&stp) - size(&st0)).abs() <= 0.3 && bold(&stp) == bold(&st0) {
                set(c, &pv, l0, "s-scriptmirror");
                kids = g.clone();
            }
        }
        for h in &kids {
            set(c, h, lc, "s-scriptmirror");
        }
    }
}

fn toc_entries(c: &mut Ctx, paras: &[V], cfg: &Cfg) -> Vec<(String, i64, Option<V>)> {
    let mut ents: Vec<(String, i64, Option<V>)> = vec![];
    if let Some(V::List(l)) = cfg.d.get("toc") {
        for e in l.borrow().iter() {
            let (t, lv) = match e {
                V::Tuple(t) => (t[0].clone(), t[1].clone()),
                V::List(l) => (l.borrow()[0].clone(), l.borrow()[1].clone()),
                _ => panic!("toc entry"),
            };
            let t = match t {
                V::Str(s) => s.to_string(),
                V::None => String::new(),
                _ => panic!("toc text"),
            };
            ents.push((t, fnum(&lv).expect("toc level") as i64, None));
        }
    }
    for b in paras {
        let sn = match pinfo_get(b, "style_name") {
            V::Str(s) => s.to_string(),
            V::None => String::new(),
            _ => panic!("style_name"),
        };
        if let Some(m) = ht(1).match_(strip(&sn)) {
            b.set("toc_line", V::Bool(true));
            let d = grp(&m, strip(&sn), 1).unwrap();
            ents.push((tx(b).to_string(), pyint(d), Some(b.clone())));
        }
    }
    let _ = c;
    ents.into_iter().map(|(t, lv, b)| (normc(c, &t), lv, b)).filter(|x| !x.0.is_empty()).collect()
}
fn trunc(x: f64) -> i64 {
    x.trunc() as i64
}
pub fn rule_toc(c: &mut Ctx, paras: &[V], cfg: &Cfg) {
    let mut ents: Vec<(String, i64, Option<V>)> = vec![];
    super::c::tmk("toc:entries", || ents = toc_entries(c, paras, cfg));
    if ents.len() < 3 {
        return;
    }
    let mut body: Vec<V> = paras.iter().filter(|b| !tr(b, "toc_line")).cloned().collect();
    let ea0 = cfg.fmt_is("epub") && c.h0("epubtoc");
    let mut nb: HashMap<usize, String> = HashMap::default();
    if ea0 {
        let mut en: std::collections::HashSet<String> = std::collections::HashSet::new();
        for (t, _, _) in &ents {
            en.insert(ht(6).sub("", t));
            en.insert(t.clone());
        }
        for b in &body {
            nb.insert(id(b), normc(c, &tx(b)));
        }
        let hit: Vec<bool> = body.iter().map(|b| {
            let n = &nb[&id(b)];
            !is_head(b) && !n.is_empty() && (en.contains(n) || en.contains(&ht(6).sub("", n)))
        }).collect();
        let mut skip: std::collections::HashSet<usize> = std::collections::HashSet::new();
        let mut i = 0;
        while i < body.len() {
            if hit[i] {
                let mut j = i;
                while j < body.len() && hit[j] {
                    j += 1;
                }
                if j - i >= 3 {
                    for k in i..j {
                        skip.insert(id(&body[k]));
                    }
                }
                i = j;
            } else {
                i += 1;
            }
        }
        if !skip.is_empty() {
            body = body.into_iter().filter(|b| !skip.contains(&id(b))).collect();
        }
    }
    let tk0 = std::time::Instant::now();
    let keyed: Vec<(String, V)> = body.iter().map(|b| (if let Some(x) = nb.get(&id(b)) { x.clone() } else { normc(c, &tx(b)) }, b.clone())).collect();
    let keyed_chars: Vec<Vec<char>> = keyed.iter().map(|(k, _)| k.chars().collect()).collect();
    let tk1 = tk0.elapsed();
    super::c::tmk("toc:keyed", || { let _ = tk1; });
    super::c::add_ns("toc:keyed_ns", tk1.as_nanos());
    let mut m_order: Vec<usize> = vec![];
    let mut m_map: HashMap<usize, (V, i64)> = HashMap::default();
    let mut bylen: HashMap<usize, Vec<usize>> = HashMap::default();
    for (n, (k, _)) in keyed.iter().enumerate() {
        if !k.is_empty() {
            bylen.entry(keyed_chars[n].len()).or_default().push(n);
        }
    }
    for (t, lv, _) in &ents {
        let (mut best, mut bb): (f64, Option<V>) = (0.0, None);
        let tl = clen(t);
        let w = 8f64.max(0.5 * tl as f64);
        let lb = tl as f64;
        let lo = 0i64.max(trunc(lb - w) - 1);
        let hi = trunc(lb + w) + 2;
        let mut cand: Vec<usize> = vec![];
        for l in lo..hi {
            let l = l as usize;
            if (l + tl) != 0 && 2.0 * (l.min(tl) as f64) / ((l + tl) as f64) < 0.9 {
                continue;
            }
            if let Some(v) = bylen.get(&l) {
                cand.extend(v.iter().copied());
            }
        }
        cand.sort();
        let tsm = std::time::Instant::now();
        let sm = Sm::new(t);
        super::c::add_ns("toc:smnew", tsm.elapsed().as_nanos());
        let tlp = std::time::Instant::now();
        let ncand = cand.len();
        for n in cand {
            let (k, b) = (&keyed[n].0, &keyed[n].1);
            let kl = keyed_chars[n].len();
            if m_map.contains_key(&id(b)) || (kl as f64 - tl as f64).abs() > w {
                continue;
            }
            let r;
            if k == t {
                r = 1.0;
            } else {
                if (kl + tl) != 0 && 2.0 * (kl.min(tl) as f64) / ((kl + tl) as f64) < 0.9 {
                    continue;
                }
                if sm.real_quick_ratio(&keyed_chars[n]) < 0.9 || sm.quick_ratio(&keyed_chars[n]) < 0.9 {
                    continue;
                }
                r = sm.ratio(&keyed_chars[n]);
            }
            if r > best || (ea0 && r == best && bb.is_some() && is_head(b) && !is_head(bb.as_ref().unwrap())) {
                best = r;
                bb = Some(b.clone());
            }
        }
        super::c::add_ns("toc:loop", tlp.elapsed().as_nanos());
        super::c::add_ns("toc:ncand", ncand as u128 * 1000);
        if let Some(bb) = bb {
            if best >= 0.9 {
                let k = id(&bb);
                if !m_map.contains_key(&k) {
                    m_order.push(k);
                }
                m_map.insert(k, (bb, *lv));
            }
        }
    }
    let matches: Vec<(V, i64)> = m_order.iter().map(|k| m_map[k].clone()).collect();
    let hs: Vec<&(V, i64)> = matches.iter().filter(|(b, _)| is_head(b)).collect();
    if hs.is_empty() {
        return;
    }
    let mut oc: Cnt<i64> = Cnt::new();
    for (b, lv) in &hs {
        oc.add(lvl(b) - lv, 1);
    }
    let off = oc.most_common1().unwrap().0;
    let ea = cfg.fmt_is("epub") && c.h0("epubtoc");
    for (b, lv) in &matches {
        let new = 1.max(6.min(lv + off));
        if ea && is_head(b) && tr(b, "outline") {
            continue;
        }
        if ea && !is_head(b) && c.h0("epubtoc2") {
            let bi = body.iter().position(|x| same(x, b));
            if let Some(bi) = bi {
                if bi >= 1 && is_head(&body[bi - 1]) && tr(&body[bi - 1], "outline") {
                    continue;
                }
            }
        }
        let t = tx(b);
        if is_head(b) || (clen(&t) <= 120 && !ht(2).is_search(&t)) {
            set(c, b, new, "s-toc");
        }
    }
    if tr(&cfg.d, "toc_demote") && matches.len() as f64 >= 0.8 * ents.len() as f64 {
        let top = ents.iter().map(|e| e.1).max().unwrap() + off;
        for b in &body {
            if is_head(b) && !m_map.contains_key(&id(b)) && lvl(b) <= top && nk0(c, b).is_none() {
                set(c, b, 0, "s-toc");
            }
        }
    }
}

pub fn rule_anchor(c: &mut Ctx, heads: &[V], cfg: &Cfg) {
    if heads.len() < 3 || cfg.slides() {
        return;
    }
    let t = &heads[0];
    let tsz = size(&style(t));
    if tsz == 0.0 || lvl(t) != 1 {
        return;
    }
    let rest = &heads[1..];
    let top: Vec<&V> = rest.iter().filter(|b| lvl(b) == 1).collect();
    let small: Vec<&&V> = top.iter().filter(|b| size(&style(b)) != 0.0 && size(&style(b)) < tsz - 0.4 && !tr(b, "outline")).collect();
    if small.len() < 2 || (small.len() as f64) < 0.5 * top.len() as f64 {
        return;
    }
    for b in rest {
        let sz = size(&style(b));
        if sz != 0.0 && sz < tsz - 0.4 && !tr(b, "outline") {
            set(c, b, 6.min(lvl(b) + 1), "s-anchor");
        }
    }
}

fn wk(x: &str) -> Option<String> {
    ht(8).match_(&nsp(x)).map(|m| {
        let s = nsp(x);
        grp(&m, &s, 1).unwrap().to_lowercase()
    })
}
fn numkey_any_deeper(c: &Ctx, rest: &[V], k: &str) -> bool {
    rest.iter().any(|x| nk0(c, x) == Some(k) && lvl(x) > 1)
}
pub fn rule_titlelead(c: &mut Ctx, heads: &[V], cfg: &Cfg) {
    if cfg.slides() || cfg.non_flow() {
        return;
    }
    let need = if c.h("tl1") && cfg.fmt_in(&["docx", "doc", "rtf"]) { 2 } else { 3 };
    if heads.len() < need {
        return;
    }
    let (t, rest) = (&heads[0], &heads[1..]);
    let m = rest.iter().map(|b| lvl(b)).min().unwrap();
    if lvl(t) <= m || m != 1 {
        return;
    }
    let tk = nk0(c, t);
    if let Some(tk) = tk {
        if rest.iter().any(|b| nk0(c, b) == Some(tk)) {
            return;
        }
    }
    let tsz = size(&style(t));
    let top: Vec<f64> = rest.iter().filter(|b| lvl(b) == 1).map(|b| size(&style(b))).collect();
    let nbig = top.iter().filter(|&&x| x > tsz + 0.4).count();
    let mut sorted = top.clone();
    sorted.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let minor = c.h("tlbig2") && cfg.fmt_in(&["odt", "docx"]) && 3 * nbig <= top.len() && src_in(t, &["style", "outline", "attach"]) && tsz >= sorted[top.len() / 2] - 0.4;
    let one = c.h("tl1") && cfg.fmt_in(&["docx", "doc", "rtf"]) && (1..=2).contains(&top.len());
    if one {
        for b in rest.iter().filter(|x| lvl(x) == 1) {
            if let Some(k) = nk0(c, b) {
                if numkey_any_deeper(c, rest, k) {
                    return;
                }
            }
        }
    }
    let maxtop = top.iter().cloned().fold(f64::MIN, f64::max);
    if tsz != 0.0 && !top.is_empty() && tsz < maxtop - 0.4 && !minor && !one && !(c.h("tlbig") && cfg.fmt_in(&["odt", "docx"])) {
        return;
    }
    if top.len() < 3 && !one {
        return;
    }
    let ttxt = nsp(&tx(t));
    if ht(7).is_match(&ttxt) {
        return;
    }
    if wk(&ttxt).is_some() && rest.iter().any(|b| wk(&tx(b)) == wk(&ttxt)) {
        return;
    }
    if !bold(&style(t)) && tsz != 0.0 && !top.is_empty() && tsz <= sorted[0] + 0.4 && !tr(t, "outline") {
        return;
    }
    set(c, t, 1, "s-titlelead");
    for b in rest {
        set(c, b, 6.min(lvl(b) + 1), "s-titlelead");
    }
}

pub fn nn_face(a: &V, b: &V) -> bool {
    let (sa, sb) = (style(a), style(b));
    if (size(&sa) - size(&sb)).abs() > 1.6 || bold(&sa) != bold(&sb) {
        return false;
    }
    let (fa, fb) = (getv(&sa, "font"), getv(&sb, "font"));
    !(fa.truthy() && fb.truthy() && !veq(&fa, &fb))
}
fn list_explicit(b: &V) -> bool {
    tr(&dd(b, "list"), "explicit")
}
pub fn title_line(b: &V, maxlen: usize, msent_ok: bool) -> bool {
    let t = nsp(&tx(b));
    !t.is_empty() && clen(&t) <= maxlen && !strip(&tx(b)).contains('\n') && !ht(49).is_search(&t) && &*role(b) == "paragraph" && !tr(b, "plain_line") && !tr(b, "_lp") && (msent_ok || !tr(b, "_msent")) && !tr(b, "toc_line") && !tr(b, "cols") && !list_explicit(b)
}
pub fn peer_of(c: &Ctx, a: &V, cc: &V) -> bool {
    let (ka, na) = nk(c, a);
    let (kc, nc) = nk(c, cc);
    ka.is_some() && ka == kc && !na.is_empty() && !nc.is_empty() && na.len() == nc.len() && na[..na.len() - 1] == nc[..nc.len() - 1] && nc[nc.len() - 1] > na[na.len() - 1]
}
fn dl_inlist(c: &mut Ctx, paras: &[V], n: usize, b: &V) -> bool {
    let li = dd(b, "list");
    let lvl_li = match li.get("level") {
        Some(v) => fnum(&v).unwrap_or(0.0),
        None => 0.0,
    };
    if c.fmt_global.as_deref() != Some("doc") || !tr(&li, "explicit") || !tr(&li, "ordered") || lvl_li < 1.0 || !tr(b, "nkey") || tr(b, "outline") {
        return false;
    }
    let bk0 = nkey0(b);
    for q in (0..n).rev() {
        let cc = &paras[q];
        if is_head(cc) && !veq(&nkey0(cc), &bk0) {
            return false;
        }
        let lc = dd(cc, "list");
        let lcl = match lc.get("level") {
            Some(v) => fnum(&v).unwrap_or(0.0),
            None => 0.0,
        };
        if veq(&nkey0(cc), &bk0) && tr(&lc, "explicit") && lcl == lvl_li - 1.0 {
            return true;
        }
    }
    false
}
pub fn nkey0(b: &V) -> V {
    match b.get("nkey") {
        Some(V::Tuple(t)) if !t.is_empty() => t[0].clone(),
        Some(V::List(l)) if !l.borrow().is_empty() => l.borrow()[0].clone(),
        _ => V::None,
    }
}
fn pop_list_copy(b: &V) -> Option<V> {
    if list_explicit(b) {
        let l = getv(b, "list");
        b.pop("list");
        Some(l.copy())
    } else {
        None
    }
}
pub fn rule_nnfam(c: &mut Ctx, paras: &[V], dot: bool, rule: &str) {
    let rx = if dot { ht(10) } else { ht(9) };
    let mut mem: Vec<(usize, i64, i64, V)> = vec![];
    for (n, b) in paras.iter().enumerate() {
        let t = nsp(&tx(b));
        let m = match rx.match_(&t) {
            Some(m) => m,
            None => continue,
        };
        let e = m[0].unwrap().1;
        if !ht(13).is_search(&t[e..]) {
            continue;
        }
        if tr(b, "_tocnest") {
            continue;
        }
        if dot && c.hwpfam && c.h0("dotfield") && ht(14).is_match(&t[e..]) {
            c.fire("s-dotfield", &t);
            continue;
        }
        if dot && c.h0("dldotlist") && dl_inlist(c, paras, n, b) {
            c.fire("r182-dldotlist", &t);
            continue;
        }
        let ok;
        if dot {
            let ex = pop_list_copy(b);
            ok = is_head(b) || (title_line(b, 80, false) && !ht(15).is_search(&t));
            if let Some(ex) = ex {
                b.set("list", ex);
            }
        } else {
            ok = is_head(b) || (title_line(b, 80, false) && !list_explicit(b));
        }
        if !ok {
            continue;
        }
        mem.push((n, pyint(grp(&m, &t, 1).unwrap()), pyint(grp(&m, &t, 2).unwrap()), b.clone()));
    }
    let mut chains: Vec<Vec<(usize, i64, i64, V)>> = vec![];
    let mut cur: Vec<(usize, i64, i64, V)> = vec![];
    for it in mem {
        if !cur.is_empty() {
            let (_, a, cc, b0) = cur.last().unwrap().clone();
            let mut ok = (it.1 == a && it.2 == cc + 1) || (it.1 == a + 1 && it.2 == 1);
            if ok && dot && c.h0("nnbreak") {
                let lo = cur.last().unwrap().0 + 1;
                for q in lo..it.0 {
                    let x = &paras[q];
                    if rx.is_match(&nsp(&tx(x))) && !tr(x, "in_cell") {
                        ok = false;
                        break;
                    }
                }
            }
            ok = ok && c.cont(&it.3).map_or(false, |x| x != 0) == c.cont(&b0).map_or(false, |x| x != 0) && tr(&it.3, "in_cell") == tr(&b0, "in_cell") && nn_face(&it.3, &b0);
            if ok {
                cur.push(it);
                continue;
            }
            chains.push(std::mem::take(&mut cur));
        }
        cur = vec![it];
    }
    chains.push(cur);
    for ch in chains {
        let nh = ch.iter().filter(|it| is_head(&it.3)).count();
        if ch.len() < 3 && !(ch.len() >= 2 && nh >= 1) {
            continue;
        }
        let first = ch[0].0;
        let mut par = 0i64;
        let mut parb: Option<V> = None;
        let chb: Vec<V> = ch.iter().map(|it| it.3.clone()).collect();
        for q in (0..first).rev() {
            if is_head(&paras[q]) && !contains(&chb, &paras[q]) {
                par = lvl(&paras[q]);
                parb = Some(paras[q].clone());
                break;
            }
        }
        let lv = 6.min(par + 1);
        let nnpar = c.h0("nnpar");
        if dot && ch.iter().any(|it| tr(&it.3, "outline") && is_head(&it.3) && lvl(&it.3) != lv) {
            continue;
        }
        for (i, it) in ch.iter().enumerate() {
            let b = &it.3;
            let old = if is_head(b) { lvl(b) } else { 0 };
            let end = if i + 1 < ch.len() { ch[i + 1].0 } else { paras.len() };
            let mut sub: Vec<V> = vec![];
            for q in it.0 + 1..end {
                let cc = &paras[q];
                if is_head(cc) {
                    if lvl(cc) < old.max(lv) && !(old == 0 && lvl(cc) < lv) {
                        break;
                    }
                    if old == 0 && par != 0 && lvl(cc) <= par && nnpar {
                        break;
                    }
                    if let Some(pb) = &parb {
                        if c.h0("nnseries") && matches!(c.fmt_global.as_deref(), Some("docx" | "doc" | "rtf" | "odt" | "hwp" | "hwpx")) && lvl(cc) == par {
                            let (kc, kp) = (nk(c, cc).0, nk(c, pb).0);
                            if kc.is_some() && kc == kp && nn_face(cc, pb) {
                                break;
                            }
                        }
                    }
                    if c.h0("nnpeer") && parb.is_some() && peer_of(c, parb.as_ref().unwrap(), cc) {
                        break;
                    }
                    sub.push(cc.clone());
                }
            }
            b.set("text", s(&nsp(&tx(b))));
            b.pop("list");
            set(c, b, lv, rule);
            if !sub.is_empty() {
                let delta = lv + 1 - sub.iter().map(|x| lvl(x)).min().unwrap();
                if delta > 0 {
                    for x in &sub {
                        set(c, x, 6.min(lvl(x) + delta), rule);
                    }
                }
            }
        }
    }
}

fn style_strict(x: &V) -> V {
    match x.get("style") {
        None => dict(vec![]),
        Some(V::None) => panic!("style None"),
        Some(v) => dict_or_empty(v),
    }
}
pub fn rule_titlemerge(c: &mut Ctx, heads: &[V], paras: &[V], cfg: &Cfg) {
    if cfg.slides() || cfg.non_flow() || heads.len() < 2 {
        return;
    }
    let a = heads[0].clone();
    let mut b = heads[1].clone();
    let pos: HashMap<usize, usize> = paras.iter().enumerate().map(|(n, x)| (id(x), n)).collect();
    let pa = pos.get(&id(&a)).map(|x| *x as i64).unwrap_or(-1);
    if c.h("tmerge3") && lvl(&a) == 1 && pa >= 0 && (pa as usize) + 1 < paras.len() {
        let nb = paras[pa as usize + 1].clone();
        if !same(&nb, &b) && !is_head(&nb) && t_is(&nb, "p") && !tr(&nb, "list") && size(&style(&nb)) != 0.0 {
            b = nb;
        }
    }
    if lvl(&a) != 1 || (is_head(&b) && lvl(&b) != 1) {
        return;
    }
    let pb = pos.get(&id(&b)).map(|x| *x as i64).unwrap_or(-9);
    let pa0 = pos.get(&id(&a)).map(|x| *x as i64).unwrap_or(0);
    if pb - pa0 != 1 {
        return;
    }
    if !c.seq.is_empty() && c.seqpos.contains_key(&id(&a)) && c.seqpos.contains_key(&id(&b)) {
        let (sa_, sb_) = (c.seqpos[&id(&a)], c.seqpos[&id(&b)]);
        let any = if sa_ + 1 <= sb_.min(c.seq.len()) { c.seq[sa_ + 1..sb_.min(c.seq.len())].iter().any(|x| !t_is(x, "p")) } else { false };
        if any {
            let t = tx(&a);
            c.fire("s-titlemerge-gap", &t);
            return;
        }
    }
    if tr(&a, "outline") || tr(&b, "outline") || tr(&b, "_nomerge") || tr(&b, "_grp") {
        return;
    }
    let (sa, sb) = (style(&a), style(&b));
    if size(&sa) == 0.0 || (size(&sa) - size_d0(&sb)).abs() > 0.3 || bold(&sa) != bold(&sb) {
        return;
    }
    let (fa, fb) = (getv(&sa, "font"), getv(&sb, "font"));
    if fa.truthy() && fb.truthy() && !veq(&fa, &fb) {
        return;
    }
    let ta = strip(&tx(&a)).to_string();
    let tb = strip(&tx(&b)).to_string();
    let ell = c.h("tmerge2") && (ht(16).is_search(&ta) || ht(17).is_match(&tb));
    if ta.is_empty() || tb.is_empty() || (ht(2).is_search(ta.trim_end_matches(|ch| ch == '!' || ch == '?')) && !ell) || clen(&ta) + clen(&tb) > 150 || ht(18).is_search(&tb) {
        return;
    }
    if num_key(c, &tb, false).0.is_some() || num_key(c, &ta, false).0.is_some() {
        return;
    }
    if c.h("mirrorhead") && script_flip(&ta, &tb) {
        return;
    }
    if c.h("r13guards") && (st(114).is_match(&ta) || st(114).is_match(&tb)) {
        return;
    }
    if !is_head(&b) {
        let sz = size_d0(&sa);
        let others: Vec<f64> = paras.iter().filter(|x| !same(x, &a) && !same(x, &b) && t_is(x, "p")).map(|x| size(&style_strict(x))).collect();
        let mx = others.iter().cloned().fold(f64::MIN, f64::max);
        if !bold(&sa) && !(!others.is_empty() && sz > mx + 0.3) {
            return;
        }
    }
    let odt = cfg.fmt_is("odt");
    if c.h("orgmast") && odt && t2p_ok(&ta, &tb) && org_line(&ta, &tb) && !is_head(&b) && isnone(&b, "outline") && isnone(&b, "inh_outline") {
        set(c, &a, 0, "s-orgmast");
        set(c, &b, 1, "s-orgmast");
        return;
    }
    if c.h("title2p") && odt && t2p_ok(&ta, &tb) && isnone(&b, "outline") && isnone(&b, "inh_outline") && paras.iter().any(|x| veq(&getv(x, "outline"), &vi(1)) || veq(&getv(x, "inh_outline"), &vi(1))) {
        to_para(&b);
        b.set("_t2p", V::Bool(true));
        c.fire("s-title2p", &tb);
        return;
    }
    if c.h("hwpsub2") && cfg.fmt_in(&["hwp", "hwpx"]) {
        to_para(&b);
        b.set("_t2p", V::Bool(true));
        c.fire("s-hwpsub2", &tb);
        return;
    }
    let joined = format!("{} {}", ta, tb);
    a.set("text", s(&joined));
    b.set("text", s(""));
    to_para(&b);
    c.fire("s-titlemerge", &joined);
}

pub fn rule_leadtitle(c: &mut Ctx, heads: &[V], paras: &[V], cfg: &Cfg) {
    if cfg.slides() || cfg.non_flow() || heads.len() < 2 {
        return;
    }
    let (t, rest) = (&heads[0], &heads[1..]);
    if lvl(t) < 2 {
        return;
    }
    let pos: HashMap<usize, usize> = paras.iter().enumerate().map(|(n, x)| (id(x), n)).collect();
    let n0 = pos.get(&id(t)).copied().unwrap_or(0);
    let mut pre: Vec<V> = paras[..n0].iter().filter(|x| ht(19).is_search(&tx(x))).cloned().collect();
    if c.h("mastjoin") {
        pre.retain(|x| !tr(x, "masthead"));
    }
    if !pre.is_empty() {
        let ok = c.h("leadtitle3") && pre.len() <= 2 && !pre.iter().any(|x| !t_is(x, "p") || nwords(&tx(x)) > 6 || ht(20).is_search(&tx(x)));
        if !ok {
            return;
        }
    }
    let ttxt = nsp(&tx(t));
    if ht(7).is_match(&ttxt) || num_key(c, &ttxt, false).0.is_some() || clen(&ttxt) > 150 {
        return;
    }
    let tl = lvl(t);
    let above: Vec<&V> = rest.iter().filter(|b| lvl(b) < tl).collect();
    if !above.is_empty() {
        if above.iter().any(|b| pos.get(&id(b)).map_or(1_000_000i64, |x| *x as i64) - n0 as i64 <= 12) {
            return;
        }
        if !rest.iter().any(|b| lvl(b) == tl) {
            for b in rest {
                if lvl(b) > tl {
                    set(c, b, 2.max(lvl(b) - (tl - 1)), "s-leadtitle");
                }
            }
        }
        set(c, t, 1, "s-leadtitle");
        t.set("_lt", V::Bool(true));
        return;
    }
    let same_ = rest.iter().any(|b| lvl(b) == tl);
    if !same_ {
        for b in rest {
            set(c, b, 2.max(lvl(b) - (tl - 1)), "s-leadtitle");
        }
    }
    set(c, t, 1, "s-leadtitle");
}

fn parallel_rx() -> &'static Rx {
    static C: OnceLock<Rx> = OnceLock::new();
    C.get_or_init(|| Rx::new(r"(?i)\s*([^\W\d_]{3,12})\.?\s+(?:\d+|[IVXLC]+|[A-Z])\b", 0))
}
fn prx_word(t: &str) -> Option<String> {
    parallel_rx().match_(t).map(|m| grp(&m, t, 1).unwrap().to_lowercase())
}
fn parallel_part(t: &V, top: &[V]) -> bool {
    match prx_word(&tx(t)) {
        Some(w) => top.iter().any(|x| prx_word(&tx(x)).map_or(false, |y| y == w)),
        None => false,
    }
}
const SRC3: &[&str] = &["style", "outline", "attach"];
pub fn rule_titleshift(c: &mut Ctx, heads: &[V], cfg: &Cfg, paras: Option<&[V]>) {
    if cfg.slides() || cfg.non_flow() || heads.len() < 2 {
        return;
    }
    let t = &heads[0];
    if lvl(t) != 1 || tr(t, "_lt") {
        return;
    }
    let rest = &heads[1..];
    let first = match rest.iter().position(|b| lvl(b) == 1) {
        Some(f) => f,
        None => return,
    };
    let top: Vec<V> = rest.iter().filter(|b| lvl(b) == 1).cloned().collect();
    let tk = nk0(c, t);
    if let Some(tk) = tk {
        if top.iter().any(|b| nk0(c, b) == Some(tk)) {
            return;
        }
    }
    if c.h("onetitle") && parallel_part(t, &top) {
        return;
    }
    let tsz = size(&style(t));
    let szs: Vec<f64> = top.iter().map(|b| size(&style(b))).collect();
    let larger = tsz != 0.0 && szs.iter().all(|&z| z != 0.0 && z < tsz - 0.4);
    let has_kids = rest[..first].iter().any(|b| lvl(b) >= 2);
    let mut lead = false;
    if let Some(paras) = paras {
        if c.h("tslead") {
            let n0 = paras.iter().position(|x| same(x, t)).unwrap_or(0);
            let r15 = c.h("r15chrome");
            let fh = c.h("fhdr");
            lead = !paras[..n0].iter().any(|x| {
                ht(19).is_search(&tx(x)) && !is_head(x) && !tr(x, "list") && !(r15 && matches!(x.get("role"), Some(V::Str(ref r)) if ["header", "footer", "page_header", "page_footer"].contains(&&**r))) && !(tr(x, "fhdr") && fh)
            });
            if lead && tsz != 0.0 && szs.iter().any(|&z| z != 0.0 && z > tsz + 0.4) {
                lead = false;
            }
            if lead && c.h("r13guards") {
                if ht(21).fullmatch(strip(&tx(t))).is_some() {
                    lead = false;
                }
            }
        }
    }
    if !(larger || has_kids || lead) && c.h("r152Atsodt") && cfg.fmt_is("odt") && lvl(&rest[0]) == 1 && first == 0 && rest.len() > 1 && lvl(&rest[1]) >= 2 && tsz != 0.0 && size_d0(&style(&rest[0])) > tsz + 0.4 && src_in(&rest[0], SRC3) {
        let tt = tx(&rest[0]);
        c.fire("s-tsodt", &tt);
        lead = true;
    }
    if !(larger || has_kids || lead) {
        return;
    }
    let face = |b: &V| -> (i64, bool, Option<String>) {
        let st_ = style(b);
        (r1(size(&st_)), bold(&st_), src(b).map(|x| x.to_string()))
    };
    let mut peers: Vec<(i64, bool, Option<String>)> = vec![];
    if c.h("tspeer") {
        for b in &rest[..first] {
            if lvl(b) == 2 && size(&style(b)) != 0.0 {
                peers.push(face(b));
            }
        }
    }
    let (mut on, mut hold): (bool, Option<i64>) = (false, None);
    let mut ts2 = c.h("tsface2") && cfg.fmt_in(&["odt", "docx"]) && tsz != 0.0;
    let tb = bold(&style(t));
    let tu = tr(&style(t), "underline");
    let mut faceon = false;
    let fcs = |x: &V| -> bool {
        let xs = style(x);
        size(&xs) != 0.0 && (size(&xs) > tsz + 0.4 || ((size(&xs) - tsz).abs() <= 0.4 && bold(&xs) == tb && tr(&xs, "underline") == tu))
    };
    if ts2 {
        let nface = top.iter().filter(|b| src_in(b, SRC3) && fcs(b)).count();
        let fs = style(&rest[first]);
        let big = top.iter().any(|b| src_in(b, SRC3) && size_d0(&style(b)) > tsz + 0.4);
        if !big && nface >= 1 && fcs(&rest[first]) && (size(&fs) - tsz).abs() <= 0.4 {
            if c.h("tsface3") && (top.iter().any(|b| src_in(b, SRC3) && { let z = size_d0(&style(b)); 0.0 < z && z < tsz - 0.4 }) && !top[1..].iter().any(|b| heads.iter().filter(|x| normc(c, &tx(x)) == normc(c, &tx(b))).count() >= 3)) {
                let tt = tx(&rest[first]);
                c.fire("s-tsskip", &tt);
            } else {
                ts2 = false;
            }
        }
    }
    for (bi, b) in rest.iter().enumerate() {
        if ts2 && !faceon && lvl(b) == 1 && src_in(b, SRC3) && size(&style(b)) != 0.0 && bi >= first {
            if fcs(b) {
                faceon = true;
                let tt = tx(b);
                c.fire("s-tsface2", &tt);
            }
        }
        if faceon {
            continue;
        }
        if lvl(b) == 1 {
            on = true;
            hold = None;
        } else if on && hold.is_some() && lvl(b) > hold.unwrap() {
            continue;
        } else if on && lvl(b) >= 2 && peers.contains(&face(b)) {
            hold = Some(lvl(b));
            b.set("_tspeer", V::Bool(true));
            let tt = tx(b);
            c.fire("s-tspeer", &tt);
            continue;
        } else {
            hold = None;
        }
        if on {
            set(c, b, 6.min(lvl(b) + 1), "s-titleshift");
        }
    }
}

pub fn rule_onetitle(c: &mut Ctx, heads: &[V], cfg: &Cfg) {
    if cfg.slides() || !cfg.fmt_in(&["odt", "docx"]) || heads.len() < 2 {
        return;
    }
    let t = &heads[0];
    if lvl(t) != 1 {
        return;
    }
    let top: Vec<V> = heads[1..].iter().filter(|b| lvl(b) == 1).cloned().collect();
    if top.is_empty() {
        return;
    }
    let first = heads[1..].iter().position(|b| lvl(b) == 1).unwrap();
    let tsz = size(&style(t));
    let larger = tsz != 0.0 && top.iter().all(|b| { let z = size(&style(b)); z != 0.0 && z < tsz - 0.4 });
    if !(larger || heads[1..1 + first].iter().any(|b| lvl(b) >= 2)) {
        return;
    }
    if let Some(tk) = nk0(c, t) {
        if top.iter().any(|b| nk0(c, b) == Some(tk)) {
            return;
        }
    }
    if parallel_part(t, &top) {
        return;
    }
    let tn = strip(&ht(5).sub(" ", &tx(t))).to_lowercase();
    if top.iter().any(|b| strip(&ht(5).sub(" ", &tx(b))).to_lowercase() == tn) {
        return;
    }
    if cfg.fmt_is("odt") && isnone(t, "outline") && isnone(t, "inh_outline") && !heads.iter().any(|b| veq(&getv(b, "outline"), &vi(1)) || veq(&getv(b, "inh_outline"), &vi(1))) {
        return;
    }
    let mut on = false;
    for b in &heads[1..] {
        if lvl(b) == 1 {
            on = true;
        }
        if on {
            set(c, b, 6.min(lvl(b) + 1), "s-onetitle");
        }
    }
}

pub fn rule_hwponetitle(c: &mut Ctx, heads: &[V], cfg: &Cfg) {
    if cfg.slides() || heads.len() < 3 {
        return;
    }
    let t = &heads[0];
    if lvl(t) != 1 || nk0(c, t).is_some() {
        return;
    }
    let top: Vec<V> = heads[1..].iter().filter(|b| lvl(b) == 1).cloned().collect();
    if top.len() < 2 {
        return;
    }
    let mut fams: Cnt<&'static str> = Cnt::new();
    for b in &top {
        if let Some(k) = nk0(c, b) {
            fams.add(k, 1);
        }
    }
    if fams.len() == 0 {
        return;
    }
    let mx = fams.v.iter().map(|e| e.1).max().unwrap();
    if mx < 2 || mx * 3 < (top.len() as i64) * 2 {
        return;
    }
    if parallel_part(t, &top) {
        return;
    }
    let tn = strip(&ht(5).sub(" ", &tx(t))).to_lowercase();
    if top.iter().any(|b| strip(&ht(5).sub(" ", &tx(b))).to_lowercase() == tn) {
        return;
    }
    let mut on = false;
    for b in &heads[1..] {
        if lvl(b) == 1 {
            on = true;
        }
        if on {
            set(c, b, 6.min(lvl(b) + 1), "s-hwponetitle");
        }
    }
}

pub fn rule_noticetitle(c: &mut Ctx, paras: &[V]) {
    for i in 0..paras.len().min(8) {
        let b = &paras[i];
        let t = strip(&tx(b)).to_string();
        if clen(&t) > 70 || !ht(22).is_search(&t) || (is_head(b) && (!isnone(b, "outline") || num_key(c, &t, false).0.is_some())) {
            continue;
        }
        let rest: Vec<&V> = paras[i + 1..paras.len().min(i + 6)].iter().filter(|x| !strip(&tx(x)).is_empty()).collect();
        if rest.is_empty() {
            return;
        }
        let p = rest[0];
        let pt = strip(&tx(p)).to_string();
        if clen(&pt) > 80 || ht(23).is_search(&pt) || pt.contains("함에 있어") || pt.contains('\n') || num_key(c, &pt, false).0.is_some() || st(20).is_match(&pt) || ht(24).fullmatch(&pt).is_some() {
            return;
        }
        if is_head(p) && (!isnone(p, "outline") || !isnone(p, "inh_outline")) {
            return;
        }
        let was_h1 = is_head(p) && veq(&getv(p, "level"), &vi(1));
        if is_head(b) {
            set(c, b, 0, "s-noticetitle");
            b.set("_parenp", V::Bool(true));
        }
        set(c, p, 1, "s-noticetitle");
        if was_h1 {
            return;
        }
        if rest.len() > 1 {
            let q = rest[1];
            let qt = strip(&tx(q)).to_string();
            if is_head(q) && veq(&getv(q, "level"), &vi(1)) && isnone(q, "outline") && isnone(q, "inh_outline") && num_key(c, &qt, false).0.is_none() && !st(20).is_match(&qt) {
                set(c, q, 0, "s-noticetitle");
            }
        }
        return;
    }
}

pub fn rule_hwpprecover(c: &mut Ctx, heads: &[V], cfg: &Cfg, paras: Option<&[V]>) {
    if cfg.slides() || heads.len() < 2 {
        return;
    }
    let seg = &heads[..heads.len().min(6)];
    let m = seg.iter().map(|b| lvl(b)).min().unwrap();
    let j = seg.iter().position(|b| lvl(b) == m).unwrap();
    let pos: HashMap<usize, usize> = paras.unwrap_or(&[]).iter().enumerate().map(|(n, b)| (id(b), n)).collect();
    if j > 3 || (paras.map_or(false, |p| !p.is_empty()) && pos.get(&id(&heads[j])).copied().unwrap_or(99) > 12) {
        return;
    }
    for b in &heads[..j] {
        let t = strip(&tx(b)).to_string();
        if !isnone(b, "outline") || !isnone(b, "inh_outline") {
            continue;
        }
        if num_key(c, &t, false).0.is_some() || st(20).is_match(&t) || ht(25).is_match(&t) {
            continue;
        }
        set(c, b, 0, "s-hwpprecover");
        b.set("_parenp", V::Bool(true));
    }
    let live: Vec<V> = heads.iter().filter(|b| is_head(b)).cloned().collect();
    if live.is_empty() || lvl(&live[0]) <= 1 {
        return;
    }
    let f = &live[0];
    let end = live[1..].iter().position(|b| lvl(b) < lvl(f)).map(|i| i + 1).unwrap_or(live.len());
    if live[1..end].iter().any(|b| lvl(b) == lvl(f)) || end < 2 {
        return;
    }
    let d = lvl(f) - 1;
    for b in &live[..end] {
        set(c, b, 1.max(lvl(b) - d), "s-hwpprecover");
    }
}

pub fn rule_hwpchain(c: &mut Ctx, heads: &[V], cfg: &Cfg) {
    if cfg.slides() || heads.len() < 3 {
        return;
    }
    let keys: Vec<NKey> = heads.iter().map(|b| nk(c, b)).collect();
    let n = heads.len();
    let mut i = 0;
    let mut done: std::collections::HashSet<usize> = std::collections::HashSet::new();
    while i < n {
        let (k, nums) = (&keys[i].0, &keys[i].1);
        if k.is_none() || nums.is_empty() || done.contains(&i) {
            i += 1;
            continue;
        }
        let k = k.unwrap();
        let mut chain = vec![i];
        let mut j = i + 1;
        while j < n {
            let (kj, nj) = (&keys[j].0, &keys[j].1);
            let last = &keys[*chain.last().unwrap()].1;
            if *kj == Some(k) && !nj.is_empty() && nj[..nj.len() - 1] == last[..last.len() - 1] && nj[nj.len() - 1] == last[last.len() - 1] + 1 {
                chain.push(j);
                j += 1;
                continue;
            }
            if *kj == Some(k) {
                break;
            }
            if lvl(&heads[j]) > lvl(&heads[*chain.last().unwrap()]).min(6) {
                j += 1;
                continue;
            }
            break;
        }
        for x in &chain {
            done.insert(*x);
        }
        if chain.len() >= 2 && !chain.iter().any(|&cc| !isnone(&heads[cc], "outline")) {
            let mut lv: Cnt<i64> = Cnt::new();
            for &cc in &chain {
                lv.add(lvl(&heads[cc]), 1);
            }
            if lv.len() > 1 {
                let top = lv.v.iter().map(|e| e.1).max().unwrap();
                let target = lv.v.iter().filter(|e| e.1 == top).map(|e| e.0).min().unwrap();
                let mut moves: Vec<(usize, i64, Vec<usize>)> = vec![];
                for (pos, &cc) in chain.iter().enumerate() {
                    let d = target - lvl(&heads[cc]);
                    if d == 0 {
                        continue;
                    }
                    let end = if pos + 1 < chain.len() { chain[pos + 1] } else { n };
                    let mut run = vec![];
                    for x in cc + 1..end {
                        if lvl(&heads[x]) > lvl(&heads[cc]) {
                            run.push(x);
                        } else {
                            break;
                        }
                    }
                    moves.push((cc, d, run));
                }
                for (cc, d, run) in moves {
                    set(c, &heads[cc], 1.max(6.min(lvl(&heads[cc]) + d)), "s-hwpchain");
                    for x in run {
                        set(c, &heads[x], 1.max(6.min(lvl(&heads[x]) + d)), "s-hwpchain");
                    }
                }
            }
        }
        i = if chain.len() > 1 { (i + 1).max(*chain.last().unwrap() + 1) } else { i + 1 };
    }
}

pub fn rule_front(c: &mut Ctx, heads: &[V], cfg: &Cfg) {
    if cfg.slides() || cfg.non_flow() || heads.len() < 4 {
        return;
    }
    let t = &heads[0];
    if lvl(t) != 1 || heads[1..].iter().any(|b| lvl(b) == 1) {
        return;
    }
    let allb = lst(&getv(&cfg.d, "_all_blocks"));
    let pos: HashMap<usize, usize> = allb.iter().enumerate().map(|(n, b)| (id(b), n)).collect();
    if !pos.contains_key(&id(t)) {
        return;
    }
    let hid: std::collections::HashSet<usize> = heads.iter().map(|b| id(b)).collect();
    let has_body = |h: &V, nxt: Option<&V>| -> bool {
        let i = match pos.get(&id(h)) {
            Some(i) => *i,
            None => return true,
        };
        let j = match nxt {
            Some(n) => pos.get(&id(n)).copied().unwrap_or(allb.len()),
            None => allb.len(),
        };
        if i + 1 < j {
            for x in &allb[i + 1..j] {
                if hid.contains(&id(x)) || tr(x, "_t2p") {
                    continue;
                }
                if !t_is(x, "p") || ht(19).is_search(&tx(x)) {
                    return true;
                }
            }
        }
        false
    };
    let tn = normc(c, &tx(t));
    let mut front: Vec<V> = vec![];
    for k in 1..heads.len() {
        let h = &heads[k];
        let nxt = heads.get(k + 1);
        let txt = tx(h);
        if num_key(c, &txt, false).0.is_some() || nwords(&txt) > 10 {
            break;
        }
        if ht(26).is_match(&txt) {
            break;
        }
        if normc(c, &txt) == tn && k <= 3 && c.h("front_dup") {
            front.push(h.clone());
            continue;
        }
        if has_body(h, nxt) || has_body(&heads[k - 1], Some(h)) {
            if !front.is_empty() && same(front.last().unwrap(), &heads[k - 1]) && c.h("hwpfront2") && cfg.fmt_in(&["hwp", "hwpx"]) && !has_body(&heads[k - 1], Some(h)) && !ht(27).is_search(&txt) && clen(&txt) <= 60 && nxt.is_some() && num_key(c, &tx(nxt.unwrap()), false).0.is_some() && heads.len() - k - 1 >= 3 {
                let (fa, fb) = (style(&heads[k - 1]), style(h));
                if size(&fa) != 0.0 && (size(&fa) - size_d0(&fb)).abs() <= 0.3 && bold(&fa) == bold(&fb) {
                    h.set("_front2", V::Bool(true));
                    front.push(h.clone());
                    continue;
                }
            }
            break;
        }
        front.push(h.clone());
    }
    if !front.is_empty() && normc(c, &tx(front.last().unwrap())) != tn {
        let stop = heads[1..].iter().find(|h| front.iter().all(|f| !same(h, f))).cloned();
        let mut handled = false;
        if let Some(stop) = &stop {
            if c.h("frontol") && tr(stop, "outline") && front.iter().all(|f| tr(f, "outline")) {
                let mut seq: Vec<V> = front.clone();
                seq.push(stop.clone());
                let ok = seq.windows(2).all(|w| fnum(&getv(&w[0], "outline")).unwrap() < fnum(&getv(&w[1], "outline")).unwrap());
                if ok {
                    front.clear();
                    handled = true;
                }
            }
        }
        if !handled {
            if let Some(stop) = &stop {
                if lvl(stop) > lvl(front.last().unwrap()) && !tr(front.last().unwrap(), "_front2") {
                    front.pop();
                }
            }
        }
    }
    let rest: Vec<V> = heads[1..].iter().filter(|b| front.iter().all(|f| !same(b, f))).cloned().collect();
    if front.is_empty() || rest.len() < 3 {
        return;
    }
    for f in &front {
        set(c, f, 0, "s-front");
    }
    let ml = rest.iter().map(|b| lvl(b)).min().unwrap();
    if ml > 2 {
        for b in &rest {
            set(c, b, 2.max(lvl(b) - (ml - 2)), "s-front");
        }
    }
}

pub fn rule_tiergap(c: &mut Ctx, heads: &[V], cfg: &Cfg) {
    if cfg.slides() || cfg.non_flow() || heads.len() < 4 {
        return;
    }
    if lvl(&heads[0]) != 1 {
        return;
    }
    let mut top2 = 2i64;
    if cfg.fmt_is("odt") && c.h("tgodt") && isnone(&heads[0], "outline") && isnone(&heads[0], "inh_outline") && !heads.iter().any(|b| veq(&getv(b, "outline"), &vi(1)) || veq(&getv(b, "inh_outline"), &vi(1))) {
        top2 = 3;
    }
    let lv: Vec<i64> = heads.iter().map(|b| lvl(b)).collect();
    let mut cnt: Cnt<i64> = Cnt::new();
    for &l in &lv {
        if l >= 2 {
            cnt.add(l, 1);
        }
    }
    if cnt.len() == 0 {
        return;
    }
    let mxc = cnt.v.iter().map(|e| e.1).max().unwrap();
    let m = cnt.v.iter().filter(|e| e.1 == mxc).map(|e| e.0).min().unwrap();
    if m < 4 || cnt.get(&m) < 3 {
        return;
    }
    let f = lv.iter().position(|&l| l >= m).unwrap();
    if lv[f..].iter().any(|&l| l < m) || !lv[..f].iter().any(|&l| 2 <= l && l < m) {
        return;
    }
    if (0..f.saturating_sub(1)).any(|k| lv[k + 1] < lv[k]) {
        return;
    }
    if lv[..f].iter().filter(|&&l| l == m - 1).count() < 2 {
        return;
    }
    if top2 == 3 && !lv[1..f].contains(&2) {
        top2 = 2;
    }
    for b in &heads[f..] {
        set(c, b, top2.max(lvl(b) - (m - top2)), "s-tiergap");
    }
}

fn ins_after(bl: &V, t: &V, nb: &V) -> bool {
    let items = lst(bl);
    for (i, x) in items.iter().enumerate() {
        if same(x, t) {
            if let V::List(l) = bl {
                l.borrow_mut().insert(i + 1, nb.clone());
            }
            return true;
        }
        if t_is(x, "box") && ins_after(&kids_v(x), t, nb) {
            return true;
        }
    }
    false
}
fn kids_v(x: &V) -> V {
    match x.get("kids") {
        Some(v @ V::List(_)) => v,
        _ => list(vec![]),
    }
}
pub fn rule_fieldtitle(c: &mut Ctx, paras: &[V], cfg: &Cfg) {
    if cfg.slides() || !cfg.fmt_in(&["hwp", "hwpx"]) {
        return;
    }
    let hits: Vec<usize> = paras[..paras.len().min(60)].iter().enumerate().filter(|(_, b)| ht(28).is_match(&tx(b))).map(|x| x.0).collect();
    if hits.len() != 1 || hits[0] >= 15 {
        return;
    }
    let n = hits[0];
    let t = &paras[n];
    let tt = tx(t);
    let m = ht(28).match_(&tt).unwrap();
    let body = grp(&m, &tt, 1).unwrap();
    if ht(13).find_all(body).len() < 8 {
        return;
    }
    let before: Vec<&V> = paras[..n].iter().filter(|b| is_head(b)).collect();
    if before.iter().any(|b| lvl(b) >= 2) {
        return;
    }
    if is_head(t) && lvl(t) == 1 {
        return;
    }
    for b in &before {
        let tb = ht(29).sub("", &tx(b));
        if clen(&tb) > 12 || ht(30).is_search(&tb) {
            return;
        }
    }
    for b in &before {
        set(c, b, 0, "s-fieldtitle");
    }
    let mut lines: Vec<String> = tt.split('\n').filter(|x| !strip(x).is_empty()).map(|x| x.to_string()).collect();
    let mut tail: Option<String> = None;
    if lines.len() >= 2 && ht(31).is_match(lines.last().unwrap()) {
        let k = (1..lines.len()).find(|&i| ht(31).is_match(&lines[i]));
        let k = k.unwrap();
        tail = Some(lines[k..].join("\n"));
        lines.truncate(k);
    }
    t.set("text", s(&nsp(&lines.join(" "))));
    set(c, t, 1, "s-fieldtitle");
    if let Some(tail) = tail {
        if !tail.is_empty() {
            let mut items: Vec<(&'static str, V)> = vec![];
            if let V::Dict(d) = t {
                for (k, v) in d.borrow().iter() {
                    if !["role", "level", "text", "outline"].contains(k) {
                        items.push((*k, v.clone()));
                    }
                }
            }
            let nb = dict(items);
            nb.set("t", getv(t, "t"));
            nb.set("role", s("paragraph"));
            nb.set("text", s(&tail));
            let bl = match cfg.d.get("_blocks") {
                Some(v @ V::List(_)) if v.truthy() => v,
                _ => list(vec![]),
            };
            ins_after(&bl, t, &nb);
        }
    }
}

pub fn rule_masthead(c: &mut Ctx, paras: &[V], heads: &[V], cfg: &Cfg) {
    if cfg.slides() || cfg.non_flow() || heads.len() < 2 {
        return;
    }
    let (a, b) = (&heads[0], &heads[1]);
    if tr(a, "_decltitle") || tr(a, "_formtitle") {
        return;
    }
    let m2 = c.h("mast2");
    if m2 && lvl(a) <= 2 && lvl(b) <= 2 && !(lvl(a) == 1 && lvl(b) == 1) {
        let ta = ht(29).sub("", &tx(a));
        let tb = ht(29).sub("", &tx(b));
        let hg = c.h("hwpgrp");
        let pos: HashMap<usize, usize> = paras.iter().filter(|x| !(tr(x, "_grp") && hg)).enumerate().map(|(n, x)| (id(x), n)).collect();
        let bt_ = c.h("brktab");
        if !ta.is_empty() && clen(&ta) <= 12 && !ht(32).is_search(&ta) && !(bt_ && ht(33).is_search(&ta)) && clen(&tb) as f64 >= 10f64.max(2.5 * clen(&ta) as f64)
            && pos.get(&id(b)).map_or(1_000_000i64, |x| *x as i64) - pos.get(&id(a)).map_or(0i64, |x| *x as i64) <= 40 && !tr(a, "outline") && !(lvl(a) == 2 && lvl(b) == 2) && !(lvl(b) == 2 && heads[2..].iter().any(|x| lvl(x) == 1))
        {
            set(c, a, 0, "s-masthead3");
            if lvl(b) == 2 {
                set(c, b, 1, "s-masthead3");
            }
        }
        return;
    }
    if lvl(a) != 1 || lvl(b) != 1 {
        return;
    }
    let ta = ht(29).sub("", &tx(a));
    let tb = ht(29).sub("", &tx(b));
    if ta.is_empty() || clen(&ta) > 8 || ht(34).is_search(&ta) || (clen(&tb) as f64) < 10f64.max(2.5 * clen(&ta) as f64) {
        return;
    }
    let mut pos: HashMap<usize, usize> = paras.iter().enumerate().map(|(n, x)| (id(x), n)).collect();
    if c.h("hwpgrp") {
        pos = paras.iter().filter(|x| !tr(x, "_grp")).enumerate().map(|(n, x)| (id(x), n)).collect();
    }
    let dpos = pos.get(&id(b)).map_or(1_000_000i64, |x| *x as i64) - pos.get(&id(a)).map_or(0i64, |x| *x as i64);
    if dpos > 12 {
        return;
    }
    let (at, bt_) = (tx(a), tx(b));
    if c.h("title2p") && !(c.h("orgmast") && org_line(&at, &bt_)) && cfg.fmt_is("odt") && t2p_ok(&at, &bt_) && dpos == 1 && isnone(b, "outline") && isnone(b, "inh_outline") && size(&style(a)) != 0.0 && (size_d0(&style(a)) - size_d0(&style(b))).abs() <= 0.3 && bold(&style(a)) == bold(&style(b)) {
        return;
    }
    if c.h("hwpmastsz") && cfg.fmt_in(&["hwp", "hwpx"]) {
        let (sa, sb) = (size(&style(a)), size(&style(b)));
        if sa != 0.0 && sb != 0.0 && sa >= 2.0 * sb {
            return;
        }
    }
    set(c, a, 0, "s-masthead2");
}

fn ser_key(b: &V) -> Option<(String, i64)> {
    let t = nsp(&ht(12).sub("", &tx(b)));
    let m = ht(11).match_(&t)?;
    let g = grp(&m, &t, 2).unwrap();
    let n: Option<i64> = if g.chars().all(|ch| crate::infer::decimal(ch).is_some()) && !g.is_empty() {
        Some(pyint(g))
    } else if let Some(r) = rom(g) {
        Some(r)
    } else if g.chars().count() == 1 {
        Some(g.chars().next().unwrap() as i64 - 64)
    } else {
        None
    };
    let n = n?;
    if n == 0 {
        return None;
    }
    Some((grp(&m, &t, 1).unwrap().to_lowercase(), n))
}
fn rom(g: &str) -> Option<i64> {
    Some(match g {
        "Ⅰ" | "I" => 1,
        "Ⅱ" | "II" => 2,
        "Ⅲ" | "III" => 3,
        "Ⅳ" | "IV" => 4,
        "Ⅴ" | "V" => 5,
        "Ⅵ" | "VI" => 6,
        "Ⅶ" | "VII" => 7,
        "Ⅷ" | "VIII" => 8,
        "Ⅸ" | "IX" => 9,
        "Ⅹ" | "X" => 10,
        _ => return None,
    })
}
pub fn rule_sibx(c: &mut Ctx, heads: &[V]) {
    let n = heads.len();
    let keys: Vec<Option<(String, i64)>> = heads.iter().map(|b| ser_key(b)).collect();
    let mut done: std::collections::HashSet<usize> = std::collections::HashSet::new();
    let mut i = 0;
    while i < n {
        if keys[i].is_none() || done.contains(&i) {
            i += 1;
            continue;
        }
        let (w, mut last) = keys[i].clone().unwrap();
        let mut chain = vec![i];
        let mut j = i + 1;
        while j < n {
            if let Some(k) = &keys[j] {
                if k.0 == w && k.1 == last + 1 {
                    chain.push(j);
                    last += 1;
                    j += 1;
                    continue;
                }
            }
            if lvl(&heads[j]) > chain.iter().map(|&cc| lvl(&heads[cc])).min().unwrap() {
                j += 1;
                continue;
            }
            break;
        }
        if chain.len() >= 3 {
            let mut lvc: Cnt<i64> = Cnt::new();
            for &cc in &chain {
                lvc.add(lvl(&heads[cc]), 1);
            }
            let mode = lvc.most_common1().unwrap().0;
            if lvc.len() > 1 && lvc.get(&mode) >= 2 {
                let mut moves: Vec<(usize, i64)> = vec![];
                let cs: std::collections::HashSet<usize> = chain.iter().copied().collect();
                for &cc in &chain {
                    let old = lvl(&heads[cc]);
                    if old == mode {
                        continue;
                    }
                    let delta = mode - old;
                    let mut kids_ = vec![];
                    for q in cc + 1..n {
                        if lvl(&heads[q]) <= old || cs.contains(&q) {
                            break;
                        }
                        kids_.push(q);
                    }
                    moves.push((cc, mode));
                    for q in kids_ {
                        moves.push((q, 1.max(6.min(lvl(&heads[q]) + delta))));
                    }
                }
                for (q, l2) in moves {
                    set(c, &heads[q], l2, "s-sibx");
                }
            }
        }
        for x in &chain {
            done.insert(*x);
        }
        i = if chain.len() > 1 { *chain.last().unwrap() + 1 } else { i + 1 };
    }
}

pub fn rule_numpeer(c: &mut Ctx, heads: &[V]) {
    let n = heads.len();
    let info: Vec<NKey> = heads.iter().map(|b| nk(c, b)).collect();
    for bi in 0..n {
        let b = &heads[bi];
        let (k, nn) = (&info[bi].0, &info[bi].1);
        let k = match k {
            Some(k) if ["N.", "N.N", "N.N.N"].contains(k) && !nn.is_empty() => *k,
            _ => continue,
        };
        let lv = lvl(b);
        let (mut p, mut q): (Option<usize>, Option<usize>) = (None, None);
        for j in (0..bi).rev() {
            let ij = &info[j];
            if lvl(&heads[j]) < lv && ij.0 == Some(k) && !ij.1.is_empty() && ij.1.len() == nn.len() && ij.1[..ij.1.len() - 1] == nn[..nn.len() - 1] && ij.1[ij.1.len() - 1] == nn[nn.len() - 1] - 1 {
                p = Some(j);
                break;
            }
            if lvl(&heads[j]) <= lv - 1 && !(ij.0 == Some(k)) {
                break;
            }
        }
        for j in bi + 1..n {
            let ij = &info[j];
            if ij.0 == Some(k) && !ij.1.is_empty() && ij.1.len() == nn.len() && ij.1[..ij.1.len() - 1] == nn[..nn.len() - 1] && ij.1[ij.1.len() - 1] == nn[nn.len() - 1] + 1 {
                q = Some(j);
                break;
            }
            if lvl(&heads[j]) < lv && ij.0 != Some(k) {
                break;
            }
        }
        if p.is_none() && q.is_none() {
            continue;
        }
        let l = if let Some(p) = p { lvl(&heads[p]) } else { lvl(&heads[q.unwrap()]) };
        if l < 2 || l >= lv || (p.is_some() && q.is_some() && lvl(&heads[q.unwrap()]) != l) {
            continue;
        }
        let mut ok = true;
        for j in p.iter().chain(q.iter()) {
            let (sa, sb) = (style(b), style(&heads[*j]));
            if (size(&sa) - size(&sb)).abs() >= 0.3 || bold(&sa) != bold(&sb) {
                ok = false;
            }
        }
        if let Some(p) = p {
            if (p + 1..bi).any(|j| lvl(&heads[j]) <= l) {
                ok = false;
            }
        }
        if let Some(q) = q {
            if (bi + 1..q).any(|j| lvl(&heads[j]) <= l) {
                ok = false;
            }
        }
        if !ok {
            continue;
        }
        let delta = l - lv;
        set(c, b, l, "s-numpeer");
        for j in bi + 1..n {
            if lvl(&heads[j]) <= lv {
                break;
            }
            set(c, &heads[j], 1.max(6.min(lvl(&heads[j]) + delta)), "s-numpeer");
        }
    }
}

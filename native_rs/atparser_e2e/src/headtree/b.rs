// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use super::a::*;
use super::sm::Sm;
use super::*;
use crate::rxe::grp;

const SRC3: &[&str] = &["style", "outline", "attach"];

fn att_any(c: &Ctx, t: &str, wide: bool) -> bool {
    if ht(36).is_match(t) {
        return true;
    }
    if !wide {
        return false;
    }
    if c.att_bare && ht(38).is_match(t) {
        return true;
    }
    if let Some(m) = ht(37).match_(t) {
        if let Some(g4) = grp(&m, t, 4) {
            if let Some(f) = g4.chars().next() {
                return !":：-~)]>】〉".contains(f) && !is_digit_py(f);
            }
        }
    }
    false
}
fn szf(b: &V) -> f64 {
    match b.get("_famsz") {
        Some(v) if v.truthy() => fnum(&v).unwrap_or(0.0),
        _ => size(&style(b)),
    }
}
fn szsib_ok(heads: &[V], bi: usize, b: &V, top: &V) -> bool {
    if lvl(b) != lvl(top) || szf(b) <= 0.0 {
        return false;
    }
    if !isnone(b, "outline") && veq(&getv(b, "outline"), &getv(top, "outline")) {
        return false;
    }
    let ti = index_eq(heads, top);
    if !(ti + 1..bi.max(ti + 1)).any(|i| {
        let h = &heads[i];
        lvl(h) > lvl(b) && 0.0 < szf(h) && szf(h) < szf(b) - 0.4
    }) {
        return false;
    }
    let bd = bold(&style(b));
    heads[..ti].iter().any(|h| szf(h) > 0.0 && lvl(h) == lvl(b) && isnone(h, "outline") && (szf(h) - szf(b)).abs() <= 0.4 && bold(&style(h)) == bd)
}
fn bounded_num(t: &str, mj: &str) -> bool {
    let mut i = 0;
    while let Some(p) = t[i..].find(mj) {
        let a = i + p;
        let e = a + mj.len();
        let pre_ok = t[..a].chars().next_back().map_or(true, |ch| !crate::rxe::is_digit_re(ch));
        let post_ok = t[e..].chars().next().map_or(true, |ch| !crate::rxe::is_digit_re(ch));
        if pre_ok && post_ok {
            return true;
        }
        i = a + t[a..].chars().next().map_or(1, |ch| ch.len_utf8());
    }
    false
}
pub fn rule_sizestack(c: &mut Ctx, heads: &[V], cfg: &Cfg) {
    if cfg.slides() || cfg.non_flow() {
        return;
    }
    let gap = heads.iter().any(|b| tr(b, "outline"));
    let gapmode = match cfg.d.get("_gapmode") {
        Some(V::Str(s)) => s.to_string(),
        _ => "hybrid".to_string(),
    };
    let olsame = c.h("olsame");
    let szsib = c.h("szsib");
    let mut szcnt: Cnt<(i64, i64)> = Cnt::new();
    for b in heads {
        if !isnone(b, "outline") {
            szcnt.add((fnum(&getv(b, "outline")).expect("outline") as i64, r1(szf(b))), 1);
        }
    }
    let numsib = c.h("numsibss");
    let tocleaf = c.h("tocleafss") && cfg.fmt_in(&["hwp", "hwpx"]);
    let attss = c.h("attachss");
    let attw = c.h("attsib");
    let mut bad: std::collections::HashSet<usize> = std::collections::HashSet::new();
    if attw {
        let mut seen: std::collections::HashSet<&'static str> = std::collections::HashSet::new();
        for (i, b) in heads.iter().enumerate() {
            let k = nk0(c, b);
            let t = tx(b);
            if att_any(c, &t, true) && !ht(36).is_match(&t) && heads[i + 1..].iter().any(|h| match nk0(c, h) {
                Some(kk) => seen.contains(kk),
                None => false,
            }) {
                bad.insert(id(b));
            }
            if let Some(k) = k {
                seen.insert(k);
            }
        }
    }
    let isatt = |c: &Ctx, x: &V| -> bool { att_any(c, &tx(x), attw) && !bad.contains(&id(x)) };
    let (mut att_lv, mut att_seen): (Option<i64>, bool) = (None, false);
    let mut lastnum: HashMap<&'static str, (Vec<i64>, usize)> = HashMap::default();
    let mut stack: Vec<V> = vec![];
    let mut opened: Vec<V> = vec![];
    for (bi, b) in heads.iter().enumerate() {
        while !stack.is_empty() && !(szf(stack.last().unwrap()) > szf(b) + 0.4) {
            stack.pop();
        }
        while !opened.is_empty() && lvl(opened.last().unwrap()) >= lvl(b) {
            opened.pop();
        }
        let (nkk, nn) = if numsib { nk(c, b) } else { (None, vec![]) };
        let mut sib_ok = false;
        if let (Some(k), false) = (nkk, nn.is_empty()) {
            if let Some((pn, pi)) = lastnum.get(k) {
                let p = &heads[*pi];
                sib_ok = !pn.is_empty() && pn.len() == nn.len() && nn[nn.len() - 1] == pn[pn.len() - 1] + 1 && nn[..nn.len() - 1] == pn[..pn.len() - 1] && lvl(p) == lvl(b) && !stack.is_empty() && !same(stack.last().unwrap(), p) && heads[*pi + 1..bi].iter().all(|h| lvl(h) > lvl(p));
            }
        }
        if let (Some(k), false) = (nkk, nn.is_empty()) {
            lastnum.insert(k, (nn.clone(), bi));
        }
        let btxt = tx(b);
        let top_lv = stack.last().map(|x| lvl(x));
        if sib_ok && lvl(b) <= top_lv.unwrap() {
            c.fire("s-numsibss", &btxt);
        } else if !stack.is_empty() && tr(b, "_tspeer") && lvl(b) <= top_lv.unwrap() {
        } else if !stack.is_empty() && lvl(b) <= top_lv.unwrap() && olsame && !isnone(b, "outline") && veq(&getv(b, "outline"), &getv(stack.last().unwrap(), "outline")) && lvl(b) == top_lv.unwrap()
            && szcnt.get(&(fnum(&getv(b, "outline")).unwrap() as i64, r1(szf(stack.last().unwrap())))) == 1 && szcnt.get(&(fnum(&getv(b, "outline")).unwrap() as i64, r1(szf(b)))) >= 3
        {
            c.fire("s-olsame", &btxt);
        } else if !stack.is_empty() && attss && lvl(b) <= top_lv.unwrap() && isatt(c, b) && ((attw && att_lv.is_some() && isatt(c, stack.last().unwrap())) || !isatt(c, stack.last().unwrap())) && (att_lv.is_some() || (lvl(b) == top_lv.unwrap() && top_lv.unwrap() >= 2)) {
            if att_lv.is_some() && lvl(b) != att_lv.unwrap() {
                set(c, b, att_lv.unwrap(), "s-attachss");
            } else {
                c.fire("s-attachss", &btxt);
            }
        } else if !stack.is_empty() && szsib && szsib_ok(heads, bi, b, stack.last().unwrap()) {
            c.fire("s-szsib", &btxt);
        } else if !stack.is_empty() && lvl(b) <= top_lv.unwrap() {
            let old = lvl(b);
            set(c, b, 6.min(top_lv.unwrap() + 1), "s-sizestack");
            if c.h("sssub") && cfg.fmt_in(&["odt", "docx"]) && lvl(b) > old {
                for h in &heads[bi + 1..] {
                    let ht_ = nsp(&tx(h));
                    if lvl(h) <= old || ht(10).match_(&ht_).is_none() {
                        break;
                    }
                    let m = ht(10).match_(&ht_).unwrap();
                    let mj = grp(&m, &ht_, 1).unwrap();
                    if !stack.is_empty() && bounded_num(&tx(stack.last().unwrap()), mj) {
                        break;
                    }
                    if heads[..bi].iter().any(|x| ht(10).match_(&nsp(&tx(x))).is_some() && lvl(x) == lvl(h)) {
                        break;
                    }
                    set(c, h, 6.min(lvl(h) + lvl(b) - old), "s-sssub");
                }
            }
        } else if gap && gapmode == "hybrid" && !stack.is_empty() && lvl(b) > top_lv.unwrap() + 1 {
            let tl = top_lv.unwrap();
            let mid: Vec<&V> = opened.iter().filter(|h| tl < lvl(h) && lvl(h) < lvl(b)).collect();
            let gb = c.h("gapbold") && ht(10).match_(&nsp(&btxt)).is_some() && mid.iter().any(|h| (szf(h) - szf(b)).abs() <= 0.4 && ht(10).match_(&nsp(&tx(h))).is_none() && !tr(h, "outline"));
            if !(tr(b, "outline") && mid.iter().any(|h| (szf(h) - szf(b)).abs() <= 0.4)) && !gb {
                set(c, b, tl + 1, "s-sizestack");
            }
        }
        if attss && !att_seen && isatt(c, b) && (lvl(b) == 2 || ht(36).is_match(&btxt)) {
            att_seen = true;
            att_lv = if lvl(b) >= 2 { Some(lvl(b)) } else { None };
        }
        while !stack.is_empty() && lvl(stack.last().unwrap()) >= lvl(b) {
            stack.pop();
        }
        if !(tocleaf && ht(35).is_match(strip(&btxt))) {
            stack.push(b.clone());
        }
        while !opened.is_empty() && lvl(opened.last().unwrap()) >= lvl(b) {
            opened.pop();
        }
        opened.push(b.clone());
    }
}

pub fn rule_parpeer(c: &mut Ctx, heads: &[V], cfg: &Cfg) {
    if !cfg.fmt_in(&["odt", "docx"]) || heads.len() < 4 {
        return;
    }
    let face = |b: &V| -> (i64, bool) {
        let st_ = style(b);
        (r1(size(&st_)), bold(&st_))
    };
    let mut fc: Cnt<(i64, bool)> = Cnt::new();
    for b in heads {
        fc.add(face(b), 1);
    }
    let key = |b: &V| -> Option<Vec<String>> {
        let l = tx(b).to_lowercase();
        let w = ht(39).find_all(&l);
        if w.len() >= 4 {
            Some(w[..3].iter().map(|x| x.to_string()).collect())
        } else {
            None
        }
    };
    let keys: Vec<Option<Vec<String>>> = heads.iter().map(|b| key(b)).collect();
    let mut kc: Cnt<Vec<String>> = Cnt::new();
    for k in keys.iter().flatten() {
        kc.add(k.clone(), 1);
    }
    for (i, b) in heads.iter().enumerate() {
        let k = match &keys[i] {
            Some(k) => k,
            None => continue,
        };
        if i == 0 || kc.get(k) < 3 || face(b).0 == 0 || fc.get(&face(b)) != 1 {
            continue;
        }
        let mut pc: Cnt<i64> = Cnt::new();
        let mut np = 0;
        for (j, h) in heads.iter().enumerate() {
            if j != i && keys[j].as_ref() == Some(k) && lvl(h) > lvl(b) {
                pc.add(lvl(h), 1);
                np += 1;
            }
        }
        if np < 2 {
            continue;
        }
        let lv = pc.most_common1().unwrap().0;
        if lv != lvl(b) + 1 || lvl(&heads[i - 1]) != lvl(b) || face(&heads[i - 1]).0 >= face(b).0 {
            continue;
        }
        if i + 1 < heads.len() && lvl(&heads[i + 1]) > lvl(b) && keys[i + 1].as_ref() != Some(k) {
            continue;
        }
        set(c, b, lv, "s-parpeer");
    }
}

fn att_mark(c: &Ctx, t: &str) -> bool {
    ht(36).is_match(t) || ht(37).is_match(t) || (c.att_bare && ht(38).is_match(t))
}
pub fn rule_attkid(c: &mut Ctx, heads: &[V]) {
    let n = heads.len();
    let mut i = 0;
    while i < n {
        let a = &heads[i];
        let t = tx(a);
        let l = lvl(a);
        if l >= 2 && att_any(c, &t, true) && i + 1 < n && lvl(&heads[i + 1]) == l && !att_mark(c, &tx(&heads[i + 1])) {
            let mut j = i + 1;
            while j < n && lvl(&heads[j]) >= l && !(lvl(&heads[j]) == l && att_mark(c, &tx(&heads[j]))) {
                j += 1;
            }
            if (i + 1..j).all(|k| lvl(&heads[k]) < 6) {
                for k in i + 1..j {
                    set(c, &heads[k], lvl(&heads[k]) + 1, "s-attkid");
                }
            }
            i = j;
            continue;
        }
        i += 1;
    }
}
pub fn rule_circkid(c: &mut Ctx, heads: &[V]) {
    let n = heads.len();
    let mut i = 1;
    while i < n {
        let t = strip(&tx(&heads[i])).to_string();
        if ht(40).is_match(&t) && !ht(40).is_match(strip(&tx(&heads[i - 1]))) {
            let p = &heads[i - 1];
            let l = lvl(&heads[i]);
            if lvl(p) == l && l < 6 && ht(41).is_match(strip(&tx(p))) {
                let mut j = i;
                while j < n && (lvl(&heads[j]) > l || (lvl(&heads[j]) == l && ht(40).is_match(strip(&tx(&heads[j]))))) {
                    j += 1;
                }
                if (i..j).all(|k| lvl(&heads[k]) < 6) {
                    for k in i..j {
                        set(c, &heads[k], lvl(&heads[k]) + 1, "s-circkid");
                    }
                }
                i = j;
                continue;
            }
        }
        i += 1;
    }
}

fn face_lighter(x: &V, lab: &V) -> bool {
    let (sx, sl) = (style(x), style(lab));
    if size(&sx) == 0.0 || size(&sl) == 0.0 {
        return false;
    }
    size(&sx) < size(&sl) - 0.4 || ((size(&sx) - size(&sl)).abs() <= 0.4 && bold(&sl) && !bold(&sx))
}
pub fn rule_lblsib(c: &mut Ctx, heads: &[V], cfg: &Cfg) {
    let hs: Vec<V> = heads.iter().filter(|b| is_head(b)).cloned().collect();
    let n = hs.len();
    for i in 0..n {
        let b = &hs[i];
        if !ht(42).is_search(&tx(b)) || i + 1 >= n {
            continue;
        }
        if cfg.fmt_is("epub") && tr(b, "outline") && c.h("epubcolonh") {
            continue;
        }
        let l = lvl(b);
        let mut j = i + 1;
        while j < n && lvl(&hs[j]) > l {
            j += 1;
        }
        let run = &hs[i + 1..j];
        if !run.is_empty() && run.iter().filter(|x| ht(43).is_match(&tx(x))).count() * 2 >= run.len() {
            continue;
        }
        if !run.is_empty() && cfg.fmt_is("odt") && c.h("lblface") {
            let m = run.iter().map(|y| lvl(y)).min().unwrap();
            if run.iter().filter(|x| lvl(x) == m).all(|x| face_lighter(x, b)) {
                continue;
            }
        }
        if !run.is_empty() && run.iter().map(|x| lvl(x)).min().unwrap() > l {
            let d = run.iter().map(|x| lvl(x)).min().unwrap() - l;
            for x in run {
                set(c, x, lvl(x) - d, "s-lblsib");
            }
        }
    }
}
pub fn rule_sib(c: &mut Ctx, heads: &[V], rule: &str) {
    let n = heads.len();
    let mut i = 0;
    while i < n {
        let (k, nums) = nk(c, &heads[i]);
        let k = match k {
            Some(k) => k,
            None => {
                i += 1;
                continue;
            }
        };
        let mut chain = vec![i];
        let mut j = i + 1;
        let mut last = nums;
        while j < n {
            let (k2, n2) = nk(c, &heads[j]);
            if k2 == Some(k) && !n2.is_empty() && !last.is_empty() && n2[n2.len() - 1] == last[last.len() - 1] + 1 && n2[..n2.len() - 1] == last[..last.len() - 1] {
                chain.push(j);
                last = n2;
                j += 1;
                continue;
            }
            if lvl(&heads[j]) > chain.iter().map(|&cc| lvl(&heads[cc])).min().unwrap() {
                j += 1;
                continue;
            }
            break;
        }
        if chain.len() >= 3 {
            let mut mc: Cnt<i64> = Cnt::new();
            for &cc in &chain {
                mc.add(lvl(&heads[cc]), 1);
            }
            let mode = mc.most_common1().unwrap().0;
            for &cc in &chain {
                let b = &heads[cc];
                let mut leaf = cc + 1 >= n || lvl(&heads[cc + 1]) <= lvl(b);
                if !leaf && rule == "s-sibpost" {
                    leaf = chain.contains(&(cc + 1)) && lvl(&heads[cc + 1]) == mode;
                }
                if leaf && (lvl(b) - mode).abs() == 1 {
                    set(c, b, mode, rule);
                }
            }
        }
        i = if chain.len() > 1 { (i + 1).max(*chain.last().unwrap() + 1) } else { i + 1 };
    }
}

fn fam_rank(k: &str) -> i64 {
    const ALL: &[&str] = &["제N편", "제N장", "제N절", "제N관", "제N조", "N.N.N", "N.N", "N.", "(N)", "N)", "가.", "(가)", "A.", "R.", "①", "부표N", "가)", "⑴", "㉮"];
    ALL.iter().position(|x| *x == k).map_or(99, |p| p as i64)
}
fn parent_score(c: &Ctx, cc: &V, child: &V, first_after_prev: bool, adjacent: bool, body: Option<f64>) -> i64 {
    let t = nsp(&tx(cc));
    if t.is_empty() || clen(&t) > 80 || ht(2).is_search(&t) || !ht(13).is_search(&t) || tr(cc, "list") || tr(cc, "plain_line") || tr(cc, "toc_line") || &*role(cc) != "paragraph" || t.ends_with(':') || t.ends_with('：') || tr(cc, "cols") || nwords(&t) > 10 {
        return -1;
    }
    let mut sc = 0;
    let kc = nk0(c, child);
    let kp = num_key(c, &t, false).0;
    let fam = kc.is_some() && kp.is_some() && fam_rank(kp.unwrap()) < fam_rank(kc.unwrap());
    let (cs, ps) = (style(child), style(cc));
    let face = fam || bold(&ps) || (body.is_some() && size(&ps) != 0.0 && size(&ps) > 1.05 * body.unwrap()) || tr(cc, "toc_level");
    if !face {
        return -1;
    }
    if fam {
        sc += 2;
    }
    if size(&ps) != 0.0 && size(&cs) != 0.0 && size(&ps) >= size(&cs) {
        sc += 1;
    }
    if bold(&ps) {
        sc += 1;
    }
    if first_after_prev {
        sc += 1;
    }
    if adjacent {
        sc += 1;
    }
    if tr(cc, "toc_level") {
        sc += 3;
    }
    sc
}
pub fn rule_hfix(c: &mut Ctx, heads: &[V], paras: &[V], cfg: &Cfg) {
    let mut prev: Option<V> = None;
    let peer = c.h("hfixpeer") && cfg.fmt_is("odt");
    let mut jumps: Vec<(V, i64)> = vec![];
    let mut dotted: HashMap<Vec<i64>, V> = HashMap::default();
    let pos: HashMap<usize, usize> = paras.iter().enumerate().map(|(n, b)| (id(b), n)).collect();
    let mut sizes: Cnt<i64> = Cnt::new();
    for cc in paras {
        let sz = size(&style(cc));
        if sz != 0.0 && !is_head(cc) {
            sizes.add(r1(sz), clen(&tx(cc)) as i64);
        }
    }
    let body: Option<f64> = sizes.most_common1().map(|x| x.0 as f64 / 10.0);
    let mut kl: Cnt<(Option<&'static str>, i64)> = Cnt::new();
    for b in heads {
        kl.add((nk0(c, b), lvl(b)), 1);
    }
    for b in heads {
        if !is_head(b) {
            continue;
        }
        let (k, nums) = nk(c, b);
        if matches!(k, Some("N.N") | Some("N.N.N")) && !nums.is_empty() {
            if let Some(parent) = dotted.get(&nums[..nums.len() - 1].to_vec()) {
                if lvl(b) <= lvl(parent) {
                    set(c, b, 6.min(lvl(parent) + 1), "s-hfix");
                }
            }
        }
        if matches!(k, Some("N.") | Some("N.N") | Some("N.N.N")) && !nums.is_empty() {
            dotted.insert(nums.clone(), b.clone());
        }
        let bracket = ht(44).is_match(&tx(b));
        if let Some(pv) = prev.clone() {
            if lvl(b) > lvl(&pv) + 1 && !(k.is_some() && kl.get(&(k, lvl(b))) >= 2) && !bracket {
                let mut best: Option<V> = None;
                let mut bs = 1i64;
                if !paras.is_empty() && ht(13).find_all(&tx(b)).len() >= 3 {
                    let lo = pos.get(&id(&pv)).map_or(-1i64, |x| *x as i64) + 1;
                    let hi = pos.get(&id(b)).map_or(0i64, |x| *x as i64);
                    for n in lo..hi {
                        let pn = &paras[n as usize];
                        if tr(pn, "_italicsub") || tr(pn, "_parenp") || (tr(pn, "_closer") && cfg.fmt_in(&["hwp", "hwpx"])) {
                            continue;
                        }
                        if c.cont(pn) != c.cont(b) {
                            continue;
                        }
                        let sc = parent_score(c, pn, b, n == lo, n == hi - 1, body);
                        if sc > bs {
                            best = Some(pn.clone());
                            bs = sc;
                        }
                    }
                }
                if let Some(best) = best {
                    best.set("text", s(&nsp(&tx(&best))));
                    set(c, &best, (lvl(&pv) + 1).max(lvl(b) - 1), "s-hfix");
                    prev = Some(best.clone());
                    if lvl(b) > lvl(&best) + 1 {
                        set(c, b, lvl(&best) + 1, "s-hfix");
                    }
                } else {
                    let old = lvl(b);
                    set(c, b, lvl(&pv) + 1, "s-hfix");
                    if peer && lvl(b) < old {
                        jumps.push((b.clone(), old));
                    }
                }
            }
        }
        prev = Some(b.clone());
    }
    let hs2: Vec<V> = heads.iter().filter(|x| is_head(x)).cloned().collect();
    for (b, old) in &jumps {
        let i = index_eq(&hs2, b);
        let mut run: Vec<V> = vec![];
        for h2 in &hs2[i + 1..] {
            if lvl(h2) < *old {
                break;
            }
            if lvl(h2) == *old && same_face(b, h2) && src(b) == src(h2) && nk0(c, h2) == nk0(c, b) {
                run.push(h2.clone());
            }
        }
        if run.len() == 1 {
            set(c, &run[0], lvl(b), "s-hfixpeer");
        }
    }
}
pub fn same_face(a: &V, b: &V) -> bool {
    let (sa, sb) = (style(a), style(b));
    if (size(&sa) - size(&sb)).abs() >= 0.3 || bold(&sa) != bold(&sb) {
        return false;
    }
    let (fa, fb) = (getv(&sa, "font"), getv(&sb, "font"));
    !(fa.truthy() && fb.truthy() && !veq(&fa, &fb))
}

fn page_key(b: &V) -> i64 {
    match b.get("page") {
        None => 1,
        Some(V::None) => i64::MIN,
        Some(v) => fnum(&v).expect("page") as i64,
    }
}
pub fn rule_hfake(c: &mut Ctx, paras: &[V], heads0: &[V], cfg: &Cfg) {
    if !cfg.slides() {
        let mut firsts: HashMap<i64, usize> = HashMap::default();
        for b in paras {
            firsts.entry(page_key(b)).or_insert(id(b));
        }
        let npages = firsts.len();
        let mut pages: HashMap<String, std::collections::HashSet<i64>> = HashMap::default();
        let mut opens: HashMap<String, usize> = HashMap::default();
        for b in heads0 {
            let t = normc(c, &tx(b));
            pages.entry(t.clone()).or_default().insert(page_key(b));
            *opens.entry(t).or_insert(0) += (firsts.get(&page_key(b)) == Some(&id(b))) as usize;
        }
        let mut seen: std::collections::HashSet<String> = std::collections::HashSet::new();
        for b in heads0 {
            let t = normc(c, &tx(b));
            let np = pages[&t].len();
            if !t.is_empty() && np >= 3 && np as f64 >= 0.5 * npages as f64 && opens[&t] == np {
                if seen.contains(&t) {
                    set(c, b, 0, "s-hfake");
                }
                seen.insert(t);
            }
        }
    }
    let heads: Vec<V> = heads0.iter().filter(|b| is_head(b)).cloned().collect();
    let allb: Vec<V> = match cfg.d.get("_all_blocks") {
        Some(v) if v.truthy() => lst(&v),
        _ => paras.to_vec(),
    };
    let idx: HashMap<usize, usize> = allb.iter().enumerate().map(|(i, b)| (id(b), i)).collect();
    let boxkeep = c.h("numrunbox");
    let mut run: Vec<V> = vec![];
    fn close(c: &mut Ctx, run: &mut Vec<V>, idx: &HashMap<usize, usize>) {
        if run.len() >= 3 {
            let sent = run.iter().filter(|b| ht(2).is_search(&tx(b)) || clen(&tx(b)) > 80).count();
            let adjacent = run.windows(2).filter(|w| idx[&id(&w[1])] as i64 - idx[&id(&w[0])] as i64 == 1).count();
            if sent as f64 >= 0.5 * run.len() as f64 || adjacent >= run.len() - 1 {
                for b in run.iter() {
                    set(c, b, 0, "s-hfake");
                    b.set("plain_line", V::Bool(true));
                }
            }
        }
        run.clear();
    }
    let sheet = c.h("sheetnumrun");
    for b in &heads {
        if tr(b, "_tocref") {
            close(c, &mut run, &idx);
            continue;
        }
        if tr(b, "sheet_name") && sheet && cfg.fmt_in(&["xls", "xlsx", "ods"]) {
            close(c, &mut run, &idx);
            continue;
        }
        if tr(&dd(b, "hinfo"), "inh") {
            close(c, &mut run, &idx);
            continue;
        }
        if boxkeep && src_is(b, "box") {
            close(c, &mut run, &idx);
            continue;
        }
        let (k, nums) = nk(c, b);
        if matches!(k, Some("N.") | Some("N)") | Some("(N)") | Some("①")) && !nums.is_empty() && !run.is_empty() {
            let (rk, rn) = nk(c, run.last().unwrap());
            if rk == k && nums[nums.len() - 1] == rn[rn.len() - 1] + 1 && lvl(b) == lvl(run.last().unwrap()) {
                run.push(b.clone());
                continue;
            }
        }
        close(c, &mut run, &idx);
        if matches!(k, Some("N.") | Some("N)") | Some("(N)") | Some("①")) && !nums.is_empty() {
            run.push(b.clone());
        }
    }
    close(c, &mut run, &idx);
    for b in &heads {
        if is_head(b) && !ht(45).is_search(&tx(b)) {
            set(c, b, 0, "s-hfake");
        }
    }
    if c.h("attdup") {
        let title = |t: &str, rx: &Rx| -> String {
            match rx.match_(t) {
                None => String::new(),
                Some(m) => {
                    let e = m[0].unwrap().1;
                    norm(&ht(48).sub("", &t[e..]))
                }
            }
        };
        let hs: Vec<V> = paras.iter().filter(|b| is_head(b)).cloned().collect();
        for (i, b) in hs.iter().enumerate() {
            let tb = title(&tx(b), ht(46));
            if clen(&tb) < 6 {
                continue;
            }
            for cc in &hs[i + 1..] {
                let tc = title(&tx(cc), ht(47));
                if !ht(46).is_match(&tx(cc)) && !tc.is_empty() && super::sm::ratio(&tb, &tc) >= 0.9 {
                    set(c, b, 0, "s-attdup");
                    break;
                }
            }
        }
    }
    if tr(&cfg.d, "small_heads") {
        let mut sizes: Cnt<i64> = Cnt::new();
        for b in paras {
            let sz = size(&style(b));
            if sz != 0.0 && !is_head(b) {
                sizes.add(r1(sz), clen(&tx(b)) as i64);
            }
        }
        let body = sizes.most_common1().map(|x| x.0 as f64 / 10.0);
        for b in &heads {
            let sz = size(&style(b));
            if body.is_some() && sz != 0.0 && is_head(b) && !tr(b, "outline") && !tr(b, "slide_title") && sz < 0.8 * body.unwrap() && !ht(44).is_match(&tx(b)) {
                set(c, b, 0, "s-hfake");
            }
        }
    }
    let _ = Sm::new;
}

pub fn is_caps(t: &str) -> Option<bool> {
    let al: Vec<char> = t.chars().filter(|&ch| crate::infer::is_alpha(ch)).collect();
    let l: Vec<char> = al.iter().copied().filter(|ch| ch.to_lowercase().collect::<String>() != ch.to_uppercase().collect::<String>()).collect();
    if l.len() < 3 || (l.len() as f64) < 0.8 * al.len() as f64 {
        return None;
    }
    Some(l.iter().all(|ch| crate::pyuni::isupper(ch)))
}
const FAM_KEYS: &[&str] = &["N.", "N)", "(N)", "가.", "(가)", "①", "R.", "A."];
fn fam_key(k: Option<&'static str>) -> bool {
    k.map_or(false, |k| FAM_KEYS.contains(&k))
}
fn bold_line(b: &V, maxlen: usize) -> bool {
    let t = nsp(&tx(b));
    let st_ = style(b);
    !t.is_empty() && clen(&t) <= maxlen && !strip(&tx(b)).contains('\n') && tr(&st_, "bold") && &*role(b) == "paragraph" && !tr(b, "plain_line") && !tr(b, "toc_line") && !tr(b, "cols")
}
pub fn rule_solohead(c: &mut Ctx, paras: &[V], cfg: &Cfg) {
    if paras.is_empty() {
        return;
    }
    if paras.iter().any(|b| is_head(b)) && !c.h("leadcaps") {
        return;
    }
    let b = match paras.iter().find(|x| !strip(&tx(x)).is_empty() && !tr(x, "_mast") && !matches!(&*role(x), "header" | "footer" | "comment" | "footnote" | "endnote")) {
        Some(b) => b.clone(),
        None => return,
    };
    if c.cont(&b).map_or(false, |x| x != 0) || tr(&b, "list") || &*role(&b) != "paragraph" {
        return;
    }
    let t = nsp(&tx(&b));
    let st_ = style(&b);
    let mut plain = false;
    if !bold(&st_) {
        if !c.h("plainsolo") || paras.iter().any(|x| is_head(x)) || !(15 <= clen(&t) && clen(&t) <= 150) || nwords(&t) < 3 {
            return;
        }
        plain = true;
    }
    if clen(&t) > 200 || strip(&tx(&b)).contains('\n') || ht(50).is_search(&t) || (t.ends_with('.') && is_caps(&t) != Some(true) ) {
        return;
    }
    let mut sizes: Cnt<i64> = Cnt::new();
    for cc in paras {
        let sz = size(&style(cc));
        if sz != 0.0 {
            sizes.add(r1(sz), clen(&tx(cc)) as i64);
        }
    }
    let mut body: Option<f64> = sizes.most_common1().map(|x| x.0 as f64 / 10.0);
    let blocks = getv(&cfg.d, "_blocks");
    if plain {
        if blocks.truthy() {
            body = Some(super::bodystyle::body_style(c, &blocks).0);
        }
        if !(body.is_some() && body.unwrap() != 0.0 && size(&st_) >= 1.15 * body.unwrap() - 0.01) {
            return;
        }
    } else if !(is_caps(&t) == Some(true) || (body.is_some() && size(&st_) > body.unwrap() + 0.5)) {
        return;
    }
    let has_table = lst(&blocks).iter().any(|x| t_is(x, "table"));
    if is_head(&b) || (paras.len() < 3 && !(plain && has_table)) {
        return;
    }
    let hs: Vec<V> = paras.iter().filter(|x| is_head(x)).cloned().collect();
    if !hs.is_empty() {
        let pos: HashMap<usize, usize> = paras.iter().enumerate().map(|(n, x)| (id(x), n)).collect();
        if pos[&id(&hs[0])] < pos[&id(&b)] || hs.iter().map(|x| lvl(x)).min().unwrap() != 1 || is_caps(&t) != Some(true) || nwords(&t) < 3 {
            return;
        }
        let h1: Vec<&V> = hs.iter().filter(|x| lvl(x) == 1).collect();
        let ctr = |x: &V| -> bool {
            let a = match pinfo_get(x, "align") {
                V::Str(s) => s.to_uppercase(),
                _ => String::new(),
            };
            a == "CENTER" || a == "CENTRE"
        };
        let lc2 = c.h("leadcaps2") && ctr(&b) && h1.len() >= 2 && h1.iter().all(|x| !ctr(x) && is_caps(&nsp(&tx(x))) != Some(true) && size(&style(x)) <= size(&st_) + 0.1);
        if !lc2 && hs.iter().any(|x| lvl(x) == 1 && num_key(c, &tx(x), true).0.is_none()) {
            return;
        }
        for x in &hs {
            set(c, x, 6.min(lvl(x) + 1), "s-leadcaps");
        }
    }
    b.set("text", s(&t));
    set(c, &b, 1, "s-solohead");
}
pub fn rule_famfill(c: &mut Ctx, paras: &[V], famlong: bool) {
    let pos: HashMap<usize, usize> = paras.iter().enumerate().map(|(n, b)| (id(b), n)).collect();
    let heads: Vec<V> = paras.iter().filter(|b| is_head(b)).cloned().collect();
    for h in &heads {
        if !is_head(h) {
            continue;
        }
        let (k, nums) = num_key(c, &tx(h), true);
        if !fam_key(k) || nums.is_empty() {
            continue;
        }
        for step in [1i64, -1] {
            let (mut cur, mut cn) = (h.clone(), nums.clone());
            let mut n = pos[&id(h)] as i64 + step;
            while 0 <= n && (n as usize) < paras.len() {
                let cc = &paras[n as usize];
                if is_head(cc) && lvl(cc) <= lvl(&cur) {
                    let (k2, n2) = num_key(c, &tx(cc), true);
                    if k2 == k && !n2.is_empty() && n2[..n2.len() - 1] == cn[..cn.len() - 1] && n2[n2.len() - 1] == cn[cn.len() - 1] + step {
                        cur = cc.clone();
                        cn = n2;
                        n += step;
                        continue;
                    }
                    break;
                }
                let (k2, n2) = num_key(c, &tx(cc), true);
                if k2 == k && !n2.is_empty() {
                    if n2[..n2.len() - 1] == cn[..cn.len() - 1] && n2[n2.len() - 1] == cn[cn.len() - 1] + step && !is_head(cc) && (title_line(cc, 80, false) || (famlong && src_is(h, "bold") && bold_line(cc, 300))) && same_face(cc, h) && c.cont(cc) == c.cont(h) {
                        cc.set("text", s(&nsp(&tx(cc))));
                        cc.pop("list");
                        set(c, cc, lvl(h), "s-famfill");
                        cur = cc.clone();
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
}
pub fn rule_famgap(c: &mut Ctx, paras: &[V]) {
    let heads: Vec<V> = paras.iter().filter(|b| is_head(b)).cloned().collect();
    let pos: HashMap<usize, usize> = paras.iter().enumerate().map(|(n, b)| (id(b), n)).collect();
    let mut hk: Vec<(V, &'static str, i64)> = vec![];
    for h in &heads {
        let (k, nums) = num_key(c, &tx(h), true);
        if fam_key(k) && nums.len() == 1 {
            hk.push((h.clone(), k.unwrap(), nums[0]));
        }
    }
    for w in hk.windows(2) {
        let (h, k, n) = (&w[0].0, w[0].1, w[0].2);
        let (h2, k2, m) = (&w[1].0, w[1].1, w[1].2);
        if k2 != k || m - n < 2 || lvl(h) != lvl(h2) || c.cont(h) != c.cont(h2) {
            continue;
        }
        let (a, z) = (pos[&id(h)] + 1, pos[&id(h2)]);
        let seg: &[V] = if a <= z { &paras[a..z] } else { &[] };
        if seg.iter().any(|x| is_head(x) && lvl(x) <= lvl(h)) {
            continue;
        }
        let mut mem: Vec<(V, i64)> = vec![];
        for x in seg {
            let (kk, nn) = num_key(c, &tx(x), true);
            if kk == Some(k) && nn.len() == 1 {
                mem.push((x.clone(), nn[0]));
            }
        }
        let want: Vec<i64> = (n + 1..m).collect();
        if mem.iter().map(|x| x.1).collect::<Vec<_>>() != want {
            continue;
        }
        if !mem.iter().all(|(x, _)| title_line(x, 160, true) && c.cont(x) == c.cont(h) && !is_head(x)) {
            continue;
        }
        for (x, _) in &mem {
            x.set("text", s(&nsp(&tx(x))));
            x.pop("list");
            set(c, x, lvl(h), "s-famgap");
            x.set("_famsz", getv(&style(h), "size"));
        }
    }
}
pub fn rule_bigsec(c: &mut Ctx, paras: &[V], allb: &[V]) {
    let idx: HashMap<usize, usize> = allb.iter().enumerate().map(|(n, b)| (id(b), n)).collect();
    for (n, b) in paras.iter().enumerate() {
        if is_head(b) || c.cont(b).map_or(false, |x| x != 0) || !title_line(b, 60, false) {
            continue;
        }
        let (k, nums) = nk(c, b);
        if !fam_key(k) || nums.is_empty() || nums[nums.len() - 1] != 1 {
            continue;
        }
        let prev = (0..n).rev().map(|q| &paras[q]).find(|x| is_head(x)).cloned();
        let mut mem = vec![b.clone()];
        let mut last = nums;
        for cc in &paras[n + 1..] {
            if is_head(cc) && (prev.is_none() || lvl(cc) <= lvl(prev.as_ref().unwrap())) {
                break;
            }
            let (k2, n2) = nk(c, cc);
            if k2 == k && !n2.is_empty() && n2[..n2.len() - 1] == last[..last.len() - 1] && n2[n2.len() - 1] == last[last.len() - 1] + 1 && !c.cont(cc).map_or(false, |x| x != 0) {
                if !title_line(cc, 60, false) || is_head(cc) || !same_face(cc, b) {
                    break;
                }
                mem.push(cc.clone());
                last = n2;
            }
        }
        if mem.len() < 2 {
            continue;
        }
        let mut big = 0usize;
        for j in 0..mem.len() - 1 {
            let (a, z) = (idx.get(&id(&mem[j])), idx.get(&id(&mem[j + 1])));
            let (a, z) = match (a, z) {
                (Some(a), Some(z)) => (*a, *z),
                _ => break,
            };
            let (mut np_, mut nh) = (0usize, 0usize);
            let mut objs: std::collections::HashSet<usize> = std::collections::HashSet::new();
            let slice: &[V] = if a + 1 <= z { &allb[a + 1..z] } else { &[] };
            for x in slice {
                let xt = bt(x);
                if &*xt == "p" {
                    if let Some(bx) = c.cont(x).filter(|v| *v != 0) {
                        objs.insert(bx);
                    } else if is_head(x) {
                        nh += 1;
                    } else if !strip(&tx(x)).is_empty() {
                        np_ += 1;
                    }
                } else if matches!(&*xt, "table" | "figure" | "multi") {
                    objs.insert(id(x));
                }
            }
            if (np_ >= 3 && !objs.is_empty()) || nh >= 2 {
                big += 1;
            }
        }
        if big < 1.max((mem.len() - 1 + 1) / 2) {
            continue;
        }
        let lv = 6.min(prev.as_ref().map_or(0, |p| lvl(p)) + 1);
        for m in &mem {
            m.set("text", s(&nsp(&tx(m))));
            m.pop("list");
            set(c, m, lv, "s-bigsec");
        }
    }
}
fn face_eq(a: &V, b: &V) -> bool {
    let (sa, sb) = (style(a), style(b));
    size(&sa) != 0.0 && size(&sb) != 0.0 && (size(&sa) - size(&sb)).abs() < 0.3 && bold(&sa) == bold(&sb) && src_in(b, &["style", "bold", "outline"])
}
pub fn rule_encl(c: &mut Ctx, paras: &[V], bullets: bool, circ: bool, bul: bool, samesib: bool, bul2: bool, bul3: bool) {
    let mut anchor: Option<i64> = None;
    let mut anchor_b: Option<V> = None;
    let mut base: Option<i64> = None;
    let mut stack: Vec<String> = vec![];
    let mut lastbr: i64 = 99;
    let mut pend: Vec<V> = vec![];
    let mut seenshp: std::collections::HashSet<String> = std::collections::HashSet::new();
    let mut lastbul: Option<i64> = None;
    for b in paras {
        if !is_head(b) {
            continue;
        }
        let mut sr: String = src(b).map(|x| x.to_string()).unwrap_or_else(|| "\u{0}None".to_string());
        if !pend.is_empty() && !(sr == "circ" && lvl(b) >= lastbr) {
            let nb = sr == "bracket" || sr == "box" || ((sr == "style" || sr == "bold") && st(5).is_match(&tx(b)));
            if !(nb && pend.len() >= 2) {
                anchor = Some(lvl(pend.last().unwrap()));
                base = None;
                stack.clear();
            }
            pend.clear();
        }
        if (sr == "style" || sr == "bold") && st(5).is_match(&tx(b)) {
            sr = "bracket".to_string();
        }
        if sr == "bracket" || sr == "box" {
            if anchor.is_none() && base.is_none() {
                continue;
            }
            if samesib && sr == "box" && anchor_b.is_some() && base.is_none() && stack.is_empty() && face_eq(b, anchor_b.as_ref().unwrap()) {
                set(c, b, lvl(anchor_b.as_ref().unwrap()), "s-odtsamesib");
                anchor = Some(lvl(b));
                anchor_b = Some(b.clone());
                continue;
            }
            let t = lstrip_s(&tx(b)).to_string();
            let first = t.chars().next();
            let kind = match first {
                None => panic!("IndexError t[0]"),
                Some(f) if "<〈[【《≪".contains(f) => format!("br{}", f),
                _ => "box".to_string(),
            };
            let t1: String = t.chars().skip(1).collect();
            let shp = ht(51).sub("N", ht(29).split_first(strip(&t1)));
            let par = shp.contains('N') && seenshp.contains(&shp);
            if shp.contains('N') {
                seenshp.insert(shp.clone());
            }
            if bul3 && lastbul.is_some() && kind != "box" && !par && !ht(52).is_match(&t) {
                set(c, b, 6.min(lastbul.unwrap() + 1), "s-encl");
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
            let lv = 6.min(base.unwrap_or_else(|| anchor.unwrap()) + 1 + d);
            set(c, b, lv, "s-encl");
            lastbr = lv;
        } else if circ && sr == "circ" && !stack.is_empty() && lvl(b) >= lastbr {
            pend.push(b.clone());
            continue;
        } else if bul && sr == "bullet" && !stack.is_empty() && base.is_none() && lvl(b) >= lastbr {
            if (bullets || bul2) && anchor.is_some() {
                set(c, b, 6.min(anchor.unwrap() + 1 + stack.len() as i64), "s-encl");
                lastbul = Some(lvl(b));
            }
            continue;
        } else if sr == "bullet" {
            let mut big = false;
            if bullets && anchor.is_some() && anchor_b.is_some() {
                let (sb_, sa_) = (size(&style(b)), size(&style(anchor_b.as_ref().unwrap())));
                let fm = c.fmt_global.clone();
                big = matches!(fm.as_deref(), Some("hwp") | Some("hwpx")) && c.h0("hwpbulbig") && sb_ != 0.0 && sa_ != 0.0 && sb_ >= 1.15 * sa_;
            }
            if bullets && anchor.is_some() && !big {
                set(c, b, 6.min(anchor.unwrap() + 1), "s-encl");
            }
            base = Some(lvl(b));
            stack.clear();
            lastbul = None;
        } else {
            anchor = Some(lvl(b));
            anchor_b = Some(b.clone());
            base = None;
            stack.clear();
            lastbul = None;
        }
    }
}
fn lstrip_s(t: &str) -> &str {
    crate::util::lstrip(t)
}

pub fn rule_capstier(c: &mut Ctx, heads: &[V], cfg: &Cfg) {
    if cfg.slides() || cfg.non_flow() || heads.len() < 4 {
        return;
    }
    let face = |b: &V| -> (i64, i64, bool) {
        let st_ = style(b);
        (lvl(b), r1(size(&st_)), bold(&st_))
    };
    let mut groups: Vec<((i64, i64, bool), Vec<usize>)> = vec![];
    for (i, b) in heads.iter().enumerate() {
        let f = face(b);
        if let Some(g) = groups.iter_mut().find(|g| g.0 == f) {
            g.1.push(i);
        } else {
            groups.push((f, vec![i]));
        }
    }
    for (fc, idx) in groups {
        if idx.len() < 4 || fc.0 < 1 {
            continue;
        }
        let caps: Vec<Option<bool>> = idx.iter().map(|&i| is_caps(&tx(&heads[i]))).collect();
        if caps.iter().any(|x| x.is_none()) {
            continue;
        }
        let caps: Vec<bool> = caps.into_iter().map(|x| x.unwrap()).collect();
        if !caps[0] || caps.iter().filter(|&&x| x).count() < 2 || caps.iter().filter(|&&x| !x).count() < 2 {
            continue;
        }
        let trans = caps.windows(2).filter(|w| w[0] && !w[1]).count();
        if trans < 2 {
            continue;
        }
        let l = fc.0;
        if idx.iter().any(|&i| tr(&heads[i], "outline")) {
            continue;
        }
        let mut mv: std::collections::BTreeSet<usize> = std::collections::BTreeSet::new();
        for (&i, &cp) in idx.iter().zip(caps.iter()) {
            if cp {
                continue;
            }
            mv.insert(i);
            for j in i + 1..heads.len() {
                if lvl(&heads[j]) <= l {
                    break;
                }
                mv.insert(j);
            }
        }
        for j in mv {
            set(c, &heads[j], 6.min(lvl(&heads[j]) + 1), "s-capstier");
        }
    }
}

pub fn rule_tocleaf(c: &mut Ctx, heads: &[V]) {
    for k in 0..heads.len() {
        let h = &heads[k];
        if !ht(53).is_match(strip(&tx(h))) || !tr(h, "level") {
            continue;
        }
        let rest = &heads[k + 1..];
        if rest.is_empty() || lvl(&rest[0]) <= lvl(h) {
            continue;
        }
        let d = lvl(&rest[0]) - lvl(h);
        for x in rest {
            if lvl(x) <= lvl(h) {
                break;
            }
            x.set("level", vi(lvl(h).max(lvl(x) - d)));
        }
        let t = tx(h);
        c.fire("s-tocleaf", &t);
    }
}

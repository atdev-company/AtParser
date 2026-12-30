// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use super::*;

fn iter_paras(c: &mut Ctx, blocks: &V, top: bool, out: &mut Vec<(V, bool)>) {
    for b in lst(blocks) {
        match &*bt(&b) {
            "p" => out.push((b, top)),
            "box" => iter_paras(c, &getv(&b, "kids"), top, out),
            "table" => {
                let rows = match b.get("rows") {
                    Some(r) => r,
                    None => {
                        let r = (c.lazy_rows.as_mut().expect("rows"))(&b).expect("rows conv");
                        b.set("rows", r.clone());
                        r
                    }
                };
                for row in lst(&rows) {
                    for cell in lst(&row) {
                        iter_paras(c, &getv(&cell, "kids"), false, out);
                    }
                }
            }
            _ => {}
        }
    }
}
fn r05(x: f64) -> i64 {
    (x * 2.0).round_ties_even() as i64
}
fn sz10(st: &V) -> f64 {
    match st.get("size") {
        None => 10.0,
        Some(V::None) => panic!("size None"),
        Some(v) => fnum(&v).unwrap_or_else(|| panic!("size type")),
    }
}
pub fn body_style(c: &mut Ctx, blocks: &V) -> (f64, bool) {
    let mut ps = vec![];
    iter_paras(c, blocks, true, &mut ps);
    let mut cnt: Cnt<(i64, bool)> = Cnt::new();
    let mut cnt_top: Cnt<(i64, bool)> = Cnt::new();
    for (b, top0) in &ps {
        let st = style(b);
        let mut top = *top0;
        if tr(b, "_tabnote") {
            top = false;
        } else if &*role(b) != "paragraph" {
            continue;
        }
        let n = clen(strip(&tx(b))) as i64;
        let key = (r05(sz10(&st)), bold(&st));
        cnt.add(key, n);
        if top {
            cnt_top.add(key, n);
        }
    }
    let tt = cnt_top.total();
    if tt >= 300 && tt as f64 >= 0.25 * cnt.total() as f64 && cnt.len() > 0 && cnt_top.most_common1().unwrap().0 .0 != cnt.most_common1().unwrap().0 .0 {
        cnt = cnt_top;
    }
    if cnt.len() == 0 {
        return (10.0, false);
    }
    let ((szk, bd), _) = cnt.most_common1().unwrap();
    let sz = szk as f64 / 2.0;
    if bd && c.h0("bodysent") {
        let mut sent: Cnt<(i64, bool)> = Cnt::new();
        for (b, _) in &ps {
            if &*role(b) != "paragraph" {
                continue;
            }
            let t = tx(b);
            let t = strip(&t);
            if !t.is_empty() && st(1).is_search(t) {
                let st_ = style(b);
                sent.add((r05(sz10(&st_)), bold(&st_)), clen(t) as i64);
            }
        }
        if sent.len() > 0 {
            let ((s2, b2), _) = sent.most_common1().unwrap();
            if !b2 {
                return (s2 as f64 / 2.0, b2);
            }
        }
    }
    (sz, bd)
}

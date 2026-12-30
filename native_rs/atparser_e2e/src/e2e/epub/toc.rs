// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use super::dom as x;
use super::tocnest2;
use crate::e2e::web::dom as w;
use crate::util::R;

pub fn transform(d: &mut w::Dom, root: w::Id, body: w::Id, css: &str) -> R<bool> {
    let mut t = x::Dom::new();
    let mut ids: Vec<w::Id> = vec![];
    let mut xb = x::NIL;
    let mut stack: Vec<(w::Id, x::Id)> = vec![(root, x::NIL)];
    while let Some((e, par)) = stack.pop() {
        let el = d.is_el(e);
        let k = t.alloc(if el { x::Kind::Elem } else { x::Kind::Comment }, d.tag_str(e).to_string());
        ids.push(e);
        let n = &d.n[e as usize];
        let c = &mut t.n[k as usize];
        c.attrs = n.attrs.clone();
        c.text = if n.text.is_empty() { None } else { Some(n.text.clone()) };
        c.tail = if n.tail.is_empty() { None } else { Some(n.tail.clone()) };
        if par == x::NIL {
            t.root = k;
        } else {
            t.append(par, k);
        }
        if e == body {
            xb = k;
        }
        let kids: Vec<w::Id> = d.kids(e).collect();
        for c in kids.into_iter().rev() {
            stack.push((c, k));
        }
    }
    tocnest2::CHANGED.with(|c| c.set(false));
    let done = matches!(tocnest2::transform(&mut t, xb, css)?, tocnest2::Outcome::Done);
    if !tocnest2::CHANGED.with(|c| c.get()) {
        return Ok(done);
    }
    let mut stack = vec![t.root];
    while let Some(k) = stack.pop() {
        if (k as usize) >= ids.len() {
            ids.resize(k as usize + 1, w::NONE);
        }
        if ids[k as usize] == w::NONE {
            let n = d.new_el(0, vec![]);
            ids[k as usize] = n;
        }
        stack.extend(t.children(k));
    }
    let mut stack = vec![t.root];
    while let Some(k) = stack.pop() {
        let e = ids[k as usize];
        let n = &t.n[k as usize];
        let tg = if n.kind == x::Kind::Elem { d.tag_id(&n.tag) } else { w::COMMENT };
        let kids: Vec<w::Id> = t.children(k).map(|c| ids[c as usize]).collect();
        let m = &mut d.n[e as usize];
        m.tag = tg;
        m.attrs = n.attrs.clone();
        m.text = n.text.clone().unwrap_or_default();
        m.tail = n.tail.clone().unwrap_or_default();
        m.first = kids.first().copied().unwrap_or(w::NONE);
        m.last = kids.last().copied().unwrap_or(w::NONE);
        for (i, &c) in kids.iter().enumerate() {
            let m = &mut d.n[c as usize];
            m.par = e;
            m.prev = if i > 0 { kids[i - 1] } else { w::NONE };
            m.next = kids.get(i + 1).copied().unwrap_or(w::NONE);
        }
        stack.extend(t.children(k));
    }
    Ok(done)
}

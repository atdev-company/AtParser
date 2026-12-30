// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use crate::e2e_ppt::px::{clen, Rx};
use crate::tir::api::node;
use crate::tir::ir::{vstr, Ir, LId, NId, Val};
use crate::tir::sym::sym;
use crate::util::{strip, Bail, R};
use crate::val::V;

const MANY: usize = 3;
const SHORT: usize = 60;

fn family(text: &str) -> R<bool> {
    let t = if text.contains("[^") {
        let c: Vec<char> = text.chars().collect();
        let rx = Rx(r"\[\^e?\d+\]", 0);
        let (mut o, mut pos) = (String::new(), 0);
        while pos < c.len() {
            match rx.ex(&c, pos, crate::structure::re::Mode::Search)? {
                Some(m) => {
                    o.extend(&c[pos..m[0] as usize]);
                    pos = m[1] as usize;
                }
                None => break,
            }
        }
        o.extend(&c[pos.min(c.len())..]);
        o
    } else {
        text.to_string()
    };
    let t = strip(&t);
    if Rx("\\W{0,2}(?:(?:annex|appendix|schedule|attachment|enclosure)(?:\\s+(?:\\d+|[A-Z]|[ivx]+)\\b|\\s*[:\u{2013}\u{2014}-]|$)|(?:\u{bd99}\\s?\u{c784}|\u{bcc4}\\s?\u{cca8}|\u{cc38}\\s?\u{ace0}|\u{cca8}\\s?\u{bd80}|\u{bd80}\\s?\u{b85d})(?=[\\s\\d\\]>\u{3011}:.)]|$))", 2).is_match(t)? {
        return Ok(true);
    }
    let dec = Rx("\\[?(\\d{1,3})((?:\\.0?\\d{1,3})*)\\.?\\s*[)\\]]?(?:\\s|$|[-\u{2013}]\\s)", 0).is_match(&format!("{} ", t))?;
    if dec && !Rx(r"(?:19|20)\d\d\b", 0).is_match(t)? && !Rx("\\d+\\s*(?:st|nd|rd|th|%|\u{c77c}|\u{c6d4}|\u{b144})", 0).is_match(t)? {
        return Ok(true);
    }
    if Rx(r"(part|section|chapter|volume|module|unit|step|stage|phase|tool|question|table|figure)\s+(?:\d+|[A-Z]|[ivx]+)\b", 2).is_match(t)? {
        return Ok(true);
    }
    for p in [
        "\\((?:\\d{1,2}|[a-z]|[ivx]+|[\u{ac00}-\u{d558}])\\)",
        "(?:\\d{1,2}|[a-z]|[\u{ac00}-\u{d558}])\\)\\s",
        "[IVX]{1,5}\\.\\s|[\u{2160}-\u{216b}]",
        "[A-Z]\\.\\s",
        "(?:[a-z]|[ivx]{2,5})\\.\\s",
        "[\u{ac00}\u{b098}\u{b2e4}\u{b77c}\u{b9c8}\u{bc14}\u{c0ac}\u{c544}\u{c790}\u{cc28}\u{ce74}\u{d0c0}\u{d30c}\u{d558}]\\.\\s",
        "[\u{2460}-\u{2473}\u{2776}-\u{277f}\u{2780}-\u{2793}\u{f02b1}-\u{f02c4}]",
        "\\s*([\u{25a1}\u{25a0}\u{25c7}\u{25c6}\u{25cb}\u{25cf}\u{25ce}\u{25aa}\u{25ab}\u{2610}\u{2751}\u{274d}\u{25b6}\u{25b7}\u{3141}\u{3147}\u{2022}\u{2756}\u{25a3}<\u{3008}\u{300a}\\[\u{3010}\u{2329}])",
    ] {
        if Rx(p, 0).is_match(t)? {
            return Ok(true);
        }
    }
    Ok(false)
}
fn form(labels: &[Option<String>]) -> R<bool> {
    let mut n = 0;
    for t in labels.iter().flatten() {
        n += family(t)? as usize;
    }
    Ok(2 <= n && n as f64 <= labels.len() as f64 / 2.0)
}

fn gstr<'a>(ir: &'a Ir, n: NId, k: &str) -> &'a str {
    match ir.get(n, sym(k)) {
        Some(Val::Str(s)) => s,
        _ => "",
    }
}
fn kids_list(ir: &Ir, n: NId, k: &str) -> Option<LId> {
    match ir.get(n, sym(k)) {
        Some(Val::List(l)) => Some(*l),
        _ => None,
    }
}
fn cells(ir: &Ir, n: NId) -> R<Vec<LId>> {
    let mut out = vec![];
    if let Some(rows) = kids_list(ir, n, "rows") {
        for row in ir.list(rows) {
            let Val::List(r) = row else { return Err(Bail("drawlabels: row".into())) };
            for c in ir.list(*r) {
                if let Some(k) = kids_list(ir, node(c)?, "kids") {
                    out.push(k);
                }
            }
        }
    }
    Ok(out)
}
struct Run {
    at: usize,
    to: usize,
    label: Option<NId>,
}
fn label(ir: &Ir, kids: &[Val]) -> R<Option<NId>> {
    let mut left = vec![];
    for k in kids {
        let n = node(k)?;
        if gstr(ir, n, "t") != "p" || !strip(gstr(ir, n, "text")).is_empty() {
            left.push(n);
        }
    }
    if left.len() == 1 && gstr(ir, left[0], "t") == "p" {
        let t = strip(gstr(ir, left[0], "text"));
        if clen(t) <= SHORT && !t.contains('\n') {
            return Ok(Some(left[0]));
        }
    }
    Ok(None)
}
fn rows(ir: &Ir, l: LId, out: &mut Vec<(LId, Vec<Run>)>) -> R<()> {
    let blocks = ir.list(l);
    let n = blocks.len();
    let mut run: Vec<Run> = vec![];
    let mut i = 0;
    while i <= n {
        let b = if i < n { Some(node(&blocks[i])?) } else { None };
        let mut j = i + 1;
        let mut kids: Option<Vec<Val>> = None;
        if let Some(b) = b {
            let shp = ir.get(b, sym("shp")).filter(|v| ir.truthy(v));
            let t = gstr(ir, b, "t");
            if let Some(shp) = shp {
                while j < n && ir.get(node(&blocks[j])?, sym("shp")).is_some_and(|v| ir.eq(v, shp)) {
                    j += 1;
                }
                kids = Some(blocks[i..j].to_vec());
            } else if t == "box" {
                let k = kids_list(ir, b, "kids");
                if !ir.gtruthy(b, sym("from")) {
                    kids = Some(k.map(|k| ir.list(k).clone()).unwrap_or_default());
                }
                if let Some(k) = k {
                    rows(ir, k, out)?;
                }
            } else if t == "table" {
                for k in cells(ir, b)? {
                    rows(ir, k, out)?;
                }
            }
        }
        if let Some(k) = kids {
            run.push(Run { at: i, to: j, label: label(ir, &k)? });
        } else if i == n || b.is_none_or(|b| gstr(ir, b, "t") != "p" || !strip(gstr(ir, b, "text")).is_empty()) {
            if run.len() >= MANY {
                out.push((l, std::mem::take(&mut run)));
            }
            run.clear();
        }
        i = j;
    }
    Ok(())
}
fn set_list(ir: &mut Ir, l: LId, v: Vec<Val>) {
    ir.touch_list(l);
    ir.lists[l as usize].v = v;
}
fn place(ir: &Ir, b: &Val) -> R<Option<(Val, [f64; 4])>> {
    Ok(match ir.get(node(b)?, sym("at")) {
        Some(Val::Tuple(t)) if t.len() == 5 => {
            let mut p = [0.0; 4];
            for k in 0..4 {
                p[k] = match t[k + 1] {
                    Val::Int(i) => i as f64,
                    Val::Float(f) => f,
                    _ => return Err(Bail("drawlabels: at".into())),
                };
            }
            Some((t[0].clone(), p))
        }
        Some(v) if ir.truthy(v) => return Err(Bail("drawlabels: at".into())),
        _ => None,
    })
}
fn page_order(at: &[[f64; 4]]) -> Vec<usize> {
    let mut new: Vec<usize> = (0..at.len()).collect();
    let mut top = Some(0);
    for k in 1..at.len() {
        if at[k][1] < at[top.unwrap()][1] {
            top = Some(k);
        }
    }
    let t = top.unwrap();
    if new.iter().any(|&k| k != t && at[k][1] < at[t][1] + 0.8 * at[t][3]) {
        top = None;
    } else {
        new.retain(|&k| k != t);
    }
    let mut turn = 0i64;
    for (n, &i) in new.iter().enumerate() {
        let [x, y, w, h] = at[i];
        for &k in &new[n + 1..] {
            let [ax, ay, aw, ah] = at[k];
            let row = (y + h).min(ay + ah) - y.max(ay) > 0.5 * h.min(ah);
            let d = if row { ax + aw / 2.0 - x - w / 2.0 } else { ay + ah / 2.0 - y - h / 2.0 };
            turn += (d > 0.0) as i64 - (d < 0.0) as i64;
        }
    }
    if turn < 0 {
        new.reverse();
    }
    top.into_iter().chain(new).collect()
}
pub fn order(ir: &mut Ir, blocks: LId) -> R<()> {
    let mut found = vec![];
    rows(ir, blocks, &mut found)?;
    for (l, run) in found {
        let bl = ir.list(l).clone();
        let mut a = 0;
        while a < run.len() {
            let at = place(ir, &bl[run[a].at])?;
            let mut z = a + 1;
            if let Some((from, _)) = &at {
                while z < run.len() && place(ir, &bl[run[z].at])?.is_some_and(|p| ir.eq(&p.0, from)) && run[z].at == run[z - 1].to {
                    z += 1;
                }
            }
            if at.is_some() && z - a >= MANY {
                let mut places = vec![];
                for r in &run[a..z] {
                    places.push(place(ir, &bl[r.at])?.ok_or_else(|| Bail("drawlabels: at".into()))?.1);
                }
                let new = page_order(&places);
                if new.iter().enumerate().any(|(i, &k)| i != k) {
                    let mut moved = vec![];
                    for &k in &new {
                        moved.extend_from_slice(&bl[run[a + k].at..run[a + k].to]);
                    }
                    let mut now = ir.list(l).clone();
                    now.splice(run[a].at..run[z - 1].to, moved);
                    set_list(ir, l, now);
                }
            }
            a = z;
        }
    }
    Ok(())
}
fn texts(ir: &Ir, l: LId) -> R<Option<NId>> {
    for b in ir.list(l) {
        let n = node(b)?;
        if gstr(ir, n, "t") == "p" && !strip(gstr(ir, n, "text")).is_empty() {
            return Ok(Some(n));
        }
        if let Some(k) = kids_list(ir, n, "kids") {
            if let Some(f) = texts(ir, k)? {
                return Ok(Some(f));
            }
        }
        for k in cells(ir, n)? {
            if let Some(f) = texts(ir, k)? {
                return Ok(Some(f));
            }
        }
    }
    Ok(None)
}
#[derive(Default)]
pub struct Hidden {
    pub under: Vec<Vec<Val>>,
    pub head: Vec<Val>,
    pub tail: Vec<Val>,
}
pub fn hide(ir: &mut Ir, blocks: LId) -> R<Hidden> {
    let mut kept = Hidden::default();
    let mut rest_blocks = vec![];
    for b in ir.list(blocks).clone() {
        match ir.get(node(&b)?, sym("aside")) {
            Some(Val::Str(a)) if &**a == "head" => kept.head.push(b.clone()),
            Some(Val::Str(a)) if &**a == "tail" => kept.tail.push(b.clone()),
            _ => rest_blocks.push(b.clone()),
        }
    }
    if !kept.head.is_empty() || !kept.tail.is_empty() {
        let mut now = vec![];
        for b in rest_blocks {
            if !ir.gtruthy(node(&b)?, sym("aside")) {
                now.push(b);
            }
        }
        set_list(ir, blocks, now);
    }
    let first = texts(ir, blocks)?;
    let mut found = vec![];
    rows(ir, blocks, &mut found)?;
    let mut put: Vec<(LId, usize, usize)> = vec![];
    for (l, run) in &found {
        let bl = ir.list(*l);
        let mut rest = vec![];
        for r in run.iter().filter(|r| r.label.is_none()) {
            for b in &bl[r.at..r.to] {
                let n = node(b)?;
                if gstr(ir, n, "t") == "box" {
                    for k in kids_list(ir, n, "kids").map(|k| ir.list(k).clone()).unwrap_or_default() {
                        rest.push(node(&k)?);
                    }
                } else {
                    rest.push(n);
                }
            }
        }
        if run.iter().filter(|r| r.label.is_some()).count() >= MANY
            && !form(&run.iter().map(|r| r.label.map(|p| gstr(ir, p, "text").to_string())).collect::<Vec<_>>())?
            && !run.iter().any(|r| r.label.is_some() && r.label == first)
            && !rest.iter().any(|&k| !matches!(gstr(ir, k, "t"), "p" | "figure") || !strip(gstr(ir, k, "text")).is_empty())
        {
            put.push((*l, run[0].at, run.last().unwrap().to));
        }
    }
    for (l, i, j) in put.into_iter().rev() {
        let mut now = ir.list(l).clone();
        if j > now.len() || i >= j {
            return Err(Bail("drawlabels: nested".into()));
        }
        let ix = kept.under.len() as i64;
        kept.under.push(now[i..j].to_vec());
        let under = ir.new_list(now[i..j].to_vec());
        let page = ir.get(node(&now[i])?, sym("page")).cloned().unwrap_or(Val::None);
        let fig = ir.new_node(vec![(sym("t"), vstr("figure")), (sym("kind"), vstr("drawing")), (sym("alt"), vstr("")), (sym("src"), Val::None), (sym("page"), page), (sym("under"), Val::List(under)), (sym("_underix"), Val::Int(ix))]);
        now.splice(i..j, [Val::Node(fig)]);
        set_list(ir, l, now);
    }
    Ok(kept)
}

fn vkids(b: &V) -> Vec<V> {
    b.get("kids").map(|k| k.items()).unwrap_or_default()
}
fn vcells(b: &V) -> Vec<V> {
    let mut out = vec![];
    for row in b.get("rows").map(|r| r.items()).unwrap_or_default() {
        for c in row.items() {
            if let Some(k) = c.get("kids") {
                out.push(k);
            }
        }
    }
    out
}
fn set_roles(blocks: &[V]) {
    for b in blocks {
        if &*b.text("t") == "p" && !strip(&b.text("text")).is_empty() {
            b.setdefault("role", crate::val::s("paragraph"));
        }
        set_roles(&vkids(b));
        for k in vcells(b) {
            set_roles(&k.items());
        }
    }
}
pub fn show(blocks: &V, under: &[Vec<V>], head: &[V], tail: &[V]) -> R<()> {
    let V::List(l) = blocks else { return Err(Bail("drawlabels: blocks".into())) };
    let mut back = std::collections::HashSet::new();
    put_back(blocks, &mut back)?;
    l.borrow_mut().splice(0..0, head.iter().cloned());
    for (ix, u) in under.iter().enumerate().rev() {
        if !back.contains(&(ix as i64)) {
            l.borrow_mut().extend(u.iter().cloned());
        }
    }
    l.borrow_mut().extend(tail.iter().cloned());
    Ok(())
}
fn put_back(blocks: &V, back: &mut std::collections::HashSet<i64>) -> R<()> {
    let V::List(l) = blocks else { return Err(Bail("drawlabels: blocks".into())) };
    let mut i = 0;
    loop {
        let Some(b) = l.borrow().get(i).cloned() else { break };
        if let Some(under) = b.get("under") {
            match b.get("_underix") {
                Some(V::Int(k)) => {
                    back.insert(k);
                }
                _ => return Err(Bail("drawlabels: placeholder".into())),
            }
            let u = under.items();
            l.borrow_mut().splice(i..i + 1, u.iter().cloned());
            set_roles(&u);
            continue;
        }
        if let Some(k) = b.get("kids").filter(|k| k.truthy()) {
            put_back(&k, back)?;
        }
        for k in vcells(&b) {
            if k.truthy() {
                put_back(&k, back)?;
            }
        }
        i += 1;
    }
    Ok(())
}
fn vlabel(kids: &[V]) -> Option<V> {
    let left: Vec<&V> = kids.iter().filter(|k| &*k.text("t") != "p" || !strip(&k.text("text")).is_empty()).collect();
    if left.len() == 1 && &*left[0].text("t") == "p" {
        let t = left[0].text("text");
        let t = strip(&t);
        if clen(t) <= SHORT && !t.contains('\n') {
            return Some(left[0].clone());
        }
    }
    None
}
fn vrows(blocks: &[V], out: &mut Vec<Vec<Option<V>>>) {
    let n = blocks.len();
    let mut run: Vec<Option<V>> = vec![];
    let mut i = 0;
    while i <= n {
        let b = blocks.get(i);
        let mut j = i + 1;
        let mut kids: Option<Vec<V>> = None;
        if let Some(b) = b {
            let shp = b.get("shp").filter(|v| v.truthy());
            let t = b.text("t");
            if let Some(shp) = shp {
                while j < n && blocks[j].get("shp").is_some_and(|v| v.int() == shp.int()) {
                    j += 1;
                }
                kids = Some(blocks[i..j].to_vec());
            } else if &*t == "box" {
                if !b.get("from").is_some_and(|v| v.truthy()) {
                    kids = Some(vkids(b));
                }
                vrows(&vkids(b), out);
            } else if &*t == "table" {
                for k in vcells(b) {
                    vrows(&k.items(), out);
                }
            }
        }
        if let Some(k) = kids {
            run.push(vlabel(&k));
        } else if i == n || b.is_none_or(|b| &*b.text("t") != "p" || !strip(&b.text("text")).is_empty()) {
            if run.len() >= MANY {
                out.push(std::mem::take(&mut run));
            }
            run.clear();
        }
        i = j;
    }
}
fn first_head(blocks: &[V]) -> Option<V> {
    for b in blocks {
        if &*b.text("t") == "p" && &*b.text("role") == "heading" {
            return Some(b.clone());
        }
        if let Some(f) = first_head(&vkids(b)) {
            return Some(f);
        }
    }
    None
}
pub fn labels(blocks: &V) -> R<()> {
    let items = blocks.items();
    let mut runs = vec![];
    vrows(&items, &mut runs);
    let mut rows: Vec<Vec<V>> = vec![];
    for run in runs {
        let texts: Vec<Option<String>> = run.iter().map(|p| p.as_ref().map(|p| p.text("text").to_string())).collect();
        let have = run.iter().filter(|p| p.is_some()).count();
        if !form(&texts)? && have as f64 >= (MANY as f64).max(0.75 * run.len() as f64) {
            rows.push(run.into_iter().flatten().collect());
        }
    }
    if rows.is_empty() {
        return Ok(());
    }
    let first = first_head(&items);
    for row in rows {
        for p in row {
            if &*p.text("role") == "heading" && !first.as_ref().is_some_and(|f| f.ptr_eq(&p)) {
                p.set("role", crate::val::s("paragraph"));
                p.pop("level");
            }
        }
    }
    Ok(())
}

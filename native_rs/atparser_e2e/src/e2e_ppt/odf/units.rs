// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use super::super::px::*;
use crate::pptx::core::{order_opt, Item, XyOpt};
use crate::util::*;
use crate::val::*;
use std::collections::HashMap;

pub type Bx = [f64; 4];

pub struct BoxInfo {
    pub _keep: V,
    pub full: Bx,
    pub texth: Bx,
    pub drawn: Option<std::rc::Rc<Vec<(Bx, Vec<i64>)>>>,
}
#[derive(Default)]
pub struct Units {
    pub path: HashMap<usize, (V, Vec<i64>)>,
    pub boxes: HashMap<usize, BoxInfo>,
    pub w: f64,
    pub h: f64,
    pub cardcols: bool,
}

pub fn seen_box(bb: Bx, kind: &str, bl: &[V], drawn: bool, anchor: Option<&str>) -> R<(Bx, Bx)> {
    let sized = |b: &V| -> bool { gn(&sty(b), "size") != 0.0 };
    if kind != "text" || drawn || bl.iter().any(|b| !is_p(b) || !sized(b)) {
        return Ok((bb, bb));
    }
    let [mut x, mut y, mut w, mut h] = [bb[0] / 12700.0, bb[1] / 12700.0, bb[2] / 12700.0, bb[3] / 12700.0];
    let (mut lines, mut high) = (0.0f64, 7.2f64);
    let mut al: Vec<String> = vec![];
    for b in bl {
        let sz = gn(&sty(b), "size");
        let li = b.get("list").filter(|l| l.truthy());
        let indent = li.as_ref().map_or(0.0, |l| 18.0 * (1.0 + gn(l, "level")));
        let room = f64::max(w - 14.4 - indent, sz);
        for t in b.text("text").split('\n') {
            let n = crate::pptx::rx::gw(t, sz) * 1.05;
            lines = lines.max(n);
            high += sz * 1.2 * f64::max(1.0, (n / room).ceil());
        }
        high += 0.3 * sz;
        let a = if li.is_some() {
            "LIST".to_string()
        } else {
            let a = b.get("pinfo").map(|p| p.text("align").to_string()).unwrap_or_default();
            let a = if a.is_empty() { "START".to_string() } else { a };
            a.to_uppercase()
        };
        if !al.contains(&a) {
            al.push(a);
        }
    }
    if al.len() == 1 && al[0] != "LIST" && lines + 14.4 < w {
        let a = al.pop().unwrap();
        x = if a == "CENTER" {
            x + (w - lines - 14.4) / 2.0
        } else if a == "END" || a == "RIGHT" {
            x + w - lines - 14.4
        } else {
            x
        };
        w = lines + 14.4;
    }
    let full = [x * 12700.0, y * 12700.0, w * 12700.0, h * 12700.0];
    if let Some(anchor) = anchor.filter(|a| !a.is_empty()) {
        if high < 0.75 * h {
            y = if anchor == "middle" { y + (h - high) / 2.0 } else if anchor == "bottom" { y + h - high } else { y };
            h = high;
        }
    }
    Ok((full, [x * 12700.0, y * 12700.0, w * 12700.0, h * 12700.0]))
}

fn line_h(it: &Item) -> f64 {
    let s = it.bl.items().iter().find(|b| &*b.text("t") == "p").map(|b| gn(&sty(b), "size")).filter(|s| *s != 0.0).unwrap_or(18.0);
    s * 1.2 * 12700.0
}
fn cover(a: Bx, b: Bx) -> f64 {
    let [ax, ay, aw, ah] = a;
    let [bx, by, bw, bh] = b;
    if ax + aw <= bx || bx + bw <= ax || ay + ah <= by || by + bh <= ay || bw * bh <= 0.0 {
        return 0.0;
    }
    (f64::min(ax + aw, bx + bw) - f64::max(ax, bx)) * (f64::min(ay + ah, by + bh) - f64::max(ay, by)) / (bw * bh)
}
fn touch(a: Bx, a1: Bx, b: Bx, b1: Bx) -> bool {
    let h = f64::min(a[1] + a[3], b[1] + b[3]) - f64::max(a[1], b[1]);
    0.0 < h && h <= 0.3 * f64::min(a[3], b[3]) && f64::min(a1[1] + a1[3], b1[1] + b1[3]) <= f64::max(a1[1], b1[1])
}
fn around(bbs: &[Bx]) -> Bx {
    let x = bbs.iter().map(|b| b[0]).fold(f64::INFINITY, f64::min);
    let y = bbs.iter().map(|b| b[1]).fold(f64::INFINITY, f64::min);
    [x, y, bbs.iter().map(|b| b[0] + b[2]).fold(f64::NEG_INFINITY, f64::max) - x, bbs.iter().map(|b| b[1] + b[3]).fold(f64::NEG_INFINITY, f64::max) - y]
}

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Text,
    Figure,
    Table,
    Card,
    Unit,
}
#[derive(Clone)]
struct Node {
    kind: Kind,
    bx: Bx,
    frame: Option<Bx>,
    it: Option<usize>,
    kids: Vec<Node>,
}
impl Node {
    fn texts(&self) -> usize {
        if self.kind == Kind::Text {
            1
        } else {
            self.kids.iter().map(|k| k.texts()).sum()
        }
    }
}

impl Units {
    fn seen(&self, it: &Item) -> (Bx, Bx) {
        let bl = it.bl.items();
        let two: Vec<&BoxInfo> = bl.iter().filter_map(|b| self.boxes.get(&vid(b))).collect();
        let bb = it.bb.unwrap_or([0.0; 4]);
        if two.len() < bl.len() || two.is_empty() {
            return (bb, bb);
        }
        (around(&two.iter().map(|t| t.full).collect::<Vec<_>>()), around(&two.iter().map(|t| t.texth).collect::<Vec<_>>()))
    }
    fn paths(&self, it: &Item) -> Vec<i64> {
        it.bl.items().first().and_then(|b| self.path.get(&vid(b))).map(|p| p.1.clone()).unwrap_or_default()
    }
    fn opt(&self) -> XyOpt {
        XyOpt { w: self.w, h: self.h, cardcols: self.cardcols, units: true, headcols: true }
    }

    pub fn order(&self, items: Vec<Item>) -> R<Vec<Item>> {
        let mut on: Option<Option<std::rc::Rc<Vec<(Bx, Vec<i64>)>>>> = None;
        'f: for it in &items {
            for b in it.bl.items() {
                if let Some(i) = self.boxes.get(&vid(&b)) {
                    on = Some(i.drawn.clone());
                    break 'f;
                }
            }
        }
        let on = match on {
            None => std::rc::Rc::new(vec![]),
            Some(Some(x)) => x,
            Some(None) => {
                let mut o: Vec<Item> = items.iter().filter(|i| i.kind == "title").cloned().collect();
                o.extend(items.iter().filter(|i| i.kind != "title").cloned());
                return Ok(o);
            }
        };
        self.unit_order(items, &on)
    }

    fn unit_order(&self, items: Vec<Item>, boxes: &[(Bx, Vec<i64>)]) -> R<Vec<Item>> {
        if items.len() > 400 {
            bail_odp("many items")?;
        }
        let mut titles: Vec<usize> = (0..items.len()).filter(|&i| items[i].kind == "title").collect();
        if titles.len() > 1 && titles.iter().all(|&i| items[i].bb.is_some()) {
            titles.clear();
        }
        let rest: Vec<usize> = (0..items.len()).filter(|i| !titles.contains(i) && items[*i].bb.is_some()).collect();
        let nobox: Vec<usize> = (0..items.len()).filter(|i| !titles.contains(i) && items[*i].bb.is_none()).collect();
        let body: Vec<usize> = if rest.len() > 1 {
            let tree = self.tree(&items, &rest, boxes)?;
            self.arrange(&items, tree, 0)?
        } else {
            rest
        };
        Ok(titles.into_iter().chain(body).chain(nobox).map(|i| items[i].clone()).collect())
    }

    fn tree(&self, items: &[Item], rest: &[usize], boxes: &[(Bx, Vec<i64>)]) -> R<Vec<Node>> {
        let mut root: Vec<Node> = vec![];
        let mut at: Vec<(Vec<i64>, Vec<usize>)> = vec![];
        fn get<'a>(root: &'a mut Vec<Node>, ix: &[usize]) -> &'a mut Vec<Node> {
            let mut v = root;
            for &i in ix {
                v = &mut v[i].kids;
            }
            v
        }
        fn place(root: &mut Vec<Node>, at: &mut Vec<(Vec<i64>, Vec<usize>)>, path: &[i64], n: Node) {
            let mut ix: Vec<usize> = vec![];
            for d in 1..=path.len() {
                match at.iter().find(|e| e.0 == path[..d]) {
                    Some(e) => ix = e.1.clone(),
                    None => {
                        let v = get(root, &ix);
                        v.push(Node { kind: Kind::Unit, bx: [0.0; 4], frame: None, it: None, kids: vec![] });
                        let k = v.len() - 1;
                        ix.push(k);
                        at.push((path[..d].to_vec(), ix.clone()));
                    }
                }
            }
            get(root, &ix).push(n);
        }
        let full: Vec<(Bx, Bx)> = rest.iter().map(|&i| self.seen(&items[i])).collect();
        for (k, &i) in rest.iter().enumerate() {
            let it = &items[i];
            let mut bx = full[k].0;
            if full[k].1 != bx && full.iter().enumerate().any(|(j, (b, t))| j != k && cover(*b, bx) < 0.95 && (f64::max(cover(bx, *b), cover(*b, bx)) > 0.1 || touch(bx, full[k].1, *b, *t))) {
                bx = full[k].1;
            }
            let kind = match it.kind {
                "title" | "text" => Kind::Text,
                "figure" => Kind::Figure,
                "table" => Kind::Table,
                _ => bail_odp("unit kind")?,
            };
            for (j, (b, _)) in full.iter().enumerate() {
                let v = bx[1] + bx[3] - b[1];
                let jk = items[rest[j]].kind;
                if j != k && kind == Kind::Text && matches!(jk, "text" | "title") && full[k].0[2] < 0.98 * it.bb.unwrap()[2] && b[2] < 0.98 * items[rest[j]].bb.unwrap()[2] && bx[1] < b[1] && 0.0 < v && v <= 0.15 * f64::min(bx[3], b[3]) {
                    bx = [bx[0], bx[1], bx[2], bx[3] - v];
                }
            }
            place(&mut root, &mut at, &self.paths(it), Node { kind, bx, frame: if kind == Kind::Text { it.bb } else { None }, it: Some(i), kids: vec![] });
        }
        for (bb, path) in boxes {
            place(&mut root, &mut at, path, Node { kind: Kind::Card, bx: *bb, frame: Some(*bb), it: None, kids: vec![] });
        }
        fn close(nodes: Vec<Node>) -> Vec<Node> {
            let mut out = vec![];
            for mut n in nodes {
                if n.kind == Kind::Unit {
                    n.kids = close(std::mem::take(&mut n.kids));
                    if n.kids.is_empty() {
                        continue;
                    }
                    if n.kids.len() == 1 {
                        n = n.kids.pop().unwrap();
                    } else {
                        n.bx = around(&n.kids.iter().map(|k| k.bx).collect::<Vec<_>>());
                    }
                }
                out.push(n);
            }
            out
        }
        Ok(close(root))
    }

    fn settle(mut nodes: Vec<Node>) -> Vec<Node> {
        for _ in 0..40 {
            let mut hit: Option<(usize, usize, bool)> = None;
            'f: for u in 0..nodes.len() {
                if nodes[u].kind != Kind::Unit {
                    continue;
                }
                for v in 0..nodes.len() {
                    let (a, b) = (&nodes[u], &nodes[v]);
                    if u == v || b.kind == Kind::Card || b.texts() == 0 {
                        continue;
                    }
                    let (inside, arnd) = (cover(a.bx, b.bx), cover(b.bx, a.bx));
                    if f64::max(inside, arnd) <= (if b.kind == Kind::Unit { 0.3 } else { 0.1 }) || arnd >= 0.95 {
                        continue;
                    }
                    hit = Some((u, v, inside >= 0.5 && b.bx[2] * b.bx[3] < a.bx[2] * a.bx[3]));
                    break 'f;
                }
            }
            match hit {
                None => return nodes,
                Some((u, v, true)) => {
                    let n = nodes.remove(v);
                    let u = if v < u { u - 1 } else { u };
                    let bx = around(&[nodes[u].bx, n.bx]);
                    nodes[u].kids.push(n);
                    nodes[u].bx = bx;
                }
                Some((u, _, false)) => {
                    let n = nodes.remove(u);
                    for (k, c) in n.kids.into_iter().enumerate() {
                        nodes.insert(u + k, c);
                    }
                }
            }
        }
        nodes
    }

    fn arrange(&self, items: &[Item], nodes: Vec<Node>, depth: u32) -> R<Vec<usize>> {
        if depth > 40 {
            bail_odp("unit depth")?;
        }
        let nodes = Self::settle(nodes);
        if nodes.len() == 1 {
            let n = nodes.into_iter().next().unwrap();
            return match n.it {
                Some(i) => Ok(vec![i]),
                None => self.arrange(items, n.kids, depth + 1),
            };
        }
        let n = nodes.len();
        let mut hold = vec![false; n];
        for q in 0..n {
            let f = match nodes[q].frame {
                Some(f) => f,
                None => continue,
            };
            let ins: Vec<usize> = (0..n).filter(|&p| p != q && nodes[p].kind != Kind::Card && cover(f, nodes[p].bx) >= 0.8 && f[2] * f[3] >= 1.5 * nodes[p].bx[2] * nodes[p].bx[3]).collect();
            if nodes[q].kind == Kind::Text
                || ins.len() >= 2
                    && ins.iter().map(|&p| nodes[p].texts()).sum::<usize>() >= 2
                    && !(0..n).any(|p| nodes[p].kind == Kind::Text && !ins.contains(&p) && cover(nodes[p].bx, f) < 0.95 && cover(f, nodes[p].bx) > 0.15)
            {
                hold[q] = true;
            }
        }
        let mut kids: HashMap<usize, Vec<usize>> = HashMap::new();
        let mut inner = vec![false; n];
        for p in 0..n {
            if nodes[p].kind == Kind::Card && !hold[p] {
                inner[p] = true;
                continue;
            }
            let mut best: Option<usize> = None;
            for q in 0..n {
                if !hold[q] {
                    continue;
                }
                let f = nodes[q].frame.unwrap();
                let pb = nodes[p].bx;
                if q == p || (nodes[p].kind == Kind::Figure && nodes[q].kind == Kind::Text) || f[2] * f[3] < 1.5 * pb[2] * pb[3] || cover(f, pb) < 0.8 {
                    continue;
                }
                if best.map_or(true, |b| {
                    let g = nodes[b].frame.unwrap();
                    f[2] * f[3] < g[2] * g[3]
                }) {
                    best = Some(q);
                }
            }
            if let Some(b) = best {
                kids.entry(b).or_default().push(p);
                inner[p] = true;
            }
        }
        let top: Vec<usize> = (0..n).filter(|&i| !inner[i]).collect();
        self.rank(items, &nodes, &kids, &top, depth)
    }

    fn rank(&self, items: &[Item], nodes: &[Node], kids: &HashMap<usize, Vec<usize>>, ns: &[usize], depth: u32) -> R<Vec<usize>> {
        if depth > 40 {
            bail_odp("unit depth")?;
        }
        let mut srt = ns.to_vec();
        srt.sort_by(|&a, &b| nodes[a].bx[1].partial_cmp(&nodes[b].bx[1]).unwrap_or(std::cmp::Ordering::Equal));
        let mut st: Vec<(Item, Vec<usize>)> = vec![];
        let mut top: Option<(f64, f64)> = None;
        for &k in &srt {
            let node = &nodes[k];
            let mut its: Vec<usize> = match node.it {
                Some(i) => vec![i],
                None if !node.kids.is_empty() => self.arrange(items, node.kids.clone(), depth + 1)?,
                None => vec![],
            };
            if let Some(ks) = kids.get(&k) {
                its.extend(self.rank(items, nodes, kids, ks, depth + 1)?);
            }
            if its.is_empty() {
                continue;
            }
            let mut bb = match kids.get(&k) {
                Some(ks) => around(&std::iter::once(node.bx).chain(ks.iter().map(|&c| nodes[c].bx)).collect::<Vec<_>>()),
                None => node.bx,
            };
            let lh = line_h(&items[its[0]]);
            match top {
                Some((y, h)) if bb[1] - y < 0.5 * f64::min(lh, h) => bb[1] = y,
                _ => top = Some((bb[1], lh)),
            }
            let kind: &'static str = match node.kind {
                Kind::Card | Kind::Unit => "unit",
                Kind::Text => "text",
                Kind::Figure => "figure",
                Kind::Table => "table",
            };
            st.push((Item { bb: Some(bb), kind, bl: items[its[0]].bl.clone() }, its));
        }
        let pseudo: Vec<Item> = st.iter().map(|x| x.0.clone()).collect();
        let ordered = order_opt(pseudo, true, Some(&self.opt()))?;
        let mut out = vec![];
        for t in ordered {
            match st.iter().find(|x| x.0.bl.ptr_eq(&t.bl)) {
                Some(x) => out.extend(x.1.iter().copied()),
                None => bail_odp("unit lost")?,
            }
        }
        Ok(out)
    }
}

fn bail_odp<T>(w: &str) -> R<T> {
    Err(Bail(format!("odp {}", w)))
}

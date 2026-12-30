// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use super::geom::*;
use super::h::*;
use super::pyre;
use super::st::{dec_int, pid};
use super::xg::{gi, line_, numtxt, Edge, Obj};
use super::xm::*;
use super::xt::make_seg;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::hash::{Hash, Hasher};
use std::rc::Rc;

const CAP: &str = "^\\s*[\\[\u{3010}<(]?\\s*(?:table|tab\\.|\u{d45c}|\u{8868}|\u{5225}\u{8868}|\u{9644}\u{8868}|tableau|tabelle|tabla)\\s*\\.?\\s*(?:[A-Z]?\\d|[IVX]+\\b|[\u{4e00}\u{4e8c}\u{4e09}\u{56db}\u{4e94}\u{516d}\u{4e03}\u{516b}\u{4e5d}\u{5341}])";
const ENDS_OPEN: &str = "(?:[-\u{2010}\u{2013}/,&(]|\\b(?:of|the|and|or|for|in|to|by|with|per|a|an|at|on|from|de|la|le|les|des|und|der|die))$";
const BULLETS: &str = "\u{2022}\u{b7}\u{2219}\u{25cf}\u{25cb}\u{25e6}\u{25aa}\u{25ab}\u{25a0}\u{25a1}\u{25c6}\u{25c7}\u{25b6}\u{25b7}\u{2023}\u{2756}\u{27a2}\u{2713}\u{2714}";
const LIST: &str = "^\\s*(?:[\u{2022}\u{b7}\u{2219}\u{25cf}\u{25cb}\u{25e6}\u{25aa}\u{25ab}\u{25a0}\u{25a1}\u{25c6}\u{25c7}\u{25b6}\u{25b7}\u{2023}\u{2756}\u{27a2}\u{2713}\u{2714}\u{203b}]|[-\u{2013}\u{2014}*]\\s+\\S|\\(?\\d{1,2}[.)](?!\\d)|[\u{ac00}-\u{d558}][.)]|[\u{2460}-\u{2473}]|\\(?[a-z][.)]\\s)";
const MARK: &str = "^\\s*(?:[\u{2022}\u{b7}\u{2219}\u{25cf}\u{25cb}\u{25e6}\u{25aa}\u{25ab}\u{25a0}\u{25a1}\u{25c6}\u{25c7}\u{25b6}\u{25b7}\u{2023}\u{2756}\u{27a2}\u{2713}\u{2714}\u{203b}\\-\u{2013}\u{2014}*]|\\(?\\d{1,2}[.)]|\\(?[\u{ac00}-\u{d558}a-zA-Z][.)]|[\u{2460}-\u{2473}]|[^\\w\\s])\\s*$";
const CLAUSE: &str = r"^\s*(?:[A-Z]{0,3}\d{1,3}(?:\.\d{1,3})*\.?|\[[^\]]{1,14}\]|-)\s*$";
const DAY: &str = r"^(?:\d{1,2}\.?\s+[^\W\d]{3,}\.?|[^\W\d]{3,}\.?(?:\s+\d{1,2})?,?|\d{1,2}[./-]\d{1,2}[./-]?)$";
const UNIT: &str = "^\\s*(?:[(\\[<\u{ff08}]|(?:\u{b2e8}\u{c704}|\u{5358}\u{4f4d}|\u{5355}\u{4f4d}|unit|units|in)\\s*[:\u{ff1a} ])";
const SPAN: &str = "^\\d+(?:\\.\\d+)+\\.?\\s?[-\u{2013}]\\s?\\d+(?:\\.\\d+)*\\.?$";
const WRITE: &str = r"^_[_\s]{2,}$";
const DASHES: &str = "-\u{2010}\u{2011}\u{2012}\u{2013}\u{2014}\u{2212}~\u{301c}\u{ff5e}";
const QTY: &str = r"^\D{0,3}\d[\d.,]*\s?[^\s\d]{1,7}$";
const TOC_ROW: &str = "(?:\\s*[.\u{2026}\u{b7}]){5,}\\s*(?:\\d{1,4}|[ivxlc]{1,6})?\\s*$";
const YEAR: &str = "^\\s*(?:19|20)\\d\\d(?:\\s*[/\u{2013}-]\\s*\\d{2,4})?\\s*$";
const EQNUM: &str = r"^\(\s*[A-Z]?\.?\d{1,3}(?:\.\d{1,3})*\s?[a-z]?\s*\)$";

#[derive(Clone)]
pub struct Sg {
    v: V,
    id: usize,
    b: Bb,
    sz: f64,
    t: Rc<str>,
    w: f64,
    ch: Rc<Vec<usize>>,
}
impl Sg {
    pub fn new(v: &V) -> Sg {
        Sg { id: pid(v), b: v.bx("bbox"), sz: v.f("size"), t: v.st("text"), w: v.fo("weight", 400.0), ch: Rc::new(seg_chars(v)), v: v.clone() }
    }
}
#[derive(Clone)]
struct Rw {
    y: f64,
    segs: Vec<Sg>,
    b: Bb,
}
fn mid(b: &Bb) -> f64 {
    (b[1] + b[3]) / 2.0
}
fn cmp(a: f64, b: f64) -> std::cmp::Ordering {
    a.partial_cmp(&b).unwrap()
}
fn ub<'a>(it: impl Iterator<Item = &'a Sg>) -> Bb {
    union_all(&it.map(|s| s.b).collect::<Vec<_>>()).unwrap()
}
fn ubr(z: &[Rw]) -> Bb {
    union_all(&z.iter().map(|r| r.b).collect::<Vec<_>>()).unwrap()
}
fn fmin(it: impl Iterator<Item = f64>) -> f64 {
    it.fold(f64::INFINITY, pmin)
}
fn fmax(it: impl Iterator<Item = f64>) -> f64 {
    it.fold(f64::NEG_INFINITY, pmax)
}
pub fn cap_match(t: &str) -> bool {
    pyre::is_match_i(CAP, t)
}
fn sign(t: &str) -> bool {
    !t.is_empty() && t.chars().all(|c| isspace(c) || "\u{25cb}\u{25cf}\u{25ef}\u{25ce}\u{2713}\u{2714}\u{2717}\u{2718}\u{d7}xX-\u{2013}\u{2014}\u{b7}\u{25b3}\u{25b2}\u{25bd}\u{25bc}\u{25a1}\u{25a0}\u{2610}\u{2611}\u{2612}*\u{2020}\u{2021}/N.A".contains(c))
}
fn figure(t: &str) -> bool {
    let t = strip(t);
    numtxt(t) || clen(t) <= 3 && sign(t)
}
fn ends_open(t: &str) -> bool {
    match last_ch(t) {
        None => return false,
        Some(c) if c.is_ascii() && !c.is_ascii_alphabetic() && !"-/,&(\n".contains(c) || c as u32 >= 0x2e80 => return false,
        _ => {}
    }
    let k = t.char_indices().rev().nth(6).map_or(0, |x| x.0);
    pyre::is_search_i(ENDS_OPEN, &t[k..])
}
fn qty(t: &str) -> bool {
    t.chars().any(isdecimal_c) && pyre::is_match(QTY, t)
}
fn is_toc_row(t: &str) -> bool {
    t.chars().filter(|c| matches!(c, '.' | '\u{2026}' | '\u{b7}')).count() >= 5 && pyre::is_search_i(TOC_ROW, t)
}
fn first_ch(t: &str) -> Option<char> {
    t.chars().next()
}
fn last_ch(t: &str) -> Option<char> {
    t.chars().last()
}
fn low1(t: &str) -> bool {
    first_ch(t).map_or(false, islower_c)
}

fn chunks(cx: &Ctx, s: &Sg, em: f64) -> Vec<(f64, f64)> {
    let mut out = vec![];
    let mut cur: Option<(f64, f64, f64)> = None;
    for &i in s.ch.iter() {
        let c = cx.c(i);
        if !c.solid() {
            continue;
        }
        cur = Some(match cur {
            None => (c.x0, c.x1, c.size),
            Some((a, b, ps)) => {
                if c.x0 - b >= em * pmax(3.0, pmin(ps, c.size)) {
                    out.push((a, b));
                    (c.x0, c.x1, c.size)
                } else {
                    (a, pmax(b, c.x1), c.size)
                }
            }
        });
    }
    match cur {
        None => vec![(s.b[0], s.b[2])],
        Some((a, b, _)) => {
            out.push((a, b));
            out
        }
    }
}
fn words(cx: &Ctx, r: &Rw) -> Vec<(f64, f64, String)> {
    let mut out: Vec<(f64, f64, String)> = vec![];
    for s in &r.segs {
        let mut open = false;
        for &i in s.ch.iter() {
            let c = cx.c(i);
            if !c.solid() {
                continue;
            }
            if open && c.x0 - out.last().unwrap().1 < 0.16 * pmax(3.0, c.size) {
                let l = out.last_mut().unwrap();
                l.1 = pmax(l.1, c.x1);
                l.2.push_str(&c.text);
            } else {
                out.push((c.x0, c.x1, c.text.to_string()));
                open = true;
            }
        }
    }
    out.sort_by(|a, b| a.partial_cmp(b).unwrap());
    out
}
fn in_range(words: &[Vec<(f64, f64, String)>], a: f64, b: f64, sz: f64) -> bool {
    let (mut hit, mut tot) = (0usize, 0usize);
    let dig = |w: &(f64, f64, String)| w.2.chars().any(isdecimal_c) && !w.2.chars().any(isalpha);
    let dash = |w: &(f64, f64, String)| { let mut c = w.2.chars(); matches!((c.next(), c.next()), (Some(x), None) if DASHES.contains(x)) };
    for w in words {
        let l: Vec<&(f64, f64, String)> = w.iter().rev().filter(|q| q.1 <= a + 0.6).take(2).collect();
        let r: Vec<&(f64, f64, String)> = w.iter().filter(|q| q.0 >= b - 0.6).take(2).collect();
        if l.is_empty() || r.is_empty() {
            continue;
        }
        let (p, q) = (l[0], r[0]);
        let (dp, dq) = (dash(p), dash(q));
        if !(dp || dig(p)) || !(dq || dig(q)) {
            continue;
        }
        tot += 1;
        if q.0 - p.1 > 3.0 * sz {
            continue;
        }
        if dig(q) && first_ch(&q.2).map_or(false, isdecimal_c) && (dig(p) && last_ch(&p.2).map_or(false, |c| DASHES.contains(c)) || dp && l.len() == 2 && dig(l[1]) && p.0 - l[1].1 <= sz)
            || dq && dig(p) && r.len() == 2 && dig(r[1]) && r[1].0 - q.1 <= sz
        {
            hit += 1;
        }
    }
    hit >= 2 && hit as f64 >= 0.5 * tot as f64
}
fn join_scripts(segs: Vec<Sg>) -> (Vec<Sg>, HashMap<usize, Vec<usize>>) {
    let mut small: Vec<usize> = (0..segs.len()).filter(|&i| clen(strip(&segs[i].t)) <= 10).collect();
    small.sort_by(|&i, &j| cmp(segs[i].b[1], segs[j].b[1]));
    let mut big: Vec<usize> = (0..segs.len()).collect();
    big.sort_by(|&i, &j| cmp(mid(&segs[i].b), mid(&segs[j].b)));
    let ys: Vec<f64> = big.iter().map(|&i| mid(&segs[i].b)).collect();
    let mut got: HashMap<usize, Vec<usize>> = HashMap::new();
    for &k in &small {
        let p = &segs[k];
        let (b, m) = (&p.b, mid(&p.b));
        let mut best: Option<(f64, usize)> = None;
        for i in ys.partition_point(|y| *y < m - 1.5 * p.sz)..big.len() {
            if ys[i] > m + 1.5 * p.sz {
                break;
            }
            let (s, d) = (&segs[big[i]], (ys[i] - m).abs());
            let gap = b[0] - s.b[2];
            if p.sz <= 0.85 * s.sz && -0.6 <= gap && gap <= 0.25 * s.sz && 0.2 * s.sz <= d && d <= 0.9 * s.sz && b[1] < s.b[3] && b[3] > s.b[1] && best.map_or(true, |x| d < x.0) {
                best = Some((d, big[i]));
            }
        }
        if let Some((_, s)) = best {
            got.entry(s).or_default().push(k);
        }
    }
    let mut parts = HashMap::new();
    if got.is_empty() {
        return (segs, parts);
    }
    let gone: HashSet<usize> = got.values().flatten().copied().collect();
    got.retain(|k, _| !gone.contains(k));
    let gone: HashSet<usize> = got.values().flatten().copied().collect();
    let mut out = vec![];
    for (i, s) in segs.iter().enumerate() {
        if gone.contains(&i) {
            continue;
        }
        let Some(v) = got.get(&i) else {
            out.push(s.clone());
            continue;
        };
        let q: Vec<&Sg> = std::iter::once(s).chain(v.iter().map(|&k| &segs[k])).collect();
        let n = s.v.copy();
        n.setk("text", st(&q.iter().map(|x| strip(&x.t).to_string()).collect::<Vec<_>>().join(if v.len() > 1 { " " } else { "" })));
        n.setk("bbox", bbt([s.b[0], s.b[1], fmax(q.iter().map(|x| x.b[2])), s.b[3]]));
        n.setk("_chars", idx_list(&q.iter().flat_map(|x| x.ch.iter().copied()).collect::<Vec<_>>()));
        let n = Sg::new(&n);
        parts.insert(n.id, q.iter().map(|x| x.id).collect());
        out.push(n);
    }
    (out, parts)
}
pub fn only_labels(rows: &[Vec<String>]) -> bool {
    let blank = rows.iter().filter(|r| !r.is_empty() && r.iter().all(|x| pyre::is_match(WRITE, x))).count();
    blank > 0 && rows.len() - blank < 3
}
fn data(t: &str) -> bool {
    if !t.chars().any(isdecimal_c) {
        return false;
    }
    pyre::is_match("^[\\s\\-\u{2212}\u{2013}+\u{b1}(\\[<>~]*\\d*[.,]?\\d+(?:[.,]\\d+)*(?:[%\u{b1})\\]*\u{2020}\u{2021}][\\d.,%)\\]*]*)?$", t)
        && (t.chars().any(|c| ".,%\u{b1}+".contains(c)) || t.chars().filter(|&c| isdecimal_c(c)).count() >= 3 && !pyre::is_match(r"^(?:19|20)\d\d$", t))
}
fn rows_of_segs(segs: &[Sg]) -> Vec<Rw> {
    let mut ss: Vec<&Sg> = segs.iter().collect();
    ss.sort_by(|a, b| (mid(&a.b), a.b[0]).partial_cmp(&(mid(&b.b), b.b[0])).unwrap());
    let mut out: Vec<Rw> = vec![];
    for s in ss {
        let m = mid(&s.b);
        let same = out.last().map_or(false, |o| m - o.y <= 0.25 * s.sz && !o.segs.iter().any(|q| pmin(q.b[2], s.b[2]) - pmax(q.b[0], s.b[0]) > 1.0));
        if same {
            out.last_mut().unwrap().segs.push(s.clone());
        } else {
            out.push(Rw { y: m, segs: vec![s.clone()], b: s.b });
        }
    }
    for r in out.iter_mut() {
        r.segs.sort_by(|a, b| cmp(a.b[0], b.b[0]));
        r.b = ub(r.segs.iter());
    }
    out
}

fn long(s: &Sg) -> bool {
    if s.b[2] - s.b[0] < 12.0 * s.sz {
        return false;
    }
    let (mut n, mut a) = (0usize, 0usize);
    for c in s.t.chars() {
        if c != ' ' {
            n += 1;
            a += isalpha(c) as usize;
        }
    }
    a as f64 >= 0.6 * n as f64
}
type Cols = Vec<(f64, f64)>;
pub fn page_cols_v(segs: &[V], w: f64, strict: bool) -> Option<Cols> {
    page_cols(&segs.iter().filter(|s| !s.tr("rotated")).map(Sg::new).collect::<Vec<_>>(), segs.len(), w, strict)
}
fn page_cols(segs: &[Sg], nall: usize, pw: f64, strict: bool) -> Option<Cols> {
    let lg: Vec<&Sg> = segs.iter().filter(|s| long(s)).collect();
    if lg.len() < 4 {
        return None;
    }
    let (mut xs, mut xe): (Vec<f64>, Vec<f64>) = (lg.iter().map(|s| s.b[0]).collect(), lg.iter().map(|s| s.b[2]).collect());
    xs.sort_by(|a, b| cmp(*a, *b));
    xe.sort_by(|a, b| cmp(*a, *b));
    let x0 = xs.iter().copied().find(|x| xs.iter().filter(|y| (x - **y).abs() <= 2.0).count() >= 2).unwrap_or(xs[0]);
    let x1 = xe.iter().rev().copied().find(|x| xe.iter().filter(|y| (x - **y).abs() <= 12.0).count() >= 2).unwrap_or(xe[xe.len() - 1]);
    let es = if x1 >= pw - x0 - 0.12 * pw { vec![x1] } else { vec![pw - x0, x1] };
    for e in es {
        let mut best: Option<(usize, Cols)> = None;
        for n in [2usize, 3] {
            let nf = n as f64;
            let mids: Vec<f64> = (1..n).map(|k| x0 + (e - x0) * k as f64 / nf).collect();
            let mut ins: Vec<Vec<&Sg>> = vec![vec![]; n];
            let mut over = 0usize;
            for s in &lg {
                let b = &s.b;
                if mids.iter().any(|m| b[0] < m - 3.0 && b[2] > m + 3.0) {
                    over += 1;
                } else if b[0] >= x0 - 3.0 && b[2] <= e + 14.0 {
                    ins[mids.iter().filter(|m| (b[0] + b[2]) / 2.0 > **m).count()].push(s);
                }
            }
            let tot: usize = ins.iter().map(|v| v.len()).sum();
            if tot < 4 || over as f64 > 0.45 * (tot + over) as f64 {
                continue;
            }
            let cols: Vec<Option<(f64, f64)>> = ins.iter().map(|v| if v.len() >= 3 { Some((fmin(v.iter().map(|s| s.b[0])), fmax(v.iter().map(|s| s.b[2])))) } else { None }).collect();
            let have: Vec<(f64, f64)> = cols.iter().flatten().copied().collect();
            if have.is_empty() {
                continue;
            }
            let w = fmax(have.iter().map(|(a, b)| b - a));
            if w < 0.72 * (e - x0) / nf {
                continue;
            }
            let (mut run, mut nfull, mut strong, mut sound) = (false, 0usize, false, 0);
            for (v, c) in ins.iter().zip(&cols) {
                let Some(c) = c else { continue };
                let mut q: Vec<&&Sg> = v.iter().filter(|s| s.b[2] >= c.1 - 0.25 * w && s.b[0] <= c.0 + 3.0 * s.sz).collect();
                q.sort_by(|a, b| cmp(a.b[1], b.b[1]));
                nfull += q.len();
                let full = q
                    .iter()
                    .filter(|s| s.b[2] >= c.1 - 0.1 * w && (split_ws(&s.t).len() >= 5 || s.t.chars().filter(|&ch| ch as u32 >= 0x3000).count() >= 12) && !is_toc_row(&s.t))
                    .count();
                let (mut k, mut long4) = (1, 1);
                for p in q.windows(2) {
                    let (a, b) = (p[0], p[1]);
                    k = if b.b[1] - a.b[1] <= 1.95 * a.sz && (a.sz - b.sz).abs() < 0.5 { k + 1 } else { 1 };
                    run = run || k >= 4;
                    long4 = std::cmp::max(long4, k);
                }
                sound += (full >= 3) as i32;
                strong = strong || full >= 3 && long4 >= 4;
            }
            if (strict || over as f64 > 0.2 * (tot + over) as f64) && (sound < 2 || !strong) {
                continue;
            }
            if run && have.len() == 1 {
                let v = ins.iter().zip(&cols).find(|(_, c)| c.is_some()).unwrap().0;
                let beside = segs.iter().filter(|s| (s.b[0] > have[0].1 || s.b[2] < have[0].0) && !long(s)).count();
                run = (beside as f64) < 0.5 * v.len() as f64 || v.iter().filter(|s| s.b[2] >= have[0].1 - 0.15 * w).count() as f64 >= pmax(6.0, 0.5 * v.len() as f64);
            }
            if !run && (nfull < 6 || segs.iter().filter(|s| s.b[2] < x0 - 3.0 || s.b[0] > e + 14.0).count() as f64 > 0.05 * nall as f64) {
                continue;
            }
            let g = (e - x0 - nf * w) / (nf - 1.0);
            if best.as_ref().map_or(true, |b| over < b.0) {
                best = Some((
                    over,
                    cols.iter()
                        .enumerate()
                        .map(|(k, c)| match c {
                            Some(c) if c.1 - c.0 >= 0.85 * w => *c,
                            _ => {
                                let k = k as f64;
                                (x0 + k * (w + g), x0 + k * (w + g) + w)
                            }
                        })
                        .collect(),
                ));
            }
        }
        if let Some((_, c)) = best {
            return Some(c);
        }
    }
    None
}
pub fn split_cols(cx: &Ctx, segs: Vec<V>, w: f64) -> Vec<V> {
    let mut hits: Vec<(f64, usize, usize)> = vec![];
    for (i, s) in segs.iter().enumerate() {
        let b = s.bx("bbox");
        if s.tr("rotated") || b[2] - b[0] < 0.3 * w {
            continue;
        }
        let mut prev: Option<usize> = None;
        for (k, c) in seg_chars(s).into_iter().enumerate() {
            let ch = cx.c(c);
            if ch.solid() {
                if let Some(p) = prev {
                    let pc = cx.c(p);
                    if ch.x0 - pc.x1 >= 0.6 * pmax(3.0, pmin(pc.size, ch.size)) && 0.2 * w < ch.x0 && ch.x0 < 0.8 * w {
                        hits.push((ch.x0, i, k));
                    }
                }
                prev = Some(c);
            }
        }
    }
    if hits.len() < 3 {
        return segs;
    }
    let x0s: Vec<f64> = segs.iter().map(|s| s.bx("bbox")[0]).collect();
    let good: Vec<f64> = hits
        .iter()
        .map(|h| h.0)
        .filter(|x| {
            let n = hits.iter().filter(|h| (h.0 - x).abs() <= 1.0).map(|h| h.1).collect::<HashSet<_>>().len();
            n >= 3 && n + x0s.iter().filter(|y| (**y - x).abs() <= 1.0).count() >= 7
        })
        .collect();
    let mut cut: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    for (x, i, k) in &hits {
        if good.iter().any(|y| (x - y).abs() <= 1.0) {
            cut.entry(*i).or_default().push(*k);
        }
    }
    if cut.is_empty() {
        return segs;
    }
    let mut out: Vec<V> = vec![];
    for (i, s) in segs.iter().enumerate() {
        match cut.get(&i) {
            Some(ks) => {
                let ch = seg_chars(s);
                let mut p = vec![0];
                p.extend(ks.iter().copied());
                p.push(ch.len());
                for q in p.windows(2) {
                    if let Some(m) = if q[0] < q[1] { make_seg(cx, &ch[q[0]..q[1]]) } else { None } {
                        out.push(m);
                    }
                }
            }
            None => out.push(s.clone()),
        }
    }
    let lim = 3.0 * segs[0].f("size");
    match page_cols_v(&out, w, true) {
        Some(cols) if good.iter().all(|y| cols[1..].iter().any(|c| (y - c.0).abs() <= lim)) => out,
        _ => segs,
    }
}

fn prose(cx: &Ctx, row: &Rw, x0: f64, x1: f64) -> i32 {
    let (w, mut k) = (x1 - x0, 0);
    for s in &row.segs {
        let b = &s.b;
        if x0 - 3.0 <= b[0] && b[0] <= x0 + 3.5 * s.sz && b[2] >= x1 - 0.25 * w && b[2] - b[0] >= 0.6 * w && b[2] <= x1 + 0.1 * w {
            if row.segs.iter().any(|q| b[2] + 1.2 * s.sz < q.b[0] && q.b[0] < x1) {
                continue;
            }
            let c = chunks(cx, s, 0.9);
            if fmax(c.iter().map(|(p, q)| q - p)) >= 0.6 * w || c.len() >= 5 && long(s) {
                k = std::cmp::max(k, if b[0] <= x0 + 0.7 * s.sz { 2 } else { 1 });
            }
        }
    }
    k
}
fn running(cx: &Ctx, rows: &[Rw], cols: &[(f64, f64)]) -> Vec<bool> {
    let mut out = vec![false; rows.len()];
    for &(x0, x1) in cols {
        let k: Vec<i32> = rows.iter().map(|r| prose(cx, r, x0, x1)).collect();
        let at: Vec<usize> = (0..rows.len()).filter(|&i| rows[i].segs.iter().any(|s| x0 - 3.0 <= s.b[0] && s.b[0] < x1)).collect();
        for (q, &i) in at.iter().enumerate() {
            if k[i] == 2 {
                out[i] = true;
            } else if k[i] == 1 {
                let r = &rows[i];
                let h = 2.2 * (r.b[3] - r.b[1]);
                let s = &r.segs[0];
                let cell = i > 0 && rows[i - 1].segs[1..].iter().any(|q| (q.b[0] - s.b[0]).abs() <= 1.5);
                let near = |p: usize| p < at.len() && k[at[p]] == 2 && (rows[at[p]].b[1] - r.b[1]).abs() <= h;
                out[i] = out[i] || r.segs.len() == 1 && !cell || q > 0 && near(q - 1) || near(q + 1);
            }
        }
    }
    out
}
fn heads(cx: &Ctx, r: &Rw, rest: &[Rw], far: f64) -> bool {
    let mut c: Vec<(f64, f64)> = r.segs.iter().flat_map(|s| chunks(cx, s, 0.5)).collect();
    if c.len() < 3 || r.b[3] + far * (r.b[3] - r.b[1]) < rest[0].b[1] {
        return false;
    }
    let mut all: Vec<(f64, f64)> = rest.iter().flat_map(|q| q.segs.iter()).flat_map(|s| chunks(cx, s, 0.5)).collect();
    all.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let mut iv: Vec<(f64, f64)> = vec![];
    for (a, b) in all {
        match iv.last_mut() {
            Some(l) if a <= l.1 + 1.0 => l.1 = pmax(l.1, b),
            _ => iv.push((a, b)),
        }
    }
    c.sort_by(|a, b| a.partial_cmp(b).unwrap());
    c.len() == iv.len() && c.iter().enumerate().all(|(i, (a, b))| iv.iter().enumerate().all(|(k, (p, q))| (a < q && b > p) == (k == i)))
}
fn edge(cx: &Ctx, mut cur: Vec<Rw>, h: f64) -> Vec<Rw> {
    while cur.len() > 3 {
        let n = cur.len();
        let mut g: Vec<f64> = cur[1..n - 1].windows(2).map(|p| p[1].b[1] - p[0].b[3]).collect();
        g.sort_by(|a, b| cmp(*a, *b));
        let m = if g.is_empty() { 0.0 } else { 1.25 * g[g.len() / 2] + 1.0 };
        if cur[0].b[3] < h / 12.0 && cur[1].b[1] - cur[0].b[3] > m && !heads(cx, &cur[0], &cur[1..], 1.6) {
            cur.remove(0);
        } else if cur[n - 1].b[1] > h * 11.0 / 12.0 && cur[n - 1].b[1] - cur[n - 2].b[3] > m {
            cur.pop();
        } else {
            break;
        }
    }
    cur
}
fn zones(cx: &Ctx, rows: &[Rw], cols: &[(f64, f64)], sz: f64, h: f64) -> Vec<Vec<Rw>> {
    let mut out: Vec<Vec<Rw>> = vec![];
    let mut cur: Vec<Rw> = vec![];
    let mut run = running(cx, rows, cols);
    let two: Vec<bool> = rows
        .iter()
        .map(|r| r.segs.len() == 2 && r.segs.iter().all(long) && cols.iter().any(|&(a, b)| a - 3.0 <= r.segs[0].b[0] && r.segs[0].b[0] <= a + 2.5 * r.segs[0].sz && r.segs[1].b[2] >= b - 0.2 * (b - a)))
        .collect();
    for i in 0..rows.len().saturating_sub(1) {
        if two[i] && two[i + 1] && rows[i].segs.iter().zip(&rows[i + 1].segs).all(|(p, q)| (p.b[0] - q.b[0]).abs() <= 2.5 * p.sz) {
            run[i] = true;
            run[i + 1] = true;
        }
    }
    for i in 0..=rows.len() {
        let r = rows.get(i);
        let (mut stop, mut stop2) = (false, false);
        if let Some(r) = r {
            let s = &r.segs[0];
            let lone = r.segs.len() == 1 && chunks(cx, s, 0.9).len() == 1;
            stop = run[i] || lone && (cap_match(&s.t) || s.sz >= 1.12 * sz);
            if !stop && !cur.is_empty() {
                let mut gaps: Vec<f64> = cur.windows(2).map(|p| p[1].b[1] - p[0].b[3]).collect();
                gaps.sort_by(|a, b| cmp(*a, *b));
                let lim = if gaps.len() >= 2 { 1.7 * gaps[(0.75 * gaps.len() as f64) as usize] } else { 0.0 };
                stop2 = r.b[1] - cur[cur.len() - 1].b[3] > pmax(2.2 * (r.b[3] - r.b[1]), lim);
            }
        }
        if r.is_none() || stop || stop2 {
            let mut head = vec![];
            if stop2 && i + 3 < rows.len() {
                let l = &cur[cur.len() - 1];
                if l.segs.len() >= 2 && !l.segs.iter().any(|s| figure(&s.t)) && heads(cx, l, &rows[i..i + 4], 5.5) {
                    head.push(cur.pop().unwrap());
                }
            }
            let c = edge(cx, std::mem::take(&mut cur), h);
            if c.len() >= 3 {
                out.push(c);
            }
            cur = head;
        }
        if let (Some(r), false) = (r, stop) {
            cur.push(r.clone());
        }
    }
    out
}
fn gaps_of(cx: &Ctx, rows: &[Rw], sz: f64) -> Vec<(f64, f64)> {
    let iv: Vec<Vec<(f64, f64)>> = rows
        .iter()
        .map(|r| {
            let mut v: Vec<(f64, f64)> = r.segs.iter().flat_map(|s| chunks(cx, s, 0.5)).collect();
            v.sort_by(|a, b| a.partial_cmp(b).unwrap());
            v
        })
        .collect();
    let x0 = fmin(iv.iter().flatten().map(|c| c.0));
    let x1 = fmax(iv.iter().flatten().map(|c| c.1));
    let n = iv.len();
    let lone: BTreeSet<usize> = (1..n.saturating_sub(1)).filter(|&i| iv[i].len() == 1 && iv[i][0].0 <= x0 + 3.0 && iv[i - 1].len() >= 2 && iv[i + 1].len() >= 2).collect();
    let mut wd: Option<Vec<Vec<(f64, f64, String)>>> = None;
    let mut out = white(cx, &iv.iter().collect::<Vec<_>>(), x0, x1, sz, rows, &mut wd);
    let mut tries: Vec<BTreeSet<usize>> = vec![];
    if !lone.is_empty() && lone.len() as f64 <= 0.4 * n as f64 {
        tries.push(lone);
    }
    let mut more = vec![];
    for t in std::iter::once(&BTreeSet::new()).chain(tries.iter()) {
        for k in [0usize, 1] {
            if n - t.len() >= 4 {
                let mut u = t.clone();
                u.insert(k);
                more.push(u);
            }
        }
    }
    tries.extend(more);
    for t in &tries {
        let sub: Vec<&Vec<(f64, f64)>> = iv.iter().enumerate().filter(|(i, _)| !t.contains(i)).map(|(_, v)| v).collect();
        let o2 = white(cx, &sub, x0, x1, sz, rows, &mut wd);
        if o2.len() > out.len() {
            out = o2;
        }
    }
    if !out.is_empty() && super::xmain::hcx("pdfrange") {
        let w = wd.get_or_insert_with(|| rows.iter().map(|r| words(cx, r)).collect());
        out.retain(|(a, b)| !in_range(w, *a, *b, sz));
    }
    out
}
fn white(cx: &Ctx, iv: &[&Vec<(f64, f64)>], x0: f64, x1: f64, sz: f64, rows: &[Rw], wd: &mut Option<Vec<Vec<(f64, f64, String)>>>) -> Vec<(f64, f64)> {
    let mut ev: Vec<(f64, i32)> = vec![];
    for r in iv {
        let mut m: Vec<(f64, f64)> = vec![];
        for &(a, b) in r.iter() {
            match m.last_mut() {
                Some(l) if a <= l.1 => l.1 = pmax(l.1, b),
                _ => m.push((a, b)),
            }
        }
        for (a, b) in m {
            ev.push((a, 1));
            ev.push((b, -1));
        }
    }
    ev.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let slack = (iv.len() / 8) as i32;
    let mut figures = |a: f64, b: f64| -> bool {
        let w = wd.get_or_insert_with(|| rows.iter().map(|r| words(cx, r)).collect());
        let (mut hit, mut tot) = (0usize, 0usize);
        for r in w.iter() {
            let l = r.iter().rev().find(|x| x.1 <= a + 0.6);
            let q = r.iter().find(|x| x.0 >= b - 0.6);
            if let (Some(l), Some(q)) = (l, q) {
                tot += 1;
                hit += (data(&l.2) && data(&q.2)) as usize;
            }
        }
        hit >= 4 && hit as f64 >= 0.6 * tot as f64
    };
    let edge = |x: f64| -> bool {
        let mut g: Vec<f64> = iv.iter().flat_map(|r| r.windows(2)).filter(|p| (p[1].0 - x).abs() <= 1.0).map(|p| p[1].0 - p[0].1).collect();
        let m = iv.iter().filter(|r| r.len() >= 2).count();
        if (g.len() as f64) < pmax(4.0, 0.6 * m as f64) {
            return false;
        }
        g.sort_by(|a, b| cmp(*a, *b));
        g[g.len() / 5] >= 0.8 * sz
    };
    let (mut out, mut n, mut at) = (vec![], 0i32, None::<f64>);
    for (x, d) in ev {
        n += d;
        if n <= slack && at.is_none() && x < x1 {
            at = Some(x);
        } else if n > slack {
            if let Some(q) = at {
                if q > x0 && (x - q >= 0.55 * sz || x - q >= 0.08 * sz && edge(x) || x - q >= 0.18 * sz && figures(q, x)) {
                    out.push((q, x));
                }
                at = None;
            }
        }
    }
    out
}

type Line = Vec<(usize, usize, Vec<Sg>)>;
fn at(l: &Line, c: usize) -> Option<&(usize, usize, Vec<Sg>)> {
    l.iter().find(|e| e.0 == c)
}
fn clip(d: &mut Line) {
    let mut ks: Vec<usize> = d.iter().map(|e| e.0).collect();
    ks.sort();
    for p in ks.windows(2) {
        let e = d.iter_mut().find(|e| e.0 == p[0]).unwrap();
        e.1 = std::cmp::min(e.1, p[1] - 1);
    }
}
struct Grid {
    cuts: Vec<f64>,
    nc: usize,
    near: Vec<bool>,
    rows: Vec<(Bb, Vec<Sg>)>,
    l: Vec<Line>,
}
fn colx(cuts: &[f64], x: f64) -> usize {
    cuts.iter().filter(|c| x > **c).count()
}
impl Grid {
    fn new(cx: &Ctx, rows: &[Rw], cuts: &[f64], near: &[bool]) -> Grid {
        let mut g = Grid { cuts: cuts.to_vec(), nc: cuts.len() + 1, near: near.to_vec(), rows: vec![], l: vec![] };
        let nc = g.nc;
        for r in rows {
            let mut segs: Vec<Sg> = r.segs.iter().flat_map(|s| g.split(cx, s, 0.0)).filter(|q| !strip(&q.t).is_empty()).collect();
            segs.sort_by(|a, b| cmp(a.b[0], b.b[0]));
            if 1 < segs.len() && segs.len() < nc && g.rows.len() < 4 {
                let q: Vec<Sg> = segs.iter().flat_map(|s| g.split(cx, s, 0.18)).collect();
                if q.len() == nc && q.iter().map(|p| g.col((p.b[0] + p.b[2]) / 2.0)).collect::<BTreeSet<_>>().len() == nc {
                    segs = q;
                }
            }
            g.rows.push((r.b, segs));
        }
        let mut ext: Vec<Option<(f64, f64)>> = vec![None; nc];
        for (_, segs) in &g.rows {
            for s in segs {
                let (a, b) = (g.col(s.b[0] + 1.0), g.col(s.b[2] - 1.0));
                if a == b {
                    ext[a] = Some(match ext[a] {
                        Some(e) => (pmin(e.0, s.b[0]), pmax(e.1, s.b[2])),
                        None => (s.b[0], s.b[2]),
                    });
                }
            }
        }
        let mut l = vec![];
        for (_, segs) in &g.rows {
            let mut d: Line = vec![];
            for s in segs {
                let (mut a, mut b) = (g.col(s.b[0] + 1.0), g.col(s.b[2] - 1.0));
                if a < b {
                    let on: Vec<usize> = (a..=b).filter(|&c| ext[c].map_or(false, |e| pmin(e.1, s.b[2]) - pmax(e.0, s.b[0]) > 1.5)).collect();
                    if on.is_empty() {
                        a = g.col((s.b[0] + s.b[2]) / 2.0);
                        b = a;
                    } else {
                        a = on[0];
                        b = on[on.len() - 1];
                    }
                }
                match d.iter_mut().find(|e| e.0 == a) {
                    Some(k) => {
                        k.1 = std::cmp::max(k.1, b);
                        k.2.push(s.clone());
                    }
                    None => d.push((a, b, vec![s.clone()])),
                }
            }
            clip(&mut d);
            if segs.len() == nc && d.len() < nc && ext.iter().all(|e| e.is_some()) && segs.iter().zip(&ext).all(|(s, e)| { let e = e.unwrap(); pmax(e.0 - s.b[2], s.b[0] - e.1) <= 4.0 * s.sz }) {
                d = segs.iter().enumerate().map(|(c, s)| (c, c, vec![s.clone()])).collect();
            }
            l.push(d);
        }
        g.l = l;
        g
    }
    fn col(&self, x: f64) -> usize {
        colx(&self.cuts, x)
    }
    fn split(&self, cx: &Ctx, s: &Sg, blank: f64) -> Vec<Sg> {
        if s.ch.is_empty() || !self.cuts.iter().any(|x| s.b[0] < *x && *x < s.b[2]) {
            return vec![s.clone()];
        }
        let vis: Vec<&Ch> = s.ch.iter().map(|&i| cx.c(i)).filter(|c| c.solid()).collect();
        let mut gaps: Vec<f64> = vis.windows(2).map(|p| (p[1].x0 - p[0].x1, pmin(p[0].size, p[1].size))).filter(|(g, z)| *g >= 0.15 * pmax(3.0, *z)).map(|g| g.0).collect();
        gaps.sort_by(|a, b| cmp(*a, *b));
        let least = if gaps.len() >= 3 { 1.35 * gaps[gaps.len() / 2] } else { 0.0 };
        let mut groups: Vec<Vec<usize>> = vec![vec![]];
        let mut prev: Option<&Ch> = None;
        for &i in s.ch.iter() {
            let c = cx.c(i);
            if c.solid() {
                if let Some(p) = prev {
                    let dx = c.x0 - p.x1;
                    let g = dx / pmax(3.0, pmin(p.size, c.size));
                    if g >= 0.16 && self.cuts.iter().zip(&self.near).any(|(x, k)| *k && p.x1 - 0.5 < *x && *x < c.x0 + 0.5) || g >= 0.5 || g >= 0.36 && dx >= least || blank != 0.0 && g >= blank {
                        groups.push(vec![]);
                    }
                }
                prev = Some(c);
            }
            groups.last_mut().unwrap().push(i);
        }
        if groups.len() == 1 {
            return vec![s.clone()];
        }
        let mut out: Vec<(usize, Vec<usize>)> = vec![];
        for g in groups {
            let v: Vec<usize> = g.iter().copied().filter(|&i| cx.c(i).solid()).collect();
            if v.is_empty() {
                if let Some(o) = out.last_mut() {
                    o.1.extend(g);
                }
                continue;
            }
            let k = self.col((cx.c(v[0]).x0 + cx.c(v[v.len() - 1]).x1) / 2.0);
            match out.last_mut() {
                Some(o) if o.0 == k => o.1.extend(g),
                _ => out.push((k, g)),
            }
        }
        if out.len() > 1 { out.iter().filter_map(|(_, g)| make_seg(cx, g)).map(|v| Sg::new(&v)).collect() } else { vec![s.clone()] }
    }
}
fn letters(t: &str) -> f64 {
    psum(&t.chars().map(|c| if "mwMW".contains(c) { 1.5 } else if "iljtfrI .,:;'|()".contains(c) { 0.55 } else if c as u32 >= 0x1100 { 1.8 } else { 1.0 }).collect::<Vec<_>>())
}
fn first_word(t: &str) -> String {
    let t = strip(t);
    match first_ch(t) {
        Some(c) if c as u32 >= 0x3000 && !(0xac00..=0xd7a3).contains(&(c as u32)) => c.to_string(),
        _ => split_ws(t).first().map_or(String::new(), |x| x.to_string()),
    }
}
#[allow(clippy::too_many_arguments)]
fn reads_on(u: &Sg, v: &Sg, width: f64, room: f64, p0: f64, sz: f64, small: bool, even: bool) -> f64 {
    let (a, b) = (strip(&u.t), strip(&v.t));
    let d = v.b[1] - u.b[1];
    if d > 1.95 * sz || d < 0.6 * sz {
        return -6.0;
    }
    let (fa, fb) = (figure(a), figure(b));
    if fb && pyre::is_match(YEAR, b) && pyre::is_search(DAY, a) {
        return if d <= 1.25 * p0 { 1.5 } else { -3.0 };
    }
    let (al, b0) = (last_ch(a).unwrap(), first_ch(b).unwrap());
    if (fa || fb) && !(clen(a) > 2 && pyre::is_search("[-~\u{2013},]\\s*$", a)) && (fa || ".;:!?".contains(al) || u.b[2] - u.b[0] + v.b[2] - v.b[0] <= width - 0.3 * sz) {
        return if fa && fb { -5.0 } else { -2.0 };
    }
    if qty(a) && qty(b) {
        return -4.0;
    }
    let open = ends_open(a);
    if first_ch(a).map_or(false, isdigit_c) && isdigit_c(b0) && !s_isdigit(a) && !open {
        return -2.5;
    }
    let mut s = if even { 0.0 } else { 0.6 };
    let cw = (v.b[2] - v.b[0]) / pmax(1.0, letters(b));
    let need = u.b[2] - u.b[0] + (letters(&first_word(b)) + if (b0 as u32) < 0x3000 { 0.5 } else { 0.0 }) * cw;
    if need <= width - 0.35 * sz {
        s -= if need <= width - 1.2 * sz { 3.0 } else { 1.5 };
    } else if need <= room {
        s -= 0.5;
    } else if !even {
        s += 0.6;
    }
    if islower_c(b0) {
        s += if small { 0.0 } else { 2.5 };
    } else if "([,;".contains(b0) {
        s += 1.0;
    } else if isupper_c(b0) {
        s -= 1.5;
    }
    if open || "\u{ff0c}\u{3001}\u{ff08}".contains(al) {
        s += 2.0;
    } else if ".;:!?\u{3002}\u{b2e4}".contains(al) {
        s -= 0.5;
    }
    if (u.w - v.w).abs() >= 150.0 {
        s -= 3.0;
    }
    if (u.sz - v.sz).abs() >= 0.5 {
        s -= 2.0;
    }
    if d > 1.25 * p0 {
        s -= 3.0;
    } else if d > 1.62 * sz {
        s -= 1.2;
    }
    s
}
struct Parts {
    bands: Vec<(usize, usize)>,
    seen: bool,
}
#[allow(clippy::too_many_arguments)]
fn part_rows(l: &[&Line], tops: &[f64], bots: &[f64], cols: &[usize], width: &[f64], room: &[f64], sz: f64, forced: &BTreeSet<usize>, rules: &BTreeSet<usize>) -> Parts {
    let n = l.len();
    let nc = cols.len();
    let ent: Vec<Vec<(usize, &Sg)>> = l.iter().map(|d| d.iter().filter(|e| cols.contains(&e.0)).map(|e| (e.0, &e.2[0])).collect()).collect();
    let get = |i: usize, c: usize| -> Option<&Sg> { ent[i].iter().find(|e| e.0 == c).map(|e| e.1) };
    let maxc = cols.iter().max().unwrap() + 1;
    let mut last: Vec<Option<usize>> = vec![None; maxc];
    let mut prev: Vec<Vec<Option<usize>>> = vec![];
    for (i, e) in ent.iter().enumerate() {
        prev.push(last.clone());
        for (c, _) in e {
            last[*c] = Some(i);
        }
    }
    let mut p0 = f64::INFINITY;
    for i in 0..n {
        for (c, s) in &ent[i] {
            if let Some(j) = prev[i][*c] {
                let d = s.b[1] - get(j, *c).unwrap().b[1];
                if d >= 0.8 * sz {
                    p0 = pmin(p0, d);
                }
            }
        }
    }
    if p0.is_infinite() {
        p0 = 1.2 * sz;
    }
    let mut small: Vec<bool> = vec![false; maxc];
    let mut even: Vec<bool> = vec![false; maxc];
    for &c in cols {
        let v: Vec<&Sg> = (0..n).filter_map(|i| get(i, c)).collect();
        small[c] = v.first().map_or(false, |s| low1(strip(&s.t)));
        let w: Vec<f64> = v.iter().map(|s| s.b[2] - s.b[0]).collect();
        let m = fmax(w.iter().copied());
        even[c] = w.len() >= 3 && w.iter().filter(|x| **x >= m - 0.6 * sz).count() as f64 >= 0.6 * w.len() as f64;
    }
    let link: Vec<Vec<Option<f64>>> = (0..n)
        .map(|i| ent[i].iter().map(|(c, s)| prev[i][*c].map(|j| reads_on(get(j, *c).unwrap(), s, width[*c], room[*c], p0, sz, small[*c], even[*c]))).collect())
        .collect();
    let ruled = rules.len() >= 3 && !(0..n).any(|i| ent[i].iter().zip(&link[i]).any(|((c, _), x)| x.map_or(false, |x| x <= -1.5 && !rules.iter().any(|&q| prev[i][*c].unwrap() < q && q <= i))));
    let pit: Vec<f64> = tops.windows(2).map(|p| p[1] - p[0]).collect();
    let wide = pit.iter().filter(|d| **d >= 1.18 * p0).count();
    let seen = 0.25 * (n as f64 - 1.0) <= wide as f64 && pit.iter().any(|d| *d < 1.1 * p0);
    let mut cut = vec![0.0f64; n];
    for i in 1..n {
        if forced.contains(&i) {
            cut[i] = 8.0;
        } else {
            if ruled {
                cut[i] -= 2.0;
            }
            if seen {
                cut[i] += if pit[i - 1] >= 1.18 * p0 { 1.5 } else { -1.0 };
            }
            if tops[i] < bots[i - 1] - 0.25 * sz {
                cut[i] -= 1.5;
            }
        }
    }
    const MAXL: usize = 14;
    let mut worth: Vec<Option<[f64; 2]>> = vec![None; n * MAXL];
    let (mut cells, mut ms): (Vec<(usize, f64, f64)>, Vec<f64>) = (vec![], vec![]);
    for a in 0..n {
        let mut sum = if a > 0 { cut[a] } else { 0.0 };
        cells.clear();
        for i in a..std::cmp::min(n, a + MAXL) {
            if i > a && forced.contains(&i) {
                break;
            }
            if i > a && ent[i].len() == nc && nc >= 2 {
                sum -= 0.8 * nc as f64;
            }
            for ((c, q), x) in ent[i].iter().zip(&link[i]) {
                match cells.iter_mut().find(|x| x.0 == *c) {
                    Some(x) => x.2 = q.b[3],
                    None => cells.push((*c, q.b[1], q.b[3])),
                }
                if let Some(x) = x {
                    sum += if prev[i][*c].unwrap() >= a { *x } else { -*x };
                }
            }
            let v = sum - 0.9 * (nc - cells.len()) as f64;
            let mut w = [v, v];
            if cells.len() > 1 {
                let t = fmin(cells.iter().map(|x| x.1));
                w[0] -= 1.2 * cells.iter().filter(|x| x.1 - t > 0.35 * sz).count() as f64;
                ms.clear();
                ms.extend(cells.iter().map(|x| (x.1 + x.2) / 2.0));
                ms.sort_by(|a, b| cmp(*a, *b));
                let cnt = |y: f64| ms.iter().filter(|z| (**z - y).abs() <= 0.3 * sz).count();
                let (mut m, mut k) = (ms[0], cnt(ms[0]));
                for &y in &ms[1..] {
                    let j = cnt(y);
                    if j > k {
                        (m, k) = (y, j);
                    }
                }
                w[1] -= 1.2 * (ms.len() - k) as f64;
                debug_assert!(k == cnt(m));
            }
            worth[a * MAXL + i - a] = Some(w);
        }
    }
    let mut best: Option<(f64, Vec<(usize, usize)>)> = None;
    for middle in [false, true] {
        let mut sc: Vec<Option<f64>> = vec![None; n + 1];
        sc[0] = Some(0.0);
        let mut back = vec![0usize; n + 1];
        for e in 1..=n {
            for a in (e.saturating_sub(MAXL)..e).rev() {
                let Some(w) = worth[a * MAXL + e - 1 - a] else { break };
                let t = sc[a].unwrap() + w[middle as usize];
                if t > sc[e].unwrap_or(-1e9) {
                    sc[e] = Some(t);
                    back[e] = a;
                }
            }
        }
        let end = sc[n].unwrap();
        if best.as_ref().map_or(true, |b| end > b.0 + if middle { 0.5 } else { 0.0 }) {
            let (mut out, mut e) = (vec![], n);
            while e > 0 {
                out.push((back[e], e));
                e = back[e];
            }
            out.reverse();
            best = Some((end, out));
        }
    }
    Parts { bands: best.unwrap().1, seen: seen || p0 > 1.45 * sz }
}

type Ed = (f64, f64, f64);
fn bounds_y(edges: &[Ed], x0: f64, x1: f64, share: f64) -> Vec<f64> {
    let mut es = edges.to_vec();
    es.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let mut out: Vec<(f64, Vec<(f64, f64)>)> = vec![];
    for (y, a, b) in es {
        let (a, b) = (pmax(a, x0), pmin(b, x1));
        if b - a <= 1.0 {
            continue;
        }
        match out.last_mut() {
            Some(o) if y - o.0 <= 1.2 => o.1.push((a, b)),
            _ => out.push((y, vec![(a, b)])),
        }
    }
    let mut res = vec![];
    for (y, mut iv) in out {
        iv.sort_by(|a, b| a.partial_cmp(b).unwrap());
        let (mut n, mut e) = (0.0, x0 - 1.0);
        for (a, b) in iv {
            if b > e {
                n += b - pmax(a, e);
                e = b;
            }
        }
        if n >= share * (x1 - x0) {
            res.push(y);
        }
    }
    res
}
fn heavy(s: &Sg) -> bool {
    s.w >= 600.0
}
fn beside(p: &Bb, segs: &[Sg], q: &Bb) -> bool {
    !segs.is_empty() && q[1] < p[3] - 0.25 * segs[0].sz
}
fn trim(rows: &[Rw], cuts: &[f64], body_w: f64) -> (usize, usize) {
    let one = |r: &Rw| r.segs.iter().map(|s| cuts.iter().filter(|c| **c < s.b[0] + 1.0).count()).collect::<BTreeSet<_>>().len() == 1;
    let (mut a, mut b) = (0, rows.len());
    while a < b && one(&rows[a]) {
        let s = &rows[a].segs[0];
        if a + 1 < b && beside(&rows[a].b, &rows[a].segs, &rows[a + 1].b) && rows[a + 1].segs.iter().any(|q| q.b[0] + 1.0 > cuts[0]) {
            break;
        }
        if s.b[0] < cuts[0] || a + 1 < b && (pyre::is_match_i(UNIT, &s.t) && !one(&rows[a + 1]) || rows[a + 1].b[1] - rows[a].b[3] > 0.9 * s.sz) {
            a += 1;
        } else {
            break;
        }
    }
    while b > a && one(&rows[b - 1]) {
        let s = &rows[b - 1].segs[0];
        if s.b[0] >= cuts[0] {
            if s.b[2] <= body_w + 1.0 {
                break;
            }
        } else if b >= a + 2 && s.b[2] < cuts[0] {
            let p = &rows[b - 2];
            let lo = std::cmp::max(a, b.saturating_sub(5));
            let q = rows[lo..b - 1].iter().rev().flat_map(|r| r.segs.iter()).find(|q| q.b[0] < cuts[0]);
            if s.b[1] < p.b[3] - 0.25 * s.sz
                || q.map_or(false, |q| (q.b[0] - s.b[0]).abs() <= 1.5 && s.b[1] - q.b[1] <= 1.3 * s.sz && heavy(q) == heavy(s) && (q.sz - s.sz).abs() < 0.3 && (low1(strip(&s.t)) || ends_open(strip(&q.t))))
            {
                break;
            }
        }
        b -= 1;
    }
    (a, b)
}
fn head_lines(g: &Grid, rules: &[f64], fills: &[(f64, f64)]) -> (Option<usize>, &'static str) {
    let n = g.rows.len();
    let ys: Vec<f64> = g.rows.iter().map(|r| mid(&r.0)).collect();
    let above = |y: f64| ys.iter().filter(|m| **m < y).count();
    for y in rules {
        let k = above(*y);
        if 0 < k && k <= 5 && k < n {
            return (Some(k), "rule");
        }
        if k > 5 {
            break;
        }
    }
    for (t, b) in fills {
        let k = above(*b);
        if above(*t) == 0 && 0 < k && k <= 5 && k < n {
            return (Some(k), "fill");
        }
    }
    let m = g.rows.iter().take_while(|r| r.1.iter().all(heavy)).count();
    if 0 < m && m <= 5 && m < n {
        let hv = g.rows[m..].iter().flat_map(|r| r.1.iter()).filter(|s| heavy(s)).count();
        if hv as f64 <= 0.35 * g.rows[m..].iter().map(|r| r.1.len()).sum::<usize>() as f64 {
            return (Some(m), "bold");
        }
    }
    let mut first: Option<usize> = None;
    for c in 1..g.nc {
        let e: Vec<(usize, bool)> = g.l.iter().enumerate().filter_map(|(i, d)| at(d, c).filter(|x| x.1 == c).map(|x| (i, figure(&x.2[0].t)))).collect();
        let f: Vec<usize> = e.iter().filter(|x| x.1).map(|x| x.0).collect();
        if f.len() >= 2 && f.len() as f64 >= 0.6 * e.iter().filter(|x| x.0 >= f[0]).count() as f64 {
            first = Some(first.map_or(f[0], |k| std::cmp::min(k, f[0])));
        }
    }
    if let Some(mut k) = first {
        while k > 0 && beside(&g.rows[k - 1].0, &g.rows[k - 1].1, &g.rows[k].0) {
            k -= 1;
        }
        if k <= 5 {
            return (Some(k), "figures");
        }
    }
    (None, "")
}
struct Hc {
    r: usize,
    c: usize,
    rs: usize,
    cs: usize,
    v: Vec<Sg>,
}
type Ent = (usize, usize, usize, Vec<Sg>);
fn joined(cells: &[&Ent]) -> Line {
    let mut d: Line = vec![];
    for (_, c, e, v) in cells {
        match d.iter_mut().find(|x| x.0 == *c) {
            Some(x) => {
                x.1 = std::cmp::max(x.1, *e);
                x.2.extend(v.iter().cloned());
            }
            None => d.push((*c, std::cmp::max(*c, *e), v.clone())),
        }
    }
    clip(&mut d);
    d
}
fn header(l: &[Line], hl: usize, nc: usize, ext: &[(f64, f64)], sz: f64) -> (Vec<Hc>, usize) {
    let mut ent: Vec<Ent> = vec![];
    for (i, d) in l[..hl].iter().enumerate() {
        let mut v: Vec<&(usize, usize, Vec<Sg>)> = d.iter().collect();
        v.sort_by_key(|e| e.0);
        ent.extend(v.into_iter().map(|e| (i, e.0, e.1, e.2.clone())));
    }
    let bx = |v: &[Sg]| ub(v.iter());
    let full = (0..hl).filter(|&i| l[i].len() == nc).count();
    let wraps = |u: &Sg, v: &Sg| -> bool {
        let b = strip(&v.t);
        first_ch(b).map_or(true, |c| "([%".contains(c) || islower_c(c)) || ends_open(strip(&u.t))
    };
    type Gr = Vec<(usize, Vec<usize>)>;
    let mut best: Option<(f64, usize, Gr)> = None;
    for low in 1..hl {
        let mut lows: BTreeMap<usize, Vec<Sg>> = BTreeMap::new();
        for (i, c, e, v) in &ent {
            if *i >= low && e == c {
                lows.entry(*c).or_default().extend(v.iter().cloned());
            }
        }
        if l[low].iter().filter(|e| e.0 == e.1).count() < 2 || ent.iter().any(|(i, c, e, _)| *i >= low && e > c) {
            continue;
        }
        let ups: Vec<&Ent> = ent.iter().filter(|e| e.0 < low).collect();
        let lc: Vec<usize> = lows.keys().copied().collect();
        let lb: BTreeMap<usize, Bb> = lows.iter().map(|(c, v)| (*c, bx(v))).collect();
        let x = |c: usize| (pmin(lb[&c][0], ext[c].0), pmax(lb[&c][2], ext[c].1));
        let near = |b: &Bb, c: usize| pmin(pmin((b[0] - ext[c].0).abs(), (b[2] - ext[c].1).abs()), (b[0] + b[2] - ext[c].0 - ext[c].1).abs() / 2.0);
        let wr = |u: &Ent| lows.get(&u.1).map(|v| wraps(&u.3[u.3.len() - 1], &v[0]));
        let alone = psum(&ups.iter().map(|u| pmin(near(&bx(&u.3), u.1) / sz, 2.0) + if u.2 > u.1 { 3.0 } else { 0.0 } + if wr(u).unwrap_or(true) { 0.0 } else { 1.2 }).collect::<Vec<_>>());
        let mut sols: Vec<(f64, i64, Gr)> = vec![(0.0, -1, vec![])];
        for (ui, u) in ups.iter().enumerate() {
            let b = bx(&u.3);
            let mut new: Vec<(f64, i64, Gr)> = vec![];
            for (cost, last, gr) in &sols {
                let one = fmin((u.1..=u.2).map(|c| near(&b, c)));
                new.push((cost + (if u.2 > u.1 { 3.0 } else if wr(u).unwrap_or(true) { 0.0 } else { 1.2 }) + pmin(one / sz, 2.0), std::cmp::max(*last, u.1 as i64), gr.clone()));
                for p in 0..lc.len() {
                    for q in p + 1..lc.len() {
                        let cs = &lc[p..=q];
                        let (c0, c1) = (cs[0], cs[cs.len() - 1]);
                        if c0 as i64 <= *last || c1 - c0 + 1 != cs.len() || !(c0 <= u.1 && u.1 <= c1) && !(c0 <= u.2 && u.2 <= c1) {
                            continue;
                        }
                        let (g0, g1) = (x(c0).0, x(c1).1);
                        let (l0, l1) = (lb[&c0][0], lb[&c1][2]);
                        let d = [
                            (b[0] + b[2] - g0 - g1).abs() / 2.0,
                            (b[0] + b[2] - l0 - l1).abs() / 2.0,
                            (b[0] - g0).abs() + 0.5 * sz,
                            (b[2] - g1).abs() + 0.5 * sz,
                            (b[0] - l0).abs() + 0.5 * sz,
                        ]
                        .iter()
                        .copied()
                        .fold(f64::INFINITY, pmin)
                            / sz;
                        let m = |c: usize| psum(&[lb[&c][0], lb[&c][2]]) / 2.0;
                        let (m0, m1) = (m(c0), m(c1));
                        let r = ((b[0] + b[2]) / 2.0 - (m0 + m1) / 2.0).abs() / pmax(1.0, (m1 - m0) / 2.0);
                        let d = pmin(d, 0.2 + 0.6 * r + pmax(0.0, r - 0.5) * 3.0);
                        let mut g2 = gr.clone();
                        g2.push((ui, cs.to_vec()));
                        new.push((
                            cost + pmin(d, 4.0) + if u.1 == u.2 { 0.4 } else { 0.0 } + if c0 == 0 { 0.3 } else { 0.0 } + if wr(u).unwrap_or(false) { 3.0 } else { 0.0 },
                            c1 as i64,
                            g2,
                        ));
                    }
                }
            }
            new.sort_by(|a, b| cmp(a.0, b.0));
            new.truncate(12);
            sols = new;
        }
        for (cost, _, gr) in sols {
            if gr.is_empty() {
                continue;
            }
            let cov: BTreeSet<usize> = gr.iter().flat_map(|g| g.1.iter().copied()).collect();
            let up = |c: usize| ups.iter().any(|e| e.1 == c);
            let mut cost = cost + 0.8 * lc.iter().filter(|c| !cov.contains(c) && up(**c)).count() as f64;
            cost += 0.7 * (*cov.first().unwrap()..*cov.last().unwrap()).filter(|c| !cov.contains(c) && lows.contains_key(c) && !up(*c)).count() as f64;
            if cost < alone && best.as_ref().map_or(true, |b| cost < b.0) {
                best = Some((cost, low, gr));
            }
        }
    }
    if let Some((cost, low, gr)) = best {
        if cost <= 0.7 + 1.6 * gr.len() as f64 {
            let ups: Vec<&Ent> = ent.iter().filter(|e| e.0 < low).collect();
            let (mut cells, mut cov): (Vec<Hc>, BTreeSet<usize>) = (vec![], BTreeSet::new());
            for (ui, cs) in &gr {
                let mut v = ups[*ui].3.clone();
                for (k, o) in ups.iter().enumerate() {
                    if k != *ui && cs.contains(&o.1) && !gr.iter().any(|g| g.0 == k) {
                        v.extend(o.3.iter().cloned());
                    }
                }
                cells.push(Hc { r: 0, c: cs[0], rs: 1, cs: cs.len(), v });
                cov.extend(cs.iter().copied());
                for &c in cs {
                    cells.push(Hc { r: 1, c, rs: 1, cs: 1, v: ent.iter().filter(|e| e.0 >= low && e.1 == c).flat_map(|e| e.3.iter().cloned()).collect() });
                }
            }
            let rest = joined(&ent.iter().filter(|e| !cov.contains(&e.1)).collect::<Vec<_>>());
            if !rest.iter().any(|(a, b, _)| (*a..=*b).any(|c| cov.contains(&c))) {
                cells.extend(rest.into_iter().map(|(c, e, v)| Hc { r: 0, c, rs: 2, cs: e - c + 1, v }));
                return (cells, 2);
            }
        }
    }
    if nc >= 3 && full >= 2 && full == hl {
        return (ent.into_iter().map(|(i, c, _, v)| Hc { r: i, c, rs: 1, cs: 1, v }).collect(), hl);
    }
    (joined(&ent.iter().collect::<Vec<_>>()).into_iter().map(|(c, e, v)| Hc { r: 0, c, rs: 1, cs: e - c + 1, v }).collect(), 1)
}
fn label_groups(labs: &[(f64, f64)], bands: &[(f64, f64)]) -> Option<Vec<(usize, usize)>> {
    let (mut out, mut s) = (vec![], 0);
    for (t, b) in labs {
        if s >= bands.len() {
            return None;
        }
        let m = (t + b) / 2.0;
        let off = |k: usize| ((bands[s].0 + bands[k].1) / 2.0 - m).abs();
        let mut e = s;
        for k in s + 1..bands.len() {
            if off(k) < off(e) {
                e = k;
            }
        }
        if off(e) > 0.3 * (bands[e].1 - bands[e].0) + 1.5 {
            return None;
        }
        out.push((s, e + 1));
        s = e + 1;
    }
    if s == bands.len() { Some(out) } else { None }
}

#[derive(Clone)]
struct Cell {
    r: usize,
    c: usize,
    rs: usize,
    cs: usize,
    b: Bb,
    ls: Vec<Sg>,
    hole: bool,
}
#[derive(Clone)]
pub struct Tab {
    pub b: Bb,
    cells: Vec<Cell>,
    nr: usize,
    nc: usize,
    nh: usize,
    seen: bool,
    holes: f64,
    segs: Vec<Sg>,
    cuts: Vec<f64>,
    pub ids: HashSet<usize>,
}
impl Tab {
    pub fn to_v(&self) -> V {
        let cells = self
            .cells
            .iter()
            .map(|c| {
                let mut d = vec![("r", it(c.r as i64)), ("c", it(c.c as i64)), ("rs", it(c.rs as i64)), ("cs", it(c.cs as i64)), ("bbox", bbt(c.b))];
                if c.hole {
                    d.push(("paras", lst(vec![])));
                    d.push(("hole", V::Bool(true)));
                } else {
                    d.push(("paras", lst(vec![lst(c.ls.iter().map(|s| line_(&s.v)).collect())])));
                }
                d.push(("header", V::Bool(c.r < self.nh)));
                dd(d)
            })
            .collect();
        let segs = lst(self.segs.iter().map(|s| s.v.clone()).collect());
        dd(vec![("bbox", bbt(self.b)), ("cells", lst(cells)), ("nrows", it(self.nr as i64)), ("ncols", it(self.nc as i64)), ("kind", st("aligned")), ("nh", it(self.nh as i64)), ("_segs", segs)])
    }
    fn body_rows(&self) -> Vec<Vec<&Cell>> {
        let mut d: BTreeMap<usize, Vec<&Cell>> = BTreeMap::new();
        for c in &self.cells {
            if !c.hole && c.r >= self.nh {
                d.entry(c.r).or_default().push(c);
            }
        }
        d.into_values().collect()
    }
}
struct Put {
    nc: usize,
    occ: HashSet<(usize, usize)>,
    cells: Vec<Cell>,
}
impl Put {
    fn put(&mut self, r: usize, c: usize, rs: usize, cs: usize, segs: &[Sg]) -> bool {
        let mut cs = std::cmp::min(cs, self.nc - c);
        while cs > 1 && (r..r + rs).any(|q| self.occ.contains(&(q, c + cs - 1))) {
            cs -= 1;
        }
        let at: Vec<(usize, usize)> = (r..r + rs).flat_map(|q| (c..c + cs).map(move |k| (q, k))).collect();
        if at.iter().any(|k| self.occ.contains(k)) {
            return false;
        }
        self.occ.extend(at);
        let mut ls = segs.to_vec();
        ls.sort_by(|a, b| (round0(a.b[1]), a.b[0]).partial_cmp(&(round0(b.b[1]), b.b[0])).unwrap());
        self.cells.push(Cell { r, c, rs, cs, b: ub(ls.iter()), ls, hole: false });
        true
    }
}
#[allow(clippy::too_many_arguments)]
fn build(cx: &Ctx, rows: &[Rw], x1: f64, body: f64, edges: &[Ed], fills: &[Bb], cap: bool) -> Option<Tab> {
    let sz = median(&rows.iter().flat_map(|r| r.segs.iter()).map(|s| s.sz).collect::<Vec<_>>(), body);
    let mut rows = rows;
    let mut found: Option<Vec<(f64, f64)>> = None;
    for _ in 0..4 {
        let g = if rows.len() >= 3 { gaps_of(cx, rows, sz) } else { vec![] };
        if g.is_empty() {
            return None;
        }
        let cuts: Vec<f64> = g.iter().map(|(a, b)| (a + b) / 2.0).collect();
        let (a, b) = trim(rows, &cuts, x1);
        if b - a == rows.len() {
            found = Some(g);
            break;
        }
        rows = &rows[a..b];
    }
    let gaps = found?;
    let mut cuts: Vec<f64> = gaps.iter().map(|(a, b)| (a + b) / 2.0).collect();
    let mut near: Vec<bool> = gaps.iter().map(|(a, b)| b - a < 0.55 * sz).collect();
    let mut g = Grid::new(cx, rows, &cuts, &near);
    while g.nc > 2 {
        let cnt: Vec<usize> = (0..g.nc).map(|c| g.l.iter().filter(|d| at(d, c).is_some()).count()).collect();
        let c = (1..g.nc).fold(0, |m, i| if cnt[i] < cnt[m] { i } else { m });
        if cnt[c] >= 2 {
            break;
        }
        let k = if c < g.nc - 1 { c } else { c - 1 };
        cuts.remove(k);
        near.remove(k);
        g = Grid::new(cx, rows, &cuts, &near);
    }
    let nc = g.nc;
    let l = &g.l;
    let (tx0, tx1) = (fmin(g.rows.iter().map(|r| r.0[0])), fmax(g.rows.iter().map(|r| r.0[2])));
    let (ty0, ty1) = (fmin(g.rows.iter().map(|r| r.0[1])), fmax(g.rows.iter().map(|r| r.0[3])));
    let ne: Vec<Ed> = edges.iter().filter(|e| ty0 - sz <= e.0 && e.0 <= ty1 + sz && e.2 > tx0 && e.1 < tx1).copied().collect();
    let inside = |v: Vec<f64>| -> Vec<f64> { v.into_iter().filter(|y| ty0 < *y && *y < ty1).collect() };
    let rules = inside(bounds_y(&ne, tx0, tx1, 0.6));
    let part = inside(bounds_y(&ne, tx0, tx1, 0.25));
    let mut tops: Vec<((i64, i64), Vec<&Bb>)> = vec![];
    for f in fills.iter().filter(|f| f[3] > ty0 && f[1] < ty1 && f[2] > tx0 && f[0] < tx1) {
        let k = (round0(f[1]), round0(f[3]));
        match tops.iter_mut().find(|t| t.0 == k) {
            Some(t) => t.1.push(f),
            None => tops.push((k, vec![f])),
        }
    }
    let mut bandf: Vec<(f64, f64)> = tops
        .iter()
        .filter(|t| psum(&t.1.iter().map(|f| pmin(f[2], tx1) - pmax(f[0], tx0)).collect::<Vec<_>>()) >= 0.6 * (tx1 - tx0))
        .map(|t| (fmin(t.1.iter().map(|f| f[1])), fmax(t.1.iter().map(|f| f[3]))))
        .collect();
    bandf.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let ys: Vec<f64> = g.rows.iter().map(|r| mid(&r.0)).collect();
    let above = |y: f64| ys.iter().filter(|m| **m < y).count();
    let (hl0, how) = head_lines(&g, &rules, &bandf);
    let mut forced: BTreeSet<usize> = part.iter().map(|y| above(*y)).collect();
    forced.extend(bandf.iter().flat_map(|f| [f.0, f.1]).filter(|y| ty0 + 1.0 < *y && *y < ty1 - 1.0).map(above));
    forced.remove(&0);
    forced.remove(&ys.len());
    let inner: BTreeSet<usize> = part.iter().map(|y| above(*y)).filter(|q| *q > 0).collect();
    let h0 = hl0.unwrap_or(0);
    let (mut width, mut left) = (vec![0.0; nc], vec![0.0; nc]);
    for c in 0..nc {
        let mut e: Vec<&Sg> = l[h0..].iter().filter_map(|d| at(d, c)).filter(|x| x.1 == c).flat_map(|x| x.2.iter()).collect();
        if e.is_empty() {
            e = l.iter().filter_map(|d| at(d, c)).flat_map(|x| x.2.iter()).collect();
        }
        if e.is_empty() {
            return None;
        }
        width[c] = fmax(e.iter().map(|s| s.b[2] - s.b[0]));
        let x = fmin(l[h0..].iter().filter_map(|d| at(d, c)).map(|x| x.2[0].b[0]));
        left[c] = if x.is_infinite() { 0.0 } else { x };
    }
    let room: Vec<f64> = (0..nc).map(|c| (if c + 1 < nc { left[c + 1] } else { tx1 }) - left[c] - 1.0 * sz).collect();
    let run = |a: usize, cs: &[usize]| -> (Vec<Vec<usize>>, bool) {
        let ix: Vec<usize> = (a..l.len()).filter(|&i| cs.iter().any(|&c| at(&l[i], c).is_some())).collect();
        if ix.is_empty() {
            return (vec![], true);
        }
        let n = ix.len();
        let cnt = |q: usize| ix.iter().filter(|i| **i < q).count();
        let mut f: BTreeSet<usize> = forced.iter().map(|&q| cnt(q)).filter(|k| 0 < *k && *k < n).collect();
        let rul: BTreeSet<usize> = inner.iter().map(|&q| cnt(q)).filter(|k| 0 < *k && *k < n).collect();
        for (k, &i) in ix.iter().enumerate() {
            if l[i].len() == 1 && l[i][0].0 == 0 && l[i][0].1 > 0 && cs.contains(&0) {
                f.extend([k, k + 1].into_iter().filter(|q| 0 < *q && *q < n));
            }
        }
        let inb = |i: usize| l[i].iter().filter(|e| cs.contains(&e.0));
        let t: Vec<f64> = ix.iter().map(|&i| fmin(inb(i).map(|e| e.2[0].b[1]))).collect();
        let e: Vec<f64> = ix.iter().map(|&i| fmax(inb(i).map(|e| e.2[0].b[3]))).collect();
        let p = part_rows(&ix.iter().map(|&i| &l[i]).collect::<Vec<_>>(), &t, &e, cs, &width, &room, sz, &f, &rul);
        (p.bands.iter().map(|&(p, q)| ix[p..q].to_vec()).collect(), p.seen)
    };
    let allc: Vec<usize> = (0..nc).collect();
    let (mut bands, mut seen): (Vec<Vec<usize>>, bool) = (vec![], false);
    let hl = match hl0 {
        Some(h) => h,
        None => {
            let (b, s) = run(0, &allc);
            let h = if b.len() >= 3 { b[0][b[0].len() - 1] + 1 } else { 0 };
            bands = if h > 0 { b[1..].to_vec() } else { b };
            seen = s;
            h
        }
    };
    if hl > 0 || !how.is_empty() {
        (bands, seen) = run(hl, &allc);
    }
    if bands.len() < 2 {
        return None;
    }
    let filled = |b: &[usize], cs: &[usize]| -> usize { cs.iter().filter(|&&c| b.iter().any(|&i| at(&l[i], c).is_some())).count() };
    let mut groups: Option<Vec<(usize, usize, Vec<Sg>)>> = None;
    let rest: Vec<usize> = allc[1..].to_vec();
    let isfull = |b: &Vec<usize>| filled(b, &rest) as f64 >= pmax(1.0, 0.7 * (nc as f64 - 1.0));
    let lab0 = |i: usize| at(&l[i], 0);
    let labn = bands.iter().filter(|b| filled(b, &[0]) > 0).count();
    let labf = bands.iter().filter(|b| b.iter().filter_map(|&i| lab0(i)).flat_map(|e| e.2.iter()).any(|s| figure(&s.t))).count();
    let lab = labn > 0 && labf as f64 <= 0.3 * labn as f64;
    let blank = bands.iter().filter(|b| isfull(b) && filled(b, &[0]) == 0).count();
    if nc >= 3 && blank > 0 && lab && filled(&bands[0], &[0]) > 0 {
        let mut sts: Vec<(usize, Vec<usize>)> = vec![];
        for (k, b) in bands.iter().enumerate() {
            let Some(e) = b.iter().find_map(|&i| lab0(i)) else { continue };
            let e = &e.2[0];
            if let Some(s) = sts.last_mut() {
                if k == s.1[s.1.len() - 1] + 1 && !figure(&e.t) {
                    let u = bands[k - 1].iter().filter_map(|&i| lab0(i)).last().map(|x| &x.2[x.2.len() - 1]);
                    if let Some(u) = u {
                        if reads_on(u, e, width[0], room[0], e.b[1] - u.b[1], sz, false, false) >= 1.0 && blank >= 2 {
                            s.1.push(k);
                            continue;
                        }
                    }
                }
            }
            sts.push((k, vec![k]));
        }
        let gr: Vec<(usize, usize, Vec<Sg>)> = (0..sts.len())
            .map(|i| (sts[i].0, sts.get(i + 1).map_or(bands.len(), |s| s.0), sts[i].1.iter().flat_map(|&k| bands[k].iter()).filter_map(|&j| lab0(j)).flat_map(|e| e.2.iter().cloned()).collect()))
            .collect();
        if !gr.iter().any(|(a, _, _)| lab0(bands[*a][0]).map_or(false, |e| e.1 > 0)) {
            groups = Some(gr);
        }
    }
    let ff = bands.iter().position(isfull);
    let nl = l.len();
    let between = (hl..nl).any(|i| {
        l[i].len() == 1 && l[i][0].0 == 0 && [i.wrapping_sub(1), i + 1].into_iter().any(|j| j != usize::MAX && hl <= j && j < nl && pmin(g.rows[i].0[3], g.rows[j].0[3]) - pmax(g.rows[i].0[1], g.rows[j].0[1]) > 0.2 * sz)
    });
    let late = ff.map_or(false, |f| !bands[..=f].iter().flatten().any(|&i| lab0(i).is_some()));
    if nc >= 3 && lab && (between || late) {
        let (b2, _) = run(hl, &rest);
        let li: Vec<&(usize, usize, Vec<Sg>)> = (hl..nl).filter_map(lab0).collect();
        if !b2.is_empty() && (li.len() as f64) < 1.5 * b2.len() as f64 && !li.iter().any(|e| e.1 > 0) {
            let ext: Vec<(f64, f64)> = b2
                .iter()
                .map(|b| {
                    let v: Vec<&(usize, usize, Vec<Sg>)> = b.iter().flat_map(|&i| l[i].iter()).filter(|e| e.0 > 0).collect();
                    (fmin(v.iter().map(|e| e.2[0].b[1])), fmax(v.iter().map(|e| e.2[e.2.len() - 1].b[3])))
                })
                .collect();
            let yy = |blk: &[Vec<Sg>]| -> Vec<(f64, f64)> { blk.iter().map(|v| (v[0].b[1], v[v.len() - 1].b[3])).collect() };
            let mut blk: Vec<Vec<Sg>> = li.iter().map(|e| vec![e.2[0].clone()]).collect();
            let mut g2 = if blk.len() <= b2.len() { label_groups(&yy(&blk), &ext) } else { None };
            if g2.is_none() {
                blk = vec![];
                for e in &li {
                    let s = &e.2[0];
                    let on = blk.last().map_or(false, |b| {
                        let u = &b[b.len() - 1];
                        s.b[1] - u.b[1] <= 1.35 * sz && reads_on(u, s, width[0], room[0], s.b[1] - u.b[1], sz, false, false) > -1.0
                    });
                    if on {
                        blk.last_mut().unwrap().push(s.clone());
                    } else {
                        blk.push(vec![s.clone()]);
                    }
                }
                g2 = if blk.len() < b2.len() { label_groups(&yy(&blk), &ext) } else { None };
            }
            if let Some(g2) = g2 {
                if g2.iter().any(|(a, e)| e - a > 1) {
                    bands = b2;
                    groups = Some(g2.into_iter().zip(blk).map(|((a, e), v)| (a, e, v)).collect());
                }
            }
        }
    }
    let mut p = Put { nc, occ: HashSet::new(), cells: vec![] };
    let mut nh = 0;
    let bnd: Vec<f64> = std::iter::once(tx0).chain(cuts.iter().copied()).chain(std::iter::once(tx1)).collect();
    if hl > 0 {
        let ext: Vec<(f64, f64)> = (0..nc)
            .map(|c| {
                let e: Vec<Bb> = l[hl..].iter().filter_map(|d| at(d, c)).filter(|x| x.1 == c).flat_map(|x| x.2.iter()).map(|s| s.b).collect();
                if e.is_empty() { (bnd[c], bnd[c + 1]) } else { (fmin(e.iter().map(|b| b[0])), fmax(e.iter().map(|b| b[2]))) }
            })
            .collect();
        let (head, n) = header(l, hl, nc, &ext, sz);
        nh = n;
        for h in &head {
            if !p.put(h.r, h.c, h.rs, h.cs, &h.v) {
                return None;
            }
        }
    }
    let grouped = groups.as_ref().map_or(false, |g| !g.is_empty());
    for (a, e, v) in groups.iter().flatten() {
        if !p.put(nh + a, 0, e - a, 1, v) {
            return None;
        }
    }
    for (r, b) in bands.iter().enumerate() {
        let mut d: Line = vec![];
        for &i in b {
            for (c, e, v) in &l[i] {
                if grouped && *c == 0 {
                    continue;
                }
                match d.iter_mut().find(|x| x.0 == *c) {
                    Some(x) => {
                        x.1 = std::cmp::max(x.1, *e);
                        x.2.extend(v.iter().cloned());
                    }
                    None => d.push((*c, *e, v.clone())),
                }
            }
        }
        clip(&mut d);
        d.sort_by_key(|e| e.0);
        if d.len() == 1 && d[0].0 == 0 && !grouped && !figure(&d[0].2[0].t) && r + 1 < bands.len() && filled(&bands[r + 1], &allc) >= std::cmp::max(2, nc - 1) {
            d[0].1 = nc - 1;
        }
        for (c, e, v) in &d {
            if !p.put(nh + r, *c, 1, e - c + 1, v) {
                return None;
            }
        }
    }
    let nr = nh + bands.len();
    let Put { occ, mut cells, .. } = p;
    let mut ysr: Vec<Option<Bb>> = vec![None; nr];
    for c in &cells {
        if c.rs == 1 {
            ysr[c.r] = Some(match ysr[c.r] {
                Some(b) => union_all(&[b, c.b]).unwrap(),
                None => c.b,
            });
        }
    }
    let mut holes = 0;
    for r in 0..nr {
        let yb = ysr[r].unwrap_or([0.0, ty0, 0.0, ty1]);
        for k in 0..nc {
            if !occ.contains(&(r, k)) {
                holes += 1;
                cells.push(Cell { r, c: k, rs: 1, cs: 1, b: [bnd[k], yb[1], bnd[k + 1], yb[3]], ls: vec![], hole: true });
            }
        }
    }
    cells.sort_by_key(|c| (c.r, c.c));
    let mut t = Tab { b: [tx0, ty0, tx1, ty1], cells, nr, nc, nh, seen, holes: 0.0, segs: vec![], cuts: cuts.clone(), ids: HashSet::new() };
    if !plausible(&mut t, &g, &bands, how, cap, holes, rules.len()) {
        return None;
    }
    t.segs = rows.iter().flat_map(|r| r.segs.iter().cloned()).collect();
    Some(t)
}
fn signs_of(v: &[String]) -> bool {
    v.iter().filter(|x| figure(x)).count() as f64 >= 0.7 * v.len() as f64
}
fn med_len(v: &[String]) -> f64 {
    median(&v.iter().map(|x| clen(x) as f64).collect::<Vec<_>>(), 0.0)
}
fn plausible(t: &mut Tab, g: &Grid, bands: &[Vec<usize>], how: &str, cap: bool, holes: usize, nrules: usize) -> bool {
    let (nc, nb, nh) = (t.nc, bands.len(), t.nh);
    let mut txt: BTreeMap<(usize, usize), String> = BTreeMap::new();
    for c in &t.cells {
        let x = c.ls.iter().map(|l| l.t.to_string()).collect::<Vec<_>>().join(" ");
        let x = strip(&x);
        if !x.is_empty() {
            txt.insert((c.r, c.c), x.to_string());
        }
    }
    let fill = 1.0 - holes as f64 / std::cmp::max(1, nc * t.nr) as f64;
    t.holes = 1.0 - fill;
    if g.rows.iter().filter(|r| is_toc_row(&r.1.iter().map(|s| s.t.to_string()).collect::<Vec<_>>().join(" "))).count() >= 2 || fill < 0.5 {
        return false;
    }
    let ent: Vec<Vec<String>> = (0..nc).map(|c| txt.iter().filter(|(k, _)| k.1 == c && k.0 >= nh).map(|(_, x)| x.clone()).collect()).collect();
    if ent[0].is_empty() || ent.iter().filter(|v| !v.is_empty()).count() < 2 {
        return false;
    }
    let drawn = how == "rule" || how == "fill";
    let share = |v: &[String], f: &dyn Fn(&str) -> bool| v.iter().filter(|x| f(x)).count() as f64 / 1.0;
    let lists: Vec<usize> = (0..nc).filter(|&c| !ent[c].is_empty() && share(&ent[c], &|x| pyre::is_match(LIST, x) || list_marker(x).is_some()) >= 0.7 * ent[c].len() as f64).collect();
    let mark = |x: &str| pyre::is_match(MARK, x);
    let marks: Vec<usize> = (0..nc)
        .filter(|&c| {
            !ent[c].is_empty() && c + 1 < nc && share(&ent[c], &|x| mark(x) || strip(&list_marker(&format!("{} x", x)).unwrap_or_default()) == x) >= 0.7 * ent[c].len() as f64 && !signs_of(&ent[c + 1])
        })
        .collect();
    let (l0, m0) = (lists.contains(&0), marks.contains(&0));
    if m0 && (nc == 2 && lists.iter().any(|c| *c > 0) || nh == 0 || txt.get(&(0, 0)).map_or(true, |x| mark(x))) {
        return false;
    }
    if lists.len() >= 2 && !cap || l0 && nc == 2 && !signs_of(&ent[1]) || !drawn && m0 || marks.len() >= 2 || l0 && ent[0].iter().all(|x| BULLETS.contains(first_ch(x).unwrap())) {
        return false;
    }
    if share(&ent[0], &|x| pyre::is_match(CLAUSE, x)) >= 0.6 * ent[0].len() as f64 && (nc == 2 || how.is_empty()) && med_len(&ent[1]) > 12.0 {
        return false;
    }
    let form = super::xmain::hcx("pdftocform");
    if !cap && form && only_labels(&(0..t.nr).map(|r| txt.range((r, 0)..(r + 1, 0)).map(|(_, x)| x.clone()).collect()).collect::<Vec<Vec<String>>>()) {
        return false;
    }
    let nall = txt.len() as f64;
    let lastc = &ent[nc - 1];
    let eq = |x: &str| pyre::is_match(EQNUM, x);
    if share(lastc, &|x| eq(x) || eq(split_ws(x).last().unwrap())) >= pmax(1.0, 0.5 * lastc.len() as f64) && !drawn {
        return false;
    }
    let math = |x: &str| {
        x.chars().any(|c| "=\u{2202}\u{222b}\u{222e}\u{2211}\u{220f}\u{221a}\u{2207}\u{2264}\u{2265}\u{221e}\u{2208}\u{27e8}\u{27e9}\u{fe00}\u{fe01}\u{fe37}\u{fe38}".contains(c) || ('\u{239b}'..='\u{23b3}').contains(&c) || ('\u{1d400}'..='\u{1d7ff}').contains(&c))
    };
    if txt.values().filter(|x| math(x)).count() as f64 > 0.25 * nall && !cap {
        return false;
    }
    let arrow = |x: &str| {
        x.chars().all(|c| {
            isspace(c)
                || ('\u{2190}'..='\u{21ff}').contains(&c)
                || c == '\u{2794}'
                || ('\u{2798}'..='\u{27be}').contains(&c)
                || c == '\u{25b6}'
                || c == '\u{25ba}'
                || ('\u{27f0}'..='\u{27ff}').contains(&c)
                || ('\u{2b05}'..='\u{2b07}').contains(&c)
                || ('\u{e0e0}'..='\u{e0ff}').contains(&c)
        })
    };
    if txt.values().filter(|x| arrow(x)).count() as f64 >= pmax(2.0, 0.08 * nall) {
        return false;
    }
    if share(&ent[0], &|x| cap_match(x)) >= pmax(3.0, 0.7 * ent[0].len() as f64) || nc == 2 && share(&ent[1], &|x| pyre::is_match(SPAN, x)) >= pmax(3.0, 0.6 * ent[1].len() as f64) {
        return false;
    }
    if !drawn && !cap && !ent[1..nc - 1].iter().flatten().any(|x| figure(x)) {
        let last: Vec<&String> = txt.iter().filter(|(k, _)| k.1 == nc - 1 && k.0 >= nh && (!form || txt.range((k.0, 0)..(k.0, nc - 1)).next().is_some())).map(|(_, x)| x).collect();
        let n: Vec<i64> = last.iter().filter(|x| x.chars().all(isdecimal_c) && clen(x) <= 4).map(|x| dec_int(x)).collect();
        if n.len() as f64 >= 0.75 * last.len() as f64 && n.len() >= 3 && n.windows(2).filter(|p| p[1] >= p[0]).count() as f64 >= 0.8 * (n.len() as f64 - 1.0) && n[n.len() - 1] > n[0] {
            return false;
        }
    }
    let over: Vec<&Cell> = t.cells.iter().filter(|c| c.r >= nh && c.cs >= 2 && !c.hole).collect();
    let sentence = |c: &Cell| -> bool {
        let Some(x) = txt.get(&(c.r, c.c)) else { return false };
        low1(x) || clen(x) > 45 && (c.c > 0 || c.c + c.cs < nc || ".,;".contains(last_ch(x).unwrap()) || clen(x) > 110)
    };
    if over.iter().any(|c| sentence(c)) || over.len() as f64 > pmax(1.0, 0.45 * nb as f64) {
        return false;
    }
    if (0..nc).filter(|&c| ((ent[c].len() + over.iter().filter(|q| q.c < c && c < q.c + q.cs).count()) as f64) < pmax(2.0, 0.08 * nb as f64)).count() as f64 >= pmax(1.0, 0.5 * nc as f64) {
        return false;
    }
    let low = (0..nc).filter(|&c| !ent[c].is_empty() && share(&ent[c], &low1) > 0.5 * ent[c].len() as f64 && med_len(&ent[c]) > 14.0).count();
    if low >= 2 && !drawn && !cap {
        return false;
    }
    for v in &ent[1..] {
        if v.len() >= 4
            && med_len(v) > 20.0
            && v.windows(2).filter(|p| low1(&p[1]) && !last_ch(&p[0]).map_or(true, |c| ".;:!?".contains(c))).count() as f64 >= 0.5 * (v.len() as f64 - 1.0)
            && !low1(&v[0])
        {
            return false;
        }
    }
    let figs = (1..nc).filter(|&c| ent[c].len() >= 2 && share(&ent[c], &|x| figure(x) || qty(x)) >= 0.6 * ent[c].len() as f64).count();
    if !cap && !drawn && share(&ent[0], &figure) >= 0.6 * ent[0].len() as f64 && fill < 0.8 {
        return false;
    }
    let mut al = vec![];
    for c in 0..nc {
        let b: Vec<Bb> = t.cells.iter().filter(|q| q.c == c && q.cs == 1 && q.r >= nh && !q.hole).map(|q| q.b).collect();
        if b.len() >= 2 {
            let fs: [fn(&Bb) -> f64; 3] = [|q| q[0], |q| q[2], |q| (q[0] + q[2]) / 2.0];
            al.push(fmax(fs.iter().map(|f| b.iter().map(|p| b.iter().filter(|q| (f(q) - f(p)).abs() <= 1.5).count()).max().unwrap() as f64 / b.len() as f64)));
        }
    }
    let align = if al.is_empty() { 0.0 } else { psum(&al) / al.len() as f64 };
    let lng = (0..nc).filter(|&c| !ent[c].is_empty() && med_len(&ent[c]) > 60.0).count() as i32;
    let mut signs = cap as i32 + drawn as i32 + (how == "bold") as i32 + (figs > 0) as i32 + (nb >= 4 && align >= 0.9 && fill >= 0.85) as i32 + (nrules >= 2) as i32;
    if figs == 0 && !cap && !drawn && !t.seen && g.l.iter().filter(|d| d.len() == nc).count() as f64 >= 0.9 * g.l.len() as f64 {
        signs -= 1;
    }
    let many: Vec<&Vec<usize>> = bands.iter().filter(|b| b.len() >= 2).collect();
    if nc >= 3
        && align >= 0.8
        && many.len() >= 2
        && (t.seen && !drawn || many.len() as f64 >= 0.5 * nb as f64 && bands.iter().all(|b| g.l[b[0]].len() == nc) && many.iter().any(|b| b.iter().any(|&i| g.l[i].len() < nc)))
    {
        signs += 1;
    }
    let mut s = -3.0;
    s += std::cmp::min(nb, 6) as f64 * 0.35 + std::cmp::min(nc - 2, 3) as f64 * 0.8;
    s += if align < 1.0 { 2.0 * (align - 0.7) / 0.3 } else { 2.0 };
    s += 2.0 * (fill - 0.7) / 0.3;
    s += match how {
        "rule" | "fill" => 2.0,
        "bold" => 1.2,
        "figures" => 0.6,
        _ => 0.0,
    };
    s += std::cmp::min(figs, 2) as f64 * 0.9;
    s += if cap { 1.6 } else { 0.0 };
    s += if nrules >= 2 { 0.8 } else { 0.0 };
    s -= 0.8 * std::cmp::max(0, lng - (nc > 2) as i32) as f64;
    s >= 1.5 && signs >= 2 && (nb >= 3 || signs >= 3 || cap && drawn)
}
fn caption(segs: &[Sg], b: &Bb, sz: f64) -> bool {
    segs.iter().any(|s| {
        let q = &s.b;
        let (u, d) = (b[1] - q[3], q[1] - b[3]);
        pmin(q[2], b[2] + 40.0) - pmax(q[0], b[0] - 40.0) > 0.0 && (0.0 <= u && u <= 3.5 * sz || 0.0 <= d && d <= 2.5 * sz) && cap_match(&s.t)
    })
}
fn broken_rules(edges: &[Ed], bb: &Bb) -> Option<f64> {
    let mut es: Vec<Ed> = edges.iter().filter(|e| bb[1] - 12.0 <= e.0 && e.0 <= bb[3] + 12.0 && e.2 > bb[0] && e.1 < bb[2]).copied().collect();
    es.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let mut ys: Vec<Ed> = vec![];
    for (y, a, b) in es {
        match ys.iter_mut().rev().find(|v| (v.0 - y).abs() <= 1.2 && a <= v.2 + 2.0 && b >= v.1 - 2.0) {
            Some(k) => {
                k.1 = pmin(k.1, a);
                k.2 = pmax(k.2, b);
            }
            None => ys.push((y, a, b)),
        }
    }
    if ys.len() < 4 {
        return None;
    }
    let mut ends: Vec<f64> = ys.iter().map(|v| roundn(v.2, 1)).collect();
    ends.sort_by(|a, b| cmp(*a, *b));
    ends.dedup();
    let w = bb[2] - bb[0];
    for x in ends {
        let l: Vec<&Ed> = ys.iter().filter(|v| v.2 <= x + 1.0).collect();
        let r: Vec<&Ed> = ys.iter().filter(|v| v.1 >= x + 5.0).collect();
        if l.len() < 2 || r.len() < 2 || l.len() + r.len() < ys.len() || !(bb[0] + 0.2 * w < x && x < bb[2] - 0.2 * w) {
            continue;
        }
        let ends_of = |v: &[&Ed]| (fmin(v.iter().map(|e| e.1)), fmax(v.iter().map(|e| e.2)));
        let ((a, b), (c, d)) = (ends_of(&l), ends_of(&r));
        let fills = |v: &[&Ed], z: f64| v.iter().filter(|e| e.2 - e.1 >= 0.9 * z).count() >= 2;
        if a <= bb[0] + 12.0 && d >= bb[2] - 12.0 && fills(&l, b - a) && fills(&r, d - c) {
            return Some((b + c) / 2.0);
        }
    }
    None
}
fn boxes_apart(t: &Tab, edges_v: &[Edge], sz: f64) -> bool {
    let b = &t.b;
    let mut ext: BTreeMap<usize, (f64, f64)> = BTreeMap::new();
    for c in t.cells.iter().filter(|c| !c.hole && c.cs == 1) {
        let e = ext.entry(c.c).or_insert((1e9, -1e9));
        *e = (pmin(e.0, c.b[0]), pmax(e.1, c.b[2]));
    }
    let v: Vec<(f64, f64)> = ext.into_values().collect();
    let mut n = 0;
    for p in v.windows(2) {
        let xs = edges_v.iter().filter(|e| pmin(e.bottom, b[3]) - pmax(e.top, b[1]) >= 1.5 * sz && p[0].1 - 4.0 <= e.x0 && e.x0 <= p[1].0 + 4.0).map(|e| (e.x0 + e.x1) / 2.0);
        let (lo, hi) = xs.fold((f64::INFINITY, f64::NEG_INFINITY), |m, x| (pmin(m.0, x), pmax(m.1, x)));
        n += (hi - lo >= 3.0) as usize;
    }
    n as f64 >= pmax(1.0, 0.6 * (v.len() as f64 - 1.0))
}
pub type Art = (bool, Bb, bool);
fn is_drawn(bb: &Bb, art: &[Art], zone: &[Rw]) -> bool {
    let mut rects: Vec<&Bb> = vec![];
    for (k, b, f) in art {
        if pmin(b[2], bb[2]) - pmax(b[0], bb[0]) <= 1.0 || pmin(b[3], bb[3]) - pmax(b[1], bb[1]) <= 1.0 {
            continue;
        }
        if b[0] <= bb[0] - 3.0 && b[2] >= bb[2] + 3.0 && b[1] <= bb[1] - 3.0 && b[3] >= bb[3] + 3.0 {
            continue;
        }
        if *k {
            return true;
        }
        if b[3] - b[1] <= 2.5 || !f {
            continue;
        }
        if b[2] - b[0] <= 2.5 {
            return true;
        }
        rects.push(b);
    }
    if rects.is_empty() {
        return false;
    }
    let text: Vec<&&Bb> = rects.iter().filter(|b| zone.iter().flat_map(|r| r.segs.iter()).any(|s| { let m = mid(&s.b); b[1] < m && m < b[3] && b[0] - 2.0 <= s.b[0] && s.b[0] <= b[2] })).collect();
    rects.iter().any(|b| !text.iter().any(|q| q[1] <= b[1] + 2.0 && q[3] >= b[3] - 2.0))
}

#[derive(Clone, Copy, PartialEq)]
enum Ok_ {
    Any,
    Across,
    Inside,
}
fn bits(b: &Bb) -> [u64; 4] {
    [b[0].to_bits(), b[1].to_bits(), b[2].to_bits(), b[3].to_bits()]
}
struct Find<'a> {
    sig: u64,
    none: &'a mut HashSet<u64>,
    cx: &'a mut Ctx,
    w: f64,
    h: f64,
    body: f64,
    edges: Vec<Ed>,
    edges_v: &'a [Edge],
    fills: Vec<Bb>,
    art: &'a [Art],
    free: Vec<Sg>,
    cols: Cols,
    gl: Vec<(f64, f64)>,
    out: Vec<Tab>,
    used: HashSet<usize>,
    parts: HashMap<usize, Vec<usize>>,
}
impl<'a> Find<'a> {
    fn ids(&self, v: impl Iterator<Item = usize>) -> HashSet<usize> {
        v.flat_map(|i| self.parts.get(&i).cloned().unwrap_or_else(|| vec![i])).collect()
    }
    fn build(&mut self, rows: &[Rw], x1: f64, cap: bool) -> Option<Tab> {
        let mut h = std::collections::hash_map::DefaultHasher::new();
        (self.sig, cap, x1.to_bits(), rows.len()).hash(&mut h);
        for r in rows {
            (r.segs.len(), bits(&r.b)).hash(&mut h);
            for s in &r.segs {
                (bits(&s.b), s.sz.to_bits(), s.w.to_bits(), s.ch.first(), s.ch.len()).hash(&mut h);
                s.t.hash(&mut h);
            }
        }
        let k = h.finish();
        if self.none.contains(&k) {
            return None;
        }
        let t = build(self.cx, rows, x1, self.body, &self.edges, &self.fills, cap);
        if t.is_none() {
            self.none.insert(k);
        }
        t
    }
    fn cap(&self, z: &[Rw]) -> bool {
        caption(&self.free, &ubr(z), self.body)
    }
    fn accept(&self, ok: Ok_, t: &Tab) -> bool {
        match ok {
            Ok_::Any => true,
            Ok_::Across => self.gl.iter().any(|(a, c)| t.b[0] < a - 3.0 && t.b[2] > c + 3.0) && !self.text_beside(t),
            Ok_::Inside => !self.goes_over(t),
        }
    }
    fn take(&mut self, zone: &[Rw], x0: f64, x1: f64, ok: Ok_, depth: usize) {
        let bb = ubr(zone);
        if let Some(x) = if depth < 3 { broken_rules(&self.edges, &bb) } else { None } {
            for side in [false, true] {
                let z = rows_of_segs(&zone.iter().flat_map(|r| r.segs.iter()).filter(|s| ((s.b[0] + s.b[2]) / 2.0 > x) == side).cloned().collect::<Vec<_>>());
                if z.len() >= 3 {
                    self.take(&z, if side { x } else { x0 }, if side { x1 } else { x }, Ok_::Any, 3);
                }
            }
            return;
        }
        if is_drawn(&bb, self.art, zone) {
            return;
        }
        let t = self.build(zone, x1, caption(&self.free, &bb, self.body));
        let g: Vec<f64> = zone.windows(2).map(|p| p[1].b[1] - p[0].b[3]).collect();
        let k = (1..g.len()).fold(0, |m, i| if g[i] > g[m] { i } else { m });
        let mut sg = g.clone();
        sg.sort_by(|a, b| cmp(*a, *b));
        if g[k] > 1.5 * sg[sg.len() / 2] + 0.3 * self.body && t.as_ref().map_or(true, |t| t.holes > 0.12 || ok != Ok_::Any) && depth < 3 && zone.len() >= 5 {
            let part: Vec<&[Rw]> = [&zone[..k + 1], &zone[k + 1..]].into_iter().filter(|z| z.len() >= 3).collect();
            let ts: Vec<Tab> = part.iter().filter_map(|z| self.build(z, x1, self.cap(z))).collect();
            if !ts.is_empty() && t.as_ref().map_or(true, |t| ts.iter().map(|q| q.nc).max().unwrap() > t.nc || psum(&ts.iter().map(|q| q.holes).collect::<Vec<_>>()) / (ts.len() as f64) < 0.5 * t.holes) {
                for z in part {
                    self.take(z, x0, x1, ok, depth + 1);
                }
                return;
            }
        }
        let Some(mut t) = t else { return };
        if boxes_apart(&t, self.edges_v, self.body) {
            return;
        }
        if self.w > self.h && t.body_rows().iter().filter(|v| fmin(v.iter().map(|c| c.b[1])) > self.h * 11.0 / 12.0).count() as f64 >= t.nr as f64 / 3.0 {
            return;
        }
        if self.accept(ok, &t) {
            t.ids = self.ids(t.segs.iter().map(|s| s.id));
            self.used.extend(t.ids.iter().copied());
            self.out.push(t);
        }
    }
    fn text_beside(&self, t: &Tab) -> bool {
        let mut ext: BTreeMap<usize, Vec<&Cell>> = BTreeMap::new();
        for c in t.cells.iter().filter(|c| !c.hole && c.cs == 1 && c.r >= t.nh) {
            ext.entry(c.c).or_default().push(c);
        }
        let mut inside: BTreeMap<usize, Vec<(f64, &Vec<&Cell>)>> = BTreeMap::new();
        for v in ext.values() {
            let (a, b) = (fmin(v.iter().map(|c| c.b[0])), fmax(v.iter().map(|c| c.b[2])));
            for (m, (p, q)) in self.cols.iter().enumerate() {
                if a >= p - 6.0 && b <= q + 6.0 {
                    inside.entry(m).or_default().push((b - a, v));
                }
            }
        }
        let full = inside.iter().any(|(m, v)| {
            v.len() == 1
                && v[0].0 >= 0.8 * (self.cols[*m].1 - self.cols[*m].0)
                && median(&v[0].1.iter().flat_map(|c| c.ls.iter()).map(|l| clen(&l.t) as f64).collect::<Vec<_>>(), 0.0) >= 18.0
        });
        full && inside.values().any(|v| v.len() >= 2)
    }
    fn goes_over(&self, t: &Tab) -> bool {
        let (b, cols) = (&t.b, &self.cols);
        let Some(k) = cols.iter().position(|(p, q)| b[0] < *q && b[2] > *p) else { return false };
        let ys: BTreeSet<i64> = t.cells.iter().filter(|c| !c.hole).map(|c| round0(c.b[1])).collect();
        for m in [k.wrapping_sub(1), k + 1] {
            if m >= cols.len() {
                continue;
            }
            let side: Vec<&Sg> = self.free.iter().filter(|s| { let y = mid(&s.b); s.b[0] >= cols[m].0 - 12.0 && s.b[2] <= cols[m].1 + 12.0 && b[1] - 2.0 <= y && y <= b[3] + 2.0 }).collect();
            let hit: Vec<&Sg> = ys
                .iter()
                .filter_map(|y| side.iter().filter(|s| (s.b[1] - *y as f64).abs() <= 1.2).copied().reduce(|m, s| if s.b[0] < m.b[0] { s } else { m }))
                .collect();
            if ys.len() >= 4 && hit.len() as f64 >= 0.75 * ys.len() as f64 {
                let f = |s: &Sg| data(split_ws(&s.t)[0]) || figure(&s.t);
                let n = if m == k + 1 {
                    hit.iter().filter(|s| f(s)).count()
                } else {
                    t.body_rows().iter().filter(|v| f(&v.iter().copied().reduce(|m, c| if c.b[0] < m.b[0] { c } else { m }).unwrap().ls[0])).count()
                };
                if n as f64 >= 0.6 * hit.len() as f64 {
                    return true;
                }
            }
        }
        false
    }
    fn over_break(&mut self, ps: &[Sg], nx: &[Sg], a: f64, b: f64, x2: f64) -> bool {
        let h = self.h;
        let za = zones(self.cx, &rows_of_segs(ps), &[(a, b)], self.body, h);
        let zb = zones(self.cx, &rows_of_segs(nx), &[(x2, x2 + b - a)], self.body, h);
        if za.is_empty() || zb.is_empty() {
            return false;
        }
        let (z, y) = (&za[za.len() - 1], &zb[0]);
        let (end, top) = (z[z.len() - 1].b[3], y[0].b[1]);
        let hi = fmin(ps.iter().map(|q| q.b[1])) - 3.0;
        if ps.iter().any(|s| s.b[1] > end + 1.0 && s.b[3] < h * 11.0 / 12.0) || nx.iter().any(|s| s.b[3] < top - 1.0 && s.b[1] > h / 12.0 && s.b[0] >= x2 - 3.0 && s.b[1] > hi) {
            return false;
        }
        let Some(one) = self.build(z, b, self.cap(z)) else { return false };
        if self.goes_over(&one) {
            return false;
        }
        let dx = x2 - a;
        let mut step: Vec<f64> = z.windows(2).map(|p| p[1].b[1] - p[0].b[1]).collect();
        step.sort_by(|a, b| cmp(*a, *b));
        let lz = &z[z.len() - 1].b;
        let dy = end + pmax(2.0, step[step.len() / 2] - (lz[3] - lz[1])) - top;
        let line = |r: &Rw| r.segs.iter().map(|s| s.t.to_string()).collect::<Vec<_>>().join(" ");
        let head: Vec<String> = z.iter().take(6).map(line).collect();
        let mut nh = 0;
        while nh < std::cmp::min(4, y.len()) && head.contains(&line(&y[nh])) {
            nh += 1;
        }
        let mut rows: Vec<Rw> = vec![];
        let mut of: Vec<Vec<usize>> = vec![];
        for r in &y[nh..] {
            let mut segs = vec![];
            for s in &r.segs {
                let v = s.v.copy();
                let nb = [s.b[0] - dx, s.b[1] + dy, s.b[2] - dx, s.b[3] + dy];
                v.setk("bbox", bbt(nb));
                let ch: Vec<usize> = s
                    .ch
                    .iter()
                    .map(|&i| {
                        let mut c = self.cx.c(i).clone();
                        c.x0 -= dx;
                        c.x1 -= dx;
                        c.top += dy;
                        c.bottom += dy;
                        self.cx.push(c)
                    })
                    .collect();
                if !ch.is_empty() {
                    v.setk("_chars", idx_list(&ch));
                }
                segs.push(Sg::new(&v));
            }
            if segs.len() < 2 && segs.iter().any(|s| one.cuts.iter().any(|c| s.b[0] < c - 1.0 && s.b[2] > c + 1.0)) {
                break;
            }
            of.push(r.segs.iter().map(|s| s.id).collect());
            let bb = ub(segs.iter());
            rows.push(Rw { y: r.y + dy, segs, b: bb });
        }
        for n in (1..=rows.len()).rev() {
            let mut all = z.clone();
            all.extend(rows[..n].iter().cloned());
            let Some(mut t) = self.build(&all, b, true) else { continue };
            if t.nc != one.nc || t.nr <= one.nr || fmax(t.cuts.iter().zip(&one.cuts).map(|(p, q)| (p - q).abs())) > 1.2 * self.body {
                continue;
            }
            let low = fmax(t.segs.iter().map(|s| s.b[3]));
            if n < rows.len() && low >= rows[n].b[1] - 0.5 {
                return false;
            }
            t.b = one.b;
            let back: std::collections::HashMap<usize, usize> = rows[..n].iter().zip(&of).flat_map(|(r, o)| r.segs.iter().map(|s| s.id).zip(o.iter().copied())).collect();
            t.ids = self.ids(t.segs.iter().map(|s| *back.get(&s.id).unwrap_or(&s.id)).chain(y[..nh].iter().flat_map(|r| r.segs.iter()).map(|s| s.id)));
            self.used.extend(t.ids.iter().copied());
            self.out.push(t);
            for w in &za[..za.len() - 1] {
                self.take(w, a, b, Ok_::Inside, 0);
            }
            return true;
        }
        false
    }
    fn run(&mut self) {
        let (h, body, w) = (self.h, self.body, self.w);
        let cols = self.cols.clone();
        let parts: Vec<(f64, f64, Vec<Sg>)>;
        if !cols.is_empty() {
            let nk = cols.len();
            let gl = self.gl.clone();
            let rows = rows_of_segs(&self.free.iter().filter(|s| s.b[0] >= cols[0].0 - 12.0 && s.b[2] <= cols[nk - 1].1 + 12.0).cloned().collect::<Vec<_>>());
            for z in zones(self.cx, &rows, &cols, body, h) {
                let over = |b: &Bb| gl.iter().any(|(a, c)| b[0] < a - 3.0 && b[2] > c + 3.0);
                let zb = ubr(&z);
                let n = z.iter().any(|r| r.segs.iter().any(|s| over(&s.b)));
                let f = self.fills.iter().any(|q| q[1] >= zb[1] - 6.0 && q[3] <= zb[3] + 6.0 && over(q)) || self.edges.iter().any(|e| zb[1] < e.0 && e.0 < zb[3] && gl.iter().any(|(a, c)| e.1 < a - 3.0 && e.2 > c + 3.0));
                let both = z.iter().filter(|r| cols.iter().filter(|(a, b)| r.segs.iter().any(|s| a - 3.0 <= s.b[0] && s.b[0] <= *b)).count() >= 2).count() as f64 >= pmax(3.0, 0.8 * z.len() as f64);
                if !n && !f && both {
                    let mut hit = 0;
                    for (a, b) in &cols {
                        let q = rows_of_segs(&z.iter().flat_map(|r| r.segs.iter()).filter(|s| a - 6.0 <= s.b[0] && s.b[2] <= b + 6.0).cloned().collect::<Vec<_>>());
                        if let Some(t) = if q.len() >= 3 { self.build(&q, *b, false) } else { None } {
                            let lab: Vec<bool> = t.body_rows().iter().map(|v| figure(&v[0].ls[0].t)).collect();
                            hit += ((lab.iter().filter(|x| **x).count() as f64) < 0.5 * lab.len() as f64) as i32;
                        }
                    }
                    if hit >= 2 {
                        continue;
                    }
                }
                if n || f || both {
                    self.take(&z, cols[0].0, cols[nk - 1].1, Ok_::Across, 0);
                }
            }
            let mut m = vec![cols[0].0 - 24.0];
            m.extend(gl.iter().map(|(p, q)| (p + q) / 2.0));
            m.push(w);
            parts = (0..nk)
                .map(|k| {
                    let r = if k + 1 < nk { cols[k + 1].0 - 2.0 } else { w };
                    (cols[k].0, cols[k].1, self.free.iter().filter(|s| m[k] <= s.b[0] && s.b[0] < m[k + 1] && s.b[2] <= r).cloned().collect())
                })
                .collect();
        } else if !self.free.is_empty() {
            let mut xs: Vec<f64> = self.free.iter().map(|s| s.b[0]).collect();
            xs.sort_by(|a, b| cmp(*a, *b));
            let x0 = xs.windows(2).find(|p| p[1] - p[0] <= 2.0).map_or(xs[0], |p| p[0]);
            parts = vec![(x0, fmax(self.free.iter().map(|s| s.b[2])), self.free.clone())];
        } else {
            return;
        }
        for (k, (a, b, p)) in parts.iter().enumerate() {
            let left = |v: &[Sg], me: &Self| -> Vec<Sg> { v.iter().filter(|s| me.parts.get(&s.id).map_or(!me.used.contains(&s.id), |q| !q.iter().any(|i| me.used.contains(i)))).cloned().collect() };
            let ps = left(p, self);
            if k + 1 < cols.len() {
                let nx = left(&parts[k + 1].2, self);
                if self.over_break(&ps, &nx, *a, *b, parts[k + 1].0) {
                    continue;
                }
            }
            for z in zones(self.cx, &rows_of_segs(&ps), &[(*a, *b)], body, h) {
                self.take(&z, *a, *b, if cols.is_empty() { Ok_::Any } else { Ok_::Inside }, 0);
            }
        }
    }
}
#[allow(clippy::too_many_arguments)]
pub fn find_tables(cx: &mut Ctx, segs: &[V], w: f64, h: f64, body: f64, objs: &[Obj], edges_h: &[Edge], edges_v: &[Edge], art: &[Art], skip: &[Bb], none: &mut HashSet<u64>) -> Vec<Tab> {
    let free: Vec<Sg> = segs
        .iter()
        .filter(|s| !s.tr("rotated"))
        .map(Sg::new)
        .filter(|s| {
            let m = mid(&s.b);
            !strip(&s.t).is_empty() && !skip.iter().any(|b| b[0] - 2.0 <= s.b[0] && s.b[2] <= b[2] + 2.0 && b[1] - 1.0 <= m && m <= b[3] + 1.0)
        })
        .collect();
    let cols = page_cols(&free, free.len(), w, false).unwrap_or_default();
    let (free, parts) = if super::xmain::hcx("pdfscripts") { join_scripts(free) } else { (free, HashMap::new()) };
    let mut edges: Vec<Ed> = edges_h.iter().map(|e| (e.top, e.x0, e.x1)).collect();
    if !edges.is_empty() {
        let mut at: Vec<(f64, f64, f64, f64)> = free.iter().map(|s| (mid(&s.b), s.b[0], s.b[2], 0.22 * (s.b[3] - s.b[1]))).collect();
        at.sort_by(|a, b| a.partial_cmp(b).unwrap());
        edges.retain(|&(y, a, b)| {
            let k = at.partition_point(|m| m.0 < y - 6.0);
            !at[k..].iter().take_while(|m| m.0 <= y + 6.0).any(|m| (m.0 - y).abs() <= m.3 && m.1 - 3.0 <= a && b <= m.2 + 3.0)
        });
    }
    let fills: Vec<Bb> = objs.iter().filter(|o| o.fill && !o.white && o.b[3] - o.b[1] >= 4.0 && o.b[2] - o.b[0] >= 8.0).map(|o| o.b).collect();
    let gl = if cols.is_empty() { vec![] } else { cols.windows(2).map(|p| (p[0].1, p[1].0)).collect() };
    let mut hs = std::collections::hash_map::DefaultHasher::new();
    for e in &edges {
        [e.0.to_bits(), e.1.to_bits(), e.2.to_bits()].hash(&mut hs);
    }
    edges.len().hash(&mut hs);
    for q in &fills {
        bits(q).hash(&mut hs);
    }
    let mut f = Find { sig: hs.finish(), none, cx, w, h, body, edges, edges_v, fills, art, free, cols, gl, out: vec![], used: HashSet::new(), parts };
    f.run();
    f.out
}

struct Lc {
    r: i64,
    c: i64,
    ls: Vec<(Bb, Rc<str>)>,
}
fn lines_t(t: &Tab) -> Vec<Lc> {
    t.cells.iter().map(|c| Lc { r: c.r as i64, c: c.c as i64, ls: c.ls.iter().filter(|l| !strip(&l.t).is_empty()).map(|l| (l.b, l.t.clone())).collect() }).collect()
}
fn lines_v(t: &V) -> Vec<Lc> {
    t.gl("cells")
        .iter()
        .map(|c| Lc { r: gi(c, "r"), c: gi(c, "c"), ls: super::xg::lines_of(c).iter().map(|l| (l.bx("bbox"), l.st("text"))).filter(|l| !strip(&l.1).is_empty()).collect() })
        .collect()
}
fn quality(t: &[Lc]) -> f64 {
    let (mut bad, mut n, mut let_) = (0.0, 0usize, 0usize);
    let low = |l: &(Bb, Rc<str>)| low1(strip(&l.1));
    let mut first: BTreeMap<i64, (usize, usize)> = BTreeMap::new();
    for c in t.iter().filter(|c| !c.ls.is_empty() && c.r != 0) {
        let e = first.entry(c.c).or_default();
        e.0 += low(&c.ls[0]) as usize;
        e.1 += 1;
    }
    let up: std::collections::HashMap<(i64, i64), Option<char>> = t.iter().filter(|c| !c.ls.is_empty()).map(|c| ((c.r, c.c), last_ch(strip(&c.ls[c.ls.len() - 1].1)))).collect();
    for c in t {
        n += 1;
        let ls = &c.ls;
        if ls.is_empty() {
            bad += 0.4;
            continue;
        }
        let_ += ls.iter().map(|l| l.1.chars().filter(|c| *c != ' ').count()).sum::<usize>();
        let mut fused = (0..ls.len()).any(|i| (i + 1..ls.len()).any(|j| { let (a, b) = (&ls[i].0, &ls[j].0); v_overlap(a, b) > 0.5 * pmin(a[3] - a[1], b[3] - b[1]) }));
        for l in ls {
            if fused {
                break;
            }
            let w = split_ws(&l.1);
            fused = w.len() >= 2 && {
                let d: Vec<bool> = w.iter().map(|x| data(x)).collect();
                d.iter().filter(|x| **x).count() >= 2 && w.iter().zip(&d).all(|(x, d)| *d || !x.chars().any(isalpha))
            };
        }
        if fused || ls.iter().filter(|l| figure(&l.1)).count() >= 2 {
            bad += 1.5;
        } else if c.r > 1 && low(&ls[0]) && first.get(&c.c).map_or(false, |e| e.0 as f64 <= 0.6 * e.1 as f64) && !up.get(&(c.r - 1, c.c)).copied().unwrap_or(Some('.')).map_or(true, |x| ".;:".contains(x)) {
            bad += 0.8;
        }
    }
    pmax(0.0, 1.0 - bad / std::cmp::max(1, n) as f64) * let_ as f64
}
pub fn referee(new: Vec<Tab>, old: &[V]) -> (Vec<Tab>, Vec<bool>) {
    let (ln, lo): (Vec<Vec<Lc>>, Vec<Vec<Lc>>) = (new.iter().map(lines_t).collect(), old.iter().map(lines_v).collect());
    let key = |t: &Vec<Lc>| -> HashSet<(i64, i64)> { t.iter().flat_map(|c| c.ls.iter()).map(|l| (round0(l.0[0]), round0(l.0[1]))).collect() };
    let (kn, ko): (Vec<_>, Vec<_>) = (ln.iter().map(key).collect(), lo.iter().map(key).collect());
    let nn = new.len();
    let mut comp: Vec<usize> = (0..nn + old.len()).collect();
    fn root(comp: &[usize], mut a: usize) -> usize {
        while comp[a] != a {
            a = comp[a];
        }
        a
    }
    for (i, a) in kn.iter().enumerate() {
        for (j, b) in ko.iter().enumerate() {
            if a.intersection(b).take(2).count() >= 2 {
                let (p, q) = (root(&comp, i), root(&comp, nn + j));
                comp[p] = q;
            }
        }
    }
    let mut groups: Vec<(usize, Vec<usize>)> = vec![];
    for i in 0..comp.len() {
        let r = root(&comp, i);
        match groups.iter_mut().find(|g| g.0 == r) {
            Some(g) => g.1.push(i),
            None => groups.push((r, vec![i])),
        }
    }
    let mut keep_o = vec![true; old.len()];
    let mut new: Vec<Option<Tab>> = new.into_iter().map(Some).collect();
    let mut keep_n = vec![];
    for (_, g) in groups {
        let (a, b): (Vec<usize>, Vec<usize>) = g.into_iter().partition(|i| *i < nn);
        let mut na = true;
        if !a.is_empty() && !b.is_empty() {
            let va = psum(&a.iter().map(|&i| quality(&ln[i])).collect::<Vec<_>>());
            let vb = psum(&b.iter().map(|&i| quality(&lo[i - nn])).collect::<Vec<_>>());
            if va > 1.005 * vb {
                for i in b {
                    keep_o[i - nn] = false;
                }
            } else {
                na = false;
            }
        }
        if na {
            keep_n.extend(a.into_iter().filter_map(|i| new[i].take()));
        }
    }
    (keep_n, keep_o)
}

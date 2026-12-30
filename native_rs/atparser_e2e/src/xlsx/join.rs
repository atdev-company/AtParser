// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use crate::bail;
use super::layout::{BBox, BoldMap, Cell, Cells, Merge, PSet, Pos};
use crate::rxe::Rx;
use crate::util::*;
use crate::val::*;
use std::cell::{Cell as SCell, RefCell};
use std::collections::{BTreeSet, HashMap, HashSet};
use std::rc::Rc;

macro_rules! re {
    ($f:ident, $p:expr, $fl:expr) => {
        pub fn $f() -> &'static Rx {
            static R: std::sync::OnceLock<Rx> = std::sync::OnceLock::new();
            R.get_or_init(|| Rx::new(&$p, $fl))
        }
    };
}
pub const MARK: &str = "(?:[⁰¹²³⁴-⁹][⁰¹²³⁴-⁹⁺⁻,; ]*)?";

fn ci(p: &str) -> String {
    let mut o = String::new();
    let mut cls = false;
    for c in p.chars() {
        match c {
            '[' => cls = true,
            ']' => cls = false,
            _ => {}
        }
        if c.is_ascii_alphabetic() {
            if !cls {
                o.push('[');
            }
            o.push(c.to_ascii_lowercase());
            o.push(c.to_ascii_uppercase());
            if !cls {
                o.push(']');
            }
        } else {
            o.push(c);
        }
    }
    o
}

re!(num_rx, format!(r"^[\s(△▲▼+-]*[-+−]?[$₩€£¥￥]?\s*[\d.,]+\s*(?:%|원|명|건|개|천원|백만원|억원)?[%)]{{0,2}}\s*{}$", MARK), 0);
re!(void_rx, format!(r"^(?:[-–—]{{1,3}}|N/?A|n/?a|해당\s*없음|없음|미정|TBD|\.{{1,3}}|…|:|~|\*{{1,3}}|\[(?:[a-z]{{1,2}}|low|sss)\]){}$", MARK), 0);
re!(total_rx, r"^\s*(?:합\s*계|총\s*계|총\s*합\s*계|누\s*계|계|소\s*계|(?:grand\s+|sub[- ]?)?totals?|sum|合\s*计|总\s*计|合\s*計|総\s*計)\s*[:：]?\s*$".to_string(), 2);
re!(sign_rx, r"^\s*(?:작성자?|검토자?|승인자?|결재|확인자?|담당자?|점검자|책임자|팀장|과장|부장|부서장|실장|국장|처장|본부장|원장|대표이사|대표|서명|날인|(?:prepared|checked|reviewed|approved|verified|signed|submitted)(?:\s+by)?|signature|approver|reviewer|inspector|supervisor)\s*[:：]?\s*$".to_string(), 2);
re!(note_rx, r"^\s*(?:[※*†‡＊]|주\s*\d{0,2}\s*[):：]|\[주\d{0,2}\]|(?:Notes?|Sources?|출처|자료|비고|참고)\s*[:：.])".to_string(), 2);
re!(hold_rx, r"^(?:ok|tr|nil|n/?a|x|c|z|tbc|tbd|[-–—.…*:✓✔✗×]+|해당\s*없음|미정)$".to_string(), 2);
re!(code_rx, r"^(?!(?:FY|CY|AY)\d)(?=(?:\D*\d){4})(?=.*[A-Za-z])[A-Z0-9][A-Za-z0-9/_.:-]*$".to_string(), 0);
re!(period_rx, format!(r"^(?:(?:FY|CY|AY)?\s*(?:19|20)\d{{2}}(?:\s*[-/–]\s*\d{{2,4}})?|\d{{1,2}}[-/.]\d{{1,2}}|(?:19|20)\d{{2}}[-./]\d{{1,2}}(?:[-./]\d{{1,2}})?)\.?{}$", MARK), 0);
re!(decimal_start, r"\d{1,2}\.".to_string(), 0);
re!(labelled_rx, r"\s*([^:：\n]{2,40}[:：])\s*\S".to_string(), 0);
re!(meta_rx, r"^(?:[^:：]{1,16}\s*[:：]\s*\S.*|[(\[（].{2,40}[)\]）])$".to_string(), 0);
re!(url_rx, r"(?:https?://|www\.)\S|\S@\S+\.\w|\b[\w-]+\.(?:gov|com|org|net|co|go|or)(?:\.\w+)?(?:/|\b)".to_string(), 2);
re!(numbered_rx, format!(r"^\s*[\[<(〈《]?\s*(?:(?:{})|표|그림|도표|表)\s*(?:[A-Z]{{0,4}}[._\-]?\d[\w.\-]*(?:\([a-z\d]+\))?|[A-Z](?![A-Za-z])\.?|[IVXL]+(?![A-Za-z])\.?)(?![\w.\-])(?!\s*(?:{})\b)\s*[\]>)〉》]?\s*[:.：–—-]?\s*\S",
    ci("tables?|figures?|charts?"), ci("shows?|contains?|gives?|lists?|presents?|provides?|refers?|below|above|and|is|are|was|were|covers?|includes?|summari[sz]es?|has|have")), 0);
re!(between_rx, r"^\s*(?:[(\[（][^)\]）]{1,28}[)\]）]|[^:：\d]{0,16}\d{4}\s*[-./년]\s*\d{1,2}(?:\s*[-./월]\s*\d{0,2}\s*일?)?\s*(?:기준|현재|작성|\(.\))?|\d{1,2}[ ./-]\w{3,9}[ ./-]\d{2,4}|(?:jan|feb|mar|apr|may|jun|jul|aug|sep|oct|nov|dec)[a-z]{0,6}\.? (?:19|20)\d{2}|(?:단\s*위|unit|units|기준일|작성일|as (?:of|at)|date|updated|period|기간|currency)\b\s*[:：]?.{0,60}|(?:작성\s*부서|담당\s*부서|부서|작성자?|담당자?|문의처?|authors?|prepared by|department|contact)\s*[:：].{1,60}|£ ?\w+|in (?:thousands|millions).{0,20}|per ?cent(?:ages?)?)\s*$".to_string(), 2);
re!(field_rx, r"^\s*[^:：]{1,24}[:：]\s*\S.{0,50}$".to_string(), 0);
re!(say_rx, r"^\s*(?:please|select|click|enter|fill|use|choose|see|go to|go back|back to|return|for (?:those|use|your)|(?:tables?|figures?|charts?)\s+(?:[\w.]+\s+)?(?:shows?|contains?|gives?|lists?|presents?|provides?|refers?|below|above|covers?|includes?)\b|note|nb\b|source|this|these|those|to |if |you|we |it |all |for (?:more|further|information)|the (?:data|table|figures?|following|information)\b|complete|insert|check|index$|contents$|home$|link)".to_string(), 2);
re!(tabno_rx, r"^(?:[A-Za-z]{1,8}[ .]?)?\d{1,3}(?:[.\-]\d{1,3})*[a-z]?[.:]?$".to_string(), 0);
re!(unitword_rx, r"^\s*[(\[]?\s*(?:numbers?|thousands?|millions?|billions?|hundreds?|(?:in )?percent(?:ages?)?|(?:in )?per cent(?:ages?)?|%|pounds?|dollars?|euros?|persons?|people|tonnes?|hectares?|hours?|[£$€₩] ?(?:thousands?|millions?|billions?|k|m|bn|000s?)?|(?:천|백만|억|십억|조)?\s?원|명|건|개|개소|퍼센트)(?:\s*[(\[][^)\]]{1,20}[)\]])?\s*[)\]]?\s*$".to_string(), 2);
re!(status_rx, r"©|\(c\)\s|copyright|all rights reserved|저작권|무단|^\s*(?:accredited |new )?(?:official|national|experimental)\s+statistics\b.{0,30}$|^\s*(?:draft|provisional|final|revised|confidential|restricted|unofficial|official(?:[- :]+sensitive)?|not protectively marked|internal use only|for (?:internal use|publication|information|discussion)|대외비|잠정|초안)\s*\W*$|\bfreeze panes?\b|\bscreen[- ]?readers?\b|\bturned o(?:n|ff)\b|\b(?:double[- ])?click|\bscroll\b|\bdrop-?downs?\b|\bhyperlinks?\b|\bfilters? (?:are|is|on|can|have|has|applied)\b|\bblank cells?\b|\bhidden (?:rows?|columns?|sheets?)\b|\b(?:end of (?:table|sheet|worksheet)|(?:cells?|at|in|from|to) [A-Z]{1,2}\d{1,4})\b|\baccessibility software\b".to_string(), 2);
re!(verb_rx, r"\b(?:can|should|must|may|will|shall|have|has|is|are|was|were) (?:be|been|not|only)\b".to_string(), 2);
re!(bullet_rx, r"^\s*(?:[-–•▪◦●○■□·*※†‡]|\d{1,3}[.)]\s|\(?[a-zA-Z가-힣]\)\s|[①-⑳])".to_string(), 0);
re!(factkey_rx, r"(?:기관명?|발행\s*기관|주관\s*부서|작성\s*부서|담당\s*부서|소관\s*부서|부서명?|소속|기준일자?|작성일자?|발행일|공표일|기간|대상\s*기간|사업명|과제명|과정명|문서\s*번호|관리\s*번호|번호|버전|개정|연도|지역|지점명?|organi[sz]ation|department|dept|agency|office|division|unit name|prepared by|published(?: on| by)?|publication date|issued(?: on| by)?|release(?:d)?(?: date)?|as (?:of|at)|position at|date|period|reporting period|coverage|project|programme|program|reference(?: no\.?| number)?|ref\.?(?: no\.?)?|document(?: no\.?| number)|version|edition|revision|region|area|site)".to_string(), 2);
re!(fact_line_rx, r"\s*[(\[]?([^:：()\[\]]{1,24}?)\s*[:：]\s*(\S.{0,60})$".to_string(), 0);
re!(year4_rx, r"\d{4}".to_string(), 0);

pub fn sentence_end(t: &str) -> bool {
    let t = rstrip(t);
    let Some(last) = t.chars().next_back() else { return false };
    if ":：;,!?。".contains(last) {
        return true;
    }
    if last != '.' {
        return false;
    }
    let h = &t[..t.len() - 1];
    !["etc", "Ltd", "Inc", "No", "Co", "U.S", "U.K"].iter().any(|w| h.strip_suffix(w).map_or(false, |p| p.chars().next_back().map_or(true, |c| !crate::unitab2::is_w(c))))
}

pub fn nchars(s: &str) -> usize {
    s.chars().count()
}
pub fn words(s: &str) -> usize {
    split_ws_count(s)
}
pub fn has_alpha(s: &str) -> bool {
    s.chars().any(crate::xtab::isalpha)
}
pub fn alpha_count(s: &str) -> usize {
    s.chars().filter(|&c| crate::xtab::isalpha(c)).count()
}
fn head_in(t: &str, set: &str) -> bool {
    t.chars().next().map_or(false, |c| set.contains(c))
}
fn first_lower(t: &str) -> bool {
    t.chars().next().map_or(false, |c| crate::pyuni::islower(c))
}

pub fn txt<'a>(c: &'a Cell) -> &'a str {
    strip(&c.0)
}
fn dn(c: &Cell) -> bool {
    c.1 == b'n' || c.1 == b'd'
}
pub fn kind(v: &Cell) -> Option<u8> {
    let s = txt(v);
    if s.is_empty() || void_rx().is_match(s) {
        return None;
    }
    if dn(v) || num_rx().is_match(s) {
        Some(b'n')
    } else {
        Some(b't')
    }
}
pub fn period(t: &str, k: u8) -> bool {
    period_rx().is_match(t) && !(k == b'n' && decimal_start().is_match(t))
}
pub fn is_word(t: &str) -> bool {
    let t = strip(t);
    !t.is_empty() && !hold_rx().is_match(t) && !code_rx().is_match(t)
}
fn is_digits(t: &str) -> bool {
    !t.is_empty() && t.bytes().all(|b| b.is_ascii_digit())
}
pub fn value_row(cells: &[&Cell]) -> bool {
    let f: Vec<(&str, u8)> = cells.iter().map(|v| (txt(v), v.1)).filter(|x| !x.0.is_empty()).collect();
    if f.len() < 2 {
        return false;
    }
    let mut num: Vec<&str> = f.iter().filter(|(t, k)| *k != b'd' && !period(t, *k) && (*k == b'n' || num_rx().is_match(t))).map(|x| x.0).collect();
    if num.len() >= 3 && num.iter().all(|t| is_digits(t)) && num.windows(2).all(|w| w[0].parse::<u128>().unwrap_or(0) < w[1].parse::<u128>().unwrap_or(0)) {
        num.clear();
    }
    let n = num.len() + f.iter().filter(|(t, k)| *k == b's' && !num_rx().is_match(t) && !is_word(t)).count();
    n >= 1 && 2 * n >= f.len() - 1
}
fn yearish(vals: &[&Cell]) -> bool {
    let mut x: Vec<u64> = vec![];
    for v in vals {
        let s = txt(v);
        if !is_digits(s) || s.len() > 18 {
            return false;
        }
        x.push(s.parse().unwrap());
    }
    x.len() >= 2 && x.windows(2).all(|w| w[1] == w[0] + 1) && ((1900..=2100).contains(&x[0]) || x[0] <= 1)
}

const BRIEF: i64 = 30;

pub struct Blk {
    pub rows: Vec<i64>,
    pub cols: BTreeSet<i64>,
    pub filled: HashMap<i64, Vec<i64>>,
}
pub struct Sh<'a> {
    pub occupied: &'a Cells,
    pub cells: &'a Cells,
    pub bold: &'a BoldMap,
    pub bordered: &'a PSet,
    memo: RefCell<HashMap<(BBox, bool), Rc<Blk>>>,
    work: SCell<u64>,
}
impl<'a> Sh<'a> {
    pub fn new(occupied: &'a Cells, cells: &'a Cells, bold: &'a BoldMap, bordered: &'a PSet) -> Sh<'a> {
        Sh { occupied, cells, bold, bordered, memo: RefCell::new(HashMap::new()), work: SCell::new(0) }
    }
    pub fn spent(&self, n: u64) -> R<()> {
        self.work.set(self.work.get() + n);
        if self.work.get() > 30_000_000 {
            return Err(Bail("sheet: join budget".into()));
        }
        Ok(())
    }
    pub fn cell(&self, r: i64, c: i64) -> &Cell {
        &self.cells[&(r, c)]
    }
    pub fn s(&self, r: i64, c: i64) -> &str {
        strip(&self.cells[&(r, c)].0)
    }
    pub fn is_bold(&self, r: i64, c: i64) -> bool {
        self.bold.get(&(r, c)).map_or(false, |b| b.b)
    }
    pub fn make(&self, b: BBox, rows: Option<&[i64]>, brief: bool) -> Blk {
        let [mut r0, c0, mut r1, c1] = b;
        if let Some(rows) = rows {
            r0 = rows[0];
            r1 = *rows.last().unwrap();
        }
        let span: Vec<i64> = if brief && r1 - r0 >= 2 * BRIEF { (r0..r0 + BRIEF).chain(r1 - BRIEF + 1..=r1).collect() } else { (r0..=r1).collect() };
        self.work.set(self.work.get() + (span.len() as u64) * ((c1 - c0 + 1).max(0) as u64));
        let mut out = Blk { rows: vec![], cols: BTreeSet::new(), filled: HashMap::new() };
        for r in span {
            let cs: Vec<i64> = (c0..=c1).filter(|&c| self.occupied.contains_key(&(r, c))).collect();
            if cs.is_empty() {
                continue;
            }
            out.rows.push(r);
            out.cols.extend(cs.iter().copied());
            out.filled.insert(r, cs.into_iter().filter(|&c| self.cells.get(&(r, c)).map_or(false, |v| !strip(&v.0).is_empty())).collect());
        }
        out
    }
    pub fn at(&self, b: BBox, brief: bool) -> Rc<Blk> {
        if let Some(x) = self.memo.borrow().get(&(b, brief)) {
            return x.clone();
        }
        let x = Rc::new(self.make(b, None, brief));
        self.memo.borrow_mut().insert((b, brief), x.clone());
        x
    }
}
impl Blk {
    pub fn filled(&self, r: i64) -> &[i64] {
        self.filled.get(&r).map_or(&[], |v| v)
    }
    pub fn body(&self) -> Vec<i64> {
        self.rows.iter().copied().filter(|&r| self.filled(r).len() >= 2).collect()
    }
    pub fn text<'a>(&self, sh: &'a Sh, r: i64) -> Vec<&'a str> {
        self.filled(r).iter().map(|&c| sh.s(r, c)).collect()
    }
    fn face(&self, sh: &Sh, r: i64) -> f64 {
        let f = self.filled(r);
        if f.is_empty() {
            0.0
        } else {
            f.iter().filter(|&&c| sh.is_bold(r, c)).count() as f64 / f.len() as f64
        }
    }
    fn kinds(&self, sh: &Sh, r: i64) -> Vec<(i64, Option<u8>)> {
        let f = self.filled(r);
        let mut k: Vec<(i64, Option<u8>)> = f.iter().map(|&c| (c, kind(sh.cell(r, c)))).collect();
        let num: Vec<&Cell> = k.iter().filter(|x| x.1 == Some(b'n')).map(|x| sh.cell(r, x.0)).collect();
        if num.len() >= 2 && yearish(&num) {
            for x in k.iter_mut() {
                if x.1 == Some(b'n') {
                    x.1 = Some(b't');
                }
            }
        }
        k
    }
}

pub fn header_like(sh: &Sh, b: &Blk, above: Option<&Blk>) -> Option<bool> {
    let body = b.body();
    if body.is_empty() {
        return None;
    }
    let first = b.kinds(sh, body[0]);
    let mut vote = 0i32;
    let tally = |blk: &Blk, rows: &[i64]| -> HashMap<i64, (usize, usize)> {
        let mut t: HashMap<i64, (usize, usize)> = HashMap::new();
        for &r in rows {
            for (c, k) in blk.kinds(sh, r) {
                if let Some(k) = k {
                    let e = t.entry(c).or_insert((0, 0));
                    e.1 += 1;
                    if k == b'n' {
                        e.0 += 1;
                    }
                }
            }
        }
        t
    };
    let mut score = |t: HashMap<i64, (usize, usize)>| {
        for (c, k) in &first {
            if let (Some(k), Some(&(n, tot))) = (k, t.get(c)) {
                if tot > 0 && n * 2 > tot {
                    vote += if *k == b't' { 1 } else { -1 };
                }
            }
        }
    };
    if let Some(above) = above {
        let ab = above.body();
        let rows = if ab.len() > 1 { &ab[1..] } else { &ab[..] };
        score(tally(above, rows));
    }
    if vote == 0 && body.len() >= 2 {
        let mut score = |t: HashMap<i64, (usize, usize)>| {
            for (c, k) in &first {
                if let (Some(k), Some(&(n, tot))) = (k, t.get(c)) {
                    if tot > 0 && n * 2 > tot {
                        vote += if *k == b't' { 1 } else { -1 };
                    }
                }
            }
        };
        score(tally(b, &body[1..]));
    }
    if vote != 0 {
        return Some(vote > 0);
    }
    if let Some(above) = above {
        let ab = above.body();
        if ab.len() >= 2 {
            let (h, d) = (above.face(sh, ab[0]), above.face(sh, ab[1]));
            if h > 0.8 && d < 0.5 {
                return Some(b.face(sh, body[0]) > 0.8);
            }
        }
    }
    if body.len() >= 2 && b.face(sh, body[0]) > 0.8 && b.face(sh, body[1]) < 0.5 {
        return Some(true);
    }
    None
}

pub fn shifted(a: &Blk, b: &Blk) -> R<bool> {
    let (Some(&c), Some(&mb)) = (a.cols.iter().next(), b.cols.iter().next()) else { bail!("sheet: empty block") };
    let body = a.body();
    Ok(b.rows.len() > 1 && mb > c && body.len() >= 2 && body.iter().filter(|&&r| a.filled(r).contains(&c)).count() as f64 >= 0.9 * body.len() as f64)
}
pub fn signs(texts: &[&str]) -> bool {
    texts.len() >= 2 && texts.iter().filter(|x| sign_rx().is_match(x)).count() * 3 >= 2 * texts.len()
}
fn colon_end(x: &str) -> bool {
    x.ends_with(':') || x.ends_with('：')
}
fn fields(sh: &Sh, b: &Blk) -> bool {
    let first: Vec<&str> = b.rows.iter().filter(|&&r| !b.filled(r).is_empty()).map(|&r| sh.s(r, b.filled(r)[0])).collect();
    first.len() >= 2 && first.iter().filter(|x| colon_end(x)).count() * 4 >= 3 * first.len()
}
fn continues(sh: &Sh, a: &Blk, b: &Blk) -> R<bool> {
    let (ab, bb) = (a.body(), b.body());
    if ab.is_empty() || bb.is_empty() {
        return Ok(false);
    }
    if bb[0] != b.rows[0] && !(bb.len() == 1 && b.rows.len() == 2 && b.cols == a.cols && b.filled(bb[0]).len() == a.cols.len() && a.cols.len() >= 3) {
        return Ok(false);
    }
    let last = *a.rows.last().unwrap();
    if a.filled(last).len() == 1 {
        let c = a.filled(last)[0];
        let t = sh.s(last, c);
        if note_rx().is_match(t) || (a.rows.len() > 1 && kind(sh.cell(last, c)) == Some(b't') && nchars(t) >= 20) {
            return Ok(false);
        }
    }
    let common = a.cols.intersection(&b.cols).count();
    if b.cols.len() < 2 || (common as f64) < 0.75 * b.cols.len() as f64 {
        return Ok(false);
    }
    if (common as f64) < (if b.rows.len() > 1 { 0.6 } else { 0.3 }) * a.cols.len() as f64 {
        return Ok(false);
    }
    if shifted(a, b)? {
        return Ok(false);
    }
    let heads: Vec<Vec<&str>> = ab.iter().take(3).map(|&r| a.text(sh, r)).collect();
    let fb = b.text(sh, bb[0]);
    if signs(&fb) && !signs(&heads[0]) {
        return Ok(false);
    }
    if fields(sh, b) && ab.len() >= 2 && a.filled(ab[0]).len() >= 3 && !a.text(sh, ab[0]).iter().any(|x| colon_end(x)) && !fields(sh, a) {
        return Ok(false);
    }
    let sfb: HashSet<&str> = fb.iter().copied().collect();
    if heads.iter().take(1).any(|h| {
        let sh_: HashSet<&str> = h.iter().copied().collect();
        let both: Vec<&str> = sfb.iter().copied().filter(|x| sh_.contains(x)).collect();
        both.len() as f64 >= (2.0f64).max(0.6 * sfb.len() as f64) && !both.iter().any(|x| num_rx().is_match(x))
    }) {
        return Ok(false);
    }
    if bb[0] != b.rows[0] {
        return Ok(true);
    }
    Ok(match header_like(sh, b, Some(a)) {
        None => a.cols.iter().next() == b.cols.iter().next() && common as f64 >= 0.9 * a.cols.union(&b.cols).count() as f64,
        Some(h) => !h,
    })
}

pub fn overlap(a: &BBox, b: &BBox) -> bool {
    !(a[2] < b[0] || b[2] < a[0] || a[3] < b[1] || b[3] < a[1])
}
pub fn hull(bs: &[BBox]) -> BBox {
    [bs.iter().map(|b| b[0]).min().unwrap(), bs.iter().map(|b| b[1]).min().unwrap(), bs.iter().map(|b| b[2]).max().unwrap(), bs.iter().map(|b| b[3]).max().unwrap()]
}
pub fn absorb(sh: &Sh, mut boxes: Vec<BBox>, new_from: Option<usize>) -> R<Vec<BBox>> {
    if let Some(k) = new_from {
        sh.spent(((boxes.len() - k) * boxes.len()) as u64)?;
        if !(k..boxes.len()).any(|i| (0..boxes.len()).any(|j| i != j && overlap(&boxes[i], &boxes[j]))) {
            return Ok(boxes);
        }
    }
    let mut changed = true;
    while changed {
        changed = false;
        'o: for i in 0..boxes.len() {
            sh.spent((boxes.len() - i) as u64)?;
            for j in i + 1..boxes.len() {
                if overlap(&boxes[i], &boxes[j]) {
                    boxes[i] = hull(&[boxes[i], boxes[j]]);
                    boxes.remove(j);
                    changed = true;
                    break 'o;
                }
            }
        }
    }
    Ok(boxes)
}

fn heading(sh: &Sh, b: &Blk) -> bool {
    b.rows.len() <= 8 && b.rows.iter().all(|&r| b.kinds(sh, r).iter().all(|x| x.1 != Some(b'n')))
}

pub fn merge_continued(sh: &Sh, mut boxes: Vec<BBox>) -> R<Vec<BBox>> {
    let mut ends: HashMap<BBox, i64> = HashMap::new();
    let mut goes: HashMap<(BBox, BBox), bool> = HashMap::new();
    let mut changed = true;
    while changed && boxes.len() > 1 {
        changed = false;
        sh.spent(boxes.len() as u64 * 4)?;
        let mut last = |b: &BBox| -> i64 {
            *ends.entry(*b).or_insert_with(|| {
                let mut r = b[2];
                while r > b[0] && !(b[1]..=b[3]).any(|c| sh.cells.contains_key(&(r, c))) {
                    r -= 1;
                }
                r
            })
        };
        let mut ups: HashMap<i64, Vec<BBox>> = HashMap::new();
        let mut lows: std::collections::BTreeMap<i64, Vec<BBox>> = Default::default();
        for b in &boxes {
            ups.entry(last(b) + 1).or_default().push(*b);
            lows.entry(b[0] - 1).or_default().push(*b);
        }
        'g: for (g, low) in &lows {
            let Some(top) = ups.get(g) else { continue };
            let mut order: Vec<BBox> = top.iter().chain(low.iter()).copied().collect();
            order.sort_by_key(|b| (b[1] - b[3], b[1]));
            for w in order {
                if w[1] == w[3] {
                    break;
                }
                let near = |bs: &[BBox]| -> Vec<BBox> { bs.iter().copied().filter(|b| b[1] >= w[1] && b[3] <= w[3]).collect() };
                let (a, b) = if top.contains(&w) { (vec![w], near(low)) } else { (near(top), vec![w]) };
                if a.is_empty() || b.is_empty() {
                    continue;
                }
                sh.spent((a.len() + b.len() + boxes.len()) as u64)?;
                let (ha, hb) = (hull(&a), hull(&b));
                if ha[3] < hb[1] || hb[3] < ha[1] {
                    continue;
                }
                if a.len() > 1 && a.iter().map(|x| x[0]).collect::<HashSet<_>>().len() > 1 && !a.iter().all(|x| x[2] - x[0] < 9 && heading(sh, &sh.at(*x, false)))
                    || b.len() > 1 && b.iter().map(|x| x[2]).collect::<HashSet<_>>().len() > 1
                {
                    continue;
                }
                let k = (ha, hb);
                let g = match goes.get(&k) {
                    Some(&g) => g,
                    None => {
                        let g = continues(sh, &sh.at(ha, true), &sh.at(hb, true))?;
                        goes.insert(k, g);
                        g
                    }
                };
                if !g {
                    continue;
                }
                let mut rest: Vec<BBox> = boxes.iter().copied().filter(|x| !a.contains(x) && !b.contains(x)).collect();
                sh.spent(rest.len() as u64 * 2)?;
                if rest.iter().any(|x| [ha, hb].iter().any(|h| x[0] <= h[2] && x[2] >= h[0] && x[1] <= h[3] && x[3] >= h[1])) {
                    continue;
                }
                let mut new = vec![hull(&[ha, hb])];
                let snapshot = rest.clone();
                for x in snapshot {
                    if x[0] != ha[0] || last(&x) != last(&ha) || (x[1] - ha[3]).abs().min((ha[1] - x[3]).abs()) > 3 {
                        continue;
                    }
                    let Some(y) = rest.iter().copied().find(|y| y[0] == hb[0] && y[2] == hb[2] && (y[1] >= x[1] && y[3] <= x[3] || y[1] <= x[1] && y[3] >= x[3])) else { continue };
                    let (xb, yb) = (sh.at(x, true), sh.at(y, true));
                    let Some(&r0) = yb.rows.first() else { bail!("sheet: empty block") };
                    let lone = yb.filled(r0).len() == 1 && kind(sh.cell(r0, yb.filled(r0)[0])) == Some(b't');
                    if !lone && header_like(sh, &yb, Some(&xb)) != Some(true) {
                        new.push(hull(&[x, y]));
                        if let Some(i) = rest.iter().position(|z| *z == x) {
                            rest.remove(i);
                        }
                        if let Some(i) = rest.iter().position(|z| *z == y) {
                            rest.remove(i);
                        }
                    }
                }
                let k0 = rest.len();
                rest.extend(new);
                boxes = absorb(sh, rest, Some(k0))?;
                changed = true;
                break 'g;
            }
        }
    }
    Ok(boxes)
}

fn ruled(sh: &Sh, b: &Blk) -> bool {
    let mut n = 0;
    let mut on = 0;
    for r in b.body() {
        for &c in b.filled(r) {
            n += 1;
            if sh.bordered.contains(&(r, c)) {
                on += 1;
            }
        }
    }
    n >= 4 && on * 2 >= n
}

fn signoff(sh: &Sh, b: &Blk) -> R<Option<i64>> {
    let Some(&c0) = b.cols.iter().next() else { bail!("sheet: empty block") };
    for n in 1..4usize {
        if b.rows.len() < n + 3 {
            return Ok(None);
        }
        let tail = &b.rows[b.rows.len() - n..];
        let body: Vec<i64> = b.rows[..b.rows.len() - n].iter().copied().filter(|&r| b.filled(r).len() >= 2).collect();
        if tail.iter().any(|&r| sh.occupied.contains_key(&(r, c0))) || body.len() < 3 || (body.iter().filter(|&&r| sh.occupied.contains_key(&(r, c0))).count() as f64) < 0.9 * body.len() as f64 {
            continue;
        }
        if signs(&b.text(sh, tail[0])) && sh.occupied.contains_key(&(tail[0] - 1, c0)) {
            return Ok(Some(tail[0]));
        }
    }
    Ok(None)
}

pub fn between(t: &str) -> bool {
    between_rx().is_match(t) && !say_rx().is_match(strip_chars(t, " ()[]（）［］")) || super::pre::unitword(t)
}
pub fn strip_chars<'a>(t: &'a str, set: &str) -> &'a str {
    t.trim_matches(|c| set.contains(c))
}

fn alone(sh: &Sh, b: &BBox) -> R<bool> {
    let mut one = false;
    let mut more = 0;
    for r in b[0]..=b[2] {
        let mut k = 0;
        sh.spent((b[3] - b[1] + 1) as u64)?;
        for c in b[1]..=b[3] {
            if sh.cells.get(&(r, c)).map_or(false, |v| !strip(&v.0).is_empty()) {
                k += 1;
                if k == 2 {
                    break;
                }
            }
        }
        one = one || k == 1;
        if k == 2 {
            more += 1;
        }
        if one && more >= 3 {
            return Ok(true);
        }
    }
    Ok((b[0].max(b[2] - 2)..=b[2]).any(|r| {
        let t: Vec<&str> = (b[1]..=b[3]).filter_map(|c| sh.cells.get(&(r, c))).map(|v| strip(&v.0)).collect();
        signs(&t)
    }))
}

pub fn split_stacked(sh: &Sh, boxes: &[BBox]) -> R<Vec<BBox>> {
    let mut out: Vec<BBox> = vec![];
    let mut cut: Vec<usize> = vec![];
    for b in boxes {
        if !alone(sh, b)? {
            out.push(*b);
            continue;
        }
        let mut cur = *b;
        let blk = sh.at(*b, false);
        let was = out.len();
        let lone: Vec<i64> = blk.rows.iter().copied().filter(|&r| blk.filled(r).len() == 1).collect();
        let c0 = blk.cols.iter().next().copied().unwrap_or(0);
        let mut done = cur[0];
        let at: HashMap<i64, usize> = blk.rows.iter().enumerate().map(|(k, &r)| (r, k)).collect();
        for r in lone {
            if r <= done || r >= cur[2] - 1 {
                continue;
            }
            let f = blk.filled(r)[0];
            if f != c0 || kind(sh.cell(r, f)) != Some(b't') || note_rx().is_match(&sh.cell(r, f).0) {
                continue;
            }
            sh.spent((cur[3] - f).max(0) as u64)?;
            if !numbered_rx().is_match(&sh.cell(r, f).0) && (f + 1..=cur[3]).any(|c| sh.bordered.contains(&(r, c)) && !sh.occupied.contains_key(&(r, c))) {
                continue;
            }
            let lo = at.get(&cur[0]).copied().unwrap_or(0);
            let above: &[i64] = if lo <= at[&r] { &blk.rows[lo..at[&r]] } else { &[] };
            sh.spent(above.len() as u64)?;
            if above.len() < 2 || blk.filled(*above.last().unwrap()).len() < 2 || above.iter().filter(|&&q| blk.filled(q).len() >= 2).take(2).count() < 2 {
                continue;
            }
            let mut e = r + 1;
            while e < cur[2] && blk.filled(e).len() == 1 {
                e += 1;
            }
            done = e - 1;
            if blk.filled(e).len() < 2 || e >= cur[2] {
                continue;
            }
            let stop = (e..=cur[2]).find(|&q| blk.filled(q).len() < 2).unwrap_or(cur[2] + 1);
            let up = sh.make([above[0], cur[1], *above.last().unwrap(), cur[3]], None, true);
            let dn_ = sh.make([e, cur[1], stop - 1, cur[3]], None, true);
            sh.spent(0)?;
            if sh.bordered.contains(&(r, f)) && ruled(sh, &up) || header_like(sh, &dn_, Some(&up)) != Some(true) {
                continue;
            }
            if heading(sh, &up) && !heading(sh, &dn_) {
                continue;
            }
            out.push([cur[0], cur[1], r - 1, cur[3]]);
            cur = [r, cur[1], cur[2], cur[3]];
        }
        if let Some(k) = signoff(sh, &sh.at(cur, false))? {
            if k != 0 {
                out.push([cur[0], cur[1], k - 1, cur[3]]);
                cur = [k, cur[1], cur[2], cur[3]];
            }
        }
        if cur != *b {
            cut.extend(was..=out.len());
        }
        out.push(cur);
    }
    for i in cut {
        let b = out[i];
        sh.spent(sh.occupied.len() as u64)?;
        let mut lo = i64::MAX;
        let mut hi = i64::MIN;
        for (r, c) in sh.occupied.keys() {
            if b[0] <= *r && *r <= b[2] && b[1] <= *c && *c <= b[3] {
                lo = lo.min(*c);
                hi = hi.max(*c);
            }
        }
        if lo <= hi {
            out[i][1] = lo;
            out[i][3] = hi;
        }
    }
    Ok(out)
}

pub fn opens_series(cells: &Cells, r: i64, last: i64, cols: &[i64]) -> bool {
    let f: Vec<i64> = cols.iter().copied().filter(|&c| cells.contains_key(&(r, c))).collect();
    if f.len() != 1 {
        return false;
    }
    let raw = &cells[&(r, f[0])].0;
    let Some(m) = labelled_rx().match_(raw) else { return false };
    let (a, b) = m[0].unwrap();
    if note_rx().is_match(&raw[a..b]) || nchars(raw) > 80 {
        return false;
    }
    let (ga, gb) = m[1].unwrap();
    let lab = &raw[ga..gb];
    let mut rec = false;
    for q in r + 1..=last {
        let x: Vec<i64> = cols.iter().copied().filter(|&c| cells.contains_key(&(q, c))).collect();
        if x.len() >= 2 {
            rec = true;
        } else if rec && x == f && strip(&cells[&(q, f[0])].0).starts_with(lab) {
            return true;
        }
    }
    false
}

pub fn section_row(sh: &Sh, rows: &[i64], i: usize, cols: &[i64]) -> R<bool> {
    if i < 1 {
        return Ok(false);
    }
    let Some(c) = cols.iter().copied().find(|&c| sh.cells.contains_key(&(rows[i], c))) else { bail!("sheet: section row") };
    let t = sh.s(rows[i], c);
    if t.contains('\n') || note_rx().is_match(t) || (t.ends_with('.') || t.ends_with('다') || t.ends_with('요') || t.ends_with('。') || t.ends_with('!') || t.ends_with('?')) && nchars(t) >= 25 {
        return Ok(false);
    }
    let bx = [rows[0], cols[0], *rows.last().unwrap(), *cols.last().unwrap()];
    let multi = |r: i64| cols.iter().filter(|&&c| sh.cells.contains_key(&(r, c))).take(2).count() >= 2;
    let after = &rows[i + 1..];
    let n = after.iter().position(|&r| !multi(r)).unwrap_or(after.len());
    if n == 0 || !rows[..i].iter().any(|&r| multi(r)) {
        return Ok(false);
    }
    let below = sh.make(bx, Some(&after[..n]), true);
    let up = sh.make(bx, Some(&rows[..i]), true);
    sh.spent(0)?;
    Ok(header_like(sh, &below, Some(&up)) != Some(true))
}

fn letters(v: &Cell) -> bool {
    let s = txt(v);
    !dn(v) && has_alpha(s) && !void_rx().is_match(s) && !num_rx().is_match(s)
}
fn dated(sh: &Sh, b: &Blk, k: usize) -> bool {
    let row = |i: usize| -> Vec<&Cell> { if i < b.rows.len() { b.filled(b.rows[i]).iter().map(|&c| sh.cell(b.rows[i], c)).collect() } else { vec![] } };
    let (x, y) = (row(k), row(k + 1));
    x.len() >= 2 && !y.is_empty() && x.iter().all(|v| v.1 == b'd' || period(txt(v), v.1)) && !y.iter().all(|v| v.1 == b'd')
}
fn value_rows(sh: &Sh, b: &Blk) -> Option<Vec<i64>> {
    let mut k = 0;
    while k < b.rows.len() && k <= 8 && b.filled(b.rows[k]).iter().any(|&c| letters(sh.cell(b.rows[k], c))) {
        k += 1;
    }
    if k < 8 && dated(sh, b, k) {
        k += 1;
    }
    if k > 8 {
        return None;
    }
    let rows: Vec<i64> = b.rows.iter().skip(k).copied().filter(|&r| !b.filled(r).is_empty()).collect();
    let named = rows.iter().filter(|&&r| b.filled(r).iter().any(|&c| letters(sh.cell(r, c)))).count();
    let num = rows.iter().filter(|&&r| b.filled(r).iter().any(|&c| kind(sh.cell(r, c)) == Some(b'n'))).count();
    if !rows.is_empty() && named as f64 <= 0.1 * rows.len() as f64 && num as f64 >= 0.5 * rows.len() as f64 {
        Some(rows)
    } else {
        None
    }
}
fn key_col(sh: &Sh, b: &Blk) -> Option<i64> {
    let rows: Vec<i64> = b.rows.iter().copied().filter(|&r| !b.filled(r).is_empty()).collect();
    if b.cols.len() < 2 || rows.len() < 3 {
        return None;
    }
    let c = *b.cols.iter().next().unwrap();
    let v: Vec<&Cell> = rows.iter().filter_map(|&r| sh.cells.get(&(r, c))).collect();
    let t: Vec<&str> = v.iter().map(|x| txt(x)).collect();
    if (v.len() as f64) < 0.9 * rows.len() as f64 || t.iter().collect::<HashSet<_>>().len() < t.len() {
        return None;
    }
    if v.iter().filter(|x| kind(x) == Some(b't')).count() as f64 >= 0.25 * v.len() as f64 {
        return Some(c);
    }
    let n: Vec<u128> = t[t.len() - t.len().min(12)..].iter().filter(|x| is_digits(x) && x.len() < 30).map(|x| x.parse().unwrap()).collect();
    if n.len() >= 3 && n.windows(2).all(|w| w[1] == w[0] + 1) {
        Some(c)
    } else {
        None
    }
}
fn names(sh: &Sh, b: &Blk) -> bool {
    let rows = if b.rows.is_empty() { &b.rows[..] } else { &b.rows[1..] };
    !rows.is_empty() && b.cols.iter().any(|&c| rows.iter().filter(|&&r| sh.cells.get(&(r, c)).map_or(false, letters)).count() as f64 >= 0.7 * rows.len() as f64)
}

pub fn merge_across(sh: &Sh, boxes: Vec<BBox>, merges: &[Merge]) -> R<Vec<BBox>> {
    let mut boxes = boxes;
    let wide: Vec<BBox> = boxes.iter().copied().filter(|b| b[3] - b[1] >= 9 && b[2] - b[0] >= 9).collect();
    let mut todo = boxes.clone();
    todo.sort_by_key(|b| (b[1], b[0]));
    let mut named: HashSet<Pos> = HashSet::new();
    for m in merges {
        if 0 < m.2 - m.0 && m.2 - m.0 < 5000 && sh.cells.get(&(m.0, m.1)).map_or(false, letters) {
            sh.spent((m.2 - m.0) as u64)?;
            for r in m.0 + 1..=m.2 {
                named.insert((r, m.1));
            }
        }
    }
    let grid = |b: &BBox, v: &BBox| -> R<bool> {
        let ngap = v[1] - b[3] - 1;
        if ngap > 30 {
            return Ok(false);
        }
        let rows = v[0]..=v[2].min(v[0] + 40);
        let nrows = (v[2].min(v[0] + 40) - v[0] + 1).max(0);
        sh.spent((ngap.max(0) * nrows) as u64)?;
        Ok((b[3] + 1..v[1]).all(|c| rows.clone().filter(|&r| sh.bordered.contains(&(r, c))).count() as f64 >= 0.8 * nrows as f64))
    };
    for v in todo {
        if !boxes.contains(&v) {
            continue;
        }
        sh.spent(boxes.len() as u64)?;
        let mut near: Vec<usize> = vec![];
        for (i, b) in boxes.iter().enumerate() {
            if *b == v || !(b[0] <= v[2] && b[2] >= v[0]) {
                continue;
            }
            let d = v[1] - b[3];
            if (1..=4).contains(&(d - 1))
                || d > 5 && wide.iter().any(|w| w[2] < b[0].min(v[0]) && w[1] <= b[1] && w[3] >= v[3])
                || !sh.bordered.is_empty() && d > 5 && grid(b, &v)?
            {
                near.push(i);
            }
        }
        if near.is_empty() {
            continue;
        }
        let vb = sh.at(v, true);
        let Some(rows) = value_rows(sh, &vb) else { continue };
        let own = key_col(sh, &vb).is_some();
        let mut hold = 0usize;
        let mut used: BTreeSet<usize> = BTreeSet::new();
        let key: Vec<Option<i64>> = near.iter().map(|&i| if own { None } else { key_col(sh, &sh.at(boxes[i], true)) }).collect();
        for &r in &rows {
            for (k, &i) in near.iter().enumerate() {
                let b = boxes[i];
                sh.spent(1)?;
                if b[0] <= r && r <= b[2] {
                    let bk = sh.at(b, true);
                    let mut yes = bk.filled(r).iter().any(|&c| letters(sh.cell(r, c))) || key[k].map_or(false, |kc| sh.cells.contains_key(&(r, kc)));
                    if !yes && !named.is_empty() {
                        sh.spent((b[3] - b[1] + 1) as u64)?;
                        yes = (b[1]..=b[3]).any(|c| named.contains(&(r, c)));
                    }
                    if yes {
                        hold += 1;
                        used.insert(k);
                        break;
                    }
                }
            }
        }
        if (hold as f64) < 0.8 * rows.len() as f64 {
            continue;
        }
        let part: Vec<BBox> = used.iter().map(|&k| boxes[near[k]]).collect();
        let mut all = part.clone();
        all.push(v);
        let h = hull(&all);
        let mut swallow = false;
        for b in &boxes {
            if *b != v && !part.contains(b) && b[0] <= h[2] && b[2] >= h[0] && b[1] <= h[3] && b[3] >= h[1] && own_table(sh, &sh.at(*b, true)) {
                swallow = true;
                break;
            }
        }
        if swallow {
            continue;
        }
        let mut rest: Vec<BBox> = boxes.iter().copied().filter(|b| *b != v && !part.contains(b)).collect();
        rest.push(h);
        boxes = absorb(sh, rest, None)?;
    }
    Ok(boxes)
}

fn own_table(sh: &Sh, b: &Blk) -> bool {
    let body: &[i64] = if b.rows.is_empty() { &[] } else { &b.rows[1..] };
    if b.cols.len() < 2 || body.len() < 2 {
        return false;
    }
    for &c in &b.cols {
        let v: Vec<&str> = body.iter().filter_map(|&r| sh.cells.get(&(r, c))).map(txt).collect();
        let lab: Vec<&str> = v.iter().copied().filter(|x| alpha_count(x) * 2 >= nchars(x)).collect();
        if v.len() as f64 >= 0.9 * body.len() as f64 && lab.len() as f64 >= 0.9 * v.len() as f64 && v.iter().collect::<HashSet<_>>().len() == v.len() {
            return true;
        }
    }
    false
}
fn statement(sh: &Sh, a: &Blk, b: &Blk, rows: &[i64]) -> bool {
    let last = *rows.last().unwrap();
    if a.filled(last).len() < 2 || b.filled(last).len() < 2 || !(total_rx().is_match(a.text(sh, last)[0]) && total_rx().is_match(b.text(sh, last)[0])) {
        return false;
    }
    let num = |x: &Blk| -> HashSet<String> { x.text(sh, last)[1..].iter().filter(|x| num_rx().is_match(x)).map(|x| x.to_string()).collect() };
    let (p, q) = (num(a), num(b));
    !p.is_empty() && !q.is_empty() && p.intersection(&q).next().is_some()
}
fn stands_over(sh: &Sh, a: &Blk, r: i64, b0: i64, last: i64, merges: &[Merge]) -> bool {
    let down: HashSet<Pos> = merges.iter().filter(|m| m.0 == r && m.2 >= b0).map(|m| (m.0, m.1)).collect();
    !a.filled(r).is_empty()
        && a.filled(r).iter().all(|&c| kind(sh.cell(r, c)) == Some(b't') && (down.contains(&(r, c)) || sh.cells.get(&(b0, c)).map_or(false, |v| kind(v) == Some(b't'))))
        && last - b0 >= 2
}

pub fn merge_beside(sh: &Sh, mut boxes: Vec<BBox>, merges: &[Merge]) -> R<Vec<BBox>> {
    let mut changed = true;
    while changed && boxes.len() > 1 {
        changed = false;
        boxes.sort_by_key(|b| (b[0], b[1]));
        'o: for i in 0..boxes.len() {
            sh.spent(boxes.len() as u64)?;
            for j in 0..boxes.len() {
                let (a, b) = (boxes[i], boxes[j]);
                if i == j || !(1..=2).contains(&(b[1] - a[3] - 1)) || a[2] < b[2] || b[0] < a[0] {
                    continue;
                }
                let mut ab = sh.at(a, false);
                let bb = sh.at(b, false);
                sh.spent(ab.rows.len() as u64)?;
                if a[2] > b[2] {
                    if ab.rows.iter().any(|&r| r > b[2] && ab.filled(r).len() != 1) {
                        continue;
                    }
                    ab = sh.at([a[0], a[1], b[2], a[3]], false);
                }
                let lead: Vec<i64> = ab.rows.iter().copied().filter(|&r| r < b[0]).collect();
                if lead.iter().any(|&r| ab.filled(r).len() != 1 && !(lead.len() <= 2 && stands_over(sh, &ab, r, b[0], a[2], merges))) {
                    continue;
                }
                let rows: Vec<i64> = ab.rows.iter().copied().filter(|&r| r >= b[0]).collect();
                if rows.len() < 3 || rows != bb.rows || ab.cols.len() < 2 || bb.cols.len() < 2 {
                    continue;
                }
                if bb.filled(rows[0]).len() < 2 || ab.filled(rows[0]).len() < 2 && ab.cols.len() > 1 && lead.is_empty() {
                    continue;
                }
                let ngap = (b[1] - a[3] - 1) as usize * rows.len();
                sh.spent(ngap as u64)?;
                let ok = if statement(sh, &ab, &bb, &rows) {
                    true
                } else if ruled(sh, &ab) && ruled(sh, &bb) {
                    let on: usize = rows.iter().map(|&r| (a[3] + 1..b[1]).filter(|&c| sh.bordered.contains(&(r, c))).count()).sum();
                    on as f64 >= 0.8 * ngap as f64
                } else {
                    let heads = |x: &Blk| -> HashSet<String> { x.filled(rows[0]).iter().filter(|&&c| letters(sh.cell(rows[0], c))).map(|&c| sh.s(rows[0], c).to_string()).collect() };
                    let (ha, hb) = (heads(&ab), heads(&bb));
                    let both = ha.intersection(&hb).count();
                    !(both >= 2 || both > 0 && both * 2 >= ha.len().min(hb.len()))
                        && (own_table(sh, &ab) != own_table(sh, &bb) || names(sh, &ab) != names(sh, &bb) || ![&ab, &bb].iter().any(|x| rows[1..].iter().any(|&r| !x.filled(r).is_empty())))
                };
                if ok {
                    boxes[i] = [a[0].min(b[0]), a[1], a[2], b[3]];
                    boxes.remove(j);
                    changed = true;
                    break 'o;
                }
            }
        }
    }
    Ok(boxes)
}

pub fn note_strip(sh: &Sh, b: &BBox) -> bool {
    let mut n = 0;
    for r in b[0]..=b[2] {
        for c in b[1]..=b[3] {
            if let Some(v) = sh.cells.get(&(r, c)) {
                let x = txt(v);
                n += 1;
                if !(note_rx().is_match(x) || nchars(x) >= 20 && words(x) >= 4) {
                    return false;
                }
            }
        }
    }
    n > 0
}
pub fn column_of(sh: &Sh, strip_: &BBox, rows: &BTreeSet<i64>, table: &BBox, trows: &BTreeSet<i64>, same: bool) -> bool {
    if same && rows.len() >= 3 && rows.is_subset(trows) && rows.len() as f64 >= 0.8 * (trows.len() as f64 - 1.0) {
        return true;
    }
    if sh.bordered.is_empty() {
        return false;
    }
    let a = rows.iter().filter(|&&r| (strip_[1]..=strip_[3]).any(|c| sh.bordered.contains(&(r, c)))).count();
    rows.len() >= 2 && a as f64 >= 0.8 * rows.len() as f64 && trows.iter().filter(|&&r| (table[1]..=table[3]).any(|c| sh.bordered.contains(&(r, c)))).count() as f64 >= 0.8 * trows.len() as f64
}
pub fn answered(sh: &Sh, a: &BBox, b: &BBox, rows: &BTreeSet<i64>) -> bool {
    if sh.bordered.is_empty() || rows.len() < 3 {
        return false;
    }
    let first: Vec<&Cell> = (b[0]..=b[2]).filter_map(|r| (b[1]..=b[3]).find(|&c| sh.cells.contains_key(&(r, c))).map(|c| sh.cell(r, c))).collect();
    if (first.iter().filter(|v| letters(v)).count() as f64) < 0.8 * first.len() as f64 {
        return false;
    }
    let k = |c: i64| rows.iter().filter(|&&r| sh.bordered.contains(&(r, c))).count() as f64 / rows.len() as f64;
    k(a[3] + 1) >= 0.8 && k(b[1] - 1) < 0.2
}
pub fn own_label(sh: &Sh, a: &BBox, b: &BBox) -> bool {
    let fill = |x: &BBox, r: i64| -> Vec<i64> { (x[1]..=x[3]).filter(|&c| sh.cells.get(&(r, c)).map_or(false, |v| !strip(&v.0).is_empty())).collect() };
    let ra: Vec<i64> = (a[0]..=a[2]).filter(|&r| !fill(a, r).is_empty()).collect();
    if ra.len() < 3 || fill(a, ra[0]).len() != 1 || fill(a, ra[1]).len() < 2 || fill(a, ra[0])[0] > ra.iter().flat_map(|&r| fill(a, r)).min().unwrap() {
        return false;
    }
    !fill(b, ra[0]).is_empty()
}
pub fn meta_row(sh: &Sh, r: i64, used: std::ops::RangeInclusive<i64>, nxt: i64) -> Option<String> {
    let f: Vec<i64> = used.clone().filter(|&c| sh.cells.contains_key(&(r, c))).collect();
    if f.len() < 2 || !f.iter().all(|&c| meta_rx().is_match(sh.s(r, c))) {
        return None;
    }
    let g: Vec<i64> = used.filter(|&c| sh.cells.contains_key(&(nxt, c))).collect();
    if g.len() <= f.len() || f.iter().any(|&c| sh.bordered.contains(&(r, c))) || g.iter().any(|&c| meta_rx().is_match(sh.s(nxt, c))) {
        return None;
    }
    Some(f.iter().map(|&c| sh.s(r, c)).collect::<Vec<_>>().join(" "))
}
pub fn only_cell(b: &BBox, cells: &Cells) -> Option<Pos> {
    let mut hit = None;
    if ((b[2] - b[0] + 1) as u128) * ((b[3] - b[1] + 1) as u128) < 4 * cells.len() as u128 {
        for r in b[0]..=b[2] {
            for c in b[1]..=b[3] {
                if cells.contains_key(&(r, c)) {
                    if hit.is_some() {
                        return None;
                    }
                    hit = Some((r, c));
                }
            }
        }
    } else {
        for p in cells.keys() {
            if b[0] <= p.0 && p.0 <= b[2] && b[1] <= p.1 && p.1 <= b[3] {
                if hit.is_some() {
                    return None;
                }
                hit = Some(*p);
            }
        }
    }
    hit
}

pub fn reading_order(sh: &Sh, boxes: &[BBox], cells: &Cells) -> R<Vec<(BBox, u8)>> {
    let n = boxes.len();
    let texts = |b: &BBox, most: usize| -> R<usize> {
        let mut k = 0;
        sh.spent(((b[2] - b[0] + 1) * (b[3] - b[1] + 1)).clamp(0, 1 << 40) as u64)?;
        for r in b[0]..=b[2] {
            for c in b[1]..=b[3] {
                if cells.get(&(r, c)).map_or(false, |v| !strip(&v.0).is_empty()) {
                    k += 1;
                    if k > most {
                        return Ok(k);
                    }
                }
            }
        }
        Ok(k)
    };
    let real = |b: &BBox| -> R<bool> {
        let mut k = 0;
        for r in b[0]..=b[2] {
            sh.spent((b[3] - b[1] + 1) as u64)?;
            if (b[1]..=b[3]).filter(|&c| cells.contains_key(&(r, c))).take(2).count() >= 2 {
                k += 1;
            }
            if k == 2 {
                return Ok(true);
            }
        }
        Ok(false)
    };
    let mut lines: Vec<usize> = vec![];
    for (i, b) in boxes.iter().enumerate() {
        if ((b[2] - b[0] + 1) as u128) * ((b[3] - b[1] + 1) as u128) <= 5000 && texts(b, 1)? == 1 {
            lines.push(i);
        }
    }
    let is_line: HashSet<usize> = lines.iter().copied().collect();
    let mut tabs: Vec<usize> = vec![];
    for (i, b) in boxes.iter().enumerate() {
        if !is_line.contains(&i) && real(b)? {
            tabs.push(i);
        }
    }
    let mut say: HashMap<usize, &str> = HashMap::new();
    for &i in &lines {
        let b = boxes[i];
        let Some(t) = (b[0]..=b[2]).find_map(|r| (b[1]..=b[3]).find_map(|c| cells.get(&(r, c)))) else { bail!("sheet: line without cell") };
        say.insert(i, &t.0);
    }
    let mut goal: HashMap<usize, (usize, u8)> = HashMap::new();
    for &i in &lines {
        let b = boxes[i];
        let t = say[&i];
        let (mut up, mut down): (Option<usize>, Option<usize>) = (None, None);
        sh.spent(tabs.len() as u64 + lines.len() as u64)?;
        for &j in &tabs {
            let x = boxes[j];
            if x[1] <= b[3] && x[3] >= b[1] {
                if x[0] > b[2] && x[0] - b[2] - 1 <= 2 && down.map_or(true, |d| x[0] < boxes[d][0]) {
                    down = Some(j);
                }
                if x[2] < b[0] && b[0] - x[2] - 1 <= 2 && up.map_or(true, |u| x[2] > boxes[u][2]) {
                    up = Some(j);
                }
            }
        }
        if let Some(d) = down {
            if lines.iter().any(|&q| {
                let qb = boxes[q];
                q != i && b[2] < qb[0] && qb[2] < boxes[d][0] && qb[1] <= b[3] && qb[3] >= b[1] && note_rx().is_match(say[&q])
            }) {
                down = None;
            }
        }
        match (up, down) {
            (Some(u), d) if d.is_none() || note_rx().is_match(t) || nchars(t) >= 40 && d.map_or(false, |d| b[0] - boxes[u][2] <= boxes[d][0] - b[2]) && !title_like(t) => {
                goal.insert(i, (u, 2));
            }
            (_, Some(d)) if title_like(t) || between(t) => {
                goal.insert(i, (d, 1));
            }
            _ => {}
        }
    }
    while !goal.is_empty() {
        sh.spent((lines.len() * n) as u64)?;
        let stay: Vec<usize> = lines
            .iter()
            .copied()
            .filter(|&i| {
                let b = boxes[i];
                goal.get(&i).map_or(false, |g| (0..n).any(|x| x != i && boxes[x][0] <= b[2] && boxes[x][2] >= b[0] && goal.get(&x).map_or(true, |gx| gx == g)))
            })
            .collect();
        for k in &stay {
            goal.remove(k);
        }
        if stay.is_empty() {
            break;
        }
    }
    for &t in &tabs {
        sh.spent(lines.len() as u64 * 2)?;
        let tb = boxes[t];
        let top = lines.iter().filter(|&&i| goal.get(&i) == Some(&(t, 1))).map(|&i| boxes[i][0]).min().unwrap_or(tb[0]);
        for &i in &lines {
            let b = boxes[i];
            if !goal.contains_key(&i) && top < b[0] && b[2] < tb[0] && b[1] <= tb[3] && b[3] >= tb[1] {
                goal.insert(i, (t, 1));
            }
        }
    }
    let mut unit: HashMap<usize, (Vec<usize>, Vec<usize>)> = tabs.iter().map(|&t| (t, (vec![], vec![]))).collect();
    let mut rest: Vec<usize> = vec![];
    let mut order: Vec<usize> = (0..n).collect();
    order.sort_by_key(|&i| boxes[i]);
    for i in order {
        if unit.contains_key(&i) {
            continue;
        }
        match goal.get(&i) {
            Some(&(t, role)) => {
                let u = unit.get_mut(&t).unwrap();
                if role == 1 {
                    u.0.push(i);
                } else {
                    u.1.push(i);
                }
            }
            None => rest.push(i),
        }
    }
    let mut seq: Vec<((i64, i64), Vec<usize>, usize, Vec<usize>)> = vec![];
    for &t in &tabs {
        let (la, no) = unit.remove(&t).unwrap();
        let top = la.iter().map(|&i| boxes[i][0]).chain([boxes[t][0]]).min().unwrap();
        seq.push(((top, boxes[t][1]), la, t, no));
    }
    for i in rest {
        seq.push(((boxes[i][0], boxes[i][1]), vec![], i, vec![]));
    }
    seq.sort_by_key(|q| q.0);
    let mut out = vec![];
    for (_, la, t, no) in seq {
        out.extend(la.into_iter().map(|i| (boxes[i], 1u8)));
        out.push((boxes[t], 0));
        out.extend(no.into_iter().map(|i| (boxes[i], 2u8)));
    }
    Ok(out)
}

pub fn is_note(t: &str) -> bool {
    note_rx().is_match(t)
}
pub fn is_fact(t: &str) -> bool {
    match fact_line_rx().match_(t) {
        Some(m) => {
            let (a, b) = m[1].unwrap();
            factkey_rx().fullmatch(strip(&t[a..b])).is_some()
        }
        None => false,
    }
}
pub fn is_upper_str(t: &str) -> bool {
    let mut cased = false;
    for c in t.chars() {
        if crate::pyuni::islower(c) || crate::pyuni::istitle(c) {
            return false;
        }
        if crate::pyuni::isupper(c) {
            cased = true;
        }
    }
    cased
}
pub fn title_like(t: &str) -> bool {
    let t = strip(t);
    let numbered = numbered_rx().is_match(t);
    let n = nchars(t);
    if t.contains('\n') || t.contains('?') || t.contains('？') || head_in(t, "([（［") && !numbered || !(2..=(if numbered { 320 } else { 160 })).contains(&n) || alpha_count(t) < 2 || num_rx().is_match(t) {
        return false;
    }
    if numbered {
        return !super::pre::url_hit(t);
    }
    if super::pre::status_hit(t) || super::pre::unitword(t) {
        return false;
    }
    let u = t.replace('：', ":");
    let (a, b) = match u.find(':') {
        Some(i) => (&u[..i], &u[i + 1..]),
        None => (&u[..], ""),
    };
    if !strip(b).is_empty() && words(a) <= 2 && nchars(a) <= 24 && words(b) <= 3 && !a.chars().any(|c| crate::headtree::is_digit_py(c)) && !is_upper_str(t) {
        return false;
    }
    if words(t) > 24 || t.chars().filter(|&c| c as u32 > 0x2E80).count() > 60 {
        return false;
    }
    !(sentence_end(t) || super::pre::url_hit(t) || super::pre::verb_hit(t) || is_note(t) || say_rx().is_match(t) || bullet_rx().is_match(t) || (t.ends_with('다') || t.ends_with('요') || t.ends_with('오')) && t.contains(' ') && n > 15)
}

fn vint(v: &V, k: &str) -> Option<i64> {
    match v.get(k) {
        Some(V::Int(i)) => Some(i),
        _ => None,
    }
}
fn vstr(v: &V, k: &str) -> Rc<str> {
    match v.get(k) {
        Some(V::Str(s)) => s,
        _ => Rc::from(""),
    }
}
fn truthy(v: &V, k: &str) -> bool {
    v.get(k).map_or(false, |x| x.truthy())
}

pub fn captions(sh: &Sh, out: &[V], cells: &Cells, merges: &[Merge], block: bool) -> R<()> {
    let wide: HashMap<Pos, i64> = merges.iter().map(|m| ((m.0, m.1), m.3)).collect();
    let mut n = 0i64;
    for i in 0..out.len() {
        let b = &out[i];
        if &*vstr(b, "t") != "table" || &*vstr(b, "kind") != "sheet" {
            continue;
        }
        let Some(row0) = vint(b, "row0") else { continue };
        let Some(V::Tuple(span)) = b.get("span") else { continue };
        let (a, z) = match (&span[0], &span[1]) {
            (V::Int(a), V::Int(z)) => (*a, *z),
            _ => continue,
        };
        n += 1;
        let mut low = row0;
        let mut k: i64 = i as i64 - 1;
        let mut run: Vec<(usize, String, bool, Option<usize>)> = vec![];
        while k >= 0 && i as i64 - k <= 10 {
            let x = &out[k as usize];
            let r = vint(x, "row0");
            if &*vstr(x, "t") != "p" || r.map_or(true, |r| r >= low || low - r > 3) || ["sheet_note", "textbox", "sheet_card", "list", "outline", "cap_of"].iter().any(|f| truthy(x, f)) {
                break;
            }
            let r = r.unwrap();
            let t = strip(&vstr(x, "text")).to_string();
            low = r;
            let xi = k as usize;
            k -= 1;
            sh.spent((z - a + 3).max(0) as u64)?;
            let mine: Vec<i64> = (a - 1..=z + 1).filter(|&c| cells.contains_key(&(r, c))).collect();
            let mut no = None;
            if k >= 0 && mine.len() == 2 {
                let y = &out[k as usize];
                if &*vstr(y, "t") == "p" && vint(y, "row0") == Some(r) && tabno_rx().is_match(strip(&vstr(y, "text"))) && title_like(&t) {
                    no = Some(k as usize);
                }
            }
            if let Some(y) = no {
                k -= 1;
                let full = format!("{} {}", strip(&vstr(&out[y], "text")), t);
                run.push((xi, full, true, no));
                continue;
            }
            let mut al = truthy(x, "one_line");
            if !al && mine.len() == 1 {
                al = numbered_rx().is_match(&t) || {
                    let from = wide.get(&(r, mine[0])).copied().unwrap_or(mine[0]) + 1;
                    sh.spent((z + 1 - from).max(0) as u64)?;
                    !(from..=z).any(|c| sh.bordered.contains(&(r, c)))
                };
            }
            run.push((xi, t, al, None));
        }
        let bold = |x: usize| out[x].get("style").map_or(false, |s| truthy(&s, "bold"));
        let top = run.iter().position(|(_, t, al, _)| *al && numbered_rx().is_match(t) && title_like(t));
        let mut got: Vec<usize> = vec![];
        let mut units: Vec<usize> = vec![];
        let mut titles = 0;
        let mut part = false;
        if block && k < 0 && (3..=8).contains(&run.len()) && run.iter().all(|(_, t, al, _)| *al && (between(t) || is_fact(t) || title_like(t))) && run.iter().any(|(_, t, _, _)| title_like(t))
            && run.iter().any(|(_, t, _, _)| is_fact(t) || between(t) && year4_rx().is_search(t))
        {
            for (x, _, _, no) in &run {
                out[*x].set("cap_of", V::Int(n));
                if let Some(y) = no {
                    out[*y].set("cap_of", V::Int(n));
                }
            }
            out[i].set("cap_id", V::Int(n));
            continue;
        }
        let upto = top.unwrap_or(0);
        let near: Vec<usize> = run[..upto].iter().filter(|(x, t, al, _)| *al && title_like(t) && bold(*x)).map(|r| r.0).collect();
        if top.is_some() && near.len() < 2 {
            let top = top.unwrap();
            got = run[..top]
                .iter()
                .filter(|(x, t, al, _)| *al && (between(t) || !near.is_empty() && *x == near[0] && words(t) <= 8 && bold(run[top].0)))
                .map(|r| r.0)
                .collect();
            got.push(run[top].0);
        } else {
            for (x, t, al, no) in &run {
                let (x, al) = (*x, *al);
                if al && (between(t) || field_rx().is_match(t) && !title_like(t) && !sentence_end(t) && !(super::pre::status_hit(t) || is_note(t))) {
                    units.push(x);
                } else if al && (no.is_some() || title_like(t) || part && nchars(t) <= 160 && !(is_note(t) || super::pre::url_hit(t))) && (titles == 0 || bold(x) || part) {
                    got.extend(units.drain(..));
                    got.push(x);
                    titles += 1;
                    part = first_lower(t);
                    if titles == 2 {
                        break;
                    }
                } else if titles > 0 || !(super::pre::status_hit(t) || is_note(t) || al && field_rx().is_match(t) && !sentence_end(t)) {
                    break;
                }
            }
        }
        let nos: Vec<usize> = run.iter().filter_map(|(x, _, _, no)| no.filter(|_| got.contains(x))).collect();
        for &x in got.iter().chain(nos.iter()) {
            out[x].set("cap_of", V::Int(n));
        }
        if !got.is_empty() {
            out[i].set("cap_id", V::Int(n));
        }
    }
    Ok(())
}

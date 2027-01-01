// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use super::dom::*;
use super::rd::*;
use super::rxs;
use super::tables::t;
use super::utl::*;
use crate::bail;
use crate::tir::ir::*;
use crate::tir::sym::*;
use crate::util::{is_space, R};
use std::collections::HashSet;

const BUILDER_PRE: &[&str] = &["elementor", "wpb", "vc", "et", "fusion", "fl", "brxe", "uagb", "uael", "avia", "av", "kc", "tve", "tcb", "jet", "qodef", "cmsmasters", "themify", "sow", "siteorigin"];
const MODIFIER_W: &[&str] = &["no", "without", "has", "with", "hide", "hidden", "show", "is", "not", "disable", "disabled", "remove"];
const NA: i64 = i64::MIN;
pub const MENUISH: &str = r"(^|[\s_-])(nav|navi|navbar|navigation|menu|gnb|lnb|snb|sitemap|search|login|modal|popup|pop|layer|dialog|dropdown|drawer|offcanvas|sidebar|cart|lang|language|share|sns|cookie|toast|tooltip)($|[\s_-]|\d)";
const BOXLABEL: &str = "\\W*(?:top|back to top|go to top|ads?|advertisements?|sponsored|menu|search|close|skip.*|\u{ad11}\u{ace0}|\u{b9e8}\\s*\u{c704}\u{b85c}|\u{c704}\u{b85c}|\u{ba54}\u{b274}|\u{ac80}\u{c0c9}|\u{b2eb}\u{ae30}|\u{baa9}\u{b85d}|\u{c774}\u{c804}|\u{b2e4}\u{c74c})\\W*";
const POSWORD: [&str; 9] = ["side", "sidebar", "aside", "quick", "banner", "header", "head", "top", "foot"];
const SURVEY: &str = "\u{c774}\\s*(?:\u{d398}\u{c774}\u{c9c0}|\u{c815}\u{bcf4}|\u{c790}\u{b8cc}|\u{ae00}).{0,30}(?:\u{b9cc}\u{c871}|\u{b3c4}\u{c6c0})|(?:was|is) this (?:page|article|information|content)\\s+(?:\\w+\\s+)?(?:helpful|useful)|did you find what you";
const HEADMENU: &str = "menu|navigation|contents|on this page|share|follow|tags?\\b|categor|archive|recent|popular|related|links?\\b|language|\u{ba54}\u{b274}|\u{baa9}\u{cc28}|\u{cc28}\u{b840}|\u{bc14}\u{b85c}\u{ac00}\u{ae30}|\u{acf5}\u{c720}|\u{d0dc}\u{adf8}|\u{ce74}\u{d14c}\u{ace0}\u{b9ac}|\u{ad00}\u{b828}|\u{cd5c}\u{adfc}|\u{c778}\u{ae30}|\u{b9c1}\u{d06c}|\u{c5b8}\u{c5b4}";

fn chars_slice(ch: &[char], a: usize, b: usize) -> String {
    ch[a.min(ch.len())..b.min(ch.len())].iter().collect()
}
fn pieces_join(rd: &Rd, e: Id) -> String {
    let mut p = vec![];
    rd.dom.itertext_pieces(e, &mut p);
    p.join(" ")
}
pub fn jlen_strip(rd: &Rd, e: Id) -> usize {
    let mut p: Vec<&str> = Vec::new();
    rd.dom.itertext_pieces(e, &mut p);
    jlen_pieces(&p)
}
pub fn jlen_pieces(p: &[&str]) -> usize {
    let (mut total, mut lead, mut trail, mut seen) = (0usize, 0usize, 0usize, false);
    for (i, s) in p.iter().enumerate() {
        if i > 0 {
            total += 1;
            if !seen {
                lead += 1;
            }
            trail += 1;
        }
        if s.is_ascii() {
            for &b in s.as_bytes() {
                total += 1;
                if is_space(b as char) {
                    if !seen {
                        lead += 1;
                    }
                    trail += 1;
                } else {
                    seen = true;
                    trail = 0;
                }
            }
        } else {
            for c in s.chars() {
                total += 1;
                if is_space(c) {
                    if !seen {
                        lead += 1;
                    }
                    trail += 1;
                } else {
                    seen = true;
                    trail = 0;
                }
            }
        }
    }
    if seen { total - lead - trail } else { 0 }
}
fn lstrip_digits(s: &str) -> &str {
    s.trim_start_matches(|c: char| matches!(c, '-' | '_' | '0'..='9'))
}

impl Rd {
    pub fn in_class(&self, tg: u16, set: &[u16]) -> bool {
        set.contains(&tg)
    }
    pub fn hint(&self, x: Id) -> R<String> {
        if self.cls(x).is_empty() && self.idword(x).is_empty() {
            return Ok(" ".to_string());
        }
        let key = format!("{}\0{}", self.cls(x), self.idword(x));
        if let Some(v) = self.hint_c.borrow().get(&key) {
            return Ok(v.clone());
        }
        let v = self.hint0(x)?;
        self.hint_c.borrow_mut().insert(key, v.clone());
        Ok(v)
    }
    fn hint0(&self, x: Id) -> R<String> {
        let cls = self.cls(x);
        let mut c = cls.to_string();
        if self.on() && cls.contains('-') {
            let mut keep: Vec<&str> = vec![];
            for w in cls.split(is_space).filter(|w| !w.is_empty()) {
                let head = py_lower(w.split('-').next().unwrap_or(""))?;
                if !BUILDER_PRE.contains(&head.as_str()) || !w.contains('-') {
                    keep.push(w);
                }
            }
            c = keep.join(" ");
        }
        let out = format!("{} {}", c, self.idword(x));
        if self.onh("camel") {
            return super::webreg::name_words(&out);
        }
        Ok(out)
    }
    pub fn idword(&self, x: Id) -> &str {
        if self.dom.attr(x, super::webreg::ADDRESS).map_or(false, |v| !v.is_empty()) {
            ""
        } else {
            self.idattr(x)
        }
    }
    pub fn neg(&self, hint: &str) -> R<bool> {
        if hint.trim_matches(is_space).is_empty() {
            return Ok(false);
        }
        if let Some(&v) = self.neg_c.borrow().get(hint) {
            return Ok(v);
        }
        let v = self.neg0(hint)?;
        self.neg_c.borrow_mut().insert(hint.to_string(), v);
        Ok(v)
    }
    fn neg0(&self, hint: &str) -> R<bool> {
        if !self.on() {
            return rxs::search(52, hint);
        }
        for tok in hint.split(is_space).filter(|x| !x.is_empty()) {
            if rxs::fullmatch(57, tok)? && self.hh.cardfoot {
                continue;
            }
            let sp = format!(" {}", tok);
            let spc: Vec<char> = sp.chars().collect();
            let tokc: Vec<char> = tok.chars().collect();
            let re = rxs::get(52)?;
            let ms = rxs::finditer(52, &sp)?;
            let _ = re;
            for m in ms {
                let (g2a, g2b) = (m[4] as usize, m[5] as usize);
                let w0 = g2a - 1;
                let w1 = g2b - 1;
                let word = chars_slice(&spc, g2a, g2b);
                let pre = chars_slice(&tokc, 0, w0);
                if py_lower(&word)? == "top" && w0 > 0 && self.hh.topmod && rxs::search(55, &pre)? && !rxs::search(56, &pre)? {
                    continue;
                }
                if rxs::search(53, &pre)? {
                    continue;
                }
                let rest_full = chars_slice(&tokc, w1, tokc.len());
                let rest = lstrip_digits(&rest_full);
                if (w0 == 0 || rest.is_empty()) || !rxs::search(54, tok)? {
                    return Ok(true);
                }
            }
        }
        Ok(false)
    }
    pub fn pos(&self, hint: &str) -> R<bool> {
        if hint.trim_matches(is_space).is_empty() {
            return Ok(false);
        }
        if let Some(&v) = self.pos_c.borrow().get(hint) {
            return Ok(v);
        }
        let v = rxs::search(51, hint)?;
        self.pos_c.borrow_mut().insert(hint.to_string(), v);
        Ok(v)
    }
    pub fn head_chrome(&self, x: Id) -> R<bool> {
        if self.cls(x).is_empty() && self.idword(x).is_empty() {
            return Ok(false);
        }
        let key = format!("{}\0{}", self.cls(x), self.idword(x));
        if let Some(&v) = self.hch_c.borrow().get(&key) {
            return Ok(v);
        }
        let v = self.head_chrome0(x)?;
        self.hch_c.borrow_mut().insert(key, v);
        Ok(v)
    }
    fn head_chrome0(&self, x: Id) -> R<bool> {
        let mut vs: Vec<String> = self.cls(x).split(is_space).filter(|w| !w.is_empty()).map(|s| s.to_string()).collect();
        vs.push(self.idword(x).to_string());
        for v in vs {
            if self.hf.metachrome && !v.contains("__") && rxs::search(59, &v)? {
                return Ok(true);
            }
            let toks: Vec<&str> = v.split(|c: char| is_space(c) || c == '_' || c == '-').filter(|x| !x.is_empty()).collect();
            if self.on() && toks.len() >= 2 && py_lower(toks[toks.len() - 1])? == "footer" && matches!(py_lower(toks[toks.len() - 2])?.as_str(), "card" | "panel") && self.hh.cardfoot {
                continue;
            }
            if toks.len() >= 2 && rxs::matches(58, toks[toks.len() - 1])? && !(self.on() && MODIFIER_W.contains(&py_lower(toks[toks.len() - 2])?.as_str())) {
                if py_lower(toks[toks.len() - 1])? == "widget" && BUILDER_PRE.contains(&py_lower(toks[0])?.as_str()) && self.on() {
                    continue;
                }
                return Ok(true);
            }
        }
        Ok(false)
    }
    pub fn subtree_raw(&self, root: Id) -> Vec<[i64; 2]> {
        let mut m = vec![[NA, NA]; self.dom.n.len()];
        let nodes: Vec<Id> = self.dom.iter(root).collect();
        for &x in nodes.iter().rev() {
            if m[x as usize][0] == NA {
                m[x as usize] = [0, 0];
            }
            if self.dom.is_el(x) && !is_drop(self.tg(x)) {
                m[x as usize][0] += clen(strip(self.dom.text(x))) as i64 + clen(strip(self.dom.tail(x))) as i64;
                if self.tg(x) == t::A {
                    m[x as usize][1] += jlen_strip(self, x) as i64;
                }
            }
            if x != root {
                let p = self.dom.n[x as usize].par as usize;
                if m[p][0] == NA {
                    m[p] = [0, 0];
                }
                let (a, b) = (m[x as usize][0], m[x as usize][1]);
                m[p][0] += a;
                m[p][1] += b;
            }
        }
        m
    }
    /// The cells of a table that holds data in rows and columns (not one that lays the page out), else none.
    fn data_grid(&self, table: Id) -> HashSet<Id> {
        let rows: Vec<Id> = self.dom.iter_tags(table, &[t::TR]).filter(|&tr| self.own_table(tr) == Some(table)).collect();
        let multi: Vec<Vec<Id>> = rows
            .iter()
            .map(|&tr| self.dom.kids(tr).filter(|&c| matches!(self.tg(c), t::TD | t::TH)).collect::<Vec<Id>>())
            .filter(|r| r.len() >= 2)
            .collect();
        let headed = multi.iter().any(|r| r.iter().any(|&c| self.tg(c) == t::TH)) || self.dom.kids(table).any(|x| matches!(self.tg(x), t::THEAD | t::CAPTION));
        if multi.len() < if headed { 2 } else { 3 } {
            return HashSet::new();
        }
        multi.into_iter().flatten().collect()
    }
    /// True for a cell of a data table and for anything inside one: a long value there is not the page's article. A table
    /// whose other cells are mostly links is a menu beside a text, which is a page layout.
    fn in_grid(&self, el: Id, grids: &mut std::collections::HashMap<Id, HashSet<Id>>, l: &[[i64; 2]]) -> bool {
        for a in std::iter::once(el).chain(self.dom.ancestors(el)) {
            if !matches!(self.tg(a), t::TD | t::TH) {
                continue;
            }
            let Some(table) = self.own_table(a) else { continue };
            if grids.entry(table).or_insert_with(|| self.data_grid(table)).contains(&a) {
                let n = l[table as usize][0] - l[a as usize][0];
                let lk = l[table as usize][1] - l[a as usize][1];
                if 2 * lk <= n {
                    return true;
                }
            }
        }
        false
    }
    pub fn main_content(&mut self, body: Id) -> R<Option<Id>> {
        let mut tl = std::time::Instant::now();
        let l = self.subtree_raw(body);
        super::read::lap(13, &mut tl);
        let total = l[body as usize][0];
        let tlk = l[body as usize][1].min(total);
        let page_txt = (total - tlk).max(1);
        let mut best: Option<Id> = None;
        let mut best_s = 0.0f64;
        let mut grids = std::collections::HashMap::new();
        let els: Vec<Id> = self.dom.iter_tags(body, &[t::DIV, t::SECTION, t::TD, t::ARTICLE, t::MAIN]).collect();
        for el in els {
            let tt = l[el as usize][0];
            let lk = l[el as usize][1].min(tt);
            let own = tt - lk;
            if (own as f64) < 0.4 * page_txt as f64 {
                continue;
            }
            if self.on() && self.hh.mainshare && (tt as f64) < self.exp_ms * total as f64 {
                continue;
            }
            let hint = format!("{} {}", self.hint(el)?, self.dom.attr(el, "role").unwrap_or(""));
            if self.neg(&hint)? && !self.pos(&hint)? {
                continue;
            }
            let ld = if tt != 0 { lk as f64 / tt as f64 } else { 1.0 };
            let mut s = own as f64 * (1.0 - ld) / (1.0 + 0.15 * (tt as f64 / (own.max(1)) as f64 - 1.0));
            if self.pos(&hint)? {
                s *= 1.25;
            }
            if s > best_s && !(self.on() && self.in_grid(el, &mut grids, &l)) {
                best = Some(el);
                best_s = s;
            }
        }
        Ok(best)
    }
    pub fn widen_main(&mut self, body: Id, main: Id) -> R<Id> {
        let cand = match self.main_content(body)? {
            Some(c) if c != main => c,
            _ => return Ok(main),
        };
        let (tm, lm) = self.node_text_len(main);
        let (tc, lc) = self.node_text_len(cand);
        if !((tc - lc) >= 150 && (tm - lm) * 3 <= (tc - lc)) {
            return Ok(main);
        }
        if self.dom.desc(cand).any(|d| d == main) {
            return Ok(cand);
        }
        let anc: Vec<Id> = self.dom.ancestors(main).collect();
        for a in self.dom.ancestors(cand) {
            if anc.contains(&a) {
                return Ok(if self.tg(a) != t::HTML { a } else { main });
            }
        }
        Ok(main)
    }
    pub fn content_header(&mut self, c: Id, parent: Id) -> R<bool> {
        self.content_header_of(c, parent, false)
    }
    pub fn content_header_of(&mut self, c: Id, parent: Id, aside: bool) -> R<bool> {
        if !(self.on() || aside) || !self.hh.hdrhead {
            return Ok(false);
        }
        if self.tg(parent) == t::BODY && !(aside || (self.hc("hdrbody") && !self.dom.iter(parent).any(|x| self.dom.is_el(x) && matches!(self.tg(x), t::MAIN | t::ARTICLE)))) {
            return Ok(false);
        }
        if !self.dom.iter_tags(c, &HN).next().is_some() {
            if aside
                || !self.hc("hdrplain")
                || !self.dom.ancestors(c).any(|a| matches!(self.tg(a), t::ARTICLE | t::SECTION))
                || self.dom.iter(c).any(|x| self.dom.is_el(x) && matches!(self.dom.tag_str(x), "a" | "button" | "input" | "select" | "form" | "nav"))
                || rxs::p_search(MENUISH, 2, &self.hint(c)?)?
            {
                return Ok(false);
            }
            let tx = strip(&self.dom.itertext(c)).to_string();
            let n = clen(&tx);
            return Ok((2..=400).contains(&n) && tx.chars().any(super::webctl::alpha) && !rxs::p_full(BOXLABEL, 2, &tx)?);
        }
        let (tt, lk) = self.node_text_len(c);
        if tt != 0 && lk as f64 > 0.6 * tt as f64 {
            if !(self.hh.arthead && self.dom.ancestors(c).any(|a| self.tg(a) == t::ARTICLE)) {
                return Ok(false);
            }
        }
        let navs: Vec<Id> = self.dom.iter_tags(c, &[t::NAV]).collect();
        if !navs.is_empty() && self.on() && self.hh.hdrnav {
            let nt: i64 = navs.iter().map(|&n| self.node_text_len(n).0).sum();
            let hs: Vec<Id> = self.dom.iter_tags(c, &HN).filter(|&h| !self.dom.ancestors(h).any(|a| navs.contains(&a))).collect();
            return Ok(!hs.is_empty() && nt as f64 <= 0.3 * tt.max(1) as f64);
        }
        Ok(navs.is_empty())
    }
    pub fn preroot_heads(&mut self, body: Id, root_el: Id) -> R<Vec<Id>> {
        let rl: Vec<i64> = self.dom.iter_tags(root_el, &HN).map(|h| (self.tg(h) - t::H1 + 1) as i64).collect();
        if root_el == body || (!rl.is_empty() && *rl.iter().min().unwrap() <= 1) {
            return Ok(vec![]);
        }
        let mut picks: Vec<(Id, String)> = vec![];
        let all: Vec<Id> = self.dom.iter(body).collect();
        for x in all {
            if x == root_el {
                break;
            }
            if !self.dom.is_el(x) || !is_hn(self.tg(x)) || self.hidden(x)? {
                continue;
            }
            let lvl = (self.tg(x) - t::H1 + 1) as i64;
            if !rl.is_empty() && lvl >= *rl.iter().min().unwrap() {
                continue;
            }
            let txt = norm_ws(&pieces_join(self, x));
            let tl = clen(&txt);
            if !(2 <= tl && tl <= 200) {
                continue;
            }
            let lsum: usize = self.dom.iter_tags(x, &[t::A]).map(|a| jlen_strip(self, a)).sum();
            if lsum as f64 >= 0.9 * tl as f64 {
                continue;
            }
            let mut bad = false;
            let mut chain = vec![x];
            chain.extend(self.dom.ancestors(x));
            for a in chain {
                if !self.dom.is_el(a) {
                    continue;
                }
                if matches!(self.tg(a), t::NAV | t::FOOTER | t::ASIDE | t::A | t::FORM | t::BUTTON | t::UL | t::OL | t::LI | t::TABLE | t::DL) || self.hidden(a)? {
                    bad = true;
                    break;
                }
                let hint = self.hint(a)?;
                let hl = py_lower(&hint)?;
                if rxs::search(62, &hint)?
                    || self.head_chrome(a)?
                    || (self.tg(a) != t::HEADER && self.neg(&hint)? && !self.pos(&hint)? && !hl.contains("head") && !hl.contains("title") && !hl.contains("tit"))
                {
                    bad = true;
                    break;
                }
            }
            if bad || picks.iter().any(|p| p.1 == txt) {
                continue;
            }
            picks.push((x, txt));
        }
        Ok(picks.into_iter().take(3).map(|p| p.0).collect())
    }
    pub fn chrome_blk(&mut self, x: Id) -> R<bool> {
        if !self.dom.is_el(x) {
            return Ok(true);
        }
        let tg = self.tg(x);
        if is_drop(tg) || matches!(tg, t::NAV | t::HEADER | t::FOOTER | t::ASIDE) || self.hidden(x)? {
            return Ok(true);
        }
        let hint = self.hint(x)?;
        Ok(self.head_chrome(x)? || rxs::search(62, &hint)? || (self.neg(&hint)? && !self.pos(&hint)?))
    }
    fn first_text_heading(&self, x: Id) -> bool {
        for d in self.dom.iter(x) {
            if !self.dom.is_el(d) || matches!(self.tg(d), t::STYLE | t::SCRIPT | t::NOSCRIPT | t::TEMPLATE) {
                continue;
            }
            if is_hn(self.tg(d)) {
                let tt = strip(&pieces_join(self, d)).to_string();
                let tl = clen(&tt);
                let ls: usize = self.dom.iter_tags(d, &[t::A]).map(|a| jlen_strip(self, a)).sum();
                return tl >= 2 && (ls as f64) < 0.5 * tl as f64;
            }
            if d != x && !strip(self.dom.text(d)).is_empty() && self.tg(d) != t::A {
                return false;
            }
        }
        false
    }
    fn siblings_after(&self, x: Id) -> Vec<Id> {
        let mut v = vec![];
        let mut c = self.dom.n[x as usize].next;
        while c != NONE {
            v.push(c);
            c = self.dom.n[c as usize].next;
        }
        v
    }
    pub fn add_sibling_sections(&mut self, root_el: Id, body: Id) -> R<Id> {
        let par = self.dom.par(root_el);
        if par != Some(body) || !matches!(self.tg(root_el), t::SECTION | t::ARTICLE | t::DIV | t::MAIN) {
            return Ok(root_el);
        }
        let root_t = self.node_text_len(root_el).0.max(1);
        let mut take: Vec<Id> = vec![];
        let mut tot: i64 = 0;
        for s in self.siblings_after(root_el) {
            if !self.dom.is_el(s) {
                continue;
            }
            if !matches!(self.tg(s), t::SECTION | t::ARTICLE | t::DIV) || self.chrome_blk(s)? {
                break;
            }
            let names = |d: &Dom, e: Id| -> Vec<String> {
                let mut v: Vec<String> = d.n[e as usize].attrs.iter().map(|a| a.0.clone()).collect();
                v.sort();
                v
            };
            if self.tg(s) != self.tg(root_el) || names(&self.dom, s) != names(&self.dom, root_el) {
                break;
            }
            let (tt, lk) = self.node_text_len(s);
            if (tt - lk) < 15 || lk as f64 > 0.5 * tt as f64 || !self.first_text_heading(s) || tot + tt > root_t {
                break;
            }
            take.push(s);
            tot += tt;
        }
        if take.is_empty() {
            return Ok(root_el);
        }
        let wrap = self.dom.new_el(t::DIV, vec![]);
        let mut all = vec![root_el];
        all.extend(take);
        for x in all {
            let c2 = self.dom.deepcopy(x);
            self.dom.n[c2 as usize].tail.clear();
            self.dom.append(wrap, c2);
        }
        Ok(wrap)
    }
    pub fn expand_root(&mut self, root_el: Id, body: Id) -> R<Id> {
        let root_t = self.node_text_len(root_el).0.max(1);
        let mut node = root_el;
        let mut took: i64 = 0;
        let mut added = false;
        for _ in 0..2 {
            let par = match self.dom.par(node) {
                Some(p) => p,
                None => break,
            };
            if matches!(self.tg(par), t::BODY | t::HTML) || par == body {
                break;
            }
            if self.hf.htmlrootexpnt && matches!(self.tg(par), t::TABLE | t::THEAD | t::TBODY | t::TFOOT | t::TR | t::TD | t::TH | t::CAPTION | t::COLGROUP) {
                break;
            }
            let ph = self.hint(par)?;
            if matches!(self.tg(par), t::NAV | t::HEADER | t::FOOTER | t::ASIDE) || self.head_chrome(par)? || (self.neg(&ph)? && !self.pos(&ph)?) {
                break;
            }
            let mut keep: Vec<Id> = vec![];
            let kids: Vec<Id> = self.dom.kids(par).collect();
            for s in kids {
                if s == node || !self.dom.is_el(s) {
                    continue;
                }
                let kind = self.onh("sectkind");
                if self.chrome_blk(s)? && !(kind && self.tg(s) == t::HEADER && self.content_header(s, par)? && self.node_text_len(s).0 >= 15) {
                    continue;
                }
                let (tt, lk) = self.node_text_len(s);
                let st = norm_ws(&pieces_join(self, s));
                let sh = self.hint(s)?;
                if rxs::search(63, &sh)? || (clen(&st) <= 160 && rxs::finditer(64, &st)?.len() >= 2) {
                    continue;
                }
                let links: Vec<Id> = self.dom.iter_tags(s, &[t::A]).collect();
                let mut filelinks = !links.is_empty();
                if filelinks {
                    for &a in &links {
                        let tx = strip(&pieces_join(self, a)).to_string();
                        if tx.is_empty() {
                            continue;
                        }
                        let ok = rxs::search(61, &tx)? || (self.hf.htmlfilebtn && self.file_href(a)?);
                        if !ok {
                            filelinks = false;
                            break;
                        }
                    }
                }
                if ((tt - lk) >= 15 && lk as f64 <= 0.5 * tt as f64)
                    || (filelinks && tt >= 6)
                    || (kind && lk < tt && self.of_one_kind(s, root_el) && self.own_letters(s) >= 40 && self.first_text_heading(s))
                {
                    if took + tt > root_t {
                        continue;
                    }
                    keep.push(s);
                    took += tt;
                }
            }
            if !keep.is_empty() {
                added = true;
                let kids: Vec<Id> = self.dom.kids(par).collect();
                for s in kids {
                    if s == node || keep.contains(&s) || !self.dom.is_el(s) {
                        continue;
                    }
                    self.dom.drop_tree(s);
                }
                node = par;
            } else {
                break;
            }
        }
        Ok(if added { node } else { root_el })
    }
    pub fn head_word_only(&self, hint: &str) -> R<bool> {
        let mut ws: Vec<String> = vec![];
        for tok in hint.split(is_space).filter(|x| !x.is_empty()) {
            let sp = format!(" {}", tok);
            let spc: Vec<char> = sp.chars().collect();
            for m in rxs::finditer(52, &sp)? {
                ws.push(py_lower(&chars_slice(&spc, m[4] as usize, m[5] as usize))?);
            }
        }
        Ok(!ws.is_empty() && ws.iter().all(|w| w == "header" || w == "head"))
    }
    fn has_text_heading(&self, x: Id) -> bool {
        for h in self.dom.iter_tags(x, &HN) {
            let tt = strip(&pieces_join(self, h)).to_string();
            let tl = clen(&tt);
            let ls: usize = self.dom.iter_tags(h, &[t::A]).map(|a| jlen_strip(self, a)).sum();
            if tl >= 2 && (ls as f64) < 0.9 * tl as f64 {
                return true;
            }
        }
        false
    }
    fn related_block(&self, x: Id, hint: &str) -> R<bool> {
        let mut words: HashSet<String> = HashSet::new();
        for tok in hint.split(is_space).filter(|x| !x.is_empty()) {
            let sp = format!(" {}", tok);
            let spc: Vec<char> = sp.chars().collect();
            for m in rxs::finditer(52, &sp)? {
                words.insert(py_lower(&chars_slice(&spc, m[4] as usize, m[5] as usize))?);
            }
            for v in tok.split(|c: char| is_space(c) || c == '_' || c == '-') {
                if !v.is_empty() && rxs::matches(58, v)? {
                    words.insert(py_lower(v)?.trim_end_matches(|c: char| c.is_ascii_digit()).to_string());
                }
            }
        }
        if !(words.len() == 1 && words.contains("related")) {
            return Ok(false);
        }
        for a in self.dom.ancestors(x) {
            if matches!(self.tg(a), t::ASIDE | t::NAV | t::FOOTER) {
                return Ok(false);
            }
        }
        for p in self.dom.iter_tags(x, &[t::P, t::DIV]) {
            if self.tg(p) == t::P && clen(&norm_ws(&self.dom.itertext(p))) >= 100 {
                return Ok(false);
            }
        }
        if self.dom.iter_tags(x, &[t::H2, t::H3, t::H4, t::H5, t::H6]).next().is_some() {
            return Ok(true);
        }
        let links: Vec<usize> = self.dom.iter_tags(x, &[t::A]).map(|a| jlen_strip(self, a)).filter(|&v| v > 0).collect();
        Ok(links.len() >= 2 && links.iter().sum::<usize>() as f64 / links.len() as f64 >= 12.0)
    }
    pub fn prune_nav(&mut self, el: Id) -> R<()> {
        let mut tl = std::time::Instant::now();
        let mut m = self.subtree_raw(el);
        super::read::lap(17, &mut tl);
        let root_t = m[el as usize][0];
        let xs: Vec<Id> = self.dom.iter_tags(el, &[t::UL, t::OL, t::DIV, t::NAV, t::P, t::SECTION, t::SPAN, t::BUTTON, t::A]).collect();
        let mut code: HashSet<Id> = HashSet::new();
        if self.onh("prefence") {
            for q in self.dom.iter_tags(el, &[t::PRE]).collect::<Vec<_>>() {
                if !code.contains(&q) {
                    code.extend(self.dom.iter(q));
                }
            }
        }
        let inl = self.onh("inline");
        let (plain_on, headed_on, emptied_on, survey_on) = (self.onh("plainbox"), self.onh("headlinks"), self.onh("emptied"), self.onh("pagesurvey"));
        for x in xs {
            if self.dom.par(x).is_none() || (x == el && self.on()) || code.contains(&x) {
                continue;
            }
            let mut ti = std::time::Instant::now();
            let mx = m.get(x as usize).copied().filter(|v| v[0] != NA);
            let (mut tt, lk, have_m) = match mx {
                Some(v) => (v[0], v[1].min(v[0]), true),
                None => {
                    let (a, b) = self.node_text_len(x);
                    (a, b, false)
                }
            };
            super::read::lap(18, &mut ti);
            let hint = self.hint(x)?;
            if tt <= 200 && survey_on && matches!(self.tg(x), t::DIV | t::SECTION | t::P) && self.dom.find_desc(x, t::INPUT).is_some() && self.dom.find_desc(x, t::H1).is_none() && self.dom.find_desc(x, t::TABLE).is_none() && rxs::p_search(SURVEY, 2, &self.dom.itertext(x))? {
                self.dom.drop_tree(x);
                m = self.subtree_raw(el);
                continue;
            }
            let mut neg = self.neg(&hint)? && !self.pos(&hint)? && !self.soft;
            if neg && inl && self.in_line(x, &hint)? {
                continue;
            }
            if neg && self.on() && self.hh.hdrkeep && tt > 0 && lk as f64 <= 0.5 * tt as f64 && self.head_word_only(&hint)? && self.has_text_heading(x) {
                neg = false;
            }
            if neg && self.on() && self.hh.hdrmeta && tt >= 15 && lk as f64 <= 0.5 * tt as f64 && self.head_word_only(&hint)? && self.dom.ancestors(x).any(|a| matches!(self.tg(a), t::ARTICLE | t::MAIN)) && self.dom.iter_tags(x, &[t::NAV, t::FORM, t::INPUT, t::SELECT]).next().is_none() {
                neg = false;
            }
            if plain_on && (neg || self.head_chrome(x)?) && self.plain_box(x, &hint)? {
                continue;
            }
            if self.head_chrome(x)? && x != el && tt as f64 <= 0.6 * root_t.max(1) as f64 && !self.soft {
                neg = true;
                tt = 0;
            }
            if neg && self.on() && self.hh.relkeep && self.related_block(x, &hint)? {
                neg = false;
                tt = self.node_text_len(x).0;
            }
            if self.soft && !neg && self.dom.iter_tags(x, &HN).next().is_some() {
                continue;
            }
            super::read::lap(19, &mut ti);
            let ld_keep = self.exp_ld && self.on();
            let mut links: Vec<Id> = vec![];
            let mut ldc = false;
            if !(neg && tt < 400) && tt != 0 && lk as f64 / tt as f64 > 0.75 && !ld_keep {
                links = self.dom.iter_tags(x, &[t::A]).collect();
                let avg = if links.is_empty() { 0.0 } else { links.iter().map(|&a| jlen_strip(self, a)).sum::<usize>() as f64 / links.len() as f64 };
                ldc = links.len() >= 3 && avg < 8.0;
            }
            super::read::lap(20, &mut ti);
            if (neg && tt < 400) || ldc {
                if !neg && self.hf.navfile {
                    if links.is_empty() {
                        links = self.dom.iter_tags(x, &[t::A]).collect();
                    }
                    let mut any = false;
                    for &a in &links {
                        if rxs::search(61, strip(&pieces_join(self, a)))? {
                            any = true;
                            break;
                        }
                    }
                    if any {
                        continue;
                    }
                }
                if !neg && headed_on {
                    if links.is_empty() {
                        links = self.dom.iter_tags(x, &[t::A]).collect();
                    }
                    if self.headed_list(x, &links)? {
                        continue;
                    }
                }
                let mut oh = None;
                if emptied_on && lk as f64 > 0.5 * tt as f64 {
                    oh = self.orphan_title(el, x)?;
                }
                let mut mv = mx.map(|v| [v[0], v[1]]);
                if inl && self.dom.tail(x).chars().any(crate::unitab2::isalnum) {
                    let moved = self.keep_tail(x) as i64;
                    if let Some(v) = mv.as_mut() {
                        v[0] -= moved;
                    }
                }
                if have_m {
                    let v = mv.unwrap();
                    let anc: Vec<Id> = self.dom.ancestors(x).collect();
                    if anc.iter().any(|&a| self.dom.is_el(a) && self.tg(a) == t::A) {
                        self.dom.remove(x);
                        m = self.subtree_raw(el);
                    } else {
                        for a in anc {
                            if m[a as usize][0] == NA {
                                break;
                            }
                            m[a as usize][0] -= v[0];
                            m[a as usize][1] -= v[1];
                        }
                        self.dom.remove(x);
                    }
                } else {
                    self.dom.remove(x);
                }
                if let Some(h) = oh {
                    if self.dom.par(h).is_some() {
                        self.dom.drop_tree(h);
                        m = self.subtree_raw(el);
                    }
                }
            }
            super::read::lap(21, &mut ti);
        }
        Ok(())
    }
    pub fn prune_footer(&mut self, el: Id) -> R<()> {
        let total: usize = {
            let mut s = String::new();
            self.dom.itertext_into(el, &mut s);
            clen(&s)
        };
        if total > 400000 {
            return Ok(());
        }
        let items: Vec<Id> = self.dom.iter(el).filter(|&x| self.dom.is_el(x) && x != el && matches!(self.tg(x), t::P | t::DIV | t::SPAN | t::LI | t::ADDRESS | t::SMALL | t::TD)).collect();
        let n = items.len();
        let tail = &items[n.saturating_sub(300)..];
        let mut fbuf = String::new();
        for &x in tail.iter().rev() {
            if self.dom.par(x).is_none() || self.dom.n_kids(x) > 40 {
                continue;
            }
            fbuf.clear();
            self.dom.itertext_into(x, &mut fbuf);
            if !copyright_hint(&fbuf) {
                continue;
            }
            let t0 = strip(&collapse_ws(&fbuf)).to_string();
            if clen(&t0) > 400 || !copyright_hint(&t0) || !rxs::search(65, &t0)? {
                continue;
            }
            if self.onh("rightsline") && !self.rights_line(x, &t0)? {
                continue;
            }
            let mut best = x;
            let mut a = self.dom.par(x);
            while let Some(an) = a {
                if an == el || matches!(self.tg(an), t::BODY | t::HTML | t::MAIN | t::ARTICLE) {
                    break;
                }
                let ta = clen(strip(&collapse_ws(&self.dom.itertext(an))));
                if ta > 800 || self.dom.iter_tags(an, &[t::H1, t::H2, t::H3, t::TABLE]).next().is_some() {
                    break;
                }
                best = an;
                a = self.dom.par(an);
            }
            let mut after: usize = 0;
            let tailend = self.wh("tailend");
            let mut nn = Some(best);
            while let Some(c) = nn {
                if c == el {
                    break;
                }
                for sib in self.siblings_after(c) {
                    if self.dom.is_el(sib) {
                        after += clen(strip(&collapse_ws(&self.dom.itertext(sib))));
                        if tailend && self.dom.iter(sib).any(|d| self.dom.is_el(d) && matches!(self.dom.tag_str(d), "h1" | "h2" | "h3" | "h4" | "h5" | "h6" | "table" | "ul" | "ol" | "dl" | "pre" | "blockquote")) {
                            after += 1000000;
                        }
                    }
                    let tl = self.dom.tail(sib);
                    if !tl.is_empty() {
                        after += clen(strip(tl));
                    }
                }
                nn = self.dom.par(c);
            }
            if after <= 300 && total as i64 - clen(&t0) as i64 >= 200 {
                self.dom.drop_tree(best);
                break;
            }
        }
        Ok(())
    }
    pub fn prune_responsive(&mut self, el: Id) -> R<()> {
        let mut full = drop_ws(&self.dom.itertext(el));
        if clen(&full) > 400000 {
            return Ok(());
        }
        let xs: Vec<Id> = self.dom.iter(el).collect();
        let mut pcb = String::new();
        for x in xs {
            if !self.dom.is_el(x) || x == el || self.dom.par(x).is_none() {
                continue;
            }
            let cls = self.cls(x).to_string();
            pcb.clear();
            pcb.push_str(&cls);
            pcb.push(' ');
            pcb.push_str(self.idattr(x));
            if rxs::search(72, &pcb)? && matches!(self.tg(x), t::UL | t::OL | t::DIV | t::NAV | t::P | t::SPAN | t::SECTION) {
                if self.node_text_len(x).0 <= 200 {
                    self.dom.drop_tree(x);
                    full = drop_ws(&self.dom.itertext(el));
                }
                continue;
            }
            if !cls.is_empty() && rxs::search(71, &cls)? {
                let key = drop_ws(&self.dom.itertext(x));
                if clen(&key) >= 30 && !key.is_empty() && full.matches(key.as_str()).count() >= 2 {
                    self.dom.drop_tree(x);
                    full = drop_ws(&self.dom.itertext(el));
                }
            }
        }
        Ok(())
    }
    fn script_link_text(&self, a: Id) -> R<bool> {
        let href = self.dom.attr(a, "href").unwrap_or("");
        let code = if py_lower(strip(href))?.starts_with("javascript:") { href } else { self.dom.attr(a, "onclick").unwrap_or("") };
        if !rxs::search(70, code)? {
            return Ok(false);
        }
        let tx = self.dom.itertext(a);
        let hang = tx.chars().filter(|&c| ('\u{ac00}'..='\u{d7a3}').contains(&c)).count();
        let lat = tx.chars().filter(|c| c.is_ascii_alphabetic()).count();
        Ok(hang >= 6 || (hang == 0 && lat >= 14) || hang + lat >= 14)
    }
    pub fn prune_controls(&mut self, el: Id) -> R<()> {
        let anchors: Vec<Id> = self.dom.iter_tags(el, &[t::A]).collect();
        for a in anchors {
            let href = py_lower(strip(self.dom.attr(a, "href").unwrap_or("")))?;
            let onclick = self.dom.attr(a, "onclick").map_or(false, |v| !v.is_empty());
            if href.starts_with("javascript:") || (onclick && (href.is_empty() || href.starts_with('#'))) {
                if self.on() && self.hh.jslink && self.script_link_text(a)? {
                    continue;
                }
                if self.dom.par(a).is_some() {
                    self.dom.drop_tree(a);
                }
            }
        }
        if self.dom.iter_tags(el, &[t::BUTTON]).take(2).count() < 2 {
            return Ok(());
        }
        let xs: Vec<Id> = self.dom.iter_tags(el, &[t::DIV, t::UL, t::OL, t::SPAN, t::P]).collect();
        for x in xs {
            if x == el || self.dom.par(x).is_none() {
                continue;
            }
            let btns: Vec<Id> = self.dom.iter_tags(x, &[t::BUTTON]).collect();
            if btns.len() < 2 || self.dom.iter_tags(x, &[t::H1, t::H2, t::H3, t::H4, t::H5, t::H6, t::TABLE, t::IMG]).next().is_some() {
                continue;
            }
            if self.dom.iter_tags(x, &[t::A]).any(|a| !strip(self.dom.attr(a, "href").unwrap_or("")).is_empty()) {
                continue;
            }
            let mut inb: HashSet<Id> = HashSet::new();
            for &b in &btns {
                for d in self.dom.iter(b) {
                    inb.insert(d);
                }
            }
            let own: usize = self.dom.iter(x).filter(|&d| self.dom.is_el(d) && !inb.contains(&d)).map(|d| clen(strip(self.dom.text(d)))).sum();
            if own < 40 {
                self.dom.drop_tree(x);
            }
        }
        Ok(())
    }
    pub fn kv_label(&self, dt: Id, txt: &str) -> R<bool> {
        let tt = norm_ws(txt);
        if rxs::matches(68, &tt)? {
            return Ok(false);
        }
        let mut n: usize = 0;
        for sb in self.siblings_after(dt) {
            if !self.dom.is_el(sb) {
                continue;
            }
            if self.tg(sb) == t::DT {
                break;
            }
            if self.tg(sb) == t::DD {
                n += clen(&norm_ws(&pieces_join(self, sb)));
                for a in self.dom.iter_tags(sb, &[t::A]) {
                    if self.file_href(a)? || rxs::search(61, strip(&pieces_join(self, a)))? {
                        return Ok(false);
                    }
                }
            }
        }
        if (tt.ends_with(':') || tt.ends_with('\u{ff1a}')) && clen(&tt) <= 40 {
            return Ok(true);
        }
        let question = tt.ends_with('?') || tt.ends_with('\u{ff1f}');
        if clen(&tt) <= 40 && !question && self.wh("dtterm") {
            return Ok(true);
        }
        Ok(clen(&tt) <= 10 && n <= 120)
    }
    pub fn kv_label_new(&mut self, dt: Id, txt: &str) -> R<bool> {
        if self.kv_label(dt, txt)? {
            return Ok(true);
        }
        let tt = norm_ws(txt);
        if rxs::matches(68, &tt)? || tt.ends_with('?') || tt.ends_with('\u{ff1f}') || !self.onh("dtlong") {
            return Ok(false);
        }
        for sb in self.siblings_after(dt) {
            if self.dom.is_el(sb) && self.tg(sb) == t::DT {
                break;
            }
            if self.dom.is_el(sb) && self.tg(sb) == t::DD {
                for a in self.dom.iter_tags(sb, &[t::A]).collect::<Vec<_>>() {
                    if self.file_href(a)? || rxs::search(61, strip(&pieces_join(self, a)))? {
                        return Ok(false);
                    }
                }
            }
        }
        self.long_term(dt, &tt)
    }
    pub fn crumb_like(&self, h: Id, lk: &[Lk], ht: &str) -> R<bool> {
        let mut rest = ht.to_string();
        for x in lk {
            rest = rest.replacen(x.0.as_str(), "", 1);
        }
        Ok(lk.len() >= 3 || rxs::search(69, &rest)? || self.in_nav(h)?)
    }
    pub fn in_nav(&self, el: Id) -> R<bool> {
        for a in self.dom.ancestors(el) {
            if !self.dom.is_el(a) || matches!(self.tg(a), t::BODY | t::HTML) {
                continue;
            }
            if matches!(self.tg(a), t::NAV | t::MENU) {
                return Ok(true);
            }
            let s = [self.cls(a), self.idword(a), self.dom.attr(a, "role").unwrap_or(""), self.dom.attr(a, "aria-label").unwrap_or("")].join(" ");
            if rxs::search(67, &s)? {
                return Ok(true);
            }
        }
        Ok(false)
    }
    pub fn toggle_label(&self, b: Id) -> bool {
        let ty = self.dom.attr(b, "type").unwrap_or("");
        if ty.eq_ignore_ascii_case("submit") || ty.eq_ignore_ascii_case("reset") || self.dom.attr(b, "form").is_some() {
            return false;
        }
        let mut tid = "";
        for k in ["aria-controls", "data-bs-target", "data-target", "data-toggle-target"] {
            let v = self.dom.attr(b, k).unwrap_or("");
            if !v.is_empty() {
                tid = v;
                break;
            }
        }
        let tid = strip(tid).trim_start_matches('#');
        if tid.is_empty() || tid.contains(' ') {
            return false;
        }
        let lab = strip(&pieces_join(self, b)).to_string();
        if lab.chars().filter(|&c| crate::tir::fam_f2a::is_alpha_py(c)).count() < 4 || clen(&lab) > 200 {
            return false;
        }
        let mut root = b;
        while let Some(p) = self.dom.par(root) {
            root = p;
        }
        let tg = self.dom.iter(root).find(|&x| self.dom.is_el(x) && self.dom.attr(x, "id") == Some(tid));
        match tg {
            Some(g) if g != b => !self.dom.ancestors(g).any(|a| a == b) && ((self.panels.contains(&g) && self.onh("shortanswer")) || clen(strip(&pieces_join(self, g))) > clen(&lab)),
            _ => false,
        }
    }

    fn plain_box(&mut self, x: Id, hint: &str) -> R<bool> {
        if matches!(self.tg(x), t::A | t::BUTTON | t::NAV | t::UL | t::OL) {
            return Ok(false);
        }
        let mut words: Vec<String> = vec![];
        for v in hint.split(is_space).filter(|v| !v.is_empty()) {
            for w in py_lower(v)?.split(|c: char| is_space(c) || c == '_' || c == '-').filter(|w| !w.is_empty()) {
                words.push(w.to_string());
            }
        }
        let pos = |w: &str| POSWORD.contains(&w) || w == "footer";
        if !words.iter().any(|w| pos(w)) {
            return Ok(false);
        }
        for w in &words {
            if !pos(w) && rxs::search(52, &format!(" {}", w))? {
                return Ok(false);
            }
        }
        if rxs::p_search(super::webwalk::FOOT_CHROME, 2, hint)? {
            return Ok(false);
        }
        let mut inside = false;
        for a in self.dom.ancestors(x) {
            if matches!(self.tg(a), t::MAIN | t::ARTICLE) || py_lower(self.dom.attr(a, "role").unwrap_or(""))? == "main" {
                inside = true;
                break;
            }
        }
        if !inside || self.dom.iter(x).any(|d| self.dom.is_el(d) && matches!(self.dom.tag_str(d), "button" | "input" | "select" | "textarea" | "form" | "nav" | "iframe" | "ins")) {
            return Ok(false);
        }
        let tx = strip(&collapse_ws(&self.dom.itertext(x))).to_string();
        let n = clen(&tx);
        let links: Vec<Id> = self.dom.iter_tags(x, &[t::A]).collect();
        if !links.is_empty() {
            let lk: usize = links.iter().map(|&a| clen(strip(&collapse_ws(&self.dom.itertext(a))))).sum();
            if links.len() > 2 || lk as f64 > 0.5 * n as f64 || (n as i64 - lk as i64) < 10 {
                return Ok(false);
            }
            for &a in &links {
                let h = self.dom.attr(a, "href").unwrap_or("");
                let h = py_lower(strip(if h.is_empty() { "#" } else { h }))?;
                if h.starts_with('#') || h.starts_with("javascript:") {
                    return Ok(false);
                }
            }
        }
        Ok((2..=600).contains(&n) && tx.chars().any(super::webctl::alpha) && !rxs::p_full(BOXLABEL, 2, &tx)? && !rxs::search(65, &tx)? && !rxs::p_search(super::webwalk::FOOT_LEGAL, 2, &tx)?)
    }
    fn headed_list(&mut self, x: Id, links: &[Id]) -> R<bool> {
        if !matches!(self.tg(x), t::UL | t::OL) {
            return Ok(false);
        }
        let mut h = self.dom.prev_sib(x);
        while let Some(y) = h {
            if self.dom.is_el(y) {
                break;
            }
            h = self.dom.prev_sib(y);
        }
        let h = match h {
            Some(h) if matches!(self.tg(h), t::H2 | t::H3 | t::H4 | t::H5 | t::H6) && strip(self.dom.tail(h)).is_empty() => h,
            _ => return Ok(false),
        };
        let ht = strip(&self.dom.itertext(h)).to_string();
        if ht.is_empty() || rxs::p_search(HEADMENU, 2, &ht)? {
            return Ok(false);
        }
        let hl: usize = self.dom.iter_tags(h, &[t::A]).map(|a| clen(strip(&self.dom.itertext(a)))).sum();
        if hl as f64 > 0.5 * clen(&ht) as f64 {
            return Ok(false);
        }
        let mut same = 0;
        for &a in links {
            let v = self.dom.attr(a, "href").unwrap_or("");
            let v = py_lower(strip(if v.is_empty() { "#" } else { v }))?;
            if v.starts_with('#') || v.starts_with("javascript:") {
                same += 1;
            }
        }
        Ok(same as f64 <= 0.5 * links.len() as f64 && !self.dom.ancestors(x).any(|a| matches!(self.tg(a), t::NAV | t::ASIDE | t::HEADER | t::FOOTER)))
    }
    pub fn prune_tablenav(&mut self, el: Id) -> R<()> {
        let mut seen = 0;
        let all: Vec<Id> = self.dom.iter(el).collect();
        for x in all {
            if !self.dom.is_el(x) || x == el {
                continue;
            }
            let tg = self.dom.tag_str(x);
            if matches!(tg, "h1" | "h2" | "h3" | "h4" | "h5" | "h6" | "ul" | "ol" | "dl" | "pre" | "blockquote") || (tg == "p" && clen(strip(&self.dom.itertext(x))) > 40) {
                return Ok(());
            }
            if tg != "table" || self.dom.find_desc(x, t::TABLE).is_some() {
                continue;
            }
            seen += 1;
            if seen > 3 {
                return Ok(());
            }
            let links: Vec<String> = self.dom.iter_tags(x, &[t::A]).map(|a| norm_ws(&self.dom.itertext(a))).filter(|t| !t.is_empty()).collect();
            let sep = |s: &str| -> usize { s.chars().filter(|&c| !(is_space(c) || matches!(c, '|' | '/' | '\u{b7}' | '>' | ':' | ',' | '-'))).count() };
            let rest = sep(&self.dom.itertext(x));
            let lk: usize = links.iter().map(|t| sep(t)).sum();
            let rows = self.dom.desc(x).filter(|&d| d != x && self.dom.is_el(d) && self.tg(d) == t::TR).count();
            if links.len() >= 3 && rows <= 2 && lk <= 12 * links.len() && rest as i64 - lk as i64 <= 40 {
                let mut file = false;
                for t in &links {
                    if rxs::search(61, t)? {
                        file = true;
                    }
                }
                if !file && !self.dom.iter(x).any(|d| self.dom.is_el(d) && matches!(self.dom.tag_str(d), "th" | "caption" | "h1" | "h2" | "h3" | "h4" | "h5" | "h6")) {
                    if !strip(self.dom.tail(x)).is_empty() {
                        self.keep_tail(x);
                    }
                    self.dom.remove(x);
                    return Ok(());
                }
            }
        }
        Ok(())
    }
}

pub fn dedupe_blocks(rd: &Rd, blocks: &mut Vec<NId>, union: bool) -> R<()> {
    let mut seen: HashSet<String> = HashSet::new();
    let mut drop: Vec<usize> = vec![];
    let mut under: std::collections::HashMap<String, Vec<(usize, Option<usize>)>> = Default::default();
    let mut last: Option<usize> = None;
    for (i, &b) in blocks.iter().enumerate() {
        let key: String;
        match rd.blk_t(b) {
            "p" => {
                if rd.ir.gtruthy(b, OUTLINE) {
                    last = Some(i);
                }
                if !union || rd.ir.gtruthy(b, LIST) || rd.ir.gtruthy(b, PRE) {
                    continue;
                }
                match rd.ir.get(b, ROLE) {
                    None => {}
                    Some(Val::Str(s)) if &**s == "paragraph" => {}
                    _ => continue,
                }
                let f: String = rd.blk_text(b).chars().filter(|&c| is_word(c)).collect();
                key = py_lower(&f)?;
                if clen(&key) < 4 {
                    continue;
                }
            }
            "table" => {
                let mut acc = String::new();
                if let Some(Val::List(rl)) = rd.ir.get(b, ROWS) {
                    for r in rd.ir.list(*rl) {
                        if let Val::List(cl) = r {
                            for c in rd.ir.list(*cl) {
                                if let Val::Node(cn) = c {
                                    if let Some(Val::List(kl)) = rd.ir.get(*cn, KIDS) {
                                        for k in rd.ir.list(*kl) {
                                            if let Val::Node(kn) = k {
                                                if rd.blk_t(*kn) == "p" {
                                                    acc.push_str(rd.blk_text(*kn));
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                let f: String = acc.chars().filter(|&c| is_word(c)).collect();
                key = format!("T{}", py_lower(&f)?);
                if clen(&key) < 31 {
                    continue;
                }
                under.entry(key.clone()).or_default().push((i, last));
            }
            _ => continue,
        }
        if seen.contains(&key) {
            drop.push(i);
        } else {
            seen.insert(key);
        }
    }
    if rd.hc("tabrepeat") {
        let mut many: HashSet<usize> = HashSet::new();
        for v in under.values() {
            if v.iter().map(|x| x.1).collect::<HashSet<_>>().len() >= 3 {
                many.extend(v.iter().map(|x| x.0));
            }
        }
        drop.retain(|i| !many.contains(i));
    }
    for &i in drop.iter().rev() {
        blocks.remove(i);
    }
    Ok(())
}

pub fn style_text(rd: &Rd, root: Id) -> R<String> {
    let mut out: Vec<String> = vec![];
    let mut n: usize = 0;
    for st in rd.dom.iter_tags(root, &[t::STYLE]) {
        let tx = rd.dom.text(st);
        let media = py_lower(rd.dom.attr(st, "media").map(|m| if m.is_empty() { "all" } else { m }).unwrap_or("all"))?;
        if !matches!(media.as_str(), "all" | "screen" | "") {
            continue;
        }
        let a = strip_at_blocks(tx, &["media"]);
        let b = strip_at_blocks(&a, &["font-face", "keyframes", "-webkit-keyframes", "page"]);
        n += clen(&b);
        if n > 600000 {
            break;
        }
        out.push(b);
    }
    Ok(out.join("\n"))
}
fn strip_at_blocks(t: &str, kws: &[&str]) -> String {
    if !t.contains('@') {
        return t.to_string();
    }
    let b = t.as_bytes();
    let n = b.len();
    let mut out = String::with_capacity(t.len());
    let mut i = 0;
    let mut last = 0;
    while i < n {
        if b[i] == b'@' {
            let mut m: Option<usize> = None;
            for kw in kws {
                if t[i + 1..].starts_with(kw) {
                    m = Some(i + 1 + kw.len());
                    break;
                }
            }
            if let Some(p) = m {
                if let Some(end) = match_block(b, p) {
                    out.push_str(&t[last..i]);
                    last = end;
                    i = end;
                    continue;
                }
            }
        }
        i += 1;
    }
    out.push_str(&t[last..]);
    out
}
fn match_block(b: &[u8], mut p: usize) -> Option<usize> {
    let n = b.len();
    while p < n && b[p] != b'{' {
        p += 1;
    }
    if p >= n {
        return None;
    }
    p += 1;
    loop {
        let mut q = p;
        while q < n && b[q] != b'{' && b[q] != b'}' {
            q += 1;
        }
        if q >= n {
            return None;
        }
        if b[q] == b'}' {
            return Some(q + 1);
        }
        let mut r = q + 1;
        while r < n && b[r] != b'{' && b[r] != b'}' {
            r += 1;
        }
        if r >= n || b[r] != b'}' {
            return None;
        }
        p = r + 1;
    }
}
#[allow(dead_code)]
fn _u() -> R<()> {
    bail!("x")
}

fn copyright_hint(t: &str) -> bool {
    if t.contains('\u{a9}') || t.contains('\u{24d2}') || t.contains("\u{ad8c}\u{b9ac}") || t.contains("\u{c800}\u{c791}\u{ad8c}") {
        return true;
    }
    let b = t.as_bytes();
    b.windows(6).any(|w| w.eq_ignore_ascii_case(b"rights")) || b.windows(9).any(|w| w.eq_ignore_ascii_case(b"copyright"))
}

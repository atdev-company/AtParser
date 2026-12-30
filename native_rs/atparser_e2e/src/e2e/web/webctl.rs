// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use super::dom::*;
use crate::bail;
use super::rd::Rd;
use super::rxs;
use crate::util::{is_space, strip, Bail, R};
use std::collections::{HashMap, HashSet};

pub fn is_heads(t: &str) -> bool {
    matches!(t, "h1" | "h2" | "h3" | "h4" | "h5" | "h6")
}
pub fn is_inline(t: &str) -> bool {
    matches!(t, "a" | "span" | "small" | "sup" | "sub" | "font" | "b" | "strong" | "i" | "em" | "u" | "big" | "bdi")
}
pub fn is_wrap_tag(t: &str) -> bool {
    (is_inline(t) && t != "sup" && t != "sub") || matches!(t, "tt" | "s" | "strike" | "nobr" | "ins")
}
pub fn is_blocks(t: &str) -> bool {
    matches!(t, "p" | "div" | "ul" | "ol" | "dl" | "table" | "blockquote" | "pre" | "figure" | "section" | "article" | "center" | "hr" | "form" | "address" | "fieldset" | "details") || is_heads(t)
}
const OPEN: &str = "[(\u{ff3b}\u{ff08}\u{3010}\u{3014}";
const CLOSE: &str = "])\u{ff3d}\u{ff09}\u{3011}\u{3015}";
const SEP: &str = "|\u{b7}\u{2022}/\u{ff5c}\u{2502}-\u{2013}\u{2014} \t\r\n\u{a0}";
const EDIT: &str = r"(?<![a-z])edit(?:section|link|button|btn|mode|page|post)?(?![a-z])";

#[inline]
pub fn isal(c: char) -> bool {
    crate::unitab2::isalnum(c)
}
pub fn alnum(s: &str) -> bool {
    s.chars().any(isal)
}
pub fn alpha(c: char) -> bool {
    crate::infer::is_alpha(c)
}
pub fn words(s: &str) -> R<String> {
    let t: String = s.chars().map(|c| if isal(c) { c } else { ' ' }).collect();
    Ok(super::utl::norm_ws(&super::utl::lower(&t)?))
}
pub fn n_alpha(s: &str) -> i64 {
    s.chars().filter(|&c| alpha(c)).count() as i64
}
pub fn wide(s: &str) -> usize {
    s.chars().filter(|&c| ('\u{3040}'..='\u{9fff}').contains(&c) || ('\u{ac00}'..='\u{d7a3}').contains(&c)).count()
}
pub fn len(s: &str) -> usize {
    super::utl::clen(s)
}
pub fn key(s: &str) -> R<String> {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        if c.is_ascii() {
            if c.is_ascii_alphanumeric() {
                out.push(c.to_ascii_lowercase());
            }
        } else if matches!(c, '\u{ac00}'..='\u{d7a3}') {
            out.push(c);
        } else if crate::rxe::is_word(c) {
            let t: String = s.chars().filter(|&c| c != '_' && crate::rxe::is_word(c)).collect();
            return super::utl::lower(&t);
        }
    }
    Ok(out)
}

#[derive(Clone)]
struct Piece {
    e: Id,
    tail: bool,
    link: Option<Id>,
}
#[derive(Clone)]
struct Run {
    link: Option<Id>,
    ps: Vec<Piece>,
    text: String,
}

impl Rd {
    #[inline]
    pub fn tn(&self, x: Id) -> &str {
        self.dom.tag_str(x)
    }
    pub fn a(&self, x: Id, k: &str) -> &str {
        self.dom.attr(x, k).unwrap_or("")
    }
    pub fn txt(&self, x: Id) -> String {
        super::utl::norm_ws(&self.dom.itertext(x))
    }
    pub fn txt_len(&self, x: Id) -> usize {
        len(&self.txt(x))
    }
    pub fn ch(&self, x: Id) -> Vec<Id> {
        self.dom.kids(x).collect()
    }
    pub fn all(&self, x: Id, tags: &[&str]) -> Vec<Id> {
        self.dom.iter(x).filter(|&e| self.dom.is_el(e) && tags.contains(&self.dom.tag_str(e))).collect()
    }
    pub fn first(&self, x: Id, tags: &[&str]) -> Option<Id> {
        self.dom.iter(x).find(|&e| self.dom.is_el(e) && tags.contains(&self.dom.tag_str(e)))
    }
    pub fn has(&self, x: Id, tags: &[&str]) -> bool {
        self.first(x, tags).is_some()
    }
    pub fn els(&self, x: Id) -> Vec<Id> {
        self.dom.iter(x).filter(|&e| self.dom.is_el(e)).collect()
    }
    pub fn descendants(&self, x: Id) -> Vec<Id> {
        self.dom.iter(x).filter(|&e| e != x).collect()
    }
    pub fn ancs(&self, x: Id) -> Vec<Id> {
        self.dom.ancestors(x).collect()
    }
    pub fn self_ancs(&self, x: Id) -> Vec<Id> {
        let mut v = vec![x];
        v.extend(self.dom.ancestors(x));
        v
    }
    pub fn is_under(&self, x: Id, root: Id) -> bool {
        self.dom.ancestors(x).any(|a| a == root)
    }
    pub fn linktext(&self, x: Id) -> usize {
        self.all(x, &["a"]).iter().map(|&a| self.txt_len(a)).sum()
    }
    pub fn own_letters(&self, x: Id) -> i64 {
        n_alpha(&self.txt(x)) - self.all(x, &["a"]).iter().map(|&a| n_alpha(&self.txt(a))).sum::<i64>()
    }
    pub fn file_href(&self, a: Id) -> R<bool> {
        let h = strip(self.a(a, "href")).split('#').next().unwrap_or("").split('?').next().unwrap_or("");
        rxs::search(61, h)
    }

    fn pieces_of(&mut self, e: Id, link: Option<Id>, out: &mut Vec<Piece>) -> R<()> {
        if !self.dom.text(e).is_empty() {
            out.push(Piece { e, tail: false, link });
        }
        for c in self.ch(e) {
            if self.dom.is_el(c) && !self.drop_or_hidden(c)? {
                let l = if self.tn(c) == "a" && !self.a(c, "href").is_empty() { Some(c) } else { link };
                self.pieces_of(c, l, out)?;
            }
            if !self.dom.tail(c).is_empty() {
                out.push(Piece { e: c, tail: true, link });
            }
        }
        Ok(())
    }
    fn drop_or_hidden(&mut self, x: Id) -> R<bool> {
        Ok(super::rd::is_drop(self.tg(x)) || self.hidden(x)?)
    }
    fn ptext(&self, p: &Piece) -> &str {
        if p.tail {
            self.dom.tail(p.e)
        } else {
            self.dom.text(p.e)
        }
    }
    fn set_text(&mut self, e: Id, tail: bool, v: String) {
        if tail {
            self.dom.n[e as usize].tail = v;
        } else {
            self.dom.n[e as usize].text = v;
        }
    }
    fn runs(&self, ps: Vec<Piece>) -> Vec<Run> {
        let mut out: Vec<Run> = vec![];
        for p in ps {
            if out.last().map_or(true, |r| r.link != p.link) {
                out.push(Run { link: p.link, ps: vec![], text: String::new() });
            }
            let t = self.ptext(&p).to_string();
            let r = out.last_mut().unwrap();
            r.text.push_str(&t);
            r.ps.push(p);
        }
        out
    }
    pub fn head_controls(&mut self, root: Id) -> R<()> {
        fn plain(rs: &[Run]) -> String {
            rs.iter().filter(|r| r.link.is_none()).map(|r| r.text.as_str()).collect()
        }
        fn bracketed(before: &str, words: &str, after: &str) -> bool {
            let w = strip(words);
            (before.chars().any(|c| OPEN.contains(c)) && after.chars().any(|c| CLOSE.contains(c)))
                || (w.chars().next().map_or(true, |c| OPEN.contains(c)) && w.chars().next_back().map_or(true, |c| CLOSE.contains(c)))
        }
        struct Cand {
            h: Id,
            run: usize,
            br: bool,
            place: u8,
            rs: usize,
        }
        let mut lists: Vec<Vec<Run>> = vec![];
        let mut cand: Vec<Cand> = vec![];
        let mut titles: HashMap<String, HashSet<Id>> = HashMap::new();
        let mut places: HashMap<String, HashSet<String>> = HashMap::new();
        let heads = self.all(root, &["h1", "h2", "h3", "h4", "h5", "h6"]);
        for h in heads {
            let mut found: Vec<Cand> = vec![];
            if self.dom.desc(h).any(|x| x != h && self.dom.is_el(x) && self.tn(x) == "a") {
                let mut ps = vec![];
                self.pieces_of(h, None, &mut ps)?;
                let rs = self.runs(ps);
                let id = lists.len();
                let own: Vec<usize> = (0..rs.len()).filter(|&i| rs[i].link.is_none() && alnum(&rs[i].text)).collect();
                if !own.is_empty() {
                    let (first, last) = (own[0], *own.last().unwrap());
                    let t = &rs[last].text;
                    let cut = t.char_indices().filter(|x| isal(x.1)).last().map(|x| x.0 + x.1.len_utf8()).unwrap_or(0);
                    let t = t[cut..].to_string();
                    let mut k = rs.len() as i64 - 1;
                    while k > last as i64 {
                        let k_ = k as usize;
                        if rs[k_].link.is_some() && alnum(&rs[k_].text) {
                            let br = bracketed(&format!("{}{}", t, plain(&rs[last + 1..k_])), &rs[k_].text, &plain(&rs[k_ + 1..]));
                            found.push(Cand { h, run: k_, br, place: 0, rs: id });
                        }
                        k -= 1;
                    }
                    let t = &rs[first].text;
                    let cut = t.char_indices().find(|x| isal(x.1)).map(|x| x.0).unwrap_or(t.len());
                    let t = t[..cut].to_string();
                    for k in 0..first {
                        if rs[k].link.is_some() && alnum(&rs[k].text) {
                            let br = bracketed(&plain(&rs[..k]), &rs[k].text, &format!("{}{}", plain(&rs[k + 1..first]), t));
                            found.push(Cand { h, run: k, br, place: 1, rs: id });
                        }
                    }
                }
                lists.push(rs);
            }
            let mut ps = vec![];
            if !self.dom.tail(h).is_empty() {
                ps.push(Piece { e: h, tail: true, link: None });
            }
            let mut s = self.dom.next_sib(h);
            while let Some(x) = s {
                if self.dom.is_el(x) && !self.drop_or_hidden(x)? {
                    if !is_inline(self.tn(x)) {
                        break;
                    }
                    let l = if self.tn(x) == "a" && !self.a(x, "href").is_empty() { Some(x) } else { None };
                    self.pieces_of(x, l, &mut ps)?;
                }
                if !self.dom.tail(x).is_empty() {
                    ps.push(Piece { e: x, tail: true, link: None });
                }
                s = self.dom.next_sib(x);
            }
            let rs = self.runs(ps);
            let stop = (0..rs.len()).find(|&i| rs[i].link.is_none() && alnum(&rs[i].text)).unwrap_or(rs.len());
            let id = lists.len();
            for k in 0..stop {
                if rs[k].link.is_some() && alnum(&rs[k].text) {
                    let after = if k + 1 <= stop { plain(&rs[k + 1..stop]) } else { String::new() };
                    let br = bracketed(&plain(&rs[..k]), &rs[k].text, &after);
                    found.push(Cand { h, run: k, br, place: 2, rs: id });
                }
            }
            lists.push(rs);
            for c in found {
                let r = &lists[c.rs][c.run];
                let w = words(&r.text)?;
                titles.entry(w.clone()).or_default().insert(h);
                places.entry(w).or_default().insert(strip(self.a(r.link.unwrap(), "href")).to_string());
                cand.push(c);
            }
        }
        let mut done: HashSet<(Id, u8)> = HashSet::new();
        for i in 0..cand.len() {
            let (h, place, run, rsid, br) = (cand[i].h, cand[i].place, cand[i].run, cand[i].rs, cand[i].br);
            if done.contains(&(h, place)) {
                continue;
            }
            let link = lists[rsid][run].link.unwrap();
            let w = words(&lists[rsid][run].text)?;
            let href = strip(self.a(link, "href")).to_string();
            let here = href.starts_with('#');
            let again = titles.get(&w).map_or(0, |s| s.len()) > 1 && (here || places.get(&w).map_or(0, |s| s.len()) > 1);
            let mut names = vec![];
            for x in self.self_ancs(link) {
                if x == h || Some(x) == self.dom.par(h) {
                    break;
                }
                for k in ["class", "id", "rel", "title", "aria-label"] {
                    names.push(self.a(x, k).to_string());
                }
            }
            let edit = rxs::p_search(EDIT, 2, &href)? as i32 + rxs::p_search(EDIT, 2, &names.join(" "))? as i32;
            let digits = {
                let d = w.replace(' ', "");
                !d.is_empty() && crate::util::isdigit(&d)?
            };
            if (br as i32 + again as i32 + here as i32 + edit) < 2 || (place != 0 && edit == 0) || digits || self.file_href(link)? {
                done.insert((h, place));
                continue;
            }
            let run_ps = lists[rsid][run].ps.clone();
            for p in run_ps {
                self.set_text(p.e, p.tail, String::new());
            }
            for (part, chars, right) in [(0..run, format!("{}{}", OPEN, SEP), true), (run + 1..lists[rsid].len(), format!("{}{}", CLOSE, SEP), false)] {
                let mut ps: Vec<Piece> = lists[rsid][part].iter().filter(|r| r.link.is_none()).flat_map(|r| r.ps.iter().cloned()).collect();
                if right {
                    ps.reverse();
                }
                for p in ps {
                    let t = self.ptext(&p).to_string();
                    let n = if right { t.trim_end_matches(|c| chars.contains(c)) } else { t.trim_start_matches(|c| chars.contains(c)) }.to_string();
                    let stop = !n.is_empty();
                    self.set_text(p.e, p.tail, n);
                    if stop {
                        break;
                    }
                }
            }
        }
        Ok(())
    }

    pub fn landmarks(&mut self, body: Id) -> R<()> {
        let roles: Vec<Id> = self.descendants(body).into_iter().filter(|&x| self.dom.is_el(x) && self.dom.attr(x, "role").is_some()).collect();
        for x in roles {
            if !matches!(self.tn(x), "div" | "section" | "ul" | "ol" | "p" | "span" | "center" | "form") {
                continue;
            }
            let low = super::utl::lower(self.a(x, "role"))?;
            let r = low.split(is_space).find(|s| !s.is_empty());
            if r == Some("search") && self.dom.par(x).is_some() && !self.has(x, &["h1", "h2", "h3", "h4", "h5", "h6", "table", "pre", "blockquote", "dl"]) {
                self.dom.drop_tree(x);
                continue;
            }
            let new = match r {
                Some("navigation") => Some("nav"),
                Some("banner") => Some("header"),
                Some("contentinfo") => Some("footer"),
                Some("complementary") => Some("aside"),
                _ => None,
            };
            if let Some(new) = new {
                if self.tn(x) != "form" {
                    let t = self.txt_len(x);
                    if new != "nav" || (2 * self.linktext(x) >= t && t > 0) {
                        let id = self.dom.tag_id(new);
                        self.dom.n[x as usize].tag = id;
                    }
                }
            }
        }
        Ok(())
    }
    pub fn prune_noprint(&mut self, root: Id) -> R<()> {
        const NOPRINT: &str = r"(^|\s)(no-?print|not?-?printable|d-print-none|hidden-print|print[-_]?(?:hidden|hide|none)|hide[-_](?:on[-_]|for[-_])?print|screen[-_]only)(\s|$)";
        const PAPER: &str = r"(^|\s)(print-?only|only-?print|visible-print(?:-\w+)?|print-?(?:footer|header))(\s|$)";
        let xs: Vec<Id> = self.descendants(root).into_iter().filter(|&x| self.dom.is_el(x) && self.dom.attr(x, "class").is_some()).collect();
        for x in xs {
            if x == root || self.dom.par(x).is_none() || matches!(self.tn(x), "td" | "th" | "tr" | "tbody") {
                continue;
            }
            let c = self.a(x, "class").to_string();
            if rxs::p_search(PAPER, 2, &c)? || (c.split(is_space).any(|w| w == "d-none") && c.contains("d-print-")) {
                if 3 * self.txt_len(x) < self.txt_len(root) {
                    self.dom.drop_tree(x);
                }
            } else if rxs::p_search(NOPRINT, 2, &c)? && !matches!(self.tn(x), "h1" | "h2" | "h3" | "h4" | "h5" | "h6" | "table" | "pre" | "blockquote" | "dl") && self.txt_len(x) <= 300 && !self.has(x, &["h1", "h2", "h3", "h4", "h5", "h6", "table", "pre", "blockquote", "dl"]) {
                let mut file = false;
                for a in self.all(x, &["a"]) {
                    if self.file_href(a)? {
                        file = true;
                        break;
                    }
                }
                if !file {
                    self.dom.drop_tree(x);
                }
            }
        }
        Ok(())
    }

    pub fn skip(&mut self, x: Id) -> R<bool> {
        if !self.dom.is_el(x) {
            return Ok(true);
        }
        if super::rd::is_drop(self.tg(x)) || self.tn(x) == "nav" || self.hidden(x)? {
            return Ok(true);
        }
        if self.tn(x) == "footer" && !self.content_footer(x)? {
            return Ok(true);
        }
        if self.tn(x) == "aside" {
            if let Some(p) = self.dom.par(x) {
                if !self.content_aside(x, p)? {
                    return Ok(true);
                }
            }
        }
        Ok(false)
    }
    fn inner(&mut self, x: Id, last: bool) -> R<Option<Id>> {
        if self.tn(x) == "img" {
            return Ok(Some(x));
        }
        if !last && !strip(self.dom.text(x)).is_empty() {
            return Ok(Some(x));
        }
        let mut kids = self.ch(x);
        if last {
            kids.reverse();
        }
        for c in kids {
            if last && !strip(self.dom.tail(c)).is_empty() {
                return Ok(Some(x));
            }
            if !self.skip(c)? {
                if let Some(r) = self.inner(c, last)? {
                    return Ok(Some(r));
                }
            }
            if !last && !strip(self.dom.tail(c)).is_empty() {
                return Ok(Some(x));
            }
        }
        Ok(if last && !strip(self.dom.text(x)).is_empty() { Some(x) } else { None })
    }
    fn near(&mut self, x: Id, root: Id, back: bool) -> R<Option<Id>> {
        let mut x = Some(x);
        while let Some(cur) = x {
            if cur == root {
                break;
            }
            let par = match self.dom.par(cur) {
                Some(p) => p,
                None => return Ok(None),
            };
            let mut n = cur;
            loop {
                if !back && !strip(self.dom.tail(n)).is_empty() {
                    return Ok(Some(par));
                }
                let m = if back { self.dom.prev_sib(n) } else { self.dom.next_sib(n) };
                n = match m {
                    Some(m) => m,
                    None => break,
                };
                if back && !strip(self.dom.tail(n)).is_empty() {
                    return Ok(Some(par));
                }
                if !self.skip(n)? {
                    if let Some(r) = self.inner(n, back)? {
                        return Ok(Some(r));
                    }
                }
            }
            if back && !strip(self.dom.text(par)).is_empty() {
                return Ok(Some(par));
            }
            x = Some(par);
        }
        Ok(None)
    }
    fn title_of(&self, x: Option<Id>) -> Option<Id> {
        x.and_then(|x| self.self_ancs(x).into_iter().find(|&a| is_heads(self.tn(a))))
    }
    pub fn orphan_title(&mut self, root: Id, x: Id) -> R<Option<Id>> {
        let n = self.near(x, root, true)?;
        let h = match self.title_of(n) {
            Some(h) => h,
            None => return Ok(None),
        };
        if self.tn(h) == "h1" || !self.is_under(h, root) || self.txt_len(h) > 120 {
            return Ok(None);
        }
        if let Some(n) = self.near(x, root, false)? {
            match self.title_of(Some(n)) {
                Some(g) if self.tn(g) <= self.tn(h) => {}
                _ => return Ok(None),
            }
        }
        let to: Vec<String> = self.all(x, &["a"]).iter().map(|&a| strip(self.a(a, "href")).to_string()).collect();
        if self.first(root, &["h1", "h2", "h3", "h4", "h5", "h6"]) == Some(h) && !(!to.is_empty() && to.iter().all(|t| t.starts_with('#'))) {
            return Ok(None);
        }
        Ok(Some(h))
    }
    pub fn emptied_by_nav(&mut self, root: Id) -> R<()> {
        for x in self.all(root, &["nav"]) {
            if self.dom.par(x).is_some() {
                if let Some(h) = self.orphan_title(root, x)? {
                    self.dom.drop_tree(h);
                }
            }
        }
        Ok(())
    }

    fn pager(&mut self, links: &[Id], x: Id) -> R<bool> {
        if links.len() > 2 {
            return Ok(false);
        }
        let mut all_rel = true;
        for &a in links {
            let l = super::utl::lower(self.a(a, "rel"))?;
            if !l.split(is_space).any(|w| matches!(w, "prev" | "previous" | "next")) {
                all_rel = false;
                break;
            }
        }
        if all_rel {
            return Ok(true);
        }
        let to: Vec<String> = links.iter().map(|&a| strip(self.a(a, "href")).to_string()).collect();
        if (to.len() == 2 && !apart(&to[0], &to[1])?) || (to.len() == 1 && !(to[0].starts_with('?') && to[0].chars().any(|c| c.is_ascii_digit() || crate::unitab::is_nd(c)))) {
            return Ok(false);
        }
        let mut lab = 0;
        for &a in links {
            let row = self.ancs(a).into_iter().find(|&p| p == x || matches!(self.tn(p), "li" | "tr" | "p" | "div")).unwrap_or(x);
            let t = self.txt(row);
            let at = self.txt(a);
            let k: i64 = match t.find(at.as_str()) {
                Some(b) => len(&t[..b]) as i64,
                None => -1,
            };
            if 0 < k && k <= 16 && alnum(&t.chars().take(k as usize).collect::<String>()) && self.all(row, &["a"]).iter().filter(|&&b| !self.a(b, "href").is_empty()).count() == 1 {
                lab += 1;
            }
        }
        Ok(lab == links.len())
    }
    pub fn rel_bars(&mut self, root: Id) -> R<()> {
        const NAV_REL: [&str; 11] = ["prev", "previous", "next", "up", "start", "first", "last", "contents", "toc", "index", "top"];
        let is_nav = |s: &str| -> R<bool> { Ok(super::utl::lower(s)?.split(is_space).any(|w| NAV_REL.contains(&w) || w == "home")) };
        for a in self.all(root, &["a"]) {
            if !is_nav(self.a(a, "rel"))? || !self.is_under(a, root) {
                continue;
            }
            let mut best = None;
            for x in self.ancs(a) {
                let t = self.tn(x);
                if x == root || matches!(t, "body" | "html" | "tr" | "tbody" | "thead" | "table") || is_heads(t) {
                    break;
                }
                let links: Vec<Id> = self.all(x, &["a"]).into_iter().filter(|&e| !self.a(e, "href").is_empty()).collect();
                let mut ok = true;
                for &e in &links {
                    if !is_nav(self.a(e, "rel"))? {
                        ok = false;
                        break;
                    }
                }
                let extra = self.txt_len(x) as i64 - links.iter().map(|&e| self.txt_len(e) as i64).sum::<i64>();
                if !ok || extra > 16 * links.len() as i64 || self.has(x, &["h1", "h2", "h3", "h4", "h5", "h6", "pre", "blockquote", "dl", "table"]) {
                    break;
                }
                if matches!(self.tn(x), "div" | "p" | "ul" | "ol" | "center" | "td" | "nav") {
                    best = Some(x);
                }
            }
            if let Some(b) = best {
                self.dom.drop_tree(b);
            }
        }
        Ok(())
    }
    pub fn prune_tail(&mut self, root: Id) -> R<()> {
        const SITE_LINK: &str = r"(?!(?:[a-z][a-z0-9+.-]*:|//|#))\S";
        const LINKBOX: &str = r"(^|[\s_-])[a-z]*links($|[\s_-])";
        let total = self.txt_len(root);
        for _ in 0..3 {
            let mut x = self.inner(root, true)?;
            let mut best = None;
            while let Some(cur) = x {
                if cur == root {
                    break;
                }
                let t = self.txt_len(cur);
                if t > 400 || self.has(cur, &["h1", "h2", "h3", "h4", "h5", "h6", "dl", "dt", "pre", "blockquote"]) {
                    break;
                }
                let links: Vec<Id> = self.all(cur, &["a"]).into_iter().filter(|&a| !self.a(a, "href").is_empty() && alnum(&self.txt(a))).collect();
                if matches!(self.tn(cur), "ul" | "ol" | "div" | "p" | "table" | "section" | "nav") && !links.is_empty() && t as i64 - links.iter().map(|&a| self.txt_len(a) as i64).sum::<i64>() <= 16 * links.len() as i64 {
                    let mut site = true;
                    for &a in &links {
                        let h = strip(self.a(a, "href")).to_string();
                        let re = rxs::pat(SITE_LINK, 2)?;
                        let m = re.exec(&rxs::chars(&h), 0, crate::structure::re::Mode::Match, false).map_err(|_| Bail("regex step limit".into()))?.is_some();
                        if !m || self.file_href(a)? {
                            site = false;
                            break;
                        }
                    }
                    if site && (self.pager(&links, cur)? || (links.len() >= 2 && rxs::p_search(LINKBOX, 2, &format!("{} {}", self.a(cur, "class"), self.a(cur, "id")))?)) {
                        best = Some(cur);
                    }
                }
                x = self.dom.par(cur);
            }
            let best = match best {
                Some(b) => b,
                None => return Ok(()),
            };
            if total < 200 + self.txt_len(best) {
                return Ok(());
            }
            let n = self.near(best, root, true)?;
            if self.title_of(n).is_some() {
                return Ok(());
            }
            self.dom.drop_tree(best);
        }
        Ok(())
    }
    pub fn prune_smallform(&mut self, root: Id) -> R<()> {
        for f in self.all(root, &["form"]) {
            if f == root || self.dom.par(f).is_none() || self.has(f, &["table", "pre", "blockquote", "dl", "ul", "ol", "img"]) {
                continue;
            }
            let hs = self.all(f, &["h1", "h2", "h3", "h4", "h5", "h6"]).len();
            let mut ctl = 0;
            for c in self.all(f, &["input", "select", "textarea"]) {
                if !matches!(super::utl::lower(self.a(c, "type"))?.as_str(), "hidden" | "submit" | "button" | "image" | "reset") {
                    ctl += 1;
                }
            }
            let mut send = self.has(f, &["button"]);
            if !send {
                for c in self.all(f, &["input"]) {
                    if matches!(super::utl::lower(self.a(c, "type"))?.as_str(), "submit" | "image" | "button") {
                        send = true;
                        break;
                    }
                }
            }
            let ps = self.all_pieces(f)?;
            let mut w = vec![];
            for p in ps {
                w.push(words(self.ptext(&p))?);
            }
            let w = w.join(" ");
            if hs <= 1 && ctl <= 3 && send && len(&w) <= if hs > 0 { 60 } else { 40 } {
                let h = if hs == 0 { self.orphan_title(root, f)? } else { None };
                self.dom.drop_tree(f);
                if let Some(h) = h {
                    self.dom.drop_tree(h);
                }
            }
        }
        for b in self.all(root, &["label"]) {
            if self.dom.tail(b).is_empty() && self.dom.next_sib(b).is_some() {
                self.dom.n[b as usize].tail = " ".into();
            }
        }
        Ok(())
    }
    fn all_pieces(&mut self, x: Id) -> R<Vec<Piece>> {
        let mut ps = vec![];
        self.pieces_skip(x, None, &mut ps)?;
        Ok(ps)
    }
    fn pieces_skip(&mut self, e: Id, link: Option<Id>, out: &mut Vec<Piece>) -> R<()> {
        if !self.dom.text(e).is_empty() {
            out.push(Piece { e, tail: false, link });
        }
        for c in self.ch(e) {
            if self.dom.is_el(c) && !self.skip(c)? {
                let l = if self.tn(c) == "a" && !self.a(c, "href").is_empty() { Some(c) } else { link };
                self.pieces_skip(c, l, out)?;
            }
            if !self.dom.tail(c).is_empty() {
                out.push(Piece { e: c, tail: true, link });
            }
        }
        Ok(())
    }
    pub fn prune_toplinks(&mut self, root: Id, body: Id) -> R<()> {
        let mut lines: Vec<(Id, Id, String, String)> = vec![];
        let mut start: HashMap<String, bool> = HashMap::new();
        start.insert("#top".into(), true);
        for a in self.all(root, &["a"]) {
            let t = super::utl::lower(strip(self.a(a, "href")))?;
            let w = self.txt(a);
            if !t.starts_with('#') || !alnum(&w) {
                continue;
            }
            let mut x = a;
            loop {
                match self.dom.par(x) {
                    Some(p) if p != root => {
                        let pt = self.tn(p);
                        if matches!(pt, "td" | "th" | "li" | "body" | "nav") || is_heads(pt) || self.txt(p) != w {
                            break;
                        }
                        x = p;
                    }
                    _ => break,
                }
            }
            if x == a {
                let before = match self.dom.prev_sib(a) {
                    None => self.dom.par(a).map_or("", |p| self.dom.text(p)),
                    Some(p) => self.dom.tail(p),
                };
                if !strip(self.dom.tail(a)).is_empty() || !strip(before).is_empty() || [self.dom.prev_sib(a), self.dom.next_sib(a)].into_iter().flatten().any(|n| !self.dom.is_el(n) || is_inline(self.tn(n))) {
                    continue;
                }
            }
            if is_inline(self.tn(x)) || matches!(self.tn(x), "p" | "div" | "center") {
                lines.push((a, x, t, w));
            }
        }
        let mut place: HashMap<String, Id> = HashMap::new();
        if lines.iter().any(|l| !start.contains_key(&l.2) && l.2 != "#") {
            for e in self.descendants(body) {
                for k in ["id", "name"] {
                    if self.dom.is_el(e) && !self.a(e, k).is_empty() {
                        place.entry(self.a(e, k).to_string()).or_insert(e);
                    }
                }
            }
        }
        let counts: Vec<(String, String)> = lines.iter().map(|l| (l.2.clone(), l.3.clone())).collect();
        for (a, x, t, w) in lines {
            if !start.contains_key(&t) && t != "#" {
                let href: String = strip(self.a(a, "href")).chars().skip(1).collect();
                let v = match place.get(&href) {
                    Some(&y) => self.near(y, body, true)?.is_none() && !self.is_under(a, y),
                    None => false,
                };
                start.insert(t.clone(), v);
            }
            if start.get(&t) == Some(&true) || (t == "#" && counts.iter().filter(|o| o.0 == "#" && o.1 == w).count() >= 2) {
                if self.dom.par(x).is_some() {
                    self.dom.drop_tree(x);
                }
            }
        }
        Ok(())
    }

    fn mark_re(&self, t: &str) -> R<bool> {
        rxs::p_full(r"[\[(]?\s*(?:\d{1,3}|[a-z]{1,2}|[ivx]{1,5}|[*\u2020\u2021\u00a7\u203b#]{1,3})\s*[\])]?", 2, t)
    }
    fn mark_of(&self, a: Id) -> R<Option<Id>> {
        let w = self.txt(a);
        let mut x = a;
        while let Some(p) = self.dom.par(x) {
            if self.tn(x) != "sup" && is_inline(self.tn(p)) {
                let t = self.txt(p);
                if self.mark_re(if t.is_empty() { "-" } else { &t })? {
                    x = p;
                    continue;
                }
            }
            break;
        }
        let xt = self.txt(x);
        if w.is_empty() || !self.mark_re(&xt)? {
            return Ok(None);
        }
        Ok(if self.tn(x) == "sup" || self.has(x, &["sup"]) || xt.chars().next().map_or(true, |c| c == '[' || c == '(') || self.a(a, "role").contains("noteref") { Some(x) } else { None })
    }
    fn word_of_its_own(&self, x: Id) -> R<bool> {
        if self.tn(x) == "sup" || self.has(x, &["sup"]) || self.ancs(x).iter().take(2).any(|&e| self.tn(e) == "sup") {
            return Ok(false);
        }
        let t = match self.dom.prev_sib(x) {
            Some(p) => {
                let t = self.dom.tail(p).to_string();
                if t.is_empty() {
                    if !self.dom.is_el(p) {
                        bail!("notemark: mark after a comment");
                    }
                    self.dom.itertext(p)
                } else {
                    t
                }
            }
            None => self.dom.par(x).map_or(String::new(), |p| self.dom.text(p).to_string()),
        };
        Ok(match t.chars().next_back() {
            None => true,
            Some(c) => is_space(c) || c == '(' || c == '\u{a0}',
        })
    }
    pub fn note_marks(&mut self, body: Id) -> R<()> {
        let links: Vec<Id> = self.all(body, &["a"]).into_iter().filter(|&a| self.a(a, "href").starts_with('#') && len(self.a(a, "href")) > 1).collect();
        if links.is_empty() {
            return Ok(());
        }
        let mut place: HashMap<String, Id> = HashMap::new();
        for e in self.els(body) {
            for k in ["id", "name"] {
                if !self.a(e, k).is_empty() {
                    place.entry(self.a(e, k).to_string()).or_insert(e);
                }
            }
        }
        let letters = |t: &str| -> R<String> { super::utl::lower(&t.chars().filter(|&c| isal(c)).collect::<String>()) };
        let mut marks: Vec<(Id, Id, Id)> = vec![];
        let mut dead: Vec<(Id, Id)> = vec![];
        for a in links {
            if let Some(x) = self.mark_of(a)? {
                let h = self.a(a, "href")[1..].to_string();
                let mut n = place.get(&h).copied();
                if n.is_none() && h.contains('%') {
                    n = place.get(&unquote(&h)?).copied();
                }
                match n {
                    Some(n) => marks.push((a, x, n)),
                    None => dead.push((a, x)),
                }
            }
        }
        if !dead.is_empty() {
            let mut first: HashSet<String> = HashSet::new();
            for b in self.all(body, &["p", "li", "div", "td", "dd", "dt", "small"]) {
                let t = self.txt(b);
                if !t.is_empty() {
                    first.insert(t.chars().take(8).collect::<String>().replace(' ', ""));
                }
            }
            for (_a, x) in dead {
                let w = self.txt(x).replace(' ', "");
                if self.dom.par(x).is_some() && !first.iter().any(|f| f.starts_with(&w)) && !self.word_of_its_own(x)? {
                    self.dom.drop_tree(x);
                }
            }
        }
        for (a, x, n) in marks {
            if self.a(x, "role").contains("noteref") && self.a(a, "role").is_empty() {
                let v = self.a(x, "role").to_string();
                self.dom.set_attr(a, "role", &v);
            }
            let mut near = vec![Some(x), Some(a), self.dom.prev_sib(x), self.dom.next_sib(x), self.dom.par(x)];
            near.extend(self.dom.iter(x).map(Some));
            let mut here: HashSet<String> = HashSet::new();
            for e in near.into_iter().flatten() {
                for k in ["id", "name"] {
                    if self.dom.is_el(e) && !self.a(e, k).is_empty() {
                        here.insert(self.a(e, k).to_string());
                    }
                }
            }
            let mut bx = n;
            loop {
                let p = self.dom.par(bx);
                if (!alnum(&self.txt(bx)) && p.is_some() && p != Some(body)) || (is_inline(self.tn(bx)) && p.is_some()) {
                    bx = p.unwrap();
                } else {
                    break;
                }
            }
            let bs: Vec<Id> = self.all(bx, &["a"]).into_iter().filter(|&b| {
                let h = self.a(b, "href");
                h.starts_with('#') && here.contains(&h[1..])
            }).collect();
            for b in bs {
                let (w, lab) = (letters(&self.txt(b))?, letters(&self.txt(x))?);
                if self.dom.par(b).is_none() || (!w.is_empty() && w == lab) || self.txt_len(b) > 20 || len(&letters(&self.txt(bx))?) <= len(&w) + len(&lab) {
                    continue;
                }
                let mut p = self.dom.par(b);
                self.dom.drop_tree(b);
                while let Some(cur) = p {
                    if cur == bx || !is_inline(self.tn(cur)) || alnum(&self.txt(cur)) || self.has(cur, &["img", "a"]) {
                        break;
                    }
                    let q = self.dom.par(cur);
                    self.dom.drop_tree(cur);
                    p = q;
                }
            }
        }
        Ok(())
    }

    pub fn self_marks(&mut self, body: Id) {
        for a in self.all(body, &["a"]) {
            let to = strip(self.a(a, "href")).to_string();
            if len(&to) < 2 || !to.starts_with('#') || self.dom.par(a).is_none() || alnum(&self.txt(a)) || (self.dom.desc(a).any(|x| x != a && self.tn(x) == "img") && self.txt(a).is_empty()) {
                continue;
            }
            let mut bx = self.dom.par(a).unwrap();
            while is_inline(self.tn(bx)) || self.tn(bx) == "code" {
                match self.dom.par(bx) {
                    Some(p) => bx = p,
                    None => break,
                }
            }
            let id = &to[1..];
            let mut cands = self.ancs(a);
            if self.dom.n_kids(bx) < 60 {
                cands.extend(self.dom.iter(bx));
            }
            if cands.iter().any(|&x| self.dom.attr(x, "id") == Some(id) || self.dom.attr(x, "name") == Some(id)) {
                self.dom.drop_tree(a);
            }
        }
    }
    pub fn own_title(&mut self, root: Id, body: Id) -> R<()> {
        let t = self.dom.desc(root).find(|&x| x != root && self.dom.is_el(x) && self.tn(x) == "title");
        let mut parts = vec![];
        if let Some(t) = t {
            for x in rxs::split(80, &self.txt(t))? {
                if !x.is_empty() {
                    let k = key(&x)?;
                    if !k.is_empty() {
                        parts.push(k);
                    }
                }
            }
        }
        if parts.is_empty() {
            return Ok(());
        }
        let mut own: HashSet<String> = HashSet::new();
        for e in self.descendants(root) {
            if !self.dom.is_el(e) {
                continue;
            }
            let hit = (self.tn(e) == "link" && self.a(e, "rel") == "canonical") || (self.tn(e) == "meta" && self.a(e, "property") == "og:url");
            if hit {
                let v = if !self.a(e, "href").is_empty() { self.a(e, "href") } else { self.a(e, "content") };
                own.insert(address(v)?);
            }
        }
        own.remove("");
        let mut heads = vec![];
        for h in self.all(body, &["h1", "h2", "h3", "h4", "h5", "h6"]) {
            heads.push((h, key(&self.txt(h))?));
        }
        let said: HashSet<String> = heads.iter().map(|h| h.1.clone()).collect();
        for (h, k) in heads {
            let links = self.all(h, &["a"]);
            if len(&k) < 2 || !parts.contains(&k) || links.len() != 1 || key(&self.txt(links[0]))? != k {
                continue;
            }
            let to = address(self.a(links[0], "href"))?;
            if to.is_empty() {
                continue;
            }
            let last_seg = to.split('?').next().unwrap_or("").rsplit('/').next().unwrap_or("").to_string();
            let stem = match last_seg.rsplit_once('.') {
                Some((a, _)) => a.to_string(),
                None => last_seg,
            };
            if !(own.contains(&to) || to.chars().any(crate::pyuni::re_digit::<char>) || key(&stem)? == k) || (Some(&k) == parts.last() && parts.len() > 1 && parts[..parts.len() - 1].iter().any(|q| said.contains(q))) {
                continue;
            }
            self.drop_tag(links[0]);
            return Ok(());
        }
        Ok(())
    }
    pub fn drop_tag(&mut self, c: Id) {
        let p = match self.dom.par(c) {
            Some(p) => p,
            None => return,
        };
        let text = std::mem::take(&mut self.dom.n[c as usize].text);
        if !text.is_empty() {
            match self.dom.prev_sib(c) {
                Some(pr) => self.dom.n[pr as usize].tail.push_str(&text),
                None => self.dom.n[p as usize].text.push_str(&text),
            }
        }
        for k in self.ch(c) {
            self.add_prev(c, k);
        }
        self.dom.drop_tree(c);
    }
    pub fn add_next(&mut self, r: Id, c: Id) {
        if r == c {
            return;
        }
        self.dom.unlink(c);
        self.dom.insert_after(r, c);
    }
    pub fn add_prev(&mut self, r: Id, c: Id) {
        if r == c {
            return;
        }
        self.dom.unlink(c);
        match self.dom.prev_sib(r) {
            Some(p) => self.dom.insert_after(p, c),
            None => {
                let p = self.dom.n[r as usize].par;
                if p == NONE {
                    return;
                }
                self.dom.n[c as usize].par = p;
                self.dom.n[c as usize].prev = NONE;
                self.dom.n[c as usize].next = r;
                self.dom.n[r as usize].prev = c;
                self.dom.n[p as usize].first = c;
            }
        }
    }
    pub fn new_tag(&mut self, tag: &str, attrs: Vec<(String, String)>) -> Id {
        let t = self.dom.tag_id(tag);
        self.dom.new_el(t, attrs)
    }
    pub fn set_tag(&mut self, x: Id, tag: &str) {
        let t = self.dom.tag_id(tag);
        self.dom.n[x as usize].tag = t;
    }
    pub fn take_text(&mut self, x: Id) -> String {
        std::mem::take(&mut self.dom.n[x as usize].text)
    }
    pub fn take_tail(&mut self, x: Id) -> String {
        std::mem::take(&mut self.dom.n[x as usize].tail)
    }
}

fn address(u: &str) -> R<String> {
    let s = rxs::p_sub(r"^(?:[a-z][a-z0-9+.-]*:)?//[^/?#]*", 2, "", strip(u))?;
    Ok(s.split('#').next().unwrap_or("").trim_end_matches('/').to_string())
}
fn unquote(s: &str) -> R<String> {
    let b = s.as_bytes();
    let mut o = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'%' && i + 2 < b.len() && b[i + 1].is_ascii_hexdigit() && b[i + 2].is_ascii_hexdigit() {
            let h = |c: u8| (c as char).to_digit(16).unwrap_or(0) as u8;
            o.push(h(b[i + 1]) * 16 + h(b[i + 2]));
            i += 3;
        } else {
            o.push(b[i]);
            i += 1;
        }
    }
    String::from_utf8(o).map_err(|_| Bail("unquote: not utf-8".into()))
}
fn apart(a: &str, b: &str) -> R<bool> {
    let split = |s: &str| -> R<(String, Vec<i64>)> {
        let mut shape = String::new();
        let mut nums = vec![];
        let mut cur = String::new();
        for c in s.chars().chain(std::iter::once('\0')) {
            if c.is_ascii_digit() || crate::unitab::is_nd(c) {
                if !c.is_ascii() || cur.len() > 15 {
                    return Err(Bail("apart: digits".into()));
                }
                cur.push(c);
            } else {
                if !cur.is_empty() {
                    nums.push(cur.parse::<i64>().unwrap_or(0));
                    cur.clear();
                    shape.push('0');
                }
                shape.push(c);
            }
        }
        Ok((shape, nums))
    };
    let (sa, na) = split(a)?;
    let (sb, nb) = split(b)?;
    if sa != sb {
        return Ok(false);
    }
    let d: Vec<i64> = na.iter().zip(nb.iter()).filter(|(p, q)| p != q).map(|(p, q)| (p - q).abs()).collect();
    Ok(d.len() == 1 && d[0] >= 2)
}

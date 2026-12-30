// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use super::dom::*;
use super::rd::Rd;
use super::rxs;
use super::webctl::*;
use super::webfix::IMGFILE;
use crate::tir::ir::*;
use crate::tir::sym::*;
use crate::util::{is_space, strip, Bail, R};
use std::collections::{HashMap, HashSet};

pub const ADDRESS: &str = "data-atparser-address";
const PIECE: [&str; 13] = ["span", "a", "strong", "b", "em", "i", "time", "label", "small", "abbr", "data", "cite", ""];
const NAMED: &str = r"(?!Mso|Apple-|SpellE|GramE)[A-Za-z][A-Za-z_-]{2,}";
const SETAPART: &str = r"(?:^|;)\s*(?:display|float|width|min-width|margin|padding|position)[\w-]*\s*:";
const JOSA: &str = "(?:\u{c740}|\u{b294}|\u{c774}|\u{ac00}|\u{c744}|\u{b97c}|\u{c758}|\u{c5d0}|\u{c640}|\u{acfc}|\u{b3c4}|\u{b85c}|\u{c73c}\u{b85c}|\u{c5d0}\u{c11c}|\u{c5d0}\u{ac8c}|\u{cc98}\u{b7fc}|\u{bcf4}\u{b2e4}|\u{ae4c}\u{c9c0}|\u{bd80}\u{d130}|\u{b9cc}|\u{b780}|\u{c774}\u{b780}|\u{b77c}\u{b294}|\u{c774}\u{b77c}\u{b294}|\u{c785}\u{b2c8}\u{b2e4}|\u{c774}\u{ba70}|\u{ba70}|\u{d558}\u{ace0}|\u{c774}\u{b098}|\u{b9c8}\u{b2e4}|\u{bc16}\u{c5d0})(?=[\\s,.)]|$)";
pub const TABWORD: &str = r"(?:^|[\s_-])tab(?!l(?:e|et)|ul)";
const OPENS: [&str; 5] = ["aria-controls", "data-bs-target", "data-target", "data-tab", "href"];
const RIGHTS: &str = "\u{a9}|\u{24d2}|\\(c\\)|all\\s+rights\\s+reserved|(?:19|20)\\d\\d|\u{baa8}\u{b4e0}\\s*\u{ad8c}\u{b9ac}|\u{c800}\u{c791}\u{ad8c}";

fn edge(s: &str, last: bool) -> bool {
    (if last { s.chars().next_back() } else { s.chars().next() }).map_or(false, isal)
}
pub fn name_words(hint: &str) -> R<String> {
    if !hint.chars().any(|c| c.is_ascii_uppercase()) {
        return Ok(hint.to_string());
    }
    let re = rxs::pat(r"(?<!\S)(?:[a-z]{3,}|[A-Z][a-z]{2,})(?:[A-Z][a-z]{2,})+\d*(?!\S)", 0)?;
    let ch = rxs::chars(hint);
    let mut out = String::new();
    let (mut pos, mut last) = (0usize, 0usize);
    while pos <= ch.len() {
        match re.exec(&ch, pos, crate::structure::re::Mode::Search, false).map_err(|_| Bail("regex step limit".into()))? {
            Some(m) => {
                let (a, b) = (m[0] as usize, m[1] as usize);
                out.extend(&ch[last..a]);
                for i in a..b {
                    if i > a && ch[i].is_ascii_uppercase() && ch[i - 1].is_ascii_lowercase() {
                        out.push('-');
                    }
                    out.push(ch[i]);
                }
                pos = b.max(pos + 1);
                last = b;
            }
            None => break,
        }
    }
    out.extend(&ch[last..]);
    Ok(out)
}

impl Rd {
    fn opens(&self, x: Id) -> Option<Id> {
        let h = self.first(x, &["h1", "h2", "h3", "h4", "h5", "h6"]);
        let mut e = h?;
        while e != x {
            let p = self.dom.par(e)?;
            if !strip(self.dom.text(p)).is_empty() {
                return None;
            }
            let mut q = self.dom.prev_sib(e);
            while let Some(s) = q {
                if !strip(self.dom.tail(s)).is_empty() || (self.dom.is_el(s) && !self.txt(s).is_empty()) {
                    return None;
                }
                q = self.dom.prev_sib(s);
            }
            e = p;
        }
        h
    }
    pub fn section_addresses(&mut self, body: Id) -> R<()> {
        let mut out = vec![];
        for x in self.all(body, &["section", "div", "article"]) {
            let i = self.a(x, "id").to_string();
            if i.is_empty() {
                continue;
            }
            let h = match self.opens(x) {
                Some(h) => h,
                None => continue,
            };
            let nodig = |s: String| s.trim_end_matches(crate::pyuni::re_digit::<char>).to_string();
            let (k, w) = (nodig(key(&i)?), nodig(key(&self.txt(h))?));
            let hit = !k.is_empty() && !w.is_empty() && (w == k || (w.ends_with(&k) && {
                let pre = &w[..w.len() - k.len()];
                !pre.is_empty() && crate::util::isdigit(pre)?
            }));
            let target = format!("#{}", i);
            if hit || self.all(h, &["a"]).iter().any(|&a| self.dom.attr(a, "href") == Some(target.as_str())) {
                out.push(x);
            }
        }
        if out.len() >= 3 {
            for x in out {
                self.dom.set_attr(x, ADDRESS, "1");
            }
        }
        Ok(())
    }
    pub fn rights_line(&self, x: Id, t: &str) -> R<bool> {
        Ok(rxs::p_search(RIGHTS, 2, t)? || (super::utl::lower(t)?.starts_with("copyright") && len(t) <= 60 && !self.self_ancs(x).iter().any(|&a| self.tn(a) == "a")))
    }
    pub fn of_one_kind(&self, s: Id, root: Id) -> bool {
        let c = super::utl::norm_ws(self.a(root, "class"));
        !c.is_empty() && self.tn(s) == self.tn(root) && super::utl::norm_ws(self.a(s, "class")) == c
    }
    fn plain_text(&self, x: Id) -> bool {
        self.own_letters(x) as f64 >= (2.0f64).max(0.5 * n_alpha(&self.txt(x)) as f64) && !self.has(x, &["button", "input", "select", "textarea", "iframe"])
    }
    fn sentences(&self, x: Id) -> bool {
        let t = self.txt(x);
        (t.split(' ').filter(|s| !s.is_empty()).count() >= 10 || wide(&t) >= 25) && self.plain_text(x)
    }
    pub fn name_chrome(&mut self, x: Id) -> R<bool> {
        if self.chrome_blk(x)? {
            return Ok(true);
        }
        let h = self.hint(x)?;
        rxs::search(63, &h)
    }
    fn table_cells_self(&self, c: Id) -> usize {
        let mut n = 0;
        let mut s = self.dom.prev_sib(c);
        while let Some(x) = s {
            if matches!(self.tn(x), "td" | "th") {
                n += 1;
            }
            s = self.dom.prev_sib(x);
        }
        n
    }
    pub fn table_region(&mut self, root: Id, body: Id) -> R<Id> {
        let mut cell = self.self_ancs(root).into_iter().find(|&a| matches!(self.tn(a), "td" | "th") || a == body);
        let mut rounds = 0;
        while let Some(c0) = cell {
            if c0 == body {
                break;
            }
            rounds += 1;
            if rounds > 40 {
                return Err(Bail("table_region: depth".into()));
            }
            let t = self.ancs(c0).into_iter().find(|&a| self.tn(a) == "table" || a == body).unwrap_or(body);
            if t == body {
                return Ok(root);
            }
            let cells = self.own_cells(t);
            if cells.len() > 3000 {
                return Err(Bail("table_region: cells".into()));
            }
            let col0 = self.table_cells_self(c0);
            let own0 = self.own_letters(c0) as f64;
            let mut hit = false;
            for &c in &cells {
                if c != c0 && (self.table_cells_self(c) == col0 || self.own_letters(c) as f64 >= 0.3 * own0) && self.sentences(c) && !self.name_chrome(c)? && !self.rights_text(&self.txt(c))? {
                    hit = true;
                    break;
                }
            }
            if hit {
                let wrap = self.new_tag("div", vec![]);
                self.add_prev(t, wrap);
                if !self.layout_table(t)? {
                    let tail = self.take_tail(t);
                    self.dom.append_move(wrap, t);
                    self.dom.n[wrap as usize].tail = tail;
                    return Ok(wrap);
                }
                for c in cells {
                    if c == c0 || (!self.name_chrome(c)? && !self.rights_text(&self.txt(c))? && 2 * self.linktext(c) <= self.txt_len(c)) {
                        self.set_tag(c, "div");
                        self.dom.n[c as usize].tail.clear();
                        self.dom.append_move(wrap, c);
                    }
                }
                self.dom.drop_tree(t);
                return Ok(wrap);
            }
            cell = self.ancs(t).into_iter().find(|&a| matches!(self.tn(a), "td" | "th") || a == body);
        }
        Ok(root)
    }
    pub fn rights_text(&self, t: &str) -> R<bool> {
        Ok(len(t) <= 800 && (rxs::search(65, t)? || rxs::p_search(super::webwalk::FOOT_LEGAL, 2, t)?))
    }
    pub fn stacked_cells(&mut self, t: Id) -> R<Option<Vec<Id>>> {
        let mut full = vec![];
        for c in self.own_cells(t) {
            if !self.txt(c).is_empty() || self.has(c, &["img", "svg", "picture", "video", "iframe", "input", "select", "textarea"]) {
                full.push(c);
            }
        }
        if full.is_empty() || (full.len() > 1 && full.iter().any(|&c| self.tn(c) == "th")) || self.ch(t).iter().any(|&c| self.tn(c) == "caption") {
            return Ok(None);
        }
        let parents: HashSet<Option<Id>> = full.iter().map(|&c| self.dom.par(c)).collect();
        if parents.len() < full.len() || (full.len() > 1 && self.ruled(t)?) {
            return Ok(None);
        }
        Ok(Some(full))
    }
    fn has_section(&mut self, s: Id) -> R<bool> {
        let els = self.els(s);
        if els.len() > 3000 {
            return Err(Bail("has_section: huge".into()));
        }
        'next: for e in els {
            if e == s {
                continue;
            }
            let mut chain = vec![e];
            for b in self.ancs(e) {
                if b != s && self.is_under(b, s) {
                    chain.push(b);
                }
            }
            for a in chain {
                if self.name_chrome(a)? {
                    continue 'next;
                }
            }
            if is_heads(self.tn(e)) {
                return Ok(self.own_letters(e) >= 2 && self.sentences(s));
            }
            if !strip(self.dom.text(e)).is_empty() {
                return Ok(false);
            }
        }
        Ok(false)
    }
    fn titled(&self, t: Id) -> Option<Id> {
        let mut rows = self.all(t, &["tr"]).into_iter().filter(|&tr| self.ancs(tr).into_iter().find(|&a| self.tn(a) == "table") == Some(t) && !self.txt(tr).is_empty());
        let first = rows.next();
        let below = rows.next();
        below?;
        let first = first?;
        let one: Vec<Id> = self.ch(first).into_iter().filter(|&c| matches!(self.tn(c), "td" | "th") && !self.txt(c).is_empty()).collect();
        if one.len() != 1 {
            return None;
        }
        let c = one[0];
        let n = self.txt_len(c);
        if !(2..=80).contains(&n) || 2 * self.linktext(c) > n {
            return None;
        }
        if self.tn(c) == "th" || !self.a(c, "bgcolor").is_empty() || !self.a(first, "bgcolor").is_empty() || self.has(c, &["b", "strong", "big"]) || self.dom.desc(c).any(|x| x != c && self.tn(x) == "font" && self.dom.attr(x, "size").is_some()) {
            Some(c)
        } else {
            None
        }
    }
    pub fn text_beside(&mut self, root: Id, body: Id) -> R<Id> {
        let mut before: Vec<Id> = vec![];
        let mut after: Vec<Id> = vec![];
        let mut like: Vec<Id> = vec![];
        let mut node = root;
        let size = n_alpha(&self.txt(root));
        #[derive(PartialEq, Clone, Copy)]
        enum K {
            No,
            Region,
            Like,
            Title,
            Text,
            Line,
        }
        let mut rounds = 0;
        while node != body && self.dom.par(node).is_some() {
            rounds += 1;
            if rounds > 60 {
                return Err(Bail("text_beside: depth".into()));
            }
            let par = self.dom.par(node).unwrap();
            if !matches!(self.tn(par), "table" | "thead" | "tbody" | "tfoot" | "tr") {
                let row: Vec<Id> = self.ch(par).into_iter().filter(|&s| s == node || (self.dom.is_el(s) && !self.txt(s).is_empty())).collect();
                if row.len() > 400 {
                    return Err(Bail("text_beside: wide".into()));
                }
                let own = if self.tn(node) == "table" && row.len() > 1 { self.titled(node) } else { None };
                let mut bx: Vec<(String, String)> = if own.is_some() { self.dom.n[node as usize].attrs.clone() } else { vec![] };
                bx.sort();
                let mut what = vec![];
                for &s in &row {
                    if s == node {
                        what.push(K::Region);
                        continue;
                    }
                    let t = self.tn(s).to_string();
                    let k = if self.name_chrome(s)? || self.rights_text(&self.txt(s))? {
                        K::No
                    } else if t == "table" {
                        let mut at = self.dom.n[s as usize].attrs.clone();
                        at.sort();
                        if own.is_some() && !at.is_empty() && at == bx && self.titled(s).is_some() {
                            K::Like
                        } else {
                            K::No
                        }
                    } else if is_heads(&t) {
                        if self.own_letters(s) >= 2 {
                            K::Title
                        } else {
                            K::No
                        }
                    } else if (t == "p" || t == "blockquote") && self.plain_text(s) {
                        if self.sentences(s) {
                            K::Text
                        } else {
                            K::Line
                        }
                    } else {
                        let same_keys = {
                            let a: HashSet<&String> = self.dom.n[s as usize].attrs.iter().map(|x| &x.0).collect();
                            let b: HashSet<&String> = self.dom.n[root as usize].attrs.iter().map(|x| &x.0).collect();
                            a == b
                        };
                        if matches!(t.as_str(), "div" | "section" | "article") && t == self.tn(root) && !self.dom.n[s as usize].attrs.is_empty() && same_keys && self.has_section(s)? {
                            K::Text
                        } else {
                            K::No
                        }
                    };
                    what.push(k);
                }
                let at = what.iter().position(|&k| k == K::Region).ok_or_else(|| Bail("text_beside: region".into()))?;
                let mut take: Vec<bool> = what.iter().map(|&k| k == K::Text || k == K::Like).collect();
                if what.contains(&K::Like) {
                    for (&s, &k) in row.iter().zip(&what) {
                        if k == K::Like {
                            like.push(s);
                        }
                    }
                    if let Some(own) = own {
                        if own != root && !self.is_under(root, own) {
                            before.insert(0, own);
                        }
                    }
                    let mut all = like.clone();
                    all.push(root);
                    if like.len() > 1 && !all.iter().any(|&s| self.has(s, &["h1", "h2", "h3", "h4", "h5", "h6"])) {
                        let mut cs = vec![own];
                        for &s in &like {
                            cs.push(self.titled(s));
                        }
                        for c in cs {
                            let c = c.ok_or_else(|| Bail("text_beside: untitled".into()))?;
                            let h = self.new_tag("h2", vec![]);
                            let tx = self.take_text(c);
                            self.dom.n[h as usize].text = tx;
                            for x in self.ch(c) {
                                self.dom.append_move(h, x);
                            }
                            self.dom.append(c, h);
                        }
                    }
                }
                for i in 1..row.len() {
                    take[i] = take[i] || (what[i] == K::Line && take[i - 1]);
                }
                for i in (0..row.len().saturating_sub(1)).rev() {
                    take[i] = take[i]
                        || (matches!(what[i], K::Line | K::Title) && take[i + 1])
                        || (what[i] == K::Title && i + 1 < at && take[i + 1..at].iter().any(|&x| x));
                }
                let mut b: Vec<Id> = row[..at].iter().zip(&take).filter(|x| *x.1).map(|x| *x.0).collect();
                b.extend(before);
                before = b;
                after.extend(row[at + 1..].iter().zip(&take[at + 1..]).filter(|x| *x.1).map(|x| *x.0));
            }
            node = par;
        }
        let mut add = before.clone();
        add.extend(after.iter().copied());
        if add.is_empty() || add.iter().filter(|x| !like.contains(x)).map(|&x| n_alpha(&self.txt(x))).sum::<i64>() > size {
            return Ok(root);
        }
        let wrap = self.new_tag("div", vec![]);
        self.add_prev(root, wrap);
        let mut all = before;
        all.push(root);
        all.extend(after);
        for x in all {
            self.dom.n[x as usize].tail.clear();
            self.dom.append_move(wrap, x);
        }
        Ok(wrap)
    }

    pub fn in_line(&self, x: Id, hint: &str) -> R<bool> {
        const FUNCTION: &str = r"(^|[\s_-])(nav|navi|menu|gnb|lnb|snb|breadcrumb|share|sns|login|cookie|popup|modal|skip|search|advert|survey|feedback)($|[\s_-]|\d)";
        if !matches!(self.tn(x), "span" | "a") || rxs::p_search(FUNCTION, 2, hint)? || self.has(x, &["button", "input", "select", "img", "svg", "ul", "ol", "table"]) {
            return Ok(false);
        }
        let t = self.txt(x);
        let links = self.all(x, &["a"]);
        if !alnum(&t) || links.len() > 1 {
            return Ok(false);
        }
        let before = match self.dom.prev_sib(x) {
            Some(p) => alnum(self.dom.tail(p)),
            None => self.dom.par(x).map_or(false, |p| alnum(self.dom.text(p))),
        };
        let after = alnum(self.dom.tail(x));
        if !links.is_empty() {
            return Ok(before && after);
        }
        Ok(after || (before && t.chars().any(alpha)))
    }
    pub fn label_gaps(&mut self, body: Id) -> R<()> {
        let mut skip: HashSet<Id> = HashSet::new();
        for x in self.els(body) {
            if matches!(self.tn(x), "pre" | "code" | "kbd" | "samp" | "tt" | "var" | "math" | "svg" | "ruby" | "sup" | "sub") || {
                let c = self.a(x, "class");
                c.contains("katex") || c.contains("mathjax") || c.contains("MathJax") || c.contains("hljs")
            } {
                if !skip.contains(&x) {
                    skip.extend(self.dom.iter(x));
                }
            }
        }
        let unit = |t: &str, u: &str| -> R<bool> {
            let last = t.chars().next_back().unwrap_or(' ');
            Ok(crate::util::isdigit(&last.to_string())? && u.chars().next().map_or(false, |c| ('\u{3040}'..='\u{d7a3}').contains(&c)) && strip(t).chars().next() != Some('0'))
        };
        let mut rows: Vec<((Option<Id>, String), Vec<(Id, Option<String>, bool)>)> = vec![];
        let mut row_at: HashMap<(Option<Id>, String), usize> = HashMap::new();
        let mut prose: HashMap<Id, bool> = HashMap::new();
        let pieces: Vec<Id> = self.all(body, &PIECE[..12]);
        if pieces.len() > 40000 {
            return Err(Bail("label_gaps: huge".into()));
        }
        for e in pieces {
            let t = self.dom.itertext(e);
            let bx = match self.dom.par(e) {
                Some(b) => b,
                None => continue,
            };
            if t.is_empty() || !edge(&t, true) || skip.contains(&e) {
                continue;
            }
            let tail = self.dom.tail(e).to_string();
            let n = if tail.is_empty() { self.dom.next_sib(e) } else { None };
            let u;
            if let Some(n) = n {
                let is_piece = PIECE[..12].contains(&self.tn(n));
                let mut uu = if is_piece { self.dom.itertext(n) } else { String::new() };
                if !edge(&uu, false) || skip.contains(&n) || (len(strip(&t)) < 2 && (uu.chars().next().map_or(false, |c| crate::pyuni::islower(c)) || len(strip(&uu)) < 2)) {
                    continue;
                }
                let style = [self.a(e, "style").to_string(), self.a(n, "style").to_string()];
                let mut apart = [false, false];
                for i in 0..2 {
                    apart[i] = rxs::p_search(SETAPART, 2, &style[i])?;
                }
                if (0..2).any(|i| {
                    let x = if i == 0 { e } else { n };
                    (!style[i].is_empty() || !self.a(x, "lang").is_empty()) && !apart[i]
                }) {
                    continue;
                }
                let running = *prose.entry(bx).or_insert_with(|| {
                    let mut s = self.dom.text(bx).to_string();
                    for c in self.dom.kids(bx) {
                        s.push_str(self.dom.tail(c));
                    }
                    alnum(&s)
                });
                let upper0 = uu.chars().next().map_or(false, |c| crate::pyuni::isupper(c));
                if (unit(&t, &uu)? && len(strip(&uu)) <= 3) || (running && !upper0 && !apart.iter().any(|&x| x)) {
                    continue;
                }
                let mut named = false;
                for x in [e, n] {
                    for c in self.a(x, "class").split(is_space).filter(|s| !s.is_empty()) {
                        if rxs::p_full(NAMED, 0, c)? {
                            named = true;
                        }
                    }
                }
                let (te, tnn) = (self.tn(e), self.tn(n));
                if named || style.iter().any(|s| !s.is_empty()) || matches!(te, "time" | "label") || matches!(tnn, "time" | "label") || (te == "a" && tnn == "a" && self.dom.attr(e, "href") != self.dom.attr(n, "href")) {
                    self.dom.n[e as usize].tail = " ".into();
                    continue;
                }
                uu.push_str(self.dom.tail(n));
                u = uu;
            } else {
                u = tail;
                if !edge(&u, false) || !matches!(self.tn(e), "span" | "strong" | "b" | "em") || !self.a(e, "style").is_empty() || !self.a(e, "lang").is_empty() || len(strip(&t)) < 2 {
                    continue;
                }
            }
            if self.dom.prev_sib(e).is_some() || !strip(self.dom.text(bx)).is_empty() || PIECE[..12].contains(&self.tn(bx)) {
                continue;
            }
            let mut whole = Some(self.txt(bx));
            let w = whole.as_deref().unwrap();
            let last = t.chars().next_back().unwrap_or(' ');
            let u0 = u.chars().next().unwrap_or(' ');
            let josa = {
                let re = rxs::pat(JOSA, 0)?;
                re.exec(&rxs::chars(&u), 0, crate::structure::re::Mode::Match, false).map_err(|_| Bail("regex step limit".into()))?.is_some()
            };
            if len(w) > 80 || unit(&t, &u)? || josa || (last.is_ascii_alphabetic() && crate::pyuni::islower(u0) && u0.is_ascii() && n.is_none()) {
                whole = None;
            }
            let dig = |c: char| -> R<bool> { crate::util::isdigit(&c.to_string()) };
            let number = whole.as_ref().map_or(false, |w| !w.is_empty() && len(w) <= 60) && self.tn(e) == "span" && dig(last)? != dig(u0)?;
            let k = (self.dom.par(bx), self.tn(bx).to_string());
            let i = *row_at.entry(k.clone()).or_insert_with(|| {
                rows.push((k, vec![]));
                rows.len() - 1
            });
            rows[i].1.push((e, whole, number));
        }
        for (_, r) in rows {
            let label = r.len() > 1 && r.iter().all(|x| x.1.as_ref().map_or(false, |w| !w.is_empty()));
            for (e, _, number) in r {
                if label || number {
                    self.dom.n[e as usize].tail.insert(0, ' ');
                }
            }
        }
        Ok(())
    }

    fn size_of(&self, x: Id) -> usize {
        self.dom.itertext(x).chars().filter(|&c| isal(c)).count()
    }
    fn tab_rows(&mut self, body: Id) -> R<Vec<(Id, Vec<(Id, Option<Id>)>)>> {
        let aria: Vec<Id> = self.descendants(body).into_iter().filter(|&x| self.dom.attr(x, "role") == Some("tablist")).collect();
        let loose: Vec<Id> = self.all(body, &["a"]).into_iter().filter(|&a| !self.a(a, "data-tab").is_empty() || (self.a(a, "href").starts_with('#') && len(self.a(a, "href")) > 1)).collect();
        let mut radio = false;
        for x in self.all(body, &["input"]) {
            if super::utl::lower(self.a(x, "type"))? == "radio" {
                radio = true;
                break;
            }
        }
        let radio: Vec<Id> = if radio { self.all(body, &["label"]).into_iter().filter(|&x| !self.a(x, "for").is_empty()).collect() } else { vec![] };
        if aria.is_empty() && loose.is_empty() && radio.is_empty() {
            return Ok(vec![]);
        }
        let mut order: HashMap<Id, usize> = HashMap::new();
        let mut ids: HashMap<String, Id> = HashMap::new();
        let mut by: HashMap<String, Id> = HashMap::new();
        for (i, x) in self.dom.iter(body).enumerate() {
            if self.dom.is_el(x) {
                order.insert(x, i);
                if !self.a(x, "id").is_empty() {
                    ids.entry(self.a(x, "id").to_string()).or_insert(x);
                }
                if !self.a(x, "aria-labelledby").is_empty() && self.a(x, "role") == "tabpanel" {
                    by.entry(self.a(x, "aria-labelledby").to_string()).or_insert(x);
                }
            }
        }
        let opens = |rd: &Rd, tab: Id| -> Option<Id> {
            let mut ys = vec![tab];
            ys.extend(rd.all(tab, &["a", "button"]));
            for y in ys {
                for k in OPENS {
                    if let Some(&b) = ids.get(strip(rd.a(y, k)).trim_start_matches('#')) {
                        if b != y {
                            return Some(b);
                        }
                    }
                }
            }
            by.get(rd.a(tab, "id")).copied()
        };
        let mut out: Vec<(Id, Vec<(Id, Option<Id>)>)> = vec![];
        let mut seen: HashSet<Id> = HashSet::new();
        let panels: Vec<Id> = if aria.is_empty() { vec![] } else { self.descendants(body).into_iter().filter(|&x| self.dom.attr(x, "role") == Some("tabpanel")).collect() };
        let at: Vec<usize> = panels.iter().map(|b| order[b]).collect();
        if aria.len() > 100 {
            return Err(Bail("tab_rows: huge".into()));
        }
        for (ri, &row) in aria.iter().enumerate() {
            let end = aria.get(ri + 1).map_or(usize::MAX, |r| order[r]);
            let tabs: Vec<Id> = self.descendants(row).into_iter().filter(|&t| self.a(t, "role") == "tab" && self.ancs(t).into_iter().find(|&a| a == row || self.a(a, "role") == "tab") .map_or(true, |a| a == row)).collect();
            let mut got: Vec<(Id, Option<Id>)> = tabs.iter().map(|&t| (t, opens(self, t))).collect();
            if got.iter().all(|g| g.1.is_none()) {
                let lo = at.partition_point(|&v| v <= order[&row]);
                let hi = at.partition_point(|&v| v < end);
                let mut boxes: Vec<Id> = if lo <= hi { panels[lo..hi].to_vec() } else { vec![] };
                boxes.truncate(tabs.len() + 1);
                let near: Vec<Id> = self.ancs(row).into_iter().take(3).collect();
                if boxes.len() == tabs.len() && boxes.iter().all(|&b| self.ancs(b).iter().any(|a| near.contains(a))) {
                    got = tabs.iter().copied().zip(boxes.into_iter().map(Some)).collect();
                }
            }
            out.push((row, got));
            seen.extend(self.dom.iter(row));
        }
        let mut rows: Vec<(Id, Vec<Id>)> = vec![];
        for &t in &loose {
            let mut up = self.dom.par(t);
            while let Some(u) = up {
                if u != body && self.dom.n_kids(u) == 1 && strip(self.dom.text(u)).is_empty() {
                    up = self.dom.par(u);
                } else {
                    break;
                }
            }
            if let Some(u) = up {
                if !seen.contains(&t) && u != body {
                    match rows.iter_mut().find(|r| r.0 == u) {
                        Some(r) => r.1.push(t),
                        None => rows.push((u, vec![t])),
                    }
                    if rows.len() > 3000 {
                        return Err(Bail("tab_rows: many".into()));
                    }
                }
            }
        }
        for (row, tabs) in rows {
            if (2..=12).contains(&tabs.len()) && self.size_of(row) == tabs.iter().map(|&t| self.size_of(t)).sum::<usize>() {
                let got: Vec<(Id, Option<Id>)> = tabs.iter().map(|&t| (t, opens(self, t))).collect();
                let mut xs = vec![Some(row), self.dom.par(row), Some(tabs[0])];
                xs.extend(got.iter().filter(|g| g.1.is_some()).map(|g| g.1));
                let said = xs.into_iter().flatten().map(|x| format!("{} {}", self.a(x, "class"), self.a(x, "id"))).collect::<Vec<_>>().join(" ");
                if rxs::p_search(TABWORD, 2, &name_words(&said)?)? {
                    out.push((row, got));
                }
            }
        }
        let mut rrows: Vec<(Option<Id>, Vec<Id>)> = vec![];
        for &t in &radio {
            let p = self.dom.par(t);
            match rrows.iter_mut().find(|r| r.0 == p) {
                Some(r) => r.1.push(t),
                None => rrows.push((p, vec![t])),
            }
        }
        for (row, tabs) in rrows {
            let row = match row {
                Some(r) => r,
                None => continue,
            };
            let n = self.dom.next_sib(row);
            let keys: Vec<Option<Id>> = tabs.iter().map(|&t| ids.get(self.a(t, "for")).copied()).collect();
            if let Some(n) = n {
                if tabs.len() >= 2 && tabs.len() == self.dom.n_kids(row) && self.dom.n_kids(n) == tabs.len() && self.ch(n).iter().all(|&c| self.dom.is_el(c)) && strip(self.dom.text(n)).is_empty()
                    && keys.iter().all(|k| k.map_or(false, |k| self.tn(k) == "input" && self.dom.par(k) == self.dom.par(row)))
                {
                    out.push((row, tabs.iter().copied().zip(self.ch(n).into_iter().map(Some)).collect()));
                }
            }
        }
        out.retain(|(row, got)| got.iter().all(|g| g.1.map_or(true, |b| order.get(&b).copied().unwrap_or(0) > order.get(row).copied().unwrap_or(0))));
        Ok(out)
    }
    pub fn tab_labels(&mut self, body: Id) -> R<()> {
        for (row, got) in self.tab_rows(body)? {
            let got: Vec<(Id, Id)> = got.into_iter().filter_map(|(t, b)| b.map(|b| (t, b))).filter(|&(t, b)| self.is_under(t, body) && self.is_under(b, body)).collect();
            let boxes: Vec<Id> = got.iter().map(|g| g.1).collect();
            let set: HashSet<Id> = boxes.iter().copied().collect();
            if got.is_empty() || set.len() < boxes.len() || got.iter().any(|g| !(1..=60).contains(&self.size_of(g.0))) {
                continue;
            }
            let mut around: HashSet<Id> = HashSet::new();
            for &b in &boxes {
                around.extend(self.self_ancs(b));
            }
            let mut bad = false;
            for &a in &around {
                let t = self.tn(a);
                if matches!(t, "nav" | "footer" | "aside" | "form") {
                    bad = true;
                    break;
                }
                if t != "body" && t != "html" && !set.contains(&a) {
                    let w = name_words(&format!("{} {}", self.a(a, "class"), self.a(a, "id")))?;
                    if rxs::p_search(super::prune::MENUISH, 2, &w)? {
                        bad = true;
                        break;
                    }
                }
            }
            if bad || boxes.iter().any(|&b| self.dom.ancestors(b).any(|a| set.contains(&a))) {
                continue;
            }
            let text: usize = boxes.iter().map(|&b| self.size_of(b)).sum();
            let lk: usize = boxes.iter().map(|&b| self.all(b, &["a"]).iter().map(|&a| self.size_of(a)).sum::<usize>()).sum();
            if text < 8 || 2 * lk > text {
                continue;
            }
            for (t, b) in got {
                let label = self.txt(t);
                let first = {
                    let mut p = vec![];
                    self.dom.itertext_pieces(b, &mut p);
                    p.into_iter().find(|s| alnum(s)).unwrap_or("").to_string()
                };
                self.dom.n[b as usize].attrs.retain(|a| a.0 != "hidden" && a.0 != "aria-hidden");
                let st = if self.tn(b) != "table" {
                    let s = rxs::p_sub(r"(?:display|visibility)\s*:[^;]*;?", 2, "", self.a(b, "style"))?;
                    format!("{};display:block", strip(&s))
                } else {
                    String::new()
                };
                self.dom.set_attr(b, "style", &st);
                if !self.a(b, "class").is_empty() {
                    let mut keep = vec![];
                    for c in self.a(b, "class").split(is_space).filter(|s| !s.is_empty()) {
                        if !rxs::search(2, c)? {
                            keep.push(c);
                        }
                    }
                    let v = keep.join(" ");
                    self.dom.set_attr(b, "class", &v);
                }
                if words(&first)? != words(&label)? && self.size_of(b) > 0 {
                    let p = self.new_tag("p", vec![]);
                    self.dom.n[p as usize].text = label;
                    if matches!(self.tn(b), "div" | "section" | "article" | "li" | "dd" | "td") {
                        let tx = self.take_text(b);
                        self.dom.n[p as usize].tail = tx;
                        match self.dom.n[b as usize].first {
                            NONE => self.dom.append(b, p),
                            f => self.add_prev(f, p),
                        }
                    } else {
                        self.add_prev(b, p);
                    }
                }
                self.keep_tail(t);
                self.dom.remove(t);
            }
            if !alnum(&self.txt(row)) && self.dom.par(row).is_some() {
                self.keep_tail(row);
                self.dom.remove(row);
            }
        }
        Ok(())
    }
    pub fn spoken_words(&mut self, body: Id) -> R<()> {
        fn say(rd: &mut Rd, x: Id, t: &str) {
            let v = format!(" {} {}", t, rd.dom.tail(x));
            rd.dom.n[x as usize].tail = v;
            rd.dom.drop_tree(x);
        }
        let xs: Vec<Id> = self.descendants(body).into_iter().filter(|&x| self.dom.attr(x, "role") == Some("img") && self.dom.attr(x, "aria-label").is_some()).collect();
        for x in xs {
            let t = super::utl::norm_ws(self.a(x, "aria-label"));
            if matches!(self.tn(x), "div" | "span" | "i" | "p" | "b" | "em") && (2..=60).contains(&len(&t)) && alnum(&t) && self.txt(x).is_empty() && !self.has(x, &["img", "svg", "canvas"]) {
                say(self, x, &t);
            }
        }
        for c in self.all(body, &["td", "th"]) {
            let n = self.dom.n_kids(c);
            if self.dom.desc(c).any(|x| x != c && matches!(self.tn(x), "table" | "input" | "select" | "textarea" | "video" | "iframe" | "a" | "button")) || n == 0 || n > 6 || !strip(self.dom.text(c)).is_empty() {
                continue;
            }
            let els: Vec<Id> = self.els(c).into_iter().filter(|&x| x != c).collect();
            if els.len() > 5000 {
                return Err(Bail("spoken: huge cell".into()));
            }
            let mut off = vec![];
            for &x in &els {
                if self.hidden(x)? {
                    off.push(x);
                }
            }
            let mut under: HashSet<Id> = HashSet::new();
            for &x in &off {
                under.extend(self.dom.iter(x));
            }
            if els.iter().any(|&x| {
                (!strip(self.dom.text(x)).is_empty() && !under.contains(&x) && !matches!(self.tn(x), "svg" | "title" | "desc"))
                    || (!strip(self.dom.tail(x)).is_empty() && !self.dom.par(x).map_or(false, |p| under.contains(&p)))
            }) {
                continue;
            }
            let told: Vec<Id> = off.iter().copied().filter(|&x| self.dom.attr(x, "style").is_none() && self.dom.attr(x, "hidden").is_none() && (2..=40).contains(&self.txt_len(x))).collect();
            if told.len() == 1 && !self.has(c, &["img"]) {
                for x in self.els(told[0]) {
                    self.dom.n[x as usize].attrs.retain(|a| a.0 != "class");
                }
                continue;
            }
            for &x in &els {
                if under.contains(&x) {
                    continue;
                }
                let tg = self.tn(x).to_string();
                let mut s = self.a(x, "aria-label").to_string();
                if s.is_empty() {
                    s = self.a(x, "title").to_string();
                }
                if s.is_empty() && tg == "img" {
                    s = self.a(x, "alt").to_string();
                }
                if s.is_empty() && tg == "svg" {
                    s = self.ch(x).into_iter().find(|&k| self.tn(k) == "title").map_or(String::new(), |k| self.dom.text(k).to_string());
                }
                let t = super::utl::norm_ws(&s);
                if len(&t) <= 40 && t.chars().filter(|&c| isal(c)).count() > 1 && !rxs::p_search(IMGFILE, 2, &t)? && (matches!(tg.as_str(), "i" | "span" | "svg" | "em" | "b") || (tg == "img" && self.icon(x)?)) && self.first(c, &["img"]).unwrap_or(x) == x {
                    say(self, x, &t);
                    break;
                }
            }
        }
        Ok(())
    }
    pub fn declared_titles(&mut self, root: Id) -> R<()> {
        let xs: Vec<Id> = self.descendants(root).into_iter().filter(|&x| self.dom.attr(x, "role").is_some()).collect();
        for x in xs {
            if super::utl::lower(strip(self.a(x, "role")))? == "heading"
                && matches!(self.tn(x), "div" | "p" | "span" | "strong" | "b")
                && (2..=200).contains(&self.txt_len(x))
                && !self.dom.desc(x).any(|y| y != x && is_blocks(self.tn(y)))
                && !self.dom.ancestors(x).any(|a| is_heads(self.tn(a)) || matches!(self.tn(a), "a" | "button" | "label" | "p" | "pre"))
                && (matches!(self.tn(x), "div" | "p") || self.own_lines(x))
            {
                let n = self.a(x, "aria-level");
                let n = strip(if n.is_empty() { "2" } else { n }).to_string();
                let tag = if crate::util::isdigit(&n)? {
                    let v = crate::util::py_int(&n)?.ok_or_else(|| Bail("aria-level".into()))?;
                    format!("h{}", v.max(1).min(6))
                } else {
                    "h2".to_string()
                };
                self.set_tag(x, &tag);
            }
        }
        Ok(())
    }
    pub fn long_term(&mut self, dt: Id, t: &str) -> R<bool> {
        if rxs::p_search("[:;,\u{ff1a}\u{ff1b}\u{ff0c}\u{3001}]\\s*$", 0, t)? || rxs::p_search(r"\w\([^)]*\)|[^\W\d]\w*_\w|::|\s=\s|\w=\S|^\S{30}", 0, t)? {
            return Ok(true);
        }
        let par = match self.dom.par(dt) {
            Some(p) => p,
            None => return Ok(false),
        };
        if self.dom.attr(par, "data-atparser-terms").is_none() {
            let size: Vec<bool> = self.ch(par).into_iter().filter(|&x| self.tn(x) == "dt").map(|x| self.txt_len(x) > 40).collect();
            let v = if 2 * size.iter().filter(|&&b| b).count() < size.len() { "short" } else { "long" };
            self.dom.set_attr(par, "data-atparser-terms", v);
        }
        Ok(self.a(par, "data-atparser-terms") == "short")
    }

    pub fn header_titles(&mut self, body: Id) -> R<bool> {
        let top = self.self_ancs(body).pop().unwrap_or(body);
        let t = self.dom.desc(top).find(|&x| x != top && self.tn(x) == "title");
        let mut names = vec![];
        if let Some(t) = t {
            for p in rxs::split(80, &self.txt(t))? {
                if !p.is_empty() && !key(&p)?.is_empty() {
                    names.push(words(&p)?);
                }
            }
        }
        let n = names.len();
        if n < 2 || self.has(body, &["h1"]) {
            return Ok(false);
        }
        if n > 30 {
            return Err(Bail("header_titles: parts".into()));
        }
        let mut ways: Vec<(String, Vec<String>, bool)> = vec![];
        for k in 1..n {
            ways.push((names[k..].join(" "), names[..k].to_vec(), true));
        }
        for k in 1..n {
            ways.push((names[..k].join(" "), names[k..].to_vec(), false));
        }
        ways.sort_by_key(|w| std::cmp::Reverse(len(&w.0)));
        let xs = self.all(body, &["div", "header", "section"]);
        for x in xs {
            let h = self.hint(x)?;
            let header = self.neg(&h)? && !self.pos(&h)? && self.head_word_only(&h)?;
            let lx = self.txt_len(x);
            if !header || self.has(x, &["h1", "h2", "h3", "h4", "h5", "h6"]) || !(2..=400).contains(&lx) {
                continue;
            }
            let els = self.els(x);
            if els.len() > 5000 {
                return Err(Bail("header_titles: huge".into()));
            }
            let mut words_of = vec![];
            for &e in &els {
                words_of.push(words(&self.txt(e))?);
            }
            let mut way = None;
            for w in &ways {
                let k = key(&w.0)?;
                let mut es = vec![];
                for (i, &e) in els.iter().enumerate() {
                    let t = &words_of[i];
                    let kt = key(t)?;
                    let same = kt == k
                        || (len(&k) >= 8 && (format!(" {}", t).ends_with(&format!(" {}", w.0)) || format!("{} ", t).starts_with(&format!("{} ", w.0))))
                        || (len(&k) >= 15 && kt.starts_with(&k))
                        || (w.2 && len(&kt) >= 5 && format!("{} ", w.0).starts_with(&format!("{} ", t)));
                    if same {
                        es.push(e);
                    }
                }
                if !es.is_empty() {
                    way = Some((w.clone(), es));
                    break;
                }
            }
            let ((_, rest, last), es) = match way {
                Some(w) => w,
                None => continue,
            };
            let e = *es.last().unwrap();
            let mut restk = HashSet::new();
            for p in &rest {
                restk.insert(key(p)?);
            }
            let inner: Vec<Id> = self.ch(e).into_iter().filter(|&c| matches!(self.tn(c), "div" | "p" | "ul" | "table")).collect();
            let said = |rd: &Rd, follow: bool| -> R<HashSet<String>> {
                let top = rd.self_ancs(x).pop().unwrap_or(x);
                let ancs: HashSet<Id> = rd.self_ancs(x).into_iter().collect();
                let under: HashSet<Id> = rd.dom.iter(x).collect();
                let all: Vec<Id> = rd.els(top);
                if all.len() > 4000 {
                    return Err(Bail("header_titles: page".into()));
                }
                let at = all.iter().position(|&a| a == x).ok_or_else(|| Bail("header_titles: x".into()))?;
                let mut out = HashSet::new();
                for (i, &q) in all.iter().enumerate() {
                    if under.contains(&q) || ancs.contains(&q) || (i > at) != follow {
                        continue;
                    }
                    let t = rd.tn(q);
                    if is_heads(t) || matches!(t, "div" | "p" | "td" | "th" | "li" | "dt" | "dd" | "header" | "section" | "center" | "caption") {
                        out.insert(key(&rd.txt(q))?);
                        if rd.dom.n_kids(q) > 0 && !rd.dom.text(q).is_empty() {
                            out.insert(key(rd.dom.text(q))?);
                        }
                    }
                }
                Ok(out)
            };
            if self.tn(e) == "a"
                || self.all(e, &["a"]).iter().any(|&a| !inner.iter().any(|c| self.dom.ancestors(a).any(|q| q == *c)))
                || said(self, true)?.intersection(&restk).next().is_some()
                || (last && said(self, false)?.intersection(&restk).next().is_none())
            {
                continue;
            }
            for c in self.ch(x) {
                if self.dom.is_el(c) && !self.dom.iter(c).any(|y| y == e) && self.linktext(c) as f64 > 0.5 * self.txt_len(c) as f64 {
                    self.dom.drop_tree(c);
                }
            }
            for &c in inner.iter().rev() {
                self.add_next(e, c);
            }
            self.set_tag(e, "h1");
            return Ok(true);
        }
        Ok(false)
    }

    pub fn size_in_cells(&mut self, blocks: &[NId], depth: u32) -> R<()> {
        if depth > 60 {
            return Err(Bail("size_in_cells: depth".into()));
        }
        for &b in blocks {
            if self.blk_t(b) != "table" {
                continue;
            }
            for c in self.cells_of(b) {
                let kids = self.kids_of(c);
                for &k in &kids {
                    if self.blk_t(k) == "p" && self.blk_role(k) == Some("paragraph") && !self.ir.gtruthy(k, OUTLINE) && !self.style_size_truthy(k) {
                        self.style_set(k, SIZE, Val::Float(12.0));
                    }
                }
                self.size_in_cells(&kids, depth + 1)?;
            }
        }
        Ok(())
    }
    pub fn links_over_lines(&mut self, blocks: &[NId], depth: u32) -> R<()> {
        if depth > 60 {
            return Err(Bail("links_over_lines: depth".into()));
        }
        for &b in blocks {
            for c in self.cells_of(b) {
                let kids = self.kids_of(c);
                self.links_over_lines(&kids, depth + 1)?;
            }
            let text = self.blk_text(b).to_string();
            if text.is_empty() {
                continue;
            }
            let l = match self.ir.get(b, LINKS) {
                Some(Val::List(l)) => self.ir.list(*l).to_vec(),
                _ => continue,
            };
            let mut changed = false;
            let mut out = vec![];
            for x in l {
                let mut nx = x.clone();
                if let Val::Tuple(t) = &x {
                    if let Val::Str(s) = &t[0] {
                        if !s.is_empty() && !text.contains(&**s) && text.contains(&super::utl::norm_ws(s)) {
                            let mut v = (**t).clone();
                            v[0] = super::rd::vs(&super::utl::norm_ws(s));
                            nx = Val::Tuple(std::rc::Rc::new(v));
                            changed = true;
                        }
                    }
                }
                out.push(nx);
            }
            if changed {
                let nl = self.ir.new_list(out);
                self.ir.set(b, LINKS, Val::List(nl));
            }
        }
        Ok(())
    }
    pub fn sign_words(&mut self, blocks: &[NId]) -> R<()> {
        const SIGNWORD: &str = "\\s*(?:[-\u{2013}\u{2014}]{2}|[-\u{2013}\u{2014}](?=[a-z0-9])(?!.*[\u{3040}-\u{9fff}\u{ac00}-\u{d7a3}])|\\+(?=\\d)|\\*(?=[.*\\w]))";
        let t: Vec<String> = blocks.iter().map(|&b| if self.blk_t(b) == "p" && !self.ir.gtruthy(b, LIST) { self.blk_text(b).to_string() } else { String::new() }).collect();
        let dash: Vec<bool> = t.iter().map(|x| crate::util::lstrip(x).chars().next().map_or(false, |c| matches!(c, '-' | '\u{2013}' | '\u{2014}' | '\u{2015}'))).collect();
        let sw = rxs::pat(SIGNWORD, 0)?;
        for (i, &b) in blocks.iter().enumerate() {
            let x = strip(&t[i]).to_string();
            let alone = !((i > 0 && dash[i - 1]) || (i + 1 < t.len() && dash[i + 1]));
            if x.is_empty() {
                continue;
            }
            let c1: String = x.chars().skip(1).take(1).collect();
            let term = self.terms.remove(&b);
            let cond = (term && dash[i] && !strip(&c1).is_empty())
                || (sw.exec(&rxs::chars(&x), 0, crate::structure::re::Mode::Match, false).map_err(|_| Bail("regex step limit".into()))?.is_some() && (!dash[i] || alone || matches!(c1.as_str(), "-" | "\u{2013}" | "\u{2014}" | "")))
                || (alone && rxs::p_match("[\u{2014}\u{2015}]\\s", 0, &x)?);
            if cond {
                self.ir.set(b, crate::tir::sym::sym("mail_nolist"), Val::Bool(true));
            }
        }
        Ok(())
    }
    pub fn section_lines(&mut self, blocks: &[NId]) -> R<()> {
        const COUNTED: &str = r"\s*(?:[\[(\u3010]?\s*(?:\d{1,3}|[A-Za-z]|[IVX]{1,5}|[\u4e00\u4e8c\u4e09\u56db\u4e94\u516d\u4e03\u516b\u4e5d\u5341]{1,3}|[\uac00-\ud558])\s*[.)\]\u3011\u3001:]|\d+(?:\.\d+)+\s|\u7b2c|\uc81c\s*\d|[\u2460-\u2473\u2160-\u217f])";
        let outline = |rd: &Rd, b: NId| match rd.ir.get(b, OUTLINE) {
            Some(Val::Int(i)) => *i,
            _ => 0,
        };
        let text: Vec<NId> = blocks.iter().copied().filter(|&b| self.blk_t(b) == "p" && self.blk_role(b) == Some("paragraph") && !self.ir.gtruthy(b, LIST)).collect();
        if blocks.iter().any(|&b| outline(self, b) >= 2) {
            return Ok(());
        }
        let mut fam: Vec<((String, u64, String), Vec<NId>)> = vec![];
        for &b in &text {
            if let Some(f) = self.faces.get(&b) {
                if f.3 && outline(self, b) == 0 {
                    let k = (f.0.clone(), f.1.to_bits(), f.2.clone());
                    match fam.iter_mut().find(|x| x.0 == k) {
                        Some(x) => x.1.push(b),
                        None => fam.push((k, vec![b])),
                    }
                    if fam.len() > 500 {
                        return Err(Bail("section_lines: families".into()));
                    }
                }
            }
        }
        for (f, m) in fam {
            let ids: HashSet<NId> = m.iter().copied().collect();
            let size = f64::from_bits(f.1);
            let own = size > 12.0 || (!f.0.is_empty() && !text.iter().any(|&b| !ids.contains(&b) && outline(self, b) == 0 && self.faces.get(&b).map_or("", |x| x.0.as_str()) == f.0));
            let distinct: HashSet<&str> = m.iter().map(|&b| self.blk_text(b)).collect();
            if m.len() < 3 || !own || distinct.len() < m.len() {
                continue;
            }
            if m.iter().any(|&b| self.ir.gtruthy(b, LINKS) || self.ir.gtruthy(b, PRE) || self.ir.gtruthy(b, crate::tir::sym::sym("quoted")) || len(self.blk_text(b)) > 80) {
                continue;
            }
            let re = rxs::pat(COUNTED, 0)?;
            let mut counted = 0;
            let mut ends = 0;
            for &b in &m {
                let t = self.blk_text(b);
                if re.exec(&rxs::chars(t), 0, crate::structure::re::Mode::Match, false).map_err(|_| Bail("regex step limit".into()))?.is_some() {
                    counted += 1;
                }
                if crate::util::rstrip(t).chars().next_back().map_or(true, |c| ".\u{3002}:\u{ff1a};,!".contains(c)) {
                    ends += 1;
                }
            }
            if counted * 2 > m.len() || ends * 2 > m.len() {
                continue;
            }
            let at: Vec<usize> = (0..blocks.len()).filter(|&i| ids.contains(&blocks[i])).collect();
            let sz = |rd: &Rd, b: NId| -> usize {
                if rd.blk_t(b) != "p" {
                    200
                } else {
                    let t = rd.blk_text(b);
                    len(t) + wide(t)
                }
            };
            let under: usize = blocks[at[0]..].iter().filter(|&&b| !ids.contains(&b)).map(|&b| sz(self, b)).sum();
            let tot: usize = m.iter().map(|&b| sz(self, b)).sum();
            if at.iter().any(|&i| i + 1 >= blocks.len() || ids.contains(&blocks[i + 1]) || matches!(self.blk_role(blocks[i + 1]), Some("header" | "footer"))) || under < (60 * m.len()).max(2 * tot) {
                continue;
            }
            for &b in &m {
                self.ir.set(b, OUTLINE, Val::Int(2));
            }
            return Ok(());
        }
        Ok(())
    }
    fn is_head_blk(&self, b: NId) -> bool {
        self.blk_t(b) == "p" && self.ir.gtruthy(b, OUTLINE) && !matches!(self.blk_role(b), Some("header" | "footer"))
    }
    fn title_parts(&self, title: &str) -> R<Vec<String>> {
        let mut parts = vec![];
        for x in rxs::split(80, &super::utl::norm_ws(title))? {
            if !x.is_empty() {
                let k = key(&x)?;
                if !k.is_empty() {
                    parts.push(k);
                }
            }
        }
        if parts.len() > 30 {
            return Err(Bail("title: parts".into()));
        }
        Ok(parts)
    }
    fn outline_of(&self, b: NId) -> i64 {
        match self.ir.get(b, OUTLINE) {
            Some(Val::Int(i)) => *i,
            _ => 0,
        }
    }
    pub fn lift_title(&mut self, blocks: &[NId], title: &str) -> R<bool> {
        let hd: Vec<NId> = blocks.iter().copied().filter(|&b| self.is_head_blk(b)).collect();
        if hd.is_empty() || hd.iter().map(|&b| self.outline_of(b)).min().unwrap_or(0) <= 1 {
            return Ok(false);
        }
        let parts = self.title_parts(title)?;
        let k = key(self.blk_text(hd[0]))?;
        let front: Vec<String> = (1..=parts.len()).map(|i| parts[..i].concat()).collect();
        if len(&k) < 2 {
            return Ok(false);
        }
        if !front.contains(&k) {
            let back = (1..parts.len()).any(|i| parts[i..].concat() == k) || parts.contains(&k);
            if !back || hd.iter().map(|&b| self.outline_of(b)).min().unwrap_or(0) < self.outline_of(hd[0]) {
                return Ok(false);
            }
            for &b in &hd[1..] {
                if Some(&key(self.blk_text(b))?) == parts.first() {
                    return Ok(false);
                }
            }
        }
        let h = hd[0];
        self.ir.set(h, OUTLINE, Val::Int(1));
        let size = self.style_size(h).unwrap_or(0.0).max(0.0);
        let size = if size > 24.0 { size } else { 24.0 };
        self.style_set(h, SIZE, Val::Float(size));
        self.style_set(h, BOLD, Val::Bool(true));
        Ok(true)
    }
    fn all_text(&self, t: NId, depth: u32) -> R<String> {
        if depth > 40 {
            return Err(Bail("all_text: depth".into()));
        }
        let mut v = vec![];
        for c in self.cells_of(t) {
            for k in self.kids_of(c) {
                v.push(if self.blk_t(k) == "table" { self.all_text(k, depth + 1)? } else { self.blk_text(k).to_string() });
            }
        }
        Ok(v.join(" "))
    }
    pub fn title_line(&mut self, blocks: &[NId], title: &str) -> R<()> {
        if blocks.iter().any(|&b| self.is_head_blk(b)) {
            return Ok(());
        }
        let parts = self.title_parts(title)?;
        let names: Vec<String> = if parts.is_empty() { vec![] } else { vec![parts.concat(), parts[0].clone(), parts[parts.len() - 1].clone()] };
        let mut best = None;
        for &b in blocks.iter().take(12) {
            let t = self.blk_text(b).to_string();
            let ty = self.blk_t(b);
            if ty == "figure" || (ty == "table" && len(&self.all_text(b, 0)?) <= 160) {
                continue;
            }
            if ty != "p" || self.ir.gtruthy(b, LIST) || self.ir.gtruthy(b, PRE) || self.blk_role(b) != Some("paragraph") || len(&t) > 160 {
                break;
            }
            let k = key(&t)?;
            let mut linked = false;
            if let Some(Val::List(l)) = self.ir.get(b, LINKS) {
                for x in self.ir.list(*l) {
                    if let Val::Tuple(tp) = x {
                        if let Val::Str(s) = &tp[0] {
                            if key(s)? == k {
                                linked = true;
                            }
                        }
                    }
                }
            }
            if len(&k) >= 2 && names.contains(&k) && !linked {
                best = Some(b);
            } else if len(&t) > 100 {
                break;
            }
        }
        if let Some(b) = best {
            self.ir.set(b, OUTLINE, Val::Int(1));
            self.style_set(b, SIZE, Val::Float(24.0));
            self.style_set(b, BOLD, Val::Bool(true));
        }
        Ok(())
    }
    pub fn pictures_below_title(&mut self, blocks: &mut Vec<NId>) {
        let i = match (0..blocks.len()).find(|&k| self.is_head_blk(blocks[k])) {
            Some(i) => i,
            None => return,
        };
        if self.outline_of(blocks[i]) != 1 {
            return;
        }
        let mut j = i;
        while j > 0 && (self.blk_t(blocks[j - 1]) == "figure" || (self.blk_role(blocks[j - 1]) == Some("caption") && j > 1 && self.blk_t(blocks[j - 2]) == "figure")) {
            j -= 1;
        }
        if j == i {
            return;
        }
        let h = blocks.remove(i);
        blocks.insert(j, h);
    }
    pub fn letter_runs(&mut self, blocks: &[NId]) -> R<()> {
        let n = blocks.len();
        let left: Vec<Option<f64>> = blocks.iter().map(|b| self.gc.get(b).map(|g| format!("{:.1}", g.vl.0).parse::<f64>().unwrap_or(g.vl.0))).collect();
        let mut runs: Vec<Vec<usize>> = vec![];
        let mut last: Vec<(f64, usize)> = vec![];
        for (i, b) in blocks.iter().enumerate() {
            last.retain(|k| left[i].map_or(false, |l| k.0 <= l));
            if let Some(l) = left[i] {
                if self.gc[b].letter.map_or(false, |x| x != 0) {
                    let r = match last.iter().find(|k| k.0 == l) {
                        Some(k) => k.1,
                        None => {
                            runs.push(vec![]);
                            last.push((l, runs.len() - 1));
                            runs.len() - 1
                        }
                    };
                    runs[r].push(i);
                }
            }
        }
        let mut names: HashSet<usize> = HashSet::new();
        for run in runs {
            let ns: Vec<i64> = run.iter().map(|&i| self.gc[&blocks[i]].letter.unwrap_or(0)).collect();
            let next_to: Vec<bool> = ns.windows(2).map(|w| w[1] == w[0] + 1).collect();
            let mut set = ns.clone();
            set.sort();
            set.dedup();
            let name = !next_to.iter().any(|&x| x) && (set.len() > 1 || (ns.len() > 1 && 1 < ns[0]) || (run[0] > 0 && names.contains(&(run[0] - 1))));
            for (p, (&i, &k)) in run.iter().zip(&ns).enumerate() {
                let before = p > 0 && next_to[p - 1];
                let behind = p < next_to.len() && next_to[p];
                let first = k == 1
                    && [i as i64 - 1, i as i64 + 1].iter().any(|&j| {
                        j >= 0 && (j as usize) < n && left[j as usize].map_or(false, |lj| if (j as usize) < i { lj < left[i].unwrap() } else { lj > left[i].unwrap() })
                    });
                if name || !(before || behind || first || self.gc[&blocks[i]].sure) {
                    names.insert(i);
                }
            }
        }
        for i in names {
            self.gc.remove(&blocks[i]);
        }
        Ok(())
    }
}

pub struct Trail {
    page: String,
    chars: usize,
    links: Vec<(usize, usize, String, Option<String>)>,
}
const SITE_LINK: &str = r"(?!(?:[a-z][a-z0-9+.-]*:|//|#))\S";
impl Trail {
    fn bar(&self, p: usize, n: usize) -> R<Option<Vec<String>>> {
        let lo = self.links.partition_point(|x| x.0 < p);
        let hi = self.links.partition_point(|x| x.0 <= p + n);
        let near: Vec<&(usize, usize, String, Option<String>)> = self.links[lo..hi.max(lo)].iter().filter(|x| x.1 <= p + n).collect();
        let mut row: Vec<_> = near.iter().filter(|x| x.1 > x.0).collect();
        if row.is_empty() {
            row = near.iter().filter(|x| x.3.as_ref().map_or(false, |s| !s.is_empty())).collect();
        }
        if row.is_empty()
            || n as i64 - row.iter().map(|x| (x.1 - x.0) as i64).sum::<i64>() > 16 * near.len() as i64
            || (near.len() < 2 && (row[0].0 as i64 - p as i64) < 3)
            || row.iter().all(|x| x.2.starts_with('#'))
        {
            return Ok(None);
        }
        for x in &row {
            if x.2.starts_with('#') {
                continue;
            }
            let head = x.2.split(['?', '#']).next().unwrap_or("");
            if !rxs::p_match(SITE_LINK, 2, &x.2)? || rxs::search(61, head)? {
                return Ok(None);
            }
        }
        Ok(Some(row.iter().map(|x| x.2.clone()).collect()))
    }
    fn plain(&self, p: usize, q: usize) -> i64 {
        q as i64 - p as i64 - self.links.iter().filter(|x| x.1 > p && x.0 < q).map(|x| x.1.min(q) as i64 - x.0.max(p) as i64).sum::<i64>()
    }
    fn twin(&self, k: &str) -> R<Option<Vec<String>>> {
        let n = len(k);
        if !(3..=600).contains(&n) || n > self.chars {
            return Ok(None);
        }
        let (page, k) = (self.page.as_bytes(), k.as_bytes());
        let Some(bi) = memchr::memmem::find(page, k) else { return Ok(None) };
        let bj = memchr::memmem::rfind(page, k).unwrap_or(bi);
        if bi >= bj {
            return Ok(None);
        }
        let i = self.page[..bi].chars().count();
        let j = i + self.page[bi..bj].chars().count();
        let to = self.bar(i, n)?;
        if to.is_some() && to == self.bar(j, n)? && self.plain(0, i) <= 300 && self.plain(i + n, j) >= 100 {
            Ok(to)
        } else {
            Ok(None)
        }
    }
    fn push(&mut self, k: &str) {
        self.chars += len(k);
        self.page.push_str(k);
    }
}
impl Rd {
    fn trail_rec(&self, e: Id, body: Id, tr: &mut Trail, inside: &mut bool, depth: u32) -> R<()> {
        if depth > 400 {
            return Err(Bail("trail: deep".into()));
        }
        let mut opened = false;
        if self.dom.is_el(e) && !*inside && self.tn(e) == "a" && !self.a(e, "href").is_empty() {
            let im = self.first(e, &["img"]).and_then(|i| self.dom.attr(i, "src").map(|s| s.to_string()));
            tr.links.push((tr.chars, tr.chars, strip(self.a(e, "href")).to_string(), im));
            *inside = true;
            opened = true;
        }
        if self.dom.is_el(e) && !matches!(self.tn(e), "script" | "style") && !self.dom.text(e).is_empty() {
            tr.push(&key(self.dom.text(e))?);
        }
        for c in self.dom.kids(e) {
            self.trail_rec(c, body, tr, inside, depth + 1)?;
        }
        if opened {
            tr.links.last_mut().unwrap().1 = tr.chars;
            *inside = false;
        }
        if e != body && self.dom.is_el(e) && !self.dom.tail(e).is_empty() {
            tr.push(&key(self.dom.tail(e))?);
        }
        Ok(())
    }
    pub fn trail(&mut self, body: Id) -> R<Trail> {
        let mut tr = Trail { page: String::new(), chars: 0, links: vec![] };
        if self.dom.iter(body).filter(|&x| self.dom.is_el(x) && self.tn(x) == "a" && !self.a(x, "href").is_empty()).take(4).count() >= 4 {
            let mut inside = false;
            self.trail_rec(body, body, &mut tr, &mut inside, 0)?;
            if tr.chars > 3000000 {
                return Err(Bail("trail: huge page".into()));
            }
        }
        Ok(tr)
    }
    fn text_nodes(&self, e: Id, out: &mut String, depth: u32) -> R<()> {
        if depth > 400 {
            return Err(Bail("twin: deep".into()));
        }
        let code = self.dom.is_el(e) && matches!(self.tn(e), "script" | "style");
        if self.dom.is_el(e) && !code {
            out.push_str(self.dom.text(e));
        }
        for c in self.dom.kids(e) {
            self.text_nodes(c, out, depth + 1)?;
            if !code {
                out.push_str(self.dom.tail(c));
            }
        }
        Ok(())
    }
    pub fn twin_tables(&mut self, body: Id, tr: &Trail) -> R<()> {
        if tr.links.len() < 4 {
            return Ok(());
        }
        let tabs: Vec<Id> = self.all(body, &["table"]).into_iter().filter(|&t| !self.dom.ancestors(t).any(|a| self.tn(a) == "table") && self.first(t, &["a"]).is_some()).collect();
        let n = tabs.len();
        let pick: Vec<Id> = tabs.iter().take(8).chain(tabs[n.min(8)..].iter().skip(n.saturating_sub(16))).copied().collect();
        for t in pick {
            if self.dom.par(t).is_none() {
                continue;
            }
            let mut s = String::new();
            self.text_nodes(t, &mut s, 0)?;
            if tr.twin(&key(&s)?)?.map_or(0, |v| v.len()) >= 2 {
                self.dom.drop_tree(t);
            }
        }
        Ok(())
    }
    pub fn twin_bars(&mut self, blocks: &mut Vec<NId>, tr: &Trail) -> R<()> {
        if tr.links.len() < 4 {
            return Ok(());
        }
        let mut gone: HashSet<usize> = HashSet::new();
        let mut to: HashSet<String> = HashSet::new();
        let n = blocks.len();
        let ways: [Vec<usize>; 2] = [(0..n.min(40)).collect(), (n.saturating_sub(40)..n).rev().collect()];
        for way in ways {
            let mut run: Vec<(usize, Vec<String>)> = vec![];
            for i in way {
                let b = blocks[i];
                let k = if self.blk_t(b) == "p" { key(self.blk_text(b))? } else { String::new() };
                let outline = self.ir.gtruthy(b, OUTLINE);
                let pre = self.ir.gtruthy(b, PRE);
                let t = if !k.is_empty() && !outline && !pre { tr.twin(&k)? } else { None };
                if let Some(t) = t.filter(|t| !t.is_empty()) {
                    run.push((i, t));
                    continue;
                }
                if run.iter().map(|x| x.1.len()).sum::<usize>() >= 2 {
                    gone.extend(run.iter().map(|x| x.0));
                    to.extend(run.iter().flat_map(|x| x.1.iter().cloned()));
                }
                run.clear();
                if !matches!(self.blk_t(b), "p" | "figure") || pre || (len(&k) >= 60 && !outline) {
                    break;
                }
            }
            if run.iter().map(|x| x.1.len()).sum::<usize>() >= 2 {
                gone.extend(run.iter().map(|x| x.0));
                to.extend(run.iter().flat_map(|x| x.1.iter().cloned()));
            }
        }
        if gone.is_empty() {
            return Ok(());
        }
        let icons: HashSet<&str> = tr.links.iter().filter(|x| x.3.as_ref().map_or(false, |s| !s.is_empty()) && x.0 == x.1 && to.contains(&x.2)).map(|x| x.3.as_deref().unwrap()).collect();
        let mut order: Vec<usize> = gone.iter().copied().collect();
        order.sort();
        for i in order {
            for step in [-1i64, 1] {
                let mut j = i as i64 + step;
                while j >= 0 && (j as usize) < n {
                    let ju = j as usize;
                    let icon = self.blk_t(blocks[ju]) == "figure" && matches!(self.ir.get(blocks[ju], SRC), Some(Val::Str(s)) if icons.contains(&**s));
                    if !(gone.contains(&ju) || icon) {
                        break;
                    }
                    gone.insert(ju);
                    j += step;
                }
            }
        }
        let mut i = 0;
        blocks.retain(|_| {
            i += 1;
            !gone.contains(&(i - 1))
        });
        Ok(())
    }
    pub fn toggled_panels(&mut self, root: Id) -> R<HashSet<Id>> {
        let ctl: Vec<Id> = self.dom.iter(root).filter(|&c| {
            c != root && self.dom.is_el(c)
                && ["aria-controls", "data-bs-target", "data-target", "data-bs-toggle", "data-toggle", "role"].iter().any(|k| self.dom.attr(c, k).is_some())
                && matches!(self.tn(c), "button" | "a" | "summary" | "div" | "span" | "li" | "h2" | "h3" | "h4" | "h5" | "dt")
        }).collect();
        let mut out: Vec<Id> = vec![];
        let mut have: HashSet<Id> = HashSet::new();
        if !ctl.is_empty() {
            let mut ids: HashMap<String, Id> = HashMap::new();
            for x in self.dom.iter(root) {
                if x != root && self.dom.is_el(x) && !self.a(x, "id").is_empty() {
                    ids.entry(self.a(x, "id").to_string()).or_insert(x);
                }
            }
            if !self.a(root, "id").is_empty() {
                ids.insert(self.a(root, "id").to_string(), root);
            }
            for c in ctl {
                let role = super::utl::lower(self.a(c, "role"))?;
                let mut t = self.a(c, "aria-controls").to_string();
                if t.is_empty() {
                    t = self.a(c, "data-bs-target").to_string();
                }
                if t.is_empty() {
                    t = self.a(c, "data-target").to_string();
                }
                if t.is_empty() {
                    let tg = self.a(c, "data-bs-toggle");
                    let tg = super::utl::lower(if tg.is_empty() { self.a(c, "data-toggle") } else { tg })?;
                    if role == "tab" || matches!(tg.as_str(), "tab" | "pill" | "collapse") {
                        t = self.a(c, "href").to_string();
                    }
                }
                if t.is_empty() || (!matches!(self.tn(c), "button" | "a" | "summary") && !matches!(role.as_str(), "button" | "tab")) {
                    continue;
                }
                if strip(&self.dom.itertext(c)).chars().filter(|&ch| isal(ch)).count() < 2 {
                    continue;
                }
                for one in t.split(is_space).filter(|x| !x.is_empty()) {
                    if let Some(&el) = ids.get(one.trim_start_matches('#')) {
                        if el != c && have.insert(el) {
                            out.push(el);
                        }
                    }
                }
            }
        }
        for x in self.descendants(root) {
            if self.dom.is_el(x) && self.dom.attr(x, "role").is_some() && self.dom.attr(x, "aria-labelledby").is_some()
                && matches!(self.tn(x), "div" | "section" | "article" | "dd" | "li")
                && super::utl::lower(self.a(x, "role"))? == "tabpanel"
                && !self.a(x, "aria-labelledby").is_empty()
                && have.insert(x)
            {
                out.push(x);
            }
        }
        if out.len() > 500 {
            return Err(Bail("togglepanel: many".into()));
        }
        let mut ok = HashSet::new();
        'next: for el in out {
            for a in self.self_ancs(el) {
                let tg = self.tn(a);
                let chrome = matches!(tg, "nav" | "header" | "footer" | "form") && !(tg == "header" && self.dom.ancestors(a).any(|b| self.tn(b) == "article"));
                if chrome || rxs::p_search(super::prune::MENUISH, 2, &format!("{} {}", self.a(a, "class"), self.idword(a)))? {
                    continue 'next;
                }
            }
            if matches!(super::utl::lower(self.a(el, "role"))?.as_str(), "menu" | "menubar" | "listbox" | "dialog" | "alertdialog" | "navigation" | "search" | "tooltip") || super::utl::lower(self.a(el, "aria-modal"))? == "true" {
                continue;
            }
            let (t, lk) = self.node_text_len(el);
            if t >= 8 && lk as f64 <= 0.5 * t as f64 && !self.has(el, &["nav", "form"]) {
                ok.insert(el);
            }
        }
        Ok(ok)
    }
}

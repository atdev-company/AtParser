// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use super::dom::*;
use super::rd::Rd;
use super::rxs;
use super::webctl::*;
use crate::util::{is_space, strip, Bail, R};
use std::collections::{HashMap, HashSet};

const ROWS: [&str; 4] = ["thead", "tbody", "tfoot", "tr"];
pub fn is_unseen(t: &str) -> bool {
    matches!(t, "script" | "style" | "template" | "noscript" | "link" | "meta")
}
pub fn is_lists(t: &str) -> bool {
    matches!(t, "ul" | "ol" | "menu" | "dir")
}
fn lines_alnum(s: &str) -> bool {
    s.chars().any(isal)
}
const SIDE: &str = r"(?:^|[;\s])(?:max-)?(?:width|height)\s*:([^;!]+)";
pub const IMGFILE: &str = r"\.(?:png|jpe?g|gif|webp|bmp|svg|tiff?)(?:[?#].*)?$";
const LINE_NO: &str = r"(^|[\s_-])(lnt?|lineno|linenos|line-?numbers?|gutter|gl)($|[\s_-])";
const LINE_BOX: &str = r"(^|[\s_-])line($|\s)";
const LISTING: &str = r"(^|[\s_-])(code|codeblock|sourcecode|fragment|highlight|hljs|prettyprint|syntaxhighlighter|programlisting|listing)($|[\s_-])";
const COLOUR: &str = r"(^|[\s_-])(comment|keyword|string|stringliteral|preprocessor|operator|punctuation|function|literal|built_?in)($|[\s_-])";
const CODE_CLS: &str = r"(^|[\s_-])(code|codeblock|sourcecode|highlight|hljs|prettyprint|syntax|syntaxhighlighter|brush:?|programlisting|console|terminal|shell|literal-block|language|lang)($|[\s_-])";
const LANG: &str = r"(?:^|\s)(?:language|lang)-([A-Za-z0-9+#.-]+)";
const PLAINC: &str = r"(?:^|\s)(?:(?:highlight|language|lang)-(?:none|text|plain|plaintext|txt)|nohighlight)(?:$|\s)";
const TONGUE: &str = r"(?:^|\s)(?:language|lang)-(?:ko|en|ja|zh|de|fr|es|it|pt|ru|vi|th|id|ar|nl|pl|tr|kr|cn|jp|kor|eng|jpn)(?:-\w+)?(?=$|\s)";
const CODE_LINE: &str = concat!(
    r##"\s*(?:\#[\s!]|\#$|\#[a-z]+\s+[\x21-\x7e]|//|/\*|--\s|<!--|\$\s|>>>|\./|%\w)"##,
    r##"|.*(?:(?<!\S)--?[a-z][\w-]*(?=[\s=]|$)|\w\([^\s()]*\)?\s*[;{,)]?\s*$|[;{}]\s*$|=>|->|::|&&|\|\||[A-Za-z_]\s?\*{1,2}[a-z_])"##,
    r##"|\s*[A-Za-z_][\w.\-\[\]"']*\s*[:+-]?=\s*\S"##,
    r##"|\s*["']?[a-z_][\w.-]*["']?:(?:\s|$)"##,
    r##"|\s*[a-z_][\x20-\x7e]*[^\s.,;:!?]$|\s*[a-z_]\w*\s[\x20-\x7e]*:$"##,
    r##"|\s*[-=+|_*\s\u2500-\u257f]{4,}$|.*[\u2500-\u257f]|.*\S(?:\ {3,}|\t)\S"##
);
const SIGNS: &str = "{}[]<>=;|\\_/&^%$#@~";

fn counts(t: &str) -> R<bool> {
    let w: Vec<&str> = t.split(is_space).filter(|x| !x.is_empty()).collect();
    if w.is_empty() {
        return Ok(false);
    }
    let mut prev: Option<i64> = None;
    for x in w {
        if !crate::util::isdigit(x)? || x.chars().count() >= 6 {
            return Ok(false);
        }
        let v = crate::util::py_int(x)?.ok_or_else(|| Bail("count: int".into()))?;
        if prev.map_or(false, |p| v != p + 1) {
            return Ok(false);
        }
        prev = Some(v);
    }
    Ok(true)
}
fn sentence_line(ln: &str) -> bool {
    let s: String = ln.chars().filter(|&c| !is_space(c)).collect();
    if s.is_empty() {
        return false;
    }
    let t = ln.trim_start_matches(is_space);
    if ["#", "//", "/*", "*", "--", ";", "%", "$", ">", "<!--"].iter().any(|p| t.starts_with(p)) {
        return false;
    }
    let n = s.chars().count() as f64;
    (ln.split(is_space).filter(|x| !x.is_empty()).count() >= 5 || wide(&s) >= 12)
        && n_alpha(&s) as f64 >= 0.8 * n
        && s.chars().filter(|&c| alpha(c) || ".,;:!?'\"()-\u{2013}\u{2014}\u{2018}\u{2019}\u{201c}\u{201d}\u{3001}\u{3002}\u{ff0c}".contains(c)).count() as f64 >= 0.95 * n
}
fn code_share(text: &str) -> R<(f64, f64, bool)> {
    let lines: Vec<String> = text.split('\n').filter(|l| !strip(l).is_empty()).map(|l| l.chars().take(400).collect()).collect();
    if lines.len() > 4000 {
        return Err(Bail("code_share: huge".into()));
    }
    let re = rxs::pat(CODE_LINE, 0)?;
    let mut hit = vec![];
    let mut size = vec![];
    for ln in &lines {
        let n = ln.chars().filter(|&c| !is_space(c)).count();
        let m = re.exec(&rxs::chars(ln), 0, crate::structure::re::Mode::Match, false).map_err(|_| Bail("regex step limit".into()))?.is_some();
        hit.push(m || ln.chars().filter(|&c| SIGNS.contains(c)).count() as f64 >= 0.08 * n as f64);
        size.push(n);
    }
    let rest: String = lines.iter().zip(&hit).filter(|x| !*x.1).map(|x| x.0.as_str()).collect();
    let sum: usize = size.iter().sum();
    let prose: usize = lines.iter().zip(&size).zip(&hit).filter(|((l, _), h)| !**h && sentence_line(l)).map(|((_, n), _)| *n).sum();
    Ok((
        hit.iter().filter(|&&h| h).count() as f64 / lines.len().max(1) as f64,
        prose as f64 / sum.max(1) as f64,
        wide(&rest) as f64 <= 0.3 * (n_alpha(&rest).max(1)) as f64,
    ))
}
fn like_code(lines: &[String]) -> R<bool> {
    let (share, prose, latin) = code_share(&lines.join("\n"))?;
    Ok(prose < 0.6 && share >= if latin { 0.34 } else { 0.6 })
}
fn squeeze(t: &str) -> String {
    let mut o = String::with_capacity(t.len());
    let mut prev = false;
    for c in t.chars() {
        if matches!(c, ' ' | '\t' | '\n' | '\r' | '\u{c}') {
            if !prev {
                o.push(' ');
            }
            prev = true;
        } else {
            o.push(c);
            prev = false;
        }
    }
    o
}

impl Rd {
    fn has_text(&self, s: &str) -> bool {
        lines_alnum(s)
    }
    fn put_text(&mut self, el: Id, k: usize, text: &str) {
        if k > 0 {
            let c = self.ch(el)[k - 1];
            self.dom.n[c as usize].tail.push_str(text);
        } else {
            self.dom.n[el as usize].text.push_str(text);
        }
    }
    fn part(&self, c: Id, el: Id) -> bool {
        for a in self.ancs(c) {
            if a == el {
                return !self.txt(c).is_empty();
            }
            if self.tn(a) == "li" && self.tn(c) != "main" {
                return false;
            }
        }
        false
    }
    fn items_in(&self, c: Id) -> Vec<Id> {
        let mut out = vec![];
        for li in self.all(c, &["li"]) {
            let mut a = self.dom.par(li);
            while let Some(x) = a {
                if x == c || is_lists(self.tn(x)) {
                    break;
                }
                a = self.dom.par(x);
            }
            if a == Some(c) {
                out.push(li);
            }
        }
        out
    }
    pub fn loose_lists(&mut self, root: Id) -> R<()> {
        for x in self.all(root, &["dt", "dd"]) {
            if let Some(p) = self.dom.par(x) {
                if matches!(self.tn(p), "dt" | "dd") {
                    let mut v = vec![x];
                    let mut s = self.dom.next_sib(x);
                    while let Some(y) = s {
                        v.push(y);
                        s = self.dom.next_sib(y);
                    }
                    for &y in v.iter().rev() {
                        self.add_next(p, y);
                    }
                }
            }
        }
        for el in self.all(root, &["ul", "ol", "menu", "dir"]) {
            if self.dom.par(el).is_none() {
                continue;
            }
            if self.all(el, &["main", "article", "h1", "header", "footer"]).iter().any(|&c| self.part(c, el)) {
                for li in self.ch(el) {
                    if self.tn(li) == "li" {
                        self.set_tag(li, "div");
                    }
                }
                self.set_tag(el, "div");
                continue;
            }
            if self.tn(el) == "dir" {
                self.set_tag(el, "ul");
            }
            let mut again = true;
            let mut rounds = 0;
            while again {
                again = false;
                rounds += 1;
                if rounds > 50 {
                    return Err(Bail("loose_lists: rounds".into()));
                }
                for c in self.ch(el) {
                    let t = self.tn(c);
                    let its = if self.dom.is_el(c) && t != "li" && !is_lists(t) { self.items_in(c) } else { vec![] };
                    if its.is_empty() {
                        continue;
                    }
                    if self.tn(c) == "a" && !self.a(c, "href").is_empty() {
                        for &li in &its {
                            if !self.dom.desc(li).any(|x| x != li && self.tn(x) == "a") {
                                let attrs = self.dom.n[c as usize].attrs.clone();
                                let w = self.new_tag("a", attrs);
                                let tx = self.take_text(li);
                                self.dom.n[w as usize].text = tx;
                                for x in self.ch(li) {
                                    self.dom.append_move(w, x);
                                }
                                self.dom.append(li, w);
                            }
                        }
                    }
                    self.drop_tag(c);
                    again = true;
                }
            }
            let mut loose = !strip(self.dom.text(el)).is_empty();
            if !loose {
                for c in self.ch(el) {
                    let t = self.tn(c);
                    if (self.dom.is_el(c) && t != "li" && !is_lists(t) && !is_unseen(t) && (!self.txt(c).is_empty() || t == "img" || self.dom.desc(c).any(|x| x != c && self.tn(x) == "img")))
                        || !strip(self.dom.tail(c)).is_empty()
                    {
                        loose = true;
                        break;
                    }
                }
            }
            if !loose {
                continue;
            }
            let kids = self.ch(el);
            let k = match kids.iter().position(|&c| self.tn(c) == "li") {
                Some(k) => k,
                None => {
                    self.set_tag(el, "div");
                    continue;
                }
            };
            if !strip(self.dom.text(el)).is_empty() || kids[..k].iter().any(|&c| self.dom.is_el(c) && !is_unseen(self.tn(c))) {
                let bx = self.new_tag("div", vec![]);
                let tx = self.take_text(el);
                self.dom.n[bx as usize].text = tx;
                for &c in &kids[..k] {
                    self.dom.append_move(bx, c);
                }
                self.add_prev(el, bx);
            }
            let (mut item, mut cur, mut n): (Option<Id>, Id, i64) = (None, el, 0);
            for c in self.ch(el) {
                let t = self.tn(c).to_string();
                if t == "li" {
                    if cur != el {
                        let tl = self.take_tail(c);
                        self.dom.append_move(cur, c);
                        self.dom.n[c as usize].tail = tl;
                    }
                    item = Some(c);
                    n += 1;
                } else if self.dom.is_el(c) && is_heads(&t) && !self.txt(c).is_empty() {
                    let tag = self.tn(el).to_string();
                    let attrs = self.dom.n[el as usize].attrs.clone();
                    let new = self.new_tag(&tag, attrs);
                    if tag == "ol" {
                        let st = self.a(el, "start");
                        let st = if st.is_empty() { "1" } else { st };
                        let v = if crate::util::isdigit(st.trim_start_matches('-'))? {
                            let s = self.a(el, "start");
                            let s = if s.is_empty() { "1" } else { s };
                            (crate::util::py_int(s)?.ok_or_else(|| Bail("loose_lists: start".into()))? + n).to_string()
                        } else {
                            "1".to_string()
                        };
                        self.dom.set_attr(new, "start", &v);
                    }
                    let tail = self.take_tail(c);
                    let end = self.take_tail(cur);
                    self.add_next(cur, c);
                    self.add_next(c, new);
                    self.dom.n[new as usize].tail = end;
                    cur = new;
                    item = None;
                    if !strip(&tail).is_empty() {
                        let p = self.new_tag("p", vec![]);
                        self.dom.n[p as usize].text = tail;
                        self.add_next(c, p);
                    }
                    continue;
                } else if is_lists(&t) || !self.dom.is_el(c) || is_unseen(&t) || item.is_none() {
                    if cur != el {
                        self.dom.append_move(cur, c);
                    }
                } else {
                    let it = item.unwrap();
                    let tl = self.take_tail(c);
                    self.dom.append_move(it, c);
                    self.dom.n[it as usize].tail.push_str(&tl);
                }
                if let Some(it) = item {
                    if !strip(self.dom.tail(it)).is_empty() {
                        let d = self.new_tag("div", vec![]);
                        let tl = self.take_tail(it);
                        self.dom.n[d as usize].text = tl;
                        self.dom.append(it, d);
                    }
                }
            }
        }
        for el in self.all(root, &["dl"]) {
            let mut d: Option<Id> = None;
            for c in self.ch(el) {
                let t = self.tn(c).to_string();
                if t == "dt" || t == "dd" {
                    d = if t == "dd" { Some(c) } else { None };
                } else if let Some(dd) = d.filter(|&dd| !self.a(dd, "data-atparser-dd").is_empty() && self.dom.is_el(c) && !matches!(t.as_str(), "div" | "p" | "ul" | "ol" | "table" | "blockquote" | "pre") && !is_heads(&t) && !is_unseen(&t)) {
                    let tl = self.take_tail(c);
                    self.dom.append_move(dd, c);
                    let k = self.dom.n_kids(dd);
                    self.put_text(dd, k, &tl);
                    continue;
                } else {
                    continue;
                }
                if t == "dt" && !strip(self.dom.tail(c)).is_empty() {
                    let nd = self.new_tag("dd", vec![("data-atparser-dd".into(), "1".into())]);
                    let tl = self.take_tail(c);
                    self.dom.n[nd as usize].text = tl;
                    self.add_next(c, nd);
                    d = Some(nd);
                } else if t == "dd" && !strip(self.dom.tail(c)).is_empty() {
                    let tl = self.take_tail(c);
                    let k = self.dom.n_kids(c);
                    self.put_text(c, k, &format!(" {}", tl));
                }
            }
        }
        Ok(())
    }

    fn cells_walk(&mut self, p: Id, t: Id, front: Id, depth: u32) -> R<()> {
        if depth > 100 {
            return Err(Bail("loose_cells: depth".into()));
        }
        let mut row: Option<Id> = None;
        if self.has_text(self.dom.text(p)) {
            let tx = self.take_text(p);
            let k = self.dom.n_kids(front);
            self.put_text(front, k, &tx);
        }
        for c in self.ch(p) {
            let tail = if self.has_text(self.dom.tail(c)) { Some(self.take_tail(c)) } else { None };
            let tg = self.tn(c).to_string();
            if !self.dom.is_el(c) || matches!(tg.as_str(), "caption" | "colgroup" | "col" | "table") || is_unseen(&tg) {
            } else if tg == "td" || tg == "th" {
                if self.tn(p) != "tr" {
                    let r = match row {
                        Some(r) => r,
                        None => {
                            let r = self.new_tag("tr", vec![]);
                            self.add_prev(c, r);
                            row = Some(r);
                            r
                        }
                    };
                    self.dom.append_move(r, c);
                }
            } else {
                row = None;
                let around = ROWS.contains(&tg.as_str()) || self.all(c, &["tr", "td", "th"]).into_iter().any(|x| self.ancs(x).into_iter().find(|&a| self.tn(a) == "table") == Some(t));
                if around {
                    self.cells_walk(c, t, front, depth + 1)?;
                } else if !self.txt(c).is_empty() || tg == "img" || self.dom.desc(c).any(|x| x != c && self.tn(x) == "img") {
                    self.dom.append_move(front, c);
                }
            }
            if let Some(tail) = tail {
                let k = self.dom.n_kids(front);
                self.put_text(front, k, &tail);
            }
        }
        Ok(())
    }
    pub fn loose_cells(&mut self, root: Id) -> R<()> {
        for t in self.all(root, &["table"]) {
            let front = self.new_tag("div", vec![]);
            self.cells_walk(t, t, front, 0)?;
            if (self.dom.n_kids(front) > 0 || !self.dom.text(front).is_empty()) && self.dom.par(t).is_some() {
                self.add_prev(t, front);
            }
        }
        Ok(())
    }
    pub fn quotes(&mut self, root: Id) {
        for q in self.all(root, &["q"]) {
            if !self.txt(q).is_empty() && !self.dom.iter(q).any(|x| self.dom.is_el(x) && is_blocks(self.tn(x))) {
                self.dom.n[q as usize].text.insert(0, '\u{201c}');
                let k = self.dom.n_kids(q);
                self.put_text(q, k, "\u{201d}");
                self.set_tag(q, "span");
            }
        }
    }

    fn wrapper(&self, x: Id) -> bool {
        is_wrap_tag(self.tn(x)) && !(self.tn(x) == "a" && !self.a(x, "href").is_empty()) && !self.dom.iter(x).any(|e| self.dom.is_el(e) && is_blocks(self.tn(e)))
    }
    fn shell(&mut self, x: Id, tag: Option<&str>) -> Id {
        let attrs: Vec<(String, String)> = self.dom.n[x as usize].attrs.iter().filter(|a| a.0 != "id").cloned().collect();
        let t = match tag {
            Some(t) => t.to_string(),
            None => self.tn(x).to_string(),
        };
        self.new_tag(&t, attrs)
    }
    pub fn lift_breaks(&mut self, body: Id) -> R<()> {
        let mut todo: Vec<Id> = vec![];
        let mut in_todo: HashSet<Id> = HashSet::new();
        let mut typed: HashMap<Id, bool> = HashMap::new();
        let mut steps = 0usize;
        for br in self.all(body, &["br"]) {
            let mut chain = vec![];
            let mut p = self.dom.par(br);
            while let Some(x) = p {
                steps += 1;
                if steps > 20000 {
                    return Err(Bail("lift_breaks: limit".into()));
                }
                if x == body || in_todo.contains(&x) || !self.wrapper(x) {
                    break;
                }
                chain.push(x);
                p = self.dom.par(x);
            }
            for &x in &chain {
                if !typed.contains_key(&x) {
                    let v = self.typed(x)?;
                    typed.insert(x, v);
                }
            }
            if chain.iter().any(|x| typed[x]) {
                continue;
            }
            if let Some(p) = p {
                let t = self.tn(p);
                if !(is_heads(t) || matches!(t, "a" | "pre" | "label" | "button" | "caption" | "summary" | "option" | "sup" | "sub")) {
                    for x in chain {
                        if in_todo.insert(x) {
                            todo.push(x);
                        }
                    }
                }
            }
        }
        todo.sort_by_cached_key(|&x| std::cmp::Reverse(self.dom.ancestors(x).count()));
        for w in todo {
            let end = self.take_tail(w);
            let (mut at, mut cur) = (w, w);
            for c in self.ch(w) {
                if self.tn(c) == "br" {
                    let t = self.take_tail(c);
                    self.add_next(at, c);
                    cur = self.shell(w, None);
                    self.dom.n[cur as usize].text = t;
                    self.add_next(c, cur);
                    at = cur;
                } else if cur != w {
                    self.dom.append_move(cur, c);
                }
            }
            self.dom.n[at as usize].tail = end;
            let mut x = Some(w);
            while let Some(cx) = x {
                let n = if cx == at { None } else { self.dom.next_sib(cx) };
                if self.tn(cx) != "br" && self.dom.n_kids(cx) == 0 && strip(self.dom.text(cx)).is_empty() {
                    self.drop_tag(cx);
                }
                x = n;
            }
        }
        Ok(())
    }
    fn set_off(&self, els: &[Id]) -> R<bool> {
        let mut n = 0i64;
        for &x in els {
            for e in self.dom.iter(x) {
                let t1 = if self.dom.is_el(e) { Some((self.dom.text(e), e)) } else { None };
                let t2 = if e != x { self.dom.par(e).map(|p| (self.dom.tail(e), p)) } else { None };
                for (t, o) in [t1, t2].into_iter().flatten() {
                    if !alnum(t) {
                        continue;
                    }
                    let up: Vec<Id> = self.self_ancs(o).into_iter().filter(|&a| a == x || self.is_under(a, x)).collect();
                    let mut bold = false;
                    for a in up {
                        if matches!(self.tn(a), "b" | "strong") || self.font_size_of(a)? >= 13.5 || rxs::p_search(r"font-weight\s*:\s*(?:bold|[6-9]00)", 2, self.a(a, "style"))? {
                            bold = true;
                            break;
                        }
                    }
                    if !bold {
                        return Ok(false);
                    }
                    n += n_alpha(t);
                }
            }
        }
        Ok(n >= 2)
    }
    pub fn title_lines(&mut self, body: Id) -> R<()> {
        for x in self.all(body, &["div", "td", "body", "center", "blockquote", "section", "article", "main", "dd", "li", "p"]) {
            let mut rows: Vec<(Vec<Id>, bool, Option<Id>)> = vec![];
            let mut row: Vec<Id> = vec![];
            let mut loose = alnum(self.dom.text(x));
            for c in self.ch(x) {
                let end = !self.dom.is_el(c) || self.tn(c) == "br" || is_blocks(self.tn(c)) || self.dom.iter(c).any(|e| self.dom.is_el(e) && is_blocks(self.tn(e)));
                if !end {
                    row.push(c);
                    loose = loose || alnum(self.dom.tail(c));
                } else if self.dom.is_el(c) {
                    rows.push((std::mem::take(&mut row), loose, Some(c)));
                    loose = alnum(self.dom.tail(c));
                }
            }
            rows.push((row, loose, None));
            if rows.len() > 20000 {
                return Err(Bail("title_lines: rows".into()));
            }
            let whole = matches!(self.tn(x), "p" | "li");
            if whole && rows.iter().any(|r| r.2.map_or(false, |e| self.tn(e) != "br")) {
                continue;
            }
            for k in 0..rows.len() - 1 {
                let (els, loose, end) = (rows[k].0.clone(), rows[k].1, rows[k].2.unwrap());
                let (below, text) = (rows[k + 1].0.clone(), rows[k + 1].1);
                if loose || els.is_empty() {
                    continue;
                }
                if self.tn(end) == "br" && (!(text || below.iter().any(|&e| alnum(&self.txt(e)))) || (!text && self.set_off(&below)?)) {
                    continue;
                }
                let t = super::utl::norm_ws(&els.iter().map(|&e| self.txt(e)).collect::<Vec<_>>().join(" "));
                if len(&t) > 80 || !self.set_off(&els)? || els.iter().map(|&e| self.own_letters(e)).sum::<i64>() < 2 || t.chars().next_back().map_or(true, |c| ",;\u{3001}".contains(c)) {
                    continue;
                }
                if whole {
                    for br in [if k > 0 { rows[k - 1].2 } else { None }, Some(end)].into_iter().flatten() {
                        if self.tn(br) == "br" {
                            let more = self.new_tag("br", vec![]);
                            let tl = self.take_tail(br);
                            self.dom.n[more as usize].tail = tl;
                            self.add_next(br, more);
                        }
                    }
                    continue;
                }
                let bx = self.new_tag("p", vec![]);
                self.add_prev(els[0], bx);
                for &e in &els {
                    self.dom.append_move(bx, e);
                }
                if self.tn(end) == "br" {
                    self.keep_tail(end);
                    self.dom.remove(end);
                }
            }
        }
        Ok(())
    }
    pub fn divide_paragraphs(&mut self, body: Id) -> R<()> {
        for x in self.all(body, &["p", "li"]) {
            let kids = self.ch(x);
            let mut gaps: HashSet<usize> = HashSet::new();
            for i in 0..kids.len().saturating_sub(1) {
                if self.tn(kids[i]) == "br" && self.tn(kids[i + 1]) == "br" && strip(self.dom.tail(kids[i])).is_empty() {
                    gaps.insert(i);
                }
            }
            if gaps.is_empty() || kids.iter().any(|&c| self.dom.iter(c).any(|e| self.dom.is_el(e) && is_blocks(self.tn(e)))) {
                continue;
            }
            let mut parts: Vec<(String, Vec<Id>)> = vec![(self.dom.text(x).to_string(), vec![])];
            let mut i = 0;
            while i < kids.len() {
                if gaps.contains(&i) {
                    while gaps.contains(&i) {
                        i += 1;
                    }
                    parts.push((self.dom.tail(kids[i]).to_string(), vec![]));
                } else {
                    parts.last_mut().unwrap().1.push(kids[i]);
                }
                i += 1;
            }
            self.dom.n[x as usize].text.clear();
            for &c in &kids {
                self.dom.remove(c);
            }
            parts.retain(|q| !strip(&q.0).is_empty() || q.1.iter().any(|&c| self.tn(c) != "br" || !strip(self.dom.tail(c)).is_empty()));
            let li = self.tn(x) == "li";
            let mut at = x;
            for (k, (text, els)) in parts.into_iter().enumerate() {
                if li {
                    at = self.new_tag("p", vec![]);
                    self.dom.append(x, at);
                } else if k > 0 {
                    let end = self.take_tail(at);
                    let new = self.shell(x, None);
                    self.add_next(at, new);
                    self.dom.n[new as usize].tail = end;
                    at = new;
                }
                self.dom.n[at as usize].text = text;
                for e in els {
                    self.dom.append_move(at, e);
                }
            }
        }
        Ok(())
    }

    fn px_of(&self, im: Id) -> R<Option<f64>> {
        let mut said = vec![self.a(im, "width").to_string(), self.a(im, "height").to_string()];
        let st = self.a(im, "style");
        if !st.is_empty() {
            let re = rxs::pat(SIDE, 2)?;
            let ch = rxs::chars(st);
            let mut pos = 0;
            while pos <= ch.len() {
                match re.exec(&ch, pos, crate::structure::re::Mode::Search, false).map_err(|_| Bail("regex step limit".into()))? {
                    Some(m) => {
                        said.push(rxs::sub_chars(&ch, &m, 1).unwrap_or_default());
                        pos = m[1] as usize;
                    }
                    None => break,
                }
            }
        }
        let mut best: Option<f64> = None;
        for s in said {
            if let Some(g) = rxs::p_full_g(r"\s*(\d+(?:\.\d+)?|\.\d+)\s*(px|em|rem|ex|pt)?\s*", 2, &s)? {
                let n: f64 = g[1].as_deref().unwrap_or("").parse().map_err(|_| Bail("px: float".into()))?;
                let u = super::utl::lower(g[2].as_deref().unwrap_or(""))?;
                let v = n * match u.as_str() {
                    "em" | "rem" => 16.0,
                    "ex" => 8.0,
                    "pt" => 1.34,
                    _ => 1.0,
                };
                best = Some(best.map_or(v, |b: f64| b.min(v)));
            }
        }
        Ok(best)
    }
    pub fn icon(&self, im: Id) -> R<bool> {
        let px = self.px_of(im)?;
        let alt = strip(self.a(im, "alt"));
        Ok(px.map_or(false, |p| p <= 24.0) || (!alt.is_empty() && len(alt) <= 3 && !alnum(alt)))
    }
    pub fn late_pictures(&mut self, root: Id) -> R<()> {
        let ims = self.all(root, &["img"]);
        let mut n: HashMap<Option<String>, i64> = HashMap::new();
        for &im in &ims {
            *n.entry(self.dom.attr(im, "src").map(|s| s.to_string())).or_insert(0) += 1;
        }
        for &im in &ims {
            let nx = self.dom.next_sib(im);
            let twin: Vec<Id> = match nx {
                Some(t) if self.tn(t) == "noscript" && strip(self.dom.tail(im)).is_empty() => self.all(t, &["img"]).into_iter().filter(|&x| x != t).collect(),
                _ => vec![],
            };
            if twin.len() == 1 && !self.a(twin[0], "src").is_empty() && !alnum(&self.txt(nx.unwrap())) {
                let v = self.a(twin[0], "src").to_string();
                self.dom.set_attr(im, "src", &v);
                continue;
            }
            let src = strip(self.a(im, "src"));
            let cnt = n.get(&self.dom.attr(im, "src").map(|s| s.to_string())).copied().unwrap_or(0);
            if !src.is_empty() && !(src.starts_with("data:") && len(src) < 2000) && cnt < 3 {
                continue;
            }
            let attrs = self.dom.n[im as usize].attrs.clone();
            for (k, v) in attrs {
                let v = strip(&v).to_string();
                if k.starts_with("data-") && !v.is_empty() && !v.contains(' ') && !v.starts_with("data:") && rxs::p_search(IMGFILE, 2, &v)? {
                    self.dom.set_attr(im, "src", &v);
                    break;
                }
            }
        }
        Ok(())
    }
    pub fn inline_icons(&mut self, root: Id) -> R<()> {
        for im in self.all(root, &["img"]) {
            let mut p = self.dom.par(im);
            while let Some(x) = p {
                if !matches!(self.tn(x), "a" | "span" | "small" | "sup" | "sub" | "font" | "b" | "strong" | "i" | "em" | "u" | "big" | "bdi") {
                    break;
                }
                p = self.dom.par(x);
            }
            let p = match p {
                Some(p) => p,
                None => continue,
            };
            let t = self.tn(p);
            if (matches!(t, "p" | "li" | "td" | "th" | "dd" | "dt" | "div") || is_heads(t)) && self.icon(im)? && alnum(&self.txt(p)) {
                let mut alt = strip(self.a(im, "alt")).to_string();
                if len(&alt) > 40 || rxs::p_search(IMGFILE, 2, &alt)? {
                    alt.clear();
                }
                let pre = if alnum(&alt) { format!(" {} ", alt) } else { alt };
                self.dom.n[im as usize].tail.insert_str(0, &pre);
                self.dom.drop_tree(im);
            }
        }
        Ok(())
    }
    pub fn open_boxes(&mut self, li: Id) {
        for x in self.ch(li) {
            if self.dom.is_el(x) && matches!(self.tn(x), "dl" | "section" | "article" | "address" | "center" | "details" | "fieldset") && !self.dom.desc(x).any(|c| c != x && matches!(self.tn(c), "ul" | "ol" | "table")) {
                for c in self.all(x, &["dt", "dd", "summary", "legend", "section", "article", "address", "center"]) {
                    self.set_tag(c, "div");
                }
                let kids = self.ch(x);
                if kids.iter().any(|&c| matches!(self.tn(c), "div" | "p")) && strip(self.dom.text(x)).is_empty() && !kids.iter().any(|&c| !strip(self.dom.tail(c)).is_empty()) {
                    self.drop_tag(x);
                } else {
                    self.set_tag(x, "div");
                }
            }
        }
    }
    pub fn item_pictures(&mut self, li: Id) -> R<Vec<Id>> {
        let mut out = vec![];
        'next: for e in self.all(li, &["figure", "img"]) {
            let mut up = vec![];
            for a in self.ancs(e) {
                if a == li {
                    break;
                }
                up.push(a);
            }
            if up.iter().any(|&a| matches!(self.tn(a), "ul" | "ol" | "table" | "figure")) {
                continue;
            }
            for &a in &up {
                if self.tn(a) == "a" && !rxs::p_search(IMGFILE, 2, self.a(a, "href"))? {
                    continue 'next;
                }
            }
            let ims = if self.tn(e) == "img" { vec![e] } else { self.all(e, &["img"]) };
            if ims.is_empty() {
                continue;
            }
            let mut all_icons = true;
            for &im in &ims {
                if !self.icon(im)? {
                    all_icons = false;
                    break;
                }
            }
            if !all_icons && ims.iter().all(|&im| !self.a(im, "src").is_empty()) {
                out.push(e);
            }
        }
        Ok(out)
    }
    pub fn keep_tail(&mut self, x: Id) -> usize {
        let t = self.take_tail(x);
        match self.dom.prev_sib(x) {
            Some(p) => self.dom.n[p as usize].tail.push_str(&t),
            None => {
                if let Some(p) = self.dom.par(x) {
                    self.dom.n[p as usize].text.push_str(&t);
                }
            }
        }
        len(strip(&t))
    }

    pub fn pre_text(&mut self, pre: Id) -> R<String> {
        let mut out: Vec<String> = vec![];
        self.pre_rec(pre, pre, &mut out, 0)?;
        Ok(out.concat())
    }
    fn pre_rec(&mut self, pre: Id, e: Id, out: &mut Vec<String>, depth: u32) -> R<()> {
        if depth > 300 {
            return Err(Bail("pre_text: depth".into()));
        }
        if self.tn(e) == "br" {
            out.push("\n".into());
            return Ok(());
        }
        if e != pre {
            if self.skip(e)? {
                return Ok(());
            }
            if rxs::p_search(LINE_NO, 2, self.a(e, "class"))? {
                let t = self.txt(e);
                if t.is_empty() || counts(&t)? {
                    return Ok(());
                }
            }
        }
        out.push(self.dom.text(e).to_string());
        for c in self.ch(e) {
            if self.dom.is_el(c) {
                self.pre_rec(pre, c, out, depth + 1)?;
                if matches!(self.tn(c), "div" | "p" | "li" | "tr" | "dt" | "dd")
                    && !self.dom.tail(c).trim_start_matches(|x| x == ' ' || x == '\t').starts_with('\n')
                    && !out.iter().rev().find(|t| !t.is_empty()).map_or(true, |t| t.ends_with('\n'))
                {
                    out.push("\n".into());
                }
            }
            out.push(self.dom.tail(c).to_string());
        }
        Ok(())
    }
    pub fn divide_listings(&mut self, root: Id) -> R<()> {
        const BOXES: [&str; 12] = ["main", "article", "section", "nav", "header", "footer", "aside", "figure", "blockquote", "ul", "ol", "dl"];
        for pre in self.all(root, &["pre"]) {
            for x in self.all(pre, &["dt", "dd"]) {
                let a = self.ancs(x).into_iter().find(|&a| self.tn(a) == "dl" || a == pre).unwrap_or(pre);
                if a == pre {
                    self.dom.n[x as usize].text.insert(0, '\n');
                    self.drop_tag(x);
                }
            }
            let whole = self.txt(pre);
            let mut parts = vec![];
            for x in self.descendants(pre) {
                let t = self.tn(x);
                if !(is_heads(t) || BOXES.contains(&t) || t == "table" || t == "p") {
                    continue;
                }
                let tx = self.txt(x);
                if !tx.is_empty() && (is_heads(t) || tx != whole) && (t != "p" || sentence_line(&tx)) {
                    parts.push(x);
                }
            }
            if parts.is_empty() || self.dom.par(pre).is_none() {
                continue;
            }
            let own: HashSet<Id> = parts.iter().copied().collect();
            parts.retain(|&x| !self.dom.ancestors(x).any(|a| own.contains(&a)));
            let mut open = vec![];
            let mut seen = HashSet::new();
            for &p in &parts {
                for a in self.ancs(p) {
                    if a == pre {
                        break;
                    }
                    if seen.insert(a) {
                        open.push(a);
                    }
                }
            }
            for x in open {
                if is_blocks(self.tn(x)) {
                    self.dom.n[x as usize].text.insert(0, '\n');
                    self.dom.n[x as usize].tail.insert(0, '\n');
                }
                self.drop_tag(x);
            }
            let own: HashSet<Id> = parts.into_iter().collect();
            let mut cur = pre;
            for c in self.ch(pre) {
                if own.contains(&c) {
                    let t = self.take_tail(c);
                    let end = self.take_tail(cur);
                    self.add_next(cur, c);
                    let attrs: Vec<(String, String)> = self.dom.n[pre as usize].attrs.iter().filter(|a| a.0 != "id").cloned().collect();
                    cur = self.new_tag("pre", attrs);
                    self.dom.n[cur as usize].text = t;
                    self.dom.n[cur as usize].tail = end;
                    self.add_next(c, cur);
                } else if cur != pre {
                    self.dom.append_move(cur, c);
                }
            }
        }
        Ok(())
    }
    fn line_boxes(&mut self, x: Id, depth: u32) -> R<Option<Vec<Id>>> {
        if depth > 100 {
            return Err(Bail("line_boxes: depth".into()));
        }
        let mut out = vec![];
        if !strip(self.dom.text(x)).is_empty() || self.has(x, &["img", "table", "ul", "ol", "p", "h1", "h2", "h3", "h4", "h5", "h6"]) {
            return Ok(None);
        }
        for c in self.ch(x) {
            if !strip(self.dom.tail(c)).is_empty() {
                return Ok(None);
            }
            if self.tn(c) != "div" {
                if self.dom.is_el(c) && !self.txt(c).is_empty() {
                    return Ok(None);
                }
                continue;
            }
            let mut inner = false;
            for d in self.all(c, &["div"]) {
                if d != c && rxs::p_search(LINE_BOX, 2, self.a(d, "class"))? {
                    inner = true;
                    break;
                }
            }
            if rxs::p_search(LINE_BOX, 2, self.a(c, "class"))? && !inner {
                out.push(c);
            } else if inner {
                match self.line_boxes(c, depth + 1)? {
                    Some(g) => out.extend(g),
                    None => return Ok(None),
                }
            } else if out.is_empty() && !self.txt(c).is_empty() {
                return Ok(None);
            }
        }
        Ok(Some(out))
    }
    pub fn line_listings(&mut self, body: Id) -> R<()> {
        let mut done: HashSet<Id> = HashSet::new();
        for x in self.all(body, &["div"]) {
            if self.dom.par(x).is_none() || self.dom.ancestors(x).any(|a| done.contains(&a)) || !self.ch(x).iter().any(|&c| self.tn(c) == "div") {
                continue;
            }
            let mut inner = false;
            for d in self.all(x, &["div"]) {
                if d != x && rxs::p_search(LINE_BOX, 2, self.a(d, "class"))? {
                    inner = true;
                    break;
                }
            }
            if !inner || rxs::p_search(LINE_BOX, 2, self.a(x, "class"))? {
                continue;
            }
            let lines = match self.line_boxes(x, 0)? {
                Some(l) if !l.is_empty() => l,
                _ => continue,
            };
            let mut named = rxs::p_search(LISTING, 2, self.a(x, "class"))?;
            if !named {
                'l: for &c in &lines {
                    for e in self.descendants(c) {
                        if !self.dom.is_el(e) {
                            continue;
                        }
                        if rxs::p_search(LINE_NO, 2, self.a(e, "class"))? && counts(&self.txt(e))? {
                            named = true;
                            break 'l;
                        }
                        if self.tn(e) == "span" && rxs::p_search(COLOUR, 2, self.a(e, "class"))? {
                            named = true;
                            break 'l;
                        }
                    }
                }
            }
            if !named {
                continue;
            }
            let mut text = vec![];
            for &c in &lines {
                let t = self.pre_text(c)?;
                text.push(crate::util::rstrip(&t.trim_matches('\n').replace('\u{a0}', " ")).to_string());
            }
            let cut = text.iter().filter(|l| !l.is_empty()).map(|l| l.chars().count() - crate::util::lstrip(l).chars().count()).min().unwrap_or(0);
            let text: String = text.iter().map(|l| l.chars().skip(cut).collect::<String>()).collect::<Vec<_>>().join("\n");
            let (code, prose, latin) = code_share(&text)?;
            if prose < 0.6 && code >= if latin { 0.34 } else { 0.6 } {
                for c in self.ch(x) {
                    self.dom.remove(c);
                }
                let p = self.new_tag("pre", vec![("class".into(), "code".into())]);
                self.dom.n[p as usize].text = text;
                self.dom.append(x, p);
                done.insert(x);
            }
        }
        Ok(())
    }
    pub fn shown_lines(&mut self, x: Id) -> R<Vec<String>> {
        let mut out = vec![String::new()];
        self.shown_rec(x, x, false, &mut out, 0)?;
        while out.last().map_or(false, |l| strip(l).is_empty()) {
            out.pop();
        }
        Ok(out.iter().map(|l| crate::util::rstrip(&l.replace('\u{a0}', " ")).to_string()).collect())
    }
    fn shown_add(out: &mut Vec<String>, t: &str, asis: bool) {
        let mut t = t.replace("\r\n", "\n");
        if !asis {
            t = squeeze(&t);
            let last = out.last().unwrap();
            if last.is_empty() || last.ends_with(' ') {
                t = t.trim_start_matches(' ').to_string();
            }
        }
        let mut it = t.split('\n');
        if let Some(a) = it.next() {
            out.last_mut().unwrap().push_str(a);
        }
        for m in it {
            out.push(m.to_string());
        }
    }
    fn shown_rec(&mut self, x: Id, e: Id, asis: bool, out: &mut Vec<String>, depth: u32) -> R<()> {
        if depth > 300 {
            return Err(Bail("shown_lines: depth".into()));
        }
        if self.tn(e) == "br" {
            out.push(String::new());
            return Ok(());
        }
        let asis = asis || self.tn(e) == "pre" || rxs::p_search(r"white-space\s*:\s*(?:pre|break-spaces)", 2, self.a(e, "style"))?;
        let t = self.tn(e);
        let bx = e != x && (is_blocks(t) || t == "li" || t == "tr");
        if bx && !strip(out.last().unwrap()).is_empty() {
            out.push(String::new());
        }
        let tx = self.dom.text(e).to_string();
        Self::shown_add(out, &tx, asis);
        for c in self.ch(e) {
            if self.dom.is_el(c) && !self.skip(c)? {
                self.shown_rec(x, c, asis, out, depth + 1)?;
            }
            let tl = self.dom.tail(c).to_string();
            Self::shown_add(out, &tl, asis);
        }
        if bx && !strip(out.last().unwrap()).is_empty() {
            out.push(String::new());
        }
        Ok(())
    }
    fn put_listing(&mut self, x: Id, lines: &[String], cls: &str) {
        let p = self.new_tag("pre", vec![("class".into(), cls.to_string())]);
        self.dom.n[p as usize].text = lines.join("\n");
        let tl = self.take_tail(x);
        self.dom.n[p as usize].tail = tl;
        self.add_prev(x, p);
        self.dom.remove(x);
        if let Some(up) = self.dom.par(p) {
            if self.tn(up) == "code" && self.txt(up) == self.txt(p) {
                self.drop_tag(up);
            }
        }
    }
    pub fn typed(&mut self, x: Id) -> R<bool> {
        if !matches!(self.tn(x), "code" | "tt" | "samp") || self.dom.iter(x).any(|e| e != x && self.dom.is_el(e) && is_blocks(self.tn(e))) || self.has(x, &["img", "a", "input"]) || !self.own_lines(x) {
            return Ok(false);
        }
        let l = self.shown_lines(x)?;
        like_code(&l)
    }
    pub fn own_lines(&self, x: Id) -> bool {
        let mut p = self.dom.prev_sib(x);
        let n = self.dom.next_sib(x);
        while let Some(q) = p {
            if self.tn(q) != "br" && self.txt(q).is_empty() && strip(self.dom.tail(q)).is_empty() {
                p = self.dom.prev_sib(q);
            } else {
                break;
            }
        }
        let before = match p {
            Some(p) => self.dom.tail(p),
            None => self.dom.par(x).map_or("", |q| self.dom.text(q)),
        };
        strip(before).is_empty()
            && p.map_or(true, |p| self.tn(p) == "br" || is_blocks(self.tn(p)))
            && strip(self.dom.tail(x)).is_empty()
            && n.map_or(true, |n| self.tn(n) == "br" || is_blocks(self.tn(n)) || self.txt(n).is_empty())
    }
    pub fn bare_listings(&mut self, body: Id) -> R<()> {
        for t in self.all(body, &["table"]) {
            if self.dom.par(t).is_none() || self.has(t, &["img", "caption", "th", "input"]) || self.all(t, &["table"]).len() > 1 {
                continue;
            }
            let rows: Vec<Vec<Id>> = self.all(t, &["tr"]).iter().map(|&tr| self.ch(tr).into_iter().filter(|&c| self.tn(c) == "td").collect()).collect();
            if rows.is_empty() || rows.iter().any(|r| r.len() != 2) {
                continue;
            }
            let lines: Vec<String>;
            if rows.len() == 1 {
                let (a, b) = (rows[0][0], rows[0][1]);
                let mut n = vec![];
                for ln in self.shown_lines(a)? {
                    n.extend(ln.split(is_space).filter(|x| !x.is_empty()).map(|x| x.to_string()));
                }
                let p = self.first(b, &["pre"]);
                let btxt = self.txt(b);
                let whole = match p {
                    Some(p) => self.txt(p) == btxt,
                    None => false,
                };
                lines = if whole {
                    let s = self.pre_text(p.unwrap())?;
                    s.trim_matches('\n').replace('\u{a0}', " ").split('\n').map(|x| x.to_string()).collect()
                } else {
                    self.shown_lines(b)?
                };
                if n.is_empty() || !counts(&n.join(" "))? || btxt.is_empty() {
                    continue;
                }
                let named = p.is_some() && (self.has(a, &["pre"]) || rxs::p_search(LINE_NO, 2, self.a(a, "class"))?);
                if !named && !(n.len() > 1 && n.len() == lines.len() && like_code(&lines)?) {
                    continue;
                }
                if whole {
                    let p = p.unwrap();
                    let tl = self.take_tail(t);
                    self.dom.n[p as usize].tail = tl;
                    self.add_prev(t, p);
                    self.dom.remove(t);
                    if let Some(up) = self.dom.par(p) {
                        if self.tn(up) == "code" && self.txt(up) == self.txt(p) {
                            self.drop_tag(up);
                        }
                    }
                    continue;
                }
            } else {
                let n: Vec<String> = rows.iter().map(|r| {
                    let s = self.txt(r[0]);
                    if s.is_empty() {
                        self.a(r[0], "data-line-number").to_string()
                    } else {
                        s
                    }
                }).collect();
                if !counts(&n.join(" "))? || n.iter().any(|x| x.is_empty()) {
                    continue;
                }
                let mut named = false;
                for r in &rows {
                    if rxs::p_search(LINE_NO, 2, self.a(r[0], "class"))? || !self.a(r[0], "data-line-number").is_empty() {
                        named = true;
                        break;
                    }
                }
                if !named {
                    continue;
                }
                let mut v = vec![];
                for r in &rows {
                    let s = self.pre_text(r[1])?;
                    v.push(crate::util::rstrip(&s.trim_matches('\n').replace('\u{a0}', " ")).to_string());
                }
                lines = v;
                if lines.iter().any(|l| l.contains('\n')) || !like_code(&lines)? {
                    continue;
                }
            }
            let cls = format!("code {}", self.a(t, "class"));
            self.put_listing(t, &lines, &cls);
        }
        for x in self.all(body, &["code", "tt", "samp", "div", "p", "td"]) {
            let mut x = x;
            if self.dom.par(x).is_none() || !self.has(x, &["br"]) || self.txt(x).is_empty() || self.dom.iter(x).any(|e| e != x && self.dom.is_el(e) && is_blocks(self.tn(e))) || self.has(x, &["img", "a", "input"]) {
                continue;
            }
            if self.dom.ancestors(x).any(|a| matches!(self.tn(a), "pre" | "code" | "tt" | "samp")) {
                continue;
            }
            let cls = self.a(x, "class").to_string();
            let st = self.a(x, "style").to_string();
            let mut tint = 0;
            for e in self.all(x, &["span"]) {
                if rxs::p_search(COLOUR, 2, self.a(e, "class"))? {
                    tint += 1;
                }
            }
            if !(self.typed(x)? || {
                let c = rxs::p_sub(TONGUE, 2, " ", &cls)?;
                rxs::p_search(LANG, 0, &c)?
            } || tint > 1
                || rxs::p_search(r"font(?:-family)?\s*:[^;]*(?:mono|consolas|courier|menlo)", 2, &st)?)
            {
                continue;
            }
            let lines = self.shown_lines(x)?;
            if lines.len() > 1 && like_code(&lines)? {
                if self.tn(x) == "td" {
                    let p = self.new_tag("div", vec![]);
                    let tx = self.take_text(x);
                    self.dom.n[p as usize].text = tx;
                    for c in self.ch(x) {
                        self.dom.append_move(p, c);
                    }
                    self.dom.append(x, p);
                    x = p;
                }
                self.put_listing(x, &lines, &format!("code {}", cls));
            }
        }
        Ok(())
    }
    fn language(&mut self, x: Id) -> R<String> {
        let cls = rxs::p_sub(TONGUE, 2, " ", self.a(x, "class"))?;
        let group = |p: &'static str, fl: u32, s: &str| -> R<Option<String>> {
            let re = rxs::pat(p, fl)?;
            let ch = rxs::chars(s);
            Ok(re.exec(&ch, 0, crate::structure::re::Mode::Search, false).map_err(|_| Bail("regex step limit".into()))?.and_then(|m| rxs::sub_chars(&ch, &m, 1)))
        };
        let mut m = group(LANG, 0, &cls)?;
        if m.is_none() {
            m = group(r"(?:^|\s)brush:\s*([a-z][a-z0-9+#]*)", 2, &cls)?;
        }
        if m.is_none() {
            if let Some(h) = group(r"(?:^|\s)highlight-(?:source-|text-)?([a-z][a-z0-9+#]*)(?=$|\s)", 2, &cls)? {
                let mut boxes = vec![x];
                boxes.extend(self.ch(x).into_iter().filter(|&c| self.dom.is_el(c)));
                for e in boxes {
                    if rxs::p_search(r"(?:^|\s)highlight(?:$|\s)", 2, self.a(e, "class"))? {
                        m = Some(h);
                        break;
                    }
                }
            }
        }
        let m = match m {
            Some(m) => m,
            None => {
                let mut r = String::new();
                for (k, v) in self.dom.n[x as usize].attrs.clone() {
                    let v = strip(&v).to_string();
                    if rxs::p_full(r"data-(?:[a-z]+-)?lang(?:uage)?", 0, &k)? && rxs::p_full(r"[A-Za-z][A-Za-z0-9+#.]*", 0, &v)? && !rxs::p_search(TONGUE, 2, &format!("lang-{}", v))? {
                        r = v;
                        break;
                    }
                }
                r
            }
        };
        let low = super::utl::lower(&m)?;
        Ok(if matches!(low.as_str(), "text" | "plain" | "plaintext" | "txt" | "none" | "default" | "nohighlight" | "auto" | "unknown") { String::new() } else { m })
    }
    pub fn code_language(&mut self, pre: Id) -> R<Option<String>> {
        let mut near = vec![pre];
        near.extend(self.ancs(pre).into_iter().take(2).filter(|&a| matches!(self.tn(a), "div" | "figure" | "section" | "td")));
        near.extend(self.ch(pre).into_iter().filter(|&c| self.dom.is_el(c)));
        let joined = near.iter().map(|&x| self.a(x, "class")).collect::<Vec<_>>().join(" ");
        let cls = rxs::p_sub(TONGUE, 2, " ", &joined)?;
        let text = self.pre_text(pre)?;
        let tagged = self.has(pre, &["code", "samp", "kbd", "tt", "var"]) || rxs::p_search(CODE_CLS, 2, &cls)?;
        if tagged {
            if rxs::p_search(PLAINC, 2, &cls)? && code_share(&text)?.1 >= 0.6 {
                return Ok(None);
            }
        } else {
            let (code, prose, latin) = code_share(&text)?;
            if !(prose < 0.6 && code >= if latin { 0.34 } else { 0.6 }) {
                return Ok(None);
            }
        }
        for x in near {
            let g = self.language(x)?;
            if !g.is_empty() {
                return Ok(Some(g));
            }
        }
        Ok(Some(String::new()))
    }
    pub fn only_code(&self, x: Id) -> Option<Id> {
        let p = if self.tn(x) == "pre" { Some(x) } else { self.dom.desc(x).find(|&c| c != x && self.tn(c) == "pre") };
        p.filter(|&p| (p == x || self.txt(p) == self.txt(x)) && !self.txt(p).is_empty())
    }
}

// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use super::fxml::{attr, ln, N};
use super::styles::{pint, Styles};
use crate::bail;
use crate::structure::re::{Mode, Regex};
use crate::util::{strip, Bail, R};
use std::collections::{BTreeMap, HashMap, HashSet};

fn text_of(e: N, out: &mut String, depth: usize) -> R<()> {
    if depth > 150 {
        bail!("odt: deep");
    }
    for c in e.children() {
        if c.is_text() {
            out.push_str(c.text().unwrap_or(""));
        } else if c.is_element() {
            let n = ln(c);
            if n != "note" {
                if n == "tab" {
                    out.push('\t');
                } else if n == "s" {
                    out.push(' ');
                }
                text_of(c, out, depth + 1)?;
            }
        }
    }
    Ok(())
}
fn full_text(e: N) -> R<String> {
    let mut s = String::new();
    text_of(e, &mut s, 0)?;
    Ok(s)
}
fn norm(t: &str) -> String {
    t.chars().filter(|c| crate::unitab2::is_w(*c)).collect::<String>().to_lowercase()
}
fn digits(no: &str) -> R<Vec<i64>> {
    let mut out = vec![];
    let mut cur: Option<i64> = None;
    for c in no.chars() {
        if let Some(d) = c.to_digit(10) {
            let v = cur.unwrap_or(0) * 10 + d as i64;
            if v > 1_000_000 {
                bail!("odt: outline number");
            }
            cur = Some(v);
        } else {
            if !c.is_ascii() && crate::unitab::is_nd(c) {
                bail!("odt: outline unicode digit");
            }
            out.extend(cur.take());
        }
    }
    out.extend(cur);
    Ok(out)
}
fn entries(content: N) -> R<HashMap<String, Vec<Option<String>>>> {
    let mut out: HashMap<String, Vec<Option<String>>> = HashMap::new();
    let mut re: Option<Regex> = None;
    let mut work = 0usize;
    for parent in content.descendants().filter(|x| x.is_element() && ln(*x) == "table-of-content") {
        for body in parent.children().filter(|x| x.is_element() && ln(*x) == "index-body") {
            for p in body.descendants().filter(|x| x.is_element() && ln(*x) == "p") {
                let t = full_text(p)?;
                work += t.len();
                if work > 400_000 {
                    bail!("odt: huge contents list");
                }
                if re.is_none() {
                    re = Some(Regex::compile("\\s*((?:\\d{1,3}|[A-Za-z]|[ivxIVX]{1,5})(?:\\.\\d{1,3})*[.)]?)\\t+\\s*(\\S.*)", 16).map_err(|_| Bail("toc regex".into()))?);
                }
                let c: Vec<char> = t.chars().collect();
                let caps = match re.as_ref().unwrap().exec(&c, 0, Mode::Match, false) {
                    Ok(m) => m,
                    Err(_) => bail!("regex step limit"),
                };
                let (no, t) = match caps {
                    Some(m) => (Some(c[m[2] as usize..m[3] as usize].iter().collect::<String>()), c[m[4] as usize..m[5] as usize].iter().collect::<String>()),
                    None => (None, t),
                };
                let t = match t.rfind('\t') {
                    Some(k) => norm(&t[..k]),
                    None => norm(&t),
                };
                if !t.is_empty() {
                    out.entry(t).or_default().push(no);
                }
            }
        }
    }
    Ok(out)
}

struct Level {
    fmt: String,
    prefix: String,
    suffix: String,
    start: i64,
    shown: i64,
}

pub struct OutlineNumbers {
    levels: HashMap<i64, Level>,
    styles: HashMap<String, (Option<String>, bool)>,
    count: BTreeMap<i64, i64>,
    toc: HashMap<String, Vec<Option<String>>>,
    shown: bool,
    depth: i64,
}

fn anc<'a>(n: N<'a>, name: &str) -> bool {
    let mut p = n.parent();
    while let Some(x) = p {
        if x.is_element() && ln(x) == name {
            return true;
        }
        p = x.parent();
    }
    false
}

impl OutlineNumbers {
    pub fn new(content: N, styles_root: Option<N>) -> R<OutlineNumbers> {
        let mut s = OutlineNumbers { levels: HashMap::new(), styles: HashMap::new(), count: BTreeMap::new(), toc: HashMap::new(), shown: false, depth: 0 };
        for root in [styles_root, Some(content)].into_iter().flatten() {
            for o in root.descendants().filter(|x| x.is_element()) {
                match ln(o) {
                    "outline-level-style" => {
                        if let Some(f) = attr(Some(o), "num-format").filter(|x| !x.is_empty()) {
                            let l = Level {
                                fmt: f.to_string(),
                                prefix: attr(Some(o), "num-prefix").unwrap_or("").to_string(),
                                suffix: attr(Some(o), "num-suffix").unwrap_or("").to_string(),
                                start: pint(attr(Some(o), "start-value"), 1)?,
                                shown: pint(attr(Some(o), "display-levels"), 1)?,
                            };
                            s.levels.insert(pint(attr(Some(o), "level"), 1)?, l);
                        }
                    }
                    "style" => {
                        if attr(Some(o), "family") == Some("paragraph") {
                            if let Some(nm) = attr(Some(o), "name") {
                                s.styles.insert(nm.to_string(), (attr(Some(o), "parent-style-name").map(str::to_string), attr(Some(o), "list-style-name").is_some()));
                            }
                        }
                    }
                    _ => {}
                }
            }
        }
        if !s.levels.is_empty() {
            s.toc = entries(content)?;
        }
        if !s.toc.is_empty() {
            let (mut found, mut numbers, mut depth) = (0i64, 0i64, 0i64);
            for h in content.descendants().filter(|x| x.is_element() && ln(*x) == "h") {
                if s.level(h)? == 0 || s.own_list(h) {
                    continue;
                }
                if let Some(v) = s.toc.get(&norm(&full_text(h)?)) {
                    found += 1;
                    if let Some(x) = v[0].as_ref().filter(|x| !x.is_empty()) {
                        numbers += 1;
                        depth = depth.max(digits(x)?.len() as i64);
                    }
                }
            }
            s.shown = numbers >= 3.max(2 * (found - numbers));
            s.depth = depth;
        }
        Ok(s)
    }

    fn level(&self, h: N) -> R<i64> {
        let lv = pint(attr(Some(h), "outline-level"), 1)?;
        Ok(if self.levels.contains_key(&lv) && !anc(h, "list") { lv } else { 0 })
    }

    fn own_list(&self, h: N) -> bool {
        let mut name = attr(Some(h), "style-name");
        let mut seen: HashSet<&str> = HashSet::new();
        while let Some(n) = name {
            let Some((parent, own)) = self.styles.get(n) else { break };
            if !seen.insert(n) {
                break;
            }
            if *own {
                return true;
            }
            name = parent.as_deref();
        }
        false
    }

    pub fn label(&mut self, h: N, text: &str) -> R<String> {
        let lv = if self.shown && !strip(text).is_empty() { self.level(h)? } else { 0 };
        if lv == 0 {
            return Ok(String::new());
        }
        if !(1..=64).contains(&lv) {
            bail!("odt: outline level");
        }
        let key = norm(text);
        let mut hit: Option<usize> = None;
        if let Some(own) = self.toc.get(&key) {
            for (i, no) in own.iter().enumerate() {
                let k = match no {
                    Some(x) => digits(x)?.len() as i64,
                    None => 0,
                };
                if k == 0 || k == 1 || k == lv {
                    hit = Some(i);
                    break;
                }
            }
        }
        let no;
        if let Some(i) = hit {
            no = self.toc.get_mut(&key).map(|v| v.remove(i)).flatten().unwrap_or_default();
            let parts = digits(&no)?;
            for (i, x) in parts.iter().enumerate() {
                self.count.insert(lv - parts.len() as i64 + 1 + i as i64, *x);
            }
        } else if lv <= self.depth || anc(h, "table-cell") {
            return Ok(String::new());
        } else {
            let own = self.own_list(h);
            for d in 1..lv {
                self.count.entry(d).or_insert(1);
            }
            let l = &self.levels[&lv];
            let (start, shown) = (l.start, l.shown);
            let v = self.count.get(&lv).copied().unwrap_or(start - 1) + 1;
            self.count.insert(lv, v);
            no = if own {
                String::new()
            } else {
                let mut parts = vec![];
                for d in 1.max(lv - shown + 1)..=lv {
                    if let Some(x) = self.levels.get(&d) {
                        parts.push(Styles::fmt_num(self.count[&d], &x.fmt)?);
                    }
                }
                let l = &self.levels[&lv];
                format!("{}{}{}", l.prefix, parts.join("."), l.suffix)
            };
        }
        self.count.retain(|k, _| *k <= lv);
        Ok(no)
    }
}

// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use crate::util::{is_space, R};
use crate::val::V;
use std::collections::HashSet;

#[derive(Default, Clone)]
pub struct Chrome {
    pub header: Vec<String>,
    pub footer: Vec<String>,
    seen_h: HashSet<String>,
    seen_f: HashSet<String>,
}
fn is_letter(c: char) -> bool {
    if c.is_ascii() {
        return c.is_ascii_alphabetic();
    }
    crate::pyuni::isalnum(c) && !crate::pyuni::re_digit(c)
}
fn ws_join(s: &str) -> String {
    s.split(is_space).filter(|x| !x.is_empty()).collect::<Vec<_>>().join(" ")
}
fn norm(s: &str) -> String {
    let j = ws_join(s);
    let mut out = String::new();
    let mut in_d = false;
    for c in j.chars() {
        let d = c.is_ascii_digit() || (!c.is_ascii() && crate::unitab::is_nd(c));
        if d {
            if !in_d {
                out.push('#');
            }
            in_d = true;
        } else {
            in_d = false;
            out.push(c);
        }
    }
    out.to_lowercase()
}
impl Chrome {
    pub fn add(&mut self, kind: &str, text: &str) {
        if kind != "header" && kind != "footer" {
            return;
        }
        for ln in text.split(|c: char| matches!(c, '\r' | '\n' | '\u{2028}' | '\u{2029}')).filter(|x| !x.is_empty()) {
            let ln = ws_join(ln);
            if ln.is_empty() || ln.chars().filter(|c| is_letter(*c)).count() < 2 {
                continue;
            }
            let k = norm(&ln);
            let (seen, d) = if kind == "header" { (&mut self.seen_h, &mut self.header) } else { (&mut self.seen_f, &mut self.footer) };
            if !seen.insert(k) {
                continue;
            }
            d.push(ln);
        }
    }
    pub fn from_blocks(&mut self, blocks: &V) {
        if let V::List(l) = blocks {
            for b in l.borrow().iter() {
                if matches!(b.get("t"), Some(V::Str(t)) if &*t == "p") {
                    if let Some(V::Str(r)) = b.get("role") {
                        if &*r == "header" || &*r == "footer" {
                            let t = match b.get("text") {
                                Some(V::Str(s)) => s.to_string(),
                                _ => String::new(),
                            };
                            let r = r.to_string();
                            self.add(&r, &t);
                        }
                    }
                }
            }
        }
    }
    pub fn from_kids(&mut self, kids: &V, n_pages: Option<i64>) -> R<()> {
        let mut occ: Vec<((String, String), (String, Vec<Option<i64>>))> = vec![];
        let mut maxp = 0i64;
        if let V::List(l) = kids {
            for k in l.borrow().iter() {
                if !matches!(k, V::Dict(_)) {
                    continue;
                }
                let pn = match k.get("page number") {
                    Some(V::Int(i)) => Some(i),
                    _ => None,
                };
                if let Some(i) = pn {
                    maxp = maxp.max(i);
                }
                let ty = match k.get("type") {
                    Some(V::Str(s)) if &*s == "header" || &*s == "footer" => s.to_string(),
                    _ => continue,
                };
                let content = match k.get("content") {
                    Some(V::Str(s)) => s.to_string(),
                    _ => String::new(),
                };
                for ln in content.split(|c: char| matches!(c, '\r' | '\n' | '\u{2028}' | '\u{2029}')).filter(|x| !x.is_empty()) {
                    let ln = ws_join(ln);
                    if ln.is_empty() || ln.chars().filter(|c| is_letter(*c)).count() < 2 {
                        continue;
                    }
                    let key = (ty.clone(), norm(&ln));
                    let pnv = match k.get("page number") {
                        Some(V::Int(i)) => Some(i),
                        _ => None,
                    };
                    match occ.iter_mut().find(|e| e.0 == key) {
                        Some(e) => {
                            if !e.1 .1.contains(&pnv) {
                                e.1 .1.push(pnv)
                            }
                        }
                        None => occ.push((key, (ln, vec![pnv]))),
                    }
                }
            }
        }
        let n = match n_pages {
            Some(x) if x != 0 => x,
            _ => {
                if maxp != 0 {
                    maxp
                } else {
                    1
                }
            }
        };
        for (key, (txt, pgs)) in occ {
            if n <= 1 || (pgs.len() >= 2 && pgs.len() as f64 >= 0.6 * n as f64) {
                self.add(&key.0, &txt);
            }
        }
        Ok(())
    }
    pub fn result(&self) -> (Option<Vec<String>>, Option<Vec<String>>) {
        (if self.header.is_empty() { None } else { Some(self.header.clone()) }, if self.footer.is_empty() { None } else { Some(self.footer.clone()) })
    }
}

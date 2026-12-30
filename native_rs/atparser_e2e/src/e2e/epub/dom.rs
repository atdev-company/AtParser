// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
pub type Id = u32;
pub const NIL: Id = u32::MAX;

#[derive(Clone, Debug, PartialEq)]
pub enum Kind {
    Elem,
    Comment,
}

#[derive(Clone, Debug)]
pub struct Node {
    pub kind: Kind,
    pub tag: String,
    pub attrs: Vec<(String, String)>,
    pub text: Option<String>,
    pub tail: Option<String>,
    pub parent: Id,
    pub first: Id,
    pub last: Id,
    pub prev: Id,
    pub next: Id,
}

#[derive(Clone, Default)]
pub struct Dom {
    pub n: Vec<Node>,
    pub root: Id,
}

impl Dom {
    pub fn new() -> Dom {
        Dom { n: Vec::new(), root: NIL }
    }
    pub fn alloc(&mut self, kind: Kind, tag: String) -> Id {
        self.n.push(Node { kind, tag, attrs: Vec::new(), text: None, tail: None, parent: NIL, first: NIL, last: NIL, prev: NIL, next: NIL });
        (self.n.len() - 1) as Id
    }
    pub fn is_elem(&self, i: Id) -> bool {
        self.n[i as usize].kind == Kind::Elem
    }
    pub fn tag(&self, i: Id) -> &str {
        &self.n[i as usize].tag
    }
    pub fn get(&self, i: Id, k: &str) -> Option<&str> {
        self.n[i as usize].attrs.iter().find(|a| a.0 == k).map(|a| a.1.as_str())
    }
    pub fn parent(&self, i: Id) -> Option<Id> {
        let p = self.n[i as usize].parent;
        if p == NIL { None } else { Some(p) }
    }
    pub fn append(&mut self, p: Id, c: Id) {
        let l = self.n[p as usize].last;
        self.n[c as usize].parent = p;
        self.n[c as usize].prev = l;
        self.n[c as usize].next = NIL;
        if l == NIL {
            self.n[p as usize].first = c;
        } else {
            self.n[l as usize].next = c;
        }
        self.n[p as usize].last = c;
    }
    pub fn add_text(&mut self, p: Id, s: &str) {
        let l = self.n[p as usize].last;
        let slot = if l == NIL { &mut self.n[p as usize].text } else { &mut self.n[l as usize].tail };
        match slot {
            Some(t) => t.push_str(s),
            None => *slot = Some(s.to_string()),
        }
    }
    pub fn children(&self, p: Id) -> Children<'_> {
        Children { d: self, c: self.n[p as usize].first }
    }
    pub fn next(&self, i: Id) -> Option<Id> {
        let x = self.n[i as usize].next;
        if x == NIL { None } else { Some(x) }
    }
    pub fn prev(&self, i: Id) -> Option<Id> {
        let x = self.n[i as usize].prev;
        if x == NIL { None } else { Some(x) }
    }
}

pub struct Children<'a> {
    d: &'a Dom,
    c: Id,
}
impl<'a> Iterator for Children<'a> {
    type Item = Id;
    fn next(&mut self) -> Option<Id> {
        if self.c == NIL {
            return None;
        }
        let r = self.c;
        self.c = self.d.n[r as usize].next;
        Some(r)
    }
}

pub fn dump(d: &Dom, i: Id, depth: usize, out: &mut String) {
    use std::fmt::Write;
    let n = &d.n[i as usize];
    let ind = " ".repeat(depth);
    match n.kind {
        Kind::Elem => {
            let _ = write!(out, "{}E {} [", ind, n.tag);
            for (k, a) in n.attrs.iter().enumerate() {
                if k > 0 {
                    out.push_str(", ");
                }
                let _ = write!(out, "({}, {})", pyrepr(&a.0), pyrepr(&a.1));
            }
            out.push_str("]\n");
            if let Some(t) = &n.text {
                if !t.is_empty() {
                    let _ = write!(out, "{} T {}\n", ind, pyrepr(t));
                }
            }
        }
        Kind::Comment => {
            let _ = write!(out, "{}C {}\n", ind, pyrepr(n.text.as_deref().unwrap_or("")));
        }
    }
    let mut c = n.first;
    while c != NIL {
        dump(d, c, depth + 1, out);
        if let Some(t) = &d.n[c as usize].tail {
            if !t.is_empty() {
                let _ = write!(out, "{} L {}\n", ind, pyrepr(t));
            }
        }
        c = d.n[c as usize].next;
    }
}

pub fn pyrepr(s: &str) -> String {
    let mut o = String::with_capacity(s.len() + 2);
    o.push('"');
    for c in s.chars() {
        match c {
            '"' => o.push_str("\\\""),
            '\\' => o.push_str("\\\\"),
            '\n' => o.push_str("\\n"),
            '\r' => o.push_str("\\r"),
            '\t' => o.push_str("\\t"),
            '\u{8}' => o.push_str("\\b"),
            '\u{c}' => o.push_str("\\f"),
            c if (c as u32) < 0x20 || (c as u32) > 0x7e => {
                let mut b = [0u16; 2];
                for u in c.encode_utf16(&mut b) {
                    o.push_str(&format!("\\u{:04x}", u));
                }
            }
            c => o.push(c),
        }
    }
    o.push('"');
    o
}

impl Dom {
    pub fn itertext_into(&self, el: Id, out: &mut String) {
        let n = &self.n[el as usize];
        if n.kind != Kind::Elem {
            return;
        }
        if let Some(t) = &n.text {
            out.push_str(t);
        }
        let mut c = n.first;
        while c != NIL {
            self.itertext_into(c, out);
            if let Some(t) = &self.n[c as usize].tail {
                out.push_str(t);
            }
            c = self.n[c as usize].next;
        }
    }
    pub fn itertext(&self, el: Id) -> String {
        let mut s = String::new();
        self.itertext_into(el, &mut s);
        s
    }
    pub fn itertext_parts<'a>(&'a self, el: Id, out: &mut Vec<&'a str>) {
        let n = &self.n[el as usize];
        if n.kind != Kind::Elem {
            return;
        }
        if let Some(t) = &n.text {
            if !t.is_empty() {
                out.push(t);
            }
        }
        let mut c = n.first;
        while c != NIL {
            self.itertext_parts(c, out);
            if let Some(t) = &self.n[c as usize].tail {
                if !t.is_empty() {
                    out.push(t);
                }
            }
            c = self.n[c as usize].next;
        }
    }
    pub fn descendants(&self, el: Id) -> Vec<Id> {
        let mut out = Vec::new();
        self.desc_rec(el, &mut out);
        out
    }
    fn desc_rec(&self, el: Id, out: &mut Vec<Id>) {
        let mut c = self.n[el as usize].first;
        while c != NIL {
            out.push(c);
            self.desc_rec(c, out);
            c = self.n[c as usize].next;
        }
    }
    pub fn iter_tags(&self, el: Id, tags: &[&str]) -> Vec<Id> {
        let mut out = Vec::new();
        self.iter_tags_rec(el, tags, &mut out);
        out
    }
    fn iter_tags_rec(&self, el: Id, tags: &[&str], out: &mut Vec<Id>) {
        let n = &self.n[el as usize];
        if n.kind == Kind::Elem && tags.iter().any(|t| *t == n.tag) {
            out.push(el);
        }
        let mut c = n.first;
        while c != NIL {
            self.iter_tags_rec(c, tags, out);
            c = self.n[c as usize].next;
        }
    }
    pub fn has_desc_tag(&self, el: Id, tags: &[&str]) -> bool {
        let mut c = self.n[el as usize].first;
        while c != NIL {
            let n = &self.n[c as usize];
            if n.kind == Kind::Elem && tags.iter().any(|t| *t == n.tag) {
                return true;
            }
            if self.has_desc_tag(c, tags) {
                return true;
            }
            c = n.next;
        }
        false
    }
    pub fn first_desc_tag(&self, el: Id, tag: &str) -> Option<Id> {
        let mut c = self.n[el as usize].first;
        while c != NIL {
            let n = &self.n[c as usize];
            if n.kind == Kind::Elem && n.tag == tag {
                return Some(c);
            }
            if let Some(x) = self.first_desc_tag(c, tag) {
                return Some(x);
            }
            c = n.next;
        }
        None
    }
    pub fn find_child(&self, el: Id, tag: &str) -> Option<Id> {
        let mut c = self.n[el as usize].first;
        while c != NIL {
            let n = &self.n[c as usize];
            if n.kind == Kind::Elem && n.tag == tag {
                return Some(c);
            }
            c = n.next;
        }
        None
    }
    pub fn elem_children(&self, el: Id) -> Vec<Id> {
        self.children(el).filter(|c| self.n[*c as usize].kind == Kind::Elem).collect()
    }
    pub fn ancestors(&self, el: Id) -> Ancestors<'_> {
        Ancestors { d: self, c: self.n[el as usize].parent }
    }
    pub fn is_ancestor(&self, a: Id, of: Id) -> bool {
        self.ancestors(of).any(|x| x == a)
    }
    pub fn set_attr(&mut self, el: Id, k: &str, v: &str) {
        let n = &mut self.n[el as usize];
        if let Some(a) = n.attrs.iter_mut().find(|a| a.0 == k) {
            a.1 = v.to_string();
        } else {
            n.attrs.push((k.to_string(), v.to_string()));
        }
    }
    pub fn drop_tree(&mut self, el: Id) {
        let (p, pr, nx) = {
            let n = &self.n[el as usize];
            (n.parent, n.prev, n.next)
        };
        if p == NIL {
            return;
        }
        let tail = self.n[el as usize].tail.take();
        if pr != NIL {
            self.n[pr as usize].next = nx;
        } else {
            self.n[p as usize].first = nx;
        }
        if nx != NIL {
            self.n[nx as usize].prev = pr;
        } else {
            self.n[p as usize].last = pr;
        }
        let e = &mut self.n[el as usize];
        e.parent = NIL;
        e.prev = NIL;
        e.next = NIL;
        if let Some(t) = tail {
            if !t.is_empty() {
                let slot = if pr != NIL { &mut self.n[pr as usize].tail } else { &mut self.n[p as usize].text };
                match slot {
                    Some(x) => x.push_str(&t),
                    None => *slot = Some(t),
                }
            }
        }
    }
    pub fn deep_copy(&mut self, el: Id) -> Id {
        let src = self.n[el as usize].clone();
        let id = self.alloc(src.kind.clone(), src.tag.clone());
        self.n[id as usize].attrs = src.attrs.clone();
        self.n[id as usize].text = src.text.clone();
        self.n[id as usize].tail = src.tail.clone();
        let mut c = src.first;
        while c != NIL {
            let cc = self.deep_copy(c);
            self.append(id, cc);
            c = self.n[c as usize].next;
        }
        id
    }
}
pub struct Ancestors<'a> {
    d: &'a Dom,
    c: Id,
}
impl<'a> Iterator for Ancestors<'a> {
    type Item = Id;
    fn next(&mut self) -> Option<Id> {
        if self.c == NIL {
            return None;
        }
        let r = self.c;
        self.c = self.d.n[r as usize].parent;
        Some(r)
    }
}

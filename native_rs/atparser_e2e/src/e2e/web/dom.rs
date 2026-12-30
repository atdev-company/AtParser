// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-FileCopyrightText: Copyright (C) 1998-2012 Daniel Veillard
// SPDX-FileCopyrightText: Copyright (c) 2004 Infrae
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0 AND MIT AND BSD-3-Clause
// Follows the behaviour and tables of libxml2 (MIT, (c) Daniel Veillard) and lxml (BSD-3-Clause, (c) Infrae). See THIRD_PARTY_NOTICES.
use super::tables::KNOWN;

pub const NONE: u32 = u32::MAX;
pub const COMMENT: u16 = u16::MAX;

#[derive(Clone, Default)]
pub struct DN {
    pub tag: u16,
    pub par: u32,
    pub first: u32,
    pub last: u32,
    pub next: u32,
    pub prev: u32,
    pub attrs: Vec<(String, String)>,
    pub text: String,
    pub tail: String,
}

#[derive(Default)]
pub struct Dom {
    pub n: Vec<DN>,
    pub extra: Vec<String>,
}

pub type Id = u32;

impl Dom {
    pub fn new() -> Dom {
        Dom { n: Vec::with_capacity(256), extra: vec![] }
    }
    pub fn tag_id(&mut self, name: &str) -> u16 {
        if let Some(i) = known_id(name) {
            return i;
        }
        for (i, e) in self.extra.iter().enumerate() {
            if e == name {
                return (KNOWN.len() + i) as u16;
            }
        }
        self.extra.push(name.to_string());
        (KNOWN.len() + self.extra.len() - 1) as u16
    }
    pub fn find_tag(&self, name: &str) -> Option<u16> {
        if let Some(i) = known_id(name) {
            return Some(i);
        }
        self.extra.iter().position(|e| e == name).map(|i| (KNOWN.len() + i) as u16)
    }
    pub fn new_el(&mut self, tag: u16, attrs: Vec<(String, String)>) -> Id {
        self.n.push(DN { tag, par: NONE, first: NONE, last: NONE, next: NONE, prev: NONE, attrs, text: String::new(), tail: String::new() });
        (self.n.len() - 1) as u32
    }
    pub fn new_comment(&mut self, text: String) -> Id {
        self.n.push(DN { tag: COMMENT, par: NONE, first: NONE, last: NONE, next: NONE, prev: NONE, attrs: vec![], text, tail: String::new() });
        (self.n.len() - 1) as u32
    }
    #[inline]
    pub fn is_el(&self, i: Id) -> bool {
        self.n[i as usize].tag != COMMENT
    }
    #[inline]
    pub fn tag(&self, i: Id) -> u16 {
        self.n[i as usize].tag
    }
    pub fn tag_str(&self, i: Id) -> &str {
        let t = self.n[i as usize].tag;
        if t == COMMENT {
            ""
        } else if (t as usize) < KNOWN.len() {
            KNOWN[t as usize]
        } else {
            &self.extra[t as usize - KNOWN.len()]
        }
    }
    #[inline]
    pub fn par(&self, i: Id) -> Option<Id> {
        let p = self.n[i as usize].par;
        if p == NONE {
            None
        } else {
            Some(p)
        }
    }
    #[inline]
    pub fn text(&self, i: Id) -> &str {
        &self.n[i as usize].text
    }
    #[inline]
    pub fn tail(&self, i: Id) -> &str {
        &self.n[i as usize].tail
    }
    pub fn attr(&self, i: Id, k: &str) -> Option<&str> {
        self.n[i as usize].attrs.iter().find(|a| a.0 == k).map(|a| a.1.as_str())
    }
    pub fn set_attr(&mut self, i: Id, k: &str, v: &str) {
        let a = &mut self.n[i as usize].attrs;
        if let Some(x) = a.iter_mut().find(|x| x.0 == k) {
            x.1 = v.to_string();
        } else {
            a.push((k.to_string(), v.to_string()));
        }
    }
    pub fn append(&mut self, p: Id, c: Id) {
        let last = self.n[p as usize].last;
        self.n[c as usize].par = p;
        self.n[c as usize].prev = last;
        self.n[c as usize].next = NONE;
        if last == NONE {
            self.n[p as usize].first = c;
        } else {
            self.n[last as usize].next = c;
        }
        self.n[p as usize].last = c;
    }
    pub fn unlink(&mut self, c: Id) {
        let (p, pr, nx) = (self.n[c as usize].par, self.n[c as usize].prev, self.n[c as usize].next);
        if p == NONE {
            return;
        }
        if pr == NONE {
            self.n[p as usize].first = nx;
        } else {
            self.n[pr as usize].next = nx;
        }
        if nx == NONE {
            self.n[p as usize].last = pr;
        } else {
            self.n[nx as usize].prev = pr;
        }
        let d = &mut self.n[c as usize];
        d.par = NONE;
        d.prev = NONE;
        d.next = NONE;
    }
    pub fn insert_after(&mut self, a: Id, c: Id) {
        let p = self.n[a as usize].par;
        let nx = self.n[a as usize].next;
        self.n[c as usize].par = p;
        self.n[c as usize].prev = a;
        self.n[c as usize].next = nx;
        self.n[a as usize].next = c;
        if nx == NONE {
            self.n[p as usize].last = c;
        } else {
            self.n[nx as usize].prev = c;
        }
    }
    pub fn remove(&mut self, c: Id) {
        self.unlink(c);
    }
    pub fn drop_tree(&mut self, c: Id) {
        let tail = std::mem::take(&mut self.n[c as usize].tail);
        let p = self.n[c as usize].par;
        let pr = self.n[c as usize].prev;
        if p == NONE {
            return;
        }
        if !tail.is_empty() {
            if pr == NONE {
                self.n[p as usize].text.push_str(&tail);
            } else {
                self.n[pr as usize].tail.push_str(&tail);
            }
        }
        self.unlink(c);
    }
    pub fn kids(&self, i: Id) -> Kids<'_> {
        Kids { d: self, c: self.n[i as usize].first }
    }
    pub fn n_kids(&self, i: Id) -> usize {
        self.kids(i).count()
    }
    pub fn el_kids(&self, i: Id) -> impl Iterator<Item = Id> + '_ {
        self.kids(i).filter(move |&c| self.is_el(c))
    }
    pub fn next_sib(&self, i: Id) -> Option<Id> {
        let x = self.n[i as usize].next;
        if x == NONE {
            None
        } else {
            Some(x)
        }
    }
    pub fn prev_sib(&self, i: Id) -> Option<Id> {
        let x = self.n[i as usize].prev;
        if x == NONE {
            None
        } else {
            Some(x)
        }
    }
    #[inline]
    pub fn next_pre(&self, cur: Id, root: Id) -> Option<Id> {
        let f = self.n[cur as usize].first;
        if f != NONE {
            return Some(f);
        }
        let mut c = cur;
        loop {
            if c == root {
                return None;
            }
            let nx = self.n[c as usize].next;
            if nx != NONE {
                return Some(nx);
            }
            let p = self.n[c as usize].par;
            if p == NONE {
                return None;
            }
            c = p;
        }
    }
    pub fn iter(&self, root: Id) -> Iter<'_> {
        Iter { d: self, root, cur: Some(root), skip_self: false }
    }
    pub fn desc(&self, root: Id) -> Iter<'_> {
        Iter { d: self, root, cur: self.next_pre(root, root), skip_self: true }
    }
    pub fn iter_tags<'a>(&'a self, root: Id, tags: &'a [u16]) -> impl Iterator<Item = Id> + 'a {
        self.iter(root).filter(move |&x| {
            let t = self.n[x as usize].tag;
            t != COMMENT && tags.contains(&t)
        })
    }
    pub fn iter_el(&self, root: Id) -> impl Iterator<Item = Id> + '_ {
        self.iter(root).filter(move |&x| self.n[x as usize].tag != COMMENT)
    }
    pub fn has_desc_tag(&self, root: Id, tags: &[u16]) -> bool {
        self.desc(root).any(|x| {
            let t = self.n[x as usize].tag;
            t != COMMENT && tags.contains(&t)
        })
    }
    pub fn find_desc(&self, root: Id, tag: u16) -> Option<Id> {
        self.desc(root).find(|&x| self.n[x as usize].tag == tag)
    }
    pub fn ancestors(&self, i: Id) -> Anc<'_> {
        Anc { d: self, c: self.n[i as usize].par }
    }
    pub fn itertext_into(&self, root: Id, out: &mut String) {
        out.push_str(&self.n[root as usize].text_if_el());
        let mut c = self.n[root as usize].first;
        while c != NONE {
            self.itertext_el(c, out);
            c = self.n[c as usize].next;
        }
    }
    fn itertext_el(&self, c: Id, out: &mut String) {
        let nd = &self.n[c as usize];
        if nd.tag != COMMENT {
            out.push_str(&nd.text);
            let mut k = nd.first;
            while k != NONE {
                self.itertext_el(k, out);
                k = self.n[k as usize].next;
            }
        }
        out.push_str(&nd.tail);
    }
    pub fn itertext(&self, root: Id) -> String {
        let mut s = String::new();
        self.itertext_into(root, &mut s);
        s
    }
    pub fn itertext_pieces<'a>(&'a self, root: Id, out: &mut Vec<&'a str>) {
        let nd = &self.n[root as usize];
        if nd.tag != COMMENT && !nd.text.is_empty() {
            out.push(&nd.text);
        }
        let mut c = nd.first;
        while c != NONE {
            self.pieces_el(c, out);
            c = self.n[c as usize].next;
        }
    }
    fn pieces_el<'a>(&'a self, c: Id, out: &mut Vec<&'a str>) {
        let nd = &self.n[c as usize];
        if nd.tag != COMMENT {
            if !nd.text.is_empty() {
                out.push(&nd.text);
            }
            let mut k = nd.first;
            while k != NONE {
                self.pieces_el(k, out);
                k = self.n[k as usize].next;
            }
        }
        if !nd.tail.is_empty() {
            out.push(&nd.tail);
        }
    }
    pub fn deepcopy(&mut self, src: Id) -> Id {
        let mut nd = self.n[src as usize].clone();
        let kids: Vec<Id> = self.kids(src).collect();
        nd.par = NONE;
        nd.first = NONE;
        nd.last = NONE;
        nd.next = NONE;
        nd.prev = NONE;
        self.n.push(nd);
        let id = (self.n.len() - 1) as u32;
        for k in kids {
            let kc = self.deepcopy(k);
            self.append(id, kc);
        }
        id
    }
    pub fn append_move(&mut self, p: Id, c: Id) {
        self.unlink(c);
        self.append(p, c);
    }
    pub fn depth_of(&self, i: Id) -> usize {
        self.ancestors(i).count()
    }
}

impl DN {
    fn text_if_el(&self) -> &str {
        if self.tag == COMMENT {
            ""
        } else {
            &self.text
        }
    }
}

pub struct Kids<'a> {
    d: &'a Dom,
    c: u32,
}
impl<'a> Iterator for Kids<'a> {
    type Item = Id;
    #[inline]
    fn next(&mut self) -> Option<Id> {
        if self.c == NONE {
            return None;
        }
        let r = self.c;
        self.c = self.d.n[r as usize].next;
        Some(r)
    }
}
pub struct Iter<'a> {
    d: &'a Dom,
    root: Id,
    cur: Option<Id>,
    skip_self: bool,
}
impl<'a> Iterator for Iter<'a> {
    type Item = Id;
    #[inline]
    fn next(&mut self) -> Option<Id> {
        let c = self.cur?;
        self.cur = self.d.next_pre(c, self.root);
        let _ = self.skip_self;
        Some(c)
    }
}
pub struct Anc<'a> {
    d: &'a Dom,
    c: u32,
}
impl<'a> Iterator for Anc<'a> {
    type Item = Id;
    #[inline]
    fn next(&mut self) -> Option<Id> {
        if self.c == NONE {
            return None;
        }
        let r = self.c;
        self.c = self.d.n[r as usize].par;
        Some(r)
    }
}

pub use super::tables::known_id;

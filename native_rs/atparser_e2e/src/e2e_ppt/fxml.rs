// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use crate::util::{Bail, R};
use std::cell::RefCell;

#[derive(Clone, Copy)]
struct Nd {
    parent: u32,
    first: u32,
    last: u32,
    next: u32,
    a: u32,
    b: u32,
    attr0: u32,
    nattr: u16,
    kind: u8,
}
const NONE: u32 = u32::MAX;
const EXTRA: u32 = u32::MAX;
const K_ELEM: u8 = 0;
const K_TEXT: u8 = 1;
#[derive(Clone, Copy)]
struct At {
    na: u32,
    nb: u32,
    va: u32,
    vb: u32,
    prefixed: bool,
    rel: u8,
}
pub struct Doc<'a> {
    src: &'a str,
    nodes: Vec<Nd>,
    attrs: Vec<At>,
    extra: RefCell<Vec<Box<str>>>,
    _own: Option<Box<str>>,
    rox: Option<roxmltree::Document<'a>>,
}

#[derive(Clone, Copy)]
pub struct N<'a> {
    d: &'a Doc<'a>,
    i: u32,
}
impl<'a> PartialEq for N<'a> {
    fn eq(&self, o: &N<'a>) -> bool {
        self.i == o.i
    }
}

impl<'a> Doc<'a> {
    pub fn root_element(&'a self) -> N<'a> {
        let mut c = self.nodes[0].first;
        while c != NONE {
            if self.nodes[c as usize].kind == K_ELEM {
                return N { d: self, i: c };
            }
            c = self.nodes[c as usize].next;
        }
        N { d: self, i: 0 }
    }
    fn s(&'a self, a: u32, b: u32) -> &'a str {
        if b == EXTRA {
            let e = self.extra.borrow();
            let p: &str = &e[a as usize];
            unsafe { &*(p as *const str) }
        } else {
            &self.src[a as usize..b as usize]
        }
    }
}

impl<'a> N<'a> {
    pub fn id(&self) -> u32 {
        self.i
    }
    fn nd(&self) -> &'a Nd {
        &self.d.nodes[self.i as usize]
    }
    pub fn is_element(&self) -> bool {
        self.nd().kind == K_ELEM
    }
    pub fn is_text(&self) -> bool {
        self.nd().kind == K_TEXT
    }
    pub fn name(&self) -> &'a str {
        let n = self.nd();
        if n.kind == K_ELEM {
            self.d.s(n.a, n.b)
        } else {
            ""
        }
    }
    pub fn text(&self) -> Option<&'a str> {
        let n = self.nd();
        if n.kind == K_TEXT {
            Some(self.d.s(n.a, n.b))
        } else if n.first != NONE && self.d.nodes[n.first as usize].kind == K_TEXT {
            let c = &self.d.nodes[n.first as usize];
            Some(self.d.s(c.a, c.b))
        } else {
            None
        }
    }
    pub fn parent(&self) -> Option<N<'a>> {
        let p = self.nd().parent;
        if p == NONE { None } else { Some(N { d: self.d, i: p }) }
    }
    pub fn prev_sibling_element(&self) -> Option<N<'a>> {
        let p = self.nd().parent;
        if p == NONE {
            return None;
        }
        let mut prev = None;
        for c in (N { d: self.d, i: p }).children() {
            if c.i == self.i {
                return prev;
            }
            if c.is_element() {
                prev = Some(c);
            }
        }
        None
    }
    pub fn first_child(&self) -> Option<N<'a>> {
        let c = self.nd().first;
        if c == NONE {
            None
        } else {
            Some(N { d: self.d, i: c })
        }
    }
    pub fn children(&self) -> Children<'a> {
        Children { d: self.d, c: self.nd().first }
    }
    pub fn descendants(&self) -> Descendants<'a> {
        let mut last = self.i;
        while self.d.nodes[last as usize].last != NONE {
            last = self.d.nodes[last as usize].last;
        }
        Descendants { d: self.d, ids: self.i..=last }
    }
    fn attr_slice(&self) -> &'a [At] {
        let n = self.nd();
        &self.d.attrs[n.attr0 as usize..n.attr0 as usize + n.nattr as usize]
    }
}
pub struct Children<'a> {
    d: &'a Doc<'a>,
    c: u32,
}
impl<'a> Iterator for Children<'a> {
    type Item = N<'a>;
    fn next(&mut self) -> Option<N<'a>> {
        if self.c == NONE {
            return None;
        }
        let r = N { d: self.d, i: self.c };
        self.c = self.d.nodes[self.c as usize].next;
        Some(r)
    }
}
pub struct Descendants<'a> {
    d: &'a Doc<'a>,
    ids: std::ops::RangeInclusive<u32>,
}
impl<'a> Iterator for Descendants<'a> {
    type Item = N<'a>;
    #[inline]
    fn next(&mut self) -> Option<N<'a>> {
        self.ids.next().map(|i| N { d: self.d, i })
    }
}

pub fn ln<'a>(n: N<'a>) -> &'a str {
    n.name()
}
pub fn child<'a>(n: Option<N<'a>>, name: &str) -> Option<N<'a>> {
    let n = n?;
    n.children().find(|c| c.is_element() && c.name() == name)
}
pub fn children<'a>(n: Option<N<'a>>, name: &str) -> Vec<N<'a>> {
    match n {
        None => vec![],
        Some(n) => n.children().filter(|c| c.is_element() && c.name() == name).collect(),
    }
}
pub fn elems<'a>(n: Option<N<'a>>) -> Vec<N<'a>> {
    match n {
        None => vec![],
        Some(n) => n.children().filter(|c| c.is_element()).collect(),
    }
}
pub fn attr<'a>(n: Option<N<'a>>, name: &str) -> Option<&'a str> {
    let n = n?;
    for a in n.attr_slice() {
        if n.d.s(a.na, a.nb) == name {
            return Some(n.d.s(a.va, a.vb));
        }
    }
    None
}
pub fn attr_or<'a>(n: Option<N<'a>>, name: &str, d: &'a str) -> &'a str {
    attr(n, name).unwrap_or(d)
}
pub fn plain_attr<'a>(n: N<'a>, name: &str) -> Option<&'a str> {
    for a in n.attr_slice() {
        if !a.prefixed && n.d.s(a.na, a.nb) == name {
            return Some(n.d.s(a.va, a.vb));
        }
    }
    None
}
pub fn desc<'a>(n: Option<N<'a>>, name: &str) -> Option<N<'a>> {
    let n = n?;
    n.descendants().find(|c| c.is_element() && c.name() == name)
}
pub fn iter_named<'a>(n: N<'a>, name: &str) -> Vec<N<'a>> {
    n.descendants().filter(|c| c.is_element() && c.name() == name).collect()
}
pub fn text<'a>(n: N<'a>) -> String {
    let mut s = String::new();
    for c in n.children() {
        if c.is_text() {
            s.push_str(c.text().unwrap_or(""));
        } else {
            break;
        }
    }
    s
}
pub fn same(a: N, b: N) -> bool {
    a.id() == b.id()
}

struct Unsup(#[allow(dead_code)] u32);
type PR<T> = Result<T, Unsup>;

fn is_name_start(c: u8) -> bool {
    c.is_ascii_alphabetic() || c == b'_'
}
static NAMECH: [bool; 256] = {
    let mut t = [false; 256];
    let mut i = 0;
    while i < 256 {
        let c = i as u8;
        t[i] = c.is_ascii_alphanumeric() || c == b'_' || c == b'-' || c == b'.';
        i += 1;
    }
    t
};
#[inline(always)]
fn is_name_char(c: u8) -> bool {
    NAMECH[c as usize]
}
fn is_ws(c: u8) -> bool {
    matches!(c, b' ' | b'\t' | b'\n')
}
fn decode_ent(s: &str) -> Option<String> {
    let b = s.as_bytes();
    let mut out = String::with_capacity(s.len());
    let mut i = 0;
    let mut last = 0;
    while let Some(o) = memchr::memchr(b'&', &b[i..]) {
        let p = i + o;
        out.push_str(&s[last..p]);
        let semi = memchr::memchr(b';', &b[p..])? + p;
        let ent = &s[p + 1..semi];
        match ent {
            "lt" => out.push('<'),
            "gt" => out.push('>'),
            "amp" => out.push('&'),
            "apos" => out.push('\''),
            "quot" => out.push('"'),
            _ => {
                let eb = ent.as_bytes();
                if eb.first() != Some(&b'#') || eb.len() < 2 {
                    return None;
                }
                let v = if eb[1] == b'x' {
                    if eb.len() < 3 || !eb[2..].iter().all(|c| c.is_ascii_hexdigit()) || eb.len() > 10 {
                        return None;
                    }
                    u32::from_str_radix(&ent[2..], 16).ok()?
                } else {
                    if !eb[1..].iter().all(|c| c.is_ascii_digit()) || eb.len() > 9 {
                        return None;
                    }
                    ent[1..].parse::<u32>().ok()?
                };
                let ch = char::from_u32(v)?;
                if !(ch == '\t' || ch == '\n' || ch == '\r' || ('\u{20}'..='\u{d7ff}').contains(&ch) || ('\u{e000}'..='\u{fffd}').contains(&ch) || ch >= '\u{10000}') {
                    return None;
                }
                if ch == '\r' {
                    return None;
                }
                out.push(ch);
            }
        }
        i = semi + 1;
        last = i;
    }
    out.push_str(&s[last..]);
    Some(out)
}

struct P<'a> {
    src: &'a str,
    b: &'a [u8],
    nodes: Vec<Nd>,
    attrs: Vec<At>,
    extra: Vec<Box<str>>,
    decl: Vec<(u32, u32)>,
    decl_uri: Vec<(u32, u32)>,
    last_ok: (u32, u32),
}

impl<'a> P<'a> {
    fn push_extra(&mut self, s: String) -> u32 {
        self.extra.push(s.into_boxed_str());
        (self.extra.len() - 1) as u32
    }
    fn rel_of(&self, ps: u32, pe: u32) -> u8 {
        let pr = &self.b[ps as usize..pe as usize];
        if pr == b"xml" {
            return 0;
        }
        for k in (0..self.decl.len()).rev() {
            let (s, e) = self.decl[k];
            if &self.b[s as usize..e as usize] == pr {
                let (us, ue) = self.decl_uri[k];
                let u = &self.src[us as usize..ue as usize];
                return if u == R_NS { 1 } else if u.contains("relationships") { 2 } else { 0 };
            }
        }
        0
    }
    fn prefix_ok(&mut self, ps: u32, pe: u32) -> bool {
        let p = &self.b[ps as usize..pe as usize];
        if p == b"xml" {
            return true;
        }
        let (ls, le) = self.last_ok;
        if le > ls && &self.b[ls as usize..le as usize] == p {
            return true;
        }
        for &(s, e) in &self.decl {
            if &self.b[s as usize..e as usize] == p {
                self.last_ok = (s, e);
                return true;
            }
        }
        false
    }
    fn qname(&self, i: usize) -> PR<((u32, u32), (u32, u32), usize)> {
        let b = self.b;
        let n = b.len();
        if i >= n || !is_name_start(b[i]) {
            return Err(Unsup(line!()));
        }
        let s = i;
        let mut j = i + 1;
        let mut colon = None;
        while j < n {
            let c = b[j];
            if is_name_char(c) {
                j += 1;
            } else if c == b':' && colon.is_none() {
                colon = Some(j);
                j += 1;
                if j >= n || !is_name_start(b[j]) {
                    return Err(Unsup(line!()));
                }
                j += 1;
            } else {
                break;
            }
        }
        match colon {
            Some(c) => Ok(((s as u32, c as u32), ((c + 1) as u32, j as u32), j)),
            None => Ok(((0, 0), (s as u32, j as u32), j)),
        }
    }
}

fn parse_fast<'a>(src: &'a str) -> PR<Doc<'a>> {
    let b = src.as_bytes();
    let n = b.len();
    if n > (u32::MAX / 2) as usize {
        return Err(Unsup(line!()));
    }
    let (body0, body1) = {
        let mut i0 = 0usize;
        if b.starts_with(b"<?xml") {
            i0 = memchr::memmem::find(b, b"?>").ok_or(Unsup(line!()))? + 2;
        }
        let s0 = match b[i0..].iter().position(|&c| c == b'<') {
            Some(o) => i0 + o,
            None => return Err(Unsup(line!())),
        };
        let e1 = match b.iter().rposition(|&c| c == b'>') {
            Some(o) if o > s0 => o + 1,
            _ => return Err(Unsup(line!())),
        };
        (s0, e1)
    };
    let body = &b[body0..body1];
    if body.iter().fold(0u8, |a, &c| a | ((c < 0x20 && c != b'\n' && c != b'\t') as u8)) != 0 {
        return Err(Unsup(line!()));
    }
    if memchr::memmem::find(body, b"\xEF\xBF\xBE").is_some() || memchr::memmem::find(body, b"\xEF\xBF\xBF").is_some() || memchr::memmem::find(body, b"]]>").is_some() {
        return Err(Unsup(line!()));
    }
    let n_lt = memchr::memchr_iter(b'<', body).count();
    let n_eq = memchr::memchr_iter(b'=', body).count();
    let mut p = P { src, b, nodes: Vec::with_capacity(2 * n_lt + 2), attrs: Vec::with_capacity(n_eq + 1), extra: vec![], decl: vec![], decl_uri: vec![], last_ok: (0, 0) };
    p.nodes.push(Nd { parent: NONE, first: NONE, last: NONE, next: NONE, a: 0, b: 0, attr0: 0, nattr: 0, kind: K_ELEM });
    let mut i = 0usize;
    if b.starts_with(b"<?xml") {
        let e = memchr::memmem::find(b, b"?>").ok_or(Unsup(line!()))?;
        i = e + 2;
    }
    let mut cur: u32 = 0;
    let mut stack: Vec<(u32, u32, u32, u32)> = Vec::with_capacity(32);
    let mut seen_root = false;
    while i < n {
        let lt = if b[i] == b'<' { i } else {
            memchr::memchr(b'<', &b[i..]).map_or(n, |offset| i + offset)
        };
        if lt > i {
            if stack.is_empty() {
                if !b[i..lt].iter().all(|&c| is_ws(c) || c == b'\r') {
                    return Err(Unsup(line!()));
                }
            } else {
                let t = &src[i..lt];
                let (a, bb) = if memchr::memchr(b'&', t.as_bytes()).is_some() {
                    let d = decode_ent(t).ok_or(Unsup(line!()))?;
                    (p.push_extra(d), EXTRA)
                } else {
                    (i as u32, lt as u32)
                };
                let id = p.nodes.len() as u32;
                p.nodes.push(Nd { parent: cur, first: NONE, last: NONE, next: NONE, a, b: bb, attr0: 0, nattr: 0, kind: K_TEXT });
                link(&mut p.nodes, cur, id);
            }
        }
        if lt >= n {
            break;
        }
        match b.get(lt + 1) {
            Some(b'/') => {
                let (q0, q1) = match stack.last() {
                    Some(&(_, s, e, _)) => (s as usize, e as usize),
                    None => return Err(Unsup(line!())),
                };
                let name = &b[q0..q1];
                let st = lt + 2;
                if b.len() < st + name.len() + 1 || &b[st..st + name.len()] != name {
                    return Err(Unsup(line!()));
                }
                let mut j = st + name.len();
                while j < n && is_ws(b[j]) {
                    j += 1;
                }
                if j >= n || b[j] != b'>' {
                    return Err(Unsup(line!()));
                }
                if let Some((_, _, _, dl)) = stack.pop() {
                    if (dl as usize) < p.decl.len() {
                        p.decl.truncate(dl as usize);
                        p.decl_uri.truncate(dl as usize);
                        p.last_ok = (0, 0);
                    }
                }
                cur = p.nodes[cur as usize].parent;
                i = j + 1;
            }
            Some(b'!') | Some(b'?') | None => return Err(Unsup(line!())),
            _ => {
                if stack.is_empty() && seen_root {
                    return Err(Unsup(line!()));
                }
                let (pre, loc, mut j) = p.qname(lt + 1)?;
                let q_start = lt + 1;
                let q_end = j;
                let eid = p.nodes.len() as u32;
                let attr0 = p.attrs.len() as u32;
                let mut nattr = 0u16;
                let is_root = stack.is_empty();
                let decl_before = p.decl.len() as u32;
                let mut self_close = false;
                loop {
                    let ws0 = j;
                    while j < n && is_ws(b[j]) {
                        j += 1;
                    }
                    if j >= n {
                        return Err(Unsup(line!()));
                    }
                    match b[j] {
                        b'>' => {
                            j += 1;
                            break;
                        }
                        b'/' => {
                            if j + 1 < n && b[j + 1] == b'>' {
                                self_close = true;
                                j += 2;
                                break;
                            }
                            return Err(Unsup(line!()));
                        }
                        _ => {
                            if j == ws0 {
                                return Err(Unsup(line!()));
                            }
                            let (apre, aloc, k) = p.qname(j)?;
                            j = k;
                            while j < n && is_ws(b[j]) {
                                j += 1;
                            }
                            if j >= n || b[j] != b'=' {
                                return Err(Unsup(line!()));
                            }
                            j += 1;
                            while j < n && is_ws(b[j]) {
                                j += 1;
                            }
                            if j >= n || (b[j] != b'"' && b[j] != b'\'') {
                                return Err(Unsup(line!()));
                            }
                            let q = b[j];
                            let vs = j + 1;
                            let ve = vs + memchr::memchr(q, &b[vs..]).ok_or(Unsup(line!()))?;
                            let vb = &b[vs..ve];
                            if memchr::memchr3(b'<', b'\t', b'\n', vb).is_some() {
                                return Err(Unsup(line!()));
                            }
                            j = ve + 1;
                            let has_pre = apre.1 > apre.0;
                            let aname = &b[(if has_pre { apre.0 } else { aloc.0 }) as usize..aloc.1 as usize];
                            if aname == b"xmlns" {
                                continue;
                            }
                            if has_pre && &b[apre.0 as usize..apre.1 as usize] == b"xmlns" {
                                if vb.is_empty() {
                                    return Err(Unsup(line!()));
                                }
                                if memchr::memchr(b'&', vb).is_some() {
                                    return Err(Unsup(line!()));
                                }
                                p.decl.push((aloc.0, aloc.1));
                                p.decl_uri.push((vs as u32, ve as u32));
                                p.last_ok = (0, 0);
                                continue;
                            }
                            if has_pre && !p.prefix_ok(apre.0, apre.1) {
                                return Err(Unsup(line!()));
                            }
                            for k in attr0 as usize..p.attrs.len() {
                                let o = p.attrs[k];
                                if b[o.na as usize..o.nb as usize] == b[aloc.0 as usize..aloc.1 as usize] {
                                    return Err(Unsup(line!()));
                                }
                            }
                            let val = &src[vs..ve];
                            let (va, vbb) = if memchr::memchr(b'&', val.as_bytes()).is_some() {
                                let d = decode_ent(val).ok_or(Unsup(line!()))?;
                                (p.push_extra(d), EXTRA)
                            } else {
                                (vs as u32, ve as u32)
                            };
                            let rel = if has_pre { p.rel_of(apre.0, apre.1) } else { 0 };
                            p.attrs.push(At { na: aloc.0, nb: aloc.1, va, vb: vbb, prefixed: has_pre, rel });
                            nattr += 1;
                            if nattr > 4000 {
                                return Err(Unsup(line!()));
                            }
                        }
                    }
                }
                if pre.1 > pre.0 && !p.prefix_ok(pre.0, pre.1) {
                    return Err(Unsup(line!()));
                }
                p.nodes.push(Nd { parent: cur, first: NONE, last: NONE, next: NONE, a: loc.0, b: loc.1, attr0, nattr, kind: K_ELEM });
                link(&mut p.nodes, cur, eid);
                seen_root = true;
                if self_close {
                    if (decl_before as usize) < p.decl.len() {
                        p.decl.truncate(decl_before as usize);
                        p.decl_uri.truncate(decl_before as usize);
                        p.last_ok = (0, 0);
                    }
                } else {
                    cur = eid;
                    stack.push((eid, q_start as u32, q_end as u32, decl_before));
                    if stack.len() > 200 {
                        return Err(Unsup(line!()));
                    }
                }
                i = j;
            }
        }
    }
    if !stack.is_empty() || !seen_root {
        return Err(Unsup(line!()));
    }
    Ok(Doc { src, nodes: p.nodes, attrs: p.attrs, extra: RefCell::new(p.extra), _own: None, rox: None })
}
fn link(nodes: &mut Vec<Nd>, parent: u32, id: u32) {
    let l = nodes[parent as usize].last;
    if l == NONE {
        nodes[parent as usize].first = id;
    } else {
        nodes[l as usize].next = id;
    }
    nodes[parent as usize].last = id;
}

fn from_rox<'a>(rd: &roxmltree::Document<'_>) -> Doc<'a> {
    let mut own = String::new();
    let mut nodes: Vec<Nd> = vec![Nd { parent: NONE, first: NONE, last: NONE, next: NONE, a: 0, b: 0, attr0: 0, nattr: 0, kind: K_ELEM }];
    let mut attrs: Vec<At> = vec![];
    fn put(own: &mut String, s: &str) -> (u32, u32) {
        let a = own.len() as u32;
        own.push_str(s);
        (a, own.len() as u32)
    }
    let root = rd.root_element();
    let mut stack: Vec<(roxmltree::Node<'_, '_>, u32)> = vec![(root, 0)];
    let mut its: Vec<(roxmltree::Children<'_, '_>, u32)> = vec![];
    {
        let id = add_rox(&mut nodes, &mut attrs, &mut own, root, 0, &put);
        its.push((root.children(), id));
        stack.clear();
    }
    while let Some((it, pid)) = its.last_mut() {
        let pid = *pid;
        match it.next() {
            None => {
                its.pop();
            }
            Some(c) => {
                if c.is_element() {
                    let id = add_rox(&mut nodes, &mut attrs, &mut own, c, pid, &put);
                    its.push((c.children(), id));
                } else if c.is_text() {
                    let (a, bb) = put(&mut own, c.text().unwrap_or(""));
                    let id = nodes.len() as u32;
                    nodes.push(Nd { parent: pid, first: NONE, last: NONE, next: NONE, a, b: bb, attr0: 0, nattr: 0, kind: K_TEXT });
                    link(&mut nodes, pid, id);
                }
            }
        }
    }
    let own: Box<str> = own.into_boxed_str();
    let src: &'a str = unsafe { &*(own.as_ref() as *const str) };
    Doc { src, nodes, attrs, extra: RefCell::new(vec![]), _own: Some(own), rox: None }
}
fn add_rox(nodes: &mut Vec<Nd>, attrs: &mut Vec<At>, own: &mut String, e: roxmltree::Node<'_, '_>, pid: u32, put: &dyn Fn(&mut String, &str) -> (u32, u32)) -> u32 {
    let (a, b) = put(own, e.tag_name().name());
    let attr0 = attrs.len() as u32;
    let mut na = 0u16;
    for at in e.attributes() {
        let (x, y) = put(own, at.name());
        let (v, w) = put(own, at.value());
        attrs.push(At { na: x, nb: y, va: v, vb: w, prefixed: at.namespace().is_some(), rel: match at.namespace() { Some(u) if u == R_NS => 1, Some(u) if u.contains("relationships") => 2, _ => 0 } });
        na += 1;
    }
    let id = nodes.len() as u32;
    nodes.push(Nd { parent: pid, first: NONE, last: NONE, next: NONE, a, b, attr0, nattr: na, kind: K_ELEM });
    link(nodes, pid, id);
    id
}

pub fn parse<'a>(text: &'a str) -> R<Doc<'a>> {
    let omml = memchr::memmem::find(text.as_bytes(), b"oMath").is_some();
    if !omml {
        if let Ok(d) = parse_fast(text) {
            return Ok(d);
        }
    }
    let rd = crate::xmlt::parse(text)?;
    let mut d = from_rox(&rd);
    if omml {
        d.rox = Some(rd);
    }
    Ok(d)
}
pub fn parse_fast_only<'a>(text: &'a str) -> Option<Doc<'a>> {
    parse_fast(text).ok()
}
#[allow(dead_code)]
fn _u(_: Bail) {}

pub fn why(text: &str) -> u32 {
    match parse_fast(text) {
        Ok(_) => 0,
        Err(Unsup(l)) => l,
    }
}
impl<'a> N<'a> {
    pub fn attrs_dbg(&self) -> Vec<(&'a str, bool, &'a str)> {
        self.attr_slice().iter().map(|a| (self.d.s(a.na, a.nb), a.prefixed, self.d.s(a.va, a.vb))).collect()
    }
}

pub const R_NS: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships";
pub fn rid<'a>(n: Option<N<'a>>, name: &str) -> Option<&'a str> {
    let n = n?;
    for a in n.attr_slice() {
        if a.rel == 1 && n.d.s(a.na, a.nb) == name {
            return Some(n.d.s(a.va, a.vb));
        }
    }
    for a in n.attr_slice() {
        if a.rel != 0 && n.d.s(a.na, a.nb) == name {
            return Some(n.d.s(a.va, a.vb));
        }
    }
    None
}
impl<'a> N<'a> {
    pub fn rox_node(&self) -> Option<roxmltree::Node<'a, 'a>> {
        let rd = self.d.rox.as_ref()?;
        let r = rd.descendants().nth(self.i as usize)?;
        if r.is_element() && self.is_element() && r.tag_name().name() == self.name() { Some(r) } else { None }
    }
}

pub fn run_text<'a>(run: N<'a>) -> std::borrow::Cow<'a, str> {
    use std::borrow::Cow;
    let mut text = Cow::Borrowed("");
    for child in run.children().filter(|c| c.is_element() && c.name() == "t") {
        for piece in child.children().map_while(|node| node.text()) {
            if text.is_empty() {
                text = Cow::Borrowed(piece);
            } else {
                text.to_mut().push_str(piece);
            }
        }
    }
    text
}

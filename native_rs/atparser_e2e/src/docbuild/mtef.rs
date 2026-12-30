// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use super::*;

pub enum Node {
    Line(Vec<Node>),
    Char { tf: u8, ch: u16, emb: Vec<Node> },
    Tmpl { sel: u8, var: u32, ch: Vec<Node> },
    Pile(Vec<Node>),
    Matrix { r: usize, c: usize, ch: Vec<Node> },
    Embell,
}

struct P<'a> {
    b: &'a [u8],
    i: usize,
}
impl<'a> P<'a> {
    fn skip3(&mut self) -> R<()> {
        let old = self.i;
        let n = self.u8()? as usize;
        self.i = old + 3 * n;
        Ok(())
    }
    fn u8(&mut self) -> R<u8> {
        match self.b.get(self.i) {
            Some(&v) => {
                self.i += 1;
                Ok(v)
            }
            None => Err(er(Er::U, file!(), line!())),
        }
    }
    fn u16(&mut self) -> R<u16> {
        if self.i + 2 > self.b.len() {
            return Err(er(Er::U, file!(), line!()));
        }
        let v = u16::from_le_bytes([self.b[self.i], self.b[self.i + 1]]);
        self.i += 2;
        Ok(v)
    }
}

fn records(p: &mut P, depth: usize) -> R<Vec<Node>> {
    if depth > 40 {
        return Err(er(Er::U, file!(), line!()));
    }
    let mut out = Vec::new();
    loop {
        let t = p.u8()?;
        let (typ, opt) = (t & 15, t >> 4);
        match typ {
            0 => return Ok(out),
            1 => {
                if opt & 8 != 0 {
                    p.i += 2;
                }
                if opt & 4 != 0 {
                    p.i += 2;
                }
                if opt & 2 != 0 {
                    p.skip3()?;
                }
                let mut node = Vec::new();
                if opt & 1 == 0 {
                    node = records(p, depth + 1)?;
                }
                out.push(Node::Line(node));
            }
            2 => {
                if opt & 8 != 0 {
                    p.i += 2;
                }
                let tf = p.u8()?;
                let ch = p.u16()?;
                let emb = if opt & 4 != 0 { records(p, depth + 1)? } else { Vec::new() };
                out.push(Node::Char { tf, ch, emb });
            }
            3 => {
                if opt & 8 != 0 {
                    p.i += 2;
                }
                let sel = p.u8()?;
                let mut var = p.u8()? as u32;
                if var & 0x80 != 0 {
                    var = ((var & 0x7F) << 8) | p.u8()? as u32;
                }
                p.u8()?;
                let ch = records(p, depth + 1)?;
                out.push(Node::Tmpl { sel, var, ch });
            }
            4 => {
                if opt & 8 != 0 {
                    p.i += 2;
                }
                p.u8()?;
                p.u8()?;
                if opt & 2 != 0 {
                    p.skip3()?;
                }
                out.push(Node::Pile(records(p, depth + 1)?));
            }
            5 => {
                if opt & 8 != 0 {
                    p.i += 2;
                }
                p.u8()?;
                p.u8()?;
                p.u8()?;
                let r = p.u8()? as usize;
                let c = p.u8()? as usize;
                p.i += (r + 1 + 3) / 4 + (c + 1 + 3) / 4;
                out.push(Node::Matrix { r, c, ch: records(p, depth + 1)? });
            }
            6 => {
                if opt & 8 != 0 {
                    p.i += 2;
                }
                p.u8()?;
                out.push(Node::Embell);
            }
            7 => {
                p.skip3()?;
            }
            8 => p.i += 2,
            9 => {
                let b = p.u8()?;
                p.i += if b == 101 || b == 100 { 2 } else { 1 };
            }
            10..=14 => {}
            15 => {
                p.u8()?;
            }
            17 => {
                p.u8()?;
                while p.u8()? != 0 {}
            }
            19 => while p.u8()? != 0 {},
            _ => return Err(er(Er::U, file!(), line!())),
        }
    }
}

fn parse(stream: &[u8]) -> R<Vec<Node>> {
    if stream.len() < 40 {
        return Err(er(Er::U, file!(), line!()));
    }
    let hdr = u16le(stream, 0)? as usize;
    if hdr != 28 || stream[hdr] != 3 {
        return Err(er(Er::U, file!(), line!()));
    }
    let mut p = P { b: stream, i: hdr + 5 };
    records(&mut p, 0)
}

fn t_run(s: &str) -> String {
    let mut o = String::from("<m:r><m:t xml:space=\"preserve\">");
    for c in s.chars() {
        match c {
            '&' => o.push_str("&amp;"),
            '<' => o.push_str("&lt;"),
            '>' => o.push_str("&gt;"),
            _ => o.push(c),
        }
    }
    o.push_str("</m:t></m:r>");
    o
}
fn esc(s: &str) -> String {
    let mut o = String::new();
    for c in s.chars() {
        match c {
            '&' => o.push_str("&amp;"),
            '<' => o.push_str("&lt;"),
            '>' => o.push_str("&gt;"),
            _ => o.push(c),
        }
    }
    o
}

#[derive(Clone)]
enum Atom {
    C(char, u8),
    X(String),
}

fn slots(ch: &[Node]) -> Vec<&Vec<Node>> {
    ch.iter().filter_map(|c| if let Node::Line(l) = c { Some(l) } else { None }).collect()
}

fn seq(items: &[Node]) -> R<String> {
    let mut atoms: Vec<Atom> = Vec::new();
    for n in items {
        match n {
            Node::Char { tf, ch, emb } => {
                if !emb.is_empty() {
                    return Err(er(Er::U, file!(), line!()));
                }
                let ch = *ch as u32;
                if ch < 0x20 || (0xD800..0xE000).contains(&ch) || matches!(ch, 0xA0 | 0x2002 | 0x2003 | 0x2009 | 0x200A) {
                    continue;
                }
                atoms.push(Atom::C(char::from_u32(ch).unwrap(), *tf));
            }
            Node::Tmpl { sel, var, ch } => template(*sel, *var, ch, &mut atoms)?,
            Node::Pile(ch) => {
                let mut rows = String::new();
                for x in ch {
                    if let Node::Line(l) = x {
                        rows.push_str("<m:e>");
                        rows.push_str(&seq(l)?);
                        rows.push_str("</m:e>");
                    }
                }
                atoms.push(Atom::X(format!("<m:eqArr>{}</m:eqArr>", rows)));
            }
            Node::Matrix { r, c, ch } => {
                let mut cells = Vec::new();
                for x in ch {
                    if let Node::Line(l) = x {
                        cells.push(seq(l)?);
                    }
                }
                if cells.len() != r * c {
                    return Err(er(Er::U, file!(), line!()));
                }
                let mut rows = String::new();
                for i in 0..*r {
                    rows.push_str("<m:mr>");
                    for j in 0..*c {
                        rows.push_str("<m:e>");
                        rows.push_str(&cells[i * c + j]);
                        rows.push_str("</m:e>");
                    }
                    rows.push_str("</m:mr>");
                }
                atoms.push(Atom::X(format!("<m:m>{}</m:m>", rows)));
            }
            Node::Line(l) => {
                let s = seq(l)?;
                atoms.push(Atom::X(s));
            }
            Node::Embell => {}
        }
    }
    Ok(emit(&atoms))
}

fn is_in(a: Option<&Atom>, group: &str) -> bool {
    matches!(a, Some(Atom::C(c, _)) if group.contains(*c))
}
fn drop_cmd(a: Option<&Atom>) -> bool {
    match a {
        Some(Atom::C(c, _)) => {
            let s = c.to_string();
            let u = super::omml_tab::UNI.iter().find(|(k, _)| *k == s).map(|(_, v)| *v).unwrap_or("");
            u.starts_with('\\') && !crate::xtab::isalpha(*c) && *c != '\u{2212}'
        }
        _ => false,
    }
}
fn spaces(atoms: &[Atom]) -> Vec<Atom> {
    let mut out: Vec<Atom> = Vec::new();
    let n = atoms.len();
    for (i, a) in atoms.iter().enumerate() {
        if let Atom::C(' ', _) = a {
            let prev = out.last();
            let mut nxt: Option<&Atom> = None;
            for k in i + 1..n {
                if !matches!(atoms[k], Atom::C(' ', _)) {
                    nxt = Some(&atoms[k]);
                    break;
                }
            }
            if matches!(prev, Some(Atom::C(' ', _))) {
                continue;
            }
            let drop = is_in(prev, "|") || is_in(nxt, "|!") || drop_cmd(prev) || drop_cmd(nxt);
            let keep = is_in(prev, "=+\u{2212}-") || is_in(nxt, "=+\u{2212}-");
            if drop || !keep {
                continue;
            }
        }
        out.push(a.clone());
    }
    out
}
fn is_alpha(c: char) -> bool {
    crate::xtab::isalpha(c)
}
fn is_digit(c: char) -> bool {
    c.is_ascii_digit() || crate::unitab::is_digit_char(c)
}
fn emit(atoms: &[Atom]) -> String {
    let atoms = spaces(atoms);
    let mut out = String::new();
    let mut i = 0;
    let n = atoms.len();
    while i < n {
        match &atoms[i] {
            Atom::X(x) => {
                out.push_str(x);
                i += 1;
            }
            Atom::C(c, tf) => {
                let mut j = i + 1;
                if is_alpha(*c) {
                    while j < n && matches!(&atoms[j], Atom::C(d, t2) if is_alpha(*d) && t2 == tf) {
                        j += 1;
                    }
                } else if is_digit(*c) {
                    while j < n && matches!(&atoms[j], Atom::C(d, _) if is_digit(*d)) {
                        j += 1;
                    }
                }
                let s: String = atoms[i..j].iter().map(|a| if let Atom::C(d, _) = a { *d } else { ' ' }).collect();
                out.push_str(&t_run(&s));
                i = j;
            }
        }
    }
    out
}
fn script_base(atoms: &mut Vec<Atom>) -> R<String> {
    if atoms.is_empty() {
        return Ok(String::new());
    }
    let last = atoms.last().unwrap().clone();
    if let Atom::C(')', _) = last {
        let mut depth = 0i32;
        for k in (0..atoms.len()).rev() {
            match &atoms[k] {
                Atom::C(')', _) => depth += 1,
                Atom::C('(', _) => {
                    depth -= 1;
                    if depth == 0 {
                        let grp: Vec<Atom> = atoms.split_off(k);
                        return Ok(emit(&grp));
                    }
                }
                _ => {}
            }
        }
        return Err(er(Er::U, file!(), line!()));
    }
    if let Atom::X(x) = last {
        atoms.pop();
        return Ok(x);
    }
    let (lc, lt) = match last {
        Atom::C(c, t) => (c, t),
        _ => unreachable!(),
    };
    let mut k = atoms.len();
    if is_alpha(lc) {
        while k > 0 && matches!(&atoms[k - 1], Atom::C(d, t2) if is_alpha(*d) && *t2 == lt) {
            k -= 1;
        }
    } else if is_digit(lc) {
        while k > 0 && matches!(&atoms[k - 1], Atom::C(d, _) if is_digit(*d)) {
            k -= 1;
        }
    } else {
        k -= 1;
    }
    let run: String = atoms[k..].iter().map(|a| if let Atom::C(d, _) = a { *d } else { ' ' }).collect();
    atoms.truncate(k);
    Ok(t_run(&run))
}

fn op_of(ch: u16) -> Option<&'static str> {
    Some(match ch {
        0x2211 => "∑",
        0x220F => "∏",
        0x222B => "∫",
        0x222E => "∮",
        0x222C => "∬",
        0x222D => "∭",
        _ => return None,
    })
}

fn template(sel: u8, var: u32, ch: &[Node], atoms: &mut Vec<Atom>) -> R<()> {
    let sl_ = slots(ch);
    let chars: Vec<(u8, u16)> = ch.iter().filter_map(|c| if let Node::Char { tf, ch, .. } = c { Some((*tf, *ch)) } else { None }).collect();
    let s = |i: usize| -> R<String> {
        if i < sl_.len() {
            seq(sl_[i])
        } else {
            Ok(String::new())
        }
    };
    if sel == 14 {
        atoms.push(Atom::X(format!("<m:f><m:num>{}</m:num><m:den>{}</m:den></m:f>", s(0)?, s(1)?)));
    } else if sel == 15 {
        let (sub, sup) = (s(0)?, s(1)?);
        let base = script_base(atoms)?;
        if !sub.is_empty() && !sup.is_empty() {
            atoms.push(Atom::X(format!("<m:sSubSup><m:e>{}</m:e><m:sub>{}</m:sub><m:sup>{}</m:sup></m:sSubSup>", base, sub, sup)));
        } else if !sub.is_empty() {
            atoms.push(Atom::X(format!("<m:sSub><m:e>{}</m:e><m:sub>{}</m:sub></m:sSub>", base, sub)));
        } else if !sup.is_empty() {
            atoms.push(Atom::X(format!("<m:sSup><m:e>{}</m:e><m:sup>{}</m:sup></m:sSup>", base, sup)));
        } else {
            atoms.push(Atom::X(base));
        }
    } else if sel == 13 {
        let deg = if var != 0 { s(1)? } else { String::new() };
        let e = s(0)?;
        atoms.push(Atom::X(format!("<m:rad><m:radPr><m:degHide m:val=\"{}\"/></m:radPr><m:deg>{}</m:deg><m:e>{}</m:e></m:rad>", if deg.is_empty() { 1 } else { 0 }, deg, e)));
    } else if sel == 16 || sel == 17 {
        atoms.push(Atom::X(format!("<m:bar><m:barPr><m:pos m:val=\"{}\"/></m:barPr><m:e>{}</m:e></m:bar>", if sel == 16 { "bot" } else { "top" }, s(0)?)));
    } else if (24..=32).contains(&sel) && !chars.is_empty() && op_of(chars.last().unwrap().1).is_some() {
        let op = op_of(chars.last().unwrap().1).unwrap();
        let (sub, sup) = (s(1)?, s(2)?);
        atoms.push(Atom::X(format!("<m:nary><m:naryPr><m:chr m:val=\"{}\"/></m:naryPr><m:sub>{}</m:sub><m:sup>{}</m:sup><m:e>{}</m:e></m:nary>", op, sub, sup, s(0)?)));
    } else if sel <= 9 && !sl_.is_empty() {
        let mut bc: Vec<char> = Vec::new();
        for c in &chars {
            match char::from_u32(c.1 as u32) {
                Some(x) => bc.push(x),
                None => return Err(er(Er::F, file!(), line!())),
            }
        }
        let mut beg = bc.first().map(|c| c.to_string()).unwrap_or_default();
        let mut end = if bc.len() > 1 { bc[1].to_string() } else { String::new() };
        if sel == 1 && bc.is_empty() {
            beg = "(".into();
            end = ")".into();
        }
        atoms.push(Atom::X(format!("<m:d><m:dPr><m:begChr m:val=\"{}\"/><m:endChr m:val=\"{}\"/></m:dPr><m:e>{}</m:e></m:d>", esc(&beg), esc(&end), s(0)?)));
    } else if sel == 47 && !sl_.is_empty() {
        atoms.push(Atom::X(format!("<m:acc><m:accPr><m:chr m:val=\"⃗\"/></m:accPr><m:e>{}</m:e></m:acc>", s(0)?)));
    } else {
        return Err(er(Er::U, file!(), line!()));
    }
    Ok(())
}

pub fn to_omml(stream: &[u8]) -> R<String> {
    let tree = parse(stream)?;
    let lines: Vec<&Vec<Node>> = tree.iter().filter_map(|x| if let Node::Line(l) = x { Some(l) } else { None }).collect();
    if lines.is_empty() {
        return Err(er(Er::U, file!(), line!()));
    }
    let mut body = String::new();
    for l in lines {
        body.push_str(&seq(l)?);
    }
    Ok(format!("<m:oMath>{}</m:oMath>", body))
}

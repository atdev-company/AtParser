// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-FileCopyrightText: Copyright (c) 2001-2023 Python Software Foundation
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0 AND PSF-2.0
// Ported or generated from CPython 3.12 (PSF-2.0, (c) Python Software Foundation); changed: rewritten in Rust, reduced to the cases used. See THIRD_PARTY_NOTICES.
const SPECIALS: &str = "()<>@,:;.\"[]";
fn atomend(c: char) -> bool {
    SPECIALS.contains(c) || matches!(c, ' ' | '\t' | '\r' | '\n')
}
fn phraseend(c: char) -> bool {
    c != '.' && atomend(c)
}
struct P {
    f: Vec<char>,
    pos: usize,
    cl: Vec<String>,
}
fn quote(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}
impl P {
    fn cur(&self) -> Option<char> {
        self.f.get(self.pos).copied()
    }
    fn gotonext(&mut self) -> String {
        let mut ws = String::new();
        while let Some(c) = self.cur() {
            if matches!(c, ' ' | '\t' | '\n' | '\r') {
                if !matches!(c, '\n' | '\r') {
                    ws.push(c);
                }
                self.pos += 1;
            } else if c == '(' {
                let g = self.getcomment();
                self.cl.push(g);
            } else {
                break;
            }
        }
        ws
    }
    fn getaddrlist(&mut self) -> Vec<(String, String)> {
        let mut r = vec![];
        while self.pos < self.f.len() {
            let ad = self.getaddress();
            if !ad.is_empty() {
                r.extend(ad);
            } else {
                r.push((String::new(), String::new()));
            }
        }
        r
    }
    fn getaddress(&mut self) -> Vec<(String, String)> {
        self.cl = vec![];
        self.gotonext();
        let oldpos = self.pos;
        let plist = self.getphraselist();
        self.gotonext();
        let mut ret: Vec<(String, String)> = vec![];
        match self.cur() {
            None => {
                if !plist.is_empty() {
                    ret = vec![(self.cl.join(" "), plist[0].clone())];
                }
            }
            Some('.') | Some('@') => {
                self.pos = oldpos;
                let a = self.getaddrspec();
                ret = vec![(self.cl.join(" "), a)];
            }
            Some(':') => {
                ret = vec![];
                let fl = self.f.len();
                self.pos += 1;
                while self.pos < self.f.len() {
                    self.gotonext();
                    if self.pos < fl && self.f[self.pos] == ';' {
                        self.pos += 1;
                        break;
                    }
                    let mut x = self.getaddress();
                    ret.append(&mut x);
                }
            }
            Some('<') => {
                let ra = self.getrouteaddr();
                if !self.cl.is_empty() {
                    ret = vec![(format!("{} ({})", plist.join(" "), self.cl.join(" ")), ra)];
                } else {
                    ret = vec![(plist.join(" "), ra)];
                }
            }
            Some(c) => {
                if !plist.is_empty() {
                    ret = vec![(self.cl.join(" "), plist[0].clone())];
                } else if SPECIALS.contains(c) {
                    self.pos += 1;
                }
            }
        }
        self.gotonext();
        if self.cur() == Some(',') {
            self.pos += 1;
        }
        ret
    }
    fn getrouteaddr(&mut self) -> String {
        let mut expect = false;
        self.pos += 1;
        self.gotonext();
        let mut adlist = String::new();
        while let Some(c) = self.cur() {
            if expect {
                self.getdomain();
                expect = false;
            } else if c == '>' {
                self.pos += 1;
                break;
            } else if c == '@' {
                self.pos += 1;
                expect = true;
            } else if c == ':' {
                self.pos += 1;
            } else {
                adlist = self.getaddrspec();
                self.pos += 1;
                break;
            }
            self.gotonext();
        }
        adlist
    }
    fn getaddrspec(&mut self) -> String {
        let mut asl: Vec<String> = vec![];
        self.gotonext();
        while let Some(c) = self.cur() {
            let mut preserve = true;
            if c == '.' {
                if asl.last().map_or(false, |l| crate::util::strip(l).is_empty()) {
                    asl.pop();
                }
                asl.push(".".into());
                self.pos += 1;
                preserve = false;
            } else if c == '"' {
                let q = self.getquote();
                asl.push(format!("\"{}\"", quote(&q)));
            } else if atomend(c) {
                if asl.last().map_or(false, |l| crate::util::strip(l).is_empty()) {
                    asl.pop();
                }
                break;
            } else {
                let a = self.getatom(false);
                asl.push(a);
            }
            let ws = self.gotonext();
            if preserve && !ws.is_empty() {
                asl.push(ws);
            }
        }
        if self.cur() != Some('@') {
            return asl.concat();
        }
        asl.push("@".into());
        self.pos += 1;
        self.gotonext();
        let d = self.getdomain();
        if d.is_empty() {
            return String::new();
        }
        asl.concat() + &d
    }
    fn getdomain(&mut self) -> String {
        let mut sd: Vec<String> = vec![];
        while let Some(c) = self.cur() {
            if c == ' ' || c == '\t' {
                self.pos += 1;
            } else if c == '(' {
                let g = self.getcomment();
                self.cl.push(g);
            } else if c == '[' {
                let g = self.getdelimited('[', "]\r", false);
                sd.push(format!("[{}]", g));
            } else if c == '.' {
                self.pos += 1;
                sd.push(".".into());
            } else if c == '@' {
                return String::new();
            } else if atomend(c) {
                break;
            } else {
                let a = self.getatom(false);
                sd.push(a);
            }
        }
        sd.concat()
    }
    fn getdelimited(&mut self, begin: char, ends: &str, allow_comments: bool) -> String {
        if self.cur() != Some(begin) {
            return String::new();
        }
        let mut sl = String::new();
        let mut q = false;
        self.pos += 1;
        while let Some(c) = self.cur() {
            if q {
                sl.push(c);
                q = false;
            } else if ends.contains(c) {
                self.pos += 1;
                break;
            } else if allow_comments && c == '(' {
                let g = self.getcomment();
                sl.push_str(&g);
                continue;
            } else if c == '\\' {
                q = true;
            } else {
                sl.push(c);
            }
            self.pos += 1;
        }
        sl
    }
    fn getquote(&mut self) -> String {
        self.getdelimited('"', "\"\r", false)
    }
    fn getcomment(&mut self) -> String {
        self.getdelimited('(', ")\r", true)
    }
    fn getatom(&mut self, phrase: bool) -> String {
        let mut a = String::new();
        while let Some(c) = self.cur() {
            if (if phrase { phraseend(c) } else { atomend(c) }) {
                break;
            }
            a.push(c);
            self.pos += 1;
        }
        a
    }
    fn getphraselist(&mut self) -> Vec<String> {
        let mut pl = vec![];
        while let Some(c) = self.cur() {
            if matches!(c, ' ' | '\t' | '\r' | '\n') {
                self.pos += 1;
            } else if c == '"' {
                let q = self.getquote();
                pl.push(q);
            } else if c == '(' {
                let g = self.getcomment();
                self.cl.push(g);
            } else if phraseend(c) {
                break;
            } else {
                let a = self.getatom(true);
                pl.push(a);
            }
        }
        pl
    }
}
fn escaped_chars(a: &str) -> Vec<String> {
    let mut out = vec![];
    let mut esc = false;
    for ch in a.chars() {
        if esc {
            out.push(format!("\\{}", ch));
            esc = false;
        } else if ch == '\\' {
            esc = true;
        } else {
            out.push(ch.to_string());
        }
    }
    if esc {
        out.push("\\".into());
    }
    out
}
fn escaped_pos(a: &str) -> Vec<(usize, String)> {
    let mut out = vec![];
    let mut esc = false;
    let mut last = 0;
    for (pos, ch) in a.chars().enumerate() {
        last = pos;
        if esc {
            out.push((pos, format!("\\{}", ch)));
            esc = false;
        } else if ch == '\\' {
            esc = true;
        } else {
            out.push((pos, ch.to_string()));
        }
    }
    if esc {
        out.push((last, "\\".into()));
    }
    out
}
fn strip_quoted_realnames(a: &str) -> String {
    if !a.contains('"') {
        return a.to_string();
    }
    let ch: Vec<char> = a.chars().collect();
    let (mut start, mut open): (usize, Option<usize>) = (0, None);
    let mut res = String::new();
    for (pos, c) in escaped_pos(a) {
        if c == "\"" {
            match open {
                None => open = Some(pos),
                Some(o) => {
                    if start != o {
                        res.extend(&ch[start..o]);
                    }
                    start = pos + 1;
                    open = None;
                }
            }
        }
    }
    if start < ch.len() {
        res.extend(&ch[start..]);
    }
    res
}
fn check_parenthesis(a: &str) -> bool {
    let a = strip_quoted_realnames(a);
    let mut opens: i64 = 0;
    for c in escaped_chars(&a) {
        if c == "(" {
            opens += 1;
        } else if c == ")" {
            opens -= 1;
            if opens < 0 {
                return false;
            }
        }
    }
    opens == 0
}
pub fn getaddresses(v: &str) -> Vec<(String, String)> {
    let fv = if check_parenthesis(v) { v.to_string() } else { "('', '')".to_string() };
    let mut p = P { f: fv.chars().collect(), pos: 0, cl: vec![] };
    let list = if fv.is_empty() { vec![] } else { p.getaddrlist() };
    let result: Vec<(String, String)> = list.into_iter().map(|t| if t.1.contains('[') { (String::new(), String::new()) } else { t }).collect();
    let n = 1 + strip_quoted_realnames(&fv).matches(',').count();
    if result.len() != n {
        return vec![(String::new(), String::new())];
    }
    result
}

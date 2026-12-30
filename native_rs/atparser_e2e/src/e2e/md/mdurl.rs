// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-FileCopyrightText: Copyright (c) 2020 ExecutableBookProject
// SPDX-FileCopyrightText: Copyright (c) 2014 Vitaly Puzrin, Alex Kocharin
// SPDX-FileCopyrightText: Copyright (c) 2015 Vitaly Puzrin, Alex Kocharin
// SPDX-FileCopyrightText: Copyright (c) 2021 Taneli Hukkinen
// SPDX-FileCopyrightText: Copyright Joyent, Inc. and Node contributors
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0 AND MIT
// Ported from mdurl / markdown-it-py (MIT), with the URL parser of Node.js (MIT, (c) Joyent, Inc. and Node contributors). See THIRD_PARTY_NOTICES.
use crate::util::{is_space, strip};

#[derive(Default, Clone)]
pub struct Url {
    pub protocol: Option<String>,
    pub slashes: bool,
    pub auth: Option<String>,
    pub port: Option<String>,
    pub hostname: Option<String>,
    pub hash: Option<String>,
    pub search: Option<String>,
    pub pathname: Option<String>,
}
fn find_first(rest: &str, set: &[&str]) -> Option<usize> {
    let mut best: Option<usize> = None;
    for s in set {
        if let Some(p) = rest.find(s) {
            if best.map_or(true, |b| p < b) {
                best = Some(p);
            }
        }
    }
    best
}
fn part_ok(p: &str) -> bool {
    let q = p.strip_suffix('\n').unwrap_or(p);
    q.chars().count() <= 63 && q.chars().all(|c| c.is_ascii_alphanumeric() || c == '+' || c == '_' || c == '-')
}
pub fn parse(url: &str) -> Url {
    let mut u = Url::default();
    let mut rest: String = strip(url).to_string();
    let mut lower_proto = String::new();
    let mut proto = String::new();
    {
        let b = rest.as_bytes();
        let mut k = 0;
        while k < b.len() && (b[k].is_ascii_alphanumeric() || b[k] == b'.' || b[k] == b'+' || b[k] == b'-') {
            k += 1;
        }
        if k > 0 && k < b.len() && b[k] == b':' {
            proto = rest[..k + 1].to_string();
            lower_proto = proto.to_lowercase();
            u.protocol = Some(proto.clone());
            rest = rest[k + 1..].to_string();
        }
    }
    let hostless = |p: &str| p == "javascript" || p == "javascript:";
    let slashed = |p: &str| matches!(p, "http" | "https" | "ftp" | "gopher" | "file" | "http:" | "https:" | "ftp:" | "gopher:" | "file:");
    let mut slashes = false;
    slashes = rest.starts_with("//");
    if slashes && !(!proto.is_empty() && hostless(&proto)) {
        rest = rest[2..].to_string();
        u.slashes = true;
    }
    if !hostless(&proto) && (slashes || (!proto.is_empty() && !slashed(&proto))) {
        let hec = ["/", "?", "#"];
        let host_end = find_first(&rest, &hec);
        let at_sign: Option<usize> = match host_end {
            None => rest.rfind('@'),
            Some(h) => {
                let lim = (h + 1).min(rest.len());
                rest[..lim].rfind('@')
            }
        };
        if let Some(a) = at_sign {
            u.auth = Some(rest[..a].to_string());
            rest = rest[a + 1..].to_string();
        }
        let nonhost: Vec<&str> = vec!["%", "/", "?", ";", "#", "'", "{", "}", "|", "\\", "^", "`", "<", ">", "\"", " ", "\r", "\n", "\t"];
        let mut he = find_first(&rest, &nonhost).unwrap_or(rest.len());
        if he > 0 && rest.as_bytes()[he - 1] == b':' {
            he -= 1;
        }
        let mut host = rest[..he].to_string();
        rest = rest[he..].to_string();
        {
            let hb = host.as_bytes();
            let mut found: Option<usize> = None;
            for i in 0..hb.len() {
                if hb[i] == b':' && hb[i + 1..].iter().all(|c| c.is_ascii_digit()) {
                    found = Some(i);
                    break;
                }
            }
            if let Some(i) = found {
                let port = host[i..].to_string();
                if port != ":" {
                    u.port = Some(port[1..].to_string());
                }
                host = host[..host.len() - port.len()].to_string();
            }
            if !host.is_empty() {
                u.hostname = Some(host);
            }
        }
        let mut hn = u.hostname.clone().unwrap_or_default();
        let ipv6 = hn.starts_with('[') && hn.ends_with(']');
        if !ipv6 {
            let parts: Vec<String> = hn.split('.').map(|s| s.to_string()).collect();
            for (i, part) in parts.iter().enumerate() {
                if part.is_empty() {
                    continue;
                }
                if !part_ok(part) {
                    let np: String = part.chars().map(|c| if (c as u32) > 127 { 'x' } else { c }).collect();
                    if !part_ok(&np) {
                        let mut valid: Vec<String> = parts[..i].to_vec();
                        let mut not_host: Vec<String> = parts[i + 1..].to_vec();
                        let pc: Vec<char> = part.chars().collect();
                        let mut k = 0;
                        while k < pc.len() && k < 63 && (pc[k].is_ascii_alphanumeric() || pc[k] == '+' || pc[k] == '_' || pc[k] == '-') {
                            k += 1;
                        }
                        let tail: String = pc[k..].iter().collect();
                        if !tail.contains('\n') {
                            valid.push(pc[..k].iter().collect());
                            not_host.insert(0, tail);
                        }
                        if !not_host.is_empty() {
                            rest = format!("{}{}", not_host.join("."), rest);
                        }
                        hn = valid.join(".");
                        break;
                    }
                }
            }
        }
        if hn.chars().count() > 255 {
            hn = String::new();
        }
        if ipv6 {
            hn = hn[1..hn.len() - 1].to_string();
        }
        u.hostname = Some(hn);
    }
    if let Some(h) = rest.find('#') {
        u.hash = Some(rest[h..].to_string());
        rest = rest[..h].to_string();
    }
    if let Some(q) = rest.find('?') {
        u.search = Some(rest[q..].to_string());
        rest = rest[..q].to_string();
    }
    if !rest.is_empty() {
        u.pathname = Some(rest);
    }
    let _ = lower_proto;
    u
}
pub fn format(u: &Url) -> String {
    let mut r = String::new();
    r.push_str(u.protocol.as_deref().unwrap_or(""));
    if u.slashes {
        r.push_str("//");
    }
    if let Some(a) = &u.auth {
        if !a.is_empty() {
            r.push_str(a);
            r.push('@');
        }
    }
    let h = u.hostname.as_deref().unwrap_or("");
    if !h.is_empty() && h.contains(':') {
        r.push('[');
        r.push_str(h);
        r.push(']');
    } else {
        r.push_str(h);
    }
    if let Some(p) = &u.port {
        if !p.is_empty() {
            r.push(':');
            r.push_str(p);
        }
    }
    r.push_str(u.pathname.as_deref().unwrap_or(""));
    r.push_str(u.search.as_deref().unwrap_or(""));
    r.push_str(u.hash.as_deref().unwrap_or(""));
    r
}
const KEEP: &str = ";/?:@&=+$,-_.!~*'()#";
pub fn encode(s: &str) -> String {
    let b = s.as_bytes();
    let mut out = String::with_capacity(s.len() + 8);
    let l = b.len();
    let mut i = 0;
    while i < l {
        let c = b[i];
        if c == b'%' && i + 2 < l && b[i + 1].is_ascii_hexdigit() && b[i + 2].is_ascii_hexdigit() {
            out.push_str(&s[i..i + 3]);
            i += 3;
            continue;
        }
        if c < 128 {
            if c.is_ascii_alphanumeric() || KEEP.as_bytes().contains(&c) {
                out.push(c as char);
            } else {
                out.push_str(&format!("%{:02X}", c));
            }
            i += 1;
            continue;
        }
        let ch = s[i..].chars().next().unwrap();
        let mut buf = [0u8; 4];
        for x in ch.encode_utf8(&mut buf).as_bytes() {
            out.push_str(&format!("%{:02X}", x));
        }
        i += ch.len_utf8();
    }
    out
}
fn adapt(mut delta: u32, numpoints: u32, first: bool) -> u32 {
    delta = if first { delta / 700 } else { delta / 2 };
    delta += delta / numpoints;
    let mut k = 0;
    while delta > ((36 - 1) * 26) / 2 {
        delta /= 36 - 1;
        k += 36;
    }
    k + (36 * delta) / (delta + 38)
}
fn digit(d: u32) -> char {
    if d < 26 { (b'a' + d as u8) as char } else { (b'0' + (d - 26) as u8) as char }
}
pub fn puny_encode(s: &str) -> Option<String> {
    let cps: Vec<u32> = s.chars().map(|c| c as u32).collect();
    let basic: Vec<u32> = cps.iter().copied().filter(|&c| c < 128).collect();
    let mut out: String = basic.iter().map(|&c| char::from_u32(c).unwrap()).collect();
    let b = basic.len() as u32;
    let mut h = b;
    if b > 0 {
        out.push('-');
    }
    let (mut n, mut delta, mut bias) = (128u32, 0u32, 72u32);
    while (h as usize) < cps.len() {
        let m = cps.iter().copied().filter(|&c| c >= n).min()?;
        delta = delta.checked_add((m - n).checked_mul(h + 1)?)?;
        n = m;
        for &c in &cps {
            if c < n {
                delta = delta.checked_add(1)?;
            }
            if c == n {
                let mut q = delta;
                let mut k = 36;
                loop {
                    let t = if k <= bias { 1 } else if k >= bias + 26 { 26 } else { k - bias };
                    if q < t {
                        break;
                    }
                    out.push(digit(t + (q - t) % (36 - t)));
                    q = (q - t) / (36 - t);
                    k += 36;
                }
                out.push(digit(q));
                bias = adapt(delta, h + 1, h == b);
                delta = 0;
                h += 1;
            }
        }
        delta += 1;
        n += 1;
    }
    Some(out)
}
pub fn puny_decode(s: &str) -> Option<String> {
    let (basic, ext) = match s.rfind('-') {
        Some(p) => (&s[..p], &s[p + 1..]),
        None => ("", s),
    };
    if !basic.is_ascii() || !ext.is_ascii() {
        return None;
    }
    let mut out: Vec<char> = basic.chars().collect();
    let (mut n, mut i, mut bias) = (128u32, 0u32, 72u32);
    let e = ext.as_bytes();
    let mut p = 0;
    while p < e.len() {
        let oldi = i;
        let mut w = 1u32;
        let mut k = 36;
        loop {
            let c = *e.get(p)?;
            p += 1;
            let d = match c {
                b'a'..=b'z' => (c - b'a') as u32,
                b'A'..=b'Z' => (c - b'A') as u32,
                b'0'..=b'9' => (c - b'0') as u32 + 26,
                _ => return None,
            };
            i = i.checked_add(d.checked_mul(w)?)?;
            let t = if k <= bias { 1 } else if k >= bias + 26 { 26 } else { k - bias };
            if d < t {
                break;
            }
            w = w.checked_mul(36 - t)?;
            k += 36;
        }
        let len = out.len() as u32 + 1;
        bias = adapt(i - oldi, len, oldi == 0);
        n = n.checked_add(i / len)?;
        i %= len;
        out.insert(i as usize, char::from_u32(n)?);
        i += 1;
    }
    Some(out.into_iter().collect())
}
fn is_sep(c: char) -> bool {
    matches!(c, '.' | '\u{3002}' | '\u{FF0E}' | '\u{FF61}')
}
fn map_domain(s: &str, f: &dyn Fn(&str) -> Option<String>) -> Option<String> {
    let parts: Vec<&str> = s.split('@').collect();
    let (mut result, string) = (String::new(), if parts.len() > 1 { parts[1] } else { s });
    if parts.len() > 1 {
        result = format!("{}@", parts[0]);
    }
    let labels: Vec<&str> = string.split(is_sep).collect();
    let mut enc: Vec<String> = vec![];
    for l in labels {
        enc.push(f(l)?);
    }
    Some(result + &enc.join("."))
}
pub fn to_ascii(s: &str) -> Option<String> {
    map_domain(s, &|l| if l.chars().any(|c| (c as u32) > 0x7e) { puny_encode(l).map(|e| format!("xn--{}", e)) } else { Some(l.to_string()) })
}
pub fn to_unicode(s: &str) -> Option<String> {
    map_domain(s, &|l| if l.starts_with("xn--") { puny_decode(&l[4..].to_lowercase()) } else { Some(l.to_string()) })
}
pub fn normalize_link(url: &str) -> String {
    let mut p = parse(url);
    if let Some(h) = &p.hostname {
        if !h.is_empty() {
            let pr = p.protocol.as_deref();
            if pr.is_none() || matches!(pr, Some("http:") | Some("https:") | Some("mailto:")) {
                if let Some(a) = to_ascii(h) {
                    p.hostname = Some(a);
                }
            }
        }
    }
    let h = p.hostname.clone().unwrap_or_default();
    if h.is_empty() || !h.contains(':') {
        return encode(&format(&p));
    }
    let mut q = p.clone();
    q.protocol = p.protocol.as_ref().map(|x| encode(x));
    q.auth = p.auth.as_ref().map(|x| encode(x));
    q.hostname = Some(encode(&h));
    q.pathname = p.pathname.as_ref().map(|x| encode(x));
    q.search = p.search.as_ref().map(|x| encode(x));
    q.hash = p.hash.as_ref().map(|x| encode(x));
    format(&q)
}
pub fn decode(s: &str, exclude: &str) -> String {
    let b = s.as_bytes();
    let mut out = String::new();
    let mut i = 0;
    let hx = |c: u8| c.is_ascii_hexdigit();
    let val = |p: usize| u32::from_str_radix(&s[p..p + 2], 16).unwrap();
    while i < b.len() {
        if b[i] == b'%' && i + 2 < b.len() && hx(b[i + 1]) && hx(b[i + 2]) {
            let mut j = i;
            while j + 2 < b.len() && b[j] == b'%' && hx(b[j + 1]) && hx(b[j + 2]) {
                j += 3;
            }
            let seq = &s[i..j];
            let l = seq.len();
            let mut k = 0;
            while k < l {
                let b1 = val(i + k + 1) as u8;
                if b1 < 0x80 {
                    let c = b1 as char;
                    if exclude.contains(c) {
                        out.push_str(&format!("%{:02X}", b1));
                    } else {
                        out.push(c);
                    }
                    k += 3;
                    continue;
                }
                let sb = |o: usize| val(i + k + o) as u8;
                if (b1 & 0xE0) == 0xC0 && k + 3 < l {
                    let b2 = sb(4);
                    if (b2 & 0xC0) == 0x80 {
                        match std::str::from_utf8(&[b1, b2]) {
                            Ok(t) => out.push_str(t),
                            Err(_) => out.push_str("\u{fffd}\u{fffd}"),
                        }
                        k += 6;
                        continue;
                    }
                }
                if (b1 & 0xF0) == 0xE0 && k + 6 < l {
                    let (b2, b3) = (sb(4), sb(7));
                    if (b2 & 0xC0) == 0x80 && (b3 & 0xC0) == 0x80 {
                        match std::str::from_utf8(&[b1, b2, b3]) {
                            Ok(t) => out.push_str(t),
                            Err(_) => out.push_str("\u{fffd}\u{fffd}\u{fffd}"),
                        }
                        k += 9;
                        continue;
                    }
                }
                if (b1 & 0xF8) == 0xF0 && k + 9 < l {
                    let (b2, b3, b4) = (sb(4), sb(7), sb(10));
                    if (b2 & 0xC0) == 0x80 && (b3 & 0xC0) == 0x80 && (b4 & 0xC0) == 0x80 {
                        match std::str::from_utf8(&[b1, b2, b3, b4]) {
                            Ok(t) => out.push_str(t),
                            Err(_) => out.push_str("\u{fffd}\u{fffd}\u{fffd}\u{fffd}"),
                        }
                        k += 12;
                        continue;
                    }
                }
                out.push('\u{fffd}');
                k += 3;
            }
            i = j;
            continue;
        }
        let ch = s[i..].chars().next().unwrap();
        out.push(ch);
        i += ch.len_utf8();
    }
    let _ = is_space;
    out
}
pub fn normalize_link_text(url: &str) -> String {
    let mut p = parse(url);
    if let Some(h) = &p.hostname {
        if !h.is_empty() {
            let pr = p.protocol.as_deref();
            if pr.is_none() || matches!(pr, Some("http:") | Some("https:") | Some("mailto:")) {
                if let Some(a) = to_unicode(h) {
                    p.hostname = Some(a);
                }
            }
        }
    }
    decode(&format(&p), ";/?:@&=+$,#%")
}

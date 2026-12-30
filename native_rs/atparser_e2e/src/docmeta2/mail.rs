// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use super::codecs;
use super::dm::*;
use super::ole::Cfb;
use crate::bail;
use crate::util::{is_space, strip, Bail};

const DAYS: [&str; 7] = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];
const MONTHS: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146097 + doe - 719468
}
pub fn rfc2822(s: &str) -> R<(Dt, String)> {
    let t: Vec<&str> = s.split(' ').collect();
    let mut k = 0;
    if t.len() >= 1 && t[0].ends_with(',') {
        if !DAYS.contains(&&t[0][..t[0].len() - 1]) {
            bail!("mail-date-weekday");
        }
        k = 1;
    }
    let rest = &t[k..];
    if rest.len() != 5 || s.contains("  ") {
        bail!("mail-date-shape");
    }
    let d: i64 = rest[0].parse().map_err(|_| Bail("mail-date-day".into()))?;
    if !(1..=2).contains(&rest[0].len()) || !rest[0].bytes().all(|c| c.is_ascii_digit()) {
        bail!("mail-date-day");
    }
    let mo = MONTHS.iter().position(|m| *m == rest[1]).ok_or_else(|| Bail("mail-date-month".into()))? as i64 + 1;
    if rest[2].len() != 4 || !rest[2].bytes().all(|c| c.is_ascii_digit()) {
        bail!("mail-date-year");
    }
    let y: i64 = rest[2].parse().unwrap();
    let tm: Vec<&str> = rest[3].split(':').collect();
    if !(tm.len() == 2 || tm.len() == 3) || tm.iter().any(|x| x.len() != 2 || !x.bytes().all(|c| c.is_ascii_digit())) {
        bail!("mail-date-time");
    }
    let (h, mi): (i64, i64) = (tm[0].parse().unwrap(), tm[1].parse().unwrap());
    let sec: i64 = if tm.len() == 3 { tm[2].parse().unwrap() } else { 0 };
    let (tz, tzs): (Option<i64>, String) = match rest[4] {
        "GMT" | "UT" | "UTC" => (Some(0), "+0000".into()),
        "-0000" => (None, "-0000".into()),
        z if z.len() == 5 && (z.starts_with('+') || z.starts_with('-')) && z[1..].bytes().all(|c| c.is_ascii_digit()) => {
            let hh: i64 = z[1..3].parse().unwrap();
            let mm: i64 = z[3..5].parse().unwrap();
            if hh > 23 || mm > 59 {
                bail!("mail-date-tz");
            }
            (Some(if z.starts_with('-') { -1 } else { 1 } * (hh * 60 + mm)), z.to_string())
        }
        _ => bail!("mail-date-tz"),
    };
    let dt = mk(y, mo, d, h, mi, sec, tz).ok_or_else(|| Bail("mail-date-range".into()))?;
    let wd = (days_from_civil(y, mo, d) + 3).rem_euclid(7) as usize;
    let can = format!("{}, {:02} {} {:04} {:02}:{:02}:{:02} {}", DAYS[wd], d, MONTHS[(mo - 1) as usize], y, h, mi, sec, tzs);
    Ok((dt, can))
}
struct Hdrs {
    items: Vec<(String, String)>,
}
fn parse_headers(raw: &[u8]) -> R<Hdrs> {
    let mut end = raw.len();
    let mut i = 0;
    let mut lines: Vec<&[u8]> = vec![];
    let mut start = 0;
    let mut broke = false;
    while i < raw.len() {
        if raw[i] == b'\r' {
            if raw.get(i + 1) != Some(&b'\n') {
                bail!("mail-lone-cr");
            }
            lines.push(&raw[start..i]);
            i += 2;
            start = i;
        } else if raw[i] == b'\n' {
            lines.push(&raw[start..i]);
            i += 1;
            start = i;
        } else {
            i += 1;
        }
        if let Some(l) = lines.last() {
            if l.is_empty() {
                end = i;
                lines.pop();
                broke = true;
                break;
            }
        }
    }
    let _ = end;
    if !broke && start < raw.len() {
        lines.push(&raw[start..]);
    }
    if lines.len() == raw.split(|c| *c == b'\n').count() {
    }
    let mut items: Vec<(String, String)> = vec![];
    for l in lines {
        if l.iter().any(|c| *c >= 0x80 || (*c < 0x20 && *c != b'\t') || *c == 0x7f) {
            bail!("mail-nonascii-header");
        }
        let s = std::str::from_utf8(l).unwrap();
        if s.starts_with(' ') || s.starts_with('\t') {
            match items.last_mut() {
                Some(last) => last.1.push_str(s),
                None => bail!("mail-leading-continuation"),
            }
            continue;
        }
        let c = match s.find(':') {
            Some(c) if c > 0 => c,
            _ => bail!("mail-header-nocolon"),
        };
        let name = &s[..c];
        if name.bytes().any(|b| b <= b' ' || b >= 0x7f) {
            bail!("mail-header-name");
        }
        items.push((name.to_ascii_lowercase(), s[c + 1..].trim_start_matches([' ', '\t']).to_string()));
    }
    Ok(Hdrs { items })
}
impl Hdrs {
    fn get(&self, k: &str) -> Option<&str> {
        self.items.iter().find(|(n, _)| n == &k.to_ascii_lowercase()).map(|x| x.1.as_str())
    }
    fn count(&self, k: &str) -> usize {
        self.items.iter().filter(|(n, _)| n == &k.to_ascii_lowercase()).count()
    }
}
fn atext(c: char) -> bool {
    c.is_ascii_alphanumeric() || "!#$%&'*+-/=?^_`{|}~".contains(c)
}
fn addr_spec(a: &str) -> bool {
    let p: Vec<&str> = a.split('@').collect();
    if p.len() != 2 || p[0].is_empty() || p[1].is_empty() {
        return false;
    }
    let dot_atom = |s: &str| s.split('.').all(|w| !w.is_empty() && w.chars().all(atext));
    dot_atom(p[0]) && dot_atom(p[1])
}
fn addresses(v: &str) -> R<Vec<(String, String)>> {
    if v.contains(['(', ')', '\\', ':', ';']) || v.contains("=?") {
        bail!("mail-addr-special");
    }
    let mut out = vec![];
    let mut parts: Vec<String> = vec![];
    let mut cur = String::new();
    let mut inq = false;
    for ch in v.chars() {
        if ch == '"' {
            inq = !inq;
            cur.push(ch);
        } else if ch == ',' && !inq {
            parts.push(std::mem::take(&mut cur));
        } else {
            cur.push(ch);
        }
    }
    if inq {
        bail!("mail-addr-quote");
    }
    parts.push(cur);
    if parts.len() == 1 && strip(&parts[0]).is_empty() {
        return Ok(out);
    }
    for p in parts {
        let p = strip(&p);
        if p.is_empty() {
            bail!("mail-addr-empty");
        }
        if let Some(lt) = p.rfind('<') {
            if !p.ends_with('>') {
                bail!("mail-addr-shape");
            }
            let a = &p[lt + 1..p.len() - 1];
            if !addr_spec(a) {
                bail!("mail-addr-spec");
            }
            let name = strip(&p[..lt]);
            let name = if name.starts_with('"') && name.ends_with('"') && name.len() >= 2 {
                let inner = &name[1..name.len() - 1];
                if inner.contains('"') {
                    bail!("mail-addr-quote2");
                }
                inner.to_string()
            } else {
                if name.contains('"') {
                    bail!("mail-addr-quote3");
                }
                let w: Vec<&str> = name.split_whitespace().collect();
                if !w.iter().all(|x| x.chars().all(atext)) {
                    bail!("mail-addr-phrase");
                }
                w.join(" ")
            };
            if name.contains('@') || name.chars().any(|c| c.is_control()) {
                bail!("mail-addr-name");
            }
            out.push((name, a.to_string()));
        } else {
            if !addr_spec(p) {
                bail!("mail-addr-spec");
            }
            out.push((String::new(), p.to_string()));
        }
    }
    Ok(out)
}
fn quote_if_special(n: &str) -> String {
    if n.chars().any(|c| "()<>@,:;.\\\"[]".contains(c)) {
        format!("\"{}\"", n.replace('\\', "\\\\").replace('"', "\\\""))
    } else {
        n.to_string()
    }
}
fn addr_str(l: &[(String, String)]) -> String {
    l.iter().map(|(n, a)| if n.is_empty() { a.clone() } else { format!("{} <{}>", quote_if_special(n), a) }).collect::<Vec<_>>().join(", ")
}
fn decode_ew(w: &str) -> Option<String> {
    let inner = w.strip_prefix("=?")?.strip_suffix("?=")?;
    let mut it = inner.splitn(3, '?');
    let (cs, enc, text) = (it.next()?, it.next()?, it.next()?);
    if text.contains('?') || cs.contains('*') {
        return None;
    }
    let bytes: Vec<u8> = match enc {
        "B" | "b" => {
            let t = text.as_bytes();
            if t.len() % 4 != 0 {
                return None;
            }
            let mut out = vec![];
            for ch in t.chunks(4) {
                let mut v = [0u32; 4];
                let mut pad = 0;
                for (i, &c) in ch.iter().enumerate() {
                    v[i] = match c {
                        b'A'..=b'Z' => (c - b'A') as u32,
                        b'a'..=b'z' => (c - b'a' + 26) as u32,
                        b'0'..=b'9' => (c - b'0' + 52) as u32,
                        b'+' => 62,
                        b'/' => 63,
                        b'=' if i >= 2 => {
                            pad += 1;
                            0
                        }
                        _ => return None,
                    };
                }
                let n = (v[0] << 18) | (v[1] << 12) | (v[2] << 6) | v[3];
                out.push((n >> 16) as u8);
                if pad < 2 {
                    out.push((n >> 8) as u8);
                }
                if pad < 1 {
                    out.push(n as u8);
                }
            }
            out
        }
        "Q" | "q" => {
            let t = text.as_bytes();
            let mut out = vec![];
            let mut i = 0;
            while i < t.len() {
                match t[i] {
                    b'_' => out.push(b' '),
                    b'=' => {
                        let h = std::str::from_utf8(t.get(i + 1..i + 3)?).ok()?;
                        out.push(u8::from_str_radix(h, 16).ok()?);
                        i += 2;
                    }
                    c if c.is_ascii_graphic() => out.push(c),
                    _ => return None,
                }
                i += 1;
            }
            out
        }
        _ => return None,
    };
    match cs.to_ascii_lowercase().as_str() {
        "utf-8" | "utf8" | "us-ascii" | "ascii" => String::from_utf8(bytes).ok().filter(|t| cs.to_ascii_lowercase().contains("utf") || t.is_ascii()),
        "iso-8859-1" | "latin1" | "latin-1" => Some(bytes.iter().map(|&b| b as char).collect()),
        "euc-kr" | "ks_c_5601-1987" | "cp949" | "ks_c_5601" => {
            let (c, _, bad) = encoding_rs::EUC_KR.decode(&bytes);
            if bad { None } else { Some(c.into_owned()) }
        }
        _ => None,
    }
}
fn unstructured(v: &str) -> R<Option<String>> {
    if !v.is_ascii() {
        bail!("mail-nonascii-header");
    }
    let u = crate::e2e::mail::hdrval::unstructured(v.as_bytes())?;
    Ok(clean(&crate::e2e::mail::hdrval::sanitize(&u)))
}
fn msgid(v: &str) -> R<Option<String>> {
    let t = strip(v);
    if t.is_empty() {
        return Ok(None);
    }
    if !(t.starts_with('<') && t.ends_with('>') && t.len() > 2 && !t[1..t.len() - 1].contains(['<', '>', ' ', '\t', '"', '(', ')', '\\']) && t[1..t.len() - 1].matches('@').count() == 1) {
        bail!("mail-msgid");
    }
    Ok(Some(t.to_string()))
}
const UNIQUE: [&str; 9] = ["subject", "from", "to", "cc", "bcc", "reply-to", "date", "message-id", "sender"];
pub struct Em {
    pub from: Option<String>,
    pub to: Vec<String>,
    pub cc: Vec<String>,
    pub bcc: Vec<String>,
    pub reply_to: Vec<String>,
    pub date: Option<String>,
    pub message_id: Option<String>,
    pub in_reply_to: Option<String>,
    pub attachments: Vec<String>,
}
fn email_mv(e: &Em) -> MV {
    let l = |v: &Vec<String>| MV::L(v.iter().map(|x| MV::S(x.clone())).collect());
    MV::D(vec![
        ("from".into(), MV::os(e.from.clone())),
        ("to".into(), l(&e.to)),
        ("cc".into(), l(&e.cc)),
        ("bcc".into(), l(&e.bcc)),
        ("reply_to".into(), l(&e.reply_to)),
        ("date".into(), MV::os(e.date.clone())),
        ("message_id".into(), MV::os(e.message_id.clone())),
        ("in_reply_to".into(), MV::os(e.in_reply_to.clone())),
        ("attachments".into(), l(&e.attachments)),
    ])
}
fn addr_list(l: &[(String, String)]) -> Vec<String> {
    l.iter().filter_map(|(n, a)| {
        let (n, a) = (clean(n), clean(a));
        match (n, a) {
            (Some(n), Some(a)) => Some(format!("{} <{}>", n, a)),
            (n, a) => n.or(a),
        }
    }).collect()
}
fn display(a: &str) -> String {
    if a.ends_with('>') {
        if let Some(lt) = a.rfind('<') {
            if !a[lt + 1..a.len() - 1].contains(['<', '>']) {
                if let Some(c) = clean(a[..lt].trim_end_matches(is_space)) {
                    return c;
                }
            }
        }
    }
    a.to_string()
}
fn mail_headers(m: &mut Dm, h: &Hdrs, std: &str) -> R<Em> {
    for u in UNIQUE {
        if h.count(u) > 1 {
            bail!("mail-repeated-header");
        }
    }
    m.std(std);
    let hu = |k: &str| -> R<Option<String>> {
        match h.get(k) {
            None => Ok(None),
            Some(v) => unstructured(v),
        }
    };
    let ha = |k: &str| -> R<Option<(Vec<(String, String)>, Option<String>)>> {
        match h.get(k) {
            None => Ok(None),
            Some(v) => {
                if !v.is_ascii() {
                    bail!("mail-nonascii-header");
                }
                let st = clean(&crate::e2e::mail::hdrval::address_list(v.as_bytes())?);
                let l = match &st {
                    Some(t) => crate::e2e::mail::addr::getaddresses(t),
                    None => vec![],
                };
                Ok(Some((l, st)))
            }
        }
    };
    let subject = hu("Subject")?;
    let from = ha("From")?;
    let to = ha("To")?;
    let cc = ha("Cc")?;
    let bcc = ha("Bcc")?;
    let reply = ha("Reply-To")?;
    let sender = ha("Sender")?;
    let (date_s, date_dt): (Option<String>, Option<Dt>) = match h.get("Date") {
        None => (None, None),
        Some(v) => {
            let t0 = strip(v);
            if t0.is_empty() {
                (None, None)
            } else {
                let t = match clean(&crate::e2e::mail::hdrval::date_header(t0)?) {
                    Some(x) => x,
                    None => bail!("mail-date-empty"),
                };
                if t.contains("(") || t.contains("=?") {
                    bail!("mail-date-special");
                } else if !t.bytes().any(|c| c.is_ascii_digit()) && t.split_whitespace().count() < 3 {
                    (clean(&t), None)
                } else {
                    let (dt, can) = rfc2822(&t)?;
                    (Some(can), Some(dt))
                }
            }
        }
    };
    let mid = match h.get("Message-ID") {
        None => None,
        Some(v) => msgid(v)?,
    };
    let irt = hu("In-Reply-To")?;
    let refs = hu("References")?;
    let xm = hu("X-Mailer")?;
    let ua = hu("User-Agent")?;
    let cl = hu("Content-Language")?;
    let org = hu("Organization")?;
    let kw = hu("Keywords")?;
    let cm = hu("Comments")?;
    let rv = |k: &str, v: Option<String>, m: &mut Dm| m.raw(std, k, MV::os(v));
    rv("Subject", subject.clone(), m);
    rv("From", from.as_ref().and_then(|x| x.1.clone()), m);
    rv("To", to.as_ref().and_then(|x| x.1.clone()), m);
    rv("Cc", cc.as_ref().and_then(|x| x.1.clone()), m);
    rv("Bcc", bcc.as_ref().and_then(|x| x.1.clone()), m);
    rv("Reply-To", reply.as_ref().and_then(|x| x.1.clone()), m);
    rv("Date", date_s.clone(), m);
    rv("Message-ID", mid.clone(), m);
    rv("In-Reply-To", irt.clone(), m);
    rv("References", refs, m);
    rv("X-Mailer", xm.clone(), m);
    rv("User-Agent", ua.clone(), m);
    rv("Content-Language", cl.clone(), m);
    rv("Organization", org.clone(), m);
    rv("Keywords", kw.clone(), m);
    rv("Comments", cm.clone(), m);
    rv("Sender", sender.as_ref().and_then(|x| x.1.clone()), m);
    let frm = from.as_ref().map(|x| addr_list(&x.0)).unwrap_or_default();
    let norm = match (&date_s, &date_dt) {
        (_, Some(dt)) => fmt_dt(dt),
        (Some(_), None) => None,
        _ => None,
    };
    let em = Em {
        from: frm.first().cloned(),
        to: to.as_ref().map(|x| addr_list(&x.0)).unwrap_or_default(),
        cc: cc.as_ref().map(|x| addr_list(&x.0)).unwrap_or_default(),
        bcc: bcc.as_ref().map(|x| addr_list(&x.0)).unwrap_or_default(),
        reply_to: reply.as_ref().map(|x| addr_list(&x.0)).unwrap_or_default(),
        date: norm.clone(),
        message_id: mid.clone(),
        in_reply_to: irt.clone(),
        attachments: vec![],
    };
    m.email = email_mv(&em);
    m.put_str("title", subject.as_deref());
    let authors: Vec<String> = frm.iter().map(|a| display(a)).collect();
    m.put_items("authors", &authors.iter().map(|x| x.as_str()).collect::<Vec<_>>());
    if let Some(dt) = &date_dt {
        m.set_date("created", fmt_dt(dt));
    }
    m.put_str("application", xm.as_deref().or(ua.as_deref()));
    m.put_str("language", cl.as_deref());
    m.put_str("company", org.as_deref());
    m.put_split("keywords", kw.as_deref());
    m.put_str("description", cm.as_deref());
    m.put_str("identifier", mid.as_deref());
    Ok(em)
}
pub fn eml(path: &str) -> R<Dm> {
    let raw = crate::e2e::detect::metadata_bytes(path)?;
    let msg = crate::e2e::mail::emlparse::parse(&raw)?;
    let mut items: Vec<(String, String)> = vec![];
    for hd in &msg.hdrs {
        let u = crate::e2e::mail::hdrval::unfold(&hd.val);
        if !u.is_ascii() {
            bail!("mail-nonascii-header");
        }
        items.push((hd.lname.clone(), String::from_utf8(u).unwrap()));
    }
    let h = Hdrs { items };
    let mut m = Dm::new();
    let mut em = mail_headers(&mut m, &h, "mail-rfc5322")?;
    let mut parts: Vec<&crate::e2e::mail::emlparse::Msg> = vec![];
    msg.walk(&mut parts);
    let mut att = vec![];
    for p in parts {
        let fname = p.filename()?;
        let disp = p.disposition()?.unwrap_or_default();
        let fnt = fname.as_deref().map_or(false, |f| !f.is_empty());
        if fnt || disp == "attachment" {
            att.push(fname.as_deref().and_then(clean).unwrap_or_else(|| "attachment".to_string()));
        }
    }
    em.attachments = att;
    m.email = email_mv(&em);
    Ok(m)
}
fn bytes_text(b: &[u8]) -> R<String> {
    if b.starts_with(&[0xff, 0xfe]) || b.starts_with(&[0xfe, 0xff]) {
        bail!("msg-bom16");
    }
    if let Ok(s) = std::str::from_utf8(b) {
        return Ok(s.to_string());
    }
    if let Some(s) = codecs::cp949(b) {
        return Ok(s);
    }
    Ok(codecs::latin1(b))
}
enum Prop {
    S(Option<String>),
    B(Vec<u8>),
}
fn prop(ole: &Cfb, storage: &str, tag: &str) -> R<Option<Prop>> {
    for k in ["001F", "001E", "0102"] {
        let name = format!("{}__substg1.0_{}{}", storage, tag, k);
        let path: Vec<String> = name.split('/').map(|x| x.to_string()).collect();
        if ole.exists(&path)? {
            let data = ole.open_stream(&path)?;
            return Ok(Some(match k {
                "001F" => Prop::S(clean(&codecs::utf16(&data, true))),
                "001E" => Prop::S(clean(&bytes_text(&data)?)),
                _ => Prop::B(data),
            }));
        }
    }
    Ok(None)
}
fn ps(p: &Option<Prop>) -> Option<String> {
    match p {
        Some(Prop::S(s)) => s.clone(),
        _ => None,
    }
}
pub fn msg(path: &str) -> R<Dm> {
    let data = crate::e2e::detect::metadata_bytes(path)?;
    let ole = Cfb::open(crate::e2e::detect::take_bytes(path, data))?;
    let mut m = Dm::new();
    let hdrs = prop(&ole, "", "007D")?;
    let mut em: Option<Em> = None;
    if let Some(Prop::S(Some(h))) = &hdrs {
        if h.contains(':') {
            let hh = parse_headers(h.as_bytes())?;
            em = Some(mail_headers(&mut m, &hh, "mail-msg")?);
        }
    } else if let Some(Prop::B(_)) = &hdrs {
    }
    m.std("mail-msg");
    let subj = prop(&ole, "", "0037")?;
    let mut sender = prop(&ole, "", "0C1A")?;
    if !matches!(&sender, Some(Prop::S(Some(_))) | Some(Prop::B(_))) {
        sender = prop(&ole, "", "5D01")?;
    } else if let Some(Prop::B(b)) = &sender {
        if b.is_empty() {
            sender = prop(&ole, "", "5D01")?;
        }
    }
    let (to, cc, bcc) = (prop(&ole, "", "0E04")?, prop(&ole, "", "0E03")?, prop(&ole, "", "0E02")?);
    let mid = prop(&ole, "", "1035")?;
    let rawp = |p: &Option<Prop>| -> MV {
        match p {
            Some(Prop::S(s)) => MV::os(s.clone()),
            Some(Prop::B(b)) => MV::S(format!("<{} bytes>", b.len())),
            None => MV::N,
        }
    };
    if matches!(&subj, Some(Prop::B(_))) || matches!(&sender, Some(Prop::B(_))) || matches!(&to, Some(Prop::B(_))) || matches!(&cc, Some(Prop::B(_))) || matches!(&bcc, Some(Prop::B(_))) || matches!(&mid, Some(Prop::B(_))) {
        bail!("msg-bytes-prop");
    }
    for (k, v) in [("subject", &subj), ("sender", &sender), ("to", &to), ("cc", &cc), ("bcc", &bcc), ("message_id", &mid)] {
        m.raw("mail-msg", k, rawp(v));
    }
    let mut when: Option<Dt> = None;
    let pn = vec!["__properties_version1.0".to_string()];
    if ole.exists(&pn)? {
        let d = ole.open_stream(&pn)?;
        'o: for tag in [0x0039u32, 0x0E06, 0x3007] {
            let mut i = 32;
            while i + 15 < d.len() {
                let t = u32::from_le_bytes(d[i..i + 4].try_into().unwrap());
                if (t >> 16) == tag && (t & 0xFFFF) == 0x40 {
                    let ft = u64::from_le_bytes(d[i + 8..i + 16].try_into().unwrap());
                    when = super::ole::filetime_pub(ft);
                    break;
                }
                i += 16;
            }
            if when.is_some() {
                break 'o;
            }
        }
    }
    let (subj_s, sender_s, to_s, cc_s, bcc_s, mid_s) = (ps(&subj), ps(&sender), ps(&to), ps(&cc), ps(&bcc), ps(&mid));
    m.put_str("title", subj_s.as_deref());
    match &sender_s {
        Some(s) => m.put_items("authors", &[s.as_str()]),
        None => {}
    }
    if let Some(d) = &when {
        m.put_dt("created", d);
    }
    let mut e = em.unwrap_or(Em { from: None, to: vec![], cc: vec![], bcc: vec![], reply_to: vec![], date: None, message_id: None, in_reply_to: None, attachments: vec![] });
    if e.from.is_none() {
        e.from = sender_s.clone();
    }
    for (slot, v) in [(&mut e.to, &to_s), (&mut e.cc, &cc_s), (&mut e.bcc, &bcc_s)] {
        if slot.is_empty() {
            if let Some(v) = v {
                *slot = split_list(&[v.as_str()], true);
            }
        }
    }
    if e.date.is_none() {
        e.date = when.as_ref().and_then(fmt_dt);
    }
    if e.message_id.is_none() {
        e.message_id = mid_s.clone();
    }
    let mut att = vec![];
    for p in ole.listdir(false, true)? {
        if p.len() == 1 && p[0].starts_with("__attach_version1.0_") {
            let st = format!("{}/", p[0]);
            let mut nm = prop(&ole, &st, "3707")?;
            if !matches!(&nm, Some(Prop::S(Some(_)))) {
                nm = prop(&ole, &st, "3704")?;
            }
            if !matches!(&nm, Some(Prop::S(Some(_)))) {
                nm = prop(&ole, &st, "3001")?;
            }
            att.push(match nm {
                Some(Prop::S(Some(s))) => s,
                _ => "attachment".to_string(),
            });
        }
    }
    e.attachments = att;
    m.email = email_mv(&e);
    Ok(m)
}

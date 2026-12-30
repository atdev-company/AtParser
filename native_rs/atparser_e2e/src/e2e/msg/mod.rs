// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
pub mod body;
pub mod codec;
pub mod cptab;
pub mod dec;
pub mod html_hook;
pub mod pats_gen;
pub mod rtf;
pub mod rxl;
pub mod testhooks;

use crate::docmeta2::codecs;
use crate::docmeta2::ole::Cfb;
use crate::e2e::read::*;
use crate::tir::ir::{vstr, Ir, NId, Val};
use crate::tir::hc::Hc;
use crate::e2e::mail::common::{self, Att};
use crate::tir::sym::*;
use crate::util::{is_space, strip, Bail, R};
use std::rc::Rc;

pub fn bail_s<T>(s: &str) -> R<T> {
    Err(Bail(s.to_string()))
}

pub enum P {
    S(String),
    B(Vec<u8>),
}
impl P {
    pub fn truthy(&self) -> bool {
        match self {
            P::S(s) => !s.is_empty(),
            P::B(b) => !b.is_empty(),
        }
    }
}

fn path_of(storage: &str, leaf: String) -> Vec<String> {
    let mut p: Vec<String> = storage.split('/').filter(|x| !x.is_empty()).map(String::from).collect();
    p.push(leaf);
    p
}

pub fn prop(ole: &Cfb, storage: &str, tag: &str, kinds: &[&str], df: &dec::DecFlags) -> R<Option<P>> {
    for k in kinds {
        let path = path_of(storage, format!("__substg1.0_{}{}", tag, k));
        if ole.exists(&path)? {
            let data = ole.open_stream(&path)?;
            return Ok(Some(match *k {
                "001F" => {
                    let s = codecs::utf16(&data, true);
                    P::S(s.trim_end_matches('\0').to_string())
                }
                "001E" => {
                    let cp = codepage(ole, storage, tag == "1000" || tag == "1013", &data)?;
                    P::S(mdecode(&data, cp, df)?.trim_end_matches('\0').to_string())
                }
                _ => P::B(data),
            }));
        }
    }
    Ok(None)
}
const ALL: &[&str] = &["001F", "001E", "0102"];

fn mdecode(data: &[u8], hint: Option<&str>, df: &dec::DecFlags) -> R<String> {
    let bom = data.starts_with(b"\xef\xbb\xbf") || data.starts_with(b"\xff\xfe") || data.starts_with(b"\xfe\xff") || data.starts_with(b"\x00\x00\xfe\xff");
    if df.enccompare && !bom {
        let end = data.len() - data.iter().rev().take_while(|&&c| c == 0).count();
        let s = &data[..end];
        if s.contains(&0) || s.last() == Some(&0x1a) || s.windows(2).any(|w| w == b"\x1b$") || std::str::from_utf8(s).is_err() {
            return crate::e2e::marks::py_decode(data, hint);
        }
        return Ok(String::from_utf8_lossy(data).into_owned());
    }
    dec::decode(data, hint, df)
}

fn pstr(p: Option<P>) -> R<Option<String>> {
    match p {
        None => Ok(None),
        Some(P::S(s)) if s.is_empty() => Ok(None),
        Some(P::S(s)) => Ok(Some(s)),
        Some(P::B(b)) if b.is_empty() => Ok(None),
        Some(P::B(_)) => bail_s("bytes property"),
    }
}
fn gets(ole: &Cfb, st: &str, tag: &str, df: &dec::DecFlags) -> R<Option<String>> {
    pstr(prop(ole, st, tag, ALL, df)?)
}

const EMB_MSG: &str = "__substg1.0_3701000D";

fn prop_header(st: &str) -> usize {
    if st.is_empty() {
        32
    } else if st.trim_end_matches('/').ends_with(EMB_MSG) {
        24
    } else {
        8
    }
}
fn prop_stream(ole: &Cfb, st: &str) -> R<Option<Vec<u8>>> {
    let pn = path_of(st, "__properties_version1.0".to_string());
    if !ole.exists(&pn)? {
        return Ok(None);
    }
    Ok(Some(ole.open_stream(&pn)?))
}
fn find_fixed(data: &[u8], st: &str, tag: u32, kind: u32) -> Option<usize> {
    let mut i = prop_header(st);
    while i + 15 < data.len() {
        let t = u32::from_le_bytes([data[i], data[i + 1], data[i + 2], data[i + 3]]);
        if (t >> 16) == tag && (t & 0xFFFF) == kind {
            return Some(i + 8);
        }
        i += 16;
    }
    None
}
fn fixed(data: &Option<Vec<u8>>, st: &str, tag: u32, kind: u32) -> Option<u32> {
    let d = data.as_ref()?;
    find_fixed(d, st, tag, kind).map(|i| u32::from_le_bytes([d[i], d[i + 1], d[i + 2], d[i + 3]]))
}

fn cp_name(cp: u32) -> Option<&'static str> {
    Some(match cp {
        874 => "cp874",
        932 => "cp932",
        936 | 54936 => "gb18030",
        949 | 51949 => "cp949",
        950 => "big5hkscs",
        1361 => "johab",
        20866 => "koi8-r",
        21866 => "koi8-u",
        28592 => "iso8859-2",
        28595 => "iso8859-5",
        28597 => "iso8859-7",
        51932 => "euc_jp",
        1250 => "cp1250",
        1251 => "cp1251",
        1253 => "cp1253",
        1254 => "cp1254",
        1255 => "cp1255",
        1256 => "cp1256",
        1257 => "cp1257",
        1258 => "cp1258",
        _ => return None,
    })
}
fn lang_cp(lang: u32) -> u32 {
    match lang {
        0x01 | 0x20 | 0x29 => 1256,
        0x02 | 0x19 | 0x22 | 0x23 | 0x2F => 1251,
        0x05 | 0x0E | 0x15 | 0x18 | 0x1A | 0x1B | 0x1C | 0x24 => 1250,
        0x08 => 1253,
        0x0D => 1255,
        0x11 => 932,
        0x12 => 949,
        0x1E => 874,
        0x1F => 1254,
        0x25..=0x27 => 1257,
        0x2A => 1258,
        _ => 1252,
    }
}
fn codepage(ole: &Cfb, storage: &str, body: bool, data: &[u8]) -> R<Option<&'static str>> {
    if body && crate::e2e::mail::common::rx("charset\\s*=\\s*[\\\"']?[A-Za-z0-9_\\-]+", 0).s(&data[..data.len().min(4096)].iter().map(|&b| if b < 128 { b as char } else { '\u{1}' }).collect::<String>()) {
        return Ok(None);
    }
    let mut parts: Vec<&str> = storage.split('/').filter(|x| !x.is_empty()).collect();
    while parts.last().map_or(false, |x| *x != EMB_MSG) {
        parts.pop();
    }
    let st = parts.join("/");
    let pd = prop_stream(ole, &st)?;
    let f = |t: u32| fixed(&pd, &st, t, 3).unwrap_or(0);
    let (msg, net, loc) = (f(0x3FFD), f(0x3FDE), f(0x3FF1));
    let lang = if loc & 0x3FF == 4 {
        if matches!(loc, 0x0404 | 0x0C04 | 0x1404) {
            950
        } else {
            936
        }
    } else if loc != 0 {
        lang_cp(loc & 0x3FF)
    } else {
        0
    };
    let pick = |v: [u32; 3]| v.into_iter().find(|&x| x != 0).unwrap_or(0);
    Ok(cp_name(if body { pick([net, msg, lang]) } else { pick([msg, lang, net]) }))
}

fn systime(ole: &Cfb, st: &str, tag: u32) -> R<Option<String>> {
    let data = match prop_stream(ole, st)? {
        Some(d) => d,
        None => return Ok(None),
    };
    let i = match find_fixed(&data, st, tag, 0x0040) {
        Some(i) => i,
        None => return Ok(None),
    };
    let v = u64::from_le_bytes(data[i..i + 8].try_into().unwrap());
    if v == 0 {
        return Ok(None);
    }
    let secs = v / 10_000_000;
    let (y, m, d) = civil_from_days((secs / 86400) as i64);
    if y > 9999 {
        return Ok(None);
    }
    let t = secs % 86400;
    Ok(Some(format!("{:04}-{:02}-{:02} {:02}:{:02}:{:02} UTC", y, m, d, t / 3600, t / 60 % 60, t % 60)))
}
fn civil_from_days(d: i64) -> (i64, i64, i64) {
    let z = d - 134_774 + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let dd = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    (if m <= 2 { y + 1 } else { y }, m, dd)
}

pub fn unquote(s: &str) -> String {
    if !s.contains('%') {
        return s.to_string();
    }
    let mut out = String::new();
    let mut seg = String::new();
    fn flush(seg: &mut String, out: &mut String) {
        if seg.is_empty() {
            return;
        }
        let b = seg.as_bytes();
        let mut bytes: Vec<u8> = Vec::with_capacity(b.len());
        let mut i = 0;
        while i < b.len() {
            if b[i] == b'%' && i + 2 < b.len() && b[i + 1].is_ascii_hexdigit() && b[i + 2].is_ascii_hexdigit() {
                bytes.push(u8::from_str_radix(&seg[i + 1..i + 3], 16).unwrap());
                i += 3;
            } else {
                bytes.push(b[i]);
                i += 1;
            }
        }
        out.push_str(&String::from_utf8_lossy(&bytes));
        seg.clear();
    }
    for c in s.chars() {
        if c.is_ascii() {
            seg.push(c);
        } else {
            flush(&mut seg, &mut out);
            out.push(c);
        }
    }
    flush(&mut seg, &mut out);
    out
}

fn dec_words(v: String) -> R<String> {
    if !v.contains("=?") {
        return Ok(v);
    }
    let s = crate::e2e::mail::common::rx("\\s*\\r?\\n\\s*", 0).sub(" ", &v);
    if !s.is_ascii() {
        if !crate::e2e::mail::common::rx("=\\?[^?]*?\\?[qb]\\?.*?\\?=", 2).s(&s) {
            let t = strip(&s);
            return Ok(if t.is_empty() { v } else { t.to_string() });
        }
        return bail_s("words-nonascii");
    }
    if s.bytes().any(|c| matches!(c, 0x0b | 0x0c | 0x1c..=0x1e | b'\n' | b'\r')) {
        return bail_s("words-lines");
    }
    let d = crate::e2e::mail::hdrval::decode_header_str(&s)?;
    let t = strip(&d);
    Ok(if t.is_empty() { v } else { t.to_string() })
}
fn who(name: &str, addr: &str) -> R<String> {
    let name = strip(name);
    if name.is_empty() || addr.is_empty() || crate::e2e::web::utl::lower(name)?.contains(&crate::e2e::web::utl::lower(addr)?) {
        return Ok(if name.is_empty() { addr.to_string() } else { name.to_string() });
    }
    Ok(format!("{} <{}>", name, addr))
}
const SMTP_TAGS: &[(&str, Option<&str>)] = &[("39FE", None), ("5D01", None), ("3003", Some("3002")), ("0C1F", Some("0C1E"))];
fn smtp(ole: &Cfb, st: &str, tags: &[(&str, Option<&str>)], df: &dec::DecFlags) -> R<String> {
    for (tag, ty) in tags {
        if let Some(P::S(v)) = prop(ole, st, tag, ALL, df)? {
            if v.contains('@') && !v.contains('/') && !strip(&v).contains(' ') {
                let ok = match ty {
                    None => true,
                    Some(ty) => match prop(ole, st, ty, ALL, df)? {
                        None => true,
                        Some(P::S(t)) => t.to_uppercase() == "SMTP",
                        Some(P::B(_)) => false,
                    },
                };
                if ok {
                    return Ok(strip(&v).to_string());
                }
            }
        }
    }
    Ok(String::new())
}
fn msg_sender(ole: &Cfb, st: &str, df: &dec::DecFlags) -> R<String> {
    for (name, mail, tags) in [("0C1A", "5D01", SMTP_TAGS), ("0042", "5D02", &[("5D02", None), ("0065", Some("0064"))][..])] {
        let mut w = match gets(ole, st, name, df)? {
            Some(s) => s,
            None => gets(ole, st, mail, df)?.unwrap_or_default(),
        };
        w = dec_words(w)?;
        w = who(&w, &smtp(ole, st, tags, df)?)?;
        if !strip(&w).is_empty() {
            return Ok(w);
        }
    }
    Ok(String::new())
}
fn msg_people(ole: &Cfb, st: &str, kind: u32, shown: String, storages: &[Vec<String>], df: &dec::DecFlags) -> R<String> {
    let parts: Vec<&str> = st.split('/').filter(|x| !x.is_empty()).collect();
    let mut rec: Vec<String> = storages
        .iter()
        .filter(|e| e.len() == parts.len() + 1 && e[..parts.len()].iter().zip(&parts).all(|(a, b)| a == b) && e[parts.len()].starts_with("__recip_version1.0_"))
        .map(|e| e.join("/"))
        .collect();
    rec.sort();
    rec.dedup();
    let (mut out, mut found): (Vec<String>, Vec<String>) = (vec![], vec![]);
    for r in rec {
        let r = r + "/";
        let pd = prop_stream(ole, &r)?;
        if fixed(&pd, &r, 0x0C15, 3) != Some(kind) {
            continue;
        }
        let name = dec_words(gets(ole, &r, "3001", df)?.unwrap_or_default())?;
        let addr = smtp(ole, &r, SMTP_TAGS, df)?;
        let w = who(&name, &addr)?;
        if !w.is_empty() {
            out.push(w);
            found.push(if addr.is_empty() { name } else { addr });
        }
    }
    if out.len() < shown.split(';').filter(|x| !strip(x).is_empty()).count() {
        return Ok(shown);
    }
    if !shown.is_empty() {
        let low = crate::e2e::web::utl::lower(&shown)?;
        let mut all = true;
        for a in &found {
            all &= low.contains(&crate::e2e::web::utl::lower(a)?);
        }
        if all {
            return Ok(shown);
        }
    }
    Ok(if out.is_empty() { shown } else { out.join("; ") })
}
fn transport_date(ole: &Cfb, st: &str, df: &dec::DecFlags) -> R<Option<String>> {
    let h = match prop(ole, st, "007D", ALL, df)? {
        Some(P::S(h)) => h,
        _ => return Ok(None),
    };
    let m = match h.split('\n').find_map(|l| common::rx("Date:[ \\t]*(\\S[^\\r\\n]*)", 2).mc(l)) {
        Some(m) => m,
        None => return Ok(None),
    };
    let v = m.gs(1);
    Ok(if common::to_utc(&v)?.is_some() { Some(strip(&v).to_string()) } else { None })
}

pub fn register(m: &pyo3::Bound<'_, pyo3::types::PyModule>) -> pyo3::PyResult<()> {
    testhooks::register(m)
}

pub fn read(ctx: &mut ReadCtx) -> R<ReadOut> {
    let mut tm = std::time::Instant::now();
    let data: Vec<u8> = match ctx.bytes.take() {
        Some(b) if !ctx.want_blocks => super::detect::take_bytes(ctx.path, b),
        Some(b) => (*b).clone(),
        None => match std::fs::read(ctx.path) {
            Ok(d) => d,
            Err(_) => return bail_s("io"),
        },
    };
    let mut ir = Ir::new();
    let mut chrome = vec![];
    let m = msg_file(ctx.hc, data, 0, &mut ir, &mut chrome)?;
    let (subject, sender, date) = (m.subject, m.sender, m.date);
    let bl = ir.new_list(m.blocks.into_iter().map(Val::Node).collect());
    let mut out = ReadOut::new(ir, bl);
    out.chrome = chrome;
    out.meta.push(("title".into(), if subject.is_empty() { Val::None } else { vstr(&subject) }));
    out.meta.push(("author".into(), if sender.is_empty() { Val::None } else { vstr(&sender) }));
    out.meta.push(("creation date".into(), match &date {
        Some(d) => vstr(d),
        None => Val::None,
    }));
    out.meta.push(("modification date".into(), Val::None));
    out.n_pages = Some(1);
    out.cfg.push(("implicit_headings".into(), Val::Bool(false)));
    crate::e2e::pipeline::tick(&mut tm, 15);
    Ok(out)
}

pub struct MsgOut {
    pub blocks: Vec<NId>,
    pub subject: String,
    pub sender: String,
    pub date: Option<String>,
}

pub fn msg_file(hc: &mut Hc, data: Vec<u8>, depth: usize, ir: &mut Ir, chrome: &mut Vec<(String, String)>) -> R<MsgOut> {
    common::check_env()?;
    let ole = Cfb::open(data)?;
    msg_result(&ole, "", hc, depth, ir, chrome)
}

pub fn msg_result(ole: &Cfb, st: &str, hc: &mut Hc, depth: usize, ir: &mut Ir, chrome: &mut Vec<(String, String)>) -> R<MsgOut> {
    if depth > 20 {
        return bail_s("msg-deep");
    }
    let df = dec::DecFlags { encfix: hc.on("encfix")?, enccp1252: hc.on("enccp1252")?, enccompare: hc.on("enccompare")? };
    let subject = dec_words(gets(ole, st, "0037", &df)?.unwrap_or_default())?;
    let to = dec_words(gets(ole, st, "0E04", &df)?.unwrap_or_default())?;
    let cc = dec_words(gets(ole, st, "0E03", &df)?.unwrap_or_default())?;
    let sender = msg_sender(ole, st, &df)?;
    let storages = ole.listdir(false, true)?;
    let to = msg_people(ole, st, 1, to, &storages, &df)?;
    let cc = msg_people(ole, st, 2, cc, &storages, &df)?;
    let date = match systime(ole, st, 0x0039)? {
        Some(d) => Some(d),
        None => match systime(ole, st, 0x0E06)? {
            Some(d) => Some(d),
            None => transport_date(ole, st, &df)?,
        },
    };
    let mut html: Option<String> = match prop(ole, st, "1013", ALL, &df)? {
        None => None,
        Some(P::S(s)) => Some(s),
        Some(P::B(b)) => {
            let e = b.len() - b.iter().rev().take_while(|&&c| c == 0).count();
            let cp = codepage(ole, st, true, &b)?;
            Some(mdecode(&b[..e], cp, &df)?)
        }
    };
    let text: Option<P> = prop(ole, st, "1000", ALL, &df)?;
    let text_str = |t: &Option<P>| -> R<String> {
        Ok(match t {
            None => String::new(),
            Some(P::S(s)) => s.clone(),
            Some(P::B(b)) if b.is_empty() => String::new(),
            Some(P::B(_)) => return bail_s("bytes text body"),
        })
    };
    let mut rtf_blocks: Option<Vec<NId>> = None;
    if html.as_deref().map_or(true, |h| h.is_empty()) {
        if let Some(P::B(rt)) = prop(ole, st, "1009", &["0102"], &df)? {
            let rr = rtf::decompress(&rt).filter(|r| !r.is_empty());
            html = match &rr {
                Some(r) => rtf::to_html(r)?,
                None => None,
            };
            if html.as_deref().map_or(true, |h| strip(h).is_empty()) {
                html = None;
                if let Some(r) = rr {
                    if strip(&text_str(&text)?).is_empty() {
                        let bl = common::content_as(ir, r, "att.rtf", "rtf".to_string(), depth, 0, chrome)?;
                        let any = bl.iter().any(|&b| {
                            matches!(ir.get(b, TEXT), Some(Val::Str(s)) if !strip(s).is_empty()) || matches!(ir.get(b, T), Some(Val::Str(t)) if &**t == "table" || &**t == "figure")
                        });
                        if any {
                            rtf_blocks = Some(bl);
                        }
                    }
                }
            }
        }
    }
    let fields = [sender.as_str(), to.as_str(), cc.as_str(), date.as_deref().unwrap_or("")];
    let hdr = common::hdr_blocks(ir, &subject, fields);
    let body = match rtf_blocks {
        Some(b) => b,
        None => {
            let t = if html.as_deref().map_or(false, |h| !h.is_empty()) {
                if hc.on("mailhead")? {
                    return bail_s("mailhead");
                }
                String::new()
            } else {
                text_str(&text)?
            };
            common::body_blocks(ir, html.as_deref(), &t, hc)?
        }
    };
    let mut blocks = common::join_header(ir, hdr, body, &subject, fields)?;
    let mut atts: Vec<Att> = vec![];
    let parts: Vec<&str> = st.split('/').filter(|x| !x.is_empty()).collect();
    for e in &storages {
        if !(e.len() == parts.len() + 1 && e[..parts.len()].iter().zip(&parts).all(|(a, b)| a == b) && e[parts.len()].starts_with("__attach_version1.0_")) {
            continue;
        }
        let a = e.join("/") + "/";
        let mut name: Option<String> = None;
        for tag in ["3707", "3704", "3001"] {
            if let Some(s) = gets(ole, &a, tag, &df)? {
                name = Some(s);
                break;
            }
        }
        let mut name = name.unwrap_or_else(|| "attachment".to_string());
        let data = match prop(ole, &a, "3701", &["0102"], &df)? {
            Some(P::B(b)) => Some(b),
            _ => None,
        };
        let cid = prop(ole, &a, "3712", ALL, &df)?;
        let mut loc = pstr(prop(ole, &a, "3713", ALL, &df)?)?;
        let pd = prop_stream(ole, &a)?;
        let flags = fixed(&pd, &a, 0x3714, 3).unwrap_or(0);
        let hidden = fixed(&pd, &a, 0x7FFE, 11).unwrap_or(0) != 0;
        if loc.is_none() && (flags & 4 != 0 || hidden) && cid.is_none() {
            loc = Some(name.clone());
        }
        let cid = pstr(cid)?;
        let embedded = data.is_none() && storages.iter().any(|x| x.len() > e.len() && x[..e.len()] == e[..] && x[e.len()] == EMB_MSG);
        let src = if embedded {
            if hidden || fixed(&pd, &a, 0x7FFD, 3).unwrap_or(0) & 2 != 0 {
                continue;
            }
            let sub = format!("{}{}/", a, EMB_MSG);
            if name == "attachment" || name.trim_matches(|c| c == '?' || c == ' ').is_empty() {
                if let Some(s) = gets(ole, &sub, "0037", &df)? {
                    name = s;
                }
            }
            common::Src::Embedded(sub)
        } else {
            common::Src::Data(data.unwrap_or_default())
        };
        atts.push(Att { name, src, cid, loc, mail: embedded });
    }
    let refs = common::html_cid_refs(html.as_deref())?;
    common::attachments(ir, &mut blocks, atts, depth, &refs, hc, chrome, Some(ole))?;
    common::set_pages(ir, &blocks, hc)?;
    Ok(MsgOut { blocks, subject, sender, date })
}

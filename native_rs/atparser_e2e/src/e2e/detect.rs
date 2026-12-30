// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use crate::bail;
use crate::docmeta2::ole::Cfb;
use crate::tir::hc::Hc;
use crate::util::R;
use crate::zipr::Zip;
use std::io::Read;
use std::rc::Rc;

const TXT_EXTS: &[&str] = &["md", "markdown", "txt", "csv", "tsv", "eml", "htm", "html", "xhtml"];
const SNIFF_SKIP: &[&str] = &[
    "pdf", "rtf", "hwp", "hwpx", "hwp3", "docx", "pptx", "xlsx", "xlsm", "doc", "ppt", "xls", "odt", "odp", "ods", "ott", "ots", "otp", "epub", "msg", "json", "xml", "hml", "png", "jpg", "jpeg", "tif", "tiff", "bmp", "gif", "webp", "zip", "ole",
];
const SNIFF_N: usize = 65536;

pub fn ext_of(path: &str) -> String {
    let base_start = path.rfind('/').map_or(0, |i| i + 1);
    let base = &path[base_start..];
    let b = base.as_bytes();
    let mut lead = 0;
    while lead < b.len() && b[lead] == b'.' {
        lead += 1;
    }
    match base[lead..].rfind('.') {
        Some(i) => base[lead + i + 1..].to_lowercase(),
        None => String::new(),
    }
}
thread_local! {
    static BYTES: std::cell::RefCell<Option<(String, Rc<Vec<u8>>)>> = const { std::cell::RefCell::new(None) };
    static ZIP: std::cell::RefCell<Option<(String, Rc<Zip>)>> = const { std::cell::RefCell::new(None) };
}
pub fn clear_cache() {
    BYTES.with(|c| c.borrow_mut().take());
    ZIP.with(|c| c.borrow_mut().take());
}
pub fn cached(path: &str) -> Option<Rc<Vec<u8>>> {
    BYTES.with(|c| c.borrow().as_ref().filter(|(p, _)| p == path).map(|(_, b)| b.clone()))
}
fn store_bytes(path: &str, bytes: Vec<u8>) -> Rc<Vec<u8>> {
    let d = Rc::new(bytes);
    BYTES.with(|c| *c.borrow_mut() = Some((path.to_owned(), d.clone())));
    d
}
pub fn file_bytes(path: &str) -> R<Rc<Vec<u8>>> {
    if let Some(d) = cached(path) { return Ok(d); }
    let bytes = std::fs::read(path).map_err(|e| crate::util::Bail(format!("read: {}", e)))?;
    Ok(store_bytes(path, bytes))
}
pub fn metadata_bytes(path: &str) -> R<Rc<Vec<u8>>> {
    if let Some(data) = cached(path) { return Ok(data); }
    std::fs::read(path).map(Rc::new).map_err(|_| crate::util::Bail("io".into()))
}
pub fn metadata_prefix(path: &str, limit: usize) -> R<Rc<Vec<u8>>> {
    if let Some(data) = cached(path) { return Ok(data); }
    let io = |_| crate::util::Bail("io".into());
    let mut data = Vec::new();
    std::fs::File::open(path).map_err(io)?.take(limit as u64).read_to_end(&mut data).map_err(io)?;
    Ok(Rc::new(data))
}
pub fn metadata_zip(path: &str) -> R<Rc<Zip>> {
    if let Some(z) = cached_zip(path) { return Ok(z); }
    if let Some(bytes) = cached(path) { return Ok(Rc::new(Zip::open(bytes)?)); }
    crate::zipx::open_lazy(path).map(Rc::new)
}
pub fn take_bytes(path: &str, data: Rc<Vec<u8>>) -> Vec<u8> {
    BYTES.with(|c| {
        let mut b = c.borrow_mut();
        if b.as_ref().is_some_and(|(p, _)| p == path) { *b = None; }
    });
    Rc::unwrap_or_clone(data)
}
pub fn cached_zip(path: &str) -> Option<Rc<Zip>> {
    ZIP.with(|c| c.borrow().as_ref().filter(|(p, _)| p == path).map(|(_, z)| z.clone()))
}
pub fn zip(path: &str) -> R<Rc<Zip>> {
    if let Some(z) = cached_zip(path) { return Ok(z); }
    let z = Rc::new(Zip::open(file_bytes(path)?)?);
    ZIP.with(|c| *c.borrow_mut() = Some((path.to_owned(), z.clone())));
    Ok(z)
}
fn read_head(path: &str, n: usize) -> R<Vec<u8>> {
    if let Some(d) = cached(path) { return Ok(d[..n.min(d.len())].to_vec()); }
    let mut f = super::input_file::open(path).map_err(|e| crate::util::Bail(format!("open: {}", e)))?;
    let mut buf = Vec::with_capacity(n);
    let err = |e| crate::util::Bail(format!("read: {}", e));
    f.by_ref().take(n as u64).read_to_end(&mut buf).map_err(err)?;
    if buf.len() < n {
        store_bytes(path, buf.clone());
    } else if let Ok(md) = f.metadata() {
        let container = buf.starts_with(b"PK") || buf.starts_with(b"%PDF") || buf.starts_with(b"\xd0\xcf\x11\xe0\xa1\xb1\x1a\xe1");
        if md.is_file() && md.len() <= if container { 128 << 20 } else { 4 << 20 } {
            let head = buf.clone();
            buf.reserve((md.len() as usize).saturating_sub(buf.len()));
            f.read_to_end(&mut buf).map_err(err)?;
            store_bytes(path, buf);
            if head.starts_with(b"\xd0\xcf\x11\xe0\xa1\xb1\x1a\xe1") && matches!(ext_of(path).as_str(), "doc" | "ppt") {
                super::input_file::remember(path, f, md);
            }
            return Ok(head);
        }
    }
    Ok(buf)
}
fn is_ctrl(c: char) -> bool {
    let u = c as u32;
    matches!(u, 0..=8 | 0x0e..=0x1f | 0x7f..=0x84 | 0x86..=0x9f)
}
fn txt_is_text(path: &str, enccompare: bool) -> R<bool> {
    let raw = read_head(path, SNIFF_N + 1)?;
    let trunc = raw.len() > SNIFF_N;
    let mut raw = raw[..raw.len().min(SNIFF_N)].to_vec();
    if raw.is_empty() {
        return Ok(true);
    }
    if enccompare && crate::e2e::marks::py_head(&raw, trunc)?.is_some() {
        return Ok(true);
    }
    let text: String;
    if raw.len() >= 2 && (raw[..2] == [0xff, 0xfe] || raw[..2] == [0xfe, 0xff]) {
        let le = raw[..2] == [0xff, 0xfe];
        let body = &raw[2..];
        let u: Vec<u16> = body.chunks_exact(2).map(|c| if le { u16::from_le_bytes([c[0], c[1]]) } else { u16::from_be_bytes([c[0], c[1]]) }).collect();
        text = char::decode_utf16(u.into_iter()).filter_map(|r| r.ok()).collect();
    } else if raw.contains(&0u8) {
        let ev: Vec<u8> = raw.iter().step_by(2).copied().collect();
        let od: Vec<u8> = raw.iter().skip(1).step_by(2).copied().collect();
        let ne = ev.iter().filter(|&&x| x == 0).count() as f64;
        let no = od.iter().filter(|&&x| x == 0).count() as f64;
        let lev = ev.len() as f64;
        if raw.len() >= 4 && ne.max(no) >= 0.3 * lev && ne.min(no) <= 0.02 * lev {
            let le = no > ne;
            let u: Vec<u16> = raw.chunks_exact(2).map(|c| if le { u16::from_le_bytes([c[0], c[1]]) } else { u16::from_be_bytes([c[0], c[1]]) }).collect();
            text = char::decode_utf16(u.into_iter()).filter_map(|r| r.ok()).collect();
        } else {
            return Ok(false);
        }
    } else {
        if raw.starts_with(&[0xef, 0xbb, 0xbf]) {
            raw.drain(..3);
        }
        let mut got: Option<String> = None;
        'enc: for enc in ["utf-8", "cp949"] {
            for cut in 0..4usize {
                let b: &[u8] = if trunc && cut > 0 { &raw[..raw.len().saturating_sub(cut)] } else { &raw };
                let dec = if enc == "utf-8" {
                    std::str::from_utf8(b).ok().map(|s| s.to_string())
                } else {
                    let (cow, _, bad) = encoding_rs::EUC_KR.decode(b);
                    if bad {
                        None
                    } else {
                        Some(cow.into_owned())
                    }
                };
                if let Some(t) = dec {
                    got = Some(t);
                    break 'enc;
                }
                if !trunc {
                    break;
                }
            }
        }
        match got {
            Some(t) => text = t,
            None => {
                let hi = raw.iter().filter(|&&x| x >= 0x80).count() as f64;
                if hi > 0.3 * raw.len() as f64 {
                    return Ok(false);
                }
                text = raw.iter().map(|&b| b as char).collect();
            }
        }
    }
    let ctrl = text.chars().filter(|c| is_ctrl(*c)).count() as f64;
    let n = text.chars().count().max(1) as f64;
    if ctrl > 0.02 * n {
        return Ok(false);
    }
    Ok(true)
}

pub fn detect(path: &str, hc: &mut Hc) -> R<String> {
    clear_cache();
    detect_inner(path, hc)
}

pub(super) fn detect_attachment(path: &str, bytes: &[u8], hc: &mut Hc) -> R<String> {
    clear_cache();
    store_bytes(path, bytes.to_vec());
    detect_inner(path, hc)
}

fn detect_inner(path: &str, hc: &mut Hc) -> R<String> {
    let head = read_head(path, 4096)?;
    let ext = ext_of(path);
    let ext_or = |d: &str| -> String { if ext.is_empty() { d.to_string() } else { ext.clone() } };
    if head.starts_with(b"%PDF") {
        return Ok("pdf".into());
    }
    if head.starts_with(b"\x89PNG") {
        return Ok("png".into());
    }
    if head.starts_with(b"\xff\xd8\xff") {
        return Ok("jpg".into());
    }
    if head.len() >= 6 && (&head[..6] == b"GIF87a" || &head[..6] == b"GIF89a") {
        return Ok("gif".into());
    }
    if head.starts_with(b"BM") {
        return Ok("bmp".into());
    }
    if head.len() >= 4 && (&head[..4] == b"II*\x00" || &head[..4] == b"MM\x00*") {
        return Ok("tif".into());
    }
    if head.len() >= 12 && &head[..4] == b"RIFF" && &head[8..12] == b"WEBP" {
        return Ok("webp".into());
    }
    if head.starts_with(b"PK") {
        let data = file_bytes(path)?;
        let z = Rc::new(Zip::open(data)?);
        ZIP.with(|c| *c.borrow_mut() = Some((path.to_owned(), z.clone())));
        let mt = if z.has("mimetype") {
            match z.read("mimetype") {
                Ok(b) => String::from_utf8_lossy(&b).trim().to_string(),
                Err(_) => String::new(),
            }
        } else {
            String::new()
        };
        if !mt.is_ascii() {
            bail!("mimetype non-ascii");
        }
        if mt.contains("hwp+zip") || z.has("Contents/header.xml") {
            return Ok("hwpx".into());
        }
        if z.has("word/document.xml") {
            return Ok("docx".into());
        }
        if z.has("ppt/presentation.xml") {
            return Ok("pptx".into());
        }
        if z.has("xl/workbook.xml") {
            return Ok("xlsx".into());
        }
        if mt.starts_with("application/vnd.oasis.opendocument.text") {
            return Ok("odt".into());
        }
        if mt.starts_with("application/vnd.oasis.opendocument.presentation") {
            return Ok("odp".into());
        }
        if mt.starts_with("application/vnd.oasis.opendocument.spreadsheet") {
            return Ok("ods".into());
        }
        if mt == "application/epub+zip" {
            return Ok("epub".into());
        }
        return Ok(ext_or("zip"));
    }
    if head.starts_with(&[0xd0, 0xcf, 0x11, 0xe0, 0xa1, 0xb1, 0x1a, 0xe1]) {
        let data = file_bytes(path)?;
        let bytes = take_bytes(path, data);
        let c = match Cfb::open(bytes) {
            Ok(c) => c,
            Err(_) => bail!("ole open (python olefile decides)"),
        };
        let fmt = c.detect_format()?;
        store_bytes(path, c.take_data());
        return Ok(fmt.map(str::to_owned).unwrap_or_else(|| ext_or("ole")));
    }
    if head.starts_with(b"HWP Document File V3") || (head.len() >= 17 && &head[..17] == b"HWP Document File") {
        return Ok("hwp3".into());
    }
    let mut hb: Vec<u8> = head.clone();
    if hc.on("encfix")? {
        if head.starts_with(&[0xef, 0xbb, 0xbf]) {
            hb = head[3..].to_vec();
        } else if head.len() >= 2 && (head[..2] == [0xff, 0xfe] || head[..2] == [0xfe, 0xff]) {
            bail!("utf-16 head sniff");
        }
    }
    let lead = hb.iter().position(|b| !matches!(b, b' ' | b'\t' | b'\n' | b'\r' | 0x0b | 0x0c)).unwrap_or(hb.len());
    if hb[lead..].starts_with(b"{\\rtf") {
        return Ok("rtf".into());
    }
    let ex = ext.as_str();
    if matches!(ex, "hwp" | "hwpx" | "docx" | "pptx" | "xlsx" | "doc" | "ppt" | "xls" | "odt" | "odp" | "ods" | "epub" | "msg") {
        return Ok("unknown".into());
    }
    let sniff = hc.on("txtsniff")?;
    if sniff && TXT_EXTS.contains(&ex) && !txt_is_text(path, hc.on("enccompare")?)? {
        return Ok("unknown".into());
    }
    if matches!(ex, "htm" | "html" | "xhtml") {
        return Ok("html".into());
    }
    if matches!(ex, "md" | "markdown" | "txt" | "csv" | "tsv" | "eml" | "json" | "xml" | "hml" | "png" | "jpg" | "jpeg" | "tif" | "tiff" | "bmp" | "gif" | "webp") {
        return Ok(match ex {
            "markdown" => "md",
            "jpeg" => "jpg",
            "tiff" => "tif",
            o => o,
        }
        .to_string());
    }
    if sniff && !SNIFF_SKIP.contains(&ex) {
        bail!("content sniff of unknown extension");
    }
    let low = hb.to_ascii_lowercase();
    if memchr::memmem::find(&low, b"<html").is_some() || memchr::memmem::find(&low, b"<!doctype html").is_some() {
        return Ok("html".into());
    }
    Ok(ext_or("unknown"))
}

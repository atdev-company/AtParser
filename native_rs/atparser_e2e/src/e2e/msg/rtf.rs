// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use crate::docmeta2::codecs;
use crate::util::{Bail, R};

const LZ_DICT: &[u8] = b"{\\rtf1\\ansi\\mac\\deff0\\deftab720{\\fonttbl;}{\\f0\\fnil \\froman \\fswiss \\fmodern \\fscript \\fdecor MS Sans SerifSymbol\
Arial\
Times New RomanCourier{\\colortbl\\red0\\green0\\blue0\r\n\\par \\pard\\plain\\f0\\fs20\\b\\i\\u\\tab\\tx";

pub fn decompress(data: &[u8]) -> Option<Vec<u8>> {
    if data.len() < 16 {
        return None;
    }
    let u = |o: usize| u32::from_le_bytes(data[o..o + 4].try_into().unwrap());
    let (csize, rsize, magic) = (u(0) as usize, u(4) as usize, u(8));
    let body = &data[16..];
    if magic == 0x414C454D {
        return Some(body[..rsize.min(body.len())].to_vec());
    }
    if magic != 0x75465A4C {
        return None;
    }
    let mut buf = [0u8; 4096];
    buf[..LZ_DICT.len()].copy_from_slice(LZ_DICT);
    let mut wp = LZ_DICT.len();
    let mut out: Vec<u8> = Vec::with_capacity(rsize.min(1 << 24));
    let blen = body.len();
    let mut i = 0usize;
    let end = blen.min(csize.saturating_sub(12));
    let mut olen = 0usize;
    while i < end && olen < rsize {
        let ctl = body[i];
        i += 1;
        for bit in 0..8 {
            if i >= end || olen >= rsize {
                break;
            }
            if ctl & (1 << bit) != 0 {
                if i + 1 >= blen {
                    return Some(out);
                }
                let r = ((body[i] as usize) << 8) | body[i + 1] as usize;
                i += 2;
                let (off, ln) = (r >> 4, (r & 15) + 2);
                if off == wp {
                    return Some(out);
                }
                for k in 0..ln {
                    let c = buf[(off + k) & 4095];
                    out.push(c);
                    buf[wp] = c;
                    wp = (wp + 1) & 4095;
                }
                olen += ln;
            } else {
                let c = body[i];
                i += 1;
                out.push(c);
                buf[wp] = c;
                wp = (wp + 1) & 4095;
                olen += 1;
            }
        }
    }
    Some(out)
}

const SKIP: &[&str] = &[
    "fonttbl", "colortbl", "stylesheet", "info", "pict", "object", "header", "footer", "themedata", "colorschememapping", "datastore", "latentstyles", "listtable", "listoverridetable", "rsidtbl", "generator",
    "mhtmltag",
];
fn rtf_char(w: &str) -> Option<&'static str> {
    Some(match w {
        "lquote" => "\u{2018}",
        "rquote" => "\u{2019}",
        "ldblquote" => "\u{201c}",
        "rdblquote" => "\u{201d}",
        "bullet" => "\u{2022}",
        "endash" => "\u{2013}",
        "emdash" => "\u{2014}",
        "tab" => "\t",
        "emspace" => " ",
        "enspace" => " ",
        _ => return None,
    })
}

fn is_ws(c: u8) -> bool {
    matches!(c, b' ' | b'\t' | b'\n' | b'\r' | 0x0c | 0x0b)
}

enum Cp {
    Named(&'static str),
}

pub fn to_html(rtf: &[u8]) -> R<Option<String>> {
    let head = &rtf[..rtf.len().min(600)];
    if !head.windows(9).any(|w| w == b"\\fromhtml") {
        return Ok(None);
    }
    let mut cp = Cp::Named("cp1252");
    if let Some(p) = head.windows(8).position(|w| w == b"\\ansicpg") {
        let mut j = p + 8;
        let s = j;
        while j < head.len() && head[j].is_ascii_digit() {
            j += 1;
        }
        if j > s {
            let num = std::str::from_utf8(&head[s..j]).unwrap();
            cp = match super::codec::lookup(&format!("cp{}", num))? {
                Some(n) => Cp::Named(n),
                None => Cp::Named("cp1252"),
            };
            if let Cp::Named(n) = &cp {
                super::codec::get(n)?;
            }
        }
    }
    let n = rtf.len();
    let mut out = String::with_capacity(n / 2);
    let mut pend: Vec<u8> = Vec::new();
    let mut stack: Vec<(bool, bool, bool, i64)> = Vec::new();
    let (mut htmlrtf, mut tag, mut skip, mut uc) = (false, false, false, 1i64);
    let mut i = 0usize;
    let mut skip_chars: i64 = 0;

    fn flush(out: &mut String, pend: &mut Vec<u8>, cp: &Cp) -> R<()> {
        if pend.is_empty() {
            return Ok(());
        }
        let Cp::Named(n) = cp;
        out.push_str(&super::codec::replace(n, pend)?);
        pend.clear();
        Ok(())
    }

    while i < n {
        let c = rtf[i];
        if c == b'{' {
            stack.push((htmlrtf, tag, skip, uc));
            i += 1;
            if rtf.get(i) == Some(&b'\\') && rtf.get(i + 1) == Some(&b'*') {
                let lim = n.min(i + 40);
                let mut j = i + 2;
                while j < lim && is_ws(rtf[j]) {
                    j += 1;
                }
                let mut hit: Option<(usize, usize)> = None;
                if j < lim && rtf[j] == b'\\' {
                    let s = j + 1;
                    let mut k = s;
                    while k < lim && rtf[k].is_ascii_lowercase() {
                        k += 1;
                    }
                    if k > s {
                        hit = Some((s, k));
                    }
                }
                match hit {
                    Some((s, k)) if rtf[s..k].starts_with(b"htmltag") => {
                        tag = true;
                        i = k;
                        let mut j = i;
                        if j < n && rtf[j] == b'-' {
                            j += 1;
                        }
                        while j < n && rtf[j].is_ascii_digit() {
                            j += 1;
                        }
                        i = j;
                        if rtf.get(i) == Some(&b' ') {
                            i += 1;
                        }
                    }
                    _ => skip = true,
                }
            } else {
                let lim = n.min(i + 30);
                if i < lim && rtf[i] == b'\\' {
                    let s = i + 1;
                    let mut k = s;
                    while k < lim && rtf[k].is_ascii_lowercase() {
                        k += 1;
                    }
                    if k > s && SKIP.contains(&std::str::from_utf8(&rtf[s..k]).unwrap()) {
                        skip = true;
                    }
                }
            }
        } else if c == b'}' {
            if let Some(s) = stack.pop() {
                htmlrtf = s.0;
                tag = s.1;
                skip = s.2;
                uc = s.3;
            }
            i += 1;
        } else if c == b'\\' {
            let nx = rtf.get(i + 1).copied();
            let emitting = !skip && (!htmlrtf || tag);
            match nx {
                Some(b'\\') | Some(b'{') | Some(b'}') => {
                    if emitting {
                        flush(&mut out, &mut pend, &cp)?;
                        out.push(nx.unwrap() as char);
                    }
                    i += 2;
                }
                Some(b'\'') => {
                    if emitting && skip_chars == 0 {
                        let v = if i + 4 <= n && rtf[i + 2].is_ascii_hexdigit() && rtf[i + 3].is_ascii_hexdigit() {
                            u8::from_str_radix(std::str::from_utf8(&rtf[i + 2..i + 4]).unwrap(), 16).unwrap()
                        } else {
                            63
                        };
                        pend.push(v);
                    } else if skip_chars != 0 {
                        skip_chars -= 1;
                    }
                    i += 4;
                }
                Some(b'~') | Some(b'-') | Some(b'_') => {
                    if emitting {
                        flush(&mut out, &mut pend, &cp)?;
                        if nx == Some(b'~') {
                            out.push('\u{a0}');
                        }
                    }
                    i += 2;
                }
                Some(b'\r') | Some(b'\n') => i += 2,
                _ => {
                    let lim = n.min(i + 40);
                    let s = i + 1;
                    let mut k = s;
                    while k < lim && rtf[k].is_ascii_alphabetic() {
                        k += 1;
                    }
                    if k == s {
                        i += 2;
                        continue;
                    }
                    let w = std::str::from_utf8(&rtf[s..k]).unwrap();
                    let mut p: Option<(usize, usize)> = None;
                    let mut j = k;
                    if j < lim && rtf[j] == b'-' {
                        j += 1;
                    }
                    let ds = j;
                    while j < lim && rtf[j].is_ascii_digit() {
                        j += 1;
                    }
                    if j > ds {
                        p = Some((k, j));
                        k = j;
                    }
                    if k < lim && rtf[k] == b' ' {
                        k += 1;
                    }
                    i = k;
                    let pval: Option<i64> = match p {
                        Some((a, b)) => {
                            let t = std::str::from_utf8(&rtf[a..b]).unwrap();
                            Some(t.parse::<i64>().unwrap_or(if t.starts_with('-') { i64::MIN } else { i64::MAX }))
                        }
                        None => None,
                    };
                    if w == "htmlrtf" {
                        htmlrtf = pval.is_none() || pval != Some(0);
                    } else if w == "uc" && pval.is_some() {
                        uc = pval.unwrap();
                        if uc < 0 {
                            return Err(Bail("rtf negative uc".into()));
                        }
                    } else if w == "u" && pval.is_some() {
                        if emitting {
                            flush(&mut out, &mut pend, &cp)?;
                            let v = pval.unwrap();
                            let cpnt = if v < 0 { v.saturating_add(65536) } else { v };
                            if cpnt < 0 || cpnt > 0x10FFFF {
                                return Ok(None);
                            }
                            match char::from_u32(cpnt as u32) {
                                Some(ch) => out.push(ch),
                                None => return Err(Bail("rtf lone surrogate".into())),
                            }
                        }
                        skip_chars = uc;
                    } else if (w == "par" || w == "line") && emitting && !tag {
                        flush(&mut out, &mut pend, &cp)?;
                        out.push('\n');
                    } else if emitting {
                        if let Some(r) = rtf_char(w) {
                            flush(&mut out, &mut pend, &cp)?;
                            out.push_str(r);
                        }
                    }
                }
            }
        } else if c == b'\r' || c == b'\n' {
            i += 1;
        } else {
            let mut j = i;
            while j < n && !matches!(rtf[j], b'{' | b'}' | b'\\' | b'\r' | b'\n') {
                j += 1;
            }
            let mut run = &rtf[i..j];
            i = j;
            if skip_chars != 0 {
                let k = (skip_chars.max(0) as usize).min(run.len());
                skip_chars -= k as i64;
                run = &run[k..];
            }
            if !run.is_empty() && !skip && (!htmlrtf || tag) {
                pend.extend_from_slice(run);
            }
        }
    }
    flush(&mut out, &mut pend, &cp)?;
    Ok(Some(out))
}

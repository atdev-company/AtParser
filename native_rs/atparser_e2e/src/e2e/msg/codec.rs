// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use super::cptab::*;
use crate::util::{Bail, R};

fn normalize(label: &str) -> Option<String> {
    let mut out = String::new();
    let mut punct = false;
    for c in label.chars() {
        if !c.is_ascii() {
            return None;
        }
        if c.is_ascii_alphanumeric() || c == '.' {
            if punct && !out.is_empty() {
                out.push('_');
            }
            out.push(c);
            punct = false;
        } else {
            punct = true;
        }
    }
    Some(out)
}
pub fn lookup(label: &str) -> R<Option<&'static str>> {
    let l = label.to_ascii_lowercase().replace(' ', "-");
    let n = match normalize(&l) {
        Some(n) => n,
        None => return Err(Bail("codec label non-ascii".into())),
    };
    let find = |k: &str| LOOKUP.binary_search_by(|e| e.0.cmp(k)).ok().map(|i| LOOKUP[i].1);
    Ok(find(&n).or_else(|| find(&n.replace('.', "_"))))
}
pub enum C {
    Sb(&'static [u16; 256]),
    Utf8,
    Mb(&'static encoding_rs::Encoding),
    Db(&'static ([u32; 256], [u32; 126 * 191])),
}
pub fn get(name: &str) -> R<C> {
    if name == "utf-8" {
        return Ok(C::Utf8);
    }
    if let Some(t) = SB.iter().chain(SB2.iter()).find(|e| e.0 == name) {
        return Ok(C::Sb(&t.1));
    }
    match name {
        "cp932" => return Ok(C::Db(&DB_CP932)),
        "gbk" => return Ok(C::Db(&DB_GBK)),
        "cp950" => return Ok(C::Db(&DB_CP950)),
        "big5hkscs" => return Ok(C::Db(&DB_BIG5HKSCS)),
        _ => {}
    }
    Ok(C::Mb(match name {
        "cp949" => encoding_rs::EUC_KR,
        "gb18030" => encoding_rs::GB18030,
        _ => return Err(Bail(format!("codec {}", name))),
    }))
}
pub fn strict(name: &str, b: &[u8]) -> R<Option<String>> {
    Ok(match get(name)? {
        C::Utf8 => std::str::from_utf8(b).ok().map(|s| s.to_string()),
        C::Sb(t) => {
            let mut s = String::with_capacity(b.len());
            for &x in b {
                let u = t[x as usize];
                if u == 0xFFFE {
                    return Ok(None);
                }
                s.push(char::from_u32(u as u32).unwrap_or('\u{fffd}'));
            }
            Some(s)
        }
        C::Db(t) => {
            let mut s = String::with_capacity(b.len());
            let mut i = 0;
            while i < b.len() {
                let x = b[i];
                let one = t.0[x as usize];
                let mut pr = 0xFFFF_FFFFu32;
                if x >= 0x81 && x != 0xFF && i + 1 < b.len() && b[i + 1] >= 0x40 && b[i + 1] != 0xFF {
                    pr = t.1[(x as usize - 0x81) * 191 + (b[i + 1] as usize - 0x40)];
                }
                if pr != 0xFFFF_FFFF {
                    if pr >= 0x4000_0000 {
                        s.push_str(DB_EXTRA[(pr - 0x4000_0000) as usize]);
                    } else {
                        s.push(char::from_u32(pr).unwrap_or('\u{fffd}'));
                    }
                    i += 2;
                } else if one != 0xFFFF_FFFF {
                    s.push(char::from_u32(one).unwrap_or('\u{fffd}'));
                    i += 1;
                } else {
                    return Ok(None);
                }
            }
            Some(s)
        }
        C::Mb(e) => {
            if !mb_verified(name) {
                return Err(Bail(format!("codec {} unverified", name)));
            }
            if name == "gb18030" {
                const BADP: [[u8; 2]; 20] = [[0xa3, 0xa0], [0xa6, 0xd9], [0xa6, 0xda], [0xa6, 0xdb], [0xa6, 0xdc], [0xa6, 0xdd], [0xa6, 0xde], [0xa6, 0xdf], [0xa6, 0xec], [0xa6, 0xed], [0xa6, 0xf3], [0xa8, 0xbc], [0xfe, 0x59], [0xfe, 0x61], [0xfe, 0x66], [0xfe, 0x67], [0xfe, 0x6d], [0xfe, 0x7e], [0xfe, 0x90], [0xfe, 0xa0]];
                if b.iter().any(|&x| x == 0x80 || x == 0xFF) || b.windows(2).any(|w| BADP.contains(&[w[0], w[1]])) || b.windows(4).any(|w| w == [0x81, 0x35, 0xf4, 0x37]) {
                    return Err(Bail("gb18030 differing sequence".into()));
                }
            }
            e.decode_without_bom_handling_and_without_replacement(b).map(|c| c.into_owned())
        }
    })
}
pub fn replace(name: &str, b: &[u8]) -> R<String> {
    match get(name)? {
        C::Utf8 => Ok(String::from_utf8_lossy(b).into_owned()),
        C::Sb(t) => Ok(b.iter().map(|&x| if t[x as usize] == 0xFFFE { '\u{fffd}' } else { char::from_u32(t[x as usize] as u32).unwrap_or('\u{fffd}') }).collect()),
        C::Mb(_) | C::Db(_) => match strict(name, b)? {
            Some(s) => Ok(s),
            None => Err(Bail("codec replace on invalid multibyte".into())),
        },
    }
}
fn mb_verified(name: &str) -> bool {
    matches!(name, "cp949" | "gb18030")
}

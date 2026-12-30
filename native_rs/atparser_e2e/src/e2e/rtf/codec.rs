// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use super::codec_tab::*;

#[derive(Clone, Copy)]
pub enum Cdc {
    Missing,
    Utf8,
    S(&'static [u32; 256], bool),
    M(&'static Multi, bool),
}

pub fn lookup(name: &str) -> Cdc {
    let canon = match ALIAS.binary_search_by(|e| e.0.cmp(name)) {
        Ok(i) => ALIAS[i].1,
        Err(_) => return Cdc::Missing,
    };
    if canon == "utf-8" {
        return Cdc::Utf8;
    }
    if let Some(e) = SINGLE.iter().find(|e| e.0 == canon) {
        let ok = (0..128).all(|b| e.1[b] == b as u32);
        return Cdc::S(&e.1, ok);
    }
    if let Some(m) = MULTI.iter().find(|m| m.name == canon) {
        let ok = (0..128).all(|b| m.single[b] == b as u32);
        return Cdc::M(m, ok);
    }
    Cdc::Missing
}

pub fn decode(c: Cdc, b: &[u8], out: &mut String) -> Result<(), ()> {
    match c {
        Cdc::Missing => Err(()),
        Cdc::Utf8 => match std::str::from_utf8(b) {
            Ok(s) => {
                out.push_str(s);
                Ok(())
            }
            Err(_) => Err(()),
        },
        Cdc::S(t, ascii_ok) => {
            if ascii_ok && b.is_ascii() {
                out.push_str(unsafe { std::str::from_utf8_unchecked(b) });
                return Ok(());
            }
            let n0 = out.len();
            for &x in b {
                let v = t[x as usize];
                if v == INV {
                    out.truncate(n0);
                    return Err(());
                }
                out.push(char::from_u32(v).ok_or(())?);
            }
            Ok(())
        }
        Cdc::M(m, ascii_ok) => {
            if ascii_ok && b.is_ascii() {
                out.push_str(unsafe { std::str::from_utf8_unchecked(b) });
                return Ok(());
            }
            let n0 = out.len();
            let mut i = 0;
            while i < b.len() {
                let x = b[i];
                let v = m.single[x as usize];
                if v != INV {
                    out.push(char::from_u32(v).ok_or(())?);
                    i += 1;
                    continue;
                }
                if (0x81..=0xFE).contains(&x) && i + 1 < b.len() {
                    let u = m.pairs[(x as usize - 0x81) * 256 + b[i + 1] as usize];
                    if u != 0 {
                        out.push(char::from_u32(u as u32).ok_or(())?);
                        i += 2;
                        continue;
                    }
                }
                out.truncate(n0);
                return Err(());
            }
            Ok(())
        }
    }
}

pub fn decode_cp1252_replace(b: &[u8], out: &mut String) {
    static T: std::sync::OnceLock<Cdc> = std::sync::OnceLock::new();
    let c = *T.get_or_init(|| lookup("cp1252"));
    if let Cdc::S(t, _) = c {
        for &x in b {
            let v = t[x as usize];
            out.push(if v == INV { '\u{fffd}' } else { char::from_u32(v).unwrap_or('\u{fffd}') });
        }
    }
}

pub fn is_cp1252(name: &str) -> bool {
    name == "cp1252"
}

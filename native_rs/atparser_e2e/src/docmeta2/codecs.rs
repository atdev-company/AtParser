// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
pub fn utf16(b: &[u8], le: bool) -> String {
    let n = b.len() / 2;
    let mut u: Vec<u16> = Vec::with_capacity(n + 1);
    for i in 0..n {
        let p = [b[2 * i], b[2 * i + 1]];
        u.push(if le { u16::from_le_bytes(p) } else { u16::from_be_bytes(p) });
    }
    let mut s = String::from_utf16_lossy(&u);
    if b.len() % 2 == 1 {
        s.push('\u{fffd}');
    }
    s
}
const CP1252_HI: [u32; 32] = [
    0x20AC, 0, 0x201A, 0x0192, 0x201E, 0x2026, 0x2020, 0x2021, 0x02C6, 0x2030, 0x0160, 0x2039, 0x0152, 0, 0x017D, 0, 0, 0x2018, 0x2019, 0x201C, 0x201D, 0x2022, 0x2013, 0x2014, 0x02DC, 0x2122, 0x0161, 0x203A,
    0x0153, 0, 0x017E, 0x0178,
];
pub fn cp1252(b: &[u8]) -> Option<String> {
    let mut s = String::with_capacity(b.len());
    for &c in b {
        if (0x80..0xA0).contains(&c) {
            let u = CP1252_HI[(c - 0x80) as usize];
            if u == 0 {
                return None;
            }
            s.push(char::from_u32(u).unwrap());
        } else {
            s.push(c as char);
        }
    }
    Some(s)
}
pub fn latin1(b: &[u8]) -> String {
    b.iter().map(|&c| c as char).collect()
}
pub fn cp949(b: &[u8]) -> Option<String> {
    encoding_rs::EUC_KR.decode_without_bom_handling_and_without_replacement(b).map(|c| c.into_owned())
}
pub fn by_name(name: &str, b: &[u8]) -> Option<Option<String>> {
    let enc = match name {
        "cp949" => encoding_rs::EUC_KR,
        "cp932" => encoding_rs::SHIFT_JIS,
        "gbk" => encoding_rs::GBK,
        "big5" => encoding_rs::BIG5,
        "cp1250" => encoding_rs::WINDOWS_1250,
        "cp1251" => encoding_rs::WINDOWS_1251,
        _ => return None,
    };
    Some(enc.decode_without_bom_handling_and_without_replacement(b).map(|c| c.into_owned()))
}

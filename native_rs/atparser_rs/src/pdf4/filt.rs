// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-FileCopyrightText: Copyright (c) 2004-2016 Yusuke Shinyama
// SPDX-FileCopyrightText: Copyright (c) 2015 Jeremy Singer-Vine
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0 AND MIT
// Derived from pdfminer.six (MIT, (c) Yusuke Shinyama) and pdfplumber (MIT, (c) Jeremy Singer-Vine), translated to Rust. See THIRD_PARTY_NOTICES.
use super::obj::*;

pub fn flate(data: &[u8]) -> R<Vec<u8>> {
    match miniz_oxide::inflate::decompress_to_vec_zlib_with_limit(data, 1usize << 31) {
        Ok(v) => Ok(v),
        Err(_) => bl("zlib error"),
    }
}

fn paeth(left: i64, above: i64, upper_left: i64) -> i64 {
    let p = left + above - upper_left;
    let pa = (p - left).abs();
    let pb = (p - above).abs();
    let pc = (p - upper_left).abs();
    if pa <= pb && pa <= pc {
        left
    } else if pb <= pc {
        above
    } else {
        upper_left
    }
}

pub fn tiff_predictor(colors: i64, columns: i64, bpc: i64, data: &[u8]) -> R<Vec<u8>> {
    if bpc != 8 {
        return bl("tiff bpc");
    }
    if colors < 0 || columns < 0 {
        return bl("tiff params");
    }
    let bpp = colors as usize;
    let nbytes = columns as usize * bpp;
    if nbytes == 0 {
        return bl("tiff nbytes 0");
    }
    let mut buf: Vec<u8> = vec![];
    let mut sl = 0;
    while sl < data.len() {
        let mut raw: Vec<u8> = Vec::with_capacity(nbytes);
        for i in 0..nbytes {
            let mut nv = match data.get(sl + i) {
                Some(&v) => v as u32,
                None => return bl("tiff IndexError"),
            };
            if i >= bpp {
                nv += raw[i - bpp] as u32;
                nv %= 256;
            }
            raw.push(nv as u8);
        }
        buf.extend_from_slice(&raw);
        sl += nbytes;
    }
    Ok(buf)
}

pub fn png_predictor(colors: i64, columns: i64, bpc: i64, data: &[u8]) -> R<Vec<u8>> {
    if bpc != 8 && bpc != 1 {
        return bl("png bpc");
    }
    if colors < 0 || columns < 0 {
        return bl("png params");
    }
    let nbytes = (colors * columns * bpc / 8) as usize;
    let bpp = (colors * bpc / 8) as usize;
    let mut buf: Vec<u8> = vec![];
    let mut line_above: Vec<u8> = vec![0; columns as usize];
    let step = nbytes + 1;
    let mut si = 0usize;
    while si < data.len() {
        let ft = data[si];
        let enc = &data[(si + 1).min(data.len())..(si + 1 + nbytes).min(data.len())];
        let mut raw: Vec<u8> = vec![];
        match ft {
            0 => raw.extend_from_slice(enc),
            1 => {
                for (j, &sx) in enc.iter().enumerate() {
                    let rb = if j < bpp { 0 } else { raw[j - bpp] as u32 };
                    raw.push(((sx as u32 + rb) & 255) as u8);
                }
            }
            2 => {
                for (&ux, &px) in enc.iter().zip(line_above.iter()) {
                    raw.push(((ux as u32 + px as u32) & 255) as u8);
                }
            }
            3 => {
                for (j, &ax) in enc.iter().enumerate() {
                    let rb = if j < bpp { 0 } else { raw[j - bpp] as u32 };
                    let px = match line_above.get(j) {
                        Some(&v) => v as u32,
                        None => return bl("png IndexError"),
                    };
                    raw.push(((ax as u32 + (rb + px) / 2) & 255) as u8);
                }
            }
            4 => {
                for (j, &px_) in enc.iter().enumerate() {
                    let (rb, pb) = if j < bpp {
                        (0i64, 0i64)
                    } else {
                        let pb = match line_above.get(j - bpp) {
                            Some(&v) => v as i64,
                            None => return bl("png IndexError"),
                        };
                        (raw[j - bpp] as i64, pb)
                    };
                    let up = match line_above.get(j) {
                        Some(&v) => v as i64,
                        None => return bl("png IndexError"),
                    };
                    let p = paeth(rb, up, pb);
                    raw.push((((px_ as i64) + p) & 255) as u8);
                }
            }
            _ => return bl("png filter type"),
        }
        buf.extend_from_slice(&raw);
        line_above = raw;
        si += step;
    }
    Ok(buf)
}

pub fn asciihex(data: &[u8]) -> R<Vec<u8>> {
    let mut d: Vec<u8> = data.iter().copied().filter(|&c| !super::lex::is_space(c)).collect();
    if let Some(idx) = d.iter().position(|&c| c == b'>') {
        d.truncate(idx);
        if idx % 2 == 1 {
            d.push(b'0');
        }
    }
    if d.len() % 2 == 1 {
        return bl("odd hex");
    }
    let mut out = Vec::with_capacity(d.len() / 2);
    for ch in d.chunks(2) {
        if !(ch[0].is_ascii_hexdigit() && ch[1].is_ascii_hexdigit()) {
            return bl("non-hex");
        }
        out.push(u8::from_str_radix(std::str::from_utf8(ch).unwrap(), 16).unwrap());
    }
    Ok(out)
}

pub fn runlength(data: &[u8]) -> R<Vec<u8>> {
    let mut out = vec![];
    let mut i = 0usize;
    loop {
        let length = if i < data.len() { data[i] } else { 128 };
        i += 1;
        if length == 128 {
            break;
        }
        if length < 128 {
            for _ in 0..(length as usize + 1) {
                match data.get(i) {
                    Some(&v) => out.push(v),
                    None => return bl("rl StopIteration"),
                }
                i += 1;
            }
        }
        if length > 128 {
            match data.get(i) {
                Some(&v) => {
                    for _ in 0..(257 - length as usize) {
                        out.push(v);
                    }
                }
                None => return bl("rl StopIteration"),
            }
            i += 1;
        }
    }
    Ok(out)
}

pub fn ascii85(data: &[u8]) -> R<Vec<u8>> {
    let sp = super::lex::is_space;
    let mut a = 0;
    let n = data.len();
    let mut i = 0;
    while i < n && sp(data[i]) {
        i += 1;
    }
    let mut j = i;
    if j < n && data[j] == b'<' {
        j += 1;
    }
    while j < n && sp(data[j]) {
        j += 1;
    }
    if j < n && data[j] == b'~' {
        j += 1;
        while j < n && sp(data[j]) {
            j += 1;
        }
        a = j;
    }
    let mut b = n;
    {
        let mut k = n;
        while k > 0 && sp(data[k - 1]) {
            k -= 1;
        }
        let mut k2 = k;
        if k2 > 0 && data[k2 - 1] == b'>' {
            k2 -= 1;
        }
        while k2 > 0 && sp(data[k2 - 1]) {
            k2 -= 1;
        }
        if k2 > 0 && data[k2 - 1] == b'~' {
            let mut k3 = k2 - 1;
            while k3 > 0 && sp(data[k3 - 1]) {
                k3 -= 1;
            }
            b = k3.max(a);
        } else if k < n && false {
            b = k;
        }
    }
    let body = &data[a..b];
    let mut out = vec![];
    let mut grp = [0u8; 5];
    let mut ng = 0;
    for &c in body {
        if sp(c) {
            continue;
        }
        if !(b'!'..=b'u').contains(&c) {
            return bl("a85 char");
        }
        grp[ng] = c - b'!';
        ng += 1;
        if ng == 5 {
            let mut v: u64 = 0;
            for g in grp.iter() {
                v = v * 85 + *g as u64;
            }
            if v > 0xffff_ffff {
                return bl("a85 overflow");
            }
            out.extend_from_slice(&(v as u32).to_be_bytes());
            ng = 0;
        }
    }
    if ng == 1 {
        return bl("a85 trailing 1");
    }
    if ng > 1 {
        for k in ng..5 {
            grp[k] = 84;
        }
        let mut v: u64 = 0;
        for g in grp.iter() {
            v = v * 85 + *g as u64;
        }
        if v > 0xffff_ffff {
            return bl("a85 overflow");
        }
        let bytes = (v as u32).to_be_bytes();
        out.extend_from_slice(&bytes[..ng - 1]);
    }
    Ok(out)
}

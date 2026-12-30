// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use crate::bail;
use crate::util::R;
use crate::zipr::Zip;
use std::os::unix::fs::FileExt;
use std::rc::Rc;

fn wanted(name: &str, csize: usize) -> bool {
    csize <= 8 * 1024 * 1024 && (name == "mimetype" || name.ends_with(".xml") || name.ends_with(".rels") || name.ends_with(".hpf") || name.ends_with(".xml.rels"))
}

pub fn open_lazy_odf(path: &str) -> R<Zip> {
    let f = match std::fs::File::open(path) {
        Ok(f) => f,
        Err(_) => bail!("io"),
    };
    let n = match f.metadata() {
        Ok(m) => m.len() as usize,
        Err(_) => bail!("io"),
    };
    if n < 22 {
        bail!("zip-short");
    }
    if n <= 256 * 1024 {
        let mut buf = vec![0u8; n];
        if f.read_exact_at(&mut buf, 0).is_err() {
            bail!("io");
        }
        return Zip::open(Rc::new(buf));
    }
    let mut buf = vec![0u8; n];
    let tail0 = n.saturating_sub(65535 + 22);
    if f.read_exact_at(&mut buf[tail0..], tail0 as u64).is_err() {
        bail!("io");
    }
    let mut pos = None;
    let mut i = n - 22;
    loop {
        if &buf[i..i + 4] == b"PK\x05\x06" {
            pos = Some(i);
            break;
        }
        if i == tail0 {
            break;
        }
        i -= 1;
    }
    let e = match pos {
        Some(p) => p,
        None => bail!("zip-noeocd"),
    };
    let cdsize = u32::from_le_bytes([buf[e + 12], buf[e + 13], buf[e + 14], buf[e + 15]]) as usize;
    let cdoff = u32::from_le_bytes([buf[e + 16], buf[e + 17], buf[e + 18], buf[e + 19]]) as usize;
    if cdoff.checked_add(cdsize) != Some(e) {
        bail!("zip-concat");
    }
    if cdoff < tail0 && f.read_exact_at(&mut buf[cdoff..tail0], cdoff as u64).is_err() {
        bail!("io");
    }
    let mut z = Zip::open(Rc::new(buf))?;
    let mut offs: Vec<usize> = z.entries.iter().map(|x| x.off).collect();
    offs.sort_unstable();
    let regions: Vec<(usize, usize)> = z.entries.iter().filter(|en| wanted(&en.name, en.csize)).map(|en| (en.off, en.end_off)).collect();
    let data = match Rc::get_mut(&mut z.data) {
        Some(d) => d,
        None => bail!("zip-rc"),
    };
    let mut regions = regions;
    regions.sort_unstable();
    let mut k = 0;
    while k < regions.len() {
        let (a, mut b) = regions[k];
        k += 1;
        while k < regions.len() && regions[k].0 <= b {
            b = b.max(regions[k].1);
            k += 1;
        }
        if b > data.len() || a > b {
            bail!("zip-region");
        }
        if f.read_exact_at(&mut data[a..b], a as u64).is_err() {
            bail!("io");
        }
    }
    let _ = offs;
    Ok(z)
}

// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use crate::bail;
use crate::util::R;
use std::collections::HashMap;

pub struct Entry {
    pub name: String,
    pub method: u16,
    pub flag: u16,
    pub crc: u32,
    pub csize: usize,
    pub usize_: usize,
    pub off: usize,
    pub end_off: usize,
}
pub struct Zip {
    pub data: std::rc::Rc<Vec<u8>>,
    pub entries: Vec<Entry>,
    pub idx: HashMap<String, usize>,
    pub mem: Option<Vec<Vec<u8>>>,
}
fn u16le(b: &[u8], o: usize) -> u16 {
    u16::from_le_bytes([b[o], b[o + 1]])
}
fn u32le(b: &[u8], o: usize) -> u32 {
    u32::from_le_bytes([b[o], b[o + 1], b[o + 2], b[o + 3]])
}
impl Zip {
    pub fn open(data: std::rc::Rc<Vec<u8>>) -> R<Zip> {
        let n = data.len();
        if n < 22 {
            bail!("zip-short");
        }
        let lo = n.saturating_sub(65535 + 22);
        let mut pos = None;
        let mut i = n - 22;
        loop {
            if &data[i..i + 4] == b"PK\x05\x06" {
                pos = Some(i);
                break;
            }
            if i == lo {
                break;
            }
            i -= 1;
        }
        let e = match pos {
            Some(p) => p,
            None => bail!("zip-noeocd"),
        };
        let disk = u16le(&data, e + 4);
        let cdisk = u16le(&data, e + 6);
        let nthis = u16le(&data, e + 8) as usize;
        let ntot = u16le(&data, e + 10) as usize;
        let cdsize = u32le(&data, e + 12) as usize;
        let cdoff = u32le(&data, e + 16) as usize;
        let clen = u16le(&data, e + 20) as usize;
        if e + 22 > n {
            bail!("zip-trailing");
        }
        if disk != 0 || cdisk != 0 || nthis != ntot {
            bail!("zip-multidisk");
        }
        if ntot == 0xffff || cdsize == 0xffffffff || cdoff == 0xffffffff {
            bail!("zip-zip64");
        }
        if e >= 20 && &data[e - 20..e - 16] == b"PK\x06\x07" {
            bail!("zip-zip64loc");
        }
        if cdoff.checked_add(cdsize) != Some(e) {
            bail!("zip-concat");
        }
        let mut entries = Vec::with_capacity(ntot);
        let mut p = cdoff;
        for _ in 0..ntot {
            if p + 46 > e || &data[p..p + 4] != b"PK\x01\x02" {
                bail!("zip-cdhdr");
            }
            if data[p + 6] > 63 {
                bail!("zip-version");
            }
            let flag = u16le(&data, p + 8);
            let method = u16le(&data, p + 10);
            let crc = u32le(&data, p + 16);
            let csize = u32le(&data, p + 20);
            let usz = u32le(&data, p + 24);
            let nl = u16le(&data, p + 28) as usize;
            let el = u16le(&data, p + 30) as usize;
            let cl = u16le(&data, p + 32) as usize;
            let off = u32le(&data, p + 42);
            if csize == 0xffffffff || usz == 0xffffffff || off == 0xffffffff {
                bail!("zip-zip64");
            }
            if p + 46 + nl + el + cl > e {
                bail!("zip-cdlen");
            }
            {
                let ex = &data[p + 46 + nl..p + 46 + nl + el];
                let mut q = 0;
                while q < ex.len() {
                    if q + 4 > ex.len() {
                        bail!("zip-extra");
                    }
                    let id = u16le(ex, q);
                    let l = u16le(ex, q + 2) as usize;
                    if q + 4 + l > ex.len() {
                        bail!("zip-extra");
                    }
                    if id == 0x0001 || id == 0x7075 || id == 0x6375 {
                        bail!("zip-extra-id");
                    }
                    q += 4 + l;
                }
            }
            let nb = &data[p + 46..p + 46 + nl];
            let name = if flag & 0x800 != 0 {
                match std::str::from_utf8(nb) {
                    Ok(s) if !s.chars().any(|c| c == '\0' || c == '\\') => s.to_string(),
                    Ok(_) => bail!("zip-name-special"),
                    Err(_) => bail!("zip-name"),
                }
            } else {
                if !nb.iter().all(|&c| (0x20..0x7f).contains(&c)) {
                    bail!("zip-name-cp437");
                }
                String::from_utf8_lossy(nb).into_owned()
            };
            entries.push(Entry { name, method, flag, crc, csize: csize as usize, usize_: usz as usize, off: off as usize, end_off: 0 });
            p += 46 + nl + el + cl;
        }
        if p != e {
            bail!("zip-cdextra");
        }
        let mut idx = HashMap::new();
        for (k, en) in entries.iter().enumerate() {
            if idx.insert(en.name.clone(), k).is_some() {
                bail!("zip-dupname");
            }
            if en.off >= cdoff {
                bail!("zip-offset");
            }
        }
        let mut offs: Vec<usize> = entries.iter().map(|x| x.off).collect();
        offs.sort_unstable();
        if offs.windows(2).any(|w| w[0] == w[1]) {
            bail!("zip-dupoff");
        }
        for en in entries.iter_mut() {
            let i = offs.binary_search(&en.off).unwrap();
            en.end_off = if i + 1 < offs.len() { offs[i + 1] } else { cdoff };
        }
        Ok(Zip { data, entries, idx, mem: None })
    }
    pub fn from_parts(parts: Vec<(String, Vec<u8>)>) -> Zip {
        let mut entries = Vec::with_capacity(parts.len());
        let mut idx = HashMap::with_capacity(parts.len());
        let mut mem = Vec::with_capacity(parts.len());
        for (k, (n, b)) in parts.into_iter().enumerate() {
            entries.push(Entry { name: n.clone(), method: 0, flag: 0, crc: 0, csize: b.len(), usize_: b.len(), off: 0, end_off: 0 });
            idx.insert(n, k);
            mem.push(b);
        }
        Zip { data: std::rc::Rc::new(Vec::new()), entries, idx, mem: Some(mem) }
    }
    pub fn read_cow(&self, name: &str) -> R<std::borrow::Cow<'_, [u8]>> {
        if let Some(m) = &self.mem {
            return match self.idx.get(name) {
                Some(&k) => Ok(std::borrow::Cow::Borrowed(&m[k][..])),
                None => bail!("zip-missing"),
            };
        }
        Ok(std::borrow::Cow::Owned(self.read(name)?))
    }
    pub fn has(&self, name: &str) -> bool {
        self.idx.contains_key(name)
    }
    pub fn read(&self, name: &str) -> R<Vec<u8>> {
        if let Some(m) = &self.mem {
            return match self.idx.get(name) {
                Some(&k) => Ok(m[k].clone()),
                None => bail!("zip-missing"),
            };
        }
        let k = match self.idx.get(name) {
            Some(&k) => k,
            None => bail!("zip-missing"),
        };
        let en = &self.entries[k];
        if en.flag & (0x1 | 0x20 | 0x40) != 0 {
            bail!("zip-encrypted");
        }
        if name.ends_with('/') {
            bail!("zip-dirent");
        }
        let d = &self.data;
        let o = en.off;
        if o + 30 > d.len() || &d[o..o + 4] != b"PK\x03\x04" {
            bail!("zip-lochdr");
        }
        let nl = u16le(d, o + 26) as usize;
        let el = u16le(d, o + 28) as usize;
        if o + 30 + nl > d.len() || &d[o + 30..o + 30 + nl] != name.as_bytes() {
            bail!("zip-locname");
        }
        let a = o + 30 + nl + el;
        let b = match a.checked_add(en.csize) {
            Some(b) if b <= d.len() => b,
            _ => bail!("zip-data-trunc"),
        };
        if b > en.end_off {
            bail!("zip-overlap");
        }
        let raw = &d[a..b];
        let out = match en.method {
            0 => raw.to_vec(),
            8 => {
                if en.usize_ > 256 * 1024 * 1024 {
                    bail!("zip-inflate");
                }
                let mut v: Vec<u8> = vec![0u8; en.usize_];
                let (n, ok) = {
                    let (o, rc) = zlib_rs::decompress_slice(&mut v, raw, zlib_rs::InflateConfig { window_bits: -15 });
                    (o.len(), rc == zlib_rs::ReturnCode::Ok)
                };
                if !ok || n != en.usize_ {
                    bail!("zip-inflate");
                }
                v
            }
            _ => bail!("zip-method"),
        };
        if out.len() != en.usize_ || crc32fast::hash(&out) != en.crc {
            bail!("zip-crc");
        }
        Ok(out)
    }
}

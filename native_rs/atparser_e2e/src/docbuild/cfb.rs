// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use super::*;
use std::collections::HashSet;

pub struct Ent {
    pub name: String,
    pub typ: u8,
    pub start: u32,
    pub size: u32,
    pub l: u32,
    pub r: u32,
    pub c: u32,
}
pub struct Cfb<'a> {
    buf: &'a [u8],
    ss: usize,
    base: usize,
    fat: Vec<u32>,
    cutoff: u32,
    mfat0: u32,
    nmfat: u32,
    pub table: Vec<Ent>,
    pub names: Vec<(String, u8)>,
    root: Option<(u32, u32)>,
    mini: Option<(Vec<u8>, Vec<u32>)>,
}

impl<'a> Cfb<'a> {
    fn sec(&self, i: u32) -> R<&'a [u8]> {
        let o = self.base as u64 + i as u64 * self.ss as u64;
        if o + self.ss as u64 > self.buf.len() as u64 {
            return Err(er(Er::U, file!(), line!()));
        }
        Ok(&self.buf[o as usize..o as usize + self.ss])
    }
    fn chain(start: u32, fatt: &[u32]) -> R<Vec<u32>> {
        let mut out = Vec::new();
        let mut i = start;
        while i < 0xFFFFFFFA {
            out.push(i);
            if i as usize >= fatt.len() || out.len() > fatt.len() {
                return Err(er(Er::U, file!(), line!()));
            }
            i = fatt[i as usize];
        }
        Ok(out)
    }
    pub fn open(buf: &'a [u8]) -> R<Cfb<'a>> {
        if buf.len() < 8 || buf[..8] != [0xd0, 0xcf, 0x11, 0xe0, 0xa1, 0xb1, 0x1a, 0xe1] {
            return Err(er(Er::U, file!(), line!()));
        }
        let ssh = u16le(buf, 0x1E)?;
        if ssh != 9 && ssh != 12 {
            return Err(er(Er::U, file!(), line!()));
        }
        let ss = 1usize << ssh;
        let msh = u16le(buf, 0x20)?;
        if msh != 6 {
            return Err(er(Er::U, file!(), line!()));
        }
        let nfat = u32le(buf, 0x2C)?;
        let dir0 = u32le(buf, 0x30)?;
        let cutoff = u32le(buf, 0x38)?;
        let mfat0 = u32le(buf, 0x3C)?;
        let nmfat = u32le(buf, 0x40)?;
        let dif0 = u32le(buf, 0x44)?;
        let ndif = u32le(buf, 0x48)?;
        let base = if ss > 512 { ss } else { 512 };
        let mut c = Cfb { buf, ss, base, fat: Vec::new(), cutoff, mfat0, nmfat, table: Vec::new(), names: Vec::new(), root: None, mini: None };
        let mut difat: Vec<u32> = Vec::with_capacity(109);
        for k in 0..109 {
            difat.push(u32le(buf, 0x4C + 4 * k)?);
        }
        let mut d = dif0;
        let mut seen: HashSet<u32> = HashSet::new();
        for _ in 0..ndif {
            if d >= 0xFFFFFFFA || seen.contains(&d) {
                break;
            }
            seen.insert(d);
            let s = c.sec(d)?;
            for k in 0..(ss / 4 - 1) {
                difat.push(u32le(s, 4 * k)?);
            }
            d = u32le(s, ss - 4)?;
        }
        let mut fat: Vec<u32> = Vec::new();
        let mut nf = 0u32;
        for &f in &difat {
            if nf >= nfat {
                break;
            }
            if f >= 0xFFFFFFFA {
                continue;
            }
            nf += 1;
            let s = c.sec(f)?;
            for k in 0..(ss / 4) {
                fat.push(u32le(s, 4 * k)?);
            }
        }
        if nf != nfat {
            return Err(er(Er::U, file!(), line!()));
        }
        c.fat = fat;
        let mut dirdata: Vec<u8> = Vec::new();
        for i in Self::chain(dir0, &c.fat)? {
            dirdata.extend_from_slice(c.sec(i)?);
        }
        let mut k = 0usize;
        while k + 128 <= dirdata.len() {
            let e = &dirdata[k..k + 128];
            let nl = u16le(e, 0x40)? as usize;
            let typ = e[0x42];
            let name = if typ != 0 { utf16_replace(&e[..nl.saturating_sub(2).min(128)]) } else { String::new() };
            let left = u32le(e, 0x44)?;
            let right = u32le(e, 0x48)?;
            let child = u32le(e, 0x4C)?;
            let start = u32le(e, 0x74)?;
            let size = u32le(e, 0x78)?;
            k += 128;
            if typ == 0 {
                c.table.push(Ent { name, typ, start, size, l: left, r: right, c: child });
                continue;
            }
            c.names.push((name.clone(), typ));
            if typ == 5 && c.root.is_none() {
                c.root = Some((start, size));
            }
            c.table.push(Ent { name, typ, start, size, l: left, r: right, c: child });
        }
        Ok(c)
    }
    fn direct(&self, name: &str) -> Option<(u32, u32)> {
        let t = &self.table;
        if !t.is_empty() && t[0].typ == 5 {
            let mut stack = vec![t[0].c];
            let mut seen = vec![false; t.len()];
            while let Some(i) = stack.pop() {
                if i as usize >= t.len() || seen[i as usize] {
                    continue;
                }
                seen[i as usize] = true;
                let e = &t[i as usize];
                if e.typ == 2 && e.name == name {
                    return Some((e.start, e.size));
                }
                stack.push(e.l);
                stack.push(e.r);
            }
            None
        } else {
            for e in t {
                if e.typ == 2 && e.name == name {
                    return Some((e.start, e.size));
                }
            }
            None
        }
    }
    fn pathent(&self, want: &str) -> Option<(u32, u32)> {
        let t = &self.table;
        if t.is_empty() || t[0].typ != 5 {
            return None;
        }
        let mut stack: Vec<(u32, String)> = vec![(t[0].c, String::new())];
        let mut seen: HashSet<u32> = HashSet::new();
        let mut found = None;
        while let Some((i, pre)) = stack.pop() {
            if i as usize >= t.len() || seen.contains(&i) {
                continue;
            }
            seen.insert(i);
            let e = &t[i as usize];
            stack.push((e.l, pre.clone()));
            stack.push((e.r, pre.clone()));
            if e.typ == 2 {
                if found.is_none() && format!("{}{}", pre, e.name) == want {
                    found = Some((e.start, e.size));
                }
            } else if e.typ == 1 {
                stack.push((e.c, format!("{}{}/", pre, e.name)));
            }
        }
        found
    }
    pub fn stream(&mut self, name: &str) -> R<Option<Vec<u8>>> {
        let mut ent = self.direct(name);
        if name.contains('/') {
            if let Some(p) = self.pathent(name) {
                ent = Some(p);
            }
        }
        let (start, size) = match ent {
            Some(x) => x,
            None => return Ok(None),
        };
        if size >= self.cutoff {
            let sectors = Self::chain(start, &self.fat)?;
            let mut data = Vec::with_capacity(sectors.len().saturating_mul(self.ss).min(self.buf.len()));
            for i in sectors {
                data.extend_from_slice(self.sec(i)?);
            }
            if (data.len() as u64) < size as u64 {
                return Err(er(Er::U, file!(), line!()));
            }
            data.truncate(size as usize);
            Ok(Some(data))
        } else {
            if self.mini.is_none() {
                let root = self.root.ok_or_else(|| er(Er::U, file!(), line!()))?;
                let mut mini: Vec<u8> = Vec::new();
                for i in Self::chain(root.0, &self.fat)? {
                    mini.extend_from_slice(self.sec(i)?);
                }
                let mut mfat: Vec<u32> = Vec::new();
                if self.nmfat != 0 && self.mfat0 < 0xFFFFFFFA {
                    for i in Self::chain(self.mfat0, &self.fat)? {
                        let s = self.sec(i)?;
                        for k in 0..(self.ss / 4) {
                            mfat.push(u32le(s, 4 * k)?);
                        }
                    }
                }
                self.mini = Some((mini, mfat));
            }
            let (mini, mfat) = self.mini.as_ref().unwrap();
            let mut data: Vec<u8> = Vec::new();
            for i in Self::chain(start, mfat)? {
                let o = i as usize * 64;
                if o + 64 > mini.len() {
                    return Err(er(Er::U, file!(), line!()));
                }
                data.extend_from_slice(&mini[o..o + 64]);
            }
            if (data.len() as u64) < size as u64 {
                return Err(er(Er::U, file!(), line!()));
            }
            data.truncate(size as usize);
            Ok(Some(data))
        }
    }
}

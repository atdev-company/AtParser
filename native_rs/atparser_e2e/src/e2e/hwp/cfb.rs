// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
// “본 제품은 한글과컴퓨터의 ᄒᆞᆫ글 문서 파일(.hwp) 공개 문서를 참고하여 개발하였습니다.”
use crate::bail;
use crate::util::R;

const ENDOFCHAIN: u32 = 0xFFFFFFFE;
const FREESECT: u32 = 0xFFFFFFFF;
const NOSTREAM: u32 = 0xFFFFFFFF;

pub struct Ent {
    pub name: String,
    pub ty: u8,
    left: u32,
    right: u32,
    child: u32,
    start: u32,
    pub size: u64,
    pub kids: Vec<usize>,
    used: bool,
}
pub struct Cfb {
    data: std::rc::Rc<Vec<u8>>,
    ssz: usize,
    fat: Vec<u32>,
    minifat: Vec<u32>,
    ministream: Option<Vec<u8>>,
    pub ents: Vec<Ent>,
    num_minifat_sect: u32,
    first_minifat: u32,
}
fn u16le(b: &[u8], o: usize) -> u16 {
    u16::from_le_bytes([b[o], b[o + 1]])
}
fn u32le(b: &[u8], o: usize) -> u32 {
    u32::from_le_bytes([b[o], b[o + 1], b[o + 2], b[o + 3]])
}

impl Cfb {
    pub fn open(data: std::rc::Rc<Vec<u8>>) -> R<Cfb> {
        let n = data.len();
        if n < 512 || &data[..8] != b"\xd0\xcf\x11\xe0\xa1\xb1\x1a\xe1" {
            bail!("cfb-magic");
        }
        if data[8..24].iter().any(|&x| x != 0) {
            bail!("cfb-clsid");
        }
        let dll = u16le(&data, 0x1a);
        let bo = u16le(&data, 0x1c);
        let ss = u16le(&data, 0x1e);
        let mss = u16le(&data, 0x20);
        if bo != 0xFFFE || !(dll == 3 && ss == 9 || dll == 4 && ss == 12) || mss != 6 {
            bail!("cfb-header");
        }
        let ssz = 1usize << ss;
        if u16le(&data, 0x22) != 0 || u32le(&data, 0x24) != 0 {
            bail!("cfb-reserved");
        }
        let ndir = u32le(&data, 0x28);
        let nfat = u32le(&data, 0x2c) as usize;
        let first_dir = u32le(&data, 0x30);
        let tsig = u32le(&data, 0x34);
        let cutoff = u32le(&data, 0x38);
        let first_minifat = u32le(&data, 0x3c);
        let nminifat = u32le(&data, 0x40);
        let ndifat = u32le(&data, 0x48);
        if (ssz == 512 && ndir != 0) || tsig != 0 || cutoff != 0x1000 {
            bail!("cfb-header2");
        }
        let nb_sect = (n + ssz - 1) / ssz - 1;
        let first_difat = u32le(&data, 0x44);
        let mut fat: Vec<u32> = vec![];
        let mut fat_sectors: Vec<u32> = vec![];
        let read_ptrs = |ptrs: &mut dyn Iterator<Item = u32>, out: &mut Vec<u32>| {
            for s in ptrs {
                if s == ENDOFCHAIN || s == FREESECT {
                    break;
                }
                out.push(s);
            }
        };
        read_ptrs(&mut (0..109).map(|i| u32le(&data, 76 + 4 * i)), &mut fat_sectors);
        if ndifat != 0 {
            if nfat <= 109 || (first_difat as usize) >= nb_sect {
                bail!("cfb-difat");
            }
            let per = ssz / 4 - 1;
            let nb_difat = (nfat - 109 + per - 1) / per;
            if ndifat as usize != nb_difat {
                bail!("cfb-difat-count");
            }
            let mut isect = first_difat;
            for _ in 0..nb_difat {
                let o = ssz * (isect as usize + 1);
                if (isect as usize) >= nb_sect || o + ssz > n {
                    bail!("cfb-difat-sector");
                }
                read_ptrs(&mut (0..per).map(|i| u32le(&data, o + 4 * i)), &mut fat_sectors);
                isect = u32le(&data, o + 4 * per);
            }
            if isect != ENDOFCHAIN && isect != FREESECT {
                bail!("cfb-difat-end");
            }
        }
        for &s in &fat_sectors {
            let o = ssz * (s as usize + 1);
            if (s as usize) >= nb_sect || o + ssz > n {
                bail!("cfb-fat-sector");
            }
            for j in 0..ssz / 4 {
                fat.push(u32le(&data, o + 4 * j));
            }
        }
        if fat_sectors.len() != nfat {
            bail!("cfb-fatcount");
        }
        if fat.len() > nb_sect {
            fat.truncate(nb_sect);
        }
        let mut c = Cfb { data, ssz, fat, minifat: vec![], ministream: None, ents: vec![], num_minifat_sect: nminifat, first_minifat };
        let dir = c.chain_unknown(first_dir)?;
        let max = dir.len() / 128;
        if max == 0 {
            bail!("cfb-dir");
        }
        let mut ents: Vec<Ent> = Vec::with_capacity(max);
        for sid in 0..max {
            let e = &dir[sid * 128..sid * 128 + 128];
            let ty = e[66];
            if !matches!(ty, 0 | 1 | 2 | 5) {
                bail!("cfb-etype");
            }
            if (ty == 5) != (sid == 0) {
                bail!("cfb-root");
            }
            let nl = u16le(e, 64) as usize;
            if nl > 64 || (nl < 2 && ty != 0) {
                bail!("cfb-namelen");
            }
            let raw = &e[..nl.saturating_sub(2)];
            let mut name = String::new();
            for ch in raw.chunks(2) {
                if ch.len() != 2 || ch[1] != 0 || ch[0] >= 0x80 {
                    bail!("cfb-name");
                }
                name.push(ch[0] as char);
            }
            let size_lo = u32le(e, 120) as u64;
            let size_hi = u32le(e, 124) as u64;
            let size = if ssz == 512 {
                if size_hi != 0 && size_hi != 0xFFFFFFFF {
                    bail!("cfb-size");
                }
                size_lo
            } else {
                size_lo + (size_hi << 32)
            };
            if ty == 1 && size != 0 {
                bail!("cfb-storage-size");
            }
            ents.push(Ent { name, ty, left: u32le(e, 68), right: u32le(e, 72), child: u32le(e, 76), start: u32le(e, 116), size, kids: vec![], used: false });
        }
        c.ents = ents;
        {
            let mut seen: Vec<u32> = vec![first_dir];
            if nminifat != 0 {
                seen.push(first_minifat);
            }
            let mut seen_mini: Vec<u32> = vec![];
            for e in c.ents.iter() {
                if (e.ty == 5 || e.ty == 2) && e.size > 0 {
                    let mini = e.size < 0x1000 && e.ty == 2;
                    let v = if mini { &mut seen_mini } else { &mut seen };
                    if v.contains(&e.start) {
                        bail!("cfb-dupstream");
                    }
                    v.push(e.start);
                }
            }
        }
        c.build_tree(0)?;
        Ok(c)
    }
    fn build_tree(&mut self, sid: usize) -> R<()> {
        let ch = self.ents[sid].child;
        if ch != NOSTREAM {
            let mut kids = vec![];
            self.append_kids(ch, &mut kids)?;
            kids.sort_by(|a, b| self.ents[*a].name.cmp(&self.ents[*b].name));
            self.ents[sid].kids = kids;
        }
        Ok(())
    }
    fn append_kids(&mut self, cs: u32, kids: &mut Vec<usize>) -> R<()> {
        if cs == NOSTREAM {
            return Ok(());
        }
        let c = cs as usize;
        if c >= self.ents.len() || self.ents[c].used {
            bail!("cfb-tree");
        }
        self.ents[c].used = true;
        let (l, r) = (self.ents[c].left, self.ents[c].right);
        self.append_kids(l, kids)?;
        let nm = self.ents[c].name.to_ascii_lowercase();
        if kids.iter().any(|&k| self.ents[k].name.to_ascii_lowercase() == nm) {
            bail!("cfb-dupname");
        }
        kids.push(c);
        self.append_kids(r, kids)?;
        self.build_tree(c)
    }
    fn chain_unknown(&self, start: u32) -> R<Vec<u8>> {
        let mut out = vec![];
        let mut s = start;
        let mut steps = 0;
        while s != ENDOFCHAIN {
            if (s as usize) >= self.fat.len() || steps > self.fat.len() {
                bail!("cfb-chain");
            }
            let o = self.ssz * (s as usize + 1);
            if o + self.ssz > self.data.len() {
                bail!("cfb-short-sector");
            }
            out.extend_from_slice(&self.data[o..o + self.ssz]);
            s = self.fat[s as usize];
            steps += 1;
        }
        Ok(out)
    }
    fn fat_stream(&self, start: u32, size: usize) -> R<Vec<u8>> {
        let nsec = (size + self.ssz - 1) / self.ssz;
        if nsec > self.fat.len() {
            bail!("cfb-toolarge");
        }
        let mut out = Vec::with_capacity(nsec * self.ssz);
        let mut s = start;
        for _ in 0..nsec {
            if s == ENDOFCHAIN || (s as usize) >= self.fat.len() {
                bail!("cfb-chain");
            }
            let o = self.ssz * (s as usize + 1);
            if o + self.ssz > self.data.len() {
                bail!("cfb-short-sector");
            }
            out.extend_from_slice(&self.data[o..o + self.ssz]);
            s = self.fat[s as usize];
        }
        out.truncate(size);
        Ok(out)
    }
    fn load_mini(&mut self) -> R<()> {
        if self.ministream.is_some() {
            return Ok(());
        }
        let root = &self.ents[0];
        let nb_mini = ((root.size as usize) + 63) / 64;
        let stream_size = self.num_minifat_sect as usize * self.ssz;
        if nb_mini * 4 > stream_size {
            bail!("cfb-minifat-small");
        }
        let s = self.fat_stream(self.first_minifat, stream_size)?;
        let mut mf: Vec<u32> = (0..s.len() / 4).map(|i| u32le(&s, 4 * i)).collect();
        mf.truncate(nb_mini);
        let (rs, rz) = (root.start, root.size as usize);
        self.minifat = mf;
        self.ministream = Some(self.fat_stream(rs, rz)?);
        Ok(())
    }
    fn stream_of(&mut self, e: usize) -> R<Vec<u8>> {
        let (start, size, ty) = (self.ents[e].start, self.ents[e].size as usize, self.ents[e].ty);
        if ty != 2 {
            bail!("cfb-not-stream");
        }
        if size == 0 {
            return Ok(vec![]);
        }
        if size < 0x1000 {
            self.load_mini()?;
            let nsec = (size + 63) / 64;
            if nsec > self.minifat.len() {
                bail!("cfb-mini-large");
            }
            let ms = self.ministream.as_ref().unwrap();
            let mut out = Vec::with_capacity(nsec * 64);
            let mut s = start;
            for _ in 0..nsec {
                if s == ENDOFCHAIN || (s as usize) >= self.minifat.len() {
                    bail!("cfb-minichain");
                }
                let o = 64 * s as usize;
                if o + 64 > ms.len() {
                    bail!("cfb-mini-short");
                }
                out.extend_from_slice(&ms[o..o + 64]);
                s = self.minifat[s as usize];
            }
            out.truncate(size);
            Ok(out)
        } else {
            self.fat_stream(start, size)
        }
    }
    pub fn find(&self, path: &[&str]) -> Option<usize> {
        let mut node = 0usize;
        for p in path {
            let pl = p.to_ascii_lowercase();
            node = *self.ents[node].kids.iter().find(|&&k| self.ents[k].name.to_ascii_lowercase() == pl)?;
        }
        Some(node)
    }
    pub fn read_path(&mut self, path: &[&str]) -> R<Option<Vec<u8>>> {
        match self.find(path) {
            None => Ok(None),
            Some(e) => Ok(Some(self.stream_of(e)?)),
        }
    }
    pub fn size_of(&self, e: usize) -> u64 {
        self.ents[e].size
    }
    pub fn read_ent(&mut self, e: usize) -> R<Vec<u8>> {
        self.stream_of(e)
    }
    pub fn listdir(&self) -> Vec<Vec<String>> {
        fn rec(c: &Cfb, node: usize, pre: &mut Vec<String>, out: &mut Vec<Vec<String>>) {
            for &k in &c.ents[node].kids {
                let e = &c.ents[k];
                if e.ty == 1 {
                    pre.push(e.name.clone());
                    rec(c, k, pre, out);
                    pre.pop();
                } else if e.ty == 2 {
                    let mut p = pre.clone();
                    p.push(e.name.clone());
                    out.push(p);
                }
            }
        }
        let mut out = vec![];
        rec(self, 0, &mut vec![], &mut out);
        out
    }
}

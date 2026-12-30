// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use crate::util::R;
use crate::xls::biff::{dec_u16le, u16at, u32at};
use pyo3::prelude::*;
use pyo3::types::{PyBytes, PyDict, PyTuple};
use std::collections::{HashMap, HashSet};

macro_rules! bailx {
    ($m:expr) => {
        return Err(crate::util::Bail($m.to_string()))
    };
}

pub fn cfb_streams(buf: &[u8], want: &[String]) -> R<Vec<(String, Vec<u8>)>> {
    Ok(cfb_streams_lazy(buf, want, &[])?.0)
}
pub struct LazyStream {
    pub size: usize,
    pub ss: usize,
    pub offs: Vec<usize>,
}
impl LazyStream {
    pub fn contiguous(&self) -> Option<usize> {
        let f = *self.offs.first()?;
        if self.offs.windows(2).all(|w| w[1] == w[0] + self.ss) && self.offs.len() * self.ss >= self.size {
            Some(f)
        } else {
            None
        }
    }
    pub fn get(&self, buf: &[u8], o: usize, n: usize) -> Option<Vec<u8>> {
        if o.checked_add(n)? > self.size {
            return None;
        }
        let mut out = Vec::with_capacity(n);
        let mut k = o;
        while k < o + n {
            let sector = *self.offs.get(k / self.ss)?;
            let offset = k % self.ss;
            let len = (self.ss - offset).min(o + n - k);
            let start = sector.checked_add(offset)?;
            out.extend_from_slice(buf.get(start..start.checked_add(len)?)?);
            k += len;
        }
        Some(out)
    }
}
pub fn cfb_streams_lazy(buf: &[u8], want: &[String], lazy: &[&str]) -> R<(Vec<(String, Vec<u8>)>, Vec<(String, LazyStream)>)> {
    let mut lz: Vec<(String, LazyStream)> = Vec::new();
    if buf.get(..8) != Some(&[0xd0, 0xcf, 0x11, 0xe0, 0xa1, 0xb1, 0x1a, 0xe1][..]) {
        bailx!("not an OLE2 file");
    }
    let ssh = u16at(buf, 0x1E)?;
    if ssh != 9 && ssh != 12 {
        bailx!("sector shift");
    }
    let ss = 1usize << ssh;
    if u16at(buf, 0x20)? != 6 {
        bailx!("mini sector shift");
    }
    let mss = 64usize;
    let nfat = u32at(buf, 0x2C)? as usize;
    let dir0 = u32at(buf, 0x30)?;
    let cutoff = u32at(buf, 0x38)? as usize;
    let mfat0 = u32at(buf, 0x3C)?;
    let nmfat = u32at(buf, 0x40)? as usize;
    let dif0 = u32at(buf, 0x44)?;
    let ndif = u32at(buf, 0x48)? as usize;
    let base = if ss > 512 { ss } else { 512 };
    let sec = |i: u64| -> R<&[u8]> {
        if i >= 0xFFFFFFFA {
            bailx!("truncated container");
        }
        let o = (base as u64).saturating_add(i.saturating_mul(ss as u64));
        match o.checked_add(ss as u64) {
            Some(e) if e <= buf.len() as u64 => Ok(&buf[o as usize..e as usize]),
            _ => bailx!("truncated container"),
        }
    };
    let mut difat: Vec<u32> = Vec::with_capacity(109);
    for k in 0..109 {
        difat.push(u32at(buf, 0x4C + 4 * k)?);
    }
    let mut d = dif0;
    for _ in 0..ndif {
        if d >= 0xFFFFFFFA {
            break;
        }
        let s = sec(d as u64)?;
        for k in 0..(ss / 4 - 1) {
            difat.push(u32at(s, 4 * k)?);
        }
        d = u32at(s, ss - 4)?;
    }
    let mut fat: Vec<u32> = Vec::new();
    if nfat > difat.len() {
        bailx!("difat");
    }
    for &f in &difat[..nfat] {
        let s = sec(f as u64)?;
        fat.extend(s.chunks_exact(4).map(|v| u32::from_le_bytes(v.try_into().unwrap())));
    }
    let mut seen = vec![false; fat.len()];
    let mut chain = |start: u32| -> R<Vec<u32>> {
        let mut out = Vec::new();
        let mut i = start;
        while i < 0xFFFFFFFA {
            if i as usize >= fat.len() || seen[i as usize] {
                bailx!("bad fat chain");
            }
            seen[i as usize] = true;
            out.push(i);
            i = fat[i as usize];
        }
        if i != 0xFFFFFFFE {
            bailx!("bad chain end");
        }
        for &sector in &out {
            seen[sector as usize] = false;
        }
        Ok(out)
    };
    let mut dirdata: Vec<u8> = Vec::new();
    for i in chain(dir0)? {
        dirdata.extend_from_slice(sec(i as u64)?);
    }
    let nent = dirdata.len() / 128;
    if nent < 1 || dirdata[0x42] != 5 {
        bailx!("no root entry");
    }
    struct En {
        name: String,
        typ: u8,
        left: u32,
        right: u32,
        child: u32,
        start: u32,
        size: u32,
    }
    let entry = |k: usize| -> R<En> {
        let e = &dirdata[128 * k..128 * k + 128];
        let nl = u16at(e, 0x40)? as usize;
        if nl < 2 || nl > 64 || nl % 2 != 0 {
            bailx!("bad directory entry name");
        }
        Ok(En { name: dec_u16le(&e[..nl - 2]), typ: e[0x42], left: u32at(e, 0x44)?, right: u32at(e, 0x48)?, child: u32at(e, 0x4C)?, start: u32at(e, 0x74)?, size: u32at(e, 0x78)? })
    };
    let r0 = entry(0)?;
    let root = (r0.start, r0.size);
    let mut seen: HashSet<usize> = HashSet::new();
    seen.insert(0);
    let mut stack: Vec<u32> = if r0.child != 0xFFFFFFFF { vec![r0.child] } else { vec![] };
    let mut ents: HashMap<String, Option<(u32, u32)>> = HashMap::new();
    while let Some(k) = stack.pop() {
        let k = k as usize;
        if k >= nent || seen.contains(&k) {
            bailx!("bad directory tree");
        }
        seen.insert(k);
        let e = entry(k)?;
        for x in [e.left, e.right] {
            if x != 0xFFFFFFFF {
                stack.push(x);
            }
        }
        if e.typ == 2 {
            if ents.contains_key(&e.name) {
                ents.insert(e.name.clone(), None);
            } else {
                ents.insert(e.name.clone(), Some((e.start, e.size)));
            }
        } else if e.typ == 1 {
        } else {
            bailx!("directory entry type");
        }
    }
    let mut out: Vec<(String, Vec<u8>)> = Vec::new();
    let mut mini: Option<Vec<u8>> = None;
    let mut mfat: Vec<u32> = Vec::new();
    for name in want {
        let ent = match ents.get(name) {
            None => continue,
            Some(None) => bailx!("duplicate stream"),
            Some(Some(e)) => *e,
        };
        let (start, size) = (ent.0, ent.1 as usize);
        if size >= cutoff && lazy.contains(&name.as_str()) {
            let ch = chain(start)?;
            let mut offs = Vec::with_capacity(ch.len());
            for i in ch {
                let sl = sec(i as u64)?;
                offs.push(sl.as_ptr() as usize - buf.as_ptr() as usize);
            }
            if offs.len() * ss < size {
                bailx!("short stream");
            }
            lz.push((name.clone(), LazyStream { size, ss, offs }));
        } else if size >= cutoff {
            let mut data: Vec<u8> = Vec::new();
            for i in chain(start)? {
                data.extend_from_slice(sec(i as u64)?);
            }
            if data.len() < size {
                bailx!("short stream");
            }
            data.truncate(size);
            out.push((name.clone(), data));
        } else {
            if mini.is_none() {
                let mut m: Vec<u8> = Vec::new();
                for i in chain(root.0)? {
                    m.extend_from_slice(sec(i as u64)?);
                }
                mini = Some(m);
                mfat = Vec::new();
                if nmfat != 0 {
                    for i in chain(mfat0)? {
                        let s = sec(i as u64)?;
                        for k in 0..ss / 4 {
                            mfat.push(u32at(s, 4 * k)?);
                        }
                    }
                }
            }
            let mini = mini.as_ref().unwrap();
            let mut parts: Vec<u8> = Vec::new();
            let mut seen = vec![false; mfat.len()];
            let mut i = start;
            while i < 0xFFFFFFFA {
                if i as usize >= mfat.len() || seen[i as usize] {
                    bailx!("bad mini chain");
                }
                seen[i as usize] = true;
                let a = (i as usize).saturating_mul(mss).min(mini.len());
                let b = ((i as usize) + 1).saturating_mul(mss).min(mini.len());
                parts.extend_from_slice(&mini[a..b]);
                i = mfat[i as usize];
            }
            if parts.len() < size {
                bailx!("short mini stream");
            }
            parts.truncate(size);
            out.push((name.clone(), parts));
        }
    }
    Ok((out, lz))
}

#[pyclass(name = "PptCfb", module = "atparser_rs")]
pub struct PptCfb {
    orig: Py<PyAny>,
}
#[pymethods]
impl PptCfb {
    #[pyo3(signature = (*args, **kwargs))]
    fn __call__(&self, py: Python<'_>, args: &Bound<'_, PyTuple>, kwargs: Option<&Bound<'_, PyDict>>) -> PyResult<Py<PyAny>> {
        if args.len() == 2 && kwargs.map_or(true, |k| k.is_empty()) {
            let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| -> PyResult<Option<Py<PyAny>>> {
                let raw: Vec<u8> = match args.get_item(0)?.extract::<Vec<u8>>() {
                    Ok(r) => r,
                    Err(_) => return Ok(None),
                };
                let want: Vec<String> = match args.get_item(1)?.extract::<Vec<String>>() {
                    Ok(w) => w,
                    Err(_) => return Ok(None),
                };
                match cfb_streams(&raw, &want) {
                    Ok(v) => {
                        let d = PyDict::new(py);
                        for (k, b) in v {
                            d.set_item(k, PyBytes::new(py, &b))?;
                        }
                        Ok(Some(d.into_any().unbind()))
                    }
                    Err(_) => Ok(None),
                }
            }));
            if let Ok(Ok(Some(r))) = r {
                return Ok(r);
            }
        }
        self.orig.call(py, args, kwargs)
    }
}
#[pyfunction]
pub fn ppt_cfb_install(py: Python<'_>, orig: &Bound<'_, PyAny>) -> PyResult<Py<PyAny>> {
    Ok(Py::new(py, PptCfb { orig: orig.clone().unbind() })?.into_any())
}

// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use super::cfb::Cfb;
use super::*;
use std::collections::{HashMap, HashSet};

pub const F_STSHF: usize = 1;
pub const F_PLCFFNDREF: usize = 2;
pub const F_PLCFFNDTXT: usize = 3;
pub const F_PLCFANDREF: usize = 4;
pub const F_PLCFANDTXT: usize = 5;
pub const F_PLCFSED: usize = 6;
pub const F_PLCFHDD: usize = 11;
pub const F_PLCFBTECHPX: usize = 12;
pub const F_PLCFBTEPAPX: usize = 13;
pub const F_SttbfFfn: usize = 15;
pub const F_DOP: usize = 31;
pub const F_CLX: usize = 33;
pub const F_PLCSPAMOM: usize = 40;
pub const F_PLCSPAHDR: usize = 41;
pub const F_PLCFENDREF: usize = 46;
pub const F_PLCFENDTXT: usize = 47;
pub const F_DGGINFO: usize = 50;
pub const F_PLCFTXBXTXT: usize = 56;
pub const F_PLCFHDRTXBXTXT: usize = 58;
pub const F_PLFLST: usize = 73;
pub const F_PLFLFO: usize = 74;

pub type Sprm<'a> = (u16, &'a [u8]);

pub fn parse_sprms_range(b: &[u8], start: usize, end: Option<usize>) -> R<Vec<Sprm<'_>>> {
    let mut out = Vec::new();
    let n = end.unwrap_or(b.len());
    let mut p = start;
    while p + 2 <= n {
        let op = u16le(b, p)?;
        p += 2;
        let spra = op >> 13;
        let sz: Option<usize> = match spra {
            0 | 1 => Some(1),
            2 => Some(2),
            3 => Some(4),
            4 | 5 => Some(2),
            6 => None,
            _ => Some(3),
        };
        match sz {
            None => {
                if op == 0xD608 {
                    if p + 2 > n {
                        return Err(er(Er::U, file!(), line!()));
                    }
                    let tot = u16le(b, p)? as usize + 1;
                    let data = sl(b, p + 2, p + tot);
                    if tot < 3 || data.len() < tot - 2 {
                        return Err(er(Er::U, file!(), line!()));
                    }
                    p += tot;
                    out.push((op, data));
                    continue;
                }
                if p >= n {
                    return Err(er(Er::U, file!(), line!()));
                }
                let sz = at(b, p)? as usize;
                p += 1;
                let data = sl(b, p, p + sz);
                if data.len() < sz {
                    return Err(er(Er::U, file!(), line!()));
                }
                p += sz;
                out.push((op, data));
            }
            Some(sz) => {
                let data = sl(b, p, p + sz);
                if data.len() < sz {
                    return Err(er(Er::U, file!(), line!()));
                }
                p += sz;
                out.push((op, data));
            }
        }
    }
    Ok(out)
}
pub fn parse_sprms(b: &[u8]) -> R<Vec<Sprm<'_>>> {
    parse_sprms_range(b, 0, None)
}

#[derive(Clone, Default)]
pub struct Style {
    pub istd: usize,
    pub name: String,
    pub sti: u32,
    pub kind: u32,
    pub base: u32,
    pub next: u32,
    pub papx: Vec<u8>,
    pub chpx: Vec<u8>,
    pub pistd: Option<u16>,
}
pub struct Run {
    pub fc0: u32,
    pub fc1: u32,
    pub istd: u16,
    pub g: Vec<u8>,
}
pub struct Ffn {
    pub main: String,
    pub alt: String,
    pub chs: u8,
}
pub struct Spa {
    pub spid: i64,
    pub x: i32,
    pub y: i32,
    pub r: i32,
    pub b: i32,
    pub flags: u16,
}
#[derive(Clone)]
pub struct Lvl {
    pub start: i32,
    pub nfc: u8,
    pub papx: Vec<u8>,
    pub xst: Vec<u32>,
}
pub struct Stshi {
    pub ftc: [u16; 4],
}
pub struct Doc {
    pub names: HashSet<String>,
    pub eqs: HashMap<String, Vec<u8>>,
    pub summary: Option<Vec<u8>>,
    pub data: Option<Vec<u8>>,
    pub wd: Vec<u8>,
    pub tb: Vec<u8>,
    pub ccp: [i64; 8],
    pub base: [i64; 8],
    pub pairs: Vec<(u32, u32)>,
    pub text: Vec<u32>,
    pub pieces: Vec<(i64, i64, usize, bool)>,
    pub chpx: Vec<Run>,
    pub papx: Vec<Run>,
    pub chpx_fc: Vec<u32>,
    pub papx_fc: Vec<u32>,
    pub styles: Vec<Option<Style>>,
    pub stshi: Stshi,
    pub ffn: Vec<Ffn>,
    pub sect_cps: Vec<u32>,
    pub sects: Vec<Vec<u8>>,
    pub hdd: Vec<u32>,
    pub dop: Vec<u8>,
    pub fnd_ref: Vec<u32>,
    pub fnd_txt: Vec<u32>,
    pub edn_ref: Vec<u32>,
    pub edn_txt: Vec<u32>,
    pub atn_ref: Vec<(u32, u16)>,
    pub atn_txt: Vec<u32>,
    pub atn_owners: Vec<String>,
    pub spa: HashMap<u32, Spa>,
    pub spa_hdr: HashMap<u32, Spa>,
    pub txbx: HashMap<i64, (u32, u32)>,
    pub txbx_hdr: HashMap<i64, (u32, u32)>,
}
pub const ST_TEXT: usize = 0;
pub const ST_FTN: usize = 1;
pub const ST_HDD: usize = 2;
pub const ST_ATN: usize = 4;
pub const ST_EDN: usize = 5;
pub const ST_TXBX: usize = 6;

impl Doc {
    pub fn fl(&self, i: usize) -> (u32, u32) {
        self.pairs.get(i).copied().unwrap_or((0, 0))
    }
}

pub fn plc(tb: &[u8], fc: u32, lcb: u32, cbdata: usize) -> R<(Vec<u32>, Vec<&[u8]>)> {
    if lcb == 0 {
        return Ok((vec![], vec![]));
    }
    let lcb = lcb as i64;
    let k = 4 + cbdata as i64;
    let n = (lcb - 4).div_euclid(k);
    if n < 0 || (lcb - 4).rem_euclid(k) != 0 {
        return Err(er(Er::U, file!(), line!()));
    }
    let fc = fc as usize;
    if fc + lcb as usize > tb.len() {
        return Err(er(Er::U, file!(), line!()));
    }
    let n = n as usize;
    let mut cps = Vec::with_capacity(n + 1);
    for i in 0..=n {
        cps.push(u32le(tb, fc + 4 * i)?);
    }
    let base = fc + 4 * (n + 1);
    let mut dat = Vec::with_capacity(n);
    for i in 0..n {
        dat.push(sl(tb, base + i * cbdata, base + (i + 1) * cbdata));
    }
    Ok((cps, dat))
}

const CP1252: [u16; 32] = [
    0x20AC, 0x81, 0x201A, 0x0192, 0x201E, 0x2026, 0x2020, 0x2021, 0x02C6, 0x2030, 0x0160, 0x2039, 0x0152, 0x8D, 0x017D, 0x8F, 0x90, 0x2018, 0x2019,
    0x201C, 0x201D, 0x2022, 0x2013, 0x2014, 0x02DC, 0x2122, 0x0161, 0x203A, 0x0153, 0x9D, 0x017E, 0x0178,
];
pub fn cp1252_l1(b: &[u8], out: &mut Vec<u32>) {
    for &c in b {
        out.push(if (0x80..0xA0).contains(&c) { CP1252[(c - 0x80) as usize] as u32 } else { c as u32 });
    }
}

pub fn parse(raw: &[u8]) -> R<Doc> {
    let mut cfb = Cfb::open(raw)?;
    let wd = cfb.stream("WordDocument")?;
    let t0 = cfb.stream("0Table")?;
    let t1 = cfb.stream("1Table")?;
    let data = cfb.stream("Data")?;
    let summary = cfb.stream("\x05SummaryInformation")?;
    let wd = match wd {
        Some(w) if w.len() >= 0x200 => w,
        _ => return Err(er(Er::U, file!(), line!())),
    };
    let names: HashSet<String> = cfb.names.iter().map(|(n, _)| n.clone()).collect();
    if names.contains("package_stream") {
        return Err(er(Er::U, file!(), line!()));
    }
    let mut eqs: HashMap<String, Vec<u8>> = HashMap::new();
    if names.contains("Equation Native") {
        let want: Vec<String> = cfb.names.iter().filter(|(n, t)| *t == 1 && n.starts_with('_')).map(|(n, _)| format!("ObjectPool/{}/Equation Native", n)).collect();
        for w in want {
            if let Some(v) = cfb.stream(&w)? {
                let k = w.split('/').nth(1).unwrap().to_string();
                eqs.insert(k, v);
            }
        }
    }
    let wid = u16le(&wd, 0)?;
    let nfib = u16le(&wd, 2)?;
    if wid != 0xA5EC {
        return Err(er(Er::U, file!(), line!()));
    }
    if nfib < 0x00C1 {
        return Err(er(Er::U, file!(), line!()));
    }
    let flags = u16le(&wd, 0x0A)?;
    if flags & 0x0100 != 0 || flags & 0x8000 != 0 {
        return Err(er(Er::U, file!(), line!()));
    }
    let tb = if flags & 0x0200 != 0 { t1 } else { t0 };
    let tb = match tb {
        Some(t) => t,
        None => return Err(er(Er::U, file!(), line!())),
    };
    let csw = u16le(&wd, 0x20)? as usize;
    let mut p = 0x22 + csw * 2;
    let cslw = u16le(&wd, p)? as usize;
    p += 2;
    if csw != 0x0E || cslw != 0x16 {
        return Err(er(Er::U, file!(), line!()));
    }
    let mut lw = [0i64; 22];
    for (i, v) in lw.iter_mut().enumerate() {
        *v = i32le(&wd, p + 4 * i)? as i64;
    }
    let ccp = [lw[3], lw[4], lw[5], lw[6], lw[7], lw[8], lw[9], lw[10]];
    p += cslw * 4;
    let cb = u16le(&wd, p)? as usize;
    p += 2;
    let mut pairs = Vec::new();
    for i in 0..cb.min(93) {
        if p + 8 * i + 8 <= wd.len() {
            pairs.push((u32le(&wd, p + 8 * i)?, u32le(&wd, p + 8 * i + 4)?));
        }
    }
    let fl = |i: usize| -> (u32, u32) { pairs.get(i).copied().unwrap_or((0, 0)) };
    let (fc, lcb) = fl(F_CLX);
    if lcb == 0 || (fc as u64 + lcb as u64) > tb.len() as u64 {
        return Err(er(Er::U, file!(), line!()));
    }
    let clx = &tb[fc as usize..(fc + lcb) as usize];
    let mut q = 0usize;
    let mut pcd: Option<(usize, usize)> = None;
    while q < clx.len() {
        let t = clx[q];
        if t == 1 {
            let cbp = u16le(clx, q + 1)? as usize;
            q += 3 + cbp;
        } else if t == 2 {
            let n = u32le(clx, q + 1)? as usize;
            pcd = Some((q + 5, n));
            break;
        } else {
            return Err(er(Er::U, file!(), line!()));
        }
    }
    let (o, n) = pcd.ok_or_else(|| er(Er::U, file!(), line!()))?;
    let npc = (n as i64 - 4).div_euclid(12);
    if npc < 1 || n as i64 != 4 + 12 * npc || o + n > clx.len() {
        return Err(er(Er::U, file!(), line!()));
    }
    let npc = npc as usize;
    let mut cps = Vec::with_capacity(npc + 1);
    for i in 0..=npc {
        cps.push(u32le(clx, o + 4 * i)?);
    }
    let mut pieces = Vec::new();
    let mut text: Vec<u32> = Vec::new();
    for i in 0..npc {
        let po = o + 4 * (npc + 1) + 8 * i;
        let _pflags = u16le(clx, po)?;
        let fcc = u32le(clx, po + 2)?;
        let prm = u16le(clx, po + 6)?;
        if prm != 0 {
            return Err(er(Er::U, file!(), line!()));
        }
        let comp = fcc & 0x40000000 != 0;
        let mut fcb = (fcc & 0x3FFFFFFF) as usize;
        let (cp0, cp1) = (cps[i], cps[i + 1]);
        if cp1 < cp0 {
            return Err(er(Er::U, file!(), line!()));
        }
        let nch = (cp1 - cp0) as usize;
        if comp {
            fcb /= 2;
            let seg = sl(&wd, fcb, fcb + nch);
            if seg.len() < nch {
                return Err(er(Er::U, file!(), line!()));
            }
            cp1252_l1(seg, &mut text);
        } else {
            let seg = sl(&wd, fcb, fcb + 2 * nch);
            if seg.len() < 2 * nch {
                return Err(er(Er::U, file!(), line!()));
            }
            text.extend(utf16_surrogatepass(seg));
        }
        pieces.push((cp0 as i64, cp1 as i64, fcb, !comp));
    }
    if cps[0] != 0 {
        return Err(er(Er::U, file!(), line!()));
    }
    let total: i64 = ccp.iter().sum();
    if (text.len() as i64) < total || total <= 0 {
        return Err(er(Er::U, file!(), line!()));
    }
    if ccp.iter().any(|&c| c < 0) {
        return Err(er(Er::F, file!(), line!()));
    }
    let chpx = fkp_runs(&wd, &tb, fl(F_PLCFBTECHPX), false)?;
    let papx = fkp_runs(&wd, &tb, fl(F_PLCFBTEPAPX), true)?;
    let chpx_fc = chpx.iter().map(|r| r.fc0).collect();
    let papx_fc = papx.iter().map(|r| r.fc0).collect();
    let (styles, stshi) = parse_stsh(&tb, fl(F_STSHF))?;
    let ffn = parse_ffn(&tb, fl(F_SttbfFfn))?;
    let (fc, lcb) = fl(F_PLCFSED);
    let (sect_cps, sed) = plc(&tb, fc, lcb, 12)?;
    let mut sects = Vec::new();
    for e in &sed {
        let fcs = u32le(e, 2)?;
        if fcs == 0xFFFFFFFF {
            sects.push(Vec::new());
        } else {
            let fcs = fcs as usize;
            if fcs + 2 > wd.len() {
                return Err(er(Er::U, file!(), line!()));
            }
            let cb = u16le(&wd, fcs)? as usize;
            if fcs + 2 + cb > wd.len() {
                return Err(er(Er::U, file!(), line!()));
            }
            sects.push(wd[fcs + 2..fcs + 2 + cb].to_vec());
        }
    }
    let (fc, lcb) = fl(F_PLCFHDD);
    let mut hdd = Vec::new();
    if lcb != 0 && (fc as u64 + lcb as u64) <= tb.len() as u64 {
        for i in 0..(lcb / 4) as usize {
            hdd.push(u32le(&tb, fc as usize + 4 * i)?);
        }
    }
    let (fc, lcb) = fl(F_DOP);
    let dop = if lcb != 0 && (fc as u64 + lcb as u64) <= tb.len() as u64 { tb[fc as usize..(fc + lcb) as usize].to_vec() } else { Vec::new() };
    let mut base = [0i64; 8];
    let mut acc = 0i64;
    for k in 0..8 {
        base[k] = acc;
        acc += ccp[k];
    }
    let pl = |idx: usize, cbdata: usize| -> R<(Vec<u32>, Vec<&[u8]>)> {
        let (fc, lcb) = fl(idx);
        if lcb != 0 {
            plc(&tb, fc, lcb, cbdata)
        } else {
            Ok((vec![], vec![]))
        }
    };
    let fnd_ref = pl(F_PLCFFNDREF, 2)?.0;
    let fnd_txt = pl(F_PLCFFNDTXT, 0)?.0;
    let edn_ref = pl(F_PLCFENDREF, 2)?.0;
    let edn_txt = pl(F_PLCFENDTXT, 0)?.0;
    let (cps_a, dat_a) = pl(F_PLCFANDREF, 30)?;
    let mut atn_ref = Vec::new();
    for (cp, x) in cps_a.iter().zip(dat_a.iter()) {
        atn_ref.push((*cp, u16le(x, 20)?));
    }
    let atn_txt = pl(F_PLCFANDTXT, 0)?.0;
    let (fc, lcb) = fl(36);
    let mut atn_owners = Vec::new();
    if lcb != 0 && (fc as u64 + lcb as u64) <= tb.len() as u64 {
        let (mut p, e) = (fc as usize, (fc + lcb) as usize);
        while p + 2 <= e {
            let n = u16le(&tb, p)? as usize;
            if p + 2 + 2 * n > e {
                break;
            }
            atn_owners.push(utf16_replace(&tb[p + 2..p + 2 + 2 * n]));
            p += 2 + 2 * n;
        }
    }
    let mut spas: [HashMap<u32, Spa>; 2] = [HashMap::new(), HashMap::new()];
    for (k, idx) in [F_PLCSPAMOM, F_PLCSPAHDR].iter().enumerate() {
        let (cps, dat) = pl(*idx, 26)?;
        for (cp, x) in cps.iter().zip(dat.iter()) {
            let lid = i32le(x, 0)? as i64;
            let xl = i32le(x, 4)?;
            let yt = i32le(x, 8)?;
            let xr = i32le(x, 12)?;
            let yb = i32le(x, 16)?;
            let fl_ = u16le(x, 20)?;
            spas[k].insert(*cp, Spa { spid: lid, x: xl, y: yt, r: xr, b: yb, flags: fl_ });
        }
    }
    let mut txs: [HashMap<i64, (u32, u32)>; 2] = [HashMap::new(), HashMap::new()];
    for (k, idx) in [F_PLCFTXBXTXT, F_PLCFHDRTXBXTXT].iter().enumerate() {
        let (cps, dat) = pl(*idx, 22)?;
        for (i, x) in dat.iter().enumerate() {
            let lid = i32le(x, 14)? as i64;
            if lid != 0 && i + 1 < cps.len() {
                txs[k].entry(lid).or_insert((cps[i], cps[i + 1]));
            }
        }
    }
    let [spa, spa_hdr] = spas;
    let [txbx, txbx_hdr] = txs;
    Ok(Doc {
        names,
        eqs,
        summary,
        data,
        wd,
        tb,
        ccp,
        base,
        pairs,
        text,
        pieces,
        chpx,
        papx,
        chpx_fc,
        papx_fc,
        styles,
        stshi,
        ffn,
        sect_cps,
        sects,
        hdd,
        dop,
        fnd_ref,
        fnd_txt,
        edn_ref,
        edn_txt,
        atn_ref,
        atn_txt,
        atn_owners,
        spa,
        spa_hdr,
        txbx,
        txbx_hdr,
    })
}

fn fkp_runs(wd: &[u8], tb: &[u8], loc: (u32, u32), is_pap: bool) -> R<Vec<Run>> {
    let (fc, lcb) = loc;
    let (_cps, data) = plc(tb, fc, lcb, 4)?;
    let mut runs: Vec<Run> = Vec::new();
    for pnb in data {
        let pn = (u32le(pnb, 0)? & 0x3FFFFF) as usize;
        let pg = sl(wd, pn * 512, pn * 512 + 512);
        if pg.len() < 512 {
            return Err(er(Er::U, file!(), line!()));
        }
        let crun = pg[511] as usize;
        if crun < 1 {
            continue;
        }
        if is_pap {
            if 4 * (crun + 1) + 13 * crun > 511 {
                return Err(er(Er::U, file!(), line!()));
            }
        } else if 4 * (crun + 1) + crun > 511 {
            return Err(er(Er::U, file!(), line!()));
        }
        let mut fcs = Vec::with_capacity(crun + 1);
        for i in 0..=crun {
            fcs.push(u32le(pg, 4 * i)?);
        }
        for i in 0..crun {
            let bo = if is_pap { pg[4 * (crun + 1) + 13 * i] } else { pg[4 * (crun + 1) + i] } as usize;
            if bo == 0 {
                runs.push(Run { fc0: fcs[i], fc1: fcs[i + 1], istd: if is_pap { 1 } else { 0 }, g: Vec::new() });
                continue;
            }
            let o = bo * 2;
            if o >= 511 {
                return Err(er(Er::U, file!(), line!()));
            }
            let c = pg[o] as usize;
            if is_pap {
                let (size, st) = if c == 0 {
                    let c2 = pg[o + 1] as usize;
                    (c2 * 2, o + 2)
                } else {
                    (c * 2 - 1, o + 1)
                };
                let body = sl(pg, st, st + size);
                if body.len() < 2 {
                    return Err(er(Er::U, file!(), line!()));
                }
                let istd = u16le(body, 0)?;
                runs.push(Run { fc0: fcs[i], fc1: fcs[i + 1], istd, g: body[2..].to_vec() });
            } else {
                let body = sl(pg, o + 1, o + 1 + c);
                runs.push(Run { fc0: fcs[i], fc1: fcs[i + 1], istd: 0, g: body.to_vec() });
            }
        }
    }
    runs.sort_by_key(|r| r.fc0);
    Ok(runs)
}

fn parse_stsh(tb: &[u8], loc: (u32, u32)) -> R<(Vec<Option<Style>>, Stshi)> {
    let (fc, lcb) = loc;
    if lcb < 20 || fc as u64 + lcb as u64 > tb.len() as u64 {
        return Err(er(Er::U, file!(), line!()));
    }
    let sh = &tb[fc as usize..(fc + lcb) as usize];
    let cbstshi = u16le(sh, 0)? as usize;
    if cbstshi < 18 {
        return Err(er(Er::U, file!(), line!()));
    }
    let cstd = u16le(sh, 2)? as usize;
    let cbbase = u16le(sh, 4)? as usize;
    let ftcs = u16le(sh, 14)?;
    let ftc = if cbstshi >= 20 { [ftcs, u16le(sh, 16)?, u16le(sh, 18)?, u16le(sh, 20)?] } else { [ftcs, 0, 0, 0] };
    let mut p = 2 + cbstshi;
    let mut styles: Vec<Option<Style>> = Vec::new();
    for i in 0..cstd {
        if p + 2 > sh.len() {
            return Err(er(Er::U, file!(), line!()));
        }
        let cbstd = u16le(sh, p)? as usize;
        p += 2;
        if cbstd == 0 {
            styles.push(None);
            continue;
        }
        let std = sl(sh, p, p + cbstd);
        p += cbstd;
        if std.len() < cbstd || cbstd < cbbase + 2 {
            return Err(er(Er::U, file!(), line!()));
        }
        let w0 = u16le(std, 0)?;
        let w1 = u16le(std, 2)?;
        let w2 = u16le(std, 4)?;
        let mut s = Style::default();
        s.istd = i;
        s.sti = (w0 & 0x0FFF) as u32;
        s.kind = (w1 & 0x000F) as u32;
        s.base = ((w1 >> 4) & 0x0FFF) as u32;
        let cupx = (w2 & 0x000F) as usize;
        s.next = ((w2 >> 4) & 0x0FFF) as u32;
        let mut q = cbbase;
        let nl = u16le(std, q)? as usize;
        s.name = utf16_replace(sl(std, q + 2, q + 2 + 2 * nl));
        q += 2 + 2 * nl + 2;
        if q & 1 != 0 {
            q += 1;
        }
        let mut upx: Vec<&[u8]> = Vec::new();
        for _ in 0..cupx {
            if q + 2 > std.len() {
                break;
            }
            let sz = u16le(std, q)? as usize;
            upx.push(sl(std, q + 2, q + 2 + sz));
            q += 2 + sz;
            if q & 1 != 0 {
                q += 1;
            }
        }
        if s.kind == 1 {
            if !upx.is_empty() && upx[0].len() >= 2 {
                s.pistd = Some(u16le(upx[0], 0)?);
                s.papx = upx[0][2..].to_vec();
            }
            if upx.len() > 1 {
                s.chpx = upx[1].to_vec();
            }
        } else if s.kind == 2 {
            if !upx.is_empty() {
                s.chpx = upx[0].to_vec();
            }
        }
        styles.push(Some(s));
    }
    Ok((styles, Stshi { ftc }))
}

fn parse_ffn(tb: &[u8], loc: (u32, u32)) -> R<Vec<Ffn>> {
    let (fc, lcb) = loc;
    let mut out = Vec::new();
    if lcb < 4 || fc as u64 + lcb as u64 > tb.len() as u64 {
        return Ok(out);
    }
    let mut p = fc as usize + 4;
    let end = (fc + lcb) as usize;
    while p < end {
        let cb = tb[p] as usize;
        if cb == 0 || p + 1 + cb > end {
            break;
        }
        let f = &tb[p + 1..p + 1 + cb];
        let _w = u16le(f, 1)?;
        let chs = at(f, 3)?;
        let alt = at(f, 4)? as usize;
        let _ = at(f, 0)?;
        let nm: Vec<char> = utf16_replace_chars(sl(f, 39, f.len()));
        let nms: String = nm.iter().collect();
        let main = upto_nul(&nms).to_string();
        let altn = if alt != 0 {
            let rest: String = nm.iter().skip(alt).collect();
            upto_nul(&rest).to_string()
        } else {
            String::new()
        };
        out.push(Ffn { main, alt: altn, chs });
        p += 1 + cb;
    }
    Ok(out)
}

pub struct Summary {
    pub title: Option<String>,
    pub author: Option<String>,
    pub created: Option<u64>,
    pub modified: Option<u64>,
}

pub fn parse_summary(buf: &Option<Vec<u8>>) -> R<Summary> {
    let mut out = Summary { title: None, author: None, created: None, modified: None };
    let buf = match buf {
        Some(b) if !b.is_empty() => b,
        _ => return Ok(out),
    };
    if buf.len() < 48 || u16le(buf, 0)? != 0xFFFE {
        return Err(er(Er::U, file!(), line!()));
    }
    let nsets = u32le(buf, 24)?;
    if nsets < 1 {
        return Ok(out);
    }
    let off = u32le(buf, 44)? as usize;
    if off + 8 > buf.len() {
        return Err(er(Er::U, file!(), line!()));
    }
    let cnt = u32le(buf, off + 4)? as usize;
    if cnt > 200 || off + 8 + 8 * cnt > buf.len() {
        return Err(er(Er::U, file!(), line!()));
    }
    let mut props = Vec::new();
    for i in 0..cnt {
        let pid = u32le(buf, off + 8 + 8 * i)?;
        let po = u32le(buf, off + 8 + 8 * i + 4)? as usize;
        props.push((pid, off + po));
    }
    let mut cp: Option<u16> = None;
    for &(pid, po) in &props {
        if pid == 1 && po + 8 <= buf.len() && u16le(buf, po)? == 2 {
            cp = Some(u16le(buf, po + 4)?);
        }
    }
    for &(pid, po) in &props {
        if po + 4 > buf.len() {
            return Err(er(Er::U, file!(), line!()));
        }
        let vt = u16le(buf, po)?;
        if (pid == 2 || pid == 4) && vt == 0x1E {
            let n = u32le(buf, po + 4)? as usize;
            let raw = sl(buf, po + 8, po + 8 + n);
            if raw.len() < n {
                return Err(er(Er::U, file!(), line!()));
            }
            let raw = match raw.iter().position(|&c| c == 0) {
                Some(i) => &raw[..i],
                None => raw,
            };
            let s = decode_cp(raw, cp)?;
            if pid == 2 {
                out.title = Some(s)
            } else {
                out.author = Some(s)
            }
        } else if (pid == 2 || pid == 4) && vt == 0x1F {
            let n = u32le(buf, po + 4)? as usize;
            let raw = sl(buf, po + 8, po + 8 + 2 * n);
            if raw.len() < 2 * n {
                return Err(er(Er::U, file!(), line!()));
            }
            let s = utf16_replace(raw);
            let s = upto_nul(&s).to_string();
            if pid == 2 {
                out.title = Some(s)
            } else {
                out.author = Some(s)
            }
        } else if pid == 2 || pid == 4 {
            return Err(er(Er::U, file!(), line!()));
        } else if (pid == 12 || pid == 13) && vt == 0x40 {
            if po + 12 > buf.len() {
                return Err(er(Er::U, file!(), line!()));
            }
            let v = u32le(buf, po + 4)? as u64 | ((u32le(buf, po + 8)? as u64) << 32);
            if pid == 12 {
                out.created = Some(v)
            } else {
                out.modified = Some(v)
            }
        } else if pid == 12 || pid == 13 {
            return Err(er(Er::U, file!(), line!()));
        }
    }
    Ok(out)
}

fn single_cp(raw: &[u8], t: &[u32; 256]) -> R<String> {
    let mut o = String::new();
    for &b in raw {
        let c = t[b as usize];
        if c == super::cptab::BAD {
            return Err(Er::B);
        }
        o.push(char::from_u32(c).ok_or(Er::B)?);
    }
    Ok(o)
}
fn multi_cp(raw: &[u8], t: &[u32; 256], pairs: &[(u16, u32)]) -> R<String> {
    let mut o = String::new();
    let mut i = 0;
    while i < raw.len() {
        let b = raw[i];
        if t[b as usize] != super::cptab::BAD {
            o.push(char::from_u32(t[b as usize]).ok_or(Er::B)?);
            i += 1;
            continue;
        }
        if i + 1 >= raw.len() {
            return Err(Er::B);
        }
        let k = ((b as u16) << 8) | raw[i + 1] as u16;
        match pairs.binary_search_by_key(&k, |x| x.0) {
            Ok(ix) => o.push(char::from_u32(pairs[ix].1).ok_or(Er::B)?),
            Err(_) => return Err(Er::B),
        }
        i += 2;
    }
    Ok(o)
}

fn decode_cp(raw: &[u8], cp: Option<u16>) -> R<String> {
    use super::cptab::*;
    if raw.is_ascii() {
        return Ok(String::from_utf8_lossy(raw).into_owned());
    }
    match cp {
        Some(949) => multi_cp(raw, &S949, P949),
        Some(932) => multi_cp(raw, &S932, P932),
        Some(936) => multi_cp(raw, &S936, P936),
        Some(950) => multi_cp(raw, &S950, P950),
        Some(1250) => single_cp(raw, &S1250),
        Some(1251) => single_cp(raw, &S1251),
        Some(1253) => single_cp(raw, &S1253),
        Some(1254) => single_cp(raw, &S1254),
        Some(1257) => single_cp(raw, &S1257),
        Some(1258) => single_cp(raw, &S1258),
        Some(874) => single_cp(raw, &S874),
        Some(1255) => single_cp(raw, &S1255),
        Some(1256) => single_cp(raw, &S1256),
        Some(10000) => single_cp(raw, &S10000),
        Some(65001) => match std::str::from_utf8(raw) {
            Ok(s) => Ok(s.to_string()),
            Err(_) => Err(Er::B),
        },
        _ => {
            let mut v = Vec::new();
            cp1252_l1(raw, &mut v);
            Ok(v.iter().map(|&c| char::from_u32(c).unwrap()).collect())
        }
    }
}

pub struct Lists {
    pub lst: HashMap<u32, Vec<Lvl>>,
    pub lfo: Vec<(u32, Vec<(u8, Option<i32>, Option<Lvl>)>)>,
}
fn lvl(tb: &[u8], p: usize) -> R<(Lvl, usize)> {
    if p + 28 > tb.len() {
        return Err(er(Er::U, file!(), line!()));
    }
    let start = i32le(tb, p)?;
    let nfc = tb[p + 4];
    let cbc = tb[p + 24] as usize;
    let cbp = tb[p + 25] as usize;
    let mut q = p + 28;
    let papx = sl(tb, q, q + cbp);
    q += cbp;
    let chpx = sl(tb, q, q + cbc);
    q += cbc;
    if q + 2 > tb.len() {
        return Err(er(Er::U, file!(), line!()));
    }
    let cch = u16le(tb, q)? as usize;
    q += 2;
    let xst = sl(tb, q, q + 2 * cch);
    if xst.len() < 2 * cch || papx.len() < cbp || chpx.len() < cbc {
        return Err(er(Er::U, file!(), line!()));
    }
    q += 2 * cch;
    Ok((Lvl { start, nfc, papx: papx.to_vec(), xst: utf16_surrogatepass(xst) }, q))
}
pub fn parse_lists(d: &Doc) -> R<Lists> {
    let tb = &d.tb;
    let mut lst = HashMap::new();
    let mut lfo = Vec::new();
    let (fc, lcb) = d.fl(F_PLFLST);
    if lcb != 0 {
        if fc as u64 + lcb as u64 > tb.len() as u64 || lcb < 2 {
            return Err(er(Er::U, file!(), line!()));
        }
        let n = u16le(tb, fc as usize)? as usize;
        let mut heads = Vec::new();
        let mut p = fc as usize + 2;
        for _ in 0..n {
            if p + 28 > tb.len() {
                return Err(er(Er::U, file!(), line!()));
            }
            let lsid = u32le(tb, p)?;
            let simple = tb[p + 26] & 1;
            heads.push((lsid, simple));
            p += 28;
        }
        for (lsid, simple) in heads {
            let mut lv = Vec::new();
            for _ in 0..(if simple != 0 { 1 } else { 9 }) {
                let (x, np) = lvl(tb, p)?;
                p = np;
                lv.push(x);
            }
            lst.insert(lsid, lv);
        }
    }
    let (fc, lcb) = d.fl(F_PLFLFO);
    if lcb != 0 {
        if fc as u64 + lcb as u64 > tb.len() as u64 || lcb < 4 {
            return Err(er(Er::U, file!(), line!()));
        }
        let n = u32le(tb, fc as usize)? as usize;
        if n > 5000 {
            return Err(er(Er::U, file!(), line!()));
        }
        let mut lfos = Vec::new();
        let mut p = fc as usize + 4;
        for _ in 0..n {
            if p + 16 > tb.len() {
                return Err(er(Er::U, file!(), line!()));
            }
            let lsid = u32le(tb, p)?;
            let clfolvl = tb[p + 12] as usize;
            lfos.push((lsid, clfolvl));
            p += 16;
        }
        for (lsid, clfolvl) in lfos {
            p += 4;
            let mut ov = Vec::new();
            for _ in 0..clfolvl {
                if p + 8 > tb.len() {
                    return Err(er(Er::U, file!(), line!()));
                }
                let sa = i32le(tb, p)?;
                let bits = u32le(tb, p + 4)?;
                p += 8;
                let mut l = None;
                if bits & 0x20 != 0 {
                    let (x, np) = lvl(tb, p)?;
                    p = np;
                    l = Some(x);
                }
                ov.push(((bits & 0xF) as u8, if bits & 0x10 != 0 { Some(sa) } else { None }, l));
            }
            lfo.push((lsid, ov));
        }
    }
    Ok(Lists { lst, lfo })
}

pub fn decode_cp_pub(raw: &[u8], cp: Option<u16>) -> R<String> {
    decode_cp(raw, cp)
}

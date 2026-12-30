// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-FileCopyrightText: Copyright (c) 2004-2016 Yusuke Shinyama
// SPDX-FileCopyrightText: Copyright (c) 2015 Jeremy Singer-Vine
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0 AND MIT
// Derived from pdfminer.six (MIT, (c) Yusuke Shinyama) and pdfplumber (MIT, (c) Jeremy Singer-Vine), translated to Rust. See THIRD_PARTY_NOTICES.
fn bad<T>(m: &str) -> Result<T, String> {
    Err(format!("jpeg: {}", m))
}
struct Huff {
    mincode: [i32; 17],
    maxcode: [i32; 18],
    valptr: [i32; 17],
    vals: Vec<u8>,
}
fn build(counts: &[u8], vals: &[u8]) -> Huff {
    let mut h = Huff { mincode: [0; 17], maxcode: [-1; 18], valptr: [0; 17], vals: vals.to_vec() };
    let (mut code, mut k) = (0i32, 0i32);
    for l in 1..=16usize {
        h.valptr[l] = k;
        h.mincode[l] = code;
        code += counts[l - 1] as i32;
        k += counts[l - 1] as i32;
        h.maxcode[l] = if counts[l - 1] > 0 { code - 1 } else { -1 };
        code <<= 1;
    }
    h
}
struct Bits<'a> {
    d: &'a [u8],
    p: usize,
    acc: u32,
    n: u32,
}
impl<'a> Bits<'a> {
    fn bit(&mut self) -> Result<u32, String> {
        if self.n == 0 {
            if self.p >= self.d.len() {
                return bad("eof");
            }
            let b = self.d[self.p];
            self.p += 1;
            if b == 0xFF {
                if self.p >= self.d.len() {
                    return bad("eof");
                }
                let n = self.d[self.p];
                if n == 0 {
                    self.p += 1;
                } else {
                    return bad("marker in scan");
                }
            }
            self.acc = b as u32;
            self.n = 8;
        }
        self.n -= 1;
        Ok((self.acc >> self.n) & 1)
    }
    fn bits(&mut self, k: u32) -> Result<i32, String> {
        let mut v = 0i32;
        for _ in 0..k {
            v = (v << 1) | self.bit()? as i32;
        }
        Ok(v)
    }
    fn decode(&mut self, h: &Huff) -> Result<u8, String> {
        let mut code = 0i32;
        for l in 1..=16usize {
            code = (code << 1) | self.bit()? as i32;
            if h.maxcode[l] >= 0 && code <= h.maxcode[l] && code >= h.mincode[l] {
                let i = (h.valptr[l] + code - h.mincode[l]) as usize;
                return h.vals.get(i).copied().ok_or_else(|| "jpeg: bad huffman".to_string());
            }
        }
        bad("bad code")
    }
    fn align(&mut self) {
        self.n = 0;
    }
}
fn ext(v: i32, s: u32) -> i32 {
    if s == 0 {
        0
    } else if v < (1 << (s - 1)) {
        v - (1 << s) + 1
    } else {
        v
    }
}
struct Comp {
    id: u8,
    h: usize,
    v: usize,
    tq: usize,
    dc: Vec<i32>,
    ac_nz: Vec<bool>,
    bw: usize,
    bh: usize,
    seen: bool,
}
pub fn jpeg_blank(raw: &[u8]) -> Result<bool, String> {
    if raw.len() < 4 || raw[0] != 0xFF || raw[1] != 0xD8 {
        return bad("no SOI");
    }
    let mut p = 2usize;
    let mut q: [Option<[u16; 64]>; 4] = [None; 4];
    let mut dch: [Option<Huff>; 4] = [None, None, None, None];
    let mut ach: [Option<Huff>; 4] = [None, None, None, None];
    let mut comps: Vec<Comp> = vec![];
    let (mut w, mut h) = (0usize, 0usize);
    let (mut hmax, mut vmax) = (1usize, 1usize);
    let mut ri = 0usize;
    let mut sof = false;
    loop {
        if p + 4 > raw.len() {
            return bad("eof markers");
        }
        if raw[p] != 0xFF {
            return bad("marker expected");
        }
        let m = raw[p + 1];
        if m == 0xFF {
            p += 1;
            continue;
        }
        if m == 0xD9 {
            break;
        }
        let len = ((raw[p + 2] as usize) << 8) | raw[p + 3] as usize;
        if len < 2 || p + 2 + len > raw.len() {
            return bad("segment length");
        }
        let seg = &raw[p + 4..p + 2 + len];
        match m {
            0xDB => {
                let mut i = 0;
                while i < seg.len() {
                    let (pq, tq) = (seg[i] >> 4, (seg[i] & 15) as usize);
                    i += 1;
                    if tq > 3 || pq > 1 {
                        return bad("dqt");
                    }
                    let mut t = [0u16; 64];
                    for k in 0..64 {
                        if pq == 0 {
                            t[k] = *seg.get(i).ok_or("dqt eof")? as u16;
                            i += 1;
                        } else {
                            t[k] = (((*seg.get(i).ok_or("dqt eof")?) as u16) << 8) | *seg.get(i + 1).ok_or("dqt eof")? as u16;
                            i += 2;
                        }
                    }
                    q[tq] = Some(t);
                }
            }
            0xC0 | 0xC1 => {
                if sof || seg.len() < 6 || seg[0] != 8 {
                    return bad("sof");
                }
                sof = true;
                h = ((seg[1] as usize) << 8) | seg[2] as usize;
                w = ((seg[3] as usize) << 8) | seg[4] as usize;
                let n = seg[5] as usize;
                if w == 0 || h == 0 || !(n == 1 || n == 3) || seg.len() < 6 + 3 * n {
                    return bad("sof dims");
                }
                for c in 0..n {
                    let (id, hv, tq) = (seg[6 + 3 * c], seg[7 + 3 * c], seg[8 + 3 * c] as usize);
                    let (ch, cv) = ((hv >> 4) as usize, (hv & 15) as usize);
                    if ch == 0 || cv == 0 || ch > 4 || cv > 4 || tq > 3 {
                        return bad("sampling");
                    }
                    hmax = hmax.max(ch);
                    vmax = vmax.max(cv);
                    comps.push(Comp { id, h: ch, v: cv, tq, dc: vec![], ac_nz: vec![], bw: 0, bh: 0, seen: false });
                }
            }
            0xC2 | 0xC3 | 0xC5..=0xC7 | 0xC9..=0xCB | 0xCD..=0xCF => return bad("not baseline"),
            0xEE => return bad("adobe"),
            0xC4 => {
                let mut i = 0;
                while i + 17 <= seg.len() {
                    let (tc, th) = (seg[i] >> 4, (seg[i] & 15) as usize);
                    let counts = &seg[i + 1..i + 17];
                    let tot: usize = counts.iter().map(|&c| c as usize).sum();
                    if i + 17 + tot > seg.len() || th > 3 || tc > 1 {
                        return bad("dht");
                    }
                    let hf = build(counts, &seg[i + 17..i + 17 + tot]);
                    if tc == 0 {
                        dch[th] = Some(hf);
                    } else {
                        ach[th] = Some(hf);
                    }
                    i += 17 + tot;
                }
            }
            0xDD => {
                if seg.len() < 2 {
                    return bad("dri");
                }
                ri = ((seg[0] as usize) << 8) | seg[1] as usize;
            }
            0xDA => {
                if !sof {
                    return bad("sos before sof");
                }
                let ns = seg[0] as usize;
                if ns == 0 || ns > comps.len() || seg.len() < 1 + 2 * ns + 3 || seg[1 + 2 * ns] != 0 || seg[2 + 2 * ns] != 63 || seg[3 + 2 * ns] != 0 {
                    return bad("sos");
                }
                let mut sc: Vec<(usize, usize, usize)> = vec![];
                for k in 0..ns {
                    let (cid, t) = (seg[1 + 2 * k], seg[2 + 2 * k]);
                    let ci = comps.iter().position(|c| c.id == cid).ok_or("sos comp")?;
                    sc.push((ci, (t >> 4) as usize, (t & 15) as usize));
                }
                let mcux = (w + 8 * hmax - 1) / (8 * hmax);
                let mcuy = (h + 8 * vmax - 1) / (8 * vmax);
                let mut bits = Bits { d: raw, p: p + 2 + len, acc: 0, n: 0 };
                let mut pred = vec![0i32; sc.len()];
                let (nmx, nmy);
                if ns == 1 {
                    let c = &comps[sc[0].0];
                    let cw = (w * c.h + hmax - 1) / hmax;
                    let chh = (h * c.v + vmax - 1) / vmax;
                    nmx = (cw + 7) / 8;
                    nmy = (chh + 7) / 8;
                } else {
                    nmx = mcux;
                    nmy = mcuy;
                }
                for &(ci, _, _) in &sc {
                    let c = &mut comps[ci];
                    if c.seen {
                        return bad("component twice");
                    }
                    c.seen = true;
                    c.bw = if ns == 1 { nmx } else { mcux * c.h };
                    c.bh = if ns == 1 { nmy } else { mcuy * c.v };
                    c.dc = vec![0; c.bw * c.bh];
                    c.ac_nz = vec![false; c.bw * c.bh];
                }
                let mut cnt = 0usize;
                for my in 0..nmy {
                    for mx in 0..nmx {
                        if ri > 0 && cnt > 0 && cnt % ri == 0 {
                            bits.align();
                            if bits.p + 1 >= raw.len() || raw[bits.p] != 0xFF || !(0xD0..=0xD7).contains(&raw[bits.p + 1]) {
                                return bad("restart");
                            }
                            bits.p += 2;
                            pred.iter_mut().for_each(|x| *x = 0);
                        }
                        cnt += 1;
                        for (si, &(ci, td, ta)) in sc.iter().enumerate() {
                            let (ch, cv) = if ns == 1 { (1, 1) } else { (comps[ci].h, comps[ci].v) };
                            let dt = dch[td].as_ref().ok_or("dc table")?;
                            let at = ach[ta].as_ref().ok_or("ac table")?;
                            for by in 0..cv {
                                for bx in 0..ch {
                                    let s = bits.decode(dt)? as u32;
                                    if s > 11 {
                                        return bad("dc size");
                                    }
                                    let diff = ext(bits.bits(s)?, s);
                                    pred[si] += diff;
                                    let mut nz = false;
                                    let mut k = 1;
                                    while k < 64 {
                                        let rs = bits.decode(at)?;
                                        let (r, s2) = ((rs >> 4) as usize, (rs & 15) as u32);
                                        if s2 == 0 {
                                            if r == 15 {
                                                k += 16;
                                                continue;
                                            }
                                            break;
                                        }
                                        k += r;
                                        if k > 63 {
                                            return bad("ac index");
                                        }
                                        let v = ext(bits.bits(s2)?, s2);
                                        if v != 0 {
                                            nz = true;
                                        }
                                        k += 1;
                                    }
                                    let c = &mut comps[ci];
                                    let (gx, gy) = (mx * ch + bx, my * cv + by);
                                    let idx = gy * c.bw + gx;
                                    c.dc[idx] = pred[si];
                                    c.ac_nz[idx] = nz;
                                }
                            }
                        }
                    }
                }
                p = bits.p;
                while p + 1 < raw.len() && !(raw[p] == 0xFF && raw[p + 1] != 0 && !(0xD0..=0xD7).contains(&raw[p + 1])) {
                    p += 1;
                }
                continue;
            }
            _ => {}
        }
        p += 2 + len;
    }
    if !sof || comps.iter().any(|c| !c.seen) {
        return bad("incomplete");
    }
    let qt = |c: &Comp| -> Result<[u16; 64], String> { q[c.tq].ok_or_else(|| "jpeg: no quant table".to_string()) };
    let mean = |c: &Comp, i: usize, t: &[u16; 64]| -> f64 { (c.dc[i] as f64) * (t[0] as f64) / 8.0 + 128.0 };
    let mut kconst: Vec<f64> = vec![];
    for c in comps.iter().skip(1) {
        if c.ac_nz.iter().any(|&b| b) {
            return bad("chroma ac");
        }
        let t = qt(c)?;
        let m0 = mean(c, 0, &t);
        if c.dc.iter().any(|&d| (d as f64 * t[0] as f64 / 8.0 + 128.0 - m0).abs() > 1e-9) {
            return bad("chroma not constant");
        }
        kconst.push(m0);
    }
    let y = &comps[0];
    let ty = qt(y)?;
    let any_ac = y.ac_nz.iter().any(|&b| b);
    let (vw, vh) = (w / 8, h / 8);
    let ys = comps[0].h == hmax && comps[0].v == vmax;
    if !ys {
        return bad("luma subsampled");
    }
    let (mut lo, mut hi, mut n) = (f64::MAX, f64::MIN, 0usize);
    for by in 0..vh.min(y.bh) {
        for bx in 0..vw.min(y.bw) {
            let m = mean(y, by * y.bw + bx, &ty);
            lo = lo.min(m);
            hi = hi.max(m);
            n += 1;
        }
    }
    if n > 0 && hi - lo > 5.5 {
        let ks: Vec<f64> = if comps.len() == 1 {
            vec![0.0]
        } else {
            let (cb, cr) = (kconst[0] - 128.0, kconst[1] - 128.0);
            vec![1.402 * cr, -0.344136 * cb - 0.714136 * cr, 1.772 * cb]
        };
        let cl = |x: f64| x.clamp(0.0, 255.0);
        if ks.iter().any(|k| cl(hi + k) - cl(lo + k) > 5.5) {
            return Ok(false);
        }
        return bad("range after clamp");
    }
    if !any_ac {
        let (mut lo, mut hi) = (f64::MAX, f64::MIN);
        for i in 0..y.dc.len() {
            let m = mean(y, i, &ty);
            lo = lo.min(m);
            hi = hi.max(m);
        }
        if hi - lo <= 1.0 {
            return Ok(true);
        }
    }
    bad("undecided")
}

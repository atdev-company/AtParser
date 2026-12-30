// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-FileCopyrightText: Copyright (c) 2004-2016 Yusuke Shinyama
// SPDX-FileCopyrightText: Copyright (c) 2015 Jeremy Singer-Vine
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0 AND MIT
// Derived from pdfminer.six (MIT, (c) Yusuke Shinyama) and pdfplumber (MIT, (c) Jeremy Singer-Vine), translated to Rust. See THIRD_PARTY_NOTICES.
use super::md5::md5;

fn bad<T>(m: &str) -> Result<T, String> {
    Err(m.to_string())
}

pub fn rc4(key: &[u8], data: &[u8]) -> Vec<u8> {
    let mut s: Vec<u8> = (0..=255u8).collect();
    let mut j = 0usize;
    for i in 0..256 {
        j = (j + s[i] as usize + key[i % key.len()] as usize) % 256;
        s.swap(i, j);
    }
    let (mut i, mut j) = (0usize, 0usize);
    data.iter()
        .map(|&c| {
            i = (i + 1) % 256;
            j = (j + s[i] as usize) % 256;
            s.swap(i, j);
            c ^ s[(s[i] as usize + s[j] as usize) % 256]
        })
        .collect()
}

fn xt(x: u8) -> u8 {
    (x << 1) ^ if x & 0x80 != 0 { 0x1b } else { 0 }
}
fn gmul(mut a: u8, mut b: u8) -> u8 {
    let mut p = 0;
    while b != 0 {
        if b & 1 != 0 {
            p ^= a;
        }
        a = xt(a);
        b >>= 1;
    }
    p
}
struct Tabs {
    sbox: [u8; 256],
    inv: [u8; 256],
}
fn tabs() -> &'static Tabs {
    static T: std::sync::OnceLock<Tabs> = std::sync::OnceLock::new();
    T.get_or_init(|| {
        let mut sbox = [0u8; 256];
        let mut inv = [0u8; 256];
        for x in 0..256usize {
            let mut b = 0u8;
            if x != 0 {
                for y in 1..256usize {
                    if gmul(x as u8, y as u8) == 1 {
                        b = y as u8;
                        break;
                    }
                }
            }
            let s = b ^ b.rotate_left(1) ^ b.rotate_left(2) ^ b.rotate_left(3) ^ b.rotate_left(4) ^ 0x63;
            sbox[x] = s;
            inv[s as usize] = x as u8;
        }
        Tabs { sbox, inv }
    })
}
struct Aes {
    rk: Vec<[u8; 16]>,
}
impl Aes {
    fn new(key: &[u8]) -> Result<Aes, String> {
        let nk = key.len() / 4;
        if !(key.len() == 16 || key.len() == 32) {
            return bad("aes key size");
        }
        let nr = nk + 6;
        let t = tabs();
        let mut w: Vec<[u8; 4]> = key.chunks(4).map(|c| [c[0], c[1], c[2], c[3]]).collect();
        let mut rcon = 1u8;
        for i in nk..4 * (nr + 1) {
            let mut tmp = w[i - 1];
            if i % nk == 0 {
                tmp = [t.sbox[tmp[1] as usize] ^ rcon, t.sbox[tmp[2] as usize], t.sbox[tmp[3] as usize], t.sbox[tmp[0] as usize]];
                rcon = xt(rcon);
            } else if nk > 6 && i % nk == 4 {
                tmp = [t.sbox[tmp[0] as usize], t.sbox[tmp[1] as usize], t.sbox[tmp[2] as usize], t.sbox[tmp[3] as usize]];
            }
            let p = w[i - nk];
            w.push([p[0] ^ tmp[0], p[1] ^ tmp[1], p[2] ^ tmp[2], p[3] ^ tmp[3]]);
        }
        let rk = (0..=nr)
            .map(|r| {
                let mut k = [0u8; 16];
                for c in 0..4 {
                    k[4 * c..4 * c + 4].copy_from_slice(&w[4 * r + c]);
                }
                k
            })
            .collect();
        Ok(Aes { rk })
    }
    fn add(s: &mut [u8; 16], k: &[u8; 16]) {
        for i in 0..16 {
            s[i] ^= k[i];
        }
    }
    fn enc_block(&self, b: &mut [u8; 16]) {
        let t = tabs();
        let nr = self.rk.len() - 1;
        Self::add(b, &self.rk[0]);
        for r in 1..=nr {
            for x in b.iter_mut() {
                *x = t.sbox[*x as usize];
            }
            let o = *b;
            for c in 0..4 {
                for row in 0..4 {
                    b[4 * c + row] = o[4 * ((c + row) % 4) + row];
                }
            }
            if r != nr {
                for c in 0..4 {
                    let a = [b[4 * c], b[4 * c + 1], b[4 * c + 2], b[4 * c + 3]];
                    b[4 * c] = xt(a[0]) ^ (xt(a[1]) ^ a[1]) ^ a[2] ^ a[3];
                    b[4 * c + 1] = a[0] ^ xt(a[1]) ^ (xt(a[2]) ^ a[2]) ^ a[3];
                    b[4 * c + 2] = a[0] ^ a[1] ^ xt(a[2]) ^ (xt(a[3]) ^ a[3]);
                    b[4 * c + 3] = (xt(a[0]) ^ a[0]) ^ a[1] ^ a[2] ^ xt(a[3]);
                }
            }
            Self::add(b, &self.rk[r]);
        }
    }
    fn dec_block(&self, b: &mut [u8; 16]) {
        let t = tabs();
        let nr = self.rk.len() - 1;
        Self::add(b, &self.rk[nr]);
        for r in (0..nr).rev() {
            let o = *b;
            for c in 0..4 {
                for row in 0..4 {
                    b[4 * ((c + row) % 4) + row] = o[4 * c + row];
                }
            }
            for x in b.iter_mut() {
                *x = t.inv[*x as usize];
            }
            Self::add(b, &self.rk[r]);
            if r != 0 {
                for c in 0..4 {
                    let a = [b[4 * c], b[4 * c + 1], b[4 * c + 2], b[4 * c + 3]];
                    b[4 * c] = gmul(a[0], 14) ^ gmul(a[1], 11) ^ gmul(a[2], 13) ^ gmul(a[3], 9);
                    b[4 * c + 1] = gmul(a[0], 9) ^ gmul(a[1], 14) ^ gmul(a[2], 11) ^ gmul(a[3], 13);
                    b[4 * c + 2] = gmul(a[0], 13) ^ gmul(a[1], 9) ^ gmul(a[2], 14) ^ gmul(a[3], 11);
                    b[4 * c + 3] = gmul(a[0], 11) ^ gmul(a[1], 13) ^ gmul(a[2], 9) ^ gmul(a[3], 14);
                }
            }
        }
    }
}
pub fn cbc_decrypt(key: &[u8], iv: &[u8], data: &[u8]) -> Result<Vec<u8>, String> {
    if iv.len() != 16 {
        return bad("aes iv size");
    }
    let a = Aes::new(key)?;
    let mut prev = [0u8; 16];
    prev.copy_from_slice(iv);
    let mut out = Vec::with_capacity(data.len());
    for ch in data.chunks_exact(16) {
        let mut b = [0u8; 16];
        b.copy_from_slice(ch);
        let c = b;
        a.dec_block(&mut b);
        for i in 0..16 {
            b[i] ^= prev[i];
        }
        out.extend_from_slice(&b);
        prev = c;
    }
    Ok(out)
}
pub fn cbc_encrypt(key: &[u8], iv: &[u8], data: &[u8]) -> Result<Vec<u8>, String> {
    let a = Aes::new(key)?;
    let mut prev = [0u8; 16];
    prev.copy_from_slice(iv);
    let mut out = Vec::with_capacity(data.len());
    for ch in data.chunks_exact(16) {
        let mut b = [0u8; 16];
        for i in 0..16 {
            b[i] = ch[i] ^ prev[i];
        }
        a.enc_block(&mut b);
        out.extend_from_slice(&b);
        prev = b;
    }
    Ok(out)
}
fn unpad_aes(p: Vec<u8>) -> Vec<u8> {
    if p.is_empty() {
        return p;
    }
    let pad = *p.last().unwrap() as usize;
    if pad > 16 || pad > p.len() {
        return p;
    }
    if p[p.len() - pad..].iter().all(|&x| x as usize == pad) {
        return p[..p.len() - pad].to_vec();
    }
    p
}

fn sha256(data: &[u8]) -> Vec<u8> {
    const K: [u32; 64] = [
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5, 0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da,
        0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
        0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3, 0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
    ];
    let mut h: [u32; 8] = [0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab, 0x5be0cd19];
    let mut m = data.to_vec();
    m.push(0x80);
    while m.len() % 64 != 56 {
        m.push(0);
    }
    m.extend_from_slice(&((data.len() as u64) * 8).to_be_bytes());
    for ch in m.chunks(64) {
        let mut w = [0u32; 64];
        for i in 0..16 {
            w[i] = u32::from_be_bytes([ch[4 * i], ch[4 * i + 1], ch[4 * i + 2], ch[4 * i + 3]]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16].wrapping_add(s0).wrapping_add(w[i - 7]).wrapping_add(s1);
        }
        let mut v = h;
        for i in 0..64 {
            let s1 = v[4].rotate_right(6) ^ v[4].rotate_right(11) ^ v[4].rotate_right(25);
            let chh = (v[4] & v[5]) ^ (!v[4] & v[6]);
            let t1 = v[7].wrapping_add(s1).wrapping_add(chh).wrapping_add(K[i]).wrapping_add(w[i]);
            let s0 = v[0].rotate_right(2) ^ v[0].rotate_right(13) ^ v[0].rotate_right(22);
            let maj = (v[0] & v[1]) ^ (v[0] & v[2]) ^ (v[1] & v[2]);
            let t2 = s0.wrapping_add(maj);
            v = [t1.wrapping_add(t2), v[0], v[1], v[2], v[3].wrapping_add(t1), v[4], v[5], v[6]];
        }
        for i in 0..8 {
            h[i] = h[i].wrapping_add(v[i]);
        }
    }
    h.iter().flat_map(|x| x.to_be_bytes()).collect()
}
fn sha512_gen(data: &[u8], init: [u64; 8], outlen: usize) -> Vec<u8> {
    const K: [u64; 80] = [
        0x428a2f98d728ae22, 0x7137449123ef65cd, 0xb5c0fbcfec4d3b2f, 0xe9b5dba58189dbbc, 0x3956c25bf348b538, 0x59f111f1b605d019, 0x923f82a4af194f9b, 0xab1c5ed5da6d8118, 0xd807aa98a3030242, 0x12835b0145706fbe, 0x243185be4ee4b28c, 0x550c7dc3d5ffb4e2, 0x72be5d74f27b896f, 0x80deb1fe3b1696b1, 0x9bdc06a725c71235, 0xc19bf174cf692694,
        0xe49b69c19ef14ad2, 0xefbe4786384f25e3, 0x0fc19dc68b8cd5b5, 0x240ca1cc77ac9c65, 0x2de92c6f592b0275, 0x4a7484aa6ea6e483, 0x5cb0a9dcbd41fbd4, 0x76f988da831153b5, 0x983e5152ee66dfab, 0xa831c66d2db43210, 0xb00327c898fb213f, 0xbf597fc7beef0ee4, 0xc6e00bf33da88fc2, 0xd5a79147930aa725, 0x06ca6351e003826f, 0x142929670a0e6e70,
        0x27b70a8546d22ffc, 0x2e1b21385c26c926, 0x4d2c6dfc5ac42aed, 0x53380d139d95b3df, 0x650a73548baf63de, 0x766a0abb3c77b2a8, 0x81c2c92e47edaee6, 0x92722c851482353b, 0xa2bfe8a14cf10364, 0xa81a664bbc423001, 0xc24b8b70d0f89791, 0xc76c51a30654be30, 0xd192e819d6ef5218, 0xd69906245565a910, 0xf40e35855771202a, 0x106aa07032bbd1b8,
        0x19a4c116b8d2d0c8, 0x1e376c085141ab53, 0x2748774cdf8eeb99, 0x34b0bcb5e19b48a8, 0x391c0cb3c5c95a63, 0x4ed8aa4ae3418acb, 0x5b9cca4f7763e373, 0x682e6ff3d6b2b8a3, 0x748f82ee5defb2fc, 0x78a5636f43172f60, 0x84c87814a1f0ab72, 0x8cc702081a6439ec, 0x90befffa23631e28, 0xa4506cebde82bde9, 0xbef9a3f7b2c67915, 0xc67178f2e372532b,
        0xca273eceea26619c, 0xd186b8c721c0c207, 0xeada7dd6cde0eb1e, 0xf57d4f7fee6ed178, 0x06f067aa72176fba, 0x0a637dc5a2c898a6, 0x113f9804bef90dae, 0x1b710b35131c471b, 0x28db77f523047d84, 0x32caab7b40c72493, 0x3c9ebe0a15c9bebc, 0x431d67c49c100d4c, 0x4cc5d4becb3e42b6, 0x597f299cfc657e2a, 0x5fcb6fab3ad6faec, 0x6c44198c4a475817,
    ];
    let mut h = init;
    let mut m = data.to_vec();
    m.push(0x80);
    while m.len() % 128 != 112 {
        m.push(0);
    }
    m.extend_from_slice(&((data.len() as u128) * 8).to_be_bytes());
    for ch in m.chunks(128) {
        let mut w = [0u64; 80];
        for i in 0..16 {
            let mut b = [0u8; 8];
            b.copy_from_slice(&ch[8 * i..8 * i + 8]);
            w[i] = u64::from_be_bytes(b);
        }
        for i in 16..80 {
            let s0 = w[i - 15].rotate_right(1) ^ w[i - 15].rotate_right(8) ^ (w[i - 15] >> 7);
            let s1 = w[i - 2].rotate_right(19) ^ w[i - 2].rotate_right(61) ^ (w[i - 2] >> 6);
            w[i] = w[i - 16].wrapping_add(s0).wrapping_add(w[i - 7]).wrapping_add(s1);
        }
        let mut v = h;
        for i in 0..80 {
            let s1 = v[4].rotate_right(14) ^ v[4].rotate_right(18) ^ v[4].rotate_right(41);
            let chh = (v[4] & v[5]) ^ (!v[4] & v[6]);
            let t1 = v[7].wrapping_add(s1).wrapping_add(chh).wrapping_add(K[i]).wrapping_add(w[i]);
            let s0 = v[0].rotate_right(28) ^ v[0].rotate_right(34) ^ v[0].rotate_right(39);
            let maj = (v[0] & v[1]) ^ (v[0] & v[2]) ^ (v[1] & v[2]);
            let t2 = s0.wrapping_add(maj);
            v = [t1.wrapping_add(t2), v[0], v[1], v[2], v[3].wrapping_add(t1), v[4], v[5], v[6]];
        }
        for i in 0..8 {
            h[i] = h[i].wrapping_add(v[i]);
        }
    }
    let mut o: Vec<u8> = h.iter().flat_map(|x| x.to_be_bytes()).collect();
    o.truncate(outlen);
    o
}
fn sha384(d: &[u8]) -> Vec<u8> {
    sha512_gen(d, [0xcbbb9d5dc1059ed8, 0x629a292a367cd507, 0x9159015a3070dd17, 0x152fecd8f70e5939, 0x67332667ffc00b31, 0x8eb44a8768581511, 0xdb0c2e0d64f98fa7, 0x47b5481dbefa4fa4], 48)
}
fn sha512(d: &[u8]) -> Vec<u8> {
    sha512_gen(d, [0x6a09e667f3bcc908, 0xbb67ae8584caa73b, 0x3c6ef372fe94f82b, 0xa54ff53a5f1d36f1, 0x510e527fade682d1, 0x9b05688c2b3e6c1f, 0x1f83d9abfb41bd6b, 0x5be0cd19137e2179], 64)
}
pub fn hashes_selftest() -> (Vec<u8>, Vec<u8>, Vec<u8>, Vec<u8>, Vec<u8>) {
    let d = b"abc";
    (sha256(d), sha384(d), sha512(d), cbc_encrypt(&[1u8; 16], &[2u8; 16], &[3u8; 32]).unwrap(), cbc_decrypt(&[1u8; 32], &[2u8; 16], &[3u8; 32]).unwrap())
}

const PAD: &[u8; 32] = b"(\xbfN^Nu\x8aAd\x00NV\xff\xfa\x01\x08..\x00\xb6\xd0h>\x80/\x0c\xa9\xfedSiz";

#[derive(Clone, Copy, PartialEq)]
enum M {
    Rc4,
    Aes128,
    Aes256,
    Identity,
}
pub struct Crypt {
    key: Vec<u8>,
    v4: bool,
    encrypt_metadata: bool,
    strf: M,
}
pub struct Params {
    pub v: i64,
    pub r: i64,
    pub p: i64,
    pub o: Vec<u8>,
    pub u: Vec<u8>,
    pub length: i64,
    pub docid0: Vec<u8>,
    pub oe: Vec<u8>,
    pub ue: Vec<u8>,
    pub encrypt_metadata: bool,
    pub cf: Option<(String, String, Vec<(String, String)>)>,
}
fn pack_le32(x: i64) -> Result<[u8; 4], String> {
    if !(0..(1i64 << 32)).contains(&x) {
        return bad("struct.pack range");
    }
    Ok((x as u32).to_le_bytes())
}
fn mdv(v: &[&[u8]]) -> [u8; 16] {
    md5(&v.concat())
}
fn xor_key(k: &[u8], i: u8) -> Vec<u8> {
    k.iter().map(|c| c ^ i).collect()
}
impl Crypt {
    pub fn new(pr: &Params) -> Result<Crypt, String> {
        let (v4, aes256) = match pr.v {
            1 | 2 => (false, false),
            4 => (true, false),
            5 => (true, true),
            _ => return bad("unknown algorithm"),
        };
        let sup: &[i64] = match pr.v {
            1 | 2 => &[2, 3],
            4 => &[4],
            _ => &[5, 6],
        };
        if !sup.contains(&pr.r) {
            return bad("unsupported revision");
        }
        let mut length = pr.length;
        let mut strf = M::Rc4;
        if v4 {
            length = if aes256 { 256 } else { 128 };
            let (stmf, sf, cf) = pr.cf.as_ref().ok_or("no CF")?;
            if stmf != sf {
                return bad("unsupported crypt filter");
            }
            let mut found: Option<M> = if sf == "Identity" { Some(M::Identity) } else { None };
            for (nm, cfm) in cf {
                let m = match (aes256, cfm.as_str()) {
                    (false, "V2") => M::Rc4,
                    (false, "AESV2") => M::Aes128,
                    (true, "AESV3") => M::Aes256,
                    _ => return bad("unknown crypt filter method"),
                };
                if nm == sf && sf != "Identity" {
                    found = Some(m);
                }
            }
            strf = found.ok_or("undefined crypt filter")?;
        }
        let key = if aes256 { Self::auth5(pr)? } else { Self::auth(pr, length)? };
        Ok(Crypt { key, v4, encrypt_metadata: pr.encrypt_metadata, strf })
    }
    fn compute_key(pr: &Params, pw: &[u8], length: i64) -> Result<Vec<u8>, String> {
        let mut p = pw.to_vec();
        p.extend_from_slice(PAD);
        p.truncate(32);
        let pk = pack_le32(pr.p)?;
        let mut parts: Vec<&[u8]> = vec![&p, &pr.o, &pk, &pr.docid0];
        if pr.r >= 4 && !pr.encrypt_metadata {
            parts.push(b"\xff\xff\xff\xff");
        }
        let mut res = mdv(&parts).to_vec();
        let mut n = 5usize;
        if pr.r >= 3 {
            if length < 0 {
                return bad("length");
            }
            n = (length / 8) as usize;
            if n > 16 {
                n = 16.min(n);
            }
            for _ in 0..50 {
                res = md5(&res[..n.min(res.len())]).to_vec();
            }
        }
        res.truncate(n);
        Ok(res)
    }
    fn compute_u(pr: &Params, key: &[u8]) -> Result<Vec<u8>, String> {
        if key.is_empty() {
            return bad("empty key");
        }
        if pr.r == 2 {
            return Ok(rc4(key, PAD));
        }
        let h = mdv(&[PAD, &pr.docid0]);
        let mut result = rc4(key, &h);
        for i in 1..20u8 {
            result = rc4(&xor_key(key, i), &result);
        }
        let r2 = result.clone();
        result.extend_from_slice(&r2);
        Ok(result)
    }
    fn auth_user(pr: &Params, pw: &[u8], length: i64) -> Result<Option<Vec<u8>>, String> {
        let key = Self::compute_key(pr, pw, length)?;
        let u = Self::compute_u(pr, &key)?;
        let ok = if pr.r == 2 { u == pr.u } else { u[..16.min(u.len())] == pr.u[..16.min(pr.u.len())] };
        Ok(if ok { Some(key) } else { None })
    }
    fn auth(pr: &Params, length: i64) -> Result<Vec<u8>, String> {
        let pw: &[u8] = b"";
        if let Some(k) = Self::auth_user(pr, pw, length)? {
            return Ok(k);
        }
        let mut p = pw.to_vec();
        p.extend_from_slice(PAD);
        p.truncate(32);
        let mut h = md5(&p).to_vec();
        if pr.r >= 3 {
            for _ in 0..50 {
                h = md5(&h).to_vec();
            }
        }
        let n = if pr.r >= 3 { (length / 8).clamp(0, 16) as usize } else { 5 };
        let key = h[..n].to_vec();
        if key.is_empty() {
            return bad("empty owner key");
        }
        let up = if pr.r == 2 {
            rc4(&key, &pr.o)
        } else {
            let mut up = pr.o.clone();
            for i in (0..20u8).rev() {
                up = rc4(&xor_key(&key, i), &up);
            }
            up
        };
        match Self::auth_user(pr, &up, length)? {
            Some(k) => Ok(k),
            None => bad("password incorrect"),
        }
    }
    fn hash5(pr: &Params, pw: &[u8], salt: &[u8], vector: Option<&[u8]>) -> Result<Vec<u8>, String> {
        let mut init = pw.to_vec();
        init.extend_from_slice(if pr.r == 6 { &salt[..salt.len().min(8)] } else { salt });
        if let Some(v) = vector {
            init.extend_from_slice(v);
        }
        let mut k = sha256(&init);
        if pr.r == 5 {
            return Ok(k);
        }
        let (mut round, mut last) = (0usize, 0usize);
        while round < 64 || last > round.wrapping_sub(32) {
            let mut one = pw.to_vec();
            one.extend_from_slice(&k);
            if let Some(v) = vector {
                one.extend_from_slice(v);
            }
            let k1: Vec<u8> = one.repeat(64);
            let e = cbc_encrypt(&k[..16], &k[16..32], &k1)?;
            let m3: usize = e[..16].iter().map(|b| (*b as usize) % 3).sum::<usize>() % 3;
            k = match m3 {
                0 => sha256(&e),
                1 => sha384(&e),
                _ => sha512(&e),
            };
            last = *e.last().unwrap() as usize;
            round += 1;
        }
        k.truncate(32);
        Ok(k)
    }
    fn auth5(pr: &Params) -> Result<Vec<u8>, String> {
        let pw: &[u8] = b"";
        if pr.o.len() < 48 || pr.u.len() < 48 {
            return bad("short O/U");
        }
        let (o_hash, o_vs, o_ks) = (&pr.o[..32], &pr.o[32..40], &pr.o[40..]);
        let (u_hash, u_vs, u_ks) = (&pr.u[..32], &pr.u[32..40], &pr.u[40..]);
        if Self::hash5(pr, pw, o_vs, Some(&pr.u))? == o_hash {
            let h = Self::hash5(pr, pw, o_ks, Some(&pr.u))?;
            return cbc_decrypt(&h, &[0u8; 16], &pr.oe);
        }
        if Self::hash5(pr, pw, u_vs, None)? == u_hash {
            let h = Self::hash5(pr, pw, u_ks, None)?;
            return cbc_decrypt(&h, &[0u8; 16], &pr.ue);
        }
        bad("password incorrect")
    }
    pub fn decrypt(&self, objid: u32, genno: u32, data: &[u8], metadata: bool) -> Result<Vec<u8>, String> {
        let m = if self.v4 {
            if !self.encrypt_metadata && metadata {
                return Ok(data.to_vec());
            }
            self.strf
        } else {
            M::Rc4
        };
        match m {
            M::Identity => Ok(data.to_vec()),
            M::Aes256 => {
                if data.len() < 16 {
                    return bad("aes iv");
                }
                Ok(unpad_aes(cbc_decrypt(&self.key, &data[..16], &data[16..])?))
            }
            M::Rc4 | M::Aes128 => {
                let mut k = self.key.clone();
                k.extend_from_slice(&objid.to_le_bytes()[..3]);
                k.extend_from_slice(&genno.to_le_bytes()[..2]);
                if m == M::Aes128 {
                    k.extend_from_slice(b"sAlT");
                }
                let h = md5(&k);
                let kk = &h[..k.len().min(16)];
                if m == M::Rc4 {
                    Ok(rc4(kk, data))
                } else {
                    if data.len() < 16 {
                        return bad("aes iv");
                    }
                    Ok(unpad_aes(cbc_decrypt(kk, &data[..16], &data[16..])?))
                }
            }
        }
    }
}

// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use super::model::B;
use crate::docbuild::{er, Er, R};

#[derive(Clone, Copy, Debug)]
pub enum Num {
    I(i128),
    Fr(i128, i128),
    F(f64),
}
fn gcd(a: i128, b: i128) -> i128 {
    let (mut a, mut b) = (a.unsigned_abs(), b.unsigned_abs());
    while b != 0 {
        let t = a % b;
        a = b;
        b = t;
    }
    a as i128
}
pub fn fr(n: i128, d: i128) -> R<Num> {
    if d == 0 {
        return Err(B!());
    }
    let (mut n, mut d) = (n, d);
    if d < 0 {
        n = n.checked_neg().ok_or(B!())?;
        d = d.checked_neg().ok_or(B!())?;
    }
    let g = gcd(n, d);
    if g > 1 {
        n /= g;
        d /= g;
    }
    Ok(Num::Fr(n, d))
}
const LIM: i128 = 1 << 53;
impl Num {
    pub fn to_f(self) -> R<f64> {
        match self {
            Num::I(v) => Ok(v as f64),
            Num::F(x) => Ok(x),
            Num::Fr(n, d) => {
                if n.abs() <= LIM && d <= LIM {
                    Ok(n as f64 / d as f64)
                } else {
                    Err(B!())
                }
            }
        }
    }
    fn as_fr(self) -> Option<(i128, i128)> {
        match self {
            Num::I(v) => Some((v, 1)),
            Num::Fr(n, d) => Some((n, d)),
            Num::F(_) => None,
        }
    }
    pub fn add(self, o: Num) -> R<Num> {
        match (self, o) {
            (Num::I(a), Num::I(b)) => Ok(Num::I(a.checked_add(b).ok_or(B!())?)),
            (Num::F(_), _) | (_, Num::F(_)) => Ok(Num::F(self.to_f()? + o.to_f()?)),
            _ => {
                let ((a, b), (c, d)) = (self.as_fr().unwrap(), o.as_fr().unwrap());
                let n = a.checked_mul(d).and_then(|x| c.checked_mul(b).and_then(|y| x.checked_add(y))).ok_or(B!())?;
                fr(n, b.checked_mul(d).ok_or(B!())?)
            }
        }
    }
    pub fn neg(self) -> R<Num> {
        match self {
            Num::I(a) => Ok(Num::I(-a)),
            Num::Fr(n, d) => Ok(Num::Fr(-n, d)),
            Num::F(x) => Ok(Num::F(-x)),
        }
    }
    pub fn sub(self, o: Num) -> R<Num> {
        match (self, o) {
            (Num::I(a), Num::I(b)) => Ok(Num::I(a.checked_sub(b).ok_or(B!())?)),
            (Num::F(_), _) | (_, Num::F(_)) => Ok(Num::F(self.to_f()? - o.to_f()?)),
            _ => self.add(o.neg()?),
        }
    }
    pub fn mul(self, o: Num) -> R<Num> {
        match (self, o) {
            (Num::I(a), Num::I(b)) => Ok(Num::I(a.checked_mul(b).ok_or(B!())?)),
            (Num::F(_), _) | (_, Num::F(_)) => Ok(Num::F(self.to_f()? * o.to_f()?)),
            _ => {
                let ((a, b), (c, d)) = (self.as_fr().unwrap(), o.as_fr().unwrap());
                fr(a.checked_mul(c).ok_or(B!())?, b.checked_mul(d).ok_or(B!())?)
            }
        }
    }
    pub fn half(self) -> R<Num> {
        match self {
            Num::I(a) => Ok(Num::F(a as f64 / 2.0)),
            Num::Fr(n, d) => fr(n, d.checked_mul(2).ok_or(B!())?),
            Num::F(x) => Ok(Num::F(x / 2.0)),
        }
    }
    pub fn eq_int(self, k: i128) -> bool {
        match self {
            Num::I(a) => a == k,
            Num::Fr(n, d) => d == 1 && n == k,
            Num::F(x) => x == k as f64,
        }
    }
    pub fn mu(self) -> R<i128> {
        match self {
            Num::I(v) => Ok(v.checked_mul(5080).ok_or(B!())?.checked_add(576).ok_or(B!())?.div_euclid(1152)),
            Num::Fr(n, d) => {
                let num = n.checked_mul(5080).and_then(|x| d.checked_mul(576).and_then(|y| x.checked_add(y))).ok_or(B!())?;
                Ok(num.div_euclid(d.checked_mul(1152).ok_or(B!())?))
            }
            Num::F(v) => {
                let x = (v * 2540.0 * 2.0 / 1152.0 + 0.5).floor();
                if !x.is_finite() || x.abs() > 1e30 {
                    return Err(B!());
                }
                Ok(x as i128)
            }
        }
    }
    pub fn trunc(self) -> R<i128> {
        match self {
            Num::I(a) => Ok(a),
            Num::Fr(n, d) => Ok(n / d),
            Num::F(_) => Err(B!()),
        }
    }
}
pub fn pysum(xs: &[f64]) -> f64 {
    if xs.is_empty() {
        return 0.0;
    }
    let mut f = 0.0 + xs[0];
    let mut c = 0.0f64;
    for &x in &xs[1..] {
        let t = f + x;
        if f.abs() >= x.abs() {
            c += (f - t) + x;
        } else {
            c += (x - t) + f;
        }
        f = t;
    }
    if c != 0.0 && c.is_finite() {
        f += c;
    }
    f
}
pub type Anchor = [Num; 4];
pub const IDENT: [Num; 4] = [Num::I(0), Num::I(1), Num::I(0), Num::I(1)];
pub fn is_ident(t: &[Num; 4]) -> bool {
    t[0].eq_int(0) && t[1].eq_int(1) && t[2].eq_int(0) && t[3].eq_int(1)
}
pub fn xform(t: &[Num; 4], a: &Anchor) -> R<Anchor> {
    if is_ident(t) {
        return Ok(*a);
    }
    let (ax, bx, ay, by) = (t[0], t[1], t[2], t[3]);
    Ok([ax.add(bx.mul(a[0])?)?, ay.add(by.mul(a[1])?)?, ax.add(bx.mul(a[2])?)?, ay.add(by.mul(a[3])?)?])
}
pub fn ints(a: &[i32; 4]) -> Anchor {
    [Num::I(a[0] as i128), Num::I(a[1] as i128), Num::I(a[2] as i128), Num::I(a[3] as i128)]
}
#[allow(dead_code)]
fn _u(_: Er) {}

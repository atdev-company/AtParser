// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use super::HashMap;

pub struct Sm {
    b: Vec<char>,
    b2j: HashMap<char, Vec<usize>>,
    cidx: HashMap<char, usize>,
    full: Vec<i32>,
    scratch: std::cell::RefCell<(Vec<usize>, Vec<usize>, Vec<i32>)>,
}
impl Sm {
    pub fn new(b: &str) -> Sm {
        let b: Vec<char> = b.chars().collect();
        let mut b2j: HashMap<char, Vec<usize>> = HashMap::default();
        let mut cidx: HashMap<char, usize> = HashMap::default();
        let mut full: Vec<i32> = vec![];
        for (i, &c) in b.iter().enumerate() {
            b2j.entry(c).or_default().push(i);
            let n = cidx.len();
            let k = *cidx.entry(c).or_insert(n);
            if k == full.len() {
                full.push(0);
            }
            full[k] += 1;
        }
        let n = b.len();
        if n >= 200 {
            let ntest = n / 100 + 1;
            b2j.retain(|_, v| v.len() <= ntest);
        }
        let lb = b.len();
        let nf = full.len();
        Sm { b, b2j, cidx, full, scratch: std::cell::RefCell::new((vec![0; lb + 1], vec![0; lb + 1], vec![0; nf])) }
    }
    fn longest(&self, a: &[char], alo: usize, ahi: usize, blo: usize, bhi: usize, prev: &mut Vec<usize>, new: &mut Vec<usize>) -> (usize, usize, usize) {
        let (mut besti, mut bestj, mut bestsize) = (alo, blo, 0usize);
        let mut prev_t: Vec<usize> = vec![];
        let mut new_t: Vec<usize> = vec![];
        for i in alo..ahi {
            new_t.clear();
            if let Some(js) = self.b2j.get(&a[i]) {
                for &j in js {
                    if j < blo {
                        continue;
                    }
                    if j >= bhi {
                        break;
                    }
                    let k = if j > 0 { prev[j - 1] } else { 0 } + 1;
                    new[j] = k;
                    new_t.push(j);
                    if k > bestsize {
                        besti = i + 1 - k;
                        bestj = j + 1 - k;
                        bestsize = k;
                    }
                }
            }
            for &j in &prev_t {
                prev[j] = 0;
            }
            std::mem::swap(prev, new);
            std::mem::swap(&mut prev_t, &mut new_t);
        }
        for &j in &prev_t {
            prev[j] = 0;
        }
        while besti > alo && bestj > blo && a[besti - 1] == self.b[bestj - 1] {
            besti -= 1;
            bestj -= 1;
            bestsize += 1;
        }
        while besti + bestsize < ahi && bestj + bestsize < bhi && a[besti + bestsize] == self.b[bestj + bestsize] {
            bestsize += 1;
        }
        (besti, bestj, bestsize)
    }
    pub fn ratio(&self, a: &[char]) -> f64 {
        let (la, lb) = (a.len(), self.b.len());
        if la + lb == 0 {
            return 1.0;
        }
        let mut matches = 0usize;
        let mut sc = self.scratch.borrow_mut();
        let (prev, new, _) = &mut *sc;
        let mut queue = vec![(0usize, la, 0usize, lb)];
        while let Some((alo, ahi, blo, bhi)) = queue.pop() {
            let (i, j, k) = self.longest(a, alo, ahi, blo, bhi, prev, new);
            if k > 0 {
                matches += k;
                if alo < i && blo < j {
                    queue.push((alo, i, blo, j));
                }
                if i + k < ahi && j + k < bhi {
                    queue.push((i + k, ahi, j + k, bhi));
                }
            }
        }
        2.0 * matches as f64 / (la + lb) as f64
    }
    pub fn real_quick_ratio(&self, a: &[char]) -> f64 {
        let (la, lb) = (a.len(), self.b.len());
        if la + lb == 0 {
            return 1.0;
        }
        2.0 * la.min(lb) as f64 / (la + lb) as f64
    }
    pub fn quick_ratio(&self, a: &[char]) -> f64 {
        let (la, lb) = (a.len(), self.b.len());
        if la + lb == 0 {
            return 1.0;
        }
        let mut sc = self.scratch.borrow_mut();
        let avail = &mut sc.2;
        avail.copy_from_slice(&self.full);
        let mut matches = 0i64;
        for c in a {
            if let Some(&k) = self.cidx.get(c) {
                if avail[k] > 0 {
                    matches += 1;
                }
                avail[k] -= 1;
            }
        }
        2.0 * matches as f64 / (la + lb) as f64
    }
}
pub fn ratio(a: &str, b: &str) -> f64 {
    let ac: Vec<char> = a.chars().collect();
    Sm::new(b).ratio(&ac)
}

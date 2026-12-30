// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
// “본 제품은 한글과컴퓨터의 ᄒᆞᆫ글 문서 파일(.hwp) 공개 문서를 참고하여 개발하였습니다.”
use super::blocks::*;
use super::common::*;
use crate::structure::re::Mode;
use crate::tir::ir::*;
use crate::tir::sym::sym;
use crate::util::{Bail, R};

const LINE: usize = 60;

fn spans(pat: &'static str, fl: u32, chars: &[char]) -> R<Vec<(usize, usize)>> {
    let re = rx(pat, fl);
    let mut out = vec![];
    let (mut from, mut adv) = (0usize, false);
    while from <= chars.len() {
        match re.exec(chars, from, Mode::Search, adv) {
            Ok(Some(c)) => {
                let (a, b) = (c[0] as usize, c[1] as usize);
                out.push((a, b));
                adv = a == b;
                from = b;
            }
            Ok(None) => break,
            Err(_) => return Err(Bail("regex step limit".into())),
        }
    }
    Ok(out)
}
fn aside_sub(chars: &[char]) -> R<Vec<char>> {
    let mut out = vec![];
    let mut last = 0;
    for (a, b) in spans("[(\u{ff08}][^()\u{ff08}\u{ff09}]*[)\u{ff09}]", 0, chars)? {
        out.extend_from_slice(&chars[last..a]);
        last = b;
    }
    out.extend_from_slice(&chars[last..]);
    Ok(out)
}
fn letters(chars: &[char]) -> R<usize> {
    Ok(spans("[^\\W_]", 0, chars)?.len())
}
fn note_at(chars: &[char]) -> R<usize> {
    let re = rx("(?<=\\S)(?:\\s+(?:\u{203b}|\\*{1,3}(?=\\s)).*|\\s*[<\u{ff1c}\u{3008}][^<>\u{ff1c}\u{ff1e}\u{3008}\u{3009}]*[>\u{ff1e}\u{3009}]\\s*)$", 16);
    match re.exec(chars, 0, Mode::Search, false) {
        Ok(Some(c)) => {
            let a = c[0] as usize;
            if letters(&aside_sub(&chars[..a])?)? >= 2 {
                Ok(a)
            } else {
                Ok(chars.len())
            }
        }
        Ok(None) => Ok(chars.len()),
        Err(_) => Err(Bail("regex step limit".into())),
    }
}

pub fn of_runs<K: PartialEq>(texts: &[&str], looks: &[(Option<f64>, bool)], ids: &[K], mainlook: bool, notelook: bool) -> R<Option<usize>> {
    let joined: String = texts.concat();
    let whole = pystrip(&joined);
    let wc: Vec<char> = whole.chars().collect();
    let plain = {
        let cut = note_at(&wc)?;
        let b = aside_sub(&wc[..cut])?;
        if b.is_empty() {
            wc.len()
        } else {
            b.len()
        }
    };
    let mut uniq: Vec<usize> = vec![];
    let idx: Vec<usize> = (0..ids.len())
        .map(|i| match uniq.iter().position(|&u| ids[u] == ids[i]) {
            Some(p) => p,
            None => {
                uniq.push(i);
                uniq.len() - 1
            }
        })
        .collect();
    let first_max = |v: &[(usize, i64)]| -> Option<usize> {
        let mut best: Option<(usize, i64)> = None;
        for &(k, n) in v {
            if best.map_or(true, |b| n > b.1) {
                best = Some((k, n));
            }
        }
        best.map(|b| b.0)
    };
    if plain > LINE || whole.contains('\n') || !mainlook {
        let mut n: Vec<(usize, i64)> = (0..uniq.len()).map(|k| (k, 0)).collect();
        for (i, t) in texts.iter().enumerate() {
            n[idx[i]].1 += nchars(pystrip(t)) as i64;
        }
        return Ok(first_max(&n).map(|k| uniq[k]));
    }
    let look_of = |k: usize| {
        let mut r = (None, false);
        for i in 0..ids.len() {
            if idx[i] == k {
                r = looks[i];
            }
        }
        r
    };
    let all: Vec<char> = joined.chars().collect();
    let cnt = |c: char| all.iter().filter(|&&x| x == c).count();
    let nested = cnt('(') == cnt(')') && cnt('\u{ff08}') == cnt('\u{ff09}');
    let note = if notelook { note_at(&all)? } else { all.len() };
    let (mut depth, mut n) = (0i64, 0usize);
    let mut inner: Vec<(usize, i64)> = vec![];
    let mut outer: Vec<(usize, i64)> = vec![];
    let add = |d: &mut Vec<(usize, i64)>, k: usize, v: i64| match d.iter_mut().find(|e| e.0 == k) {
        Some(e) => e.1 += v,
        None => d.push((k, v)),
    };
    for (i, t) in texts.iter().enumerate() {
        let k = idx[i];
        for ch in t.chars() {
            if nested && (ch == '(' || ch == '\u{ff08}') {
                depth += 1;
            }
            let inside = depth > 0 || n >= note;
            n += 1;
            if nested && (ch == ')' || ch == '\u{ff09}') {
                depth -= 1;
            }
            if !crate::util::is_space(ch) {
                add(if inside { &mut inner } else { &mut outer }, k, 1);
            }
        }
    }
    if letters(&aside_sub(&all)?)? < 2 {
        for &(k, v) in &inner {
            add(&mut outer, k, v);
        }
    }
    if outer.is_empty() {
        return Ok(None);
    }
    let mut group: Vec<((Option<f64>, bool), i64)> = vec![];
    for &(k, v) in &outer {
        let l = look_of(k);
        match group.iter_mut().find(|e| e.0 == l) {
            Some(e) => e.1 += v,
            None => group.push((l, v)),
        }
    }
    let mut best = group[0];
    for &g in &group {
        if g.1 > best.1 {
            best = g;
        }
    }
    let cand: Vec<(usize, i64)> = outer.iter().copied().filter(|&(k, _)| look_of(k) == best.0).collect();
    Ok(first_max(&cand).map(|k| uniq[k]))
}

pub fn weight(ir: &mut Ir, style: NId, heavyface: bool) -> R<()> {
    let kk = k();
    if ir.gtruthy(style, kk.bold) || !heavyface {
        return Ok(());
    }
    let font = get_str(ir, style, kk.font).map(|x| x.to_string()).unwrap_or_default();
    let heavy = font.contains("헤드라인") || font.contains("견고딕") || font.contains("견명조") || risch(&rx("extra ?bold|\\bbold\\b|heavy|black", 2), &font, Mode::Search)?;
    if heavy {
        ir.set(style, kk.bold, Val::Bool(true));
        ir.set(style, sym("heavy"), Val::Bool(true));
    }
    Ok(())
}

pub fn words_in_line(ir: &Ir, text: &mut String, objs: &[(Option<NId>, usize)]) -> R<Vec<usize>> {
    let mut gone = vec![];
    if pystrip(text).is_empty() {
        return Ok(gone);
    }
    let kk = k();
    let inl = sym("_inline");
    for (i, &(b, at)) in objs.iter().enumerate().rev() {
        let b = match b {
            Some(b) if ir.gtruthy(b, inl) => b,
            _ => continue,
        };
        let ks = match ir.get(b, kk.kids) {
            Some(Val::List(l)) => ir.list(*l),
            _ => continue,
        };
        if ks.len() != 1 {
            continue;
        }
        let k0 = match ks[0] {
            Val::Node(n) => n,
            _ => continue,
        };
        if !matches!(ir.get(k0, kk.t), Some(Val::Str(t)) if &**t == "p") {
            continue;
        }
        let w = match ir.get(k0, kk.text) {
            Some(Val::Str(x)) => pystrip(x).to_string(),
            None => String::new(),
            _ => return Err(Bail("word text".into())),
        };
        if !w.is_empty() && nchars(&w) <= 20 && !w.contains('\n') {
            let cut = text.char_indices().nth(at).map(|x| x.0).unwrap_or(text.len());
            let t = format!("{}{} {}", &text[..cut], w, crate::util::lstrip(&text[cut..]));
            *text = t;
            gone.push(i);
        }
    }
    Ok(gone)
}

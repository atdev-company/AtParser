// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
// “본 제품은 한글과컴퓨터의 ᄒᆞᆫ글 문서 파일(.hwp) 공개 문서를 참고하여 개발하였습니다.”
use super::common::*;
use crate::bail;
use crate::tir::ir::*;
use crate::tir::sym::Sym;
use crate::util::R;
use std::collections::HashMap;

#[derive(Clone, Default)]
pub struct Hf {
    pub robust97: bool,
    pub figstd: bool,
    pub pseudofn: bool,
    pub hwfloatsort: bool,
    pub floatbelow: bool,
    pub hwpslv26: bool,
    pub hwpslv26n: bool,
    pub hwxsliv0: bool,
    pub hwlaytbl: bool,
    pub hwtinypic: bool,
    pub hwtinypichwp: bool,
    pub hwpgrp: bool,
    pub hwpcapside: bool,
    pub hwpxnoform: bool,
    pub hwpxautocap: bool,
    pub hwpxautocaplit: bool,
    pub hwpxul: bool,
    pub hwpmainlook: bool,
    pub notelook: bool,
    pub heavyface: bool,
    pub grpstrip: bool,
}
impl Hf {
    pub fn from(get: &mut dyn FnMut(&str) -> bool) -> Hf {
        Hf {
            robust97: get("robust97"),
            figstd: get("figstd"),
            pseudofn: get("pseudofn"),
            hwfloatsort: get("hwfloatsort"),
            floatbelow: get("floatbelow"),
            hwpslv26: get("hwpslv26"),
            hwpslv26n: get("hwpslv26n"),
            hwxsliv0: get("hwxsliv0"),
            hwlaytbl: get("hwlaytbl"),
            hwtinypic: get("hwtinypic"),
            hwtinypichwp: get("hwtinypichwp"),
            hwpgrp: get("hwpgrp"),
            hwpcapside: get("hwpcapside"),
            hwpxnoform: get("hwpxnoform"),
            hwpxautocap: get("hwpxautocap"),
            hwpxautocaplit: get("hwpxautocaplit"),
            hwpxul: get("hwpxul"),
            hwpmainlook: get("hwpmainlook"),
            notelook: get("notelook"),
            heavyface: get("heavyface"),
            grpstrip: get("grpstrip"),
        }
    }
}

pub struct Ctx {
    pub page: i64,
    pub last_vert: i64,
    pub deleting: i64,
    pub notes: Vec<NId>,
    pub endnotes: Vec<NId>,
    pub fn_no: i64,
    pub en_no: i64,
    pub counters: Vec<(String, [i64; 11])>,
    pub fields: Vec<(Option<String>, String, String, usize)>,
    pub fill_stack: Vec<bool>,
    pub chrome_seen: Vec<(String, String)>,
    pub tdepth: i64,
}
impl Ctx {
    pub fn new() -> Ctx {
        Ctx { page: 1, last_vert: -1, deleting: 0, notes: vec![], endnotes: vec![], fn_no: 0, en_no: 0, counters: vec![], fields: vec![], fill_stack: vec![false], chrome_seen: vec![], tdepth: 0 }
    }
    pub fn counter(&mut self, key: &str) -> &mut [i64; 11] {
        let i = match self.counters.iter().position(|e| e.0 == key) {
            Some(i) => i,
            None => {
                self.counters.push((key.to_string(), [0; 11]));
                self.counters.len() - 1
            }
        };
        &mut self.counters[i].1
    }
}

pub fn get_str(ir: &Ir, n: NId, key: Sym) -> Option<std::rc::Rc<str>> {
    match ir.get(n, key) {
        Some(Val::Str(x)) => Some(x.clone()),
        _ => None,
    }
}

pub fn block_text(ir: &Ir, b: NId) -> R<String> {
    let kk = k();
    let t = match ir.get(b, kk.t) {
        Some(Val::Str(t)) => t.clone(),
        None => return Ok(String::new()),
        _ => return Ok(String::new()),
    };
    match &*t {
        "p" => {
            let comment = matches!(ir.get(b, kk.role), Some(Val::Str(r)) if &**r == "comment");
            if comment {
                return Ok(String::new());
            }
            match ir.get(b, kk.text) {
                None => Ok(String::new()),
                Some(Val::Str(x)) => Ok(x.to_string()),
                _ => bail!("block_text: text not str"),
            }
        }
        "table" => {
            let mut parts: Vec<String> = vec![];
            let rows = ir.req_list(b, kk.rows)?;
            for r in ir.list(rows).clone() {
                let rl = match r {
                    Val::List(l) => l,
                    _ => bail!("row"),
                };
                for c in ir.list(rl).clone() {
                    let cn = match c {
                        Val::Node(n) => n,
                        _ => bail!("cell"),
                    };
                    let kl = ir.req_list(cn, kk.kids)?;
                    for x in ir.list(kl).clone() {
                        match x {
                            Val::Node(n) => parts.push(block_text(ir, n)?),
                            _ => bail!("kid"),
                        }
                    }
                }
            }
            Ok(parts.join(" "))
        }
        "box" => {
            let kl = ir.req_list(b, kk.kids)?;
            let mut parts = vec![];
            for x in ir.list(kl).clone() {
                match x {
                    Val::Node(n) => parts.push(block_text(ir, n)?),
                    _ => bail!("kid"),
                }
            }
            Ok(parts.join("\n"))
        }
        "eq" => match ir.get(b, kk.latex) {
            None => Ok("$$".into()),
            Some(Val::Str(x)) => Ok(format!("${}$", x)),
            _ => bail!("latex"),
        },
        "figure" => match ir.get(b, kk.alt) {
            None => Ok(String::new()),
            Some(Val::Str(x)) => Ok(x.to_string()),
            _ => bail!("alt"),
        },
        _ => Ok(String::new()),
    }
}
pub fn text_of(ir: &Ir, blocks: &[NId]) -> R<String> {
    let mut parts = vec![];
    for &b in blocks {
        let t = block_text(ir, b)?;
        if !t.is_empty() {
            parts.push(t);
        }
    }
    Ok(parts.join("\n"))
}

pub fn gap_after(ir: &mut Ir, blocks: &[NId]) {
    let kk = k();
    if let Some(&b) = blocks.last() {
        if matches!(ir.get(b, kk.t), Some(Val::Str(t)) if &**t == "table") {
            let key = crate::tir::sym::sym("_gapafter");
            let n = match ir.get(b, key) {
                Some(Val::Int(n)) => *n,
                _ => 0,
            };
            ir.set(b, key, Val::Int(n + 1));
        }
    }
}

pub fn split_pages(ir: &mut Ir, out: Vec<NId>, splits: &[i64], start_page: i64, total: i64) -> R<Vec<NId>> {
    let kk = k();
    let mut ntxt = 0;
    for &b in &out {
        let is_p = matches!(ir.get(b, kk.t), Some(Val::Str(t)) if &**t == "p");
        let role_par = match ir.get(b, kk.role) {
            None => true,
            Some(Val::Str(r)) => &**r == "paragraph",
            _ => false,
        };
        if is_p && role_par && !ir.gtruthy(b, kk.outline) {
            ntxt += 1;
        }
    }
    if ntxt != 1 || out.len() != 1 {
        for &b in out.iter().skip(1) {
            ir.set(b, kk.page, Val::Int(start_page + splits.len() as i64));
        }
        return Ok(out);
    }
    let b = out[0];
    let text: Vec<char> = match ir.get(b, kk.text) {
        Some(Val::Str(x)) => x.chars().collect(),
        _ => bail!("split_pages text"),
    };
    let n_last = text.len() as i64;
    let mut parts: Vec<String> = vec![];
    let mut last: usize = 0;
    for &tp in splits {
        let cut = pyround(text.len() as f64 * tp as f64 / (total.max(n_last)) as f64);
        let hi = ((cut + 1).max(0) as usize).min(text.len());
        let mut sp: i64 = -1;
        if last < hi {
            for i in (last..hi).rev() {
                if text[i] == ' ' {
                    sp = i as i64;
                    break;
                }
            }
        }
        let cut = if sp > last as i64 { sp } else { cut };
        let cutc = cut.max(0).min(text.len() as i64) as usize;
        let seg: String = if cutc > last { text[last..cutc].iter().collect() } else { String::new() };
        parts.push(pystrip(&seg).to_string());
        if cut < 0 {
            bail!("split cut negative");
        }
        last = cut as usize;
    }
    let tail: String = if last < text.len() { text[last..].iter().collect() } else { String::new() };
    parts.push(pystrip(&tail).to_string());
    let mut res = vec![];
    for (kidx, t) in parts.into_iter().enumerate() {
        if t.is_empty() {
            continue;
        }
        let nb = ir.dict_copy(b);
        ir.set(nb, kk.text, vstr(&t));
        ir.set(nb, kk.page, Val::Int(start_page + kidx as i64));
        if kidx > 0 {
            ir.set(nb, kk.continued, Val::Bool(true));
            ir.pop(nb, kk.list);
        }
        res.push(nb);
    }
    if res.is_empty() {
        Ok(out)
    } else {
        Ok(res)
    }
}

pub fn drop_slivers_w(ir: &mut Ir, grid: &[Vec<NId>], ncols: i64, x0: bool) -> R<i64> {
    let kk = k();
    let cells: Vec<NId> = grid.iter().flat_map(|r| r.iter().copied()).collect();
    if cells.is_empty() || ncols < 2 {
        return Ok(ncols);
    }
    let mut cv: Vec<(i64, i64, i64)> = vec![];
    for &c in &cells {
        let w = match ir.get(c, kk.w) {
            Some(Val::Int(w)) => *w,
            Some(Val::None) | None => return Ok(ncols),
            _ => bail!("w type"),
        };
        let cc = ir.req_int(c, kk.c)?;
        let cs = ir.req_int(c, kk.cs)?;
        if cc < 0 {
            bail!("negative col");
        }
        cv.push((cc, cs, w));
    }
    let nc = ncols as usize;
    let mut w: Vec<Option<i64>> = vec![None; nc];
    for &(c, cs, cw) in &cv {
        if cs == 1 && 0 <= c && c < ncols && !(x0 && cw <= 1) {
            let cur = w[c as usize].unwrap_or(0);
            w[c as usize] = Some(cur.max(cw));
        }
    }
    for _ in 0..ncols + 2 {
        let mut ch = false;
        for &(c, cs, cw) in &cv {
            if cs < 2 || c + cs > ncols || (x0 && cw <= 1) {
                continue;
            }
            let idx = c as usize..(c + cs) as usize;
            let unk: Vec<usize> = idx.clone().filter(|&j| w[j].is_none()).collect();
            if unk.len() == 1 {
                let s: i64 = idx.filter_map(|j| w[j]).sum();
                w[unk[0]] = Some(0.max(cw - s));
                ch = true;
            }
        }
        if !ch {
            break;
        }
    }
    let mut tot: i64 = 0;
    for row in grid {
        let mut s = 0i64;
        for &c in row {
            s += match ir.get(c, kk.w) {
                Some(Val::Int(x)) => *x,
                _ => bail!("w"),
            };
        }
        tot = tot.max(s);
    }
    if tot <= 0 {
        return Ok(ncols);
    }
    let alone: Vec<i64> = cv.iter().filter(|x| x.1 == 1).map(|x| x.0).collect();
    let mut drop: Vec<bool> = vec![false; nc];
    let mut ndrop = 0;
    for j in 0..nc {
        if let Some(wj) = w[j] {
            if (!x0 || wj >= 2) && (wj as f64) < 0.01 * (tot as f64) && !alone.contains(&(j as i64)) {
                drop[j] = true;
                ndrop += 1;
            }
        }
    }
    if ndrop == 0 {
        return Ok(ncols);
    }
    let mut newc = vec![0i64; nc];
    let mut kk2 = 0;
    for j in 0..nc {
        newc[j] = kk2;
        if !drop[j] {
            kk2 += 1;
        }
    }
    for (i, &c) in cells.iter().enumerate() {
        let (cc, cs, _) = cv[i];
        let hi = ncols.min(cc + cs);
        let cov: Vec<i64> = (cc..hi).filter(|&j| !drop[j as usize]).collect();
        ir.set(c, kk.cs, Val::Int(1.max(cov.len() as i64)));
        let nc2 = if let Some(f) = cov.first() { newc[*f as usize] } else { newc[(cc.min(ncols - 1)) as usize] };
        ir.set(c, kk.c, Val::Int(nc2));
    }
    Ok(ncols - ndrop)
}

pub fn _unused(_: HashMap<u8, u8>) {}

// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use super::biff::*;
use crate::bail;
use crate::docx::clean;
use crate::util::*;
use crate::val::*;
use crate::xlsx::fmt::*;
use crate::xlsx::layout::*;
use crate::xlsx::Flags;
use std::collections::{BTreeSet, HashMap, HashSet};
use std::rc::Rc;

fn lo_builtin(id: u16) -> Option<&'static str> {
    Some(match id {
        1 => "0", 2 => "0.00", 3 => "#,##0", 4 => "#,##0.00", 9 => "0%", 10 => "0.00%", 11 => "0.00E+00", 12 => "# ?/?", 13 => "# ??/??", 14 => "[$-409]m/d/yyyy", 15 => "[$-409]d\\-mmm\\-yy",
        16 => "[$-409]d\\-mmm", 17 => "[$-409]mmm\\-yy", 18 => "[$-409]h:mm\\ AM/PM", 19 => "[$-409]h:mm:ss\\ AM/PM", 20 => "[$-409]h:mm", 21 => "[$-409]h:mm:ss", 22 => "[$-409]m/d/yyyy\\ h:mm",
        27 | 28 | 29 | 30 | 31 | 36 => "[$-409]m/d/yyyy", 32 | 33 | 34 | 35 => "[$-409]h:mm:ss", 37 => "[$-409]#,##0_);\\(#,##0\\)", 38 => "[$-409]#,##0_);[RED]\\(#,##0\\)",
        39 => "[$-409]#,##0.00_);\\(#,##0.00\\)", 40 => "[$-409]#,##0.00_);[RED]\\(#,##0.00\\)", 45 => "mm:ss", 46 => "[h]:mm:ss", 47 => "mm:ss.0", 48 => "##0.0E+0", 49 => "@",
        50..=58 => "[$-409]m/d/yyyy", 59 => "0", 60 => "0.00", 61 => "#,##0", 62 => "#,##0.00", 63 => "[$-409]\\$#,##0_);\"($\"#,##0\\)",
        _ => return None,
    })
}
const COLORS: [&str; 8] = ["black", "blue", "cyan", "green", "magenta", "red", "white", "yellow"];

fn norm_format(f: &str) -> String {
    if f.to_uppercase() == "GENERAL" {
        return "General".to_string();
    }
    let mut out: Vec<String> = Vec::new();
    let mut lit: Vec<String> = Vec::new();
    fn flush(out: &mut Vec<String>, lit: &mut Vec<String>) {
        if !lit.is_empty() {
            let t: String = lit.concat();
            if t.chars().count() == 1 {
                out.push(format!("\\{}", t));
            } else {
                out.push(format!("\"{}\"", t));
            }
            lit.clear();
        }
    }
    let re = rx!(r#"(?s)"([^"]*)"|\\(.)|(\[[^\]]*\])|(_.|\*.)|(.)"#);
    for m in re.captures_iter(f) {
        let whole = m.get(0).unwrap();
        if let Some(q) = m.get(1) {
            lit.push(q.as_str().to_string());
        } else if let Some(e) = m.get(2) {
            lit.push(e.as_str().to_string());
        } else if m.get(5).map_or(false, |c| {
            let ch = c.as_str().chars().next().unwrap();
            (ch as u32) > 127 || (ch == ' ' && !lit.is_empty())
        }) {
            lit.push(m.get(5).unwrap().as_str().to_string());
        } else if m.get(5).map_or(false, |c| c.as_str() == ",")
            && out.last().map_or(false, |l| matches!(l.chars().last(), Some('#') | Some('0') | Some('?')))
            && lit.is_empty()
            && {
                let k = f[whole.end()..].chars().take_while(|c| matches!(c, '#' | '0' | '?')).count();
                (1..=2).contains(&k)
            }
        {
            continue;
        } else {
            flush(&mut out, &mut lit);
            if let Some(br) = m.get(3) {
                let inner = &br.as_str()[1..br.as_str().len() - 1];
                if COLORS.contains(&inner.to_lowercase().as_str()) {
                    out.push(format!("[{}]", inner.to_uppercase()));
                } else {
                    out.push(br.as_str().to_string());
                }
            } else if let Some(sp) = m.get(4) {
                out.push(sp.as_str().to_string());
            } else {
                out.push(m.get(5).unwrap().as_str().to_string());
            }
        }
    }
    flush(&mut out, &mut lit);
    out.concat()
}

fn lo_format(fid: u16, formats: &HashMap<u16, String>) -> String {
    if let Some(f) = formats.get(&fid) {
        if rx!(r"\?/\?{8,}").is_match(f) {
            return "General".into();
        }
        if f.contains(';') && f.contains("[$-F400]") {
            return "General".into();
        }
        return norm_format(f);
    }
    lo_builtin(fid).unwrap_or("General").to_string()
}

pub fn py_repr(x: f64) -> String {
    if x == 0.0 {
        return if x.is_sign_negative() { "-0.0".into() } else { "0.0".into() };
    }
    let e = format!("{:e}", x.abs());
    let (mant, exp) = e.split_once('e').unwrap();
    let ex: i64 = exp.parse().unwrap();
    let digits: String = mant.chars().filter(|c| *c != '.').collect();
    let mut o = String::new();
    if x < 0.0 {
        o.push('-');
    }
    if ex < -4 || ex >= 16 {
        o.push_str(&digits[..1]);
        if digits.len() > 1 {
            o.push('.');
            o.push_str(&digits[1..]);
        }
        o.push('e');
        o.push(if ex < 0 { '-' } else { '+' });
        o.push_str(&format!("{:02}", ex.abs()));
    } else if ex >= 0 {
        let ip = (ex + 1) as usize;
        if digits.len() <= ip {
            o.push_str(&digits);
            o.push_str(&"0".repeat(ip - digits.len()));
            o.push_str(".0");
        } else {
            o.push_str(&digits[..ip]);
            o.push('.');
            o.push_str(&digits[ip..]);
        }
    } else {
        o.push_str("0.");
        o.push_str(&"0".repeat((-ex - 1) as usize));
        o.push_str(&digits);
    }
    o
}

fn num_str(x: f64) -> R<String> {
    if !x.is_finite() {
        bail!("num-nonfinite");
    }
    let r = py_repr(x);
    if r.contains('e') || r.contains('n') {
        return Ok(fmt_g(x, 15));
    }
    let digs: String = r.replace('-', "").replace('.', "");
    let digs = digs.trim_start_matches('0');
    if digs.len() <= 15 {
        return Ok(r);
    }
    let neg = r.starts_with('-');
    let body = r.trim_start_matches('-');
    let (ip, fp) = body.split_once('.').unwrap_or((body, ""));
    let all: String = format!("{}{}", ip, fp);
    let exp: i64 = -(fp.len() as i64);
    let coef0 = all.trim_start_matches('0');
    let mut coef: Vec<u8> = coef0.bytes().map(|b| b - b'0').collect();
    let adjusted = coef.len() as i64 + exp - 1;
    let te = adjusted - 14;
    if exp > te {
        for _ in 0..(exp - te) {
            coef.push(0);
        }
    } else if exp < te {
        let drop = (te - exp) as usize;
        let up = coef[coef.len() - drop] >= 5;
        coef.truncate(coef.len() - drop);
        if up {
            let mut i = coef.len();
            loop {
                if i == 0 {
                    coef.insert(0, 1);
                    break;
                }
                i -= 1;
                if coef[i] == 9 {
                    coef[i] = 0;
                } else {
                    coef[i] += 1;
                    break;
                }
            }
        }
    }
    let cs: String = coef.iter().map(|d| (b'0' + d) as char).collect();
    let adj = cs.len() as i64 + te - 1;
    let mut o = String::new();
    if neg {
        o.push('-');
    }
    if te <= 0 && adj >= -6 {
        if te == 0 {
            o.push_str(&cs);
        } else if cs.len() as i64 > -te {
            let k = (cs.len() as i64 + te) as usize;
            o.push_str(&cs[..k]);
            o.push('.');
            o.push_str(&cs[k..]);
        } else {
            o.push_str("0.");
            o.push_str(&"0".repeat((-te - cs.len() as i64) as usize));
            o.push_str(&cs);
        }
    } else {
        o.push_str(&cs[..1]);
        if cs.len() > 1 {
            o.push('.');
            o.push_str(&cs[1..]);
        }
        o.push('E');
        o.push(if adj >= 0 { '+' } else { '-' });
        o.push_str(&adj.abs().to_string());
    }
    Ok(o)
}

fn col_letters(c: i64) -> String {
    let mut s = String::new();
    let mut c = c + 1;
    while c > 0 {
        let m = (c - 1) % 26;
        c = (c - 1) / 26;
        s.insert(0, (65 + m as u8) as char);
    }
    s
}

fn err_text(v: u8) -> &'static str {
    match v {
        0x00 => "#NULL!", 0x07 => "#DIV/0!", 0x0F => "#VALUE!", 0x17 => "#REF!", 0x1D => "#NAME?", 0x24 => "#NUM!", 0x2A => "#N/A", _ => "#VALUE!",
    }
}

fn lo_url(u: &str) -> Option<String> {
    if u.chars().any(is_space) || (!u.starts_with("mailto:") && u.chars().any(|c| (c as u32) > 126)) {
        return None;
    }
    let cs: Vec<char> = u.chars().collect();
    let mut o = String::new();
    for (i, &ch) in cs.iter().enumerate() {
        if ch == '%' && !(i + 2 < cs.len() && cs[i + 1].is_ascii_hexdigit() && cs[i + 2].is_ascii_hexdigit()) {
            o.push_str("%25");
        } else {
            o.push(ch);
        }
    }
    let mut u2 = o;
    if rx!(r"^[a-zA-Z][a-zA-Z0-9+.\-]*://[^/?#]+(?:\n?\z)").is_match(&u2) {
        u2.push('/');
    }
    Some(u2)
}

pub fn read_xls(raw: &[u8], fl: &Flags) -> R<V> {
    let mut bk = parse_bytes(raw)?;
    let figs = if bk.sheets.iter().any(|s| s.has_drawing || s.stype != 0) { super::draw::figures(&bk)? } else { std::collections::HashMap::new() };
    if bk.sheets.iter().any(|s| !s.fcells.is_empty()) {
        let mut res: Vec<(usize, u16, u16, XK)> = Vec::new();
        {
            let mut ev = super::formula::Ev::new(&bk);
            for (si, sh) in bk.sheets.iter().enumerate() {
                if sh.fcells.is_empty() || sh.stype != 0 {
                    continue;
                }
                for ((r, c), _) in &sh.fcells {
                    let v = match ev.formula_cell(si, *r as i64, *c as i64) {
                        Ok(v) => v,
                        Err(Bail(reason)) => {
                            if super::formula::is_soft(&reason) {
                                continue;
                            }
                            return Err(Bail(reason));
                        }
                    };
                    use super::formula::Val;
                    let k = match v {
                        Val::Bool(b) => XK::B(b),
                        Val::Num(x) => XK::N(x),
                        Val::Str(s) => XK::S(s),
                        Val::Err(e) => XK::E(e),
                        _ => XK::N(0.0),
                    };
                    res.push((si, *r, *c, k));
                }
            }
        }
        for (si, r, c, k) in res {
            if let Some(cv) = bk.sheets[si].cells.get_mut(&(r, c)) {
                cv.k = k;
                cv.sst = None;
            }
        }
    }
    let nxf = bk.xfs.len();
    let mut xf_fmt: Vec<String> = Vec::with_capacity(nxf);
    let mut xf_bold: Vec<Bold> = Vec::new();
    let mut xf_bord: Vec<(bool, bool)> = Vec::new();
    let mut xf_bord4: Vec<[bool; 4]> = Vec::new();
    let mut xf_ca: Vec<bool> = Vec::new();
    for x in &bk.xfs {
        xf_ca.push(x.halign == 4 || x.halign == 6);
        xf_fmt.push(lo_format(x.fmt, &bk.formats));
        let (fh, wt) = if (x.font as usize) < bk.fonts.len() { bk.fonts[x.font as usize] } else { (0, 400) };
        xf_bold.push(Bold { b: wt >= 600, size: if fh != 0 { Some(fh as f64 / 20.0) } else { None } });
        let (l, r, t, b) = (x.bd & 15, (x.bd >> 4) & 15, (x.bd >> 8) & 15, (x.bd >> 12) & 15);
        xf_bord.push((l != 0 || r != 0, t != 0 || b != 0));
        xf_bord4.push([l != 0, r != 0, t != 0, b != 0]);
    }
    let mut warnings: Vec<String> = Vec::new();
    let mut sheets: Vec<(usize, &Sh)> = Vec::new();
    for (si, sh) in bk.sheets.iter().enumerate() {
        if sh.visible != 0 {
            warnings.push(format!("hidden sheet skipped: {}", sh.name));
            continue;
        }
        sheets.push((si, sh));
    }
    let ff = FmtFlags { fmtsect: fl.fmtsect, fmtzero: fl.fmtzero, fmtesc: fl.fmtesc };
    let mut fc = FmtCache::default();
    let mut comments: Vec<V> = Vec::new();
    let mut per: Vec<Vec<V>> = Vec::new();
    let bordered = pset();
    let sides: Sides = pmap();
    for (k, (si, sh)) in sheets.iter().enumerate() {
        let page = k as i64 + 1;
        let name = sh.name.as_str();
        let mut cells: Cells = pmap();
        let mut bold: BoldMap = pmap();
        let mut ghost = pset();
        let mut colw: HashMap<i64, f64> = HashMap::new();
        if fl.fmtgenfit {
            for &(c0, c1, w, _xf, _fl) in &sh.cols {
                if w > 0 {
                    let cw = (((w as f64 / 256.0 - 1.0 / 256.0) * 100.0).trunc()) / 100.0;
                    for q in c0..=c1.min(255) {
                        colw.insert(q as i64, cw);
                    }
                }
            }
        }
        let dcw = (if sh.defcolw != 0 { sh.defcolw } else { 8 }) as f64 + 0.96;
        for (&(r, c), cv) in &sh.cells {
            let xf = cv.xf as usize;
            let (txt0, kd): (String, u8) = match &cv.k {
                XK::N(v) => {
                    let f = if xf < nxf { xf_fmt[xf].as_str() } else { "General" };
                    let t = fmt_number(&mut fc, &ff, &num_str(*v)?, f, bk.date1904)?;
                    (t, if fc.is_date(f) { b'd' } else { b'n' })
                }
                XK::S(v) => {
                    let mut t: String = if v.chars().any(|c| matches!(c, '\x00'..='\x08' | '\x0b' | '\x0c' | '\x0e'..='\x1f')) {
                        let mut o = String::new();
                        for ch in v.chars() {
                            if matches!(ch, '\x00'..='\x08' | '\x0b' | '\x0c' | '\x0e'..='\x1f') {
                                if ch == '\x00' {
                                    bail!("NUL character in a string");
                                }
                                o.push_str(&format!("_x{:04X}_", ch as u32));
                            } else {
                                o.push(ch);
                            }
                        }
                        o
                    } else {
                        v.to_string()
                    };
                    if t.chars().count() > 32767 {
                        t = t.chars().take(32767).collect();
                    }
                    if t.contains('\r') {
                        t = t.replace("\r\n", "\n").replace('\r', "\n");
                    }
                    (t, b's')
                }
                XK::B(v) => ((if *v { "TRUE" } else { "FALSE" }).to_string(), b'b'),
                XK::E(v) => (err_text(*v).to_string(), b'e'),
                XK::Z => (String::new(), b'n'),
            };
            let mut txt = if txt0.is_empty() { String::new() } else { clean(&txt0.replace('\r', "")) };
            if !txt.is_ascii() && exotic(&txt) {
                bail!("exotic-text");
            }
            let is_num = matches!(cv.k, XK::N(_));
            if kd == b'n' && is_num && fl.fmtgenfit && is_long_frac(&txt) {
                let f = if xf < nxf { xf_fmt[xf].as_str() } else { "General" };
                if f == "General" || f == "GENERAL" || f.is_empty() {
                    let mc = colw.get(&(c as i64)).copied().unwrap_or(dcw).trunc() as i64 - 1;
                    let ip = txt.split('.').next().unwrap().chars().count() as i64;
                    if mc >= 4 && txt.chars().count() as i64 > mc && mc > ip {
                        let x: f64 = txt.parse().map_err(|_| Bail("float".into()))?;
                        let mut t2 = format!("{:.*}", (mc - ip - 1) as usize, x);
                        while t2.ends_with('0') {
                            t2.pop();
                        }
                        if t2.ends_with('.') {
                            t2.pop();
                        }
                        txt = t2;
                    }
                }
            }
            let pos = (r as i64, c as i64);
            if !strip(&txt).is_empty() {
                cells.insert(pos, (Rc::from(txt.as_str()), kd));
                bold.insert(pos, if xf < nxf { xf_bold[xf] } else { Bold::default() });
                if let Some(si) = cv.sst {
                    if let Some(runs) = bk.sst_runs.get(&(si as usize)) {
                        if runs.len() >= 2 && runs[0] == 0 && (runs[1] as usize) < bk.fonts.len() {
                            let (fh, wt) = bk.fonts[runs[1] as usize];
                            bold.insert(pos, Bold { b: wt >= 600, size: if fh != 0 { Some(fh as f64 / 20.0) } else { None } });
                        }
                    }
                }
            } else if xf < nxf && xf_bord[xf].0 && xf_bord[xf].1 {
                ghost.insert(pos);
            }
        }
        if !cells.is_empty() {
            let lim_r = cells.keys().map(|k| k.0).max().unwrap() + 30;
            let lim_c = cells.keys().map(|k| k.1).max().unwrap() + 2;
            for (&r, &(_h, f)) in &sh.rows {
                if f & 0x80 != 0 && (r as i64) <= lim_r {
                    let rx = ((f >> 16) & 0xFFF) as usize;
                    if rx < nxf && xf_bord[rx].0 && xf_bord[rx].1 {
                        for c in 0..=lim_c {
                            if c > 65535 || !sh.cells.contains_key(&(r, c as u16)) {
                                ghost.insert((r as i64, c));
                            }
                        }
                    }
                }
            }
        }
        let mut notes = sh.notes.clone();
        notes.sort_by_key(|n| (n.1, n.0));
        for (r, c, oid) in notes {
            let t = sh.txo.get(&oid).map(|s| strip(s).to_string()).unwrap_or_default();
            if !t.is_empty() {
                comments.push(dict(vec![("sheet", s(name)), ("cell", s(&format!("{}{}", col_letters(c as i64), r as i64 + 1))), ("text", s(&t)), ("page", V::Int(page))]));
            }
        }
        let mut merges: Vec<Merge> = Vec::new();
        for m in &sh.merges {
            let mm = (m.0 as i64, m.1 as i64, m.2 as i64, m.3 as i64);
            if (m.0 != m.2 || m.1 != m.3) && !merges.contains(&mm) {
                merges.push(mm);
            }
        }
        let mut runs: Vec<((i64, i64), i64)> = Vec::new();
        let mut run_ix: HashMap<(i64, i64), usize> = HashMap::new();
        let mut run: Option<(i64, i64)> = None;
        let mut keys: Vec<(u16, u16)> = sh.cells.iter().filter(|(_, v)| (v.xf as usize) < nxf && xf_ca[v.xf as usize]).map(|(k, _)| *k).collect();
        keys.sort();
        for (r, c) in keys {
            let (r, c) = (r as i64, c as i64);
            let kind_z = matches!(sh.cells[&(r as u16, c as u16)].k, XK::Z);
            if !kind_z {
                run = Some((r, c));
                match run_ix.get(&(r, c)) {
                    Some(&i) => runs[i].1 = c,
                    None => {
                        run_ix.insert((r, c), runs.len());
                        runs.push(((r, c), c));
                    }
                }
            } else if let Some(rn) = run {
                if rn.0 == r && runs[run_ix[&rn]].1 == c - 1 {
                    let i = run_ix[&rn];
                    runs[i].1 = c;
                } else {
                    run = None;
                }
            } else {
                run = None;
            }
        }
        for ((r, c0), c1) in runs {
            if c1 > c0 && !merges.contains(&(r, c0, r, c1)) {
                merges.push((r, c0, r, c1));
            }
        }
        if !merges.is_empty() && !cells.is_empty() {
            let lim_r = cells.keys().map(|k| k.0).max().unwrap() + 30;
            let lim_c = cells.keys().map(|k| k.1).max().unwrap() + 2;
            let nb = [false; 4];
            let sides_at = |pos: (i64, i64)| -> [bool; 4] {
                match sh.cells.get(&(pos.0 as u16, pos.1 as u16)) {
                    Some(e) if (e.xf as usize) < nxf => xf_bord4[e.xf as usize],
                    _ => nb,
                }
            };
            for &(r0, c0, r1, c1) in &merges {
                if r0 > lim_r || c0 > lim_c {
                    continue;
                }
                let bx = (sides_at((r0, c0))[0], sides_at((r0, c1))[1], sides_at((r0, c0))[2], sides_at((r1, c0))[3]);
                let on = (bx.0 || bx.1) && (bx.2 || bx.3);
                for rr in r0..=r1.min(lim_r) {
                    for cc in c0..=c1.min(lim_c) {
                        if cells.contains_key(&(rr, cc)) {
                            continue;
                        }
                        if on {
                            ghost.insert((rr, cc));
                        } else {
                            ghost.remove(&(rr, cc));
                        }
                    }
                }
            }
        }
        let hidden_rows: HashSet<i64> = sh.rows.iter().filter(|(_, (_, f))| f & 0x20 != 0).map(|(r, _)| *r as i64).collect();
        let mut hidden_cols: HashSet<i64> = HashSet::new();
        for &(c0, c1, w, _xf, f) in &sh.cols {
            if f & 1 != 0 || w == 0 {
                for c in c0..=c1.min(255) {
                    hidden_cols.insert(c as i64);
                }
            }
        }
        let dflt_h = (match sh.default_row_h { Some(v) if v != 0 => v, _ => 256 }) as f64 / 20.0;
        let mut rowh: HashMap<i64, f64> = HashMap::new();
        let crow: HashSet<u16> = sh.cells.keys().map(|k| k.0).collect();
        let mut allr: BTreeSet<u16> = crow.iter().copied().collect();
        allr.extend(sh.rows.keys().copied());
        for r in allr {
            let rec = sh.rows.get(&r);
            if let Some(rc) = rec {
                if rc.1 & 0x20 != 0 {
                    continue;
                }
            }
            match rec {
                None => {
                    rowh.insert(r as i64, dflt_h);
                }
                Some(rc) => {
                    let h = (rc.0 & 0x7FFF) as f64 / 20.0;
                    if crow.contains(&r) || rc.1 & 0x40 != 0 || (h - dflt_h).abs() > 0.01 {
                        rowh.insert(r as i64, h);
                    }
                }
            }
        }
        let mut links: Links = Vec::new();
        let mut link_ix: HashMap<Pos, usize> = HashMap::new();
        for ((r0, r1, c0, c1), u) in &sh.links {
            let u = match lo_url(u) {
                Some(u) if !u.is_empty() => u,
                _ => continue,
            };
            let (r0, r1, c0, c1) = (*r0 as i64, *r1 as i64, *c0 as i64, *c1 as i64);
            let area = (r1 - r0 + 1) * (c1 - c0 + 1);
            let cand: Vec<Pos> = if area <= cells.len() as i64 {
                let mut v = Vec::new();
                for rr in r0..=r1 {
                    for cc in c0..=c1 {
                        v.push((rr, cc));
                    }
                }
                v
            } else {
                let mut v: Vec<Pos> = cells.keys().copied().filter(|p| r0 <= p.0 && p.0 <= r1 && c0 <= p.1 && p.1 <= c1).collect();
                v.sort();
                v
            };
            for p in cand {
                if let Some(v) = sh.cells.get(&(p.0 as u16, p.1 as u16)) {
                    if matches!(v.k, XK::S(_)) && cells.contains_key(&p) && !sh.fcells.iter().any(|e| e.0 == (p.0 as u16, p.1 as u16)) {
                        let uv: Rc<str> = Rc::from(u.as_str());
                        match link_ix.get(&p) {
                            Some(&i) => links[i].1 = uv,
                            None => {
                                link_ix.insert(p, links.len());
                                links.push((p, uv));
                            }
                        }
                    }
                }
            }
        }
        if exotic(name) {
            bail!("exotic-name");
        }
        let mut blocks: Vec<V> = vec![dict(vec![("t", s("p")), ("text", s(name)), ("role", s("paragraph")), ("outline", V::Int(1)), ("style", dict(vec![("bold", V::Bool(true))])), ("page", V::Int(page)), ("sheet_name", V::Bool(true))])];
        let gaps = spacer_rows(&fl.l, &rowh, &cells, dflt_h);
        let cx = RegionCtx { fl: &fl.l, from_xls: true, grid: false, bordered: &bordered, sides: &sides, sheethead: true };
        blocks.extend(regions(&cx, &cells, &merges, &bold, &links, page, &hidden_rows, &hidden_cols, &gaps, &ghost)?);
        if fl.l.sheethead && blocks[0].get("sheet_name").is_some() {
            let nn = crate::xlsx::strip_nonword(&blocks[0].text("text")).to_lowercase();
            for b in blocks[1..].iter() {
                if b.get("sheet_head").map_or(false, |v| v.truthy()) && nn.chars().count() >= 3 && crate::xlsx::strip_nonword(&b.text("text")).to_lowercase() == nn {
                    b.pop("outline");
                    b.pop("sheet_head");
                }
            }
        }
        if let Some(items) = figs.get(si) {
            let mut tb: Vec<V> = Vec::new();
            let mut fg: Vec<V> = Vec::new();
            for it in items {
                match it {
                    super::draw::Item::T(row, text) => {
                        if fl.l.sheettextbox {
                            for t in text.split('\n') {
                                let t = strip(&clean(t)).to_string();
                                if !t.is_empty() {
                                    tb.push(para(&t, page, false, vec![("row0", V::Int(*row as i64)), ("textbox", V::Bool(true))]));
                                }
                            }
                        }
                    }
                    super::draw::Item::F(n, ext, alt) => {
                        fg.push(dict(vec![("t", s("figure")), ("kind", s("image")), ("alt", s(alt.as_deref().unwrap_or(""))), ("page", V::Int(page)), ("src", s(&format!("xl/media/image{}.{}", n, ext)))]));
                    }
                }
            }
            crate::xlsx::insert_textboxes(&mut blocks, tb)?;
            blocks.extend(fg);
        }
        per.push(blocks);
    }
    let per = generic_sheet_title(&fl.l, drop_blank_sheets(&fl.l, per, false), true);
    let mut blocks: Vec<V> = Vec::new();
    for bl in per {
        blocks.extend(bl);
    }
    warnings.push("native BIFF reader (xls)".to_string());
    Ok(dict(vec![
        ("blocks", list(blocks)),
        ("meta", dict(vec![("title", V::None), ("author", V::None), ("creation date", V::None), ("modification date", V::None)])),
        ("n_pages", V::Int(std::cmp::max(1, sheets.len() as i64))),
        ("page_wh", V::None),
        ("comments", list(comments)),
        ("warnings", list(warnings.iter().map(|w| s(w)).collect())),
        ("cfg", dict(vec![("implicit_headings", V::Bool(false)), ("no_degen", V::Bool(true))])),
    ]))
}

fn is_long_frac(t: &str) -> bool {
    let b = t.as_bytes();
    let mut i = 0;
    if i < b.len() && b[i] == b'-' {
        i += 1;
    }
    let s0 = i;
    while i < b.len() && b[i].is_ascii_digit() {
        i += 1;
    }
    if i == s0 || i >= b.len() || b[i] != b'.' {
        return false;
    }
    i += 1;
    let f = i;
    while i < b.len() && b[i].is_ascii_digit() {
        i += 1;
    }
    i == b.len() && i - f >= 7
}

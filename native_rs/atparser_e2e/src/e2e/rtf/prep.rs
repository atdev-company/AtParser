// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use super::codec::{self, Cdc};
use crate::bail;
use crate::tir::rx::FxMap;
use crate::util::R;
use memchr::memmem;

pub fn pint(b: &[u8]) -> R<i64> {
    if b.len() > 17 {
        bail!("rtf: huge number");
    }
    let mut v: i64 = 0;
    for &c in b {
        v = v * 10 + (c - b'0') as i64;
    }
    Ok(v)
}
fn is_ws(c: u8) -> bool {
    matches!(c, b' ' | b'\t' | b'\n' | b'\r' | 0x0b | 0x0c)
}
pub fn bstrip(b: &[u8]) -> &[u8] {
    let mut s = 0;
    let mut e = b.len();
    while s < e && is_ws(b[s]) {
        s += 1;
    }
    while e > s && is_ws(b[e - 1]) {
        e -= 1;
    }
    &b[s..e]
}
fn digits_at(d: &[u8], i: usize) -> usize {
    let mut j = i;
    while j < d.len() && d[j].is_ascii_digit() {
        j += 1;
    }
    j
}

pub fn has_mmath(d: &[u8]) -> bool {
    for k in memmem::find_iter(d, b"{\\mmath") {
        match d.get(k + 7) {
            Some(c) if c.is_ascii_alphabetic() => {}
            _ => return true,
        }
    }
    false
}

pub fn bslnl(d: &[u8]) -> Option<Vec<u8>> {
    let mut any = false;
    for k in memchr::memchr_iter(b'\\', d) {
        if let Some(&c) = d.get(k + 1) {
            if c == b'\r' || c == b'\n' {
                any = true;
                break;
            }
        }
    }
    if !any {
        return None;
    }
    let mut out = Vec::with_capacity(d.len() + 16);
    let mut i = 0;
    while i < d.len() {
        let c = d[i];
        if c == b'\\' {
            match d.get(i + 1) {
                Some(b'\\') => {
                    out.extend_from_slice(b"\\\\");
                    i += 2;
                    continue;
                }
                Some(b'\r') => {
                    out.extend_from_slice(b"\\par ");
                    i += 2;
                    if d.get(i) == Some(&b'\n') {
                        i += 1;
                    }
                    continue;
                }
                Some(b'\n') => {
                    out.extend_from_slice(b"\\par ");
                    i += 2;
                    continue;
                }
                _ => {}
            }
        }
        out.push(c);
        i += 1;
    }
    Some(out)
}

fn group_end(d: &[u8], mut i: usize) -> Option<usize> {
    let mut depth = 0i64;
    let n = d.len();
    while i < n {
        let c = d[i];
        if c == 0x5c {
            i += 2;
            continue;
        }
        if c == b'{' {
            depth += 1;
        } else if c == b'}' {
            depth -= 1;
            if depth == 0 {
                return Some(i + 1);
            }
        }
        i += 1;
    }
    None
}

fn vis_skip(w: &[u8]) -> bool {
    matches!(
        w,
        b"pict" | b"shppict" | b"nonshppict" | b"object" | b"objdata" | b"fonttbl" | b"colortbl" | b"stylesheet" | b"sp" | b"sn" | b"sv" | b"shpinst" | b"shprslt" | b"do" | b"fldinst" | b"listtext" | b"pntext" | b"bin" | b"info" | b"panose" | b"blipuid"
    )
}
fn visible_chars(body: &[u8]) -> usize {
    let (mut n, mut depth, mut skip, mut first) = (0usize, 0i64, None::<i64>, false);
    let mut i = 0;
    let len = body.len();
    while i < len {
        let c = body[i];
        let (mut w, mut br, mut txt): (Option<&[u8]>, Option<u8>, Option<&[u8]>) = (None, None, None);
        let mut star = false;
        let start = i;
        if c == b'\\' {
            let c1 = body.get(i + 1).copied();
            match c1 {
                Some(b'*') => {
                    star = true;
                    i += 2;
                }
                Some(l) if l.is_ascii_alphabetic() => {
                    let mut j = i + 1;
                    while j < len && body[j].is_ascii_alphabetic() {
                        j += 1;
                    }
                    w = Some(&body[i + 1..j]);
                    if j < len && body[j] == b'-' {
                        j += 1;
                    }
                    j = digits_at(body, j);
                    if j < len && body[j] == b' ' {
                        j += 1;
                    }
                    i = j;
                }
                Some(b'\'') if i + 3 < len + 0 && body.get(i + 2).map_or(false, |x| x.is_ascii_hexdigit()) && body.get(i + 3).map_or(false, |x| x.is_ascii_hexdigit()) => {
                    i += 4;
                }
                Some(x) if x != b'\n' => {
                    i += 2;
                }
                _ => {
                    i += 1;
                    continue;
                }
            }
        } else if c == b'{' || c == b'}' {
            br = Some(c);
            i += 1;
        } else if c == b'\r' || c == b'\n' {
            i += 1;
            continue;
        } else {
            let mut j = i;
            while j < len && !matches!(body[j], b'\\' | b'{' | b'}' | b'\r' | b'\n') {
                j += 1;
            }
            txt = Some(&body[i..j]);
            i = j;
        }
        let _ = start;
        if br == Some(b'{') {
            depth += 1;
            first = true;
            continue;
        }
        if br == Some(b'}') {
            depth -= 1;
            if let Some(s) = skip {
                if depth < s {
                    skip = None;
                }
            }
            continue;
        }
        if skip.is_none() && (star || (first && w.map_or(false, vis_skip))) {
            skip = Some(depth);
        }
        first = false;
        if skip.is_none() {
            if let Some(t) = txt {
                n += bstrip(t).len();
            }
        }
    }
    n
}

pub fn hoist_heavy_hf(d: &[u8]) -> Option<Vec<u8>> {
    let mut pos: Vec<usize> = memmem::find_iter(d, b"{\\header").chain(memmem::find_iter(d, b"{\\footer")).collect();
    if pos.is_empty() {
        return None;
    }
    pos.sort_unstable();
    let (mut out, mut tail): (Vec<u8>, Vec<u8>) = (Vec::new(), Vec::new());
    let (mut last, mut done_h, mut done_f) = (0usize, false, false);
    let mut any = false;
    for p in pos {
        let kind_h = d[p + 2] == b'h';
        let lower = |c: Option<&u8>| c.map_or(false, |c| c.is_ascii_lowercase());
        let c1 = d.get(p + 8);
        let mend = if matches!(c1, Some(b'r') | Some(b'f')) {
            if lower(d.get(p + 9)) {
                continue;
            }
            p + 9
        } else {
            if lower(c1) {
                continue;
            }
            p + 8
        };
        if p < last || (kind_h && done_h) || (!kind_h && done_f) {
            continue;
        }
        let end = match group_end(d, p) {
            Some(e) => e,
            None => continue,
        };
        let body = &d[mend..end - 1];
        let nchar = visible_chars(body);
        if !(nchar > 300 || (memmem::find_iter(body, b"\\cell").count() >= 4 && nchar > 60)) {
            continue;
        }
        if kind_h {
            done_h = true;
        } else {
            done_f = true;
        }
        any = true;
        out.extend_from_slice(&d[last..p]);
        if kind_h {
            out.push(b'{');
            out.extend_from_slice(body);
            out.push(b'}');
        } else {
            tail.push(b'{');
            tail.extend_from_slice(body);
            tail.push(b'}');
        }
        last = end;
    }
    if !any {
        return None;
    }
    out.extend_from_slice(&d[last..]);
    let mut e = out.len();
    while e > 0 && is_ws(out[e - 1]) {
        e -= 1;
    }
    let k = memchr::memrchr(b'}', &out[..e]);
    match k {
        Some(k) if !tail.is_empty() && k > 0 => {
            let mut res = Vec::with_capacity(out.len() + tail.len());
            res.extend_from_slice(&out[..k]);
            res.extend_from_slice(&tail);
            res.extend_from_slice(&out[k..]);
            Some(res)
        }
        _ => Some(out),
    }
}

pub struct Style {
    pub name: String,
    pub outline: Option<i64>,
    pub align: Option<u8>,
    pub fs: Option<f64>,
    pub b: Option<bool>,
    pub based: Option<i64>,
}
pub struct Tables {
    pub cp_name: String,
    pub cp_explicit: bool,
    pub fonts: FxMap<i64, Option<&'static str>>,
    pub symbol_fonts: Vec<i64>,
    pub faces: FxMap<i64, String>,
    pub styles: Vec<(i64, Style)>,
    pub sidx: FxMap<i64, usize>,
}
fn charset_cp(n: i64) -> Option<&'static str> {
    Some(match n {
        0 | 1 | 2 => "cp1252",
        77 => "mac_roman",
        128 => "cp932",
        129 => "cp949",
        130 => "johab",
        134 => "gbk",
        136 => "big5",
        161 => "cp1253",
        162 => "cp1254",
        163 => "cp1258",
        177 => "cp1255",
        178 => "cp1256",
        186 => "cp1257",
        204 => "cp1251",
        222 => "cp874",
        238 => "cp1250",
        _ => return None,
    })
}
fn find_sub(h: &[u8], n: &[u8]) -> Option<usize> {
    memmem::find(h, n)
}
fn style_name(grp: &[u8], sn2: bool) -> String {
    let mut s = String::new();
    let n = grp.len();
    let mut i = 0;
    while i < n {
        let c = grp[i];
        if c == b'\\' && i + 1 < n && grp[i + 1].is_ascii_alphabetic() {
            let mut j = i + 1;
            while j < n && grp[j].is_ascii_alphabetic() {
                j += 1;
            }
            if j < n && grp[j] == b'-' {
                j += 1;
            }
            j = digits_at(grp, j);
            if j < n && grp[j] == b' ' {
                j += 1;
            }
            i = j;
            continue;
        }
        s.push(c as char);
        i += 1;
    }
    let t = s.trim_matches(|c| c == ' ' || c == ';');
    if sn2 {
        let u: String = t.chars().filter(|c| *c != '\r' && *c != '\n').collect();
        return u.trim_matches(|c| c == ' ' || c == ';' || c == '\t').to_string();
    }
    t.to_string()
}

pub fn tables(d: &[u8], rtfstylefs: bool, rtfstyname2: bool) -> R<Tables> {
    let mut t = Tables { cp_name: "cp1252".into(), cp_explicit: false, fonts: FxMap::default(), symbol_fonts: vec![], faces: FxMap::default(), styles: vec![], sidx: FxMap::default() };
    let h = &d[..d.len().min(4000)];
    for k in memmem::find_iter(h, b"\\ansicpg") {
        let e = digits_at(h, k + 8);
        if e > k + 8 {
            t.cp_name = format!("cp{}", std::str::from_utf8(&h[k + 8..e]).unwrap());
            t.cp_explicit = true;
            break;
        }
    }
    let f = &d[..d.len().min(200000)];
    faces(f, &mut t.faces);
    let mut lastend = 0usize;
    for p in memmem::find_iter(f, b"{\\f") {
        if p < lastend {
            continue;
        }
        let de = digits_at(f, p + 3);
        if de == p + 3 {
            continue;
        }
        let mut q = de;
        let mut found = None;
        while q < f.len() {
            if f[q..].starts_with(b"\\fcharset") {
                let ce = digits_at(f, q + 9);
                if ce > q + 9 {
                    found = Some((q + 9, ce));
                    break;
                }
            }
            if matches!(f[q], b'{' | b'}' | b';') {
                break;
            }
            q += 1;
        }
        let (cs, ce) = match found {
            Some(x) => x,
            None => continue,
        };
        let mut ge = ce;
        while ge < f.len() && !matches!(f[ge], b'{' | b'}' | b';') {
            ge += 1;
        }
        lastend = ge;
        let fnum = pint(&f[p + 3..de])?;
        let cset = pint(&f[cs..ce])?;
        t.fonts.insert(fnum, charset_cp(cset));
        let name: String = f[ce..ge].iter().map(|&b| (b as char).to_ascii_lowercase()).collect();
        if cset == 2 || name.contains("wingdings") || name.contains("symbol") || name.contains("webdings") {
            if !t.symbol_fonts.contains(&fnum) {
                t.symbol_fonts.push(fnum);
            }
        }
    }
    if let Some(i) = find_sub(d, b"{\\stylesheet") {
        let (mut depth, mut j) = (0i64, i);
        while j < d.len() {
            let prev_bs = j > 0 && d[j - 1] == b'\\';
            if d[j] == b'{' && !prev_bs {
                depth += 1;
            } else if d[j] == b'}' && !prev_bs {
                depth -= 1;
                if depth == 0 {
                    break;
                }
            }
            j += 1;
        }
        let seg = if i + 12 <= j { &d[i + 12..j] } else { &d[0..0] };
        let mut k = 0;
        while k < seg.len() {
            if seg[k] != b'{' {
                k += 1;
                continue;
            }
            let mut e = k + 1;
            while e < seg.len() && seg[e] != b'{' && seg[e] != b'}' {
                e += 1;
            }
            if e < seg.len() && seg[e] == b'}' {
                let grp = &seg[k + 1..e];
                style_group(&mut t, grp, rtfstylefs, rtfstyname2)?;
                k = e + 1;
            } else {
                k = e;
            }
        }
        for k in 0..t.styles.len() {
            let mut seen: Vec<i64> = vec![];
            let mut cur: Option<usize> = Some(k);
            while let Some(ci) = cur {
                let based = t.styles[ci].1.based;
                let bs = match based {
                    Some(b) => b,
                    None => break,
                };
                if seen.contains(&bs) || !(t.styles[k].1.fs.is_none() || t.styles[k].1.b.is_none()) {
                    break;
                }
                seen.push(bs);
                cur = t.sidx.get(&bs).copied();
                if let Some(ni) = cur {
                    let (cfs, cb) = (t.styles[ni].1.fs, t.styles[ni].1.b);
                    let v = &mut t.styles[k].1;
                    if v.fs.is_none() {
                        v.fs = cfs;
                    }
                    if v.b.is_none() {
                        v.b = cb;
                    }
                }
            }
        }
    }
    Ok(t)
}

fn style_group(t: &mut Tables, grp: &[u8], rtfstylefs: bool, sn2: bool) -> R<()> {
    let mut i = 0;
    while i < grp.len() && is_ws(grp[i]) {
        i += 1;
    }
    if !(grp.get(i) == Some(&b'\\') && grp.get(i + 1) == Some(&b's')) {
        return Ok(());
    }
    let de = digits_at(grp, i + 2);
    if de == i + 2 {
        return Ok(());
    }
    let sid = pint(&grp[i + 2..de])?;
    let mut outline = None;
    for k in memmem::find_iter(grp, b"\\outlinelevel") {
        if let Some(c) = grp.get(k + 13) {
            if c.is_ascii_digit() {
                outline = Some((c - b'0') as i64 + 1);
                break;
            }
        }
    }
    let name = style_name(grp, sn2);
    let mut align = None;
    for k in memmem::find_iter(grp, b"\\q") {
        if let Some(c) = grp.get(k + 2) {
            if matches!(c, b'l' | b'c' | b'r' | b'j') && !grp.get(k + 3).map_or(false, |x| x.is_ascii_lowercase()) {
                align = Some(*c);
                break;
            }
        }
    }
    let mut fs = None;
    for k in memmem::find_iter(grp, b"\\fs") {
        if !rtfstylefs && k > 0 && grp[k - 1].is_ascii_lowercase() {
            continue;
        }
        let e = digits_at(grp, k + 3);
        if e > k + 3 {
            fs = Some(pint(&grp[k + 3..e])? as f64 / 2.0);
            break;
        }
    }
    let mut b = None;
    for k in memmem::find_iter(grp, b"\\b") {
        if grp.get(k + 2).map_or(false, |x| x.is_ascii_lowercase()) {
            continue;
        }
        b = Some(grp.get(k + 2) != Some(&b'0'));
        break;
    }
    let mut based = None;
    for k in memmem::find_iter(grp, b"\\sbasedon") {
        let e = digits_at(grp, k + 9);
        if e > k + 9 {
            based = Some(pint(&grp[k + 9..e])?);
            break;
        }
    }
    let st = Style { name, outline, align, fs, b, based };
    if let Some(&ix) = t.sidx.get(&sid) {
        t.styles[ix].1 = st;
    } else {
        t.sidx.insert(sid, t.styles.len());
        t.styles.push((sid, st));
    }
    Ok(())
}

pub type TsMap = [u8; 6];
pub fn side_ix(c: u8) -> Option<usize> {
    Some(match c {
        b't' => 0,
        b'b' => 1,
        b'l' => 2,
        b'r' => 3,
        b'h' => 4,
        b'v' => 5,
        _ => return None,
    })
}
fn brd_vis(spec: &[u8]) -> Option<bool> {
    let mut ws: Vec<(&[u8], &[u8])> = vec![];
    for k in memmem::find_iter(spec, b"\\brdr") {
        let mut j = k + 5;
        while j < spec.len() && spec[j].is_ascii_lowercase() {
            j += 1;
        }
        if j == k + 5 {
            continue;
        }
        let w = &spec[k + 1..j];
        let ns = j;
        if j < spec.len() && spec[j] == b'-' {
            j += 1;
        }
        j = digits_at(spec, j);
        ws.push((w, &spec[ns..j]));
    }
    if ws.iter().any(|(w, _)| *w == b"brdrtbl") {
        return None;
    }
    if ws.is_empty() || ws.iter().any(|(w, _)| matches!(*w, b"brdrnil" | b"brdrnone" | b"brdrhidden")) {
        return Some(false);
    }
    if ws.iter().any(|(w, n)| *w == b"brdrw" && *n == b"0") {
        return Some(false);
    }
    Some(ws.iter().any(|(w, _)| !matches!(*w, b"brdrw" | b"brdrcf" | b"brdrsh" | b"brdrframe" | b"brdrsp")))
}
pub fn table_styles(d: &[u8]) -> R<FxMap<i64, TsMap>> {
    let mut out: FxMap<i64, TsMap> = FxMap::default();
    let pat = b"{\\*\\ts";
    for k in memmem::find_iter(d, pat) {
        let de = digits_at(d, k + 6);
        if de == k + 6 || !d[de..].starts_with(b"\\tsrowd") {
            continue;
        }
        let bs = de + 7;
        let mut e = bs;
        while e < d.len() && d[e] != b'{' && d[e] != b'}' {
            e += 1;
        }
        if e >= d.len() || d[e] != b'}' {
            continue;
        }
        let body = &d[bs..e];
        let mut m: TsMap = [0; 6];
        for q in memmem::find_iter(body, b"\\tsbrdr") {
            let sc = match body.get(q + 7) {
                Some(c) => *c,
                None => continue,
            };
            let ix = match side_ix(sc) {
                Some(i) => i,
                None => continue,
            };
            let mut j = q + 8;
            let spec_start = j;
            loop {
                if body[j..].starts_with(b"\\brdr") {
                    let mut x = j + 5;
                    while x < body.len() && body[x].is_ascii_lowercase() {
                        x += 1;
                    }
                    if x == j + 5 {
                        break;
                    }
                    if x < body.len() && body[x] == b'-' {
                        x += 1;
                    }
                    x = digits_at(body, x);
                    j = x;
                } else {
                    break;
                }
            }
            let v = brd_vis(&body[spec_start..j]);
            m[ix] = if v == Some(true) { 2 } else { 1 };
        }
        out.insert(pint(&d[k + 6..de])?, m);
    }
    Ok(out)
}

pub type Level = (i64, i64, String);
pub fn list_table(d: &[u8]) -> R<FxMap<i64, Vec<Level>>> {
    let mut lists: Vec<(Vec<u8>, Vec<Level>)> = vec![];
    let mut ucs: Option<Vec<(usize, i64)>> = None;
    let mut pos = 0usize;
    while let Some(k) = memmem::find(&d[pos..], b"{\\list\\list") {
        let k = pos + k;
        let mut s = k + 11;
        for w in [&b"template"[..], b"simple", b"hybrid"] {
            if d[s..].starts_with(w) {
                s += w.len();
                break;
            }
        }
        let mut q = k + 11;
        let mut found = None;
        loop {
            if q >= d.len() {
                break;
            }
            if d[q..].starts_with(b"\\listid") {
                let mut x = q + 7;
                if x < d.len() && d[x] == b'-' {
                    x += 1;
                }
                let e = digits_at(d, x);
                if e > x {
                    found = Some((q + 7, e));
                    break;
                }
            }
            if d[q] == b'\n' {
                break;
            }
            q += 1;
        }
        let (is, ie) = match found {
            Some(x) => x,
            None => {
                pos = k + 1;
                continue;
            }
        };
        let body = &d[k..ie];
        let mut levels: Vec<Level> = vec![];
        let mut bp = 0usize;
        while let Some(a) = memmem::find(&body[bp..], b"{\\listlevel") {
            let a = bp + a;
            let g1s = a + 11;
            let lt = match memmem::find(&body[g1s..], b"{\\leveltext") {
                Some(x) => g1s + x,
                None => break,
            };
            let g2s = lt + 11;
            let ce = match memchr::memchr(b'}', &body[g2s..]) {
                Some(x) => g2s + x,
                None => break,
            };
            let g1 = &body[g1s..lt];
            let g2 = &body[g2s..ce];
            let nfc = find_num(g1, b"\\levelnfc")?;
            let st = find_num(g1, b"\\levelstartat")?;
            let ucs = ucs.get_or_insert_with(|| super::math::uc_index(d));
            let tpl = level_template(g2, super::math::uc_at(ucs, k + g2s))?;
            levels.push((nfc.unwrap_or(0), st.unwrap_or(1), tpl));
            bp = ce + 1;
        }
        lists.push((d[is..ie].to_vec(), levels));
        pos = ie;
    }
    let mut out: FxMap<i64, Vec<Level>> = FxMap::default();
    let mut pos = 0usize;
    while let Some(k) = memmem::find(&d[pos..], b"\\listoverride\\listid") {
        let k = pos + k;
        let mut x = k + 20;
        if x < d.len() && d[x] == b'-' {
            x += 1;
        }
        let e = digits_at(d, x);
        if e == x {
            pos = k + 1;
            continue;
        }
        let id = &d[k + 20..e];
        let mut q = e;
        let mut found = None;
        loop {
            if q >= d.len() {
                break;
            }
            if d[q..].starts_with(b"\\ls") {
                let de = digits_at(d, q + 3);
                if de > q + 3 {
                    found = Some((q + 3, de));
                    break;
                }
            }
            if d[q] == b'\n' {
                break;
            }
            q += 1;
        }
        match found {
            Some((a, b)) => {
                if let Some(l) = lists.iter().rev().find(|l| l.0 == id) {
                    out.insert(pint(&d[a..b])?, l.1.clone());
                }
                pos = b;
            }
            None => pos = k + 1,
        }
    }
    Ok(out)
}
fn find_num(g: &[u8], key: &[u8]) -> R<Option<i64>> {
    for k in memmem::find_iter(g, key) {
        let e = digits_at(g, k + key.len());
        if e > k + key.len() {
            return Ok(Some(pint(&g[k + key.len()..e])?));
        }
    }
    Ok(None)
}
fn level_template(g2: &[u8], uc0: i64) -> R<String> {
    let mut raw: Vec<u8> = Vec::with_capacity(g2.len());
    let mut i = 0;
    while i < g2.len() {
        if g2[i..].starts_with(b"\\leveltemplateid") {
            let mut x = i + 16;
            if x < g2.len() && g2[x] == b'-' {
                x += 1;
            }
            let e = digits_at(g2, x);
            if e > x {
                i = e;
                continue;
            }
        }
        raw.push(g2[i]);
        i += 1;
    }
    let raw = bstrip(&raw);
    enum Ch {
        Hex(i64),
        Ch(char),
    }
    let mut chars: Vec<Ch> = vec![];
    let (mut uc, mut skip) = (uc0, 0i64);
    let mut i = 0;
    while i < raw.len() {
        let c = raw[i];
        if c == b'\\' {
            if raw[i..].starts_with(b"\\uc") {
                let e = digits_at(raw, i + 3);
                if e > i + 3 {
                    uc = pint(&raw[i + 3..e])?;
                    i = if raw.get(e) == Some(&b' ') { e + 1 } else { e };
                    continue;
                }
            }
            if raw.get(i + 1) == Some(&b'\'') && raw.get(i + 2).map_or(false, |x| x.is_ascii_hexdigit()) && raw.get(i + 3).map_or(false, |x| x.is_ascii_hexdigit()) {
                let v = i64::from_str_radix(std::str::from_utf8(&raw[i + 2..i + 4]).unwrap(), 16).unwrap();
                // the \uc fallback after \u; \'00..\'08 are level numbers, never fallback bytes
                if skip > 0 && v >= 0x20 {
                    skip -= 1;
                } else {
                    skip = 0;
                    chars.push(Ch::Hex(v));
                }
                i += 4;
                continue;
            }
            if raw.get(i + 1) == Some(&b'u') {
                let mut x = i + 2;
                if x < raw.len() && raw[x] == b'-' {
                    x += 1;
                }
                let e = digits_at(raw, x);
                if e > x {
                    let neg = raw[i + 2] == b'-';
                    let mag = pint(&raw[x..e])?;
                    let v = if neg { -mag } else { mag };
                    let cp = if v >= 0 { v } else { v + 65536 };
                    if cp < 0 || cp > 0x10FFFF {
                        bail!("rtf: list chr() error");
                    }
                    let ch = char::from_u32(cp as u32).ok_or_else(|| crate::util::Bail("rtf: list surrogate".into()))?;
                    chars.push(Ch::Ch(ch));
                    skip = uc;
                    let mut y = e;
                    if y < raw.len() && raw[y] == b' ' {
                        y += 1;
                    }
                    i = y;
                    continue;
                }
            }
            i += 1;
            continue;
        }
        if c == b';' {
            skip = 0;
            i += 1;
            continue;
        }
        if skip > 0 {
            skip -= 1;
        } else if !is_ws(c) {
            chars.push(Ch::Ch(c as char));
        }
        i += 1;
    }
    let skip = matches!(chars.first(), Some(Ch::Hex(_)));
    let mut tpl = String::new();
    for ch in chars.iter().skip(if skip { 1 } else { 0 }) {
        match ch {
            Ch::Hex(v) => {
                if *v < 9 {
                    tpl.push('%');
                    tpl.push_str(&(v + 1).to_string());
                } else {
                    tpl.push(char::from_u32(*v as u32).unwrap());
                }
            }
            Ch::Ch(c) => tpl.push(*c),
        }
    }
    Ok(tpl)
}

pub fn color_table(d: &[u8]) -> R<Vec<Option<String>>> {
    let mut out = vec![];
    if let Some(k) = memmem::find(d, b"{\\colortbl") {
        let s = k + 10;
        let e = match memchr::memchr(b'}', &d[s..]) {
            Some(x) => s + x,
            None => return Ok(out),
        };
        let body = &d[s..e];
        let parts: Vec<&[u8]> = body.split(|&c| c == b';').collect();
        for ent in &parts[..parts.len() - 1] {
            let mut rgb = [0i64; 3];
            let mut all = true;
            for (n, key) in [&b"\\red"[..], b"\\green", b"\\blue"].iter().enumerate() {
                match find_num(ent, key)? {
                    Some(v) => rgb[n] = v,
                    None => all = false,
                }
            }
            out.push(if all { Some(format!("#{:02x}{:02x}{:02x}", rgb[0], rgb[1], rgb[2])) } else { None });
        }
    }
    Ok(out)
}

pub fn codec_of(name: &str) -> Cdc {
    codec::lookup(name)
}

fn faces(d: &[u8], out: &mut FxMap<i64, String>) {
    let ws = |c: u8| matches!(c, b' ' | b'\t' | b'\n' | b'\r' | 0x0b | 0x0c);
    let mut from = 0usize;
    for p in memmem::find_iter(d, b"{\\f") {
        if p < from {
            continue;
        }
        let mut i = p + 3;
        let mut num: i64 = 0;
        while i < d.len() && d[i].is_ascii_digit() {
            num = num.saturating_mul(10).saturating_add((d[i] - b'0') as i64);
            i += 1;
        }
        if i == p + 3 {
            continue;
        }
        let start = i;
        while i < d.len() {
            let c = d[i];
            if c == b'\\' {
                i += 1;
                while i < d.len() && !matches!(d[i], b'{' | b'}' | b';' | b'\\') && !ws(d[i]) {
                    i += 1;
                }
            } else if c == b'{' {
                match d[i + 1..].iter().position(|&x| x == b'{' || x == b'}') {
                    Some(k) if d[i + 1 + k] == b'}' => i += k + 2,
                    _ => break,
                }
            } else if ws(c) {
                i += 1;
            } else {
                break;
            }
        }
        while i < d.len() && !matches!(d[i], b'{' | b'}' | b';' | b'\\') {
            i += 1;
        }
        if i >= d.len() || d[i] != b';' {
            continue;
        }
        from = i + 1;
        if out.contains_key(&num) {
            continue;
        }
        let g = &d[start..i];
        let mut name = String::new();
        let mut j = 0;
        while j < g.len() {
            let c = g[j];
            if c == b'{' {
                if let Some(k) = g[j + 1..].iter().position(|&x| x == b'{' || x == b'}') {
                    if g[j + 1 + k] == b'}' {
                        j += k + 2;
                        continue;
                    }
                }
            } else if c == b'\\' && j + 1 < g.len() {
                let mut k = j + 1;
                if g[k].is_ascii_lowercase() {
                    while k < g.len() && g[k].is_ascii_lowercase() {
                        k += 1;
                    }
                    if k < g.len() && g[k] == b'-' {
                        k += 1;
                    }
                    while k < g.len() && g[k].is_ascii_digit() {
                        k += 1;
                    }
                    if k < g.len() && g[k] == b' ' {
                        k += 1;
                    }
                    j = k;
                } else {
                    j += 2;
                }
                continue;
            }
            name.push(c as char);
            j += 1;
        }
        out.insert(num, crate::util::strip(&name).to_lowercase());
    }
}

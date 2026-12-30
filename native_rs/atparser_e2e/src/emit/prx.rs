// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use crate::unitab::is_nd;
use crate::unitab2::is_w;
use crate::util::is_space;

pub fn is_alpha(c: char) -> bool {
    if c.is_ascii() {
        return c.is_ascii_alphabetic();
    }
    let cp = c as u32;
    super::unialpha::ALPHA
        .binary_search_by(|&(lo, hi)| if cp < lo { std::cmp::Ordering::Greater } else if cp > hi { std::cmp::Ordering::Less } else { std::cmp::Ordering::Equal })
        .is_ok()
}
#[inline]
pub fn d(c: char) -> bool {
    if c.is_ascii() { c.is_ascii_digit() } else { is_nd(c) }
}
pub fn exotic(s: &str) -> bool {
    s.chars().any(|c| matches!(c, '\u{130}' | '\u{131}' | '\u{17f}' | '\u{212a}'))
}
pub fn cs(s: &str) -> Vec<char> {
    s.chars().collect()
}
fn ws_run(c: &[char], mut i: usize) -> usize {
    while i < c.len() && is_space(c[i]) {
        i += 1;
    }
    i
}
fn dig_run(c: &[char], mut i: usize) -> usize {
    while i < c.len() && d(c[i]) {
        i += 1;
    }
    i
}
fn is_ascii_letter(c: char) -> bool {
    c.is_ascii_alphabetic()
}

pub fn ns_item(ln: &str) -> Option<(usize, &str, &str)> {
    let b = ln.as_bytes();
    let mut i = 0;
    while i < b.len() && b[i] == b' ' {
        i += 1;
    }
    let ind = i;
    let rest = &ln[i..];
    let mut it = rest.char_indices();
    let (_, c0) = it.next()?;
    let ws_after = |p: usize| -> Option<usize> {
        let mut q = p;
        for (k, ch) in rest[p..].char_indices() {
            if is_space(ch) {
                q = p + k + ch.len_utf8();
            } else {
                break;
            }
        }
        if q > p { Some(q) } else { None }
    };
    let mk_end: Option<usize> = if matches!(c0, '-' | '*' | '+') {
        ws_after(1)
    } else {
        None
    };
    let mk_end = match mk_end {
        Some(e) => Some(e),
        None => {
            let mut e = None;
            if d(c0) {
                let mut n = 0;
                let mut p = 0;
                for (k, ch) in rest.char_indices() {
                    if d(ch) {
                        n += 1;
                        p = k + ch.len_utf8();
                    } else {
                        break;
                    }
                }
                if n <= 3 {
                    if let Some(ch) = rest[p..].chars().next() {
                        if ch == '.' || ch == ')' {
                            e = ws_after(p + 1);
                        }
                    }
                }
            }
            if e.is_none() {
                let mut p = 0;
                if c0 == '(' {
                    p = 1;
                }
                let mut ci = rest[p..].chars();
                if let (Some(l), Some(m)) = (ci.next(), ci.next()) {
                    if is_ascii_letter(l) && (m == '.' || m == ')') {
                        e = ws_after(p + 1 + 1);
                    }
                }
            }
            e
        }
    };
    let me = mk_end?;
    Some((ind, &rest[..me], &rest[me..]))
}
pub fn ns_alpha(t: &str) -> bool {
    let c = cs(t);
    let mut i = 0;
    if i < c.len() && c[i] == '(' {
        i += 1;
    }
    i + 2 < c.len() + 0 && is_ascii_letter(c[i]) && (c[i + 1] == '.' || c[i + 1] == ')') && is_space(c[i + 2])
}
pub fn ns_num(t: &str) -> bool {
    let c = cs(t);
    let mut i = 0;
    if i < c.len() && c[i] == '(' {
        i += 1;
    }
    let e = dig_run(&c, i);
    let n = e - i;
    (1..=3).contains(&n) && e + 1 < c.len() && (c[e] == '.' || c[e] == ')') && is_space(c[e + 1])
}
pub fn ns_dot(t: &str) -> bool {
    let c = cs(t);
    let mut i = dig_run(&c, 0);
    if i == 0 {
        return false;
    }
    let mut groups = 0;
    while i < c.len() && c[i] == '.' {
        let e = dig_run(&c, i + 1);
        if e == i + 1 {
            break;
        }
        i = e;
        groups += 1;
    }
    if groups == 0 {
        return false;
    }
    if i < c.len() && c[i] == '.' {
        i += 1;
    }
    i < c.len() && is_space(c[i])
}
pub fn starts_digit(s: &str) -> bool {
    s.chars().next().map_or(false, d)
}
pub fn mk_alpha(s: &str) -> bool {
    let c = cs(s);
    let mut i = 0;
    if i < c.len() && c[i] == '(' {
        i += 1;
    }
    i + 1 < c.len() && is_ascii_letter(c[i]) && (c[i + 1] == '.' || c[i + 1] == ')')
}
pub fn alpha_a(s: &str) -> bool {
    let c = cs(s);
    let mut i = 0;
    if i < c.len() && c[i] == '(' {
        i += 1;
    }
    i + 1 < c.len() && (c[i] == 'a' || c[i] == 'A') && (c[i + 1] == '.' || c[i + 1] == ')')
}
pub fn circ1(c: char) -> bool {
    ('\u{2460}'..='\u{2473}').contains(&c)
}
fn cl_circ0(ln: &str) -> Option<(usize, bool, &str)> {
    let mut i = 0;
    let b = ln.as_bytes();
    while i < b.len() && b[i] == b' ' {
        i += 1;
    }
    let ind = i;
    let rest = &ln[i..];
    let try_c = |s: &str| -> bool {
        let mut it = s.chars();
        match it.next() {
            Some(c) if circ1(c) || ('\u{3260}'..='\u{326d}').contains(&c) => {
                let r: Vec<char> = it.collect();
                r.iter().any(|&x| !is_space(x))
            }
            _ => false,
        }
    };
    let mut it = rest.chars();
    if let Some(c0) = it.next() {
        if matches!(c0, '-' | '*' | '+') {
            let after = &rest[1..];
            let w: usize = after.chars().take_while(|&x| is_space(x)).map(|x| x.len_utf8()).sum();
            if w > 0 {
                let c = &after[w..];
                if try_c(c) {
                    return Some((ind, true, c));
                }
            }
        }
    }
    if try_c(rest) {
        return Some((ind, false, rest));
    }
    None
}
pub fn cl_circ(ln: &str) -> Option<(usize, &str)> {
    let (ind, b, c) = cl_circ0(ln)?;
    if b && ind > 0 {
        return None;
    }
    let mut it = c.chars();
    it.next();
    if it.any(circ1) {
        return None;
    }
    Some((ind, c))
}
pub fn cl_num(ln: &str) -> bool {
    let c = cs(ln);
    let mut i = 0;
    while i < c.len() && c[i] == ' ' {
        i += 1;
    }
    let e = dig_run(&c, i);
    if !(1..=2).contains(&(e - i)) || e >= c.len() || !(c[e] == '.' || c[e] == ')') {
        return false;
    }
    let w = ws_run(&c, e + 1);
    w > e + 1 && w < c.len()
}
pub fn cl_han(ln: &str) -> bool {
    let c = cs(ln);
    let mut i = 0;
    while i < c.len() && c[i] == ' ' {
        i += 1;
    }
    if i + 1 >= c.len() || !('\u{ac00}'..='\u{d7a3}').contains(&c[i]) || !(c[i + 1] == '.' || c[i + 1] == ')') {
        return false;
    }
    let w = ws_run(&c, i + 2);
    w > i + 2 && w < c.len()
}
pub fn list_mark(s: &str) -> bool {
    let mut it = s.chars().peekable();
    while let Some(&c) = it.peek() {
        if c == ' ' || c == '\t' {
            it.next();
        } else {
            break;
        }
    }
    let c0 = match it.next() {
        Some(c) => c,
        None => return false,
    };
    let sp = |c: Option<char>| matches!(c, Some(' ') | Some('\t'));
    if matches!(c0, '-' | '*' | '+') {
        return sp(it.next());
    }
    if d(c0) {
        let mut n = 1;
        loop {
            let c = it.next();
            match c {
                Some(x) if d(x) => {
                    n += 1;
                    if n > 3 {
                        return false;
                    }
                }
                Some('.') | Some(')') => return sp(it.next()),
                _ => return false,
            }
        }
    }
    false
}
pub fn dotnum(t: &str) -> Option<i64> {
    let c = cs(t);
    fn tail(c: &[char], p: usize) -> bool {
        let try_at = |q: usize| -> bool {
            let w = ws_run(c, q);
            if w == q || w >= c.len() {
                return false;
            }
            !matches!(c[w], '\u{2013}' | '\u{2014}' | '-')
        };
        if p < c.len() && (c[p] == '.' || c[p] == ':') && try_at(p + 1) {
            return true;
        }
        try_at(p)
    }
    fn grp(c: &[char], p: usize, g: i64) -> Option<i64> {
        if p < c.len() && c[p] == '.' {
            let run = dig_run(c, p + 1) - (p + 1);
            let mut k = run.min(2);
            while k >= 1 {
                if let Some(r) = grp(c, p + 1 + k, g + 1) {
                    return Some(r);
                }
                k -= 1;
            }
        }
        if g >= 1 && tail(c, p) {
            return Some(g);
        }
        None
    }
    let run = dig_run(&c, 0);
    let mut k = run.min(2);
    while k >= 1 {
        if let Some(r) = grp(&c, k, 0) {
            return Some(r);
        }
        k -= 1;
    }
    None
}
pub fn dot_toc(t: &str) -> bool {
    let c = cs(t);
    let mut n = c.len();
    while n > 0 && is_space(c[n - 1]) {
        n -= 1;
    }
    let c = &c[..n];
    let mut e = c.len();
    let mut s = e;
    while s > 0 && d(c[s - 1]) {
        s -= 1;
    }
    let run = e - s;
    if (1..=3).contains(&run) && s > 0 && is_space(c[s - 1]) {
        return true;
    }
    if run >= 1 && run <= 3 && s > 0 && c[s - 1] == '/' {
        let e2 = s - 1;
        let mut s2 = e2;
        while s2 > 0 && d(c[s2 - 1]) {
            s2 -= 1;
        }
        let r2 = e2 - s2;
        if (1..=3).contains(&r2) && s2 > 0 && is_space(c[s2 - 1]) {
            return true;
        }
    }
    e = s;
    while e > 0 && is_space(c[e - 1]) {
        e -= 1;
    }
    let mut k = e;
    while k > 0 && (c[k - 1] == '.' || c[k - 1] == '\u{2026}') {
        k -= 1;
    }
    e - k >= 3
}
pub fn bullet_re(ln: &str) -> bool {
    let c = cs(ln);
    let i = ws_run(&c, 0);
    if i >= c.len() {
        return false;
    }
    let x = c[i];
    if x == 'o' {
        return i + 1 < c.len() && is_space(c[i + 1]);
    }
    bullet_set(x)
}
const BSET: &str = "•·∙◦‣⁃○●◎◇◆□■▪▫▶▷►▸➢➤⇒⇨➔➜➙➛➝➞✓✔※★☆❍❏❑▣◈◉ㅇ–—*+-";
fn bullet_set(x: char) -> bool {
    ('\u{e000}'..='\u{f8ff}').contains(&x) || ('\u{f0000}'..='\u{ffffd}').contains(&x) || BSET.contains(x)
}
pub const BULLET_CHARS: &str = "•·∙◦‣⁃○●◎◇◆□■▪▫▶▷►▸➢➤⇒⇨➔➜➙➛➝➞✓✔※★☆❍❏❑▣◈◉-–—*+ㅇ";
pub fn is_bullet_char(x: char) -> bool {
    BULLET_CHARS.contains(x)
}
pub fn strip_bullet(s: &str) -> &str {
    let mut it = s.chars();
    match it.next() {
        Some(c) if is_bullet_char(c) => lstrip_ws(it.as_str()),
        _ => s,
    }
}
pub fn lstrip_ws(s: &str) -> &str {
    s.trim_start_matches(is_space)
}
const KO_ENUM: &str = "가나다라마바사아자차카타파하";
pub fn enum_re(ln: &str) -> bool {
    let c = cs(ln);
    let p = ws_run(&c, 0);
    let ws_ok = |q: usize| q < c.len() && is_space(c[q]);
    let n = c.len();
    {
        let mut q = p;
        if q < n && c[q] == '(' {
            q += 1;
        }
        for k in 1..=2 {
            let e = q + k;
            if e <= n && (q..e).all(|i| d(c[i])) && e < n && c[e] == ')' && ws_ok(e + 1) {
                return true;
            }
        }
        if p < n && c[p] != '(' {
        }
    }
    for k in 1..=2 {
        let e = p + k;
        if e < n && (p..e).all(|i| d(c[i])) && c[e] == '.' {
            let a = e + 1;
            if a < n && d(c[a]) {
                continue;
            }
            let w = ws_run(&c, a);
            let mut bad = false;
            for k2 in 1..=2 {
                let e2 = w + k2;
                if e2 < n && (w..e2).all(|i| d(c[i])) && c[e2] == '.' {
                    bad = true;
                }
            }
            if !bad && ws_ok(a) {
                return true;
            }
        }
    }
    if p < n {
        let x = c[p];
        if circ1(x) && ws_ok(p + 1) {
            return true;
        }
        if KO_ENUM.contains(x) && p + 1 < n && c[p + 1] == '.' && ws_ok(p + 2) {
            return true;
        }
        let q = if x == '(' { p + 1 } else { p };
        if q < n && KO_ENUM.contains(c[q]) && q + 1 < n && c[q + 1] == ')' && ws_ok(q + 2) {
            return true;
        }
        if is_ascii_letter(x) && p + 1 < n && c[p + 1] == ')' && ws_ok(p + 2) {
            return true;
        }
        if x == '(' && p + 2 < n && is_ascii_letter(c[p + 1]) && c[p + 2] == ')' && ws_ok(p + 3) {
            return true;
        }
        let mut q = p;
        while q < n && matches!(c[q], 'i' | 'v' | 'x') {
            q += 1;
        }
        if q > p && q < n && c[q] == ')' && ws_ok(q + 1) {
            return true;
        }
        if x.is_ascii_lowercase() && p + 1 < n && c[p + 1] == '.' && ws_ok(p + 2) {
            return true;
        }
        for w in ["iii", "ii", "i", "iv", "viii", "vii", "vi", "v", "ix", "x"] {
            let wc: Vec<char> = w.chars().collect();
            let e = p + wc.len();
            if e < n && c[p..e] == wc[..] && c[e] == '.' && ws_ok(e + 1) {
                return true;
            }
        }
    }
    false
}
pub fn note_re(ln: &str) -> bool {
    let c = cs(ln);
    let n = c.len();
    let p = ws_run(&c, 0);
    let nonws_after = |q: usize| -> bool { ws_run(&c, q) < n };
    if p < n && c[p] == '*' {
        let mut k = 0;
        while p + k < n && c[p + k] == '*' {
            k += 1;
        }
        if k >= 2 {
            return true;
        }
        if nonws_after(p + 1) {
            return true;
        }
    }
    if p < n && c[p] == '\u{203b}' && nonws_after(p + 1) {
        return true;
    }
    if p < n && c[p] == '주' {
        let q = ws_run(&c, p + 1);
        let e = dig_run(&c, q);
        if e < n && c[e] == ')' && nonws_after(e + 1) {
            return true;
        }
    }
    false
}
pub fn label_line(ln: &str) -> bool {
    let c = cs(ln);
    let n = c.len();
    let p = ws_run(&c, 0);
    if p >= n || !matches!(c[p], '(' | '[' | '〈' | '<' | '【') {
        return false;
    }
    let ex = |x: char| matches!(x, '(' | ')' | '[' | ']' | '〈' | '〉' | '<' | '>' | '【' | '】');
    let mut q = p + 1;
    while q < n && !ex(c[q]) {
        q += 1;
    }
    let len = q - (p + 1);
    (1..=15).contains(&len) && q < n && matches!(c[q], ')' | ']' | '〉' | '>' | '】')
}
pub fn subhead_sent(s: &str) -> bool {
    let c = cs(s);
    let mut n = c.len();
    while n > 0 && is_space(c[n - 1]) {
        n -= 1;
    }
    if n == 0 {
        return false;
    }
    if c[n - 1] == '.' || c[n - 1] == '。' {
        return true;
    }
    let mut e = n;
    while e > 0 && matches!(c[e - 1], '"' | '”' | '’' | '\'' | ')') {
        e -= 1;
    }
    while e > 0 && is_space(c[e - 1]) {
        e -= 1;
    }
    if e == 0 || !matches!(c[e - 1], '.' | '。' | '!' | '?') {
        return false;
    }
    e -= 1;
    while e > 0 && is_space(c[e - 1]) {
        e -= 1;
    }
    let s2: String = c[..e].iter().collect();
    ["다", "니다", "세요", "해요", "어요", "아요", "에요", "예요", "습니까", "시오", "음", "함", "됨"].iter().any(|w| s2.ends_with(w))
}
pub fn esc_sharp(t: &str) -> bool {
    let c = cs(t);
    let w = ws_run(&c, 0);
    if w > 3 {
        return false;
    }
    let mut k = w;
    while k < c.len() && c[k] == '#' {
        k += 1;
    }
    let m = k - w;
    (1..=6).contains(&m) && (k >= c.len() || is_space(c[k]))
}
pub fn letter_item(t: &str) -> bool {
    let c = cs(t);
    let n = c.len();
    let mut p = ws_run(&c, 0);
    if p < n && c[p] == '(' {
        p += 1;
    }
    if p < n && is_ascii_letter(c[p]) && p + 2 < n + 0 && (c[p + 1] == '.' || c[p + 1] == ')') && is_space(c[p + 2]) {
        return true;
    }
    let mut q = p;
    while q < n && q - p < 4 && matches!(c[q], 'i' | 'v' | 'x' | 'I' | 'V' | 'X') {
        q += 1;
    }
    for e in (p + 1..=q).rev() {
        if e + 1 < n && (c[e] == '.' || c[e] == ')') && is_space(c[e + 1]) {
            return true;
        }
    }
    false
}
pub fn full_d13(s: &str) -> bool {
    let n = s.chars().count();
    (1..=3).contains(&n) && s.chars().all(d)
}
pub fn d13_ws_nonws(s: &str) -> bool {
    let c = cs(s);
    let e = dig_run(&c, 0);
    if !(1..=3).contains(&e) {
        return false;
    }
    let w = ws_run(&c, e);
    w > e && w < c.len()
}
pub fn onerow_lead(s: &str) -> bool {
    let c = cs(s);
    let n = c.len();
    if n == 0 {
        return false;
    }
    let wsend = |k: usize| k >= n || is_space(c[k]);
    if c[0] == '#' {
        let mut k = 0;
        while k < n && c[k] == '#' {
            k += 1;
        }
        if k <= 6 && wsend(k) {
            return true;
        }
    }
    if matches!(c[0], '-' | '*' | '+') && wsend(1) {
        return true;
    }
    let e = dig_run(&c, 0);
    if (1..=3).contains(&e) && e < n && (c[e] == '.' || c[e] == ')') && wsend(e + 1) {
        return true;
    }
    c[0] == '>' || c[0] == '|'
}
pub fn form_note(s: &str) -> bool {
    let c = cs(s);
    let n = c.len();
    let p = ws_run(&c, 0);
    if p < n && matches!(c[p], '\u{203b}' | '\u{ff0a}' | '*') && ws_run(&c, p + 1) < n {
        return true;
    }
    {
        let mut q = p;
        if q < n && c[q] == '(' {
            q = ws_run(&c, q + 1);
            if q < n && (c[q] == '앞' || c[q] == '뒤') {
                q = ws_run(&c, q + 1);
                if q < n && c[q] == '쪽' {
                    q = ws_run(&c, q + 1);
                    if q < n && c[q] == ')' && ws_run(&c, q + 1) >= n {
                        return true;
                    }
                }
            }
        }
    }
    for i in 0..n {
        if c[i] != '[' {
            continue;
        }
        let mut q = ws_run(&c, i + 1);
        if !(q + 1 < n && c[q] == '별' && c[q + 1] == '지') {
            continue;
        }
        q = ws_run(&c, q + 2);
        if q < n && c[q] == '제' {
            q += 1;
        }
        q = ws_run(&c, q);
        let e = dig_run(&c, q);
        if e == q {
            continue;
        }
        q = ws_run(&c, e);
        if !(q < n && c[q] == '호') {
            continue;
        }
        q += 1;
        let q2 = ws_run(&c, q);
        if q2 < n && c[q2] == '의' {
            let q3 = ws_run(&c, q2 + 1);
            let e3 = dig_run(&c, q3);
            if e3 == q3 {
                continue;
            }
            q = e3;
        }
        q = ws_run(&c, q);
        if !(q + 1 < n && c[q] == '서' && c[q + 1] == '식') {
            continue;
        }
        q = ws_run(&c, q + 2);
        if q < n && c[q] == ']' {
            return true;
        }
    }
    false
}
pub fn table_caption(s: &str) -> bool {
    let c = cs(s);
    let n = c.len();
    let words: [&str; 9] = ["table", "tab.", "tabel", "tabla", "tabela", "tabelle", "tableau", "\u{8868}", "\u{d45c}"];
    for w in words {
        let wc: Vec<char> = w.chars().collect();
        if c.len() < wc.len() {
            continue;
        }
        if !(0..wc.len()).all(|i| c[i].to_ascii_lowercase() == wc[i] || (c[i] == wc[i] && !wc[i].is_ascii())) {
            continue;
        }
        let q = ws_run(&c, wc.len());
        let mut e = q;
        while e < n && (d(c[e]) || matches!(c[e], 'I' | 'V' | 'X' | 'i' | 'v' | 'x')) {
            e += 1;
        }
        if e > q && (e >= n || !is_w(c[e])) {
            return true;
        }
    }
    false
}
pub fn pua_cell(tx: &str) -> bool {
    let c = cs(tx);
    if c.is_empty() || !('\u{f0000}'..='\u{ffffd}').contains(&c[0]) {
        return false;
    }
    ws_run(&c, 1) < c.len()
}
pub fn pua_cell_strip(tx: &str) -> &str {
    let mut it = tx.chars();
    match it.next() {
        Some(c) if ('\u{f0000}'..='\u{ffffd}').contains(&c) => lstrip_ws(it.as_str()),
        _ => tx,
    }
}
pub fn strip_pua_lead(s: &str) -> &str {
    let c = cs(s);
    let n = c.len();
    let mut m = 0;
    while m < n && ('\u{e000}'..='\u{f8ff}').contains(&c[m]) {
        m += 1;
    }
    if m == 0 {
        return s;
    }
    let w = ws_run(&c, m);
    let cut = if w < n { w } else if m >= 2 { m - 1 } else { return s };
    let byte: usize = c[..cut].iter().map(|x| x.len_utf8()).sum();
    &s[byte..]
}
pub fn obullet_strip(t: &str, nlow: bool) -> String {
    let c = cs(t);
    let n = c.len();
    if n == 0 || c[0] != 'o' {
        return t.to_string();
    }
    let w = ws_run(&c, 1);
    if w == 1 {
        return t.to_string();
    }
    let la = |ch: char| -> bool {
        let lo = ch.is_ascii_lowercase() || ('\u{e0}'..='\u{ff}').contains(&ch);
        let up = ch.is_ascii_uppercase() || ('\u{c0}'..='\u{de}').contains(&ch);
        lo || (!nlow && up)
    };
    let mut cut = w;
    if w < n && la(c[w]) {
        if w - 1 >= 2 {
            cut = w - 1;
        } else {
            return t.to_string();
        }
    }
    c[cut..].iter().collect()
}
pub fn strip_marker<'a>(t: &'a str, marker: &str) -> &'a str {
    match t.strip_prefix(marker) {
        Some(r) => lstrip_ws(r),
        None => t,
    }
}
pub fn sub_br(s: &str, repl: &str) -> String {
    let c = cs(s);
    let n = c.len();
    let mut out = String::with_capacity(s.len());
    let mut i = 0;
    let mut last = 0;
    while i < n {
        let w = ws_run(&c, i);
        if w + 4 <= n && c[w] == '<' && c[w + 1] == 'b' && c[w + 2] == 'r' && c[w + 3] == '>' {
            let e = ws_run(&c, w + 4);
            out.extend(c[last..i].iter());
            out.push_str(repl);
            i = e;
            last = e;
            continue;
        }
        i = if w > i { w } else { i + 1 };
    }
    out.extend(c[last..].iter());
    out
}
pub fn sub_ws1(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut inws = false;
    for ch in s.chars() {
        if is_space(ch) {
            if !inws {
                out.push(' ');
                inws = true;
            }
        } else {
            inws = false;
            out.push(ch);
        }
    }
    out
}
pub fn esc(t: &str) -> String {
    let mut o = String::with_capacity(t.len() + 8);
    for ch in t.chars() {
        match ch {
            '&' => o.push_str("&amp;"),
            '<' => o.push_str("&lt;"),
            '>' => o.push_str("&gt;"),
            c => o.push(c),
        }
    }
    o
}
pub fn bare_amp_sub(s: &str) -> String {
    let c = cs(s);
    let n = c.len();
    let mut out = String::with_capacity(s.len());
    let mut i = 0;
    let pat: Vec<char> = "&amp;".chars().collect();
    while i < n {
        if c[i] == '&' && i + 5 <= n && c[i..i + 5] == pat[..] {
            let mut q = i + 5;
            if q < n && c[q] == '#' {
                q += 1;
            }
            let mut e = q;
            while e < n && is_w(c[e]) {
                e += 1;
            }
            let ent = e > q && e < n && c[e] == ';';
            if ent {
                out.push_str("&amp;");
            } else {
                out.push('&');
            }
            i += 5;
        } else {
            out.push(c[i]);
            i += 1;
        }
    }
    out
}
pub fn mathtex_sub(s: &str) -> String {
    let c = cs(s);
    let n = c.len();
    let mut out = String::with_capacity(s.len());
    let mut i = 0;
    let mut last = 0;
    while i < n {
        if c[i] == '$' {
            let mut j = i + 1;
            let mut bs = false;
            while j < n && c[j] != '$' && c[j] != '\n' {
                if c[j] == '\\' {
                    bs = true;
                }
                j += 1;
            }
            if j < n && c[j] == '$' && bs {
                out.extend(c[last..i].iter());
                let g: String = c[i + 1..j].iter().collect();
                out.push('$');
                out.push_str(&g.replace("&amp;", "&"));
                out.push('$');
                i = j + 1;
                last = i;
                continue;
            }
        }
        i += 1;
    }
    out.extend(c[last..].iter());
    out
}
fn name_ch(x: char) -> bool {
    x.is_ascii_alphanumeric() || x == '-'
}
fn gt_at(c: &[char], i: usize) -> bool {
    i + 4 <= c.len() && c[i] == '&' && c[i + 1] == 'g' && c[i + 2] == 't' && c[i + 3] == ';'
}
fn tag_term(c: &[char], p: usize) -> bool {
    let w = ws_run(c, p);
    if gt_at(c, w) {
        return true;
    }
    w < c.len() && c[w] == '/' && gt_at(c, w + 1)
}
fn attr_tail(c: &[char], p: usize, depth: u32) -> bool {
    if tag_term(c, p) {
        return true;
    }
    if depth > 4000 {
        return false;
    }
    let n = c.len();
    let w = ws_run(c, p);
    if w == p || w >= n {
        return false;
    }
    if !(is_ascii_letter(c[w]) || c[w] == '_' || c[w] == ':') {
        return false;
    }
    let mut q = w + 1;
    while q < n && (is_w(c[q]) || matches!(c[q], '.' | ':' | '-')) {
        q += 1;
    }
    let a = ws_run(c, q);
    if a < n && c[a] == '=' {
        let v = ws_run(c, a + 1);
        if v < n {
            let ch = c[v];
            if ch == '\'' || ch == '"' {
                if let Some(k) = c[v + 1..].iter().position(|&x| x == ch) {
                    if attr_tail(c, v + 1 + k + 1, depth + 1) {
                        return true;
                    }
                }
            } else {
                let mut e = v;
                while e < n && !is_space(c[e]) && !matches!(c[e], '"' | '\'' | '=' | '<' | '>' | '`' | '&') {
                    e += 1;
                }
                if e > v && attr_tail(c, e, depth + 1) {
                    return true;
                }
            }
        }
    }
    attr_tail(c, q, depth + 1)
}
fn tag_look(c: &[char], p: usize) -> bool {
    let n = c.len();
    if p >= n {
        return false;
    }
    let x = c[p];
    if is_ascii_letter(x) {
        let mut q = p + 1;
        while q < n && name_ch(c[q]) {
            q += 1;
        }
        if attr_tail(c, q, 0) {
            return true;
        }
    }
    if x == '/' && p + 1 < n && is_ascii_letter(c[p + 1]) {
        let mut q = p + 2;
        while q < n && name_ch(c[q]) {
            q += 1;
        }
        let w = ws_run(c, q);
        if gt_at(c, w) {
            return true;
        }
    }
    if x == '!' && p + 2 < n && c[p + 1] == '-' && c[p + 2] == '-' {
        return true;
    }
    (x == '?' || x == '!') && p + 1 < n && is_ascii_letter(c[p + 1])
}
fn mail_at(c: &[char], p: usize) -> bool {
    let n = c.len();
    let ok = |x: char| !is_space(x) && !matches!(x, '&' | '<' | '>');
    let mut j = p;
    while j < n && ok(c[j]) {
        j += 1;
    }
    if j == p || j + 4 > n || c[j] != ' ' || c[j + 1] != 'a' || c[j + 2] != 't' || c[j + 3] != ' ' {
        return false;
    }
    let k = j + 4;
    let mut l = k;
    while l < n && ok(c[l]) {
        l += 1;
    }
    l > k && gt_at(c, l)
}
pub fn tagopen_sub(s: &str, noat: bool) -> String {
    let c = cs(s);
    let n = c.len();
    let mut out = String::with_capacity(s.len());
    let mut i = 0;
    while i < n {
        if c[i] == '&' && i + 4 <= n && c[i + 1] == 'l' && c[i + 2] == 't' && c[i + 3] == ';' {
            let p = i + 4;
            if !(noat && mail_at(&c, p)) && tag_look(&c, p) {
                out.push('\0');
                i = p;
                continue;
            }
        }
        out.push(c[i]);
        i += 1;
    }
    out
}
pub fn quote_sub(s: &str) -> String {
    let c = cs(s);
    let n = c.len();
    let mut out = String::with_capacity(s.len());
    let mut last = 0;
    let mut p = 0usize;
    loop {
        let q = ws_run(&c, p);
        let from;
        if q < n && c[q] == '>' {
            out.extend(c[last..q].iter());
            out.push_str("&gt;");
            last = q + 1;
            from = q + 1;
        } else {
            from = p + 1;
        }
        let mut k = from;
        while k <= n && c[k - 1] != '\n' {
            k += 1;
        }
        if k > n {
            break;
        }
        p = k;
    }
    out.extend(c[last..].iter());
    out
}
pub fn linkmerge(s: &str) -> String {
    let mut cur = s.to_string();
    loop {
        let next = linkmerge_once(&cur);
        if next == cur {
            return cur;
        }
        cur = next;
    }
}
fn linkmerge_once(s: &str) -> String {
    let c = cs(s);
    let n = c.len();
    let mut out = String::with_capacity(s.len());
    let mut i = 0;
    let mut last = 0;
    'outer: while i < n {
        if c[i] == '[' {
            let mut j = i + 1;
            while j < n && c[j] != '[' && c[j] != ']' {
                j += 1;
            }
            if j + 1 < n && c[j] == ']' && c[j + 1] == '(' {
                let g1: String = c[i + 1..j].iter().collect();
                let a = j + 2;
                let mut e = a;
                while e < n && !is_space(c[e]) {
                    e += 1;
                    if e < n && c[e] == ')' {
                        let g2 = &c[a..e];
                        let w = ws_run(&c, e + 1);
                        if w < n && c[w] == '[' {
                            let mut k = w + 1;
                            while k < n && c[k] != '[' && c[k] != ']' {
                                k += 1;
                            }
                            if k + 1 < n && c[k] == ']' && c[k + 1] == '(' {
                                let p2 = k + 2;
                                if p2 + g2.len() < n && c[p2..p2 + g2.len()] == *g2 && c[p2 + g2.len()] == ')' {
                                    let g3: String = c[e + 1..w].iter().collect();
                                    let g4: String = c[w + 1..k].iter().collect();
                                    out.extend(c[last..i].iter());
                                    out.push('[');
                                    out.push_str(&g1);
                                    out.push_str(&g3);
                                    out.push_str(&g4);
                                    out.push_str("](");
                                    out.extend(g2.iter());
                                    out.push(')');
                                    i = p2 + g2.len() + 1;
                                    last = i;
                                    continue 'outer;
                                }
                            }
                        }
                    }
                }
            }
        }
        i += 1;
    }
    out.extend(c[last..].iter());
    out
}
pub fn linkword(t: &str) -> bool {
    for w in ["링크", "주소", "사이트", "홈페이지", "웹"] {
        if t.contains(w) {
            return true;
        }
    }
    let c: Vec<char> = t.chars().collect();
    let n = c.len();
    let lw: Vec<char> = c.iter().map(|x| x.to_ascii_lowercase()).collect();
    let words = ["url", "link", "links", "website", "site", "address", "http", "https"];
    for i in 0..n {
        if i > 0 && is_w(c[i - 1]) {
            continue;
        }
        for w in words {
            let wc: Vec<char> = w.chars().collect();
            let e = i + wc.len();
            if e <= n && lw[i..e] == wc[..] && (e >= n || !is_w(c[e])) {
                return true;
            }
        }
    }
    false
}
pub fn urlish(t: &str) -> bool {
    let c = cs(t);
    let n = c.len();
    let lw: Vec<char> = c.iter().map(|x| x.to_ascii_lowercase()).collect();
    let nows = |a: usize| c[a..].iter().all(|&x| !is_space(x));
    let starts = |w: &str| -> bool {
        let wc: Vec<char> = w.chars().collect();
        n >= wc.len() && lw[..wc.len()] == wc[..]
    };
    for sch in ["https:", "http:", "ftp:", "mailto:"] {
        if starts(sch) && nows(sch.len()) {
            return true;
        }
    }
    if starts("www.") && n > 4 && nows(4) {
        return true;
    }
    if nows(0) {
        if let Some(i) = (1..n).find(|&i| c[i] == '@') {
            if (i + 2..n.saturating_sub(1)).any(|j| c[j] == '.') && n >= 2 {
                if i + 2 <= n.saturating_sub(2) {
                    return true;
                }
            }
        }
    }
    let wd = |x: char| is_w(x) || x == '-';
    let mut i = 0;
    while i < n && wd(c[i]) {
        i += 1;
    }
    if i == 0 {
        return false;
    }
    let mut g = 0;
    while i < n && c[i] == '.' {
        let mut e = i + 1;
        while e < n && wd(c[e]) {
            e += 1;
        }
        if e == i + 1 {
            break;
        }
        i = e;
        g += 1;
    }
    if g == 0 {
        return false;
    }
    if i >= n {
        return true;
    }
    matches!(c[i], '/' | '?' | '#') && nows(i + 1)
}

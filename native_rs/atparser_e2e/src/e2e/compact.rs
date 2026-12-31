// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use crate::rxe::{is_digit_re, is_word};
use crate::util::is_space;

const CAPTION_LIMIT: usize = 600;
const INLINE: &str = " br sup sub b i u s em strong code a span img figure del ins mark small ";

type Span = (usize, usize);

fn inside(spans: &[Span], pos: usize) -> bool {
    let k = spans.partition_point(|x| x.0 <= pos);
    k > 0 && pos < spans[k - 1].1
}
fn boundary(t: &str, at: usize) -> bool {
    !t[at..].chars().next().is_some_and(is_word)
}
fn code_spans(t: &str) -> Vec<Span> {
    let b = t.as_bytes();
    let n = b.len();
    let run = |i: usize| b[i..].iter().take_while(|&&c| c == b'`').count();
    let mut out = vec![];
    let mut i = 0;
    while let Some(p) = memchr::memchr(b'`', &b[i..]) {
        let p = i + p;
        let len = run(p);
        i = p + len;
        if p > 0 && b[p - 1] == b'\\' {
            continue;
        }
        let mut j = p + len;
        while j < n {
            if b[j] == b'`' {
                let m = run(j);
                if m == len {
                    out.push((p, j + m));
                    i = j + m;
                    break;
                }
                j += m;
            } else if b[j] == b'\n' && t[j + 1..].chars().take_while(|&c| is_space(c)).any(|c| c == '\n') {
                break;
            } else {
                j += 1;
            }
        }
    }
    out
}
fn spans(t: &str, name: &str, code: &[&[Span]]) -> Vec<Span> {
    let (mut out, mut depth, mut start) = (vec![], 0usize, 0);
    for p in memchr::memchr_iter(b'<', t.as_bytes()) {
        let r = &t[p + 1..];
        let close = r.starts_with('/');
        let r = if close { &r[1..] } else { r };
        if !r.starts_with(name) {
            continue;
        }
        let end = p + 1 + close as usize + name.len();
        let end = if close {
            if !r[name.len()..].starts_with('>') {
                continue;
            }
            end + 1
        } else {
            if !boundary(t, end) {
                continue;
            }
            end
        };
        if code.iter().any(|c| !c.is_empty() && inside(c, p)) {
            continue;
        }
        if !close {
            if depth == 0 {
                start = p;
            }
            depth += 1;
        } else if depth > 0 {
            depth -= 1;
            if depth == 0 {
                out.push((start, end));
            }
        }
    }
    out
}
fn fences(t: &str) -> Vec<Span> {
    if !t.contains("```") && !t.contains("~~~") {
        return vec![];
    }
    let mut out = vec![];
    let mut op: Option<(usize, &str)> = None;
    let mut at = 0;
    for line in t.split('\n') {
        let line_start = at;
        at += line.len() + 1;
        let lead = line.len() - line.trim_start_matches(' ').len();
        if lead > 3 {
            continue;
        }
        let mut r = &line[lead..];
        while let Some(x) = r.strip_prefix('>') {
            r = x.strip_prefix(' ').unwrap_or(x);
        }
        let Some(c) = r.chars().next().filter(|&c| c == '`' || c == '~') else { continue };
        let k = r.len() - r.trim_start_matches(c).len();
        if k < 3 {
            continue;
        }
        let (mark, rest) = r.split_at(k);
        let end = line_start + line.len();
        match op {
            None => {
                if c == '`' && rest.contains('`') {
                    continue;
                }
                op = Some((line_start, mark));
            }
            Some((from, m)) => {
                if mark.starts_with(m) && rest.chars().all(is_space) {
                    out.push((from, end));
                    op = None;
                }
            }
        }
    }
    if let Some((from, _)) = op {
        out.push((from, t.len()));
    }
    out
}
fn struct_tag(t: &str, p: usize) -> Option<usize> {
    let r = t[p..].strip_prefix('<')?;
    let r = r.strip_prefix('/').unwrap_or(r);
    let name = ["table", "thead", "tbody", "tfoot", "tr", "td", "th", "caption"].into_iter().find(|n| r.starts_with(n) && boundary(r, n.len()))?;
    let from = t.len() - r.len() + name.len();
    let q = t[from..].find(['<', '>'])?;
    (t.as_bytes()[from + q] == b'>').then_some(from + q + 1)
}
fn tight(t: &str) -> String {
    let mut s = String::with_capacity(t.len());
    let mut done = 0;
    let mut i = 0;
    while let Some(p) = t[i..].find('<') {
        let p = i + p;
        i = p + 1;
        if let Some(e) = struct_tag(t, p) {
            let rest = t[e..].trim_start_matches(is_space);
            let q = t.len() - rest.len();
            if q > e && struct_tag(t, q).is_some() {
                s.push_str(&t[done..e]);
                done = q;
            }
            i = e;
        }
    }
    s.push_str(&t[done..]);
    let mut out = String::with_capacity(s.len() + 64);
    let (mut pos, mut depth, mut i) = (0, 0i64, 0);
    while let Some(p) = s[i..].find('<') {
        let p = i + p;
        i = p + 1;
        let Some(e) = struct_tag(&s, p) else { continue };
        i = e;
        let g = &s[p..e];
        if g.starts_with("<table") {
            depth += 1;
        } else if depth == 1 && (g.starts_with("<tr") || g.starts_with("</table")) {
            out.push_str(&s[pos..p]);
            out.push('\n');
            pos = p;
        }
        if g.starts_with("</table") {
            depth -= 1;
        }
    }
    out.push_str(&s[pos..]);
    out
}
fn cell_at(t: &str, p: usize) -> Option<(bool, usize, usize, usize)> {
    let r = t[p..].trim_start_matches(is_space);
    let (th, close) = if r.starts_with("<td>") {
        (false, "</td>")
    } else if r.starts_with("<th>") {
        (true, "</th>")
    } else {
        return None;
    };
    let from = t.len() - r.len() + 4;
    let to = from + t[from..].find(close)?;
    let after = t[to + 5..].trim_start_matches(is_space);
    Some((th, from, to, t.len() - after.len()))
}
fn count_cells(t: &str, from: usize, to: usize) -> usize {
    let t = &t[..to];
    let (mut n, mut i) = (0, from);
    while i < t.len() {
        let Some(p) = t[i..].find("<t") else { break };
        let p = i + p;
        match cell_at(t, p) {
            Some((_, _, _, e)) => {
                n += 1;
                i = e;
            }
            None => i = p + 1,
        }
    }
    n
}
fn capt(t: &str, at: usize) -> Option<(usize, usize, usize)> {
    let r = t[at..].trim_start_matches(is_space).strip_prefix("<caption>")?;
    let from = t.len() - r.len();
    let to = from + r.find("</caption>")?;
    Some((from, to, to + 10))
}
fn cut(t: &str, tables: &[Span]) -> Option<Vec<usize>> {
    let mut out = vec![];
    for w in tables.windows(2) {
        let ((a, b), (c, _)) = (w[0], w[1]);
        if t[b..c].chars().count() >= 60 {
            continue;
        }
        let Some(r) = t[b..c].trim_matches(is_space).strip_prefix("<!-- page ").and_then(|r| r.strip_suffix(" -->")) else { continue };
        if r.is_empty() || !r.chars().all(is_digit_re) {
            continue;
        }
        let count = |from: usize| -> Option<usize> {
            let x = from + t[from..].find("<tr>")?;
            let end = x + t[x..].find("</tr>")?;
            Some(count_cells(t, x + 4, end))
        };
        let (n, k) = (count(a)?, count(c)?);
        if !t.is_char_boundary(c + 7) {
            return None;
        }
        if n == k && capt(t, c + 7).is_none() {
            out.push(a);
            out.push(c);
        }
    }
    Some(out)
}
fn inline_only(c: &str) -> bool {
    let b = c.as_bytes();
    for p in memchr::memchr_iter(b'<', b) {
        if c[p + 1..].starts_with("!--") {
            return false;
        }
        let q = p + 1 + (b.get(p + 1) == Some(&b'/')) as usize;
        if !b.get(q).is_some_and(u8::is_ascii_alphabetic) {
            continue;
        }
        let n = b[q..].iter().take_while(|&&x| x.is_ascii_alphanumeric() || x == b'-').count();
        let name = c[q..q + n].to_ascii_lowercase();
        if !INLINE.contains(&format!(" {} ", name)) {
            return false;
        }
    }
    true
}
fn plain(c: &str) -> String {
    if !c.contains('&') {
        return c.to_string();
    }
    let c = c.replace("&gt;", ">");
    let mut out = String::with_capacity(c.len());
    let mut done = 0;
    for (p, _) in c.match_indices("&amp;") {
        let r = &c.as_bytes()[p + 5..];
        let mut entity = false;
        if r.first().is_some_and(|&x| x.is_ascii_alphabetic() || x == b'#') {
            let n = r[1..].iter().take_while(|x| x.is_ascii_alphanumeric()).count();
            entity = r.get(1 + n) == Some(&b';');
        }
        if !entity {
            out.push_str(&c[done..p + 1]);
            done = p + 5;
        }
    }
    out.push_str(&c[done..]);
    out
}
fn marker(c: &str) -> bool {
    let sp = |r: &str| r.chars().next().is_none_or(is_space);
    let h = c.len() - c.trim_start_matches('#').len();
    if (1..=6).contains(&h) && sp(&c[h..]) {
        return true;
    }
    if c.starts_with(['-', '*', '+']) && sp(&c[1..]) {
        return true;
    }
    let d: usize = c.chars().take_while(|&x| is_digit_re(x)).count();
    if (1..=9).contains(&d) {
        let r = &c[c.char_indices().nth(d).map_or(c.len(), |x| x.0)..];
        if r.starts_with(['.', ')']) && sp(&r[1..]) {
            return true;
        }
    }
    if c.starts_with(['>', '|', '<']) || c.starts_with("```") || c.starts_with("~~~") {
        return true;
    }
    let (mut r, mut n) = (c, 0);
    while r.starts_with(['-', '*', '_', '=']) {
        r = &r[1..];
        r = r.strip_prefix(' ').unwrap_or(r);
        n += 1;
    }
    n >= 3 && (r.is_empty() || r == "\n")
}
fn words(x: &str) -> String {
    x.split(is_space).filter(|w| !w.is_empty()).collect::<Vec<_>>().join(" ")
}
fn caption(t: &str) -> (String, String) {
    let none = || (String::new(), t.to_string());
    let Some((from, to, end)) = (if t.starts_with("<table>") { capt(t, 7) } else { None }) else { return none() };
    let m = &t[from..to];
    if !inline_only(m) {
        return none();
    }
    let cap = m.split("<br>").filter(|x| !x.chars().all(is_space)).map(|x| plain(&words(x))).collect::<Vec<_>>().join("\n\n");
    if !cap.is_empty() && marker(&cap) {
        return none();
    }
    (if cap.is_empty() { cap } else { cap + "\n\n" }, format!("<table>{}", &t[end..]))
}
fn oneline(t: &str) -> String {
    match capt(t, 7) {
        Some((from, to, _)) if t[from..to].contains("<br>") => format!("{}{}{}", &t[..from], words(&t[from..to].replace("<br>", " ")), &t[to..]),
        _ => t.to_string(),
    }
}
fn rows(t: &str) -> Option<Vec<Vec<(bool, String)>>> {
    if !t.starts_with("<table>") || t[7..].contains("<table") {
        return None;
    }
    let body = &t[7..t.len() - 8];
    let mut owned = None;
    if body.contains("<thead") || body.contains("<tbody") {
        let head = body.find("</thead>").map_or(0, |i| i + 1);
        if body[..head].matches("<tr").count() > 1 {
            return None;
        }
        let mut s = body.to_string();
        let mut out = String::with_capacity(s.len());
        let mut i = 0;
        while i < s.len() {
            if let Some(k) = ["<thead>", "</thead>", "<tbody>", "</tbody>"].iter().find(|k| s[i..].starts_with(*k)) {
                i += k.len();
                continue;
            }
            let c = s[i..].chars().next().unwrap_or(' ');
            out.push(c);
            i += c.len_utf8();
        }
        s = out;
        owned = Some(s);
    }
    let body_ref: &str = owned.as_deref().unwrap_or(body);
    let mut parts: Vec<&str> = body_ref.split("</tr>").collect();
    if !parts.pop()?.chars().all(is_space) || parts.is_empty() {
        return None;
    }
    let mut out = vec![];
    for r in parts {
        let r = r.trim_matches(is_space);
        if !r.starts_with("<tr>") {
            return None;
        }
        let (mut p, mut cells) = (4, vec![]);
        while p < r.len() {
            let (th, a, b, e) = cell_at(r, p)?;
            cells.push((th, r[a..b].to_string()));
            p = e;
        }
        if cells.is_empty() {
            return None;
        }
        out.push(cells);
    }
    Some(out)
}
fn figure_at(s: &str, p: usize) -> Option<(usize, String)> {
    let mut r = s[p..].strip_prefix("<figure data-kind=\"image\"")?;
    let mut bx = "";
    if let Some(x) = r.strip_prefix(" data-bbox=\"") {
        let n = x.find(|c: char| !(is_digit_re(c) || matches!(c, '.' | ',' | '-')))?;
        if n > 0 && x[n..].starts_with('"') {
            bx = &x[..n];
            r = &x[n + 1..];
        }
    }
    let mut src = "";
    if let Some(x) = r.strip_prefix(" data-src=\"") {
        let n = x.find(|c: char| matches!(c, '"' | '<' | '>' | '\\') || (is_space(c) && c != ' '))?;
        let v = &x[..n];
        if x[n..].starts_with('"') && !v.is_empty() && !v.starts_with(' ') && !v.ends_with(' ') && !v.contains("  ") {
            src = v;
            r = &x[n + 1..];
        }
    }
    let r = r.strip_prefix('>')?;
    let n = r.find(['<', '\n', '[', ']', '\\', '`'])?;
    let after = r[n..].strip_prefix("</figure>")?;
    let end = s.len() - after.len();
    let alt = words(&r[..n]);
    let odd = src.contains([' ', '(', ')']) && ["%20", "%28", "%29"].iter().any(|k| src.contains(k));
    if (bx.is_empty() && src.is_empty()) || odd {
        return Some((end, s[p..end].to_string()));
    }
    let src = src.replace(' ', "%20").replace('(', "%28").replace(')', "%29");
    let title = if bx.is_empty() { String::new() } else { format!(" \"{}\"", bx) };
    Some((end, format!("![{}]({}{})", alt, if src.is_empty() { "bbox" } else { &src }, title)))
}
fn figures_sub(s: &str, keep: &mut dyn FnMut(usize) -> bool) -> String {
    let mut out = String::with_capacity(s.len());
    let (mut done, mut i) = (0, 0);
    while let Some(p) = s[i..].find("<figure data-kind=\"image\"") {
        let p = i + p;
        i = p + 1;
        if let Some((end, new)) = figure_at(s, p) {
            out.push_str(&s[done..p]);
            if keep(p) {
                out.push_str(&s[p..end]);
            } else {
                out.push_str(&new);
            }
            done = end;
            i = end;
        }
    }
    out.push_str(&s[done..]);
    out
}
fn images(s: &str, fences: &[Span], off: usize) -> Option<String> {
    if !s.contains("<figure data-kind=\"image\"") {
        return Some(s.to_string());
    }
    let code = if s.contains('`') { code_spans(s) } else { vec![] };
    let mut odd = false;
    let out = figures_sub(s, &mut |a| {
        if inside(fences, off + a) || inside(&code, a) {
            return true;
        }
        let mut k = s[..a].rfind("\n\n").unwrap_or(0);
        while matches!(s.as_bytes().get(k), Some(b' ' | b'\n')) {
            k += 1;
        }
        if k >= s.len() {
            odd = true;
            return true;
        }
        let r = &s.as_bytes()[k..];
        let html = r[0] == b'<' && r.get(1 + (r.get(1) == Some(&b'/')) as usize).is_some_and(u8::is_ascii_alphabetic);
        html && figure_at(s, k).is_none()
    });
    (!odd).then_some(out)
}
fn math_bar(c: &str) -> bool {
    let p: Vec<&str> = c.split('$').collect();
    p.len() > 2 && p[1..p.len() - 1].iter().any(|x| x.contains('|'))
}
fn cell(c: &str, pictures: bool) -> Option<String> {
    let mut c = c.to_string();
    if c.contains('<') {
        if !inline_only(&c) {
            return None;
        }
        if pictures && c.contains("<figure") {
            c = figures_sub(&c, &mut |_| false);
        }
    }
    let mut c = plain(&c.replace('\n', " ")).trim_matches([' ', '\t']).to_string();
    if c.contains('`') && c.contains('&') {
        let mut out = String::with_capacity(c.len());
        let mut done = 0;
        for (a, b) in code_spans(&c) {
            out.push_str(&c[done..a]);
            let mut r = &c[a..b];
            while let Some(p) = r.find('&') {
                out.push_str(&r[..p]);
                r = &r[p..];
                let (ch, n) = if r.starts_with("&lt;") {
                    ('<', 4)
                } else if r.starts_with("&gt;") {
                    ('>', 4)
                } else if r.starts_with("&amp;") {
                    ('&', 5)
                } else {
                    ('&', 1)
                };
                out.push(ch);
                r = &r[n..];
            }
            out.push_str(r);
            done = b;
        }
        out.push_str(&c[done..]);
        c = out;
    }
    if c.contains('|') {
        if c.contains("\\|") || (c.contains('$') && math_bar(&c)) {
            return None;
        }
        c = c.replace('|', "\\|");
    }
    Some(c)
}
fn pipe(t: &str, pictures: bool) -> Option<String> {
    let rows = rows(t)?;
    let blank = |c: &str| c.chars().all(is_space);
    let marked: Vec<bool> = rows.iter().map(|r| r.iter().any(|x| x.0)).collect();
    let says = |r: &[(bool, String)], i: usize| r.iter().map(|(h, c)| (marked[i] && *h) || blank(c)).collect::<Vec<bool>>();
    let labels: Vec<usize> = if !marked[1..].iter().any(|&m| m) {
        if marked[0] && !says(&rows[0], 0).iter().all(|&x| x) {
            return None;
        }
        vec![]
    } else {
        let marks: Vec<Vec<bool>> = rows.iter().enumerate().map(|(i, r)| says(r, i)).collect();
        if marks.iter().all(|r| r.iter().all(|&x| x)) {
            vec![]
        } else {
            if !marks[0].iter().all(|&x| x) {
                return None;
            }
            let mut cols: Vec<usize> = vec![];
            for (i, r) in rows.iter().enumerate().skip(1) {
                if marked[i] {
                    cols.extend(r.iter().enumerate().filter(|(_, x)| x.0).map(|(j, _)| j));
                }
            }
            if !marks[1..].iter().all(|r| cols.iter().all(|&j| j >= r.len() || r[j])) {
                return None;
            }
            cols
        }
    };
    let w = rows.iter().map(|r| r.len()).max()?;
    let mut lines = Vec::with_capacity(rows.len() + 1);
    for row in &rows {
        let x = row.iter().map(|c| c.1.as_str()).collect::<Vec<_>>().join("\0");
        let r: Vec<String> = if x.contains(['<', '|', '&', '\n']) {
            row.iter().map(|c| cell(&c.1, pictures)).collect::<Option<Vec<_>>>()?
        } else if x.contains(" \0") || x.contains("\0 ") || x.is_empty() || x.starts_with([' ', '\t']) || x.ends_with([' ', '\t']) || x.contains('\t') {
            row.iter().map(|c| c.1.trim_matches([' ', '\t']).to_string()).collect()
        } else {
            row.iter().map(|c| c.1.clone()).collect()
        };
        if x.contains("--") {
            let dash = |c: &str| {
                let c = c.strip_prefix(':').unwrap_or(c);
                let c = c.strip_suffix(':').unwrap_or(c);
                c.len() >= 2 && c.bytes().all(|b| b == b'-')
            };
            if r.iter().all(|c| dash(c)) {
                return None;
            }
        }
        if r.len() == w && !r.iter().any(String::is_empty) {
            lines.push(format!("| {} |", r.join(" | ")));
        } else {
            let mut s = String::from("|");
            for c in &r {
                if c.is_empty() {
                    s.push_str(" |");
                } else {
                    s.push(' ');
                    s.push_str(c);
                    s.push_str(" |");
                }
            }
            if lines.is_empty() {
                for _ in r.len()..w {
                    s.push_str(" |");
                }
            }
            lines.push(s);
        }
    }
    let mut delim = String::from("|");
    for j in 0..w {
        delim.push_str(if labels.contains(&j) { ":--|" } else { "---|" });
    }
    lines.insert(1, delim);
    Some(lines.join("\n"))
}
fn back(t: &str, a: usize, n: usize) -> usize {
    t[..a].char_indices().rev().nth(n - 1).map_or(0, |x| x.0)
}
fn after_chart(t: &str, a: usize) -> bool {
    if !t[back(t, a, 40)..a].trim_end_matches(is_space).ends_with("</figure>") {
        return false;
    }
    let w = t[back(t, a, 4000)..a].trim_end_matches(is_space);
    let Some(body) = w.strip_suffix("</figure>") else { return false };
    let mut end = body.len();
    while let Some(p) = body[..end].rfind('<') {
        end = p;
        let r = &body[p + 1..];
        let close = r.starts_with('/');
        let r = if close { &r[1..] } else { r };
        if !r.starts_with("figure") || !boundary(w, w.len() - (w.len() - p - 1 - close as usize) + 6) {
            continue;
        }
        if close {
            return false;
        }
        let attrs = &r[6..];
        let Some(q) = attrs.find(['<', '>']) else { return false };
        if attrs.as_bytes()[q] != b'>' {
            return false;
        }
        let attrs = &attrs[..q];
        return attrs.match_indices("data-kind=\"chart\"").any(|(i, _)| !attrs[..i].chars().next_back().is_some_and(is_word));
    }
    false
}

pub fn compact(text: &str, pictures: bool) -> Option<String> {
    if !text.contains("<table") && !text.contains("<figure") {
        return Some(text.to_string());
    }
    let fences = fences(text);
    let code = if text.contains('`') { code_spans(text) } else { vec![] };
    let tables = if text.contains("<table") { spans(text, "table", &[&fences, &code]) } else { vec![] };
    let figures: Vec<Span> = if tables.is_empty() { vec![] } else { spans(text, "figure", &[&fences, &code]).into_iter().filter(|s| text[s.0..s.1].contains("<table")).collect() };
    let cut = cut(text, &tables)?;
    let mut out = String::with_capacity(text.len());
    let (mut pos, mut shut) = (0usize, -1isize);
    for &(a, b) in &tables {
        let line = text[..a].rfind('\n').map_or(0, |i| i + 1);
        let pre = &text[line..a];
        let end = text[b..].find('\n').map_or(text.len(), |i| b + i);
        let lead = pre.len() - pre.trim_start_matches(' ').len();
        let mut q = &pre[lead.min(3)..];
        while let Some(x) = q.strip_prefix('>') {
            q = x.strip_prefix(' ').unwrap_or(x);
        }
        if !q.is_empty() || !text[b..end].chars().all(is_space) || inside(&figures, a) {
            continue;
        }
        if a < pos {
            return None;
        }
        let mut raw = text[a..b].to_string();
        if !pre.is_empty() && raw.contains('\n') {
            let mut ls = raw.split('\n');
            let first = ls.next().unwrap_or("").to_string();
            let mut joined = first;
            let mut same = true;
            for x in ls {
                match x.strip_prefix(pre) {
                    Some(r) => {
                        joined.push('\n');
                        joined.push_str(r);
                    }
                    None => same = false,
                }
            }
            if !same {
                continue;
            }
            raw = joined;
        }
        let mut cap = String::new();
        let mut new: Option<String> = None;
        if !after_chart(text, a) {
            let full = raw;
            let (c, r) = caption(&full);
            cap = c;
            raw = r;
            new = if cut.contains(&a) { None } else { pipe(&raw, pictures) };
            if !cap.is_empty() && new.as_ref().is_none_or(|n| n.chars().count() > CAPTION_LIMIT) {
                cap = String::new();
                new = None;
                raw = oneline(&full);
            }
        }
        if pictures {
            out.push_str(&images(&text[pos..line], &fences, pos)?);
        } else {
            out.push_str(&text[pos..line]);
        }
        let block = !cap.is_empty() || new.is_some();
        let new = cap + &new.unwrap_or_else(|| tight(&raw));
        let mut below = "";
        if block {
            let above = if line > 0 { &text[text[..line - 1].rfind('\n').map_or(0, |i| i + 1)..line - 1] } else { "" };
            if !above.trim_matches([' ', '>']).is_empty() && shut != line as isize - 1 {
                if above.trim_start_matches(is_space).starts_with('>') {
                    out.push_str(pre.trim_end_matches(is_space));
                }
                out.push('\n');
            }
            shut = -1;
            if end + 1 <= text.len() {
                let nxt = text[end + 1..].find('\n').map_or(text.len(), |i| end + 1 + i);
                below = &text[end + 1..nxt];
            }
            if !below.trim_matches([' ', '>']).is_empty() {
                shut = end as isize;
            }
        }
        out.push_str(pre);
        out.push_str(&new.replace('\n', &format!("\n{}", pre)));
        if shut == end as isize {
            out.push('\n');
            if below.trim_start_matches(is_space).starts_with('>') {
                out.push_str(pre.trim_end_matches(is_space));
            }
        }
        pos = end;
    }
    if pictures {
        out.push_str(&images(&text[pos..], &fences, pos)?);
    } else {
        out.push_str(&text[pos..]);
    }
    Some(out)
}

#[pyo3::pyfunction]
pub fn e2e_compact(text: &str, pictures: bool) -> Option<String> {
    compact(text, pictures)
}

/// compactmd._SPANCELL at `p`: (attributes, text, end)
fn span_cell(t: &str, p: usize) -> Option<(&str, &str, usize)> {
    let tag = t.get(p + 1..p + 3)?;
    if tag != "td" && tag != "th" {
        return None;
    }
    let b = t.as_bytes();
    let mut i = p + 3;
    loop {
        let mut j = i;
        if b.get(j) != Some(&b' ') {
            break;
        }
        j += 1;
        let name = j;
        while b.get(j).is_some_and(u8::is_ascii_lowercase) {
            j += 1;
        }
        if j == name || !t[j..].starts_with("=\"") {
            break;
        }
        j += 2;
        let digits = j;
        while b.get(j).is_some_and(u8::is_ascii_digit) {
            j += 1;
        }
        if j == digits || b.get(j) != Some(&b'"') {
            break;
        }
        i = j + 1;
    }
    if b.get(i) != Some(&b'>') {
        return None;
    }
    let close = format!("</{}>", tag);
    let e = i + 1 + t[i + 1..].find(&close)?;
    Some((&t[p + 3..i], &t[i + 1..e], e + close.len()))
}

fn span_of(attrs: &str, name: &str) -> usize {
    let key = format!(" {}=\"", name);
    let Some(i) = attrs.find(&key) else { return 1 };
    let mut n = 0usize;
    for c in attrs[i + key.len()..].bytes().take_while(u8::is_ascii_digit) {
        n = (n * 10 + (c - b'0') as usize).min(1_000_000);
    }
    n
}

fn note_words(x: &str) -> String {
    let b = x.as_bytes();
    let (mut s, mut last, mut i) = (String::with_capacity(x.len()), 0, 0);
    while i < b.len() {
        let end = if b[i] == b'<' {
            x[i + 1..].find(['<', '>']).filter(|&k| b[i + 1 + k] == b'>').map(|k| i + k + 2)
        } else if b[i] == b'-' && b.get(i + 1) == Some(&b'-') {
            Some(i + 2)
        } else {
            None
        };
        match end {
            Some(e) => {
                s.push_str(&x[last..i]);
                s.push(' ');
                last = e;
                i = e;
            }
            None => i += 1,
        }
    }
    s.push_str(&x[last..]);
    s.split(is_space).filter(|w| !w.is_empty()).collect::<Vec<_>>().join(" ")
}

/// compactmd._notes: (offset of a covered row's content, comment) for one table
fn notes(t: &str) -> Vec<(usize, String)> {
    if !t.contains("rowspan=") || !t.starts_with("<table>") || t[7..].contains("<table") {
        return vec![];
    }
    let mut rows: Vec<(usize, &str)> = vec![];
    let mut at = 0;
    while let Some(i) = t[at..].find("<tr>") {
        let s = at + i + 4;
        let Some(e) = t[s..].find("</tr>") else { break };
        rows.push((s, &t[s..s + e]));
        at = s + e + 5;
    }
    let cells: Vec<Vec<(&str, &str)>> = rows
        .iter()
        .map(|&(_, r)| {
            let (mut out, mut at) = (vec![], 0);
            while let Some(i) = r[at..].find('<') {
                match span_cell(r, at + i) {
                    Some((a, x, e)) => {
                        out.push((a, x));
                        at = e;
                    }
                    None => at += i + 1,
                }
            }
            out
        })
        .collect();
    let found: usize = cells.iter().map(Vec::len).sum();
    let count = |x: &str| t.matches(x).count();
    if rows.len() != count("<tr") || found + count("<thead") != count("<td") + count("<th") {
        return vec![];
    }
    let mut out = vec![];
    let mut open: std::collections::BTreeMap<usize, (usize, &str, usize)> = Default::default();
    for (&(start, row), new) in rows.iter().zip(&cells) {
        let (mut c, mut k) = (0usize, 0);
        let mut covered: Vec<&str> = vec![];
        loop {
            if let Some((left, tx, wide)) = open.remove(&c) {
                covered.push(tx);
                if left > 1 {
                    open.insert(c, (left - 1, tx, wide));
                }
                c += wide;
            } else if k < new.len() {
                let (attrs, tx) = new[k];
                k += 1;
                let (down, wide) = (span_of(attrs, "rowspan"), span_of(attrs, "colspan"));
                if down > 1 {
                    open.insert(c, (down - 1, tx, wide));
                }
                c += wide;
            } else {
                match open.range(c + 1..).next() {
                    Some((&x, _)) => c = x,
                    None => break,
                }
            }
        }
        let mut words: Vec<String> = vec![];
        for x in covered {
            let w = note_words(x);
            if !w.is_empty() && w.chars().count() <= 200 && !words.contains(&w) {
                words.push(w);
            }
        }
        if !words.is_empty() && !row.starts_with("<!--") {
            out.push((start, format!("<!-- {} -->", words.join(" "))));
        }
    }
    out
}

#[pyo3::pyfunction]
pub fn e2e_covered(text: &str) -> Option<String> {
    if !text.contains("rowspan=") {
        return Some(text.to_string());
    }
    let fences = fences(text);
    let code = if text.contains('`') { code_spans(text) } else { vec![] };
    let mut out = String::with_capacity(text.len());
    let mut pos = 0;
    for (a, b) in spans(text, "table", &[&fences, &code]) {
        for (at, note) in notes(&text[a..b]) {
            out.push_str(&text[pos..a + at]);
            out.push_str(&note);
            pos = a + at;
        }
    }
    out.push_str(&text[pos..]);
    Some(out)
}

/// listnest.nest: does a numbered item have an indented line under it at all?
fn nest_needed(text: &str) -> bool {
    let mut under: Option<usize> = None;
    for ln in text.split('\n') {
        if ln.is_empty() {
            continue;
        }
        let body = ln.trim_start_matches(' ');
        let ind = ln.len() - body.len();
        if let Some(n) = under {
            if ind >= n + 2 && body.chars().next().map_or(false, |c| !crate::util::is_space(c)) {
                return true;
            }
        }
        let mut digits = 0;
        let mut rest = body.chars();
        let mut c = rest.next();
        while digits < 9 && c.map_or(false, crate::pyuni::re_digit) {
            digits += 1;
            c = rest.next();
        }
        under = if digits > 0 && matches!(c, Some('.') | Some(')')) && rest.next() == Some(' ') { Some(ind) } else { None };
    }
    false
}

enum Item {
    No,
    Bullet(usize, usize),
    Number(usize, usize, bool),
    Python,
}

/// marker width in characters, number of spaces after it, and for a number whether it is 1
fn nest_item(body: &str) -> Item {
    let b = body.as_bytes();
    let (len, one) = match b.first() {
        Some(b'-') | Some(b'*') | Some(b'+') => (1usize, None),
        _ => {
            let (mut n, mut at, mut value, mut wide) = (0usize, 0usize, 0u64, false);
            for c in body.chars() {
                if n == 9 || !crate::pyuni::re_digit(c) {
                    break;
                }
                match c.to_digit(10) {
                    Some(d) => value = value * 10 + d as u64,
                    None => wide = true,
                }
                n += 1;
                at += c.len_utf8();
            }
            if n == 0 || !matches!(b.get(at), Some(b'.') | Some(b')')) {
                return Item::No;
            }
            if wide {
                return Item::Python;
            }
            (n + 1, Some(value == 1))
        }
    };
    let spaces = b[len..].iter().take_while(|&&c| c == b' ').count();
    if spaces == 0 || body[len + spaces..].chars().next().map_or(true, crate::util::is_space) {
        return Item::No;
    }
    match one {
        Some(o) => Item::Number(len, spaces, o),
        None => Item::Bullet(len, spaces),
    }
}

fn pad(out: &mut String, n: i64) {
    for _ in 0..n.max(0) {
        out.push(' ');
    }
}

/// listnest.nest; None when a number is written with digits that are left to Python
fn nest(text: &str) -> Option<String> {
    let mut out = String::with_capacity(text.len() + text.len() / 8 + 16);
    // (indent, content indent, new indent, new content indent)
    let mut items: Vec<(i64, i64, i64, i64)> = Vec::new();
    let mut fence: Option<(u8, usize)> = None;
    let mut block: Option<&'static str> = None;
    let (mut blank, mut shift) = (true, 0i64);
    for (at, ln) in text.split('\n').enumerate() {
        if at > 0 {
            out.push('\n');
        }
        let body = ln.trim_start_matches(' ');
        let ind = (ln.len() - body.len()) as i64;
        if let Some((mark, run)) = fence {
            if body.is_empty() {
                out.push_str(ln);
            } else {
                pad(&mut out, ind + shift);
                out.push_str(body);
            }
            if body.len() >= run && body.as_bytes()[..run].iter().all(|&c| c == mark) && crate::util::strip(body.trim_matches(mark as char)).is_empty() {
                fence = None;
            }
            continue;
        }
        if let Some(close) = block {
            out.push_str(ln);
            if ln.contains(close) {
                block = None;
            }
            continue;
        }
        if body.is_empty() {
            out.push_str(ln);
            blank = true;
            continue;
        }
        let m = match nest_item(body) {
            Item::Python => return None,
            Item::Number(_, _, one) if !(blank || !items.is_empty() || one) => None,
            Item::Number(len, spaces, _) | Item::Bullet(len, spaces) => Some((len, spaces)),
            Item::No => None,
        };
        if let Some((len, spaces)) = m {
            while items.last().map_or(false, |i| i.0 > ind - 2) {
                items.pop();
            }
            let new = items.last().map_or(ind, |i| i.3 + (ind - i.1).max(0));
            let wide = (len + if spaces < 5 { spaces } else { 1 }) as i64;
            items.push((ind, ind + wide, new, new + wide));
            pad(&mut out, new);
            out.push_str(&ln[ind as usize..]);
        } else {
            let first = body.as_bytes()[0];
            if ind == 0 && (blank || matches!(first, b'#' | b'<' | b'`' | b'~' | b'|' | b'>')) {
                items.clear();
            }
            let own = items.iter().rev().find(|i| i.0 + 2 <= ind);
            shift = own.map_or(0, |i| i.2 - i.0);
            if let Some(i) = own {
                if ind < i.1 {
                    shift = i.3 - ind;
                }
            }
            pad(&mut out, ind + shift);
            out.push_str(body);
            let run = if first == b'`' || first == b'~' { body.bytes().take_while(|&c| c == first).count() } else { 0 };
            if run >= 3 {
                fence = Some((first, run));
            } else if first == b'<' {
                for (name, close) in [("table", "</table>"), ("figure", "</figure>"), ("pre", "</pre>")] {
                    if let Some(after) = body[1..].strip_prefix(name) {
                        let word = after.chars().next().map_or(false, |c| c == '_' || crate::pyuni::isalnum(c));
                        if !word && !body.contains(close) {
                            block = Some(close);
                        }
                        break;
                    }
                }
            }
        }
        blank = false;
    }
    Some(out)
}

/// The text itself when nothing has to move, None when Python has to do it.
#[pyo3::pyfunction]
pub fn e2e_nest<'py>(text: pyo3::Bound<'py, pyo3::types::PyString>) -> pyo3::PyResult<Option<pyo3::Bound<'py, pyo3::types::PyString>>> {
    use pyo3::types::PyStringMethods;
    let s = text.to_cow()?;
    if !nest_needed(&s) {
        drop(s);
        return Ok(Some(text));
    }
    Ok(nest(&s).map(|x| pyo3::types::PyString::new(text.py(), &x)))
}

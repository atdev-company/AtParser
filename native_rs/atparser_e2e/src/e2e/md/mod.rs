// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
pub mod bp;
pub mod full;
pub mod light;
mod inl;
pub mod mdu;
mod mdurl;
mod tabs;

mod htab;
pub mod rg;
mod stdmark;

use super::read::*;
use crate::bail;
use crate::structure::re::{Mode, F_I, F_S};
use crate::tir::ir::*;
use crate::util::R;
use rg::*;

fn decode(data: &[u8]) -> R<String> {
    if data.iter().any(|&c| c == 0) {
        bail!("md: NUL byte");
    }
    if data.starts_with(&[0xff, 0xfe]) || data.starts_with(&[0xfe, 0xff]) {
        bail!("md: utf-16/32 BOM");
    }
    let (body, _) = if data.starts_with(&[0xef, 0xbb, 0xbf]) { (&data[3..], true) } else { (data, false) };
    match ::std::str::from_utf8(body) {
        Ok(s) => Ok(s.to_string()),
        Err(_) => bail!("md: not valid utf-8"),
    }
}

fn line_starts(s: &str) -> Vec<usize> {
    let b = s.as_bytes();
    let mut v = vec![0usize];
    for (i, &c) in b.iter().enumerate() {
        if c == b'\n' {
            v.push(i + 1);
        }
    }
    v
}

fn split_front_matter(src: &str, md_front_off: bool, _inject: bool) -> R<(String, Option<String>)> {
    if md_front_off {
        return Ok((src.to_string(), None));
    }
    let s = src.trim_start_matches('\u{feff}');
    if !(s.starts_with("---") || s.starts_with("+++")) {
        return Ok((src.to_string(), None));
    }
    let re = get(r"\A(---|\+\+\+)[ \t]*\r?\n(.*?)\r?\n\1[ \t]*(?:\r?\n|\Z)", F_S)?;
    let ch = chars(s);
    let m = match exec(&re, &ch, 0, Mode::Match, false)? {
        Some(m) => m,
        None => return Ok((src.to_string(), None)),
    };
    let head = grp(&ch, &m, 2).unwrap_or_default();
    let r11 = get(r"[A-Za-z_][\w-]*\s*[:=]", 0)?;
    let hch = chars(&head);
    let mut found = false;
    for p in line_starts(&head) {
        let ci = head[..p].chars().count();
        if exec(&r11, &hch, ci, Mode::Match, false)?.is_some() {
            found = true;
            break;
        }
    }
    if !found {
        return Ok((src.to_string(), None));
    }
    let body: String = ch[m[1] as usize..].iter().collect();
    let r12 = get(r"title[ \t]*[:=][ \t]*(\S.*?)[ \t]*(?![^\n])", 0)?;
    let mut title: Option<String> = None;
    for p in line_starts(&head) {
        let ci = head[..p].chars().count();
        if let Some(t) = exec(&r12, &hch, ci, Mode::Match, false)? {
            let v = grp(&hch, &t, 1).unwrap();
            let mut tt = crate::util::strip(&v).to_string();
            if (tt.starts_with('>') || tt.starts_with('|')) && tt.chars().count() <= 2 {
                let r19 = get(r"(?:\s*\n[ \t]+\S.*)*", 0)?;
                let end = t[1] as usize;
                let more = match exec(&r19, &hch, end, Mode::Match, false)? {
                    Some(m) => slice(&hch, m[0], m[1]),
                    None => String::new(),
                };
                let parts: Vec<&str> = more.split('\n').map(crate::util::strip).collect();
                tt = crate::util::strip(&parts.join(" ")).to_string();
            }
            let tc: Vec<char> = tt.chars().collect();
            if tc.len() >= 2 && tc[0] == tc[tc.len() - 1] && (tc[0] == '"' || tc[0] == '\'') {
                tt = tc[1..tc.len() - 1].iter().collect::<String>().replace("\\\"", "\"");
            }
            let tt = crate::util::strip(&tt).to_string();
            title = if tt.is_empty() { None } else { Some(tt) };
            break;
        }
    }
    Ok((body, title))
}

fn drawn(body: &str) -> R<bool> {
    if !body.contains("--") && !body.contains('+') {
        return Ok(false);
    }
    let re = get(r"(?<![^\n])(?: {0,3}\+(?:[-=:]+\+)+[ \t]*(?![^\n])| *-{2,}(?: +-{2,})+ *(?![^\n]))", 0)?;
    let ch = chars(body);
    let (mut b0, mut ci) = (0usize, 0usize);
    for p in line_starts(body) {
        ci += body[b0..p].chars().count();
        b0 = p;
        if !matches!(ch[ci.min(ch.len())..].iter().find(|&&c| c != ' '), Some('+' | '-')) {
            continue;
        }
        if exec(&re, &ch, ci, Mode::Match, false)?.is_some() {
            return Ok(true);
        }
    }
    Ok(false)
}

fn mdlook(hc: &mut crate::tir::hc::Hc, body: &str, title: &mut Option<String>) -> R<()> {
    let lines: Vec<usize> = line_starts(body);
    let ch = chars(body);
    let mut idx = Vec::with_capacity(lines.len());
    let (mut b0, mut c0) = (0usize, 0usize);
    for &p in &lines {
        c0 += body[b0..p].chars().count();
        b0 = p;
        idx.push(c0);
    }
    let any = |pat: &'static str, fl: u32, begins: fn(char) -> bool| -> R<bool> {
        let re = get(pat, fl)?;
        for &i in &idx {
            if !ch[i.min(ch.len())..].iter().find(|&&c| c != ' ').map_or(false, |&c| begins(c)) {
                continue;
            }
            if exec(&re, &ch, i, Mode::Match, false)?.is_some() {
                return Ok(true);
            }
        }
        Ok(false)
    };
    let hx = get(r"<h([1-6])\b", F_I)?;
    let html_head = body.contains('<') && exec(&hx, &ch, 0, Mode::Search, false)?.is_some();
    if html_head && hc.on("mdheadhtml")? {
        bail!("md: html heading");
    }
    if body.contains('#') && any(r" {0,3}#{1,6}[^#\s]", 0, |c| c == '#')? && hc.on("mdheadtight")? {
        bail!("md: tight heading");
    }
    if any(r" {0,3}\d{1,9}[.)][ \t]+\S.*\n {0,3}(?:-{3,}|={3,})[ \t]*(?![^\n])", 0, |c| !c.is_ascii() || c.is_ascii_digit())? && hc.on("mdheadnum")? {
        bail!("md: numbered underlined heading");
    }
    if (body.contains("![") || body.contains('{') || body.contains('<')) && any(r" {0,3}(?:#{1,6}[ \t].*(?:!\[|<img\b|\{[#.-])|\S.*(?:!\[|<img\b|\{[#.-]).*\n {0,3}(?:=+|-{2,})[ \t]*(?![^\n]))", F_I, |_| true)? && hc.on("mdheadmore")? {
        bail!("md: heading with pictures or a link name");
    }
    let nx = get(r"\s*[^\s:\uff1a#|<>`*-][^:\uff1a\n]{0,24}[:\uff1a][^\n]*\n[^\n:\uff1a]{1,25}[:\uff1a]", 0)?;
    if title.is_none() && exec(&nx, &ch, 0, Mode::Match, false)?.is_some() && hc.on("mdheadnote")? {
        bail!("md: note header");
    }
    let bold = (body.contains("**") || body.contains("__")) && any(r" {0,3}(?:\*\*|__)\S.*(?:\*\*|__)\\?[ \t]*(?![^\n])", 0, |c| c == '*' || c == '_')? && hc.on("mdheadbold")?;
    if title.is_none() && !bold {
        return Ok(());
    }
    let (toks, _) = full::parse(body.as_bytes())?;
    if let Some(t) = title.as_deref() {
        if own_title(&toks, t)? {
            *title = None;
        }
    }
    if bold {
        let tops: Vec<usize> = (0..toks.len()).filter(|&i| toks[i].level == 0 && toks[i].nesting >= 0).collect();
        let heads: Vec<(usize, u8)> = tops.iter().enumerate().filter(|(_, &i)| toks[i].ty == "heading_open").map(|(k, &i)| (k, toks[i].tag.as_bytes()[1] - b'0')).collect();
        let marked = |i: usize| toks[i].ty == "paragraph_open" && toks.get(i + 1).map_or(false, |x| x.content.starts_with("**") || x.content.starts_with("__"));
        if !heads.is_empty() && title.is_none() && heads[0].0 > 0 && heads.iter().all(|h| h.1 > 1) {
            if heads.len() > 1 && tops.first().map_or(false, |&i| marked(i)) {
                bail!("md: bold title over the sections");
            }
        } else if heads.len() + (title.is_some() as usize) <= 1 {
            let b: Vec<usize> = tops.iter().enumerate().filter(|(_, &i)| marked(i)).map(|(k, _)| k).collect();
            if b.len() >= 2 && heads.first().map_or(true, |h| h.0 <= b[b.len() - 2]) {
                bail!("md: bold lines as headings");
            }
        }
    }
    Ok(())
}

fn own_title(toks: &[full::Tok], title: &str) -> R<bool> {
    let re = get(r"[\W_]+", 0)?;
    let norm = |x: &str| -> R<String> { Ok(sub_const(&re, x, "")?.to_lowercase()) };
    let mut hs: Vec<(&str, String)> = vec![];
    for (i, t) in toks.iter().enumerate() {
        if t.ty == "heading_open" && t.level == 0 {
            hs.push((t.tag, norm(&toks[i + 1].content)?));
        }
    }
    let one: Vec<&String> = hs.iter().filter(|h| h.0 == "h1").map(|h| &h.1).collect();
    let name = norm(title)?;
    let first = hs.first().map_or(false, |h| h.0 == "h1");
    Ok(one.len() == 1 && first || one.iter().any(|x| **x == name) || !one.is_empty() && first && one[0].chars().count() > 2 && (name.contains(one[0].as_str()) || one[0].contains(&name)))
}

fn is_quote_prefix(l: &str) -> Option<usize> {
    let b = l.as_bytes();
    let k = b.iter().take(3).take_while(|&&c| c == b' ').count();
    let mut p = k;
    let mut any = false;
    while p < b.len() && b[p] == b'>' {
        any = true;
        p += 1;
        if p < b.len() && b[p] == b' ' {
            p += 1;
        }
    }
    if any {
        Some(p)
    } else {
        None
    }
}
fn quote_sub(l: &str) -> &str {
    match is_quote_prefix(l) {
        Some(n) => &l[n..],
        None => l,
    }
}
fn split_row(x: &str) -> Vec<String> {
    let mut x = crate::util::strip(x);
    if x.starts_with('|') {
        x = &x[1..];
    }
    {
        let b = x.as_bytes();
        let n = b.len();
        if n >= 1 && b[n - 1] == b'|' && !(n >= 2 && b[n - 2] == b'\\') {
            x = &x[..n - 1];
        }
    }
    split_unesc(x).into_iter().map(|c| crate::util::strip(c).replace("\\|", "|")).collect()
}
fn split_unesc(x: &str) -> Vec<&str> {
    let b = x.as_bytes();
    let mut out = vec![];
    let mut last = 0;
    for i in 0..b.len() {
        if b[i] == b'|' && !(i > 0 && b[i - 1] == b'\\') {
            out.push(&x[last..i]);
            last = i + 1;
        }
    }
    out.push(&x[last..]);
    out
}
fn has_unesc_pipe(x: &str) -> bool {
    let b = x.as_bytes();
    (0..b.len()).any(|i| b[i] == b'|' && !(i > 0 && b[i - 1] == b'\\'))
}
fn cslice(x: &str, n: usize) -> &str {
    if x.is_ascii() {
        return &x[n.min(x.len())..];
    }
    match x.char_indices().nth(n) {
        Some((i, _)) => &x[i..],
        None => "",
    }
}
fn list_start(x: &str) -> R<bool> {
    let re = get(r"[-*+]\s|\d+[.)]\s", 0)?;
    let ch = chars(x);
    Ok(exec(&re, &ch, 0, Mode::Match, false)?.is_some())
}

fn cell(c: &str) -> R<String> {
    if !c.contains('<') && !c.contains("\\>") && (!c.contains('`') || !c.contains('&')) {
        return Ok(c.to_string());
    }
    let re = get(concat!(r"((?<!`)(`+)(?!`).+?(?<!`)\2(?!`))|<([A-Za-z][A-Za-z0-9+.\-]{1,31}:[^\s<>]*|[\w.!#$%&'*+/=?^{|}~\-]+@[\w.\-]+)>",
                        r"|(<(/?)([A-Za-z][A-Za-z0-9\-]*)(?:\s[^<>]*|/)?>)|\\([<>])|(<!--.*?-->)|<"), 0)?;
    let ch = chars(c);
    let (mut out, mut at) = (String::new(), 0usize);
    for m in finditer(&re, &ch)? {
        out.push_str(&slice(&ch, at as i64, m[0]));
        at = m[1] as usize;
        if grp(&ch, &m, 1).is_some() {
            out.push_str(&lt(&ent_amp(&grp(&ch, &m, 1).unwrap())));
        } else if let Some(link) = grp(&ch, &m, 3) {
            out.push_str(&link);
        } else if let Some(tag) = grp(&ch, &m, 4) {
            let name = grp(&ch, &m, 6).unwrap().to_lowercase();
            let closing = grp(&ch, &m, 5).map_or(false, |x| !x.is_empty());
            let mut keep = VOID.contains(&name.as_str());
            if !keep && INLINE.contains(&name.as_str()) {
                keep = has_tag(c, if closing { "<" } else { "</" }, &name);
            }
            out.push_str(&if keep { tag } else { lt(&tag) });
        } else if let Some(note) = grp(&ch, &m, 8) {
            out.push_str(&note);
        } else {
            out.push_str(&lt(&grp(&ch, &m, 7).unwrap_or_else(|| "<".to_string())));
        }
    }
    out.push_str(&slice(&ch, at as i64, ch.len() as i64));
    Ok(out)
}
pub(super) const VOID: &[&str] = &["br", "hr", "img", "wbr", "source", "input"];
pub(super) const INLINE: &[&str] = &["a", "abbr", "b", "bdi", "bdo", "big", "blockquote", "button", "center", "cite", "code", "dd", "del", "details", "dfn", "div", "dl", "dt", "em", "figcaption", "figure", "font", "h1", "h2", "h3", "h4", "h5", "h6", "i", "ins", "kbd", "label", "li", "mark", "nobr", "ol", "p", "picture", "pre",
    "q", "s", "samp", "small", "span", "strike", "strong", "sub", "summary", "sup", "table", "tbody", "td", "tfoot", "th", "thead", "time", "tr", "tt", "u", "ul", "var", "video", "audio", "svg"];
pub(super) fn lt(x: &str) -> String {
    x.replace('<', "&lt;").replace('>', "&gt;")
}
fn ent_amp(x: &str) -> String {
    let mut out = String::new();
    for (i, c) in x.char_indices() {
        let rest = &x[i + c.len_utf8()..];
        if c == '&' && (rest.starts_with("lt;") || rest.starts_with("gt;") || rest.starts_with("amp;")) {
            out.push_str("&amp;");
        } else {
            out.push(c);
        }
    }
    out
}
fn has_tag(c: &str, open: &str, name: &str) -> bool {
    let low = c.to_ascii_lowercase();
    let pat = format!("{}{}", open, name);
    low.match_indices(&pat).any(|(i, _)| low[i + pat.len()..].chars().next().map_or(true, |x| !(crate::pyuni::isalnum(x) || x == '_')))
}

fn picture_lines<L: AsRef<str>>(src: &str, lines: &[L], out: &mut Vec<Edit>) -> R<()> {
    let (toks, _) = full::parse(src.as_bytes())?;
    for i in 0..toks.len() {
        let t = &toks[i];
        if t.ty == "paragraph_open" && t.level == 0 {
            let (a, b) = (t.a as usize, t.b as usize);
            if b < lines.len() && !crate::util::strip(lines[b].as_ref()).is_empty() && toks.get(i + 3).map_or(false, |x| x.ty != "html_block")
                && lines[a..b].iter().any(|x| x.as_ref().trim_start_matches(crate::util::is_space).starts_with("!["))
            {
                out.push(Edit { a: b, b, new: vec![String::new()] });
            }
            if b < lines.len() && !crate::util::strip(lines[b].as_ref()).is_empty() && toks.get(i + 3).is_none() && lines[a..b].iter().any(|x| x.as_ref().trim_start_matches(crate::util::is_space).starts_with("![")) {
                bail!("md: picture paragraph at the end");
            }
        }
    }
    Ok(())
}

struct Edit {
    a: usize,
    b: usize,
    new: Vec<String>,
}
fn py_replace_masks(l: &str) -> String {
    l.replace("![", "!\x00[").replace("<img", "<\x00img").replace("<figure", "<\x00figure")
}

fn md_pass(body: &str, title: Option<&str>, fmt: &str, flags: &Flags) -> R<String> {
    let norm: ::std::borrow::Cow<str> = if body.contains('\r') { ::std::borrow::Cow::Owned(body.replace("\r\n", "\n").replace('\r', "\n")) } else { ::std::borrow::Cow::Borrowed(body) };
    let mut lines: Vec<::std::borrow::Cow<str>> = norm.split('\n').map(::std::borrow::Cow::Borrowed).collect();
    let tp0 = ::std::time::Instant::now();
    let toks0 = bp::parse(norm.as_bytes())?;
    let tp1 = ::std::time::Instant::now();
    let mut edits: Vec<Edit> = vec![];
    md_edits_core(&lines, &toks0, 0, 0, flags.multi, &mut edits)?;
    if norm.contains("![") {
        picture_lines(&norm, &lines, &mut edits)?;
    }
    let mut changed = !edits.is_empty();
    for t in &toks0 {
        if t.ty == bp::Ty::Fence || t.ty == bp::Ty::CodeBlock {
            let (a, b) = (t.a as usize, (t.b as usize).min(lines.len()));
            for k in a..b {
                if lines[k].contains("![") || lines[k].contains("<img") || lines[k].contains("<figure") {
                    lines[k] = ::std::borrow::Cow::Owned(py_replace_masks(&lines[k]));
                    changed = true;
                }
            }
        }
    }
    let mut idx: Vec<usize> = (0..edits.len()).collect();
    idx.sort_by_key(|&x| (-(edits[x].a as i64), edits[x].a as i64 - edits[x].b as i64));
    for ix in idx {
        let e = &edits[ix];
        let n = lines.len();
        let a = e.a.min(n);
        let b = e.b.min(n).max(a);
        lines.splice(a..b, e.new.iter().map(|x| ::std::borrow::Cow::Owned(x.clone())));
    }
    let joined: ::std::borrow::Cow<str> = if changed { ::std::borrow::Cow::Owned(lines.join("\n")) } else { ::std::borrow::Cow::Borrowed(&norm[..]) };
    let mut txt = joined.trim_matches('\n').to_string();
    let tp2 = ::std::time::Instant::now();
    if flags.html {
        txt = htab::compact(&txt)?;
    }
    let tp3 = ::std::time::Instant::now();
    if flags.figstd {
        txt = stdmark::md_standard(&txt, fmt)?;
    }
    let tp4 = ::std::time::Instant::now();
    PROF.with(|p| {
        let mut p = p.borrow_mut();
        p[4] += (tp1 - tp0).as_secs_f64();
        p[5] += (tp2 - tp1).as_secs_f64();
        p[6] += (tp3 - tp2).as_secs_f64();
        p[7] += (tp4 - tp3).as_secs_f64();
    });
    if txt.contains('\x00') {
        txt = txt.replace('\x00', "");
    }
    if let Some(t) = title {
        if flags.title && !t.is_empty() {
            txt = format!("# {}\n\n{}", t, txt);
        }
    }
    txt.push('\n');
    Ok(txt)
}
fn md_edits_core<L: AsRef<str>>(lines: &[L], toks: &[bp::Tok], off: usize, depth: usize, multi: bool, out: &mut Vec<Edit>) -> R<()> {
    let mut i = 0;
    while i < toks.len() {
        let t = toks[i];
        match t.ty {
            bp::Ty::HeadingOpen if (t.markup == b'=' || t.markup == b'-') => {
                let (a, b) = (t.a as usize, t.b as usize);
                let seg = &lines[a..b.min(lines.len())];
                let (mut pre, mut ok) = (String::new(), true);
                if t.level > 0 {
                    let m0 = is_quote_prefix(seg[0].as_ref());
                    ok = m0.is_some() && seg.iter().all(|x| is_quote_prefix(x.as_ref()).is_some());
                    pre = m0.map(|n| seg[0].as_ref()[..n].to_string()).unwrap_or_default();
                }
                let body_l: Vec<String> = seg[..seg.len() - 1].iter().map(|x| crate::util::strip(quote_sub(x.as_ref())).to_string()).filter(|x| !x.is_empty()).collect();
                if t.markup == b'-' && crate::util::strip(quote_sub(seg[seg.len() - 1].as_ref())).chars().count() < 2 {
                    ok = false;
                }
                if body_l.len() != 1 && !multi {
                    ok = false;
                }
                if ok && !body_l.is_empty() {
                    out.push(Edit { a: off + a, b: off + b, new: vec![format!("{}{} {}", pre, if t.markup == b'=' { "#" } else { "##" }, body_l.join(" "))] });
                }
            }
            bp::Ty::TableOpen => {
                let (a, b) = (t.a as usize, t.b as usize);
                let la: &str = lines[a].as_ref();
                let pre: String = if t.level > 0 { la.chars().take_while(|&c| c == ' ' || c == '>').collect() } else { String::new() };
                let mut k = a + 2;
                while k < b && has_unesc_pipe(cslice(lines[k].as_ref(), pre.len())) {
                    k += 1;
                }
                if t.level == 0 || !list_start(cslice(la, pre.len()))? {
                    let mut rows: Vec<Vec<String>> = vec![split_row(cslice(la, pre.len()))];
                    for x in &lines[a + 2..k] {
                        rows.push(split_row(cslice(x.as_ref(), pre.len())));
                    }
                    let w = rows.iter().map(|r| r.len()).max().unwrap_or(0);
                    for r in rows.iter_mut() {
                        while r.len() < w {
                            r.push(String::new());
                        }
                    }
                    let mut new = vec![format!("{}<table>", pre)];
                    for r in &rows {
                        let mut s = format!("{}<tr>", pre);
                        for c in r {
                            s.push_str("<td>");
                            s.push_str(&cell(c)?);
                            s.push_str("</td>");
                        }
                        s.push_str("</tr>");
                        new.push(s);
                    }
                    new.push(format!("{}</table>", pre));
                    if k < lines.len() && !crate::util::strip(cslice(lines[k].as_ref(), pre.len())).is_empty() {
                        new.push(pre.trim_end_matches(crate::util::is_space).to_string());
                    }
                    out.push(Edit { a: off + a, b: off + k, new });
                    if k < b && depth < 50 && t.level == 0 {
                        let sub = &lines[k..b];
                        let joined = sub.iter().map(|x| x.as_ref()).collect::<Vec<&str>>().join("\n");
                        let st = bp::parse(joined.as_bytes())?;
                        md_edits_core(sub, &st, off + k, depth + 1, multi, out)?;
                    }
                }
            }
            _ => {}
        }
        i += 1;
    }
    Ok(())
}

pub struct Flags {
    multi: bool,
    html: bool,
    figstd: bool,
    title: bool,
}

pub fn read(cx: &mut ReadCtx) -> R<ReadOut> {
    let t0 = ::std::time::Instant::now();

    let data = super::detect::file_bytes(cx.path).map_err(|_| crate::util::Bail("md: read".into()))?;
    let t1 = ::std::time::Instant::now();
    let raw = if cx.hc.on("enccompare")? && super::marks::textenc_case(&data[..]) { super::marks::py_decode(&data[..], None)? } else { decode(&data[..])? };
    if raw.contains('\0') {
        bail!("md: NUL byte");
    }
    let hc = &mut *cx.hc;
    if !hc.on("encfix")? {
        bail!("md: encfix off");
    }
    if !hc.on("mdpass")? {
        bail!("md: mdpass off");
    }
    let flags = Flags { multi: hc.on("mdpassmulti")?, html: hc.on("mdpasshtml")?, figstd: hc.on("mdfigstd")?, title: hc.on("mdpasstitle")? };
    let front_off = ::std::env::var("ATPARSER_HCONV").map_or(false, |v| v.contains("-md_front"));
    let raw: String = raw.replace("\r\n", "\n").replace('\r', "\n");
    if hc.on("lightmark")? && light::is_light(&raw, true)? {
        bail!("md: another mark-up (lightmark)");
    }
    read_text(cx, &raw, "md", front_off, flags, (t0, t1))
}

pub fn read_txt_md(cx: &mut ReadCtx, raw: &str) -> R<ReadOut> {
    let hc = &mut *cx.hc;
    let flags = Flags { multi: hc.on("mdpassmulti")?, html: hc.on("mdpasshtml")?, figstd: hc.on("mdfigstd")?, title: hc.on("mdpasstitle")? };
    let front_off = ::std::env::var("ATPARSER_HCONV").map_or(false, |v| v.contains("-md_front"));
    let t = ::std::time::Instant::now();
    read_text(cx, raw, "txt", front_off, flags, (t, t))
}

fn read_text(cx: &mut ReadCtx, raw: &str, kind: &str, front_off: bool, flags: Flags, (t0, t1): (::std::time::Instant, ::std::time::Instant)) -> R<ReadOut> {
    let hc = &mut *cx.hc;
    let (body, mut title) = split_front_matter(raw, front_off, false)?;
    if hc.on("mddrawn")? && drawn(&body)? {
        bail!("md: drawn table");
    }
    mdlook(hc, &body, &mut title)?;
    let fmt = kind.to_string();
    let t2 = ::std::time::Instant::now();
    let md = md_pass(&body, title.as_deref(), &fmt, &flags)?;
    let t3 = ::std::time::Instant::now();
    PROF.with(|p| {
        let mut p = p.borrow_mut();
        p[0] += (t1 - t0).as_secs_f64();
        p[1] += (t2 - t1).as_secs_f64();
        p[2] += (t3 - t2).as_secs_f64();
        p[3] += 1.0;
    });
    if !md.chars().any(|c| !crate::util::is_space(c)) {
        bail!("md: empty result");
    }
    if !cx.want_blocks {
        let mut ir = Ir::new();
        let blocks = ir.new_list(vec![]);
        let mut ro = ReadOut::new(ir, blocks);
        ro.n_pages = Some(1);
        ro.md_override = Some(md);
        ro.md_only = true;
        return Ok(ro);
    }
    let src = match &title {
        Some(t) => format!("# {}\n\n{}", t, body.trim_start_matches('\n')),
        None => body.clone(),
    };
    let (mut toks, refs) = full::parse(src.as_bytes())?;
    let env = inl::Env { refs: &refs, has_refs: !refs.is_empty() };
    let body_html = inl::render(&mut toks, &env)?;
    let html = format!("<html><body>{}</body></html>", body_html);
    let mut ro = super::web::read::read_html_for_md(&html, &mut *cx.hc)?;
    ro.md_override = Some(md);
    Ok(ro)
}

use pyo3::prelude::*;
#[pyfunction]
pub fn md_dbg_html(text: &str) -> PyResult<Option<String>> {
    let r = (|| -> R<String> {
        let norm = text.replace("\r\n", "\n").replace('\r', "\n");
        let (mut toks, refs) = full::parse(norm.as_bytes())?;
        let env = inl::Env { refs: &refs, has_refs: !refs.is_empty() };
        inl::render(&mut toks, &env)
    })();
    Ok(r.ok())
}
#[pyfunction]
pub fn md_dbg_tokens(text: &str) -> PyResult<Option<Vec<(String, String, i64, i64, i64)>>> {
    match bp::parse(text.as_bytes()) {
        Ok(v) => Ok(Some(
            v.iter()
                .map(|t| {
                    (
                        match t.ty {
                            bp::Ty::HeadingOpen => "heading_open",
                            bp::Ty::TableOpen => "table_open",
                            bp::Ty::Fence => "fence",
                            bp::Ty::CodeBlock => "code_block",
                        }
                        .to_string(),
                        if t.markup == 0 { String::new() } else { (t.markup as char).to_string() },
                        t.a,
                        t.b,
                        t.level,
                    )
                })
                .collect(),
        )),
        Err(_) => Ok(None),
    }
}
#[pyfunction]
pub fn md_dbg_light(text: &str, named: bool) -> PyResult<Option<bool>> {
    Ok(light::is_light(text, named).ok())
}
pub fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(md_dbg_light, m)?)?;
    m.add_function(wrap_pyfunction!(md_dbg_tokens, m)?)?;
    m.add_function(wrap_pyfunction!(md_dbg_html, m)?)?;
    m.add_function(wrap_pyfunction!(md_prof, m)?)?;
    Ok(())
}

thread_local! {
    static PROF: ::std::cell::RefCell<[f64; 8]> = ::std::cell::RefCell::new([0.0; 8]);
}
#[pyfunction]
pub fn md_prof(reset: bool) -> Vec<f64> {
    PROF.with(|p| {
        let v = p.borrow().to_vec();
        if reset {
            *p.borrow_mut() = [0.0; 8];
        }
        v
    })
}

pub fn prewarm() {
    let sample = "---\ntitle: \"T\"\nk: v\n---\nSetext\n======\n\n|a|b|\n|-|-|\n|1|2|\n\n> - x\n> ![alt](a.png \"t\") <img src=\"b.png\" alt=\"c\">\n\n[r]: /u 'x'\n![z][r]\n\n<table>\n<tr><td>a &amp; b</td><td><a href=\"u\">l</a><br/></td></tr>\n</table>\n\n```\n![in](code.png)\n```\n\n<figure><img src=\"f.png\"></figure>\n";
    let _ = (|| -> R<()> {
        let (body, title) = split_front_matter(sample, false, false)?;
        let f = Flags { multi: false, html: true, figstd: true, title: true };
        md_pass(&body, title.as_deref(), "md", &f)?;
        list_start("- x")?;
        Ok(())
    })();
}

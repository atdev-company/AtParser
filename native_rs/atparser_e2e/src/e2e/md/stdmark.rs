// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use super::rg::*;
use crate::bail;
use crate::structure::re::{Mode, F_I, F_S};
use crate::util::R;
use std::collections::HashMap;

const CODE_SPAN: &str = r"(?P<cs>(?<!\\)(`+)(?!`)(?:[^\n]|\n(?![ \t]*\n)){1,300}?(?<!`)\2(?!`))";
const IMG_MD: &str = concat!(
    r"(?P<md>!\[(?P<malt>(?:[^\[\]\\]|\\.|\[[^\]]{0,200}\]){0,600})\]",
    r"(?:\(\s*(?P<mdest><[^>\n]*>|[^\s()]*(?:\([^\s()]*\)[^\s()]*)*)",
    r#"(?:\s+(?:\"[^\"]*\"|'[^']*'|\([^)]*\)))?\s*\)|\[(?P<mref>[^\]]*)\]))"#
);
const FIG_RAW: &str = r"(?P<fg><figure\b(?P<fattr>[^<>]{0,2000})>(?P<finner>(?:(?!</figure>|<figure\b).){0,3000})</figure>)";
const IMG_HTML: &str = r"(?P<im><img\b(?P<iattr>[^<>]{0,1500}?)/?>)";

fn master() -> R<std::rc::Rc<crate::structure::re::Regex>> {
    thread_local! {
        static P: &'static str = Box::leak(format!("{}|{}|{}|{}", CODE_SPAN, FIG_RAW, IMG_MD, IMG_HTML).into_boxed_str());
    }
    let p: &'static str = P.with(|p| *p);
    get(p, F_S | F_I)
}
fn attr_rx(name: &str) -> R<std::rc::Rc<crate::structure::re::Regex>> {
    thread_local! {
        static M: std::cell::RefCell<HashMap<String, &'static str>> = std::cell::RefCell::new(HashMap::new());
    }
    let p: &'static str = M.with(|m| {
        *m.borrow_mut().entry(name.to_string()).or_insert_with(|| Box::leak(format!("\\b{}\\s*=\\s*(?:\"([^\"]*)\"|'([^']*)'|([^\\s\"'>]+))", name).into_boxed_str()))
    });
    get(p, F_I)
}
fn av(name: &str, attrs: &str) -> R<Option<String>> {
    let re = attr_rx(name)?;
    let ch = chars(attrs);
    match exec(&re, &ch, 0, Mode::Search, false)? {
        Some(c) => {
            for g in 1..=3 {
                if let Some(s) = grp(&ch, &c, g) {
                    return Ok(Some(s));
                }
            }
            Ok(None)
        }
        None => Ok(None),
    }
}
fn ws_collapse(s: &str) -> R<String> {
    let re = get(r"\s+", 0)?;
    sub_const(&re, s, " ")
}
fn qattr(v: &str) -> R<String> {
    let re = get(r"&(?:[A-Za-z][A-Za-z0-9]*|#\d+|#[xX][0-9A-Fa-f]+);", 0)?;
    let ch = chars(v);
    let ms = finditer(&re, &ch)?;
    let mut out = String::new();
    let mut pos = 0usize;
    for c in ms {
        out.push_str(&slice(&ch, pos as i64, c[0]).replace('&', "&amp;"));
        out.push_str(&slice(&ch, c[0], c[1]));
        pos = c[1] as usize;
    }
    out.push_str(&slice(&ch, pos as i64, ch.len() as i64).replace('&', "&amp;"));
    Ok(out.replace('"', "&quot;").replace('<', "&lt;").replace('>', "&gt;"))
}
fn figure(src: Option<&str>, alt: &str) -> R<String> {
    let s = match src {
        Some(x) if !x.is_empty() => format!(" data-src=\"{}\"", qattr(x)?),
        _ => String::new(),
    };
    Ok(format!("<figure data-kind=\"image\"{}>{}</figure>", s, pstrip(&ws_collapse(alt)?)))
}
fn fence_match(line: &str) -> Option<&str> {
    let b = line.as_bytes();
    let k = b.iter().take_while(|&&c| c == b' ').count();
    if k > 3 {
        return None;
    }
    let m = *b.get(k)?;
    if m != b'`' && m != b'~' {
        return None;
    }
    let n = b[k..].iter().take_while(|&&c| c == m).count();
    if n < 3 {
        return None;
    }
    Some(&line[k..k + n])
}
type Refs = HashMap<String, String>;
fn refdefs(md: &str) -> R<Refs> {
    let re = get(r" {0,3}\[([^\]]+)\]:\s*<?(\S+?)>?(?:\s+.*)?(?=\n|\Z)", 0)?;
    let ch = chars(md);
    let mut out = Refs::new();
    let mut p = 0usize;
    while p <= ch.len() {
        if let Some(c) = exec(&re, &ch, p, Mode::Match, false)? {
            let k = pstrip(&grp(&ch, &c, 1).unwrap()).to_lowercase();
            out.insert(k, grp(&ch, &c, 2).unwrap());
            let e = (c[1] as usize).max(p);
            p = match ch[e..].iter().position(|&x| x == '\n') {
                Some(q) => e + q + 1,
                None => break,
            };
            continue;
        }
        p = match ch[p..].iter().position(|&x| x == '\n') {
            Some(q) => p + q + 1,
            None => break,
        };
    }
    Ok(out)
}
fn rep_master(chunk: &str, refs: &Refs) -> R<String> {
    let re = master()?;
    let ch = chars(chunk);
    let ig = |n: &str| gidx(&re, n);
    let (cs, fg, fattr, finner, md, malt, mdest, mref, im, iattr) = (ig("cs"), ig("fg"), ig("fattr"), ig("finner"), ig("md"), ig("malt"), ig("mdest"), ig("mref"), ig("im"), ig("iattr"));
    let mut out = String::with_capacity(chunk.len() + 64);
    let (mut pos, mut last, mut ma) = (0usize, 0usize, false);
    while pos <= ch.len() {
        let c = match exec(&re, &ch, pos, Mode::Search, ma)? {
            Some(c) => c,
            None => break,
        };
        let (a, b) = (c[0] as usize, c[1] as usize);
        out.extend(ch[last..a].iter());
        let whole = slice(&ch, a as i64, b as i64);
        let r: String = if c[2 * cs] >= 0 {
            whole
        } else if c[2 * fg] >= 0 {
            let attr = grp(&ch, &c, fattr).unwrap_or_default();
            let kre = get(r#"\bdata-kind="([^"]*)""#, 0)?;
            let ach = chars(&attr);
            if exec(&kre, &ach, 0, Mode::Search, false)?.is_some() {
                whole
            } else {
                let inner = grp(&ch, &c, finner).unwrap_or_default();
                let ire = get(r"<img\b([^>]*?)/?>", F_I)?;
                let ich = chars(&inner);
                let src = match exec(&ire, &ich, 0, Mode::Search, false)? {
                    Some(m) => av("src", &grp(&ich, &m, 1).unwrap_or_default())?,
                    None => av("data-src", &attr)?,
                };
                let tre = get(r"<[^>]+>", 0)?;
                let alt = pstrip(&ws_collapse(&sub_const(&tre, &inner, " ")?)?).to_string();
                figure(src.as_deref(), &alt)?
            }
        } else if c[2 * md] >= 0 {
            let malt_s = grp(&ch, &c, malt).unwrap_or_default();
            let mut dest = grp(&ch, &c, mdest);
            match &dest {
                None => {
                    let r0 = grp(&ch, &c, mref).filter(|x| !x.is_empty()).unwrap_or_else(|| malt_s.clone());
                    let key = pstrip(&r0).to_lowercase();
                    match refs.get(&key) {
                        Some(d) => dest = Some(d.clone()),
                        None => {
                            out.push_str(&slice(&ch, a as i64, b as i64));
                            last = b;
                            ma = b == a;
                            pos = b;
                            continue;
                        }
                    }
                }
                Some(d) => {
                    if d.starts_with('<') && d.ends_with('>') {
                        let cs_: Vec<char> = d.chars().collect();
                        dest = Some(if cs_.len() >= 2 { cs_[1..cs_.len() - 1].iter().collect() } else { String::new() });
                    }
                }
            }
            figure(dest.as_deref(), &malt_s)?
        } else if c[2 * im] >= 0 {
            let at = grp(&ch, &c, iattr).unwrap_or_default();
            let s = av("src", &at)?;
            let al = av("alt", &at)?.unwrap_or_default();
            figure(s.as_deref(), &al)?
        } else {
            whole
        };
        out.push_str(&r);
        last = b;
        ma = b == a;
        pos = b;
    }
    out.extend(ch[last..].iter());
    Ok(out)
}
fn md_figures(md: &str) -> R<String> {
    let mb = md.as_bytes();
    if !md.contains("![") && super::htab::find_ci(mb, 0, b"<img").is_none() && super::htab::find_ci(mb, 0, b"<figure").is_none() {
        return Ok(md.to_string());
    }
    let refs = refdefs(md)?;
    let mut out: Vec<String> = vec![];
    let mut buf: Vec<&str> = vec![];
    let mut fence: Option<String> = None;
    for line in md.split('\n') {
        let fm = fence_match(line);
        if fence.is_none() {
            if let Some(f) = fm {
                if !buf.is_empty() {
                    out.push(rep_master(&buf.join("\n"), &refs)?);
                }
                buf.clear();
                fence = Some(f[..1].repeat(f.len()));
                out.push(line.to_string());
                continue;
            }
        }
        if let Some(fe) = &fence {
            out.push(line.to_string());
            if let Some(f) = fm {
                if f.starts_with(fe.as_str()) && pstrip(line) == f {
                    fence = None;
                }
            }
            continue;
        }
        buf.push(line);
    }
    if !buf.is_empty() {
        out.push(rep_master(&buf.join("\n"), &refs)?);
    }
    Ok(out.join("\n"))
}
fn add_ids(text: &str, fmt: &str, counters: &mut Vec<(String, i64)>) -> R<String> {
    let re = get(r"<figure\b([^<>]{0,3000})>", F_I)?;
    let ch = chars(text);
    let ms = finditer(&re, &ch)?;
    if ms.is_empty() {
        return Ok(text.to_string());
    }
    let kre = get(r#"\bdata-kind="([^"]*)""#, 0)?;
    let sre = get(r#"\bdata-src=""#, 0)?;
    let mut out = String::new();
    let mut last = 0usize;
    for c in ms {
        out.extend(ch[last..c[0] as usize].iter());
        last = c[1] as usize;
        let mut a = grp(&ch, &c, 1).unwrap_or_default();
        let ach = chars(&a);
        let km = exec(&kre, &ach, 0, Mode::Search, false)?;
        let kind = match &km {
            Some(m) => grp(&ach, m, 1).unwrap(),
            None => "image".to_string(),
        };
        let n = match counters.iter_mut().find(|e| e.0 == kind) {
            Some(e) => {
                e.1 += 1;
                e.1
            }
            None => {
                counters.push((kind.clone(), 1));
                1
            }
        };
        if km.is_none() {
            a = format!(" data-kind=\"image\"{}", a);
        }
        let ach2 = chars(&a);
        if exec(&sre, &ach2, 0, Mode::Search, false)?.is_some() || (fmt == "pdf" && a.contains("data-bbox")) {
            out.push_str(&format!("<figure{}>", a));
        } else {
            out.push_str(&format!("<figure{} data-src=\"{}:{}/{}\">", rstrip(&a), fmt, kind, n));
        }
    }
    out.extend(ch[last..].iter());
    Ok(out)
}
fn rstrip(s: &str) -> &str {
    crate::util::rstrip(s)
}
fn ids_outside_code(text: &str, fmt: &str) -> R<String> {
    let mut counters: Vec<(String, i64)> = vec![];
    let mut out: Vec<String> = vec![];
    let mut buf: Vec<&str> = vec![];
    let mut fence: Option<String> = None;
    for line in text.split('\n') {
        let fm = fence_match(line);
        if fence.is_none() {
            if let Some(f) = fm {
                if !buf.is_empty() {
                    out.push(add_ids(&buf.join("\n"), fmt, &mut counters)?);
                    buf.clear();
                }
                fence = Some(f[..1].repeat(f.len()));
                out.push(line.to_string());
                continue;
            }
        }
        if let Some(fe) = &fence {
            out.push(line.to_string());
            if let Some(f) = fm {
                if f.starts_with(fe.as_str()) && pstrip(line) == f {
                    fence = None;
                }
            }
            continue;
        }
        buf.push(line);
    }
    if !buf.is_empty() {
        out.push(add_ids(&buf.join("\n"), fmt, &mut counters)?);
    }
    Ok(out.join("\n"))
}
pub fn md_standard(md: &str, fmt: &str) -> R<String> {
    if fmt.is_empty() {
        bail!("md_standard fmt");
    }
    let t = md_figures(md)?;
    ids_outside_code(&t, fmt)
}

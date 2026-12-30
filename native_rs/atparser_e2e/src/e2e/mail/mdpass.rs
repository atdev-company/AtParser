// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use super::pats_gen::*;
use super::pystr::*;
use crate::bail;
use crate::pre;
use crate::tir::hc::Hc;
use crate::util::R;
use std::collections::HashMap;

fn split_unescaped_pipe(r: &str) -> Vec<String> {
    let mut out = vec![];
    let mut cur = String::new();
    let mut prev: Option<char> = None;
    for c in r.chars() {
        if c == '|' && prev != Some('\\') {
            out.push(std::mem::take(&mut cur));
        } else {
            cur.push(c);
        }
        prev = Some(c);
    }
    out.push(cur);
    out
}
pub fn md_passthrough(src: &str, fmt: &str, hc: &mut Hc) -> R<String> {
    let compact = hc.on("mdcompact")?;
    let figstd = hc.on("mdfigstd")?;
    if !compact {
        bail!("mdcompact off");
    }
    if src.to_ascii_lowercase().contains("<table") {
        bail!("md-html-table");
    }
    let src2;
    let src = if src.contains('\r') {
        src2 = src.replace("\r\n", "\n");
        &src2
    } else {
        src
    };
    let mut lines: Vec<String> = src.split('\n').map(|s| s.to_string()).collect();
    {
        let mut res: Vec<String> = Vec::with_capacity(lines.len());
        let mut fence = false;
        let mut k = 0;
        while k < lines.len() {
            let ln = &lines[k];
            if (ln.contains("```") || ln.contains("~~~")) && pre!(TX1).m(ln) {
                fence = !fence;
            }
            if !fence
                && k + 1 < lines.len()
                && (lines[k + 1].contains('=') || lines[k + 1].contains("--"))
                && pre!(TX2).f(&lines[k + 1])
                && !is_blank(ln)
                && (k == 0 || is_blank(&lines[k - 1]))
                && !pre!(TX3).m(ln)
                && !ln.contains('|')
                && clen(ln) < 120
            {
                let pre_ = if strip(&lines[k + 1]).starts_with('=') { "# " } else { "## " };
                res.push(format!("{}{}", pre_, strip(ln)));
                k += 2;
                continue;
            }
            res.push(ln.clone());
            k += 1;
        }
        lines = res;
    }
    let mut out: Vec<String> = vec![];
    let mut i = 0;
    let sep = pre!(TX4);
    while i < lines.len() {
        if i + 1 < lines.len() && lines[i].contains('|') && lines[i + 1].contains("--") && sep.m(&lines[i + 1]) {
            let mut rows = vec![lines[i].clone()];
            let mut j = i + 2;
            while j < lines.len() && lines[j].contains('|') && !is_blank(&lines[j]) {
                rows.push(lines[j].clone());
                j += 1;
            }
            let mut h = vec!["<table>".to_string()];
            for r in &rows {
                let t = strip(r).trim_matches('|');
                let cells = split_unescaped_pipe(t);
                let mut s = String::from("<tr>");
                for c in &cells {
                    let c = strip(c);
                    if c.contains('<') || c.contains('&') || c.contains("{{") || c.contains("{%") {
                        bail!("md-table-cell-markup");
                    }
                    s.push_str("<td>");
                    s.push_str(c);
                    s.push_str("</td>");
                }
                s.push_str("</tr>");
                h.push(s);
            }
            h.push("</table>".to_string());
            out.push(h.join("\n"));
            i = j;
            continue;
        }
        out.push(lines[i].clone());
        i += 1;
    }
    let joined = out.join("\n");
    let mut txt = format!("{}\n", strip(&joined));
    txt = html_tables_compact(&txt)?;
    if figstd {
        txt = md_standard(&txt, fmt)?;
    }
    Ok(txt)
}
fn html_tables_compact(txt: &str) -> R<String> {
    if !txt.contains("<table>") {
        return Ok(txt.to_string());
    }
    let lines: Vec<&str> = txt.split('\n').collect();
    let is_fence = |l: &str| {
        let t = l.trim_start_matches([' ', '\t']);
        t.starts_with("```") || t.starts_with("~~~")
    };
    let mut keep = vec![false; lines.len()];
    let mut a = 0;
    while a < lines.len() {
        if is_fence(lines[a]) {
            if let Some(b) = (a + 1..lines.len()).find(|b| is_fence(lines[*b])) {
                for k in a..=b {
                    keep[k] = true;
                }
                a = b + 1;
                continue;
            }
        }
        a += 1;
    }
    let mut out: Vec<String> = vec![];
    let mut k = 0;
    while k < lines.len() {
        if !keep[k] && lines[k].starts_with("<table>") {
            let mut e = k + 1;
            while e < lines.len() && !(lines[e].trim_end_matches([' ', '\t']) == "</table>") {
                e += 1;
            }
            if e >= lines.len() || keep[k..=e].iter().any(|x| *x) {
                bail!("md-table-shape");
            }
            let rows = &lines[k + 1..e];
            let mut block = String::from("<table>");
            for r in rows {
                let inner = r.strip_prefix("<tr>").and_then(|x| x.strip_suffix("</tr>"));
                let inner = match inner {
                    Some(x) => x,
                    None => bail!("md-table-row"),
                };
                block.push_str("\n<tr>");
                for cell in inner.split("</td>").filter(|c| !c.is_empty()) {
                    let c = match cell.strip_prefix("<td>") {
                        Some(c) => c,
                        None => bail!("md-table-cell"),
                    };
                    block.push_str("<td>");
                    block.push_str(&squash_ws(c));
                    block.push_str("</td>");
                }
                block.push_str("</tr>");
            }
            block.push_str("\n</table>");
            out.push(block);
            k = e + 1;
            continue;
        }
        out.push(lines[k].to_string());
        k += 1;
    }
    Ok(out.join("\n"))
}
fn squash_ws(c: &str) -> String {
    let mut s = String::new();
    let mut sp = false;
    for ch in c.chars() {
        if crate::util::is_space(ch) {
            sp = true;
        } else {
            if sp {
                s.push(' ');
            }
            sp = false;
            s.push(ch);
        }
    }
    strip(&s).to_string()
}

fn qattr(v: &str) -> String {
    let ent = pre!(SM4);
    let mut out = String::new();
    let mut pos = 0usize;
    let chars: Vec<char> = v.chars().collect();
    for m in ent.all(v) {
        let seg: String = chars[pos..m.start(0)].iter().collect();
        out.push_str(&seg.replace('&', "&amp;"));
        out.push_str(&m.sl(m.start(0), m.end(0)));
        pos = m.end(0);
    }
    let seg: String = chars[pos..].iter().collect();
    out.push_str(&seg.replace('&', "&amp;"));
    out.replace('"', "&quot;").replace('<', "&lt;").replace('>', "&gt;")
}
fn figure(src: Option<&str>, alt: &str) -> String {
    let s = match src {
        Some(x) if !x.is_empty() => format!(" data-src=\"{}\"", qattr(x)),
        _ => String::new(),
    };
    format!("<figure data-kind=\"image\"{}>{}</figure>", s, strip(&pre!(SM8).sub(" ", alt)))
}
fn av(rx: &super::pyre::Re, attrs: &str) -> Option<String> {
    let m = rx.sc(attrs)?;
    for g in 1..=3 {
        if m.set(g) {
            return Some(m.gs(g));
        }
    }
    None
}
fn fence_open(l: &str) -> Option<String> {
    pre!(SM7).mc(l).map(|m| m.gs(1))
}
fn md_figures(md: &str) -> R<String> {
    let low = md.to_lowercase();
    if !md.contains("![") && !low.contains("<img") && !low.contains("<figure") {
        return Ok(md.to_string());
    }
    let master = pre!(SMMASTER);
    let mut failed: Option<String> = None;
    let failed_cell = std::cell::RefCell::new(None::<String>);
    let rep = |m: &super::pyre::Mt| -> String {
        if m.set(1) {
            return m.sl(m.start(0), m.end(0));
        }
        if m.set(3) {
            let attr = if m.set(4) { m.gs(4) } else { String::new() };
            if pre!(SM2).s(&attr) {
                return m.sl(m.start(0), m.end(0));
            }
            let inner = m.gs(5);
            let im = pre!(SM9).sc(&inner);
            let src = match &im {
                Some(im) => av(&pre!(SMASRC), &im.gs(1)),
                None => av(&pre!(SMADS), &attr),
            };
            let alt = strip(&pre!(SM8).sub(" ", &pre!(SM10).sub(" ", &inner))).to_string();
            return figure(src.as_deref(), &alt);
        }
        if m.set(6) {
            if !m.set(8) {
                *failed_cell.borrow_mut() = Some("md-ref-image".to_string());
                return String::new();
            }
            let mut dest = m.gs(8);
            if dest.starts_with('<') && dest.ends_with('>') && clen(&dest) >= 2 {
                dest = dest.chars().skip(1).take(clen(&dest) - 2).collect();
            }
            let malt = m.gs(7);
            return figure(Some(&dest), &malt);
        }
        if m.set(10) {
            let at = m.gs(11);
            let alt = av(&pre!(SMAALT), &at).unwrap_or_default();
            return figure(av(&pre!(SMASRC), &at).as_deref(), &alt);
        }
        m.sl(m.start(0), m.end(0))
    };
    let mut out: Vec<String> = vec![];
    let mut buf: Vec<&str> = vec![];
    let mut fence: Option<String> = None;
    for line in md.split('\n') {
        let fm = fence_open(line);
        if fence.is_none() && fm.is_some() {
            if !buf.is_empty() {
                out.push(master.sub_fn(&buf.join("\n"), &rep));
            }
            buf.clear();
            let f = fm.unwrap();
            fence = Some(format!("{}", f.chars().next().unwrap()).repeat(clen(&f)));
            out.push(line.to_string());
            continue;
        }
        if let Some(f) = &fence {
            out.push(line.to_string());
            if let Some(fm) = fm {
                if fm.starts_with(f.as_str()) && strip(line) == fm {
                    fence = None;
                }
            }
            continue;
        }
        buf.push(line);
    }
    if !buf.is_empty() {
        out.push(master.sub_fn(&buf.join("\n"), &rep));
    }
    failed = failed.or_else(|| failed_cell.borrow().clone());
    if let Some(f) = failed {
        bail!(f);
    }
    Ok(out.join("\n"))
}
fn add_ids(text: &str, fmt: &str, counters: &mut HashMap<String, i64>) -> String {
    let figre = pre!(SM1);
    figre.sub_fn(text, |m| {
        let mut a = m.gs(1);
        let km = pre!(SM2).sc(&a);
        let kind = match &km {
            Some(k) => k.gs(1),
            None => "image".to_string(),
        };
        let c = counters.entry(kind.clone()).or_insert(0);
        *c += 1;
        let n = *c;
        if km.is_none() {
            a = format!(" data-kind=\"image\"{}", a);
        }
        if pre!(SM3).s(&a) {
            return format!("<figure{}>", a);
        }
        format!("<figure{} data-src=\"{}:{}/{}\">", a.trim_end_matches(crate::util::is_space), fmt, kind, n)
    })
}
fn md_standard(md: &str, fmt: &str) -> R<String> {
    let text = md_figures(md)?;
    let mut counters: HashMap<String, i64> = HashMap::new();
    let mut out: Vec<String> = vec![];
    let mut fence: Option<String> = None;
    let mut buf: Vec<&str> = vec![];
    let flush = |buf: &mut Vec<&str>, out: &mut Vec<String>, counters: &mut HashMap<String, i64>| {
        if !buf.is_empty() {
            out.push(add_ids(&buf.join("\n"), fmt, counters));
            buf.clear();
        }
    };
    for line in text.split('\n') {
        let fm = fence_open(line);
        if fence.is_none() && fm.is_some() {
            flush(&mut buf, &mut out, &mut counters);
            let f = fm.unwrap();
            fence = Some(format!("{}", f.chars().next().unwrap()).repeat(clen(&f)));
            out.push(line.to_string());
            continue;
        }
        if let Some(f) = &fence {
            out.push(line.to_string());
            if let Some(fm) = fm {
                if fm.starts_with(f.as_str()) && strip(line) == fm {
                    fence = None;
                }
            }
            continue;
        }
        buf.push(line);
    }
    flush(&mut buf, &mut out, &mut counters);
    Ok(out.join("\n"))
}

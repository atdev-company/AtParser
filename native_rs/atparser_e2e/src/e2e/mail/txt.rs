// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use super::pats_gen::*;
use super::pystr::*;
use super::{decode, txtstruct};
use crate::bail;
use crate::e2e::read::*;
use crate::tir::ir::*;
use crate::tir::sym::*;
use crate::util::R;

pub fn norm_text(bytes: &[u8], cx_hc: &mut crate::tir::hc::Hc) -> R<String> {
    let t = decode::decode(bytes, None, cx_hc)?;
    if t.contains('\0') {
        bail!("txt-nul");
    }
    let t = if t.contains('\r') { t.replace("\r\n", "\n").replace('\r', "\n") } else { t };
    Ok(t)
}
fn bullet_or_enum(x: &str) -> R<bool> {
    use crate::tir::rx::{is_match, Rx};
    use crate::tir::rxdata as D;
    Ok(is_match(Rx(D::structure::PATS, D::structure::BULLET_RE), x)? || is_match(Rx(D::structure::PATS, D::structure::ENUM_RE), x)?)
}
fn len_lstrip_diff(x: &str) -> i64 {
    (clen(x) - clen(lstrip(x))) as i64
}
pub fn txt_blocks(ir: &mut Ir, text: &str) -> R<(LId, i64)> {
    let mut blocks: Vec<Val> = vec![];
    let mut page: i64 = 1;
    for chunk in text.split("\n\n") {
        let owned;
        let mut chunk = chunk;
        if chunk.contains('\x0c') {
            page += chunk.matches('\x0c').count() as i64;
            owned = chunk.replace('\x0c', "");
            chunk = &owned;
        }
        let lines: Vec<&str> = chunk.split('\n').filter(|ln| !is_blank(ln)).map(|ln| rstrip(ln)).collect();
        if lines.is_empty() {
            continue;
        }
        let mut all_item = lines.len() > 1;
        if all_item {
            for x in &lines {
                if !bullet_or_enum(x)? {
                    all_item = false;
                    break;
                }
            }
        }
        if all_item {
            for x in &lines {
                let lead = len_lstrip_diff(x);
                let st = ir.new_node(vec![]);
                let pi = ir.new_node(vec![(LEFT, Val::Int(lead))]);
                let b = ir.new_node(vec![(T, vstr("p")), (TEXT, vstr(strip(x))), (ROLE, vstr("paragraph")), (STYLE, Val::Node(st)), (PAGE, Val::Int(page)), (PINFO, Val::Node(pi))]);
                blocks.push(Val::Node(b));
            }
            continue;
        }
        let joined = lines.iter().map(|x| strip(x)).collect::<Vec<_>>().join(" ");
        let st = ir.new_node(vec![]);
        let b = ir.new_node(vec![(T, vstr("p")), (TEXT, vstr(&joined)), (ROLE, vstr("paragraph")), (STYLE, Val::Node(st)), (PAGE, Val::Int(page))]);
        blocks.push(Val::Node(b));
    }
    Ok((ir.new_list(blocks), page))
}
pub fn read(cx: &mut ReadCtx) -> R<ReadOut> {
    let bytes = match &cx.bytes {
        Some(b) => b.clone(),
        None => std::rc::Rc::new(std::fs::read(cx.path).map_err(|e| crate::util::Bail(format!("io {}", e)))?),
    };
    let text = norm_text(&bytes, cx.hc)?;
    let mut ir = Ir::new();
    let (bl, page) = txt_blocks(&mut ir, &text)?;
    let mut ro = ReadOut::new(ir, bl);
    ro.meta = vec![
        ("title".into(), Val::None),
        ("author".into(), Val::None),
        ("creation date".into(), Val::None),
        ("modification date".into(), Val::None),
    ];
    ro.n_pages = Some(page);
    ro.cfg = vec![("implicit_headings".into(), Val::Bool(false))];
    if clen(&text) > 3_000_000 {
        return Ok(ro);
    }
    if cx.hc.on("lightmark")? && crate::e2e::md::light::is_light(&text, false)? {
        bail!("txt: another mark-up (lightmark)");
    }
    let md = match txtstruct::txt_to_md(&text)? {
        None => return crate::e2e::md::read_txt_md(cx, &text),
        Some(m) => m,
    };
    if !is_blank(&md) {
        let md = if cx.hc.on("clauselist")? { clause_text(&md)? } else { md };
        ro.md_override = Some(md);
    }
    Ok(ro)
}
pub fn clause_text(md: &str) -> R<String> {
    let has = md.split('\n').any(|l| {
        let t = l.trim_start_matches(' ');
        let sp = l.len() - t.len();
        sp <= 3 && t.chars().next().map_or(false, |c| ('\u{2460}'..='\u{2473}').contains(&c))
    });
    if !has {
        return Ok(md.to_string());
    }
    let md2 = md.replace('\r', "");
    let parts = split_blank(&md2);
    let rx15 = pre!(EM15);
    let bl: Vec<String> = parts
        .into_iter()
        .filter(|b| !is_blank(b))
        .map(|b| b.split('\n').map(|x| rx15.sub("", rstrip(x))).collect::<Vec<_>>().join("\n"))
        .collect();
    let mut pages = std::collections::BTreeMap::new();
    pages.insert(1i64, bl);
    let out = crate::emit::clause_pages_pub(&pages);
    let p1 = out.get(&1).cloned().unwrap_or_default();
    Ok(format!("{}\n", p1.join("\n\n")))
}
fn split_blank(s: &str) -> Vec<String> {
    let rx = pre!(EM14);
    let ms = rx.all(s);
    let mut out = vec![];
    let mut last = 0usize;
    let chars: Vec<char> = s.chars().collect();
    for m in ms {
        out.push(chars[last..m.start(0)].iter().collect::<String>());
        last = m.end(0);
    }
    out.push(chars[last..].iter().collect::<String>());
    out
}

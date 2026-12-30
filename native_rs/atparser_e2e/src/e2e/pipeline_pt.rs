// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use super::chrome::Chrome;
use super::docmeta_e2e;
use super::heading::Stage;
use super::pipeline::*;
use super::read::Passthrough;
use crate::bail;
use crate::emit;
use crate::util::R;
use crate::val::{s as vs, V};
pub fn passthrough(pt: Passthrough, path: &str, fmt: &str, opts: &E2eOpts, warnings: Vec<String>, pagehf_cfg: bool, pagehf_none: bool, metastd: bool, mark: Option<&str>) -> R<E2eOut> {
    let mut pt = pt;
    let bare = pt.md.clone();
    let t0 = std::time::Instant::now();
    if let Some(mode) = mark {
        let kids = pt.json.get("kids").unwrap_or(V::None);
        let parts = super::docmark::of(fmt, &kids, &V::None, mode, None, &mut || Err(crate::util::Bail("docmark: bookname".into())))?;
        let (md, page_md) = super::docmark::put_text(&pt.md, &pt.page_md, &parts)?;
        pt.md = md;
        pt.page_md = page_md;
    }
    super::pdf::prof("t.docmark", t0);
    let mut json = None;
    let mut n_pages = 0i64;
    if opts.want_json {
        let doc = pt.json.with(vec![("format", vs(fmt))]);
        let kids = doc.get("kids").unwrap_or(V::None);
        let np = match doc.get("number of pages") {
            Some(V::Int(i)) => Some(i),
            _ => None,
        };
        n_pages = np.unwrap_or(0);
        let mut chrome = Chrome::default();
        if pagehf_cfg {
            chrome.from_kids(&kids, np)?;
        }
        if std::env::var("ATPARSER_DOCMETA").map_or(true, |v| v != "0") {
            if !metastd {
                bail!("metastd off");
            }
            let t0 = std::time::Instant::now();
            let ch = if pagehf_none { Some(chrome.result()) } else { None };
            let m = docmeta_e2e::extract(path, fmt, &bare, np, ch)?;
            docmeta_e2e::legacy_fill(&doc, &m);
            doc.set("metadata", m);
            super::pdf::prof("t.docmeta", t0);
        }
        let t0 = std::time::Instant::now();
        json = Some(emit::json::dump_plain(&doc)?.into_bytes());
        super::pdf::prof("t.json", t0);
    } else if let Some(V::Int(i)) = pt.json.get("number of pages") {
        n_pages = i;
    }
    let page_md = if opts.want_page_md { Some(pt.page_md.clone()) } else { None };
    Ok(E2eOut { md: pt.md, json, document: None, page_md, fmt: fmt.to_string(), n_pages, heading_stage: Stage::default(), warnings, flags: None, pages: None })
}

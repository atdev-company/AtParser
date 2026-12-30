// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use crate::docx;
use crate::e2e::read::*;
use crate::tir::ir::*;
use crate::util::{Bail, R};
use crate::val::V;

pub const DX_NAMES: [&str; 21] = [
    "anchorabove", "caps", "charttl", "dochf", "dochfend", "docxfloat", "docxscaps", "docxtoclist", "dxemptycol", "dxtail", "fhdr", "lnsplitx", "pgcut25", "pseudofn", "pseudoraise", "sliver24",
    "sliver3", "smallcaps", "tabhdr24", "tabsep24", "pgmerge",
];

fn env_set(k: &str) -> bool {
    std::env::var_os(k).map_or(false, |v| !v.is_empty())
}

fn to_fx(f: &docx::Flags, [hfpage, hiderow, fldbutton, hftab]: [bool; 4]) -> super::fx::docx_fx::Flags {
    super::fx::docx_fx::Flags {
        anchorabove: f.anchorabove, caps: f.caps, charttl: f.charttl, dochf: f.dochf, dochfend: f.dochfend, docxfloat: f.docxfloat, docxscaps: f.docxscaps,
        docxtoclist: f.docxtoclist, dxemptycol: f.dxemptycol, dxtail: f.dxtail, fhdr: f.fhdr, lnsplitx: f.lnsplitx, pgcut25: f.pgcut25, pseudofn: f.pseudofn,
        pseudoraise: f.pseudoraise, sliver24: f.sliver24, sliver3: f.sliver3, smallcaps: f.smallcaps, tabhdr24: f.tabhdr24, tabsep24: f.tabsep24, pgmerge: f.pgmerge,
        legacy: f.legacy, omml: f.omml, mathparen: f.mathparen, mathfn: f.mathfn, hfpage, hiderow, fldbutton, hftab,
    }
}

pub fn flags_from_hc(hc: &mut crate::tir::hc::Hc) -> R<docx::Flags> {
    let mut b = [false; 21];
    for (i, n) in DX_NAMES.iter().enumerate() {
        b[i] = hc.on(n)?;
    }
    Ok(docx::Flags {
        anchorabove: b[0],
        caps: b[1],
        charttl: b[2],
        dochf: b[3],
        dochfend: b[4],
        docxfloat: b[5],
        docxscaps: b[6],
        docxtoclist: b[7],
        dxemptycol: b[8],
        dxtail: b[9],
        fhdr: b[10],
        lnsplitx: b[11],
        pgcut25: b[12],
        pseudofn: b[13],
        pseudoraise: b[14],
        sliver24: b[15],
        sliver3: b[16],
        smallcaps: b[17],
        tabhdr24: b[18],
        tabsep24: b[19],
        pgmerge: b[20],
        legacy: true,
        omml: true,
        mathparen: hc.on("mathparen")?,
        mathfn: hc.on("mathfn")?,
    })
}

fn meta_of(ir: &mut Ir, cv: &mut super::v2ir::V2I, m: &V) -> R<Vec<(String, Val)>> {
    let mut out = vec![];
    match m {
        V::Dict(d) => {
            for (k, v) in d.borrow().iter() {
                out.push((k.to_string(), cv.go(ir, v)?));
            }
            Ok(out)
        }
        _ => Err(Bail("meta type".into())),
    }
}

pub fn read_bytes(raw: &[u8], fl: docx::Flags, more: [bool; 4]) -> R<ReadOut> {
    crate::STASH.with(|s| *s.borrow_mut() = None);
    crate::STYLES_LANG.with(|x| *x.borrow_mut() = (String::new(), None));
    crate::docbuild::LASTERR.with(|l| l.borrow_mut().clear());
    let mut tq = std::time::Instant::now();
    let built = crate::docbuild::build::doc_for_reader(raw);
    let (parts, run_table) = match built {
        Ok(p) => p,
        Err(e) => return Err(Bail(format!("build {:?} {}", e, crate::docbuild::LASTERR.with(|l| l.borrow().clone())))),
    };
    crate::e2e::pipeline::tick(&mut tq, 27);
    docx::TIMES.with(|x| x.borrow_mut().clear());
    let zz = crate::zipr::Zip::from_parts(parts);
    crate::e2e::pipeline::tick(&mut tq, 30);
    let r = super::fx::docx_fx::read_generated(&zz, to_fx(&fl, more), Some(&run_table))?;
    let (rblocks, rmeta, rpages, rwh, rcomments) = (r.blocks, r.meta, r.n_pages, r.page_wh, r.comments);
    crate::e2e::pipeline::tick(&mut tq, 28);
    let mut ir = Ir::new();
    let mut cv = super::v2ir::V2I::new();
    let bl = cv.go(&mut ir, &V::List(std::rc::Rc::new(std::cell::RefCell::new(rblocks))))?;
    let blocks = match bl {
        Val::List(l) => l,
        _ => return Err(Bail("blocks".into())),
    };
    let mut comments = Vec::with_capacity(rcomments.len());
    for c in rcomments.iter() {
        comments.push(cv.go(&mut ir, c)?);
    }
    let meta = meta_of(&mut ir, &mut cv, &rmeta)?;
    let mut ro = ReadOut::new(ir, blocks);
    ro.meta = meta;
    ro.n_pages = Some(rpages);
    ro.page_wh = rwh;
    ro.comments = comments;
    ro.warnings = vec!["native Word reader (doc)".to_string()];
    crate::e2e::pipeline::tick(&mut tq, 29);
    Ok(ro)
}

pub fn read(ctx: &mut ReadCtx) -> R<ReadOut> {
    if crate::util::figvlm_on() || env_set("ATPARSER_DOC_DEVIGN") || env_set("ATPARSER_LEGACY_NATIVE") || std::env::var("ATPARSER_DOC_NATIVE").map_or(false, |v| v == "0") {
        return Err(Bail("doc: env".into()));
    }
    let mut tq = std::time::Instant::now();
    let fl = flags_from_hc(ctx.hc)?;
    let more = [ctx.hc.on("hfpage")?, ctx.hc.on("hiderow")?, ctx.hc.on("fldbutton")?, ctx.hc.on("hftab")?];
    crate::e2e::pipeline::tick(&mut tq, 25);
    let rc;
    let raw: &[u8] = match &ctx.bytes {
        Some(b) => b.as_slice(),
        None => {
            rc = crate::e2e::detect::file_bytes(ctx.path)?;
            &rc
        }
    };
    crate::e2e::pipeline::tick(&mut tq, 26);
    read_bytes(raw, fl, more)
}

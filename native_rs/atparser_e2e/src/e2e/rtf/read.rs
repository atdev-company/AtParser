// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use super::model::Em;
use super::parse::{Flags, Rd};
use super::prep;
use crate::bail;
use crate::e2e::read::*;
use crate::tir::ir::*;
use crate::tir::rx::FxMap;
use crate::util::R;
use std::rc::Rc;

fn flags(hc: &mut crate::tir::hc::Hc) -> R<Flags> {
    Ok(Flags {
        styname2: hc.on("rtfstyname2")?,
        bv: hc.on("rtfbv")?,
        uskip: hc.on("rtfuskip")?,
        star: hc.on("rtfstar")?,
        linkbare: hc.on("rtflinkbare")?,
        chk: hc.on("rtfchk")?,
        eqruby: hc.on("rtfeqruby")?,
        shp: hc.on("rtfshp")?,
        shptxt: hc.on("rtfshptxt")?,
        notepard: hc.on("rtfnotepard")?,
        listtext: hc.on("rtflisttext")?,
        ulhead: hc.on("rtfulhead")?,
        pn: hc.on("rtfpn")?,
        num: hc.on("rtfnum")?,
        pagechrome: hc.on("rtfpagechrome")?,
        sliver: hc.on("rtfsliver")?,
        sliver3: hc.on("rtfsliver3")?,
        slivervm: hc.on("rtfslivervm")?,
        vmdup: hc.on("rtfvmdup")?,
        shade: hc.on("rtfshade")?,
        cellpict: hc.on("rtfcellpict")?,
        figstd: hc.on("figstd")?,
        typedtab: hc.on("rtftypedtab")?,
        marginnum: hc.on("rtfmarginnum")?,
        asciirule: hc.on("rtfasciirule")?,
        styname: hc.on("rtfstyname")?,
        lnsplitx: hc.on("lnsplitx")?,
        encfix: hc.on("encfix")?,
        pseudofn: hc.on("pseudofn")?,
        based: hc.on("rtfbased")?,
        face: hc.on("rtfface")?,
        lead: hc.on("rtflead")?,
        pagecut: hc.on("rtfpagecut")?,
        shprslt: hc.on("rtfshprslt")?,
        ignor: hc.on("rtfignor")?,
        fldbutton: hc.on("fldbutton")?,
    })
}

pub fn read(ctx: &mut ReadCtx) -> R<ReadOut> {
    let data: Rc<Vec<u8>> = match &ctx.bytes {
        Some(b) => b.clone(),
        None => match std::fs::read(ctx.path) {
            Ok(d) => Rc::new(d),
            Err(_) => bail!("io"),
        },
    };
    let fl = flags(ctx.hc)?;
    let hfbody = ctx.hc.on("rtfhfbody")?;
    let bslnl = ctx.hc.on("rtfbslnl")?;
    let mut buf: Option<Vec<u8>> = None;
    if hfbody {
        buf = prep::hoist_heavy_hf(&data);
    }
    let mut eqs: Vec<String> = vec![];
    if prep::has_mmath(buf.as_deref().unwrap_or(&data)) {
        let om = super::omml::Om { mathparen: ctx.hc.on("mathparen")?, mathfn: ctx.hc.on("mathfn")? };
        let (nd, e) = super::math::replace_mmath(buf.as_deref().unwrap_or(&data), &om)?;
        buf = Some(nd);
        eqs = e;
    }
    if bslnl {
        if let Some(v) = prep::bslnl(buf.as_deref().unwrap_or(&data)) {
            buf = Some(v);
        }
    }
    let d: &[u8] = buf.as_deref().unwrap_or(&data);
    let tb = prep::tables(d, ctx.hc.on("rtfstylefs")?, fl.styname2)?;
    let tstyles = if fl.bv { prep::table_styles(d)? } else { FxMap::default() };
    let lists = match prep::list_table(d) {
        Ok(l) => l,
        Err(e) if e.0 == "rtf: list chr() error" => FxMap::default(),
        Err(e) => return Err(e),
    };
    let mut rd = Rd::new(d, fl, tb, tstyles, lists, fl.styname2);
    rd.eqs = eqs;
    rd.run()?;
    let (blocks, page) = rd.finish()?;
    if let Ok(dp) = std::env::var("ATPARSER_RTF_DUMP") {
        let mut o = String::from("[");
        for (i, b) in blocks.iter().enumerate() {
            if i > 0 {
                o.push(',');
            }
            super::model::dump(b, &mut o);
        }
        o.push(']');
        let _ = std::fs::write(dp, o);
    }
    let mut ir = Ir::new();
    let bl = {
        let mut em = Em::new(&mut ir);
        em.list(&blocks)
    };
    let mut out = ReadOut::new(ir, bl);
    out.meta = vec![("title".into(), Val::None), ("author".into(), Val::None), ("creation date".into(), Val::None), ("modification date".into(), Val::None)];
    out.n_pages = Some(page);
    out.no_retry_alt = no_retry_alt(ctx.path, &data);
    Ok(out)
}

fn no_retry_alt(path: &str, data: &[u8]) -> bool {
    let head = &data[..data.len().min(1024)];
    let h64 = &head[..head.len().min(64)];
    if !h64.windows(5).any(|w| w == b"{\\rtf") {
        return false;
    }
    let base = path.rsplit('/').next().unwrap_or(path);
    let ext = match base.rfind('.') {
        Some(i) if i > 0 => base[i + 1..].to_lowercase(),
        _ => String::new(),
    };
    let ext = match ext.as_str() {
        "htm" | "xhtml" => "html",
        "markdown" => "md",
        "jpeg" => "jpg",
        "tiff" => "tif",
        "xlsm" => "xlsx",
        e => e,
    };
    const TEXT: &[&str] = &["html", "md", "txt", "csv", "tsv", "eml"];
    const ZIP: &[&str] = &["docx", "pptx", "xlsx", "odt", "ods", "odp", "ott", "ots", "otp", "epub", "hwpx"];
    const OLE: &[&str] = &["doc", "ppt", "xls", "hwp", "msg"];
    const IMG: &[&str] = &["png", "jpg", "gif", "bmp", "tif", "webp"];
    if ext.is_empty() || ext == "rtf" || TEXT.contains(&ext) {
        return true;
    }
    let plausible = if ext == "pdf" {
        head.windows(4).any(|w| w == b"%PDF")
    } else if ZIP.contains(&ext) {
        head.starts_with(b"PK")
    } else if OLE.contains(&ext) {
        head.starts_with(&[0xD0, 0xCF, 0x11, 0xE0, 0xA1, 0xB1, 0x1A, 0xE1])
    } else if ext == "hwp3" {
        head.starts_with(b"HWP Document File")
    } else if IMG.contains(&ext) {
        head.starts_with(b"\x89PNG") || head.starts_with(b"\xff\xd8\xff") || head.starts_with(b"GIF8") || head.starts_with(b"BM") || head.starts_with(b"II*\x00") || head.starts_with(b"MM\x00*") || (head.len() >= 12 && &head[..4] == b"RIFF" && &head[8..12] == b"WEBP")
    } else {
        false
    };
    !plausible
}

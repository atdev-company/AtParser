// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use super::emlparse::*;
use super::hdrval::*;
use super::pats_gen::*;
use super::pystr::*;
use super::common::{self, Att, Src};
use super::{cs, decode};
use crate::bail;
use crate::e2e::read::*;
use crate::pre;
use crate::tir::hc::Hc;
use crate::tir::ir::*;
use crate::tir::sym::*;
use crate::util::R;

const NESTED_MAIL: [&str; 2] = ["message/rfc822", "message/global"];
fn collect_leaves<'a>(part: &'a Msg, top: bool, alt: bool, out: &mut Vec<(&'a Msg, bool)>) -> R<()> {
    if part.multipart {
        let ct = part.content_type()?;
        if top || !NESTED_MAIL.contains(&ct.as_str()) {
            let a = alt || ct.split('/').nth(1) == Some("alternative");
            for sub in &part.parts {
                collect_leaves(sub, false, a, out)?;
            }
            return Ok(());
        }
    }
    out.push((part, alt));
    Ok(())
}
fn plain_header(part: &Msg, name: &str) -> R<Option<String>> {
    match part.uval(name) {
        None => Ok(None),
        Some(v) => {
            if !v.is_ascii() {
                bail!("mail-header-8bit");
            }
            if v.windows(2).any(|w| w == b"=?") {
                return Ok(Some(sanitize(&unstructured(&v)?)));
            }
            Ok(Some(String::from_utf8_lossy(&v).into_owned()))
        }
    }
}
fn part_bytes(part: &Msg, ctype: &str) -> R<Vec<u8>> {
    if !NESTED_MAIL.contains(&ctype) {
        return part.payload_decoded();
    }
    let cte = plain_header(part, "content-transfer-encoding")?.map(|c| strip(&c).to_ascii_lowercase()).unwrap_or_default();
    if !part.multipart || cte == "base64" || cte == "quoted-printable" {
        bail!("eml-nested-encoded");
    }
    let mut d = Vec::with_capacity(part.raw.len());
    let r = &part.raw;
    let mut i = 0;
    while i < r.len() {
        if r[i] == b'\r' {
            d.push(b'\n');
            if r.get(i + 1) == Some(&b'\n') {
                i += 1;
            }
        } else {
            d.push(r[i]);
        }
        i += 1;
    }
    Ok(d)
}
fn att_src(part: &Msg, ctype: &str, name: &str) -> R<Src> {
    if !NESTED_MAIL.contains(&ctype) && common::IMG_EXT.contains(&common::splitext_lower(name)?.as_str()) && part.surely_nonempty()? {
        return Ok(Src::Picture);
    }
    Ok(Src::Data(part_bytes(part, ctype)?))
}
fn unnamed(part: &Msg, ctype: &str, k: usize) -> R<String> {
    if NESTED_MAIL.contains(&ctype) {
        let subj = match part.parts.first() {
            Some(sub) => plain_header(sub, "subject")?.unwrap_or_default(),
            None => String::new(),
        };
        let subj = common::rx("[\\\\/:*?\"<>|\\r\\n]+", 0).sub(" ", strip(&subj));
        let cut: String = strip(&subj).chars().take(60).collect();
        return Ok(format!("{}.eml", if cut.is_empty() { "message" } else { &cut }));
    }
    let ext = match ctype {
        "image/png" => ".png",
        "image/jpeg" => ".jpg",
        "image/gif" => ".gif",
        "image/bmp" => ".bmp",
        "image/tiff" => ".tiff",
        "image/svg+xml" => ".svg",
        "image/webp" => ".webp",
        "image/jpg" | "image/pjpeg" | "image/x-png" | "image/x-emf" | "image/x-wmf" | "image/x-ms-bmp" => "",
        _ => bail!("eml-guess-extension"),
    };
    let cid = match plain_header(part, "content-id")? {
        Some(c) => common::norm_cid(&c)?,
        None => Default::default(),
    };
    if !cid.is_empty() {
        let loc = cid.split('@').next().unwrap_or("");
        if !loc.is_empty() && common::rx("[\\w.\\- ]{1,80}", 0).f(loc) {
            return Ok(if common::IMG_EXT.contains(&common::splitext_lower(loc)?.as_str()) || ext.is_empty() { loc.to_string() } else { format!("{}{}", loc, ext) });
        }
    }
    Ok(if k != 0 { format!("attachment{}{}", k, ext) } else { format!("attachment{}", ext) })
}
fn decode_body(content: &[u8], hint: Option<&str>, hc: &mut Hc) -> R<String> {
    decode::decode(content, hint, hc)
}

fn legacy_addr(raw: &[u8]) -> R<Option<String>> {
    let has_ew = raw.windows(2).any(|w| w == b"=?");
    if (!raw.contains(&b'(') && !has_ew) || raw.contains(&b'<') {
        return Ok(None);
    }
    if !raw.is_ascii() {
        bail!("mail-legacy-addr");
    }
    let s = std::str::from_utf8(raw).unwrap();
    let flat = pre!(ML18).sub(" ", s);
    let dec = strip(&decode_header_str(&flat)?).to_string();
    if pre!(ML19).f(&dec) && !dec.contains('<') {
        return Ok(Some(dec));
    }
    Ok(None)
}
fn hv(m: &Msg, n: &str, hint: Option<&str>, hc: &mut Hc) -> R<String> {
    let h = match m.get(n) {
        None => return Ok(String::new()),
        Some(h) => h,
    };
    let ascii = h.val.is_ascii();
    if matches!(n, "from" | "to" | "cc") {
        if !ascii && h.val.contains(&b'(') {
            bail!("mail-legacy-addr-8bit");
        }
        if let Some(d) = legacy_addr(&h.val)? {
            return Ok(d);
        }
    }
    if !ascii && std::str::from_utf8(&h.val).is_err() {
        let t = decode::decode(&h.val, hint, hc)?;
        if t.contains("=?") {
            return decode_header_str(&t);
        }
        return Ok(t);
    }
    let u = unfold(&h.val);
    let v: String = (|| -> R<String> { match n {
        "subject" => Ok(sanitize(&unstructured(&u)?)),
        "from" | "to" | "cc" => address_list(&u),
        "date" => {
            if !u.is_ascii() {
                bail!("date-nonascii");
            }
            date_header(std::str::from_utf8(&u).unwrap())
        }
        _ => bail!("hv-name"),
    } })().map_err(|e| crate::util::Bail(format!("{} [{}: {}]", e.0, n, String::from_utf8_lossy(&u).chars().take(70).collect::<String>())))?;
    if v.contains('\u{fffd}') {
        bail!("mail-fffd");
    }
    Ok(v)
}
pub fn read(cx: &mut ReadCtx) -> R<ReadOut> {
    let bytes = match &cx.bytes {
        Some(b) => b.clone(),
        None => std::rc::Rc::new(std::fs::read(cx.path).map_err(|e| crate::util::Bail(format!("io {}", e)))?),
    };
    read_depth(&bytes, 0, cx.hc)
}
pub fn read_depth(bytes: &[u8], depth: usize, hc: &mut Hc) -> R<ReadOut> {
    struct C<'a> {
        hc: &'a mut Hc,
    }
    let mut cxs = C { hc };
    let cx = &mut cxs;
    let msg = parse(bytes)?;
    common::check_env()?;
    if !cx.hc.on("encfix")? {
        bail!("encfix off");
    }
    let mut parts: Vec<&Msg> = vec![];
    msg.walk(&mut parts);
    let mut hint: Option<String> = None;
    for p in &parts {
        if !p.multipart && p.maintype()? == "text" {
            if let Some(c) = p.ct_param("charset")? {
                if !c.is_empty() {
                    hint = Some(c.to_ascii_lowercase());
                    break;
                }
            }
        }
    }
    let mut html: Option<String> = None;
    let mut text: Option<String> = None;
    let mut atts: Vec<Att> = vec![];
    let mut leaves: Vec<(&Msg, bool)> = vec![];
    collect_leaves(&msg, true, false, &mut leaves)?;
    for (part, in_alt) in leaves {
        let disp = part.disposition()?;
        let ctype = part.content_type()?;
        let fname = part.filename()?.filter(|f| !f.is_empty());
        let nested = NESTED_MAIL.contains(&ctype.as_str());
        if nested || disp.as_deref() == Some("attachment") || (fname.is_some() && disp.as_deref() != Some("inline")) {
            if fname.as_deref().map_or(false, |f| f.contains('\u{fffd}')) {
                bail!("mail-fname-fffd");
            }
            let name = match fname {
                Some(f) => f,
                None if nested => unnamed(part, &ctype, 0)?,
                None => "attachment".to_string(),
            };
            let src = att_src(part, &ctype, &name)?;
            atts.push(Att { name, src, cid: plain_header(part, "content-id")?, loc: plain_header(part, "content-location")?, mail: nested });
            continue;
        }
        if ctype != "text/html" && ctype != "text/plain" && fname.is_none() {
            if ctype.starts_with("image/") {
                if let Some(cid) = plain_header(part, "content-id")?.filter(|c| !c.is_empty()) {
                    let name = unnamed(part, &ctype, atts.len() + 1)?;
                    let src = att_src(part, &ctype, &name)?;
                    if !matches!(&src, Src::Data(d) if d.is_empty()) {
                        atts.push(Att { name, src, cid: Some(cid), loc: plain_header(part, "content-location")?, mail: false });
                    }
                }
            }
            continue;
        }
        let main = ctype.split('/').next().unwrap();
        let mut body: Option<String> = None;
        match main {
            "text" => {
                let ctp = part.ct_params()?;
                let charset = ctp.as_ref().and_then(|c| c.param("charset")).unwrap_or_else(|| "ASCII".to_string());
                let content = part.payload_decoded()?;
                match cs::lookup_full(&charset) {
                    cs::Look::Known(c) => {
                        let mut b = cs::decode_replace(c, &content)?;
                        if (ctype == "text/plain" || ctype == "text/html") && b.contains('\u{fffd}') {
                            let hint = ctp.as_ref().and_then(|c| c.param("charset")).map(|c| c.to_ascii_lowercase());
                            b = decode_body(&content, hint.as_deref(), cx.hc)?;
                        }
                        body = Some(b);
                    }
                    cs::Look::Unknown => {
                        let hint = ctp.as_ref().and_then(|c| c.param("charset")).map(|c| c.to_ascii_lowercase());
                        body = Some(decode_body(&content, hint.as_deref(), cx.hc)?);
                    }
                    cs::Look::Other => bail!("eml-charset-other"),
                }
            }
            "image" | "audio" | "video" | "application" | "multipart" => {}
            _ => bail!("eml-maintype"),
        }
        if ctype == "text/html" && html.is_none() {
            html = body;
        } else if ctype == "text/plain" && text.is_none() {
            text = body;
        } else if ctype == "text/plain" && !in_alt && html.is_none() && body.as_deref().map_or(false, |b| !is_blank(b)) {
            let t = text.get_or_insert_with(String::new);
            t.push_str("\n\n");
            t.push_str(body.as_deref().unwrap_or(""));
        } else if ctype != "text/html" && ctype != "text/plain" && fname.is_some() {
            let name = fname.unwrap();
            let src = att_src(part, &ctype, &name)?;
            atts.push(Att { name, src, cid: plain_header(part, "content-id")?, loc: plain_header(part, "content-location")?, mail: false });
        }
    }
    let subject = hv(&msg, "subject", hint.as_deref(), cx.hc)?;
    let from = hv(&msg, "from", hint.as_deref(), cx.hc)?;
    let to = hv(&msg, "to", hint.as_deref(), cx.hc)?;
    let cc = hv(&msg, "cc", hint.as_deref(), cx.hc)?;
    let date = hv(&msg, "date", hint.as_deref(), cx.hc)?;
    let mut ir = Ir::new();
    let body = common::body_blocks(&mut ir, html.as_deref(), text.as_deref().unwrap_or(""), cx.hc)?;
    if html.as_deref().map_or(false, |h| !h.is_empty()) && cx.hc.on("mailhead")? {
        bail!("mailhead");
    }
    let fields = [from.as_str(), to.as_str(), cc.as_str(), date.as_str()];
    let hdr = common::hdr_blocks(&mut ir, &subject, fields);
    let mut blocks = common::join_header(&ir, hdr, body, &subject, fields)?;
    let mut chrome = vec![];
    let refs = common::html_cid_refs(html.as_deref())?;
    common::attachments(&mut ir, &mut blocks, atts, depth, &refs, cx.hc, &mut chrome, None)?;
    common::set_pages(&mut ir, &blocks, cx.hc)?;
    let bl = ir.new_list(blocks.into_iter().map(Val::Node).collect());
    let mut ro = ReadOut::new(ir, bl);
    ro.chrome = chrome;
    let nz = |s: &str| if s.is_empty() { Val::None } else { vstr(s) };
    ro.meta = vec![("title".into(), nz(&subject)), ("author".into(), nz(&from)), ("creation date".into(), nz(&date)), ("modification date".into(), Val::None)];
    ro.n_pages = Some(1);
    ro.cfg = vec![("implicit_headings".into(), Val::Bool(false))];
    Ok(ro)
}

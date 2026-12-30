// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
pub mod gongmun;
pub mod pdfium;
pub mod prefetch;

use crate::pdf2::{doc_main, geom};
use crate::pdf4::e2e_glue;
use crate::pdf4::meta::MV;
use crate::val::V;
use pyo3::prelude::*;
use std::cell::Cell;
use std::collections::{BTreeSet, HashMap};
use std::rc::Rc;

pub type Res<T> = Result<T, String>;

pub struct E2ePdfCfg {
    fl: HashMap<String, bool>,
    flx: HashMap<String, bool>,
    rsd: HashMap<String, bool>,
    f163: HashMap<String, bool>,
    bullet: String,
    jamo: bool,
    list_pat: String,
    cmap_dir: String,
    pdfium_path: String,
    gongmun: bool,
    forms: bool,
    actualtext: bool,
    typeset: (bool, bool, bool),
}

const HC: &[&str] = &["pdfaxislabel","pdfboxhead","pdfcapsub","pdfchromebody","pdfclause","pdfclauseitem","pdfcompact","pdfcontmerge","pdfcontpage","pdfcontrow","pdfcontweak","pdfdeepind","pdfdropguard","pdffigtext","pdfheadcont","pdficonfig","pdfinvtitle","pdfitlabel","pdfitlevel","pdfitshort","pdflabelbody","pdflabelcluster","pdflabelform","pdflabelindent","pdfladder","pdfladdercarry","pdfladderlow","pdfladderpara","pdfleadbold","pdfleafrun","pdflistglyph2","pdflisthan","pdflonehead","pdfnoteflat","pdfparts","pdfrepair","pdfroman","pdfrunparent","pdfsecrun","pdfsmallbold","pdfsubhead","pdftitleright","pdftitlerun","pdftocmulti","pdfunifloor","pdfunit","pdfvalueline","pdfvarytitle","pdfgluemark","pdfnotepar","pdfrunin","pdfsigline","pdfbulind","pdfrestart1","pdftitleroot","pdfhalfpt","pdfjosa","pdfromanpar","pdftitlecell","pdflistx","pdfcheckbox","pdfobullet","pdfissuer","pdflabelpair","pdftabcap","pdfnohead","pdfchrome2","pdfchrome1","pdffragkids","pdfcarryx","pdfcjkitem","pdfletsub","pdfoffmargin","pdfleadlabel","pdfeqline","pdfcarryitem","pdfolonce","pdfcaphead","pdfbandcell","pdfrowjoin","pdfsubtitle","pdfheadless","pdfstarnote","pdfdotwrap","pdfinlinenum","pdfrunhead","pdfleader","pdftitlenum","pdfbanner","pdfendhead","pdfcarryfig"];
const HC163: &[&str] = &["pdfboxcol","pdfdecattach","pdfhsplit","pdfletterinit","pdflistglyph2","pdflistwrap","pdfroman","pdfwrapstack","pdfhangwrap","pdfcolover","pdfkvline","pdfgutter","pdfsidefig","pdfcolright","pdfcollist","pdfreadon","pdftextgrid","pdfcoljoin","pdftitlenum","pdfstamp"];
const PREFETCH: bool = false;
const HCX: &[&str] = &["pdfcards","pdfmarkcol","pdfmarkdec","pdfvecbullet","pdfwraprow","pdfvecbullet2","pdfrunin","pdffnote","pdfgutter","pdfbandtab","pdfgrid","pdfruletop","pdftabtail","pdfstemv","pdfwordgap","pdfbandcell","pdfheadband","pdfheadless","pdfsidecol","pdfdotwrap","pdfeqtable","pdfbasebox","pdfgrouprows","pdftextgrid","pdfscripts","pdfrange","pdftocform","pdfshadow","pdfrowsplit","pdffigrow"];

static PATHS: std::sync::RwLock<(String, String)> = std::sync::RwLock::new((String::new(), String::new()));
#[pyfunction]
pub fn e2e_pdf_set_paths(cmap: &str, pdfium: &str) {
    *PATHS.write().unwrap_or_else(|e| e.into_inner()) = (cmap.to_owned(), pdfium.to_owned());
}

pub fn build_cfg(hc: &mut crate::tir::hc::Hc) -> crate::util::R<E2ePdfCfg> {
    let mut bullet = String::from("•·∙●○◦▪▫■□◆◇▶▷►‣⁃–※✓✔➢➤◎◉★☆☐☑☒▸▹▻➔➜➞❖◈◼◻❑-*");
    let tail2 = |b: &str| -> (String, String) { let n = b.chars().count(); (b.chars().take(n - 2).collect(), b.chars().skip(n - 2).collect()) };
    if hc.on("pdflistglyph")? {
        let (h, t) = tail2(&bullet);
        bullet = format!("{}❍❏❐❒▣◽◾{}", h, t);
    }
    let jamo = hc.on("pdflistjamo")?;
    if jamo {
        let (h, t) = tail2(&bullet);
        bullet = format!("{}ㅇ{}", h, t);
    }
    if hc.on("pdflistglyph3")? {
        let (h, t) = tail2(&bullet);
        bullet = format!("{}\u{30fb}\u{318d}\u{2027}\u{2981}\u{26ab}\u{2b24}\u{25ef}\u{2218}{}", h, t);
    }
    let esc: String = bullet.chars().map(|c| if "\\]^-[".contains(c) || c == '\\' { format!("\\{}", c) } else { c.to_string() }).collect();
    let mut pat = format!(r"^\s*([{}](?=\s|[^\s\-*])|\d{{1,2}}[.)](?=\s|[^\d.,])|\(\d{{1,2}}\)|[①-⑳㉑-㉟㊱-㊿]|[㉠-㉿]|[⑴-⒇]|[가나다라마바사아자차카타파하][.)](?=\s)|\([가나다라마바사아자차카타파하]\)|[a-zA-Z][.)](?=\s)|(?:ii|iii|iv|vi|vii|viii|ix|xi|xii)[.)](?=\s)|\([a-zA-Z]\)|\((?:ii|iii|iv|vi|vii|viii|ix)\)|[ⅰ-ⅿⅠ-Ⅿ][.)]?(?=\s))", esc);
    if !hc.on("pdfroman")? {
        pat = pat.replace(r"|(?:ii|iii|iv|vi|vii|viii|ix|xi|xii)[.)](?=\s)", "");
    }
    if !hc.on("pdfromanpar")? {
        pat = pat.replace(r"|\((?:ii|iii|iv|vi|vii|viii|ix)\)", "");
    }
    let mut fl = HashMap::new();
    for k in ["pdfgluemark", "pdfradical"] { fl.insert(k.to_string(), hc.on(k)?); }
    fl.insert("pdfstrayspace".to_string(), hc.on("pdfstrayspace")?);
    fl.insert("pdfcidbullet".to_string(), hc.on("pdfcidbullet")?);
    let mut flx = HashMap::new();
    for k in HCX { flx.insert(k.to_string(), hc.on(k)?); }
    flx.insert("pdffieldrows".to_string(), hc.on("pdffieldrows")?);
    let mut rsd = HashMap::new();
    for k in HC { rsd.insert(k.to_string(), hc.on(k)?); }
    let mut f163 = HashMap::new();
    for k in HC163 { f163.insert(k.to_string(), hc.on(k)?); }
    let (cmap_dir, pdfium_path) = PATHS.read().unwrap_or_else(|e| e.into_inner()).clone();
    Ok(E2ePdfCfg { fl, flx, rsd, f163, bullet, jamo, list_pat: pat, cmap_dir, pdfium_path, gongmun: hc.on("pdfgongmun")?, forms: hc.on("pdfforms")?, actualtext: hc.on("pdfactualtext")?, typeset: (hc.on("pdfsmallcaps")?, hc.on("pdfmarkgap")?, hc.on("pdfscriptface")?) })
}

pub fn reader(ctx: &mut crate::e2e::ReadCtx) -> crate::util::R<crate::e2e::ReadOut> {
    use crate::util::Bail;
    let env = |k: &str| std::env::var(k).ok();
    if env("ATPARSER_PDF_ROUTE").map_or(false, |v| v != "embedded") || crate::util::figvlm_on()
        || env("ATPARSER_USE_VLM").map_or(false, |v| matches!(v.trim().to_lowercase().as_str(), "1" | "true" | "yes" | "on"))
        || ctx.cfg_user.truthy("use_vlm") || ctx.cfg_user.get("pdf_route").is_some() {
        return Err(Bail("pdf: non-default route".into()));
    }
    let cfg = build_cfg(ctx.hc)?;
    let input = crate::e2e::detect::file_bytes(ctx.path)?;
    let r = read_cached(ctx.path, &cfg, true, Some(input)).map_err(|e| Bail(format!("pdf: {}", e)))?;
    if !r.md.chars().any(|c| !crate::util::is_space(c)) {
        return Err(Bail("pdf: empty".into()));
    }
    let mut ir = crate::tir::ir::Ir::new();
    let blocks = ir.new_list(vec![]);
    let mut ro = crate::e2e::ReadOut::new(ir, blocks);
    ro.n_pages = Some(r.n_pages);
    ro.warnings = vec!["parsed by the built-in PDF parser".to_string()];
    let info = crate::val::dict(vec![("route", crate::val::s("embedded")), ("use_vlm", V::Bool(false))]);
    ro.passthrough = Some(crate::e2e::Passthrough { md: r.md, page_md: r.page_md, json: r.doc, info, route: "embedded".into() });
    Ok(ro)
}

pub struct PdfRead {
    pub doc: V,
    pub md: String,
    pub page_md: String,
    pub n_pages: i64,
}

fn mv_scalar(m: &[(String, MV)], key: &str) -> Res<V> {
    match m.iter().rev().find(|(k, _)| k == key).map(|(_, v)| v) {
        None | Some(MV::Null) => Ok(V::None),
        Some(MV::Bool(b)) => Ok(V::Bool(*b)),
        Some(MV::Int(i)) => Ok(V::Int(*i)),
        Some(MV::Str(s)) => Ok(crate::val::s(s)),
        Some(_) => Err("metadata value type".into()),
    }
}

fn text_roundtrip(s: &str) -> String {
    if s.contains('\r') {
        s.replace("\r\n", "\n").replace('\r', "\n")
    } else {
        s.to_string()
    }
}

fn doc_md(page_mds_x: &[(i64, String)]) -> String {
    let mut out = String::new();
    let mut first = true;
    for (_, m) in page_mds_x {
        if m.is_empty() {
            continue;
        }
        if !first {
            out.push_str("\n\n");
        }
        first = false;
        out.push_str(m);
    }
    out.push('\n');
    out
}

fn page_md_text(page_mds: &[(i64, String)], soft: &BTreeSet<i64>) -> String {
    let mut out = String::new();
    for (i, (p, m)) in page_mds.iter().enumerate() {
        if i > 0 {
            out.push_str(if soft.contains(p) { "\n" } else { "\n\n" });
        }
        out.push_str(&format!("<!-- page {} -->\n{}", p, m));
    }
    out.push('\n');
    out
}

static DAEMON: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
#[pyfunction]
pub fn e2e_pdf_set_daemon(on: bool) {
    DAEMON.store(on, std::sync::atomic::Ordering::Relaxed);
}

static CAPTURE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
thread_local! {
    static CAPTURED: std::cell::RefCell<Vec<Py<PyAny>>> = std::cell::RefCell::new(Vec::new());
}
#[pyfunction]
pub fn e2e_pdf_capture(on: bool) {
    CAPTURE.store(on, std::sync::atomic::Ordering::Relaxed);
}
#[pyfunction]
pub fn e2e_pdf_captured() -> Vec<Py<PyAny>> {
    CAPTURED.with(|c| c.borrow_mut().drain(..).collect())
}
fn capture(pages: &[V]) {
    Python::attach(|py| {
        let mut memo = HashMap::new();
        for p in pages {
            if let Ok(o) = crate::to_py(py, p, &mut memo) {
                CAPTURED.with(|c| c.borrow_mut().push(o.unbind()));
            }
        }
    })
}

thread_local! {
    pub static PROF: std::cell::RefCell<Vec<(&'static str, f64)>> = std::cell::RefCell::new(Vec::new());
}
static PROFILING: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
pub fn prof(k: &'static str, t: std::time::Instant) {
    if !PROFILING.load(std::sync::atomic::Ordering::Relaxed) {
        return;
    }
    PROF.with(|p| p.borrow_mut().push((k, t.elapsed().as_secs_f64() * 1000.0)));
}
#[pyfunction]
pub fn e2e_pdf_prof() -> Vec<(String, f64)> {
    PROFILING.store(true, std::sync::atomic::Ordering::Relaxed);
    PROF.with(|p| p.borrow_mut().drain(..).map(|(k, v)| (k.to_string(), v)).collect())
}
pub fn read(path: &str, cfg: &E2ePdfCfg, gm: bool) -> Res<PdfRead> {
    read_cached(path, cfg, gm, None)
}
fn read_cached(path: &str, cfg: &E2ePdfCfg, gm: bool, bytes: Option<std::rc::Rc<Vec<u8>>>) -> Res<PdfRead> {
    let t0 = std::time::Instant::now();
    let data = match bytes {
        Some(d) => d,
        None => std::rc::Rc::new(std::fs::read(path).map_err(|e| format!("read: {}", e))?),
    };
    if !data.starts_with(b"%PDF") {
        return Err("not %PDF".into());
    }
    let lib = pdfium::lib(&cfg.pdfium_path).ok_or("pdfium")?;
    pdfium::prime(lib);
    prof("read+prime", t0);
    let t0 = std::time::Instant::now();
    if cfg.forms && crate::e2e::pdfglue::forms::has_forms(&cfg.pdfium_path, &data) {
        return Err("form fields".into());
    }
    prof("forms", t0);
    let t0 = std::time::Instant::now();
    let ctx = e2e_glue::open_bytes(data, &cfg.cmap_dir, lib).map_err(|e| format!("open: {:?}", e))?;
    prof("open", t0);
    let t0 = std::time::Instant::now();
    if ctx.encrypted() {
        return Err("encrypted".into());
    }
    ctx.workers.set(if DAEMON.load(std::sync::atomic::Ordering::Relaxed) { 1 } else { 2 });
    if cfg.actualtext {
        ctx.set_actualtext();
    }
    let meta = ctx.metadata().map_err(|e| format!("metadata: {:?}", e))?;
    let (author, title, cdate, mdate) = (mv_scalar(&meta, "Author")?, mv_scalar(&meta, "Title")?, mv_scalar(&meta, "CreationDate")?, mv_scalar(&meta, "ModDate")?);
    let outline = ctx.outline().map_err(|e| format!("outline: {:?}", e))?;
    let n = ctx.npages();
    if n == 0 {
        return Err("no pages (python rescans the xref)".into());
    }
    prof("meta", t0);
    let t0 = std::time::Instant::now();
    let bail = Cell::new(false);
    let mut pages: Vec<V> = Vec::with_capacity(n);
    let w = 3usize;
    let mut preps: std::collections::VecDeque<e2e_glue::Prep> = std::collections::VecDeque::new();
    let mut next = 0usize;
    let res: Res<()> = (|| {
        for i in 0..n {
            while next < n && next < i + w {
                preps.push_back(ctx.prepare(next, PREFETCH, cfg.flx.get("pdfbasebox").copied().unwrap_or(false), cfg.flx.get("pdfstemv").copied().unwrap_or(true)).map_err(|e| format!("page {}: {:?}", next + 1, e))?);
                next += 1;
            }
            let p = preps.pop_front().unwrap();
            let v = ctx.finish(p, cfg.fl.clone(), cfg.flx.clone(), &cfg.bullet, cfg.jamo, &cfg.list_pat, cfg.typeset, &bail).map_err(|e| format!("page {}: {:?}", i + 1, e))?;
            pages.push(v);
        }
        Ok(())
    })();
    ctx.end();
    res?;
    prof("pages", t0);
    let t0 = std::time::Instant::now();
    let iconfig_area: f64 = match std::env::var("ATPARSER_ICONFIG_AREA") {
        Ok(s) => s.trim().parse::<f64>().map_err(|_| "ATPARSER_ICONFIG_AREA")?,
        Err(_) => 0.01,
    };
    if CAPTURE.load(std::sync::atomic::Ordering::Relaxed) {
        capture(&pages);
    }
    let figvlm = crate::util::figvlm_on();
    let out = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        geom::set_cfg(cfg.rsd.clone(), cfg.f163.clone(), cfg.bullet.clone(), cfg.jamo, &cfg.list_pat);
        doc_main::build(doc_main::Inp { raw: pages, n: n as i64, file_name: std::path::Path::new(path).file_name().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default(), outline, iconfig_area, figvlm })
    }))
    .map_err(|_| "doc stage panic".to_string())?;
    prof("docstage", t0);
    let t0 = std::time::Instant::now();
    let d = out.doc;
    d.set("author", author);
    d.set("title", title);
    d.set("creation date", cdate);
    d.set("modification date", mdate);
    let mut md = text_roundtrip(&doc_md(&out.page_mds_x));
    let mut page_md = text_roundtrip(&page_md_text(&out.page_mds, &out.soft));
    if gm && cfg.gongmun {
        md = gongmun::gongmun(&md);
        page_md = gongmun::gongmun(&page_md);
    }
    prof("md", t0);
    Ok(PdfRead { doc: d, md, page_md, n_pages: n as i64 })
}

thread_local! {
    static LAST: std::cell::RefCell<String> = std::cell::RefCell::new(String::new());
}

#[pyfunction]
pub fn e2e_jpeg_blank(raw: &[u8]) -> (Option<bool>, String) {
    match crate::pdf4::jpegprobe::jpeg_blank(raw) {
        Ok(b) => (Some(b), String::new()),
        Err(e) => (None, e),
    }
}
#[pyfunction]
pub fn e2e_crypt_selftest() -> (Vec<u8>, Vec<u8>, Vec<u8>, Vec<u8>, Vec<u8>) {
    crate::pdf4::crypt::hashes_selftest()
}
pub fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(e2e_jpeg_blank, m)?)?;
    m.add_function(wrap_pyfunction!(e2e_crypt_selftest, m)?)?;
    m.add_function(wrap_pyfunction!(e2e_pdf_set_paths, m)?)?;
    m.add_function(wrap_pyfunction!(e2e_pdf_prof, m)?)?;
    m.add_function(wrap_pyfunction!(e2e_pdf_capture, m)?)?;
    m.add_function(wrap_pyfunction!(e2e_pdf_set_daemon, m)?)?;
    m.add_function(wrap_pyfunction!(e2e_pdf_captured, m)?)?;
    Ok(())
}

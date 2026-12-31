// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use super::chrome::Chrome;
use super::docmeta_e2e;
use super::heading;
use super::pre;
use super::pre_fn;
use super::read::*;
use super::tail;
use crate::bail;
use crate::emit;
use crate::tir::api::Cx;
use crate::tir::f7_infer;
use crate::tir::hc::{Hc, HcNat};
use crate::tir::ir::*;
use crate::tir::sym::*;
use crate::util::{Bail, R};
use crate::val::{dict, s as vs, V};
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

pub struct E2eOpts {
    pub want_json: bool,
    pub want_page_md: bool,
    pub cfg_user: UserCfg,
    pub use_vlm: Option<bool>,
    pub prev_fmt: Option<String>,
}
pub struct E2eOut {
    pub md: String,
    pub json: Option<Vec<u8>>,
    pub document: Option<pyo3::Py<pyo3::PyAny>>,
    pub page_md: Option<String>,
    pub fmt: String,
    pub n_pages: i64,
    pub heading_stage: heading::Stage,
    pub warnings: Vec<String>,
    pub flags: Option<ModFlags>,
    pub pages: Option<Vec<(i64, String)>>,
}
#[derive(Clone, Debug)]
pub struct ModFlags {
    pub fmt: Option<String>,
    pub ts24: bool,
    pub odtsep: bool,
    pub ts: bool,
    pub hm2: bool,
    pub co: bool,
    pub faq: bool,
    pub att_bare: bool,
    pub puanum_hwpfam: Option<(bool, bool)>,
}
thread_local! {
    pub static TIMES: RefCell<[f64; 40]> = RefCell::new([0.0; 40]);
}
pub fn tick(t: &mut std::time::Instant, i: usize) {
    let n = std::time::Instant::now();
    TIMES.with(|x| x.borrow_mut()[i] += (n - *t).as_secs_f64());
    *t = n;
}
pub enum E2e {
    Done(E2eOut),
    Bail(String),
}

type Tables = (crate::tir::rx::FxMap<String, bool>, crate::tir::rx::FxMap<String, Vec<String>>);
static TABLES: std::sync::RwLock<Option<Tables>> = std::sync::RwLock::new(None);
static TABLES_VER: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
thread_local! {
    static NAT_CACHE: RefCell<Option<(u64, Option<String>, Rc<HcNat>)>> = RefCell::new(None);
}
pub fn set_tables(tab: HashMap<String, bool>, off: HashMap<String, Vec<String>>) {
    TABLES_VER.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
    *TABLES.write().unwrap() = Some((tab.into_iter().collect(), off.into_iter().collect()));
}
pub fn nat_pub() -> R<Rc<HcNat>> {
    nat()
}
pub(crate) fn nat() -> R<Rc<HcNat>> {
    let envs = std::env::var("ATPARSER_HCONV").ok();
    let ver = TABLES_VER.load(std::sync::atomic::Ordering::SeqCst);
    if let Some(n) = NAT_CACHE.with(|c| c.borrow().as_ref().filter(|e| e.0 == ver && e.1 == envs).map(|e| e.2.clone())) {
        return Ok(n);
    }
    let (tab, off) = TABLES.read().unwrap().clone().ok_or_else(|| Bail("hconv tables not installed".into()))?;
    let env: Vec<String> = match &envs {
        Some(e) => e.split(',').map(|t| t.trim().to_string()).collect(),
        None => vec![],
    };
    let n = Rc::new(HcNat { tab, fmt_off: off, env, resolved: Default::default() });
    NAT_CACHE.with(|c| *c.borrow_mut() = Some((ver, envs, n.clone())));
    Ok(n)
}
fn truthy_cv(v: &CfgVal) -> bool {
    match v {
        CfgVal::None => false,
        CfgVal::Bool(b) => *b,
        CfgVal::Int(i) => *i != 0,
        CfgVal::Float(f) => *f != 0.0,
        CfgVal::Str(s) => !s.is_empty(),
    }
}
pub fn cv_val(v: &CfgVal) -> Val {
    match v {
        CfgVal::None => Val::None,
        CfgVal::Bool(b) => Val::Bool(*b),
        CfgVal::Int(i) => Val::Int(*i),
        CfgVal::Float(f) => Val::Float(*f),
        CfgVal::Str(s) => vstr(s),
    }
}
fn hc_over(items: &[(String, Option<bool>)]) -> HashMap<String, bool> {
    let mut m = HashMap::new();
    for (k, v) in items {
        if let (Some(n), Some(b)) = (k.strip_prefix("hc_"), v) {
            m.insert(n.to_string(), *b);
        }
    }
    m
}
const SEMANTIC_OUTLINE: &[&str] = &["html", "eml", "msg", "epub", "md", "txt", "pptx", "ppt", "odp"];
const SLIDES_FMTS: &[&str] = &["pptx", "ppt", "odp", "xlsx", "xls", "ods", "csv"];

fn has_text(ir: &Ir, v: &Val, depth: u32) -> R<bool> {
    if depth > 300 {
        bail!("deep");
    }
    Ok(match v {
        Val::Node(n) => {
            for (k, x) in &ir.nodes[*n as usize].items {
                if *k == TEXT {
                    if let Val::Str(s) = x {
                        if s.chars().any(|c| !crate::util::is_space(c)) {
                            return Ok(true);
                        }
                        continue;
                    }
                }
                if matches!(x, Val::Node(_) | Val::List(_)) && has_text(ir, x, depth + 1)? {
                    return Ok(true);
                }
            }
            false
        }
        Val::List(l) => {
            for x in ir.list(*l) {
                if has_text(ir, x, depth + 1)? {
                    return Ok(true);
                }
            }
            false
        }
        _ => false,
    })
}
fn fr_alt(path: &str, fmt: &str) -> R<bool> {
    pyo3::Python::attach(|py| -> pyo3::PyResult<bool> {
        use pyo3::types::PyAnyMethods;
        Ok(!py.import("atparser.convert")?.getattr("_fr_alt")?.call1((path, fmt, true))?.is_none())
    })
    .map_err(|e| crate::util::Bail(format!("fr_alt: {}", e).chars().take(60).collect()))
}
fn fr_empty(ro: &ReadOut) -> R<bool> {
    if let Some(pt) = &ro.passthrough {
        return Ok(!pt.md.chars().any(|c| !crate::util::is_space(c)));
    }
    if let Some(m) = &ro.md_override {
        if !m.is_empty() && m.chars().any(|c| !crate::util::is_space(c)) {
            return Ok(false);
        }
    }
    Ok(!has_text(&ro.ir, &Val::List(ro.blocks), 0)?)
}

pub fn e2e_convert(path: &str, fmt_given: Option<&str>, opts: &E2eOpts) -> E2e {
    crate::GLOBAL.begin_conversion(1536 * 1024);
    super::detect::clear_cache();
    super::docmeta_e2e::set_styles_lang(None);
    crate::tir::p1_decl::forget_family();
    crate::tir::p1_guess::forget_toc_entries();
    let _ = super::mail::pyre::take_over();
    let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| run(path, fmt_given, opts)));
    super::detect::clear_cache();
    if super::mail::pyre::take_over() {
        return E2e::Bail("regex step limit".into());
    }
    match r {
        Ok(Ok(o)) => E2e::Done(o),
        Ok(Err(e)) => E2e::Bail(e.0),
        Err(p) => {
            let m = if let Some(x) = p.downcast_ref::<&str>() { x.to_string() } else if let Some(x) = p.downcast_ref::<String>() { x.clone() } else { "panic".to_string() };
            if m == "rxe exotic fold" {
                return E2e::Bail(m);
            }
            E2e::Bail(format!("panic: {}", m))
        }
    }
}

pub fn finish(ro: ReadOut, path: &str, fmt: &str, opts: &E2eOpts, user_over: &HashMap<String, bool>, nat: Rc<HcNat>) -> R<E2eOut> {
    crate::tir::f7_prof::tir_prof_on();
    let r = finish0(ro, path, fmt, opts, user_over, nat);
    crate::tir::f7_prof::tir_prof_off();
    r
}
fn finish0(ro: ReadOut, path: &str, fmt: &str, opts: &E2eOpts, user_over: &HashMap<String, bool>, nat: Rc<HcNat>) -> R<E2eOut> {
    let mut ro = ro;
    let mut tm = std::time::Instant::now();
    let fmt = fmt.to_string();
    let base = path.rsplit('/').next().unwrap_or(path).to_string();
    let mut hc = Hc::native(nat.clone(), opts.prev_fmt.clone());
    hc.nat_cfg = user_over.clone();
    if ro.zip_events > 0 && ro.ir.list(ro.blocks).is_empty() {
        bail!("damaged container (nothing readable after salvage)");
    }
    if hc.on_cfg("fmtretry")? && !ro.no_retry_alt && fr_empty(&ro)? && fr_alt(path, &fmt)? {
        bail!("fmtretry: empty read result");
    }
    let mut warnings = ro.warnings.clone();
    if ro.zip_events > 0 {
        warnings.push(format!("damaged {} container salvaged: {} member(s) rebuilt / read partially; content may be incomplete", fmt, ro.zip_events));
    }
    if let Some(pt) = ro.passthrough.take() {
        let pagehf_cfg = hc.on_cfg("pagehf")?;
        let pagehf_none = hc.on("pagehf")?;
        let metastd = hc.on("metastd")?;
        let mark = if fmt == "pdf" { super::marks::mode(&mut hc, None)? } else { None };
        if mark.is_some() && user_over.contains_key("context_marks") {
            bail!("context marks: cfg");
        }
        return super::pipeline_pt::passthrough(pt, path, &fmt, opts, warnings, pagehf_cfg, pagehf_none, metastd, mark);
    }
    let pseudofn = hc.on_cfg("pseudofn")?;
    let markfn = fmt == "pptx" && hc.on_cfg("starfn")?;
    let alpha = matches!(fmt.as_str(), "odt" | "docx" | "rtf" | "doc") && hc.on_cfg("odtalpha")?;
    let ir0 = std::mem::take(&mut ro.ir);
    let mut cx = Cx { ir: ir0, hc };
    if pseudofn {
        pre_fn::resolve_pseudofn(&mut cx, ro.blocks)?;
    }
    if markfn {
        pre_fn::resolve_markfn(&mut cx, ro.blocks)?;
    }
    let nb = pre::expand_captions(&mut cx.ir, ro.blocks)?;
    if alpha {
        pre::alpha_list(&mut cx.ir, nb)?;
    }
    pre::propagate_page(&mut cx.ir, nb, Val::Int(1))?;
    let blocks = nb;
    if matches!(fmt.as_str(), "xlsx" | "xls" | "ods") {
        let user = opts.cfg_user.items.iter().find(|e| e.0 == "context_marks").map(|e| cv_val(&e.1));
        let user = match user {
            Some(Val::None) | None => None,
            Some(v) => Some(tail::ToV::new(&cx.ir).val(&v, 0)?),
        };
        if let Some(mode) = super::marks::mode(&mut cx.hc, user.as_ref())? {
            if opts.cfg_user.items.iter().any(|e| e.0 == "_context_later" || e.0.starts_with("hc_sheet")) {
                bail!("context marks: cfg override");
            }
            let bv = tail::ToV::new(&cx.ir).val(&Val::List(blocks), 0)?;
            for (i, k, v) in super::marks::sheet(&mut cx.hc, path, &fmt, &bv, mode)? {
                let n = crate::tir::api::node(&cx.ir.list(blocks)[i])?;
                let v = match v {
                    V::Str(t) => vstr(&t),
                    V::Bool(b) => Val::Bool(b),
                    _ => Val::None,
                };
                cx.ir.set(n, sym(k), v);
            }
        }
    }
    if matches!(fmt.as_str(), "csv" | "tsv") && cx.hc.on("csvsheet")? {
        let user = opts.cfg_user.items.iter().find(|e| e.0 == "context_marks").map(|e| cv_val(&e.1));
        let user = match user {
            Some(Val::None) | None => None,
            Some(v) => Some(tail::ToV::new(&cx.ir).val(&v, 0)?),
        };
        if let Some(mode) = super::marks::mode(&mut cx.hc, user.as_ref())? {
            if opts.cfg_user.items.iter().any(|e| e.0 == "_context_later") {
                bail!("context marks: _context_later");
            }
            let named = if cx.hc.on("csvfilename")? { path } else { "" };
            let long = cx.hc.on("sheetmarklong")?;
            let bv = tail::ToV::new(&cx.ir).val(&Val::List(blocks), 0)?;
            for (i, k, t) in super::marks::mark_csv(named, &bv, mode, long)? {
                let n = crate::tir::api::node(&cx.ir.list(blocks)[i])?;
                cx.ir.set(n, sym(&k), vstr(&t));
            }
        }
    }
    tick(&mut tm, 0);
    let mut items: Vec<(String, Val)> = ro.cfg.clone();
    for (k, v) in &opts.cfg_user.items {
        let val = cv_val(v);
        match items.iter_mut().find(|e| e.0 == *k) {
            Some(e) => e.1 = val,
            None => items.push((k.clone(), val)),
        }
    }
    let setdefault = |items: &mut Vec<(String, Val)>, k: &str, v: Val| {
        if !items.iter().any(|e| e.0 == k) {
            items.push((k.to_string(), v));
        }
    };
    if SEMANTIC_OUTLINE.contains(&fmt.as_str()) {
        setdefault(&mut items, "semantic_outline", Val::Bool(true));
    }
    setdefault(&mut items, "slides", Val::Bool(SLIDES_FMTS.contains(&fmt.as_str())));
    let item = |items: &[(String, Val)], k: &str| items.iter().find(|e| e.0 == k).map(|e| e.1.clone());
    let sfmt: String = match item(&items, "_writer") {
        Some(Val::Str(w)) if !w.is_empty() => {
            let on = match item(&items, "hc_writerfam") {
                Some(v) if !matches!(v, Val::None) => cx.ir.truthy(&v),
                _ => cx.hc.on("writerfam")?,
            };
            if on { w.to_string() } else { fmt.clone() }
        }
        _ => fmt.clone(),
    };
    setdefault(&mut items, "_fmt", vstr(&sfmt));
    if std::env::var("ATPARSER_NO_HEADTREE").map_or(false, |v| v == "1") {
        match items.iter_mut().find(|e| e.0 == "no_heading_cleanup") {
            Some(e) => e.1 = Val::Bool(true),
            None => items.push(("no_heading_cleanup".to_string(), Val::Bool(true))),
        }
    }
    let cfg_items: Vec<(Sym, Val)> = items.iter().map(|(k, v)| (sym(k), v.clone())).collect();
    let cfgn = cx.ir.new_node(cfg_items);
    let mut over: Vec<(String, Option<bool>)> = vec![];
    for (k, v) in &items {
        if k.starts_with("hc_") {
            over.push((k.clone(), if matches!(v, Val::None) { None } else { Some(cx.ir.truthy(v)) }));
        }
    }
    let over = hc_over(&over);
    let cfg_fmt: Option<String> = match cx.ir.get(cfgn, sym("_fmt")) {
        Some(Val::Str(s)) => Some(s.to_string()),
        Some(Val::None) | None => None,
        _ => bail!("_fmt type"),
    };
    let cfg_truthy = |ir: &Ir, k: &str| ir.gtruthy(cfgn, sym(k));
    let (ro_chrome, ro_meta, ro_comments, ro_notes, ro_toc, ro_md_override) = (ro.chrome.clone(), ro.meta.clone(), ro.comments.clone(), ro.notes.clone(), ro.toc.clone(), ro.md_override.clone());
    let no_hc = cfg_truthy(&cx.ir, "no_heading_cleanup");
    let has_model = cx.ir.has(cfgn, sym("heading_model"));
    let slides = cfg_truthy(&cx.ir, "slides");
    let mut hc2 = Hc::native(nat, cfg_fmt.clone());
    hc2.nat_cfg = over;
    let drawn = hc2.on_cfg("drawlabels")? && !slides;
    if drawn {
        super::draw::order(&mut cx.ir, blocks)?;
    }
    let hidden = if drawn && hc2.on_cfg("drawhide")? { Some(super::draw::hide(&mut cx.ir, blocks)?) } else { None };
    let hs = heading::stage(&cx.ir, blocks, &fmt, &base, no_hc, has_model, slides)?;
    tick(&mut tm, 1);
    cx.hc = hc2;
    let glyphs = matches!(sfmt.as_str(), "hwp" | "hwpx") && cx.hc.on_cfg("glyphs")?;
    if glyphs {
        crate::tir::p1_hwp::read_glyphs(&mut cx.ir, blocks)?;
    }
    let (rb, fl) = f7_infer::infer(&mut cx, blocks, cfgn)?;
    if glyphs {
        crate::tir::p1_hwp::write_glyphs(&mut cx.ir, rb)?;
    }
    tick(&mut tm, 2);
    let Cx { ir, hc } = cx;
    let hc = Rc::new(RefCell::new(hc));
    let mut tv = tail::ToV::new(&ir);
    let bv = tv.val(&Val::List(rb), 0)?;
    let cfgv = {
        let mut d: Vec<(&'static str, V)> = vec![];
        for k in ["_fmt", "slides", "toc", "toc_demote", "no_heading_cleanup", "small_heads"] {
            if let Some(v) = ir.get(cfgn, sym(k)) {
                d.push((emit::intern_pub(k), tv.val(v, 0)?));
            }
        }
        let hr = match ir.get(cfgn, sym("heading_rules")) {
            Some(v) if ir.truthy(v) => tv.val(v, 0)?,
            _ => vs(&std::env::var("ATPARSER_HT_RULES").ok().filter(|s| !s.is_empty()).unwrap_or_else(|| "toc,hfake,sib,hfix".to_string())),
        };
        d.push(("heading_rules", hr));
        d.push(("_gapmode", vs(&std::env::var("ATPARSER_SIZESTACK_GAP").unwrap_or_else(|_| "hybrid".to_string()))));
        dict(d)
    };
    let fmt_s = cfg_fmt.clone().unwrap_or_default();
    let tin = tail::TailIn { fmt: &fmt_s, slides, path, cfg: cfgv };
    tick(&mut tm, 3);
    let bv = tail::post_infer(&hc, &tin, bv)?;
    if drawn {
        if let Some(h) = &hidden {
            let mut conv = |v: &[Val]| -> R<Vec<V>> { v.iter().map(|x| tv.val(x, 0)).collect() };
            let mut under = vec![];
            for u in &h.under {
                under.push(conv(u)?);
            }
            let (head, tail_) = (conv(&h.head)?, conv(&h.tail)?);
            super::draw::show(&bv, &under, &head, &tail_)?;
        }
        super::draw::labels(&bv)?;
    }
    tail::post_heading(&hc, &tin, &bv)?;
    tick(&mut tm, 4);
    let page_size: HashMap<i64, (f64, f64)> = match ro.page_wh {
        Some(wh) => (1..=ro.n_pages.filter(|n| *n != 0).unwrap_or(1)).map(|p| (p, wh)).collect(),
        None => HashMap::new(),
    };
    let lettered = std::env::var("ATPARSER_LETTERED").map_or(true, |v| v != "0");
    let mut ecx = emit::tir::ctx_from_hc(&mut hc.borrow_mut(), page_size, lettered)?;
    ecx.tform = emit::sheet::FORM.with(|v| v.get()) && (matches!(fmt.as_str(), "xlsx" | "xls" | "ods") || matches!(fmt.as_str(), "csv" | "tsv") && hc.borrow_mut().on("csvsheet")?);
    let deck_tag = if matches!(fmt.as_str(), "pptx" | "ppt" | "odp") {
        crate::e2e_ppt::slidectx::deck_tag(&bv, ir.get(cfgn, sym("context_marks")).map(|v| tv.val(v, 0)).transpose()?, ir.get(cfgn, sym("_context_later")).is_some(), &mut hc.borrow_mut())?
    } else {
        String::new()
    };
    let (npg, pages) = if fmt == "md" && !opts.want_json && !opts.want_page_md && ro_md_override.is_some() {
        (1, vec![(1, String::new())])
    } else {
        emit::emit_pages_inner(&bv, &ecx, true, ro.n_pages.filter(|n| *n != 0))?
    };
    let mut pages = crate::e2e_ppt::slidectx::put(pages, &deck_tag);
    let mut ro_md_override = ro_md_override;
    if super::marks::FMTS.contains(&fmt.as_str()) {
        let user = match ir.get(cfgn, sym("context_marks")) {
            Some(Val::None) | None => None,
            Some(v) => Some(tv.val(v, 0)?),
        };
        let mode = super::marks::mode(&mut hc.borrow_mut(), user.as_ref())?;
        if let Some(mode) = mode {
            if cfg_truthy(&ir, "_context_later") {
                bail!("context marks: _context_later");
            }
            let mut meta: Vec<(&'static str, V)> = vec![];
            for (k, v) in &ro_meta {
                meta.push((emit::intern_pub(k), tv.val(v, 0)?));
            }
            if let Some(m) = super::marks::apply(&mut hc.borrow_mut(), path, &fmt, &bv, &dict(meta), mode, &pages, ro_md_override.as_deref())? {
                pages = m.pages;
                ro_md_override = m.md_override;
            }
        }
    }
    let md = match &ro_md_override {
        Some(m) => m.clone(),
        None => emit::md_text(&pages),
    };
    tick(&mut tm, 5);
    let mut document = None;
    let (mut json, mut page_md, mut pages_out) = (None, None, None);
    if opts.want_json || opts.want_page_md {
        let md_for_meta = emit::sheet::META_MD.with(|v| v.borrow_mut().take()).unwrap_or_else(|| md.clone());
        let mut chrome = Chrome::default();
        for (k, t) in &ro_chrome {
            chrome.add(k, t);
        }
        let pagehf = hc.borrow_mut().on_cfg("pagehf")?;
        if pagehf && !matches!(fmt.as_str(), "html" | "htm" | "xhtml" | "epub" | "eml" | "msg") {
            chrome.from_blocks(&bv);
        }
        if opts.want_json {
            let jv = emit::out_chars(&ecx, &bv);
            let (kids, _n) = emit::json::json_kids(&jv, 1)?;
            let mut meta: Vec<(&'static str, V)> = vec![("file name", vs(&base)), ("format", vs(&fmt))];
            for (k, v) in &ro_meta {
                let val = tv.val(v, 0)?;
                let kk = emit::intern_pub(k);
                match meta.iter_mut().find(|e| e.0 == kk) {
                    Some(e) => e.1 = val,
                    None => meta.push((kk, val)),
                }
            }
            let doc = dict(meta);
            doc.set("number of pages", V::Int(npg));
            doc.set("kids", kids);
            let mut cm = vec![];
            for c in &ro_comments {
                cm.push(tv.val(c, 0)?);
            }
            doc.set("comments", crate::val::list(cm));
            doc.set("warnings", crate::val::list(warnings.iter().map(|w| vs(w)).collect()));
            if let Some(n) = &ro_notes {
                let nv = tv.val(n, 0)?;
                if nv.truthy() {
                    doc.set("notes", nv);
                }
            }
            if let Some(t) = &ro_toc {
                let tvv = tv.val(t, 0)?;
                if tvv.truthy() {
                    doc.set("toc", tvv);
                }
            }
            if std::env::var("ATPARSER_DOCMETA").map_or(true, |v| v != "0") {
                if !hc.borrow_mut().on("metastd")? {
                    bail!("metastd off");
                }
                let ch = if pagehf { Some(chrome.result()) } else { None };
                let m = docmeta_e2e::extract(path, &fmt, &md_for_meta, Some(npg), ch)?;
                docmeta_e2e::legacy_fill(&doc, &m);
                doc.set("metadata", m);
            }
            json = Some(emit::json::dump_doc(&doc)?.into_bytes());
            document = Some(pyo3::Python::attach(|py| {
                crate::to_py(py, &doc, &mut HashMap::new()).map(|d| d.unbind())
            }).map_err(|_| Bail("doc to Python".into()))?);
        }
        if opts.want_page_md {
            page_md = Some(match &ro_md_override {
                Some(m) => format!("<!-- page 1 -->\n{}", m),
                None => emit::page_md_text(&ecx, &pages)?,
            });
        }
        pages_out = Some(pages);
    }
    tick(&mut tm, 6);
    let flags = ModFlags {
        fmt: cfg_fmt,
        ts24: hc.borrow().ts24,
        odtsep: hc.borrow().odtsep,
        ts: hc.borrow().ts,
        hm2: hc.borrow().hm2,
        co: hc.borrow().co,
        faq: fl.faq,
        att_bare: fl.att_bare,
        puanum_hwpfam: fl.puanum_hwpfam,
    };
    Ok(E2eOut { md, json, document, page_md, fmt, n_pages: npg, heading_stage: hs, warnings, flags: Some(flags), pages: pages_out })
}

fn run(path: &str, fmt_given: Option<&str>, opts: &E2eOpts) -> R<E2eOut> {
    let mut tm = std::time::Instant::now();
    let nat = nat()?;
    let mut cfg_items: Vec<(String, Option<bool>)> = vec![];
    let mut user = opts.cfg_user.clone();
    if let Some(v) = opts.use_vlm {
        match user.items.iter_mut().find(|e| e.0 == "use_vlm") {
            Some(e) => e.1 = CfgVal::Bool(v),
            None => user.items.push(("use_vlm".into(), CfgVal::Bool(v))),
        }
    }
    for (k, v) in &user.items {
        cfg_items.push((k.clone(), if matches!(v, CfgVal::None) { None } else { Some(truthy_cv(v)) }));
    }
    let over = hc_over(&cfg_items);
    let mut hc0 = Hc::native(nat.clone(), opts.prev_fmt.clone());
    hc0.nat_cfg = over.clone();
    tick(&mut tm, 8);
    let fmt = match fmt_given {
        Some(f) if !f.is_empty() => f.to_string(),
        _ => super::detect::detect(path, &mut hc0)?,
    };
    tick(&mut tm, 9);
    let ro = match super::readers::reader(&fmt) {
        Some(rd) => {
            let mut hcr = Hc::native(nat.clone(), Some(fmt.clone()));
            hcr.nat_cfg = over.clone();
            let marks = fmt == "md" && {
                let u = user.items.iter().find(|e| e.0 == "context_marks").map(|e| cv_val(&e.1));
                match u {
                    Some(Val::Str(s)) => !s.is_empty() && &*s != "off",
                    Some(Val::Bool(b)) => b,
                    Some(Val::None) | None => hcr.on("context_marks")?,
                    Some(_) => true,
                }
            };
            let mut ctx = ReadCtx { path, fmt: &fmt, bytes: super::detect::cached(path), cfg_user: &user, hc: &mut hcr, want_blocks: opts.want_json || opts.want_page_md || marks, prev_fmt: opts.prev_fmt.clone() };
            let ro = rd(&mut ctx)?;
            tick(&mut tm, 10);
            if ro.md_only {
                let r = md_only_out(ro, &fmt, opts, &over, nat);
                tick(&mut tm, 11);
                return r;
            }
            ro
        }
        None if std::env::var("ATPARSER_E2E_PYREAD").map_or(false, |v| v == "1") => super::py::pyread(path, &fmt, &user)?,
        None => bail!(format!("no rust reader for {}", fmt)),
    };
    let o2 = E2eOpts { want_json: opts.want_json, want_page_md: opts.want_page_md, cfg_user: user, use_vlm: opts.use_vlm, prev_fmt: opts.prev_fmt.clone() };
    let f2 = ro.fmt.clone().unwrap_or(fmt);
    finish(ro, path, &f2, &o2, &over, nat)
}

fn md_only_out(ro: ReadOut, fmt: &str, opts: &E2eOpts, over: &HashMap<String, bool>, nat: Rc<HcNat>) -> R<E2eOut> {
    let mut hc = Hc::native(nat, Some(fmt.to_string()));
    hc.nat_cfg = over.clone();
    let mut slides = false;
    for (k, v) in &opts.cfg_user.items {
        if k == "slides" {
            slides = match v {
                CfgVal::None => false,
                CfgVal::Bool(b) => *b,
                CfgVal::Int(i) => *i != 0,
                CfgVal::Float(f) => *f != 0.0,
                CfgVal::Str(s) => !s.is_empty(),
            };
        }
        if matches!(k.as_str(), "_fmt" | "no_heading_cleanup" | "heading_model") {
            bail!("md: cfg key changes the pipeline");
        }
    }
    if std::env::var("ATPARSER_NO_HEADTREE").map_or(false, |v| v == "1") {
        bail!("md: ATPARSER_NO_HEADTREE");
    }
    let ts = hc.on_cfg("titlesz")? && !slides;
    let pua = hc.on_cfg("puanum")?;
    let flags = ModFlags { fmt: Some(fmt.to_string()), ts24: false, odtsep: false, ts, hm2: false, co: false, faq: false, att_bare: false, puanum_hwpfam: Some((pua, false)) };
    Ok(E2eOut {
        md: ro.md_override.unwrap_or_default(),
        json: None,
        document: None,
        page_md: None,
        fmt: fmt.to_string(),
        n_pages: 1,
        heading_stage: heading::Stage { path: "rules".into(), reason: Some("format uses rules (md)".into()), lang: None },
        warnings: ro.warnings,
        flags: Some(flags),
        pages: None,
    })
}

// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
pub mod alloc;
pub mod chart;
pub mod pre;
pub mod py;
pub mod read;
pub mod rxp;
pub mod vconv;

use crate::e2e::doc::fx::docx_fx as docx;
use crate::tir::api::{list_id, node, Cx};
use crate::tir::ir::*;
use crate::tir::sym::*;
use crate::util::{strip, Bail, R};
use crate::zipr::Zip;
use std::rc::Rc;

pub fn bail_s<T>(m: &str) -> R<T> {
    Err(Bail(m.to_string()))
}

#[derive(Clone, Copy, Default, Debug)]
pub struct PreFlags {
    pub reader: docx::Flags,
    pub pseudofn: bool,
    pub tabfn: bool,
    pub odtalpha: bool,
}
pub const N_READER_FLAGS: usize = 21;
impl PreFlags {
    pub fn from_bools(v: &[bool]) -> PreFlags {
        let g = |i: usize| v.get(i).copied().unwrap_or(false);
        PreFlags {
            reader: docx::Flags {
                anchorabove: g(0),
                caps: g(1),
                charttl: g(2),
                dochf: g(3),
                dochfend: g(4),
                docxfloat: g(5),
                docxscaps: g(6),
                docxtoclist: g(7),
                dxemptycol: g(8),
                dxtail: g(9),
                fhdr: g(10),
                lnsplitx: g(11),
                pgcut25: g(12),
                pseudofn: g(13),
                pseudoraise: g(14),
                sliver24: g(15),
                sliver3: g(16),
                smallcaps: g(17),
                tabhdr24: g(18),
                tabsep24: g(19),
                pgmerge: g(20),
                legacy: false,
                hfpage: false,
                hiderow: false,
                fldbutton: false,
                hftab: false,
                omml: true,
                mathparen: g(24),
                mathfn: g(25),
            },
            pseudofn: g(21),
            tabfn: g(22),
            odtalpha: g(23),
        }
    }
    pub const NAMES: [&'static str; 26] = [
        "anchorabove", "caps", "charttl", "dochf", "dochfend", "docxfloat", "docxscaps", "docxtoclist", "dxemptycol", "dxtail", "fhdr", "lnsplitx", "pgcut25",
        "pseudofn", "pseudoraise", "sliver24", "sliver3", "smallcaps", "tabhdr24", "tabsep24", "pgmerge", "pseudofn", "tabfn", "odtalpha", "mathparen", "mathfn",
    ];
}

thread_local! {
    pub static TM: std::cell::RefCell<Vec<(&'static str, f64)>> = std::cell::RefCell::new(Vec::new());
}
pub fn tm(name: &'static str, t0: std::time::Instant) {
    let dt = t0.elapsed().as_secs_f64();
    TM.with(|s| {
        let mut s = s.borrow_mut();
        match s.iter_mut().find(|e| e.0 == name) {
            Some(e) => e.1 += dt,
            None => s.push((name, dt)),
        }
    });
}

extern "C" {
    fn getrusage(who: i32, usage: *mut [i64; 18]) -> i32;
}
pub fn minflt() -> i64 {
    let mut u = [0i64; 18];
    unsafe { getrusage(0, &mut u) };
    u[8]
}
thread_local! {
    pub static FM: std::cell::RefCell<(i64, Vec<(&'static str, i64)>)> = std::cell::RefCell::new((0, Vec::new()));
}
pub fn mark(name: &'static str) {
    let f = minflt();
    FM.with(|m| {
        let mut m = m.borrow_mut();
        let d = f - m.0;
        m.0 = f;
        match m.1.iter_mut().find(|e| e.0 == name) {
            Some(e) => e.1 += d,
            None => m.1.push((name, d)),
        }
    });
}

pub struct Front {
    pub blocks: LId,
    pub cfg: NId,
    pub meta: NId,
    pub n_pages: i64,
    pub page_wh: Option<(f64, f64)>,
    pub comments: LId,
    pub data: Rc<Vec<u8>>,
    pub zip: Rc<Zip>,
    pub styles_lang: Option<Option<String>>,
}

pub fn is_docx(data: &[u8], z: &Zip) -> bool {
    data.starts_with(b"PK") && !z.has("mimetype") && !z.has("Contents/header.xml") && z.has("word/document.xml")
}

fn has_text(ir: &Ir, v: &Val, depth: usize) -> R<bool> {
    if depth > 250 {
        return bail_s("depth");
    }
    match v {
        Val::List(l) => {
            for x in ir.list(*l) {
                if has_text(ir, x, depth + 1)? {
                    return Ok(true);
                }
            }
        }
        Val::Node(n) => {
            for (k, x) in &ir.nodes[*n as usize].items {
                match x {
                    Val::Str(s) if *k == TEXT => {
                        if !strip(s).is_empty() {
                            return Ok(true);
                        }
                    }
                    Val::Node(_) | Val::List(_) => {
                        if has_text(ir, x, depth + 1)? {
                            return Ok(true);
                        }
                    }
                    _ => {}
                }
            }
        }
        _ => {}
    }
    Ok(false)
}

fn hangul_share(ir: &Ir, blocks: LId) -> R<f64> {
    struct St {
        n: u64,
        h: u64,
    }
    fn count(s: &str, st: &mut St) {
        for c in s.chars() {
            if crate::infer::is_alpha(c) {
                st.n += 1;
            }
            if matches!(c, '\u{ac00}'..='\u{d7a3}' | '\u{3131}'..='\u{318e}') {
                st.h += 1;
            }
        }
    }
    fn text(ir: &Ir, n: NId) -> R<Option<Rc<str>>> {
        match ir.get(n, TEXT) {
            None | Some(Val::None) => Ok(None),
            Some(Val::Str(s)) => Ok(Some(s.clone())),
            Some(v) => {
                if ir.truthy(v) {
                    bail_s("text type")
                } else {
                    Ok(None)
                }
            }
        }
    }
    fn walk(ir: &Ir, bl: LId, st: &mut St, depth: usize) -> R<()> {
        if depth > 200 {
            return bail_s("depth");
        }
        for v in ir.list(bl) {
            let b = node(v)?;
            let t = match ir.get(b, T) {
                Some(Val::Str(s)) => Some(s.clone()),
                None | Some(Val::None) => None,
                Some(_) => return bail_s("t type"),
            };
            match t.as_deref() {
                Some("box") => match ir.get(b, KIDS) {
                    None => {}
                    Some(Val::List(k)) => walk(ir, *k, st, depth + 1)?,
                    Some(_) => return bail_s("kids type"),
                },
                Some("table") => match ir.get(b, ROWS) {
                    None | Some(Val::None) => {}
                    Some(Val::List(rows)) => {
                        for row in ir.list(*rows) {
                            let rl = list_id(row)?;
                            for c in ir.list(rl) {
                                let cn = node(c)?;
                                match ir.get(cn, KIDS) {
                                    Some(Val::List(k)) if !ir.list(*k).is_empty() => walk(ir, *k, st, depth + 1)?,
                                    None | Some(Val::None) | Some(Val::List(_)) => {
                                        if let Some(s) = text(ir, cn)? {
                                            count(&s, st);
                                        }
                                    }
                                    Some(_) => return bail_s("kids type"),
                                }
                            }
                        }
                    }
                    Some(_) => return bail_s("rows type"),
                },
                _ => {}
            }
            if let Some(s) = text(ir, b)? {
                count(&s, st);
            }
            if st.n > 20000 {
                return Ok(());
            }
        }
        Ok(())
    }
    let mut st = St { n: 0, h: 0 };
    walk(ir, blocks, &mut st, 0)?;
    Ok(if st.n > 0 { st.h as f64 / st.n as f64 } else { 0.0 })
}

const HEADING_MODEL_URL: &str = "";
const HEADING_MODEL_KO_URL: &str = "";
const KO_SHARE: f64 = 0.3;

thread_local! {
    static DOWN: std::cell::RefCell<std::collections::HashMap<String, std::time::Instant>> = std::cell::RefCell::new(Default::default());
}
fn model_maybe_up(url: &str) -> bool {
    let now = std::time::Instant::now();
    if DOWN.with(|d| d.borrow().get(url).map_or(false, |t| *t > now)) {
        return false;
    }
    let u = url.split("jev+").last().unwrap_or(url).trim_end_matches('/');
    let rest = match u.strip_prefix("http://127.0.0.1:") {
        Some(r) => r,
        None => return true,
    };
    let port: u16 = match rest.parse() {
        Ok(p) => p,
        Err(_) => return true,
    };
    use std::net::{SocketAddr, TcpStream};
    let addr = SocketAddr::from(([127, 0, 0, 1], port));
    match TcpStream::connect_timeout(&addr, std::time::Duration::from_millis(500)) {
        Ok(_) => true,
        Err(e) if e.kind() == std::io::ErrorKind::ConnectionRefused => {
            DOWN.with(|d| d.borrow_mut().insert(url.to_string(), now + std::time::Duration::from_secs(60)));
            false
        }
        Err(_) => true,
    }
}

fn heading_stage(ir: &Ir, cfg: NId, path: &str, blocks: LId) -> R<()> {
    if ir.gtruthy(cfg, NO_HEADING_CLEANUP) {
        return Ok(());
    }
    if ir.has(cfg, HEADING_MODEL) {
        return bail_s("cfg heading_model");
    }
    let env = |k: &str, d: &str| -> String {
        match std::env::var_os(k) {
            Some(v) => v.to_string_lossy().to_string(),
            None => d.to_string(),
        }
    };
    let url = env("ATPARSER_HEADING_MODEL", HEADING_MODEL_URL);
    let url = strip(&url).to_string();
    if matches!(url.to_lowercase().as_str(), "" | "0" | "off" | "none" | "rules") {
        return Ok(());
    }
    let ko_url = env("ATPARSER_HEADING_MODEL_KO", HEADING_MODEL_KO_URL);
    let ko_url = strip(&ko_url).to_string();
    let mut url = url;
    if !ko_url.is_empty() && !matches!(ko_url.to_lowercase().as_str(), "off" | "none") && hangul_share(ir, blocks)? >= KO_SHARE {
        url = ko_url;
    }
    let reps: Vec<&str> = url.split(',').map(|u| strip(u)).filter(|u| !u.is_empty()).collect();
    if reps.is_empty() {
        return bail_s("no replica");
    }
    let base = match path.rfind('/') {
        Some(i) => &path[i + 1..],
        None => path,
    };
    let pick = reps[(crc32fast::hash(base.as_bytes()) as usize) % reps.len()];
    if model_maybe_up(pick) {
        return bail_s("heading model reachable");
    }
    Ok(())
}

pub fn front(cx: &mut Cx, data: Rc<Vec<u8>>, path: &str, user_cfg: Option<NId>, pf: &PreFlags) -> R<Front> {
    let t0 = std::time::Instant::now();
    let z = Zip::open(data.clone())?;
    if !is_docx(&data, &z) {
        return bail_s("not a plain docx");
    }
    let res = docx::read_docx_z(&z, pf.reader)?;
    tm("reader", t0);
    mark("reader");
    let t0 = std::time::Instant::now();
    let (blocks, meta, comments) = {
        let mut cv = vconv::VConv::new(&mut cx.ir);
        let mut bs = Vec::with_capacity(res.blocks.len());
        for b in res.blocks.iter() {
            bs.push(cv.val(b)?);
        }
        let blocks = cv.ir.new_list(bs);
        let meta = match cv.val(&res.meta)? {
            Val::Node(n) => n,
            _ => return bail_s("meta"),
        };
        let mut cs = Vec::with_capacity(res.comments.len());
        for c in res.comments.iter() {
            cs.push(cv.val(c)?);
        }
        let comments = cv.ir.new_list(cs);
        (blocks, meta, comments)
    };
    tm("vconv", t0);
    mark("vconv");
    let t0 = std::time::Instant::now();
    if !has_text(&cx.ir, &Val::List(blocks), 0)? {
        return bail_s("empty document");
    }
    if pf.pseudofn {
        pre::resolve_pseudofn(cx, blocks, pf.tabfn)?;
    }
    tm("pseudofn", t0);
    let t0 = std::time::Instant::now();
    let ir = &mut cx.ir;
    let blocks = pre::expand_captions(ir, blocks)?;
    if pf.odtalpha {
        pre::alpha_list(ir, blocks)?;
    }
    pre::propagate_page(ir, blocks, Val::Int(1))?;
    let cfg = match user_cfg {
        Some(c) => ir.dict_copy(c),
        None => ir.new_node(vec![]),
    };
    ir.setdefault(cfg, sym("slides"), Val::Bool(false));
    ir.setdefault(cfg, sym("_fmt"), vstr("docx"));
    if std::env::var_os("ATPARSER_NO_HEADTREE").map_or(false, |v| v == "1") {
        ir.set(cfg, NO_HEADING_CLEANUP, Val::Bool(true));
    }
    tm("pre_misc", t0);
    let t0 = std::time::Instant::now();
    heading_stage(ir, cfg, path, blocks)?;
    tm("heading", t0);
    Ok(Front { blocks, cfg, meta, n_pages: res.n_pages, page_wh: res.page_wh, comments, data, zip: Rc::new(z), styles_lang: res.styles_lang })
}
pub fn register(m: &pyo3::Bound<'_, pyo3::types::PyModule>) -> pyo3::PyResult<()> {
    py::register(m)
}

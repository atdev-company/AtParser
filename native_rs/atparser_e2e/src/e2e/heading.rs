// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use super::pre;
use crate::bail;
use crate::tir::ir::*;
use crate::util::R;
use std::cell::RefCell;
use std::collections::HashMap;
use std::time::{Duration, Instant};

pub const KO_SHARE: f64 = 0.3;
pub const HEADING_MODEL_URL: &str = "";
pub const HEADING_MODEL_KO_URL: &str = "";
pub const MARKUP_FMTS: &[&str] = &["html", "htm", "xhtml", "epub", "eml", "msg", "md"];

#[derive(Clone, Debug, Default)]
pub struct Stage {
    pub path: String,
    pub reason: Option<String>,
    pub lang: Option<String>,
}
thread_local! {
    static PROBE: RefCell<HashMap<String, (bool, Instant)>> = RefCell::new(HashMap::new());
}
fn model_up(url: &str) -> bool {
    let now = Instant::now();
    if let Some((ok, ts)) = PROBE.with(|p| p.borrow().get(url).copied()) {
        let ttl = if ok { 600.0 } else { 60.0 };
        if now.duration_since(ts).as_secs_f64() < ttl {
            return ok;
        }
    }
    let u = url.rsplit("jev+").next().unwrap_or(url);
    let hp = u.trim_start_matches("http://").trim_start_matches("https://").split('/').next().unwrap_or("");
    let ok = match std::net::ToSocketAddrs::to_socket_addrs(hp) {
        Ok(mut it) => it.any(|a| std::net::TcpStream::connect_timeout(&a, Duration::from_secs(2)).is_ok()),
        Err(_) => false,
    };
    PROBE.with(|p| p.borrow_mut().insert(url.to_string(), (ok, Instant::now())));
    ok
}
fn crc32(b: &[u8]) -> u32 {
    let mut h = crc32fast::Hasher::new();
    h.update(b);
    h.finalize()
}
pub fn stage(ir: &Ir, blocks: LId, fmt: &str, base: &str, no_heading_cleanup: bool, has_model: bool, slides: bool) -> R<Stage> {
    let mut st = Stage { path: "rules".into(), reason: None, lang: None };
    if no_heading_cleanup {
        st.reason = Some("headtree off".into());
        return Ok(st);
    }
    if has_model {
        bail!("cfg heading_model hook");
    }
    let url = std::env::var("ATPARSER_HEADING_MODEL").unwrap_or_else(|_| HEADING_MODEL_URL.to_string());
    let url = url.trim().to_string();
    if matches!(url.to_lowercase().as_str(), "" | "0" | "off" | "none" | "rules") {
        st.reason = Some("disabled".into());
        return Ok(st);
    }
    let ko_url = std::env::var("ATPARSER_HEADING_MODEL_KO").unwrap_or_else(|_| HEADING_MODEL_KO_URL.to_string());
    let ko_url = ko_url.trim().to_string();
    let ko = !ko_url.is_empty() && !matches!(ko_url.to_lowercase().as_str(), "off" | "none") && pre::hangul_share(ir, blocks)? >= KO_SHARE;
    let lang = if ko { "ko" } else { "other" };
    st.lang = Some(lang.into());
    let url = if ko { ko_url } else { url };
    let reps: Vec<&str> = url.split(',').map(|u| u.trim()).filter(|u| !u.is_empty()).collect();
    if reps.is_empty() {
        bail!("no replica (ZeroDivisionError)");
    }
    let url = reps[(crc32(base.as_bytes()) as usize) % reps.len()].to_string();
    if slides || MARKUP_FMTS.contains(&fmt) {
        st.reason = Some(format!("format uses rules ({})", fmt));
        return Ok(st);
    }
    if model_up(&url) {
        bail!("heading model server reachable");
    }
    st.reason = Some(format!("server unreachable: {}", url));
    Ok(st)
}

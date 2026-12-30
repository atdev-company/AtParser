// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-FileCopyrightText: Copyright (c) 2001-2023 Python Software Foundation
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0 AND PSF-2.0
// Ported or generated from CPython 3.12 (PSF-2.0, (c) Python Software Foundation); changed: rewritten in Rust, reduced to the cases used. See THIRD_PARTY_NOTICES.
fn safe(s: &str) -> bool {
    s.bytes().all(|c| c > 0x20 && c < 0x7f && c != b'[' && c != b']')
}
struct Parts {
    scheme: String,
    netloc: String,
    path: String,
    params: String,
    query: String,
    fragment: String,
}
fn uses_relative(s: &str) -> bool {
    matches!(s, "" | "ftp" | "http" | "gopher" | "nntp" | "imap" | "wais" | "file" | "https" | "shttp" | "mms" | "prospero" | "rtsp" | "rtspu" | "sftp" | "svn" | "svn+ssh" | "ws" | "wss")
}
fn uses_netloc(s: &str) -> bool {
    matches!(s, "" | "ftp" | "http" | "gopher" | "nntp" | "telnet" | "imap" | "wais" | "file" | "mms" | "https" | "shttp" | "snews" | "prospero" | "rtsp" | "rtspu" | "rsync" | "svn" | "svn+ssh" | "sftp" | "nfs" | "git" | "git+ssh" | "ws" | "wss")
}
fn uses_params(s: &str) -> bool {
    matches!(s, "" | "ftp" | "hdl" | "prospero" | "http" | "imap" | "https" | "shttp" | "rtsp" | "rtspu" | "sip" | "sips" | "mms" | "sftp" | "tel")
}
fn urlparse(url: &str, default: &str) -> Parts {
    let mut scheme = default.to_string();
    let mut rest = url;
    if let Some(i) = url.find(':') {
        let b = url.as_bytes();
        if i > 0 && b[0].is_ascii_alphabetic() && url[..i].bytes().all(|c| c.is_ascii_alphanumeric() || c == b'+' || c == b'-' || c == b'.') {
            scheme = url[..i].to_ascii_lowercase();
            rest = &url[i + 1..];
        }
    }
    let mut netloc = String::new();
    if rest.starts_with("//") {
        let r = &rest[2..];
        let e = r.find(|c| c == '/' || c == '?' || c == '#').unwrap_or(r.len());
        netloc = r[..e].to_string();
        rest = &r[e..];
    }
    let mut fragment = String::new();
    if let Some(i) = rest.find('#') {
        fragment = rest[i + 1..].to_string();
        rest = &rest[..i];
    }
    let mut query = String::new();
    if let Some(i) = rest.find('?') {
        query = rest[i + 1..].to_string();
        rest = &rest[..i];
    }
    let mut path = rest.to_string();
    let mut params = String::new();
    if uses_params(&scheme) && path.contains(';') {
        let i = if let Some(sl) = path.rfind('/') {
            match path[sl..].find(';') {
                Some(j) => Some(sl + j),
                None => None,
            }
        } else {
            path.find(';')
        };
        if let Some(i) = i {
            params = path[i + 1..].to_string();
            path.truncate(i);
        }
    }
    Parts { scheme, netloc, path, params, query, fragment }
}
fn unparse(p: Parts) -> String {
    let mut url = p.path;
    if !p.params.is_empty() {
        url = format!("{};{}", url, p.params);
    }
    if !p.netloc.is_empty() || (!p.scheme.is_empty() && uses_netloc(&p.scheme) && !url.starts_with("//")) {
        if !url.is_empty() && !url.starts_with('/') {
            url = format!("/{}", url);
        }
        url = format!("//{}{}", p.netloc, url);
    }
    if !p.scheme.is_empty() {
        url = format!("{}:{}", p.scheme, url);
    }
    if !p.query.is_empty() {
        url = format!("{}?{}", url, p.query);
    }
    if !p.fragment.is_empty() {
        url = format!("{}#{}", url, p.fragment);
    }
    url
}
pub fn urljoin(base: &str, url: &str) -> Option<String> {
    if base.is_empty() {
        return Some(url.to_string());
    }
    if url.is_empty() {
        return Some(base.to_string());
    }
    if !safe(base) || !safe(url) {
        return None;
    }
    let b = urlparse(base, "");
    let mut u = urlparse(url, &b.scheme);
    if u.scheme != b.scheme || !uses_relative(&u.scheme) {
        return Some(url.to_string());
    }
    if uses_netloc(&u.scheme) {
        if !u.netloc.is_empty() {
            return Some(unparse(u));
        }
        u.netloc = b.netloc.clone();
    }
    if u.path.is_empty() && u.params.is_empty() {
        u.path = b.path.clone();
        u.params = b.params.clone();
        if u.query.is_empty() {
            u.query = b.query.clone();
        }
        return Some(unparse(u));
    }
    let mut base_parts: Vec<&str> = b.path.split('/').collect();
    if base_parts.last() != Some(&"") {
        base_parts.pop();
    }
    let mut segments: Vec<String>;
    if u.path.starts_with('/') {
        segments = u.path.split('/').map(|x| x.to_string()).collect();
    } else {
        segments = base_parts.iter().map(|x| x.to_string()).collect();
        segments.extend(u.path.split('/').map(|x| x.to_string()));
        let n = segments.len();
        if n > 2 {
            let mid: Vec<String> = segments[1..n - 1].iter().filter(|x| !x.is_empty()).cloned().collect();
            let mut ns = vec![segments[0].clone()];
            ns.extend(mid);
            ns.push(segments[n - 1].clone());
            segments = ns;
        }
    }
    let mut resolved: Vec<String> = vec![];
    for seg in &segments {
        if seg == ".." {
            resolved.pop();
        } else if seg == "." {
            continue;
        } else {
            resolved.push(seg.clone());
        }
    }
    if matches!(segments.last().map(|x| x.as_str()), Some(".") | Some("..")) {
        resolved.push(String::new());
    }
    let j = resolved.join("/");
    u.path = if j.is_empty() { "/".to_string() } else { j };
    Some(unparse(u))
}

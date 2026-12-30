// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use std::cell::RefCell;
use std::ffi::CString;
use std::fs::{File, Metadata};
use std::io::{self, Seek};
use std::os::unix::fs::MetadataExt;
use std::time::{Duration, Instant};

struct Recent {
    path: String,
    file: File,
    metadata: Metadata,
    owner_pid: u32,
    opened: Instant,
}

thread_local! {
    static RECENT: RefCell<Option<Recent>> = const { RefCell::new(None) };
}

extern "C" {
    fn getuid() -> u32;
    fn geteuid() -> u32;
    fn access(path: *const std::ffi::c_char, mode: std::ffi::c_int) -> std::ffi::c_int;
}

fn eligible(meta: &Metadata) -> bool {
    let uid = unsafe { geteuid() };
    meta.is_file() && uid != 0 && uid == meta.uid() && uid == unsafe { getuid() }
        && meta.mode() & 0o400 != 0 && meta.nlink() == 1
}

fn unchanged(old: &Metadata, now: &Metadata) -> bool {
    old.dev() == now.dev() && old.ino() == now.ino() && old.len() == now.len()
        && old.ctime() == now.ctime() && old.ctime_nsec() == now.ctime_nsec()
        && old.mtime() == now.mtime() && old.mtime_nsec() == now.mtime_nsec()
        && old.uid() == now.uid() && old.mode() == now.mode()
}

fn reopen(path: &str, mut prev: Recent) -> Option<File> {
    if prev.path != path || prev.owner_pid != std::process::id()
        || prev.opened.elapsed() >= Duration::from_secs(1) {
        return None;
    }
    let current = std::fs::symlink_metadata(path).ok()?;
    if !eligible(&current) || !unchanged(&prev.metadata, &current) {
        return None;
    }
    let name = CString::new(path).ok()?;
    if unsafe { access(name.as_ptr(), 4) } != 0 || !unchanged(&current, &prev.file.metadata().ok()?) {
        return None;
    }
    prev.file.rewind().ok()?;
    Some(prev.file)
}

pub fn open(path: &str) -> io::Result<File> {
    let recent = RECENT.with(|slot| slot.borrow_mut().take());
    if let Some(recent) = recent {
        if enabled() {
            if let Some(f) = reopen(path, recent) {
                return Ok(f);
            }
        }
    }
    File::open(path)
}

fn enabled() -> bool {
    std::env::var_os("ATPARSER_REUSE_FD").is_some_and(|v| v == "1")
}

pub fn remember(path: &str, file: File, metadata: Metadata) {
    if !enabled() || !eligible(&metadata) {
        return;
    }
    let item = Recent {
        file, metadata, path: path.to_owned(), owner_pid: std::process::id(), opened: Instant::now(),
    };
    RECENT.with(|slot| *slot.borrow_mut() = Some(item));
}

// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use super::read::Reader;
pub fn reader(fmt: &str) -> Option<Reader> {
    match fmt {
        "docx" => Some(super::docx::read::read),
        "pptx" => Some(crate::e2e_ppt::adapt::read_pptx),
        "ppt" => Some(crate::e2e_ppt::adapt::read_ppt),
        "odp" => Some(crate::e2e_ppt::adapt::read_odp),
        "doc" => Some(crate::e2e::doc::reader::read),
        "xlsx" | "xlsm" | "xls" | "ods" | "ots" | "csv" | "tsv" => Some(crate::e2e::xls::reader::read),
        "pdf" => Some(super::pdf::reader),
        "hwp" | "hwpx" => Some(crate::e2e::hwp::read),
        "html" => Some(super::web::read::read),
        "eml" => Some(super::mail::eml::read),
        "txt" => Some(super::mail::txt::read),
        "md" => Some(super::md::read),
        "epub" => Some(crate::e2e::epub::read),
        "msg" => Some(super::msg::read),
        "odt" | "ott" => Some(crate::e2e::odtr::read),
        "rtf" => Some(super::rtf::read::read),
        _ => None,
    }
}

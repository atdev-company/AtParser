// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
pub const LISTSTART: &str = "\\s*(?:[\\d(*\u{203b}\u{c8fc}\\-\u{2013}\u{2014}+\u{2022}\u{b7}\u{2219}\u{25e6}\u{2023}\u{2043}\u{25cb}\u{25cf}\u{25ce}\u{25c7}\u{25c6}\u{25a1}\u{25a0}\u{25aa}\u{25ab}\u{25b6}\u{25b7}\u{25ba}\u{25b8}\u{27a2}\u{27a4}\u{21d2}\u{21e8}\u{2794}\u{279c}\u{2799}\u{279b}\u{279d}\u{279e}\u{2713}\u{2714}\u{2605}\u{2606}\u{274d}\u{274f}\u{2751}\u{25a3}\u{25c8}\u{25c9}\u{3147}\u{2460}-\u{2473}\u{e000}-\u{f8ff}\u{f0000}-\u{ffffd}\u{ac00}\u{b098}\u{b2e4}\u{b77c}\u{b9c8}\u{bc14}\u{c0ac}\u{c544}\u{c790}\u{cc28}\u{ce74}\u{d0c0}\u{d30c}\u{d558}\u{25b3}\u{ffed}\u{22c4}\u{25fe}]|o\\s|[a-zA-Z][.)]|(?:i{1,3}|iv|vi{0,3}|ix|x)\\.|[ivx]+\\))";
pub const GLYPHBU_RE: &str = "^\\s*([\u{25b3}\u{ffed}\u{22c4}\u{25fe}])\\s*";
pub const ARROWBU: &str = "^\\s*([\u{2192}\u{261e}])\\s*";
pub const ARROWBU_HOOK: &str = "^\\s*([\u{2192}\u{261e}\u{21b3}])\\s*";

// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
pub const PATS: &[(&str, u32)] = &[
    ("^\\W*(?:(?:(?:table|list|index)\\s+of\\s+)?(?:contents?(?:\\s+page)?|(?:tables|figures|charts|illustrations|annexes|appendices)(?:(?:\\s*[,/&]\\s*|\\s+and\\s+)(?:tables|figures|charts|illustrations|annexes|appendices)){0,3})|index|(?:\\ud45c|\\uadf8\\ub9bc)?\\s*\\ubaa9\\s*\\ucc28|\\ucc28\\s*\\ub840)\\W*$", 34),
    ("^\\s*[\\[(<]?\\s*(\\uc81c\\s*\\d+\\s*[\\uc7a5\\uc808\\uc870\\ud3b8\\ubd80]|(?:chapter|part|section|annex|appendix|schedule)\\s+(?:\\d+|[a-z]\\b|[ivx]+\\b)|[\\u2160-\\u217b]|\\d{1,3}(?:[.-]\\d{1,3})*|[ivx]{1,5}(?=[.)])|[a-z](?=[.)])|[\\uac00-\\ud7a3](?=[.)])|[\\u2460-\\u2473])[\\s.):>\\]-]+", 34),
    ("[\\s.\\u00b7\\u2026_-]+\\d{1,3}\\s*$", 32),
    ("\\S[\\s.\\u00b7\\u2026]+(\\d{1,3})\\s*$", 32),
    ("https?://|\\bwww\\.[\\w-]|\\S@[\\w-]+\\.\\w{2,}", 34),
    ("[^\\d]{1,40}(?:\\s+(?:[\\u00a3$\\u20ac(+\\u2212-]{0,2}\\d[\\d,]*(?:\\.\\d+)?[%)]{0,2}|\\*+|[-\\u2013]|n/a)){3,}$", 34),
    ("\\((?:[^()]|\\([^()]*\\))*\\)\\s*[.;,]$|\\[\\s*[^\\W\\d_]+\\s*(?::|\\s[-\\u2013])\\s.{50,}", 48),
    ("[\\W_]*(?:contact|enquir(?:y|ies)|tel(?:ephone)?|phone|e-?mail|fax|\\ubb38\\s*\\uc758(?:\\ucc98)?|\\uc5f0\\ub77d\\ucc98|\\ub2f4\\ub2f9(?:\\uc790)?|\\uc804\\ud654)\\s*[:\\uff1a]", 34),
    ("[\\[<(\u{3010}\u{3008}]?\\s*(?:annex(?:e|ure)?|appendix|schedule|attachment|enclosure|\u{bd99}\\s*\u{c784}|\u{bcc4}\\s*\u{cca8}|\u{bcc4}\\s*\u{c9c0}|\u{bcc4}\\s*\u{d45c}|\u{bd80}\\s*\u{b85d}|\u{cca8}\\s*\u{bd80}|\u{cc38}\\s*\u{ace0})\\s*(?:(?:\u{c81c}\\s*)?#?\\s*\\d|\\s[a-z]\\b|\\s[ivx]+\\b)", 34),
    ("(?:[\\[<(\u{3010}\u{3008}]\\s*(?:annex(?:e|ure)?|appendix|attachment|enclosure|\u{bd99}\\s*\u{c784}|\u{bcc4}\\s*\u{cca8}|\u{bcc4}\\s*\u{c9c0}|\u{bcc4}\\s*\u{d45c}|\u{bd80}\\s*\u{b85d}|\u{cca8}\\s*\u{bd80}|\u{cc38}\\s*\u{ace0})\\s*(?:[#\\-\u{2013}]?\\s*\\d+)?\\s*[\\]>)\u{3011}\u{3009}]|(?:annex(?:e|ure)?|appendix|attachment|enclosure|\u{bd99}\\s*\u{c784}|\u{bcc4}\\s*\u{cca8}|\u{bcc4}\\s*\u{c9c0}|\u{bcc4}\\s*\u{d45c}|\u{bd80}\\s*\u{b85d}|\u{cca8}\\s*\u{bd80}|\u{cc38}\\s*\u{ace0})\\s*[#\\-\u{2013}]\\s*\\d+\\s*[.:)]?)\\s*\\S\\S", 34),
    ("(?:\u{bd99}\\s*\u{c784}|\u{bcc4}\\s*\u{cca8}|\u{bcc4}\\s*\u{c9c0}|\u{bd80}\\s*\u{b85d})(?:\\s*[:.]\\s*|\\s+)(?!.*\\d\\s*\u{bd80}\\W*(?:\u{b05d})?\\W*$)[^\\s\\d].*\\S", 32),
    ("\\W*(?:annex(?:e|ure)?|appendix|schedule|attachment|enclosure|\\ubd99\\s*\\uc784|\\ubcc4\\s*\\ucca8|\\ubcc4\\s*\\uc9c0|\\ubcc4\\s*\\ud45c|\\ubd80\\s*\\ub85d|\\ucca8\\s*\\ubd80|\\ucc38\\s*\\uace0|(?:\\ubcf4\\ub3c4|\\uc124\\uba85|\\ud574\\uba85|\\ucc38\\uace0)\\s*\\uc790\\ub8cc|(?:press|news)\\s+release)?[\\s\\d:.\\u2013-]*(?:[a-z]|[ivx]+)?\\W*$", 34),
    ("^\\W*see\\s+(?:also\\b|(?:annex|appendix|page|table|figure)\\b)|^\\s*\\([^()]*\\)\\W*$|^\\W*(?:\\ub05d|\\uc774\\uc0c1|end(?:\\s+of\\s+(?:the\\s+)?(?:document|report|file|text))?|fin)?\\W*$|\\u00a9|copyright|all\\s+rights\\s+reserved|^\\W*(?:[^:\\uff1a]{2,14}[:\\uff1a]\\s*)?\\d{4}\\s*[.\\ub144/-]\\s*\\d{1,2}\\s*[.\\uc6d4/-]\\s*\\d{1,2}\\s*[.\\uc77c]?\\W*(?:\\([^)]{1,4}\\))?\\W*$", 34),
    ("^\\W*(?:\\d{4}\\s*[.\\ub144/-]\\s*\\d{1,2}\\s*[.\\uc6d4/-]\\s*(?:\\d{1,2}\\s*[.\\uc77c]?)?|\\d{1,2}(?:st|nd|rd|th)?\\s+[a-z]{3,9}\\.?,?\\s+\\d{4}|[a-z]{3,9}\\.?\\s+\\d{1,2}(?:st|nd|rd|th)?,?\\s+\\d{4})\\W*$", 34),
    ("^.{8,}(?:(?:\\uc778|\\ub294|\\uc740|\\uc744|\\ud55c|\\ub41c|\\ub420|\\ud560)\\uc9c0|\\ub098\\uc694|\\uae4c\\uc694|\\uc2b5\\ub2c8\\uae4c|\\ub294\\uac00|(?:\\ubb34\\uc5c7|\\ub204\\uad6c|\\uc5b8\\uc81c|\\uc5bc\\ub9c8)\\uc778\\uac00|\\uc5b4\\ub5a4\\uac00)[\\s\\\"'\\u201d\\u2019)\\]\\u300d.]*$", 32),
    ("[?\\uff1f][\\s\\\"'\\u201d\\u2019)\\]\\u300d.]*$", 32),
    ("^(?:toc|contents|\u{baa9}\u{cc28}|\u{cc28}\u{b840}|inhalt|sommaire)[\\s_]*(?:20_)?(\\d)$", 34),
    ("(?:\\d|\\b[ivxl]{1,6})\\s*$", 32),
    ("(?:Q|\\ubb38|\\uc9c8\\ubb38)\\s*\\d*[.)]?\\s", 32),
    ("[\u{ac00}-\u{d7a3}]", 32),
    ("\\d", 32),
    ("\\d+", 32),
    ("\\s+", 32),
    ("\\s", 32),
    ("[^\\W\\d_]", 32),
    ("[\\d\\[\\]<>()]", 32),
    ("[A-Z]", 32),
    ("\\[?(\\d{1,3})((?:\\.0?\\d{1,3})*)\\.?\\s*[)\\]]?(?:\\s|$|[-\\u2013]\\s)", 32),
    ("\\W{0,2}(?:(?:annex|appendix|schedule|attachment|enclosure)(?:\\s+(?:\\d+|[A-Z]|[ivx]+)\\b|\\s*[:\\u2013\\u2014-]|$)|(?:\\ubd99\\s?\\uc784|\\ubcc4\\s?\\ucca8|\\ucc38\\s?\\uace0|\\ucca8\\s?\\ubd80|\\ubd80\\s?\\ub85d)(?=[\\s\\d\\]>\\u3011:.)]|$))", 34),
    ("(part|section|chapter|volume|module|unit|step|stage|phase|tool|question|table|figure)\\s+(?:\\d+|[A-Z]|[ivx]+)\\b", 34),
    ("\\s*([\\u25a1\\u25a0\\u25c7\\u25c6\\u25cb\\u25cf\\u25ce\\u25aa\\u25ab\\u2610\\u2751\\u274d\\u25b6\\u25b7\\u3141\\u3147\\u2022\\u2756\\u25a3<\\u3008\\u300a\\[\\u3010\\u2329])", 32),
    ("[\u{1100}-\u{11ff}\u{2e80}-\u{a4cf}\u{ac00}-\u{d7a3}\u{f900}-\u{faff}\u{ff00}-\u{ff60}]", 32),
    ("(?:(?:table|list) of )?contents?(?: page)?$|\u{baa9}\\s*\u{cc28}$|\u{cc28}\\s*\u{b840}$", 34),
    ("\\S@\\S|\\bwww\\.|://", 34),
    ("[A-Za-z]\\d|\\d[A-Za-z]|[_/\\\\]|-.*-|\\w\\.\\w", 32),
    ("[:\\uff1a]\\s*[^\\w\\s]{0,2}\\s*\\d", 32),
    ("(?<![\\d\\s])\\s*[:\\uff1a]\\s*\\S", 32),
    ("\\W{0,2}(?:\\d{1,3}(?:\\.\\d{1,3})*|\\w)[.)]\\s*", 32),
    ("\\[\\^e?\\d+\\]", 32),
    ("\\((?:\\d{1,2}|[a-z]|[ivx]+|[\\uac00-\\ud558])\\)", 32),
    ("(?:\\d{1,2}|[a-z]|[\\uac00-\\ud558])\\)\\s", 32),
    ("[IVX]{1,5}\\.\\s|[\\u2160-\\u216b]", 32),
    ("[A-Z]\\.\\s", 32),
    ("(?:[a-z]|[ivx]{2,5})\\.\\s", 32),
    ("[\\uac00\\ub098\\ub2e4\\ub77c\\ub9c8\\ubc14\\uc0ac\\uc544\\uc790\\ucc28\\uce74\\ud0c0\\ud30c\\ud558]\\.\\s", 32),
    ("[\\u2460-\\u2473\\u2776-\\u277f\\u2780-\\u2793\\U000f02b1-\\U000f02c4]", 32),
    ("[\u{3040}-\u{30ff}\u{3400}-\u{9fff}\u{ac00}-\u{d7a3}]", 32),
    ("^\\W*(?:\\d{1,3}(?:\\.\\d{1,3})*[.)]?|[A-Za-z][.)]|\\(?[ivxIVX]{1,5}[.)])\\s+", 32),
    ("(\\d{1,3}(?:\\.\\d{1,3})*)[.)]?\\s", 32),
    ("\\W*[(\\[\\u201c\\\"].*[)\\]\\u201d\\\"]\\W*", 32),
    ("\\S@\\S|https?://|\\bwww\\.", 32),
    ("\\W*(?:\\d{1,2}(?:st|nd|rd|th)?\\s+)?[^\\W\\d_]{3,9}\\.?,?\\s+(?:19|20)\\d\\d\\W*", 34),
    ("[.\u{3002}]\\s*$|(?:\u{b2e4}|\u{b2c8}\u{b2e4})\\s*[.\u{3002}]?\\s*$", 32),
    ("[^\\d:\\uff1a]{2,40}[:\\uff1a]\\s*\\S.*", 32),
    ("(\\D.*?)[\\s.]+(\\d{1,3})", 32),
    ("\\s*[^\\W\\d_]{3,20} (?:\\d{1,3}|[A-Z]|[IVXL]{1,6})\\s*[:\\uff1a]\\s*[^\\W\\d_]{2}", 32),
    ("\\W{0,2}([^\\W\\d_]{2,20})\\s+(\\d{1,3}|[IVXL]{1,6}|[A-Z])(?![\\w.]\\w|\\w)", 32),
    ("(?:19|20)\\d\\d\\b", 32),
    ("\\d+\\s*(?:st|nd|rd|th|%|\\uc77c|\\uc6d4|\\ub144)", 32),
    ("[^\\W\\d_]{2}", 32),
    ("[)\\]].", 32),
    ("(?=\\S*(?:\\d|[A-Z]{2}))\\S+-\\S+-\\S+-\\S", 32),
    ("\\s*\\n\\s*", 32),
    ("\\W+", 32),
    ("[<\\u3008\\u300a\\[\\u3010(]?\\s*(?:\\ubd99\\s?\\uc784|\\ubcc4\\s?\\ucca8|\\ubcc4\\s?\\uc9c0|\\ucc38\\s?\\uace0|\\ucca8\\s?\\ubd80|\\ubd80\\s?\\ub85d|\\ubcc4\\s?\\ud45c)\\s*(?:\\uc790\\ub8cc)?\\s*(\\d{0,2})(?=[\\s\\]>\\u3011:.)-]|$)", 32),
    ("\\uc81c\\s*(\\d+)\\s*\\ud3b8", 32),
    ("\\uc81c\\s*(\\d+)\\s*\\uc7a5", 32),
    ("\\uc81c\\s*(\\d+)\\s*\\uc808", 32),
    ("\\uc81c\\s*(\\d+)\\s*\\uc870", 32),
    ("\\d{1,2}\\.\\d{1,2}\\.(\\d{1,2})\\.?(?=\\s)", 32),
    ("\\d{1,2}\\.(\\d{1,2})\\.?(?=\\s)", 32),
    ("(\\d{1,2})\\.(?!\\d)", 32),
    ("(\\d{1,2})\\)", 32),
    ("\\((\\d{1,2})\\)", 32),
    ("(\\d{1,2})(?=\\s+\\S)(?!\\s*(?:(?:\\uc6d4|\\uc77c|\\ub144|\\uac1c|\\uba85)(?=[\\s,.)~\\u223c-]|$)|%))", 32),
    ("([\\uac00-\\ud7a3])\\.(?=\\s)", 32),
    ("([\\uac00-\\ud7a3])\\)", 32),
    ("\\(([\\uac00-\\ud7a3])\\)", 32),
    ("([\\u2160-\\u2169])", 32),
    ("([IVX]{1,4})\\.(?=\\s)", 32),
    ("([\\u2460-\\u2473])", 32),
    ("([\\u2776-\\u277f])", 32),
    ("([\\u2780-\\u2789])", 32),
    ("([\\u278a-\\u2793])", 32),
    ("([\\U000f02b1-\\U000f02c4])", 32),
    ("([\\uac00-\\ud7a3])(?=\\s+[^\\W\\d_]{2})", 32),
    ("([<\\u3008\\uff1c\\u300a\\u226a\\[\\uff3b\\u3010])", 32),
    ("[<\\u3008\\u300a\\[\\u3010(]?\\s*((?:[^\\W\\d_]+\\s?){1,3}?)\\s*(\\d{1,2})(?!\\d)(?=[\\s\\]>\\u3009\\u300b\\u3011:.)-]|\\ud638|$)", 32),
    ("[(\\[<\\uff08\\u3010].{1,40}[)\\]>\\uff09\\u3011]", 32),
    ("[<\\u3008\\u300a\\[\\u3010(]\\s*[^<>\\u3008\\u3009\\u300a\\u300b\\[\\]\\u3010\\u3011()]{1,12}[>\\u3009\\u300b\\]\\u3011)]", 32),
    ("[\\s<\\u3008\\u300a\\[\\u3010\\u25a1\\u25a0\\u25cb\\u25cf\\u25c6\\u25c7]*(?:\\ubaa9\\s*\\ucc28|\\ucc28\\s*\\ub840|\\uc21c\\s*\\uc11c|contents)[\\s>\\u3009\\u300b\\]\\u3011]*", 34),
    ("[(\\[<\\uff08\\u3010].*[)\\]>\\uff09\\u3011]", 32),
    ("(?:\\ub2e4|\\uc138\\uc694|\\ud574\\uc694|\\uc5b4\\uc694|\\uc544\\uc694|\\uc5d0\\uc694|\\uc608\\uc694|\\uc2b5\\ub2c8\\uae4c|\\uc2dc\\uc624)\\s*[.\\u3002!?]?\\s*$|[,\\uff0c]\\s*$", 32),
    ("[(\\uff08][^()\\uff08\\uff09]*[)\\uff09]", 32),
    ("(?<=\\S)(?:\\s+(?:\\u203b|\\*{1,3}(?=\\s)).*|\\s*[<\\uff1c\\u3008][^<>\\uff1c\\uff1e\\u3008\\u3009]*[>\\uff1e\\u3009]\\s*)$", 48),
    ("[^\\W_]", 32),
    ("^\\W|[:\\uff1a]", 32),
    ("\\W?\\s*(?:\\ubd99\\s?\\uc784|\\ubcc4\\s?\\ucca8|\\ucc38\\s?\\uace0|\\ucca8\\s?\\ubd80)\\s*\\W?\\s*(\\d{1,2})\\.\\s", 32),
    ("\\W*(?:\\ubd99\\s?\\uc784|\\ubcc4\\s?\\ucca8|\\ubcc4\\s?\\uc9c0|\\ubcc4\\s?\\ud45c|\\ucc38\\s?\\uace0|\\ucca8\\s?\\ubd80|\\ubd80\\s?\\ub85d|\\uc11c\\s?\\uc2dd)", 32),
    ("(?:[A-Za-z]|\\uc9c8?\\ubb38|\\ub2f5\\ubcc0?)\\s?\\d{0,3}\\s?[.:)]|[\\ue000-\\uf8ff\\U000f0000-\\U0010ffff]", 32),
    ("(?:\\ub2e4|\\uc138\\uc694|\\ud574\\uc694|\\uc5b4\\uc694|\\uc544\\uc694)\\s*[.\\u3002!]?\\s*$|[,\\uff0c]\\s*$", 32),
    ("[.!?\\u3002\\u2026:\\uff1a][\\\"'\\u201d\\u2019\\u300d\\u300f)\\]]*\\s*$", 32),
    ("\\W{0,3}(?:19|20)\\d\\d\\s*(?:[.\\u2024\\u00b7/-]|\\ub144)\\s*(?:\\d{1,2}\\s*(?:[.\\u2024\\u00b7/-]|\\uc6d4)?)?\\s*(?:\\d{1,2}\\s*(?:\\.|\\uc77c)?)?\\s*(?:\\(.\\))?\\W{0,3}", 32),
    ("(?:[\\s.\\u00b7\\u2026\\u22ef\\u2024\\u2025\\u30fb-]{2,}|\\s)-?\\s*\\d{1,3}\\s*-?\\s*$", 32),
    ("\\W{0,2}\\s*(?:\\ubd99\\s?\\uc784|\\ubcc4\\s?\\ucca8|\\ubcc4\\s?\\uc9c0|\\ucc38\\s?\\uace0|\\ucca8\\s?\\ubd80|\\ubd80\\s?\\ub85d)", 32),
    ("(?:\\d{1,2}|[\\uac00-\\ud558]|[IVX]{1,4})\\s*[.)]|[\\u2160-\\u216b\\u2460-\\u2473\\u2776-\\u2793\\U000f02b1-\\U000f02c4\\u25a1\\u25a0\\u25cb\\u25cf\\u25c6\\u25c7]|\\uc81c\\s*\\d+\\s*[\\uc7a5\\uc808\\ud3b8\\uc870]", 32),
    ("\\s*\\uc218\\s*\\uc2e0\\s*(?:\\uc790|\\ucc98)?\\s*(?:[:\\uff1a]\\s*|\\s+)\\S", 32),
    ("\\s*\\uc81c\\s*\\ubaa9\\s*(?:[:\\uff1a]\\s*|\\s+)\\S", 32),
    ("\\ub05d\\s*\\.\\s*$", 32),
    ("\\W{0,2}\\s*(?:\\uae30\\uc548\\uc790|\\uae30\\uc548\\ucc45\\uc784\\uc790|\\uac80\\ud1a0\\uc790|\\uacb0\\uc7ac\\uc790|\\ud611\\uc870\\uc790)(?:\\s|$)|\\s*\\uc2dc\\s*\\ud589\\s+\\S.*-\\s*\\d+", 32),
    ("[-\\u2013\\u2014]\\s*[^\\W\\d_]|[-\\u2013\\u2014]\\s+\\S", 32),
    ("\\S\\s+[-\\u2013\\u2014]$|[^\\W\\d_)\\]][-\\u2013\\u2014]$", 32),
    ("(?:\\.{2,}|\\u2026|\\u22ef)\\s*$", 32),
    ("^(?!.*sub)title(?!.*sub)", 34),
    ("\\s*(?:[-\\u2013\\u2022\\u00b7\\u25cb\\u25cf\\u25aa*]|\\(?(?:\\d{1,2}|[a-zA-Z]|[ivx]{1,4}|[\\uac00-\\ud7a3])[.)]|[\\u2460-\\u2473])\\s*\\S", 32),
    ("(?:(?:table|list) of )?contents?(?: page)?$|\u{baa9}\\s*\u{cc28}$|\u{cc28}\\s*\u{b840}$", 34),
    ("\\W?(?:\\d{1,3}|\\w)[.)]\\s", 32),
    ("\\W{0,2}(?:(?:part|section|chapter|module|unit|step|stage|phase)\\s+)?(?:1(?:\\.0)?|A|I|\\uac00|\\u2460|\\u2160)(?:[\\s.):]|$)", 34),
    ("^\\W*(?:table of )?(?:contents?|introduction|background|summary|executive summary|foreword|preface|abstract|overview|purpose|scope|aims?|definitions?|acknowledge?ments?|references|appendix|annex|schedule|notes?|cynnwys|cyflwyniad|cefndir|crynodeb|rhagair|\u{baa9}\\s*\u{cc28}|\u{cc28}\\s*\u{b840}|\u{ac1c}\\s*\u{c694}|\u{ba38}\u{b9ac}\u{b9d0}|\u{c11c}\\s*\u{b860}|\u{bc30}\\s*\u{acbd})\\b.{0,14}$", 34),
    ("[.!?;]\\s+\\S*[^\\W\\d_]|[.\\u2026]{3}|_{3}", 32),
    ("[\\[(\\u201c\\\"]\\s*[^\\W\\d_]{3,}", 32),
    ("\\D.*?[\\s.]+(?:[ivxl]{1,6}|\\d{1,3})", 32),
    ("[A-Z]\\s?[:\\uff1a.]\\s+(?=\\S.*\\?$)", 32),
    ("[^\\W\\d_]{2}", 32),
    ("(\\(?)(\\d{1,2}|[IVXLC]{1,6}|[ivxlc]{1,6}|[A-Z]|[a-z]|[\\uac00-\\ud7a3])([.)]+)(?=\\s)", 32),
    ("[.,;:!\\u3002\\uff1a\\uff1b]$|[;,]\\s*(?:and/or|and|or)$", 34),
    ("\\W{0,2}(?:annex|appendix|schedule|attachment|enclosure)\\s+(?:\\d+|[A-Z]|[ivx]+)\\W{0,2}$", 34),
    ("\\[?(\\d{1,3})((?:\\.0?\\d{1,3})*)\\.?\\s*[)\\]]?(?:\\s|$|[-\\u2013]\\s)", 32),
    ("toc\\s*\\d", 34),
    ("[\\s.\\u2026]+\\d{1,3}$", 32),
    ("\\d+", 32),
    ("^\\W*(?:\\d{4}\\s*[.\\ub144/-]\\s*\\d{1,2}\\s*[.\\uc6d4/-]\\s*(?:\\d{1,2}\\s*[.\\uc77c]?)?|\\d{1,2}(?:st|nd|rd|th)?\\s+[a-z]{3,9}\\.?,?\\s+\\d{4}|[a-z]{3,9}\\.?\\s+\\d{1,2}(?:st|nd|rd|th)?,?\\s+\\d{4})\\W*$", 34),
    ("^\\s*[\\[(<\u{3008}]?\\s*(\u{adf8}\u{b9bc}|\u{c0ac}\u{c9c4}|\u{b3c4}\u{d45c}|\u{d45c}|Figure|Fig\\.|Table|Photo)\\s*[\\]\\)>\u{3009}\\d.:]", 34),
    ("\\W*(?:\\d{1,2}(?:st|nd|rd|th)?\\s+)?[^\\W\\d_]{3,9}\\.?,?\\s+(?:19|20)\\d\\d\\W*$", 32),
    ("<?(?:mailto:)?(?:https?://\\S+|www\\.\\S+|[\\w.+-]+@[\\w-]+(?:\\.[\\w-]+)+)>?[.,;]?", 34),
    ("[a-z\\u00df-\\u00f6\\u00f8-\\u00ff](?![A-Z\\u00c0-\\u00de]|-[A-Z])", 32),
    ("\\w{1,5}[.)]\\s", 32),
    ("\\s", 32),
    ("^\\W*(?:part|section|chapter|volume|module|unit|step|stage|phase)\\s+(\\d{1,3})\\b", 34),
    ("^\\s*\\[?(\\d{1,3})[.)\\]]?\\s", 32),
    ("^\\W*(?:table of )?(?:contents?|introduction|background|summary|executive summary|foreword|preface|abstract|overview|purpose|scope|aims?|definitions?|acknowledge?ments?|references|appendix|annex|schedule|notes?|cynnwys|cyflwyniad|cefndir|crynodeb|rhagair|\u{baa9}\\s*\u{cc28}|\u{cc28}\\s*\u{b840}|\u{ac1c}\\s*\u{c694}|\u{ba38}\u{b9ac}\u{b9d0}|\u{c11c}\\s*\u{b860}|\u{bc30}\\s*\u{acbd})\\b.{0,14}$", 34),
    ("(\\W*)((?:\\d+\\.)*)(\\d+|[A-Za-z]{1,5})(\\W*)$", 32),
    ("(?:toc|contents|verzeichnis|\\ubaa9\\ucc28)\\s*\\d", 34),
    ("\\W*(?:\\d{1,2}(?:st|nd|rd|th)?\\s+)?[^\\W\\d_]{3,9}\\.?,?\\s+(?:19|20)\\d\\d\\W*", 34),
    ("\\W*([^\\d:\\uff1a]{2,40}?)\\s*[:\\uff1a]\\s*\\S", 32),
    ("[\\W_]+", 32),
    ("\\b[IVXivx]+$", 32),
    ("\\W?\\s*(?:\\uc81c\\s*)?(?:\\d{1,2}|[\\uac00-\\ud558]|[\\u2160-\\u216b]|[IVX]{1,4}|[\\u2460-\\u2473]|[\\u2776-\\u2793]|[\\U000f02b1-\\U000f02c4]|[A-Z])\\s*[.)]?\\s*\\W?|[^\\W\\d]{1,8}\\s?\\d{1,2}\\s*[.)]?", 32),
    ("[^\\w\\s]{1,2}", 32),
    ("[(\\uff08][^()\\uff08\\uff09]*[)\\uff09]", 32),
    ("\\W*\\ub2e8\\s*\\uc704\\s*[:\\uff1a]", 32),
    ("\\W*(?:\\d{1,2}(?:st|nd|rd|th)?\\s+)?[^\\W\\d_]{3,9}\\.?,?\\s+(?:19|20)\\d\\d\\W*$", 32),
    ("\\W*(?:and|\\uacfc|\\uc640|\\ubc0f)\\W*$", 34),
];
pub const TCL_HEAD: usize = 0;
pub const TCL_LABEL: usize = 1;
pub const TCL_TAIL: usize = 2;
pub const PGNUM_END: usize = 3;
pub const ADDRESS: usize = 4;
pub const NUMROW: usize = 5;
pub const REMARK_LINE: usize = 6;
pub const CONTACT_RE: usize = 7;
pub const ANNEX_ID: usize = 8;
pub const ANNEX_WIDE: usize = 9;
pub const ANNEX_OWN: usize = 10;
pub const ANNEX_WORD: usize = 11;
pub const CLOSING: usize = 12;
pub const DATE_LINE: usize = 13;
pub const QUESTION: usize = 14;
pub const QMARK: usize = 15;
pub const TOC_STYLE: usize = 16;
pub const ENDNUM: usize = 17;
pub const QPREFIX: usize = 18;
pub const HANGUL: usize = 19;
pub const DIGIT: usize = 20;
pub const NUMS: usize = 21;
pub const WS: usize = 22;
pub const WSONE: usize = 23;
pub const NOTNUMALPHA: usize = 24;
pub const NOBR: usize = 25;
pub const UPPERAZ: usize = 26;
pub const LR_DEC: usize = 27;
pub const LR_ANNEX: usize = 28;
pub const LR_WORD: usize = 29;
pub const LR_GLYPH: usize = 30;
pub const LR_WIDE: usize = 31;
pub const LR_CONTENTS: usize = 32;
pub const LR_ADDR: usize = 33;
pub const LR_CODE: usize = 34;
pub const LR_VALUE: usize = 35;
pub const LR_LABELLED: usize = 36;
pub const LR_MARK: usize = 37;
pub const LR_REF: usize = 38;
pub const LR_FAM0: usize = 39;
pub const LR_FAM1: usize = 40;
pub const LR_FAM2: usize = 41;
pub const LR_FAM3: usize = 42;
pub const LR_FAM4: usize = 43;
pub const LR_FAM5: usize = 44;
pub const LR_FAM6: usize = 45;
pub const DP_CJK: usize = 46;
pub const DP_MARK: usize = 47;
pub const DP_NUM: usize = 48;
pub const DP_WRAPPED: usize = 49;
pub const DP_CONTACT: usize = 50;
pub const DP_DATE: usize = 51;
pub const DP_SENT: usize = 52;
pub const DP_FIELD: usize = 53;
pub const DP_PAGE_END: usize = 54;
pub const TK_LABEL: usize = 55;
pub const TK_COUNTED: usize = 56;
pub const YEAR: usize = 57;
pub const ORD: usize = 58;
pub const TWOLET: usize = 59;
pub const CLOSEBR: usize = 60;
pub const HYPH4: usize = 61;
pub const LNWS: usize = 62;
pub const NONWORDS: usize = 63;
pub const HL_ANNEX: usize = 64;
pub const HL_FAM0: usize = 65;
pub const HL_FAM1: usize = 66;
pub const HL_FAM2: usize = 67;
pub const HL_FAM3: usize = 68;
pub const HL_FAM4: usize = 69;
pub const HL_FAM5: usize = 70;
pub const HL_FAM6: usize = 71;
pub const HL_FAM7: usize = 72;
pub const HL_FAM8: usize = 73;
pub const HL_FAM9: usize = 74;
pub const HL_FAM10: usize = 75;
pub const HL_FAM11: usize = 76;
pub const HL_FAM12: usize = 77;
pub const HL_FAM13: usize = 78;
pub const HL_FAM14: usize = 79;
pub const HL_FAM15: usize = 80;
pub const HL_FAM16: usize = 81;
pub const HL_FAM17: usize = 82;
pub const HL_FAM18: usize = 83;
pub const HL_FAM19: usize = 84;
pub const HL_FAM20: usize = 85;
pub const HL_BRACKET: usize = 86;
pub const HL_LABEL: usize = 87;
pub const HL_UNIT: usize = 88;
pub const HL_ANNEX_ALONE: usize = 89;
pub const TOC_LABEL: usize = 90;
pub const HC_UNIT: usize = 91;
pub const HC_SENT: usize = 92;
pub const HK_ASIDE: usize = 93;
pub const HK_NOTE: usize = 94;
pub const HK_LETTER: usize = 95;
pub const RAISEDBAD: usize = 96;
pub const HC_FIRST: usize = 97;
pub const HC_ANNEXED: usize = 98;
pub const HC_ASKED: usize = 99;
pub const HC_ENDS: usize = 100;
pub const HC_STOP: usize = 101;
pub const HF_DATE: usize = 102;
pub const HF_TAIL: usize = 103;
pub const HF_ANNEX: usize = 104;
pub const HF_NUMBERED: usize = 105;
pub const LT_ADDRESSEE: usize = 106;
pub const LT_SUBJECT: usize = 107;
pub const LT_END: usize = 108;
pub const LT_APPROVAL: usize = 109;
pub const ST_DASH_OPEN: usize = 110;
pub const ST_DASH_CLOSE: usize = 111;
pub const ST_ELLIPSIS_END: usize = 112;
pub const ST_TITLE_STYLE: usize = 113;
pub const HT_MARKED: usize = 114;
pub const LR_CONTENTSTITLE: usize = 115;
pub const DW_NUM: usize = 116;
pub const LR_FIRSTNO: usize = 117;
pub const OL_USUAL: usize = 118;
pub const DP_INNER: usize = 119;
pub const TK_REMARK: usize = 120;
pub const TK_ROMANPAGE: usize = 121;
pub const TK_QA: usize = 122;
pub const LT2_ALNUM2: usize = 123;
pub const LT2_SERIES: usize = 124;
pub const LT2_TITLEEND: usize = 125;
pub const LT2_SIBLABEL: usize = 126;
pub const LT2_DEC: usize = 127;
pub const LT2_TOCSTYLE: usize = 128;
pub const LT2_TRAILNUM: usize = 129;
pub const LT2_DIGITS: usize = 130;
pub const LT2_DATELINE: usize = 131;
pub const LT2_RX201: usize = 132;
pub const LT2_WHEN: usize = 133;
pub const LT2_ADDRESS: usize = 134;
pub const LT2_SMALL: usize = 135;
pub const LT2_SHORTNUM: usize = 136;
pub const LT2_WS: usize = 137;
pub const LT2_WORDNO: usize = 138;
pub const LT2_DECNO: usize = 139;
pub const LT2_USUAL: usize = 140;
pub const LT2_LSNUM: usize = 141;
pub const LT2_LSTOC: usize = 142;
pub const LT2_DATE: usize = 143;
pub const LT2_LABELLED: usize = 144;
pub const LT2_NONWORD: usize = 145;
pub const LT2_ROMANEND: usize = 146;
pub const HB_ORD: usize = 147;
pub const HB_GLYPH: usize = 148;
pub const HB_ASIDE: usize = 149;
pub const HB_UNITROW: usize = 150;
pub const MT_WHEN: usize = 151;
pub const MT_AND: usize = 152;

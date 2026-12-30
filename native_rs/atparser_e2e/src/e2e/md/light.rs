// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use super::rg::*;
use crate::structure::re::{Caps, Mode, F_I, F_S};
use crate::util::R;

fn cands(s: &[char], extra: &str) -> Vec<usize> {
    let mut v = vec![0usize];
    for (i, &c) in s.iter().enumerate() {
        if i > 0 && s[i - 1] == '\n' {
            v.push(i);
        } else if i > 0 && !extra.is_empty() && extra.contains(c) {
            v.push(i);
        }
    }
    if !s.is_empty() && s[s.len() - 1] == '\n' {
        v.push(s.len());
    }
    v
}
fn find(p: &'static str, fl: u32, s: &[char], at: &[usize]) -> R<Vec<Caps>> {
    let re = get(p, fl)?;
    let (mut out, mut end) = (vec![], 0usize);
    for &i in at {
        if i < end {
            continue;
        }
        if let Some(c) = exec(&re, s, i, Mode::Match, false)? {
            end = (c[1] as usize).max(i + 1);
            out.push(c);
        }
    }
    Ok(out)
}

fn on(s: &[char], at: &[usize], ok: impl Fn(usize, char, char) -> bool) -> Vec<usize> {
    at.iter()
        .copied()
        .filter(|&i| {
            let c = s.get(i).copied().unwrap_or('\0');
            let b = s[i.min(s.len())..].iter().copied().find(|&c| c != ' ' && c != '\t').unwrap_or('\0');
            ok(i, c, b)
        })
        .collect()
}
fn run_of(s: &[char], set: &str, n: usize) -> bool {
    let mut k = 0;
    for i in 0..s.len() {
        k = if i > 0 && s[i] == s[i - 1] { k + 1 } else { 1 };
        if k >= n && set.contains(s[i]) {
            return true;
        }
    }
    false
}

fn starts(s: &[char], i: usize, w: &str) -> bool {
    s[i.min(s.len())..].iter().copied().zip(w.chars()).filter(|(a, b)| a == b).count() == w.len()
}

macro_rules! bol { () => { r"(?<![^\n])" }; }
macro_rules! eol { () => { r"(?![^\n])" }; }

const QUICK: &str = concat!(bol!(), r"(?:h[1-6]|\*+[ \t]|[ \t]*[=.#:|]|[^\w\s]{3})");
const SHOWN: &str = concat!(bol!(), r"([ \t]*)(`{3,}|~{3,})[^`\n]*\n(?s:.)*?", bol!(), r"\1?[ \t]*\2[`~]*[ \t]*", eol!(), r"|(?:(?<=\n\n)|(?<=[\]+]\n))(-{4,}|\.{4,})\n(?s:.)*?\n\3", eol!(),
    r"|<(code|pre|syntaxhighlight|source|file)\b[^<>]*>(?s:.)*?</\4>|\{code[^{}]*\}(?s:.)*?\{code\}|", bol!(), r"[ \t]*#\+begin_(\w+)(?s:.)*?", bol!(), r"[ \t]*#\+end_\5");
const SHOWN_S: &str = concat!(bol!(), r"([ \t]*)(`{3,}|~{3,})[^`\n]*\n.*?", bol!(), r"\1?[ \t]*\2[`~]*[ \t]*", eol!(), r"|(?:(?<=\n\n)|(?<=[\]+]\n))(-{4,}|\.{4,})\n.*?\n\3", eol!(),
    r"|<(code|pre|syntaxhighlight|source|file)\b[^<>]*>.*?</\4>|\{code[^{}]*\}.*?\{code\}|", bol!(), r"[ \t]*#\+begin_(\w+).*?", bol!(), r"[ \t]*#\+end_\5");
const TAGS: &str = r"<(/?)(code|pre|syntaxhighlight|source|file|nowiki|html|math|tt|kbd|samp|gallery|blockquote|ref(?![^<>]*/>))\b|\{code\b(:?)|#\+(begin|end)_";
const TICKS: &str = r"(?:\A|(?<=\n\n))(\S.*)\n(`{4,}|~{4,})(?=[ \t]*\n)";
const ATX: &str = concat!(bol!(), r"#{1,6}[ \t]+\S");
const MDLINK: &str = concat!(r"\]\([^()\s]+\)|", bol!(), r"\|?[ \t]*:?-{3,}:?[ \t]*(?:\|[ \t]*:?-{3,}:?[ \t]*)+\|?[ \t]*", eol!());
const DOTS_H: &str = concat!(bol!(), r"h[1-6](?:\([^()\n]*\)|\{[^{}\n]*\}|\[[^\[\]\n]*\]|[<>=])*\.[ \t]+\S");
const DOTS_S: &str = concat!(r"(?:\{(?:code|noformat|quote|panel|info|note|color|anchor|toc)\b[^{}\n]*\})|(?:", bol!(), r"\|\|.*\|\|[ \t]*", eol!(), r")|(?:", bol!(),
    r"(?:bq|bc|fn\d+|p)(?:\([^()\n]*\))?\.\.?[ \t]+\S)|(?:", bol!(), r"\|_\.)|(?:", bol!(), r"\*+[ \t]+\S)|(?:", bol!(), r"#+[ \t]+\S)");
const ORG_H: &str = concat!(bol!(), r"\*+[ \t]+\S");
const ORG_S: &str = concat!(r"(?:", bol!(), r"[ \t]*#\+(?:[Tt][Ii][Tt][Ll][Ee]|[Aa][Uu][Tt][Hh][Oo][Rr]|[Dd][Aa][Tt][Ee]|[Oo][Pp][Tt][Ii][Oo][Nn][Ss]|[Ssſ][Tt][Aa][Rr][Tt][Uu][Pp]|[Ll][Aa][Nn][Gg][Uu][Aa][Gg][Ee]|[Pp][Rr][Oo][Pp][Ee][Rr][Tt][Yy]|[Ss][Ee][Tt][Uu][Pp][Ff][Ii][Ll][Ee]|[Ii][Nn][Cc][Ll][Uu][Dd][Ee]|[Cc][Aa][Pp][Tt][Ii][Oo][Nn]|[Nn][Aa][Mm][Ee]|[Rr][Ee][Ss][Uu][Ll][Tt][Ss]|[Aa][Tt][Tt][Rr]_\w+|[Bb][Ee][Gg][Ii][Nn]_\w+|[Tt][Bb][Ll][Ff][Mm]|[Ff][Ii][Ll][Ee][Tt][Aa][Gg][Ss]|[Ee][Mm][Aa][Ii][Ll])\b.*", eol!(), r")|(?:", bol!(), r"[ \t]*:PROPERTIES:[ \t]*", eol!(), r")");
const ADOC_H: &str = concat!(r"(?:\A|(?<=\n\n)|(?<=\]\n))={1,6}[ \t]+(?!.*[ \t]=+[ \t]*", eol!(), r")[^=\s].*", eol!());
const ADOC_S: &str = concat!(r"(?:", bol!(), r"\[(?:source|listing|NOTE|TIP|IMPORTANT|WARNING|CAUTION|quote|verse|cols|options|%|horizontal|abstract|discrete|appendix|width|separator|format|role|start|\[|[#.]\w)[^\n]*\]", eol!(), r")|(?:", bol!(), r"\|={3,}", eol!(),
    r")|(?:", bol!(), r"(?:include|image|video|audio|ifdef|ifndef|endif|ifeval|toc)::\S*\[[^\n]*\]", eol!(), r")|(?:\b(?:link|xref|kbd|footnote|pass):[^\s\[\]]*\[[^\]\n]+\])|(?:", bol!(), r":[a-z][\w-]*:(?:[ \t]+\S.*)?", eol!(), r"\n(?=:|\n|=))");
const WIKI_H: &str = concat!(bol!(), r"[ \t]*(={1,6})[ \t]*[^=\s](?:.*[^=\s])?[ \t]*\1[ \t]*", eol!());
const WIKI_S: &str = concat!(r"(?:", bol!(), r":*\{\|)|(?:'''[^'\n]+''')|(?:\[\[[^\[\]\n]+\]\])|(?:", bol!(), r"\{\{)|(?:<ref\b)|(?:__(?:NO)?TOC__)|(?:\[https?://[^\s\]]+[ \t][^\]\n]+\])|(?:<(?:nowiki|syntaxhighlight)\b)|(?:", bol!(),
    "(?:<span id=\"[^\"\\n]*\"></span>\\n(?==)))|(?:\\{\\{[^{}\\n]+\\}\\})|(?:''[^'\\n]+'')");
const RST_H: &str = r#"(?:\A|\n[ \t]*\n|(?:\n|\A(?=.{4}))([^\w\s])\1{2,}[ \t]*\n)[^\s].*\n([=\-~^"'`#*+.:_])\2{2,}[ \t]*(?=\n|\Z)"#;
const RST_S: &str = concat!(r"(?:", bol!(), r"[ \t]*\.\. (?:[A-Za-z][\w:+.-]*) ?::(?:[ \t]|", eol!(), r"))|(?:", bol!(), r"\.\. _[^:\n]+:(?:[ \t]|", eol!(), r"))|(?:", bol!(), r"\.\. \|[^|\n]+\|[ \t]+[\w-]+::)|(?:", bol!(),
    r"\.\. \[[#*\w.-]+\][ \t])|(?:(?<![\w`]):[a-z][\w:+-]*:`[^`\n]+`)|(?:`[^`<\n]+<[^<>\n]+>`__?(?!\w))|(?:(?<!`)`[^`\n]+`__?(?!\w))|(?:::[ \t]*\n[ \t]*\n[ \t]+\S)|(?:", bol!(), r"={2,}(?: +={2,})+[ \t]*", eol!(), r")");
const DOKU_S: &str = concat!(r"(?:", bol!(), r" {2,}[*\-][ \t]*\S)|(?:", bol!(), r"[\^|].*[\^|][ \t]*", eol!(), r#")|(?:\[\[[^\[\]\n]+\]\])|(?:\{\{[^{}\n]+\}\})|(?:''[^'\n]+'')|(?:(?<!:)//\w[^/\n]*//)|(?:\\\\ )|(?:%%)|(?:<(?:nowiki|del|sub|sup)>)"#);
const UNDER: &str = r#"(?:\A|(?<=\n\n))(\S.*)\n(([~^"'`#*+.:_])\3{3,})(?=[ \t]*(?:\n|\Z))"#;

fn wide_len(x: &str) -> usize {
    crate::e2e::mail::pystr::dw(x)
}

pub fn is_light(text: &str, named: bool) -> R<bool> {
    let text: String = text.split('\n').map(|x| x.trim_end_matches([' ', '\t'])).collect::<Vec<_>>().join("\n");
    let mut s = chars(&text);
    let n = s.len();
    if n > 3_000_000 {
        return Ok(false);
    }
    let lines = cands(&s, "");
    let quick = get(QUICK, 0)?;
    let mut any = false;
    for &i in &lines {
        if exec(&quick, &s, i, Mode::Match, false)?.is_some() {
            any = true;
            break;
        }
    }
    if !any {
        return Ok(false);
    }
    let mut open: std::collections::HashMap<String, i64> = Default::default();
    if text.contains('<') || text.contains('{') || text.contains("#+") {
        for c in find(TAGS, F_I, &s, &(0..s.len()).filter(|&i| matches!(s[i], '<' | '{' | '#')).collect::<Vec<_>>())? {
            let (name, up) = if let Some(g) = grp(&s, &c, 2) {
                (g.to_lowercase(), grp(&s, &c, 1).map_or(true, |x| x.is_empty()))
            } else if let Some(g) = grp(&s, &c, 4) {
                ("#+".to_string(), g.to_lowercase() == "begin")
            } else {
                ("{".to_string(), grp(&s, &c, 3).map_or(false, |x| !x.is_empty()))
            };
            *open.entry(name).or_insert(0) += if up { 1 } else { -1 };
        }
    }
    let unclosed: i64 = open.values().filter(|&&x| x > 0).sum();
    if (n as f64) * (unclosed as f64) > 3e8 {
        return Ok(false);
    }
    if text.contains("````") || text.contains("~~~~") {
        let found = find(TICKS, 0, &s, &on(&s, &lines, |i, _, _| i == 0 || i >= 2 && s[i - 2] == '\n'))?;
        if !found.is_empty() {
            let (mut out, mut at) = (String::new(), 0usize);
            for c in found {
                let (g1, g2) = (grp(&s, &c, 1).unwrap(), grp(&s, &c, 2).unwrap());
                out.push_str(&slice(&s, at as i64, c[0]));
                out.push_str(&g1);
                out.push('\n');
                if g2.len() >= wide_len(g1.trim_end_matches(crate::util::is_space)) {
                    out.push_str(&"=".repeat(g2.len()));
                } else {
                    out.push_str(&g2);
                }
                at = c[1] as usize;
            }
            out.push_str(&slice(&s, at as i64, s.len() as i64));
            s = chars(&out);
        }
    }
    if s.iter().any(|&c| matches!(c, '`' | '~' | '<' | '{' | '#' | '-' | '.')) {
        let _ = SHOWN;
        let at = on(&s, &cands(&s, "<{"), |_, c, b| matches!(c, '<' | '{' | '-' | '.') || matches!(b, '`' | '~' | '#'));
        let found = find(SHOWN_S, F_S | F_I, &s, &at)?;
        if !found.is_empty() {
            let (mut out, mut p) = (String::new(), 0usize);
            for c in found {
                out.push_str(&slice(&s, p as i64, c[0]));
                if grp(&s, &c, 4).map_or(false, |g| g.to_lowercase() == "syntaxhighlight") {
                    out.push_str("<syntaxhighlight");
                }
                p = c[1] as usize;
            }
            out.push_str(&slice(&s, p as i64, s.len() as i64));
            s = chars(&out);
        }
    }
    let lines = cands(&s, "");
    let md = find(ATX, 0, &s, &on(&s, &lines, |_, c, _| c == '#'))?.len() * 2 + find(MDLINK, 0, &s, &on(&s, &cands(&s, "]"), |i, c, b| c == ']' && s.get(i + 1) == Some(&'(') || matches!(b, '|' | ':' | '-')))?.len();
    let wiki: Vec<usize> = find(WIKI_H, 0, &s, &on(&s, &lines, |_, _, b| b == '='))?.iter().map(|c| (c[3] - c[2]) as usize).collect();
    let doku = !wiki.is_empty() && (wiki[0] > 4 || (wiki[0] == *wiki.iter().max().unwrap() && wiki[0] > *wiki.iter().min().unwrap()));
    let mut top = 0usize;
    let mut best = false;
    for k in 0..5 {
        let (h, mut sg) = match k {
            0 => (find(DOTS_H, 0, &s, &on(&s, &lines, |_, c, _| c == 'h'))?.len(), find(DOTS_S, 0, &s, &on(&s, &cands(&s, "{"), |_, c, _| matches!(c, '{' | '|' | 'b' | 'f' | 'p' | '*' | '#')))?.len()),
            1 => (find(ORG_H, 0, &s, &on(&s, &lines, |_, c, _| c == '*'))?.len(), find(ORG_S, 0, &s, &on(&s, &lines, |_, _, b| matches!(b, '#' | ':')))?.len()),
            2 => (
                find(ADOC_H, 0, &s, &on(&s, &lines, |_, c, _| c == '='))?.len(),
                find(ADOC_S, 0, &s, &on(&s, &cands(&s, "lxkfp"), |i, c, _| (i == 0 || s[i - 1] == '\n') && matches!(c, '[' | '|' | 'i' | 'v' | 'a' | 'e' | 't' | ':') || ["link:", "xref:", "kbd:", "footnote:", "pass:"].iter().any(|w| starts(&s, i, w))))?.len(),
            ),
            3 => (
                wiki.len(),
                if doku {
                    find(DOKU_S, 0, &s, &on(&s, &cands(&s, "[{'/\\%<"), |_, c, _| matches!(c, ' ' | '^' | '|' | '[' | '{' | '\'' | '/' | '\\' | '%' | '<')))?.len()
                } else {
                    find(WIKI_S, 0, &s, &on(&s, &cands(&s, "'[_<{"), |i, c, _| {
                        let next = s.get(i + 1).copied().unwrap_or('\0');
                        match c {
                            ':' | '<' => true,
                            '{' => next == '{' || next == '|' || i == 0 || s[i - 1] == '\n',
                            '\'' | '_' => next == c,
                            '[' => next == '[' || next == 'h',
                            _ => false,
                        }
                    }))?.len()
                },
            ),
            _ => {
                let at: Vec<usize> = if run_of(&s, "=-~^\"'`#*+.:_", 3) { (0..s.len()).filter(|&i| i == 0 || s[i] == '\n').collect() } else { vec![] };
                (find(RST_H, 0, &s, &at)?.len(), find(RST_S, 0, &s, &on(&s, &cands(&s, ":`"), |i, c, b| c == ':' && s.get(i + 1).map_or(false, |&x| x == ':' || x.is_ascii_lowercase() || x.is_ascii_uppercase()) || c == '`' || matches!(b, '.' | '=')))?.len())
            }
        };
        if k == 4 && named {
            for c in find(UNDER, 0, &s, &if run_of(&s, "~^\"'`#*+.:_", 4) { on(&s, &lines, |i, _, _| i == 0 || i >= 2 && s[i - 2] == '\n') } else { vec![] })? {
                let g1 = grp(&s, &c, 1).unwrap();
                if (c[5] - c[4]) as usize >= wide_len(g1.trim_end_matches(crate::util::is_space)) {
                    sg += 1;
                }
            }
        }
        let need = match k {
            0 => h > 1 || (h > 0 && sg > 0),
            1 => sg > 0 && (h > 0 || sg > 1),
            2 => (h > 0 && sg > 0) || h > 2 || sg > 2,
            3 => (h > 0 && sg > 0) || (sg > 2 && wiki_table(&s)) || (h > 1 && named),
            _ => sg > 1 || (sg > 0 && h > 0),
        };
        if need && h + sg > top && (h + sg > md || k < 2) {
            best = true;
            top = h + sg;
        }
    }
    Ok(best)
}

fn wiki_table(s: &[char]) -> bool {
    let at = cands(s, "");
    let two = |i: usize, a: char, b: char| i + 1 < s.len() && s[i] == a && s[i + 1] == b;
    match at.iter().find(|&&i| two(i, '{', '|')) {
        Some(&o) => at.iter().any(|&i| i >= o + 2 && two(i, '|', '}')),
        None => false,
    }
}

// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use super::geom::*;
use super::h::*;
use super::pyre;

type HashMap<K, V> = std::collections::HashMap<K, V, std::hash::BuildHasherDefault<super::pyre::Fnv>>;

pub const KO_FINAL: &str = "은는이가을를에의와과로도만서고며면다요게여해한된될할및등";
pub const TOK_STRIP: &str = ".,;:!?()[]{}<>「」『』“”\"'‘’·…~-–—*/|%";
pub fn tok(t: &str) -> String {
    t.trim_matches(|c| TOK_STRIP.contains(c)).to_string()
}
fn last_ch(s: &str) -> char {
    s.chars().last().unwrap()
}
fn first_ch(s: &str) -> char {
    s.chars().next().unwrap()
}
fn is_latin(c: char) -> bool {
    c.is_ascii_alphabetic() || ('À'..='ɏ').contains(&c)
}
fn is_cjk(c: char) -> bool {
    ('\u{3040}'..='\u{30ff}').contains(&c) || ('\u{3400}'..='\u{9fff}').contains(&c) || ('\u{f900}'..='\u{faff}').contains(&c)
}
const SUFFIXY: &[&str] = &["ing", "ings", "ed", "ly", "ness", "ment", "ments", "tion", "tions", "sion", "ity", "ive", "ous", "able", "ible", "ance", "ence", "ize", "ise", "ical", "ally", "ful", "less", "ship", "ters", "ates"];

#[derive(Default)]
pub struct Lexicon {
    pub uni: HashMap<String, i64>,
    pub bi: HashMap<(String, String), i64>,
    pub c1: HashMap<(char, char, bool), i64>,
    pub c2: HashMap<(String, String, bool), i64>,
    pub d1: HashMap<(char, bool), i64>,
    pub d2: HashMap<(String, bool), i64>,
    starts: Option<HashMap<char, i64>>,
    att: Option<(HashMap<(String, bool), i64>, HashMap<(String, bool), i64>)>,
    pub tsp: Option<bool>,
    ends: [i64; 2],
    cal: [i64; 2],
}
fn g<K: std::hash::Hash + Eq>(m: &HashMap<K, i64>, k: K) -> i64 {
    *m.get(&k).unwrap_or(&0)
}
fn inc<K: std::hash::Hash + Eq>(m: &mut HashMap<K, i64>, k: K) {
    *m.entry(k).or_insert(0) += 1;
}
impl Lexicon {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn add_line(&mut self, text: &str) {
        let mut comp: Vec<char> = vec![];
        let mut sp: Vec<bool> = vec![];
        let mut pend = false;
        for ch in text.chars() {
            if isspace(ch) {
                pend = true;
                continue;
            }
            comp.push(ch);
            sp.push(pend);
            pend = false;
        }
        for j in 1..comp.len() {
            if ('0'..='9').contains(&comp[j - 1]) && is_hangul(comp[j]) {
                inc(&mut self.d1, (comp[j], sp[j]));
                if j + 1 < comp.len() && is_hangul(comp[j + 1]) {
                    inc(&mut self.d2, (format!("{}{}", comp[j], comp[j + 1]), sp[j]));
                }
            }
            if is_hangul(comp[j - 1]) && is_hangul(comp[j]) {
                inc(&mut self.c1, (comp[j - 1], comp[j], sp[j]));
                if j >= 2 && j + 1 < comp.len() {
                    inc(&mut self.c2, (format!("{}{}", comp[j - 2], comp[j - 1]), format!("{}{}", comp[j], comp[j + 1]), sp[j]));
                }
            }
        }
        let toks: Vec<String> = split_ws(text).into_iter().map(tok).filter(|t| !t.is_empty()).collect();
        if toks.len() > 2 {
            for t in &toks[1..toks.len() - 1] {
                inc(&mut self.uni, t.clone());
            }
        }
        for k in 0..toks.len().saturating_sub(1) {
            inc(&mut self.bi, (toks[k].clone(), toks[k + 1].clone()));
        }
    }
    pub fn note_line_end(&mut self, seg: &V) {
        let t = seg.get("tsp");
        if let Some(t) = t {
            if !t.is_none() {
                let text = seg.st("text");
                if !text.is_empty() && is_hangul(last_ch(&text)) {
                    self.ends[if t.truthy() { 0 } else { 1 }] += 1;
                }
            }
        }
    }
    pub fn calibrate_tsp(&mut self, segs: &[V]) {
        let cand: Vec<&V> = segs.iter().filter(|s| s.tr("tsp") && !s.st("text").is_empty() && is_hangul(last_ch(&s.st("text")))).collect();
        let starts: Vec<&V> = segs.iter().filter(|s| !s.st("text").is_empty() && is_hangul(first_ch(&s.st("text")))).collect();
        for a in cand {
            let ab = a.bx("bbox");
            let sz = pmax(1.0, a.f("size"));
            let mut best: Option<(f64, &V)> = None;
            for b in &starts {
                let bb = b.bx("bbox");
                let dy = bb[1] - ab[3];
                if !b.ptr_eq(a) && -0.3 * sz <= dy && dy <= 1.2 * sz && (bb[0] - ab[0]).abs() <= 3.0 * sz {
                    if best.is_none() || dy < best.unwrap().0 {
                        best = Some((dy, b));
                    }
                }
            }
            let Some(best) = best else { continue };
            self.tsp = None;
            let sep = self.join(&a.st("text"), &best.1.st("text"), true).2;
            self.cal[if sep == " " { 0 } else { 1 }] += 1;
        }
        self.tsp = None;
    }
    fn tsp_informative(&self) -> bool {
        let (yes, no) = (self.ends[0], self.ends[1]);
        let n = yes + no;
        if !(n >= 50 && 0.05 <= yes as f64 / n as f64 && yes as f64 / n as f64 <= 0.85) {
            return false;
        }
        let (ag, dis) = (self.cal[0], self.cal[1]);
        ag + dis < 30 || ag as f64 >= 0.93 * (ag + dis) as f64
    }
    fn starts_word(&mut self, ch: char) -> i64 {
        if self.starts.is_none() {
            let mut m = HashMap::default();
            for ((_x, y, sp), n) in &self.c1 {
                if *sp {
                    *m.entry(*y).or_insert(0) += n;
                }
            }
            self.starts = Some(m);
        }
        g(self.starts.as_ref().unwrap(), ch)
    }
    fn attach(&mut self, piece: &str) -> (i64, i64) {
        if self.att.is_none() {
            let mut a0: HashMap<(String, bool), i64> = HashMap::default();
            let mut a1: HashMap<(String, bool), i64> = HashMap::default();
            for ((_x, y, sp), n) in &self.c1 {
                *a0.entry((y.to_string(), *sp)).or_insert(0) += n;
            }
            for ((_x, y, sp), n) in &self.c2 {
                *a1.entry((y.clone(), *sp)).or_insert(0) += n;
            }
            self.att = Some((a0, a1));
        }
        let k = if clen(piece) < 2 { 0 } else { 1 };
        let key = if k == 0 { csl(piece, 0, Some(1)) } else { csl(piece, 0, Some(2)) };
        let (a0, a1) = self.att.as_ref().unwrap();
        let m = if k == 0 { a0 } else { a1 };
        (g(m, (key.clone(), false)), g(m, (key, true)))
    }
    fn is_compound(&self, left: &str, right: &str) -> bool {
        if left.contains('-') {
            return true;
        }
        if clen(left) < 4 || clen(right) < 4 || !s_isalpha(left) {
            return false;
        }
        let rl = lower(right);
        if SUFFIXY.contains(&rl.as_str()) || (["tion", "tions", "ment", "ments"].iter().any(|s| rl.ends_with(s)) && clen(right) <= 6) {
            return false;
        }
        g(&self.uni, left.to_string()) >= 1 || g(&self.uni, lower(left)) >= 1
    }
    pub fn join(&mut self, a_line: &str, b_line: &str, full: bool) -> (String, String, String) {
        let a = rstrip(a_line).to_string();
        let b = lstrip(b_line).to_string();
        if a.is_empty() || b.is_empty() {
            return (a, b, String::new());
        }
        let ca = last_ch(&a);
        let cb = first_ch(&b);
        let ac: Vec<char> = a.chars().collect();
        if (ca == '-' || ca == '\u{ad}') && ac.len() >= 2 && is_latin(ac[ac.len() - 2]) && is_latin(cb) {
            let aw = split_ws(&a);
            let lw = aw[aw.len() - 1];
            let left = tok(&csl(lw, 0, Some(-1)));
            let right = tok(split_ws(&b)[0]);
            let whole = format!("{}{}", left, right);
            let hy = format!("{}-{}", left, right);
            let (uw, uh) = (g(&self.uni, whole.clone()), g(&self.uni, hy));
            if islower_c(cb) && uw == 0 && uh == 0 && self.is_compound(&left, &right) {
                return (a, b, String::new());
            }
            if islower_c(cb) && (uw >= uh || uw + uh == 0) {
                return (csl(&a, 0, Some(-1)), b, String::new());
            }
            return (a, b, String::new());
        }
        if is_hangul(ca) && is_hangul(cb) {
            let aa = tok(split_ws(&a).last().unwrap());
            let bb = tok(split_ws(&b)[0]);
            if aa.is_empty() || bb.is_empty() {
                return (a, b, " ".into());
            }
            if self.tsp == Some(true) && self.tsp_informative() {
                return (a, b, " ".into());
            }
            if full && hc("pdfjosa") && pyre::is_match(r"^(?:[은는을를의에와로](?=\s|$)|[다요까죠][.?!。](?=\s|$))", &b) {
                return (a, b, String::new());
            }
            let joined = g(&self.uni, format!("{}{}", aa, bb));
            let split = g(&self.bi, (aa.clone(), bb.clone()));
            if joined > split {
                return (a, b, String::new());
            }
            if split > 0 {
                return (a, b, " ".into());
            }
            let (la, lb) = (clen(&aa), clen(&bb));
            if full {
                let (na, ns_) = self.attach(&bb);
                if na + ns_ >= 20 {
                    if na as f64 >= 0.9 * (na + ns_) as f64 && la >= 2 && !KO_FINAL.contains(last_ch(&aa)) && lb <= 3 {
                        return (a, b, String::new());
                    }
                    if na as f64 <= 0.1 * (na + ns_) as f64 {
                        return (a, b, " ".into());
                    }
                }
            }
            if la >= 2 && lb >= 2 {
                let k0 = csl(&aa, -2, None);
                let k1 = csl(&bb, 0, Some(2));
                let nj = g(&self.c2, (k0.clone(), k1.clone(), false));
                let ns = g(&self.c2, (k0, k1, true));
                if nj + ns >= 2 {
                    return (a, b, if nj > ns { "".into() } else { " ".into() });
                }
            }
            if KO_FINAL.contains(last_ch(&aa)) && la >= 2 && lb >= 3 && self.starts_word(first_ch(&bb)) >= 2 {
                return (a, b, " ".into());
            }
            let (x, y) = (last_ch(&aa), first_ch(&bb));
            let nj = g(&self.c1, (x, y, false));
            let ns = g(&self.c1, (x, y, true));
            if nj + ns >= 4 && (nj >= 2 * ns || ns >= 2 * nj) {
                return (a, b, if nj > ns { "".into() } else { " ".into() });
            }
            if !full {
                return (a, b, " ".into());
            }
            if KO_FINAL.contains(last_ch(&aa)) && lb >= 2 && la >= 2 {
                return (a, b, " ".into());
            }
            let ka = g(&self.uni, aa.clone()) > 0;
            let kb = g(&self.uni, bb.clone()) > 0;
            if ka && kb {
                return (a, b, " ".into());
            }
            if !ka && !kb {
                return (a, b, String::new());
            }
            if (!ka && la == 1) || (!kb && lb == 1) {
                return (a, b, String::new());
            }
            return (a, b, " ".into());
        }
        if full && ('0'..='9').contains(&ca) && is_hangul(cb) {
            let bcs = pyre::chars(&b);
            let run = pyre::get("[가-힣]+", false).match_at(&bcs, 0).map(|m| m.group(0).unwrap());
            let lastw = split_ws(&a).last().unwrap().to_string();
            if let Some(run) = run {
                if clen(&run) <= 4 && !pyre::is_search(r"\d+[.\-/]\d+$", &lastw) && !pyre::is_search(r"[.·…]{3,}\s*\d+$", &a) {
                    let mut seen = false;
                    let b2 = csl(&b, 0, Some(2));
                    let b1 = csl(&b, 0, Some(1));
                    for (which, key) in [(2, b2), (1, b1)] {
                        let (nj, ns) = if which == 2 { (g(&self.d2, (key.clone(), false)), g(&self.d2, (key, true))) } else { (g(&self.d1, (first_ch(&key), false)), g(&self.d1, (first_ch(&key), true))) };
                        if nj + ns >= 3 {
                            seen = true;
                            if nj as f64 >= 0.85 * (nj + ns) as f64 {
                                return (a, b, String::new());
                            }
                            break;
                        }
                    }
                    if !seen && self.tsp != Some(true) && clen(&run) <= 3 {
                        let dig = pyre::s_groups(r"\d+$", &a).map(|g| g[0].clone().unwrap()).unwrap();
                        if clen(&dig) <= 3 {
                            let gsum: i64 = self.d1.iter().filter(|((_y, sp), _)| !*sp).map(|(_, n)| *n).sum();
                            let t = gsum + self.d1.iter().filter(|((_y, sp), _)| *sp).map(|(_, n)| *n).sum::<i64>();
                            if t >= 100 && gsum as f64 >= 0.92 * t as f64 {
                                return (a, b, String::new());
                            }
                        }
                    }
                }
            }
        }
        if is_cjk(ca) && is_cjk(cb) {
            return (a, b, String::new());
        }
        if "([{<“‘「『/".contains(ca) || ")]}>,.;:!?”’」』%".contains(cb) {
            return (a, b, String::new());
        }
        (a, b, " ".into())
    }
    pub fn join_lines_d(&mut self, lines: &[V]) -> String {
        if lines.is_empty() {
            return String::new();
        }
        let right = lines.iter().map(|l| l.bx("bbox")[2]).fold(f64::NEG_INFINITY, |a, b| if b > a { b } else { a });
        let mut full = vec![];
        for l in lines {
            let b = l.bx("bbox");
            let cw = (b[2] - b[0]) / (std::cmp::max(1, clen(&l.st("text"))) as f64);
            full.push(right - b[2] <= pmax(1.2 * cw, 0.6 * l.fo("size", 10.0)));
        }
        let texts: Vec<String> = lines.iter().map(|l| l.st("text").to_string()).collect();
        let tsp: Vec<Option<bool>> = lines.iter().map(|l| match l.get("tsp") { None | Some(V::None) => None, Some(v) => Some(v.truthy()) }).collect();
        self.join_seq(&texts, &full, &tsp)
    }
    pub fn join_lines_s(&mut self, texts: &[String]) -> String {
        if texts.is_empty() {
            return String::new();
        }
        let full = vec![true; texts.len()];
        let tsp = vec![None; texts.len()];
        self.join_seq(texts, &full, &tsp)
    }
    fn join_seq(&mut self, texts: &[String], full: &[bool], tsp: &[Option<bool>]) -> String {
        let mut acc = strip(&texts[0]).to_string();
        for i in 1..texts.len() {
            let ln = strip(&texts[i]).to_string();
            if ln.is_empty() {
                continue;
            }
            self.tsp = tsp[i - 1];
            let (a, b, sep) = self.join(&acc, &ln, full[i - 1]);
            acc = format!("{}{}{}", a, sep, b);
        }
        acc
    }
}

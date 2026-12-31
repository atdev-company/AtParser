// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use crate::xlsx::regions;
use crate::tir::hc::Hc;
use crate::bail;
use crate::util::{is_space, py_int, strip, Bail, R};
use crate::val::*;
use crate::xlsx::fmt::{exotic, fmt_g, py_float};
use crate::xlsx::layout::*;
use crate::xmlt::{attr, child, children, decode, desc, elems, ln, parse, text, N};
use std::collections::{BTreeSet, HashMap, HashSet};
use std::rc::Rc;

#[derive(Default, Clone)]
struct St {
    parent: Option<String>,
    bold: Option<bool>,
    bv: Option<[bool; 4]>,
    rowh: Option<f64>,
    hidden_table: bool,
    sup: Option<bool>,
}

struct Styles {
    st: HashMap<Option<String>, St>,
    default_bold: bool,
    /// a superscript run was met
    raised: std::cell::Cell<bool>,
}

fn s(x: &str) -> V {
    V::Str(Rc::from(x))
}

fn length_pt(v: &str) -> R<f64> {
    if !v.is_ascii() {
        bail!("ods: length non-ascii");
    }
    let b = v.as_bytes();
    let mut i = 0;
    while i < b.len() && is_space(b[i] as char) {
        i += 1;
    }
    let st = i;
    if i < b.len() && b[i] == b'-' {
        i += 1;
    }
    let ds = i;
    while i < b.len() && (b[i].is_ascii_digit() || b[i] == b'.') {
        i += 1;
    }
    if i == ds {
        return Ok(0.0);
    }
    let num = &v[st..i];
    let x: f64 = match num.parse::<f64>() {
        Ok(x) => x,
        Err(_) => bail!("ods: float ValueError"),
    };
    while i < b.len() && is_space(b[i] as char) {
        i += 1;
    }
    let rest = &v[i..];
    let f = if rest.starts_with("cm") {
        28.3465
    } else if rest.starts_with("mm") {
        2.83465
    } else if rest.starts_with("in") {
        72.0
    } else if rest.starts_with("pt") {
        1.0
    } else if rest.starts_with("pc") {
        12.0
    } else if rest.starts_with("px") {
        0.75
    } else {
        1.0
    };
    Ok(x * f)
}

fn int_attr(n: Option<N>, name: &str) -> R<i64> {
    let v = attr(n, name).unwrap_or("1");
    if v.is_empty() {
        return Ok(1);
    }
    match py_int(v)? {
        Some(i) => Ok(i),
        None => bail!("ods: int ValueError"),
    }
}

fn rx4_match(b: &str) -> R<bool> {
    if !b.is_ascii() {
        bail!("ods: border non-ascii");
    }
    let t = format!("{} ", b);
    let by = t.as_bytes();
    let ws = |c: u8| matches!(c, b' ' | b'\t' | b'\n' | b'\r' | 0x0b | 0x0c | 0x1c..=0x1f);
    let mut i = 0;
    while i < by.len() && ws(by[i]) {
        i += 1;
    }
    let z0 = i;
    while i < by.len() && by[i] == b'0' {
        i += 1;
    }
    if i == z0 {
        return Ok(false);
    }
    let try_tail = |mut j: usize| -> bool {
        let opts_dot: Vec<usize> = {
            let mut v = vec![j];
            if j < by.len() && by[j] == b'.' {
                let mut k = j + 1;
                let k0 = k;
                while k < by.len() && by[k] == b'0' {
                    k += 1;
                }
                if k > k0 {
                    for e in (k0 + 1..=k).rev() {
                        v.insert(0, e);
                    }
                }
            }
            v
        };
        for &d in &opts_dot {
            j = d;
            let mut after_unit = vec![j];
            for u in ["pt", "cm", "mm", "in", "px"] {
                if by[j..].starts_with(u.as_bytes()) {
                    after_unit.insert(0, j + 2);
                }
            }
            for &e in &after_unit {
                if e < by.len() && ws(by[e]) {
                    return true;
                }
            }
        }
        false
    };
    for e in (z0 + 1..=i).rev() {
        if try_tail(e) {
            return Ok(true);
        }
    }
    Ok(false)
}

impl Styles {
    fn new(roots: &[N], defbold: bool) -> R<Styles> {
        let mut st: HashMap<Option<String>, St> = HashMap::new();
        let mut default_bold = false;
        for root in roots {
            for o in root.descendants().filter(|x| x.is_element()) {
                match ln(o) {
                    "outline-level-style" => {
                        let f = attr(Some(o), "num-format");
                        if f.map_or(false, |x| !x.is_empty()) {
                            for k in ["level", "start-value", "display-levels"] {
                                int_attr(Some(o), k)?;
                            }
                        }
                    }
                    "style" | "default-style" | "list-style" => {
                        let n = ln(o);
                        if n == "style" {
                            let name = attr(Some(o), "name").map(|x| x.to_string());
                            let mut d = St { parent: attr(Some(o), "parent-style-name").map(|x| x.to_string()), ..Default::default() };
                            let ks = |nm: &str| child(Some(o), nm);
                            if let Some(tp) = ks("text-properties") {
                                let fs = attr(Some(tp), "font-size").unwrap_or("");
                                if !fs.is_empty() && fs.ends_with("pt") {
                                    length_pt(fs)?;
                                } else if !fs.is_empty() && fs.ends_with('%') {
                                    match py_float(&fs[..fs.len() - 1])? {
                                        Some(_) => {}
                                        None => bail!("ods: size_pct ValueError"),
                                    }
                                }
                                let fw = attr(Some(tp), "font-weight").unwrap_or("");
                                if !fw.is_empty() {
                                    d.bold = Some(matches!(fw, "bold" | "600" | "700" | "800" | "900"));
                                }
                                if let Some(t0) = attr(Some(tp), "text-position").and_then(|x| x.split_whitespace().next()) {
                                    if !t0.is_ascii() {
                                        bail!("ods: text position non-ascii");
                                    }
                                    // "super", or digits[.digits]% above zero
                                    let up = t0.strip_suffix('%').is_some_and(|x| {
                                        let mut it = x.splitn(2, '.');
                                        let num = |y: &str| !y.is_empty() && y.bytes().all(|c| c.is_ascii_digit());
                                        it.next().is_some_and(num) && it.next().map_or(true, num) && x.parse::<f64>().is_ok_and(|v| v > 0.0)
                                    });
                                    d.sup = Some(t0 == "super" || up);
                                }
                            }
                            if let Some(pp) = ks("paragraph-properties") {
                                let m = attr(Some(pp), "margin-left").filter(|x| !x.is_empty()).or(attr(Some(pp), "margin-start").filter(|x| !x.is_empty())).unwrap_or("0");
                                length_pt(m)?;
                            }
                            if let Some(tcp) = ks("table-cell-properties") {
                                let mut bv = [false; 4];
                                for (i, side) in ["left", "right", "top", "bottom"].iter().enumerate() {
                                    let key = format!("border-{}", side);
                                    let b = attr(Some(tcp), &key).filter(|x| !x.is_empty()).or(attr(Some(tcp), "border").filter(|x| !x.is_empty()));
                                    bv[i] = match b {
                                        None => false,
                                        Some(b) => !b.contains("none") && !b.contains("hidden") && !rx4_match(b)?,
                                    };
                                }
                                let has = attr(Some(tcp), "border").map_or(false, |x| !x.is_empty()) || attr(Some(tcp), "border-left").map_or(false, |x| !x.is_empty());
                                d.bv = if has { Some(bv) } else { None };
                            }
                            if let Some(tcol) = ks("table-column-properties") {
                                if let Some(w) = attr(Some(tcol), "column-width").filter(|x| !x.is_empty()) {
                                    length_pt(w)?;
                                }
                            }
                            if let Some(trp) = ks("table-row-properties") {
                                if let Some(h) = attr(Some(trp), "row-height").filter(|x| !x.is_empty()) {
                                    d.rowh = Some(length_pt(h)?);
                                }
                            }
                            if let Some(tbp) = ks("table-properties") {
                                if attr(Some(tbp), "display") == Some("false") {
                                    d.hidden_table = true;
                                }
                            }
                            st.insert(name, d);
                        } else if n == "default-style" {
                            if attr(Some(o), "family") == Some("paragraph") {
                                let tp = child(Some(o), "text-properties");
                                if let Some(tp) = tp {
                                    let fs = attr(Some(tp), "font-size").unwrap_or("");
                                    if fs.ends_with("pt") {
                                        length_pt(fs)?;
                                    }
                                    if defbold && matches!(attr(Some(tp), "font-weight"), Some("bold" | "600" | "700" | "800" | "900")) {
                                        default_bold = true;
                                    }
                                }
                            }
                        } else {
                            for l in elems(Some(o)) {
                                int_attr(Some(l), "level")?;
                                if ln(l) == "list-level-style-number" {
                                    int_attr(Some(l), "start-value")?;
                                    int_attr(Some(l), "display-levels")?;
                                }
                            }
                        }
                    }
                    _ => {}
                }
            }
        }
        Ok(Styles { st, default_bold, raised: Default::default() })
    }
    fn prop<T>(&self, name: Option<&str>, f: impl Fn(&St) -> Option<T>) -> Option<T> {
        let mut seen: Vec<String> = Vec::new();
        let mut cur: Option<String> = name.map(|x| x.to_string());
        loop {
            let nm = match &cur {
                Some(n) if !n.is_empty() => n.clone(),
                _ => return None,
            };
            let d = match self.st.get(&Some(nm.clone())) {
                Some(d) => d,
                None => return None,
            };
            if seen.contains(&nm) {
                return None;
            }
            seen.push(nm);
            if let Some(v) = f(d) {
                return Some(v);
            }
            cur = d.parent.clone();
        }
    }
    fn bold(&self, name: Option<&str>) -> bool {
        let mut chain: Vec<&St> = Vec::new();
        let mut seen: Vec<String> = Vec::new();
        let mut cur: Option<String> = name.map(|x| x.to_string());
        loop {
            let nm = match &cur {
                Some(n) if !n.is_empty() => n.clone(),
                _ => break,
            };
            let d = match self.st.get(&Some(nm.clone())) {
                Some(d) => d,
                None => break,
            };
            if seen.contains(&nm) {
                break;
            }
            seen.push(nm);
            chain.push(d);
            cur = d.parent.clone();
        }
        let mut b = self.default_bold;
        for d in chain.iter().rev() {
            if let Some(x) = d.bold {
                b = x;
            }
        }
        b
    }
}

fn cell_par(p: N, st: &Styles, o: &mut String, depth: usize) -> R<()> {
    if depth > 200 {
        bail!("ods: deep paragraph");
    }
    for x in p.children() {
        if x.is_text() {
            o.push_str(x.text().unwrap_or(""));
            continue;
        }
        if !x.is_element() {
            continue;
        }
        match ln(x) {
            "line-break" => o.push('\n'),
            "tab" => o.push(' '),
            "s" => {
                let v = attr(Some(x), "c").unwrap_or("1");
                let n = if v.is_empty() { 1 } else { match py_int(v)? { Some(n) => n, None => bail!("ods: int ValueError") } };
                for _ in 0..n.clamp(0, 50) {
                    o.push(' ');
                }
            }
            "annotation" => {}
            n => {
                let mut t = String::new();
                cell_par(x, st, &mut t, depth + 1)?;
                if n == "span" && strip(&t).chars().next().map_or(false, |c| "0123456789+-\u{2212}".contains(c)) && st.prop(attr(Some(x), "style-name"), |d| d.sup) == Some(true) {
                    st.raised.set(true);
                    o.push_str(&crate::xlsx::numfmt::raised(&t));
                } else {
                    o.push_str(&t);
                }
            }
        }
    }
    Ok(())
}

fn sheet_shapes(tbl: N, rowh: &HashMap<i64, f64>, page: i64) -> R<Vec<V>> {
    let mut out = Vec::new();
    for sh in tbl.descendants().filter(|x| x.is_element() && matches!(ln(*x), "custom-shape" | "rect" | "ellipse" | "polygon")) {
        let ps: Vec<String> = sh
            .descendants()
            .filter(|x| x.is_element() && ln(*x) == "p")
            .map(|p| itertext(p).split(is_space).filter(|w| !w.is_empty()).collect::<Vec<_>>().join(" "))
            .filter(|p| !p.is_empty())
            .map(|p| crate::docx::clean(&p))
            .collect();
        if ps.is_empty() {
            continue;
        }
        let mut row0: i64 = 1_000_000_000;
        let addr = attr(Some(sh), "end-cell-address").unwrap_or("");
        if addr.chars().any(|c| !c.is_ascii() && c.is_numeric()) {
            bail!("ods: cell address digits");
        }
        let digits = addr.bytes().rev().take_while(|b| b.is_ascii_digit()).count();
        let head = &addr[..addr.len() - digits];
        if digits > 0 && head.bytes().last().map_or(false, |b| b.is_ascii_alphabetic()) {
            if digits > 9 {
                bail!("ods: huge row");
            }
            let er: i64 = addr[addr.len() - digits..].parse::<i64>().unwrap() - 1;
            let hgt = length_pt(attr(Some(sh), "height").unwrap_or(""))?;
            let ey = length_pt(attr(Some(sh), "end-y").unwrap_or(""))?;
            let mut rows = 0i64;
            let mut left = (hgt - ey).max(0.0);
            while left > 0.0 && er - rows - 1 >= 0 {
                rows += 1;
                if rows > 100_000 {
                    bail!("ods: huge shape");
                }
                let h = rowh.get(&(er - rows)).copied().unwrap_or(12.75);
                left -= if h == 0.0 { 12.75 } else { h };
            }
            row0 = (er - rows).max(0);
        }
        for t in ps {
            out.push(crate::xlsx::layout::para(&t, page, false, vec![("row0", V::Int(row0)), ("textbox", V::Bool(true))]));
        }
        if out.len() > 2000 {
            bail!("ods: many shape texts");
        }
    }
    Ok(out)
}

fn itertext(p: N) -> String {
    let mut o = String::new();
    for d in p.descendants() {
        if d.is_text() {
            o.push_str(d.text().unwrap_or(""));
        }
    }
    o
}

fn cell_value(cell: N) -> R<String> {
    let vt = attr(Some(cell), "value-type").unwrap_or("");
    match vt {
        "float" | "percentage" | "currency" => {
            let v = attr(Some(cell), "value").unwrap_or("");
            let x = match py_float(v)? {
                None => return Ok(v.to_string()),
                Some(x) => x,
            };
            if vt == "percentage" {
                return Ok(format!("{}%", fmt_g(x * 100.0, 10)));
            }
            if !x.is_finite() {
                bail!("ods: inf/nan value");
            }
            if x == x.trunc() && x.abs() < 1e15 {
                Ok(format!("{}", x as i64))
            } else {
                Ok(fmt_g(x, 15))
            }
        }
        "date" => Ok(attr(Some(cell), "date-value").unwrap_or("").replace("T00:00:00", "")),
        "time" => Ok(attr(Some(cell), "time-value").unwrap_or("").to_string()),
        "boolean" => Ok(match attr(Some(cell), "boolean-value").unwrap_or("").to_lowercase().as_str() {
            "true" => "TRUE".to_string(),
            "false" => "FALSE".to_string(),
            _ => String::new(),
        }),
        "string" => Ok(attr(Some(cell), "string-value").unwrap_or("").to_string()),
        _ => Ok(String::new()),
    }
}

struct OdfFlags<'a> {
    hc: std::cell::RefCell<&'a mut Hc>,
    failed: std::cell::Cell<bool>,
}
impl crate::e2e_ppt::rd::Hc for OdfFlags<'_> {
    fn on(&self, name: &str) -> bool {
        self.hc.borrow_mut().on(name).unwrap_or_else(|_| {
            self.failed.set(true);
            false
        })
    }
}

fn frame_blocks(hc: &mut Hc, zip: &crate::zipr::Zip, fr: N, page: i64) -> R<Vec<V>> {
    let mut parts: Vec<String> = Vec::new();
    for x in fr.children().filter(|x| x.is_element()) {
        let l = ln(x);
        if l == "title" || l == "desc" {
            let t = text(x);
            if !t.is_empty() {
                parts.push(t);
            }
        }
    }
    let title = strip(&parts.join(" ")).to_string();
    if child(Some(fr), "text-box").is_some() {
        let fl = OdfFlags { hc: std::cell::RefCell::new(hc), failed: Default::default() };
        let b = crate::e2e_ppt::odf::sheet_textbox(zip, fr.id(), &fl)?;
        if fl.failed.get() {
            bail!("ods: textbox flags");
        }
        return Ok(b.map(|b| {
            b.set("page", V::Int(page));
            b
        }).into_iter().collect());
    }
    let figure = |kind: &str, alt: &str, src: V| -> V {
        dict(vec![("t", s("figure")), ("kind", s(kind)), ("alt", s(alt)), ("src", src), ("page", V::Int(page))])
    };
    if let Some(obj) = child(Some(fr), "object") {
        let href = attr(Some(obj), "href").unwrap_or("").trim_start_matches(|c| c == '.' || c == '/').trim_end_matches('/').to_string();
        let cname = format!("{}/content.xml", href);
        if !zip.has(&cname) {
            return Ok(vec![figure("ole", &title, if href.is_empty() { V::None } else { s(&href) })]);
        }
        let sb = zip.read(&cname)?;
        let sdoc = parse(decode(&sb)?)?;
        let sroot = Some(sdoc.root_element());
        if desc(sroot, "chart").is_some() {
            let mut data = None;
            if desc(sroot, "table").is_some() {
                let fl = OdfFlags { hc: std::cell::RefCell::new(hc), failed: Default::default() };
                data = crate::e2e_ppt::odf::chart_data_table(zip, &sb, &fl)?;
                if fl.failed.get() {
                    bail!("ods: chart flags");
                }
            }
            let mut alt = title.clone();
            if let Some(t) = desc(sroot, "title") {
                if alt.is_empty() {
                    let v: Vec<String> = t.descendants().filter(|x| x.is_element()).map(|x| text(x)).filter(|x| !x.is_empty()).collect();
                    alt = strip(&v.join(" ")).to_string();
                }
            }
            let fig = figure("chart", &alt, s(&href));
            if let Some(tab) = data {
                tab.set("kind", s("chart data"));
                fig.set("data", tab);
            }
            return Ok(vec![fig]);
        }
        if desc(sroot, "math").is_some() {
            bail!("ods: frame math");
        }
        return Ok(vec![figure("ole", &title, if href.is_empty() { V::None } else { s(&href) })]);
    }
    if let Some(img) = child(Some(fr), "image") {
        return Ok(vec![figure("image", &title, attr(Some(img), "href").map_or(V::None, s))]);
    }
    Ok(vec![])
}

pub fn read_ods(hc: &mut Hc, path: &str) -> R<V> {
    let zip = crate::e2e::detect::zip(path)?;
    let content_b = zip.read("content.xml")?;
    let content_t = decode(&content_b)?;
    let content_doc = parse(content_t)?;
    let styles_b;
    let styles_doc;
    let mut roots: Vec<N> = Vec::new();
    if zip.has("styles.xml") {
        styles_b = zip.read("styles.xml")?;
        styles_doc = parse(decode(&styles_b)?)?;
        roots.push(styles_doc.root_element());
    }
    roots.push(content_doc.root_element());
    let mt = if zip.has("mimetype") {
        let b = zip.read("mimetype")?;
        if !b.is_ascii() {
            bail!("ods: mimetype non-ascii");
        }
        strip(std::str::from_utf8(&b).unwrap()).to_string()
    } else {
        String::new()
    };
    if !mt.contains("spreadsheet") {
        bail!("ods: not a spreadsheet");
    }
    let defbold = hc.on("defbold")?;
    let st = Styles::new(&roots, defbold)?;
    for (n, d) in crate::xlsx::regions::DEFAULTS.iter().chain([("odscellbreak", true), ("odssheetname", true), ("odsshapetext", true)].iter()) {
        if hc.on(n)? != *d {
            bail!("ods: sheet flag not at its default");
        }
    }
    let lfl = super::lflags(hc)?;
    let odsvalue = hc.on("odsvalue")?;
    let odsdefsheet = hc.on("odsdefsheet")?;
    let odsbox = hc.on("odsbox")?;
    let mut warnings: Vec<String> = Vec::new();
    let mut per: Vec<Vec<V>> = Vec::new();
    let mut page: i64 = 0;
    let sp = desc(Some(content_doc.root_element()), "spreadsheet");
    for tbl in elems(sp) {
        if ln(tbl) != "table" {
            continue;
        }
        if st.prop(attr(Some(tbl), "style-name"), |d| if d.hidden_table { Some(true) } else { None }).unwrap_or(false) {
            warnings.push(format!("hidden sheet skipped: {}", attr(Some(tbl), "name").unwrap_or("None")));
            continue;
        }
        page += 1;
        let mut cells: Cells = pmap();
        let mut merges: Vec<Merge> = Vec::new();
        let mut bold: BoldMap = pmap();
        let mut hrows: HashSet<i64> = HashSet::new();
        let mut hcols: HashSet<i64> = HashSet::new();
        let mut ghost: PSet = pset();
        let mut sides: Sides = pmap();
        let mut bordered: PSet = pset();
        let mut rowh: HashMap<i64, f64> = HashMap::new();
        let mut col: i64 = 0;
        for cdef in tbl.descendants().filter(|x| x.is_element() && ln(*x) == "table-column") {
            let n = std::cmp::min(int_attr(Some(cdef), "number-columns-repeated")?, 1024);
            if matches!(attr(Some(cdef), "visibility"), Some("collapse" | "filter")) {
                for k in col..col + n {
                    hcols.insert(k);
                }
            }
            col += n;
        }
        let gb = |cell: N| -> bool {
            match st.prop(attr(Some(cell), "style-name"), |d| d.bv) {
                Some(bv) => (bv[0] || bv[1]) && (bv[2] || bv[3]),
                None => false,
            }
        };
        let mut r: i64 = 0;
        for row in tbl.descendants().filter(|x| x.is_element() && ln(*x) == "table-row") {
            let rep = int_attr(Some(row), "number-rows-repeated")?;
            let has = row.descendants().any(|x| x.is_element() && ln(x) == "p");
            let full = rep.min(if has { 10000 } else { 50 });
            let rh = st.prop(attr(Some(row), "style-name"), |d| d.rowh);
            let collapsed = matches!(attr(Some(row), "visibility"), Some("collapse" | "filter"));
            if let Some(h) = rh {
                if h != 0.0 && !collapsed {
                    for k in 0..full {
                        rowh.insert(r + k, h);
                    }
                }
            }
            if collapsed {
                for k in 0..rep.min(10000) {
                    hrows.insert(r + k);
                }
            }
            let kids: Vec<N> = row.children().filter(|x| x.is_element()).collect();
            if !has && !kids.iter().any(|x| ln(*x) == "table-cell" && gb(*x)) {
                r += std::cmp::min(rep, 100000);
                continue;
            }
            for _ in 0..full.max(0) {
                if cells.len() + bordered.len() + ghost.len() + merges.len() > 1_500_000 {
                    bail!("ods: sheet too large");
                }
                let mut c: i64 = 0;
                for cell in &kids {
                    let cell = *cell;
                    let n = ln(cell);
                    let crep = int_attr(Some(cell), "number-columns-repeated")?;
                    if n == "table-cell" {
                        let sname = attr(Some(cell), "style-name");
                        if let Some(bv) = st.prop(sname, |d| d.bv) {
                            if bv.iter().any(|x| *x) {
                                for k in 0..std::cmp::min(crep, 100) {
                                    bordered.insert((r, c + k));
                                    sides.insert((r, c + k), bv);
                                }
                            }
                        }
                        let mut txt = String::new();
                        let mut firstp = true;
                        for p in children(Some(cell), "p") {
                            if !firstp {
                                txt.push('\n');
                            }
                            firstp = false;
                            cell_par(p, &st, &mut txt, 0)?;
                        }
                        let mut txt = strip(&txt).to_string();
                        if txt.is_empty() && odsvalue {
                            txt = cell_value(cell)?;
                        }
                        if !txt.is_empty() {
                            let kind = match attr(Some(cell), "value-type").unwrap_or("string") {
                                "float" | "percentage" | "currency" => b'n',
                                "date" | "time" => b'd',
                                "boolean" => b'b',
                                _ => b's',
                            };
                            let ct: Rc<str> = Rc::from(crate::docx::clean(&txt).as_str());
                            let bd = st.bold(sname);
                            if ct.len().saturating_mul(crep.clamp(0, 1024) as usize) > (64 << 20) {
                                bail!("ods: repeated text");
                            }
                            for k in 0..crep.min(if full <= 100 { 1024 } else { 100 }) {
                                cells.insert((r, c + k), (ct.clone(), kind));
                                bold.insert((r, c + k), Bold { b: bd, size: None });
                            }
                        } else if gb(cell) {
                            for k in 0..std::cmp::min(crep, 100) {
                                ghost.insert((r, c + k));
                            }
                        }
                        let cs = int_attr(Some(cell), "number-columns-spanned")?;
                        let rs = int_attr(Some(cell), "number-rows-spanned")?;
                        if cs > 1 || rs > 1 {
                            merges.push((r, c, r + rs - 1, c + cs - 1));
                        }
                    }
                    c += std::cmp::min(crep, 16384);
                }
                r += 1;
            }
            r += rep.min(100000) - full;
        }
        let name: String = attr(Some(tbl), "name").map(|x| x.to_string()).unwrap_or_else(|| format!("Sheet{}", page));
        if exotic(&name) {
            bail!("ods: exotic name");
        }
        let mut sb: Vec<V> = vec![dict(vec![
            ("t", s("p")),
            ("text", s(&name)),
            ("role", s("paragraph")),
            ("outline", V::Int(1)),
            ("style", dict(vec![("bold", V::Bool(true))])),
            ("page", V::Int(page)),
            ("sheet_name", V::Bool(true)),
        ])];
        let gaps: BTreeSet<i64> = spacer_rows(&lfl, &rowh, &cells, 12.75);
        let empty_b = pset();
        let links: Links = Vec::new();
        let cx = regions::Ctx { from_xls: false, grid: false, bordered: if odsbox { &bordered } else { &empty_b }, csv: false };
        sb.extend(regions::regions(&cx, &cells, &merges, &bold, &links, page, &hrows, &hcols, &gaps, &ghost)?);
        for fr in tbl.descendants().filter(|x| x.is_element() && ln(*x) == "frame") {
            sb.extend(frame_blocks(hc, &zip, fr, page)?);
        }
        let shapes = sheet_shapes(tbl, &rowh, page)?;
        crate::xlsx::insert_textboxes(&mut sb, shapes)?;
        per.push(sb);
    }
    let mut blocks: Vec<V> = Vec::new();
    for sb in drop_blank_sheets(&lfl, per, odsdefsheet) {
        blocks.extend(sb);
    }
    regions::note_rows(&mut blocks);
    let mut title: Option<String> = None;
    let mut author: Option<String> = None;
    if zip.has("meta.xml") {
        let mb = zip.read("meta.xml")?;
        let mt = decode(&mb)?;
        let md = parse(mt)?;
        for x in md.root_element().descendants().filter(|x| x.is_element()) {
            let l = ln(x);
            if l == "title" {
                let t = text(x);
                if !t.is_empty() {
                    title = Some(strip(&t).to_string());
                }
            } else if l == "initial-creator" || l == "creator" {
                let t = text(x);
                if !t.is_empty() && author.as_deref().map_or(true, |a| a.is_empty()) {
                    author = Some(strip(&t).to_string());
                }
            }
        }
    }
    let meta = dict(vec![
        ("title", title.as_deref().map_or(V::None, s)),
        ("author", author.as_deref().map_or(V::None, s)),
        ("creation date", V::None),
        ("modification date", V::None),
    ]);
    Ok(dict(vec![
        ("blocks", list(blocks)),
        ("meta", meta),
        // the superscripts stay as they are written: no footnote is made of them
        ("keep_sup", V::Bool(st.raised.get())),
        ("n_pages", V::Int(std::cmp::max(1, page))),
        ("page_wh", V::None),
        ("comments", list(vec![])),
        ("warnings", list(warnings.iter().map(|w| s(w)).collect())),
        ("cfg", dict(vec![("implicit_headings", V::Bool(false)), ("no_degen", V::Bool(true)), ("hc_pseudofn", V::Bool(false))])),
    ]))
}

// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-FileCopyrightText: Copyright (c) 2004-2016 Yusuke Shinyama
// SPDX-FileCopyrightText: Copyright (c) 2015 Jeremy Singer-Vine
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0 AND MIT
// Derived from pdfminer.six (MIT, (c) Yusuke Shinyama) and pdfplumber (MIT, (c) Jeremy Singer-Vine), translated to Rust. See THIRD_PARTY_NOTICES.
use super::cmap::*;
use super::data::*;
use super::doc::Doc;
use super::enc::*;
use super::lex::*;
use super::obj::*;
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

pub enum Kind {
    Simple { enc: Enc, unicode_map: Option<UniMap> },
    Cid { cmap: CMap, unicode_map: Option<UniMap> },
}

pub struct Font {
    pub fontname: String,
    pub ascent: f64,
    pub descent: f64,
    pub hscale: f64,
    pub vscale: f64,
    pub default_width: f64,
    pub widths_int: HashMap<i64, f64>,
    pub widths_str: HashMap<String, f64>,
    pub kind: Kind,
    pub cache: RefCell<HashMap<i64, (Rc<str>, f64)>>,
    pub name_rc: std::cell::OnceCell<Rc<str>>,
}

pub fn literal_name_of(o: &Obj) -> R<String> {
    match o {
        Obj::Name(n) => Ok(name_str(n)),
        Obj::Ref(i) => Ok(format!("<PDFObjRef:{}>", i)),
        Obj::Null => Ok("None".to_string()),
        _ => bl("literal_name of non-literal"),
    }
}

pub fn py_strip(s: &str) -> &str {
    let ws = |c: char| matches!(c, '\t' | '\n' | '\x0b' | '\x0c' | '\r' | '\x1c'..='\x1f' | ' ' | '\u{85}' | '\u{a0}');
    s.trim_matches(ws)
}

pub fn py_strip_full(s: &str) -> &str {
    s.trim_matches(|c: char| c.is_whitespace() || ('\x1c'..='\x1f').contains(&c))
}

impl Font {
    pub fn name(&self) -> Rc<str> {
        self.name_rc.get_or_init(|| Rc::from(self.fontname.as_str())).clone()
    }
    pub fn decode(&self, b: &[u8]) -> Vec<i64> {
        match &self.kind {
            Kind::Simple { .. } => b.iter().map(|&c| c as i64).collect(),
            Kind::Cid { cmap, .. } => cmap.decode(b),
        }
    }
    pub fn is_multibyte(&self) -> bool {
        matches!(self.kind, Kind::Cid { .. })
    }
    pub fn is_vertical(&self) -> bool {
        match &self.kind {
            Kind::Cid { cmap, .. } => cmap.is_vertical(),
            _ => false,
        }
    }
    pub fn get_descent(&self) -> f64 {
        self.descent * self.vscale
    }
    pub fn to_unichr(&self, cid: i64) -> R<Option<Rc<str>>> {
        match &self.kind {
            Kind::Simple { enc, unicode_map } => {
                if let Some(um) = unicode_map {
                    if let Some(s) = um.get(cid)? {
                        return Ok(Some(s));
                    }
                }
                Ok(enc.get(cid).map(Rc::from))
            }
            Kind::Cid { unicode_map, .. } => match unicode_map {
                None => Ok(None),
                Some(um) => um.get(cid),
            },
        }
    }
    pub fn char_width(&self, cid: i64) -> R<f64> {
        if let Some(w) = self.widths_int.get(&cid) {
            return Ok(*w * self.hscale);
        }
        if !self.widths_str.is_empty() {
            if let Some(s) = self.to_unichr(cid)? {
                if let Some(w) = self.widths_str.get(&*s) {
                    return Ok(*w * self.hscale);
                }
            }
        }
        Ok(self.default_width * self.hscale)
    }
    pub fn glyph(&self, cid: i64) -> R<(Rc<str>, f64)> {
        if let Some(e) = self.cache.borrow().get(&cid) {
            return Ok(e.clone());
        }
        let text = match self.to_unichr(cid)? {
            Some(t) => t,
            None => Rc::from(format!("(cid:{})", cid).as_str()),
        };
        let w = self.char_width(cid)?;
        let e = (text, w);
        self.cache.borrow_mut().insert(cid, e.clone());
        Ok(e)
    }
}

fn num_of(doc: &Doc, o: &Obj) -> R<f64> {
    doc.num_value(o)
}

struct Desc {
    fontname: String,
    flags_ok: (),
    ascent: f64,
    descent: f64,
    missing_width: f64,
    has_fontfile: bool,
}

fn read_descriptor(doc: &Doc, d: &Dict) -> R<Desc> {
    let fontname = match d.get("FontName") {
        None => "unknown".to_string(),
        Some(o) => match doc.resolve(o)? {
            Obj::Name(n) => name_str(&n),
            Obj::Null => "unknown".to_string(),
            _ => return bl("FontName type"),
        },
    };
    if let Some(f) = d.get("Flags") {
        doc.int_value(f)?;
    }
    let ascent = match d.get("Ascent") {
        Some(o) => num_of(doc, o)?,
        None => 0.0,
    };
    let mut descent = match d.get("Descent") {
        Some(o) => num_of(doc, o)?,
        None => 0.0,
    };
    if let Some(o) = d.get("ItalicAngle") {
        num_of(doc, o)?;
    }
    if let Some(o) = d.get("Leading") {
        num_of(doc, o)?;
    }
    let missing_width = match d.get("MissingWidth") {
        Some(o) => num_of(doc, o)?,
        None => 0.0,
    };
    if descent > 0.0 {
        descent = -descent;
    }
    Ok(Desc { fontname, flags_ok: (), ascent, descent, missing_width, has_fontfile: d.has("FontFile") })
}

fn parse_bbox(doc: &Doc, d: &Dict) -> R<[f64; 4]> {
    let o = match d.get("FontBBox") {
        Some(o) => doc.resolve(o)?,
        None => return Ok([0.0; 4]),
    };
    match o {
        Obj::Arr(a) => {
            if a.len() < 4 {
                if a.iter().all(|x| !matches!(x, Obj::Ref(_) | Obj::Str(_) | Obj::Bool(_))) {
                    return Ok([0.0; 4]);
                }
                return bl("FontBBox short");
            }
            let mut v = [0.0; 4];
            for i in 0..4 {
                let x = doc.resolve(&a[i])?;
                match x {
                    Obj::Int(n) => v[i] = n as f64,
                    Obj::Real(f) => v[i] = f,
                    Obj::Name(_) | Obj::Null | Obj::Arr(_) | Obj::Dict(_) => return Ok([0.0; 4]),
                    _ => return bl("FontBBox element"),
                }
            }
            if a.len() > 4 {
            }
            Ok(v)
        }
        Obj::Null => Ok([0.0; 4]),
        _ => bl("FontBBox type"),
    }
}

fn width_obj(doc: &Doc, o: &Obj) -> R<Option<f64>> {
    match doc.resolve(o)? {
        Obj::Int(i) => Ok(Some(i as f64)),
        Obj::Real(f) => Ok(Some(f)),
        Obj::Null | Obj::Name(_) | Obj::Arr(_) | Obj::Dict(_) | Obj::Stream(_) => Ok(None),
        _ => bl("width value type"),
    }
}

fn get_widths(doc: &Doc, seq: &[Obj]) -> R<HashMap<i64, f64>> {
    let mut widths: HashMap<i64, f64> = HashMap::new();
    let mut r: Vec<f64> = vec![];
    let mut rint: Vec<bool> = vec![];
    for v in seq {
        let v = doc.resolve(v)?;
        match v {
            Obj::Arr(l) => {
                if !r.is_empty() {
                    let char1 = *r.last().unwrap();
                    if char1 != char1.trunc() {
                        return bl("W char1 non-int");
                    }
                    for (i, w) in l.iter().enumerate() {
                        if let Some(wf) = width_obj(doc, w)? {
                            widths.insert(char1 as i64 + i as i64, wf);
                        } else {
                            widths.remove(&(char1 as i64 + i as i64));
                        }
                    }
                    r.clear();
                    rint.clear();
                }
            }
            Obj::Int(i) => {
                r.push(i as f64);
                rint.push(true);
                if r.len() == 3 {
                    finish_range(&mut widths, &r, &rint)?;
                    r.clear();
                    rint.clear();
                }
            }
            Obj::Real(f) => {
                r.push(f);
                rint.push(false);
                if r.len() == 3 {
                    finish_range(&mut widths, &r, &rint)?;
                    r.clear();
                    rint.clear();
                }
            }
            _ => {}
        }
    }
    Ok(widths)
}
fn finish_range(widths: &mut HashMap<i64, f64>, r: &[f64], rint: &[bool]) -> R<()> {
    if rint[0] && rint[1] {
        let (c1, c2, w) = (r[0] as i64, r[1] as i64, r[2]);
        if c2 - c1 > 1_000_000 {
            return bl("W range too large");
        }
        if !rint[2] && w != w {
            return bl("nan width");
        }
        for i in c1..=c2 {
            widths.insert(i, w);
        }
    }
    Ok(())
}

pub struct FontMgr {
    pub cache: RefCell<HashMap<u32, Rc<Font>>>,
}
impl FontMgr {
    pub fn new() -> FontMgr {
        FontMgr { cache: RefCell::new(HashMap::new()) }
    }
    pub fn holds(&self, f: &Rc<Font>) -> bool {
        self.cache.borrow().values().any(|x| Rc::ptr_eq(x, f))
    }
    pub fn get_font(&self, doc: &Doc, objid: Option<u32>, spec: &Rc<Dict>) -> R<Rc<Font>> {
        if let Some(id) = objid {
            if id != 0 {
                if let Some(f) = self.cache.borrow().get(&id) {
                    return Ok(f.clone());
                }
            }
        }
        let subtype = match spec.get("Subtype") {
            Some(s) => literal_name_of(s)?,
            None => "Type1".to_string(),
        };
        let font: Rc<Font> = match subtype.as_str() {
            "Type1" | "MMType1" | "TrueType" => Rc::new(self.type1(doc, spec)?),
            "Type3" => Rc::new(self.type3(doc, spec)?),
            "CIDFontType0" | "CIDFontType2" => Rc::new(self.cid(doc, spec)?),
            "Type0" => {
                let dfo = match spec.get("DescendantFonts") {
                    Some(o) => o,
                    None => return bl("DescendantFonts missing"),
                };
                let dfonts = doc.list_value(dfo)?;
                if dfonts.is_empty() {
                    return bl("DescendantFonts empty");
                }
                let sd = doc.dict_value(&dfonts[0])?;
                let mut extra: Vec<(Rc<str>, Obj)> = vec![];
                for k in ["Encoding", "ToUnicode"] {
                    if let Some(v) = spec.get(k) {
                        extra.push((Rc::from(k), doc.resolve(v)?));
                    }
                }
                let sub = Rc::new(sd.copy_with(extra));
                self.get_font(doc, None, &sub)?
            }
            _ => Rc::new(self.type1(doc, spec)?),
        };
        if let Some(id) = objid {
            if id != 0 {
                self.cache.borrow_mut().insert(id, font.clone());
            }
        }
        Ok(font)
    }

    fn simple_common(&self, doc: &Doc, spec: &Dict) -> R<(Enc, Option<UniMap>)> {
        let is_tt = matches!(spec.get("Subtype"), Some(s) if s.is_name("TrueType"));
        let default_encoding = if is_tt { "WinAnsiEncoding" } else { "StandardEncoding" };
        let enc: Enc;
        let mut encoding: Option<Obj> = None;
        if let Some(e) = spec.get("Encoding") {
            encoding = Some(doc.resolve(e)?);
        }
        match &encoding {
            Some(Obj::Dict(ed)) => {
                let name = match ed.get("BaseEncoding") {
                    Some(Obj::Name(n)) => name_str(n),
                    Some(_) => "None-literal".to_string(),
                    None => default_encoding.to_string(),
                };
                let diff = match ed.get("Differences") {
                    Some(d) => doc.list_value(d)?,
                    None => Rc::new(vec![]),
                };
                let base = base_encoding(&name);
                let mut over: HashMap<i64, String> = HashMap::new();
                let mut cid: i64 = 0;
                for x in diff.iter() {
                    match x {
                        Obj::Int(i) => cid = *i,
                        Obj::Name(n) => {
                            match std::str::from_utf8(n) {
                                Ok(s) => match name2unicode(s) {
                                    N2U::Ok(u) => {
                                        over.insert(cid, u);
                                    }
                                    N2U::Key | N2U::Value => {}
                                },
                                Err(_) => {}
                            }
                            cid += 1;
                        }
                        _ => {}
                    }
                }
                enc = Enc { base, over };
            }
            Some(Obj::Name(n)) => {
                enc = Enc { base: base_encoding(&name_str(n)), over: HashMap::new() };
            }
            Some(Obj::Stream(_)) | Some(Obj::Null) | Some(Obj::Arr(_)) | Some(Obj::Str(_)) | Some(Obj::Int(_)) | Some(Obj::Real(_)) | Some(Obj::Bool(_)) => {
                enc = Enc { base: &ENC_STD, over: HashMap::new() };
            }
            Some(_) => return bl("encoding obj"),
            None => {
                enc = Enc { base: base_encoding(default_encoding), over: HashMap::new() };
            }
        }
        let mut um: Option<UniMap> = None;
        if let Some(tu) = spec.get("ToUnicode") {
            let data = match doc.stream_value(tu)? {
                Some(s) => doc.stream_data(&s)?,
                None => Rc::new(vec![]),
            };
            um = Some(parse_tounicode(data)?);
        }
        Ok((enc, um))
    }

    fn type1(&self, doc: &Doc, spec: &Rc<Dict>) -> R<Font> {
        let basefont = match spec.get("BaseFont") {
            Some(o) => literal_name_of(o)?,
            None => "unknown".to_string(),
        };
        let std = STD_FONTS.iter().find(|f| f.key == basefont);
        let (fontname, ascent, descent, default_width, widths_str, widths_int, has_fontfile, fontfile_desc): (String, f64, f64, f64, HashMap<String, f64>, HashMap<i64, f64>, bool, Option<Rc<Dict>>);
        if let Some(sf) = std {
            let (_, ()) = (0, ());
            let (enc, um) = self.simple_common(doc, spec)?;
            let mut ws = HashMap::new();
            for (k, w) in sf.widths.iter() {
                ws.insert(k.to_string(), *w as f64);
            }
            let mut descent_v = sf.descent.unwrap_or(0.0);
            if descent_v > 0.0 {
                descent_v = -descent_v;
            }
            let mut f = Font { fontname: sf.fontname.to_string(), ascent: sf.ascent.unwrap_or(0.0), descent: descent_v, hscale: 0.001, vscale: 0.001, default_width: 0.0, widths_int: HashMap::new(), widths_str: ws, kind: Kind::Simple { enc, unicode_map: um }, cache: RefCell::new(HashMap::new()), name_rc: std::cell::OnceCell::new() };
            let _ = &mut f;
            return Ok(f);
        }
        let desc_d = match spec.get("FontDescriptor") {
            Some(o) => doc.dict_value(o)?,
            None => Rc::new(Dict::new()),
        };
        let firstchar = match spec.get("FirstChar") {
            Some(o) => doc.int_value(o)?,
            None => 0,
        };
        let width_list: Rc<Vec<Obj>> = match spec.get("Widths") {
            Some(o) => doc.list_value(o)?,
            None => Rc::new((0..256).map(|_| Obj::Int(0)).collect()),
        };
        let mut wi: HashMap<i64, f64> = HashMap::new();
        for (i, w) in width_list.iter().enumerate() {
            if let Some(f) = width_obj(doc, w)? {
                wi.insert(i as i64 + firstchar, f);
            }
        }
        let (mut enc, um) = self.simple_common(doc, spec)?;
        let d = read_descriptor(doc, &desc_d)?;
        let _ = parse_bbox(doc, &desc_d)?;
        fontname = d.fontname;
        ascent = d.ascent;
        descent = d.descent;
        default_width = d.missing_width;
        widths_str = HashMap::new();
        widths_int = wi;
        has_fontfile = d.has_fontfile;
        fontfile_desc = Some(desc_d.clone());
        let _ = d.flags_ok;
        if !spec.has("Encoding") && has_fontfile {
            let dd = fontfile_desc.unwrap();
            let ff = match doc.stream_value(dd.get("FontFile").unwrap())? {
                Some(s) => s,
                None => return bl("FontFile not a stream"),
            };
            let l1 = match ff.attrs.get("Length1") {
                Some(o) => doc.int_value(o)?,
                None => return bl("Length1 missing"),
            };
            let data = doc.stream_data(&ff)?;
            let n = (l1.max(0) as usize).min(data.len());
            let head: Vec<u8> = if l1 < 0 { data[..data.len().saturating_sub((-l1) as usize)].to_vec() } else { data[..n].to_vec() };
            let m = type1_header_encoding(Rc::new(head))?;
            enc = Enc { base: &ENC_STD, over: HashMap::new() };
            enc.base = &EMPTY_ENC;
            enc.over = m;
        }
        Ok(Font { fontname, ascent, descent, hscale: 0.001, vscale: 0.001, default_width, widths_int, widths_str, kind: Kind::Simple { enc, unicode_map: um }, cache: RefCell::new(HashMap::new()), name_rc: std::cell::OnceCell::new() })
    }

    fn type3(&self, doc: &Doc, spec: &Rc<Dict>) -> R<Font> {
        let firstchar = match spec.get("FirstChar") {
            Some(o) => doc.int_value(o)?,
            None => 0,
        };
        let width_list: Rc<Vec<Obj>> = match spec.get("Widths") {
            Some(o) => doc.list_value(o)?,
            None => Rc::new((0..256).map(|_| Obj::Int(0)).collect()),
        };
        let mut wi: HashMap<i64, f64> = HashMap::new();
        for (i, w) in width_list.iter().enumerate() {
            if let Some(f) = width_obj(doc, w)? {
                wi.insert(i as i64 + firstchar, f);
            }
        }
        let desc_d: Rc<Dict> = if let Some(fd) = spec.get("FontDescriptor") {
            doc.dict_value(fd)?
        } else {
            let fb = match spec.get("FontBBox") {
                Some(o) => o.clone(),
                None => return bl("Type3 FontBBox missing"),
            };
            Rc::new(Dict::build(vec![(Rc::from("Ascent"), Obj::Int(0)), (Rc::from("Descent"), Obj::Int(0)), (Rc::from("FontBBox"), fb)]))
        };
        let (enc, um) = self.simple_common(doc, spec)?;
        let d = read_descriptor(doc, &desc_d)?;
        let bbox = parse_bbox(doc, &desc_d)?;
        let matrix = match spec.get("FontMatrix") {
            Some(o) => doc.list_value(o)?,
            None => Rc::new(vec![]),
        };
        if matrix.len() != 6 {
            return bl("Type3 FontMatrix len");
        }
        let mut m = [0.0; 6];
        for i in 0..6 {
            m[i] = match &matrix[i] {
                Obj::Int(n) => *n as f64,
                Obj::Real(f) => *f,
                _ => return bl("Type3 FontMatrix element"),
            };
        }
        let hscale = m[0] * 1.0 + m[2] * 1.0;
        let vscale = m[1] * 1.0 + m[3] * 1.0;
        Ok(Font { fontname: d.fontname, ascent: bbox[3], descent: bbox[1], hscale, vscale, default_width: d.missing_width, widths_int: wi, widths_str: HashMap::new(), kind: Kind::Simple { enc, unicode_map: um }, cache: RefCell::new(HashMap::new()), name_rc: std::cell::OnceCell::new() })
    }

    fn cid(&self, doc: &Doc, spec: &Rc<Dict>) -> R<Font> {
        let _basefont = match spec.get("BaseFont") {
            Some(o) => literal_name_of(o)?,
            None => "unknown".to_string(),
        };
        let csi = match spec.get("CIDSystemInfo") {
            Some(o) => doc.dict_value(o)?,
            None => Rc::new(Dict::new()),
        };
        let latin1 = |k: &str| -> R<String> {
            match csi.get(k) {
                None => Ok("unknown".to_string()),
                Some(o) => match doc.resolve(o)? {
                    Obj::Str(b) => Ok(b.iter().map(|&c| c as char).collect()),
                    _ => bl("CIDSystemInfo registry/ordering not bytes"),
                },
            }
        };
        let cid_registry = latin1("Registry")?;
        let cid_ordering = latin1("Ordering")?;
        let cidcoding = format!("{}-{}", py_strip(&cid_registry), py_strip(&cid_ordering));
        let cmap_name = match spec.get("Encoding") {
            None => "unknown".to_string(),
            Some(Obj::Name(n)) => name_str(n),
            Some(Obj::Dict(d)) => match d.get("CMapName") {
                Some(Obj::Name(n)) => name_str(n),
                Some(_) => return bl("CMapName not a literal"),
                None => "unknown".to_string(),
            },
            Some(Obj::Stream(s)) => match s.attrs.get("CMapName") {
                Some(Obj::Name(n)) => name_str(n),
                Some(_) => return bl("CMapName not a literal"),
                None => "unknown".to_string(),
            },
            Some(_) => return bl("Encoding type"),
        };
        let cmap_name = match cmap_name.as_str() {
            "DLIdent-H" => "Identity-H".to_string(),
            "DLIdent-V" => "Identity-V".to_string(),
            _ => cmap_name,
        };
        let cmap = match get_cmap(&cmap_name)? {
            Some(c) => c,
            None => CMap::Empty,
        };
        let desc_d = match spec.get("FontDescriptor") {
            Some(o) => doc.dict_value(o)?,
            None => Rc::new(Dict::new()),
        };
        let mut ttf: Option<Option<Rc<Stream>>> = None;
        if let Some(ff2) = desc_d.get("FontFile2") {
            let sv = doc.stream_value(ff2)?;
            if let Some(st) = &sv {
                let plain = match (st.attrs.get("Filter"), st.attrs.get("F"), st.attrs.get("DecodeParms"), st.attrs.get("DP")) {
                    (None, None, None, None) => true,
                    (Some(Obj::Name(n)), None, None, None) => n.as_slice() == b"FlateDecode",
                    _ => false,
                };
                if !plain {
                    doc.stream_data(st)?;
                }
            }
            ttf = Some(sv);
        }
        let mut unicode_map: Option<UniMap> = None;
        if let Some(tu) = spec.get("ToUnicode") {
            match tu {
                Obj::Stream(s) => {
                    unicode_map = Some(parse_tounicode(doc.stream_data(s)?)?);
                }
                _ => return bl("ToUnicode not resolved to a stream"),
            }
        } else if cidcoding == "Adobe-Identity" || cidcoding == "Adobe-UCS" {
            if let Some(t) = &ttf {
                let data = match t {
                    Some(s) => doc.stream_data(s)?,
                    None => Rc::new(vec![]),
                };
                unicode_map = ttf_unicode_map(&data)?;
            }
        } else {
            unicode_map = get_unicode_map(&cidcoding, cmap.is_vertical())?;
        }
        if cmap.is_vertical() {
            return bl("vertical font");
        }
        let widths = match spec.get("W") {
            Some(o) => get_widths(doc, &doc.list_value(o)?)?,
            None => HashMap::new(),
        };
        let default_width = match spec.get("DW") {
            Some(o) => match doc.resolve(o)? {
                Obj::Int(i) => i as f64,
                Obj::Real(f) => f,
                _ => return bl("DW type"),
            },
            None => 1000.0,
        };
        let d = read_descriptor(doc, &desc_d)?;
        let _ = parse_bbox(doc, &desc_d)?;
        let _ = d.has_fontfile;
        Ok(Font { fontname: d.fontname, ascent: d.ascent, descent: d.descent, hscale: 0.001, vscale: 0.001, default_width, widths_int: widths, widths_str: HashMap::new(), kind: Kind::Cid { cmap, unicode_map }, cache: RefCell::new(HashMap::new()), name_rc: std::cell::OnceCell::new() })
    }
}

static EMPTY_ENC: [&str; 256] = [""; 256];

fn type1_header_encoding(data: Rc<Vec<u8>>) -> R<HashMap<i64, String>> {
    let mut sp = StackParser::new(Lexer::from_data(data)?, Mode::Plain);
    sp.kw_owner = Some(Box::new(|stack: &mut Vec<Entry>, results: &mut std::collections::VecDeque<Entry>, _pos, k: &[u8]| -> R<bool> {
        if k == b"put" {
            if stack.len() < 2 {
                return bl("put with <2 operands");
            }
            let n = stack.len();
            let v = stack.split_off(n - 2);
            if let (Obj::Int(key), Obj::Name(nm)) = (&v[0].1, &v[1].1) {
                results.push_back((0, Obj::Arr(Rc::new(vec![Obj::Int(*key), Obj::Name(nm.clone())]))));
            }
        }
        Ok(true)
    }));
    let mut out: HashMap<i64, String> = HashMap::new();
    loop {
        match sp.nextobject(&NoCtx) {
            Ok((_, Obj::Arr(a))) => {
                let key = match &a[0] {
                    Obj::Int(k) => *k,
                    _ => unreachable!(),
                };
                let name = match &a[1] {
                    Obj::Name(n) => name_str(n),
                    _ => unreachable!(),
                };
                match name2unicode(&name) {
                    N2U::Ok(u) => {
                        out.insert(key, u);
                    }
                    N2U::Key => {}
                    N2U::Value => return bl("ValueError in name2unicode"),
                }
            }
            Ok(_) => return bl("unexpected result"),
            Err(PErr::Eof) => break,
            Err(e) => return Err(e),
        }
    }
    Ok(out)
}

fn be16(d: &[u8], p: usize) -> R<u32> {
    match d.get(p..p + 2) {
        Some(b) => Ok(((b[0] as u32) << 8) | b[1] as u32),
        None => bl("struct.error"),
    }
}
fn be32(d: &[u8], p: usize) -> R<u32> {
    match d.get(p..p + 4) {
        Some(b) => Ok(((b[0] as u32) << 24) | ((b[1] as u32) << 16) | ((b[2] as u32) << 8) | b[3] as u32),
        None => bl("struct.error"),
    }
}

fn ttf_unicode_map(d: &[u8]) -> R<Option<UniMap>> {
    let mut tables: HashMap<[u8; 4], (u32, u32)> = HashMap::new();
    if d.len() >= 12 {
        let nt = be16(d, 4)? as usize;
        let mut p = 12;
        for _ in 0..nt {
            if p + 16 > d.len() {
                break;
            }
            let mut tag = [0u8; 4];
            tag.copy_from_slice(&d[p..p + 4]);
            tables.insert(tag, (be32(d, p + 8)?, be32(d, p + 12)?));
            p += 16;
        }
    }
    let (base, _len) = match tables.get(b"cmap") {
        Some(&t) => t,
        None => return Ok(None),
    };
    let base = base as usize;
    let nsub = be16(d, base + 2)? as usize;
    let mut subs = vec![];
    for i in 0..nsub {
        let p = base + 4 + 8 * i;
        subs.push((be16(d, p)?, be16(d, p + 2)?, be32(d, p + 4)?));
    }
    let mut order: Vec<i64> = vec![];
    let mut c2g: HashMap<i64, i64> = HashMap::new();
    let mut put = |c: i64, g: i64, order: &mut Vec<i64>, c2g: &mut HashMap<i64, i64>| {
        if c2g.insert(c, g).is_none() {
            order.push(c);
        }
    };
    for (plat, encid, off) in subs {
        if !(plat == 0 || (plat == 3 && (encid == 1 || encid == 10))) {
            continue;
        }
        let sp = base + off as usize;
        let fmt = be16(d, sp)?;
        let mut q = sp + 2;
        match fmt {
            0 => {
                q += 4;
                for i in 0..256 {
                    let b = *d.get(q + i).ok_or(PErr::Bail("struct.error".into()))? as i64;
                    put(i as i64, b, &mut order, &mut c2g);
                }
            }
            4 => {
                q += 4;
                let segcount = (be16(d, q)? / 2) as usize;
                q += 8;
                let mut ecs = vec![];
                for i in 0..segcount {
                    ecs.push(be16(d, q + 2 * i)? as i64);
                }
                q += 2 * segcount;
                q += 2;
                let mut scs = vec![];
                for i in 0..segcount {
                    scs.push(be16(d, q + 2 * i)? as i64);
                }
                q += 2 * segcount;
                let mut idds = vec![];
                for i in 0..segcount {
                    let v = be16(d, q + 2 * i)? as i64;
                    idds.push(if v >= 0x8000 { v - 0x10000 } else { v });
                }
                q += 2 * segcount;
                let pos = q;
                let mut idrs = vec![];
                for i in 0..segcount {
                    idrs.push(be16(d, q + 2 * i)? as i64);
                }
                for i in 0..segcount {
                    let (ec, sc, idd, idr) = (ecs[i], scs[i], idds[i], idrs[i]);
                    if idr != 0 {
                        let mut rp = pos + idr as usize;
                        let mut c = sc;
                        while c <= ec {
                            let b = be16(d, rp)? as i64;
                            rp += 2;
                            put(c, (b + idd) & 0xffff, &mut order, &mut c2g);
                            c += 1;
                        }
                    } else {
                        let mut c = sc;
                        while c <= ec {
                            put(c, (c + idd) & 0xffff, &mut order, &mut c2g);
                            c += 1;
                        }
                    }
                }
            }
            6 => {
                q += 4;
                let first = be16(d, q)? as i64;
                let cnt = be16(d, q + 2)? as usize;
                q += 4;
                for i in 0..cnt {
                    let g = be16(d, q + 2 * i)? as i64;
                    put(first + i as i64, g, &mut order, &mut c2g);
                }
            }
            12 => {
                q += 10;
                let ng = be32(d, q)? as usize;
                q += 4;
                if ng > 1_000_000 {
                    return bl("cmap12 groups");
                }
                for i in 0..ng {
                    let sc = be32(d, q + 12 * i)? as i64;
                    let ec = be32(d, q + 12 * i + 4)? as i64;
                    let mut sg = be32(d, q + 12 * i + 8)? as i64;
                    if ec - sc > 2_000_000 {
                        return bl("cmap12 range");
                    }
                    let mut code = sc;
                    while code <= ec {
                        put(code, sg, &mut order, &mut c2g);
                        sg += 1;
                        code += 1;
                    }
                }
            }
            _ => return bl("cmap format unhandled"),
        }
    }
    if c2g.is_empty() {
        return Ok(None);
    }
    let mut m: UM = UM::default();
    for c in order {
        let g = c2g[&c];
        if !(0..=0x10ffff).contains(&c) || (0xd800..=0xdfff).contains(&c) {
            return bl("chr() range");
        }
        let u = char::from_u32(c as u32).unwrap().to_string();
        if u == "\u{a0}" && m.get(&g).map(|s| &**s) == Some(" ") {
            continue;
        }
        m.insert(g, Rc::from(u.as_str()));
    }
    Ok(Some(UniMap { m: Rc::new(m), identity: false }))
}

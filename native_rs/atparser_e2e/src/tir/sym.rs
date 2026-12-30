// SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
use std::cell::RefCell;
use super::rx::FxMap as HashMap;
use std::rc::Rc;

pub type Sym = u32;

macro_rules! syms {
    ($($id:ident = $s:expr),* $(,)?) => {
        #[allow(non_camel_case_types, dead_code)]
        #[repr(u32)]
        enum SymIdx { $($id),* }
        $(#[allow(dead_code)] pub const $id: Sym = SymIdx::$id as u32;)*
        pub(crate) const SEED: &[&str] = &[$($s),*];
    };
}

syms! {
    T = "t", TEXT = "text", ROLE = "role", STYLE = "style", PINFO = "pinfo", LIST = "list", HINFO = "hinfo",
    ROWS = "rows", KIDS = "kids", NCOLS = "ncols", KIND = "kind", PAGE = "page", CAPTION = "caption", FROM = "from",
    R = "r", C = "c", RS = "rs", CS = "cs", HEADER = "header", BV = "bv", FILL = "fill", SHADE = "shade", HROW = "hrow",
    COLS = "cols", LEVEL = "level", ORDERED = "ordered", MARKER = "marker", EXPLICIT = "explicit",
    SIZE = "size", BOLD = "bold", ITALIC = "italic", COLOR = "color", FONT = "font",
    OUTLINE = "outline", BANNER = "banner", TOC_LINE = "toc_line", _TOCTAB = "_toctab", MERGED_INVISIBLE = "merged_invisible",
    LEFT = "left", ALIGN = "align", STYLE_NAME = "style_name", NCHARS = "nchars", NKEY = "nkey", LINKS = "links",
    _BANNER = "_banner", _DEGBAND = "_degband", MASTHEAD = "masthead", SLIDE_GRID = "slide_grid", IN_CELL = "in_cell",
    HEADING = "heading", ALT = "alt", SRC = "src", GEOM = "geom", DATA = "data", SHAPE = "shape",
    BOX = "box", TABLE = "table", FIGURE = "figure", EQ = "eq", P = "p", COMMENT = "comment", PARAGRAPH = "paragraph",
    _PARENP = "_parenp", _PILIST = "_pilist", _PIHEAD = "_pihead", _CSRUN = "_csrun", _CSFLIP = "_csflip", _TOCREF = "_tocref",
    _RULEA_H = "_rulea_h", INH_OUTLINE = "inh_outline", SLIDES = "slides", _FMT = "_fmt", HEADING_RULES = "heading_rules",
    NO_HEADING_CLEANUP = "no_heading_cleanup", _ALL_BLOCKS = "_all_blocks", _BLOCKS = "_blocks", HEADING_MODEL = "heading_model",
    FAM = "fam", UNDERLINE = "underline",
    PLAIN_LINE = "plain_line", _LP = "_lp", _MSENT = "_msent", _TOCNEST = "_tocnest", _FAMSZ = "_famsz", _ITALICSUB = "_italicsub", _CLOSER = "_closer", _MAST = "_mast", _TSPEER = "_tspeer", TOC_LEVEL = "toc_level",
    MAIL_HEAD = "mail_head", LEAD_LABEL = "lead_label", _AUTHLV = "_authlv", SLIDE_TITLE = "slide_title",
    IMPLICIT_TITLE = "implicit_title", _SLOTTL = "_slottl", SHEET_NAME = "sheet_name", _TABTITLE = "_tabtitle", _TSZ = "_tsz",
    NOTE = "note", NEST = "nest", PARA = "para", STRIP = "strip", PRE = "pre", FLATNOTE = "flatnote",
    MAIL_NOLIST = "mail_nolist", DASHSUB = "dashsub", IN_DIAGRAM = "in_diagram", _NESTPAR = "_nestpar",
}

struct Interner {
    map: HashMap<Rc<str>, Sym>,
    names: Vec<Rc<str>>,
}
thread_local! {
    static INT: RefCell<Interner> = RefCell::new({
        let mut i = Interner { map: HashMap::default(), names: Vec::new() };
        for s in SEED { let r: Rc<str> = Rc::from(*s); i.map.insert(r.clone(), i.names.len() as u32); i.names.push(r); }
        i
    });
}
pub fn sym(s: &str) -> Sym {
    INT.with(|i| {
        let mut i = i.borrow_mut();
        if let Some(&x) = i.map.get(s) {
            return x;
        }
        let r: Rc<str> = Rc::from(s);
        let n = i.names.len() as u32;
        i.map.insert(r.clone(), n);
        i.names.push(r);
        n
    })
}
pub fn name(s: Sym) -> Rc<str> {
    INT.with(|i| i.borrow().names[s as usize].clone())
}

# SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
# SPDX-FileCopyrightText: Copyright (c) 2024 International Business Machines
# SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0 AND MIT
# Picture type labels follow PictureClassificationLabel of docling-core (MIT, (c) 2024 International Business Machines). See THIRD_PARTY_NOTICES.
"""Checks the tag dialect of page OCR output."""
import os
import re
from collections import Counter

STD1_TO_LEGACY_TYPE = {
    "natural_image": "image", "chart": "chart", "flow_chart": "diagram", "infographic": "infographic",
    "map": "map", "geographical_map": "map", "navigation_chart": "map",
    "stamp": "stamp", "signature": "signature", "logo": "logo", "icon": "logo",
    "qr_code": "qr", "bar_code": "barcode",
    "screenshot_from_computer": "screenshot", "screenshot_from_manual": "screenshot",
    "bar_chart": "chart", "line_chart": "chart", "pie_chart": "chart", "scatter_plot": "chart", "heatmap": "chart",
    "stacked_bar_chart": "chart", "box_plot": "chart",
    "full_page_image": "image", "page_thumbnail": "image", "remote_sensing": "image",
    "engineering_drawing": "other", "chemistry_molecular_structure": "other", "chemistry_markush_structure": "other",
    "other": "other",
}

STD1_CHART_TYPES = sorted(k for k, v in STD1_TO_LEGACY_TYPE.items() if v == "chart")

_PW = (r"(?:(?i:page|p\.|pp\.|pg\.?|pág\.?|página|pagina|pag\.?|seite|s\.|blz\.|bladzijde|blatt|strona|стр\.|side|sida|trang|hal\.|halaman|fls\.|folha))")

_UNIT = r"(?:쪽|페이지|頁|页|ページ)"

_PN_MARKED = (_PW + r"\s*:?\s*\d{1,5}(?:\s*(?:/|of|de|von|van|sur|di|dari|z)\s*\d{1,5}|\s*\(\s*\d{1,5}\s*\))?|"
              + _PW + r"\s*:?\s*\d{1,5}\s*[-–—]\s*\d{1,5}|(?:페이지|쪽)\s*\d{1,5}|"
              r"(?:第\s*\d{1,5}\s*[頁页]|(?:총\s*)?\d{1,5}\s*" + _UNIT + r")(?:\s*[,，/]?\s*(?:共|총|중)?\s*(?:第\s*)?\d{1,5}\s*" + _UNIT + r")?")

_PN_WRAP = r"[-–—‐‑−―－~〜～]\s*(?:" + _PN_MARKED + r")\s*[-–—‐‑−―－~〜～]"

_YR = r"(?!(?:19|20)\d\d(?!\d))"

_PN = (_PN_WRAP + r"|[-–—‐‑−―－]{1,2}\s*" + _YR + r"\d{1,5}|" + _YR + r"\d{1,5}\s*[-–—‐‑−―－]{1,2}|"
       r"[-–—‐‑−―－~〜～]\s*\d{1,5}\s*(?:/\s*\d{1,5}\s*)?[-–—‐‑−―－~〜～]|\d{1,5}\s*/\s*\d{1,5}|\d{1,5}|" + _PN_MARKED + r"|"
       r"[·・•]\s*\d{1,5}\s*[·・•]|[（(]\s*\d{1,5}\s*[)）]|\d{1,5}\s*(?:de|von|van|sur|of|di|dari)\s*\d{1,5}|"
       r"\d{1,3}\s*[-–—]\s*[1-9]\d{0,2}")

PAGENUM = re.compile("^(?:" + _PN + ")$")

DTYPE_RE = re.compile(r"""data-type\s*=\s*["']?([\w-]+)["']?""", re.I)

TABLE_TOK = re.compile(r"<(/?)table\b[^>]*>", re.I)

FENCE_RE = re.compile(r"```.*?(?:```|\Z)", re.S)

DD_RE = re.compile(r"\$\$.*?\$\$", re.S)

CHK_RE = re.compile(r"([☐☑☒□])[ \t]*((?:[^☐☑☒✓✔■□<\n]|<(?P<it>b|i|u|s|em|strong|sup|sub|span|mark|small|code|a)\b[^<>]*>[^<]*</(?P=it)>)*)")

def _mask(md, rx, store, lvl=0):
    o, c = chr(0xE000 + 2 * lvl), chr(0xE001 + 2 * lvl)

    def rep(m):
        store.append(m.group(0))
        return f"{o}{len(store) - 1}{c}"
    return rx.sub(rep, md)

def _top_tables(s):
    out, depth, start = [], 0, None
    for m in TABLE_TOK.finditer(s):
        if not m.group(1):
            if depth == 0:
                start = m.start()
            depth += 1
        elif depth:
            depth -= 1
            if depth == 0:
                out.append((start, m.end()))
    return out

_SENT_END = re.compile(r"(?:다|요|함|음|니다)[.。]?$|[.。]$")

_LIST_LEAD = re.compile(r"^(?:\s|[-*+>•·○●▪]|\d+[.)]|<[^<>]*>)+")

def _chk_decision(s, m):
    g, t = m.group(1), m.group(2).rstrip()
    if not t:
        return None
    if g in "☑☒":
        return "selected"
    ls = s.rfind("\n", 0, m.start()) + 1
    le = s.find("\n", m.end()); le = len(s) if le < 0 else le
    nbox = sum(s[ls:le].count(c) for c in "☐☑☒□")
    pre = s[ls:m.start()]
    if g == "☐":
        if nbox == 1 and not pre.strip() and len(t) >= 30 and _SENT_END.search(t):
            return None
        return "unselected"
    if nbox >= 2 or _LIST_LEAD.sub("", pre).strip() or re.search(r"<t[dh]\b", pre, re.I):
        return "unselected"
    return None

PT_BODY_RE = re.compile(r"<picture_text>.*?</picture_text>", re.S)

_EMPTY_CHILD = re.compile(r"<(figcaption|picture_text|picture_description)\b[^>]*>\s*</\1>", re.I)

def _fig_is_empty(body):
    return not _EMPTY_CHILD.sub("", body).strip()

_CHILD_RX = re.compile(r"<(figcaption|picture_text|picture_description)\b[^>]*>(.*?)</\1>|<table\b", re.S | re.I)

def _fig_children(body):
    out, pos = [], 0
    while pos < len(body):
        mm = _CHILD_RX.search(body, pos)
        nxt = mm.start() if mm else len(body)
        if body[pos:nxt].strip():
            out.append(("loose", body[pos:nxt].strip()))
        if not mm:
            break
        if mm.group(0).lower().startswith("<table"):
            spans = _top_tables(body[mm.start():])
            if not spans:
                out.append(("table", body[mm.start():].strip())); break
            out.append(("table", body[mm.start():mm.start() + spans[0][1]])); pos = mm.start() + spans[0][1]
        else:
            out.append((mm.group(1).lower(), mm.group(2))); pos = mm.end()
    return out

STD1_TAGS = {"page_header", "page_footer", "page_number", "figure", "figcaption", "picture_text", "picture_description", "checkbox_selected",
             "checkbox_unselected", "footnote", "caption"}

HTML_OK = {"table", "thead", "tbody", "tfoot", "tr", "td", "th", "br", "b", "i", "u", "s", "sup", "sub", "span", "p", "div", "strong", "em", "col", "colgroup",
           "a", "small", "mark", "ul", "ol", "li", "h1", "h2", "h3", "h4", "h5", "h6", "hr", "code", "pre"}

LEGACY_TAGS = {"header", "footer"}

STD1_DATA_TYPES = frozenset(STD1_TO_LEGACY_TYPE)

_ANYTAG = re.compile(r"<(/?)([A-Za-z][\w-]*)((?:\s[^<>]*)?)(/?)>")

_STRUCT = STD1_TAGS | {"table"}

def validate_std1(md):
    v = []
    if not md:
        return v
    store = []
    x = _mask(md, FENCE_RE, store)
    if any("mermaid" in c[:12].lower() for c in store):
        v.append("mermaid_fence")
    if any(not c[:12].lower().startswith("```mermaid") for c in store):
        pass
    x = _mask(x, DD_RE, store, 1)
    x = re.sub(r"\d+|\d+", " ", x)
    stack, closed_names = [], set()
    toks = list(_ANYTAG.finditer(x))
    for m in toks:
        if m.group(1):
            closed_names.add(m.group(2).lower())
    figs_open = None
    for m in toks:
        close, name, attrs, selfc = m.group(1) == "/", m.group(2).lower(), m.group(3), m.group(4)
        if name in LEGACY_TAGS:
            v.append(f"legacy_tag:<{name}>"); continue
        if name == "img" and "bbox_" in attrs:
            v.append("legacy_img_bbox"); continue
        if name not in STD1_TAGS and name not in HTML_OK:
            if name in closed_names and not close:
                v.append(f"unknown_tag:{name}")
            elif re.match(r"^(page|picture|checkbox|figure|fig|key)[_-]", name):
                v.append(f"unknown_tag:{name}")
            continue
        if name == "figure" and not close:
            if "data-type" not in attrs:
                v.append("figure_without_data_type" if "type" not in attrs else "legacy_figure_type")
            else:
                dt = DTYPE_RE.search(attrs)
                if not dt or dt.group(1) not in STD1_DATA_TYPES:
                    v.append("bad_data_type:" + (dt.group(1) if dt else "?"))
                if re.search(r"(?<![\w-])type\s*=", attrs):
                    v.append("legacy_figure_type")
        if name in _STRUCT and not selfc:
            if not close:
                stack.append((name, m.start()))
            else:
                if stack and stack[-1][0] == name:
                    stack.pop()
                elif any(n == name for n, _ in stack):
                    v.append(f"mis_nested:</{name}>")
                    while stack and stack[-1][0] != name:
                        stack.pop()
                    if stack:
                        stack.pop()
                else:
                    v.append(f"unopened:</{name}>")
    for n, _ in stack:
        v.append(f"unclosed:<{n}>")
    for m in re.finditer(r"<(figcaption|picture_text|picture_description)\b", x):
        pre = x[:m.start()]
        if pre.count("<figure") - pre.count("</figure>") <= 0:
            v.append(f"{m.group(1)}_outside_figure")
    for m in re.finditer(r"<caption\b([^>]*)>", x):
        if not re.search(r"<table\b[^>]*>\s*$", x[:m.start()], re.I):
            v.append("caption_not_first_child_of_table")
        if m.group(1).strip() not in ("", 'data-position="below"'):
            v.append("caption_bad_attribute")
    for m in re.finditer(r"<footnote\b", x):
        pre = x[:m.start()].rstrip()
        if not (pre.endswith("</table>") or pre.endswith("</footnote>")):
            v.append("footnote_not_after_table")
    for m in re.finditer(r"<page_number>(.*?)</page_number>", x, re.S):
        if not PAGENUM.match(m.group(1).strip()):
            v.append("page_number_not_numeric")
    for m in re.finditer(r"<(checkbox_selected|checkbox_unselected)>", x):
        pre = x[:m.start()]
        if pre.count("<checkbox_selected>") + pre.count("<checkbox_unselected>") - pre.count("</checkbox_selected>") - pre.count("</checkbox_unselected>") > 0:
            v.append("nested_checkbox")
    for m in re.finditer(r"<figure\b[^>]*data-type[^>]*>(.*?)</figure>", x, re.S):
        if _fig_is_empty(m.group(1)):
            v.append("empty_figure")
    for m in re.finditer(r"<figure\b[^>]*data-type[^>]*>(.*?)</figure>", x, re.S):
        ch = _fig_children(m.group(1))
        if any(k == "loose" for k, _ in ch):
            v.append("figure_loose_text")
        L = {"figcaption": "C", "picture_text": "T", "table": "B", "picture_description": "D"}
        seq = "".join(L.get(k, "") for k, _ in ch)
        if not re.fullmatch(r"C?[TB]*D?C?", seq):
            v.append("figure_child_order")
        for t, nm in (("C", "figcaption"), ("D", "picture_description")):
            if seq.count(t) > 1:
                v.append(f"figure_duplicate_{nm}")
    xg = PT_BODY_RE.sub(lambda m_: " " * len(m_.group(0)), x)
    for m in CHK_RE.finditer(xg):
        if _chk_decision(xg, m):
            v.append("legacy_checkbox_glyph")
    return v
